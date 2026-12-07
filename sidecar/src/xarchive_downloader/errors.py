"""Errors exposed by the gallery-dl adapter."""

from __future__ import annotations

import re
from dataclasses import dataclass

# Maximum length of an error message that crosses the protocol boundary.
MAX_ERROR_MESSAGE_CHARS = 2000

# Patterns whose values must never reach SQLite, the UI, or exported diagnostics.
# gallery-dl failures can echo the invoked command, cookie paths, or a request
# URL, so credentials and absolute local paths are removed before the error is
# classified or persisted.
_REDACTIONS: tuple[tuple[re.Pattern[str], str], ...] = (
    # Authorization / Proxy-Authorization headers. These consume the rest of
    # the line, because a header value can itself contain further tokens.
    (
        re.compile(r"(?i)\b(authorization|proxy-authorization)\s*[:=][^\r\n]*"),
        r"\1=[REDACTED]",
    ),
    # Common token shapes: bot tokens, bearer tokens, long opaque secrets.
    (re.compile(r"\b\d{6,12}:[A-Za-z0-9_-]{30,}"), "[REDACTED_BOT_TOKEN]"),
    (re.compile(r"(?i)\bbearer\s+[A-Za-z0-9._~+/=-]{8,}"), "Bearer [REDACTED]"),
    (re.compile(r"\bgh[pousr]_[A-Za-z0-9]{16,}\b"), "[REDACTED_TOKEN]"),
    (re.compile(r"(?i)\b(xoxb|xoxp|sk)-[A-Za-z0-9-]{10,}"), "[REDACTED_TOKEN]"),
    # Cookie material and cookie file paths.
    (re.compile(r"(?i)\b(cookie|cookies|cookies-from-browser)\s*[:=]\s*\S+"), r"\1=[REDACTED]"),
    (re.compile(r"(?i)(--cookies[\w-]*\s+)\S+"), r"\1[REDACTED]"),
    # Credentials embedded in a URL: scheme://user:pass@host
    (re.compile(r"(?i)\b([a-z][a-z0-9+.-]*://)[^/\s:@]+:[^/\s@]+@"), r"\1[REDACTED]@"),
    # Query-string secrets.
    (re.compile(r"(?i)([?&](?:token|auth|key|secret|password|passwd|sig|signature)=)[^&\s]+"), r"\1[REDACTED]"),
    # Absolute local paths that reveal the operator's directory layout.
    (re.compile(r"(?i)([A-Z]:\\[^\s\"']*|/(?:home|Users|root|tmp|var|etc)/[^\s\"']*)"), "[REDACTED_PATH]"),
)


def sanitize_error_text(text: str) -> str:
    """Redact credentials and local paths, then bound the message length.

    This runs before an external tool message is classified, logged, or sent
    over the JSONL protocol, so a failing download cannot leak secrets into
    SQLite rows, the desktop log, or an exported diagnostics bundle.
    """
    cleaned = text
    for pattern, replacement in _REDACTIONS:
        cleaned = pattern.sub(replacement, cleaned)
    cleaned = cleaned.strip()
    if len(cleaned) > MAX_ERROR_MESSAGE_CHARS:
        cleaned = cleaned[-MAX_ERROR_MESSAGE_CHARS:]
        cleaned = "[TRUNCATED]" + cleaned
    return cleaned


@dataclass
class GalleryDlError(Exception):
    code: str
    message: str
    returncode: int | None = None

    def __str__(self) -> str:
        return f"{self.code}: {self.message}"


def classify_returncode(returncode: int, stderr: str) -> GalleryDlError:
    # Classify on the raw text so redaction cannot change the error code, but
    # only ever expose the sanitized, length-bounded message.
    text = stderr.strip() or f"gallery-dl exited with status {returncode}"
    lowered = text.lower()
    if returncode in (401, 403) or "authentication" in lowered or "login" in lowered or "cookie" in lowered:
        code = "AUTH_REQUIRED"
    elif "429" in lowered or "too many requests" in lowered:
        code = "RATE_LIMITED"
    elif "not found" in lowered or "does not exist" in lowered:
        code = "TWEET_NOT_FOUND"
    else:
        code = "EXTRACT_OR_DOWNLOAD_FAILED"
    return GalleryDlError(code=code, message=sanitize_error_text(text), returncode=returncode)


_COOKIE_ERROR_HINTS = (
    "permission denied",
    "errno 13",
    "locked",
    "app-bound",
    "decrypt",
    "dpapi",
    "could not",
    "cannot",
    "failed",
)


def classify_discovery_stderr(stderr: str, browser: str | None = None) -> GalleryDlError | None:
    """Detect auth/cookie/HTTP failures when discovery exits 0 with 0 candidates.

    gallery-dl can catch AuthRequired in a sub-extractor or emit a cookie-lock
    warning and still exit with status 0. Never report 0 candidates as a clean
    empty timeline when stderr shows authentication or cookie access failed.
    """
    text = stderr.strip()
    if not text:
        return None
    lowered = text.lower()
    cookie_failed = (
        ("cookies:" in lowered or "cookies-from-browser" in lowered)
        and any(hint in lowered for hint in _COOKIE_ERROR_HINTS)
    )
    auth_failed = (
        "authrequired" in lowered
        or "authenticated cookies needed" in lowered
        or "authentication" in lowered
        or "login required" in lowered
        or "login page" in lowered
        or "redirect to login" in lowered
        or "unauthorized" in lowered
        or "401" in lowered
        or "403" in lowered
        or ("guest token" in lowered and "no results for" in lowered)
        or ("404" in lowered and ("guest token" in lowered or "usermedia" in lowered or "httperror" in lowered))
    )
    if cookie_failed or auth_failed:
        sanitized = sanitize_error_text(text)
        if cookie_failed:
            browser_label = browser or "browser"
            prefix = (
                f"Failed to read {browser_label} cookies (browser may be running/locked or App-Bound encrypted); "
                "X timeline authentication failed. Close the browser or provide an exported cookies.txt. "
            )
            return GalleryDlError(code="AUTH_REQUIRED", message=sanitize_error_text(prefix + sanitized), returncode=0)
        return GalleryDlError(code="AUTH_REQUIRED", message=sanitized, returncode=0)
    if "429" in lowered or "too many requests" in lowered:
        return GalleryDlError(code="RATE_LIMITED", message=sanitize_error_text(text), returncode=0)
    if "[error]" in lowered or "httperror" in lowered or "api error" in lowered:
        return GalleryDlError(code="EXTRACT_OR_DOWNLOAD_FAILED", message=sanitize_error_text(text), returncode=0)
    return None


def cancelled_error() -> GalleryDlError:
    """Return the stable error used when a user cancel stopped the download."""
    return GalleryDlError(code="CANCELLED", message="download cancelled by the user")


def interrupted_error() -> GalleryDlError:
    """Return the stable error used when shutdown interrupts a download."""
    return GalleryDlError(code="INTERRUPTED", message="download interrupted by shutdown")


def timeout_error() -> GalleryDlError:
    """Return the stable error used when gallery-dl exceeded its time budget."""
    return GalleryDlError(code="DOWNLOAD_TIMEOUT", message="gallery-dl timed out")
