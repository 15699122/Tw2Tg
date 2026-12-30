// @ts-check
import { validBootstrap, validPairingError } from "./browser-pairing.js";
import { WebSocketBridge } from "./websocket-bridge.js";
import { normalizeWebSocketSettings } from "./websocket-settings.js";

export const NATIVE_HOST_NAME = "com.tw2tg.xarchive";
export const MAX_PENDING_REQUESTS = 64;
export const DEFAULT_REQUEST_TIMEOUT_MS = 10_000;

export function createRequestId(prefix = "browser") {
  return `${prefix}-${Date.now()}-${Math.random().toString(36).slice(2, 10)}`;
}

export function sanitizeBrowserTweet(tweet) {
  if (!tweet || typeof tweet !== "object") return tweet;
  const sanitized = {
    tweet_id: tweet.tweet_id,
    url: tweet.url,
  };
  if (tweet.username !== undefined) sanitized.username = tweet.username;
  if (tweet.display_name !== undefined) sanitized.display_name = tweet.display_name;
  if (tweet.text !== undefined) sanitized.text = tweet.text;
  if (tweet.created_at !== undefined) sanitized.created_at = tweet.created_at;
  if (typeof tweet.tweet_type === "string" && tweet.tweet_type) {
    sanitized.tweet_type = tweet.tweet_type;
  }
  if (tweet.reply_to !== undefined) sanitized.reply_to = tweet.reply_to;
  if (tweet.quoted_tweet !== undefined) {
    sanitized.quoted_tweet = tweet.quoted_tweet && typeof tweet.quoted_tweet === "object"
      ? sanitizeBrowserTweet(tweet.quoted_tweet)
      : tweet.quoted_tweet;
  }
  if (Array.isArray(tweet.tags)) {
    const tags = tweet.tags
      .filter((tag) => typeof tag === "string" && tag.trim())
      .map((tag) => tag.trim());
    if (tags.length > 0) sanitized.tags = tags;
  }
  return sanitized;
}

export function createArchiveRequest(tweet, requestId = createRequestId("archive")) {
  return {
    protocol_version: 1,
    request_id: requestId,
    message_type: "archive_request",
    tweet: sanitizeBrowserTweet(tweet),
  };
}

export function createQueryStatusRequest(tweetIds, requestId = createRequestId("status")) {
  return {
    protocol_version: 1,
    request_id: requestId,
    message_type: "query_status",
    tweet_ids: [...new Set(tweetIds.map(String))],
  };
}

export function createQueryAccountSummaryRequest(username, requestId = createRequestId("acct")) {
  return {
    protocol_version: 1,
    request_id: requestId,
    message_type: "query_account_summary",
    username: String(username || "").trim().replace(/^@/, ""),
  };
}

export function createListCommonTagsRequest(limit = 12, requestId = createRequestId("tags")) {
  const numeric = Number(limit);
  return {
    protocol_version: 1,
    request_id: requestId,
    message_type: "list_common_tags",
    ...(Number.isInteger(numeric) && numeric > 0 && numeric <= 200 ? { limit: numeric } : {}),
  };
}

export function formatNetscapeCookiesTxt(cookies) {
  if (!Array.isArray(cookies) || cookies.length === 0) return null;
  const lines = ["# Netscape HTTP Cookie File"];
  const seen = new Set();
  for (const cookie of cookies) {
    if (!cookie || typeof cookie.domain !== "string" || typeof cookie.name !== "string") continue;
    const domain = cookie.domain.replace(/[\r\n\t]/g, "").trim();
    const name = cookie.name.replace(/[\r\n\t]/g, "");
    const value = String(cookie.value ?? "").replace(/[\r\n\t]/g, "");
    const path = String(cookie.path || "/").replace(/[\r\n\t]/g, "") || "/";
    if (!domain || !name) continue;
    const key = `${domain}\t${path}\t${name}`;
    if (seen.has(key)) continue;
    seen.add(key);
    const includeSubdomains = domain.startsWith(".") ? "TRUE" : "FALSE";
    const secure = cookie.secure ? "TRUE" : "FALSE";
    const expiry = Number.isFinite(cookie.expirationDate) ? Math.max(0, Math.floor(cookie.expirationDate)) : 0;
    lines.push(`${domain}\t${includeSubdomains}\t${path}\t${secure}\t${expiry}\t${name}\t${value}`);
  }
  return lines.length > 1 ? `${lines.join("\n")}\n` : null;
}

export async function readLiveXCookiesTxt(api = globalThis.chrome) {
  if (!api?.cookies?.getAll) return null;
  try {
    const [xCookies, twitterCookies] = await Promise.all([
      api.cookies.getAll({ domain: "x.com" }),
      api.cookies.getAll({ domain: "twitter.com" }),
    ]);
    return formatNetscapeCookiesTxt([...(xCookies || []), ...(twitterCookies || [])]);
  } catch {
    return null;
  }
}

/**
 * @param {string} username
 * @param {string} profileUrl
 * @param {string} [requestId]
 * @param {string | null} [cookiesTxt]
 * @param {{ since?: string, limit?: number, include_reposts?: boolean, media_kind?: string }} [filters]
 */
export function createAccountBatchRequest(
  username,
  profileUrl,
  requestId = createRequestId("batch"),
  cookiesTxt = null,
  filters = {},
) {
  const payload = {
    protocol_version: 1,
    request_id: requestId,
    message_type: "account_batch_request",
    username: String(username || "").trim().replace(/^@/, ""),
    profile_url: String(profileUrl || "").trim(),
  };
  if (typeof cookiesTxt === "string" && cookiesTxt.trim()) {
    payload.cookies_txt = cookiesTxt;
  }
  if (typeof filters?.since === "string" && filters.since.trim()) {
    payload.since = filters.since.trim();
  }
  if (typeof filters?.limit === "number" && Number.isFinite(filters.limit) && filters.limit > 0) {
    payload.limit = Math.trunc(filters.limit);
  }
  if (typeof filters?.include_reposts === "boolean") {
    payload.include_reposts = filters.include_reposts;
  }
  if (
    filters?.media_kind === "media" ||
    filters?.media_kind === "photo" ||
    filters?.media_kind === "video"
  ) {
    payload.media_kind = filters.media_kind;
  }
  return payload;
}

export function isProtocolResponse(message) {
  return Boolean(
    message &&
      message.protocol_version === 1 &&
      typeof message.request_id === "string" &&
      ["archive_status", "archive_status_batch", "account_batch_accepted", "cookies_accepted", "account_batch_discovery_ack", "account_summary", "common_tags", "error"].includes(message.message_type),
  );
}

export class NativeBridge {
  constructor(api = globalThis.chrome, hostName = NATIVE_HOST_NAME, options = {}) {
    this.api = api;
    this.hostName = hostName;
    this.requestTimeoutMs = options.requestTimeoutMs ?? DEFAULT_REQUEST_TIMEOUT_MS;
    this.port = null;
    this.pending = new Map();
    this.portGeneration = 0;
  }

  connect() {
    if (this.port) return this.port;
    let port;
    try {
      port = this.api.runtime.connectNative(this.hostName);
    } catch (error) {
      throw createBridgeError(error, "Native Host connection failed", "NATIVE_HOST_CONNECT_FAILED");
    }
    const generation = ++this.portGeneration;
    this.port = port;
    port.onMessage.addListener((message) => this.handleMessage(message, generation));
    port.onDisconnect.addListener(() => this.handleDisconnect(generation));
    return port;
  }

  bootstrap() {
    return this.send({ protocol_version: 1, message_type: "bootstrap", request_id: createRequestId("bootstrap") });
  }

  send(message) {
    if (this.pending.size >= MAX_PENDING_REQUESTS) {
      return Promise.reject(createBridgeError(
        "too many pending Native Messaging requests",
        "too many pending Native Messaging requests",
        "NATIVE_PENDING_LIMIT",
      ));
    }
    if (this.pending.has(message.request_id)) {
      return Promise.reject(createBridgeError(
        `duplicate Native Messaging request_id: ${message.request_id}`,
        "duplicate Native Messaging request_id",
        "DUPLICATE_REQUEST_ID",
      ));
    }
    return new Promise((resolve, reject) => {
      let port;
      try {
        port = this.connect();
      } catch (error) {
        reject(error);
        return;
      }
      const timer = setTimeout(() => {
        const waiter = this.pending.get(message.request_id);
        if (!waiter) return;
        this.pending.delete(message.request_id);
        waiter.reject(createBridgeError(
          `Native Messaging request timed out: ${message.request_id}`,
          "Native Messaging request timed out",
          "NATIVE_REQUEST_TIMEOUT",
        ));
      }, this.requestTimeoutMs);
      this.pending.set(message.request_id, { resolve, reject, timer, bootstrap: message.message_type === "bootstrap" });
      try {
        port.postMessage(message);
      } catch (error) {
        this.rejectPending(message.request_id, createBridgeError(
          error,
          "Native Host request failed",
          "NATIVE_REQUEST_FAILED",
        ));
      }
    });
  }

  handleMessage(message, generation = this.portGeneration) {
    if (generation !== this.portGeneration) return;
    const waiter = this.pending.get(message?.request_id);
    if (!waiter) return;
    if (waiter.bootstrap && !(message?.message_type === "error"
      ? validPairingError(message, message.request_id) : validBootstrap(message, message.request_id))) {
      this.rejectPending(message.request_id, createBridgeError("invalid bootstrap response", "invalid bootstrap response", "BOOTSTRAP_PROTOCOL_ERROR", false));
      return;
    }
    if (!waiter.bootstrap && !isProtocolResponse(message)) return;
    if (message?.protocol_version !== 1) {
      this.rejectPending(message.request_id, createBridgeError("unsupported bootstrap version", "unsupported bootstrap version", "BOOTSTRAP_PROTOCOL_ERROR", false));
      return;
    }
    this.pending.delete(message.request_id);
    clearTimeout(waiter.timer);
    if (message.message_type === "error") {
      waiter.reject(createBridgeError(
        message.error_message || "Native Host error",
        message.error_message || "Native Host error",
        message.error_code || "NATIVE_HOST_ERROR",
        message.retryable !== false,
        message.request_id,
      ));
    } else {
      waiter.resolve(message);
    }
  }

  handleDisconnect(generation = this.portGeneration) {
    if (generation !== this.portGeneration) return;
    const runtimeError = this.api.runtime?.lastError;
    const error = createBridgeError(
      runtimeError || this.port?.error,
      "Native Host disconnected",
      "NATIVE_HOST_DISCONNECTED",
      true,
    );
    for (const requestId of this.pending.keys()) this.rejectPending(requestId, error);
    this.port = null;
  }

  rejectPending(requestId, error) {
    const waiter = this.pending.get(requestId);
    if (!waiter) return false;
    this.pending.delete(requestId);
    clearTimeout(waiter.timer);
    waiter.reject(error);
    return true;
  }
}

export class TransportBridge {
  constructor(api = globalThis.chrome, options = {}) {
    this.api = api;
    this.native = options.native || new NativeBridge(api);
    this.websocket = options.websocket || new WebSocketBridge(api, {
      ...options,
      bootstrap: () => this.native.bootstrap(),
      onStatusChanged: () => this.notifyStatusChanged(),
      onCookiesRequest: (message) => this.handleCookiesRequest(message),
      onStartAccountBatchDiscovery: (message) => this.handleStartAccountBatchDiscovery(message),
      onStopAccountBatchDiscovery: (message) => this.handleStopAccountBatchDiscovery(message),
    });
    this.channel = options.compatibilityMode === "native" ? "native" : "websocket";
  }

  async handleCookiesRequest(message) {
    const requestId = typeof message?.request_id === "string" ? message.request_id : createRequestId("cookies");
    const cookiesTxt = await readLiveXCookiesTxt(this.api);
    const payload = {
      protocol_version: 1,
      request_id: requestId,
      message_type: "cookies_snapshot",
    };
    if (typeof cookiesTxt === "string" && cookiesTxt.trim()) {
      payload.cookies_txt = cookiesTxt;
    }
    try {
      await this.websocket.send(payload);
    } catch {
      // Best-effort on-demand cookie push; discovery falls back if unavailable.
    }
  }

  async handleStartAccountBatchDiscovery(message) {
    const batchId = String(message?.batch_id || "");
    const username = String(message?.username || "").trim().replace(/^@/, "").toLowerCase();
    const failFallback = async (code, detail) => {
      try {
        await this.websocket.send({
          protocol_version: 1,
          request_id: createRequestId("ext-fail"),
          message_type: "account_batch_discovery_failed",
          batch_id: batchId,
          error_code: code,
          error_message: detail,
        });
      } catch { /* Best-effort fallback signal. */ }
    };
    if (!this.api?.tabs?.query || !this.api?.tabs?.sendMessage || !username) {
      await failFallback("EXTENSION_NO_TAB", "extension tabs API unavailable");
      return;
    }
    try {
      const tabs = await this.api.tabs.query({ url: ["https://x.com/*", "https://twitter.com/*"] });
      const matchingTab = (tabs || []).find((tab) => {
        try {
          const parsed = new URL(tab.url || "");
          const segments = parsed.pathname.split("/").filter(Boolean);
          if (username === "bookmarks") {
            return (
              segments.length >= 2 &&
              segments[0].toLowerCase() === "i" &&
              segments[1].toLowerCase() === "bookmarks"
            );
          }
          if (username === "likes") {
            return segments.length >= 2 && segments[1].toLowerCase() === "likes";
          }
          const firstSegment = segments[0] || "";
          return firstSegment.toLowerCase() === username;
        } catch {
          return false;
        }
      });
      if (!matchingTab?.id) {
        await failFallback("EXTENSION_NO_TAB", "no matching X profile tab open");
        return;
      }
      const reply = await this.api.tabs.sendMessage(matchingTab.id, {
        type: "start_account_batch_discovery",
        batch_id: batchId,
        username,
        profile_url: message.profile_url,
        since: message.since || null,
        until: message.until || null,
        limit: message.limit ?? null,
      });
      if (!reply?.ok) {
        await failFallback(reply?.error_code || "EXTENSION_NO_TAB", "tab rejected discovery start");
      }
    } catch (error) {
      await failFallback("EXTENSION_NO_TAB", error instanceof Error ? error.message : String(error || "tab unreachable"));
    }
  }

  async handleStopAccountBatchDiscovery(message) {
    try {
      const tabs = await this.api.tabs.query({ url: ["https://x.com/*", "https://twitter.com/*"] });
      for (const tab of tabs || []) {
        if (!tab?.id) continue;
        this.api.tabs.sendMessage(tab.id, {
          type: "stop_account_batch_discovery",
          batch_id: message.batch_id || "",
          reason: message.reason || "cancelled",
        }).catch?.(() => {});
      }
    } catch {
      // Ignore tab broadcast failures.
    }
  }

  notifyStatusChanged() {
    try {
      this.api?.runtime?.sendMessage?.({ type: "extension_status_changed" }, () => { void this.api.runtime.lastError; });
    } catch { /* No extension page is listening. */ }
  }

  async initialize() {
    const settings = await this.websocket.loadSettings();
    if (settings.mode !== "native") {
      this.channel = "websocket";
      if (settings.enabled) await this.websocket.connect();
    } else this.channel = "native";
    return this.getStatus();
  }

  getStatus({ recover = true } = {}) {
    // Explicit status reads can repair a silent close; event-driven UI
    // observations must not start another bounded retry cycle.
    if (recover) this.websocket.ensureConnected();
    return { channel: this.channel, native: { state: this.native.port ? "connected" : "not_connected" }, websocket: this.websocket.getStatus() };
  }

  /**
   * Save a settings request without letting a failed migration destroy a
   * working legacy credential.
   *
   * Switching to `automatic` clears the stored port and token, so the switch is
   * only accepted once an automatic bootstrap actually authenticated. Until
   * then the previous settings stay in storage: a new Extension with an older
   * Desktop (or a Desktop that is simply not running) must not trade a usable
   * legacy pairing for a mode that cannot connect. `WebSocketBridge.connect`
   * already rewrites the stored settings after a successful ticket
   * authentication, and that is the only proof the migration is safe.
   */
  async saveWebSocketSettings(value) {
    const requested = normalizeWebSocketSettings(value);
    const previous = this.websocket.settings;
    const migrating = requested.mode === "automatic"
      && previous.mode === "legacy"
      && Boolean(previous.token)
      && requested.enabled;
    if (!migrating) {
      const settings = await this.websocket.saveSettings(requested);
      this.channel = settings.mode === "native" ? "native" : "websocket";
      if (this.channel === "websocket" && settings.enabled) await this.websocket.connect();
      return { settings, status: this.getStatus() };
    }
    this.channel = "websocket";
    this.websocket.disconnect("automatic pairing migration");
    // In memory only: storage keeps the legacy credential until the ticket
    // authentication succeeds and `connect` performs the durable rewrite.
    this.websocket.settings = { ...requested };
    try {
      await this.websocket.connect();
    } catch (error) {
      // A retryable failure has already scheduled a reconnect; cancel it before
      // the legacy credential comes back, so the retry cannot race the restore.
      this.websocket.disconnect("automatic pairing migration failed");
      this.websocket.settings = previous;
      throw error;
    }
    return { settings: { ...this.websocket.settings }, status: this.getStatus() };
  }

  async reconnect() {
    this.websocket.disconnect("manual reconnect");
    if (this.websocket.settings.mode !== "native") {
      this.channel = "websocket";
      if (this.websocket.settings.enabled) await this.websocket.connect();
    } else this.channel = "native";
    return this.getStatus();
  }

  send(message) {
    // The guard follows the live socket, so a silently closed connection cannot
    // make the bridge believe a WebSocket send is possible.
    if (this.channel !== "websocket") return this.native.send(message);
    // Once WebSocket is selected, connection/authentication/protocol failures
    // must remain visible. Sending the same business request through Native
    // Messaging could bypass a rejected authentication or replay a request.
    return this.websocket.send(message);
  }
}

export function normalizeNativeError(error, fallback = "Native Host error") {
  const message = typeof error === "string" ? error : error?.message;
  return String(message || fallback);
}

export function createBridgeError(error, fallback, code, retryable = true, requestId = null) {
  /** @type {Error & { code?: string, retryable?: boolean, request_id?: string | null }} */
  const bridgeError = new Error(normalizeNativeError(error, fallback));
  bridgeError.code = code;
  bridgeError.retryable = retryable;
  bridgeError.request_id = requestId;
  return bridgeError;
}

function errorResponse(error, requestId) {
  return {
    protocol_version: 1,
    request_id: error.request_id || requestId || null,
    message_type: "error",
    error_code: error.code || "NATIVE_HOST_ERROR",
    error_message: error.message || "Native Host error",
    retryable: error.retryable !== false,
  };
}

export function authorizedSender(api, sender, message) {
  if (!sender || sender.id !== api.runtime.id || typeof sender.url !== "string") return false;
  let url;
  try { url = new URL(sender.url); } catch { return false; }
  const trustedPage = url.protocol === "chrome-extension:" && url.hostname === api.runtime.id
    && ["/popup.html", "/options.html"].includes(url.pathname);
  const content = url.protocol === "https:" && ["x.com", "twitter.com"].includes(url.hostname)
    && !url.port && !url.username && !url.password && Boolean(sender.tab);
  if (["get_websocket_settings", "save_websocket_settings", "reconnect_transport"].includes(message?.type)) return trustedPage;
  if (!["get_extension_status", "archive_request", "query_status", "query_account_summary", "list_common_tags", "account_batch_request", "account_batch_discovery_chunk", "account_batch_discovery_complete", "account_batch_discovery_failed"].includes(message?.type)) return false;
  if (!(trustedPage || content)) return false;
  if (message.type === "query_account_summary") return typeof message.username === "string"
    && /^[A-Za-z0-9_]{1,15}$/.test(message.username.trim().replace(/^@/, ""));
  if (message.type === "list_common_tags") return message.limit == null
    || (Number.isInteger(Number(message.limit)) && Number(message.limit) >= 1 && Number(message.limit) <= 200);
  if (message.type === "query_status") return Array.isArray(message.tweet_ids) && message.tweet_ids.length > 0 && message.tweet_ids.length <= 100
    && message.tweet_ids.every((id) => typeof id === "string" && /^[0-9]{1,32}$/.test(id));
  if (message.type === "archive_request") return message.tweet && typeof message.tweet === "object"
    && typeof message.tweet.tweet_id === "string" && /^[0-9]{1,32}$/.test(message.tweet.tweet_id)
    && typeof message.tweet.url === "string" && /^https:\/\/(x\.com|twitter\.com)\//.test(message.tweet.url);
  if (message.type === "account_batch_request") return typeof message.username === "string"
    && /^[A-Za-z0-9_]{1,15}$/.test(message.username.trim().replace(/^@/, ""))
    && typeof message.profile_url === "string"
    && /^https:\/\/(x\.com|twitter\.com)\/(i\/bookmarks|i\/likes|[A-Za-z0-9_]{1,15}(\/likes)?)\/?$/i.test(message.profile_url.trim());
  return true;
}

export function installBackground(api = globalThis.chrome, bridge = new TransportBridge(api)) {
  const ready = Promise.resolve(bridge.initialize?.()).catch(() => {});
  const triggerReconnectWakeup = () => {
    ready.then(() => bridge.websocket?.handleReconnectWakeup?.()).catch(() => {});
  };
  api.alarms?.onAlarm?.addListener((alarm) => {
    if (alarm?.name === bridge.websocket?.reconnectAlarmName) {
      triggerReconnectWakeup();
    }
  });
  api.tabs?.onActivated?.addListener(() => {
    triggerReconnectWakeup();
  });
  api.windows?.onFocusChanged?.addListener((windowId) => {
    const noneId = api.windows?.WINDOW_ID_NONE ?? -1;
    if (windowId !== noneId && windowId !== -1) {
      triggerReconnectWakeup();
    }
  });
  api.runtime.onMessage.addListener((message, sender, sendResponse) => {
    if (!authorizedSender(api, sender, message)) return false;
    if (message?.type === "get_extension_status") {
      ready.then(() => sendResponse(bridge.getStatus({ recover: message.observe_only !== true }))).catch((error) => sendResponse({ channel: "unknown", error: String(error) }));
      return true;
    }
    if (message?.type === "get_websocket_settings") {
      ready.then(() => sendResponse(bridge.websocket.getStatus())).catch((error) => sendResponse({ error: String(error) }));
      return true;
    }
    if (message?.type === "save_websocket_settings") {
      ready.then(() => bridge.saveWebSocketSettings(message.settings)).then(sendResponse).catch((error) => sendResponse({ error: String(error) }));
      return true;
    }
    if (message?.type === "reconnect_transport") {
      ready.then(() => bridge.reconnect()).then(sendResponse).catch((error) => sendResponse({ error: String(error) }));
      return true;
    }
    if (message?.type === "archive_request") {
      ready.then(() => bridge.send(createArchiveRequest(message.tweet, message.request_id)))
        .then(sendResponse)
        .catch((error) => sendResponse(errorResponse(error, message.request_id)));
      return true;
    }
    if (message?.type === "query_status") {
      ready.then(() => bridge.send(createQueryStatusRequest(message.tweet_ids, message.request_id)))
        .then(sendResponse)
        .catch((error) => sendResponse(errorResponse(error, message.request_id)));
      return true;
    }
    if (message?.type === "query_account_summary") {
      ready.then(() => bridge.send(createQueryAccountSummaryRequest(message.username, message.request_id)))
        .then(sendResponse)
        .catch((error) => sendResponse(errorResponse(error, message.request_id)));
      return true;
    }
    if (message?.type === "list_common_tags") {
      ready.then(() => bridge.send(createListCommonTagsRequest(message.limit, message.request_id)))
        .then(sendResponse)
        .catch((error) => sendResponse(errorResponse(error, message.request_id)));
      return true;
    }
    if (message?.type === "account_batch_request") {
      ready
        .then(async () => {
          const cookiesTxt =
            typeof message.cookies_txt === "string" && message.cookies_txt.trim()
              ? message.cookies_txt
              : await readLiveXCookiesTxt(api);
          return bridge.send(
            createAccountBatchRequest(
              message.username,
              message.profile_url,
              message.request_id,
              cookiesTxt,
              {
                since: message.since,
                limit: message.limit,
                include_reposts: message.include_reposts,
                media_kind: message.media_kind,
              },
            ),
          );
        })
        .then(sendResponse)
        .catch((error) => sendResponse(errorResponse(error, message.request_id)));
      return true;
    }
    if (message?.type === "account_batch_discovery_chunk") {
      ready.then(() => bridge.send({
        protocol_version: 1,
        request_id: message.request_id || createRequestId("chunk"),
        message_type: "account_batch_discovery_chunk",
        batch_id: message.batch_id,
        candidates: message.candidates || [],
        has_more: Boolean(message.has_more),
      }))
        .then(sendResponse)
        .catch((error) => sendResponse(errorResponse(error, message.request_id)));
      return true;
    }
    if (message?.type === "account_batch_discovery_complete") {
      ready.then(() => bridge.send({
        protocol_version: 1,
        request_id: message.request_id || createRequestId("complete"),
        message_type: "account_batch_discovery_complete",
        batch_id: message.batch_id,
        total_discovered: Number(message.total_discovered) || 0,
        stopped_reason: message.stopped_reason || "completed",
      }))
        .then(sendResponse)
        .catch((error) => sendResponse(errorResponse(error, message.request_id)));
      return true;
    }
    if (message?.type === "account_batch_discovery_failed") {
      ready.then(() => bridge.send({
        protocol_version: 1,
        request_id: message.request_id || createRequestId("failed"),
        message_type: "account_batch_discovery_failed",
        batch_id: message.batch_id,
        error_code: message.error_code || "EXTENSION_DISCOVERY_FAILED",
        error_message: message.error_message || "extension discovery failed",
      }))
        .then(sendResponse)
        .catch((error) => sendResponse(errorResponse(error, message.request_id)));
      return true;
    }
    return false;
  });
  return bridge;
}

if (typeof chrome !== "undefined" && chrome.runtime?.onMessage) installBackground();
