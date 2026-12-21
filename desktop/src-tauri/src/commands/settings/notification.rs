use std::path::Path;
use std::sync::Mutex;

use serde::Serialize;
use tauri::State;

use crate::RuntimeState;
use crate::config::{MAX_CUSTOM_SOUND_BYTES, NotificationConfig};

#[derive(Debug, Serialize)]
pub(crate) struct CustomAudioPayload {
    pub(crate) mime: String,
    pub(crate) data_base64: String,
}

pub(super) fn encode_base64(bytes: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let b0 = chunk[0] as u32;
        let b1 = if chunk.len() > 1 { chunk[1] as u32 } else { 0 };
        let b2 = if chunk.len() > 2 { chunk[2] as u32 } else { 0 };
        let triple = (b0 << 16) | (b1 << 8) | b2;
        out.push(TABLE[((triple >> 18) & 0x3f) as usize] as char);
        out.push(TABLE[((triple >> 12) & 0x3f) as usize] as char);
        if chunk.len() > 1 {
            out.push(TABLE[((triple >> 6) & 0x3f) as usize] as char);
        } else {
            out.push('=');
        }
        if chunk.len() > 2 {
            out.push(TABLE[(triple & 0x3f) as usize] as char);
        } else {
            out.push('=');
        }
    }
    out
}

#[tauri::command]
pub(crate) fn get_notification_settings(
    state: State<'_, Mutex<RuntimeState>>,
) -> Result<NotificationConfig, String> {
    let state = state
        .lock()
        .map_err(|_| "runtime state lock poisoned".to_owned())?;
    Ok(state.config.notification.clone())
}

#[tauri::command]
pub(crate) fn save_notification_settings(
    state: State<'_, Mutex<RuntimeState>>,
    mut settings: NotificationConfig,
) -> Result<NotificationConfig, String> {
    settings.validate()?;
    let mut state = state
        .lock()
        .map_err(|_| "runtime state lock poisoned".to_owned())?;
    state.config.notification = settings.clone();
    let paths = crate::portable::PortablePaths::from_root(state.portable_root.clone());
    state.config.save(&paths)?;
    crate::commands::migration::maybe_auto_save_migration_snapshot(&mut state, false);
    Ok(settings)
}

#[tauri::command]
pub(crate) fn read_notification_audio(path: String) -> Result<CustomAudioPayload, String> {
    let trimmed = path.trim();
    if trimmed.is_empty() {
        return Err("未指定自定义音频文件路径".to_owned());
    }
    let file_path = std::path::PathBuf::from(trimmed);
    let ext = file_path
        .extension()
        .and_then(|value| value.to_str())
        .map(|value| value.to_ascii_lowercase())
        .unwrap_or_default();
    let mime = match ext.as_str() {
        "wav" => "audio/wav",
        "mp3" => "audio/mpeg",
        "ogg" => "audio/ogg",
        _ => return Err("仅支持 .wav / .mp3 / .ogg 格式的本地音频文件".to_owned()),
    };
    let metadata = std::fs::metadata(&file_path)
        .map_err(|_| format!("自定义音频文件不存在或无法读取：{trimmed}"))?;
    if !metadata.is_file() {
        return Err(format!("指定路径不是有效文件：{trimmed}"));
    }
    if metadata.len() == 0 {
        return Err("自定义音频文件为空".to_owned());
    }
    if metadata.len() > MAX_CUSTOM_SOUND_BYTES {
        return Err(format!(
            "自定义音频文件过大（上限 {} MB）",
            MAX_CUSTOM_SOUND_BYTES / (1024 * 1024)
        ));
    }
    let bytes =
        std::fs::read(&file_path).map_err(|error| format!("读取自定义音频文件失败：{error}"))?;
    Ok(CustomAudioPayload {
        mime: mime.to_owned(),
        data_base64: encode_base64(&bytes),
    })
}

#[cfg(windows)]
pub(crate) fn ensure_windows_notification_aumid(
    app_id: &str,
    display_name: &str,
    icon_path: Option<&Path>,
) -> Result<(), String> {
    let trimmed_id = app_id.trim();
    if trimmed_id.is_empty() {
        return Err("Windows 通知 AUMID 不能为空".to_owned());
    }
    let hkcu = winreg::RegKey::predef(winreg::enums::HKEY_CURRENT_USER);
    let subkey = format!(r"Software\Classes\AppUserModelId\{trimmed_id}");
    let (key, _) = hkcu
        .create_subkey(&subkey)
        .map_err(|error| format!("注册 Windows 通知 AUMID 失败：{error}"))?;
    let name = if display_name.trim().is_empty() {
        "XArchive"
    } else {
        display_name.trim()
    };
    key.set_value("DisplayName", &name)
        .map_err(|error| format!("写入通知 DisplayName 失败：{error}"))?;
    key.set_value("ShowInSettings", &1u32)
        .map_err(|error| format!("写入通知 ShowInSettings 失败：{error}"))?;
    if let Some(path) = icon_path.filter(|candidate| candidate.is_file()) {
        let icon_uri = path.to_string_lossy();
        key.set_value("IconUri", &icon_uri.as_ref())
            .map_err(|error| format!("写入通知 IconUri 失败：{error}"))?;
    }
    Ok(())
}

#[cfg(not(windows))]
pub(crate) fn ensure_windows_notification_aumid(
    app_id: &str,
    display_name: &str,
    icon_path: Option<&Path>,
) -> Result<(), String> {
    let _ = (app_id, display_name, icon_path);
    Ok(())
}

#[tauri::command]
pub(crate) fn send_desktop_notification(
    app: tauri::AppHandle,
    title: String,
    body: String,
) -> Result<(), String> {
    use tauri_plugin_notification::NotificationExt;
    let _ = ensure_windows_notification_aumid(&app.config().identifier, "XArchive", None);
    app.notification()
        .builder()
        .title(title)
        .body(body)
        .show()
        .map_err(|error| format!("发送系统通知失败：{error}"))
}
