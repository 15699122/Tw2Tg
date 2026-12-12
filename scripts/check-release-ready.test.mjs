import test from "node:test";
import assert from "node:assert/strict";
import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import {
  checkReleaseNotesExist,
  checkVersionConsistency,
  runReleaseReadinessCheck,
} from "./check-release-ready.mjs";

function writeFile(root, rel, content) {
  const full = path.join(root, rel);
  fs.mkdirSync(path.dirname(full), { recursive: true });
  fs.writeFileSync(full, content, "utf8");
}

function createFixture(version = "0.3.1", overrides = {}) {
  const root = fs.mkdtempSync(path.join(os.tmpdir(), "xarchive-release-ready-"));
  writeFile(root, "Cargo.toml", overrides.cargoToml ?? `[workspace.package]\nversion = "${version}"\n`);
  writeFile(
    root,
    "desktop/src-tauri/Cargo.toml",
    overrides.desktopCargoToml ?? `[package]\nname = "xarchive-desktop"\nversion.workspace = true\n`,
  );
  writeFile(
    root,
    "desktop/src-tauri/tauri.conf.json",
    JSON.stringify({ version: overrides.tauriVersion ?? version }),
  );
  writeFile(root, "package.json", JSON.stringify({ version: overrides.rootPkgVersion ?? version }));
  writeFile(root, "desktop/package.json", JSON.stringify({ version: overrides.desktopPkgVersion ?? version }));
  writeFile(
    root,
    "desktop/src/main.jsx",
    overrides.mainJsx ?? `const initialStatus = { app_name: "XArchive", app_version: "${version}" };\n`,
  );
  if (overrides.includeNotes !== false) {
    writeFile(root, `docs/release/notes/v${version}.md`, overrides.notesContent ?? `# XArchive v${version}\n`);
  }
  return root;
}

test("checkVersionConsistency passes when all 6 sources align", () => {
  const root = createFixture("0.3.1");
  try {
    const res = checkVersionConsistency(root);
    assert.equal(res.ok, true);
    assert.equal(res.version, "0.3.1");
    assert.deepEqual(res.errors, []);
  } finally {
    fs.rmSync(root, { recursive: true, force: true });
  }
});

test("checkVersionConsistency detects mismatches in desktop Cargo.toml and main.jsx", () => {
  const root = createFixture("0.3.1", {
    desktopCargoToml: `[package]\nname = "xarchive-desktop"\nversion = "0.3.0"\n`,
    mainJsx: `const initialStatus = { app_name: "XArchive", app_version: "0.2.9" };\n`,
  });
  try {
    const res = checkVersionConsistency(root);
    assert.equal(res.ok, false);
    assert.equal(res.errors.length, 2);
    assert.match(res.errors[0], /desktop\/src-tauri\/Cargo\.toml/);
    assert.match(res.errors[1], /desktop\/src\/main\.jsx/);
  } finally {
    fs.rmSync(root, { recursive: true, force: true });
  }
});

test("checkReleaseNotesExist fails when notes file is missing or empty", () => {
  const missingRoot = createFixture("0.3.1", { includeNotes: false });
  const emptyRoot = createFixture("0.3.1", { notesContent: "   \n" });
  try {
    assert.equal(checkReleaseNotesExist(missingRoot, "0.3.1").ok, false);
    assert.equal(checkReleaseNotesExist(emptyRoot, "0.3.1").ok, false);
  } finally {
    fs.rmSync(missingRoot, { recursive: true, force: true });
    fs.rmSync(emptyRoot, { recursive: true, force: true });
  }
});

test("runReleaseReadinessCheck invokes cargo check, docs-audit, and check-architecture", () => {
  const root = createFixture("0.3.1");
  const executed = [];
  try {
    const res = runReleaseReadinessCheck({
      rootDir: root,
      runCommand: (cmd, args) => executed.push([cmd, ...args]),
      log: () => {},
      errorLog: () => {},
    });
    assert.equal(res.ok, true);
    assert.equal(executed.length, 3);
    assert.deepEqual(executed[0], ["cargo", "check", "--locked"]);
    assert.match(executed[1][1], /docs-audit\.mjs$/);
    assert.match(executed[2][1], /check-architecture\.mjs$/);
  } finally {
    fs.rmSync(root, { recursive: true, force: true });
  }
});

test("runReleaseReadinessCheck reports failure when a gate command throws", () => {
  const root = createFixture("0.3.1");
  try {
    const res = runReleaseReadinessCheck({
      rootDir: root,
      runCommand: (cmd) => {
        if (cmd === "cargo") throw new Error("lockfile out of date");
      },
      log: () => {},
      errorLog: () => {},
    });
    assert.equal(res.ok, false);
    assert.equal(res.errors.length, 1);
    assert.match(res.errors[0], /cargo check --locked/);
  } finally {
    fs.rmSync(root, { recursive: true, force: true });
  }
});
