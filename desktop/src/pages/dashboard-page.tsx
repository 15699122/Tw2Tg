import type { ReactElement } from "react";
import { Badge } from "../components/ui/badge";
import { Button } from "../components/ui/button";
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "../components/ui/card";
import Icon from "../components/icon.tsx";
import type { ComponentBootstrapData, ExtensionStatusSummary } from "../components/connection-status.tsx";
import { PageHeader, Alert, JobRow, EmptyJobs, LoadingJobs } from "./shared.tsx";
import {
  extensionWebSocketState,
  nativeHostRegistrationState,
} from "../lib/ui-state.ts";
import type { AppStatus, Aria2Installation, JobMetrics, JobSummary } from "../types/generated/index.ts";

const DASHBOARD_RECENT_JOBS_LIMIT = 8;

export interface DashboardErrors {
  status?: string;
  jobs?: string;
}

export interface DashboardPageProps {
  status: Pick<AppStatus, "download_setup_required" | "database_error" | "sidecar_error">;
  jobs: readonly JobSummary[];
  errors: DashboardErrors;
  initialLoad: boolean;
  metrics: JobMetrics;
  databaseReady: boolean;
  sidecarReady: boolean;
  setupBusy: boolean;
  refreshAll: () => void;
  refreshJobs?: () => void;
  completeSetup: (mode: "portable" | "system_downloads") => void;
  setPage: (page: string) => void;
  openSettingsSection?: (section: string) => void;
  runSidecar: (command: "start_sidecar" | "stop_sidecar") => void;
  busy: boolean;
  onShowAllJobs?: () => void;
  onFilterJobs?: (filter: "all" | "active" | "downloading" | "pushing" | "completed" | "failed") => void;
  openDownloadJob?: (jobId: string, index: number) => void;
  extension?: ExtensionStatusSummary | null;
  bootstrap?: ComponentBootstrapData | null;
  aria2?: Aria2Installation | null;
}

export default function DashboardPage({
  status,
  jobs,
  errors,
  initialLoad,
  metrics,
  databaseReady,
  sidecarReady,
  setupBusy,
  refreshAll,
  completeSetup,
  setPage,
  openSettingsSection = () => {},
  runSidecar,
  busy,
  onShowAllJobs = () => {},
  onFilterJobs = () => {},
  openDownloadJob = () => {},
  extension,
  bootstrap,
  aria2,
}: DashboardPageProps): ReactElement {
  const nativeHostState = nativeHostRegistrationState({
    nativeHost: extension?.native_host,
    initialLoad,
  });
  const wsState = extensionWebSocketState({
    websocketConnection: extension?.websocket_connection,
    browserConnection: extension?.browser_connection,
    initialLoad,
  });
  const toDashboardTone = (tone: string): "ok" | "error" | "off" | "warn" =>
    tone === "online" ? "ok" : tone === "error" ? "error" : tone === "muted" ? "off" : "warn";
  const nativeHostTone = toDashboardTone(nativeHostState.tone);
  const wsTone = toDashboardTone(wsState.tone);
  const recentJobs = jobs.slice(0, DASHBOARD_RECENT_JOBS_LIMIT);
  return (
    <>
      <PageHeader
        eyebrow="XARCHIVE / WORKSPACE"
        title="工作台"
        description="查看本地归档任务与运行环境。"
        action={
          <>
            <Badge variant={databaseReady && sidecarReady ? "success" : "warning"}>
              <i className="status-pulse" />
              {databaseReady && sidecarReady ? "归档服务就绪" : "等待服务"}
            </Badge>
            <Button variant="outline" size="sm" onClick={refreshAll}>
              <Icon name="refresh" size={14} />刷新
            </Button>
          </>
        }
      />
      {errors.status && <Alert message={errors.status} />}
      {status.download_setup_required && (
        <Card className="setup-panel" role="alert">
          <CardHeader>
            <CardTitle>选择下载目录</CardTitle>
            <CardDescription>
              首次使用前需要选择归档文件保存位置。
              <span className="setup-description-secondary">
                可以在应用程序旁创建便携目录，也可以使用系统“下载”目录中的 XArchive 文件夹。
              </span>
            </CardDescription>
          </CardHeader>
          <CardContent>
            <div className="button-row">
              <Button disabled={setupBusy} onClick={() => completeSetup("portable")}>
                创建便携目录
              </Button>
              <Button
                variant="outline"
                disabled={setupBusy}
                onClick={() => completeSetup("system_downloads")}
              >
                使用系统下载目录
              </Button>
            </div>
          </CardContent>
        </Card>
      )}
      <Card className="batch-summary-card dashboard-summary-card">
        <section className="batch-summary" aria-label="归档概览">
          <button
            type="button"
            className={`batch-kpi-cell batch-kpi-button${!initialLoad && metrics.total === 0 ? " metric-zero" : ""}`}
            onClick={() => onFilterJobs("all")}
          >
            <span className="batch-kpi-label">全部任务</span>
            <strong>{initialLoad ? "…" : metrics.total}</strong>
            <small>数据库全量统计</small>
          </button>
          <button
            type="button"
            className={`batch-kpi-cell batch-kpi-button${!initialLoad && (metrics.downloading ?? 0) > 0 ? " metric-amber" : " metric-zero"}`}
            onClick={() => onFilterJobs("downloading")}
          >
            <span className="batch-kpi-label">
              <i className="kpi-dot" aria-hidden="true" />
              下载中
            </span>
            <strong>{initialLoad ? "…" : (metrics.downloading ?? 0)}</strong>
            <small>正在拉取或写入本地</small>
          </button>
          <button
            type="button"
            className={`batch-kpi-cell batch-kpi-button${!initialLoad && (metrics.pushing ?? 0) > 0 ? " metric-amber" : " metric-zero"}`}
            onClick={() => onFilterJobs("pushing")}
          >
            <span className="batch-kpi-label">
              <i className="kpi-dot" aria-hidden="true" />
              推送中
            </span>
            <strong>{initialLoad ? "…" : (metrics.pushing ?? 0)}</strong>
            <small>正在推送至 Telegram</small>
          </button>
          <button
            type="button"
            className={`batch-kpi-cell batch-kpi-button${!initialLoad && metrics.completed > 0 ? " metric-green" : " metric-zero"}`}
            onClick={() => onFilterJobs("completed")}
          >
            <span className="batch-kpi-label">
              <i className="kpi-dot" aria-hidden="true" />
              已完成
            </span>
            <strong>{initialLoad ? "…" : metrics.completed}</strong>
            <small>已保存到本地</small>
          </button>
          <button
            type="button"
            className={`batch-kpi-cell batch-kpi-button${!initialLoad && metrics.failed > 0 ? " metric-red" : " metric-zero"}`}
            onClick={() => onFilterJobs("failed")}
          >
            <span className="batch-kpi-label">
              <i className="kpi-dot" aria-hidden="true" />
              失败
            </span>
            <strong>{initialLoad ? "…" : metrics.failed}</strong>
            <small>需要检查的任务</small>
          </button>
        </section>
      </Card>
      <section className="dashboard-grid">
        <Card className="jobs-panel">
          <CardHeader className="section-header">
            <div>
              <CardTitle>最近任务</CardTitle>
              <CardDescription>最近 {DASHBOARD_RECENT_JOBS_LIMIT} 条任务摘要</CardDescription>
            </div>
            {jobs.length > 0 && <Button variant="ghost" size="sm" onClick={onShowAllJobs}>查看全部 →</Button>}
          </CardHeader>
          <CardContent className="jobs-content">
            {errors.jobs ? (
              <Alert message={errors.jobs} />
            ) : initialLoad ? (
              <LoadingJobs />
            ) : recentJobs.length ? (
              <ul className="job-list">
                {recentJobs.map((job, index) => (
                  <JobRow key={job.job_id} job={job} index={index} onOpen={openDownloadJob} />
                ))}
              </ul>
            ) : (
              <EmptyJobs />
            )}
          </CardContent>
        </Card>
        <Card className="control-panel">
          <CardHeader>
            <CardTitle>运行环境</CardTitle>
            <CardDescription>各组件分别报告自身状态</CardDescription>
          </CardHeader>
          <CardContent className="control-panel-content">
            <div className="dashboard-component-list">
              <div className="dashboard-component-link" data-tone={databaseReady ? "ok" : "error"}>
                <i className="dashboard-component-dot" aria-hidden="true" />
                <span className="dashboard-component-copy">
                  <span className="dashboard-component-name">SQLite</span>
                  <small className="dashboard-component-sub">
                    {databaseReady ? "本地数据库" : "数据库不可用"}
                  </small>
                </span>
                <span className="dashboard-component-right">
                  <span className="dashboard-component-state">{databaseReady ? "可用" : "异常"}</span>
                </span>
              </div>
              <div className="dashboard-component-link" data-tone={sidecarReady ? "ok" : "warn"}>
                <i className="dashboard-component-dot" aria-hidden="true" />
                <span className="dashboard-component-copy">
                  <span className="dashboard-component-name">Sidecar</span>
                  <small className="dashboard-component-sub">
                    {sidecarReady ? "任务处理服务" : "启动后可处理任务"}
                  </small>
                </span>
                <span className="dashboard-component-right">
                  <span className="dashboard-component-state">
                    {sidecarReady ? "运行中" : "未启动"}
                  </span>
                  {!sidecarReady && (
                    <Button
                      size="sm"
                      variant="outline"
                      className="dashboard-inline-action"
                      disabled={busy}
                      onClick={() => runSidecar("start_sidecar")}
                    >
                      {busy ? "启动中…" : "启动"}
                    </Button>
                  )}
                </span>
              </div>
              <div className="dashboard-component-link" data-tone={aria2?.found ? "ok" : "warn"}>
                <i className="dashboard-component-dot" aria-hidden="true" />
                <span className="dashboard-component-copy">
                  <span className="dashboard-component-name">aria2</span>
                  <small className="dashboard-component-sub">当前下载引擎</small>
                </span>
                <span className="dashboard-component-right">
                  <span className="dashboard-component-state">
                    {aria2?.found ? "已检测到" : "未检测到"}
                  </span>
                  {!aria2?.found && (
                    <Button
                      size="sm"
                      variant="outline"
                      className="dashboard-inline-action"
                      onClick={() => setPage("download-config")}
                    >
                      去配置
                    </Button>
                  )}
                </span>
              </div>
              <div className="dashboard-component-link" data-tone={nativeHostTone}>
                <i className="dashboard-component-dot" aria-hidden="true" />
                <span className="dashboard-component-copy">
                  <span className="dashboard-component-name">Native Host</span>
                  <small className="dashboard-component-sub">本地宿主注册状态</small>
                </span>
                <span className="dashboard-component-right">
                  <span className="dashboard-component-state">{nativeHostState.text}</span>
                  {nativeHostTone !== "ok" && (
                    <Button
                      size="sm"
                      variant="outline"
                      className="dashboard-inline-action"
                      onClick={() => openSettingsSection("extension")}
                    >
                      去配置
                    </Button>
                  )}
                </span>
              </div>
              <div className="dashboard-component-link" data-tone={wsTone}>
                <i className="dashboard-component-dot" aria-hidden="true" />
                <span className="dashboard-component-copy">
                  <span className="dashboard-component-name">Extension WebSocket</span>
                  <small className="dashboard-component-sub">浏览器扩展实时连接</small>
                </span>
                <span className="dashboard-component-right">
                  <span className="dashboard-component-state">{wsState.text}</span>
                  {wsTone !== "ok" && (
                    <Button
                      size="sm"
                      variant="outline"
                      className="dashboard-inline-action"
                      onClick={() => openSettingsSection("extension")}
                    >
                      去配置
                    </Button>
                  )}
                </span>
              </div>
              <div
                className="dashboard-component-link"
                data-tone={
                  bootstrap
                    ? bootstrap.ready && bootstrap.catalog_valid
                      ? "ok"
                      : "warn"
                    : "off"
                }
              >
                <i className="dashboard-component-dot" aria-hidden="true" />
                <span className="dashboard-component-copy">
                  <span className="dashboard-component-name">Core Bootstrap</span>
                  <small className="dashboard-component-sub">运行组件引导</small>
                </span>
                <span className="dashboard-component-right">
                  <span className="dashboard-component-state">
                    {bootstrap
                      ? bootstrap.ready && bootstrap.catalog_valid
                        ? "组件目录就绪"
                        : "需要检查"
                      : "状态未知"}
                  </span>
                  {!(bootstrap?.ready && bootstrap?.catalog_valid) && (
                    <Button
                      size="sm"
                      variant="outline"
                      className="dashboard-inline-action"
                      onClick={() => openSettingsSection("bootstrap")}
                    >
                      去检查
                    </Button>
                  )}
                </span>
              </div>
            </div>
            {(status.database_error || status.sidecar_error) && (
              <Alert message={status.database_error || status.sidecar_error} />
            )}
          </CardContent>
        </Card>
      </section>
    </>
  );
}
