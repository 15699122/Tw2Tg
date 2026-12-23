import { useCallback, useEffect, useState } from "react";
import type { ReactElement } from "react";
import { invoke } from "@tauri-apps/api/core";
import { ask } from "@tauri-apps/plugin-dialog";
import { Badge } from "./ui/badge";
import { Button } from "./ui/button";
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "./ui/card";
import type {
  LibraryPurgePreview,
  LibraryPurgeResult,
  LibraryStorageStats,
} from "../types/generated/index.ts";

const RETENTION_OPTIONS = [
  { days: 0, label: "0 天（全部已确认）" },
  { days: 7, label: "7 天" },
  { days: 30, label: "30 天（推荐）" },
  { days: 90, label: "90 天" },
] as const;

function formatBytes(bytes: number | null | undefined): string {
  const value = Number(bytes || 0);
  if (value < 1024) return `${value} B`;
  if (value < 1024 * 1024) return `${(value / 1024).toFixed(1)} KB`;
  if (value < 1024 * 1024 * 1024) return `${(value / (1024 * 1024)).toFixed(2)} MB`;
  return `${(value / (1024 * 1024 * 1024)).toFixed(2)} GB`;
}

export interface LibraryStorageCardProps {
  onRefreshLibrary?: (resetPage?: boolean) => void | Promise<void>;
  onMessage: (message: string) => void;
  onClose: () => void;
}

export default function LibraryStorageCard({
  onRefreshLibrary,
  onMessage,
  onClose,
}: LibraryStorageCardProps): ReactElement {
  const [stats, setStats] = useState<LibraryStorageStats | null>(null);
  const [minAgeDays, setMinAgeDays] = useState(30);
  const [preview, setPreview] = useState<LibraryPurgePreview | null>(null);
  const [loading, setLoading] = useState(false);
  const [purging, setPurging] = useState(false);

  const loadStatsAndPreview = useCallback(
    async (days: number) => {
      setLoading(true);
      try {
        const [nextStats, nextPreview] = await Promise.all([
          invoke<LibraryStorageStats>("get_library_storage_stats"),
          invoke<LibraryPurgePreview>("preview_library_purge", { minAgeDays: days }),
        ]);
        setStats(nextStats);
        setPreview(nextPreview);
      } catch (reason: unknown) {
        onMessage(`读取空间统计失败：${String(reason)}`);
      } finally {
        setLoading(false);
      }
    },
    [onMessage],
  );

  useEffect(() => {
    void loadStatsAndPreview(minAgeDays);
  }, [loadStatsAndPreview, minAgeDays]);

  const handlePurge = async () => {
    if (!preview || preview.existing_files === 0) return;
    const confirmed = await ask(
      `确认执行一键瘦身？将删除 ${preview.eligible_tweets} 条已确认投递 Telegram 且超过 ${minAgeDays} 天的推文的 ${preview.existing_files} 个本地原文件（预计释放 ${formatBytes(preview.reclaimable_bytes)}）。数据库记录、标签、缩略图与 Telegram 消息链接会保留，且操作不可撤销。`,
    );
    if (!confirmed) return;
    setPurging(true);
    try {
      const result = await invoke<LibraryPurgeResult>("execute_library_purge", { minAgeDays });
      onMessage(
        `空间瘦身完成：清理 ${result.purged_tweets} 条推文 / ${result.deleted_files} 个本地原文件，释放 ${formatBytes(result.freed_bytes)}。`,
      );
      await loadStatsAndPreview(minAgeDays);
      if (onRefreshLibrary) {
        await onRefreshLibrary(true);
      }
    } catch (reason: unknown) {
      onMessage(`执行瘦身失败：${String(reason)}`);
    } finally {
      setPurging(false);
    }
  };

  return (
    <Card className="library-rules-card">
      <CardHeader>
        <div className="library-detail-header">
          <div>
            <CardTitle>空间统计与一键瘦身</CardTitle>
            <CardDescription>
              按作者与 Telegram 投递状态统计本地媒体占用；仅清理经 Bot API 确认送达且超过保留期的本地原文件，保留元数据与缩略图。
            </CardDescription>
          </div>
          <div className="library-inline-actions">
            <Button type="button" size="sm" variant="outline" disabled={loading || purging} onClick={() => loadStatsAndPreview(minAgeDays)}>
              {loading ? "统计中…" : "重新扫描"}
            </Button>
            <Button type="button" size="sm" variant="ghost" onClick={onClose}>
              收起
            </Button>
          </div>
        </div>
      </CardHeader>
      <CardContent className="library-rules-body">
        {stats && (
          <div className="library-inline-actions" style={{ flexWrap: "wrap", gap: "8px" }}>
            <Badge variant="outline">归档总计：{stats.total_tweets} 条</Badge>
            <Badge variant="outline">本地原文件：{stats.archived_media_files} 个（{formatBytes(stats.total_bytes)}）</Badge>
            <Badge variant="success">已确认未瘦身：{stats.sent_unpurged_tweets} 条</Badge>
            <Badge variant="secondary">队列中：{stats.pending_tweets} 条</Badge>
            <Badge variant="secondary">未投递：{stats.unsent_tweets} 条</Badge>
            <Badge variant="outline">已瘦身：{stats.purged_tweets} 条</Badge>
          </div>
        )}

        <div className="library-rule-form" style={{ marginTop: "8px" }}>
          <label htmlFor="library-purge-days" className="library-section-label">保留天数：</label>
          <select
            id="library-purge-days"
            className="library-input"
            value={minAgeDays}
            disabled={loading || purging}
            onChange={(event) => setMinAgeDays(Number(event.target.value))}
          >
            {RETENTION_OPTIONS.map((option) => (
              <option key={option.days} value={option.days}>
                {option.label}
              </option>
            ))}
          </select>
          <Button
            type="button"
            size="sm"
            variant="destructive"
            disabled={loading || purging || !preview || preview.existing_files === 0}
            onClick={handlePurge}
          >
            {purging
              ? "清理中…"
              : preview && preview.existing_files > 0
                ? `一键瘦身（释放 ${formatBytes(preview.reclaimable_bytes)}）`
                : "暂无可清理文件"}
          </Button>
        </div>

        {preview && (
          <p className="library-muted-note">
            Dry-run 预估：超过 {minAgeDays} 天且已确认送达的可清理推文 <strong>{preview.eligible_tweets}</strong> 条，
            本地原文件 <strong>{preview.existing_files}</strong> 个，预计释放 <strong>{formatBytes(preview.reclaimable_bytes)}</strong>。
            {preview.skipped_unsafe_paths > 0 && `（已拦截 ${preview.skipped_unsafe_paths} 个异常或越界路径）`}
          </p>
        )}

        {stats && stats.by_author && stats.by_author.length > 0 && (
          <div className="library-rule-list">
            {stats.by_author.slice(0, 10).map((entry, idx) => (
              <div key={`${entry.username || "unknown"}-${idx}`} className="library-rule-row">
                <div className="library-rule-info">
                  <strong>{entry.username ? `@${entry.username}` : entry.display_name || "未知作者"}</strong>
                  <Badge variant="outline">{entry.tweet_count} 条</Badge>
                  <Badge variant="secondary">{entry.file_count} 个本地文件</Badge>
                  {entry.purged_tweet_count > 0 && (
                    <Badge variant="outline">已瘦身 {entry.purged_tweet_count}</Badge>
                  )}
                </div>
                <span className="mono-inline">{formatBytes(entry.total_bytes)}</span>
              </div>
            ))}
          </div>
        )}
      </CardContent>
    </Card>
  );
}
