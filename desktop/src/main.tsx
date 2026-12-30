import { emitFrontendEvent, installFrontendBootstrap, markReactMounted, setStartupState } from "./bootstrap.ts";
import React, { useEffect, useRef, useState } from "react";
import type { ReactElement } from "react";
import { acceptedRecordSelection, recordImportErrorMessage } from "./lib/record-import.ts";
import { createRoot } from "react-dom/client";
import { invoke } from "@tauri-apps/api/core";
import { applyThemePreference, loadThemePreference } from "./lib/theme.ts";
import {
  configurationExchangeApplyMessage,
  configurationExchangeCancelMessage,
  subscribeExtensionStatusChanged,
} from "./lib/ui-state.ts";
import { open } from "@tauri-apps/plugin-dialog";
import {
  DEFAULT_NOTIFICATION_SETTINGS,
  createCompletionNotifier,
  playNotificationSound,
  shouldSendDesktopToast,
} from "./lib/notifications.ts";
import { buildWatchNotification, listenWatchRunCompleted } from "./lib/watch-api.ts";
import type {
  CompletionNotifier,
  NotificationAudioPayload,
  NotificationSettings,
  ObservableQueuePauseState,
} from "./lib/notifications.ts";
import { Separator } from "./components/ui/separator";
import Icon from "./components/icon.tsx";
import type { IconName } from "./components/icon.tsx";
import ConnectionStatus, { ExtensionConnectionStatus } from "./components/connection-status.tsx";
import type { ComponentBootstrapData } from "./components/connection-status.tsx";
import DashboardPage from "./pages/dashboard-page.tsx";
import BatchesPage from "./pages/batches-page.tsx";
import type {
  AccountBatchSummary,
  BatchControlCommand,
  BatchCreatePayload,
  BatchPrefill,
} from "./pages/batches-page.tsx";
import LibraryPage from "./pages/library-page.tsx";
import SettingsPage from "./pages/settings-page.tsx";
import type { ExtensionStatusDetail, OutputSettings } from "./pages/settings-page.tsx";
import DownloadJobsPage from "./pages/download-jobs-page.tsx";
import type { DownloadJobItem, JobStatusFilter } from "./pages/download-jobs-page.tsx";
import DownloadConfigPage from "./pages/download-config-page.tsx";
import type { DownloaderSettings, ExchangePreview } from "./pages/download-config-page.tsx";
import TelegramPage from "./pages/telegram-page.tsx";
import ReconcilePage from "./pages/reconcile-page.tsx";
import { ArchiveMigrationBanner } from "./components/archive-migration-card.tsx";
import { PageBannerContext } from "./pages/shared.tsx";
import type { RecordAcceptResult, RecordPreviewResult } from "./pages/preview-accept-page.tsx";
import LogsPage from "./pages/logs-page.tsx";
import ErrorBoundary from "./components/error-boundary.tsx";
import type {
  AppStatus,
  Aria2Installation,
  DownloadedUpdateResult,
  GalleryDlInstallation,
  JobDownloadMetrics,
  JobMetrics,
  MigrationImportOutcome,
  MigrationNotice,
  NetworkSettings,
  PagedJobs,
  ProxyDiagnostic,
  ProxySystemSummary,
  ThemePreference,
  UpdateChannel,
  UpdateCheckResult,
} from "./types/generated/index.ts";
import "./style.css";

interface AppErrors {
  status: string;
  jobs: string;
  aria2: string;
  sidecar: string;
  folder: string;
  extension: string;
  [key: string]: string;
}

interface ExchangeApplyResult {
  restart_required?: boolean;
  telegram_token_note?: string | null;
  telegram_token_imported?: boolean;
}

type RecordPreviewWithRevision = RecordPreviewResult & {
  revision?: string;
};

type RecordAcceptCommandResult =
  | { status: "Committed"; accepted: number; identical: number }
  | { status: "Conflicts"; identities: string[] }
  | { status: "RolledBack"; failures: unknown[] }
  | { status: string };

interface DownloadPageState {
  jobs: DownloadJobItem[];
  total: number;
}

interface DispatchNotificationPayload {
  category: "complete" | "attention";
  title: string;
  body: string;
}

interface SidebarProps {
  page: string;
  setPage: (page: string) => void;
  refreshDownloadPage: (offset?: number, statusFilter?: JobStatusFilter) => Promise<PagedJobs | null>;
  openSettingsSection: (key: string) => void;
  status: AppStatus;
  databaseReady: boolean;
  sidecarReady: boolean;
  extension: ExtensionStatusDetail;
  extensionBusy: boolean;
  initialLoad: boolean;
}

interface NavItemProps {
  icon: IconName;
  label: string;
  active: boolean;
  onClick: () => void;
}

installFrontendBootstrap();
setStartupState("entry_module_evaluated");
setStartupState("theme_preference_loading");
if (import.meta.env.VITE_WDIO_E2E === "1") await import("@wdio/tauri-plugin");

let initialThemePreference: ThemePreference = "system";
let initialThemeMessage = "";
const themePreferenceRead = invoke<ThemePreference>("get_theme_preference");
const themePreferenceTimeout = new Promise<never>((_, reject) => {
  window.setTimeout(() => reject(new Error("主题设置读取超时")), 5000);
});
const initialTheme = await loadThemePreference(
  () => Promise.race([themePreferenceRead, themePreferenceTimeout]),
);
initialThemePreference = applyThemePreference(document.documentElement, initialTheme.preference);
initialThemeMessage = initialTheme.message;
setStartupState("theme_preference_loaded");

const initialStatus: AppStatus = { app_name: "XArchive", app_version: "0.7.0-pre1", sidecar: "not_configured", database: "loading", platform: "unknown", archive_root: "loading", gallery_dl_path: null, logs_root: "loading", database_error: null, sidecar_error: null, executor: "idle", download_setup_required: false, logging_level: "info", max_log_files: 5, use_aria2: true, update_channel: "stable" };
const initialAria2: Aria2Installation = { found: false, version: null, path: null, source: null, error: null };
const initialExtension: ExtensionStatusDetail = { files_ready: false, directory: "loading", browser_connection: "unknown", native_host: "unknown", message: "正在检测 Extension 文件。" };

function errorText(label: string, reason: unknown): string { const detail = String(reason || "").trim(); return detail ? `${label}：${detail}` : label; }

function App(): ReactElement {
  const [page, setPage] = useState("dashboard");
  const [themePreference, setThemePreference] = useState<ThemePreference>(initialThemePreference);
  const [themeMessage, setThemeMessage] = useState(initialThemeMessage);
  const [themeBusy, setThemeBusy] = useState(false);
  const [downloadsPage, setDownloadsPage] = useState(0);
  const [jobsStatusFilter, setJobsStatusFilter] = useState<JobStatusFilter>("all");
  const [focusedJobId, setFocusedJobId] = useState("");
  const [expandedSettings, setExpandedSettings] = useState<Record<string, boolean | undefined>>({});
  const [pendingSettingsFocus, setPendingSettingsFocus] = useState("");
  const toggleSettingsSection = (key: string): void => setExpandedSettings((current) => ({ ...current, [key]: !current[key] }));
  const openSettingsSection = (key: string): void => {
    setExpandedSettings((current) => ({ ...current, [key]: true }));
    setPage("settings");
    setPendingSettingsFocus(key);
  };
  useEffect(() => {
    if (page !== "settings" || !pendingSettingsFocus) return;
    const targetKey = pendingSettingsFocus;
    setPendingSettingsFocus("");
    let innerRaf = 0;
    let userScrolled = false;
    let observer: ResizeObserver | null = null;
    let stopTimer = 0;
    const mainPanel = document.querySelector<HTMLElement>(".main-panel");
    const alignTarget = (behavior: ScrollBehavior): boolean => {
      const section = document.getElementById(`${targetKey}-settings`);
      if (!section) return false;
      if (mainPanel) {
        const topbar = mainPanel.querySelector<HTMLElement>(".topbar");
        const topOffset = topbar ? topbar.getBoundingClientRect().bottom + 12 : 68;
        const delta = section.getBoundingClientRect().top - topOffset;
        const targetTop = Math.max(0, mainPanel.scrollTop + delta);
        mainPanel.scrollTo({ top: targetTop, behavior });
      } else {
        section.scrollIntoView({ block: "start", behavior });
      }
      return true;
    };
    const cancelRealign = (): void => {
      userScrolled = true;
      observer?.disconnect();
      observer = null;
    };
    mainPanel?.addEventListener("wheel", cancelRealign, { passive: true, once: true });
    mainPanel?.addEventListener("pointerdown", cancelRealign, { passive: true, once: true });
    window.addEventListener("keydown", cancelRealign, { passive: true, once: true });
    const outerRaf = window.requestAnimationFrame(() => {
      innerRaf = window.requestAnimationFrame(() => {
        const section = document.getElementById(`${targetKey}-settings`);
        if (!section) return;
        alignTarget("smooth");
        (section.querySelector<HTMLElement>(".settings-panel-toggle") || section).focus({ preventScroll: true });
        const layout = mainPanel?.querySelector<HTMLElement>(".settings-layout");
        if (layout && typeof ResizeObserver !== "undefined") {
          observer = new ResizeObserver(() => {
            if (!userScrolled) alignTarget("auto");
          });
          observer.observe(layout);
          stopTimer = window.setTimeout(() => {
            observer?.disconnect();
            observer = null;
          }, 650);
        }
      });
    });
    return () => {
      window.cancelAnimationFrame(outerRaf);
      if (innerRaf) window.cancelAnimationFrame(innerRaf);
      if (stopTimer) window.clearTimeout(stopTimer);
      observer?.disconnect();
      mainPanel?.removeEventListener("wheel", cancelRealign);
      mainPanel?.removeEventListener("pointerdown", cancelRealign);
      window.removeEventListener("keydown", cancelRealign);
    };
  }, [page, pendingSettingsFocus]);
  const [status, setStatus] = useState<AppStatus>(initialStatus); const [jobs, setJobs] = useState<DownloadJobItem[]>([]); const [metrics, setMetrics] = useState<JobMetrics>({ total: 0, active: 0, downloading: 0, pushing: 0, completed: 0, failed: 0 }); const [aria2, setAria2] = useState<Aria2Installation>(initialAria2); const [aria2CustomPath, setAria2CustomPath] = useState(""); const [aria2PathBusy, setAria2PathBusy] = useState(false); const [aria2PathMessage, setAria2PathMessage] = useState(""); const [sidecarPath, setSidecarPath] = useState(""); const [galleryDlPath, setGalleryDlPath] = useState(""); const [, setGalleryDlMessage] = useState(""); const [, setGalleryDlBusy] = useState(false); const [cookiesFilePath, setCookiesFilePath] = useState(""); const [cookiesFileBusy, setCookiesFileBusy] = useState(false); const [cookiesFileMessage, setCookiesFileMessage] = useState(""); const [copied, setCopied] = useState(""); const [extension, setExtension] = useState<ExtensionStatusDetail>(initialExtension);
  const [errors, setErrors] = useState<AppErrors>({ status: "", jobs: "", aria2: "", sidecar: "", folder: "", extension: "" }); const [busy, setBusy] = useState(false); const [aria2Busy, setAria2Busy] = useState(false); const [extensionBusy, setExtensionBusy] = useState(false); const [folderBusy, setFolderBusy] = useState(false); const [setupBusy, setSetupBusy] = useState(false); const [settingsBusy, setSettingsBusy] = useState(false); const [settingsMessage, setSettingsMessage] = useState(""); const [loggingLevel, setLoggingLevel] = useState("info"); const [maxLogFiles, setMaxLogFiles] = useState<string | number>(5); const [initialLoad, setInitialLoad] = useState(true);
  const [archiveBusy, setArchiveBusy] = useState(false); const [, setArchiveMessage] = useState("");
  const [recordsJson, setRecordsJson] = useState("");
  const [archiveRoot, setArchiveRoot] = useState("");
  const [previewResult, setPreviewResult] = useState<RecordPreviewWithRevision | null>(null);
  const [acceptResult, setAcceptResult] = useState<RecordAcceptResult | null>(null);
  const [previewBusy, setPreviewBusy] = useState(false);
  const [acceptBusy, setAcceptBusy] = useState(false);
  const [previewMessage, setPreviewMessage] = useState("");
  const [acceptMessage, setAcceptMessage] = useState("");
  const [proxySettings, setProxySettings] = useState<NetworkSettings | null>(null); const [proxyMode, setProxyMode] = useState<string | undefined>(undefined); const [proxyValue, setProxyValue] = useState(""); const [proxyBusy, setProxyBusy] = useState(false); const [proxyMessage, setProxyMessage] = useState(""); const [proxyRoute, setProxyRoute] = useState<ProxyDiagnostic | null>(null); const [proxySystem, setProxySystem] = useState<ProxySystemSummary | null>(null); const [proxyDiagnoseUrl, setProxyDiagnoseUrl] = useState("https://api.telegram.org");
  const [bootstrap, setBootstrap] = useState<ComponentBootstrapData | null>(null);
  const [pendingBatchPrefill, setPendingBatchPrefill] = useState<BatchPrefill | null>(null);
  const [updateInfo, setUpdateInfo] = useState<UpdateCheckResult | null>(null);
  const [updateChannel, setUpdateChannel] = useState<UpdateChannel>("stable");
  const [updateChannelBusy, setUpdateChannelBusy] = useState(false);
  const [updateChecking, setUpdateChecking] = useState(false);
  const [updateDownloading, setUpdateDownloading] = useState(false);
  const [updateDownloaded, setUpdateDownloaded] = useState<DownloadedUpdateResult | null>(null);
  const [updateMessage, setUpdateMessage] = useState("");
  const [notificationSettings, setNotificationSettings] = useState<NotificationSettings>(DEFAULT_NOTIFICATION_SETTINGS);
  const [savedNotificationSettings, setSavedNotificationSettings] = useState<NotificationSettings>(DEFAULT_NOTIFICATION_SETTINGS);
  const [notificationBusy, setNotificationBusy] = useState(false);
  const [notificationMessage, setNotificationMessage] = useState("");
  const notificationDirty = JSON.stringify(notificationSettings) !== JSON.stringify(savedNotificationSettings);
  const notificationSettingsRef = useRef<NotificationSettings>(notificationSettings);
  useEffect(() => {
    notificationSettingsRef.current = notificationSettings;
  }, [notificationSettings]);
  const dispatchNotificationRef = useRef<((payload: DispatchNotificationPayload) => void) | null>(null);
  const completionNotifierRef = useRef<CompletionNotifier | null>(null);
  if (!completionNotifierRef.current) {
    const dispatchNotification = ({ category, title, body }: DispatchNotificationPayload): void => {
      const cfg = notificationSettingsRef.current || DEFAULT_NOTIFICATION_SETTINGS;
      if (category === "complete" && !cfg.notify_on_complete) return;
      if (category === "attention" && !cfg.notify_on_attention) return;
      if (cfg.sound_enabled) {
        void playNotificationSound(cfg, {
          invoke: (cmd, args) => invoke<NotificationAudioPayload>(cmd, args),
          onFallback: (msg) => setNotificationMessage(msg),
        }).catch(() => {});
      }
      const focused = typeof document !== "undefined" && typeof document.hasFocus === "function" && document.hasFocus();
      if (shouldSendDesktopToast(cfg, focused)) {
        void invoke("send_desktop_notification", { title, body }).catch(() => {});
      }
    };
    dispatchNotificationRef.current = dispatchNotification;
    completionNotifierRef.current = createCompletionNotifier({
      debounceMs: 3000,
      onFlush: (count) => {
        dispatchNotification({
          category: "complete",
          title: "XArchive 归档完成",
          body: `已完成 ${count} 条推文归档`,
        });
      },
      onBatchComplete: (batch) => {
        dispatchNotification({
          category: "complete",
          title: "XArchive 账号批次完成",
          body: `账号 @${batch.username || batch.batch_id} 批次已完成`,
        });
      },
      onAttention: ({ title, body }) => {
        dispatchNotification({
          category: "attention",
          title,
          body,
        });
      },
    });
  }
  useEffect(() => () => completionNotifierRef.current?.dispose?.(), []);
  useEffect(() => {
    let disposed = false;
    let unlisten: (() => void) | null = null;
    void listenWatchRunCompleted((event) => {
      if (disposed) return;
      const notification = buildWatchNotification(event);
      if (notification) {
        dispatchNotificationRef.current?.(notification);
      }
    }).then((dispose) => {
      if (disposed) dispose();
      else unlisten = dispose;
    });
    return () => {
      disposed = true;
      unlisten?.();
    };
  }, []);
  useEffect(() => {
    const root = document.documentElement;
    applyThemePreference(root, themePreference);
  }, [themePreference]);
  const [downloaderSettings, setDownloaderSettings] = useState<DownloaderSettings>({ gallery_dl_json: "[]", aria2_json: "[]" });
  const [downloaderSettingsBusy, setDownloaderSettingsBusy] = useState(false);
  const [downloaderSettingsMessage, setDownloaderSettingsMessage] = useState("");
  const [downloadPageData, setDownloadPageData] = useState<DownloadPageState>({ jobs: [], total: 0 });
  const [downloadPageLoading, setDownloadPageLoading] = useState(false);
  const [downloadPageError, setDownloadPageError] = useState("");
  const [jobDetails, setJobDetails] = useState<Record<string, JobDownloadMetrics | undefined>>({});
  const [batches, setBatches] = useState<AccountBatchSummary[]>([]); const [batchesLoading, setBatchesLoading] = useState(true); const [batchBusy, setBatchBusy] = useState(false); const [batchError, setBatchError] = useState(""); const [outputSettings, setOutputSettings] = useState<OutputSettings>({ naming_mode: "original", filename_template: "", export_json: true, export_yaml: true }); const [savedOutputSettings, setSavedOutputSettings] = useState<OutputSettings>({ naming_mode: "original", filename_template: "", export_json: true, export_yaml: true }); const [outputSettingsBusy, setOutputSettingsBusy] = useState(false); const [outputSettingsMessage, setOutputSettingsMessage] = useState("");
  const outputSettingsDirty = JSON.stringify(outputSettings) !== JSON.stringify(savedOutputSettings);
  const [exchangeDocument, setExchangeDocument] = useState("");
  const [exchangeBusy, setExchangeBusy] = useState(false);
  const [exchangeMessage, setExchangeMessage] = useState("");
  const [exchangePreview, setExchangePreview] = useState<ExchangePreview | null>(null);
  const [exchangeIncludeSecrets, setExchangeIncludeSecrets] = useState(false);
  // Each apply attempt carries an id. A cancel acknowledgement may arrive after
  // the apply already finished, and it must not overwrite the terminal result
  // ("applied" / "cancelled, nothing written" / "failed") with "cancel
  // requested". Only the attempt that is still current may update the message.
  const exchangeAttempt = useRef(0);
  const exchangeSettled = useRef(false);
  const exportExchange = (): void => { setExchangeBusy(true); setExchangeMessage(""); invoke<string>("export_configuration_exchange", { includeSecrets: exchangeIncludeSecrets }).then((raw) => { setExchangeDocument(raw); setExchangePreview(null); setExchangeMessage(exchangeIncludeSecrets ? "已导出当前配置（含 Telegram Bot Token 明文，请妥善保管）；目标机器粘贴后可预览并应用。" : "已导出当前配置；目标机器粘贴后可预览并应用。"); }).catch((reason: unknown) => setExchangeMessage(`导出失败：${String(reason)}`)).finally(() => setExchangeBusy(false)); };
  const previewExchange = (): void => { setExchangeBusy(true); setExchangeMessage(""); invoke<ExchangePreview>("preview_configuration_exchange", { document: exchangeDocument }).then((preview) => { setExchangePreview(preview); setExchangeMessage(preview.has_telegram_bot_token ? "预览完成（检测到 Telegram Bot Token）；勾选下方开关后应用可同步写入系统凭据库。" : "预览完成；应用前不会修改本机配置。"); }).catch((reason: unknown) => { setExchangePreview(null); setExchangeMessage(`预览失败：${String(reason)}`); }).finally(() => setExchangeBusy(false)); };
  const applyExchange = (): void => { if (!exchangePreview) return; const attempt = exchangeAttempt.current + 1; exchangeAttempt.current = attempt; exchangeSettled.current = false; setExchangeBusy(true); setExchangeMessage("等待写入…"); invoke<ExchangeApplyResult>("apply_configuration_exchange", { document: exchangeDocument, expectedRevision: exchangePreview.revision, importSecrets: exchangeIncludeSecrets }).then((result) => { if (exchangeAttempt.current !== attempt) return; exchangeSettled.current = true; setExchangePreview(null); if (result.telegram_token_note) { setExchangeMessage(result.telegram_token_note); } else if (result.telegram_token_imported) { setExchangeMessage(result.restart_required ? "配置已写入并激活 Bot Token；部分设置需要重启应用后生效。" : "配置已写入并同步激活 Telegram Bot Token。"); } else { setExchangeMessage(result.restart_required ? "配置已写入；部分设置需要重启应用后生效。" : "配置已写入并生效。"); } }).catch((reason: unknown) => { if (exchangeAttempt.current !== attempt) return; exchangeSettled.current = true; setExchangeMessage(configurationExchangeApplyMessage(reason)); }).finally(() => { if (exchangeAttempt.current === attempt) setExchangeBusy(false); }); };
  const cancelExchange = (): void => { const attempt = exchangeAttempt.current; invoke("cancel_configuration_exchange").then(() => { const message = configurationExchangeCancelMessage({ attempt, currentAttempt: exchangeAttempt.current, settled: exchangeSettled.current }); if (message) setExchangeMessage(message); }).catch((reason: unknown) => setExchangeMessage(`取消失败：${String(reason)}`)); };

  const previewImport = (): void => { setPreviewBusy(true); setPreviewMessage(""); setPreviewResult(null); setAcceptResult(null); invoke<RecordPreviewWithRevision>("preview_record_import", { recordsJson, archiveRoot }).then((result) => { setPreviewResult(result); setPreviewMessage(`预览完成：${result.entries.length} 条记录，${result.entries.filter((e) => e.verdict === "accept").length} 条可接受。`); }).catch((reason: unknown) => { setPreviewResult(null); setPreviewMessage(`预览失败：${String(reason)}`); }).finally(() => setPreviewBusy(false)); };

  const acceptImport = (selectedIndices: number[]): void => {
    if (!previewResult) return;
    const accepted = acceptedRecordSelection(previewResult, selectedIndices);
    if (accepted.length === 0) return;
    setAcceptBusy(true);
    setAcceptMessage("");
    invoke<RecordAcceptCommandResult>("accept_record_import", { recordsJson, acceptedJson: JSON.stringify(accepted), tweetId: "", archiveDirectory: archiveRoot, expectedRevision: previewResult.revision })
      .then((result) => {
        let status = "unknown";
        let acceptedCount = 0;
        let identicalCount = 0;
        let identities: string[] = [];
        let failures: unknown[] = [];
        if (result.status === "Committed" && "accepted" in result) {
          status = "committed";
          acceptedCount = result.accepted;
          identicalCount = result.identical;
        } else if (result.status === "Conflicts" && "identities" in result) {
          status = "conflicts";
          identities = result.identities;
        } else if (result.status === "RolledBack" && "failures" in result) {
          status = "rolled_back";
          failures = result.failures;
        }
        setAcceptResult({ status, accepted: acceptedCount, identical: identicalCount, identities, failures });
        setAcceptMessage(status === "committed" ? `已提交：${acceptedCount} 条接受，${identicalCount} 条相同（无变更）` : status === "conflicts" ? `冲突，未提交：${identities.join(", ")}` : `回滚：${failures.length} 条失败`);
      }).catch((reason: unknown) => {
        setAcceptResult(null);
        setAcceptMessage(recordImportErrorMessage(reason));
      }).finally(() => setAcceptBusy(false));
  };

  const setError = (key: string, label: string, reason: unknown): void => setErrors((current) => ({ ...current, [key]: errorText(label, reason) })); const clearError = (key: string): void => setErrors((current) => ({ ...current, [key]: "" }));
  const refreshStatus = (): Promise<void> => { clearError("status"); return invoke<AppStatus>("get_app_status").then((next) => { setStatus(next); setLoggingLevel(next.logging_level || "info"); setMaxLogFiles(next.max_log_files || 5); if (next.update_channel) setUpdateChannel(next.update_channel); }).catch((reason: unknown) => setError("status", "系统状态加载失败", reason)); };
  const refreshJobs = (): Promise<void> => { clearError("jobs"); return Promise.all([invoke<DownloadJobItem[]>("list_jobs", { limit: 20 }), invoke<JobMetrics>("get_job_metrics"), invoke<ObservableQueuePauseState | null>("get_queue_pause_state").catch(() => null)]).then(([nextJobs, nextMetrics, pauseState]) => { setJobs(nextJobs); setMetrics(nextMetrics); completionNotifierRef.current?.observeJobs?.(nextJobs); if (pauseState) completionNotifierRef.current?.observeQueuePause?.(pauseState); }).catch((reason: unknown) => setError("jobs", "任务列表加载失败", reason)); };
  const refreshDownloadPage = (offset = downloadsPage * 20, statusFilter: JobStatusFilter = jobsStatusFilter): Promise<PagedJobs | null> => {
    setDownloadPageLoading(true);
    setDownloadPageError("");
    const filterParam = statusFilter && statusFilter !== "all" ? statusFilter : null;
    return Promise.all([
      invoke<PagedJobs>("list_jobs_page", { request: { offset, limit: 20, status_filter: filterParam } }),
      invoke<JobMetrics>("get_job_metrics").catch(() => null),
    ])
      .then(([result, nextMetrics]) => {
        setDownloadPageData(result);
        if (result.download_metrics) {
          setJobDetails((current) => ({ ...current, ...result.download_metrics }));
        }
        if (nextMetrics) setMetrics(nextMetrics);
        return result;
      })
      .catch((reason: unknown) => { setDownloadPageError(`下载任务加载失败：${String(reason)}`); return null; })
      .finally(() => setDownloadPageLoading(false));
  };
  const openJobsWithFilter = (statusFilter: JobStatusFilter = "all"): void => {
    setJobsStatusFilter(statusFilter);
    setDownloadsPage(0);
    setFocusedJobId("");
    setPage("downloads");
    void refreshDownloadPage(0, statusFilter);
    void refreshJobs();
  };
  const loadJobDetail = (jobId: string): void => {
    if (!jobId) return;
    void invoke<JobDownloadMetrics | null>("get_job_download_metrics", { jobId })
      .then((detail) => {
        setJobDetails((current) => ({ ...current, [jobId]: detail || undefined }));
      })
      .catch(() => {});
  };
  const openDownloadJob = (jobId: string, _summaryIndex = -1): void => {
    setJobsStatusFilter("all");
    setFocusedJobId(jobId);
    setPage("downloads");
    setDownloadPageError("");
    void (async () => {
      try {
        const historyIndex = await invoke<number | null>("get_job_history_index", { jobId });
        if (historyIndex == null) {
          setDownloadPageError("任务已不在当前记录中，请刷新后重试。");
          return;
        }
        const targetPage = Math.floor(historyIndex / 20);
        const result = await invoke<PagedJobs>("list_jobs_page", { request: { offset: targetPage * 20, limit: 20, status_filter: null } });
        setDownloadsPage(targetPage);
        setDownloadPageData(result);
        if (result.download_metrics) {
          setJobDetails((current) => ({ ...current, ...result.download_metrics }));
        }
        if (!result.jobs.some((job) => job.job_id === jobId)) {
          setDownloadPageError("任务列表已变化，请刷新后重试。");
          return;
        }
        const detail = await invoke<JobDownloadMetrics | null>("get_job_download_metrics", { jobId });
        setJobDetails((current) => ({ ...current, [jobId]: detail || undefined }));
      } catch (reason: unknown) {
        setDownloadPageError(`任务详情加载失败：${String(reason)}`);
      }
    })();
  };
  const loadBatches = (showLoading: boolean): Promise<void> => { if (showLoading) { setBatchesLoading(true); clearError("batches"); } return invoke<AccountBatchSummary[]>("list_account_batches", { limit: 20 }).then((nextBatches) => { setBatches(nextBatches); completionNotifierRef.current?.observeBatches?.(nextBatches); }).catch((reason: unknown) => setBatchError(`账号批次加载失败：${String(reason)}`)).finally(() => { if (showLoading) setBatchesLoading(false); }); };
  const refreshBatches = (): Promise<void> => loadBatches(true);
  const refreshBatchesInBackground = (): Promise<void> => loadBatches(false);
  const refreshOutputSettings = (): Promise<void> => invoke<OutputSettings>("get_metadata_output_settings").then((loaded) => { setOutputSettings(loaded); setSavedOutputSettings(loaded); }).catch((reason: unknown) => setBatchError(`输出设置加载失败：${String(reason)}`));
  const refreshNotificationSettings = (): Promise<void> => invoke<Partial<NotificationSettings> | null>("get_notification_settings").then((cfg) => { const normalized = { ...DEFAULT_NOTIFICATION_SETTINGS, ...(cfg || {}) }; setNotificationSettings(normalized); setSavedNotificationSettings(normalized); }).catch(() => {});
  const saveNotificationSettings = (next: NotificationSettings = notificationSettings): Promise<void> => {
    setNotificationBusy(true);
    setNotificationMessage("");
    return invoke<Partial<NotificationSettings> | null>("save_notification_settings", { settings: next })
      .then((saved) => {
        const normalized = { ...DEFAULT_NOTIFICATION_SETTINGS, ...(saved || {}) };
        setNotificationSettings(normalized);
        setSavedNotificationSettings(normalized);
        setNotificationMessage("通知与提醒设置已保存。");
      })
      .catch((reason: unknown) => setNotificationMessage(`保存失败：${String(reason)}`))
      .finally(() => setNotificationBusy(false));
  };
  const chooseNotificationAudio = (): Promise<void> => open({ multiple: false, directory: false, filters: [{ name: "Audio", extensions: ["wav", "mp3", "ogg"] }] }).then((path) => {
    if (typeof path !== "string") return;
    setNotificationSettings((current) => ({ ...current, sound_source: "custom", custom_sound_path: path }));
    setNotificationMessage("已选择自定义音频文件，点击保存生效。");
  });
  const testNotificationSound = async (): Promise<void> => {
    setNotificationMessage("");
    try {
      const res = await playNotificationSound(notificationSettings, {
        invoke: (cmd, args) => invoke<NotificationAudioPayload>(cmd, args),
        forcePlay: true,
        onFallback: (msg) => setNotificationMessage(msg),
      });
      if (!res.fallbackMessage) {
        setNotificationMessage(res.mode === "custom" ? "正在播放自定义提示音。" : "已播放内置提示音。");
      }
    } catch (reason: unknown) {
      const detail = reason instanceof Error ? reason.message : String(reason);
      setNotificationMessage(`试听失败：${detail}`);
    }
  };
  const sendTestNotification = (): void => {
    setNotificationMessage("");
    invoke("send_desktop_notification", {
      title: "XArchive 测试提醒",
      body: "已完成 3 条推文归档（测试通知）",
    })
      .then(() => setNotificationMessage("已发送测试系统通知。"))
      .catch((reason: unknown) => setNotificationMessage(`发送测试提醒失败：${String(reason)}`));
  };
  const saveOutputSettings = (): void => { setOutputSettingsBusy(true); setOutputSettingsMessage(""); invoke<OutputSettings>("save_metadata_output_settings", { settings: outputSettings }).then((saved) => { setOutputSettings(saved); setSavedOutputSettings(saved); setOutputSettingsMessage("设置已保存；新任务将固定使用此快照。"); }).catch((reason: unknown) => setOutputSettingsMessage(`保存失败：${String(reason)}`)).finally(() => setOutputSettingsBusy(false)); };
  const refreshDownloaderSettings = (): Promise<void> => invoke<DownloaderSettings>("get_downloader_argument_settings").then(setDownloaderSettings).catch((reason: unknown) => setDownloaderSettingsMessage(`参数设置加载失败：${String(reason)}`));
  const saveDownloaderSettings = (): void => { setDownloaderSettingsBusy(true); setDownloaderSettingsMessage(""); invoke<DownloaderSettings>("save_downloader_argument_settings", { settings: downloaderSettings }).then(setDownloaderSettings).then(() => setDownloaderSettingsMessage("参数已保存；新任务/批次将固定快照。")).catch((reason: unknown) => setDownloaderSettingsMessage(`保存失败：${String(reason)}`)).finally(() => setDownloaderSettingsBusy(false)); };
  const createBatch = (request: BatchCreatePayload): Promise<void> => { setBatchBusy(true); setBatchError(""); return invoke("create_account_batch", { request }).then(() => refreshBatches()).catch((reason: unknown) => setBatchError(`账号批次创建失败：${String(reason)}`)).finally(() => setBatchBusy(false)); };
  const controlBatch = (batchId: string, command: BatchControlCommand): Promise<void> => { setBatchBusy(true); setBatchError(""); return invoke(command, { batchId }).then(() => refreshBatches()).catch((reason: unknown) => setBatchError(`账号批次操作失败：${String(reason)}`)).finally(() => setBatchBusy(false)); };
  const refreshAria2 = (): Promise<void> => { clearError("aria2"); return invoke<Aria2Installation>("detect_aria2").then(setAria2).catch((reason: unknown) => setError("aria2", "aria2 状态加载失败", reason)); };
  const refreshExtension = (): Promise<void> => { setExtensionBusy(true); clearError("extension"); return invoke<ExtensionStatusDetail>("get_extension_status").then(setExtension).catch((reason: unknown) => setError("extension", "Extension 状态加载失败", reason)).finally(() => setExtensionBusy(false)); };
  const manageNativeHost = (command: "register_native_host" | "unregister_native_host"): Promise<void> => { setExtensionBusy(true); clearError("extension"); return invoke<ExtensionStatusDetail>(command).then(setExtension).catch((reason: unknown) => setError("extension", "Native Host 注册操作失败", reason)).finally(() => setExtensionBusy(false)); };
  const refreshBootstrap = (): Promise<void> => invoke<ComponentBootstrapData>("get_component_bootstrap_status").then(setBootstrap).catch(() => setBootstrap(null));
  const loadSidecarPath = (): Promise<void> => invoke<string>("get_sidecar_path").then((path) => invoke<GalleryDlInstallation>("validate_gallery_dl_path", { path }).then((result) => { if (result.found) { setSidecarPath(result.path || path); setGalleryDlPath(result.path || path); } else { setSidecarPath(""); setGalleryDlPath(""); } })).catch(() => { setSidecarPath(""); setGalleryDlPath(""); });
  const loadCookiesFilePath = (): Promise<void> => invoke<string | null>("get_cookies_file_path").then((path) => setCookiesFilePath(path || "")).catch(() => setCookiesFilePath(""));
  useEffect(() => {
    emitFrontendEvent("initial_ipc_started");
    Promise.allSettled([refreshStatus(), refreshJobs(), refreshDownloadPage(0), refreshAria2(), refreshExtension(), refreshBootstrap(), loadSidecarPath(), loadCookiesFilePath(), refreshBatches(), refreshProxy(), refreshOutputSettings(), refreshDownloaderSettings(), refreshNotificationSettings(), refreshMigrationNotice()])
      .finally(() => { setInitialLoad(false); emitFrontendEvent("initial_ipc_settled"); });
  }, []);
  useEffect(() => {
    let disposed = false;
    let unlisten: (() => void) | null = null;
    void subscribeExtensionStatusChanged(() => {
      if (!disposed) {
        void refreshExtension();
      }
    }).then((fn) => {
      if (disposed) fn();
      else unlisten = fn;
    });
    return () => {
      disposed = true;
      unlisten?.();
    };
  }, []);
  useEffect(() => {
    // Browser/Native Host submissions do not originate in this React tree. A
    // bounded local poll discovers them without requiring a manual refresh and
    // stops on unmount; both commands are read-only SQLite projections.
    const interval = window.setInterval(() => {
      void refreshJobs();
      void refreshBatchesInBackground();
      void invoke<BatchPrefill | null>("take_pending_account_batch")
        .then((intent) => {
          if (intent?.username) {
            setPendingBatchPrefill(intent);
            setPage("batches");
          }
        })
        .catch(() => {});
    }, 1500);
    return () => window.clearInterval(interval);
  }, []);
  const [migrationNotice, setMigrationNotice] = useState<Pick<MigrationNotice, "kind" | "snapshot_id" | "summary_text"> | null>(null);
  const [migrationBannerBusy, setMigrationBannerBusy] = useState(false);
  const refreshMigrationNotice = (): Promise<void> => invoke<MigrationNotice | null>("get_archive_migration_notice").then((next) => setMigrationNotice(next || null)).catch(() => {});
  const dismissMigrationNotice = (ignoreSnapshot = false): void => {
    setMigrationBannerBusy(true);
    invoke("dismiss_archive_migration_notice", { ignoreSnapshot })
      .then(() => setMigrationNotice(null))
      .catch(() => setMigrationNotice(null))
      .finally(() => setMigrationBannerBusy(false));
  };
  const mergeMigrationNotice = (): void => {
    setMigrationBannerBusy(true);
    invoke<MigrationImportOutcome>("import_archive_migration_snapshot", { directory: null })
      .then((outcome) => {
        setMigrationNotice({
          kind: "auto_imported",
          snapshot_id: outcome.report?.snapshot_id || "",
          summary_text: outcome.telegram_token_note || outcome.summary_text || "迁移快照已合并导入。",
        });
        return refreshAll();
      })
      .catch((reason: unknown) => setError("status", "迁移快照导入失败", reason))
      .finally(() => setMigrationBannerBusy(false));
  };
  const refreshAll = (): Promise<PromiseSettledResult<unknown>[]> => Promise.allSettled([refreshStatus(), refreshJobs(), refreshDownloadPage(), refreshAria2(), refreshExtension(), refreshBootstrap(), refreshBatches(), refreshProxy(), refreshOutputSettings(), refreshMigrationNotice()]);
  const runSidecar = (command: "start_sidecar" | "stop_sidecar"): void => { setBusy(true); clearError("sidecar"); invoke(command).then(() => Promise.all([refreshStatus(), refreshJobs()])).catch((reason: unknown) => setError("sidecar", "Sidecar 操作失败", reason)).finally(() => setBusy(false)); };
  const downloadAria2 = (): void => { setAria2Busy(true); clearError("aria2"); invoke("download_aria2", { version: "" }).then(refreshAria2).catch((reason: unknown) => setError("aria2", "aria2 安装失败", reason)).finally(() => setAria2Busy(false)); };
  const copyPath = (key: string, value: string): void => { if (!value) return; clearError(key); invoke("copy_text_to_clipboard", { text: String(value) }).then(() => { setCopied(key); window.setTimeout(() => setCopied((current) => (current === key ? "" : current)), 1600); }).catch((reason: unknown) => setError(key, "复制失败", reason)); };
  const checkAria2Path = (): void => { const value = aria2CustomPath.trim(); if (!value) { setAria2PathMessage("请输入 aria2c 可执行文件路径。"); return; } setAria2PathBusy(true); setAria2PathMessage(""); invoke<Aria2Installation>("validate_aria2_path", { path: value }).then((result) => setAria2PathMessage(result.found ? "路径有效。" : result.error || "路径无效。")).catch((reason: unknown) => setAria2PathMessage(`校验失败：${String(reason)}`)).finally(() => setAria2PathBusy(false)); };
  const chooseExecutable = (setter: (path: string) => void, messageSetter: (msg: string) => void, extensions: string[]): void => { open({ multiple: false, directory: false, filters: [{ name: "Executable", extensions }] }).then((path) => { if (typeof path === "string") { setter(path); messageSetter(""); } }); };
  const saveAria2Path = (): void => { const value = aria2CustomPath.trim(); if (!value) { setAria2PathMessage("请选择 aria2c 可执行文件。"); return; } setAria2PathBusy(true); setAria2PathMessage(""); invoke<Aria2Installation>("save_aria2_path", { path: value }).then((result) => { setAria2(result); setAria2CustomPath(result.path || value); setAria2PathMessage("aria2 路径已保存。"); }).catch((reason: unknown) => setAria2PathMessage(`保存失败：${String(reason)}`)).finally(() => setAria2PathBusy(false)); };
  const chooseGalleryDl = (): Promise<void> => open({ multiple: false, directory: false, filters: [{ name: "Executable", extensions: ["exe", "py"] }] }).then((path) => { if (typeof path !== "string") return; setGalleryDlPath(path); setGalleryDlBusy(true); setGalleryDlMessage(""); invoke<GalleryDlInstallation>("save_gallery_dl_path", { path }).then((result) => { const savedPath = result.path || path; setGalleryDlPath(savedPath); setSidecarPath(savedPath); setGalleryDlMessage(`已检测到 gallery-dl v${result.version || "未知"}，路径已保存。`); }).catch((reason: unknown) => { setGalleryDlPath(""); setSidecarPath(""); setGalleryDlMessage(`校验失败，请重新选择：${String(reason)}`); }).finally(() => setGalleryDlBusy(false)); });
  void chooseGalleryDl;
  const chooseCookiesFile = (): Promise<void> => open({ multiple: false, directory: false, filters: [{ name: "Cookies", extensions: ["txt"] }] }).then((path) => { if (typeof path !== "string") return; setCookiesFileBusy(true); setCookiesFileMessage(""); invoke<string | null>("save_cookies_file_path", { path }).then((saved) => { setCookiesFilePath(saved || ""); setCookiesFileMessage("cookies.txt 路径已保存。"); }).catch((reason: unknown) => setCookiesFileMessage(`保存失败：${String(reason)}`)).finally(() => setCookiesFileBusy(false)); });
  const clearCookiesFile = (): void => { setCookiesFileBusy(true); setCookiesFileMessage(""); invoke("save_cookies_file_path", { path: "" }).then(() => { setCookiesFilePath(""); setCookiesFileMessage("已清除 cookies.txt 路径。"); }).catch((reason: unknown) => setCookiesFileMessage(`清除失败：${String(reason)}`)).finally(() => setCookiesFileBusy(false)); };
  const chooseAria2 = (): void => chooseExecutable(setAria2CustomPath, setAria2PathMessage, ["exe"]);
  const openFolder = (command: string, key: string, label: string): void => { setFolderBusy(true); clearError(key); invoke(command).catch((reason: unknown) => setError(key, label, reason)).finally(() => setFolderBusy(false)); };
  const chooseArchiveDirectory = async (): Promise<void> => { setArchiveBusy(true); setArchiveMessage(""); try { const path = await open({ multiple: false, directory: true }); if (typeof path !== "string") return; const next = await invoke<AppStatus>("set_archive_directory", { directory: path }); setStatus(next); setArchiveMessage(`归档目录已更新为 ${next.archive_root}。已有文件未移动。`); void refreshMigrationNotice(); } catch (reason: unknown) { setArchiveMessage(`归档目录更新失败：${String(reason)}`); } finally { setArchiveBusy(false); } };
  const completeSetup = (choice: "portable" | "system_downloads"): void => { setSetupBusy(true); invoke("complete_download_setup", { choice }).then(() => Promise.all([refreshStatus(), refreshJobs(), refreshMigrationNotice()])).catch((reason: unknown) => setError("status", "下载目录设置失败", reason)).finally(() => setSetupBusy(false)); };
  const saveSettings = (): void => { const parsed = Number(maxLogFiles); if (!Number.isInteger(parsed) || parsed < 1 || parsed > 100) { setSettingsMessage("最大日志文件数必须是 1–100 之间的整数。"); return; } setSettingsBusy(true); setSettingsMessage(""); invoke<AppStatus>("save_application_settings", { settings: { logging_level: loggingLevel, max_log_files: parsed } }).then((next) => { setStatus(next); setSettingsMessage("设置已保存。"); }).catch((reason: unknown) => setSettingsMessage(`设置保存失败：${String(reason)}`)).finally(() => setSettingsBusy(false)); };
  const saveThemePreference = (theme: ThemePreference): void => {
    const previous = themePreference;
    setThemePreference(theme);
    setThemeBusy(true);
    setThemeMessage("");
    invoke<ThemePreference>("save_theme_preference", { theme })
      .then((saved) => { setThemePreference(saved); setThemeMessage("主题设置已保存。"); })
      .catch((reason: unknown) => { setThemePreference(previous); setThemeMessage(`主题设置保存失败：${String(reason)}`); })
      .finally(() => setThemeBusy(false));
  };
  const databaseReady = status.database === "ready"; const sidecarReady = status.sidecar === "ready"; const isWindows = (status.platform || "").toLowerCase().includes("windows");
  const refreshProxy = (): Promise<unknown> => Promise.all([invoke<NetworkSettings>("get_network_settings").then((next) => { setProxySettings(next); setProxyMode(next.proxy_mode); }), invoke<ProxySystemSummary>("get_system_proxy_status").then(setProxySystem)]).catch((reason: unknown) => setProxyMessage(`代理设置加载失败：${String(reason)}`));
  const saveProxy = (): void => { setProxyBusy(true); setProxyMessage(""); invoke<NetworkSettings>("save_network_settings", { settings: { proxy_mode: proxyMode ?? proxySettings?.proxy_mode ?? "system", proxy: proxyValue } }).then((next) => { setProxySettings(next); setProxyMode(next.proxy_mode); setProxyValue(""); setProxyMessage("代理设置已保存，传输已重建；Extension 状态已刷新。"); void refreshExtension(); }).catch((reason: unknown) => setProxyMessage(`代理设置保存失败：${String(reason)}`)).finally(() => setProxyBusy(false)); };
  const inspectProxy = (url: string): void => { setProxyBusy(true); setProxyMessage(""); invoke<ProxyDiagnostic>("inspect_proxy_route", { url }).then((next) => { setProxyRoute(next); if (next && next.system) setProxySystem(next.system); }).catch((reason: unknown) => setProxyMessage(`路由检测失败：${String(reason)}`)).finally(() => setProxyBusy(false)); };
  const saveUpdateChannel = (nextChannel: UpdateChannel): void => {
    if (nextChannel === updateChannel || updateChannelBusy) return;
    const previous = updateChannel;
    setUpdateChannel(nextChannel);
    setUpdateChannelBusy(true);
    setUpdateInfo(null);
    setUpdateDownloaded(null);
    setUpdateMessage("");
    invoke<AppStatus>("save_update_channel", { channel: nextChannel })
      .then((nextStatus) => {
        setStatus(nextStatus);
        if (nextStatus?.update_channel) setUpdateChannel(nextStatus.update_channel);
        setUpdateMessage(
          nextChannel === "beta"
            ? "已切换至预览版 (Beta) 更新通道。"
            : "已切换至正式版 (Stable) 更新通道。",
        );
      })
      .catch((reason: unknown) => {
        setUpdateChannel(previous);
        setUpdateMessage(`更新通道保存失败：${String(reason)}`);
      })
      .finally(() => setUpdateChannelBusy(false));
  };
  const checkForUpdates = (): void => {
    setUpdateChecking(true);
    setUpdateMessage("");
    invoke<UpdateCheckResult>("check_for_updates", { channel: updateChannel })
      .then((info) => {
        setUpdateInfo(info);
        setUpdateMessage(info.update_available ? `发现新版本 v${info.latest_version}。` : `当前 v${info.current_version} 已是最新版本。`);
      })
      .catch((reason: unknown) => setUpdateMessage(`检查更新失败：${String(reason)}`))
      .finally(() => setUpdateChecking(false));
  };
  const downloadUpdate = (): void => {
    if (!updateInfo?.download_url || !updateInfo?.asset_name || !updateInfo?.sha256_hex) return;
    setUpdateDownloading(true);
    setUpdateMessage("");
    invoke<DownloadedUpdateResult>("download_verified_update", {
      downloadUrl: updateInfo.download_url,
      assetName: updateInfo.asset_name,
      assetSize: updateInfo.asset_size || 0,
      sha256Hex: updateInfo.sha256_hex,
    })
      .then((result) => {
        setUpdateDownloaded(result);
        setUpdateMessage(`更新包已下载并通过 SHA-256 校验（${result.file_name}）。`);
      })
      .catch((reason: unknown) => setUpdateMessage(`下载更新失败：${String(reason)}`))
      .finally(() => setUpdateDownloading(false));
  };
  const openUpdateFolder = (): Promise<void> => invoke("open_update_folder").then(() => {}).catch((reason: unknown) => setUpdateMessage(`打开更新目录失败：${String(reason)}`));
  return (
    <div className="app-shell">
      <Sidebar
        page={page}
        setPage={setPage}
        refreshDownloadPage={refreshDownloadPage}
        openSettingsSection={openSettingsSection}
        status={status}
        databaseReady={databaseReady}
        sidecarReady={sidecarReady}
        extension={extension}
        extensionBusy={extensionBusy}
        initialLoad={initialLoad}
      />
      <main className="main-panel">
        <PageBannerContext.Provider
          value={
            <ArchiveMigrationBanner
              notice={migrationNotice}
              busy={migrationBannerBusy}
              onMerge={mergeMigrationNotice}
              onDismiss={dismissMigrationNotice}
              onOpenLibrary={() => setPage("library")}
            />
          }
        >
        <ErrorBoundary key={page} setPage={setPage}>
          {page === "dashboard" ? (
            <DashboardPage
              status={status}
              jobs={jobs}
              errors={errors}
              initialLoad={initialLoad}
              metrics={metrics}
              databaseReady={databaseReady}
              sidecarReady={sidecarReady}
              setupBusy={setupBusy}
              refreshAll={refreshAll}
              refreshJobs={refreshJobs}
              onShowAllJobs={() => openJobsWithFilter("all")}
              onFilterJobs={openJobsWithFilter}
              openDownloadJob={openDownloadJob}
              extension={extension}
              bootstrap={bootstrap}
              aria2={aria2}
              completeSetup={completeSetup}
              setPage={setPage}
              openSettingsSection={openSettingsSection}
              runSidecar={runSidecar}
              busy={busy}
            />
          ) : page === "library" ? (
            <LibraryPage />
          ) : page === "batches" ? (
            <BatchesPage
              batches={batches}
              loading={batchesLoading}
              busy={batchBusy}
              error={batchError}
              platform={status.platform}
              outputSettings={outputSettings}
              pendingPrefill={pendingBatchPrefill}
              onClearPrefill={() => setPendingBatchPrefill(null)}
              onRefresh={refreshBatches}
              onCreate={createBatch}
              onControl={controlBatch}
              onOpenSettings={() => openSettingsSection("download")}
            />
          ) : page === "logs" ? (
            // 日志页的显示过滤器跟随后端 effective level，而不是写死 `info`。
            // `status.logging_level` 来自 `effective_level()`，所以预发布渠道的
            // debug 不会被页面自己藏起来；设置页保存后该值也会同步更新。
            <LogsPage loggingLevel={status.logging_level} />
          ) : page === "downloads" ? (
            <DownloadJobsPage
              jobs={downloadPageData.jobs}
              totalJobs={downloadPageData.total}
              metrics={metrics}
              statusFilter={jobsStatusFilter}
              setStatusFilter={(nextFilter) => {
                setJobsStatusFilter(nextFilter);
                setDownloadsPage(0);
                setFocusedJobId("");
                void refreshDownloadPage(0, nextFilter);
              }}
              jobsLoading={downloadPageLoading}
              jobsError={downloadPageError}
              jobsPage={downloadsPage}
              setJobsPage={(next) => { setDownloadsPage(next); void refreshDownloadPage(next * 20, jobsStatusFilter); }}
              refreshDownloadPage={() => { void refreshJobs(); return refreshDownloadPage(downloadsPage * 20, jobsStatusFilter).then(() => {}); }}
              jobDetails={jobDetails}
              loadJobDetail={loadJobDetail}
              focusedJobId={focusedJobId}
              clearFocusedJob={() => setFocusedJobId("")}
            />
          ) : page === "download-config" ? (
            <DownloadConfigPage
              isWindows={isWindows}
              archiveRoot={status.archive_root}
              archiveBusy={archiveBusy}
              chooseArchiveDirectory={chooseArchiveDirectory}
              archiveError={errors.folder}
              aria2={aria2}
              aria2Busy={aria2Busy}
              aria2CustomPath={aria2CustomPath}
              aria2PathBusy={aria2PathBusy}
              aria2PathMessage={aria2PathMessage}
              refreshAria2={refreshAria2}
              downloadAria2={downloadAria2}
              checkAria2Path={checkAria2Path}
              saveAria2Path={saveAria2Path}
              chooseAria2={chooseAria2}
              errors={errors}
              copyPath={copyPath}
              copied={copied}
              expandedSections={expandedSettings}
              toggleSettingsSection={toggleSettingsSection}
              downloaderSettings={downloaderSettings}
              setDownloaderSettings={setDownloaderSettings}
              downloaderSettingsBusy={downloaderSettingsBusy}
              downloaderSettingsMessage={downloaderSettingsMessage}
              saveDownloaderSettings={saveDownloaderSettings}
              exchangeDocument={exchangeDocument}
              setExchangeDocument={(value) => { setExchangeDocument(value); setExchangePreview(null); setExchangeMessage(""); }}
              exchangeBusy={exchangeBusy}
              exchangeMessage={exchangeMessage}
              exchangePreview={exchangePreview}
              exchangeIncludeSecrets={exchangeIncludeSecrets}
              setExchangeIncludeSecrets={setExchangeIncludeSecrets}
              exportExchange={exportExchange}
              previewExchange={previewExchange}
              applyExchange={applyExchange}
              cancelExchange={cancelExchange}
            />
          ) : page === "telegram" ? (
            <TelegramPage />
          ) : page === "reconcile" ? (
            <ReconcilePage onOpenJobs={() => openJobsWithFilter("all")} />
          ) : (
            <SettingsPage
              status={status}
              errors={errors}
              sidecarReady={sidecarReady}
              busy={busy}
              runSidecar={runSidecar}
              extension={extension}
              extensionBusy={extensionBusy}
              registerNativeHost={() => manageNativeHost("register_native_host")}
              unregisterNativeHost={() => manageNativeHost("unregister_native_host")}
              bootstrap={bootstrap}
              refreshExtension={refreshExtension}
              isWindows={isWindows}
              sidecarPath={sidecarPath}
              galleryDlPath={status.gallery_dl_path || galleryDlPath}
              cookiesFilePath={cookiesFilePath}
              cookiesFileBusy={cookiesFileBusy}
              cookiesFileMessage={cookiesFileMessage}
              chooseCookiesFile={chooseCookiesFile}
              clearCookiesFile={clearCookiesFile}
              copyPath={copyPath}
              copied={copied}
              loggingLevel={loggingLevel}
              setLoggingLevel={setLoggingLevel}
              maxLogFiles={maxLogFiles}
              setMaxLogFiles={setMaxLogFiles}
              settingsBusy={settingsBusy}
              settingsMessage={settingsMessage}
              saveSettings={saveSettings}
              themePreference={themePreference}
              saveThemePreference={saveThemePreference}
              themeBusy={themeBusy}
              themeMessage={themeMessage}
              notificationSettings={notificationSettings}
              setNotificationSettings={setNotificationSettings}
              notificationDirty={notificationDirty}
              notificationBusy={notificationBusy}
              notificationMessage={notificationMessage}
              saveNotificationSettings={saveNotificationSettings}
              chooseNotificationAudio={chooseNotificationAudio}
              testNotificationSound={testNotificationSound}
              sendTestNotification={sendTestNotification}
              outputSettings={outputSettings}
              setOutputSettings={setOutputSettings}
              outputSettingsDirty={outputSettingsDirty}
              outputSettingsBusy={outputSettingsBusy}
              outputSettingsMessage={outputSettingsMessage}
              saveOutputSettings={saveOutputSettings}
              recordsJson={recordsJson}
              importArchiveRoot={archiveRoot}
              setRecordsJson={(value) => { setRecordsJson(value); setPreviewResult(null); setAcceptResult(null); setPreviewMessage(""); setAcceptMessage(""); }}
              setImportArchiveRoot={(value) => { setArchiveRoot(value); setPreviewResult(null); setAcceptResult(null); setPreviewMessage(""); setAcceptMessage(""); }}
              previewBusy={previewBusy}
              previewMessage={previewMessage}
              previewResult={previewResult}
              acceptBusy={acceptBusy}
              acceptMessage={acceptMessage}
              acceptResult={acceptResult}
              previewImport={previewImport}
              acceptImport={acceptImport}
              folderBusy={folderBusy}
              openFolder={openFolder}
              proxySettings={proxySettings}
              proxyMode={proxyMode}
              proxyValue={proxyValue}
              setProxyValue={setProxyValue}
              setProxyMode={setProxyMode}
              proxyBusy={proxyBusy}
              proxyMessage={proxyMessage}
              saveProxy={saveProxy}
              inspectProxy={inspectProxy}
              proxyRoute={proxyRoute}
              proxySystem={proxySystem}
              proxyDiagnoseUrl={proxyDiagnoseUrl}
              setProxyDiagnoseUrl={setProxyDiagnoseUrl}
              updateInfo={updateInfo}
              updateChannel={updateChannel}
              updateChannelBusy={updateChannelBusy}
              saveUpdateChannel={saveUpdateChannel}
              updateChecking={updateChecking}
              updateDownloading={updateDownloading}
              updateDownloaded={updateDownloaded}
              updateMessage={updateMessage}
              checkForUpdates={checkForUpdates}
              downloadUpdate={downloadUpdate}
              openUpdateFolder={openUpdateFolder}
              onMigrationImported={refreshAll}
              expandedSections={expandedSettings}
              toggleSettingsSection={toggleSettingsSection}
            />
          )}
        </ErrorBoundary>
        </PageBannerContext.Provider>
      </main>
    </div>
  );
}

function Sidebar({ page, setPage, refreshDownloadPage, openSettingsSection, status, databaseReady, sidecarReady, extension, extensionBusy, initialLoad }: SidebarProps): ReactElement {
  return (
    <aside className="sidebar">
      <div className="brand-lockup">
        <div className="brand-mark"><Icon name="archive" size={18} /></div>
        <div><strong>XArchive</strong><span>LOCAL ARCHIVE</span></div>
      </div>
      <nav className="nav-list" aria-label="主导航">
        <NavItem icon="dashboard" label="工作台" active={page === "dashboard"} onClick={() => setPage("dashboard")} />
        <NavItem icon="library" label="归档库" active={page === "library"} onClick={() => setPage("library")} />
        <NavItem icon="users" label="账号归档" active={page === "batches"} onClick={() => setPage("batches")} />
        <NavItem icon="download" label="任务记录" active={page === "downloads"} onClick={() => { setPage("downloads"); void refreshDownloadPage(); }} />
        <NavItem icon="sliders" label="下载配置" active={page === "download-config"} onClick={() => setPage("download-config")} />
        <NavItem icon="telegram" label="Telegram" active={page === "telegram"} onClick={() => setPage("telegram")} />
        <NavItem icon="reconcile" label="对账体检" active={page === "reconcile"} onClick={() => setPage("reconcile")} />
      </nav>
      <div className="sidebar-spacer" />
      <Separator className="sidebar-settings-separator" />
      <nav className="nav-list sidebar-settings-nav" aria-label="次级导航">
        <NavItem icon="file" label="运行日志" active={page === "logs"} onClick={() => setPage("logs")} />
        <NavItem icon="settings" label="应用设置" active={page === "settings"} onClick={() => setPage("settings")} />
      </nav>
      <div className="sidebar-footer">
        <p className="sidebar-caption">服务状态</p>
        <ConnectionStatus label="SQLite" ready={databaseReady} loading={initialLoad} onClick={() => { setPage("downloads"); void refreshDownloadPage(); }} />
        <ConnectionStatus label="Sidecar" ready={sidecarReady} loading={initialLoad} offlineTone="warning" offlineText="未启动" onClick={() => openSettingsSection("sidecar")} />
        <ExtensionConnectionStatus extension={extension} initialLoad={initialLoad} checking={extensionBusy} onClick={() => openSettingsSection("extension")} />
        <Separator className="sidebar-footer-separator" />
        <span className="version-label">v{status.app_version} · {status.platform}</span>
      </div>
    </aside>
  );
}
function NavItem({ icon, label, active, onClick }: NavItemProps): ReactElement { return <button type="button" className={`nav-item ${active ? "nav-item-active" : ""}`} onClick={(event) => { if (event.detail > 0) event.currentTarget.blur(); onClick(); }} aria-current={active ? "page" : undefined}><Icon name={icon} size={16} /><span>{label}</span></button>; }


setStartupState("react_mount_started");
const rootElement = document.getElementById("root");
if (rootElement) {
  createRoot(rootElement).render(
    <React.StrictMode>
      <ErrorBoundary setPage={() => {}}>
        <App />
      </ErrorBoundary>
    </React.StrictMode>,
  );
}
markReactMounted();
