import assert from "node:assert/strict";
import fs from "node:fs";
import path from "node:path";
import test from "node:test";
import { fileURLToPath } from "node:url";

import {
  buildWatchNotification,
  canStartBookmarksBackfill,
  formatWatchCountdown,
  formatWatchRunCounts,
  watchBackfillModeBadge,
  watchStopReasonBadge,
} from "../src/lib/watch-api.ts";

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const desktopRoot = path.resolve(__dirname, "..");

function readDesktopFile(relativePath) {
  return fs.readFileSync(path.join(desktopRoot, relativePath), "utf8");
}

test("buildWatchNotification stays silent on empty runs and queue-paused skips", () => {
  assert.equal(buildWatchNotification(null), null);
  assert.equal(
    buildWatchNotification({
      target_id: "watch-alice",
      username: "alice",
      batch_id: "watch-alice-1",
      trigger_kind: "scheduled",
      status: "SUCCEEDED",
      discovered_count: 10,
      new_enqueued: 0,
      error_code: null,
      error_message: null,
      needs_attention: false,
      finished_at: "2026-12-23T12:00:00Z",
    }),
    null,
  );
  assert.equal(
    buildWatchNotification({
      target_id: "watch-alice",
      username: "alice",
      batch_id: null,
      trigger_kind: "scheduled",
      status: "SKIPPED_QUEUE_PAUSED",
      discovered_count: 0,
      new_enqueued: 0,
      error_code: null,
      error_message: "HTTP 429",
      needs_attention: false,
      finished_at: "2026-12-23T12:00:00Z",
    }),
    null,
  );
});

test("buildWatchNotification emits complete notification when new tweets are enqueued", () => {
  const payload = buildWatchNotification({
    target_id: "watch-alice",
    username: "alice",
    batch_id: "watch-alice-2",
    trigger_kind: "scheduled",
    status: "SUCCEEDED",
    discovered_count: 5,
    new_enqueued: 3,
    error_code: null,
    error_message: null,
    needs_attention: false,
    finished_at: "2026-12-23T12:05:00Z",
  });
  assert.ok(payload);
  assert.equal(payload.category, "complete");
  assert.match(payload.body, /@alice/);
  assert.match(payload.body, /3/);
});

test("buildWatchNotification emits attention notification on auth or circuit-break failure", () => {
  const authPayload = buildWatchNotification({
    target_id: "watch-bob",
    username: "bob",
    batch_id: "watch-bob-1",
    trigger_kind: "scheduled",
    status: "AUTH_PAUSED",
    discovered_count: 0,
    new_enqueued: 0,
    error_code: "AUTH_REQUIRED",
    error_message: "HTTP 401",
    needs_attention: true,
    finished_at: "2026-12-23T12:10:00Z",
  });
  assert.ok(authPayload);
  assert.equal(authPayload.category, "attention");
  assert.match(authPayload.title, /鉴权失效/);
  assert.match(authPayload.body, /@bob/);

  const maxFailPayload = buildWatchNotification({
    target_id: "watch-carol",
    username: "carol",
    batch_id: null,
    trigger_kind: "scheduled",
    status: "FAILED",
    discovered_count: 0,
    new_enqueued: 0,
    error_code: "NETWORK_TIMEOUT",
    error_message: "timeout",
    needs_attention: true,
    finished_at: "2026-12-23T12:15:00Z",
  });
  assert.ok(maxFailPayload);
  assert.equal(maxFailPayload.category, "attention");
  assert.match(maxFailPayload.title, /熔断暂停/);
  assert.match(maxFailPayload.body, /@carol/);
});

test("formatWatchCountdown formats relative times deterministically", () => {
  const base = Date.parse("2026-12-23T12:00:00Z");
  assert.equal(formatWatchCountdown(null, base), "未排程");
  assert.equal(formatWatchCountdown("2026-12-23T11:59:00Z", base), "即将执行");
  assert.equal(formatWatchCountdown("2026-12-23T12:00:45Z", base), "45 秒后");
  assert.equal(formatWatchCountdown("2026-12-23T12:25:00Z", base), "25 分钟后");
  assert.equal(formatWatchCountdown("2026-12-23T14:30:00Z", base), "2 小时 30 分后");
  assert.equal(formatWatchCountdown("2026-12-25T14:00:00Z", base), "2 天 2 小时后");
});

test("buildWatchNotification formats bookmarks notifications distinctly and stays silent on empty runs", () => {
  assert.equal(
    buildWatchNotification({
      target_id: "watch-bookmarks",
      source_type: "bookmarks",
      username: "bookmarks",
      batch_id: "watch-bookmarks-0",
      trigger_kind: "scheduled",
      status: "SUCCEEDED",
      discovered_count: 5,
      new_enqueued: 0,
      error_code: null,
      error_message: null,
      needs_attention: false,
      finished_at: "2026-12-26T12:00:00Z",
    }),
    null,
  );

  const found = buildWatchNotification({
    target_id: "watch-bookmarks",
    source_type: "bookmarks",
    username: "bookmarks",
    batch_id: "watch-bookmarks-1",
    trigger_kind: "scheduled",
    status: "SUCCEEDED",
    discovered_count: 8,
    new_enqueued: 4,
    error_code: null,
    error_message: null,
    needs_attention: false,
    finished_at: "2026-12-26T12:05:00Z",
  });
  assert.ok(found);
  assert.equal(found.category, "complete");
  assert.match(found.title, /X 书签定时巡检发现新推文/);
  assert.match(found.body, /4/);

  const auth = buildWatchNotification({
    target_id: "watch-bookmarks",
    source_type: "bookmarks",
    username: "bookmarks",
    batch_id: null,
    trigger_kind: "scheduled",
    status: "AUTH_PAUSED",
    discovered_count: 0,
    new_enqueued: 0,
    error_code: "AUTH_REQUIRED",
    error_message: "HTTP 401",
    needs_attention: true,
    finished_at: "2026-12-26T12:10:00Z",
  });
  assert.ok(auth);
  assert.equal(auth.category, "attention");
  assert.match(auth.title, /X 书签巡检需要重新登录 Cookie/);
});

test("Watch API, BatchesPage sub-tabs, Bookmarks card, and cookie refresh resume are wired cleanly", () => {
  const apiSource = readDesktopFile("src/lib/watch-api.ts");
  for (const command of [
    "list_watch_targets",
    "upsert_watch_target",
    "delete_watch_target",
    "toggle_watch_target",
    "set_watch_backfill_mode",
    "trigger_watch_target_now",
    "list_watch_runs",
    "get_watch_runtime_status",
    "update_watch_settings",
    "refresh_watch_cookies_and_resume",
  ]) {
    assert.match(apiSource, new RegExp(`"${command}"`), `watch-api.ts must invoke ${command}`);
  }
  assert.match(apiSource, /"watch:status-changed"/);
  assert.match(apiSource, /"watch:run-completed"/);

  const batchesSource = readDesktopFile("src/pages/batches-page.tsx");
  assert.match(batchesSource, /import WatchPanel from "\.\.\/components\/watch-panel\.tsx"/);
  assert.match(batchesSource, /手动批量归档/);
  assert.match(batchesSource, /定时巡检/);
  assert.match(batchesSource, /<WatchPanel knownAccounts=\{knownAccounts\} onOpenSettings=\{onOpenSettings\} \/>/);

  const panelSource = readDesktopFile("src/components/watch-panel.tsx");
  assert.match(panelSource, /import WatchBookmarksCard from "\.\/watch-bookmarks-card\.tsx"/);
  assert.match(panelSource, /refreshWatchCookiesAndResume/);
  assert.match(panelSource, /从扩展刷新 Cookie 并恢复/);

  const bookmarksSource = readDesktopFile("src/components/watch-bookmarks-card.tsx");
  assert.match(bookmarksSource, /一键开启 X 书签定时同步/);
  assert.match(bookmarksSource, /立即同步书签/);
  assert.match(bookmarksSource, /从扩展刷新 Cookie 并立即复检/);
  assert.match(bookmarksSource, /继续回填历史/);
  assert.match(bookmarksSource, /停止回填/);
  assert.match(bookmarksSource, /formatWatchRunCounts/);
  assert.match(bookmarksSource, /watchStopReasonBadge/);

  const mainSource = readDesktopFile("src/main.tsx");
  assert.match(mainSource, /listenWatchRunCompleted/);
  assert.match(mainSource, /buildWatchNotification/);

  const watchFiles = [
    "src/lib/watch-api.ts",
    "src/components/watch-panel.tsx",
    "src/components/watch-bookmarks-card.tsx",
    "src/pages/batches-page.tsx",
    "src/main.tsx",
  ];
  for (const rel of watchFiles) {
    const content = readDesktopFile(rel);
    assert.doesNotMatch(content, /\bas\s+any\b|:\s*any\b|@ts-ignore|@ts-expect-error/, `${rel} must stay strictly typed`);
  }
});

test("formatWatchRunCounts, watchStopReasonBadge, and backfill helpers render Phase 13B diagnostics", () => {
  assert.equal(
    formatWatchRunCounts({
      discovered_count: 52,
      new_enqueued_count: 26,
      created_count: 26,
      reused_count: 4,
      skipped_count: 22,
    }),
    "发现 52 · 新建 26 · 复用 4 · 跳过 22",
  );
  // Legacy pre-0029 row fallback keeps new_enqueued_count visible.
  assert.equal(
    formatWatchRunCounts({
      discovered_count: 10,
      new_enqueued_count: 3,
      created_count: 0,
      reused_count: 0,
      skipped_count: 0,
    }),
    "发现 10 · 新建 3 · 复用 0 · 跳过 0",
  );

  for (const reason of [
    "KNOWN_BOUNDARY",
    "MAX_CANDIDATES",
    "MAX_NEW_CANDIDATES",
    "SOURCE_EXHAUSTED",
    "EMPTY_SOURCE",
    "AUTH_REQUIRED",
    "RATE_LIMITED",
    "EXTRACTOR_NO_OUTPUT",
    "PARSE_FAILED",
  ]) {
    const badge = watchStopReasonBadge(reason);
    assert.ok(badge && badge.text.length > 0, `stop_reason ${reason} must map to a label`);
  }
  assert.equal(watchStopReasonBadge(null), null);

  assert.equal(watchBackfillModeBadge("idle").text, "增量巡检");
  assert.equal(watchBackfillModeBadge("active").text, "历史回填中");
  assert.equal(watchBackfillModeBadge("completed").text, "历史已回填");

  assert.equal(
    canStartBookmarksBackfill({ backfill_mode: "idle", last_stop_reason: "MAX_CANDIDATES" }),
    true,
  );
  assert.equal(
    canStartBookmarksBackfill({ backfill_mode: "active", last_stop_reason: "MAX_CANDIDATES" }),
    false,
  );
  assert.equal(
    canStartBookmarksBackfill({ backfill_mode: "completed", last_stop_reason: "SOURCE_EXHAUSTED" }),
    false,
  );
});
