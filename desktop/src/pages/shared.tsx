import { createContext, useContext } from "react";
import type { KeyboardEvent, MouseEvent, ReactElement, ReactNode } from "react";
import { Badge } from "../components/ui/badge";
import { Card } from "../components/ui/card";
import Icon from "../components/icon.tsx";
import type { IconName } from "../components/icon.tsx";
import type { JobSummary } from "../types/generated/index.ts";

export const statusLabels: Record<string, string> = {
  QUEUED: "排队中",
  VALIDATING: "校验中",
  METADATA_READY: "元数据就绪",
  TG_METADATA_SENDING: "推送元数据",
  TG_METADATA_SENT: "等待媒体推送",
  DOWNLOADING: "下载中",
  DOWNLOADED: "已下载",
  TG_MEDIA_UPLOADING: "推送中",
  COMPLETE: "已完成",
  AUTH_REQUIRED: "需要登录",
  FAILED: "失败",
  CANCELLED: "已取消",
  INTERRUPTED: "已中断",
};

export const tweetTypeLabels: Record<string, string> = {
  post: "原帖",
  reply: "回复",
  quote: "引用",
  retweet: "转发",
};

export function formatTime(value: string | null | undefined): string {
  if (!value) return "—";
  const date = new Date(value);
  return Number.isNaN(date.getTime())
    ? value
    : new Intl.DateTimeFormat("zh-CN", {
        month: "short",
        day: "numeric",
        hour: "2-digit",
        minute: "2-digit",
      }).format(date);
}

export const PageBannerContext = createContext<ReactNode>(null);

export interface PageHeaderProps {
  eyebrow?: ReactNode;
  title: ReactNode;
  description?: ReactNode;
  action?: ReactNode;
}

export function PageHeader({ eyebrow, title, description, action }: PageHeaderProps): ReactElement {
  const banner = useContext(PageBannerContext);
  return (
    <>
      <header className="topbar">
        <p className="breadcrumb">{eyebrow}</p>
        <div className="topbar-actions">{action}</div>
      </header>
      {banner}
      <div className="page-heading">
        <h1>{title}</h1>
        {description && <p className="page-description">{description}</p>}
      </div>
    </>
  );
}

export interface AlertProps {
  message: ReactNode;
}

export function Alert({ message }: AlertProps): ReactElement {
  return (
    <div className="widget-error" role="alert">
      <span>{message}</span>
    </div>
  );
}

// Re-exported so pages keep one import site; the classifier itself belongs with
// the other pure UI state helpers.
export { statusMessageClass } from "../lib/ui-state.ts";

export interface MetricCardProps {
  label: ReactNode;
  value: string | number;
  detail?: ReactNode;
  icon: IconName;
  accent?: string;
}

export function MetricCard({
  label,
  value,
  detail,
  icon,
  accent = "default",
}: MetricCardProps): ReactElement {
  const isZero = value === 0 || value === "0";
  return (
    <Card className={`metric-card metric-${accent}${isZero ? " metric-zero" : ""}`}>
      <div className="metric-top">
        <span>{label}</span>
        <span className="metric-icon">
          <Icon name={icon} size={15} />
        </span>
      </div>
      <strong>{value}</strong>
      <small>{detail}</small>
    </Card>
  );
}

export interface StatusRowProps {
  icon: IconName;
  label: ReactNode;
  detail?: ReactNode;
  ready?: boolean;
  showIcon?: boolean;
}

export function StatusRow({
  icon,
  label,
  detail,
  ready,
  showIcon = true,
}: StatusRowProps): ReactElement {
  return (
    <div
      className={`status-row ${ready ? "status-row-ready" : ""} ${showIcon ? "" : "status-row-no-icon"}`}
    >
      {showIcon && (
        <span className="status-icon" aria-hidden="true">
          <Icon name={icon} size={18} />
        </span>
      )}
      <div className="status-copy">
        <strong>{label}</strong>
        <span>{detail}</span>
      </div>
    </div>
  );
}

export type JobRowItem = JobSummary & { username?: string | null };

export interface JobRowProps {
  job: JobRowItem;
  onOpen?: (jobId: string, index: number) => void;
  index?: number;
}

export function JobRow({ job, onOpen, index = -1 }: JobRowProps): ReactElement {
  const errorText = job.last_error_code
    ? `${job.last_error_code}${job.last_error_message ? `：${job.last_error_message}` : ""}`
    : "";
  const typeLabel = tweetTypeLabels[job.tweet_type] || job.tweet_type || "推文";
  const subtitle = job.username ? `@${job.username} · ${typeLabel}` : typeLabel;
  const clickable = Boolean(onOpen);
  const handleOpen = (): void => {
    if (onOpen) onOpen(job.job_id, index);
  };
  const handleKeyDown = (event: KeyboardEvent<HTMLLIElement>): void => {
    if (!clickable) return;
    if (event.key === "Enter" || event.key === " ") {
      event.preventDefault();
      handleOpen();
    }
  };
  const tweetId = String(job.tweet_id || "").trim();
  const tweetUrl = tweetId ? `https://x.com/i/status/${encodeURIComponent(tweetId)}` : "";
  const handleOpenSource = (event: MouseEvent<HTMLButtonElement>): void => {
    event.stopPropagation();
    if (!tweetUrl) return;
    void import("@tauri-apps/api/core")
      .then(({ invoke }) => invoke("open_tweet_url", { url: tweetUrl }))
      .catch(() => {});
  };
  return (
    <li
      className={`job-row ${job.state === "FAILED" ? "job-row-failed" : ""}${clickable ? " job-row-clickable" : ""}`}
      role={clickable ? "button" : undefined}
      tabIndex={clickable ? 0 : undefined}
      onClick={clickable ? handleOpen : undefined}
      onKeyDown={clickable ? handleKeyDown : undefined}
    >
      <div className="job-main">
        <div className="job-title-line">
          <strong>
            Tweet <span className="job-tweet-id">{job.tweet_id}</span>
          </strong>
          {tweetUrl ? (
            <button
              type="button"
              className="download-job-source-link"
              title={`在浏览器查看${subtitle} (${tweetUrl})`}
              onClick={handleOpenSource}
            >
              <span>{subtitle}</span>
              <Icon name="externalLink" size={12} />
            </button>
          ) : (
            <span className="job-subtitle-inline" title={`${job.job_id} · ${typeLabel}`}>{subtitle}</span>
          )}
        </div>
        {errorText && (
          <small className="job-error" title={errorText}>
            {errorText}
          </small>
        )}
      </div>
      <time className="job-time" dateTime={job.created_at}>
        {formatTime(job.created_at)}
      </time>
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
      {clickable && (
        <span className="job-row-chevron" aria-hidden="true">
          ›
        </span>
      )}
    </li>
  );
}

export interface EmptyStateProps {
  icon?: IconName;
  title: ReactNode;
  detail?: ReactNode;
}

export function EmptyState({ icon = "archive", title, detail }: EmptyStateProps): ReactElement {
  return (
    <div className="empty-jobs">
      <div className="empty-icon" aria-hidden="true">
        <Icon name={icon} size={22} />
      </div>
      <strong>{title}</strong>
      <span>{detail}</span>
    </div>
  );
}

export function EmptyJobs(): ReactElement {
  return (
    <EmptyState
      icon="archive"
      title="还没有归档任务"
      detail="从浏览器提交一个 Tweet 后，任务会显示在这里。"
    />
  );
}

export function LoadingJobs(): ReactElement {
  return (
    <div className="empty-jobs" aria-label="正在加载任务">
      <div className="skeleton skeleton-icon" />
      <div className="skeleton skeleton-title" />
      <div className="skeleton skeleton-copy" />
    </div>
  );
}

export interface PathDisplayProps {
  label: ReactNode;
  value: string;
}

export function PathDisplay({ label, value }: PathDisplayProps): ReactElement {
  return (
    <div className="path-block">
      <span className="field-label">{label}</span>
      <div className="path-display">
        <Icon name="folder" size={16} />
        <code title={value}>{value}</code>
      </div>
    </div>
  );
}
