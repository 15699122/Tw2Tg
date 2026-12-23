// @ts-check
import { pairingErrorMessage } from "./src/browser-pairing.js";

const $ = (selector) => document.querySelector(selector);
const send = (message) => new Promise((resolve) => chrome.runtime.sendMessage(message, resolve));
const PREFS_KEY = "xarchive_panel_prefs";
const DEFAULT_PREFS = { mediaKind: "all", sincePreset: "all", limitPreset: 0, excludeReposts: true };
const RESERVED_ROUTES = new Set(["home", "explore", "notifications", "messages", "i", "search", "settings", "compose", "login", "signup", "tos", "privacy"]);
const labels = { disabled: "已关闭", unconfigured: "未配置", discovering: "正在查找", connecting: "连接中", connected: "已连接", disconnected: "已断开", auth_failed: "认证失败", auth_timeout: "认证超时", protocol_error: "协议错误", unavailable: "不可用", error: "连接错误" };

/** @type {chrome.tabs.Tab | null} */
let activeTab = null;
/** @type {{ username: string, profile_url: string } | null} */
let activeProfile = null;
let currentPrefs = { ...DEFAULT_PREFS };

function extractProfileFromUrl(url) {
  try {
    const parsed = new URL(url || "");
    if (!["x.com", "twitter.com"].includes(parsed.hostname.toLowerCase())) return null;
    const seg = parsed.pathname.split("/").filter(Boolean)[0];
    if (!seg || RESERVED_ROUTES.has(seg.toLowerCase()) || !/^[A-Za-z0-9_]{1,20}$/.test(seg)) return null;
    return { username: seg, profile_url: `https://${parsed.hostname}/${seg}` };
  } catch {
    return null;
  }
}

function formatSinceDate(preset) {
  const days = preset === "7" ? 7 : preset === "30" ? 30 : 0;
  if (!days) return undefined;
  const d = new Date();
  d.setUTCDate(d.getUTCDate() - days);
  return d.toISOString().slice(0, 10);
}

function renderPrefs() {
  /** @type {NodeListOf<HTMLElement>} */ (document.querySelectorAll("#pref-media-group .pill-btn")).forEach((btn) => {
    btn.classList.toggle("active", btn.dataset.media === currentPrefs.mediaKind);
  });
  /** @type {NodeListOf<HTMLElement>} */ (document.querySelectorAll("#pref-since-group .pill-btn")).forEach((btn) => {
    btn.classList.toggle("active", btn.dataset.since === currentPrefs.sincePreset);
  });
  /** @type {NodeListOf<HTMLElement>} */ (document.querySelectorAll("#pref-limit-group .pill-btn")).forEach((btn) => {
    btn.classList.toggle("active", Number(btn.dataset.limit) === Number(currentPrefs.limitPreset));
  });
  const chk = $("#pref-exclude-reposts");
  if (chk) chk.checked = Boolean(currentPrefs.excludeReposts);
}

async function saveAndSyncPrefs(next) {
  currentPrefs = { ...currentPrefs, ...next };
  renderPrefs();
  try {
    await chrome.storage.local.set({ [PREFS_KEY]: currentPrefs });
  } catch {
    // ignore storage failures
  }
  if (activeTab?.id && /^https:\/\/(x|twitter)\.com\//.test(activeTab.url || "")) {
    chrome.tabs.sendMessage(activeTab.id, { type: "update_panel_prefs", prefs: currentPrefs }).catch?.(() => {});
  }
}

function render(status, page) {
  activeTab = page || null;
  const websocket = status?.websocket || {};
  const connected = status?.channel === "websocket" && websocket.state === "connected";
  const state = connected ? "已连接" : labels[websocket.state] || "未连接";
  $("#status-pill").textContent = state;
  $("#status-pill").className = `status-pill ${connected ? "ok" : websocket.state === "auth_failed" ? "error" : "warn"}`;
  $("#channel").textContent = status?.channel === "websocket" ? "WebSocket" : status?.channel === "native" ? "Native Messaging" : "未知";
  $("#websocket-state").textContent = `${labels[websocket.state] || "未配置"}${websocket.port ? ` · 端口 ${websocket.port}` : ""}`;
  const supported = /^https:\/\/(x|twitter)\.com\//.test(page?.url || "");
  activeProfile = supported ? extractProfileFromUrl(page?.url) : null;
  $("#page-state").textContent = activeProfile ? `@${activeProfile.username}` : supported ? "X / Twitter 页面" : "非归档页面";
  $("#profile-badge").textContent = activeProfile ? `@${activeProfile.username}` : supported ? "X 时间线" : "未在 X 页面";
  const pageAction = $("#page-action");
  pageAction.textContent = supported ? "可用" : "不可用";
  pageAction.className = supported ? "ok" : "";
  const desktopAction = $("#desktop-action");
  desktopAction.textContent = connected ? "可用" : status?.channel === "native" ? "Native Messaging" : "等待连接";
  desktopAction.className = connected ? "ok" : "";

  const reconnectBtn = $("#reconnect");
  if (reconnectBtn) {
    reconnectBtn.className = connected ? "secondary-button full-width" : "primary-button";
  }

  $("#toggle-floating-panel").disabled = !supported;
  $("#trigger-select-all").disabled = !supported;
  $("#trigger-auto-scroll").disabled = !supported;
  const batchBtn = $("#send-account-batch");
  if (activeProfile) {
    batchBtn.hidden = false;
    batchBtn.textContent = "发送该账号批量抓取到 Desktop";
    batchBtn.title = `发送 @${activeProfile.username} 账号批量抓取到 Desktop`;
  } else {
    batchBtn.hidden = true;
    batchBtn.title = "";
  }

  if (status?.websocket?.enabled === false) {
    $("#message").textContent = "Desktop 自动连接已关闭。";
  } else if (websocket.error) {
    $("#message").textContent = pairingErrorMessage(websocket.error);
  } else if (connected) {
    $("#message").textContent = "Desktop 已认证，可以提交归档请求。";
  } else {
    $("#message").textContent = "等待 Desktop 自动连接；请确认 Desktop 和 Native Host 可用。";
  }
  document.querySelectorAll(".dot").forEach((dot) => { dot.className = `dot ${connected ? "ok" : "warn"}`; });
}

function setActionFeedback(text) {
  const el = $("#action-feedback");
  if (!el) return;
  el.textContent = text;
  el.hidden = !text;
}

async function sendToActiveTab(message, successText) {
  if (!activeTab?.id) return;
  try {
    await chrome.tabs.sendMessage(activeTab.id, message);
    setActionFeedback(successText);
  } catch {
    setActionFeedback("请刷新当前 X 页面后再试。");
  }
}

async function refresh(observeOnly = false) {
  const [status, tab, stored] = await Promise.all([
    send({ type: "get_extension_status", observe_only: observeOnly }),
    chrome.tabs.query({ active: true, currentWindow: true }).then(([t]) => t || {}),
    chrome.storage.local.get(PREFS_KEY).catch(() => ({})),
  ]);
  if (stored?.[PREFS_KEY]) {
    currentPrefs = { ...DEFAULT_PREFS, ...stored[PREFS_KEY] };
  }
  renderPrefs();
  render(status, tab);
}

/** @type {NodeListOf<HTMLElement>} */ (document.querySelectorAll(".tab-btn")).forEach((btn) => {
  btn.addEventListener("click", () => {
    const target = btn.dataset.tab;
    /** @type {NodeListOf<HTMLElement>} */ (document.querySelectorAll(".tab-btn")).forEach((b) => {
      const isSelected = b.dataset.tab === target;
      b.classList.toggle("active", isSelected);
      b.setAttribute("aria-selected", String(isSelected));
    });
    /** @type {NodeListOf<HTMLElement>} */ (document.querySelectorAll(".tab-pane")).forEach((pane) => {
      pane.classList.toggle("active", pane.dataset.pane === target);
    });
  });
});

$("#open-options").addEventListener("click", () => chrome.runtime.openOptionsPage());
$("#extension-version").textContent = `v${chrome.runtime.getManifest().version}`;
$("#reconnect").addEventListener("click", async () => {
  $("#reconnect").disabled = true;
  await send({ type: "reconnect_transport" });
  await refresh();
  $("#reconnect").disabled = false;
});
$("#toggle-floating-panel").addEventListener("click", () => sendToActiveTab({ type: "toggle_floating_panel" }, "已切换页内悬浮批量助手。"));
$("#trigger-select-all").addEventListener("click", () => sendToActiveTab({ type: "select_all_filtered" }, "已按当前筛选条件全选可见项。"));
$("#trigger-auto-scroll").addEventListener("click", () => sendToActiveTab({ type: "toggle_auto_scroll" }, "已切换自动滚动收集。"));
$("#send-account-batch").addEventListener("click", async () => {
  if (!activeProfile) return;
  const btn = $("#send-account-batch");
  btn.disabled = true;
  setActionFeedback(`正在发送 @${activeProfile.username} 到 Desktop…`);
  try {
    await send({
      type: "account_batch_request",
      request_id: `popup-batch-${activeProfile.username}-${Date.now()}`,
      username: activeProfile.username,
      profile_url: activeProfile.profile_url,
      since: formatSinceDate(currentPrefs.sincePreset),
      limit: Number(currentPrefs.limitPreset) > 0 ? Number(currentPrefs.limitPreset) : undefined,
      include_reposts: !currentPrefs.excludeReposts,
      media_kind:
        currentPrefs.mediaKind === "media" ||
        currentPrefs.mediaKind === "photo" ||
        currentPrefs.mediaKind === "video"
          ? currentPrefs.mediaKind
          : undefined,
    });
    setActionFeedback(`已发送 @${activeProfile.username} 及默认筛选条件到 Desktop。`);
  } catch {
    setActionFeedback("发送失败，请确认 Desktop 已连接。");
  } finally {
    btn.disabled = false;
  }
});

/** @type {NodeListOf<HTMLElement>} */ (document.querySelectorAll("#pref-media-group .pill-btn")).forEach((btn) => {
  btn.addEventListener("click", () => saveAndSyncPrefs({ mediaKind: btn.dataset.media }));
});
/** @type {NodeListOf<HTMLElement>} */ (document.querySelectorAll("#pref-since-group .pill-btn")).forEach((btn) => {
  btn.addEventListener("click", () => saveAndSyncPrefs({ sincePreset: btn.dataset.since }));
});
/** @type {NodeListOf<HTMLElement>} */ (document.querySelectorAll("#pref-limit-group .pill-btn")).forEach((btn) => {
  btn.addEventListener("click", () => saveAndSyncPrefs({ limitPreset: Number(btn.dataset.limit) || 0 }));
});
$("#pref-exclude-reposts").addEventListener("change", (event) => {
  saveAndSyncPrefs({ excludeReposts: Boolean(event.target.checked) });
});

chrome.runtime.onMessage.addListener((message, sender) => {
  if (sender.id === chrome.runtime.id && message?.type === "extension_status_changed") refresh(true).catch(() => {});
});
refresh();
