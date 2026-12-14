use rusqlite::{OptionalExtension, params};

use crate::*;

use xarchive_core::ArchiveMetadata;

impl Database {
    pub fn tweet_row_id(&self, tweet_id: &str) -> Result<i64, StorageError> {
        Ok(self.connection.query_row(
            "SELECT id FROM tweets WHERE tweet_id = ?1",
            [tweet_id],
            |row| row.get(0),
        )?)
    }

    /// The external Tweet id (`tweets.tweet_id`) for an internal row id.
    ///
    /// Telegram outbox rows keep the internal `tweets(id)` row id. Archive
    /// facts and completeness checks are keyed by the external Tweet id, so
    /// recovery must translate between the two explicitly instead of assuming
    /// the row id is a Tweet id.
    pub fn tweet_external_id(&self, tweet_row_id: i64) -> Result<Option<String>, StorageError> {
        Ok(self
            .connection
            .query_row(
                "SELECT tweet_id FROM tweets WHERE id = ?1",
                [tweet_row_id],
                |row| row.get(0),
            )
            .optional()?)
    }

    pub fn insert_tweet(
        &self,
        tweet_id: &str,
        canonical_url: &str,
        tweet_type: &str,
        text: &str,
        now: &str,
    ) -> Result<i64, StorageError> {
        self.insert_tweet_for_user(tweet_id, canonical_url, tweet_type, text, None, now)
    }

    pub fn insert_tweet_for_user(
        &self,
        tweet_id: &str,
        canonical_url: &str,
        tweet_type: &str,
        text: &str,
        user_row_id: Option<i64>,
        now: &str,
    ) -> Result<i64, StorageError> {
        self.connection.execute(
            "INSERT INTO tweets (tweet_id, canonical_url, tweet_type, text, user_id, created_at, updated_at)\n             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?6)\n             ON CONFLICT(tweet_id) DO UPDATE SET canonical_url = excluded.canonical_url, user_id = COALESCE(excluded.user_id, tweets.user_id), updated_at = excluded.updated_at",
            params![tweet_id, canonical_url, tweet_type, text, user_row_id, now],
        )?;
        Ok(self.connection.query_row(
            "SELECT id FROM tweets WHERE tweet_id = ?1",
            params![tweet_id],
            |row| row.get(0),
        )?)
    }

    /// Read back the canonical merged payload for one tweet id.
    /// Production import comparison still happens inside its transaction.
    pub fn merged_metadata_json(&self, tweet_id: &str) -> Result<Option<String>, StorageError> {
        Ok(self
            .connection
            .query_row(
                "SELECT merged_metadata_json FROM tweets WHERE tweet_id = ?1",
                [tweet_id],
                |row| row.get(0),
            )
            .optional()?)
    }

    pub fn set_tweet_user(&self, tweet_row_id: i64, user_row_id: i64) -> Result<(), StorageError> {
        self.connection.execute(
            "UPDATE tweets SET user_id = ?1, updated_at = updated_at WHERE id = ?2",
            params![user_row_id, tweet_row_id],
        )?;
        Ok(())
    }

    pub fn update_tweet_metadata(
        &self,
        tweet_row_id: i64,
        metadata: &ArchiveMetadata,
        archive_directory: &str,
    ) -> Result<(), StorageError> {
        let quoted_tweet_id = metadata
            .quoted_tweet
            .as_ref()
            .and_then(|quoted| xarchive_core::TweetId::new(quoted.tweet_id.clone()).ok())
            .map(|id| id.as_str().to_owned());
        let reply_to_tweet_id = metadata
            .reply_to
            .as_ref()
            .and_then(|reply_to| xarchive_core::TweetId::new(reply_to.clone()).ok())
            .map(|id| id.as_str().to_owned());
        self.connection.execute(
            "UPDATE tweets SET text = ?1, merged_metadata_json = ?2, archive_directory = ?3, archived_at = ?4, reply_to_tweet_id = ?5, quoted_tweet_id = ?6, updated_at = ?4 WHERE id = ?7",
            params![
                metadata.text,
                serde_json::to_string(metadata)?,
                archive_directory,
                metadata.archived_at,
                reply_to_tweet_id,
                quoted_tweet_id,
                tweet_row_id
            ],
        )?;
        self.auto_tag_after_commit(tweet_row_id, &metadata.archived_at);
        Ok(())
    }

    /// Restore only identity/path and media facts proven by an internal
    /// recovery manifest. Existing rich metadata is deliberately preserved.
    pub fn recover_archive_rows_from_manifest(
        &self,
        manifest: &crate::ArchiveRecoveryManifest,
        now: &str,
    ) -> Result<(), StorageError> {
        let transaction = self.connection.unchecked_transaction()?;
        Self::recover_archive_rows_from_manifest_in_transaction(&transaction, manifest, now)?;
        transaction.commit()?;
        Ok(())
    }

    pub(crate) fn recover_archive_rows_from_manifest_in_transaction(
        transaction: &rusqlite::Transaction<'_>,
        manifest: &crate::ArchiveRecoveryManifest,
        now: &str,
    ) -> Result<(), StorageError> {
        let external_id: String = transaction.query_row(
            "SELECT tweet_id FROM tweets WHERE id = ?1",
            [manifest.tweet_row_id],
            |row| row.get(0),
        )?;
        if external_id != manifest.tweet_id {
            return Err(StorageError::InvalidMetadata(
                "recovery Tweet identity mismatch".into(),
            ));
        }
        transaction.execute(
            "UPDATE tweets SET archive_directory = ?1, archived_at = COALESCE(archived_at, ?2), updated_at = ?2 WHERE id = ?3",
            rusqlite::params![manifest.archive_directory, now, manifest.tweet_row_id],
        )?;
        for fact in &manifest.media {
            transaction.execute(
                "INSERT INTO media (tweet_id, media_index, x_media_id, media_type, relative_path, mime_type, size_bytes, sha256, created_at, updated_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?9) ON CONFLICT(tweet_id, media_index) DO UPDATE SET relative_path = excluded.relative_path, mime_type = excluded.mime_type, size_bytes = excluded.size_bytes, sha256 = excluded.sha256, updated_at = excluded.updated_at WHERE media.x_media_id IS excluded.x_media_id AND media.media_type = excluded.media_type",
                rusqlite::params![manifest.tweet_row_id, fact.media_index, fact.media_id, fact.media_type, fact.relative_path, fact.mime_type, i64::try_from(fact.size_bytes).map_err(|_| StorageError::InvalidMetadata("media size exceeds i64".into()))?, fact.sha256, now],
            )?;
            let stored: (Option<String>, String, String, i64, String) = transaction.query_row(
                "SELECT x_media_id, media_type, relative_path, size_bytes, sha256 FROM media WHERE tweet_id = ?1 AND media_index = ?2",
                rusqlite::params![manifest.tweet_row_id, fact.media_index],
                |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?, row.get(4)?)),
            )?;
            if stored.0 != fact.media_id
                || stored.1 != fact.media_type
                || stored.2 != fact.relative_path
                || stored.3.max(0) as u64 != fact.size_bytes
                || stored.4 != fact.sha256
            {
                return Err(StorageError::InvalidMetadata(
                    "existing media row conflicts with recovery facts".into(),
                ));
            }
        }
        let current_state: String = transaction.query_row(
            "SELECT state FROM jobs WHERE id = ?1",
            [&manifest.job_id],
            |row| row.get(0),
        )?;
        let mut current = xarchive_core::JobState::parse(&current_state)
            .map_err(|_| StorageError::InvalidState(current_state.clone()))?;
        let recovery_path = match current {
            xarchive_core::JobState::Queued => vec![
                xarchive_core::JobState::Validating,
                xarchive_core::JobState::MetadataReady,
                xarchive_core::JobState::Downloading,
                xarchive_core::JobState::Downloaded,
            ],
            xarchive_core::JobState::Validating => vec![
                xarchive_core::JobState::MetadataReady,
                xarchive_core::JobState::Downloading,
                xarchive_core::JobState::Downloaded,
            ],
            xarchive_core::JobState::MetadataReady => vec![
                xarchive_core::JobState::Downloading,
                xarchive_core::JobState::Downloaded,
            ],
            xarchive_core::JobState::Downloading => vec![xarchive_core::JobState::Downloaded],
            xarchive_core::JobState::Downloaded => Vec::new(),
            _ => {
                return Err(StorageError::InvalidTransition(
                    xarchive_core::JobStateError {
                        from: current,
                        to: xarchive_core::JobState::Downloaded,
                    },
                ));
            }
        };
        for next in recovery_path {
            if !current.can_transition_to(next) {
                return Err(StorageError::InvalidTransition(
                    xarchive_core::JobStateError {
                        from: current,
                        to: next,
                    },
                ));
            }
            transaction.execute(
                "UPDATE jobs SET state = ?1, started_at = CASE WHEN ?1 = 'DOWNLOADING' AND started_at IS NULL THEN ?2 ELSE started_at END, updated_at = ?2 WHERE id = ?3 AND state = ?4",
                rusqlite::params![next.as_str(), now, manifest.job_id, current.as_str()],
            )?;
            transaction.execute(
                "INSERT INTO events (job_id, event_type, previous_state, new_state, created_at) VALUES (?1, 'JOB_STATE_CHANGED', ?2, ?3, ?4)",
                rusqlite::params![manifest.job_id, current.as_str(), next.as_str(), now],
            )?;
            current = next;
        }
        Ok(())
    }

    pub fn tweet_relationships(
        &self,
        tweet_id: &str,
    ) -> Result<Option<TweetRelationships>, StorageError> {
        Ok(self
            .connection
            .query_row(
                "SELECT reply_to_tweet_id, quoted_tweet_id FROM tweets WHERE tweet_id = ?1",
                params![tweet_id],
                |row| {
                    Ok(TweetRelationships {
                        reply_to_tweet_id: row.get(0)?,
                        quoted_tweet_id: row.get(1)?,
                    })
                },
            )
            .optional()?)
    }

    /// Durable archive facts used by completeness checks and batch dispatch.
    ///
    /// The caller verifies the files on disk (see
    /// [`crate::evaluate_archive_completeness`]); this function only reports
    /// the committed directory and the recorded media rows.
    pub fn tweet_archive_facts(
        &self,
        tweet_id: &str,
    ) -> Result<Option<TweetArchiveFacts>, StorageError> {
        let directory: Option<String> = self
            .connection
            .query_row(
                "SELECT archive_directory FROM tweets WHERE tweet_id = ?1 AND archived_at IS NOT NULL AND archive_directory IS NOT NULL",
                params![tweet_id],
                |row| row.get(0),
            )
            .optional()?;
        let Some(archive_directory) = directory else {
            return Ok(None);
        };
        let mut statement = self.connection.prepare(
            "SELECT m.media_index, m.relative_path, m.x_media_id, m.media_type, m.mime_type, m.size_bytes, m.sha256 FROM media m JOIN tweets t ON m.tweet_id = t.id WHERE t.tweet_id = ?1 AND m.relative_path IS NOT NULL ORDER BY m.media_index ASC",
        )?;
        let rows = statement.query_map(params![tweet_id], |row| {
            let relative_path: String = row.get(1)?;
            Ok(ArchivedMediaFact {
                media_index: row.get::<_, i64>(0)?.max(0) as u32,
                // Archive-directory-relative, exactly as stored: callers join it
                // onto `archive_directory` (see `evaluate_archive_completeness`).
                relative_path,
                media_id: row.get(2)?,
                media_type: row.get(3)?,
                mime_type: row.get(4)?,
                size_bytes: row
                    .get::<_, Option<i64>>(5)?
                    .map(|value| value.max(0) as u64),
                sha256: row.get(6)?,
            })
        })?;
        let media = rows.collect::<Result<Vec<_>, _>>()?;
        Ok(Some(TweetArchiveFacts {
            archive_directory,
            media,
        }))
    }

    pub fn insert_media(
        &self,
        tweet_row_id: i64,
        media: &xarchive_core::ArchiveMedia,
        now: &str,
    ) -> Result<i64, StorageError> {
        media
            .validate()
            .map_err(|error| StorageError::InvalidMetadata(error.to_string()))?;
        self.connection.execute(
            "INSERT INTO media (tweet_id, media_index, x_media_id, media_type, relative_path, mime_type, size_bytes, sha256, created_at, updated_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?9) ON CONFLICT(tweet_id, media_index) DO UPDATE SET relative_path = excluded.relative_path, mime_type = excluded.mime_type, size_bytes = excluded.size_bytes, sha256 = excluded.sha256, updated_at = excluded.updated_at",
            params![
                tweet_row_id,
                media.index,
                media.media_id,
                media.media_type,
                media.file,
                media.mime_type,
                i64::try_from(media.size_bytes).map_err(|_| StorageError::InvalidMetadata("media size exceeds i64".into()))?,
                media.sha256,
                now
            ],
        )?;
        self.auto_tag_after_commit(tweet_row_id, now);
        Ok(self.connection.query_row(
            "SELECT id FROM media WHERE tweet_id = ?1 AND media_index = ?2",
            params![tweet_row_id, media.index],
            |row| row.get(0),
        )?)
    }

    /// Return the latest archived tweet timestamp (ISO-8601) for a username across
    /// completed archive records and completed batch candidates, for incremental sync.
    pub fn account_last_archived_at(&self, username: &str) -> Result<Option<String>, StorageError> {
        let normalized = username.trim().trim_start_matches('@');
        if normalized.is_empty() {
            return Ok(None);
        }
        Ok(self
            .connection
            .query_row(
                "SELECT MAX(ts) FROM (
                    SELECT COALESCE(NULLIF(t.created_at, ''), t.archived_at) AS ts
                    FROM tweets t
                    JOIN user_names un ON un.user_id = t.user_id
                    WHERE LOWER(un.username) = LOWER(?1)
                      AND t.archived_at IS NOT NULL
                    UNION ALL
                    SELECT bc.created_at AS ts
                    FROM batch_candidates bc
                    WHERE LOWER(bc.username) = LOWER(?1)
                      AND bc.state = 'DONE'
                      AND bc.created_at IS NOT NULL
                      AND bc.created_at != ''
                    UNION ALL
                    SELECT COALESCE(NULLIF(bc.created_at, ''), bc.updated_at) AS ts
                    FROM batch_candidates bc
                    JOIN archive_batches b ON b.id = bc.batch_id
                    WHERE LOWER(b.username) = LOWER(?1)
                      AND bc.state = 'DONE'
                )",
                params![normalized],
                |row| row.get::<_, Option<String>>(0),
            )
            .optional()?
            .flatten())
    }

    /// Return the number of completed archived tweets for a username (case-insensitive).
    pub fn account_archived_count(&self, username: &str) -> Result<u64, StorageError> {
        let normalized = username.trim().trim_start_matches('@');
        if normalized.is_empty() {
            return Ok(0);
        }
        let count: i64 = self.connection.query_row(
            "SELECT COUNT(DISTINCT t.id)
             FROM tweets t
             JOIN user_names un ON un.user_id = t.user_id
             WHERE LOWER(un.username) = LOWER(?1)
               AND t.archived_at IS NOT NULL",
            params![normalized],
            |row| row.get(0),
        )?;
        Ok(count.max(0) as u64)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn account_last_archived_at_returns_latest_archived_timestamp_case_insensitively() {
        let db = Database::open_in_memory().expect("open in-memory db");
        assert_eq!(db.account_last_archived_at("slime2078").unwrap(), None);
        assert_eq!(db.account_last_archived_at("  @ ").unwrap(), None);

        let user_id = db
            .upsert_user(
                "u-1",
                Some("Slime2078"),
                Some("slime"),
                "2026-12-01T00:00:00Z",
            )
            .unwrap();
        let row1 = db
            .insert_tweet_for_user(
                "1001",
                "https://x.com/Slime2078/status/1001",
                "post",
                "first",
                Some(user_id),
                "2026-12-05T10:00:00Z",
            )
            .unwrap();
        // Unarchived tweet should not count
        assert_eq!(db.account_last_archived_at("@slime2078").unwrap(), None);

        db.connection
            .execute(
                "UPDATE tweets SET archive_directory = ?1, archived_at = ?2 WHERE id = ?3",
                params!["users/slime/1001", "2026-12-06T00:00:00Z", row1],
            )
            .unwrap();
        assert_eq!(
            db.account_last_archived_at("@slime2078")
                .unwrap()
                .as_deref(),
            Some("2026-12-05T10:00:00Z")
        );
    }
}
