use serde::{Deserialize, Serialize};
use std::fs;

use super::{AppConfig, LogLevel, PortablePaths, WatchConfig};

/// Dedicated local exchange DTO, intentionally not AppConfig serialization.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct ConfigurationExchange {
    pub schema_version: u32,
    pub kind: String,
    pub settings: ConfigurationExchangeSettings,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub secrets: Option<ConfigurationExchangeSecrets>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct ConfigurationExchangeSecrets {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub telegram_bot_token: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct ConfigurationExchangeSettings {
    pub archive_directory: Option<String>,
    pub sidecar_worker: Option<String>,
    pub gallery_dl: Option<String>,
    pub aria2: Option<String>,
    pub use_aria2: Option<bool>,
    pub log_level: Option<LogLevel>,
    pub log_max_files: Option<usize>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub watch: Option<WatchConfig>,
}

impl ConfigurationExchange {
    /// Transaction core. Caller must own the workspace maintenance guard.
    /// No runtime mutation is performed until the rename has succeeded.
    #[cfg(any(target_os = "linux", windows))]
    pub fn persist_preview(
        &self,
        local: &mut AppConfig,
        paths: &PortablePaths,
        expected_revision: &str,
        _maintenance: &xarchive_workflow::maintenance::MaintenanceGuard,
        cancellation: Option<&crate::executor::CancellationToken>,
    ) -> Result<ConfigurationExchangePreview, String> {
        use std::io::Write;
        let bytes = match fs::read(&paths.config_file) {
            Ok(bytes) => Some(bytes),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => None,
            Err(error) => return Err(error.to_string()),
        };
        let preview = self.preview(local, &paths.root, bytes.as_deref())?;
        if preview.revision != expected_revision {
            return Err("configuration preview is stale; preview again".into());
        }
        // Commit arbitration: this check is the last observation before the
        // temporary file is created and renamed, so a cancel delivered before
        // it stops the write and a cancel delivered after it cannot be
        // reported as cancelled.
        if cancellation.is_some_and(|token| token.is_cancelled()) {
            return Err("configuration exchange apply cancelled before writing".into());
        }
        // The directory must already exist; preview/apply never initializes it.
        let content =
            serde_yaml::to_string(&preview.candidate).map_err(|error| error.to_string())?;
        static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        let sequence = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let temporary = paths
            .config_file
            .with_extension(format!("yaml.import-{}-{sequence}.tmp", std::process::id()));
        let mut file = fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&temporary)
            .map_err(|error| error.to_string())?;
        let result = (|| {
            file.write_all(content.as_bytes())
                .map_err(|error| error.to_string())?;
            file.sync_all().map_err(|error| error.to_string())?;
            drop(file);
            fs::rename(&temporary, &paths.config_file).map_err(|error| error.to_string())?;
            Ok::<(), String>(())
        })();
        if result.is_err() {
            let _ = fs::remove_file(&temporary);
        }
        result?;
        *local = preview.candidate.clone();
        Ok(preview)
    }
    /// Derive the commit token for one preview.
    ///
    /// The revision binds **both** inputs of the decision: the exchange document
    /// that is about to be applied and the durable configuration bytes the
    /// candidate was computed from. Binding only the durable bytes allowed a
    /// caller to preview one document and apply a different one with the earlier
    /// revision, because the persisted file had not changed in between.
    ///
    /// The document half hashes the canonical serialization of the parsed
    /// document, so `preview` and `persist_preview` derive the same value
    /// without keeping the raw request bytes: two requests that parse to the
    /// same document are the same decision.
    fn revision(document: &[u8], persisted: Option<&[u8]>) -> String {
        use sha2::Digest;
        let mut hash = sha2::Sha256::new();
        hash.update((document.len() as u64).to_le_bytes());
        hash.update(document);
        match persisted {
            Some(bytes) => {
                hash.update([1u8]);
                hash.update((bytes.len() as u64).to_le_bytes());
                hash.update(bytes);
            }
            // A missing durable configuration is a distinct input, not an empty
            // file: a revision minted for one must never accept the other.
            None => hash.update([0u8]),
        }
        format!(
            "sha256:{}",
            xarchive_core::encode_hex_lower(&hash.finalize())
        )
    }

    pub fn preview(
        &self,
        local: &AppConfig,
        root: &std::path::Path,
        persisted: Option<&[u8]>,
    ) -> Result<ConfigurationExchangePreview, String> {
        let document = serde_json::to_vec(self).map_err(|error| error.to_string())?;
        let revision = Self::revision(&document, persisted);
        let mut candidate = local.clone();
        let mut preserved = Vec::new();
        for (name, value, target, directory) in [
            (
                "archive_directory",
                &self.settings.archive_directory,
                &mut candidate.download.directory,
                true,
            ),
            (
                "sidecar_worker",
                &self.settings.sidecar_worker,
                &mut candidate.sidecar.worker,
                false,
            ),
            (
                "gallery_dl",
                &self.settings.gallery_dl,
                &mut candidate.sidecar.gallery_dl,
                false,
            ),
            (
                "aria2",
                &self.settings.aria2,
                &mut candidate.sidecar.aria2,
                false,
            ),
        ] {
            if let Some(value) = value {
                let path = std::path::Path::new(value);
                let resolved = if path.is_absolute() {
                    path.to_path_buf()
                } else {
                    root.join(path)
                };
                let valid = !value.trim().is_empty()
                    && !value.chars().any(char::is_control)
                    && std::fs::symlink_metadata(&resolved).is_ok_and(|metadata| {
                        !metadata.file_type().is_symlink()
                            && if directory {
                                metadata.is_dir()
                            } else {
                                metadata.is_file()
                            }
                    });
                if valid {
                    *target = value.clone();
                } else {
                    preserved.push(format!(
                        "{name}: target path is missing or has incompatible type"
                    ));
                }
            }
        }
        if let Some(value) = self.settings.use_aria2 {
            candidate.download.use_aria2 = value;
        }
        if let Some(value) = self.settings.log_level {
            candidate.logging.level = Some(value);
        }
        if let Some(value) = self.settings.log_max_files {
            candidate.logging.max_files = value;
        }
        if let Some(watch) = &self.settings.watch {
            watch.validate()?;
            candidate.watch = watch.clone();
        }
        candidate.validate()?;
        let restart_required = candidate.download.directory != local.download.directory
            || candidate.download.use_aria2 != local.download.use_aria2
            || candidate.sidecar.worker != local.sidecar.worker
            || candidate.sidecar.gallery_dl != local.sidecar.gallery_dl
            || candidate.sidecar.aria2 != local.sidecar.aria2;
        Ok(ConfigurationExchangePreview {
            candidate,
            revision,
            preserved,
            restart_required,
        })
    }
    pub fn parse(raw: &str) -> Result<Self, String> {
        if raw.len() > 64 * 1024 {
            return Err("configuration exchange exceeds 64 KiB".into());
        }
        let document: Self = serde_json::from_str(raw).map_err(|error| error.to_string())?;
        if document.schema_version != 1 || document.kind != "tw2tg.configuration" {
            return Err("unsupported configuration exchange schema or kind".into());
        }
        Ok(document)
    }

    pub fn export_with_secrets(
        config: &AppConfig,
        telegram_bot_token: Option<String>,
    ) -> Result<String, String> {
        let secrets = telegram_bot_token
            .map(|value| value.trim().to_owned())
            .filter(|value| !value.is_empty())
            .map(|token| ConfigurationExchangeSecrets {
                telegram_bot_token: Some(token),
            });
        serde_json::to_string_pretty(&Self {
            schema_version: 1,
            kind: "tw2tg.configuration".into(),
            settings: ConfigurationExchangeSettings {
                archive_directory: Some(config.download.directory.clone()),
                sidecar_worker: Some(config.sidecar.worker.clone()),
                gallery_dl: Some(config.sidecar.gallery_dl.clone()),
                aria2: Some(config.sidecar.aria2.clone()),
                use_aria2: Some(config.download.use_aria2),
                log_level: config.logging.level,
                log_max_files: Some(config.logging.max_files),
                watch: Some(config.watch.clone()),
            },
            secrets,
        })
        .map_err(|error| error.to_string())
    }

    pub fn telegram_bot_token(&self) -> Option<&str> {
        self.secrets
            .as_ref()
            .and_then(|s| s.telegram_bot_token.as_deref())
            .map(str::trim)
            .filter(|v| !v.is_empty())
    }
}

pub(crate) struct ConfigurationExchangePreview {
    pub candidate: AppConfig,
    pub revision: String,
    pub preserved: Vec<String>,
    pub restart_required: bool,
}
