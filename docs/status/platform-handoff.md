# Current Platform Handoff

## Resume summary — authoritative cursor (2026-12-30, `v0.7.0` GA published on `main`, `V0_7_0_RELEASED`)

> Start here. Everything below this section is retained history and its state claims
> are not current.

### Cursor

- Phase: **Phase 12 + Phase 13A + Phase 13B / 13B-1 closed → `v0.7.0` GA published (`Latest` Release)**
- Owner: Windows Platform Owner (`dev`, `v0.7.0` GA published on `main` @ `40507c182505c978509117abe07cd15903e1662d`).
- Branch: **`dev`** (ahead of `main` only by post-release publication record commit; `v0.7.0` tag remains pinned at `40507c182505c978509117abe07cd15903e1662d`).
  - Phase 13B / 13B-1 implementation commit: `b9d5c4b8`
  - Phase 13B-1 Skydive acceptance archive commit: `6e06f9ed`
  - `v0.7.0` GA release tag target commit (`main`): `40507c182505c978509117abe07cd15903e1662d`
  - Decoupled component versions: `desktop` `0.7.0`, `sidecar` `0.1.0`, `extension` `0.3.1` (`alarms` permission), `gallery-dl` `1.33.0-dev:2026.12.07`.
- Status: **`V0_7_0_RELEASED`**
- GitHub Release: [`v0.7.0`](https://github.com/15699122/Tw2Tg/releases/tag/v0.7.0) (`XArchive v0.7.0`, `isPrerelease: false`, `isDraft: false`, published `2026-12-30T08:48:49Z`, 5 verified assets).
- CI & Publication runs (all **PASS** on `40507c18`):
  - `Linux CI` (`dev`): Run `52709333011` (`success`, `5m52s`)
  - `architecture-check` (`main`): Run `52711304363` (`success`)
  - `Windows Release Security Validation` (`main`): Run `52711304322` (`success`, `42s`)
  - `Windows Release Build` (`windows-release.yml`, tag `v0.7.0`): Run `52711492503` (`success`, `25m32s` — `Build Windows executable`, `Publish verified Windows assets`, and `Independent Windows WDIO` all green)
- Acceptance & post-release verification:
  - Live Codex Skydive acceptance: [`docs/validation/phase13a4-skydive-acceptance.md`](../validation/phase13a4-skydive-acceptance.md) + [`docs/validation/phase13b-skydive-acceptance.md`](../validation/phase13b-skydive-acceptance.md).
  - Official 5-asset SHA-256 parity vs `XArchive-v0.7.0-release-manifest.json` (`source_sha = 40507c18`) & isolated `full.7z` smoke (`xarchive-desktop.exe` clean launch/exit `0`, port `9223` `Listen=False`, `0` residual processes, worker `--help` exit `0`, `gallery-dl` `1.33.0-dev:2026.12.07` hash match, `extension 0.3.1` + `alarms`, `0` dirty files): **PASS** (recorded in [`docs/validation/windows-validation-history.md`](../validation/windows-validation-history.md)).
- Next action: plan Phase 14 (e.g., multi-source Watch / `RemoteChannelProvider`, live `SOURCE_EXHAUSTED` & `K > 0` spot-check, or optional close-while-downloading confirmation UX).

### Previous cursor (2026-12-30, `v0.7.0-pre2` Pre-release published on `dev`, `V0_7_0_PRE2_RELEASED`)

- Phase: **13A-4 closed → `v0.7.0-pre2` published** (ready to plan **Phase 13B**)
- Owner: Windows Platform Owner (`dev`, `v0.7.0-pre2` published; `main` untouched at `v0.6.0` GA `ae0347bd`).
- Branch: **`dev`**
  - Phase 13A implementation commit: `0b404d437bb9d4c2af2b6769777bcaa3043711f8`
  - Acceptance archive commit: `13cf54e9502afdcf8dd1603857ab2fafcb5ddb90`
  - Release tag `v0.7.0-pre2` target commit: `9b6f53bfdcdcb1afac7bce18d4cca60eac210348`
  - Decoupled component versions: `desktop` `0.7.0-pre2`, `sidecar` `0.1.0`, `extension` `0.3.1` (`alarms` permission added), `gallery-dl` `1.33.0-dev:2026.12.07`.
- Status: **`V0_7_0_PRE2_RELEASED`**
- GitHub Pre-release: [`v0.7.0-pre2`](https://github.com/15699122/Tw2Tg/releases/tag/v0.7.0-pre2) (`XArchive v0.7.0-pre2`, `isPrerelease: true`, `isDraft: false`, 5 verified assets; `v0.6.0` remains `Latest`).
- CI & Publication runs (all **PASS** on `9b6f53bf`):
  - `Linux CI`: Run `52667189876` (`success`)
  - `Windows Release Security Validation`: Run `52667189936` (`success`)
  - `Linux Pre-Release` (`pre-release.yml`): Run `52671820412` (`success`)
  - `Windows Release Build` (`windows-release.yml`): Run `52672550090` (`success` — `Build Windows executable`, `Publish verified Windows assets`, and `Independent Windows WDIO` all green)
- Acceptance & post-release verification:
  - Phase 13A-4 live Codex Skydive acceptance: [`docs/validation/phase13a4-skydive-acceptance.md`](../validation/phase13a4-skydive-acceptance.md) (P1-01/P1-02/P1-03/P2-03 all **CLOSED / PASS**; reused for `v0.7.0-pre2` because diff from accepted source is version/docs metadata only).
  - Official 5-asset SHA-256 parity vs CI manifest & isolated `full.7z` smoke launch (`xarchive-desktop.exe` clean launch/exit, port `9223` isolated, `0` residual processes, worker `--help` exit `0`, `gallery-dl` `1.33.0-dev:2026.12.07` hash match, `0` dirty files): **PASS** (recorded in [`docs/validation/windows-validation-history.md`](../validation/windows-validation-history.md)).
- Next action: hand off or begin **Phase 13B** planning — **P0**: historical bookmarks backfill beyond `max_tweets_per_run`, live `K > 0` top-of-bookmarks spot-check, failed/cancelled re-discovery & long-running backoff; **P1**: Watch `created`/`reused`/`skipped` UI observability & FTS5 polish; **P2**: multi-source Watch, `RemoteChannelProvider`, and supply-chain attestation.

### Previous cursor (2026-12-28, Phase 13A + 13A-2 + 13A-3 reliability & packaging closure on `dev`, `WINDOWS_LOCAL_VERIFIED_PENDING_SKYDIVE_RECHECK`)

- Owner: Windows Platform Owner (**纯 Windows 临时单侧开发模式**，在本地 `dev` 工作区完成 Phase 13A + 13A-2 + 13A-3 闭环修复与全量验证，暂未 push，待人工审阅提交及 Skydive 补验).
- Branch: **`dev`** (source base `3618f59d`, ahead of `v0.6.0` GA `ae0347bd`; component versions kept decoupled: `desktop` `0.7.0-pre1`, `sidecar` `0.1.0`, `extension` `0.3.1`).
- Phase 13A + 13A-2 + 13A-3 changes (working tree on `3618f59d`):
  - **P1-01 / P1-03 (`CROSS_PLATFORM_CHANGE_REQUIRED` — Sidecar V2 protocol & shared discovery contract)**:
    - Fixed `DiscoveryRunner.scan_metadata()` short-circuit bug in `sidecar/src/xarchive_downloader/extraction.py` so plain-text stdout lines from `DownloadJob` no longer skip `metadata_paths(work_dir)` scanning.
    - Switched `build_discovery_command` in `sidecar/src/xarchive_downloader/gallery_commands.py` from directory-scoped `--write-info-json` (which overwrote a single `info.json` per directory and collapsed multi-tweet bookmarks to 1 candidate) to per-tweet metadata postprocessor `-P metadata -O event=post -O filename={tweet_id}.info.json`, empirically verified on `gallery-dl 1.33.0-dev:2026.12.07` to emit individual `{tweet_id}.info.json` files for both media and text-only tweets.
    - Added structured `DiscoveryStats` (`raw_records`, `parsed_records`, `rejected_records`, `filtered_records`, `emitted_candidates`, `stop_reason` across `COMPLETED`/`EMPTY_SOURCE`/`KNOWN_BOUNDARY`/`MAX_CANDIDATES`/`AUTH_REQUIRED`/`RATE_LIMITED`/`EXTRACTOR_NO_OUTPUT`/`PARSE_FAILED`) to `crates/xarchive-protocol/src/sidecar_v2/`, `sidecar/src/xarchive_downloader/worker_v2.py`, `desktop/src-tauri/src/production/discovery.rs`, `desktop/src-tauri/src/batch/discovery.rs`, and `desktop/src-tauri/src/watch/runner.rs`, unconditionally logging sanitized `discovery_summary` for both zero and non-zero candidate runs (normal and early-stop) and preventing exit-0 zero-output/parse-failed runs from being silently recorded as `SUCCEEDED`.
  - **P1-02 (Extension MV3 auto-reconnect — Skydive 实机签收 PASS)**: Preserved 8.5s fast backoff `DEFAULT_RETRY_DELAYS_MS = [500, 1000, 2000, 5000]` in `extension/src/websocket-bridge.js` and added MV3 `chrome.alarms` low-frequency recovery (30s period) + controlled `tabs.onActivated` / `windows.onFocusChanged` wakeups in `extension/src/background.js` and `extension/manifest.json` (`alarms` permission), preserving single-connection invariant and blocking retry storms on `auth_failed`/`auth_timeout`/disabled states. **Verified PASS on Skydive live machine; code frozen in 13A-2.**
  - **P2-01 (`CROSS_PLATFORM_REVIEW_REQUIRED` — Storage lifecycle ordering)**: Added creation-order constraint `(created_at < current.created_at OR (created_at = current.created_at AND rowid < current.rowid))` to terminal superseded-job cleanup in `crates/xarchive-storage/src/database/jobs/lifecycle.rs` so concurrent or newer retries for the same tweet are never deleted.
  - **P2-03 (Desktop UI status clarity + event-driven real-time WS push)**: Separated `Native Host` registration status from `Extension WebSocket` live connection status in `desktop/src/lib/ui-state.ts`, `desktop/src/components/connection-status.tsx`, `desktop/src/pages/dashboard-page.tsx`, and `desktop/src/pages/settings-page.tsx`, and wired backend WebSocket connect/auth/disconnect transitions (`websocket_transport.rs` -> `runtime.rs` -> `lib.rs` emitting `extension:status-changed` -> `main.tsx` `subscribeExtensionStatusChanged`) for real-time UI sync without manual refresh.
  - **Portable `gallery-dl.exe` SHA-256 enforcement & PyInstaller Worker startup gate (Phase 13A-3)**:
    - Tightened `desktop/scripts/gallery-license.mjs` and `desktop/scripts/build-portable-windows.mjs` (plus optional `PORTABLE_GALLERY_DL_DIRECTORY` and post-copy verification) to strictly reject any `gallery-dl.exe` whose SHA-256 does not match the `2026.12.07` pin in `desktop/scripts/windows-external-assets.json`, preventing stale `1.32.12` binaries from entering Full portable artifacts.
    - Fixed `sidecar/pyinstaller/xarchive-downloader.spec` `source_root` (`Path(SPECPATH).parent / "src"` + `sys.path` insertion before `collect_submodules`) so local and CI PyInstaller builds consistently use the absolute-import `sidecar/pyinstaller/entrypoint_v2.py` (never `__main__.py`), keeping `python -m xarchive_downloader` unchanged, and added `sidecar/tests/test_entrypoint.py` regression coverage.
    - Added `verifyPackagedWorker` startup smoke gate in `desktop/scripts/build-portable-windows.mjs` (verifying packaged `xarchive-downloader.exe --help` exits `0` and completes a v2 `hello -> ready -> shutdown` handshake, with `PORTABLE_SKIP_WORKER_SMOKE=1` opt-out for mock-worker unit tests).
  - **P2-09 (Handoff cursor)**: Updated this authoritative cursor to reflect `dev` @ `3618f59d` + Phase 13A / 13A-2 / 13A-3 local verification state.
- Skydive live sign-off status:
  - **PASS**: P1-02 long-disconnect Edge extension auto-recovery after Desktop downtime; P2-03 real-time UI refresh of `扩展 WebSocket` status; `gallery-dl 1.33.0-dev:2026.12.07` SHA-256 parity.
  - **Pending re-check on Phase 13A-3 isolated portable ZIP (`tw2tg-phase13a3-build`)**:
    1. P1-01 / P1-03: Live authenticated `https://x.com/i/bookmarks` Watch discovery on verified `1.33.0-dev:2026.12.07` + fixed PyInstaller `xarchive-downloader.exe` (verify multi-tweet bookmarks produce >1 candidates via per-tweet `{tweet_id}.info.json` and log full `discovery_summary` with `DiscoveryStats`).
- Next action: review `git diff`, commit Phase 13A + 13A-2 + 13A-3 changes locally on `dev`, run Skydive re-check on the Phase 13A-3 isolated portable ZIP, and hand off `CROSS_PLATFORM_CHANGE_REQUIRED` (`DiscoveryStats` Sidecar V2 schema) / `CROSS_PLATFORM_REVIEW_REQUIRED` (`lifecycle.rs` cleanup guard) for Linux CI verification when ready to push.

### Previous cursor (2026-12-26, `v0.7.0-pre1` pre-release prep on `dev`, `READY_FOR_PRE_RELEASE_CI`)

- Owner: Windows Platform Owner (preparing `v0.7.0-pre1` pre-release on `dev` from `5b173ab7`; committing and verifying `Linux CI` before dispatching `pre-release.yml`).
- Branch: **`dev`** (source base `5b173ab7`, ahead of `v0.6.0` GA `ae0347bd`).
- Phase 12 status: **COMPLETE** — Batch 1 (`5f7c6c63`, `Linux CI` `51928148287` PASS), Batch 2 (`94c76e46` + `de648b6a`, `Linux CI` `51929998366` PASS), Batch 3 (`07a7e055`, `Linux CI` `51931593731` PASS), and Batch 4 (`5b173ab7`, `Linux CI` `51933055819` Attempt 2 PASS, 0 annotations).
- Release notes: [`docs/release/notes/v0.7.0-pre1.md`](../release/notes/v0.7.0-pre1.md) (indexed in [`docs/release/release-history.md`](../release/release-history.md); `extension/manifest.json` stays decoupled at `0.3.1`, `sidecar/pyproject.toml` stays decoupled at `0.1.0`).
- Next action: commit and push `v0.7.0-pre1` prep changes to `origin/dev`, verify `Linux CI` green with 0 annotations, confirm remote has no `v0.7.0-pre1` tag/release conflict, and await explicit confirmation before dispatching `.github/workflows/pre-release.yml`.

### Previous cursor (2026-12-26, Phase 12 Watch Closure + X Bookmarks Polling on `dev`, `COMPLETE`)

- Owner: Windows Platform Owner (Phase 12 Watch closure enhancements & X Bookmarks scheduled polling on `dev`, post-`v0.6.0` GA `ae0347bd`).
- Branch: **`dev`** (base `v0.6.0` GA `ae0347bd`, with Phase 12 Batch 1–4 merged and verified green on `Linux CI`).
- Phase 12 progress:
  - **Batch 1 (`5f7c6c63`, `Linux CI` Run `51928148287` PASS, 0 annotations)**: Watch config & `watch_targets` included in `schema_version = 2` archive migration snapshots (zero secrets, anti-storm `next_run_at` stagger, `u64` watermark merge) and local `ConfigurationExchange`.
  - **Batch 2 (`94c76e46` + Linux test fix `de648b6a`, `Linux CI` Run `51929998366` PASS, 0 annotations)**: Dual-mode Sidecar discovery early-stop (account pinned-safe consecutive-2 watermark stop + bookmarks consecutive known-ID stop + `max_candidates` cap + graceful tree termination) and `https://(x|twitter).com/i/bookmarks` protocol whitelist (2,000 IDs verified well under 1 MiB frame limit).
  - **Batch 3 (`07a7e055`, `Linux CI` Run `51931593731` PASS, 0 annotations)**: SQLite `0028_watch_sources.sql` lossless table rebuild (`UNIQUE(source_type, source_key)` with out-of-tx `PRAGMA foreign_keys = OFF` + `PRAGMA foreign_key_check` preserving `watch_runs`), multi-source storage & migration snapshot real columns, `WatchRunner`/`WatchScheduler` dual-mode early-stop wiring, and `ts-rs` contract sync.
  - **Batch 4 (`5b173ab7`, `Linux CI` Run `51933055819` Attempt 2 PASS, 0 annotations)**: `request_live_cookies_detailed` + `refresh_watch_cookies_and_resume` (100% compatible with `0.3.1` extension; never unpauses on offline/timeout/logged-out), `WatchBookmarksCard` shortcut UI, `AUTH_REQUIRED` one-click cookie refresh & Settings link, bookmarks desktop notification copy, and unit tests.

### Previous cursor (2026-12-26, `v0.6.0` GA release on `main`, `RELEASED`)

- Owner: Windows Platform Owner (preparing `v0.6.0` formal GA release from `dev` `f26f3210` → `main`, stopping before tag push for final confirmation).
- Branch: **`dev`** (ahead of `v0.6.0-pre2` `c9b1e936` via post-`pre2` verification fix commit `f26f3210`, `Linux CI` Run `51918741534` PASS).
- Release notes: [`docs/release/notes/v0.6.0.md`](../release/notes/v0.6.0.md) (Simplified Chinese GA notes, indexed in [`docs/release/release-history.md`](../release/release-history.md); `extension/manifest.json` stays decoupled at `0.3.1`, `sidecar/pyproject.toml` stays decoupled at `0.1.0`).
- Post-`pre2` verified fixes (`f26f3210`): Telegram upload non-2xx JSON error parsing & oversized photo-to-document transparent fallback (`PHOTO_INVALID_DIMENSIONS` etc.), manual Telegram backfill `tg-push-*` job tracking & cross-tweet idempotency fix, Archive Library masonry photo-wall layout, Shift+click range selection across multi-select views, sidebar service-status scroll alignment with `ResizeObserver`, and removal of excessive Settings bottom whitespace.
- Next action: commit `v0.6.0` release prep to `dev`, verify `Linux CI` green, merge `dev` into `main` and verify `main` CI green, then await final user confirmation before pushing `v0.6.0` tag to trigger `.github/workflows/windows-release.yml`.

### Previous cursor (2026-12-24, `v0.6.0-pre2` pre-release on `dev`, `RELEASED`)

- Owner: Windows Platform Owner (preparing `v0.6.0-pre2` on `dev` from `d1dc2718`; committing and verifying `Linux CI` before dispatching `pre-release.yml`).
- Branch: **`dev`** (source base `d1dc2718`, ahead of `v0.6.0-pre1` `0cba210f`).
- Phase 11 status: **COMPLETE** — Batch 1 (`36365a3b`, Linux CI `51329144875` PASS), Batch 2 (`39d07a31`, Linux CI `51331683887` PASS), Batch 3 (`048b8417`, Linux CI `51334278301` PASS), plus Windows containment E2E PID marker race fix (`d1dc2718`, Linux CI `51484436797` PASS).
- Release notes: [`docs/release/notes/v0.6.0-pre2.md`](../release/notes/v0.6.0-pre2.md) (indexed in [`docs/release/release-history.md`](../release/release-history.md); `extension/manifest.json` stays decoupled at `0.3.1`, `sidecar/pyproject.toml` stays decoupled at `0.1.0`).
- Next action: push `v0.6.0-pre2` prep commit to `origin dev`, verify `Linux CI` green with 0 annotations, confirm remote has no `v0.6.0-pre2` tag/release conflict, and await explicit confirmation before dispatching `.github/workflows/pre-release.yml`.

### Previous cursor (2026-12-23, Phase 11 Watch Mode Batch 1–3 completed on `dev`)

- Owner: Windows Platform Owner (Phase 11 Scheduled Incremental Polling / Watch Mode implemented on `dev` across 3 atomic batches).
- Branch: **`dev`** (ahead of `v0.6.0-pre1` baseline `94a947ba`; pre-Phase-11 fixes & polish landed at `baa8ded4` / `8c172a70` with Linux CI Run `51327184435` PASS).
- Phase 11 progress:
  - **Batch 1 (`36365a3b`, Linux CI Run `51329144875` PASS)**: SQLite migration `0027_watch_subscriptions.sql`, `xarchive-storage` Watch repository (`watch_targets` + 20-row `watch_runs` retention, `u64` Snowflake watermark, re-enable reset), and global `WatchConfig` (`>= 15` min lower bound).
  - **Batch 2 (`39d07a31`, Linux CI Run `51331683887` PASS)**: `BatchFilters.tags`, `desktop/src-tauri/src/watch/` single-flight `WatchScheduler` (jitter, exponential backoff, queue-pause cooperation, manual trigger regardless of global switch, auth/failure circuit-breaker, offline `FakeWatchRunner` tests), 8 Tauri commands, 2 events (`watch:status-changed` / `watch:run-completed`), and 7 `ts-rs` generated DTOs (0 `bigint`).
  - **Batch 3 (`048b8417`, Linux CI Run `51334278301` PASS)**: `desktop/src/lib/watch-api.ts`, `desktop/src/components/watch-panel.tsx`, `batches-page.tsx` sub-tabs, root-level `watch:run-completed` desktop notifications (silent on empty runs), and `desktop/test/watch-ui.test.mjs`.

### Previous cursor (2026-12-23, `v0.6.0-pre1` pre-release prep on `dev`, `READY_FOR_PRE_RELEASE_CI`)

- Owner: Windows Platform Owner (preparing `v0.6.0-pre1` on `dev` from `0eb34a60`; awaiting confirmation before commit, push, and `pre-release.yml` dispatch).
- Branch: **`dev`** (source base `0eb34a60`, ahead of `v0.5.0` GA `fca8fce2`).
- Phase 10 status: **COMPLETE** — desktop frontend migrated 100% to TypeScript/TSX (`72` `ts-rs` generated DTO contracts in `desktop/src/types/generated/`, `npm run check` enforces `tsc --noEmit`), Rust production sources all `< 1,000` lines under `scripts/architecture-policy.json`, and non-release `.github/workflows/linux-ci.yml` enabled for `dev`.
- Release notes: [`docs/release/notes/v0.6.0-pre1.md`](../release/notes/v0.6.0-pre1.md) (Simplified Chinese pre-release notes; `extension/manifest.json` stays decoupled at `0.3.1`, `sidecar/pyproject.toml` stays decoupled at `0.1.0`).
- Next action: review & commit `v0.6.0-pre1` prep changes to `origin dev`, wait for `Linux CI` green, then dispatch `.github/workflows/pre-release.yml` (`release_tag: v0.6.0-pre1`, `release_title: XArchive v0.6.0-pre1`, `source_ref: dev`) and enter Phase 11 planning.

### Previous cursor (2026-12-22, `v0.5.0` GA release on `main`, `RELEASED`)

- Owner: Windows Platform Owner (authorized to prepare `v0.5.0` release notes, fast-forward merge `dev` to `main`, tag `v0.5.0`, and monitor GA release publication).
- Branch: **`main`** (fast-forwarded from `dev`; `v0.5.0` tag pushed to trigger `.github/workflows/windows-release.yml`).
- Release notes: [`docs/release/notes/v0.5.0.md`](../release/notes/v0.5.0.md) (Simplified Chinese GA notes; explicitly excludes MTProto client, Authenticode signing, MSI/NSIS installers, and Linux desktop packages).
- Pre-release verification chain:
  - `v0.5.0-pre1` (`9d5071b5`, delivery ledger, reconcile engine, `ChatExport_*` watcher, `v0.4.x` backup & `schema_version = 2` snapshots);
  - `v0.5.0-pre2` (Linux `pre-release.yml` Run `50756106656` PASS, Windows `windows-release.yml` Run `50757050933` PASS; P0 auto-tag routing, Local Bot API upload limits, FTS5 search, safe media purge, `ts-rs` typegen, CI Composite Actions);
  - `v0.5.0-pre3` (Linux `pre-release.yml` Run `51045661660` PASS, Windows `windows-release.yml` Run `51046370064` PASS; `actions/cache@v5.1.0`, SHA-256 hard-link dedup, `InternalV1` retirement, Top 4 Rust module splits) + `begin_archive_attempt` SQLite CAS hardening (`90ccda6f`).
- Next action: monitor `windows-release.yml` triggered by `v0.5.0` tag and verify GitHub Release `v0.5.0` (`isPrerelease: false`, `isDraft: false`, 5 assets).

### Previous cursor (2026-12-18, `v0.4.2` GA release on `main`, `RELEASED`)

### Previous cursor (2026-12-15, `v0.4.2-pre1` desktop notifications closure on `dev`)

### Previous cursor (2026-12-14, `v0.4.1` GA release on `main`, `RELEASED`)

- Owner: Windows Platform Owner (full-stack authorized for `v0.4.1` GA release).
- Branch: **`main`** @ `8a200cf3` (aligned with `dev`).
- Release notes: [`docs/release/notes/v0.4.1.md`](../release/notes/v0.4.1.md) (Simplified Chinese GA notes; explicitly excludes Authenticode signing, MSI/NSIS installers, and Linux desktop packages).
- Pre-release verification chain: `v0.4.1-pre1` (Linux `49195358618`, Windows `49195975134`, clean-artifact & dual-binary port `9223` isolation PASS) + archive-root `Tweets/` index rebuild (`5b45a170`), topbar responsive wrap fix (`ce3d0e03`), and verified Dependabot upgrades (`5a33eee6`).

### Previous cursor (2026-12-14, `v0.4.1-pre1` dual-platform CI PASS on `dev`)

- Owner: Windows Platform Owner (full-stack authorized on `dev` @ `3dc58f51` for `v0.4.1-pre1` closure, branch cleanup, dual-platform CI, and clean-artifact verification).
- Branch: **`dev`** (ahead of `main` @ `5caaf16a`).
- Completed in `v0.4.1-pre1` (`772a503b`..`3dc58f51`):
  - Windows system static HTTP proxy forwarding to `aria2c`;
  - Browser extension virtual-scroll auto-collect fix & batch panel UX upgrade;
  - Telegram unsent filter, manual re-enqueue, and post-confirmation safe local media purge (`migration 0022`);
  - Task-level auto-retry / 429 queue pause + Extension ↔ Desktop `query_account_summary` / `list_common_tags` / `BrowserTweet.tags` protocol integration;
  - Protocol JSON Schema alignment, `scripts/architecture-baseline.json` sync (`328` files, `0` findings, `0` exceptions), version bump to `0.4.1`, and `docs/release/notes/v0.4.1-pre1.md`.
- Repository branch & worktree hygiene:
  - Removed 4 merged temporary worktrees (`.worktrees/feat-batch4`, `feat-ext-batch1`, `feat-telegram-batch3`, `fix-windows-system-proxy-aria2`); retained `.worktrees/feat-desktop-notifications` (uncommitted Batch 2 work).
  - Deleted 25 obsolete local branches and 19 obsolete remote branches; preserved `main`, `dev`, all `v*` tags, and 4 open Dependabot PR branches (`#43`–`#46`).
- `v0.4.1-pre1` dual-platform CI & clean-artifact verification (**PASS**):
  - **Linux Pre-Release CI** (`pre-release.yml`, Run `49195358618`): **PASS** (auto-created `v0.4.1-pre1` Pre-release and dispatched Windows Release Build).
  - **Windows Release Build CI** (`windows-release.yml`, Run `49195975134`): **PASS** (`Build Windows executable`, `Publish verified Windows assets`, and `Independent Windows WDIO` all `success`).
  - **Clean-environment artifact & dual-binary isolation check** (`validation-artifacts/v0.4.1-pre1/`): **PASS**
    - `XArchive-v0.4.1-pre1-windows-x64-full.7z`: `49E24C41B588B2869A87B5C237554D715260521EA057293D3E87362417CCD22C`
    - `XArchive-v0.4.1-pre1-extension.7z`: `1C3E2BBFB83367AB16ED37290CE648AADD402628099F014D897921A8C4EE3E78`
    - `package-manifest.json` verified: `"desktop": "xarchive-desktop.exe"` (`25,405,952` bytes), `"desktop_debug": "xarchive-desktop_debug.exe"` (`27,636,224` bytes), `"release_tag": "v0.4.1-pre1"`, `"package_type": "full"`.
    - Dual-binary port `9223` isolation verified: `xarchive-desktop.exe` `Listen=False`; `xarchive-desktop_debug.exe` `Listen=True`.
  - **Live interactive spot-checks** (`NOT_RUN` — non-intrusive automated run; all unit/integration tests and CI Independent WDIO PASS): live X page extension panel (`上次至今 (MM-DD)`, common tag pills, auto-scroll cutoff, tag writeback), foreground Desktop UI (`下载配置` auto-retry save/echo, `任务记录` queue pause banner), live Telegram Bot send/purge, and live Windows static HTTP proxy `aria2c` inheritance.

### Previous cursor (2026-12-13, `v0.4.0` GA release on `main`, `RELEASED`)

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
