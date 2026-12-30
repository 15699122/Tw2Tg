import { useState } from "react";
import type { FormEvent, ReactElement } from "react";
import type {
  UpsertWatchTargetRequest,
  WatchRunDto,
  WatchTargetDto,
} from "../types/generated/index.ts";
import {
  canStartBookmarksBackfill,
  formatWatchCountdown,
  formatWatchRunCounts,
  watchBackfillModeBadge,
  watchStopReasonBadge,
} from "../lib/watch-api.ts";
import { formatTime } from "../pages/shared.tsx";
import { Badge } from "./ui/badge";
import type { BadgeVariant } from "./ui/badge";
import { Button } from "./ui/button";
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "./ui/card";
import { Toggle } from "./ui/toggle.tsx";

export interface WatchBookmarksCardProps {
  target: WatchTargetDto | null;
  defaultIntervalMinutes: number;
  nowMs: number;
  isRunning: boolean;
  isActiveNow: boolean;
  isQueuePaused: boolean;
  busy: boolean;
  refreshingCookies: boolean;
  runs: readonly WatchRunDto[];
  runsExpanded: boolean;
  runsLoading: boolean;
  onSave: (request: UpsertWatchTargetRequest) => Promise<void>;
  onToggle: (target: WatchTargetDto, enabled: boolean) => Promise<void>;
  onTriggerNow: (target: WatchTargetDto) => Promise<void>;
  onToggleRuns: (targetId: string) => void;
  onRefreshCookies: (targetId: string, triggerNow: boolean) => Promise<void>;
  onSetBackfillMode: (
    target: WatchTargetDto,
    mode: "idle" | "active",
    triggerNow: boolean,
  ) => Promise<void>;
}

function parseTagsInput(raw: string): string[] {
  return raw
    .split(/[,，]/)
    .map((item) => item.trim())
    .filter((item, idx, arr) => item.length > 0 && arr.indexOf(item) === idx);
}

function runStatusBadge(status: string): { text: string; variant: BadgeVariant } {
  if (status === "SUCCEEDED") return { text: "成功", variant: "success" };
  if (status === "SKIPPED_QUEUE_PAUSED") return { text: "队列暂停跳过", variant: "secondary" };
  if (status === "AUTH_PAUSED") return { text: "鉴权熔断", variant: "destructive" };
  if (status === "RATE_LIMITED") return { text: "限流退避", variant: "warning" };
  return { text: "失败", variant: "destructive" };
}

export default function WatchBookmarksCard({
  target,
  defaultIntervalMinutes,
  nowMs,
  isRunning,
  isActiveNow,
  isQueuePaused,
  busy,
  refreshingCookies,
  runs,
  runsExpanded,
  runsLoading,
  onSave,
  onToggle,
  onTriggerNow,
  onToggleRuns,
  onRefreshCookies,
  onSetBackfillMode,
}: WatchBookmarksCardProps): ReactElement {
  const [editing, setEditing] = useState(false);
  const [intervalMinutes, setIntervalMinutes] = useState(
    String(target?.interval_minutes ?? defaultIntervalMinutes ?? 60),
  );
  const [mediaKind, setMediaKind] = useState(target?.media_kind ?? "all");
  const [includeWithoutMedia, setIncludeWithoutMedia] = useState(
    target ? target.include_without_media : true,
  );
  const [tagsText, setTagsText] = useState(target ? target.tags.join(", ") : "书签");
  const [localError, setLocalError] = useState("");

  const openEditor = (): void => {
    setIntervalMinutes(String(target?.interval_minutes ?? defaultIntervalMinutes ?? 60));
    setMediaKind(target?.media_kind ?? "all");
    setIncludeWithoutMedia(target ? target.include_without_media : true);
    setTagsText(target ? target.tags.join(", ") : "书签");
    setLocalError("");
    setEditing(true);
  };

  const submitBookmarks = async (event?: FormEvent<HTMLFormElement>): Promise<void> => {
    event?.preventDefault();
    const parsed = Number(intervalMinutes);
    if (!Number.isFinite(parsed) || parsed < 15 || parsed > 10080) {
      setLocalError("巡检间隔必须在 15 到 10080 分钟之间。");
      return;
    }
    setLocalError("");
    const request: UpsertWatchTargetRequest = {
      id: target?.id ?? "watch-bookmarks",
      source_type: "bookmarks",
      source_key: "bookmarks",
      username: "bookmarks",
      profile_url: "https://x.com/i/bookmarks",
      enabled: true,
      interval_minutes: Math.round(parsed),
      include_reposts: true,
      include_without_media: mediaKind === "all" && includeWithoutMedia,
      media_kind: mediaKind === "all" ? null : mediaKind,
      tags: parseTagsInput(tagsText),
      browser: null,
      profile: null,
    };
    await onSave(request);
    setEditing(false);
  };

  const isAuthPaused = target?.paused_reason === "AUTH_REQUIRED";
  const isBackfillActive = target?.backfill_mode === "active";
  const showStartBackfill = canStartBookmarksBackfill(target);
  const backfillBadge = target ? watchBackfillModeBadge(target.backfill_mode) : null;

  return (
    <Card>
      <CardHeader className="watch-list-header">
        <div>
          <CardTitle className="text-sm">X 书签定时巡检</CardTitle>
          <CardDescription className="text-xs">
            按收藏顺序增量抓取已收藏推文（不按发帖时间截断老推文）；强依赖浏览器登录态 Cookie。
          </CardDescription>
        </div>
        {!target ? (
          <Button
            type="button"
            size="sm"
            disabled={busy}
            onClick={() => void submitBookmarks()}
          >
            {busy ? "开启中…" : "一键开启 X 书签定时同步"}
          </Button>
        ) : (
          <div className="watch-target-controls">
            <Toggle
              checked={target.enabled}
              disabled={busy}
              onCheckedChange={(next) => void onToggle(target, next)}
              aria-label="切换 X 书签定时同步"
            />
            <Button
              type="button"
              size="sm"
              variant="outline"
              disabled={busy || isRunning || isQueuePaused}
              onClick={() => void onTriggerNow(target)}
            >
              {isActiveNow ? "同步中…" : "立即同步书签"}
            </Button>
            {isBackfillActive ? (
              <Button
                type="button"
                size="sm"
                variant="outline"
                disabled={busy}
                onClick={() => void onSetBackfillMode(target, "idle", false)}
              >
                停止回填
              </Button>
            ) : showStartBackfill ? (
              <Button
                type="button"
                size="sm"
                variant="outline"
                disabled={busy || isRunning || isQueuePaused}
                onClick={() => void onSetBackfillMode(target, "active", true)}
              >
                继续回填历史
              </Button>
            ) : null}
            <Button
              type="button"
              size="sm"
              variant="outline"
              onClick={() => onToggleRuns(target.id)}
            >
              {runsExpanded ? "收起历史" : "运行历史"}
            </Button>
            <Button
              type="button"
              size="sm"
              variant="outline"
              onClick={() => (editing ? setEditing(false) : openEditor())}
            >
              {editing ? "取消编辑" : "编辑"}
            </Button>
          </div>
        )}
      </CardHeader>

      <CardContent className="watch-list-content">
        {!target ? (
          <div className="watch-form-grid">
            <label className="watch-field">
              <span>默认巡检间隔（分钟，≥15）</span>
              <input
                type="number"
                min={15}
                max={10080}
                value={intervalMinutes}
                onChange={(e) => setIntervalMinutes(e.target.value)}
              />
            </label>
            <label className="watch-field">
              <span>附加标签（逗号分隔）</span>
              <input
                type="text"
                placeholder="例如：书签, 待整理"
                value={tagsText}
                onChange={(e) => setTagsText(e.target.value)}
              />
            </label>
          </div>
        ) : (
          <div className="watch-target-info">
            <div className="watch-target-title-row">
              <strong>X 书签（/i/bookmarks）</strong>
              <span className="watch-interval-pill">每 {target.interval_minutes} 分钟</span>
              {backfillBadge && <Badge variant={backfillBadge.variant}>{backfillBadge.text}</Badge>}
              {isActiveNow && <Badge variant="warning">同步中</Badge>}
              {isAuthPaused && <Badge variant="destructive">鉴权失效已熔断</Badge>}
              {target.paused_reason && !isAuthPaused && (
                <Badge variant="destructive">连续失败已熔断</Badge>
              )}
              {target.tags.map((tag) => (
                <Badge key={tag} variant="secondary">#{tag}</Badge>
              ))}
            </div>
            <div className="watch-target-meta">
              <span>上次巡检：{target.last_checked_at ? formatTime(target.last_checked_at) : "首次待同步"}</span>
              <span>下次：{target.enabled ? formatWatchCountdown(target.next_run_at, nowMs) : "已暂停"}</span>
              <span>最近新增：{target.last_new_count} 条</span>
            </div>
            {target.last_error_message && (
              <p className="watch-target-error">
                {target.last_error_code ? `${target.last_error_code}: ` : ""}
                {target.last_error_message}
              </p>
            )}
            {isAuthPaused && (
              <div className="watch-footer-buttons" style={{ marginTop: "0.5rem" }}>
                <Button
                  type="button"
                  size="sm"
                  disabled={refreshingCookies || busy}
                  onClick={() => void onRefreshCookies(target.id, true)}
                >
                  {refreshingCookies ? "正在同步 Cookie…" : "从扩展刷新 Cookie 并立即复检"}
                </Button>
                <Button
                  type="button"
                  size="sm"
                  variant="outline"
                  disabled={refreshingCookies || busy}
                  onClick={() => void onRefreshCookies(target.id, false)}
                >
                  仅刷新并恢复排程
                </Button>
              </div>
            )}
          </div>
        )}

        {localError && <p className="watch-target-error">{localError}</p>}

        {target && editing && (
          <form onSubmit={(e) => void submitBookmarks(e)} style={{ marginTop: "0.75rem" }}>
            <div className="watch-form-grid">
              <label className="watch-field">
                <span>巡检间隔（分钟，≥15）</span>
                <input
                  type="number"
                  min={15}
                  max={10080}
                  value={intervalMinutes}
                  onChange={(e) => setIntervalMinutes(e.target.value)}
                />
              </label>
              <label className="watch-field">
                <span>内容类型</span>
                <select value={mediaKind} onChange={(e) => setMediaKind(e.target.value)}>
                  <option value="all">全部推文</option>
                  <option value="media">仅媒体推文</option>
                  <option value="photo">仅图片</option>
                  <option value="video">仅视频</option>
                </select>
              </label>
              <label className="watch-field">
                <span>附加标签（逗号分隔）</span>
                <input
                  type="text"
                  value={tagsText}
                  onChange={(e) => setTagsText(e.target.value)}
                />
              </label>
              <label className="watch-inline-toggle">
                <Toggle
                  checked={mediaKind === "all" && includeWithoutMedia}
                  disabled={mediaKind !== "all"}
                  onCheckedChange={setIncludeWithoutMedia}
                  aria-label="书签包含纯文本推文"
                />
                <span>包含纯文本推文</span>
              </label>
            </div>
            <div className="watch-footer-buttons" style={{ marginTop: "0.75rem" }}>
              <Button type="submit" size="sm" disabled={busy}>
                {busy ? "保存中…" : "保存书签巡检配置"}
              </Button>
            </div>
          </form>
        )}

        {target && runsExpanded && (
          <div className="watch-runs-drawer" style={{ marginTop: "0.75rem" }}>
            {runsLoading ? (
              <p className="watch-muted-text">正在加载最近 20 条书签运行记录…</p>
            ) : runs.length === 0 ? (
              <p className="watch-muted-text">暂无书签运行记录。</p>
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
      </CardContent>
    </Card>
  );
}
