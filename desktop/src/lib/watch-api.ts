import { invoke } from "@tauri-apps/api/core";
import type {
  RefreshWatchCookiesResult,
  TriggerWatchNowResult,
  UpsertWatchTargetRequest,
  WatchConfig,
  WatchRunDto,
  WatchRunEvent,
  WatchRuntimeStatus,
  WatchTargetDto,
} from "../types/generated/index.ts";

export interface WatchNotificationPayload {
  category: "complete" | "attention";
  title: string;
  body: string;
}

export function listWatchTargets(): Promise<WatchTargetDto[]> {
  return invoke<WatchTargetDto[]>("list_watch_targets");
}

export function upsertWatchTarget(request: UpsertWatchTargetRequest): Promise<WatchTargetDto> {
  return invoke<WatchTargetDto>("upsert_watch_target", { request });
}

export function deleteWatchTarget(targetId: string): Promise<boolean> {
  return invoke<boolean>("delete_watch_target", { targetId });
}

export function toggleWatchTarget(targetId: string, enabled: boolean): Promise<WatchTargetDto> {
  return invoke<WatchTargetDto>("toggle_watch_target", { targetId, enabled });
}

export function triggerWatchTargetNow(targetId: string): Promise<TriggerWatchNowResult> {
  return invoke<TriggerWatchNowResult>("trigger_watch_target_now", { targetId });
}

export function listWatchRuns(targetId?: string | null, limit = 20): Promise<WatchRunDto[]> {
  return invoke<WatchRunDto[]>("list_watch_runs", {
    targetId: targetId ?? null,
    limit,
  });
}

export function getWatchRuntimeStatus(): Promise<WatchRuntimeStatus> {
  return invoke<WatchRuntimeStatus>("get_watch_runtime_status");
}

export function updateWatchSettings(config: WatchConfig): Promise<WatchRuntimeStatus> {
  return invoke<WatchRuntimeStatus>("update_watch_settings", { config });
}

export function refreshWatchCookiesAndResume(
  targetId?: string | null,
  triggerNow = false,
): Promise<RefreshWatchCookiesResult> {
  return invoke<RefreshWatchCookiesResult>("refresh_watch_cookies_and_resume", {
    targetId: targetId ?? null,
    triggerNow,
  });
}

export async function listenWatchStatusChanged(
  handler: (payload: WatchRuntimeStatus | null) => void,
): Promise<() => void> {
  try {
    const { listen } = await import("@tauri-apps/api/event");
    return await listen<WatchRuntimeStatus>("watch:status-changed", (event) => {
      handler(event?.payload ?? null);
    });
  } catch {
    return () => {};
  }
}

export async function listenWatchRunCompleted(
  handler: (payload: WatchRunEvent | null) => void,
): Promise<() => void> {
  try {
    const { listen } = await import("@tauri-apps/api/event");
    return await listen<WatchRunEvent>("watch:run-completed", (event) => {
      handler(event?.payload ?? null);
    });
  } catch {
    return () => {};
  }
}

/**
 * Decide whether a completed Watch run should emit a desktop notification.
 *
 * Silent on empty runs (`new_enqueued === 0 && !needs_attention`) and
 * queue-paused skips so background polling never spams the user.
 */
export function buildWatchNotification(
  event: WatchRunEvent | null | undefined,
): WatchNotificationPayload | null {
  if (!event || event.status === "SKIPPED_QUEUE_PAUSED") {
    return null;
  }
  const isBookmarks = event.source_type === "bookmarks";
  if (event.needs_attention) {
    const isAuth =
      event.status === "AUTH_PAUSED" || event.error_code === "AUTH_REQUIRED";
    if (isBookmarks) {
      return {
        category: "attention",
        title: isAuth ? "X 书签巡检需要重新登录 Cookie" : "X 书签定时巡检已熔断暂停",
        body: isAuth
          ? "X 书签定时巡检因登录态或 Cookie 失效已自动暂停，请刷新浏览器登录态或更新 Cookies 后恢复。"
          : `X 书签定时巡检连续失败已自动暂停（${event.error_message || event.error_code || "未知错误"}）。`,
      };
    }
    return {
      category: "attention",
      title: isAuth ? "XArchive 定时巡检鉴权失效" : "XArchive 定时巡检已熔断暂停",
      body: isAuth
        ? `监控账号 @${event.username} 因登录态或 Cookie 失效已自动暂停，请重新登录或更新 Cookies 后恢复。`
        : `监控账号 @${event.username} 连续巡检失败已自动暂停（${event.error_message || event.error_code || "未知错误"}）。`,
    };
  }
  if (event.new_enqueued > 0) {
    if (isBookmarks) {
      return {
        category: "complete",
        title: "X 书签定时巡检发现新推文",
        body: `X 书签定时巡检发现 ${event.new_enqueued} 条新推文并已加入归档队列。`,
      };
    }
    return {
      category: "complete",
      title: "XArchive 定时巡检发现新推文",
      body: `账号 @${event.username} 新发现 ${event.new_enqueued} 条推文并已加入归档队列。`,
    };
  }
  return null;
}

export function formatWatchCountdown(
  iso: string | null | undefined,
  nowMs: number = Date.now(),
): string {
  if (!iso) return "未排程";
  const targetMs = Date.parse(iso);
  if (!Number.isFinite(targetMs)) return iso;
  const diffSec = Math.round((targetMs - nowMs) / 1000);
  if (diffSec <= 0) return "即将执行";
  if (diffSec < 60) return `${diffSec} 秒后`;
  const mins = Math.floor(diffSec / 60);
  if (mins < 60) return `${mins} 分钟后`;
  const hours = Math.floor(mins / 60);
  const remMins = mins % 60;
  if (hours < 24) {
    return remMins > 0 ? `${hours} 小时 ${remMins} 分后` : `${hours} 小时后`;
  }
  const days = Math.floor(hours / 24);
  const remHours = hours % 24;
  return remHours > 0 ? `${days} 天 ${remHours} 小时后` : `${days} 天后`;
}
