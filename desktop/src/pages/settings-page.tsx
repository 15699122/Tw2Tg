import type { CSSProperties, Dispatch, ReactElement, SetStateAction } from "react";
import { Button } from "../components/ui/button";
import Icon from "../components/icon.tsx";
import type { IconName } from "../components/icon.tsx";
import CopyablePath from "../components/copyable-path.tsx";
import SettingsSection from "../components/settings-section.tsx";
import { Toggle } from "../components/ui/toggle.tsx";
import {
  PROXY_MODES,
  proxyCoverageText,
  proxyModeOption,
  proxyStatusText,
  proxyChildCoverageText,
  systemProxyRows,
  validateManualProxy,
} from "../lib/ui-state.ts";
import { PageHeader, Alert, StatusRow, statusMessageClass } from "./shared.tsx";
import { ComponentBootstrapStatus } from "../components/connection-status.tsx";
import type { ComponentBootstrapData } from "../components/connection-status.tsx";
import ArchiveMigrationCard from "../components/archive-migration-card.tsx";
import { RecordImportPanels } from "./preview-accept-page.tsx";
import type { RecordAcceptResult, RecordPreviewResult } from "./preview-accept-page.tsx";
import { ReleaseNotesMarkdown } from "../lib/release-notes.tsx";
import type { NotificationSettings } from "../lib/notifications.ts";
import type {
  AppStatus,
  DownloadedUpdateResult,
  NetworkSettings,
  ProxyDiagnostic,
  ProxySystemSummary,
  ThemePreference,
  UpdateChannel,
  UpdateCheckResult,
} from "../types/generated/index.ts";

const EXTENSION_URL = "https://github.com/15699122/Tw2Tg/tree/main/extension";

export interface OutputSettings {
  naming_mode: string;
  filename_template: string;
  export_json: boolean;
  export_yaml: boolean;
}

export interface WebSocketDiagnostics {
  accepted: number;
  handshake_failed: number;
  auth_read_failed: number;
  auth_received: number;
  auth_succeeded: number;
  auth_failed: number;
  auth_response_failed: number;
  close_before_auth: number;
  close_after_auth: number;
}

export interface ExtensionStatusDetail {
  files_ready: boolean;
  directory: string;
  message: string;
  browser_connection?: string | null;
  native_host?: string | null;
  websocket_port?: number | null;
  websocket_authenticated?: boolean;
  websocket_connection?: string | null;
  websocket_diagnostics?: WebSocketDiagnostics | null;
  websocket_error?: string | null;
  websocket_token?: string | null;
}

export interface SettingsPageErrors {
  sidecar?: string;
  extension?: string;
}

type VolumeSliderStyle = CSSProperties & {
  "--volume-pct": string;
};

const THEME_OPTIONS: ReadonlyArray<{ value: ThemePreference; label: string; icon: IconName }> = [
  { value: "system", label: "系统", icon: "monitor" },
  { value: "light", label: "浅色", icon: "sun" },
  { value: "dark", label: "深色", icon: "moon" },
];

export interface SettingsPageProps {
  status: Pick<AppStatus, "archive_root" | "logs_root" | "app_version">;
  errors: SettingsPageErrors;
  sidecarReady: boolean;
  busy: boolean;
  runSidecar: (command: "start_sidecar" | "stop_sidecar") => void;
  extension: ExtensionStatusDetail;
  extensionBusy: boolean;
  refreshExtension: () => void;
  bootstrap?: ComponentBootstrapData | null;
  registerNativeHost: () => void;
  unregisterNativeHost: () => void;
  isWindows: boolean;
  sidecarPath?: string;
  galleryDlPath?: string | null;
  cookiesFilePath?: string;
  cookiesFileBusy?: boolean;
  cookiesFileMessage?: string;
  chooseCookiesFile?: () => void;
  clearCookiesFile?: () => void;
  copyPath: (key: string, value: string) => void;
  copied: string;
  loggingLevel: string;
  setLoggingLevel: (level: string) => void;
  maxLogFiles: string | number;
  setMaxLogFiles: (value: string) => void;
  settingsBusy: boolean;
  settingsMessage?: string;
  saveSettings: () => void;
  folderBusy?: boolean;
  openFolder?: (command: string, key: string, label: string) => void;
  themePreference?: ThemePreference;
  saveThemePreference?: (preference: ThemePreference) => void;
  themeBusy?: boolean;
  themeMessage?: string;
  notificationSettings?: NotificationSettings | null;
  setNotificationSettings?: Dispatch<SetStateAction<NotificationSettings>>;
  notificationDirty?: boolean;
  notificationBusy?: boolean;
  notificationMessage?: string;
  saveNotificationSettings?: () => void;
  chooseNotificationAudio?: () => void;
  testNotificationSound?: () => void;
  sendTestNotification?: () => void;
  outputSettings?: OutputSettings | null;
  setOutputSettings?: Dispatch<SetStateAction<OutputSettings>>;
  outputSettingsDirty?: boolean;
  outputSettingsBusy?: boolean;
  outputSettingsMessage?: string;
  saveOutputSettings?: () => void;
  recordsJson?: string;
  importArchiveRoot?: string;
  setRecordsJson?: (value: string) => void;
  setImportArchiveRoot?: (value: string) => void;
  previewBusy?: boolean;
  previewMessage?: string;
  previewResult?: RecordPreviewResult | null;
  acceptBusy?: boolean;
  acceptMessage?: string;
  acceptResult?: RecordAcceptResult | null;
  previewImport?: () => void;
  acceptImport?: (selected: number[]) => void;
  proxySettings?: NetworkSettings | null;
  proxyMode?: string;
  proxyValue: string;
  setProxyValue: (value: string) => void;
  setProxyMode: (mode: string) => void;
  proxyBusy: boolean;
  proxyMessage?: string;
  saveProxy: () => void;
  inspectProxy: (url: string) => void;
  proxyRoute?: ProxyDiagnostic | null;
  proxySystem?: ProxySystemSummary | null;
  proxyDiagnoseUrl: string;
  setProxyDiagnoseUrl: (url: string) => void;
  updateInfo?: UpdateCheckResult | null;
  updateChannel?: UpdateChannel;
  updateChannelBusy?: boolean;
  saveUpdateChannel?: (channel: UpdateChannel) => void;
  updateChecking?: boolean;
  updateDownloading?: boolean;
  updateDownloaded?: DownloadedUpdateResult | null;
  updateMessage?: string;
  checkForUpdates?: () => void;
  downloadUpdate?: () => void;
  openUpdateFolder?: () => void;
  onMigrationImported?: () => void;
  expandedSections: Record<string, boolean | undefined>;
  toggleSettingsSection: (section: string) => void;
}

export default function SettingsPage({
  status,
  errors,
  sidecarReady,
  busy,
  runSidecar,
  extension,
  extensionBusy,
  refreshExtension,
  bootstrap,
  registerNativeHost,
  unregisterNativeHost,
  isWindows,
  galleryDlPath,
  cookiesFilePath = "",
  cookiesFileBusy = false,
  cookiesFileMessage = "",
  chooseCookiesFile = () => {},
  clearCookiesFile = () => {},
  copyPath,
  copied,
  loggingLevel,
  setLoggingLevel,
  maxLogFiles,
  setMaxLogFiles,
  settingsBusy,
  settingsMessage,
  saveSettings,
  themePreference = "system",
  saveThemePreference = () => {},
  themeBusy = false,
  themeMessage = "",
  notificationSettings = null,
  setNotificationSettings = () => {},
  notificationDirty = true,
  notificationBusy = false,
  notificationMessage = "",
  saveNotificationSettings = () => {},
  chooseNotificationAudio = () => {},
  testNotificationSound = () => {},
  sendTestNotification = () => {},
  outputSettings,
  setOutputSettings = () => {},
  outputSettingsDirty = true,
  outputSettingsBusy = false,
  outputSettingsMessage = "",
  saveOutputSettings = () => {},
  recordsJson = "",
  importArchiveRoot = "",
  setRecordsJson = () => {},
  setImportArchiveRoot = () => {},
  previewBusy = false,
  previewMessage = "",
  previewResult = null,
  acceptBusy = false,
  acceptMessage = "",
  acceptResult = null,
  previewImport = () => {},
  acceptImport = () => {},
  proxySettings,
  proxyMode,
  proxyValue,
  setProxyValue,
  setProxyMode,
  proxyBusy,
  proxyMessage,
  saveProxy,
  inspectProxy,
  proxyRoute,
  proxySystem,
  proxyDiagnoseUrl,
  setProxyDiagnoseUrl,
  updateInfo = null,
  updateChannel = "stable",
  updateChannelBusy = false,
  saveUpdateChannel = () => {},
  updateChecking = false,
  updateDownloading = false,
  updateDownloaded = null,
  updateMessage = "",
  checkForUpdates = () => {},
  downloadUpdate = () => {},
  openUpdateFolder = () => {},
  onMigrationImported = () => {},
  expandedSections,
  toggleSettingsSection,
}: SettingsPageProps): ReactElement {
  const volumeSliderStyle: VolumeSliderStyle = {
    "--volume-pct": `${notificationSettings?.sound_volume ?? 70}%`,
  };
  const soundEnabled = Boolean(notificationSettings?.sound_enabled ?? false);
  const desktopToastEnabled = Boolean(notificationSettings?.desktop_toast_enabled ?? true);
  const anyNotificationChannelEnabled = soundEnabled || desktopToastEnabled;

  return (
    <>
      <PageHeader
        eyebrow="XARCHIVE / SETTINGS"
        title="应用设置"
        description="管理归档输出、记录导入、运行组件、日志和浏览器连接。"
        action={
          <Button variant="outline" size="sm" onClick={refreshExtension} disabled={extensionBusy}>
            <Icon name="refresh" size={14} />
            {extensionBusy ? "检测中…" : "重新检测"}
          </Button>
        }
      />
      <div className="settings-layout">
        <h2 className="settings-group-heading">外观与偏好</h2>
        <SettingsSection
          id="theme-settings"
          title="外观主题"
          description="选择跟随系统，或固定使用浅色/深色主题。"
          icon="contrast"
          className="theme-settings-card"
          actions={
            <div
              id="theme-preference"
              className="batch-preset-group theme-segmented"
              role="radiogroup"
              aria-label="外观主题"
            >
              {THEME_OPTIONS.map(({ value, label, icon }) => {
                const active = themePreference === value;
                return (
                  <button
                    key={value}
                    type="button"
                    role="radio"
                    aria-checked={active}
                    disabled={themeBusy}
                    className={`batch-preset-btn theme-segment-btn${active ? " is-active" : ""}`}
                    onClick={() => saveThemePreference(value)}
                  >
                    <Icon name={icon} size={13} />
                    <span>{label}</span>
                  </button>
                );
              })}
            </div>
          }
        >
          <div className="theme-settings-note-row">
            <p className="settings-help settings-help-compact">
              即时生效；原生标题栏与系统对话框仍跟随系统外观。
            </p>
            {themeMessage && (
              <span
                className={
                  statusMessageClass(themeMessage).includes("error")
                    ? "settings-message-error"
                    : "ui-badge ui-badge-success"
                }
                role="status"
              >
                {themeMessage}
              </span>
            )}
          </div>
        </SettingsSection>
        <SettingsSection
          id="notification-settings"
          title="通知与提醒"
          description="配置归档完成提示音（内置/自定义音频）与桌面系统通知。"
          icon="bell"
          expanded={expandedSections.notification ?? false}
          onToggle={() => toggleSettingsSection("notification")}
        >
          <div className="settings-section-content">
            <div className="notification-toggle-list">
              <div className="notification-toggle-row">
                <div className="notification-toggle-copy">
                  <strong>启用完成提示音</strong>
                  <small>归档完成或触发提醒时播放提示音</small>
                </div>
                <Toggle
                  checked={notificationSettings?.sound_enabled ?? false}
                  disabled={notificationBusy}
                  onCheckedChange={(value) =>
                    setNotificationSettings((current) => ({ ...current, sound_enabled: value }))
                  }
                  aria-label="启用完成提示音"
                />
              </div>
              <div className="notification-toggle-row">
                <div className="notification-toggle-copy">
                  <strong>启用桌面系统通知</strong>
                  <small>通过操作系统原生通知中心弹出提醒</small>
                </div>
                <Toggle
                  checked={notificationSettings?.desktop_toast_enabled ?? true}
                  disabled={notificationBusy}
                  onCheckedChange={(value) =>
                    setNotificationSettings((current) => ({
                      ...current,
                      desktop_toast_enabled: value,
                    }))
                  }
                  aria-label="启用桌面系统通知"
                />
              </div>
              <div
                className={`notification-toggle-row${anyNotificationChannelEnabled ? "" : " is-disabled"}`}
              >
                <div className="notification-toggle-copy">
                  <strong>归档完成时提醒</strong>
                  <small>单条推文（3 秒聚合）或账号批次完成时触发</small>
                </div>
                <Toggle
                  checked={notificationSettings?.notify_on_complete ?? true}
                  disabled={notificationBusy || !anyNotificationChannelEnabled}
                  onCheckedChange={(value) =>
                    setNotificationSettings((current) => ({
                      ...current,
                      notify_on_complete: value,
                    }))
                  }
                  aria-label="归档完成时提醒"
                />
              </div>
              <div
                className={`notification-toggle-row${anyNotificationChannelEnabled ? "" : " is-disabled"}`}
              >
                <div className="notification-toggle-copy">
                  <strong>限流/异常停止时提醒</strong>
                  <small>遇到 429 限流暂停队列、鉴权失效或失败时触发</small>
                </div>
                <Toggle
                  checked={notificationSettings?.notify_on_attention ?? true}
                  disabled={notificationBusy || !anyNotificationChannelEnabled}
                  onCheckedChange={(value) =>
                    setNotificationSettings((current) => ({
                      ...current,
                      notify_on_attention: value,
                    }))
                  }
                  aria-label="限流/异常停止时提醒"
                />
              </div>
              <div
                className={`notification-toggle-row${desktopToastEnabled ? "" : " is-disabled"}`}
              >
                <div className="notification-toggle-copy">
                  <strong>窗口在前台时静默桌面通知</strong>
                  <small>主窗口处于激活焦点时不弹出系统通知气泡</small>
                </div>
                <Toggle
                  checked={notificationSettings?.suppress_when_focused ?? true}
                  disabled={notificationBusy || !desktopToastEnabled}
                  onCheckedChange={(value) =>
                    setNotificationSettings((current) => ({
                      ...current,
                      suppress_when_focused: value,
                    }))
                  }
                  aria-label="窗口在前台时静默桌面通知"
                />
              </div>
            </div>
            <div
              className={`settings-fields notification-sound-fields${notificationSettings?.sound_enabled ? "" : " is-disabled"}`}
            >
              <div className="settings-field">
                <label htmlFor="notification-sound-source">提示音来源</label>
                <select
                  id="notification-sound-source"
                  value={notificationSettings?.sound_source || "builtin"}
                  disabled={notificationBusy || !notificationSettings?.sound_enabled}
                  onChange={(event) =>
                    setNotificationSettings((current) => ({
                      ...current,
                      sound_source: event.target.value,
                    }))
                  }
                >
                  <option value="builtin">内置温和提示音</option>
                  <option value="custom">自定义本地音频（.wav / .mp3 / .ogg）</option>
                </select>
              </div>
              {notificationSettings?.sound_source === "custom" && (
                <div className="settings-field">
                  <label>自定义音频文件</label>
                  <div className="settings-field-inline">
                    <code className="path-empty-text">
                      {notificationSettings?.custom_sound_path || "未选择文件"}
                    </code>
                    <Button
                      size="sm"
                      variant="outline"
                      disabled={notificationBusy || !notificationSettings?.sound_enabled}
                      onClick={chooseNotificationAudio}
                    >
                      <Icon name="folder" size={14} />选择音频文件
                    </Button>
                  </div>
                </div>
              )}
              <div className="settings-field">
                <label htmlFor="notification-sound-volume">提示音音量</label>
                <div className="notification-volume-control">
                  <input
                    id="notification-sound-volume"
                    className="notification-volume-slider"
                    type="range"
                    min="0"
                    max="100"
                    value={notificationSettings?.sound_volume ?? 70}
                    style={volumeSliderStyle}
                    disabled={notificationBusy || !notificationSettings?.sound_enabled}
                    onChange={(event) =>
                      setNotificationSettings((current) => ({
                        ...current,
                        sound_volume: Number(event.target.value),
                      }))
                    }
                  />
                  <span className="notification-volume-value">
                    {notificationSettings?.sound_volume ?? 70}%
                  </span>
                </div>
              </div>
            </div>
            <p className="settings-help settings-help-compact">
              连续完成多条推文时会自动按 3
              秒聚合为一条汇总通知，避免通知刷屏。若自定义音频缺失或解码失败，将自动降级为内置提示音。
            </p>
            {notificationMessage && (
              <p className={statusMessageClass(notificationMessage)} role="status">
                {notificationMessage}
              </p>
            )}
            <div className="config-card-footer">
              <div className="button-row" style={{ marginTop: 0 }}>
                <Button
                  size="sm"
                  variant="outline"
                  disabled={notificationBusy || !notificationSettings?.sound_enabled}
                  onClick={testNotificationSound}
                >
                  试听提示音
                </Button>
                <Button
                  size="sm"
                  variant="outline"
                  disabled={notificationBusy || !anyNotificationChannelEnabled}
                  onClick={sendTestNotification}
                >
                  发送测试提醒
                </Button>
              </div>
              <div className="config-footer-actions">
                <Button
                  size="sm"
                  variant={notificationDirty ? "default" : "outline"}
                  disabled={notificationBusy || !notificationDirty}
                  onClick={() => saveNotificationSettings()}
                >
                  {notificationBusy ? "保存中…" : "保存通知设置"}
                </Button>
              </div>
            </div>
          </div>
        </SettingsSection>
        <SettingsSection
          id="output-settings"
          title="归档输出设置"
          description="任务在提交时固定使用当前设置；已提交任务不会随全局设置改变。"
          icon="file"
          expanded={expandedSections.output ?? false}
          onToggle={() => toggleSettingsSection("output")}
        >
          <div className="settings-section-content">
            <div className="notification-toggle-list">
              <div className="notification-toggle-row">
                <div className="notification-toggle-copy">
                  <strong>
                    <label htmlFor="output-naming-mode">媒体命名</label>
                  </strong>
                  <small>控制归档媒体保存到本地时的文件命名方式</small>
                </div>
                <select
                  id="output-naming-mode"
                  className="batch-media-select"
                  value={outputSettings?.naming_mode || "original"}
                  disabled={outputSettingsBusy}
                  onChange={(event) =>
                    setOutputSettings((current) => ({
                      ...current,
                      naming_mode: event.target.value,
                    }))
                  }
                >
                  <option value="original">保留原始文件名</option>
                  <option value="template">使用模板命名</option>
                </select>
              </div>
              {outputSettings?.naming_mode === "template" && (
                <div className="notification-toggle-row">
                  <div className="notification-toggle-copy">
                    <strong>
                      <label htmlFor="output-filename-template">文件名模板</label>
                    </strong>
                    <small>
                      支持 <code>{"{username}_{tweet_id}_{index}"}</code> 等占位符
                    </small>
                  </div>
                  <input
                    id="output-filename-template"
                    className="output-template-input"
                    value={outputSettings.filename_template}
                    maxLength={512}
                    disabled={outputSettingsBusy}
                    onChange={(event) =>
                      setOutputSettings((current) => ({
                        ...current,
                        filename_template: event.target.value,
                      }))
                    }
                    placeholder="{username}_{tweet_id}_{index}"
                  />
                </div>
              )}
              <div className="notification-toggle-row">
                <div className="notification-toggle-copy">
                  <strong>导出 tweet.json</strong>
                  <small>在归档目录旁同步写入 JSON 格式元数据文件</small>
                </div>
                <Toggle
                  checked={outputSettings?.export_json ?? true}
                  disabled={outputSettingsBusy}
                  onCheckedChange={(value) =>
                    setOutputSettings((current) => ({ ...current, export_json: value }))
                  }
                  aria-label="导出 tweet.json"
                />
              </div>
              <div className="notification-toggle-row">
                <div className="notification-toggle-copy">
                  <strong>导出 tweet.yaml</strong>
                  <small>在归档目录旁同步写入 YAML 格式元数据文件</small>
                </div>
                <Toggle
                  checked={outputSettings?.export_yaml ?? true}
                  disabled={outputSettingsBusy}
                  onCheckedChange={(value) =>
                    setOutputSettings((current) => ({ ...current, export_yaml: value }))
                  }
                  aria-label="导出 tweet.yaml"
                />
              </div>
            </div>
            <details className="config-rules-details">
              <summary>查看输出与恢复机制说明</summary>
              <div className="config-rules-body">
                <p className="settings-help settings-help-compact">
                  新任务和新批次使用版本化 JSON/YAML 输出快照；已有任务与批次保留原有命名及
                  JSON/TXT 语义。
                </p>
                <p className="settings-help settings-help-compact" role="note" style={{ marginTop: 6 }}>
                  关闭 tweet.json 和 tweet.yaml
                  导出不删除数据库中的归档资料。内部恢复清单只保存 Tweet
                  与媒体的身份、路径、大小和校验值，不复制正文、作者资料或回复/引用关系；提交前会另存任务绑定的业务元数据候选，供中断恢复使用，提交成功时在同一事务中清除该临时副本。
                </p>
              </div>
            </details>
            {outputSettingsMessage && <p className={statusMessageClass(outputSettingsMessage)} role="status">{outputSettingsMessage}</p>}
            <div className="config-card-footer">
              <span className="config-footer-note">
                关闭导出不会删除数据库中的归档资料。
              </span>
              <div className="config-footer-actions">
                <Button
                  size="sm"
                  variant={outputSettingsDirty ? "default" : "outline"}
                  disabled={outputSettingsBusy || !outputSettingsDirty}
                  onClick={saveOutputSettings}
                >
                  {outputSettingsBusy ? "保存中…" : "保存输出设置"}
                </Button>
              </div>
            </div>
          </div>
        </SettingsSection>
        <h2 className="settings-group-heading">数据管理</h2>
        <ArchiveMigrationCard
          archiveRoot={status?.archive_root || ""}
          copyPath={copyPath}
          copied={copied}
          expanded={expandedSections.archiveMigration ?? true}
          onToggle={() => toggleSettingsSection("archiveMigration")}
          onImported={onMigrationImported}
        />
        <SettingsSection
          id="record-import-settings"
          title="记录导入"
          description="导出已归档记录或预览并提交导入记录。"
          icon="file"
          expanded={expandedSections.recordImport ?? false}
          onToggle={() => toggleSettingsSection("recordImport")}
        >
          <div className="settings-section-content">
            <RecordImportPanels
              recordsJson={recordsJson}
              archiveRoot={importArchiveRoot}
              setRecordsJson={setRecordsJson}
              setArchiveRoot={setImportArchiveRoot}
              previewBusy={previewBusy}
              previewMessage={previewMessage}
              previewResult={previewResult}
              acceptBusy={acceptBusy}
              acceptMessage={acceptMessage}
              acceptResult={acceptResult}
              previewImport={previewImport}
              acceptImport={acceptImport}
            />
          </div>
        </SettingsSection>
        <h2 className="settings-group-heading">运行组件与连接</h2>
        <SettingsSection id="bootstrap-settings" title="Core Bootstrap" description="查看本地运行组件的可用状态。" icon="package" expanded={expandedSections.bootstrap ?? false} onToggle={() => toggleSettingsSection("bootstrap")}>
          <div className="settings-section-content bootstrap-content">
            <ComponentBootstrapStatus bootstrap={bootstrap} />
            <p className="settings-help bootstrap-footnote">
              仅启用经过固定 catalog 校验的本地组件版本。
            </p>
          </div>
        </SettingsSection>
        <SettingsSection id="sidecar-settings" title="Sidecar 配置" description={<>查看归档处理服务和 <span className="mono-text">gallery-dl</span> 路径。</>} icon="activity" expanded={expandedSections.sidecar ?? false} onToggle={() => toggleSettingsSection("sidecar")}>
          <div className="settings-section-content">
            <div className="sidecar-status-bar">
              <div className="sidecar-status-indicator">
                <i className={`dot ${sidecarReady ? "dot-online" : "dot-muted"}`} />
                <strong>{sidecarReady ? "运行中" : "未启动"}</strong>
                <span>
                  {sidecarReady ? "已完成 hello → ready 握手" : "当前未检测到可用的运行进程"}
                </span>
              </div>
              <div className="sidecar-status-actions">
                <Button
                  size="sm"
                  disabled={busy || sidecarReady}
                  onClick={() => runSidecar("start_sidecar")}
                >
                  <Icon name="play" size={14} />启动 Sidecar
                </Button>
                <Button
                  size="sm"
                  variant="outline"
                  disabled={busy || !sidecarReady}
                  onClick={() => runSidecar("stop_sidecar")}
                >
                  <Icon name="stop" size={14} />停止
                </Button>
              </div>
            </div>
            {errors.sidecar && <Alert message={errors.sidecar} />}
            <p className="settings-help settings-help-compact">
              使用 JSONL 协议与桌面端通信，由 <code>gallery-dl</code> 提取媒体元数据并交由{" "}
              <code>aria2</code> 传输下载。
            </p>
            {galleryDlPath && (
              <div className="settings-subsection">
                <CopyablePath label="gallery-dl 可执行文件" value={galleryDlPath} copied={copied === "sidecar"} onCopy={() => copyPath("sidecar", galleryDlPath)} />
              </div>
            )}
            <div className="settings-subsection">
              <div className="settings-field">
                <label htmlFor="cookies-file-path">cookies.txt 文件路径（可选兜底）</label>
                <p className="settings-help">
                  浏览器扩展发起批量归档时会自动透传当前会话 Cookie；仅在未使用扩展或扩展未登录时，才需要手动指定
                  Netscape 格式的 <code>cookies.txt</code>。
                </p>
                {cookiesFilePath ? (
                  <>
                    <CopyablePath
                      label="当前 cookies.txt"
                      value={cookiesFilePath}
                      copied={copied === "cookies-file"}
                      onCopy={() => copyPath("cookies-file", cookiesFilePath)}
                    />
                    <div className="button-row">
                      <Button
                        id="cookies-file-path"
                        size="sm"
                        variant="outline"
                        disabled={cookiesFileBusy}
                        onClick={chooseCookiesFile}
                      >
                        <Icon name="folder" size={14} />
                        {cookiesFileBusy ? "保存中…" : "更换 cookies.txt"}
                      </Button>
                      <Button
                        size="sm"
                        variant="outline"
                        disabled={cookiesFileBusy}
                        onClick={clearCookiesFile}
                      >
                        清除
                      </Button>
                    </div>
                  </>
                ) : (
                  <div className="path-display path-display-inline">
                    <Icon name="file" size={15} />
                    <span className="path-empty-text">未指定（默认透传扩展 Cookie）</span>
                    <Button
                      id="cookies-file-path"
                      size="sm"
                      variant="outline"
                      disabled={cookiesFileBusy}
                      onClick={chooseCookiesFile}
                    >
                      <Icon name="folder" size={14} />
                      {cookiesFileBusy ? "保存中…" : "选择 cookies.txt"}
                    </Button>
                  </div>
                )}
                {cookiesFileMessage && (
                  <span className={statusMessageClass(cookiesFileMessage)} role="status">
                    {cookiesFileMessage}
                  </span>
                )}
              </div>
            </div>
          </div>
        </SettingsSection>
        <SettingsSection id="extension-settings" title="浏览器 Extension" description="查看浏览器扩展文件与连接状态，管理连接配置。" icon="extension" expanded={expandedSections.extension ?? false} onToggle={() => toggleSettingsSection("extension")}>
          <div className="settings-section-content">
            <p className="settings-help">
              Full Package 会预置 Extension；Core Package 用户可从 GitHub
              下载扩展并按下方浏览器指南加载。
            </p>
            <StatusRow
              icon="browser"
              showIcon={false}
              label={extension.files_ready ? "Extension 文件已就绪" : "未找到完整 Extension"}
              detail={
                extensionBusy
                  ? "正在重新检测 Extension、Native Host 和浏览器状态。"
                  : extension.message
              }
              ready={extension.files_ready && extension.browser_connection === "connected"}
            />
            {errors.extension && <Alert message={errors.extension} />}
            <CopyablePath
              label="Extension 目录"
              value={extension.directory}
              copied={copied === "extension"}
              onCopy={() => copyPath("extension", extension.directory)}
            />
            <div className="extension-websocket-status">
              <div>
                <span>Native Host 注册</span>
                <strong>
                  {extension.native_host === "registered"
                    ? "已注册"
                    : extension.native_host === "not_registered"
                      ? "未注册"
                      : extension.native_host === "missing"
                        ? "文件缺失"
                        : extension.native_host === "error"
                          ? "检测失败"
                          : "状态未知"}
                </strong>
              </div>
              <div>
                <span>WebSocket 端口</span>
                <strong>{extension.websocket_port || "未启动"}</strong>
              </div>
              <div>
                <span>认证状态</span>
                <strong>{extension.websocket_authenticated ? "已认证" : "未认证"}</strong>
              </div>
              <div><span>Desktop 观察</span><strong>{extension.websocket_connection === "connected" ? "已连接" : extension.websocket_connection === "disconnected" ? "已断开" : extension.websocket_connection === "unknown" ? "状态未知" : "未启动"}</strong></div>
              {extension.websocket_diagnostics && (
                <div className="extension-websocket-diagnostics"><span>连接诊断计数（历史累计）</span><dl>
                    {(
                      [
                        ["接受", extension.websocket_diagnostics.accepted],
                        ["握手失败", extension.websocket_diagnostics.handshake_failed],
                        ["认证读取失败", extension.websocket_diagnostics.auth_read_failed],
                        ["收到认证", extension.websocket_diagnostics.auth_received],
                        ["认证成功", extension.websocket_diagnostics.auth_succeeded],
                        ["认证失败", extension.websocket_diagnostics.auth_failed],
                        ["认证响应失败", extension.websocket_diagnostics.auth_response_failed],
                        ["认证前关闭", extension.websocket_diagnostics.close_before_auth],
                        ["认证后关闭", extension.websocket_diagnostics.close_after_auth],
                      ] as const
                    ).map(([label, value]) => (
                      <div key={label}>
                        <dt>{label}</dt>
                        <dd>{value}</dd>
                      </div>
                    ))}
                  </dl>
                </div>
              )}
              {extension.websocket_error && (
                <p className="settings-message settings-message-error" role="status">
                  WebSocket：{extension.websocket_error}
                </p>
              )}
              {extension.websocket_token && (
                <CopyablePath
                  label="Extension 配对 token（复制到 Extension 设置）"
                  value={extension.websocket_token}
                  copied={copied === "websocket-token"}
                  onCopy={() => {
                    if (extension.websocket_token) {
                      copyPath("websocket-token", extension.websocket_token);
                    }
                  }}
                />
              )}
            </div>
            <div className="extension-actions">
              <Button variant="outline" size="sm" disabled={extensionBusy} onClick={refreshExtension}>
                <Icon name="refresh" size={14} />刷新 Extension 状态
              </Button>
              <Button
                variant="outline"
                size="sm"
                onClick={() => window.open(EXTENSION_URL, "_blank", "noopener,noreferrer")}
              >
                <Icon name="extension" size={14} />打开 GitHub Extension 目录
              </Button>
              {isWindows && (
                <>
                  <Button
                    size="sm"
                    disabled={extensionBusy || extension.native_host === "missing"}
                    onClick={registerNativeHost}
                  >
                    {extensionBusy ? "处理中…" : "注册 / 修复 Native Host"}
                  </Button>
                  <Button
                    variant="outline"
                    size="sm"
                    disabled={extensionBusy || extension.native_host !== "registered"}
                    onClick={unregisterNativeHost}
                  >
                    取消注册
                  </Button>
                </>
              )}
            </div>
            <ExtensionGuide />
          </div>
        </SettingsSection>
        <div className="settings-layout-secondary">
          <h2 className="settings-group-heading">系统与网络</h2>
          <SettingsSection id="logging-settings" title="日志设置" description="设置日志级别和保留数量，查看日志目录。" icon="file" expanded={expandedSections.logging ?? false} onToggle={() => toggleSettingsSection("logging")}>
            <p className="settings-help">
              日志文件保存在应用程序旁的 <code>logs</code> 文件夹中。
            </p>
            <div className="settings-section-content logging-content">
              <CopyablePath
                label="日志目录"
                value={status.logs_root}
                copied={copied === "logs"}
                onCopy={() => copyPath("logs", status.logs_root)}
              />
              <div className="settings-fields">
                <div className="settings-field">
                  <label htmlFor="logging-level">日志等级</label>
                  <select
                    id="logging-level"
                    value={loggingLevel}
                    onChange={(event) => setLoggingLevel(event.target.value)}
                  >
                    <option value="error">Error</option>
                    <option value="warning">Warning</option>
                    <option value="info">Info</option>
                    <option value="debug">Debug</option>
                    <option value="silent">Silent</option>
                  </select>
                </div>
                <div className="settings-field">
                  <label htmlFor="max-log-files">最大日志文件数</label>
                  <input
                    id="max-log-files"
                    type="number"
                    min="1"
                    max="100"
                    value={maxLogFiles}
                    onChange={(event) => setMaxLogFiles(event.target.value)}
                  />
                </div>
                <Button
                  className="settings-save-button"
                  size="sm"
                  disabled={settingsBusy}
                  onClick={saveSettings}
                >
                  {settingsBusy ? "保存中…" : "保存日志设置"}
                </Button>
                {settingsMessage && (
                  <span className={statusMessageClass(settingsMessage)} role="status">
                    {settingsMessage}
                  </span>
                )}
              </div>
            </div>
          </SettingsSection>
          <ProxySettings
            settings={proxySettings}
            mode={proxyMode}
            value={proxyValue}
            setValue={setProxyValue}
            setMode={setProxyMode}
            busy={proxyBusy}
            message={proxyMessage}
            onSave={saveProxy}
            onInspect={inspectProxy}
            route={proxyRoute}
            system={proxySystem}
            diagnoseUrl={proxyDiagnoseUrl}
            setDiagnoseUrl={setProxyDiagnoseUrl}
            expanded={expandedSections.proxy ?? false}
            onToggle={() => toggleSettingsSection("proxy")}
          />
          <SettingsSection
            id="update-settings"
            title="应用更新"
            description="检测 GitHub Releases 新版本并下载便携更新包。"
            icon="refresh"
            expanded={expandedSections.update ?? false}
            onToggle={() => toggleSettingsSection("update")}
          >
            <div className="settings-section-content update-settings-content">
              <div className="update-channel-card">
                <div className="update-channel-copy">
                  <div className="update-channel-title">更新通道</div>
                  <div className="update-channel-desc">
                    {updateChannel === "beta"
                      ? "优先接收实验性新特性与先行体验版本"
                      : "仅接收经过完整验证的正式稳定版本"}
                  </div>
                </div>
                <div className="update-channel-segmented" role="radiogroup" aria-label="更新通道">
                  <button
                    type="button"
                    role="radio"
                    aria-checked={updateChannel === "stable"}
                    className={`update-channel-option${updateChannel === "stable" ? " is-active" : ""}`}
                    disabled={updateChannelBusy || updateChecking || updateDownloading}
                    onClick={() => saveUpdateChannel("stable")}
                  >
                    正式版 (Stable)
                  </button>
                  <button
                    type="button"
                    role="radio"
                    aria-checked={updateChannel === "beta"}
                    className={`update-channel-option is-beta${updateChannel === "beta" ? " is-active" : ""}`}
                    disabled={updateChannelBusy || updateChecking || updateDownloading}
                    onClick={() => saveUpdateChannel("beta")}
                  >
                    <span>预览版 (Beta)</span>
                    <span className="update-channel-dot" aria-hidden="true" />
                  </button>
                </div>
              </div>
              <div className="sidecar-status-bar">
                <div className="sidecar-status-indicator">
                  <span className="bootstrap-catalog-badge">v{status.app_version}</span>
                  <span>
                    下载时会校验 GitHub Releases 提供的 SHA-256 摘要，未通过校验不会保留文件。
                  </span>
                </div>
                <div className="sidecar-status-actions">
                  <Button
                    size="sm"
                    variant="outline"
                    disabled={updateChecking || updateDownloading || updateChannelBusy}
                    onClick={checkForUpdates}
                  >
                    <Icon name="refresh" size={14} />
                    {updateChecking ? "检查中…" : "检查更新"}
                  </Button>
                  {updateInfo?.update_available &&
                    updateInfo.download_url &&
                    updateInfo.sha256_hex && (
                      <Button
                        size="sm"
                        disabled={updateDownloading || updateChecking}
                        onClick={downloadUpdate}
                      >
                        {updateDownloading ? "下载并校验中…" : `下载 v${updateInfo.latest_version}`}
                      </Button>
                    )}
                  {updateDownloaded && (
                    <Button size="sm" variant="outline" onClick={openUpdateFolder}>
                      打开更新目录
                    </Button>
                  )}
                </div>
              </div>
              {updateInfo && (
                <div className="update-result-block">
                  <div className="settings-help update-latest-line">
                    最新版本：<code className="mono-inline">v{updateInfo.latest_version}</code>
                    {updateInfo.is_prerelease && <span className="update-prerelease-pill">Beta</span>}
                    （{updateInfo.update_available ? "有可用更新" : "当前已是最新"}）
                  </div>
                  {updateInfo.release_notes && (
                    <div className="release-notes-panel">
                      <ReleaseNotesMarkdown markdown={updateInfo.release_notes} />
                    </div>
                  )}
                </div>
              )}
              {updateDownloaded && (
                <CopyablePath
                  label="已校验更新文件"
                  value={updateDownloaded.path}
                  copied={copied === "update-file"}
                  onCopy={() => copyPath("update-file", updateDownloaded.path)}
                />
              )}
              {updateMessage && (
                <p className={statusMessageClass(updateMessage)} role="status">
                  {updateMessage}
                </p>
              )}
            </div>
          </SettingsSection>
        </div>
      </div>
    </>
  );
}

interface ProxySettingsProps {
  settings?: NetworkSettings | null;
  mode?: string;
  value: string;
  setValue: (value: string) => void;
  setMode: (mode: string) => void;
  busy: boolean;
  message?: string;
  onSave: () => void;
  onInspect: (url: string) => void;
  route?: ProxyDiagnostic | null;
  system?: ProxySystemSummary | null;
  diagnoseUrl: string;
  setDiagnoseUrl: (url: string) => void;
  expanded: boolean;
  onToggle: () => void;
}

function ProxySettings({
  settings,
  mode,
  value,
  setValue,
  setMode,
  busy,
  message,
  onSave,
  onInspect,
  route,
  system,
  diagnoseUrl,
  setDiagnoseUrl,
  expanded,
  onToggle,
}: ProxySettingsProps): ReactElement {
  const selected = proxyModeOption(mode ?? settings?.proxy_mode ?? "system");
  const rawStatus = proxyStatusText(settings);
  const status = typeof rawStatus === "string" ? { tone: "muted", text: rawStatus } : rawStatus;
  const coverage = proxyCoverageText(settings);
  const validation = validateManualProxy(selected.value, value);
  const pending =
    settings && (selected.value !== settings.proxy_mode || String(value ?? "").trim() !== "");
  // Only the backend knows which resolver backs `System`, so the summary is
  // derived from its answer rather than from the selected mode.
  const systemRows = systemProxyRows(system);
  const childCoverage = proxyChildCoverageText(system ? system.child_coverage : null);
  return (
    <SettingsSection id="proxy-settings" title="网络代理" description="配置组件下载、媒体提取和 Telegram 上传的网络代理。" icon="browser" expanded={expanded} onToggle={onToggle}>
      <div className="settings-section-content">
        <div className="settings-fields">
          <div className="settings-field">
            <label htmlFor="proxy-mode">代理模式</label>
            <select
              id="proxy-mode"
              value={selected.value}
              disabled={busy}
              onChange={(event) => setMode(event.target.value)}
            >
              {PROXY_MODES.map((item) => (
                <option key={item.value} value={item.value}>
                  {item.label}
                </option>
              ))}
            </select>
          </div>
          {selected.value === "manual" && (
            <div className="settings-field">
              <label htmlFor="proxy-value">代理地址</label>
              <input id="proxy-value" className="mono-input" type="text" autoComplete="off" spellCheck={false} placeholder="http://proxy.example:8080" value={value} disabled={busy} onChange={(event) => setValue(event.target.value)} aria-describedby="proxy-status" />
            </div>
          )}
        </div>
        <div className="proxy-status-group">
          <p id="proxy-status" className={`proxy-status proxy-status-${status.tone}`} role="status">
            {status.text}
          </p>
          {pending && <p className="proxy-help">更改尚未保存；当前状态仍显示已读取的配置。</p>}
          {settings && settings.proxy_configured && !settings.proxy_active && (
            <p className="proxy-help">已保存的代理地址不会被读取或显示，仅用于切换回手动模式。</p>
          )}
          {coverage && <p className="proxy-help">{coverage}</p>}
        </div>
        {systemRows.length > 0 && (
          <details className="proxy-system-details">
            <summary>当前系统代理配置</summary>
            <dl className="proxy-summary">
              {systemRows.map((row) => (
                <div className="proxy-summary-row" key={row.label}>
                  <dt>{row.label}</dt>
                  <dd>{row.value}</dd>
                </div>
              ))}
            </dl>
            <p className="proxy-help">
              配置变化由系统通知自动感知，解析结果会在配置修订号变化后失效。
            </p>
            {childCoverage && (
              <p className={`proxy-help proxy-coverage-${childCoverage}`}>{childCoverage}</p>
            )}
          </details>
        )}
        {route && (
          <div className={`proxy-help proxy-route-${route.route}`}>
            <p>
              {route.url} → {route.message}
              {route.proxy ? ` （${route.proxy}）` : ""}
            </p>
            {Array.isArray(route.candidates) && route.candidates.length > 1 && (
              <ol className="proxy-candidate-list">
                {route.candidates.map((candidate, index) => (
                  <li key={`${candidate}-${index}`}>{candidate}</li>
                ))}
              </ol>
            )}
            {Array.isArray(route.candidates) && route.candidates.length === 1 && (
              <p>
                候选：{route.candidates[0]}（来源：{route.source}）
              </p>
            )}
          </div>
        )}
        {/* `.settings-field` alone is layout-only: the label and input styling is
            scoped to `.settings-fields`. This field used to sit outside that
            container, so it rendered as an unstyled native control. */}
        <div className="settings-fields proxy-diagnose-fields">
          <div className="settings-field proxy-diagnose-field">
            <label htmlFor="proxy-diagnose-url">路由检测地址</label>
            <div className="proxy-diagnose-inline">
              <input id="proxy-diagnose-url" className="mono-input" type="text" autoComplete="off" spellCheck={false} placeholder="https://api.telegram.org" value={diagnoseUrl} disabled={busy} onChange={(event) => setDiagnoseUrl(event.target.value)} aria-describedby="proxy-diagnose-help" />
              <Button
                variant="outline"
                size="sm"
                disabled={busy}
                onClick={() => onInspect(diagnoseUrl)}
              >
                检测当前路由
              </Button>
            </div>
          </div>
        </div>
        {validation && (
          <p className="settings-message settings-message-error" role="alert">
            {validation}
          </p>
        )}
        {message && (
          <p className={statusMessageClass(message)} role="status">
            {message}
          </p>
        )}
        <div className="config-card-footer">
          <span id="proxy-diagnose-help" className="config-footer-note">
            仅解析路由，不会发送请求，也不会显示令牌或代理密码。
          </span>
          <div className="config-footer-actions">
            <Button
              size="sm"
              variant={pending ? "default" : "outline"}
              disabled={busy || !pending || Boolean(validation)}
              onClick={onSave}
            >
              {busy ? "保存中…" : "保存代理设置"}
            </Button>
          </div>
        </div>
      </div>
    </SettingsSection>
  );
}

function ExtensionGuide(): ReactElement {
  return (
    <details className="extension-guide">
      <summary>
        <Icon name="info" size={16} />未检测到浏览器连接？查看加载步骤
      </summary>
      <div className="guide-grid">
        <div>
          <h4>Microsoft Edge</h4>
          <ol>
            <li>
              打开 <code>edge://extensions</code>。
            </li>
            <li>开启“开发人员模式”。</li>
            <li>点击“加载解压缩的扩展”。</li>
            <li>
              选择 XArchive 目录中的 <code>extension</code> 文件夹。
            </li>
            <li>
              确认扩展已启用，然后打开或刷新 <code>https://x.com/</code>。
            </li>
            <li>返回 XArchive，点击“重新检测”。</li>
          </ol>
        </div>
        <div>
          <h4>Google Chrome</h4>
          <ol>
            <li>
              打开 <code>chrome://extensions</code>。
            </li>
            <li>开启“开发者模式”。</li>
            <li>点击“加载已解压的扩展程序”。</li>
            <li>
              选择 XArchive 目录中的 <code>extension</code> 文件夹。
            </li>
            <li>
              确认扩展已启用，然后打开或刷新 <code>https://x.com/</code>。
            </li>
            <li>返回 XArchive，点击“重新检测”。</li>
          </ol>
        </div>
      </div>
    </details>
  );
}
