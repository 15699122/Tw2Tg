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

## Archived handoff history

All prior cursors (`v0.3.0-pre9` and earlier, including `v0.2.x` and `v0.1.x` handoff logs) have been archived to [platform-handoff-history.md](platform-handoff-history.md).
