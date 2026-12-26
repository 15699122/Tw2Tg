use xarchive_protocol::{BrowserArchiveStatus, BrowserResponse, BrowserTweet, PROTOCOL_VERSION};

use super::{BrowserTransportAdapter, error_response, now_iso};
use crate::executor::{ArchiveJobSubmissionAdapter, ExecutorError, JobPersistence};

impl BrowserTransportAdapter {
    pub(super) fn handle_archive_request<P: JobPersistence>(
        &self,
        persistence: &mut P,
        request_id: String,
        tweet: BrowserTweet,
    ) -> BrowserResponse {
        let extra_tags = tweet.tags.clone();
        let archive_request = crate::ArchiveTweetRequest {
            tweet,
            browser: None,
            profile: None,
        };

        let (output_settings, downloader_settings, metadata_output) = match &self.database_path {
            Some(database_path) => {
                let db = match xarchive_storage::Database::open(database_path) {
                    Ok(db) => db,
                    Err(error) => {
                        let message = if self.uses_default_output_settings {
                            error.to_string()
                        } else {
                            "downloader settings unavailable".into()
                        };
                        return error_response(&request_id, &ExecutorError::Persistence(message));
                    }
                };

                let output_settings = if self.uses_default_output_settings {
                    let value = match db.get_setting("download.output_settings") {
                        Ok(value) => value,
                        Err(error) => {
                            return error_response(
                                &request_id,
                                &ExecutorError::Persistence(error.to_string()),
                            );
                        }
                    };
                    match value {
                        Some(value) => match serde_json::from_str(&value) {
                            Ok(settings) => settings,
                            Err(error) => {
                                return error_response(
                                    &request_id,
                                    &ExecutorError::Persistence(format!(
                                        "invalid persisted output settings: {error}"
                                    )),
                                );
                            }
                        },
                        None => self.output_settings.clone(),
                    }
                } else {
                    self.output_settings.clone()
                };

                let downloader_settings = match db.get_setting("download.downloader_arguments") {
                    Ok(Some(raw)) => match serde_json::from_str::<serde_json::Value>(&raw) {
                        Ok(value) => value,
                        Err(_) => {
                            return error_response(
                                &request_id,
                                &ExecutorError::Persistence(
                                    "invalid persisted downloader settings".into(),
                                ),
                            );
                        }
                    },
                    Ok(None) => serde_json::json!({"gallery_dl_json":"[]","aria2_json":"[]"}),
                    Err(_) => {
                        return error_response(
                            &request_id,
                            &ExecutorError::Persistence("downloader settings unavailable".into()),
                        );
                    }
                };

                let metadata_output = if self.uses_default_output_settings {
                    match crate::executor::MetadataOutputSettings::read(&db) {
                        Ok(settings) => settings,
                        Err(error) => {
                            return error_response(&request_id, &ExecutorError::Persistence(error));
                        }
                    }
                } else {
                    None
                };

                drop(db);
                (output_settings, downloader_settings, metadata_output)
            }
            None => (
                self.output_settings.clone(),
                serde_json::json!({"gallery_dl_json":"[]","aria2_json":"[]"}),
                None,
            ),
        };

        let settings: crate::commands::settings::DownloaderSettingsForTransport =
            match serde_json::from_value(downloader_settings) {
                Ok(settings) => settings,
                Err(_) => {
                    return error_response(
                        &request_id,
                        &ExecutorError::Persistence("invalid persisted downloader settings".into()),
                    );
                }
            };
        let argument_snapshot =
            match crate::commands::settings::validate_transport_downloader_settings(
                settings,
                self.use_aria2,
                self.tool_compatibility.clone(),
            ) {
                Ok(snapshot) => snapshot,
                Err(_) => {
                    return error_response(
                        &request_id,
                        &ExecutorError::Persistence(
                            "persisted downloader settings rejected by policy".into(),
                        ),
                    );
                }
            };
        let prepared = if let Some(settings) = metadata_output {
            ArchiveJobSubmissionAdapter.prepare_with_metadata_settings(
                &archive_request,
                &now_iso(),
                settings,
                argument_snapshot,
            )
        } else {
            ArchiveJobSubmissionAdapter.prepare_with_downloader_settings(
                &archive_request,
                &now_iso(),
                output_settings,
                argument_snapshot,
            )
        };
        match prepared {
            Ok(mut job) => {
                job.request_id = request_id.clone();
                let result = match &self.database_path {
                    Some(database_path) => self.service.submit_and_schedule_persisted(
                        persistence,
                        job,
                        database_path.clone(),
                    ),
                    None => self.service.submit_persisted(persistence, job),
                };
                match result {
                    Ok(result) => {
                        if !extra_tags.is_empty()
                            && let Some(database_path) = &self.database_path
                            && let Ok(db) = xarchive_storage::Database::open(database_path)
                            && let Ok(tweet_row_id) = db.tweet_row_id(&result.job.tweet_id)
                        {
                            let now = now_iso();
                            for raw_tag in &extra_tags {
                                let trimmed = raw_tag.trim();
                                if !trimmed.is_empty()
                                    && let Ok(tag_id) = db.upsert_tag(trimmed, &now)
                                {
                                    let _ = db.attach_tag(tweet_row_id, tag_id);
                                }
                            }
                        }
                        BrowserResponse::ArchiveStatus {
                            protocol_version: PROTOCOL_VERSION,
                            request_id: request_id.clone(),
                            tweet_id: result.job.tweet_id.clone(),
                            job_id: Some(result.job.job_id.clone()),
                            state: result.job.state.as_str().to_owned(),
                            progress: None,
                        }
                    }
                    Err(error) => error_response(&request_id, &error),
                }
            }
            Err(error) => error_response(&request_id, &error),
        }
    }

    pub(super) fn handle_query_status<P: JobPersistence>(
        &self,
        persistence: &mut P,
        request_id: String,
        tweet_ids: Vec<String>,
    ) -> BrowserResponse {
        let mut statuses = Vec::with_capacity(tweet_ids.len());

        for tweet_id in tweet_ids {
            let snapshot = match persistence.snapshot_for_tweet(&tweet_id) {
                Ok(Some(snapshot)) => Some(snapshot),
                Ok(None) => None,
                Err(_) => {
                    return BrowserResponse::Error {
                        protocol_version: PROTOCOL_VERSION,
                        request_id: Some(request_id.clone()),
                        error_code: "PERSISTENCE_ERROR".to_owned(),
                        error_message: format!("failed to read job for tweet {tweet_id}"),
                        retryable: true,
                    };
                }
            };

            statuses.push(match snapshot {
                Some(snapshot) => BrowserArchiveStatus {
                    tweet_id: snapshot.tweet_id,
                    job_id: Some(snapshot.job_id),
                    state: snapshot.state.as_str().to_owned(),
                    progress: None,
                },
                None => {
                    let archived = match persistence.is_tweet_archived(&tweet_id) {
                        Ok(archived) => archived,
                        Err(_) => {
                            return BrowserResponse::Error {
                                protocol_version: PROTOCOL_VERSION,
                                request_id: Some(request_id.clone()),
                                error_code: "PERSISTENCE_ERROR".to_owned(),
                                error_message: format!(
                                    "failed to read archive state for tweet {tweet_id}"
                                ),
                                retryable: true,
                            };
                        }
                    };
                    BrowserArchiveStatus {
                        tweet_id,
                        job_id: None,
                        state: if archived {
                            "COMPLETE".to_owned()
                        } else {
                            "NOT_ARCHIVED".to_owned()
                        },
                        progress: None,
                    }
                }
            });
        }

        BrowserResponse::ArchiveStatusBatch {
            protocol_version: PROTOCOL_VERSION,
            request_id,
            statuses,
        }
    }

    pub(super) fn handle_query_account_summary(
        &self,
        request_id: String,
        username: String,
    ) -> BrowserResponse {
        let normalized = username.trim().trim_start_matches('@').to_owned();
        let Some(database_path) = &self.database_path else {
            return BrowserResponse::AccountSummary {
                protocol_version: PROTOCOL_VERSION,
                request_id,
                username: normalized,
                last_archived_at: None,
                archived_count: 0,
            };
        };
        let db = match xarchive_storage::Database::open(database_path) {
            Ok(db) => db,
            Err(error) => {
                return error_response(&request_id, &ExecutorError::Persistence(error.to_string()));
            }
        };
        let last_archived_at = match db.account_last_archived_at(&normalized) {
            Ok(ts) => ts,
            Err(error) => {
                return error_response(&request_id, &ExecutorError::Persistence(error.to_string()));
            }
        };
        let archived_count = match db.account_archived_count(&normalized) {
            Ok(count) => count,
            Err(error) => {
                return error_response(&request_id, &ExecutorError::Persistence(error.to_string()));
            }
        };
        BrowserResponse::AccountSummary {
            protocol_version: PROTOCOL_VERSION,
            request_id,
            username: normalized,
            last_archived_at,
            archived_count,
        }
    }

    pub(super) fn handle_list_common_tags(
        &self,
        request_id: String,
        limit: Option<u32>,
    ) -> BrowserResponse {
        let Some(database_path) = &self.database_path else {
            return BrowserResponse::CommonTags {
                protocol_version: PROTOCOL_VERSION,
                request_id,
                tags: Vec::new(),
            };
        };
        let db = match xarchive_storage::Database::open(database_path) {
            Ok(db) => db,
            Err(error) => {
                return error_response(&request_id, &ExecutorError::Persistence(error.to_string()));
            }
        };
        let limit = limit.unwrap_or(20).clamp(1, 200) as usize;
        match db.list_common_tags(limit) {
            Ok(tags) => BrowserResponse::CommonTags {
                protocol_version: PROTOCOL_VERSION,
                request_id,
                tags,
            },
            Err(error) => {
                error_response(&request_id, &ExecutorError::Persistence(error.to_string()))
            }
        }
    }
}
