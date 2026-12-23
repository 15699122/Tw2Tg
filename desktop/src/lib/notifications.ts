export type NotificationSoundSource = "builtin" | "custom";

export interface NotificationSettings {
  sound_enabled: boolean;
  sound_source: NotificationSoundSource | string;
  custom_sound_path: string | null;
  sound_volume: number;
  desktop_toast_enabled: boolean;
  notify_on_complete: boolean;
  notify_on_attention: boolean;
  suppress_when_focused: boolean;
}

export interface NotificationAudioPayload {
  mime: string;
  data_base64: string;
}

export type NotificationSoundMode = "muted" | "custom" | "builtin_fallback" | "builtin";

export interface PlayNotificationSoundResult {
  mode: NotificationSoundMode;
  fallbackMessage: string;
}

export interface PlayNotificationSoundOptions {
  invoke?: (cmd: string, args?: Record<string, unknown>) => Promise<NotificationAudioPayload>;
  onFallback?: (message: string) => void;
  forcePlay?: boolean;
}

export interface AttentionEvent {
  kind: "auth" | "error" | "rate_limit";
  count: number;
  title: string;
  body: string;
}

export interface ObservableJob {
  job_id: string;
  state: string;
}

export interface ObservableBatch {
  batch_id?: string;
  id?: string;
  state: string;
  username?: string | null;
}

export interface ObservableQueuePauseState {
  paused?: boolean;
  reason?: string | null;
}

export interface CompletionNotifierOptions {
  debounceMs?: number;
  onFlush?: (count: number) => void;
  onBatchComplete?: (batch: ObservableBatch) => void;
  onAttention?: (event: AttentionEvent) => void;
}

export interface CompletionNotifier {
  observeJobs: (jobs: readonly ObservableJob[] | null | undefined) => number;
  observeBatches: (batches: readonly ObservableBatch[] | null | undefined) => number;
  observeQueuePause: (pauseState: ObservableQueuePauseState | null | undefined) => boolean;
  flush: () => void;
  dispose: () => void;
}

interface GlobalAudioContextHost {
  AudioContext?: typeof AudioContext;
  webkitAudioContext?: typeof AudioContext;
}

export const DEFAULT_NOTIFICATION_SETTINGS: NotificationSettings = {
  sound_enabled: false,
  sound_source: "builtin",
  custom_sound_path: null,
  sound_volume: 70,
  desktop_toast_enabled: true,
  notify_on_complete: true,
  notify_on_attention: true,
  suppress_when_focused: true,
};

function clampVolume(volume: unknown): number {
  const num = Number(volume);
  if (!Number.isFinite(num)) return 0.7;
  return Math.max(0, Math.min(1, num / 100));
}

export function shouldSendDesktopToast(
  settings: Partial<NotificationSettings> | null | undefined,
  isFocused: boolean,
): boolean {
  const cfg: NotificationSettings = { ...DEFAULT_NOTIFICATION_SETTINGS, ...(settings || {}) };
  if (!cfg.desktop_toast_enabled) return false;
  if (cfg.suppress_when_focused && isFocused) return false;
  return true;
}

export async function playBuiltinChime(volume = 70): Promise<void> {
  const host = globalThis as unknown as GlobalAudioContextHost;
  const AudioCtx = host.AudioContext || host.webkitAudioContext;
  if (!AudioCtx) {
    throw new Error("当前环境不支持 Web Audio API");
  }
  const ctx = new AudioCtx();
  try {
    if (ctx.state === "suspended") {
      await ctx.resume();
    }
    const gainLevel = clampVolume(volume) * 0.28;
    const now = ctx.currentTime;
    const notes = [
      { freq: 587.33, start: 0, duration: 0.18 }, // D5
      { freq: 880.0, start: 0.12, duration: 0.28 }, // A5
    ];
    for (const note of notes) {
      const osc = ctx.createOscillator();
      const gain = ctx.createGain();
      osc.type = "sine";
      osc.frequency.setValueAtTime(note.freq, now + note.start);
      gain.gain.setValueAtTime(0.0001, now + note.start);
      gain.gain.exponentialRampToValueAtTime(Math.max(0.0001, gainLevel), now + note.start + 0.02);
      gain.gain.exponentialRampToValueAtTime(0.0001, now + note.start + note.duration);
      osc.connect(gain);
      gain.connect(ctx.destination);
      osc.start(now + note.start);
      osc.stop(now + note.start + note.duration + 0.02);
    }
    await new Promise<void>((resolve) => setTimeout(resolve, 460));
  } finally {
    await ctx.close?.().catch?.(() => {});
  }
}

export async function playNotificationSound(
  settings: Partial<NotificationSettings> | null | undefined,
  { invoke, onFallback, forcePlay = false }: PlayNotificationSoundOptions = {},
): Promise<PlayNotificationSoundResult> {
  const cfg: NotificationSettings = { ...DEFAULT_NOTIFICATION_SETTINGS, ...(settings || {}) };
  if (!forcePlay && !cfg.sound_enabled) {
    return { mode: "muted", fallbackMessage: "" };
  }
  if (cfg.sound_source === "custom" && cfg.custom_sound_path) {
    try {
      if (!invoke) {
        throw new Error("missing invoke bridge");
      }
      const payload = await invoke("read_notification_audio", { path: cfg.custom_sound_path });
      const dataUrl = `data:${payload.mime};base64,${payload.data_base64}`;
      const audio = new Audio(dataUrl);
      audio.volume = clampVolume(cfg.sound_volume);
      await audio.play();
      return { mode: "custom", fallbackMessage: "" };
    } catch (error: unknown) {
      const errorMessage = error instanceof Error ? error.message : String(error);
      const fallbackMessage = `自定义音频不可用或解码失败（${errorMessage}），已自动降级为内置提示音。`;
      onFallback?.(fallbackMessage);
      await playBuiltinChime(cfg.sound_volume);
      return { mode: "builtin_fallback", fallbackMessage };
    }
  }
  await playBuiltinChime(cfg.sound_volume);
  return { mode: "builtin", fallbackMessage: "" };
}

export function createCompletionNotifier({
  debounceMs = 3000,
  onFlush,
  onBatchComplete,
  onAttention,
}: CompletionNotifierOptions = {}): CompletionNotifier {
  const knownJobStates = new Map<string, string>();
  const knownBatchStates = new Map<string, string>();
  let jobsInitialized = false;
  let batchesInitialized = false;
  let queuePauseInitialized = false;
  let lastQueuePaused = false;
  let pendingCount = 0;
  let timer: ReturnType<typeof setTimeout> | null = null;

  function flush(): void {
    timer = null;
    if (pendingCount <= 0) return;
    const count = pendingCount;
    pendingCount = 0;
    onFlush?.(count);
  }

  function observeJobs(jobs: readonly ObservableJob[] | null | undefined): number {
    if (!Array.isArray(jobs)) return 0;
    if (!jobsInitialized) {
      for (const job of jobs) {
        if (job?.job_id) knownJobStates.set(job.job_id, job.state);
      }
      jobsInitialized = true;
      return 0;
    }
    let newlyCompleted = 0;
    let newlyAuthFailed = 0;
    let newlyErrored = 0;
    for (const job of jobs) {
      if (!job?.job_id) continue;
      const prev = knownJobStates.get(job.job_id);
      if (job.state === "COMPLETE" && prev !== "COMPLETE") {
        newlyCompleted += 1;
      } else if (job.state === "AUTH_REQUIRED" && prev !== "AUTH_REQUIRED") {
        newlyAuthFailed += 1;
      } else if (job.state === "FAILED" && prev !== "FAILED") {
        newlyErrored += 1;
      }
      knownJobStates.set(job.job_id, job.state);
    }
    if (newlyCompleted > 0) {
      pendingCount += newlyCompleted;
      if (timer) clearTimeout(timer);
      timer = setTimeout(flush, debounceMs);
    }
    if (newlyAuthFailed > 0) {
      onAttention?.({
        kind: "auth",
        count: newlyAuthFailed,
        title: "XArchive 鉴权失效提醒",
        body: `${newlyAuthFailed} 条归档任务因鉴权失效暂停，请检查浏览器登录态或 Cookies。`,
      });
    }
    if (newlyErrored > 0) {
      onAttention?.({
        kind: "error",
        count: newlyErrored,
        title: "XArchive 归档失败提醒",
        body: `${newlyErrored} 条归档任务执行失败，请前往任务记录查看详情。`,
      });
    }
    return newlyCompleted;
  }

  function observeBatches(batches: readonly ObservableBatch[] | null | undefined): number {
    if (!Array.isArray(batches)) return 0;
    if (!batchesInitialized) {
      for (const batch of batches) {
        if (batch?.batch_id) knownBatchStates.set(batch.batch_id, batch.state);
      }
      batchesInitialized = true;
      return 0;
    }
    let newlyCompletedBatches = 0;
    for (const batch of batches) {
      if (!batch?.batch_id) continue;
      const prev = knownBatchStates.get(batch.batch_id);
      const state = batch.state;
      if ((state === "COMPLETE" || state === "PARTIAL_COMPLETE") && prev !== state) {
        newlyCompletedBatches += 1;
        onBatchComplete?.(batch);
      } else if ((state === "FAILED" || state === "AUTH_REQUIRED") && prev !== state) {
        onAttention?.({
          kind: state === "AUTH_REQUIRED" ? "auth" : "error",
          count: 1,
          title: state === "AUTH_REQUIRED" ? "XArchive 批次鉴权失效" : "XArchive 账号批次失败",
          body: `账号 @${batch.username || batch.batch_id} 批次状态变为 ${state}，请检查详情。`,
        });
      }
      knownBatchStates.set(batch.batch_id, state);
    }
    return newlyCompletedBatches;
  }

  function observeQueuePause(pauseState: ObservableQueuePauseState | null | undefined): boolean {
    const paused = Boolean(pauseState?.paused);
    if (!queuePauseInitialized) {
      lastQueuePaused = paused;
      queuePauseInitialized = true;
      return false;
    }
    const triggered = paused && !lastQueuePaused;
    lastQueuePaused = paused;
    if (triggered) {
      onAttention?.({
        kind: "rate_limit",
        count: 1,
        title: "XArchive 触发 429 限流已暂停队列",
        body: pauseState?.reason || "下载队列已自动暂停，请稍后手动恢复。",
      });
    }
    return triggered;
  }

  function dispose(): void {
    if (timer) {
      clearTimeout(timer);
      timer = null;
    }
    pendingCount = 0;
  }

  return { observeJobs, observeBatches, observeQueuePause, flush, dispose };
}
