import test from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";

const mainSource = readFileSync(new URL("../src/main.tsx", import.meta.url), "utf8");
const settingsSource = readFileSync(new URL("../src/pages/settings-page.tsx", import.meta.url), "utf8");
const jobsSource = readFileSync(new URL("../src/pages/download-jobs-page.tsx", import.meta.url), "utf8");
const configSource = readFileSync(new URL("../src/pages/download-config-page.tsx", import.meta.url), "utf8");
const storageSource = readFileSync(new URL("../src/pages/storage-page.tsx", import.meta.url), "utf8");
const uiStateSource = readFileSync(new URL("../src/lib/ui-state.ts", import.meta.url), "utf8");
const bootstrapSource = readFileSync(new URL("../src/bootstrap.ts", import.meta.url), "utf8");
const indexSource = readFileSync(new URL("../index.html", import.meta.url), "utf8");
const styleSource = readFileSync(new URL("../src/style.css", import.meta.url), "utf8");
const releaseWorkflowSource = readFileSync(new URL("../../.github/workflows/windows-release.yml", import.meta.url), "utf8").replace(/\r\n/g, "\n");
const wdioConfigSource = readFileSync(new URL("../wdio.conf.mjs", import.meta.url), "utf8");

test("frontend bootstrap reports startup stages and uncaught failures", () => {
  assert.match(bootstrapSource, /installFrontendBootstrap/);
  assert.match(bootstrapSource, /unhandledrejection/);
  assert.match(bootstrapSource, /startup_timeout/);
  assert.match(mainSource, /react_mount_started/);
  assert.match(mainSource, /initial_ipc_settled/);
  assert.doesNotMatch(mainSource, /setStartupState\("initial_ipc_(started|settled)"\)/);
});

test("theme preference is persisted through the Rust authority and applied through shared tokens", () => {
  const commandsSource = readFileSync(new URL("../src-tauri/src/commands/settings/appearance.rs", import.meta.url), "utf8");
  const hostSource = readFileSync(new URL("../src-tauri/src/lib.rs", import.meta.url), "utf8");
  const themeLoad = mainSource.search(/invoke(?:<[^>]+>)?\("get_theme_preference"\)/);
  const reactMount = mainSource.search(/createRoot\(/);
  assert.ok(themeLoad >= 0 && reactMount > themeLoad, "theme preference must load before React mounts");
  assert.match(mainSource, /Promise\.race\(\[themePreferenceRead, themePreferenceTimeout\]\)/);
  assert.match(mainSource, /loadThemePreference\([\s\S]*Promise\.race\(\[themePreferenceRead, themePreferenceTimeout\]\)/);
  assert.match(mainSource, /invoke(?:<[^>]+>)?\("save_theme_preference", \{ theme \}\)/);
  assert.match(mainSource, /applyThemePreference\(root, themePreference\)/);
  assert.match(settingsSource, /value: "system", label: "系统"/);
  assert.match(settingsSource, /value: "light", label: "浅色"/);
  assert.match(settingsSource, /value: "dark", label: "深色"/);
  assert.match(commandsSource, /enum ThemePreference[\s\S]*System,[\s\S]*Light,[\s\S]*Dark/);
  assert.match(commandsSource, /set_setting\(THEME_SETTINGS_KEY/);
  assert.match(hostSource, /get_theme_preference/);
  assert.match(hostSource, /save_theme_preference/);
  assert.match(styleSource, /--surface-subtle/);
  assert.match(styleSource, /\[data-theme="dark"\]/);
});

test("index.html keeps a non-React startup fallback", () => {
  assert.match(indexSource, /id="startup-fallback"/);
  assert.match(indexSource, /正在启动 XArchive/);
  assert.match(indexSource, /前端资源加载失败/);
  assert.match(indexSource, /启动超时/);
});

test("frontend diagnostics use the restricted Rust logging command", () => {
  assert.match(bootstrapSource, /log_frontend_event/);
  assert.match(readFileSync(new URL("../src-tauri/src/commands/logs.rs", import.meta.url), "utf8"), /FrontendDiagnosticEvent/);
});

test("native smoke collects startup evidence before asserting dashboard content", () => {
  const smokeSource = readFileSync(new URL("../e2e/specs/dashboard.e2e.mjs", import.meta.url), "utf8");
  const supportSource = readFileSync(new URL("../e2e/support/native-startup.mjs", import.meta.url), "utf8");
  assert.match(smokeSource, /react_mount_completed/);
  assert.match(supportSource, /document\.readyState/);
  assert.match(supportSource, /xarchiveStartup/);
  assert.match(supportSource, /startup-failure\.png/);
  assert.match(smokeSource, /captureReadinessFailure/);
  // WQ-P0-WHITE-04C: session 建立瞬间的初始 target 快照必须在等待应用
  // 文档之前写入诊断目录，否则 target-attachment 诊断缺少第一份证据。
  assert.match(smokeSource, /snapshotSessionStart/);
  assert.match(supportSource, /session-start\.json/);
  assert.match(supportSource, /browser\.capabilities/);
});

test("WDIO Windows driver configuration is explicit and overridable", () => {
  // Driver acquisition stays opt-out (`=0` disables) so a validation run can
  // pin a prepared driver, while the release workflow passes the explicit
  // opt-out for both switches. See docs/development/setup.md.
  assert.match(wdioConfigSource, /WDIO_AUTO_INSTALL_TAURI_DRIVER !== "0"/);
  assert.match(wdioConfigSource, /WDIO_AUTO_DOWNLOAD_EDGE_DRIVER !== "0"/);
  assert.match(releaseWorkflowSource, /WDIO_AUTO_INSTALL_TAURI_DRIVER: "0"/);
  assert.match(releaseWorkflowSource, /WDIO_AUTO_DOWNLOAD_EDGE_DRIVER: "0"/);
  assert.match(wdioConfigSource, /EDGEDRIVER_VERSION/);
  assert.match(wdioConfigSource, /edgeDriverVersion/);
  assert.match(wdioConfigSource, /TAURI_DRIVER_PATH/);
  assert.match(wdioConfigSource, /tauriDriverPath/);
  assert.match(wdioConfigSource, /EDGEDRIVER_PATH/);
  assert.match(wdioConfigSource, /nativeDriverPath/);
  assert.match(wdioConfigSource, /WEBVIEW2_BROWSER_EXECUTABLE_FOLDER/);
  assert.match(wdioConfigSource, /env: \{ WEBVIEW2_BROWSER_EXECUTABLE_FOLDER: fixedRuntimeFolder \}/);
  // WQ-ENG-09b-ORD reviewed recipe: direct msedgedriver mode skips the
  // tauri-service and addresses the recipe-started driver itself.
  assert.match(wdioConfigSource, /WDIO_DIRECT_DRIVER === "1"/);
  assert.match(wdioConfigSource, /services: directDriver \? \[\]/);
  // WQ-P0-WHITE-04B: @wdio/tauri-service 的日志捕获读取 WDIO config 的
  // outputDir（service 选项 logDir 只在 standalone 路径生效），必须显式
  // 指向 WDIO_LOG_DIR，否则日志落到 desktop/logs。
  assert.match(wdioConfigSource, /outputDir: logDir/);
});

test("independent Windows WDIO preserves preflight and failure diagnostics", () => {
  assert.match(releaseWorkflowSource, /Windows UI readiness preflight/);
  assert.match(releaseWorkflowSource, /windows-ui-readiness-preflight\.ps1/);
  assert.match(releaseWorkflowSource, /if: always\(\)/);
  assert.match(releaseWorkflowSource, /Final executable UI readiness gate failed/);
  assert.match(releaseWorkflowSource, /Create application-only 7z archive/);
  assert.match(releaseWorkflowSource, /webdriver-tools/);
  // WQ-P0-WHITE-01D: 隔离检查对应用/driver 残留必须 FAIL 并写入诊断，
  // msedgewebview2 后台活动只作为诊断信息。
  assert.match(releaseWorkflowSource, /isolation-failure\.txt/);
  assert.match(releaseWorkflowSource, /residual app\/driver processes before gate/);
  // WQ-P0-WHITE-04B: gate 通过但没有任何非空 *.log 时同样判 FAIL，
  // 不再依赖 Copy-Item -ErrorAction SilentlyContinue 掩盖日志缺失。
  assert.match(releaseWorkflowSource, /log-capture-status\.txt/);
  assert.match(releaseWorkflowSource, /WDIO log capture contract violated/);
});

test("release asset integrity gates upload, while independent WDIO consumes this run's executable", () => {
  const buildJob = releaseWorkflowSource.match(/^  build-windows:\n[\s\S]*?(?=^  publish-release:)/m)?.[0];
  const publishJob = releaseWorkflowSource.match(/^  publish-release:\n[\s\S]*?(?=^  validate-wdio:)/m)?.[0];
  const [_, validate] = releaseWorkflowSource.split(/^  validate-wdio:\s*$/m);
  assert.ok(buildJob && publishJob, "build and publication must remain separate jobs");
  assert.ok(validate);
  const verifyChecksumsActionSource = readFileSync(new URL("../../.github/actions/verify-release-checksums/action.yml", import.meta.url), "utf8").replace(/\r\n/g, "\n");
  assert.match(buildJob, /Verify complete release assets before upload/);
  assert.match(buildJob, /uses: \.\/\.github\/actions\/verify-release-checksums/);
  assert.match(verifyChecksumsActionSource, /Release asset\/manifest mismatch/);
  assert.match(verifyChecksumsActionSource, /SHA256SUMS mismatch/);
  assert.match(verifyChecksumsActionSource, /Manifest source SHA mismatch/);
  assert.match(verifyChecksumsActionSource, /Incomplete release manifest/);
  assert.match(verifyChecksumsActionSource, /Unexpected publication inventory/);
  assert.ok(buildJob.indexOf("Verify complete release assets before upload") < buildJob.indexOf("Stage verified publication inventory"));
  assert.match(releaseWorkflowSource, /^permissions:\n  contents: read/m);
  assert.doesNotMatch(buildJob, /gh release (create|upload)/);
  assert.match(publishJob, /needs: build-windows/);
  assert.match(publishJob, /if: needs\.build-windows\.result == 'success'/);
  assert.match(publishJob, /permissions:\n\s+contents: write/);
  assert.match(publishJob, /Verify publication identity and all digests/);
  assert.match(publishJob, /Publish without overwriting existing assets/);
  assert.match(publishJob, /Release asset already exists/);
  assert.doesNotMatch(publishJob, /--clobber/);
  assert.doesNotMatch(buildJob, /npm run test:e2e:windows/);
  assert.match(validate, /needs: build-windows/);
  assert.match(validate, /needs\.build-windows\.result == 'success'/);
  assert.match(validate, /Set diagnostic directory/);
  assert.doesNotMatch(validate.split(/^    steps:/m)[0], /runner\.temp/);
  assert.match(validate, /actions\/download-artifact@v8/);
  assert.match(validate, /wdio-input-\$\{\{ github\.run_id \}\}/);
  assert.match(validate, /identity\.source_sha -ne \$source/);
  assert.match(validate, /Downloaded executable SHA-256 mismatch/);
  assert.match(validate, /WDIO_APP_BINARY=\$exe/);
  assert.match(validate, /if: always\(\)/);
  assert.match(validate, /if-no-files-found: error/);
  assert.match(validate, /status = if .*'PASS'.*'FAIL'.*'BLOCKED'.*'NOT_RUN'/);
  assert.match(validate, /result\.json/);
  assert.match(validate, /diagnostics_upload\.outcome/);
});

test("pre-release explicitly dispatches the tagged Windows build", () => {
  const preRelease = readFileSync(new URL("../../.github/workflows/pre-release.yml", import.meta.url), "utf8");
  assert.match(preRelease, /gh release create "\$RELEASE_TAG"/);
  assert.match(preRelease, /gh workflow run windows-release\.yml --ref "\$RELEASE_TAG"/);
});

test("the release gate uses the direct msedgedriver recipe and an executable driver path", () => {
  // WQ-ENG-09b-ORD reviewed recipe: tauri-driver never forwards
  // `tauri:options.application` to webdriver 9.x, so the hosted gate must start
  // the pinned msedgedriver itself and connect directly. The v0.2.0-pre.12
  // rehearsal (run 36557205185) failed with a blank application document for
  // exactly this reason.
  assert.match(releaseWorkflowSource, /WDIO_DIRECT_DRIVER: "1"/);
  assert.match(releaseWorkflowSource, /WDIO_DIRECT_DRIVER_PORT: "4445"/);
  assert.match(releaseWorkflowSource, /--port=\$env:WDIO_DIRECT_DRIVER_PORT", "--verbose"/);
  assert.match(releaseWorkflowSource, /\[direct-driver\] msedgedriver pid=/);
  assert.match(releaseWorkflowSource, /--integrity Medium/);
  assert.match(releaseWorkflowSource, /gsudo SHA-256 mismatch/);
  // The toolchain step must export the executable: the service spawns this
  // value, and a directory produced `spawn ...\\tauri-driver\\bin ENOENT` in the
  // v0.2.0-pre.11 rehearsal (run 36553596970).
  assert.match(
    releaseWorkflowSource,
    /TAURI_DRIVER_PATH=\$\(Join-Path \$tauriPath 'tauri-driver\.exe'\)/,
  );
});

test("the WDIO service banner fix is wired for clean installs", () => {
  const rootPackageSource = readFileSync(new URL("../../package.json", import.meta.url), "utf8");
  const desktopPackageSource = readFileSync(new URL("../package.json", import.meta.url), "utf8");
  assert.match(rootPackageSource, /"postinstall": "node desktop\/scripts\/patch-wdio-tauri-service\.mjs"/);
  assert.match(desktopPackageSource, /"pretest:e2e": "node scripts\/patch-wdio-tauri-service\.mjs"/);
  assert.match(desktopPackageSource, /"pretest:e2e:windows": "node scripts\/patch-wdio-tauri-service\.mjs"/);
  assert.match(desktopPackageSource, /"pretest:e2e:windows:advanced": "node scripts\/patch-wdio-tauri-service\.mjs"/);
  const patchScriptSource = readFileSync(new URL("../scripts/patch-wdio-tauri-service.mjs", import.meta.url), "utf8");
  assert.match(patchScriptSource, /\(\?:MSEdgeDriver\|Microsoft Edge WebDriver\)/);
  assert.match(patchScriptSource, /already-patched/);
});

test("Windows readiness preflight records the Edge driver banner compatibility", () => {
  const preflightSource = readFileSync(new URL("../scripts/windows-ui-readiness-preflight.ps1", import.meta.url), "utf8");
  assert.match(preflightSource, /msedgedriver_banner_accepted/);
  assert.match(preflightSource, /Microsoft Edge WebDriver/);
  assert.match(preflightSource, /MSEdgeDriver/);
  assert.match(preflightSource, /@wdio\/tauri-service 1\.4\.0/);
});

test("Linux Edge banner helper keeps the service limitation explicit", () => {
  const helperSource = readFileSync(new URL("../scripts/edge-driver-banner.mjs", import.meta.url), "utf8");
  assert.match(helperSource, /WDIO_TAURI_SERVICE_VERSION = "1\.4\.0"/);
  assert.match(helperSource, /MSEdgeDriver \(\[\\d\.\]\+\)/);
  assert.match(helperSource, /Microsoft Edge WebDriver/);
  assert.match(helperSource, /test infrastructure only/);
});

test("account batch page wires durable controls", () => {
  const batchesSource = readFileSync(new URL("../src/pages/batches-page.tsx", import.meta.url), "utf8");
  assert.match(mainSource, /BatchesPage/);
  assert.match(mainSource, /invoke\("create_account_batch"/);
  assert.match(mainSource, /invoke\(command, \{ batchId \}\)/);
  assert.match(mainSource, /window\.setInterval/);
  assert.match(mainSource, /invoke(?:<[^>]+>)?\("list_jobs", \{ limit: 20 \}\)/);
  assert.match(mainSource, /invoke(?:<[^>]+>)?\("list_account_batches", \{ limit: 20 \}\)/);
  assert.match(batchesSource, /metadata_output: outputSettings/);
  assert.match(mainSource, /invoke(?:<[^>]+>)?\("get_metadata_output_settings"\)/);
  assert.match(mainSource, /window\.clearInterval/);
  assert.match(batchesSource, /pause_account_batch/);
  assert.match(batchesSource, /resume_account_batch/);
  assert.match(batchesSource, /cancel_account_batch/);
  assert.match(batchesSource, /retry_account_batch/);
  assert.match(batchesSource, /不显示百分比/);
});

test("failed jobs expose their durable error code and message", () => {
  const sharedSource = readFileSync(new URL("../src/pages/shared.tsx", import.meta.url), "utf8");
  assert.match(sharedSource, /job\.last_error_code/);
  assert.match(sharedSource, /job\.last_error_message/);
});

test("main.jsx wires the clipboard command through the Rust backend", () => {
  assert.match(mainSource, /invoke\("copy_text_to_clipboard"/);
});

test("main.jsx loads the real sidecar path instead of a static label", () => {
  assert.match(mainSource, /invoke(?:<[^>]+>)?\("get_sidecar_path"/);
  assert.match(settingsSource, /CopyablePath label="gallery-dl 可执行文件"/);
  assert.doesNotMatch(mainSource, /便携目录 \/ sidecar \/ gallery-dl/);
});

test("main.jsx drops the aria2 multi-version picker semantics", () => {
  assert.doesNotMatch(mainSource, /list_aria2_releases/);
  assert.doesNotMatch(mainSource, /aria2Releases/);
  assert.match(mainSource, /validate_aria2_path/);
  assert.match(mainSource, /save_aria2_path/);
});

test("main.jsx routes the sidebar extension state through the explicit mapping", () => {
  assert.match(mainSource, /ExtensionConnectionStatus/);
  assert.match(
    mainSource,
    /function Sidebar\(\{[^}]*extension, extensionBusy, initialLoad[^}]*\}(?::\s*\w+)?\)/s,
  );
  assert.match(mainSource, /<ExtensionConnectionStatus[^>]*checking=\{extensionBusy\}/);
  assert.doesNotMatch(mainSource, /loading=\{initialLoad \|\| extension\.browser_connection === "unknown"\}/);
});

test("ui-state.js keeps the extension state contract local", () => {
  assert.match(uiStateSource, /export function extensionSidebarState/);
  assert.match(uiStateSource, /文件缺失/);
  assert.match(uiStateSource, /not_loaded/);
});

test("settings page exposes executable selection and the external Extension source", () => {
  assert.match(mainSource, /invoke(?:<[^>]+>)?\("save_gallery_dl_path"/);
  assert.match(mainSource, /validate_gallery_dl_path/);
  assert.match(mainSource, /@tauri-apps\/plugin-dialog/);
  assert.doesNotMatch(mainSource, /invoke\("import_extension_directory"/);
  // gallery-dl path is only rendered when a path is configured; the empty state
  // is an absent CopyablePath rather than a literal "未检测到" line.
  assert.match(settingsSource, /<CopyablePath label="gallery-dl 可执行文件"/);
  assert.doesNotMatch(settingsSource, /未检测到 gallery-dl 可执行文件/);
  assert.doesNotMatch(settingsSource, /gallery-dl-path/);
  assert.doesNotMatch(settingsSource, /Core Package 外部 gallery-dl/);
  assert.match(settingsSource, /Extension/);
  assert.doesNotMatch(settingsSource, /导入本地 Extension/);
});

test("download config page keeps aria2 actions without an editable path input", () => {
  assert.match(configSource, /自定义 aria2 路径/);
  assert.match(configSource, /下载并安装/);
  assert.match(mainSource, /validate_aria2_path/);
  assert.match(mainSource, /save_aria2_path/);
  assert.doesNotMatch(configSource, /id="aria2-custom-path"/);
});

test("settings page exposes the Core Bootstrap status boundary", () => {
  assert.match(mainSource, /invoke(?:<[^>]+>)?\("get_component_bootstrap_status"/);
  assert.match(settingsSource, /Core Bootstrap/);
  assert.match(settingsSource, /固定 catalog 校验的本地组件版本/);
});

test("dashboard and shared status layout expose the intended UI contracts", () => {
  const dashboardSource = readFileSync(new URL("../src/pages/dashboard-page.tsx", import.meta.url), "utf8");
  const sharedSource = readFileSync(new URL("../src/pages/shared.tsx", import.meta.url), "utf8");
  assert.equal((dashboardSource.match(/batch-kpi-cell/g) || []).length, 5);
  assert.match(sharedSource, /className="status-copy"/);
  assert.doesNotMatch(sharedSource, /className="status-row"[^>]*>.*<span>\{detail\}/s);
});

test("dashboard cards in the same row stretch to a shared bottom edge", () => {
  // `align-items: start` left the 最近任务 and 运行环境 cards at different
  // heights, so their bottom borders did not line up.
  const styleSource = readFileSync(new URL("../src/style.css", import.meta.url), "utf8");
  const gridRule = styleSource.match(/\.dashboard-grid \{[^}]*\}/)?.[0] ?? "";
  assert.match(gridRule, /align-items: stretch/);
  assert.doesNotMatch(gridRule, /align-items: start/);
  assert.match(styleSource, /\.dashboard-grid > \.ui-card \{ display: flex; flex-direction: column; \}/);
  assert.match(styleSource, /\.jobs-content \{ display: flex; flex-direction: column;/);
});

test("sidebar service status rows drop the default button border", () => {
  // The rows are native <button> elements; without an appearance reset the
  // browser painted a black border that clashed with the design language.
  const styleSource = readFileSync(new URL("../src/style.css", import.meta.url), "utf8");
  const rowRule = styleSource.match(/\.connection-line-button \{[^}]*\}/)?.[0] ?? "";
  assert.match(rowRule, /border: 0/);
  assert.match(rowRule, /background: transparent/);
  assert.match(rowRule, /width: 100%/);
  assert.match(styleSource, /\.nav-item:hover, \.nav-item-active \{[^}]*background: var\(--surface-hover\)/);
  // Removing the border must not remove the keyboard focus indicator.
  assert.match(styleSource, /button:focus-visible[^{]*\{ outline: 2px solid var\(--focus-ring\)/);
});

test("sidebar version label keeps balanced vertical spacing", () => {
  // The negative top margin pulled the version line onto the separator while
  // the sidebar bottom padding stayed large.
  const styleSource = readFileSync(new URL("../src/style.css", import.meta.url), "utf8");
  const versionRule = styleSource.match(/\.version-label \{[^}]*\}/)?.[0] ?? "";
  assert.doesNotMatch(versionRule, /margin: -\d/);
  assert.match(versionRule, /margin: 0 10px/);
  const separatorRule = styleSource.match(/\.sidebar-footer-separator \{[^}]*\}/)?.[0] ?? "";
  assert.match(separatorRule, /margin-block: 8px 12px/);
});


import { displayLogLevel, effectiveLevelChanged, filterLogEntries, mergeLogLines, parseLogEntries } from "../src/lib/log-lines.ts";

// WQ-LOGS-020-02: the Logs page hardcoded `info`, so an optimized pre-release
// whose effective level is `debug` showed no module diagnostics even though the
// backend had written them. The display filter now follows the backend.
test("the logs display filter follows the backend effective level", () => {
  assert.equal(displayLogLevel("debug"), "debug");
  assert.equal(displayLogLevel("info"), "info");
  assert.equal(displayLogLevel("silent"), "silent");
  // A level the backend cannot report falls back to a neutral guess rather than
  // leaving the select outside its own option list.
  assert.equal(displayLogLevel(""), "info");
  assert.equal(displayLogLevel(undefined), "info");
  assert.equal(displayLogLevel("nonsense"), "info");
});

test("re-syncing the display filter only happens when the backend level changes", () => {
  // Polling reports the same level every second; treating that as a change would
  // wipe out a level the user picked on the page itself.
  assert.equal(effectiveLevelChanged("debug", "debug"), false);
  // A backend that spells the same level differently must not look like a change.
  assert.equal(effectiveLevelChanged("warning", "warn"), false);
  assert.equal(effectiveLevelChanged("debug", "info"), true);
  assert.equal(effectiveLevelChanged("info", "warn"), true);
  assert.equal(effectiveLevelChanged("", "debug"), true);
  // WQ-LOGS-020-02 must not regress: the page state and its initialisation both
  // have to come from the backend value rather than a literal `info`.
  const logsPage = readFileSync(new URL("../src/pages/logs-page.tsx", import.meta.url), "utf8");
  assert.doesNotMatch(logsPage, /useState\("info"\)/);
  assert.match(logsPage, /useState(?:<[^>]+>)?\(\(\) => displayLogLevel\(loggingLevel\)\)/);
  assert.match(logsPage, /LogsPage\(\{ loggingLevel \}(?::\s*\w+)?\)/);
  assert.match(mainSource, /<LogsPage loggingLevel=\{status\.logging_level\} \/>/);
});

test("a debug filter actually shows the module diagnostics a pre-release writes", () => {
  const entries = parseLogEntries([
    "2026-10-01T09:00:00Z debug runtime: application runtime initialized (effective_level=debug)",
    "2026-10-01T09:00:01Z debug executor: progress",
    "2026-10-01T09:00:02Z info runtime: application ready",
  ]);
  assert.equal(filterLogEntries(entries, displayLogLevel("debug")).length, 3);
  assert.equal(filterLogEntries(entries, displayLogLevel("info")).length, 1);
});

test("logs panel keeps deliberate spacing from the page description", () => {
  // The description butted against the panel; the fix is page-scoped so
  // Dashboard and Settings spacing must stay untouched.
  const css = readFileSync(new URL("../src/style.css", import.meta.url), "utf8");
  assert.match(css, /\.logs-page-panel \{ margin-top: 24px; \}/);
  const logsPage = readFileSync(new URL("../src/pages/logs-page.tsx", import.meta.url), "utf8");
  assert.match(logsPage, /className="logs-panel logs-page-panel"/);
});

test("the auto-follow checkbox uses the project theme instead of the blue default", () => {
  const css = readFileSync(new URL("../src/style.css", import.meta.url), "utf8");
  const checked = css.match(/\.logs-follow input\[type="checkbox"\]:checked \{[^}]*\}/)?.[0] ?? "";
  assert.match(checked, /border-color: var\(--success\)/);
  assert.match(checked, /background-color: var\(--success\)/);
  // The toolbar input rule must not be allowed to give the checkbox its
  // text-field padding and height.
  const base = css.match(/\.logs-follow input\[type="checkbox"\] \{[^}]*\}/)?.[0] ?? "";
  assert.match(base, /appearance: none/);
  assert.match(base, /padding: 0/);
  assert.match(css, /\.logs-follow input\[type="checkbox"\]:focus-visible \{[^}]*outline: 2px solid var\(--focus-ring\)/);
});

test("settings spacing and monochrome icon retain release fixes", () => {
  const css = readFileSync(new URL("../src/style.css", import.meta.url), "utf8");
  assert.match(css, /\.settings-section \{[^}]*border-top: 1px solid var\(--border\)/);
  // All collapsible panels, including Core Bootstrap, use the same card border.
  assert.match(css, /\.ui-card \{[^}]*border: 1px solid var\(--border\)/);
  assert.doesNotMatch(css, /#bootstrap-settings\s*\{/);
  assert.match(css, /\.copyable-path-text \{[^}]*gap: 4px/);
  assert.match(css, /\.aria2-icon \{[^}]*color: var\(--foreground-muted\)/);
  assert.match(css, /\.aria2-section-note \{ margin-top: 18px;/);
  assert.match(configSource, /className="config-footer-note">仅使用官方 aria2 Windows x64 发布包/);
  assert.match(css, /\.extension-websocket-status > div \{[^}]*align-content: start/);
  assert.match(css, /\.extension-actions \{[^}]*gap: 10px/);
  assert.match(css, /\.extension-actions \.ui-button \{ height: 34px; min-height: 34px;/);
});

test("archive directory chooser persists through the registered backend command", () => {
  const commands = readFileSync(new URL("../src-tauri/src/commands/archive.rs", import.meta.url), "utf8");
  const entry = readFileSync(new URL("../src-tauri/src/lib.rs", import.meta.url), "utf8");
  assert.match(mainSource, /const chooseArchiveDirectory = async/);
  assert.match(mainSource, /await open\(\{ multiple: false, directory: true \}\)/);
  assert.match(mainSource, /await invoke(?:<[^>]+>)?\("set_archive_directory", \{ directory: path \}\)/);
  assert.match(mainSource, /finally \{ setArchiveBusy\(false\)/);
  assert.match(storageSource, /onClick=\{chooseArchiveDirectory\}/);
  assert.match(mainSource, /已有文件未移动/);
  assert.match(commands, /pub\(crate\) fn set_archive_directory/);
  assert.match(entry, /set_archive_directory,/);
});

test("sidebar service status block keeps its rows tight", () => {
  // The three status rows read as loosely spaced at the DPI used in the report.
  // Only the sidebar service block may be tightened; navigation rows are unchanged.
  const css = readFileSync(new URL("../src/style.css", import.meta.url), "utf8");
  const caption = css.match(/\.sidebar-caption \{[^}]*\}/)?.[0] ?? "";
  const row = css.match(/\.connection-line-button \{[^}]*\}/)?.[0] ?? "";
  assert.match(caption, /margin: 0 10px 6px/);
  assert.match(row, /min-height: 28px/);
  assert.match(row, /margin: 0/);
  assert.match(row, /padding: 4px 10px/);
  // Tightening must not collapse the row affordances or the focus ring.
  assert.match(row, /width: 100%/);
  assert.match(row, /border: 0/);
  assert.match(row, /background: transparent/);
  assert.match(css, /\.nav-item:hover, \.nav-item-active \{[^}]*background: var\(--surface-hover\)/);
  assert.match(css, /button:focus-visible[^{]*\{ outline: 2px solid var\(--focus-ring\)/);
  // The main navigation row keeps its compact text-sm target.
  const navItem = css.match(/\.nav-item \{[^}]*\}/)?.[0] ?? "";
  assert.match(navItem, /min-height: 36px/);
});

test("runtime panel keeps a constant gap above the settings link", () => {
  // `margin-top: auto` pushed 管理组件与设置 to the bottom of the stretched card,
  // so the gap above it grew with the job list instead of staying constant.
  const css = readFileSync(new URL("../src/style.css", import.meta.url), "utf8");
  const link = css.match(/\.dashboard-grid \.control-panel-content \.settings-link \{[^}]*\}/)?.[0] ?? "";
  assert.doesNotMatch(link, /margin-top: auto/);
  assert.match(link, /margin-top: 0/);
  // The vertical rhythm now comes from the flex gap on the panel content.
  const panel = css.match(/\.control-panel-content \{[^}]*\}/)?.[0] ?? "";
  assert.match(panel, /gap: 16px/);
  // The cards stay stretched, so the slack falls below the action group.
  assert.match(css, /\.dashboard-grid \{[^}]*align-items: stretch/);
});

test("core bootstrap panel uses shared card spacing and border", () => {
  const css = readFileSync(new URL("../src/style.css", import.meta.url), "utf8");
  assert.doesNotMatch(css, /#bootstrap-settings\s*\{/);
  assert.match(css, /\.settings-section:not\(\.settings-panel\):first-child/);
  assert.match(css, /\.ui-card \{[^}]*border: 1px solid var\(--border\)/);
  assert.match(css, /\.settings-panel-content \{[^}]*padding: 16px 20px 20px/);
  assert.match(css, /\.settings-section \{[^}]*border-top: 1px solid var\(--border\)/);
  assert.match(css, /\.settings-section \{[^}]*padding: 24px 0/);
});

test("settings sections render in order with proxy last and downloads split out", () => {
  // DOM order, visual order and Tab order must agree. Proxy moves into the
  // trailing settings container after 日志设置.
  // Only the rendered page body is inspected: the section helpers below it repeat
  // their ids in their own definitions.
  const pageBody = settingsSource.slice(
    settingsSource.indexOf("export default function SettingsPage("),
    settingsSource.indexOf("function ProxySettings("),
  );
  // 下载方式、aria2 与存储位置已拆分到独立页面，因此不再出现在设置页。
  // ProxySettings is a component, so its id is inside its own definition rather
  // than in the page body; its position is asserted by the index check below.
  const order = [...pageBody.matchAll(/id="(output|bootstrap|sidecar|extension|logging)-settings"/g)]
    .map((m) => m[1]);
  assert.deepEqual(order, ["output", "bootstrap", "sidecar", "extension", "logging"]);
  assert.match(mainSource, /<NavItem icon="telegram" label="Telegram"/);
  // Moved, not duplicated: these panels exist only on their dedicated pages.
  assert.doesNotMatch(settingsSource, /Aria2Settings/);
  assert.doesNotMatch(settingsSource, /TransferBackendSettings/);
  assert.doesNotMatch(settingsSource, /download-location-settings/);
  assert.match(configSource, /<Aria2Settings\s/);
  assert.match(configSource, /id="download-location-settings"/);
  assert.match(configSource, /expanded=\{expandedSections\.aria2 \?\? false\}/);
  // Moved, not duplicated: exactly one ProxySettings render remains.
  assert.equal((settingsSource.match(/<ProxySettings[\s]/g) ?? []).length, 1);
  assert.match(settingsSource, /function ProxySettings\(\{[\s\S]*?expanded,[\s\S]*?onToggle[\s\S]*?\}(?::\s*\w+)?\)/);
  assert.match(settingsSource, /<SettingsSection[\s\S]*?id="proxy-settings"[\s\S]*?expanded=\{expanded\}[\s\S]*?onToggle=\{onToggle\}/);
  const proxyIndex = pageBody.indexOf("<ProxySettings");
  const containerIndex = pageBody.indexOf("settings-layout-secondary");
  assert.ok(proxyIndex > containerIndex, "ProxySettings renders inside the trailing settings container");
});

test("the split pages are selected by navigation and forward their own controls", () => {
  assert.match(mainSource, /import DownloadJobsPage from "\.\/pages\/download-jobs-page\.tsx"/);
  assert.match(mainSource, /import DownloadConfigPage from "\.\/pages\/download-config-page\.tsx"/);
  assert.match(mainSource, /page === "downloads" \? \(\s*<DownloadJobsPage/);
  assert.match(mainSource, /page === "download-config" \? \(\s*<DownloadConfigPage/);
  assert.doesNotMatch(mainSource, /<NavItem[^>]*label="存储"/);
  assert.doesNotMatch(mainSource, /<NavItem[^>]*label="记录导入"/);
  assert.match(mainSource, /<NavItem icon="download" label="任务记录" active=\{page === "downloads"\} onClick=\{\(\) => \{ setPage\("downloads"\); void refreshDownloadPage\(\); \}\}/);
  assert.match(mainSource, /<NavItem icon="sliders" label="下载配置" active=\{page === "download-config"\} onClick=\{\(\) => setPage\("download-config"\)\}/);
  assert.match(mainSource, /<NavItem icon="settings" label="应用设置" active=\{page === "settings"\} onClick=\{\(\) => setPage\("settings"\)\}/);
  for (const prop of ["jobs", "totalJobs", "jobsLoading", "jobsError", "jobsPage", "setJobsPage", "refreshDownloadPage", "jobDetails", "focusedJobId", "clearFocusedJob"]) {
    assert.match(mainSource, new RegExp(`<DownloadJobsPage[\\s\\S]*?${prop}=`), `${prop} is wired to DownloadJobsPage`);
  }
  for (const prop of [
    "isWindows",
    "archiveRoot", "archiveBusy", "chooseArchiveDirectory", "archiveError",
    "aria2", "aria2Busy", "aria2CustomPath", "aria2PathBusy", "aria2PathMessage",
    "refreshAria2", "downloadAria2", "checkAria2Path", "saveAria2Path", "chooseAria2",
    "errors", "copyPath", "copied", "expandedSections", "toggleSettingsSection",
  ]) {
    assert.match(mainSource, new RegExp(`<DownloadConfigPage[\\s\\S]*?${prop}=`), `${prop} is wired to DownloadConfigPage`);
  }
  assert.doesNotMatch(configSource, /saveUseAria2/);
  assert.match(jobsSource, /title="任务记录"/);
  assert.match(configSource, /title="下载配置"/);
  assert.match(settingsSource, /title="应用设置"/);
  assert.match(jobsSource, /id="download-task-history"/);
  assert.match(configSource, /id="download-settings"/);
  assert.match(configSource, /id="download-location-settings"/);
  assert.match(settingsSource, /id="output-settings"/);
  assert.match(settingsSource, /id="record-import-settings"/);
  assert.match(settingsSource, /saveOutputSettings/);
  assert.match(settingsSource, /新任务和新批次使用版本化 JSON\/YAML 输出快照/);
  assert.match(jobsSource, /任务记录/);
  assert.match(configSource, /下载设置/);
  assert.match(configSource, /aria2<\/code> 传输/);
  assert.match(jobsSource, /aria-labelledby="download-task-history-title"/);
  assert.match(configSource, /aria-labelledby="download-settings-title"/);
});

test("download history pagination and dashboard summary navigation are wired", () => {
  const sharedSource = readFileSync(new URL("../src/pages/shared.tsx", import.meta.url), "utf8");
  assert.match(jobsSource, /Math\.ceil\(totalJobs \/ 20\)/);
  assert.match(jobsSource, /disabled=\{jobsLoading \|\| jobsPage <= 0\}/);
  assert.match(jobsSource, /setJobsPage\(jobsPage - 1\)/);
  assert.match(jobsSource, /setJobsPage\(jobsPage \+ 1\)/);
  assert.match(mainSource, /invoke(?:<[^>]+>)?\("list_jobs_page", \{ request: \{ offset, limit: 20, status_filter: filterParam \} \}\)/);
  assert.match(mainSource, /setJobsPage=\{\(next\) => \{ setDownloadsPage\(next\); void refreshDownloadPage\(next \* 20, jobsStatusFilter\); \}\}/);
  assert.match(mainSource, /onShowAllJobs=\{\(\) => openJobsWithFilter\("all"\)\}/);
  assert.match(mainSource, /onFilterJobs=\{openJobsWithFilter\}/);
  assert.match(mainSource, /openDownloadJob=\{openDownloadJob\}/);
  assert.match(mainSource, /invoke(?:<[^>]+>)?\("get_job_download_metrics", \{ jobId \}\)/);
  assert.match(mainSource, /setDownloadsPage\(0\);[\s\S]*?setPage\("downloads"\)/);
  assert.match(sharedSource, /onOpen\(job\.job_id, index\)/);
  assert.match(mainSource, /invoke(?:<[^>]+>)?\("get_job_history_index", \{ jobId \}\)/);
  assert.match(mainSource, /Math\.floor\(historyIndex \/ 20\)/);
  assert.match(mainSource, /result\.jobs\.some\(\(job\) => job\.job_id === jobId\)/);
  const commandSource = readFileSync(new URL("../src-tauri/src/commands/jobs.rs", import.meta.url), "utf8");
  const storageSource = readFileSync(new URL("../../crates/xarchive-storage/src/database/jobs/queries.rs", import.meta.url), "utf8");
  const tauriSource = readFileSync(new URL("../src-tauri/src/lib.rs", import.meta.url), "utf8");
  assert.match(commandSource, /pub\(crate\) fn get_job_history_index[\s\S]*?database\.job_history_index\(&job_id\)/);
  assert.match(storageSource, /pub fn job_history_index\(&self, job_id: &str\)/);
  assert.match(tauriSource, /get_job_history_index,/);
  assert.match(jobsSource, /download-job-entry/);
  assert.match(jobsSource, /className="download-job-facts"/);
  assert.match(jobsSource, /retry_executor_job/);
  assert.match(jobsSource, /role="tablist"/);
  assert.match(jobsSource, /download-job-error-preview/);
});

test("download history pagination keeps the displayed page within the current result range", () => {
  assert.match(jobsSource, /Math\.min\(jobsPage \+ 1, pageCount\)/);
  assert.match(jobsSource, /disabled=\{jobsLoading \|\| jobsPage \+ 1 >= pageCount\}/);
  assert.match(jobsSource, /disabled=\{jobsLoading \|\| jobsPage <= 0\}/);
});

test("settings sections use accessible disclosure buttons and preserve service navigation", () => {
  const component = readFileSync(new URL("../src/components/settings-section.tsx", import.meta.url), "utf8");
  assert.match(component, /aria-expanded=\{expandedState\}/);
  assert.match(component, /aria-controls=\{contentId\}/);
  assert.match(component, /hidden=\{!expandedState\}/);
  assert.match(component, /settings-panel-toggle/);
  assert.match(mainSource, /const openSettingsSection = \(key(?::\s*string)?\)(?::\s*void)? => \{/);
  assert.match(mainSource, /setExpandedSettings\(\(current\) => \(\{ \.\.\.current, \[key\]: true \}\)\)/);
  assert.match(mainSource, /section\.querySelector(?:<[^>]+>)?\("\.settings-panel-toggle"\) \|\| section\)\.focus\(/);
  assert.match(mainSource, /onClick=\{\(\) => openSettingsSection\("sidecar"\)\}/);
  assert.match(mainSource, /onClick=\{\(\) => openSettingsSection\("extension"\)\}/);
  assert.match(mainSource, /setPage\("downloads"\); void refreshDownloadPage\(\)/);
});

test("settings panels use concise purpose descriptions and preserve detailed help", () => {
  const telegram = readFileSync(new URL("../src/components/telegram-settings.tsx", import.meta.url), "utf8");
  const descriptions = [
    settingsSource.match(/title="Core Bootstrap" description="([^"]+)"/)?.[1],
    settingsSource.match(/title="Sidecar 配置" description=\{<>(.*?)<\/>\}/)?.[1],
    settingsSource.match(/title="浏览器 Extension" description="([^"]+)"/)?.[1],
    settingsSource.match(/title="日志设置" description="([^"]+)"/)?.[1],
    settingsSource.match(/title="网络代理" description="([^"]+)"/)?.[1],
    storageSource.match(/title="存储位置" description="([^"]+)"/)?.[1],
    configSource.match(/title="失败自动重试策略" description="([^"]+)"/)?.[1],
    configSource.match(/title="aria2" description="([^"]+)"/)?.[1],
    telegram.match(/<CardTitle>通道与目标配置<\/CardTitle>\s*<CardDescription>([^<]+)<\/CardDescription>/)?.[1],
  ];
  assert.equal(descriptions.length, 9);
  assert.ok(descriptions.every((description) => description && !/JSONL|stdout|stderr|catalog|Package|不代表|SHA-256|staging|Windows x64/.test(description)));
  assert.match(settingsSource, /使用 JSONL 协议与桌面端通信/);
  assert.match(settingsSource, /固定 catalog 校验/);
  assert.match(mainSource, /已有文件未移动/);
  assert.match(settingsSource, /Full Package 会预置 Extension/);
  assert.match(telegram, /Bot API 确认发送成功不代表对方已接收或已读/);
  assert.match(configSource, /官方 aria2 Windows x64 发布包，下载后会校验 SHA-256/);
});

test("settings panel styles avoid legacy first-panel spacing and Telegram color overrides", () => {
  const styles = readFileSync(new URL("../src/style.css", import.meta.url), "utf8");
  assert.match(styles, /\.settings-section:not\(\.settings-panel\):first-child/);
  assert.doesNotMatch(styles, /#bootstrap-settings\s*\{/);
  assert.doesNotMatch(styles, /\.settings-panel-icon\.telegram-icon/);
});

test("settings status rows can omit redundant icons without changing the default", () => {
  const shared = readFileSync(new URL("../src/pages/shared.tsx", import.meta.url), "utf8");
  assert.match(shared, /showIcon = true/);
  assert.match(settingsSource, /className="sidecar-status-bar"/);
  assert.match(settingsSource, /<StatusRow[^>]*showIcon=\{false\}[^>]*Extension/);
});

test("dashboard status navigation and detail labels use the shared state mapping", () => {
  const dashboard = readFileSync(new URL("../src/pages/dashboard-page.tsx", import.meta.url), "utf8");
  assert.match(dashboard, /extensionSidebarState\(/);
  assert.match(dashboard, /extensionState\.text/);
  assert.match(dashboard, /openSettingsSection\("extension"\)/);
  assert.match(dashboard, /openSettingsSection\("bootstrap"\)/);
  assert.match(settingsSource, /Desktop 观察<\/span><strong>\{extension\.websocket_connection === "connected" \? "已连接"/);
  assert.match(settingsSource, /连接诊断计数（历史累计）/);
});

test("Extension uses a puzzle icon distinct from the network proxy globe", () => {
  const icons = readFileSync(new URL("../src/components/icon.tsx", import.meta.url), "utf8");
  assert.match(settingsSource, /title="浏览器 Extension"[^>]*icon="extension"/);
  assert.match(settingsSource, /title="网络代理"[^>]*icon="browser"/);
  assert.match(icons, /extension:\s*"[^"]*a2\.5 2\.5 0 1 1[^"]*"/);
});

test("Telegram settings follow shared form styling and preserve their dedicated icon", () => {
  const telegram = readFileSync(new URL("../src/components/telegram-settings.tsx", import.meta.url), "utf8");
  const icons = readFileSync(new URL("../src/components/icon.tsx", import.meta.url), "utf8");
  assert.match(telegram, /className="telegram-page-stack"/);
  assert.match(icons, /telegram:/);
  assert.match(telegram, /className="settings-fields telegram-settings-grid"/);
  assert.match(telegram, /<label htmlFor="telegram-api-base">API 地址<\/label>/);
  assert.match(telegram, /type="password" autoComplete="new-password"/);
  assert.match(telegram, /<CardTitle>通道与目标配置<\/CardTitle>/);
  assert.match(telegram, /className="notification-toggle-row"/);
  assert.doesNotMatch(telegram, /notification-toggle-item/);
  assert.match(telegram, /className="sidecar-status-indicator"/);
  assert.match(telegram, /disabled=\{busy \|\| !projection\?\.provider_available \|\| Boolean\(projection\?\.sender_running\)\}/);
  assert.match(telegram, /disabled=\{busy \|\| !projection\?\.sender_running\}/);
  assert.match(styleSource, /\.telegram-status-strip \{[^}]*border-radius: 8px/);
});

test("application icon assets cover every size Windows requests", () => {
  const generator = readFileSync(new URL("../scripts/make-icon.py", import.meta.url), "utf8");
  const sizeRow = generator.match(/^SIZES = \(([^)]*)\)/m)?.[1] ?? "";
  const sizes = sizeRow.split(",").map((value) => Number(value.trim())).filter(Boolean);
  // Windows picks the closest entry for the title bar, taskbar and Alt+Tab.
  for (const required of [16, 20, 24, 32, 40, 48, 64, 128, 256]) {
    assert.ok(sizes.includes(required), `SIZES is missing ${required}px`);
  }
  // Every primitive must be drawn at the supersampled resolution and the canvas
  // downscaled once, otherwise large sizes inherit low-resolution plate edges.
  const render = generator.match(/def render\(size: int\)[\s\S]*?\r?\n\r?\n/)?.[0] ?? "";
  assert.match(render, /rounded_square\(canvas\)/);
  assert.match(render, /draw_archive_box\(canvas\)/);
  assert.match(render, /draw_x_mark\(canvas\)/);
  assert.match(render, /resize\(\(size, size\), Image\.LANCZOS\)/);
  assert.doesNotMatch(render, /plate\.resize/);
  assert.doesNotMatch(render, /large = /);

  // The committed ICO must actually carry every size, not only the generator.
  const ico = readFileSync(new URL("../src-tauri/icons/icon.ico", import.meta.url));
  assert.equal(ico.readUInt16LE(0), 0, "ICO reserved field");
  assert.equal(ico.readUInt16LE(2), 1, "ICO type is icon");
  const count = ico.readUInt16LE(4);
  const entries = [];
  for (let index = 0; index < count; index += 1) {
    const offset = 6 + index * 16;
    entries.push([ico[offset] || 256, ico[offset + 1] || 256]);
  }
  for (const required of [16, 20, 24, 32, 40, 48, 64, 128, 256]) {
    assert.ok(entries.some(([w, h]) => w === required && h === required), `icon.ico is missing ${required}px`);
  }
  // Every entry stores its own full-resolution bitmap, so no size is a resize of
  // another one at runtime.
  for (let index = 0; index < count; index += 1) {
    const offset = 6 + index * 16;
    const bytes = ico.readUInt32LE(offset + 8);
    const start = ico.readUInt32LE(offset + 12);
    assert.equal(ico.slice(start, start + 8).toString("latin1"), "\x89PNG\r\n\x1a\n", `ICO entry ${index} is not PNG encoded`);
    assert.ok(bytes > 0);
  }
});

test("the dashboard navigation icon is distinct from the sidecar waveform", () => {
  const iconSource = readFileSync(new URL("../src/components/icon.tsx", import.meta.url), "utf8");
  const dashboard = iconSource.match(/dashboard:\s*\n?\s*"([^"]+)"/)?.[1] ?? "";
  const activity = iconSource.match(/activity:\s*\n?\s*"([^"]+)"/)?.[1] ?? "";
  assert.ok(dashboard, "a dashboard icon path is registered");
  assert.ok(activity, "the activity icon path is still registered");
  assert.notEqual(dashboard, activity);
  // The nav entry uses the dashboard glyph; the sidecar status keeps the waveform.
  assert.match(mainSource, /<NavItem icon="dashboard" label="工作台"/);
  assert.doesNotMatch(mainSource, /<NavItem icon="activity"/);
  assert.match(settingsSource, /sidecarReady \? "运行中" : "未启动"/);
});

test("the icon generator extraction survives a CRLF checkout", () => {
  // A Windows checkout extracts the render() body with an LF-only blank-line
  // pattern, so the CRLF checkout failed 186/188 before 28543ed. The tolerant
  // pattern must cover both endings without widening into later functions.
  const generator = readFileSync(new URL("../scripts/make-icon.py", import.meta.url), "utf8");
  const lfOnly = /def render\(size: int\)[\s\S]*?\n\n/;
  const both = /def render\(size: int\)[\s\S]*?\r?\n\r?\n/;
  const lf = generator;
  const crlf = generator.replace(/\r?\n/g, "\r\n");

  assert.match(lf, both, "an LF checkout still matches the tolerant pattern");
  assert.match(crlf, both, "a CRLF checkout matches the tolerant pattern");
  // The LF-only pattern is exactly what failed on Windows; if it ever matches a
  // CRLF checkout again, the defect has returned unnoticed.
  assert.doesNotMatch(crlf, lfOnly, "the LF-only pattern must not match CRLF");

  // Tolerant, but still bounded by the first blank line.
  const captured = crlf.match(both)?.[0] ?? "";
  assert.doesNotMatch(captured, /def write_ico/);
  assert.doesNotMatch(captured, /def main/);
  assert.match(captured, /rounded_square\(canvas\)/);
  assert.match(captured, /resize\(\(size, size\), Image\.LANCZOS\)/);
});

test("saving proxy refreshes the Extension snapshot", () => {
  // `save_network_settings` rebuilds the executor and the
  // transport (possibly on a new WebSocket port). Without a refresh the panel
  // keeps showing the pre-save port while the sidebar already moved on — the
  // exact disagreement in windows-full-2b98952-feedback.md.
  assert.match(mainSource, /save_network_settings[\s\S]*?void refreshExtension\(\)/);
});

// --- 2026-11-22 UI consistency and polish (CROSS_PLATFORM_CHANGE_REQUIRED) ---

test("form controls share one visual contract, including textareas", () => {
  // Textareas had no rule at all: native `#767676` border, sharp corners and no
  // padding, which made the record-import and argument editors look broken.
  const textarea = styleSource.match(/^\.settings-field textarea \{[^}]*\}/m)?.[0] ?? "";
  assert.match(textarea, /border-radius: 7px/);
  assert.match(textarea, /padding: 10px/);
  assert.match(textarea, /var\(--font-mono\)/);
  // The WebView2 diagonal grip clashes with the 7px radius and cannot be
  // restyled, so the row count defines the height instead.
  assert.match(textarea, /resize: none/);
  const readonly = styleSource.match(/\.settings-field textarea:disabled, \.settings-field textarea:read-only \{[^}]*\}/)?.[0] ?? "";
  assert.match(readonly, /background: var\(--surface-muted\)/);
  assert.match(readonly, /color: var\(--foreground-muted\)/);
  assert.match(styleSource, /\.settings-field input, \.settings-field select, \.settings-field textarea \{[^}]*border-radius: 7px/);
  // Native `<select>` arrows differ per WebView2 build and ignore control padding.
  const select = styleSource.match(/\.settings-field select, \.logs-toolbar select \{[^}]*\}/)?.[0] ?? "";
  assert.match(select, /appearance: none/);
  assert.match(select, /background-image: url\("data:image\/svg\+xml/);
  assert.match(select, /background-position: right 10px center/);
});

test("the page scroller is the only scroll container and stays subtle", () => {
  // The document scrolled behind `.main-panel`, producing two scrollbars.
  assert.match(styleSource, /html, body, #root \{ height: 100%; \}/);
  assert.match(styleSource, /body \{[^}]*overflow: hidden/);
  const panel = styleSource.match(/\.main-panel \{[^}]*\}/)?.[0] ?? "";
  assert.match(panel, /background: var\(--surface-subtle\)/);
  assert.match(panel, /scrollbar-width: thin/);
  assert.match(styleSource, /\.main-panel::-webkit-scrollbar, \.log-viewport::-webkit-scrollbar[^{]*\{ width: 8px/);
});

test("disabled and destructive buttons are visually distinct", () => {
  // One primitive for every variant: the disabled primary used to keep a
  // different frame from the disabled outline sitting next to it.
  const disabled = styleSource.match(/\.ui-button:disabled[^{]*\{[^}]*\}/)?.[0] ?? "";
  assert.match(disabled, /background: var\(--surface-muted\)/);
  assert.match(disabled, /border-color: var\(--border-strong\)/);
  assert.match(disabled, /opacity: 0\.45/);
  for (const variant of ["default", "secondary", "outline", "ghost", "destructive"]) {
    assert.match(disabled, new RegExp(`\\.ui-button-${variant}:disabled`), variant);
  }
  assert.match(styleSource, /\.ui-button-destructive \{[^}]*color: var\(--danger\)/);
  // The token existed in the Button map but had no styling at all.
  const telegram = readFileSync(new URL("../src/components/telegram-settings.tsx", import.meta.url), "utf8");
  assert.match(telegram, /variant="destructive"[\s\S]{0,160}?>删除凭据</);
});

test("toggles use the brand accent and a softened unchecked track", () => {
  const track = styleSource.match(/\.ui-toggle-field > input\.ui-toggle-input \{[^}]*\}/)?.[0] ?? "";
  assert.match(track, /background: var\(--surface-hover\)/);
  assert.doesNotMatch(track, /background: var\(--foreground-muted\)/);
  const checked = styleSource.match(/\.ui-toggle-field > input\.ui-toggle-input:checked \{[^}]*\}/)?.[0] ?? "";
  assert.match(checked, /background: var\(--primary\)/);
  assert.doesNotMatch(checked, /var\(--success\)/);
  assert.match(styleSource, /--accent: #2e6f59/);
});

test("collapsible settings panels are cards", () => {
  const panel = styleSource.match(/\.settings-panel \{[^}]*\}/)?.[0] ?? "";
  assert.match(panel, /border: 1px solid var\(--border\)/);
  assert.match(panel, /border-radius: 8px/);
  assert.match(panel, /background: var\(--surface\)/);
});



test("dashboard keeps a compact jobs action and a defined detail type scale", () => {
  const dashboard = readFileSync(new URL("../src/pages/dashboard-page.tsx", import.meta.url), "utf8");
  // The outline button was stretched to the full card width by the column flex.
  assert.match(dashboard, /jobs\.length > 0 && <Button variant="ghost" size="sm" onClick=\{onShowAllJobs\}>查看全部 →<\/Button>/);
  const footer = styleSource.match(/\.jobs-content > \.jobs-footer \{[^}]*\}/)?.[0] ?? "";
  assert.match(footer, /align-self: flex-start/);
  // `.dashboard-detail` had no rule, so it inherited the 16px body size.
  const detail = styleSource.match(/\.dashboard-detail \{[^}]*\}/)?.[0] ?? "";
  assert.match(detail, /font-size: 12px/);
  assert.match(detail, /color: var\(--foreground-muted\)/);
});

test("metric accents stay neutral at zero and the runtime rows are aligned", () => {
  const dashboard = readFileSync(new URL("../src/pages/dashboard-page.tsx", import.meta.url), "utf8");
  const batches = readFileSync(new URL("../src/pages/batches-page.tsx", import.meta.url), "utf8");
  // A green "0" or a red "0" claims a state that has not happened.
  assert.doesNotMatch(dashboard, /accent="green"/);
  assert.doesNotMatch(dashboard, /accent="red"/);
  assert.doesNotMatch(batches, /accent="green"/);
  assert.doesNotMatch(batches, /accent="red"/);
  assert.match(dashboard, /!initialLoad && metrics\.completed > 0 \? " metric-green" : " metric-zero"/);
  assert.match(dashboard, /!initialLoad && metrics\.failed > 0 \? " metric-red" : " metric-zero"/);
  // Component rows share one dot/name/state column so the names line up.
  assert.match(dashboard, /className="dashboard-component-list"/);
  assert.match(dashboard, /className="dashboard-component-name">/);
  assert.match(styleSource, /\.dashboard-component-link \{[^}]*grid-template-columns: 7px minmax\(0, 1fr\) auto/);
});

test("jobs page hides single-page pagination and keeps refresh in the page header", () => {
  assert.match(jobsSource, /\{pageCount > 1 && <div className="button-row">/);
  assert.match(jobsSource, /action=\{<Button variant="outline" size="sm" onClick=\{refreshDownloadPage\}/);
  // The old in-card ghost refresh sat beside the section title.
  assert.doesNotMatch(jobsSource, /onClick=\{refreshDownloadPage\}>/);
});

test("record import uses cards, mono paths and a secondary export hierarchy", () => {
  const preview = readFileSync(new URL("../src/pages/preview-accept-page.tsx", import.meta.url), "utf8");
  assert.match(preview, /import \{ Card, CardContent, CardDescription, CardHeader, CardTitle \} from "\.\.\/components\/ui\/card"/);
  assert.match(preview, /<CardTitle>导出已归档记录<\/CardTitle>/);
  assert.match(preview, /<CardTitle>导入记录<\/CardTitle>/);
  assert.match(preview, /id="record-import-root"[\s\S]{0,40}className="mono-input"/);
  // Secondary exports are outline; only 接受导入 keeps the primary fill.
  assert.match(preview, /variant="outline" size="sm" disabled=\{exportDisabled\} onClick=\{\(\) => exportRecords\("json"\)\}>导出 JSON/);
  assert.match(preview, /disabled=\{acceptBusy \|\| previewBusy \|\| !previewResult \|\| selected\.length === 0\}/);
  // `.batch-form-options` split the actions across the row.
  assert.doesNotMatch(preview, /batch-form-options/);
  assert.match(styleSource, /\.preview-table \{ width: 100%; border-collapse: collapse/);
});

test("status messages classify failures instead of always rendering green", async () => {
  const { statusMessageClass } = await import("../src/lib/ui-state.ts");
  assert.equal(statusMessageClass("已保存"), "settings-message");
  for (const failure of ["参数设置加载失败：…", "保存失败：…", "连接超时", "冲突，未提交", "回滚：2 条失败", "操作未完成"]) {
    assert.equal(statusMessageClass(failure), "settings-message settings-message-error", failure);
  }
  // The download config page used `.settings-message` for every message, so a
  // rejected JSON argument list rendered in the success color.
  assert.match(settingsSource, /outputSettingsMessage && <p className=\{statusMessageClass\(outputSettingsMessage\)\}/);
  assert.match(configSource, /downloaderSettingsMessage && <p className=\{statusMessageClass\(downloaderSettingsMessage\)\}/);
  assert.match(configSource, /exchangeMessage && <p className=\{statusMessageClass\(exchangeMessage\)\}/);
});

test("download config groups its panels and keeps action rows left-aligned", () => {
  // The exchange actions were spread to both edges by `.batch-form-options`.
  assert.match(configSource, /<div className="config-card-footer">\s*<Button size="sm" variant="outline" disabled=\{exchangeBusy\} onClick=\{exportExchange\}>/);
  assert.match(configSource, /<div className="settings-layout">/);
  // The aria2 refresh moved out from beside the collapse chevron.
  assert.doesNotMatch(configSource, /actions=\{<Button variant="ghost" size="icon" aria-label="检测 aria2"/);
  assert.match(configSource, /className="aria2-refresh"/);
  assert.doesNotMatch(styleSource, /\.aria2-download-button \{ margin-left: auto; \}/);
});

test("Bootstrap and Telegram statuses carry semantic framing", () => {
  const connection = readFileSync(new URL("../src/components/connection-status.tsx", import.meta.url), "utf8");
  // A ready catalog kept the dashed "missing" border.
  assert.match(connection, /className=\{`dependency-status\$\{ready \? "" : " dependency-missing"\}`\}/);
  assert.match(connection, /catalog <code>\{bootstrap\.catalog_version\}<\/code>/);
  const base = styleSource.match(/\.dependency-status \{[^}]*\}/)?.[0] ?? "";
  assert.match(base, /border: 1px solid var\(--border\)/);
  assert.match(styleSource, /\.dependency-status\.dependency-missing \{[^}]*border-style: dashed/);
  const telegram = readFileSync(new URL("../src/components/telegram-settings.tsx", import.meta.url), "utf8");
  assert.match(telegram, /data-tone=\{projection\.provider_available \? "ok" : "warn"\}/);
  assert.match(telegram, /className="service-dot"/);
  assert.match(styleSource, /\.telegram-service-status span\[data-tone="ok"\] strong \{ color: var\(--success\)/);
});

test("the nine Extension diagnostics render as a grid, not a joined sentence", () => {
  assert.match(settingsSource, /连接诊断计数（历史累计）<\/span><dl>/);
  for (const label of ["接受", "握手失败", "认证读取失败", "收到认证", "认证成功", "认证失败", "认证响应失败", "认证前关闭", "认证后关闭"]) {
    assert.ok(settingsSource.includes(`["${label}"`), `diagnostic ${label} is a grid cell`);
  }
  assert.doesNotMatch(settingsSource, /· 认证后关闭/);
  const grid = styleSource.match(/\.extension-websocket-diagnostics dl \{[^}]*\}/)?.[0] ?? "";
  assert.match(grid, /grid-template-columns: repeat\(3, minmax\(0, 1fr\)\)/);
  assert.match(styleSource, /\.extension-websocket-diagnostics dd \{[^}]*tabular-nums/);
});

test("proxy disclosure and URL fields share the stroke-icon and mono conventions", () => {
  // The native <summary> triangle is a filled ▶; `.extension-guide` already hid it.
  assert.match(styleSource, /\.proxy-system-details > summary \{ display: flex; align-items: center; gap: 8px; list-style: none; \}/);
  assert.match(styleSource, /\.proxy-system-details > summary::after, \.extension-guide summary::after/);
  assert.match(settingsSource, /id="proxy-value" className="mono-input"/);
  assert.match(settingsSource, /id="proxy-diagnose-url" className="mono-input"/);
  assert.match(settingsSource, /<details className="proxy-system-details">/);
});

// --- 2026-11-24 Round-2 visual polish (200% DPI screenshots) ---------------

test("a failed settings message is an alert strip, not bare red text", () => {
  const strip = styleSource.match(/\.settings-message-error \{[^}]*\}/)?.[0] ?? "";
  assert.match(strip, /border: 1px solid #f0b8b5/);
  assert.match(strip, /border-radius: 7px/);
  assert.match(strip, /padding: 9px 11px/);
  assert.match(strip, /background: var\(--danger-surface\)/);
  assert.match(strip, /color: var\(--danger\)/);
  // The success caption must stay a caption, not become a strip.
  const caption = styleSource.match(/\.settings-message \{[^}]*\}/)?.[0] ?? "";
  assert.doesNotMatch(caption, /--danger-surface/);
  // Inside a panel or card the strip keeps a gap above the action row, and must
  // follow the `margin: 0` resets of equal specificity so `margin-top: 12px` wins.
  const errorMarginRule = ".settings-panel-content .settings-message-error, .ui-card-content .settings-message-error, .download-job-entry > .settings-message-error { margin-top: 12px; }";
  const errorMarginIndex = styleSource.indexOf(errorMarginRule);
  assert.notEqual(errorMarginIndex, -1);
  assert.ok(errorMarginIndex > styleSource.indexOf(".settings-panel-content .settings-message { margin: 0; }"));
  assert.ok(errorMarginIndex > styleSource.indexOf(".download-job-entry > .settings-message {"));
});

test("form widths follow the two-column or full-width standard", () => {
  // 520px/600px caps matched neither the 50% grid nor a full row.
  const credential = styleSource.match(/\.telegram-credential-field \{[^}]*\}/)?.[0] ?? "";
  assert.match(credential, /max-width: none/);
  const diagnose = styleSource.match(/\.proxy-diagnose-fields \{[^}]*\}/)?.[0] ?? "";
  assert.match(diagnose, /max-width: none/);
  assert.match(diagnose, /grid-template-columns: minmax\(0, 1fr\)/);
});

test("a page with a single panel renders it as a static card", () => {
  const component = readFileSync(new URL("../src/components/settings-section.tsx", import.meta.url), "utf8");
  assert.match(component, /const collapsible = typeof onToggle === "function"/);
  assert.match(component, /collapsible \? Boolean\(expanded\) : true/);
  assert.match(component, /settings-panel-static/);
  assert.match(component, /settings-panel-static-header/);
  // 存储位置 is the only panel on its page, so it must not offer a collapse.
  assert.match(storageSource, /<SettingsSection id="archive-storage-settings"[^>]*icon="folder">/);
  assert.doesNotMatch(storageSource, /archive-storage-settings"[^>]*onToggle=/);
  assert.match(styleSource, /\.settings-panel-static \.settings-panel-header \{ padding: 16px 20px; \}/);
});

test("empty states share one centered component", () => {
  const shared = readFileSync(new URL("../src/pages/shared.tsx", import.meta.url), "utf8");
  const batches = readFileSync(new URL("../src/pages/batches-page.tsx", import.meta.url), "utf8");
  assert.match(shared, /export function EmptyState\(\{ icon = "archive", title, detail \}(?::\s*\w+)?\)/);
  assert.match(shared, /export function EmptyJobs\(\)(?::\s*\w+)?\s*\{\s*return\s*\(?\s*<EmptyState[\s\S]*?icon="archive"[\s\S]*?title="还没有归档任务"/);
  // The batch list used a bare left-aligned line inside CardContent.
  assert.doesNotMatch(batches, /还没有账号归档批次。/);
  assert.match(batches, /<EmptyState icon="archive" title="还没有账号归档批次"/);
  assert.match(batches, /import \{ Alert, EmptyState, PageHeader, formatTime \} from "\.\/shared\.tsx"/);
});

test("download config groups both halves under symmetric headings", () => {
  assert.match(configSource, /<section id="output-settings-group" className="download-settings-section" aria-labelledby="output-settings-group-title">/);
  assert.match(configSource, /<h2 id="output-settings-group-title" className="download-section-heading">输出与配置<\/h2>/);
  assert.match(configSource, /<h2 id="download-settings-title" className="download-section-heading">下载设置<\/h2>/);
  // The fields/toggle gap was too tight at 200% DPI.
  assert.match(styleSource, /\.settings-fields \+ \.batch-form-options, \.settings-fields \+ \.button-row \{ margin-top: 20px; \}/);
});

test("the custom aria2 path shows the effective path before a pick", () => {
  assert.match(configSource, /import \{ PageHeader, Alert, PathDisplay, statusMessageClass \} from "\.\/shared\.tsx"/);
  assert.match(configSource, /customPath && <CopyablePath label="待保存的 aria2 路径"/);
});

test("only one scroll container exists and the focus ring stays a platform cue", () => {
  // `html` can still report the full content height; hiding its overflow proves
  // the viewport is not a second scroller on any WebView2 build.
  assert.match(styleSource, /html \{ overflow: hidden; \}/);
  assert.match(styleSource, /html, body, #root \{ height: 100%; \}/);
  // Decision: the focus ring uses a translucent brand green cue.
  assert.match(styleSource, /--focus-ring: rgba\(23, 23, 23, 0\.28\)/);
  assert.match(styleSource, /--accent: #2e6f59/);
  const focus = styleSource.match(/button:focus-visible[^{]*\{[^}]*\}/)?.[0] ?? "";
  assert.match(focus, /outline: 2px solid var\(--focus-ring\)/);
});

test("long detail text avoids a one-character orphan line", () => {
  assert.match(styleSource, /\.dashboard-detail \{[^}]*text-wrap: pretty/);
});

test("micro-polish: toggle-to-help gap, error-to-button gap, aria2c code and path slot framing", () => {
  assert.match(styleSource, /\.batch-form-options \+ \.settings-help \{ margin-top: 12px; \}/);
  assert.match(styleSource, /\.settings-panel-content \.settings-message-error \+ \.ui-button, \.settings-panel-content \.settings-message-error \+ \.button-row \{ margin-top: 14px; \}/);
  const pathDisplay = styleSource.match(/\.path-display \{[^}]*\}/)?.[0] ?? "";
  assert.match(pathDisplay, /border: 1px solid var\(--border\)/);
  assert.match(pathDisplay, /background: var\(--surface-subtle\)/);
  assert.match(styleSource, /\.aria2-status-row code \{/);
  assert.match(configSource, /<code>aria2c<\/code>/);
  assert.match(configSource, /renderAria2StatusText\(installation\)/);
});

test("dark-mode contrast, sidebar mono parity, and updater Markdown stay wired safely", () => {
  const settingsSource = readFileSync(new URL("../src/pages/settings-page.tsx", import.meta.url), "utf8");
  const connectionSource = readFileSync(new URL("../src/components/connection-status.tsx", import.meta.url), "utf8");
  const releaseNotesSource = readFileSync(new URL("../src/lib/release-notes.tsx", import.meta.url), "utf8");
  assert.match(styleSource, /\.topbar \{[^}]*position: sticky; top: 0/);
  assert.match(styleSource, /\.sidebar-footer \{[^}]*border-top: 1px solid var\(--border\)/);
  assert.doesNotMatch(styleSource, /\.nav-indicator/);
  assert.match(styleSource, /--success: #4eb894;/);
  assert.match(styleSource, /--foreground-muted: #b4bcc7;/);
  assert.match(connectionSource, /className="connection-name-mono"/);
  assert.match(settingsSource, /<ReleaseNotesMarkdown markdown=\{updateInfo\.release_notes\}/);
  assert.match(settingsSource, /当前已是最新/);
  assert.doesNotMatch(settingsSource, /<pre className="batch-log-panel">\{updateInfo\.release_notes\}/);
  assert.doesNotMatch(releaseNotesSource, /dangerouslySetInnerHTML/);
});

test("account batch page defaults Cookie by platform and uses positive import notice", () => {
  const batchesSource = readFileSync(new URL("../src/pages/batches-page.tsx", import.meta.url), "utf8");
  assert.match(batchesSource, /export function defaultBrowserCookie\(platform\??(?::[^)]+)?\)/);
  assert.match(batchesSource, /platform\.toLowerCase\(\) === "windows" \? "edge" : ""/);
  assert.match(batchesSource, /useState(?:<[^>]+>)?\(\(\) => defaultBrowserCookie\(platform\)\)/);
  assert.match(batchesSource, /id="batch-browser"/);
  assert.match(batchesSource, /className="batch-import-notice"/);
  assert.match(mainSource, /platform=\{status\.platform\}/);
});

test("batches page styles error alerts, crisp disabled outline buttons, neutral selection, and counts FAILED batches", () => {
  const batchesSource = readFileSync(new URL("../src/pages/batches-page.tsx", import.meta.url), "utf8");
  assert.match(batchesSource, /export function countFailedBatches\(batches\??(?::[^)]+)?\)/);
  assert.match(batchesSource, /export function formatBatchError\(code\??(?::[^,]+)?,\s*message\??(?::[^)]+)?\)/);
  assert.match(batchesSource, /formatBatchError\(batch\.last_error_code, batch\.last_error_message\)/);
  assert.match(batchesSource, /batch\.state === "FAILED" \|\| \(batch\.counts\?\.failed \?\? 0\) > 0/);
  assert.match(batchesSource, /<small>批次失败或含失败候选<\/small>/);
  assert.match(batchesSource, /batch\.discovery_state === "FAILED"/);
  assert.match(batchesSource, /未发现可用候选/);
  assert.match(batchesSource, /<div className="settings-field batch-field-browser">\s*<label htmlFor="batch-browser">Cookie<\/label>/);
  assert.match(styleSource, /\.batch-list \{[^}]*minmax\(0, 1fr\)/);
  assert.match(styleSource, /\.batch-row, \.batch-row > \.ui-card-content \{[^}]*min-width: 0; max-width: 100%/);
  assert.match(styleSource, /\.batch-error \{[^}]*var\(--danger-surface\)[^}]*var\(--font-mono\)/);
  assert.match(styleSource, /\.batch-row \.batch-error \{[^}]*white-space: pre-wrap; overflow-wrap: anywhere/);
  assert.match(styleSource, /\.batch-queue-panel \{ margin-top: 16px; \}/);
  assert.match(styleSource, /\.batch-progress-caption-failed \{ color: var\(--foreground-muted\); \}/);
  assert.match(styleSource, /\.ui-button-outline:disabled \{ border-color: var\(--border-strong\); background: transparent; \}/);
  assert.match(styleSource, /\.batch-counts strong \{[^}]*font-variant-numeric: tabular-nums/);
  assert.doesNotMatch(styleSource, /\.ui-button-outline:disabled \{[^}]*opacity:/);
  assert.doesNotMatch(styleSource, /\.batch-row-selected \{[^}]*var\(--accent\)/);
  assert.doesNotMatch(styleSource, /\.batch-queue-selected-btn \{[^}]*var\(--accent\)/);

  const settingsSource = readFileSync(new URL("../src/pages/settings-page.tsx", import.meta.url), "utf8");
  assert.match(settingsSource, /cookies\.txt 文件路径（可选兜底）/);
  assert.match(settingsSource, /<span className="mono-text">gallery-dl<\/span>/);
  assert.match(styleSource, /\.settings-group-heading \{ margin: 28px 0 10px;/);
  assert.match(styleSource, /\.settings-panel-header \{[^}]*justify-content: space-between;/);
  assert.match(styleSource, /\.settings-panel-static-header \{[^}]*flex: 1 1 auto;/);
  assert.doesNotMatch(styleSource, /\.notification-toggle-list \{[^}]*border-top:/);
  assert.match(styleSource, /\.notification-toggle-row\.is-disabled \{ opacity: \.5; pointer-events: none; \}/);
  assert.match(settingsSource, /const anyNotificationChannelEnabled = soundEnabled \|\| desktopToastEnabled;/);
  assert.match(settingsSource, /variant=\{notificationDirty \? "default" : "outline"\}/);
  assert.match(settingsSource, /variant=\{outputSettingsDirty \? "default" : "outline"\}/);
  assert.match(settingsSource, /关闭导出不会删除数据库中的归档资料。\s*<\/span>/);
  assert.match(styleSource, /input::placeholder, textarea::placeholder \{/);
  assert.match(styleSource, /\.logs-search-field \{[^}]*flex: 1 1 280px/);
  assert.match(styleSource, /\.log-viewport \{[^}]*scrollbar-width: thin/);
  assert.match(mainSource, /invoke(?:<[^>]+>)?\("get_cookies_file_path"\)/);
  assert.match(mainSource, /invoke(?:<[^>]+>)?\("save_cookies_file_path"/);
});

test("batches page supports media-only ('media') filter option, prefill sync, and submit payload", () => {
  const batchesSource = readFileSync(new URL("../src/pages/batches-page.tsx", import.meta.url), "utf8");
  assert.match(batchesSource, /<option value="media">仅媒体（图片\+视频）<\/option>/);
  assert.match(batchesSource, /pendingPrefill\.media_kind === "media"/);
  assert.match(batchesSource, /setIncludeWithoutMedia\(false\)/);
  assert.match(batchesSource, /mediaKind === "media" \|\| mediaKind === "photo" \|\| mediaKind === "video"/);
});

test("archive migration card and auto-import banner are wired across settings, storage, main, and styles", () => {
  const migrationCardSource = readFileSync(new URL("../src/components/archive-migration-card.tsx", import.meta.url), "utf8");
  const settingsSource = readFileSync(new URL("../src/pages/settings-page.tsx", import.meta.url), "utf8");
  const storageSource = readFileSync(new URL("../src/pages/storage-page.tsx", import.meta.url), "utf8");

  assert.match(migrationCardSource, /title="下载目录完整迁移"/);
  assert.match(migrationCardSource, /invoke(?:<[^>]+>)?\("inspect_archive_migration_snapshot"/);
  assert.match(migrationCardSource, /invoke(?:<[^>]+>)?\("save_archive_migration_snapshot"/);
  assert.match(migrationCardSource, /invoke(?:<[^>]+>)?\("import_archive_migration_snapshot"/);
  assert.match(migrationCardSource, /invoke(?:<[^>]+>)?\("set_archive_migration_auto_sync"/);
  assert.match(migrationCardSource, /立即保存到下载目录/);
  assert.match(migrationCardSource, /className="migration-secrets-badge"/);
  assert.match(migrationCardSource, /variant=\{prioritizeImport \? "default" : "outline"\}/);
  assert.match(migrationCardSource, /仅在开启上方开关后随手动操作读写。/);
  const telegramSource = readFileSync(new URL("../src/components/telegram-settings.tsx", import.meta.url), "utf8");
  assert.match(telegramSource, /同 Bot 凭据轮换/);
  assert.match(telegramSource, /<strong>\s*<i className="service-dot" aria-hidden="true" \/>/);
  assert.match(styleSource, /code, pre \{ font-family: var\(--font-mono\); \}/);
  assert.match(styleSource, /\.ui-button-default:disabled \{ border-color: var\(--border\); color: var\(--foreground-muted\); background: var\(--surface-muted\);/);
  assert.match(styleSource, /\.metric-amber strong \{ color: var\(--warning\); \}/);
  const reconcileCss = readFileSync(new URL("../src/reconcile.css", import.meta.url), "utf8");
  assert.match(reconcileCss, /\.reconcile-kpi-cell-active::after \{/);
  assert.doesNotMatch(reconcileCss, /\.reconcile-tab-active \{[^}]*var\(--accent-surface\)/);
  const reconcileIssuesSource = readFileSync(new URL("../src/components/reconcile-issues-panel.tsx", import.meta.url), "utf8");
  assert.match(reconcileIssuesSource, /当前筛选条件下无待处理项/);
  assert.match(reconcileIssuesSource, /查看全部状态/);
  assert.match(styleSource, /\.library-filter-row-grid \.date-picker-control input \{/);
  assert.match(styleSource, /\.library-segmented-btn\.is-active \{ background: var\(--surface\);/);
  assert.match(styleSource, /\.library-action-notice\.is-error \{/);
  assert.match(styleSource, /\.library-card-meta-row \{/);
  const librarySource = readFileSync(new URL("../src/pages/library-page.tsx", import.meta.url), "utf8");
  assert.match(librarySource, /invoke<LibraryDeleteResult>\("delete_archived_tweets"/);
  assert.match(librarySource, /同时删除本地归档文件夹（不可恢复）/);
  const jobsPageSource = readFileSync(new URL("../src/pages/download-jobs-page.tsx", import.meta.url), "utf8");
  assert.match(jobsPageSource, /key: "downloading", label: "下载中"/);
  assert.match(jobsPageSource, /key: "pushing", label: "推送中"/);
  const dashboardSource = readFileSync(new URL("../src/pages/dashboard-page.tsx", import.meta.url), "utf8");
  assert.match(dashboardSource, /onFilterJobs\("downloading"\)/);
  assert.match(dashboardSource, /onFilterJobs\("pushing"\)/);
  assert.match(migrationCardSource, /从下载目录导入/);
  assert.match(migrationCardSource, /export function ArchiveMigrationBanner/);
  assert.match(migrationCardSource, /合并导入/);
  assert.match(migrationCardSource, /忽略本次快照/);

  assert.match(settingsSource, /<ArchiveMigrationCard/);
  assert.match(storageSource, /<ArchiveMigrationCard/);
  assert.match(mainSource, /<ArchiveMigrationBanner/);
  assert.match(mainSource, /invoke(?:<[^>]+>)?\("get_archive_migration_notice"\)/);
  assert.match(mainSource, /invoke\("dismiss_archive_migration_notice"/);
  assert.match(styleSource, /\.migration-banner \{/);
  assert.match(styleSource, /\.migration-kpi-grid \{/);
});

test("single terminal job permanent deletion is wired end to end", () => {
  const hostSource = readFileSync(new URL("../src-tauri/src/lib.rs", import.meta.url), "utf8");
  const jobsCommandSource = readFileSync(new URL("../src-tauri/src/commands/jobs.rs", import.meta.url), "utf8");
  const iconSource = readFileSync(new URL("../src/components/icon.tsx", import.meta.url), "utf8");

  assert.match(hostSource, /commands::jobs::delete_terminal_job/);
  assert.match(jobsCommandSource, /pub\(crate\) fn delete_terminal_job/);
  assert.match(iconSource, /trash:/);
  assert.match(jobsSource, /invoke(?:<[^>]+>)?\("delete_terminal_job", \{ jobId: job\.job_id \}\)/);
  assert.match(jobsSource, /download-job-delete-btn/);
  assert.match(jobsSource, /download-job-delete-confirm/);
  assert.match(mainSource, /invoke(?:<[^>]+>)?\("get_job_metrics"\)\.catch\(\(\) => null\)/);
  assert.match(mainSource, /if \(nextMetrics\) setMetrics\(nextMetrics\)/);
});

test("open_tweet_url and telegram tag sync commands are wired end to end", () => {
  const hostSource = readFileSync(new URL("../src-tauri/src/lib.rs", import.meta.url), "utf8");
  const jobsCommandSource = readFileSync(new URL("../src-tauri/src/commands/jobs.rs", import.meta.url), "utf8");
  const iconSource = readFileSync(new URL("../src/components/icon.tsx", import.meta.url), "utf8");
  const tagPanelSource = readFileSync(new URL("../src/components/auto-tag-rules-panel.tsx", import.meta.url), "utf8");

  assert.match(hostSource, /commands::jobs::open_tweet_url/);
  assert.match(jobsCommandSource, /pub\(crate\) fn validate_tweet_external_url/);
  assert.match(jobsCommandSource, /pub\(crate\) fn open_tweet_url/);
  assert.match(iconSource, /externalLink:/);
  assert.match(iconSource, /x:/);
  assert.match(jobsSource, /buildOriginalTweetUrl/);
  assert.match(jobsSource, /invoke\("open_tweet_url", \{ url \}\)/);

  assert.match(hostSource, /commands::telegram_tag_sync::preview_telegram_tag_sync/);
  assert.match(hostSource, /commands::telegram_tag_sync::sync_telegram_tags/);
  assert.match(tagPanelSource, /invoke(?:<[^>]+>)?\("preview_telegram_tag_sync"/);
  assert.match(tagPanelSource, /invoke(?:<[^>]+>)?\("sync_telegram_tags"/);
});

test("updater channel switching and opt-in migration secrets are wired end to end", () => {
  const hostSource = readFileSync(new URL("../src-tauri/src/lib.rs", import.meta.url), "utf8");
  const migrationCardSource = readFileSync(new URL("../src/components/archive-migration-card.tsx", import.meta.url), "utf8");
  const sharedSource = readFileSync(new URL("../src/pages/shared.tsx", import.meta.url), "utf8");

  assert.match(hostSource, /commands::app::save_update_channel/);
  assert.match(mainSource, /invoke(?:<[^>]+>)?\("save_update_channel"/);
  assert.match(mainSource, /invoke(?:<[^>]+>)?\("check_for_updates", \{ channel: updateChannel \}\)/);
  assert.match(settingsSource, /saveUpdateChannel/);
  assert.match(settingsSource, /update-channel-option/);

  assert.match(sharedSource, /export const PageBannerContext/);
  assert.match(mainSource, /PageBannerContext\.Provider/);
  assert.match(mainSource, /onMigrationImported=\{refreshAll\}/);
  assert.match(migrationCardSource, /includeSecrets/);
});
