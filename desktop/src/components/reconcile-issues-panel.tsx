import { useEffect, useMemo, useRef, useState } from "react";
import type { ReactElement } from "react";
import { invoke } from "@tauri-apps/api/core";
import { applyRangeSelection } from "../lib/range-selection.ts";
import { Badge } from "./ui/badge";
import type { BadgeVariant } from "./ui/badge";
import { Button } from "./ui/button";
import { Card, CardContent, CardHeader, CardTitle } from "./ui/card";
import Icon from "./icon.tsx";
import { EmptyState } from "../pages/shared.tsx";
import {
  ISSUE_TYPE_LABELS,
  RESOLUTION_LABELS,
  parseIssuePayload,
  summarizeRetrySelection,
} from "../lib/reconcile-api.ts";
import type {
  ReconcileIssueType,
  ReconcileResolution,
  RetrySelectionSummary,
} from "../lib/reconcile-api.ts";
import type { ReconcileIssueDto, ReconcileIssueItem } from "../types/generated/index.ts";

const PAGE_SIZE = 50;

export type ReconcileTabKey = "all" | ReconcileIssueType;
export type ReconcileDisplayIssue = ReconcileIssueDto | ReconcileIssueItem;

interface TabDef {
  key: ReconcileTabKey;
  label: string;
}

const TABS: readonly TabDef[] = [
  { key: "all", label: "全部" },
  { key: "missing", label: "漏传" },
  { key: "partial_album", label: "残缺相册" },
  { key: "duplicate", label: "重复上传" },
  { key: "orphan_remote", label: "远端孤儿" },
  { key: "missing_local", label: "本地巡检" },
];

const DRY_RUN_TOOLTIP = "请先正式执行对账后再处理差异";

function formatUnixDate(unix: number | null | undefined): string {
  if (!unix) return "—";
  const d = new Date(unix * 1000);
  if (Number.isNaN(d.getTime())) return "—";
  return new Intl.DateTimeFormat("zh-CN", {
    year: "numeric",
    month: "2-digit",
    day: "2-digit",
    hour: "2-digit",
    minute: "2-digit",
  }).format(d);
}

function resolutionBadgeVariant(resolution: string): BadgeVariant {
  switch (resolution) {
    case "resolved":
      return "success";
    case "queued_retry":
      return "warning";
    case "ignored":
      return "secondary";
    default:
      return "destructive";
  }
}

function issueTypeLabel(issueType: string): string {
  if (issueType in ISSUE_TYPE_LABELS) {
    return ISSUE_TYPE_LABELS[issueType as ReconcileIssueType];
  }
  return issueType;
}

function resolutionLabel(resolution: string): string {
  if (resolution in RESOLUTION_LABELS) {
    return RESOLUTION_LABELS[resolution as ReconcileResolution];
  }
  return resolution;
}

async function copyText(value: string | null | undefined): Promise<boolean> {
  const text = String(value || "").trim();
  if (!text) return false;
  try {
    await invoke("copy_text_to_clipboard", { text });
    return true;
  } catch {
    try {
      await navigator.clipboard.writeText(text);
      return true;
    } catch {
      return false;
    }
  }
}

export interface ReconcileIssuesPanelProps {
  issues: readonly ReconcileDisplayIssue[];
  totalBatchIssues?: number;
  activeTab: string;
  onSelectTab: (tab: ReconcileTabKey) => void;
  resolutionFilter: string;
  onSelectResolutionFilter: (resolution: string) => void;
  isDryRun: boolean;
  busy: boolean;
  queueIsRateLimited: boolean;
  rateLimitResumeAt?: string | null;
  onEnqueueRetry: (issueIds: number[]) => void | Promise<void>;
  onUpdateResolution: (issueIds: number[], resolution: string) => void | Promise<void>;
}

export default function ReconcileIssuesPanel({
  issues,
  totalBatchIssues = 0,
  activeTab,
  onSelectTab,
  resolutionFilter,
  onSelectResolutionFilter,
  isDryRun,
  busy,
  queueIsRateLimited,
  rateLimitResumeAt,
  onEnqueueRetry,
  onUpdateResolution,
}: ReconcileIssuesPanelProps): ReactElement {
  const [searchQuery, setSearchQuery] = useState("");
  const [page, setPage] = useState(0);
  const [selectedIds, setSelectedIds] = useState<Set<number>>(() => new Set());
  const [copiedKey, setCopiedKey] = useState("");
  const [confirmRetryIssues, setConfirmRetryIssues] = useState<RetrySelectionSummary | null>(null);

  const tabCounts = useMemo<Record<ReconcileTabKey, number>>(() => {
    const counts: Record<ReconcileTabKey, number> = {
      all: 0,
      missing: 0,
      partial_album: 0,
      duplicate: 0,
      orphan_remote: 0,
      missing_local: 0,
    };
    for (const item of issues || []) {
      const res = item.resolution || "open";
      if (resolutionFilter !== "all" && res !== resolutionFilter) continue;
      counts.all += 1;
      if (item.issue_type in counts && item.issue_type !== "all") {
        counts[item.issue_type as ReconcileIssueType] += 1;
      }
    }
    return counts;
  }, [issues, resolutionFilter]);

  const filteredIssues = useMemo(() => {
    const q = searchQuery.trim().toLowerCase();
    return (issues || []).filter((item) => {
      const res = item.resolution || "open";
      if (resolutionFilter !== "all" && res !== resolutionFilter) return false;
      if (activeTab !== "all" && item.issue_type !== activeTab) return false;
      if (!q) return true;
      if (item.tweet_id && String(item.tweet_id).toLowerCase().includes(q)) return true;
      const parsed = parseIssuePayload(item);
      if (parsed.kind === "missing_local" && parsed.localRelPath?.toLowerCase().includes(q)) {
        return true;
      }
      if (parsed.kind === "orphan_remote") {
        if (parsed.parsedTweetId?.toLowerCase().includes(q)) return true;
        if (parsed.captionExcerpt?.toLowerCase().includes(q)) return true;
        if (parsed.messageIds.some((id) => String(id).includes(q))) return true;
      }
      if (parsed.kind === "duplicate") {
        if (parsed.duplicateMessageIds.some((id) => String(id).includes(q))) return true;
      }
      return false;
    });
  }, [issues, resolutionFilter, activeTab, searchQuery]);

  useEffect(() => {
    setPage(0);
    setSelectedIds(new Set());
  }, [activeTab, resolutionFilter, searchQuery, issues]);

  const totalPages = Math.max(1, Math.ceil(filteredIssues.length / PAGE_SIZE));
  const safePage = Math.min(page, totalPages - 1);
  const pageItems = filteredIssues.slice(safePage * PAGE_SIZE, (safePage + 1) * PAGE_SIZE);

  const selectedList = useMemo(
    () => filteredIssues.filter((item) => item.id != null && selectedIds.has(item.id)),
    [filteredIssues, selectedIds],
  );
  const selectedRetrySummary = useMemo(
    () => summarizeRetrySelection(selectedList),
    [selectedList],
  );

  const allPageSelected =
    pageItems.length > 0 && pageItems.every((item) => item.id != null && selectedIds.has(item.id));

  const toggleSelectAllPage = () => {
    setSelectedIds((prev) => {
      const next = new Set(prev);
      if (allPageSelected) {
        for (const item of pageItems) {
          if (item.id != null) next.delete(item.id);
        }
      } else {
        for (const item of pageItems) {
          if (item.id != null) next.add(item.id);
        }
      }
      return next;
    });
  };

  const selectionAnchorRef = useRef<number | null>(null);
  const shiftKeyRef = useRef(false);

  useEffect(() => {
    selectionAnchorRef.current = null;
  }, [safePage, filteredIssues]);

  const toggleSelectOne = (id: number | null | undefined, shiftKey = false) => {
    if (id == null) return;
    const orderedIds = pageItems
      .map((item) => item.id)
      .filter((itemId): itemId is number => itemId != null);
    setSelectedIds((prev) => {
      const result = applyRangeSelection({
        orderedIds,
        selectedIds: prev,
        anchorId: selectionAnchorRef.current,
        targetId: id,
        shiftKey,
      });
      selectionAnchorRef.current = result.nextAnchorId;
      return result.selectedIds;
    });
  };

  const handleCopy = async (key: string, text: string) => {
    if (await copyText(text)) {
      setCopiedKey(key);
      window.setTimeout(() => {
        setCopiedKey((curr) => (curr === key ? "" : curr));
      }, 1800);
    }
  };

  const handleOpenTweetFolder = async (tweetId: string | null | undefined) => {
    if (!tweetId) return;
    try {
      await invoke("open_archived_tweet_folder", { tweetId });
    } catch {
      // ignore if folder unavailable
    }
  };

  const openConfirmRetry = (itemsToRetry: readonly ReconcileDisplayIssue[]) => {
    if (isDryRun) return;
    const summary = summarizeRetrySelection(itemsToRetry);
    if (summary.issueCount === 0) return;
    setConfirmRetryIssues(summary);
  };

  const confirmAndEnqueue = () => {
    if (!confirmRetryIssues) return;
    const ids = confirmRetryIssues.issueIds;
    setConfirmRetryIssues(null);
    void onEnqueueRetry(ids);
  };

  const selectedNumericIds = selectedList
    .map((item) => item.id)
    .filter((id): id is number => typeof id === "number" && Number.isFinite(id));

  const hasAnyIssuesOverall = (issues || []).length > 0 || totalBatchIssues > 0;

  return (
    <Card className="reconcile-issues-card">
      <CardHeader>
        <div className="reconcile-issues-header">
          <CardTitle>差异明细与处置</CardTitle>
          <div className="reconcile-tabs" role="tablist" aria-label="差异分类">
            {TABS.map((tab) => (
              <button
                key={tab.key}
                type="button"
                role="tab"
                aria-selected={activeTab === tab.key}
                className={`reconcile-tab ${activeTab === tab.key ? "reconcile-tab-active" : ""}`}
                onClick={() => onSelectTab(tab.key)}
              >
                <span>{tab.label}</span>
                <span className="reconcile-tab-count">{tabCounts[tab.key] ?? 0}</span>
              </button>
            ))}
          </div>
        </div>
      </CardHeader>

      <CardContent className="reconcile-issues-body">
        <div className="reconcile-toolbar">
          <div className="reconcile-toolbar-filters">
            <label className="reconcile-inline-label" htmlFor="reconcile-res-filter">
              处理状态
            </label>
            <select
              id="reconcile-res-filter"
              value={resolutionFilter}
              onChange={(e) => onSelectResolutionFilter(e.target.value)}
            >
              <option value="open">待处理</option>
              <option value="queued_retry">已入队补传</option>
              <option value="ignored">已忽略</option>
              <option value="resolved">已解决</option>
              <option value="all">全部状态</option>
            </select>

            <div className="logs-search-field reconcile-search-box">
              <Icon name="search" size={14} />
              <input
                type="text"
                placeholder="按 tweet_id、路径或消息 ID 筛选…"
                value={searchQuery}
                onChange={(e) => setSearchQuery(e.target.value)}
              />
            </div>
          </div>

          <div className="reconcile-batch-actions">
            <Button
              size="sm"
              disabled={isDryRun || busy || selectedRetrySummary.issueCount === 0}
              title={isDryRun ? DRY_RUN_TOOLTIP : "将选中的漏传/残缺相册推文注入现有推送队列"}
              onClick={() => openConfirmRetry(selectedList)}
            >
              <Icon name="refresh" size={14} />
              一键补传选中项 ({selectedRetrySummary.issueCount})
            </Button>
            <Button
              variant="outline"
              size="sm"
              disabled={isDryRun || busy || selectedNumericIds.length === 0}
              title={isDryRun ? DRY_RUN_TOOLTIP : "将选中项标记为已忽略"}
              onClick={() => onUpdateResolution(selectedNumericIds, "ignored")}
            >
              标记已忽略
            </Button>
            <Button
              variant="outline"
              size="sm"
              disabled={isDryRun || busy || selectedNumericIds.length === 0}
              title={isDryRun ? DRY_RUN_TOOLTIP : "将选中项标记为已解决"}
              onClick={() => onUpdateResolution(selectedNumericIds, "resolved")}
            >
              标记已解决
            </Button>
            <Button
              variant="outline"
              size="sm"
              disabled={isDryRun || busy || selectedNumericIds.length === 0}
              title={isDryRun ? DRY_RUN_TOOLTIP : "将选中项恢复为待处理"}
              onClick={() => onUpdateResolution(selectedNumericIds, "open")}
            >
              恢复待处理
            </Button>
          </div>
        </div>

        {confirmRetryIssues && (
          <div className="reconcile-confirm-box" role="dialog" aria-label="确认一键补传">
            <div className="reconcile-confirm-copy">
              <strong>确认注入补传队列？</strong>
              <p>
                即将为 <strong>{confirmRetryIssues.tweetCount}</strong> 条推文（预计{" "}
                <strong>{confirmRetryIssues.mediaCount}</strong> 个缺失媒体资产）创建补传任务。
                本地磁盘缺失或 0 字节文件将自动跳过，已成功投递的媒体不会重复发送。
              </p>
              {queueIsRateLimited && (
                <p className="reconcile-confirm-warn">
                  当前队列处于限流暂停期
                  {rateLimitResumeAt ? `（预计恢复：${rateLimitResumeAt}）` : ""}
                  ，新注入的任务将安静排队等待恢复，不会触发额外 429 限流。
                </p>
              )}
            </div>
            <div className="reconcile-confirm-actions">
              <Button size="sm" onClick={confirmAndEnqueue} disabled={busy}>
                确认补传
              </Button>
              <Button
                variant="outline"
                size="sm"
                onClick={() => setConfirmRetryIssues(null)}
              >
                取消
              </Button>
            </div>
          </div>
        )}

        {!hasAnyIssuesOverall ? (
          <EmptyState
            icon="check"
            title="频道与本地归档已一一对应"
            detail="当前批次未发现漏传、残缺相册、重复上传、远端孤儿或本地文件异常。"
          />
        ) : filteredIssues.length === 0 ? (
          <div className="reconcile-empty-wrap">
            <EmptyState
              icon="search"
              title={
                resolutionFilter === "open"
                  ? "当前筛选条件下无待处理项"
                  : "当前筛选条件下无匹配项"
              }
              detail={
                totalBatchIssues > 0 && resolutionFilter !== "all"
                  ? `当前批次共记录 ${totalBatchIssues} 条差异，可切换至「全部状态」查看历史处理记录。`
                  : "可以切换上方分类标签、调整处理状态筛选或清空搜索关键词。"
              }
            />
            {(resolutionFilter !== "all" || activeTab !== "all" || searchQuery.trim() !== "") && (
              <Button
                variant="outline"
                size="sm"
                onClick={() => {
                  if (resolutionFilter !== "all") onSelectResolutionFilter("all");
                  if (activeTab !== "all") onSelectTab("all");
                  if (searchQuery) setSearchQuery("");
                }}
              >
                {resolutionFilter !== "all" ? "查看全部状态" : "重置筛选条件"}
              </Button>
            )}
          </div>
        ) : (
          <>
            <div className="reconcile-select-bar">
              <label className="reconcile-check-label">
                <input
                  type="checkbox"
                  checked={allPageSelected}
                  onChange={toggleSelectAllPage}
                  disabled={isDryRun}
                />
                <span>全选本页（共 {filteredIssues.length} 项，已选 {selectedIds.size} 项）</span>
              </label>
              {totalPages > 1 && (
                <div className="reconcile-pagination">
                  <Button
                    variant="outline"
                    size="sm"
                    disabled={safePage === 0}
                    onClick={() => setPage((p) => Math.max(0, p - 1))}
                  >
                    上一页
                  </Button>
                  <span>
                    第 {safePage + 1} / {totalPages} 页
                  </span>
                  <Button
                    variant="outline"
                    size="sm"
                    disabled={safePage + 1 >= totalPages}
                    onClick={() => setPage((p) => Math.min(totalPages - 1, p + 1))}
                  >
                    下一页
                  </Button>
                </div>
              )}
            </div>

            <ul className="reconcile-issue-list">
              {pageItems.map((issue, idx) => {
                const parsed = parseIssuePayload(issue);
                const rowKey = issue.id ?? `${issue.issue_type}-${issue.tweet_id || idx}-${idx}`;
                const resolution = issue.resolution || "open";
                const checked = issue.id != null && selectedIds.has(issue.id);

                return (
                  <li key={rowKey} className="reconcile-issue-row">
                    <div
                      className="reconcile-issue-check"
                      onMouseDown={(event) => {
                        shiftKeyRef.current = event.shiftKey;
                      }}
                    >
                      <input
                        type="checkbox"
                        checked={checked}
                        disabled={isDryRun || issue.id == null}
                        title={isDryRun ? DRY_RUN_TOOLTIP : "选择该差异项（按住 Shift 可连续多选）"}
                        onClick={(event) => {
                          if (event.shiftKey) shiftKeyRef.current = true;
                        }}
                        onChange={() => {
                          const shiftKey = shiftKeyRef.current;
                          shiftKeyRef.current = false;
                          toggleSelectOne(issue.id, shiftKey);
                        }}
                      />
                    </div>

                    <div className="reconcile-issue-main">
                      <div className="reconcile-issue-title-line">
                        <Badge variant="secondary">
                          {issueTypeLabel(issue.issue_type)}
                        </Badge>
                        {issue.tweet_id ? (
                          <strong className="job-tweet-id">Tweet {issue.tweet_id}</strong>
                        ) : (
                          <strong>无推文锚点</strong>
                        )}
                        <Badge variant={resolutionBadgeVariant(resolution)}>
                          {resolutionLabel(resolution)}
                        </Badge>
                      </div>

                      {parsed.kind === "missing" && (
                        <div className="reconcile-issue-detail">
                          <span>原因：<strong>{parsed.reasonLabel}</strong></span>
                          <span>预期媒体数：<strong>{parsed.expectedCount}</strong></span>
                          {parsed.missingMediaAssetIds.length > 0 && (
                            <span>缺失资产 ID：<code>{parsed.missingMediaAssetIds.join(", ")}</code></span>
                          )}
                        </div>
                      )}

                      {parsed.kind === "partial_album" && (
                        <div className="reconcile-issue-detail">
                          <Badge variant="warning">
                            已达 {parsed.activeCount} / {parsed.expectedCount}
                          </Badge>
                          <span>缺失资产 ID：<code>{parsed.missingMediaAssetIds.join(", ") || "—"}</code></span>
                          <span>已有消息 ID：<code>{parsed.presentMessageIds.join(", ") || "—"}</code></span>
                        </div>
                      )}

                      {parsed.kind === "duplicate" && (
                        <div className="reconcile-issue-detail reconcile-dup-detail">
                          <span>预期 {parsed.expectedCount} / 远端 {parsed.remoteCount}</span>
                          <span>
                            建议保留：<code>{parsed.keepMessageIds.join(", ") || "—"}</code>
                          </span>
                          <span className="reconcile-dup-extra">
                            疑似多余：<code>{parsed.duplicateMessageIds.join(", ") || "—"}</code>
                          </span>
                        </div>
                      )}

                      {parsed.kind === "orphan_remote" && (
                        <div className="reconcile-issue-detail">
                          <span>消息 ID：<code>{parsed.messageIds.join(", ") || "—"}</code></span>
                          <span>日期：{formatUnixDate(parsed.dateUnix)}</span>
                          <span>媒体数：{parsed.mediaCount}</span>
                          <span>
                            解析推文 ID：
                            <code>{parsed.parsedTweetId || "无链接锚点"}</code>
                          </span>
                          {parsed.captionExcerpt && (
                            <p className="reconcile-excerpt">{parsed.captionExcerpt}</p>
                          )}
                        </div>
                      )}

                      {parsed.kind === "missing_local" && (
                        <div className="reconcile-issue-detail">
                          <Badge variant="destructive">{parsed.localStateLabel}</Badge>
                          {parsed.mediaIndex != null && <span>媒体序号 #{parsed.mediaIndex}</span>}
                          <code className="reconcile-path-code">
                            {parsed.localRelPath || "路径未知"}
                          </code>
                        </div>
                      )}
                    </div>

                    <div className="reconcile-issue-actions">
                      {(parsed.kind === "missing" || parsed.kind === "partial_album") && (
                        <Button
                          size="sm"
                          variant="outline"
                          disabled={isDryRun || busy}
                          title={isDryRun ? DRY_RUN_TOOLTIP : "仅补传缺失媒体资产"}
                          onClick={() => openConfirmRetry([issue])}
                        >
                          {parsed.kind === "partial_album" ? "补传缺失" : "补传"}
                        </Button>
                      )}
                      {parsed.kind === "duplicate" && parsed.duplicateMessageIds.length > 0 && (
                        <Button
                          size="sm"
                          variant="outline"
                          onClick={() =>
                            handleCopy(`dup-${rowKey}`, parsed.duplicateMessageIds.join(", "))
                          }
                        >
                          <Icon name="copy" size={13} />
                          {copiedKey === `dup-${rowKey}` ? "已复制" : "复制多余 message_id"}
                        </Button>
                      )}
                      {parsed.kind === "missing_local" && (
                        <>
                          {parsed.localRelPath && (
                            <Button
                              size="sm"
                              variant="outline"
                              onClick={() => handleCopy(`path-${rowKey}`, parsed.localRelPath ?? "")}
                            >
                              {copiedKey === `path-${rowKey}` ? "已复制" : "复制路径"}
                            </Button>
                          )}
                          {issue.tweet_id && (
                            <Button
                              size="sm"
                              variant="ghost"
                              onClick={() => handleOpenTweetFolder(issue.tweet_id)}
                            >
                              定位目录
                            </Button>
                          )}
                        </>
                      )}
                    </div>
                  </li>
                );
              })}
            </ul>
          </>
        )}
      </CardContent>
    </Card>
  );
}
