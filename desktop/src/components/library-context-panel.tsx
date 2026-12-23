import { useState } from "react";
import type { FormEvent, ReactElement } from "react";
import { convertFileSrc } from "@tauri-apps/api/core";
import { Badge } from "./ui/badge";
import { Button } from "./ui/button";
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "./ui/card";
import Icon from "./icon.tsx";
import { isImageMedia, isVideoMedia } from "./library-lightbox.tsx";
import type {
  ArchivedLibraryDetail,
  ArchivedLibraryMediaItem,
} from "../types/generated/index.ts";

export type LibraryMediaItem = ArchivedLibraryMediaItem & {
  full_path?: string | null;
};

export type LibraryTweetDetail = Omit<ArchivedLibraryDetail, "media"> & {
  media: LibraryMediaItem[];
  preview_path?: string | null;
  telegram_message_link?: string | null;
};

export interface LibraryTweetContext {
  ancestors: LibraryTweetDetail[];
  missing_ancestor_id: string | null;
  replies: LibraryTweetDetail[];
  quoted: {
    tweet_id: string;
    detail: LibraryTweetDetail | null;
  } | null;
}

interface ContextMiniCardProps {
  item: LibraryTweetDetail;
  roleLabel: string;
  onSelect: (tweetId: string) => void;
}

function ContextMiniCard({ item, roleLabel, onSelect }: ContextMiniCardProps): ReactElement {
  const thumb =
    item.preview_path && isImageMedia({ relative_path: item.preview_path, full_path: item.preview_path })
      ? convertFileSrc(item.preview_path)
      : "";
  return (
    <button
      type="button"
      className="library-context-node"
      onClick={() => onSelect(item.tweet_id)}
    >
      <div className="library-context-node-head">
        <Badge variant="secondary">{roleLabel}</Badge>
        <span className="library-context-author">
          {item.display_name || (item.username ? `@${item.username}` : `Tweet ${item.tweet_id}`)}
        </span>
        <span className="library-context-meta">
          {item.username ? `@${item.username} · ` : ""}#{item.tweet_id}
        </span>
      </div>
      <div className="library-context-node-body">
        {thumb && <img src={thumb} alt={item.tweet_id} loading="lazy" className="library-context-thumb" />}
        <p className="library-context-text">{item.text || "（无正文）"}</p>
      </div>
    </button>
  );
}

export interface LibraryContextPanelProps {
  detail: LibraryTweetDetail | null;
  context: LibraryTweetContext | null;
  contextLoading: boolean;
  onClose: () => void;
  onSelectTweet: (tweetId: string) => void;
  onOpenFolder: (archiveDirectory: string) => void;
  onCopyLink: (detail: LibraryTweetDetail) => void;
  onPushToTelegram?: (tweetIds: string[]) => void;
  onRedownloadLocal?: (details: LibraryTweetDetail[]) => void;
  onOpenLightbox: (media: LibraryMediaItem[], index: number) => void;
  onAddTag: (tweetId: string, tag: string) => void | Promise<void>;
  onRemoveTag: (tweetId: string, tag: string) => void | Promise<void>;
}

export default function LibraryContextPanel({
  detail,
  context,
  contextLoading,
  onClose,
  onSelectTweet,
  onOpenFolder,
  onCopyLink,
  onPushToTelegram,
  onRedownloadLocal,
  onOpenLightbox,
  onAddTag,
  onRemoveTag,
}: LibraryContextPanelProps): ReactElement | null {
  const [newTag, setNewTag] = useState("");
  const [tagBusy, setTagBusy] = useState(false);

  if (!detail) return null;

  const submitTag = async (event: FormEvent<HTMLFormElement>) => {
    event.preventDefault();
    const cleaned = newTag.trim();
    if (!cleaned) return;
    setTagBusy(true);
    try {
      await onAddTag(detail.tweet_id, cleaned);
      setNewTag("");
    } finally {
      setTagBusy(false);
    }
  };

  return (
    <Card className="library-detail-card">
      <CardHeader>
        <div className="library-detail-header">
          <div>
            <CardTitle>
              {detail.display_name || (detail.username ? `@${detail.username}` : `Tweet ${detail.tweet_id}`)}
            </CardTitle>
            <CardDescription className="library-mono">
              {detail.username ? `@${detail.username} · ` : ""}#{detail.tweet_id} · {detail.archived_at}
            </CardDescription>
          </div>
          <Button type="button" size="sm" variant="ghost" onClick={onClose}>
            关闭详情
          </Button>
        </div>
      </CardHeader>
      <CardContent className="library-detail-body">
        {contextLoading ? (
          <p className="library-muted-note">正在加载回复链与引用关系…</p>
        ) : context && (context.ancestors.length > 0 || context.missing_ancestor_id) ? (
          <div className="library-context-section">
            <div className="library-section-label">上游回复链（Thread）</div>
            {context.missing_ancestor_id && (
              <div className="library-missing-link">
                上游推文 #{context.missing_ancestor_id} 尚未归档到本地
              </div>
            )}
            <div className="library-context-chain">
              {context.ancestors.map((node, idx) => (
                <ContextMiniCard
                  key={node.tweet_id}
                  item={node}
                  roleLabel={`上级 #${idx + 1}`}
                  onSelect={onSelectTweet}
                />
              ))}
            </div>
          </div>
        ) : null}

        <p className="library-detail-text">{detail.text || "（无正文）"}</p>

        <div className="library-tag-editor">
          <div className="library-tag-list">
            {(detail.tags || []).map((tag) => (
              <span key={tag} className="library-tag-pill">
                #{tag}
                <button
                  type="button"
                  className="library-tag-remove"
                  aria-label={`移除标签 ${tag}`}
                  onClick={() => onRemoveTag(detail.tweet_id, tag)}
                >
                  ×
                </button>
              </span>
            ))}
          </div>
          <form onSubmit={submitTag} className="library-tag-form">
            <input
              type="text"
              value={newTag}
              onChange={(event) => setNewTag(event.target.value)}
              placeholder="添加标签…"
              className="library-input library-input-sm"
            />
            <Button type="submit" size="sm" variant="outline" disabled={tagBusy || !newTag.trim()}>
              + 标签
            </Button>
          </form>
        </div>

        {context?.quoted && (
          <div className="library-context-section">
            <div className="library-section-label">引用推文（Quoted Tweet）</div>
            {context.quoted.detail ? (
              <ContextMiniCard
                item={context.quoted.detail}
                roleLabel="引用"
                onSelect={onSelectTweet}
              />
            ) : (
              <div className="library-missing-link">
                引用推文 #{context.quoted.tweet_id} 尚未归档到本地
              </div>
            )}
          </div>
        )}

        <div className="library-mono library-path-line">目录：{detail.archive_directory}</div>

        {Array.isArray(detail.media) && detail.media.length > 0 && (
          <div className="library-media-grid">
            {detail.media.map((media, idx) => {
              const src = media.full_path ? convertFileSrc(media.full_path) : "";
              const video = isVideoMedia(media);
              const image = isImageMedia(media);
              return (
                <button
                  key={media.media_index}
                  type="button"
                  className="library-media-tile"
                  onClick={() => onOpenLightbox(detail.media, idx)}
                >
                  {src && image ? (
                    <img src={src} alt={media.relative_path} loading="lazy" className="library-media-thumb" />
                  ) : src && video ? (
                    <div className="library-media-video-badge">
                      <Icon name="play" size={20} />
                      <span>播放视频</span>
                    </div>
                  ) : (
                    <div className="library-media-video-badge">
                      <Icon name="file" size={18} />
                      <span>{media.media_type}</span>
                    </div>
                  )}
                  <span className="library-media-name">{media.relative_path}</span>
                </button>
              );
            })}
          </div>
        )}

        {context && context.replies.length > 0 && (
          <div className="library-context-section">
            <div className="library-section-label">后续回复（{context.replies.length}）</div>
            <div className="library-context-chain">
              {context.replies.map((node) => (
                <ContextMiniCard
                  key={node.tweet_id}
                  item={node}
                  roleLabel="回复"
                  onSelect={onSelectTweet}
                />
              ))}
            </div>
          </div>
        )}

        <div className="library-detail-footer">
          <Button type="button" size="sm" variant="outline" onClick={() => onOpenFolder(detail.archive_directory)}>
            <Icon name="folder" size={13} />
            打开本地文件夹
          </Button>
          {onPushToTelegram && (
            <Button type="button" size="sm" variant="outline" onClick={() => onPushToTelegram([detail.tweet_id])}>
              手动推送至 Telegram
            </Button>
          )}
          {detail.local_media_purged_at && detail.telegram_message_link && (
            <Button
              type="button"
              size="sm"
              variant="outline"
              onClick={() => window.open(detail.telegram_message_link ?? "", "_blank", "noopener,noreferrer")}
            >
              打开 Telegram 消息
            </Button>
          )}
          {detail.local_media_purged_at && onRedownloadLocal && (
            <Button type="button" size="sm" variant="outline" onClick={() => onRedownloadLocal([detail])}>
              重新下载到本地
            </Button>
          )}
          <Button type="button" size="sm" variant="outline" onClick={() => onCopyLink(detail)}>
            复制原帖链接
          </Button>
        </div>
      </CardContent>
    </Card>
  );
}
