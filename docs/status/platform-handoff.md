# Current Platform Handoff

## Resume summary — authoritative cursor (2026-12-13, `v0.4.0` GA release on `main`, `RELEASING`)

> Start here. Everything below this section is retained history and its state claims
> are not current.

### Cursor

- Owner: Windows Platform Owner (full-stack authorized for `v0.4.0` GA release).
- Branch: **`main`** (fast-forwarded from `dev`; `v0.4.0` tag pushed to trigger `.github/workflows/windows-release.yml`).
- Release notes: [`docs/release/notes/v0.4.0.md`](../release/notes/v0.4.0.md) (Simplified Chinese GA notes; explicitly excludes live Telegram send, Authenticode signing, MSI/NSIS installers, and Linux desktop packages).
- Pre-release verification chain: `v0.4.0-pre1` (Linux `48994131418`, Windows `48994705426`) → `v0.4.0-pre2` → `v0.4.0-pre3` (Linux `49084352618`, Windows `49084850156`, dual-binary port `9223` isolation & foreground GUI smoke PASS).

### Previous cursor (2026-12-13, `v0.4.0-pre3` dual-platform CI PASS on `dev`)

- Owner: Windows Platform Owner (full-stack authorized on `dev` @ `d0a9289`; Linux compatibility verified by GitHub Actions CI).
- Branch: **`dev`** (ahead of `main` @ `f7a6478`).
- Completed in `v0.4.0-pre3` (`78dfb7a` + `d0a9289`):
  - Behavior-equivalent modular split of the remaining 4 >1000-line Rust production files (`crates/xarchive-storage/src/database/jobs/`, `desktop/src-tauri/src/commands/records/`, `desktop/src-tauri/src/transport/`, `desktop/src-tauri/src/windows_transport/`), `scripts/architecture-baseline.json` synced (`328` files, `0` findings, `0` exceptions).
- `v0.4.0-pre3` dual-platform CI & artifact verification (**PASS**):
  - **Linux Pre-Release CI** (`pre-release.yml`, Run `49084352618`): **PASS** (`5m39s` — `cargo fmt`, `cargo test --workspace`, `cargo clippy`, `pytest sidecar/tests`, `npm run check/test`, Simplified Chinese release notes check, auto-created `v0.4.0-pre3` pre-release).
  - **Windows Release Build CI** (`windows-release.yml`, Run `49084850156`): **PASS** (`Build Windows executable` `18m45s`, `Publish verified Windows assets` `29s`, `Independent Windows WDIO` `1m57s`).
  - **Clean-environment artifact & dual-binary isolation check** (`dist-portable/v0.4.0-pre3/`): **PASS**
    - `XArchive-v0.4.0-pre3-windows-x64-full.7z`: `8E928CC715D9B22497924EC3C336653188E8D6E6E0E2A0188F37C88E7B523DBF`
    - `XArchive-v0.4.0-pre3-extension.7z`: `B9AAC9AB4BB1DFF4ABEA37D57835182D86C9E3AA9098633A8FFAB0C1E4C543C5`
    - `package-manifest.json` verified: `"desktop": "xarchive-desktop.exe"` (`25,231,360` bytes), `"desktop_debug": "xarchive-desktop_debug.exe"` (`27,445,760` bytes), `"release_tag": "v0.4.0-pre3"`, `"package_type": "full"`.
    - Dual-binary port `9223` isolation verified: `xarchive-desktop_debug.exe` listens on `127.0.0.1:9223`; `xarchive-desktop.exe` does **not** listen on `9223`.
  - **Foreground GUI smoke (`xarchive-desktop.exe`, `windows-computer-use` UI tree)**: **PARTIAL PASS**
    - Verified cleanly on foreground: portable directory creation (`创建便携目录`), `工作台`, `归档库` (search/filters, `自动标签 (0)` rule panel, `快速完整性巡检`, `SHA-256 深度巡检`), `账号归档`, `应用设置` (`外观主题`, `归档输出设置`, `记录导入`, `Core Bootstrap`, `Sidecar 配置`, `浏览器 Extension`), and clean window close.
    - **Deferred live-environment items** (`BLOCKED` / `NOT_RUN` — environment capability, not product defect): Edge `/i/bookmarks` live streaming + Extension interaction (`BLOCKED`: running Edge has no `--remote-debugging-port=9222` CDP enabled; avoided restarting user's active Edge), `100% DPI` display check (`NOT_RUN`: primary display is `2560×1600` scaled >100%), and cross-version portable Updater live download (`NOT_RUN`: awaiting newer tag above `v0.4.0-pre3`).

### Previous cursor (2026-12-12, `v0.4.0-pre1` dual-platform CI PASS on `dev`)

- Owner: Windows Platform Owner (full-stack authorized on `dev` @ `f6e3ab4`; Linux compatibility verified by GitHub Actions CI).
- Branch: **`dev`** (ahead of `main` @ `f7a6478`).
- `v0.4.0-pre1` dual-platform CI & artifact verification (**PASS**):
  - **Linux Pre-Release CI** (`pre-release.yml`, Run `48994131418`): **PASS** (`cargo fmt`, `cargo test --workspace`, `cargo clippy`, `pytest sidecar/tests`, `npm run check/test`, Simplified Chinese release notes check, auto-created `v0.4.0-pre1` pre-release).
  - **Windows Release Build CI** (`windows-release.yml`, Run `48994705426`): **PASS** (`Build Windows executable` with dual binaries `xarchive-desktop.exe` + `xarchive-desktop_debug.exe`, `Independent Windows WDIO` PASS, `Publish verified Windows assets` `22s` PASS).
  - **Clean-environment artifact & dual-binary isolation check** (`dist-portable/v0.4.0-pre1/`): **PASS**
    - `XArchive-v0.4.0-pre1-windows-x64-full.7z`: `d77a456565b98740e8941ad29dfd42e453e53feb894023fa2a9533393f89a57a`
    - `XArchive-v0.4.0-pre1-windows-x64.7z`: `9f81a0a6c0a05587de506a8666f95e98a4b35f2888290700b09db385ca538f77` (contains both `xarchive-desktop.exe` and `xarchive-desktop_debug.exe`)
    - `XArchive-v0.4.0-pre1-extension.7z`: `248b284288b5b567e605794504fd8c7a99d6653ce4b69de25f0e48f36f937ce3`
    - Extracted `xarchive-desktop.exe`: `178732bae4905c9005d30735325a85797bd752e97a85da76a8d92bfb8eb59ab1` (`23,406,080` bytes) — launched cleanly (`Title=XArchive`), **no** `127.0.0.1:9223` (`mcp-bridge` disabled).
    - Extracted `xarchive-desktop_debug.exe`: `987fdbeac8fbebd7a3ff19e5eb951da8bf630655f1e4a86b82b066c007334ca0` (`25,482,752` bytes) — launched cleanly (`Title=XArchive`), listening on `127.0.0.1:9223` (`mcp-bridge` enabled).
    - `package-manifest.json` verified: `"desktop": "xarchive-desktop.exe"`, `"desktop_debug": "xarchive-desktop_debug.exe"`, `"release_tag": "v0.4.0-pre1"`.
  - **Deferred interactive GUI spot-checks** (`NOT_RUN` — primary display occupied by fullscreen app during automated run; unit/integration tests & CI Independent WDIO UI readiness gate all PASS): live Edge `/i/bookmarks` streaming pause/resume, Archive Library open-folder click, completeness audit UI click, and multi-account Watchlist Sync UI click.

### Previous cursor (2026-12-10, `v0.3.1` stabilization batch on `dev`)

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

## Archived handoff history

All prior cursors (`v0.3.0-pre9` and earlier, including `v0.2.x` and `v0.1.x` handoff logs) have been archived to [platform-handoff-history.md](platform-handoff-history.md).
