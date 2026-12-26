import { useEffect, useState } from "react";
import type { FormEvent, ReactElement } from "react";
import { invoke } from "@tauri-apps/api/core";
import { Toggle } from "../components/ui/toggle.tsx";
import { Alert, EmptyState, PageHeader, formatTime } from "./shared.tsx";
import { Badge } from "../components/ui/badge";
import type { BadgeVariant } from "../components/ui/badge";
import { Button } from "../components/ui/button";
import { Card, CardContent, CardDescription, CardFooter, CardHeader, CardTitle } from "../components/ui/card";
import { DatePicker } from "../components/ui/date-picker.tsx";
import Icon from "../components/icon.tsx";
import WatchPanel from "../components/watch-panel.tsx";
import type { KnownBatchAccount } from "../types/generated/index.ts";
import type { OutputSettings } from "./settings-page.tsx";

export interface AccountBatchCounts {
  total: number;
  pending: number;
  submitted: number;
  done: number;
  skipped: number;
  failed: number;
  cancelled: number;
}

export interface AccountBatchSummary {
  id: string;
  username: string;
  profile_url: string;
  state: string;
  discovery_state: string;
  filters_json?: string | null;
  counts: AccountBatchCounts;
  created_at: string;
  updated_at: string;
  last_error_code?: string | null;
  last_error_message?: string | null;
}

export interface AccountBatchCandidate {
  tweet_id: string;
  tweet_type: string;
  media_count: number;
  state: string;
  job_id?: string | null;
  error_code?: string | null;
  error_message?: string | null;
  skip_reason?: string | null;
}

export interface BatchPrefill {
  username?: string | null;
  profile_url?: string | null;
  since?: string | null;
  limit?: number | null;
  include_reposts?: boolean;
  media_kind?: string | null;
}

export interface BatchCreateFilters {
  include_reposts: boolean;
  include_without_media: boolean;
  since: string | null;
  until: string | null;
  limit: number | null;
  media_kind?: string | null;
}

export interface BatchCreatePayload {
  username: string;
  profile_url: string;
  browser: string | null;
  profile?: string | null;
  metadata_output?: OutputSettings | null;
  include_reposts?: boolean;
  include_without_media?: boolean;
  media_kind?: string | null;
  since?: string | null;
  until?: string | null;
  limit?: number | null;
  filters?: BatchCreateFilters;
}

export type BatchControlCommand =
  | "pause_account_batch"
  | "resume_account_batch"
  | "retry_account_batch"
  | "cancel_account_batch";

export interface BatchesPageProps {
  batches: readonly AccountBatchSummary[];
  loading: boolean;
  busy: boolean;
  error?: string;
  platform?: string;
  outputSettings?: OutputSettings | null;
  pendingPrefill?: BatchPrefill | null;
  onClearPrefill?: () => void;
  onRefresh: () => void;
  onCreate: (payload: BatchCreatePayload) => void;
  onControl: (batchId: string, command: BatchControlCommand) => void;
  onOpenSettings?: () => void;
}

const EMPTY_FILTERS: BatchCreateFilters = {
  include_reposts: false,
  include_without_media: false,
  since: null,
  until: null,
  limit: null,
};

const CANDIDATE_FILTERS: ReadonlyArray<{ key: string; label: string }> = [
  { key: "ALL", label: "全部" },
  { key: "PENDING", label: "待处理" },
  { key: "SUBMITTED", label: "已提交" },
  { key: "DONE", label: "已完成" },
  { key: "SKIPPED", label: "已跳过" },
  { key: "FAILED", label: "失败" },
];

function stateVariant(state: string): BadgeVariant {
  return state === "COMPLETED" || state === "DONE"
    ? "success"
    : state === "FAILED"
      ? "destructive"
      : state === "ACTIVE" || state === "PAUSED" || state === "SUBMITTED"
        ? "warning"
        : "secondary";
}

function batchStateLabel(state: string): string {
  const labels: Record<string, string> = {
    ACTIVE: "进行中",
    PAUSED: "已暂停",
    COMPLETED: "已完成",
    CANCELLED: "已取消",
    FAILED: "失败",
  };
  return labels[state] || state;
}

function discoveryStateLabel(state: string): string {
  const labels: Record<string, string> = {
    PENDING: "等待发现",
    RUNNING: "发现进行中",
    PAUSED: "发现已暂停",
    COMPLETED: "发现已完成",
    FAILED: "发现失败",
  };
  return labels[state] || state;
}

function candidateStateLabel(state: string): string {
  const labels: Record<string, string> = {
    PENDING: "待处理",
    SUBMITTED: "已提交",
    DONE: "已完成",
    SKIPPED: "已跳过",
    FAILED: "失败",
  };
  return labels[state] || state;
}

function batchCompletionPercent(batch: AccountBatchSummary | null): number | null {
  if (!batch || batch.discovery_state !== "COMPLETED" || batch.counts.total <= 0) return null;
  const settled = batch.counts.done + batch.counts.skipped + batch.counts.failed + batch.counts.cancelled;
  return Math.min(100, Math.round((settled / batch.counts.total) * 100));
}

export function defaultBrowserCookie(platform?: string | null): string {
  if (typeof platform === "string" && platform) {
    return platform.toLowerCase() === "windows" ? "edge" : "";
  }
  if (typeof navigator !== "undefined" && /win/i.test(navigator.platform || navigator.userAgent || "")) {
    return "edge";
  }
  return "";
}

export function countFailedBatches(batches?: readonly AccountBatchSummary[] | null): number {
  return (batches || []).filter(
    (batch) => batch.state === "FAILED" || (batch.counts?.failed ?? 0) > 0,
  ).length;
}

export function formatBatchError(code?: string | null, message?: string | null): string {
  const text = String(message ?? "").trim();
  if (!code) return text;
  const prefix = `${code}:`;
  if (text.startsWith(prefix)) {
    return `${code}: ${text.slice(prefix.length).trimStart()}`;
  }
  return text ? `${code}: ${text}` : code;
}

export function formatBatchDateRange(filtersJson?: string | null): string {
  if (!filtersJson) return "";
  try {
    const parsed = JSON.parse(filtersJson) as { since?: string; until?: string } | null;
    const since = parsed?.since || "";
    const until = parsed?.until || "";
    if (since && until) return `${since} ~ ${until}`;
    if (since) return `${since} 起`;
    if (until) return `截至 ${until}`;
  } catch {
    // Ignore malformed filters JSON.
  }
  return "";
}

export default function BatchesPage({
  batches,
  loading,
  busy,
  error,
  platform,
  outputSettings,
  pendingPrefill,
  onClearPrefill,
  onRefresh,
  onCreate,
  onControl,
  onOpenSettings,
}: BatchesPageProps): ReactElement {
  const [username, setUsername] = useState("");
  const [profileUrl, setProfileUrl] = useState("");
  const [since, setSince] = useState("");
  const [until, setUntil] = useState("");
  const [limit, setLimit] = useState("");
  const [mediaKind, setMediaKind] = useState("all");
  const [includeReposts, setIncludeReposts] = useState(false);
  const [includeWithoutMedia, setIncludeWithoutMedia] = useState(false);
  const [browserCookie, setBrowserCookie] = useState<string>(() => defaultBrowserCookie(platform));
  const [selectedBatchId, setSelectedBatchId] = useState("");
  const [candidateFilter, setCandidateFilter] = useState("ALL");
  const [candidates, setCandidates] = useState<AccountBatchCandidate[]>([]);
  const [candidatesLoading, setCandidatesLoading] = useState(false);
  const [candidatesError, setCandidatesError] = useState("");
  const [showLogPanel, setShowLogPanel] = useState(false);

  const [prefillDismissed, setPrefillDismissed] = useState(false);
  const [activeTab, setActiveTab] = useState<"manual" | "watch">("manual");
  const [lastArchivedAt, setLastArchivedAt] = useState<string | null>(null);
  const [knownAccounts, setKnownAccounts] = useState<KnownBatchAccount[]>([]);
  const [selectedAccounts, setSelectedAccounts] = useState<string[]>([]);
  const [watchlistQueue, setWatchlistQueue] = useState<KnownBatchAccount[]>([]);
  const [watchlistActive, setWatchlistActive] = useState(false);

  useEffect(() => {
    invoke<KnownBatchAccount[]>("list_known_batch_accounts", { limit: 30 })
      .then((list) => setKnownAccounts(Array.isArray(list) ? list : []))
      .catch(() => setKnownAccounts([]));
  }, [batches.length]);

  useEffect(() => {
    if (!watchlistActive || watchlistQueue.length === 0) return;
    const hasRunning = batches.some((b) => b.state === "ACTIVE");
    if (hasRunning || busy) return;
    const [nextAccount, ...rest] = watchlistQueue;
    setWatchlistQueue(rest);
    if (rest.length === 0) setWatchlistActive(false);
    const sinceDate = nextAccount.last_archived_at
      ? String(nextAccount.last_archived_at).slice(0, 10)
      : null;
    onCreate({
      username: nextAccount.username,
      profile_url: nextAccount.profile_url,
      browser: browserCookie || null,
      include_reposts: includeReposts,
      include_without_media: mediaKind === "all" && includeWithoutMedia,
      media_kind: mediaKind === "all" ? null : mediaKind,
      since: sinceDate,
      until: null,
      limit: null,
    });
  }, [watchlistActive, watchlistQueue, batches, busy]);

  useEffect(() => {
    const normalized = username.trim().replace(/^@/, "");
    if (!normalized) {
      setLastArchivedAt(null);
      return;
    }
    let cancelled = false;
    const timer = setTimeout(() => {
      invoke<string | null>("get_account_last_archived_at", { username: normalized })
        .then((value) => {
          if (!cancelled) setLastArchivedAt(typeof value === "string" && value ? value : null);
        })
        .catch(() => {
          if (!cancelled) setLastArchivedAt(null);
        });
    }, 250);
    return () => {
      cancelled = true;
      clearTimeout(timer);
    };
  }, [username]);

  const applySinceDaysAgo = (days: number): void => {
    if (!days) {
      setSince("");
      setUntil("");
      return;
    }
    const target = new Date();
    target.setUTCDate(target.getUTCDate() - days);
    setSince(target.toISOString().slice(0, 10));
    setUntil("");
  };

  useEffect(() => {
    if (!pendingPrefill?.username) return;
    setPrefillDismissed(false);
    setUsername(pendingPrefill.username);
    setProfileUrl(pendingPrefill.profile_url || `https://x.com/${pendingPrefill.username}`);
    if (typeof pendingPrefill.since === "string") setSince(pendingPrefill.since);
    if (
      typeof pendingPrefill.limit === "number" &&
      Number.isFinite(pendingPrefill.limit) &&
      pendingPrefill.limit > 0
    ) {
      setLimit(String(pendingPrefill.limit));
    }
    if (typeof pendingPrefill.include_reposts === "boolean") {
      setIncludeReposts(pendingPrefill.include_reposts);
    }
    if (
      pendingPrefill.media_kind === "media" ||
      pendingPrefill.media_kind === "photo" ||
      pendingPrefill.media_kind === "video"
    ) {
      setMediaKind(pendingPrefill.media_kind);
      setIncludeWithoutMedia(false);
    }
  }, [pendingPrefill]);

  useEffect(() => {
    if (batches.length === 0) {
      setSelectedBatchId("");
      return;
    }
    if (!selectedBatchId || !batches.some((batch) => batch.id === selectedBatchId)) {
      const preferred = batches.find((batch) => batch.state === "ACTIVE") || batches[0];
      setSelectedBatchId(preferred.id);
    }
  }, [batches, selectedBatchId]);

  const selectedBatch = batches.find((batch) => batch.id === selectedBatchId) || null;

  useEffect(() => {
    if (!selectedBatch?.id) {
      setCandidates([]);
      setCandidatesError("");
      return;
    }
    let cancelled = false;
    setCandidatesLoading(true);
    setCandidatesError("");
    invoke<AccountBatchCandidate[]>("list_account_batch_candidates", {
      batchId: selectedBatch.id,
      candidateState: candidateFilter === "ALL" ? null : candidateFilter,
      limit: 100,
    })
      .then((rows) => {
        if (!cancelled) setCandidates(Array.isArray(rows) ? rows : []);
      })
      .catch((reason: unknown) => {
        if (!cancelled) setCandidatesError(`候选队列加载失败：${String(reason)}`);
      })
      .finally(() => {
        if (!cancelled) setCandidatesLoading(false);
      });
    return () => {
      cancelled = true;
    };
  }, [
    selectedBatch?.id,
    selectedBatch?.updated_at,
    selectedBatch?.counts?.total,
    selectedBatch?.counts?.done,
    selectedBatch?.counts?.failed,
    candidateFilter,
  ]);

  const handleUsernameChange = (nextValue: string): void => {
    const previousNormalized = username.trim().replace(/^@/, "");
    const nextNormalized = nextValue.trim().replace(/^@/, "");
    const defaultUrlFor = (handle: string): string => {
      if (!handle) return "";
      const lower = handle.toLowerCase();
      if (lower === "bookmarks") return "https://x.com/i/bookmarks";
      if (lower === "likes") return "https://x.com/i/likes";
      return `https://x.com/${handle}`;
    };
    setUsername(nextValue);
    if (!profileUrl.trim() || profileUrl.trim() === defaultUrlFor(previousNormalized)) {
      setProfileUrl(defaultUrlFor(nextNormalized));
    }
  };

  const submit = (event: FormEvent<HTMLFormElement>): void => {
    event.preventDefault();
    const normalized = username.trim().replace(/^@/, "");
    if (!normalized || !profileUrl.trim()) return;
    onClearPrefill?.();
    onCreate({
      username: normalized,
      profile_url: profileUrl.trim(),
      browser: browserCookie || null,
      profile: null,
      metadata_output: outputSettings,
      filters: {
        ...EMPTY_FILTERS,
        include_reposts: includeReposts,
        include_without_media: mediaKind === "all" && includeWithoutMedia,
        since: since || null,
        until: until || null,
        limit: limit ? Number(limit) : null,
        media_kind:
          mediaKind === "media" || mediaKind === "photo" || mediaKind === "video"
            ? mediaKind
            : null,
      },
    });
  };

  const completionPercent = batchCompletionPercent(selectedBatch);
  const completedBatchCount = batches.filter((batch) => batch.state === "COMPLETED").length;
  const failedBatchCount = countFailedBatches(batches);
  void completionPercent;

  return (
    <>
      <PageHeader
        eyebrow="XARCHIVE / ACCOUNT BATCH"
        title="账号归档"
        description="从浏览器扩展一键带入或手动配置 X 账号批量抓取，支持发现进度追踪、筛选控制与候选队列明细。"
        action={
          <div className="batches-header-actions">
            <div className="batches-subtabs" role="tablist" aria-label="账号归档模式">
              <button
                type="button"
                role="tab"
                aria-selected={activeTab === "manual"}
                className={`batches-subtab-btn ${activeTab === "manual" ? "is-active" : ""}`}
                onClick={() => setActiveTab("manual")}
              >
                手动批量归档
              </button>
              <button
                type="button"
                role="tab"
                aria-selected={activeTab === "watch"}
                className={`batches-subtab-btn ${activeTab === "watch" ? "is-active" : ""}`}
                onClick={() => setActiveTab("watch")}
              >
                定时巡检
              </button>
            </div>
            {activeTab === "manual" && (
              <Button variant="outline" size="sm" onClick={onRefresh}>
                <Icon name="refresh" size={14} />
                刷新
              </Button>
            )}
          </div>
        }
      />
      {activeTab === "watch" ? (
        <WatchPanel knownAccounts={knownAccounts} onOpenSettings={onOpenSettings} />
      ) : (
        <>
      {error && (
        <Alert
          message={
            error.includes("download directory setup is required")
              ? "请先前往「工作台」完成首次下载目录设置，然后再创建账号批量归档。"
              : error
          }
        />
      )}
      {knownAccounts.length > 0 && (
        <Card>
          <CardHeader className="pb-2">
            <div className="flex items-center justify-between gap-2">
              <div>
                <CardTitle className="text-sm">历史账号一键增量巡检</CardTitle>
                <CardDescription className="text-xs">
                  勾选历史归档账号，按各自上次归档时间串行排队发起增量抓取（避免并发触发 X 软限流）。
                </CardDescription>
              </div>
              <Button
                type="button"
                size="sm"
                variant="outline"
                disabled={selectedAccounts.length === 0 || watchlistActive}
                onClick={() => {
                  const chosen = knownAccounts.filter((acc) => selectedAccounts.includes(acc.username));
                  if (chosen.length === 0) return;
                  setWatchlistQueue(chosen);
                  setWatchlistActive(true);
                }}
              >
                {watchlistActive
                  ? `巡检排队中（剩余 ${watchlistQueue.length}）`
                  : `串行增量巡检已选 (${selectedAccounts.length})`}
              </Button>
            </div>
          </CardHeader>
          <CardContent className="flex flex-wrap gap-2 pt-0">
            {knownAccounts.map((acc) => {
              const checked = selectedAccounts.includes(acc.username);
              return (
                <button
                  key={acc.username}
                  type="button"
                  onClick={() =>
                    setSelectedAccounts((prev) =>
                      prev.includes(acc.username)
                        ? prev.filter((item) => item !== acc.username)
                        : [...prev, acc.username],
                    )
                  }
                  className={`rounded-md border px-2.5 py-1 text-xs transition ${
                    checked ? "border-foreground bg-foreground text-background" : "border-border bg-background"
                  }`}
                >
                  @{acc.username}
                  {acc.last_archived_at ? ` · ${String(acc.last_archived_at).slice(0, 10)}` : ""}
                </button>
              );
            })}
          </CardContent>
        </Card>
      )}

      {pendingPrefill?.username && !prefillDismissed && (
        <div className="batch-import-notice" role="status">
          <div className="batch-import-notice-main">
            <Icon name="check" size={16} />
            <span>
              已从浏览器扩展带入 <code className="mono-inline">@{pendingPrefill.username}</code>，确认筛选条件后即可创建并开始抓取。
            </span>
          </div>
          <Button type="button" variant="ghost" size="sm" aria-label="关闭扩展带入提示" onClick={() => setPrefillDismissed(true)}>
            ×
          </Button>
        </div>
      )}

      {/* 1. 抓取配置与筛选面板 */}
      <Card className="batch-create-panel">
        <CardHeader>
          <CardTitle>抓取配置与筛选</CardTitle>
          <CardDescription>默认只处理本人发布的含媒体 Tweet；发现阶段未结束前不显示百分比。已归档 Tweet 将自动复用历史记录避免重复下载。</CardDescription>
        </CardHeader>
        <form onSubmit={submit}>
          <CardContent>
            <div className="batch-form">
              <div className="settings-field batch-field-username">
                <label htmlFor="batch-username">用户名</label>
                <input id="batch-username" value={username} onChange={(event) => handleUsernameChange(event.target.value)} placeholder="@username" required />
              </div>
              <div className="settings-field batch-field-url">
                <label htmlFor="batch-profile-url">X 主页地址</label>
                <input id="batch-profile-url" value={profileUrl} onChange={(event) => setProfileUrl(event.target.value)} placeholder="https://x.com/username" required />
              </div>
              <div className="settings-field batch-field-browser">
                <label htmlFor="batch-browser">Cookie</label>
                <select id="batch-browser" value={browserCookie} onChange={(event) => setBrowserCookie(event.target.value)}>
                  <option value="edge">Microsoft Edge</option>
                  <option value="chrome">Google Chrome</option>
                  <option value="firefox">Mozilla Firefox</option>
                  <option value="">不使用</option>
                </select>
              </div>
              <div className="settings-field batch-field-date">
                <label htmlFor="batch-since">开始日期</label>
                <DatePicker id="batch-since" value={since} max={until || undefined} onChange={setSince} />
              </div>
              <div className="settings-field batch-field-date">
                <label htmlFor="batch-until">结束日期</label>
                <DatePicker id="batch-until" value={until} min={since || undefined} onChange={setUntil} />
              </div>
              <div className="settings-field batch-field-limit">
                <label htmlFor="batch-limit">数量上限</label>
                <input id="batch-limit" className="tabular-input" type="number" min="1" max="100000" value={limit} onChange={(event) => setLimit(event.target.value)} placeholder="不限" />
              </div>
            </div>
            <div className="batch-preset-row">
              <span className="batch-preset-label">快捷增量范围：</span>
              <div className="batch-preset-group" role="group" aria-label="快捷增量范围">
                {lastArchivedAt && (
                  <button
                    type="button"
                    className={`batch-preset-btn${since === lastArchivedAt.slice(0, 10) && !until ? " is-active" : ""}`}
                    onClick={() => {
                      setSince(lastArchivedAt.slice(0, 10));
                      setUntil("");
                    }}
                  >
                    从上次归档至今 ({lastArchivedAt.slice(0, 10)})
                  </button>
                )}
                {[
                  { days: 1, label: "近 1 天" },
                  { days: 7, label: "近 7 天" },
                  { days: 30, label: "近 30 天" },
                  { days: 0, label: "不限时间" },
                ].map(({ days, label }) => {
                  const expectedSince = days === 0
                    ? ""
                    : new Date(Date.now() - days * 86400_000).toISOString().slice(0, 10);
                  const active = !until && since === expectedSince;
                  return (
                    <button
                      key={days}
                      type="button"
                      className={`batch-preset-btn${active ? " is-active" : ""}`}
                      aria-pressed={active}
                      onClick={() => applySinceDaysAgo(days)}
                    >
                      {label}
                    </button>
                  );
                })}
              </div>
            </div>
          </CardContent>
          <CardFooter className="batch-form-footer">
            <div className="batch-form-toggles">
              <label className="batch-media-filter">
                <span>媒体类型</span>
                <select
                  className="batch-media-select"
                  value={mediaKind}
                  onChange={(event) => {
                    const nextKind = event.target.value;
                    setMediaKind(nextKind);
                    if (nextKind !== "all") setIncludeWithoutMedia(false);
                  }}
                >
                  <option value="all">全部（含纯文字）</option>
                  <option value="media">仅媒体（图片+视频）</option>
                  <option value="photo">仅图片</option>
                  <option value="video">仅视频</option>
                </select>
              </label>
              <Toggle checked={includeReposts} onCheckedChange={setIncludeReposts}>包含转帖</Toggle>
              <Toggle
                checked={mediaKind === "all" && includeWithoutMedia}
                disabled={mediaKind !== "all"}
                onCheckedChange={setIncludeWithoutMedia}
              >
                包含无媒体 Tweet
              </Toggle>
            </div>
            <Button size="sm" disabled={busy}>{busy ? "创建中…" : "创建并开始发现"}</Button>
          </CardFooter>
        </form>
      </Card>

      {/* 2. 进度与控制中枢 */}
      <Card className="batch-summary-card">
        <section className="batch-summary">
          <div className={`batch-kpi-cell${batches.length === 0 ? " metric-zero" : ""}`}>
            <span className="batch-kpi-label">批次数</span>
            <strong>{loading ? "…" : batches.length}</strong>
            <small>当前账号归档批次</small>
          </div>
          <div className={`batch-kpi-cell${batches.filter((batch) => batch.state === "ACTIVE").length > 0 ? " metric-amber" : " metric-zero"}`}>
            <span className="batch-kpi-label"><i className="kpi-dot" aria-hidden="true" />进行中</span>
            <strong>{batches.filter((batch) => batch.state === "ACTIVE").length}</strong>
            <small>发现或派发中</small>
          </div>
          <div className={`batch-kpi-cell${completedBatchCount > 0 ? " metric-green" : " metric-zero"}`}>
            <span className="batch-kpi-label"><i className="kpi-dot" aria-hidden="true" />已完成</span>
            <strong>{completedBatchCount}</strong>
            <small>所有候选已终结</small>
          </div>
          <div className={`batch-kpi-cell${failedBatchCount > 0 ? " metric-red" : " metric-zero"}`}>
            <span className="batch-kpi-label"><i className="kpi-dot" aria-hidden="true" />失败</span>
            <strong>{failedBatchCount}</strong>
            <small>批次失败或含失败候选</small>
          </div>
        </section>
      </Card>

      <section className="batch-list">
        {loading ? (
          <Card><CardContent>正在加载批次…</CardContent></Card>
        ) : batches.length === 0 ? (
          <Card className="batch-empty-panel">
            <CardContent>
              <EmptyState icon="archive" title="还没有账号归档批次" detail="创建批次并开始发现后，候选 Tweet 会显示在这里。" />
            </CardContent>
          </Card>
        ) : (
          batches.map((batch) => {
            const isSelected = batch.id === selectedBatch?.id;
            const percent = batchCompletionPercent(batch);
            const dateRange = formatBatchDateRange(batch.filters_json);
            const isEmptyCompleted = batch.state === "COMPLETED" && batch.discovery_state === "COMPLETED" && batch.counts.total === 0;
            const isTerminalNoFailure = ["COMPLETED", "CANCELLED"].includes(batch.state) && batch.counts.failed === 0 && batch.discovery_state !== "FAILED";
            const badgeVariant = isEmptyCompleted ? "secondary" : stateVariant(batch.state);
            const badgeText = isEmptyCompleted ? "无匹配" : batchStateLabel(batch.state);
            return (
              <Card className={`batch-row${isSelected ? " batch-row-selected" : ""}`} key={batch.id}>
                <CardContent>
                  <div className="batch-row-deployment">
                    <div className="batch-row-identity">
                      <div className="batch-row-title-line">
                        <strong>
                          {batch.username === "bookmarks"
                            ? "书签 (@bookmarks)"
                            : batch.username === "likes"
                              ? "喜欢 (@likes)"
                              : `@${batch.username}`}
                        </strong>
                        {dateRange && <span className="batch-date-range">{dateRange}</span>}
                        <span className="batch-time-rel">{formatTime(batch.created_at)}</span>
                      </div>
                      <span className="batch-profile-url">{batch.profile_url}</span>
                      <small className="batch-id-meta">{batch.id}</small>
                    </div>
                    <div className="batch-counts">
                      <span>候选<strong className={batch.counts.total === 0 ? "batch-count-zero" : ""}>{batch.counts.total}</strong></span>
                      <span>待处理<strong className={batch.counts.pending === 0 ? "batch-count-zero" : ""}>{batch.counts.pending}</strong></span>
                      <span>已提交<strong className={batch.counts.submitted === 0 ? "batch-count-zero" : ""}>{batch.counts.submitted}</strong></span>
                      <span>完成<strong className={batch.counts.done === 0 ? "batch-count-zero" : ""}>{batch.counts.done}</strong></span>
                      <span>跳过<strong className={batch.counts.skipped === 0 ? "batch-count-zero" : ""}>{batch.counts.skipped}</strong></span>
                      <span>失败<strong className={batch.counts.failed === 0 ? "batch-count-zero" : ""}>{batch.counts.failed}</strong></span>
                    </div>
                    <div className="batch-row-right">
                      <Badge variant={badgeVariant}>
                        <i className={`status-pulse${batch.state === "ACTIVE" ? " status-pulse-live" : ""}`} />
                        {badgeText}
                      </Badge>
                    </div>
                  </div>
                  {isEmptyCompleted ? null : batch.discovery_state === "FAILED" ? (
                    <div className="batch-progress-caption batch-progress-caption-failed">
                      <span>
                        {batch.counts.total === 0
                          ? "未发现可用候选"
                          : `已发现 ${batch.counts.total} 条候选`}
                      </span>
                    </div>
                  ) : (
                    <>
                      <div className="batch-progress-track" aria-label="批次总进度">
                        <div
                          className={`batch-progress-fill${percent === null && batch.state === "ACTIVE" ? " batch-progress-indeterminate" : ""}`}
                          style={{ width: percent === null ? (batch.state === "ACTIVE" ? "42%" : "0%") : `${percent}%` }}
                        />
                      </div>
                      <div className="batch-progress-caption">
                        <span>
                          {percent === null
                            ? `已发现 ${batch.counts.total} 条候选`
                            : `总进度 ${percent}%（已完成 ${batch.counts.done} / ${batch.counts.total}）`}
                        </span>
                      </div>
                    </>
                  )}
                  {batch.last_error_message && (
                    <p
                      className="batch-error"
                      title={formatBatchError(batch.last_error_code, batch.last_error_message)}
                    >
                      {formatBatchError(batch.last_error_code, batch.last_error_message)}
                    </p>
                  )}
                  <div className="button-row batch-card-actions">
                    <Button
                      size="sm"
                      variant={isSelected ? "default" : "outline"}
                      className={isSelected ? "batch-queue-selected-btn" : ""}
                      aria-pressed={isSelected}
                      onClick={() => setSelectedBatchId(batch.id)}
                    >
                      {isSelected ? "当前队列" : "查看队列"}
                    </Button>
                    {!isTerminalNoFailure && (
                      <>
                        {["ACTIVE", "PAUSED"].includes(batch.state) && (
                          <Button
                            size="sm"
                            variant="ghost"
                            disabled={busy}
                            onClick={() => onControl(batch.id, batch.state === "ACTIVE" ? "pause_account_batch" : "resume_account_batch")}
                          >
                            {batch.state === "ACTIVE" ? "暂停" : "继续"}
                          </Button>
                        )}
                        <div className="batch-actions-right">
                          {(batch.counts.failed > 0 || batch.discovery_state === "FAILED") && (
                            <Button
                              size="sm"
                              variant="outline"
                              disabled={busy || !["PAUSED", "FAILED"].includes(batch.state)}
                              onClick={() => onControl(batch.id, "retry_account_batch")}
                            >
                              重试失败
                            </Button>
                          )}
                          {batch.state !== "CANCELLED" && batch.state !== "COMPLETED" && (
                            <Button
                              size="sm"
                              variant="destructive"
                              disabled={busy}
                              onClick={() => onControl(batch.id, "cancel_account_batch")}
                            >
                              取消
                            </Button>
                          )}
                        </div>
                      </>
                    )}
                  </div>
                </CardContent>
              </Card>
            );
          })
        )}
      </section>

      {/* 3. 实时任务队列与可折叠日志明细 */}
      {selectedBatch && (
        <Card className="batch-queue-panel">
          <CardHeader>
            <div className="batch-queue-header">
              <div>
                <CardTitle>
                  任务队列明细 ·{" "}
                  {selectedBatch.username === "bookmarks"
                    ? "书签 (@bookmarks)"
                    : selectedBatch.username === "likes"
                      ? "喜欢 (@likes)"
                      : `@${selectedBatch.username}`}
                </CardTitle>
                <CardDescription>按状态筛选当前批次已发现的候选 Tweet，支持追踪关联任务与失败原因。</CardDescription>
              </div>
              <Button size="sm" variant="outline" onClick={() => setShowLogPanel((current) => !current)}>
                {showLogPanel ? "收起批次日志" : "展开批次日志"}
              </Button>
            </div>
          </CardHeader>
          <CardContent>
            {showLogPanel && (
              <div className="batch-log-panel">
                <div>批次 ID：{selectedBatch.id}</div>
                <div>状态：{batchStateLabel(selectedBatch.state)} · {discoveryStateLabel(selectedBatch.discovery_state)}</div>
                <div>创建时间：{selectedBatch.created_at} · 最近更新：{selectedBatch.updated_at}</div>
                {selectedBatch.last_error_message && (
                  <div className="batch-error">最近错误：{formatBatchError(selectedBatch.last_error_code, selectedBatch.last_error_message)}</div>
                )}
              </div>
            )}
            <div className="batch-filter-tabs" role="tablist" aria-label="候选状态过滤">
              {CANDIDATE_FILTERS.map((item) => (
                <button
                  key={item.key}
                  type="button"
                  role="tab"
                  aria-selected={candidateFilter === item.key}
                  className={`batch-filter-tab${candidateFilter === item.key ? " batch-filter-tab-active" : ""}`}
                  onClick={() => setCandidateFilter(item.key)}
                >
                  {item.label}
                </button>
              ))}
            </div>
            {candidatesError && <Alert message={candidatesError} />}
            {candidatesLoading ? (
              <div className="batch-empty-inline">正在加载候选队列…</div>
            ) : candidates.length === 0 ? (
              <div className="batch-empty-inline">当前筛选条件下暂无候选记录。</div>
            ) : (
              <div className="batch-candidate-list">
                {candidates.map((candidate) => (
                  <div className="batch-candidate-row" key={candidate.tweet_id}>
                    <div className="batch-candidate-meta">
                      <strong>#{candidate.tweet_id}</strong>
                      <span>{candidate.tweet_type} · 媒体 {candidate.media_count}</span>
                      {candidate.job_id && <small>{candidate.job_id}</small>}
                      {(candidate.error_message || candidate.skip_reason) && (
                        <small className="batch-candidate-reason">
                          {candidate.error_code ? `${candidate.error_code}: ` : ""}
                          {candidate.error_message || candidate.skip_reason}
                        </small>
                      )}
                    </div>
                    <Badge variant={stateVariant(candidate.state)}>{candidateStateLabel(candidate.state)}</Badge>
                  </div>
                ))}
              </div>
            )}
          </CardContent>
        </Card>
      )}
        </>
      )}
    </>
  );
}
