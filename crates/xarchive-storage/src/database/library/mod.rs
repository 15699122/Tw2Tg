use serde::{Deserialize, Serialize};

mod queries;
mod storage_and_purge;
#[cfg(test)]
mod tests;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeletedArchivedTweet {
    pub tweet_id: String,
    pub archive_directory: Option<String>,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, ts_rs::TS)]
#[serde(rename_all = "snake_case")]
pub enum TelegramLibraryFilter {
    Unsent,
    Sent,
    FailedOrUnknown,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq, ts_rs::TS)]
pub struct ArchivedLibraryFilter {
    pub query: Option<String>,
    pub username: Option<String>,
    pub tag: Option<String>,
    /// Exact tag names; a tweet must carry every listed tag (multi-select filter).
    #[serde(default)]
    pub tags: Vec<String>,
    pub media_kind: Option<String>,
    pub since: Option<String>,
    pub until: Option<String>,
    #[serde(default)]
    pub telegram_status: Option<TelegramLibraryFilter>,
    #[serde(default)]
    pub telegram_bot_identity: Option<String>,
    #[serde(default)]
    pub telegram_chat_id: Option<String>,
    pub limit: u32,
    pub offset: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, ts_rs::TS)]
pub struct ArchivedLibraryCard {
    pub tweet_id: String,
    pub username: Option<String>,
    pub display_name: Option<String>,
    pub text: Option<String>,
    pub created_at: Option<String>,
    pub archived_at: String,
    pub archive_directory: String,
    #[ts(type = "number")]
    pub media_count: u64,
    pub media_kinds: Vec<String>,
    pub preview_relative_path: Option<String>,
    pub tags: Vec<String>,
    #[serde(default)]
    pub telegram_delivery_state: Option<String>,
    #[serde(default)]
    pub telegram_message_id: Option<String>,
    #[serde(default)]
    pub telegram_chat_id: Option<String>,
    #[serde(default)]
    pub local_media_purged_at: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, ts_rs::TS)]
pub struct ArchivedLibraryMediaItem {
    #[ts(type = "number")]
    pub media_index: i64,
    pub media_type: String,
    pub relative_path: String,
    pub sha256: Option<String>,
    #[ts(type = "number | null")]
    pub file_size: Option<i64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, ts_rs::TS)]
pub struct ArchivedLibraryDetail {
    #[serde(flatten)]
    pub card: ArchivedLibraryCard,
    pub media: Vec<ArchivedLibraryMediaItem>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, ts_rs::TS)]
pub struct ArchivedLibraryPage {
    pub items: Vec<ArchivedLibraryCard>,
    #[ts(type = "number")]
    pub total: u64,
    pub limit: u32,
    pub offset: u32,
    #[serde(default)]
    #[ts(type = "number")]
    pub telegram_unsent_count: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, ts_rs::TS)]
pub struct ArchivedQuotedRef {
    pub tweet_id: String,
    /// `None` when the quoted tweet itself has not been archived locally.
    pub detail: Option<ArchivedLibraryDetail>,
}

/// Reply-chain and quote relations of one archived tweet.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, ts_rs::TS)]
pub struct ArchivedTweetContext {
    /// Archived ancestors, oldest first (the immediate parent is last).
    pub ancestors: Vec<ArchivedLibraryDetail>,
    /// First missing (not archived) ancestor id, when the chain breaks.
    pub missing_ancestor_id: Option<String>,
    /// Archived descendants in chronological order (nested replies included).
    pub replies: Vec<ArchivedLibraryDetail>,
    pub quoted: Option<ArchivedQuotedRef>,
}

pub(super) const CONTEXT_MAX_ANCESTORS: usize = 25;
pub(super) const CONTEXT_MAX_REPLIES: usize = 50;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, ts_rs::TS)]
pub struct KnownBatchAccount {
    pub username: String,
    pub profile_url: String,
    pub last_batch_at: String,
    pub last_archived_at: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq, ts_rs::TS)]
pub struct AuthorStorageStat {
    pub username: Option<String>,
    pub display_name: Option<String>,
    #[ts(type = "number")]
    pub tweet_count: u64,
    #[ts(type = "number")]
    pub file_count: u64,
    #[ts(type = "number")]
    pub total_bytes: u64,
    #[ts(type = "number")]
    pub purged_tweet_count: u64,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq, ts_rs::TS)]
pub struct LibraryStorageStats {
    #[ts(type = "number")]
    pub total_tweets: u64,
    #[ts(type = "number")]
    pub archived_media_files: u64,
    #[ts(type = "number")]
    pub total_bytes: u64,
    #[serde(default)]
    #[ts(type = "number")]
    pub deduplicated_bytes: u64,
    #[serde(default)]
    #[ts(type = "number")]
    pub dedup_saved_bytes: u64,
    #[serde(default)]
    #[ts(type = "number")]
    pub deduplicated_media_files: u64,
    #[ts(type = "number")]
    pub purged_tweets: u64,
    #[ts(type = "number")]
    pub sent_unpurged_tweets: u64,
    #[ts(type = "number")]
    pub pending_tweets: u64,
    #[ts(type = "number")]
    pub unsent_tweets: u64,
    pub by_author: Vec<AuthorStorageStat>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PurgeCandidateMediaItem {
    pub relative_path: String,
    pub content_link_group: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PurgeCandidateTweet {
    pub tweet_row_id: i64,
    pub tweet_id: String,
    pub archive_directory: String,
    pub confirmed_at: String,
    pub media_relative_paths: Vec<String>,
    pub media_items: Vec<PurgeCandidateMediaItem>,
}

/// Build an FTS5 `trigram` MATCH expression when every whitespace-delimited term
/// has at least 3 Unicode scalar values. Shorter terms return `None` so callers
/// fall back to escaped `LIKE` matching (preserving 1-2 char CJK/English queries).
pub(super) fn build_fts5_match_query(raw: &str) -> Option<String> {
    let mut terms = Vec::new();
    for token in raw.split_whitespace() {
        let cleaned: String = token.chars().filter(|ch| !ch.is_control()).collect();
        if cleaned.is_empty() {
            continue;
        }
        if cleaned.chars().count() < 3 {
            return None;
        }
        let escaped = cleaned.replace('"', "\"\"");
        terms.push(format!("\"{escaped}\""));
    }
    if terms.is_empty() {
        None
    } else {
        Some(terms.join(" "))
    }
}

pub(super) fn escape_like_pattern(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len() + 2);
    out.push('%');
    for ch in raw.to_lowercase().chars() {
        if matches!(ch, '\\' | '%' | '_') {
            out.push('\\');
        }
        out.push(ch);
    }
    out.push('%');
    out
}
