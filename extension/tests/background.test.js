import test from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { NativeBridge, TransportBridge, createAccountBatchRequest, createArchiveRequest, createQueryStatusRequest, installBackground, isProtocolResponse } from "../src/background.js";
import { RECONNECT_ALARM_NAME, WebSocketBridge } from "../src/websocket-bridge.js";

function createEvent() {
  const listeners = [];
  return { addListener(listener) { listeners.push(listener); }, emit(value) { for (const listener of listeners) listener(value); } };
}

function createChrome(port) {
  return { runtime: { connectNative: () => port } };
}


test("builds versioned browser messages without secrets or paths", () => {
  const archive = createArchiveRequest({ tweet_id: "1", url: "https://x.com/i/status/1" }, "r1");
  assert.equal(archive.message_type, "archive_request");
  assert.equal(archive.protocol_version, 1);
  assert.equal(archive.request_id, "r1");
  assert.deepEqual(createQueryStatusRequest(["1", 1, "2"], "r2").tweet_ids, ["1", "2"]);
  assert.equal(JSON.stringify(archive).includes("cookie"), false);
  assert.equal(isProtocolResponse({ protocol_version: 1, request_id: "r1", message_type: "archive_status" }), true);
  assert.equal(isProtocolResponse({ protocol_version: 1, request_id: "r1", message_type: "archive_status_batch" }), true);
  assert.equal(isProtocolResponse({ protocol_version: 1, request_id: "r1", message_type: "unknown" }), false);
  assert.equal(isProtocolResponse({ protocol_version: 2, request_id: "r1", message_type: "archive_status" }), false);
});

test("routes Native Messaging responses to the matching request", async () => {
  const port = { onMessage: createEvent(), onDisconnect: createEvent(), postMessage(message) { setTimeout(() => this.onMessage.emit({ protocol_version: 1, request_id: message.request_id, message_type: "archive_status", state: "QUEUED" }), 0); } };
  const bridge = new NativeBridge(createChrome(port));
  await assert.doesNotReject(async () => {
    const response = await bridge.send(createArchiveRequest({ tweet_id: "1", url: "https://x.com/i/status/1" }, "r1"));
    assert.equal(response.state, "QUEUED");
  });
});


test("rejects pending requests when the Native Host disconnects", async () => {
  const port = { onMessage: createEvent(), onDisconnect: createEvent(), postMessage() {} };
  const bridge = new NativeBridge(createChrome(port));
  const pending = bridge.send(createArchiveRequest({ tweet_id: "1", url: "https://x.com/i/status/1" }, "r1"));
  port.onDisconnect.emit();
  await assert.rejects(pending, /Native Host disconnected/);
});

test("uses the browser runtime lastError when Native Messaging disconnects", async () => {
  const port = { onMessage: createEvent(), onDisconnect: createEvent(), postMessage() {} };
  const chrome = createChrome(port);
  chrome.runtime.lastError = { message: "Specified native messaging host not found." };
  const bridge = new NativeBridge(chrome);
  const pending = bridge.send(createArchiveRequest({ tweet_id: "1", url: "https://x.com/i/status/1" }, "r-last-error"));
  port.onDisconnect.emit();
  await assert.rejects(pending, /Specified native messaging host not found/);
});

test("creates a fresh Native Messaging port after disconnect", async () => {
  const ports = [
    { onMessage: createEvent(), onDisconnect: createEvent(), postMessage() {} },
    { onMessage: createEvent(), onDisconnect: createEvent(), postMessage(message) { this.onMessage.emit({ protocol_version: 1, request_id: message.request_id, message_type: "archive_status", state: "QUEUED" }); } },
  ];
  let index = 0;
  const chrome = { runtime: { connectNative: () => ports[index++] } };
  const bridge = new NativeBridge(chrome);
  const first = bridge.connect();
  first.onDisconnect.emit();
  const response = await bridge.send(createArchiveRequest({ tweet_id: "1", url: "https://x.com/i/status/1" }, "r-reconnect"));
  assert.equal(response.state, "QUEUED");
  assert.equal(index, 2);
});

test("converts synchronous connect failures into useful errors", async () => {
  const chrome = { runtime: { connectNative() { throw new Error("Specified native messaging host not found."); } } };
  const bridge = new NativeBridge(chrome);
  await assert.rejects(
    bridge.send(createArchiveRequest({ tweet_id: "1", url: "https://x.com/i/status/1" }, "r-connect-failure")),
    /Specified native messaging host not found/,
  );
});

test("rejects a Native Pipe unavailable response", async () => {
  const port = {
    onMessage: createEvent(),
    onDisconnect: createEvent(),
    postMessage(message) {
      setTimeout(() => this.onMessage.emit({
        protocol_version: 1,
        request_id: message.request_id,
        message_type: "error",
        error_code: "NATIVE_PIPE_UNAVAILABLE",
        error_message: "Named Pipe forwarding is not configured",
      }), 0);
    },
  };
  const bridge = new NativeBridge(createChrome(port));
  await assert.rejects(
    bridge.send(createArchiveRequest({ tweet_id: "1", url: "https://x.com/i/status/1" }, "r1")),
    /Named Pipe forwarding is not configured/,
  );
});

test("times out pending requests and removes them from the bridge", async () => {
  const port = { onMessage: createEvent(), onDisconnect: createEvent(), postMessage() {} };
  const bridge = new NativeBridge(createChrome(port), undefined, { requestTimeoutMs: 10 });
  const pending = bridge.send(createArchiveRequest({ tweet_id: "1", url: "https://x.com/i/status/1" }, "r-timeout"));
  await assert.rejects(pending, (error) => {
    assert.equal(error.code, "NATIVE_REQUEST_TIMEOUT");
    assert.equal(error.retryable, true);
    return /timed out/.test(error.message);
  });
  assert.equal(bridge.pending.size, 0);
});

test("rejects duplicate request IDs without replacing the original waiter", async () => {
  const port = {
    onMessage: createEvent(),
    onDisconnect: createEvent(),
    postMessage() {},
  };
  const bridge = new NativeBridge(createChrome(port), undefined, { requestTimeoutMs: 30 });
  const first = bridge.send(createArchiveRequest({ tweet_id: "1", url: "https://x.com/i/status/1" }, "r-duplicate"));
  await assert.rejects(
    bridge.send(createArchiveRequest({ tweet_id: "1", url: "https://x.com/i/status/1" }, "r-duplicate")),
    (error) => error.code === "DUPLICATE_REQUEST_ID",
  );
  port.onDisconnect.emit();
  await assert.rejects(first, /Native Host disconnected/);
});

test("preserves structured Native Host errors", async () => {
  const port = {
    onMessage: createEvent(),
    onDisconnect: createEvent(),
    postMessage(message) {
      this.onMessage.emit({
        protocol_version: 1,
        request_id: message.request_id,
        message_type: "error",
        error_code: "PROTOCOL_ERROR",
        error_message: "invalid browser payload",
        retryable: false,
      });
    },
  };
  const bridge = new NativeBridge(createChrome(port));
  await assert.rejects(
    bridge.send(createArchiveRequest({ tweet_id: "1", url: "https://x.com/i/status/1" }, "r-structured")),
    (error) => {
      assert.equal(error.code, "PROTOCOL_ERROR");
      assert.equal(error.retryable, false);
      assert.equal(error.request_id, "r-structured");
      return error.message === "invalid browser payload";
    },
  );
});

test("ignores late messages and disconnects from an old port generation", async () => {
  const ports = [
    { onMessage: createEvent(), onDisconnect: createEvent(), postMessage() {} },
    { onMessage: createEvent(), onDisconnect: createEvent(), postMessage(message) {
      this.onMessage.emit({ protocol_version: 1, request_id: message.request_id, message_type: "archive_status", state: "QUEUED" });
    } },
  ];
  let index = 0;
  const bridge = new NativeBridge({ runtime: { connectNative: () => ports[index++] } });
  const oldPort = bridge.connect();
  oldPort.onDisconnect.emit();
  const response = await bridge.send(createArchiveRequest({ tweet_id: "1", url: "https://x.com/i/status/1" }, "r-generation"));
  assert.equal(response.state, "QUEUED");
  oldPort.onDisconnect.emit();
  oldPort.onMessage.emit({ protocol_version: 1, request_id: "r-generation", message_type: "error", error_code: "OLD", error_message: "stale" });
  assert.equal(bridge.port, ports[1]);
});

test("converts postMessage failures into structured errors and cleans pending state", async () => {
  const port = { onMessage: createEvent(), onDisconnect: createEvent(), postMessage() { throw new Error("post failed"); } };
  const bridge = new NativeBridge(createChrome(port));
  await assert.rejects(
    bridge.send(createArchiveRequest({ tweet_id: "1", url: "https://x.com/i/status/1" }, "r-post-failure")),
    (error) => error.code === "NATIVE_REQUEST_FAILED" && error.retryable === true,
  );
  assert.equal(bridge.pending.size, 0);
});

test("WebSocket bridge authenticates before routing a BrowserResponse", async () => {
  let socket;
  class FakeSocket {
    constructor(url) { this.url = url; this.readyState = 0; socket = this; queueMicrotask(() => { this.readyState = 1; this.onopen?.(); }); }
    send(value) {
      const message = JSON.parse(value);
      if (message.message_type === "authenticate") {
        queueMicrotask(() => this.onmessage?.({ data: JSON.stringify({ protocol_version: 1, message_type: "authentication_response", authenticated: true }) }));
      } else {
        queueMicrotask(() => this.onmessage?.({ data: JSON.stringify({ protocol_version: 1, request_id: message.request_id, message_type: "archive_status", state: "QUEUED" }) }));
      }
    }
    close() { this.readyState = 3; this.onclose?.(); }
  }
  const bridge = new WebSocketBridge({}, { socketFactory: FakeSocket, requestTimeoutMs: 50 });
  bridge.settings = { enabled: true, mode: "legacy", port: 17321, token: "pairing-token" };
  const response = await bridge.send(createArchiveRequest({ tweet_id: "1", url: "https://x.com/i/status/1" }, "ws-auth"));
  assert.equal(socket.url, "ws://127.0.0.1:17321");
  assert.equal(response.state, "QUEUED");
  assert.equal(bridge.getStatus().state, "connected");
});

test("WebSocket bridge rejects pending requests when the socket disconnects", async () => {
  let socket;
  class FakeSocket {
    constructor() { this.readyState = 0; socket = this; queueMicrotask(() => { this.readyState = 1; this.onopen?.(); }); }
    send(value) {
      if (JSON.parse(value).message_type === "authenticate") queueMicrotask(() => this.onmessage?.({ data: JSON.stringify({ protocol_version: 1, message_type: "authentication_response", authenticated: true }) }));
    }
    close() { this.readyState = 3; this.onclose?.(); }
  }
  const bridge = new WebSocketBridge({}, { socketFactory: FakeSocket, requestTimeoutMs: 50 });
  bridge.settings = { enabled: true, mode: "legacy", port: 17321, token: "pairing-token" };
  await bridge.connect();
  const pending = bridge.send(createArchiveRequest({ tweet_id: "1", url: "https://x.com/i/status/1" }, "ws-disconnect"));
  await Promise.resolve();
  socket.onclose();
  await assert.rejects(pending, (error) => error.code === "WEBSOCKET_DISCONNECTED");
  assert.equal(bridge.pending.size, 0);
});

test("WebSocket bridge does not connect while disabled and clears pending reconnect", async () => {
  let connections = 0;
  class FakeSocket {
    constructor() { connections += 1; this.readyState = 0; queueMicrotask(() => { this.readyState = 1; this.onopen?.(); }); }
    send(value) {
      if (JSON.parse(value).message_type === "authenticate") queueMicrotask(() => this.onmessage?.({ data: JSON.stringify({ protocol_version: 1, message_type: "authentication_response", authenticated: true }) }));
    }
    close() { this.readyState = 3; this.onclose?.(); }
  }
  const bridge = new WebSocketBridge({}, { socketFactory: FakeSocket, retryDelaysMs: [1] });
  bridge.settings = { enabled: false, mode: "legacy", port: 17321, token: "pairing-token" };
  await assert.rejects(bridge.connect(), (error) => error.code === "WEBSOCKET_DISABLED");
  assert.equal(connections, 0);
  bridge.settings.enabled = true;
  await bridge.connect();
  bridge.socket.onclose();
  assert.ok(bridge.retryTimer);
  bridge.settings.enabled = false;
  bridge.disconnect("settings changed");
  await new Promise((resolve) => setTimeout(resolve, 5));
  assert.equal(connections, 1);
  assert.equal(bridge.retryTimer, null);
  assert.equal(bridge.getStatus().state, "disabled");
});


test("WebSocket bridge times out authentication instead of leaving background ready pending", async () => {
  class SilentSocket {
    constructor() { this.readyState = 0; queueMicrotask(() => { this.readyState = 1; this.onopen?.(); }); }
    send() {}
    close() { this.readyState = 3; this.onclose?.(); }
  }
  const bridge = new WebSocketBridge({}, { socketFactory: SilentSocket, authenticationTimeoutMs: 5, retryDelaysMs: [1] });
  bridge.settings = { enabled: true, mode: "legacy", port: 17321, token: "pairing-token" };
  await assert.rejects(bridge.connect(), (error) => error.code === "WEBSOCKET_AUTH_TIMEOUT");
  assert.equal(bridge.getStatus().state, "auth_timeout");
  assert.equal(bridge.socket, null);
});

test("WebSocket bridge never reports authenticated while its socket is gone", async () => {
  let socket;
  class FakeSocket {
    constructor() { this.readyState = 0; socket = this; queueMicrotask(() => { this.readyState = 1; this.onopen?.(); }); }
    send(value) {
      if (JSON.parse(value).message_type === "authenticate") queueMicrotask(() => this.onmessage?.({ data: JSON.stringify({ protocol_version: 1, message_type: "authentication_response", authenticated: true }) }));
    }
    close() { this.readyState = 3; }
  }
  const bridge = new WebSocketBridge({}, { socketFactory: FakeSocket, retryDelaysMs: [1] });
  bridge.settings = { enabled: true, mode: "legacy", port: 17321, token: "pairing-token" };
  await bridge.connect();
  assert.equal(bridge.getStatus().authenticated, true);

  // The socket disappears without `onclose` running — for example when the
  // browser tears down the worker that owned it. The cached state would still
  // say "connected", which is exactly the disagreement the two sides must not
  // show, so the reported state follows the live socket instead.
  socket.readyState = 3;
  assert.equal(bridge.state, "connected", "the cached flag is still stale");
  const status = bridge.getStatus();
  assert.equal(status.state, "disconnected");
  assert.equal(status.authenticated, false);
  assert.equal(bridge.liveState(), "disconnected");
});

test("a status read reconnects a configured bridge whose socket died silently", async () => {
  let connections = 0;
  class FakeSocket {
    constructor() { connections += 1; this.readyState = 0; queueMicrotask(() => { this.readyState = 1; this.onopen?.(); }); }
    send(value) {
      if (JSON.parse(value).message_type === "authenticate") queueMicrotask(() => this.onmessage?.({ data: JSON.stringify({ protocol_version: 1, message_type: "authentication_response", authenticated: true }) }));
    }
    close() { this.readyState = 3; }
  }
  const bridge = new WebSocketBridge({}, { socketFactory: FakeSocket, retryDelaysMs: [1] });
  bridge.settings = { enabled: true, mode: "legacy", port: 17321, token: "pairing-token" };
  await bridge.connect();
  assert.equal(connections, 1);

  // A dead socket leaves no timer behind, so healing must not wait for a
  // manual reconnect click.
  bridge.socket.readyState = 3;
  assert.equal(bridge.ensureConnected(), true);
  await new Promise((resolve) => setTimeout(resolve, 10));
  assert.equal(connections, 2, "the status read re-established the connection");
  assert.equal(bridge.liveState(), "connected");

  // A live connection must not pile up extra sockets, and a disabled bridge
  // must stay untouched.
  assert.equal(bridge.ensureConnected(), false);
  bridge.settings = { enabled: false, port: 17321, token: "pairing-token" };
  assert.equal(bridge.ensureConnected(), false);
});

test("a status read can retry after the automatic reconnect budget is exhausted", async () => {
  let available = false;
  let connections = 0;
  class FakeSocket {
    constructor() {
      connections += 1;
      this.readyState = 0;
      queueMicrotask(() => {
        if (!available) { this.onerror?.(); return; }
        this.readyState = 1;
        this.onopen?.();
      });
    }
    send() { queueMicrotask(() => this.onmessage?.({ data: JSON.stringify({ protocol_version: 1, message_type: "authentication_response", authenticated: true }) })); }
    close() { this.readyState = 3; }
  }
  const bridge = new WebSocketBridge({}, { socketFactory: FakeSocket, retryDelaysMs: [1] });
  bridge.settings = { enabled: true, mode: "legacy", port: 17321, token: "pairing-token" };
  await assert.rejects(bridge.connect());
  await new Promise((resolve) => setTimeout(resolve, 20));
  assert.equal(connections, 2);
  assert.equal(bridge.retryTimer, null);
  available = true;
  assert.equal(bridge.ensureConnected(), true);
  await new Promise((resolve) => setTimeout(resolve, 20));
  assert.equal(connections, 3);
  assert.equal(bridge.getStatus().authenticated, true);
  bridge.disconnect();
});

test("WebSocket bridge does not retry an authentication failure until settings change", async () => {
  let connections = 0;
  class FakeSocket {
    constructor() { connections += 1; this.readyState = 0; queueMicrotask(() => { this.readyState = 1; this.onopen?.(); }); }
    send() { queueMicrotask(() => this.onmessage?.({ data: JSON.stringify({ protocol_version: 1, message_type: "authentication_response", authenticated: false, error_code: "BAD_TOKEN" }) })); }
    close() { this.readyState = 3; }
  }
  const bridge = new WebSocketBridge({}, { socketFactory: FakeSocket, retryDelaysMs: [1] });
  bridge.settings = { enabled: true, mode: "legacy", port: 17321, token: "wrong-token" };
  await assert.rejects(bridge.connect(), (error) => error.code === "WEBSOCKET_AUTH_FAILED");
  await new Promise((resolve) => setTimeout(resolve, 5));
  assert.equal(connections, 1);
  assert.equal(bridge.retryTimer, null);
  assert.equal(bridge.getStatus().state, "auth_failed");
});

test("Native fallback is used only when WebSocket is not configured", async () => {
  let nativeSends = 0;
  const native = { send: async () => { nativeSends += 1; return { state: "QUEUED" }; } };
  const websocket = {
    settings: { enabled: false, token: "" },
    liveState: () => "disconnected",
    send: async () => { throw new Error("must not be called"); },
  };
  const bridge = new TransportBridge({}, { native, websocket, compatibilityMode: "native" });
  const response = await bridge.send(createArchiveRequest({ tweet_id: "1" }, "native-fallback"));
  assert.equal(response.state, "QUEUED");
  assert.equal(nativeSends, 1);
});

test("WebSocket authentication failure never falls back to Native Messaging", async () => {
  let nativeSends = 0;
  const native = { send: async () => { nativeSends += 1; return { state: "QUEUED" }; } };
  const websocket = {
    settings: { enabled: true, token: "configured" },
    liveState: () => "disconnected",
    send: async () => { throw Object.assign(new Error("authentication rejected"), { code: "WEBSOCKET_AUTH_FAILED" }); },
  };
  const bridge = new TransportBridge({}, { native, websocket });
  bridge.channel = "websocket";
  await assert.rejects(
    bridge.send(createArchiveRequest({ tweet_id: "1" }, "auth-failure-no-fallback")),
    (error) => error.code === "WEBSOCKET_AUTH_FAILED",
  );
  assert.equal(nativeSends, 0);
});

test("WebSocket request failure after submission is not replayed over Native Messaging", async () => {
  let nativeSends = 0;
  let websocketSends = 0;
  const native = { send: async () => { nativeSends += 1; return { state: "QUEUED" }; } };
  const websocket = {
    settings: { enabled: true, token: "configured" },
    liveState: () => "connected",
    send: async () => { websocketSends += 1; throw Object.assign(new Error("response lost"), { code: "WEBSOCKET_REQUEST_TIMEOUT" }); },
  };
  const bridge = new TransportBridge({}, { native, websocket });
  bridge.channel = "websocket";
  await assert.rejects(
    bridge.send(createArchiveRequest({ tweet_id: "1" }, "response-loss-no-replay")),
    (error) => error.code === "WEBSOCKET_REQUEST_TIMEOUT",
  );
  assert.equal(websocketSends, 1);
  assert.equal(nativeSends, 0);
});

test("createArchiveRequest strips UI-only media metadata fields prohibited by BrowserTweet", () => {
  const archive = createArchiveRequest(
    {
      tweet_id: "1234567890",
      url: "https://x.com/xiaost111/status/1234567890",
      username: "xiaost111",
      display_name: "Xiaost",
      text: "hello",
      created_at: "2026-12-15T10:00:00.000Z",
      tweet_type: "quote",
      reply_to: null,
      has_media: true,
      media_kind: "photo",
      media_count: 4,
      tags: [" illustration ", "", "art"],
      quoted_tweet: {
        tweet_id: "987654321",
        url: "https://x.com/i/status/987654321",
        tweet_type: "post",
        has_media: true,
        media_count: 1,
      },
    },
    "r-sanitize",
  );
  assert.deepEqual(archive.tweet, {
    tweet_id: "1234567890",
    url: "https://x.com/xiaost111/status/1234567890",
    username: "xiaost111",
    display_name: "Xiaost",
    text: "hello",
    created_at: "2026-12-15T10:00:00.000Z",
    tweet_type: "quote",
    reply_to: null,
    quoted_tweet: {
      tweet_id: "987654321",
      url: "https://x.com/i/status/987654321",
      tweet_type: "post",
    },
    tags: ["illustration", "art"],
  });
  assert.equal("has_media" in archive.tweet, false);
  assert.equal("media_kind" in archive.tweet, false);
  assert.equal("media_count" in archive.tweet, false);
});

test("routes account_summary and common_tags responses over Native and WebSocket bridges", async () => {
  assert.equal(isProtocolResponse({ protocol_version: 1, request_id: "r1", message_type: "account_summary" }), true);
  assert.equal(isProtocolResponse({ protocol_version: 1, request_id: "r2", message_type: "common_tags" }), true);
  class FakeSocket {
    constructor() { this.readyState = 0; queueMicrotask(() => { this.readyState = 1; this.onopen?.(); }); }
    send(value) {
      const message = JSON.parse(value);
      if (message.message_type === "authenticate") {
        queueMicrotask(() => this.onmessage?.({ data: JSON.stringify({ protocol_version: 1, message_type: "authentication_response", authenticated: true }) }));
      } else if (message.message_type === "query_account_summary") {
        queueMicrotask(() => this.onmessage?.({ data: JSON.stringify({ protocol_version: 1, request_id: message.request_id, message_type: "account_summary", username: message.username, last_archived_at: "2026-12-14T00:00:00Z", archived_count: 12 }) }));
      } else if (message.message_type === "list_common_tags") {
        queueMicrotask(() => this.onmessage?.({ data: JSON.stringify({ protocol_version: 1, request_id: message.request_id, message_type: "common_tags", tags: ["art", "photo"] }) }));
      }
    }
    close() { this.readyState = 3; this.onclose?.(); }
  }
  const bridge = new WebSocketBridge({}, { socketFactory: FakeSocket, requestTimeoutMs: 50 });
  bridge.settings = { enabled: true, mode: "legacy", port: 17321, token: "pairing-token" };
  const summary = await bridge.send({ protocol_version: 1, request_id: "acct-1", message_type: "query_account_summary", username: "xiaost111" });
  assert.equal(summary.message_type, "account_summary");
  assert.equal(summary.archived_count, 12);
  const tags = await bridge.send({ protocol_version: 1, request_id: "tags-1", message_type: "list_common_tags", limit: 12 });
  assert.equal(tags.message_type, "common_tags");
  assert.deepEqual(tags.tags, ["art", "photo"]);
  bridge.disconnect();
});

test("createAccountBatchRequest forwards media_kind='media' and popup exposes media-only option", () => {
  const mediaReq = createAccountBatchRequest("alice", "https://x.com/alice", "req-m1", null, {
    include_reposts: false,
    media_kind: "media",
  });
  assert.equal(mediaReq.media_kind, "media");
  assert.equal(mediaReq.include_reposts, false);

  const photoReq = createAccountBatchRequest("alice", "https://x.com/alice", "req-m2", null, {
    media_kind: "photo",
  });
  assert.equal(photoReq.media_kind, "photo");

  const allReq = createAccountBatchRequest("alice", "https://x.com/alice", "req-m3", null, {
    media_kind: "all",
  });
  assert.equal("media_kind" in allReq, false);

  const popupHtml = readFileSync(new URL("../popup.html", import.meta.url), "utf8");
  const popupJs = readFileSync(new URL("../popup.js", import.meta.url), "utf8");
  assert.match(popupHtml, /data-media="media">仅媒体</);
  assert.match(popupJs, /currentPrefs\.mediaKind === "media"/);
});

test("P1-02: fast backoff exhaustion arms MV3 reconnect alarm and recovers when desktop returns", async () => {
  let available = false;
  let connections = 0;
  const createdAlarms = [];
  const clearedAlarms = [];
  const onAlarm = createEvent();
  const onActivated = createEvent();
  const onFocusChanged = createEvent();
  const api = {
    runtime: { id: "ext-id", onMessage: createEvent() },
    alarms: {
      create(name, info) { createdAlarms.push({ name, info }); },
      clear(name) { clearedAlarms.push(name); },
      onAlarm,
    },
    tabs: { onActivated },
    windows: { WINDOW_ID_NONE: -1, onFocusChanged },
  };
  class FakeSocket {
    constructor() {
      connections += 1;
      this.readyState = 0;
      queueMicrotask(() => {
        if (!available) { this.onerror?.(); return; }
        this.readyState = 1;
        this.onopen?.();
      });
    }
    send() {
      queueMicrotask(() => this.onmessage?.({
        data: JSON.stringify({ protocol_version: 1, message_type: "authentication_response", authenticated: true }),
      }));
    }
    close() { this.readyState = 3; }
  }
  const websocket = new WebSocketBridge(api, { socketFactory: FakeSocket, retryDelaysMs: [1, 1] });
  websocket.settings = { enabled: true, mode: "legacy", port: 17321, token: "pairing-token" };
  const bridge = new TransportBridge(api, { websocket });
  bridge.initialize = async () => bridge.getStatus({ recover: false });
  installBackground(api, bridge);

  await assert.rejects(websocket.connect());
  await new Promise((resolve) => setTimeout(resolve, 30));
  assert.equal(connections, 3, "initial attempt + 2 fast retries");
  assert.equal(websocket.retryTimer, null);
  assert.ok(createdAlarms.some((a) => a.name === RECONNECT_ALARM_NAME));

  // Desktop comes back; MV3 alarm triggers recovery and clears alarm upon connect.
  available = true;
  onAlarm.emit({ name: RECONNECT_ALARM_NAME });
  await new Promise((resolve) => setTimeout(resolve, 30));
  assert.equal(connections, 4);
  assert.equal(websocket.liveState(), "connected");
  assert.ok(clearedAlarms.includes(RECONNECT_ALARM_NAME));

  // Subsequent tab activation / window focus must not open duplicate connections.
  onActivated.emit({ tabId: 1 });
  onFocusChanged.emit(10);
  onFocusChanged.emit(-1);
  await new Promise((resolve) => setTimeout(resolve, 20));
  assert.equal(connections, 4, "single-connection constraint preserved");
  websocket.disconnect();
});

test("P1-02: auth_failed, auth_timeout, and disabled states never arm alarms or retry on wakeups", async () => {
  const createdAlarms = [];
  const clearedAlarms = [];
  const api = {
    alarms: {
      create(name) { createdAlarms.push(name); },
      clear(name) { clearedAlarms.push(name); },
    },
  };
  let connections = 0;
  class AuthFailSocket {
    constructor() { connections += 1; this.readyState = 0; queueMicrotask(() => { this.readyState = 1; this.onopen?.(); }); }
    send() {
      queueMicrotask(() => this.onmessage?.({
        data: JSON.stringify({ protocol_version: 1, message_type: "authentication_response", authenticated: false, error_code: "BAD_TOKEN" }),
      }));
    }
    close() { this.readyState = 3; }
  }
  const bridge = new WebSocketBridge(api, { socketFactory: AuthFailSocket, retryDelaysMs: [1] });
  bridge.settings = { enabled: true, mode: "legacy", port: 17321, token: "bad-token" };
  await assert.rejects(bridge.connect(), (e) => e.code === "WEBSOCKET_AUTH_FAILED");
  assert.equal(createdAlarms.length, 0);
  assert.equal(bridge.handleReconnectWakeup(), false);
  assert.equal(connections, 1);

  // auth_timeout also blocks wakeups
  bridge.state = "auth_timeout";
  assert.equal(bridge.handleReconnectWakeup(), false);

  // disabled also blocks wakeups
  bridge.state = "disconnected";
  bridge.settings = { enabled: false, mode: "legacy", port: 17321, token: "bad-token" };
  assert.equal(bridge.handleReconnectWakeup(), false);
  assert.equal(createdAlarms.length, 0);

  const manifest = JSON.parse(readFileSync(new URL("../manifest.json", import.meta.url), "utf8"));
  assert.ok(manifest.permissions.includes("alarms"));
});
