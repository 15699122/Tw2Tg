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

## Runtime Cookie Options for Windows (Implemented)

Per [`overview.md`](overview.md) invariant #4, Extension may read live `x.com`/`twitter.com` session cookies on explicit user batch/auth actions and forward them over the authenticated local channel to Desktop (`"permissions": ["nativeMessaging", "storage", "activeTab", "cookies"]`). Two complementary paths avoid relying on locked on-disk browser databases:

### Option A — User-Configured `cookies.txt` File Path (Fallback)

- **Mechanism**: Users can configure an exported Netscape `cookies.txt` file path in Desktop Settings (`cookies.file_path`).
- **Execution**: When no live Extension session cookies are held in memory, Desktop passes the configured `cookies_file` to Sidecar (`gallery-dl --cookies <path>`).
- **Pros**: Works without Extension or across browsers.

### Option B — Extension Live Session Cookie Handoff (Primary)

- **Mechanism**:
  1. `extension/manifest.json` includes `"cookies"` permission alongside `host_permissions` for `https://x.com/*` and `https://twitter.com/*`.
  2. On explicit `account_batch_request`, `extension/src/background.js` reads in-memory cookies via `chrome.cookies.getAll({ domain: "x.com" })` and `{ domain: "twitter.com" }`, bypassing both Windows file locking and App-Bound Encryption.
  3. Extension formats the cookies as Netscape `cookies.txt` and sends `cookies_txt` over the authenticated local transport / Native Messaging channel to Desktop.
  4. Desktop holds `cookies_txt` only in process memory (`runtime_cookies`), writes an ephemeral `cookies.txt` (`0600` on Unix / user-private temp file on Windows) via `EphemeralCookiesFile` when running Sidecar `discover`/`extract`, passes `cookies_file` (`--cookies <path>`), and deletes the temporary file immediately on `Drop`.
  5. **Security boundary**: Cookies are never persisted in SQLite, never logged, and `errors.py` redacts `--cookies <path>` and `cookie=` strings.
