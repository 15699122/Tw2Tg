import { useCallback, useEffect, useState } from "react";
import type { ReactElement } from "react";
import { save } from "@tauri-apps/plugin-dialog";
import { Badge } from "../components/ui/badge";
import { Button } from "../components/ui/button";
import Icon from "../components/icon.tsx";
import ReconcileImportPanel from "../components/reconcile-import-panel.tsx";
import ReconcileSummaryBar from "../components/reconcile-summary-bar.tsx";
import ReconcileIssuesPanel from "../components/reconcile-issues-panel.tsx";
import type {
  ReconcileDisplayIssue,
  ReconcileTabKey,
} from "../components/reconcile-issues-panel.tsx";
import { Alert, PageHeader } from "./shared.tsx";
import "../reconcile.css";
import {
  enqueueReconcileRetryJobs,
  exportReconcileReport,
  formatReconcileError,
  getReconcileOverview,
  listReconcileIssues,
  listReconcileRuns,
  listenReconcileExportDetected,
  reconcileFromDesktopJson,
  scanReconcileWatchDirNow,
  updateReconcileIssueResolution,
  updateReconcileWatchConfig,
} from "../lib/reconcile-api.ts";
import type { ReconcileResolution } from "../lib/reconcile-api.ts";
import type {
  ReconcileDesktopJsonRequest,
  ReconcileExportDetectedEvent,
  ReconcileIssueItem,
  ReconcileOverviewDto,
  ReconcileReport,
  ReconcileRunSummary,
  ReconcileWatchConfig,
} from "../types/generated/index.ts";

type PreviewIssueItem = ReconcileIssueItem & {
  id: null;
  run_id: number | null;
  _previewIndex: number;
};

function mapReportIssuesToDtos(report: ReconcileReport | null): PreviewIssueItem[] {
  if (!report || !Array.isArray(report.issues)) return [];
  return report.issues.map((item, idx) => ({
    ...item,
    id: null,
    run_id: report.run_id ?? null,
    issue_type: item.issue_type,
    tweet_id: item.tweet_id ?? null,
    chat_id: item.chat_id,
    payload: item.payload ?? {},
    resolution: item.resolution || "open",
    _previewIndex: idx,
  }));
}

export interface ReconcilePageProps {
  onOpenJobs?: () => void;
}

export default function ReconcilePage({ onOpenJobs }: ReconcilePageProps): ReactElement {
  const [overview, setOverview] = useState<ReconcileOverviewDto | null>(null);
  const [runs, setRuns] = useState<ReconcileRunSummary[]>([]);
  const [selectedRunId, setSelectedRunId] = useState<number | null>(null);
  const [selectedPath, setSelectedPath] = useState("");
  const [lastRequest, setLastRequest] = useState<ReconcileDesktopJsonRequest | null>(null);
  const [activeReport, setActiveReport] = useState<ReconcileReport | null>(null);
  const [issues, setIssues] = useState<ReconcileDisplayIssue[]>([]);
  const [activeTab, setActiveTab] = useState<ReconcileTabKey>("all");
  const [resolutionFilter, setResolutionFilter] = useState<string>("open");
  const [busy, setBusy] = useState(false);
  const [watchBusy, setWatchBusy] = useState(false);
  const [errorMessage, setErrorMessage] = useState("");
  const [noticeMessage, setNoticeMessage] = useState("");
  const [detectedEvent, setDetectedEvent] = useState<ReconcileExportDetectedEvent | null>(null);
  const [showJumpJobs, setShowJumpJobs] = useState(false);
  const [dismissedLegacyBanner, setDismissedLegacyBanner] = useState(false);

  const loadRunIssues = useCallback(async (runId: number | null): Promise<void> => {
    if (!runId) {
      setIssues([]);
      return;
    }
    try {
      const list = await listReconcileIssues({ runId, issueType: null, resolution: null });
      setIssues(Array.isArray(list) ? list : []);
    } catch (error: unknown) {
      setErrorMessage(formatReconcileError(error));
    }
  }, []);

  const refreshAll = useCallback(
    async (preferredRunId: number | null = null): Promise<void> => {
      try {
        const [ov, runList] = await Promise.all([
          getReconcileOverview(),
          listReconcileRuns(30),
        ]);
        setOverview(ov);
        const safeRuns = Array.isArray(runList) ? runList : [];
        setRuns(safeRuns);
        if (ov?.watch_status?.latest_event) {
          setDetectedEvent((prev) => prev || ov.watch_status.latest_event);
        }
        const nextRunId = preferredRunId ?? ov?.latest_run?.id ?? safeRuns[0]?.id ?? null;
        setSelectedRunId(nextRunId);
        if (nextRunId) {
          await loadRunIssues(nextRunId);
        } else {
          setIssues([]);
        }
      } catch (error: unknown) {
        setErrorMessage(formatReconcileError(error));
      }
    },
    [loadRunIssues],
  );

  useEffect(() => {
    void refreshAll();
  }, [refreshAll]);

  useEffect(() => {
    let unlisten: (() => void) | null = null;
    let disposed = false;
    void listenReconcileExportDetected((payload) => {
      if (disposed || !payload) return;
      setDetectedEvent(payload);
      if (payload.result_json_path) {
        setSelectedPath(payload.result_json_path);
      }
      if (payload.mode === "auto_reconcile" && payload.preview_report?.run_id) {
        setActiveReport(payload.preview_report);
        void refreshAll(payload.preview_report.run_id);
      }
    }).then((fn) => {
      if (disposed) fn?.();
      else unlisten = fn;
    });
    return () => {
      disposed = true;
      unlisten?.();
    };
  }, [refreshAll]);

  const handleRunReconcile = async (request: ReconcileDesktopJsonRequest): Promise<void> => {
    setBusy(true);
    setErrorMessage("");
    setNoticeMessage("");
    setShowJumpJobs(false);
    setLastRequest(request);
    try {
      const report = await reconcileFromDesktopJson(request);
      setActiveReport(report);
      if (report.dry_run || report.run_id == null) {
        setIssues(mapReportIssuesToDtos(report));
      } else {
        setSelectedRunId(report.run_id);
        await refreshAll(report.run_id);
        setNoticeMessage(
          `对账完成（批次 #${report.run_id}）：回填 ${report.legacy_tweets_backfilled} 条历史推文，新入账 ${report.deliveries_backfilled} 条投递。`,
        );
      }
    } catch (error: unknown) {
      setErrorMessage(formatReconcileError(error));
    } finally {
      setBusy(false);
    }
  };

  const handlePromoteDryRun = (): void => {
    const base: ReconcileDesktopJsonRequest = lastRequest || {
      result_json_path: selectedPath,
      expected_chat_id: null,
      allow_chat_id_mismatch: false,
      scope: { kind: "full" },
      include_local_disk_check: true,
      dry_run: false,
    };
    if (!base.result_json_path) return;
    void handleRunReconcile({ ...base, dry_run: false });
  };

  const handleSelectRun = async (runId: number): Promise<void> => {
    setActiveReport(null);
    setSelectedRunId(runId);
    setErrorMessage("");
    setNoticeMessage("");
    await loadRunIssues(runId);
  };

  const handleExportReport = async (format: "json" | "csv"): Promise<void> => {
    if (!selectedRunId) return;
    setErrorMessage("");
    try {
      const ext = format === "csv" ? "csv" : "json";
      const outputPath = await save({
        title: `导出对账报告 (${ext.toUpperCase()})`,
        defaultPath: `reconcile-run-${selectedRunId}.${ext}`,
        filters: [{ name: ext.toUpperCase(), extensions: [ext] }],
      });
      if (!outputPath) return;
      const saved = await exportReconcileReport({
        runId: selectedRunId,
        format: ext,
        outputPath,
      });
      setNoticeMessage(`报告已导出至：${saved}`);
    } catch (error: unknown) {
      setErrorMessage(`导出失败：${formatReconcileError(error)}`);
    }
  };

  const handleUpdateResolution = async (
    issueIds: number[],
    resolution: string,
  ): Promise<void> => {
    if (!issueIds || issueIds.length === 0) return;
    if (resolution !== "open" && resolution !== "ignored" && resolution !== "resolved") return;
    const validResolution: ReconcileResolution = resolution;
    setBusy(true);
    setErrorMessage("");
    try {
      const updated = await updateReconcileIssueResolution(issueIds, validResolution);
      setNoticeMessage(`已更新 ${updated} 条差异状态。`);
      if (selectedRunId) await loadRunIssues(selectedRunId);
    } catch (error: unknown) {
      setErrorMessage(formatReconcileError(error));
    } finally {
      setBusy(false);
    }
  };

  const handleEnqueueRetry = async (issueIds: number[]): Promise<void> => {
    if (!selectedRunId || !issueIds || issueIds.length === 0) return;
    setBusy(true);
    setErrorMessage("");
    setNoticeMessage("");
    try {
      const res = await enqueueReconcileRetryJobs(selectedRunId, issueIds);
      const parts: string[] = [];
      if (res.enqueued_count > 0) parts.push(`新入队 ${res.enqueued_count} 条推文`);
      if (res.reused_existing_count > 0) {
        parts.push(`复用已有队列任务 ${res.reused_existing_count} 条`);
      }
      if (res.skipped_missing_local?.length > 0) {
        parts.push(`跳过 ${res.skipped_missing_local.length} 项本地缺失文件`);
      }
      if (res.queue_is_rate_limited) {
        parts.push(
          `当前处于限流暂停期${res.rate_limit_resume_at ? `（预计 ${res.rate_limit_resume_at} 恢复）` : ""}`,
        );
      }
      setNoticeMessage(
        parts.length > 0 ? `补传调度完成：${parts.join("；")}。` : "未产生新的补传任务。",
      );
      setShowJumpJobs(res.enqueued_count > 0 || res.reused_existing_count > 0);
      await refreshAll(selectedRunId);
    } catch (error: unknown) {
      setErrorMessage(formatReconcileError(error));
    } finally {
      setBusy(false);
    }
  };

  const handleSaveWatchConfig = async (config: ReconcileWatchConfig): Promise<void> => {
    setWatchBusy(true);
    setErrorMessage("");
    try {
      const nextStatus = await updateReconcileWatchConfig(config);
      setOverview((prev) =>
        prev ? { ...prev, watch_config: config, watch_status: nextStatus } : prev,
      );
      setNoticeMessage(
        config.watch_enabled ? "已开启导出目录自动监听。" : "已关闭导出目录自动监听。",
      );
    } catch (error: unknown) {
      setErrorMessage(formatReconcileError(error));
    } finally {
      setWatchBusy(false);
    }
  };

  const handleScanWatchDirNow = async (): Promise<void> => {
    setWatchBusy(true);
    setErrorMessage("");
    try {
      const res = await scanReconcileWatchDirNow();
      setOverview((prev) => (prev ? { ...prev, watch_status: res.status } : prev));
      if (res.detected && res.event) {
        setDetectedEvent(res.event);
        if (res.event.result_json_path) setSelectedPath(res.event.result_json_path);
        setNoticeMessage(`扫描发现导出文件：${res.event.result_json_path}`);
      } else {
        setNoticeMessage("扫描完成，目录中未发现新的有效 result.json 文件。");
      }
    } catch (error: unknown) {
      setErrorMessage(formatReconcileError(error));
    } finally {
      setWatchBusy(false);
    }
  };

  const isDryRun = Boolean(activeReport && (activeReport.dry_run || activeReport.run_id == null));
  const activeRunSummary = runs.find((r) => r.id === selectedRunId) || overview?.latest_run || null;
  const activeCounts = activeReport || activeRunSummary;
  const totalBatchIssues = activeCounts
    ? Number(activeCounts.missing_count ?? 0) +
      Number(activeCounts.partial_count ?? 0) +
      Number(activeCounts.duplicate_count ?? 0) +
      Number(activeCounts.orphan_count ?? 0) +
      Number(activeCounts.missing_local_count ?? 0)
    : 0;

  return (
    <>
      <PageHeader
        eyebrow="XARCHIVE / RECONCILE"
        title="对账体检"
        description="导入 Telegram Desktop 纯元数据 result.json，自动回填 v0.4.x 历史映射、核对双向差异并一键补传缺失媒体。"
        action={
          <div className="reconcile-header-actions">
            <Badge variant={overview?.configured_chat_id ? "secondary" : "warning"}>
              目标频道：
              <span className={overview?.configured_chat_id ? "reconcile-chat-id-mono" : undefined}>
                {overview?.configured_chat_id || "未配置"}
              </span>
            </Badge>
            <Button
              variant="outline"
              size="sm"
              disabled={!selectedRunId || isDryRun || busy}
              onClick={() => void handleExportReport("json")}
            >
              导出 JSON
            </Button>
            <Button
              variant="outline"
              size="sm"
              disabled={!selectedRunId || isDryRun || busy}
              onClick={() => void handleExportReport("csv")}
            >
              导出 CSV
            </Button>
          </div>
        }
      />

      <div className="reconcile-page-stack">
        {(overview?.legacy_unverified_count ?? 0) > 0 && !dismissedLegacyBanner && (
          <div className="reconcile-info-banner" role="status">
            <div className="reconcile-banner-main">
              <Icon name="info" size={16} />
              <span>
                检测到 <strong>{overview?.legacy_unverified_count}</strong> 条 v0.4.x
                历史已推送归档尚无 <code>message_id</code>，导入一次 Telegram Desktop 纯元数据{" "}
                <code>result.json</code> 即可自动回填映射。
              </span>
            </div>
            <button
              type="button"
              className="reconcile-banner-close"
              aria-label="关闭历史回填提示"
              onClick={() => setDismissedLegacyBanner(true)}
            >
              <Icon name="x" size={14} />
            </button>
          </div>
        )}

        {overview?.queue_is_rate_limited && (
          <div className="reconcile-warn-banner" role="status">
            <div className="reconcile-banner-main">
              <Icon name="bell" size={16} />
              <span>
                当前推送队列处于限流暂停期
                {overview.rate_limit_resume_at
                  ? `（预计恢复：${overview.rate_limit_resume_at}）`
                  : ""}
                ，现在注入的补传任务将进入暂停队列等待恢复，不会触发额外 429 限流。
              </span>
            </div>
          </div>
        )}

        {detectedEvent && (
          <div className="reconcile-detect-banner" role="status">
            <div className="reconcile-banner-copy">
              <Badge variant={detectedEvent.error ? "destructive" : "success"}>
                目录监听发现新导出
              </Badge>
              <code>{detectedEvent.result_json_path}</code>
              {detectedEvent.error && (
                <span className="reconcile-detect-err">
                  {formatReconcileError(detectedEvent.error)}
                </span>
              )}
            </div>
            <div className="reconcile-banner-actions">
              <Button
                size="sm"
                variant="outline"
                disabled={busy}
                onClick={() =>
                  void handleRunReconcile({
                    result_json_path: detectedEvent.result_json_path,
                    expected_chat_id: null,
                    allow_chat_id_mismatch: false,
                    scope: { kind: "full" },
                    include_local_disk_check: true,
                    dry_run: true,
                  })
                }
              >
                预检预览
              </Button>
              <Button
                size="sm"
                disabled={busy}
                onClick={() =>
                  void handleRunReconcile({
                    result_json_path: detectedEvent.result_json_path,
                    expected_chat_id: null,
                    allow_chat_id_mismatch: false,
                    scope: { kind: "full" },
                    include_local_disk_check: true,
                    dry_run: false,
                  })
                }
              >
                正式对账
              </Button>
              <Button size="sm" variant="ghost" onClick={() => setDetectedEvent(null)}>
                忽略
              </Button>
            </div>
          </div>
        )}

        {errorMessage && <Alert message={errorMessage} />}

        {noticeMessage && (
          <div className="reconcile-notice-banner" role="status">
            <div className="reconcile-banner-main">
              <Icon name="check" size={16} />
              <span>{noticeMessage}</span>
            </div>
            <div className="reconcile-banner-actions">
              {showJumpJobs && onOpenJobs && (
                <Button size="sm" variant="outline" onClick={onOpenJobs}>
                  前往任务记录
                </Button>
              )}
              <button
                type="button"
                className="reconcile-banner-close"
                aria-label="关闭通知"
                onClick={() => {
                  setNoticeMessage("");
                  setShowJumpJobs(false);
                }}
              >
                <Icon name="x" size={14} />
              </button>
            </div>
          </div>
        )}

        <ReconcileImportPanel
          selectedPath={selectedPath}
          onSelectPath={setSelectedPath}
          configuredChatId={overview?.configured_chat_id || ""}
          busy={busy}
          onRunReconcile={handleRunReconcile}
          watchConfig={overview?.watch_config}
          watchStatus={overview?.watch_status}
          watchBusy={watchBusy}
          onSaveWatchConfig={handleSaveWatchConfig}
          onScanWatchDirNow={handleScanWatchDirNow}
        />

        <ReconcileSummaryBar
          activeReport={activeReport}
          activeRunSummary={activeRunSummary}
          runs={runs}
          selectedRunId={selectedRunId}
          onSelectRun={(runId) => void handleSelectRun(runId)}
          activeTab={activeTab}
          onSelectTab={setActiveTab}
          isDryRun={isDryRun}
          busy={busy}
          onPromoteDryRun={handlePromoteDryRun}
        />

        <ReconcileIssuesPanel
          issues={issues}
          totalBatchIssues={totalBatchIssues}
          activeTab={activeTab}
          onSelectTab={setActiveTab}
          resolutionFilter={resolutionFilter}
          onSelectResolutionFilter={setResolutionFilter}
          isDryRun={isDryRun}
          busy={busy}
          queueIsRateLimited={Boolean(overview?.queue_is_rate_limited)}
          rateLimitResumeAt={overview?.rate_limit_resume_at || null}
          onEnqueueRetry={handleEnqueueRetry}
          onUpdateResolution={handleUpdateResolution}
        />
      </div>
    </>
  );
}
