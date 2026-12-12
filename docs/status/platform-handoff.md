# Current Platform Handoff

## Resume summary — authoritative cursor (2026-12-12, `v0.4.0-pre2` dual-platform CI PASS on `dev`, `READY_FOR_GA_DECISION`)

> Start here. Everything below this section is retained history and its state claims
> are not current.

### Cursor

> **SUPERSEDED EVIDENCE (2026-12-13):** the evidence below came from a build published under the tag `v0.4.0-pre2`. Per `docs/release/release-policy.md` §7.2 the number was re-aligned to `v0.4.0-pre1` and the release is being rebuilt; run IDs, SHA-256 and the `release_tag` below are replaced after the rebuild.

- Owner: Windows Platform Owner (full-stack authorized on `dev` @ `aeb7928`; Linux compatibility verified by GitHub Actions CI).
- Branch: **`dev`** (ahead of `main` @ `f7a6478`).
- `v0.4.0-pre2` dual-platform CI & artifact verification (**PASS**):
  - **Linux Pre-Release CI** (`pre-release.yml`, Run `48987103117`, `5m18s`): **PASS** (`cargo fmt`, `cargo test --workspace`, `cargo clippy`, `pytest sidecar/tests`, `npm run check/test`, Simplified Chinese release notes check, auto-created `v0.4.0-pre2` pre-release).
  - **Windows Release Build CI** (`windows-release.yml`, Run `48987630527`, `26m57s`): **PASS** (`Build Windows executable` `24m38s` with dual binaries `xarchive-desktop.exe` + `xarchive-desktop_debug.exe`, `Independent Windows WDIO` `2m40s` PASS, `Publish verified Windows assets` `22s` PASS).
  - **Clean-environment artifact & dual-binary isolation check** (`dist-portable/v0.4.0-pre2/`): **PASS**
    - `XArchive-v0.4.0-pre2-windows-x64-full.7z`: `369eb7d4e8e09fc141b2cb242224ac488395899e4214a4cbe084bf9177cc969f`
    - `XArchive-v0.4.0-pre2-windows-x64.7z`: `49c224e8bf58a7aa2e74dc56cf3b5ef44987079b5ea3d2d34806a476ba8deb27` (contains both `xarchive-desktop.exe` and `xarchive-desktop_debug.exe`)
    - `XArchive-v0.4.0-pre2-extension.7z`: `53368396b24d7f52eec643997a72296ef6e357147274db03c525b7dbf2d5d133`
    - Extracted `xarchive-desktop.exe`: `3c073396ee6fb16bce38d9c4983d1c7af398eebcce389dee7e47fc7bf6d85e60` (`23,406,080` bytes) — launched cleanly (`Title=XArchive`), **no** `127.0.0.1:9223` (`mcp-bridge` disabled).
    - Extracted `xarchive-desktop_debug.exe`: `73fcc93fad5dff331be2af8ef0d92e90fa104e2b2187fe067e2b5fa36f0144a5` (`25,482,752` bytes) — launched cleanly (`Title=XArchive`), listening on `127.0.0.1:9223` (`mcp-bridge` enabled).
    - `package-manifest.json` verified: `"desktop": "xarchive-desktop.exe"`, `"desktop_debug": "xarchive-desktop_debug.exe"`, `"release_tag": "v0.4.0-pre2"`.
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
