//! Tag management commands: manual library tags and persistent auto-tag rules.

use std::sync::Mutex;

use serde::Serialize;
use tauri::State;
use xarchive_storage::{AutoTagApplyReport, AutoTagRule, TagCount};

use crate::RuntimeState;
use crate::clock::now_iso;

use super::open_batch_database;

const MAX_BATCH_TWEETS: usize = 500;

fn database(state: &State<'_, Mutex<RuntimeState>>) -> Result<xarchive_storage::Database, String> {
    let guard = state
        .lock()
        .map_err(|_| "runtime state lock poisoned".to_owned())?;
    open_batch_database(&guard)
}

#[derive(Debug, Clone, Serialize)]
pub(crate) struct TagChangeReport {
    pub changed: u64,
    pub skipped: u64,
}

#[tauri::command]
pub(crate) fn list_library_tags(
    state: State<'_, Mutex<RuntimeState>>,
) -> Result<Vec<TagCount>, String> {
    database(&state)?
        .list_tag_counts()
        .map_err(|error| error.to_string())
}

#[tauri::command]
pub(crate) fn add_library_tags(
    tweet_ids: Vec<String>,
    tags: Vec<String>,
    state: State<'_, Mutex<RuntimeState>>,
) -> Result<TagChangeReport, String> {
    if tweet_ids.len() > MAX_BATCH_TWEETS {
        return Err(format!("at most {MAX_BATCH_TWEETS} tweets per request"));
    }
    let db = database(&state)?;
    let now = now_iso();
    let (mut changed, mut skipped) = (0_u64, 0_u64);
    for tweet_id in &tweet_ids {
        for tag in &tags {
            match db.add_tweet_tag_by_id(tweet_id, tag, &now) {
                Ok(true) => changed += 1,
                Ok(false) | Err(_) => skipped += 1,
            }
        }
    }
    Ok(TagChangeReport { changed, skipped })
}

#[tauri::command]
pub(crate) fn remove_library_tag(
    tweet_ids: Vec<String>,
    tag: String,
    state: State<'_, Mutex<RuntimeState>>,
) -> Result<TagChangeReport, String> {
    if tweet_ids.len() > MAX_BATCH_TWEETS {
        return Err(format!("at most {MAX_BATCH_TWEETS} tweets per request"));
    }
    let db = database(&state)?;
    let (mut changed, mut skipped) = (0_u64, 0_u64);
    for tweet_id in &tweet_ids {
        match db.remove_tweet_tag_by_id(tweet_id, &tag) {
            Ok(true) => changed += 1,
            Ok(false) | Err(_) => skipped += 1,
        }
    }
    Ok(TagChangeReport { changed, skipped })
}

#[tauri::command]
pub(crate) fn list_auto_tag_rules(
    state: State<'_, Mutex<RuntimeState>>,
) -> Result<Vec<AutoTagRule>, String> {
    database(&state)?
        .list_auto_tag_rules()
        .map_err(|error| error.to_string())
}

#[tauri::command]
pub(crate) fn add_auto_tag_rule(
    kind: String,
    pattern: String,
    tag: String,
    target_chat_id: Option<String>,
    message_thread_id: Option<i64>,
    state: State<'_, Mutex<RuntimeState>>,
) -> Result<AutoTagRule, String> {
    let rule = database(&state)?
        .add_auto_tag_rule_with_route(
            &kind,
            &pattern,
            &tag,
            target_chat_id.as_deref(),
            message_thread_id,
            &now_iso(),
        )
        .map_err(|error| error.to_string())?;
    if let Ok(mut guard) = state.lock() {
        crate::commands::migration::maybe_auto_save_migration_snapshot(&mut guard, false);
    }
    Ok(rule)
}

#[tauri::command]
pub(crate) fn set_auto_tag_rule_enabled(
    id: i64,
    enabled: bool,
    state: State<'_, Mutex<RuntimeState>>,
) -> Result<bool, String> {
    let changed = database(&state)?
        .set_auto_tag_rule_enabled(id, enabled)
        .map_err(|error| error.to_string())?;
    if changed && let Ok(mut guard) = state.lock() {
        crate::commands::migration::maybe_auto_save_migration_snapshot(&mut guard, false);
    }
    Ok(changed)
}

#[tauri::command]
pub(crate) fn delete_auto_tag_rule(
    id: i64,
    state: State<'_, Mutex<RuntimeState>>,
) -> Result<bool, String> {
    let deleted = database(&state)?
        .delete_auto_tag_rule(id)
        .map_err(|error| error.to_string())?;
    if deleted && let Ok(mut guard) = state.lock() {
        crate::commands::migration::maybe_auto_save_migration_snapshot(&mut guard, false);
    }
    Ok(deleted)
}

#[tauri::command]
pub(crate) fn preview_auto_tag_rule(
    kind: String,
    pattern: String,
    state: State<'_, Mutex<RuntimeState>>,
) -> Result<u64, String> {
    database(&state)?
        .count_auto_tag_rule_matches(&kind, &pattern)
        .map_err(|error| error.to_string())
}

#[tauri::command]
pub(crate) fn reapply_auto_tag_rules(
    state: State<'_, Mutex<RuntimeState>>,
) -> Result<AutoTagApplyReport, String> {
    database(&state)?
        .reapply_auto_tag_rules(&now_iso())
        .map_err(|error| error.to_string())
}
