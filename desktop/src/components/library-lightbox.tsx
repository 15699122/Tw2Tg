import { useEffect } from "react";
import type { ReactElement } from "react";
import { convertFileSrc } from "@tauri-apps/api/core";
import { Button } from "./ui/button";

export interface MediaLikeItem {
  media_type?: string | null;
  relative_path?: string | null;
  full_path?: string | null;
}

export interface LibraryLightboxProps {
  items: readonly MediaLikeItem[];
  index: number;
  onIndexChange: (index: number) => void;
  onClose: () => void;
}

export function isVideoMedia(item: MediaLikeItem | null | undefined): boolean {
  if (!item) return false;
  const kind = String(item.media_type || "").toLowerCase();
  if (kind === "video" || kind === "animated_gif" || kind === "gif") return true;
  return /\.(mp4|webm|mov|m4v)$/i.test(item.relative_path || item.full_path || "");
}

export function isImageMedia(item: MediaLikeItem | null | undefined): boolean {
  if (!item) return false;
  const kind = String(item.media_type || "").toLowerCase();
  if (kind === "photo" || kind === "image") return true;
  return /\.(jpg|jpeg|png|webp|gif)$/i.test(item.relative_path || item.full_path || "");
}

export default function LibraryLightbox({
  items,
  index,
  onIndexChange,
  onClose,
}: LibraryLightboxProps): ReactElement | null {
  const active = Array.isArray(items) && index >= 0 && index < items.length ? items[index] : null;
  const count = Array.isArray(items) ? items.length : 0;

  useEffect(() => {
    if (!active) return undefined;
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.key === "Escape") {
        event.preventDefault();
        onClose();
      } else if (event.key === "ArrowLeft" && count > 1) {
        event.preventDefault();
        onIndexChange((index - 1 + count) % count);
      } else if (event.key === "ArrowRight" && count > 1) {
        event.preventDefault();
        onIndexChange((index + 1) % count);
      }
    };
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, [active, count, index, onClose, onIndexChange]);

  if (!active) return null;

  const src = active.full_path ? convertFileSrc(active.full_path) : "";
  const video = isVideoMedia(active);

  return (
    <div
      className="library-lightbox-backdrop"
      role="dialog"
      aria-modal="true"
      aria-label="媒体预览灯箱"
      onClick={onClose}
    >
      <div className="library-lightbox-dialog" onClick={(event) => event.stopPropagation()}>
        <div className="library-lightbox-bar">
          <span className="library-lightbox-caption">
            {count > 1 ? `${index + 1} / ${count} · ` : ""}
            {active.relative_path}
          </span>
          <div className="library-lightbox-actions">
            {count > 1 && (
              <>
                <Button
                  type="button"
                  size="sm"
                  variant="outline"
                  onClick={() => onIndexChange((index - 1 + count) % count)}
                >
                  上一张 (←)
                </Button>
                <Button
                  type="button"
                  size="sm"
                  variant="outline"
                  onClick={() => onIndexChange((index + 1) % count)}
                >
                  下一张 (→)
                </Button>
              </>
            )}
            <Button type="button" size="sm" variant="outline" onClick={onClose}>
              关闭 (ESC)
            </Button>
          </div>
        </div>
        <div className="library-lightbox-stage">
          {!src ? (
            <div className="library-lightbox-missing">本地媒体文件不存在或不可读：{active.relative_path}</div>
          ) : video ? (
            <video
              key={src}
              src={src}
              controls
              autoPlay
              playsInline
              className="library-lightbox-media"
            />
          ) : (
            <img
              key={src}
              src={src}
              alt={active.relative_path ?? ""}
              className="library-lightbox-media"
            />
          )}
        </div>
      </div>
    </div>
  );
}
