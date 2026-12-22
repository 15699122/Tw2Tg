//! Shared `ArchiveService` recovery and author-profile helpers used across
//! `InternalRenameV2`, Telegram intent recovery, and transitional `InternalV1`
//! paths. Kept outside `internal_v1_*.rs` so Phase B can retire V1 cleanly.

use super::*;

impl ArchiveService {
    /// Register the archive author and refresh their portable profile file.
    ///
    /// Tweets without a resolvable `user_id` skip registration silently:
    /// no user row is created and no profile file is written.
    pub(super) fn refresh_author_profile(
        &mut self,
        tweet_row_id: i64,
        metadata: &ArchiveMetadata,
    ) -> Result<(), StorageError> {
        let Some(user_id) = metadata
            .author
            .user_id
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(str::to_owned)
        else {
            return Ok(());
        };
        let user_row_id = self.database.upsert_user(
            &user_id,
            metadata.author.username.as_deref(),
            metadata.author.display_name.as_deref(),
            &metadata.archived_at,
        )?;
        // P1-C: the browser path anchored this tweet under a temporary
        // `browser-<tweet_id>` identity; with the stable id now available the
        // placeholder (and every other tweet linked to it) is upgraded in
        // place so the author aggregates under one durable user.
        let placeholder = format!("browser-{}", metadata.tweet_id);
        self.database
            .merge_placeholder_user(&placeholder, user_row_id, &metadata.archived_at)?;
        self.database.set_tweet_user(tweet_row_id, user_row_id)?;
        let Some(snapshot) = self.database.user_profile(&user_id)? else {
            return Ok(());
        };
        self.files.write_user_profile(&UserProfileFile {
            schema_version: 1,
            user_id: snapshot.user_id,
            stable_directory_name: snapshot.stable_directory_name,
            username: snapshot.username,
            display_name: snapshot.display_name,
            first_seen_at: snapshot.first_seen_at,
            last_seen_at: snapshot.last_seen_at,
            updated_at: metadata.archived_at.clone(),
            names: snapshot.names,
        })?;
        Ok(())
    }

    /// Recover a commit that reached `DOWNLOADED` after the staging payload
    /// was written but before the final rename completed. The portable
    /// metadata is the immutable local commit record, so recovery can rebuild
    /// the normal commit path without contacting the Sidecar.
    pub fn recover_staging_archive(
        &mut self,
        job_id: &str,
        tweet_row_id: i64,
        final_directory: &Path,
    ) -> Result<PathBuf, StorageError> {
        match self.database.archive_recovery_contract(job_id)? {
            #[allow(deprecated)]
            Some(version) if version == ArchiveRecoveryContract::InternalV1.version() => Err(
                StorageError::InvalidState("InternalV1 recovery requires a Workflow permit".into()),
            ),
            Some(version) if version == ArchiveRecoveryContract::InternalRenameV2.version() => {
                self.recover_internal_rename_v2(job_id, tweet_row_id, final_directory, "recovered")
            }
            Some(_) => Err(StorageError::InvalidState(
                "unsupported archive recovery contract version".into(),
            )),
            None => Err(StorageError::InvalidState(
                "archive recovery requires an explicit recovery contract".into(),
            )),
        }
    }

    pub(super) fn validate_recovery_metadata(
        &self,
        intent: &TelegramArchiveIntentRecord,
        directory: &Path,
    ) -> Result<ArchiveMetadata, StorageError> {
        let metadata_path = FileStore::resolve_within(directory, Path::new("tweet.json"))?;
        let metadata: ArchiveMetadata = serde_json::from_slice(&fs::read(metadata_path)?)?;
        let job = self.database.job_summary(&intent.job_id)?;
        let tweet = self.database.tweet_external_id(intent.tweet_row_id)?;
        if metadata.schema_version != 1
            || tweet.as_deref() != Some(metadata.tweet_id.as_str())
            || job.as_ref().map(|job| job.tweet_id.as_str()) != Some(metadata.tweet_id.as_str())
        {
            return Err(StorageError::InvalidMetadata(
                "archive recovery identity mismatch".into(),
            ));
        }
        let text = FileStore::resolve_within(directory, Path::new("tweet.txt"))?;
        if !text.is_file() {
            return Err(StorageError::InvalidMetadata(
                "archive recovery text is missing".into(),
            ));
        }
        for media in &metadata.media {
            let path = FileStore::resolve_within(directory, Path::new(&media.file))?;
            if fs::metadata(&path)?.len() != media.size_bytes
                || FileStore::sha256(&path)? != media.sha256
            {
                return Err(StorageError::InvalidMetadata(
                    "archive recovery media integrity mismatch".into(),
                ));
            }
        }
        Ok(metadata)
    }

    pub(super) fn finish_committed_archive(
        &mut self,
        job_id: &str,
        tweet_row_id: i64,
        metadata: &xarchive_core::ArchiveMetadata,
        final_directory: &Path,
    ) -> Result<(), StorageError> {
        self.database.update_tweet_metadata(
            tweet_row_id,
            metadata,
            &final_directory.to_string_lossy(),
        )?;
        self.refresh_author_profile(tweet_row_id, metadata)?;
        for media in &metadata.media {
            self.database
                .insert_media(tweet_row_id, media, &metadata.archived_at)?;
        }
        if self.database.job_state(job_id)? != xarchive_core::JobState::Downloaded {
            self.database.transition_job(
                job_id,
                xarchive_core::JobState::Downloaded,
                &metadata.archived_at,
            )?;
        }
        Ok(())
    }
}
