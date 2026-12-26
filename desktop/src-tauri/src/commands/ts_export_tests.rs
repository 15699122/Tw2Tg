use crate::aria2::Aria2Installation;
use crate::commands::app::{AppStatus, GalleryDlInstallation, PortableSetup};
use crate::commands::jobs::ListJobsPageRequest;
use crate::commands::library::{LibraryDeleteResult, LibraryPurgePreview, LibraryPurgeResult};
use crate::commands::migration::{
    MigrationImportOutcome, MigrationInspectionResult, MigrationNotice,
};
use crate::commands::reconcile::{
    ReconcileDesktopJsonRequest, ReconcileIssueDto, ReconcileRunSummary,
};
use crate::commands::reconcile_actions::{
    EnqueueReconcileRetryResult, ReconcileOverviewDto, ReconcileWatchScanResult,
    SkippedMissingLocalItem,
};
use crate::commands::settings::{
    NetworkSettings, NetworkSettingsInput, ProxyDiagnostic, ProxySystemSummary, ThemePreference,
};
use crate::commands::telegram::{
    ManualLocalMediaPurgePreview, ManualLocalMediaPurgeResult, TelegramRuntimeProjection,
    TelegramTaskProjection,
};
use crate::commands::telegram_tag_sync::{
    TelegramTagSyncFailure, TelegramTagSyncPreview, TelegramTagSyncReport, TelegramTagSyncRequest,
    TelegramTagSyncSample,
};
use crate::config::{
    CredentialRotationResumePolicy, LogLevel, TelegramConfig, TelegramSettings,
    VerifiedTelegramCapability, WatchConfig,
};
use crate::reconcile_watcher::{
    ReconcileExportDetectedEvent, ReconcileWatchConfig, ReconcileWatchStatus,
};
use crate::updater::{DownloadedUpdateResult, UpdateChannel, UpdateCheckResult};
use crate::watch::{
    RefreshWatchCookiesResult, TriggerWatchNowResult, UpsertWatchTargetRequest, WatchRunDto,
    WatchRunEvent, WatchRuntimeStatus, WatchTargetDto,
};
use ts_rs::{Config, TS};
use xarchive_core::{ReconcileReport, ReconcileRetryCandidate};

#[test]
#[ignore = "run explicitly via desktop/scripts/generate-ts-types.mjs"]
fn export_ts_types() {
    let cfg = Config::from_env();
    TelegramSettings::export_all(&cfg).expect("export TelegramSettings");
    TelegramConfig::export_all(&cfg).expect("export TelegramConfig");
    CredentialRotationResumePolicy::export_all(&cfg)
        .expect("export CredentialRotationResumePolicy");
    VerifiedTelegramCapability::export_all(&cfg).expect("export VerifiedTelegramCapability");
    TelegramRuntimeProjection::export_all(&cfg).expect("export TelegramRuntimeProjection");
    TelegramTaskProjection::export_all(&cfg).expect("export TelegramTaskProjection");
    ManualLocalMediaPurgePreview::export_all(&cfg).expect("export ManualLocalMediaPurgePreview");
    ManualLocalMediaPurgeResult::export_all(&cfg).expect("export ManualLocalMediaPurgeResult");
    NetworkSettings::export_all(&cfg).expect("export NetworkSettings");
    NetworkSettingsInput::export_all(&cfg).expect("export NetworkSettingsInput");
    ProxyDiagnostic::export_all(&cfg).expect("export ProxyDiagnostic");
    ProxySystemSummary::export_all(&cfg).expect("export ProxySystemSummary");
    ThemePreference::export_all(&cfg).expect("export ThemePreference");
    LogLevel::export_all(&cfg).expect("export LogLevel");
    Aria2Installation::export_all(&cfg).expect("export Aria2Installation");
    AppStatus::export_all(&cfg).expect("export AppStatus");
    PortableSetup::export_all(&cfg).expect("export PortableSetup");
    GalleryDlInstallation::export_all(&cfg).expect("export GalleryDlInstallation");
    UpdateChannel::export_all(&cfg).expect("export UpdateChannel");
    UpdateCheckResult::export_all(&cfg).expect("export UpdateCheckResult");
    DownloadedUpdateResult::export_all(&cfg).expect("export DownloadedUpdateResult");
    ListJobsPageRequest::export_all(&cfg).expect("export ListJobsPageRequest");
    TelegramTagSyncRequest::export_all(&cfg).expect("export TelegramTagSyncRequest");
    TelegramTagSyncSample::export_all(&cfg).expect("export TelegramTagSyncSample");
    TelegramTagSyncPreview::export_all(&cfg).expect("export TelegramTagSyncPreview");
    TelegramTagSyncFailure::export_all(&cfg).expect("export TelegramTagSyncFailure");
    TelegramTagSyncReport::export_all(&cfg).expect("export TelegramTagSyncReport");
    MigrationNotice::export_all(&cfg).expect("export MigrationNotice");
    MigrationInspectionResult::export_all(&cfg).expect("export MigrationInspectionResult");
    MigrationImportOutcome::export_all(&cfg).expect("export MigrationImportOutcome");
    ReconcileDesktopJsonRequest::export_all(&cfg).expect("export ReconcileDesktopJsonRequest");
    ReconcileRunSummary::export_all(&cfg).expect("export ReconcileRunSummary");
    ReconcileIssueDto::export_all(&cfg).expect("export ReconcileIssueDto");
    SkippedMissingLocalItem::export_all(&cfg).expect("export SkippedMissingLocalItem");
    EnqueueReconcileRetryResult::export_all(&cfg).expect("export EnqueueReconcileRetryResult");
    ReconcileOverviewDto::export_all(&cfg).expect("export ReconcileOverviewDto");
    ReconcileWatchScanResult::export_all(&cfg).expect("export ReconcileWatchScanResult");
    ReconcileWatchConfig::export_all(&cfg).expect("export ReconcileWatchConfig");
    ReconcileWatchStatus::export_all(&cfg).expect("export ReconcileWatchStatus");
    ReconcileExportDetectedEvent::export_all(&cfg).expect("export ReconcileExportDetectedEvent");
    ReconcileReport::export_all(&cfg).expect("export ReconcileReport");
    ReconcileRetryCandidate::export_all(&cfg).expect("export ReconcileRetryCandidate");
    LibraryPurgePreview::export_all(&cfg).expect("export LibraryPurgePreview");
    LibraryPurgeResult::export_all(&cfg).expect("export LibraryPurgeResult");
    LibraryDeleteResult::export_all(&cfg).expect("export LibraryDeleteResult");
    WatchConfig::export_all(&cfg).expect("export WatchConfig");
    WatchTargetDto::export_all(&cfg).expect("export WatchTargetDto");
    UpsertWatchTargetRequest::export_all(&cfg).expect("export UpsertWatchTargetRequest");
    WatchRunDto::export_all(&cfg).expect("export WatchRunDto");
    WatchRuntimeStatus::export_all(&cfg).expect("export WatchRuntimeStatus");
    WatchRunEvent::export_all(&cfg).expect("export WatchRunEvent");
    TriggerWatchNowResult::export_all(&cfg).expect("export TriggerWatchNowResult");
    RefreshWatchCookiesResult::export_all(&cfg).expect("export RefreshWatchCookiesResult");
}
