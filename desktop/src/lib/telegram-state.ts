import type {
  EndpointMode,
  OutboxState,
  TelegramConfig,
  TelegramSettings,
} from "../types/generated/index.ts";

export const DEFAULT_TELEGRAM_API_BASE = "https://api.telegram.org";
export const TELEGRAM_CLOUD_UPLOAD_MAX_BYTES = 50 * 1024 * 1024;
export const TELEGRAM_LOCAL_UPLOAD_MAX_BYTES = 2000 * 1024 * 1024;

export interface TelegramEndpointValidation {
  ok: boolean;
  normalized: string;
  error: string | null;
}

export interface TelegramSettingsInput {
  enabled?: TelegramSettings["enabled"];
  endpoint_mode?: TelegramSettings["endpoint_mode"];
  api_base?: TelegramSettings["api_base"];
  chat_id?: TelegramSettings["chat_id"];
  message_thread_id?: TelegramSettings["message_thread_id"];
  auto_send_on_archive?: TelegramSettings["auto_send_on_archive"];
  delete_local_files_after_confirmed?: TelegramSettings["delete_local_files_after_confirmed"];
  credential_rotation_resume_policy?: TelegramSettings["credential_rotation_resume_policy"];
  upload_mode?: TelegramSettings["upload_mode"];
  connect_timeout_seconds?: TelegramSettings["connect_timeout_seconds"];
  upload_processing_timeout_seconds?: TelegramSettings["upload_processing_timeout_seconds"];
}

export interface TelegramActionAvailability {
  cancel: boolean;
  review: boolean;
}

export function telegramUploadLimitLabel(
  endpointMode?: EndpointMode | string | null,
  maxUploadBytes?: number | null,
): string {
  const bytes = Number(maxUploadBytes || 0);
  if (bytes > 0) {
    const mib = Math.round(bytes / (1024 * 1024));
    return `${mib} MB`;
  }
  return endpointMode === "local" ? "2000 MB" : "50 MB";
}

export function validateTelegramApiBase(
  endpointMode: EndpointMode | string,
  rawValue?: string | null,
): TelegramEndpointValidation {
  const trimmed = String(rawValue ?? "").trim();
  if (!trimmed) {
    if (endpointMode === "cloud") {
      return { ok: true, normalized: DEFAULT_TELEGRAM_API_BASE, error: null };
    }
    return {
      ok: false,
      normalized: "",
      error: "Local 模式必须填写回环地址和端口（例如 http://127.0.0.1:8081）。",
    };
  }
  let parsed: URL;
  try {
    parsed = new URL(trimmed);
  } catch {
    return { ok: false, normalized: trimmed, error: "API 地址格式无效。" };
  }
  if (parsed.username || parsed.password) {
    return { ok: false, normalized: trimmed, error: "API 地址不得包含 user:pass@ 凭据。" };
  }
  if (parsed.search || parsed.hash) {
    return { ok: false, normalized: trimmed, error: "API 地址不得包含 query 参数或 #fragment。" };
  }
  if (parsed.pathname && parsed.pathname !== "/") {
    return { ok: false, normalized: trimmed, error: "API 地址不得包含额外路径。" };
  }
  if (endpointMode === "cloud") {
    if (parsed.protocol !== "https:") {
      return { ok: false, normalized: trimmed, error: "Cloud 模式必须使用 https:// 协议。" };
    }
  } else if (endpointMode === "local") {
    if (parsed.protocol !== "http:") {
      return { ok: false, normalized: trimmed, error: "Local 模式必须使用 http:// 协议。" };
    }
    const host = parsed.hostname.toLowerCase();
    const isLoopback = host === "127.0.0.1" || host === "localhost" || host === "[::1]" || host === "::1";
    if (!isLoopback) {
      return {
        ok: false,
        normalized: trimmed,
        error: "Local 模式仅允许显式回环地址（127.0.0.1 / localhost / [::1]）。",
      };
    }
    if (!parsed.port) {
      return { ok: false, normalized: trimmed, error: "Local 模式必须显式指定端口。" };
    }
  }
  return { ok: true, normalized: parsed.origin, error: null };
}

const WRITABLE_TELEGRAM_SETTINGS_KEYS = [
  "enabled",
  "endpoint_mode",
  "api_base",
  "chat_id",
  "message_thread_id",
  "auto_send_on_archive",
  "delete_local_files_after_confirmed",
  "credential_rotation_resume_policy",
  "upload_mode",
  "connect_timeout_seconds",
  "upload_processing_timeout_seconds",
] as const;

export function telegramSettingsInput(
  settings: Partial<TelegramSettings & TelegramConfig>,
): TelegramSettingsInput {
  const input: Record<string, unknown> = Object.fromEntries(
    WRITABLE_TELEGRAM_SETTINGS_KEYS.map((key) => [key, settings[key]]),
  );
  if (input.endpoint_mode === "cloud" && !String(input.api_base ?? "").trim()) {
    input.api_base = DEFAULT_TELEGRAM_API_BASE;
  }
  return input as TelegramSettingsInput;
}

export function telegramActions(state: OutboxState | string): TelegramActionAvailability {
  return { cancel: state === "QUEUED" || state === "RETRY_WAIT", review: state === "UNKNOWN" };
}
