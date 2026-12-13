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
        let archive_request = crate::ArchiveTweetRequest {
            tweet,
            browser: None,
            profile: None,
        };

        let output_settings = match (&self.database_path, self.uses_default_output_settings) {
            (Some(database_path), true) => {
                let value = match xarchive_storage::Database::open(database_path)
                    .and_then(|database| database.get_setting("download.output_settings"))
                {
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
            }
            _ => self.output_settings.clone(),
        };

        let downloader_settings = match &self.database_path {
            Some(path) => match xarchive_storage::Database::open(path)
                .and_then(|database| database.get_setting("download.downloader_arguments"))
            {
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
            },
            None => serde_json::json!({"gallery_dl_json":"[]","aria2_json":"[]"}),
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

        let metadata_output = match &self.database_path {
            Some(path) if self.uses_default_output_settings => {
                match xarchive_storage::Database::open(path)
                    .map_err(|e| e.to_string())
                    .and_then(|db| crate::executor::MetadataOutputSettings::read(&db))
                {
                    Ok(settings) => settings,
                    Err(error) => {
                        return error_response(&request_id, &ExecutorError::Persistence(error));
                    }
                }
            }
            _ => None,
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
                    Ok(result) => BrowserResponse::ArchiveStatus {
                        protocol_version: PROTOCOL_VERSION,
                        request_id: request_id.clone(),
                        tweet_id: result.job.tweet_id.clone(),
                        job_id: Some(result.job.job_id.clone()),
                        state: result.job.state.as_str().to_owned(),
                        progress: None,
                    },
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
                None => BrowserArchiveStatus {
                    tweet_id,
                    job_id: None,
                    state: "NOT_ARCHIVED".to_owned(),
                    progress: None,
                },
            });
        }

        BrowserResponse::ArchiveStatusBatch {
            protocol_version: PROTOCOL_VERSION,
            request_id,
            statuses,
        }
    }
}
