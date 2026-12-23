"""gallery-dl metadata discovery and normalization.

This module reads what a gallery-dl invocation wrote to a work directory and
normalizes it into protocol-v2 results. It never starts a process, never
downloads media bytes and holds no cancellation or timeout state; those stay in
:mod:`xarchive_downloader.extraction`.
"""

from __future__ import annotations

import json
import mimetypes
import re
from pathlib import Path
from typing import Any
from urllib.parse import parse_qs, urlsplit

from .errors import GalleryDlError, sanitize_error_text
from .protocol_v2 import (
    DiscoveryCandidate,
    ExtractionMediaItem,
    ExtractionQuotedTweet,
    ExtractionRequestHeader,
    ExtractionResult,
    is_safe_filename,
    looks_like_secret,
)

GALLERY_DL_JSONL = "gallery-dl.jsonl"


class GalleryDlJsonlParser:
    """Aggregate gallery-dl Message.Directory/Url tuples by Tweet identity."""

    def __init__(self) -> None:
        self.records: dict[str, dict[str, Any]] = {}
        self.order: list[str] = []
        self.errors: list[dict[str, Any]] = []

    def feed_line(self, line: str) -> None:
        try:
            message = json.loads(line)
        except json.JSONDecodeError:
            return
        if not isinstance(message, list) or not message:
            return
        kind = message[0]
        if kind == -1 and len(message) >= 2 and isinstance(message[1], dict):
            self.errors.append(dict(message[1]))
            return
        if kind == 2 and len(message) == 2 and isinstance(message[1], dict):
            self._upsert(message[1], [])
        elif kind == 3 and len(message) == 3:
            url, metadata = message[1], message[2]
            if isinstance(url, str) and isinstance(metadata, dict):
                item = dict(metadata)
                item["url"] = url
                tweet_metadata = dict(metadata)
                tweet_metadata.pop("url", None)
                extension = str(item.get("extension") or "").lower()
                item.setdefault(
                    "type",
                    "video" if extension in {"mp4", "m4v", "mov", "webm"} else "photo",
                )
                self._upsert(tweet_metadata, [item])

    def _upsert(self, metadata: dict[str, Any], media: list[dict[str, Any]]) -> None:
        tweet_id = str(metadata.get("tweet_id") or metadata.get("status_id") or "")
        if not tweet_id.isdigit():
            return
        record = self.records.setdefault(tweet_id, {})
        for key, value in metadata.items():
            if value not in (None, "", {}, []):
                record[key] = value
        if media:
            record.setdefault("media", []).extend(media)
        if tweet_id not in self.order:
            self.order.append(tweet_id)

    def values(self) -> list[dict[str, Any]]:
        return [self.records[tweet_id] for tweet_id in self.order]


def tweet_id_from_url(url: str) -> str | None:
    """Extract the status id from a canonical X/Twitter status URL."""
    marker = "/status/" if "/status/" in url else "/statuses/"
    if marker not in url:
        return None
    tail = url.split(marker, 1)[1].split("?", 1)[0].split("#", 1)[0].split("/", 1)[0]
    return tail if tail.isdigit() else None


def metadata_paths(work_dir: Path) -> list[Path]:
    """Return stable, deterministic metadata-file paths under a work directory."""
    return sorted(
        {path for pattern in ("info.json", "*.info.json") for path in work_dir.rglob(pattern)}
    )


def _parse_gallery_jsonl(work_dir: Path) -> GalleryDlJsonlParser:
    parser = GalleryDlJsonlParser()
    path = work_dir / GALLERY_DL_JSONL
    try:
        lines = path.read_text(encoding="utf-8").splitlines()
    except OSError:
        return parser
    for line in lines:
        parser.feed_line(line)
    return parser


def read_gallery_jsonl(work_dir: Path) -> list[dict]:
    """Read gallery-dl JSONL messages into normalized metadata dictionaries."""
    return _parse_gallery_jsonl(work_dir).values()


def classify_jsonl_error(
    errors: list[dict[str, Any]],
    tweet_id: str | None = None,
) -> GalleryDlError | None:
    """Classify gallery-dl JSONL ``[-1, {...}]`` error tuples into structured errors."""
    if not errors:
        return None
    entry = errors[-1]
    error_name = str(entry.get("error") or "").strip()
    error_msg = str(entry.get("message") or "").strip()
    combined = f"{error_name}: {error_msg}".strip(": ")
    lowered = combined.lower()
    if (
        "authrequired" in lowered
        or "authentication" in lowered
        or "login" in lowered
        or "cookie" in lowered
        or ("abortextraction" in lowered and "unavailable" in lowered)
        or "nsfw" in lowered
        or "age" in lowered
    ):
        target = f" for tweet {tweet_id}" if tweet_id else ""
        detail = (
            f"gallery-dl failed ({combined}){target}: X guest API cannot access "
            "sensitive/age-restricted/login-required tweets without cookies (or the tweet is unavailable). "
            "Configure browser cookies or cookies.txt in Settings."
        )
        return GalleryDlError("AUTH_REQUIRED", sanitize_error_text(detail), returncode=0)
    if "429" in lowered or "toomanyrequests" in lowered or "rate limit" in lowered:
        return GalleryDlError("RATE_LIMITED", sanitize_error_text(combined), returncode=0)
    if "notfound" in lowered or "not found" in lowered or "does not exist" in lowered:
        return GalleryDlError("TWEET_NOT_FOUND", sanitize_error_text(combined), returncode=0)
    return GalleryDlError(
        "EXTRACT_OR_DOWNLOAD_FAILED",
        sanitize_error_text(combined or "gallery-dl reported an extraction error"),
        returncode=0,
    )


def read_gallery_jsonl_matching(work_dir: Path, url: str) -> dict:
    """Return the canonical JSONL record matching one requested status URL."""
    parser = _parse_gallery_jsonl(work_dir)
    records = parser.values()
    expected = tweet_id_from_url(url)
    if not records:
        jsonl_error = classify_jsonl_error(parser.errors, expected)
        if jsonl_error is not None:
            raise jsonl_error
        raise GalleryDlError("METADATA_MISSING", "gallery-dl produced no JSONL records")
    if expected:
        for data in records:
            if _metadata_tweet_id(data) == expected:
                return data
        raise GalleryDlError(
            "METADATA_MISMATCH",
            f"gallery-dl JSONL does not match requested tweet {expected}",
        )
    if len(records) == 1:
        return records[0]
    raise GalleryDlError(
        "METADATA_AMBIGUOUS",
        "multiple gallery-dl JSONL records and the request URL has no status id",
    )


def read_metadata_candidates(work_dir: Path) -> list[dict]:
    """Return every parseable info.json object under ``work_dir``."""
    parsed: list[dict] = []
    for path in metadata_paths(work_dir):
        try:
            data = json.loads(path.read_text(encoding="utf-8"))
        except (OSError, json.JSONDecodeError):
            continue
        if isinstance(data, dict):
            parsed.append(data)
    return parsed


def _metadata_tweet_id(data: dict) -> str | None:
    value = str(data.get("tweet_id") or data.get("status_id") or data.get("id") or "")
    return value if value.isdigit() else None


def read_metadata_matching(work_dir: Path, url: str) -> dict:
    """Read the info.json whose identity matches the requested status URL.

    Selection is identity-based, never file-order-based: a stale file left by
    a failed earlier attempt cannot satisfy a different Tweet request.
    """
    candidates = read_metadata_candidates(work_dir)
    if not candidates:
        raise GalleryDlError("METADATA_MISSING", "gallery-dl did not produce info.json")
    expected = tweet_id_from_url(url)
    if expected:
        for data in candidates:
            if _metadata_tweet_id(data) == expected:
                return data
        raise GalleryDlError(
            "METADATA_MISMATCH",
            f"gallery-dl metadata does not match requested tweet {expected}",
        )
    if len(candidates) == 1:
        return candidates[0]
    raise GalleryDlError(
        "METADATA_AMBIGUOUS",
        "multiple info.json files and the request URL has no status id",
    )


def purge_metadata_files(work_dir: Path) -> int:
    """Best-effort removal of previously written info.json files."""
    removed = 0
    for pattern in ("info.json", "*.info.json"):
        for path in work_dir.rglob(pattern):
            try:
                if path.is_file():
                    path.unlink()
                    removed += 1
            except OSError:
                # Identity matching below remains the correctness guarantee.
                continue
    return removed


def is_metadata_file(path: Path) -> bool:
    """Return whether a staging file is metadata rather than downloaded media."""
    name = path.name
    return (
        name == "info.json"
        or name.endswith(".info.json")
        or name == GALLERY_DL_JSONL
        or name.endswith(".aria2")
        or name.endswith(".part")
    )


def media_type_for_filename(filename: str, mime_type: str | None) -> str:
    """Classify one downloaded file from its guessed MIME type."""
    del filename
    if mime_type and mime_type.startswith("video/"):
        return "video"
    if mime_type and mime_type.startswith("image/"):
        return "photo"
    return "unknown"


def sanitize_filename(raw: str | None, position: int) -> str:
    """Return a safe archive filename derived from metadata or a fallback."""
    if raw:
        cleaned: list[str] = []
        for char in raw:
            if char in {"/", "\\", "\0"} or ord(char) < 0x20:
                cleaned.append("_")
            else:
                cleaned.append(char)
        filename = "".join(cleaned).strip(". ")
        filename = filename.replace("..", "_")
        if filename and len(filename) <= 128 and is_safe_filename(filename):
            return filename
    return f"{position:02d}.bin"


def stable_media_id(item: Any, position: int) -> str:
    """Return a stable per-media identity, deriving one from the URL when needed."""
    if item.media_id:
        identity = str(item.media_id).strip()
        if identity:
            return identity
    url = (item.url or "").split("#", 1)[0].split("?", 1)[0]
    segment = url.rstrip("/").rsplit("/", 1)[-1]
    if segment and "." in segment:
        return segment
    return f"media-{position:02d}"


_EXT_TO_MIME: dict[str, str] = {
    "jpg": "image/jpeg",
    "jpeg": "image/jpeg",
    "png": "image/png",
    "webp": "image/webp",
    "gif": "image/gif",
    "mp4": "video/mp4",
    "m4v": "video/mp4",
    "webm": "video/webm",
    "mov": "video/quicktime",
}


def _normalize_ext(raw: Any) -> str | None:
    if raw is None:
        return None
    ext = str(raw).strip().lstrip(".").lower()
    if not ext or not ext.isalnum() or len(ext) > 10:
        return None
    if ext in {"jpeg", "jpe"}:
        return "jpg"
    if ext == "qt":
        return "mov"
    return ext


def _infer_extension_and_mime(item: Any) -> tuple[str | None, str | None]:
    meta = getattr(item, "metadata", None)
    ext = _normalize_ext(meta.get("extension")) if isinstance(meta, dict) else None
    if not ext and getattr(item, "filename", None):
        ext = _normalize_ext(Path(str(item.filename)).suffix)
    if not ext and getattr(item, "url", None):
        parsed = urlsplit(str(item.url))
        fmt = parse_qs(parsed.query).get("format")
        if fmt:
            ext = _normalize_ext(fmt[0])
        if not ext:
            ext = _normalize_ext(Path(parsed.path).suffix)
    mime = getattr(item, "mime_type", None)
    if not ext and mime:
        ext = _normalize_ext(mimetypes.guess_extension(str(mime)))
    if not mime and ext:
        mime = _EXT_TO_MIME.get(ext) or mimetypes.guess_type(f"media.{ext}")[0]
    return ext, mime


def _filename_with_extension(raw: str | None, position: int, ext: str | None) -> str:
    base = sanitize_filename(raw, position)
    if not ext:
        return base
    if base == f"{position:02d}.bin":
        return f"{position:02d}.{ext}"
    if Path(base).suffix:
        return base
    candidate = f"{base}.{ext}"
    if len(candidate) <= 128 and is_safe_filename(candidate):
        return candidate
    return f"{position:02d}.{ext}"


def to_extraction_result(tweet: Any, fallback_url: str) -> ExtractionResult:
    """Convert normalized metadata into durable extraction-only data."""
    media: list[ExtractionMediaItem] = []
    for position, item in enumerate(tweet.media, 1):
        ext, mime = _infer_extension_and_mime(item)
        media.append(
            ExtractionMediaItem(
                index=position,
                media_id=stable_media_id(item, position),
                media_type=item.media_type
                if item.media_type in {"photo", "video"}
                else "unknown",
                url=item.url,
                filename=_filename_with_extension(item.filename, position, ext),
                mime_type=mime,
            )
        )

    headers = [
        ExtractionRequestHeader(name="Referer", value="https://x.com/"),
        ExtractionRequestHeader(name="Accept", value="*/*"),
    ]
    for header in headers:
        if looks_like_secret(header.value):
            raise GalleryDlError("EXTRACTION_RESULT_INVALID", "header redaction failed")

    quoted = tweet.quoted_tweet
    quoted_payload = (
        ExtractionQuotedTweet(
            tweet_id=quoted.tweet_id,
            url=quoted.url,
            username=quoted.username,
            display_name=quoted.display_name,
            user_id=quoted.user_id,
            text=quoted.text,
            created_at=quoted.created_at,
            tweet_type=quoted.tweet_type,
        )
        if quoted is not None
        else None
    )

    return ExtractionResult(
        tweet_id=tweet.tweet_id,
        url=tweet.url or fallback_url,
        tweet_type=tweet.tweet_type or "post",
        text=tweet.text or None,
        username=tweet.username,
        display_name=tweet.display_name,
        created_at=tweet.created_at,
        user_id=tweet.user_id,
        reply_to=tweet.reply_to_tweet_id,
        quoted_tweet=quoted_payload,
        media=tuple(media),
        request_headers=tuple(headers),
    )


def to_discovery_candidate(
    tweet: Any, fallback_url: str
) -> DiscoveryCandidate | None:
    """Convert one normalized tweet into a durable discovery candidate."""
    contains_id = tweet.tweet_id in (tweet.url or "")
    if contains_id:
        url = tweet.url
    elif tweet.username:
        url = f"https://x.com/{tweet.username}/status/{tweet.tweet_id}"
    else:
        return None
    tweet_type = tweet.tweet_type or "post"
    if tweet_type not in {"post", "reply", "quote"}:
        tweet_type = "retweet" if tweet.is_repost else "post"
    if tweet.is_repost:
        tweet_type = "retweet"
    return DiscoveryCandidate(
        tweet_id=tweet.tweet_id,
        url=url,
        tweet_type=tweet_type,
        is_repost=tweet.is_repost,
        has_media=bool(tweet.media),
        media_count=min(len(tweet.media), 64),
        created_at=tweet.created_at,
        user_id=tweet.user_id,
        username=tweet.username,
    )
