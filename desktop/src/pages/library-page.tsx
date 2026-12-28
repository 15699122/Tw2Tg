import { useCallback, useEffect, useRef, useState } from "react";
import type { FormEvent, ReactElement } from "react";
import { convertFileSrc, invoke } from "@tauri-apps/api/core";
import { Badge } from "../components/ui/badge";
import { Button } from "../components/ui/button";
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "../components/ui/card";
import { DatePicker } from "../components/ui/date-picker.tsx";
import AutoTagRulesPanel from "../components/auto-tag-rules-panel.tsx";
import LibraryStorageCard from "../components/library-storage-card.tsx";
import Icon from "../components/icon.tsx";
import LibraryContextPanel from "../components/library-context-panel.tsx";
import { applyRangeSelection } from "../lib/range-selection.ts";
import type {
  LibraryMediaItem,
  LibraryTweetContext,
  LibraryTweetDetail,
} from "../components/library-context-panel.tsx";
import LibraryLightbox, { isImageMedia } from "../components/library-lightbox.tsx";
import { PageHeader } from "./shared.tsx";
import type {
  ArchivedLibraryCard,
  ArchivedLibraryPage,
  AutoTagRule,
  LibraryDeleteResult,
  TagCount,
} from "../types/generated/index.ts";

const PAGE_SIZE = 24;

type LibraryCardItem = ArchivedLibraryCard & {
  preview_path?: string | null;
  telegram_message_link?: string | null;
};

type LibraryPageData = Omit<ArchivedLibraryPage, "items"> & {
  items: LibraryCardItem[];
};

interface IncompleteAuditItem {
  tweet_id: string;
  username?: string | null;
  archive_directory: string;
  issues: string[];
}

interface AuditProgress {
  scanned: number;
  total: number;
  deep: boolean;
}

interface AuditReport {
  scanned: number;
  complete: number;
  total: number;
  deep: boolean;
  incomplete: IncompleteAuditItem[];
  has_more?: boolean;
}

interface ManualTelegramSendResult {
  queued: number;
  skipped: number;
  failed: number;
  errors?: string[];
}

interface RebuildIndexResult {
  scanned: number;
  imported: number;
  skipped: number;
  failed: number;
}

interface LightboxState {
  items: LibraryMediaItem[];
  index: number;
}

interface TweetLinkTarget {
  tweet_id: string;
  username?: string | null;
}

function formatMediaBadge(item: LibraryCardItem): string {
  const count = item.media_count ?? 0;
  if (count === 0) return "纯文本";
  const kinds = Array.isArray(item.media_kinds) ? item.media_kinds : [];
  const hasVideo = kinds.some((k) => k === "video" || k === "animated_gif" || k === "gif");
  const hasPhoto = kinds.some((k) => k === "photo" || k === "image");
  const kindLabel = hasVideo && hasPhoto ? "图文/视频" : hasVideo ? "视频" : hasPhoto ? "图片" : "媒体";
  return `${kindLabel} · ${count}`;
}

function formatCardDate(item: LibraryCardItem): string {
  const raw = item.created_at || item.archived_at || "";
  if (!raw) return "";
  return String(raw).slice(0, 10);
}

function inferAuthorHandle(item: LibraryCardItem): string {
  if (item.username) return String(item.username).replace(/^@/, "").trim();
  const dir = String(item.archive_directory || "").replace(/\\/g, "/");
  const match = dir.match(/\/Tweets\/([^/]+)\//i);
  if (match?.[1] && !/^\d+$/.test(match[1]) && match[1].toLowerCase() !== "unknown") {
    return match[1].replace(/^@/, "").trim();
  }
  return "";
}

function buildTweetUrl(item: TweetLinkTarget): string {
  return item.username
    ? `https://x.com/${item.username}/status/${item.tweet_id}`
    : `https://x.com/i/web/status/${item.tweet_id}`;
}

export default function LibraryPage(): ReactElement {
  const [query, setQuery] = useState("");
  const [author, setAuthor] = useState("");
  const [tag, setTag] = useState("");
  const [selectedTags, setSelectedTags] = useState<string[]>([]);
  const [since, setSince] = useState("");
  const [until, setUntil] = useState("");
  const [mediaKind, setMediaKind] = useState("all");
  const [telegramStatus, setTelegramStatus] = useState("all");
  const [telegramBusy, setTelegramBusy] = useState(false);
  const [offset, setOffset] = useState(0);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState("");
  const [data, setData] = useState<LibraryPageData>({
    items: [],
    total: 0,
    limit: PAGE_SIZE,
    offset: 0,
    telegram_unsent_count: 0,
  });
  const [actionMessage, setActionMessage] = useState("");
  const [availableTags, setAvailableTags] = useState<TagCount[]>([]);
  const [rulesOpen, setRulesOpen] = useState(false);
  const [storageOpen, setStorageOpen] = useState(false);
  const [rules, setRules] = useState<AutoTagRule[]>([]);
  const [selectedIds, setSelectedIds] = useState<string[]>([]);
  const [batchTagInput, setBatchTagInput] = useState("");
  const [deleteConfirmOpen, setDeleteConfirmOpen] = useState(false);
  const [deleteLocalFiles, setDeleteLocalFiles] = useState(false);
  const [deleteBusy, setDeleteBusy] = useState(false);
  const [cardTagDrafts, setCardTagDrafts] = useState<Record<string, string>>({});
  const [auditing, setAuditing] = useState(false);
  const [auditProgress, setAuditProgress] = useState<AuditProgress | null>(null);
  const [auditReport, setAuditReport] = useState<AuditReport | null>(null);
  const [requeueBusy, setRequeueBusy] = useState(false);
  const [rebuilding, setRebuilding] = useState(false);
  const auditCancelRef = useRef(false);
  const [detail, setDetail] = useState<LibraryTweetDetail | null>(null);
  const [detailLoading, setDetailLoading] = useState(false);
  const [context, setContext] = useState<LibraryTweetContext | null>(null);
  const [contextLoading, setContextLoading] = useState(false);
  const [lightbox, setLightbox] = useState<LightboxState | null>(null);

  const loadTagsAndRules = useCallback(async (): Promise<void> => {
    try {
      const [tagCounts, ruleList] = await Promise.all([
        invoke<TagCount[]>("list_library_tags"),
        invoke<AutoTagRule[]>("list_auto_tag_rules"),
      ]);
      setAvailableTags(Array.isArray(tagCounts) ? tagCounts : []);
      setRules(Array.isArray(ruleList) ? ruleList : []);
    } catch {
      // Non-fatal: filters fall back to empty chips.
    }
  }, []);

  const loadLibrary = useCallback(
    (
      nextOffset = offset,
      nextQuery = query,
      nextKind = mediaKind,
      nextAuthor = author,
      nextTag = tag,
      nextSelectedTags = selectedTags,
      nextSince = since,
      nextUntil = until,
      nextTelegramStatus = telegramStatus,
    ): void => {
      setLoading(true);
      setError("");
      invoke<LibraryPageData>("list_archived_library", {
        request: {
          query: nextQuery.trim() || null,
          username: nextAuthor.trim() || null,
          tag: nextTag.trim() || null,
          tags: nextSelectedTags.length ? nextSelectedTags : null,
          media_kind: nextKind === "all" ? null : nextKind,
          since: nextSince.trim() || null,
          until: nextUntil.trim() || null,
          telegram_status: nextTelegramStatus === "all" ? null : nextTelegramStatus,
          limit: PAGE_SIZE,
          offset: nextOffset,
        },
      })
        .then((result) => {
          setData(result || { items: [], total: 0, limit: PAGE_SIZE, offset: nextOffset, telegram_unsent_count: 0 });
        })
        .catch((reason: unknown) => setError(`归档库加载失败：${String(reason)}`))
        .finally(() => setLoading(false));
    },
    [author, mediaKind, offset, query, selectedTags, since, tag, telegramStatus, until],
  );

  useEffect(() => {
    void loadTagsAndRules();
  }, [loadTagsAndRules]);

  useEffect(() => {
    loadLibrary(offset, query, mediaKind, author, tag, selectedTags, since, until, telegramStatus);
  }, [offset, mediaKind, selectedTags, telegramStatus]);

  const refreshCurrent = useCallback(
    (reloadLibrary = true): void => {
      void loadTagsAndRules();
      if (reloadLibrary) {
        loadLibrary(offset, query, mediaKind, author, tag, selectedTags, since, until);
      }
      if (detail?.tweet_id) {
        invoke<LibraryTweetDetail | null>("get_archived_tweet_detail", { tweetId: detail.tweet_id })
          .then((updated) => {
            if (updated) setDetail(updated);
          })
          .catch(() => {});
      }
    },
    [author, detail?.tweet_id, loadLibrary, loadTagsAndRules, mediaKind, offset, query, selectedTags, since, tag, until],
  );

  const handleSearch = (event: FormEvent<HTMLFormElement>): void => {
    event.preventDefault();
    setOffset(0);
    loadLibrary(0, query, mediaKind, author, tag, selectedTags, since, until);
  };

  const toggleFilterTag = (name: string): void => {
    setOffset(0);
    setSelectedTags((prev) =>
      prev.includes(name) ? prev.filter((item) => item !== name) : [...prev, name],
    );
  };

  const selectionAnchorRef = useRef<string | null>(null);
  const shiftKeyRef = useRef(false);

  useEffect(() => {
    selectionAnchorRef.current = null;
  }, [offset, data.items]);

  const toggleSelectId = (tweetId: string, shiftKey = false): void => {
    const orderedIds = data.items.map((item) => item.tweet_id);
    setSelectedIds((prev) => {
      const result = applyRangeSelection({
        orderedIds,
        selectedIds: new Set(prev),
        anchorId: selectionAnchorRef.current,
        targetId: tweetId,
        shiftKey,
      });
      selectionAnchorRef.current = result.nextAnchorId;
      return [...result.selectedIds];
    });
  };

  const handleOpenFolder = (archiveDirectory: string): void => {
    setActionMessage("");
    invoke("open_archived_tweet_folder", { archiveDirectory })
      .catch((reason: unknown) => setActionMessage(`打开目录失败：${String(reason)}`));
  };

  const handleCopyLink = (item: TweetLinkTarget): void => {
    const url = buildTweetUrl(item);
    if (navigator?.clipboard?.writeText) {
      navigator.clipboard
        .writeText(url)
        .then(() => setActionMessage(`已复制原帖链接：${url}`))
        .catch(() => setActionMessage(`原帖链接：${url}`));
    } else {
      setActionMessage(`原帖链接：${url}`);
    }
  };

  const handleOpenDetail = async (tweetId: string): Promise<void> => {
    setDetailLoading(true);
    setContextLoading(true);
    setActionMessage("");
    try {
      const [detailRes, contextRes] = await Promise.all([
        invoke<LibraryTweetDetail | null>("get_archived_tweet_detail", { tweetId }),
        invoke<LibraryTweetContext | null>("get_archived_tweet_context", { tweetId }),
      ]);
      setDetail(detailRes || null);
      setContext(contextRes || null);
    } catch (reason: unknown) {
      setActionMessage(`加载详情失败：${String(reason)}`);
    } finally {
      setDetailLoading(false);
      setContextLoading(false);
    }
  };

  const handleOpenTweetLightbox = async (tweetId: string, startIndex = 0): Promise<void> => {
    try {
      const detailRes =
        detail?.tweet_id === tweetId
          ? detail
          : await invoke<LibraryTweetDetail | null>("get_archived_tweet_detail", { tweetId });
      if (detailRes?.media?.length) {
        setLightbox({ items: detailRes.media, index: startIndex });
      }
    } catch (reason: unknown) {
      setActionMessage(`打开预览失败：${String(reason)}`);
    }
  };

  const handleAddTag = async (tweetIds: string[], tagName: string): Promise<void> => {
    const cleaned = tagName.trim();
    if (!tweetIds.length || !cleaned) return;
    try {
      await invoke("add_library_tags", { tweetIds, tags: [cleaned] });
      refreshCurrent(true);
    } catch (reason: unknown) {
      setActionMessage(`添加标签失败：${String(reason)}`);
    }
  };

  const handleRemoveTag = async (tweetIds: string[], tagName: string): Promise<void> => {
    if (!tweetIds.length || !tagName) return;
    try {
      await invoke("remove_library_tag", { tweetIds, tag: tagName });
      refreshCurrent(true);
    } catch (reason: unknown) {
      setActionMessage(`移除标签失败：${String(reason)}`);
    }
  };

  const handleDeleteSelected = async (): Promise<void> => {
    if (!selectedIds.length || deleteBusy) return;
    const targetIds = [...selectedIds];
    const removeFiles = deleteLocalFiles;
    setDeleteBusy(true);
    setActionMessage("");
    try {
      const result = await invoke<LibraryDeleteResult>("delete_archived_tweets", {
        tweetIds: targetIds,
        deleteLocalFiles: removeFiles,
      });
      setSelectedIds([]);
      setDeleteConfirmOpen(false);
      setDeleteLocalFiles(false);
      if (detail?.tweet_id && targetIds.includes(detail.tweet_id)) {
        setDetail(null);
        setContext(null);
      }
      void loadTagsAndRules();
      loadLibrary(offset, query, mediaKind, author, tag, selectedTags, since, until, telegramStatus);
      const parts = [`已删除 ${result.deleted_tweets} 条归档记录`];
      if (removeFiles) {
        parts.push(`删除本地目录 ${result.deleted_directories} 个`);
        if (result.missing_directories > 0) {
          parts.push(`目录已不存在 ${result.missing_directories} 个`);
        }
        if (result.skipped_unsafe_paths > 0) {
          parts.push(`跳过异常路径 ${result.skipped_unsafe_paths} 个`);
        }
        if (result.failed_directories > 0) {
          parts.push(`目录删除失败 ${result.failed_directories} 个`);
        }
      }
      setActionMessage(`${parts.join("，")}。`);
    } catch (reason: unknown) {
      setActionMessage(`删除归档条目失败：${String(reason)}`);
    } finally {
      setDeleteBusy(false);
    }
  };

  const runAudit = async (deep: boolean): Promise<void> => {
    auditCancelRef.current = false;
    setAuditing(true);
    setActionMessage("");
    setAuditProgress({ scanned: 0, total: 0, deep });
    let nextOffset = 0;
    let totalScanned = 0;
    let totalComplete = 0;
    let totalCount = 0;
    const allIncomplete: IncompleteAuditItem[] = [];
    try {
      while (!auditCancelRef.current) {
        const report = await invoke<AuditReport>("audit_archive_completeness", {
          deep,
          limit: 50,
          offset: nextOffset,
        });
        totalScanned += report.scanned || 0;
        totalComplete += report.complete || 0;
        totalCount = report.total ?? totalScanned;
        if (Array.isArray(report.incomplete)) allIncomplete.push(...report.incomplete);
        setAuditProgress({ scanned: totalScanned, total: totalCount, deep });
        setAuditReport({
          scanned: totalScanned,
          complete: totalComplete,
          total: totalCount,
          deep,
          incomplete: [...allIncomplete],
        });
        if (!report.has_more || !report.scanned) break;
        nextOffset += report.scanned;
      }
      setActionMessage(
        `${auditCancelRef.current ? "巡检已取消" : "完整性巡检完成"}（${deep ? "SHA-256 深度" : "快速"}）：已扫描 ${totalScanned}/${totalCount} 条，完整 ${totalComplete} 条，残缺 ${allIncomplete.length} 条。`,
      );
    } catch (reason: unknown) {
      setActionMessage(`完整性巡检失败：${String(reason)}`);
    } finally {
      setAuditing(false);
    }
  };

  const handleRequeueItems = async (items: readonly TweetLinkTarget[]): Promise<void> => {
    if (!items.length) return;
    setRequeueBusy(true);
    setActionMessage("");
    let submitted = 0;
    let failed = 0;
    for (const item of items) {
      try {
        await invoke("submit_executor_job", {
          request: {
            tweet_id: item.tweet_id,
            url: buildTweetUrl(item),
            username: item.username || null,
          },
        });
        submitted += 1;
      } catch {
        failed += 1;
      }
    }
    setRequeueBusy(false);
    setActionMessage(
      `补齐入队完成：成功提交 ${submitted} 条${failed ? `，失败 ${failed} 条` : ""}，可在「任务记录」查看下载进度。`,
    );
  };

  const handleManualTelegramSend = async (tweetIds: string[]): Promise<void> => {
    if (!Array.isArray(tweetIds) || tweetIds.length === 0) return;
    setTelegramBusy(true);
    setActionMessage("");
    try {
      const res = await invoke<ManualTelegramSendResult>("enqueue_manual_telegram_send", { tweetIds });
      const detail = res.failed > 0 && res.errors?.length ? `（原因：${res.errors.join("；")}）` : "";
      setActionMessage(`Telegram 手动补推入队：入队 ${res.queued} 条，跳过 ${res.skipped} 条，失败 ${res.failed} 条${detail}。`);
      refreshCurrent(true);
    } catch (reason: unknown) {
      setActionMessage(`Telegram 推送失败：${String(reason)}`);
    } finally {
      setTelegramBusy(false);
    }
  };

  const handleEnqueueAllUnsentTelegram = async (): Promise<void> => {
    setTelegramBusy(true);
    setActionMessage("");
    try {
      const res = await invoke<ManualTelegramSendResult>("enqueue_unsent_telegram_sends", { limit: 200 });
      const detail = res.failed > 0 && res.errors?.length ? `（原因：${res.errors.join("；")}）` : "";
      setActionMessage(`一键推送未推送推文完成：入队 ${res.queued} 条，跳过 ${res.skipped} 条，失败 ${res.failed} 条${detail}。`);
      refreshCurrent(true);
    } catch (reason: unknown) {
      setActionMessage(`一键推送失败：${String(reason)}`);
    } finally {
      setTelegramBusy(false);
    }
  };

  const handleRebuildIndex = async (): Promise<void> => {
    setRebuilding(true);
    setActionMessage("");
    try {
      const res = await invoke<RebuildIndexResult>("rebuild_library_index_from_archive");
      setActionMessage(
        `扫描重建索引完成：发现 ${res.scanned} 条，新增导入 ${res.imported} 条，已存在跳过 ${res.skipped} 条${res.failed ? `，失败 ${res.failed} 条` : ""}。`,
      );
      refreshCurrent(true);
    } catch (reason: unknown) {
      setActionMessage(`扫描重建索引失败：${String(reason)}`);
    } finally {
      setRebuilding(false);
    }
  };

  const totalPages = Math.max(1, Math.ceil((data.total || 0) / PAGE_SIZE));
  const currentPage = Math.floor(offset / PAGE_SIZE) + 1;

  return (
    <>
      <PageHeader
        eyebrow="XARCHIVE / LIBRARY"
        title="归档库"
        description="浏览与检索本地已归档推文、回复链关联、大图灯箱及自动标签管理。"
        action={
          <>
            <Badge variant="outline">共 {data.total} 条</Badge>
            <button
              type="button"
              className={`library-tag-chip ${telegramStatus === "unsent" ? "is-active" : ""}`}
              onClick={() => {
                setOffset(0);
                setTelegramStatus((cur) => (cur === "unsent" ? "all" : "unsent"));
              }}
            >
              未推送至 Telegram ({data.telegram_unsent_count ?? 0})
            </button>
            {(data.telegram_unsent_count ?? 0) > 0 && (
              <Button
                type="button"
                size="sm"
                variant="outline"
                disabled={telegramBusy}
                onClick={() => void handleEnqueueAllUnsentTelegram()}
              >
                {telegramBusy ? "入队中…" : "一键推送全部未推送"}
              </Button>
            )}
            <details className="library-tools-menu">
              <summary className="ui-button ui-button-outline ui-button-sm library-tools-trigger">
                <span>维护工具</span>
                <Icon name="chevron" size={14} />
              </summary>
              <div className="library-tools-dropdown">
                <button
                  type="button"
                  className="library-tools-item"
                  onClick={() => setRulesOpen((v) => !v)}
                >
                  <span>自动标签规则</span>
                  <span className="library-tools-meta">{rules.filter((r) => r.enabled).length}</span>
                </button>
                {auditing ? (
                  <button
                    type="button"
                    className="library-tools-item"
                    onClick={() => { auditCancelRef.current = true; }}
                  >
                    <span>停止巡检</span>
                    <span className="library-tools-meta">{auditProgress ? `${auditProgress.scanned}/${auditProgress.total}` : "…"}</span>
                  </button>
                ) : (
                  <>
                    <button
                      type="button"
                      className="library-tools-item"
                      disabled={loading}
                      onClick={() => void runAudit(false)}
                    >
                      <span>快速完整性巡检</span>
                    </button>
                    <button
                      type="button"
                      className="library-tools-item"
                      disabled={loading}
                      onClick={() => void runAudit(true)}
                    >
                      <span>SHA-256 深度巡检</span>
                    </button>
                  </>
                )}
                <button
                  type="button"
                  className="library-tools-item"
                  disabled={rebuilding || loading}
                  onClick={() => void handleRebuildIndex()}
                >
                  <span>{rebuilding ? "扫描重建中…" : "扫描重建索引"}</span>
                </button>
                <button
                  type="button"
                  className="library-tools-item"
                  onClick={() => setStorageOpen((prev) => !prev)}
                >
                  <span>空间统计与瘦身</span>
                </button>
              </div>
            </details>
            <Button type="button" size="sm" variant="outline" onClick={() => refreshCurrent(true)} disabled={loading}>
              <Icon name="refresh" size={14} />
              刷新
            </Button>
          </>
        }
      />

      <div className="library-page">
      <Card className="library-filter-card">
        <CardContent className="library-filter-body">
          <form onSubmit={handleSearch} className="library-filter-form">
            <div className="library-filter-row">
              <input
                type="search"
                value={query}
                onChange={(event) => setQuery(event.target.value)}
                placeholder="搜索正文关键词、@用户名、昵称或推文 ID…"
                className="library-input library-input-grow"
              />
              <div className="library-segmented" role="radiogroup" aria-label="媒体类型筛选">
                {[
                  { key: "all", label: "全部" },
                  { key: "image", label: "图片" },
                  { key: "video", label: "视频" },
                ].map((option) => (
                  <button
                    key={option.key}
                    type="button"
                    role="radio"
                    aria-checked={mediaKind === option.key}
                    className={`library-segmented-btn${mediaKind === option.key ? " is-active" : ""}`}
                    onClick={() => {
                      setMediaKind(option.key);
                      setOffset(0);
                    }}
                  >
                    {option.label}
                  </button>
                ))}
              </div>
              <Button type="submit" size="sm" disabled={loading}>
                搜索
              </Button>
            </div>
            <div className="library-filter-row-grid">
              <input
                type="text"
                value={author}
                onChange={(event) => setAuthor(event.target.value)}
                placeholder="作者 @username"
                className="library-input"
              />
              <input
                type="text"
                value={tag}
                onChange={(event) => setTag(event.target.value)}
                placeholder="标签关键字"
                className="library-input"
              />
              <DatePicker id="library-since" value={since} max={until || undefined} onChange={setSince} placeholder="起始日期" />
              <DatePicker id="library-until" value={until} min={since || undefined} onChange={setUntil} placeholder="结束日期" />
            </div>
          </form>

          {availableTags.length > 0 && (
            <div className="library-tag-filter-bar">
              <span className="library-section-label">标签多选：</span>
              {availableTags.slice(0, 24).map((entry) => {
                const active = selectedTags.includes(entry.name);
                return (
                  <button
                    key={entry.name}
                    type="button"
                    className={`library-tag-chip ${active ? "is-active" : ""}`}
                    onClick={() => toggleFilterTag(entry.name)}
                  >
                    #{entry.name} ({entry.count})
                  </button>
                );
              })}
              {selectedTags.length > 0 && (
                <Button type="button" size="sm" variant="ghost" onClick={() => setSelectedTags([])}>
                  清空标签筛选
                </Button>
              )}
            </div>
          )}

          {selectedIds.length > 0 && (
            <div className="library-batch-bar">
              <span>已选中 {selectedIds.length} 条推文</span>
              <input
                type="text"
                value={batchTagInput}
                onChange={(event) => setBatchTagInput(event.target.value)}
                placeholder="批量标签名…"
                className="library-input library-input-sm"
              />
              <Button
                type="button"
                size="sm"
                variant={batchTagInput.trim() ? "default" : "outline"}
                disabled={!batchTagInput.trim()}
                onClick={async () => {
                  await handleAddTag(selectedIds, batchTagInput);
                  setBatchTagInput("");
                }}
              >
                批量添加标签
              </Button>
              <Button
                type="button"
                size="sm"
                variant="outline"
                disabled={!batchTagInput.trim()}
                onClick={async () => {
                  await handleRemoveTag(selectedIds, batchTagInput.trim());
                  setBatchTagInput("");
                }}
              >
                批量移除标签
              </Button>
              <Button
                type="button"
                size="sm"
                variant="default"
                disabled={telegramBusy || deleteBusy}
                onClick={() => void handleManualTelegramSend(selectedIds)}
              >
                {telegramBusy ? "推送中…" : `推送选中至 Telegram (${selectedIds.length})`}
              </Button>
              <Button
                type="button"
                size="sm"
                variant="destructive"
                disabled={deleteBusy || telegramBusy}
                onClick={() => {
                  setDeleteLocalFiles(false);
                  setDeleteConfirmOpen((open) => !open);
                }}
              >
                <Icon name="trash" size={13} />
                删除选中 ({selectedIds.length})
              </Button>
              <Button
                type="button"
                size="sm"
                variant="ghost"
                className="library-batch-cancel"
                disabled={deleteBusy}
                onClick={() => {
                  setSelectedIds([]);
                  setDeleteConfirmOpen(false);
                  setDeleteLocalFiles(false);
                }}
              >
                取消选择
              </Button>
            </div>
          )}

          {deleteConfirmOpen && selectedIds.length > 0 && (
            <div className="library-delete-confirm-box" role="dialog" aria-label="确认删除归档条目">
              <div className="library-delete-confirm-copy">
                <strong>确认删除已选中的 {selectedIds.length} 条归档记录？</strong>
                <p>将从本地数据库与归档索引中移除所选推文记录（不会删除已发送到 Telegram 的消息）。</p>
                <label className="library-delete-files-check">
                  <input
                    type="checkbox"
                    checked={deleteLocalFiles}
                    disabled={deleteBusy}
                    onChange={(event) => setDeleteLocalFiles(event.target.checked)}
                  />
                  <span>同时删除本地归档文件夹（不可恢复）</span>
                </label>
              </div>
              <div className="library-delete-confirm-actions">
                <Button
                  type="button"
                  size="sm"
                  variant="destructive"
                  disabled={deleteBusy}
                  onClick={() => void handleDeleteSelected()}
                >
                  {deleteBusy ? "删除中…" : "确认删除"}
                </Button>
                <Button
                  type="button"
                  size="sm"
                  variant="outline"
                  disabled={deleteBusy}
                  onClick={() => {
                    setDeleteConfirmOpen(false);
                    setDeleteLocalFiles(false);
                  }}
                >
                  取消
                </Button>
              </div>
            </div>
          )}

          {error && <p className="settings-message-error">{error}</p>}
          {actionMessage && (() => {
            const isNoticeError =
              /失败\s*[1-9]\d*\s*条/.test(actionMessage) ||
              (actionMessage.includes("失败") && !/失败\s*0\s*条/.test(actionMessage));
            return (
              <div
                className={`library-action-notice${isNoticeError ? " is-error" : ""}`}
                role={isNoticeError ? "alert" : "status"}
              >
                <span className="library-action-notice-copy">
                  {isNoticeError && <Icon name="info" size={14} />}
                  <span>{actionMessage}</span>
                </span>
                <button
                  type="button"
                  className="library-action-notice-close"
                  aria-label="关闭提示"
                  onClick={() => setActionMessage("")}
                >
                  <Icon name="x" size={12} />
                </button>
              </div>
            );
          })()}
        </CardContent>
      </Card>

      {rulesOpen && (
        <AutoTagRulesPanel
          rules={rules}
          onRefresh={(reloadLibrary = false) => refreshCurrent(reloadLibrary)}
          onMessage={setActionMessage}
          onClose={() => setRulesOpen(false)}
        />
      )}

      {storageOpen && (
        <LibraryStorageCard
          onRefreshLibrary={(reloadLibrary = true) => refreshCurrent(reloadLibrary)}
          onMessage={setActionMessage}
          onClose={() => setStorageOpen(false)}
        />
      )}

      {auditReport && auditReport.incomplete.length > 0 && (
        <Card className="library-audit-card">
          <CardHeader>
            <div className="library-detail-header">
              <div>
                <CardTitle>
                  发现 {auditReport.incomplete.length} 条残缺归档（{auditReport.deep ? "SHA-256 深度" : "快速"}扫描）
                </CardTitle>
                <CardDescription>可一键重新入队补齐缺失或损坏的媒体文件，或打开对应本地目录检查。</CardDescription>
              </div>
              <Button type="button" size="sm" disabled={requeueBusy} onClick={() => void handleRequeueItems(auditReport.incomplete)}>
                {requeueBusy ? "入队中…" : `一键重新入队补齐 (${auditReport.incomplete.length})`}
              </Button>
            </div>
          </CardHeader>
          <CardContent className="library-audit-list">
            {auditReport.incomplete.slice(0, 20).map((item) => (
              <div key={item.tweet_id} className="library-audit-row">
                <div className="library-audit-info">
                  <strong>{item.username ? `@${item.username}` : `Tweet ${item.tweet_id}`}</strong>{" "}
                  <span className="library-mono">#{item.tweet_id}</span>
                  <div className="library-audit-issue">{item.issues.join("；")}</div>
                </div>
                <div className="library-inline-actions">
                  <Button type="button" size="sm" variant="outline" disabled={requeueBusy} onClick={() => void handleRequeueItems([item])}>
                    重新入队
                  </Button>
                  <Button type="button" size="sm" variant="ghost" onClick={() => handleOpenFolder(item.archive_directory)}>
                    打开目录
                  </Button>
                </div>
              </div>
            ))}
          </CardContent>
        </Card>
      )}

      <LibraryContextPanel
        detail={detail}
        context={context}
        contextLoading={contextLoading}
        onClose={() => {
          setDetail(null);
          setContext(null);
        }}
        onSelectTweet={(tweetId) => void handleOpenDetail(tweetId)}
        onOpenFolder={handleOpenFolder}
        onCopyLink={handleCopyLink}
        onPushToTelegram={(tweetIds) => void handleManualTelegramSend(tweetIds)}
        onRedownloadLocal={(details) => void handleRequeueItems(details)}
        onOpenLightbox={(items, index) => setLightbox({ items, index })}
        onAddTag={(tweetId, name) => handleAddTag([tweetId], name)}
        onRemoveTag={(tweetId, name) => handleRemoveTag([tweetId], name)}
      />

      {loading ? (
        <Card>
          <CardContent className="library-empty">正在加载本地归档库…</CardContent>
        </Card>
      ) : data.items.length === 0 ? (
        <Card>
          <CardContent className="library-empty">暂无匹配的已归档推文。</CardContent>
        </Card>
      ) : (
        <div className={`library-grid${selectedIds.length > 0 ? " is-batch-mode" : ""}`}>
          {data.items.map((item) => {
            const isImagePreview = Boolean(
              item.preview_path && isImageMedia({ relative_path: item.preview_path, full_path: item.preview_path }),
            );
            const isSelected = selectedIds.includes(item.tweet_id);
            const draft = cardTagDrafts[item.tweet_id] || "";
            const cardDate = formatCardDate(item);
            const authorHandle = inferAuthorHandle(item);
            const cardTitle = item.display_name || (authorHandle ? `@${authorHandle}` : `Tweet ${item.tweet_id}`);
            const cardMeta = [authorHandle && item.display_name ? `@${authorHandle}` : null, cardDate || null].filter(Boolean).join(" · ") || "已归档";
            const telegramLink = item.telegram_message_link;
            return (
              <Card key={item.tweet_id} className={`library-card ${isSelected ? "is-selected" : ""}`}>
                {item.preview_path && (
                  <div className="library-card-media-wrap">
                    <button
                      type="button"
                      className="library-card-preview"
                      onClick={() => {
                        if (!isImagePreview && item.local_media_purged_at) {
                          if (telegramLink) {
                            window.open(telegramLink, "_blank", "noopener,noreferrer");
                          } else {
                            void handleRequeueItems([item]);
                          }
                          return;
                        }
                        void handleOpenTweetLightbox(item.tweet_id, 0);
                      }}
                      aria-label={
                        !isImagePreview && item.local_media_purged_at
                          ? telegramLink
                            ? `在 Telegram 中查看 ${item.tweet_id}`
                            : `重新下载 ${item.tweet_id} 到本地`
                          : `预览 ${item.tweet_id} 媒体`
                      }
                    >
                      {isImagePreview ? (
                        <img src={convertFileSrc(item.preview_path)} alt={item.tweet_id} loading="lazy" />
                      ) : item.local_media_purged_at ? (
                        <div className="library-card-video-cover is-purged">
                          <Icon name={telegramLink ? "telegram" : "download"} size={22} />
                          <span>{telegramLink ? "已转存至 Telegram · 点击查看" : "本地视频已清理 · 点击重新下载"}</span>
                        </div>
                      ) : (
                        <div className="library-card-video-cover">
                          <Icon name="play" size={24} />
                          <span>点击播放本地媒体</span>
                        </div>
                      )}
                    </button>
                    <label
                      className="library-card-checkbox-overlay"
                      title="选择推文（按住 Shift 可连续多选）"
                      onMouseDown={(event) => {
                        shiftKeyRef.current = event.shiftKey;
                      }}
                    >
                      <input
                        type="checkbox"
                        checked={isSelected}
                        onClick={(event) => {
                          if (event.shiftKey) shiftKeyRef.current = true;
                        }}
                        onChange={() => {
                          const shiftKey = shiftKeyRef.current;
                          shiftKeyRef.current = false;
                          toggleSelectId(item.tweet_id, shiftKey);
                        }}
                        aria-label={`选择 ${item.tweet_id}`}
                      />
                    </label>
                    <span className="library-card-media-badge">{formatMediaBadge(item)}</span>
                  </div>
                )}
                <CardHeader className="library-card-head">
                  <div className="library-card-title-row">
                    {!item.preview_path ? (
                      <label
                        className="library-card-select"
                        title="按住 Shift 可连续多选"
                        onMouseDown={(event) => {
                          shiftKeyRef.current = event.shiftKey;
                        }}
                      >
                        <input
                          type="checkbox"
                          checked={isSelected}
                          onClick={(event) => {
                            if (event.shiftKey) shiftKeyRef.current = true;
                          }}
                          onChange={() => {
                            const shiftKey = shiftKeyRef.current;
                            shiftKeyRef.current = false;
                            toggleSelectId(item.tweet_id, shiftKey);
                          }}
                          aria-label={`选择 ${item.tweet_id}`}
                        />
                        <CardTitle className="library-card-title" title={`Tweet ${item.tweet_id}`}>
                          {cardTitle}
                        </CardTitle>
                      </label>
                    ) : (
                      <CardTitle className="library-card-title" title={`Tweet ${item.tweet_id}`}>
                        {cardTitle}
                      </CardTitle>
                    )}
                  </div>
                  {item.local_media_purged_at && (
                    <Badge variant="outline" className="library-card-purged-badge">
                      已推送至 Telegram，本地文件已清理
                    </Badge>
                  )}
                  <div className="library-card-meta-row">
                    <CardDescription className="library-card-meta" title={`Tweet ${item.tweet_id}`}>
                      {cardMeta}
                    </CardDescription>
                    {!item.preview_path && (
                      <Badge variant="secondary" className="library-card-type-badge">
                        {formatMediaBadge(item)}
                      </Badge>
                    )}
                  </div>
                </CardHeader>
                <CardContent className="library-card-body">
                  {item.text?.trim() && <p className="library-card-text">{item.text}</p>}
                  <div className="library-card-tags">
                    {(item.tags || []).map((t) => (
                      <span key={t} className="library-tag-pill">
                        #{t}
                        <button
                          type="button"
                          className="library-tag-remove"
                          aria-label={`移除标签 ${t}`}
                          onClick={() => void handleRemoveTag([item.tweet_id], t)}
                        >
                          ×
                        </button>
                      </span>
                    ))}
                    <form
                      className="library-card-tag-add"
                      onSubmit={async (event) => {
                        event.preventDefault();
                        if (!draft.trim()) return;
                        await handleAddTag([item.tweet_id], draft);
                        setCardTagDrafts((prev) => ({ ...prev, [item.tweet_id]: "" }));
                      }}
                    >
                      <input
                        type="text"
                        value={draft}
                        onChange={(event) => setCardTagDrafts((prev) => ({ ...prev, [item.tweet_id]: event.target.value }))}
                        placeholder="+标签"
                        className="library-tag-inline-input"
                      />
                    </form>
                  </div>
                  <div className="library-card-actions">
                    <div className="library-card-actions-primary">
                      {item.local_media_purged_at ? (
                        <>
                          {telegramLink && (
                            <Button
                              type="button"
                              size="sm"
                              variant="outline"
                              title="打开 Telegram 消息"
                              onClick={() => window.open(telegramLink, "_blank", "noopener,noreferrer")}
                            >
                              打开 Telegram
                            </Button>
                          )}
                          <Button
                            type="button"
                            size="sm"
                            variant="outline"
                            title="重新下载到本地"
                            disabled={requeueBusy}
                            onClick={() => void handleRequeueItems([item])}
                          >
                            重新下载
                          </Button>
                        </>
                      ) : (
                        <Button type="button" size="sm" variant="outline" onClick={() => handleOpenFolder(item.archive_directory)}>
                          <Icon name="folder" size={13} />
                          打开目录
                        </Button>
                      )}
                    </div>
                    <div className="library-card-actions-secondary">
                      <Button type="button" size="sm" variant="ghost" disabled={detailLoading} onClick={() => void handleOpenDetail(item.tweet_id)}>
                        详情
                      </Button>
                      <Button
                        type="button"
                        size="sm"
                        variant="ghost"
                        className="library-card-copy-btn"
                        title="复制链接"
                        aria-label={`复制 Tweet ${item.tweet_id} 链接`}
                        onClick={() => handleCopyLink(item)}
                      >
                        <Icon name="copy" size={14} />
                      </Button>
                    </div>
                  </div>
                </CardContent>
              </Card>
            );
          })}
        </div>
      )}

      {data.total > PAGE_SIZE && (
        <div className="library-pagination">
          <span className="library-muted-note">
            第 {currentPage} / {totalPages} 页（共 {data.total} 条）
          </span>
          <div className="library-inline-actions">
            <Button type="button" size="sm" variant="outline" disabled={offset === 0 || loading} onClick={() => setOffset(Math.max(0, offset - PAGE_SIZE))}>
              上一页
            </Button>
            <Button type="button" size="sm" variant="outline" disabled={offset + PAGE_SIZE >= data.total || loading} onClick={() => setOffset(offset + PAGE_SIZE)}>
              下一页
            </Button>
          </div>
        </div>
      )}

      <LibraryLightbox
        items={lightbox?.items ?? []}
        index={lightbox?.index ?? 0}
        onIndexChange={(nextIndex) => setLightbox((prev) => (prev ? { ...prev, index: nextIndex } : null))}
        onClose={() => setLightbox(null)}
      />
      </div>
    </>
  );
}
