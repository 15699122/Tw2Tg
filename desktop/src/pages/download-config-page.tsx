import { useEffect, useState } from "react";
import type { Dispatch, ReactElement, ReactNode, SetStateAction } from "react";
import { invoke } from "@tauri-apps/api/core";
import { Button } from "../components/ui/button";
import { Toggle } from "../components/ui/toggle";
import Icon from "../components/icon.tsx";
import CopyablePath from "../components/copyable-path.tsx";
import SettingsSection from "../components/settings-section.tsx";
import { Badge } from "../components/ui/badge";
import { aria2StatusText } from "../lib/ui-state.ts";
import { PageHeader, Alert, PathDisplay, statusMessageClass } from "./shared.tsx";
import type { Aria2Installation } from "../types/generated/index.ts";

export interface DownloaderSettings {
  gallery_dl_json: string;
  aria2_json: string;
}

export interface ExchangePreview {
  revision: string;
  has_telegram_bot_token?: boolean;
  restart_required?: boolean;
  preserved?: readonly unknown[];
}

export interface AutoRetryConfig {
  enabled: boolean;
  max_attempts: number;
  initial_delay_seconds: number;
  max_delay_seconds: number;
  pause_queue_on_rate_limit: boolean;
}

export interface DownloadConfigPageProps {
  isWindows: boolean;
  archiveRoot?: string;
  archiveBusy?: boolean;
  chooseArchiveDirectory?: () => void;
  archiveError?: string;
  aria2: Aria2Installation;
  aria2Busy: boolean;
  aria2CustomPath?: string;
  aria2PathBusy: boolean;
  aria2PathMessage?: string;
  refreshAria2: () => void;
  downloadAria2: () => void;
  checkAria2Path: () => void;
  saveAria2Path: () => void;
  chooseAria2: () => void;
  errors?: { aria2?: string };
  copyPath?: (key: string, value: string) => void;
  copied?: string;
  expandedSections?: Record<string, boolean | undefined>;
  toggleSettingsSection?: (section: string) => void;
  downloaderSettings?: DownloaderSettings | null;
  setDownloaderSettings: Dispatch<SetStateAction<DownloaderSettings>>;
  downloaderSettingsBusy: boolean;
  downloaderSettingsMessage?: string;
  saveDownloaderSettings: () => void;
  exchangeDocument?: string;
  setExchangeDocument?: (value: string) => void;
  exchangeBusy?: boolean;
  exchangeMessage?: string;
  exchangePreview?: ExchangePreview | null;
  exchangeIncludeSecrets?: boolean;
  setExchangeIncludeSecrets?: (value: boolean) => void;
  exportExchange?: () => void;
  previewExchange?: () => void;
  applyExchange?: () => void;
  cancelExchange?: () => void;
}

/// 下载配置页：aria2-only 媒体传输说明与 aria2 下载引擎管理。
/// 下载位置设置、下载器参数与配置交换位于「输出与配置」，归档输出设置位于「应用设置」。
export default function DownloadConfigPage({
  isWindows,
  archiveRoot = "",
  archiveBusy = false,
  chooseArchiveDirectory = () => {},
  archiveError = "",
  aria2,
  aria2Busy,
  aria2CustomPath = "",
  aria2PathBusy,
  aria2PathMessage,
  refreshAria2,
  downloadAria2,
  checkAria2Path,
  saveAria2Path,
  chooseAria2,
  errors = {},
  copyPath = () => {},
  copied = "",
  expandedSections = {},
  toggleSettingsSection = () => {},
  downloaderSettings,
  setDownloaderSettings,
  downloaderSettingsBusy,
  downloaderSettingsMessage,
  saveDownloaderSettings,
  exchangeDocument = "",
  setExchangeDocument = () => {},
  exchangeBusy = false,
  exchangeMessage = "",
  exchangePreview = null,
  exchangeIncludeSecrets = false,
  setExchangeIncludeSecrets = () => {},
  exportExchange = () => {},
  previewExchange = () => {},
  applyExchange = () => {},
  cancelExchange = () => {},
}: DownloadConfigPageProps): ReactElement {
  return (
    <>
      <PageHeader
        eyebrow="XARCHIVE / DOWNLOAD CONFIG"
        title="下载配置"
        description="管理下载位置、aria2 下载引擎与配置交换。"
      />
      <section id="output-settings-group" className="download-settings-section" aria-labelledby="output-settings-group-title">
        <h2 id="output-settings-group-title" className="download-section-heading">输出与配置</h2>
        <div className="settings-layout">
          <SettingsSection
            id="download-location-settings"
            title="下载位置设置"
            description="选择归档媒体文件保存的本地目录。"
            icon="folder"
          >
            <div className="settings-section-content">
              {archiveRoot && (
                <CopyablePath
                  label="当前归档目录"
                  value={archiveRoot}
                  copied={copied === "archive"}
                  onCopy={() => copyPath("archive", archiveRoot)}
                  showIcon={false}
                />
              )}
              {archiveError && <Alert message={archiveError} />}
              <div className="config-card-footer">
                <span className="config-footer-note">归档媒体与元数据将保存在此目录。</span>
                <div className="config-footer-actions">
                  <Button
                    size="sm"
                    variant="outline"
                    disabled={archiveBusy}
                    onClick={chooseArchiveDirectory}
                  >
                    {archiveBusy ? "选择中…" : "更改归档目录"}
                  </Button>
                </div>
              </div>
            </div>
          </SettingsSection>
          <SettingsSection
            id="downloader-arguments"
            title="下载器参数"
            description="支持 JSON 字符串数组，按任务快照（当前仅开放 aria2 参数）。"
            icon="activity"
            expanded={expandedSections.downloaderArguments ?? false}
            onToggle={() => toggleSettingsSection("downloaderArguments")}
          >
            <div className="settings-section-content">
              <div className="settings-field">
                <label htmlFor="gallery-dl-arguments">
                  gallery-dl JSON 参数数组（当前策略暂不开放选项）
                </label>
                <textarea
                  id="gallery-dl-arguments"
                  rows={3}
                  value={downloaderSettings?.gallery_dl_json ?? "[]"}
                  disabled
                />
              </div>
              <div className="settings-field">
                <label htmlFor="aria2-arguments">aria2 JSON 参数数组</label>
                <textarea
                  id="aria2-arguments"
                  rows={3}
                  value={downloaderSettings?.aria2_json ?? "[]"}
                  disabled={downloaderSettingsBusy}
                  onChange={(event) =>
                    setDownloaderSettings((current) => ({
                      ...current,
                      aria2_json: event.target.value,
                    }))
                  }
                />
              </div>
              {downloaderSettingsMessage && <p className={statusMessageClass(downloaderSettingsMessage)} role="status">{downloaderSettingsMessage}</p>}
              <div className="config-card-footer">
                <span className="config-footer-note">参数按独立 argv 传递，不写入诊断日志。</span>
                <div className="config-footer-actions">
                  <Button
                    size="sm"
                    disabled={downloaderSettingsBusy}
                    onClick={saveDownloaderSettings}
                  >
                    {downloaderSettingsBusy ? "保存中…" : "保存参数"}
                  </Button>
                </div>
              </div>
            </div>
          </SettingsSection>
          <SettingsSection
            id="configuration-exchange"
            title="配置交换"
            description="在机器间导出/导入核心配置；不含数据库、缓存、日志路径、代理与凭据。"
            icon="file"
            expanded={expandedSections.configurationExchange ?? false}
            onToggle={() => toggleSettingsSection("configurationExchange")}
          >
            <div className="settings-section-content">
              <div className="settings-field">
                <div className="config-field-header">
                  <label htmlFor="configuration-exchange-document">配置文档（JSON）</label>
                  <div className="config-field-actions">
                    <Button
                      type="button"
                      size="sm"
                      variant="ghost"
                      disabled={exchangeBusy}
                      onClick={async () => {
                        try {
                          const text = await navigator.clipboard?.readText?.();
                          if (text) setExchangeDocument(text);
                        } catch {
                          // ignore clipboard errors
                        }
                      }}
                    >
                      粘贴
                    </Button>
                    <Button
                      type="button"
                      size="sm"
                      variant="ghost"
                      disabled={exchangeBusy || !exchangeDocument}
                      onClick={() => setExchangeDocument("")}
                    >
                      清空
                    </Button>
                  </div>
                </div>
                <textarea
                  id="configuration-exchange-document"
                  rows={8}
                  value={exchangeDocument}
                  disabled={exchangeBusy}
                  onChange={(event) => {
                    setExchangeDocument(event.target.value);
                  }}
                  placeholder="粘贴目标机器导出的配置文档，或先导出本机配置"
                />
              </div>
              <div className="notification-toggle-list">
                <div className="notification-toggle-row">
                  <div className="notification-toggle-copy">
                    <strong>导出 / 导入时包含敏感凭据（Telegram Bot Token）</strong>
                    <small>
                      <span className="telegram-risk-label">高风险：</span>
                      勾选后导出的配置文档将含明文 Bot Token，请勿公开分享；导入时将自动校验并写入系统凭据库。
                    </small>
                  </div>
                  <Toggle
                    checked={exchangeIncludeSecrets}
                    disabled={exchangeBusy}
                    onCheckedChange={setExchangeIncludeSecrets}
                    aria-label="包含敏感凭据"
                  />
                </div>
              </div>
              <p className="settings-help settings-help-compact">
                归档目录、工具路径与传输后端等核心项导入后需重启生效。
              </p>
              <details className="config-rules-details">
                <summary>查看导入规则与字段范围</summary>
                <p className="settings-help config-rules-body">
                  导出仅包含归档目录、<code>sidecar</code> / <code>gallery-dl</code> /{" "}
                  <code>aria2</code> 可执行文件路径、传输后端与日志级别/数量（勾选上方开关时额外包含
                  Telegram Bot
                  Token）。路径以目标机器为准校验：目录须已存在，可执行文件须为常规文件；不匹配的项保留目标机器原值。应用时会先关闭新任务准入并等待队列排空，再原子写入。
                </p>
              </details>
              {exchangePreview && (
                <p className="settings-message" role="status">
                  预览修订：<code>{exchangePreview.revision}</code>
                  {exchangePreview.has_telegram_bot_token ? "；含 Telegram Bot Token" : ""}
                  {exchangePreview.restart_required ? "；需重启生效" : ""}
                  {exchangePreview.preserved?.length
                    ? `；保留 ${exchangePreview.preserved.length} 项`
                    : ""}
                </p>
              )}
              {exchangeMessage && <p className={statusMessageClass(exchangeMessage)} role="status">{exchangeMessage}</p>}
              <div className="config-card-footer">
                <Button size="sm" variant="outline" disabled={exchangeBusy} onClick={exportExchange}>
                  导出本机配置
                </Button>
                <div className="config-footer-actions">
                  <Button
                    size="sm"
                    variant="outline"
                    disabled={exchangeBusy || !exchangeDocument.trim()}
                    onClick={previewExchange}
                  >
                    预览导入
                  </Button>
                  <Button
                    size="sm"
                    disabled={exchangeBusy || !exchangePreview}
                    onClick={applyExchange}
                  >
                    {exchangeBusy ? "处理中…" : "应用导入"}
                  </Button>
                  {exchangeBusy && (
                    <Button size="sm" variant="outline" onClick={cancelExchange}>
                      取消等待
                    </Button>
                  )}
                </div>
              </div>
            </div>
          </SettingsSection>
        </div>
      </section>
      <section
        id="download-settings"
        className="download-settings-section"
        aria-labelledby="download-settings-title"
      >
        <h2 id="download-settings-title" className="download-section-heading">下载设置</h2>
        <div className="settings-layout">
          <div id="transfer-backend-settings" className="transfer-info-banner" role="note">
            <Icon name="activity" size={15} />
            <span>
              <strong>下载方式</strong>：当前媒体传输链路已收敛为 <code>gallery-dl</code>{" "}
              extraction-only → <code>aria2</code> 传输 → Rust staging 校验。
            </span>
          </div>
          <AutoRetrySettings
            expanded={expandedSections.autoRetry ?? true}
            onToggle={() => toggleSettingsSection("autoRetry")}
          />
          {isWindows && (
            <Aria2Settings
              installation={aria2}
              busy={aria2Busy}
              pathBusy={aria2PathBusy}
              error={errors.aria2}
              customPath={aria2CustomPath}
              pathMessage={aria2PathMessage}
              copied={copied}
              copyPath={copyPath}
              onRefresh={refreshAria2}
              onDownload={downloadAria2}
              onCheck={checkAria2Path}
              onSavePath={saveAria2Path}
              onChoose={chooseAria2}
              expanded={expandedSections.aria2 ?? false}
              onToggle={() => toggleSettingsSection("aria2")}
            />
          )}
        </div>
      </section>
    </>
  );
}

function renderAria2StatusText(installation: Aria2Installation): ReactNode {
  const text = aria2StatusText(installation);
  return text.endsWith("aria2c") ? (
    <>
      {text.slice(0, -"aria2c".length)}
      <code>aria2c</code>
    </>
  ) : (
    text
  );
}

interface Aria2SettingsProps {
  installation: Aria2Installation;
  busy: boolean;
  pathBusy: boolean;
  error?: string;
  customPath: string;
  pathMessage?: string;
  copied: string;
  copyPath: (key: string, value: string) => void;
  onRefresh: () => void;
  onDownload: () => void;
  onCheck: () => void;
  onSavePath: () => void;
  onChoose: () => void;
  expanded: boolean;
  onToggle: () => void;
}

function Aria2Settings({
  installation,
  busy,
  pathBusy,
  error,
  customPath,
  pathMessage,
  copied,
  copyPath,
  onRefresh,
  onDownload,
  onCheck,
  onSavePath,
  onChoose,
  expanded,
  onToggle,
}: Aria2SettingsProps): ReactElement {
  return (
    <SettingsSection id="aria2-settings" title="aria2" description="管理 aria2 下载引擎及其可执行文件路径。" icon="download" expanded={expanded} onToggle={onToggle}>
      <div className="settings-section-content">
        {error && <Alert message={error} />}
        <div className="aria2-status-row">
          <Badge variant={installation.found ? "success" : "warning"}>
            <i className="status-pulse" />
            {installation.found ? "已检测到" : "未检测到"}
          </Badge>
          <span className="aria2-version-mono">{renderAria2StatusText(installation)}</span>
          <Button
            className="aria2-refresh"
            variant="outline"
            size="sm"
            aria-label="检测 aria2"
            onClick={onRefresh}
            disabled={busy}
          >
            <Icon name="refresh" size={14} />检测
          </Button>
        </div>
        {installation.path ? (
          <CopyablePath
            label="当前 aria2 可执行文件"
            value={installation.path}
            copied={copied === "aria2"}
            onCopy={() => {
              if (installation.path) copyPath("aria2", installation.path);
            }}
          />
        ) : (
          <PathDisplay label="当前 aria2 可执行文件" value="尚未检测到 aria2 可执行文件" />
        )}
        <div className="aria2-path-controls">
          <span className="aria2-path-label">自定义 aria2 路径</span>
          <div className="aria2-path-row">
            <div
              className={`aria2-custom-path-box${customPath ? "" : " is-empty"}`}
              title={customPath || undefined}
            >
              {customPath || "未设置自定义路径，点击右侧选择 aria2c.exe…"}
            </div>
            <div className="aria2-path-actions">
              <Button variant="outline" size="sm" onClick={onChoose} disabled={pathBusy}>
                选择文件
              </Button>
              <Button
                variant="outline"
                size="sm"
                onClick={onCheck}
                disabled={pathBusy || !customPath.trim()}
              >
                校验
              </Button>
              <Button
                variant={customPath.trim() ? "default" : "outline"}
                size="sm"
                onClick={onSavePath}
                disabled={pathBusy || !customPath.trim()}
              >
                保存
              </Button>
            </div>
          </div>
          {customPath && <CopyablePath label="待保存的 aria2 路径" value={customPath} copied={copied === "aria2-custom"} onCopy={() => copyPath("aria2-custom", customPath)} />}
          {pathMessage && (
            <p className="aria2-help" role="status">
              {pathMessage}
            </p>
          )}
        </div>
        <div className="config-card-footer">
          <span className="config-footer-note">仅使用官方 aria2 Windows x64 发布包，下载后会校验 SHA-256；自定义路径必须指向可运行的 <code>aria2c</code>。</span>
          <div className="config-footer-actions">
            <Button
              size="sm"
              variant={installation.found ? "outline" : "default"}
              className="aria2-download-button"
              onClick={onDownload}
              disabled={busy}
            >
              <Icon name="download" size={14} />
              {busy ? "正在下载…" : installation.found ? "重新安装最新版" : "下载并安装"}
            </Button>
          </div>
        </div>
      </div>
    </SettingsSection>
  );
}

interface AutoRetrySettingsProps {
  expanded: boolean;
  onToggle: () => void;
}

function AutoRetrySettings({ expanded, onToggle }: AutoRetrySettingsProps): ReactElement {
  const [cfg, setCfg] = useState<AutoRetryConfig>({
    enabled: true,
    max_attempts: 3,
    initial_delay_seconds: 5,
    max_delay_seconds: 60,
    pause_queue_on_rate_limit: true,
  });
  const [busy, setBusy] = useState(false);
  const [message, setMessage] = useState("");

  useEffect(() => {
    invoke<AutoRetryConfig>("get_auto_retry_config")
      .then((res) => {
        if (res) setCfg(res);
      })
      .catch(() => {});
  }, []);

  const handleSave = async (): Promise<void> => {
    setBusy(true);
    setMessage("");
    try {
      const saved = await invoke<AutoRetryConfig>("save_auto_retry_config", {
        config: {
          enabled: Boolean(cfg.enabled),
          max_attempts: Number(cfg.max_attempts) || 1,
          initial_delay_seconds: Number(cfg.initial_delay_seconds) || 1,
          max_delay_seconds: Number(cfg.max_delay_seconds) || 1,
          pause_queue_on_rate_limit: Boolean(cfg.pause_queue_on_rate_limit),
        },
      });
      setCfg(saved);
      setMessage("自动重试策略已保存。");
    } catch (error: unknown) {
      setMessage(`保存失败：${String(error)}`);
    } finally {
      setBusy(false);
    }
  };

  return (
    <SettingsSection id="auto-retry-settings" title="失败自动重试策略" description="按错误原因分类：仅网络瞬断自动退避重试；429 限流或鉴权失效立即停止并提醒。" icon="refresh" expanded={expanded} onToggle={onToggle}>
      <div className="settings-section-content">
        <div className="retry-toggle-row">
          <Toggle
            checked={cfg.enabled}
            disabled={busy}
            onCheckedChange={(value) => setCfg((c) => ({ ...c, enabled: value }))}
          >
            <span className="retry-toggle-copy">
              <strong>启用网络瞬断自动重试</strong>
              <small>超时 / TLS 重置 / 5xx / aria2 瞬断时自动退避重试</small>
            </span>
          </Toggle>
        </div>
        <div className="retry-fields-grid">
          <div className="settings-field">
            <label htmlFor="auto-retry-max-attempts">最大重试次数</label>
            <div className="input-with-unit">
              <input
                id="auto-retry-max-attempts"
                className="tabular-input"
                type="number"
                min={1}
                max={10}
                value={cfg.max_attempts}
                disabled={busy || !cfg.enabled}
                onChange={(e) => setCfg((c) => ({ ...c, max_attempts: Number(e.target.value) }))}
              />
              <span className="input-unit">次</span>
            </div>
          </div>
          <div className="settings-field">
            <label htmlFor="auto-retry-initial-delay">初始退避</label>
            <div className="input-with-unit">
              <input
                id="auto-retry-initial-delay"
                className="tabular-input"
                type="number"
                min={1}
                max={3600}
                value={cfg.initial_delay_seconds}
                disabled={busy || !cfg.enabled}
                onChange={(e) =>
                  setCfg((c) => ({ ...c, initial_delay_seconds: Number(e.target.value) }))
                }
              />
              <span className="input-unit">秒</span>
            </div>
          </div>
          <div className="settings-field">
            <label htmlFor="auto-retry-max-delay">最大退避</label>
            <div className="input-with-unit">
              <input
                id="auto-retry-max-delay"
                className="tabular-input"
                type="number"
                min={1}
                max={86400}
                value={cfg.max_delay_seconds}
                disabled={busy || !cfg.enabled}
                onChange={(e) =>
                  setCfg((c) => ({ ...c, max_delay_seconds: Number(e.target.value) }))
                }
              />
              <span className="input-unit">秒</span>
            </div>
          </div>
        </div>
        <div className="retry-toggle-row">
          <Toggle
            checked={cfg.pause_queue_on_rate_limit}
            disabled={busy}
            onCheckedChange={(value) =>
              setCfg((c) => ({ ...c, pause_queue_on_rate_limit: value }))
            }
          >
            <span className="retry-toggle-copy">
              <strong>遇到 X 限流时自动暂停下载队列</strong>
              <small>触发 HTTP 429 时立即停止派发并发送桌面提醒</small>
            </span>
          </Toggle>
        </div>
        {message && (
          <p className={statusMessageClass(message)} role="status">
            {message}
          </p>
        )}
        <div className="config-card-footer">
          <span className="config-footer-note">
            Cookie 失效（401/403）或内容不存在（404）将直接停止重试。
          </span>
          <div className="config-footer-actions">
            <Button size="sm" disabled={busy} onClick={() => void handleSave()}>
              {busy ? "保存中…" : "保存策略"}
            </Button>
          </div>
        </div>
      </div>
    </SettingsSection>
  );
}
