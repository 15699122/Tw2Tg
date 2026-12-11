#!/usr/bin/env node
/**
 * Release readiness gate:
 * 1. Verifies version alignment across Cargo.toml, package.json, desktop/package.json,
 *    desktop/src-tauri/tauri.conf.json, extension/package.json, and extension/manifest.json.
 * 2. Runs docs-audit.mjs and check-architecture.mjs.
 */
import fs from "node:fs";
import path from "node:path";
import { execFileSync } from "node:child_process";

const root = process.cwd();

function readJson(rel) {
  return JSON.parse(fs.readFileSync(path.join(root, rel), "utf8"));
}

const cargoToml = fs.readFileSync(path.join(root, "Cargo.toml"), "utf8");
const cargoVersionMatch = cargoToml.match(/^version\s*=\s*"([^"]+)"/m);
if (!cargoVersionMatch) {
  console.error("FAIL: could not read workspace version from Cargo.toml");
  process.exit(1);
}
const expectedVersion = cargoVersionMatch[1];

const versionSources = [
  ["package.json", readJson("package.json").version],
  ["desktop/package.json", readJson("desktop/package.json").version],
  ["desktop/src-tauri/tauri.conf.json", readJson("desktop/src-tauri/tauri.conf.json").version],
  ["extension/package.json", readJson("extension/package.json").version],
  ["extension/manifest.json", readJson("extension/manifest.json").version],
];

let failed = false;
for (const [file, actual] of versionSources) {
  if (actual !== expectedVersion) {
    console.error(`FAIL: version mismatch in ${file}: expected ${expectedVersion}, got ${actual}`);
    failed = true;
  }
}

if (!failed) {
  console.log(`PASS: all product version sources aligned at ${expectedVersion}`);
}

for (const script of ["scripts/docs-audit.mjs", "scripts/check-architecture.mjs"]) {
  try {
    execFileSync(process.execPath, [path.join(root, script)], {
      cwd: root,
      stdio: "inherit",
    });
  } catch {
    failed = true;
  }
}

if (failed) {
  process.exit(1);
}
console.log("PASS: release readiness checks succeeded");
