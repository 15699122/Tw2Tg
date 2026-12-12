import React, { useCallback, useEffect, useRef, useState } from "react";
import { convertFileSrc, invoke } from "@tauri-apps/api/core";
import { Badge } from "../components/ui/badge";
import { Button } from "../components/ui/button";
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "../components/ui/card";
import Icon from "../components/icon.jsx";

const PAGE_SIZE = 24;

function formatMediaBadge(item) {
  const kinds = Array.isArray(item.media_kinds) ? item.media_kinds : [];
  const hasVideo = kinds.some((k) => k === "video" || k === "animated_gif" || k === "gif");
  const hasPhoto = kinds.some((k) => k === "photo" || k === "image");
  const kindLabel = hasVideo && hasPhoto ? "图文/视频" : hasVideo ? "视频" : hasPhoto ? "图片" : "媒体";
  return `${kindLabel} · ${item.media_count ?? 0}`;
}

function buildTweetUrl(item) {
  if (item.username) {
    return `https://x.com/${item.username}/status/${item.tweet_id}`;
  }
  return `https://x.com/i/web/status/${item.tweet_id}`;
}

export default function LibraryPage() {
  const [query, setQuery] = useState("");
  const [author, setAuthor] = useState("");
  const [tag, setTag] = useState("");
  const [since, setSince] = useState("");
  const [until, setUntil] = useState("");
  const [mediaKind, setMediaKind] = useState("all");
  const [offset, setOffset] = useState(0);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState("");
  const [data, setData] = useState({ items: [], total: 0, limit: PAGE_SIZE, offset: 0 });
  const [actionMessage, setActionMessage] = useState("");
  const [auditing, setAuditing] = useState(false);
  const [auditProgress, setAuditProgress] = useState(null);
  const [auditReport, setAuditReport] = useState(null);
  const [requeueBusy, setRequeueBusy] = useState(false);
  const auditCancelRef = useRef(false);
  const [detail, setDetail] = useState(null);
  const [detailLoading, setDetailLoading] = useState(false);

  const loadLibrary = useCallback(
    (
      nextOffset = offset,
      nextQuery = query,
      nextKind = mediaKind,
      nextAuthor = author,
      nextTag = tag,
      nextSince = since,
      nextUntil = until,
    ) => {
      setLoading(true);
      setError("");
      invoke("list_archived_library", {
        request: {
          query: nextQuery.trim() || null,
          username: nextAuthor.trim() || null,
          tag: nextTag.trim() || null,
          media_kind: nextKind === "all" ? null : nextKind,
          since: nextSince.trim() || null,
          until: nextUntil.trim() || null,
          limit: PAGE_SIZE,
          offset: nextOffset,
        },
      })
        .then((result) => {
          setData(result || { items: [], total: 0, limit: PAGE_SIZE, offset: nextOffset });
        })
        .catch((reason) => {
          setError(`归档库加载失败：${String(reason)}`);
        })
        .finally(() => {
          setLoading(false);
        });
    },
    [author, mediaKind, offset, query, since, tag, until],
  );

  useEffect(() => {
    loadLibrary(offset, query, mediaKind, author, tag, since, until);
  }, [offset, mediaKind]);

  const handleSearch = (event) => {
    event.preventDefault();
    setOffset(0);
    loadLibrary(0, query, mediaKind, author, tag, since, until);
  };

  const handleOpenFolder = (archiveDirectory) => {
    setActionMessage("");
    invoke("open_archived_tweet_folder", { archiveDirectory })
      .catch((reason) => setActionMessage(`打开目录失败：${String(reason)}`));
  };

  const handleCopyLink = (item) => {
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

  const handleOpenDetail = (tweetId) => {
    setDetailLoading(true);
    setActionMessage("");
    invoke("get_archived_tweet_detail", { tweetId })
      .then((result) => setDetail(result || null))
      .catch((reason) => setActionMessage(`加载详情失败：${String(reason)}`))
      .finally(() => setDetailLoading(false));
  };

  const runAudit = async (deep) => {
    auditCancelRef.current = false;
    setAuditing(true);
    setActionMessage("");
    setAuditProgress({ scanned: 0, total: 0, deep });
    let nextOffset = 0;
    let totalScanned = 0;
    let totalComplete = 0;
    let totalCount = 0;
    const allIncomplete = [];
    try {
      while (!auditCancelRef.current) {
        const report = await invoke("audit_archive_completeness", {
          deep,
          limit: 50,
          offset: nextOffset,
        });
        totalScanned += report.scanned || 0;
        totalComplete += report.complete || 0;
        totalCount = report.total ?? totalScanned;
        if (Array.isArray(report.incomplete)) {
          allIncomplete.push(...report.incomplete);
        }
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
    } catch (reason) {
      setActionMessage(`完整性巡检失败：${String(reason)}`);
    } finally {
      setAuditing(false);
    }
  };

  const handleRequeueItems = async (items) => {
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

  const totalPages = Math.max(1, Math.ceil((data.total || 0) / PAGE_SIZE));
  const currentPage = Math.floor(offset / PAGE_SIZE) + 1;

  return (
    <div className="page-stack">
      <header className="page-header">
        <div>
          <h1>归档库</h1>
          <p className="page-subtitle">浏览与检索本地已归档推文、缩略图预览及一键打开本地目录。</p>
        </div>
        <div className="page-actions">
          <Badge variant="outline">共 {data.total} 条</Badge>
          {auditing ? (
            <Button
              size="sm"
              variant="outline"
              onClick={() => {
                auditCancelRef.current = true;
              }}
            >
              停止巡检（{auditProgress ? `${auditProgress.scanned}/${auditProgress.total}` : "…"}）
            </Button>
          ) : (
            <>
              <Button size="sm" variant="outline" onClick={() => runAudit(false)} disabled={loading}>
                快速完整性巡检
              </Button>
              <Button size="sm" variant="outline" onClick={() => runAudit(true)} disabled={loading}>
                SHA-256 深度巡检
              </Button>
            </>
          )}
          <Button size="sm" variant="outline" onClick={() => loadLibrary(offset, query, mediaKind)} disabled={loading}>
            <Icon name="refresh" size={14} />
            刷新
          </Button>
        </div>
      </header>

      <Card>
        <CardContent className="pt-4">
          <form onSubmit={handleSearch} className="space-y-2">
            <div className="flex flex-wrap items-center gap-2">
              <input
                type="search"
                value={query}
                onChange={(event) => setQuery(event.target.value)}
                placeholder="搜索正文关键词、@用户名、昵称或推文 ID…"
                className="settings-input flex-1 min-w-[220px]"
              />
              <div className="flex items-center gap-1 rounded-md border p-0.5">
                {[
                  { key: "all", label: "全部" },
                  { key: "image", label: "图片" },
                  { key: "video", label: "视频" },
                ].map((option) => (
                  <Button
                    key={option.key}
                    type="button"
                    size="sm"
                    variant={mediaKind === option.key ? "default" : "ghost"}
                    onClick={() => {
                      setMediaKind(option.key);
                      setOffset(0);
                    }}
                  >
                    {option.label}
                  </Button>
                ))}
              </div>
              <Button type="submit" size="sm" disabled={loading}>
                搜索
              </Button>
            </div>
            <div className="flex flex-wrap items-center gap-2">
              <input
                type="text"
                value={author}
                onChange={(event) => setAuthor(event.target.value)}
                placeholder="作者 @username"
                className="settings-input w-[160px]"
              />
              <input
                type="text"
                value={tag}
                onChange={(event) => setTag(event.target.value)}
                placeholder="标签筛选"
                className="settings-input w-[140px]"
              />
              <input
                type="date"
                value={since}
                onChange={(event) => setSince(event.target.value)}
                aria-label="归档起始日期"
                className="settings-input w-[150px]"
              />
              <input
                type="date"
                value={until}
                onChange={(event) => setUntil(event.target.value)}
                aria-label="归档结束日期"
                className="settings-input w-[150px]"
              />
            </div>
          </form>
          {error && <p className="mt-2 text-xs text-destructive">{error}</p>}
          {actionMessage && <p className="mt-2 text-xs text-muted-foreground">{actionMessage}</p>}
        </CardContent>
      </Card>

      {auditReport && auditReport.incomplete.length > 0 && (
        <Card>
          <CardHeader className="pb-2">
            <div className="flex flex-wrap items-center justify-between gap-2">
              <div>
                <CardTitle className="text-sm">
                  发现 {auditReport.incomplete.length} 条残缺归档（{auditReport.deep ? "SHA-256 深度" : "快速"}扫描）
                </CardTitle>
                <CardDescription className="text-xs">
                  可一键重新入队补齐缺失或损坏的媒体文件，或打开对应本地目录检查。
                </CardDescription>
              </div>
              <Button
                size="sm"
                disabled={requeueBusy}
                onClick={() => handleRequeueItems(auditReport.incomplete)}
              >
                {requeueBusy ? "入队中…" : `一键重新入队补齐 (${auditReport.incomplete.length})`}
              </Button>
            </div>
          </CardHeader>
          <CardContent className="space-y-2 pt-0">
            {auditReport.incomplete.slice(0, 20).map((item) => (
              <div key={item.tweet_id} className="flex items-center justify-between gap-2 rounded border p-2 text-xs">
                <div className="min-w-0">
                  <strong>{item.username ? `@${item.username}` : `Tweet ${item.tweet_id}`}</strong>{" "}
                  <span className="text-muted-foreground font-mono">#{item.tweet_id}</span>
                  <div className="text-destructive truncate">{item.issues.join("；")}</div>
                </div>
                <div className="flex items-center gap-1.5 shrink-0">
                  <Button
                    size="sm"
                    variant="outline"
                    disabled={requeueBusy}
                    onClick={() => handleRequeueItems([item])}
                  >
                    重新入队
                  </Button>
                  <Button size="sm" variant="ghost" onClick={() => handleOpenFolder(item.archive_directory)}>
                    打开目录
                  </Button>
                </div>
              </div>
            ))}
          </CardContent>
        </Card>
      )}

      {detail && (
        <Card>
          <CardHeader className="pb-2">
            <div className="flex items-center justify-between gap-2">
              <div>
                <CardTitle className="text-sm">
                  {detail.display_name || (detail.username ? `@${detail.username}` : `Tweet ${detail.tweet_id}`)}
                </CardTitle>
                <CardDescription className="text-xs font-mono">
                  {detail.username ? `@${detail.username} · ` : ""}#{detail.tweet_id} · {detail.archived_at}
                </CardDescription>
              </div>
              <Button size="sm" variant="ghost" onClick={() => setDetail(null)}>
                关闭详情
              </Button>
            </div>
          </CardHeader>
          <CardContent className="space-y-3 pt-0">
            <p className="text-xs whitespace-pre-wrap">{detail.text || "（无正文）"}</p>
            {Array.isArray(detail.tags) && detail.tags.length > 0 && (
              <div className="flex flex-wrap gap-1">
                {detail.tags.map((t) => (
                  <Badge key={t} variant="outline" className="text-[11px]">#{t}</Badge>
                ))}
              </div>
            )}
            <div className="text-[11px] font-mono text-muted-foreground break-all">
              目录：{detail.archive_directory}
            </div>
            {Array.isArray(detail.media) && detail.media.length > 0 && (
              <div className="grid gap-2 sm:grid-cols-2 lg:grid-cols-4">
                {detail.media.map((m) => (
                  <div key={m.media_index} className="rounded border p-1.5 text-[11px]">
                    {m.full_path && /\.(jpg|jpeg|png|webp|gif)$/i.test(m.full_path) && (
                      <img
                        src={convertFileSrc(m.full_path)}
                        alt={m.relative_path}
                        loading="lazy"
                        className="mb-1 aspect-video w-full rounded object-cover bg-muted"
                      />
                    )}
                    <div className="font-mono truncate">{m.relative_path}</div>
                  </div>
                ))}
              </div>
            )}
            <div className="flex flex-wrap gap-2 pt-2 border-t">
              <Button size="sm" variant="outline" onClick={() => handleOpenFolder(detail.archive_directory)}>
                <Icon name="folder" size={13} />
                打开本地文件夹
              </Button>
              <Button size="sm" variant="outline" onClick={() => handleCopyLink(detail)}>
                复制原帖链接
              </Button>
            </div>
          </CardContent>
        </Card>
      )}

      {loading ? (
        <Card>
          <CardContent className="py-8 text-center text-sm text-muted-foreground">正在加载本地归档库…</CardContent>
        </Card>
      ) : data.items.length === 0 ? (
        <Card>
          <CardContent className="py-8 text-center text-sm text-muted-foreground">
            暂无匹配的已归档推文。
          </CardContent>
        </Card>
      ) : (
        <div className="grid gap-3 md:grid-cols-2 lg:grid-cols-3">
          {data.items.map((item) => {
            const isImagePreview =
              item.preview_path && /\.(jpg|jpeg|png|webp|gif)$/i.test(item.preview_path);
            return (
              <Card key={item.tweet_id} className="flex flex-col justify-between overflow-hidden">
                {isImagePreview && (
                  <div className="aspect-video w-full overflow-hidden bg-muted">
                    <img
                      src={convertFileSrc(item.preview_path)}
                      alt={item.tweet_id}
                      loading="lazy"
                      className="h-full w-full object-cover"
                    />
                  </div>
                )}
                <CardHeader className="pb-2">
                  <div className="flex items-center justify-between gap-2">
                    <CardTitle className="text-sm truncate">
                      {item.display_name || (item.username ? `@${item.username}` : `Tweet ${item.tweet_id}`)}
                    </CardTitle>
                    <Badge variant="secondary" className="shrink-0 text-[11px]">
                      {formatMediaBadge(item)}
                    </Badge>
                  </div>
                  <CardDescription className="text-xs truncate">
                    {item.username ? `@${item.username} · ` : ""}
                    {item.archived_at}
                  </CardDescription>
                </CardHeader>
                <CardContent className="flex flex-1 flex-col justify-between gap-3 pt-0">
                  <p className="text-xs text-muted-foreground line-clamp-3 whitespace-pre-wrap">
                    {item.text || "（无正文）"}
                  </p>
                  <div className="flex items-center justify-between gap-2 pt-2 border-t">
                    <div className="flex items-center gap-1.5">
                      <Button
                        type="button"
                        size="sm"
                        variant="outline"
                        onClick={() => handleOpenFolder(item.archive_directory)}
                      >
                        <Icon name="folder" size={13} />
                        打开目录
                      </Button>
                      <Button
                        type="button"
                        size="sm"
                        variant="ghost"
                        disabled={detailLoading}
                        onClick={() => handleOpenDetail(item.tweet_id)}
                      >
                        详情
                      </Button>
                    </div>
                    <Button
                      type="button"
                      size="sm"
                      variant="ghost"
                      onClick={() => handleCopyLink(item)}
                    >
                      复制链接
                    </Button>
                  </div>
                </CardContent>
              </Card>
            );
          })}
        </div>
      )}

      {data.total > PAGE_SIZE && (
        <div className="flex items-center justify-between pt-2">
          <span className="text-xs text-muted-foreground">
            第 {currentPage} / {totalPages} 页（共 {data.total} 条）
          </span>
          <div className="flex items-center gap-2">
            <Button
              size="sm"
              variant="outline"
              disabled={offset === 0 || loading}
              onClick={() => setOffset(Math.max(0, offset - PAGE_SIZE))}
            >
              上一页
            </Button>
            <Button
              size="sm"
              variant="outline"
              disabled={offset + PAGE_SIZE >= data.total || loading}
              onClick={() => setOffset(offset + PAGE_SIZE)}
            >
              下一页
            </Button>
          </div>
        </div>
      )}
    </div>
  );
}
