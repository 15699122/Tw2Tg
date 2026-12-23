import test from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import {
  formatMiddleEllipsisPath,
  formatReconcileError,
  parseDuplicatePayload,
  parseIssuePayload,
  parseMissingLocalPayload,
  parseMissingPayload,
  parseOrphanRemotePayload,
  parsePartialAlbumPayload,
  summarizeRetrySelection,
} from "../src/lib/reconcile-api.ts";

test("parseMissingPayload handles full, empty, and unknown fields safely", () => {
  const full = parseMissingPayload({
    expected_count: 3,
    missing_media_asset_ids: [11, 12, "13", "bad"],
    reason: "all_deleted_remote",
    extra_unknown: true,
  });
  assert.equal(full.kind, "missing");
  assert.equal(full.expectedCount, 3);
  assert.deepEqual(full.missingMediaAssetIds, [11, 12, 13]);
  assert.equal(full.reason, "all_deleted_remote");
  assert.equal(full.reasonLabel, "远端已全删");

  const empty = parseMissingPayload(null);
  assert.equal(empty.expectedCount, 0);
  assert.deepEqual(empty.missingMediaAssetIds, []);
  assert.equal(empty.reason, "never_delivered");
  assert.equal(empty.reasonLabel, "从未投递");
});

test("parsePartialAlbumPayload handles valid and malformed inputs", () => {
  const parsed = parsePartialAlbumPayload({
    expected_count: 4,
    active_count: 3,
    missing_media_asset_ids: [42],
    present_message_ids: [1001, 1002, 1004],
  });
  assert.equal(parsed.kind, "partial_album");
  assert.equal(parsed.expectedCount, 4);
  assert.equal(parsed.activeCount, 3);
  assert.deepEqual(parsed.missingMediaAssetIds, [42]);
  assert.deepEqual(parsed.presentMessageIds, [1001, 1002, 1004]);

  const fallback = parsePartialAlbumPayload("not-an-object");
  assert.equal(fallback.expectedCount, 0);
  assert.equal(fallback.activeCount, 0);
  assert.deepEqual(fallback.missingMediaAssetIds, []);
});

test("parseDuplicatePayload separates keep and duplicate message IDs", () => {
  const parsed = parseDuplicatePayload({
    expected_count: 2,
    remote_count: 4,
    keep_message_ids: [201, 202],
    duplicate_message_ids: [301, 302],
  });
  assert.equal(parsed.kind, "duplicate");
  assert.equal(parsed.expectedCount, 2);
  assert.equal(parsed.remoteCount, 4);
  assert.deepEqual(parsed.keepMessageIds, [201, 202]);
  assert.deepEqual(parsed.duplicateMessageIds, [301, 302]);
});

test("parseOrphanRemotePayload handles missing tweet anchor and excerpt", () => {
  const parsed = parseOrphanRemotePayload({
    message_ids: [501],
    parsed_tweet_id: "  ",
    date_unix: 1766016000,
    media_count: 1,
    caption_excerpt: "孤儿媒体摘要",
  });
  assert.equal(parsed.kind, "orphan_remote");
  assert.deepEqual(parsed.messageIds, [501]);
  assert.equal(parsed.parsedTweetId, null);
  assert.equal(parsed.dateUnix, 1766016000);
  assert.equal(parsed.mediaCount, 1);
  assert.equal(parsed.captionExcerpt, "孤儿媒体摘要");
});

test("parseMissingLocalPayload distinguishes corrupted vs missing", () => {
  const corrupted = parseMissingLocalPayload({
    media_asset_id: 9,
    media_index: 2,
    local_rel_path: "Tweets/a/1/02.jpg",
    local_state: "corrupted",
  });
  assert.equal(corrupted.kind, "missing_local");
  assert.equal(corrupted.mediaAssetId, 9);
  assert.equal(corrupted.mediaIndex, 2);
  assert.equal(corrupted.localRelPath, "Tweets/a/1/02.jpg");
  assert.equal(corrupted.localStateLabel, "0 字节损坏");

  const missing = parseMissingLocalPayload({});
  assert.equal(missing.localState, "missing");
  assert.equal(missing.localStateLabel, "磁盘缺失");
  assert.equal(missing.localRelPath, null);
});

test("parseIssuePayload dispatches all 5 types and tolerates unknown type", () => {
  assert.equal(parseIssuePayload({ issue_type: "missing", payload: {} }).kind, "missing");
  assert.equal(parseIssuePayload({ issue_type: "partial_album", payload: {} }).kind, "partial_album");
  assert.equal(parseIssuePayload({ issue_type: "duplicate", payload: {} }).kind, "duplicate");
  assert.equal(parseIssuePayload({ issue_type: "orphan_remote", payload: {} }).kind, "orphan_remote");
  assert.equal(parseIssuePayload({ issue_type: "missing_local", payload: {} }).kind, "missing_local");
  assert.equal(parseIssuePayload({ issue_type: "future_type", payload: { x: 1 } }).kind, "unknown");
});

test("formatReconcileError produces actionable Chinese messages for ChatIdMismatch and JSON errors", () => {
  const mismatch = formatReconcileError("chat id mismatch: expected -1001, got -1002");
  assert.match(mismatch, /频道 ID 与当前配置的目标频道不一致/);

  const invalidJson = formatReconcileError("invalid json: EOF while parsing");
  assert.match(invalidJson, /Machine-readable JSON/);

  const fullAccount = formatReconcileError("chats.list does not contain target channel");
  assert.match(fullAccount, /全账号导出备份/);
});

test("summarizeRetrySelection counts only retryable missing and partial_album issues", () => {
  const summary = summarizeRetrySelection([
    { id: 1, issue_type: "missing", tweet_id: "100", payload: { expected_count: 2, missing_media_asset_ids: [10, 11] } },
    { id: 2, issue_type: "partial_album", tweet_id: "200", payload: { expected_count: 4, active_count: 3, missing_media_asset_ids: [22] } },
    { id: 3, issue_type: "duplicate", tweet_id: "300", payload: { duplicate_message_ids: [99] } },
    { id: 4, issue_type: "orphan_remote", tweet_id: null, payload: { message_ids: [88] } },
  ]);
  assert.equal(summary.issueCount, 2);
  assert.equal(summary.tweetCount, 2);
  assert.equal(summary.mediaCount, 3);
  assert.deepEqual(summary.issueIds, [1, 2]);
});

test("Reconcile UI components wire dry-run protection, native drag-drop, confirmation dialog, and sidebar nav", () => {
  const main = readFileSync(new URL("../src/main.jsx", import.meta.url), "utf8");
  assert.match(main, /import ReconcilePage from "\.\/pages\/reconcile-page\.tsx"/);
  assert.match(main, /label="对账体检"/);

  const summaryBar = readFileSync(new URL("../src/components/reconcile-summary-bar.tsx", import.meta.url), "utf8");
  assert.match(summaryBar, /预览模式 · 未写入数据库/);
  assert.match(summaryBar, /直接以此文件正式执行/);
  assert.match(summaryBar, /reconcile-kpi-strip/);
  assert.match(summaryBar, /当前已选/);
  assert.doesNotMatch(summaryBar, /metric-icon/);

  const importPanel = readFileSync(new URL("../src/components/reconcile-import-panel.tsx", import.meta.url), "utf8");
  assert.match(importPanel, /subscribeNativeDragDrop/);
  assert.match(importPanel, /ChatExport_\*/);
  assert.match(importPanel, /预检预览 \(Dry Run\)/);
  assert.match(importPanel, /CardFooter/);
  assert.match(importPanel, /reconcile-watch-subfields-disabled/);
  assert.match(importPanel, /reconcile-disclosure/);
  assert.doesNotMatch(importPanel, /reconcile-dropzone-icon/);

  const issuesPanel = readFileSync(new URL("../src/components/reconcile-issues-panel.tsx", import.meta.url), "utf8");
  assert.match(issuesPanel, /请先正式执行对账后再处理差异/);
  assert.match(issuesPanel, /复制多余 message_id/);
  assert.match(issuesPanel, /role="dialog"/);
  assert.match(issuesPanel, /确认注入补传队列/);

  const page = readFileSync(new URL("../src/pages/reconcile-page.tsx", import.meta.url), "utf8");
  assert.match(page, /enqueueReconcileRetryJobs/);
  assert.match(page, /listenReconcileExportDetected/);
  assert.match(page, /legacy_unverified_count/);
  assert.match(page, /reconcile-banner-close/);

  const tagPanel = readFileSync(new URL("../src/components/auto-tag-rules-panel.tsx", import.meta.url), "utf8");
  assert.match(tagPanel, /preview_telegram_tag_sync/);
  assert.match(tagPanel, /sync_telegram_tags/);
});

test("formatMiddleEllipsisPath preserves trailing result.json filename for long Windows paths", () => {
  const shortPath = "D:\\Exports\\result.json";
  assert.equal(formatMiddleEllipsisPath(shortPath, 48), shortPath);

  const longPath = "E:\\Shiraishi\\Downloads\\AyuGram Desktop\\ChatExport_2026-12-18\\result.json";
  const formatted = formatMiddleEllipsisPath(longPath, 48);
  assert.ok(formatted.length <= 48, `expected <= 48 chars, got ${formatted.length}: ${formatted}`);
  assert.ok(formatted.endsWith("\\result.json"), `expected trailing filename preserved: ${formatted}`);
  assert.ok(formatted.includes("..."), `expected middle ellipsis: ${formatted}`);
});
