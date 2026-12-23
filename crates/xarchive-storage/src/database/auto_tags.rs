//! Persistent auto-tag rules and manual tag editing for the archive library.

use regex::RegexBuilder;
use rusqlite::{Connection, OptionalExtension, params};
use serde::{Deserialize, Serialize};
use xarchive_core::{TagInput, TagRule};

use crate::{Database, StorageError};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, ts_rs::TS)]
pub struct AutoTagRule {
    #[ts(type = "number")]
    pub id: i64,
    pub kind: String,
    pub pattern: String,
    pub tag: String,
    pub enabled: bool,
    pub created_at: String,
    #[serde(default)]
    pub target_chat_id: Option<String>,
    #[serde(default)]
    #[ts(type = "number | null")]
    pub message_thread_id: Option<i64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, ts_rs::TS)]
pub struct TelegramRouteTarget {
    pub target_chat_id: Option<String>,
    #[ts(type = "number | null")]
    pub message_thread_id: Option<i64>,
    #[ts(type = "number")]
    pub rule_id: i64,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq, ts_rs::TS)]
pub struct AutoTagApplyReport {
    #[ts(type = "number")]
    pub scanned: u64,
    #[ts(type = "number")]
    pub matched: u64,
    #[ts(type = "number")]
    pub attached: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, ts_rs::TS)]
pub struct TagCount {
    pub name: String,
    #[ts(type = "number")]
    pub count: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, ts_rs::TS)]
pub struct TelegramCaptionSyncTarget {
    #[ts(type = "number")]
    pub delivery_id: i64,
    #[ts(type = "number")]
    pub tweet_row_id: i64,
    pub tweet_id: String,
    pub url: String,
    pub username: Option<String>,
    pub display_name: Option<String>,
    pub created_at: Option<String>,
    pub text: String,
    pub chat_id: String,
    #[ts(type = "number")]
    pub message_id: i64,
    pub upload_mode: String,
    pub caption_template_ver: Option<String>,
    pub tags: Vec<String>,
}

enum Matcher {
    Core(TagRule),
    Regex(regex::Regex),
}

struct CompiledRule {
    id: i64,
    kind: String,
    tag: String,
    target_chat_id: Option<String>,
    message_thread_id: Option<i64>,
    matcher: Matcher,
}

impl CompiledRule {
    fn matches(&self, input: &TagInput<'_>) -> bool {
        match &self.matcher {
            Matcher::Core(rule) => rule.matches(input),
            Matcher::Regex(regex) => regex.is_match(input.text),
        }
    }
}

struct TweetFacts {
    username: Option<String>,
    text: String,
    tweet_type: String,
    media_types: Vec<String>,
}

fn normalize_media_type(value: &str) -> String {
    let lowered = value.trim().to_ascii_lowercase();
    if lowered == "image" {
        "photo".to_owned()
    } else {
        lowered
    }
}

fn validate_tag_name(tag: &str) -> Result<String, StorageError> {
    let tag = tag.trim();
    if tag.is_empty() || tag.len() > 128 || tag.chars().any(char::is_control) {
        return Err(StorageError::InvalidMetadata("tag name is invalid".into()));
    }
    Ok(tag.to_owned())
}

fn normalize_target_chat_id(raw: Option<&str>) -> Result<Option<String>, StorageError> {
    let Some(value) = raw.map(str::trim).filter(|value| !value.is_empty()) else {
        return Ok(None);
    };
    if value.len() > 128
        || value
            .chars()
            .any(|ch| ch.is_whitespace() || ch.is_control())
    {
        return Err(StorageError::InvalidMetadata(
            "target_chat_id is invalid".into(),
        ));
    }
    let digits = value.strip_prefix('-').unwrap_or(value);
    let is_numeric_id = !digits.is_empty() && digits.chars().all(|ch| ch.is_ascii_digit());
    let is_username = value.strip_prefix('@').is_some_and(|name| {
        !name.is_empty()
            && name
                .chars()
                .all(|ch| ch.is_ascii_alphanumeric() || ch == '_')
    });
    if !is_numeric_id && !is_username {
        return Err(StorageError::InvalidMetadata(
            "target_chat_id must be a numeric ID or @username".into(),
        ));
    }
    Ok(Some(value.to_owned()))
}

fn validate_message_thread_id(raw: Option<i64>) -> Result<Option<i64>, StorageError> {
    match raw {
        None => Ok(None),
        Some(value) if value > 0 => Ok(Some(value)),
        Some(_) => Err(StorageError::InvalidMetadata(
            "message_thread_id must be positive".into(),
        )),
    }
}

fn route_specificity(kind: &str) -> u8 {
    match kind {
        "username" => 3,
        "text_regex" => 2,
        "text_contains" => 1,
        "media_type" => 0,
        _ => 0,
    }
}

fn build_regex(pattern: &str) -> Result<regex::Regex, StorageError> {
    RegexBuilder::new(pattern)
        .case_insensitive(true)
        .size_limit(1 << 20)
        .build()
        .map_err(|error| StorageError::InvalidMetadata(format!("invalid regex: {error}")))
}

/// Validate and normalize a rule definition, returning the canonical pattern.
fn normalize_rule(kind: &str, pattern: &str) -> Result<String, StorageError> {
    let pattern = pattern.trim();
    if pattern.is_empty() || pattern.len() > 256 || pattern.chars().any(char::is_control) {
        return Err(StorageError::InvalidMetadata(
            "rule pattern is invalid".into(),
        ));
    }
    match kind {
        "username" => {
            let name = pattern.trim_start_matches('@').to_ascii_lowercase();
            if name.is_empty() || name.chars().any(char::is_whitespace) {
                return Err(StorageError::InvalidMetadata("username is invalid".into()));
            }
            Ok(name)
        }
        "text_contains" => Ok(pattern.to_owned()),
        "text_regex" => {
            build_regex(pattern)?;
            Ok(pattern.to_owned())
        }
        "media_type" => {
            let media = normalize_media_type(pattern);
            if matches!(media.as_str(), "photo" | "video" | "animated_gif") {
                Ok(media)
            } else {
                Err(StorageError::InvalidMetadata(
                    "media type must be photo, video or animated_gif".into(),
                ))
            }
        }
        _ => Err(StorageError::InvalidMetadata(
            "unknown auto-tag rule kind".into(),
        )),
    }
}

fn compile(
    id: i64,
    kind: &str,
    pattern: &str,
    tag: &str,
    target_chat_id: Option<String>,
    message_thread_id: Option<i64>,
) -> Option<CompiledRule> {
    let matcher = match kind {
        "username" => Matcher::Core(TagRule::Username {
            value: pattern.to_owned(),
            tag: tag.to_owned(),
        }),
        "text_contains" => Matcher::Core(TagRule::TextContains {
            value: pattern.to_owned(),
            tag: tag.to_owned(),
        }),
        "media_type" => Matcher::Core(TagRule::MediaType {
            value: pattern.to_owned(),
            tag: tag.to_owned(),
        }),
        "text_regex" => Matcher::Regex(build_regex(pattern).ok()?),
        _ => return None,
    };
    Some(CompiledRule {
        id,
        kind: kind.to_owned(),
        tag: tag.to_owned(),
        target_chat_id,
        message_thread_id,
        matcher,
    })
}

fn load_rules(connection: &Connection) -> Result<Vec<AutoTagRule>, StorageError> {
    let mut statement = connection.prepare(
        "SELECT id, kind, pattern, tag, enabled, created_at, target_chat_id, message_thread_id FROM auto_tag_rules ORDER BY id ASC",
    )?;
    let rows = statement.query_map([], |row| {
        Ok(AutoTagRule {
            id: row.get(0)?,
            kind: row.get(1)?,
            pattern: row.get(2)?,
            tag: row.get(3)?,
            enabled: row.get::<_, i64>(4)? != 0,
            created_at: row.get(5)?,
            target_chat_id: row.get(6)?,
            message_thread_id: row.get(7)?,
        })
    })?;
    rows.collect::<Result<Vec<_>, _>>()
        .map_err(StorageError::from)
}

fn compile_enabled(connection: &Connection) -> Result<Vec<CompiledRule>, StorageError> {
    Ok(load_rules(connection)?
        .into_iter()
        .filter(|rule| rule.enabled)
        .filter_map(|rule| {
            compile(
                rule.id,
                &rule.kind,
                &rule.pattern,
                &rule.tag,
                rule.target_chat_id,
                rule.message_thread_id,
            )
        })
        .collect())
}

fn load_facts(
    connection: &Connection,
    tweet_row_id: i64,
) -> Result<Option<TweetFacts>, StorageError> {
    let head = connection
        .query_row(
            "SELECT (SELECT username FROM user_names WHERE user_id = t.user_id ORDER BY id DESC LIMIT 1), t.text, t.tweet_type
             FROM tweets t WHERE t.id = ?1 AND t.archived_at IS NOT NULL",
            [tweet_row_id],
            |row| {
                Ok((
                    row.get::<_, Option<String>>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, String>(2)?,
                ))
            },
        )
        .optional()?;
    let Some((username, text, tweet_type)) = head else {
        return Ok(None);
    };
    let mut statement = connection.prepare("SELECT media_type FROM media WHERE tweet_id = ?1")?;
    let media_types = statement
        .query_map([tweet_row_id], |row| row.get::<_, String>(0))?
        .collect::<Result<Vec<_>, _>>()?
        .iter()
        .map(|value| normalize_media_type(value))
        .collect();
    Ok(Some(TweetFacts {
        username,
        text,
        tweet_type,
        media_types,
    }))
}

fn matched_tags_and_route(
    rules: &[CompiledRule],
    facts: &TweetFacts,
) -> (Vec<String>, Option<TelegramRouteTarget>) {
    let media: Vec<&str> = facts.media_types.iter().map(String::as_str).collect();
    let input = TagInput {
        username: facts.username.as_deref(),
        text: &facts.text,
        tweet_type: &facts.tweet_type,
        media_types: &media,
    };
    let mut tags: Vec<String> = Vec::new();
    let mut best_route: Option<(u8, i64, TelegramRouteTarget)> = None;
    for rule in rules.iter().filter(|rule| rule.matches(&input)) {
        if !tags.contains(&rule.tag) {
            tags.push(rule.tag.clone());
        }
        if rule.target_chat_id.is_some() || rule.message_thread_id.is_some() {
            let specificity = route_specificity(&rule.kind);
            let replaces = match &best_route {
                None => true,
                Some((best_spec, best_id, _)) => {
                    specificity > *best_spec || (specificity == *best_spec && rule.id < *best_id)
                }
            };
            if replaces {
                best_route = Some((
                    specificity,
                    rule.id,
                    TelegramRouteTarget {
                        target_chat_id: rule.target_chat_id.clone(),
                        message_thread_id: rule.message_thread_id,
                        rule_id: rule.id,
                    },
                ));
            }
        }
    }
    (tags, best_route.map(|(_, _, target)| target))
}

fn matched_tags(rules: &[CompiledRule], facts: &TweetFacts) -> Vec<String> {
    matched_tags_and_route(rules, facts).0
}

fn attach_named_tag(
    connection: &Connection,
    tweet_row_id: i64,
    tag: &str,
    now: &str,
) -> Result<bool, StorageError> {
    connection.execute(
        "INSERT INTO tags (name, created_at) VALUES (?1, ?2) ON CONFLICT(name) DO NOTHING",
        params![tag, now],
    )?;
    let tag_id: i64 =
        connection.query_row("SELECT id FROM tags WHERE name = ?1", [tag], |row| {
            row.get(0)
        })?;
    let changed = connection.execute(
        "INSERT INTO tweet_tags (tweet_id, tag_id) VALUES (?1, ?2) ON CONFLICT(tweet_id, tag_id) DO NOTHING",
        params![tweet_row_id, tag_id],
    )?;
    Ok(changed > 0)
}

/// Apply every enabled rule to one archived tweet. Idempotent.
pub(crate) fn apply_auto_tags_on(
    connection: &Connection,
    tweet_row_id: i64,
    now: &str,
) -> Result<Vec<String>, StorageError> {
    let rules = compile_enabled(connection)?;
    if rules.is_empty() {
        return Ok(Vec::new());
    }
    let Some(facts) = load_facts(connection, tweet_row_id)? else {
        return Ok(Vec::new());
    };
    let tags = matched_tags(&rules, &facts);
    for tag in &tags {
        attach_named_tag(connection, tweet_row_id, tag, now)?;
    }
    Ok(tags)
}

fn archived_tweet_row_ids(connection: &Connection) -> Result<Vec<i64>, StorageError> {
    let mut statement = connection
        .prepare("SELECT id FROM tweets WHERE archived_at IS NOT NULL ORDER BY id ASC")?;
    statement
        .query_map([], |row| row.get::<_, i64>(0))?
        .collect::<Result<Vec<_>, _>>()
        .map_err(StorageError::from)
}

impl Database {
    pub fn add_auto_tag_rule(
        &self,
        kind: &str,
        pattern: &str,
        tag: &str,
        now: &str,
    ) -> Result<AutoTagRule, StorageError> {
        self.add_auto_tag_rule_with_route(kind, pattern, tag, None, None, now)
    }

    pub fn add_auto_tag_rule_with_route(
        &self,
        kind: &str,
        pattern: &str,
        tag: &str,
        target_chat_id: Option<&str>,
        message_thread_id: Option<i64>,
        now: &str,
    ) -> Result<AutoTagRule, StorageError> {
        let kind = kind.trim();
        let pattern = normalize_rule(kind, pattern)?;
        let tag = validate_tag_name(tag)?;
        let target_chat_id = normalize_target_chat_id(target_chat_id)?;
        let message_thread_id = validate_message_thread_id(message_thread_id)?;
        let inserted = self.connection.execute(
            "INSERT INTO auto_tag_rules (kind, pattern, tag, enabled, created_at, target_chat_id, message_thread_id) VALUES (?1, ?2, ?3, 1, ?4, ?5, ?6) ON CONFLICT(kind, pattern, tag) DO NOTHING",
            params![kind, pattern, tag, now, target_chat_id, message_thread_id],
        )?;
        if inserted == 0 {
            return Err(StorageError::InvalidMetadata(
                "auto-tag rule already exists".into(),
            ));
        }
        let id = self.connection.last_insert_rowid();
        load_rules(&self.connection)?
            .into_iter()
            .find(|rule| rule.id == id)
            .ok_or_else(|| StorageError::InvalidState("auto-tag rule vanished".into()))
    }

    pub fn list_auto_tag_rules(&self) -> Result<Vec<AutoTagRule>, StorageError> {
        load_rules(&self.connection)
    }

    pub fn set_auto_tag_rule_enabled(&self, id: i64, enabled: bool) -> Result<bool, StorageError> {
        Ok(self.connection.execute(
            "UPDATE auto_tag_rules SET enabled = ?1 WHERE id = ?2",
            params![i64::from(enabled), id],
        )? > 0)
    }

    pub fn delete_auto_tag_rule(&self, id: i64) -> Result<bool, StorageError> {
        Ok(self
            .connection
            .execute("DELETE FROM auto_tag_rules WHERE id = ?1", [id])?
            > 0)
    }

    /// Count archived tweets a candidate rule would match (read-only dry run).
    pub fn count_auto_tag_rule_matches(
        &self,
        kind: &str,
        pattern: &str,
    ) -> Result<u64, StorageError> {
        let kind = kind.trim();
        let pattern = normalize_rule(kind, pattern)?;
        let rule = compile(0, kind, &pattern, "preview", None, None)
            .ok_or_else(|| StorageError::InvalidMetadata("rule cannot be compiled".into()))?;
        let rules = [rule];
        let mut count = 0_u64;
        for row_id in archived_tweet_row_ids(&self.connection)? {
            if let Some(facts) = load_facts(&self.connection, row_id)?
                && !matched_tags(&rules, &facts).is_empty()
            {
                count += 1;
            }
        }
        Ok(count)
    }

    /// Re-run all enabled rules against every archived tweet.
    pub fn reapply_auto_tag_rules(&self, now: &str) -> Result<AutoTagApplyReport, StorageError> {
        let rules = compile_enabled(&self.connection)?;
        let mut report = AutoTagApplyReport::default();
        let transaction = self.connection.unchecked_transaction()?;
        for row_id in archived_tweet_row_ids(&transaction)? {
            report.scanned += 1;
            if rules.is_empty() {
                continue;
            }
            let Some(facts) = load_facts(&transaction, row_id)? else {
                continue;
            };
            let tags = matched_tags(&rules, &facts);
            if !tags.is_empty() {
                report.matched += 1;
            }
            for tag in &tags {
                if attach_named_tag(&transaction, row_id, tag, now)? {
                    report.attached += 1;
                }
            }
        }
        transaction.commit()?;
        Ok(report)
    }

    /// Attach a tag to an archived tweet addressed by its external `tweet_id`.
    pub fn add_tweet_tag_by_id(
        &self,
        tweet_id: &str,
        tag: &str,
        now: &str,
    ) -> Result<bool, StorageError> {
        let tag = validate_tag_name(tag)?;
        let row_id: Option<i64> = self
            .connection
            .query_row(
                "SELECT id FROM tweets WHERE tweet_id = ?1 AND archived_at IS NOT NULL",
                [tweet_id.trim()],
                |row| row.get(0),
            )
            .optional()?;
        let Some(row_id) = row_id else {
            return Err(StorageError::InvalidState(
                "archived tweet not found".into(),
            ));
        };
        attach_named_tag(&self.connection, row_id, &tag, now)
    }

    /// Detach a tag from a tweet; unused tags are kept so rules can reuse them.
    pub fn remove_tweet_tag_by_id(&self, tweet_id: &str, tag: &str) -> Result<bool, StorageError> {
        Ok(self.connection.execute(
            "DELETE FROM tweet_tags WHERE tweet_id = (SELECT id FROM tweets WHERE tweet_id = ?1) AND tag_id = (SELECT id FROM tags WHERE name = ?2)",
            params![tweet_id.trim(), tag.trim()],
        )? > 0)
    }

    /// Tags used by archived tweets with usage counts, most used first.
    pub fn list_tag_counts(&self) -> Result<Vec<TagCount>, StorageError> {
        let mut statement = self.connection.prepare(
            "SELECT tg.name, COUNT(*) AS uses
             FROM tags tg
             JOIN tweet_tags tt ON tt.tag_id = tg.id
             JOIN tweets t ON t.id = tt.tweet_id AND t.archived_at IS NOT NULL
             GROUP BY tg.id
             ORDER BY uses DESC, tg.name ASC",
        )?;
        let rows = statement.query_map([], |row| {
            Ok(TagCount {
                name: row.get(0)?,
                count: row.get::<_, i64>(1)?.max(0) as u64,
            })
        })?;
        rows.collect::<Result<Vec<_>, _>>()
            .map_err(StorageError::from)
    }

    /// Best-effort auto-tagging after an archive commit; never fails the commit.
    pub(crate) fn auto_tag_after_commit(&self, tweet_row_id: i64, now: &str) {
        let _ = apply_auto_tags_on(&self.connection, tweet_row_id, now);
    }

    /// Resolve all effective tags for an archive send intent by combining any
    /// already-attached `tweet_tags` with enabled `auto_tag_rules` evaluated
    /// against `metadata`. Preserves order and deduplicates.
    pub fn resolve_tags_for_archive_metadata(
        &self,
        tweet_row_id: i64,
        metadata: &xarchive_core::ArchiveMetadata,
    ) -> Result<Vec<String>, StorageError> {
        Ok(self
            .resolve_tags_and_route_for_archive_metadata(tweet_row_id, metadata)?
            .0)
    }

    /// Resolve effective tags and the winning Telegram routing target from
    /// enabled `auto_tag_rules` evaluated against `metadata`.
    ///
    /// Tags are the deduplicated union of attached and matched rules. Routing
    /// selects only matched enabled rules that specify `target_chat_id` or
    /// `message_thread_id`, preferring `username > text_regex > text_contains >
    /// media_type`, breaking ties by `id ASC`.
    pub fn resolve_tags_and_route_for_archive_metadata(
        &self,
        tweet_row_id: i64,
        metadata: &xarchive_core::ArchiveMetadata,
    ) -> Result<(Vec<String>, Option<TelegramRouteTarget>), StorageError> {
        let mut tags = self.list_tweet_tags(tweet_row_id).unwrap_or_default();
        let rules = compile_enabled(&self.connection)?;
        let mut route = None;
        if !rules.is_empty() {
            let facts = TweetFacts {
                username: metadata.author.username.clone(),
                text: metadata.text.clone(),
                tweet_type: metadata.tweet_type.clone(),
                media_types: metadata
                    .media
                    .iter()
                    .map(|item| normalize_media_type(&item.media_type))
                    .collect(),
            };
            let (matched, winning_route) = matched_tags_and_route(&rules, &facts);
            for tag in matched {
                if !tags.iter().any(|existing| existing == &tag) {
                    tags.push(tag);
                }
            }
            route = winning_route;
        }
        Ok((tags, route))
    }

    /// List active caption-carrying Telegram deliveries for `chat_id` that can
    /// be updated in-place via `editMessageCaption` / `editMessageText`.
    pub fn list_telegram_caption_sync_targets(
        &self,
        chat_id: &str,
        username_filter: Option<&str>,
        only_with_tags: bool,
    ) -> Result<Vec<TelegramCaptionSyncTarget>, StorageError> {
        let normalized_filter = username_filter
            .map(|value| value.trim().trim_start_matches('@').to_ascii_lowercase())
            .filter(|value| !value.is_empty());
        let mut statement = self.connection.prepare(
            "SELECT
                 d.id,
                 t.id,
                 t.tweet_id,
                 t.canonical_url,
                 (SELECT username FROM user_names WHERE user_id = t.user_id ORDER BY id DESC LIMIT 1),
                 (SELECT display_name FROM user_names WHERE user_id = t.user_id ORDER BY id DESC LIMIT 1),
                 t.created_at,
                 t.merged_metadata_json,
                 t.text,
                 d.chat_id,
                 d.message_id,
                 d.upload_mode,
                 d.caption_template_ver
             FROM tg_deliveries d
             JOIN tweets t ON t.tweet_id = d.tweet_id
             WHERE d.chat_id = ?1
               AND d.delivery_state = 'active'
               AND d.is_caption_carrier = 1
               AND t.archived_at IS NOT NULL
             ORDER BY d.message_id ASC",
        )?;
        let raw_rows = statement
            .query_map([chat_id.trim()], |row| {
                let row_created_at: Option<String> = row.get(6)?;
                let merged_json: Option<String> = row.get(7)?;
                let created_at = merged_json
                    .as_deref()
                    .and_then(|raw| {
                        serde_json::from_str::<xarchive_core::ArchiveMetadata>(raw).ok()
                    })
                    .and_then(|meta| meta.created_at)
                    .filter(|value| !value.trim().is_empty())
                    .or(row_created_at);
                Ok(TelegramCaptionSyncTarget {
                    delivery_id: row.get(0)?,
                    tweet_row_id: row.get(1)?,
                    tweet_id: row.get(2)?,
                    url: row.get::<_, Option<String>>(3)?.unwrap_or_default(),
                    username: row.get(4)?,
                    display_name: row.get(5)?,
                    created_at,
                    text: row.get::<_, Option<String>>(8)?.unwrap_or_default(),
                    chat_id: row.get(9)?,
                    message_id: row.get(10)?,
                    upload_mode: row.get(11)?,
                    caption_template_ver: row.get(12)?,
                    tags: Vec::new(),
                })
            })?
            .collect::<Result<Vec<_>, _>>()?;

        let mut results = Vec::with_capacity(raw_rows.len());
        for mut item in raw_rows {
            if let Some(filter) = normalized_filter.as_deref() {
                let matches_user = item
                    .username
                    .as_deref()
                    .map(|u| {
                        u.trim()
                            .trim_start_matches('@')
                            .eq_ignore_ascii_case(filter)
                    })
                    .unwrap_or(false);
                if !matches_user {
                    continue;
                }
            }
            item.tags = self.list_tweet_tags(item.tweet_row_id)?;
            if only_with_tags && item.tags.is_empty() {
                continue;
            }
            results.push(item);
        }
        Ok(results)
    }

    pub fn update_tg_delivery_caption_version(
        &self,
        delivery_id: i64,
        caption_template_ver: &str,
        verified_at: &str,
    ) -> Result<bool, StorageError> {
        Ok(self.connection.execute(
            "UPDATE tg_deliveries
             SET caption_template_ver = ?1, last_verified_at = ?2
             WHERE id = ?3",
            params![caption_template_ver, verified_at, delivery_id],
        )? > 0)
    }
}

#[cfg(test)]
mod ts_export_tests {
    use super::{
        AutoTagApplyReport, AutoTagRule, TagCount, TelegramCaptionSyncTarget, TelegramRouteTarget,
    };
    use crate::{
        ArchivedLibraryCard, ArchivedLibraryDetail, ArchivedLibraryFilter,
        ArchivedLibraryMediaItem, ArchivedLibraryPage, ArchivedQuotedRef, ArchivedTweetContext,
        AuthorStorageStat, JobDownloadMetrics, JobMetrics, JobSummary, KnownBatchAccount,
        LibraryStorageStats, MigrationImportReport, MigrationSnapshotSummary, PagedJobs,
        TelegramLibraryFilter,
    };
    use ts_rs::{Config, TS};

    #[test]
    #[ignore = "run explicitly via desktop/scripts/generate-ts-types.mjs"]
    fn export_ts_types() {
        let cfg = Config::from_env();
        AutoTagRule::export_all(&cfg).expect("export AutoTagRule");
        TelegramRouteTarget::export_all(&cfg).expect("export TelegramRouteTarget");
        AutoTagApplyReport::export_all(&cfg).expect("export AutoTagApplyReport");
        TagCount::export_all(&cfg).expect("export TagCount");
        TelegramCaptionSyncTarget::export_all(&cfg).expect("export TelegramCaptionSyncTarget");
        JobSummary::export_all(&cfg).expect("export JobSummary");
        JobMetrics::export_all(&cfg).expect("export JobMetrics");
        JobDownloadMetrics::export_all(&cfg).expect("export JobDownloadMetrics");
        PagedJobs::export_all(&cfg).expect("export PagedJobs");
        MigrationSnapshotSummary::export_all(&cfg).expect("export MigrationSnapshotSummary");
        MigrationImportReport::export_all(&cfg).expect("export MigrationImportReport");
        TelegramLibraryFilter::export_all(&cfg).expect("export TelegramLibraryFilter");
        ArchivedLibraryFilter::export_all(&cfg).expect("export ArchivedLibraryFilter");
        ArchivedLibraryCard::export_all(&cfg).expect("export ArchivedLibraryCard");
        ArchivedLibraryMediaItem::export_all(&cfg).expect("export ArchivedLibraryMediaItem");
        ArchivedLibraryDetail::export_all(&cfg).expect("export ArchivedLibraryDetail");
        ArchivedLibraryPage::export_all(&cfg).expect("export ArchivedLibraryPage");
        ArchivedQuotedRef::export_all(&cfg).expect("export ArchivedQuotedRef");
        ArchivedTweetContext::export_all(&cfg).expect("export ArchivedTweetContext");
        KnownBatchAccount::export_all(&cfg).expect("export KnownBatchAccount");
        AuthorStorageStat::export_all(&cfg).expect("export AuthorStorageStat");
        LibraryStorageStats::export_all(&cfg).expect("export LibraryStorageStats");
    }
}
