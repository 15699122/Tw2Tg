import test from "node:test";
import assert from "node:assert/strict";
import {
  createAccountBatchRequest,
  formatNetscapeCookiesTxt,
  readLiveXCookiesTxt,
} from "../src/background.js";
import { WebSocketBridge } from "../src/websocket-bridge.js";

test("formatNetscapeCookiesTxt formats deduplicated Netscape cookie lines", () => {
  const txt = formatNetscapeCookiesTxt([
    { domain: ".x.com", path: "/", secure: true, expirationDate: 1900000000.9, name: "auth_token", value: "abc123" },
    { domain: ".x.com", path: "/", secure: true, expirationDate: 1900000000, name: "auth_token", value: "duplicate" },
    { domain: "twitter.com", path: "/", secure: false, name: "ct0", value: "xyz" },
  ]);
  assert.match(txt, /^# Netscape HTTP Cookie File\n/);
  assert.match(txt, /\.x\.com\tTRUE\t\/\tTRUE\t1900000000\tauth_token\tabc123\n/);
  assert.match(txt, /twitter\.com\tFALSE\t\/\tFALSE\t0\tct0\txyz\n/);
  assert.equal((txt.match(/auth_token/g) || []).length, 1);
});

test("readLiveXCookiesTxt reads x.com and twitter.com cookies from chrome.cookies", async () => {
  const api = {
    cookies: {
      async getAll({ domain }) {
        if (domain === "x.com") {
          return [{ domain: ".x.com", path: "/", secure: true, expirationDate: 1900000000, name: "auth_token", value: "tok" }];
        }
        return [{ domain: ".twitter.com", path: "/", secure: true, expirationDate: 1900000000, name: "ct0", value: "csrf" }];
      },
    },
  };
  const txt = await readLiveXCookiesTxt(api);
  assert.match(txt, /auth_token\ttok/);
  assert.match(txt, /ct0\tcsrf/);
});

test("createAccountBatchRequest attaches cookies_txt only when provided", () => {
  const withoutCookies = createAccountBatchRequest("@alice", "https://x.com/alice", "req-1");
  assert.equal("cookies_txt" in withoutCookies, false);

  const withCookies = createAccountBatchRequest("@alice", "https://x.com/alice", "req-2", "# Netscape HTTP Cookie File\n");
  assert.equal(withCookies.cookies_txt, "# Netscape HTTP Cookie File\n");
});

test("WebSocketBridge accepts account_batch_accepted and routes cookies_request", async () => {
  const requested = [];
  const bridge = new WebSocketBridge({}, { onCookiesRequest: (msg) => requested.push(msg) });
  let resolved = null;
  const timer = setTimeout(() => {}, 5000);
  bridge.pending.set("batch-1", { resolve: (msg) => { resolved = msg; }, reject: () => {}, timer });
  bridge.handleMessage({
    protocol_version: 1,
    request_id: "batch-1",
    message_type: "account_batch_accepted",
    username: "alice",
    profile_url: "https://x.com/alice",
  });
  assert.equal(resolved?.username, "alice");
  bridge.handleMessage({
    protocol_version: 1,
    request_id: "cookies-req-1",
    message_type: "cookies_request",
  });
  assert.equal(requested.length, 1);
  assert.equal(requested[0].request_id, "cookies-req-1");
});
