use xarchive_storage::{Database, FileStore};

use super::execution::SidecarArchiveResult;

/// Persist the browser-supplied author link for an archived tweet.
///
/// Browser payloads do not carry a stable numeric X user id, so the tweet id is
/// used as the directory anchor. When no username is present there is no
/// durable user row to link, and `Ok(None)` preserves the existing nullable
/// `tweets.user_id` behavior. Once Sidecar extraction returns a stable
/// `user_id`, `ArchiveService::refresh_author_profile` merges this temporary
/// `browser-<tweet_id>` placeholder into the stable identity (P1-C).
pub(crate) fn upsert_browser_user(
    database: &mut Database,
    tweet_row_id: i64,
    tweet: &xarchive_protocol::BrowserTweet,
    now: &str,
) -> Result<Option<i64>, xarchive_storage::StorageError> {
    let username = tweet
        .username
        .as_deref()
        .filter(|value| !value.trim().is_empty());
    let Some(username) = username else {
        return Ok(None);
    };
    let user_row_id = database.upsert_user(
        &format!("browser-{}", tweet.tweet_id),
        Some(username),
        tweet.display_name.as_deref(),
        now,
    )?;
    database.set_tweet_user(tweet_row_id, user_row_id)?;
    Ok(Some(user_row_id))
}

#[allow(clippy::too_many_arguments, dead_code)]
pub(crate) fn capture_completed_intent(
    database: &Database,
    files: &FileStore,
    job_id: &str,
    tweet_row_id: i64,
    tweet_id: &str,
    result: &SidecarArchiveResult,
    directory: &std::path::Path,
    now: &str,
    config: &crate::config::TelegramConfig,
) -> Option<xarchive_storage::TelegramArchiveIntentRecord> {
    if !crate::telegram_send::auto_send_enabled(config) {
        return None;
    }
    let (_, bot, _) = database.active_telegram_credential_generation().ok()??;
    let metadata = xarchive_storage::build_archive_metadata(
        tweet_id,
        &result.metadata,
        &result.files,
        &files.staging_dir(job_id).ok()?,
        now,
    )
    .ok()?;
    let (resolved_tags, resolved_route) = database
        .resolve_tags_and_route_for_archive_metadata(tweet_row_id, &metadata)
        .unwrap_or_default();
    crate::telegram_send::ArchiveSendIntent::from_archive_metadata_with_tags_and_route(
        tweet_row_id,
        directory.to_str()?.to_owned(),
        &metadata,
        &resolved_tags,
        resolved_route.as_ref(),
        config,
        &bot,
    )
    .ok()?
    .to_journal_record(job_id, now)
    .ok()
}

pub(super) fn sample_completion_config(
    path: Option<&std::path::Path>,
    fallback: &crate::config::TelegramConfig,
) -> crate::config::TelegramConfig {
    match path {
        None => fallback.clone(),
        Some(path) => std::fs::read_to_string(path)
            .ok()
            .and_then(|raw| serde_yaml::from_str::<crate::config::AppConfig>(&raw).ok())
            .filter(|config| config.telegram.validate().is_ok())
            .map(|config| config.telegram)
            .unwrap_or_default(),
    }
}

/// Merge browser-DOM relationship data into the Sidecar metadata payload.
///
/// gallery-dl's info.json rarely carries structured reply/quote references,
/// while the Browser extension extracts them directly from the DOM. The
/// browser-supplied data only fills gaps in the Sidecar payload and never
/// overwrites metadata the Sidecar already provided. A Sidecar `tweet_type`
/// of `post` is upgraded to the browser-observed `reply`/`quote` because the
/// DOM social context is the more reliable signal for the tweet kind.
pub(crate) fn merge_browser_relationships(
    metadata: &mut serde_json::Value,
    tweet: &xarchive_protocol::BrowserTweet,
) {
    let Some(object) = metadata.as_object_mut() else {
        return;
    };
    if let Some(reply_to) = tweet
        .reply_to
        .as_deref()
        .filter(|value| !value.trim().is_empty())
    {
        let missing = match object.get("reply_to") {
            None | Some(serde_json::Value::Null) => true,
            Some(serde_json::Value::String(value)) => value.trim().is_empty(),
            _ => false,
        };
        if missing {
            object.insert(
                "reply_to".to_owned(),
                serde_json::Value::String(reply_to.to_owned()),
            );
        }
    }
    if let Some(quoted) = &tweet.quoted_tweet {
        let missing = !matches!(
            object.get("quoted_tweet"),
            Some(serde_json::Value::Object(_))
        );
        if missing {
            object.insert(
                "quoted_tweet".to_owned(),
                serde_json::json!({
                    "tweet_id": quoted.tweet_id,
                    "url": quoted.url,
                    "username": quoted.username,
                    "display_name": quoted.display_name,
                    "text": quoted.text,
                    "created_at": quoted.created_at,
                    "tweet_type": quoted.tweet_type,
                }),
            );
        }
    }
    if object.get("tweet_type").and_then(serde_json::Value::as_str) == Some("post")
        && tweet.tweet_type != "post"
    {
        object.insert(
            "tweet_type".to_owned(),
            serde_json::Value::String(tweet.tweet_type.clone()),
        );
    }
}
