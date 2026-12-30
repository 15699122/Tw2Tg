#!/usr/bin/env node
/**
 * Release readiness gate:
 * 1. Verifies version alignment across Cargo.toml, desktop/src-tauri/Cargo.toml,
 *    desktop/src-tauri/tauri.conf.json, package.json, desktop/package.json,
 *    and desktop/src/main.jsx.
 * 2. Verifies docs/release/notes/v<version>.md exists and is non-empty.
 * 3. Runs cargo check --locked, node scripts/docs-audit.mjs, and node scripts/check-architecture.mjs.
 */
import fs from "node:fs";
import path from "node:path";
import { execFileSync } from "node:child_process";
import { pathToFileURL } from "node:url";

function readText(rootDir, rel) {
  return fs.readFileSync(path.join(rootDir, rel), "utf8");
}

function readJson(rootDir, rel) {
  return JSON.parse(readText(rootDir, rel));
}

export function extractWorkspaceVersion(cargoToml) {
  const match = cargoToml.match(/^version\s*=\s*"([^"]+)"/m);
  return match ? match[1] : null;
}

export function extractDesktopCargoVersion(desktopCargoToml, workspaceVersion) {
  if (/^version\.workspace\s*=\s*true\b/m.test(desktopCargoToml)) {
    return workspaceVersion;
  }
  const match = desktopCargoToml.match(/^version\s*=\s*"([^"]+)"/m);
  return match ? match[1] : null;
}

export function extractMainJsxVersion(mainJsx) {
  const match = mainJsx.match(/app_version\s*:\s*"([^"]+)"/);
  return match ? match[1] : null;
}

export function checkVersionConsistency(rootDir) {
  const errors = [];
  const cargoToml = readText(rootDir, "Cargo.toml");
  const expectedVersion = extractWorkspaceVersion(cargoToml);
  if (!expectedVersion) {
    return {
      ok: false,
      version: null,
      errors: ["Could not read workspace version from Cargo.toml"],
    };
  }

  const desktopCargoToml = readText(rootDir, "desktop/src-tauri/Cargo.toml");
  const mainEntryRel = fs.existsSync(path.join(rootDir, "desktop/src/main.tsx"))
    ? "desktop/src/main.tsx"
    : "desktop/src/main.jsx";
  const mainEntry = readText(rootDir, mainEntryRel);

  const sources = [
    ["desktop/src-tauri/Cargo.toml", extractDesktopCargoVersion(desktopCargoToml, expectedVersion)],
    ["desktop/src-tauri/tauri.conf.json", readJson(rootDir, "desktop/src-tauri/tauri.conf.json").version],
    ["package.json", readJson(rootDir, "package.json").version],
    ["desktop/package.json", readJson(rootDir, "desktop/package.json").version],
    [mainEntryRel, extractMainJsxVersion(mainEntry)],
  ];

  for (const [file, actual] of sources) {
    if (actual !== expectedVersion) {
      errors.push(`Version mismatch in ${file}: expected ${expectedVersion}, got ${actual ?? "<missing>"}`);
    }
  }

  return {
    ok: errors.length === 0,
    version: expectedVersion,
    errors,
  };
}

export function checkReleaseNotesExist(rootDir, version) {
  const notesDir = path.join(rootDir, "docs", "release", "notes");
  const exactRel = path.posix.join("docs", "release", "notes", `v${version}.md`);
  const exactFull = path.join(rootDir, exactRel);
  if (fs.existsSync(exactFull)) {
    const content = fs.readFileSync(exactFull, "utf8").trim();
    if (!content) {
      return { ok: false, relPath: exactRel, error: `Release notes file is empty: ${exactRel}` };
    }
    return { ok: true, relPath: exactRel, error: null };
  }
  if (fs.existsSync(notesDir)) {
    const prePrefix = `v${version}-pre`;
    const preMatches = fs
      .readdirSync(notesDir)
      .filter((name) => name.startsWith(prePrefix) && name.endsWith(".md"))
      .sort();
    if (preMatches.length > 0) {
      const latest = preMatches[preMatches.length - 1];
      const relPath = path.posix.join("docs", "release", "notes", latest);
      const content = fs.readFileSync(path.join(notesDir, latest), "utf8").trim();
      if (!content) {
        return { ok: false, relPath, error: `Release notes file is empty: ${relPath}` };
      }
      return { ok: true, relPath, error: null };
    }
  }
  return { ok: false, relPath: exactRel, error: `Missing release notes: ${exactRel}` };
}

function defaultRunCommand(cmd, args, cwd) {
  execFileSync(cmd, args, { cwd, stdio: "inherit" });
}

export function runReleaseReadinessCheck({
  rootDir = process.cwd(),
  runCommand = defaultRunCommand,
  skipCargoCheck = false,
  log = console.log,
  errorLog = console.error,
} = {}) {
  const errors = [];

  const versionResult = checkVersionConsistency(rootDir);
  if (!versionResult.ok) {
    for (const err of versionResult.errors) {
      errorLog(`FAIL: ${err}`);
      errors.push(err);
    }
  } else {
    log(`PASS: all product version sources aligned at ${versionResult.version}`);
  }

  if (versionResult.version) {
    const notesResult = checkReleaseNotesExist(rootDir, versionResult.version);
    if (!notesResult.ok) {
      errorLog(`FAIL: ${notesResult.error}`);
      errors.push(notesResult.error);
    } else {
      log(`PASS: release notes present (${notesResult.relPath})`);
    }
  }

  const commands = [];
  if (!skipCargoCheck) {
    commands.push({ label: "cargo check --locked", cmd: "cargo", args: ["check", "--locked"] });
  }
  commands.push(
    { label: "node scripts/docs-audit.mjs", cmd: process.execPath, args: [path.join(rootDir, "scripts/docs-audit.mjs")] },
    { label: "node scripts/check-architecture.mjs", cmd: process.execPath, args: [path.join(rootDir, "scripts/check-architecture.mjs")] },
  );

  for (const step of commands) {
    try {
      runCommand(step.cmd, step.args, rootDir);
      log(`PASS: ${step.label}`);
    } catch (err) {
      const msg = `Command failed: ${step.label}${err?.message ? ` (${err.message})` : ""}`;
      errorLog(`FAIL: ${msg}`);
      errors.push(msg);
    }
  }

  return { ok: errors.length === 0, version: versionResult.version, errors };
}

const isMain = process.argv[1] && import.meta.url === pathToFileURL(path.resolve(process.argv[1])).href;
if (isMain) {
  const skipCargoCheck = process.argv.includes("--skip-cargo");
  const result = runReleaseReadinessCheck({ skipCargoCheck });
  if (!result.ok) {
    process.exit(1);
  }
  console.log("PASS: release readiness checks succeeded");
}
