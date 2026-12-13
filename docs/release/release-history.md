# Release History

Owner: Cross-platform Owner.
Status: `ACTIVE` — index of what exists for each version. Detailed per-version facts live in [`notes/`](notes/); the rules that produced them live in [`release-policy.md`](release-policy.md).

This file is an index, not a second copy of the release notes. It answers "does this version exist, what is its source, and where is its evidence".

## 1. How to read this index

- A row here means a **tag exists**. It does not by itself mean a GitHub Release was published with assets.
- `Published` reflects the release objects confirmed on GitHub at the time of writing. Anything not confirmed is written as `unverified` rather than inferred.
- A renumbered pre-release maps to its source tag. The retired `pre.N` row and the `preN` row are one publication event, not two.
- Build success, artifact completeness, automated UI result and product acceptance are separate columns and are never merged.
- Dates are the GitHub publication timestamps in UTC; the Windows validation record carries the run-level detail.

## 2. Published releases

Confirmed on GitHub for `15699122/Tw2Tg`. No release is currently pending publication.

### 2.1 Confirmed releases

| Version | Published (UTC) | Type | Source | Notes | Acceptance summary |
|---|---|---|---|---|---|
| `v0.4.0-pre3` | 2026-12-13 | pre-release | `dev` | [`notes/v0.4.0-pre3.md`](notes/v0.4.0-pre3.md) | Version 0.4.0 pre-release 3 (`dev`). Behavior-equivalent modular split of the remaining 4 >1000-line Rust production files (`database/jobs/`, `commands/records/`, `transport/`, `windows_transport/`) with `scripts/architecture-baseline.json` synced (0 findings, 0 exceptions); candidate for full foreground smoke verification before `v0.4.0` GA. |
| `v0.4.0-pre2` | 2026-12-13 | pre-release | `dev` | [`notes/v0.4.0-pre2.md`](notes/v0.4.0-pre2.md) | Version 0.4.0 pre-release 2 (`dev`). Adds Archive Library Thread/Quote context view (`get_archived_tweet_context`), built-in image lightbox & local video playback (`protocol-asset` scoped to `archive_root`), persistent auto-tag rules (`0021_auto_tag_rules.sql`: username/text/regex/media_type) with commit-time tagging, historical reapply, multi-tag filtering, and single/batch manual tag editing. |
| `v0.4.0-pre1` | 2026-12-12 | pre-release | `aeb7928` | [`notes/v0.4.0-pre1.md`](notes/v0.4.0-pre1.md) | Version 0.4.0 pre-release 1 (`dev`). An earlier attempt at this number failed in the Windows `.7z` entry check (PowerShell `Sort-Object` ordering) and was withdrawn (release and tag deleted); the number is republished after the fix with the full asset set, with no version number skipped (see `release-policy.md` §7.2). |
| `v0.3.1` | 2026-12-10 | release | `main` | [`notes/v0.3.1.md`](notes/v0.3.1.md) | Version 0.3.1 (`RESTRICTED` GA release; not v1.0). Consolidates `/media` theme-adaptive overlay download, PPD-style 3-tab Popup + Vercel/Shadcn batch panel, `last_archived_at` incremental presets, `media_urls` direct bypass with full metadata/fallback, true streaming dispatch + 90s timeout + two-way `user_stopped`/pause, `media_kind` batch filter, two-mode Download Jobs clear + orphan `mark_orphan_job_interrupted` (`jobs.id` fix), and `windows-release.yml` `--prerelease`/notes automation. Local unit suites (`176` storage, `365` desktop, `75` ext, `291` desktop-ui) & Windows Computer Use E2E PASS (`@NASA` streaming batch & orphan interrupt). |
| `v0.3.1-pre1` | 2026-12-09 | pre-release | `dev` | [`notes/v0.3.1-pre1.md`](notes/v0.3.1-pre1.md) | Version 0.3.1 pre-release 1 (`dev`). Adds direct `/media` theme-adaptive overlay download, Vercel/Shadcn in-page floating batch panel (Phase A/B + `user_stopped` + filter prefill), PPD-style 3-tab toolbar popup, Desktop `last_archived_at` incremental sync presets, `media_urls` direct `aria2` bypass of `gallery-dl extract`, two-mode Download Jobs clearing (display-only + confirmed permanent deletion), and Rust dependency upgrades (`fs-id 1.0`, `sha2 0.11`, `rusqlite 0.43`). Local Windows `tauri build --no-bundle` + Computer Use E2E PASS; awaiting CI release build. |
| `v0.3.0` | 2026-12-08 | release | `main` | [`notes/v0.3.0.md`](notes/v0.3.0.md) | Version 0.3.0 (`RESTRICTED` GA release; not v1.0). Consolidates X account batch archiving (MV3 GraphQL cursor pagination with temporary soft rate limits, `/media` -> Posts switch, `EXTENSION_NO_DATA`/`EXTENSION_NO_TAB` Sidecar fallback), inclusive `YYYY-MM-DD` date filtering, concurrent `WorkspaceGuard::try_enter` & `run_scheduled_session` fixes, Vercel/Shadcn UI refactor, `gallery-dl 2026.12.07`, and `v0.3.0-pre10` full Linux/Windows CI + WDIO PASS + Windows Computer Use E2E PASS (`31` discovered, `19` downloaded, `0` failed). CI 5-asset build triggered by `v0.3.0` tag push. |
| `v0.3.0-pre10` | 2026-12-08 | pre-release | `dev` | [`notes/v0.3.0-pre10.md`](notes/v0.3.0-pre10.md) | Version 0.3.0 pre-release 10 (`dev`). Adds direct GraphQL cursor pagination with temporary soft rate limits (`30/min`, `300/15min`), `/media` -> Posts temporary switch, `EXTENSION_NO_DATA` Sidecar fallback, inclusive `YYYY-MM-DD` `until` filter, concurrent `WorkspaceGuard::try_enter` shared turnstile + `run_scheduled_session` retry fix, `BatchesPage`/`DownloadConfigPage`/`.topbar` layout fixes, and sidebar service-status scroll alignment. Local Windows Computer Use E2E PASS (`batch-1796710823160`: `31` discovered, `19` downloaded, `0` failed); awaiting `pre-release.yml` & `windows-release.yml` CI verification. |
| `v0.3.0-pre9` | 2026-12-07 | pre-release | `dev` | [`notes/v0.3.0-pre9.md`](notes/v0.3.0-pre9.md) | Version 0.3.0 pre-release 9 (`dev`). Adds Sidecar discovery `Log`/`Stderr` diagnostic forwarding, implements `extension-batch-discovery` Phase 2–3 (MV3 `MAIN` world GraphQL interceptor + streaming `AccountBatchDiscoveryChunk`/`Complete`/`Failed` ingestion with automatic `EXTENSION_NO_TAB` Sidecar fallback), refactors Global Shell / `BatchesPage` / `SettingsPage` to Vercel/Shadcn layout, and incorporates `gallery-dl 2026.12.07` & safe dependency updates. Linux full suite PASS (`69` ext, `289/292` desktop, `114` pytest, Rust workspace); awaiting Windows `v0.3.0-pre9` verification. |
| `v0.3.0-pre8` | 2026-12-06 | pre-release | `dev` | [`notes/v0.3.0-pre8.md`](notes/v0.3.0-pre8.md) | Version 0.3.0 pre-release 8 (`dev`). Fixes `WebSocketBridge` `account_batch_accepted` handling, adds redacted cookie diagnostics & on-demand `CookiesRequest`/`CookiesSnapshot` fetch on manual batch create/retry, fixes Option A `save_cookies_file_path` JSON serialization, applies `SettingsPage`/`LogsPage`/`BatchesPage`/`--focus-ring` UI polish, and syncs `architecture-baseline.json`. Linux full suite PASS (`67` ext, `288/291` desktop, `114` pytest, Rust workspace); awaiting Windows `v0.3.0-pre8` verification. |
| `v0.3.0-pre7` | 2026-12-04 | pre-release | `dev` | [`notes/v0.3.0-pre7.md`](notes/v0.3.0-pre7.md) | Version 0.3.0 pre-release 7 (`dev`). Implements Windows runtime cookie handoff (Option B live Extension `chrome.cookies.getAll` -> ephemeral `cookies.txt` -> Sidecar `--cookies`, plus Option A Settings `cookies.txt` fallback) and 3 `BatchesPage` UI polish fixes (`.batch-queue-panel` 16px top margin, crisp disabled outline button contrast, neutral `未发现可用候选` caption). Linux full suite PASS (`66` ext, `288/291` desktop, `114` pytest, Rust workspace); awaiting Windows `v0.3.0-pre7` verification. |
| `v0.3.0-pre6` | 2026-12-03 | pre-release | `dev` | [`notes/v0.3.0-pre6.md`](notes/v0.3.0-pre6.md) | Version 0.3.0 pre-release 6 (`dev`). Syncs outer `batch.state` to `FAILED` whenever `discovery_state` fails (`discovery.rs`, `dispatch.rs`) so badges,「失败」metric card, and `[重试失败]` enablement match, and deduplicates `AUTH_REQUIRED: AUTH_REQUIRED:` error prefixes in both persistence and `BatchesPage` (`formatBatchError`). Linux full suite PASS; awaiting Windows `v0.3.0-pre6` verification. |
| `v0.3.0-pre5` | 2026-12-03 | pre-release | `dev` | [`notes/v0.3.0-pre5.md`](notes/v0.3.0-pre5.md) | Version 0.3.0 pre-release 5 (`dev`). Fixes `gallery_commands.py` passing `--dump-json` during account discovery (`DiscoveryRunner` now uses `build_discovery_command` without `--dump-json` so `gallery-dl` runs `DownloadJob`, enters `TwitterTimelineExtractor`, reads cookies, and writes `info.json`/`stderr`), and adds `Requesting guest token` + `No results for ...` detection to `classify_discovery_stderr`. Linux full suite PASS (`114` pytest, `63` ext, `288/291` desktop, Rust workspace); awaiting Windows `v0.3.0-pre5` verification. |
| `v0.3.0-pre4` | 2026-12-02 | pre-release | `dev` | [`notes/v0.3.0-pre4.md`](notes/v0.3.0-pre4.md) | Version 0.3.0 pre-release 4 (`dev`). Fixes silent `AuthRequired`/Edge Cookie-lock swallowing in Sidecar `DiscoveryRunner` (`--quiet` removed from extraction, `classify_discovery_stderr` surfaces `AUTH_REQUIRED`, adds `cookies_file` / `--cookies` foundation + `docs/architecture/runtime-cookie-handoff.md` evaluation), and resolves 4 `BatchesPage` UI/layout issues (eliminates `.batch-error` horizontal overflow/clipping, crisp `1px` `.ui-button-outline:disabled` border, `3×2` `Cookie` grid & `14px` notice spacing, `FAILED` discovery caption & `tabular-nums` counts). Linux full suite PASS (`112` pytest, `63` ext, `288/291` desktop, Rust workspace); awaiting Windows `v0.3.0-pre4` verification. |
| `v0.3.0-pre3` | 2026-12-02 | pre-release | `dev` | [`notes/v0.3.0-pre3.md`](notes/v0.3.0-pre3.md) | Version 0.3.0 pre-release 3 (`dev`). Incorporates `batch_candidate_counts` `COALESCE(..., 0)` NULL fix (`5e5e460`) plus 4 `BatchesPage` UI/metric-card fixes (`.batch-error` monospace danger alert container with card ellipsis & log-panel wrap, crisp `1px` `.ui-button-outline:disabled` border, neutral `.batch-row-selected` / `.batch-queue-selected-btn`, and `countFailedBatches` including `FAILED` batches). Linux full suite PASS; awaiting Windows `v0.3.0-pre3` asset verification. |
| `v0.3.0-pre2` | 2026-12-02 | pre-release | `dev` | [`notes/v0.3.0-pre2.md`](notes/v0.3.0-pre2.md) | Version 0.3.0 pre-release 2 (`dev`). Consolidates CI Medium-Integrity `Independent Windows WDIO` fix (`gsudo v2.6.1`), Windows DWM dark titlebar sync, updater `ReleaseNotesMarkdown`, custom `DatePicker`, X account batch button positioning/SPA hardening, `take_pending_account_batch` delete fix, `browser` Cookie selector, and `BATCH_DISPATCH_FAILED` persistence. Linux & Windows unit/clippy/build & 200% DPI WebView2 visual checks PASS; interactive Edge/X E2E, `T2.2`, updater download handoff, `100% DPI`, and Authenticode remain deferred. |
| `v0.3.0-pre1` | 2026-12-01 | pre-release | `dev` | [`notes/v0.3.0-pre1.md`](notes/v0.3.0-pre1.md) | Version 0.3.0 pre-release 1 (`dev`). Lands `InternalRenameV2` production wiring, X account batch archiving (extension button + 3-pane desktop workspace), portable update check & SHA-256 verified download, CI `WebDriver` mismatch fix, and 5-asset Release publication. Linux & Windows unit/clippy/build checks PASS (interactive Edge/X E2E, `T2.2`, updater UI, auto-pairing E2E `NOT_RUN`; 2 host WinHTTP/PAC tests `FAIL`; Authenticode `NOT_RUN / BLOCKED`). |
| `v0.2.1` | 2026-11-30 | release | `main` | [`notes/v0.2.1.md`](notes/v0.2.1.md) | Version 0.2.1 (`RESTRICTED` GA release under explicit Owner authorization; not v1.0). Fixes `windows_native` `lock_file_path`, merges PRs `#17–#23` / `#26–#31` (`Vite 8.4.0`, `winreg 0.56.0`, Node `24` LTS, Python `3.14` / `python314.dll`), and passes Linux & Windows unit/clippy/build checks (`T2.2` slow-cookie live kill `NOT_RUN`, 2 host WinHTTP/PAC tests `FAIL`, Authenticode `NOT_RUN / BLOCKED`). CI 7-asset build triggered by `v0.2.1` tag push. |
| `v0.2.1-pre2` | 2026-11-25 | pre-release | `48eaafd` | [`notes/v0.2.1-pre2.md`](notes/v0.2.1-pre2.md) | Version 0.2.1 pre-release 2. 7 assets verified & published (`windows-release.yml` Run `45615148610`), `pre-release.yml` Run `45610017378` `success`; independent WDIO `failure` (non-blocking). Real Windows WebView2 R1–R7 & M1–M3 + 200% DPI visual review PASS on Windows Platform Owner hardware. Restricted pre-release under explicit Owner authorization; **not** a v1.0 approval. |
| `v0.2.1-pre1` | 2026-10-01 | pre-release | `3115c3b` | [`notes/v0.2.1-pre1.md`](notes/v0.2.1-pre1.md) | Version 0.2.1. 7 assets verified, manifest `source_sha` = tag target; Windows build `success`; independent WDIO `FAIL` (environment class, non-blocking, reproduces on the `v0.2.0` run). GUI acceptance `WINDOWS_BLOCKED` / `NOT_RUN`. Restricted pre-release under explicit Owner authorization with reduced scope; **not** a release approval. |
| `v0.2.0` | 2026-09-30 | release | `7910033` | [`notes/v0.2.0.md`](notes/v0.2.0.md) | Assets verified; GUI acceptance `WINDOWS_BLOCKED`; independent WDIO FAIL (environment class, non-blocking). Published under an explicit Owner authorization with a reduced scope. |
| `v0.2.0-pre7` | 2026-09-30 | pre-release | `1c72c2d` | [`notes/v0.2.0-pre7.md`](notes/v0.2.0-pre7.md) | Renumbered republish of `v0.2.0-pre.16`; 7 assets. Migration republish, not a new acceptance. |
| `v0.2.0-pre6` | 2026-09-30 | pre-release | `7abf69a` | [`notes/v0.2.0-pre6.md`](notes/v0.2.0-pre6.md) | Renumbered republish of `v0.2.0-pre.7`; 7 assets. |
| `v0.2.0-pre5` | 2026-09-30 | pre-release | `ac586e6` | [`notes/v0.2.0-pre5.md`](notes/v0.2.0-pre5.md) | Renumbered republish of `v0.2.0-pre.6`; 7 assets. |
| `v0.2.0-pre4` | 2026-09-30 | pre-release | `38e9a78` | [`notes/v0.2.0-pre4.md`](notes/v0.2.0-pre4.md) | Renumbered republish of `v0.2.0-pre.4`; 4 assets. |
| `v0.2.0-pre3` | 2026-09-30 | pre-release | `baf0b24` | [`notes/v0.2.0-pre3.md`](notes/v0.2.0-pre3.md) | Renumbered republish of `v0.2.0-pre.3`; 4 assets. |
| `v0.2.0-pre2` | 2026-09-30 | pre-release | `f2ae58d` | [`notes/v0.2.0-pre2.md`](notes/v0.2.0-pre2.md) | Renumbered republish of `v0.2.0-pre.2`; 4 assets. |
| `v0.2.0-pre1` | 2026-09-30 | pre-release | `0105ce9` | [`notes/v0.2.0-pre1.md`](notes/v0.2.0-pre1.md) | Renumbered republish of `v0.2.0-pre.1`; 2 assets. |
| `v0.1.1` | 2026-09-19 | release | unverified | [`notes/v0.1.1.md`](notes/v0.1.1.md) | Acceptance state per its own notes; not re-derived here. |
| `v0.1.1-pre3` | 2026-09-30 | pre-release | `de61eaa` | [`notes/v0.1.1-pre3.md`](notes/v0.1.1-pre3.md) | Renumbered republish of `v0.1.1-pre.3`; 2 assets. |
| `v0.1.1-pre2` | 2026-09-30 | pre-release | `a5f42cc` | [`notes/v0.1.1-pre2.md`](notes/v0.1.1-pre2.md) | Renumbered republish of `v0.1.1-pre.2`; 2 assets. |
| `v0.1.1-pre1` | 2026-09-30 | pre-release | `5afc1b8` | [`notes/v0.1.1-pre1.md`](notes/v0.1.1-pre1.md) | Renumbered republish of `v0.1.1-pre.1`; 2 assets. |
| `v0.1.0` | 2026-09-16 | release | unverified | [`notes/v0.1.0.md`](notes/v0.1.0.md) | First published release; acceptance state per its own notes. |

## 3. Retired `pre.N` series

These tags are retained unchanged as historical evidence and are never republished. Their release objects were retired after the replacement `preN` release was verified, so old download URLs intentionally stopped working. Full mapping, run IDs and release IDs are in [`migration/pre-release-renumbering.md`](migration/pre-release-renumbering.md) and [`../validation/windows-validation-history.md`](../validation/windows-validation-history.md).

| Retired tag | Replacement | Published today | Notes |
|---|---|---|---|
| `v0.1.1-pre.1` | `v0.1.1-pre1` | No — object retired | [`notes/v0.1.1-pre.1.md`](notes/v0.1.1-pre.1.md) |
| `v0.1.1-pre.2` | `v0.1.1-pre2` | No — object retired | [`notes/v0.1.1-pre.2.md`](notes/v0.1.1-pre.2.md) |
| `v0.1.1-pre.3` | `v0.1.1-pre3` | No — object retired | [`notes/v0.1.1-pre.3.md`](notes/v0.1.1-pre.3.md) |
| `v0.2.0-pre.1` | `v0.2.0-pre1` | No — object retired | [`notes/v0.2.0-pre.1.md`](notes/v0.2.0-pre.1.md) |
| `v0.2.0-pre.2` | `v0.2.0-pre2` | No — object retired | [`notes/v0.2.0-pre.2.md`](notes/v0.2.0-pre.2.md) |
| `v0.2.0-pre.3` | `v0.2.0-pre3` | No — object retired | [`notes/v0.2.0-pre.3.md`](notes/v0.2.0-pre.3.md) |
| `v0.2.0-pre.4` | `v0.2.0-pre4` | No — object retired | [`notes/v0.2.0-pre.4.md`](notes/v0.2.0-pre.4.md) |
| `v0.2.0-pre.6` | `v0.2.0-pre5` | No — object retired | [`notes/v0.2.0-pre.6.md`](notes/v0.2.0-pre.6.md) |
| `v0.2.0-pre.7` | `v0.2.0-pre6` | No — object retired | [`notes/v0.2.0-pre.7.md`](notes/v0.2.0-pre.7.md) |
| `v0.2.0-pre.16` | `v0.2.0-pre7` | No — object retired | [`notes/v0.2.0-pre.16.md`](notes/v0.2.0-pre.16.md) |
## 4. Tags with notes but no confirmed release object

These tags exist in Git and have release notes recording pipeline rehearsals or failures. A notes file is not evidence that a release was published, and several of these explicitly produced **no assets**. They are kept because they record unique failure and diagnosis evidence.

| Tag | Recorded outcome | Notes |
|---|---|---|
| `v0.1.1-pre.4` | Feature pre-release; no release object confirmed at the time of writing | [`notes/v0.1.1-pre.4.md`](notes/v0.1.1-pre.4.md) |
| `v0.2.0-pre.8` | Startup diagnostics and readiness-gate pre-release; no release object confirmed | [`notes/v0.2.0-pre.8.md`](notes/v0.2.0-pre.8.md) |
| `v0.2.0-pre.9` | Pipeline defect, **no assets produced**; superseded by `pre.10` | [`notes/v0.2.0-pre.9.md`](notes/v0.2.0-pre.9.md) |
| `v0.2.0-pre.10` | Driver probe fix and gate diagnostics pre-release; no release object confirmed | [`notes/v0.2.0-pre.10.md`](notes/v0.2.0-pre.10.md) |
| `v0.2.0-pre.11` | Rehearsal, **no assets produced**; superseded by `pre.12` | [`notes/v0.2.0-pre.11.md`](notes/v0.2.0-pre.11.md) |
| `v0.2.0-pre.12` | Rehearsal, **no assets produced**; superseded by `pre.13` | [`notes/v0.2.0-pre.12.md`](notes/v0.2.0-pre.12.md) |
| `v0.2.0-pre.13` | Rehearsal; Windows readiness gate not executed at the time of writing | [`notes/v0.2.0-pre.13.md`](notes/v0.2.0-pre.13.md) |
| `v0.2.0-pre.14` | Rehearsal, **no artifact produced** | [`notes/v0.2.0-pre.14.md`](notes/v0.2.0-pre.14.md) |
| `v0.2.0-pre.15` | Rehearsal of the Windows publish chain; no release object confirmed | [`notes/v0.2.0-pre.15.md`](notes/v0.2.0-pre.15.md) |
| `v0.2.0-pre.5` | Windows Release Build FAIL at `Build Native Messaging Host` (run `35507188780`) because the `XARCHIVE_EXTENSION_ID` secret was unconfigured; upload steps skipped and the release asset list was empty (0 assets). Linux-verified development pre-release only | [`notes/v0.2.0-pre.5.md`](notes/v0.2.0-pre.5.md) |

## 5. Known evidence gaps

- `v0.2.0-pre.5` is indexed under section 4 rather than section 2 because its Windows build failed and the release carried 0 assets. Its notes record the failure precisely; the tag itself exists. Do not read it as a published release with assets.
- `v0.1.0` and `v0.1.1` source SHAs were not re-derived here and are marked `unverified` rather than inferred.
- The confirmation above lists release objects only. Download URLs and current asset availability were not re-checked in this pass.
- Detailed run-level evidence, including the failures recorded in the `pre.N` rehearsals, stays in [`../validation/windows-validation-history.md`](../validation/windows-validation-history.md) and the current [`../validation/windows-queue.md`](../validation/windows-queue.md).

## 6. Adding an entry

1. Add or update `notes/<tag>.md` first, with the real outcome and the unverified scope.
2. Add the row here with the confirmed publication state, the source SHA and the evidence link.
3. Record renumbering under section 3 and in the migration document; never count it as a second release.
4. Record a restricted publication with its authorization; the entry must show the reduced advertised scope.