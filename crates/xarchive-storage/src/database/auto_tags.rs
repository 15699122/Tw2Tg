//! Persistent auto-tag rules and manual tag editing for the archive library.

use regex::RegexBuilder;
use rusqlite::{Connection, OptionalExtension, params};
use serde::{Deserialize, Serialize};
use xarchive_core::{TagInput, TagRule};

use crate::{Database, StorageError};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct AutoTagRule {
    pub id: i64,
    pub kind: String,
    pub pattern: String,
    pub tag: String,
    pub enabled: bool,
    pub created_at: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct AutoTagApplyReport {
    pub scanned: u64,
    pub matched: u64,
    pub attached: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct TagCount {
    pub name: String,
    pub count: u64,
}

enum Matcher {
    Core(TagRule),
    Regex(regex::Regex),
}

struct CompiledRule {
    tag: String,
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

fn compile(kind: &str, pattern: &str, tag: &str) -> Option<CompiledRule> {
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
        tag: tag.to_owned(),
        matcher,
    })
}

fn load_rules(connection: &Connection) -> Result<Vec<AutoTagRule>, StorageError> {
    let mut statement = connection.prepare(
        "SELECT id, kind, pattern, tag, enabled, created_at FROM auto_tag_rules ORDER BY id ASC",
    )?;
    let rows = statement.query_map([], |row| {
        Ok(AutoTagRule {
            id: row.get(0)?,
            kind: row.get(1)?,
            pattern: row.get(2)?,
            tag: row.get(3)?,
            enabled: row.get::<_, i64>(4)? != 0,
            created_at: row.get(5)?,
        })
    })?;
    rows.collect::<Result<Vec<_>, _>>()
        .map_err(StorageError::from)
}

fn compile_enabled(connection: &Connection) -> Result<Vec<CompiledRule>, StorageError> {
    Ok(load_rules(connection)?
        .iter()
        .filter(|rule| rule.enabled)
        .filter_map(|rule| compile(&rule.kind, &rule.pattern, &rule.tag))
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

fn matched_tags(rules: &[CompiledRule], facts: &TweetFacts) -> Vec<String> {
    let media: Vec<&str> = facts.media_types.iter().map(String::as_str).collect();
    let input = TagInput {
        username: facts.username.as_deref(),
        text: &facts.text,
        tweet_type: &facts.tweet_type,
        media_types: &media,
    };
    let mut tags: Vec<String> = Vec::new();
    for rule in rules.iter().filter(|rule| rule.matches(&input)) {
        if !tags.contains(&rule.tag) {
            tags.push(rule.tag.clone());
        }
    }
    tags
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
        let kind = kind.trim();
        let pattern = normalize_rule(kind, pattern)?;
        let tag = validate_tag_name(tag)?;
        let inserted = self.connection.execute(
            "INSERT INTO auto_tag_rules (kind, pattern, tag, enabled, created_at) VALUES (?1, ?2, ?3, 1, ?4) ON CONFLICT(kind, pattern, tag) DO NOTHING",
            params![kind, pattern, tag, now],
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
        let rule = compile(kind, &pattern, "preview")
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
}
