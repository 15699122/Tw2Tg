# Windows Runtime Cookie Handoff Evaluation

## Background

During `v0.3.0-pre3` Windows validation (`batch-1796215500171` on `@798145343h`), running Microsoft Edge held an exclusive file lock on `AppData\Local\Microsoft\Edge\User Data\Default\Network\Cookies` (`[Errno 13] Permission denied`). In addition, modern Chromium-based browsers on Windows use App-Bound Encryption for on-disk cookies, preventing external processes such as `gallery-dl` from decrypting `--cookies-from-browser edge` while the browser is running.

When cookie loading failed, `gallery-dl` fell back to a guest token, received HTTP `404` on `UserMedia`, and raised `AuthRequired: authenticated cookies needed to access this timeline`. Because `gallery_commands.py` passed `--quiet` and `gallery-dl` exited `0`, `DiscoveryRunner` previously swallowed the error and reported `0` candidates.

## Immediate Cross-Platform Fix (Implemented)

1. `sidecar/src/xarchive_downloader/gallery_commands.py`:
   - Removed `--quiet` from `build_extraction_command` so `gallery-dl` cookie/auth warnings and errors reach `stderr` (while `stdout` remains dedicated JSONL).
   - Added `ExtractionConfig.cookies_file` (`--cookies <path>`), which takes precedence over `--cookies-from-browser` when supplied.
2. `sidecar/src/xarchive_downloader/errors.py` & `extraction.py`:
   - Added `classify_discovery_stderr` to detect cookie-lock (`Permission denied` / `Errno 13` / `App-Bound` / `decrypt`), `AuthRequired`, `401`/`403`, and guest-token `404` failures when `DiscoveryRunner.run` exits `0` with `0` candidates, surfacing `AUTH_REQUIRED` instead of reporting `COMPLETED (0 candidates)`.

## Runtime Cookie Options for Windows

Per [`overview.md`](overview.md) invariant #4, the Extension currently does not read or transmit cookies (`"permissions": ["nativeMessaging", "storage", "activeTab"]`). Two paths are available without relying on locked on-disk browser databases:

### Option A — User-Configured `cookies.txt` File Path (No Extension Invariant Change)

- **Mechanism**: Allow users in Desktop Settings / Account Batch to select an exported Netscape `cookies.txt` file path (or close Edge before discovery).
- **Execution**: Desktop passes `cookies_file` to Sidecar (`gallery-dl --cookies <path>`).
- **Pros**: Preserves `overview.md` invariant #4; minimal surface area; works immediately with `ExtractionConfig.cookies_file`.
- **Cons**: Requires manual user cookie export when cookies rotate.

### Option B — Extension Live Session Cookie Handoff (Recommended Next Batch, `CROSS_PLATFORM_CHANGE_REQUIRED`)

- **Mechanism**:
  1. Add `"cookies"` permission to `extension/manifest.json` (already has `host_permissions` for `https://x.com/*` and `https://twitter.com/*`).
  2. On explicit user batch/auth request, `background.js` reads in-memory cookies via `chrome.cookies.getAll({ domain: "x.com" })` and `{ domain: "twitter.com" }`, bypassing both Windows file locking and App-Bound Encryption.
  3. Extension transmits the Netscape-formatted cookie payload over the authenticated local transport / Native Messaging channel directly to Desktop.
  4. Desktop writes an ephemeral `cookies.txt` inside a user-private temporary directory (Windows DACL restricted to current user; `0600` on Unix), passes `cookies_file` to Sidecar `discover`/`extract`, and deletes the temporary file immediately upon completion.
  5. **Security boundary**: Cookies are never persisted in SQLite, never logged, and `errors.py` already redacts `--cookies <path>` and `cookie=` strings.
- **Prerequisite**: Explicit approval to amend `overview.md` invariant #4 and `extension/manifest.json` permissions.
