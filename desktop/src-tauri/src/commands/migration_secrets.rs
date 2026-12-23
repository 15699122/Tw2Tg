//! Shared opt-in Telegram Bot Token export/import helpers for Configuration
//! Exchange and Download-Directory Archive Migration.
//!
//! Automatic snapshots never invoke these writers; credentials are only ever
//! written when the user explicitly opts in during a manual export/save.

use std::fs;
use std::path::{Path, PathBuf};
use std::time::Duration;

use serde::{Deserialize, Serialize};
use xarchive_core::ARCHIVE_MIGRATION_DIR;
use xarchive_storage::Database;
use xarchive_telegram::{BotToken, ReqwestTelegramTransport, SecretStore};

use crate::RuntimeState;
use crate::config::TelegramConfig;

pub(crate) const MIGRATION_SECRETS_FILE: &str = "xarchive-secrets.local.json";
const MAX_COMPANION_SECRETS_BYTES: u64 = 64 * 1024;

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
pub(crate) struct MigrationCompanionSecrets {
    pub schema_version: u32,
    pub exported_at: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub telegram_bot_token: Option<String>,
}

pub(crate) fn companion_secrets_path(archive_root: &Path) -> PathBuf {
    archive_root
        .join(ARCHIVE_MIGRATION_DIR)
        .join(MIGRATION_SECRETS_FILE)
}

pub(crate) fn has_companion_secrets(archive_root: &Path) -> bool {
    companion_secrets_path(archive_root).is_file()
}

pub(crate) fn write_companion_secrets(
    archive_root: &Path,
    telegram_bot_token: Option<String>,
    now: &str,
) -> Result<bool, String> {
    let Some(token) = telegram_bot_token
        .map(|value| value.trim().to_owned())
        .filter(|value| !value.is_empty())
    else {
        return Ok(false);
    };
    let path = companion_secrets_path(archive_root);
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|error| error.to_string())?;
    }
    let payload = MigrationCompanionSecrets {
        schema_version: 1,
        exported_at: now.to_owned(),
        telegram_bot_token: Some(token),
    };
    let bytes = serde_json::to_vec_pretty(&payload).map_err(|error| error.to_string())?;
    let tmp = path.with_extension("json.tmp");
    fs::write(&tmp, bytes).map_err(|error| error.to_string())?;
    if path.exists() {
        fs::remove_file(&path).map_err(|error| {
            let _ = fs::remove_file(&tmp);
            error.to_string()
        })?;
    }
    fs::rename(&tmp, &path).map_err(|error| {
        let _ = fs::remove_file(&tmp);
        error.to_string()
    })?;
    Ok(true)
}

pub(crate) fn read_companion_secrets(
    archive_root: &Path,
) -> Result<Option<MigrationCompanionSecrets>, String> {
    let path = companion_secrets_path(archive_root);
    let metadata = match fs::symlink_metadata(&path) {
        Ok(metadata) => metadata,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(error.to_string()),
    };
    if metadata.file_type().is_symlink() || !metadata.is_file() {
        return Err("凭据文件路径不安全或不是普通文件".to_owned());
    }
    if metadata.len() > MAX_COMPANION_SECRETS_BYTES {
        return Err("凭据文件体积超出限制".to_owned());
    }
    let root_canonical = fs::canonicalize(archive_root).map_err(|error| error.to_string())?;
    let file_canonical = fs::canonicalize(&path).map_err(|error| error.to_string())?;
    if !file_canonical.starts_with(&root_canonical) {
        return Err("凭据文件路径超出下载目录范围".to_owned());
    }
    let raw = fs::read_to_string(&file_canonical).map_err(|error| error.to_string())?;
    let parsed: MigrationCompanionSecrets =
        serde_json::from_str(&raw).map_err(|error| format!("凭据文件格式无效：{error}"))?;
    if parsed.schema_version != 1 {
        return Err("不支持的凭据文件版本".to_owned());
    }
    Ok(Some(parsed))
}

/// Read the currently active Telegram Bot Token from the platform secret store.
pub(crate) fn read_active_telegram_bot_token(
    state: &RuntimeState,
) -> Result<Option<String>, String> {
    let Some(store) = state.telegram_secrets.as_ref() else {
        return Ok(None);
    };
    let paths = crate::portable::PortablePaths::from_root(state.portable_root.clone());
    let db_path = state.config.database_path(&paths);
    let database = Database::open(&db_path).map_err(|e| e.to_string())?;
    let Some((_, _, secret_ref)) = database
        .active_telegram_credential_generation()
        .map_err(|e| e.to_string())?
    else {
        return Ok(None);
    };
    let token = store
        .get(&secret_ref)
        .map_err(|_| "无法从系统凭据库读取 Telegram Bot Token".to_owned())?;
    Ok(token.filter(|value| !value.trim().is_empty()))
}

/// Verify and activate an imported Telegram Bot Token into the platform secret
/// store and SQLite credential generation table. Must run on a blocking thread.
pub(crate) fn activate_imported_telegram_bot_token<S: SecretStore>(
    store: &mut S,
    database_path: &Path,
    config: &TelegramConfig,
    proxy: Option<String>,
    raw_token: &str,
) -> Result<i64, String> {
    let token = BotToken::new(raw_token.trim().to_owned())
        .map_err(|_| "导入的 Telegram Bot Token 格式无效".to_owned())?;
    let database = Database::open(database_path).map_err(|e| e.to_string())?;
    let expected = database
        .active_telegram_credential_generation()
        .map_err(|e| e.to_string())?
        .map(|value| value.0);
    let transport = ReqwestTelegramTransport::with_api_endpoint(
        config.endpoint()?,
        Duration::from_secs(config.connect_timeout_seconds.max(10)),
        proxy,
    )
    .map_err(|e| e.to_string())?;
    let mut nonce = [0_u8; 16];
    getrandom::fill(&mut nonce).map_err(|_| "凭据标识生成失败".to_owned())?;
    let reference = format!("xarchive/telegram/{:032x}", u128::from_be_bytes(nonce));
    crate::telegram_send::activate_verified_credential_with_policy(
        &database,
        store,
        &transport,
        token.as_str(),
        &reference,
        expected,
        config.credential_rotation_resume_policy,
        &crate::clock::now_iso(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn write_companion_secrets_overwrites_existing_file_and_reads_back() {
        let dir = std::env::temp_dir().join(format!(
            "xarchive-migration-secrets-test-{}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).expect("create temp dir");

        assert!(
            write_companion_secrets(
                &dir,
                Some("123456:first-token".into()),
                "2026-12-22T00:00:00Z"
            )
            .expect("first write")
        );
        assert!(has_companion_secrets(&dir));

        // Second write must overwrite cleanly on Windows without AlreadyExists error.
        assert!(
            write_companion_secrets(
                &dir,
                Some("654321:second-token".into()),
                "2026-12-22T01:00:00Z"
            )
            .expect("second write")
        );

        let read = read_companion_secrets(&dir)
            .expect("read secrets")
            .expect("some secrets");
        assert_eq!(
            read.telegram_bot_token.as_deref(),
            Some("654321:second-token")
        );

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn read_companion_secrets_rejects_bad_schema_and_oversized_file() {
        let dir = std::env::temp_dir().join(format!(
            "xarchive-migration-secrets-validate-{}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&dir);
        let target = companion_secrets_path(&dir);
        fs::create_dir_all(target.parent().unwrap()).expect("create migration dir");

        fs::write(
            &target,
            r#"{"schema_version":99,"exported_at":"2026-12-22T00:00:00Z"}"#,
        )
        .unwrap();
        assert!(read_companion_secrets(&dir).is_err());

        fs::write(&target, "not-json").unwrap();
        assert!(read_companion_secrets(&dir).is_err());

        fs::write(
            &target,
            vec![b'a'; (MAX_COMPANION_SECRETS_BYTES + 1) as usize],
        )
        .unwrap();
        assert!(read_companion_secrets(&dir).is_err());

        let _ = fs::remove_dir_all(&dir);
    }
}
