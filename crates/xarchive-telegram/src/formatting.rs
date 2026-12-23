//! Pure message formatting and media send planning.
//!
//! Everything in this module is a deterministic function of its arguments: it
//! reads no credential, holds no outbox lease, performs no I/O and starts no
//! request. Timeouts, cancellation, credential rotation and uncertain-send
//! outcomes stay in the transport and outbox code, so a caller can reuse the
//! planning helpers without inheriting any delivery state.
//!
//! The crate root re-exports every public item here, so existing call sites and
//! serialized payloads are unchanged.

use serde::{Deserialize, Serialize};

use crate::{
    MediaGroupItem, TELEGRAM_ALBUM_MIN_ITEMS, TELEGRAM_MEDIA_GROUP_LIMIT, TELEGRAM_TEXT_LIMIT,
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MetadataInput<'a> {
    pub tweet_id: &'a str,
    pub url: &'a str,
    pub username: Option<&'a str>,
    pub display_name: Option<&'a str>,
    pub created_at: Option<&'a str>,
    pub text: &'a str,
    pub tags: &'a [&'a str],
}

fn parse_two_digits(bytes: &[u8]) -> Option<u8> {
    if bytes.len() == 2 && bytes[0].is_ascii_digit() && bytes[1].is_ascii_digit() {
        Some((bytes[0] - b'0') * 10 + (bytes[1] - b'0'))
    } else {
        None
    }
}

fn format_iso8601_created_at(trimmed: &str) -> Option<String> {
    let bytes = trimmed.as_bytes();
    if bytes.len() < 16 {
        return None;
    }
    if !bytes[0..4].iter().all(u8::is_ascii_digit)
        || bytes[4] != b'-'
        || bytes[7] != b'-'
        || !matches!(bytes[10], b'T' | b't' | b' ')
        || bytes[13] != b':'
    {
        return None;
    }
    let month = parse_two_digits(&bytes[5..7])?;
    let day = parse_two_digits(&bytes[8..10])?;
    let hour = parse_two_digits(&bytes[11..13])?;
    let minute = parse_two_digits(&bytes[14..16])?;
    if !(1..=12).contains(&month) || !(1..=31).contains(&day) || hour > 23 || minute > 59 {
        return None;
    }

    let date = &trimmed[0..10];
    let time = &trimmed[11..16];
    let mut rest = &trimmed[16..];

    if let Some(after_colon) = rest.strip_prefix(':') {
        let sec_bytes = after_colon.as_bytes();
        if sec_bytes.len() < 2 {
            return None;
        }
        let second = parse_two_digits(&sec_bytes[..2])?;
        if second > 60 {
            return None;
        }
        rest = &after_colon[2..];
        if let Some(after_dot) = rest.strip_prefix('.') {
            let frac_len = after_dot.bytes().take_while(u8::is_ascii_digit).count();
            if frac_len == 0 {
                return None;
            }
            rest = &after_dot[frac_len..];
        }
    }

    if rest.is_empty() {
        return Some(format!("{date} {time}"));
    }
    if rest.eq_ignore_ascii_case("Z") {
        return Some(format!("{date} {time} UTC"));
    }

    let rest_bytes = rest.as_bytes();
    let sign = match rest_bytes.first().copied() {
        Some(b'+') => '+',
        Some(b'-') => '-',
        _ => return None,
    };
    let tz = &rest[1..];
    let tz_bytes = tz.as_bytes();
    let (tz_hour, tz_min) = if tz_bytes.len() == 5 && tz_bytes[2] == b':' {
        (
            parse_two_digits(&tz_bytes[0..2])?,
            parse_two_digits(&tz_bytes[3..5])?,
        )
    } else if tz_bytes.len() == 4 {
        (
            parse_two_digits(&tz_bytes[0..2])?,
            parse_two_digits(&tz_bytes[2..4])?,
        )
    } else {
        return None;
    };
    if tz_hour > 23 || tz_min > 59 {
        return None;
    }
    if tz_hour == 0 && tz_min == 0 {
        Some(format!("{date} {time} UTC"))
    } else {
        Some(format!("{date} {time} UTC{sign}{tz_hour:02}:{tz_min:02}"))
    }
}

fn civil_from_unix_seconds(unix_seconds: i64) -> Option<(i64, u32, u32, u32, u32)> {
    let days = unix_seconds.div_euclid(86_400);
    let secs_of_day = unix_seconds.rem_euclid(86_400);
    let hour = (secs_of_day / 3600) as u32;
    let minute = ((secs_of_day % 3600) / 60) as u32;
    // Howard Hinnant's civil_from_days algorithm (days since 1970-01-01).
    let z = days.checked_add(719_468)?;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = y + if m <= 2 { 1 } else { 0 };
    Some((year, m as u32, d as u32, hour, minute))
}

fn format_unix_timestamp_created_at(trimmed: &str) -> Option<String> {
    if !trimmed.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let raw = trimmed.parse::<i64>().ok()?;
    let unix_seconds = match trimmed.len() {
        10 => raw,
        13 => raw / 1000,
        _ => return None,
    };
    let (year, month, day, hour, minute) = civil_from_unix_seconds(unix_seconds)?;
    if !(1970..=2100).contains(&year) {
        return None;
    }
    Some(format!(
        "{year:04}-{month:02}-{day:02} {hour:02}:{minute:02} UTC"
    ))
}

fn format_created_at(raw: &str) -> Option<String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return None;
    }
    Some(
        format_iso8601_created_at(trimmed)
            .or_else(|| format_unix_timestamp_created_at(trimmed))
            .unwrap_or_else(|| trimmed.to_owned()),
    )
}

/// Normalize an arbitrary tag label into a Telegram-valid hashtag body (without leading `#`).
pub fn normalize_telegram_hashtag(tag: &str) -> Option<String> {
    let trimmed = tag.trim().trim_start_matches('#').trim();
    if trimmed.is_empty() {
        return None;
    }
    let mut normalized = String::with_capacity(trimmed.len());
    let mut prev_underscore = false;
    for ch in trimmed.chars() {
        if ch.is_alphanumeric() {
            normalized.push(ch);
            prev_underscore = false;
        } else if (ch == '_' || ch.is_whitespace() || matches!(ch, '-' | '/' | '.'))
            && !prev_underscore
            && !normalized.is_empty()
        {
            normalized.push('_');
            prev_underscore = true;
        }
    }
    while normalized.ends_with('_') {
        normalized.pop();
    }
    if normalized.is_empty() {
        None
    } else {
        Some(normalized)
    }
}

fn auto_author_hashtag(display_name: Option<&str>, username: Option<&str>) -> Option<String> {
    display_name
        .and_then(normalize_telegram_hashtag)
        .or_else(|| username.and_then(normalize_telegram_hashtag))
}

fn format_hashtag_line(
    tags: &[&str],
    display_name: Option<&str>,
    username: Option<&str>,
) -> Option<String> {
    let mut seen = Vec::new();
    for tag in tags {
        if let Some(norm) = normalize_telegram_hashtag(tag)
            && !seen
                .iter()
                .any(|existing: &String| existing.eq_ignore_ascii_case(&norm))
        {
            seen.push(norm);
        }
    }
    if let Some(author_tag) = auto_author_hashtag(display_name, username)
        && !seen
            .iter()
            .any(|existing: &String| existing.eq_ignore_ascii_case(&author_tag))
    {
        seen.push(author_tag);
    }
    if seen.is_empty() {
        None
    } else {
        Some(
            seen.into_iter()
                .map(|tag| format!("#{tag}"))
                .collect::<Vec<_>>()
                .join(" "),
        )
    }
}

pub fn format_metadata(input: &MetadataInput<'_>) -> String {
    let author = match (input.display_name, input.username) {
        (Some(name), Some(username)) => format!("{name} (@{username})"),
        (Some(name), None) => name.to_owned(),
        (None, Some(username)) => format!("@{username}"),
        (None, None) => "Unknown author".to_owned(),
    };
    let mut output = format!("{author}\nhttps://x.com/i/status/{}", input.tweet_id);
    if let Some(created_at) = input.created_at.and_then(format_created_at) {
        output.push_str("\n发布时间：");
        output.push_str(&created_at);
    }
    output.push_str("\n\n");
    output.push_str(input.text.trim());
    if let Some(tag_line) = format_hashtag_line(input.tags, input.display_name, input.username) {
        output.push_str("\n\n");
        output.push_str(&tag_line);
    }
    if !input.url.is_empty() && !output.contains(input.url) {
        output.push('\n');
        output.push_str(input.url);
    }
    output
}

/// Format Telegram caption/text within `max_chars` (UTF-16/Unicode safe bound),
/// preserving the header, `#tags` line, and trailing URL while truncating body
/// text when necessary.
pub fn fit_telegram_caption(input: &MetadataInput<'_>, max_chars: usize) -> String {
    let full = format_metadata(input);
    if full.chars().count() <= max_chars {
        return full;
    }
    let empty_body = format_metadata(&MetadataInput {
        text: "",
        ..input.clone()
    });
    let fixed_len = empty_body.chars().count();
    if fixed_len + 1 >= max_chars {
        return full.chars().take(max_chars).collect();
    }
    let body_budget = max_chars - fixed_len - 1;
    let truncated_body: String = input.text.trim().chars().take(body_budget).collect();
    let truncated = format!("{truncated_body}…");
    format_metadata(&MetadataInput {
        text: &truncated,
        ..input.clone()
    })
}

pub fn split_text(text: &str, limit: usize) -> Vec<String> {
    if limit == 0 || text.is_empty() {
        return Vec::new();
    }
    let chars: Vec<char> = text.chars().collect();
    chars
        .chunks(limit)
        .map(|chunk| chunk.iter().collect())
        .collect()
}

pub fn split_for_telegram(text: &str) -> Vec<String> {
    split_text(text, TELEGRAM_TEXT_LIMIT)
}

/// How a media item is classified for delivery.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MediaKind {
    Photo,
    Video,
    Document,
}

/// Delivery intent for a media item.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, ts_rs::TS)]
#[serde(rename_all = "snake_case")]
pub enum UploadMode {
    /// Browse in the client: photo/video/album methods. No byte-identical
    /// download promise.
    #[default]
    Display,
    /// Preserve the exact bytes: a file message, hash-verified on download.
    OriginalFile,
}

impl MediaKind {
    pub fn api_media_type(self) -> &'static str {
        match self {
            Self::Photo => "photo",
            Self::Video => "video",
            Self::Document => "document",
        }
    }
}

/// One unit of a send plan: either an album or a standalone item.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MediaGroupSend {
    Album(Vec<MediaGroupItem>),
    Single(MediaGroupItem),
}

/// Classify a media item for display purposes.
///
/// The declared MIME type wins, with the file extension as a fallback.
/// Anything unrecognised becomes a `Document`, which is the safe choice: it
/// never claims the client can render or play the file inline.
pub fn classify_media(mime_type: Option<&str>, file_name: &str) -> MediaKind {
    let mime = mime_type.unwrap_or("").trim().to_ascii_lowercase();
    // `image/gif` is an animation, not a still photo, so it falls through to
    // `Document` rather than being claimed as a photo.
    if mime.starts_with("image/") && mime != "image/gif" {
        return MediaKind::Photo;
    }
    if mime.starts_with("video/") {
        return MediaKind::Video;
    }
    let extension = normalized_extension(file_name);
    match extension.as_str() {
        "jpg" | "jpeg" | "png" | "webp" => MediaKind::Photo,
        "mp4" | "mov" | "m4v" | "webm" => MediaKind::Video,
        _ => MediaKind::Document,
    }
}

/// Build a deterministic, collision-resistant upload file name (TG-03).
///
/// Shape: `x_<tweet_id>_<media_index>_<hash_prefix>.<ext>`. It is never a
/// generic name such as `video.mp4`, never contains an absolute local path, and
/// never renames the archived file on disk.
pub fn stable_upload_file_name(
    tweet_id: &str,
    media_index: u32,
    content_hash_hex: &str,
    original_file_name: &str,
) -> String {
    let tweet = sanitize_token(tweet_id, 32);
    let mut hash_prefix: String = content_hash_hex
        .chars()
        .filter(char::is_ascii_hexdigit)
        .take(12)
        .collect();
    hash_prefix = hash_prefix.to_ascii_lowercase();
    if hash_prefix.is_empty() {
        hash_prefix = "nohash".to_owned();
    }
    let extension = normalized_extension(original_file_name);
    format!("x_{tweet}_{media_index:02}_{hash_prefix}.{extension}")
}

fn normalized_extension(file_name: &str) -> String {
    let raw = file_name
        .rsplit_once('.')
        .map(|(_, extension)| extension)
        .unwrap_or("");
    let cleaned: String = raw
        .chars()
        .filter(char::is_ascii_alphanumeric)
        .take(8)
        .collect();
    let cleaned = cleaned.to_ascii_lowercase();
    if cleaned.is_empty() {
        "bin".to_owned()
    } else {
        cleaned
    }
}

fn sanitize_token(value: &str, max: usize) -> String {
    let cleaned: String = value
        .chars()
        .filter(char::is_ascii_alphanumeric)
        .take(max)
        .collect();
    if cleaned.is_empty() {
        "unknown".to_owned()
    } else {
        cleaned
    }
}

/// Group items into sendable units.
///
/// [`media_groups`] chunks by the album maximum, which can leave a trailing
/// group of one item. Because an album requires 2–10 items, any such group is
/// promoted to a standalone single send instead of an invalid one-item album.
pub fn media_send_plan(items: Vec<MediaGroupItem>) -> Vec<MediaGroupSend> {
    media_groups(items)
        .into_iter()
        .map(|mut group| {
            if group.len() < TELEGRAM_ALBUM_MIN_ITEMS
                && let Some(single) = group.pop()
            {
                return MediaGroupSend::Single(single);
            }
            MediaGroupSend::Album(group)
        })
        .collect()
}

pub fn media_groups(items: Vec<MediaGroupItem>) -> Vec<Vec<MediaGroupItem>> {
    items
        .chunks(TELEGRAM_MEDIA_GROUP_LIMIT)
        .map(|group| group.to_vec())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_metadata_and_continuations() {
        let input = MetadataInput {
            tweet_id: "123",
            url: "https://x.com/alice/status/123",
            username: Some("alice"),
            display_name: Some("Alice"),
            created_at: None,
            text: "hello",
            tags: &["person", "launch"],
        };
        let text = format_metadata(&input);
        assert!(text.contains("Alice (@alice)"));
        assert!(!text.contains("发布时间："));
        assert!(text.contains("#person #launch"));
        assert_eq!(split_text("你好世界", 2), vec!["你好", "世界"]);
    }

    #[test]
    fn formats_created_at_variants_and_omits_blank_values() {
        let base = MetadataInput {
            tweet_id: "123456789",
            url: "https://x.com/i/status/123456789",
            username: Some("username"),
            display_name: Some("Display Name"),
            created_at: None,
            text: "推文正文内容",
            tags: &[],
        };
        assert_eq!(
            format_metadata(&base),
            "Display Name (@username)\nhttps://x.com/i/status/123456789\n\n推文正文内容\n\n#Display_Name"
        );
        assert_eq!(
            format_metadata(&MetadataInput {
                created_at: Some("   "),
                ..base
            }),
            format_metadata(&base)
        );

        for utc_input in [
            "2026-12-15T12:34:56Z",
            "2026-12-15t12:34:56.789z",
            "2026-12-15T12:34:56+00:00",
            "2026-12-15T12:34Z",
        ] {
            assert_eq!(
                format_metadata(&MetadataInput {
                    created_at: Some(utc_input),
                    ..base
                }),
                "Display Name (@username)\nhttps://x.com/i/status/123456789\n发布时间：2026-12-15 12:34 UTC\n\n推文正文内容\n\n#Display_Name",
                "input={utc_input}"
            );
        }

        assert_eq!(
            format_metadata(&MetadataInput {
                created_at: Some("2026-12-15T20:34:56+08:00"),
                ..base
            }),
            "Display Name (@username)\nhttps://x.com/i/status/123456789\n发布时间：2026-12-15 20:34 UTC+08:00\n\n推文正文内容\n\n#Display_Name"
        );
        assert_eq!(
            format_metadata(&MetadataInput {
                created_at: Some("2026-12-15T07:34:56.123-0500"),
                ..base
            }),
            "Display Name (@username)\nhttps://x.com/i/status/123456789\n发布时间：2026-12-15 07:34 UTC-05:00\n\n推文正文内容\n\n#Display_Name"
        );
        assert_eq!(
            format_metadata(&MetadataInput {
                created_at: Some("2026-12-15 12:34:56"),
                ..base
            }),
            "Display Name (@username)\nhttps://x.com/i/status/123456789\n发布时间：2026-12-15 12:34\n\n推文正文内容\n\n#Display_Name"
        );
        assert_eq!(
            format_metadata(&MetadataInput {
                created_at: Some("  Mon Dec 15 12:34:56 +0000 2026  "),
                ..base
            }),
            "Display Name (@username)\nhttps://x.com/i/status/123456789\n发布时间：Mon Dec 15 12:34:56 +0000 2026\n\n推文正文内容\n\n#Display_Name"
        );
        assert_eq!(
            format_metadata(&MetadataInput {
                created_at: Some("  2026年12月15日  "),
                ..base
            }),
            "Display Name (@username)\nhttps://x.com/i/status/123456789\n发布时间：2026年12月15日\n\n推文正文内容\n\n#Display_Name"
        );
    }

    #[test]
    fn created_at_metadata_works_with_caption_merge_and_long_utf8_continuations() {
        let short = format_metadata(&MetadataInput {
            tweet_id: "999",
            url: "https://x.com/i/status/999",
            username: Some("alice"),
            display_name: Some("Alice"),
            created_at: Some("2026-12-15T12:34:56Z"),
            text: "短图文配文内容",
            tags: &["art"],
        });
        assert!(short.chars().count() <= crate::TELEGRAM_CAPTION_LIMIT);
        assert!(short.contains("发布时间：2026-12-15 12:34 UTC"));

        let long_body = "中文长文🌟".repeat(1200);
        let long_formatted = format_metadata(&MetadataInput {
            tweet_id: "999",
            url: "https://x.com/i/status/999",
            username: Some("alice"),
            display_name: Some("Alice"),
            created_at: Some("2026-12-15T12:34:56Z"),
            text: &long_body,
            tags: &[],
        });
        assert!(long_formatted.chars().count() > TELEGRAM_TEXT_LIMIT);
        let chunks = split_for_telegram(&long_formatted);
        assert!(chunks.len() >= 2);
        assert!(chunks[0].contains("发布时间：2026-12-15 12:34 UTC"));
        assert!(
            chunks
                .iter()
                .all(|c| c.chars().count() <= TELEGRAM_TEXT_LIMIT)
        );
        assert_eq!(chunks.concat(), long_formatted);
    }

    fn photo_item(index: usize) -> MediaGroupItem {
        MediaGroupItem {
            media_type: "photo".into(),
            media: format!("file-{index}"),
            caption: None,
        }
    }

    #[test]
    fn groups_media_in_telegram_limit() {
        let items = (0..21)
            .map(|index| MediaGroupItem {
                media_type: "photo".into(),
                media: format!("file-{index}"),
                caption: None,
            })
            .collect();
        let groups = media_groups(items);
        assert_eq!(groups.len(), 3);
        assert_eq!(groups[0].len(), 10);
        assert_eq!(groups[2].len(), 1);
    }

    #[test]
    fn classifies_media_by_mime_then_extension() {
        assert_eq!(
            classify_media(Some("image/jpeg"), "a.jpg"),
            MediaKind::Photo
        );
        assert_eq!(classify_media(Some("IMAGE/PNG"), "a.png"), MediaKind::Photo);
        assert_eq!(classify_media(Some("video/mp4"), "a.mp4"), MediaKind::Video);
        // A GIF is an animation, not a still photo; document is the safe claim.
        assert_eq!(
            classify_media(Some("image/gif"), "a.gif"),
            MediaKind::Document
        );
        // The extension is only a fallback when the MIME type is absent/unknown.
        assert_eq!(classify_media(None, "PHOTO.PNG"), MediaKind::Photo);
        assert_eq!(classify_media(None, "clip.MOV"), MediaKind::Video);
        assert_eq!(
            classify_media(Some("application/octet-stream"), "archive.zip"),
            MediaKind::Document
        );
        assert_eq!(classify_media(None, "noext"), MediaKind::Document);
    }

    #[test]
    fn builds_stable_upload_file_names() {
        let name = stable_upload_file_name(
            "1234567890123456789",
            2,
            "A1B2C3D4E5F60708112233",
            "IMG_0001.JPG",
        );
        assert_eq!(name, "x_1234567890123456789_02_a1b2c3d4e5f6.jpg");

        // Deterministic: identical inputs give an identical name.
        assert_eq!(
            name,
            stable_upload_file_name(
                "1234567890123456789",
                2,
                "A1B2C3D4E5F60708112233",
                "IMG_0001.JPG"
            )
        );
        // Two-digit index keeps names sortable and distinct.
        assert!(stable_upload_file_name("9", 12, "aa", "a.mp4").contains("_12_"));
        // Never a generic name and never a local path fragment.
        assert!(!name.contains('/'));
        assert!(!name.contains('\\'));
        assert!(!name.contains(':'));
        assert_ne!(name, "video.mp4");
        // A missing or non-hex hash still yields a usable, distinct name.
        assert!(stable_upload_file_name("9", 1, "", "a.mp4").contains("nohash"));
        assert!(stable_upload_file_name("9", 1, "zzz", "a.mp4").contains("nohash"));
        // Path-hostile inputs are sanitised, not passed through.
        assert_eq!(
            stable_upload_file_name("../../etc/passwd", 1, "ab", "../../a.mp4"),
            "x_etcpasswd_01_ab.mp4"
        );
        // A missing extension falls back to `bin` rather than an empty suffix.
        assert!(stable_upload_file_name("9", 1, "ab", "noext").ends_with(".bin"));
    }

    #[test]
    fn promotes_a_trailing_single_item_out_of_an_album() {
        assert!(media_send_plan(vec![]).is_empty());

        assert_eq!(
            media_send_plan(vec![photo_item(0)]),
            vec![MediaGroupSend::Single(photo_item(0))]
        );

        let pair = media_send_plan((0..2).map(photo_item).collect());
        assert!(matches!(&pair[..], [MediaGroupSend::Album(items)] if items.len() == 2));

        // Whole multiples of ten never yield a single-item album.
        for total in [10usize, 20] {
            let plan = media_send_plan((0..total).map(photo_item).collect());
            assert!(
                plan.iter()
                    .all(|group| matches!(group, MediaGroupSend::Album(_))),
                "{total} items must not produce a single-item album"
            );
        }

        // 11 and 21 leave a trailing remainder of one: it becomes a Single,
        // never an invalid one-item album.
        for total in [11usize, 21] {
            let plan = media_send_plan((0..total).map(photo_item).collect());
            assert_eq!(plan.len(), if total == 11 { 2 } else { 3 });
            assert!(matches!(plan.last(), Some(MediaGroupSend::Single(_))));
            assert!(
                plan[..plan.len() - 1].iter().all(
                    |group| matches!(group, MediaGroupSend::Album(items) if items.len() == 10)
                )
            );
        }
    }

    #[test]
    fn formats_unix_millisecond_and_second_timestamps_and_normalizes_hashtags() {
        let formatted = format_metadata(&MetadataInput {
            tweet_id: "2122740072386609201",
            url: "https://x.com/NASA/status/2122740072386609201",
            username: Some("NASA"),
            display_name: Some("NASA"),
            created_at: Some("1796891297561"),
            text: "Join us!",
            tags: &["#航天-探索", "NASA News", "航天_探索", "  "],
        });
        assert!(formatted.contains("发布时间：2026-12-10 08:28 UTC"));
        assert!(formatted.contains("#航天_探索 #NASA_News"));
    }

    #[test]
    fn fit_telegram_caption_truncates_body_while_preserving_tags() {
        let long_body = "A".repeat(1200);
        let fitted = fit_telegram_caption(
            &MetadataInput {
                tweet_id: "99",
                url: "https://x.com/NASA/status/99",
                username: Some("NASA"),
                display_name: Some("NASA"),
                created_at: Some("2026-12-10T08:28:00Z"),
                text: &long_body,
                tags: &["航天", "NASA"],
            },
            1024,
        );
        assert!(fitted.chars().count() <= 1024);
        assert!(fitted.contains("#航天 #NASA"));
        assert!(fitted.contains("https://x.com/NASA/status/99"));
        assert!(fitted.contains('…'));
    }

    #[test]
    fn auto_adds_author_hashtag_and_falls_back_to_username() {
        let formatted = format_metadata(&MetadataInput {
            tweet_id: "2134900927001739307",
            url: "https://x.com/i/status/2134900927001739307",
            username: Some("czhdfjfd"),
            display_name: Some("czh"),
            created_at: Some("2026-12-21 06:37"),
            text: "🍊🐟",
            tags: &[],
        });
        assert_eq!(
            formatted,
            "czh (@czhdfjfd)\nhttps://x.com/i/status/2134900927001739307\n发布时间：2026-12-21 06:37\n\n🍊🐟\n\n#czh"
        );

        // Emoji-only display name falls back to username.
        let fallback = format_metadata(&MetadataInput {
            tweet_id: "100",
            url: "https://x.com/i/status/100",
            username: Some("czhdfjfd"),
            display_name: Some("🍊🐟"),
            created_at: None,
            text: "hi",
            tags: &[],
        });
        assert!(fallback.ends_with("\n\n#czhdfjfd"));

        // Case-insensitive deduplication when author tag already exists.
        let dedup = format_metadata(&MetadataInput {
            tweet_id: "101",
            url: "https://x.com/i/status/101",
            username: Some("czhdfjfd"),
            display_name: Some("czh"),
            created_at: None,
            text: "hi",
            tags: &["CZH", "插画"],
        });
        assert!(dedup.ends_with("\n\n#CZH #插画"));

        // Missing or punctuation-only author names emit no trailing hashtag.
        let missing = format_metadata(&MetadataInput {
            tweet_id: "102",
            url: "https://x.com/i/status/102",
            username: None,
            display_name: None,
            created_at: None,
            text: "hi",
            tags: &[],
        });
        assert!(!missing.contains('#'));

        let empty_author = format_metadata(&MetadataInput {
            tweet_id: "103",
            url: "https://x.com/i/status/103",
            username: Some("!!!"),
            display_name: Some("   "),
            created_at: None,
            text: "hi",
            tags: &[],
        });
        assert!(!empty_author.contains('#'));
    }
}
