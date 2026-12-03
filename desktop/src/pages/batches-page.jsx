import { Toggle } from "../components/ui/toggle.jsx";
import { useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { Alert, EmptyState, MetricCard, PageHeader } from "./shared.jsx";
import { Badge } from "../components/ui/badge";
import { Button } from "../components/ui/button";
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "../components/ui/card";
import { DatePicker } from "../components/ui/date-picker.jsx";
import Icon from "../components/icon.jsx";

const EMPTY_FILTERS = { include_reposts: false, include_without_media: false, since: null, until: null, limit: null };
const CANDIDATE_FILTERS = [
  { key: "ALL", label: "全部" },
  { key: "PENDING", label: "待处理" },
  { key: "SUBMITTED", label: "已提交" },
  { key: "DONE", label: "已完成" },
  { key: "SKIPPED", label: "已跳过" },
  { key: "FAILED", label: "失败" },
];

function stateVariant(state) {
  return state === "COMPLETED" || state === "DONE"
    ? "success"
    : state === "FAILED"
      ? "destructive"
      : state === "ACTIVE" || state === "PAUSED" || state === "SUBMITTED"
        ? "warning"
        : "secondary";
}

function batchStateLabel(state) {
  return {
    ACTIVE: "进行中",
    PAUSED: "已暂停",
    COMPLETED: "已完成",
    CANCELLED: "已取消",
    FAILED: "失败",
  }[state] || state;
}

function discoveryStateLabel(state) {
  return {
    PENDING: "等待发现",
    RUNNING: "发现进行中",
    PAUSED: "发现已暂停",
    COMPLETED: "发现已完成",
    FAILED: "发现失败",
  }[state] || state;
}

function candidateStateLabel(state) {
  return {
    PENDING: "待处理",
    SUBMITTED: "已提交",
    DONE: "已完成",
    SKIPPED: "已跳过",
    FAILED: "失败",
  }[state] || state;
}

function batchCompletionPercent(batch) {
  if (!batch || batch.discovery_state !== "COMPLETED" || batch.counts.total <= 0) return null;
  const settled = batch.counts.done + batch.counts.skipped + batch.counts.failed + batch.counts.cancelled;
  return Math.min(100, Math.round((settled / batch.counts.total) * 100));
}

export function defaultBrowserCookie(platform) {
  if (typeof platform === "string" && platform) {
    return platform.toLowerCase() === "windows" ? "edge" : "";
  }
  if (typeof navigator !== "undefined" && /win/i.test(navigator.platform || navigator.userAgent || "")) {
    return "edge";
  }
  return "";
}

export function countFailedBatches(batches) {
  return (batches || []).filter(
    (batch) => batch.state === "FAILED" || (batch.counts?.failed ?? 0) > 0,
  ).length;
}

export function formatBatchError(code, message) {
  const text = String(message ?? "").trim();
  if (!code) return text;
  const prefix = `${code}:`;
  if (text.startsWith(prefix)) {
    return `${code}: ${text.slice(prefix.length).trimStart()}`;
  }
  return text ? `${code}: ${text}` : code;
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
}) {
  const [username, setUsername] = useState("");
  const [profileUrl, setProfileUrl] = useState("");
  const [since, setSince] = useState("");
  const [until, setUntil] = useState("");
  const [limit, setLimit] = useState("");
  const [includeReposts, setIncludeReposts] = useState(false);
  const [includeWithoutMedia, setIncludeWithoutMedia] = useState(false);
  const [browserCookie, setBrowserCookie] = useState(() => defaultBrowserCookie(platform));
  const [selectedBatchId, setSelectedBatchId] = useState("");
  const [candidateFilter, setCandidateFilter] = useState("ALL");
  const [candidates, setCandidates] = useState([]);
  const [candidatesLoading, setCandidatesLoading] = useState(false);
  const [candidatesError, setCandidatesError] = useState("");
  const [showLogPanel, setShowLogPanel] = useState(false);

  useEffect(() => {
    if (!pendingPrefill?.username) return;
    setUsername(pendingPrefill.username);
    setProfileUrl(pendingPrefill.profile_url || `https://x.com/${pendingPrefill.username}`);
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
    invoke("list_account_batch_candidates", {
      batchId: selectedBatch.id,
      candidateState: candidateFilter === "ALL" ? null : candidateFilter,
      limit: 100,
    })
      .then((rows) => {
        if (!cancelled) setCandidates(Array.isArray(rows) ? rows : []);
      })
      .catch((reason) => {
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

  const handleUsernameChange = (nextValue) => {
    const previousNormalized = username.trim().replace(/^@/, "");
    const nextNormalized = nextValue.trim().replace(/^@/, "");
    setUsername(nextValue);
    if (!profileUrl.trim() || profileUrl.trim() === `https://x.com/${previousNormalized}`) {
      setProfileUrl(nextNormalized ? `https://x.com/${nextNormalized}` : "");
    }
  };

  const submit = (event) => {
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
        include_without_media: includeWithoutMedia,
        since: since || null,
        until: until || null,
        limit: limit ? Number(limit) : null,
      },
    });
  };

  const completionPercent = batchCompletionPercent(selectedBatch);
  const completedBatchCount = batches.filter((batch) => batch.state === "COMPLETED").length;
  const failedBatchCount = countFailedBatches(batches);

  return (
    <>
      <PageHeader
        eyebrow="XARCHIVE / ACCOUNT BATCH"
        title="账号归档"
        description="从浏览器扩展一键带入或手动配置 X 账号批量抓取，支持发现进度追踪、筛选控制与候选队列明细。"
        action={
          <Button variant="outline" size="sm" onClick={onRefresh}>
            <Icon name="refresh" size={14} />
            刷新
          </Button>
        }
      />
      {error && <Alert message={error} />}
      {pendingPrefill?.username && (
        <div className="batch-import-notice" role="status">
          <Icon name="check" size={16} />
          <span>
            已从浏览器扩展带入账号 <code className="mono-inline">@{pendingPrefill.username}</code>（
            <code className="mono-inline">{pendingPrefill.profile_url}</code>），确认筛选条件后即可创建并开始抓取。
          </span>
        </div>
      )}

      {/* 1. 抓取配置与筛选面板 */}
      <Card className="batch-create-panel">
        <CardHeader>
          <CardTitle>抓取配置与筛选</CardTitle>
          <CardDescription>默认只处理本人发布的含媒体 Tweet；发现阶段未结束前不显示百分比。已归档 Tweet 将自动复用历史记录避免重复下载。</CardDescription>
        </CardHeader>
        <CardContent>
          <form className="batch-form" onSubmit={submit}>
            <div className="settings-field">
              <label htmlFor="batch-username">用户名</label>
              <input
                id="batch-username"
                className="mono-input"
                value={username}
                onChange={(event) => handleUsernameChange(event.target.value)}
                placeholder="@username"
                required
              />
            </div>
            <div className="settings-field">
              <label htmlFor="batch-profile-url">X 主页地址</label>
              <input
                id="batch-profile-url"
                className="mono-input"
                value={profileUrl}
                onChange={(event) => setProfileUrl(event.target.value)}
                placeholder="https://x.com/username"
                required
              />
            </div>
            <div className="settings-field">
              <label htmlFor="batch-browser">Cookie</label>
              <select
                id="batch-browser"
                value={browserCookie}
                onChange={(event) => setBrowserCookie(event.target.value)}
              >
                <option value="edge">Microsoft Edge</option>
                <option value="chrome">Google Chrome</option>
                <option value="firefox">Mozilla Firefox</option>
                <option value="">不使用</option>
              </select>
            </div>
            <div className="settings-field">
              <label htmlFor="batch-since">开始日期</label>
              <DatePicker id="batch-since" value={since} max={until || undefined} onChange={setSince} />
            </div>
            <div className="settings-field">
              <label htmlFor="batch-until">结束日期</label>
              <DatePicker id="batch-until" value={until} min={since || undefined} onChange={setUntil} />
            </div>
            <div className="settings-field">
              <label htmlFor="batch-limit">数量上限</label>
              <input id="batch-limit" className="mono-input" type="number" min="1" max="100000" value={limit} onChange={(event) => setLimit(event.target.value)} placeholder="不限" />
            </div>
            <div className="batch-form-options">
              <Toggle checked={includeReposts} onCheckedChange={setIncludeReposts}>包含转帖</Toggle>
              <Toggle checked={includeWithoutMedia} onCheckedChange={setIncludeWithoutMedia}>包含无媒体 Tweet</Toggle>
              <Button size="sm" disabled={busy}>{busy ? "创建中…" : "创建并开始发现"}</Button>
            </div>
          </form>
        </CardContent>
      </Card>

      {/* 2. 进度与控制中枢 */}
      <section className="summary-grid batch-summary">
        <MetricCard label="批次数" value={loading ? "…" : batches.length} detail="当前账号归档批次" icon="archive" />
        <MetricCard label="进行中" value={batches.filter((batch) => batch.state === "ACTIVE").length} detail="发现或派发中" icon="activity" />
        <MetricCard
          label="已完成"
          value={completedBatchCount}
          detail="所有候选已终结"
          icon="check"
          accent={completedBatchCount > 0 ? "green" : "default"}
        />
        <MetricCard
          label="失败"
          value={failedBatchCount}
          detail="批次失败或含失败候选"
          icon="alert"
          accent={failedBatchCount > 0 ? "red" : "default"}
        />
      </section>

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
            return (
              <Card className={`batch-row${isSelected ? " batch-row-selected" : ""}`} key={batch.id}>
                <CardContent>
                  <div className="batch-row-main">
                    <div>
                      <strong>@{batch.username}</strong>
                      <span className="batch-profile-url">{batch.profile_url}</span>
                      <small>{batch.id} · {discoveryStateLabel(batch.discovery_state)}</small>
                    </div>
                    <Badge variant={stateVariant(batch.state)}>
                      {batch.state === "ACTIVE" && <i className="status-pulse" />}
                      {batchStateLabel(batch.state)}
                    </Badge>
                  </div>
                  {batch.discovery_state === "COMPLETED" && batch.counts.total === 0 ? (
                    <div className="batch-progress-caption">
                      <span>发现已完成，共 0 条候选（当前筛选条件下无匹配推文）</span>
                    </div>
                  ) : batch.discovery_state === "FAILED" ? (
                    <div className="batch-progress-caption batch-progress-caption-failed">
                      <span>
                        {batch.counts.total === 0
                          ? "发现失败（未发现可用候选）"
                          : `发现失败（已发现 ${batch.counts.total} 条候选）`}
                      </span>
                    </div>
                  ) : (
                    <>
                      <div className="batch-progress-track" aria-label="批次总进度">
                        <div
                          className={`batch-progress-fill${percent === null && batch.state === "ACTIVE" ? " batch-progress-indeterminate" : ""}`}
                          style={{ width: percent === null ? (batch.state === "ACTIVE" ? "100%" : "0%") : `${percent}%` }}
                        />
                      </div>
                      <div className="batch-progress-caption">
                        <span>
                          {percent === null
                            ? `发现阶段（已发现 ${batch.counts.total} 条候选，不显示百分比）`
                            : `总进度 ${percent}%（已完成 ${batch.counts.done} / ${batch.counts.total}）`}
                        </span>
                      </div>
                    </>
                  )}
                  <div className="batch-counts">
                    <span>候选<strong>{batch.counts.total}</strong></span>
                    <span>待处理<strong>{batch.counts.pending}</strong></span>
                    <span>已提交<strong>{batch.counts.submitted}</strong></span>
                    <span>完成<strong>{batch.counts.done}</strong></span>
                    <span>跳过<strong>{batch.counts.skipped}</strong></span>
                    <span>失败<strong>{batch.counts.failed}</strong></span>
                  </div>
                  {batch.last_error_message && (
                    <p
                      className="batch-error"
                      title={formatBatchError(batch.last_error_code, batch.last_error_message)}
                    >
                      {formatBatchError(batch.last_error_code, batch.last_error_message)}
                    </p>
                  )}
                  <div className="button-row">
                    <Button
                      size="sm"
                      variant="outline"
                      className={isSelected ? "batch-queue-selected-btn" : ""}
                      aria-pressed={isSelected}
                      onClick={() => setSelectedBatchId(batch.id)}
                    >
                      {isSelected ? "当前队列" : "查看队列"}
                    </Button>
                    <Button
                      size="sm"
                      variant="outline"
                      disabled={busy || !["ACTIVE", "PAUSED"].includes(batch.state)}
                      onClick={() => onControl(batch.id, batch.state === "ACTIVE" ? "pause_account_batch" : "resume_account_batch")}
                    >
                      {batch.state === "ACTIVE" ? "暂停" : "继续"}
                    </Button>
                    <Button
                      size="sm"
                      variant="outline"
                      disabled={busy || batch.state === "CANCELLED" || batch.state === "COMPLETED"}
                      onClick={() => onControl(batch.id, "cancel_account_batch")}
                    >
                      取消
                    </Button>
                    <Button
                      size="sm"
                      variant="outline"
                      disabled={busy || !["PAUSED", "FAILED"].includes(batch.state) || (batch.counts.failed === 0 && batch.discovery_state !== "FAILED")}
                      onClick={() => onControl(batch.id, "retry_account_batch")}
                    >
                      重试失败
                    </Button>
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
                <CardTitle>任务队列明细 · @{selectedBatch.username}</CardTitle>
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
  );
}
