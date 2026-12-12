use super::*;

#[test]
fn d1_batch_snapshot_dispatches_v4_and_refuses_future_or_unknown_fields() {
    let settings = crate::executor::MetadataOutputSettings {
        export_json: false,
        export_yaml: true,
        ..Default::default()
    };
    let raw = serde_json::json!({"schema_version":4,"settings":settings}).to_string();
    assert_eq!(metadata_batch_settings(&raw).unwrap(), Some(settings));
    let database = Database::open_in_memory().unwrap();
    let legacy = crate::executor::OutputSettings::default();
    database
        .create_account_batch_with_metadata_snapshot(
            xarchive_storage::CreateAccountBatch {
                id: "d1-batch",
                username: "alice",
                profile_url: "https://x.com/alice",
                browser: None,
                profile: None,
                filters_json: "{}",
                output_settings: &legacy,
                downloader_arguments_json: "{}",
            },
            &raw,
        )
        .unwrap();
    assert_eq!(
        database
            .account_batch_output_settings_json("d1-batch")
            .unwrap()
            .as_deref(),
        Some(raw.as_str())
    );
    assert!(metadata_batch_settings(r#"{"schema_version":5,"settings":{}}"#).is_err());
    assert!(metadata_batch_settings(r#"{"schema_version":4,"settings":{},"extra":true}"#).is_err());
    assert!(
        metadata_batch_settings(
            &serde_json::to_string(&crate::executor::OutputSettings::default()).unwrap()
        )
        .unwrap()
        .is_none()
    );
}
