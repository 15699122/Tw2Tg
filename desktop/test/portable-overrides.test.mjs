import test from "node:test";
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { cpSync, existsSync, mkdirSync, mkdtempSync, readdirSync, readFileSync, realpathSync, rmSync, symlinkSync, unlinkSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { spawnSync } from "node:child_process";
import { verifyPackagedWorker } from "../scripts/build-portable-windows.mjs";
import { deriveExtensionIdFromManifestKey } from "../scripts/extension-identity.mjs";
import { collectExtensionPackageFiles } from "../scripts/extension-package.mjs";

test("Full packaging validates and copies the selected worker and Native Host", async (t) => {
  const desktop = resolve(dirname(fileURLToPath(import.meta.url)), "..");
  const project = resolve(desktop, "..");
  const root = mkdtempSync(join(tmpdir(), "tw2tg-portable-overrides-"));
  t.after(() => {
    const resolved = realpathSync(root);
    assert.equal(dirname(resolved), realpathSync(tmpdir()));
    assert.ok(resolved.split(/[\\/]/).pop().startsWith("tw2tg-portable-overrides-"));
    rmSync(resolved, { recursive: true });
  });
  mkdirSync(join(root, "desktop", "src-tauri"), { recursive: true });
  cpSync(join(desktop, "scripts"), join(root, "desktop", "scripts"), { recursive: true });
  cpSync(join(desktop, "third-party"), join(root, "desktop", "third-party"), { recursive: true });
  cpSync(join(desktop, "src-tauri", "tauri.conf.json"), join(root, "desktop", "src-tauri", "tauri.conf.json"));
  cpSync(join(project, "extension"), join(root, "extension"), { recursive: true });
  for (const name of ["LICENSE", "THIRD_PARTY_NOTICES.md"]) cpSync(join(project, name), join(root, name));
  mkdirSync(join(root, "sidecar", "gallery-dl"), { recursive: true });
  writeFileSync(join(root, "sidecar", "gallery-dl", "gallery-dl.exe"), "fixture gallery");
  for (const name of readdirSync(join(desktop, "third-party", "gallery-dl"))) {
    if (name === "LICENSE" || name.startsWith("LICENSE.")) {
      cpSync(join(desktop, "third-party", "gallery-dl", name), join(root, "sidecar", "gallery-dl", name));
    }
  }
  const fixtureGalleryHash = createHash("sha256").update("fixture gallery").digest("hex");
  const fixturePinPath = join(root, "desktop", "scripts", "windows-external-assets.json");
  const fixturePins = JSON.parse(readFileSync(fixturePinPath, "utf8"));
  fixturePins.gallery.sha256 = fixtureGalleryHash;
  writeFileSync(fixturePinPath, `${JSON.stringify(fixturePins, null, 2)}\n`);
  const fixtureMetaPath = join(root, "desktop", "third-party", "gallery-dl", "metadata.json");
  const galleryMeta = JSON.parse(readFileSync(fixtureMetaPath, "utf8"));
  galleryMeta.asset_sha256 = fixtureGalleryHash;
  writeFileSync(fixtureMetaPath, `${JSON.stringify(galleryMeta, null, 2)}\n`);
  const inputs = join(root, "inputs");
  const worker = join(inputs, "worker");
  mkdirSync(worker, { recursive: true });
  writeFileSync(join(worker, "worker-marker"), "selected worker");
  const host = join(inputs, "selected-host.exe");
  const app = join(inputs, "selected-app.exe");
  writeFileSync(host, "selected host");
  writeFileSync(app, "selected app");
  const manifest = JSON.parse(readFileSync(join(root, "extension", "manifest.json"), "utf8"));
  const output = join(root, "dist-portable", "output");
  const run = (overrides = {}) => spawnSync(process.execPath, [join(root, "desktop", "scripts", "build-portable-windows.mjs")], {
    cwd: root, encoding: "utf8", timeout: 30000,
    env: { ...process.env, PORTABLE_OUTPUT_DIR: output, PORTABLE_PACKAGE_TYPE: "full",
      PORTABLE_ALLOW_BINARY_REUSE: "1", PORTABLE_SKIP_WORKER_SMOKE: "1", PORTABLE_APP_BINARY: app,
      PORTABLE_NATIVE_HOST_BINARY: host, PORTABLE_WORKER_DIRECTORY: worker,
      XARCHIVE_EXTENSION_ID: deriveExtensionIdFromManifestKey(manifest.key), ...overrides },
  });
  const privateTarget = join(root, "private", "sentinel"), link = join(root, "dist-portable", "junction");
  mkdirSync(privateTarget, { recursive: true }); mkdirSync(dirname(link), { recursive: true });
  const protectedMarker = join(privateTarget, "keep.txt"); writeFileSync(protectedMarker, "keep");
  symlinkSync(dirname(privateTarget), link, process.platform === "win32" ? "junction" : "dir");
  try {
    assert.equal(realpathSync(join(link, "sentinel")), realpathSync(privateTarget));
    assert.equal(dirname(dirname(realpathSync(privateTarget))), realpathSync(root));
    const refused = run({ PORTABLE_OUTPUT_DIR: join(link, "sentinel") });
    assert.notEqual(refused.status, 0);
    assert.match(refused.stderr, /dist-portable|escape/i);
    assert.equal(readFileSync(protectedMarker, "utf8"), "keep");
  } finally { unlinkSync(link); }
  const result = run();
  assert.equal(result.status, 0, result.stderr || result.stdout);
  assert.equal(existsSync(join(output, "extension", "tests")), false);
  assert.equal(existsSync(join(output, "extension", "package.json")), false);
  for (const file of await collectExtensionPackageFiles(join(root, "extension"))) {
    assert.deepEqual(readFileSync(join(output, "extension", file)), readFileSync(join(root, "extension", file)));
  }
  assert.equal(existsSync(join(root, "sidecar", "xarchive-downloader")), false);
  assert.equal(existsSync(join(root, "target", "release")), false);
  assert.equal(readFileSync(join(output, "sidecar", "xarchive-downloader", "worker-marker"), "utf8"), "selected worker");
  const hostName = process.platform === "win32" ? "xarchive-native-host.exe" : "xarchive-native-host";
  assert.equal(readFileSync(join(output, "native-host", hostName), "utf8"), "selected host");
  for (const name of ["LICENSE", "THIRD_PARTY_NOTICES.md"]) {
    assert.deepEqual(readFileSync(join(output, name)), readFileSync(join(root, name)));
  }
  const sentinel = join(output, "preserve-on-preflight-failure");
  writeFileSync(sentinel, "preserve");
  const overlappingWorker = join(root, "dist-portable", "selected-worker");
  mkdirSync(overlappingWorker);
  const overlappingMarker = join(overlappingWorker, "worker-marker");
  writeFileSync(overlappingMarker, "synthetic input");
  assert.equal(dirname(dirname(realpathSync(overlappingWorker))), realpathSync(root));
  const overlap = run({ PORTABLE_OUTPUT_DIR: overlappingWorker, PORTABLE_WORKER_DIRECTORY: overlappingWorker });
  assert.equal(readFileSync(overlappingMarker, "utf8"), "synthetic input", "refusal must preserve selected input");
  assert.notEqual(overlap.status, 0);
  assert.match(overlap.stderr, /overlap/i);
  const syntheticPrivate = join(root, "private", "source-link-target");
  mkdirSync(syntheticPrivate, { recursive: true });
  writeFileSync(join(syntheticPrivate, ".env"), "synthetic-only");
  const workerLink = join(worker, "linked-runtime");
  symlinkSync(syntheticPrivate, workerLink, process.platform === "win32" ? "junction" : "dir");
  try {
    const linkedInput = run();
    assert.notEqual(linkedInput.status, 0, "linked component input must be refused before replacing output");
    assert.match(linkedInput.stderr, /symbolic link|junction|reparse/i);
    assert.equal(readFileSync(sentinel, "utf8"), "preserve");
  } finally { unlinkSync(workerLink); }
  const workerAlias = join(inputs, "worker-alias");
  symlinkSync(worker, workerAlias, process.platform === "win32" ? "junction" : "dir");
  try {
    const linkedRoot = run({ PORTABLE_WORKER_DIRECTORY: workerAlias });
    assert.notEqual(linkedRoot.status, 0);
    assert.match(linkedRoot.stderr, /symbolic link|junction|reparse/i);
    assert.equal(readFileSync(sentinel, "utf8"), "preserve");
  } finally { unlinkSync(workerAlias); }
  const extensionPopup = join(root, "extension", "popup.js");
  unlinkSync(extensionPopup);
  const missingExtensionFile = run();
  assert.notEqual(missingExtensionFile.status, 0);
  assert.match(missingExtensionFile.stderr, /missing required file: popup\.js/);
  assert.equal(readFileSync(sentinel, "utf8"), "preserve");
  cpSync(join(project, "extension", "popup.js"), extensionPopup);
  mkdirSync(join(worker, "_internal"));
  writeFileSync(join(worker, "_internal", "python312.dll"), "fixture runtime");
  const missingPythonLicence = run();
  assert.notEqual(missingPythonLicence.status, 0);
  assert.equal(readFileSync(sentinel, "utf8"), "preserve");
  writeFileSync(join(worker, "LICENSE.Python.txt"), "fixture Python licence");
  writeFileSync(join(worker, "_internal", "libcrypto-3-x64.dll"), "fixture crypto runtime");
  const missingOpenSslLicence = run();
  assert.notEqual(missingOpenSslLicence.status, 0);
  assert.equal(readFileSync(sentinel, "utf8"), "preserve");
  writeFileSync(join(worker, "LICENSE.OpenSSL.txt"), "fixture OpenSSL licence");
  unlinkSync(join(root, "THIRD_PARTY_NOTICES.md"));
  const missing = run();
  assert.notEqual(missing.status, 0);
  assert.match(missing.stderr, /Required portable notice is missing/);
  assert.equal(readFileSync(sentinel, "utf8"), "preserve");
  cpSync(join(project, "THIRD_PARTY_NOTICES.md"), join(root, "THIRD_PARTY_NOTICES.md"));
  const galleryLicence = join(root, "sidecar", "gallery-dl", "LICENSE");
  unlinkSync(galleryLicence);
  const missingGalleryLicence = run();
  assert.notEqual(missingGalleryLicence.status, 0);
  assert.equal(readFileSync(sentinel, "utf8"), "preserve");
  cpSync(join(desktop, "third-party", "gallery-dl", "LICENSE"), galleryLicence);
  const pinPath = join(root, "desktop", "scripts", "windows-external-assets.json");
  const originalPins = readFileSync(pinPath);
  const changedPins = JSON.parse(originalPins.toString("utf8"));
  changedPins.gallery.version = "different-release";
  writeFileSync(pinPath, JSON.stringify(changedPins));
  const staleBinding = run();
  assert.notEqual(staleBinding.status, 0);
  assert.match(staleBinding.stderr, /licence metadata does not match/);
  assert.equal(readFileSync(sentinel, "utf8"), "preserve");
  writeFileSync(pinPath, originalPins);
  const aria = join(root, "sidecar", "aria2");
  mkdirSync(aria, { recursive: true });
  writeFileSync(join(aria, "aria2c.exe"), "selected aria2");
  const incompleteAria = run();
  assert.notEqual(incompleteAria.status, 0);
  assert.equal(readFileSync(sentinel, "utf8"), "preserve");
  const companions = ["AUTHORS", "COPYING", "LICENSE.OpenSSL", "README.mingw", "README.html", "NEWS", "ChangeLog"];
  for (const name of companions) writeFileSync(join(aria, name), `notice:${name}`);
  const bundledAria = run();
  assert.equal(bundledAria.status, 0, bundledAria.stderr || bundledAria.stdout);
  for (const name of companions) assert.equal(readFileSync(join(output, "sidecar", "aria2", name), "utf8"), `notice:${name}`);
  assert.deepEqual(readFileSync(join(output, "sidecar", "gallery-dl", "LICENSE")), readFileSync(join(desktop, "third-party", "gallery-dl", "LICENSE")));
  assert.equal(readFileSync(join(output, "sidecar", "xarchive-downloader", "LICENSE.Python.txt"), "utf8"), "fixture Python licence");
  assert.equal(readFileSync(join(output, "sidecar", "xarchive-downloader", "LICENSE.OpenSSL.txt"), "utf8"), "fixture OpenSSL licence");
  const core = join(root, "dist-portable", "core");
  const coreResult = run({ PORTABLE_PACKAGE_TYPE: "core", PORTABLE_OUTPUT_DIR: core });
  assert.equal(coreResult.status, 0, coreResult.stderr || coreResult.stdout);
  for (const name of ["LICENSE", "THIRD_PARTY_NOTICES.md"]) {
    assert.deepEqual(readFileSync(join(core, name)), readFileSync(join(root, name)));
  }
  assert.equal(existsSync(join(core, "native-host")), false);
  const unskipped = run({ PORTABLE_SKIP_WORKER_SMOKE: "0" });
  assert.notEqual(unskipped.status, 0, "packaging must fail when packaged worker executable is missing");
  assert.match(unskipped.stderr, /Packaged worker executable is missing/);
});

test("verifyPackagedWorker enforces --help exit 0 and protocol v2 ready handshake", (t) => {
  const dir = mkdtempSync(join(tmpdir(), "tw2tg-worker-smoke-"));
  t.after(() => rmSync(dir, { recursive: true, force: true }));
  assert.throws(() => verifyPackagedWorker(dir, { platform: "win32" }), /missing/);
  const exe = join(dir, "xarchive-downloader.exe");
  writeFileSync(exe, "stub-worker-binary");

  assert.throws(
    () =>
      verifyPackagedWorker(dir, {
        platform: "win32",
        spawnSyncImpl: () => ({ status: 1, stdout: "", stderr: "ImportError: attempted relative import" }),
      }),
    /--help exited with code 1.*ImportError/,
  );

  let callCount = 0;
  assert.throws(
    () =>
      verifyPackagedWorker(dir, {
        platform: "win32",
        spawnSyncImpl: () => {
          callCount += 1;
          return callCount === 1
            ? { status: 0, stdout: "usage: xarchive-downloader", stderr: "" }
            : { status: 0, stdout: JSON.stringify({ event: "failed", error_code: "BROKEN" }), stderr: "" };
        },
      }),
    /valid v2 ready frame/,
  );

  let okCalls = 0;
  const result = verifyPackagedWorker(dir, {
    platform: "win32",
    spawnSyncImpl: (_cmd, args, opts) => {
      okCalls += 1;
      if (args.includes("--help")) {
        return { status: 0, stdout: "usage: xarchive-downloader", stderr: "" };
      }
      assert.match(opts.input, /"cmd":"hello"/);
      assert.match(opts.input, /"cmd":"shutdown"/);
      return {
        status: 0,
        stdout: `${JSON.stringify({ event: "ready", protocol_version: 2, capabilities: ["extract_media_plan", "discover"] })}\n`,
        stderr: "",
      };
    },
  });
  assert.equal(okCalls, 2);
  assert.equal(result.workerExe, exe);
  assert.deepEqual(result.capabilities, ["extract_media_plan", "discover"]);
});
