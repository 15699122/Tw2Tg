import { createContext, useContext } from "react";
import { Badge } from "../components/ui/badge";
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "../components/ui/card";
import Icon from "../components/icon.jsx";

export const statusLabels = { QUEUED: "排队中", VALIDATING: "校验中", METADATA_READY: "元数据就绪", DOWNLOADING: "下载中", DOWNLOADED: "已下载", COMPLETE: "已完成", FAILED: "失败", CANCELLED: "已取消", INTERRUPTED: "已中断" };
export const tweetTypeLabels = { post: "原帖", reply: "回复", quote: "引用", retweet: "转发" };
export function formatTime(value) { if (!value) return "—"; const date = new Date(value); return Number.isNaN(date.getTime()) ? value : new Intl.DateTimeFormat("zh-CN", { month: "short", day: "numeric", hour: "2-digit", minute: "2-digit" }).format(date); }
export const PageBannerContext = createContext(null);
export function PageHeader({ eyebrow, title, description, action }) { const banner = useContext(PageBannerContext); return <><header className="topbar"><p className="breadcrumb">{eyebrow}</p><div className="topbar-actions">{action}</div></header>{banner}<div className="page-heading"><h1>{title}</h1>{description && <p className="page-description">{description}</p>}</div></>; }
export function Alert({ message }) { return <div className="widget-error" role="alert"><span>{message}</span></div>; }
// Re-exported so pages keep one import site; the classifier itself belongs with
// the other pure UI state helpers.
export { statusMessageClass } from "../lib/ui-state.ts";
export function MetricCard({ label, value, detail, icon, accent = "default" }) {
  const isZero = value === 0 || value === "0";
  return <Card className={`metric-card metric-${accent}${isZero ? " metric-zero" : ""}`}><div className="metric-top"><span>{label}</span><span className="metric-icon"><Icon name={icon} size={15} /></span></div><strong>{value}</strong><small>{detail}</small></Card>;
}
export function StatusRow({ icon, label, detail, ready, showIcon = true }) { return <div className={`status-row ${ready ? "status-row-ready" : ""} ${showIcon ? "" : "status-row-no-icon"}`}>{showIcon && <span className="status-icon" aria-hidden="true"><Icon name={icon} size={18} /></span>}<div className="status-copy"><strong>{label}</strong><span>{detail}</span></div></div>; }
export function JobRow({ job, onOpen, index = -1 }) {
  const errorText = job.last_error_code ? `${job.last_error_code}${job.last_error_message ? `：${job.last_error_message}` : ""}` : "";
  const typeLabel = tweetTypeLabels[job.tweet_type] || job.tweet_type || "推文";
  const subtitle = job.username ? `@${job.username} · ${typeLabel}` : typeLabel;
  const clickable = Boolean(onOpen);
  const handleOpen = () => { if (onOpen) onOpen(job.job_id, index); };
  const handleKeyDown = (event) => {
    if (!clickable) return;
    if (event.key === "Enter" || event.key === " ") {
      event.preventDefault();
      handleOpen();
    }
  };
  return <li className={`job-row ${job.state === "FAILED" ? "job-row-failed" : ""}${clickable ? " job-row-clickable" : ""}`} role={clickable ? "button" : undefined} tabIndex={clickable ? 0 : undefined} onClick={clickable ? handleOpen : undefined} onKeyDown={clickable ? handleKeyDown : undefined}><div className="job-main"><strong>Tweet <span className="job-tweet-id">{job.tweet_id}</span></strong><span title={`${job.job_id} · ${typeLabel}`}>{subtitle}</span>{errorText && <small className="job-error" title={errorText}>{errorText}</small>}</div><time className="job-time" dateTime={job.created_at}>{formatTime(job.created_at)}</time><Badge variant={job.state === "COMPLETE" ? "success" : job.state === "FAILED" ? "destructive" : job.state === "DOWNLOADING" ? "warning" : "secondary"}><i className="status-pulse" aria-hidden="true" />{statusLabels[job.state] || job.state}</Badge>{clickable && <span className="job-row-chevron" aria-hidden="true">›</span>}</li>;
}
export function EmptyState({ icon = "archive", title, detail }) { return <div className="empty-jobs"><div className="empty-icon" aria-hidden="true"><Icon name={icon} size={22} /></div><strong>{title}</strong><span>{detail}</span></div>; }
export function EmptyJobs() { return <EmptyState icon="archive" title="还没有归档任务" detail="从浏览器提交一个 Tweet 后，任务会显示在这里。" />; }
export function LoadingJobs() { return <div className="empty-jobs" aria-label="正在加载任务"><div className="skeleton skeleton-icon" /><div className="skeleton skeleton-title" /><div className="skeleton skeleton-copy" /></div>; }
export function PathDisplay({ label, value }) { return <div className="path-block"><span className="field-label">{label}</span><div className="path-display"><Icon name="folder" size={16} /><code title={value}>{value}</code></div></div>; }
