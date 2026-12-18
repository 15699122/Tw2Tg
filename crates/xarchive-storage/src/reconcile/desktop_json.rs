//! Telegram Desktop `result.json` parser implementing `RemoteChannelProvider`.
//!
//! Handles real-world Telegram Desktop export quirks:
//! - Positive integer channel/supergroup IDs normalized to Bot API `-100{id}`
//! - Single-channel export and full-account `chats.list` export
//! - Service messages filtered out (`type == "message"` only)
//! - Polymorphic `text` (`String` or `Array<String | Object>`) with priority on
//!   `text_entities` (`text_link.href`, `link.text`, `plain.text`)
//! - Un-downloaded media placeholders (`"(File not included...)"`) still
//!   recognized as `has_media = true`

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use regex::Regex;
use serde_json::Value;
use xarchive_core::{
    PROVIDER_TYPE_DESKTOP_RESULT_JSON, ReconcileError, ReconcileScope, RemoteChannelMessage,
    RemoteChannelProvider, RemoteChannelSnapshot,
};

const CAPTION_EXCERPT_MAX_CHARS: usize = 160;

enum JsonSource {
    File(PathBuf),
    Inline {
        source_label: String,
        content: String,
    },
}

/// `RemoteChannelProvider` backed by a Telegram Desktop JSON export (`result.json`).
pub struct DesktopResultJsonProvider {
    source: JsonSource,
    expected_chat_id_hint: Option<String>,
    scope: ReconcileScope,
}

impl DesktopResultJsonProvider {
    pub fn from_path(
        path: impl Into<PathBuf>,
        expected_chat_id_hint: Option<String>,
        scope: ReconcileScope,
    ) -> Self {
        Self {
            source: JsonSource::File(path.into()),
            expected_chat_id_hint,
            scope,
        }
    }

    pub fn from_str(
        source_label: impl Into<String>,
        content: impl Into<String>,
        expected_chat_id_hint: Option<String>,
        scope: ReconcileScope,
    ) -> Self {
        Self {
            source: JsonSource::Inline {
                source_label: source_label.into(),
                content: content.into(),
            },
            expected_chat_id_hint,
            scope,
        }
    }
}

impl RemoteChannelProvider for DesktopResultJsonProvider {
    fn provider_type(&self) -> &'static str {
        PROVIDER_TYPE_DESKTOP_RESULT_JSON
    }

    fn load_snapshot(&self) -> Result<RemoteChannelSnapshot, ReconcileError> {
        let (source_label, raw) = match &self.source {
            JsonSource::File(path) => {
                let label = path
                    .file_name()
                    .and_then(|name| name.to_str())
                    .map(str::to_owned)
                    .unwrap_or_else(|| path.display().to_string());
                let text = fs::read_to_string(path).map_err(|err| {
                    ReconcileError::Io(format!("failed to read `{}`: {err}", path.display()))
                })?;
                (label, text)
            }
            JsonSource::Inline {
                source_label,
                content,
            } => (source_label.clone(), content.clone()),
        };

        parse_desktop_result_json(
            &source_label,
            &raw,
            self.expected_chat_id_hint.as_deref(),
            self.scope.clone(),
        )
    }
}

/// Normalize a Telegram Desktop numeric chat `id` and `type` string into the
/// Bot API `chat_id` string representation.
pub fn normalize_telegram_chat_id(raw_id: i64, chat_type: &str) -> String {
    let raw_str = raw_id.to_string();
    if raw_str.starts_with("-100") {
        return raw_str;
    }
    match chat_type.trim().to_ascii_lowercase().as_str() {
        "public_channel" | "private_channel" | "public_supergroup" | "private_supergroup" => {
            format!("-100{}", raw_id.unsigned_abs())
        }
        "private_group" | "public_group" | "basic_group" => {
            if raw_id < 0 {
                raw_str
            } else {
                format!("-{raw_id}")
            }
        }
        _ => raw_str,
    }
}

/// Parse raw Telegram Desktop `result.json` text into a `RemoteChannelSnapshot`.
pub fn parse_desktop_result_json(
    source_label: &str,
    raw_json: &str,
    expected_chat_id_hint: Option<&str>,
    scope: ReconcileScope,
) -> Result<RemoteChannelSnapshot, ReconcileError> {
    let root: Value = serde_json::from_str(raw_json)
        .map_err(|err| ReconcileError::Parse(format!("invalid JSON in `{source_label}`: {err}")))?;

    let chat_obj = locate_chat_object(&root, expected_chat_id_hint)?;
    let raw_id = parse_i64_field(chat_obj, "id").ok_or_else(|| {
        ReconcileError::Parse("missing or non-integer channel `id` field".to_owned())
    })?;
    let chat_type = chat_obj
        .get("type")
        .and_then(Value::as_str)
        .unwrap_or("private_channel");
    let channel_chat_id = normalize_telegram_chat_id(raw_id, chat_type);
    let channel_title = chat_obj
        .get("name")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_owned);

    let messages_val = chat_obj
        .get("messages")
        .and_then(Value::as_array)
        .ok_or_else(|| ReconcileError::Parse("missing `messages` array in export".to_owned()))?;

    let mut messages = Vec::with_capacity(messages_val.len());
    for entry in messages_val {
        if let Some(msg) = parse_desktop_message(entry) {
            messages.push(msg);
        }
    }
    messages.sort_by_key(|msg| msg.message_id);

    Ok(RemoteChannelSnapshot {
        provider_type: PROVIDER_TYPE_DESKTOP_RESULT_JSON.to_owned(),
        source_label: source_label.to_owned(),
        channel_chat_id,
        channel_title,
        scope,
        messages,
    })
}

fn locate_chat_object<'a>(
    root: &'a Value,
    expected_chat_id_hint: Option<&str>,
) -> Result<&'a Value, ReconcileError> {
    if root.get("messages").and_then(Value::as_array).is_some() {
        return Ok(root);
    }

    if let Some(list) = root
        .get("chats")
        .and_then(|c| c.get("list"))
        .and_then(Value::as_array)
    {
        let Some(expected) = expected_chat_id_hint
            .map(str::trim)
            .filter(|s| !s.is_empty())
        else {
            return Err(ReconcileError::UnsupportedFormat(
                "full-account export (`chats.list`) requires `expected_chat_id` to select a channel"
                    .to_owned(),
            ));
        };
        for chat in list {
            let Some(raw_id) = parse_i64_field(chat, "id") else {
                continue;
            };
            let chat_type = chat
                .get("type")
                .and_then(Value::as_str)
                .unwrap_or("private_channel");
            if normalize_telegram_chat_id(raw_id, chat_type) == expected {
                return Ok(chat);
            }
        }
        return Err(ReconcileError::ChannelNotFound {
            expected: expected.to_owned(),
        });
    }

    Err(ReconcileError::UnsupportedFormat(
        "JSON root contains neither `messages` (single-channel export) nor `chats.list` (full-account export)"
            .to_owned(),
    ))
}

fn parse_desktop_message(entry: &Value) -> Option<RemoteChannelMessage> {
    let msg_type = entry.get("type").and_then(Value::as_str)?;
    if msg_type != "message" {
        return None;
    }
    let message_id = parse_i64_field(entry, "id")?;
    let date_unix = parse_message_date_unix(entry).unwrap_or(0);
    let sender_id = entry
        .get("from_id")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_owned);

    let (plain_text, extracted_tweet_ids) = extract_text_and_tweet_ids(entry);
    let caption_excerpt = make_caption_excerpt(&plain_text);
    let is_empty_caption = caption_excerpt.is_none();

    let (has_media, media_kind, file_name, file_size) = extract_media_info(entry);
    let width = parse_i64_field(entry, "width");
    let height = parse_i64_field(entry, "height");
    let duration_seconds = parse_i64_field(entry, "duration_seconds");

    Some(RemoteChannelMessage {
        message_id,
        date_unix,
        sender_id,
        grouped_id: None,
        has_media,
        media_kind,
        file_name,
        file_size,
        width,
        height,
        duration_seconds,
        extracted_tweet_ids,
        caption_excerpt,
        is_empty_caption,
    })
}

fn extract_media_info(entry: &Value) -> (bool, Option<String>, Option<String>, Option<i64>) {
    let photo_val = entry.get("photo").filter(|v| !v.is_null());
    let file_val = entry.get("file").filter(|v| !v.is_null());
    let media_type = entry
        .get("media_type")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty());

    let has_media = photo_val.is_some() || file_val.is_some() || media_type.is_some();
    if !has_media {
        return (false, None, None, None);
    }

    let media_kind = if photo_val.is_some() {
        Some("photo".to_owned())
    } else if let Some(mt) = media_type {
        let kind = match mt {
            "video_file" | "video_message" => "video",
            "animation" => "animation",
            "voice_message" | "audio_file" | "sticker" => "other",
            _ => "document",
        };
        Some(kind.to_owned())
    } else if file_val.is_some() {
        Some("document".to_owned())
    } else {
        Some("other".to_owned())
    };

    let file_name = entry
        .get("file_name")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty() && !is_placeholder_text(s))
        .map(str::to_owned)
        .or_else(|| {
            file_val
                .and_then(Value::as_str)
                .map(str::trim)
                .filter(|s| !s.is_empty() && !is_placeholder_text(s))
                .and_then(|s| Path::new(s).file_name().and_then(|n| n.to_str()))
                .map(str::to_owned)
        });

    let file_size =
        parse_i64_field(entry, "file_size").or_else(|| parse_i64_field(entry, "photo_file_size"));

    (true, media_kind, file_name, file_size)
}

fn is_placeholder_text(s: &str) -> bool {
    s.starts_with('(') && s.ends_with(')')
}

/// Extract plain caption text and deduplicated `tweet_id`s.
///
/// Prioritizes `text_entities` (`text_link.href`, `link.text`, `plain.text`)
/// and supplements/falls back to the polymorphic `text` field (`String` or
/// `Array<String | Object>`).
fn extract_text_and_tweet_ids(entry: &Value) -> (String, Vec<String>) {
    let mut tweet_ids = Vec::new();
    let mut plain_buf = String::new();

    if let Some(entities) = entry.get("text_entities").and_then(Value::as_array) {
        for entity in entities {
            let etype = entity.get("type").and_then(Value::as_str).unwrap_or("");
            let text = entity.get("text").and_then(Value::as_str).unwrap_or("");
            let href = entity.get("href").and_then(Value::as_str);

            plain_buf.push_str(text);

            if etype == "text_link"
                && let Some(url) = href
            {
                collect_tweet_ids_from_str(url, &mut tweet_ids);
            }
            if matches!(etype, "link" | "plain" | "text_link") {
                collect_tweet_ids_from_str(text, &mut tweet_ids);
            }
        }
    }

    if let Some(text_val) = entry.get("text") {
        let mut fallback_text = String::new();
        match text_val {
            Value::String(s) => {
                fallback_text.push_str(s);
                collect_tweet_ids_from_str(s, &mut tweet_ids);
            }
            Value::Array(parts) => {
                for part in parts {
                    match part {
                        Value::String(s) => {
                            fallback_text.push_str(s);
                            collect_tweet_ids_from_str(s, &mut tweet_ids);
                        }
                        Value::Object(obj) => {
                            if let Some(href) = obj.get("href").and_then(Value::as_str) {
                                collect_tweet_ids_from_str(href, &mut tweet_ids);
                            }
                            if let Some(t) = obj.get("text").and_then(Value::as_str) {
                                fallback_text.push_str(t);
                                collect_tweet_ids_from_str(t, &mut tweet_ids);
                            }
                        }
                        _ => {}
                    }
                }
            }
            _ => {}
        }
        if plain_buf.is_empty() {
            plain_buf = fallback_text;
        }
    }

    (plain_buf, tweet_ids)
}

/// Extract all normalized numeric tweet IDs from X/Twitter status URLs in `text`.
pub fn extract_tweet_ids_from_text(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    collect_tweet_ids_from_str(text, &mut out);
    out
}

fn collect_tweet_ids_from_str(text: &str, out: &mut Vec<String>) {
    static STATUS_RE: OnceLock<Regex> = OnceLock::new();
    let re = STATUS_RE.get_or_init(|| {
        Regex::new(
            r"(?i)https?://(?:www\.)?(?:x\.com|twitter\.com|mobile\.twitter\.com|vxtwitter\.com|fxtwitter\.com|fixupx\.com|girlcockx\.com|xcancel\.com)/(?:[^/\s?#]+/)?status(?:es)?/(\d+)",
        )
        .expect("valid tweet status regex")
    });
    for caps in re.captures_iter(text) {
        if let Some(m) = caps.get(1) {
            let id = m.as_str();
            if !out.iter().any(|existing| existing == id) {
                out.push(id.to_owned());
            }
        }
    }
}

fn make_caption_excerpt(text: &str) -> Option<String> {
    let trimmed = text.trim();
    if trimmed.is_empty() {
        return None;
    }
    let normalized: String = trimmed.split_whitespace().collect::<Vec<_>>().join(" ");
    if normalized.is_empty() {
        return None;
    }
    let excerpt: String = normalized.chars().take(CAPTION_EXCERPT_MAX_CHARS).collect();
    Some(excerpt)
}

fn parse_i64_field(obj: &Value, key: &str) -> Option<i64> {
    match obj.get(key)? {
        Value::Number(n) => n.as_i64(),
        Value::String(s) => s.trim().parse::<i64>().ok(),
        _ => None,
    }
}

fn parse_message_date_unix(entry: &Value) -> Option<i64> {
    if let Some(ts) = parse_i64_field(entry, "date_unixtime") {
        return Some(ts);
    }
    entry
        .get("date")
        .and_then(Value::as_str)
        .and_then(parse_iso8601_to_unix)
}

/// Minimal dependency-free UTC/naive ISO-8601 (`YYYY-MM-DDTHH:MM:SS[Z]`) to
/// Unix seconds parser used as a fallback when `date_unixtime` is omitted.
pub(crate) fn parse_iso8601_to_unix(raw: &str) -> Option<i64> {
    let s = raw.trim();
    let bytes = s.as_bytes();
    if bytes.len() < 19 {
        return None;
    }
    if bytes[4] != b'-'
        || bytes[7] != b'-'
        || !matches!(bytes[10], b'T' | b't' | b' ')
        || bytes[13] != b':'
        || bytes[16] != b':'
    {
        return None;
    }
    let year: i64 = s[0..4].parse().ok()?;
    let month: i64 = s[5..7].parse().ok()?;
    let day: i64 = s[8..10].parse().ok()?;
    let hour: i64 = s[11..13].parse().ok()?;
    let min: i64 = s[14..16].parse().ok()?;
    let sec: i64 = s[17..19].parse().ok()?;
    if !(1..=12).contains(&month)
        || !(1..=31).contains(&day)
        || !(0..=23).contains(&hour)
        || !(0..=59).contains(&min)
        || !(0..=60).contains(&sec)
    {
        return None;
    }
    let days = days_from_civil(year, month, day);
    Some(days * 86_400 + hour * 3_600 + min * 60 + sec)
}

/// Howard Hinnant's civil-to-days algorithm (days since 1970-01-01).
fn days_from_civil(year: i64, month: i64, day: i64) -> i64 {
    let y = if month <= 2 { year - 1 } else { year };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400;
    let mp = if month > 2 { month - 3 } else { month + 9 };
    let doy = (153 * mp + 2) / 5 + day - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}
