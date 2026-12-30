import { cp, lstat, mkdir, readFile, readdir, rm, stat, writeFile } from "node:fs/promises";
import { existsSync, statSync } from "node:fs";
import { homedir } from "node:os";
import { dirname, join, relative, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { spawn, spawnSync } from "node:child_process";
import {
  componentPlan,
  createManifest,
  filterPackageFiles,
  packageDirectories,
  portablePackageReleaseTag,
  portablePackageVersion,
  validatePortableInputSeparation,
  validatePackageType,
  validatePortableOutputDir,
} from "./portable-package.mjs";
import { readExtensionManifest } from "./extension-identity.mjs";
import { collectExtensionPackageFiles } from "./extension-package.mjs";
import { validateExtensionPackageInventory } from "./release-assets.mjs";
import { validateAria2Companions } from "./copy-aria2-companions.mjs";
import { validateGalleryFiles } from "./gallery-license.mjs";
import {
  createInstallationManifest,
  createNativeHostManifest,
  NATIVE_HOST_MANIFEST_FILE,
  validateExtensionIdentity,
} from "./native-host-package.mjs";

const desktopDir = resolve(dirname(fileURLToPath(import.meta.url)), "..");
const projectRoot = resolve(desktopDir, "..");
// Validate before any build or delete step: the output directory is removed
// recursively, so an operator-supplied path must never escape the packaging
// namespace, the project root, or the user home directory.
const outputRoot = validatePortableOutputDir(process.env.PORTABLE_OUTPUT_DIR || "dist-portable/XArchive", {
  projectRoot,
  homeDir: homedir(),
});
const packageType = process.env.PORTABLE_PACKAGE_TYPE || "full";
validatePackageType(packageType);
const exeName = process.platform === "win32" ? "xarchive-desktop.exe" : "xarchive-desktop";
const debugExeName = process.platform === "win32" ? "xarchive-desktop_debug.exe" : "xarchive-desktop_debug";
const sourceExe = resolve(projectRoot, process.env.PORTABLE_APP_BINARY || `target/release/${exeName}`);
const sourceDebugExe = resolve(projectRoot, process.env.PORTABLE_DEBUG_APP_BINARY || `target/release/${debugExeName}`);
const nativeHostExeName = process.platform === "win32" ? "xarchive-native-host.exe" : "xarchive-native-host";
const sourceNativeHost = resolve(projectRoot, process.env.PORTABLE_NATIVE_HOST_BINARY || `target/release/${nativeHostExeName}`);
const sourceWorkerDirectory = resolve(projectRoot, process.env.PORTABLE_WORKER_DIRECTORY || "sidecar/xarchive-downloader");
const sourceGalleryDirectory = resolve(projectRoot, process.env.PORTABLE_GALLERY_DL_DIRECTORY || "sidecar/gallery-dl");
const extensionId = process.env.XARCHIVE_EXTENSION_ID || "";
const noticeFiles = ["LICENSE", "THIRD_PARTY_NOTICES.md"];

function selectedComponentSource(source, target) {
  if (source === join(projectRoot, "sidecar", "xarchive-downloader")) return sourceWorkerDirectory;
  if (source === join(projectRoot, "sidecar", "gallery-dl")) return sourceGalleryDirectory;
  if (target === join(outputRoot, "native-host", nativeHostExeName)) return sourceNativeHost;
  return source;
}

function run(command, args) {
  return new Promise((resolvePromise, reject) => {
    const child = spawn(command, args, {
      cwd: projectRoot,
      stdio: "inherit",
      ...spawnOptionsForCommand(command),
    });
    child.on("error", reject);
    child.on("exit", (code) => code === 0 ? resolvePromise() : reject(new Error(`${command} exited with ${code}`)));
  });
}

/**
 * Compute the `spawn` shell option for `command`.
 *
 * On Windows, `npm` resolves to `npm.cmd`, which is a batch file, not an
 * executable image: `spawn(..., { shell: false })` rejects with EINVAL even
 * when the file exists (Windows batch 6, 2026-09-29). Route through the
 * command interpreter only for `.cmd`/`.bat` launchers; everything else keeps
 * `shell: false` so argument splitting cannot change behavior.
 */
export function spawnOptionsForCommand(command, platform = process.platform) {
  const needsShell = platform === "win32" && /\.(cmd|bat)$/i.test(command);
  return { shell: needsShell };
}

/**
 * Verify that the assembled portable worker executable starts cleanly:
 * 1. `--help` exits 0 without ImportError or missing runtime dependencies;
 * 2. a minimal protocol v2 `hello` -> `ready` -> `shutdown` handshake exits 0.
 */
export function verifyPackagedWorker(workerDir, options = {}) {
  const platform = options.platform ?? process.platform;
  const timeoutMs = options.timeoutMs ?? 20_000;
  const runSync = options.spawnSyncImpl ?? spawnSync;
  const workerExeName = platform === "win32" ? "xarchive-downloader.exe" : "xarchive-downloader";
  const workerExe = join(workerDir, workerExeName);
  if (!existsSync(workerExe)) {
    throw new Error(`Packaged worker executable is missing: ${workerExe}`);
  }
  const workerStat = statSync(workerExe);
  if (!workerStat.isFile() || workerStat.size === 0) {
    throw new Error(`Packaged worker executable is empty or not a regular file: ${workerExe}`);
  }

  const helpResult = runSync(workerExe, ["--help"], {
    encoding: "utf8",
    timeout: timeoutMs,
    windowsHide: true,
    ...spawnOptionsForCommand(workerExe, platform),
  });
  if (helpResult.error) {
    throw new Error(`Packaged worker --help failed to start (${workerExe}): ${helpResult.error.message}`);
  }
  if (helpResult.status !== 0) {
    const detail = (helpResult.stderr || helpResult.stdout || "").trim().slice(0, 600);
    throw new Error(`Packaged worker --help exited with code ${helpResult.status}: ${detail}`);
  }

  const smokeInput = [
    JSON.stringify({
      protocol_version: 2,
      request_id: "portable-smoke-hello",
      cmd: "hello",
      job_id: "system",
    }),
    JSON.stringify({
      protocol_version: 2,
      request_id: "portable-smoke-shutdown",
      cmd: "shutdown",
      job_id: "system",
    }),
  ].join("\n") + "\n";

  const smokeResult = runSync(workerExe, ["--gallery-dl", "gallery-dl"], {
    input: smokeInput,
    encoding: "utf8",
    timeout: timeoutMs,
    windowsHide: true,
    ...spawnOptionsForCommand(workerExe, platform),
  });
  if (smokeResult.error) {
    throw new Error(`Packaged worker protocol smoke failed to start (${workerExe}): ${smokeResult.error.message}`);
  }
  if (smokeResult.status !== 0) {
    const detail = (smokeResult.stderr || smokeResult.stdout || "").trim().slice(0, 600);
    throw new Error(`Packaged worker protocol smoke exited with code ${smokeResult.status}: ${detail}`);
  }

  const lines = (smokeResult.stdout || "")
    .split(/\r?\n/)
    .map((line) => line.trim())
    .filter(Boolean);
  if (lines.length === 0) {
    throw new Error(`Packaged worker protocol smoke produced no JSONL output (${workerExe})`);
  }
  let readyEvent;
  try {
    readyEvent = JSON.parse(lines[0]);
  } catch (error) {
    throw new Error(`Packaged worker protocol smoke returned invalid JSON: ${error.message}`);
  }
  if (
    readyEvent?.event !== "ready" ||
    readyEvent?.protocol_version !== 2 ||
    !Array.isArray(readyEvent?.capabilities) ||
    readyEvent.capabilities.length === 0
  ) {
    throw new Error(`Packaged worker protocol smoke did not return a valid v2 ready frame: ${lines[0]}`);
  }
  return { workerExe, capabilities: readyEvent.capabilities };
}

/// Recursively list files under `root`, relative to `root`.
async function listFiles(root) {
  const rootInfo = await lstat(root);
  if (rootInfo.isSymbolicLink() || !rootInfo.isDirectory()) {
    throw new Error(`Component directory is not a regular directory or is a symbolic link: ${root}`);
  }
  const collected = [];
  const walk = async (directory) => {
    for (const entry of await readdir(directory, { withFileTypes: true })) {
      const full = join(directory, entry.name);
      if (entry.isSymbolicLink()) {
        throw new Error(`Component contains a symbolic link or junction: ${full}`);
      } else if (entry.isDirectory()) {
        await walk(full);
      } else if (entry.isFile()) {
        collected.push(relative(root, full));
      } else {
        throw new Error(`Component contains an unsupported entry: ${full}`);
      }
    }
  };
  await walk(root);
  return collected;
}

/// ENG-09: copy a component directory while dropping files that must never ship
/// (local `.env`, SQLite databases, logs, caches, test artifacts). A plain
/// recursive `cp` would ignore `.gitignore` and could carry those into a
/// release artifact.
async function copyFiltered(source, target, inventory = null) {
  const all = inventory ?? await listFiles(source);
  const allowed = new Set(filterPackageFiles(all));
  const dropped = all.filter((entry) => !allowed.has(entry));
  for (const relativePath of dropped) {
    console.log(`Excluded from package: ${join(source, relativePath)}`);
  }
  for (const relativePath of allowed) {
    const info = await lstat(join(source, relativePath));
    if (info.isSymbolicLink() || !info.isFile()) {
      throw new Error(`Component file is not a regular file or is a symbolic link: ${join(source, relativePath)}`);
    }
    const destination = join(target, relativePath);
    await mkdir(dirname(destination), { recursive: true });
    await cp(join(source, relativePath), destination);
  }
}

// Verify every required input before deleting the previous package, so a missing
// component cannot leave the operator with no output and a failed build.
export async function main() {
  const plan = componentPlan(projectRoot, outputRoot, packageType);
  let extensionFiles;

  // A Full package ships the Native Host, so the Extension identity it is bound
  // to is verified first, and the Native Host is built on demand. Both happen
  // before any output directory is removed.
  if (packageType === "full") {
    if (!extensionId) throw new Error("XARCHIVE_EXTENSION_ID is required to build a Full package with Native Host");
    const extensionSourceForIdentity = resolve(projectRoot, "extension");
    if (!existsSync(extensionSourceForIdentity)) {
      throw new Error(`Required Extension directory is missing: ${extensionSourceForIdentity}`);
    }
    const { manifest: extensionManifest } = await readExtensionManifest(extensionSourceForIdentity);
    validateExtensionIdentity({ extensionManifest, extensionId });
    // Keep the portable Full inventory consistent with the standalone
    // Extension release; reject incomplete input before replacing output.
    extensionFiles = validateExtensionPackageInventory({
      files: filterPackageFiles(await collectExtensionPackageFiles(extensionSourceForIdentity)),
      manifest: extensionManifest,
      expectedExtensionId: extensionId,
    });
    if (!existsSync(sourceNativeHost)) {
      await run(
        process.platform === "win32" ? "cargo.exe" : "cargo",
        ["build", "-p", "xarchive-native-host", "--release"],
      );
    }
  }

  for (const [plannedSource, target, presence] of plan) {
    const source = selectedComponentSource(plannedSource, target);
    if (presence === "required" && !existsSync(source)) {
      throw new Error(`Required portable component is missing: ${source}`);
    }
  }
  for (const name of noticeFiles) {
    const source = join(projectRoot, name);
    if (!existsSync(source)) throw new Error(`Required portable notice is missing: ${source}`);
  }
  // When a worker ships a Python runtime, require its companion notice before
  // replacing output. The operator must still establish its provenance.
  const workerInternal = join(sourceWorkerDirectory, "_internal");
  if (existsSync(workerInternal)) {
    const names = await readdir(workerInternal);
    if (names.some((name) => /^libcrypto-3.*\.dll$/i.test(name))) {
      const notice = join(sourceWorkerDirectory, "LICENSE.OpenSSL.txt");
      const info = await stat(notice);
      if (!info.isFile() || info.size === 0) throw new Error(`Invalid OpenSSL runtime licence: ${notice}`);
    }
    if (names.some((name) => /^python[0-9]+\.dll$/i.test(name))) {
      const notice = join(sourceWorkerDirectory, "LICENSE.Python.txt");
      const info = await stat(notice);
      if (!info.isFile() || info.size === 0) throw new Error(`Invalid Python runtime licence: ${notice}`);
    }
  }
  // aria2 is optional, but if bundled it must carry the upstream files from
  // the same distribution. Check before removing any previous package.
  const ariaSource = join(projectRoot, "sidecar", "aria2");
  const ariaBinary = join(ariaSource, "aria2c.exe");
  if (existsSync(ariaBinary)) {
    const info = await stat(ariaBinary);
    if (!info.isFile() || info.size === 0) throw new Error(`Invalid aria2 binary: ${ariaBinary}`);
    await validateAria2Companions(ariaSource);
  }
  if (packageType === "full" && !existsSync(resolve(projectRoot, "extension"))) {
    throw new Error(`Required Extension directory is missing: ${resolve(projectRoot, "extension")}`);
  }
  let galleryMetadata = null;
  if (packageType === "full") {
    // Full packages must ship the exact pinned gallery-dl binary and its
    // matching dependency notices; reject stale or unpinned builds before
    // replacing output.
    galleryMetadata = JSON.parse(await readFile(join(desktopDir, "third-party", "gallery-dl", "metadata.json"), "utf8"));
    const galleryPin = JSON.parse(await readFile(join(desktopDir, "scripts", "windows-external-assets.json"), "utf8")).gallery;
    if (galleryMetadata.asset_version !== galleryPin?.version || galleryMetadata.asset_sha256 !== galleryPin?.sha256) {
      throw new Error("gallery-dl licence metadata does not match the release pin");
    }
    await validateGalleryFiles(sourceGalleryDirectory, galleryMetadata);
  }

  // ENG-08: a stale binary from an earlier build must never be packaged by
  // default. Reuse requires an explicit opt-in and is still recorded in the
  // manifest so the package states where its executable came from.
  const allowBinaryReuse = process.env.PORTABLE_ALLOW_BINARY_REUSE === "1";
  const includeDebugBinary =
    process.env.PORTABLE_INCLUDE_DEBUG_BINARY === "1" ||
    (process.env.PORTABLE_INCLUDE_DEBUG_BINARY !== "0" && (!allowBinaryReuse || existsSync(sourceDebugExe)));
  const binaryIsStale = !existsSync(sourceExe);
  const debugBinaryIsStale = includeDebugBinary && !existsSync(sourceDebugExe);

  if (includeDebugBinary && (debugBinaryIsStale || !allowBinaryReuse)) {
    await run(
      process.platform === "win32" ? "npm.cmd" : "npm",
      ["run", "build:tauri:debug", "--workspace", "desktop"],
    );
  }
  if (binaryIsStale || !allowBinaryReuse || (includeDebugBinary && (debugBinaryIsStale || !allowBinaryReuse))) {
    await run(
      process.platform === "win32" ? "npm.cmd" : "npm",
      ["run", "build:tauri", "--workspace", "desktop"],
    );
  } else {
    console.log(
      "Reusing the existing application binary because PORTABLE_ALLOW_BINARY_REUSE=1.",
    );
  }
  if (!existsSync(sourceExe)) {
    throw new Error(`Application binary was not produced: ${sourceExe}`);
  }

  // Inspect every selected component before replacing an existing package.
  // The Native Host is a file handled separately rather than a directory.
  for (const [plannedSource, target, presence] of plan) {
    const source = selectedComponentSource(plannedSource, target);
    if (presence === "excluded" || !existsSync(source) ||
        (packageType === "full" && target === join(outputRoot, "native-host", nativeHostExeName))) continue;
    await listFiles(source);
  }

  // Recheck after preflight/build in case a path component changed meanwhile.
  validatePortableOutputDir(outputRoot, { projectRoot, homeDir: homedir() });
  const inputs = [sourceExe, ...noticeFiles.map((name) => join(projectRoot, name))];
  if (packageType === "full") inputs.push(resolve(projectRoot, "extension"));
  for (const [plannedSource, target, presence] of plan) {
    const source = selectedComponentSource(plannedSource, target);
    if (presence !== "excluded" && existsSync(source)) inputs.push(source);
  }
  validatePortableInputSeparation(outputRoot, inputs);
  await rm(outputRoot, { recursive: true, force: true });
  await mkdir(outputRoot, { recursive: true });
  for (const directory of packageDirectories(packageType)) {
    await mkdir(join(outputRoot, directory), { recursive: true });
  }

  await cp(sourceExe, join(outputRoot, exeName));
  if (includeDebugBinary && existsSync(sourceDebugExe)) {
    await cp(sourceDebugExe, join(outputRoot, debugExeName));
  }
  for (const name of noticeFiles) await cp(join(projectRoot, name), join(outputRoot, name));
  if (packageType === "full") {
    const extensionSource = resolve(projectRoot, "extension");
    if (!existsSync(extensionSource)) throw new Error(`Required Extension directory is missing: ${extensionSource}`);
    await copyFiltered(extensionSource, join(outputRoot, "extension"), extensionFiles);
    if (!existsSync(sourceNativeHost)) throw new Error(`Required Native Host binary is missing: ${sourceNativeHost}`);
    const nativeHostTarget = join(outputRoot, "native-host", nativeHostExeName);
    await cp(sourceNativeHost, nativeHostTarget);
    const hostManifest = createNativeHostManifest({ extensionId, path: nativeHostTarget });
    await writeFile(join(outputRoot, "native-host", NATIVE_HOST_MANIFEST_FILE), `${JSON.stringify(hostManifest, null, 2)}\n`);
  }

  for (const [plannedSource, target, presence] of plan) {
    const source = selectedComponentSource(plannedSource, target);
    // The Full-package Native Host was copied from `sourceNativeHost` above,
    // which may be an isolated validation build; do not overwrite it with
    // `target/release`.
    if (packageType === "full" && target === join(outputRoot, "native-host", nativeHostExeName)) {
      continue;
    }
    const present = existsSync(source);
    if (presence === "excluded") {
      continue;
    }
    if (!present) {
      if (presence === "required") throw new Error(`Required portable component is missing: ${source}`);
      continue;
    }
    await copyFiltered(source, target);
  }

  if (packageType === "full" && galleryMetadata) {
    // Re-verify the packaged binary inside the output tree so the final
    // portable artifact can never silently carry a stale gallery-dl.exe.
    await validateGalleryFiles(join(outputRoot, "sidecar", "gallery-dl"), galleryMetadata);
  }

  if (process.env.PORTABLE_SKIP_WORKER_SMOKE === "1") {
    console.log("Skipping packaged worker startup smoke check because PORTABLE_SKIP_WORKER_SMOKE=1.");
  } else {
    const smoke = verifyPackagedWorker(join(outputRoot, "sidecar", "xarchive-downloader"));
    console.log(`Packaged worker smoke check passed: ${smoke.workerExe} (${smoke.capabilities.length} capabilities)`);
  }

  // Version source: `PORTABLE_APP_VERSION` for a release rehearsal, otherwise
  // the Tauri config version that also stamps the PE file properties, so the
  // manifest can never drift from the executable it describes.
  const version = portablePackageVersion(projectRoot);
  const nativeHostInstallation = packageType === "full"
    ? createInstallationManifest({
        releaseTag: portablePackageReleaseTag(projectRoot),
        extensionId,
        nativeHostPath: join(outputRoot, "native-host", nativeHostExeName),
      })
    : null;
  const manifest = createManifest(
    packageType,
    exeName,
    version,
    nativeHostInstallation?.native_host || null,
  );
  if (nativeHostInstallation) manifest.installation = nativeHostInstallation;
  await writeFile(join(outputRoot, "package-manifest.json"), `${JSON.stringify(manifest, null, 2)}\n`);

  const result = await stat(join(outputRoot, exeName));
  console.log(`Portable output: ${outputRoot}`);
  console.log(`Executable: ${join(outputRoot, exeName)} (${result.size} bytes)`);
  console.log(`Package type: ${packageType}`);
  console.log("download/ is intentionally not pre-created; first launch performs download-directory setup.");
}

// Run the packaging flow only when executed directly
// (`npm run build:portable:windows` / `node scripts/build-portable-windows.mjs`).
// Tests import `spawnOptionsForCommand` from this module and must not trigger a build.
if (process.argv[1] && resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  main().catch((error) => {
    console.error(error);
    process.exitCode = 1;
  });
}
