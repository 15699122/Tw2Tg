mod output_settings_tests {
    use super::super::{ThemePreference, read_output_settings, validate_output_settings};
    use xarchive_storage::{BatchNamingMode, BatchOutputSettings, Database};

    #[test]
    fn missing_output_settings_use_legacy_compatible_defaults() {
        let database = Database::open_in_memory().expect("database");
        assert_eq!(
            read_output_settings(&database).expect("defaults"),
            BatchOutputSettings::default()
        );
    }

    #[test]
    fn corrupt_persisted_output_settings_fail_closed() {
        let database = Database::open_in_memory().expect("database");
        database
            .set_setting("download.output_settings", r#"{"extra":true}"#, "now")
            .expect("store malformed typed value");
        assert!(
            read_output_settings(&database)
                .expect_err("invalid settings must be rejected")
                .contains("invalid persisted output settings")
        );
    }

    #[test]
    fn output_settings_validation_rejects_empty_template_and_control_characters() {
        let empty = BatchOutputSettings {
            naming_mode: BatchNamingMode::Template,
            ..BatchOutputSettings::default()
        };
        assert!(validate_output_settings(&empty).is_err());
        let controls = BatchOutputSettings {
            filename_template: "bad\nname".into(),
            ..BatchOutputSettings::default()
        };
        assert!(validate_output_settings(&controls).is_err());
    }

    #[test]
    fn theme_preference_accepts_only_the_versioned_ui_choices() {
        assert_eq!(
            ThemePreference::parse("\"system\""),
            Ok(ThemePreference::System)
        );
        assert_eq!(
            ThemePreference::parse("\"light\""),
            Ok(ThemePreference::Light)
        );
        assert_eq!(
            ThemePreference::parse("\"dark\""),
            Ok(ThemePreference::Dark)
        );
        assert!(ThemePreference::parse("\"sepia\"").is_err());
        assert!(ThemePreference::parse("{\"theme\":\"dark\"}").is_err());
    }

    #[test]
    fn theme_preference_persists_in_settings_meta_and_defaults_to_system() {
        let database = Database::open_in_memory().expect("database");
        let initial = database.get_setting("ui.theme").expect("read setting");
        assert!(initial.is_none());
        database
            .set_setting("ui.theme", "\"dark\"", "now")
            .expect("persist theme");
        assert_eq!(
            ThemePreference::parse(
                &database
                    .get_setting("ui.theme")
                    .expect("read saved theme")
                    .unwrap()
            ),
            Ok(ThemePreference::Dark)
        );
    }
}

#[allow(clippy::module_inception)]
mod tests {
    use xarchive_core::ProxyDecision;

    use super::super::network::{
        route_message, route_name, system_proxy_note, system_proxy_supported,
    };
    use super::super::{NetworkSettings, ThemePreference, read_downloader_settings};
    use crate::config::ProxyMode;

    fn network_config(mode: ProxyMode, proxy: Option<&str>) -> crate::config::NetworkConfig {
        crate::config::NetworkConfig {
            proxy_mode: mode,
            proxy_mode_declared: true,
            proxy: proxy.map(str::to_owned),
            ..crate::config::NetworkConfig::default()
        }
    }

    fn settings_for(config: &crate::config::NetworkConfig) -> NetworkSettings {
        let diagnostics = config.diagnostics();
        NetworkSettings {
            proxy_mode: diagnostics.proxy_mode,
            proxy: String::new(),
            proxy_summary: diagnostics.proxy,
            proxy_configured: diagnostics.proxy_configured,
            proxy_active: diagnostics.proxy_active,
            supported_modes: vec![
                "system".to_owned(),
                "direct".to_owned(),
                "manual".to_owned(),
            ],
            system_proxy_note: system_proxy_note(),
            system_proxy_supported: system_proxy_supported(),
        }
    }

    #[test]
    fn the_settings_view_never_returns_the_stored_credential() {
        let config = network_config(
            ProxyMode::Manual,
            Some("http://alice:s3cret@proxy.example:8080"),
        );
        let settings = settings_for(&config);
        assert!(
            settings.proxy.is_empty(),
            "the stored value must never be returned to the frontend"
        );
        assert_eq!(
            settings.proxy_summary.as_deref(),
            Some("http://[REDACTED]@proxy.example:8080")
        );
        assert!(settings.proxy_configured);
        assert!(settings.proxy_active);
        let rendered = serde_json::to_string(&settings).expect("settings");
        assert!(
            !rendered.contains("s3cret"),
            "credentials leaked to the frontend: {rendered}"
        );
    }

    #[test]
    fn an_inactive_value_is_reported_as_stored_but_not_in_effect() {
        for mode in [ProxyMode::System, ProxyMode::Direct] {
            let config = network_config(mode, Some("http://alice:s3cret@proxy.example:8080"));
            let settings = settings_for(&config);
            assert!(
                settings.proxy_configured,
                "{mode:?} must still report a stored value"
            );
            assert!(
                !settings.proxy_active,
                "{mode:?} must not claim the value is in effect"
            );
            assert!(
                settings.proxy_summary.is_none(),
                "{mode:?} must not show a proxy summary"
            );
        }
    }

    #[test]
    fn the_settings_view_does_not_overstate_system_proxy_support() {
        // Only Windows resolves beyond the launching environment. Asserting the
        // invariant rather than a literal keeps the test meaningful on a host
        // that *can* support it, and a non-Windows build must still report false
        // so the page does not promise PAC/WPAD it cannot deliver.
        assert_eq!(
            system_proxy_supported(),
            cfg!(target_os = "windows"),
            "support must follow the platform, not a hard-coded value"
        );
        assert!(!system_proxy_note().is_empty());
        if !system_proxy_supported() {
            assert!(
                !system_proxy_note().contains("PAC"),
                "a platform without a native resolver must not mention PAC support"
            );
        }
    }

    #[test]
    fn a_route_is_described_without_exposing_credentials() {
        let decision = ProxyDecision::Proxy("http://alice:s3cret@proxy.example:8080".to_owned());
        assert_eq!(route_name(&decision), "proxy");
        let message = route_message(&decision);
        assert!(!message.contains("s3cret"));
        assert!(!message.contains("proxy.example"));

        assert_eq!(route_name(&ProxyDecision::Direct), "direct");
        assert_eq!(
            route_name(&ProxyDecision::ResolutionFailed("x".to_owned())),
            "failed"
        );
        assert_eq!(
            route_name(&ProxyDecision::Unsupported("y".to_owned())),
            "unsupported"
        );
    }

    #[test]
    fn a_failed_resolution_is_reported_as_a_failure_and_not_as_direct() {
        let message = route_message(&ProxyDecision::ResolutionFailed(
            "WPAD discovery timed out".to_owned(),
        ));
        assert!(message.contains("WPAD discovery timed out"));
        assert!(
            message.contains("No request was sent"),
            "a failure must state that nothing was sent: {message}"
        );
    }

    #[test]
    fn an_unsupported_mode_is_reported_as_unsupported() {
        let message = route_message(&ProxyDecision::Unsupported(
            "manual mode is selected but no proxy is configured".to_owned(),
        ));
        assert!(message.contains("cannot be applied"));
        assert!(!message.contains("s3cret"));
    }

    #[test]
    fn read_downloader_settings_defaults_to_empty_arrays_on_fresh_database() {
        let database = xarchive_storage::Database::open_in_memory().expect("in-memory db");
        let settings = read_downloader_settings(&database)
            .expect("fresh database downloader settings must succeed");
        assert_eq!(settings.gallery_dl_json, "[]");
        assert_eq!(settings.aria2_json, "[]");
    }

    #[test]
    fn tauri_theme_for_preference_maps_explicit_and_system_themes() {
        assert_eq!(
            super::super::tauri_theme_for_preference(ThemePreference::Light),
            Some(tauri::Theme::Light)
        );
        assert_eq!(
            super::super::tauri_theme_for_preference(ThemePreference::Dark),
            Some(tauri::Theme::Dark)
        );
        assert_eq!(
            super::super::tauri_theme_for_preference(ThemePreference::System),
            None
        );
    }
}

#[cfg(target_os = "linux")]
mod transfer_choice_tests {
    use super::super::downloader::apply_transfer_choice;
    use super::super::notification::encode_base64;
    use super::super::read_notification_audio;
    use crate::portable::PortablePaths;
    use crate::runtime::RuntimeState;

    /// W3 executor-replacement contract: a toggle whose runtime rebuild fails
    /// must leave the durable file and the reported configuration on the
    /// previous value. Before the fix the write happened first, so the error
    /// still came with `use_aria2: true` on disk and in `get_app_status`.
    ///
    /// The fault is a persisted transport setting the replacement cannot parse,
    /// which is exactly the Windows-observed failure (executor replacement
    /// rejected while the configuration file already held the new value).
    #[test]
    fn a_replacement_failure_keeps_the_previous_choice_durable_and_reported() {
        let root = std::env::temp_dir().join(format!(
            "xarchive-transfer-choice-{}-{}",
            std::process::id(),
            crate::runtime::timestamp_marker()
        ));
        let mut state = RuntimeState::initialize_at(root.clone());
        let paths = PortablePaths::from_root(state.portable_root.clone());
        state
            .config
            .save(&paths)
            .expect("persist initial configuration");
        let previous_bytes = std::fs::read(&paths.config_file).expect("config bytes");
        let previous = state.config.clone();
        assert!(previous.download.use_aria2);

        state
            .database
            .as_ref()
            .expect("database")
            .set_setting("download.downloader_arguments", "42", "now")
            .expect("store malformed transport settings");

        let mut candidate = previous.clone();
        candidate.download.directory = root.join("other-archive").display().to_string();
        let error = apply_transfer_choice(&mut state, candidate, &previous, &paths)
            .expect_err("the replacement must fail");
        assert!(
            error.contains("invalid persisted downloader settings"),
            "unexpected error: {error}"
        );
        assert_eq!(
            state.config.download.directory, previous.download.directory,
            "a failed replacement must not be reported as the effective choice"
        );
        assert_eq!(
            std::fs::read(&paths.config_file).expect("config bytes"),
            previous_bytes,
            "a failed replacement must not leave the new value persisted"
        );
        drop(state);
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn encode_base64_matches_standard_vectors() {
        assert_eq!(encode_base64(b""), "");
        assert_eq!(encode_base64(b"f"), "Zg==");
        assert_eq!(encode_base64(b"fo"), "Zm8=");
        assert_eq!(encode_base64(b"foo"), "Zm9v");
        assert_eq!(encode_base64(b"RIFF"), "UklGRg==");
    }

    #[test]
    fn read_notification_audio_validates_extension_existence_and_payload() {
        assert!(read_notification_audio("   ".to_owned()).is_err());
        assert!(read_notification_audio("sound.txt".to_owned()).is_err());

        let root = std::env::temp_dir().join(format!("xarchive-audio-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).expect("temp dir");

        let empty_wav = root.join("empty.wav");
        std::fs::write(&empty_wav, b"").expect("write empty");
        assert!(read_notification_audio(empty_wav.display().to_string()).is_err());

        let valid_wav = root.join("chime.wav");
        std::fs::write(&valid_wav, b"RIFF").expect("write wav");
        let payload =
            read_notification_audio(valid_wav.display().to_string()).expect("valid wav payload");
        assert_eq!(payload.mime, "audio/wav");
        assert_eq!(payload.data_base64, "UklGRg==");

        let _ = std::fs::remove_dir_all(&root);
    }
}

mod notification_aumid_tests {
    #[cfg(windows)]
    #[test]
    fn ensure_windows_notification_aumid_registers_idempotently_and_cleans_up() {
        use winreg::RegKey;
        use winreg::enums::{HKEY_CURRENT_USER, KEY_READ};

        assert!(super::super::ensure_windows_notification_aumid("   ", "XArchive", None).is_err());

        let test_app_id = format!("com.tw2tg.xarchive.test.aumid.{}", std::process::id());
        let subkey = format!(r"Software\Classes\AppUserModelId\{test_app_id}");
        let hkcu = RegKey::predef(HKEY_CURRENT_USER);
        let _ = hkcu.delete_subkey_all(&subkey);

        let root = std::env::temp_dir().join(format!("xarchive-aumid-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).expect("temp dir");
        let icon_file = root.join("icon.png");
        std::fs::write(&icon_file, b"PNG").expect("write icon");

        super::super::ensure_windows_notification_aumid(&test_app_id, "XArchive", None)
            .expect("first registration without icon");
        super::super::ensure_windows_notification_aumid(&test_app_id, "XArchive", Some(&icon_file))
            .expect("idempotent second registration with icon");

        let opened = hkcu
            .open_subkey_with_flags(&subkey, KEY_READ)
            .expect("open registered AUMID subkey");
        let display_name: String = opened.get_value("DisplayName").expect("DisplayName");
        let show_in_settings: u32 = opened.get_value("ShowInSettings").expect("ShowInSettings");
        let icon_uri: String = opened.get_value("IconUri").expect("IconUri");

        assert_eq!(display_name, "XArchive");
        assert_eq!(show_in_settings, 1);
        assert_eq!(icon_uri, icon_file.to_string_lossy());

        drop(opened);
        let _ = hkcu.delete_subkey_all(&subkey);
        let _ = std::fs::remove_dir_all(&root);
    }

    #[cfg(not(windows))]
    #[test]
    fn ensure_windows_notification_aumid_is_noop_on_non_windows() {
        assert!(
            super::super::ensure_windows_notification_aumid("com.tw2tg.xarchive", "XArchive", None)
                .is_ok()
        );
    }
}
