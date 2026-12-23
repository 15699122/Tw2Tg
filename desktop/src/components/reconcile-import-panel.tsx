import { useEffect, useState } from "react";
import type { ReactElement } from "react";
import { open } from "@tauri-apps/plugin-dialog";
import { Badge } from "./ui/badge";
import type { BadgeVariant } from "./ui/badge";
import { Button } from "./ui/button";
import { Card, CardContent, CardDescription, CardFooter, CardHeader, CardTitle } from "./ui/card";
import { Toggle } from "./ui/toggle";
import Icon from "./icon.tsx";
import { formatMiddleEllipsisPath, subscribeNativeDragDrop } from "../lib/reconcile-api.ts";
import type {
  ReconcileDesktopJsonRequest,
  ReconcileScope,
  ReconcileWatchConfig,
  ReconcileWatchStatus,
} from "../types/generated/index.ts";

function dateInputToUnixStart(value: string): number | null {
  if (!value) return null;
  const ms = Date.parse(`${value}T00:00:00Z`);
  return Number.isFinite(ms) ? Math.floor(ms / 1000) : null;
}

function dateInputToUnixEnd(value: string): number | null {
  if (!value) return null;
  const ms = Date.parse(`${value}T23:59:59Z`);
  return Number.isFinite(ms) ? Math.floor(ms / 1000) : null;
}

export interface ReconcileImportPanelProps {
  selectedPath: string;
  onSelectPath: (path: string) => void;
  configuredChatId?: string | null;
  busy: boolean;
  onRunReconcile: (request: ReconcileDesktopJsonRequest) => void | Promise<void>;
  watchConfig?: ReconcileWatchConfig | null;
  watchStatus?: ReconcileWatchStatus | null;
  watchBusy: boolean;
  onSaveWatchConfig: (config: ReconcileWatchConfig) => void | Promise<void>;
  onScanWatchDirNow: () => void | Promise<void>;
}

export default function ReconcileImportPanel({
  selectedPath,
  onSelectPath,
  configuredChatId,
  busy,
  onRunReconcile,
  watchConfig,
  watchStatus,
  watchBusy,
  onSaveWatchConfig,
  onScanWatchDirNow,
}: ReconcileImportPanelProps): ReactElement {
  const [dragActive, setDragActive] = useState(false);
  const [dropWarning, setDropWarning] = useState("");
  const [scopeKind, setScopeKind] = useState<"full" | "partial">("full");
  const [minDate, setMinDate] = useState("");
  const [maxDate, setMaxDate] = useState("");
  const [includeLocalDiskCheck, setIncludeLocalDiskCheck] = useState(true);
  const [overrideChatId, setOverrideChatId] = useState("");
  const [allowChatIdMismatch, setAllowChatIdMismatch] = useState(false);

  const [draftWatchEnabled, setDraftWatchEnabled] = useState(Boolean(watchConfig?.watch_enabled));
  const [draftWatchDir, setDraftWatchDir] = useState(watchConfig?.watch_dir || "");
  const [draftWatchMode, setDraftWatchMode] = useState(watchConfig?.watch_mode || "preview_notify");
  const [draftWatchLocalCheck, setDraftWatchLocalCheck] = useState(
    watchConfig?.watch_include_local_disk_check ?? true,
  );

  useEffect(() => {
    setDraftWatchEnabled(Boolean(watchConfig?.watch_enabled));
    setDraftWatchDir(watchConfig?.watch_dir || "");
    setDraftWatchMode(watchConfig?.watch_mode || "preview_notify");
    setDraftWatchLocalCheck(watchConfig?.watch_include_local_disk_check ?? true);
  }, [watchConfig]);

  useEffect(() => {
    let unlisten: (() => void) | null = null;
    let disposed = false;
    void subscribeNativeDragDrop({
      onHoverChange: (hovering) => {
        if (!disposed) setDragActive(hovering);
      },
      onDropPaths: (paths) => {
        if (disposed) return;
        const jsonFile = paths.find((p) => String(p).toLowerCase().endsWith(".json"));
        if (!jsonFile) {
          setDropWarning("请拖入 Telegram Desktop 导出的 .json 文件（如 result.json）。");
          return;
        }
        setDropWarning("");
        onSelectPath(jsonFile);
      },
    }).then((fn) => {
      if (disposed) {
        fn?.();
      } else {
        unlisten = fn;
      }
    });
    return () => {
      disposed = true;
      unlisten?.();
    };
  }, [onSelectPath]);

  const chooseResultJson = async () => {
    setDropWarning("");
    try {
      const picked = await open({
        multiple: false,
        directory: false,
        title: "选择 Telegram Desktop 导出的 result.json",
        filters: [{ name: "Telegram Export JSON", extensions: ["json"] }],
      });
      if (typeof picked === "string" && picked.trim()) {
        onSelectPath(picked.trim());
      }
    } catch (error: unknown) {
      setDropWarning(`文件选择失败：${String(error)}`);
    }
  };

  const chooseWatchDir = async () => {
    try {
      const picked = await open({
        multiple: false,
        directory: true,
        title: "选择 Telegram Desktop 固定导出目录",
      });
      if (typeof picked === "string" && picked.trim()) {
        setDraftWatchDir(picked.trim());
      }
    } catch (error: unknown) {
      setDropWarning(`目录选择失败：${String(error)}`);
    }
  };

  const buildRequest = (dryRun: boolean): ReconcileDesktopJsonRequest => {
    const scope: ReconcileScope =
      scopeKind === "partial"
        ? {
            kind: "partial",
            min_date_unix: dateInputToUnixStart(minDate),
            max_date_unix: dateInputToUnixEnd(maxDate),
            min_message_id: null,
            max_message_id: null,
          }
        : { kind: "full" };
    return {
      result_json_path: selectedPath,
      expected_chat_id: overrideChatId.trim() || null,
      scope,
      include_local_disk_check: includeLocalDiskCheck,
      dry_run: dryRun,
      allow_chat_id_mismatch: allowChatIdMismatch,
    };
  };

  const handleSaveWatch = () => {
    void onSaveWatchConfig({
      watch_enabled: draftWatchEnabled,
      watch_dir: draftWatchDir.trim() || null,
      watch_mode: draftWatchMode,
      watch_include_local_disk_check: draftWatchLocalCheck,
    });
  };

  const watchBadgeVariant: BadgeVariant =
    watchStatus?.state === "watching"
      ? "success"
      : watchStatus?.state === "error"
        ? "destructive"
        : "secondary";
  const watchBadgeLabel =
    watchStatus?.state === "watching"
      ? "监听运行中"
      : watchStatus?.state === "error"
        ? "监听异常"
        : "已关闭";
  const watchDotClass =
    watchStatus?.state === "watching"
      ? "status-pulse status-pulse-live"
      : watchStatus?.state === "error"
        ? "status-pulse"
        : "status-pulse status-pulse-muted";

  const savedWatchEnabled = Boolean(watchConfig?.watch_enabled);
  const savedWatchDir = (watchConfig?.watch_dir || "").trim();
  const savedWatchMode = watchConfig?.watch_mode || "preview_notify";
  const savedWatchLocalCheck = watchConfig?.watch_include_local_disk_check ?? true;
  const isWatchDirty =
    draftWatchEnabled !== savedWatchEnabled ||
    draftWatchDir.trim() !== savedWatchDir ||
    draftWatchMode !== savedWatchMode ||
    draftWatchLocalCheck !== savedWatchLocalCheck;
  const watchSubfieldsDisabled = watchBusy || !draftWatchEnabled;

  return (
    <div className="reconcile-top-grid">
      <Card>
        <CardHeader>
          <CardTitle>导入 Telegram Desktop 导出文件</CardTitle>
          <CardDescription>
            支持直接拖拽磁盘上的 <code>result.json</code> 到下方区域，或手动浏览选择。
          </CardDescription>
        </CardHeader>
        <CardContent className="reconcile-panel-body">
          <div
            className={`reconcile-dropzone ${dragActive ? "reconcile-dropzone-active" : ""}`}
            data-testid="reconcile-dropzone"
          >
            <div className="reconcile-dropzone-copy">
              <strong>
                {selectedPath ? "已选择导出文件" : "将 result.json 拖拽到此处"}
              </strong>
              <code title={selectedPath || ""}>
                {selectedPath
                  ? formatMiddleEllipsisPath(selectedPath)
                  : "支持纯元数据导出（无需下载媒体文件）"}
              </code>
            </div>
            <Button
              variant={selectedPath ? "outline" : "default"}
              size="sm"
              onClick={chooseResultJson}
              disabled={busy}
            >
              <Icon name="folder" size={14} />
              选择 result.json
            </Button>
          </div>
          {dropWarning && <p className="settings-message-error">{dropWarning}</p>}

          <div className="reconcile-options-row">
            <div className="settings-field">
              <label htmlFor="reconcile-scope">对账范围</label>
              <select
                id="reconcile-scope"
                value={scopeKind}
                onChange={(e) => setScopeKind(e.target.value === "partial" ? "partial" : "full")}
                disabled={busy}
              >
                <option value="full">全量导出 (Full)</option>
                <option value="partial">局部时间范围 (Partial)</option>
              </select>
            </div>
            <div className="reconcile-toggle-slot">
              <Toggle
                checked={includeLocalDiskCheck}
                onCheckedChange={setIncludeLocalDiskCheck}
                disabled={busy}
              >
                同时执行本地磁盘巡检
              </Toggle>
            </div>
          </div>

          {scopeKind === "partial" && (
            <div className="reconcile-partial-box">
              <div className="reconcile-date-grid">
                <div className="settings-field">
                  <label htmlFor="reconcile-min-date">起始日期 (UTC)</label>
                  <input
                    id="reconcile-min-date"
                    type="date"
                    value={minDate}
                    onChange={(e) => setMinDate(e.target.value)}
                    disabled={busy}
                  />
                </div>
                <div className="settings-field">
                  <label htmlFor="reconcile-max-date">结束日期 (UTC)</label>
                  <input
                    id="reconcile-max-date"
                    type="date"
                    value={maxDate}
                    onChange={(e) => setMaxDate(e.target.value)}
                    disabled={busy}
                  />
                </div>
              </div>
              <p className="reconcile-hint">
                局部导出仅比对所选时间窗口内的消息，不会将范围外的历史记录误标为远端已删除。
              </p>
            </div>
          )}

          <div className="reconcile-disclosure-stack">
            <details className="reconcile-disclosure">
              <summary>高级选项（临时覆盖频道 ID / 容错开关）</summary>
              <div className="config-rules-body reconcile-advanced-body">
                <div className="settings-field">
                  <label htmlFor="reconcile-override-chat">
                    临时期望 Chat ID（留空则使用当前配置：{configuredChatId || "未配置"}）
                  </label>
                  <input
                    id="reconcile-override-chat"
                    type="text"
                    placeholder="-1001234567890"
                    value={overrideChatId}
                    onChange={(e) => setOverrideChatId(e.target.value)}
                    disabled={busy}
                  />
                </div>
                <Toggle
                  checked={allowChatIdMismatch}
                  onCheckedChange={setAllowChatIdMismatch}
                  disabled={busy}
                >
                  允许忽略频道 ID 不一致校验（高风险：可能将其他频道数据混入当前账本）
                </Toggle>
              </div>
            </details>

            <details className="reconcile-disclosure">
              <summary>如何 10 秒导出纯元数据 result.json（3 步指引）</summary>
              <div className="config-rules-body">
                <ol className="reconcile-guide-steps">
                  <li>打开 Telegram Desktop，进入目标归档频道，点击右上角 <strong>⋮</strong> → <strong>Export chat history</strong>。</li>
                  <li><strong>取消勾选所有媒体文件</strong>（Photos / Video files / Voice / Files 等全部不勾选），仅保留消息元数据。</li>
                  <li>Format 选择 <strong>Machine-readable JSON</strong>，点击 Export，将生成的 <code>result.json</code> 拖入上方区域即可。</li>
                </ol>
              </div>
            </details>
          </div>
        </CardContent>
        <CardFooter className="reconcile-card-footer">
          <Button
            variant="outline"
            size="sm"
            onClick={() => onRunReconcile(buildRequest(true))}
            disabled={busy || !selectedPath}
          >
            <Icon name="search" size={14} />
            {busy ? "正在分析…" : "预检预览 (Dry Run)"}
          </Button>
          <Button
            size="sm"
            onClick={() => onRunReconcile(buildRequest(false))}
            disabled={busy || !selectedPath}
          >
            <Icon name="check" size={14} />
            {busy ? "正在执行…" : "正式执行对账"}
          </Button>
        </CardFooter>
      </Card>

      <Card>
        <CardHeader>
          <div className="section-header">
            <div>
              <CardTitle>固定导出目录自动监听</CardTitle>
              <CardDescription>
                自动识别目录及 <code>ChatExport_*</code> 子目录内的新增 <code>result.json</code>。
              </CardDescription>
            </div>
            <Badge variant={watchBadgeVariant}>
              <i className={watchDotClass} aria-hidden="true" />
              {watchBadgeLabel}
            </Badge>
          </div>
        </CardHeader>
        <CardContent className="reconcile-panel-body">
          <Toggle
            checked={draftWatchEnabled}
            onCheckedChange={setDraftWatchEnabled}
            disabled={watchBusy}
          >
            启用导出目录后台监听
          </Toggle>

          <div
            className={`reconcile-watch-subfields ${!draftWatchEnabled ? "reconcile-watch-subfields-disabled" : ""}`}
            aria-disabled={!draftWatchEnabled}
          >
            <div className="settings-field">
              <label htmlFor="reconcile-watch-dir">监听目录路径</label>
              <div className="proxy-diagnose-inline">
                <input
                  id="reconcile-watch-dir"
                  type="text"
                  placeholder="例如：D:\TelegramDesktop\Exports"
                  value={draftWatchDir}
                  onChange={(e) => setDraftWatchDir(e.target.value)}
                  disabled={watchSubfieldsDisabled}
                />
                <Button variant="outline" size="sm" onClick={chooseWatchDir} disabled={watchSubfieldsDisabled}>
                  选择目录
                </Button>
              </div>
            </div>

            <div className="settings-field">
              <label htmlFor="reconcile-watch-mode">发现新导出时的触发模式</label>
              <select
                id="reconcile-watch-mode"
                value={draftWatchMode}
                onChange={(e) => setDraftWatchMode(e.target.value)}
                disabled={watchSubfieldsDisabled}
              >
                <option value="preview_notify">仅预检并提醒（推荐，防误覆盖）</option>
                <option value="auto_reconcile">自动执行正式对账并入账</option>
              </select>
            </div>

            <Toggle
              checked={draftWatchLocalCheck}
              onCheckedChange={setDraftWatchLocalCheck}
              disabled={watchSubfieldsDisabled}
            >
              自动监听时同步执行本地磁盘巡检
            </Toggle>
          </div>

          {watchStatus?.last_error && (
            <p className="settings-message-error" role="alert">
              监听提示：{watchStatus.last_error}
            </p>
          )}
          {watchStatus?.last_detected_path && (
            <p className="reconcile-hint">
              最近发现：<code>{watchStatus.last_detected_path}</code>
            </p>
          )}
        </CardContent>
        <CardFooter className="reconcile-card-footer">
          <Button
            variant="outline"
            size="sm"
            onClick={onScanWatchDirNow}
            disabled={watchBusy || !draftWatchDir.trim()}
          >
            <Icon name="refresh" size={14} />
            立即扫描目录
          </Button>
          <Button
            variant={isWatchDirty ? "default" : "outline"}
            size="sm"
            onClick={handleSaveWatch}
            disabled={watchBusy}
          >
            保存监听配置
          </Button>
        </CardFooter>
      </Card>
    </div>
  );
}
