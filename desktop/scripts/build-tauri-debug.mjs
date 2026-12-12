import { copyFileSync, existsSync } from "node:fs";
import { spawnSync } from "node:child_process";
import { join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { resolveChannel } from "./build-tauri.mjs";

const desktopDir = resolve(fileURLToPath(new URL("..", import.meta.url)));
const projectRoot = resolve(desktopDir, "..");
const tauriCli = fileURLToPath(new URL("../../node_modules/@tauri-apps/cli/tauri.js", import.meta.url));

let channel;
try {
  channel = process.env.XARCHIVE_RELEASE_CHANNEL?.trim()
    ? resolveChannel(process.env)
    : (process.env.XARCHIVE_RELEASE_TAG?.trim() ? resolveChannel(process.env) : "prerelease");
} catch (error) {
  console.error(`release channel could not be resolved: ${error.message}`);
  process.exit(1);
}

console.log(`Building debug variant (features=debug-tools) with XARCHIVE_RELEASE_CHANNEL=${channel}`);
const result = spawnSync(
  process.execPath,
  [tauriCli, "build", "--features", "debug-tools", ...process.argv.slice(2)],
  {
    cwd: desktopDir,
    env: {
      ...process.env,
      XARCHIVE_RELEASE_CHANNEL: channel,
    },
    stdio: "inherit",
  },
);

if (result.error) throw result.error;
if (result.status !== 0) {
  process.exit(result.status === null ? 1 : result.status);
}

const exeName = process.platform === "win32" ? "xarchive-desktop.exe" : "xarchive-desktop";
const debugExeName = process.platform === "win32" ? "xarchive-desktop_debug.exe" : "xarchive-desktop_debug";
const builtExe = join(projectRoot, "target", "release", exeName);
const debugExe = join(projectRoot, "target", "release", debugExeName);

if (!existsSync(builtExe)) {
  console.error(`Expected debug-variant executable was not generated: ${builtExe}`);
  process.exit(1);
}

copyFileSync(builtExe, debugExe);
console.log(`Staged debug variant executable: ${debugExe}`);
