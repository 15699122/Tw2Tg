import React, { useCallback, useEffect, useState } from "react";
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
  const [mediaKind, setMediaKind] = useState("all");
  const [offset, setOffset] = useState(0);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState("");
  const [data, setData] = useState({ items: [], total: 0, limit: PAGE_SIZE, offset: 0 });
  const [actionMessage, setActionMessage] = useState("");
  const [auditing, setAuditing] = useState(false);
  const [auditReport, setAuditReport] = useState(null);

  const loadLibrary = useCallback(
    (nextOffset = offset, nextQuery = query, nextKind = mediaKind) => {
      setLoading(true);
      setError("");
      invoke("list_archived_library", {
        request: {
          query: nextQuery.trim() || null,
          media_kind: nextKind === "all" ? null : nextKind,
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
    [mediaKind, offset, query],
  );

  useEffect(() => {
    loadLibrary(offset, query, mediaKind);
  }, [offset, mediaKind]);

  const handleSearch = (event) => {
    event.preventDefault();
    setOffset(0);
    loadLibrary(0, query, mediaKind);
  };

  const handleOpenFolder = (archiveDirectory) => {
    setActionMessage("");
    invoke("open_archived_tweet_folder", { archiveDirectory })
      .catch((reason) => setActionMessage(`打开目录失败：${String(reason)}`));
  };

  const runAudit = (deep) => {
    setAuditing(true);
    setActionMessage("");
    invoke("audit_archive_completeness", { deep, limit: 100 })
      .then((report) => {
        setAuditReport(report);
        setActionMessage(
          `完整性巡检完成（${deep ? "SHA-256 深度" : "快速"}）：扫描 ${report.scanned} 条，完整 ${report.complete} 条，残缺 ${report.incomplete.length} 条。`,
        );
      })
      .catch((reason) => setActionMessage(`完整性巡检失败：${String(reason)}`))
      .finally(() => setAuditing(false));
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
          <Button size="sm" variant="outline" onClick={() => runAudit(false)} disabled={auditing || loading}>
            {auditing ? "巡检中…" : "快速完整性巡检"}
          </Button>
          <Button size="sm" variant="outline" onClick={() => runAudit(true)} disabled={auditing || loading}>
            SHA-256 深度巡检
          </Button>
          <Button size="sm" variant="outline" onClick={() => loadLibrary(offset, query, mediaKind)} disabled={loading}>
            <Icon name="refresh" size={14} />
            刷新
          </Button>
        </div>
      </header>

      <Card>
        <CardContent className="pt-4">
          <form onSubmit={handleSearch} className="flex flex-wrap items-center gap-2">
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
          </form>
          {error && <p className="mt-2 text-xs text-destructive">{error}</p>}
          {actionMessage && <p className="mt-2 text-xs text-muted-foreground">{actionMessage}</p>}
        </CardContent>
      </Card>

      {auditReport && auditReport.incomplete.length > 0 && (
        <Card>
          <CardHeader className="pb-2">
            <CardTitle className="text-sm">
              发现 {auditReport.incomplete.length} 条残缺归档（{auditReport.deep ? "SHA-256 深度" : "快速"}扫描）
            </CardTitle>
            <CardDescription className="text-xs">
              请检查对应本地目录或在原帖页面重新触发归档以补齐缺失文件。
            </CardDescription>
          </CardHeader>
          <CardContent className="space-y-2 pt-0">
            {auditReport.incomplete.slice(0, 20).map((item) => (
              <div key={item.tweet_id} className="flex items-center justify-between gap-2 rounded border p-2 text-xs">
                <div className="min-w-0">
                  <strong>{item.username ? `@${item.username}` : `Tweet ${item.tweet_id}`}</strong>{" "}
                  <span className="text-muted-foreground">#{item.tweet_id}</span>
                  <div className="text-destructive truncate">{item.issues.join("；")}</div>
                </div>
                <Button size="sm" variant="outline" onClick={() => handleOpenFolder(item.archive_directory)}>
                  打开目录
                </Button>
              </div>
            ))}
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
                    <Button
                      type="button"
                      size="sm"
                      variant="outline"
                      onClick={() => handleOpenFolder(item.archive_directory)}
                    >
                      <Icon name="folder" size={13} />
                      打开目录
                    </Button>
                    <a
                      href={buildTweetUrl(item)}
                      target="_blank"
                      rel="noreferrer"
                      className="text-xs text-muted-foreground hover:underline"
                    >
                      原帖 #{item.tweet_id.slice(-6)}
                    </a>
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
