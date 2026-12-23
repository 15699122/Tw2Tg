import { invoke } from "@tauri-apps/api/core";
import type {
  EnqueueReconcileRetryResult,
  ReconcileDesktopJsonRequest,
  ReconcileExportDetectedEvent,
  ReconcileIssueDto,
  ReconcileOverviewDto,
  ReconcileReport,
  ReconcileRetryCandidate,
  ReconcileRunSummary,
  ReconcileWatchConfig,
  ReconcileWatchScanResult,
  ReconcileWatchStatus,
} from "../types/generated/index.ts";

export type ReconcileIssueType =
  | "missing"
  | "partial_album"
  | "duplicate"
  | "orphan_remote"
  | "missing_local";

export type ReconcileResolution = "open" | "queued_retry" | "ignored" | "resolved";

export const ISSUE_TYPES: readonly ReconcileIssueType[] = [
  "missing",
  "partial_album",
  "duplicate",
  "orphan_remote",
  "missing_local",
];

export const ISSUE_TYPE_LABELS: Record<ReconcileIssueType, string> = {
  missing: "漏传",
  partial_album: "残缺相册",
  duplicate: "重复上传",
  orphan_remote: "远端孤儿",
  missing_local: "本地巡检",
};

export const RESOLUTION_LABELS: Record<ReconcileResolution, string> = {
  open: "待处理",
  queued_retry: "已入队补传",
  ignored: "已忽略",
  resolved: "已解决",
};

export interface ListReconcileIssuesParams {
  runId: number;
  issueType?: string | null;
  resolution?: string | null;
}

export interface ExportReconcileReportParams {
  runId: number;
  format: string;
  outputPath: string;
}

export interface SubscribeNativeDragDropOptions {
  onDropPaths?: (paths: string[]) => void;
  onHoverChange?: (hovering: boolean) => void;
}

export interface ParsedMissingPayload {
  kind: "missing";
  expectedCount: number;
  missingMediaAssetIds: number[];
  reason: "all_deleted_remote" | "never_delivered";
  reasonLabel: string;
}

export interface ParsedPartialAlbumPayload {
  kind: "partial_album";
  expectedCount: number;
  activeCount: number;
  missingMediaAssetIds: number[];
  presentMessageIds: number[];
}

export interface ParsedDuplicatePayload {
  kind: "duplicate";
  expectedCount: number;
  remoteCount: number;
  keepMessageIds: number[];
  duplicateMessageIds: number[];
}

export interface ParsedOrphanRemotePayload {
  kind: "orphan_remote";
  messageIds: number[];
  parsedTweetId: string | null;
  dateUnix: number | null;
  mediaCount: number;
  captionExcerpt: string | null;
}

export interface ParsedMissingLocalPayload {
  kind: "missing_local";
  mediaAssetId: number | null;
  mediaIndex: number | null;
  localRelPath: string | null;
  localState: "corrupted" | "missing";
  localStateLabel: string;
}

export interface ParsedUnknownPayload {
  kind: "unknown";
  raw: Record<string, unknown>;
}

export type ParsedIssuePayload =
  | ParsedMissingPayload
  | ParsedPartialAlbumPayload
  | ParsedDuplicatePayload
  | ParsedOrphanRemotePayload
  | ParsedMissingLocalPayload
  | ParsedUnknownPayload;

export interface IssuePayloadContainer {
  issue_type?: string | null;
  payload?: unknown;
}

export interface RetrySelectionItem extends IssuePayloadContainer {
  id?: number | string | null;
  tweet_id?: string | null;
}

export interface RetrySelectionSummary {
  issueCount: number;
  tweetCount: number;
  mediaCount: number;
  issueIds: number[];
}

export function reconcileFromDesktopJson(request: ReconcileDesktopJsonRequest): Promise<ReconcileReport> {
  return invoke<ReconcileReport>("reconcile_from_desktop_json", { request });
}

export function listReconcileRuns(limit = 30): Promise<ReconcileRunSummary[]> {
  return invoke<ReconcileRunSummary[]>("list_reconcile_runs", { limit });
}

export function listReconcileIssues({
  runId,
  issueType = null,
  resolution = null,
}: ListReconcileIssuesParams): Promise<ReconcileIssueDto[]> {
  return invoke<ReconcileIssueDto[]>("list_reconcile_issues", {
    runId,
    issueType: issueType || null,
    resolution: resolution || null,
  });
}

export function updateReconcileIssueResolution(
  issueIds: number[],
  resolution: string,
): Promise<number> {
  return invoke<number>("update_reconcile_issue_resolution", { issueIds, resolution });
}

export function exportReconcileReport({
  runId,
  format,
  outputPath,
}: ExportReconcileReportParams): Promise<string> {
  return invoke<string>("export_reconcile_report", { runId, format, outputPath });
}

export function getReconcileRetryPlan(
  runId: number,
  issueIds: number[] | null = null,
): Promise<ReconcileRetryCandidate[]> {
  return invoke<ReconcileRetryCandidate[]>("get_reconcile_retry_plan", {
    runId,
    issueIds: Array.isArray(issueIds) && issueIds.length > 0 ? issueIds : null,
  });
}

export function getReconcileOverview(): Promise<ReconcileOverviewDto> {
  return invoke<ReconcileOverviewDto>("get_reconcile_overview");
}

export function enqueueReconcileRetryJobs(
  runId: number,
  issueIds: number[] | null = null,
): Promise<EnqueueReconcileRetryResult> {
  return invoke<EnqueueReconcileRetryResult>("enqueue_reconcile_retry_jobs", {
    runId,
    issueIds: Array.isArray(issueIds) && issueIds.length > 0 ? issueIds : null,
  });
}

export function getReconcileWatchStatus(): Promise<ReconcileWatchStatus> {
  return invoke<ReconcileWatchStatus>("get_reconcile_watch_status");
}

export function updateReconcileWatchConfig(
  config: ReconcileWatchConfig,
): Promise<ReconcileWatchStatus> {
  return invoke<ReconcileWatchStatus>("update_reconcile_watch_config", { config });
}

export function scanReconcileWatchDirNow(): Promise<ReconcileWatchScanResult> {
  return invoke<ReconcileWatchScanResult>("scan_reconcile_watch_dir_now");
}

export async function listenReconcileExportDetected(
  handler: (payload: ReconcileExportDetectedEvent | null) => void,
): Promise<() => void> {
  try {
    const { listen } = await import("@tauri-apps/api/event");
    return await listen<ReconcileExportDetectedEvent>("reconcile:export-detected", (event) => {
      handler(event?.payload ?? null);
    });
  } catch {
    return () => {};
  }
}

export async function subscribeNativeDragDrop({
  onDropPaths,
  onHoverChange,
}: SubscribeNativeDragDropOptions): Promise<() => void> {
  try {
    const { getCurrentWebview } = await import("@tauri-apps/api/webview");
    const webview = getCurrentWebview();
    return await webview.onDragDropEvent((event) => {
      const payload = event?.payload;
      if (!payload) return;
      if (payload.type === "over" || payload.type === "enter") {
        onHoverChange?.(true);
      } else if (payload.type === "leave") {
        onHoverChange?.(false);
      } else if (payload.type === "drop") {
        onHoverChange?.(false);
        const paths = Array.isArray(payload.paths) ? payload.paths : [];
        if (paths.length > 0) {
          onDropPaths?.(paths);
        }
      } else {
        onHoverChange?.(false);
      }
    });
  } catch {
    return () => {};
  }
}

function asObject(value: unknown): Record<string, unknown> {
  if (value && typeof value === "object" && !Array.isArray(value)) {
    return value as Record<string, unknown>;
  }
  return {};
}

function asNumberArray(value: unknown): number[] {
  if (!Array.isArray(value)) return [];
  return value.map((item) => Number(item)).filter((num) => Number.isFinite(num));
}

function asNonNegInt(value: unknown, fallback = 0): number {
  const num = Number(value);
  return Number.isFinite(num) && num >= 0 ? Math.trunc(num) : fallback;
}

function asOptionalString(value: unknown): string | null {
  if (typeof value !== "string") return null;
  const trimmed = value.trim();
  return trimmed ? trimmed : null;
}

export function parseMissingPayload(raw: unknown): ParsedMissingPayload {
  const obj = asObject(raw);
  const reason = obj.reason === "all_deleted_remote" ? "all_deleted_remote" : "never_delivered";
  return {
    kind: "missing",
    expectedCount: asNonNegInt(obj.expected_count, 0),
    missingMediaAssetIds: asNumberArray(obj.missing_media_asset_ids),
    reason,
    reasonLabel: reason === "all_deleted_remote" ? "远端已全删" : "从未投递",
  };
}

export function parsePartialAlbumPayload(raw: unknown): ParsedPartialAlbumPayload {
  const obj = asObject(raw);
  return {
    kind: "partial_album",
    expectedCount: asNonNegInt(obj.expected_count, 0),
    activeCount: asNonNegInt(obj.active_count, 0),
    missingMediaAssetIds: asNumberArray(obj.missing_media_asset_ids),
    presentMessageIds: asNumberArray(obj.present_message_ids),
  };
}

export function parseDuplicatePayload(raw: unknown): ParsedDuplicatePayload {
  const obj = asObject(raw);
  return {
    kind: "duplicate",
    expectedCount: asNonNegInt(obj.expected_count, 0),
    remoteCount: asNonNegInt(obj.remote_count, 0),
    keepMessageIds: asNumberArray(obj.keep_message_ids),
    duplicateMessageIds: asNumberArray(obj.duplicate_message_ids),
  };
}

export function parseOrphanRemotePayload(raw: unknown): ParsedOrphanRemotePayload {
  const obj = asObject(raw);
  const dateUnix = Number(obj.date_unix);
  return {
    kind: "orphan_remote",
    messageIds: asNumberArray(obj.message_ids),
    parsedTweetId: asOptionalString(obj.parsed_tweet_id),
    dateUnix: Number.isFinite(dateUnix) && dateUnix > 0 ? dateUnix : null,
    mediaCount: asNonNegInt(obj.media_count, 0),
    captionExcerpt: asOptionalString(obj.caption_excerpt),
  };
}

export function parseMissingLocalPayload(raw: unknown): ParsedMissingLocalPayload {
  const obj = asObject(raw);
  const localState = obj.local_state === "corrupted" ? "corrupted" : "missing";
  const mediaAssetId = Number(obj.media_asset_id);
  const mediaIndex = Number(obj.media_index);
  return {
    kind: "missing_local",
    mediaAssetId: Number.isFinite(mediaAssetId) ? mediaAssetId : null,
    mediaIndex: Number.isFinite(mediaIndex) ? mediaIndex : null,
    localRelPath: asOptionalString(obj.local_rel_path),
    localState,
    localStateLabel: localState === "corrupted" ? "0 字节损坏" : "磁盘缺失",
  };
}

export function parseIssuePayload(issue: IssuePayloadContainer | null | undefined): ParsedIssuePayload {
  const issueType = issue?.issue_type || "";
  const payload = issue?.payload;
  switch (issueType) {
    case "missing":
      return parseMissingPayload(payload);
    case "partial_album":
      return parsePartialAlbumPayload(payload);
    case "duplicate":
      return parseDuplicatePayload(payload);
    case "orphan_remote":
      return parseOrphanRemotePayload(payload);
    case "missing_local":
      return parseMissingLocalPayload(payload);
    default:
      return { kind: "unknown", raw: asObject(payload) };
  }
}

export function formatReconcileError(rawError: unknown): string {
  const raw = String(rawError || "").trim();
  if (!raw) return "对账执行失败，请稍后重试。";
  const lower = raw.toLowerCase();
  if (lower.includes("chat id mismatch") || lower.includes("chat_id mismatch")) {
    return `导出文件的频道 ID 与当前配置的目标频道不一致（${raw}）。请确认导出的是正确的归档频道，或在“高级选项”中临时覆盖期望 Chat ID。`;
  }
  if (lower.includes("chats.list") || lower.includes("full account")) {
    return `检测到全账号导出备份但未匹配到当前目标频道（${raw}）。建议直接进入目标频道单独导出 result.json。`;
  }
  if (lower.includes("invalid json") || lower.includes("parse") || lower.includes("eof")) {
    return `result.json 文件格式无效或尚未导出完成（${raw}）。请确认选择了“Machine-readable JSON”并等待 Telegram Desktop 导出完毕。`;
  }
  if (lower.includes("permission") || lower.includes("access is denied") || lower.includes("无权限")) {
    return `无法读取目标文件或目录（${raw}）。请检查文件夹访问权限。`;
  }
  if (lower.includes("chat_id is not configured")) {
    return "尚未配置目标 Telegram Chat ID。请先前往 Telegram 页面完成频道配置，或在下方“高级选项”中手动填入。";
  }
  return raw;
}

export function summarizeRetrySelection(
  issues: readonly RetrySelectionItem[] | null | undefined,
): RetrySelectionSummary {
  const retryable = (issues || []).filter(
    (item) => item?.issue_type === "missing" || item?.issue_type === "partial_album",
  );
  const tweetSet = new Set<string>();
  let mediaCount = 0;
  for (const item of retryable) {
    if (item.tweet_id) tweetSet.add(item.tweet_id);
    const parsed = parseIssuePayload(item);
    if (parsed.kind === "missing" || parsed.kind === "partial_album") {
      mediaCount += parsed.missingMediaAssetIds.length || Math.max(1, parsed.expectedCount);
    }
  }
  return {
    issueCount: retryable.length,
    tweetCount: tweetSet.size,
    mediaCount,
    issueIds: retryable
      .map((item) => Number(item.id))
      .filter((id) => Number.isFinite(id)),
  };
}

export function formatMiddleEllipsisPath(filePath: unknown, maxLength = 48): string {
  const raw = String(filePath || "").trim();
  if (!raw || raw.length <= maxLength) return raw;
  const sep = raw.includes("\\") ? "\\" : "/";
  const parts = raw.split(/[\\/]+/).filter(Boolean);
  if (parts.length >= 3) {
    const root = raw.startsWith("/") ? `/${parts[0]}` : parts[0];
    const tailTwo = `${parts[parts.length - 2]}${sep}${parts[parts.length - 1]}`;
    const candidateTwo = `${root}${sep}...${sep}${tailTwo}`;
    if (candidateTwo.length <= maxLength) {
      return candidateTwo;
    }
    const fileName = parts[parts.length - 1];
    const tailOne = `${sep}...${sep}${fileName}`;
    const headBudget = maxLength - tailOne.length;
    if (headBudget >= root.length) {
      const prefix = raw.slice(0, headBudget).replace(/[\\/]+$/, "");
      return `${prefix}${tailOne}`;
    }
    if (fileName.length + 4 <= maxLength) {
      return `...${sep}${fileName}`;
    }
  }
  const keepTail = Math.max(12, Math.floor((maxLength - 3) * 0.55));
  const keepHead = Math.max(4, maxLength - 3 - keepTail);
  return `${raw.slice(0, keepHead)}...${raw.slice(-keepTail)}`;
}
