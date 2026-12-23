import { emitFrontendEvent, installFrontendBootstrap, markReactMounted, setStartupState } from "./bootstrap.js";
import React, { useEffect, useRef, useState } from "react";
import { acceptedRecordSelection, recordImportErrorMessage } from "./lib/record-import.js";
import { createRoot } from "react-dom/client";
import { invoke } from "@tauri-apps/api/core";
import { applyThemePreference, loadThemePreference } from "./lib/theme.js";
import { configurationExchangeApplyMessage, configurationExchangeCancelMessage } from "./lib/ui-state.ts";
import { open } from "@tauri-apps/plugin-dialog";
import {
  DEFAULT_NOTIFICATION_SETTINGS,
  createCompletionNotifier,
  playNotificationSound,
  shouldSendDesktopToast,
} from "./lib/notifications.js";
import { Separator } from "./components/ui/separator";
import Icon from "./components/icon.jsx";
import ConnectionStatus, { ExtensionConnectionStatus } from "./components/connection-status.jsx";
import { ComponentBootstrapStatus } from "./components/connection-status.jsx";
import DashboardPage from "./pages/dashboard-page.jsx";
import BatchesPage from "./pages/batches-page.jsx";
import LibraryPage from "./pages/library-page.jsx";
import SettingsPage from "./pages/settings-page.jsx";
import DownloadJobsPage from "./pages/download-jobs-page.jsx";
import DownloadConfigPage from "./pages/download-config-page.jsx";
import TelegramPage from "./pages/telegram-page.jsx";
import ReconcilePage from "./pages/reconcile-page.jsx";
import StoragePage from "./pages/storage-page.jsx";
import { ArchiveMigrationBanner } from "./components/archive-migration-card.jsx";
import { PageBannerContext } from "./pages/shared.jsx";
import PreviewAcceptPage from "./pages/preview-accept-page.jsx";
import LogsPage from "./pages/logs-page.jsx";
import ErrorBoundary from "./components/error-boundary.jsx";
import "./style.css";

installFrontendBootstrap();
setStartupState("entry_module_evaluated");
setStartupState("theme_preference_loading");
if (import.meta.env.VITE_WDIO_E2E === "1") await import("@wdio/tauri-plugin");

let initialThemePreference = "system";
let initialThemeMessage = "";
const themePreferenceRead = invoke("get_theme_preference");
const themePreferenceTimeout = new Promise((_, reject) => {
  window.setTimeout(() => reject(new Error("主题设置读取超时")), 5000);
});
const initialTheme = await loadThemePreference(
  () => Promise.race([themePreferenceRead, themePreferenceTimeout]),
);
initialThemePreference = applyThemePreference(document.documentElement, initialTheme.preference);
initialThemeMessage = initialTheme.message;
setStartupState("theme_preference_loaded");

const initialStatus = { app_name: "XArchive", app_version: "0.5.0", sidecar: "not_configured", database: "loading", platform: "unknown", archive_root: "loading", gallery_dl_path: null, logs_root: "loading", database_error: null, sidecar_error: null, download_setup_required: false, logging_level: "info", max_log_files: 5 };
const initialAria2 = { found: false, version: null, path: null, source: null, error: null };
const initialExtension = { files_ready: false, directory: "loading", browser_connection: "unknown", native_host: "unknown", message: "正在检测 Extension 文件。" };

function errorText(label, reason) { const detail = String(reason || "").trim(); return detail ? `${label}：${detail}` : label; }

function App() {
  const [page, setPage] = useState("dashboard");
  const [themePreference, setThemePreference] = useState(initialThemePreference);
  const [themeMessage, setThemeMessage] = useState(initialThemeMessage);
  const [themeBusy, setThemeBusy] = useState(false);
  const [downloadsPage, setDownloadsPage] = useState(0);
  const [jobsStatusFilter, setJobsStatusFilter] = useState("all");
  const [focusedJobId, setFocusedJobId] = useState("");
  const [expandedSettings, setExpandedSettings] = useState({});
  const [pendingSettingsFocus, setPendingSettingsFocus] = useState("");
  const toggleSettingsSection = (key) => setExpandedSettings((current) => ({ ...current, [key]: !current[key] }));
  const openSettingsSection = (key) => {
    setExpandedSettings((current) => ({ ...current, [key]: true }));
    setPage("settings");
    setPendingSettingsFocus(key);
  };
  useEffect(() => {
    if (page !== "settings" || !pendingSettingsFocus) return;
    const targetKey = pendingSettingsFocus;
    setPendingSettingsFocus("");
    let innerRaf = 0;
    const outerRaf = window.requestAnimationFrame(() => {
      innerRaf = window.requestAnimationFrame(() => {
        const section = document.getElementById(`${targetKey}-settings`);
        if (!section) return;
        section.scrollIntoView({ block: "start", behavior: "smooth" });
        (section.querySelector(".settings-panel-toggle") || section).focus({ preventScroll: true });
      });
    });
    return () => {
      window.cancelAnimationFrame(outerRaf);
      if (innerRaf) window.cancelAnimationFrame(innerRaf);
    };
  }, [page, pendingSettingsFocus]);
  const [status, setStatus] = useState(initialStatus); const [jobs, setJobs] = useState([]); const [metrics, setMetrics] = useState({ total: 0, active: 0, completed: 0, failed: 0 }); const [aria2, setAria2] = useState(initialAria2); const [aria2CustomPath, setAria2CustomPath] = useState(""); const [aria2PathBusy, setAria2PathBusy] = useState(false); const [aria2PathMessage, setAria2PathMessage] = useState(""); const [sidecarPath, setSidecarPath] = useState(""); const [galleryDlPath, setGalleryDlPath] = useState(""); const [galleryDlMessage, setGalleryDlMessage] = useState(""); const [galleryDlBusy, setGalleryDlBusy] = useState(false); const [cookiesFilePath, setCookiesFilePath] = useState(""); const [cookiesFileBusy, setCookiesFileBusy] = useState(false); const [cookiesFileMessage, setCookiesFileMessage] = useState(""); const [copied, setCopied] = useState(""); const [extension, setExtension] = useState(initialExtension);
  const [errors, setErrors] = useState({ status: "", jobs: "", aria2: "", sidecar: "", folder: "", extension: "" }); const [busy, setBusy] = useState(false); const [aria2Busy, setAria2Busy] = useState(false); const [extensionBusy, setExtensionBusy] = useState(false); const [folderBusy, setFolderBusy] = useState(false); const [setupBusy, setSetupBusy] = useState(false); const [settingsBusy, setSettingsBusy] = useState(false); const [settingsMessage, setSettingsMessage] = useState(""); const [loggingLevel, setLoggingLevel] = useState("info"); const [maxLogFiles, setMaxLogFiles] = useState(5); const [initialLoad, setInitialLoad] = useState(true);
  const [archiveBusy, setArchiveBusy] = useState(false); const [archiveMessage, setArchiveMessage] = useState("");
  const [recordsJson, setRecordsJson] = useState("");
  const [archiveRoot, setArchiveRoot] = useState("");
  const [previewResult, setPreviewResult] = useState(null);
  const [acceptResult, setAcceptResult] = useState(null);
  const [previewBusy, setPreviewBusy] = useState(false);
  const [acceptBusy, setAcceptBusy] = useState(false);
  const [previewMessage, setPreviewMessage] = useState("");
  const [acceptMessage, setAcceptMessage] = useState("");
  const [proxySettings, setProxySettings] = useState(null); const [proxyMode, setProxyMode] = useState(null); const [proxyValue, setProxyValue] = useState(""); const [proxyBusy, setProxyBusy] = useState(false); const [proxyMessage, setProxyMessage] = useState(""); const [proxyRoute, setProxyRoute] = useState(null); const [proxySystem, setProxySystem] = useState(null); const [proxyDiagnoseUrl, setProxyDiagnoseUrl] = useState("https://api.telegram.org");
  const [bootstrap, setBootstrap] = useState(null);
  const [pendingBatchPrefill, setPendingBatchPrefill] = useState(null);
  const [updateInfo, setUpdateInfo] = useState(null);
  const [updateChannel, setUpdateChannel] = useState("stable");
  const [updateChannelBusy, setUpdateChannelBusy] = useState(false);
  const [updateChecking, setUpdateChecking] = useState(false);
  const [updateDownloading, setUpdateDownloading] = useState(false);
  const [updateDownloaded, setUpdateDownloaded] = useState(null);
  const [updateMessage, setUpdateMessage] = useState("");
  const [notificationSettings, setNotificationSettings] = useState(DEFAULT_NOTIFICATION_SETTINGS);
  const [notificationBusy, setNotificationBusy] = useState(false);
  const [notificationMessage, setNotificationMessage] = useState("");
  const notificationSettingsRef = useRef(notificationSettings);
  useEffect(() => {
    notificationSettingsRef.current = notificationSettings;
  }, [notificationSettings]);
  const completionNotifierRef = useRef(null);
  if (!completionNotifierRef.current) {
    const dispatchNotification = ({ category, title, body }) => {
      const cfg = notificationSettingsRef.current || DEFAULT_NOTIFICATION_SETTINGS;
      if (category === "complete" && !cfg.notify_on_complete) return;
      if (category === "attention" && !cfg.notify_on_attention) return;
      if (cfg.sound_enabled) {
        void playNotificationSound(cfg, {
          invoke,
          onFallback: (msg) => setNotificationMessage(msg),
        }).catch(() => {});
      }
      const focused = typeof document !== "undefined" && typeof document.hasFocus === "function" && document.hasFocus();
      if (shouldSendDesktopToast(cfg, focused)) {
        void invoke("send_desktop_notification", { title, body }).catch(() => {});
      }
    };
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
    const root = document.documentElement;
    applyThemePreference(root, themePreference);
  }, [themePreference]);
  const [downloaderSettings, setDownloaderSettings] = useState({ gallery_dl_json: "[]", aria2_json: "[]" });
  const [downloaderSettingsBusy, setDownloaderSettingsBusy] = useState(false);
  const [downloaderSettingsMessage, setDownloaderSettingsMessage] = useState("");
  const [downloadPageData, setDownloadPageData] = useState({ jobs: [], total: 0 });
  const [downloadPageLoading, setDownloadPageLoading] = useState(false);
  const [downloadPageError, setDownloadPageError] = useState("");
  const [jobDetails, setJobDetails] = useState({});
  const [batches, setBatches] = useState([]); const [batchesLoading, setBatchesLoading] = useState(true); const [batchBusy, setBatchBusy] = useState(false); const [batchError, setBatchError] = useState(""); const [outputSettings, setOutputSettings] = useState({ naming_mode: "original", filename_template: "", export_json: true, export_yaml: true }); const [outputSettingsBusy, setOutputSettingsBusy] = useState(false); const [outputSettingsMessage, setOutputSettingsMessage] = useState("");
  const [exchangeDocument, setExchangeDocument] = useState("");
  const [exchangeBusy, setExchangeBusy] = useState(false);
  const [exchangeMessage, setExchangeMessage] = useState("");
  const [exchangePreview, setExchangePreview] = useState(null);
  const [exchangeIncludeSecrets, setExchangeIncludeSecrets] = useState(false);
  // Each apply attempt carries an id. A cancel acknowledgement may arrive after
  // the apply already finished, and it must not overwrite the terminal result
  // ("applied" / "cancelled, nothing written" / "failed") with "cancel
  // requested". Only the attempt that is still current may update the message.
  const exchangeAttempt = useRef(0);
  const exchangeSettled = useRef(false);
  const exportExchange = () => { setExchangeBusy(true); setExchangeMessage(""); invoke("export_configuration_exchange", { includeSecrets: exchangeIncludeSecrets }).then((raw) => { setExchangeDocument(raw); setExchangePreview(null); setExchangeMessage(exchangeIncludeSecrets ? "已导出当前配置（含 Telegram Bot Token 明文，请妥善保管）；目标机器粘贴后可预览并应用。" : "已导出当前配置；目标机器粘贴后可预览并应用。"); }).catch((reason) => setExchangeMessage(`导出失败：${String(reason)}`)).finally(() => setExchangeBusy(false)); };
  const previewExchange = () => { setExchangeBusy(true); setExchangeMessage(""); invoke("preview_configuration_exchange", { document: exchangeDocument }).then((preview) => { setExchangePreview(preview); setExchangeMessage(preview.has_telegram_bot_token ? "预览完成（检测到 Telegram Bot Token）；勾选下方开关后应用可同步写入系统凭据库。" : "预览完成；应用前不会修改本机配置。"); }).catch((reason) => { setExchangePreview(null); setExchangeMessage(`预览失败：${String(reason)}`); }).finally(() => setExchangeBusy(false)); };
  const applyExchange = () => { if (!exchangePreview) return; const attempt = exchangeAttempt.current + 1; exchangeAttempt.current = attempt; exchangeSettled.current = false; setExchangeBusy(true); setExchangeMessage("等待写入…"); invoke("apply_configuration_exchange", { document: exchangeDocument, expectedRevision: exchangePreview.revision, importSecrets: exchangeIncludeSecrets }).then((result) => { if (exchangeAttempt.current !== attempt) return; exchangeSettled.current = true; setExchangePreview(null); if (result.telegram_token_note) { setExchangeMessage(result.telegram_token_note); } else if (result.telegram_token_imported) { setExchangeMessage(result.restart_required ? "配置已写入并激活 Bot Token；部分设置需要重启应用后生效。" : "配置已写入并同步激活 Telegram Bot Token。"); } else { setExchangeMessage(result.restart_required ? "配置已写入；部分设置需要重启应用后生效。" : "配置已写入并生效。"); } }).catch((reason) => { if (exchangeAttempt.current !== attempt) return; exchangeSettled.current = true; setExchangeMessage(configurationExchangeApplyMessage(reason)); }).finally(() => { if (exchangeAttempt.current === attempt) setExchangeBusy(false); }); };
  const cancelExchange = () => { const attempt = exchangeAttempt.current; invoke("cancel_configuration_exchange").then(() => { const message = configurationExchangeCancelMessage({ attempt, currentAttempt: exchangeAttempt.current, settled: exchangeSettled.current }); if (message) setExchangeMessage(message); }).catch((reason) => setExchangeMessage(`取消失败：${String(reason)}`)); };

  const previewImport = () => { setPreviewBusy(true); setPreviewMessage(""); setPreviewResult(null); setAcceptResult(null); invoke("preview_record_import", { recordsJson, archiveRoot }).then((result) => { setPreviewResult(result); setPreviewMessage(`预览完成：${result.entries.length} 条记录，${result.entries.filter((e) => e.verdict === "accept").length} 条可接受。`); }).catch((reason) => { setPreviewResult(null); setPreviewMessage(`预览失败：${String(reason)}`); }).finally(() => setPreviewBusy(false)); };

  const acceptImport = (selectedIndices) => {
    if (!previewResult) return;
    const accepted = acceptedRecordSelection(previewResult, selectedIndices);
    if (accepted.length === 0) return;
    setAcceptBusy(true);
    setAcceptMessage("");
    invoke("accept_record_import", { recordsJson, acceptedJson: JSON.stringify(accepted), tweetId: "", archiveDirectory: archiveRoot, expectedRevision: previewResult.revision })
      .then((result) => {
        let status = "unknown";
        let acceptedCount = 0;
        let identicalCount = 0;
        let identities = [];
        let failures = [];
        if (result.status === "Committed") {
          status = "committed";
          acceptedCount = result.accepted;
          identicalCount = result.identical;
        } else if (result.status === "Conflicts") {
          status = "conflicts";
          identities = result.identities;
        } else if (result.status === "RolledBack") {
          status = "rolled_back";
          failures = result.failures;
        }
        setAcceptResult({ status, accepted: acceptedCount, identical: identicalCount, identities, failures });
        setAcceptMessage(status === "committed" ? `已提交：${acceptedCount} 条接受，${identicalCount} 条相同（无变更）` : status === "conflicts" ? `冲突，未提交：${identities.join(", ")}` : `回滚：${failures.length} 条失败`);
      }).catch((reason) => {
        setAcceptResult(null);
        setAcceptMessage(recordImportErrorMessage(reason));
      }).finally(() => setAcceptBusy(false));
  };

  const setError = (key, label, reason) => setErrors((current) => ({ ...current, [key]: errorText(label, reason) })); const clearError = (key) => setErrors((current) => ({ ...current, [key]: "" }));
  const refreshStatus = () => { clearError("status"); return invoke("get_app_status").then((next) => { setStatus(next); setLoggingLevel(next.logging_level || "info"); setMaxLogFiles(next.max_log_files || 5); if (next.update_channel) setUpdateChannel(next.update_channel); }).catch((reason) => setError("status", "系统状态加载失败", reason)); };
  const refreshJobs = () => { clearError("jobs"); return Promise.all([invoke("list_jobs", { limit: 20 }), invoke("get_job_metrics"), invoke("get_queue_pause_state").catch(() => null)]).then(([nextJobs, nextMetrics, pauseState]) => { setJobs(nextJobs); setMetrics(nextMetrics); completionNotifierRef.current?.observeJobs?.(nextJobs); if (pauseState) completionNotifierRef.current?.observeQueuePause?.(pauseState); }).catch((reason) => setError("jobs", "任务列表加载失败", reason)); };
  const refreshDownloadPage = (offset = downloadsPage * 20, statusFilter = jobsStatusFilter) => {
    setDownloadPageLoading(true);
    setDownloadPageError("");
    const filterParam = statusFilter && statusFilter !== "all" ? statusFilter : null;
    return Promise.all([
      invoke("list_jobs_page", { request: { offset, limit: 20, status_filter: filterParam } }),
      invoke("get_job_metrics").catch(() => null),
    ])
      .then(([result, nextMetrics]) => {
        setDownloadPageData(result);
        if (nextMetrics) setMetrics(nextMetrics);
        return result;
      })
      .catch((reason) => { setDownloadPageError(`下载任务加载失败：${String(reason)}`); return null; })
      .finally(() => setDownloadPageLoading(false));
  };
  const openJobsWithFilter = (statusFilter = "all") => {
    setJobsStatusFilter(statusFilter);
    setDownloadsPage(0);
    setFocusedJobId("");
    setPage("downloads");
    void refreshDownloadPage(0, statusFilter);
    void refreshJobs();
  };
  const loadJobDetail = (jobId) => {
    if (!jobId) return;
    void invoke("get_job_download_metrics", { jobId })
      .then((detail) => {
        setJobDetails((current) => ({ ...current, [jobId]: detail || {} }));
      })
      .catch(() => {});
  };
  const openDownloadJob = (jobId, summaryIndex = -1) => {
    setJobsStatusFilter("all");
    setFocusedJobId(jobId);
    setPage("downloads");
    setDownloadPageError("");
    void (async () => {
      try {
        const historyIndex = await invoke("get_job_history_index", { jobId });
        if (historyIndex == null) {
          setDownloadPageError("任务已不在当前记录中，请刷新后重试。");
          return;
        }
        const page = Math.floor(historyIndex / 20);
        const result = await invoke("list_jobs_page", { request: { offset: page * 20, limit: 20, status_filter: null } });
        setDownloadsPage(page);
        setDownloadPageData(result);
        if (!result.jobs.some((job) => job.job_id === jobId)) {
          setDownloadPageError("任务列表已变化，请刷新后重试。");
          return;
        }
        const detail = await invoke("get_job_download_metrics", { jobId });
        setJobDetails((current) => ({ ...current, [jobId]: detail || {} }));
      } catch (reason) {
        setDownloadPageError(`任务详情加载失败：${String(reason)}`);
      }
    })();
  };
  const loadBatches = (showLoading) => { if (showLoading) { setBatchesLoading(true); clearError("batches"); } return invoke("list_account_batches", { limit: 20 }).then((nextBatches) => { setBatches(nextBatches); completionNotifierRef.current?.observeBatches?.(nextBatches); }).catch((reason) => setBatchError(`账号批次加载失败：${String(reason)}`)).finally(() => { if (showLoading) setBatchesLoading(false); }); };
  const refreshBatches = () => loadBatches(true);
  const refreshBatchesInBackground = () => loadBatches(false);
  const refreshOutputSettings = () => invoke("get_metadata_output_settings").then(setOutputSettings).catch((reason) => setBatchError(`输出设置加载失败：${String(reason)}`));
  const refreshNotificationSettings = () => invoke("get_notification_settings").then((cfg) => setNotificationSettings({ ...DEFAULT_NOTIFICATION_SETTINGS, ...(cfg || {}) })).catch(() => {});
  const saveNotificationSettings = (next = notificationSettings) => {
    setNotificationBusy(true);
    setNotificationMessage("");
    return invoke("save_notification_settings", { settings: next })
      .then((saved) => {
        setNotificationSettings({ ...DEFAULT_NOTIFICATION_SETTINGS, ...(saved || {}) });
        setNotificationMessage("通知与提醒设置已保存。");
      })
      .catch((reason) => setNotificationMessage(`保存失败：${String(reason)}`))
      .finally(() => setNotificationBusy(false));
  };
  const chooseNotificationAudio = () => open({ multiple: false, directory: false, filters: [{ name: "Audio", extensions: ["wav", "mp3", "ogg"] }] }).then((path) => {
    if (typeof path !== "string") return;
    setNotificationSettings((current) => ({ ...current, sound_source: "custom", custom_sound_path: path }));
    setNotificationMessage("已选择自定义音频文件，点击保存生效。");
  });
  const testNotificationSound = async () => {
    setNotificationMessage("");
    try {
      const res = await playNotificationSound(notificationSettings, {
        invoke,
        forcePlay: true,
        onFallback: (msg) => setNotificationMessage(msg),
      });
      if (!res.fallbackMessage) {
        setNotificationMessage(res.mode === "custom" ? "正在播放自定义提示音。" : "已播放内置提示音。");
      }
    } catch (reason) {
      setNotificationMessage(`试听失败：${String(reason?.message || reason)}`);
    }
  };
  const sendTestNotification = () => {
    setNotificationMessage("");
    invoke("send_desktop_notification", {
      title: "XArchive 测试提醒",
      body: "已完成 3 条推文归档（测试通知）",
    })
      .then(() => setNotificationMessage("已发送测试系统通知。"))
      .catch((reason) => setNotificationMessage(`发送测试提醒失败：${String(reason)}`));
  };
  const saveOutputSettings = () => { setOutputSettingsBusy(true); setOutputSettingsMessage(""); invoke("save_metadata_output_settings", { settings: outputSettings }).then((saved) => { setOutputSettings(saved); setOutputSettingsMessage("设置已保存；新任务将固定使用此快照。"); }).catch((reason) => setOutputSettingsMessage(`保存失败：${String(reason)}`)).finally(() => setOutputSettingsBusy(false)); };
  const refreshDownloaderSettings = () => invoke("get_downloader_argument_settings").then(setDownloaderSettings).catch((reason) => setDownloaderSettingsMessage(`参数设置加载失败：${String(reason)}`));
  const saveDownloaderSettings = () => { setDownloaderSettingsBusy(true); setDownloaderSettingsMessage(""); invoke("save_downloader_argument_settings", { settings: downloaderSettings }).then(setDownloaderSettings).then(() => setDownloaderSettingsMessage("参数已保存；新任务/批次将固定快照。")).catch((reason) => setDownloaderSettingsMessage(`保存失败：${String(reason)}`)).finally(() => setDownloaderSettingsBusy(false)); };
  const createBatch = (request) => { setBatchBusy(true); setBatchError(""); return invoke("create_account_batch", { request }).then(() => refreshBatches()).catch((reason) => setBatchError(`账号批次创建失败：${String(reason)}`)).finally(() => setBatchBusy(false)); };
  const controlBatch = (batchId, command) => { setBatchBusy(true); setBatchError(""); return invoke(command, { batchId }).then(() => refreshBatches()).catch((reason) => setBatchError(`账号批次操作失败：${String(reason)}`)).finally(() => setBatchBusy(false)); };
  const refreshAria2 = () => { clearError("aria2"); return invoke("detect_aria2").then(setAria2).catch((reason) => setError("aria2", "aria2 状态加载失败", reason)); };
  const refreshExtension = () => { setExtensionBusy(true); clearError("extension"); return invoke("get_extension_status").then(setExtension).catch((reason) => setError("extension", "Extension 状态加载失败", reason)).finally(() => setExtensionBusy(false)); };
  const manageNativeHost = (command) => { setExtensionBusy(true); clearError("extension"); return invoke(command).then(setExtension).catch((reason) => setError("extension", "Native Host 注册操作失败", reason)).finally(() => setExtensionBusy(false)); };
  const refreshBootstrap = () => invoke("get_component_bootstrap_status").then(setBootstrap).catch(() => setBootstrap(null));
  const loadSidecarPath = () => invoke("get_sidecar_path").then((path) => invoke("validate_gallery_dl_path", { path }).then((result) => { if (result.found) { setSidecarPath(result.path || path); setGalleryDlPath(result.path || path); } else { setSidecarPath(""); setGalleryDlPath(""); } })).catch(() => { setSidecarPath(""); setGalleryDlPath(""); });
  const loadCookiesFilePath = () => invoke("get_cookies_file_path").then((path) => setCookiesFilePath(path || "")).catch(() => setCookiesFilePath(""));
  useEffect(() => {
    emitFrontendEvent("initial_ipc_started");
    Promise.allSettled([refreshStatus(), refreshJobs(), refreshDownloadPage(0), refreshAria2(), refreshExtension(), refreshBootstrap(), loadSidecarPath(), loadCookiesFilePath(), refreshBatches(), refreshProxy(), refreshOutputSettings(), refreshDownloaderSettings(), refreshNotificationSettings(), refreshMigrationNotice()])
      .finally(() => { setInitialLoad(false); emitFrontendEvent("initial_ipc_settled"); });
  }, []);
  useEffect(() => {
    // Browser/Native Host submissions do not originate in this React tree. A
    // bounded local poll discovers them without requiring a manual refresh and
    // stops on unmount; both commands are read-only SQLite projections.
    const interval = window.setInterval(() => {
      void refreshJobs();
      void refreshBatchesInBackground();
      void invoke("take_pending_account_batch")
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
  const [migrationNotice, setMigrationNotice] = useState(null);
  const [migrationBannerBusy, setMigrationBannerBusy] = useState(false);
  const refreshMigrationNotice = () => invoke("get_archive_migration_notice").then((next) => setMigrationNotice(next || null)).catch(() => {});
  const dismissMigrationNotice = (ignoreSnapshot = false) => {
    setMigrationBannerBusy(true);
    invoke("dismiss_archive_migration_notice", { ignoreSnapshot })
      .then(() => setMigrationNotice(null))
      .catch(() => setMigrationNotice(null))
      .finally(() => setMigrationBannerBusy(false));
  };
  const mergeMigrationNotice = () => {
    setMigrationBannerBusy(true);
    invoke("import_archive_migration_snapshot", { directory: null })
      .then((outcome) => {
        setMigrationNotice({
          kind: "auto_imported",
          snapshot_id: outcome.report?.snapshot_id || "",
          summary_text: outcome.telegram_token_note || outcome.summary_text || "迁移快照已合并导入。",
        });
        return refreshAll();
      })
      .catch((reason) => setError("status", "迁移快照导入失败", reason))
      .finally(() => setMigrationBannerBusy(false));
  };
  const refreshAll = () => Promise.allSettled([refreshStatus(), refreshJobs(), refreshDownloadPage(), refreshAria2(), refreshExtension(), refreshBootstrap(), refreshBatches(), refreshProxy(), refreshOutputSettings(), refreshMigrationNotice()]);
  const runSidecar = (command) => { setBusy(true); clearError("sidecar"); invoke(command).then(() => Promise.all([refreshStatus(), refreshJobs()])).catch((reason) => setError("sidecar", "Sidecar 操作失败", reason)).finally(() => setBusy(false)); };
  const downloadAria2 = () => { setAria2Busy(true); clearError("aria2"); invoke("download_aria2", { version: "" }).then(refreshAria2).catch((reason) => setError("aria2", "aria2 安装失败", reason)).finally(() => setAria2Busy(false)); };
  const copyPath = (key, value) => { if (!value) return; clearError(key); invoke("copy_text_to_clipboard", { text: String(value) }).then(() => { setCopied(key); window.setTimeout(() => setCopied((current) => (current === key ? "" : current)), 1600); }).catch((reason) => setError(key, "复制失败", reason)); };
  const checkAria2Path = () => { const value = aria2CustomPath.trim(); if (!value) { setAria2PathMessage("请输入 aria2c 可执行文件路径。"); return; } setAria2PathBusy(true); setAria2PathMessage(""); invoke("validate_aria2_path", { path: value }).then((result) => setAria2PathMessage(result.found ? "路径有效。" : result.error || "路径无效。")).catch((reason) => setAria2PathMessage(`校验失败：${String(reason)}`)).finally(() => setAria2PathBusy(false)); };
  const chooseExecutable = (setter, messageSetter, extensions) => { open({ multiple: false, directory: false, filters: [{ name: "Executable", extensions }] }).then((path) => { if (typeof path === "string") { setter(path); messageSetter(""); } }); };
  const saveAria2Path = () => { const value = aria2CustomPath.trim(); if (!value) { setAria2PathMessage("请选择 aria2c 可执行文件。"); return; } setAria2PathBusy(true); setAria2PathMessage(""); invoke("save_aria2_path", { path: value }).then((result) => { setAria2(result); setAria2CustomPath(result.path || value); setAria2PathMessage("aria2 路径已保存。"); }).catch((reason) => setAria2PathMessage(`保存失败：${String(reason)}`)).finally(() => setAria2PathBusy(false)); };
  const chooseGalleryDl = () => open({ multiple: false, directory: false, filters: [{ name: "Executable", extensions: ["exe", "py"] }] }).then((path) => { if (typeof path !== "string") return; setGalleryDlPath(path); setGalleryDlBusy(true); setGalleryDlMessage(""); invoke("save_gallery_dl_path", { path }).then((result) => { const savedPath = result.path || path; setGalleryDlPath(savedPath); setSidecarPath(savedPath); setGalleryDlMessage(`已检测到 gallery-dl v${result.version || "未知"}，路径已保存。`); }).catch((reason) => { setGalleryDlPath(""); setSidecarPath(""); setGalleryDlMessage(`校验失败，请重新选择：${String(reason)}`); }).finally(() => setGalleryDlBusy(false)); });
  const chooseCookiesFile = () => open({ multiple: false, directory: false, filters: [{ name: "Cookies", extensions: ["txt"] }] }).then((path) => { if (typeof path !== "string") return; setCookiesFileBusy(true); setCookiesFileMessage(""); invoke("save_cookies_file_path", { path }).then((saved) => { setCookiesFilePath(saved || ""); setCookiesFileMessage("cookies.txt 路径已保存。"); }).catch((reason) => setCookiesFileMessage(`保存失败：${String(reason)}`)).finally(() => setCookiesFileBusy(false)); });
  const clearCookiesFile = () => { setCookiesFileBusy(true); setCookiesFileMessage(""); invoke("save_cookies_file_path", { path: "" }).then(() => { setCookiesFilePath(""); setCookiesFileMessage("已清除 cookies.txt 路径。"); }).catch((reason) => setCookiesFileMessage(`清除失败：${String(reason)}`)).finally(() => setCookiesFileBusy(false)); };
  const chooseAria2 = () => chooseExecutable(setAria2CustomPath, setAria2PathMessage, ["exe"]);
  const openFolder = (command, key, label) => { setFolderBusy(true); clearError(key); invoke(command).catch((reason) => setError(key, label, reason)).finally(() => setFolderBusy(false)); };
  const chooseArchiveDirectory = async () => { setArchiveBusy(true); setArchiveMessage(""); try { const path = await open({ multiple: false, directory: true }); if (typeof path !== "string") return; const next = await invoke("set_archive_directory", { directory: path }); setStatus(next); setArchiveMessage(`归档目录已更新为 ${next.archive_root}。已有文件未移动。`); void refreshMigrationNotice(); } catch (reason) { setArchiveMessage(`归档目录更新失败：${String(reason)}`); } finally { setArchiveBusy(false); } };
  const completeSetup = (choice) => { setSetupBusy(true); invoke("complete_download_setup", { choice }).then(() => Promise.all([refreshStatus(), refreshJobs(), refreshMigrationNotice()])).catch((reason) => setError("status", "下载目录设置失败", reason)).finally(() => setSetupBusy(false)); };
  const saveSettings = () => { const parsed = Number(maxLogFiles); if (!Number.isInteger(parsed) || parsed < 1 || parsed > 100) { setSettingsMessage("最大日志文件数必须是 1–100 之间的整数。"); return; } setSettingsBusy(true); setSettingsMessage(""); invoke("save_application_settings", { settings: { logging_level: loggingLevel, max_log_files: parsed } }).then((next) => { setStatus(next); setSettingsMessage("设置已保存。"); }).catch((reason) => setSettingsMessage(`设置保存失败：${String(reason)}`)).finally(() => setSettingsBusy(false)); };
  const saveThemePreference = (theme) => {
    const previous = themePreference;
    setThemePreference(theme);
    setThemeBusy(true);
    setThemeMessage("");
    invoke("save_theme_preference", { theme })
      .then((saved) => { setThemePreference(saved); setThemeMessage("主题设置已保存。"); })
      .catch((reason) => { setThemePreference(previous); setThemeMessage(`主题设置保存失败：${String(reason)}`); })
      .finally(() => setThemeBusy(false));
  };
  const databaseReady = status.database === "ready"; const sidecarReady = status.sidecar === "ready"; const isWindows = (status.platform || "").toLowerCase().includes("windows");
  const refreshProxy = () => Promise.all([invoke("get_network_settings").then((next) => { setProxySettings(next); setProxyMode(next.proxy_mode); }), invoke("get_system_proxy_status").then(setProxySystem)]).catch((reason) => setProxyMessage(`代理设置加载失败：${String(reason)}`));
  const saveProxy = () => { setProxyBusy(true); setProxyMessage(""); invoke("save_network_settings", { settings: { proxy_mode: proxyMode ?? proxySettings?.proxy_mode ?? "system", proxy: proxyValue } }).then((next) => { setProxySettings(next); setProxyMode(next.proxy_mode); setProxyValue(""); setProxyMessage("代理设置已保存，传输已重建；Extension 状态已刷新。"); void refreshExtension(); }).catch((reason) => setProxyMessage(`代理设置保存失败：${String(reason)}`)).finally(() => setProxyBusy(false)); };
  const inspectProxy = (url) => { setProxyBusy(true); setProxyMessage(""); invoke("inspect_proxy_route", { url }).then((next) => { setProxyRoute(next); if (next && next.system) setProxySystem(next.system); }).catch((reason) => setProxyMessage(`路由检测失败：${String(reason)}`)).finally(() => setProxyBusy(false)); };
  const saveUpdateChannel = (nextChannel) => {
    if (nextChannel === updateChannel || updateChannelBusy) return;
    const previous = updateChannel;
    setUpdateChannel(nextChannel);
    setUpdateChannelBusy(true);
    setUpdateInfo(null);
    setUpdateDownloaded(null);
    setUpdateMessage("");
    invoke("save_update_channel", { channel: nextChannel })
      .then((nextStatus) => {
        setStatus(nextStatus);
        if (nextStatus?.update_channel) setUpdateChannel(nextStatus.update_channel);
        setUpdateMessage(
          nextChannel === "beta"
            ? "已切换至预览版 (Beta) 更新通道。"
            : "已切换至正式版 (Stable) 更新通道。",
        );
      })
      .catch((reason) => {
        setUpdateChannel(previous);
        setUpdateMessage(`更新通道保存失败：${String(reason)}`);
      })
      .finally(() => setUpdateChannelBusy(false));
  };
  const checkForUpdates = () => {
    setUpdateChecking(true);
    setUpdateMessage("");
    invoke("check_for_updates", { channel: updateChannel })
      .then((info) => {
        setUpdateInfo(info);
        setUpdateMessage(info.update_available ? `发现新版本 v${info.latest_version}。` : `当前 v${info.current_version} 已是最新版本。`);
      })
      .catch((reason) => setUpdateMessage(`检查更新失败：${String(reason)}`))
      .finally(() => setUpdateChecking(false));
  };
  const downloadUpdate = () => {
    if (!updateInfo?.download_url || !updateInfo?.asset_name || !updateInfo?.sha256_hex) return;
    setUpdateDownloading(true);
    setUpdateMessage("");
    invoke("download_verified_update", {
      downloadUrl: updateInfo.download_url,
      assetName: updateInfo.asset_name,
      assetSize: updateInfo.asset_size || 0,
      sha256Hex: updateInfo.sha256_hex,
    })
      .then((result) => {
        setUpdateDownloaded(result);
        setUpdateMessage(`更新包已下载并通过 SHA-256 校验（${result.file_name}）。`);
      })
      .catch((reason) => setUpdateMessage(`下载更新失败：${String(reason)}`))
      .finally(() => setUpdateDownloading(false));
  };
  const openUpdateFolder = () => invoke("open_update_folder").catch((reason) => setUpdateMessage(`打开更新目录失败：${String(reason)}`));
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
              refreshDownloadPage={() => { void refreshJobs(); return refreshDownloadPage(downloadsPage * 20, jobsStatusFilter); }}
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
              notificationBusy={notificationBusy}
              notificationMessage={notificationMessage}
              saveNotificationSettings={saveNotificationSettings}
              chooseNotificationAudio={chooseNotificationAudio}
              testNotificationSound={testNotificationSound}
              sendTestNotification={sendTestNotification}
              outputSettings={outputSettings}
              setOutputSettings={setOutputSettings}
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

function Sidebar({ page, setPage, refreshDownloadPage, openSettingsSection, status, databaseReady, sidecarReady, extension, extensionBusy, initialLoad }) {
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
function NavItem({ icon, label, active, onClick }) { return <button type="button" className={`nav-item ${active ? "nav-item-active" : ""}`} onClick={onClick} aria-current={active ? "page" : undefined}><Icon name={icon} size={16} /><span>{label}</span></button>; }


setStartupState("react_mount_started");
createRoot(document.getElementById("root")).render(
  <React.StrictMode>
    <ErrorBoundary setPage={() => {}}>
      <App />
    </ErrorBoundary>
  </React.StrictMode>,
);
markReactMounted();
