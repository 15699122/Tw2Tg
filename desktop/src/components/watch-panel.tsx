import { useCallback, useEffect, useState } from "react";
import type { FormEvent, ReactElement } from "react";
import type {
  KnownBatchAccount,
  UpsertWatchTargetRequest,
  WatchConfig,
  WatchRunDto,
  WatchRuntimeStatus,
  WatchTargetDto,
} from "../types/generated/index.ts";
import {
  deleteWatchTarget,
  formatWatchCountdown,
  formatWatchRunCounts,
  getWatchRuntimeStatus,
  listWatchRuns,
  listWatchTargets,
  listenWatchRunCompleted,
  listenWatchStatusChanged,
  refreshWatchCookiesAndResume,
  setWatchBackfillMode,
  toggleWatchTarget,
  triggerWatchTargetNow,
  updateWatchSettings,
  upsertWatchTarget,
  watchStopReasonBadge,
} from "../lib/watch-api.ts";
import { Alert, EmptyState, formatTime } from "../pages/shared.tsx";
import { Badge } from "./ui/badge";
import type { BadgeVariant } from "./ui/badge";
import { Button } from "./ui/button";
import { Card, CardContent, CardDescription, CardFooter, CardHeader, CardTitle } from "./ui/card";
import { Toggle } from "./ui/toggle.tsx";
import Icon from "./icon.tsx";
import WatchBookmarksCard from "./watch-bookmarks-card.tsx";

export interface WatchPanelProps {
  knownAccounts: readonly KnownBatchAccount[];
  onOpenSettings?: () => void;
}

const DEFAULT_WATCH_CONFIG: WatchConfig = {
  enabled: false,
  default_interval_minutes: 60,
  max_tweets_per_run: 50,
  startup_delay_seconds: 90,
  jitter_ratio_percent: 15,
  max_consecutive_failures: 3,
  backoff_base_minutes: 15,
  lookback_buffer_minutes: 30,
};

function runtimeStateLabel(status: WatchRuntimeStatus | null): { text: string; variant: BadgeVariant } {
  if (!status) return { text: "加载中", variant: "secondary" };
  if (status.state === "running") {
    return {
      text: status.active_username ? `正在巡检 @${status.active_username}` : "巡检中",
      variant: "warning",
    };
  }
  if (status.state === "queue_paused") return { text: "队列限流暂停", variant: "destructive" };
  if (status.state === "idle") return { text: "定时运行中", variant: "success" };
  return { text: "总开关已关闭", variant: "secondary" };
}

function runStatusBadge(status: string): { text: string; variant: BadgeVariant } {
  if (status === "SUCCEEDED") return { text: "成功", variant: "success" };
  if (status === "SKIPPED_QUEUE_PAUSED") return { text: "队列暂停跳过", variant: "secondary" };
  if (status === "AUTH_PAUSED") return { text: "鉴权熔断", variant: "destructive" };
  if (status === "RATE_LIMITED") return { text: "限流退避", variant: "warning" };
  return { text: "失败", variant: "destructive" };
}

function pausedReasonLabel(reason: string | null | undefined): string {
  if (reason === "AUTH_REQUIRED") return "鉴权失效已熔断";
  if (reason === "MAX_FAILURES") return "连续失败已熔断";
  return reason ? `已熔断 (${reason})` : "";
}

function parseTagsInput(raw: string): string[] {
  return raw
    .split(/[,，]/)
    .map((item) => item.trim())
    .filter((item, idx, arr) => item.length > 0 && arr.indexOf(item) === idx);
}

export default function WatchPanel({
  knownAccounts,
  onOpenSettings,
}: WatchPanelProps): ReactElement {
  const [status, setStatus] = useState<WatchRuntimeStatus | null>(null);
  const [targets, setTargets] = useState<WatchTargetDto[]>([]);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState("");
  const [notice, setNotice] = useState("");
  const [cookieGuidance, setCookieGuidance] = useState("");
  const [refreshingCookies, setRefreshingCookies] = useState(false);
  const [nowMs, setNowMs] = useState(() => Date.now());

  // Global settings editor
  const [configExpanded, setConfigExpanded] = useState(false);
  const [draftConfig, setDraftConfig] = useState<WatchConfig>(DEFAULT_WATCH_CONFIG);
  const [configBusy, setConfigBusy] = useState(false);
  const [configMessage, setConfigMessage] = useState("");

  // Add / edit target form
  const [editingId, setEditingId] = useState<string | null>(null);
  const [username, setUsername] = useState("");
  const [profileUrl, setProfileUrl] = useState("");
  const [intervalMinutes, setIntervalMinutes] = useState("60");
  const [includeReposts, setIncludeReposts] = useState(false);
  const [includeWithoutMedia, setIncludeWithoutMedia] = useState(false);
  const [mediaKind, setMediaKind] = useState("media");
  const [tagsText, setTagsText] = useState("");
  const [formBusy, setFormBusy] = useState(false);

  // Per-target interactive states
  const [busyTargetId, setBusyTargetId] = useState<string | null>(null);
  const [confirmDeleteId, setConfirmDeleteId] = useState<string | null>(null);
  const [expandedRunsId, setExpandedRunsId] = useState<string | null>(null);
  const [runsByTarget, setRunsByTarget] = useState<Record<string, WatchRunDto[]>>({});
  const [runsLoadingId, setRunsLoadingId] = useState<string | null>(null);

  const loadRunsFor = useCallback(async (targetId: string): Promise<void> => {
    setRunsLoadingId(targetId);
    try {
      const rows = await listWatchRuns(targetId, 20);
      setRunsByTarget((prev) => ({ ...prev, [targetId]: Array.isArray(rows) ? rows : [] }));
    } catch (reason: unknown) {
      setError(`加载运行历史失败：${String(reason)}`);
    } finally {
      setRunsLoadingId((current) => (current === targetId ? null : current));
    }
  }, []);

  const refreshAll = useCallback(async (): Promise<void> => {
    setLoading(true);
    setError("");
    try {
      const [nextStatus, nextTargets] = await Promise.all([
        getWatchRuntimeStatus(),
        listWatchTargets(),
      ]);
      setStatus(nextStatus);
      setDraftConfig(nextStatus.config);
      setTargets(Array.isArray(nextTargets) ? nextTargets : []);
    } catch (reason: unknown) {
      setError(`读取定时巡检状态失败：${String(reason)}`);
    } finally {
      setLoading(false);
    }
  }, []);

  useEffect(() => {
    void refreshAll();
  }, [refreshAll]);

  useEffect(() => {
    const timer = window.setInterval(() => setNowMs(Date.now()), 30_000);
    return () => window.clearInterval(timer);
  }, []);

  useEffect(() => {
    let disposed = false;
    let unlistenStatus: (() => void) | null = null;
    let unlistenRun: (() => void) | null = null;
    void listenWatchStatusChanged((payload) => {
      if (disposed || !payload) return;
      setStatus(payload);
      setDraftConfig(payload.config);
    }).then((unlisten) => {
      if (disposed) unlisten();
      else unlistenStatus = unlisten;
    });
    void listenWatchRunCompleted((payload) => {
      if (disposed || !payload) return;
      void listWatchTargets()
        .then((rows) => {
          if (!disposed) setTargets(Array.isArray(rows) ? rows : []);
        })
        .catch(() => {});
      setExpandedRunsId((currentExpanded) => {
        if (currentExpanded && currentExpanded === payload.target_id) {
          void loadRunsFor(currentExpanded);
        }
        return currentExpanded;
      });
    }).then((unlisten) => {
      if (disposed) unlisten();
      else unlistenRun = unlisten;
    });
    return () => {
      disposed = true;
      unlistenStatus?.();
      unlistenRun?.();
    };
  }, [loadRunsFor]);

  const handleToggleGlobal = async (enabled: boolean): Promise<void> => {
    const base = status?.config ?? draftConfig;
    setConfigBusy(true);
    setConfigMessage("");
    setError("");
    try {
      const next = await updateWatchSettings({ ...base, enabled });
      setStatus(next);
      setDraftConfig(next.config);
      setConfigMessage(enabled ? "已开启定时增量巡检。" : "已关闭定时自动巡检（仍支持单目标手动立即巡检）。");
    } catch (reason: unknown) {
      setError(`更新定时巡检总开关失败：${String(reason)}`);
    } finally {
      setConfigBusy(false);
    }
  };

  const handleSaveGlobalConfig = async (event: FormEvent<HTMLFormElement>): Promise<void> => {
    event.preventDefault();
    setConfigBusy(true);
    setConfigMessage("");
    setError("");
    try {
      const next = await updateWatchSettings(draftConfig);
      setStatus(next);
      setDraftConfig(next.config);
      setConfigMessage("全局巡检策略已保存。");
    } catch (reason: unknown) {
      setError(`保存全局巡检策略失败：${String(reason)}`);
    } finally {
      setConfigBusy(false);
    }
  };

  const resetForm = (): void => {
    setEditingId(null);
    setUsername("");
    setProfileUrl("");
    setIntervalMinutes(String(status?.config.default_interval_minutes ?? 60));
    setIncludeReposts(false);
    setIncludeWithoutMedia(false);
    setMediaKind("media");
    setTagsText("");
  };

  const handleUsernameInput = (nextValue: string): void => {
    const prevClean = username.trim().replace(/^@+/, "");
    const nextClean = nextValue.trim().replace(/^@+/, "");
    setUsername(nextValue);
    if (!profileUrl.trim() || profileUrl.trim() === (prevClean ? `https://x.com/${prevClean}` : "")) {
      setProfileUrl(nextClean ? `https://x.com/${nextClean}` : "");
    }
  };

  const handlePickKnownAccount = (handle: string): void => {
    if (!handle) return;
    const clean = handle.trim().replace(/^@+/, "");
    setEditingId(null);
    setUsername(clean);
    setProfileUrl(`https://x.com/${clean}`);
  };

  const handleEditTarget = (target: WatchTargetDto): void => {
    setEditingId(target.id);
    setUsername(target.username);
    setProfileUrl(target.profile_url);
    setIntervalMinutes(String(target.interval_minutes));
    setIncludeReposts(target.include_reposts);
    setIncludeWithoutMedia(target.include_without_media);
    setMediaKind(target.media_kind || "all");
    setTagsText(target.tags.join(", "));
    setNotice(`正在编辑监控目标 @${target.username}。`);
  };

  const handleSubmitTarget = async (event: FormEvent<HTMLFormElement>): Promise<void> => {
    event.preventDefault();
    const clean = username.trim().replace(/^@+/, "");
    if (!clean) {
      setError("请输入要监控的 X 账号用户名。");
      return;
    }
    const parsedInterval = Number(intervalMinutes);
    if (!Number.isFinite(parsedInterval) || parsedInterval < 15 || parsedInterval > 10080) {
      setError("巡检间隔必须在 15 到 10080 分钟之间。");
      return;
    }
    setFormBusy(true);
    setError("");
    setNotice("");
    const request: UpsertWatchTargetRequest = {
      id: editingId,
      source_type: null,
      source_key: null,
      username: clean,
      profile_url: profileUrl.trim() || `https://x.com/${clean}`,
      enabled: true,
      interval_minutes: Math.round(parsedInterval),
      include_reposts: includeReposts,
      include_without_media: mediaKind === "all" && includeWithoutMedia,
      media_kind: mediaKind === "all" ? null : mediaKind,
      tags: parseTagsInput(tagsText),
      browser: null,
      profile: null,
    };
    try {
      const saved = await upsertWatchTarget(request);
      setTargets((prev) => {
        const exists = prev.some((item) => item.id === saved.id);
        return exists ? prev.map((item) => (item.id === saved.id ? saved : item)) : [saved, ...prev];
      });
      setNotice(editingId ? `已更新监控目标 @${saved.username}。` : `已添加监控目标 @${saved.username}。`);
      resetForm();
      void getWatchRuntimeStatus().then(setStatus).catch(() => {});
    } catch (reason: unknown) {
      setError(`保存监控目标失败：${String(reason)}`);
    } finally {
      setFormBusy(false);
    }
  };

  const handleToggleTarget = async (target: WatchTargetDto, enabled: boolean): Promise<void> => {
    setBusyTargetId(target.id);
    setError("");
    setNotice("");
    try {
      const updated = await toggleWatchTarget(target.id, enabled);
      setTargets((prev) => prev.map((item) => (item.id === updated.id ? updated : item)));
      setNotice(enabled ? `已启用 @${updated.username}（熔断与失败计数已重置）。` : `已暂停 @${updated.username}。`);
    } catch (reason: unknown) {
      setError(`切换目标状态失败：${String(reason)}`);
    } finally {
      setBusyTargetId(null);
    }
  };

  const handleTriggerNow = async (target: WatchTargetDto): Promise<void> => {
    setBusyTargetId(target.id);
    setError("");
    setNotice("");
    try {
      const result = await triggerWatchTargetNow(target.id);
      if (!result.accepted) {
        setError(result.reason || "当前无法立即巡检。");
      } else if (result.run_event) {
        const ev = result.run_event;
        setNotice(
          ev.status === "SUCCEEDED"
            ? `@${ev.username} 手动巡检完成：发现 ${ev.discovered_count} 条，新入队 ${ev.new_enqueued} 条。`
            : `@${ev.username} 手动巡检结束（${ev.status}）：${ev.error_message || ev.error_code || "请检查运行历史"}`,
        );
      }
      await refreshAll();
      if (expandedRunsId === target.id) {
        await loadRunsFor(target.id);
      }
    } catch (reason: unknown) {
      setError(`手动立即巡检失败：${String(reason)}`);
    } finally {
      setBusyTargetId(null);
    }
  };

  const handleDeleteTarget = async (target: WatchTargetDto): Promise<void> => {
    setBusyTargetId(target.id);
    setError("");
    setNotice("");
    try {
      await deleteWatchTarget(target.id);
      setTargets((prev) => prev.filter((item) => item.id !== target.id));
      setConfirmDeleteId(null);
      if (expandedRunsId === target.id) setExpandedRunsId(null);
      if (editingId === target.id) resetForm();
      setNotice(`已删除监控目标 @${target.username}。`);
    } catch (reason: unknown) {
      setError(`删除监控目标失败：${String(reason)}`);
    } finally {
      setBusyTargetId(null);
    }
  };

  const handleToggleRuns = (targetId: string): void => {
    if (expandedRunsId === targetId) {
      setExpandedRunsId(null);
      return;
    }
    setExpandedRunsId(targetId);
    void loadRunsFor(targetId);
  };

  const handleSaveBookmarks = async (request: UpsertWatchTargetRequest): Promise<void> => {
    setBusyTargetId("watch-bookmarks");
    setError("");
    setNotice("");
    setCookieGuidance("");
    try {
      const saved = await upsertWatchTarget(request);
      setTargets((prev) => {
        const exists = prev.some((item) => item.id === saved.id);
        return exists ? prev.map((item) => (item.id === saved.id ? saved : item)) : [saved, ...prev];
      });
      setNotice("已保存 X 书签定时巡检配置。");
      void getWatchRuntimeStatus().then(setStatus).catch(() => {});
    } catch (reason: unknown) {
      setError(`保存 X 书签定时巡检失败：${String(reason)}`);
    } finally {
      setBusyTargetId(null);
    }
  };

  const handleSetBackfillMode = async (
    target: WatchTargetDto,
    mode: "idle" | "active",
    triggerNow: boolean,
  ): Promise<void> => {
    setBusyTargetId(target.id);
    setError("");
    setNotice("");
    try {
      const updated = await setWatchBackfillMode(target.id, mode, triggerNow);
      setTargets((prev) => prev.map((item) => (item.id === updated.id ? updated : item)));
      setNotice(
        mode === "active"
          ? triggerNow
            ? "已开启历史书签回填并执行一轮扫描。"
            : "已开启历史书签回填，将按排程继续推进。"
          : "已停止历史书签回填，恢复常规增量巡检。",
      );
      await refreshAll();
      if (expandedRunsId === target.id) {
        await loadRunsFor(target.id);
      }
    } catch (reason: unknown) {
      setError(`切换历史回填状态失败：${String(reason)}`);
    } finally {
      setBusyTargetId(null);
    }
  };

  const handleRefreshCookies = async (
    targetId: string | null = null,
    triggerNow = false,
  ): Promise<void> => {
    setRefreshingCookies(true);
    setError("");
    setNotice("");
    setCookieGuidance("");
    try {
      const result = await refreshWatchCookiesAndResume(targetId, triggerNow);
      if (result.status === "refreshed") {
        setNotice(result.message);
        await refreshAll();
      } else {
        setCookieGuidance(result.message);
      }
    } catch (reason: unknown) {
      setError(`刷新浏览器 Cookie 失败：${String(reason)}`);
    } finally {
      setRefreshingCookies(false);
    }
  };

  const stateBadge = runtimeStateLabel(status);
  const isRunning = status?.state === "running";
  const isQueuePaused = Boolean(status?.queue_paused);
  const bookmarksTarget = targets.find((t) => t.source_type === "bookmarks") ?? null;
  const accountTargets = targets.filter((t) => t.source_type !== "bookmarks");
  const authPausedTargets = targets.filter((t) => t.paused_reason === "AUTH_REQUIRED");

  return (
    <div className="watch-panel-stack">
      {error && <Alert message={error} />}
      {notice && <div className="watch-notice-bar">{notice}</div>}
      {cookieGuidance && (
        <div className="watch-queue-paused-banner">
          <span>{cookieGuidance}</span>
          {onOpenSettings && (
            <Button
              type="button"
              size="sm"
              variant="outline"
              style={{ marginLeft: "0.75rem" }}
              onClick={onOpenSettings}
            >
              前往设置
            </Button>
          )}
        </div>
      )}
      {authPausedTargets.length > 0 && (
        <div className="watch-queue-paused-banner">
          <span>
            当前有 {authPausedTargets.length} 个巡检目标因登录态或 Cookie 失效已熔断暂停。
          </span>
          <Button
            type="button"
            size="sm"
            style={{ marginLeft: "0.75rem" }}
            disabled={refreshingCookies}
            onClick={() => void handleRefreshCookies(null, false)}
          >
            {refreshingCookies ? "正在同步 Cookie…" : "从扩展刷新 Cookie 并恢复全部"}
          </Button>
        </div>
      )}

      {/* Top runtime status & global config card */}
      <Card>
        <CardHeader className="watch-status-header">
          <div className="watch-status-title-row">
            <div>
              <CardTitle className="text-sm">定时增量巡检（Watch）</CardTitle>
              <CardDescription className="text-xs">
                复用现有账号抓取、代理/Cookie 与 SQLite 去重账本；单并发 + 随机抖动 + 失败退避熔断。
              </CardDescription>
            </div>
            <div className="watch-status-actions">
              <Badge variant={stateBadge.variant}>{stateBadge.text}</Badge>
              <label className="watch-global-switch">
                <span>自动巡检</span>
                <Toggle
                  checked={Boolean(status?.enabled)}
                  disabled={configBusy || loading}
                  onCheckedChange={(next) => void handleToggleGlobal(next)}
                  aria-label="启用定时增量巡检"
                />
              </label>
            </div>
          </div>
        </CardHeader>
        <CardContent className="watch-status-strip">
          <div className="watch-kpi-cell">
            <span>下次巡检</span>
            <strong>
              {status?.next_run_at
                ? `${formatWatchCountdown(status.next_run_at, nowMs)}${status.next_target_username ? ` · @${status.next_target_username}` : ""}`
                : "暂无待执行目标"}
            </strong>
          </div>
          <div className="watch-kpi-cell">
            <span>最近完成</span>
            <strong>{status?.last_run_at ? formatTime(status.last_run_at) : "尚未运行"}</strong>
          </div>
          <div className="watch-kpi-cell">
            <span>监控目标</span>
            <strong>
              {targets.filter((t) => t.enabled).length} 启用 / {targets.length} 总计
            </strong>
          </div>
          <div className="watch-kpi-cell watch-kpi-action">
            <Button
              type="button"
              size="sm"
              variant="outline"
              onClick={() => setConfigExpanded((prev) => !prev)}
            >
              <Icon name="sliders" size={14} />
              {configExpanded ? "收起策略" : "巡检策略"}
            </Button>
          </div>
        </CardContent>
        {isQueuePaused && (
          <div className="watch-queue-paused-banner">
            下载队列因限流已暂停（{status?.queue_pause_reason || "HTTP 429"}），定时巡检会自动顺延且不计入失败次数。
          </div>
        )}
        {configExpanded && (
          <form onSubmit={(e) => void handleSaveGlobalConfig(e)}>
            <CardContent className="watch-config-grid">
              <label className="watch-field">
                <span>默认巡检间隔（分钟，≥15）</span>
                <input
                  type="number"
                  min={15}
                  max={10080}
                  value={draftConfig.default_interval_minutes}
                  onChange={(e) =>
                    setDraftConfig((prev) => ({
                      ...prev,
                      default_interval_minutes: Number(e.target.value) || 15,
                    }))
                  }
                />
              </label>
              <label className="watch-field">
                <span>单次最大抓取上限（1–200）</span>
                <input
                  type="number"
                  min={1}
                  max={200}
                  value={draftConfig.max_tweets_per_run}
                  onChange={(e) =>
                    setDraftConfig((prev) => ({
                      ...prev,
                      max_tweets_per_run: Number(e.target.value) || 1,
                    }))
                  }
                />
              </label>
              <label className="watch-field">
                <span>连续失败熔断阈值（1–10）</span>
                <input
                  type="number"
                  min={1}
                  max={10}
                  value={draftConfig.max_consecutive_failures}
                  onChange={(e) =>
                    setDraftConfig((prev) => ({
                      ...prev,
                      max_consecutive_failures: Number(e.target.value) || 1,
                    }))
                  }
                />
              </label>
              <label className="watch-field">
                <span>水位回溯缓冲（分钟）</span>
                <input
                  type="number"
                  min={0}
                  max={1440}
                  value={draftConfig.lookback_buffer_minutes}
                  onChange={(e) =>
                    setDraftConfig((prev) => ({
                      ...prev,
                      lookback_buffer_minutes: Math.max(0, Number(e.target.value) || 0),
                    }))
                  }
                />
              </label>
              <label className="watch-field">
                <span>随机抖动比例（0–50%）</span>
                <input
                  type="number"
                  min={0}
                  max={50}
                  value={draftConfig.jitter_ratio_percent}
                  onChange={(e) =>
                    setDraftConfig((prev) => ({
                      ...prev,
                      jitter_ratio_percent: Math.max(0, Number(e.target.value) || 0),
                    }))
                  }
                />
              </label>
              <label className="watch-field">
                <span>启动延迟（秒，10–600）</span>
                <input
                  type="number"
                  min={10}
                  max={600}
                  value={draftConfig.startup_delay_seconds}
                  onChange={(e) =>
                    setDraftConfig((prev) => ({
                      ...prev,
                      startup_delay_seconds: Number(e.target.value) || 10,
                    }))
                  }
                />
              </label>
            </CardContent>
            <CardFooter className="watch-card-footer">
              <span className="watch-footer-hint">
                {configMessage || "即使总开关关闭，仍可在下方对单个目标点击「立即巡检」验证。"}
              </span>
              <Button type="submit" size="sm" disabled={configBusy}>
                {configBusy ? "保存中…" : "保存巡检策略"}
              </Button>
            </CardFooter>
          </form>
        )}
      </Card>

      {/* Add / edit watch target card */}
      <Card>
        <CardHeader>
          <CardTitle className="text-sm">{editingId ? `编辑监控目标 @${username}` : "添加监控账号"}</CardTitle>
          <CardDescription className="text-xs">
            可从历史归档账号一键带入，或直接输入任意 X 用户名；增量水位由系统自动维护。
          </CardDescription>
        </CardHeader>
        <form onSubmit={(e) => void handleSubmitTarget(e)}>
          <CardContent className="watch-form-body">
            {knownAccounts.length > 0 && (
              <div className="watch-known-accounts">
                <span className="watch-known-label">历史账号快速带入：</span>
                <div className="watch-known-chips">
                  {knownAccounts.slice(0, 12).map((acc) => (
                    <Button
                      key={acc.username}
                      type="button"
                      size="sm"
                      variant="outline"
                      onClick={() => handlePickKnownAccount(acc.username)}
                    >
                      @{acc.username}
                    </Button>
                  ))}
                </div>
              </div>
            )}
            <div className="watch-form-grid">
              <label className="watch-field">
                <span>账号用户名（@handle）</span>
                <input
                  type="text"
                  placeholder="例如：elonmusk"
                  value={username}
                  onChange={(e) => handleUsernameInput(e.target.value)}
                  required
                />
              </label>
              <label className="watch-field">
                <span>主页链接</span>
                <input
                  type="url"
                  placeholder="https://x.com/username"
                  value={profileUrl}
                  onChange={(e) => setProfileUrl(e.target.value)}
                  required
                />
              </label>
              <label className="watch-field">
                <span>巡检间隔（分钟，≥15）</span>
                <input
                  type="number"
                  min={15}
                  max={10080}
                  value={intervalMinutes}
                  onChange={(e) => setIntervalMinutes(e.target.value)}
                  required
                />
              </label>
              <label className="watch-field">
                <span>媒体筛选</span>
                <select value={mediaKind} onChange={(e) => setMediaKind(e.target.value)}>
                  <option value="media">仅含媒体（默认）</option>
                  <option value="photo">仅图片</option>
                  <option value="video">仅视频</option>
                  <option value="all">全部推文</option>
                </select>
              </label>
              <label className="watch-field watch-field-wide">
                <span>自动附加标签（逗号分隔，可选）</span>
                <input
                  type="text"
                  placeholder="例如：画师, 日常巡检"
                  value={tagsText}
                  onChange={(e) => setTagsText(e.target.value)}
                />
              </label>
            </div>
            <div className="watch-form-toggles">
              <label className="watch-inline-toggle">
                <Toggle
                  checked={includeReposts}
                  onCheckedChange={setIncludeReposts}
                  aria-label="包含转推"
                />
                <span>包含转推</span>
              </label>
              <label className="watch-inline-toggle">
                <Toggle
                  checked={mediaKind === "all" && includeWithoutMedia}
                  disabled={mediaKind !== "all"}
                  onCheckedChange={setIncludeWithoutMedia}
                  aria-label="包含纯文本推文"
                />
                <span>包含纯文本推文（仅「全部推文」模式下生效）</span>
              </label>
            </div>
          </CardContent>
          <CardFooter className="watch-card-footer">
            <span className="watch-footer-hint">
              {editingId ? "保存后将更新配置；若目标曾熔断，保存会自动恢复监控。" : "新目标默认启用，将在一个巡检间隔后自动执行首次巡检，或可立即手动触发。"}
            </span>
            <div className="watch-footer-buttons">
              {editingId && (
                <Button type="button" size="sm" variant="outline" onClick={resetForm}>
                  取消编辑
                </Button>
              )}
              <Button type="submit" size="sm" disabled={formBusy}>
                {formBusy ? "保存中…" : editingId ? "保存修改" : "添加监控目标"}
              </Button>
            </div>
          </CardFooter>
        </form>
      </Card>

      {/* X Bookmarks quick card */}
      <WatchBookmarksCard
        target={bookmarksTarget}
        defaultIntervalMinutes={status?.config.default_interval_minutes ?? 60}
        nowMs={nowMs}
        isRunning={isRunning}
        isActiveNow={Boolean(bookmarksTarget && status?.active_target_id === bookmarksTarget.id)}
        isQueuePaused={isQueuePaused}
        busy={busyTargetId === "watch-bookmarks"}
        refreshingCookies={refreshingCookies}
        runs={bookmarksTarget ? runsByTarget[bookmarksTarget.id] || [] : []}
        runsExpanded={Boolean(bookmarksTarget && expandedRunsId === bookmarksTarget.id)}
        runsLoading={Boolean(bookmarksTarget && runsLoadingId === bookmarksTarget.id)}
        onSave={handleSaveBookmarks}
        onToggle={handleToggleTarget}
        onTriggerNow={handleTriggerNow}
        onToggleRuns={handleToggleRuns}
        onRefreshCookies={(tid, trigger) => handleRefreshCookies(tid, trigger)}
        onSetBackfillMode={handleSetBackfillMode}
      />

      {/* Targets list */}
      <Card>
        <CardHeader className="watch-list-header">
          <div>
            <CardTitle className="text-sm">博主账号监控列表</CardTitle>
            <CardDescription className="text-xs">
              展示各账号的增量水位、下次巡检倒计时、最近新增数与熔断状态。
            </CardDescription>
          </div>
          <Button type="button" size="sm" variant="outline" onClick={() => void refreshAll()} disabled={loading}>
            <Icon name="refresh" size={14} />
            刷新
          </Button>
        </CardHeader>
        <CardContent className="watch-list-content">
          {loading && accountTargets.length === 0 ? (
            <p className="watch-muted-text">正在加载监控目标…</p>
          ) : accountTargets.length === 0 ? (
            <EmptyState
              title="尚未添加任何定时监控账号"
              detail="在上方选择一个历史账号或输入 @username，即可按设定周期自动增量抓取新推文。"
            />
          ) : (
            <div className="watch-target-list">
              {accountTargets.map((target) => {
                const isTargetBusy = busyTargetId === target.id;
                const isActiveNow = status?.active_target_id === target.id;
                const runs = runsByTarget[target.id] || [];
                const isExpanded = expandedRunsId === target.id;
                return (
                  <div className="watch-target-item" key={target.id}>
                    <div className="watch-target-main">
                      <div className="watch-target-info">
                        <div className="watch-target-title-row">
                          <strong>@{target.username}</strong>
                          <span className="watch-interval-pill">每 {target.interval_minutes} 分钟</span>
                          {isActiveNow && <Badge variant="warning">巡检中</Badge>}
                          {target.paused_reason && (
                            <Badge variant="destructive">{pausedReasonLabel(target.paused_reason)}</Badge>
                          )}
                          {target.paused_reason === "AUTH_REQUIRED" && (
                            <Button
                              type="button"
                              size="sm"
                              variant="outline"
                              disabled={refreshingCookies || isTargetBusy}
                              onClick={() => void handleRefreshCookies(target.id, true)}
                            >
                              {refreshingCookies ? "同步中…" : "从扩展刷新 Cookie 并恢复"}
                            </Button>
                          )}
                          {!target.paused_reason && target.consecutive_failures > 0 && (
                            <Badge variant="warning">连续失败 {target.consecutive_failures} 次</Badge>
                          )}
                          {target.tags.map((tag) => (
                            <Badge key={tag} variant="secondary">#{tag}</Badge>
                          ))}
                        </div>
                        <div className="watch-target-meta">
                          <span>水位：{target.last_checked_at ? formatTime(target.last_checked_at) : "首次待抓取"}</span>
                          <span>下次：{target.enabled ? formatWatchCountdown(target.next_run_at, nowMs) : "已暂停"}</span>
                          <span>最近新增：{target.last_new_count} 条</span>
                        </div>
                        {target.last_error_message && (
                          <p className="watch-target-error">
                            {target.last_error_code ? `${target.last_error_code}: ` : ""}
                            {target.last_error_message}
                          </p>
                        )}
                      </div>
                      <div className="watch-target-controls">
                        <Toggle
                          checked={target.enabled}
                          disabled={isTargetBusy}
                          onCheckedChange={(next) => void handleToggleTarget(target, next)}
                          aria-label={`切换 @${target.username} 监控状态`}
                        />
                        <Button
                          type="button"
                          size="sm"
                          variant="outline"
                          disabled={isTargetBusy || isRunning || isQueuePaused}
                          onClick={() => void handleTriggerNow(target)}
                        >
                          {isActiveNow ? "巡检中…" : "立即巡检"}
                        </Button>
                        <Button
                          type="button"
                          size="sm"
                          variant="outline"
                          onClick={() => handleToggleRuns(target.id)}
                        >
                          {isExpanded ? "收起历史" : "运行历史"}
                        </Button>
                        <Button
                          type="button"
                          size="sm"
                          variant="outline"
                          onClick={() => handleEditTarget(target)}
                        >
                          编辑
                        </Button>
                        {confirmDeleteId === target.id ? (
                          <div className="watch-delete-confirm">
                            <Button
                              type="button"
                              size="sm"
                              variant="destructive"
                              disabled={isTargetBusy}
                              onClick={() => void handleDeleteTarget(target)}
                            >
                              确认删除
                            </Button>
                            <Button
                              type="button"
                              size="sm"
                              variant="outline"
                              onClick={() => setConfirmDeleteId(null)}
                            >
                              取消
                            </Button>
                          </div>
                        ) : (
                          <Button
                            type="button"
                            size="sm"
                            variant="outline"
                            onClick={() => setConfirmDeleteId(target.id)}
                          >
                            删除
                          </Button>
                        )}
                      </div>
                    </div>

                    {isExpanded && (
                      <div className="watch-runs-drawer">
                        {runsLoadingId === target.id ? (
                          <p className="watch-muted-text">正在加载最近 20 条运行记录…</p>
                        ) : runs.length === 0 ? (
                          <p className="watch-muted-text">暂无运行记录。</p>
                        ) : (
                          <div className="watch-runs-list">
                            {runs.map((run) => {
                              const badge = runStatusBadge(run.status);
                              const stopBadge = watchStopReasonBadge(run.stop_reason);
                              return (
                                <div className="watch-run-row" key={run.id}>
                                  <Badge variant={badge.variant}>{badge.text}</Badge>
                                  {stopBadge && <Badge variant={stopBadge.variant}>{stopBadge.text}</Badge>}
                                  <span className="watch-run-time">{formatTime(run.started_at)}</span>
                                  <span>{run.trigger_kind === "manual" ? "手动" : "定时"}</span>
                                  <span>{formatWatchRunCounts(run)}</span>
                                  {run.error_message && (
                                    <span className="watch-run-error">
                                      {run.error_code ? `${run.error_code}: ` : ""}
                                      {run.error_message}
                                    </span>
                                  )}
                                </div>
                              );
                            })}
                          </div>
                        )}
                      </div>
                    )}
                  </div>
                );
              })}
            </div>
          )}
        </CardContent>
      </Card>
    </div>
  );
}
