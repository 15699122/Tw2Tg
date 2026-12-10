# Current Platform Handoff

## Resume summary — authoritative cursor (2026-12-10, `v0.3.1` stabilization batch on `dev`)

> Start here. Everything below this section is retained history and its state claims
> are not current.

### Cursor

- Owner: Cross-platform Owner / Windows Platform Owner (`dev` @ `v0.3.1` stabilization batch following `v0.3.1-pre1` CI Run `48254303198` `PASS`).
- Branch: **`dev`** (ahead of `main` @ `b94c8dd`).
- Completed in `v0.3.1-pre1` + stabilization batch:
  - Direct `/media` overlay download buttons & GraphQL/DOM scraping with Light/Dark theme matching;
  - In-page floating batch helper (Phase A/B + Vercel/Shadcn UI) and PPD-style 3-tab toolbar popup;
  - `last_archived_at` incremental sync presets (`从上次归档至今`), `media_kind` batch filtering, two-mode Download Jobs clearing + orphan `INTERRUPTED` reset, `direct_media_bypass` full tweet metadata + 403 refresh alignment, true streaming batch dispatch + 90s timeout + two-way `user_stopped`/Desktop stop sync, and `windows-release.yml` automatic `--prerelease` + Chinese notes detection.
- Previous cursor (`v0.3.0` GA release on `main`, `RELEASED`):
  - `v0.3.0-pre10` passed Linux `pre-release.yml` Run `48004008357`, Windows `windows-release.yml` Run `48004721242` (`gallery-dl 2026.12.07`), and `v0.3.0` GA release.

### Previous cursor (2026-12-08, `v0.3.0-pre10` CI verification on `dev`, `READY_FOR_CI_AND_GA_PREP`)

- Owner: Windows Platform Owner (**`READY_FOR_CI_AND_GA_PREP`** — local fixes for `v0.3.0-pre9` findings pushed to `origin/dev` and verified on Windows via `windows-computer-use` E2E; triggering `pre-release.yml` for `v0.3.0-pre10` to verify Linux + Windows CI + 5 release assets before `v0.3.0` GA).
- Branch: **`dev`**.
- Windows Computer Use E2E & local verification (all PASS on `ddb8a5b` / `local-pre9-fix`):
  - **Sidebar service status navigation**: clicking `Sidecar` / `Extension` scrolls `#sidecar-settings` / `#extension-settings` directly below sticky `.topbar` (`block: "start"`, `scroll-margin-top: 100px`) — **PASS**.
  - **`/media?filter=photo` -> Posts switch + Option A GraphQL cursor pagination (`batch-1796710823160`, `@slime2078`, `2026-12-04 ~ 2026-12-06`)**: **PASS** (`31` discovered across 4 soft-rate-limited chunks, `since_reached`, `19` `DONE`, `12` `SKIPPED`, `0` `FAILED`).
  - **UI & build checks**: `BatchesPage` `.batch-form` 2-row grid (`limitOverflowsCard: false`), neutral `--focus-ring`, `DownloadConfigPage` `CardFooter` + `.topbar`, `npm test --workspace extension` (`71/71`), `npm test --workspace desktop` (`291/292`, `1` skipped), `cargo test --manifest-path desktop/src-tauri/Cargo.toml` (`365` passed, `3` ignored), `cargo clippy --workspace --all-targets -- -D warnings`, `cargo fmt --all -- --check`, `node scripts/check-architecture.mjs` (`0` findings), `node scripts/docs-audit.mjs` (`0` issues).
- Remaining pre-GA items (tracked for `v0.3.0-pre10` CI + `v0.3.0` GA):
  1. Verify `pre-release.yml` + `windows-release.yml` (`XArchive v0.3.0-pre10`, 5 assets + CI WDIO).
  2. Spot-check `EXTENSION_NO_TAB` / `EXTENSION_NO_DATA` Sidecar fallback, tweet `保存` -> Telegram, Updater, `100% DPI` & Dark mode on `v0.3.0-pre10` CI artifacts.
  3. Close out `gallery-dl 2026.12.07` third-party notice hashes, Dependabot alerts disposition, and Simplified Chinese `docs/release/notes/v0.3.0.md`.

### Previous cursor (2026-12-07, `v0.3.0-pre9` verification on `dev` @ `95b785f2`, `READY_FOR_CROSS_PLATFORM`)

- Owner: Windows Platform Owner → Cross-platform Owner (**`READY_FOR_CROSS_PLATFORM`**; `v0.3.0-pre9` `sidecar_discovery:` diagnostic log forwarding, `SettingsPage` / `BatchesPage` / Global Shell Vercel-style UI refactor, and `gallery-dl 2026.12.07` verified **PASS** on Windows, with one CSS overflow bug found on `.batch-form` at `1280px` / `200% DPI` [`CROSS_PLATFORM_CHANGE_REQUIRED`]; `extension-batch-discovery` Phase 2–3 live interactive Edge E2E queued for user manual test; `WINDOWS_BLOCKING`: none).
- Branch: **`dev`**.
- Input revision: **`95b785f2`** (`v0.3.0-pre9`, GitHub Release title `XArchive v0.3.0-pre9`, Run `47762015652`; downloaded directly from GitHub Release without local compilation; `Build Windows executable` & `Publish verified Windows assets` PASS; CI `Independent Windows WDIO` failed with `WaitForApplicationDocumentError` because `msedgedriver 158.0.4370.45` BiDi `InitSession` sent `Page.navigate("about:blank")` 6ms after Tauri loaded `http://tauri.localhost/` — fixed on `dev` by setting `"wdio:enforceWebDriverClassic": true` in `desktop/wdio.conf.mjs`, verified locally **PASS 4/4 in 2.8s** against the `v0.3.0-pre9` binary [`CROSS_PLATFORM_REVIEW_REQUIRED`]).
- Verified `v0.3.0-pre9` GitHub Release assets (`dist-portable/v0.3.0-pre9/`):
  - `XArchive-v0.3.0-pre9-windows-x64-full.7z`: SHA-256 `A2740DDE0EC9A26D1DD6DFE3E318F92E7FB59A45B679C032532305B92376B7DD`
  - `XArchive-v0.3.0-pre9-windows-x64.exe` / extracted `full/xarchive-desktop.exe`: SHA-256 `44F36D4C58174B4170CA63BE918F08D80B28BF54B1AC5FBD0023AAF730ED83F2`
  - `XArchive-v0.3.0-pre9-windows-x64.7z`: SHA-256 `DCE280F2A7A867459E5C4CA8F1FD03EF504785B6FD4DB7BE398253A03E62281A`
  - `XArchive-v0.3.0-pre9-extension.7z`: SHA-256 `FE7D4412C891FCBB96EDC09088A59CA50D2EC87F0F21C5DBD35F25E243D0104F`
  - `XArchive-v0.3.0-pre9-windows-x64-repository-dependencies.7z`: SHA-256 `9263AB669A75EE00DDBBFA4EC0C0ECEA1ED7B098D6ACFD3DD25FF726A1AFFB4F`
  - Extracted `full/native-host/xarchive-native-host.exe`: SHA-256 `0F97F4FA2B8834F4542E825CDFF078F9BC3BA429B523C412B320F967825BB8C5`
  - Extracted `full/sidecar/xarchive-downloader/xarchive-downloader.exe`: SHA-256 `6BB99D4B1F2F1B766D2AB80406D09D6C993912B8F7A628328EA3D169229CAD23`
  - Extracted `full/sidecar/gallery-dl/gallery-dl.exe`: SHA-256 `51D940617A67EAB75C4B4401D786A9E423652F80759D33f38926C9F168E7079A` (`2026.12.07`)
- Windows `v0.3.0-pre9` verification results (`msedgedriver` `158.0.4370.45` + WebView2 `200% DPI`, `1280×860`, Light & Dark):
  1. **Sidecar fallback & `sidecar_discovery:` diagnostic log forwarding (`batch-1796625621324`, `@slime2078`, `browser: "edge"`)**: **PASS** (`batches-pre9-failed-light-200dpi.png`) — `execute_v2_discovery` forwarded `sidecar_discovery: [twitter][warning] cookies=[REDACTED] 13] Permission denied: '[REDACTED_PATH] Data\\Default\\Network\\Cookies' [twitter][error] AuthRequired: authenticated cookies needed to access this timeline` to `xarchive-*.log` and converged batch to `FAILED` / `AUTH_REQUIRED`.
  2. **Vercel / Shadcn UI refactor**: **PASS (`SettingsPage`, Global Shell, KPI `divide-x`, Deployment Row, non-shifting `1px` `.batch-row-selected`) / FAIL (`.batch-form` 6-column `min-width` overflow, `CROSS_PLATFORM_CHANGE_REQUIRED`)** (`batches-pre9-light-200dpi.png`, `batches-pre9-dark-200dpi.png`, `batches-pre9-failed-light-200dpi.png`, `settings-pre9-light-200dpi.png`, `settings-pre9-dark-200dpi.png`):
     - **PASS**: sticky `.topbar` (`position: sticky`), `border-t` above `服务状态`, aligned sidebar baselines, zero nav green dot, high-contrast red `未连接` / `Host 未注册`, `SettingsPage` group headings (`外观与偏好` / `数据管理` / `运行组件与连接`), single-line `Sidecar` status bar, empty `cookies.txt` path bar, clean icons without bordered boxes, `grid-cols-4 divide-x` KPI strip, Deployment Row task card, and non-shifting `1px` `.batch-row-selected` (`rowHeight = selRowHeight = 243.2px`, `rgb(255, 255, 255)` background).
     - **FAIL (`CROSS_PLATFORM_CHANGE_REQUIRED`)**: `.batch-form` (`desktop/src/style.css:146`) defines 6 `minmax(...)` columns summing to `920px` minimum width (`140+220+150+130+130+90+60`), while `@media (max-width: 960px)` checks viewport width instead of card width (`710px–880px` at `1280×860`). As a result, `数量上限` (`不限`) overflows past the right border of `.batch-create-panel` (and `结束日期`/`数量上限` clip with a horizontal scrollbar when the batch list is empty). Fix: switch breakpoint to `max-width: 1200px` (or container query / `3×2` grid) and add `min-width: 0` on `.batch-form > .settings-field` and inputs.
     - **Architecture baseline gap (`CROSS_PLATFORM_CHANGE_REQUIRED`)**: `node scripts/check-architecture.mjs` reports `2` findings (`baseline-missing-entry` for `extension/src/page-interceptor.js` and `extension/tests/discovery_interceptor.test.js` added in `95b785f2`).
- Remaining Manual Validation Queue (`BLOCKED` / `NOT_RUN`, recorded in `docs/validation/windows-queue.md`):
  - **Live interactive Edge `v0.3.0-pre9` Extension (`full/extension`) `extension-batch-discovery` Phase 2–3 (`batch-1796628290550`, `@slime2078`, 2026-12-07)**: **FAIL (`CROSS_PLATFORM_CHANGE_REQUIRED`)** — `xarchive-1796627611553.log` logged `extension_discovery_complete: batch_id=batch-1796628290550, total_discovered=0, stopped_reason=completed` (`13s` after start) and rendered `• 无匹配` (`屏幕截图 2026-12-07 162511.png`) despite `@slime2078` having a visible post 50 minutes old (`屏幕截图 2026-12-07 162552.png`). Root causes: (1) `page-interceptor.js` (`document_start`) posts `window.postMessage` before `content.js` (`document_idle`) registers its listener (no replay buffer for initial `UserTweets`), and tabs open prior to extension reload lack `page-interceptor.js`; (2) `TARGET_OPERATIONS` only matches `/i/api/graphql/...` (not `/graphql/...`); (3) when `discoveredById.size === 0`, `content.js` still emits `account_batch_discovery_complete(total_discovered: 0)` instead of falling back to visible DOM `<article>` extraction or `gallery-dl 2026.12.07` Sidecar. Also note `BatchesPage` should show a Chinese setup guide when `download_setup_required` is true instead of exposing `download directory setup is required before account archiving`.
  - Remaining `BLOCKED` / `NOT_RUN` items: `EXTENSION_NO_TAB` fallback with `gallery-dl 2026.12.07`, `4px` amber indeterminate bar, terminal `0`-failure button hiding, `T2.2`, tweet `保存` -> Telegram, updater handoff: **BLOCKED** (requires interactive user Edge with X login & Telegram credentials); `100% DPI`: **NOT_RUN**; Authenticode signing: **NOT_RUN / BLOCKED** (`Cert:\CurrentUser\My -CodeSigningCert` count = `0`).
- **Additional `v0.3.0-pre9` UI design & layout review (`CROSS_PLATFORM_CHANGE_REQUIRED`, 2026-12-07, `屏幕截图 2026-12-07 161425.png` & `屏幕截图 2026-12-07 161901.png`)** — full breakdown recorded in [`docs/validation/windows-queue.md`](../validation/windows-queue.md):
  - **`BatchesPage` (`161425.png`)**: switch `.batch-form` to asymmetric 2-row grid (`2fr 4fr 2fr` / `2fr 2fr 1fr`) below `1400px` with `min-w-0` so `数量上限` no longer overflows (`x=979 > x=972`); switch primary CTA focus ring to `focus-visible:` with neutral `--ring`; add dismiss `×` + concise copy + harmonized code color on Extension prefill banner; mute `0` KPI values (`text-muted-foreground`); unify input fonts/borders and soften empty-state folder box.
  - **`ConfigPage` & `.topbar` (`161901.png`)**: replace `704px` full-width `保存下载器参数` button with `CardFooter` (short note + compact CTA); make `.topbar` `border-b` + frosted blur span full main-pane width and shrink scrolled sticky height (`h-12`/`h-14` single-line title); add `CardFooter` + left/right button hierarchy + uniform `disabled:opacity-45` on `配置交换`; trim verbose JSON import paragraphs into collapsible/tooltip rules; fix `4px` `配置交换` icon offset, add `从文件读取`/`粘贴`/`清空` ghost actions (`font-mono text-xs`), and lighten inline `sidecar`/`gallery-dl`/`aria2` pills.

### Previous cursor (retained for context — 2026-12-07, `extension-batch-discovery` Phase 2–3 + Vercel/Shadcn UI refactor & `v0.3.0-pre9` on `dev`, `READY_FOR_WINDOWS`)

> Start here. Everything below this section is retained history and its state claims
> are not current.

### Cursor

- Owner: Cross-platform Owner → Windows Platform Owner (**`READY_FOR_WINDOWS`**; `v0.3.0-pre9` on `dev` forwards Sidecar discovery `Log`/`Stderr` diagnostics, implements `docs/architecture/extension-batch-discovery.md` Phase 2–3 GraphQL interceptor + streaming Desktop ingestion with Sidecar fallback, refactors Global Shell / `BatchesPage` / `SettingsPage` UI, and bundles `gallery-dl 2026.12.07` + safe dependency updates from `848b997` / `69d4f26`).
- Branch: **`dev`**.
- Target tag: **`v0.3.0-pre9`** (GitHub Release title: **`XArchive v0.3.0-pre9`**).
- Linux Cross-platform Owner verification (all PASS):
  - `cargo fmt --all -- --check`
  - `cargo clippy --workspace --all-targets -- -D warnings`
  - `cargo test --workspace --no-fail-fast`
  - `npm --prefix extension test` (`69/69`)
  - `npm --prefix desktop test` (`289/292`, `3` Windows-only skipped)
  - `npm --prefix desktop run check` (`vite build`)
  - `.venv/bin/pytest sidecar/tests` (`114/114`)
  - `node scripts/check-architecture.mjs` (`293 files`, `0 findings`)
  - `node scripts/docs-audit.mjs` (`0` dead links, `0` unlinked docs)
- Compliance note: `desktop/third-party/gallery-dl/metadata.json` (`2026.12.07`) passes `gallery-licence` checks; embedded wheel sub-dependency notice hashes remain from `2026.09.20` and should be re-audited against the `2026.12.07` Windows `.exe` before `v0.3.0` GA.
- Windows Platform Owner verification items on `v0.3.0-pre9`:
  1. Wait for `windows-release.yml` on `v0.3.0-pre9` to publish all 5 assets (and `pre-release.yml` `XArchive v0.3.0-pre9` check), download `XArchive-v0.3.0-pre9-windows-x64-full.7z` & `XArchive-v0.3.0-pre9-extension.7z`, and verify SHA-256 checksums.
  2. **`extension-batch-discovery` Phase 2–3 live Edge E2E**:
     - Load `v0.3.0-pre9\full\extension` in Edge, keep `@slime2078` (or `@798145343h`) profile tab open, click `批量归档` -> `创建并开始发现`:
       - Verify `page-interceptor.js` intercepts `UserTweets`/`UserMedia` GraphQL payloads, `content.js` streams `account_batch_discovery_chunk` + `account_batch_discovery_complete`, Desktop logs `extension_discovery_chunk` / `extension_discovery_complete` and dispatches `aria2`/Telegram;
       - Also verify `EXTENSION_NO_TAB` fallback to `gallery-dl 2026.12.07` Sidecar when no matching X tab is open, and confirm `sidecar_discovery:` / `sidecar_discovery_stderr:` logs appear in `运行日志`.
  3. **Vercel / Shadcn UI refactor (Light & Dark, 200% DPI)**:
     - Global shell: `56px` sticky frosted `.topbar`, `border-t` above `服务状态`, aligned sidebar baselines, single accent / no nav green dot, high-contrast `未连接`.
     - `BatchesPage`: `4px` amber indeterminate bar, `1px` non-shifting `.batch-row-selected`, solid `.batch-queue-selected-btn`, `opacity: 0.5` disabled buttons, terminal `0`-failure button hiding, neutral `无匹配` badge, `CardFooter`, `grid-cols-4 divide-x` KPI, Deployment Row layout.
     - `SettingsPage`: `mt-7 mb-2` group headings, `border-t` subsections, single-line `Sidecar` status bar, empty-state `cookies.txt` path bar, clean icons & no pill background in subtitles.
  4. Update `docs/status/platform-handoff.md`, `docs/validation/windows-queue.md`, and `docs/validation/windows-validation-history.md`, commit, and push `origin dev`.

### Previous cursor (retained for context — 2026-12-06, `v0.3.0-pre8` verification on `dev` @ `be385842`, `READY_FOR_CROSS_PLATFORM`)

- Owner: Windows Platform Owner → Cross-platform Owner (**`READY_FOR_CROSS_PLATFORM`**; `v0.3.0-pre8` Option A `cookies.txt` JSON fix, redacted diagnostics, and `SettingsPage`/`LogsPage`/`BatchesPage`/`--focus-ring` UI polish verified **PASS** on Windows; ready to advance `docs/architecture/extension-batch-discovery.md` Phase 2–3; `WINDOWS_BLOCKING`: none).
- Branch: **`dev`**.
- Input revision: **`be385842`** (`v0.3.0-pre8`, Run `47627692556`; downloaded directly from GitHub Release without local compilation).
- Verified `v0.3.0-pre8` GitHub Release assets (`dist-portable/v0.3.0-pre8/`):
  - `XArchive-v0.3.0-pre8-windows-x64-full.7z`: SHA-256 `CC24BF1DE1546AA246F01EF08CFDE36CB9758E7E435EF0EFC71A3F20EDD5AFEB`
  - `XArchive-v0.3.0-pre8-windows-x64.exe` / extracted `full/xarchive-desktop.exe`: SHA-256 `B950D997836E4AF5362FBCB5D3FA2FA5E142C4641A53DEE200F21FA64BEC31F0`
  - `XArchive-v0.3.0-pre8-windows-x64.7z`: SHA-256 `CE4977BE15964C416C54FD1873D472CCF459C3E817AADD15750A743238942C4E`
  - `XArchive-v0.3.0-pre8-extension.7z`: SHA-256 `1475936E2CA1CECC376F7BA8E3E29C0CF660D5DC4CEAD483E4D9D53B63278539`
  - `XArchive-v0.3.0-pre8-windows-x64-repository-dependencies.7z`: SHA-256 `5D75DBFA56D95F66A45C2CA6592A7D24E00DCB6A5E291DCDADCF7ADF8D7A5C86`
  - Extracted `full/native-host/xarchive-native-host.exe`: SHA-256 `F53E11DE113159B6950AB87DAD59754ADA599E1590A7BA06F16E3F1566AFFEBF`
  - Extracted `full/sidecar/xarchive-downloader/xarchive-downloader.exe`: SHA-256 `B8B65C78C3DA8F1E1A64541FFACC89462C441C36350F94C3A43E2060EFDC51D7`
- Windows `v0.3.0-pre8` verification results (`msedgedriver` `158.0.4370.45` + WebView2 `200% DPI`, Light & Dark):
  1. **Option A (`save_cookies_file_path` / `get_cookies_file_path` & `cookie_source=configured_file`)**: **PASS** (`settings-pre8-light-200dpi.png`, `logs-pre8-light-200dpi.png`) —
     - `save_cookies_file_path` saves and clears cleanly (`saved = "...\\test-cookies.txt"`, `readBack = "...\\test-cookies.txt"`, `cleared = null`, `afterClear = null`), eliminating the `value_json` JSON error;
     - Batch `batch-1796548211017` ran with `cookie_source=configured_file, using_cookies_file=true` without touching Edge's locked `Cookies` DB, while `batch-1796548222000` (after clearing) logged `cookie_source=browser, using_cookies_file=false` with zero plaintext cookie leakage (`leakedSecret = false`).
  2. **`SettingsPage` / `LogsPage` / `BatchesPage` & `--focus-ring` UI polish**: **PASS** (`settings-pre8-light-200dpi.png`, `logs-pre8-light-200dpi.png`, `batches-pre8-light-200dpi.png`, `batches-pre8-dark-200dpi.png`) —
     - `SettingsPage`: `.settings-group-heading` `marginTop = 22px`, concise `系统与网络` heading, and `gallery-dl` rendered in `Cascadia Mono`;
     - `LogsPage`: widened `367px` `.logs-search-field` with leading search icon and `scrollbarWidth = thin` on `.log-viewport`;
     - Global / `BatchesPage`: `--focus-ring = #2e6f5973`, `.batch-row-selected` & `.batch-queue-selected-btn` use `rgb(23, 23, 23)` border + `rgb(244, 244, 244)` fill, softened `.metric-red strong`, and sans-serif `input::placeholder` (`"Segoe UI", "Microsoft YaHei UI", ...`) avoiding SimSun fallback on `不限`.
- Remaining Manual Validation Queue (`BLOCKED` / `NOT_RUN`, recorded in `docs/validation/windows-queue.md`):
  - **Live interactive Edge `v0.3.0-pre8` Extension (`full/extension`) `批量归档` (`batch-1796622160143`, `@slime2078`, 2026-12-07)**: **Option B Cookie Handoff PASS / Account Discovery FAIL (`CROSS_PLATFORM_CHANGE_REQUIRED`)** —
    - Edge button transitioned cleanly to `• 已发送到桌面端` (`屏幕截图 2026-12-07 145310.png`), and `xarchive-1796621766773.log` confirmed `account_batch_request: username=@slime2078, has_cookies_txt=true, cookie_count=9`, `cookies_snapshot: ... has_cookies_txt=true, cookie_count=9`, and `discovery: batch_id=batch-1796622160143, cookie_source=runtime_ephemeral, using_cookies_file=true` (zero `Permission denied`);
    - However, `batch-1796622160143` ran for `70s` (`05:42:46.193Z` -> `05:43:56.033Z`) and completed as `COMPLETED` with **`0` candidates** (`屏幕截图 2026-12-07 145421.png`), despite `@slime2078` having a visible post 48 minutes old within `2026-12-05 ~ 2026-12-07`. Root causes/gaps: (1) `v0.3.0-pre8` still bundled `gallery-dl 2026.09.20` (already updated to `2026.12.07` on `dev` @ `848b997`, awaiting next build); (2) `execute_v2_discovery` (`desktop/src-tauri/src/production/discovery.rs:122`) silently drops `SidecarV2EventType::Log`, hiding `gallery-dl` `stderr` and `DiscoveryRunner` rejection logs; (3) reinforces advancing `docs/architecture/extension-batch-discovery.md` Phase 2–3.
  - Remaining `BLOCKED` / `NOT_RUN` items: `T2.2` mid-discovery cancel/kill, tweet `保存` -> Telegram, updater handoff (`BLOCKED`); `100% DPI`: `NOT_RUN`; Authenticode signing: **NOT_RUN / BLOCKED** (`Cert:\CurrentUser\My -CodeSigningCert` count = `0`).
- **Extension/Desktop version decoupling & external dependency refresh (`CROSS_PLATFORM_REVIEW_REQUIRED`, 2026-12-07)**:
  - Decoupled Extension versioning (`extension/manifest.json` & `extension/package.json`) from Desktop (`Cargo.toml` / `tauri.conf.json` / `package.json` / `desktop/package.json` / `desktop/src/main.jsx`) in `desktop/test/portable-package.test.mjs` so each component updates independently (`npm test --workspace desktop`: `291 pass, 0 fail, 1 skipped`; `npm test --workspace extension`: `67 pass, 0 fail`).
  - Updated `gallery-dl` pin from `2026.09.20` to latest `2026.12.07` (`1.33.0-dev:2026.12.07`, source commit `412bad29b34a9d31f9a109cc5d776014009c8488`, SHA-256 `51d940617a67eab75c4b4401d786a9e423652f80759d33f38926c9f168e7079a`, `LICENSE` SHA-256 `8177f97513213526df2cf6184d8ff986c675afb514d4e68a404010521b880643` verified via `verify-windows-external-asset.mjs` & `gallery-license.mjs`; bundled third-party notice hashes in `desktop/third-party/gallery-dl/metadata.json` remain from the `2026.09.20` audit and need periodic re-audit). Confirmed `aria2` is already at latest upstream `release-1.37.0`.
- **Dependency hygiene, `gallery-dl` error adaptation, and Release title/notes enforcement (`CROSS_PLATFORM_REVIEW_REQUIRED`, 2026-12-07)**:
  - **Safe dependency updates on `dev`**: updated `cookie` (`0.18.2 -> 0.18.3`, resolving Dependabot Alert `#46` / PR `#32`), `interprocess` (`2.4.10 -> 2.4.11`, PR `#36`), `serialize-javascript` (`7.1.2 -> 7.1.3`, resolving Dependabot Alert `#43`), and `desktop/package.json` `npm-patch-minor` packages (`@tauri-apps/api 2.13.0`, `@tauri-apps/plugin-dialog 2.9.0`, `@tauri-apps/cli 2.13.0`, `@vitejs/plugin-react 6.3.1`, `vite 8.4.1`, PR `#33`). Major breaking bumps (`#34`, `#35`, `#37`, `#38`, `#39`) and dev-only Alert `#45` (`minimatch`) remain deferred from `v0.3.0`.
  - **Sidecar `gallery-dl` `1.32.15–1.32.22` adaptation**: extended `classify_discovery_stderr` (`sidecar/src/xarchive_downloader/errors.py`) to detect `"login page"` / `"redirect to login"` as `AUTH_REQUIRED` and `"api error"` as `EXTRACT_OR_DOWNLOAD_FAILED`, with regression tests in `sidecar/tests/test_errors.py`.
  - **GitHub Release title & Simplified Chinese notes**: normalized historical `v0.3.0-pre3`..`pre8` titles (`XArchive <tag>`) and translated `v0.3.0-pre1.2` + `v0.3.0-pre3`..`pre8` Release Notes to Simplified Chinese; codified mandatory `XArchive <tag>` title and Simplified Chinese Release Notes checks in `docs/release/release-policy.md`, `docs/release/release-checklist.md`, and `.github/workflows/pre-release.yml`.
- **Additional `v0.3.0-pre8` UI design & layout review (`CROSS_PLATFORM_CHANGE_REQUIRED`, 2026-12-06, `BatchesPage` / App Shell — `屏幕截图 2026-12-06 182036.png`)** — full breakdown recorded in [`docs/validation/windows-queue.md`](../validation/windows-queue.md):
  - **High**: (1) **Status semantics** — indeterminate `ACTIVE` discovery (`0` candidates) currently renders a full-width solid green bar easily misread as completed; replace with `h-1` neutral/amber indeterminate shimmer/pulse; (2) **Color convergence** — 3 different greens (`#3a715b` logo, `#486f63` sidebar active dot / service dot, `#699586` progress bar) + `#171717` primary button; unify to pure monochrome Vercel/Shadcn palette (drop active green dot) or a single brand-green accent token; (3) **App shell** — add `h-14 sticky top-0 border-b bg-background/80 backdrop-blur-md` header so page title does not scroll off-screen, and add `border-t` between `应用设置` and `服务状态`.
  - **Medium**: (4) **Typography & weight** — unify plain form inputs (`slime2078`, dates, `Microsoft Edge`) to sans-serif (reserve monospace + `tabular-nums` for URLs, `batch-...` IDs, versions, logs, and KPI/count numbers), soften `Label` & secondary buttons to `font-medium`, scale sidebar nav down (`13–14px` / `text-sm`), improve `LOCAL ARCHIVE` legibility, enlarge KPI numbers and mute `0` values (`text-muted-foreground`), and relax tight 3-line task-card header / remove duplicate `发现进行中` vs `发现阶段` text; (5) **Alignment & balance** — unify the 3 mismatched left baselines in the sidebar, keep service status indicator next to `已连接`, weight form column widths by content + add `CardFooter` (`border-t bg-muted/30`) + align date/select icon weights, and split task-card actions (`查看队列` / `暂停` left, `重试失败` / destructive `取消` `ml-auto` right) with fixed-width count grid.
  - **Low**: (6) **Container polish** — tighten card outer radius (`6–8px`) with crisper `1px` border on `#fafafa`, and consolidate the 4 KPI cards into a single `grid-cols-4 divide-x` container without heavy icon boxes.
- **Additional `v0.3.0-pre8` UI design & layout review — `SettingsPage` & `BatchesPage` completed/selected cards (`CROSS_PLATFORM_CHANGE_REQUIRED`, 2026-12-07, `屏幕截图 2026-12-07 143626.png` & `屏幕截图 2026-12-07 144255.png`)** — full breakdown recorded in [`docs/validation/windows-queue.md`](../validation/windows-queue.md):
  - **`SettingsPage` (`143626.png`)**: fix inverted vertical spacing (`3px` before `cookies.txt` heading vs `34px` before `选择 cookies.txt`, `13px`/`12px` ambiguous `系统与网络` margins, missing `border-t` sub-section dividers), align button sizes (`31px` vs `27px`) & separate disabled `#f4f4f4` vs clickable secondary fills, turn `Sidecar 正在运行` + controls into a single-line status bar with dot/badge, fix accordion header/body left-baseline jump & drop bordered icon boxes, add empty-state path bar for unset `cookies.txt`, trim heavy JSONL copy & inline-code pill backgrounds in subtitles, and strengthen `Extension 未连接` label contrast.
  - **`BatchesPage` completed/selected cards (`144255.png`)**: fix selected card's `2px` border + `#f4f4f4` fill + `当前队列` border triple-stacking (`+2px` height jitter; use `1px` `border-foreground` / `ring-1` without darkening card) and inverted `#fafafa` disabled buttons on `#f4f4f4` selected card, hide inapplicable runtime buttons on `0`-failure terminal cards, unify status badge dot + vertical centering + neutral `无匹配` badge for `0` candidates, remove 3x `已完成` copy duplication, mute `0` counts & secondary metadata, add relative time + date range, and adopt Vercel Deployment Row horizontal layout.

### Previous cursor (retained for context — 2026-12-06, Option B/A cookie fixes + UI polish & `v0.3.0-pre8` on `dev`, `READY_FOR_WINDOWS`)
- Branch: **`dev`**.
- Target tag: **`v0.3.0-pre8`**.
- Architecture proposal status (`docs/architecture/extension-batch-discovery.md`): **Reviewed & endorsed** — Phase 1 shipped in `v0.3.0-pre8`; Phase 2–3 (`AccountBatchDiscoveryChunk`/`Complete`/`Failed` + page-world GraphQL interceptor) queued after `v0.3.0-pre8` Windows verification.
- Linux Cross-platform Owner verification (all PASS):
  - `cargo fmt --all -- --check`
  - `cargo clippy --workspace --all-targets -- -D warnings`
  - `cargo test --workspace --no-fail-fast`
  - `npm --prefix extension test` (`67/67`)
  - `npm --prefix desktop test` (`288/291`, `3` Windows-only skipped)
  - `npm --prefix desktop run check` (`vite build`)
  - `.venv/bin/pytest sidecar/tests` (`114/114`)
  - `node scripts/check-architecture.mjs` (`293 files`, `0 findings`)
  - `node scripts/docs-audit.mjs` (`0` dead links, `0` unlinked docs)
- Windows Platform Owner verification items on `v0.3.0-pre8`:
  1. Wait for `windows-release.yml` on `v0.3.0-pre8` to publish all 5 assets, download `XArchive-v0.3.0-pre8-windows-x64-full.7z` & `XArchive-v0.3.0-pre8-extension.7z`, and verify SHA-256 checksums.
  2. **Option B live Edge Extension `批量归档` & on-demand fetch**:
     - Reload `full/extension` in Edge, verify `WebSocketBridge` accepts `account_batch_accepted` (no 10s timeout), and verify `运行日志` shows redacted `account_batch_request: ... has_cookies_txt=true, cookie_count=...` and `discovery: ... cookie_source=runtime_ephemeral, using_cookies_file=true`.
     - Verify manual batch creation and `[重试失败]` pull live cookies from the connected Extension (`cookies_snapshot: ... has_cookies_txt=true`).
  3. **Option A (`save_cookies_file_path` / `get_cookies_file_path`)**:
     - Verify selecting a valid `cookies.txt` saves cleanly without `value_json` errors, persists across reload, and `清除` removes it cleanly.
  4. **`SettingsPage` / `LogsPage` / `BatchesPage` / `--focus-ring` UI polish** (Light & Dark, 200% DPI):
     - `SettingsPage`: `22px` group-heading `margin-top`, `系统与网络` heading, monospace `gallery-dl` in `Sidecar 配置` subtitle.
     - `LogsPage`: wider search input with leading search icon and `8px` / `thin` scrollbar on `.log-viewport`.
     - Global / `BatchesPage`: translucent `#2e6f59` `--focus-ring`, distinct `#171717` border + `#f4f4f4` background on selected batch card / `[当前队列]`, softer `.metric-red strong`, sans-serif `不限` placeholder in `#batch-limit`.
  5. Update `docs/status/platform-handoff.md`, `docs/validation/windows-queue.md`, and `docs/validation/windows-validation-history.md`, commit, and push `origin dev`.

### Previous cursor (retained for context — 2026-12-04, `v0.3.0-pre7` verification on `dev` @ `84189906`, `READY_FOR_CROSS_PLATFORM`)

- Owner: Windows Platform Owner → Cross-platform Owner (**`READY_FOR_CROSS_PLATFORM`**; `CROSS_PLATFORM_CHANGE_REQUIRED`: (1) Option B live Edge Extension `批量归档` (`batch-1796540729549`, `@slime2078`) still falls back to `--cookies-from-browser edge` (`Permission denied`) even with `v0.3.0-pre7` Extension (`chrome.cookies.getAll` returns 8 `x.com` cookies), `v0.3.0-pre7` Native Host, and authenticated WebSocket `54619` — needs redacted diagnostics (`has_cookies_txt`, `cookies_file_resolved`) + fixing why `RUNTIME_COOKIES`/`cookies_file` was `None` + on-demand cookie fetch from connected Extension on manual create/retry; (2) Option A `save_cookies_file_path` JSON bug; (3) `SettingsPage` / `LogsPage` / `BatchesPage` / `--focus-ring` UI polish + `architecture-baseline.json` sync; `WINDOWS_BLOCKING`: Extension Account Batch Archiving on Windows while Edge is running).
- Branch: **`dev`**.
- Input revision: **`84189906`** (`v0.3.0-pre7`, Run `47268999672`; downloaded directly from GitHub Release without local compilation).
- Verified `v0.3.0-pre7` GitHub Release assets (`dist-portable/v0.3.0-pre7/`):
  - `XArchive-v0.3.0-pre7-windows-x64-full.7z`: SHA-256 `B3FC21B23543414327F01D6C7ADC8ECA9EF06B55A2D9BC5271DEFD028929E153`
  - `XArchive-v0.3.0-pre7-windows-x64.exe` / extracted `full/xarchive-desktop.exe`: SHA-256 `6EED85A6A90BFE49C3C7918BF7D3222060009DC62DF851FF15197E08F1CB1180`
  - `XArchive-v0.3.0-pre7-windows-x64.7z`: SHA-256 `E0B1B7D823CA524FF3D21F5D9CDC382FB8030BEDC48828100E2B92EA20D7D719`
  - `XArchive-v0.3.0-pre7-extension.7z`: SHA-256 `72F6285AE925F3D1FABC33A4BF4EDDC43C50DFF4E58DEC3813B88177FC8F4853`
  - `XArchive-v0.3.0-pre7-windows-x64-repository-dependencies.7z`: SHA-256 `4C3BBC651B8E44571CA8AB64BCF012D2D38FEE92EEFE8FB6F3BE6B6F5202823F`
  - Extracted `full/native-host/xarchive-native-host.exe`: SHA-256 `719D427525927C7A4B9B40A6AF74FDB590624F73893F29474304888E140241B1`
  - Extracted `full/sidecar/xarchive-downloader/xarchive-downloader.exe`: SHA-256 `9551BF3AB0E5DFF5F65BE76AB6299BE6626094FFDA8D899B070AF62B51CBC2B2`
- Windows `v0.3.0-pre7` verification results (`msedgedriver` `158.0.4370.45` + WebView2 `200% DPI`, Light & Dark):
  1. **`BatchesPage` 3 UI polish items (`batches-pre7-ui-light-200dpi.png`, `batches-pre7-ui-dark-200dpi.png`)**: **PASS** —
     - `.batch-queue-panel` has `marginTop: 16px` and `visualGapPx: 16` below `.batch-list`;
     - Disabled `[继续]` inside white cards keeps crisp `1px` `--border-strong` (`rgb(207, 207, 207)`) on `--surface-subtle` (`rgb(250, 250, 250)`);
     - `.batch-progress-caption-failed` renders neutral muted `未发现可用候选` (`rgb(82, 82, 82)`), reserving `--danger` for the `失败` badge and `.batch-error` container.
  2. **Option A (`应用设置 → Sidecar 配置 → cookies.txt 文件路径（可选兜底）`, `settings-pre7-cookies-light-200dpi.png`)**: **FAIL (`CROSS_PLATFORM_CHANGE_REQUIRED`)** —
     - UI section renders cleanly, but calling `save_cookies_file_path` (both saving a valid file path and clearing with `""`) fails with `保存 cookies.txt 路径失败：invalid archive metadata: value_json must be valid JSON and within the size limit`.
     - Root cause: `save_cookies_file_path` (`desktop/src-tauri/src/commands/archive.rs:257`) passes raw `&stored` directly to `database.set_setting(..., &stored, &now)` instead of `serde_json::to_string(&stored)` (or deleting the setting on empty), and `read_saved_cookies_file_path` (`desktop/src-tauri/src/runtime_cookies.rs:116`) does not deserialize JSON.
  3. **Option B (`Extension` `cookies` permission, temp cleanup, & live Edge E2E)**: **PASS (manifest & cleanup) / FAIL (live Edge `批量归档` E2E, `CROSS_PLATFORM_CHANGE_REQUIRED`)** —
     - `full/extension/manifest.json` includes `"cookies"` permission; Edge DevTools confirmed `Boolean(chrome.cookies?.getAll) === true` and `8` `x.com` cookies; `TEMP_LEFTOVERS = []`.
     - Direct sidecar test (`xarchive-downloader.exe` `discover` with `cookies_file` + `browser: "edge"`) confirmed Sidecar honors `cookies_file` without touching Edge's locked `Cookies` DB.
     - **Live E2E failure (`batch-1796540729549`, `@slime2078`)**: after registering `v0.3.0-pre7` Native Host, verifying WebSocket `54619` authenticated, refreshing Edge (`F5`), and clicking `批量归档` in Edge, Desktop still ran `--cookies-from-browser edge` and failed with `AUTH_REQUIRED` (`Permission denied: '...\Edge\User Data\Default\Network\Cookies'`). Needs redacted diagnostic logging (`has_cookies_txt`, `using_cookies_file`) and fixing why `RUNTIME_COOKIES`/`cookies_file` stayed `None` in Desktop (plus pulling live cookies from the connected Extension on manual batch create / retry).
  4. **Additional `v0.3.0-pre7` UI polish review (`CROSS_PLATFORM_CHANGE_REQUIRED`, 2026-12-06)**:
     - **Settings (`SettingsPage`)**: increase group heading `margin-top` to `20–24px`; shorten/split `通知、日志、网络与更新` (e.g. `通知与网络` / `日志与更新` or `系统与网络`); render `gallery-dl` in the `Sidecar 配置` subtitle with monospace font (`.mono-inline`).
     - **Logs (`LogsPage`)**: widen search input `搜索日志内容` and add a leading minimalist search icon; verify narrow custom scrollbar styling inside `.log-viewport`.
     - **Global / Batches (`BatchesPage`, `style.css`)**: unify `--focus-ring` from bright blue to translucent `#2e6f59` (or `#171717`); differentiate `[当前队列]` / selected card with `#f4f4f4` background or `#171717` border; slightly tone down `.metric-red strong` brightness; set `input::placeholder` to sans-serif (`"Segoe UI", "Microsoft YaHei UI", ...`) or use sans-serif + `tabular-nums` so `数量上限` placeholder `不限` never falls back to SimSun.
- Remaining Manual Validation Queue (`BLOCKED` / `NOT_RUN`, recorded in `docs/validation/windows-queue.md`):
  - Re-verify Option A `save_cookies_file_path` / `get_cookies_file_path` after JSON fix; live interactive Edge `v0.3.0-pre7` Extension (`ext/`) X profile `批量归档` (`@798145343h` populated discovery while Edge is open), `T2.2` mid-discovery cancel/kill, tweet `保存` -> multi-photo/video -> Telegram send & auto-pairing, 「应用设置 → 应用更新」download/open-folder handoff: **BLOCKED**; `100% DPI`: **NOT_RUN**; Authenticode signing: **NOT_RUN / BLOCKED** (`Cert:\CurrentUser\My -CodeSigningCert` count = `0`).

### Previous cursor (retained for context — 2026-12-04, runtime cookie handoff Option B/A + BatchesPage UI polish & `v0.3.0-pre7` on `dev`, `READY_FOR_WINDOWS`)
- Branch: **`dev`**.
- Target tag: **`v0.3.0-pre7`**.
- Linux Cross-platform Owner verification (all PASS):
  - `cargo fmt --all -- --check`
  - `cargo clippy --workspace --all-targets -- -D warnings`
  - `cargo test --workspace --no-fail-fast`
  - `npm --prefix extension test` (`66/66`)
  - `npm --prefix desktop test` (`288/291`, `3` Windows-only skipped)
  - `npm --prefix desktop run check` (`vite build`)
  - `.venv/bin/pytest sidecar/tests` (`114/114`)
  - `node scripts/check-architecture.mjs` (`291 files`, `0 findings`)
  - `node scripts/docs-audit.mjs` (`0` dead links, `0` unlinked docs)
- Windows Platform Owner verification items on `v0.3.0-pre7`:
  1. Wait for `windows-release.yml` on `v0.3.0-pre7` to publish all 5 assets, download `XArchive-v0.3.0-pre7-windows-x64-full.7z` & `XArchive-v0.3.0-pre7-extension.7z`, and verify SHA-256 checksums.
  2. **Runtime Cookie Handoff (Option B + Option A)**:
     - Load updated Extension (`cookies` permission) in Edge while Edge is running & logged into X, click `批量归档` on an X profile (e.g. `@798145343h`), confirm Desktop receives `cookies_txt` in memory only (not SQLite/logs), passes ephemeral `--cookies` to Sidecar, discovers candidates without `AUTH_REQUIRED`, and deletes the temp cookie file on completion.
     - Verify Settings → Sidecar → `cookies.txt 文件路径（可选兜底）` picker & `清除` button (`get_cookies_file_path` / `save_cookies_file_path`).
  3. **`BatchesPage` 3 UI polish items** (Light & Dark, 200% DPI):
     - `.batch-queue-panel` has `16px` top margin below `.batch-list`.
     - Disabled `[继续]` / `[重试失败]` outline buttons render crisp `1px` `--border-strong` border on `--surface-subtle` inside white cards.
     - Failed discovery caption renders neutral `未发现可用候选` (muted, not red `--danger`).
  4. Update `docs/status/platform-handoff.md` and `docs/validation/windows-queue.md`, commit, and push `origin dev`.

### Previous cursor (retained for context — 2026-12-04, `v0.3.0-pre6` user feedback & runtime cookie blocker on `dev` @ `b3a6dc2`, `READY_FOR_CROSS_PLATFORM`)

- Owner: Windows Platform Owner → Cross-platform Owner (**`READY_FOR_CROSS_PLATFORM`**; `CROSS_PLATFORM_CHANGE_REQUIRED`: implement Option B/Option A runtime cookie handoff from `docs/architecture/runtime-cookie-handoff.md` so Edge Extension Account Batch Archiving works while Edge is running, plus 3 `BatchesPage` UI polish items in `desktop/src/pages/batches-page.jsx` & `desktop/src/style.css`; `WINDOWS_BLOCKING`: Extension Account Batch Archiving on Windows while Edge holds cookie lock).
- Branch: **`dev`**.
- Input revision: **`80d5441b`** (`v0.3.0-pre6`; downloaded directly from GitHub Release without local compilation).
- Verified `v0.3.0-pre6` GitHub Release assets (`dist-portable/v0.3.0-pre6/`):
  - `XArchive-v0.3.0-pre6-windows-x64-full.7z`: SHA-256 `5A1DC6BCCFDE338D6544BA5AC5570E6EE5310B2BC5BED2423D256DB4BB05CF5C`
  - `XArchive-v0.3.0-pre6-windows-x64.exe` / extracted `full/xarchive-desktop.exe`: SHA-256 `2C85AD1B469AB7E36D536024B43652691B5CDD5F88230B75103A4046F4AF2484`
  - `XArchive-v0.3.0-pre6-windows-x64.7z`: SHA-256 `BA81BE550FFC4A26188A03851C6CFA94F311F4CB3AD1D694D511DB602317A761`
  - `XArchive-v0.3.0-pre6-extension.7z`: SHA-256 `C7AA59572098016F07144B867F87FC4C30DDFD954FC9EDE88F1BB27D55C5EA4C`
  - `XArchive-v0.3.0-pre6-windows-x64-repository-dependencies.7z`: SHA-256 `F72D07CB28EF0ED53A7BD9AAC7EA122AA75ADAEEA3B4317FD5D6AF92F22AE9AC`
  - Extracted `full/native-host/xarchive-native-host.exe`: SHA-256 `A2BB90E307CD75DA6E8813C7308B44FDD96B4D04B4CD36D58A90117C1507CA41`
  - Extracted `full/sidecar/xarchive-downloader/xarchive-downloader.exe`: SHA-256 `4DBC665FF06B861D382077823EAD0729859E9A6A65FBF355A0C53A26494753B0`
- Windows `v0.3.0-pre6` verification results (`msedgedriver` `158.0.4370.45` + WebView2 `200% DPI`, Light & Dark):
  1. **Edge running-lock failure convergence & error prefix dedup (`batch-1796273720612`, `@798145343h`, `browser: "edge"`)**: **PASS** (`batches-pre6-failed-light-200dpi.png`, `batches-pre6-failed-dark-200dpi.png`) —
     - Outer `batch.state` and `discovery_state` both converged to `FAILED` with `last_error_code = AUTH_REQUIRED`;
     - Card badge shows `失败`, top「失败」metric card increments to `1` (`进行中 = 0`, `已完成 = 0`), `[重试失败]` button is enabled (`retryDisabled = false`), and disabled `[继续]` keeps a crisp `1px` `--border-strong` outline;
     - `.batch-error` and expanded `批次日志` render a single `AUTH_REQUIRED: Failed to read edge cookies...` prefix without duplication, wrapping cleanly inside the card (`errFitsInCard = true`, `hasHorizontalOverflow = false`, `850/850`) in both Light & Dark modes.
  2. **Manual user `v0.3.0-pre6` review & blocker (`CROSS_PLATFORM_CHANGE_REQUIRED`, 2026-12-04)**:
     - **Extension Account Batch Archiving blocked while Edge is open**: `docs/architecture/runtime-cookie-handoff.md` Option B (`Extension` `chrome.cookies.getAll` -> local transport/Native Host -> ephemeral `cookies.txt` -> Sidecar `cookies_file`) and Option A (`cookies.txt` fallback) are not wired yet, so Edge Extension batches still fail with `AUTH_REQUIRED` on Windows.
     - **3 remaining `BatchesPage` UI details (`desktop/src/pages/batches-page.jsx`, `desktop/src/style.css`)**: (a) `.batch-queue-panel` lacks `margin-top: 16px`, leaving 0px gap below `.batch-list`; (b) `.ui-button:disabled` (`--surface-muted` `#f4f4f4` + `#cfcfcf`) still reads softer than adjacent white-surface buttons; (c) `.batch-progress-caption-failed` red `发现失败（未发现可用候选）` duplicates the `失败` badge, `发现失败` subtitle, and `.batch-error` container (prefer neutral muted `未发现可用候选`).
- Remaining Manual Validation Queue (`BLOCKED` / `NOT_RUN`, recorded in `docs/validation/windows-queue.md`):
  - Populated `@798145343h` discovery with readable cookies / Edge closed, interactive Edge/Chrome `v0.3.0-pre6` Extension (`ext/`) X profile `批量归档`, `T2.2` mid-discovery cancel/kill, tweet `保存` -> multi-photo/video -> Telegram send & auto-pairing, 「应用设置 → 应用更新」download/open-folder handoff: **BLOCKED** (requires interactive user browser with X login / readable cookies & Telegram credentials).
  - `100% DPI` visual check: **NOT_RUN**; Authenticode signing: **NOT_RUN / BLOCKED** (`Cert:\CurrentUser\My -CodeSigningCert` count = `0`).

### Previous cursor (retained for context — 2026-12-03, discovery `batch.state = FAILED` sync & error-prefix dedup + `v0.3.0-pre6` on `dev`, `READY_FOR_WINDOWS`)
- Branch: **`dev`**.
- Input revision: **`0aa4899b`** (`v0.3.0-pre5`; downloaded directly from GitHub Release without local compilation).
- Verified `v0.3.0-pre5` GitHub Release assets (`dist-portable/v0.3.0-pre5/`):
  - `XArchive-v0.3.0-pre5-windows-x64-full.7z`: SHA-256 `DB3306D57E55F237D8E6D87CC72002CBCA99AFD8D111687691F071446565BAF5`
  - `XArchive-v0.3.0-pre5-windows-x64.exe` / extracted `full/xarchive-desktop.exe`: SHA-256 `6FE8B6F4FF80E478856392FF3EB454F15D5D024FEC3DE774D60F66A985E00E8F`
  - `XArchive-v0.3.0-pre5-windows-x64.7z`: SHA-256 `17868A17B63BF2CAECA6D38ACADEE3584AF46AB6BED41F202F62BBC13F34B0D6`
  - `XArchive-v0.3.0-pre5-extension.7z`: SHA-256 `967DEC3E39123FA1B2ECA5DDBDF45A28B52C1D285064C380B2C241AA4E281861`
  - `XArchive-v0.3.0-pre5-windows-x64-repository-dependencies.7z`: SHA-256 `9A543249E12099369E912AC36473FD652FD0F1C0265F22627C8F881E6C01D6B0`
  - Extracted `full/native-host/xarchive-native-host.exe`: SHA-256 `BC04FB18B5313FCDDE96FD9898E50FF35C5D4AF0A9E42D15E6FC79FF9341249C`
  - Extracted `full/sidecar/xarchive-downloader/xarchive-downloader.exe`: SHA-256 `43D8CE5A9DAD4E127ED5FE727D721959095D98B2711E275819EBC64A36D519B`
- Windows `v0.3.0-pre5` verification results (`msedgedriver` `158.0.4370.45` + WebView2 `200% DPI`, Light & Dark):
  1. **Edge running-lock account discovery (`batch-1796266764117`, `@798145343h`, `browser: "edge"`)**: **PASS (Sidecar `DownloadJob` + `AUTH_REQUIRED` surface) / PARTIAL (`batch.state` stays `ACTIVE`)** (`batches-pre5-failed-light-200dpi.png`, `batches-pre5-failed-dark-200dpi.png`) —
     - `DiscoveryRunner` now enters `DownloadJob`, hits Edge's locked `Cookies` file (`Permission denied`), and surfaces `discovery_state = FAILED`, `last_error_code = AUTH_REQUIRED` with actionable `Close the browser or provide an exported cookies.txt` guidance instead of silent `COMPLETED (0 条候选)`.
     - `.batch-error` wraps cleanly inside the card (`errFitsInCard = true`, `hasHorizontalOverflow = false`, `850/850`), `发现失败（未发现可用候选）` caption renders accurately, and Light & Dark modes both render cleanly.
     - **New finding (`CROSS_PLATFORM_CHANGE_REQUIRED`)**: when `discovery_state` transitions to `FAILED`, the batch's outer `state` remains `ACTIVE` (`● 进行中` badge, `进行中 = 1`, `失败 = 0`, `[重试失败]` disabled), and `last_error_message` repeats `AUTH_REQUIRED: AUTH_REQUIRED: ...`.
- Remaining Manual Validation Queue (`BLOCKED` / `NOT_RUN`, recorded in `docs/validation/windows-queue.md`):
  - Populated `@798145343h` discovery with readable cookies / Edge closed, interactive Edge/Chrome `v0.3.0-pre5` Extension (`ext/`) X profile `批量归档`, `T2.2` mid-discovery cancel/kill, tweet `保存` -> multi-photo/video -> Telegram send & auto-pairing, 「应用设置 → 应用更新」download/open-folder handoff: **BLOCKED** (requires interactive user browser with X login / readable cookies & Telegram credentials).
  - `100% DPI` visual check: **NOT_RUN**; Authenticode signing: **NOT_RUN / BLOCKED** (`Cert:\CurrentUser\My -CodeSigningCert` count = `0`).

### Previous cursor (retained for context — 2026-12-03, account discovery `build_discovery_command` without `--dump-json` & `v0.3.0-pre5` on `dev`, `READY_FOR_WINDOWS`)
- Branch: **`dev`**.
- Input revision: **`cdc9b21`** (`v0.3.0-pre4`; downloaded directly from GitHub Release without local compilation).
- Verified `v0.3.0-pre4` GitHub Release assets (`dist-portable/v0.3.0-pre4/`):
  - `XArchive-v0.3.0-pre4-windows-x64-full.7z`: SHA-256 `2275E8C4F985DA38921478F680CDCCFA57F0DED316A087DF278B2AD511293450`
  - `XArchive-v0.3.0-pre4-windows-x64.exe` / extracted `full/xarchive-desktop.exe`: SHA-256 `1B35C29DE58F33AD5E86182B0777305AFDB2754D94582D693AF5484CF96F24AB`
  - `XArchive-v0.3.0-pre4-windows-x64.7z`: SHA-256 `5A1806741EB6F0895273B3E975059DDDB5A2A440FBFF101F1C39DB33451793F8`
  - `XArchive-v0.3.0-pre4-extension.7z`: SHA-256 `90573CA225869C66E26D9DCB2CE63C2047677A6F4AA146B59CFC91797D979770`
  - `XArchive-v0.3.0-pre4-windows-x64-repository-dependencies.7z`: SHA-256 `293E9BF63CB27E0032689C45E9BC9017241E1CFF4935B0C1ADE93A0C870979CA`
  - Extracted `full/native-host/xarchive-native-host.exe`: SHA-256 `B8103CFC798D29B0BF6DB38D6B51A33B602172EEA25B3EB1B83E935D2E215CCC`
  - Extracted `full/sidecar/xarchive-downloader/xarchive-downloader.exe`: SHA-256 `764F30B6C320E70E049D38E0AEB338F17296EA9F5FB5E63A95AAB096DCE1C90B`
- Windows `v0.3.0-pre4` verification results (`msedgedriver` `158.0.4370.45` + WebView2 `200% DPI`, Light & Dark):
  1. **「账号归档」UI & Layout 4 项修复 (`batches-pre4-form-light-200dpi.png`, `batches-pre4-failed-light-200dpi.png`, `batches-pre4-failed-dark-200dpi.png`)**: **PASS** —
     - Zero horizontal overflow (`mainScrollWidth = 850`, `mainClientWidth = 850`, `hasHorizontalOverflow = false`); right card borders & status badges fully visible;
     - `3×2` form grid places `用户名`, `X 主页地址`, `Cookie`, `开始日期`, `结束日期`, `数量上限` uniformly, leaving `.batch-form-options` with toggles + primary CTA only;
     - Disabled `[继续]` / `[取消]` / `[重试失败]` buttons have crisp `1px` `--border-strong` outlines (`rgb(207, 207, 207)` in light mode, `opacity: 1`).
  2. **Sidecar `AUTH_REQUIRED` / Account Discovery (`batch-1796264078691`, `@798145343h`, `browser: "edge"`)**: **FAIL (`CROSS_PLATFORM_CHANGE_REQUIRED`)** —
     - Live account batch with `Cookie: Microsoft Edge` still ended as `state = COMPLETED`, `discovery_state = COMPLETED`, `last_error_code = null` (`0 条候选`) even though `--quiet` was removed in `cdc9b21`.
     - Direct reproduction with `v0.3.0-pre4` `gallery-dl.exe` pinpointed the root cause: `build_extraction_command` (`sidecar/src/xarchive_downloader/gallery_commands.py`) passes **`--dump-json`** for account discovery too. In `gallery-dl`, `--dump-json` runs **`DataJob`** instead of **`DownloadJob`**, which emits only `[6,"https://x.com/798145343h/timeline",{"category":"twitter","subcategory":"user"}]` and **exits `0` with empty `stderr` without ever entering `TwitterTimelineExtractor`, reading `--cookies-from-browser edge`, or fetching any tweets** (even valid `cookies.txt` would return `0` tweets under `--dump-json`!).
     - Running `gallery-dl.exe` **without `--dump-json`** (`--no-download --write-info-json -o output.jsonl=true`) enters `DownloadJob` -> `TwitterTimelineExtractor`, reads cookies, and emits `[twitter][warning] cookies: [Errno 13] Permission denied` + `[twitter][info] Requesting guest token` + `[twitter][info] No results for ...` to `stderr`, which `classify_discovery_stderr` in `errors.py` can catch.
- Remaining Manual Validation Queue (`BLOCKED` / `NOT_RUN`, recorded in `docs/validation/windows-queue.md`):
  - Re-test live `@798145343h` discovery & `AUTH_REQUIRED` surface after Cross-platform Owner fixes `--dump-json` on discovery commands; interactive Edge/Chrome Extension (`ext/`) X profile `批量归档`, `T2.2` mid-discovery cancel/kill, tweet `保存` -> multi-photo/video -> Telegram send & auto-pairing, 「应用设置 → 应用更新」download/open-folder handoff: **BLOCKED**; `100% DPI`: **NOT_RUN**; Authenticode signing: **NOT_RUN / BLOCKED** (`Cert:\CurrentUser\My -CodeSigningCert` count = `0`).

### Previous cursor (retained for context — 2026-12-02, Sidecar `AuthRequired` surface + `BatchesPage` layout polish & `v0.3.0-pre4` on `dev`, `READY_FOR_WINDOWS`)
- Branch: **`dev`**.
- Input revision: **`992bf784`** (`v0.3.0-pre3`; downloaded directly from GitHub Release without local compilation).
- Verified `v0.3.0-pre3` GitHub Release assets (`dist-portable/v0.3.0-pre3/`):
  - `XArchive-v0.3.0-pre3-windows-x64-full.7z`: SHA-256 `1BA66F4D17553B51D527397D833E58E91E1DDB28CF6F8E4A8AF200FDF129FC3B`
  - `XArchive-v0.3.0-pre3-windows-x64.exe` / extracted `full/xarchive-desktop.exe`: SHA-256 `92756522E455A17DFE67762182B0F592F913BCC977AA76B528F034953D448F54`
  - `XArchive-v0.3.0-pre3-windows-x64.7z`: SHA-256 `F50EDED51ED3A57A41D5B92163AF0BF35297FA51930435AEA007EE8F81860DC6`
  - `XArchive-v0.3.0-pre3-extension.7z`: SHA-256 `C5276EEE7A0AF7FAC4FD963A55590EE463AD81B8B95FD0EC01007BFE97670AB5`
  - `XArchive-v0.3.0-pre3-windows-x64-repository-dependencies.7z`: SHA-256 `FC36D26C0CF7761964E72F33A88200A768C20A0D778B3DDEF9CB20C581416867`
  - Extracted `full/native-host/xarchive-native-host.exe`: SHA-256 `36E568B6304BD74ECC7AF90B8B443988A33C04785B7BA82486086225C6931DD2`
  - Extracted `full/sidecar/xarchive-downloader/xarchive-downloader.exe`: SHA-256 `BC1964064807F19642D321F2DAEB2C9CAD8230A7A0DADD83C89F48A1CCE74078`
- Windows `v0.3.0-pre3` verification results (`msedgedriver` `158.0.4370.45` + WebView2 `200% DPI`, Light & Dark):
  1. **0-candidate Account Batch (`batch-1796214465086`, `@798145343h`)**: **PASS** — live discovery completed cleanly with `state = COMPLETED`, `discovery_state = COMPLETED`, `last_error_code = null`, confirming `COALESCE(SUM(...), 0)` resolves the `Invalid column type Null` bug.
  2. **「账号归档」UI 4 项修复 (`batches-pre3-light-200dpi.png`, `batches-pre3-dark-200dpi.png`, `batches-failed-log-dark-200dpi.png`)**: **PASS** —
     - `.batch-error` renders inside `--danger-surface` (`rgb(255, 241, 240)` / `rgb(70, 39, 37)`) with `1px solid rgb(240, 184, 181)` (`border-radius: 7px`), `Cascadia Mono` font, single-line ellipsis + `title` tooltip on cards, and full wrapped detail inside「展开批次日志」(`white-space: normal`, `overflow-wrap: anywhere`); (minor observation: at `200% DPI` narrow card width, long `white-space: nowrap` `.batch-error` slightly widens the card container horizontally — non-blocking, can be tightened with `min-width: 0` in a future pass);
     - Disabled `[继续]` / `[重试失败]` buttons retain crisp `1px` `--border` outlines (`opacity: 1`);
     - Selected `FAILED` card (`.batch-row-selected`) and `[当前队列]` (`.batch-queue-selected-btn`) use neutral dark-gray border + muted surface instead of green `--accent`;
     - Top「失败」metric card displays `1` (`批次失败或含失败候选`) when a `FAILED` batch is present (`批次数: 2`, `已完成: 1`, `失败: 1`).
  3. **Live Edge + `v0.3.0-pre3` user E2E findings (`batch-1796215500171`, `@798145343h`, `CROSS_PLATFORM_CHANGE_REQUIRED`)**:
     - **Silent `AuthRequired` / Edge Cookie lock (`gallery-dl.exe` verified)**: Live account batch for `@798145343h` (`Cookie: Microsoft Edge`, `2026-12-01`..`2026-12-02`) reported `发现已完成，共 0 条候选` even though `https://x.com/798145343h/status/2128094151095050569` was posted 46m earlier. Reproducing directly with `v0.3.0-pre3` `gallery-dl.exe --verbose --cookies-from-browser edge` showed: (1) running Edge locks `User Data\Default\Network\Cookies` (`[Errno 13] Permission denied`); (2) `gallery-dl` falls back to guest token, gets HTTP `404` on `UserMedia`, and raises `AuthRequired: authenticated cookies needed to access this timeline`; (3) `gallery_commands.py` passes `--quiet` and `gallery-dl` exits `0`, so `DiscoveryRunner` (`extraction.py:315`) swallows the auth failure and reports `0` candidates instead of `FAILED` (`CROSS_PLATFORM_CHANGE_REQUIRED` to surface `AuthRequired` / Cookie read errors and design a Windows runtime cookie path such as extension/cookies.txt).
     - **`BatchesPage` layout & UI polish (`desktop/src/pages/batches-page.jsx`, `desktop/src/style.css`)**: (a) `.batch-list`/`.batch-row` lack `min-width: 0` and `.batch-row .batch-error` uses `white-space: nowrap`, causing long error strips to push batch cards past the right viewport edge and trigger a horizontal scrollbar; (b) `.ui-button-outline:disabled` (`border-color: var(--border)`) blends into `--surface-muted` on light backgrounds so `[继续]`/`[重试失败]` look borderless; (c) `Cookie` `<select>` sits inline inside `.batch-form-options` instead of the 3-column `.settings-field` grid, and the top prefill banner spacing is tight; (d) `discovery_state === "FAILED"` still shows `发现阶段（已发现 0 条候选...）`, and card metadata/count lines need clearer hierarchy (`tabular-nums` + `font-weight: 600` on counts).
- Remaining Manual Validation Queue (`BLOCKED` / `NOT_RUN`, recorded in `docs/validation/windows-queue.md`):
  - Interactive Edge/Chrome `v0.3.0-pre3` Extension (`ext/`) X profile `批量归档` visual alignment & dark mode (`tanabejyuukou_9`, `Chiyo_art_club`, `/media`, SPA), non-bounce-back after prefill, live Edge-cookie X discovery, `T2.2` mid-discovery cancel/kill, tweet `保存` -> multi-photo/video -> Telegram send & auto-pairing, 「应用设置 → 应用更新」download/open-folder handoff: **BLOCKED** (requires interactive user browser with X login & Telegram credentials).
  - `100% DPI` visual check: **NOT_RUN**; Authenticode signing: **NOT_RUN / BLOCKED** (`Cert:\CurrentUser\My -CodeSigningCert` count = `0`).

### Previous cursor (retained for context — 2026-12-02, `5e5e460` review & `BatchesPage` UI/metric-card fixes + `v0.3.0-pre3` on `dev`, `READY_FOR_WINDOWS`)
- Branch: **`dev`**.
- Input revision: **`a742068a`** (`v0.3.0-pre2`, Run `46842682784`; downloaded directly from GitHub Release without local compilation).
- Verified `v0.3.0-pre2` GitHub Release assets (`dist-portable/v0.3.0-pre2/`):
  - `XArchive-v0.3.0-pre2-windows-x64-full.7z`: SHA-256 `C322F14EDB010DC771CC23B21060589BF642FEFF894B17B07C955F0BCDB043D5`
  - `XArchive-v0.3.0-pre2-windows-x64.exe` / extracted `full/xarchive-desktop.exe`: SHA-256 `E506FE6190337357C946E940C59B0D1F69D90A3BD676BBF516039ED7C8110E82`
  - `XArchive-v0.3.0-pre2-windows-x64.7z`: SHA-256 `FDF14B82A800CF511B03D521F6C23EC899803D036B396E1DA18F89FC0716324E`
  - `XArchive-v0.3.0-pre2-extension.7z`: SHA-256 `DCED6480C727A5332203ABFEC25395B211F310F09D1D0B0FE57981FC39137716`
  - `XArchive-v0.3.0-pre2-windows-x64-repository-dependencies.7z`: SHA-256 `63FD5B02D92E6BB40E65D058941C09888AB195E88FFBFB12886032A92F0E2D0C`
  - Extracted `native-host/xarchive-native-host.exe`: SHA-256 `8C641414BEF52D6C4C4A56399957C8F758577F8579D54763CD824328D0B68D47`
  - Extracted `sidecar/xarchive-downloader/xarchive-downloader.exe`: SHA-256 `0222E0C314F4054D662BDF6E6021992D029638FD8A539A974EF16CC2A29AAD2B`
- Findings & Fix at `v0.3.0-pre2`:
  1. **Live Account Batch verification (`batches-dispatch-failed-light-200dpi.png`)**:
     - Running `v0.3.0-pre2` `xarchive-desktop.exe` (`Cookie: 不使用` on `@798145343h`) verified `Cookie: Microsoft Edge` default, localized UI (`失败` / `发现已完成` / `0 条候选` / `[当前队列]` / Segmented Control / `.batch-empty-inline`), and `BATCH_DISPATCH_FAILED` error surfacing.
     - That live test uncovered a real SQLite bug when `0` candidates are discovered: `Database::batch_candidate_counts` (`crates/xarchive-storage/src/database/batches.rs:491`) used bare `SUM(state = ...)` without `COALESCE(..., 0)`, returning `NULL` on empty sets and failing with `Invalid column type Null at index: 1, name: SUM(state = 'PENDING')`.
  2. **Shared fix (`CROSS_PLATFORM_REVIEW_REQUIRED`, commit `5e5e460`)**:
     - Wrapped all 6 `SUM(state = ...)` columns in `batch_candidate_counts` with `COALESCE(..., 0)` and added an empty-batch regression assertion in `crates/xarchive-storage/src/tests/database_telegram.rs`.
     - Verified `cargo test -p xarchive-storage --lib` (**173/173 PASS**), `cargo clippy --workspace --all-targets -- -D warnings` (**PASS**), and `node scripts/check-architecture.mjs` (**291 files, 0 findings**).
  3. **Manual user Edge + Desktop verification (`v0.3.0-pre2`, `@hhxk233`, 2026-12-02) & UI findings (`CROSS_PLATFORM_CHANGE_REQUIRED`)**:
     - Confirmed `v0.3.0-pre2` Extension -> Desktop Account Batch import works for `@hhxk233` (`batch-1796208815863`); because `v0.3.0-pre2` predates `5e5e460`, 0-candidate discovery still reproduces `BATCH_DISPATCH_FAILED: ... SUM(state = 'PENDING')`.
     - Identified 4 UI/metric-card issues in `desktop/src/pages/batches-page.jsx` & `desktop/src/style.css`: (a) `.batch-error` renders bare red `Segoe UI` text instead of a `--danger-surface` bordered alert strip with `var(--font-mono)`; (b) `.ui-button-outline:disabled` (`opacity: 0.55`) makes disabled `[继续]` / `[重试失败]` appear borderless; (c) `.batch-row-selected` / `.batch-queue-selected-btn` forest-green (`--accent`) clashes with `失败` red badges (prefer neutral dark border + muted surface); (d) `failedBatchCount` (`batch.counts.failed > 0`) excludes `batch.state === "FAILED"` batches (showing `0` while 2 failed batches are listed).
- Remaining Manual Validation Queue (`BLOCKED` / `NOT_RUN`, recorded in `docs/validation/windows-queue.md`):
  - Re-verify 0-candidate & populated Account Batch E2E after Cross-platform Owner builds a post-`5e5e460` release containing the `COALESCE` fix and UI polish; live Edge/Chrome `v0.3.0-pre2` Extension (`ext/`) X profile `批量归档` visual alignment & dark mode (`tanabejyuukou_9`, `Chiyo_art_club`, `/media`, SPA), non-bounce-back after prefill, live Edge-cookie X discovery, `T2.2` mid-discovery cancel/kill, tweet `保存` -> multi-photo/video -> Telegram send & auto-pairing, 「应用设置 → 应用更新」download/open-folder handoff: **BLOCKED** (requires interactive user browser with X login & Telegram credentials, plus post-`5e5e460` release).
  - `100% DPI` visual check: **NOT_RUN**; Authenticode signing: **NOT_RUN / BLOCKED** (`Cert:\CurrentUser\My -CodeSigningCert` count = `0`).

### Previous cursor (retained for context — 2026-12-02, `v0.3.0-pre2` pre-release preparation on `dev`, `READY_FOR_WINDOWS`)

- Owner: Cross-platform Owner → Windows Platform Owner (**`READY_FOR_WINDOWS`**; `WINDOWS_BLOCKING`: none).
- Branch: **`dev`**.
- Input revision: **`d72098c8`** -> `v0.3.0-pre2` release notes/history prep.
- Plan / Policy: [`docs/development/v0.3.0-plan.md`](../development/archive/v0.3.0-plan.md), [`docs/release/release-policy.md`](../release/release-policy.md).
- Release notes: [`docs/release/notes/v0.3.0-pre2.md`](../release/notes/v0.3.0-pre2.md); index: [`docs/release/release-history.md`](../release/release-history.md).
- Summary:
  - Reconciled Windows `WINDOWS_BATCH_CLOSED` verification at `6435ae2c` / `d72098c8` (`7/7` automated gates + `200% DPI` Light/Dark WebView2 screenshots PASS).
  - Prepared and tagged **`v0.3.0-pre2`** on `dev` to verify GitHub Actions 5-asset publication and `Independent Windows WDIO` (`Medium Integrity` + `--verbose`) on the consolidated `v0.3.0` pre-release candidate, and to provide downloadable Windows artifacts for final interactive Edge/X & updater handoff verification.
- Next actions:
  1. Monitor `v0.3.0-pre2` `Windows Release Build` workflow (`build-windows`, `publish-release`, `validate-wdio`).
  2. Windows Platform Owner downloads `v0.3.0-pre2` GitHub Release assets to execute the remaining interactive items in `docs/validation/windows-queue.md` before `v0.3.0` GA freeze.

### Previous cursor (retained for context — 2026-12-02, Windows `6435ae2c` verification & Release build on `dev`, `WINDOWS_BATCH_CLOSED`)

- Owner: Windows Platform Owner (`WINDOWS_BATCH_CLOSED`; no new `CROSS_PLATFORM_CHANGE_REQUIRED` or `CROSS_PLATFORM_REVIEW_REQUIRED`; `WINDOWS_BLOCKING`: none; ready for Cross-platform Owner `v0.3.0-pre2` / `v0.3.0` release decision).
- Branch: **`dev`**.
- Input revision: **`6435ae2c`**.
- Verified Release build (`npm --prefix desktop run build:tauri`, `XARCHIVE_RELEASE_CHANNEL=dev`, staged at `dist-portable/v0.3.0-6435ae2c/xarchive-desktop.exe`):
  - `xarchive-desktop.exe` SHA-256: **`BDA73B5B95A84B9FF0CCAFD2E36A20567BA695961B97DD21F0860698A8FEED7D`**.
- Completed Windows checks at `6435ae2c`:
  1. **Automated gates (7/7 PASS)**: `cargo clippy --workspace --all-targets -- -D warnings` **PASS**, `cargo test -p xarchive-desktop --lib batch` **PASS 17/17**, `cargo test -p xarchive-desktop --lib commands::batches` **PASS 1/1**, `npm --prefix extension test` **PASS 63/63**, `npm --prefix desktop test` **PASS 289/290 (1 skipped)**, `npm --prefix desktop run check` (`vite v8.4.0`) **PASS**, `node scripts/check-architecture.mjs` **PASS** (`291 files, 46 js/ts, 28 relative edges, 0 findings`).
  2. **Desktop WebView2 live visual verification (`200% DPI`, Light & Dark)**:
     - **BatchesPage (`batches-cookie-default-light-200dpi.png`)**: **PASS** — Windows `Cookie` defaults to `Microsoft Edge` (`edge`), `YYYY-MM-DD` renders in `Cascadia Mono`, symmetric 2+3 form grid and `.batch-form-options` verified.
     - **SettingsPage (`settings-groups-theme-badge-dark-200dpi.png`)**: **PASS** — 4 section group headings (`外观与偏好`, `数据管理`, `运行组件与连接`, `通知、日志、网络与更新`), softened green `主题设置已保存。` badge horizontally aligned with theme `<select>`, and Windows DWM dark titlebar verified.
- Remaining Manual Validation Queue (`BLOCKED` / `NOT_RUN`, recorded in `docs/validation/windows-queue.md`):
  - Live Edge/Chrome `extension/` (`6435ae2c`) X profile `批量归档` visual alignment & dark mode (`tanabejyuukou_9`, `Chiyo_art_club`, `/media`, SPA), non-bounce-back after prefill, live Edge-cookie X discovery + `BATCH_DISPATCH_FAILED` error surfacing, `T2.2` mid-discovery kill, tweet `保存` -> multi-photo/video -> Telegram send & auto-pairing, 「应用设置 → 应用更新」download/open-folder handoff: **BLOCKED** (requires interactive user browser with X login & Telegram credentials).
  - `100% DPI` visual check: **NOT_RUN**; Authenticode signing: **NOT_RUN / BLOCKED** (`Cert:\CurrentUser\My -CodeSigningCert` count = `0`).

### Previous cursor (retained for context — 2026-12-02, Cross-platform review of `6f9fedc` completed on `dev`, `READY_FOR_WINDOWS`)

- Owner: Cross-platform Owner → Windows Platform Owner (**`READY_FOR_WINDOWS`**; `WINDOWS_BLOCKING`: none).
- Branch: **`dev`**.
- Input revision: **`6f9fedc8`** (`80e37acb` -> `ef30373d` -> `6f9fedc8`).
- Plan / Policy: [`docs/development/v0.3.0-plan.md`](../development/archive/v0.3.0-plan.md), [`docs/release/release-policy.md`](../release/release-policy.md).
- Cross-platform review of `6f9fedc8` (`CROSS_PLATFORM_REVIEW_REQUIRED`):
  1. **Accepted `take_pending_account_batch` fix (`desktop/src-tauri/src/commands/batches.rs`)**:
     - Verified `database.delete_setting("ui.pending_account_batch")?` removes consumed intents cleanly without triggering `InvalidMetadata` JSON validation errors; formatted `take_pending_account_batch_deletes_consumed_intent` with `cargo fmt`.
  2. **Accepted `dispatch.rs` error surfacing (`desktop/src-tauri/src/batch/dispatch.rs`)**:
     - Verified `spawn_batch_dispatch` and `spawn_account_batch` record `BATCH_DISPATCH_FAILED` + `FAILED` state via `truncate_message(&error)` before breaking on `dispatch_batch_pass` errors.
  3. **Accepted UI & Extension polish with platform-aware Cookie default (`desktop/src/pages/batches-page.jsx`, `desktop/src/main.jsx`, `desktop/src/pages/settings-page.jsx`, `desktop/src/style.css`, `extension/src/content-core.js`)**:
     - Added `defaultBrowserCookie(platform)` (`"edge"` on Windows, `""` on Linux/non-Windows) so Linux discovery does not default to an absent Edge profile, and added `ui-wiring.test.mjs` coverage.
     - Verified `extension/src/content-core.js` `isDarkPageBackground` safely falls back when `getComputedStyle`/`matchMedia` are unavailable, and resealed `scripts/architecture-baseline.json` (`291 files`).
- Linux full regression after final edits:
  - `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace --no-fail-fast` (**PASS**, 0 failures; `xarchive_desktop_lib` 387 passed / 15 ignored),
  - `npm --prefix extension test` (**63/63 PASS**), `npm --prefix desktop test` (**287/290 PASS, 3 skipped**), `npm --prefix desktop run check` (`vite v8.4.0` **PASS**),
  - `.venv/bin/pytest sidecar/tests` (**109/109 PASS**), `node scripts/check-architecture.mjs` (**291 files, 0 findings**), `node scripts/docs-audit.mjs` (**PASS**).
- Release recommendation:
  - Ready to cut **`v0.3.0-pre2`** from `dev` (or run final Windows end-to-end verification on `6f9fedc8` + review follow-ups before `v0.3.0` freeze).

### Previous cursor (retained for context — 2026-12-02, X profile batch-button alignment, Settings hierarchy/badge & Batch import notice fixes on `dev`, `READY_FOR_CROSS_PLATFORM`)

- Owner: Windows Platform Owner → Cross-platform Owner (**`READY_FOR_CROSS_PLATFORM`**; `CROSS_PLATFORM_REVIEW_REQUIRED` for shared `desktop/src-tauri/src/batch/dispatch.rs`, `desktop/src-tauri/src/commands/batches.rs`, `extension/src/content-core.js`, `desktop/src/pages/settings-page.jsx`, `desktop/src/pages/batches-page.jsx`, `desktop/src/style.css`, and `scripts/architecture-baseline.json`; `WINDOWS_BLOCKING`: none).
- Branch: **`dev`** (built on top of `e3317a7` / `b28e061a`).
- Completed fixes (from live Windows manual testing & screenshot review):
  5. **Account Batch cookie support, dispatch failure surfacing & UI polish (`desktop/src-tauri/src/batch/dispatch.rs`, `desktop/src/pages/batches-page.jsx`, `desktop/src/style.css`)**:
     - Added browser Cookie selector (`edge` / `chrome` / `firefox` / none, defaulting to `edge`) to `BatchesPage` create form so X profile discovery receives `browser` cookies instead of silently returning 0 tweets unauthenticated.
     - Surfaced `dispatch_batch_pass` errors via `set_account_batch_error` + `FAILED` instead of silently breaking out of the worker loop.
     - Localized batch/discovery/candidate state badges (`进行中` / `发现已完成` / `已完成` / `待处理` etc.) with semantic `Badge` variants, kept `1px` border on disabled outline buttons, demoted `[当前队列]` and candidate filter tabs (Segmented Control) so `[创建并开始发现]` remains the sole primary CTA, unified `.batch-profile-url` monospace, fixed 0-candidate completed progress caption, and styled `.batch-empty-inline`.
  4. **Account-batch page bounce-back fix (`desktop/src-tauri/src/commands/batches.rs`)**:
     - `take_pending_account_batch` previously called `database.set_setting("ui.pending_account_batch", "", ...)` and ignored the `Err(InvalidMetadata("value_json must be valid JSON..."))` result via `let _ = ...`, leaving `ui.pending_account_batch` permanently in SQLite and causing `main.jsx`'s 1.5s poll to redirect every page back to `账号归档`. Replaced with `database.delete_setting("ui.pending_account_batch")?` and added unit test `take_pending_account_batch_deletes_consumed_intent`.
  1. **X profile `批量归档` button polish (`extension/src/content-core.js`)**:
     - Aligned height (`34px`), baseline (`margin: 0 8px 12px 0; align-self: flex-start`), `7px` radius, compact `padding: 0 10px`, `14px` `650`-weight typography, `stroke-width="2.2"` SVG, and dark-background (`isDarkPageBackground`) + `--warning`/`--success` state color adaptation.
  2. **Settings page hierarchy & theme-saved badge (`desktop/src/pages/settings-page.jsx`, `desktop/src/style.css`)**:
     - Added group headings (`外观与偏好`, `数据管理`, `运行组件与连接`, `通知、日志、网络与更新`) and rendered `themeMessage` horizontally inline next to `<select id="theme-preference">` as a softened `ui-badge ui-badge-success` instead of floating bare text.
  3. **Account Batch import banner, monospace `YYYY-MM-DD` & viewport fit (`desktop/src/pages/batches-page.jsx`, `desktop/src/style.css`)**:
     - Replaced red `<Alert>` for extension prefill notice with positive `--success-surface` `.batch-import-notice` (`12px 0 14px` margin + check icon + `.mono-inline` handle/URL).
     - Fixed CSS specificity so `.batch-form .settings-field input.mono-input` / `.date-picker-control input.mono-input` render `YYYY-MM-DD` in `var(--font-mono)` with `tabular-nums`, and tightened `.batch-empty-panel` padding so `还没有账号归档批次` fits above the fold.
- Verification after final edit: `npm --prefix extension test` **PASS 63/63**, `npm --prefix desktop test` **PASS 288/289 (1 skipped)**, `npm --prefix desktop run check` **PASS**, `node scripts/check-architecture.mjs` **PASS** (`291 files, 0 findings`), `node scripts/docs-audit.mjs` **PASS**.

### Previous cursor (retained for context — 2026-12-02, Windows `b28e061a` Desktop DWM dark titlebar & Markdown updater verification on `dev`, `WINDOWS_BATCH_CLOSED`)

- Owner: Windows Platform Owner (`WINDOWS_BATCH_CLOSED`; ready for `v0.3.0-pre2` pre-release decision by Cross-platform Owner; no new `CROSS_PLATFORM_CHANGE_REQUIRED` or `CROSS_PLATFORM_REVIEW_REQUIRED`; `WINDOWS_BLOCKING`: none).
- Branch: **`dev`**.
- Input revision: **`b28e061a`**.
- Verified targets at `b28e061a`:
  - `extension/` (`npm --prefix extension test`): **PASS 63/63** (live Edge/Chrome X profile verification deferred per user instruction).
  - Local Release `xarchive-desktop.exe` (`npm --prefix desktop run build:tauri`, `XARCHIVE_RELEASE_CHANNEL=dev`, staged at `target/live-e2e-b28e061/xarchive-desktop.exe`): SHA-256 **`30C60362C0B75DEF4402CD188D8788E49C204C9CC511FC088BFE936CE9DCF160`**.
- Completed Windows `b28e061a` checks (`200% DPI`, Dark Mode):
  1. **Windows DWM dark titlebar, contrast & sidebar monospace parity (`dashboard-dark-dwm-titlebar-200dpi.png`)**: **PASS** — native Windows titlebar switches to dark seamlessly with `data-theme="dark"`, `.nav-indicator` & `--success` (`#4eb894`) / `--foreground-muted` (`#b4bcc7`) show balanced contrast, and left sidebar `SQLite`/`Sidecar`/`Extension` match right-panel monospace typography.
  2. **「应用设置 → 应用更新」`ReleaseNotesMarkdown` & button hierarchy (`settings-updater-markdown-dark-200dpi.png`)**: **PASS** — live `检查更新` against GitHub `v0.2.1` renders headings, green-bordered callout blockquote (wrapping cleanly with zero horizontal clipping), HTML table, bulleted asset list, `.mono-inline` version strings (`v0.3.0` / `v0.2.1（当前已是最新）`), and high-contrast primary `检查更新` button.
- Remaining Manual Validation Queue (`BLOCKED` / `NOT_RUN`, recorded in `docs/validation/windows-queue.md`):
  - Live Edge/Chrome `extension/` (`b28e061a`) X profile `批量归档` sibling placement (`x.com/tanabejyuukou_9`, `x.com/Chiyo_art_club`, `/media`, SPA navigation), tweet `保存`/`排队中`, `批量归档` -> Desktop 3-pane workspace E2E, `T2.2` mid-discovery kill, 「应用更新」download/open-folder handoff, browser auto-pairing cold-start/reconnect, multi-photo/video & Telegram send: **BLOCKED** (deferred per user instruction; requires interactive Edge + X login & Telegram credentials).
  - `100% DPI` visual check: **NOT_RUN**; Authenticode signing: **NOT_RUN / BLOCKED** (`Cert:\CurrentUser\My -CodeSigningCert` count = `0`).

### Previous cursor (retained for context — 2026-12-02, Extension account-batch injection hardening & `f4080fc` review on `dev`, `READY_FOR_WINDOWS`)

- Owner: Cross-platform Owner → Windows Platform Owner (**`READY_FOR_WINDOWS`**; `WINDOWS_BLOCKING`: none).
- Branch: **`dev`**.
- Input revision: **`98529fb1`** (`f4080fcb` -> `98529fb1`) + Extension account-batch injection hardening.
- Plan / Policy: [`docs/development/v0.3.0-plan.md`](../development/archive/v0.3.0-plan.md), [`docs/release/release-policy.md`](../release/release-policy.md).
- Completed Cross-platform changes:
  1. **Review & refinement of `f4080fcb` (`98529fb1`)**:
     - Accepted `apply_window_theme` (`desktop/src-tauri/src/commands/settings.rs`), verified `tao 0.37.3` Linux GTK behavior, extracted `tauri_theme_for_preference` unit tests, released `Mutex<RuntimeState>` prior to `apply_window_theme`, added `ui-wiring.test.mjs` dark-mode/Markdown checks, and resealed `scripts/architecture-baseline.json`.
  2. **Extension X profile `批量归档` button injection hardening (`extension/src/content-core.js`, `extension/tests/content.test.js`)**:
     - Added `isVisibleCandidate` and `findPreferredActionAnchor` (`[data-testid="userActions"]` -> `[data-testid="placementTracking"]` -> `[data-testid="editProfileButton"]`), skipping zero-sized hidden placeholders and requiring `existing.isConnected !== false` and `existing.parentElement === expectedParent` so buttons never get stuck in an early `UserName` fallback once the profile action bar mounts.
     - Added `popstate` and `visibilitychange` listeners in `startContentScript` (with cleanup) for SPA navigation resilience.
- Linux verification after final edits:
  - Rust workspace (`98529fb1`, unaffected by JS-only extension change): `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace --no-fail-fast` (**PASS**, `xarchive_desktop_lib` 386 passed / 15 ignored), `.venv/bin/pytest sidecar/tests` (**109/109 PASS**);
  - Extension & Desktop checks after final extension edit: `npm --prefix extension test` (**63/63 PASS**), `npm --prefix desktop test` (**286/289 PASS, 3 skipped**), `node scripts/check-architecture.mjs` (**291 files, 0 findings**), `node scripts/docs-audit.mjs` (**PASS**).
- Next actions:
  1. Windows Platform Owner verifies the updated `extension/` (loaded unpacked from `dev` after refreshing open `x.com` tabs) on X profile pages (`批量归档` sibling placement), plus `f4080fcb` DWM dark titlebar, contrast/typography, and `应用更新` Markdown rendering (local build or next `v0.3.0-pre2` pre-release as decided by user) alongside open `docs/validation/windows-queue.md` interactive items.

### Previous cursor (retained for context — 2026-12-02, dark titlebar, contrast/typography & updater Markdown polish on `dev`, `READY_FOR_CROSS_PLATFORM`)

- Owner: Windows Platform Owner → Cross-platform Owner (**`READY_FOR_CROSS_PLATFORM`**; `CROSS_PLATFORM_REVIEW_REQUIRED` for shared `desktop/src-tauri/src/commands/settings.rs`, `desktop/src/components/connection-status.jsx`, `desktop/src/lib/release-notes.jsx`, `desktop/src/pages/settings-page.jsx`, `desktop/src/style.css`, and `scripts/architecture-baseline.json`; `WINDOWS_BLOCKING`: none).
- Branch: **`dev`** (built on top of `391afff` / `25c79e1b`).
- Completed UI/native polish fixes (addressing `v0.3.0-pre1.2` dark-mode screenshot review):
  1. **Native window titlebar theme sync (`desktop/src-tauri/src/commands/settings.rs`)**: added `apply_window_theme(&app, theme)` in `get_theme_preference` and `save_theme_preference` so Windows DWM titlebar follows `Light` / `Dark` / `System` immediately on startup and theme change.
  2. **Dark-mode contrast, brand green & typography consistency (`desktop/src/style.css`, `desktop/src/components/connection-status.jsx`)**:
     - Replaced hardcoded `#2e6f59` on `.nav-indicator` with `var(--accent)`, brightened dark-mode `--success` / `--accent` (`#4eb894`) and `--foreground-muted` (`#b4bcc7`), balanced `.dashboard-component-link` typography/weight, and anchored `.jobs-footer` with `margin-top: auto; border-top: 1px solid var(--border)`.
     - Unified left sidebar `服务状态` component names (`SQLite` / `Sidecar` / `Extension`) to `var(--font-mono)` (`.connection-name-mono`) matching the right `运行环境` panel.
  3. **`应用设置 → 应用更新` Markdown rendering & layout (`desktop/src/lib/release-notes.jsx`, `desktop/src/pages/settings-page.jsx`, `desktop/src/style.css`)**:
     - Replaced raw `<pre className="batch-log-panel">` release notes dump with `ReleaseNotesMarkdown` (headings, blockquotes, tables, lists, `**bold**`, `` `code` ``) inside `.release-notes-panel` with `overflow-wrap: anywhere` (no horizontal clipping).
     - Applied `.mono-inline` to `当前版本` / `最新版本` strings, clarified `当前已是最新`, spaced vertical rhythm (`12px`/`10px`), and promoted `检查更新` to primary button when no download button is shown.
- Verification after final edit: `cargo clippy --workspace --all-targets -- -D warnings` **PASS**, `cargo test -p xarchive-desktop --lib commands::settings` **PASS 12/12**, `npm --prefix desktop test` **PASS** (`288` tests, `17` suites), `npm --prefix desktop run check` **PASS**, `node scripts/check-architecture.mjs` **PASS** (`290 files, 45 js/ts, 28 relative edges, 0 findings`), `node scripts/docs-audit.mjs` **PASS**.
- Note: live Windows GUI screenshot re-verification of these source edits requires a fresh build (`v0.3.0-pre1.3` or CI artifact) and remains pending after Cross-platform Owner review/build.

### Previous cursor (retained for context — 2026-12-02, `v0.3.0-pre1.2` GitHub release verification on `dev` @ `25c79e1b`, `WINDOWS_BATCH_CLOSED`)

- Owner: Windows Platform Owner (`WINDOWS_BATCH_CLOSED`; no new `CROSS_PLATFORM_CHANGE_REQUIRED` or `CROSS_PLATFORM_REVIEW_REQUIRED`; `WINDOWS_BLOCKING`: none).
- Branch: **`dev`**.
- Input revision: **`25c79e1b`** (`v0.3.0-pre1.2`, CI Run `46637876624`; downloaded directly from GitHub Release without local compilation).
- Verified GitHub Release `v0.3.0-pre1.2` assets (`target/pre1.2-validation/`):
  - `XArchive-v0.3.0-pre1.2-windows-x64-full.7z`: SHA-256 `39070FD4303A6CA0F49D013D1FCAF94AA0039036BAE5A69E6E5CBC91A4286F92`
  - `XArchive-v0.3.0-pre1.2-windows-x64.exe` / extracted `full/xarchive-desktop.exe`: SHA-256 `31D4249D30BD4F796090986965D9660FD06E08988BFF568B2132C6642D2AB03F`
  - `XArchive-v0.3.0-pre1.2-windows-x64.7z`: SHA-256 `BE1623D1D68EFDFD42765EB3DA9D5AFA489AF82107204A74F3372413936525C5`
  - `XArchive-v0.3.0-pre1.2-extension.7z`: SHA-256 `88AC7883DF39E9DB68DE6884E96ED6ED0D9AB664D484C398B270ABC27F5C6A79`
  - `XArchive-v0.3.0-pre1.2-windows-x64-repository-dependencies.7z`: SHA-256 `3F549264185D5EBEC54A69CD7619D80FDEB5DF7705B09FFB7B3308FAB215BE93`
  - Extracted `native-host/xarchive-native-host.exe`: SHA-256 `23E8083410A04434709419735562ED8D646C3A496DE0B17D5662ACF5299A6EE8`
  - Extracted `sidecar/xarchive-downloader/xarchive-downloader.exe`: SHA-256 `3B6000490A44CB82E941F951DEDF87A04844AF236DE68EE60B60A7504B0E02BB`
- Completed Windows checks on `v0.3.0-pre1.2` (`200% DPI`, Light & Dark WebView2):
  1. **Desktop Dashboard (`工作台`)**: **PASS** (`dashboard-light-200dpi.png`, `dashboard-dark-200dpi.png`) — `下载方式` renders in Microsoft YaHei UI (no SimSun fallback), `aria2` renders monospace, `Extension Host 未注册` (`--danger`) matches left sidebar `服务状态`, header `● 等待服务` uses soft warning style, `.empty-icon` uses unified `1px solid var(--border)` border.
  2. **Desktop Account Batch (`账号归档`) & custom `DatePicker`**: **PASS** (`batches-datepicker-light-200dpi.png`, `batches-datepicker-dark-200dpi.png`) — 2+3 symmetric grid (`用户名` + `X 主页地址` / `开始日期` + `结束日期` + `数量上限`), monospace inputs (`mono-input`), custom `DatePicker` (`YYYY-MM-DD`, `1px solid var(--border)` + `10px` radius, `7px` button radius, neutral `清除` + green `今天`, no Chromium native blue controls, no overlap with `创建并开始发现`).
- Remaining `BLOCKED` / `NOT_RUN` items (recorded in `docs/validation/windows-queue.md`):
  - `100% DPI` Dashboard & BatchesPage screenshot check: **NOT_RUN** (host primary display kept at 200% DPI).
  - Edge/Chrome X profile `批量归档` sibling button placement (`[data-testid="userActions"]`) & tweet `保存`/`排队中` live page verification, real X `批量归档` -> Desktop 3-pane workspace E2E, `T2.2` mid-discovery cancel/kill, 「应用设置 → 应用更新」UI download/folder handoff, browser auto-pairing cold-start/reconnect, multi-photo/video & Telegram send: **BLOCKED** (requires interactive user browser with X login & Telegram credentials; deferred to Manual Windows Validation Queue).
  - Authenticode signing: **NOT_RUN / BLOCKED** (`Cert:\CurrentUser\My -CodeSigningCert` count = `0`).

### Previous cursor (retained for context — 2026-12-01, `v0.3.0-pre1` pre-release preparation on `dev`, `READY_FOR_WINDOWS`)

- Owner: Cross-platform Owner → Windows Platform Owner (`READY_FOR_WINDOWS`; `WINDOWS_BLOCKING`: none).
- Branch: **`dev`**, base **`9b97df3c`** + uncommitted `v0.3.0-pre1` UI/Extension polish batch.
- Input revision: **`89836a7f`** → **`9b97df3c`** (`v0.3.0-pre1`) + UI/Extension polish (`extension/src/content-core.js`, `desktop/src/pages/dashboard-page.jsx`, `desktop/src/pages/batches-page.jsx`, `desktop/src/components/ui/date-picker.jsx`, `desktop/src/components/icon.jsx`, `desktop/src/style.css`).
- Completed UI/Extension fixes (verified on Linux):
  1. **X profile `批量归档` button placement** (`extension/src/content-core.js`): inserts as sibling before `[data-testid="userActions"]` in `actionButton.parentElement` rather than nesting inside the `⋯` `<button>`.
  2. **Dashboard typography, contrast & state parity** (`dashboard-page.jsx`, `style.css`): `下载方式` uses body font (no SimSun fallback), `13px`/`12px` component row hierarchy vs `12px` detail, higher-contrast `--foreground-secondary` (`#404040`) / `--foreground-muted` (`#525252`), `Extension` row in `运行环境` unified with `extensionSidebarState` (`Host 未注册` + `--danger`), header `等待服务` badge uses `warning` variant, `.empty-icon` unified to `1px solid var(--border)` with compact `.empty-jobs`.
  3. **BatchesPage custom `DatePicker` & 2+3 symmetric grid** (`date-picker.jsx`, `batches-page.jsx`, `style.css`): replaced native `<input type="date">` with token-styled `DatePicker` (`YYYY-MM-DD`, neutral/forest-green palette, `7px`/`10px` radii), added `mono-input` on handle/URL/limit inputs, aligned 2+3 grid so `开始日期`/`结束日期` sit side-by-side without overlapping submit button.
- Remaining `WINDOWS_VERIFICATION_PENDING`:
  1. Visual screenshot verification on Windows WebView2 (200% & 100% DPI, Light/Dark) for Dashboard, BatchesPage + `DatePicker` popover, and Edge/Chrome X profile `批量归档` sibling placement.
  2. Existing interactive E2E queue items in `docs/validation/windows-queue.md`.
- Release notes: [`docs/release/notes/v0.3.0-pre1.md`](../release/notes/v0.3.0-pre1.md); index: [`docs/release/release-history.md`](../release/release-history.md).
- Cross-platform review of `89836a7f`:
  - Accepted all `CROSS_PLATFORM_REVIEW_REQUIRED` changes (`executor.rs`, `recovery.rs`, `runtime/startup.rs`, `batch.rs`, `startup_cas_crash.rs`, `windows_output_e2e.rs`, `.github/workflows/windows-release.yml`, `scripts/architecture-baseline.json`) and ran `cargo fmt --all` on `recovery.rs` and `startup.rs`.
- Linux verification after final edits: `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --offline -- -D warnings`, `cargo test --workspace --no-fail-fast --offline`, `npm --prefix extension test` (61/61), `npm --prefix desktop test` (282/285, 3 skipped), `npm --prefix desktop run check` (`vite v8.4.0`), `pytest sidecar/tests` (109/109), `check-architecture.mjs` (289 files, 0 findings), `docs-audit.mjs` all **PASS**.
- Next actions:
  1. Monitor `v0.3.0-pre1` `windows-release.yml` CI run (5 product assets + `Independent Windows WDIO` WebDriver mismatch fix verification).
  2. Windows Platform Owner executes the remaining interactive E2E items in `docs/validation/windows-queue.md` before `v0.3.0` GA freeze.

### Previous cursor (retained for context — 2026-12-01, `v0.3.0` Phase 4 Windows verification & `InternalRenameV2` wiring on `dev`, `READY_FOR_CROSS_PLATFORM`)

> Start here. Everything below this section is retained history and its state claims
> are not current.

### Cursor

- Owner: Windows Platform Owner → Cross-platform Owner (**`READY_FOR_CROSS_PLATFORM`**; `CROSS_PLATFORM_REVIEW_REQUIRED` for shared `desktop/src-tauri/src/executor.rs`, `desktop/src-tauri/src/executor/recovery.rs`, `desktop/src-tauri/src/executor/runtime/startup.rs`, `desktop/src-tauri/src/batch.rs`, `desktop/src-tauri/src/executor/tests/startup_cas_crash.rs`, `.github/workflows/windows-release.yml`, and `scripts/architecture-baseline.json`; `WINDOWS_BLOCKING`: none).
- Branch: **`dev`**.
- Input revision: **`ac9690b56e5f70d963598823a233243a0d4ce791`** (`ac9690b5`).
- Plan: [`docs/development/v0.3.0-plan.md`](../development/archive/v0.3.0-plan.md).
- Completed Windows Phase 4 changes & verification:
  1. **Windows `InternalRenameV2` production landing (`CROSS_PLATFORM_REVIEW_REQUIRED`)**:
     - Wired `v2_enrollment = containment_record_root(&self.config.staging_root).is_ok()` and `recover_startup` `enable_v2` in `desktop/src-tauri/src/executor/runtime/startup.rs`, and enabled `#[cfg(any(target_os = "linux", windows))]` on `recover_v2_on_runner` in `desktop/src-tauri/src/executor.rs` & `desktop/src-tauri/src/executor/recovery.rs` (using `ProductionCoordinator::open_from_workspace` + `with_windows_recovery_staging` on Windows).
     - Updated `windows_output_e2e.rs` to assert `archive_recovery_manifest_v2 == Committed`, and `startup_cas_crash.rs` (`startup_v2_missing_journal_remains_fail_closed`) to invoke `recover_startup_with_v2(false)` for the uncontained fallback branch.
  2. **CI WebDriver & Windows test environment fixes (`CROSS_PLATFORM_REVIEW_REQUIRED`)**:
     - Fixed `.github/workflows/windows-release.yml` (`Prepare WebDriver toolchain`): when `EDGEDRIVER_VERSION` is unset and `msedgedriver` major version mismatches `WebView2` runtime (e.g. `158` vs `157` in CI Run `46393758735`), download matching `edgedriver_win64.zip` into `$driverRoot\edgedriver-$webview2Version` and record `$edgeDriverPath` in `toolchain.json`.
     - Fixed `desktop/src-tauri/src/batch.rs` (`test_python_program`) to default to `"python"` on Windows instead of `"python3"` (Windows Store alias), resolving 3 Windows test failures.
     - Investigated `system_proxy_resolver::tests` 2 WinHTTP/PAC failures: confirmed host environment limitation (`WinHttpAutoProxySvc` blocks loopback PAC on Windows `10.0.29712` + `Bettbox`, reproduced identically by Microsoft upstream `os-proxy-resolver` `evaluate_pac_source_over_http`).
  3. **Gate checks & Release builds (`Vite v8.4.0` + `Python 3.14.10` + `PyInstaller 6.22.3`)**:
     - `cargo clippy --workspace --all-targets -- -D warnings`: **PASS** (0 warnings, 0 errors).
     - `cargo test -p xarchive-desktop --lib -- --skip system_proxy_resolver::tests::`: **PASS** (`354 passed, 0 failed, 3 ignored, 5 filtered`; includes `executor` **94/94**, `windows_output_e2e`, `windows_containment_e2e`, `containment_publication`, `updater` 4/4, `transport` 33/33, `batch::tests` 10/10).
     - `cargo test -p xarchive-workflow --test windows_native`: **PASS** (`22 passed, 0 failed, 3 ignored`).
     - `npm --prefix extension test`: **PASS** (`61 passed, 0 failed`); `npm --prefix desktop test`: **PASS** (`284 passed, 0 failed, 1 skipped`); `npm --prefix desktop run check` (`vite v8.4.0`): **PASS**; `python -m pytest sidecar/tests -q`: **PASS** (`83 passed, 26 skipped`).
     - Release binaries (staged in `target/live-e2e-ac9690b`): `xarchive-desktop.exe` SHA-256 `291A9673DB0912A78D2C5751B182D100237535E9DB3A8062BD5CE3939E7D6357`; `xarchive-downloader.exe` SHA-256 `FF1DA47FF60ADD0802EE6D42CD1196A4FFCF15B4B660606392EFE2AA231BFE2E`; `xarchive-native-host.exe` SHA-256 `6B1D8A7A4DB7C6B8401E457AE89989F8C991E87C99168CD6E4B0B3A7BF953E2A`.
     - `node scripts/check-architecture.mjs`: **PASS** (`289 files, 44 js/ts, 28 relative edges, 0 findings`); `node scripts/docs-audit.mjs`: **PASS**.
  4. **Deferred to Manual Validation Queue (`NOT_RUN` / `BLOCKED`)**:
     - Live interactive Edge + X-logged-in E2E (`批量归档` button -> Desktop 3-pane batch workspace), `T2.2` live mid-discovery kill, 「应用设置 → 应用更新」UI download/folder handoff, and auto-pairing cold-start/reconnect: **NOT_RUN** (deferred per user confirmation; staged at `target/live-e2e-ac9690b`).
     - Authenticode signing: **NOT_RUN / BLOCKED** (no local code-signing cert).
     - `system_proxy_resolver::tests` 2 WinHTTP/PAC tests: **FAIL (host environment)** on Windows `10.0.29712` + `Bettbox`.

### Previous cursor (retained for context — 2026-12-01, `v0.3.0` non-Windows batches implemented on `dev`, `READY_FOR_WINDOWS`)

- Owner: Cross-platform Owner → Windows Platform Owner (`READY_FOR_WINDOWS`; `CROSS_PLATFORM_CHANGE_REQUIRED` for `BrowserRequest::AccountBatchRequest` / `BrowserResponse::AccountBatchAccepted` & `InternalRenameV2` production wiring; `WINDOWS_BLOCKING`: none).
- Branch: **`dev`** (built on top of `bbdf9f6e`).
- Plan: [`docs/development/v0.3.0-plan.md`](../development/archive/v0.3.0-plan.md).
- Completed non-Windows batches (all verified on Linux):
  1. **Release assets & baseline cleanup**:
     - `.github/workflows/windows-release.yml` (`Publish without overwriting existing assets`), `docs/release/release-policy.md`, `docs/release/release-checklist.md`: GitHub Release distributes 5 product assets only (stopping `SHA256SUMS` & `release-manifest.json` Release upload while retaining CI internal verification).
     - `desktop/src-tauri/src/config/exchange.rs`: split `ConfigurationExchange` out of `config.rs` (`1136 -> 914` lines).
     - `desktop/src-tauri/src/lib.rs` & `desktop/src-tauri/Cargo.toml`: removed unused `tauri_plugin_shell`.
  2. **`InternalRenameV2` production landing (`xarchive-storage` + `archive.rs` + Linux `startup.rs`)**:
     - Implemented `ArchiveService::publish_internal_v2_attempt`, wired `PendingArchivePublication::finalize` to dispatch `InternalRenameV2` vs `InternalV1` by job contract, and enabled `v2_enrollment` + `recover_startup_with_v2(true)` when Linux writer containment is provisioned.
     - Added `publish_internal_v2_attempt_builds_manifest_and_finalizes_archive` test in `crates/xarchive-storage/src/tests/archive_service/v2_forward_publish.rs`.
  3. **Automated X account media batch archiving (`CROSS_PLATFORM_CHANGE_REQUIRED`)**:
     - `crates/xarchive-protocol/src/browser.rs` + `crates/xarchive-native-host/src/forwarding.rs` + `desktop/src-tauri/src/transport.rs` + `commands/batches.rs` (`take_pending_account_batch`): added `AccountBatchRequest` / `AccountBatchAccepted`.
     - `extension/src/content-core.js`, `content.js`, `background.js`: added X profile detection (`extractAccountProfile`) and profile-page `批量归档` button (`installAccountBatchButton`).
     - `desktop/src/pages/batches-page.jsx`, `main.jsx`, `style.css`: redesigned into 3-section PixivBatchDownloader-style batch workspace (config/filters, progress/control hub, candidate queue via `list_account_batch_candidates` + collapsible batch log).
  4. **Portable auto-update check & verified download (`desktop/src-tauri/src/updater.rs`, `commands/app.rs`, `settings-page.jsx`)**:
     - Added `check_for_updates`, `download_verified_update` (enforces GitHub Release native SHA-256 `digest` + byte-size + URL allowlist), and `open_update_folder`.
- Linux verification results (all **PASS** after final edit):
  - `cargo fmt --all -- --check`: **PASS**.
  - `cargo clippy --workspace --all-targets --offline -- -D warnings`: **PASS** (`0 warnings, 0 errors`).
  - `cargo test --workspace --no-fail-fast --offline`: **PASS** (`0 failed`; `xarchive-storage` 182 tests, `xarchive-desktop` 400 lib tests, `xarchive-protocol` 33 tests, `xarchive-native-host` 12 tests, `xarchive-core` 49 tests).
  - `.venv/bin/python -m pytest sidecar/tests -q`: **PASS** (`109 passed`).
  - `npm --prefix extension test`: **PASS** (`61 passed, 0 failed`).
  - `npm --prefix desktop test`: **PASS** (`282 passed, 0 failed, 3 skipped`).
  - `npm --prefix desktop run check` (`vite v8.4.0`): **PASS** (`204ms`).
  - `node scripts/check-architecture.mjs`: **PASS** (`287 files, 44 js/ts, 28 relative edges, 0 findings`).
- Remaining Windows-owned Phase 4 items (blocked on Windows environment / not executable on Linux):
  1. CI `Independent Windows WDIO` (`Prepare WebDriver toolchain` failure) & Windows host `system_proxy_resolver::tests` (2 WinHTTP/PAC failures) & `T2.2` live mid-discovery kill.
  2. Windows `InternalRenameV2` `recover_v2_on_runner` + NTFS/IOCP E2E validation.
  3. Live Edge/Chrome X profile `批量归档` button -> Desktop batch workspace E2E & portable auto-update live download/folder handoff E2E.

### Previous cursor (retained for context — 2026-11-30, `v0.2.1` `RESTRICTED` release freeze & `dev` → `main` integration)

> Start here. Everything below this section is retained history and its state claims
> are not current.

### Cursor

- Owner: Cross-platform Owner (**`v0.2.1` release integration on `main`**; `WINDOWS_BLOCKING`: none).
- Branch: **`dev` → `main` (fast-forward)**, tag **`v0.2.1`**.
- Source baseline: **`8802320d27c94e5364e1cff3e8348bb77db6b9c0`** + `python314.dll` CI fix & `v0.2.1` release documentation commit.
- Release authorization (`docs/release/release-policy.md` §6 `RESTRICTED`):
  - Deleted 0-asset `v0.2.1` (`3336a990`) and failed `v0.2.2` (`8a478b80`, CI Run `46389085586` failed on hardcoded `python312.dll`), fixed `windows-release.yml` & `windows-worker-artifact.yml` to `python314.dll`, and re-tagged `v0.2.1` on `main`.
  - Release notes: [`docs/release/notes/v0.2.1.md`](../release/notes/v0.2.1.md); index: [`docs/release/release-history.md`](../release/release-history.md).
  - Non-PASS / deferred items recorded explicitly: `T2.2` live mid-discovery kill (`NOT_RUN`), 2 pre-existing Windows host WinHTTP/PAC tests (`FAIL`), Authenticode signing (`NOT_RUN / BLOCKED`).
  - All open PRs (`#14–#31`) are closed; `dev` & `main` carry `Vite 8.4.0`, `winreg 0.56.0`, Node `24` LTS, and Python `3.14`.

### Previous cursor (retained for context — 2026-11-30, Windows `3f7dc2a` + PR #31 `winreg 0.56.0` validation on `dev`)

> Start here. Everything below this section is retained history and its state claims
> are not current.

### Cursor

- Owner: Windows Platform Owner → Cross-platform Owner (**`READY_FOR_CROSS_PLATFORM`**; `CROSS_PLATFORM_REVIEW_REQUIRED` for PR `#31` `Cargo.toml`/`Cargo.lock` merge; `WINDOWS_BLOCKING`: none).
- Branch: **`dev`**.
- Source baseline: **`3f7dc2a14b887ba7b270197320f81213e23b9e68`** (`3f7dc2a`).
- Windows-landed integration:
  - **PR #31 (`winreg 0.55.0 -> 0.56.0`)**: Merged onto `dev` (`cae6e09`) after verifying `cargo clippy --workspace --all-targets -- -D warnings` **PASS** (0 warnings, 0 errors) and `cargo test -p xarchive-desktop --lib windows_transport` **PASS 8/8** with zero source adaptation needed.
- Windows release builds & toolchain verification at `3f7dc2a` + PR `#31` (`cae6e09`):
  - `cargo test -p xarchive-workflow --test windows_native`: **PASS** (`22 passed, 0 failed, 3 ignored`, including `junction_ancestors_and_leaf_lock_reparse_are_rejected`).
  - `npm ci` (`patch-wdio-tauri-service` patched 4 files): **PASS**.
  - `npm --prefix extension test`: **PASS** (`59 passed, 0 failed`).
  - `npm --prefix desktop test`: **PASS** (`284 passed, 0 failed, 1 skipped`).
  - `npm --prefix desktop run check` (`vite v8.4.0`): **PASS** (`357ms`).
  - `Python 3.14.10` `python -m pytest sidecar/tests -q`: **PASS** (`83 passed, 26 skipped, 0 failed`).
  - Sidecar `xarchive-downloader.exe` (`PyInstaller 6.22.3` + `Python 3.14.10` + `include_python_license.py`): **PASS**, SHA-256 `7EEA2410954153B1F956D595B27496855C7D6452FB53D3E3604564318A31EA39` (Python licence `935cf13e19f8c31b497d20b05d73623431a226b230c3599bc30fa3348979bc68`, OpenSSL 3 licence `7d5450cb2d142651b8afa315b5f238efc805dad827d91ba367d8516bc9d49e7a`).
  - Standard Release `xarchive-desktop.exe` (`npm --prefix desktop run build:tauri`, `vite v8.4.0` + `winreg 0.56.0`): **PASS**, SHA-256 `58A0591E689380A14C74BDF8A657A9E694FDB21157425D172870B58776AD1C55`.
  - `cargo test -p xarchive-workflow --lib` (`TW2TG_DESKTOP_KEEPER_EXE` set): **PASS 25/25**.
  - `cargo test -p xarchive-sidecar-supervisor --lib` (`PYTHON=python`): **PASS 12/12**.
  - `cargo test -p xarchive-desktop --lib transport` (`PYTHON=python`): **PASS 33/33**.
  - `node scripts/docs-audit.mjs` & `node scripts/check-architecture.mjs`: **PASS** (`287` files, `0` findings).
- Cross-platform Owner next actions (`CROSS_PLATFORM_REVIEW_REQUIRED`):
  1. Review PR `#31` (`winreg 0.56.0` in `desktop/src-tauri/Cargo.toml` / `Cargo.lock`) on Linux and proceed with final release wrap-up (`v0.2.2` / `v0.2.1` follow-up).
- `WINDOWS_BLOCKING`: **none**.

### Previous cursor (retained for context — 2026-11-30, `v0.2.1` `RESTRICTED` release freeze)
- `CROSS_PLATFORM_REVIEW_REQUIRED` reconciliation:
  - Reviewed and accepted Windows-landed `@tauri-apps/plugin-dialog` `^2.8.4` (`package.json` / `package-lock.json`), `desktop/src-tauri/build.rs` `rerun-if-changed`, Windows-target `#[cfg_attr]`/`#[cfg]` Clippy cleanups, and `scripts/architecture-baseline.json` (`287` files, `0` findings); ran `cargo fmt --all` on `executor.rs`, `production.rs`, and `proxy.rs` and resealed `scripts/architecture-baseline.json`.
- Linux verification results (all **PASS** after final edit):
  - `cargo fmt --all -- --check`: **PASS**.
  - `cargo clippy --workspace --all-targets --offline -- -D warnings`: **PASS**.
  - `cargo test --workspace --no-fail-fast --offline`: **PASS**.
  - `npm --prefix extension test`: **PASS**.
  - `npm --prefix desktop test`: **PASS** (`282 passed, 0 failed, 3 skipped`).
  - `npm --prefix desktop run check`: **PASS** (`vite build` in `919ms`).
  - `node scripts/docs-audit.mjs`: **PASS**.
  - `node scripts/check-architecture.mjs`: **PASS** (`287` files, `0` findings).
  - `git diff --check`: **PASS**.
- Security disposition (18 open GitHub Dependabot alerts reported on default branch):
  - **All 18 alerts are already patched on `dev`**: `vite` (`7.3.7`, resolves #16–#20), `undici` (`6.29.1` under `@wdio/tauri-service`/`webdriver` and `7.30.2` at root, dev-only tooling not bundled into `xarchive-desktop.exe` or `extension/`, resolves #21, #23, #31–#37), and `rustls` (`0.23.46` in `Cargo.lock`, resolves #26–#29). Alerts remain open on GitHub solely because the default branch has not yet been fast-forwarded from `dev`.
- Release-candidate admission status (per `docs/release/release-policy.md` & `release-checklist.md`):
  - **Code/build/UI core gates**: **PASS** (Linux & Windows `cargo clippy --workspace --all-targets -- -D warnings` **PASS**, Windows Release `xarchive-desktop.exe` & `xarchive-downloader.exe` built and E2E verified for single-photo/multi-photo/single-video, fresh-DB account batch, X detail-page Extension button, Telegram auto-send, and native `plugin:dialog|ask`).
  - **Remaining non-PASS items** (must be explicitly recorded in release notes or closed before `v0.2.1` GA):
    1. `T2.2` live mid-discovery kill of a slow / cookie-authenticated account batch: **NOT_RUN** on Windows (covered by `xarchive-workflow` `25/25` on Windows & Linux).
    2. Windows host `system_proxy_resolver::tests` (`native_winhttp_distinguishes_direct_from_pac_failures` & `native_pac_failure_blocks_http_client_and_child_start`): **FAIL** (2 pre-existing host WinHTTP/PAC environment failures).
    3. Authenticode signing (`Cert:\CurrentUser\My -CodeSigningCert` count = `0`): **NOT_RUN / BLOCKED** (no code-signing certificate on host).

### Previous cursor (retained for context — 2026-11-30, Windows `abb395a` fixes & dialog ACL verification)

### Previous cursor (retained for context — 2026-11-30, Windows `8312ae1` E2E verification)

### Previous cursor (retained for context — 2026-11-30, Windows `9b50ebf` validation)

### Previous cursor (retained for context — 2026-11-29, Windows `d2a252cd` / `a51988c7`)

### Cross-platform batch status — 2026-11-29, `dev` @ `0dec938b` (exploration only, no code change)

> Appended by the Cross-platform Owner. The eight next actions above are still
> open. This subsection records verified repository facts and the diagnosis the
> next Task needs; it changes no ownership and claims no fix.

- Repository state: branch `dev`, source HEAD `0dec938b` == `origin/dev` `0dec938b`; working tree clean apart from this documentation commit, which adds **no source change** and stays local until the batch's final handoff push; `git stash list` holds only two unrelated stashes from `cross-platform/automatic-pairing-reconcile`. **No code file was edited in this batch.**
- Checks executed (read-only):
  - `node scripts/check-architecture.mjs`: **FAIL** `287 files, 2 findings` — `crates/xarchive-win-job-iocp/src/lib.rs` `129 -> 159` (+30), `crates/xarchive-workflow/src/windows_containment.rs` `1451 -> 1445` (-6). Expected unmet reseal from Windows `c607cde8`; action 7 owns it.
  - `node scripts/docs-audit.mjs`: **PASS** (4 pre-existing long-prose warnings in `docs/validation/windows-validation-history.md` L199/203/207/211).
  - `git diff --check`: **PASS** (exit 0).
  - `wc -l`: `xarchive-win-job-iocp/src/lib.rs` `159`, `windows_containment.rs` `1445`, `writer_domain.rs` `987` — confirms those baseline rows are stale.
  - `cargo test` / `cargo clippy` / `npm --prefix extension test` / `npm --prefix desktop test` / `npm --prefix desktop run check`: **NOT_RUN** (no source change exists to validate yet).
- Root-cause diagnosis for action 1 (established by reading the code; not yet by a failing test):
  1. `transport.rs:133` `handle_archive_request` always derives `job_id = archive-<tweet_id>-<now>` (`executor.rs:218`, `executor.rs:241`), so a second click produces a **different** job id.
  2. `executor.rs:643` `StorageJobPersistence::create_or_reuse` only reuses when the database rejects the *same* job id; a new timestamp yields `created = true`, so `application_service.rs:137` `submit_and_schedule_persisted` schedules a **second** execution that re-downloads and re-publishes into the existing destination → `ARCHIVE_PUBLISH_FAILED: file error: rename destination already exists`.
  3. The reuse fallback is dead for finished work: `crates/xarchive-storage/src/database/jobs.rs:675` `active_job_for_tweet` filters `state IN ('QUEUED','VALIDATING','METADATA_READY','TG_METADATA_SENDING','TG_METADATA_SENT','DOWNLOADING','DOWNLOADED','TG_MEDIA_UPLOADING')` and therefore **excludes `COMPLETE`**.
  4. `executor.rs:922` `snapshot_for_tweet` delegates to the same `active_job_for_tweet`, so `transport.rs:284` `handle_query_status` answers `NOT_ARCHIVED` for an already-`COMPLETE` tweet; `extension/src/content-core.js:194-199` maps that to `idle` → label `保存`. That is exactly the `T4.1` symptom, and it means the bounded poller from `16818c37` polls correctly but receives `NOT_ARCHIVED`.
  5. `transport.rs:533` `transport_reuses_existing_job_for_duplicate_archive_request` does not cover this: it replays the *same* `BrowserRequest` against `InMemoryJobPersistence` and only asserts the echoed `request_id`, never that a second submission maps onto the first job id.
- Implementation map (entry points verified on disk):
  - Action 1: `desktop/src-tauri/src/transport.rs` (`handle_archive_request`, `handle_query_status`), `desktop/src-tauri/src/executor.rs` (`ArchiveJobSubmissionAdapter::prepare*`, `create_or_reuse`, `snapshot_for_tweet`), `crates/xarchive-storage/src/database/jobs.rs` (add a terminal-inclusive latest-job-per-tweet lookup; keep `active_job_for_tweet` semantics for scheduling/recovery), `extension/src/content-core.js` (`archiveStatusToUiState`, `setArchiveButtonState` labels at `244-254`). Required regression: two submissions for one tweet with **different** timestamps reuse the `COMPLETE` job and never re-publish.
  - Action 2: `extension/src/content-core.js:284` button `cssText` is currently `height:28px; padding:2px 9px; margin:0 4px 0 8px`. Target `24–26px`, keep `align-items:center`, balance left/right margin.
  - Action 3: `desktop/src/pages/shared.jsx:14` `JobRow` (failed rows still use the neutral `archive` glyph and a raw `last_error_code：last_error_message` `<small>`), `desktop/src/pages/shared.jsx:12` `MetricCard`, `desktop/src/pages/dashboard-page.jsx`.
  - Actions 4–6: `desktop/src/main.jsx:412-425` sidebar (`存储` L417, `记录导入` L418, `设置` L424), `desktop/src/pages/storage-page.jsx:13-17`, `desktop/src/pages/preview-accept-page.jsx:56`, `desktop/src/pages/settings-page.jsx:28` (`title="设置"`, eyebrow `XARCHIVE / SETTINGS`), `desktop/src/pages/download-config-page.jsx:27-39` (`#output-settings` 归档输出设置) and `:66-74` (`#download-settings`).
  - Action 7: `crates/xarchive-workflow/src/writer_domain.rs:758` `temp_root` is inside `#[cfg(test)] mod tests` but is only consumed by `#[cfg(unix)]` tests, so it is dead code on Windows; gate it or allow it, then reseal with `node scripts/check-architecture.mjs --write-baseline` and confirm only those two rows change (no entry added or removed).
- Do not regress already-merged shared contracts from `codex/windows-validation-7450451b` / `b2a41a45`: opt-in WDIO specs `transfer-switch-held-busy` / `transfer-switch-moved-focus`, `statusMessageClass`, `EmptyState`, static non-collapsible `SettingsSection` cards, `PathDisplay`, `--focus-ring` `#0067c0`, `--success` `#2e6f59`.
- Preserve history: `540ce28..8eeb709` on `backup/windows-local-8eeb709` must not be rewritten; reconcile through Git only.

---

## Previous Cursor — 2026-11-27, Extension active-job polling on `dev`

### Cursor

- Owner: Cross-platform Owner → Windows Platform Owner (**`READY_FOR_WINDOWS`**; `WINDOWS_BLOCKING`: none).
- Branch: **`dev`**.
- Source baseline: **`014d0742`** (`785b288e` Windows live Edge + X findings; single-photo `.jpg` + `image/jpeg` completed in 5s).
- Completed Cross-platform fix on `dev`:
  1. **Bounded active-job `query_status` polling in Extension ([`content-core.js`](../../extension/src/content-core.js), [`content.js`](../../extension/src/content.js), [`content.test.js`](../../extension/tests/content.test.js))**:
     - Added `createStatusPoller` (`intervalMs: 1500`, `maxAttempts: 120`) in `content-core.js` and wired `content.js` (`onArchive`, `onArticles`, and `visibilitychange`) to track any tweet button in `queued` or `running` state.
     - Background polls use `showChecking: false` (no `检测中…` flicker), transition buttons automatically (`● 排队中` → `● 归档中` → `● 已归档` `#2e6f59`), and stop polling on terminal states (`complete` / `failed` / `auth_required`), disconnect, `maxAttempts`, or `document.hidden === true` (resuming on tab visibility).
     - Added `createStatusPoller polls queued/running tweets until terminal and respects hidden/stop` unit test.
- Linux validation gates passed on `dev`:
  - `npm --prefix extension test`: **PASS** (`59 pass, 0 fail`)
  - `npm --prefix desktop test`: **PASS** (`285 tests: 282 pass, 0 fail, 3 Windows-only skipped`)
  - `npm --prefix desktop run build`: **PASS**
  - `node scripts/check-architecture.mjs`: **PASS** (`287 files, 0 findings`)
  - `node scripts/docs-audit.mjs` & `git diff --check`: **PASS**
- Windows Platform Owner next actions (see [Windows queue](../validation/windows-queue.md) & [Windows validation history](../validation/windows-validation-history.md)):
  - Reload `extension/` on `dev` (no Rust/Sidecar code changed since `785b288e`) and re-verify live Edge + real X tweets (single photo / multi-photo `2123437310977163454` / single video `2124843923462074816`), confirming:
    1. Clicking `保存` transitions automatically `● 排队中` → `● 归档中` → `● 已归档` (`#2e6f59`) without refreshing the X page;
    2. Multi-photo & single-video tweets archive with proper extensions and `mime_type`, plus remaining Telegram E2E / Authenticode checks.
- `WINDOWS_BLOCKING`: **none**.

---

## Previous Cursor — 2026-11-27, Windows `785b288e` live Edge + X findings on `dev`

### Cursor

- Owner: Windows Platform Owner → Cross-platform Owner (**`READY_FOR_CROSS_PLATFORM`**; `CROSS_PLATFORM_CHANGE_REQUIRED`; `WINDOWS_BLOCKING`: none).
- Branch: **`dev`**.
- Source baseline: **`785b288e325abef72f3ee8dbd765e90c0fdc5cc2`** (`785b288e`, media extension/MIME completion, tweet button states & Dashboard UI polish).
- Windows release builds & tests verified at `785b288e`:
  - Standard Release `xarchive-desktop.exe`: SHA-256 `9417479bc7f0e22adfd5a96d77cd7d24e52954d888ece5503570152fbe1b519d`.
  - Sidecar `xarchive-downloader.exe`: SHA-256 `663742e86391923dcf0d8ac3126f922d4ac4a5723a5ba40a0ef65129829044b7`.
  - `python -m pytest sidecar/tests -q`: **PASS** (`79 passed, 26 skipped, 0 failed` — `test_downloader_args.py` & `test_extraction_only.py` all passed on Windows).
  - `npm --prefix extension test`: **PASS** (`58 passed, 0 failed`).
- Live Edge + real X account test (`target/live-e2e-785b288e`):
  - **PASS**:
    - Media file extension & MIME completion verified end-to-end: `archive-2125853813256986653-2026-11-27T05:08:45Z` completed in 5s (`05:08:45Z -> 05:08:50Z`), saving `HYA5ZOMbUAAAJzF.jpg` (`115475` bytes) with `"mime_type": "image/jpeg"` in `tweet.json` and Explorer preview working.
    - Tweet action bar `idle` (`保存`) & `queued` (`● 排队中`, amber pill + status dot) styling & spacing verified clean.
    - Desktop `--success` green unified with sidebar `#2e6f59`.
  - **FAIL (`CROSS_PLATFORM_CHANGE_REQUIRED`)**:
    1. **Browser button stays stuck on `● 排队中` after job reaches `COMPLETE`**: In `extension/src/content.js`, `onArchive` calls `applyArchiveStatus(button, response)` once on `archive_request` (`QUEUED`) and `onArticles` calls `query_status` once on DOM insertion, with **no periodic `query_status` polling** for `queued`/`running` buttons and **no WebSocket-to-tab push forwarding** from `background.js`. As a result, after Desktop finishes archiving (`COMPLETE`), the X page button remains on `● 排队中` until manual page refresh.
- Cross-platform Owner next actions:
  1. Add bounded `query_status` polling (e.g. while any mounted tweet button is in `queued`/`running`, stopping once terminal `complete`/`failed`/`auth_required` or hidden/disconnected) and/or forward Desktop status push updates to active X tabs so buttons transition from `● 排队中` -> `归档中` -> `已归档` (`#2e6f59`) automatically without page reload.
  2. Commit, push to `origin/dev`, and hand back `READY_FOR_WINDOWS` (remaining live checks: multi-photo/single-video `785b288e+` re-check, Dashboard `最近任务` visual re-check, Telegram E2E, Authenticode signing).
- `WINDOWS_BLOCKING`: **none**.

---

## Previous Cursor — 2026-11-27, Windows `8eff58a4` live Edge + X findings on `dev`

### Cursor

- Owner: Windows Platform Owner → Cross-platform Owner (**`READY_FOR_CROSS_PLATFORM`**; `CROSS_PLATFORM_CHANGE_REQUIRED`; `WINDOWS_BLOCKING`: none).
- Branch: **`dev`**.
- Source baseline: **`8eff58a4`** (Sidecar `--no-download` / `stdin=DEVNULL` & Extension UI polish).
- Windows release builds verified at `8eff58a4`:
  - Standard Release `xarchive-desktop.exe`: SHA-256 `4a25e70129ab3ed8bdd6056a33b707c097a86f8a7fa85a5ae7dfa39d88a5334f`.
  - Sidecar `xarchive-downloader.exe`: SHA-256 `168cfc0112028031115f36c34383fec18e994eab3855d542d1f432f95d8693d5`.
- Live Edge + real X account test (`target/live-e2e-8eff58a4`):
  - **PASS (core archiving pipeline & `options.html`)**:
    - `gallery-dl.exe` (`1.32.12`) with `--no-download` + `stdin=DEVNULL` extracted metadata without 300s hang; `aria2c.exe` downloaded and archived 2 real tweets to `COMPLETE` in 5–6s each (`archive-2126116583437471755-2026-11-27T03:42:28Z` 03:42:28Z→03:42:34Z; `archive-2123437310977163454-2026-11-27T03:43:54Z` 03:43:59Z, 7 photos verified by SHA-256 in `tweet.json`).
    - `extension/options.html` first card bottom `#message` whitespace & `.switch` vertical centering resolved.
  - **FAIL (`CROSS_PLATFORM_CHANGE_REQUIRED`)**:
    1. **Downloaded media files lack file extensions**: `download/Tweets/<id>/` and `tweet.json` save X media as extensionless filenames (e.g. `HXf25EvbUAAcGX2`, `"mime_type": null`) because X `pbs.twimg.com/media/<id>?format=jpg` carries format in query/metadata rather than URL path; Windows Explorer shows generic `文件` without thumbnails or file association.
    2. **X tweet action-bar status button (`extension/src/content-core.js`)**: `queued` (`排队中`) / status states use neutral resting button styling instead of semantic softened state feedback (`--warning` / status dot), tight vertical padding + thin SVG stroke, asymmetric spacing between X share/download icons, and blurred button (`7px`) vs read-only badge (`999px`) boundary.
    3. **Desktop Dashboard UI polish (`desktop/src/`)**:
       - `最近任务`: `archive-<id>-<timestamp> · post` wraps mid-timestamp (`2026-11-`) and duplicates the right-side timestamp; 19-digit Tweet ID in title uses proportional font above monospace subtitle.
       - Two greens on one screen: main `--success` bright emerald clashes with sidebar `#2e6f59` forest green; secondary caption grey is too light.
       - `运行环境`: `下载方式 aria2` config row misuses a green health dot; `最近任务` card header duplicates page header `刷新`.
    4. **`sidecar/tests/test_downloader_args.py` Windows portability**: 3 tests fail on Windows (`75 passed, 26 skipped, 3 failed`) because `Path("/tmp/staging").is_absolute()` is `False` on Windows.
- Cross-platform Owner next actions:
  1. Preserve/infer media file extensions (`.jpg`/`.png`/`.mp4` from `gallery-dl` `extension` / URL `?format=` / `Content-Type` / magic bytes) before final publication so Windows Explorer opens and previews archived media cleanly.
  2. Apply semantic status styling & spacing to `extension/src/content-core.js` (`排队中`/running states vs `7px` action button / `999px` badge) and polish Desktop Dashboard (`最近任务` key wrapping/tabular IDs, unify `--success` to `#2e6f59` palette, neutral dot for `下载方式`, remove duplicate `刷新`).
  3. Fix `Path("/tmp/staging")` in `sidecar/tests/test_downloader_args.py` to use `tmp_path` or `.resolve()`, commit, push to `origin/dev`, and hand back `READY_FOR_WINDOWS`.
- `WINDOWS_BLOCKING`: **none**.

---

## Previous Cursor — 2026-11-27, Windows `602a78f5` live Edge + X findings on `dev`

### Cursor

- Owner: Windows Platform Owner → Cross-platform Owner (**`READY_FOR_CROSS_PLATFORM`**; `CROSS_PLATFORM_CHANGE_REQUIRED`; `WINDOWS_BLOCKING`: none).
- Branch: **`dev`**.
- Source baseline: **`602a78f5701422b7b8b90d9796da8b231cee7469`** (`602a78f5`, `LockScope::Job` colon fix & Extension options layout polish).
- Windows release build verified at `602a78f5`:
  - Standard Release `xarchive-desktop.exe`: SHA-256 `43e24abced57004f51ffe368eafef5316aa389491f6ad993f9e0d94ee6dce34b`.
- Live Edge + real X account test (`target/live-e2e-602a78f5`, `43e24abc...`, tweet `2125606699356635170`):
  - **PASS**: `LockScope::Job` ISO-8601 `:` fix worked (`archive-2125606699356635170-2026-11-27T02:05:06Z` progressed `QUEUED -> VALIDATING -> METADATA_READY -> DOWNLOADING`); sidebar `Extension` green `已连接`; `extension/options.html` flat `10px` card border (`1px solid #e5e5e5`), separated `当前状态` rows, and hidden troubleshooting note while WebSocket authenticated (`已认证 · 54559`).
  - **FAIL (`CROSS_PLATFORM_CHANGE_REQUIRED`)**:
    1. **Sidecar `gallery-dl` extraction failure & 300s hang**: `archive-2125606699356635170-2026-11-27T02:05:06Z` stalled in `DOWNLOADING` for 300s (`02:05:06Z` -> `02:10:06Z`) and failed `EXECUTOR_WORKER_FAILED` (`DOWNLOAD_TIMEOUT: gallery-dl timed out`, 0 files in `cache/staging` and `download/`). Direct invocation of bundled `gallery-dl.exe` (`1.32.12`) with `sidecar/src/xarchive_downloader/gallery_commands.py` (`build_extraction_command`) fails immediately (`rc: 2`) with `gallery-dl.exe: error: unrecognized arguments: --skip-download` (`gallery-dl 1.32.12` supports `--no-download` / `-s, --simulate`, not `--skip-download`). Also investigate why `gallery-dl.exe` stayed alive for 300s when spawned by `xarchive-downloader.exe` instead of failing fast.
    2. **`extension/options.html` / `options.css` layout**: empty `<p class="message" id="message">` keeps `min-height: 20px; margin: 12px 0 0;` (missing `:empty { display: none; }`), leaving excessive bottom whitespace inside the first card; `.switch` should ensure `flex-shrink: 0; display: inline-flex; align-items: center;`.
    3. **X tweet `保存` button (`extension/src/content-core.js`)**: line 239 still injects `border-radius: 999px` capsule pill, `padding: 4px 10px` (taller than X action-bar icons, misaligned baseline, inconsistent height vs reply bar), and green `rgba(46,111,89,0.10)` / `#2e6f59` styling in the `idle` state. Change to `7px` radius, neutral greyscale idle styling matching the desktop design system (`#171717` / `1px solid #e5e5e5` / theme-matched, compact height aligned with X action-bar icons, optional linear archive SVG icon), and reserve `#2e6f59` for `complete` (`已归档`).
- Cross-platform Owner next actions:
  1. Fix `sidecar/src/xarchive_downloader/gallery_commands.py` (`--skip-download` -> `--no-download` or `--simulate`, plus tests and fast-fail child process handling if `stdin`/pipe inheritance caused the 300s hang).
  2. Polish `extension/options.css` (`.message:empty { display: none; }`, `.switch` alignment) and `extension/src/content-core.js` (`7px` radius, neutral idle button, aligned height/baseline, linear icon).
  3. Commit, push to `origin/dev`, and hand back `READY_FOR_WINDOWS`.
- `WINDOWS_BLOCKING`: **none**.

---

## Previous Cursor — 2026-11-26, live Edge + X re-test at `0f27d39b` on `dev`

### Cursor

- Owner: Windows Platform Owner → Cross-platform Owner (**`READY_FOR_CROSS_PLATFORM`**; `WINDOWS_BLOCKING`: none).
- Branch: **`dev`**.
- Validated input revision: **`0f27d39b13d5b3fc2ae1410707ea003a8f8403c9`** (`0f27d39b`).
- Fresh Windows Release build at `0f27d39b`:
  - Standard Release `xarchive-desktop.exe` (`npm --prefix desktop run build:tauri`): **PASS**, SHA-256 `aaf380a31df7a847db648653f8bf593241442c65827eb51675908c77f36f84db`.
  - Targeted unit tests at `0f27d39b`: `npm --prefix extension test` **PASS 58/58**; `cargo test -p xarchive-desktop --lib combine_browser_connection_promotes_authenticated_websocket --quiet` **PASS 1/1**.
- **Live Edge + real X re-test (`target/live-e2e-0f27d39b`, `aaf380a3...`)**:
  - **Verified fixed**:
    1. Sidebar `服务状态 → Extension` now shows green **`已连接`** when WebSocket is authenticated (`53887`).
    2. `extension/options.html` no longer uses legacy purple (`#171717` button, `#2e6f59` toggle, centered `.card-heading`).
    3. Jobs no longer stall silently in `QUEUED`: `archive-2125900602010206383-2026-11-26T11:40:59Z` transitioned to `FAILED` with explicit `EXECUTION_SESSION_FAILED` diagnostics in SQLite.
  - **Root cause found (`CROSS_PLATFORM_CHANGE_REQUIRED`)**:
    1. **Every real browser-submitted job fails `EXECUTION_SESSION_FAILED` before `claim_attempt`**:
       - Recorded error: `could not establish execution session for archive-2125900602010206383-2026-11-26T11:40:59Z: job or destination is not a usable coordination scope`.
       - Root cause in [`crates/xarchive-workflow/src/coordination.rs`](../../crates/xarchive-workflow/src/coordination.rs) L179–185: `lock_file_path` digests `LockScope::Destination` with `digest_name()`, **but passes `LockScope::Job(job_id)` verbatim to `LockName::new(job_id)`**, which rejects `:` (colons). Meanwhile [`desktop/src-tauri/src/executor.rs`](../../desktop/src-tauri/src/executor.rs) L218 generates every real job ID as `format!("archive-{}-{timestamp}", ...)` with an ISO-8601 timestamp containing `:` (e.g. `2026-11-26T11:40:59Z`), causing `LockError::InvalidName` → `SessionError::InvalidScope` on every real browser job. Hash `LockScope::Job` with `digest_name` (or use a filename-safe `LockName` / job ID) and add a regression test with an ISO-8601 `archive-<id>-<timestamp>` job ID.
    2. **Extension options page layout & component polish ([`extension/options.css`](../../extension/options.css) / [`options.html`](../../extension/options.html))**:
       - Cards still use `border-radius: 14px` + `box-shadow` instead of desktop `10px` radius + flat `1px solid #e5e5e5`; `h2` and `.card-heading p` have `0` gap; `当前状态` rows lack clean separators and still display the failure troubleshooting `.note` unconditionally when WebSocket is already authenticated.
- `WINDOWS_BLOCKING`: **none**.

---

## Previous Cursor — 2026-11-26, live Edge + X test findings on `dev`

### Cursor

- Owner: Windows Platform Owner → Cross-platform Owner (**`READY_FOR_CROSS_PLATFORM`**; `WINDOWS_BLOCKING`: none).
- Branch: **`dev`**.
- Source baseline: **`e4b99e3467a8e6b5d079af8c56a1754bb4b9d3a4`** (`e4b99e3`, Windows `976e03f1` validation write-back).
- **Live Edge + real X account test (`target/live-e2e-976e03f1`, `46fda15f...`)**:
  - **Passed**: Extension loaded in real Edge, Native Host / WebSocket paired (`WebSocket 已认证 · 64619`), Sidecar `xarchive-downloader.exe` reached `sidecar: handshake ready`, and tweet `2125606699356635170` persisted `JOB_CREATED` (`archive-2125606699356635170-2026-11-26T07:38:39Z`, `archive_job_requests` schema v3) in `archive.sqlite3`.
  - **Findings (`CROSS_PLATFORM_CHANGE_REQUIRED`)**:
    1. **Job stuck in `QUEUED` (`排队中`)**: No `StateChanged` event or error log was emitted after `JOB_CREATED`. In [`application_service.rs`](../../desktop/src-tauri/src/executor/runtime/application_service.rs), `schedule_persisted` runs `StorageJobPersistence::open` / `ProductionCoordinator::from_admission` / `boundary.execute_on_runner(job_id).and_then(resolve_session_run)` on a detached thread and silently drops errors or `Reschedulable` outcomes (`else { return; }` / `let _ = ...`) without logging or failing/rescheduling the `QUEUED` job. Diagnose why `execute_on_runner` exited before `claim_attempt` in the live portable session and surface/handle errors deterministically.
    2. **Extension UI consistency**:
       - [`extension/options.css`](../../extension/options.css): still uses legacy purple (`#9b63e9`, `#a76be7`, `#7e48ce`, `#d9bdf7`) instead of the desktop palette (`#171717` primary button, `#2e6f59` toggle, `#0067c0` focus ring, `#e5e5e5` border); `.card-heading` lacks `align-items: center` (toggle vertically misaligned), and `h2` / `.card-heading p` / `.state-line` spacing is too tight.
       - [`extension/src/content-core.js`](../../extension/src/content-core.js): inline button style (`color:#c6f277;background:#1b2a1b;border:1px solid #53684b`) clashes with X's tweet action bar across light/dark themes.
    3. **Sidebar `Extension` status shows `未连接` while WebSocket `Desktop 观察` shows `已连接`**:
       - In [`desktop/src-tauri/src/commands/extension.rs`](../../desktop/src-tauri/src/commands/extension.rs) (`#[cfg(windows)]`), `browser_connection` only reads `state.transport_server.session.browser_connection()` (Named Pipe) and does not combine `state.websocket_server`'s live authenticated WebSocket state, even though the comment claims both sources are combined. As a result, `extensionSidebarState` in [`ui-state.js`](../../desktop/src/lib/ui-state.js) shows red `未连接` in the sidebar whenever the extension is connected over WebSocket without a recent Named Pipe request.
- Retained `976e03f1` build & prior checks below for reference:
  - Standard Release `xarchive-desktop.exe`: **PASS**, SHA-256 `5bf1180a29e420d3a5cfe2348b3f7009ae552edc8bcaf11b8b896efa733234d0` (live test build `46fda15f807b0f4550ce934a6119ea690b223997b26f5e5efe98c688095178f8`).
  - WDIO dev-channel Release `xarchive-desktop.exe`: **PASS**, SHA-256 `5bdefb4b32603bb316f6d90d717ab8fa5118461f911a615d7adedebb2f72f759`.
  - Host / runtime: Windows `10.0.29712` (`BuildNumber: 29712`), WebView2 Evergreen `158.0.4370.33`, EdgeDriver `157.0.4341.60`, `200% DPI`, `1080×760` viewport.
- Source baseline: **`fda4b7ff`** (`ComponentManager::from_root` package catalog loader) + this Phase 2.1 batch.
- Completed Cross-platform batch on `dev`:
  1. **Security triage closure**: Dismissed unpatchable Dependabot alerts `#1` (`glib`), `#4` / `#6` (`extract-zip`), and `#38` (`basic-ftp`) on GitHub as `tolerable_risk` per user confirmation and recorded the disposition in [`docs/development/security-remediation-plan.md`](../development/security-remediation-plan.md). Kept `dev -> main` merge deferred until `v0.2.1` GA.
  2. **Phase 2.1 (`aria2-only` media transfer convergence)**:
     - [`desktop/src-tauri/src/config.rs`](../../desktop/src-tauri/src/config.rs): `DownloadConfig::default()` now defaults `use_aria2: true` while keeping the `use_aria2` field deserializable so legacy `config.json` / configuration exchange files with `use_aria2: false` continue loading cleanly.
     - [`desktop/src-tauri/src/production.rs`](../../desktop/src-tauri/src/production.rs), [`result_mapping.rs`](../../desktop/src-tauri/src/production/result_mapping.rs), [`sidecar_operations.rs`](../../desktop/src-tauri/src/production/sidecar_operations.rs): production builds (`#[cfg(not(test))]`) remove the `gallery-dl` direct-download branch and unconditionally run `gallery-dl` extraction-only → `aria2` transfer → Rust staging verification (legacy `execute_gallery_dl_archive` / `download_v2` retained under `#[cfg(test)]` only for existing test fixtures).
     - [`desktop/src-tauri/src/runtime.rs`](../../desktop/src-tauri/src/runtime.rs), [`startup.rs`](../../desktop/src-tauri/src/executor/runtime/startup.rs), [`commands/app.rs`](../../desktop/src-tauri/src/commands/app.rs), [`commands/settings.rs`](../../desktop/src-tauri/src/commands/settings.rs): `RuntimeState`, `ExecutorConfig::from_env`, and `app_status` enforce `use_aria2 = true`; `set_use_aria2(false)` fails closed.
     - [`desktop/src/pages/download-config-page.jsx`](../../desktop/src/pages/download-config-page.jsx), [`dashboard-page.jsx`](../../desktop/src/pages/dashboard-page.jsx), [`main.jsx`](../../desktop/src/main.jsx): removed the dual-backend switch (`useAria2` toggle), updated `#transfer-backend-settings` to the `aria2-only` pipeline description, and updated Dashboard status chips (`下载方式: aria2`, `aria2: 已检测到/未检测到`).
     - Updated [`desktop/test/ui-wiring.test.mjs`](../../desktop/test/ui-wiring.test.mjs), [`desktop/test/settings-render.test.mjs`](../../desktop/test/settings-render.test.mjs), [`config/tests/telegram.rs`](../../desktop/src-tauri/src/config/tests/telegram.rs), [`config/tests/exchange.rs`](../../desktop/src-tauri/src/config/tests/exchange.rs), [`commands/settings.rs`](../../desktop/src-tauri/src/commands/settings.rs), and resealed [`scripts/architecture-baseline.json`](../../scripts/architecture-baseline.json).
  3. **Phase 2.2 (`Production V2` / `InternalRenameV2`)**: deferred / remains fail-closed (`startup.rs` lacks a native Windows `recover_v2_on_runner` adapter, and current Linux container environment `/non-systemd` has no delegated cgroup v2 for delegated V2 gates).
- Linux validation gates passed on `dev`:
  - `cargo fmt --all -- --check`: **PASS**
  - `cargo build -p xarchive-workflow --bin xarchive-lock-probe --features __lock_probe --offline`: **PASS**
  - `cargo test --workspace --no-fail-fast --offline`: **PASS** (0 failed across all workspace crates & doctests; delegated cgroup tests remain `ignored`)
  - `cargo clippy --workspace --all-targets --offline -- -D warnings`: **PASS**
  - `npm --prefix desktop test`: **PASS** (`285 tests: 282 pass, 0 fail, 3 Windows-only skipped`)
  - `npm --prefix desktop run build`: **PASS**
  - `npm --prefix extension test`: **PASS** (`57 pass, 0 fail`)
  - `node scripts/check-architecture.mjs`: **PASS** (`287 files, 0 findings`)
  - `node scripts/docs-audit.mjs` & `git diff --check`: **PASS**
  - `python3 -m pytest sidecar/tests`: **NOT_RUN** (`pytest` not installed in `/usr/bin/python3`; `sidecar/` unchanged)
- Executed Windows checks at `976e03f1`:
  - `cargo test -p xarchive-desktop --lib commands::settings --quiet`: **PASS 11/11** (`342 filtered out`).
  - `cargo test -p xarchive-desktop --lib windows_contained_aria2_supervisor_drains_and_authorizes_publication --quiet`: **PASS** (real Windows `aria2c.exe` contained transfer drain & publication).
  - `npm --prefix desktop test`: **PASS** (`tests 285`, `suites 17`, `pass 284`, `fail 0`, `skipped 1` POSIX-only skip).
  - Real WebView2 Phase 2.1 `aria2-only` & `Core Bootstrap` `.dependency-missing` (`5bdefb4b...`, Light + Dark, isolated root `target/ui-p21-root-976e03f1-20261126161335` with fixture `components/catalog.json`, evidence `target/ui-p21-976e03f1-20261126161335/runner.log`, `1 passing (2.7s)`): **PASS** (`set_use_aria2(false)` IPC rejected `"aria2-only media transfer is enforced; gallery-dl direct download has been retired"`, `get_app_status` kept `use_aria2: true`, Dashboard `下载方式` fixed at `aria2`, `#transfer-backend-settings` had `0` switches and retained `#aria2-settings`/`.aria2-path-controls`, `#bootstrap-settings .dependency-status.dependency-missing` rendered `1px dashed` with `"组件目录需要设置1 catalog component(s) require setup · catalog 2026-11-26-fixture"`).
- Non-blocking release queue status (see [Windows queue](../validation/windows-queue.md) & [Windows validation history](../validation/windows-validation-history.md)):
  - Real external X / Telegram / Extension live-account end-to-end checks: **NOT_RUN** (no external live credentials in isolated run).
  - Windows Authenticode signing: **NOT_RUN** (`Cert:\CurrentUser\My -CodeSigningCert` count = `0`).
  - Legacy `desktop/e2e/specs/transfer-switch-*.e2e.mjs` & `transfer-save-failure.e2e.mjs` target the retired `use_aria2` toggle (`CROSS_PLATFORM_CHANGE_REQUIRED` for shared E2E cleanup/migration).
- `WINDOWS_BLOCKING`: **none**.

---

## Previous Cursor — 2026-11-26, post-`v0.2.1-pre2` Phase 0.1 + Phase 1.1/1.2 on `dev`

### Cursor

- Owner: Windows Platform Owner (**`WINDOWS_BATCH_CLOSED`** — M1–M3 passed; M4 closed as-is per Cross-platform Owner review; no open `CROSS_PLATFORM_CHANGE_REQUIRED`).
- Branch: **`codex/windows-validation-7450451b`**.
- Validated input revision: **`a5a2dd0d63d80c15e1c98c96fe9f09d5ec65aea9`** (`a5a2dd0d`, M1–M3 UI micro-polish & M4 review on top of `7cc91be9`).
- Fresh Windows Release build at `a5a2dd0d`:
  - WDIO dev-channel Release `xarchive-desktop.exe` (`npm --prefix desktop run build:tauri:wdio`, `XARCHIVE_RELEASE_CHANNEL="dev"`): **PASS**, SHA-256 `a5cf2dad0f5125a57e028c5834bc721515c41c13da8647e328a51b1449996406`.
  - Host / runtime: Windows `10.0.29712` (`BuildNumber: 29712`), WebView2 Evergreen `157.0.4341.60`, EdgeDriver `157.0.4341.60` (`E:\Shiraishi\VSCode Workspace\Tw2Tg\validation-artifacts\msedgedriver-157.0.4341.60\msedgedriver.exe`), `WDIO_DIRECT_DRIVER=1`, `devicePixelRatio: 2` (200% DPI), `1080×760` viewport.
- Executed Windows re-verification at `a5a2dd0d` (`a5cf2dad...`, Light + Dark, isolated root `target/ui-m1-m3-root-a5a2dd0d-20261125161154`, evidence `target/ui-m1-m3-a5a2dd0d-20261125161154/runner.log`, `1 passing (2.9s)`):
  - **M1 (`归档输出设置`)**: **PASS** — `#output-settings .batch-form-options + .settings-help` `marginTop: "12px"` in both Light & Dark.
  - **M2 (`下载器参数`)**: **PASS** — `#downloader-arguments .settings-panel-content .settings-message-error + .ui-button` `marginTop: "14px"` and measured vertical gap `14px` in both Light & Dark.
  - **M3 (`aria2` 面板)**: **PASS** — `.aria2-status-row code` & `.aria2-section-note code` render `"aria2c"` in `"Cascadia Mono", "Segoe UI Mono", Consolas, monospace`; unset `.aria2-path-controls .path-display` (`尚未检测到 aria2 可执行文件`) renders `1px solid`, `7px` radius, `8px 10px` padding, `minHeight: 46px`, and `--surface-subtle` (`rgb(250, 250, 250)` Light / `rgb(32, 35, 40)` Dark).
  - **M4 (`归档输出设置 / 配置交换` 长段文本 & `<textarea>` `resize: none`)**: closed as-is per Cross-platform Owner review.
  - **Prior PASS results**: R1 & non-zero Dashboard/Jobs metrics (`4f45874f`, `38208f34...`), R2–R6, R7 focus ring, `npm --prefix desktop test` (284 tests), and W7 opt-in WDIO specs (`focus`, `held-busy`, `moved-focus`) at `b2a41a45` (`0fcdf82a...`).
- Remaining non-blocking queue items (see [Windows queue](../validation/windows-queue.md) & [Windows validation history](../validation/windows-validation-history.md)):
  - `Core Bootstrap` missing-catalog `.dependency-missing`: **NOT_RUN** (`components.rs` embedded catalog `2026-09-20-u9` has `components_required: 0` until populated release assets ship).
  - Windows CI / Release pipeline (versioned release manifest inputs, release-asset activation, Authenticode signing): **NOT_RUN**.
- `WINDOWS_BLOCKING`: **none**.

---

## Previous Cursor — 2026-11-25, Windows manual 200% DPI review at `4f45874f`

### Cursor

- Owner: Windows Platform Owner → Cross-platform Owner (**`READY_FOR_CROSS_PLATFORM`**).
- Branch: **`codex/windows-validation-7450451b`**.
- Validated input revision: **`4f45874fe4a63d08df1d58d9fbdcf9c364228325`** (`4f45874f`, docs updated through `145bc5e`).
- WDIO dev-channel Release build at `4f45874f`: `xarchive-desktop.exe`, SHA-256 `38208f347c05c69b2a31a69cd7f4f383f5ca36919e7cc383464aa64a41141b71`.
- **Manual 200% DPI visual review completed (2026-11-25, 6 user screenshots of `38208f34...`)**:
  - **Confirmed PASS**: Dashboard empty state (`1px` dashed border) and shortened detail copy; Download Config `输出与配置` symmetry, `#2e6f59` active toggles, muted `#f4f4f4` read-only `gallery-dl` textarea with no resize grip, `--danger` alert strip container, `aria2` effective path display, and `1px` bordered disabled buttons (matching R3 WebView2 verification across Settings Extension & Download Config).
  - **Shared UI micro-polish findings (`CROSS_PLATFORM_CHANGE_REQUIRED` / `CROSS_PLATFORM_REVIEW_REQUIRED`)**:
    1. **M1 (`CROSS_PLATFORM_CHANGE_REQUIRED`)**: Download Config `归档输出设置` toggle row (`.batch-form-options`, [`download-config-page.jsx`](../../desktop/src/pages/download-config-page.jsx)) to the description paragraph below has only ~2–4px gap; increase to `10–12px`.
    2. **M2 (`CROSS_PLATFORM_CHANGE_REQUIRED`)**: Download Config `下载器参数` `.settings-message-error` ([`style.css`](../../desktop/src/style.css)) bottom to `保存下载器参数` button is ~6–8px; increase bottom spacing before `.button-row` to `12–16px`.
    3. **M3 (`CROSS_PLATFORM_CHANGE_REQUIRED`)**: `aria2` panel `aria2c` mentions ([`ui-state.js`](../../desktop/src/lib/ui-state.js), [`download-config-page.jsx`](../../desktop/src/pages/download-config-page.jsx)) lack monospace `<code>` styling, and the unset `当前生效的 aria2 可执行文件` path slot should use a `1px` bordered muted path container consistent with Storage/Settings.
    4. **M4 (`CROSS_PLATFORM_REVIEW_REQUIRED`, optional)**: long dense prose paragraphs in `归档输出设置` / `配置交换`, and editable `<textarea>` diagonal resize grip.
- **Automated WebView2 checks already PASS on `4f45874f` / `b2a41a45`**:
  - R1 (`4f45874f`, `38208f34...`): **PASS** (`target/ui-r1-4f45874f-20261125131321/runner.log`).
  - Non-zero Dashboard / Jobs metrics (`4f45874f`, `38208f34...`): **PASS** (`target/ui-nonzero-4f45874f-20261125142947/runner.log`).
  - R2–R6, R7 focus ring, `npm --prefix desktop test` (284 tests), and W7 opt-in WDIO specs (`focus`, `held-busy`, `moved-focus`): **PASS** at `b2a41a45` (`0fcdf82a...`).
- Remaining non-blocking queue items: `Core Bootstrap` missing-catalog `.dependency-missing` (**NOT_RUN**, embedded catalog `2026-09-20-u9` has `components_required: 0`), Windows CI / Release pipeline (**NOT_RUN**).
- `WINDOWS_BLOCKING`: **none**.

---

## Previous Cursor — 2026-11-25, Windows batch at `b2a41a45`

### Cursor

- Owner: Windows Platform Owner → Cross-platform Owner (**`READY_FOR_CROSS_PLATFORM`**).
- Branch: **`codex/windows-validation-7450451b`**.
- Validated input revision: **`b2a41a45513b93929dab7b41a80360067eb39fdb`** (`b2a41a45`, containing Round-2 UI polish + two WDIO specs + architecture baseline reseal `f0ff6fea` and docs follow-up `b2a41a45`, over `b5887417` / `4e427afc`).
- Fresh Windows Release builds at `b2a41a45`:
  - Standard Release `xarchive-desktop.exe`: **PASS**, SHA-256 `463da1ffb11b0275e04e7c7ee55d3c921b6a2744d9d84b35a585bbf404067797`.
  - WDIO dev-channel Release `xarchive-desktop.exe` (`--features wdio-e2e`, `XARCHIVE_RELEASE_CHANNEL="dev"`): **PASS**, SHA-256 `0fcdf82aad365b2912705a9e977936d878e78d23e6e62b3746698abc0ebc3f68`.
  - Host / runtime: Windows `10.0.29712` (`BuildNumber: 29712`), WebView2 Evergreen `157.0.4341.60`, EdgeDriver `157.0.4341.60` (`validation-artifacts/msedgedriver-157.0.4341.60/msedgedriver.exe`), `devicePixelRatio: 2` (200% DPI), `1080×760` viewport.
- Executed Windows checks at `b2a41a45`:
  - `npm --prefix desktop test`: **PASS** (`tests 284`, `suites 17`, `pass 283`, `fail 0`, `skipped 1` POSIX-only skip).
  - R1–R7 WebView2 acceptance (`0fcdf82a...`, Light + Dark, isolated root `target/ui-round2-root-b2a41a45-20261125121759`, evidence `target/ui-round2-b2a41a45-20261125121759/runner.log`, `1 passing (5.3s)`):
    - **R2–R6**: **PASS** (muted disabled `textarea` with `resize: none`; unified disabled buttons `opacity: 1`; full-width Telegram credential & proxy diagnose inputs; `BatchesPage` `.empty-jobs > .empty-icon` & static `StoragePage` card; `输出与配置` symmetry, `20px` gap, `text-wrap: pretty`, `aria2` `.path-display`).
    - **R1 (`.settings-message-error`)**: **PARTIAL / FAIL on `margin-top`** — alert strip styling (`1px`, `rgb(240, 184, 181)`, `7px`, `9px 11px`, `--danger-surface`) **PASS**, but `marginTop` inside `#downloader-arguments .settings-panel-content` resolved to `0px` instead of `12px` in both Light & Dark because `desktop/src/style.css` L253 (`.settings-panel-content .settings-message { margin: 0; }`) overrides L86 (`.settings-panel-content .settings-message-error { margin-top: 12px; }`). **`CROSS_PLATFORM_CHANGE_REQUIRED`**.
    - **R7 (`--focus-ring` & `html` scroll)**: focus ring (`2px solid rgb(0, 103, 192)` Light / `rgb(120, 186, 255)` Dark) **PASS**; `html` `overflowY: "hidden"` & `.main-panel` `overflowY: "auto"` **PASS**, with **`CROSS_PLATFORM_REVIEW_REQUIRED`** observation that in Dark mode with expanded Settings panels (`docScrollH: 1375`, `clientH: 760`), programmatic `window.scrollTo(0, 100)` still set `window.scrollY` to `100` in WebView2.
  - Opt-in WDIO specs (`0fcdf82a...`, `WDIO_ADVANCED=1`, isolated portable roots):
    - `transfer-switch-focus.e2e.mjs` (`WDIO_TRANSFER_SWITCH_GUI=1`): **PASS 1/1** (`target/w7-focus-b2a41a45-20261125121247/runner.log`).
    - `transfer-switch-held-busy.e2e.mjs` (`WDIO_TRANSFER_HELD_BUSY_GUI=1`): **PASS 1/1** (`target/w7-held-busy-b2a41a45-20261125121254/runner.log`).
    - `transfer-switch-moved-focus.e2e.mjs` (`WDIO_TRANSFER_MOVED_FOCUS_GUI=1`): **PASS 1/1** (`target/w7-moved-focus-b2a41a45-20261125121657/runner.log`).
- Remaining Manual Validation Queue (see [Windows queue](../validation/windows-queue.md) & [Windows validation history](../validation/windows-validation-history.md)):
  - 200% DPI visual eye-check: **BLOCKED** (`COMPUTER_USE_UNAVAILABLE` — `windows-computer-use` bound to virtual desktop `Backend`, unable to see `Main`).
  - Non-zero Dashboard/Jobs metrics & `Core Bootstrap` missing-catalog `.dependency-missing`: **NOT_RUN**.
  - Windows CI / Release pipeline (versioned release manifest inputs, release-asset activation, Authenticode signing): **NOT_RUN**.
- Cross-platform next actions:
  - Fix `desktop/src/style.css` R1 cascade (L253 `.settings-panel-content .settings-message` overriding L86 `.settings-message-error` `margin-top: 12px`) and review `window.scrollTo` root scroll behavior on tall Settings pages; hand back for R1 re-verification if needed.
- `WINDOWS_BLOCKING`: **none**.

---

## Previous Cursor — 2026-11-22, desktop UI consistency polish

### Cursor

- Owner: Cross-platform Owner. Handoff state: **`READY_FOR_WINDOWS`**.
- Branch: **`codex/windows-validation-7450451b`**.
- Input revision: **`28075a45`** (Windows return: `7450451b` + W3/W6 validation
  write-back `53d5ef02` + plan `28075a45`; contains the cross-platform implementation
  `e9a0c878` and is based on `35ba3479`).
- Cross-platform implementation revision: **`4c4c4f93`** (shared `desktop/src` UI +
  tests + reviewed architecture baseline).
- Handoff revision: the documentation commit after `4c4c4f93`; the branch tip is the
  handoff revision (`git rev-parse codex/windows-validation-7450451b`).
- `WINDOWS_BLOCKING`: **none**.

### Windows return accepted on its own terms

The Windows batch reported these results at `7450451b`; they are recorded as the
Windows Owner's evidence, not re-executed or widened here:

- W3 Rust suites `config::tests::exchange` 2/2, `commands::records` 13/13,
  `commands::settings` 11/11.
- W3 WebView2 IPC regressions: `configuration-preview-binding.e2e.mjs` PASS 1/1 (165 ms);
  `set_use_aria2` replacement-failure PASS 1/1 (479 ms, `reported: false`,
  `bytesUnchanged: true`); `transfer-save-failure.e2e.mjs` PASS 1/1 (232 ms,
  `before/after: false`, `errorReturned: true`, `persistedUnchanged: true`).
- W6: `offline-bundle-package.test.mjs` 7/7, `components` 6/6, Extension 57/57,
  `xarchive-download --lib` 52/52, and the real `aria2c.exe` dual-media 403 refresh
  PASS 1/1 (2.68 s) with one `GET` per media item.

Two of those results are the direct acceptance of this branch's previous shared work
(preview binding and the transfer-choice failure contract), so those rows can be closed
for their stated scope.

### Preserved unpushed Windows history — do not lose it

`backup/windows-local-8eeb709` / `codex/windows-validation-4ae46ed3` at
**`8eeb709b93f4df82578ef4aaa9ea2e2feee0d383`** holds **30 local-only commits**
(`540ce28..8eeb709` after `35ba3479`, covering W1/W2/W3/W4/W5). They are **not** on the
remote and **not** in this branch. Any later cross-platform review or integration must
keep that origin visible and reconcile through Git, not by copying files.

### Cross-platform work completed (this batch)

| Item | Change |
|---|---|
| Record import (`PreviewAcceptPage`) | Two card panels (export / import) with a real two-column export grid, polished subtitle, `.mono-input` root path and ID fields, `outline` exports with one primary accept, a `.button-row` action bar, `.preview-table` results and severity-aware messages. |
| Shared form controls | `.settings-field textarea` rule (7px radius, 10px padding, mono, resize), one stroke-SVG chevron for every `select`, toggle track on `--accent` (`#2e6f59` / `#3f9077`) with a softened unchecked track, and disabled buttons that drop the fill instead of looking half enabled. `.ui-button-destructive` now has CSS. |
| Surfaces | `html/body/#root` are full height with `body { overflow: hidden }`, so `.main-panel` is the only scroll container; it carries `--surface-subtle` and a thin themed scrollbar. Collapsible `SettingsSection`s are cards. |
| Dashboard / Jobs | Compact `.jobs-footer` action, defined `.dashboard-detail` at 12px, component rows as a dot/mono-name/state grid, neutral zero metrics on Dashboard and Account Batch, single-page pagination hidden, refresh in `<PageHeader>`, `.empty-icon` confirmed unified. |
| Download config | `statusMessageClass(...)` for all four messages (failures in `--danger`), top panels grouped in `.settings-layout`, exchange actions in one left-aligned `.button-row`, aria2 refresh moved into the panel body, download icon on the left, no far-right primary. |
| Settings / Telegram | One primary save per panel, inspection actions demoted to `outline`, `删除凭据` as `destructive`, no refresh beside the collapse chevron, stroke chevrons for both `<details>`, solid Bootstrap framing with dashed only when missing, semantic Telegram status dots, 3×3 diagnostics grid, Chinese-only proxy copy, mono URLs/identifiers. |
| Round-2 UI polish (§7, 200% DPI screenshots) | `.settings-message-error` padded `--danger-surface` + `7px` radius alert strip; `.settings-field textarea:disabled/:read-only` muted `--surface-muted` surface with `resize: none`; one disabled primitive for all button variants (same border/surface, no opacity); Telegram credential field and proxy diagnose URL expanded to full width (`max-width: none`); `BatchesPage` empty state uses centered `EmptyState` icon component; `StoragePage` single panel is non-collapsible `<Card>`; Download Config custom aria2 path shows a read-only mono `PathDisplay` placeholder before a pick; `.settings-fields + .batch-form-options` gap `20px`; top group heading `输出与配置` mirrors `下载设置`; `.dashboard-detail` uses `text-wrap: pretty`; `--focus-ring` kept at `#0067c0` (platform blue decision, not `--accent`). |
| Shared WDIO E2E specs | `transfer-switch-held-busy.e2e.mjs` and `transfer-switch-moved-focus.e2e.mjs` added (opt-in via `WDIO_TRANSFER_HELD_BUSY_GUI` / `WDIO_TRANSFER_MOVED_FOCUS_GUI`, isolated portable root marker); Windows Owner to run in the next batch. |
| Tests | 14 new assertions across `desktop/test/ui-wiring.test.mjs` (source contracts) and one new render test in `desktop/test/settings-render.test.mjs`; the two proxy-copy tests were updated to the localized contract instead of the old bilingual string. |

The per-item detail, including the three deliberate non-changes (native date inputs,
`.control-panel-content` gap, `.empty-icon`), is in
[Desktop UI Consistency and Polish Plan §6](../development/desktop-ui-consistency-polish-plan.md).
### Validation executed in this batch (Linux, frontend scope)

| Check | Result |
|---|---|
| `cargo test --workspace --offline` | **PASS** — every workspace member green (desktop lib, storage, download 54/54, workflow 24/24, workflow windows_native 22/22 (3 ignored), sidecar-supervisor, protocol, native-host, core, `xarchive-win-job-iocp`, doctests) |
| Desktop Node `npm test` | **PASS** — 284 tests, 281 pass, 3 Windows-only skip, 0 fail |
| `npm run check` (Vite build) | **PASS** (only the pre-existing dynamic-import chunk warning) |
| `node scripts/check-architecture.mjs` | **PASS** — 287 files, 28 relative edges, **0 findings** after resealing baseline for the three changed shared files (`settings-section.jsx`, `download-config-page.jsx`, `shared.jsx`) |
| `node scripts/docs-audit.mjs` | **PASS** |
| `git diff --check` | **PASS** |
| `cargo fmt --all -- --check` | **PASS** |

No shared-contract behaviour changed in this batch; `TransferFailure.completed`, the
preview revision derivation, and the executor replacement contract from the previous
batch remain intact and are not re-claimed. Nothing in this section is Windows evidence.

### Windows work required

1. Build a Release artifact from the handoff revision (`b5887417`) and run the UI
   acceptance matrix in [the plan §6.8](../development/desktop-ui-consistency-polish-plan.md#68-windows-acceptance-still-required):
   Record Import cards/mono/exports, Download Config error color (`--danger-surface`
   strip, not bare red text) and action rows, Settings single scrollbar and button
   hierarchy, the two disclosure chevrons, Bootstrap solid/dashed, Telegram status dots,
   the 3×3 diagnostics grid, no mixed-language proxy copy, Dashboard/Jobs compact action
   and 12px detail scale, neutral zero metrics, hidden single-page pagination.
2. Run the Round-2 polish items from §7 on real WebView2 at 200% DPI: error alert strip,
   disabled textarea muted surface without resize grip, one disabled primitive across all
   button variants, full-width Telegram credential field and proxy diagnose URL, centered
   `BatchesPage` empty state, static non-collapsible `StoragePage` card, read-only mono
   aria2 path placeholder, `输出与配置` top heading, 20px field/toggle gap, text-wrap
   `.dashboard-detail`, platform-blue focus ring.
3. Run the two approved WDIO E2E specs (`transfer-switch-held-busy.e2e.mjs`,
   `transfer-switch-moved-focus.e2e.mjs`, opt-in via
   `WDIO_TRANSFER_HELD_BUSY_GUI` / `WDIO_TRANSFER_MOVED_FOCUS_GUI`).
4. Every GUI item above is a visual property. The Linux checks are source and render
   contracts only; light/dark contrast, DPI 100/125/150/200 %, focus order and the
   single-scrollbar claim must be confirmed by eye on WebView2.
5. Keep the remaining Manual Validation Queue: real Edge/Chrome legacy-to-automatic
   pairing migration and its failure path, real six-component Offline Bundle
   assembly/startup/activation, W7 GUI/DPI matrix and held-busy/moved-focus checks, and
   the user-stopped proxy session `268c3d0` (PID `66204`, do not operate or close it).
6. Preserve the 30 unpushed commit history described above and reconcile it through Git.

### Windows validation required

The four items above and the still-open rows in
[`docs/validation/windows-queue.md`](../validation/windows-queue.md). This batch adds no
IPC, storage or protocol change, so no new automated Windows check is introduced.

### Known risks

- `.main-panel` is now the only scroll container and `body` is `overflow: hidden`. If a
  WebView2 build still shows an outer scrollbar, the remaining cause is `#root` sizing;
  only a real window proves the claim.
- The checked toggle moved from `--success` to `--accent`. Any screenshot-level review
  that expected the old bright green is superseded.
- Disabled controls no longer rely on `opacity`, so a disabled primary is a muted
  surface. Contrast and focus visibility must be re-checked at 200 % DPI.
- `statusMessageClass` classifies by Chinese failure keywords; a future English message
  would need an explicit severity instead of substring matching.
- The two `proxyCoverageText` tests were rewritten for the localized copy. The old
  bilingual expectation must not be restored.

### Next owner

Cross-platform Owner → Windows Platform Owner (**`READY_FOR_WINDOWS`**). Fetch the branch,
check out its tip (`b5887417`), confirm the revisions above, build the Release artifacts,
and start with the Settings and Download Config pages (single scrollbar and error-color
rendering are the two most visible changes), then the Round-2 polish matrix at 200% DPI
and the two approved WDIO specs.



## Retained history — 2026-11-22 Windows validation at `7450451b` (superseded cursor)

> Start here. Everything below this section is retained history and its state
> claims are not current.

### Windows validation cursor & branch reconciliation (2026-11-22)

- Owner: Windows Platform Owner → Cross-platform Owner (after reconciling local branch history).
- Branch: **`codex/windows-validation-7450451b`** (local validation branch).
- Input handoff revision: **`7450451be0e8be07eeffbb05c97fef2a05dd5a92`** (`7450451b`, containing cross-platform implementation `e9a0c8789de9959756ac4879e0605f7a8c3195bc`, branched from `35ba3479`).
- Preserved unpushed Windows local history: **`backup/windows-local-8eeb709`** / **`codex/windows-validation-4ae46ed3`** at **`8eeb709b93f4df82578ef4aaa9ea2e2feee0d383`** (30 local-only commits `540ce28..8eeb709` after `35ba3479`, covering W1/W2/W3/W4/W5 work). **Reconciliation required**: these 30 local Windows commits were not on `origin/codex/windows-validation-4ae46ed3` (`35ba3479`) and must be reconciled with `7450451b` via Git.
- Built Windows Release artifacts at `7450451b`:
  - Standard Release `xarchive-desktop.exe`: SHA-256 `37e98842a30ad1b9b0e463c5ce23e40a05391c3c4304eaf1f53c36e7748dcbb0` (**PASS**).
  - WDIO dev-channel Release `xarchive-desktop.exe` (`--features wdio-e2e`): SHA-256 `54682208b9c122e4eafbd327c1dc00b875d22778f5cfa8f0af11ae5e299aac08` (**PASS**).
  - Packaged `aria2c.exe` (`target\w6-aria-companion-21ae545\source\aria2c.exe`): SHA-256 `be2099c214f63a3cb4954b09a0becd6e2e34660b886d4c898d260febfe9d70c2`.
- Completed Windows validation on `7450451b`:
  - W3 Rust unit suites: `config::tests::exchange` **PASS 2/2**, `commands::records` **PASS 13/13**, `commands::settings` **PASS 11/11**.
  - W3 WebView2 IPC regressions (WDIO Release `54682208...`, `msedgedriver.exe` 153.0.4234.46 / WebView2 153.0.4234.48, isolated roots, unsandboxed loopback): `configuration-preview-binding.e2e.mjs` **PASS 1/1 (165ms)**; `set_use_aria2` replacement-failure fixture **PASS 1/1 (479ms)** (`reported: false`, `bytesUnchanged: true`); `transfer-save-failure.e2e.mjs` **PASS 1/1 (232ms)** (`before: false`, `after: false`, `errorReturned: true`, `persistedUnchanged: true`).
  - W6 non-GUI & real `aria2c.exe` dual-media 403 refresh: `offline-bundle-package.test.mjs` **PASS 7/7**; `xarchive-desktop --lib components` **PASS 6/6**; `extension` Node tests **PASS 57/57**; `xarchive-download --lib` **PASS 52/52**; real `aria2c.exe` dual-media 403 refresh (`windows_real_aria2`, unsandboxed loopback, temporary test file removed afterwards) **PASS 1/1 (2.68s)** observing one `GET` per media item (`GET /first` -> `GET /expired` 403 -> `GET /fresh`).
- Remaining Manual Validation Queue / Windows-owned items: real Edge/Chrome legacy-to-automatic pairing registration and failure path; real 6-component Offline Bundle assembly/startup/activation on Windows; W7 GUI/DPI matrix, held-busy/moved-focus checks, and stopped proxy session `268c3d0` (PID `66204`). See [Windows queue](../validation/windows-queue.md) and [Windows validation history](../validation/windows-validation-history.md).
- Cross-platform follow-up (`CROSS_PLATFORM_CHANGE_REQUIRED`): UI consistency and polish gaps verified against `desktop/src/` at `7450451b` (Record Import card/textarea/select/button hierarchy, Dashboard `.dashboard-detail` type inversion & full-width link button, Jobs empty pagination & refresh placement, zero-value metric accents, surface layering, Toggle track, and scrollbar styling) are recorded in [Desktop UI Consistency and Polish Plan](../development/desktop-ui-consistency-polish-plan.md) for Cross-platform Owner implementation.

---

## Previous Cursor — 2026-11-22, cross-platform follow-up

> Retained below from `7450451b` for traceability.

### Handoff identity check (recorded before any work)

The returning message named `8eeb709b93f4df82578ef4aaa9ea2e2feee0d383` as the Windows
hand-off commit, with `2717ead` and `5d8875c` as earlier Windows commits. **None of those
objects exist in the configured remote or in any fetched ref.** The remote branch
`codex/windows-validation-4ae46ed3` was at `35ba3479` (370 commits after `4ae46ed3`,
dated 2026-11-21), and the branch's `docs/status/platform-handoff.md` carried the
`Active Windows validation cursor — 2026-11-15` section rather than a 2026-11-22 cursor
or a `Cross-platform Owner Tasks` section.

Unpushed Windows local state is not a formal handoff (`AGENTS.md`), so this batch used
the **remote tip** as its input revision; the shared commits the message named
(`f52fa207`, `f15430a1`, `7cf82b46` and the W1/W6/W7 shared changes) are present there.
The Windows Platform Owner must confirm whether the named commits were pushed to another
remote or are still local. If they carry work that is not in `35ba3479`, they must be
published through Git before the next handoff, and this batch's shared changes must be
reconciled against them.

Two further review items in the message do not match this repository either: there is no
`crates/xarchive-win-job-iocp` crate (the workspace members are `xarchive-core`,
`xarchive-download`, `xarchive-native-host`, `xarchive-protocol`,
`xarchive-sidecar-supervisor`, `xarchive-storage`, `xarchive-telegram` and
`xarchive-workflow`), and a search for `unsafe {`, `unsafe fn`, `unsafe impl` and
`unsafe extern` across `crates/` and `desktop/src-tauri/src/` returns **zero** sites, so
there is no "single unsafe exemption" boundary to review. The shared surface that does
exist was reviewed instead.

### Cursor

- Owner: Cross-platform Owner. Handoff state: **`READY_FOR_WINDOWS`**.
- Branch: **`codex/windows-validation-4ae46ed3`**.
- Cross-platform input revision: **`35ba3479`** (remote branch tip, verified to contain
  `4ae46ed3` as an ancestor).
- Cross-platform implementation revision: **`e9a0c878`**.
- Handoff revision: the documentation commits after `e9a0c878`; the branch tip is the
  handoff revision. Resolve it with `git rev-parse codex/windows-validation-4ae46ed3`.
- `WINDOWS_BLOCKING`: **none**. No cross-platform work in this batch depended on a
  Windows result.

### Cross-platform work completed (this batch)

| Item | Change | Files |
|---|---|---|
| W3 preview binding (`f52fa20`/`f15430a`) | `ConfigurationExchange::preview` derives the commit revision from **the parsed document and the durable configuration bytes**, length-prefixed and domain-separated. A document edited after the preview mints a different revision, so `apply_configuration_exchange` refuses it as stale; a revision minted for an existing file no longer admits once the file is gone. | `desktop/src-tauri/src/config.rs`, `config/tests/exchange.rs`, `commands/records.rs` |
| W3 executor replacement (`7cf82b46`) | `set_use_aria2` rebuilds the executor **before** the durable write (`apply_transfer_choice`) and restores the previous executor when either half fails. A replacement failure leaves the file and `get_app_status` on the previous value instead of the Windows-observed `use_aria2: true` plus an error. | `desktop/src-tauri/src/commands/settings.rs` |
| W1 drain contract review | Reviewed `writer_lifecycle.rs`, `execution.rs`, `linux_containment.rs`, `windows_containment.rs`. The shared **consumer** boundary is one contract: attempt identity + workspace + operation token + the fixed `sidecar`/`aria2-0`/`aria2-1` role set, minted only by a platform adapter and validated against the live session and journal. The Linux cgroup adapter mints it. The Windows Job Object drain explicitly does **not** ("does not certify that every descendant handle has signalled"), and `authorize_*_recovery` is Linux-gated, so a Windows recovery returns `IncompleteDrain` (fail-closed). Conclusion: the boundary is genuinely shared on the validation side and deliberately unproven on the Windows minting side. No behaviour change; two collapsible-`if` sites and one test-module placement were linted. | `crates/xarchive-workflow/...` |
| W5 `InternalRenameV2` gate (`C1`) | Verified and left fail-closed: `ExecutorRuntime::recover_startup` hardcodes `recover_startup_with_v2(false)`, `v2_enrollment` defaults to `false` in both `ExecutorConfig` and `ArchiveApplicationService`, and `startup_v2_missing_journal_remains_fail_closed` pins that a contract-2 job is never published. **Do not enable** until the Linux/Cross-platform C1 lifecycle gate is accepted. | unchanged |
| W6 refresh retry semantics | Decided: re-downloading a completed item is **not** the intended contract. `TransferFailure` now carries the outcomes completed before it failed, and both refresh paths (`RefreshCoordinator`, production `transfer_with_one_refresh`) retry only `unfinished_plan(..)` and merge with `merge_outcomes(..)`. The second `GET` for an already-finished item is gone by construction. | `crates/xarchive-download/src/{driver,refresh,lib}.rs`, `desktop/src-tauri/src/production/transfer.rs` |
| W6 legacy auto-pairing migration | Switching a stored `legacy` token to `automatic` no longer persists the mode change first. `TransportBridge.saveWebSocketSettings` applies it in memory, connects, and lets `WebSocketBridge.connect` perform the durable rewrite only after a ticket authentication succeeds; on failure it cancels the retry and restores the stored legacy credential. | `extension/src/background.js`, `extension/tests/browser-pairing.test.js` |
| W6 Offline Bundle assembly | `assembleOfflineBundle` / `verifyOfflineBundle` / `createEmbeddedCatalog` derive every digest and size from the bytes on disk with the **same tree digest** `components.rs` verifies, refuse overlapping artifacts, incomplete component sets and an existing output root, write the bundle manifest and embedded catalog from one component list, and re-read the result. Runtime side: `load_catalog_file` + `ComponentManager::from_package_catalog` validate a package catalog with the embedded-catalog rules and fail closed on an invalid file. | `desktop/scripts/offline-bundle-package.mjs`, `desktop/test/offline-bundle-package.test.mjs`, `desktop/src-tauri/src/components.rs` |

### Validation executed in this batch (Linux, cross-platform scope)

| Check | Result |
|---|---|
| `cargo test -p xarchive-download -p xarchive-workflow --lib --offline` | **PASS** — download 54, workflow 49 |
| `cargo test --workspace --offline` | **PASS** — desktop lib **375 / 0 / 15**, storage **181 / 0 / 0**, download 54, workflow 49, sidecar-supervisor 31, protocol 17, native-host 11, core 5, every other member green |
| `node --test desktop/test/offline-bundle-package.test.mjs` | **PASS 7/7** (3 existing + tree digest, component description, assembly/verification, refusal cases) |
| Desktop Node `npm test` | **PASS** — 261 tests, 258 pass, 3 Windows-only skip, 0 fail |
| Extension Node `npm test` | **PASS 57/57** (the previously skipped legacy-migration test is enabled, plus a success-path test) |
| `cargo fmt --all -- --check` | **PASS** |
| `node scripts/check-architecture.mjs` | **PASS** — 283 files, 44 js/ts, 26 relative edges, **0 findings** (baseline resealed deliberately; the count deltas are this batch's reviewed change) |
| `node scripts/docs-audit.mjs` | **PASS** |
| `git diff --check` | **PASS** |
| `cargo clippy` | **Scoped**: no finding in any file this batch changed. `-D warnings` does **not** pass workspace-wide: `xarchive-storage` (5), `xarchive-sidecar-supervisor`, `archive.rs`, `executor/*` and `production/transfer.rs` carry pre-existing warnings in files untouched by both this batch and the Windows batch. Recorded as a baseline condition, not introduced here, and not used to claim a PASS. |

Not run, and not claimed: any Windows build, IPC, GUI, WebView2, packaging or bundle
artifact acceptance; the real `windows_real_aria2.rs`; real browser pairing.

### Windows work required

1. **Re-run the W3 IPC regressions** against this revision: the preview-binding fixture
   (`configuration-preview-binding.e2e.mjs`) must now fail closed on an edited document
   carrying the earlier revision, and the transfer-replacement fixture (`set_use_aria2`
   with a malformed `download.downloader_arguments`) must return the error while the
   configuration file and `get_app_status` stay `false`.
2. **Re-run `transfer-save-failure.e2e.mjs`**: the save-failure path now rebuilds the
   executor before the failed write and restores it afterwards; the assertions are
   unchanged, but the artifact must be rebuilt from this revision.
3. **Re-run the real dual-media 403 refresh** (`windows_real_aria2.rs`, still uncommitted
   on the Windows side): the expected observation changes from "second `GET` for the
   first item" to "one `GET` per media item". Commit the test only after it passes in
   that form.
4. **Offline Bundle**: assemble a real six-component bundle with this revision's
   `desktop/scripts/offline-bundle-package.mjs`, then validate layout, embedded-catalog
   parity, startup and activation on Windows. Versioned release inputs, signing and the
   hosted release remain Windows/CI-owned.
5. **Legacy browser pairing**: verify the migration path (stored legacy token → automatic
   bootstrap → token cleared only after authentication; a failed bootstrap keeps the
   credential) on real Edge/Chrome registrations.
6. **Unchanged Windows-owned items**: W2 junction/8.3 lock races, full desktop
   installer/signing, real credentials and Telegram delivery, W7 WebView2/EdgeDriver
   blocking and the GUI/DPI matrix, and the 2026-11-15 cursor items in the Windows queue.

### Windows validation required

The items above, plus every still-open row in
[`docs/validation/windows-queue.md`](../validation/windows-queue.md). This batch adds no
new Windows-owned implementation, so it opens no new manual step.

### Known risks

- `TransferFailure` gained a public `completed` field. Any Windows-side code constructing
  it as a literal must add the field; the workspace compiles today, but
  `windows_real_aria2.rs` lives outside Git.
- The preview revision changed its derivation, so a revision minted before this batch is
  not valid afterwards. That is intended: the old value did not bind the document.
- `set_use_aria2` performs two executor rebuilds on the failing-save path (apply, then
  restore). A restore that also fails is reported in the error text; the durable file and
  the reported configuration still hold the previous value, but the runtime may need a
  restart.
- The Offline Bundle catalog uses the exact artifact size as `max_size_bytes`, the
  tightest bound `components.rs` accepts for a pinned component. A component that must
  grow in place needs a new catalog entry, not a larger limit.

### Next owner

Cross-platform Owner → Windows Platform Owner. Fetch the branch, check out its tip,
confirm the revisions above, and start with the W3 IPC re-runs.



- Pinned gallery yt-dlp licence packaging `PASS` scoped at `b572933`; other components, redistribution obligations and hosted workflows remain open. `CROSS_PLATFORM_REVIEW_REQUIRED`. See [history](../validation/windows-validation-history.md).

## Active Windows validation cursor — 2026-11-22

- Real `aria2c.exe` W1 containment & W6 two-item 403 refresh `62739ba`: verified packaged `aria2c.exe` (SHA-256 `be2099c214f63a3cb4954b09a0becd6e2e34660b886d4c898d260febfe9d70c2`) together with current-source `target\release\xarchive-desktop.exe` (SHA-256 `21084508a17cce78400319bf1aee49968d2770e05562c6fb46d27dafc9b08ee3`): (1) `windows_contained_aria2_supervisor_drains_and_authorizes_publication` **PASS 1/1 (350 filtered)** exercising both `spawn_silent_with_environment` and real `Aria2Supervisor::spawn_windows_contained_owned` + IOCP `shutdown()` + `PublicationOwner::authorize`; (2) uncommitted `crates/xarchive-download/tests/windows_real_aria2.rs` two-item 403 refresh experiment **PASS 1/1** (`GET /first`, `GET /expired` 403, `GET /first` re-downloaded on refresh, `GET /fresh`), kept uncommitted pending Cross-platform Owner confirmation of refresh semantics. See `## Cross-platform Owner Tasks` below and [history](../validation/windows-validation-history.md).

- W3 `8d65866`: added real contained-writer maintenance-drain E2E tests (`windows_config_apply_e2e.rs`) using `xarchive-desktop.exe` (`21084508a17cce78400319bf1aee49968d2770e05562c6fb46d27dafc9b08ee3`) + Python v2 Sidecar, verifying cancel (`Err(LockError::Contended)` + immediate `try_enter` reopen), timeout (`Err(LockError::Contended)` + reopen), drain completion (`MaintenanceGuard` after IOCP drain + release), and `Err(LockError::Io)` distinction (`windows_config_apply_e2e` **PASS 2/2**, `executor::` **PASS 91/91**, `commands::records` **PASS 13/13**). Shared-owner W3 preview-binding and executor-replacement failure contracts remain open (`CROSS_PLATFORM_CHANGE_REQUIRED`); `CROSS_PLATFORM_REVIEW_REQUIRED` for `scripts/architecture-baseline.json`. See [history](../validation/windows-validation-history.md).

- Current-source Release Desktop build `9aaa83f`: rebuilt `target\release\xarchive-desktop.exe` (SHA-256 `21084508a17cce78400319bf1aee49968d2770e05562c6fb46d27dafc9b08ee3`) cleanly from `9aaa83f` and re-ran W1/W5/W4 suites against the fresh keeper binary: `xarchive-workflow --lib` **PASS 24/24**, `xarchive-desktop --lib executor::` **PASS 89/89** (260 filtered; includes `windows_containment_e2e` 4/4, `windows_output_e2e` 3/3, `startup_cas_crash` 7/7, `production_factory_attempt_tests` 2/2), `xarchive-download --lib` **PASS 51/51**. Packaged GUI launch, real remote extraction, and W3/W6/W7 remain open; local `9aaa83f`..`5d8875c` commits stay unpushed pending review. See [history](../validation/windows-validation-history.md).

- W4 `365ef5f`: added Windows output E2E suite (`windows_output_e2e.rs`) verifying D1 four export combinations (`false/false`, `true/false`, `false/true`, `true/true`), export-disabled `InternalV1` startup recovery, and `>260`-char long archive path publication (`windows_output_e2e` **PASS 3/3**, `executor::` **PASS 89/89**). Packaged Desktop GUI and real extraction remain open; `CROSS_PLATFORM_REVIEW_REQUIRED` for `scripts/architecture-baseline.json`. See [history](../validation/windows-validation-history.md).

- W5 `fa800c0`, `cacdc0c`: enabled Windows `InternalV1` startup crash recovery, `Downloading` predecessor drain takeover, normalized `Tweets/<id>` manifest check, and containment record removal only after proven IOCP drain (`windows_containment.rs`), plus live crashed-predecessor and corrupted-record E2E tests (`startup_cas_crash` **PASS 7/7**, `windows_containment_e2e` **PASS 4/4**, `executor::` **PASS 86/86**). `enable_v2` / contract `2` stays fail-closed on Windows; `CROSS_PLATFORM_REVIEW_REQUIRED` for `windows_containment.rs` and `scripts/architecture-baseline.json`. See [history](../validation/windows-validation-history.md).

- W1 `2717ead`, `95e8164`, `dcc84e3`: added `xarchive-win-job-iocp` safe IOCP wrapper, `WindowsWriterJob::stop_and_drain` descendant drain proof, `ProductionExecutionFactory` + `Aria2Supervisor::spawn_windows_contained_owned` wiring (unregistered `create_for_attempt` still refuses `WRITER_CONTAINMENT_UNAVAILABLE`), and Windows E2E grandchild-drain tests (`xarchive-workflow --lib` **PASS 24/24**, `xarchive-download --lib` **PASS 51/51**, `production_factory_attempt_tests` **PASS 2/2**, `windows_containment_e2e` **PASS 2/2** -> **4/4**). `CROSS_PLATFORM_CHANGE_REQUIRED` for authorized `writer_lifecycle.rs` / `execution.rs` / `lib.rs` recovery-drain generalization; `CROSS_PLATFORM_REVIEW_REQUIRED` for shared crates/tests/baseline. See [history](../validation/windows-validation-history.md).

## Active Windows validation cursor — 2026-11-15

- W2 `5d8875c`: fixed Windows destination lock identity in pure safe Rust for 1:1 `$UpCase` Unicode folding, missing-parent junction lock splitting, and 8.3 stem contention; `windows_native` **PASS 22/22 (3 ignored)**, `xarchive-workflow --lib` **PASS 21/21**, Desktop coordinator smoke **PASS 1/1**, `check-architecture.mjs` **PASS**. Three volume-8.3/env-var tests stay ignored; W1 descendant drain and Desktop publication remain open. `CROSS_PLATFORM_REVIEW_REQUIRED` for `tests/windows_native.rs` and `scripts/architecture-baseline.json`; see history.

## Cross-platform Owner Tasks

The following tasks belong to the **Cross-platform Owner** and require action/review on a Linux-native Git working tree after handoff from `codex/windows-validation-4ae46ed3` (`5d8875c`..`62739ba`):

### `CROSS_PLATFORM_CHANGE_REQUIRED` (Shared Contract / Architecture Changes)

1. **W3 Preview Revision Dual-Binding (`f52fa20` / `f15430a`)**: Bind the configuration exchange preview revision to both the candidate configuration document contents and the local persisted configuration so direct IPC (`apply_configuration_exchange`) rejects stale revisions when the document changed after preview. Windows Owner reruns IPC and GUI regressions afterward.
2. **W3 Executor Replacement Failure Contract (`7cf82b4`)**: Fix the shared configuration/executor/transport failure contract so that when executor replacement fails after saving a transfer setting, the new value is neither left persisted nor reported as applied. Windows Owner reruns actual IPC afterward.
3. **W1 Shared Recovery-Drain Generalization (`2717ead`)**: Review and formalize the cross-platform generalization of `VerifiedRecoveryDrain` and `RecoveryDrainBinding` in `crates/xarchive-workflow/src/{writer_lifecycle.rs, execution.rs, lib.rs}` so Linux cgroup and Windows Job Object recovery share one durable proof boundary.
4. **W5 `InternalRenameV2` / Recovery Contract `2` Production Gate (`C1`)**: Keep `enable_v2` fail-closed on Windows until Cross-platform Owner completes C1 whole-lifecycle gate acceptance and lifts the shared gate.
5. **W6 Offline Bundle Integration & Legacy Auto-Pairing Migration**: Define and implement the shared Offline Bundle assembly integration and legacy automatic-pairing migration path, with Windows Owner validating packaged Windows behavior.

### `CROSS_PLATFORM_REVIEW_REQUIRED` (Shared Code, Tests, Baseline Review & Linux Re-validation)

1. **Shared Crates, Tests & Architecture Baseline (`5d8875c`..`62739ba` + prior W3/W6/W7 commits)**: Review shared changes across `crates/xarchive-workflow`, `crates/xarchive-download`, `desktop/src-tauri/src/{archive.rs, executor*, production*}`, `scripts/architecture-baseline.json`, and prior shared packaging/UI/driver fixes; run `cargo test`, `node scripts/check-architecture.mjs`, and `node scripts/docs-audit.mjs` on Linux.
2. **W6 Two-Item Media 403 Refresh Semantics (`crates/xarchive-download/tests/windows_real_aria2.rs`, uncommitted)**: Confirm whether re-downloading an already-completed first item (`GET /first` issued before `/expired` 403 and again after URL refresh) matches the intended shared `Aria2TransferDriver` retry contract or whether completed items should be skipped across refresh retries.

- W6 `40d0fb6`: fixed shared transfer driver skipping unvisited pending downloads on an earlier item's failure; four mocked failure paths now request cancellation for all pending IDs, driver module **PASS 8/8**, real single-item aria2 refresh **PASS scoped**. Cancellation completion and W1 drain remain unproven; `CROSS_PLATFORM_REVIEW_REQUIRED`. See history.

- W6 `f8acbf7`: real packaged aria2 plus project driver classified loopback 403, executed one synthetic URL refresh and downloaded exact bytes **PASS 1/1 scoped**. Real extraction and contained Desktop execution remain open; shared-crate test `CROSS_PLATFORM_REVIEW_REQUIRED`. See history.

- W6 `5be33fc`: real packaged aria2, project supervisor and transfer driver completed one loopback media plan with exact output bytes, identity and path **PASS 1/1 scoped**. This is not the contained Desktop factory or W1 drain proof; shared-crate Windows test `CROSS_PLATFORM_REVIEW_REQUIRED`. See history.

- W2 `6710e9c`: NTFS and ReFS **FAIL** when an absent destination parent becomes a junction after the first guard: a second guard for the real destination succeeds. The separate no-replace move through the junction refused in the same fixtures. Ignored regression records the defect; fix this identity gap together with future 8.3 aliases without weakening the contract. `CROSS_PLATFORM_REVIEW_REQUIRED` for the shared-crate test; see history.

- W6 `1e32476`: project direct-child aria2 supervisor used the real packaged pinned binary for a loopback download, byte verification and secret-file cleanup **PASS 1/1 scoped**. This is not contained Desktop execution or W1 drain proof. Shared-crate Windows test needs `CROSS_PLATFORM_REVIEW_REQUIRED`; see history.

- W6 `8dfedb3`: credential test cleanup guards are now created after the absence check; native credential module **PASS 4/4**. Collision handling was reviewed but not exercised by deliberate injection; baseline `CROSS_PLATFORM_REVIEW_REQUIRED`. See history.

- W6 `0a714ba`: native Windows provider, production credential activation and persistent runtime database reopened in a fresh test process and revoked the synthetic credential **PASS 1/1 scoped**; identity transport simulated. Packaged Desktop restart, GUI secrecy and real Telegram acceptance remain open. Baseline `CROSS_PLATFORM_REVIEW_REQUIRED`; see history.

- W6 `45547de`: native Credential Manager synthetic credential read/replace/read across two fresh processes and cleanup **PASS 1/1 scoped**. Desktop restart, GUI secrecy and real Telegram send remain open; Windows test baseline needs `CROSS_PLATFORM_REVIEW_REQUIRED`. See history.

- W7 `35ba347`: committed transfer-switch keyboard regression attempted twice on Desktop `9984615`; both WebDriver sessions stayed blank before product assertions, **BLOCKED_AUTOMATION**. Preserve prior scoped actual GUI PASS and execute the committed regression with a working driver or manual equivalent; held-busy and moved-focus remain open. See history.

- W7 `268c3d0`: the planned isolated proxy save/restart check was stopped by the user before UI interaction and is **NOT_RUN**. The launched isolated Desktop PID `66204` was subsequently present at a read-only identity check; do not automatically operate or close the user's stopped session. See history and manual queue.

- W7 `c1af3b8`: proxy mode draft is separate from last-read configuration; frontend checks **PASS 86/86**, and actual Windows Release GUI at `9984615` passed synthetic system-to-manual and saved-manual-to-direct draft checks **PASS scoped**. Shared UI/test/baseline require `CROSS_PLATFORM_REVIEW_REQUIRED`; backend failure and wider GUI/DPI checks remain open. See history.

- W7 `1604de0`: clarified the unsaved manual-proxy status after actual GUI showed a contradictory prompt with valid draft input. Its own GUI recheck was **NOT_RUN** because desktop-control approval review failed at the usage limit; the later `9984615` artifact passed the revised draft-display checks above. `CROSS_PLATFORM_REVIEW_REQUIRED`; see history.

- W7 `bd9a4fd`: actual Windows Desktop system-mode proxy panel Tab traversal reached five controls with visible focus, and one Shift+Tab returned to Save, **PASS scoped**. Other modes, actions and DPI remain open. See history.

- W6 `fff091c`: Windows packaging subsystem **PASS 84/84**; WSL2 Linux diagnostic **PASS 83 / 1 Windows-only skip**. Hosted release and formal Linux Owner review remain open. See history.

- W6 `754bad8`: Linux WSL2 Node compatibility diagnostic for the shared packaging fixes **PASS 34 / 1 Windows-only skip** using `/tmp` fixtures; source was read from the Windows worktree, so Cross-platform Owner review and formal Linux-worktree validation remain open. See history.

- W6 `17b7a4a`: portable output can no longer overlap selected input paths according to the resolved pre-removal check; Windows packaging tests **PASS 35/35** and isolated Full assembly **PASS scoped**. Checks remain non-atomic against concurrent path replacement; shared packaging changes require `CROSS_PLATFORM_REVIEW_REQUIRED`. See history.

- W6 `8d1da29`: component root and nested junctions are rejected before portable output replacement; actual Windows packaging tests **PASS 34/34** and isolated Full assembly **PASS scoped**. Concurrent component-path replacement remains outside the proof; shared packaging change requires `CROSS_PLATFORM_REVIEW_REQUIRED`. See history.

- W6 `f5983af`: fixed portable-output validation accepting a Windows case alias of the project root and a junction escaping `dist-portable`; Windows targeted packaging tests and isolated Full assembly **PASS scoped**. Checks are repeated before removal but are not atomic against a concurrent path swap. Shared packaging changes need `CROSS_PLATFORM_REVIEW_REQUIRED`; see history.

- W7 `d8eab68`: current-source Windows Release Desktop GUI Space/visible focus/Enter round trip **PASS scoped**, with `use_aria2` observed true then false on disk. Actual held-busy and user-moved-focus checks and broader DPI matrix remain open. See history.

- W7 `19dbc22`: actual Windows Release GUI Space enabled transfer, focus visibly returned, and Enter restored gallery-dl with focus visible and persisted `use_aria2=false`: **PASS scoped**. Held-busy and moved-focus cases have Chromium component evidence only; current-source artifact and complete DPI matrix remain open. See history.

- W7 `551c170`: retained the opt-in marker-guarded actual Desktop keyboard regression; it is **NOT_RUN** in this form. The equivalent Space/focus/Enter subset passed by desktop control at `d8eab68`; remaining busy cases stay in the manual queue. Shared test requires `CROSS_PLATFORM_REVIEW_REQUIRED`.

- W7 `ab74351`: isolated Chromium 159 component fixture exercised Space, busy repeat refusal, restored focus, Enter and user-moved focus **PASS scoped**. Actual Windows Release GUI remains `BLOCKED_AUTOMATION`; manual queue stays open. See history.

- W7 `96f0fa5`: actual Windows GUI Space enabled the transfer choice, but after saving the switch lost focus to `BODY`; Enter then did not switch back, **FAIL scoped**. Fix `19dbc22` passed the scoped actual GUI key/focus rerun above after two WebDriver blank sessions. Busy protection and current-source acceptance remain open; shared UI changes require `CROSS_PLATFORM_REVIEW_REQUIRED`. See history.

- W3 `7cf82b4`: faulted executor replacement returned an error after the new transfer choice was persisted and reported by status: **FAIL scoped**. `CROSS_PLATFORM_CHANGE_REQUIRED`: Cross-platform Owner must resolve the shared configuration/executor/transport failure contract; Windows reruns actual IPC. See history.

- W3 `200b78b`: staged transfer-setting save addresses an observed write-failure mismatch between reported runtime configuration and unchanged disk. At `ca333fe`, fresh Release build and marked isolated Windows actual IPC regression **PASS scoped**; executor replacement failure is recorded separately above. Shared implementation/test/baseline require `CROSS_PLATFORM_REVIEW_REQUIRED`. See history.

- GitHub progress synchronization: source `200b78b`, branch `codex/windows-validation-4ae46ed3`; current and next owner remain Windows Platform Owner. W1–W7 remain incomplete. `desktop/src-tauri/Cargo.toml` is reported modified locally after an interrupted build, although Git reports no normalized content diff; the two existing untracked directories are excluded. Local `target/` logs and fixtures are not included in Git.

- W7 `9da670e`: with settings panels expanded, Tab/Shift+Tab traversed between theme and proxy headers and reached theme and logging controls, **PASS scoped**. Proxy interior, actions, focus appearance and DPI still need acceptance. See history.

- W7 `94541c0`: collapsed settings disclosures were reached in order with Tab and reverse order with Shift+Tab; keyboard focus matched `:focus-visible` with a nonzero solid outline, **PASS scoped**. Expanded controls and visual/DPI matrix remain open. See history.

- W7 `f46a7c5`: actual Windows WebView2 settings page, seven disclosure buttons toggled with Enter and Space; one Tab from collapsed theme header skipped its hidden control, **PASS scoped**. Initial driver session remained blank; complete keyboard traversal, visible focus and DPI remain open. See history.

- W3 `f15430a`: an opt-in, marker-guarded direct IPC regression now records the preview binding defect. It **FAILS** against Desktop `f52fa20` as expected; shared test requires `CROSS_PLATFORM_REVIEW_REQUIRED`. Cross-platform contract fix and Windows rerun remain open; see history.

- W3 `f52fa20`: editing an exchange document after preview previously left Apply enabled and wrote the unpreviewed document; the shared UI now invalidates that preview and actual Windows GUI `PASS` scoped. **Direct IPC still accepts a different document with the old revision**: `CROSS_PLATFORM_CHANGE_REQUIRED` for the shared preview/apply contract, because the current revision only binds persisted configuration. Cross-platform Owner must define and implement document plus configuration binding; Windows Owner reruns GUI and IPC tests. UI/test/baseline changes require `CROSS_PLATFORM_REVIEW_REQUIRED`. See [history](../validation/windows-validation-history.md).

- Desktop Node `9120515`: a Windows CRLF checkout broke an LF-only release-workflow test; its test reader now normalizes line endings. Native-account suite `PASS 253 / 0 / 1 skipped`; restricted-environment failures remain recorded separately. `CROSS_PLATFORM_REVIEW_REQUIRED`; see [history](../validation/windows-validation-history.md).

- W3 `faa2569`: actual configuration GUI displayed a simulated workspace-lock I/O failure distinctly from cancellation/timeout, preserved disk/runtime settings and allowed a later GUI apply `PASS` scoped. Real contained-writer lifecycle remains dependent on W1. `CROSS_PLATFORM_REVIEW_REQUIRED` for the shared test; see [history](../validation/windows-validation-history.md).

- GitHub progress snapshot: branch `codex/windows-validation-4ae46ed3`, input `4ae46ed3a2a26cd243b9b4366330966aec4d0fc0`, snapshot test revision `bc518c4` and documentation revision `38c3e07`. Current and next owner remain Windows Platform Owner; work has resumed with W1–W7 incomplete. The two pre-existing untracked local directories are not part of the snapshot. Cross-platform review and change requests remain open.

- W3 `cffd466`: actual configuration GUI timed out while a synthetic workspace holder was active, preserved disk/runtime settings, reopened admission and allowed later GUI apply `PASS` scoped. Real contained-writer timeout remains dependent on W1. `CROSS_PLATFORM_REVIEW_REQUIRED` for the shared test; see [history](../validation/windows-validation-history.md).

- W3 `bc518c4`: the actual configuration GUI cancelled a waiting apply against a synthetic workspace holder, preserved disk/runtime settings, reopened admission and allowed a later GUI apply `PASS` scoped. Real contained-writer cancellation remains dependent on W1. `CROSS_PLATFORM_REVIEW_REQUIRED` for the shared test; see [history](../validation/windows-validation-history.md).

- W7 `35719cb`: a timed-out run captured WebDriver appending the valid document to the invalid text; keyboard replacement with value verification passed 10 cycles, and the committed GUI regression passed invalid-to-valid preview, selective import and JSON/YAML export. Earlier unobserved timeouts remain unclassified. `CROSS_PLATFORM_REVIEW_REQUIRED`; see [history](../validation/windows-validation-history.md).

- W7 `920948b`: instrumented isolated GUI ran 20 valid/invalid preview cycles and accepted/read back a synthetic record `PASS` scoped; prior timeout remains unexplained because observation may change timing. See [history](../validation/windows-validation-history.md).

- W7 `b9f3598`: second valid preview timed out after one invalid cycle and the prior invalid-document message remained; instrumented separate retry completed five cycles, accepted one synthetic record and read it back `PASS` scoped. Failure cause remains undetermined; see [history](../validation/windows-validation-history.md).

- W7 `8142f91`: five valid/invalid record-preview cycles and a final valid recovery passed in one isolated Full GUI session. The first harness waited for preview before providing input and timed out; the historical intermittent timeout remains unexplained. See [history](../validation/windows-validation-history.md).

- W6 `468c5fc`: Release Desktop with unregister failure recovery built and passed isolated Full read-only Host status GUI `PASS` scoped. Actual registration, rollback failure and crash atomicity remain open. See [history](../validation/windows-validation-history.md).

- W6 `9e233c6`: denied access to the second browser reproduced partial Host unregistration. The Windows adapter now preopens and revalidates all keys and restores earlier values on later deletion failure; transport `PASS 8/8` scoped. Crash atomicity, rollback failure and live registration remain open; `CROSS_PLATFORM_REVIEW_REQUIRED` for baseline. See [history](../validation/windows-validation-history.md).

- W7 `486b28d`: isolated Full dark theme persisted after a verified Desktop process change, then system theme was restored `PASS` scoped on retry. First restart session stayed blank; OS appearance, DPI and full keyboard coverage remain open. See [history](../validation/windows-validation-history.md).

- W6 `8f2fe97`: Release Desktop with Host registration rollback built and passed isolated Full read-only other-package Host status GUI `PASS` scoped. Live registration, rollback failure and crash atomicity remain open. See [history](../validation/windows-validation-history.md).

- W6 `7752514`: removal of a registry key during repair reproduced a failure after the managed manifest had already changed. Registry values are now written before activation and restored on ordinary write/rename failure; native transport `PASS 8/8` scoped. Crash atomicity, rollback failure and live registration remain open. `CROSS_PLATFORM_REVIEW_REQUIRED` for baseline; see [history](../validation/windows-validation-history.md).

- W7 `dd69fc1`: isolated Full theme selector accepted keyboard End/Enter, saved dark, retained dark in a new WebDriver session, and accepted Home/Enter to restore system `PASS` scoped. Initial focus was scripted; OS theme, DPI and full keyboard matrix remain open. Initial incomplete-key sequence timed out; see [history](../validation/windows-validation-history.md).

- W6 `aea15ff`: Release Desktop with lock pinning rebuilt and isolated Full read-only Host status GUI `PASS` on retry; first WebDriver session stayed blank for 30 seconds and remains unexplained. Actual browser registration and W1/W2 production gates remain open. See [history](../validation/windows-validation-history.md).

- W6 `40be1aa`: the active registration lock was removable, permitting a replacement lock; Windows delete sharing is now denied and the full temporary-registry transport module `PASS 8/8`. Release build and `CROSS_PLATFORM_REVIEW_REQUIRED` baseline review remain open. See [history](../validation/windows-validation-history.md).

- W6 `ce88a04`: Release Desktop with the registration lock rebuilt; isolated Full read-only other-package Host status GUI `PASS` scoped. Live registration, older-version concurrency and post-activation failure remain open. See [history](../validation/windows-validation-history.md).

- W6 `6e66dff`: two controlled overlapping Host repairs reproduced activation of the wrong package despite reported success. Registration, repair and unregister now share a Windows file lock; native transport `PASS 7/7` scoped, including another process observing contention. Rebuild and real browser registration remain open; older binaries do not use this lock. `CROSS_PLATFORM_REVIEW_REQUIRED` for baseline; see [history](../validation/windows-validation-history.md).

- W6 `2031088`: current isolated Full Desktop/Chromium/Native Host passed status-triggered reconnection and synthetic query after Desktop absence; temporary Chromium registration removed and existing Chrome/Edge registration and manifest hashes unchanged. Unattended recovery and actual browser registration remain open. See [history](../validation/windows-validation-history.md).

- W6 `f802a18`: rebuilt Release Desktop with the manifest-replacement guard and passed the isolated Full read-only other-package Host status GUI check. Actual registration, concurrent repairs and post-activation failures remain open. See [history](../validation/windows-validation-history.md).

- W6 `da27ee7`: Native Host repair now fails when the managed manifest cannot be replaced instead of overwriting it in place; isolated Windows transport tests `PASS 6/6` scoped. Rebuild and real browser registration remain open; later registry-write failures and concurrent repairs remain unproven. `CROSS_PLATFORM_REVIEW_REQUIRED` for the architecture baseline. See [history](../validation/windows-validation-history.md).

- W6 `af0d154`: current isolated Full fixture passed status-triggered Chromium/Native Host/Desktop reconnection and synthetic query after Desktop absence; temporary Chromium key was removed and existing Chrome/Edge registration/manifest hashes were unchanged. Actual Edge/Chrome installation and unattended recovery remain open. See [history](../validation/windows-validation-history.md).

- W6 `3b20f43`: fresh Release Desktop containing the registry access-denial fix built and passed read-only other-package Host status GUI `PASS` scoped; existing browser registration/manifest hashes were unchanged. Actual browser registration and later-failure rollback remain open. See [history](../validation/windows-validation-history.md).

- W6 `614841e`: a real access-denied fixture reproduced Host repair changing the managed manifest before reporting failure; writable browser keys are now acquired before manifest activation, and Windows transport module `PASS 6/6` scoped. Rebuild, actual browser registration and later write/rollback failures remain open. `CROSS_PLATFORM_REVIEW_REQUIRED` for baseline; see [history](../validation/windows-validation-history.md).

- W6 `a9f6ba8`: freshly built Desktop with the isolated-registry refactor passed the actual other-package Host status GUI check; real Chrome/Edge registry and manifest hashes stayed unchanged. Actual registration/repair and browser acceptance remain open. See [history](../validation/windows-validation-history.md).

- W6 `57d3bb2`: the Windows Host registration functions now permit isolated registry/manifest fixtures; actual registry lifecycle and transport module `PASS 6/6` scoped, including foreign-registration refusal and cleanup. Existing browser registration/manifest hashes remained unchanged. Real Edge/Chrome registration, rebuild and browser acceptance remain open. `CROSS_PLATFORM_REVIEW_REQUIRED` for baseline; see [history](../validation/windows-validation-history.md).

- W6 `b6c4630`: Windows Host status now binds the registered executable to the current package's file identity. Native module `PASS 5/5` on ReFS, targeted NTFS `PASS`, and actual GUI with an existing other-package registration `PASS` scoped; existing registry/manifest hashes were unchanged. Real registration/repair and browser acceptance remain open. `CROSS_PLATFORM_REVIEW_REQUIRED` for the architecture baseline; see [history](../validation/windows-validation-history.md).

- W7 `d109732`: extracted local Full archive completed synthetic selected-record import and driver-directed JSON/YAML export `PASS` scoped; system save-dialog, production writer and broader GUI coverage remain open. See [history](../validation/windows-validation-history.md).

- W6/W7 `eac59f1`: newly extracted local Full 7z started successfully; eight keyboard navigation entries and three escaping-record refusals with valid-preview recovery `PASS` scoped. Host registration and complete release/GUI acceptance remain open. See [history](../validation/windows-validation-history.md).

- W6 `279d0d6`: locally executed current repository-dependencies and Full workflow archive steps, extracted both real 7z files and verified Extension identity/version/bytes plus worker parity `PASS` scoped. Host registration/repair, hosted workflow and full release acceptance remain open. See [history](../validation/windows-validation-history.md).

- W7 `6b99fd2`: keyboard Tab/Enter traversed all eight navigation entries and opened the matching pages `PASS` scoped on the `5d1dfd5` Desktop; initial focus was set programmatically. Page-internal keyboard and DPI coverage remain open. See [history](../validation/windows-validation-history.md).

- W1 `3867a99` dependency source audit: both existing firehazard debug-event wait wrappers map short finite timeouts to 4,294,967,294 ms, so they cannot supply a bounded recovery wait. Debug-event coverage and process-handle lifetime are also unproven; no debugger path is adopted. See [history](../validation/windows-validation-history.md).

- W6 `3659e3f`: Extension verifier now checks planned identity, version and file count; mismatches reproduced before fix, related Windows tests `PASS 61/61` and an existing 7z extraction verified `PASS` scoped. Hosted release remains open. `CROSS_PLATFORM_REVIEW_REQUIRED`; see [history](../validation/windows-validation-history.md).

- W6 `da6428b`: Extension staging now rejects a destination whose resolved parent aliases the source; Windows junction regression failed before and packaging/security tests `PASS 61/61` after. Concurrent path replacement and hosted release remain unverified. `CROSS_PLATFORM_REVIEW_REQUIRED`. See [history](../validation/windows-validation-history.md).

- W7 `2fd29c9`: actual GUI rejected an isolated directory junction and later accepted an ordinary directory preview `PASS` scoped; initial blank-window startup and immediate recovery assertion failure remain recorded. Other reparse cases and full GUI acceptance remain open. See [history](../validation/windows-validation-history.md).

- W6/W7 `5d1dfd5`: fresh dev-channel Release Desktop built and assembled into an isolated Full fixture with reused Host/worker/downloaders; actual record-import GUI rejected three escaping paths and recovered to a valid preview `PASS` scoped. Broader lifecycle, packaging and GUI acceptance remain open. See [history](../validation/windows-validation-history.md).

- W7 `65819d3`: actual record-import GUI rejected one synthetic `../escape` final path and kept acceptance disabled `PASS` scoped; other path and GUI cases remain open. See [history](../validation/windows-validation-history.md).

- W1 `abcbcfe`: controlled concurrent keeper-start/admission-close interleaving `PASS` scoped; native containment module 8/8. The pause is inside a synthetic start callback, and complete descendant exit proof and production integration remain open. `CROSS_PLATFORM_REVIEW_REQUIRED` for the architecture baseline. See [history](../validation/windows-validation-history.md).

- W1 `03a112d` holds the writer admission mutex through Desktop keeper creation, closing the check/create race with `close_admission`; Windows containment module `PASS 7/7` scoped. A forced concurrent interleaving and complete descendant drain remain unverified; production publication stays gated. Shared architecture baseline reseal requires `CROSS_PLATFORM_REVIEW_REQUIRED`. See [history](../validation/windows-validation-history.md).

- W7 `5814475`: current Desktop record-import initial page at 720×540 and 1080×760 reported no horizontal document overflow and visible content was legible `PASS` scoped; narrow view requires vertical scrolling. Other states, interaction and DPI matrix remain open. See [history](../validation/windows-validation-history.md).

- W6 Offline Bundle at `029c710`: manifest-contract tests `PASS 3/3`, but the embedded catalog is empty and ADR-013 marks Bootstrap/release integration `PLANNED`; real six-component bundle and catalog parity remain `NOT_RUN`. `CROSS_PLATFORM_CHANGE_REQUIRED`: Cross-platform Owner completes the approved shared catalog/Bootstrap integration and provides versioned release inputs; Windows Owner then assembles and validates the exact artifact. See [history](../validation/windows-validation-history.md).

- W6 `8eb5543` local repository-dependencies and Full workflow archive steps created/extracted real 7z with scoped component parity `PASS`; extracted Host manifests still need registration/repair. Hosted release and licence acceptance remain open. See [history](../validation/windows-validation-history.md).

- W6 `0f65c44`: actual Extension 7z create/extract and clean/modified/excluded verification `PASS` scoped using official standalone 7zr; hosted workflow remains open. See [history](../validation/windows-validation-history.md).

- W6 `117487f` adds source-byte comparison to extracted Extension verification and Windows workflow; targeted tests 53/53 and actual CLI clean/tampered checks `PASS` scoped. `CROSS_PLATFORM_REVIEW_REQUIRED`; hosted release remains open. See [history](../validation/windows-validation-history.md).

- W6 `4187208` fixes nested Extension development/secret directory exclusion; targeted tests 52/52 and actual Full fixture inventory verification `PASS` scoped. `CROSS_PLATFORM_REVIEW_REQUIRED`; hosted release remains open. See [history](../validation/windows-validation-history.md).

- W6 `2955227` fixes Extension artifact verification to reject excluded entries instead of silently filtering them; targeted tests 48/48 and real CLI clean/reject checks `PASS` scoped. `CROSS_PLATFORM_REVIEW_REQUIRED`; hosted release remains open. See [history](../validation/windows-validation-history.md).

- W6 `8b7b6ae` applies validated Extension staging to both Windows release archives; 47 targeted tests and two local 13-file staging checks `PASS`. `CROSS_PLATFORM_REVIEW_REQUIRED`; hosted workflow and final release remain open. See [history](../validation/windows-validation-history.md).

- W6 `d20eb33` fixes Full packaging to use the validated standalone Extension inventory, excluding tests/package metadata; targeted tests 33/33 and isolated Chromium recovery/query `PASS` scoped. `CROSS_PLATFORM_REVIEW_REQUIRED`; hosted release and full acceptance remain open. See [history](../validation/windows-validation-history.md).

- W6 `6e5d58a` current Core/Full component boundary and byte parity `PASS` scoped; Core actual startup `PASS 4 / 1 skipped`. Offline Bundle and hosted release remain open. See [history](../validation/windows-validation-history.md).

- W2 `51aeb24` scoped diagnostic: 931 locally mapped BMP alphabetic code units resolved equivalently on each tested NTFS/ReFS volume; not a complete filesystem identity proof. Unicode collision and 8.3 race remain open. See [history](../validation/windows-validation-history.md).

- W7 `75dbf1f` current Desktop/worker fixture: actual IPC rejected a stale record preview after NTFS root replacement and allowed re-preview `PASS` scoped. See [history](../validation/windows-validation-history.md).

- W2 `010ed4e`: new absent Unicode case-alias contention regression `PASS` on NTFS/ReFS. A skip-expanding-uppercase shortcut would split 27 observed equivalent pairs; Unicode false contention and 8.3 race remain open. See [history](../validation/windows-validation-history.md).

- W2 `7c64afb` adds an ignored regression for a new **FAIL** on NTFS/ReFS: distinct `straße` and `STRASSE` destinations contend because full Unicode uppercase expands the former. The existing future-8.3 race also remains; preserve the publication gate. See [history](../validation/windows-validation-history.md).

- W7 `6608e1f` current Desktop/worker Full fixture: malformed record input clears preview and recovers to valid preview `PASS` scoped; prior intermittent timeout remains unexplained. See [history](../validation/windows-validation-history.md).

- W3 `bb44b79` current Desktop and worker: actual IPC cancellation, timeout and injected lock I/O failure `PASS 3/3` with a synthetic workspace holder; contained-writer cancellation remains open. See [history](../validation/windows-validation-history.md).

- W6 `7b7bd7e` built a current-source worker; standalone and isolated Full packaged help/synthetic v2 download `PASS`, with 15 worker files matching. Real downloads, full licence review and hosted release remain open. See [history](../validation/windows-validation-history.md).

- W7 current Desktop at `009ee05` passed actual record selection/import and JSON/YAML export to a driver-directed isolated directory; save-dialog and full GUI acceptance remain open. See [history](../validation/windows-validation-history.md).

- W7 current-source Desktop at `6078860` passed native WebView2 dashboard and synthetic record preview/accept/YAML round trip `5/5` scoped; writer and full GUI acceptance remain open. See [history](../validation/windows-validation-history.md).

- At `67d1a3f` current-source optimized Desktop and Host were built, then packaged with a reused worker/downloaders; current-extension byte checks and isolated Chromium status-triggered recovery/query `PASS` scoped. Desktop SHA-256 `8074207a04922a18445d35f77f6ede97fe3082459b3e859fea009596dc3162cf`. Remaining W1/W2 gates and W6/W7 acceptance stay open; see [history](../validation/windows-validation-history.md).

- W6/W7 `ddca98c` same isolated Full fixture: status-triggered recovery after Desktop startup and synthetic query round trip `PASS` scoped; reused binary limitations remain. See [history](../validation/windows-validation-history.md).

- W6/W7 `858b484` isolated Full fixture packages all 14 current runtime extension files and passes the Desktop-not-ready UI path in Chromium; Desktop, Host and worker were reused. Fresh release and remaining GUI/integration acceptance stay open. See [history](../validation/windows-validation-history.md).

- W6 upstream Windows build workflow and release timing at `951c91f` make the gallery dependency-version drift plausible: the workflow uses floating installs and a non-ref-pinned source clone. Exact job inputs remain unproven; logs returned 403. `CROSS_PLATFORM_REVIEW_REQUIRED`; see [history](../validation/windows-validation-history.md).

- W6/W7 isolated Chromium showed the Native Host unavailable message for a synthetic unregistered host name `PASS` scoped at `5b8bafd`; standard-name missing-registration acceptance remains open. See [history](../validation/windows-validation-history.md).

- W7 shared error-display fix `66c4940` shows the actual Desktop-not-ready result in isolated Chromium; extension tests 55 PASS / 1 skipped. Seven extension architecture baseline deltas were selectively resealed at `f834d7f`; `CROSS_PLATFORM_REVIEW_REQUIRED` for both. Other error cases and migration remain open. See [history](../validation/windows-validation-history.md).

- W6 isolated Chromium rejected a synthetic extension origin omitted from the temporary Native Host manifest `PASS` scoped at `8b37b76`; missing-Host and broader browser security acceptance remain open. See [history](../validation/windows-validation-history.md).

- W6 process inspection at `58e2811` confirmed the temporary Chromium-registration setup launched the intended fixture Host; without that key Chromium used the existing Chrome-registered Host instead. Missing-Host acceptance remains `NOT_RUN`. See [history](../validation/windows-validation-history.md).

- At `75843da` plus the skipped regression committed as `58e2811`, the legacy migration invariant fails; extension suite 54 PASS / 1 skipped. A restricted-sandbox browser launch failed (`0xc0000022`); the later elevated provenance checks are recorded above. See [history](../validation/windows-validation-history.md).

- W6 shared legacy migration `FAIL` at `6c1b74a`: with Desktop absent, saving automatic mode removed a synthetic legacy token before successful authentication. `CROSS_PLATFORM_CHANGE_REQUIRED`: Cross-platform Owner fixes the approved shared migration lifecycle; Windows reruns failure/success and upgrade/rollback. See [history](../validation/windows-validation-history.md).

- W7 shared UI fix `c700330` removes ordinary manual port/token inputs and the unsupported fallback promise under the approved pairing plan; scoped isolated Chromium disable/save/reenable and 54/54 tests passed. `CROSS_PLATFORM_REVIEW_REQUIRED`; upgrade/rollback and broader real-browser acceptance remain open. See [history](../validation/windows-validation-history.md).

- W7 actual isolated Chromium toolbar revalidated at `7c6511b`: after 16-second Desktop absence, popup stayed disconnected until its reconnect button restored authentication. Earlier automatic result used superseded polling. See [history](../validation/windows-validation-history.md).

- W6/W7 shared fix `d2e15f2` replaces previous periodic page polling with state notifications and passive observation, preserving bounded retry; extension 54/54 and scoped headless Chromium checks passed. `CROSS_PLATFORM_REVIEW_REQUIRED`; current toolbar result is recorded above. See [history](../validation/windows-validation-history.md).

- W7 actual Chromium toolbar popup showed disconnect and recovered after Desktop restart while the popup/settings pages polled at `9126ec3`; the same session reproduced stale editable port versus live status. The ordinary fields were subsequently removed at `c700330`; Cross-platform Owner must review shared extension changes and migration behavior. Unattended restart remains open. See [history](../validation/windows-validation-history.md).

- W7 actual isolated Chromium toolbar popup displayed authenticated Desktop and remained connected after reconnect at `0726e67`; real X page, product registration and full GUI acceptance remain open. See [history](../validation/windows-validation-history.md).

- W7 extension settings page showed stale disconnected state after background recovery; shared fix `8daf887` updates status without overwriting synthetic unsaved edits, scoped Chromium `PASS`. `CROSS_PLATFORM_REVIEW_REQUIRED`; real-browser acceptance remains open. See [history](../validation/windows-validation-history.md).

- W7 extension popup showed stale disconnected state after background recovery; shared fix `99d4bb9` updates the open page, with isolated Chromium regression `PASS` and extension tests 53/53. `CROSS_PLATFORM_REVIEW_REQUIRED`; broader browser acceptance remains open. See [history](../validation/windows-validation-history.md).

- W6 original extension failed to recover after Desktop remained unavailable through its retry budget; shared fix `23bb414` restores status-triggered retry, with 53/53 extension tests and isolated actual Chromium/Native Host/Desktop regression `PASS`. `CROSS_PLATFORM_REVIEW_REQUIRED`; unaided indefinite reconnect and historical real-browser report remain open. See [history](../validation/windows-validation-history.md).

- W6 extension loaded before Desktop was authenticated at its first check after a 45-second non-polling interval and passed a synthetic query at `637bb63`; real browser and worker-suspension acceptance remain open. See [history](../validation/windows-validation-history.md).

- W6 isolated Chromium was authenticated at its first check 45 seconds after Desktop restart without status polling, and a synthetic query passed at `0481b40`; earlier real-browser failure and worker-suspension behavior remain open. See [history](../validation/windows-validation-history.md).

- W6 isolated Chromium reauthenticated after Desktop restart during status polling and passed a synthetic query at `ad75cba`; status reads can initiate repair, and earlier real-browser restart failure and idle acceptance remain open. See [history](../validation/windows-validation-history.md).

- W6/W7 isolated Chromium extension popup page displayed authenticated Desktop connection and service availability `PASS` scoped at `5e695c5`; toolbar popup and product registration remain open. See [history](../validation/windows-validation-history.md).

- W6 isolated Chromium actual extension → Native Host → Desktop bootstrap, WebSocket authentication and synthetic query `PASS` scoped at `0ea2444`; temporary registration was removed and Chrome/Edge registrations preserved. Product Chrome/Edge registration and real integrations remain open. See [history](../validation/windows-validation-history.md).

- W7 task removed between dashboard refresh and detail navigation reports the missing record `PASS` scoped at `0106d2f`; production concurrency remains open. See [history](../validation/windows-validation-history.md).

- Pinned gallery contains 45 Microsoft runtime DLLs with valid local signatures; source and redistribution conditions remain open. `CROSS_PLATFORM_REVIEW_REQUIRED`. See [history](../validation/windows-validation-history.md).

- Pinned gallery PyInstaller loader/hook fields match 8/8, their source matches the 6.22.3 wheel, and PE `.text` matches its bootloader; candidate licence packaging `PASS` scoped at `105531f`. Complete build provenance and terms remain open. `CROSS_PLATFORM_REVIEW_REQUIRED`. See [history](../validation/windows-validation-history.md).

- Pinned gallery notice helper centralized at `55a966c`; 40/40 tests and all 19 notices in the isolated Full package passed scoped verification. Hosted workflow and complete terms remain open. `CROSS_PLATFORM_REVIEW_REQUIRED`. See [history](../validation/windows-validation-history.md).

- Pinned gallery OpenSSL DLLs declare 3.5.7 and match the Python 3.14.7 package; licence packaging `PASS` scoped at `b0f5441`. Full provenance and terms remain open. `CROSS_PLATFORM_REVIEW_REQUIRED`. See [history](../validation/windows-validation-history.md).

- Pinned gallery Brotli native extension and selected wrapper fields match the 1.2.0 wheel; licence packaging `PASS` scoped at `cc4b4be`. Other components and full terms remain open. `CROSS_PLATFORM_REVIEW_REQUIRED`. See [history](../validation/windows-validation-history.md).

- Pinned gallery PyYAML, charset-normalizer, mutagen and PySocks selected Python fields match 73/73 modules; three PyYAML/charset native extensions match their wheels; licence packaging `PASS` scoped at `a628ebf`. Remaining components and terms need review. `CROSS_PLATFORM_REVIEW_REQUIRED`. See [history](../validation/windows-validation-history.md).

- Pinned gallery idna 3.20 and truststore 0.10.4 selected source fields match 6/6 modules each; licence packaging `PASS` scoped at `ad59c6e`. Other dependencies and terms remain open. `CROSS_PLATFORM_REVIEW_REQUIRED`. See [history](../validation/windows-validation-history.md).

- Pinned gallery `requests` 2.34.2: selected fields match 19/19 source modules and licence packaging `PASS` scoped at `09d9c0a`; remaining dependencies, hosted workflow and terms remain open. `CROSS_PLATFORM_REVIEW_REQUIRED`. See [history](../validation/windows-validation-history.md).

- Pinned gallery `yt-dlp-ejs` 0.8.0 selected Python fields and two solver files match its wheel; project licence packaging `PASS` scoped at `3d8610e`, bundled astring/meriyah notices at `4d8d6ab`. Complete terms remain open. `CROSS_PLATFORM_REVIEW_REQUIRED`. See [history](../validation/windows-validation-history.md).

- W7 recent-task detail navigation after a synthetic insertion moved the target to page 2 `PASS` scoped at `c3a0861`; production writer and lifecycle remain open. See [history](../validation/windows-validation-history.md).

- W7 dashboard-to-task detail navigation and synthetic persisted metrics `PASS` scoped at `ce2fcb5`; real transfers and active lifecycle remain open. See [history](../validation/windows-validation-history.md).

- W7 synthetic cancelled/failed task labels at requested 720×540 `PASS` scoped at `ba7c0af`; off-screen content and DPI matrix remain open. See [history](../validation/windows-validation-history.md).

- W7 populated completed-task first viewport at requested 720×540 `PASS` scoped at `0901e4b`; off-screen content and DPI matrix remain open. See [history](../validation/windows-validation-history.md).

- W7 synthetic completed, failed and cancelled task-state display `PASS` scoped at `043b04e`; actual lifecycle, active tasks and visual/DPI acceptance remain open. See [history](../validation/windows-validation-history.md).

- W7 populated completed-task history and pagination `PASS` scoped at `51bd696` in a fresh isolated root; active/failed tasks and visual/DPI acceptance remain open. See [history](../validation/windows-validation-history.md).

- Pinned gallery and official Python 3.14.7 share 26 named native files: 25 byte-match; both SQLite DLLs declare 3.50.4 and the same source ID and have valid signatures, but code bytes differ beyond signature metadata, and neither byte-matches the downloaded SQLite DLL. Provenance remains open. `CROSS_PLATFORM_REVIEW_REQUIRED`. See [history](../validation/windows-validation-history.md).

- Pinned gallery Python 3.14.7 DLL matches the official package; licence packaging `PASS` scoped at `125e065`. Other dependencies and hosted workflow remain open; `CROSS_PLATFORM_REVIEW_REQUIRED`. See [history](../validation/windows-validation-history.md).

- W7 Tab/Enter navigation from first main navigation button to logs `PASS` scoped at `4c58c73`; broader keyboard and DPI checks remain open. See [history](../validation/windows-validation-history.md).

- W7 log filtering and level-to-search keyboard suite `PASS` 2/2 scoped at `2c12fd4`; full keyboard and DPI coverage remain open. See [history](../validation/windows-validation-history.md).

- Pinned gallery project source comparison with Python 3.14.7: selected fields match in 344/345 modules; only version differs. CROSS_PLATFORM_REVIEW_REQUIRED; see [history](../validation/windows-validation-history.md).

- Pinned gallery Cryptodome main licence packaging `PASS` scoped at `f45eba3`; separate legal materials, remaining dependencies, redistribution and hosted workflows remain open. `CROSS_PLATFORM_REVIEW_REQUIRED`. See [history](../validation/windows-validation-history.md).

- Pinned gallery urllib3 notice packaging `PASS` scoped at `6e57da2`; remaining dependencies, full redistribution obligations and hosted workflows remain open. `CROSS_PLATFORM_REVIEW_REQUIRED`. See [history](../validation/windows-validation-history.md).

- Pinned gallery certifi notice packaging `PASS` scoped at `54a6dae`; other dependencies, complete redistribution obligations and hosted workflows remain open. `CROSS_PLATFORM_REVIEW_REQUIRED`. See [history](../validation/windows-validation-history.md).

- Full synthetic log search and Info/Error filter `PASS` scoped; an earlier WebDriver startup-discovery timeout remains unresolved. See [history](../validation/windows-validation-history.md).

- Full W7 viewport geometry and scoped screenshot reviews cover the default pages at 720×540 and 1080×760, with settled empty task history checked at 720×540; visual/DPI, populated data and interactions remain open. See [history](../validation/windows-validation-history.md).

- Worker OpenSSL 3 notice packaging `PASS` scoped at `8f39b6c`; remaining binary provenance, other notices and hosted Actions remain open. `CROSS_PLATFORM_REVIEW_REQUIRED`. See [history](../validation/windows-validation-history.md).

- Current Full missing-root GUI recovery `PASS` scoped at `097adf4`. See [history](../validation/windows-validation-history.md).

- Current Full record-import Tab/Enter preview `PASS` scoped at `5350b6f`; broader keyboard, native-dialog and DPI coverage remain open. See [history](../validation/windows-validation-history.md).

- Current Full package F3 invalid-input recovery `PASS` scoped at `9e53fe6`; the earlier intermittent timeout and broader GUI matrix remain open. See [history](../validation/windows-validation-history.md).

- Worker Python runtime notice inclusion and portable preflight `PASS` scoped at `c203bbe`; hosted Actions and the complete worker dependency/terms inventory remain open. `CROSS_PLATFORM_REVIEW_REQUIRED` for workflow and shared portable changes. See [history](../validation/windows-validation-history.md).

- Pinned gallery-dl websockets 17.1 source/wheel has scoped static correspondence (selected fields of 52 Python modules and wheel extension/metadata); packaging fix `8e9b2cd` includes its verified licence. The source requirements still specify 16.0 and the reason, other dependencies and complete release obligations remain open; `CROSS_PLATFORM_REVIEW_REQUIRED`. See [history](../validation/windows-validation-history.md).

- Gallery packaging fix `3930860` includes the release-pinned project licence and requires a portable input licence; local tests, workflow fragment and LF checkout passed. Static binary metadata declares websockets 17.1 while the referenced source requirements say 16.0; provenance and bundled dependency terms remain open, `CROSS_PLATFORM_REVIEW_REQUIRED`. See [history](../validation/windows-validation-history.md).

- Windows release fix `56cddcf` and portable fix `92b5611` include/require the seven aria2 archive companion files when aria2 is bundled; local workflow-fragment and portable assembly checks passed. Hosted workflow, earlier artifacts and complete release/licence review remain open; `CROSS_PLATFORM_REVIEW_REQUIRED`. See [history](../validation/windows-validation-history.md).

- Upstream gallery-dl and aria2 source snapshots and matching licence texts were retrieved; Codeberg archive timeout remains recorded, with the exact gallery commit fetched from its GitHub mirror. Complete source/dependency and release terms remain open. W1 module comment corrected at `a5b124b`; no gate was relaxed. See [history](../validation/windows-validation-history.md).

- Upstream metadata now identifies source release references and licence text for the pinned gallery-dl and aria2 assets; complete corresponding source, dependencies and distribution obligations remain open. `CROSS_PLATFORM_REVIEW_REQUIRED`; see [history](../validation/windows-validation-history.md).

- Refreshed Full Desktop `7944710` passed actual IPC cancellation and admission reopening with a synthetic workspace holder at `da39d32`; production-writer cancellation still depends on W1. See [history](../validation/windows-validation-history.md).

- Refreshed Full Desktop at `7944710` passed actual IPC refusal after F3 archive-root replacement on ReFS at test HEAD `371ba43`; see [history](../validation/windows-validation-history.md).

- Guarded existing file/directory destinations preserved contents and reported `DestinationExists` on NTFS and ReFS at `3e9155a`; future alias creation remains open. See [history](../validation/windows-validation-history.md).

- At `7944710`, Release Desktop rebuilt (SHA-256 `0e4e071d662d611613ed268b7f1d2c7685babc92cdd275e166c1d1292c49400d`); controlled-worker Full assembly, synthetic Native Host pairing and scoped F3 GUI/export passed. Real browser/Telegram and broader validation remain open. Reservation with no-replace mover passed on NTFS and ReFS. See [history](../validation/windows-validation-history.md).

- W2 fix `2bd6168` keeps destination ancestor/leaf pins for the guard lifetime; native NTFS module and ReFS targeted tests passed. Future 8.3 alias creation remains `FAIL` and publication remains refused. `CROSS_PLATFORM_REVIEW_REQUIRED` for the architecture baseline reseal; the new Desktop is rebuilt; gated lifecycle acceptance remains open. See [history](../validation/windows-validation-history.md).

- Installer install/upgrade/uninstall is `NOT_APPLICABLE` to the tested portable Full fixture; any future installer needs its own acceptance. See [history](../validation/windows-validation-history.md).

- F3 invalid-input GUI recovery retry passed scoped at `a25db27` after waiting for the preview button; the overall sequence is intermittent because the initial timeout remains unexplained. See [history](../validation/windows-validation-history.md).

- Default system Downloads JSON/YAML record exports passed scoped at `0b01eab` with real WebView2 buttons and no download-path override; save-dialog interaction was not exercised. See [history](../validation/windows-validation-history.md).

- Controlled-worker Full at source `6af046f` passed a scoped first-run portable-directory and Tab/Enter task-page check; the broader keyboard, window-size and DPI matrix remains open. See [history](../validation/windows-validation-history.md).

- Windows worker failure gate `b93a101` now stops on pip or PyInstaller failure; isolated actual-step build failure injection, six installation-failure cases and release checks 5/5 passed. Hosted workflow remains unverified; `CROSS_PLATFORM_REVIEW_REQUIRED` for shared release-test integration. See [history](../validation/windows-validation-history.md).
- Windows release workflow fixes `a0212d4` / `0711a74` pin PyInstaller and restrict inherited worker build PATH. Local exact-source workflow checks 4/4 and controlled worker build/synthetic probe passed; GitHub Actions and other-machine portability remain unverified. `CROSS_PLATFORM_REVIEW_REQUIRED` for shared test/release integration. See [history](../validation/windows-validation-history.md).
- One controlled Windows worker inventory identified Python, OpenSSL/libcrypto and VCRUNTIME binaries; the tested Full fixture lacks component-specific entries in its third-party notice. `CROSS_PLATFORM_REVIEW_REQUIRED` for source/terms and notice review; this is not a legal conclusion. See [history](../validation/windows-validation-history.md).
- Worker provenance: the prior `d1854c1` build collected 43 runtime DLLs from another tool directory; a controlled-PATH build from `a8629a5` omitted those files and passed scoped synthetic worker and Full package checks. `CROSS_PLATFORM_REVIEW_REQUIRED` for build environment and licence inventory; other Windows environments and release obligations remain open. See [history](../validation/windows-validation-history.md).
- `CROSS_PLATFORM_REVIEW_REQUIRED`: corrected stale unpinned-asset statements in the shared third-party notice and external sources register. Matching source, licence and redistribution review remain open; reassemble packages to carry the updated notice.
- At `e008d7c`, a new Full fixture matched repository gallery-dl and aria2 release pins and passed scoped packaged Native Host pairing. Redistribution completeness, browser registration and real downloader acceptance remain open. See [history](../validation/windows-validation-history.md).
- At `ec5f9f8`, native Windows Credential Manager synthetic create/read/replace/delete passed; GUI/restart secrecy and real Telegram acceptance remain open. A temporary-drive canonical-path probe passed scoped. See [history](../validation/windows-validation-history.md).
- W1 identity fix `6630312` canonicalizes a pinned existing workspace before deriving the Windows Job Object name; NTFS module 7/7 and ReFS identity/recovery 1/1 passed. Writer descendant exit proof and factory integration remain open. Release Desktop rebuilt at `a79566b` (SHA-256 `cab55a9241178f33fa2fce3c6e5ef4c9b13e8dbcefdb28300fc556cd75f993da`); scoped Full assembly, local Native Host pairing and F3 GUI import/export passed. Earlier `2bcd12c` binaries retain their recorded scope. See [history](../validation/windows-validation-history.md).
- Previous Release Desktop built at `2bcd12c` (SHA-256 `aa6d2cb2685bf88babaa17c0b43d850f60e55e2ffd31c07f7e50faa70071af11`); Native Host build, scoped Core assembly and first-run portable-directory GUI, restart persistence and native picker selection and cancellation passed; scoped Full assembly with reused external downloaders and packaged Desktop/Native Host pairing passed at `09ca336`; that Full F3 GUI import and isolated JSON/YAML export passed at `965c43e`; browser integration and external provenance remain next. See [history](../validation/windows-validation-history.md).
- Latest F3 revision `98d7ff7` binds the Windows import preview to full handle identity; native NTFS/ReFS tests and scoped NTFS IPC plus ReFS GUI replacement/acceptance passed. Test revisions `0c77dd1` and `775e9e6`; details, executable SHA-256 and tooling failures are in [Windows validation history](../validation/windows-validation-history.md). Old previews need a new preview. Current-code Full packaging and broader GUI coverage remain open. `CROSS_PLATFORM_REVIEW_REQUIRED` for the Windows adapter and dependency/notices.
- Controlled-worker Full on ReFS passed actual IPC cancellation, timeout and injected lock-I/O classification at `0765a23` against synthetic maintenance holders; actual production-writer cancellation remains dependent on W1. The fixture-marker retry is recorded in [history](../validation/windows-validation-history.md).
- Controlled-worker Release Full on ReFS passed the actual IPC root-replacement refusal test at `31ca098`; earlier debug WebDriver startup failures remain separately recorded. See [history](../validation/windows-validation-history.md).
- F3 GUI/IPC cancellation against a synthetic active workspace holder passed at `fa4269e` using the controlled-worker Full fixture; W3 cancellation against an actual contained writer remains open. See [history](../validation/windows-validation-history.md).
- W1 candidate `win32job` 2.1.0 was source-inspected: its safe API creates anonymous jobs and cannot directly reopen the named keeper-backed job; a snapshot alone can miss descendants. No production dependency adopted. Continue a complete, loss-detecting successor proof; see [history](../validation/windows-validation-history.md).
- W1 Job end-of-time signal has scoped native parent/child, actual Desktop keeper/owner-crash experiments, a dormant-keeper trigger and a timeout control; historical descendants, a safe Rust wait bridge and actual Desktop keeper integration remain unproven. Publication remains fail-closed. See [history](../validation/windows-validation-history.md).
- Current owner: **Windows Platform Owner**. Next action: bind Windows Job Object containment and writer drain evidence to the Desktop factory and successor recovery. The native keeper-backed Job Object adapter survives owner termination in a synthetic writer test using the actual Desktop keeper and drains to zero; record-before-create and Windows writer registration now have native coverage; the contained Sidecar supervisor has a native synthetic-handshake pass. A polling census missed short-lived members in three of five experimental runs; publication remains refused until every descendant exit is proven; then wire the factory, aria2 and session-bound recovery evidence. Missing job names still refuse recovery because a failed keeper is not drain proof. The two-process no-replace adapter race passes, while Desktop publication remains pending. The Windows scheduler now holds workspace admission and the NTFS Job/destination scopes through its session. Until containment is available, the production factory refuses before starting the Sidecar. Cross-platform Owner reviews shared call sites.
- The Windows factory now refuses both registered and direct attempt entry points before database access or an uncontained writer spawn; the native targeted regression passes. This is a fail-closed hardening, not writer-drain completion.
- W3 real IPC cancellation against a synthetic active workspace holder passed on NTFS and ReFS, including unchanged runtime/disk state and renewed admission. Repeat against a contained production writer after W1; see [Windows validation history](../validation/windows-validation-history.md).
- Incoming branch: `origin/dev`. Incoming source and Linux handoff commit: `4ae46ed3a2a26cd243b9b4366330966aec4d0fc0`. The isolated Windows checkout started clean at that revision.
- Windows writeback branch: `codex/windows-validation-4ae46ed3`. Resume from the local documentation commit carrying this cursor. The validation source remains the incoming revision above.
- W7 Windows F3 record import is integrated: native IPC archive round trip, GUI cancellation, selection and driver-directed NTFS/ReFS JSON/YAML downloads passed, including the Full Release fixture. Restricted-environment ReFS failures remain in history; ordinary-user ReFS runs passed. Normal download location/dialog remains open. Windows cancellation, timeout and lock I/O are distinguished; the shared UI adjustment requires cross-platform review. Broader F3 failure/manual and visual/DPI coverage remain open. See [Windows validation history](../validation/windows-validation-history.md).
- W6 fresh dev-channel Release Desktop, Native Host and Python worker, isolated Full/Core assembly with project notices, and Full Native Host-to-Desktop pairing passed scoped checks. The Full fixture reuses prior external downloader binaries. Existing Chrome/Edge registrations point to another artifact and were preserved. Continue current-artifact browser integration in isolation, external license/release provenance and the remaining installer and Telegram checks; see [Windows validation history](../validation/windows-validation-history.md) for hashes and limitations.
- `CROSS_PLATFORM_REVIEW_REQUIRED`: portable packaging now validates the selected worker/Native Host overrides and includes project license notices in Full and Core. Review those shared-script adjustments and the native packaging evidence before cross-platform integration.
- `CROSS_PLATFORM_REVIEW_REQUIRED`: Windows MSVC Desktop Debug now builds with corrected platform gates and portable aria2 error ownership. Review the shared startup and claim routing as the Windows recovery adapter is added. Windows refuses startup recovery of InternalV1 jobs until native writer-drain evidence is available.
- `CROSS_PLATFORM_REVIEW_REQUIRED`: shared theme styles were corrected after native Windows checks showed white text on a near-white primary button and system-dark preference rendered a light surface. Review the shared CSS/startup fallback changes and Windows evidence in the validation history.
- `CROSS_PLATFORM_REVIEW_REQUIRED`: the prior Windows F3 record-import adapter is integrated with current shared record commands and evidence checks. Review the shared command/evidence adjustments and Linux behavior before cross-platform integration; see the Windows validation history for actual test status.
- Storage uses the Windows atomic no-replace mover for directory publication and verified file replay. W2 destination locking has a reproduced 8.3 alias-creation race: even both guards can be acquired while their names are absent, before creating the long directory makes those names aliases. A later-only short-name lookup cannot resolve that ordering. Do not enable the publication path until this is resolved without weakening the coordination contract. See [Windows queue](../validation/windows-queue.md) and [validation history](../validation/windows-validation-history.md).
- Cross-platform follow-up: review the F3 integration adapted from Windows work `775af5f` through `9acd84d`, including the shared maintenance-wait and evidence changes, before reconciling with `dev`. The earlier commits are outside the incoming ancestry. The WDIO snapshot-failure fixture already exists on this source and passed here. Keep the shared `LockError` contract and platform-level cancellation classification.
- Real aria2c/gallery-dl acceptance remains deferred. V2 enrollment remains `FAIL` / `ROOT_CAUSE_ESTABLISHED` in its separate scope.

## Historical cursor — 2026-11-14, stage 2 complete

> Retained Linux history. The active Windows cursor is above.

- Owner: Cross-platform Owner. Handoff state: `CROSS_PLATFORM_IN_PROGRESS`
  (all non-Windows work complete; ready for Windows Platform Owner).
- Branch: **`dev`**. Source commit for this batch: `298a7150`, equal to
  `origin/dev` at `0/0` by local tracking refs.
- **Current batch: "shared closeout before handoff" — COMPLETE.** All
  non-Windows dependent work is finished: D1 evidence, F2 cancellation
  arbitration, F3 re-check, pending Drop coverage, risk-based Linux validation
  (Targeted → Module → Subsystem → Full), and documentation. No new Windows
  native code was added; Windows remains `NOT_RUN` for its owned items.
- **Stage 2 batch table — authoritative:**

  | Batch | Scope | Owner | Entry condition |
  |---|---|---|---|
  | 0 | Documentation Gate | Cross-platform | none — **DONE** |
  | 1 | F2 cancellation result classification, production-flow evidence, test isolation | Cross-platform | Gate closed — **DONE** |
  | 2 | D1 / F3 bounded evidence re-check | Cross-platform | Batch 1 — **DONE** |
  | 3 | Risk-based Linux validation (Targeted -> Module -> Subsystem -> Full) | Cross-platform | Batches 1–2 — **DONE** |
  | 4 | Consolidated Windows handoff preparation | cross-platform preparation, Windows execution | Batch 3 — **READY FOR WINDOWS** |
  | 5 | Formal Git handoff (commit + push) | Cross-platform | Batch 4 **and separate Git authorization** |

- **Stage 2 results (this batch, executed):**

  | Check | Result |
  |---|---|
  | `apply_flow_cancelled_after_the_wait_writes_nothing_and_still_applies_later` (new) | **PASS** |
  | `cancel_command_reaches_a_blocked_maintenance_drain` (extended: cancel must not read as a lock failure; admission reopens) | **PASS** |
  | `cancelled_apply_writes_nothing_and_a_later_apply_still_succeeds` | **PASS** 1/1, run explicitly rather than by the old filter |
  | F2 suite, explicit two-name selector | **6/6 PASS** |
  | Node `record-import.test.mjs` | **7/7 PASS** (2 new behaviour tests, 1 new wiring guard) |
  | D1 exports-off crash/replay | **PASS** 1/1 |
  | D1 frozen selection (delegated) | **PASS** 1/1, `0 ignored` |
  | D1 injected serializer failure (delegated) | **PASS** 1/1, `0 ignored`, 0 residual `tw2tg-att-*` |
  | F3 Storage `record_import` / Core `record_exchange` | **9/9** / **5/5 PASS** |
  | Desktop lib | **371 / 0 / 15** |
  | Storage lib | **181 / 0 / 0** |
  | Node Desktop `npm test` | **236 / 234 pass / 2 Windows-only skip / 0 fail** |
  | workspace lib / tests | **815/0/15** / **854/0/26** |
  | frontend `npm run check` | exit 0 |
  | fmt / architecture / docs / diff | exit 0 / **0 findings** (3 resealed, 0 added/removed) / PASS / exit 0 |

  Logs: `.tw2tg-tmp/agent-scratch/build-logs/goal-20261114/b1b/`.

- **Stage 3 results (this batch, executed — non-Windows closeout):**

  | Check | Result |
  |---|---|
  | `pending_publication_dropped_without_finalize_is_inert_and_releases_admission` (new) | **PASS** 1/1 |
  | Extension Node `npm test` | **52 / 52 pass** |
  | Sidecar pytest `sidecar/tests -q` | **101 passed** |
  | Architecture self-test `npm run arch:test` | **12 / 12 pass** |
  | Desktop lib `cargo test -p xarchive-desktop --lib` | **372 / 0 / 15** |
  | Storage lib `cargo test -p xarchive-storage --lib` | **181 / 0 / 0** |
  | Node Desktop `npm test` | **236 / 234 pass / 2 Windows-only skip / 0 fail** |
  | workspace lib / tests | **816/0/15** / **855/0/26** |
  | fmt / architecture / docs / diff | exit 0 / **0 findings** (1 resealed, 0 added/removed) / PASS / exit 0 |

  Logs: same directory as above; architecture baseline resealed exactly the one
  source file changed (`writer_drain.rs`), 278 entries total, 0 added/removed.

- **Working-tree state — three distinct facts, do not conflate them:**
  1. the module suites quoted further below **started from a clean tree**
     (`git status --porcelain` returned nothing at that moment);
  2. the tree is **not clean now** (uncommitted Stage 3 closeout):
     **4 tracked modified files**, nothing staged, `git diff --stat` shows the
     test, two documentation pages and one baseline entry:

     | Kind | Count | Paths |
     |---|---:|---|
     | Rust source | 1 | `desktop/src-tauri/src/archive/completion_tests/writer_drain.rs` |
     | Documentation | 3 | `M docs/development/status.md`, `M docs/validation/linux-production-gate-20261114.md` |
     | Reviewed baseline | 1 | `M scripts/architecture-baseline.json` (writer_drain.rs resealed) |

     `git diff --check` exits 0 (verified by subprocess return code, not by an
     empty terminal).
  3. No manifest, lockfile or migration is modified.
- Active Plans:
  [`shared-state-reconciliation-plan.md`](../development/shared-state-reconciliation-plan.md)
  — R0–R7 complete — and
  [`desktop-download-output-plan.md`](../development/desktop-download-output-plan.md)
  — `IN_PROGRESS`; the live shared scope is that Plan's "Stage 2 batches" table,
  mirrored above.
- Evidence for this batch:
  [`linux-production-gate-20261114.md`](../validation/linux-production-gate-20261114.md).
- **Stage 1 results (2026-11-14, first Act batch) — retained as history, not
  current acceptance:**
  - Module baseline re-measured on `57a8a92c`: Desktop **365/0/13**, Storage
    **178/0/0**, Workflow 49/0/0 (+49/11/5/3/7/2 integration), Core 49/0/0,
    Protocol 31/0/0, Download 53/0/0, Sidecar supervisor 17/0/0, Node Desktop
    **233 (231 pass + 2 Windows-only skips)** / Extension **52/52**, Sidecar
    pytest **101/101**, architecture **0 findings**, docs audit PASS,
    `git diff --check` clean.
  - **Four production gates revalidated on this revision** — each `--exact
    --ignored` in a transient `systemd-run --user --scope
    --property=Delegate=yes` scope, `running 1 test` / `0 ignored` confirming the
    previously-skipped case really ran, all **PASS**:
    `executor_shutdown_joins_active_writer_before_successor_runs`,
    `runtime_replacement_joins_active_writer_then_runs_successor`,
    `production_runner_finalizes_internal_v1_archive_after_registered_writer_drain`,
    `production_runner_post_commit_database_failure_recovers_without_false_success`.
    These four already had PASS records bound to earlier sources in
    `linux-crash-replay-20261016.md`; because `dev` advanced ~60 commits since
    (P0–P13 module moves, `fcf7c0ef` visibility narrowing) those results were
    `REVALIDATION_REQUIRED`, and this batch re-binds them to `57a8a92c` with logs
    kept under `build-logs/` instead of the now-absent `/tmp` paths. Zero residual
    `tw2tg-att-*` cgroups and zero residual `cgroup_launcher` processes afterwards.
  - **11 delegated container tests revalidated** the same way, all PASS:
    `xarchive-workflow` `linux_containment` **2/2** (owner launch/drain, successor
    recovers crashed owner domain), `xarchive-download` `linux_contained` **3/3**,
    `xarchive-sidecar-supervisor` `linux_contained` **6/6**. Also
    `REVALIDATION_REQUIRED` before this batch for the same reason.
  - Correction recorded in `docs/development/status.md`: the earlier claim that the
    Storage suite was blocked by a V2 fixture compile error is no longer true.
- **One FAIL in the suite set — direct cause ESTABLISHED; V2 acceptance still
  open.** `test_only_v2_scheduler_fixture_publishes_and_recovers_protocol_bytes`
  expects `StartupRecoveryStatus::Recovered` and gets `Refused`. Read the boundary
  of that conclusion carefully; it is narrower than "V2 is fine":
  - Its `#[ignore]` reason is `test-only v2 acceptance is deferred; production v2
    stays fail-closed until C1`, and `linux-crash-replay-20261016.md` classifies it
    as the separately deferred V2 gate. **Historical deferral is an acceptance
    scheduling fact, not proof that the failure is harmless.**
  - Production `ExecutorRuntime::recover_startup()` is hardcoded to
    `recover_startup_with_v2(false)`, so production V2 stays fail-closed per
    ADR-015 clause 8. That bounds the blast radius of the *gate*.
  - **Direct cause (established this batch, not previously known):** the reason
    used to be discarded by `Err(_)`. It is now retained on the internal
    `StartupRecoveryReport::refusals`, and the exact fixture reports
    `job state = Failed`,
    `last_error_code = EXECUTOR_WORKER_FAILED`,
    `last_error_message = invalid persisted job state: attempt-scoped Sidecar
    publication requires InternalV1`. The chain is: fixture enrolls the V2
    contract → the **pre-PREPARED V2 branch** re-executes through the ordinary
    execution factory → that factory's finalizer
    (`PendingArchivePublication::finalize`, `archive.rs:297-298`) only calls the
    InternalV1 publish facade → Storage rejects a V2 contract
    (`internal_v1_publication.rs`, one of the three hypotheses recorded before the
    fix, now confirmed).
  - **What that does and does not mean.** `Refused` is the correct fail-closed
    outcome, and the run never reaches journal/rename replay, so this is
    **not** evidence that the V2 replay algorithm is broken. It is equally
    **not** a clean bill of health: the pre-PREPARED V2 branch does execute, so
    "V2 never ran" would be wrong, and no V2 production claim is made. Whether the
    fixture's intended contract is "V2 enrollment must reach a V2 finalize" or
    "V2 enrollment intentionally reuses the InternalV1 finalizer" is **not
    settled** and is not settled by this batch.
  - `defer_reason` = `ROOT_CAUSE_ESTABLISHED`; `status` stays **FAIL**. Do not
    delete the case, do not mark it PASS, and do not relax the assertion.
- **Superseded ordering note (retained as history).** The `D0 -> C1 -> D1 ->
  F2/F3` ordering and ADR-015 clause 8 forbade activating D1 before C1; C1 has
  since passed for its scope and the InternalV1 D1 scope was approved, so this
  ordering is satisfied, not pending. The authoritative next-action list is the
  batch table further below in this section. The two entries that follow record
  the P1-A/P1-B work that produced that decision.

  1. **P1-A — C1 acceptance matrix.** Map each behaviour
     (admission -> reservation -> claim, attempt-isolated staging, writer
     register/drain, PREPARED/cancel, publish, DB failure, terminal event, crash
     replay, COMMITTED read-only verify, ordinary/batch/retry/replacement/
     startup entry, maintenance barrier) to one of: `evidence reusable`,
     `needs current-source revalidation`, `assertion genuinely missing`,
     `implementation genuinely missing`, `not reachable`,
     `user-deferred`, `Windows-owned`. Do not infer a gap from a missing test
     *name*; the V1 side already has four real subprocess crash windows
     (PREPARED / rename / directory / COMMITTED) plus permit-bearing replay and
     idempotent terminal convergence in
     `crates/xarchive-storage/src/tests/archive_recovery/`.
  2. **P1-B — diagnose the V2 `Refused`: DONE, direct cause established.** The
     reason was previously discarded by `Err(_)`; it is now recorded on the
     internal `StartupRecoveryReport::refusals` (not on
     `StartupRecoveryOutcome`, so no IPC contract changed; verified not to reach
     the user log by
     `refused_startup_recovery_reason_stays_internal_and_out_of_the_log`).
     Re-running the exact fixture in a disposable delegated scope produced
     `job state = Failed` with `last_error_message = invalid persisted job state:
     attempt-scoped Sidecar publication requires InternalV1`.
     **Diagnosis:** the fixture enrolls the V2 contract; the **pre-PREPARED V2
     branch executes** and re-enters the ordinary execution factory; that
     factory's finalizer (`PendingArchivePublication::finalize`,
     `archive.rs:297-298`) only calls the InternalV1 publish facade, which rejects
     a V2 contract. So `Refused` is correct fail-closed behaviour and
     journal/rename replay is never reached. **This proves the failure point; it
     does not prove V2 is correct**, because the branch that would exercise V2
     publication was rejected by contract before it could run. The fixture's
     intended contract is still an open question, not a settled "fixture bug".
     Making it pass requires either a deliberate V2 publish finalize (post-C1, new
     approval) or an explicit decision that V2 enrollment must reuse the
     InternalV1 finalizer — never a relaxed assertion. Full analysis:
     `linux-production-gate-20261114.md` §3.
- **C1 Linux/shared gate — PASSED for the Sidecar/InternalV1 scope
  (2026-11-14).** Decision basis, in this order:
  1. the 32-item C1 acceptance matrix (`linux-production-gate-20261114.md` §3a)
     maps every lifecycle behaviour to concrete implementation and evidence, and
     **no item falls in `IMPLEMENTATION_MISSING` or `ASSERTION_MISSING`**;
  2. V1-02b moved from "not proven" to **measured PASS** this batch, closing the
     last sub-target the Plan recorded as open;
  3. the delegated production and container suites were re-executed on
     `57a8a92c` (§2, §3b) instead of reusing older-source PASS records.

  **Scope of this PASS — do not overstate it.** It covers the Linux/shared
  Sidecar/InternalV1 lifecycle: admission, claim, attempt isolation, writer
  registration and drain, PREPARED/cancel arbitration, permit-bearing
  publication, DB failure after directory commit, terminal events, the four real
  crash windows, COMMITTED read-only verification, the production entries
  (ordinary/batch/retry/replacement/startup) and the maintenance barrier.
  It does **not** cover: real `aria2c`/`gallery-dl` binaries (`DEFERRED`,
  `NOT_RUN`, user-deferred), V2 production publication (`FAIL`, §3), or any
  Windows-native behaviour (`WINDOWS_OWNED`, `NOT_RUN`).

  Because P2's proven-gap set was empty, **no C1 production code was written in
  this stage**. The gate is a verification decision, not a code change.

- **P3 — D1 InternalV1 wiring: implemented, evidence partially overstated (corrected 2026-11-14 by the Documentation Gate).** The approved scope (current permit-bearing InternalV1 chain, V2 stays disabled) was implemented and is in the dirty tree:
  `PendingArchivePublication` carries the frozen `metadata_output`;
  `execute_archive_context` no longer discards it; `finalize` serializes the
  selected formats from the same canonical DTO **before any file mutation or
  PREPARED journal**;
  `SidecarArchiveRequest` gained `metadata_exports: Option<&[(&str, Vec<u8>)]>`
  where `None` preserves the historical unconditional `tweet.json`+`tweet.txt`
  behaviour; `internal_v1_publication.rs` no longer writes those files
  unconditionally and resolves each name through `FileStore::resolve_within`.
  **`ArchiveRecoveryManifest` (V1) was not modified** — no shared schema change.
  Evidence: four combinations (including both off) asserted on **actual file
  presence** in `internal_v1_attempt_publish_writes_exactly_the_selected_metadata_exports`
  (Storage). Storage lib **180/0/0**, Desktop lib **367/0/13**, workflow 49,
  core 49, protocol 31, download 53, sidecar-supervisor 17, fmt exit 0.

  **Three claims in the earlier wording of this section were wrong and must not
  be reused:**
  1. `prepared_replay_converges_when_all_user_exports_are_disabled` **does not
     execute a PREPARED replay and does not simulate a crash.** It publishes
     normally with an empty export selection, then reads back the internal
     manifest and verifies the COMMITTED tree with all three user files absent.
     That proves *committed-tree verification does not depend on user exports*;
     it does **not** prove *crash-then-replay converges with exports off*.
  2. `production_factory_carries_the_v4_d1_export_selection_into_archive_execution`
     (Desktop) only decodes a v4 spec and serializes a JSON fixture. It does
     **not** exercise factory → runner → `PendingArchivePublication::finalize`
     → real files.
  3. Serialization-failure safety is currently **source-order reasoning only**
     (before file mutation, before PREPARED journal). There is no injected
     failure on the production finalizer path.

  So D1 is **closed for the InternalV1 production chain** after the 2026-11-14 Act
  batch, which added the three missing pieces of evidence:

  | Gap | New evidence | Result |
  |---|---|---|
  | real factory→runner→finalize→files | `production_runner_writes_exactly_the_frozen_v4_export_selection` (delegated) — all four combinations through `prepare_with_metadata_settings` → `submit_persisted` → contained factory → `PendingArchivePublication::finalize` | **PASS** |
  | exports-off crash then replay | `exports_off_publish_crash_after_prepared_replays_without_user_exports` — child `abort()` at the `prepared` and `rename` windows, replay through `replay_prepared_internal_v1` | **PASS** |
  | injected serializer failure | `serializer_failure_in_production_finalizer_publishes_nothing` (delegated) — real `finalize`, `ARCHIVE_METADATA_EXPORT_FAILED`, no journal / facts / directory / staging export | **PASS** |

  The serializer switch is `#[cfg(test)]` + thread-local and is **not in
  production builds**. Detail: `linux-production-gate-20261114.md` §4.

- **P4 — F2 / F3: F2 implemented and accepted for the Linux scope; F3 re-checked (stage 2, Batch 1–2).**
  **F2 had two layers of real defects, not just a revalidation need.** The
  approved contract says the maintenance wait is cancellable; the original code
  had only a 30-second deadline, no registered cancel command, and no GUI entry
  point. Stage 1 added a `cancel_configuration_exchange` command (a shared IPC
  addition, `CROSS_PLATFORM_CHANGE_REQUIRED`): `apply` installs a
  `CancellationToken`, the `WorkspaceGuard::drain` closure became
  `cancellation.is_cancelled() || deadline`, a `Drop` guard clears the in-flight
  slot on every exit path including a panic, and the drain wait no longer holds
  the `RuntimeState` mutex.

  **What is genuinely proven vs assumed:**
  - Proven: the cancel command flips an in-flight token; the `Drop` guard clears
    the slot; the command is registered in `lib.rs`; the GUI renders a cancel
    button while busy.
  - **Not proven:** that the cancel command actually executes while `apply` is
    blocked. `apply_configuration_exchange` is a synchronous `#[tauri::command]`
    and the local `tauri-macros 2.6.3` wrapper defaults to
    `ExecutionContext::Blocking` (`wrapper.rs:50`, `:248-253`, `body_blocking`).
    Releasing a business mutex does not by itself prove IPC concurrency.
  - **Not proven:** that a cancel arriving after the drain returns but while
    `apply` waits for the `RuntimeState` mutex actually prevents the write. The
    code checks `is_cancelled()` once, *then* acquires the lock and calls
    `persist_preview` unconditionally.
  - The Rust test `cancel_command_interrupts_an_in_flight_configuration_exchange`
    manually inserts a token and asserts it flips; it does not run an apply.
  - The Node test `configuration exchange apply wait is cancellable end to end`
    is **source matching only** — its name should not be read as end-to-end
    evidence.

  **F3** needed no new implementation (`cancel_record_import` already exists);
  its verification (Storage `record_import` 9/9, Core `record_exchange` 5/5) is
  valid for those paths but was not re-run against the F2/records.rs changes.

  **Both open questions were then fixed in the same 2026-11-14 Act batch:**
  - *Reachability* — confirmed by source: a synchronous `#[tauri::command]` runs
    inline on the IPC thread (`tauri-2.11.5` `Webview::on_message` →
    `Manager::run_invoke_handler` → `tauri-macros` `body_blocking`), so the cancel
    command could never be delivered during a blocked drain. `apply` is now
    `async` and runs the drain on `tauri::async_runtime::spawn_blocking`.
  - *Cancel-versus-write* — `persist_preview` now takes
    `cancellation: Option<&CancellationToken>` and performs a last check before
    creating the temporary file and renaming it, so a cancel before that point
    writes nothing and a cancel after it is never reported as cancelled.
  - New tests: `cancel_command_reaches_a_blocked_maintenance_drain` (blocked
    drain unblocked by the cancel command) and
    `cancelled_apply_writes_nothing_and_a_later_apply_still_succeeds` (cancel
    writes nothing; the same document still applies when not cancelled).

  **Stage 2 (2026-11-14, second batch) — the three findings were fixed; acceptance
  is now CLOSED for the Linux scope.** Fixing the two stage-1 defects was
  implementation work, not acceptance; these three closed the gap:

  1. **Result classification.** `exchange_apply_wait` maps the drain outcome where
     the token and the deadline are both visible: a cancelled wait reports
     `cancelled`, a real timeout reports `timed out waiting`, and an I/O failure
     is never reported as cancellation. `WorkspaceGuard`/`LockError` are
     deliberately unchanged — the shared layer keeps reporting `Contended`.
     The test asserts the error contains `cancelled` and does **not** contain
     `workspace maintenance unavailable`.
  2. **Production-flow evidence.** `exchange_apply_wait` + `exchange_apply_persist`
     are the functions `apply_configuration_exchange` itself calls. The new test
     drives both: uncontended wait → cancel → write refused → no durable file and
     no runtime mutation → the same document still applies with a fresh token.
     This is still *not* an IPC round trip; that limit is stated, not hidden.
  3. **Test isolation.** `EXCHANGE_SLOT_TEST_ORDER` serialises the tests that own
     the process-global slot, and `hold_slot` fails if a previous test leaked it.

  Frontend: `configurationExchangeApplyMessage` / `configurationExchangeCancelMessage`
  in `desktop/src/lib/ui-state.js` are pure and unit-tested, and `main.jsx`
  guards both callbacks with an attempt id, so a late cancel acknowledgement can
  no longer overwrite a settled result with "cancel requested".

  Contract wording is now accurate: the boundary is "commit accepted, before the
  temporary file exists", and the last token read happens *before* the
  `RuntimeState` lock is taken for persistence. It is not an atomic
  cancel-versus-rename arbitration under one lock.

  Evidence: Desktop Node **236 / 234 pass / 2 Windows-only skip / 0 fail**;
  Desktop lib **371/0/15**; Storage lib **181/0/0**; F2 suite **6/6** with an
  explicit two-name selector. Detail: `linux-production-gate-20261114.md` §5.

  **Reporting caveat that must survive:** the selector
  `cargo test -p xarchive-desktop --lib configuration_exchange` does **not** match
  `cancelled_apply_writes_nothing_and_a_later_apply_still_succeeds`. This batch
  therefore ran the F2 selection as `configuration_exchange
  configuration_exchange_cancellation_tests` and ran the cancel-versus-write case
  by name, instead of reporting a filter that never covered it.

- **Next concrete action — Stage 2 Batch 4: consolidated Windows handoff
  preparation.** Earlier text in this section ("D1 must not start before C1",
  "open decision required before P3", "F2 accepted", "Batch 1 is NEXT") is
  superseded: C1 passed for its scope, the InternalV1 D1 scope was already
  approved and must not be asked again, and F2's three findings are closed above.

  | Batch | Scope | Owner | Entry condition |
  |---|---|---|---|
  | 0 | Documentation Gate (stage 2) | Cross-platform | none — **DONE** |
  | 1 | F2 cancellation result classification, production-flow evidence, test isolation | Cross-platform | Gate closed — **DONE** |
  | 2 | D1 / F3 bounded evidence re-check | Cross-platform | Batch 1 — **DONE** |
  | 3 | Risk-based Linux validation (Targeted -> Module -> Subsystem -> Full) | Cross-platform | Batches 1–2 — **DONE** |
  | 4 | Consolidated Windows handoff preparation | cross-platform preparation, Windows execution | Batch 3 — **NEXT** |
  | 5 | Formal Git handoff (commit + push) | Cross-platform | Batch 4 **and separate Git authorization** |

  **Stage 2 batch outcomes (2026-11-14, second batch, executed):**

  | Check | Command | Result |
  |---|---|---|
  | F2 apply flow (new) | `apply_flow_cancelled_after_the_wait_writes_nothing_and_still_applies_later` | **PASS** |
  | F2 reachability (extended) | `cancel_command_reaches_a_blocked_maintenance_drain` | **PASS** — cancel is classified as cancellation, admission reopens |
  | F2 cancel-versus-write | `cargo test -p xarchive-desktop --lib cancelled_apply_writes_nothing` | **PASS** 1/1 |
  | F2 suite, explicit selector | `cargo test -p xarchive-desktop --lib -- configuration_exchange configuration_exchange_cancellation_tests` | **6/6 PASS** |
  | Node F2 behaviour + wiring | `node --test test/record-import.test.mjs` | **7/7 PASS** |
  | D1 exports-off crash/replay | `cargo test -p xarchive-storage --lib exports_off_publish_crash_after_prepared_replays_without_user_exports` | **PASS** 1/1 |
  | D1 frozen selection (delegated) | `--exact --ignored ... production_runner_writes_exactly_the_frozen_v4_export_selection` | **PASS** 1/1, `0 ignored` |
  | D1 injected serializer failure (delegated) | `--exact --ignored ... serializer_failure_in_production_finalizer_publishes_nothing` | **PASS** 1/1, `0 ignored`, 0 residual `tw2tg-att-*` |
  | F3 Storage / Core | `record_import` / `record_exchange` | **9/9** / **5/5 PASS** |
  | Storage lib | `cargo test -p xarchive-storage --lib` | **181 / 0 / 0** |
  | Desktop lib | `cargo test -p xarchive-desktop --lib -- --test-threads=1` | **371 / 0 / 15** |
  | Node Desktop | `npm test` | **236 tests / 234 pass / 2 Windows-only skip / 0 fail** |
  | workspace lib / tests | `cargo test --workspace --lib` / `--tests` | **815/0/15** / **854/0/26** |
  | frontend build | `npm run check` | exit 0 |
  | format | `cargo fmt --all -- --check` | exit 0 |
  | architecture | `node scripts/check-architecture.mjs` | **0 findings**, 278 entries, 0 added/removed, 3 resealed this batch |
  | docs audit / diff hygiene | `node scripts/docs-audit.mjs` / `git diff --check` | PASS / exit 0 |

  Logs: `.tw2tg-tmp/agent-scratch/build-logs/goal-20261114/b1b/`.

  **Stage 1 batch outcomes (2026-11-14, first batch) — superseded by the run above,
  kept because they explain the earlier counts:**

  | Check | Command | Result |
  |---|---|---|
  | D1 exports-off crash/replay | `cargo test -p xarchive-storage --lib exports_off_publish_crash_after_prepared_replays_without_user_exports` | **PASS** 1/1 |
  | D1 frozen selection, real chain | delegated `--exact --ignored ... production_runner_writes_exactly_the_frozen_v4_export_selection` | **PASS** 1/1 |
  | D1 injected serializer failure | delegated `--exact --ignored ... serializer_failure_in_production_finalizer_publishes_nothing` | **PASS** 1/1 |
  | F2 suite | `cargo test -p xarchive-desktop --lib configuration_exchange` | **5/5 PASS** — five name-filtered tests; it does **not** include `cancelled_apply_writes_nothing_and_a_later_apply_still_succeeds` |
  | Node F2 wiring | `node --test test/record-import.test.mjs` | **5/5 PASS** — source matching, not end-to-end |
  | Storage lib | `cargo test -p xarchive-storage --lib` | **181 / 0 / 0** |
  | Desktop lib | `cargo test -p xarchive-desktop --lib -- --test-threads=1` | **370 / 0 / 15** |
  | workspace lib | `cargo test --workspace --lib` | **814 passed / 0 failed / 15 ignored** |
  | workspace tests | `cargo test --workspace --tests` | **853 passed / 0 failed / 26 ignored** |
  | core / protocol / download / sidecar / workflow lib | per-package | 49 / 31 / 53 / 17 / 49, all 0 failed |
  | format | `cargo fmt --all -- --check` | exit 0 |
  | architecture | `node scripts/check-architecture.mjs` | **0 findings**, 278 entries, 0 added/removed, 19 resealed |
  | docs audit | `node scripts/docs-audit.mjs` | PASS |
  | diff hygiene | `git --no-pager diff --check` | exit 0 |

  All delegated runs used `systemd-run --user --scope -p Delegate=yes`; each
  reported `running 1 test` / `0 ignored`, and `tw2tg-att-*` residue was **0**.

  **First-attempt failures that belong in the record, not only the retry:** the
  serializer-failure case first failed with `PUBLICATION_INCOMPLETE_DRAIN`
  (writer registration was not yet real), and the four-combination case first
  failed with a `UNIQUE constraint failed: archive_job_requests.request_id`
  because `request_id` derives from the tweet id and one database was reused.
  Both were fixed by correcting the fixture, not by relaxing an assertion.

  **Still open at the end of stage 1:** F2 acceptance (reopened above); the
  deferred V2 fixture remains **FAIL** with `ROOT_CAUSE_ESTABLISHED` (out of
  scope, separate decision); real `aria2c`/`gallery-dl` remain user-deferred
  `NOT_RUN`; every Windows-native behaviour remains `NOT_RUN`; and no Git
  commit/push has been authorized.

- **V2 stays out of this batch.** `test_only_v2_scheduler_fixture_publishes_and_recovers_protocol_bytes`
  remains **FAIL** with `defer_reason = ROOT_CAUSE_ESTABLISHED`. Extending V2 is a
  separate scope decision. Do not delete the case, mark it PASS, relax the
  assertion, or make V2 enrollment "pass" by reusing the InternalV1 finalizer
  without an explicit decision.

- **Source changes in this batch (small, behaviour-preserving, gate-relevant):**
  1. `desktop/src-tauri/src/executor/recovery.rs` — added
     `StartupRecoveryReport::refusals` +
     `StartupRecoveryRefusal { job_id, reason }` and `refusals()`; the
     `Finished(state)` branch now reports the retained state instead of a
     state-free string. No authorization, fence or admission semantics changed.
  2. `desktop/src-tauri/src/executor/runtime/startup.rs` — `Err(reason)` is
     recorded into `refusals` instead of being dropped by `Err(_)`. Outcome
     mapping (`Recovered` / `DeferredByContention` / `Refused`) is unchanged.
  3. `desktop/src-tauri/src/executor.rs` — re-export `StartupRecoveryRefusal`.
  4. `desktop/src-tauri/src/runtime/tests/startup_recovery.rs` — updated the
     existing initializer and added
     `refused_startup_recovery_reason_stays_internal_and_out_of_the_log`, which
     proves the reason is retained on the report but never written to the user
     log.
  5. `desktop/src-tauri/src/executor/tests/containment_publication.rs` — the
     deferred V2 fixture now panics with its recorded refusal reasons instead of
     only the reason-free outcome. **The expectation was not relaxed**; it still
     asserts `Recovered`.
  These are diagnostics for a fail-closed decision, marked
  `CROSS_PLATFORM_REVIEW_REQUIRED` (internal report field, existing abstraction
  preserved). They grant no publication authority and prove no writer drain.

- **Validation for this batch** (`build-logs/goal-20261114/p1/`):
  Desktop lib **366 passed / 0 failed / 13 ignored** (365 + 1 new), Storage lib
  **178 / 0 / 0**, targeted `runtime::tests::startup_recovery` **3/3 PASS**,
  `cargo fmt --all -- --check` exit 0, `cargo check -p xarchive-desktop --lib
  --all-targets` exit 0, docs audit PASS, architecture 0 findings,
  `git diff --check` clean. The V2 fixture still **FAILS** by design and is
  recorded, not hidden.

- Windows work remains `WINDOWS_WORK_PENDING` / `NOT_RUN`, consolidated in
  [`windows-queue.md`](../validation/windows-queue.md) and owned by the Windows
  Platform Owner. Linux results above are not Windows evidence.
- aria2 real-binary acceptance stays user-deferred and `NOT_RUN`; `aria2c` and
  `gallery-dl` are absent from this host.
- **Delivery of this batch (2026-11-14).** Authorized by the user in-session and
  pushed as three deliberate commits on `dev`, because the change set spans more
  than one batch:
  1. `b3e813b9` — D1 v4 export selection + V2 startup-refusal diagnostics
     (13 Rust files).
  2. `31430a19` — F2 cancellable configuration apply (8 Rust/JS files).
  3. the documentation commit that carries this cursor, the evidence page and the
     reviewed baseline.

  The architecture baseline is committed with the third commit, not split across
  the first two: `scripts/check-architecture.mjs` inspects the working tree rather
  than the index, so an intermediate commit cannot satisfy it. The gate was
  therefore verified **after** all source commits, on the tree that produced the
  baseline — 278 entries, 0 added/removed/renamed, and only the files these
  batches actually changed were resealed.

- Not authorised and not performed in the code batch: staging, commit, push,
  branch create/switch, `stash`, `reset`, history rewrite, dependency
  installation, system or cgroup-delegation configuration changes, Windows
  working-tree changes. The user then authorized exactly the three commits above
  and the push, nothing wider.
  `stash`, `reset`, history rewrite, dependency installation, system or
  cgroup-delegation configuration changes, Windows working-tree changes, aria2
  scope expansion.

## Resume summary — superseded cursor (2026-11-11)

- Owner: Cross-platform Owner. Handoff state: `CROSS_PLATFORM_IN_PROGRESS`.
- Branch: **`dev`** (the development line since the 2026-11-11 integration; see
  "Branch integration into `dev`" below).
- Source commit for this batch: `fcf7c0ef` (visibility narrowing + reviewed baseline
  reseal). Follow-up documentation commits: `614e31b7` (plan, evidence, product-fact
  corrections), `48708a23` (batch close, evidence, Windows queue) and `aea19806`
  (cursor points at the delivered revision). The 2026-11-12 selection batch adds
  `2d86e88c`, `dc9e2326`, `5eef7e4f`, `4432b40d` and `c4e44cc9`; see
  "Branch disposition review and selected integration" below.
- **Handoff commit:** the documentation-only commit that introduces this cursor
  revision. Resolve it from Git history (`git log` on this file); it is a direct
  descendant of `aea19806` and changes documentation bytes only.
- Remote: `dev` was fast-forwarded to `aea19806` on 2026-11-11 as
  `918a2990..aea19806` and verified with a post-push `git ls-remote`, not with a
  local tracking ref. The cursor commit that follows is documentation-only; verify
  the live ref rather than trusting this line.
- Active Plan:
  [`shared-state-reconciliation-plan.md`](../development/shared-state-reconciliation-plan.md)
  — R0–R7 complete. The previous large-file plan (P0–P13) stays `COMPLETE`.
- Evidence:
  [`shared-state-reconciliation-evidence.md`](../validation/shared-state-reconciliation-evidence.md).
- Completed and delivered in this batch:
  - R0 Documentation Gate;
  - R1 review of all 11 pre-existing source/test changes — visibility narrowing,
    test-build surface and unused-`mut` only, no behaviour/signature/attribute/
    assertion/test-name change, nothing widened;
  - R2 reviewed baseline reseal (`fcf7c0ef`), 11 entries, no added or removed
    entries, exceptions and thresholds untouched, gate now 0 findings;
  - R3 current-vs-goal corrections in README, architecture overview, status,
    roadmap, Telegram user guide;
  - R4 session-memory rule corrections;
  - R5 Targeted/Module validation round, all recorded with real exit codes;
  - R6 Git delivery: `fcf7c0ef` (source + baseline) and `614e31b7` + `48708a23`
    (documentation), pushed as `7329dcda..48708a23` and verified against the live
    remote;
  - R7 all four delegated-cgroup acceptance tests executed and PASS in a transient
    `systemd-run --user --scope --property=Delegate=yes` scope, one exact selector
    each, zero residual cgroups and processes.
- Nothing in this batch is left uncommitted; the working tree is clean.
- Windows work remains `WINDOWS_WORK_PENDING` / `NOT_RUN` and is consolidated in
  [`windows-queue.md`](../validation/windows-queue.md), owned by the Windows
  Platform Owner. Linux results above are not Windows evidence.
- aria2 real-binary acceptance stays user-deferred and `NOT_RUN`.
- Not authorised and not performed in the batch that produced the code: system or
  cgroup-delegation configuration changes, dependency installation, real X/Telegram
  account side effects, history rewrite, `reset`, `stash`, branch switching, Windows
  working-tree changes, aria2 scope expansion. **Update 2026-11-11:** the user later
  authorised this documentation session to merge into `dev` and switch the working
  branch, and both were performed — see "Branch integration into `dev`" above. Branch
  switching is still not part of the code batch's own record.
- Open follow-ups that are **not** part of this goal: the 21 Dependabot alerts on
  the default branch (see `docs/development/security-remediation-plan.md`), and the
  documented but unimplemented migration to an aria2-only transfer backend.

## Local branch cleanup — 2026-11-12

- Authorization: the user asked to clean up the branches that the previous review had
  confirmed as disposable. Scope was **local refs only**. Nothing was deleted on the
  remote, no tag was touched, and no history was rewritten — every deleted ref pointed
  at a commit that `dev` already contains, so no object became unreachable.
- Deleted (local only, all six verified before deletion):

| Branch | Was | Why it was safe |
|---|---|---|
| `feat/extraction-aria2-pipeline` | `79232f24` | ancestor of `dev`; content already integrated |
| `feature/u7-desktop-production-integration` | `6d60429f` | ancestor of `dev`; content already integrated |
| `release/v0.2.0` | `7a3374b7` | ancestor of `dev`; release record kept by tag `v0.2.0` |
| `security/tweet-url-host-validation` | `edab0d69` | ancestor of `dev`; change landed long ago |
| `cross-platform/automatic-pairing-reconcile-20261002` | `aea19806` | ancestor of `dev` (the 2026-11-11 fast-forward source) |
| `docs/branch-integration-release-plan` | `47598a68` | patch-equivalent already in `dev` (`git cherry` reported `-`); its product document exists on `dev` |

- Recovery, should any of them be wanted again:
  `git branch <name> <sha>` with the SHA from the table above. The commits are still in
  `dev`'s history, so recovery needs no remote access.
- Deliberately **not** deleted, with the reason each still has a job:

| Branch | Reason kept |
|---|---|
| `dev` | current line |
| `main` | release target; still 344 commits behind `dev` |
| `codex/windows-f3-native-import-20261018` | carries unreleased Windows work (7 commits) that the F3 port still needs |
| `codex/windows-f3-c1-followup-20261018` | same chain; carries the driver-cleanup and C1 follow-up work |
| `codex/linux-c1-shared-prereq-20261019` | checked out in the `Tw2Tg-C1` worktree, which has uncommitted changes; also the C1 port source |
| `release/v0.1.1`, `release/v0.2.0-pre.1` | historical release branches; their `chore: prepare ... release` commits must not be replayed, and AGENTS.md says releases are not merged wholesale |
| `security/dependency-advisories-2026-09-30`, `security/dev-tweet-url-host-validation` | remote-only-surviving security branches; superseded in content but they are the remote's record of those batches and deleting them is a separate remote-side decision |

- Remote branches were not pruned. Three of the live remote branches are still open pull
  requests (#14 vite, #15 Dependabot matcher, #16 rustls); closing a branch belongs to
  PR disposition, not to a local cleanup. Note that all three of those changes are now
  already on `dev` as `2d86e88c`, `dc9e2326` and `5eef7e4f`, so those PRs can be closed
  as superseded once their diffs are confirmed — that is a separate, explicit action.
- A later pass can prune remote-tracking refs for the branches the review proved
  redundant, but that is a remote-side decision and was out of scope here.

## Branch disposition review and selected integration — 2026-11-12

- Authorization: the user asked to review every branch and recommend integration, then
  approved this act-mode follow-up. Scope was the recommended order: the small
  independent changes, the Windows driver-cleanup fix, and the missing receipts.
  Branch **deletion**, force-push, history rewrite, `main`, tags and the Windows working
  tree were authorised by nothing and were not touched.
- Inventory: 18 branches live on the remote, 14 local, 23 after de-duplication; 5 exist
  only locally. Full per-branch reasoning is in the session report, not duplicated
  here. The decisive rule was content equivalence, not unique-commit counting: a branch
  whose tip is an ancestor of `dev`, or whose change already landed through a later
  implementation, was recorded as needing no merge.
- Where the three Windows feature branches stand: `codex/windows-f3-native-import-20261018`,
  `codex/windows-f3-c1-followup-20261018` and `codex/linux-c1-shared-prereq-20261019`
  form a chain (each contains its predecessor) from merge base `9e8fc305`. `dev` is 64
  commits past that base with a large module refactor, so a whole merge would have
  produced a ~21k-line conflict surface across 90 files. They were **not** merged.
  Their Windows-owned implementation gap is real: `apply_configuration_exchange` and
  `accept_record_import` still return "not implemented on this platform" outside Linux.
  Porting that work remains outstanding and belongs to a dedicated batch.
- Integrated, one commit each so any can be reverted alone:

| Commit | Content | Validation actually executed |
|---|---|---|
| `2d86e88c` | Dependabot security groups get an explicit matcher (`cline/ke1vx4vh`, PR #15) | YAML parsed; every group verified to carry `patterns`/`update-types` |
| `dc9e2326` | rustls 0.23.45 → 0.23.46, recomputed with `cargo update --precise` | `cargo check --locked --all-targets`; workspace tests 852 passed / 0 failed / 24 ignored; `cargo fmt --check` |
| `5eef7e4f` | vite 7.3.6 → 7.3.7, lock and manifest aligned via npm | `npm run check` (includes a Vite build); desktop 230/230, extension 52/52 |
| `4432b40d` | Driver cleanup limited to verified owned process identities | Ownership logic test PASS; desktop 233 tests, 231 passed, 2 Windows-only SKIPPED; `npm run check` |
| `c4e44cc9` | Five missing Windows receipts restored verbatim | `node scripts/docs-audit.mjs` PASS |

- The dependency bumps were **recomputed on this tree**, not cherry-picked from branches
  that target `main` and sit 344 commits behind. The resulting `rustls` checksum
  `48e13bd8…` and `vite` integrity `sha512-AHEzTORM…` independently match the
  Dependabot branches, which is corroboration, not a substitute for the local runs.
- `4432b40d` is a safety fix, not Windows acceptance. Before it, the launcher added
  every owner of a tracked port to its cleanup set, so an unrelated application on
  4444/4445 could be killed. Identity checks now require a `ChildProcess` from this
  pool plus verified descendants matched on pid, creation time and executable path,
  rechecked before termination. **NOT_RUN and still Windows-owned:** the real native
  cleanup case (`WDIO_NATIVE_CLEANUP=1`) and the CIM-snapshot failure path. Those two
  tests report SKIP on Linux, never PASS. Windows must revalidate on a fresh revision;
  the old branch evidence is not inherited.
- `c4e44cc9` restores evidence only. No record was re-run or retargeted, no Windows gate
  was upgraded, and the old cursors and queues stay unrestored.
- Correction issued in the same pass: the reconciliation evidence page claimed that
  `e8cb320f..aea19806` differed only in documentation. That was wrong — the range also
  carries `fcf7c0ef` (source visibility narrowing) and the architecture-baseline reseal.
  The boundary that is genuinely documentation-only is `614e31b7..aea19806` (3 files).
- Still open from the review, deliberately not acted on: the F3/C1 Windows feature
  port; branch cleanup for the 5 local-only refs and the branches now proven
  redundant; and `main` being 344 commits behind `dev`.

## Branch integration into `dev` — 2026-11-11

- Authorization: the user asked for this integration twice in session — first "merge the
  current branch into `dev`", then "update the corresponding documentation and switch the
  working branch to `dev`". That authorization is scoped to this integration and this
  documentation update only. It does **not** carry over to any historical authorization
  listed below, and it grants nothing on `main`, on tags, or on the Windows working tree.
- Shape: **fast-forward, no merge commit, no force-push, no history rewrite.**
  `origin/dev` was `918a2990`, which was already the merge base of
  `cross-platform/automatic-pairing-reconcile-20261002`, so the branch could only
  advance `dev`; a merge commit would have had no second parent to record.
  - Local `dev` was at `6060f5a2` and is an ancestor of the branch head, so it was
    advanced rather than merged.
  - Pushed as `918a2990..aea19806`. Verified by reading the live ref:
    `git ls-remote` returned `aea19806` for both `refs/heads/dev` and
    `refs/heads/cross-platform/automatic-pairing-reconcile-20261002`, and a follow-up
    fetch of those two refs exited 0. A local tracking ref alone was not accepted as
    proof, because this host's SSH remote had been failing earlier in the session.
- Push channel: `git@github.com:...` is still refused on this host
  (`Permission denied (publickey)`; `~/.ssh` holds only `known_hosts`). The push used
  HTTPS with the existing `gh` credential through a one-shot
  `-c url.<https>.insteadOf` override; no remote URL, credential helper or config file
  was changed. This is the same channel already recorded in `99e40370`.
- Result: `dev` and `cross-platform/automatic-pairing-reconcile-20261002` are identical
  at `aea19806`. The Linux working tree was clean before and after; nothing was staged,
  stashed or reset. The branch was then switched to `dev`
  (`git switch dev`, "up to date with `origin/dev`").
- **`dev` is not `main`.** `main` stays at `bd40402d`; `dev` is now 343 commits ahead of
  `origin/main` and `origin/main` is an ancestor of `dev`. Advancing `main` is a release
  decision, is listed as an open item in
  [`windows-manual-steps.md`](../validation/windows-manual-steps.md) §4, and was **not**
  performed. The `v0.2.0` tag still points at `7910033c`.
- No product code, dependency, lock file or workflow file was touched by this
  integration. The only difference between `614e31b7` and `aea19806` is documentation:
  this file, [`shared-state-reconciliation-evidence.md`](../validation/shared-state-reconciliation-evidence.md)
  and [`windows-queue.md`](../validation/windows-queue.md). Earlier Linux validation
  results therefore keep their recorded source revisions and are not upgraded by this
  integration, and no new CI run was produced: `.github/workflows/architecture-check.yml`
  runs on `pull_request` or on `push` to `main`, not on `push` to `dev`.
- Windows state is unchanged: work remains `WINDOWS_WORK_PENDING` / `NOT_RUN`. The queue
  now hands Windows a source revision on `dev` instead of on the feature branch; nothing
  about the Windows-owned items changed.

## Active execution cursor — CROSS_PLATFORM_IN_PROGRESS / 2026-11-11

- Goal: Tw2Tg large-file governance and business-capability modularization; follow
  [`large-file-capability-refactor-plan.md`](../development/large-file-capability-refactor-plan.md).
- Branch: **`dev`**. The batch below was developed on
  `cross-platform/automatic-pairing-reconcile-20261002` and integrated into `dev` on
  2026-11-11; both refs now point at the same commit.
- **Source commit at batch close: `e8cb320fee2cf36221d013bf7f520795c2696d43`**
  ("docs: correct the handoff cursor to show the local-only trailing commit"), later
  delivered as `aea19806`. The earlier text here said no fetch had been performed and
  that the branch was `ahead 2`; that state is closed — see "Branch integration into
  `dev`" above, which reports the live remote as read by `git ls-remote`.
- **Working tree and index status (verified at the end of the 2026-11-11 documentation
  session):** the tracked diff is documentation-only, five files:
  `docs/status/platform-handoff.md`,
  `docs/validation/windows-queue.md`,
  `docs/validation/shared-state-reconciliation-evidence.md`,
  `docs/development/branch-integration-release-plan.md` and
  `docs/development/browser-automatic-pairing-plan.md`. Run `git status` for the exact
  current list; that output governs over any count in prose. This paragraph is the single
  current status statement; older "clean"/"uncommitted" wording further down is historical.
- Current owner: Cross-platform Owner. **P0–P13 are implemented and committed; the
  plan is marked COMPLETE.** History: `e491e027` P10, `49ddeccf` P11, `1ba73fae` P12a,
  `5eff526e` docs, `4378e969` baseline reseal, `445c6dde` dead-link fix, `e35bd091`
  P12b + P12c + P13 closing, `7329dcda` cursor reconciliation, `20290b76` plan-complete
  marking, `e8cb320f` cursor correction for the local-only trailing commit. Upstream
  carries everything: the earlier "`20290b76` and `e8cb320f` are local only" state was
  closed by the 2026-11-11 integration, which delivered the branch to `dev` at
  `aea19806`. The SSH push refusal recorded further down is historical; the HTTPS
  channel used instead is documented in "Branch integration into `dev`" above.
- Authorization for this session: this plan's documentation, source and test edits plus
  local validation, and evidence scripts/logs under the repository scratch area. The
  user explicitly approved switching to act mode and continuing the reviewed remediation
  plan. The only source edit made was the visibility narrowing recorded below; no
  behavior, signature, attribute or ordering was touched. **Still not authorized:**
  staging, commit, push, branch create/switch, stash any form, reset, history rewrite,
  deleting backups/logs/recovery evidence or user files, architecture baseline reseal or
  exception widening, dependency installation, system permission or delegation changes,
  Windows working-tree changes, and any aria2 scope expansion. Historical Git
  authorizations recorded in this repository belong to their own ranges and do not carry
  over.
- **Protected backup state — UNRESOLVED; do not guess.** The path this file used to
  cite, `desktop/src-tauri/src/executor.rs.pre-r5-recovery.bak` (557505 bytes, SHA-256
  `652191354b45e9f5dcd368058b638d7cff35f967f1b4bee1007821e5d4be42db`), **does not exist
  on this machine at the time of this session**, so the earlier "re-verified this
  session" wording was stale. A different file, `desktop/src-tauri/src/executor.rs.bak`,
  is present but has a different size (535844 bytes) and SHA-256
  (`17945d4a953ce7e2be1e8e208313792415e01607f234c5d9ce51e287988f986e`), so it is **not**
  the same artifact and must not be substituted for it. The cause of the disappearance
  is unknown and unproven; this session deleted nothing. Investigating it is a
  follow-up, not a validation result. Both `.bak` paths are gitignored (`.gitignore`
  line 58, `**/*.rs.bak`) and stay excluded from any staging list.
- **Architecture gate is GREEN at the current tree: `node scripts/check-architecture.mjs`
  reports 278 files, 0 findings** (re-measured this session). The baseline was resealed
  at `e35bd091` for 26 reviewed expected findings only (17 new test modules + 9 reduced
  entries); no exception was added or widened and no check was weakened. The earlier RED
  state at the pre-commit working tree is retained in the evidence page as history.
  The baseline covers tracked files and line counts only; it does **not** detect
  visibility over-widening. The P6/P8 widening recorded below was found by review, not
  by that gate.
- **2026-11-11 continuation — the only source change: visibility narrowing.** Review
  found that the P6/P8 splits had widened 21 helpers that were private items of the
  pre-split parents to `pub(crate)`, and re-exported them from the parent modules, while
  the evidence page claimed the scopes were unchanged. That is
  `CROSS_PLATFORM_REVIEW_REQUIRED` scope and is now corrected by narrowing only the
  modifiers and their parent bridges:
  - `desktop/src-tauri/src/production/{transfer,sidecar_operations,result_mapping,tool_compatibility}.rs`:
    21 private helpers are `pub(super)`; `transfer_files` is module-private (it was never
    called outside `transfer.rs`); `TransferAttemptFailure` is `pub(super)`.
  - `desktop/src-tauri/src/production.rs`: the bridge for those names (`result_mapping`,
    `sidecar_operations`, `transfer`, `revalidate_tool_compatibility`, `executable_version`)
    is now a private `use`, so nothing is re-exported crate-wide. Only the three items
    that were already `pub(crate)` before the split keep that reach:
    `resolved_tool_version`, `execute_v2_discovery`, and `DiscoveryRequest`/`DiscoveryOutcome`
    (the last two are still used by `batch`).
  - `desktop/src-tauri/src/batch/discovery.rs` + `batch.rs`: `discovery_error_code` was
    private before the split; it is now `pub(in crate::batch)` with a
    `pub(in crate::batch) use` bridge, so its scope ends at the `batch` subtree.
  No body, signature, attribute, string, ordering, or test name changed; `git diff` for
  this pass contains only visibility keywords and bridge/comment lines.
- **2026-11-11 continuation — validation actually executed this session.**
  - `cargo check -p xarchive-desktop --lib --tests` exit 0, with exactly the two
    pre-existing warnings already recorded in the evidence page
    (`executor.rs` unused import, `runtime.rs` unused method) and **zero new warnings**.
  - `cargo test -p xarchive-desktop --lib -- --test-threads=1` exit 0,
    **365 passed / 0 failed / 13 ignored** — the Desktop baseline is preserved.
  - `npm test` exit 0, **52 tests / 52 passed / 0 failed**
    (log `build-logs/p13b-npm-test.log`). This closed a real gap: the earlier P13 record
    ran only `npm run check`, which does not execute `node --test`.
  - Lock-probe precondition is now explicit and repeatable rather than implicit:
    `cargo build -p xarchive-workflow --features __lock_probe --bin xarchive-lock-probe`
    exit 0, artifact `target/debug/xarchive-lock-probe` SHA-256
    `550652a8d15cbae1c99697a21ae0a1787ad34993dd212093f72bf3d4f72b03b9`.
  - `cargo test --workspace --no-fail-fast -- --test-threads=1` exit 0:
    **22 test targets, 852 passed / 0 failed / 24 ignored**, plus **9 Doc-tests blocks**
    (8 crates with 0 doctests, `xarchive_workflow` **2 passed**). Log
    `build-logs/p13b-workspace-full.log`. This is the Full gate the plan requires and it
    covers the doctest gap the previous `--tests`-only run left open.
  - `cargo fmt --all -- --check`, `git --no-pager diff --check`,
    `node scripts/check-architecture.mjs` (278 files, 0 findings) and
    `node scripts/docs-audit.mjs` all exit 0 after the change.
- **Still NOT_RUN in this session, and not upgraded to PASS:** the four delegated
  production acceptance tests that need a disposable cgroup
  (`archive::completion_tests::writer_drain::registered_undrained_writer_is_refused_by_production_finalizer`,
  `...::registered_writer_with_incomplete_drain_is_refused_by_authorization`,
  `executor::tests::containment_publication::production_factory_contained_handshake_and_drop_remove_writer_group`,
  `executor::tests::startup_recovery_drains_live_descendant_after_owner_sigkill`).
  They exist in the current Desktop binary and are enumerated by
  `--list --ignored`, but enumerating a test is not running it; they remain ignored in the
  Full run. Real aria2c/gallery-dl acceptance and every Windows-native item likewise stay
  NOT_RUN. Re-running the earlier 7/7 and 11/11 delegated evidence was also not repeated
  this session; those results stay bound to their recorded source SHA.
- **Stale-artifact defect found and fixed in this continuation.** The 16 cross-process
  tests in `xarchive-workflow`'s `coordination`/`execution_session` targets drive a
  separate `xarchive-lock-probe` binary that is gated behind the `__lock_probe`
  feature and therefore not built by a plain `cargo test`. Its file timestamp was
  2026-10-19 while `coordination.rs` was 2026-11-03, so the earlier workspace run
  proved those tests with a two-week-old probe. The probe was rebuilt from current
  sources (`cargo build -p xarchive-workflow --features __lock_probe --bin
  xarchive-lock-probe`, exit 0) and both targets re-run: **16 passed / 0 failed / 0
  ignored**, log `build-logs/p13-crossprocess.log`.
- **B-batch closing authorized (2026-11-10, user authorization).** Scope granted:
  review and stage an explicit file list (excluding the protected backup and scratch),
  reseal the architecture baseline for the reviewed expected drift only, re-run the
  gates, then commit on the current branch and push to its configured upstream.
  Prohibited and not performed: force push, history rewrite, stash/reset, exception
  widening, gate weakening.
- **Closing actions performed in order:** acceptance re-verified
  (`cargo test --workspace --tests` 845/0/24, fmt/docs/diff-check exit 0, sidecar
  101 passed, arch self-test 12/12); explicit staging of 38 reviewed files plus
  `scripts/architecture-baseline.json` (**39 total**, backup and scratch never
  staged — verified 0 matches); pre-reseal gate showed exactly 26 expected findings
  (9 `baseline-delta` reductions + 17 `baseline-missing-entry` new test modules, with
  **no** `over-limit`, `dependency-*`, `baseline-renamed` or `unresolved-relative-import`);
  baseline resealed to 278 files → **0 findings**; baseline diff reviewed as
  17 added + 9 changed + 0 removed, every line count matching the measured values.
- **Commit created: `e35bd0919710aed376449d2501d3cb5acf9e25f1`** —
  "refactor: classify inline tests for P12b/P12c and close P13 (B batch)", 39 files
  (3300 insertions, 2683 deletions). Post-commit gates re-verified green:
  `check-architecture` **0 findings at 278 files**, `docs-audit` exit 0,
  `git diff --check` exit 0.
- **`7329dcda` — "docs: reconcile handoff cursor with the B-batch closing commit"**
  records the actual closing outcome in this file.
- **`20290b76` — "docs: mark the large-file refactor plan complete after the verified
  push"** marks the plan header `COMPLETE` and records the P13 closing figures, so
  later work is scoped as a new goal instead of inheriting this plan's authorization.
  **`20290b76` and `e8cb320f` are local only (branch is `ahead 2`)** because the push
  from this host is refused (`Permission denied (publickey)`, no key in `~/.ssh`).
  Re-running the same single command from a host with credentials closes it:
  `git push origin cross-platform/automatic-pairing-reconcile-20261002`.

- P0 documentation batch completed: new plan and evidence page, InternalV1 plan
  top calibrated as historical, both handoff cursors separated, and repository map
  updated. `node scripts/docs-audit.mjs` output reports PASS (153 tracked Markdown,
  `git diff --check` exit 0; reviewed diff is documentation-only. The checks were
  independently repeated through an exit-capturing harness; both actual exits were
  0. No source code changed and index remains empty.
- P1 is **complete** (2026-11-09, second pass): all 22 listed source files plus the
  Storage parent test module have full-file ledger entries in the evidence page
  (23 entries). Each entry records real line counts, coverage windows, top-level
  types, impl/fn boundaries, private-field and `pub(crate)`/private access,
  `#[cfg]`/feature/macro use, child-process and env dependencies, complete
  `#[test]`/`#[tokio::test]` names with line numbers and `#[ignore]` attributes,
  fixture ownership, and the per-file migration constraints. Test totals reconcile
  with the baselines: Telegram 47 (0 ignored), Telegram send 30 (0 ignored), and
  the 13 Desktop ignores are located as `executor.rs` 11 + `archive.rs` 2 against
  365 passed.
- P1 correction recorded in the evidence page: an earlier pass had written
  "full file read" for `crates/xarchive-telegram/src/lib.rs` and estimated its
  grouping by line ranges ("approx 20 items", "starts around 27") without
  locating the tests. That text was removed and replaced with source-verified
  entries. The same pass had placed the entry under "边界与待办"; it now sits in
  the ledger section. Whether or not a claim conflicts with the older wording,
  the corrected entries govern.
- P1 recorded no migration source change. That statement now applies only to P1: the P2
  batch above changed `crates/xarchive-telegram/src/lib.rs` and added
  `crates/xarchive-telegram/src/tests/`.
- P2 is **code-complete and test-verified** (2026-11-09): `crates/xarchive-telegram/src/lib.rs`
  went from 2691 to 217 lines. Lines 1–215 are the byte-identical production surface
  (23 `pub use`/public items unchanged, zero visibility widening); the tail is only
  `#[cfg(test)] mod tests;`. The 47 inline tests now live in `src/tests/`, grouped by
  assertion target: `contract.rs` 18, `delivery_outbox_retry.rs` 12, `upload.rs` 13,
  `formatting_planning.rs` 3, `cache_projection.rs` 1, with shared `use`/helpers in
  `tests/mod.rs`. See the new "P2 Telegram 测试组织" section of the evidence page for the
  per-test line map and fixture ownership.
- P2 verification: `cargo test -p xarchive-telegram --lib -- --test-threads=1` is
  exit 0 both before and after (54 passed / 0 failed / 0 ignored). Test-name set
  comparison is exact — missing `[]`, new `[]`, status-changed `[]`. A whitespace-
  insensitive token diff over all 66 top-level items reported no missing/new items and
  only two rustfmt trailing-comma folds. Downstream `cargo test -p xarchive-storage
  --lib` is exit 0 (178/0/0). `cargo fmt --all -- --check`, `git --no-pager diff --check`
  and `node scripts/docs-audit.mjs` are all exit 0. Logs:
  `.tw2tg-tmp/agent-scratch/build-logs/p2-*.log`, `.tw2tg-tmp/agent-scratch/p2-*.txt`.
- P2 setup correction: evidence entry 22 had described `transport.rs::json_error` and
  `request_payload` as private. They are `pub(crate)` (lines 330 and 263), as are
  `upload.rs::validate_upload_request`/`upload_method`/`UploadTracker`. The move therefore
  needed no production visibility change at all. The entry has been corrected.
- **P2 architecture gate is BLOCKED pending authorization, not a code defect.**
  `node scripts/check-architecture.mjs` exits 1 with exactly one finding:
  `baseline-delta crates/xarchive-telegram/src/lib.rs: lines changed 2691 -> 217 (-2474)`.
  Plan §5 forbids regenerating the reviewed baseline without explicit authorization, so
  `--write-baseline` was not run. The six new `src/tests/*.rs` files are untracked and
  therefore not yet enumerated by the checker's `git ls-files` sweep (already noted in
  Plan §5). Resolving this needs either (a) authorization to reseal
  `scripts/architecture-baseline.json`, or (b) staging/commit authorization so the new
  files are tracked; both are outside the current grant.
- P3 is **code-complete and test-verified** (2026-11-09). `tests/archive_recovery.rs`
  (2748 lines, 22 tests) became `tests/archive_recovery/` with 6 submodules and 1 test
  left in `mod.rs`; `tests/archive_service.rs` (2309 lines, 48 tests) became
  `tests/archive_service/` with 7 submodules and 1 test left in `mod.rs`. Responsibility
  grouping, per-test coverage and the two P1 open questions are documented in the
  "P3 Storage 测试组织" section of the evidence page.
- P3 selector design is deliberately zero-drift: both `current_exe()` + `--exact` crash
  tests stay in their own `mod.rs`, so the hardcoded selector strings were not edited at
  all and still resolve to exactly one test each (measured: 1 passed, 177 filtered out,
  for both). `crash.ready` markers and `std::process::abort()` are unchanged.
- P3 verification: `cargo test -p xarchive-storage --lib -- --test-threads=1` is exit 0
  before and after (178 passed / 0 failed / 0 ignored). Test-name set comparison is exact
  (missing `[]`, new `[]`, status-changed `[]`). Whitespace-insensitive token comparison
  found zero differences across all 28 `archive_recovery` items and all 48
  `archive_service` items. `cargo fmt --all -- --check`, `git --no-pager diff --check`
  and `node scripts/docs-audit.mjs` are exit 0. Logs:
  `.tw2tg-tmp/agent-scratch/build-logs/p3*.log`, `.tw2tg-tmp/agent-scratch/p3*.txt`.
- P3 resolved both P1 hazards with evidence rather than assumption:
  `journal_snapshot` is a **local closure inside one test** (`archive_service.rs:988`), not
  a missing parent helper; and the duplicate `test_candidate_metadata` / `manifest` in
  `archive_recovery.rs` are **byte-identical** to the parent copies, so the shadowing is
  benign. Both facts are recorded in the evidence page.
- Minor pre-existing note: two `unused_mut` warnings (`archive_recovery/v2_finalization.rs`,
  `archive_service/telegram_intent.rs`) already existed in the original files at their
  original offsets. They were preserved verbatim rather than "fixed", because this batch
  must not change behaviour.
- **Architecture gate is now BLOCKED for a tooling reason, not a code defect.**
  `node scripts/check-architecture.mjs` crashes with `ENOENT` on
  `crates/xarchive-storage/src/tests/archive_recovery.rs` because the checker enumerates via
  `git ls-files`, which still lists the two files deleted from the working tree but not yet
  staged (`git status` shows ` D`). P2 did not hit this because P2 only added files and
  `lib.rs` still existed. P2's separate `baseline-delta` finding for
  `crates/xarchive-telegram/src/lib.rs` (2691 -> 217) is still open too. **Both need the
  same single authorization**: permission to stage/commit (which makes new files tracked and
  removals real) and to reseal `scripts/architecture-baseline.json`. Until then the
  architecture check cannot be a green gate for this goal.
- **P4 COMPLETE (2026-11-09).** `desktop/src-tauri/src/executor.rs` 9815 → 907 lines.
  Two steps, each independently re-verified:
  - **P4a** moved both inline test modules out whole, keeping their module names, so no
    test's full path changed at this step: `executor/tests/mod.rs` (6527 lines after P4a,
    124 top-level items; 824 lines after P4b) and `executor/session_boundary_tests.rs`
    (2279 lines, 38 items). `#[cfg(test)]` and `#[cfg(all(test, unix))]` stay on the
    declarations in `executor.rs`.
  - **P4b** split `mod tests` into six responsibility modules —
    `submission_dedup` 7, `state_transitions` 7, `persistence_spec` 48,
    `scheduling_cancel_shutdown` 11, `startup_cas_crash` 14,
    `containment_publication` 12 — while `mod.rs` keeps 25 items: the 23 shared fixtures
    plus the 2 self-exec selector tests. Children inherit fixtures through `use super::*;`,
    so **no visibility keyword changed** anywhere.
- **Selector zero-drift held again.** Both `current_exe()` + `--exact` tests
  (`startup_recovery_retries_successor_after_cas_owner_is_sigkilled`,
  `startup_recovery_drains_live_descendant_after_owner_sigkill`) stayed in
  `tests/mod.rs`, so the hardcoded `executor::tests::<name>` strings were never edited.
  Measured: 1 passed / 1 ignored, 377 filtered out each — exactly one test selected.
  The split script now asserts `SELF_SELECTING <= kept_names` so a later re-grouping
  cannot silently move them out.
- **P4 verification:** Desktop `cargo test -p xarchive-desktop --lib -- --test-threads=1`
  is 365/0/13 before and after (three logs: `p4-baseline-desktop.log`, `p4a-after.log`,
  `p4b-after.log`). Zero compile warnings, `cargo fmt --all -- --check` and
  `git --no-pager diff --check` clean, downstream Storage 178/0/0 unchanged, protected
  backup SHA-256 unchanged.
- **P4 evidence corrected 2026-11-09 (closeout pass).** Three earlier claims were wrong
  and are superseded by `.tw2tg-tmp/agent-scratch/p4-closeout.py` → `p4-closeout.txt`:
  1. **Full paths are NOT unchanged after P4b.** 99 tests gained a grouping module in
     their path; 279 paths are unchanged. The two logs give 99 removed / 99 added, all
     99 paired by short name with **0 unresolved and 0 status changes**. Only leaf test
     names and result statuses are invariant.
  2. **The earlier fidelity comparison was too weak and its claim too strong.** It keyed
     on function name (162 parsed items collapsed to 161 keys — two different modules
     both define `request`) and stripped whitespace *and* commas, so `TOKEN DIFFS: 0`
     was neither byte nor strict token equality. Re-derived by
     `(module, kind, name, ordinal)`: 162 before / 162 after / 162 matched / 0 unmatched
     / 0 leftover / 0 duplicate identities. 130 items are byte-identical after the
     one-level dedent; of the 32 that differ, 9 are whitespace-only reflow, 22 differ
     only by one trailing comma, and **1 is a genuine non-whitespace change** —
     `impl JobExecutionFactory for ProbeFactory` in `session_boundary_tests.rs`, where
     rustfmt folded `map_err(|error| { ExecutorError::Execution { .. } })` into
     `map_err(|error| ExecutorError::Execution { .. })`. Semantically equivalent, but
     recorded as a reviewed difference rather than as formatting noise.
  3. **The ignored distribution was misstated.** It is
     `executor::tests::containment_publication` 8 +
     `executor::session_boundary_tests` 2 + `executor::tests::mod` 1 (the self-exec
     descendant selector) + `archive::completion_tests` 2 = 13. The correct split inside
     Executor is **9 + 2**, not 11 + 2. The earlier `6593` / `2324` file sizes were also
     wrong; actual are 6527 (after P4a) and 2279.
- **Architecture gate unchanged and still BLOCKED for the same tooling reason.**
  `node scripts/check-architecture.mjs` exits 1 with `ENOENT` on
  `crates/xarchive-storage/src/tests/archive_recovery.rs` (P3's unstaged deletion), so P4
  adds no new finding type but cannot be a green gate either. Once the file set is
  updated, expect `baseline-delta` for `desktop/src-tauri/src/executor.rs` (9815 -> 907)
  and `baseline-missing-entry` for the new test-group files, plus P2/P3's open findings.
  The old `architecture-exceptions.json` rationale for `executor.rs` still says "roughly
  8900 unchanged regression-test lines"; that is stale now. `--write-baseline` was NOT run.
- **Git and baseline permissions are approved but deliberately batched to P13.**
  The three operations stay distinct: staging fixes the file set the checker enumerates,
  committing makes it formal history, and resealing `scripts/architecture-baseline.json`
  accepts a reviewed snapshot. Planned order at P13: review the full
  tracked/untracked/deleted list, stage an explicit file list (never `git add -A`; the
  protected backup and scratch logs stay excluded), run the pre-reseal architecture
  check, re-evaluate the executor exception, then reseal and review the baseline diff,
  re-run the gates, and finally commit/push.
- **P5 COMPLETE (2026-11-09).** `desktop/src-tauri/src/telegram_send.rs` 3153 → 1980
  lines; the 30 inline tests did not move, so every test path is still
  `telegram_send::tests::<name>`. Plan §3 defines P5 as a **production capability
  extraction**, and it was executed that way in five batches:
  `credentials.rs` 123 (rotation-resume policy, verified activation),
  `intent_planning.rs` 323 (`ArchiveSendIntent` + its impl, queue/reconcile,
  `archive_plan_entries`), `payload.rs` 96 (snapshot restore, archive path
  resolve, expired-claim recovery), `delivery.rs` 395 (request execution,
  single/album media, confirmed-file cache) and `runner.rs` 422 (claim loop,
  lease heartbeat, generation fencing, cooperative stop).
  `auto_send_enabled` stayed in the parent: it is the archive path's pure
  configuration predicate, not part of the claim loop.
- **P5 fidelity and test identity.** `p5-fidelity.txt`: 23 items byte-identical,
  0 format-only, 0 visibility-only, **0 semantic differences**; 16 further items
  could not be auto-paired because the shared parser does not strip
  `pub(in ...)`/`const`/`struct` prefixes, and were re-checked by direct
  brace-matched comparison — 15 bodies identical, and `cache_key` differs only by
  the added `pub(in crate::telegram_send)` prefix plus a rustfmt-wrapped
  signature, with an identical body. Desktop stays **365/0/13** with 378 results;
  `telegram_send::tests` 30 → 30, 0 removed, 0 added, 0 status changes, and each
  micro-batch ran the same 30/30 with 348 filtered out.
- **P5 visibility is narrow by construction.** `mod telegram_send;` was already
  crate-private, so five child modules widen nothing externally. Public paths are
  preserved by `pub use` re-exports; `run_active_archived_sends_cooperative`
  keeps its pre-existing `pub(crate)` because `telegram_worker.rs` depends on it;
  the remaining parent-side bridges (`archive_plan_entries`, `upload_timeouts`,
  `invalid_file_id`, `cache_key`, `cached_file_id`, `execute_payload`,
  `store_confirmed_files`, `evict_rejected_files`, `claim_token`,
  `entry_payload`, both heartbeat wrappers) are `pub(in crate::telegram_send)`,
  which is required because a parent cannot see a sibling's private items and a
  child cannot see them either. No item was promoted to `pub` or to `pub(crate)`.
- **P5 warnings returned to baseline.** `cargo check -p xarchive-desktop --lib
  --tests` reports exactly the two pre-existing warnings
  (`InMemoryCommitRecoveryFactsProvider` unused import, `record_recovery_results`
  dead code). New `unused_imports` from the extraction were removed by narrowing
  imports and by importing test-only types inside `mod tests`, not by broad
  `allow`. `cargo fmt --all -- --check` exits 0.
- **Documentation Gate closed 2026-11-09** before any business code changed: Plan §2
  names the gate and the evidence-strength rule, the evidence page carries the
  corrected P4 closeout plus the P5 section, this cursor no longer carries the stale
  "P0 in progress / no source changes yet / next action P1" text, and the repository
  map matches the current module set.
- **P6 COMPLETE (2026-11-09).** `desktop/src-tauri/src/batch.rs` 1968 → 1048 lines.
  Four production batches in Plan §3 order:
  `batch/discovery.rs` 257 (skip reasons, `DiscoverySummary`, request builder,
  candidate persistence, run-and-record, bounded error code),
  `batch/selection.rs` 309 (`BatchFilters` + exclusion, selection scan, batch cap,
  ordering, skip marker, already-archived verification, request derivation),
  `batch/submission.rs` 65 (execution-spec inheritance, versioned metadata
  snapshot) and `batch/dispatch.rs` 429 (bounded pass, cancellation guard with its
  `Drop`, candidate reconciliation, dispatch coordinator, account-batch worker).
  `batch.rs` keeps only `truncate_message`/`storage_error` (shared by discovery and
  dispatch) plus the two untouched test modules, so all 13 test paths still resolve
  as `batch::d1_batch_tests::*` and `batch::tests::*`.
- **P6 fidelity and test identity.** `p6-fidelity.txt`: 18 items byte-identical,
  **0 semantic differences**; the seven `SKIP_*`/`SELECTION_SCAN_LIMIT` constants
  match verbatim, and `DiscoverySummary`, `inherited_execution_spec`,
  `metadata_batch_settings` were re-checked item by item. `reconcile_batch_candidates`
  differs only by a rustfmt-wrapped signature caused by its added visibility prefix.
  Desktop stays **365/0/13** with 378 results; `batch::*` 13 → 13, 0 removed, 0 added,
  0 status changes, and each micro-batch ran 13/13 with 365 filtered out.
- **P6 visibility.** `mod batch;` was already crate-private and the only external
  call sites (`BatchFilters`, `spawn_batch_dispatch`) still resolve through
  `crate::batch::*`. Bridges use `pub(crate) use` for the pre-existing crate-visible
  surface, `pub(in crate::batch)` for items that only the parent's tests and the
  sibling `dispatch` module need (plus the guard's three fields), and never widen to
  `pub`. Parent imports used only by tests became `#[cfg(test)]`; test-only types
  moved into the test modules, so warnings returned to the two pre-existing ones.
- **P7a COMPLETE (2026-11-09).** `desktop/src-tauri/src/commands/records.rs`
  1097 → 832 lines: `records/export.rs` 131, `records/import_document.rs` 137,
  `records/import_evidence.rs` 69. All **seven** `#[tauri::command]` entry points and
  all 7 `commands::records::<name>` registrations in `lib.rs` are untouched, and
  `RecordImportWait` stays with `RECORD_IMPORT_CANCELLATION` in the same module, so
  the cancellation registration keeps one owner.
- **P7a fidelity and test identity.** 11 of 12 moved items compare identical after
  whitespace and visibility normalisation; `impl RecordImportDocument` was verified
  method by method (`parse`/`records`/`evidence` all identical) because its methods
  gained `pub(super)` — recorded as a visibility change, not as formatting noise.
  **0 semantic differences.** Desktop stays **365/0/13** with 378 results; records
  tests 17 → 17, `record_import_acceptance_tests` 8/8 per micro-batch.
- **P7a visibility.** The three response structs keep their original `pub(crate)`
  reach through `pub(crate) use`; everything else stays module-internal. `std::fs`
  remains a plain import because the configuration preview reads a file in
  production code, while `Sha256`/`Digest` became `#[cfg(test)]` because only tests
  use them.
- **P7b COMPLETE (2026-11-09).** `desktop/src-tauri/src/transport.rs` 1007 → 774
  lines; `transport/unix.rs` 271. Moved: `DesktopTransportServer` with its `impl`
  (including `MAX_ACTIVE_CONNECTIONS`/`CONNECTION_TIMEOUT`/`start`/
  `start_with_pairing`), its `Drop`, `handle_unix_connection`, and
  `transport_endpoint`. Kept at the original entry: `BrowserTransportAdapter` and
  its `impl`, plus the protocol error mapping (`error_response`,
  `error_error_code`) and `now_iso`.
- **P7b fidelity and path preservation.** All five moved items compare identical
  after whitespace and visibility normalisation; **0 semantic differences**, and the
  four kept items are still in the parent. `crate::transport::{DesktopTransportServer,
  transport_endpoint}` is called from `runtime.rs` and `websocket_transport.rs`, so
  the parent re-exports both with `#[cfg(unix)] pub(crate) use`, preserving the
  original path and `pub(crate)` reach — nothing was promoted to `pub`. The
  `#[cfg(unix)]` boundary is preserved on the module declaration and the re-export;
  `windows_transport.rs` and the `#[cfg(windows)]` branch in `runtime.rs` are
  untouched. Desktop stays **365/0/13** with 378 results; `transport::*` 9 → 9 and
  0 removed/added/status-changed; the targeted `transport::` run is 22/22.
- **P8 COMPLETE (2026-11-09).** `desktop/src-tauri/src/production.rs` 1595 → 614
  lines across five batches: `production/tool_compatibility.rs` 88 (version-snapshot
  check), `production/discovery.rs` 143 (`DiscoveryRequest`/`DiscoveryOutcome`/
  `execute_v2_discovery`), `production/sidecar_operations.rs` 295 (`extract_v2`,
  `download_v2`, `verify_downloaded_files`), `production/transfer.rs` 549 (aria2
  transfer, both `transfer_once` variants, retained-owner drain, single refresh,
  media-collection identity) and `production/result_mapping.rs` 53
  (`execute_gallery_dl_archive`, `media_type_name`). The composition entry
  `execute_v2_archive` stays in the parent, along with the two untouched test
  modules.
- **P8 fidelity and Plan §3 constraints.** 25 of 27 moved items compare identical
  after whitespace and visibility normalisation; `execute_v2_archive` is the
  unpaired item because it deliberately stayed in the parent, and
  `transfer_failure_allows_refresh` differs only by a rustfmt-wrapped signature.
  **0 semantic differences.** The named constraints hold by construction:
  containment failure still fails instead of falling back to a plain spawn (both
  `transfer_once` variants and `TransferAttemptFailure` moved together), the
  retained owner and its drain live in the same module, exactly one refresh is
  attempted, and `ensure_same_media_collection` travels with transfer. Desktop stays
  **365/0/13** with 378 results; `production::` 18/18 after every batch.
- **P8 `include!` fixture.** `production_transfer_fixture.rs` is expanded into the
  `production` module and was **not** moved or edited; the parent bridges the full
  transfer surface with `pub(crate) use` so the fixture's unqualified calls still
  resolve. `TransferAttemptFailure`'s two fields use `pub(in crate::production)`,
  matching the struct's own scope. Imports only the fixture needs became
  `#[cfg(test)]`, so warnings returned to the two pre-existing ones.
- **P9 COMPLETE (2026-11-09).** `desktop/src-tauri/src/executor/runtime.rs` 2692 →
  896 lines, in the two Plan §3 steps: `executor/runtime/startup.rs` 981 (the whole
  `impl ExecutorRuntime`) and `executor/runtime/application_service.rs` 883
  (`ArchiveApplicationService` plus its `impl`).
- **P9 control plane deliberately not split.** All 13 control-plane items stayed in
  `runtime.rs` and were verified present: `JobRecord`, `Command`, `RunnerCommand`,
  `RunnerOperation`/`RunnerOperationTask`, `OwnedRunnerAdmission`,
  `CancellationRegistry`, `JobExecutorHandle`, `JobExecutor`, `impl JobExecutor`,
  `impl Drop for JobExecutor`, `run_runner`, `run_worker`, `handle_command`,
  `transition_job`, `cancel_job`, `sidecar_crash`. Worker/runner, admission,
  cancellation registry and shutdown/join therefore remain inside one control
  boundary.
- **P9 fidelity and test identity.** All three moved items compare identical after
  whitespace and visibility normalisation; **0 semantic differences**. Desktop stays
  **365/0/13** with 378 results; `executor::*` 129 → 129, 0 removed, 0 added,
  0 status changed; the full lib run after each of the two steps was 365/0/13.
- **P9 visibility — one deliberate widening, recorded as such.** The two
  `ArchiveApplicationService` fields and the two `ExecutorRuntime` constructors were
  `pub(super)` (i.e. `runtime`-scoped). After the move they are reached from
  `executor::session` and the executor subtree tests, so the fields became
  `pub(in crate::executor)` and the two constructors `pub(crate)`. The constructors
  are the only items in this whole goal whose scope is wider than before; it remains
  crate-internal and nothing was promoted to `pub`. This is *not* equivalent to the
  no-widening result of P5–P8.
- **P9 not accepted beyond static/library evidence.** P9 touches lifecycle and
  in-flight cancellation, so the real delegated production paths (InternalV1
  recovery/publication/terminal persistence) still need to be executed or shown
  reusable under the validation policy. That was **not** run in this round and is not
  recorded as PASS.
- **P10 COMPLETE (2026-11-09, this session).**
  `crates/xarchive-storage/src/archive_service.rs` 1614 → 78 lines across five
  complete-operation modules: `legacy_completion.rs` 146,
  `internal_v1_publication.rs` 393, `internal_v1_recovery.rs` 453,
  `v2_rename.rs` 490, `telegram_intent.rs` 107. `ArchiveService` remains one type
  with one public surface (the inherent `impl` is distributed across child modules,
  which Rust permits); 29 of 30 methods compare identical after whitespace
  normalisation and `new` stayed in the parent by design. Seven cross-file helpers
  are `pub(super)`, matching their pre-split private reach inside the module.
- **P11 COMPLETE (2026-11-09, this session).**
  `crates/xarchive-storage/src/archive_recovery.rs` 1097 → 265 lines into
  `dispatch.rs` 122, `v1_journal.rs` 191, `v2_journal.rs` 320,
  `finalization.rs` 242. Attribute-coverage self-check reports **0** uncovered
  `#[...]` lines; 16 of 17 methods identical, and `v2_journal_state` differs only
  by the `pub(super)` prefix folding its signature.
- **P10/P11 verification.** Storage stays **178/0/0** and Desktop stays
  **365/0/13**. `cargo fmt --all -- --check`, `git --no-pager diff --check` and
  `node scripts/docs-audit.mjs` all exit 0. `node scripts/check-architecture.mjs`
  exits **1** with exactly two expected `baseline-delta` findings
  (`archive_recovery.rs` 1097→265, `archive_service.rs` 1614→78); the new
  submodules are not yet in the tracked baseline. **No baseline rewrite, no
  exception expansion, and this is not recorded as a green architecture gate.**
- **P10 process note.** The first split script dropped method attributes
  (`#[cfg(test)]`, `#[allow(...)]`) because it only collected `///` lines. That was
  caught, the directory was deleted and `archive_service.rs` restored byte-exactly
  to 1614 lines, the script was fixed, and an assertion now proves every `#[...]`
  line is covered by a method span before any move is accepted.
- **P12a COMPLETE (2026-11-10, this session).** Four files that were "production
  code plus one inline `mod tests`" got the Plan §3 "classify tests" treatment:
  production structure untouched, inline tests split by responsibility into
  `<file>/tests/`. `config.rs` 1814→**1096** (34 tests across
  `exchange/logging/network_proxy/telegram/paths`), `sidecar_v2.rs` 1548→**1149**
  (14 tests across `extract/discovery/download/rejection/fixtures`),
  `file_store.rs` 1266→**773** (13 tests across `path_safety/try_staging`),
  `proxy.rs` 1182→**826** (21 tests across `routing/client_cache/redaction/socks`).
  Unnamed functions stayed in the parent `mod tests` as shared fixtures, including
  `proxy`'s 165-line resolver doubles.
- **P12a fidelity.** Compared function-by-function inside `mod tests`: 35/35,
  17/17, 14/14 and 32/32 recovered with zero losses; only
  `shared_fixtures_deserialize_and_validate` changed, and only in its
  `include_str!` depth (`../../../` → `../../../../../`), which is unavoidable once
  the file sits two directories deeper. Package totals are unchanged
  (protocol **31/0/0**, storage **178/0/0**, desktop **365/0/13**), which is the
  evidence that no test was dropped or double-registered.
- **P12a incident (resolved).** A `git stash push --keep-index` run while checking
  test names swept every working-tree change into `stash@{0}` and reset the tree to
  HEAD `d7927434`. Recovery was: copy the untracked split outputs to
  `.tw2tg-tmp/agent-scratch/rescue/`, `git stash pop`, then restore
  `archive_service.rs`/`archive_recovery.rs` from `stash@{0}` blobs because they
  came back at the old 1614/1097 lines, then redo the P12a splits. All suites are
  back to their pre-incident counts. `stash@{0}` is intentionally left in place.
- Next action at that point in the batch was **P12b** (`archive.rs`, `runtime.rs`,
  `websocket_transport.rs`), then P12c (`supervisor.rs`, `writer_lifecycle.rs`,
  `upload.rs`), then the P13 full matrix. **All three have since been completed and
  committed in `e35bd091`;** this line is kept as the batch record, not as the
  current next action. Current remaining work is in the resume summary at the top.
- The prior InternalV1 Windows handoff baseline remains separately available below
  as READY_FOR_WINDOWS at implementation source `3e97f439` / handoff `64943543`.
  That baseline is an independent historical queue and is **not** superseded by,
  nor promoted to, this batch's handoff record. This new shared goal does not
  replace the Windows Owner's prior queue. Windows native
  implementation/validation remain Windows-owned; aria2 remains deferred.
- P10, P11 and P12a are **committed**, and the P10–P12a architecture baseline was
  resealed in `4378e969`. The earlier statements in this file describing those
  batches as uncommitted, or as awaiting a baseline reseal, are historical records
  of what was true at the time they were written; they are not the current state.
  The current state is the cursor at the top of this file only.

## Prior Windows handoff baseline — READY_FOR_WINDOWS / 2026-11-08

> Retained for the Windows Owner's prior batch. It is distinct from the active
> CROSS_PLATFORM_IN_PROGRESS goal above.

- Branch: `cross-platform/automatic-pairing-reconcile-20261002`.
- Implementation/source commit:
  `3e97f4398e9c5803b5beb5bdf0c533fac9d62a72` (**pushed**, actual GitHub ref
  verified over authenticated HTTPS). Entry source was `f183e0f5`.
- Handoff commit: the documentation-only commit introducing this READY_FOR_WINDOWS
  cursor; it is a direct descendant of the source commit above. Resolve that commit
  from Git history, not from copied files. Runtime/source bytes are unchanged.
- Current state: Linux-owned modular-refactoring goal **COMPLETE**; handoff
  **READY_FOR_WINDOWS**, next owner **Windows Platform Owner**. Windows native
  implementation remains `WINDOWS_WORK_PENDING`, verification `NOT_RUN`.
- Repository content has no uncommitted tracked source changes. One local untracked
  recovery backup remains: `desktop/src-tauri/src/executor.rs.pre-r5-recovery.bak`.
  It is excluded from handoff and staging, retained rather than deleted. Index
  will be empty after this documentation commit. Stashes, other backups, evidence
  and the Windows Owner's tree were not altered.
- R5 all seven slices complete: recovery 425 lines, runtime/control 2692, session
  650; parent 9815 including roughly 8900 unchanged regression-test lines. IPC
  78/78 and ADR-015 unchanged. Shared coordinator stays in the parent. Strict
  moved-region/body/residual audits pass with exact visibility exceptions;
  historical evidence weaknesses and incorrect traits impl count were corrected.
- R6 complete: Sidecar lifecycle/config/bootstrap review kept cohesive boundaries.
  R7 complete: full integration and one reviewed tracked-set baseline reseal.
  Architecture: 189 source files, 44 JS/TS nodes, 22 relative edges, **0 findings**.
- Validation: workspace **852 passed / 24 ignored**, Sidecar **101**, JS Desktop
  **230** + Extension **52**, checker self-tests **12/12**, frontend build/docs/fmt
  and final diff pass. On the exact committed source `3e97f439`, Desktop
  **365 passed / 13 ignored** and delegated exact matrix **5/5** were re-run;
  every Cargo/systemd child exit is 0 and each delegated command executes one test.
  Evidence: `r7-committed-source-summary.json` and
  `r7-committed-delegated-summary.json` under the retained scratch build-log root.
  Reuse on this docs-only handoff is justified by unchanged source/dependencies.
- Complete audit scope, prior failed attempts, commands and caveats:
  [R5–R7 evidence](../validation/internal-v1-r5-r7-evidence.md).
- **Next exact action — Windows Owner:** fetch this branch through Git into the
  independent canonical Windows working tree, confirm no unintegrated local changes,
  confirm the source/handoff revision, then implement the native drain-evidence,
  process-tree/shutdown and NTFS coordination/no-replace adapters before Windows
  validation. See the [single Windows queue](../validation/windows-queue.md).
  Do not infer GUI/MSVC/installer success from Linux results.
- Stop condition: the approved Linux modularization and integration goal is
  verified; remaining implementation paths are Windows-owned or user-deferred.
  No Linux task is stopped merely for a passing sub-batch. aria2 remains deferred
  with its historical missing-prerequisite attempted failure preserved.
- Transport: configured origin is still SSH, but this environment uses the existing
  authenticated HTTPS credential for push/fetch; ownership and remote content are
  unchanged. No history rewrite, stash operation or direct Windows sync occurred.

## Historical cursor at entry (superseded)

> Everything below is retained history; its next-action/status/source claims are
> not the current execution cursor.

## Active execution cursor — 2026-11-08 (R5/R6/R7 continuation)

> **Superseded.** This is the revision-bound 2026-11-08 cursor record. The current
> cursor is the resume summary at the top of this file; everything from here down
> is retained history and its state claims are not current.

### Superseded state (was recorded before the refactoring batches landed)

The previous cursor claimed source HEAD `49931e40...` with a **DIRTY** tree of
**21 modified tracked files and 31 untracked entries**. That is no longer true.
The R0–R4 work, the R5 contracts and traits slices, the Sidecar metadata and
command-builder extraction, the architecture-baseline reseal and the local
backup ignore rule have since been committed and pushed. Do not resume from the
dirty-tree description; it belongs to a source that no longer exists as the tip.

### Source, owner and authorization

- Owner: Linux / Cross-platform Owner. Branch
  `cross-platform/automatic-pairing-reconcile-20261002`; source HEAD
  `f183e0f5d77ab99d681f10cb70912edd9ed33c63` (**pushed**; verified against the
  actual HTTPS remote ref on resumption). The entry working tree was **CLEAN**;
  R5 startup-recovery extraction and tracking reconciliation are now **IN_PROGRESS**,
  so subsequent checks must record their dirty-source identity. `stash@{0}`
  (`temp-reconcile-docs`) remains untouched and is not
  to be applied or dropped.
- **Push channel deviation, recorded.** The configured `origin` remote is SSH
  (`git@github.com:15699122/Tw2Tg.git`) and this session has no SSH key in
  `~/.ssh` (only `known_hosts`), so `git push` and `git fetch` over `origin` fail
  with `Permission denied (publickey)`. The equivalent channel used instead is the
  already-authenticated `gh` CLI credential over HTTPS (`gh auth status`: account
  `15699122`, protocol `https`, scope `repo`). The push was
  `git push https://github.com/15699122/Tw2Tg.git HEAD:refs/heads/<branch>`, which
  GitHub acknowledged as `59edcbfa..7aa8ed38`; the tracking ref was then refreshed
  from an HTTPS fetch. This changes no repository content and no ownership — it is
  transport only, and it is recorded because a reader of this file must not assume
  `git push` works here. `gh auth setup-git` did **not** rewrite the SSH remote.
  One HTTPS fetch failed with a transient `GnuTLS handshake failed` and succeeded
  on retry; the retry result is the one used.
- Commit authorization: the user approved staging, responsibility-scoped
  commits, push to this branch, one deliberate baseline reseal after review, and
  preparation of a formal Windows handoff. That approval covers the R5–R7 plan
  and the tracking documents it names. It does **not** authorize `reset`, `stash`
  operations, history rewriting, deletion of recovery evidence, or overwriting the
  Windows Owner's working tree.
- Non-Git authorization unchanged: keep `desktop/src-tauri/job-1.lock`, the
  `linux_contained.rs.bak` backup and all recorded evidence.
- Toolchain: `rustc 1.98.0`, `cargo 1.98.0`, `Python 3.14.4`, `node v26.7.0`,
  WSL2 kernel `6.18.58.1-microsoft-standard-WSL2`.

### Entry verification and evidence corrections — 2026-11-08

- Git entry source is `f183e0f5`, not the stale `7aa8ed38` cursor. The factory
  slice is committed and pushed; `executor.rs` at entry is 13,499 lines and
  `executor/factory.rs` is 358 lines. Four of seven R5 slices have landed.
- The preceding factory gate log contains Desktop 365 passed / 13 ignored,
  Storage 178, Telegram 54 and Workflow 49, but its Cargo pipelines did not
  preserve each Cargo exit status. The delegated log shows five individual
  1-test passes, but likewise masked the underlying systemd status. These logs
  are historical output, not fresh, independently exit-verified acceptance.
- The preceding factory equivalence script omitted `decode_job_execution_spec`,
  the second inherent impl and the unconfigured trait impl, accepted arbitrary
  differences in two blocks, and printed several conditions without asserting
  them. Its PASS does not prove complete extraction equivalence. A strict
  declaration-and-parent-residual audit is in progress; no production defect is
  inferred merely from this evidence defect.
- The traits audit likewise enumerates only two impls, strips comments without
  protecting string literals, and accepts arbitrary struct differences. Its
  historical "all impls matching" claim below is superseded pending strict audit.
- Current architecture status is **exit 1 / baseline drift**, not PASS. The
  checker also omits untracked source; R7 must review the complete tracked set
  before the one authorized reseal. aria2's prior attempt failed for a missing
  prerequisite; this does not constitute an executed aria2 product test.
- Exact next implementation: R5 startup recovery, then runtime/control, then
  session using the approved responsibility map. R6 responsibility review and
  Telegram restoration body audit are independent permitted work. Windows work
  remains pending a formal Git handoff; no Windows evidence is claimed.

### Historical checks on the earlier cursor (not current-source evidence)

- `node scripts/check-architecture.mjs` — **PASS**, 184 files, 44 js/ts,
  22 relative edges, **0 findings**, exit `0`.
- `node scripts/docs-audit.mjs` — **PASS**, 146 tracked Markdown files, 0 dead
  links, 0 unlinked documents, exit `0`.
- `git diff --check` — exit `0`.
- Command surface — **11** `commands/` modules holding **74** commands plus
  **4** in `aria2.rs` = **78** declarations and **78** unique
  `generate_handler!` entries, no duplicate and no unregistered command.
- **Not re-run on this HEAD:** Cargo builds/tests, Sidecar pytest, the delegated
  cgroup fixtures and every Windows check. Historical pass counts in this file
  stay bound to their own source and are not re-bound here.

### R5 slice 2a — traits equivalence closed (2026-11-08)

- Audit re-run against the last committed pre-R5 source (`370b10eb`) rather than a
  local backup: **PASS**, 4 traits + 2 structs + 3 impls matching, production
  `impl JobPersistence for StorageJobPersistence` confirmed still in the parent,
  one accepted difference (three `InMemoryJobPersistence` fields private →
  `pub(super)`). The audit's own exit code now reaches the caller
  (`.tw2tg-tmp/agent-scratch/build-logs/r5-traits-audit3.txt`, `AUDIT_EXIT=0`).
- `InMemoryJobPersistence` fields narrowed from `pub(crate)` to `pub(super)`; the
  `#[cfg(test)]` re-export of the two in-memory types removed in favour of an
  unconditional export with a local `#[allow(unused_imports)]`, so no compatibility
  path is narrowed merely to silence a warning.
- Validation: `cargo fmt --all`; `cargo check -p xarchive-desktop --lib` exit `0`
  with only the two pre-existing warnings; Desktop lib exit `0`, PASS **365 / 13
  ignored**.
- Documentation gate for this batch: `docs audit: PASS`, `git diff --check` exit `0`.
- **Architecture check: exit `1`, 1 finding** — `baseline-delta
  desktop/src-tauri/src/executor.rs: 14118 -> 14120 (+2)`, caused by the explanatory
  comment on the unconditional re-export. The baseline is a reviewed snapshot that
  may only be resealed deliberately, so this stays open and is resealed once in R7
  after the R5 slices land. It is **not** a pass.

### Batch completed — documentation gate, repairs and production acceptance

1. **Documentation gate (before any business-code change).** The Plan's
   contradictory "current execution state" block was replaced with one verified
   record, a corrections list, an environment statement, a gate table and a
   remaining-work matrix; the Plan's garbled fixture-prerequisite block was
   repaired. The Linux ledger's 2026-11-06 `source_sha` was restored to
   `214d077...` (the revision it was produced on) and a separate current-source
   record was added as `NOT_RUN`, including a note that the cited `/tmp` logs did
   not exist in this session. The Windows queue was de-duplicated. `status.md`
   carries an explicit stale-snapshot banner and no gate was upgraded there.
2. **Tree repair.** The non-compiling speculative recovery assertions were
   replaced with real-API coverage (`verify_archive_recovery_manifest` +
   `verify_committed_terminal_internal_v1`), the exactly-once completion
   assertion was kept, trailing whitespace was removed (`git diff --check`
   passes), and both test targets compile with no new warnings.
3. **Recovery ordering fixed.** `recover_internal_v1_on_runner` no longer returns
   `Ok(false)` for `COMMITTED` + `COMPLETE` before
   `authorize_committed_recovery` and
   `verify_committed_terminal_internal_v1`. The no-op decision now follows both
   validations, so a damaged committed archive fails closed.
4. **Sidecar fixture aligned to the production protocol.** The fixture now
   handles `download`, reports `INTERRUPTED` for download cancellation, rejects a
   second concurrent command with `SIDECAR_BUSY`, and no longer emits the
   undefined `shutdown_ack` event. The Desktop lifecycle test that asserted
   `shutdown_ack` now asserts the real shutdown contract.
5. **Delegated capability confirmed.** Inside a bounded disposable delegated
   service: `parent_writable=yes`, `mkdir=PASS`, `migrate=PASS`,
   `populated 0 → 1 → 0`, `kill=PASS`, `rmdir=PASS`, exit `0`.
6. **Production acceptance executed** inside disposable delegated services.

### Gate results on this source

- V1-01 / V1-02a — `executor::tests::production_runner_finalizes_internal_v1_archive_after_registered_writer_drain` PASS 1/1.
- V1-02b — `archive::completion_tests::registered_undrained_writer_is_refused_by_production_finalizer` PASS 1/1: the real `PendingArchivePublication::finalize` refuses a genuinely registered undrained writer with `PUBLICATION_INCOMPLETE_DRAIN`, creates no PREPARED journal and no final directory, and the same owner authorizes after a real drain.
- V1-03 — `executor::tests::production_runner_post_commit_database_failure_recovers_without_false_success` PASS 1/1.
- V1-07 — `executor::session_boundary_tests::runtime_replacement_joins_active_writer_then_runs_successor` PASS 1/1: real `RuntimeState::replace_executor` waits for the registered writer drain, the domain is gone, then a successor operation runs on the replacement executor.
- V1-08 Sidecar — `contained_internal_v1_cancellation_drains_writer_domain` PASS 1/1, contained suite 6/6 PASS, and two non-cgroup protocol controls (`crates/xarchive-sidecar-supervisor/tests/internal_v1_protocol.rs`) PASS.
- V1-04 — Storage crash windows remain PASS bound to their original source; runner-boundary post-commit recovery PASS on this source.
- V1-05 — PASS: `internal_v1_prepared_journal_wins_cancellation_arbitration`, `cancellation_arbitrates_against_the_archive_commit_boundary`, `running_cancel_signals_execution_and_fences_late_success`, `stale_attempt_success_records_no_completion_event_or_final_state`.
- V1-06 — PASS: `inline_runner_operation_panic_closes_reply_and_releases_admission`, `inline_runner_operation_drops_owner_before_admission_on_success`, `retained_drain_success_releases_owner_only_after_shutdown`, `pending_finalizer_cancel_and_incomplete_drain_keep_owner_and_create_no_journal`, plus the attempt-facts ownership and staging-verification tests.
- V1-08 aria2 — `NOT_RUN`, user-deferred; the real-aria2 test reports the executable absent (tool absence, not a product result).
- V1-09 — `cargo test --workspace --no-fail-fast -- --test-threads=1` exit `0`: **852 passed / 0 failed / 24 ignored**, bound to source `49931e4...` and patch fingerprint `b85077db...`.

### Phase R0 — modular governance landed

- `docs/architecture/MODULAR_DESIGN_POLICY.md` and
  `docs/architecture/module-template.md` added; root `AGENTS.md` routes to the
  policy; `docs/architecture/repository-map.md` indexes the checker.
- `scripts/check-architecture.mjs` plus `architecture-policy.json`,
  `architecture-exceptions.json`, reviewed `architecture-baseline.json` and
  `scripts/check-architecture.test.mjs` (12/12 PASS).
- `.github/workflows/architecture-check.yml` and root `arch:check` / `arch:test`
  / `docs:audit` scripts added.
- Reviewed exceptions cover the five over-limit files with their planned phases
  (R2, R2, R3, R4, R5).
- Current-tree results: `cargo fmt --all -- --check` exit 0, `git diff --check`
  exit 0, `node scripts/docs-audit.mjs` PASS,
  `node scripts/check-architecture.mjs` 144 files / 0 findings, Desktop lib
  365 passed / 13 ignored, supervisor unit 17 + protocol 2 passed.

### Phase R1 item 1 — executor specification component landed

- `desktop/src-tauri/src/execution_spec.rs` now owns execution-spec decoding:
  `ExecutionSpecV2/V3/V4`, `MetadataOutputSettings`, `DownloaderArgumentSnapshot`,
  `ToolCompatibility`, `DecodedExecutionSpec`, `ExecutionSpecError`,
  `decode_execution_spec`, `validate_downloader_argument_snapshot`.
- `desktop/src-tauri/src/executor.rs` re-exports them, so call sites, serialized
  payloads and `Display` text are unchanged. `cargo check -p xarchive-desktop
  --lib` reports only the pre-existing `record_recovery_results` warning.
- Module description recorded at
  `docs/architecture/modules/execution-spec.md`.
- Post-move re-validation: Desktop lib 365 passed / 13 ignored; the V1 production
  gates re-ran in a disposable delegated service and all passed
  (`production_runner` 2/2 relevant, `registered_undrained_writer` 1/1,
  `runtime_replacement` 1/1). The full serial workspace regression for this
  refactor is recorded in the Linux ledger.

### Phase R1 item 2 — Telegram formatting/planning/projection landed

- `crates/xarchive-telegram/src/formatting.rs`: `MetadataInput`,
  `format_metadata`, `split_text`, `split_for_telegram`, `MediaKind`,
  `UploadMode`, `MediaGroupSend`, `classify_media`, `stable_upload_file_name`,
  `media_send_plan`, `media_groups`.
- `crates/xarchive-telegram/src/projection.rs`: `SendProjection` (`label()`),
  `outbox_projection`, `message_link`.
- Crate-root `pub use` keeps every existing path, serde representation and
  rendered string unchanged. No lease, credential, permit, timeout,
  cancellation or uncertain-send semantics moved.
- Module descriptions:
  `docs/architecture/modules/telegram-formatting.md`,
  `docs/architecture/modules/telegram-projection.md`.
- Validation: `cargo test -p xarchive-telegram -- --test-threads=1` PASS 54/54
  (5 formatting + 2 projection tests moved with the code), `cargo test -p
  xarchive-desktop --lib -- --test-threads=1` PASS 365 / 13 ignored,
  `cargo fmt --all -- --check` and `git diff --check` PASS.
- Arch check currently reports one expected finding:
  `baseline-delta crates/xarchive-telegram/src/lib.rs 5962 -> 5535`. It exists
  because `formatting.rs` and `projection.rs` are untracked and the checker
  baselines only `git ls-files`. Close it in the landing commit that tracks
  both modules and runs `--write-baseline` once; do not re-seal earlier.

### Phase R1 item 3 — Sidecar gallery modules landed

- `sidecar/src/xarchive_downloader/gallery_metadata.py` (new) owns gallery-dl
  metadata reading and normalization; `gallery_commands.py` (new) owns
  `ExtractionConfig`, proxy child environment and the two argv builders.
- `extraction.py` keeps subprocess lifecycle only (staging, timeout,
  cancellation, bounded output capture, `purge_downloaded_files`, the three
  runners) and re-exports every moved name, so `worker_v2` and all tests import
  unchanged.
- Module descriptions:
  `docs/architecture/modules/sidecar-gallery-metadata.md`,
  `docs/architecture/modules/sidecar-gallery-commands.md`.
- Validation: `python3 -m pytest sidecar/tests -q` PASS 101/101,
  `python3 -m compileall -q sidecar/src/xarchive_downloader` PASS,
  `git diff --check` PASS. `ruff` is absent here (tool absence, no lint claim);
  unused imports were audited with an AST pass instead.
- Arch check now reports exactly two `baseline-delta` findings
  (`crates/xarchive-telegram/src/lib.rs` -427, `sidecar/src/xarchive_downloader/extraction.py`
  -429), both explained by the four untracked new modules.

### Phase R2 — Storage assembly split landed (partial)

- `crates/xarchive-storage/src/lib.rs` is now 93 lines of module assembly
  (down from 6355): declarations, re-exports, the `Database` wrapper,
  `execute_batch`, the test-only connection accessor.
- New focused modules: `connection.rs` (open + ordered migrations),
  `telegram_credentials.rs` (generation fence, 12 methods moved verbatim),
  `telegram_archive_intents.rs` (intent journal, 4 methods).
- `src/tests/` replaces the inline regression module: shared fixtures in
  `mod.rs` plus six subject groups; 178 suites total, unchanged, and the
  crash-window suite that re-executes itself now passes its fully qualified
  name.
- The stale `lib.rs` entry was removed from
  `scripts/architecture-exceptions.json`; `archive_recovery.rs` keeps its R2
  exception and is the only over-limit Storage source left.
- Module descriptions: `storage-connection.md`,
  `storage-telegram-credentials.md`, `storage-telegram-archive-intents.md`,
  `storage-tests.md` under `docs/architecture/modules/`.
- Validation: storage lib PASS 178/178; workflow lib 49/49; desktop lib 365
  passed / 13 ignored; **full serial workspace regression PASS, exit `0`, 852
  passed / 0 failed** (`/tmp/r2-workspace-20261108.log`); `cargo fmt --all --
  --check` and `git diff --check` PASS; docs audit PASS; architecture checker
  12/12 unit tests PASS.

### Phase R2 — archive-recovery test split landed; R2 COMPLETE

- `crates/xarchive-storage/src/archive_recovery.rs` 4795 → 1415 lines: its two
  inline test modules moved to `src/tests/archive_recovery_manifest.rs` (9
  suites) and `src/tests/archive_recovery.rs` (22 suites); production manifest,
  journal, SQL and transaction boundaries untouched.
- The 28 V2 publish / rename-recovery / D1 export suites were restored to
  `src/tests/archive_service.rs` after the first mechanical pass dropped them —
  the 178-suite total caught it, and the recovered set matches the pre-split
  test names exactly (0 missing, 0 extra).
- Both self-re-executing crash-window suites pass their fully qualified module
  path after the move.
- `scripts/architecture-exceptions.json` no longer lists
  `crates/xarchive-storage/src/lib.rs` or `archive_recovery.rs`: both are under
  the library limit now, so the exceptions were removed rather than left stale.
- Validation: storage lib PASS **178/178**; desktop lib PASS 365 / 13 ignored;
  `cargo fmt --all -- --check` and `git diff --check` PASS; architecture
  checker unit tests PASS 12/12.

### Phase R3 — Telegram contract/retry/delivery slices landed (partial)

- `crates/xarchive-telegram/src/lib.rs` 5962 → 4820 lines.
- New modules: `retry_policy.rs` (TG-04 classification and outbox decision),
  `contract.rs` (token, payloads, response, error, endpoint policy),
  `delivery.rs` (send state, records, idempotent send). `formatting.rs` and
  `projection.rs` from R1 unchanged.
- Validation: telegram PASS **54/54** with no duplicate test names, storage
  178/178, desktop 365 / 13 ignored, `cargo fmt --all -- --check` and
  `git diff --check` PASS.
- **Incident, recorded:** an `git checkout --` on `lib.rs` mid-batch reverted
  that file to HEAD. It was rebuilt from the saved spans plus the extracted
  modules, seven then-duplicated inline tests were removed, and the crate
  returned to exactly 54/54. No committed state, staging area or other file was
  touched.

### Next concrete action

> **Cursor moved 2026-11-08.** R2, R3 and **R4 are COMPLETE**. Every one of the 74
> commands owned by the `commands/` tree lives in one of **eleven** modules;
> `commands.rs` is a **73-line module root holding no `#[tauri::command]`** (4103
> lines at the start of R4). Modules: `telegram` 510/13, `records` 1097/7,
> `settings` 940/16, `extension` 345/5, `batches` 336/8, `archive` 282/8,
> `executor` 240/4, `app` 140/3, `jobs` 123/5, `sidecar` 119/2, `logs` 80/3.
> Registered IPC names are unchanged (**78** declarations — 74 in `commands/` plus
> 4 in `aria2.rs` — and **78** unique `generate_handler!` entries, none duplicated,
> none unregistered). The `commands.rs` entry was removed from
> `scripts/architecture-exceptions.json` because the file is a module root, not a
> cohesion debt, and no `rust-desktop` file exceeds the 4000-line limit. See the
> Plan's R2, R3 and R4 sections for inventory and per-slice evidence.

1. **R5 (in progress)** — `desktop/src-tauri/src/executor.rs` is **13,815 lines**
   (14,785 at the start of R5). Three slices have landed: `executor/contracts.rs`
   (311 lines, 13 pure data types), `executor/traits.rs` (419 lines, the four trait
   contracts plus their in-memory implementations) and `executor/containment.rs`
   (332 lines, Linux attempt-bound writer containment). All three re-export through
   the parent, so every `crate::executor::<Type>` path and reach is unchanged.
   **Correction resolved — slice 2a closed the traits gap.** The traits equivalence
   audit was re-run against the last committed pre-R5 source (`370b10eb`) instead of
   a local backup, across all traits, structs and impls, with visibility compared
   rather than normalized away, and with the audit's own exit code reaching the
   caller: **PASS**, one accepted difference (the `InMemoryJobPersistence` fields are
   now `pub(super)`). The re-export is unconditional with a local
   `#[allow(unused_imports)]`, because hiding the two in-memory types behind
   `#[cfg(test)]` would have narrowed a compatibility surface purely to silence an
   unused warning; the library keeps exactly its two pre-existing warnings.
   **Slice 3 containment** moved 317 token-identical lines, kept the seven helpers
   `pub(crate)` rather than widening them, and re-ran the delegated V1 matrix:
   **7/7 PASS** (V1-01/02a, V1-03, uncontained-publication refusal, crashed-writer
   drain, live descendant after owner SIGKILL, executor-shutdown join, V1-07
   replacement). Desktop lib **365 / 13 ignored**, Workflow 49, Supervisor 17 + 2.
   aria2 remains `NOT_RUN` (needs `TW2TG_TEST_ARIA2`; `aria2c` absent).
   **Use declaration-level spans, not line ranges** — the first contracts attempt used
   a 507-line contiguous region, swept unrelated items into the slice, and had to be
   reverted from backup. Remaining slices, in dependency order: factory → startup
   recovery → runtime/control → session. Preserve the
   ADR-015 order — admission → scopes → claim → execute → drain → authorize →
   finalize → terminal persistence → release. Do not introduce a generic event bus,
   dependency-injection framework, speculative abstraction or V2 enrollment as a
   by-product.
   **Revised responsibility split.** `handle_command`, `run_worker` and the in-memory
   `JobRecord` map form the queue/admission control plane, so they stay with
   runtime/control; `SessionExecutionBoundary` and `running_transitions` (a short
   transition table, not the 467-line function the earlier map claimed) belong to
   session. Do not move one state machine into the other for naming symmetry.
   **Delegated-run recipe, corrected.** `systemd-run --user --property=Delegate=yes`
   works here, but the transient unit needs explicit `--working-directory` and
   `--setenv=PATH`; without them it starts in `$HOME` with a minimal PATH and cannot
   find `Cargo.toml` or `cargo`. `user@1000.service` reports `Delegate=no` while its
   `app.slice` is user-writable and accepts child groups, so capability belongs to
   the transient unit, not to the user manager's own property. Also select tests by
   full module path (`executor::tests::…`), and do not pass `--ignored` for tests
   that are not marked ignored.
2. Then R6 (Sidecar responsibility review), R7 (integration and handoff).

**R5 must start by writing the responsibility boundary down before moving code.**
Because the file mixes admission, containment, writer recovery, persistence and
startup recovery, a slice boundary chosen by line count would break the ordering
guarantees above.

Architecture check on this tree reports **eight** `baseline-delta` findings and
exit code `1`: `crates/xarchive-storage/src/lib.rs` (−6259),
`crates/xarchive-storage/src/archive_recovery.rs` (−3698),
`crates/xarchive-telegram/src/lib.rs` (−3271),
`desktop/src-tauri/src/commands.rs` (−4030),
`desktop/src-tauri/src/lib.rs` (−16),
`desktop/src-tauri/src/production.rs` (+14),
`desktop/src-tauri/src/transport.rs` (+1), and
`sidecar/src/xarchive_downloader/extraction.py` (−429). The direct cause is that
those tracked files changed while the baseline still records their pre-refactor
line counts. A second, separate gap matters for review: the checker enumerates
`git ls-files`, so the extracted modules are **not scanned at all** while they
remain untracked. Treating "reseal the baseline" as the whole fix would therefore
hide the new modules rather than review them. Both conditions close in the
landing commit that tracks the modules and runs
`node scripts/check-architecture.mjs --write-baseline` once against that tracked
set. **This is a recorded, explained delta — not a PASS.**

Each batch must keep the public contract unchanged (or record the change with the
required cross-platform marker), re-run the affected V1 gates, and update the
reviewed architecture baseline deliberately rather than automatically.

**Landing reminder:** the commit that first tracks the architecture checker must
also run `node scripts/check-architecture.mjs --write-baseline` once, so the
baseline matches the tracked file set in the same commit.

**Evidence path migration (2026-11-08).** The `/tmp` paths cited throughout this
file and the validation ledger name the location where each result was produced.
Those files are no longer at `/tmp`: `tw2tg-*`, `xarchive-*` and the refactoring
logs were moved into the project tree for preservation, and expired build caches
plus historical test residue were removed with the user's authorization. The
refactoring evidence logs now live under
`.tw2tg-tmp/agent-scratch/build-logs/` (including
`r2-workspace-20261108.log`, `r1-workspace-serial.log`,
`current-workspace-20261108.log` and `p6-workspace-serial.log`); migration
scripts, moved source spans and test-name sets live in the sibling
`migration-scripts/`, `source-spans/` and `test-name-sets/` directories. Some
older `/tmp/tw2tg-*` and `/tmp/tw2tg-v1-*` logs were already absent before that
move and were never re-inspected. Historical records keep their original wording;
the paths above are the retrieval locations, and an absent file means the result
cannot be re-verified rather than that it was falsified.



## Active execution cursor — 2026-11-01 InternalV1 completion gates

### Act resumption — authoritative reconciliation, 2026-11-01

This is the active cursor. Later bullets in this section supersede earlier
historical snapshots below; consult the validation ledger for retained history.

- This entry supersedes conflicting earlier statements in this cursor about
  current approval, cgroup capability and whether the current fixture was run.
  The user approved continuing the plan in Act mode; this did not separately
  approve the unresolved recovery drain-evidence minting boundary or authorize
  cgroup operations. Option B remains approved; recovery implementation remains
  blocked only on that narrower decision. aria2 remains user-deferred/NOT_RUN.
- Rechecked source state: branch
  `cross-platform/automatic-pairing-reconcile-20261002`, HEAD
  `1baefa345053204e0eb252213fdcdf4544494277`, local upstream ref matches (no
  fetch performed). Nine tracked paths are modified and two plan/proposal docs
  are untracked. Preserve all existing changes, including the current edits in
  `writer_lifecycle.rs`, `archive.rs`, `executor.rs`, architecture docs, this
  handoff and the Windows queue. Current cross-platform owner is Linux; no
  formal commit/handoff exists for these working-tree edits.
- Runtime capability observed: Linux x86_64 WSL2, `/proc/self/cgroup` is
  `0::/non-systemd`, `systemd-run` is installed and the user systemd manager
  reports `running`. This does not prove or authorize fixture containment.
  Earlier `test -w` output was misread: exit status 1 means not writable.
  A delegated unit launch alone is not evidence that the exact parent supports
  the required create/drain/remove operations. No probe, fixture or cgroup
  operation was run in this Act resumption.
- The positive Sidecar target remains
  `executor::tests::production_runner_finalizes_internal_v1_archive_after_registered_writer_drain`
  (`#[ignore]`, explicitly delegated disposable cgroup prerequisite):
  `NOT_RUN`, awaiting explicit bounded delegation authorization or an approved
  delegated environment. The fixture's `/tmp` root and its delegated cgroup
  are separate cleanup/authorization boundaries. Do not operate on
  `/sys/fs/cgroup/non-systemd` or another unapproved parent.
- V1-02c/d source-reachability audit remains valid: no legitimate current
  permit-bearing mismatch constructor path was identified; retain reachable
  session/finalizer/Storage fences and do not create an authorization bypass.
  This does not close V1-02 or the Sidecar phase. Production recovery,
  PREPARED/COMMITTED integration and dependent failure injection remain blocked
  pending the distinct drain-evidence decision.
- This continuation ran independent checks on the same dirty source: Workflow
  library tests PASS 41/41; Storage library tests PASS 172/172; Sidecar Python
  tests PASS 101/101; Sidecar supervisor library tests PASS 17/17; Workflow
  coordination subset PASS 8/8. These validate their respective component
  scopes only, not the Desktop production Sidecar fixture, V1-02 completion,
  recovery integration, or Windows behavior.
- The exact pending-finalizer targeted test was attempted:
  `timeout 180s cargo test -p xarchive-desktop --lib archive::completion_tests::pending_finalizer_cancel_and_incomplete_drain_keep_owner_and_create_no_journal -- --exact --nocapture --test-threads=1`
  failed before test execution (exit 101) because the pre-existing dirty
  `writer_lifecycle.rs` narrows `WriterRegistration::register_linux` from
  `pub` at HEAD to `pub(crate)`, while `desktop/src-tauri/src/executor.rs`
  calls it cross-crate (`E0624`). No source code was changed to mask this
  integration/build error; restore or approve the API boundary before rerunning.
  The prior HEAD-bound targeted PASS does not validate this current dirty source.
- No cgroup probe, production fixture, commit or push was run. The two explicit
  decisions remain outstanding: (1) authorize a bounded disposable delegated
  service probe/fixture or provide an approved delegation; (2) approve the
  recommended controlled-adapter drain-evidence boundary. Next executable work
  is to resolve the dirty-source API/build mismatch without overriding user
  changes, then resume plan-ordered non-cgroup Linux gates. If no permitted
  independent path remains, stop for the pending user decisions. Windows-native
  implementation/validation remains Windows Owner work.

### User scope and recovery decision — 2026-11-01

- User explicitly approved the remaining plan, approved Recovery Option B as
  recorded in `docs/architecture/internal-v1-recovery-authority-proposal.md`,
  deferred aria2-specific tasks for this phase, and prioritized Sidecar-scoped
  V1 completion followed by modular refactoring. This is approval to implement
  the stated shared recovery contract; it is not verification evidence.
- aria2 acceptance remains applicable but `NOT_RUN` by user-directed deferral;
  it is neither PASS nor NOT_APPLICABLE. Do not claim all-backend InternalV1
  completion. Windows-native validation remains Windows Owner work (Linux startup_recovery tests now PASS 9/9, Windows validation pending).
- Documentation Gate began against branch
  `cross-platform/automatic-pairing-reconcile-20261002`, HEAD
  `1baefa345053204e0eb252213fdcdf4544494277`; 10 tracked modifications and 2
  untracked paths were present at entry. This batch subsequently added the
  decision/plan documents; preserve all entry and new edits. The retained
  `desktop/src-tauri/job-1.lock` is currently absent; do not recreate it or
  infer why it disappeared. No new fixture/test cleanup scope is assumed safe
  until its exact derived lock paths are verified.
- This handoff is being updated in place; no tests, containment operations,
  aria2 provisioning, commit, or push have yet been performed in this Act
  batch. Documentation audit and Workflow checks are reported later in this
  cursor; no Sidecar fixture or recovery integration has been executed.
- Historical follow-up source audit found one narrower then-unresolved shared
  authority boundary:
  Option B requires an unforgeable proof of platform writer-domain drain, but
  the approved contract does not identify which layer may mint that proof.
  Desktop-created proof risks being a caller assertion; moving cgroup operations
  into shared Workflow violates platform ownership. No production recovery API
  has been added. PREPARED replay, COMMITTED terminal convergence and dependent
  failure injection were blocked at this historical checkpoint pending approval
  of a platform-neutral, adapter-returned, identity/role-bound drain evidence
  type. The user approved that boundary on 2026-11-02; see the active cursor.
  Continue independent Sidecar work; do not claim this closes recovery or the
  phase.
- Workflow recovery-session/proof prototype code was removed after the audit
  showed its constructor could not itself prove an actual platform drain.
  No production recovery/session/permit API remains from that experiment.
  Current source after removal passed `cargo check -p xarchive-workflow --lib`
  and `cargo test -p xarchive-workflow --lib` (41/41); both had existing/new
  dead-code warnings on the dirty baseline. `rustfmt --check` is not clean for
  pre-existing dirty lifecycle/containment formatting and was not applied;
  docs audit and the current diff check pass. These results do not validate V1
  recovery or Sidecar production acceptance.
- This batch edited the temporary recovery sketch only in
  `execution.rs`, `writer_lifecycle.rs`, `linux_containment.rs`, and
  `lib.rs`, then removed that prototype because its drain assertion authority
  was unresolved. The remaining dirty differences in those Workflow files are
  pre-existing lifecycle/containment edits, not an implementation of recovery
  authorization. All other dirty product edits remain preserved. No Sidecar
  production test, cgroup operation, test cleanup, commit, or push was run.

### Act resumption and documentation gate — 2026-11-01

- Superseded by the current scope decision above: subsequent user direction
  explicitly approved Option B and the remaining plan, deferred aria2-specific
  work for this phase, and requested Sidecar-scoped V1 completion before
  refactoring. References below to recovery being unapproved or aria2 absence
  blocking the Sidecar path are historical snapshots, not current decisions.

- Act resumed on branch `cross-platform/automatic-pairing-reconcile-20261002`,
  HEAD and local upstream `1baefa345053204e0eb252213fdcdf4544494277`. The current
  tree has 10 modified tracked files and 2 untracked paths; preserve all of them.
  No fetch, product edit, test, commit, or push was performed in this resumption.
  The current cursor and plan already contain the InternalV1 continuation and
  the then-unresolved V1-02c/d work. The prior commit-context summary is not a license
  to replace the live cursor or duplicate the plan. The later 2026-11-01 and
  2026-11-02 approvals supersede this checkpoint's “Recovery remains Proposed”
  and “switching to Act mode is not approval” statements; implementation remains
  outstanding.
- Lock-path reconciliation: the retained
  `desktop/src-tauri/job-1.lock` is empty, inode 36047. The recorded uncontained
  refusal test uses a temporary DB under
  `/tmp/xarchive-executor-runner-v1-uncontained-<pid>-<nanos>/config/`; its
  coordinator lock derives beneath that temporary DB root and is distinct from
  the retained lock. Preserve both; do not unlink or redirect either lock as a
  workaround. This establishes isolation for that specific refusal test only,
  not for a different production fixture.
- Current environment probe: Linux x86_64 WSL2, cgroup membership
  `0::/non-systemd`, `systemd-run` present, `aria2c` absent from PATH. A
  `Delegate=yes` scope launch is not proof of the exact production containment
  create/launch/drain/remove gate. No cgroup operation or production fixture was
  attempted in this resumption.
- The retained lock was present at the start of this resumption (inode 36047,
  empty). A final read-only check found `desktop/src-tauri/job-1.lock` absent
  and no longer listed by Git. This agent issued no deletion command; the time
  and cause of disappearance are unknown. Do not recreate the file or infer an
  owner; investigate the environment/workspace event before any future test
  relying on that retained artifact.
- P0 reconciliation found the existing plan already distinguishes independent
  Linux work from recovery-gated V1-03/V1-04, and the current handoff already
  records the V1-02c/d boundary limitation. Therefore no plan or status rewrite
  was needed. The Windows queue contains older snapshots that say `aria2c` is
  absent; retain them as dated evidence, not current tool discovery. The current
  local probe still found no `aria2c`; historical actual-tool evidence elsewhere
  remains revision-bound and does not establish current artifact availability.
- Next safe step is to complete the bounded V1-02c/d source/test audit and
  pursue independent Linux work only where the exact fixture path and side
  effects are proven. Recovery API/replay and dependent failure injection stay
  gated on explicit contract approval. Windows-native validation remains with
  the Windows Owner. No full suite or Windows validation is claimed.

- **V1-02 boundary audit and exact refusal rerun — 2026-11-01:** Re-listed
  Desktop tests; the exact uncontained production refusal filter selected one
  test. Ran
  `timeout 180s cargo test -p xarchive-desktop --lib executor::tests::production_runner_rejects_uncontained_internal_v1_writer_before_publish -- --exact --nocapture`
  — 1 passed, 0 failed, 0 ignored, 363 filtered, exit 0. Captured output:
  `/tmp/tw2tg-v1-02a-act-20261101.log`. The source was
  `desktop/src-tauri/src/executor.rs` SHA-256
  `8adf77ca9fcfc82a0d8ef28de0fdf93c5528eecffabe7371499a26443bf44263`;
  branch/HEAD remain `cross-platform/automatic-pairing-reconcile-20261002` /
  `1baefa345053204e0eb252213fdcdf4544494277`, with the existing dirty tree.
  The test uses an isolated `/tmp` database and no configured containment; it
  verifies refusal, no recovery journal and no final archive. It is V1-02a
  evidence only, not positive publication or V1-02b/c/d acceptance. After the
  run the retained `desktop/src-tauri/job-1.lock` remained inode 36047, size 0;
  no matching temporary test root remained.
- Source-boundary finding: `PublicationPermit` fields and constructor are
  private; only `PublicationOwner::authorize(session)` constructs it, borrowing
  that same session's attempt and destination. `PendingArchivePublication`
  checks its identity/destination against the live session before authorization;
  Storage checks the consumed permit against the durable attempt and normalized
  request destination. The existing pending-finalizer negative test instead
  supplies a fixture `ClaimOutcome::Claimed(attempt 2)` and exits at the earlier
  pending/session identity check; it does not prove a production durable-claim
  mismatch or Storage permit mismatch. No legitimate path to a mismatched
  permit was found in this audit. Do not forge one or add a public constructor.
  V1-02c/d remain open pending proof of reachable identity/destination tampering
  and their no-journal/no-publication consequences; separately verify Storage's
  durable-attempt fence without overstating it as permit mismatch evidence.
- P1 fixture readiness remains NOT_RUN: the existing production transfer helper
  requires a real aria2 executable and registered Linux containment; local PATH
  has no `aria2c`, and this resumption did not verify delegated child
  create/launch/drain/remove. Do not run the ignored success/replacement fixtures
  until those exact prerequisites and derived lock paths are established.
  `node scripts/docs-audit.mjs` PASS (112 Markdown files); `git diff --check`
  PASS. Full regression and Windows validation were not run.
- **Pending-finalizer negative boundary rerun — 2026-11-01:** Before execution,
  the retained `desktop/src-tauri/job-1.lock` was confirmed inode 36047, size 0.
  Ran
  `timeout 180s cargo test -p xarchive-desktop --lib archive::completion_tests::pending_finalizer_cancel_and_incomplete_drain_keep_owner_and_create_no_journal -- --exact --nocapture`
  — 1 passed, 0 failed, 0 ignored, 363 filtered, exit 0. Captured output:
  `/tmp/tw2tg-v1-02-finalizer-act-20261101.log`. This single test iterates the
  cancellation, incomplete-drain, and fixture-supplied mismatched-claim cases;
  all assert no journal and no final destination. The mismatch exits at the
  pending/session identity check and is not durable production-claim or
  permit-bearing mismatch evidence. The retained lock remained inode 36047,
  size 0. Existing archive unused-import/dead-code warnings remain. Documentation
  audit and diff check passed; no product code changed.

### Continuation reconciliation — 2026-11-01 (current workspace)

- **Resumed independent validation — 2026-11-01:** Rechecked branch
  `cross-platform/automatic-pairing-reconcile-20261002`, HEAD/upstream
  `1baefa345053204e0eb252213fdcdf4544494277`, and preserved the existing dirty
  tree. `temporary_database_path("runner-v1-uncontained")` places the database
  under `/tmp/xarchive-executor-runner-v1-uncontained-<pid>-<nanos>/config/`;
  `ProductionCoordinator::open` derives its lock directory as that DB parent's
  `locks/`, and the Job lock is
  `runner-v1-uncontained-job.lock`. This is not the retained
  `desktop/src-tauri/job-1.lock` (still empty, inode 36047, empty-file SHA-256
  `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855`). The
  production refusal test uses no configured containment, so it does not need
  the delegated-parent probe; exact rerun
  `timeout 180s cargo test -p xarchive-desktop --lib executor::tests::production_runner_rejects_uncontained_internal_v1_writer_before_publish -- --exact`
  PASS 1/1, exit 0 (363 filtered out). Separately,
  `timeout 180s cargo test -p xarchive-desktop --lib archive::completion_tests::pending_finalizer_cancel_and_incomplete_drain_keep_owner_and_create_no_journal -- --exact`
  PASS 1/1 (363 filtered out), and
  `timeout 180s cargo test -p xarchive-workflow --lib writer_lifecycle`
  PASS 5/5 (36 filtered out), plus
  `timeout 180s cargo test -p xarchive-workflow --lib execution::unix_tests`
  PASS 7/7 (34 filtered out). A first Workflow command with `--exact` on the
  module path selected 0 tests; it is not counted, and the corrected module run
  above is the evidence. Likewise, the guessed Desktop path
  `archive::tests::...` selected 0 tests; `--list` established the actual
  `archive::completion_tests::...` path, which was then run and passed. These
  component/session checks do not close V1-02b/c/d or production success.
  The production-path V1-02c/d question remains: pending-finalizer identity
  rejection precedes permit authorization, while destination-mismatch permit
  coverage is not established. The exact delegated-parent create/drain/remove
  prerequisite is still unverified; `systemd-run` availability is not a pass.
  No source implementation changed and no delegated production fixture, aria2,
  Windows, or full suite was run. Targeted test build retains existing archive
  unused-import/dead-code warnings. Next: continue V1-02c/d source/test audit
  without treating component tests as production acceptance, then pursue the
  next plan-ordered independent Linux gate; retain V1-03/V1-04 behind explicit
  recovery-authority approval and integration.

- **Continuation audit and fixture-readiness check — 2026-11-01:** Reconciled
  the cursor against the current source without modifying product code. Git is
  still on branch `cross-platform/automatic-pairing-reconcile-20261002`,
  HEAD/upstream `1baefa345053204e0eb252213fdcdf4544494277`; 9 tracked paths and
  2 untracked plan/proposal documents are dirty. The historical
  `desktop/src-tauri/job-1.lock` recorded in earlier cursor entries is now
  absent; no test was run to cause or investigate that state. Do not recreate
  it or infer why it disappeared.
  Source audit confirms V1-02c/d permit-bearing mismatches are not reachable
  through the present legitimate constructor path: `PublicationOwner::authorize`
  verifies owner/session identity and constructs a permit borrowing that same
  session's attempt and destination; `PendingArchivePublication::finalize`
  checks its attempt and archive path against the session before authorization;
  Storage independently checks permit attempt/destination against the durable
  request. Preserve those reachable fences and fail-closed tests; do not forge a
  permit. Record V1-02c/d as reachability-audited rather than claiming tests of
  an impossible permit mismatch. This source audit does not close the broader
  V1-02 gate.
  The next plan-ordered positive Sidecar fixture is
  `executor::tests::production_runner_finalizes_internal_v1_archive_after_registered_writer_drain`.
  It is ignored and requires an explicitly delegated cgroup. Its code derives a
  fresh uniquely named `/tmp/xarchive-executor-runner-v1-finalize-<pid>-<nanos>`
  root, writes only its descriptor/launcher/database/archive/staging beneath
  that root, and removes that root at the end; it does not target the historical
  lock path. However, it also creates/drains/removes a recorded writer cgroup
  beneath the process's configured delegated parent. Current environment is
  Linux x86_64 WSL2 with `systemd-run` present; that alone does not establish the
  exact delegated-parent operations. The cgroup prerequisite and ignored
  fixture therefore remain NOT_RUN; no cgroup was touched. The aria2 test
  remains deferred/NOT_RUN, and Windows checks remain Windows Owner work.
  Earlier command capture failed for some batched commands, so no result from
  those invocations is counted. Independently observed: docs audit PASS,
  `git diff --check` PASS, Workflow check PASS and Workflow tests PASS 41/41;
  those checks do not establish production Sidecar acceptance. Next action:
  obtain/confirm authorized delegated-parent fixture capability, then run the
  exact isolated Sidecar production fixture only after that prerequisite passes;
  continue other permitted independent Linux gates meanwhile.

- **Baseline recheck — 2026-11-01 (prior test snapshot):** Rechecked branch
  `cross-platform/automatic-pairing-reconcile-20261002`, HEAD/upstream
  `1baefa345053204e0eb252213fdcdf4544494277`, and all current files. The prior
  V1-02a exact test and two stale-terminal tests were present at that source;
  V1-02a was rerun in this continuation and passed 1/1 (exit 0, 363 filtered
  out). The other two exact regressions were also rerun and passed 1/1 each.
  No completion logs were found under `/tmp`; the current invocation output and
  pre-test source hash are the evidence for these results.
  The V1-02a run created an empty, untracked
  `desktop/src-tauri/job-1.lock` (mtime 2026-11-01 15:01:31 +0800), consistent
  with the test's production startup lock behavior. It remains preserved. The
  Linux/Unix lock adapter uses an advisory lock associated with the opened file
  description and requires retaining the path. `stat` confirms an empty regular
  file owned by the current user; SHA-256 is the empty-file digest
  `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855`, filesystem
  identity `2096:36047`. `lslocks` found no matching active lock and no Cargo/test
  process was observed. Do not unlink it: existence alone is not an active owner,
  but unlink/recreate can split lock identity.
  At this recheck, 12 tracked files and 3 paths were dirty/untracked; the exact
  current inventory appears in the status block below. No source edits were made
  by this documentation continuation. The proposal remains unapproved, so
  PREPARED recovery and its dependent DB-failure seam were decision-required at
  this historical checkpoint; the evidence-boundary approval followed on
  2026-11-02 and implementation remains outstanding.
  This does not block independent Linux work. V1-02b/c/d still need production
  evidence. User systemd is running; `aria2c` is absent. Windows checks remain
  with the Windows Owner; V2 remains fail-closed and R0–R7 unstarted. No full
  product suite was run.

- **Current-source independent regression batch — 2026-11-01:** Re-ran
  `executor::tests::production_runner_rejects_uncontained_internal_v1_writer_before_publish`
  using
  `timeout 180s cargo test -p xarchive-desktop --lib executor::tests::production_runner_rejects_uncontained_internal_v1_writer_before_publish -- --exact`;
  PASS 1/1, exit 0 (363 filtered out). The tested
  `/home/shiraishi/VSCode Workspace/Tw2Tg/desktop/src-tauri/src/executor.rs`
  SHA-256 is `8adf77ca9fcfc82a0d8ef28de0fdf93c5528eecffabe7371499a26443bf44263`,
  matching the prior recorded source. Also ran
  `executor::session_boundary_tests::complete_terminal_for_attempt_rejects_stale_attempt`
  and
  `executor::session_boundary_tests::stale_attempt_success_records_no_completion_event_or_final_state`
  with exact filters; each PASS 1/1, exit 0. These confirm the uncontained
  production refusal and terminal stale-attempt fences only; they do not close
  V1-02b/c/d, permit mismatch, positive publication, or PREPARED recovery. The
  Desktop test build emitted the existing unused-import/dead-code warnings in
  `archive.rs`. Continue with the unresolved recovery approval gate; do not
  infer broader acceptance from these targeted regressions.

- **Continuation classification correction — 2026-11-01:** Corrected the active
  cursor to distinguish the recovery approval dependency from independently
  executable Linux work. Source inspection confirms the current InternalV1
  startup branch calls `ArchiveService::recover_internal_archive` without the
  proposed `PreparedRecoveryPermit`; the proposal is still Proposed, and the
  user instruction to continue in Act mode does not approve that API. Current
  code also probes delegated containment by creating, draining, and removing an
  exclusive child group under the configured delegated parent. A read-only
  failure at the cgroup root is not equivalent evidence that these child
  operations fail. Do not treat delegated production acceptance as available
  until the exact authorized fixture succeeds. A prior `Delegate=yes` scope
  launch is distinct from the production probe under
  `/sys/fs/cgroup/non-systemd`; neither should be overgeneralized. The fixed-path
  `job-1.lock` is retained. Its relation to the lock path derived from the test's
  temporary DB has not been inspected, so no integration test was run; existence
  alone is not a blocker. Fixture preparation and tests proven not to open
  `ProductionCoordinator` remain independent candidates.

- **Documentation Gate — 2026-11-01:** Reconciled the InternalV1 plan,
  recovery proposal/decision index, implementation status, Desktop summary and
  Windows queue against inspected source. The proposal remains Proposed; Act-mode
  continuation did not approve a production recovery API. Corrected lock-file and
  cgroup capability classifications: retain the lock path, and verify exact
  delegated-parent operations rather than infer child capability from root
  permissions. Existing source edits and the lock were preserved. Documentation
  `node scripts/docs-audit.mjs` PASS (112 tracked Markdown files; zero dead
  relative links, unlinked docs or stale branch links); `git diff --check` PASS
  (exit 0) after final alignment edits. This closes only the Documentation Gate,
  not the InternalV1 product acceptance gates. No product tests ran in this
  documentation batch. P1 next step: prepare the deterministic Sidecar-compatible
  fixture, then establish its exact lock-path and delegated-parent prerequisites.
  Recovery remains gated pending explicit contract approval; its dependent
  recovery/DB-failure acceptance is decision-required. The contained production
  runner test was NOT_RUN in this continuation.

- **Resume verification — 2026-11-01:** Rechecked the actual working tree at
  branch `cross-platform/automatic-pairing-reconcile-20261002`, HEAD/upstream
  `1baefa345053204e0eb252213fdcdf4544494277`. There are 12 modified tracked
  files and 3 untracked paths (the preserved lock plus the completion plan and
  recovery-authority proposal); all prior edits were preserved. No commit or push. The proposal
  remains `Proposed` and asks for specific approval; the user's instruction to
  continue the existing goal is not approval of that shared recovery contract.
  No production source is changed in this continuation; existing dirty source
  files remain untouched.
  Re-probed an authorized disposable user scope on Linux x86_64 WSL2: user
  systemd is running; `Delegate=yes` scope `run-p4587-i4927.service`, invocation
  `06ca0ae0428f4665ab5a78bf9f9e81e0`, launched and exited 0. Its cgroup path is
  `/user.slice/user-1000.slice/user@1000.service/app.slice/run-p4587-i4927.service`;
  `cpu` and `memory` are visible in the scope controller list, while checking
  `cgroup.procs` at `/sys/fs/cgroup` reports not writable. This proves only that
  a disposable delegated scope can start; the previous proposal's stronger
  statement that a production fixture route is AVAILABLE is unverified and is
  corrected here. Do not mark B5 production acceptance unblocked until the
  exact registered-writer fixture proves its required controllers and
  containment operations. `aria2c` remains absent from PATH and checked common
  locations; no artifact identity/source was found, and provisioning remains
  unauthorized. No product tests were run in this continuation.
  Reconciled the active cursor with the plan: the next task is still the
  specific recovery-authority approval decision, then runner-owned PREPARED
  replay before the post-file-commit DB failure seam. V1-02a remains the only
  recorded production refusal subtarget; V1-02b/c/d, V1-03/V1-04, active-writer
  replacement, aria2 and Windows acceptance remain open or NOT_RUN as
  applicable. R0–R7 remain unstarted. Independent product work is not advanced
  because the plan orders V1-03/V1-04 behind the undecided recovery contract;
  no unrelated or replacement test-only batch is substituted.

- **Documentation alignment / next task — 2026-11-01:** The
  [InternalV1 completion plan](../development/internal-v1-completion-and-refactor-plan.md)
  now places concrete recovery-authority approval and runner-owned integration
  before post-commit failure injection. Next deliver the proposal comparing a
  controlled recovery session with an explicit derived Storage recovery
  capability, including signatures, ownership, errors, tests and the specific
  approval request (`CROSS_PLATFORM_CHANGE_REQUIRED`). Neither option is approved
  by this documentation update. In parallel, inspect authorized delegated-cgroup
  channels and supported aria2 prerequisites; no privilege/delegation changes or
  dependency installation are authorized here. V1-02a has recorded uncontained
  production-refusal evidence only; the remaining V1-02 subtargets stay separate.
  Desktop fmt remains recorded FAIL until rechecked successfully; inspect
  `/tmp/tw2tg-desktop-fmt-20261101.log` without formatting unrelated dirty code.
  Workflow log content confirms 41 passed with exit record 0, but the `20261103`
  filename does not verify an execution date relative to 2026-11-01; reconcile
  dates independently and preserve the historical filenames. This update reruns
  no product tests. InternalV1 is incomplete and R0–R7 remain unstarted.

- **Recovery-authority proposal and capability snapshot — 2026-11-01:** Added
  [`internal-v1-recovery-authority-proposal.md`](../architecture/internal-v1-recovery-authority-proposal.md)
  and indexed it from `docs/architecture/decisions.md` and
  `docs/architecture/repository-map.md`. This is a proposal marked
  `CROSS_PLATFORM_CHANGE_REQUIRED`, not an accepted ADR or production API.
  Current-source chain review confirms PREPARED replay must use the immutable
  manifest's existing attempt, acquire runner admission and Job/destination
  scopes, validate the journal under those scopes, drain the recorded writer
  domains, replay in Storage, then persist terminal state with the same attempt
  fence. A new claim changes the identity; an empty PublicationOwner does not
  represent old-process writer domains; a fabricated PublicationPermit violates
  the live-session/owner/drain contract. No specific approval for this recovery
  contract was found in the inspected conversation/repository records. No
  production API or failure-injection hook was added.
  Environment detection on this Linux x86_64 WSL2 host found a working user
  systemd manager. An authorized disposable `Delegate=yes` scope launched
  successfully as `run-p189702-i190683.service` (invocation
  `31cfee92bee949fdbcf65556eb6472e3`, exit 0), with path
  `/user.slice/user-1000.slice/user@1000.service/app.slice/run-p189702-i190683.service`
  and controllers `cpu memory pids`. This proves disposable scope startup only;
  it does not prove the production fixture can perform required containment
  operations or pass writer drain/publication. The current re-probe and
  corrected capability state are recorded above. `aria2c` was absent from PATH and checked
  common Linux/Windows locations; expected supported artifact is documented as
  official aria2 1.37.0, but no local artifact identity was found. Do not install
  or provision without authorization; aria2 acceptance remains NOT_RUN. The
  proposal records fixture barriers, timeout/cleanup requirements and source
  identity binding. Next action is the explicit four-part contract approval
  requested in that proposal; after approval, implement runner-owned PREPARED
  recovery before the post-file-commit DB failure seam. Keep production V2
  fail-closed and R0–R7 unstarted.

- Rechecked branch `cross-platform/automatic-pairing-reconcile-20261002`, HEAD
  and upstream `1baefa345053204e0eb252213fdcdf4544494277`. The current dirty
  inventory was 11 modified tracked files and one untracked plan file
  (`docs/development/internal-v1-completion-and-refactor-plan.md`); preserve all
  existing edits. No commit or push is authorized or performed.
- Current-source validation: B5 lifecycle component test PASS 1/1 and full
  Workflow library suite PASS 41/41, exit 0
  (`/tmp/tw2tg-workflow-final-20261103.log` and `.exit`). Also
  `cargo fmt --check -p xarchive-workflow`, `git diff --check`, and
  `node scripts/docs-audit.mjs` pass. The new assertion verifies `authorize`
  remains `IncompleteDrain` after the independent adapter's drain notification
  and confirms the production writer-role map remains empty. This is component
  lifecycle evidence only; it does not pass B5 production acceptance.
- **Remaining dependency matrix:**
  - InternalV1 V1-03/V1-04 production replay: decision-required until the
    recovery-authority contract is explicitly approved. Then route PREPARED
    replay through runner admission, both live scopes, original attempt identity
    and drained registered writer domains before adding the production-path
    post-directory-commit DB failure seam.
  - B5 active registered-writer executor replacement: BLOCKED on an approved
    disposable delegated cgroup plus production registration and deterministic
    pause while the registered writer is live. Current Linux x86_64 WSL2 cannot
    write `/sys/fs/cgroup/cgroup.subtree_control`.
  - Supported-backend aria2 drain/retry: NOT_RUN; `aria2c` is absent. Do not
    substitute another backend for this acceptance.
  - Windows-native filesystem/process/GUI/packaging: Windows Owner work; retain
    in the existing queue for formal Git handoff.
- Remaining production tasks have distinct blockers: PREPARED recovery and the
  post-commit failure seam require explicit resolution of the recovery-authority
  contract; registered-writer executor replacement requires an approved
  disposable delegated cgroup that is unavailable in this WSL2 session; aria2
  acceptance requires the supported executable and fixture. No equivalent
  substitute is valid. Continue each path when its own prerequisite is met, and
  keep Windows-native checks with the Windows Owner. Do not start R0–R7 before
  all applicable InternalV1 gates pass.
- **Resumption module validation (2026-10-31, source remains dirty at base HEAD):**
  `timeout 180s cargo test -p xarchive-storage --lib` PASS 172/172;
  `timeout 120s cargo test -p xarchive-workflow --lib` PASS 40/40;
  `timeout 180s cargo test -p xarchive-desktop --lib archive::completion_tests::
  -- --test-threads=1` PASS 7/7; exact
  `executor::tests::session_execution_error_preserves_prepared_job_for_startup_replay`
  PASS 1/1; `timeout 180s cargo check -p xarchive-desktop --lib` PASS. Desktop
  lib/test builds emit pre-existing unused-import/dead-code warnings in
  `archive.rs` (these imports are used only under test); a warning cleanup was
  explored and reverted to avoid unrelated scope. The broader executor module
  command returned FAIL (82 passed, 2 failed, 8 ignored):
  `recover_commits_persisted_mixes_actions_and_preserves_each_job_event_order`
  rejects inconsistent fixture state/recovery facts; and
  `storage_recovery_persists_mixed_actions_and_event_order_without_cross_job_pollution`
  attempts the invalid direct `QUEUED -> COMPLETE` transition. These failures
  are in generic commit-recovery fixtures, not the changed archive path; do not
  rewrite their assertions within the current lifecycle batch. Exit evidence
  was captured inline by the completed Cargo commands. Review the two fixture
  failures as an independent test-maintenance item before final suite selection.
- **Current repeated diff review:** only the pre-existing dirty desktop archive
  attempt-mismatch fixture change is present in `desktop/src-tauri/src/archive.rs`;
  no executor or Storage source change was made. Earlier exploratory Storage
  changes were restored to HEAD. Continue from the runner-owned recovery
  lifecycle design (`CROSS_PLATFORM_CHANGE_REQUIRED`), then separately build the
  active registered-writer replacement fixture; do not call this goal complete.
- **Current continuation verification — 2026-10-31:** exact Storage recovery
  test PASS 1/1, exact InMemory mixed recovery test PASS 1/1, executor module
  tests PASS 84/84 with 8 ignored, and `cargo check -p xarchive-desktop --lib`
  PASS (pre-existing `archive.rs` warnings). Linux capability probe: `systemd-run`
  exists and a delegated user scope can be started, but cgroup v2 root
  `cgroup.subtree_control` is not writable; `aria2c` is absent. No privileged
  runner acceptance was executed. The failed intermediate module runs are
  historical evidence; the latest complete module run passed before final diff
  inspection. Keep final source and diff reconciliation as the next step.
- **Latest continuation reconciliation — 2026-11-02:** Rechecked the live tree
  at HEAD/upstream `1baefa345053204e0eb252213fdcdf4544494277` on
  `cross-platform/automatic-pairing-reconcile-20261002`; 11 tracked files are
  modified and one untracked completion/refactor plan is present. `git diff
  --check` passes. The prior executor fixture corrections are present in
  `desktop/src-tauri/src/executor.rs`; against this exact dirty source, both
  mixed-recovery exact tests pass 1/1, `executor::tests` passes 84/84 with 8
  ignored, and `cargo check -p xarchive-desktop --lib` passes (pre-existing
  `archive.rs` unused/dead-code warnings). Logs:
  `/tmp/tw2tg-verified-storage-target-20261031.log`,
  `/tmp/tw2tg-verified-inmemory-target-20261031.log`,
  `/tmp/tw2tg-verified-executor-module-20261031.log`, and
  `/tmp/tw2tg-verified-desktop-check-20261031.log`, with explicit exit-0
  records in matching `.exit` files. `node scripts/docs-audit.mjs` PASS exit 0;
  log `/tmp/tw2tg-docs-audit-20261031.log`.
  These are test-fixture/module/build checks, not V1-03/V1-04 production replay
  acceptance. Source audit confirms `recover_internal_archive_attempt` requires
  caller-established live session/writer drain; its current startup caller uses
  `recover_internal_archive` outside a session and persists terminal completion
  separately. Existing `recover_v2_on_runner` demonstrates runner admission and
  original journal attempt binding, but `PublicationOwner` authorization is
  tied to session and complete registered writer-role drainage, so V1 must not
  reuse that as a shortcut or forge an empty owner. Current environment is Linux
  x86_64 under WSL2-like cgroup-v2 host; `systemd-run` exists, root
  `cgroup.subtree_control` is not writable, and `aria2c` is absent. Production
  delegated acceptance and real aria2 acceptance remain NOT_RUN; Windows checks
  remain Windows Owner work.
- **Verified design constraint / next cursor:** the PREPARED path cannot safely
  be admitted through the generic `SessionExecutionBoundary::execute_session`
  because that path claims/starts execution and creates a fresh writer owner.
  Recovery instead must bind the immutable manifest attempt under the already
  held Job+destination scopes, construct a non-forgeable recovery session for
  that existing attempt, drain the recorded writer domains, and retain the
  session through Storage replay and attempt-fenced terminal persistence, while
  preserving legacy dispatch and fail-closed V2 behavior. Storage's recovery
  API accepts no PublicationPermit today and its documentation says the caller
  establishes authorization; do not invent a post-hoc empty
  `PublicationOwner`/permit for already-published files. Review whether the
  recovery session itself is the intended authorization contract or whether a
  narrowly scoped recovery-authority API is required before implementation.
  This remains `CROSS_PLATFORM_CHANGE_REQUIRED`; implement and test the narrow
  shared recovery operation before adding the failure seam.
  After two consecutive diagnostic/test-only batches, this continuation
  reassessed the main production call chain; integration can proceed only as
  the lifecycle operation above, not as a fixture-only Storage hook.
- **Continuation reconciliation — 2026-10-31:** Revalidated all prior targeted
  results against their logs and exit records: Storage 1/1, InMemory recovery
  1/1, executor module 84 passed / 0 failed / 8 ignored, Desktop lib check exit
  0, and docs audit exit 0. Current tree still matches the recorded branch,
  HEAD/upstream, 11 modified tracked files, and one untracked plan; `git diff
  --check` passes. No production source or Storage code was changed in this
  continuation.
- **Recovery contract decision required:** Source review found
  `ExecutionReservation::claim` is the only shared session constructor and its
  contract explicitly requires the atomic durable claim callback
  (`crates/xarchive-workflow/src/execution.rs:193-240`). Reusing it for a
  PREPARED journal would misrepresent an existing attempt as a new claim. The
  Storage V1 replay mutates the final tree and recovery rows
  (`crates/xarchive-storage/src/archive_service.rs:1127-1211`), while its docs
  require caller-established live session and writer drain. `PublicationOwner`
  is session-bound and only authorizes after the registered Sidecar and all
  roles drain (`crates/xarchive-workflow/src/writer_lifecycle.rs:96-167`). Thus
  no safe implementation can be inferred from existing APIs. Keep this
  `CROSS_PLATFORM_CHANGE_REQUIRED` boundary closed until the authorized shared
  contract explicitly chooses whether a non-forgeable session bound to the
  immutable manifest attempt plus Job/destination scopes and drained writer
  domains is sufficient Storage recovery authority, or a narrowly scoped
  recovery-authority capability must additionally be passed to Storage. No
  permit may be forged for already-published files; preserve legacy and
  fail-closed V2 routing.
- **Independent B5 review:** Existing executor replacement coverage only
  revalidates/swaps transport (`executor.rs:6054-6083`); it does not hold an
  active registered writer across replacement. The existing production InternalV1
  fixture does exercise real registration/drain and terminal facts, but is
  ignored unless an explicitly delegated disposable cgroup is available
  (`executor.rs:8186-8303`). Current Linux x86_64 WSL2 environment has
  `systemd-run` but no writable delegated `cgroup.subtree_control`, and
  `aria2c` is absent. Do not rerun that fixture here or call its result PASS.
  The non-delegated B5 lifecycle component test is present; it does not substitute
  for testing `register_linux` against recorded kernel containment or production
  executor replacement. The current WSL2 probe found no writable delegated
  cgroup and `aria2c` absent. Do not retry the ignored production fixture until
  an approved disposable delegated cgroup is available.
- **B5 evidence correction — 2026-11-02:** The prior component test explicitly
  seeded a `sidecar` registry role and manually recorded drain, overstating its
  evidence. Removed those synthetic operations and renamed the test to
  `lifecycle_owner_is_retained_until_adapter_drain_completes`. It now makes no
  production registration/drain claim and expects authorization to remain
  rejected. The delegated production fixture remains unavailable in this
  environment; the revised result is recorded below.
- **Latest continuation reconciliation — 2026-11-02:** Rechecked the live tree
  at branch `cross-platform/automatic-pairing-reconcile-20261002`,
  HEAD/upstream `1baefa345053204e0eb252213fdcdf4544494277`; 11 tracked files are
  modified and one untracked completion/refactor plan is present. Preserved all
  prior edits; no commit/push. Revised the B5 component test to create two real
  claimed sessions and bind `WriterRegistration` handles to their owners and
  attempts. The controlled lifecycle adapter pauses during `stop_and_drain`;
  authorization remains rejected, while cloned capabilities retain owner and
  attempt binding. This component test does not seed any writer role or invoke
  `mark_drained`; after adapter completion authorization remains rejected. It
  proves local lifecycle state only, not production writer registration, kernel
  containment, or executor replacement.
  Targeted test
  `cargo test -p xarchive-workflow --lib
  lifecycle_owner_is_retained_until_adapter_drain_completes` PASS 1/1 after the
  initial failure exposed the removed synthetic registry assumption.
  This does not exercise `register_linux` against `LinuxContainment::create_recorded`
  or kernel cgroups: that constructor correctly enforces `/sys/fs/cgroup`, and
  fabricating a temporary non-cgroup substitute would weaken the acceptance
  target. It is not delegated production replacement evidence. A previous test
  draft self-deadlocked and subsequent experiments exposed the cgroup-path
  precondition; both were corrected/rejected as evidence, not product defects.
  Corrected-source checks: targeted lifecycle test PASS 1/1; full Workflow
  library suite PASS 41/41, exit 0
  (`/tmp/tw2tg-workflow-revised-20261102.log` and matching `.exit`);
  `cargo fmt --check -p xarchive-workflow` PASS; `git diff --check` PASS;
  `node scripts/docs-audit.mjs` PASS. The earlier run that expected a seeded
  registry role failed 1/1 as expected after its synthetic registration was
  removed; it is retained as fixture-correction evidence, not a product defect.
  **2026-11-03 follow-up:** Added explicit assertions that `authorize` still
  returns `IncompleteDrain` after the independent adapter signals completion,
  and that the registration role map remains empty. Current-source targeted
  test passes 1/1; full Workflow library suite passes 41/41 with exit 0
  (`/tmp/tw2tg-workflow-final-20261103.log` and `.exit`);
  `cargo fmt --check -p xarchive-workflow`, `git diff --check`, and docs audit
  pass. This test still proves only local lifecycle state; no production gate
  closed.
  Recovery-authority contract remains the blocking
  `CROSS_PLATFORM_CHANGE_REQUIRED` decision; do not touch PREPARED production
  routing or V1-03 failure injection until it is explicitly resolved. Delegated
  runner, real aria2 and Windows-native validation remain incomplete.
- **2026-11-01 resumption check:** Confirmed the 2026-11-03 source-bound test
  result still matches the checked-in dirty test source: full Workflow library
  log exit 0, 41/41. Rechecked branch/HEAD/upstream and the same 11 tracked plus
  one untracked-file inventory; no external changes or user edits were
  overwritten. Cgroup delegation remains unavailable and `aria2c` remains
  absent. No new production-path task is executable without crossing one of
  those documented approval/capability gates; continue at the first prerequisite
  that becomes available, not by beginning R0–R7.
- **2026-11-01 independent regression batch:** Re-listed Desktop tests to obtain
  their fully qualified names, then ran eight exact tests on the current dirty
  source: `executor::tests::recover_commits_persisted_mixes_actions_and_preserves_each_job_event_order`,
  `executor::tests::storage_recovery_persists_mixed_actions_and_event_order_without_cross_job_pollution`,
  `executor::tests::startup_recovery_drains_crashed_writer_domains_before_decisions`,
  `archive::completion_tests::pending_finalizer_cancel_and_incomplete_drain_keep_owner_and_create_no_journal`,
  `executor::session_boundary_tests::complete_terminal_for_attempt_rejects_stale_attempt`,
  `executor::session_boundary_tests::stale_attempt_success_records_no_completion_event_or_final_state`,
  `executor::tests::session_execution_error_preserves_prepared_job_for_startup_replay`,
  and `executor::tests::stale_attempt_cannot_overwrite_a_state_written_by_a_newer_attempt`.
  Each selected exactly 1 test and passed (8/8, exit 0); log
  `/tmp/tw2tg-desktop-recovery-targets-qualified-20261104.log` and
  `/tmp/tw2tg-desktop-v1-boundaries-20261104.log`, with exit records alongside.
  An earlier attempt omitted module paths while using `--exact` and selected
  zero tests; those exit-0 invocations are explicitly not counted. These
  regressions validate generic recovery ordering, stale-attempt fencing,
  cancellation and PREPARED preservation only; they do not prove runner-owned
  InternalV1 PREPARED replay, post-directory-commit DB-failure recovery, or
  production registered-writer executor replacement.
- **2026-11-01 V1-02 fail-closed production-entry extraction:** The ignored Linux
  fixture's no-containment branch is independent of delegated cgroup setup: it
  uses `ProductionExecutionFactory` with no containment, runs the production
  startup/finalization path, and asserts `PUBLICATION_INCOMPLETE_DRAIN`, no
  recovery journal, and no final archive directory. Extracted that branch as
  `executor::tests::production_runner_rejects_uncontained_internal_v1_writer_before_publish`
  while leaving the cgroup-dependent success/PREPARED-collision fixture ignored
  and unchanged. This creates a directly runnable V1-02 rejection check without
  synthetic writer registration or permit creation. Targeted execution is the
  PASS 1/1 on the current dirty source; exact command
  `cargo test -p xarchive-desktop --lib executor::tests::production_runner_rejects_uncontained_internal_v1_writer_before_publish -- --exact`.
  It proves this production runner entry fails closed when containment is
  absent, with no PREPARED journal or final directory; it does not prove the
  registered-writer positive path or other V1-02 mismatch cases. Desktop
  `cargo fmt --check -p xarchive-desktop` is FAIL because the existing dirty
  `executor.rs` has multiple formatting diffs outside this new test (including
  pre-existing areas); the formatter diff was inspected and no whole-file
  formatting was applied to avoid rewriting unrelated changes. The added test
  was locally adjusted to rustfmt's reported style. `git diff --check` and docs
  audit are rerun after this cursor update. Recovery replay and B5 active
  registered-writer replacement remain separately blocked as recorded above.
- **Cursor note:** Sections below retain historical, revision-bound checkpoints.
  Their file counts and validation state are superseded by this resumption record;
  consult the current workspace/status above before acting.

### Current continuation reconciliation — 2026-10-31

- **Latest continuation (2026-10-31):** Reconciled the previous cursor against
  current source and Git. HEAD/origin remain
  `1baefa345053204e0eb252213fdcdf4544494277` on
  `cross-platform/automatic-pairing-reconcile-20261002`; six tracked modifications,
  no untracked files. Linux x86_64 WSL2/cgroup v2, shell `/non-systemd`; user
  systemd running. `aria2c` remains absent, so registered aria2 drain/retry is
  NOT_RUN.
- **Current continuation outcome:** Revalidated the prior result: the recorded
  `protocol fixture did not reach barrier` exit 101 is confirmed in this session;
  experimentation exposed that the proposed Python `-c` fixture cannot safely
  use `__file__` as a barrier path, and extending `-c` argv does not fit the
  production args contract. All experimental edits were discarded; `executor.rs`
  has no diff. No barrier baseline, SQLite injection, PREPARED replay or B1/B2
  acceptance is claimed. Exact source tracing located the actual deterministic
  failure window in `ArchiveService::complete_sidecar_archive_attempt_inner`:
  after `commit_attempt_staging` and before `update_tweet_metadata`, currently
  there is no InternalV1 failpoint. Next implement and validate a fixture-only
  Storage seam at that boundary, preserving production entry-point behavior and
  permit ownership, then run the production runner/replay proof. Continue B5
  separately using a genuinely registered active writer; runtime transport-only
  replacement remains non-equivalent. `aria2c` is absent and Windows-native
  acceptance remains dependency/ownership gated.
- **Goal and completion reminder:** Follow
  [`docs/development/internal-v1-completion-and-refactor-plan.md`](../development/internal-v1-completion-and-refactor-plan.md).
  The active goal is the source-bound InternalV1 shared Linux validation matrix;
  applicable blocked or unrun gates are not complete. When every applicable
  shared Linux gate passes with evidence bound to source and dirty state,
  immediately remind the user to begin modular refactoring and start at Phase R0.
  Windows-native checks remain separately owned and must not be inferred from
  Linux results.
- **Independent B5 continuation check (2026-10-31):** Exact
  `runtime::tests::replacing_executor_restarts_transport_on_the_new_service_generation`
  PASS 1/1 (exit 0, 0.17s); this confirms transport routing only. Source trace
  shows `RuntimeState::replace_executor` synchronously calls `shutdown_in_place`,
  which interrupts active jobs, joins the worker and runner, and only then starts
  a successor executor. The current runtime fixture has no active persisted
  attempt, no `PublicationOwner` registration, and no live writer, so it cannot
  prove B5 active registered-writer continuity. No permit/owner was forged. A
  production-faithful B5 fixture still needs a real claimed SessionExecutionBoundary
  holding the registered Sidecar (plus a controllable pause inside its registered
  lifetime); implement/validate that fixture before claiming continuity. Full
  Storage module rerun PASS 172/172 exit 0. This session made no product-code change.
- **Continuation reconciliation (2026-10-31):** HEAD and origin remain
  `1baefa345053204e0eb252213fdcdf4544494277` on
  `cross-platform/automatic-pairing-reconcile-20261002`; six tracked modifications,
  no untracked files. Existing targeted log exit codes remain 0. Re-attempted
  ignored production runner under `run-p204192-i205586.service` (invocation
  `dd7d832e56cd4633ae8ecd0a4266d523`) failed after 10.03s because the fixture did
  not reach its protocol barrier (exit 101); this is a fixture failure, not a
  cgroup-capability classification or product acceptance. A preliminary edit was
  accidentally applied to an adjacent v2 fixture, then removed; final inspection
  confirms no current `executor.rs` diff and no barrier symbols. Do not count the
  intermediate `--no-run` compile as behavior evidence. B1/B2 stay open.
- **Continuation reconciliation (2026-10-31):** The current working tree still
  has seven tracked modifications and no untracked files at HEAD/origin
  `1baefa345053204e0eb252213fdcdf4544494277`. Reinspection found the delegated
  runner test source already restored to the clean `drop(runtime)` sequence; the
  prior continuation's claim of an extant malformed block was stale. Targeted
  pending-finalizer cancellation/incomplete-drain and PREPARED replay tests each
  pass 1/1, and `cargo check -p xarchive-desktop --lib` exits 0 on this dirty
  source. Runtime replacement module tests pass 10/10, but do not prove active
  registered-writer continuity. The first current-source delegated-runner retry
  exits 101 at containment provisioning; do not count as product failure or PASS.
- **Delegated live-descendant acceptance (2026-10-31):** Exact ignored test
  `executor::tests::startup_recovery_drains_live_descendant_after_owner_sigkill`
  PASS 1/1 in disposable unit `run-p192306-i193597.service`, invocation
  `7db6a0e99ad24cb3b9a4650315012396`, command exit 0. Command was bounded by
  `timeout 180s systemd-run --user --wait --pipe --collect --property=Delegate=yes
  --working-directory='/home/shiraishi/VSCode Workspace/Tw2Tg'` and ran
  `cargo test -p xarchive-desktop --lib executor::tests::startup_recovery_drains_live_descendant_after_owner_sigkill -- --exact --ignored --nocapture --test-threads=1`.
  Test result was 1 passed / 0 failed / 0 ignored / 362 filtered, 9.16s. It
  verified a live contained descendant survived owner SIGKILL until successor
  drain and did not perform its late write. Fixture root/marker were absent in
  the post-run `/tmp` scan; systemd reported unit `inactive/dead`, `Result=success`.
  The unit used `--collect`, so no retained cgroup path remained for a direct
  post-collection `cgroup.events` observation. Existing compiler warnings only.
- **B1/B2 failure-window investigation (2026-10-31):** InternalV1 production
  Storage performs the no-replace directory commit before tweet/profile/media and
  journal DB finalization; SQLite abort trigger can fail a real transaction and
  be removed for replay without a production hook. However, the current ignored
  runner fixture calls `submit_persisted` before its protocol fixture emits the
  completed archive, so installing a trigger immediately after submission races
  the asynchronous runner. `recover_startup()` is not a safe retry for an ordinary
  in-flight DOWNLOADING job. No test code or production hook was retained from
  this exploration. Next, design a deterministic fixture barrier before installing
  the trigger, then prove PREPARED preservation and same-attempt replay under the
  real runner/permit. B2 terminal event trigger remains a separate window.
- **Latest execution evidence reconciliation:** On this same dirty source, the
  previous continuation reported `executor::tests::` module 84 PASS / 8 ignored,
  `batch::tests::` 12 PASS, and `archive::completion_tests::` 7 PASS. Exact follow-up
  tests for legacy recovery classification (missing recovery facts and missing
  execution spec), queued/interrupted source-state preservation, maintenance refusal
  before mutation, recoverable-candidate filtering, batch retry, and startup
  InternalV1 replay/idempotence each PASS 1/1. The permit-bearing runner PASS 1/1 in
  disposable delegated unit `run-p186531-i187788.service`, exit 0. Ignored tests are
  not PASS; full Desktop/workspace regression was not run. See the Linux ledger for
  scope. Cargo emitted existing unused-import/dead-code warnings.
- **Claim evidence classification:** The pending-finalizer test has a component-level
  attempt-identity rejection case that constructs `ClaimOutcome::Claimed` in the
  fixture. It verifies rejection before journal/destination mutation, but does not
  prove a durable claim with mismatched identity and is not `PublicationOwner::authorize`
  permit-attempt/destination mismatch or production-runner acceptance. Preserve the
  regression without upgrading its evidence scope; obtain production evidence only
  from a legitimate durable claim/live session.
- **Continuation retest (2026-10-31):** On the same dirty source, the exact mixed
  InMemory and Storage recovery tests and startup crashed-writer drain-order test
  each PASS 1/1. Additional fail-closed checks for missing InternalV1 manifest and
  unknown recovery contract, PREPARED preservation after session execution error,
  and duplicate-completion suppression each PASS 1/1. The permit-bearing production
  InternalV1 runner PASS 1/1 in approved disposable delegated unit
  `run-p176571-i177789.service` (exit 0). This runner covers contained success,
  uncontained refusal and PREPARED destination collision only; it does not close
  permit mismatch, forward DB-finalization failure/replay, terminal failure/panic/
  Drop, real aria2, or active registered-writer executor replacement continuity.
  `aria2c` is absent. No approved production-faithful B1/B2 seam or replacement
  lifecycle setup is currently available; Windows-native checks remain Windows-
  owned. `git diff --check` and documentation audit PASS after this update.
- **Current-source production-boundary follow-up (2026-10-31):** Shared
  `writer_lifecycle::tests::{failed_drain_never_proves_exit_and_retry_keeps_admission_closed,production_drain_update_requires_a_registered_role,admission_close_does_not_erase_a_later_verified_drain}`
  each PASS 1/1. Desktop exact tests for predecessor recovery (first-attempt
  skip and malformed-record fail-closed), startup redispatch attempt binding, and
  Linux launch-descriptor fail-closed each PASS 1/1. The first attempted filters
  for these module-scoped tests selected 0; `--list` confirmed fully qualified
  names, and only corrected exact runs count. These are cross-platform/workflow
  and production-entry boundary checks; they do not substitute for real aria2 or
  active registered-writer replacement evidence.
- **Additional Linux boundary check (2026-10-31):**
  `executor::attempt_writer_domain_tests::record_root_requires_an_absolute_staging_root`
  PASS 1/1. This closes the remaining low-level record-root path in the current
  scoped sweep; it is not evidence for real descendant/aria2 execution.
- **B6 source/contract check (2026-10-31):** Read the live
  `PendingArchivePublication::finalize` call path and Storage
  `publish_internal_v1_attempt` signature. InternalV1 currently receives
  `SidecarArchiveRequest`, attempt count and permit; no export payload is carried
  into this API. The Plan gates D1/F2/F3 reconciliation on C1 acceptance, so no
  export behavior or output-combination test is safely executable before that
  prerequisite. No production contract was changed.
- **B3 targeted continuation (2026-10-31):** Exact tests
  `executor::session_boundary_tests::archive_writer_drain_failure_is_terminal_and_never_completes_archive`,
  `executor::tests::production_factory_retains_a_real_stuck_cleanup_owner_and_resolve_aborts`,
  and `archive::completion_tests::pending_finalizer_cancel_and_incomplete_drain_keep_owner_and_create_no_journal`
  each PASS 1/1. An initial drain-failure filter used the wrong module path and
  selected 0 tests; `cargo test -p xarchive-desktop --lib -- --list` confirmed the
  test's module, and only the corrected exact run is counted. These checks cover
  drain-failure terminal behavior and owner retention, not real aria2 registration
  or retry. `aria2c` remains absent.
- **Continuation verification (2026-10-31):** Re-ran both exact mixed-recovery
  Desktop tests on the current dirty source; each PASS 1/1. Also re-ran
  `executor::tests::startup_recovery_drains_crashed_writer_domains_before_decisions`;
  PASS 1/1. The historical fixture FAIL recorded below is superseded by the
  corrected setup and these current-source PASS results; it remains in the log
  only to preserve the original failure and its resolution. `git diff --check`
  and `node scripts/docs-audit.mjs` PASS after this cursor update.
- **Current continuation (2026-10-31):** Fixed mixed recovery test setup in
  `desktop/src-tauri/src/executor.rs`. The Storage test now creates V2 jobs at
  `Downloaded` before preparing the terminal snapshot, avoiding the invalid
  `Downloading -> Complete` transition; the adjacent InMemory mixed test now
  aligns snapshots with its `Downloaded` recovery facts. Both exact Desktop tests
  PASS 1/1. These are fixture corrections, not new failure-injection or writer
  lifecycle evidence. Initial runs reproduced the two fixture failures before
  correction. `aria2c` remains absent; real aria2 acceptance is NOT_RUN. B1/B2
  production-faithful failure seam, active registered-writer executor replacement,
  and Windows-native acceptance remain open with their respective owners.
- **Linux Storage module check (2026-10-31):** `cargo test -p xarchive-storage
  --lib` PASS 172/172, exit 0. Full workspace/Desktop regression was not run;
  the current batch changed only Desktop test fixtures and documentation, and the
  affected exact Desktop tests plus Storage module were selected as targeted/module
  coverage. No claim is made for B1/B2 injection or forward InternalV1 DB-failure
  replay from Storage's existing V2 crash tests.
- **Production-boundary audit and targeted reruns (2026-10-31):** Exact Storage
  committed-recovery idempotence and Desktop startup InternalV1 recovery/terminal
  repair rerun PASS 1/1 each; pending-finalizer cancellation/incomplete-drain
  owner-retention PASS 1/1. Source audit confirms writer registration is created
  from `PublicationOwner::for_session` under the live session, while the existing
  executor replacement fixture only exercises runtime/transport replacement and
  does not hold an active registered writer. Therefore active-writer continuity
  cannot be validly asserted by extending that fixture without an approved
  production-faithful lifecycle setup; no test-minted owner/permit was introduced.
- **Current-round exact production/lifecycle checks (previous cursor):** persisted scheduler claim
  binding, startup redispatch attempt binding, startup V2 missing-journal
  fail-closed, persisted recovery candidate filtering, V3-to-InternalV1 contract
  permit-bearing InternalV1 production runner PASS 1/1 in delegated disposable
  unit `run-p162160-i163317.service`, exit 0. These checks do not close real aria2
  registration/drain, permit mismatch, forward DB-failure replay, or terminal
  failure/panic/Drop under registered-writer authority. No test-generated lock
  file or untracked artifact remains.
- **Historical next-action note (superseded by the active cursor below):** The
  earlier cursor put aria2 first because `aria2c` was absent and treated several
  acceptance paths as dependency-waiting. The current cursor now selects the
  independent delegated live-descendant recovery check first and requires realistic
  SQLite/filesystem failure-path investigation before deciding whether a hook is
  needed. Windows-native work remains Windows-owned.
- **Historical continuation note (superseded by the active cursor above):** Rechecked source and cursor at HEAD/origin
  `1baefa345053204e0eb252213fdcdf4544494277`, branch
  `cross-platform/automatic-pairing-reconcile-20261002`; six tracked modifications,
  no untracked files before this round. `aria2c` remains absent; Linux cgroup v2
  shell membership is `/non-systemd`; user systemd is running and the previously
  approved disposable delegated scope remains usable.
- **Historical exact verification at that checkpoint:** Desktop production startup recovery and
  terminal repair/idempotence PASS 1/1; transport-generation executor replacement
  PASS 1/1 (does not establish registered-writer continuity); crashed-writer
  startup drain ordering PASS 1/1; cleanup-pending owner crossing the session
  boundary PASS 1/1; real Sidecar stuck-cleanup-owner retention/abort PASS 1/1;
  production scheduler attempt binding PASS 1/1; V2 missing-journal fail-closed
  PASS 1/1. Exact filters selected one test in each command. No ignored live-descendant
  crash case or real aria2 test was counted as run.
- **Superseded next-action note:** Continue B3 with real registered aria2 drain/retry only
  when `aria2c` becomes available. B1 permit mismatch, forward post-directory DB
  failure/replay, and B2 terminal DB failure/panic/Drop remain blocked pending an
  approved seam retaining real Storage persistence and registered-writer authority.
  Active registered-writer continuity across executor replacement remains
  unverified. The mixed recovery fixture correction and isolated reruns are recorded
  in the current continuation above.
  The prior source-sweep statement that no other non-Windows production-boundary
  test surfaced is superseded by the subsequent predecessor-recovery, redispatch,
  descriptor, and writer-lifecycle checks recorded above. Windows-native validation
  remains queued for the Windows Owner.
- **Historical fixture failure — superseded:**
  `executor::tests::storage_recovery_persists_mixed_actions_and_event_order_without_cross_job_pollution`
  originally failed before entering `recover_commits_persisted`: setup at
  `executor.rs:10015` attempted invalid `Downloading -> Complete` (only
  `Downloaded -> Complete` is valid). At that time no fixture correction had yet
  been made. The setup was subsequently corrected in the current continuation;
  see the current PASS evidence above and in
  `docs/validation/linux-crash-replay-20261016.md`. Preserve this as historical
  test-fixture evidence, not a current failure or product recovery failure.
- **Historical continuation record (2026-10-31; superseded fixture statement
  corrected below):** Revalidated the exact production startup
  recovery/terminal-repair test and delegated InternalV1 runner (each PASS 1/1),
  plus writer-drain failure, fenced/non-fenced completion, terminal transaction,
  maintenance admission and duplicate-recovery suppression checks (each PASS 1/1).
  At that time the mixed Storage recovery test had an invalid fixture setup before
  its recovery function (`Downloading -> Complete` at `executor.rs:10015`); this
  failure was later corrected as recorded above. An initial module-misqualified
  command selected 0 tests; corrected exact paths
  were run and only their nonzero test counts are evidence. A test-generated
  empty `desktop/src-tauri/job-1.lock` was inspected and removed. Final tree has
  seven tracked modifications and no untracked files; `git diff --check` and docs
  audit pass.
- **Next concrete Linux task:** Add a deterministic ready/barrier to the existing
  ignored InternalV1 protocol fixture so it can pause after durable submission and
  before publication; install a fixture-local SQLite abort trigger at the proven
  post-directory DB boundary, release the barrier, then verify PREPARED state,
  same-attempt startup replay, terminal repair and event idempotence. Do not rely
  on a trigger installed after asynchronous submission without a barrier.
- **Following concrete actions:** B1 permit mismatch and forward post-directory
  failure/replay plus B2 terminal DB failure/panic/Drop: first evaluate
  fixture-local real SQLite/filesystem failure paths through the actual runner;
  propose a narrowly scoped reviewed test hook only if those cannot target the
  required window. B5 active-writer replacement: construct a production-faithful
  Sidecar lifecycle test around `RuntimeState::replace_executor`; do not migrate a
  live session across generations. B3 real aria2 drain/retry waits for
  `aria2c`. After C1, reconcile B6 export-payload applicability; then B7
  Subsystem/Full scope. Windows-native tests remain Windows-owned. No weaker
  substitute, permit-minting API, or Production V2 enablement is authorized.
- **Current dependency matrix:** (1) B1 permit mismatch, forward post-directory
  DB failure/replay and B2 terminal failure/panic/Drop — fixture-local SQLite
  investigation is executable; deterministic runner barrier design is next, and
  a reviewed seam is considered only after that path is proven insufficient; (2)
  B3 live-descendant SIGKILL recovery — delegated PASS above; real aria2 drain/retry
  separately WAIT for `aria2c`; (3) B5 active registered-writer replacement — implement a faithful
  lifecycle fixture against existing replace/shutdown call path; (4) B6 D1/F2/F3
  output reconciliation — WAIT for C1 acceptance, then
  reconcile the export-payload contract before tests; (5) B7 subsystem/full
  integration — after the cross-module gates are executable and justified; (6)
  Windows native checks — Windows Platform Owner. Do not replace any prerequisite
  with a weaker test or enable Production V2.
- **Source/capability at latest execution:** Branch
  `cross-platform/automatic-pairing-reconcile-20261002`, HEAD and origin
  `1baefa345053204e0eb252213fdcdf4544494277`; seven tracked modifications, no
  untracked files, no commit/push. Linux x86_64 WSL2, user systemd available,
  `aria2c` absent. That execution edited test fixtures in `archive.rs` and
  `executor.rs` plus documentation; do not treat those source changes as made in
  the present documentation-only continuation.
- **Source/capability:** HEAD and `origin` are both
  `1baefa345053204e0eb252213fdcdf4544494277` on
  `cross-platform/automatic-pairing-reconcile-20261002`; six tracked modifications,
  with six modified tracked files: `desktop/src-tauri/src/archive.rs`,
  `docs/development/desktop-download-output-plan.md`,
  `docs/development/status.md`, `docs/status/platform-handoff.md`,
  `docs/validation/linux-crash-replay-20261016.md`, and
  `docs/validation/windows-queue.md`; no untracked files. HEAD equals origin;
  there is no commit or push.
  Environment is Linux x86_64 WSL2, cgroup v2,
  user systemd available. Direct shell membership is `/non-systemd` and is not
  writable; the approved disposable `systemd-run --user --wait --pipe --collect
  --property=Delegate=yes` scope successfully provided the test's delegated
  parent. `aria2c` is absent, so real-aria2 acceptance remains NOT_RUN.
- **2026-10-31 continuation retest:** Re-ran the ignored
  `executor::tests::production_runner_finalizes_internal_v1_archive_after_registered_writer_drain`
  under approved disposable delegated systemd scope: PASS 1/1, unit
  `run-p156442-i157577.service`, invocation
  `f6422e76e8d34853982b93aa247eefbf`, exit 0. The first invocation used the
  systemd default working directory and exited 101 before Cargo found the
  workspace; rerun supplied `--working-directory='/home/shiraishi/VSCode Workspace/Tw2Tg'`
  and completed. This runner covers contained publication, uncontained refusal
  and PREPARED collision only; it does not add aria2, permit-mismatch, forward
  post-directory DB-failure, or panic/Drop evidence.
- **2026-10-31 current-round verification:** `cargo test -p xarchive-storage --lib`
  PASS 172/172. Exact Desktop checks for executor transport-generation replacement,
  Linux launch-descriptor fail-closed validation, startup redispatch binding,
  PREPARED preservation, startup unknown-contract/missing-manifest refusal, and
  the delegated production runner all PASS 1/1. The latest delegated runner was
  executed with an explicit workspace working directory in disposable unit
  `run-p158830-i159971.service`, exit 0. Source audit still finds one V1 publish
  call site (`PendingArchivePublication::finalize`) and no export payload in the
  pending-finalizer API. Existing InternalV1 recovery-idempotence tests do not
  inject a forward publisher failure after directory commit.
- **B4 recovery-only check:**
  `cargo test -p xarchive-storage --lib archive_recovery::tests::repeated_internal_recovery_is_idempotent_after_commit -- --exact`
  PASS 1/1. This proves repeated committed InternalV1 recovery is idempotent; it
  does not inject or prove forward-publication failure after directory commit.
- **2026-10-31 continuation retest:** The production startup recovery test
  `executor::tests::startup_recovery_completes_valid_internal_archive_and_repeats_idempotently`
  PASS 1/1, including InternalV1 committed-journal terminal repair and repeat
  idempotence. The delegated production runner also PASS 1/1 in disposable unit
  `run-p160698-i161846.service` (exit 0). Session boundary tests for writer-drain
  failure/no-completion, fenced no-double-completion and non-fenced completion each
  PASS 1/1. `apply_commit_recovery_skips_complete_job_without_duplicate_event`,
  maintenance admission, and terminal transaction atomic/idempotent/stale-attempt/
  requires-DOWNLOADED checks each PASS 1/1.
- **Additional current-source exact tests:** Re-ran the cleanup-owner boundary,
  retained real Sidecar stuck-owner, Telegram worker replacement gate, pending
  finalizer cancel/incomplete-drain, InternalV1 startup replay, batch retry,
  startup writer-drain order, live-session maintenance admission, and both
  startup fail-closed checks (unknown contract and missing InternalV1 manifest):
  each PASS 1/1. Workflow library tests PASS 40/40. Four terminal-transaction
  tests passed 1/1 each: atomic, idempotent, stale attempt rejection, and
  requires-DOWNLOADED. Those prove the transaction contract only, not injected
  terminal DB failure through the real registered-writer runner. Cargo warnings
  remain unused imports/dead code; no product failures observed.
- **Reproduced on this exact source:** `cargo test -p xarchive-storage --lib`
  PASS 172/172; Desktop startup replay/idempotence PASS 1/1;
  PREPARED-preservation after execution error PASS 1/1; pending-finalizer
  cancellation/incomplete-drain PASS 1/1. The delegated
  `executor::tests::production_runner_finalizes_internal_v1_archive_after_registered_writer_drain`
  test PASS 1/1 via the approved systemd scope (unit
  `run-p142132-i143202.service`, exit 0). It covers contained successful
  publication, uncontained fail-closed refusal before journal, and prepared
  destination collision preservation. Desktop compile warnings remain unused
  imports/dead code; no test failure.
- **This continuation validation:** The extended pending-finalizer test passed
  1/1; `cargo check -p xarchive-storage --lib` and
  `cargo check -p xarchive-desktop --lib` passed; `node scripts/docs-audit.mjs`
  and `git diff --check` passed. `cargo fmt --all -- --check` and targeted
  `rustfmt --edition 2021 --check desktop/src-tauri/src/archive.rs` report
  formatting differences throughout pre-existing dirty Rust files (including
  unrelated `executor.rs` sections); no bulk formatting was applied. Current
  working tree remains dirty and uncommitted.
- **Scope limits:** This runner PASS does not cover V1 attempt mismatch, permit
  destination mismatch, post-directory-commit SQL failure/replay, panic/Drop, or
  real aria2. The V1 forward publisher currently has no injectable post-commit
  DB-finalization failpoint; existing recovery rollback/idempotence tests are a
  different target and are not substituted for it. Production V2 stays
  fail-closed. B1/B2/C1 are not closed and no Windows validation is claimed.
- **Continuation verification:** Re-ran
  `cargo test -p xarchive-desktop --lib archive::completion_tests::pending_finalizer_cancel_and_incomplete_drain_keep_owner_and_create_no_journal -- --exact`
  on the current dirty source: PASS 1/1 (exit 0). Also invoked the ignored
  delegated runner without a delegated systemd scope; Cargo selected 0 tests,
  so this is explicitly NOT evidence and was not counted as a result.
- **B2 / seam assessment:** `SessionExecutionBoundary::execute_session` keeps
  `execution` and `finalized_publication` alive through terminal writes. The
  attempt-fenced terminal transaction is `JobPersistence::complete_terminal_for_attempt`;
  `StorageJobPersistence` is concrete/non-injectable in this runner, and the
  boundary's `JobPersistence` test wrappers use the default uncontained factory
  route. No existing fixture was found that can fail the terminal DB transaction
  while retaining the production registered-writer authority. No test seam or
  product change was added; this acceptance remains open rather than substituting
  a persistence-only mock. No pending-publication panic guard/Drop recovery exists;
  an unwind test would need a narrowly scoped test hook at the live runner boundary.
- **Permit mismatch assessment:** `authorize` compares its owner's bound attempt
  and session source, then creates a permit whose attempt/destination come from
  the passed session. The existing finalizer always pairs the owner with its live
  session and rejects pending identity mismatch before authorization. Although
  `ExecutionReservation::claim` accepts a caller-supplied same-job attempt and does
  not validate it against durable storage or reservation destination, using that
  to force an owner/session mismatch would fabricate claim evidence and violate
  ADR-015's durable-claim contract. The previous attempt-2 pending/session test
  remains the valid stale-identity rejection; permit mismatch still needs a
  production-faithful injected authority path, not a forged claim or permit.
- **Formatting:** Re-ran `cargo fmt --all -- --check`; it exits 1 with formatting
  diffs across unrelated/pre-existing Rust regions (hundreds of lines, including
  `executor.rs`). No workspace-wide formatting was applied.
- **Continuation verification:** On the dirty source, exact tests passed:
  `executor::tests::startup_redispatch_binds_attempt_before_successful_completion`
  1/1; `batch::tests::failed_batch_candidate_can_redispatch_through_persisted_scheduler`
  1/1; `executor::tests::startup_recovery_completes_valid_internal_archive_and_repeats_idempotently`
  1/1; `executor::tests::session_execution_error_preserves_prepared_job_for_startup_replay`
  1/1; `executor::tests::startup_recovery_fails_closed_when_internal_manifest_is_missing`
  1/1; `executor::tests::startup_recovery_fails_closed_on_unknown_contract_version`
  1/1; and `executor::tests::startup_recovery_drains_crashed_writer_domains_before_decisions`
  1/1. Together with the prior 40/40 Workflow suite and 1/1 pending-finalizer
  identity test, these support ordinary startup redispatch, batch retry, InternalV1
  replay/idempotence, PREPARED preservation, fail-closed contract checks, and
  startup writer-drain ordering. Source audit confirms one production V1 publisher
  call site (`PendingArchivePublication::finalize`). Also passed exact
  `runtime::tests::replacing_executor_restarts_transport_on_the_new_service_generation`
  1/1 and `executor::tests::linux_launch_descriptor_is_explicit_bounded_and_fail_closed`
  1/1. These prove transport generation routing and descriptor/configuration
  revalidation only; no evidence shows an active registered-writer session is
  preserved across replacement, so that lifecycle remains open. The two registered real-writer/aria2 tests are ignored
  and require real aria2, unavailable here; fake writer lifecycle unit tests are
  not substituted for B3 production registration evidence.
- **Continuation delta — 2026-10-31:** Re-ran
  `executor::tests::startup_recovery_completes_valid_internal_archive_and_repeats_idempotently`
  and `batch::tests::failed_batch_candidate_can_redispatch_through_persisted_scheduler`
  (each 1/1), plus `cargo test -p xarchive-workflow --lib` (40/40). Additional
  production-boundary tests `executor::tests::startup_recovery_drains_crashed_writer_domains_before_decisions`
  and `executor::tests::live_production_session_blocks_maintenance_drain_until_finalize`
  passed 1/1 each. Correctly resolved and reran the cleanup-owner tests using
  `cargo test -p xarchive-desktop --lib executor::session_boundary_tests::startup_cleanup_pending_owner_crosses_the_boundary_and_resolves_same_owner -- --exact`
  and `executor::tests::production_factory_retains_a_real_stuck_cleanup_owner_and_resolve_aborts`
  (each PASS 1/1). The former demonstrates same-owner cleanup retry across the
  session boundary; the latter demonstrates retained real Sidecar cleanup owner
  and abort when cleanup stays stuck. Earlier incorrect `executor::tests::...`
  filters selected 0 tests and were not evidence. These results do not prove real
  registered aria2 role-drain/retry or executor replacement continuity. Docs audit
  and `git diff --check` pass. Review reconfirmed Storage V1 forward publication has
  no injectable failure argument and rollback injection is Storage-test-only;
  Desktop dependency tests cannot use that `#[cfg(test)]` entry. No seam or
  production change was added.
- **Continuation delta — lifecycle retest:** On the same dirty source,
  `runtime::tests::runtime_refuses_replacement_until_inflight_worker_exits` and
  `archive::completion_tests::pending_finalizer_cancel_and_incomplete_drain_keep_owner_and_create_no_journal`
  each PASS 1/1. The runtime test exercises Telegram-worker replacement gating,
  not executor replacement with an active registered archive writer. The pending
  finalizer test exercises cancellation/incomplete drain and stale pending/session
  identity while retaining the same Storage/Sidecar owners; its identity mismatch
  is not `PublicationOwner::authorize` permit mismatch.
- **Dependency blocker / next concrete action:** The next B3 production acceptance
  is registered aria2 writer drain/retry; `aria2c` is absent, so this exact path is
  NOT_RUN until the executable and delegated disposable cgroup are available. In
  parallel, B1 permit-mismatch and
  forward post-directory DB failure/replay, and B2 concrete terminal-transaction
  failure/panic/Drop under registered-writer authority remain executable only
  after a test seam can inject those conditions through the real Desktop runner
  while retaining Storage persistence and real writer registration. Existing
  Storage `#[cfg(test)]` failpoints are unavailable in Desktop's dependency build;
  a fake `ClaimOutcome` would violate ADR-015 durable-claim evidence, and a
  persistence-only fake loses the production authority being tested. No approved
  seam exists; do not add one or alter production authorization without the
  required cross-platform review. Next: obtain/design that narrowly scoped,
  reviewed seam, then resume B1/B2 runner acceptance. Keep production V2
  fail-closed; real aria2 and Windows validation remain unrun/queued.

- **Continuation delta — pending finalizer identity:** Added an additional
  `mismatched_attempt` case to
  `archive::completion_tests::pending_finalizer_cancel_and_incomplete_drain_keep_owner_and_create_no_journal`.
  It supplies a real claimed session with attempt 2 against the pending
  publication's attempt 1 and verifies `PUBLICATION_IDENTITY_MISMATCH`, retained
  Storage/Sidecar owners, no V1 journal, and no destination. This is a
  pending-vs-session identity rejection before permit authorization; it is not
  evidence for `PublicationOwner::authorize`'s permit-attempt/destination mismatch
  branches and does not satisfy the permit-bearing runner acceptance. Exact test
  passed 1/1 on the dirty source. A test-only V1 seam was explored and removed:
  `#[cfg(test)]` in Storage is not compiled into Desktop's dependency instance,
  and exposing a feature-driven hook would need separate review. Thus no
  permit-bypassing API or unverified failpoint remains. The real forward
  DB-failure/replay case remains open pending a seam usable by the actual
  registered-writer runner.

The dated 2026-10-30 sections below are historical checkpoints; their HEAD,
dirty-tree and NOT_RUN statements are not the current source/result. The 2026-10-31
entry above is authoritative until superseded.

- **Cursor refresh — 2026-10-30:** HEAD/branch remain
  `2f6eb9a3db13603bc2571eea4e383407fc1eb119` /
  `cross-platform/automatic-pairing-reconcile-20261002`. The current tree has 20
  modified tracked files and no untracked files. Previous 172/172 Storage result,
  Storage/Desktop lib checks, targeted pending-finalizer 1/1, Workflow lifecycle
  4/4, docs audit and diff check are consistent with current source. Permit-mint
  search under Storage source returns zero. Desktop check still emits unused/dead
  code warnings. The previous whole-workspace fmt check failed on unrelated dirty
  Rust files; only touched Storage files were formatted.
- **Capability check:** `/sys/fs/cgroup` is readable but no writable delegated
  `cgroup.subtree_control` was found at the checked depth. The ignored production
  transfer/refresh runner test therefore remains NOT_RUN; do not treat root
  readability as delegated authority.
- **Recovery checks completed:** Four exact Storage InternalV1 cases passed
  individually: startup dispatch/fail-closed, post-rename DB conflict rollback,
  repeated recovery idempotence, and staging/final reconstruction. Two Desktop
  startup recovery cases also passed: valid InternalV1 replay/idempotence and
  preserving a PREPARED job for startup replay after session execution error.
  The permit-bearing production runner acceptance was selected by its exact test
  path and reports `ignored` for the delegated-cgroup requirement; it remains
  NOT_RUN. Earlier attempted test filters that reported 0 tests are not evidence.
- **B2 source review:** The runner retains both `execution` and
  `finalized_publication` through completion handling and the live session. A
  publication error after PREPARED is left for startup replay; pre-PREPARED
  failure follows terminal error handling. The pending value is consumed, so its
  Sidecar field drops on finalize return, but no evidence in this review shows a
  lost cleanup owner or justifies a new retention state machine. Panic/Drop
  lifecycle acceptance remains open.
- **Next blocking acceptance:** run the ignored permit-bearing
  `executor::tests::production_runner_finalizes_internal_v1_archive_after_registered_writer_drain`
  only when an explicitly delegated disposable cgroup is available. Extend that
  production-authority fixture to cover attempt/destination mismatch and
  post-directory-commit DB failure/replay without fabricating permits or relaxing
  drain checks. Current `/sys/fs/cgroup` is readable, but no writable delegated
  `cgroup.subtree_control` was found; do not try an alternate weaker fixture.
  Continue independent B2 work by adding terminal DB failure and panic/Drop
  acceptance only where the existing runner owner/session contract can be tested
  without weakening production authorization. Keep B1/B2 and C1 open meanwhile.

- **Continuation update — 2026-10-30:** The sixteen V2 test-only
  `PublicationPermit::mint` calls were replaced with a `#[cfg(test)]`, crate-private
  V2 mechanics adapter that creates no permit; production V2 wrappers still require
  a real permit and retain the V2 contract/current-attempt checks. Storage unit
  tests pass 172/172; Storage and Desktop library checks pass; the current Desktop
  pending-finalizer cancellation/incomplete-drain test passes 1/1; Workflow writer
  lifecycle tests pass 4/4; docs audit passes. V1 recovery fixtures were corrected
  to follow the real `QUEUED -> VALIDATING -> METADATA_READY -> DOWNLOADING`
  lifecycle, and failure assertions now preserve `DOWNLOADING`.
- **Important reconciliation:** The previously referenced
  `v1_database_finalize_rollback_replays_committed_directory_and_terminal_events`
  is not present in current Rust sources; historical log references are not
  current-revision evidence. Current source has V1 recovery rollback/idempotence
  tests, but no permit-bearing V1 attempt/destination mismatch regression and no
  V1 post-directory-commit DB-finalization rollback injection. The production
  runner integration remains ignored until an explicitly delegated disposable
  cgroup is available. B1 stays open; do not substitute a fake permit or a weaker
  internal-core test for the production authorization path.
- **B2 lifecycle correction:** The current pending-finalizer test covers only
  cancellation and incomplete drain. Terminal DB failure/panic are not yet covered.
  `PendingArchivePublication` has no custom `Drop`; ordinary field destruction
  releases its Sidecar owner. Do not report Drop retention as an existing guarantee.
  PREPARED replay must be verified through restart/recovery, not by retrying the
  finalized pending value.
- **Next concrete action:** Obtain/use an explicitly delegated disposable cgroup
  and run the permit-bearing production runner regression with current dirty source;
  extend it to attempt/destination mismatch and a post-directory-commit DB failure
  if its harness can inject those cases without relaxing authorization. In parallel,
  review B2 terminal-failure and panic/Drop retention semantics before changing
  ownership behavior. Keep D1 gated on C1.

- **Act continuation, Documentation Gate complete:** Plan, development status,
  architecture overview, Linux validation cursor and Windows queue now reflect
  the active source; `node scripts/docs-audit.mjs` PASS and `git diff --check`
  PASS. D1/F2/F3 historical implementation is no longer mislabeled as wholly
  PLANNED; current integration remains subject to source-bound verification.
- **Continuation reconciliation — 2026-10-30:** Rechecked repository at
  `/home/shiraishi/VSCode Workspace/Tw2Tg`, HEAD
  `2f6eb9a3db13603bc2571eea4e383407fc1eb119`; 18 tracked files modified and no
  untracked files. Initial `git diff --check` PASS. Previous run's Storage lib
  check, Desktop lib check, and pending-finalizer cancel/incomplete-drain test
  were reproduced as PASS. Storage lib tests still FAIL during compilation:
  sixteen V2 test call sites use nonexistent `PublicationPermit::mint`; production
  permits remain constructible only through `PublicationOwner::authorize`. Do not
  add a public/test mint path. The production InternalV1 runner test remains
  `#[ignore]` pending explicitly delegated disposable cgroup; it is NOT_RUN, not
  PASS. No V1 forward crash/replay regression has yet been run in this continuation.
- **B1 / B2 cursor:** The Storage `publish_internal_v1_attempt` facade consumes the
  real permit and Desktop `PendingArchivePublication::finalize` calls it. Identity,
  canonical destination, InternalV1 contract, and current durable attempt are
  checked in the shared private Storage core. Desktop library compilation passes.
  B1 is NOT CLOSED: Storage test build is blocked by the unrelated V2 permit-fixture
  compile failures, and B1 attempt/destination mismatch regressions are not yet
  demonstrated. Pending-finalizer test coverage currently proves cancellation and
  incomplete drain retain the same Storage/Sidecar owner and create no journal;
  terminal-transaction failure, panic, and Drop retention remain open for B2.
- **B6 applicability finding:** V4 D1 settings decoding and JSON/YAML serializers
  exist in Desktop, but the current InternalV1 pending finalizer/Storage facade
  does not accept serialized exports. Thus current-path propagation and the four
  JSON/YAML combinations are NOT_VERIFIED; D1 remains gated on C1 and needs a
  contract reconciliation afterward. Do not count historical V2 output evidence
  as current InternalV1 integration.
- **Immediate next action:** keep the production authorization boundary intact;
  isolate V2 test publication behind a private Storage test adapter that does
  not construct a production `PublicationPermit`, or build a fixture around a
  fully legitimate live `ExecutionSession` plus registered/drained writer owner.
  Then run Storage tests and add/run V1 attempt/destination mismatch and forward
  crash/replay regressions before advancing B2. Preserve V2's production gate.
- **Historical 2026-10-30 cursor (superseded by reconciliation above):** The
  preliminary notes below this point described the then-current E0624 API blocker,
  stale 18-file/two-lock inventory and unreviewed facade draft. Current source
  instead has the public permit-bearing InternalV1 facade and both library checks
  pass. Keep that earlier evidence as history only; the live blocker is the
  Storage V2 test fixture compile failure recorded above.

- **Branch/source:** `cross-platform/automatic-pairing-reconcile-20261002` /
  `2f6eb9a3db13603bc2571eea4e383407fc1eb119`, upstream aligned.
- **Working tree:** 18 modified tracked files and two untracked coordination locks
  (`desktop/src-tauri/job-1.lock`, `desktop/src-tauri/de139956db27bca9b.lock`).
  Preserve all; no commit/push/handoff.
- **Owner/state:** Cross-platform Owner / `CROSS_PLATFORM_IN_PROGRESS`; ADR-015
  option A remains approved. No Windows validation was run or inferred.
- **Correction to prior continuation:** `archive.rs` E0624 at the active
  `PendingArchivePublication::finalize` call to
  `complete_sidecar_archive_attempt` is a current production InternalV1 seam,
  not a legacy test path. The other E0624 is in an uncalled Desktop V2 helper.
  The public legacy publisher is Job-staging scoped and is not a valid substitute.
- **Current blocker:** Desktop library/test compilation fails before tests execute
  because the permit-bearing attempt method is `pub(crate)` in Storage while
  called from Desktop. Recommended fix is a narrow production Storage facade
  consuming the actual `PublicationPermit`; retain private internals and V2
  fail-closed state. Do not expose test permit construction.
- **Plan:** the 2026-10-30 active continuation section in
  `docs/development/desktop-download-output-plan.md` defines B1 interface repair,
  B2 pending lifecycle, B3 writers, B4 forward crash/replay, B5 production entry,
  B6 D1/F2/F3 applicability and B7 integrated validation. The 2026-10-23 text
  below is historical wherever superseded.
- **Next action:** documentation gate is being synchronized before product edits;
  then implement the permit-gated Storage facade and re-run the failing targeted
  test plus Storage/Desktop checks. Subsequent production gates remain active;
  do not stop at a passing compile/test batch.

This section is the current cursor; all following dated cursor sections are
historical and revision-bound.

- **Owner/state:** Cross-platform Owner / `CROSS_PLATFORM_IN_PROGRESS`; no formal
  Windows handoff. ADR-015 option A remains approved; no architecture decision is
  being reopened.
- **Branch/source:** `cross-platform/automatic-pairing-reconcile-20261002` /
  `2f6eb9a3db13603bc2571eea4e383407fc1eb119`.
- **Working tree:** eighteen tracked files modified and two untracked lock files:
  `desktop/src-tauri/job-1.lock` (pre-existing) and
  `desktop/src-tauri/de139956db27bca9b.lock` (observed during this run). Both are
  preserved; do not unlink coordination lock files. No commit or push.
- **Environment:** Linux x86_64 in WSL2/Docker with Rust/Cargo. A user transient
  `Delegate=yes` scope was re-probed successfully. aria2 1.37.0 plus
  `libaria2-0`/`libcares2` were downloaded and extracted under
  `/tmp/tw2tg-aria2-probe.HetjNb`; no system install or repository artifact.
  No Windows validation was run or inferred.
- **Markers:** ADR-015 authorizes the scoped B3–B7 shared changes;
  `CROSS_PLATFORM_CHANGE_REQUIRED` applies to those implementation changes.
  `CROSS_PLATFORM_REVIEW_REQUIRED` applies to bounded doc/source corrections.

### Verified source and validation state

Production persisted execution now constructs a move-only
`PendingArchivePublication` from attempt facts only after the verified staging
check and writer drain. It moves the same ArchiveExecutionContext Database and
FileStore into the pending value, retains the drained Sidecar owner and any
retained process owner, and returns it through the object-safe result. The
concrete `execute_session<C>` runner finalizes it with the live session and
`PublicationOwner`; the one-shot pending remains in the runner scope through
terminal event handling. `JobExecution`/factory remain object-safe, with no
recursive runner dispatch or unsafe lifetime extension. Production uses
InternalV1; the older V2 publisher remains unused and the V2 gate stays off.

Storage V1 PREPARED creation transactionally checks the declared contract,
attempt, active state and Telegram intent while inserting the journal, so
cancel-first refuses prepare and prepare-first makes cancellation lose.
`startup_recovery_dispatch` resumes an unprepared V1 job only while it is active;
DOWNLOADED without a journal fails closed. V1 startup recovery now restores the
attempt-fenced atomic terminal events after a crash between the committed archive
journal and runner terminal transaction.

Linux containment writes a registered writer role as drained only after the
kernel reports `populated 0`; the common registry refuses absent/uncontained roles.
Workflow lifecycle tests pass 4/4. Modified Rust files still have pre-existing
format differences under broad `rustfmt --check`; no bulk formatting was applied.
Windows validation was not run.

### Remaining-task / dependency matrix

| Classification | Work | Dependency / disposition |
|---|---|---|
| Executable now | Make InternalV1 attempt publication naming renames crash-replayable and test forward publication crash windows. | DONE: immutable rename plan persisted to `.xarchive-rename-plan.json` before staging mutation; PREPARED journal written before renames; replay applies pending renames before manifest verification. Two crash-window tests added (crash after first rename; crash before any rename). Legacy job-staging semantics unchanged; V1 schema unmodified; V2 remains fail-closed. |
| P1 — runner/session/resource seam | Keep the concrete `ExecutionSession<C>` and object-safe factory; return move-only verified pending data and finalize on the runner with the same Storage and writer owners. | IMPLEMENTED for ordinary persisted InternalV1: the same Database/FileStore and drained Sidecar owner move into `PendingArchivePublication`; `execute_session<C>` finalizes inline and holds the one-shot pending owner through terminal handling. Delegated positive, uncontained-negative, and post-PREPARED-collision checks pass. Pending-specific cancellation/incomplete-drain errors retain the same Storage and Sidecar owner through error return; panic/Drop and every writer-role failure permutation remain to be tested. |
| P2 — attempt staging and writers | Register only actually started Sidecar/aria2 slots; retain failed-drain owners and deny refresh/publication until drain is confirmed. | Contained Linux `populated 0` updates the shared writer registry. The delegated real-aria2 test registers a `/bin/true` Sidecar-role process and actual aria2 slot to one `PublicationOwner`, then mints authority only after both drain; the separate runner fixture exercises the protocol Sidecar. Failed aria2 drain blocks refresh; uncontained production finalization is rejected before PREPARED. Continue startup, cancellation and Drop/retry permutations. |
| P3 — production transfer/refresh | Exercise real `transfer_once` and `transfer_with_one_refresh` with protocol-correct Sidecar and real aria2 under delegated cgroup. | PASS 1/1 with isolated aria2 1.37.0 + local loopback HTTP fixture in `Delegate=yes` scope. Covers success, 403 expiration/refresh, changed media, second expiration, retained-drain retry, cancellation and late-write cleanup. No live X compatibility claim. |
| P4 — Storage finalization/replay | Keep PREPARED/cancel arbitration, attempt/path/hash facts, journal replay and terminal events crash-safe. | V1 PREPARED creation now arbitrates against cancellation transactionally; startup dispatch resumes active V1 jobs without a journal but rejects DOWNLOADED V1 without one. V1 recovery repairs `DownloadCompleted`/`Complete` after a COMMITTED-before-terminal crash and is idempotent. Forward V1 archive journal commit and runner terminal transaction remain separate durable steps; continue failure/replay testing. |
| Recovery/enrollment gate | Production `InternalRenameV2` enrollment and startup recovery stay fail-closed; Linux containment alone must not enable v2. | `ExecutorRuntime::service()` and public `recover_startup()` keep v2 disabled even with cgroup provisioning. Explicit v2 paths are test-only; a legacy ignored v2 scheduler acceptance fixture remains deferred until C1. |
| Validation | Verify success, publish error, cancellation, Drop, replay, recovery and writer retention through the production boundary. | Storage V1, session-boundary, production unit, contained runner success/error and real aria2 tests are recorded below. Pending-specific Drop/panic evidence and full P4 crash matrix remain. |
| Environment-dependent | Real delegated cgroup launch/drain proof. | PASS for the disposable user `Delegate=yes` scope used below; Linux-only and tied to the exact local test artifact. |
| Windows-owned | Native no-replace, NTFS/reparse, process-tree, replay, GUI and artifact checks. | Queue for formal Git handoff; no Windows result claimed. |

### Current continuation evidence (2026-10-30)
Reconciled the branch/source and existing dirty tree. HEAD remains
`2f6eb9a3db13603bc2571eea4e383407fc1eb119`; all inherited edits are preserved.
This continuation modifies shared Storage, Workflow and Desktop implementation,
the existing transfer fixture, and this handoff. No commit or push.

**P1 runner-owned InternalV1 finalization:**

- Production execution now constructs move-only pending publication only after
  attempt facts and Sidecar/aria2 drain succeed. It transfers the same
  `ArchiveExecutionContext` Database/FileStore and process owners into the
  pending value; no second DB connection, Storage owner, or v2 publication path
  is substituted.
- The ordinary `SessionExecutionBoundary<P,C>` consumes pending inline while
  the exact session and `PublicationOwner` are live. `JobExecution` and
  `JobExecutionFactory` remain object-safe; no recursive runner dispatch or
  unsafe lifetime extension was introduced. The pending is held through the
  attempt-fenced terminal state/event handling and is one-shot.
- `ExecutorRuntime::service()` and public `recover_startup()` no longer equate
  provisioned cgroup containment with production v2 approval. Production
  enrollment stays InternalV1; explicit v2 setup is confined to ignored
  test-only paths. This enforces ADR-015 clause 8.
- InternalV1 PREPARED creation now checks contract, attempt, `DOWNLOADING` state,
  matching Telegram intent and journal insertion in one SQLite transaction.
  Thus cancel-first rejects PREPARED and PREPARED-first makes cancellation lose.
  Startup dispatch accepts an unprepared V1 contract only for an active/resumable
  job; `DOWNLOADED` without the required journal still fails closed.
- `executor::tests::production_runner_finalizes_internal_v1_archive_after_registered_writer_drain`:
  PASS 1/1 in a disposable user `Delegate=yes` scope. It exercises contained
  production V1 publication and terminal events, checks final bytes and the
  committed journal, verifies cgroup removal, proves an uncontained run creates
  neither PREPARED nor a final directory, and proves a destination collision
  after PREPARED retains the journal without terminal events.
- `executor::tests::production_real_aria2_drains_recorded_writer`: PASS 1/1 with
  real aria2 in delegated cgroup. It registers a `/bin/true` process under the
  Sidecar role and the actual aria2 slot into one `PublicationOwner`, observes
  both drains, then authorizes only after closure
  (`/tmp/tw2tg-p2-real-aria2-registry.log`, exit 0). The separate P1 runner test
  exercises the protocol Sidecar.
- Targeted Storage regressions: V1 cancel-first/prepare-first, startup dispatch,
  and both V1 rename crash windows PASS (5/5). Desktop session boundary tests
  PASS 21/21 (including the cancel-before-prepare error guard); production unit
  tests PASS 13/13. Test logs are under `/tmp/tw2tg-v1-*` and `/tmp/tw2tg-p1-*`.
- V1 startup-recovery regression PASS 1/1: simulate COMMITTED archive +
  `DOWNLOADED` after a crash before terminal events; startup atomically restores
  exactly one `DOWNLOAD_COMPLETED`/`JOB_COMPLETED`, and repeated startup is
  idempotent (`/tmp/tw2tg-v1-terminal-recovery-test5.log`).
- Storage V1 DB rollback/replay regression PASS 1/1:
  `v1_database_finalize_rollback_replays_committed_directory_and_terminal_events`
  injects an SQLite failure after no-replace directory commit, confirms PREPARED
  and no terminal events survive, then removes the failure and verifies replay
  converges to COMMITTED + COMPLETE with one download/completion event
  (`/tmp/tw2tg-v1-database-rollback-replay.log`).
- `archive::completion_tests::pending_finalizer_cancel_and_incomplete_drain_keep_owner_and_create_no_journal`:
  PASS 1/1. Pre-PREPARED cancellation and missing writer registration both refuse
  publication; the exact ArchiveService and Sidecar owner addresses remain stable
  through the returned error, and no journal/destination is created
  (`/tmp/tw2tg-pending-cancel-drop-test2.log`).

**P3 real transfer/refresh:**

- aria2 1.37.0 and its required shared libraries were downloaded and extracted
  under `/tmp/tw2tg-aria2-probe.HetjNb`, without system installation or repository
  artifacts.
- `executor::tests::production_real_aria2_transfer_and_refresh_drain_recorded_writer`:
  PASS 1/1 inside a disposable delegated scope using the real aria2 executable
  and a loopback HTTP server. It exercises actual `transfer_once` and
  `transfer_with_one_refresh`, 403-expired URL refresh, changed media, second
  expiry, retained-owner drain retry, cancellation and descendant cleanup.
  A prior run with HTTP 410 did not classify as the accepted `ExpiredUrl` code;
  the local fixture was aligned to the existing 403 expiration contract and the
  real-tool test then passed (`/tmp/tw2tg-p3-real-aria2-delegated-current.log`,
  exit 0). This is local fixture/tool evidence, not real X service compatibility
  or Windows validation.
- `executor::tests::production_real_aria2_drains_recorded_writer`: PASS 1/1 in a
  real aria2 in delegated cgroup. It registers a `/bin/true` process under the
  Sidecar role and the actual aria2 slot into one `PublicationOwner`, observes
  both drains, then authorizes only after closure
  (`/tmp/tw2tg-p2-real-aria2-registry.log`, exit 0). The separate P1 runner test
  uses the protocol Sidecar.
- `node scripts/docs-audit.mjs` and `git diff --check` PASS. Full workspace tests
  and Windows validation were not run.

The explicitly ignored test-only V2 scheduler fixture was manually invoked and
did not pass its old “V2 startup completes” expectation; production V2 remains
deliberately gated as required by ADR-015. It is not counted toward the V1 or P3
PASS results.

**Remaining work / next concrete actions:**

1. Expand the pending lifecycle matrix with Storage terminal-transaction failure,
   panic and cleanup-retry/Drop probes. Current tests cover contained success,
   uncontained refusal, pre-PREPARED cancellation/incomplete-drain retention, and
   a post-PREPARED destination collision; Storage cancel-first/prepare-first
   arbitration also passes.
2. Continue the P4 crash/replay matrix around the separate V1 archive commit and
   attempt-fenced terminal transaction; cancellation-first/prepare-first, an
   injected DB rollback after directory commit, and terminal-gap repair now pass,
   but the full failure matrix is not complete.
3. Continue remaining P2 lifecycle cases and the Windows-owner native
   no-replace/NTFS/process-tree/replay/GUI validation after formal Git handoff.
   No commit, push, or Windows PASS is claimed.

### Continuation verification (2026-10-30)

Validated the corrected P0 cursor against ADR-015, Plan P1 and source. The
ordinary Unix persisted schedule constructs `SessionExecutionBoundary` and calls
`execute_on_runner` exactly once; that method reserves one owned admission and
runs the boundary inline on the named runner. The legacy `execute_persisted_from_factory`
and `execute_owned` path is distinct and is not used by that ordinary Unix
schedule. No source edits were made in this continuation. A speculative
admission adjustment was reverted; pre-existing dirty `executor.rs` work remains
intact.

Targeted tests, all bound to dirty HEAD `2f6eb9a3db13603bc2571eea4e383407fc1eb119`
(the docs-only continuation edits do not change product source):

- `cargo test -p xarchive-workflow --lib writer_lifecycle::tests -- --nocapture`:
  PASS 4/4, exit 0.
- `cargo test -p xarchive-desktop --lib production::tests -- --nocapture`:
  PASS 13/13, exit 0.
- `cargo test -p xarchive-desktop --lib session_boundary_tests -- --nocapture`:
  PASS 20/20, exit 0. The named panic probe printed its expected panic message;
  the test caught it and the suite passed.
- `retained_drain_failure_preserves_owner_and_blocks_refresh` and
  `retained_drain_success_releases_owner_only_after_shutdown`: each PASS 1/1,
  exit 0. An earlier broad filter selected 0 tests and is not counted.
- The shell integration closed while the combined test command was running, but
  each of the three individual logs and `.exit` files was present and recorded
  exit 0; those records, not the terminal status, are the evidence.
- `node scripts/docs-audit.mjs` printed `docs audit: PASS`; shell integration did
  not provide a trustworthy command completion status. `git diff --check` was
  run in the same command but its standalone exit was not captured. Re-run both
  as an isolated command before handoff.

P2/P3 source audit: Linux registry authorization requires a registered,
containment-confirmed Sidecar drain plus every actually registered writer role.
Current Sidecar supervisor shutdown alone is explicitly local cleanup and is
not cgroup drain evidence. Non-contained and non-Linux paths lack an equivalent
reporter and must remain unauthorized. `transfer_with_one_refresh` gates retry
of a retained aria2 owner before Sidecar re-extraction and slot-1 transfer; the
two passing owner-helper tests do not exercise that production function. A
a historical delegated `production_transfer_rpc_fixture_drains_recorded_writer`
record exists; its current test body and the corrected 1/1 delegated run are
recorded above. Remaining P3 acceptance and same-owner publication remain open;
there is no fallback to plain spawn.

**Next concrete action:** implement the ADR-authorized P1 owner-bearing execution
handoff/runner-local finalization across success, error, cancellation and Drop,
retaining the exact `ArchiveExecutionContext` and Storage handles; then have
`collect_attempt_facts` produce the pending publication only after each actually
started writer has an adapter-confirmed drain report. Add production-boundary
positive/negative tests. Separately restore/run the protocol-correct actual
`transfer_once` / `transfer_with_one_refresh` delegated fixture only under an
approved disposable cgroup. Production publication remains fail-closed.

### Continuation reconciliation — 2026-10-30

- Rechecked branch/HEAD: `cross-platform/automatic-pairing-reconcile-20261002`,
  `2f6eb9a3db13603bc2571eea4e383407fc1eb119`, upstream equal. Working tree has
  18 modified tracked files and two untracked coordination locks; all preserved.
  No commit, push, or Windows execution.
- The latest active matrix now records ordinary persisted InternalV1 production
  finalization, P2/P3 delegated writer/aria2 tests and P4 terminal-gap recovery as
  implemented/partially verified. It still explicitly leaves P1 panic/Drop and
  writer-role failure permutations, P2 startup/cancellation/Drop-retry cases, and
  the P4 full failure/replay matrix open. Historical continuation text below
  describes an earlier source state and is not a current implementation cursor.
- Immediate execution matrix: (1) P1 finalizer terminal-transaction failure,
  panic and cleanup-retry/Drop probes — executable; (2) P2 missing startup,
  cancellation and Drop/retry permutations — executable where Linux containment
  evidence is available; (3) P4 crash/replay failure matrix — executable; (4)
  Windows native adapter/NTFS/reparse/process-tree/GUI/artifact — Windows-owned,
  queued until formal handoff; (5) full integrated Linux subsystem check — follows
  closure of the targeted open cases. No user decision is required; ADR-015 option
  A remains approved. Any missing disposable delegated-cgroup capability is a
  specific test blocker, not authority to weaken publication gates.
- Inspection confirmed the dirty production source already has
  `PendingArchivePublication`, a runner finalization path and the same-owner
  transfer. `git diff --check` passed during inspection. No product source was
  changed in this continuation slice; the next concrete code target is
  `desktop/src-tauri/src/archive.rs` completion tests around `PendingArchivePublication::finalize`
  transaction failure/panic and retained owner behavior, then
  `desktop/src-tauri/src/executor.rs` retry/drop error-path permutations, followed
  by `xarchive-storage` P4 rollback/replay failure points. Existing targeted logs
  above remain the evidence baseline; do not reinterpret historical checks as
  new runs or claim the overall goal complete.
- Re-ran a current targeted Desktop pending-finalizer test. It is **FAIL before
  test execution**: `cargo test -p xarchive-desktop --lib
  pending_finalizer_cancel_and_incomplete_drain_keep_owner_and_create_no_journal
  -- --nocapture` exits 101 because two unrelated dirty legacy call sites in
  `desktop/src-tauri/src/archive.rs` call Storage `pub(crate)` methods
  (`complete_sidecar_archive_attempt` and
  `publish_prepared_internal_rename_v2_with_exports`) across crate boundaries.
  The error reproduces in `cargo check -p xarchive-desktop --lib`; Storage lib
  check passes. It is a test/build-scope visibility defect in the current dirty
  worktree, not evidence of a runtime publication defect. Do not widen these
  APIs merely to make the tests compile; next inspect the enclosing legacy paths
  and route them through existing public APIs or isolate those code paths in a
  behavior-preserving manner before retrying targeted tests.
- Independent checks on the current dirty worktree: `cargo check -p
  xarchive-storage --lib` PASS; `node scripts/docs-audit.mjs` PASS;
  `git diff --check` PASS. Desktop lib/test compilation FAIL as above. No full
  regression or Windows check was run.

### Continuation reconciliation (2026-10-23)

Rechecked this cursor against the current source and prior logs. Branch/HEAD are
unchanged; the sixteen tracked edits and untracked `desktop/src-tauri/job-1.lock`
remain preserved. Prior captured evidence confirms Workflow writer lifecycle
4/4, Desktop `cargo check` PASS, docs audit and `git diff --check` PASS; the
containment-filtered test selected 0 tests and is not behavioral evidence. The
production `execute_archive_context` still drops verified facts and returns
`PUBLICATION_SESSION_REQUIRED`; no code change was retained in this pass.

### Continuation verification (2026-10-23)

Re-read the current Plan/cursor and source. Confirmed the dirty tree already has
the InternalV1 `.xarchive-rename-plan.json` persistence and replay path; the
cursor's former “not yet durably replayable” statement was stale. Two initial
Cargo filters used incorrect test identifiers and each selected 0 tests; neither
is counted as evidence. Re-running with the exact source-declared names passed
both rename crash-replay tests (2/2). `cargo check -p xarchive-storage --lib`,
`cargo check -p xarchive-desktop --lib`, and
`cargo test -p xarchive-workflow --lib writer_lifecycle::tests` passed (4/4).
The attempted `linux_containment::tests` filter selected 0 tests, so no
containment behavior is claimed. `node scripts/docs-audit.mjs` and
`git diff --check` passed. `rustfmt --check` over modified Rust files still
fails; differences span dirty shared/legacy regions, so no broad rewrite was
applied. No product source changes were made during this continuation.

The approved option-A continuation was not safely executable end-to-end from
this source/environment: production authorization requires the exact live
session and complete registered writer set (Sidecar plus only started aria2
slots), with containment-confirmed drains. Sidecar shutdown alone is not
containment drain evidence; non-contained and non-Linux writers have no
equivalent reporting path. Current WSL2 cgroup is `0::/non-systemd`; `aria2c`,
`gallery-dl`, and `pwsh` are absent. These facts do not authorize weakening the
gate or constructing a permit locally. Keep production publication fail-closed.

**Next concrete action:** continue the option-A move-only handoff audit from
`ArchiveExecutionJob::execute` through the runner finalizer, including the
context/Storage owner on success, error, cancellation and Drop. Preserve the
same owner through every branch; do not convert Sidecar shutdown or an unstarted
aria2 slot into a drained report. Identify the smallest cross-platform role
lifecycle contract that lets each actual writer report start and containment-
confirmed stop, then add production-boundary tests before connecting facts to
the finalizer. Delegated cgroup/real-tool and Windows checks remain separately
gated. No Windows result or full regression is claimed.

Reconciled on 2026-10-23 against the actual dirty source. Branch and HEAD remain
`cross-platform/automatic-pairing-reconcile-20261002` /
`2f6eb9a3db13603bc2571eea4e383407fc1eb119`; the working tree has sixteen
modified tracked files plus untracked `desktop/src-tauri/job-1.lock`. Preserve
all existing changes and the lock file. The earlier cursor's statement that
Desktop had no pending-publication/registration work is stale: `executor.rs`
contains `create_registered_attempt`, pending-publication extraction and
`finalize` calls, while `writer_lifecycle.rs` now adds a session-associated
`PublicationOwner`, `WriterRegistration` and permit API. This source has not
been validated as an integrated lifecycle; do not infer that the resource
context is safely returned with the pending result.

The attempt-scoped InternalV1 Storage API now has crash-replayable rename
planning. `complete_sidecar_archive_attempt` persists an immutable rename plan
(`.xarchive-rename-plan.json`, auxiliary to the strict V1 manifest) into the
attempt staging tree before mutating any media file, writes the durable PREPARED
journal, then executes renames. `recover_internal_archive_attempt` replays
pending renames from the persisted plan before verifying the manifest, so a
crash before, during, or after renames converges through startup recovery.
V1 schema is unchanged (`#[serde(deny_unknown_fields)]` unaffected), V2 remains
fail-closed and unenrolled, and legacy job-staging semantics are untouched.

Verified at this dirty source: `cargo test -p xarchive-storage --lib` PASS
(176/176, including two new V1 rename crash-window tests);
`cargo check -p xarchive-storage --lib` PASS. `cargo fmt --all --
--check` FAIL (format differences span existing modified Storage and Desktop
files; no formatter rewrite was applied). Initial and final `git diff --check`
were clean. The source search tool timed out once and `rg` is unavailable in this
WSL environment; targeted source-only grep was used instead. No Windows evidence,
commit, push or handoff exists. Production v2 remains fail-closed.

Lifecycle audit (2026-10-23): `executor.rs` has `pending_publication.take()`
→ `.finalize(&session, &publication_owner)`; `PublicationOwner::authorize`
fences on `session.publication_source` pointer equality, attempt identity,
`closed` admission, sidecar drained and all roles drained, then sets
`published=true` and returns a borrow-bound `PublicationPermit`. Registered
Linux cgroup drain now writes role completion under this same registry mutex
before marking the containment owner drained, closing the observed admission/drain
ordering race. `execution`
(`Box<dyn JobExecution>`) is deliberately kept past the completion decision so
attempt-owned Sidecar/aria2/Rust writers are not dropped before finalization.
Every exit path (interrupted, not-current, execution error, `finalize` error)
goes through `retained_startup_owner.defer(...)`, moving the startup owner with
the decision; `DeferredStartupCleanup::Drop` retries cleanup best-effort only.
Current gap: `PendingArchivePublication` and its Storage `finalize` implementation
exist, but `execute_archive_context` drops its verified facts and returns
`PUBLICATION_SESSION_REQUIRED`; the production execution path never constructs
pending. `ArchiveExecutionJob` must put the context back into its shared slot at
the end of `execute()` so its owner survives execution and error handling. The
existing internal return `(ArchiveExecutionContext, JobExecutionResult)` is not
the runner handoff: the context is re-stored before the executor session boundary,
and the result carries no context. A move-only bundle therefore requires a
coordinated change to the execution ownership/error/drop protocol, not merely a
new result field. Writer facts are also incomplete: Sidecar shutdown proves
supervisor-local cleanup only; containment-wide drain is reported separately by
`LinuxContainment::stop_and_drain`, while aria2 shutdown failure retains its
supervisor and current facts construction rejects a retained owner. Registration
is created for contained Sidecar/aria2 domains, but non-contained/non-Linux writers
have no drain authorization path. Never map local shutdown to registry drain,
invent started roles, or discard real owners. Keep publication fail-closed; next
action is to implement the move-only execution ownership/error protocol together
with explicit reporting of only actually observed Sidecar and aria2 drains, then
add production positive/negative tests. Do not hand off to Windows yet.

### Current verification at this dirty source

- `cargo test -p xarchive-storage --lib`: historical 176 passed, 0 failed,
  exit 0, including rename crash windows.
- `cargo test -p xarchive-storage internal_v1_attempt_recovery --lib`: 2 passed,
  0 failed, exit 0.
- `cargo check -p xarchive-storage --lib`: exit 0.
- `cargo check -p xarchive-desktop --lib`: current repeat PASS, exit 0; earlier
  exit 101 predates the context registration field and pending seam.
- `cargo test -p xarchive-workflow --lib writer_lifecycle -- --nocapture`:
  PASS 4/4. An initial compile failure (error conversion) and successful retry
  are retained in `/tmp/tw2tg-b5-workflow*.log`.
- `node scripts/docs-audit.mjs`: PASS, exit 0. `git diff --check`: PASS, exit 0.
- Recovery authorization source audit: production PREPARED replay enters only
  through runner-owned `recover_v2_on_runner`, whose Storage call consumes a live
  permit after admission/reservation/journal claim and containment-domain drain;
  direct permit construction in Storage helpers is test-only (`cfg(test)`). No
  runtime/delegated-cgroup acceptance is inferred.
- `cargo fmt --all -- --check`: FAIL on existing modified-file formatting
  differences; no broad formatting rewrite applied. Linux delegated-cgroup and
  Windows validation were not run.
- No Windows checks, handoff, commit, or push were performed.

### Historical cursor — 2026-10-20 lifecycle continuation

Superseded by the active cursor above. This section is retained as historical
context only; do not treat its source revision or remaining-task claims as current.

- **Owner/state:** Cross-platform Owner / `CROSS_PLATFORM_IN_PROGRESS`; no formal
  Windows handoff was in progress.
- **Branch/source:** `cross-platform/automatic-pairing-reconcile-20261002` /
  `918a29909792e34b2ef4f1c4a6a15bcb983e5cdd`.
- **Working tree:** five documentation files were already modified on entry;
  this batch keeps updating those same files and adds uncommitted edits to
  `crates/xarchive-sidecar-supervisor/src/{error.rs,lib.rs}` (failure-owner
  slice) plus `desktop/src-tauri/src/{executor.rs,batch.rs}` (failure-owner
  contract slice). No commit, push, or ownership transfer was performed.
- **Capability:** Linux x86_64 under WSL2; Cargo/Rust available.
  `cargo check -p xarchive-desktop --all-targets` passed at this source revision.
  Delegated cgroup availability has not been established. No Windows-native
  validation or implementation is claimed.
- **Change marker:** `CROSS_PLATFORM_REVIEW_REQUIRED` for cursor/evidence
  reconciliation. The failure-owner contract slice itself applies
  `CROSS_PLATFORM_CHANGE_REQUIRED` under ADR-015 clause 8 (minimal shared
  ownership/API adjustments); the factory/session outcome contract keeps that
  marker for Windows review through the formal handoff.

### Historical remaining-task snapshot — superseded by active cursor above

| Classification | Plan task / gate | Current disposition and dependency |
|---|---|---|
| **Implemented; evidence incomplete** | Linux descriptor-conditioned enrollment/startup | Explicit trusted descriptor authorizes this paired Linux path; absent/malformed handling remains fail-closed. Current-source ordinary enrollment/startup delegated fixture is ignored unless a disposable cgroup is delegated; this is not C1 acceptance. No repeat authorization decision is needed. |
| **Historical disposition; superseded by 2026-10-23 cursor** | B3–B5 runner/session and publication seam | Historical only. See active cursor for the current archive/executor mismatch and writer-role audit. |
| **Immediately executable, conditional evidence** | Descriptor parser, executor replacement, Legacy/InternalV1 and recovery regressions | Current source contains dedicated parser and InternalV1/recovery tests. Ordinary descriptor-present delegated acceptance is runnable only when an approved disposable delegated cgroup is available; do not count ignored or zero-test filters as PASS. |
| **Historical snapshot — not current authorization status** | P2 writer ownership/drain | Recorded attempt-bound Linux containment and predecessor/startup drain routes exist. `collect_attempt_facts` shuts down Sidecar, rejects retained aria2 and verifies staging. The former publication call site constructed `DrainAuthorization::after_drain(job_id, attempt)` and Storage compared identity, but that token does not prove live-session provenance or complete owner drain. Current B5 authorization remains in progress as stated in the active cursor; older fixture evidence is revision-bound. |
| **Implemented; bounded evidence** | P3 production transfer/refresh | The delegated `production_transfer_rpc_fixture_drains_recorded_writer` history exercises success, expiration/refresh, changed media, second expiration, cancellation, and failed-cleanup/same-owner retry using a protocol fixture. This is not real aria2/gallery-dl compatibility; that target is deferred to the Windows Owner. Re-run the fixture when delegated cgroup capability is available; it is ignored by default. |
| **Approved shared-contract implementation; API seam remains open** | P4/B5 session-authorized Storage prepare/publish/finalize | ADR-015 authorizes the minimal B3–B7 shared ownership/API changes (`CROSS_PLATFORM_CHANGE_REQUIRED`). Production writer registration exists in the dirty tree; archive/executor API integration still fails Desktop compilation. See active cursor and revision-bound evidence; do not use a copyable bool or type-only marker. |
| **Windows-owned** | Native coordinator/no-replace, NTFS/reparse, restart/replay, GUI/file-save and artifact checks | Accumulate for formal Git handoff after Linux shared work; no Windows result is inferred. Includes F3 native maintenance/apply adapter. |
| **Deferred** | ZIP/7z exchange | Remains excluded by approved scope. |

### Current-source validation and next action

- Source at entry was `918a29909792e34b2ef4f1c4a6a15bcb983e5cdd`; five
  documentation files were already dirty and product source was unchanged then.
  This batch adds uncommitted supervisor-crate edits on top of that base; all
  evidence below binds to HEAD plus those dirty edits.
- Current Desktop library baseline: `cargo check -p xarchive-desktop --lib`
  PASS, exit 0. The historical `SidecarStartupFailure` conversion diagnostic
  does not reproduce; it is not a current compile blocker.
- L1 source trace (updated after the contract slice): the contained-spawn
  pipe failure and `require_ready_v2` handshake failure paths return
  `SupervisorError::StartupCleanupIncomplete(StartupFailureOwner)` when cleanup
  fails, retaining the same supervisor for `retry_cleanup`. The chain is now
  wired through the runner: `JobExecutionFactory::create_for_attempt` returns
  `AttemptCreationError` (`Failed(ExecutorError)` or
  `StartupCleanupPending(owner)`); `ProductionExecutionFactory` maps a real
  `StartupCleanupIncomplete` into the pending variant instead of a string;
  `execute_session` retains the owner with the admitted attempt via
  `DeferredStartupCleanup` and attaches the durable decision as
  `SessionRunOutcome::StartupCleanupPending`; every crossing consumes the
  owner through `resolve_session_run`, which retries cleanup on the same
  supervisor and reports `SIDECAR_STARTUP_CLEANUP_INCOMPLETE` rather than
  dropping the owner when the retry fails. Persistence-error exits fall back
  to a best-effort same-owner retry on guard drop (a Drop attempt is never a
  proof). `collect_attempt_facts` still restores a retained aria2 owner into
  `context.retained_aria2` on the observed error path; the earlier suspected
  omission is not present at this HEAD.
- L1 disposition (reconciled 2026-10-20; authoritative verdict in
  `docs/validation/linux-crash-replay-20261016.md`): L1 is scoped-CLOSED on
  the shared-contract path — the production factory's pending-owner branch and
  the `SIDECAR_STARTUP_CLEANUP_INCOMPLETE` abort branch have real end-to-end
  evidence (uncontained stuck-pipe fixture
  `production_factory_retains_a_real_stuck_cleanup_owner_and_resolve_aborts`,
  PASS), and the retry-success path is covered by the boundary contract test.
  Residuals NOT accepted: the contained/delegated branch (its fixture stays
  `#[ignore]`: BLOCKED — no disposable delegated cgroup),
  contained-cleanup-failure injection (no fixture), non-startup
  shutdown-cleanup ownership (later plan work), and Windows behavior
  (NOT_RUN). Do not add a parallel lifecycle state machine and never release
  the owner after an unproven drain.
- `git diff --check`, `cargo fmt --all --check` and `node scripts/docs-audit.mjs`:
  PASS for the current batch. `systemd-run --user --scope --property=Delegate=yes`
  placed a probe in a user scope, but the cgroup control files were not writable;
  delegated fixtures are BLOCKED by missing disposable delegation. Sidecar
  `--list`: 17 unit tests, 0 ignored; Desktop lib suite: 353 passed / 0 failed /
  6 ignored (359 total). No Windows-native validation was run.
- Targeted tests across these batches: Sidecar 17/17 unit; Desktop
  `session_boundary_tests` 20/20 (including the fake-factory contract test
  `startup_cleanup_pending_owner_crosses_the_boundary_and_resolves_same_owner`,
  which covers the retry-success branch); Desktop full lib 353 passed / 0
  failed / 6 ignored, including the real-fixture
  `production_factory_retains_a_real_stuck_cleanup_owner_and_resolve_aborts`
  (uncontained stuck-pipe descendant, ~4.2s) which covers the real production
  pending branch and the retry-failure abort branch; `cargo check -p
  xarchive-desktop --all-targets` and `cargo fmt --all --check` PASS.
- **Next concrete action:** (1) L1 reconciliation is recorded —
  `docs/validation/linux-crash-replay-20261016.md` holds the dated scoped-CLOSED
  verdict with residuals; (2) the contained/delegated branch stays BLOCKED
  until a disposable delegated cgroup exists; (3) the B5 move-only facts
  publication slice is complete (facts consumed by move through
  `publish_verified_attempt_facts`, no `SidecarArchiveResult` clone);
  (4) `JobExecutionResult`/`JobExecutionError` are now move-only (`Clone`/
  `PartialEq`/`Eq` derives removed; test fake uses `Option` + `take()`);
  `files_copied` now carries `transfer_file_count` (the transfer-verified
  count) instead of re-derived `facts_files.len()`. Next is the integrated
  B3–B5 authorization seam — pass typed drain authorization (retained
  drained owner) and live-session/destination binding into Storage's
  `publish_prepared_internal_rename_v2*` so PREPARED is not authorized by
  manifest/attempt identity alone. Labels L2/L3 are retired in favor of the
  plan's P/B numbering. Keep production v2 fail-closed; no Windows result
  is inferred.

### 2026-10-20 failure-owner implementation and contract slices

- Slice 1 — supervisor (`crates/xarchive-sidecar-supervisor/src/{error.rs,lib.rs}`):
  `SupervisorError::StartupCleanupIncomplete` now carries a move-only
  `StartupFailureOwner` (`new`, `startup_error()`, `retry_cleanup`) out of the
  contained-spawn pipe-failure and `require_ready_v2` handshake-failure paths;
  a failed retry returns ownership intact. The misleading
  `LinuxContainment::create` path-rejection setup test was removed (it never
  touched the spawn-failure owner), and
  `startup_failure_owner_retries_cleanup_on_the_same_supervisor` proves a
  failure retains the same supervisor and a later retry succeeds on it.
- Slice 2 — runner contract (`desktop/src-tauri/src/{executor.rs,batch.rs}`,
  `CROSS_PLATFORM_CHANGE_REQUIRED` under ADR-015 clause 8): a new
  `AttemptCreationError` gives `create_for_attempt` a move-only owner channel;
  the production factory maps a real `StartupCleanupIncomplete` into
  `StartupCleanupPending` instead of a `SIDECAR_START_FAILED` string;
  `SessionRunOutcome::StartupCleanupPending { job_id, decision, owner }` (the
  enum is now `Debug`-only, without `Clone`/`PartialEq`) keeps the durable
  decision attached to the owner; `DeferredStartupCleanup` holds the owner on
  every `execute_session` exit with a best-effort Drop fallback for
  persistence-error paths; `resolve_session_run` retries cleanup at each of the
  four boundary crossings (`execute_persisted_on_runner`, the candidate
  recovery loop, v2 startup recovery, the fire-and-forget redispatch) and maps
  a failed retry to `SIDECAR_STARTUP_CLEANUP_INCOMPLETE`. All fake factories
  moved to the new error type; ordinary `Failed` behavior is unchanged.
- Slice 3 — real-supervisor fixture (same file,
  `production_factory_retains_a_real_stuck_cleanup_owner_and_resolve_aborts`,
  `#[cfg(target_os = "linux")]`, no delegation needed): the fixture forks a
  setsid descendant that keeps both pipes open, so the uncontained production
  spawn path fails its handshake and every shutdown attempt for real instead
  of by assertion. It proves `create_for_attempt` returns a genuine
  `StartupCleanupPending` owner (runtime ~4.2s) and that `resolve_session_run`
  maps the failed same-owner retry to `SIDECAR_STARTUP_CLEANUP_INCOMPLETE`
  rather than dropping the owner. Desktop full lib after this addition:
  353 passed / 0 failed / 6 ignored.
- Validation (all exit 0; base HEAD
  `918a29909792e34b2ef4f1c4a6a15bcb983e5cdd` plus the uncommitted source and
  documentation edits): `cargo test -p xarchive-sidecar-supervisor` 17 passed /
  0 failed (the four delegated integration tests remain `#[ignore]`, BLOCKED:
  no disposable delegated cgroup); Desktop `session_boundary_tests` 20/20
  including the new
  `startup_cleanup_pending_owner_crosses_the_boundary_and_resolves_same_owner`;
  Desktop full lib 353 passed / 0 failed / 6 ignored;
  `cargo check -p xarchive-desktop --all-targets`, `cargo fmt --all --check`,
  `git diff --check` and `node scripts/docs-audit.mjs` PASS.
- Limits recorded, not hidden: the contained/delegated spawn branch
  (`production_factory_contained_handshake_and_drop_writer_group`) remains
  `#[ignore]` (BLOCKED: no disposable delegated cgroup), and no fixture
  injects a contained-cleanup failure at all. A pre-existing test-hygiene leak
  (`desktop/src-tauri/job-1.lock` from `ProbeExecution` fixtures with an empty
  `lock_dir`) was observed, attributed to existing tests, and only removed as
  a local artifact — no unrelated test change was made. L1 is not closed and
  L2/L3 are not entered. Cross-platform Owner; no commit, push, handoff, or
  Windows result in these slices.

### 2026-10-20 B5 move-only facts publication slice

- Slice — runner publication (`desktop/src-tauri/src/archive.rs`):
  `execute_archive_context` now consumes `AttemptArchiveFacts` by move through
  the new `publish_verified_attempt_facts` helper instead of cloning
  `facts.metadata` and `facts.files` into a replayable `SidecarArchiveResult`.
  The helper destructures the facts value by move: `facts_identity` anchors the
  manifest and debug assertions, `facts_files`/`facts_staging`/`facts_count`
  drive hash/rename/media publication, `facts_retained_aria2` is asserted
  drained (Linux only), and `facts.metadata` is acknowledged with `_` — it was
  dead data in publication in the original code too (`ArchiveMetadata` is built
  from `request`, not from `facts.metadata`), so this is semantics-preserving,
  not a behavior change.
  `collect_attempt_facts` still restores a retained aria2 owner into
  `context.retained_aria2` on observed error paths; the suspected omission is
  not present at this HEAD. `execute_archive_context` returns
  `Ok((context, JobExecutionResult))` with `files_copied` from `facts_files.len()`,
  unchanged from the original `result.files.len()`.
- Validation (all exit 0; base HEAD `918a29909792e34b2ef4f1c4a6a15bcb983e5cdd`
  plus uncommitted source and documentation edits): Desktop full lib
  353 passed / 0 failed / 6 ignored; `cargo check -p xarchive-desktop
  --all-targets`, `cargo fmt --all --check`, `git diff --check`,
  `node scripts/docs-audit.mjs` all PASS. `cargo test -p xarchive-sidecar-supervisor`
  17 passed / 0 failed unchanged.
- Cross-platform Owner; no commit, push, handoff, or Windows result in this
  slice. Production v2 stays fail-closed.

### 2026-10-20 continuation reconciliation

- Git recheck: branch `cross-platform/automatic-pairing-reconcile-20261002`,
  HEAD `918a29909792e34b2ef4f1c4a6a15bcb983e5cdd`, equal to
  `origin/cross-platform/automatic-pairing-reconcile-20261002`. Five
  documentation files remain dirty; product sources compare clean to HEAD. No
  product source edit, commit, push, or handoff was performed in this
  continuation.
- Re-read the applicable ADR-015 in `docs/architecture/decisions.md` and Plan
  §P0–P6. B0's current source/cursor reconciliation is complete; the approved
  architecture remains unchanged (`CROSS_PLATFORM_CHANGE_REQUIRED` for the
  production seam). No extra authorization or Windows result is inferred.
- The checkout contradicts the previous carry-forward summary: the committed
  source at HEAD already wires the session boundary and invokes Storage v2, while the archive
  job still returns cloneable outcomes and Storage has no live-session/drain
  authorization parameters. The PREPARED authorization is therefore incomplete.
- Validation this continuation: workflow `writer_lifecycle` 2/2 PASS; the
  Storage v2 name filter matched zero tests and is NOT PASS. Desktop check and
  attempt-facts filter both failed before test execution on the owner-bearing
  `SidecarStartupFailure` -> `SupervisorError` conversion at `executor.rs:1300`.
  No Windows-native, delegated-cgroup, full regression, or C1 acceptance is
  claimed. Production v2 remains fail-closed.
- No product source was changed. `git diff --check` and docs audit PASS after
  cursor edits. The immediate next task is a semantics-preserving mapping of the
  startup error into the factory error while retaining the complete failure
  payload, followed by targeted Desktop checks and then the integrated B3–B5
  authorization seam; do not weaken the cleanup owner or C1 gate.
## Historical cursor — 2026-10-18 dev baseline integration and Windows handoff

### Current canonical revisions

- Target integration branch: `dev`.
- Cross-platform source branch: `cross-platform/automatic-pairing-reconcile-20261002`.
- Source revision: `76d8131280db2572ceaa96b6b22739e72be8eda7`.
- Before integration, `dev` was `6060f5a2d554d32fa8400f7f5084319b19fabeb1`, an ancestor of the source.
- Integrated dev revision: see the commit containing this cursor update.
- Uncommitted state: none in the final handed-off revision.
- Current owner after handoff: Windows Platform Owner.

The source branch is the fast-forward successor of `dev`; this integration does not
replay or squash commits. Previous Linux validation records remain bound to their
recorded source revisions. This documentation/integration step adds no new product
validation result and does not claim Windows acceptance.

### Current work and next owner

The shared F3/G work and Linux evidence are recorded in the sections below and in
the linked validation records. Windows-owned `accept_record_import` native adapter,
maintenance/drain integration, NTFS/reparse behavior, and native GUI/file-save
acceptance remain pending. Windows Owner should update the Windows worktree through
the formal Git workflow, inspect for local work, then implement and validate against
the exact integrated `dev` revision. ZIP/7z exchange remains explicitly deferred.

This Linux WSL2 session has no designated `E:\Projects` or `E:\Scratch` workspace
and performs no Windows-native validation. No uncommitted product changes are
included in this handoff.

### A + P1 implementation continuation (supersedes the mapping decision below)

User approved A + P1 in Act mode. Added migration 0020 exchange ledger, existing
directory resolution with directory-relative archive media, transactional archive
facts/ledger imports, canonical conflict preview, and Linux archive apply.
Export accepts archive kind/root and imported Tweet IDs; UI exposes these choices.
Storage 170 PASS, Desktop 350 PASS/6 default ignored, frontend 230 PASS and Vite
build PASS in this continuation. Storage/Desktop Clippy exit 0 (warnings remain).
Evidence prefixes: `/tmp/tw2tg-p1-storage-r3`, `tw2tg-p1-desktop-full`,
`tw2tg-p1-ui`, `tw2tg-p1-ui-build`, `tw2tg-p1-clippy` (log/exit files).
Native P1 IPC round-trip passed 5/5, exit 0 (`/tmp/tw2tg-p1-native.log` and
`.exit`); embedded build exit 0. Artifact SHA-256:
`0e9b684a11dea2001bf256b54c7b648929a1bd75980308f1cd3e9549950209e2`.
Final acceptance reconciliation remains pending; do not reuse the old source
fingerprint for these edits. No commit,
push, immutable handoff or Windows acceptance. Owner remains Cross-platform.

- Owner: Cross-platform Owner; state: `CROSS_PLATFORM_IN_PROGRESS`.
- Branch: `cross-platform/automatic-pairing-reconcile-20261002`.
- Base source: `14f465b48d999296fa3ed054af0c46de1d389476`; working tree dirty.
- No commit, push, or formal Windows handoff performed in this repair round.
  Previous active-cursor commit/push and G-completion claims are withdrawn:
  they were not established by trustworthy observed command results.
- Fixed JSX function termination, mixed-verdict original indices, input-change
  preview invalidation, flat response serialization, and post-drain whole-set
  evidence rejection. Duplicate, empty, and out-of-range selections fail closed.
  Shared evidence resolution rejects existing symlinks below the selected root.
  Empty-media records retain the existing evidence contract.
- Removed unnecessary dependency additions; Cargo manifest and lockfile now
  match the base revision. Unknown Desktop lock files remain untouched.

### Observed validation of base source plus uncommitted repair

Environment: Linux WSL2 `6.18.54.1-microsoft-standard-WSL2`, Node `v26.7.0`,
Rust `1.98.0`. Method: local automated/module/static checks; priority P2.
Expected: invalid evidence cannot reach import, response fields match UI, and
related module tests/build remain green. Evidence is local and not committed.

| Check | Result | Evidence (all exit 0) |
|---|---|---|
| Storage library | PASS: 166 | `/tmp/tw2tg-resume-storage.log` |
| Desktop library | PASS: 346, 6 ignored | `/tmp/tw2tg-resume-desktop-full.log` |
| Frontend tests | PASS: 228 | `/tmp/tw2tg-resume-ui-final.log` |
| Vite production build | PASS | `/tmp/tw2tg-resume-build-final.log` |
| Formatting and diff whitespace | PASS | `/tmp/tw2tg-resume-final-check.json` |

Six ignored tests were not executed; no acceptance is inferred from them.
Build has a non-fatal mixed static/dynamic import warning. This is module-level
Linux evidence, not integrated G completion or Windows native/NTFS/GUI evidence.
Artifact identity: uncommitted source delta, no release executable produced.
Reuse requires unchanged code/dependencies/environment; otherwise revalidate.

Current continuation supersedes the table above: strict versioned JSON/YAML
download/archive documents now enter the production command, not raw arrays.
Preview validates an existing root, reports existing metadata conflicts, and
returns a revision bound to input/canonical root (Unix device/inode included).
Acceptance checks revision/evidence after drain, supports cancellation before
commit, and uses async command dispatch so cancellation can reach the waiter.
Job-based canonical download-record JSON/YAML export is wired to the page.
Tauri arguments use camelCase. Archive final-path evidence is checked as well.

Current observed results: Core 49; Storage 166; Desktop 349 with six default
ignored; frontend 230; Sidecar 101; Workflow module/integration/doctests PASS.
All six Linux-only ignored Desktop checks were separately executed and passed
(two real-tool loopback tests plus four delegated lifecycle/recovery tests).
Both delegated Workflow containment tests passed. Embedded Linux Tauri WDIO
passed four tests including the actual record-preview IPC/root validation.
The initial plain Cargo debug smoke failed because it targeted an unavailable
devUrl; rebuilding with Tauri embedded assets fixed the validation setup, not
product code. Both attempts are retained. No Windows PASS is inferred.

Evidence and remaining acceptance limitations:
[`../validation/linux-crash-replay-20261016.md`](../validation/linux-crash-replay-20261016.md#2026-10-18-g-production-entry-reconciliation).
Source base remains the SHA above plus dirty changes; local source fingerprint
`85e4bdd5c88e99e5fcff607939076ec9bd76c79015dec49e5968dfb38abdafa8`.
Identity manifest: `/tmp/tw2tg-g-source-final.json`.
Unknown `desktop/src-tauri/{job-1,de139956db27bca9b}.lock` preserved.

Nested strict metadata/duplicate keys, structural private-URL/non-portable-path
export refusal, and selective UI acceptance are now implemented and tested.
Final Core 49, Desktop 349, frontend 230 and embedded WDIO 4 PASS; see latest
evidence suffixes `core-close`, `desktop-close2`, `ui-select`, `build-select`,
`lint-close2`, `wdio-final`. Compile failure in `desktop-close`/`lint-close`
(wrong redaction-helper arity) is retained and corrected in `close2`.

### Current next action (2026-10-18 reconciliation)

A + P1 supersedes the old final_path decision gate. Job/Tweet/Batch export and
preview/transaction conflict parity are implemented. Current checks: Storage 172,
Desktop 351 / 6 default ignored, frontend 230, Core exchange 5, maintenance 3,
embedded native WDIO 5 PASS. Build/fmt/diff/docs PASS; Clippy exit 0 with warnings.
Evidence prefix `/tmp/tw2tg-next-`; identity `/tmp/tw2tg-next-source.json`.
Code fingerprint `ec7ac03cfb8ca4375bcd1e86225e72b3e7c973c32432ef2318dacf69e8255f93`.
Artifact SHA-256 `489cb09a40a34f4f16d20c1b00c5ad25319df4938f025b3e7c3c10c15437790d`.
Older counts/fingerprints above are historical, not current acceptance identity.

### Authorized Git synchronization — 2026-10-18

User explicitly authorized batched commits and GitHub push. Storage batch:
`81205ac`; Desktop batch/source revision: `16b6be05bb587fa929ebfabaa2a9d18661b6d49c`.
Committed code blobs match the tested `/tmp/tw2tg-next-source.json` manifest;
this binds existing Linux evidence by exact content, not a claimed post-commit
rerun. Documentation synchronization is the following commit; delivery revision
is the branch tip containing this section. Push verification remains a separate
operation; consult remote branch state, not an assumed success.

No tracked implementation changes remain after these batches. Two unknown
untracked local files `desktop/src-tauri/{job-1,de139956db27bca9b}.lock` are
preserved and excluded from delivery. Owner remains Cross-platform; GitHub sync
is not a platform ownership transfer or Windows acceptance.

Next concrete work: Windows-owned `accept_record_import` adapter and native
maintenance/NTFS/reparse/GUI acceptance (WQ-F3-IMPORT, WQ-F3-GUI), after explicit
platform handoff. ZIP/7z remains deferred. Overall cross-platform F3/G is not
complete; not READY_FOR_WINDOWS by this synchronization alone.

## Historical cursor — 2026-10-17 metadata equivalence / D1 contract

Branch `cross-platform/automatic-pairing-reconcile-20261002`, source HEAD
`777e0b4cd58c825f9d5d21da6098932d62e0e43d`; dirty; Cross-platform Owner.
No commit/push or ownership transfer; unknown lock file preserved.
Previous cursor below is historical. Real-tool evidence independently checked.
Added cross-engine published metadata equality (only per-job `archived_at`
excluded, separately asserted present). Controlled fixture remains controlled;
this is NOT live X extraction or full real-account metadata acceptance.
`/tmp/tw2tg-c1-equivalence-r3.{json,log,exit}`: 2 PASS, exit 0,
binary SHA-256 `eb92d16736f93182f96f5807e3cad7d52d7f8bd775a0a6e826749bb9746bc19c`.
Earlier equivalence attempts retained: fixture indentation error, then expected
per-job timestamp mismatch; neither is evidence of a production defect.
C1 matrix final acceptance remains to be recorded; do not infer unconditional C1
acceptance from the conversational progress report.

D1 started test-first: distinct `MetadataOutputSettings` JSON/YAML DTO in
`desktop/src-tauri/src/executor.rs`; historical `BatchOutputSettings` untouched.
Red evidence `/tmp/tw2tg-d1-contract-red.{log,exit}` (missing type, exit 101).
Green `/tmp/tw2tg-d1-contract-green.{log,exit}`: 1 PASS, exit 0. Added a pure
same-DTO JSON/YAML serializer with four-switch semantic-equivalence coverage;
`/tmp/tw2tg-d1-formats.{log,exit}` must be reconciled before use.
No v4 dispatch, YAML publication, recovery extension or UI
integration implemented yet. Next: verify green, add ExecutionSpecV4 dispatch,
carry distinct format identity through archive context/recovery without changing
v1-v3 TXT semantics; preserve batch inherited snapshots. Continue F2/F3/G after
D1. No claim that remaining executable work is blocked. Terminal integration
intermittently interrupts commands; missing exit evidence is not PASS.

## Historical cursor — 2026-10-17 real-tool acceptance continuation

Branch `cross-platform/automatic-pairing-reconcile-20261002`; source HEAD
`777e0b4cd58c825f9d5d21da6098932d62e0e43d`; dirty; Cross-platform Owner.
No commit/push/owner transfer; unknown `desktop/src-tauri/job-1.lock` preserved.
Approved architecture unchanged. Earlier tool-unavailable stop is superseded:
Ubuntu package downloads and direct PyPI access work. Actual aria2 1.37.0 and
gallery-dl 1.31.10 provisioned under `/tmp/tw2tg-c1-real-tools`, not system-wide.

New ignored tests run the production transfer and ordinary persisted/startup
archive chain with both real engines fetching loopback bytes; preview, metadata
and DB final paths agree and both reach COMMITTED. Controlled extraction is NOT
live X extractor acceptance or full metadata equality. Reproducible harness:
`scripts/validate-real-download-tools.py`; evidence
`/tmp/tw2tg-c1-real-final.{json,log,exit}`: 2 PASS, exit 0; current library artifact
SHA-256 `f1dd1800e1c0346e847cb8655dc7e2bec8db37148686dd7468274386f21f35d4`.
Desktop `/tmp/tw2tg-c1-real-desktop.{log,exit}`: 334 PASS/6 ignored, exit 0.
Initial fixture compile/config/frozen-dataclass failures retained; no product
behavior changed to fix them. Docs/whitespace checks passed before this cursor.

Next concrete task: audit this bounded real-tool evidence against the existing
C1 matrix, explicitly distinguish final-path equality from full business metadata
equality, then close the applicable Linux C1 gate if justified and implement D1.
D1 entry inspected: frozen `BatchOutputSettings`/execution v1-v3 currently carry
`export_text`; use explicit new version dispatch, never rename that field to YAML.
Storage `ArchiveRecoveryManifestV2` has only JSON/TXT export flags and
`ArchiveService::publish_prepared_internal_rename_v2` serializes before PREPARED.
Batch `inherited_execution_spec` must preserve old snapshots. Existing Desktop
`serde_yaml = 0.9` is confirmed; no new YAML dependency was added.
D1/F2/F3/G are unfinished, not declared blocked by missing tools. Windows gates
remain separate. Shell integration repeatedly failed completion capture and
occasionally injected Ctrl-C; rely on independently read evidence/exit files.

## Historical cursor — 2026-10-17 C1 production acceptance reconciliation

This is the current cursor; all subsequent dated cursors are historical and
superseded where they conflict. Option A and conditional Linux pairing remain
approved; no renewed architecture/candidate decision is requested.

Branch `cross-platform/automatic-pairing-reconcile-20261002`; source HEAD
`777e0b4cd58c825f9d5d21da6098932d62e0e43d`; dirty, Cross-platform Owner.
No commit/push/owner transfer. Unknown `desktop/src-tauri/job-1.lock` untouched.

Completed: independently checked prior exit/log evidence, reran current affected
subsystems and delegated checks, built the production-entry C1 matrix in
`../validation/linux-crash-replay-20261016.md`. Fixed candidate media/manifest
binding before replay mutation; five-case PREPARED missing/corrupt/unsupported/
identity/media regression preserves journal, candidate and staging bytes.
Storage 157 PASS; Desktop 334 PASS/4 ignored; delegated 4 PASS; Clippy exit 0
with warnings. Logs `/tmp/tw2tg-c1-review-*`; intermediate failures retained.

C1 overall remains unaccepted: actual-tool/both-engine output acceptance lacks
aria2c and gallery-dl (PATH, standard/local binary paths and current venv checked).
Protocol-correct fixtures prove production call paths, not real-tool compatibility.
No approved equivalent execution channel or provisioned actual-tool fixture was
found. Next concrete task: provision approved actual tools/fixtures and verify
both transfer modes/final-path equivalence through the conditional Linux entry,
then decide C1 against the matrix. Do not weaken that target or enable Windows.
D1 remains dependency-waiting per Plan section 9, then F2 -> F3 -> G. Windows
adapter/native/NTFS/GUI work remains Windows-owned, not a Linux implementation
blocker. No remaining independent production edit is identified at this cursor;
the stop condition is unavailable actual-tool acceptance capability plus ordered
downstream dependencies, not a passing diagnostic batch or renewed user decision.

## Historical cursor — 2026-10-17 approved option A implementation

Supersedes the decision-required stop in the historical cursor below. User
approved option A. Field audit is recorded in
`../development/recovery-candidate-contract.md`: all currently normalized business
fields are consumed by the atomic merged-business-record finalization; stable
submission facts cannot reconstruct them. Explicit nested field allowlists now
prevent portable DTO growth from silently expanding candidate storage. Structured
business URLs reject credentials/query strings/transport hosts before PREPARED.
Safe legacy candidates retain identical JSON/digests; unsafe/unknown candidates
fail closed without mutation. Old COMMITTED cleanup remains a separate task.

Same branch/source HEAD and dirty ownership as below; no commit/push. Evidence
`/tmp/tw2tg-plan-a-*`: Storage final2 156 PASS; Desktop r2 334 PASS/4 ignored;
delegated r2 4 PASS; Clippy final2 and formatting exit 0. Intermediate failures
are recorded in the Linux validation history, not overwritten.
Next: reconcile C1 production acceptance matrix, particularly
real-tool versus fixture evidence, then close applicable shared gates before D1.
No C1, Windows/native/GUI or real-tool acceptance follows from these module runs.

## Active cursor — 2026-10-17 C1 candidate lifecycle correction

Branch `cross-platform/automatic-pairing-reconcile-20261002`, source HEAD
`777e0b4cd58c825f9d5d21da6098932d62e0e43d`, dirty, Cross-platform Owner.
No commit/push/owner transfer; unknown `desktop/src-tauri/job-1.lock` retained.
Conditional paired Linux enablement authorization remains valid; do not ask again.

Completed this continuation: replacement validation failure preserves live old
executor; controlled startup exit 2; strict descriptor tests; redacted application
log readback; pre-PREPARED drain/successor recovery including INTERRUPTED 1 -> 2;
historical JSON/TXT switch preservation; COMMITTED claim exclusion; PREPARED
execution errors retain startup candidates. See latest Linux validation record.

The previous claim that no candidate exception exists is corrected: approved Plan
§5.6 explicitly permits a separate minimum attempt-bound business candidate with
lifecycle and cleanup rules. This does not explicitly approve the entire portable
DTO as that minimum. Candidate existence does not need renewed authorization;
the exact permitted PREPARED data scope remains a narrow decision.

Implemented: PREPARED retains the exact typed business metadata needed to restore
the business transaction, independently of exports; failed finalization retains
it; successful finalization deletes it in the same SQLite transaction as business
facts/events/COMMITTED. COMMITTED replay no longer requires this temporary copy.
No signed transport URL/header/cookie fields were added; the immutable manifest
remains minimum-facts. UI distinguishes business records, temporary candidate and
manifest. Existing pre-fix committed candidate rows are not silently rewritten by
read-only replay; broader data cleanup is not claimed.

Latest evidence `/tmp/tw2tg-c1-candidate-*`: Storage 154 PASS; Desktop 334 PASS /
4 ignored; delegated-final 4 PASS; UI-green 226 PASS; UI-build and clippy-final
exit 0 (warnings retained). Initial regression RED and failed intermediate runs
are retained, not overwritten; see Linux evidence. C1 review remains in progress,
next concrete task: resolve whether the complete typed business DTO (including
text/author/relationships) is permitted only while PREPARED, then retire atomically
at COMMITTED as implemented, or whether those fields are prohibited even there.
The latter requires an approved alternative business recovery source; do not drop
fields or silently weaken transactional recovery. Classification DECISION_REQUIRED
/ CROSS_PLATFORM_CHANGE_REQUIRED. D1 -> F2 -> F3 -> G remain dependency-waiting.
Lifecycle/disclosure correction and affected verification are independent work now
completed; no other production milestone may bypass the C1 contract gate. No
Windows/native/real-tool acceptance is inferred. Stop condition: this remaining
user contract decision blocks C1 and all downstream executable production work.

## Latest cursor — 2026-10-17 conditional Linux opt-in validation

Continuation update (supersedes open-item list below): controlled startup refusal
now exits 2 with sanitized stderr; replacement invalid-launcher regression
preserves the old executor and permits recovery, then successfully replaces after
restoration. Application log-page readback proves refusal/contention diagnostics
without raw errors. Descriptor rejects non-regular files and symlinks; trusted
deployment owns Python/launcher ancestors (no hostile-same-user guarantee).

Production review found and fixed two additional C1 gaps: enrolled QUEUED attempt
0 jobs now recover through the existing runner/session execution boundary when
the process exited before scheduling; started attempts with missing journals stay
refused without mutation. Historical v2 publication now honors JSON/TXT switches
before PREPARED using create-new synced writes, independently of internal recovery.
Four historical switch combinations plus export-collision refusal are covered.
Current logs `/tmp/tw2tg-c1-current-*`: Storage 154 PASS, Desktop 333 PASS/4 ignored,
delegated serial 4 PASS, Clippy exit recorded separately. C1 is still under review,
not accepted merely because these sub-batches pass. Next concrete action: audit
pre-PREPARED interrupted/startup states and COMMITTED claim exclusion against
the approved lifecycle before closing C1, then activate versioned D1. No commit,
push, owner transfer, Windows acceptance or architecture re-plan.

Latest lifecycle review supersedes the attempt-0-only description above:
pre-PREPARED QUEUED/VALIDATING/METADATA_READY/DOWNLOADING/INTERRUPTED now drain
the old writer domains before entering the successor claim under existing
runner/session scopes. The delegated fixture covers interrupted attempt 1 -> 2
and complete; published DOWNLOADED without journal remains refusal/no mutation.
PREPARED execution errors no longer persist FAILED and disappear from startup
candidates. All three Storage claim APIs exclude both PREPARED and COMMITTED
in both journal generations; COMMITTED/DOWNLOADED regression proves no attempt
or event mutation. Latest `/tmp/tw2tg-c1-acceptance-*`: Desktop 334 PASS/4 ignored,
delegated serial 4 PASS, Clippy exit 0 (warnings). Storage 154 PASS:
`/tmp/tw2tg-c1-claim-storage-r2.*`. Reconcile docs audit and final diff, then review
remaining C1 acceptance/approved D1 dispatch call sites. No overall acceptance
or valid stop condition is asserted by this checkpoint.

Supersedes older disabled-entry descriptions below. Same branch/source
`cross-platform/automatic-pairing-reconcile-20261002` /
`777e0b4cd58c825f9d5d21da6098932d62e0e43d`; dirty, Cross-platform Owner,
no commit/push or ownership transfer. Unknown `desktop/src-tauri/job-1.lock` retained.

Authorized external trusted-launcher descriptor is wired into Runtime initialization
and replacement. Provisioned Linux pairs ordinary persisted v2 enrollment with
public startup recovery; unprovisioned/Windows paths retain historical gates.
Delegated production scheduler fixture now submits through the ordinary service
instead of manually inserting a v2 job, and exercises Runtime initialization and
replacement. Setup contract: `docs/development/setup.md`.

Current evidence: Desktop 332 PASS/4 ignored; delegated serial 4 PASS; Storage
152 PASS; Desktop Clippy exit 0 (warnings remain); docs audit PASS. Logs and
limitations: `docs/validation/linux-crash-replay-20261016.md` latest section.
No Windows or real-tool compatibility claim. C1 final acceptance review remains
open: explicit invalid-descriptor startup UX, replacement failure-preserves-old
runtime coverage, and security/diagnostic review must be closed before declaring
C1 complete or activating D1. D1's approved version-dispatch/JSON-YAML contract
was inspected; no D1 production implementation was started. F2/F3/G remain ordered
dependencies, not a new authorization request.

## Authoritative execution cursor — 2026-10-17 P4/P6 continuation

Supersedes all cursors below. Branch
`cross-platform/automatic-pairing-reconcile-20261002`, source
`777e0b4cd58c825f9d5d21da6098932d62e0e43d`, dirty, Cross-platform Owner.
No commit/push/ownership transfer; unknown `desktop/src-tauri/job-1.lock` retained.

This entry is historical and superseded by the 2026-10-19 active cursor and
subsequent implementation/evidence. The later authorization allowed paired Linux
enrollment/startup only with explicit containment, not unconditional/default
enablement; the descriptor contract was subsequently implemented and documented
in `docs/development/setup.md`. Do not repeat the stale claim that runtime
constructors lack containment wiring or request the already-granted conditional
enablement permission. C1/P6 acceptance is still open and must be calibrated
against current-source evidence; Windows gates remain separate.

decision is permission for the separately scoped paired Linux enrollment/startup
enablement review and implementation conditional on all C1 acceptance gates,
not approval of a new architecture. Until then do not change either default.
Historical acceptance-review continuation: added JOB_COMPLETED abort-trigger
rollback and disk reopen to the v2 transaction test; see its dated Linux
validation record. Its following conclusions that paired Linux enablement still
needed permission, ordinary enrollment remained InternalV1, and both defaults
were disabled are superseded by the later conditional implementation described
above. ADR-015 clause 8 continues to prohibit unconditional production v2 and D1
enablement before the applicable C1 gate; it does not revoke the later explicitly
authorized descriptor-gated Linux path.

- Implemented atomic v2 DownloadCompleted with Storage archive/media, DOWNLOADED,
  Telegram intent and COMMITTED transaction. Desktop terminal completion avoids
  duplicate download events and retains historical COMMITTED-without-event
  compatibility. Trigger-induced event failure proves rollback and replay.
- Gated startup returns a joinable per-Job result: success, contention/no mutation,
  or diagnostic error/no durable failure mutation. v2 journal validation runs
  under runner/Job/destination scopes, before historical unfenced dispatch.
  No automatic retry loop or successor attempt; a subsequent explicit gated
  startup retries the original journal. Default startup gate remains disabled.
- Crash fixtures now remove all effects of the simulated uncommitted transaction,
  not just reset phase/state; repeated recovery expects one download/completion
  event. Missing journal retries and malformed journal rejection preserve state.
- C1/P6 is not declared complete. This historical statement that ordinary
  enrollment remains InternalV1 and public startup is disabled predates the
  descriptor-gated paired Linux implementation and is superseded by the later
  current-source evidence. Continue to distinguish the explicitly provisioned
  Linux path from the no-descriptor/Windows paths, which retain historical gates.
- Remaining dependency matrix: D1 waits for integrated C1; F2 waits for D1 plus
  frozen exchange/maintenance contract; F3 waits for F2 plus record/schema and
  container dependency/license decisions; integrated G waits for implemented
  features. Windows native/NTFS/real-tool/GUI work remains Windows-owned.
- Next concrete task: complete the C1 enablement acceptance review at
  `StorageJobPersistence::create_or_reuse`, `ExecutorRuntime::recover_startup`,
  batch/retry/resume entry points; retain the approved architecture. If approved,
  implement the paired entry change and user-visible recovery-result consumer
  before advancing D1. Current evidence and limitations are in the Linux record.
- Verified final source: Storage 152 PASS; Desktop serial 331 PASS / 4 ignored;
  separately delegated serial 4 PASS; Clippy exit 0 with warnings; docs audit and
  diff-check PASS. Parallel fixture/environment failures are retained, not erased.
- Stop condition: current permitted P4/P6 corrections and independent validation
  are complete; remaining production paths require the explicitly reserved
  enablement decision or their dependent/frozen-contract gates above. This is
  not overall completion and not a Windows blocker. Do not silently enable v2.

## Active implementation cursor — 2026-10-17 gated C1 integration

Supersedes the documentation-only/decision-only cursor below. Branch remains
`cross-platform/automatic-pairing-reconcile-20261002`, source HEAD
`777e0b4cd58c825f9d5d21da6098932d62e0e43d`, dirty, Cross-platform Owner.
No commit, push or formal handoff. Existing documentation edits and the unknown
`desktop/src-tauri/job-1.lock` are retained.

- Implemented Linux gated startup runner/session replay of the original journal
  attempt, scoped writer drain, Storage replay and attempt-fenced terminal events.
  Ordinary startup still calls the disabled gate; enrollment remains InternalV1.
- Connected persisted naming snapshots to the existing renderer before PREPARED;
  journal, metadata and Telegram intent use final paths. Shared lifecycle changes
  are `CROSS_PLATFORM_CHANGE_REQUIRED` under ADR-015, not production enablement.
- Verified Desktop 331 PASS / 4 ignored; separately delegated production protocol
  fixture 1 PASS, including template names, contention, all rename phases,
  directory-commit recovery, repeated COMMITTED verification and corrupt/missing
  journal refusal. Clippy exit 0 with warnings. See Linux evidence continuation.
- Goal is incomplete: next review the gated recovery error/reporting policy and
  P4/P6 completion-event atomicity against the full exit matrix, then conduct the
  separately reserved enablement review. D1/F2/F3/G are not completed or enabled.
  Windows native/NTFS/real-tool/GUI acceptance remains Windows-owned.

## Current execution cursor (2026-10-17 continuation; no handoff)

### Authoritative resumed cursor — supersedes historical cursors below

- Branch: `cross-platform/automatic-pairing-reconcile-20261002`; source:
  `777e0b4cd58c825f9d5d21da6098932d62e0e43d`. Owner remains Cross-platform Owner.
  Entry state: tracked tree clean, untracked `desktop/src-tauri/job-1.lock` retained.
  This continuation changes documentation only; no commit, push or ownership transfer.
- Current-source verification: Storage 151/151, startup 8 PASS / 1 ignored,
  ordinary persisted scheduler 1/1, batch module 12/12. Separately delegated:
  explicit-v2 production publication 1/1, owner-SIGKILL successor drain 1/1,
  production transfer/refresh protocol matrix 1/1. All recorded exits are zero.
  Evidence and exact artifact hashes: Linux incremental record, 2026-10-17 section.
- Remaining matrix: P1–P5 and explicit-v2 P6 evidence is available, but is not
  ordinary-entry enablement or real-tool compatibility acceptance. No new product
  failure or independently authorized production change was identified.
  Ordinary v2 enrollment/startup rejection removal needs the separately reserved
  enablement review (ADR-015 clause 8; Plan P6); the approved architecture is not
  reopened. D1 waits for C1, F2 waits for D1, F3 waits for F2 and its schema gates,
  integrated G waits for those features. Windows adapter/native/NTFS/real-tool/GUI
  work remains Windows-owned, not a reason to install aria2 on Linux.
- Goal remains incomplete. Stop reason: remaining production paths are blocked by
  explicit enablement approval or dependent feature gates, with no independent
  implementation path found in the approved order. Next concrete batch, after
  enablement scope is authorized: review `StorageJobPersistence::create_or_reuse`
  (`executor.rs`, InternalV1 enrollment) together with `recover_startup`
  (`ARCHIVE_RECOVERY_V2_NOT_READY`), preserving Legacy/InternalV1 dispatch and
  requiring the same drain/session/fenced replay lifecycle. Do not remove either
  gate merely because fixture checks passed.

### Desktop download output — remaining non-Windows work

- **2026-10-16 resumed cursor:** verified branch/source HEAD and dirty scope unchanged; previous Desktop 331/4 and Storage 150 logs plus both artifact hashes match. Added a seven-field COMMITTED DB corruption/no-mutation matrix (index/path/media ID/type/MIME/size/hash): Storage now 151 PASS; startup checks 8 PASS / 1 ignored, explicit exit records retained. No production behavior changed this continuation. Next production task is decision-required: authorize the scope/prerequisites of ordinary v2 enrollment and startup replay, while preserving Legacy/InternalV1, before editing either gate. ADR-015 clause 8 and Plan P6 explicitly reserve that removal for separate review. D1/F2/F3 remain dependency-waiting; Windows adapter/native/real-tool acceptance is Windows-owned. Linux PATH has neither aria2c nor gallery-dl; protocol fixtures are not substituted for real-tool acceptance. No further independent production path identified within current approval; stop under continuous-goal-execution decision/blocked-path conditions, not because tests pass. Cross-platform Owner; same source HEAD, dirty, no commit/push/handoff. Evidence: Linux incremental record, resumed reconciliation section.

- **Final continuation cursor:** Desktop 331 PASS / 4 ignored; Storage 150 PASS; production transfer/refresh retained-owner retry matrix and explicit-v2 publication/replay separately delegated PASS. Valid-journal startup `ARCHIVE_RECOVERY_V2_NOT_READY` and missing-journal fail-closed branches are now both verified. ADR-015 clause 8 does not authorize production v2 enablement: next action is an explicit enablement-scope decision for ordinary `create_or_reuse` enrollment and startup v2 replay, not architecture re-planning. Do not switch them implicitly. P6/C1 stays open; Windows-owned native/real-tool acceptance remains pending. User `production.rs` changes byte-preserved after excluding the new cfg(test) include (original diff hash matches); lock retained. No commit/push/formal handoff. Latest evidence/hashes supersede intermediate results below.

- **Latest cursor (supersedes older next-task bullets):** batch retry/resume success, explicit-v2 production bytes/publish/replay, COMMITTED filesystem+DB integrity, and actual transfer/refresh protocol matrix now have evidence. Storage 150/150; Desktop 330 PASS / 4 ignored; delegated retained-owner/refresh/setsid-no-late-write matrix 1/1; delegated owner-SIGKILL recovery and explicit-v2 publication replay each 1/1. Next concrete review: ordinary enrollment at `StorageJobPersistence::create_or_reuse` remains InternalV1 while archive publication requires v2, and startup still rejects v2; assess the approved enablement gate without silently switching these user-facing contracts. P6/C1 not closed, Windows native/real-tool acceptance not claimed. Detailed limitations and initial fixture failures remain in the Linux evidence record. Same HEAD/branch, dirty, Cross-platform Owner, no commit/push/handoff.

- **2026-10-16 active cursor reconciliation:** batch retry/pause/resume fake-success coverage PASS; explicit-v2 production protocol fixture now proves contained writer → real staging bytes → fenced publish → Complete → repeated COMMITTED replay, PASS 1/1. Ordinary submission remains InternalV1 and v2 startup rejection is unchanged. Fixed COMMITTED replay's missing media integrity check (`CROSS_PLATFORM_REVIEW_REQUIRED`); Storage 149/149 and Executor 101 PASS / 3 ignored. Next executable work: verify COMMITTED database-fact consistency and full P5/P6 exit-gate matrix; retain P3 transfer/refresh protocol-fixture gaps separately from Windows-owned real-tool acceptance. No architecture re-plan, enablement, commit or handoff.

- **Latest continuation result:** startup redispatch successful fake execution also passes 1/1 through attempt-owned creation and exactly-once terminal events. Executor module 101 PASS / 2 ignored; Storage rename recovery 9 PASS. Next cursor supersedes the startup option below: batch retry/resume successful execution integration and Plan exit-gate reconciliation remain open. No real-tool or Windows acceptance added; detailed logs and binary identity are in the Linux incremental evidence document.

- **Latest executable cursor:** P5 Storage child-abort matrix now includes before-PREPARED (fail-closed/no publication) and five authorized replay/finalize windows, PASS. P6 ordinary persisted scheduling with an attempt-bound fake success execution now passes 1/1 and proves one attempt plus exactly-once terminal events; this is not real-tool success evidence. Next concrete task: extend this successful scheduling fixture to batch redispatch/resume or startup redispatch using the same attempt-owned factory, then reconcile P5/P6 integrated acceptance against Plan exit gates. Existing delegated crash test, real-tool deferrals and v2 fail-closed gate remain unchanged. No commit/push/handoff.

- **2026-10-16 live reconciliation (uncommitted continuation, no handoff):** current HEAD `2d42a2e965a6a2cd6b5685f2c869539dc5b9843c`, same branch and Cross-platform Owner. Existing `production.rs` dirty diff preserved (diff SHA-256 `8dbc2713b7efd5c62b0656d1072d2c307a74b53248e9379d0b9c0ad5369833d2`); untracked `desktop/src-tauri/job-1.lock` retained. This supersedes the clean-tree description below.
- **P5 incremental evidence:** corrected the previously unexecuted Desktop crash fixture to launch through the real cgroup launcher, confirm `populated 1`, SIGKILL/reap its owner, then invoke a new runtime's `recover_startup`; group removal must precede the writer deadline and no late marker exists after that deadline. Delegated systemd execution passes 1/1, exit 0 (`/tmp/tw2tg-p5-run-final.log`); startup regressions pass 6/6 (delegated case separately run), session boundary tests pass 19/19. Storage forward-publish matrix now aborts isolated child processes after each existing temporary-rename/final-rename/directory-commit failpoint, reopens on-disk SQLite and verifies COMMITTED plus event-stable repeated replay: 7/7 forward-publish tests pass (`/tmp/tw2tg-p5-storage-process.log`). These are three existing failpoint seams, not arbitrary mid-syscall/power-loss proof, and not Windows/aria2 acceptance.
- **Next executable cursor:** continue P6 production/recovery entry-point verification: ordinary commands and transport, batch dispatch, retry/resume and startup recovery must converge on the session lifecycle. Current inspection finds ordinary commands/transport and `batch.rs:661` call `submit_and_schedule_persisted`; inspect retry/resume in `commands.rs:1843/1921` and batch redispatch next. P5 before-PREPARED/finalize-boundary coverage remains to reconcile; do not declare the complete matrix or C1 closed. The older R5 aria2-availability blocker below does not apply to these non-aria2 tasks.
- **Further continuation:** the Storage matrix now covers five real child-abort windows (PREPARED, temporary rename, final rename, directory commit, completed finalize), all passing. Retry/resume source tracing confirms both commands return to batch dispatch and the same submission/session path; batch regressions pass 14/14, not end-to-end acceptance. Detailed artifact identities, commands, limitations and follow-up: [Linux incremental evidence](../validation/linux-crash-replay-20261016.md). Next concrete work is P6 entry-point integration tests (especially retry/resume redispatch), plus remaining before-PREPARED acceptance reconciliation; do not repeat the completed source trace as implementation work.
- **P6 redispatch continuation (`CROSS_PLATFORM_REVIEW_REQUIRED`):** disk-backed retry regression exposed a genuine UNIQUE `archive_job_requests.request_id` violation: the adapter's fixed per-tweet request ID was reused after a terminal Job. Batch dispatch now generates an independent random request ID using existing `getrandom`; regression FAIL→PASS, batch tests 15/15 and scheduling tests 2/2 PASS. No schema/API or approved architecture change. Next executable item: before-PREPARED crash recovery acceptance and successful entry-point integration coverage; real-tool/Windows gates remain separate. Latest delegated owner-crash check also confirms the writer remains populated after SIGKILL and before recovery, PASS 1/1.

- **Identity:** branch `cross-platform/automatic-pairing-reconcile-20261002`; R4b-1 batch source commits `c606ba7` (workflow writer roles) and `0f387a0` (desktop wiring); R4b-2 batch source commit `303aa49` (startup-recovery drain), preceded by the R4a cursor at `df52a04`; docs commits follow each source in the same push. Working tree clean except one untracked runtime `.lock` file (job-1.lock, not committed). Owner: Cross-platform Owner; Linux x86_64 under WSL2. Sixteen logical commits pushed to origin; last U1 cleanup commit `f933663` pushed; no Windows handoff or Windows validation yet.
- **User decision (2026-10-16):** aria2-related development and validation (real transfer/refresh/drain acceptance, `aria2c` process-tree tests) is deferred to the Windows Platform Owner. Remaining work proceeds on the current platform: R4 trusted orphan discovery and successor-drain protocol (shared), R5 non-aria2 crash/replay pieces, and the remaining shared integration batches. Do not install or substitute `aria2c` on Linux to close those gates; real aria2 acceptance stays `NOT_RUN` until Windows executes it.
- **Batch outcome (R1: atomic terminal completion):** `complete_persisted` previously wrote `Complete` state and `Completed` event as two separate persistence calls, non-atomic. Added `JobPersistence::complete_terminal_for_attempt` + `Database::complete_terminal_for_attempt` that atomically transitions `Downloaded → Complete` and records `DownloadCompleted` + `Completed` events in one SQLite transaction, fenced by attempt. `execute_session` now calls `complete_terminal_for_attempt` instead of separate `record_event(DownloadCompleted)` + `complete_persisted`. Removed the `state_already_updated` early-skip; idempotency is now provided by the attempt fence (state already `Complete` ⇒ no-op). `state_already_updated` field retained on `JobExecutionResult` for call-site compatibility but no longer gates completion.
- **Batch outcome (R3: resource-lifecycle tests):** Added unit tests for `transfer_failure_enters_refresh` (ExpiredUrl + no retained ⇒ refreshable; non-expired ⇒ never refresh) and `retry_retained_drain` (no owner ⇒ Ok(false), no cleanup attempted). Retained-owner refresh branch covered by code review: `transfer_with_one_refresh` invokes `retry_retained_drain` before refresh when `failure.retained_supervisor.is_some()`, and `retry_retained_drain` preserves the owner on shutdown failure.
- **Validation:** `cargo test --workspace` all PASS (0 failed); `cargo fmt --all -- --check` PASS; `git diff --check` PASS. `cargo clippy` clean for `xarchive-storage` and `xarchive-desktop` (pre-existing `xarchive-workflow` `collapsible-if` lint unrelated to this change). Storage tests 148/148 PASS; Desktop tests 320/320 PASS.
- **R4a batch outcome (trusted orphan discovery + successor-drain protocol; `CROSS_PLATFORM_CHANGE_REQUIRED`, authorized by ADR-015 clause 8):** implemented the record-before-mkdir protocol in `xarchive-workflow::linux_containment`: `AttemptIdentity` derives a deterministic `tw2tg-att-{fnv1a64}` group name from the stable workspace spelling + job id + attempt (never PID/timestamp/fixed name); `create_recorded` atomically persists the containment record (tmp + fsync + rename + dir fsync) before mkdir; `attach` opens a crashed owner's group with `admission_closed`/`launch_issued` permanently set (ENOENT ⇒ NotFound); `recover_attempt` verifies the record fail-closed (identity, derived-name and path-constraint mismatches rejected) and reuses `stop_and_drain` + `remove_group`, returning `RecoveryOutcome::{NoRecord, AlreadyAbsent, Drained}` — each proves no live descendant of that writer domain; any error must reject successor admission. Record absence therefore proves the protocol never created a group for that identity; records are retained after recovery, and workspace-level record cleanup is R4b's job. Non-cgroup unit tests 6/6 PASS (name derivation/distinctness, record roundtrip, tamper rejection ×3, missing-record NoRecord, record-before-mkdir ordering, idempotent AlreadyAbsent). Real delegated cgroup v2 acceptance via `systemd-run --user -p Delegate=yes`: `successor_recovers_crashed_owner_domain` PASS (recorded owner spawned a late-writing descendant, owner dropped without drain, successor attach refused `spawn`, `recover_attempt` returned `Drained`, group removed, no late write past the writer deadline, repeat recovery `AlreadyAbsent`) and existing `real_owner_launches_and_drains` PASS against the refactored `create` (2/2, 2.84s). `cargo test --workspace` re-run all PASS after the batch (0 failed; Desktop 320, Storage 148, Workflow all green); `cargo fmt --check` PASS; `cargo clippy -p xarchive-workflow --all-targets` shows only the pre-existing `collapsible_if` in `stop_and_drain`.
- **R4b-1 batch outcome (production containment wiring; `CROSS_PLATFORM_CHANGE_REQUIRED`, ADR-015 clause 8):** production spawn sites no longer use per-process unique cgroup names. Shared: `linux_containment::AttemptIdentity::with_writer` adds a writer role (length-prefixed into the derivation; record format bumped to `tw2tg-containment-record-v2` with an explicit `writer=` line); the fixed production role set is `{sidecar, aria2-0, aria2-1}` (`ATTEMPT_WRITER_ROLES`). Desktop: new `AttemptWriterDomain { provisioning, record_root, identity }` is built in `create_attempt_execution` after claim; the record root is the sibling `tw2tg-containment-records` directory of the staging root (outside attempt-staging cleanup; absolute staging required else `STAGING_ROOT_NOT_ABSOLUTE` fail-closed); `recover_predecessor_writer_domains` drains attempt−1 × the three roles admitting only `NoRecord`/`AlreadyAbsent`/`Drained` (error ⇒ `WRITER_DOMAIN_RECOVERY_FAILED`, no writer spawn); the Sidecar site and `transfer_once` (slot `aria2-0` initial, `aria2-1` refresh and retained-retry) both go through `recover_and_create_writer_group` (recover → `create_recorded`). Recovery-dispatched executions inherit the same gate because they re-claim through the same factory. Validation: workflow linux_containment 7/7 non-cgroup PASS (incl. new writer-role distinctness/validation test); desktop `attempt_writer_domain_tests` 3/3 PASS (absolute-root requirement, attempt-1 skip, malformed-record fail-closed); the e3 containment test still proves no plain-spawn fallback and preserves the `invalid dedicated cgroup path` message; `cargo test --workspace` all PASS (30 suites, 0 failed; Desktop 323); fmt PASS; clippy warning set byte-identical to the HEAD baseline via a clean worktree comparison (zero new lints); delegated real cgroup v2 acceptance: workflow 2/2 PASS under the v2 record format, and `production_factory_contained_handshake_and_drop_remove_writer_group` PASS (recorded `tw2tg-att-*` sidecar group, handshake, drop removes group).
- **R4b-2 batch outcome (startup-recovery writer-domain drain; `CROSS_PLATFORM_CHANGE_REQUIRED`, ADR-015 clause 8):** `ExecutorRuntime` now retains the provisioned `LinuxExecutionContainment` (cloned in `with_linux_containment`), and `recover_startup` drains the crashed attempt's recorded writer domains (`recover_writer_domain_set` over `{sidecar, aria2-0, aria2-1}` at the durable `Database::archive_attempt` counter) at the top of every candidate iteration — before any recovery decision. Only `NoRecord`/`AlreadyAbsent`/`Drained` admit; any error fails the job with `WRITER_DOMAIN_RECOVERY_FAILED` and no re-dispatch happens. `recover_predecessor_writer_domains` is now a thin wrapper over the same domain-set drain (attempt−1), so admission-time and startup-recovery drains share one code path. Validation: new `startup_recovery_drains_crashed_writer_domains_before_decisions` PASS (malformed crashed-attempt record ⇒ job Failed with `WRITER_DOMAIN_RECOVERY_FAILED` before the v2-not-ready branch could fire); `cargo test --workspace` all PASS (Desktop 324, 0 failed); fmt PASS; clippy warning set still identical to the pre-batch baseline.
- **R4b-2 batch outcome (record-root retention policy; `CROSS_PLATFORM_CHANGE_REQUIRED`, ADR-015 clause 8):** `LinuxContainment` retains containment records after recovery and exposes no record-deletion path in this adapter; unremoved domains are never deleted, so an absent record proves no group was ever created for the identity and the record-before-mkdir invariant stays provable across successor retries. The earlier `remove_record` API was removed because it had no production caller and unsafe stale-owner/root-binding characteristics; any future workspace-level record cleanup is a separate design decision. Validation: `cargo test -p xarchive-workflow` PASS; `cargo fmt --all -- --check` PASS; `git diff --check` PASS; clippy no new lints versus baseline.
- **R4b-2 remaining:** the integrated crash/replay matrix (P5: parent SIGKILL with a live descendant across a real restart under delegation). Real aria2 transfer/refresh acceptance stays Windows-owned (deferred per 2026-10-16 user decision).
- **R5 status (real process-tree crash/replay acceptance):** `systemd-run --user --delegate=yes` is available in this WSL2 environment (verified: unit runs and exits 0), so cgroup delegation capability exists. However `aria2c` is not installed, so real transfer/refresh/drain acceptance cannot be executed. R5 remains blocked on `aria2c` availability; no mock/plain-spawn substitute will be retained as equivalent evidence.
- **Independent blocker (updated 2026-10-16, R4b-1 landed):** the primitive-level proof (R4a) and the production spawn-site wiring (R4b-1: recover-before-create at admission plus predecessor-domain drain before successor admission) now exist. What remains before closing the crash-orphan gate is R4b-2 startup-recovery handling for non-re-dispatched candidates, the integrated P5 crash/replay matrix, and Windows-owned real aria2 acceptance. No PID/time/name inference anywhere in the protocol. Windows Coordinator/NTFS/native validation remains Windows-owned and is not inferred.
- **Current continuation outcome (2026-10-16 closeout):** `ProductionCoordinator` undefined-type compile error fixed: defined `ProductionCoordinator` backed by `LinuxCoordinator` with `#[cfg(unix)]` `Coordinator` impl, and gated `production_session_boundary` with `#[cfg(unix)]`. `archive_recovery.rs` cross-role path-collision validation bug fixed (final_path now correctly rejected when colliding with an existing source). `cargo check --workspace` PASS, `cargo test --workspace` all PASS (0 failed across all crates), `cargo fmt --all -- --check` PASS, `git diff --check` PASS. Remaining blocker: production lifecycle integration (B3/B4/B5) stays fail-closed pending crash-surviving workspace+attempt containment identity and successor-drain/no-late-write proof.
- **2026-10-16 A0-A4 closeout (plan A continuation):** reconciled handoff cursor and evidence (A0); replaced empty `!Clone` test with `Send`-based contract assertion (A0); split `attempt_staging_directory` into `create_attempt_staging_directory` (claim-time, exclusive create) and `existing_attempt_staging_directory` (read-only resolve) so `download_v2` consumes an already-established staging path instead of creating it twice (A1); bound `AttemptArchiveFacts` to an explicit `AttemptIdentity` and verify staging via `existing_attempt_staging_dir(job_id, identity.attempt())` instead of parsing the directory name (A1); preserved `retained_aria2` owner through download-failure and Sidecar-shutdown-failure paths by storing it back into `context.retained_aria2` instead of dropping it (A2). A3: replaced legacy `complete_sidecar_archive` in `execute_archive_context` with fenced v2 publication via `Storage::publish_prepared_internal_rename_v2` — build `ArchiveRecoveryManifestV2`+`ArchiveMetadata` from verified attempt facts, hash each staging file before commit, atomic prepare/rename/finalize under the live attempt identity; removed the `ARCHIVE_RECOVERY_V2_NOT_READY` early return; preserved `retained_aria2` owner through publication. A4: `execute_session` skips legacy `complete_persisted` when `result.state_already_updated` is true (eliminating double publication); added `ExecutorRuntime::execute_persisted_on_runner` routing through `production_session_boundary()` + `execute_on_runner`; `recover_startup` now routes recovery execution through `SessionExecutionBoundary::execute_on_runner` (runner admission → scopes → durable claim → factory → execute → fenced finalize → session release → admission release). `archive::completion_tests` 6/6 and `executor::session_boundary_tests` 13/13 PASS; `cargo test --workspace` all PASS (0 failed); `cargo fmt --all -- --check` PASS; `git diff --check` PASS; `docs-audit` PASS. Production scheduling/recovery/v2 remain fail-closed; legacy `execute_persisted_from_factory` kept as compatibility fallback until B4/B5 acceptance gates pass.
- **Scheduling reconciliation (2026-10-15, updated):** the previously-observed defect is now fixed at the dispatch layer (see batch outcome above): the `RunJob` arm no longer self-enqueues or double-acquires admission. However `execute_persisted_from_factory` still claims on its caller and then dispatches legacy execution that performs Job-scoped publication; it is not yet routed through `SessionExecutionBoundary`. That boundary reserves once and runs an inline operation, but is not wired to production and still has a cloneable result/legacy completion contract. Do not treat the dispatch fix as attempt-owned lifecycle integration.
- **Unique next action (方案 A stage 1→2):** A0–A4 constructs exist and compile: non-Clone attempt-owned outcome (A0), composed writer drain with retained-aria2 preservation (A2), split archive work from fenced publication via `Storage::publish_prepared_internal_rename_v2` with `ArchiveRecoveryManifestV2`+`ArchiveMetadata` built from verified attempt facts and per-file sha256 hashing (A3), immutable attempt staging verified via `existing_attempt_staging_dir(job_id, identity.attempt())` (A1), `execute_session` skips legacy `complete_persisted` when fenced publication already committed (A4), `ExecutorRuntime::execute_persisted_on_runner` added, `recover_startup` and `schedule_persisted` (ordinary submission) both route through `SessionExecutionBoundary::execute_on_runner` (A4). P0 fixes applied: aria2 owner retained unconditionally on Sidecar shutdown failure (archive.rs); `schedule_persisted` uses `#[cfg(unix)]`-gated `ProductionCoordinator`/`SessionExecutionBoundary` with legacy fallback on non-Unix (executor.rs). P1 applied: `output_settings.export_json`/`export_text` restored instead of hardcoded `true`; `telegram_tweet_row_id` now bound to captured `TelegramArchiveIntentRecord` instead of `None` (archive.rs). P2 applied: `record_event(DownloadCompleted)` after durable publication is best-effort — a failed completion event no longer turns a successful archive into a failed Job (archive.rs). Remaining shared work (P1b–P4): owner retention across the `ArchiveExecutionJob` Drop boundary (execution seam releases `retained_aria2` before caller cleanup — needs `JobExecutionResult` owner carry or equivalent, CROSS_PLATFORM_CHANGE_REQUIRED if trait changes); atomic completion/state/event finalization in one transaction; trusted recovery identity and PREPARED replay path; production-path ordering/stale-attempt suppression tests. Production scheduling/recovery/v2 remain fail-closed pending B4/B5 acceptance gates (real cgroup drain, crash-orphan successor-drain/no-late-write evidence). Do not report shared implementation as complete until remaining P1b–P4 pass.
- **Independent blocker:** successor admission after parent crash still lacks trusted persisted workspace/attempt containment identity and parent-SIGKILL/live-descendant/successor-drain/no-late-write proof. The prior WSL delegated cgroup probe failed; this is recovery/capability evidence, not a product result. No PID/time/name inference. Windows Coordinator/NTFS/native validation remains Windows-owned and is not inferred.
- **Validation status for this continuation:** `cargo test -p xarchive-desktop --lib archive::completion_tests -- --test-threads=1` PASS (6/6); `cargo test -p xarchive-desktop --lib executor::session_boundary_tests -- --test-threads=1` PASS (15/15, includes `fenced_publication_records_download_completed_and_skips_duplicate_complete` and `non_fenced_execution_records_download_completed_and_completes`); `cargo test --workspace` PASS (312 passed; 0 failed); `cargo check -p xarchive-desktop --lib`, `cargo fmt --all`, `git diff --check`, and `node scripts/docs-audit.mjs` PASS. These validate the non-Clone execution result living across the completion decision, archive/publication split with `DownloadCompleted` moved to `execute_session`, no-duplicate-completion when `state_already_updated`, and completion when not; production scheduling/recovery/v2 remain fail-closed and unwired. Full Windows validation: NOT_RUN.
- **Git synchronization (2026-10-15):** commit `f21c978484e6e1127e31f61fa32f6cb9b782b14a` (`fix(download): retain aria2 owner after shutdown failures`) contains the five-file Download/Workflow supervisor and containment batch. Push to `origin/cross-platform/automatic-pairing-reconcile-20261002` succeeded; remote was at `f21c978` after push. Six Desktop/plan/handoff files remain uncommitted because typed owner propagation and lifecycle protocol are incomplete. The remote reported 3 Dependabot vulnerabilities on the default branch (2 high, 1 moderate); this was not investigated in this batch.
- **Validation follow-up / exact test harness correction:** the attempted delegated invocation ran no test because the test remained `#[ignore]`; inspection showed its fixture passed `/tmp` to `LinuxContainment::create`, which correctly rejects any parent outside `/sys/fs/cgroup`. The invalid test was removed rather than reported PASS or left as a misleading ignored check. A valid delegated unit can derive its parent from `/proc/self/cgroup` as `crates/xarchive-workflow/tests/linux_containment.rs::real_owner_launches_and_drains` does, but owner-retry semantics still need a protocol-valid fixture that reaches a retained owner without fabricating a startup failure.
- **Full-suite diagnosis:** independently reran existing HEAD tests `executor::tests::saturated_runner_rejection_is_non_failing_and_reschedulable` and `executor::tests::submit_and_schedule_persists_background_executor_failure` with `--exact --nocapture --test-threads=1`; the first exceeded a 25-second timeout (exit 124), and the second panicked because the Job did not reach `FAILED`, then also remained alive until timeout (exit 124). The test implementations are unchanged by this dirty batch. Source tracing shows `schedule_persisted` discards the detached `execute_persisted_from_factory` result and the production default factory can leave the Job queued; this is a pre-existing executor/scheduling defect requiring a separate shared production fix, not a reason to alter this lifecycle acceptance. Full Desktop module result remains BLOCKED/inconclusive, not product FAIL.
- **Dependency matrix:** (1) implement one non-recursive runner-owned production operation that claims, creates execution on the runner, retains/retries typed startup/transfer/Sidecar cleanup owners and finalizes under the live session; (2) split `ArchiveExecutionJob` execution from legacy Job-scoped publication and compose Storage attempt-fenced prepare/publish/finalize with verified transfer-derived file count; (3) independently validate Linux containment with a real delegated first-drain failure and same-owner retry; (4) recovery remains blocked on trusted crash-surviving containment identity and parent-SIGKILL/live-descendant/successor-drain/no-late-write acceptance. Keep production scheduling, startup recovery and v2 fail-closed until their acceptance gates pass. Windows Coordinator/NTFS/no-replace adapter and native acceptance remain Windows-owned and are not blockers for shared work.
- **Next concrete action (shared, approved architecture; no new decision):** DONE: P2b atomic completion/state/event finalization — removed the `state_already_updated` early return in `execute_session`; `complete_persisted` is now called unconditionally and is idempotent (returns current snapshot if already `Complete`, no double publication, no duplicate `Completed`). Updated `fenced_publication_records_download_completed_and_skips_duplicate_complete` to assert state→`Complete` and exactly one `Completed` event. P4 deterministic recovery tests already added: `recover_internal_rename_v2_committed_is_read_only` (COMMITTED → read-only verify) and `recover_internal_rename_v2_rejects_identity_mismatch` (fail closed, journal stays PREPARED). 15/15 session_boundary_tests PASS, 3/3 database_tests PASS, full workspace `cargo test --workspace` PASS (0 failed). `cargo fmt --all -- --check`, `git diff --check`, `node scripts/docs-audit.mjs` PASS. REMAINING: P5 real cgroup process-tree successor-drain/no-late-write acceptance is environment-blocked (WSL2 cgroup delegation failure); no shared-code task remains executable. Keep production scheduling, startup recovery and v2 fail-closed until drain, staging verification, atomic finalization, replay and crash-orphan successor-drain gates pass. Independent prerequisite: establish a protocol-correct delegated first-drain-failure/same-owner-retry fixture; do not infer cgroup failures or recovery identity. Windows Coordinator/NTFS implementation and native acceptance remain Windows-owned, not blockers to this shared task.

- **Identity / ownership:** branch `cross-platform/automatic-pairing-reconcile-20261002`; source HEAD and upstream are both `f933663` (U1 cleanup commit pushed); working tree clean except one untracked runtime `.lock` file (job-1.lock, not committed). Current owner: Cross-platform Owner. Commit and push of last U1 cleanup completed (`f933663`); no Windows handoff or Windows validation yet. Runtime detected: Linux x86_64 under WSL2. A delegated disposable `systemd-run --user --wait --pipe -p Delegate=yes` run is currently available and successfully executed the real owner success-path test; this does not establish failure injection or Windows acceptance.
- **Dependency matrix:** (1) implement one non-recursive runner-owned production operation that claims, creates execution on the runner, retains/retries typed startup/transfer/Sidecar cleanup owners and finalizes under the live session; (2) split `ArchiveExecutionJob` execution from legacy Job-scoped publication and compose Storage attempt-fenced prepare/publish/finalize with verified transfer-derived file count; (3) independently validate Linux containment with a real delegated first-drain failure and same-owner retry; (4) recovery remains blocked on trusted crash-surviving containment identity and parent-SIGKILL/live-descendant/successor-drain/no-late-write acceptance. Keep production scheduling, startup recovery and v2 fail-closed until their acceptance gates pass. Windows Coordinator/NTFS/no-replace adapter and native acceptance remain Windows-owned and are not blockers for shared work.
- **Current result (2026-10-15 continuation):** verified branch `cross-platform/automatic-pairing-reconcile-20261002`, HEAD/upstream `f933663` (U1 cleanup commit pushed), Linux x86_64 under WSL2, one untracked runtime `.lock` file (job-1.lock, not committed); no commit/push/handoff. `continuous-goal-execution.md` and the current Plan both direct continuation at the approved ADR-015 runner/session operation, not at another independent transfer-only task. The prior 53/53 crate result and formatting/desktop checks are recorded, but this continuation has not independently rerun those commands; prior evidence is bound only to the earlier dirty tree. Current source confirms `transfer_once` maps a failed typed startup owner to an ignored second shutdown attempt, then drops `Aria2Supervisor` on transfer shutdown failure; `transfer_with_one_refresh` refreshes only on `ExpiredUrl`, while shutdown failures currently become `ShutdownIncomplete` and suppress refresh, but neither path returns a retained owner. `SessionExecutionBoundary::execute_session` still claims and finalizes on caller and calls synchronous `execute_owned`; the existing `run_operation` is an inline `'static` runner closure and already has panic/drop/admission tests, but its synchronous API cannot be called from that runner closure. A real delegated cgroup first-failure/same-owner retry remains unverified (`EACCES`); no Windows validation. `docs-audit` passed; initial combined status command had shell integration report exit 1 despite complete-looking output, so only the captured docs-audit and `git diff --check` are accepted from that invocation.
- **Next concrete implementation step:** implement the approved non-recursive runner-owned production operation: move the stable `SessionExecutionBoundary`/coordinator and owned persistence into the `'static` inline runner task, perform admission then scope/claim and invoke object-safe `create_for_attempt` inside that task, and execute the returned `JobExecution` directly on that same runner thread (not through `execute_owned`/`run_job`). Preserve the live `ExecutionSession` until writer drain and fenced finalization. This is the Plan's executable integration seam and removes the false premise that an additional generic borrowed-session queue wrapper is needed: the coordinator can be moved as an owned boundary, while the borrowed session is created and dropped within the inline closure. Carry typed cleanup ownership through the production factory and execution result before allowing refresh or publication; then compose attempt-fenced prepare/publish/finalize. Keep production v2 and recovery fail-closed pending their gates. ADR-015 remains approved; no new architecture decision is requested.
- **Latest continuation (2026-10-15):** source batch adds public `Aria2StartupFailure { error, owner }`, `spawn_contained_owned`, and same-owner `retry_cleanup`; the old error-only `spawn_contained` is deprecated. Production still converts the new typed failure back to legacy `TransferFailure`, and the old `transfer_once` shutdown-error branches still discard the local supervisor on return; owner propagation to refresh/finalization remains unimplemented. A proposed real-cgroup removal failure/retry fixture could not create its cgroup (`EACCES`, before exercising drain); do not report delegated retry acceptance. The synthetic startup-owner/secret-file cleanup retry test is not cgroup evidence. Download crate tests pass 53/53, download test targets compile, Desktop lib checks, `cargo fmt --all -- --check`, and `git diff --check` pass (final exit record `/tmp/tw2tg-final-validation.exit`). No production scheduling/finalization integration, recovery acceptance, Windows validation, commit, push, or formal handoff occurred. Source/upstream remain `f9d79291cce3418b5347636ea8f2e2e93ba69775`; eight tracked files are dirty, including five already dirty at session start. **Next:** change the transfer error/result contract so shutdown failure returns the retained supervisor together with its transfer diagnostic and cannot enter refresh until same-owner retry succeeds; add a protocol-correct transfer seam test for that behavior, then continue runner/session composition. Maintain production v2 fail-closed.
- **Latest continuation (2026-10-15, this session):** revalidated branch/source/upstream at `cross-platform/automatic-pairing-reconcile-20261002` / `f9d79291cce3418b5347636ea8f2e2e93ba69775` (equal), with three pre-existing dirty files. Reviewed the typed-result seam: `transfer_with_one_refresh` and `execute_v2_archive` return `String`, and `ArchiveExecutionJob` restores only `ArchiveExecutionContext`; preserving a failed aria2 owner safely therefore requires a reviewed shared execution-result/context contract, not a local wrapper. `Aria2Supervisor::spawn_contained` also consumes its containment owner and on cleanup failure returns only `DownloadError`, so startup cleanup failure has the same owner-return gap. A first patch attempt was malformed, detected by immediate file read, and reverted; `production.rs` is confirmed unchanged. `rg` is unavailable (exit 127); grep inspection succeeded. Runtime is Linux under WSL2. Delegated cgroup capability is established for a disposable `systemd-run --user --wait --pipe -p Delegate=yes` unit: `scripts/validate-cgroup-containment.py` passed bootstrap failure, positive delayed-write control, descendant kill/drain and absent late write; the ignored `xarchive-workflow` `real_owner_launches_and_drains` integration passed under the same delegated service (exit 0). These prove diagnostics and the existing Linux owner launch/drain path, not containment failure/retry retention, Desktop owner propagation, attempt-wide drain or publication. Next: add a delegated test that causes a real first `stop_and_drain` failure while retaining the `LinuxContainment` value, then retries that same owner and verifies empty-group removal; keep production fail-closed. In parallel, prepare the explicit shared contract change required to return startup/transfer cleanup owners through Desktop execution instead of formatting them into `String`/`DownloadError`. No Windows validation; no commit/push/handoff. Additional code-path audit: `LinuxContainment::stop_and_drain` sets `self.child = None` immediately after launcher reap, before `cgroup.kill` open/write and the populated-state loop succeed. Thus a later drain error retains the cgroup descriptor but not the complete launcher owner; same-owner retry/failure recovery is not yet established. Grep/source search found no existing containment fault-injection seam. Do not claim retry PASS or owner retention across this window; next code task is a narrowly scoped lifecycle correction plus a real delegated failure/retry fixture, followed by re-evaluation of `Aria2Supervisor` and `spawn_contained` owner-return errors.
- **P1 source audit (2026-10-15, corrected scope):** `Command::RunJob` forwards to `RunnerCommand::RunJob`; that runner branch calls `handle.run_operation(...)`, which sends `RunnerCommand::Operation` to the same runner and synchronously waits. If invoked, that path self-deadlocks. Repository call-site search found `run_job` only in the legacy `execute_persisted` path; `schedule_persisted` instead calls `execute_persisted_from_factory`, whose execution dispatch is `RunnerCommand::Execute`, so the self-deadlock is not claimed as a defect in the current scheduled production path. The broader P1 gap remains: `SessionExecutionBoundary` is only called by tests and its `execute_owned` would recursively dispatch if moved into the runner unchanged.
- **P1/B4 source audit (2026-10-15):** `RunnerCommand::Operation` is already an inline, runner-thread `Send + 'static` seam; primitive tests cover thread identity, panic/error owner destruction and admission release. It is not yet composed with the real session or production owners. `SessionExecutionBoundary::execute_session` runs on its caller and `execute_owned` dispatches `JobExecution`; moving the boundary unchanged into an operation would self-dispatch. The production factory starts Sidecar before dispatch and `ArchiveExecutionJob::execute` performs legacy Job-scoped publication internally, so neither generic runner tests nor that execution result proves drain-gated finalization. `production.rs::transfer_once` locally shuts down aria2 before return and refresh reopens only after this local path returns, but there is no typed attempt owner covering Sidecar, aria2 and Rust writers.
- **Inspected containment constraint:** on Linux the factory allocates separate per-process sequence-named cgroups for Sidecar/aria2, not crash-surviving attempt identity. aria2 retains its containment for cleanup retry; Sidecar shutdown may report incomplete reader/child cleanup and does not expose a typed attempt drain. Do not join these local shutdown results into a copied success flag, fabricate cgroup identity, or authorize publication. The next call sites are the production transfer/refresh owner and tests for expiration, drain-before-refresh, cleanup failure suppressing refresh, and destruction ordering; then integrate Sidecar/Rust ownership and Storage finalization. Preserve production scheduling/startup/v2 fail-closed.
- **Continuation reconciliation (2026-10-15):** branch/HEAD/upstream remain `cross-platform/automatic-pairing-reconcile-20261002` / `f9d79291cce3418b5347636ea8f2e2e93ba69775` (equal); five tracked files are dirty, including the prior supervisor and containment edits. Re-read Plan, ADR-015, production factory, runner queue and session boundary. `execute_persisted_from_factory` still claims on its caller and routes through `run_job`; `SessionExecutionBoundary` is a test-owned boundary, not the production scheduler path. Its current `execute_session` calls `execute_owned`, so moving it into `RunnerCommand::Operation` would recursively wait on the same runner. The object-safe factory can be captured and `create_for_attempt` deferred to runner execution, which would move Sidecar startup onto the runner, but that alone does not move claim/finalization or preserve typed cleanup owners and is not attempt-scoped integration. No production change was made. A proposed delegated test using `Duration::MAX` was rejected and removed because it only fails deadline preflight before any cgroup operation; no real first-drain-failure/same-owner-retry evidence exists. `cargo fmt`/focused validation are pending this reconciliation. **Next concrete source step:** add one non-recursive runner execution command that owns the execution factory and accepts an attempt operation; wire production scheduling to create execution only after claim on that runner while preserving existing stable coordinator/persistence owner values; then extend that same operation to retain/retry typed startup/transfer/Sidecar cleanup owners and perform attempt-fenced finalization. Do not create a new coordinator per callback or publish using copied drain status. Production scheduling/startup recovery/v2 remain fail-closed. No Windows validation or Git handoff.
- **Independent recovery blocker:** Plan/ADR require crash-surviving writer-domain identity and trusted successor discovery before successor writer admission. Linux WSL2 has cgroup v2 and user systemd, but the latest explicit delegated `Delegate=yes` probe failed assigning the disposable child (`cgroup.procs` I/O error; recorded prior cursor unit `tw2tg-cgroup-capability-probe-delegated-1791978133.service`, exit 1). No trusted persisted workspace/attempt-to-containment discovery protocol exists. This is capability/recovery `BLOCKED`, not a product PASS/FAIL; do not infer ownership from PID/time/name or treat historical delegated-owner tests as parent-SIGKILL successor-drain acceptance. Retry only as a purpose-built acceptance fixture once a trusted identity protocol exists.
- **Classification:** immediately executable: implement the ADR-015-bounded P1 owner/result seam and its lifecycle tests. Dependency-waiting: P2–P6 above. Decision-required: none; Plan A / ADR-015 is approved and no new architecture decision is requested. Windows-owned: Coordinator/NTFS/no-replace adapter and artifact-bound native validation. The present environment failure blocks crash-orphan acceptance, not shared P1 implementation.
- **This continuation’s evidence:** rechecked current call sites, exact trait bounds, production constructors, Storage finalizer and writer lifecycle. `RunJob` self-deadlocks only on its legacy call path; current `schedule_persisted` uses `execute_persisted_from_factory`/`RunnerCommand::Execute`. `cargo test -p xarchive-desktop --lib executor::session_boundary_tests -- --test-threads=1` PASS 11/11, including existing inline-operation success/error/panic, thread identity and drop-order tests; `cargo fmt --all -- --check` and `git diff --check` PASS. These tests exercise the runner primitive and test-only session boundary, not a production-factory-owned lifecycle. No production source/test changed; scheduling, startup recovery and v2 remain fail-closed. Recovery successor acceptance remains blocked by absent trusted persisted workspace/attempt containment identity.
- **Next concrete action (2026-10-15):** at `/home/shiraishi/VSCode Workspace/Tw2Tg/crates/xarchive-download/src/supervisor.rs`, fix the owner-preservation contract so any `Aria2Supervisor::shutdown` failure retains the direct Child and containment for explicit retry/reap; current code takes/drops Child even when cgroup drain fails. Then change `/home/shiraishi/VSCode Workspace/Tw2Tg/desktop/src-tauri/src/production.rs::transfer_once` to return an owner-bearing typed outcome, and permit `ExpiredUrl`/refresh only after successful drain. Test expiration + successful drain + refresh, drain failure suppressing refresh while retaining the owner, retry cleanup and owner destruction order through protocol-correct transfer seams. Current source already maps aria2 shutdown failure to `ShutdownIncomplete` and thus suppresses refresh; this behavior is not a new implementation claim, and current `production::e3_argument_tests` do not exercise transfer lifecycle. This local transfer owner still does not prove full Sidecar/aria2/Rust attempt drain. Next combine those writers, split `ArchiveExecutionJob` execution from legacy Job-scoped publication, and compose live owner/session with Storage's attempt-fenced prepare/publish/finalize and verified transfer file count. Preserve object-safe factory dispatch, admission-before-claim, session-through-finalize, and production fail-closed. Recovery remains blocked pending trusted persisted containment identity and parent-SIGKILL/live-descendant/successor-drain/no-late-write evidence; ADR-015 remains approved and no new architecture decision is requested.

- **Continuation reconciliation (2026-10-15):** confirmed the previous cursor was stale: the repository is at `f21c978078b4d358b33752fc43299051a7a35deb`, equal to upstream, with six dirty tracked files (not the prior cursor's eight at `f9d7929`). Re-ran Desktop lib check, session-boundary 12/12, and production argument tests 5/5 successfully. Source inspection confirms the dirty owner-bearing transfer changes still do not create a single attempt-scoped owner. The runner boundary executes its inline operation on the one runner thread; calling synchronous `execute_owned` from there would self-deadlock. `ArchiveExecutionJob` still performs legacy Job-scoped publication and `DownloadCompleted` inside `execute`, while attempt staging is distinct; preview-only wiring would not make publication consistent. Storage v2 publishing requires fully verified attempt staging, a matching candidate/manifest, and prior drain; production enrollment remains fail-closed. No production edit was safe without violating these prerequisites. No commit/push/handoff. The next work remains the attempt-owned result + archive split + writer composition and fenced transaction as one ordered lifecycle, with the independent delegated retry and crash-orphan gates retained separately.
- **Independent recovery gate recheck (2026-10-15):** current WSL2 exposes cgroup v2, controllers and `systemd-run`, but the repo's `LinuxContainment` only creates a unique child cgroup under an explicitly supplied delegated parent, retains its directory descriptor in-process, and documents crash-orphan recovery as unimplemented. Search found no persisted workspace/attempt-to-cgroup identity or successor discovery/adoption API. The one-shot environment inspection command's wrapper did not capture a final exit code; its printed output is capability/source inspection only, not validation. No recovery fixture is safe or complete in absence of trusted identity. Do not guess a cgroup name/PID or launch descendants from an unverified test harness. This acceptance remains blocked on the required approved identity protocol, not merely the host's cgroup capability.

### Latest resumed batch — drain-failure finalization evidence (history)

- **Identity / state:** branch `cross-platform/automatic-pairing-reconcile-20261002`, HEAD and upstream `0c118f184ce35062b49935b0619c07fa33a85155`; four prior tracked files remain modified, plus `desktop/src-tauri/src/executor.rs`. No commit, push, or Windows handoff. Current owner: Cross-platform Owner.
- **Source reconciliation:** the approved ADR-015 runner move is not a mechanical dispatch change. `ExecutionSession<'coordinator, C>` borrows its coordinator and `RunnerReservation<'a>` borrows `JobExecutorHandle`; the session boundary currently claims and finalizes on its caller while only `JobExecution` runs on the dedicated runner. A full runner-local claim/execution/drain/finalization operation cannot be queued as `'static` without changing the bounded ownership seam. No unsafe lifetime extension, shared mutable execution wrapper, or borrowed `DrainedWriters` transfer was introduced. Existing attempt preview remains unconnected to legacy Job-staging completion; Storage's attempt-fenced prepare/publish/finalize is not yet composed with the writer lifecycle or verified transfer count.
- **New regression:** `archive_writer_drain_failure_is_terminal_and_never_completes_archive` exercises the session failure-finalization branch with `ARCHIVE_WRITER_DRAIN_FAILED`. It proves one claimed attempt reaches `FAILED`, records `DownloadFailed` with the drain diagnostic preserved in its message, and emits neither `DownloadCompleted` nor `Completed`. It proves no retry/success path in this boundary; it does not execute a real Sidecar or prove process-tree drain. An initial test run failed because the test factory inherited the default fail-closed `create_for_attempt`; the fixture was corrected and the targeted test then passed.
- **Validation:** `cargo test -p xarchive-desktop --lib executor::session_boundary_tests -- --test-threads=1` PASS 7/7. The initial `cargo fmt --all -- --check` caught formatting in the new regression; formatting correction is pending/rechecked below. The first two test attempts failed at assertion/setup, then the final targeted regression passed 1/1. Linux environment and WSL2/cgroup recovery status are unchanged from the prior cursor; no Windows validation.
- **2026-10-14 continuation reconciliation:** branch/HEAD/upstream and five-file dirty scope match the preceding cursor. The targeted session suite output printed 7/7 in `/tmp/tw2tg-session-probe-test.log`, but no captured exit-code record exists and the terminal wrapper reported early close/failure; per validation policy this is not a new PASS. No lasting source instrumentation was retained. ADR-015 remains controlling: `ExecutionSession` borrows its coordinator; no unsafe lifetime extension, owned/shared coordinator conversion, second runner channel, or copied drain permit is acceptable. Existing runner owns `JobExecution` only, while boundary currently runs claim/finalization on caller and `execute_owned` synchronously dispatches execution, so sending the whole boundary through that same API would recurse. Storage has `publish_prepared_internal_rename_v2` (requires already verified manifest/metadata and writer drain) plus attempt-fenced DB prepare/finalize primitives; the missing link is a Desktop production completion adapter that derives the verified candidate/count and invokes that pipeline under the live attempt session. The attempt-staging completion event remains correctly withdrawn; do not substitute legacy Job-scoped completion.
- **2026-10-14 environment probe:** WSL2 Linux x86_64, PID 1 systemd, cgroup v2, user systemd active. Re-ran the disposable delegated cgroup child-assignment capability probe: service reported success and emitted `DELEGATED_CGROUP_CHILD_ASSIGNMENT_PASS`; shell log recorded probe exit 0 and systemd reported `Result=success`, `ExecMainStatus=0`. Tool wrapper still reported terminal early-close/nonzero after printing this evidence, so this is capability evidence only, not a formal validation PASS and not product evidence. It does establish an approved route to attempt future delegated crash-recovery fixtures. It does not prove trusted attempt-to-cgroup discovery or parent-SIGKILL/live-descendant successor drain/no-late-write.
- **Historical next-action note (2026-10-14; superseded by current continuation above):** source inspection established why a whole-boundary `'static` callback could not simply be sent through `execute_owned`: `RunnerReservation<'a>` borrows `JobExecutorHandle`, while `execute_owned` synchronously waits on the same runner and consumes/drops only `JobExecution`. The current actionable step is the P1 wrapper/factory construction specified above, not another standalone callback test. The earlier delegated-cgroup probe output is capability-only, not crash-recovery acceptance; no unverified identity or guessed cgroup name may be used. Production scheduling/startup recovery and v2 remain fail-closed.
- **Gates:** production scheduling/startup recovery and v2 remain fail-closed. Linux crash-orphan successor-drain primitives and their delegated parent-SIGKILL/live-descendant/no-late-write acceptance passed (R4a above); the remaining gate before this can close is R4b production provisioning/startup-recovery wiring plus the integrated crash/replay matrix (P5). This gate does not block the shared owner-seam implementation.

### B3/B4/B5 continuous-goal reconciliation

- **Identity / state:** branch `cross-platform/automatic-pairing-reconcile-20261002`, HEAD and upstream both `0c118f184ce35062b49935b0619c07fa33a85155`. Four tracked files are modified: Plan, handoff, Storage test, and Desktop archive source. No commit, push, or Windows handoff. Current owner: Cross-platform Owner.
- **Source reconciliation:** `SessionExecutionBoundary` is still unwired to production scheduling; it holds the borrowed session on its caller thread while `execute_owned` dispatches and drops `JobExecution` on the dedicated runner. `ArchiveExecutionJob` still performs legacy archive completion internally and retains its context through `Arc<Mutex<Option<_>>>`. Production transfer emits attempt-relative file paths, while legacy `complete_sidecar_archive` resolves Job-scoped staging; attempt-scoped preview exists but is not wired into a fenced finalizer. New behavior: `execute_archive_context` explicitly shuts down its per-execution Sidecar before metadata/intent/archive completion, and also shuts it down on download-error returns. Shutdown failure maps to `ARCHIVE_WRITER_DRAIN_FAILED` with the original download error retained; the call returns an execution failure and skips archive completion. This proves only direct-child/owned-reader cleanup; it does not prove escaped-descendant drain or combine aria2 with Sidecar. Storage v2 finalizer still lacks atomic `DownloadCompleted`; production scheduling remains unchanged and v2 remains fail-closed.
- **Validation:** new attempt-relative metadata/hash regression passes 1/1; Desktop completion tests pass 3/3, session-boundary tests 6/6, and `archive_context_shutdown_joins_sidecar_before_completion` 1/1 (included in completion tests). Sidecar supervisor library passes 16/16, including blocked-reader `ShutdownIncomplete` and parent/descendant pipe behavior. Storage library passes 142/142 and targeted v2 finalization passes 2/2. `cargo fmt --all -- --check`, `git diff --check`, and `node scripts/docs-audit.mjs` pass. Two exploratory Sidecar-held-pipe fixtures were discarded after they did not establish the intended condition; no such fixture remains. Linux environment is x86_64 under WSL2; prior cgroup delegated-service probe I/O failure remains a capability blocker. No Windows validation.
- **Historical next batch (superseded by the current execution cursor):** implement the approved runner-owned boundary on the dedicated runner thread (coordinator/persistence/claim/execution/drain/finalization co-located), first with a thread-identity/owner-order behavior test and no recursive runner dispatch. Then reconcile attempt-relative transfer paths with drain-gated, attempt-fenced prepare/publish/finalize and atomic verified transfer-derived `DownloadCompleted`. Current session test proves only scope retention, not owner co-location. Keep production/startup recovery gated until the lifecycle and Linux crash-orphan successor-drain gates pass.
- **Recovery gate:** Linux x86_64 under WSL2, cgroup v2 and user systemd available. The plain and explicit `Delegate=yes` disposable service probes failed writing `cgroup.procs` with I/O error (delegated unit `tw2tg-cgroup-capability-probe-delegated-1791978133.service`, exit 1). Earlier 2026-10-13 delegated owner/diagnostic PASS remains historical and is not crash-orphan acceptance. No trusted successor discovery/takeover protocol is present. Production scheduling/startup recovery and writer admission remain BLOCKED pending crash-surviving workspace+attempt containment identity and parent-SIGKILL/live-descendant/successor-drain/no-late-write proof. Never infer ownership from PID/time/name. This is an environment/recovery gate, not a product FAIL.
- **Validation provenance:** prior Workflow/Desktop and delegated-owner counts belong to their recorded historical revisions. This continuation ran Storage targeted tests (2/2), Storage library tests (141/141), and `git diff --check`; Desktop/Workflow suites and Linux crash-orphan acceptance were not run. Current production scheduling and v2 remain unchanged/fail-closed.
- **This continuation:** see the current execution cursor above. Windows coordinator/NTFS/native acceptance remains Windows-owned and independent.
- **2026-11-06 runner-boundary CAS-loss regression:** added
  `no_journal_internal_v1_successor_cas_loss_does_not_start_or_fail_successor`
  in `desktop/src-tauri/src/executor.rs`. The Linux boundary fixture provides
  no-journal InternalV1 predecessor state, reaches drain/evidence takeover, then
  forces the persistence port's successor CAS to return lost. The targeted test
  passes and verifies no successor execution factory invocation, unchanged
  predecessor `DOWNLOADING`/attempt 1, and no failure events. This is controlled
  port-level arbitration-loss coverage, not a real SQLite concurrency race.
  At this point, subprocess crash-after-CAS/restart recovery was still pending;
  it was subsequently added below. V1-02b stays `NOT_RUN`, and no Windows work
  was performed.
- **2026-11-06 subprocess restart regression:** added and passed
  `startup_recovery_retries_successor_after_cas_owner_is_sigkilled`. A worker
  subprocess runs real startup recovery over a real SQLite job and is SIGKILLed
  after Storage commits successor attempt 2, when the attempt-owned execution
  factory is entered. A fresh runtime reopens the same database through the
  production `recover_startup()` path, recovers the no-journal attempt as attempt
  3 exactly once, and a second startup recovery leaves the execution count at
  one. No real writer was launched; this does not substitute for delegated
  live-descendant/no-late-write acceptance. The remaining CAS-loss test injects
  arbitration loss through the persistence port rather than a concurrent
  SQLite writer. V1-02b remains `NOT_RUN`; no Windows work was performed.
- **Historical dependency matrix:** executable shared lifecycle work is the combined runner-owned resource/result contract, attempt staging, and attempt-fenced terminal state plus completion-event transaction. Production writer admission and startup recovery are dependency-waiting on trusted crash-surviving containment identity and successor-drain/no-late-write evidence. Windows coordinator/NTFS/native acceptance remains Windows-owner work and independent.

### Continuous-goal continuation checkpoint (2026-10-14)

- **Capability / gate probe:** environment is Linux x86_64 under WSL2, cgroup v2 mounted, user systemd running, `systemd-run` available, Rust 1.98.0 / Cargo 1.98.0. A disposable user service could not create/move a probe process into its child cgroup (`cgroup.procs` write returned I/O error; unit `tw2tg-cgroup-capability-probe-1791977973.service`, invocation `647e421cb1924e04b350bbb43f4d552c`). This is an environment capability failure, not a product FAIL. It does not establish parent-SIGKILL recovery and cannot be promoted to PASS. No repository fixture/protocol was found that supplies a trusted successor discovery mechanism. Recovery gate remains open; no PID/time/name inference is authorized.
- **Call-chain reconciliation:** `ArchiveExecutionJob::execute` still calls `complete_sidecar_archive` and records `DownloadCompleted` before returning; `SessionExecutionBoundary` only receives the result afterwards and calls unfenced generic terminal/finalize APIs. This is a concrete shared B3/B4/B5 contract gap, not a safe wrapper-only opportunity. Existing v2 prepare/publish/finalize and PREPARED fencing remain in Storage and must be reused. Production v2 rejection and legacy scheduling are unchanged.
- **This continuation:** the preceding Storage completion-event patch was withdrawn after review found that it supplied manifest media count without proving equivalence to the transfer result's file count. Storage source/tests are restored to their prior state. Runner resource/session ownership, attempt staging integration, real transfer/refresh lifecycle, production wiring, and Linux crash-orphan recovery remain incomplete. Current-source Storage tests passed 141/141 and targeted finalization tests passed 2/2; docs audit and diff check passed. No Desktop/Workflow tests or crash-orphan acceptance. Exact next batch is recorded in the current cursor. Current owner: Cross-platform Owner; no commit/push/handoff.

Historical continuation source (superseded by current cursor above): branch
`cross-platform/automatic-pairing-reconcile-20261002`, HEAD
`640d75ad7cee4ae8510d5a114cc9f160a3a84058` (`docs: advance P0 decision/cursor and remaining gates`).
Current source is `0c118f184ce35062b49935b0619c07fa33a85155`; worktree had the two
uncommitted documentation changes before the present update. Current owner remains
Cross-platform Owner. No commit, push or Windows handoff is made by this continuation.
Environment re-detected: Ubuntu x86_64 under WSL2; `/proc/self/cgroup` is
`/init.scope` and the hierarchy root is not writable, but an explicitly delegated
disposable user service is available. A fresh `systemd-run --user --wait --pipe -p
Delegate=yes` real diagnostic PASS: joined-bootstrap exec failure cleaned up,
positive setsid writer made its delayed write, and the killed setsid writer drained
with no late write; `/tmp/tw2tg-delegated-diagnostic-20261013.{log,exit}` (exit 0).
The actual ignored Rust `LinuxContainment` owner acceptance also PASS 1/1 inside
that service; `/tmp/tw2tg-linux-owner-delegated-20261013-retry.{log,exit}` (exit 0).
An independent `Delegate=yes /bin/true` capability probe also exited 0. These
results supersede the earlier general cgroup-unavailable statement, but are not
Desktop transfer/refresh or archive-lifecycle acceptance.

Re-read the production factory, `SessionExecutionBoundary`, Sidecar/aria2 ownership,
Storage v2 prepare/finalize APIs, and approved C1/B3/B4/B5 sequence. Confirmed
that `SessionExecutionBoundary` has test call sites only; persisted scheduling and
startup recovery still use `execute_persisted_from_factory`. The executor has no
attempt-fenced completion operation combining terminal state and
`DownloadCompleted`, and no production attempt-wide typed writer-drain owner. A
Desktop contained transfer/refresh integration fixture was explored and then fully removed:
two delegated attempts exposed test-harness protocol/startup errors (ready identity,
then fake aria2 exiting before RPC-ready); no production defect was established.
Existing `Aria2Supervisor` tests prove contained startup/readiness/shutdown only,
not the production `transfer_once` / `transfer_with_one_refresh` path. The
combined lifecycle remains unimplemented; wiring only the session boundary would
not prove writer quiescence or atomic archive completion and must not be reported
as a completed B3/B4/B5 integration. The aria2 config intentionally has no
arbitrary test-environment injection; adding a seam
that changes the launch boundary would not be equivalent evidence. No production
change or misleading mock/plain-spawn fixture was retained. The production transfer,
refresh and archive-completion gate is therefore still open, but the original
environment blocker is no longer accurate.

Current call-chain blocker remains architectural and safety-relevant: Sidecar
shutdown is not yet typed writer-quiescence authority at publication, aria2 owner
is local to `transfer_once`, and refresh must not begin until the prior writer is
proven drained. `SessionExecutionBoundary` exists but production entry points do
not use it; Storage v2 prepare/finalize and recovery are not composed into the
production archive commit. B3 reservation/claim, B4 attempt staging and typed
drain, and B5 fenced publication plus terminal DB finalization must be integrated
together; no reservation-only or primitive-only production milestone is
authorized. Storage's current PREPARED transaction already checks the durable
attempt counter against the manifest identity; do not report that check as
missing. D1 is dependency-waiting on C1 acceptance; F2 waits on C1→D1; F3 waits
for F2 and its concrete schema/transaction gates. Windows coordinator/NTFS
implementation and acceptance remain Windows-owner work, not a blocker to shared
design/implementation.
Historical next-action snapshot (superseded by the current execution cursor at
the top of this file): refactor the production execution-object/factory seam
so a runner-owned attempt session retains typed owners for both Sidecar and aria2
writer domains through refresh and archive completion. Compose that ownership
with the existing v2 Storage prepare/publish/finalize path and atomic
attempt-fenced terminal event/state; the former proposal to switch the real
persisted scheduling and startup-recovery paths at this point is superseded by
the current recovery gate. Only after the shared lifecycle is composed, add
protocol-correct delegated production transfer/refresh tests. Keep v2
fail-closed; Windows coordinator, NTFS and native acceptance remain Windows
Owner work and `NOT_RUN`.

**Historical verification snapshot:** source/ownership call-chain inspection only;
no product Rust tests were run in that earlier continuation. Its documentation
audit and diff-check results do not describe the current continuation. Current
validation and implementation status are recorded in the execution cursor above.

Decision update (2026-10-13): user approved Plan A, retaining the generic
runner-owned session and object-safe factory while allowing bounded shared
ownership/lifecycle changes for C1 B3–B7. ADR-015 and the Plan now record that
contract. The call-chain observations above remain implementation evidence.

**Historical validation snapshot (source `1f4e656`; not run in this continuation):**
Storage 141/141, Workflow 35/35, Desktop 299 passed + 1 ignored;
`cargo fmt --all -- --check`, `git diff --check`, and `node scripts/docs-audit.mjs`
PASS. These historical checks do not include the current source revision.

**Historical owner/resource observations:** `ProductionExecutionFactory::create_attempt_execution`
spawns a ready Sidecar before returning the `JobExecution`, so the execution
object owns that supervisor before runner dispatch. `ArchiveExecutionJob::execute`
performs transfer and Storage publication internally, while aria2 containment is
created and destroyed per `transfer_once`. `WriterLifecycle` owns exactly one
`WriterContainment`; its borrowed `DrainedWriters` cannot outlive that owner.
Consequently factory-level allocation of attempt staging would still precede the
required runner-owned lifecycle and cannot prove Sidecar-plus-aria2 quiescence.
Do not insert a synthetic drain token or enable InternalRenameV2 until execution
resource ownership and publish/finalize are composed under the concrete runner.

**Historical batch record (source `1f4e656`; not current checkout):**
`ArchiveService::publish_prepared_internal_rename_v2` composes
prepare → journaled two-phase rename → no-replace directory commit → fenced
finalize in one Storage method, with `ArchiveRecoveryFailpoint` wired at all
three filesystem boundaries. Exit-gate tests (7 new `v2_forward_publish_*`):
full composition with event consistency, all three crash windows converging
through shared recovery replay, destination collision without finalization,
stale attempt fail-closed, PREPARED-beats-cancellation arbitration, candidate
rollback rejection, and duplicate-completion read-only replay. Evidence:
`cargo test -p xarchive-storage --lib` 141/141 PASS (7 forward + 8 recovery),
`cargo test -p xarchive-workflow --lib` 35/35 PASS, `cargo fmt --all -- --check`
PASS, `git diff --check` PASS, non-strict Clippy clean except the pre-existing
`too_many_arguments` lint on `preview_sidecar_archive_attempt` (present in HEAD
`1f4e656`, untouched by that batch). That historical record claimed P4 delivered
the fenced terminal completion via `complete_persisted_for_attempt` and that
`SessionExecutionBoundary::execute_session` used it; current source does not.
`cargo test -p xarchive-desktop --lib` was 299 passed + 1 ignored PASS.
Historical changed-file record (that batch):
`crates/xarchive-storage/src/archive_service.rs`,
`crates/xarchive-storage/src/lib.rs`, `desktop/src-tauri/src/executor.rs`
(code) plus the three P0 documentation files. No commit, push or Windows
handoff. **This does NOT enable v2 acceptance:** `complete_sidecar_archive`
keeps rejecting `InternalRenameV2`, production jobs keep enrolling
`InternalV1`, and `execute_persisted_from_factory` still bypasses the session
boundary. This historical next-action text is superseded by the current cursor
above. Next: integrate B3 reservation/claim/session with attempt-owned staging,
typed writer drain and B5 finalization as one production lifecycle; then add
production transfer/refresh evidence. Do not implement a completion-only fence
or session-only cutover as a substitute for that lifecycle.
P3 real-transfer evidence stays BLOCKED (no aria2c/gallery-dl); keep v2
fail-closed.

The remaining continuation/checkpoint entries below are historical snapshots.
Where they describe cgroup unavailability or the next transfer fixture, this
current cursor supersedes that status: delegated cgroup capability and owner
primitive are now proven, while production transfer/refresh and archive lifecycle
acceptance remain open.

Latest confirmed prior milestone: delegated production-factory fixture using
persisted specs, actual attempt factory, ready-v2 and target-side membership;
execution destruction removed the observed writer group, PASS 1/1
(`/tmp/tw2tg-factory-real.exit` = 0). This is not transfer, refresh or explicit
publication-quiescence evidence; Drop remains best-effort.

This historical continuation revalidated branch `cross-platform/automatic-pairing-reconcile-20261002`,
HEAD `94f533e1ed0de5cf818e1a9b5e6e703ccad38c02` (upstream-equal before this batch).
The runtime provisioning continuation is committed as `7eac279`. The ignored
production factory handshake/membership/drop-cleanup acceptance passes 1/1 in an
explicitly delegated disposable user service; Desktop `production::` tests pass
12/12. Direct shell execution is denied by the WSL cgroup boundary, but the
delegated service provides equivalent evidence for this factory acceptance.
A delegated production-transfer fixture was prototyped and removed after
fixture-only startup/protocol errors; no production defect was established.
Refresh still requires proof that the old writer is drained before Sidecar refresh.

Next gate: resolve whether committed architecture records approve the production
Coordinator, staging, and finalization ownership contract; if not, obtain that
precise decision before shared API changes or production wiring. Then integrate
B3/B4/B5 together and test drain-before-refresh/publication plus actual
`transfer_once` and `transfer_with_one_refresh` worker membership and cleanup.
This is shared lifecycle work, not Windows blocking. v2 remains fail-closed.
Windows/full workspace NOT_RUN; current owner Cross-platform Owner.

Publication checkpoint: implementation is committed in `daf3e0c` (probe
synchronization), `9fbe69d` (Linux owner), `3842a86` (dual supervisors), and
`42c5884` (Desktop opt-in provisioning/transfer wiring). Current owner remains
Cross-platform Owner; this is progress publication, not Windows handoff.
The documentation commit containing this checkpoint identifies the publication
revision. No implementation dirty state remains. Latest publication validation:
Download 52 unit + 7 driver tests, Sidecar supervisor 16 unit tests, Workflow
35 unit tests plus integration/doctests, Desktop 299/299 PASS. Delegated owner
1/1 and dual supervisor 7/7 PASS. Affected crates' strict Clippy and Desktop
no-deps strict Clippy PASS; fmt/diff/docs-audit PASS. Evidence:
`/tmp/tw2tg-sync-validation.exit`, `/tmp/tw2tg-sync-real.exit`, and
`/tmp/tw2tg-sync-owner-real.exit` all 0. Transitive Desktop strict Clippy still
has the previously recorded Storage argument-count failure; not relabeled PASS.
Runtime provisioning, production-path refresh/factory fixtures, B3/B5/recovery
remain incomplete. v2 fail-closed; full workspace and Windows NOT_RUN.

Continuation threads explicit Linux provisioning from production factory into
ArchiveExecutionContext and both initial/refreshed aria2 transfers. Each transfer
creates an exclusive group and uses contained spawn; provisioning failure never
falls back. Cleanup/monitor failures now change expired-URL failure to
ShutdownIncomplete, preventing refresh while old writer shutdown is unconfirmed.
Provisioning is configuration only (Clone), not cloned owner/authorization.
Runtime does not yet supply it. Targeted rejection tests 5/5 PASS; initial chain
Desktop regression 298/298 PASS. Strict transitive Clippy FAIL on pre-existing
Storage preview too-many-arguments; no assertion/lint suppression added.
Final no-deps Desktop Clippy and regression evidence:
`/tmp/tw2tg-chain-final.{log,exit}`. Next: delegated production transfer/refresh
and factory fixtures, then runtime admission/B3/B5 integration. All uncommitted;
v2 fail-closed, Windows and full workspace NOT_RUN.

Current continuation adds explicit Linux provisioning to ProductionExecutionFactory
(`with_linux_containment`): delegated parent, Python and launcher are supplied
by the caller, not inferred from environment. Opt-in Sidecar creation uses the
retained-owner contained start and shared ready-v2 validation; failure does not
fall back to uncontained startup. Default/runtime wiring remains unchanged.
Exclusive pid/sequence group creation refuses orphan collisions rather than
reusing them. CROSS_PLATFORM_CHANGE_REQUIRED applies. Desktop check and existing
factory regression PASS (`/tmp/tw2tg-production-optin.exit` = 0); no delegated
factory integration test yet. Contained RPC fixture now exercises authenticated
addUri, actual fixture payload write and tellStatus complete before shutdown;
delegated 3/3 and strict Download Clippy PASS (`/tmp/tw2tg-transfer-contained.exit`
= 0). This is a fixture, not real aria2 transfer or refresh verification.
Next: factory delegated integration test, thread explicit provisioning into
aria2 transfer/refresh, then runtime admission and B3/B5 finalization. Production
v2 remains fail-closed; no commit/push. Full regression and Windows NOT_RUN.

Continuation: contained aria2 initialization now explicitly drains/removes the
already-created owner on config/client/secret initialization failure, preserving
cleanup diagnostics. Delegated tests cover invalid config before spawn, bounded
startup exit, and successful authenticated getVersion from a target asserting
its own cgroup membership, followed by repeated shutdown and group removal
(3/3 PASS, `/tmp/tw2tg-rpc-ready-real.exit` = 0). Download module tests and
strict Clippy PASS; Desktop lib check PASS (`/tmp/tw2tg-init-owner.exit` and
`/tmp/tw2tg-rpc-ready-check.exit` = 0). RPC readiness uses a Python fixture,
not real aria2 or a completed transfer. No system aria2c found on PATH.
Next: contained transfer/refresh fixture and Desktop attempt-scoped provisioning;
then session-bound prepare/publish/finalize and restart integration. These remain
shared development, not Windows BLOCKED. CROSS_PLATFORM_CHANGE_REQUIRED remains
applicable. No commit/push; v2 remains fail-closed.

Latest verified cursor: Sidecar delegated fixtures now cover valid handshake /
graceful exit and timeout with a ready setsid descendant, kill/drain, reader
join and no delayed write (4/4 PASS). Download has opt-in Linux
`Aria2Supervisor::spawn_contained`, retained owner, secret/argv/environment
startup and explicit stop/drain/remove on startup failure and terminal paths.
Its delegated early-exit cleanup fixture PASS. Startup initially inherited a
15s RPC timeout despite a 1s startup deadline; bounded startup RPC now uses
the remaining deadline (fixture 1.01s, explicit <5s regression PASS).
Affected three crates' tests, strict Clippy and Desktop check PASS; logs and
exit 0: `/tmp/tw2tg-dual-bounded{,-real}.exit`. This is opt-in supervisor wiring,
not Desktop production integration, successful real aria2 transfer or recovery.
`CROSS_PLATFORM_CHANGE_REQUIRED` includes Download->Workflow Linux dependency.
Next: aria2 successful RPC/transfer and partial-start cleanup ownership,
then Desktop attempt-bound owner provisioning and B3/B5 commit integration.
All changes uncommitted; v2 fail-closed; Windows and full workspace NOT_RUN.

Latest continuation: contained Sidecar startup now carries environment set/remove
with removals winning, including the existing proxy-removal policy. A shared
`require_ready_v2` handshake wrapper explicitly shuts down on every handshake
failure and preserves cleanup diagnostics; contained and legacy starts use the
same validation. Delegated tests 2/2 PASS, including environment assertions and
invalid-capability rejection followed by group removal. Affected crates' tests,
strict Clippy and Desktop check PASS; exit files
`/tmp/tw2tg-handshake-final.exit` and `/tmp/tw2tg-handshake-real.exit` both 0.
`CROSS_PLATFORM_CHANGE_REQUIRED` applies to these API changes. Desktop production
still does not opt in. Next: valid handshake, startup timeout/descendant fixtures
and aria2 owner integration, followed by production B3/B5 lifecycle wiring.
Windows NOT_RUN, full workspace NOT_RUN; v2 fail-closed, no commit/push.

Current continuation adds owned piped startup and drain-gated, idempotent group
removal to LinuxContainment. The delegated target reports its own matching
cgroup membership before shutdown (PASS). SidecarSupervisor now has an opt-in
Linux `spawn_contained` path retaining the owner; startup failures attempt
cleanup, shutdown propagates containment failures, joins readers and removes
only drained groups. Its delegated lifecycle fixture PASS (not a protocol
handshake/descendant fixture). Existing uncontained paths remain unchanged.
`CROSS_PLATFORM_CHANGE_REQUIRED`: Linux-only dependency edge from Sidecar
supervisor to Workflow and contained startup API. Both affected crates' tests
and strict Clippy PASS, exit 0 in `/tmp/tw2tg-contained-final.exit`; delegated
tests exit 0 in `/tmp/tw2tg-piped-real.exit` and
`/tmp/tw2tg-contained-real.exit`. Desktop production does not use this yet.
Next: environment additions/removals, handshake and partial-start evidence,
then aria2 startup integration; crash-orphan recovery and publication remain
unfinished. No commit/push, Windows tests NOT_RUN, v2 remains fail-closed.

Latest verified continuation: `LinuxContainment::spawn` now retains its Child
instead of returning it. Stop closes admission, kills/reaps that launcher with
the same bounded deadline used for group drain, and retains the handle on
failure for retry. No supervisor integration or publication authority yet.
`CROSS_PLATFORM_CHANGE_REQUIRED`: provisional spawn API now returns `()`.
Workflow 35 unit, 19 integration (one delegated test separately executed), and
7 doctests PASS; strict Clippy and diff-check PASS, exit 0 recorded in
`/tmp/tw2tg-owner-fixed.exit`. Delegated owner smoke PASS with exit 0 in
`/tmp/tw2tg-owner-delegated.exit`; still no joined-target readiness proof.
The previously observed process-lock test failed even serially: the helper
closed stdout after READY before the probe printed HELD, allowing broken-pipe
exit and premature lock release. It now consumes HELD before closing stdout;
the parallel Workflow run passes. Production lock code was not changed.
Next: add owned pipe/argument startup integration for Sidecar, explicit group
removal and joined-target readiness; then aria2 integration. Overall goal
incomplete, v2 fail-closed, changes uncommitted; no Windows validation.

Latest continuation from `42790547fce6cc99d30a8e3b491382a444817b53`:
uncommitted Linux `LinuxContainment` retains an exclusively created directory
descriptor. It now owns launcher start/reap through `Self::spawn`, permanently
closes command admission on stop, and performs descriptor-relative kill/drain
with bounded, strict populated-state parsing. No supervisor or Desktop path
uses it yet. Workflow 35 unit tests, adapter path rejection, strict Clippy/fmt/diff
checks PASS; explicit delegated owner smoke test PASS (`/tmp/tw2tg-owner-real.log`, exit file 0).
The smoke test reaps a potentially not-yet-joined launcher before drain; it does
not prove joined target execution, escaped descendants or production cleanup.
Adapter start/reap is now behind the contained cgroup boundary; the caller no
longer constructs or spawns an unrestricted `Command`. Next: wire Sidecar and
aria2 shutdown/startup together, starting with start failure, partial-start and
shutdown/cleanup evidence on one supervisor before production use.
Pending commands can join after an early drain, so this provisional API must
not authorize publication. Readiness and partial-start regressions are still
required before production use. Group removal and crash orphan ownership remain
unfinished. Repository-map registration remains required when the adapter
interface settles.
Overall goal remains incomplete; no commit/push or Windows acceptance.

This cursor supersedes older publication/continuation snapshots below for current
routing. Follow [continuous execution](../development/continuous-goal-execution.md)
and the [Plan execution order](../development/desktop-download-output-plan.md#current-execution-order-and-status-vocabulary).

- Goal: all permitted non-Windows Plan implementation and verification; incomplete.
- Owner: Cross-platform Owner; `CROSS_PLATFORM_CHANGE_REQUIRED` for lifecycle contracts.
- Branch: `cross-platform/automatic-pairing-reconcile-20261002`.
- Source HEAD: `f6fb4c92ab3ee7ab404009439de44a14ae67a925`.
- Publication: Linux primitives/diagnostic committed as `a43e390`; Workflow
  contract committed as `86dc550`. This documentation commit is the publication
  revision (resolve through Git history). All intended changes are included;
  successful push must be verified separately. No ownership transfer is implied.
- Approved route: trusted tools, Python pre-exec launcher, outer session-owned
  orchestration; no malicious same-user migration sandbox claim.
- Current milestone: production B4 owner/adapter and supervisor integration,
  followed by combined B3/B5 wiring. Existing session boundary must be reused.
- Latest evidence: Workflow 35/35, strict Clippy/fmt/diff checks, exit 0 in
  `/tmp/tw2tg-writer-lifecycle.exit` and log; Sidecar 101/101, exit 0 in
  `/tmp/tw2tg-cleanup-regression.exit` and log. Earlier real cgroup checks are
  diagnostic evidence only, not validation of the new production contract.
- Pre-publication validation: Sidecar 101/101 and real delegated cgroup three
  checks PASS. Serial Workflow run passed 35 unit, 18 integration and 7 doctests,
  strict Clippy and docs audit. Logs: `/tmp/tw2tg-publish-serial.log` and
  `/tmp/tw2tg-publish-cgroup.log`, corresponding exit files both 0.
  Initial parallel coordination run failed
  `acquire_all_contention_releases_partial_process_locks`; serial rerun passed.
  Cause is unconfirmed; retain as a test-stability follow-up, not a proven
  environment defect or erased failure. Full workspace/Windows checks not run.
- Next action: review `writer_lifecycle.rs` against Sidecar/aria2 supervisor
  call chains; implement a Rust-owned Linux containment adapter with explicit
  startup/stop-drain errors and launcher resolution. Prove actual supervisor
  cleanup before introducing publication authorization. Do not create a second
  independent Python owner or keep adding diagnostic-only batches.
- Blockers: production integration is unfinished, not environment-BLOCKED.
  F2/F3 concrete contract decisions must be listed before their implementation;
  Windows work cannot be treated as a shared-development blocker.
- Independent work: review Storage prepare/finalize interfaces and D1 compatibility
  fixtures while preserving the approved C1 → D1 → F2 → F3 → G order.
- Prior stops: micro-batch completion, not evidence of a runtime budget limit.
  This request is documentation-only; no production gate or environment config
  changes are claimed. v2 remains fail-closed.

## Current GitHub publication (2026-10-13)

- Branch: `cross-platform/automatic-pairing-reconcile-20261002`.
- Source: `ec114343e56dc8f7689e750c447a81f5ed1742ea`.
- Launcher and diagnostic are separate implementation commits; this documentation
  commit is the publication revision, resolved through Git history.
- Working state at publication: all current changes included, no intended
  uncommitted remainder. Current owner remains Cross-platform Owner.
- Progress sync only, no Windows ownership transfer or native acceptance.
- Validation: Sidecar 84/84, Desktop session boundary 6/6, real delegated cgroup
  positive/kill-drain controls PASS. Full workspace not run; v2 stays fail-closed.
- Earlier uncommitted statements below describe prior checkpoints and are
  superseded by this publication.

## Runner boundary reconciliation (2026-10-13)

- Source inspection confirms `SessionExecutionBoundary` already owns generic
  coordination and persistence, and retains session scopes across execution and
  finalization. Do not describe B3 as wholly unimplemented or duplicate this type.
- Six existing Desktop session-boundary tests PASS: Send, scope lifetime,
  admission saturation, live-peer contention, claim loss and factory failure.
  Command: `cargo test -p xarchive-desktop --lib session_boundary -- --test-threads=1`.
- Production entry remains unwired pending B4/B5. Success uses existing
  `complete_persisted` and failure uses existing `fail`; this isolated test result
  does not prove atomic attempt-fenced publication/finalization or writer exit.
- Linux launcher coverage is now 11/11 PASS, including short membership write,
  mismatched membership, descriptor closure and exact argv forwarding.
- Overall non-Windows goal remains incomplete; v2 stays fail-closed.

## Linux pre-exec bootstrap continuation (2026-10-13)

- Added a Linux Python cgroup launcher that traverses an existing delegated
  directory with no-follow descriptors, joins and verifies membership before
  executing an absolute target. Join failure exits 125 without starting target.
- Launcher tests: 5/5 PASS. Real delegated cgroup diagnostic now uses the launcher:
  positive delayed-write control and kill/drain negative control both PASS.
- This is a trusted-tool lifecycle primitive, not a same-user adversarial sandbox.
  Supervisor ownership, packaging, cancellation and publication wiring remain
  incomplete. B4/B5 and the overall goal remain incomplete; v2 stays fail-closed.
- Current Cross-platform Owner retains ownership. Changes are uncommitted;
  no formal handoff or Windows acceptance is claimed.

## Published development checkpoint (2026-10-13)

- **New `/goal` capability correction (uncommitted continuation):** source
  `ec114343e56dc8f7689e750c447a81f5ed1742ea`, same branch and Cross-platform
  Owner. WSL2 root cgroup is not writable, but user systemd `Delegate=yes`
  supplies a writable disposable cgroup with `cgroup.kill`. The diagnostic
  `scripts/validate-cgroup-containment.py` PASS: a child calls setsid after
  its bootstrap enters the cgroup, its parent exits, group kill drains the
  cgroup, and its delayed write remains absent. This supersedes the general
  environment-unavailable cgroup claim, not the missing production B4 adapter.
  Python compile and diff checks PASS. PowerShell executes on Windows build
  29683; no artifact-bound native validation or ownership transfer is claimed.
  The all-non-Windows goal remains in progress: B3–B7, D1, F2/F3 and integrated
  G are still open and must not be classified as Windows-only blockers.

- **Diagnostic hardening:** the cgroup probe now runs a positive control proving
  an un-killed setsid writer performs its delayed write, then the killed control
  proving no write after kill/drain. Cleanup uses the exclusively owned cgroup,
  not cached-PID signals; bootstrap exit and bounded cleanup drain are checked.
  Both real delegated-service cases PASS, Python compile/diff checks PASS.
  Production launch remains open: both supervisors currently call Command::spawn;
  post-spawn migration has a writer race, and workspace unsafe_code=forbid rules
  out adding pre_exec. A trusted pre-exec bootstrap or reviewed kernel-backed
  spawn integration is required, including readiness/error propagation, explicit
  kill/drain before publication and protection against migration out of the group.

- Branch: `cross-platform/automatic-pairing-reconcile-20261002`.
- Source before this publication: `41636217fc0246751aec6a79fe8880dffc1827b1`.
- Implementation commits: `6d1f70a` supervisor shutdown results; `ccf2375`
  execution teardown before response; `5917198` Sidecar descendant cleanup;
  `b5e5ab2` session-bound writer-domain primitives.
- This checkpoint's documentation commit is the publication revision; resolve
  its hash through Git history. Earlier uncommitted/source-revision statements
  below describe prior checkpoints and are superseded by this publication.
- Current owner remains Cross-platform Owner. This is a GitHub progress sync,
  not a transfer of ownership or a request to start Windows implementation.
  All current changes are included in the five publication commits.
- Validation: Download 52/52, Sidecar supervisor 16/16, Workflow 33/33 unit
  tests plus crate integration/doctests PASS; Desktop 298/298; Python protocol-v2
  26/26; fmt, diff-check and documentation audit PASS. Captured validation exit
  0 in `/tmp/tw2tg-publish-validation.log` (local diagnostic log, not a portable
  evidence artifact). No full-workspace, Windows-native or cgroup acceptance.
- B4/B5 remain incomplete and v2 fail-closed. Directory sync/identity checks
  and process-group cleanup do not prove escaped-writer containment or grant
  publication authorization.

## Continuation — aria2 terminal polling cleanup (2026-10-12)

- `CROSS_PLATFORM_CHANGE_REQUIRED`: aria2 `is_running` now performs existing
  shutdown cleanup when polling observes natural child exit. Previously this
  observation could leave descendant writers and the RPC secret until another
  shutdown path ran. `wait_for_exit` is repeatable after cleanup.
- PASS: Download 51/51 and Desktop 295/295, both captured Cargo exit 0.
  The Unix shell fixture exercises polling, delayed descendant-write refusal,
  secret removal and repeated waiting. This is process-group cleanup evidence,
  not escaped-descendant containment or publication authorization.
- Branch/HEAD remain `cross-platform/automatic-pairing-reconcile-20261002` /
  `6567691`; changes remain uncommitted. B4/B5 integration and subsequent
  B6/B7/D1/F2/F3 remain development work, not Windows blockers. Windows native
  checks are NOT RUN; existing manual queue remains applicable.


## Current continuation — pinned session writer root (2026-10-13)

- **Retry durability correction:** fresh creation now syncs every traversed ancestor and retained parent, including existing directories; `EXIST` can represent an ancestor left unsynced by a previous failed call. Failure regression verifies descriptor order on initial creation and retry, all six staging/job/attempt failure positions, and exclusive attempt refusal. Workflow 33/33, doctests 7/7, strict Clippy/fmt/diff-check PASS. Earlier new-directory-only durability limitations are superseded for this traversal, not a power-loss or namespace isolation proof. This adds sync operations on existing ancestors and may fail closed on filesystems refusing directory sync. B4/B5 remain incomplete, v2 fail-closed; dirty state preserved, no commit/push/formal handoff or native Windows/cgroup/full-workspace validation.

- **Directory-sync failure verification:** private sync injection covers all six staging/job/attempt child-parent sync positions, checks descriptor identities and immediate stop on error, verifies partial-directory state and successful fresh retry before attempt creation versus refusal after attempt creation. Public creation remains fixed to `File::sync_all`; no bypass API exposed. Workflow 33/33, doctests 7/7, strict Clippy/fmt/diff-check PASS. No power-loss evidence or retroactive existing-ancestor durability claimed. Prior dirty state preserved; B4/B5 incomplete, v2 fail-closed, no commit/push/formal handoff or native Windows/cgroup/full-workspace validation.

- **Fresh directory sync follow-up:** Unix fresh creation now fsyncs each newly created ancestor and its retained parent, then the attempt directory and its parent, before returning success. Sync errors return `Io`; partial directories may remain and existing attempts are still refused. Workflow 32/32 and doctests 7/7, strict Clippy/fmt and diff-check PASS. No power-loss simulation or directory-sync fault injection performed; existing ancestors are not retroactively proven durable. This does not close namespace replacement or containment gates. Dirty state preserved; no commit/push/formal handoff, B4/B5 incomplete, v2 fail-closed, native Windows/cgroup/full-workspace checks not run.

- **Input-order correction:** ordinary session writes again validate session/relative path before root filesystem access; the identity-fence follow-up had moved pinning ahead of input validation. Regression checks traversal, absolute and empty paths still return `InvalidRelativePath` with a replaced root; valid paths still hit the identity fence. Workflow 32/32, doctests 7/7, strict Clippy/fmt PASS, captured exit 0, log `/tmp/tw2tg-input-order.log`. Full/native Windows/cgroup checks not run for this isolated ordering fix. Prior dirty state preserved, no commit/push/handoff, B4/B5 incomplete and v2 fail-closed.

- **Identity fence follow-up (`CROSS_PLATFORM_CHANGE_REQUIRED`):** fresh/existing adapters record device/inode from the descriptor they observed; `pin()` compares the opened descriptor against that snapshot and refuses mismatches. Ordinary session writes now use the same pin fence. Regression confirms same-name directory replacement blocks both new pin and ordinary writes, while an already pinned writer still targets the original directory. Workflow 32/32, doctests 7/7, strict Clippy/fmt PASS, captured exit 0, log `/tmp/tw2tg-root-identity.log`. This is not a deletion/inode-reuse-resistant identity: descriptors are not retained from adapter observation, and fresh mkdir/open still has a replacement interval. Full/Windows/cgroup validation not run for this isolated Unix identity fence; B4/B5 remain incomplete, v2 fail-closed. Branch/source HEAD and uncommitted ownership unchanged.

- **Boundary verification follow-up:** pinned-writer compile-fail examples reject consuming the borrowed writer before later pinned use and requiring Clone; a positive example compiles. Runtime regression now refuses directory/final-file links and missing intermediate directories after root rename/replacement, confirming no outside payload creation. No runtime API or product behavior changed. Doctests 7/7, Workflow 32/32, strict Clippy and fmt-check PASS, captured `VALIDATION_EXIT=0`, log `/tmp/tw2tg-pinned-boundary.log`. Full regression not run for isolated capability tests; native Windows and cgroup checks NOT_RUN, no containment acceptance claimed.

- **Identity/ownership:** branch `cross-platform/automatic-pairing-reconcile-20261002`, source HEAD `41636217fc0246751aec6a79fe8880dffc1827b1`, Cross-platform Owner. Prior dirty changes preserved; uncommitted/not pushed, no formal handoff.
- **CROSS_PLATFORM_CHANGE_REQUIRED:** `SessionWriterDomain::pin` returns a non-cloneable Unix `PinnedSessionWriter` borrowing the bound writer and retaining a private root descriptor. Writes recheck session/path authorization, use descriptor-relative create-new, and sync file/parent. No descriptor escapes. Regression renames the pinned root and creates a same-name replacement: writes reach only the original directory; traversal/overwrite remain refused.
- **Validation:** Workflow 32/32, doctests 4/4, strict Clippy PASS, captured `CHECK_EXIT=0`, log `/tmp/tw2tg-pinned-writer.log`. Full regression not run for isolated workflow capability; Windows/cgroup acceptance NOT_RUN because this batch tests Unix filesystem behavior only.
- **Limits:** pinning captures the directory at pin time, not necessarily the original adapter-created directory. Descendant directory replacement/rename and moving the pinned root outside staging are not prevented. No external writer isolation, ancestor durability, production lifecycle or B5 publication proof; v2 remains fail-closed.

## Current continuation — session writer compile-time lifetime evidence (2026-10-13)

- **Identity/ownership:** same branch `cross-platform/automatic-pairing-reconcile-20261002` and source HEAD `41636217fc0246751aec6a79fe8880dffc1827b1`; Cross-platform Owner, prior dirty edits preserved, uncommitted/not pushed, no formal handoff.
- **Verification only:** three compile-fail doctests cover consuming the session before later writer use, consuming the domain before later writer use, and requiring Clone on the bound writer. A positive generic example proves ordinary resolution compiles. No runtime/API behavior changed.
- **Validation:** doctests 4/4 (positive 1, compile-fail 3), Workflow units 32/32, strict Clippy and fmt-check PASS; captured exit 0, log `/tmp/tw2tg-writer-lifetime.log`. Full regression not run for documentation/type-contract tests only. Native Windows and cgroup containment NOT_RUN; no native behavior changed or acceptance claimed.
- **Limits:** Rust borrow evidence does not pin directory identity or constrain external writers. B4 pinned capability/containment/production lifecycle and B5 remain open; v2 fail-closed.

## Current continuation — descriptor-relative existing attempt query (2026-10-13)

- **Identity/ownership:** branch `cross-platform/automatic-pairing-reconcile-20261002`, source HEAD `41636217fc0246751aec6a79fe8880dffc1827b1`, current owner Cross-platform Owner. Prior dirty edits preserved; uncommitted, not pushed, no formal handoff.
- **CROSS_PLATFORM_CHANGE_REQUIRED:** existing attempt inspection now traverses each component with retained parent descriptors and `openat` using `DIRECTORY`, `NOFOLLOW`, and `CLOEXEC`, removing path-based metadata checks. It never creates missing directories. Regression covers valid lookup, linked staging root, missing attempt, regular-file attempt and linked attempt; existing linked-Job regression remains passing.
- **Validation:** Workflow 32/32, strict Clippy and fmt-check PASS; aggregate exit 0, log `/tmp/tw2tg-recovery-descriptor.log`. Full workspace regression not run for this isolated workflow adapter change. Windows native and cgroup checks NOT_RUN this batch because it only verifies the Unix lookup primitive, not native containment; those acceptance gates remain open.
- **Limits:** descriptors are not retained in the returned path binding. This lookup is not a recovery/publication permit and does not guarantee later namespace stability or exclude concurrent writers. Ancestor durability, pinned writer capability, production containment/lifecycle and B5 remain open; v2 stays fail-closed.

## Current continuation — descriptor-relative fresh attempt creation (2026-10-13)

- **Identity/ownership:** branch `cross-platform/automatic-pairing-reconcile-20261002`, source HEAD `41636217fc0246751aec6a79fe8880dffc1827b1`, Cross-platform Owner; prior dirty edits preserved. Uncommitted, not pushed, no formal handoff.
- **CROSS_PLATFORM_CHANGE_REQUIRED:** fresh staging/Job/attempt creation now uses retained parent descriptors with `mkdirat` and `openat(NO FOLLOW)` (implemented as `NOFOLLOW`). New directories request owner-only permissions; existing directories are not chmodded. Existing attempts remain exclusive/refused. Regression checks linked staging ancestor refusal, no outside creation, nested creation and private attempt permissions.
- **Validation:** Workflow 31/31, strict Clippy and fmt-check PASS; captured `VALIDATION_EXIT=0`, log `/tmp/tw2tg-mkdir-final.log`. Terminal integration completion reporting failed separately. Full regression not run for this isolated workflow adapter change. Windows/cgroup checks NOT_RUN this batch; follow-up remains with their native owners/capable environment.
- **Limits:** returned domain remains a path binding, not a pinned directory capability; concurrent rename/replacement stability and ancestor crash durability are not established. Recovery inspection still uses path-based checks. B4 production containment/lifecycle and B5 remain open, v2 fail-closed.

## Current continuation — B4 parent-directory sync (2026-10-13)

- **Sync-failure follow-up:** a private sync seam now exercises the production write sequence with deterministic file-sync and parent-sync errors. Both return `Io`, stop at the failed sync, preserve the created payload and reject overwrite on retry. The production entry always uses `File::sync_all`; no public injection API was added. Workflow 30/30, strict Clippy and fmt-check PASS, captured `VALIDATION_EXIT=0` in terminal output. Terminal integration separately reported an erroneous close state; this is not product failure. Initial Clippy test-module placement failure was corrected. Power-loss durability, Windows and containment acceptance are not claimed.

- **Identity/ownership:** branch `cross-platform/automatic-pairing-reconcile-20261002`, source HEAD `41636217fc0246751aec6a79fe8880dffc1827b1`; current owner Cross-platform Owner. Prior dirty changes preserved; this continuation is uncommitted, not pushed, and not a formal handoff.
- **CROSS_PLATFORM_CHANGE_REQUIRED:** Unix session-bound create-new writes now sync the retained immediate parent descriptor after syncing the file. Either sync failure returns an error; a created file can remain after failure. Tests cover nested payload and empty-file writes. Ancestor durability, namespace stability, process containment and publication authorization are not established.
- **Validation:** Workflow unit tests 29/29 PASS; strict Workflow Clippy and fmt-check PASS. Linux WSL2 only; Windows native and cgroup containment checks NOT_RUN in this continuation. B4/B5 remain incomplete and v2 remains fail-closed. Full regression not run because this change is confined to the workflow file-write primitive.

## Current batch — explicit supervisor shutdown results (2026-10-13)

- **Identity/ownership:** branch `cross-platform/automatic-pairing-reconcile-20261002`, starting HEAD `6567691d26f1f6b33f8153edcc95013bb79012d0`; prior uncommitted changes were preserved. Current owner: Cross-platform Owner. This work is uncommitted and is not a formal Windows handoff.
- **Implementation:** aria2 and Sidecar shutdown now return bounded cleanup outcomes, and the Sidecar stop command plus aria2 transfer caller consume failures. A successful transfer with failed cleanup is now a transfer failure. Reader panic/timeout, secret-file removal retry, and shutdown retry behavior have targeted tests. B4 attempt-bound writer authorization, B5 publication/recovery integration, and fail-closed v2 enablement were not changed.
- **Validation:** `cargo test -p xarchive-sidecar-supervisor -p xarchive-download` PASS (16 and 52 unit tests, plus 7 transfer-driver tests); `cargo check --manifest-path desktop/src-tauri/Cargo.toml` PASS; `cargo fmt --all` PASS. No cgroup containment or Windows-native validation was performed. These checks are local lifecycle evidence only, not B4/B5 acceptance.

## Continuation — attempt-bound writer-domain contract (2026-10-13)

- **Descriptor-relative create follow-up (2026-10-13, `CROSS_PLATFORM_CHANGE_REQUIRED`):** Unix `SessionWriterDomain::create_new_file` borrows the held session and uses existing rustix open/openat APIs with DIRECTORY/NOFOLLOW/CLOEXEC and create-new EXCL. Every root and relative-directory component is opened separately; bytes are written and file-synced without returning a writable handle. Root/intermediate/final symlink and overwrite regressions pass. This is not containment or publication: all directories must exist, rename/namespace stability and directory-entry crash durability are not guaranteed, and partial failures are never silently reused. Production v2 stays fail-closed; Windows adapter remains Windows Owner work. Source HEAD/branch and uncommitted ownership unchanged. Validation log: `/tmp/tw2tg-descriptor-validation.log`; Workflow 29/29 and crate strict Clippy PASS, aggregate exit 0. Full regression and native platform containment not run for this isolated primitive.

- **Live-session binding follow-up (2026-10-13, `CROSS_PLATFORM_CHANGE_REQUIRED`):** added `WriterDomain::bind_session` and non-cloneable `SessionWriterDomain`, borrowing both the domain and held `ExecutionSession`. Binding rejects stale/foreign identities and relative resolution rechecks the held session. Returned paths remain ordinary path bindings, not transferable I/O or publication permits. Production wiring, descriptor-relative I/O, containment and B5 remain open; v2 stays fail-closed. Branch/source HEAD remain `cross-platform/automatic-pairing-reconcile-20261002` / `41636217fc0246751aec6a79fe8880dffc1827b1`; all prior edits preserved, current owner Cross-platform, no commit/push/handoff. PASS: Workflow unit tests 28/28, formatter and diff check, aggregate exit 0 captured in `/tmp/tw2tg-writer-session-validation.log`. Full workspace/Windows/cgroup validation not run for this isolated shared contract change; no native acceptance inferred.

- **Boundary correction (2026-10-13):** writer-domain adapters now reject unsafe Job path components and non-absolute/traversing roots before creation; existing-root inspection checks all ancestors for links and missing directories. Added unsafe-identity and linked-ancestor/missing-payload regressions. `WriterDomain` is a path binding, **not** a live session authorization: its public adapters accept an identity without a held session. Lexical relative-path resolution does not protect against symlinks below the root or concurrent directory replacement; descriptor-relative I/O and OS containment remain open. Workflow unit-test output reports 27/27 passed, but terminal integration returned contradictory completion status, so process exit is not claimed from that run. No production enablement or formal handoff.

- **Identity/ownership:** branch `cross-platform/automatic-pairing-reconcile-20261002`, starting HEAD `41636217fc0246751aec6a79fe8880dffc1827b1`; prior working-tree edits were preserved. Current owner: Cross-platform Owner. This batch is uncommitted and is not a formal Windows handoff.
- **Implementation (`CROSS_PLATFORM_CHANGE_REQUIRED`):** added `xarchive-workflow::WriterDomain` and `WriterPath`, binding safe relative-path resolution to an `AttemptIdentity`, plus a Unix adapter for exclusive fresh attempt-root creation and existing-root inspection. Production paths are not yet wired to this API. The contract does not contain arbitrary writers, revoke raw filesystem access, prove process-tree exit, or authorize publication; no B4/B5 completion is claimed.
- **Validation:** `cargo fmt --all -- --check` PASS; `cargo test -p xarchive-workflow --lib writer_domain -- --test-threads=1` PASS (3/3); `cargo check -p xarchive-workflow --lib` PASS; `git diff --check` PASS. Full regression not run because this is an isolated new workflow module and prior dirty changes are retained.
- **Environment:** Linux x86_64 WSL2; cgroup v2 controllers are visible, but `/sys/fs/cgroup` is not writable. Writable-cgroup writer-containment acceptance is `BLOCKED` by environment capability; no Windows-native validation was performed (`NOT_RUN`). Continue to keep v2 fail-closed. Next gate is a stronger OS-backed writer containment/exit proof integrated with attempt ownership, followed by delayed-writer production-path tests and only then B5 publication/finalization work.

## Current batch — B4 writer-lifetime boundary review (2026-10-13)

- **Identity/ownership:** branch `cross-platform/automatic-pairing-reconcile-20261002`, source HEAD `41636217fc0246751aec6a79fe8880dffc1827b1`, equal to origin before this continuation. Current owner: Cross-platform Owner. Worktree also contains pre-existing uncommitted edits to `desktop/src-tauri/src/commands.rs` and the two B4 documents; all are preserved. No commit, push, or formal Windows handoff is claimed.
- **B4 finding:** reviewed `ProductionExecutionFactory::create_attempt_execution`, `ArchiveExecutionContext::download_v2`, both production download backends, `SidecarSupervisor`, `Aria2Supervisor`, and `ArchiveService`. Media downloader staging is attempt-scoped; metadata, Telegram intent, and completion still use the Job-scoped `ArchiveService` path. Sidecar `download_completed` is not proof of descendant exit. Sidecar reader shutdown is bounded and explicitly does not prove escaped descendants exited. aria2 process-group cleanup has Linux prerequisite tests, but no production-path writer-exit authorization currently spans through archive verification/completion. An additional read after cleanup would not establish that no writer remains.
- **Decision:** no completion-path or recovery/publication code was changed. Tracing the Sidecar shutdown handler showed that shutdown during an active download sets the interruption flag; it is not a non-cancelling drain/idle protocol and cannot be used as a normal-completion barrier. A future worker-level idle event alone would still not prove native process-tree exit. `SessionExecutionBoundary` already owns attempt and Job/destination authorization, but the production execution object crosses a `'static` runner channel and recovery/terminal persistence are not yet integrated into that boundary. B4 remains `IN_PROGRESS`, B5 remains `PLANNED`, and `InternalRenameV2` remains fail-closed. The next implementation gate is a non-cancelling Sidecar drain/idle-and-exit contract (or equivalent OS-backed supervision), shared attempt-scoped exit authorization for Sidecar and aria2, and cohesive runner/recovery/completion/finalization ownership before enabling production; then add production-path delayed-writer tests. Do not treat existing supervisor fixtures as end-to-end B4 evidence.
- **Existing uncommitted shutdown change:** `commands.rs` retains the Sidecar and reports shutdown incomplete when output reader threads remain unfinished. This avoids reporting `stopped` while owned readers still run; it is not process-tree proof, attempt staging wiring, or publication authorization. It remains uncommitted and was not changed in this batch.
- **Validation/review:** inspected production factory/archive/download paths, the session-boundary execution/finalization lifecycle, Sidecar v2 shutdown handling and gallery-dl process lifecycle, Sidecar supervisor exit/shutdown semantics, and aria2 supervisor plus its Unix delayed-writer fixture. The fixture proves only its Linux process-group prerequisite, not production authorization. No code tests were run because no code changed; Windows behavior remains `NOT_RUN`. Existing prior-round validation is recorded separately below and is not claimed as new evidence for this continuation.

## Continuation — existing attempt staging containment (2026-10-12)

- `CROSS_PLATFORM_CHANGE_REQUIRED`: the production factory now rejects the
  legacy unfenced `create` route and carries the claimed `AttemptIdentity` from
  `create_for_attempt` into the archive context. Sidecar staging resolution uses
  only the matching Job's `attempt-N` directory; missing/mismatched identity
  fails closed. Tests cover attempt 7 isolation and legacy rejection.
- This is partial B4 wiring, not full production commit integration: metadata
  and temporary files, complete reported-path validation, writer/process-tree
  join, and B5 fenced publication/finalization remain open. `InternalRenameV2`
  still fails before Sidecar execution. Windows not run; worktree uncommitted.

- `CROSS_PLATFORM_CHANGE_REQUIRED`: `FileStore::existing_attempt_staging_dir`
  now rejects a staging root or Job ancestor that is a symlink/reparse point,
  matching the fresh-attempt creation boundary. This closes an ancestor-swap
  escape in attempt recovery/preview path resolution.
- Added Unix regression replacing both staging root and Job ancestor with
  symlinks; both are refused. PASS: targeted 1/1, Storage 125/125,
  fmt-check, diff-check and docs-audit.
- The first targeted invocation selected zero tests due to an over-specific
  `--exact` filter; it was not counted as evidence. The corrected invocation
  selected and passed the regression. This is containment hardening only, not
  B4 production wiring or B5 publication authorization. Windows not run.
- Branch/HEAD unchanged (`cross-platform/automatic-pairing-reconcile-20261002` /
  `6567691`); all modifications remain uncommitted.

## Continuation — idempotent aria2 terminal polling (2026-10-12)

- `CROSS_PLATFORM_CHANGE_REQUIRED`: after natural-exit cleanup, repeated
  `is_running()` now returns `false` instead of `SupervisorNotRunning`; terminal
  polling and waiting are both idempotent. Regression covers poll, wait, poll.
- PASS: targeted regression 1/1; Download 51/51; fmt-check, diff-check and
  docs-audit. Windows validation NOT RUN. This does not upgrade best-effort Unix
  process-group cleanup to full process-tree authorization or complete B4/B5.
- State remains uncommitted on branch `cross-platform/automatic-pairing-reconcile-20261002`,
  HEAD `6567691`. Remaining shared Plan work is not classified as Windows-blocked.

## Current batch — cross-session handoff closeout (2026-10-13)

- **B4 aria2 process-group prerequisite (2026-10-12, CROSS_PLATFORM_CHANGE_REQUIRED):** Unix aria2 now starts in an isolated process group and uses group termination on startup failure, shutdown and natural parent exit; natural exit also removes its RPC secret. Reuses repository nix 0.29 via a Unix-only dependency. Real shell late-write regression PASS, Download 51/51 PASS, Desktop 295/295 PASS, captured exits 0. Windows process adapter unchanged; full escaped-descendant containment and production attempt publication remain open. Adds dirty Download Cargo.toml/supervisor.rs files; old dirty counts are historical.

- **B4 incomplete-stop refusal (2026-10-12, CROSS_PLATFORM_CHANGE_REQUIRED):** `wait_for_exit` no longer reports success when owned readers remain unfinished, and supports retry after the direct child has exited. Desktop `stop_sidecar` retains the supervisor and records an error instead of returning `stopped` when readers remain. Added blocked-reader/retry and timeout-preserves-child regressions. Supervisor 15/15 PASS. Desktop rerun evidence is recorded in the Plan checkpoint; no complete writer-tree or production B4/B5 acceptance is claimed. This update also modifies `desktop/src-tauri/src/commands.rs`; prior dirty-file counts are historical.

- **B4 supervisor prerequisite (2026-10-12, CROSS_PLATFORM_CHANGE_REQUIRED):** supervisor owns stdout/stderr reader handles, joins finished readers with bounded shutdown waiting, and exposes reader completion without claiming process-tree proof. Natural parent exit now invokes existing process-group cleanup before discarding the Child identity. Unix shell fixtures cover idempotent shutdown and a parent exiting while a descendant holds pipes. Supervisor 13/13 PASS; final Desktop rerun 295/295 PASS, both Cargo exit 0; fmt/diff-check/docs-audit PASS. Production attempt staging/publication and full writer-tree proof remain open. Worktree now additionally modifies the two supervisor source files; the earlier nine-file count is historical.

- **Attempt-aware factory prerequisite (2026-10-12):** `JobExecutionFactory::create_for_attempt` is an object-safe, fail-closed shared port (`CROSS_PLATFORM_CHANGE_REQUIRED`). The session passes its claimed `AttemptIdentity`; factories without explicit attempt support must not silently create Job-level writers. Probe factories assert the Job and claimed attempt. Production still refuses this port until cohesive B4/B5 integration. PASS: session tests 6/6, Desktop module 295/295 (Cargo exit 0), fmt-check and diff-check. B4–B7/D1/F2/F3 remain implementation work, not Windows blockers; this does not complete the Plan.

- **Prerequisite defect fix (2026-10-12):** factory errors after the B3 durable claim now enter the session's existing failure-finalization branch instead of escaping through `?` and leaving the Job `DOWNLOADING`. A regression proves persisted `FAILED` plus a failure event, scope release and runner admission release. Targeted session tests 6/6 PASS with captured Cargo exit 0. This is shared lifecycle behavior (`CROSS_PLATFORM_CHANGE_REQUIRED`). C1 B4–B7, D1 and F2/F3 still require implementation; they are not Windows-only blockers and the all-non-Windows request is not complete.

- **Latest resumption evidence (local date 2026-10-12):** B3 probes now require explicit `LockError::Contended` for both Job and destination scopes at factory creation, execution and durable state writes; arbitrary lock errors no longer count as proof of ownership. Targeted `executor::session_boundary_tests` 5/5 PASS, formatting PASS, diff-check PASS. The terminal integration reported closure, but the separately reread complete test log confirms the test result. Earlier module totals below are retained historical evidence, not newly rerun totals. B4/B5 remain NOT RUN/not implemented; the all-non-Windows goal is incomplete. Implementation sequencing gates are not Windows environment blockers. The existing 2026-10-13 heading is retained from the supplied checkpoint; it is later than this environment's local date.

- **Identity/ownership:** branch `cross-platform/automatic-pairing-reconcile-20261002`, HEAD `6567691d26f1f6b33f8153edcc95013bb79012d0`, equal to upstream. The worktree has **nine** dirty files and none are committed (the earlier closeout recorded six; the B3 session added three — see the difference note below): `crates/xarchive-storage/src/file_store.rs` (non-behavioral `#[deprecated]` guard on `attempt_staging_dir` plus internal test migration to `create_attempt_staging_dir`), `desktop/src-tauri/Cargo.toml` (new `xarchive-workflow` dependency), `desktop/src-tauri/src/executor.rs` (C1 B3 `SessionExecutionBoundary` + 5 tests), `Cargo.lock`, and five documentation files (`docs/development/desktop-download-output-plan.md`, `docs/development/roadmap.md`, `docs/status/platform-handoff.md`, `docs/validation/windows-manual-steps.md`, `docs/validation/windows-queue.md`). Current owner is Cross-platform Owner. This is not `READY_FOR_WINDOWS`: no commit, push, formal handoff, or Windows acceptance is claimed.
- **This session's work:** implemented the C1 B3 runner-owned execution-session boundary — the missing owned persistence/coordinator/session surface the C1-A checkpoint identified. `SessionExecutionBoundary<P, C>` owns a `JobPersistence` context and a `Coordinator` (generic over the shared port) and runs runner-admission → Job+destination scope → durable claim-under-guard → factory-after-claim → single-active-runner dispatch with the boundary's owned snapshot → attempt-fenced terminal write + finalization → session released last, with the runner reservation held through finalization. Contention, a lost claim, and a saturated runner are all non-failing/reschedulable (no attempt, no `FAILED`). Five regression tests prove it, including a compile-time `Send` assertion for the `'static` scheduler thread. This is a `CROSS_PLATFORM_CHANGE_REQUIRED` shared change (new `desktop/src-tauri → xarchive-workflow` dependency; boundary generic over the shared `Coordinator`); the Windows `Coordinator`/NTFS adapters remain Windows Owner work. Production download entry is **not** yet switched onto the boundary (B4/B5 gating), so production v2 stays fail-closed.
- **Difference from the earlier closeout (repo is authoritative):** the task's opening note described six dirty files. The repo actually carries nine: the three additional files (`Cargo.lock`, `desktop/src-tauri/Cargo.toml`, `desktop/src-tauri/src/executor.rs`) are the B3 implementation added by this continuation and are uncommitted. Desktop module tests are now 294/294 (was 289/289) because of the five new `session_boundary_tests`.
- **Validation on the current dirty tree:** `cargo fmt --all -- --check` PASS; `cargo check -p xarchive-desktop --lib` PASS; `cargo test -p xarchive-storage --lib -- --test-threads=1` 124/124 PASS; `cargo test -p xarchive-workflow --lib -- --test-threads=1` 22/22 PASS; `cargo test -p xarchive-desktop --lib -- --test-threads=1` 294/294 PASS; `git diff --check` PASS; `node scripts/docs-audit.mjs` PASS. NOT_RUN: full workspace regression, strict workspace Clippy (pre-existing lint failures recorded earlier), Node/Sidecar suites — no full cross-module regression was required for this targeted session-boundary addition. Windows-native checks remain `NOT_RUN`/`BLOCKED`; no handoff-bound artifact exists.
- **Remaining-work disposition:** C1 B4 (attempt-owned staging + proven writer/process-tree exit), B5 (fenced publication and transactional finalization) and switching the production download entry onto the boundary, then B6 (replay/restart matrix) and B7 (Desktop recovery integration) are cross-platform work the next task continues — B4/B5 must land before the production entry moves onto the boundary, and B6/B7 depend on B1–B6. E's persisted tool arguments and Sidecar/aria2 argv wiring and the F2/F3 shared contracts remain open. D1 stays gated on C1 and F2/F3 stay gated on C1+D1 per the approved order — do not start them. The reverted service-recovery attempt in `archive_service.rs`/`archive_recovery.rs` (failed `cargo check -p xarchive-storage --lib`) must not be repeated as a partial change; a complete owned persistence/coordinator/session boundary is required first (now built and tested). Windows-only acceptance stays consolidated in `docs/validation/windows-queue.md` and `docs/validation/windows-manual-steps.md` and requires a formal Git handoff plus a fresh artifact (Windows Platform Owner). ZIP/7z remain deferred pending a separate dependency/security/license decision.


## Current batch — `/goal` non-Windows continuation (2026-10-13 update)

- **Identity/ownership:** branch `cross-platform/automatic-pairing-reconcile-20261002`, starting HEAD `6567691d26f1f6b33f8153edcc95013bb79012d0`, equal to upstream. Three pre-existing uncommitted documentation edits were retained; this update changes only documentation, and the worktree additionally carries the non-behavioral `FileStore::attempt_staging_dir` deprecation guard in `crates/xarchive-storage/src/file_store.rs` (no behavior change). Current owner is Cross-platform Owner. This is not `READY_FOR_WINDOWS`: no commit, push, formal handoff, or Windows acceptance is claimed.
- **Scope/result:** C1 B3–B7 remain unsafe to integrate independently: claim precedes factory execution, production uses Job-level staging, publication and finalization are inside the execution object, runner admission ends before post-run persistence, and the Storage recovery failpoint is unused. A caller-local reservation change cannot establish the required owned persistence/coordinator/session boundary. A new non-behavioral guard now marks `FileStore::attempt_staging_dir` deprecated so fresh-attempt creation is directed to the exclusive `create_attempt_staging_dir` helper; all internal callers/tests have been migrated off the deprecated path. v2 remains fail-closed; D1 remains gated on C1. F2/F3 remain after D1 in the approved sequence; unresolved concrete schemas and failure contracts are not guessed. No production behavior changed and no feature completion is claimed.
- **Linux validation:** Rust formatting and Storage file-store tests were run for this batch. `cargo fmt --all -- --check` PASS; `cargo test -p xarchive-storage --lib file_store -- --test-threads=1` 12/12 PASS; `git diff --check` PASS; `node scripts/docs-audit.mjs` PASS. The previously recorded Workflow/Storage/Desktop module PASS results remain primitive/module evidence only and do not establish integrated C1 acceptance. Full regression was not run.
- **Environment/Windows:** Ubuntu x86_64 under WSL2; `/mnt/c`, `powershell.exe` and `DISPLAY=:0` exist, but no native Windows Desktop runtime, handoff-bound artifact, verified disposable NTFS fixture, or artifact-bound evidence capture was established. No Windows check was run or inferred. Integrated C1/D1/F2/F3 remain implementation-gated; Windows adapter/NTFS/process/GUI checks remain `NOT_RUN`. Manual steps are consolidated in `docs/validation/windows-queue.md`.

## `/goal` continuation disposition — 2026-10-13

The Plan's B1/B2 statuses were reconciled with the inspected call graph; C1 B3–B7 remain shared implementation work and v2 remains fail-closed. F2/F3 were not started because the approved dependency sequence gates them on C1 and D1, and their precise shared contracts remain open. No production files changed. Documentation audit and `git diff --check` pass; full regression was not run. Windows-native work remains queued for a formal Git handoff and fresh artifact.

## 2026-10-12 approved-scope continuation — attempt preview primitive only

- Current branch: `cross-platform/automatic-pairing-reconcile-20261002`;
  source HEAD remains `344322ba7cd1a75588f5def746eb061451114c87` during this
  uncommitted batch. Current owner: Cross-platform Owner. Existing five dirty
  files from the previous continuation were reviewed and retained; this batch
  additionally changes Storage source/tests and the Plan. No commit, push, or
  formal Windows handoff is claimed.
- The user approved the sequence C1 (B3–B7) → D1 → F2 → F3 → integrated G.
  F3 decisions are now explicit in the Plan: per-record conflict preview and
  partial acceptance committed atomically; reject apply when tasks are active;
  ship individual record files before ZIP/7z. These are product decisions, not
  implementation claims.
- Implemented one bounded Storage primitive: `ArchiveService::preview_sidecar_archive_attempt`
  requires an attempt number and reads only that existing attempt staging tree.
  Added tests proving a distinct attempt payload is used rather than legacy
  staging and that a legacy-only payload does not permit fallback. This does not
  wire Desktop execution or enable D1/C1 v2.
- The C1 lifecycle remains unsafe to enable: production execution still claims
  before factory creation, `download_v2` writes to Job-level staging, the
  archive commits inside the execution job, v2 recovery explicitly fails closed,
  and runner admission currently releases before post-run persistence. B3–B7
  require a combined runner-owned claim/session, writer-exit, fenced publication
  and transactional finalization/recovery design. D1, F2, F3 implementation and
  integrated G are not complete. No Windows behavior is inferred.
- Linux validation: initial red run failed at compile time because the API was
  not yet implemented, as expected; after implementation, the targeted tests
  pass (2/2) and the Storage library passes (124/124). `cargo fmt --all --
  --check`, `node scripts/docs-audit.mjs`, and `git diff --check` pass. Full
  workspace, Desktop/Workflow module suites, and Windows validation are not run
  for this bounded Storage API change.

## Current cross-session status — 2026-10-12 (attempt staging hardening; no Windows handoff)

- **Current identity:** branch `cross-platform/automatic-pairing-reconcile-20261002`,
  source HEAD `344322ba7cd1a75588f5def746eb061451114c87`, equal to upstream at
  inspection; working tree contained three pre-existing uncommitted documentation
  edits and now has five modified files, including the Storage staging helper and
  regression tests. Current owner is Cross-platform Owner. No formal Windows
  handoff has occurred. Refresh
  source SHA and dirty-state after the documentation batch is committed; this
  working tree is not itself a handoff.
- **Goal status:** the user's `/goal` is to complete all Plan development/tests
  independent of Windows and then consolidate Windows-specific manual checks.
  This is **not complete**. B1/B2 are implemented, B3's two-phase Workflow
  contract is tested, but Desktop production does not create/hold a session.
  B4 attempt staging/writer-exit proof, B5 fenced publication/finalization, B6
  replay/restart matrix and B7 Desktop recovery integration remain shared gates;
  v2 recovery and D1 remain fail-closed/gated. F1 shared preference/pre-render
  theme/token implementation is present; F2 remains planned but its maintenance-mode
  wait-and-apply decision is confirmed; F3 has open shared
  schema/dependency/transaction design gates. E3 shared actual-spawn evidence is
  recorded in the Plan. Integrated G is still open.
- **Next shared sequence:** C1-A call-graph review established that the current
  entry durably claims before factory creation and the factory prepares Job-scoped
  staging; there is no safe standalone session insertion point. No regression
  hook was added because current contracts cannot prove lock-before-claim without
  changing production interfaces. Combine runner-owned reservation-before-claim
  with attempt-isolated staging and proven writer/process-tree exit; add
  attempt-fenced publication and transactional DB/Telegram finalization; complete
  service replay/restart matrix; integrate Desktop recovery. F2's
  design is confirmed: explicit maintenance mode blocks new cross-process admission,
  drains active tasks through finalization, allows cancellation before apply, rechecks
  preview revision, persists before updating runtime state, and releases maintenance
  on every outcome. F2 implementation remains planned; F3's remaining §11 shared
  schema/dependency/transaction questions remain open. No Windows adapter absence is
  a blocker to these shared tasks.
- **Ownership and platform status:** lack of the Windows coordinator is not a
  blocker to shared Linux design/implementation. Linux owns the shared contract and
  Linux adapter verification; Windows Owner owns its coordinator, NTFS/native
  process semantics, and Windows acceptance. Do not infer these from Unix tests.
  Current environment is Ubuntu under WSL/Linux; no Windows validation or fresh
  Windows artifact was used in this batch.
- **Environment and validation:** Ubuntu x86_64 under WSL2; Rust/Cargo 1.98.0,
  Node 26.7.0 and Python 3.14.4 detected. `/mnt/c`, `powershell.exe` and
  `DISPLAY=:0` are available, but no native Windows Desktop runtime, verified NTFS
  archive target, fresh handoff-bound Windows artifact or evidence capture tied to
  that artifact was available; no Windows check is inferred from WSL capability.
  Fresh Linux validation on this uncommitted continuation: `cargo fmt --all
  -- --check` PASS; Workflow `cargo test -p xarchive-workflow --all-targets --
  -- --test-threads=1` PASS (40 tests: 22 unit + 11 coordination + 5 session +
  2 no-replace); Storage library 122/122 PASS;
  Desktop library 289/289 PASS; docs audit and `git diff --check` PASS. A prior
  parallel Cargo run produced five Workflow cross-process failures; the serial
  rerun passed, so those failures are retained as test-resource interference,
  not product evidence.
  These module tests do not verify production session wiring or integrated C1. Windows GUI,
  NTFS/native coordinator/process and artifact-bound checks remain `NOT_RUN` with
  manual steps in `docs/validation/windows-queue.md`; no formal handoff is claimed.

## 2026-10-12 C1-A continuation — design boundary and shared docs reconciliation

- Current source remains HEAD `344322ba7cd1a75588f5def746eb061451114c87`;
  documentation synchronization is uncommitted (four modified documentation
  files). No formal handoff or production
  source change has been made in this continuation.
- Confirmed C1-A architecture: preserve object-safe Executor/factory boundaries;
  a concrete generic runner owns coordinator, session and independent persistence
  context, performing reservation before durable claim. Current call graph claims
  before factory creation and then uses Job-scoped staging, so no safe standalone
  production insertion point exists. The current implementation checkpoint is
  limited to design review; no production seam/test hook was added because it would
  not establish cross-process lock-before-claim without changing production
  interfaces. Combine production session wiring with B4/B5. B4/B5/B6/B7 remain
  gated and v2/D1 remain fail-closed.
- F2 maintenance-mode wait-and-apply behavior is confirmed: cross-process
  admission closure, graceful active-task drain, cancellable wait, revision
  recheck, durable-before-runtime apply, and maintenance release/recovery on every
  outcome. Implementation remains `PLANNED`; F3's remaining shared design gates
  remain open.
- Plan, architecture overview and Windows queue were synchronized without changing
  unrelated ownership or historical evidence. The first documentation-only
  checkpoint ran `node scripts/docs-audit.mjs` and `git diff --check` (both PASS);
  the expanded Linux module sweep is recorded in the following `/goal` checkpoint.
   No Windows runtime, NTFS, native process, or artifact-bound acceptance was run.

## 2026-10-12 `/goal` continuation — attempt staging hardening and validation

- Branch `cross-platform/automatic-pairing-reconcile-20261002`; source HEAD
  `344322ba7cd1a75588f5def746eb061451114c87` (equal to upstream at inspection);
  uncommitted state in `crates/xarchive-storage/src/file_store.rs` and the four
  documentation files listed above.
  Current owner remains Cross-platform Owner; no commit/push or formal Windows
  handoff is claimed.
- Added exclusive attempt staging creation so an existing attempt directory is
  never silently reused. The regression suite covers duplicate creation, an
  existing attempt's data preservation, retry isolation, and symlinked job and
  staging parents. It caught and fixed a real gap: `resolve_within` checked
  descendants but not the staging root itself, allowing a symlinked root to
  redirect directory creation.
- Re-reviewed the live executor/factory, ArchiveService, FileStore, Workflow and
  Storage paths. Production still claims before factory creation, uses Job-level
  staging, and commits inside the execution job; no single safe integration point
  proves writer/process-tree exit, attempt fencing, and finalize ownership. B3–B7
  therefore remain open; v2 stays fail-closed. F2/F3 shared work and integrated G
  remain incomplete. This is not a Windows-only development block.
- Fresh Linux evidence: `cargo test -p xarchive-storage --lib` PASS (122);
  `cargo test -p xarchive-workflow --all-targets -- --test-threads=1` PASS (40);
  `cargo test -p xarchive-desktop --lib` PASS (289); `cargo fmt --all --
  --check`, `node scripts/docs-audit.mjs` and `git diff --check` PASS. The
  Workflow cross-process suite initially failed when run concurrently with other
  Cargo tests (5 failures), then passed serially. Full workspace regression was
  not run: the bounded change touched Storage staging and documentation, while
  the affected Storage, Workflow and Desktop module suites passed.
- The requested goal is not complete: C1 production lifecycle/B4–B7, D1, F2/F3
  shared work and integrated G remain open. Their shared work is not classified as
  Windows-blocked. Windows-specific adapter/NTFS, native process, WebView2/GUI,
  packaging and fresh-artifact checks remain `NOT_RUN` (and integrated cases with
  unmet shared prerequisites remain `BLOCKED/IMPLEMENTATION_NOT_READY`) with
  consolidated manual steps in the Windows queue. Windows validation history is
  unchanged because no Windows result was executed.

## Repository & Documentation Refactoring — 2026-10-11 (shared docs batch; no Windows handoff)

- Branch: `cross-platform/automatic-pairing-reconcile-20261002`; starting HEAD:
  `166837426366ebc9a84afeb306a49140d124bd35`; working tree was clean before this
  documentation batch. Current owner: Cross-platform Owner. This is not a formal
  Windows handoff; no Windows implementation or validation is claimed.
- Updated the Documentation Gate plan, corrected repository-map executor and
  validation-history routes, and retained the old Windows validation archive and
  WDIO handoff paths because they contain unique evidence or active queue
  references. Physical archive movement and queue/history splitting remain
  `NEEDS_REVIEW` pending complete revision/Queue-ID/inbound-reference reconciliation.
- No source code or public API changed in this documentation batch. The executor
  submodule split is already present at current HEAD; any further code split is
  outside scope and requires a separate review/validation batch.
- Follow-up archive work: moved the historical bodies of `testing-strategy.md`
  and `non-windows-completion.md` under `docs/development/archive/`; retained
  their historical prose/evidence and adjusted only relative Markdown links for
  the new directory depth. Kept short compatibility entries at both old paths.
  Other current handoff/queue/Windows evidence files remain unmoved.
- Current follow-up gates are recorded in
  `docs/development/documentation-governance-plan.md`: queue/history and
  handoff/status splitting, WDIO migration, legacy Windows evidence migration,
  release-plan disposition and additional source splitting remain
  `NEEDS_REVIEW`. No Windows validation was run or handed off.
- Validation: `node scripts/docs-audit.mjs` PASS; `node --test
  scripts/docs-audit.test.mjs` 16/16 PASS; tracked Markdown relative-link scan,
  executor-map path check and `git diff --check` PASS. Windows validation is
  `NOT_RUN` and is not needed to claim these documentation-only checks.

## Current state — 2026-10-11 (shared; F1 partial, no Windows handoff)

- Branch `cross-platform/automatic-pairing-reconcile-20261002`, HEAD
  `035278e296797564d84c5dc8ff012568f556d2ff`, with uncommitted F1 changes in
  `desktop/src-tauri/src/commands.rs`, `desktop/src-tauri/src/lib.rs`,
  `desktop/src/main.jsx`, `desktop/src/pages/settings-page.jsx`, and their two
  Desktop Node test files, plus the Plan, queue and this handoff. No source CSS
  change remains. Current owner is Cross-platform Owner. This is not a formal
  Windows handoff and no Windows implementation or validation is claimed.
- Committed in this batch: `41f11a5` documentation gate reconciliation,
  `4f07069` shared `ExecutionSession` contract, `ebeaaf8` workspace clippy gate.
  Five commits ahead of `origin` before this continuation is committed and pushed.
  Older sections below that say
  "uncommitted" describe their own historical checkpoint, not the current tree.
- Implementation state: B1 admission/backpressure and B2 atomic
  state-plus-attempt claim are wired into the shared Desktop executor. B3's
  `ExecutionSession` component contract is implemented and proven on Linux with a
  real second OS process, but no production path constructs a session, so no
  Job/destination guard is held across claim, writer shutdown, publication or DB
  finalization. B4–B7 are `PLANNED`. v2 startup recovery and D1 stay disabled;
  v2 remains fail-closed. F1 has an uncommitted typed preference/persistence/UI
  slice; WebView application and token audit remain open. See Plan §13.
- **Windows adapter is not a shared-development blocker.** The absent NTFS
  coordination adapter blocks only (1) enabling the new coordinated lifecycle on
  Windows and (2) Windows/NTFS platform acceptance. It does not block shared
  implementation or Linux verification, so shared B3–B7 work continues on Linux
  and no `WINDOWS_BLOCKING` is declared. The shared batches must not omit the
  session behind a platform `cfg`, must not substitute a no-op coordinator, and
  must not make the existing supported download path fail on Windows.
- C1 destination remains workspace-relative `Tweets/<tweet_id>`; lock-root
  identity must derive from that archive workspace, not an independently guessed
  DB path. Do not enable the production path until attempt staging, child-writer
  shutdown, publication and durable writes are fenced. B3 production wiring,
  B4–B7, C1.4, v2 startup recovery and D1 remain open.
- This continuation verification: Desktop `output_settings_tests` 5/5 PASS;
  full Desktop Node suite 221/221 PASS; full Desktop Rust library suite 288/288
  PASS; Desktop all-target Clippy with `-D warnings`, `cargo fmt --all --
  --check`, `git diff --check`, Vite production build and docs audit PASS. Vite
  emitted the existing mixed static/dynamic Tauri API import warning. Full
  workspace regression was not run. Windows validation is `NOT_RUN`; manual
  steps and exact deferral reasons are in `docs/validation/windows-queue.md`.

## P1 two-phase authorization — 2026-10-11 (shared; uncommitted)

- Branch `cross-platform/automatic-pairing-reconcile-20261002`, source
  `ebeaaf8e85679f24169b7be393e1f24df23b49a1`. This batch is uncommitted and not
  pushed. Current owner is Cross-platform Owner. This is not a formal Windows
  handoff and no Windows validation is claimed.
- Changed shared modules: `crates/xarchive-workflow/src/execution.rs` (new
  `ExecutionReservation`, `ClaimOutcome`, `SessionError::ClaimLost`/
  `ClaimRejected`/`is_reschedulable`, destination-bound session),
  `crates/xarchive-workflow/src/lib.rs` (re-exports and crate docs),
  `crates/xarchive-workflow/src/bin/lock_probe.rs` (claims through the two-phase
  entry point), and `crates/xarchive-workflow/tests/execution_session.rs`
  (`claim_session` helper). No Desktop, Storage, Sidecar or shared-UI file
  changed, and no other shared API was altered.
- Why `ExecutionSession::begin` was removed rather than extended: it accepted an
  `AttemptIdentity` the caller had already produced, so a caller could claim
  first and lock second. That ordering increments the attempt and only then
  discovers a peer owns the job, leaving the attempt advanced with no writer
  ever serialized. Expressing the ordering as a callback makes it impossible to
  invert, which a parameter cannot do.
- What this does and does not establish: the shared contract now enforces
  lock-then-claim and binds a session to the attempt the claim returned and to
  its final destination. No production path constructs a session yet, so no
  Job/destination guard is held across claim, writer shutdown, publication or DB
  finalization. B4–B7, v2 startup recovery and D1 remain open and v2 stays
  fail-closed.
- Open design question recorded for P2: the executor currently claims in the
  caller and then sends work to the runner, so B3's runner-owned claim is not
  yet where the Plan places it. P2 must settle that ownership rather than add a
  second lock layer.
- Verification: `cargo fmt --all -- --check` PASS; `cargo test -p
  xarchive-workflow --features __lock_probe` 22 lib + 11 coordination + 5
  execution-session + 2 no-replace PASS; `cargo clippy -p xarchive-workflow
  --features __lock_probe --all-targets` clean; `cargo check -p
  xarchive-workflow --target x86_64-pc-windows-msvc --all-targets` clean with and
  without `__lock_probe`; `cargo test --workspace --no-fail-fast` 26/26 binaries
  ok, 0 failed. Mutation checks: dropping the destination scope and accepting a
  foreign-job identity each fail the suite; inverting the ordering was rejected
  by the borrow checker.
- Windows work required: unchanged — implement the NTFS coordination adapter
  against the same `Coordinator` port, then validate native session behaviour on
  a fresh artifact bound to the formal handoff SHA. Do not infer NTFS behaviour
  from the Unix `flock` evidence.

## Release clippy gate cleared — 2026-10-11 (shared; historical checkpoint)

- Branch `cross-platform/automatic-pairing-reconcile-20261002`, source
  `4f070691af3d8bf810fe613cd7652714709470f6` (B3 shared execution-session
  contract). This lint batch was uncommitted at that checkpoint and is now
  committed as `ebeaaf8`. Current owner is Cross-platform Owner; this is not a
  formal Windows handoff.
- `.github/workflows/pre-release.yml` runs
  `cargo clippy --workspace --all-targets -- -D warnings`, so any workspace
  warning failed the release pipeline. There were 4 in `xarchive-desktop` and 6
  in `xarchive-storage`; that command now exits 0.
- Changed shared modules: `desktop/src-tauri/src/transport.rs` (removed a
  redundant self-binding), `desktop/src-tauri/src/websocket_transport.rs`
  (removed a same-type `CloseFrame` conversion and scoped one lint),
  `desktop/src-tauri/src/archive.rs` (scoped lint plus docs),
  `crates/xarchive-storage/src/archive_recovery.rs` (two assertions converted
  to `assert!` with invariant messages), and
  `crates/xarchive-storage/src/database/jobs.rs` (scoped lint plus docs). No
  shared API, signature or behavior changed.
- Deliberately not done: the four `too_many_arguments` warnings are scoped with
  `#[allow]` and a comment, not fixed. The fix is to bundle parameters into a
  struct, which changes shared Storage/Desktop signatures that are part of the
  persistence and transport contracts. That needs its own reviewed batch rather
  than an unrelated refactor hidden in a lint cleanup.
- Verification: `cargo clippy --workspace --all-targets -- -D warnings` exit 0;
  `cargo fmt --all -- --check` PASS; `cargo test --workspace --no-fail-fast`
  26/26 binaries ok, 0 failed; Storage claim tests 10/10 and Desktop WebSocket
  tests 13/13 re-run after the edits. Windows/NTFS remains `NOT_RUN`.
- This clears the lint gate only. It is not Plan progress: B3 production
  wiring, B4–B7, v2 startup recovery and D1 remain open and v2 stays
  fail-closed.

## Current GitHub progress — 2026-10-11 (shared commits; no Windows handoff)

- Branch: `cross-platform/automatic-pairing-reconcile-20261002`. E3 downloader
  actual-spawn acceptance: `d846ef9`; N1 runner admission and N2 atomic
  state-plus-attempt claim: `6fc79a2`; initial documentation sync: `a8138ab`.
  These commits are pushed. Current owner remains Cross-platform Owner; this is
  not a formal Windows handoff and Windows implementation/validation is not
  claimed.
- Validation: formatting PASS; Download 50/50, Desktop 286/286, Sidecar
  downloader/protocol 30/30, runner saturation 1/1, Storage claim tests 2/2;
  docs audit and diff check PASS. Windows/NTFS remains `NOT_RUN`.
- Next: Cross-platform Owner continues shared B3–B7 lifecycle implementation;
  Windows coordination/NTFS adapters and native validation remain Windows Owner
  work and do not block shared Linux development.

- Documentation review continuation: corrected the Plan baseline and B1/B2/B7
  wording, synchronized the architecture summary, and clarified Windows adapter
  ownership and `NOT_RUN` status. Final `git diff --check` and docs audit passed;
  no production code changed.
- Current state after the later reconciliation below: that checkpoint's tree was
  clean at `41f11a504c92a20155ac8ebca1a98411c19491f6` plus a documentation-only
  note, and at that moment no `ExecutionSession` helper, Desktop
  `xarchive-workflow` dependency or `xarchive_workflow` executor import remained.
  That is no longer the current state: `4f07069` deliberately reintroduced the
  `ExecutionSession` contract in `xarchive-workflow` as a shared component. See
  the current-state section above.

## B3 shared execution-session contract — 2026-10-11 (shared; committed, historical checkpoint)

- Branch: `cross-platform/automatic-pairing-reconcile-20261002`; source
  `1e7f8c049dbc0f353b76f7babcb399c28bd99b54` (documentation gate
  reconciliation). This work was uncommitted at that checkpoint and is now
  committed as `4f07069`; it is not pushed. Current owner is Cross-platform
  Owner. This is not a formal Windows handoff and no Windows validation is
  claimed.
- Changed shared modules: `crates/xarchive-workflow/src/execution.rs` (new),
  `crates/xarchive-workflow/src/lib.rs` (module declaration and crate docs),
  `crates/xarchive-workflow/src/bin/lock_probe.rs` (new `session` mode plus
  per-item `cfg(unix)` gating), and
  `crates/xarchive-workflow/tests/execution_session.rs` (new). No Desktop,
  Storage, Sidecar or shared-UI file changed, and no shared API was altered.
- What this does and does not establish: `ExecutionSession` is the shared
  authorization token for one attempt, holding the claimed attempt identity and
  a guard over the Job and destination scopes acquired together, with
  `SessionError` separating `Contended` from `InvalidScope`, `Io` and
  `StaleAttempt`. It is generic over the `Coordinator` port, so the shared
  session still exists on Windows. No production path constructs a session yet,
  so no Job/destination guard is held across claim, writer shutdown,
  publication or DB finalization; B3 production wiring, B4–B7, v2 startup
  recovery and D1 remain open and v2 stays fail-closed.
- Windows work required: implement the NTFS coordination adapter against the
  same `Coordinator` port, then validate native session behaviour on a fresh
  artifact bound to the formal handoff SHA. Do not infer NTFS behaviour from the
  Unix `flock` evidence, and do not treat the Linux session tests as Windows
  acceptance.
- Validation required and known risks: the shared contract is fail-closed by
  construction (no adapter means no session means no authorized mutation), and
  the destination must be non-empty so distinct destinations cannot collapse
  onto one lock identity. Contention must remain reschedulable rather than
  becoming a persisted `FAILED`.
- Relevant tests: `cargo test -p xarchive-workflow --features __lock_probe`
  16 lib + 11 coordination + 5 execution-session + 2 no-replace PASS;
  `cargo test --workspace --no-fail-fast` 0 failed; formatting, docs audit and
  diff check PASS; `cargo clippy -p xarchive-workflow --features __lock_probe
  --all-targets` clean; `cargo check -p xarchive-workflow --target
  x86_64-pc-windows-msvc --all-targets` and the same with `--features
  __lock_probe` both clean. Pre-existing and out of scope:
  `cargo clippy -p xarchive-desktop --lib` reports 4 warnings at HEAD.
- Priority and deferred work: B3 production wiring follows, gated on resolving
  the final destination before the durable claim; GUI and packaging checks stay
  in the Windows queue.


## Documentation Gate — 2026-10-11 (passed)

- Status: `PASS` for documentation only. This gate confirms final review and
  mechanical validation of documentation; it does not mark B3–B7 as implemented
  or Windows/NTFS as verified.
- Checks passed:
  - `git --no-pager diff --check` PASS.
  - `node scripts/docs-audit.mjs` PASS:
    - dead relative links: 0
    - unlinked documents: 0
    - stale branch links: 0
    - skills without frontmatter: 0
    - release notes missing from index: 0
    - tracked markdown: 107
  - No production code changed.
- Documentation state: B1/B2 `IMPLEMENTED`; B3–B7 `PLANNED` and not started;
  v2 fail-closed; D1 gated.
- Recording caution: `docs/development/desktop-download-output-plan.md` header
  shows an earlier `bf050...` baseline; that header is corrected to
  `f5e049ef...` with an explicit note that this documentation batch is
  uncommitted. No helper or test from the earlier undocumented attempt was
  retained in code.

## Documentation Gate reconciliation — 2026-10-11 (residue removal; gate re-verified)

- Historical checkpoint note: this gate reconciliation predates the later
  committed shared two-phase `ExecutionSession` contract. It records that
  checkpoint only; the current P2 investigation retains the committed Workflow
  contract and removes incomplete Desktop wiring rather than reverting it.
- Found the committed gate record contradicted by the working tree: an
  undocumented `crates/xarchive-workflow/src/execution.rs` (`ExecutionSession`
  plus a `Noop`-coordinator unit test) remained untracked, with
  `pub mod execution;`, a `coordination`/`execution` re-export block in
  `crates/xarchive-workflow/src/lib.rs`, a new `xarchive-workflow` dependency in
  `desktop/src-tauri/Cargo.toml`, an unused
  `use xarchive_workflow::{AttemptIdentity, Coordinator, ExecutionSession};` in
  `desktop/src-tauri/src/executor.rs`, and a matching `Cargo.lock` entry. The
  unused import would have failed the release clippy gate
  (`cargo clippy --workspace --all-targets -- -D warnings`).
- Removed that residue rather than documenting it. An isolated
  `ExecutionSession` type with a `Noop` coordinator proves nothing about the
  shared lifecycle and would imply session ownership that production does not
  have; the gate record correctly states no helper was retained, so the tree was
  brought back to match the record. The tracked files were restored with
  `git checkout --` and the untracked file deleted; no other production file was
  touched. B3 remains `PLANNED` and the correct contract stays a shared
  `CROSS_PLATFORM_CHANGE_REQUIRED` change carrying Job/destination authorization
  across claim, writer shutdown, publication and DB finalization.
- Gate re-verified on the resulting tree, which is now clean at
  `41f11a504c92a20155ac8ebca1a98411c19491f6` plus this documentation note:
  `cargo fmt --all -- --check` PASS; `git diff --check` PASS;
  `node scripts/docs-audit.mjs` PASS (0 dead relative links, 0 unlinked
  documents, 0 stale branch links, 0 skills without frontmatter, 0 release
  notes missing from index); `cargo test -p xarchive-workflow --lib` 12/12;
  `cargo test -p xarchive-workflow --test coordination -- --test-threads=1`
  11/11; `cargo test -p xarchive-workflow --test no_replace` 2/2;
  `cargo test -p xarchive-desktop --lib` 286/286 including
  `saturated_runner_rejection_is_non_failing_and_reschedulable`; Storage
  attempt-scoped tests 14/14 and staging tests 6/6;
  `cargo clippy -p xarchive-workflow --all-targets` clean.
- Pre-existing, not introduced here: `cargo clippy -p xarchive-desktop --lib`
  reports 4 `useless_conversion`/`needless_borrow`-class warnings at HEAD. They
  are outside this documentation batch and are recorded as a separate finding,
  not fixed, because unrelated refactoring is prohibited. They do gate the
  release clippy job, so they need a dedicated small change.
- This closes the documentation gate only. B3–B7, v2 startup recovery and D1
  remain open; no Windows/NTFS validation or formal Windows handoff was
  performed. Current branch remains
  `cross-platform/automatic-pairing-reconcile-20261002`; current owner is
  Cross-platform Owner.

## Plan B3–B7 lifecycle continuation — 2026-10-11 (analysis; no production change)

- Inspected the current `execute_persisted_from_factory` and
  `execute_persisted_on_worker` paths, `run_runner`/`ProductionExecutionFactory`,
  `ArchiveExecutionJob`, `execute_archive_context`, Sidecar/aria2 orchestration,
  Storage attempt-staging/replay helpers, v2 PREPARED/finalize transactions, and
  startup recovery dispatch. Production Sidecar and archive completion still use
  Job-level staging; the archive completion request has no attempt identity, and
  `JobExecutionResult` returns only after the archive service call.
- Confirmed the in-process runner reservation is deliberately dropped after the
  runner interaction and before persisted terminal-state/archive completion.
  That reservation is a capacity counter, not a cross-process Job/destination
  guard. A current-attempt counter check cannot authorize publication while an
  older writer may still be alive.
- The existing Unix coordinator is intentionally unavailable on non-Unix
  targets. Wiring it directly into shared Desktop lifecycle would either leave
  Windows unprotected or make the shared path unavailable there. A correct B3
  session contract must carry Job/destination authorization across claim,
  factory-created execution, writer shutdown, archive publication and DB
  finalization; this is a shared architecture/contract change
  (`CROSS_PLATFORM_CHANGE_REQUIRED`). The Windows adapter remains Windows Owner
  implementation work and must implement that shared port rather than invent a
  separate contract.
- No production change was retained because an isolated Unix-only guard would
  imply safety without covering the shared production lifecycle. The attempted
  helper/test was removed. Existing checks rerun: workflow unit tests 12/12,
  Unix coordination integration tests 11/11, Desktop runner saturation test
  1/1, Storage attempt-staging isolation test 1/1, `cargo fmt --all -- --check`
  PASS, and `git diff --check` PASS. These establish existing component behavior,
  not B3–B7 integration acceptance.
- B3–B7 remain open; attempt staging/writer join, publication authorization,
  finalize/replay crash matrix and Desktop v2 startup integration are not
  implemented by this continuation. v2 remains fail-closed and D1 gated. No
  Windows/NTFS validation or formal Windows handoff was performed. Current branch
  remains `cross-platform/automatic-pairing-reconcile-20261002`, source
  `f5e049ef3ea21d3f4226245812a96642d4d3ae5b`; worktree has this uncommitted
  handoff note; current owner is Cross-platform Owner.

## C1-A implementation sequence — 2026-10-11 (shared work; docs sync complete)

> **Superseded status note:** this heading and the historical bullets below describe
> the earlier analysis checkpoint. The current documentation synchronization and
> next implementation gate are recorded in the dated section that follows.

- Historical checkpoint source: `bf050ccc5559d1b791bfe335413373fd4ad8b078`.
  The E3 and N1/N2 changes described below have since been committed separately;
  see the current GitHub progress sync section for exact revisions. This is not a
  formal Windows handoff.
- Re-traced production scheduling (`execute_persisted_from_factory` → bounded
  `run_job` runner → `ProductionExecutionFactory`), Storage claim/attempt/state
  methods, Sidecar `staging_dir`, and `ArchiveService::complete_sidecar_archive`.
  `Database::claim_archive_job` exists but has only a sequential Storage test and
  no production caller. It conditionally transitions state but does not increment
  the attempt. Production still increments attempt separately, writes lifecycle
  states, then sends to a capacity-one runner; queue-full errors reach generic
  failure persistence and may mark accepted Jobs `FAILED`.
- Attempt staging and no-replace helper APIs exist, but production Sidecar and
  archive metadata/commit paths still use Job-level staging. Archive completion
  has no attempt identity parameter. A current-attempt check before the call is
  not a publication fence: the attempt can change after the check while the old
  Sidecar/aria2 writer remains alive. No safe partial wiring was applied.
- C1-A is `IN_PROGRESS` as a shared implementation plan; the initial analysis
  batch changed no production code. The active Plan now sequences admission/
  backpressure before durable claim; atomic state+attempt claim; runner-owned
  immutable attempt session and coordinator guard; attempt staging for both
  download engines; confirmed process-tree exit; and attempt-authorized destination
  publication/finalization. Contention and capacity rejection must remain
  non-failing and reschedulable. Required behavior tests: one winner for competing
  claims, parallel distinct Jobs, serialized same destination, stale attempts
  denied publication and cleanup of newer files, cancellation waits for writer
  exit before releasing the guard, and saturation does not fail accepted Jobs.
- Linux/WSL2 x86_64 capability was detected; Unix coordination adapter suite
  `cargo test -p xarchive-workflow --test coordination -- --test-threads=1`
  passed 11/11. This proves adapter behavior only, not production lifecycle
  coordination. Windows implementation, Windows tests and NTFS acceptance remain
  `NOT_RUN`; v2 recovery and D1 remain disabled. Full regression was not run.
- At that checkpoint, Plan §5 recorded the ordered B0–B7 C1 batches. Its status
  wording has since been superseded: B0 is not complete until current shared WIP
  compiles and focused claim tests, diff check, docs audit, and final diff review
  are recorded.

## Documentation synchronization and N0 baseline — 2026-10-11 (historical)

- At this checkpoint the source HEAD was
  `bf050ccc5559d1b791bfe335413373fd4ad8b078` and the worktree was uncommitted.
  This checkpoint is superseded by the current GitHub progress sync below; it was
  not a formal Windows handoff.
- Documentation synchronization updated Plan §2/§5/continuation, the architecture
  transaction/workflow description, and this status record to distinguish the
  legacy `claim_archive_job` from the WIP `claim_archive_attempt`. The latter
  atomically advances attempt/state and records an event, but does not establish
  production admission or full lifecycle ownership. E3 current status is retained;
  older statements that E persistence/argv wiring were absent are historical.
- Source inspection still finds `JobPersistence` lacking the attempt methods that
  appear in its implementations, and `executor.rs` requires repair of method
  placement. Claim fixtures also require a current-source check. Therefore N0 is
  `IN_PROGRESS`, not `COMPLETED` or `VERIFIED`; no business-code implementation or
  tests were run in this documentation phase.
- Documentation gate: Plan and architecture now describe the observed WIP and
  keep v2 fail-closed; Windows queue remains a separate owner/evidence surface.
  The documentation diff was reviewed, `git diff --check` passed, and
  `node scripts/docs-audit.mjs` passed before business-code modification began.

## N0 baseline repair — 2026-10-11 (current; shared WIP)

- Repaired `JobPersistence` declarations and implementations for in-memory,
  storage-backed, and commit-boundary test adapters; removed nested function
  declarations from `StorageJobPersistence::attempt_is_current`.
- Corrected the PREPARED claim fixture to match the journal attempt identity.
- Verified on the current uncommitted tree: `cargo fmt --all -- --check`,
  `cargo check -p xarchive-desktop --lib`, two focused Storage claim tests,
  Desktop stale-attempt fencing regression, `git diff --check`, and
  `node scripts/docs-audit.mjs` all pass.
- N0 is verified only for this bounded compile/fixture slice. N1 admission and
  rescheduling plus C1 production ownership, staging, writer exit, publication,
  replay and finalize remain open. v2 remains fail-closed; D1 remains gated.
- Branch and source base remain `cross-platform/automatic-pairing-reconcile-20261002`
  and `bf050ccc5559d1b791bfe335413373fd4ad8b078`; worktree remains uncommitted.
  This is not a formal Windows handoff. Windows implementation and acceptance
  remain assigned to the Windows Platform Owner and are not claimed as run.

## N1 admission and backpressure — 2026-10-11 (committed shared change)

- Fixed the confirmed `CROSS_PLATFORM_CHANGE_REQUIRED` scheduling defect
  (`CROSS_PLATFORM_CHANGE_REQUIRED` in `platform-handoff-history.md`): a
  saturated single-active runner previously marked an accepted Job `FAILED` with
  `EXECUTOR_WORKER_FAILED: queue is full` after it had already been advanced to
  `DOWNLOADING`.
- `JobExecutorHandle` now carries a `runner_in_flight` counter mirroring the
  runner channel capacity, with `runner_try_admit`/`runner_release` and a
  `RunnerReservation` RAII guard. Both `execute_persisted_from_factory` and
  `execute_persisted_on_worker` reserve a runner slot before `begin_attempt`, so
  a `QueueFull` rejection leaves the Job queued/reschedulable, increments no
  attempt, and writes no `FAILED`. The reservation is released right after the
  runner interaction so download and finalize still overlap.
- Regression `saturated_runner_rejection_is_non_failing_and_reschedulable`
  proves: rejection is non-destructive (state stays QUEUED, attempt stays 0) and
  the Job is admitted and runs once the blocker releases the slot.
- Verification before commit: `cargo fmt --all -- --check`
  PASS; `cargo test -p xarchive-desktop --lib` 286/286 PASS (includes the new
  test); focused Storage claim tests 2/2 PASS; `git diff --check` PASS.
- At the time of this entry, this closed the B1 runner-admission core only. B2 typed claim-loss/contention
  outcomes, B3 runner-owned session, and B4–B7 attempt staging/writer fencing,
  fenced publication/finalize, shared replay and the crash matrix remain open.
  Production v2 stays fail-closed; D1 stays gated. Windows implementation and
  NTFS/native-process acceptance remain `NOT_RUN`/`BLOCKED` and are not claimed.

## N2 atomic state-plus-attempt claim — 2026-10-11 (committed shared change)

- Rewired `execute_persisted_from_factory` and `execute_persisted_on_worker` so
  the initial running transition is acquired through the atomic
  `JobPersistence::claim_attempt` (→ `Database::claim_archive_attempt`) rather
  than a separate `begin_attempt` plus an unfenced first state write. The claim
  binds expected state+attempt, increments the attempt with checked arithmetic,
  and writes the first running state plus its event in one transaction; a losing
  claimant returns the winner's snapshot with no side effects. A Job already in
  its running state (resume) still uses `begin_attempt` for an attempt identity.
- Behavior-preserving: final state/event sequence unchanged, confirmed by the
  unchanged 286-test Desktop suite. PREPARED/COMMITTED routing to recovery stays
  fail-closed.
- Verification before commit: `cargo fmt --all -- --check` clean;
  `cargo check -p xarchive-desktop --lib` PASS; `cargo test -p xarchive-desktop
  --lib` 286/286 PASS; `git diff --check` PASS.
- At the time of this entry, this closed the B2 production claim wiring. B3 runner-owned session, B4 attempt
  staging/writer fencing, B5 fenced publication/finalize, B6 shared replay and
  B7 Desktop recovery integration remain open. Windows items remain
  `NOT_RUN`/`BLOCKED` and are not claimed.

## Plan non-Windows continuation — 2026-10-11 (historical checkpoint; superseded below)

- Follow-up implementation result: audited the production dispatch entry points.
  `submit_and_schedule_persisted` still marks an invalid persistence path as
  `EXECUTOR_SCHEDULE_FAILED`/FAILED because detached orchestration cannot retry
  it, while bounded `QueueFull` is handled earlier by `submit_persisted` and
  remains non-failing. Regression tests for invalid-database scheduling and
  background execution failure pass. This does not establish saturated-runner
  rescheduling or close B1; atomic claim and the B2–B7 production lifecycle remain
  open.
- Historical source HEAD before this documentation update:
  `bf050ccc5559d1b791bfe335413373fd4ad8b078`. Current implementation commits and
  handoff status are recorded in the GitHub progress sync section below.
- Capability observed: Linux x86_64 under WSL2; Rust/Cargo 1.98.0, Python 3.14.4,
  Node 26.7.0. No native Windows/NTFS artifact or Windows GUI evidence is bound
  to this tree.
- Existing current-tree results recorded before this continuation: Workflow
  coordination 11/11, Storage 117/117, Desktop 285/285 and Sidecar downloader/
  protocol 30/30 PASS. They establish Linux module/adapter behavior only and
  were not all rerun in this continuation.
- No C1.4 production gate was closed. The v2 archive service and startup
  fail-closed guards remain in force; D1 output switches remain non-operative.
  Next batch C1-A is production coordination and attempt/writer fencing; later C1
  batches cover PREPARED replay/no-replace commit, atomic finalization, COMMITTED
  verification and process-restart matrix. D1, F1–F3 and integrated G are also
  shared work; none is reclassified as a Windows blocker. F3 implementation is
  planned against the confirmed contract in Plan §11 (separate records, optional
  ZIP/7z import, preview, idempotent merge and conflict rejection); no format or
  behavior beyond that scope is implied.
- Windows execution is `NOT_RUN` because this host is WSL2/Linux and no exact
  formal handoff revision or fresh Windows artifact exists. Windows Owner must
  use the consolidated manual checklist in `docs/validation/windows-queue.md`
  only after shared implementation is committed and formally handed off.
- Full workspace regression was not run; targeted Storage/Desktop/Workflow and
  Sidecar suites were selected for the inspected recovery/coordination and
  downloader-acceptance scope. This is not a final G integration result.
- Revalidated in this historical continuation:
  `cargo test -p xarchive-download --lib -- --test-threads=1` 50/50 PASS;
  Sidecar downloader/protocol pytest 30/30 PASS; `cargo fmt --all -- --check`,
  `git diff --check`, and `node scripts/docs-audit.mjs` PASS. An initial
  parallel Cargo invocation produced complete 50/50 output but terminal
  integration returned a nonzero wrapper status; the deterministic serial run
  above is the product result. No F1/F2 product code was retained in this
  continuation; the incomplete exploratory prototype was removed before closeout.
- F1/F2 remain `PLANNED`; F3's contract is confirmed but implementation remains
  `PLANNED`. The
  Plan progress table now distinguishes these streams and marks integrated G
  `IN_PROGRESS`; no claim is made that all non-Windows Plan work is complete.

## Plan E3 shared acceptance continuation — 2026-10-11 (Linux verified; not Windows handoff)

- Current owner: Cross-platform Owner. Branch:
  `cross-platform/automatic-pairing-reconcile-20261002`; E3 implementation commit
  `d846ef9`. Its initial source base was
  `bf050ccc5559d1b791bfe335413373fd4ad8b078`. This is not a formal Windows
  handoff.
- E3 Linux actual-spawn evidence:
  - `cargo test -p xarchive-download --lib`: 50/50 PASS. A readiness-capable
    local JSON-RPC server and fake executable exercise `Aria2Supervisor::spawn`.
    Captured child argv proves application options precede the task pair,
    `--conf-path` is last, and the RPC secret is absent from argv and the path;
    the secret config is mode 0600 and is removed on shutdown.
  - From `/home/shiraishi/VSCode Workspace/Tw2Tg/sidecar`,
    `/home/shiraishi/VSCode Workspace/Tw2Tg/.venv/bin/python -m pytest
    tests/test_downloader_args.py tests/test_protocol_v2.py -q`: 30/30 PASS.
    The added test exercises `DownloadRunner.run` through the actual
    `_run_process`/`subprocess.Popen` route, captures argv boundaries including
    Unicode, spaces and shell-like characters, and checks application staging
    options follow task arguments.
  - Formatting, diff check and documentation audit passed in this batch.
- The first full Download crate run exposed a race with the existing test that
  snapshots the process-wide temp directory. The new test now takes that test
  module's shared lock; a subsequent clean serial run passed.
  `cargo test -p xarchive-desktop --lib` also passed 285/285 and the focused
  `cargo test -p xarchive-desktop --lib e3_ -- --nocapture` passed 4/4 on this
  source.
- gallery-dl user arguments remain rejected by the empty reviewed allowlist.
  The runner fixture proves argv transport only, not an enabled production option.
- This closes only the previously missing E3 Linux spawn gates. The overall
  non-Windows Plan remains open: C1.4 production recovery/restart matrix, D1
  (gated on C1), F1–F3, and integrated G verification are unfinished. See the
  Plan for the complete shared backlog.
- Windows checks remain `NOT_RUN` / `BLOCKED`: this host is WSL2/Linux and has no
  bound formal Windows working tree, fresh artifact or NTFS target. Windows
  Owner execution must follow formal Git handoff and the manual steps in
  `docs/validation/windows-queue.md`.

## Plan E3 shared implementation continuation — 2026-10-10 (current; WIP, not Windows handoff)

- Current owner: Cross-platform Owner. Branch:
  `cross-platform/automatic-pairing-reconcile-20261002`; base HEAD
  `083b3974bebf6475ba97c289c5848a89c5a9bf05`, with uncommitted E3 acceptance
  tests and documentation. This remains shared WIP, not a Windows handoff.
- E2 has both-engine argument plumbing: decoded snapshot arrays reach the
  gallery-dl download command and aria2 supervisor argv; trusted Sidecar
  `executable_args` remain separate. E3 now writes v3 task/batch snapshots, but
  gallery-dl user arguments remain disabled because its reviewed allowlist is
  empty.
- E3 implementation has advanced: Desktop JSON-array settings UI and
  validated persistence exist; one-off and batch submissions write v3 snapshots;
  v3 validation checks policy/engine arguments/tool identity; batch children
  inherit the persisted batch snapshot; production checks selected executable
  compatibility before downloader execution. Browser transport now receives
  the selected executable identity from Desktop runtime, using the same default
  gallery-dl path as Sidecar worker args. `Aria2SupervisorConfig::Debug` reports
  only argument count. No execution-spec export API was found.
- Recommended contract: Desktop Download Config is the settings authority for
  one-off, Extension-originated and batch jobs. Browser requests remain metadata
  only. Rust validates settings and captures immutable task/batch snapshots;
  retries, resume and active-job reuse never resample global settings. Changes to
  shared snapshot/schema or execution semantics remain
  `CROSS_PLATFORM_CHANGE_REQUIRED`.
- This continuation wires Browser transport to the selected Desktop tool identity,
  shares the default gallery-dl executable resolution with Sidecar worker args,
  avoids probing tool identity when the selected argument array is empty, and
  fixes WebSocket worker reclamation so completed request threads are removed.
- Earlier targeted/shared validation on the base source: Desktop library 284/284;
  WebSocket 13/13; Download 48/48; Storage 117/117; Sidecar 67/67; Desktop Node
  220/220; all-targets check, fmt, diff-check and docs audit PASS. This continuation
  adds argv redaction of task-snapshot values from direct-download diagnostics.
  The initial probe-marker test expectation was corrected. Linux verification
  on this WIP: Download supervisor 10/10; Desktop E3 targeted
  tests 4/4; Sidecar argument/protocol tests 29/29; `cargo fmt --all -- --check`
  and `git diff --check` PASS. The Sidecar diagnostic test exposed and now covers
  task-argv echo redaction. These checks do not establish real aria2 supervisor
  spawn argv ordering or full DownloadRunner spawn acceptance: the attempted
  aria2 fixture reconstructed argv rather than exercising production spawn and
  was removed. E3 shared acceptance remains open; full workspace integration was
  not run.
- Windows-native checks remain `NOT_RUN`. A formal Windows handoff requires the
  exact pushed source revision after shared acceptance gates pass.

### 2026-10-14 test round — runner + CLI avalanche evidence

- **Runner 测试组** (`crates/xarchive-workflow`, `--locked`):
  - `--lib`: 35 passed, 0 failed.
  - `execution_session`: 5 passed.
  - `coordination`: 11 passed.
  - `linux_containment`: 1 passed + 1 ignored (delegated cgroup skipped; not a failure).
  - `no_replace`: 2 passed.
  - Subtotal: 54 passed, 0 failed, 1 ignored.
- **CLI 雪崩测试组** (CLI / multi-process / recovery / transfer / protocol support):
  - `xarchive-download`: lib 52 passed + 0 failed; `transfer_driver` 7 passed; `linux_contained` 3 ignored (cgroup delegation).
  - `xarchive-native-host`: lib 10 passed + `main` 1 passed + `bootstrap_process` 1 passed.
  - `xarchive-storage --lib`: 142 passed, 0 failed.
  - `xarchive-core --lib`: 44 passed, 0 failed.
  - `xarchive-protocol --lib`: 31 passed, 0 failed.
  - Subtotal: 341 passed, 0 failed, 4 ignored.
- **Workspace measurement**: 395 passed, 0 failed, 5 ignored; no blocking test.
- **`cargo fmt --all -- --check`**: PASS.
- **`git diff --check`**: PASS (clean tree; HEAD is `ea02b6b`).
- **`node scripts/docs-audit.mjs`**: PASS.
- **Session-boundary order fix (恢复/攀升顺序) confirmed in HEAD**: `ExecutionReservation::claim` drops the guard and returns `ClaimLost`/`ClaimRejected` before binding a session; only a winning claim binds the session, and the session retains the guard through drain. `execute_archive_context` shuts down the Sidecar after a successful download and again on a download error, surfacing `ARCHIVE_WRITER_DRAIN_FAILED`; no production call site was switched.
- **`Istanbul` 提交内容**: not present in this tree/branch — no `Istanbul` marker and no submission patch. The prior two fixes (`047568e` drain-Sidecar-before-archive-completion; `32f932c` own-runner-admission-tokens) are already in HEAD and exercised by the tests above.
- **Next**: P1 runner-owned seam (see `desktop-download-output-plan.md` `### Remaining implementation and acceptance gates`).
### E3 remaining acceptance sequence

1. Still required: implement a controlled readiness-capable fake aria2 server
   and test `Aria2Supervisor::spawn` end-to-end (including secret-file path last
   and RPC secret absent); exercise gallery-dl through DownloadRunner's actual
   spawn path; then run affected suites. Current Linux targeted results do not
   close these gates.
2. Retain the empty gallery-dl user-argument allowlist until a separate reviewed
   policy change; do not infer gallery-dl option support from argv plumbing tests.
3. After successful Linux checks, commit and formally hand off the exact Git
   revision for Windows-owned Named Pipe and packaged-artifact checks.

Current WIP is not a formal handoff. Windows E checks are `BLOCKED` in this
session (`WINDOWS_ENVIRONMENT_UNAVAILABLE`); manual steps are in
`docs/validation/windows-queue.md`. No Windows result is claimed.

---

## Plan C1 non-Windows continuation — 2026-10-10 (current; WIP, not Windows handoff)

Current owner: Cross-platform Owner. Branch:
`cross-platform/automatic-pairing-reconcile-20261002`; source HEAD before this
batch `af71c69793301370d92a9ac62e0c4a1420ac47c0`. This batch is a WIP continuation
closing the remaining P2 lifecycle gates (explicit attempt overflow failure,
PREPARED journals blocking new attempts, atomic Job claim); it is not a Windows
handoff. The batch includes
shared changes in `crates/xarchive-workflow/src/coordination/unix.rs`,
`crates/xarchive-workflow/src/coordination.rs` and
`crates/xarchive-workflow/tests/coordination.rs` (process-shared local lock
- Resulting commit: `af71c69793301370d92a9ac62e0c4a1420ac47c0` (current HEAD; WIP,
  shared batch, not a Windows handoff).
- Surface state: branch `cross-platform/automatic-pairing-reconcile-20261002`; HEAD `af71c69793301370d92a9ac62e0c4a1420ac47c0`; working tree clean after this sync; remote head unchanged. This is a GitHub progress sync only, not a Windows handoff.

### Batch contents

- `crates/xarchive-workflow/src/coordination/unix.rs` and `crates/xarchive-workflow/src/coordination.rs` (process-shared local lock registry so same-process coordinator instances contend; `flock` adapter; containment and fork-residual fallbacks; `flock` error classification: only kernel `EAGAIN` is `Contended`; permission/I/O errors map to I/O).
- `crates/xarchive-workflow/tests/coordination.rs` and `crates/xarchive-workflow/src/coordination/unix.rs` (acceptance tests, including lock lifecycle, partial and failed multi-lock cleanup, fork-residual repulsion and destination exclusivity).
- `crates/xarchive-storage/src/file_store.rs` and `crates/xarchive-workflow/src/...` (attempt-scoped file staging, replay tied to immutable `RenameEdge` and `ArchiveRenamePlan` facts, regular-file/reparse checks, size/SHA-256 verification for pending and already-completed rename edges, and propagation of permission/I/O errors rather than treating them as missing paths).
- `crates/xarchive-storage/src/archive_recovery.rs`, `crates/xarchive-storage/src/database/jobs.rs` and `crates/xarchive-storage/src/lib.rs` (cancellation/PREPARED arbitration and atomic terminal-state attempt fencing).
- `desktop/src-tauri/src/executor.rs` (`JobPersistence` cancellation ports and `cancel_persisted` arbitration).
- `crates/xarchive-download/src/supervisor.rs`, `desktop/src-tauri/src/archive.rs`, `desktop/src-tauri/src/production.rs` and `desktop/src-tauri/src/executor.rs` (Plan E2 both-engine wiring: the decoded `downloader_arguments` snapshot flows from `ProductionExecutionFactory::create` into `ArchiveExecutionContext.with_downloader_arguments` and survives every error-recovery context rebuild; the gallery-dl path forwards `snapshot.gallery_dl` as the `SidecarV2Command::download` `user_args`; the aria2 path threads `snapshot.aria2` through `transfer_with_one_refresh` → `transfer_once` → `aria2_config` → `Aria2SupervisorConfig::with_user_args`, appended after the application-owned options in `command_args()`; the internal worker `executable_args` stays separate from user args).
- `docs/development/desktop-download-output-plan.md`, `docs/status/platform-handoff.md`, `docs/validation/windows-queue.md` and this file (state and handoff documentation).
registry so same-process coordinator instances contend),
`crates/xarchive-storage/src/file_store.rs` (`create_attempt_file` NOFOLLOW
creation tests), `crates/xarchive-storage/src/archive_recovery.rs` plus
`crates/xarchive-storage/src/database/jobs.rs` and `crates/xarchive-storage/src/lib.rs`
(cancellation/PREPARED arbitration and atomic terminal-state attempt fencing),
`desktop/src-tauri/src/executor.rs` (`JobPersistence` cancellation ports and
`cancel_persisted` arbitration), plus architecture, plan, and Windows queue/manual
validation documentation. No Windows result is claimed.

- Confirmed non-windows order (Documentation Gate first, then implementation):
  Documentation Synchronization → coordination acceptance (Plan P1) →
  attempt/writer lifecycle and cancellation/PREPARED arbitration (P2/P3) →
  prepare/finalize contract and unified commit/replay workflow (P4/P5) → service
  crash/restart matrix (P6) → Desktop production wiring (P7) → final status and
  handoff update. `PLANNED`/`IN_PROGRESS`/`COMPLETED`/`VERIFIED` stay distinct;
  D0 → C1 → D1 ordering is preserved and D1 stays gated. P2 is `IN_PROGRESS`:
  its cancellation/PREPARED linearization boundary is implemented and
  targeted-tested; `begin_archive_attempt` now rejects COMPLETE/CANCELLED inside
  its transaction and its regression test verifies `attempt_count` is unchanged.
  Conditional attempt-fenced state writes are wired into both production attempt
  paths (`execute_persisted_on_worker` and `execute_persisted_from_factory`)
  through the new `JobPersistence::persist_state_for_attempt` port, backed by the
  existing atomic `Database::persist_state_if_attempt`, with a stale-attempt
  regression test. Full attempt-ownership/file-writer fencing remains open.
- Current P1 adapter result: `cargo test -p xarchive-workflow --test
  coordination` passed 11/11 on 2026-10-11. The tests cover guard drop and
  explicit release, partial-group rollback and fork/exec descriptor residue in
  addition to contention/crash/destination cases. This closes that adapter-test
  gap only; it does not close production Job/destination lifecycle wiring.
- Production v2 stays fail-closed until that sequence passes:
  `recover_internal_rename_v2` still returns the fail-closed error, the service
  failpoint parameter is unused, Desktop startup still returns
  `ARCHIVE_RECOVERY_V2_NOT_READY`, and no production lifecycle holds the
  coordinator guard across the download path.
- Verification results observed for this continuation are recorded in the final
  batch section below; counts in superseded sections are historical checkpoints,
  not current acceptance.
- Windows native coordinator, NTFS no-replace, packaging, GUI and artifact-bound
  checks remain `NOT_RUN`/`BLOCKED` (Windows Owner), tracked in
  `docs/validation/windows-queue.md`; they do not block this shared batch.

## Cancellation/PREPARED arbitration and terminal attempt fencing — 2026-10-10 (WIP progress sync)

This section records the batch prepared for GitHub progress sync. It is not a
formal Windows handoff or a Windows result.
- Batch verification: `cargo fmt --all -- --check` PASS; `git diff --check` PASS; docs audit PASS; `cargo test -p xarchive-storage --lib` 114/114 PASS; `cargo test -p xarchive-desktop --lib` 271/271 PASS; `cargo test -p xarchive-workflow --test coordination` 11/11 PASS. Targeted Clippy on `xarchive-workflow --all-targets`, `xarchive-storage --lib` and `xarchive-desktop --lib` produced no warning pointing at files changed in this batch. `xarchive-storage` still reports two pre-existing `too_many_arguments` lints in `database/jobs.rs:183`/`:204`.

### Production boundary — still open

Normal v2 prepare/commit production flow, service-level restart/replay and crash/failpoint matrix, durable cancellation fencing, and Desktop lifecycle / production coordinator wiring remain incomplete. Production v2 stays fail-closed: `recover_internal_rename_v2` returns the fail-closed error, the service failpoint parameter is unused, Desktop startup still returns `ARCHIVE_RECOVERY_V2_NOT_READY`, and no production lifecycle holds the coordinator guard across the download path. D1 remains gated.

## Conditional attempt-fenced state writes — 2026-10-10 (WIP progress sync)

WIP shared batch; not a Windows handoff and not a Windows result. The batch adds `JobPersistence::persist_state_for_attempt(job_id, attempt, expected, next)` and routes the lifecycle state transitions of both production attempt paths (`execute_persisted_on_worker`, `execute_persisted_from_factory`) plus the terminal `DOWNLOADING → DOWNLOADED` write through it. A losing attempt stops writing states/events and returns the winner's snapshot. `StorageJobPersistence` implements the port over the pre-existing atomic `Database::persist_state_if_attempt`; the trait default always writes and serves only in-memory/stub persistence.

- Batch verification: `cargo fmt --all -- --check` PASS; `git diff --check` PASS; `cargo test -p xarchive-desktop --lib` 272/272 PASS (includes the new `stale_attempt_cannot_overwrite_a_state_written_by_a_newer_attempt` regression test). Targeted Clippy on `xarchive-desktop --lib --all-targets` reports no warning on `executor.rs`; the remaining `needless_question_mark` occurrences introduced during wiring were removed. Pre-existing lints elsewhere (`too_many_arguments` in `xarchive-storage/src/database/jobs.rs`, `useless_conversion` in `websocket_transport.rs`) are unchanged and were not touched.
- Still open: atomic Job claim in the production submit/schedule path, attempt-ownership file-writer fencing (P3), PREPARED replay, read-only COMMITTED verification, service failpoint/restart matrix, and Desktop lifecycle wiring. D1 remains gated.

### Windows status — blocked / NOT_RUN

Windows native coordinator, NTFS no-replace, packaging, GUI and artifact-bound checks remain `NOT_RUN`/`BLOCKED` (Windows Owner), tracked in `docs/validation/windows-queue.md`; they do not block this shared batch. Full manual verification steps for this batch are recorded in `docs/validation/windows-manual-steps.md`.

### Windows manual verification steps — 2026-10-10 (not executed here)

The following Windows manual steps are recorded; none is claimed as executed or PASS:

**W1. Advisory lock compatibility.** Confirm the shared advisory-locking primitive used on Windows is equivalent to the C1 Linux `flock`-based adapter: same reservation, same contention classification, same granted state, same release and same failure classification. Do not reuse the Linux `flock` file-description semantics as an equivalence claim on NTFS.

**W2. Path identity and reparse guards.** Provide a Windows `LockName` adapter with the same rejection rules as Linux: parent-directory escapes, absolute paths outside the staging root, path-length limits and null bytes. Confirm reparse points are rejected consistently with the Linux guard and that no lock path is overwritten by an existing reparse point.

**W3. Lock-file lifecycle and recovery.** Verify that a stale lock file can only be removed by an explicit independent cleanup action and that a new owner cannot open a reset lock file while an old owner still holds the logical reservation. Remove any path where a stale lock file can be silently reset by a second process.

**W4. No-replace move semantics.** Confirm the Windows native no-replace move primitive for staging-to-final and directory commits: destination-exists must be refused without overwrite, missing source must fail clearly, and unsupported platforms must fail closed. The Linux `renameat2(RENAME_NOREPLACE)` adapter result is evidence only for the Linux adapter, not for NTFS.

**W5. Production v2 gating.** Confirm the C1 production gate applies on Windows: `recover_internal_rename_v2` remains fail-closed, `complete_sidecar_archive_with_failpoint` does not change the outcome, and Desktop startup dispatch does not route `InternalRenameV2`. The Windows batch must not advance a job through v2 until the C1 non-Windows production gate is closed.

**W6. Fresh artifact provenance.** All Windows verification in this batch must use a fresh artifact whose provenance is recorded in the artifact manifest, including tool versions and dependency lock contents. Do not reuse results from the Linux build or a non-fresh checkout.

**W7. Repository and documentation cleanup before handoff.** Before the Windows native work and artifact-bound handoff, close the current state: commit or revert the tracks and docs, record source commit and uncommitted state in handoff/queue, and remove this batch from the active window until artifact provenance and the C1 production gate are closed.

**W8. Build and package parity.** Rebuild the Windows package from the same source revision, confirm identical dependency versions, confirm the build did not silently switch to an older dependency source, and record the build hash. If the manifest or package hash differs from the artifact record above, record the difference as a defect.

**W8. Coordination-adapter behavioral parity.** Use the Windows adapter in a controlled isolated directory. Create one `Job`, start one owner, then start a second owner and confirm the second owner is refused with the same contention classification and that the first owner still holds the reservation.

**W8. Restart and cancellation parity.** Allocate a fresh workspace, submit a job, interrupt it at a defined point, and confirm the Windows adapter releases the lock on actual process exit and does not leave a stale ownership state that blocks the next owner.

**W8. NTFS no-overwrite parity.** In a clean directory, stage two files, confirm a second attempt to move the same staging source to the same final destination is refused, then repeat with a different destination to confirm a legal move succeeds.

**W8. GitHub handoff.** Record branch, source commit, handoff commit, uncommitted-state status and current owner in handoff state. Do not claim ownership changes or handoff completion until artifact-bound evidence is produced.

**W9. Plan C1 non-Windows status and Windows handoff summary.** Record this batch as a GitHub progress sync; do not record it as a Windows handoff or as a finished C1. Windows items remain NOT_RUN/BLOCKED until manual artifacts are verified. No Windows PASS is claimed in this Linux session.

- Shared implementation: `ArchiveService::archive_commit_started` reports an
  advisory commit boundary (any v1 or v2 journal row);
  `ArchiveService::decide_archive_cancellation` re-checks both journal
  generations inside one `unchecked_transaction`, returns `CommitWins` with no
  write when a PREPARED/COMMITTED journal exists, `AlreadyDecided` for a
  terminal Job, and otherwise validates the transition and writes the cancelled
  state with its `JOB_STATE_CHANGED` event. `ArchiveCancellationDecision` is
  exported from `xarchive-storage`.
- Desktop: `JobPersistence` gained `archive_commit_started` and
  `persist_cancellation` with fail-open defaults, the `CancelArbitration`
  outcome type, a `Database`-backed override delegating to Storage, and
  `cancel_persisted` now refuses before stopping the writer when the boundary is
  already durable and writes no cancelled state or event when the concurrent
  prepare won.
- `Database::begin_archive_attempt` reads Job state and attempt count in the same
  transaction, rejects terminal states using `JobState::is_terminal`, and leaves
  the attempt count untouched. Regression coverage checks both COMPLETE and
  CANCELLED; FAILED/INTERRUPTED remain retryable by this fence.
- Targeted verification observed on this working tree: Storage library tests
  114/114 PASS (including `beginning_archive_attempt_rejects_terminal_jobs_without_incrementing_attempt` and `cancellation_arbitrates_against_the_archive_commit_boundary`),
  Desktop library tests 271/271 PASS (4 cancellation-arbitration tests),
  Workflow coordination integration tests 11/11 PASS,
  `cargo fmt --all -- --check`, `git diff --check` and
  `node scripts/docs-audit.mjs` PASS. Targeted Clippy on
  `xarchive-workflow --all-targets`, `xarchive-storage --lib` and
  `xarchive-desktop --lib` produced no warning pointing at any file changed in
  this batch; `xarchive-storage` still reports only the two pre-existing
  `too_many_arguments` lints in `database/jobs.rs:183`/`:204`.
- Not done: full Rust workspace regression, Sidecar pytest, Desktop/Extension
  Node suites, Windows native/NTFS/GUI/artifact validation, and the remaining
  P2/P3/P6 gates. Production v2 remains fail-closed and D1 stays gated.

## Previous GitHub progress sync — 2026-10-10 (superseded; WIP, not Windows handoff)

Current owner: Cross-platform Owner. Branch:
`cross-platform/automatic-pairing-reconcile-20261002`; base/source commit
`346e538fce32a630b120bb4570159f358885cea0`. This checkpoint records the current
working-tree batch for GitHub visibility; it does not claim the batch is complete
or ready for Windows. Windows implementation and validation were not performed.

- Shared changes in this WIP include Unix `flock` coordination and contention /
  release / rollback tests, a Linux `RENAME_NOREPLACE` mover, attempt-scoped file
  staging and replay helpers, SQLite v2 archive finalization/journal validation,
  workflow bridge scaffolding, and Desktop integration scaffolding. Journal reads
  validate the attempt-bound metadata candidate; tampered, missing, and mismatched
  candidates are rejected.
- Targeted verification observed on this worktree: `cargo fmt --all -- --check`,
  `git diff --check`, `cargo check -p xarchive-storage --lib`, Workflow
  coordination integration tests (10/10), no-replace integration tests (2/2),
  Storage library tests (111/111), and `node scripts/docs-audit.mjs` PASS. One
  combined validation invocation did not return a reliable terminal completion
  status; no result beyond the individually observed commands is claimed.
- Normal v2 prepare/commit production flow, service-level restart/replay and
  crash/failpoint matrix, durable cancellation fencing, and Desktop lifecycle /
  production coordinator wiring remain incomplete. Preserve the existing
  fail-closed v2 recovery guards and keep D1 gated until the required integrated
  evidence passes.
- Windows native coordinator, NTFS no-replace, packaging, GUI and artifact-bound
  checks are `NOT_RUN`; no Windows PASS is claimed. They remain downstream
  Windows-owner work after shared implementation reaches its acceptance gate.
- Working tree was dirty before this sync and included shared Rust code, a Storage
  migration, workflow bridge/tests, and Plan/architecture/validation documentation;
  these pre-existing changes are being preserved together in a clearly labeled
  WIP progress commit, not represented as an accepted feature batch.

## Plan C1 non-Windows continuation — superseded current-tree snapshot

Historical snapshot only; the active current-tree status is recorded in the
`Documentation Synchronization and implementation start — 2026-10-09` section
below. Current owner was Cross-platform Owner. Branch:
`cross-platform/automatic-pairing-reconcile-20261002`; base HEAD
`346e538` (`feat(workflow): add Unix fcntl coordination adapter and cross-process tests`).
Working tree is uncommitted; no handoff commit, remote push, Windows working tree,
NTFS target, or fresh artifact is available. This is not a formal Windows handoff.

- Added Storage attempt-scoped staging, replay tied to immutable `RenameEdge` and
  `ArchiveRenamePlan` facts, regular-file/reparse checks, size/SHA-256 verification
  for pending and already-completed rename edges, and propagation of permission/I/O
  errors rather than treating them as missing paths. Linux uses atomic no-replace;
  non-Unix stays fail-closed pending Windows-owner adapter implementation.
- Tightened Unix lock error mapping so only the kernel's `EAGAIN` is reported as
  contention; permission denial and other OS errors map to I/O failure. A unit
  test covers `EAGAIN`, permission denial and generic I/O classification. Existing
  tests prove real cross-process contention, crash release, parallel jobs and
  destination exclusivity.
- Targeted verification: Storage 108/108 PASS; Workflow unit tests 5/5, real
  cross-process tests 4/4 and no-replace tests 2/2 PASS. `cargo fmt --all`,
  `git diff --check` and `node scripts/docs-audit.mjs` PASS. Strict Workflow
  Clippy passes. Storage strict Clippy remains blocked by two existing
  `too_many_arguments` lints in `database/jobs.rs:183` and `:204`. The first
  compile attempt exposed incorrect accessor assumptions; a later permission test
  also initially violated the workspace unsafe-code prohibition. Both were
  corrected/removed; final targeted tests pass. Full workspace tests and Windows
  target compilation/validation remain NOT_RUN.
- This is still helper-level work only. Attempt staging and replay are not wired
  through `archive.rs`, `executor.rs`, or startup recovery; v2 journal transaction,
  durable fencing, atomic Tweet/media/Job/journal/Telegram-intent finalization,
  read-only COMMITTED verification and service crash/restart matrix remain
  incomplete. Both existing v2 fail-closed guards remain unchanged; do not enable
  D1. C1.2–C1.4 are not accepted, and this shared implementation gap is not a
  Windows-only blocker.
- Windows: `NOT_RUN` / `BLOCKED` for lack of NTFS/native Windows environment and
  fresh artifact. Manual steps are consolidated in
  `docs/validation/windows-manual-steps.md` item 3 and the authoritative queue.
  The queue item cannot close until the shared C1.4 gate passes and a formal Git
  handoff provides the exact source SHA/artifact provenance.

## Plan C1 continuation — 2026-10-09 (transactional DB primitive; historical)

Current owner: Cross-platform Owner. Branch:
`cross-platform/automatic-pairing-reconcile-20261002`; base HEAD
`346e538fce32a630b120bb4570159f358885cea0`. Working tree remains uncommitted;
there is no handoff commit. This update supplements the entry above and does not
claim C1 completion.

- Added `Database::finalize_archive_recovery_v2`, which validates the immutable
  manifest/journal and updates Tweet metadata/path, media rows, Job state/events,
  Telegram intent state, and journal COMMITTED in one SQLite transaction with
  attempt checks. Success and stale-attempt/rollback unit tests pass. The unsafe
  standalone v2 phase-to-COMMITTED API was removed so callers cannot bypass the
  finalization transaction.
- Tightened v2 manifest validation to reject media index 0 because migration
  0001 requires `media_index > 0`. This does not by itself prove a production
  Sidecar mismatch: the inspected extraction/model conversions enumerate media
  from 1, and core also rejects zero. Audit all protocol and persistence
  boundaries and keep the positive-index contract explicit; change a boundary
  only if a zero-based producer is demonstrated.
- Linux verification on the current working tree: Storage lib 109/109 PASS;
  `cargo fmt --all` and `cargo fmt --all -- --check` PASS; `git diff --check` and
  `node scripts/docs-audit.mjs` PASS. A first test exposed the zero-index schema
  constraint and was corrected in its fixture; no existing assertion was relaxed.
- Still incomplete: service/file replay and startup wiring; production-safe
  same-process plus cross-process coordination; atomic claim/attempt ownership;
  fencing for file and DB publication; PREPARED/cancellation arbitration;
  read-only COMMITTED directory+DB verification; service failpoints and process
  restart matrix. Consequently production v2 remains fail-closed and D1 remains
  gated.
- Historical capability observation: WSL2/Linux, PowerShell 5.1 interop available,
  but `E:` is ReFS, no formal Windows project tree or NTFS scratch target/fresh
  artifact was found, and only `x86_64-unknown-linux-gnu` Rust target was
  installed at that checkpoint. Re-detect before making a current capability
  claim. Windows adapter/build/NTFS acceptance remains Windows Owner work.

## C1 execution checkpoint — 2026-10-10 (superseded by the top section above)

Current owner: Cross-platform Owner. Branch:
`cross-platform/automatic-pairing-reconcile-20261002`; base HEAD
`346e538fce32a630b120bb4570159f358885cea0`. The worktree contains pre-existing
uncommitted shared C1 implementation changes plus this documentation update; this
is not a formal handoff. Environment detected as WSL2/Linux with only the Linux
Rust target and an ext4 workspace. No Windows validation is claimed.

- Documentation Gate confirms the media-index assertion: inspected Sidecar
  extraction and model conversion enumerate from 1, core rejects zero, and
  migration 0001 requires positive indices. Full conversion-boundary audit is
  still required; no schema migration is currently justified by the evidence.
- Shared status remains `IN_PROGRESS`; C1.2–C1.4 are not `COMPLETED` or
  `VERIFIED`. At this checkpoint the then-current `fcntl` adapter opened a
  descriptor per acquisition and relied on process-scoped record locks;
  same-process and descriptor-lifecycle exclusion still required direct tests
  (since addressed by the later `flock` adapter, see the top section). The
  archive service recovery entry
  currently rejects v2 replay, and Desktop startup still fails v2 candidates
  closed. The existing service failpoint parameter is unused. Keep v2 fail-closed
  and D1 gated.
- Active implementation order is recorded in
  `docs/development/desktop-download-output-plan.md`: (P0) baseline/documentation
  gate; (P1) coordinator semantics; (P2) atomic lifecycle and PREPARED/cancel
  arbitration; (P3) attempt-isolated file writes; (P4–P5) shared commit/replay,
  finalization and read-only COMMITTED verification; (P6) service process
  interruption/restart matrix; (P7) Desktop wiring only after shared gates pass.
- Windows Owner remains responsible for the Windows coordination adapter, NTFS
  no-replace behavior and artifact-bound native validation after formal Git
  handoff. These are downstream platform gates, not a reason to stop shared Linux
  work. Windows evidence is `NOT_RUN`; no fresh artifact exists for this tree.
- Documentation Gate review: Plan, architecture, handoff and Windows queue must
  agree that the index mismatch is unproven, same-process lock semantics are an
  open shared gate, production v2 remains fail-closed, and Windows validation is
  not run. This checkpoint updates status only; it does not claim C1 behavior was
  implemented or verified.

## Plan C continuation — confirmed architecture decisions 2026-10-09

Current owner: Cross-platform Owner. Branch:
`cross-platform/automatic-pairing-reconcile-20261002`; current HEAD
`260dfc6ad2419dffff7914f71fe61986a29e207c`, three commits ahead of origin.
The tree was clean at documentation-sync time and now carries uncommitted shared
implementation. This is not a formal Windows handoff; no Windows validation is
claimed by this continuation.

- Confirmed design: add a dedicated `xarchive-workflow` crate, with C1 archive
  recovery as its first consumer. Keep workflow policy/contracts independent of
  Desktop/Tauri and avoid a dependency cycle with Storage. Storage implements
  SQLite transactions and persistence/file adapters; Desktop retains scheduling
  and runtime recovery entry points. Keep the initial crate scoped to C1; do not
  migrate unrelated workflows or build a general distributed scheduler. Durable
  database facts are atomic within SQLite transactions; file operations and
  Telegram network sends remain separate effects coordinated by recoverable steps.
- Confirmed concurrency contract: support same-host multi-process concurrent
  operation on one supported local data workspace. Different Jobs may run
  concurrently; same-Job operations and final-destination conflicts require
  cross-process coordination and fencing. Network filesystems and cross-host
  distributed execution are out of scope. Attempt-isolated staging is required;
  recovery resumes its recorded attempt, while retry creates a new attempt only
  after the old one loses commit rights. Persistent PREPARED is the irreversible
  commit boundary; cancellation may win only before it.
- Confirmed recovery facts: retain the immutable manifest boundary and persist a
  separate minimal attempt-bound candidate if existing durable facts are
  insufficient. The candidate is independent of optional user JSON/TXT exports and
  excludes signed URLs, headers, cookies and browser secrets. Keep whole-phase
  two-phase replay, atomic platform no-replace moves, fail-closed conflicts and
  read-only COMMITTED verification. Initial crash acceptance is process
  interruption/restart, not sudden power-loss durability.
- Confirmed E policy: Rust alone validates user downloader-option policy at task
  acceptance and before execution. Python retains protocol/argv-boundary handling
  without duplicating the option allowlist. This depends on all supported user
  argument routes passing through Rust; trusted internal Sidecar arguments remain
  distinct.
- This uncommitted continuation implements initial `xarchive-workflow` pure
  attempt/phase logic, the Unix `fcntl` record-lock coordination adapter
  (`LinuxCoordinator`) and Sidecar v2 `download.user_args` structural/argv
  support. Targeted Rust tests pass: 31 protocol, 11 sidecar-supervisor, 3
  workflow unit plus 4 true cross-process coordination integration tests
  (second-process contention, crash recovery, parallel jobs, destination
  exclusivity), plus the unaffected Storage 106 and Download 36 module
  suites; all 67 Sidecar Python tests pass; `cargo fmt --all -- --check`,
  `git diff --check` and the docs audit pass. Strict
  `cargo clippy --workspace --all-targets -- -D warnings` still FAILS
  on the pre-existing baseline only: `xarchive-storage/src/database/jobs.rs:183`
  and `:204` (`too_many_arguments`), `desktop/src-tauri/src/archive.rs:166`
  (`too_many_arguments`) and `desktop/src-tauri/src/websocket_transport.rs:488`
  (`useless_conversion`). None of those functions are touched by this batch, and
  no production code was changed to silence them. `xarchive-workflow`,
  `xarchive-sidecar-supervisor` and `xarchive-protocol` each pass strict Clippy
  cleanly, so this batch introduces no new lint. E has no Rust option policy, v3
  snapshot or Desktop task wiring; C1 has no OS adapter, persistence, filesystem
  replay or production caller.
- Still PLANNED: OS-backed coordination
  adapters and multi-process race/recovery tests; attempt-isolated staging;
  attempt-fenced transactional finalization; complete rename replay and COMMITTED
  verification; E v3 task-spec persistence, Desktop task wiring,
  Rust aria2 argv wiring and explicit tool/policy compatibility matrix.
- E compatibility decision: preserve v1/v2 historical specs and add v3 for
  downloader-argument snapshots. Historical tasks use empty custom arrays and are
  never resampled. Execution-spec, recovery-contract and option-policy versions
  are dispatched independently. gallery-dl user options use an explicit typed
  Sidecar v2 `download.user_args` command field (separate from trusted
  `executable_args`); aria2
  argv is built by Rust. Python retains protocol and application-invariant checks
  but no duplicate user-option allowlist. Unknown/incompatible options or tool
  versions fail before spawn.
Documentation synchronization for these decisions is recorded here; do not infer
implementation completion or acceptance from them.

## Plan C continuation — 2026-10-08 (historical; Linux continuation recheck)

Current owner: Cross-platform Owner. Branch:
`cross-platform/automatic-pairing-reconcile-20261002`; source baseline
`8b2b544206e62e1356ef582e46d62b92be14cb04`. At session start the local branch
matched origin and the worktree was clean. This is not a Windows handoff.

Linux targeted validation was rerun on that exact source: Storage 106/106,
Desktop 269/269, Download 35/35 — PASS. The Full Rust workspace tests/doc-tests,
Sidecar pytest 63/63, Desktop Node 220/220, Extension Node 52/52, Desktop Vite
build, formatting and docs audit also passed. These results do not establish C1
production acceptance. A tentative E typed-args prototype was not completed:
protocol validation failed to compile before the remaining suites ran, and the
prototype was removed. The full workspace regression subsequently passed; Windows
native validation was not performed.

`CROSS_PLATFORM_CHANGE_REQUIRED` remains open for C1: production v2 dispatch and
replay, atomic DB/Tweet/media/Job/journal plus optional Telegram finalization,
attempt fencing, COMMITTED filesystem/DB verification, and service-level crash
matrix must be implemented and validated before production v2 can be enabled.
D1 remains gated. E remains shared work: its existing allowlist conflicts with
the protected-options contract; task-spec persistence, Sidecar/gallery-dl and
aria2 argv wiring, shared fixtures and failure tests are absent. F remains shared
work. These are not Windows blockers and must not be substituted with manual
validation.

No Windows validation or formal platform handoff is claimed. Windows-specific
work is accumulated in `docs/validation/windows-queue.md` and the consolidated
manual checklist at the beginning of `docs/validation/windows-manual-steps.md`.
Windows results must bind to a future formal handoff SHA and fresh artifact.

### Validation ledger — 2026-10-08

- Source bound for the targeted Linux module results: `8b2b544206e62e1356ef582e46d62b92be14cb04`.
- PASS: Storage 106/106; Desktop Rust library 269/269; Download 35/35; Full Rust workspace tests and doc-tests; Sidecar compileall and pytest 63/63; Desktop Vite build and Node tests 220/220; Extension tests 52/52; `cargo fmt --all -- --check`; `git diff --check`; `node scripts/docs-audit.mjs`.

- 2026-10-09 编译与共享库测试：修复 `transition_archive_recovery_v2` 对 `ArchiveRecoveryManifestV2Record` 的 `manifest_json`/`rename_progress` 访问，移除 `current.manifest.rename_phase` 等旧字段引用；`manifest_json` 保持不可变计划，阶段推进改为 `rename_progress`/`phase` 列。
- Strict `cargo clippy --workspace --all-targets -- -D warnings`: FAIL. It reports existing `too_many_arguments` lints in `crates/xarchive-storage/src/database/jobs.rs` and `desktop/src-tauri/src/archive.rs::execute_archive_context`, and an existing `useless_conversion` in `desktop/src-tauri/src/websocket_transport.rs:488`. No production code was altered to suppress these findings.
- Full workspace tests passed before the final documentation-only edits; the final diff contains documentation only.

### 跨会话交接 — 2026-10-09（Linux 收尾；Windows 转手工队列）

> 本节记录当日交接时的历史状态；后续续作的权威状态见下方
> “Batch C1 continuation — 2026-10-09”新节。此节原 HEAD/工作树字段仅适用于该交接时点。

Current owner: Cross-platform Owner. Branch:
`cross-platform/automatic-pairing-reconcile-20261002`; HEAD
`7135c87a587f590ce05d5beea44d3d7e01f08e39` is the docs-only reconcile commit.
Planned baseline for this batch: `8b2b544206e62e1356ef582e46d62b92be14cb04`.

#### Worktree state at handoff (verified)

- Modified, uncommitted: `crates/xarchive-storage/src/archive_recovery.rs`
  (+48/−14), `docs/status/platform-handoff.md`, `docs/validation/windows-queue.md`.
- Nothing staged, no untracked files. **Not yet committed and not pushed** —
  the next Task must commit this batch before requesting formal Windows handoff.

#### Resolved in this batch — PASS

- Fixed the compile failure in `transition_archive_recovery_v2`: it now
  deserializes the immutable plan from `current.manifest_json` and advances the
  mutable phase through the `rename_progress`/`phase` columns. All references to
  the non-existent `current.manifest.rename_phase` are removed. The
  `archive_recovery_v2.rename_progress` column already exists in
  `migrations/0017_archive_recovery_v2.sql:9` with a
  `CHECK (rename_progress IN ('PLANNED','TEMPORARY','FINAL'))` constraint, so
  **no migration change was needed**.
- Verified commands and results:
  - `cargo build -p xarchive-storage` — PASS.
  - `cargo test -p xarchive-storage --lib` — PASS, 106/106.
  - `cargo test -p xarchive-desktop --lib` — PASS, 269/269.
  - `cargo test -p xarchive-download --lib` — PASS, 35/35.
  - `cargo fmt --all -- --check` — PASS (exit 0).
  - `git diff --check` — PASS.
  - `node scripts/docs-audit.mjs` — PASS (0 dead links, 0 unlinked docs).

#### Still failing — FAIL (pre-existing, not introduced here)

- `cargo clippy --workspace --all-targets -- -D warnings` — FAIL on pre-existing
  `too_many_arguments` in `crates/xarchive-storage/src/database/jobs.rs`
  (`create_archive_job_with_optional_recovery_contract` and
  `create_archive_job_with_request_contract`, 8/7 each) and in
  `desktop/src-tauri/src/archive.rs::execute_archive_context` (8/7), plus an
  existing `useless_conversion` in
  `desktop/src-tauri/src/websocket_transport.rs:488`. No production code was
  altered to suppress these findings; the v2 diff does not touch those files.

#### Shared implementation still incomplete — NOT RUN / BLOCKED

- v2 two-phase rename execution, v2 startup recovery dispatch, transactional
  DB finalization of media rows and Telegram final-path update remain
  unfinished. C1 stays **fail-closed** in production: both
  `complete_local_archive` and `complete_sidecar_archive_with_failpoint` still
  reject an `InternalRenameV2` contract, and the executor still fails a v2
  recovery candidate with `ARCHIVE_RECOVERY_V2_NOT_READY`. C1/D1 rejection
  semantics are unchanged and D1 must not be enabled before this gate passes.
- `WQ-PLAN-C-C1-01` and `WQ-PLAN-C-D1-01` remain `BLOCKED` on that shared gate.
- E remains unimplemented for production (`downloader_args.rs` aria2 prototype
  allowlist still conflicts with the protected-options contract; persistence and
  argv wiring absent). F remains unimplemented. Both are shared work, **not**
  Windows-only manual work, and must not be relabeled as Windows checks.
- Full Rust workspace regression, Sidecar pytest and Desktop/Extension Node
  suites were **not** re-run for this uncommitted change; only the three targeted
  module suites above were executed.

#### Windows — NOT_RUN / BLOCKED (no PASS claimed)

- This session is WSL2/Linux with no bound Windows working tree, fresh artifact,
  NTFS target or authorized Windows Owner session. No native Windows evidence was
  produced and none may be inferred from the Linux results above.
- All `WQ-PLAN-C-*` items stay `NOT_RUN`/`BLOCKED`. Consolidated manual
  execution steps already exist at the top of
  `docs/validation/windows-manual-steps.md` (items 1–6) and must be executed only
  after the formal Git handoff against the exact source SHA, a fresh Full
  artifact, and recorded build/worker provenance, EXE/package SHA-256,
  Windows/WebView2, NTFS, DPI and tool versions.

#### Next-Task context that must be preserved

- Next-Task verification gate (exact, re-checked at 2026-10-09): the entire v2
  journal layer is **library-only with no production caller**. Verified by
  `grep -rn` across `crates/` and `desktop/`, excluding the defining and test
  files, `create_archive_recovery_manifest_v2`,
  `archive_recovery_manifest_v2` and `transition_archive_recovery_v2` have **zero**
  call sites; `transition_archive_recovery_v2` is exercised only by the unit test
  at `archive_recovery.rs:1055` (lines 1114–1129). So the phase-machine fix in
  this batch is compile- and test-verified but **not yet integration-verified**.
  By contrast the naming renderer *is* production-wired:
  `plan_archive_media_renames` is called by `archive_service.rs:63`
  (`preview_sidecar_archive`) and re-exported at `lib.rs:47`.
- Invariant that must hold at creation time: `create_archive_recovery_manifest_v2`
  omits `rename_progress` from its INSERT, relying on the
  `migrations/0017_archive_recovery_v2.sql:9-11` default `'PLANNED'`, so the
  `archive_recovery_manifest_v2` read-back check `manifest.rename_phase == "PLANNED"`
  holds and the digest covers the immutable plan only. Do not add
  `rename_progress` to the INSERT or the digest/re-plan ambiguity returns.
- Key file: `crates/xarchive-storage/src/archive_recovery.rs` — types
  `ArchiveRecoveryContract`, `ArchiveRecoveryDispatch`, `ArchiveRecoveryPhase`,
  `ArchiveRenamePlan`, `ArchiveRecoveryManifestV2`,
  `ArchiveRecoveryManifestV2Record`; DB methods
  `startup_recovery_dispatch`, `archive_recovery_contract`, `v2_journal_state`,
  `create_archive_recovery_manifest_v2`, `archive_recovery_manifest_v2`,
  `transition_archive_recovery_v2`; row mapper
  `archive_recovery_v2_record_from_row` (column order is now
  `job_id, attempt_count, tweet_row_id, archive_directory, manifest_json,
  manifest_sha256, rename_progress, phase, created_at, updated_at`).
- Design constraint: `manifest_json` is the **immutable** plan whose embedded
  `rename_phase` is always `PLANNED`; progress advances only via
  `rename_progress`/`phase`, and a digest mismatch is corruption, never a
  silent re-plan.
- Fail-closed call sites to change together: `archive_service.rs`
  (`complete_local_archive`, `complete_sidecar_archive_with_failpoint`) and
  `desktop/src-tauri/src/executor.rs` (`recover_startup` v2 branch).
- Do not retry the reverted E typed-args prototype: it failed to compile at the
  protocol boundary and was fully reverted. Do not enable D1 exports-off
  behaviour before the v2 recovery gate passes.
- Ordering constraint that stays: D0 → C1 → D1.
- The tentative E contract/argv prototype did not complete and was fully reverted; its protocol compile failure is retained here as a reverted experiment, not a final-source failure. E remains unimplemented for production.
- Windows native/runtime/NTFS/GUI checks: `NOT_RUN` in this Linux/WSL2 continuation; no fresh Windows artifact or formal handoff. Manual actions remain in `docs/validation/windows-manual-steps.md` and the authoritative queue.

## Batch C1 continuation — 2026-10-09

Current owner: Cross-platform Owner. Branch:
`cross-platform/automatic-pairing-reconcile-20261002`. Source commit:
`b9ac571448c9e093c1639ca0586718dc9dd7bcc4` (includes local commits through the
immutable-manifest phase-machine repair); origin remains at
`8b2b544206e62e1356ef582e46d62b92be14cb04`. The worktree was clean immediately
after the source commit. No formal Windows handoff or push is claimed.

### Scope and result

- Committed prerequisite repair: `transition_archive_recovery_v2` reads the
  immutable plan from `manifest_json` and advances only `rename_progress`/`phase`.
  Manifest JSON/digest remain immutable; v2 INSERT intentionally omits
  `rename_progress` and relies on migration 0017's `'PLANNED'` default. No
  migration change was made.
- Current-tree validation before commit: `cargo build -p xarchive-storage` PASS;
  Storage 106/106, Desktop Rust library 269/269, Download 35/35 PASS;
  `cargo fmt --all -- --check`, `git diff --check`, and docs audit PASS. These
  prove the compile/unit/module scope only.
- C1.1 representation/compiler repair is committed; **C1.2/C1.3/C1.4 remain
  IN_PROGRESS**. The v2 journal APIs remain without production callers. No
  two-phase rename service replay, transaction combining Tweet/media/Job/v2
  journal/Telegram intent, COMMITTED replay verification, attempt fencing, or
  service-level restart crash matrix has been completed. Both archive service
  fail-closed guards and executor `ARCHIVE_RECOVERY_V2_NOT_READY` remain in force.
  Do not enable D1; preserve D0 → C1 → D1.
- E remains **IN_PROGRESS / not production-ready**. The old typed-args prototype
  must not be retried. Current allowlist/protected-options conflict, and shared
  typed fixtures, task-spec persistence, gallery-dl validation, and both actual
  argv paths remain outstanding. E/F are shared implementation, not Windows
  manual work.
- E contract disposition: `CROSS_PLATFORM_CHANGE_REQUIRED`. A targeted regression
  test records that the current aria2 prototype accepts `--out` and `--all-proxy`,
  both forbidden by the protected-options contract. The test intentionally
  documents the known gap; it is not a security acceptance test and does not
  make E production-ready.
- Full workspace, Sidecar, Desktop/Extension Node, and Windows checks were not
  run for this source. Strict Clippy's previously recorded findings are
  pre-existing and were not re-run.

### Environment and validation ledger

- Detected Linux x86_64 under WSL2 (`6.18.33.2-microsoft-standard-WSL2`), Cargo
  available. WSL interop exists, but no bound Windows canonical working tree,
  fresh artifact, NTFS acceptance target, or authorized Windows Owner session
  was established. Therefore all applicable Windows checks remain `NOT_RUN` or
  `BLOCKED`; no Windows PASS is claimed. Manual Windows steps remain at the top
  of `docs/validation/windows-manual-steps.md`.
- Source-bound PASS: Storage build; Storage 106/106; Desktop library 269/269;
  Download 35/35; formatting; diff check; docs audit.
- NOT RUN: full Rust workspace, Sidecar pytest, Desktop/Extension Node suites,
  Windows native/NTFS/GUI/artifact validation.
- FAIL (known prior result, not rerun): strict workspace Clippy reports existing
  `too_many_arguments` in Storage `database/jobs.rs` and Desktop
  `archive.rs::execute_archive_context`, and `useless_conversion` in
  `websocket_transport.rs:488`.

## D0 Linux safety acceptance — 2026-10-07

Current owner: Cross-platform Owner. Branch:
`cross-platform/automatic-pairing-reconcile-20261002`; source baseline
`980123ac31e1c709b2fd4878ad9e20ccc73549d8`. This batch completes the D0 Linux
safety acceptance: crash-boundary fault injection at the Storage service
boundary (manifest journal write retry/conflict, post-rename DB-row transaction
rollback leaving journal PREPARED and no partial archive facts, Telegram intent
linkage transition PREPARED→ARCHIVED plus missing-intent fail-closed
verification) and executor startup fail-closed integration tests (missing
journal → `ARCHIVE_COMMIT_RECOVERY_FAILED`, unknown contract version →
`ARCHIVE_RECOVERY_UNSUPPORTED_VERSION`, missing execution spec →
`EXECUTION_SPEC_MISSING`, none producing a false COMPLETE), plus the happy path
recovering a valid InternalV1 archive to exactly one COMPLETE across a repeated
startup.

Validation record: target D0 crash boundaries and executor startup recovery;
priority P1; owner Cross-platform Owner; implementation IMPLEMENTED; status PASS
for `cargo test -p xarchive-storage --lib` 94/94 and
`cargo test -p xarchive-desktop --lib` 266/266; `cargo fmt --all -- --check`,
`git diff --check` and `node scripts/docs-audit.mjs` PASS; source baseline
`980123a`, batch implementation commit
`e8c2622d93883c52f4041b3e0a09449d63c7f792`; local Cargo test origin;
artifact SHA not applicable; Linux x86_64 under WSL2; automated; bundled SQLite;
evidence from this session. Windows NTFS interruption/rename and fresh-artifact
checks remain `NOT_RUN` under `WQ-PLAN-C-D0-01`. D0 Linux safety gate is
satisfied; C1 implementation may start. This entry is not a Windows result or an
ownership transfer.

## Progress sync — 2026-10-07

Current owner: Cross-platform Owner. Branch:
`cross-platform/automatic-pairing-reconcile-20261002`. Implementation commit
`e4a0bb1575381a29c014266313703eb230f8bbae`; handoff/status documentation
follow-ups `dd1ffbbeba3874fe69fd39cf4d278c8696a3a916` and
`0d590fc0edee239034e8b27a07be60b1b44a7666` (pushed tip). D0 remains `IN_PROGRESS`,
C1/D1 remain gated, and Windows validation
remains `NOT_RUN`. This is not a completed Windows handoff.

## Plan C cross-platform implementation — 2026-10-07

Current owner: Cross-platform Owner. Branch:
`cross-platform/automatic-pairing-reconcile-20261002`; source baseline
`7e8fe9297409d0ec72b8594b6d0c2e5b137dff41`. This entry describes the initial
pre-sync state; the continuation entry below records the current pushed source
revision and ownership state. This session is Linux under WSL2/Ubuntu (kernel
`6.18.33.2-microsoft-standard-WSL2`); Windows-native filesystem/runtime and
artifact-bound GUI validation were not available.

C1 and D1 remain **not implemented** and gated on finishing D0 acceptance.
This batch implements the independent D0 manifest/journal and production recovery
path, but C1 filename mapping and D1 export controls have not started. Their
shared contract remains `CROSS_PLATFORM_CHANGE_REQUIRED`.

Plan and Windows queue/manual procedures were updated. D0 Linux Storage and
Desktop library tests, formatting, diff check and docs audit pass (evidence below).
`WQ-PLAN-C-D0-01` is now implemented but Windows `NOT_RUN`; `WQ-PLAN-C-C1-01` and
`WQ-PLAN-C-D1-01` remain `BLOCKED` until their shared implementation exists.
No Windows PASS is claimed. Full workspace regression was not run because this
batch changes Storage/archive recovery and its Desktop executor integration;
Storage plus Desktop library tests cover the selected subsystem scope. No Windows
/goal 完成 Plan 中所有不依赖 Windows 环境的开发与测试，最后统一汇总 Windows 专属验证项目。对于 BLOCKED 的 Windows 验证跳过并生成手工验证步骤。/goal 完成 Plan 中所有不依赖 Windows 环境的开发与测试，最后统一汇总 Windows 专属验证项目。对于 BLOCKED 的 Windows 验证跳过并生成手工验证步骤。PASS is claimed; later progress-sync details are recorded below.

## D0 recovery contract — 2026-10-07 continuation

Current owner: Cross-platform Owner. Branch:
`cross-platform/automatic-pairing-reconcile-20261002`; source baseline:
`7e8fe9297409d0ec72b8594b6d0c2e5b137dff41`. The implementation tree includes Storage
`archive_recovery.rs`, `archive_service.rs`, `database/jobs.rs`,
`database/tweets.rs`, migration `0016`, and `lib.rs`; Desktop executor; the
pre-existing Download Config UI/test edits; Plan, queue, manual-steps, and
handoff documentation. The progress-sync continuation below records their Git
commit and remote status.

Implementation is **IN_PROGRESS**; Linux verification is **PASS** for the selected
Storage and Desktop library suites, formatting, diff check and docs audit. New v2
production jobs opt into recovery contract v1; the compatibility creation API
leaves the marker NULL. The journal stores a strict versioned manifest with
Tweet/Job/attempt identity, final relative media paths/index/ID/size/hash and
Telegram intent linkage. Startup recovery validates both the journal and the
on-disk manifest, checks actual files, then reconstructs only manifest-proven
archive/media rows. It does not read user exports. Rich Tweet metadata remains
preserved/updated only from the normal trusted result path, not inferred from the
minimum recovery record.

Legacy recovery remains available only when the explicit contract marker is NULL;
unknown non-NULL versions fail explicitly. Migration 0016 follows 0015 and leaves
existing jobs on legacy recovery. Added targeted tests cover strict/unknown
manifest fields, traversal, duplicate paths, hash validation, manifest tampering,
and staging-only/final-only recovery. Crash injection across every file/SQLite
boundary and transaction rollback/retry behavior still needs further coverage.

Linux validation on this working tree: `cargo test -p xarchive-storage --lib`
PASS (91/91); `cargo test -p xarchive-desktop --lib` PASS (262/262);
`cargo fmt --all -- --check` PASS; `git diff --check` PASS; and
`node scripts/docs-audit.mjs` PASS. Full workspace regression was not run; this
batch's selected blast radius is Storage plus Desktop library recovery integration.

D0 manifest contract and initial production integration are implemented, but
acceptance is not complete: missing/corrupt manifest and changed-media rejection,
unknown-contract fail-closed behavior (including no exported-metadata fallback),
and post-commit replay are covered at the Storage service boundary. Fault injection
for manifest write, rename, DB row recovery, intent transition and repeated startup
recovery remains incomplete. Executor startup's async fail-closed integration is
not yet directly tested. Therefore
D0 stays `IN_PROGRESS`; do not begin C1/D1 until these safety tests pass.
Validation record: target Storage archive recovery and Desktop executor recovery;
priority P1; owner Cross-platform Owner; implementation IN_PROGRESS; status PASS
for 91 Storage tests, 262 Desktop tests, formatting, diff check and docs audit;
source baseline `7e8fe92` plus the progress-sync commit recorded below; local Cargo test origin;
artifact SHA not applicable; Linux x86_64 under WSL2; automated/static; bundled
SQLite; evidence is command output from this session; blocks release: yes for
C1/D1; Windows revalidation required on exact handoff source and fresh artifact.
The progress-sync commit and push state are recorded below.

External/manual work: Windows native NTFS interruption/rename behavior and
fresh-artifact checks are **NOT_RUN** for this source; this WSL2
session cannot provide artifact-bound native evidence. After formal Git handoff,
the Windows Platform Owner executes `WQ-PLAN-C-D0-01`; the check is verification
pending and does not block further Linux safety-test development.

Known broader status: B1 and initial B2 wiring are implemented; B2 remains
partial; D0 implementation is in progress pending remaining fault-injection
coverage; C1/D1 are gated; E/F contracts are recorded but their implementation
has not started. Windows-specific checks remain pending/not run. See the
progress-sync continuation below for current HEAD and handoff state.

## Plan C P0/P1 continuation — 2026-10-07

State: `CROSS_PLATFORM_IN_PROGRESS`; branch
`cross-platform/automatic-pairing-reconcile-20261002`; source baseline
`3744e8880b7a44537ff7acf177b3c145dcc22772`. Implementation and verification
are committed at source revision
`575e2a1006ecf704d8fb88324baf17b0cf278010` and pushed to the configured GitHub remote. The
Cross-platform Owner retains ownership for the next shared batch; this is not a
Windows validation result or ownership transfer.

Implemented in this working tree: output settings get/save through `settings_meta`,
Download Config controls, one-off Tauri/browser submission snapshot capture,
account-batch creation snapshot capture, and child inheritance. Tests cover typed
settings persistence, defaults/corruption validation and execution-spec snapshot
encoding. The UI states clearly that rename/export effects are not active yet.
`Tweets/<tweet_id>` identity and historical execution-spec v1/default behavior
remain unchanged. D0 is a prerequisite for enabling C1/D1 because current recovery
reads `tweet.json`; therefore the request to include effective C1/D1 now is
deferred rather than weakening recovery safety. E remains draft-only.

Escalation: `CROSS_PLATFORM_CHANGE_REQUIRED` for shared settings persistence,
execution snapshot wiring and recovery/output semantics. Windows implementation or
acceptance is not requested before this Linux batch is complete.

Validation: Storage 83/83; Desktop library 262/262 (including
`transport::tests::persisted_output_settings_are_used_by_default_browser_adapter`);
Desktop UI targeted test command 34/34; Vite production build; `cargo fmt --all
-- --check`; Desktop all-target `cargo check` passed; `git diff --check` and
`node scripts/docs-audit.mjs` passed. Strict Desktop Clippy
is not clean due to the existing unrelated `clippy::useless_conversion` at
`desktop/src-tauri/src/websocket_transport.rs:488`; no unrelated code change was
made. An initial Desktop check caught the regression test attempting to read a
nonexistent in-memory spec accessor; the test now uses `StorageJobPersistence`
and reopens the SQLite execution-spec row. An earlier focused Node run exposed an
assertion mistakenly checking the batch request field in `main.jsx`; it was
corrected to check `batches-page.jsx`, and the focused tests passed. Working-tree
Windows native/runtime/GUI checks are `NOT_RUN`; no Windows PASS is claimed.

## Plan C continuation — 2026-10-07 Linux working-tree review

State: `CROSS_PLATFORM_IN_PROGRESS`; branch
`cross-platform/automatic-pairing-reconcile-20261002`; source baseline
`44b8e77`. This continuation is **uncommitted** and remains owned by the
Cross-platform Owner. No formal handoff or Windows artifact is created by this
record.

The interrupted Batch E working tree was inspected before further work. Its Rust
parser/helper and Python tests are local, uncommitted changes, not an end-to-end
feature: there is no persisted downloader-argument field in the v2 execution spec,
no Sidecar v2 per-task config field, and no aria2 launch integration. The draft
allows option/value pairs without binding or validating their values and stops
allowlist checking after `--`; it must not be treated as production-ready or
accepted as Batch E. Progress in
[`desktop-download-output-plan.md`](../development/desktop-download-output-plan.md)
was corrected accordingly.

Plan C scope review confirmed B1 and initial B2 wiring, existing batch snapshot
migration, and existing Telegram intent / `tweet.json` staging recovery. B2 remains
partial because batch creation supplies defaults without a settings source; D0
remains partial because existing archive recovery is not the independent complete
internal manifest/facts contract; C1, D1, and F remain unimplemented. These are
cross-platform contract batches and need implementation before their Windows
acceptance is testable. No claims of Plan C completion are made.

Linux evidence for this continuation: `cargo test -p xarchive-download --lib`
33/33 PASS (includes seven local parser-draft unit tests); `cargo test
-p xarchive-storage --lib` 82/82 PASS; `python -m pytest sidecar/tests -q` 63/63
PASS; `npm test --workspace desktop` 220/220 PASS; `cargo fmt --check` and
`git diff --check` PASS after correcting the interrupted Rust formatting/module
closure. An invocation with Jest-only `--runInBand` was rejected by Node (tool
command misuse) and rerun correctly; no product assertion failed. Full workspace
regression was not run because the E code is an unaccepted local draft and C1/D1/F
are not implemented; the tested crate/module suites are scope-limited evidence.

Windows status: native Windows process/ACL, packaged Sidecar, archive rename/recovery,
GUI, and DPI checks are `BLOCKED` in the current Linux/WSL2 execution environment
and `NOT_RUN` for this source revision. Windows Owner must wait for a committed
implementation handoff, build a fresh artifact from its exact source SHA, and then
execute the new Plan C checklist in [`../validation/windows-queue.md`](../validation/windows-queue.md).
Do not validate this uncommitted draft as a production artifact or reuse older
artifact PASS results.

## Plan C Windows validation summary — 2026-10-08

State: `WINDOWS_VERIFICATION_PENDING`. Cross-platform implementation is recorded
in source commit `09e5bff` on branch
`cross-platform/automatic-pairing-reconcile-20261002`. The handoff documentation
follow-up commit is `ad2ee67`. Current Owner: Cross-platform Owner until both
commits are pushed; Next Owner:
Windows Platform Owner for the queued native/runtime checks after fetching that
revision.

B1 execution-spec version dispatch and the initial B2 typed snapshot path are
implemented. Storage persists batch output snapshots with a migration; one-off
tasks persist v2 specs, and batch dispatch inherits the persisted snapshot.
Active-job reuse is checked before Tweet/User writes so reuse does not replace
the stored task input. Batch creation currently passes default settings because
there is not yet a configurable UI/request source; B2 remains partial. Archive
journal/recoverable naming, metadata export behavior, downloader allowlist, and
configuration import constraints remain planned. See
[`desktop-download-output-plan.md`](../development/desktop-download-output-plan.md).

Linux evidence: Storage tests 82/82, Desktop tests 257/257, Sidecar pytest
61/61, Python compileall, formatting, diff check, and documentation audit
passed. Strict Clippy did not pass because of the existing unrelated
`clippy::useless_conversion` in `desktop/src-tauri/src/websocket_transport.rs:482`;
no unrelated production change was made. Windows native GUI/runtime/package
validation is `NOT_RUN`; no Windows PASS is claimed.

Windows follow-up: fetch this handoff revision, build a fresh artifact from that exact revision, and run the manual Windows queue in
[`../validation/windows-queue.md`](../validation/windows-queue.md) (section `2026-10-06 Desktop download output snapshot B1/B2 — 当前批次`):
fresh-artifact task submission and reuse (`MANUAL-WQ-B1-B2-01/02`), batch pause/resume/retry snapshot inheritance (`MANUAL-WQ-B1-B2-03`),
migration from an existing database (`MANUAL-WQ-B1-B2-04`), output settings behavior (`MANUAL-WQ-B1-B2-05`), and native filesystem/runtime
behavior (`MANUAL-WQ-B1-B2-06`). Record evidence against the exact tested source and artifact; no Windows PASS is claimed in this Linux session.


## Desktop UI closeout — 2026-10-06

State: `WINDOWS_VERIFICATION_PENDING`. This batch resumes the existing desktop
UI handoff. Implementation and verification changes are committed at
`d406099`; this document-only handoff update will identify the final source
revision. The combined download screen is split into
`任务记录`, `下载配置`, and `存储`; `运行日志` is in secondary navigation.
No unrelated plan was included. Windows must fetch the final Git handoff head
and build a fresh artifact from that exact revision.

Local evidence: `npm run check --workspace desktop` passed (Vite production
build; existing Tauri API mixed-import warning remains). The complete Desktop
Node suite passed 220/220. Focused Node UI checks
passed 54/54, including split-page wiring, settings rendering, and Sidebar event
regression coverage. A final
pagination review found that a stale page index could outlive a result-count
change; the displayed page number is now bounded to the current page count, with
a regression assertion. `node scripts/docs-audit.mjs` and `git diff --check` passed.
An initial test invocation passed unsupported `--runInBand` to Node and exited 9;
it was a command-line mistake, not a product failure. The focused checks were
rerun with the repository's Node test runner. Full workspace regression was not
run because this is a frontend-only UI relocation with targeted page/wiring
coverage.

Environment detected: Linux under WSL2; PowerShell interop and display variables
are present, but this session has no artifact-bound Windows Owner GUI/runtime
evidence. No native Windows UI validation was performed. Ordinary/maximized and
narrow layouts, 21-item pagination, keyboard/focus, aria2 controls and persistence,
storage chooser persistence, and 100/125/150/200% DPI remain
`WINDOWS_VERIFICATION_PENDING` and are consolidated in
[`windows-manual-steps.md`](../validation/windows-manual-steps.md#desktop-ui-closeout--2026-10-06-linux-batch)
and `WQ-UI-CONSISTENCY-01` in the Windows queue. No Windows PASS is claimed.

Current Owner: Cross-platform Owner until the final handoff document is committed
and pushed. Next Owner: Windows Platform Owner for fresh-artifact manual
validation. Implementation commit: `d406099`; formal handoff source revision is
the final documentation commit containing this record.

## Reconciled Windows 40858835 return — 2026-10-06

State: `WINDOWS_VERIFICATION_PENDING`. Cross-platform branch:
`cross-platform/automatic-pairing-reconcile-20261002`. Fetched Windows return
branch: `codex/windows-validation-40858835`; requested target
`eaca6f810f8c3a43be4ec52ca7c0c8bde4ff8d88`, based on the Linux handoff
`40858835d249ead37ad1f3efb2dc1571821f9f8f`. Return documentation records input
UI implementation `8a8fa8ab3cb4725282fd10d15aa178deda6fcbfd`, handoff
`a3b7870b12eb5df5ee86139c89f23a2e8a671818`, and Windows implementation/validation
`60b76f357acbcf3510fa9bfcdc32309a35ca97cf`.

The Windows return is Git-integrated. Its `60b76f3` shared callback repair is
already an ancestor of the received Linux handoff `4085883`; the return added the
Sidebar prop wiring and event regression test, which are now present on this
branch. Targeted Linux Node checks passed: Sidebar event + UI wiring 51/51 and
UI-state + Telegram-render 32/32. These source checks do not replace Windows GUI
acceptance. Reconciliation/source revision: `d7d9c23`; subsequent changes are
handoff-record documentation only. Formal record source is the latest commit on
`cross-platform/automatic-pairing-reconcile-20261002`. Current Owner: Cross-platform
Owner until the final record is pushed; next Owner: Windows Platform Owner. Fetch
that branch and use its latest commit. No implementation changes remain
uncommitted.

Windows evidence remains scoped: frontend 83 PASS, Storage 74 PASS, Desktop
257 PASS/1 ignored, and fresh Full ZIP/component integrity checks PASS within the
recorded limits. Worker source-build provenance is unconfirmed. Native empty /
history / 20+1 / index-0, ordinary/maximized layout, targeted Tab/Enter anchors,
Extension click-through and backend warning copy passed scoped checks. Summary
index 19 and date-entry automation were BLOCKED; full DPI/narrow/five-state/error/
focus matrix, real downloads/browser/Telegram, worker provenance and archive
completion remain pending. No whole-GUI, release or archive-completion PASS is
claimed. Preserve prior FAILs and runtime-metrics `IMPLEMENTATION_NOT_READY`.
See [batch plan](../development/archive/windows-40858835-validation-plan.md),
[exact results and manual queue](../validation/windows-40858835-results.md),
and [current queue](../validation/windows-queue.md).

## Historical input: Desktop GUI consistency continuation — 2026-10-06

State: `READY_FOR_WINDOWS`. Branch:
`cross-platform/automatic-pairing-reconcile-20261002`. Source commit:
`a3a022286d79de7d8eac290618cdf4b7fbd6afb1`; `git fetch --all --prune` found
the branch aligned with origin at start. Earlier UI commits `2398b01` and
`4bfc04b` are superseded by the current shared paging-location correction;
neither is a Windows validation artifact for this batch. Formal handoff source
implementation commit: `8a8fa8ab3cb4725282fd10d15aa178deda6fcbfd`; formal
handoff commit: `a3b7870b12eb5df5ee86139c89f23a2e8a671818`, pushed to
`origin/cross-platform/automatic-pairing-reconcile-20261002`; the tracked tree
was clean after that commit. Current Owner: Windows Platform Owner. The previous
download-history handoff at `72762cd` is historical and is not the artifact
revision for this continuation.

### Cross-platform changes in progress

- Fixed the dashboard five-item job row with responsive grid columns, visible
  focus treatment, and retained the existing plain button and Badge components.
- Added a card-like, responsive download-history layout with clear “任务记录” /
  “下载设置” anchors, an explicit page title, and accessible section names. The
  settings remain a single source of configuration state; no framework or
  dependency was added.
- A final audit found that dashboard jobs sort by `updated_at` while history pages
  sort by `created_at`; a summary-list index alone can target the wrong history
  item. **CROSS_PLATFORM_CHANGE_REQUIRED**: added a storage query and Tauri command
  that return the job's zero-based index in the exact history ordering, then route
  the detail link through that index. A SQLite regression fixture changes the two
  orderings deliberately and asserts the returned history positions.
- Centralized the dashboard Extension connection label mapping, preserved
  unknown as “状态未知”, and made its status action open the matching disclosure.
  Extension diagnostics are labeled as cumulative history, not current-session
  counts. Batch dates share field styling and constrain start/end dates.
- Replaced download-backend help that claimed a configuration change would not
  affect active jobs. It now warns that executor/transport rebuild can interrupt
  active tasks; no lifecycle behavior or shared runtime contract was changed.
- Existing shared React/CSS adjustments preserve their abstractions and use
  `CROSS_PLATFORM_REVIEW_REQUIRED`. The history-position command changes the
  shared Desktop command surface, so this correction is explicitly
  `CROSS_PLATFORM_CHANGE_REQUIRED` and is completed by the Cross-platform Owner.

### Verification and remaining work

- Targeted Desktop Node tests: PASS, 82/82 (`ui-state`, `ui-wiring`,
  `telegram-render`); wiring verifies Tauri registration and shared SQL query.
- `cargo test -p xarchive-storage --lib --no-fail-fast`: PASS, 77 tests,
  including the created-order versus updated-order page-position regression.
- `cargo test -p xarchive-desktop --lib --no-fail-fast`: PASS, 251 tests.
- `cargo fmt --all -- --check`: PASS. The initial check reported only rustfmt
  differences in the newly edited Rust files; `cargo fmt --all` was applied and
  the check rerun successfully.
- `npm run check --workspace desktop`: PASS; the existing mixed static/dynamic
  Tauri API import warning remains.
- `node scripts/docs-audit.mjs`: PASS. `git diff --check`: PASS. Full workspace
  regression was not run because the targeted storage, Desktop module and
  frontend lanes cover the affected query/command/UI path.
- WSL2 environment: Edge executable is visible through `/mnt/c`, but this session
  did not launch it. No artifact-bound Windows-owner GUI session, target build,
  or authorized account is available. Browser rendering, ordinary/maximized and
  minimum window sizes, long content, empty state, 21-task page transition,
  20+1 pagination, date picker, and DPI behavior remain `WINDOWS_VERIFICATION_PENDING`.
- Triage: the first full storage run exposed two incorrect expectations in an
  existing fixture with intentionally different created/updated ordering; they
  were corrected to the verified `created_at DESC, id DESC` positions, and the
  rerun passed. No product assertion was weakened.

### Windows handoff requirements

Windows Owner must checkout handoff commit `a3b7870`, build a fresh Full artifact
from that exact revision, and record artifact SHA-256. Execute the current
WQ-DL-01..08 prerequisites plus the new
`WQ-UI-CONSISTENCY-01` row in `docs/validation/windows-queue.md`. Validate date
entry with a controlled fixture only; do not enter real account credentials,
send Telegram test messages, or delete saved credentials for this UI pass.
Existing historical Windows evidence does not close this changed UI scope.

Next Owner: Windows Platform Owner for fresh-artifact rendering and native
interaction validation.
Do not mark the feature complete until the exact-revision Windows items are
reconciled.

## Download history and dashboard continuation — 2026-10-06

State: `CROSS_PLATFORM_IN_PROGRESS`. Branch:
`cross-platform/automatic-pairing-reconcile-20261002`. Source commit:
`2e3d738eb6833d2c9b88f5f64b911a342d9470e5`. Formal handoff revision for this
Linux batch: `72762cd97247b881180a853b76714d29a543c28d`, pushed to
`origin/cross-platform/automatic-pairing-reconcile-20261002`. Current Owner:
Cross-platform Owner. The tracked tree is clean at the handoff revision; no
formal Windows acceptance is made by this record. The Windows Owner must build
from `72762cd`, never from the pre-fix baseline `2e3d738` or a copied working
tree.

### Implemented in this increment

- Added migration `0014_download_task_metrics.sql`, typed download metric and
  paginated-job models, paginated storage queries, metric persistence with
  stale-attempt fencing, and storage tests for pagination and fencing.
- Added Tauri commands for paginated task history and per-job download metrics.
- Wired the Downloads page with 20-item pagination, archive-directory controls,
  persisted-metric display, and navigation from dashboard task summaries;
  removed the storage panel from Settings while preserving its other controls.
- Runtime executor instrumentation is **not implemented**. UI must treat
  unavailable historical or runtime metrics as unavailable; do not infer
  duration or speed from unrelated task timestamps.
- Added explicit source-contract regression coverage for 20-item pagination,
  page offsets, dashboard "show all" navigation, and job-detail metric lookup.

### Verification on the pre-handoff working tree

- `cargo test -p xarchive-storage --lib --no-fail-fast`: PASS, 76 tests.
- `cargo check -p xarchive-desktop --all-targets`: PASS.
- `npm run check --workspace desktop`: PASS, with the existing Tauri API
  mixed static/dynamic import warning.
- `npm test --workspace desktop`: PASS, 216 tests after updating the UI wiring
  assertions to follow the storage/archive-directory controls to Downloads.
- `cargo fmt --all -- --check`: PASS. Rustfmt formatting changes affect the
  five listed Rust files only; no executor metrics contract was implemented.
  formatting.
- `git diff --check`: PASS. Full repository regression was not run; the change
  is limited to focused UI assertions and handoff/validation documentation.
- Windows native GUI, directory picker, and real download backend validation
  remain `BLOCKED` in this WSL2 session and `WINDOWS_VERIFICATION_PENDING` for
  the Windows Owner; see WQ-DL-01..08 and manual steps below.

### Goal continuation — 2026-10-06

- Final Linux checks on the handoff source: Desktop Node tests PASS (216/216);
  Desktop Vite production build PASS (exit 0; existing mixed static/dynamic
  Tauri API import warning); `cargo test --workspace --lib --no-fail-fast` PASS
  (see recorded workspace log for package-level counts); and
  `cargo fmt --all -- --check` PASS. `node scripts/docs-audit.mjs` reports PASS.
- `cargo clippy --workspace --all-targets -- -D warnings` FAIL: the
  `xarchive-desktop` target triggers `clippy::useless_conversion` under
  `-D warnings` at `desktop/src-tauri/src/websocket_transport.rs:482` on the
  existing `CloseFrame` conversion, outside the files changed in this batch.
  No unrelated product edit was made; track this as a separate Linux follow-up.
  Full repository regression was not run.
- In WSL2, `cargo test -p xarchive-storage --lib --no-fail-fast` passed (76
  tests), `cargo check -p xarchive-desktop --all-targets` passed,
  `cargo fmt --all -- --check` passed, and `npm run check --workspace desktop`
  passed with the existing mixed static/dynamic Tauri API import warning.
- The desktop Node suite was rerun after moving the stale storage and
  archive-directory source assertions to the Downloads page: PASS (216 tests).
  Full repository regression was not run.
- `git diff --check` passed. No Windows acceptance was attempted: this is WSL2
  with GUI/Windows command bridges, but no artifact-bound Windows-owner session
  or authorized test account. WQ-DL-01..08 remain pending and are explicitly
  covered by P1–P8 manual steps in `windows-manual-steps.md`.
- Executor attempt metric wiring remains deferred pending an actual shared
  contract review. The current event surface does not define enough approved
  semantics to safely populate attempt-scoped timestamps/bytes; no metrics are
  inferred and no executor contract was changed in this continuation.
- The Linux-owned implementation and verification batch was committed and pushed
  as `72762cd97247b881180a853b76714d29a543c28d` on the branch above. The tracked
  working tree was clean at that handoff revision. Windows native acceptance
  remains pending and must use a fresh artifact built from that exact revision.

### Remaining work and ownership

1. Cross-platform Owner: keep executor attempt metric instrumentation deferred
   until the shared event/metrics contract is reviewed. It is not a prerequisite
   for the completed download-history UI handoff; do not infer timestamps,
   duration, bytes or speed from job timestamps.
2. Windows Platform Owner: perform WQ-DL-01..08 on a fresh artifact built from
   `72762cd97247b881180a853b76714d29a543c28d`, recording a separate result for
   every queue row. This Linux batch makes no Windows acceptance claim.

Current Owner: Windows Platform Owner for native artifact validation. Windows
implementation/GUI verification remains pending; do not mark this feature
complete until the shared implementation, Linux checks and subsequent Windows
queue are closed.

## Cross-platform batch — fd7d834 integrated + 4 non-Windows fixes — 2026-10-06

State: `READY_FOR_WINDOWS`. Branch:
`cross-platform/automatic-pairing-reconcile-20261002`. Merge revision:
`6afb351` (merge of `fd7d834ceaae2fa72bd3eb7d17987d0e02622cf6` into
`5c3efb79d2c7ffe3c84fe1f33821cd94b6c77a49`); this handoff commit on top adds
the cross-platform follow-ups below. Current Owner: Cross-platform Owner.
Next Owner: **Windows Platform Owner**.

### Integrated Windows return (fd7d834, no conflicts)

- Merged `origin/codex/windows-validation-5c3efb79` (`fd7d834`) with `--no-ff`.
  Brings Windows-only PAC adapter repair `44e60e3`, Full `2b98952` build +
  validation docs, and user manual feedback with two scoped FAILs.
- `44e60e3` review: touches only
  `desktop/src-tauri/src/system_proxy_resolver.rs` (a `#[cfg(windows)]`
  module). No shared abstraction, schema, protocol, helper, or dependency
  changed — no `CROSS_PLATFORM_REVIEW_REQUIRED` approval needed for it.
- Requested reconcile per `docs/development/cross-platform-validation.md`
  §16 remains not applicable: that file is navigation-only and has no §16;
  ownership/Git-handoff/validation-policy sources apply instead
  (`git-platform-handoff.md` §16 revision template used).

### Cross-platform follow-ups completed (no Windows environment needed)

All three feedback items triaged; narrow Linux-owned repairs implemented:

1. **WQ-FULL-STATUS-01** (sidebar/panel disagreement + stale port):
   `browser_connection` combines live WebSocket socket state with a 30s
   Named Pipe freshness window, while the panel shows `websocket_*` live
   state — the same snapshot can legitimately disagree after bootstrap
   activity ages out. `save_network_settings`/`set_use_aria2` rebuild the
   executor + transport (possibly a new port) without refreshing the panel.
   Fixes: status copy now names both sources and points at `websocket_*`
   (`commands.rs`); both save handlers call `refreshExtension()` after
   success (`main.jsx`); wiring regression added (`ui-wiring.test.mjs`).
   Full semantic unification (single canonical source) is deferred as
   `CROSS_PLATFORM_CHANGE_REQUIRED` design — needs Windows input on which
   source is authoritative for bootstrap-only activity.
2. **WebSocket close-within-3s FAIL** (`CROSS_PLATFORM_REVIEW_REQUIRED`):
   `handle_websocket_connection` broke out of the loop on `Message::Close`
   without replying; tungstenite queues the close echo on `read` and only
   sends it on the next `read`/`flush`. The peer therefore never saw a
   graceful close. Fix: reply + flush before break, per RFC 6455 §7.1.2.
   Regression: `authenticated_connection_routes_a_browser_request` now
   asserts the server echoes `Message::Close`.
3. **WQ-DL-01/02 cancel attribution**: `production.rs::download_v2` used one
   `"archive download cancelled"` string for both an executor-token trip
   (settings-change rebuild counts) and a worker `Cancelled` event, so triage
   could not separate them. Split into `"interrupted by executor
   cancellation"` (our shutdown) vs `"cancelled by worker"` (worker decided).

### Linux verification on the merged + fixed tree (new-tree evidence only)

- Environment: Linux WSL2 Ubuntu 26.04.1, Rust 1.98.0, Node v26.7.0.
- `cargo test -p xarchive-desktop --lib`: 251/251 PASS (incl. 13/13
  websocket_transport with the new close-echo assertion).
- `cargo test -p xarchive-protocol --lib`: 28/28 PASS.
- `desktop` Node suite: 215/215 PASS (incl. new save-refresh wiring test).
- `node scripts/docs-audit.mjs`: PASS; `git diff --check`: PASS.
- Windows-native build/package/GUI/DPI/keyboard, Full workspace regression,
  installers/releases, real external services: NOT_RUN (incremental scope;
  old-tree results not promoted). `44e60e3`'s 6 extra module tests are
  `#[cfg(windows)]`-gated native fixtures and cannot run on Linux; the 251
  vs 257 delta is expected, not a regression.

### Windows work required (all BLOCKED/NOT_RUN items, none claimed PASS)

- Rebuild Full from this handoff revision; revalidate WQ-FULL-STATUS-01 with
  the new refresh behavior (dedicated browser profile, exact rebuilt Full;
  connect, wait >30s, compare browser/sidebar/WebSocket panel; change
  settings with no active job; verify port + refreshed UI).
- Re-run the controlled WebSocket close probe against the fixed transport;
  confirm close completes within 3s.
- Reproduce WQ-DL-01/02 per mode with the split cancel messages; record job
  ID, mode, worker stderr/event code, cancellation source, final state.
- Remaining: isolated Registry/PAC/WPAD actual-egress M13 (WQ-PROXY-15/16,
  incl. loopback implicit-bypass risk); full DPI/keyboard/busy matrix
  (M10/P6, WQ-PROXY-11/17, WQ-DL-06); fresh Full/real-download/browser/
  Telegram acceptance; Credential Manager ignored test; MSI/NSIS/signing
  NOT_APPLICABLE (portable Full only). Release remains blocked by the
  user-observed FAILs until repaired + revalidated.

---

## Full 2b98952 user manual return — 2026-10-06

[Exact manual results and diagnosis](../validation/windows-full-2b98952-feedback.md): user reports first automatic browser connection/task creation PASS scoped; re-detect/sidebar/current-port consistency FAIL; gallery-dl and aria2 download completion FAIL user-observed. Running Full executable hash verified. Restart/reconnect and cause-isolated download reproduction remain NOT_RUN; existing historical and scoped build results preserved.

Next Owner **Cross-platform Owner** for status-source semantics and configuration-change/executor/transport lifecycle policy (`CROSS_PLATFORM_CHANGE_REQUIRED`, narrow repairs may instead require review). Windows retains native reproduction and exact-build revalidation. State `WINDOWS_VERIFICATION_PENDING`; release blocked by these failures. Documentation input `a104000`; build source `2b98952`, implementation `44e60e3`, Linux handoff `5c3efb79`, return branch `codex/windows-validation-5c3efb79`; handoff revision is the commit containing this entry. Tracked tree clean after commit; local untracked/user data preserved.


## Full package continuation — 2026-10-06

State: `WINDOWS_VERIFICATION_PENDING`. Current Owner Windows Platform Owner; next **Cross-platform Owner** for Git integration/shared WebSocket close review. Source/build/validation `2b98952aeaa717899ebcd13c09f058a28e998e73`; implementation `44e60e369b5c57d3ed66b46fb610dc906a45780f`; return branch `codex/windows-validation-5c3efb79`. Documentation handoff is the commit containing this entry; tracked tree clean after it, local untracked data/artifacts preserved.

Canonical fresh Full portable ZIP built, SHA `06ab9d7973a413f2bbd28d7c81dd83d24daa2e77384f751714c7a4f7affa1e11`; dev candidate, not release or MSI/NSIS. Rust 512 PASS/1 ignored, Node 214+52 PASS, Python 61 PASS; package/ZIP integrity and real bundled component/startup/Sidecar/bootstrap/auth/current-size GUI/download keyboard/restart subsets passed. Controlled WebSocket close-within-3s FAIL retained; investigate shared close/drain behavior under `CROSS_PLATFORM_REVIEW_REQUIRED`, no shared code changed. Real archive/browser automatic reconnect/Telegram/PAC/DPI and remaining lifecycle acceptance NOT_RUN with prerequisites in [exact Full results](../validation/windows-full-2b98952-results.md). [Install/manual continuation](../validation/windows-full-2b98952-manual.md). Windows retains manual/native acceptance after reconciliation.

---

The previous return below identifies the implementation ancestry; this Full continuation is the active artifact state.

## Windows 5c3efb79 return — 2026-10-06

State: `WINDOWS_VERIFICATION_PENDING`. Current Owner: Windows Platform Owner.
Next Owner: **Cross-platform Owner** for Git integration/review; Windows retains native acceptance.

- Input branch: `cross-platform/automatic-pairing-reconcile-20261002`.
- Cross-platform input/handoff: `5c3efb79d2c7ffe3c84fe1f33821cd94b6c77a49` (includes `344ca10`, reviewed `8f7fde6` / `8e0169a`). Fetch preceded checkout; no direct sync.
- Return branch: `codex/windows-validation-5c3efb79`.
- Windows implementation/validation: `44e60e369b5c57d3ed66b46fb610dc906a45780f`.
- Documentation handoff: the commit containing this entry / return branch HEAD. Tracked tree clean after commit; existing local untracked dependencies/data/artifacts preserved.

Windows-only adapter now distinguishes configured/failed PAC and WPAD from loaded scripts, applies scheme-specific environment precedence and uses explicit WinHTTP PAC execution. Shared predicate/contracts/dependencies unchanged.

Results: Desktop module 257 PASS / 1 ignored; native WinHTTP PAC fixtures and client/child boundaries PASS scoped; fresh debug native build/startup/Settings/proxy summary PASS scoped. Initial module FAIL retained with Python prerequisite and loopback assertion details. WinHTTP implicit loopback DIRECT despite throwing PAC remains an integration risk; fixture PASS does not close WQ-PROXY-15/16.

Fresh executable SHA-256: `660388A7F828E771B8B8B851A238177F3C6CA6210A9CF7852D5616278C4174E8` (debug, not Full).

[Exact results, capability and manual queue](../validation/windows-5c3efb79-results.md).
Current queue: [windows-queue.md](../validation/windows-queue.md).
History: [windows-validation-history.md](../validation/windows-validation-history.md).

Cross-platform follow-up: integrate/review Windows adapter; decide/document implicit-bypass acceptance. A shared contract change, if needed, requires `CROSS_PLATFORM_CHANGE_REQUIRED`; no shared change occurred here.
Windows follow-up: isolated Registry/PAC/WPAD actual-egress M13; remaining DPI/keyboard/busy matrix; fresh Full/real-download/browser/external-service acceptance. All remain NOT_RUN/pending with explicit prerequisites in the batch record. No whole-row Windows PASS or WINDOWS_BLOCKING claim.

Requested cross-platform-validation §16 is absent (navigation-only); used linked ownership/validation rules and git-platform-handoff §16 revision template.

---

Earlier checkpoints below are historical; only the current batch above defines active ownership/status.

## Windows 130affaf validation return

State: `CROSS_PLATFORM_REVIEW_REQUIRED`; full platform acceptance remains `WINDOWS_VERIFICATION_PENDING`.
Input branch `cross-platform/automatic-pairing-reconcile-20261002`, exact input/handoff `130affafdff512934d7c135b3eb61a2344d27b10`.
Return branch `codex/windows-validation-130affaf`. Shared fixture repair `8f7fde61b4fd2a16c9f96444990cf8fcb57302a2`; shared Toggle Enter repair/final build source `8e0169a83313eec98b57a793d71254689c4fcc1d`. Return revision is the documentation commit containing this entry.
Current Owner at execution/return: Windows Platform Owner; next Owner: Cross-platform Owner for Git reconciliation and review. Windows retains remaining native/Full/manual acceptance. Tracked tree clean before Git alignment; untracked local Windows data preserved; no direct sync.

Native proxy 37/37, core proxy 27/27, Python protocol/entrypoint 27/27 and supervisor 11/11 PASS. Rust protocol at input FAIL 27/28: shared JSONL loop still used a POSIX path; narrow fixture instantiation repair -> 28/28 PASS. Frontend targeted 79/79 at input, 80/80 after Enter repair. Fresh Windows build/startup and independent packaged worker five-capability/download_started probe PASS scoped; Full package/actual download completion NOT_RUN.

New download page navigation, Windows aria2 control presentation and Space persistence PASS on initial 8f7fde6 artifact; Enter FAIL against P6. 8e0169a final artifact retains true after restart and Enter switches/persists false PASS scoped. Remaining Settings navigation/GUI checks BLOCKED / COMPUTER_USE_UNAVAILABLE after two activation failures; full DPI/busy/keyboard/real aria2 acceptance remains open.
Final Desktop SHA256 `3A8CC8AFD3EEA82259F001B62754E01FB97B4C950BDFE7F745AABCE86D77EC46`; worker SHA256 `2098750E0F61A8BD1122FDD1CB22DE8CF5EA4EAE8BD378ED1A54C99E9CB15993`. Detailed commands, identities, original failures, environment and manual queue: [batch record](../validation/windows-130affaf-results.md), local evidence `validation-artifacts/windows-130affaf/`.

CROSS_PLATFORM_REVIEW_REQUIRED: integrate/review both small shared repairs. Native PAC static finding: adapter tests config.pac.is_some(), but official failed download yields pac=None while retaining pac_url/ErrorDownload, so the false boolean defeats the new fail-closed guard; WPAD states/evaluation distinction need adapter-level review. Actual failed-PAC/egress test remains NOT_RUN; do not promote helper PASS to runtime acceptance. Prior timeout/ACL/reconnect/advisory items remain open at original identities. Next Windows checks use reviewed source, controlled isolated PAC/WPAD fixtures and P6/M recipes.

---


## Download settings page and proxy UI continuation — 2026-10-05

State: `READY_FOR_WINDOWS`. Branch:
`cross-platform/automatic-pairing-reconcile-20261002`, on top of handoff
`fa46a53`. Working tree is committed; there is no uncommitted state. Current
Owner: Cross-platform Owner. Next Owner: **Windows Platform Owner**.

### Cross-platform implementation

- Completed the settings render repair and UI polish carried in the working tree:
  proxy diagnosis form now uses the shared form wrapper, long proxy values wrap
  safely, explanatory status is not presented as a successful route, backend
  coverage clauses are separated, and the Bootstrap panel has local spacing.
- Added the dedicated `内容下载` page and sidebar navigation. The existing
  `use_aria2` setting and Tauri command remain the source of truth; aria2 manager
  controls are shown only on Windows, while other platforms receive an explicit
  explanation. Settings retains the Sidecar gallery-dl path controls.
- Added regressions for page render/platform branches and sidebar/prop wiring.
  `icon.jsx` was not changed: the proposed Extension path was not geometrically
  verified and must not be inferred correct.

### Linux verification (this batch, on the merged and committed tree)

- Desktop targeted render/wiring/state tests: 79/79 PASS.
- Desktop Node suite: 213/213 PASS.
- Desktop Vite production build: PASS; existing mixed static/dynamic Tauri API
  chunk warning remains informational.
- `cargo test -p xarchive-desktop --lib`: 251/251 PASS.
- `node scripts/docs-audit.mjs` and `git diff --check`: PASS.
- Windows-native build, packaged artifact validation, WebView2 GUI/DPI/keyboard,
  persistence across Windows restart, and real aria2/process behavior: **NOT_RUN**.

Environment: Linux WSL2 (Ubuntu), Linux Rust target `x86_64-unknown-linux-gnu`;
Windows PowerShell interop is present, but no Windows Tauri artifact or project
WDIO/Tauri driver process was available to bind to this batch's source. This does
not establish Windows product failure. No Windows execution is claimed PASS. Follow
`WQ-DL-01..08`; WQ-DL-06 and its reproducible steps in
[`../validation/windows-manual-steps.md`](../validation/windows-manual-steps.md)
now explicitly cover navigation, aria2 platform UI, DPI, keyboard and persistence.

### Next owner / handoff

Windows Platform Owner: build from the committed source SHA of this handoff and
execute the Windows queue, beginning with WQ-DL-06 UI/navigation acceptance and
the applicable runtime rows. No `WINDOWS_BLOCKING` is identified; remaining
checks are deferred Windows-owned validation and do not block independent
cross-platform work.

---

## Bypass wildcard parity and non-Windows completion — 2026-10-05

State: `READY_FOR_WINDOWS`. Branch: `cross-platform/automatic-pairing-reconcile-20261002`,
on top of the reconciled 6cf4cc8 handoff `0fec592`. Current Owner: Cross-platform Owner.
Next Owner: **Windows Platform Owner**.

One further product defect was found and fixed while completing the Plan's
non-Windows scope. `ProxyBypass::matches` documented `*.domain` support, but
`matches_host` only stripped a leading dot, so `*.example.com` degraded to a
literal comparison and **silently matched nothing**: a user who typed the
wildcard spelling into `NO_PROXY` or a bypass list got traffic proxied that they
believed was excluded, with no error anywhere. The two spellings are now
distinct rather than normalized — `.domain` covers the apex and its subdomains,
`*.domain` covers subdomains only — and the doc comment was corrected, since it
also claimed a bare hostname matches its subdomains, which the code never did.

The Plan's remaining completion criteria were audited rather than assumed. Both
validators use the host's own `is_absolute`; credential redaction is applied on
every proxy-bearing surface and aria2 logs no proxy value; `Manual` reaches the
child boundary through the `Set` path and `Direct` through `ClearProxyEnvironment`.

Linux validation: `cargo test --workspace` (21 targets, xarchive-core proxy 27),
workspace all-target Clippy with `-D warnings`, `cargo fmt --check`, the Sidecar
pytest suite, the Desktop Node suite, the Vite build, the docs audit and
`git diff --check` all PASS. The wildcard tests are mutation-checked: disabling
the `*.` branch fails them.

`WQ-PROXY-18` and manual step M15 cover the wildcard behavior, which needs a real
Windows bypass list. Nothing in this entry was validated on Windows.

## Cross-platform reconciliation of the 6cf4cc8 return — 2026-10-05

State: `READY_FOR_WINDOWS`. Branch: `cross-platform/automatic-pairing-reconcile-20261002`.
Input/handoff `6cf4cc8`; reconciled return `d201deb2f69974025285b8068797ba31b2c714dd` from
`codex/windows-validation-6cf4cc8`, merged through Git. This entry is the handoff revision;
Windows must build from the exact SHA of the commit containing it.
Current Owner: Cross-platform Owner. Next Owner: **Windows Platform Owner** for native
runtime, manual and Full acceptance. Platform acceptance remains
`WINDOWS_VERIFICATION_PENDING`; nothing in the returned record was upgraded.

Both returned repairs are integrated and reviewed:

- `dc5ef1f` — the Windows adapter compile repair. Accepted: these are the compile
  errors Linux could not detect, and the Windows evidence is the only source for
  them. The module still cannot be compiled on this host.
- `297a237` — the shared Settings render repair. Accepted, and it fixes a **real defect
  introduced by the proxy batch**: `proxySystem`, `proxyDiagnoseUrl` and
  `setProxyDiagnoseUrl` were never passed from `main.jsx`, so the page could not render
  the resolver summary or hold the diagnosis URL. Its React render regression test is
  kept. This also shows the Linux gap that let it through: only pure `ui-state.js`
  helpers were covered, never an actual render.

Follow-ups closed here:

- **Platform-valid protocol fixtures** (`CROSS_PLATFORM_REVIEW_REQUIRED`). Both validators
  use the host's own `is_absolute`; the hard-coded POSIX `/tmp/job-1` was the fixture's
  defect, not the validator's. Rust and Python now derive a host-absolute staging
  directory. Verified directly that `/tmp/job-1` is *not* absolute under
  `PureWindowsPath` while the new fixture is, and that a relative path is still rejected
  on both flavours. No validator relaxed. A positive "host-absolute is accepted"
  assertion was added, because a validator rejecting everything would have satisfied every
  original assertion.
- **Fail-closed PAC fall-through** (`CROSS_PLATFORM_CHANGE_REQUIRED`). The official
  resolver falls through to `DIRECT` when a script cannot be obtained or evaluated; that
  is indistinguishable from a deliberate `DIRECT` and would send corporate traffic out
  unproxied. The adapter now consults the PAC state and refuses that case. The rule is a
  platform-independent function so it is Linux-testable, and an unrecognized future state
  name is refused rather than assumed safe. **This is the one behavior change in the
  batch and it is shared, not Windows-only.**
- **Capability copy.** `system_proxy_supported()` no longer hard-codes `false` and its
  note no longer claims the native resolver is still to come. The settings test asserts
  the platform invariant instead of the stale literal.
- **WQ-PROXY-08 wording.** It demanded per-URL child routing while `WQ-PROXY-12`
  deliberately refuses a PAC child; it now scopes to static/environment/manual and
  cross-references the refusal.

Linux validation for this reconciliation: `cargo test --workspace` (21 targets ok,
Desktop 251, protocol 28), workspace all-target Clippy with `-D warnings`, `cargo fmt
--check`, the Sidecar pytest suite (61), the Desktop Node suite (209), the Vite build,
the documentation audit and `git diff --check` all PASS. The PAC refusal rule was
mutation-checked: reverting the allow-list fails its tests.

Not performed and not claimed: any Windows check. `WQ-PROXY-01`..`17`, the protocol
fixture rerun and M0..M14 all remain `WINDOWS_VERIFICATION_PENDING`, including the
controlled failing-PAC run the new rule needs. Prior extraction-timeout, confirmation
ACL and reconnect items stay open at their original artifact identities.

## Windows 6cf4cc8 validation return — 2026-10-05

State: `CROSS_PLATFORM_REVIEW_REQUIRED`; platform acceptance remains `WINDOWS_VERIFICATION_PENDING`.
Branch: `codex/windows-validation-6cf4cc8`. Input/handoff `6cf4cc8da25e0925c555cba2aaeb7667ea353414`.
Windows implementation repair `dc5ef1f2503dbbcadcdae5bec6bb169480e2e25b`; shared UI repair/validation build source `297a237aa1f91339c63870f93b1bb2e350b9c2a0`.
Return revision: Git documentation commit containing this entry. Current Owner at return: Windows Platform Owner; next Owner: Cross-platform Owner for Git integration/review and shared fixture/policy/copy follow-up. Windows retains native/manual acceptance.
Tracked tree clean before alignment; existing untracked Windows data retained. Git fetch and exact checkout completed; no direct sync. Old optional-download uncommitted wording below is superseded by committed 3f9cd1f in this handoff.

Input native compile FAIL (three Windows adapter compile errors), repaired on Windows. Native proxy 33/33, core proxy 24/24, production integrity 6/6, supervisor 11/11 after explicit Python path PASS. Rust protocol 27/28 and Python protocol 20/21: Linux absolute-path fixtures FAIL on native Windows; no validators weakened. Frontend targeted 75/75 PASS after Settings missing proxy props repair. Actual React test reproduces proxySystem ReferenceError before fix and passes afterward. Fresh native build and scoped Settings/expanded proxy GUI PASS at 297a237; full DPI/keyboard/persistence NOT_RUN. Fresh independent packaged worker five-capability/download_started PASS scoped; actual download completion/Full package NOT_RUN.

Desktop SHA256 `995930EE5B49345D2CBBC2C5CF28825EE1154F854E166E06595886F85909D56A`. Full evidence, earlier artifact hashes, tooling failures, commands and manual prerequisites: [batch result](../validation/windows-6cf4cc8-results.md). Local evidence `validation-artifacts/windows-6cf4cc8/`.

Cross-platform follow-up: review shared UI repair, make protocol fixtures platform-valid; review PAC/WPAD failure fall-through DIRECT against fail-closed policy; reconcile legacy PAC unsupported copy and per-URL child queue wording with deliberate PAC child refusal. Static policy concern is not a runtime PAC FAIL. Prior archive timeout/confirm ACL/reconnect/advisories remain open at their original identities. No full-regression, actual proxy-route, real-download or Telegram acceptance claimed. Manual continuation: current proxy M recipes and download queue, with fresh reviewed Full artifact, controlled proxy/VM fixtures and authorized external services.

---


## System proxy Batch B — ordered per-URL resolution and the Windows OS resolver — 2026-10-05

State: `READY_FOR_WINDOWS`. Branch: `cross-platform/automatic-pairing-reconcile-20261002`.
Source revision `f57c4b2` is the previous handoff; this batch is the commit
`fbe3116b4fc1e64233a2185ae3ef2d1e8da60f1e` on top of `3f9cd1f`. Owner:
**Cross-platform Owner (Linux)**; the next owner is the **Windows Platform
Owner**. Windows must build from this exact commit.

### Scope

- `crates/xarchive-core/src/proxy.rs` gains the ordered contract:
  `ProxyCandidate` (`Http` / `Socks` / `Direct`), `ProxySource`, and
  `ProxyResolution` with a `reason` that keeps a failure cause instead of
  degrading it to a generic message. An empty candidate list is a policy
  failure, never a direct route. `ProxyBypass` implements the usual `no_proxy`
  matching rules.
- `desktop/src-tauri/src/system_proxy_resolver.rs` (new, `#[cfg(windows)]`) wraps
  `microsoft/os-proxy-resolver`, pinned to commit `796b027c9361bb407f2a8d9d79c56b2dc4a42ee2`
  because the crate is **not published on crates.io**. A backend-less build
  (`default-features = false`) is used so PAC/WPAD evaluation is delegated to
  WinHTTP and no embedded PAC engine or `unsafe` code enters the build.
- The environment resolver now honors `NO_PROXY` and separates the HTTP and HTTPS
  variables per URL instead of taking the first variable for every destination.
- `ProxyHttpClient` caches per candidate and per resolver generation, so a system
  proxy change invalidates cached clients. `candidates_for` returns the ordered
  list; the aria2 release download walks it because that GET is verified against
  the release digest. Telegram takes the first candidate only, because retrying a
  send through another proxy could duplicate it.
- The settings page reports the resolver, the PAC state, the static and bypass
  values, and the ordered candidate list, all redacted, and accepts a target URL
  for route diagnosis.
- `reqwest` gained the `socks` feature so a PAC result naming SOCKS is usable
  rather than a reason to refuse the policy.
- **Child-process coverage is now enforced, not assumed.** gallery-dl and aria2
  read proxy environment variables once, so they cannot evaluate a per-URL PAC or
  WPAD policy. Before the Sidecar starts, the executor asks the resolver which
  policy is active: an environment or static system policy is handed over as an
  inherited environment, while a PAC/WPAD policy (or an unresolved one) is
  **refused with `PROXY_POLICY_NOT_APPLICABLE`**. Without this the child would
  have silently connected direct, bypassing the policy. The settings page and the
  route diagnostic both report the answer as `child_coverage`.

### Validation performed here

`cargo test --workspace`, workspace all-target Clippy with `-D warnings`,
`cargo fmt --all --check`, the Desktop Node suite, the Desktop Vite build, the
documentation audit, and `git diff --check` all pass. See the commit message for
the counts.

### Explicitly not validated here

The Windows adapter **was not compiled**: only `x86_64-unknown-linux-gnu` is
installed, and the official resolver cannot build on a non-Windows target without
a PAC engine. The PAC/WPAD behaviour, the per-URL routes of the real transports,
the DPI and keyboard matrix, and the credential-leak sweep are all
`WINDOWS_VERIFICATION_PENDING`; see the Batch B table in
`docs/validation/windows-queue.md` and the manual steps.

## Optional download mode (`use_aria2`) — 2026-10-05

State: `READY_FOR_WINDOWS`. Branch: `cross-platform/automatic-pairing-reconcile-20261002`,
based on `16beade`. This batch is uncommitted in the Linux working tree; no commit
has been created yet, so the branch head is unchanged. Owner: **Cross-platform
Owner (Linux)**; after the commit and push the next owner is the **Windows Platform
Owner**.

### Scope

`use_aria2` becomes an optional configuration flag on `DownloadConfig` (default
`false`). When it is off, gallery-dl performs the media byte download itself and
aria2 never starts; when it is on, the existing extraction → `MediaTransferPlan` →
aria2 path is used unchanged. The two backends are never mixed within one Job.

This is a shared cross-platform protocol change (`CROSS_PLATFORM_CHANGE_REQUIRED`
applies to the contract; Windows retains native runtime validation):

- v2 `SidecarV2Command` gained an optional `staging_dir` field that only the new
  `download` command may carry, and `validate` requires it to be a non-empty
  absolute path; any other command carrying it is rejected.
- New `DownloadStarted` / `DownloadCompleted` events and the
  `DownloadedMediaFile` / `DownloadResult` payloads. `download_completed` must
  carry `download`; the payload may not ride on any other event.
- `download_media` is now a **required** capability (5 total). A worker that does
  not advertise it fails the handshake; there is no fallback path.
- Rust, Python `worker_v2`/`extraction`/`protocol_v2`, both JSON Schemas, the
  shared fixtures, and the supervisor handshake fixture were updated together.

### Rust behavior

`execute_v2_archive` routes on the flag: `true` → `execute_aria2_archive`
(unchanged), `false` → `execute_gallery_dl_archive`. The latter sends `download`,
waits for `download_completed`, cross-checks the tweet identity, and then
`verify_downloaded_files` re-anchors every reported relative path under the job
staging directory, rejects non-regular files, and compares the on-disk length to
the reported size before producing `DownloadFile`s. An extraction that lists media
but produced no file is an error rather than a metadata-only archive. When the flag
is off, `runtime::executor_config` resolves `aria2_program` to `None`, so the aria2
process path is unreachable.

### Python behavior

`build_download_command` runs gallery-dl for real (`--directory`, deterministic
`{num:>02}.{extension}`, `--write-info-json`) and defensively refuses
`--skip-download`/`--dump-json`/`--resolve-json`/`--simulate`.
`DownloadRunner` empties the staging directory first, runs the child with the
existing cancellation/timeout handling, recovers the extraction result from the
`info.json` gallery-dl wrote, pairs sorted media files with the extracted media
indexes, removes the metadata before reporting, and validates the result before
emission.

### Frontend

`AppStatus` exposes `use_aria2`; a new `set_use_aria2` command persists the choice
and rebuilds the executor configuration. The Settings page gained a
"媒体传输方式" section with a toggle.

### Linux validation (all executed on this tree)

- `cargo test --workspace`: 21 test targets, 0 failures (desktop 234,
  `xarchive-protocol` 28).
- `cargo clippy --workspace --all-targets -- -D warnings`: 0 issues.
- `cargo fmt --all -- --check`: clean.
- Sidecar `pytest`: 61/61 (includes new `download` command validation, download
  result validation, command-shape, runner, and worker-event tests).
- Sidecar `compileall`: clean.
- Desktop Node tests: 203/203. Extension Node tests: 52/52.
- Desktop `vite build`: success. `scripts/docs-audit.mjs`: PASS.
- `git diff --check`: clean.

### Windows-only work (not performed here)

Eight queue rows `WQ-DL-01..WQ-DL-08` were added to
[`../validation/windows-queue.md`](../validation/windows-queue.md) with manual
steps in [`../validation/windows-manual-steps.md`](../validation/windows-manual-steps.md).
They cover the packaged-worker handshake, a real gallery-dl download and archive,
proving aria2 does not start, cancel/timeout process-tree behavior, Windows
staging containment and reparse protection, Settings rendering/persistence across
DPI, the aria2 path regression, and restart recovery. **None may be marked PASS from
Linux evidence, from the command shape, or from the unit/fixture tests.**

### Next steps for the Windows Platform Owner

1. Commit and push this batch; build fresh artifacts from that exact commit.
2. Execute `WQ-DL-01` first: a stale packaged worker without `download_media` now
   fails the handshake, so verify the shipped worker advertises all five
   capabilities before attempting a download.
3. Run `WQ-DL-02`/`WQ-DL-03` together, then the remaining rows in order.
4. Record redacted worker logs only; keep cookies and tokens out of shared evidence.

---

## Cross-platform reconciliation and handoff — 2026-10-05

State: `READY_FOR_WINDOWS`. Branch: `cross-platform/automatic-pairing-reconcile-20261002`.
Reconciled Windows return: `0aa8d14be1f3d4d3e5aac0886def850e9536f1b7`, based on
the prior UI source/handoff `ca25e5379302431a3130436896735b8be2bb4744`. This handoff
commit records Linux reconciliation and validation; no uncommitted state is included.
Current Owner after push: **Windows Platform Owner**. No shared production code was
changed in this reconciliation.

### Reconciled results and triage

- The return is documentation-only. Windows evidence is scoped: targeted UI tests
  47/47 and a fresh native `--no-bundle` build passed; current-size/maximized visual
  inspection, Sidecar Space/Enter, Extension navigation and refresh independence
  passed. It does **not** pass the full DPI, narrow-window, focus/hidden-Tab,
  busy/error or backend-effect matrix.
- The separate fresh Full artifact has package inventory/component-startup PASS
  only. On it, automatic browser connection, task creation, Telegram authentication
  and explicit Channel test receipt were reported PASS; the real archive attempt
  failed with `DOWNLOAD_TIMEOUT`, and a confirmation dialog reported ACL errors
  with action-unknown. No completed archive is evidenced.
- The Owner reports standalone use of the same packaged gallery-dl binary succeeded
  for the same URL and produced a readable image. This narrows investigation to
  invocation context, but does not prove whether arguments, working directory,
  environment/configuration or child-process handling caused the timeout. No
  task-scoped gallery stderr/progress was provided. Do not infer a shared defect or
  modify production behavior without independent reproduction.
- Automatic browser pairing and a real archive attempt in this Full package are
  **not the same acceptance** as the UI build. Keep the scoped PASS, archive FAIL,
  and queue-level Telegram delivery state distinct; in particular, an explicit
  Channel test receipt does not prove automatic archive/media delivery.
- Reconnect after Desktop restart required manual Extension “Reconnect”; manual
  reconnect passed, automatic recovery was observed failed without a measured
  recovery deadline. A stale displayed/actual port mismatch was observed separately
  and does not establish concurrent corruption.
- Route shared extraction diagnostics and confirmation call/capability review under
  `CROSS_PLATFORM_REVIEW_REQUIRED`; Windows Owner retains native reproduction and
  platform-specific queue execution. No `CROSS_PLATFORM_CHANGE_REQUIRED` is
  established.

### Linux reconciliation

The Windows return merge is documentation-only and preserves the original evidence
and artifact identities. Linux targeted UI regression, Desktop build, docs audit,
and diff hygiene are run on the reconciled tree and recorded with the final commit.
No Windows GUI/build/runtime result is claimed by this Linux batch.

### Next Windows handoff

Use this exact handoff commit and build fresh artifacts from it. Priority follow-up:
capture task-scoped redacted extractor arguments/stderr/progress and compare the
standalone versus application invocation; reproduce the confirmation-dialog ACL
failure and inspect the relevant capability path; verify successful archive/output
integrity, duplicate handling, automatic post-restart reconnect with timestamps,
and automatic Telegram archive/media delivery where authorized prerequisites exist.
Continue the remaining 100/125/150/200% DPI, narrow/wide, keyboard/focus/hidden-Tab,
busy/error/backend-effect settings matrix. Do not expose cookies, tokens, or other
credentials in shared evidence. Exact instructions and queue IDs are in
[`windows-full-ca25e53-manual.md`](../validation/windows-full-ca25e53-manual.md),
[`windows-manual-steps.md`](../validation/windows-manual-steps.md), and
[`windows-queue.md`](../validation/windows-queue.md).

---

## Windows ca25e53 visual validation return — 2026-10-05

State: WINDOWS_VERIFICATION_PENDING. Branch: codex/windows-validation-ca25e53.
Input/handoff/validation source: ca25e5379302431a3130436896735b8be2bb4744;
Cross-platform source: 4f119ca76694d4ec1063435d88bd33d66d9fae00.
Return revision: the Git documentation commit containing this entry.
Current Owner: Windows Platform Owner; next Owner: Windows Platform Owner for
remaining GUI acceptance; Cross-platform Owner reconciles this Git result and
continues existing advisory work. No production code or shared contract changed.
Tracked tree clean before checkout; local untracked dependencies/data retained.

Fresh Full follow-up: dist-portable/XArchive-full-validation-ca25e53-20261005; Desktop SHA256 37344cb7777152af1baf76eec85480e432e43ceaf44baae8ee31f8c598fe1b5e. Package inventory and component startup PASS scoped, real integrations NOT_RUN. See [Full manual recipe](../validation/windows-full-ca25e53-manual.md). This distinct Full build does not inherit the earlier GUI artifact PASS.

Scope: Targeted presentation tests and fresh native Desktop build/rendering.
PASS: node --test desktop/test/ui-wiring.test.mjs desktop/test/telegram-render.test.mjs
47/47; node desktop/scripts/build-tauri.mjs --no-bundle exit 0, including Vite
production build. Existing mixed static/dynamic Tauri import warning and MSVC
linker informational warnings retained. Full regression not run: only React/CSS
presentation/copy changed; Sidecar, shared Rust, lockfiles and workflows unchanged.

Artifact: target/release/xarchive-desktop.exe; SHA-256 d9457efe8154f165650d1bd18a49844aed9d7d19a37f8d6d6e12350980e67ccc.
Native environment: Windows 10.0.29680 x64, Node 24.19.0, Cargo 1.98.0;
local dev release channel. This is a fresh --no-bundle executable, not a Full package.
Evidence: validation-artifacts/windows-ca25e53/targeted-tests.log, native-build.log,
evidence.json, gui-disclosure-observation.txt, extension-refresh.png (local),
and inline Computer Use screenshots.

Scoped GUI PASS: current 1082x790 and maximized 1280x752 logical window captures;
concise collapsed summaries, shared Bootstrap/Telegram header spacing and
monochrome icon treatment, Extension puzzle icon; Sidecar and Extension expanded
status omit duplicate icons; detailed Sidecar/Telegram help remains in expanded
content; mouse expansion/collapse and Sidecar Space expand/Enter collapse;
Extension sidebar opens/expands/scrolls to matching panel; refresh leaves it open.
SQLite navigation also observed. Multiple Telegram/storage/Extension panels stayed
open independently. No credential/settings save or real message send performed.
DPI was not independently queried/changed (Owner previously reported 200%); these
window captures do not prove the full 100/125/150/200% matrix or a narrow breakpoint.

NOT_RUN/manual: full DPI/narrow-width matrix, all-panel Enter/Space and hidden Tab
order, focus visibility/navigation focus, fake-token masking/busy/error states,
and independent backend-effect checks for folding. Prior older-artifact GUI results
are not promoted to this changed presentation. Automation reported document-level
focus only, so rendered toggle behavior does not prove full focus acceptance.
Tooling: initial UIA Extension click landed on SQLite after maximize; first
coordinate attempt selected a 13x13 auxiliary screenshot and was rejected.
Recovered using the returned 1280x752 main screenshot; intended Extension jump
and refresh then succeeded. No product defect established or acceptance weakened.

Inherited remaining queue: cancel/shutdown fake-descendant subtree cleanup,
isolated upload=false release transfer/rehearsal and default-branch CodeQL, real
Telegram/Channel/archive acceptance. Deferred as unrelated to this presentation
change and existing Owner local/CI scope. Their prior states/evidence are retained.
No new CROSS_PLATFORM_CHANGE_REQUIRED or CROSS_PLATFORM_REVIEW_REQUIRED.
Cross-platform follow-up: reconcile this documentation return through Git and
continue unresolved Linux glib/WDIO advisory work; no shared implementation fix
requested by this batch.


---

## Cross-platform reconciliation — Windows return 52d8bc5 (2026-10-05)

Reconciled `origin/codex/windows-validation-aa8dabd` at
`52d8bc5a6c996d986c43e90cc574f81b8edf767c` into
`cross-platform/automatic-pairing-reconcile-20261002`. Input handoff:
`30bc96d1c5f69e0337c5928547ead131a6ea5aee` (containing
`aa8dabda5be8050c68ff472eb1090fca160a9082`); Windows implementation:
`39f54e5011b626827ee38b3ab06fadaf316b51b6`. Integration commit: `b937b5b`.
The Windows branch shared the earlier `aa8dabd` parent and did not contain the
later `30bc96d` handoff wording correction; merge preserved both histories.
No shared production implementation/contract change was made and no
`CROSS_PLATFORM_CHANGE_REQUIRED` is open.

### Reconciled Windows results (bounded to exact evidence)

- Release workflow hardening in `39f54e5`: trusted digests gate external asset
  execution/extraction; build/validation jobs have read-only contents and
  publication has a separate write-scoped job; inventory and hashes are rechecked
  before publishing, with no clobber. Isolated Windows Actions run 37255273960
  and native asset checks are recorded in
  [Windows history](../validation/windows-validation-history.md). This is not
  full production release acceptance.
- Sidecar packaged checks cover bounded burst/backpressure, matching cancel, full
  shutdown, EOF and worker exit PASS. Fake-descendant startup/subtree reclamation
  remains NOT_RUN because the fixture marker did not appear; no product defect
  was established.
- Settings GUI evidence is scoped PASS only for current-size mouse disclosure/form,
  hidden collapsed form, and SQLite/Sidecar navigation. Full DPI/keyboard/focus/
  Extension/busy-error/backend-effect matrix remains NOT_RUN.
- Windows native builds and module tests passed on exact `aa8dabd` implementation
  artifacts. Linux did not re-run or claim Windows evidence. Exact artifact hashes
  and test/tool details remain in Windows validation history.

### Remaining queue and ownership

Current Owner at Windows return: Windows Platform Owner. The return is now
integrated by the Cross-platform Owner; current Owner for this handoff is Windows
Platform Owner. Continue `WQ-SEC-SIDECAR-QUEUE-01`
subtree-cleanup fixture; `WQ-SEC-RELEASE-PERMISSIONS-01` isolated production-like
`upload=false` artifact transfer/rehearsal and default-branch CodeQL rescan;
`WQ-SETTINGS-PANELS-01` remaining DPI/keyboard/accessibility/side-effect acceptance.
Real Telegram/channel and archive acceptance remain NOT_RUN per recorded scope.
Linux advisory follow-up for `glib` and WDIO dependencies remains open and is not
resolved by this return. See [Windows queue](../validation/windows-queue.md) and
[manual steps §N](../validation/windows-manual-steps.md#n-current-continuation-follow-up--2026-10-05).

Linux reconciliation checks on the merged tree: Sidecar protocol tests 15/15
PASS; supervisor tests 11/11 PASS; Desktop Node tests 199/199 PASS after updating
the release-workflow wiring assertion; Desktop Vite build PASS (existing mixed
static/dynamic Tauri API chunk warning); docs audit PASS; `git diff --check` PASS.
Windows-only build, GUI, process-tree behavior and production Actions rehearsal
were not run on Linux.

Handoff revision: tracked in Git history on `cross-platform/automatic-pairing-reconcile-20261002`; pushed with a clean working tree. Current Owner after push: Windows Platform Owner, starting from the branch tip.

---

## Windows security implementation and native follow-up — 2026-10-05

This continuation supersedes the earlier aa8dabd pending implementation summary.
Branch: codex/windows-validation-aa8dabd. Input return: 3c77a1341bca3ffe7cd51b3b21622f6081b68e8d.
Implementation: 39f54e5011b626827ee38b3ab06fadaf316b51b6. Return/handoff revision:
the documentation commit containing this entry. State: WINDOWS_VERIFICATION_PENDING.
Current Owner at Windows return: Windows Platform Owner. This return is now
integrated by the Cross-platform Owner; Windows Owner performs remaining platform
acceptance. No shared
production code or contract changed, and no new shared-defect marker is asserted.
Tracked worktree clean at start; existing untracked local data preserved.

Implementation: windows-release.yml now defaults to contents:read; checkout does
not persist credentials; the build reads only the public Extension ID variable;
publication is a separate contents:write job requiring successful build. All
seven verified files are copied into a flat staging directory before upload;
publication rechecks source/tag, inventory, sizes, manifest and SHA256SUMS. Existing
asset names fail before upload; clobber was removed. Dispatch upload defaults to
false. Existing tag/source parity and independent non-blocking WDIO remain intact.
No Release was created, overwritten, or dispatched during this continuation.

External gallery-dl 2026.09.20 and aria2 1.37.0 are pinned in
 desktop/scripts/windows-external-assets.json. gallery digest was independently
read from the official upstream GitHub Release API; aria digest retains the
existing reviewed Windows aria2.rs pin. Verification rejects missing/invalid pins,
missing/empty files and altered bytes before execution/extraction. Pin changes
require independent source review; downloaded bytes never establish their own pin.

PASS: local release/security module tests 9/9; all 31 workflow PowerShell scripts
parsed; both real upstream downloads matched fixed pins; after verification,
gallery-dl --version returned 1.32.13:2026.09.20 and aria2 verified extraction and
--version returned 1.37.0. Isolated read-only Windows Actions PASS:
https://github.com/15699122/Tw2Tg/actions/runs/37255273960 , exact implementation
39f54e5, including negative integrity/policy tests and real asset downloads.
Full production build-to-publish transfer/rehearsal and default-branch CodeQL
rescan remain NOT_RUN; this isolated run is not production release acceptance.

Packaged Sidecar controls PASS on the unchanged aa8dabd worker: 256 metadata
commands (16 KiB each), producer blocked in all cases; matching extraction cancel
CANCELLED / exit 0 in 0.359s; full shutdown INTERRUPTED / exit 0 in 0.313s;
EOF / exit 0 in 1.782s, without synthesizing a shutdown event. Source queue remains
32, read count 33 while busy. EOF fixture marker PID 92060 was observed exited.
Cancel/shutdown fake descendant startup/whole-tree reclamation is NOT_RUN:
marker was not observed before controls; worker exit does not prove subtree cleanup.
Evidence/probes: validation-artifacts/windows-aa8dabd/queue-probe.json and
queue_probe_controls.py; no network/media accessed. Earlier probe timeout included
a fixture shutdown command missing required job_id; fixed, not a product defect.
Original pre-control child-marker waits and independent source diagnosis remain
recorded as fixture limitations, not a shared implementation failure.

Scoped native GUI PASS on unchanged aa8dabd Desktop hash
CA02189CFAB3CBEED5E017010A85B5DB6D2CD895BD91BEC208BEE7281E49A8FA:
current-size collapsed panels; mouse Telegram expand/collapse and form layout;
unconfigured credential checks disabled; hidden form absent from accessibility
text after collapse; SQLite opens storage and Sidecar opens its own section.
Computer Use produced actual snapshots. Current scaling was Owner-reported 200%,
not independently measured or changed. Keyboard focus automation did not establish
web control focus, so keyboard/hidden Tab acceptance remains NOT_RUN. Other DPI,
narrow/wide matrix, Extension jump/refresh independence, masking with entered fake
credential, busy/error and backend-side-effect checks remain NOT_RUN. No settings
or credentials saved; no Telegram send. Worker SHA-256 remains
11CFE182B2C1389F5813466D7B69747AC940F61C8E237EDA2F7016749D3902BE.

Owner explicitly selected local/CI scope for this continuation; real Telegram and
Channel validation remain in the manual queue. Cross-platform follow-up: integrate
Windows-owned workflow/tooling and review evidence; continue existing Linux advisory
work. Windows follow-up: production upload=false rehearsal/CodeQL evidence, fake
child reclamation and the remaining settings GUI matrix. Existing WQ-SEC-PERMS-01
closure and old icon/keyboard artifact results are preserved at their original identity.


## Windows aa8dabd validation return — 2026-10-05

State: WINDOWS_VERIFICATION_PENDING. Current/next Owner: Windows Platform Owner.
Branch: codex/windows-validation-aa8dabd. Input/handoff/validation revision:
aa8dabda5be8050c68ff472eb1090fca160a9082; Sidecar implementation:
2da530c2165125649ca47d4996908464dd32a696; settings implementation:
94fbfd403f8053d5e5584001b7e242e5321ec456. Exact target fetched from origin
and checked out through Git. Return revision is the commit containing this entry.
No production implementation changes in this return. Tracked tree was clean at
checkout; Windows-local untracked dependencies/artifacts were preserved. Tauri
build produced only a non-semantic Cargo.toml line-ending change, restored before commit.

PASS on native Windows 10.0.29680.0, Python 3.12.14, Rust/Cargo 1.98,
Node 24.19: protocol pytest 15/15; supervisor cargo tests 11/11;
Desktop Node tests 197/197 (elevated rerun); fresh PyInstaller worker build;
fresh Tauri optimized --no-bundle build. Independent instrumented queue probe:
capacity/queued 32, reader consumed 33 while extraction blocked, clean EOF after
release. This source probe is not packaged-process acceptance.

Worker SHA-256: 11CFE182B2C1389F5813466D7B69747AC940F61C8E237EDA2F7016749D3902BE.
Desktop SHA-256: CA02189CFAB3CBEED5E017010A85B5DB6D2CD895BD91BEC208BEE7281E49A8FA.
Desktop path: target/release/xarchive-desktop.exe. Worker path:
validation-artifacts/windows-aa8dabd/worker-dist/xarchive-downloader/xarchive-downloader.exe.
Logs and local probes: validation-artifacts/windows-aa8dabd/ (local artifacts,
not committed). Commands: pytest sidecar/tests/test_protocol_v2.py;
cargo test -p xarchive-sidecar-supervisor --locked;
node --test desktop/test/*.test.mjs; PyInstaller sidecar/pyinstaller/xarchive-downloader.spec;
node desktop/scripts/build-tauri.mjs --no-bundle.

Tooling limitations: initial sandbox Node killTree attempt was denied; elevated
rerun passed all 197. Packaged queue probe emitted extraction_started but its
controlled fake child marker never appeared (3-second attempts and a bounded
10-second reset-environment retry). Packaged cancel/full shutdown/EOF/child-exit
acceptance is NOT_RUN: fixture startup blocker, no product defect established.
Later shell channel lost valid cwd/FileSystem access; node filesystem/process
channel remained available and was used for reading evidence and Git write-back.

Scoped static review FAIL against release-hardening criteria: windows-release.yml
runs gallery-dl before trusted digest verification and expands aria2 before such
verification; workflow contents:write is inherited by build and publication is
in the build job. WQ-SEC-RELEASE-ASSET-01 and WQ-SEC-RELEASE-PERMISSIONS-01 remain
implementation pending; isolated Actions and negative digest tests NOT_RUN.
No release dispatched. WQ-SEC-PERMS-01 remains closed.

New settings native GUI/DPI/accessibility matrix NOT_RUN on this artifact;
previous Full-package screenshots/keyboard results do not close this changed UI.
Real Telegram/channel and real archive/duplicate tests remain NOT_RUN; bot/channel
creation reported by Owner is not credential/service acceptance.

Next Windows Owner: repair/independently verify fake fixture, complete packaged
queue cases; implement trusted asset pins and separate read-only build/publish
jobs, then isolated Actions; execute new settings matrix. Cross-platform follow-up:
review this shared queue source evidence and retain unresolved Linux glib/WDIO
advisory work; no new shared-contract defect or shared-code change claimed.



---

## Security remediation — Linux batch handed off (2026-10-05)

State: `READY_FOR_WINDOWS` for Windows-owned follow-up. Branch:
`cross-platform/automatic-pairing-reconcile-20261002`. Source revision before this
handoff commit:
`2da530c2165125649ca47d4996908464dd32a696`. This follow-up state correction is
committed and pushed as `aa8dabda5be8050c68ff472eb1090fca160a9082`; working tree
is clean. Current Owner: Windows Platform Owner.

Linux shared change: `sidecar/src/xarchive_downloader/worker_v2.py` now bounds
the stdin command queue to 32, backpressures the reader and stops it when the EOF
sentinel is drained. Regression coverage is in
`sidecar/tests/test_protocol_v2.py`. No protocol schema/version change. This is a
small shared implementation change preserving the abstraction:
`CROSS_PLATFORM_REVIEW_REQUIRED`.

Linux checks: initial focused regression reproduced that EOF drained all 128
metadata events but did not emit a protocol `shutdown` event. EOF is distinct
from an explicit shutdown command, so the regression now asserts complete drain
and clean EOF termination without expecting a shutdown event. Final focused
regression 1/1, `test_protocol_v2.py` 15/15, and complete `sidecar/tests` 55/55
PASS. The earlier `55/55` draft claim is superseded by these rerun results.
`cargo test -p xarchive-sidecar-supervisor --locked` 11/11; `cargo fmt --all --
--check`, `git diff --check`, and docs audit PASS. Network-isolated pytest attempt
was a tooling failure because bubblewrap omitted a writable `/tmp`; no product
conclusion was drawn from it. `cargo audit --no-fetch` used the local advisory DB
and is not a fresh online audit. Online `npm audit` on this worktree reported 20
HIGH entries including the existing `extract-zip` path and additional current
dependency findings; no Node dependencies were changed. See the security plan for
scope and caveats.

Windows work: execute `WQ-SEC-SIDECAR-QUEUE-01` against the exact pushed SHA and
follow manual steps §M.3 for bounded stdin burst/backpressure, cancel, shutdown
while full, EOF and process exit. `WQ-SEC-RELEASE-ASSET-01` and
`WQ-SEC-RELEASE-PERMISSIONS-01` require Windows Owner implementation/review and
isolated Actions validation; steps are in §M.1–M.2. These are `NOT_RUN` here, not
product failures or PASS. Existing `WQ-SEC-PERMS-01` is already closed; do not
reopen it. No release job or Windows workflow was modified in this Linux batch.

Open advisory results: `glib 0.18.5` remains Linux-target reachable through GTK3;
Windows target excludes it. No compatible locked upgrade was found. `extract-zip
2.0.1` remains in the WDIO tree with no patch indicated by the current npm audit;
do not infer GitHub alert state from local audit. Linux optimized release/GUI and
Windows runtime/Actions checks remain pending. Details in
`docs/development/security-remediation-plan.md`.

## Desktop settings visual batch — 2026-10-04

State: `READY_FOR_WINDOWS`. Branch: `cross-platform/automatic-pairing-reconcile-20261002`. Source revision: `c8f63c91ab0f8915e9a61713e2af65d98d7ab5df`; implementation revision: `94fbfd403f8053d5e5584001b7e242e5321ec456`; final corrected handoff revision: recorded below. Uncommitted state: none at handoff. Current/next Owner: Windows Platform Owner.

Implementing the screenshot-requested settings panels, Telegram presentation/icon, corrected Sidecar JSONL explanation and Extension footer spacing. Shared scope: `desktop/src/main.jsx`, `desktop/src/pages/settings-page.jsx`, `desktop/src/components/telegram-settings.jsx`, new `desktop/src/components/settings-section.jsx`, shared icon/button/CSS, and Desktop tests. No Rust, persistence, secret-store, Telegram command or protocol behavior is changed.

The initial resumption run found `desktop/test/ui-wiring.test.mjs` failed to parse; that stale assertion/syntax issue has been fixed. Current Linux validation: Desktop Node tests 197/197 PASS; `npm run check` PASS with the existing mixed static/dynamic `@tauri-apps/api/core.js` chunk warning; documentation audit PASS (96 Markdown files; zero dead links/unindexed docs); `git diff --check` clean. Windows validation is `NOT_RUN` in this Linux environment and is required on the exact handoff build: WebView2 rendered layout at 100/125/150/200% DPI and narrow/wide sizes; keyboard disclosure/focus and hidden-control tab order; SQLite/Sidecar/Extension navigation; Extension separator gap; Telegram form, credential masking, busy/error states; refresh action independence; and no backend effect from folding. UI evidence only; unrelated `WQ-TG-*` external-service acceptance remains governed by the existing queue. The Windows Platform Owner should start from the final correction handoff revision recorded below (implementation: `94fbfd403f8053d5e5584001b7e242e5321ec456`).

## Revision correction — 2026-10-04

The settings implementation is `94fbfd403f8053d5e5584001b7e242e5321ec456`. The earlier handoff documentation commit `fba84c070100403de6669208cc76c3206a491ccc` contained an incorrect implementation SHA reference. The correction is committed and pushed as `4a858eaae8185ff967f1ea4d7bd0faa230d0d7cf`; use `4a858eaae8185ff967f1ea4d7bd0faa230d0d7cf` as the handoff revision for checkout.

## Cross-platform reconciliation of the Windows f57c4b2 return — 2026-10-04

State: `WINDOWS_VERIFICATION_PENDING` after reconcile; next handoff state
`READY_FOR_WINDOWS`. Current and next Owner: **Windows Platform Owner**.
Reviewed incoming branch `codex/windows-validation-f57c4b2`, target
`3734f87c32dd3ab9eaabfec76f55cbdd16503019` (Windows implementation/build
`b5dd8c95f2685e8d91adf2bb9c24f7d7caf50012`) against the formal handoff `f57c4b2`
and source `542dc8ebd0bed69ea66afd575f8e8bdadb52fdff`. Reconciled into the
Cross-platform branch as merge `8e87e19`; this record's own commit is the next
handoff revision and supersedes the Windows local return section below.

### Reconciled result

- Integration was clean and stayed inside the Windows boundary. No shared crate,
  storage migration, schema or cross-platform contract changed: `crates/` and the
  shared Desktop Telegram modules are byte-identical to the handoff source.
- The native provider is a Windows-only module behind
  `#[cfg(windows)]`, depends on a pinned Windows-only `keyring = "=3.6.3"`
  (`windows-native`, explicit `WinCredential`), sanitizes native errors, maps
  `NoEntry` to absence, and installs through the existing production provider
  seam at startup. There is no default, mock or plaintext fallback. This matches
  the shared contract, so this is canonical integration, not
  `CROSS_PLATFORM_CHANGE_REQUIRED`.
- The Windows-only dependency and its licence obligation were registered in
  `docs/references/external-sources.md` and `THIRD_PARTY_NOTICES.md`. Reviewed and
  accepted: MIT selected, redistribution notice recorded, final release
  SBOM/notice inclusion still open.
- Product versus tooling classification is correct. Schannel fetch failure,
  incremental-cache finalization access denial, denied OS CIM query and linker
  informational warnings are recorded as tooling/environment conditions, and no
  assertion or product behavior was weakened. I found no product defect.
- Windows evidence is honestly bounded and is **not** promoted: native synthetic
  credential CRUD, module/mock Telegram and storage tests, UI tests/build, a
  native development-channel build and a scoped read-only settings smoke are
  `PASS`. Real sends, large files, crash recovery, proxy integration,
  WQ-TG-008 GUI acceptance, `WQ-TG-UNI-*`, the Scheme B integrated-source
  remainder and Full packaging remain `NOT_RUN`/`PLANNED`. Earlier pairing
  failures are not closed by this return.

### Linux validation on the reconciled tree

Run by the Cross-platform Owner after the merge, not carried over from the
pre-merge tree: `cargo build --workspace` PASS; `cargo test --workspace` PASS
(Desktop 231, Storage 75, Telegram 54, plus other workspace suites, 0 failures);
strict workspace all-target Clippy PASS; Node Desktop 195 PASS; docs audit PASS
(96 tracked Markdown); `git diff --check` clean. `cargo tree` confirms `keyring`
is not linked on Linux. Logs: `/tmp/tg-recon-build.log`,
`/tmp/tg-recon-test.log`, `/tmp/tg-recon-clippy.log`, `/tmp/tg-recon-node.log`,
`/tmp/tg-recon-docs.log`. Full regression was not escalated: the change set is a
Windows-only adapter plus documentation and the merged shared tree is
byte-identical to the tree that already passed the workspace suite.

### Next Windows work and blocking prerequisites

1. `WQ-TG-001` full acceptance — isolated-account GUI credential rotation,
   restart, presence-only projection and config/SQLite/log/diagnostic-export
   leakage matrix. This is the immediate next executable step and needs only
   Windows capability.
2. User-supplied prerequisites before any real-service queue can run: an isolated
   test bot token, a controlled chat/topic, and `api_id`/`api_hash` for Local Bot
   API Server deployment (`WQ-TG-007`, currently `PLANNED`). Until these exist,
   `WQ-TG-002`–`006`, `009` and `WQ-TG-UNI-*` cannot be executed by anyone.
3. `WQ-TG-008` full GUI matrix and the Scheme B integrated-source acceptance
   remain deferred to a subsequent Windows batch.

No cross-platform defect is open, so nothing blocks Windows from continuing, and
no `CROSS_PLATFORM_CHANGE_REQUIRED` or `CROSS_PLATFORM_REVIEW_REQUIRED` is
outstanding. Reuse of the Windows `PASS` results requires the native adapter,
pinned dependency, runtime setup and account capabilities to be unchanged;
otherwise record `REVALIDATION_REQUIRED`.

## Windows local return — 2026-10-04 / f57c4b2

State: `WINDOWS_VERIFICATION_PENDING`. Current and next Owner: **Windows Platform Owner**.
Source `542dc8ebd0bed69ea66afd575f8e8bdadb52fdff`; incoming documentation handoff
`f57c4b2090f02df3ba55c58a660e2eee143a9660`; Windows implementation/tested build
`b5dd8c95f2685e8d91adf2bb9c24f7d7caf50012` on `codex/windows-validation-f57c4b2`.
Return revision is the Git commit containing this section. No tracked uncommitted
state is required; pre-existing local caches, tools and validation artifacts remain untracked.
This current return supersedes the READY_FOR_WINDOWS state below.

Windows-native Credential Manager adapter and production provider injection are
implemented. Synthetic native CRUD, sanitized errors, Telegram/storage modules,
Desktop Telegram tests, UI tests/build and native build pass. Computer Use opened
the rebuilt application and settings showed credential service available, token
not saved and sender stopped. This is a scoped smoke, not real-send acceptance.
See [history](../validation/windows-validation-history.md#2026-10-04--telegram-windows-local-return-f57c4b2).

User confirmed no prepared bot/chat/api_id/api_hash and requested local validation
only. Local Bot API deployment remains PLANNED; real sends, large files, recovery,
proxy integration and Unigram receiving acceptance remain NOT_RUN. An open Unigram
window was detected, but no version/account/receiver matrix was executed.
Scheme B integrated-source acceptance is NOT_RUN this round: the minimum scope
selected was Telegram credential integration; earlier pairing FAIL/NOT_RUN is not closed.

Cross-platform follow-up: no shared contract change or product defect found.
Cross-platform Owner should reconcile the Windows commit through Git and review
the Windows-only pinned dependency/license record; this is canonical integration,
not `CROSS_PLATFORM_CHANGE_REQUIRED`. Next executable work is Windows GUI credential
presence/restart/leakage checks, then deployment and real-service queue after the
user prepares an isolated bot and target. Full regression/package publication was
not run: no release is being produced and the scoped tests cover this native adapter.

## Formal handoff to Windows Platform Owner — 2026-10-04

State: `READY_FOR_WINDOWS`. Ownership transfers from Cross-platform Owner to
Windows Platform Owner for this batch. This supersedes every
`CROSS_PLATFORM_IN_PROGRESS` checkpoint below; they remain as the development
history that produced this handoff, not as the current state.

| Field | Value |
|---|---|
| Batch | Telegram TG-06 shared integration, Scheme B remainder, plus the Windows Telegram acceptance queue |
| Branch | `cross-platform/automatic-pairing-reconcile-20261002` |
| Handoff source commit | `542dc8ebd0bed69ea66afd575f8e8bdadb52fdff` |
| Handoff commit | the commit containing this table; read its exact SHA from Git history |
| Parent baseline | `f4ec469f0ca3d657b9fe1b954a224bdb433e210d` |
| Uncommitted state | none — the Linux working tree was clean at handoff, and no uncommitted state is required |
| Previous owner | Cross-platform Owner (shared contracts, storage, transport, Desktop business logic, shared docs) |
| Current owner | **Windows Platform Owner** |

### Cross-platform work completed

- Completion-time Telegram configuration sampling in the archive commit path,
  with fail-closed behaviour on missing or invalid configuration.
- Immutable archive-intent capture, a durable journal, and idempotent
  ARCHIVED-to-outbox materialization with atomic new-row authorization.
- Credential rotation decisions and claim-generation fencing
  (migrations `0012_telegram_rotation_decisions.sql` and
  `0013_telegram_claim_generation.sql`), verified bot identity, and exact-row
  resume authorization for both `automatic` and `confirm` policy.
- Cooperative sender worker with claim heartbeat, startup recovery, and
  start/stop/settings-restart lifecycle; it never fabricates a credential
  provider.
- Registered Tauri commands: settings projection, credential replace/delete with
  revocation before native cleanup, rotation-candidate confirmation, explicit
  reviewed `UNKNOWN` resend, task/job state projection with live upload stages,
  bounded cancellation and sender stop.
- Explicit never-retried Cloud/Local endpoint-migration control path plus a
  durable `migration_pending` latch that only that command clears.
- Shared test coverage including concurrent materialization, restart-then-single
  send, permanent-failure isolation from the local archive, provider lifecycle,
  and mutation-checked bounded storage-error handling.

### Changed shared modules

`crates/xarchive-telegram`, `crates/xarchive-storage` (including migrations),
`desktop/src-tauri` (`archive`, `commands`, `config`, `executor`, `runtime`,
`telegram_send`, new `telegram_worker`, new `telegram_control`), the React
settings/task surfaces, and shared documentation.

### Windows work required before dependent checks can run

1. `WQ-TG-001` — implement the Windows Credential Manager adapter and inject it
   through the provider seam. It must be the only production `SecretStore`; no
   plaintext or in-memory fallback may be introduced.
2. `WQ-TG-007` — deploy a version-pinned Local Bot API Server bound to loopback.

### Windows validation required

Run the queue in [`../validation/windows-queue.md`](../validation/windows-queue.md)
and manual steps §K in
[`windows-manual-steps.md`](../validation/windows-manual-steps.md). Start from
the exact source SHA above: fetch, verify a clean Windows working tree, check
out that revision, and record Windows build/architecture/tool versions plus the
rebuilt artifact SHA-256. Linux workspace, Clippy, Node and Sidecar results are
shared evidence only and are not Windows PASS. `WQ-TG-002`–`006`, `008`, `009`
and `WQ-TG-UNI-01`–`08` remain `NOT_RUN` until executed.

### Known risks and expected behavior

- `UNKNOWN` is never resent automatically; re-send requires a deliberate
  reviewed action and may produce a duplicate.
- After an endpoint-mode migration, sending stays disabled until explicitly
  enabled. A failed or unknown migration outcome keeps it paused; do not blindly
  retry.
- Loopback endpoints always connect direct, never through a configured proxy;
  cloud endpoints honour the configured proxy.
- A confirmed send means only that the Bot API answered. It never implies the
  client received, displayed or read the message.

### Deferred GUI and manual items

Keyboard traversal, 100/125/150% DPI, narrow-window layout, cancel/retry/
`UNKNOWN` review interactions, Credential Manager presence checks, and the
Unigram receiving-side matrix. See manual steps §K for the numbered procedures.

### Cross-platform follow-up

None outstanding for this batch. Any shared-contract, schema or cross-platform
behavior finding on Windows returns to the Cross-platform Owner as
`CROSS_PLATFORM_CHANGE_REQUIRED`; a small fix that preserves an existing
abstraction uses `CROSS_PLATFORM_REVIEW_REQUIRED`.

## Documentation reconciliation and proxy-policy regression — 2026-10-04

- Owner/state: Cross-platform Owner / `CROSS_PLATFORM_IN_PROGRESS`. Parent revision
  `f4ec469f0ca3d657b9fe1b954a224bdb433e210d`. This increment is a development
  checkpoint, not a formal handoff, release approval or ownership transfer.
- Closed the Linux/cross-platform work items that remained after `f4ec469`. The
  shared Telegram production path was already complete; what remained was
  documentation that still described it as missing, which would have made the
  Windows Owner misread `IMPLEMENTATION_NOT_READY` blockers as absent features.
- Reconciled stale claims against the code: `status.md` capability matrix and
  Telegram capability line, `architecture/overview.md` Native Host and Telegram
  entries (Windows Named Pipe server, ACL and browser install wiring are
  implemented; only real Windows registration and browser acceptance are
  outstanding), and the Telegram Plan continuation plus round-boundary sections.
  The round-boundary text is preserved as the state at that point, with an
  explicit note that its four items were subsequently delivered.
- `windows-queue.md` TG table now carries an explicit Implementation column.
  `WQ-TG-002`–`006`, `008`, `009` are `IMPLEMENTED`; `WQ-TG-001` and `WQ-TG-007`
  are shared-`IMPLEMENTED` with the Windows-specific adapter/server deployment
  still `PLANNED`. Every TG row remains `NOT_RUN`, but the deferral reason is now
  the missing Windows/real-environment capability instead of "no production
  entry point". `WQ-TG-UNI-*` rows are unchanged.
- Renamed manual steps §K from "no production send entry point" to "shared
  production path ready, awaiting Windows/real-environment acceptance", updated
  its prerequisites to name only the two genuinely Windows-blocked items, and
  repointed the queue's §K anchor at the new heading.
- Reviewed the outstanding migration proxy question and found the behavior
  correct rather than defective: `with_api_endpoint` pins `no_proxy` for
  `EndpointMode::Local` and keeps the resolved proxy for cloud, so a Cloud→Local
  migration keeps the proxy on the cloud leg and bypasses it on the loopback leg.
  Added `migration_source_and_target_apply_endpoint_specific_proxy_policy` to lock
  that contract in, including that proxy credentials never reach `Debug` output.
- Heartbeat coverage was re-checked rather than assumed missing: accelerated-tick
  renewal and heartbeat-loss tests already exist in `telegram_send.rs`. The Plan's
  "accelerated heartbeat/fault tests and bounded storage-error retry remain
  pending" wording is now stale and was corrected.
- Added the two missing storage-error tests. `heartbeat_storage_error_stops_the_
  attempt_and_is_not_retried` removes the outbox table so the renewal fails with
  a real SQL error, and requires the driver to end on the first failure rather
  than retry the renewal. `an_unusable_file_cache_stops_the_row_without_claiming_
  it_sent` removes the `file_id` cache table and requires the media row to be
  deferred with no request reaching the Bot API.
- Both new tests were mutation-checked rather than trusted: making the renewal
  return `Poll::Pending` instead of the store error fails the first test by
  timeout, and downgrading the cache read to `unwrap_or(None)` fails the second
  test with the raw SQL error. An earlier draft of the second test asserted a
  batch-level abort after a confirmed send; that premise was wrong, because the
  unreachable cache stops the row before the request. The test was rewritten to
  assert the behavior the code actually and correctly guarantees, instead of
  changing product behavior to fit the test.
- No product code changed in this increment; both tests lock in existing
  behavior.
- Final combined results on this tree: `cargo test --workspace` PASS (Desktop
  231, Telegram 54, plus other workspace suites); workspace all-target Clippy
  with `-D warnings` PASS. Logs: `/tmp/tg-final4-workspace.log`,
  `/tmp/tg-final4-clippy.log`.
- Windows Credential Manager, native runtime/packaging, packaged Local Bot API
  deployment, GUI acceptance, controlled real-account send and Unigram acceptance
  remain `NOT_RUN` and are Windows Platform Owner work. No Windows PASS is
  claimed. No shared Telegram implementation or test scope is known to remain;
  the next step is a formal handoff naming an exact SHA.

## Shared-development closure checkpoint — 2026-10-04

- Owner/state: Cross-platform Owner / `CROSS_PLATFORM_IN_PROGRESS`. Branch
  `cross-platform/automatic-pairing-reconcile-20261002`; parent revision
  `48312827a898e3854cb4ff17371987d9a16ed705`. This increment is a development
  checkpoint, not a formal handoff, release approval or ownership transfer. Its
  exact SHA is the commit carrying this section; read it from Git history rather
  than from this text.
- Closed the remaining non-Windows TG-06 scope: an explicit never-retried
  Cloud/Local endpoint-migration control path (`telegram_control.rs`), a durable
  `migration_pending` latch that only that command clears, and live upload-stage
  projection on every send path.
- The migration flow persists the pause before any control request, requires
  explicit confirmation, uses `logOut` for a Cloud source and `deleteWebhook`
  then `close` for a Local source, verifies the target bot identity, and leaves
  sending paused on any failure or unknown outcome. It cannot be bypassed by an
  ordinary settings save or by sender startup.
- Real defect found and fixed while testing: text-only sends reported no progress
  stage, so the task projection was silently empty for text archives. The text
  path now reports queued/awaiting/confirmed. Byte-level `Uploading` progress is
  still only emitted when a body is actually streamed.
- Tests added: migration latch blocking automatic sending and the batch runner;
  the latch surviving a config round trip; the settings projection exposing the
  pause without secret material; reported stage ordering; frontend command wiring
  per surface, and confirmation-gated migration.
- Final combined results on this tree: `cargo test --workspace` PASS (Desktop
  229, Storage 75, Telegram 53); workspace all-target Clippy with `-D warnings`
  PASS; Node Desktop 195 and Extension 52 PASS; frontend build, `cargo fmt
  --check`, `git diff --check` and docs audit (96 tracked Markdown) PASS. Logs:
  `/tmp/tg-final2-workspace.log`, `/tmp/tg-final2-clippy.log`,
  `/tmp/tg-final2-node.log`, `/tmp/tg-final2-ext.log`, `/tmp/tg-final2-build.log`,
  `/tmp/tg-final2-docs.log`.
- Documentation reconciled: the Plan, the capability status paragraphs and the
  Windows queue no longer describe production enqueue, commands or UI as missing.
- Windows Credential Manager, native runtime/packaging, packaged Local Bot API
  deployment, GUI acceptance, controlled real-account send and Unigram acceptance
  remain `NOT_RUN` and are Windows Platform Owner work. No Windows PASS is
  claimed. The next step is a formal handoff naming an exact SHA.

## GitHub progress synchronization — 2026-10-04

- Owner/state: Cross-platform Owner / `CROSS_PLATFORM_IN_PROGRESS`.
- Branch: `cross-platform/automatic-pairing-reconcile-20261002`.
- Source baseline: `fece4381a1bce47c8b7aaebd342b19fb15165afc`.
- Synchronization revision: the commit containing this section; obtain its exact
  SHA from Git history. This commits all retained Telegram implementation,
  migrations 0012/0013, worker, UI, tests and checkpoint documentation.
- This is a progress checkpoint, not `READY_FOR_WINDOWS`, release approval or
  ownership transfer. Shared remaining work listed below still applies.
- Earlier uncommitted-state statements describe their historical checkpoints;
  after this synchronization, verify local cleanliness and remote branch SHA.
- Validation is the completed combined-tree evidence listed below; this
  synchronization changes documentation only and claims no new Windows results.

## Goal continuation — 2026-10-04 (provider and UI integration)

- Current Owner: Cross-platform Owner; state `CROSS_PLATFORM_IN_PROGRESS`.
  Branch `cross-platform/automatic-pairing-reconcile-20261002`, source HEAD
  `fece4381a1bce47c8b7aaebd342b19fb15165afc`. Changes remain uncommitted;
  this is not a formal handoff and no commit or push was performed.
- Shared provider injection, startup/settings sender restart, sanitized batch
  errors, native deletion revocation-before-cleanup, random secret references,
  credential presence and task projections are wired. React settings and job
  surfaces are mounted. Production has no MemorySecretStore/plaintext fallback;
  Windows Owner must inject the native provider.
- Sender batches reconcile completed journals and recover expired claims before
  sending. Original-file mode captures document media kinds at completion.
  Tests cover concurrent materialization, disk reopen followed by one send,
  permanent API failure preserving local archive, injected lifecycle restart,
  missing provider and native-delete failure revoking authority.
- Final completed checks: Rust workspace PASS (Desktop 220, Storage 75,
  Telegram 53); strict workspace all-target Clippy PASS; Node Desktop 193 and
  Extension 52 PASS; Sidecar 54 PASS; frontend build, format, diff check and docs
  audit PASS. Logs: `/tmp/tg-reviewed-workspace.log`,
  `/tmp/tg-reviewed-clippy.log`, `/tmp/tg-reviewed-node.log`,
  `/tmp/tg-reviewed-build.log`, `/tmp/tg-goal-sidecar.log`,
  `/tmp/tg-goal-docs.log`.
- Reviewed UNKNOWN resend is now an explicit selected-row, active-generation
  transaction gated by duplicate-risk acknowledgement; automatic claiming of
  UNKNOWN remains forbidden. A regression proves missing confirmation, stale
  generation and repeated review are rejected.
- Remaining shared work is NOT a Windows blocker: complete explicit
  Cloud/Local migration wizard, diagnostic/control-request
  fault tests, progress/reason projection, and final Plan/document reconciliation.
  Current endpoint-mode changes with active credentials are rejected rather
  than silently performing logOut. GetChat/logOut/close contract variants exist;
  no completed migration flow is claimed.
- Windows credentials, native GUI, external Local Server, real Telegram and
  Unigram acceptance remain NOT_RUN. Queue and manual steps remain the authority;
  do not promote existing IMPLEMENTATION_NOT_READY entries to PASS.

## Continuation checkpoint — 2026-10-04 (completion-time capture)

- Owner/state: Cross-platform Owner / `CROSS_PLATFORM_IN_PROGRESS`; NOT a formal Windows handoff. Branch remains `cross-platform/automatic-pairing-reconcile-20261002`, HEAD `fece4381a1bce47c8b7aaebd342b19fb15165afc`; all implementation remains uncommitted, including migrations 0012/0013 and `telegram_worker.rs`. No restore, commit, push or ownership transfer occurred.
- This checkpoint supersedes the receipt's production `telegram_intent: None` statement: production now samples persisted Telegram configuration after extraction/transfer completion, captures verified active bot identity and immutable archive facts, journals the intent through ArchiveService, and attempts idempotent materialization after local commit. Missing/invalid configuration fails closed. Startup recovery remains journal-only. Error-return contexts preserve the sampling source.
- Atomic materialization now grants only newly inserted rows to the currently active matching bot generation in the same transaction. Existing rows receive no grant on replay; rotation confirmation remains exact-row and UNKNOWN remains excluded. Full bot/target/key uniqueness is used for detecting existing rows.
- Registered Tauri commands: task-state projection, captured-candidate resume confirmation, bounded sender stop, non-secret settings save (server-owned revision/capability), and clean queued/retry cancellation. Saving settings stops the old worker before persisting; it does NOT restart a sender without a native provider.
- New regressions cover completion-time target/revision changes, disable/malformed/missing configuration, initial new-row authority and no reauthorization on post-rotation replay.
- Validation evidence: `/tmp/tg-final-workspace.log` (`cargo test --workspace`, successful completed run: Desktop 216, Storage 74, Telegram 53 plus other workspace tests); `/tmp/tg-combined-clippy.log` (strict all-target Clippy for Desktop/Storage/Telegram). Initial compilation errors from incorrect method signatures and initial Clippy test-module placement failure were corrected before the successful runs. Final checks are rerun after the error-context sampling-source preservation change; consult the completed logs rather than terminal integration status.
- Capability detected this continuation: WSL2 Linux x86_64, Linux-only Rust target, no Wine executable; DISPLAY/Wayland exported. No Windows artifact or native credential/real Telegram acceptance was executed. Terminal completion reporting failed intermittently; completed logs/process inspection were used instead of duplicating still-running tests.
- Remaining non-Windows scope is NOT complete: production provider injection/startup/settings restart and credential commands/presence projection, frontend settings/task integration, and expanded end-to-end crash/rotation/heartbeat tests remain. Capture failures currently fail closed without a dedicated Telegram diagnostic projection and need follow-up. Do not label this READY_FOR_WINDOWS or complete TG-06.
- Windows queue remains `NOT_RUN`; see `../validation/windows-queue.md` and manual steps §K. Native Credential Manager adapter, Windows runtime/GUI/packaging and real-service/Unigram acceptance belong to Windows Owner. No plaintext or in-memory production credential fallback was introduced.

## Cross-session receipt — 2026-10-04

This receipt supersedes stale present-tense statements below; older increments remain historical evidence, not validation of the entire current working tree. This is a local cross-session transfer, NOT a formal Windows handoff.

- Owner: Cross-platform Owner. Branch: `cross-platform/automatic-pairing-reconcile-20261002`. Committed baseline/local tracking revision: `fece4381a1bce47c8b7aaebd342b19fb15165afc`. No remote fetch was performed for this receipt.
- Uncommitted implementation includes rotation decisions (migration 0012), claim-generation fencing (0013), planner versions 1/2/3, real-time Clock, heartbeat, cooperative sender worker, RuntimeState ownership, archive metadata capture helper and executor Telegram configuration snapshots. Preserve all modified and untracked files; do not restore entire files to the baseline.
- Code truth: `archive.rs` still passes `telegram_intent: None`. Runtime has `start_telegram_sender`, but production credential-provider/startup/settings commands are not connected. Existing helpers are not a usable automatic-send product.
- Next: decide and test configuration capture timing (executor/context snapshot currently differs from the approved completion-time sampling); connect immutable intent capture, atomic materialization and exact-row authorization for new plans; then connect provider/startup/settings lifecycle, Tauri business commands and state projection. Complete crash/rotation/stop integration tests before platform delivery.
- PASS (existing local logs, not newly rerun): Desktop library 214/214 and Desktop strict all-target Clippy in `/tmp/tg-executor-snapshot.log` and `/tmp/tg-executor-snapshot-clippy.log`. Historical Storage 74/74 and Telegram 53/53 are older incremental results and require revalidation against the final combined tree.
- NOT_RUN: final combined subsystem/full-workspace regression, production archive-to-send integration, Windows/native GUI/Credential Manager, real Telegram/Local Server/Unigram acceptance. Shared implementation gaps are NOT Windows blockers.
- Tool diagnostic: terminal completion reporting intermittently fails; read completed logs and inspect processes rather than repeatedly restarting tests. Do not treat that tooling failure as a product defect.
- Windows execution remains in `../validation/windows-queue.md` and manual steps §K of `../validation/windows-manual-steps.md`. Implementation-not-ready checks remain NOT_RUN; missing platform capabilities may be BLOCKED only after detection. No Windows PASS or release approval is claimed.


Status: `CROSS_PLATFORM_IN_PROGRESS` — 2026-10-04 development checkpoint. This batch adds archive-intent recovery and atomic outbox materialization, verified bot identity, credential generations and exact-row resume grants. Runtime startup coordinates persisted intents; production capture, policy-driven authorization and sender execution remain incomplete. Windows acceptance remains `NOT_RUN`. Current Owner: Cross-platform Owner. No Windows or real-send PASS is claimed; this checkpoint is not a formal Windows handoff.

- Checkpoint branch: `cross-platform/automatic-pairing-reconcile-20261002`.
- Parent/source baseline: `ddc533658860d28b60e50e86e8e1ce4687f02e39`.
- Checkpoint revision: the Git commit containing this update; identify its exact SHA from Git history.
- Working-tree scope: all listed Telegram implementation and documentation changes are included in this checkpoint; post-commit cleanliness is verified separately during synchronization.
- Latest validation: Telegram 52/52, Storage 68/68, Desktop 197/197; relevant strict all-target Clippy, format and whitespace checks PASS. No full workspace or Windows acceptance is claimed.

## Active Telegram TG-06 resumed batch — 2026-10-04

- Post-checkpoint policy increment (uncommitted, based on fece438): candidate
  selection is an exact eligible-row snapshot for the ACTIVE generation.
  Same-bot automatic policy grants that snapshot; confirmation policy returns
  candidates without granting; different-bot identity does not resume old rows.
  Storage 68/68, Desktop 197/197 and strict all-target Clippy PASS. Production
  credential commands, durable rotation decision recovery and sender remain incomplete.

- Claim authorization increment: automatic and keyed manual claim SQL now requires
  an exact grant from the ACTIVE generation for telegram-bot:<id> identities.
  Stable-bot UNKNOWN rows cannot be claimed through the generic manual API.
  Legacy identities retain their historical behavior pending explicit migration;
  they are not converted or granted production authority here. Storage 68/68,
  Desktop 197/197 and strict all-target Clippy PASS. Policy-driven grants and
  production sender integration remain incomplete.

- Resume authorization storage: migration 0011 persists grants for exact outbox ids
  and active credential generations. Grants reject other bots, UNKNOWN and unavailable
  snapshots; invalid selections roll back all grants. New rows are not implicitly
  authorized and retired generations cannot grant authority. Storage 67/67 and strict
  storage/Desktop all-target Clippy PASS. These APIs are not yet enforced by production
  claim SQL or invoked by automatic/confirmation credential commands.

- Candidate activation coordination: verified credentials are stored under isolated
  SecretStore references before database CAS activation. Stale activation cleans up
  its inactive candidate without overwriting the active secret. Cross-connection
  stale-generation regression and disk reopen tests PASS (Storage 66/66); candidate
  coordination regression PASS (Desktop 197/197). Strict all-target Clippy PASS.
  This helper is not yet a production credential command or queue resume authorization.

- Credential persistence increment: migration 0010 stores verified bot identity and
  opaque SecretStore references with CANDIDATE/ACTIVE/RETIRED generations, never tokens.
  Transactional compare-and-set activation rejects stale verification; a partial unique
  index enforces one active generation. Disk reopen regression PASS. Storage 65/65,
  Desktop 196/196 and strict storage/Desktop all-target Clippy PASS. SecretStore/SQLite
  activation coordination and outbox resume authorization are still not connected.

- Verified identity increment: shared transport now supports non-publishing getMe;
  verification accepts only a positive numeric bot id with is_bot=true and produces
  telegram-bot:<id>, independent of token rotation. Credential replacement returns
  the verified identity after successful secret storage instead of discarding it.
  Telegram 52/52 and Desktop 196/196 PASS; strict all-target Clippy PASS.
  Durable generation activation and queue authorization remain unimplemented.

- Runtime continuation: PREPARED archive file recovery now runs before executor startup
  recovery, then ARCHIVED intents are materialized without network requests. Individual
  failures are isolated and retained for review. Desktop 196/196 PASS; strict all-target
  Clippy PASS. The media planner now splits contiguous document-only and photo/video runs
  without reordering (Telegram 51/51 and Desktop send tests 13/13 PASS). No production
  intent capture, credential authorization or sender loop is claimed by this increment.

- Latest incremental evidence: disk journal recovery covers staging and renamed final across
  database reopen (Storage 64/64). Desktop persisted-snapshot planner now uses the atomic
  journal/outbox API and preserves captured bot/chat/topic/config facts (Desktop 195/195).
  Strict storage/Desktop all-target Clippy PASS. Production wiring, authorization, scheduler,
  commands/UI and full integration remain incomplete; Windows checks are not executed.

- Goal continuation: complete-plan outbox insertion is now transactional; Desktop prepares all
  entries before insertion. Conflict rollback and replay regression PASS. Storage 63/63,
  Desktop 194/194 and strict storage/Desktop all-target Clippy PASS. Shared implementation is
  still incomplete (journal advancement, credentials/authorization, production enqueue, scheduler,
  commands/UI); no Windows validation or formal handoff occurred.

- Batch A continuation: fixed final-directory recovery after rename, prevented accidental staging creation,
  added persisted intent/job/tweet and media-integrity validation, and corrected immutable-intent comparison.
  Regression covers rename before archive database completion and damaged metadata. Batch A remains
  CROSS_PLATFORM_IN_PROGRESS; the exhaustive failure/reopen/concurrency matrix and journal identity design
  remain pending. All changes are local and uncommitted; no ownership transfer or Windows evidence.

- Branch: `cross-platform/automatic-pairing-reconcile-20261002`.
- Source commit: `ddc533658860d28b60e50e86e8e1ce4687f02e39` (branch tip at round start; all current working-tree edits remain uncommitted).
- Handoff commit: none — this is **not** a Windows handoff; status stays `CROSS_PLATFORM_IN_PROGRESS`.
- Uncommitted state: retained edits in `crates/xarchive-telegram/src/lib.rs`; `desktop/src-tauri/src/config.rs` (rotation policy plus token replacement/deletion orchestration and tests); `desktop/src-tauri/src/telegram_send.rs` (topic propagation, immutable `ArchiveSendIntent` planner input and topic regression); Telegram Plan/handoff/queue/manual updates; indexes and new `docs/user-guide/telegram.md`. These changes remain uncommitted; nothing was committed or pushed.
- Current Owner: Cross-platform Owner. PowerShell interop capability was probed; no Windows validation or platform evidence was produced.
- Audited boundary: production archive completion is in `/home/shiraishi/VSCode Workspace/Tw2Tg/desktop/src-tauri/src/archive.rs`; `queue_archive_sends()` still has no production caller. `renew_outbox_claim()` has no live sender caller; runtime has no Telegram scheduler. `RuntimeState` has no injected SecretStore or Telegram commands. `complete_sidecar_archive()` and the filesystem rename/SQLite writes are multi-step and have no tested archive/outbox reconciliation protocol. Remaining non-Windows work is itemized in the Telegram Plan's current-round boundary.
- 2026-10-04 continuation audit: migration `0009` and the PREPARED/ARCHIVED journal plus staging-recovery operation are implemented and covered by two storage tests. The database+filesystem protocol is not complete: crash-boundary injection, missing-stage/manual-review resolution, ARCHIVED-to-outbox materialization, and production callers remain pending. This continuation's final checks: Storage 62/62; Desktop library 194/194; storage+desktop strict all-target Clippy, format, diff check, docs audit PASS. Telegram suite 50/50 is prior same-day evidence and was not rerun in this storage increment.
- Implementation this round: added `TelegramConfig::replace_bot_token()` and `delete_bot_token()` over the existing SecretStore abstraction; candidate verification happens before secret mutation and the token is never included in config or UI projection. Added tests for failed verification retaining the prior token, verified replacement, and deletion. Preserved the existing topic propagation work in the sender and added an end-to-end fake-server regression asserting text posts include the persisted topic. These helpers do not implement credential generations, atomic platform-store failure guarantees, queue authorization, Tauri commands or a Windows adapter.
- Continuation: storage migration `0009_telegram_archive_intents.sql` records immutable archive/target planning facts before archive rename when an intent is supplied. `ArchiveService` can recover the PREPARED journal from staging and advance it to ARCHIVED; CAS transitions and immutable-fact conflict behavior are tested. Production archive callers still pass no Telegram intent; there is no ARCHIVED-to-outbox recovery runner, scheduler, heartbeat, or settings/send UI. Linux checks: Storage 62/62, Desktop all-target compile check, fmt and diff check PASS. This is a journal foundation only, not proof of all crash boundaries or production coordination.
- Validation in this round: WSL2/Linux x86_64; starting source `ddc533658860d28b60e50e86e8e1ce4687f02e39`; working tree remains uncommitted. PASS: `cargo test -p xarchive-telegram` 50/50; `cargo test -p xarchive-storage` 60/60; `cargo test -p xarchive-desktop --lib` 194/194; strict Clippy for the three crates; `cargo fmt --all -- --check`; `git diff --check`; docs audit (95 tracked Markdown). Node/Sidecar checks were from the retained 2026-10-04 baseline, not rerun for this incremental Rust/doc change. Full workspace regression not run. Windows native build/GUI/Credential Manager/Local Bot API/real-send/Unigram were not run; queue remains `NOT_RUN`, with manual procedures in §K. No commit/push/handoff was created.

- Formal Windows test source: `9920566ef1df115effc3ab5df5d9a12fd42210ed` (includes `5ff0a22` Windows integration).
- Handoff documentation branch: `cross-platform/automatic-pairing-reconcile-20261002`. This commit records the documentation checkpoint authorizing Windows retest of the formal source.
- Incoming source reconciled in this batch: `6060f5a2d554d32fa8400f7f5084319b19fabeb1`; Windows return `ebdc44db5ae17ef4189532d06dbb6f6a22a629ae` on `codex/windows-validation-6060f5a`.
- Earlier Windows implementation `d65a01bfe2c6f93a071322bfef154fd947b0b70b` and evidence `30fc57588065b73677473d411368219eda3313a7` are based on `0c74087cf26d7120dfe6bbabb7c66b37b879fe3e`, not on the tested source. Integration commit `5ff0a22` carries identical `crates/` + `desktop/src-tauri/` code to d65a01b (verified by empty diff on those trees); d65a01b Windows PASS remains bound to its own source/artifact and is not claimed for the integrated source.

Exact `6060f5a` Windows evidence: targeted package/UI Node tests 27/27 PASS; Native Host release build and canonical Full build PASS; Extension directory inventory PASS scoped (13 files including helper); generated Full `installation.files` omitted the shipped helper (FAIL scoped); packaged Host returned `BOOTSTRAP_NOT_IMPLEMENTED`. Automatic pairing, UI reproduction, E2E and lifecycle were NOT_RUN / IMPLEMENTATION_NOT_READY on that source. Build success is not GUI or integration acceptance.

CROSS_PLATFORM_CHANGE_REQUIRED was addressed by integrating the Windows bootstrap through Git; Windows validation of that integration remains pending. Full installation inventory correction is committed in the formal test source above. `CROSS_PLATFORM_REVIEW_REQUIRED` for the small inventory correction has been reviewed and targeted Linux validation is complete. Shared stop-aware WebSocket source review and Linux targeted tests are complete; this is not Winsock validation. Shared UI authoritative state / automatic-options behavior remain follow-ups; preserve historical UI FAIL until reproduced on the exact Windows artifact with redacted runtime fields.

Prior Linux validation for the integrated source and this documentation reconciliation: Desktop Node workspace tests, Extension tests/check/build, Cargo format, protocol/Host tests, WebSocket targeted tests, docs audit and whitespace checks PASS (docs audit and targeted tests re-run in this batch). Full regression was not run; no Windows checks are claimed for this follow-up.

After formal handoff, Windows Owner fetches the pushed exact SHA, rebuilds an identified Full artifact, then performs registration, sidebar/detail + runtime field capture, 5s/45s idle, status query, authorized archive/duplicate/recovery, worker/restart/sleep, profiles/ACL, install/upgrade and redaction checks. This Linux session did not have Windows GUI/browser/Registry or Windows Rust-target capability: those checks are blocked here, not product failures. Manual steps are consolidated in [Windows manual steps §L](../validation/windows-manual-steps.md#l-browser-automatic-pairing--current-integrated-source-handoff-pending); queue IDs and prerequisites are in [current queue](../validation/windows-queue.md). Prior failures and automation blockers remain bound to their original artifacts.

Commands, exact-source Windows receipt and artifact hashes: [Windows validation history](../validation/windows-validation-history.md#2026-10-02--exact-6060f5a-windows-validation-return). Manual steps and current queue are linked above.

### Full manual evidence update — 2026-10-05

On the ca25e53 Full artifact above, Owner manual evidence establishes PASS for initial automatic browser connection, task creation, Telegram authentication and explicit Channel test receipt. Real download FAIL: gallery-dl extraction DOWNLOAD_TIMEOUT; confirmation dialog ACL errors also observed, triggering action unknown. Entire integration acceptance remains pending. See the latest Full manual integration record in Windows history and queue. Remaining archive/duplicate/automatic Telegram media and lifecycle checks stay NOT_RUN. Next Owner: Cross-platform Owner for CROSS_PLATFORM_REVIEW_REQUIRED extraction diagnostics and confirm authorization review; Windows Platform Owner retains native reproduction and manual acceptance. This documentation commit is the return revision; no production code changed.

### Reconnect and standalone extractor follow-up — 2026-10-05

Owner confirmed standalone gallery-dl succeeds with the same Full-bundled executable and authorized X URL, while XArchive remains timed out. This narrows but does not establish the invocation-context cause. Empty `_staging` confirms directory setup only. Owner also observed no automatic Extension reconnection after Desktop restart; clicking Reconnect restored authenticated/connected without entering a token. Timed recovery remains FAIL observed; manual reconnect PASS. Captures show stale form port versus active port in one session; investigate as a separate display issue, without assuming simultaneous-state corruption. See Windows history/queue for exact evidence. Next: Cross-platform Owner reviews extraction diagnostics and confirm ACL path; Windows Platform Owner reproduces and completes manual acceptance.
### Plan C Windows items summary — 2026-10-08 (historical validation snapshot)

**Owner at this checkpoint: Windows Platform Owner (native/manual acceptance). Cross-platform Owner retains implementation ownership.** Branch: `cross-platform/automatic-pairing-reconcile-20261002`; source baseline (uncommitted at the time): `e93ba72cb415241cc5fcd3afcb48ca8ce7dfc37e`. The results below are historical and do not validate the current dirty tree.

#### Linux validation completed (2026-10-08)

| Component | Result |
|---|---|
| `cargo test -p xarchive-storage --lib` | **103/103 PASS** |
| `cargo test -p xarchive-desktop --lib` | **268/268 PASS** |
| `cargo test -p xarchive-download --lib` | **33/33 PASS** |
| Sidecar tests | **63/63 PASS** |
| Desktop Node tests | **220/220 PASS** |
| Extension Node tests | **52/52 PASS** |
| `cargo fmt --all -- --check` | PASS |
| `git diff --check` | PASS |
| `node scripts/docs-audit.mjs` | PASS |
| Full workspace regression | Not run (D0/C1/D1/F partial) |

#### Windows-specific queue items

| Queue ID | Target | Priority / owner | Status | Deferred reason |
|---|---|---|---|---|
| `WQ-PLAN-C-D0-01` | Internal recovery facts, archive commit interruption and corrupt-record precedence | P1 / Windows Platform Owner | `NOT_RUN` | D0 Linux safety acceptance is complete; exact-source fresh Windows artifact and NTFS evidence are pending. Manual procedures: §D0 recovery in `windows-manual-steps.md`. |
| `WQ-PLAN-C-C1-01` | Filename template preview/commit equivalence, collision/traversal rejection and rename recovery | P1 / Windows Platform Owner | `BLOCKED` | Shared v2 production recovery/finalization remains incomplete; Windows path behavior additionally requires NTFS. Proceed after C1 implementation and formal Git handoff. |
| `WQ-PLAN-C-D1-01` | Independent JSON/YAML export switches, legacy TXT snapshot compatibility, and recovery when exports are disabled | P1 / Windows Platform Owner | `BLOCKED` | D1 remains intentionally inactive until v2 startup recovery and final-path consistency are proven; Windows artifact required. |
| `WQ-PLAN-C-E-01` | Per-tool downloader args via persisted spec → Sidecar/gallery-dl argv and Rust aria2 argv | P1 / Windows Platform Owner | `NOT_RUN` | Shared parser unit coverage exists; production allowlist/wiring not implemented. |
| `WQ-PLAN-C-F-01` | Theme persistence and versioned configuration exchange | P1 / Windows Platform Owner | `NOT_RUN` | Configuration/theme implementation not ready. |
| `WQ-PLAN-C-F-02` | Download/archive record export/import; individual JSON, ZIP and 7z | P1 / Windows Platform Owner | `NOT_RUN` | Record exchange implementation not ready. |
| `WQ-PLAN-C-B1B2-01` | v1/v2 execution-spec compatibility, unknown schema rejection, task reuse/retry/restart snapshot | P1 / Windows Platform Owner | `NOT_RUN` | Exact-source fresh artifact required. |

#### Manual verification steps to be executed on Windows after handoff

1. **D0 recovery (implemented; Windows NOT_RUN):** use a disposable NTFS archive root and synthetic media. Interrupt the process at each documented journal/manifest write, staging-to-final rename, and database-finalization boundary. Restart the exact artifact; verify the manifest version/hash, Tweet/Job identity, every final relative media path/size/SHA-256 and Telegram-intent reference. Repeat missing, corrupt and unknown-version records; each must fail explicitly without guessing or falling back to exports.
2. **C1 mapping (BLOCKED):** enter synthetic username/Tweet/media fixtures and compare the Rust-generated preview with committed names. Include Unicode, Windows reserved names, case-insensitive duplicates, invalid/missing template fields, extension preservation and traversal attempts. Force a commit interruption and restart; verify no overwrite and identical final paths in disk, SQLite, metadata and any Telegram payload.
3. **D1 exports (BLOCKED):** on separate fresh jobs run JSON/YAML combinations on/on, on/off, off/on and off/off. When both are enabled, compare the parsed canonical metadata DTO; preserve historical TXT snapshot semantics. Inspect archive files and confirm internal recovery remains readable and verified in every case. Interrupt and restart one exports-off job; verify no recovery dependence on user exports. Confirm an existing legacy archive is not rewritten.
4. **F configuration exchange (NOT_RUN):** export the dedicated config JSON and verify the warning banner. Import in a disposable profile; verify preview lists changed, preserved and excluded fields. Test a missing archive-directory/Sidecar path: the current local value must be preserved. Reject unknown schema and invalid values without changing the active config; verify no automatic process launch or restart.
5. **F record exchange (NOT_RUN):** separately export download and archive record files and confirm the warning banner. Import only one file and verify the UI explains which counterpart records are absent. Import both standalone files, then a ZIP and a 7z bundle containing the pair. Check preview and idempotent merge; inject path/size/hash conflict and confirm only the conflicting archive record is rejected. Verify archive files are never overwritten, no download is started, and no task becomes COMPLETE without matching verified facts. Try traversal, duplicate names, links and unexpected bundle entries; reject safely.

> Item 1 is implemented but Windows NTFS evidence is NOT_RUN. Items 2–5 are blocked or not ready and must not be marked complete until manual verification is executed on a Windows artifact built from the exact handoff source SHA.

> Authoritative queue: `docs/validation/windows-queue.md`. Windows items remain `NOT_RUN`/`BLOCKED` until manual verification is executed on a Windows artifact built from the exact handoff source SHA. No Windows PASS is claimed in this Linux session.

## Current working-tree status — 2026-10-08 (active)

- Branch: cross-platform/automatic-pairing-reconcile-20261002
- HEAD: 773fe64a9f8fe813a489fc4ddb675b32e0b9ddca
- Uncommitted files: crates/xarchive-storage/migrations/0017_archive_recovery_v2.sql; crates/xarchive-storage/src/archive_recovery.rs, file_store.rs, and lib.rs; desktop/src-tauri/src/executor.rs; docs/development/desktop-download-output-plan.md; docs/status/platform-handoff.md; docs/validation/windows-manual-steps.md and windows-queue.md.
- Resolved: `transition_archive_recovery_v2` now deserializes immutable plan data from `current.manifest_json` before reading/updating `rename_phase`; no schema or C1/D1 rejection semantics changed. `cargo test -p xarchive-storage --lib` PASS (103 passed, 0 failed); `cargo test -p xarchive-desktop --lib` PASS (268 passed, 0 failed).
- Startup dispatch now distinguishes legacy, InternalV1, InternalRenameV2 and unknown versions; v1 startup journal verification and unknown-version fail-closed are covered. Legacy jobs lacking both a spec and committed recovery facts fail as `ARCHIVE_RECOVERY_LEGACY_INCOMPLETE`, not as a new-contract missing-spec failure. Focused Linux results: Storage 106/106; Desktop startup recovery 5/5; format and diff checks PASS. This is only dispatch/classification work; v2 two-phase service replay, transactional finalization, attempt fencing and Telegram final-path updates remain incomplete. C1 remains fail-closed; do not allow D1 first. Windows checks are all `NOT_RUN`/`BLOCKED`; no Windows PASS is claimed.
- Direct Linux checks on this worktree: Download 35/35, Sidecar 63/63, Desktop Node selected 22/22. Full workspace regression NOT_RUN.
- C1 stays fail-closed; D1 gated. Windows items remain NOT_RUN/BLOCKED until manual artifacts are verified. Authoritative queue: docs/validation/windows-queue.md.

## Plan C continuation — 2026-10-08 (no accepted implementation)

- Historical checkpoint: Cross-platform Owner on branch `cross-platform/automatic-pairing-reconcile-20261002`, source baseline `773fe64a9f8fe813a489fc4ddb675b32e0b9ddca`; the worktree was uncommitted at that time. This is not the current worktree status; see the current record at the beginning of this file.
- Scope requested: complete Plan work not dependent on Windows, then consolidate Windows-only acceptance. The C1 service-recovery attempt was not accepted: `cargo check -p xarchive-storage --lib` failed on incomplete code; the attempted changes in `archive_service.rs` and `archive_recovery.rs` were reverted. All other pre-existing working-tree modifications were preserved. No commit or formal handoff was made.
- C1 shared blockers remain: transactional finalization contract and tests, PREPARED/COMMITTED v2 filesystem replay, final-directory and DB fact verification, atomic attempt fencing across service transitions, usable failpoints covering persistence/rename/commit/finalize, and startup invocation of v2 replay. Production v2 remains fail-closed. E's persisted tool arguments and actual Sidecar/aria2 argv wiring and F's theme/config/record exchange also remain shared implementation work; they are not Windows-only blockers.
- No new product validation is claimed for this continuation. Earlier Storage 106/106 and Desktop Rust 269/269 results belong to the prior working-tree check. Windows native/NTFS/GUI acceptance was not run; there is no formal handoff SHA or fresh Windows artifact. Run the consolidated manual procedures after shared implementation is complete, committed, and handed off.

## `/goal` continuation disposition — 2026-10-13

### 2026-10-20 execution checkpoint — B3–B5 authorization seam

- Source revision (HEAD): `75167af1be7a1959867a11f26bda62b60948bdd2`.
- Base: `4b8959e4` + `8eb38fc7` (B3-B5) + `739822d0` (P2 failure-owner contract).
- Working tree: clean after commit `75167af1`.

#### Completed non-Windows deliverables
- **L1 sidecar startup recovery circuit**: `SupervisorError::StartupCleanupIncomplete` carries `StartupFailureOwner`; `create_for_attempt` returns a genuine `StartupCleanupPending` owner; `resolve_session_run` maps failed same-owner retry to `SIDECAR_STARTUP_CLEANUP_INCOMPLETE`. Real-stuck-cleanup-owner fixture PASS (~4.2s).
- **B5 move-only facts publication**: `execute_archive_context` consumes `AttemptArchiveFacts` by move through `publish_verified_attempt_facts`; `JobExecutionResult/Error` move-only; `files_copied` carries `transfer_file_count`.
- **B3–B5 authorization seam**: `archive.rs` calls `publish_prepared_internal_rename_v2` with `DrainAuthorization::after_drain(job.job_id, facts_identity.attempt())` and `final_directory` as `session_destination`; Storage rejects PREPARED when either does not match manifest identity and final_directory.
- **Lifecycle trace**: `SessionExecutionBoundary::execute_on_runner` exercises runner capacity reservation; full exit matrix exercised by `resolve_session_run`.
- **Verification**: `cargo check --workspace` PASS; `cargo test -p xarchive-desktop -p xarchive-storage -p xarchive-sidecar-supervisor` 542 passed / 0 failed; `cargo fmt --all --check` PASS; `git diff --check` PASS; `node scripts/docs-audit.mjs` PASS. Clippy unchanged at pre-existing workspace baseline.

#### Blocked / not run
- **contained/delegated cgroup acceptance**: `production_factory_contained_handshake_and_drop_writer_group` remains `#[ignore]` (BLOCKED: no disposable delegated cgroup).
- **Full regression**: `cargo test --workspace --no-fail-fast` NOT_RUN (targeted verification only) — record `NOT_RUN`.

The Plan's B1/B2 statuses were reconciled with the inspected call graph; C1 B3–B7 remain shared implementation work and v2 remains fail-closed. F2/F3 were not started because the approved dependency sequence gates them on C1 and D1, and their precise shared contracts remain open. No production files changed. Documentation audit and `git diff --check` pass; full regression was not run. Windows-native work remains queued for a formal Git handoff and fresh artifact.
