import { useEffect, useState } from "react";
import type { ReactElement } from "react";
import { invoke } from "@tauri-apps/api/core";
import { Badge } from "../components/ui/badge";
import { Button } from "../components/ui/button";
import Icon from "../components/icon.tsx";
import {
  PageHeader,
  Alert,
  EmptyJobs,
  LoadingJobs,
  formatTime,
  statusLabels,
  tweetTypeLabels,
} from "./shared.tsx";
import type { JobDownloadMetrics, JobMetrics, JobSummary } from "../types/generated/index.ts";

const CLEARED_DISPLAY_STORAGE_KEY = "xarchive.jobs.cleared_display_at";

function readClearedDisplayAt(): string {
  try {
    return window.localStorage?.getItem(CLEARED_DISPLAY_STORAGE_KEY) || "";
  } catch {
    return "";
  }
}

export type JobStatusFilter = "all" | "active" | "downloading" | "pushing" | "completed" | "failed";

interface StatusFilterOption {
  key: JobStatusFilter;
  label: string;
  metricKey: keyof JobMetrics;
}

const STATUS_FILTER_OPTIONS: readonly StatusFilterOption[] = [
  { key: "all", label: "全部", metricKey: "total" },
  { key: "downloading", label: "下载中", metricKey: "downloading" },
  { key: "pushing", label: "推送中", metricKey: "pushing" },
  { key: "completed", label: "已完成", metricKey: "completed" },
  { key: "failed", label: "失败", metricKey: "failed" },
];

const TERMINAL_STATES = new Set(["COMPLETE", "FAILED", "CANCELLED", "INTERRUPTED", "AUTH_REQUIRED"]);
const RETRYABLE_STATES = new Set(["FAILED", "CANCELLED", "INTERRUPTED", "AUTH_REQUIRED"]);

export type DownloadJobItem = JobSummary & {
  canonical_url?: string | null;
  url?: string | null;
};

interface QueuePauseState {
  paused?: boolean;
  reason?: string | null;
}

interface RetryJobResult {
  created?: boolean;
  job_id?: string;
  state?: string;
}

function buildOriginalTweetUrl(job: DownloadJobItem | null | undefined): string {
  const direct = String(job?.canonical_url || job?.url || "").trim();
  if (/^https:\/\/(?:x\.com|twitter\.com|mobile\.twitter\.com)\//i.test(direct)) {
    return direct;
  }
  const tweetId = String(job?.tweet_id || "").trim();
  return tweetId ? `https://x.com/i/status/${encodeURIComponent(tweetId)}` : "";
}

export interface DownloadJobsPageProps {
  jobs?: readonly DownloadJobItem[];
  totalJobs?: number;
  metrics?: JobMetrics | null;
  statusFilter?: JobStatusFilter;
  setStatusFilter?: (filter: JobStatusFilter) => void;
  jobsLoading?: boolean;
  jobsError?: string;
  jobsPage?: number;
  setJobsPage?: (page: number) => void;
  refreshDownloadPage?: () => void | Promise<void>;
  jobDetails?: Record<string, JobDownloadMetrics | undefined>;
  loadJobDetail?: (jobId: string) => void;
  focusedJobId?: string;
  clearFocusedJob?: () => void;
}

/// 归档任务记录页：按添加时间倒序展示任务与下载结果。
/// 支持状态分类筛选、失败原因直显与展开详情、失败任务手动重试，以及两种清空模式。
export default function DownloadJobsPage({
  jobs = [],
  totalJobs = 0,
  metrics = null,
  statusFilter = "all",
  setStatusFilter = () => {},
  jobsLoading = false,
  jobsError = "",
  jobsPage = 0,
  setJobsPage = () => {},
  refreshDownloadPage = () => {},
  jobDetails = {},
  loadJobDetail = () => {},
  focusedJobId = "",
  clearFocusedJob = () => {},
}: DownloadJobsPageProps): ReactElement {
  const [clearedDisplayAt, setClearedDisplayAt] = useState<string>(readClearedDisplayAt);
  const [confirmPermanentClear, setConfirmPermanentClear] = useState(false);
  const [clearingPermanent, setClearingPermanent] = useState(false);
  const [clearFeedback, setClearFeedback] = useState("");
  const [clearError, setClearError] = useState("");
  const [queuePause, setQueuePause] = useState<QueuePauseState | null>(null);
  const [expandedJobId, setExpandedJobId] = useState("");
  const [retryingJobId, setRetryingJobId] = useState("");
  const [confirmDeleteJobId, setConfirmDeleteJobId] = useState("");
  const [deletingJobId, setDeletingJobId] = useState("");

  useEffect(() => {
    invoke<QueuePauseState>("get_queue_pause_state")
      .then((res) => {
        if (res) setQueuePause(res);
      })
      .catch(() => {});
  }, [jobs]);

  useEffect(() => {
    if (focusedJobId) {
      setExpandedJobId(focusedJobId);
      loadJobDetail(focusedJobId);
    }
  }, [focusedJobId]);

  const handleResumeQueue = async (): Promise<void> => {
    try {
      const next = await invoke<QueuePauseState>("resume_download_queue");
      setQueuePause(next);
      setClearFeedback("已恢复下载队列执行。");
    } catch (error: unknown) {
      setClearError(`恢复队列失败：${String(error)}`);
    }
  };

  const handleMarkOrphanInterrupted = async (jobId: string): Promise<void> => {
    setClearError("");
    try {
      await invoke("mark_orphan_job_interrupted", { jobId });
      await refreshDownloadPage();
      setClearFeedback(`已将滞留任务 ${jobId} 标记为中断，可继续清理或重试。`);
    } catch (error: unknown) {
      setClearError(`标记中断失败：${String(error)}`);
    }
  };

  const handleRetryJob = async (job: DownloadJobItem): Promise<void> => {
    setRetryingJobId(job.job_id);
    setClearError("");
    setClearFeedback("");
    try {
      if (job.job_id.startsWith("tg-push-")) {
        const res = await invoke<{ queued: number; skipped: number; failed: number; errors?: string[] }>(
          "enqueue_manual_telegram_send",
          { tweetIds: [job.tweet_id] },
        );
        await refreshDownloadPage();
        if (res?.queued > 0) {
          setClearFeedback(`已为 Tweet ${job.tweet_id} 重新发起 Telegram 补推。`);
        } else if (res?.failed > 0) {
          const reason = res.errors?.[0] ? `（${res.errors[0]}）` : "";
          setClearError(`重新发起 Telegram 补推失败${reason}`);
        } else {
          setClearFeedback(`Tweet ${job.tweet_id} 已有进行中或已确认的 Telegram 推送记录。`);
        }
      } else {
        const result = await invoke<RetryJobResult>("retry_executor_job", { jobId: job.job_id });
        await refreshDownloadPage();
        if (result?.created) {
          setClearFeedback(`已为 Tweet ${job.tweet_id} 提交重试任务（${result.job_id}）。`);
        } else if (result?.state === "COMPLETE") {
          setClearFeedback(`Tweet ${job.tweet_id} 已完成归档（${result?.job_id || job.job_id}），无需重复重试。`);
        } else {
          setClearFeedback(`Tweet ${job.tweet_id} 已有进行中的任务（${result?.job_id || job.job_id}）。`);
        }
      }
    } catch (error: unknown) {
      setClearError(`重试任务失败：${String(error)}`);
    } finally {
      setRetryingJobId("");
    }
  };

  const handleOpenOriginalTweet = async (job: DownloadJobItem): Promise<void> => {
    const url = buildOriginalTweetUrl(job);
    if (!url) return;
    setClearError("");
    try {
      await invoke("open_tweet_url", { url });
    } catch (error: unknown) {
      setClearError(`打开原推文失败：${String(error)}`);
    }
  };

  const handleDeleteJob = async (job: DownloadJobItem): Promise<void> => {
    setDeletingJobId(job.job_id);
    setClearError("");
    setClearFeedback("");
    try {
      const deleted = await invoke<boolean>("delete_terminal_job", { jobId: job.job_id });
      setConfirmDeleteJobId("");
      if (expandedJobId === job.job_id) setExpandedJobId("");
      if (focusedJobId === job.job_id) clearFocusedJob();
      await refreshDownloadPage();
      if (deleted) {
        setClearFeedback(`已删除任务记录（Tweet ${job.tweet_id}）。`);
      } else {
        setClearError("仅可删除已结束的任务记录（进行中的任务无法直接删除）。");
      }
    } catch (error: unknown) {
      setClearError(`删除任务记录失败：${String(error)}`);
    } finally {
      setDeletingJobId("");
    }
  };

  const toggleExpandJob = (jobId: string): void => {
    if (expandedJobId === jobId) {
      setExpandedJobId("");
      if (focusedJobId === jobId) clearFocusedJob();
      return;
    }
    setExpandedJobId(jobId);
    loadJobDetail(jobId);
  };

  const visibleJobs = clearedDisplayAt
    ? jobs.filter((job) => String(job.created_at || "") > clearedDisplayAt)
    : jobs;
  const pageCount = Math.max(1, Math.ceil(totalJobs / 20));
  useEffect(() => {
    if (focusedJobId) {
      document.getElementById(`job-detail-${CSS.escape(focusedJobId)}`)?.scrollIntoView({
        block: "nearest",
      });
    }
  }, [focusedJobId, visibleJobs]);

  const handleClearDisplayOnly = (): void => {
    const newest = jobs[0]?.created_at || new Date().toISOString();
    const cutoff = newest > new Date().toISOString() ? newest : new Date().toISOString();
    try {
      window.localStorage?.setItem(CLEARED_DISPLAY_STORAGE_KEY, cutoff);
    } catch {
      // ignore storage errors
    }
    setClearedDisplayAt(cutoff);
    setConfirmPermanentClear(false);
    setClearError("");
    setClearFeedback("已清空当前面板显示（数据库中的历史下载记录未受影响）。");
  };

  const handleRestoreDisplay = (): void => {
    try {
      window.localStorage?.removeItem(CLEARED_DISPLAY_STORAGE_KEY);
    } catch {
      // ignore storage errors
    }
    setClearedDisplayAt("");
    setClearFeedback("");
  };

  const handlePermanentClear = async (): Promise<void> => {
    setClearingPermanent(true);
    setClearError("");
    try {
      const deleted = await invoke<number>("clear_terminal_jobs");
      try {
        window.localStorage?.removeItem(CLEARED_DISPLAY_STORAGE_KEY);
      } catch {
        // ignore storage errors
      }
      setClearedDisplayAt("");
      setConfirmPermanentClear(false);
      setJobsPage(0);
      await refreshDownloadPage();
      setClearFeedback(`已永久删除 ${deleted ?? 0} 条历史下载记录。`);
    } catch (error: unknown) {
      setClearError(`永久清空历史记录失败：${String(error)}`);
    } finally {
      setClearingPermanent(false);
    }
  };

  return (
    <>
      <PageHeader
        eyebrow="XARCHIVE / JOBS"
        title="任务记录"
        description="按添加时间倒序查看归档任务及其下载结果。"
        action={<Button variant="outline" size="sm" onClick={refreshDownloadPage} disabled={jobsLoading}><Icon name="refresh" size={14} />刷新</Button>}
      />
      {queuePause?.paused && (
        <div
          role="alert"
          style={{
            marginBottom: 14,
            padding: "12px 16px",
            borderRadius: 10,
            border: "1px solid #d97706",
            background: "rgba(217, 119, 6, 0.08)",
            display: "flex",
            alignItems: "center",
            justifyContent: "space-between",
            gap: 12,
          }}
        >
          <div style={{ fontSize: 13 }}>
            <strong>下载队列已因限流自动暂停</strong>
            {queuePause.reason && (
              <span style={{ marginLeft: 8, opacity: 0.85 }}>原因：{queuePause.reason}</span>
            )}
          </div>
          <Button type="button" size="sm" onClick={() => void handleResumeQueue()}>
            恢复队列
          </Button>
        </div>
      )}
      {confirmPermanentClear && (
        <div
          role="alertdialog"
          aria-label="确认永久删除历史下载记录"
          style={{
            marginBottom: "14px",
            padding: "14px 16px",
            borderRadius: "10px",
            border: "1px solid var(--destructive, #b42318)",
            background: "var(--card)",
            display: "flex",
            flexDirection: "column",
            gap: "10px",
          }}
        >
          <strong style={{ color: "var(--destructive, #b42318)", fontSize: "13px" }}>
            警告：确认永久清空显示内容与历史下载记录？
          </strong>
          <p style={{ margin: 0, fontSize: "12px", color: "var(--muted-foreground)", lineHeight: 1.5 }}>
            此操作将从 SQLite
            数据库中永久删除所有已结束的历史下载记录（已完成、失败、已取消、中断），且不可撤销。进行中的任务以及已下载到本地的媒体文件不会被删除。
          </p>
          <div style={{ display: "flex", gap: "8px", justifyContent: "flex-end" }}>
            <Button
              type="button"
              variant="outline"
              size="sm"
              onClick={() => setConfirmPermanentClear(false)}
              disabled={clearingPermanent}
            >
              取消
            </Button>
            <Button
              type="button"
              variant="destructive"
              size="sm"
              onClick={() => void handlePermanentClear()}
              disabled={clearingPermanent}
            >
              {clearingPermanent ? "正在删除…" : "确认永久删除"}
            </Button>
          </div>
        </div>
      )}
      {clearError && <Alert message={clearError} />}
      {(clearFeedback || clearedDisplayAt) && (
        <div
          className="settings-message"
          role="status"
          style={{
            display: "flex",
            alignItems: "center",
            justifyContent: "space-between",
            gap: "12px",
            marginBottom: "12px",
          }}
        >
          <span>{clearFeedback || "当前已隐藏较早的历史任务显示（数据库记录仍保留）。"}</span>
          {clearedDisplayAt && (
            <Button type="button" variant="ghost" size="sm" onClick={handleRestoreDisplay}>
              恢复显示历史
            </Button>
          )}
        </div>
      )}
      <section
        id="download-task-history"
        className="jobs-panel downloads-history"
        aria-label="所有下载任务"
        aria-labelledby="download-task-history-title"
      >
        <header className="section-header downloads-history-toolbar">
          <div className="downloads-history-filters">
            <h2 id="download-task-history-title" className="sr-only">
              任务记录
            </h2>
            <div className="batch-preset-group" role="tablist" aria-label="任务状态分类">
              {STATUS_FILTER_OPTIONS.map((option) => {
                const active = statusFilter === option.key;
                const count = metrics?.[option.metricKey];
                return (
                  <button
                    key={option.key}
                    type="button"
                    role="tab"
                    aria-selected={active}
                    className={`batch-preset-btn${active ? " is-active" : ""}`}
                    onClick={() => setStatusFilter(option.key)}
                  >
                    {option.label}
                    {typeof count === "number" ? ` (${count})` : ""}
                  </button>
                );
              })}
            </div>
            <p className="downloads-history-summary">
              {clearedDisplayAt
                ? `显示 ${visibleJobs.length} 条（已隐藏较早历史）`
                : `显示 ${visibleJobs.length} / ${totalJobs} 条`}
            </p>
          </div>
          <div className="downloads-history-actions">
            <Button
              variant="outline"
              size="sm"
              onClick={handleClearDisplayOnly}
              disabled={jobsLoading || visibleJobs.length === 0}
            >
              清空显示
            </Button>
            <Button
              variant="destructive"
              size="sm"
              onClick={() => {
                setConfirmPermanentClear(true);
                setClearError("");
              }}
              disabled={jobsLoading || clearingPermanent || totalJobs === 0}
            >
              清空并删除历史
            </Button>
          </div>
        </header>
        {jobsError ? (
          <Alert message={jobsError} />
        ) : jobsLoading ? (
          <LoadingJobs />
        ) : visibleJobs.length ? (
          <>
            <div className="download-jobs-header" aria-hidden="true">
              <span>任务</span>
              <span>添加时间</span>
              <span>下载完成</span>
              <span className="download-jobs-col-num">用时</span>
              <span className="download-jobs-col-num download-jobs-col-speed">平均速度</span>
              <span>状态</span>
              <span className="download-jobs-header-actions">操作</span>
            </div>
            <ul className="job-list download-jobs-table">
              {visibleJobs.map((job) => {
                const detail = jobDetails[job.job_id];
                const average =
                  detail?.downloaded_bytes != null &&
                  detail.downloaded_bytes > 0 &&
                  detail.download_duration_ms != null &&
                  detail.download_duration_ms > 0
                    ? (() => {
                        const bytesPerSec = (detail.downloaded_bytes * 1000) / detail.download_duration_ms;
                        if (bytesPerSec >= 1024 * 1024) {
                          return `${(bytesPerSec / 1024 / 1024).toFixed(2)} MiB/s`;
                        }
                        if (bytesPerSec >= 1024) {
                          return `${(bytesPerSec / 1024).toFixed(1)} KiB/s`;
                        }
                        return `${Math.round(bytesPerSec)} B/s`;
                      })()
                    : null;
                const wallDurationMs =
                  detail?.task_finished_at && detail?.download_started_at
                    ? Math.max(
                        0,
                        new Date(detail.task_finished_at).getTime() -
                          new Date(detail.download_started_at).getTime(),
                      )
                    : null;
                const effectiveDurationMs =
                  wallDurationMs != null && detail?.download_duration_ms != null
                    ? Math.max(wallDurationMs, detail.download_duration_ms)
                    : (detail?.download_duration_ms ?? wallDurationMs);
                const duration =
                  effectiveDurationMs != null
                    ? `${(effectiveDurationMs / 1000).toFixed(1)}s`
                    : null;
                const finishedAt = detail?.download_finished_at
                  ? formatTime(detail.download_finished_at)
                  : null;
                const isManualTelegramPush = job.job_id.startsWith("tg-push-");
                const typeLabel = isManualTelegramPush
                  ? "Telegram 补推"
                  : tweetTypeLabels[job.tweet_type] || job.tweet_type || "推文";
                const errorSummary = job.last_error_code
                  ? `${job.last_error_code}${job.last_error_message ? `：${job.last_error_message}` : ""}`
                  : job.last_error_message || "";
                const isExpanded = expandedJobId === job.job_id || focusedJobId === job.job_id;
                const isTerminal = TERMINAL_STATES.has(job.state);
                const canRetry = RETRYABLE_STATES.has(job.state);
                const tweetUrl = buildOriginalTweetUrl(job);
                const isConfirmingDelete = confirmDeleteJobId === job.job_id;
                const isDeleting = deletingJobId === job.job_id;
                return (
                  <li
                    key={job.job_id}
                    id={`job-detail-${job.job_id}`}
                    className={`download-job-entry${isExpanded ? " is-expanded" : ""}`}
                  >
                    <div className="download-job-summary">
                      <div className="download-job-summary-main">
                        <div className="download-job-title-line">
                          {tweetUrl ? (
                            <>
                              <button
                                type="button"
                                className="download-job-tweet-link"
                                title={`点击在浏览器查看原推文 (${tweetUrl})`}
                                onClick={() => void handleOpenOriginalTweet(job)}
                              >
                                <strong>
                                  Tweet <span className="job-tweet-id">{job.tweet_id}</span>
                                </strong>
                              </button>
                              <button
                                type="button"
                                className="download-job-source-link"
                                title={`在浏览器查看${typeLabel} (${tweetUrl})`}
                                onClick={() => void handleOpenOriginalTweet(job)}
                              >
                                <span>{typeLabel}</span>
                                <Icon name="externalLink" size={12} />
                              </button>
                            </>
                          ) : (
                            <>
                              <strong>
                                Tweet <span className="job-tweet-id">{job.tweet_id}</span>
                              </strong>
                              <small title={`${job.job_id} · ${typeLabel}`}>{typeLabel}</small>
                            </>
                          )}
                        </div>
                        {errorSummary && (
                          <small className="job-error download-job-error-preview" title={errorSummary}>
                            {errorSummary}
                          </small>
                        )}
                      </div>
                    </div>
                    <dl className="download-job-facts">
                      <div>
                        <dt>添加时间</dt>
                        <dd>{formatTime(job.created_at)}</dd>
                      </div>
                      <div>
                        <dt>下载完成</dt>
                        <dd className={finishedAt ? "" : "fact-empty"}>{finishedAt || "—"}</dd>
                      </div>
                      <div>
                        <dt>任务用时</dt>
                        <dd className={`fact-num${duration ? "" : " fact-empty"}`}>{duration || "—"}</dd>
                      </div>
                      <div>
                        <dt>平均下载速度</dt>
                        <dd className={`fact-num download-jobs-col-speed${average ? "" : " fact-empty"}`}>{average || "—"}</dd>
                      </div>
                    </dl>
                    <div className="download-job-state-cell">
                      <Badge
                        variant={
                          job.state === "COMPLETE"
                            ? "success"
                            : job.state === "FAILED"
                              ? "destructive"
                              : job.state === "DOWNLOADING"
                                ? "warning"
                                : "secondary"
                        }
                      >
                        <i className="status-pulse" aria-hidden="true" />
                        {statusLabels[job.state] || job.state}
                      </Badge>
                    </div>
                    <div className="download-job-actions-cell">
                      {!TERMINAL_STATES.has(job.state) && (
                        <Button
                          type="button"
                          variant="ghost"
                          size="sm"
                          className="download-job-interrupt-btn"
                          title="将滞留任务标记为中断"
                          onClick={() => void handleMarkOrphanInterrupted(job.job_id)}
                        >
                          标记中断
                        </Button>
                      )}
                      {canRetry && !isConfirmingDelete && (
                        <Button
                          type="button"
                          variant="outline"
                          size="sm"
                          disabled={retryingJobId === job.job_id}
                          onClick={() => void handleRetryJob(job)}
                        >
                          <Icon name="refresh" size={12} />
                          {retryingJobId === job.job_id ? "重试中…" : "重试"}
                        </Button>
                      )}
                      <Button
                        type="button"
                        variant="ghost"
                        size="sm"
                        className="download-job-detail-toggle"
                        aria-expanded={isExpanded}
                        onClick={() => toggleExpandJob(job.job_id)}
                      >
                        {isExpanded ? "收起" : "详情"}
                      </Button>
                      {isTerminal &&
                        (isConfirmingDelete ? (
                          <span className="download-job-delete-confirm">
                            <Button
                              type="button"
                              variant="destructive"
                              size="sm"
                              disabled={isDeleting}
                              onClick={() => void handleDeleteJob(job)}
                            >
                              {isDeleting ? "…" : "确认"}
                            </Button>
                            <Button
                              type="button"
                              variant="ghost"
                              size="sm"
                              disabled={isDeleting}
                              onClick={() => setConfirmDeleteJobId("")}
                            >
                              取消
                            </Button>
                          </span>
                        ) : (
                          <Button
                            type="button"
                            variant="ghost"
                            size="sm"
                            className="download-job-delete-btn"
                            title="删除记录（不删除本地已下载文件）"
                            aria-label={`删除 Tweet ${job.tweet_id} 任务记录`}
                            disabled={isDeleting}
                            onClick={() => setConfirmDeleteJobId(job.job_id)}
                          >
                            <Icon name="trash" size={14} />
                          </Button>
                        ))}
                    </div>
                    {isExpanded && (
                      <div className="download-job-focused-detail">
                        <div className="download-job-detail-body">
                          {errorSummary && (
                            <p className="settings-message-error download-job-error-full" role="alert">
                              <strong>失败原因：</strong>
                              {errorSummary}
                            </p>
                          )}
                          <p className="settings-message" role="status">
                            任务 ID：<code className="mono-inline">{job.job_id}</code>
                            {" · "}下载方式：{detail?.backend || "历史数据未记录"}
                            {" · "}已下载：
                            {detail?.downloaded_bytes == null ? "未记录" : `${detail.downloaded_bytes} B`}
                            {" · "}下载阶段用时：
                            {detail?.download_duration_ms == null
                              ? "未记录"
                              : `${(detail.download_duration_ms / 1000).toFixed(1)} 秒`}
                          </p>
                        </div>
                        <div className="download-job-detail-actions">
                          {tweetUrl && (
                            <Button
                              variant="outline"
                              size="sm"
                              onClick={() => void handleOpenOriginalTweet(job)}
                            >
                              <Icon name="externalLink" size={13} />
                              查看原推文
                            </Button>
                          )}
                          <Button
                            variant="ghost"
                            size="sm"
                            onClick={() => toggleExpandJob(job.job_id)}
                          >
                            收起详情
                          </Button>
                        </div>
                      </div>
                    )}
                  </li>
                );
              })}
            </ul>
          </>
        ) : (
          <EmptyJobs />
        )}
        {pageCount > 1 && (
          <div className="downloads-history-pagination">
            <span className="downloads-history-pagination-meta">
              {visibleJobs.length > 0
                ? `第 ${jobsPage * 20 + 1}–${Math.min(totalJobs, jobsPage * 20 + visibleJobs.length)} 条，共 ${totalJobs} 条记录`
                : `共 ${totalJobs} 条记录`}
            </span>
            <div className="downloads-history-pagination-controls">
              <Button
                variant="outline"
                size="sm"
                disabled={jobsLoading || jobsPage <= 0}
                onClick={() => setJobsPage(jobsPage - 1)}
              >
                上一页
              </Button>
              <span className="downloads-history-pagination-page" aria-live="polite">
                第 {Math.min(jobsPage + 1, pageCount)} / {pageCount} 页
              </span>
              <Button
                variant="outline"
                size="sm"
                disabled={jobsLoading || jobsPage + 1 >= pageCount}
                onClick={() => setJobsPage(jobsPage + 1)}
              >
                下一页
              </Button>
            </div>
          </div>
        )}
      </section>
    </>
  );
}
