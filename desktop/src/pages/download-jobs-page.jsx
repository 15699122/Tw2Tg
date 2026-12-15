import { useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { Badge } from "../components/ui/badge";
import { Button } from "../components/ui/button";
import Icon from "../components/icon.jsx";
import { PageHeader, Alert, EmptyJobs, LoadingJobs, formatTime, statusLabels, tweetTypeLabels } from "./shared.jsx";

const CLEARED_DISPLAY_STORAGE_KEY = "xarchive.jobs.cleared_display_at";

function readClearedDisplayAt() {
  try {
    return window.localStorage?.getItem(CLEARED_DISPLAY_STORAGE_KEY) || "";
  } catch {
    return "";
  }
}

/// 归档任务记录页：按添加时间倒序展示任务与下载结果。
/// 支持两种清空模式：默认仅清空当前 GUI 面板显示（保留数据库记录），或弹出警告确认后永久删除历史下载记录。
export default function DownloadJobsPage({
  jobs = [], totalJobs = 0, jobsLoading = false, jobsError = "", jobsPage = 0,
  setJobsPage = () => {}, refreshDownloadPage = () => {}, jobDetails = {}, focusedJobId = "", clearFocusedJob = () => {},
}) {
  const [clearedDisplayAt, setClearedDisplayAt] = useState(readClearedDisplayAt);
  const [confirmPermanentClear, setConfirmPermanentClear] = useState(false);
  const [clearingPermanent, setClearingPermanent] = useState(false);
  const [clearFeedback, setClearFeedback] = useState("");
  const [clearError, setClearError] = useState("");
  const [queuePause, setQueuePause] = useState(null);

  useEffect(() => {
    invoke("get_queue_pause_state").then((res) => { if (res) setQueuePause(res); }).catch(() => {});
  }, [jobs]);

  const handleResumeQueue = async () => {
    try {
      const next = await invoke("resume_download_queue");
      setQueuePause(next);
      setClearFeedback("已恢复下载队列执行。");
    } catch (error) {
      setClearError(`恢复队列失败：${String(error)}`);
    }
  };

  const TERMINAL_STATES = new Set(["COMPLETE", "FAILED", "CANCELLED", "INTERRUPTED", "AUTH_REQUIRED"]);

  const handleMarkOrphanInterrupted = async (jobId) => {
    setClearError("");
    try {
      await invoke("mark_orphan_job_interrupted", { jobId });
      await refreshDownloadPage();
      setClearFeedback(`已将滞留任务 ${jobId} 标记为中断，可继续清理。`);
    } catch (error) {
      setClearError(`标记中断失败：${String(error)}`);
    }
  };

  const visibleJobs = clearedDisplayAt
    ? jobs.filter((job) => String(job.created_at || "") > clearedDisplayAt)
    : jobs;
  const pageCount = Math.max(1, Math.ceil(totalJobs / 20));
  useEffect(() => { if (focusedJobId) document.getElementById(`job-detail-${CSS.escape(focusedJobId)}`)?.scrollIntoView({ block: "nearest" }); }, [focusedJobId, visibleJobs]);

  const handleClearDisplayOnly = () => {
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

  const handleRestoreDisplay = () => {
    try {
      window.localStorage?.removeItem(CLEARED_DISPLAY_STORAGE_KEY);
    } catch {
      // ignore storage errors
    }
    setClearedDisplayAt("");
    setClearFeedback("");
  };

  const handlePermanentClear = async () => {
    setClearingPermanent(true);
    setClearError("");
    try {
      const deleted = await invoke("clear_terminal_jobs");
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
    } catch (error) {
      setClearError(`永久清空历史记录失败：${String(error)}`);
    } finally {
      setClearingPermanent(false);
    }
  };

  return <>
    <PageHeader eyebrow="XARCHIVE / JOBS" title="任务记录" description="按添加时间倒序查看归档任务及其下载结果。" action={<Button variant="outline" size="sm" onClick={refreshDownloadPage} disabled={jobsLoading}><Icon name="refresh" size={14} />刷新</Button>} />
    {queuePause?.paused && (
      <div role="alert" style={{ marginBottom: 14, padding: "12px 16px", borderRadius: 10, border: "1px solid #d97706", background: "rgba(217, 119, 6, 0.08)", display: "flex", alignItems: "center", justifyContent: "space-between", gap: 12 }}>
        <div style={{ fontSize: 13 }}>
          <strong>下载队列已因限流自动暂停</strong>
          {queuePause.reason && <span style={{ marginLeft: 8, opacity: 0.85 }}>原因：{queuePause.reason}</span>}
        </div>
        <Button type="button" size="sm" onClick={handleResumeQueue}>恢复队列</Button>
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
          此操作将从 SQLite 数据库中永久删除所有已结束的历史下载记录（已完成、失败、已取消、中断），且不可撤销。进行中的任务以及已下载到本地的媒体文件不会被删除。
        </p>
        <div style={{ display: "flex", gap: "8px", justifyContent: "flex-end" }}>
          <Button type="button" variant="outline" size="sm" onClick={() => setConfirmPermanentClear(false)} disabled={clearingPermanent}>
            取消
          </Button>
          <Button type="button" variant="destructive" size="sm" onClick={handlePermanentClear} disabled={clearingPermanent}>
            {clearingPermanent ? "正在删除…" : "确认永久删除"}
          </Button>
        </div>
      </div>
    )}
    {clearError && <Alert message={clearError} />}
    {(clearFeedback || clearedDisplayAt) && (
      <div className="settings-message" role="status" style={{ display: "flex", alignItems: "center", justifyContent: "space-between", gap: "12px", marginBottom: "12px" }}>
        <span>{clearFeedback || "当前已隐藏较早的历史任务显示（数据库记录仍保留）。"}</span>
        {clearedDisplayAt && (
          <Button type="button" variant="ghost" size="sm" onClick={handleRestoreDisplay}>
            恢复显示历史
          </Button>
        )}
      </div>
    )}
    <section id="download-task-history" className="jobs-panel downloads-history" aria-label="所有下载任务" aria-labelledby="download-task-history-title">
      <header className="section-header downloads-history-toolbar">
        <div>
          <h2 id="download-task-history-title" className="sr-only">任务记录</h2>
          <p className="downloads-history-summary">{clearedDisplayAt ? `按添加时间倒序 · 显示 ${visibleJobs.length} 条（已隐藏较早历史）` : `按添加时间倒序 · 显示 ${visibleJobs.length} / 共 ${totalJobs} 条`}</p>
        </div>
        <div className="downloads-history-actions">
          <Button variant="outline" size="sm" onClick={handleClearDisplayOnly} disabled={jobsLoading || visibleJobs.length === 0}>
            清空显示
          </Button>
          <Button variant="destructive" size="sm" onClick={() => { setConfirmPermanentClear(true); setClearError(""); }} disabled={jobsLoading || clearingPermanent || totalJobs === 0}>
            清空并删除历史
          </Button>
        </div>
      </header>
      {jobsError ? <Alert message={jobsError} /> : jobsLoading ? <LoadingJobs /> : visibleJobs.length ? <>
        <div className="download-jobs-header" aria-hidden="true">
          <span>任务</span>
          <span>添加时间</span>
          <span>下载完成</span>
          <span>用时</span>
          <span>平均速度</span>
          <span className="download-jobs-header-status">状态</span>
        </div>
        <ul className="job-list download-jobs-table">{visibleJobs.map((job) => {
          const detail = jobDetails[job.job_id];
          const average = detail?.downloaded_bytes != null && detail?.download_duration_ms > 0 ? `${(detail.downloaded_bytes * 1000 / detail.download_duration_ms / 1024 / 1024).toFixed(2)} MiB/s` : null;
          const duration = detail?.task_finished_at && detail?.download_started_at ? `${Math.max(0, (new Date(detail.task_finished_at) - new Date(detail.download_started_at)) / 1000).toFixed(1)}s` : null;
          const finishedAt = detail?.download_finished_at ? formatTime(detail.download_finished_at) : null;
          const typeLabel = tweetTypeLabels[job.tweet_type] || job.tweet_type || "推文";
          return <li key={job.job_id} id={`job-detail-${job.job_id}`} className="download-job-entry">
            <div className="download-job-summary">
              <strong>Tweet <span className="job-tweet-id">{job.tweet_id}</span></strong>
              <small title={`${job.job_id} · ${typeLabel}`}>{typeLabel}</small>
            </div>
            <dl className="download-job-facts">
              <div><dt>添加时间</dt><dd>{formatTime(job.created_at)}</dd></div>
              <div><dt>下载完成</dt><dd className={finishedAt ? "" : "fact-empty"}>{finishedAt || "—"}</dd></div>
              <div><dt>任务用时</dt><dd className={duration ? "" : "fact-empty"}>{duration || "—"}</dd></div>
              <div><dt>平均下载速度</dt><dd className={average ? "" : "fact-empty"}>{average || "—"}</dd></div>
            </dl>
            <div className="download-job-status-cell">
              {!TERMINAL_STATES.has(job.state) && (
                <Button type="button" variant="outline" size="sm" onClick={() => handleMarkOrphanInterrupted(job.job_id)}>
                  标记为中断
                </Button>
              )}
              <Badge variant={job.state === "COMPLETE" ? "success" : job.state === "FAILED" ? "destructive" : job.state === "DOWNLOADING" ? "warning" : "secondary"}><i className="status-pulse" aria-hidden="true" />{statusLabels[job.state] || job.state}</Badge>
            </div>
            {focusedJobId === job.job_id && (
              <div className="download-job-focused-detail">
                <p className="settings-message" role="status">已从最近任务定位 · 下载方式：{detail?.backend || "历史数据未记录"} · 已下载：{detail?.downloaded_bytes == null ? "未记录" : `${detail.downloaded_bytes} B`} · 下载阶段用时：{detail?.download_duration_ms == null ? "未记录" : `${(detail.download_duration_ms / 1000).toFixed(1)} 秒`}{job.last_error_code ? ` · ${job.last_error_code}` : ""}</p>
                <Button variant="ghost" size="sm" onClick={clearFocusedJob}>收起详情</Button>
              </div>
            )}
          </li>;
        })}</ul>
      </> : <EmptyJobs />}
      {pageCount > 1 && <div className="button-row"><Button variant="outline" disabled={jobsLoading || jobsPage <= 0} onClick={() => setJobsPage(jobsPage - 1)}>上一页</Button><span aria-live="polite">第 {Math.min(jobsPage + 1, pageCount)} / {pageCount} 页</span><Button variant="outline" disabled={jobsLoading || jobsPage + 1 >= pageCount} onClick={() => setJobsPage(jobsPage + 1)}>下一页</Button></div>}
    </section>
  </>;
}
