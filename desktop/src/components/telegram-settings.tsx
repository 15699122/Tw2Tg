import { Toggle } from "./ui/toggle.tsx";
import { useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { ask } from "@tauri-apps/plugin-dialog";
import { Button } from "./ui/button";
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "./ui/card";
import Icon from "./icon.tsx";
import {
  DEFAULT_TELEGRAM_API_BASE,
  telegramSettingsInput,
  telegramUploadLimitLabel,
  validateTelegramApiBase,
} from "../lib/telegram-state.ts";
import { statusMessageClass } from "../lib/ui-state.ts";
import type {
  CredentialRotationResumePolicy,
  EndpointMode,
  ManualLocalMediaPurgePreview,
  ManualLocalMediaPurgeResult,
  TelegramRuntimeProjection,
  TelegramSettings as TelegramSettingsDto,
  UploadMode,
} from "../types/generated/index.ts";

function formatBytes(bytes: number): string {
  const value = Number(bytes || 0);
  if (value < 1024) return `${value} B`;
  if (value < 1024 * 1024) return `${(value / 1024).toFixed(1)} KB`;
  if (value < 1024 * 1024 * 1024) return `${(value / (1024 * 1024)).toFixed(2)} MB`;
  return `${(value / (1024 * 1024 * 1024)).toFixed(2)} GB`;
}

export default function TelegramSettings() {
  const [projection, setProjection] = useState<TelegramRuntimeProjection | null>(null);
  const [settings, setSettings] = useState<TelegramSettingsDto | null>(null);
  const [token, setToken] = useState("");
  const [busy, setBusy] = useState(false);
  const [message, setMessage] = useState("");
  const [purgePreview, setPurgePreview] = useState<ManualLocalMediaPurgePreview | null>(null);
  const [purgeScanning, setPurgeScanning] = useState(false);
  const [purgeBusy, setPurgeBusy] = useState(false);
  const [purgeMessage, setPurgeMessage] = useState("");
  async function refresh() {
    const value = await invoke<TelegramRuntimeProjection>("get_telegram_settings");
    setProjection(value); setSettings(value.settings);
  }
  async function refreshPurgePreview() {
    setPurgeScanning(true);
    try {
      const preview = await invoke<ManualLocalMediaPurgePreview>("inspect_confirmed_telegram_local_media");
      setPurgePreview(preview);
    } catch {
      setPurgePreview(null);
    } finally {
      setPurgeScanning(false);
    }
  }
  useEffect(() => {
    refresh().catch(() => setMessage("Telegram 状态不可用"));
    refreshPurgePreview();
  }, []);
  async function handleManualPurge() {
    if (!purgePreview || purgePreview.existing_files === 0) return;
    const confirmed = await ask(
      `确认清理 ${purgePreview.eligible_tweets} 条已确认发送至 Telegram 的推文的 ${purgePreview.existing_files} 个本地媒体文件（约 ${formatBytes(purgePreview.reclaimable_bytes)}）？此操作仅删除经 Bot API 确认发送成功的本地媒体文件，数据库记录、标签与 Telegram 消息链接会保留，且不可撤销。`,
    );
    if (!confirmed) return;
    setPurgeBusy(true);
    setPurgeMessage("");
    try {
      const result = await invoke<ManualLocalMediaPurgeResult>("purge_confirmed_telegram_local_media");
      if (result.deleted_files > 0) {
        setPurgeMessage(
          `已清理 ${result.purged_tweets} 条推文的 ${result.deleted_files} 个本地媒体文件，释放 ${formatBytes(result.freed_bytes)}。`,
        );
      } else {
        setPurgeMessage("没有需要清理的本地媒体文件。");
      }
      await refreshPurgePreview();
    } catch (error) {
      setPurgeMessage(`手动清理失败：${String(error)}`);
    } finally {
      setPurgeBusy(false);
    }
  }
  async function action(command: string, args: Record<string, unknown> = {}) {
    setBusy(true); setMessage("");
    try { const result = await invoke<unknown>(command, args); setMessage(typeof result === "string" ? result : "操作完成"); }
    catch { setMessage("操作未完成，请检查凭据服务、设置及发送状态；未知结果不会自动重发。"); }
    finally { setToken(""); await refresh().catch(() => {}); setBusy(false); }
  }
  function field<K extends keyof TelegramSettingsDto>(key: K, value: TelegramSettingsDto[K]) {
    setSettings((current) => (current ? { ...current, [key]: value } : current));
  }
  const enabled = Boolean(settings?.enabled);
  const endpointValidation = settings
    ? validateTelegramApiBase(settings.endpoint_mode, settings.api_base)
    : { ok: true, normalized: DEFAULT_TELEGRAM_API_BASE, error: null };
  const uploadLimitLabel = settings
    ? telegramUploadLimitLabel(settings.endpoint_mode, settings.max_upload_bytes)
    : "50 MB";
  return (
    <div id="telegram-settings" className="telegram-page-stack" aria-busy={busy}>
      {projection && (
        <div className="telegram-service-status telegram-status-strip" role="status">
          <span data-tone={projection.provider_available ? "ok" : "warn"}>
            <small>凭据服务</small>
            <strong>
              <i className="service-dot" aria-hidden="true" />
              {projection.provider_available ? "可用" : "未提供（无明文回退）"}
            </strong>
          </span>
          <span data-tone={projection.settings.bot_token_present ? "ok" : "warn"}>
            <small>Bot Token</small>
            <strong>
              <i className="service-dot" aria-hidden="true" />
              {projection.settings.bot_token_present ? "已保存" : "未保存"}
            </strong>
          </span>
          <span data-tone={projection.sender_running ? "ok" : "off"}>
            <small>Sender</small>
            <strong>
              <i className="service-dot" aria-hidden="true" />
              {projection.sender_running ? "运行中" : "已停止"}
            </strong>
          </span>
        </div>
      )}

      {message && <p role="status" className={statusMessageClass(message)}>{message}</p>}
      {projection?.sender_error && <p role="status" className="settings-message settings-message-error">{projection.sender_error}</p>}

      {settings && (
        <Card className="telegram-card">
          <CardHeader className="telegram-card-header">
            <CardTitle>通道与目标配置</CardTitle>
            <CardDescription>配置 Telegram 开关、服务端点、目标会话及媒体发送方式。</CardDescription>
          </CardHeader>
          <CardContent className="telegram-card-content">
            <fieldset className="telegram-settings-fields" disabled={busy}>
              <legend className="sr-only">Telegram 设置</legend>
              <div className="notification-toggle-list">
                <div className="notification-toggle-row">
                  <div className="notification-toggle-copy">
                    <strong>启用 Telegram</strong>
                    <small>开启后可使用自动入队与手动补推将归档发送到 Telegram</small>
                  </div>
                  <Toggle checked={settings.enabled} onCheckedChange={(value: boolean) => field("enabled", value)} aria-label="启用 Telegram" />
                </div>
                <div className={`notification-toggle-row${enabled ? "" : " is-dimmed"}`}>
                  <div className="notification-toggle-copy">
                    <strong>归档完成后自动入队</strong>
                    <small>新推文归档完成后自动加入 Telegram 发送队列</small>
                  </div>
                  <Toggle checked={settings.auto_send_on_archive} disabled={!enabled} onCheckedChange={(value: boolean) => field("auto_send_on_archive", value)} aria-label="归档完成后自动入队" />
                </div>
                <div className={`notification-toggle-row${enabled ? "" : " is-dimmed"}`}>
                  <div className="notification-toggle-copy">
                    <strong>推送确认后自动清理本地媒体文件</strong>
                    <small><span className="telegram-risk-label">高风险：</span>仅在 Bot API 确认发送成功后删除本地媒体，保留数据库记录</small>
                  </div>
                  <Toggle
                    checked={Boolean(settings.delete_local_files_after_confirmed)}
                    disabled={!enabled}
                    onCheckedChange={async (value: boolean) => {
                      if (value) {
                        const ok = await ask(
                          "高风险操作确认：开启后，仅在 Telegram Bot API 明确确认发送成功并记录消息 ID 后，自动删除对应推文的本地媒体文件（数据库记录、标签与 Telegram 消息链接会保留）。确认开启？",
                        );
                        if (!ok) return;
                      }
                      field("delete_local_files_after_confirmed", value);
                    }}
                    aria-label="推送确认后自动清理本地媒体文件"
                  />
                </div>
              </div>

              <div className={`telegram-form-section${enabled ? "" : " is-dimmed"}`}>
                <div className="telegram-endpoint-row">
                  <div className="settings-field">
                    <label htmlFor="telegram-endpoint-mode">Endpoint 模式</label>
                    <select id="telegram-endpoint-mode" value={settings.endpoint_mode} onChange={(e) => field("endpoint_mode", e.target.value as EndpointMode)}>
                      <option value="cloud">Cloud HTTPS</option>
                      <option value="local">Local 回环服务</option>
                    </select>
                  </div>
                  <div className="settings-field">
                    <label htmlFor="telegram-api-base">API 地址</label>
                    <div className="telegram-api-base-row">
                      <input
                        id="telegram-api-base"
                        className="mono-input"
                        type="url"
                        placeholder={DEFAULT_TELEGRAM_API_BASE}
                        value={settings.api_base}
                        onChange={(e) => field("api_base", e.target.value)}
                      />
                      <Button
                        type="button"
                        size="sm"
                        variant="outline"
                        disabled={busy || (settings.endpoint_mode === "cloud" && settings.api_base === DEFAULT_TELEGRAM_API_BASE)}
                        onClick={() => {
                          field("endpoint_mode", "cloud");
                          field("api_base", DEFAULT_TELEGRAM_API_BASE);
                        }}
                      >
                        恢复默认端点
                      </Button>
                    </div>
                    <small className="library-muted-note">
                      当前生效单文件上限：{uploadLimitLabel}（{settings.endpoint_mode === "local" ? "Local Bot API" : "Cloud Bot API"}）
                    </small>
                    {!endpointValidation.ok && (
                      <small role="alert" className="settings-message settings-message-error">
                        {endpointValidation.error}
                      </small>
                    )}
                  </div>
                </div>
                <div className="settings-fields telegram-settings-grid">
                  <div className="settings-field">
                    <label htmlFor="telegram-chat-id">Chat ID</label>
                    <input id="telegram-chat-id" className="mono-input" placeholder="例如 -1001234567890" value={settings.chat_id} onChange={(e) => field("chat_id", e.target.value)} />
                  </div>
                  <div className="settings-field">
                    <label htmlFor="telegram-topic-id">Topic ID</label>
                    <input
                      id="telegram-topic-id"
                      className="mono-input"
                      type="text"
                      inputMode="numeric"
                      placeholder="可选，例如 42"
                      value={settings.message_thread_id ?? ""}
                      onChange={(e) => {
                        const digits = e.target.value.replace(/[^\d]/g, "");
                        field("message_thread_id", digits === "" ? null : Number(digits));
                      }}
                    />
                  </div>
                  <div className="settings-field">
                    <label htmlFor="telegram-rotation-policy">同 Bot 凭据轮换</label>
                    <select id="telegram-rotation-policy" value={settings.credential_rotation_resume_policy} onChange={(e) => field("credential_rotation_resume_policy", e.target.value as CredentialRotationResumePolicy)}>
                      <option value="automatic">自动续接已知待发项</option>
                      <option value="confirm">逐批确认</option>
                    </select>
                  </div>
                  <div className="settings-field">
                    <label htmlFor="telegram-upload-mode">媒体模式</label>
                    <select id="telegram-upload-mode" value={settings.upload_mode} onChange={(e) => field("upload_mode", e.target.value as UploadMode)}>
                      <option value="display">客户端展示（不承诺原文件一致）</option>
                      <option value="original_file">原文件文档</option>
                    </select>
                  </div>
                  <div className="settings-field">
                    <label htmlFor="telegram-connect-timeout">连接超时</label>
                    <div className="input-with-unit">
                      <input id="telegram-connect-timeout" className="tabular-input" type="number" min="1" max="3600" value={settings.connect_timeout_seconds} onChange={(e) => field("connect_timeout_seconds", Number(e.target.value))} />
                      <span className="input-unit">秒</span>
                    </div>
                  </div>
                  <div className="settings-field">
                    <label htmlFor="telegram-upload-timeout">上传处理超时</label>
                    <div className="input-with-unit">
                      <input id="telegram-upload-timeout" className="tabular-input" type="number" min="1" max="3600" value={settings.upload_processing_timeout_seconds} onChange={(e) => field("upload_processing_timeout_seconds", Number(e.target.value))} />
                      <span className="input-unit">秒</span>
                    </div>
                  </div>
                </div>
              </div>
              {settings.migration_pending && <p role="status" className="settings-message settings-message-error">迁移未完成，发送保持暂停；核对服务状态后再明确确认，不要盲目重试。</p>}
            </fieldset>
            <div className="config-card-footer">
              <span className="config-footer-note">归档与发送状态独立；Bot API 确认发送成功不代表对方已接收或已读。</span>
              <div className="config-footer-actions">
                <Button size="sm" variant="outline" disabled={busy || !endpointValidation.ok} onClick={async () => { if (await ask("显式迁移端点：发送将持久化暂停。Cloud 源执行 logOut；Local 源先删除 webhook 再 close（启动前十分钟可能被拒绝）。失败或未知结果需人工核对，不会自动重试。继续？")) action("migrate_telegram_endpoint", { settings: telegramSettingsInput(settings), confirmed: true }); }}>迁移端点</Button>
                <Button size="sm" disabled={busy || !endpointValidation.ok} onClick={() => action("save_telegram_settings", { settings: telegramSettingsInput(settings) })}>保存设置</Button>
              </div>
            </div>
          </CardContent>
        </Card>
      )}

      <Card className="telegram-card">
        <CardHeader className="telegram-card-header">
          <CardTitle>Bot 凭据与连接检查</CardTitle>
          <CardDescription>Bot Token 保存在系统凭据管理器中，不写入明文配置文件。</CardDescription>
        </CardHeader>
        <CardContent className="telegram-card-content">
          <div className="telegram-token-row">
            <div className="settings-field telegram-token-input">
              <label htmlFor="telegram-new-token">新 Bot Token</label>
              <input id="telegram-new-token" className="mono-input" type="password" autoComplete="new-password" placeholder="输入新的 Bot Token，例如 123456:ABC-DEF…" value={token} disabled={busy || !projection?.provider_available} onChange={(e) => setToken(e.target.value)} />
            </div>
            <div className="telegram-token-actions">
              <Button size="sm" variant={token ? "default" : "outline"} disabled={busy || !token || !projection?.provider_available} onClick={() => action("replace_telegram_credential", { token })}>验证并替换凭据</Button>
              <Button size="sm" variant="destructive" disabled={busy || !projection?.provider_available} onClick={() => action("delete_telegram_credential")}>删除凭据</Button>
            </div>
          </div>
          <div className="config-card-footer">
            <span className="config-footer-note">基于当前已保存凭据执行连通性检查</span>
            <div className="config-footer-actions">
              <Button size="sm" variant="outline" disabled={busy || !projection?.settings.bot_token_present} onClick={() => action("inspect_telegram_connection", { operation: "auth", confirmed: false })}>检查认证</Button>
              <Button size="sm" variant="outline" disabled={busy || !projection?.settings.bot_token_present} onClick={() => action("inspect_telegram_connection", { operation: "target", confirmed: false })}>检查目标</Button>
              <Button size="sm" variant="outline" disabled={busy || !projection?.settings.bot_token_present} onClick={async () => { if (await ask("向已保存目标发送一条真实测试消息？未知结果不得自动重复。")) action("inspect_telegram_connection", { operation: "message", confirmed: true }); }}>发送测试消息</Button>
            </div>
          </div>
        </CardContent>
      </Card>

      <Card className="telegram-card">
        <CardHeader className="telegram-card-header">
          <CardTitle>发送服务</CardTitle>
          <CardDescription>控制后台 Telegram Sender 进程的启停与凭据轮换续接。</CardDescription>
        </CardHeader>
        <CardContent className="telegram-card-content">
          <div className="sidecar-status-bar">
            <div className="sidecar-status-indicator">
              <i className={`dot ${projection?.sender_running ? "dot-online" : "dot-muted"}`} aria-hidden="true" />
              <strong>{projection?.sender_running ? "运行中" : "已停止"}</strong>
              <span>{projection?.sender_running ? "后台发送服务正在监听待发队列" : "启动后将按队列顺序发送已入队推文"}</span>
            </div>
            <div className="sidecar-status-actions">
              <Button size="sm" variant={projection?.sender_running ? "outline" : "default"} disabled={busy || !projection?.provider_available || Boolean(projection?.sender_running)} onClick={() => action("start_telegram_sender")}>启动发送</Button>
              <Button size="sm" variant="outline" className="telegram-stop-button" disabled={busy || !projection?.sender_running} onClick={() => action("stop_telegram_sender")}>停止发送</Button>
            </div>
          </div>
          {!!projection?.resume_candidates.length && (
            <div className="config-card-footer">
              <span className="config-footer-note">检测到凭据轮换后的待续接发送项。</span>
              <div className="config-footer-actions">
                <Button size="sm" disabled={busy} onClick={() => action("confirm_telegram_resume", { generation: projection.generation, outboxIds: projection.resume_candidates })}>确认本次轮换的 {projection.resume_candidates.length} 个候选项</Button>
              </div>
            </div>
          )}
        </CardContent>
      </Card>

      <Card className="telegram-card">
        <CardHeader className="telegram-card-header">
          <CardTitle>手动清理已推送本地文件</CardTitle>
          <CardDescription>仅在确认对应推文的所有 Telegram 发送项均已收到 Bot API 成功回执后，才允许清理下载目录中的本地媒体文件。</CardDescription>
        </CardHeader>
        <CardContent className="telegram-card-content">
          <div className="sidecar-status-bar">
            <div className="sidecar-status-indicator">
              <i className={`dot ${purgePreview && purgePreview.existing_files > 0 ? "dot-online" : "dot-muted"}`} aria-hidden="true" />
              <strong>
                {purgeScanning
                  ? "正在扫描可清理文件…"
                  : purgePreview && purgePreview.existing_files > 0
                    ? `可清理 ${purgePreview.eligible_tweets} 条推文 / ${purgePreview.existing_files} 个文件（约 ${formatBytes(purgePreview.reclaimable_bytes)}）`
                    : "当前没有可清理的已推送本地文件"}
              </strong>
              <span>仅删除下载目录内对应的本地媒体文件，保留数据库记录、标签与 Telegram 消息链接</span>
            </div>
          </div>
          {purgeMessage && <p role="status" className={statusMessageClass(purgeMessage)}>{purgeMessage}</p>}
          <div className="config-card-footer">
            <span className="config-footer-note">清理前会逐条校验 Telegram 发送确认状态与下载目录路径边界。</span>
            <div className="config-footer-actions">
              <Button size="sm" variant="outline" disabled={busy || purgeBusy || purgeScanning} onClick={refreshPurgePreview}>
                <Icon name="refresh" size={14} />
                {purgeScanning ? "扫描中…" : "重新扫描"}
              </Button>
              <Button
                size="sm"
                variant="destructive"
                disabled={busy || purgeBusy || purgeScanning || !purgePreview || purgePreview.existing_files === 0}
                onClick={handleManualPurge}
              >
                {purgeBusy ? "清理中…" : "手动清理本地文件"}
              </Button>
            </div>
          </div>
        </CardContent>
      </Card>
    </div>
  );
}
