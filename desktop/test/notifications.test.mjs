import test from "node:test";
import assert from "node:assert/strict";
import {
  DEFAULT_NOTIFICATION_SETTINGS,
  createCompletionNotifier,
  shouldSendDesktopToast,
} from "../src/lib/notifications.js";

test("shouldSendDesktopToast respects desktop_toast_enabled and suppress_when_focused", () => {
  assert.equal(shouldSendDesktopToast({ ...DEFAULT_NOTIFICATION_SETTINGS, desktop_toast_enabled: false }, false), false);
  assert.equal(shouldSendDesktopToast({ ...DEFAULT_NOTIFICATION_SETTINGS, suppress_when_focused: true }, true), false);
  assert.equal(shouldSendDesktopToast({ ...DEFAULT_NOTIFICATION_SETTINGS, suppress_when_focused: true }, false), true);
  assert.equal(shouldSendDesktopToast({ ...DEFAULT_NOTIFICATION_SETTINGS, suppress_when_focused: false }, true), true);
});

test("createCompletionNotifier debounces newly completed jobs and ignores initial snapshot", async () => {
  const flushed = [];
  const notifier = createCompletionNotifier({
    debounceMs: 20,
    onFlush: (count) => flushed.push(count),
  });

  // Initial snapshot should not notify
  assert.equal(notifier.observeJobs([{ job_id: "j1", state: "COMPLETE" }, { job_id: "j2", state: "RUNNING" }]), 0);
  // Two new completions within debounce window should merge
  assert.equal(notifier.observeJobs([{ job_id: "j1", state: "COMPLETE" }, { job_id: "j2", state: "COMPLETE" }]), 1);
  assert.equal(notifier.observeJobs([{ job_id: "j3", state: "COMPLETE" }]), 1);

  await new Promise((resolve) => setTimeout(resolve, 40));
  assert.deepEqual(flushed, [2]);
  notifier.dispose();
});

test("createCompletionNotifier fires attention alerts for AUTH_REQUIRED, FAILED, batch completion, and 429 queue pause", () => {
  const attentions = [];
  const batchCompletions = [];
  const notifier = createCompletionNotifier({
    debounceMs: 50,
    onBatchComplete: (batch) => batchCompletions.push(batch.batch_id),
    onAttention: (event) => attentions.push(event),
  });

  // Seed initial snapshots
  notifier.observeJobs([{ job_id: "j1", state: "RUNNING" }, { job_id: "j2", state: "RUNNING" }]);
  notifier.observeBatches([{ batch_id: "b1", username: "alice", state: "RUNNING" }]);
  assert.equal(notifier.observeQueuePause({ paused: false }), false);

  // Trigger transitions
  notifier.observeJobs([{ job_id: "j1", state: "AUTH_REQUIRED" }, { job_id: "j2", state: "FAILED" }]);
  notifier.observeBatches([{ batch_id: "b1", username: "alice", state: "COMPLETE" }]);
  assert.equal(notifier.observeQueuePause({ paused: true, reason: "HTTP 429 rate limited" }), true);
  // Repeated paused poll should not re-trigger
  assert.equal(notifier.observeQueuePause({ paused: true, reason: "HTTP 429 rate limited" }), false);

  assert.deepEqual(batchCompletions, ["b1"]);
  assert.equal(attentions.length, 3);
  assert.equal(attentions[0].kind, "auth");
  assert.equal(attentions[1].kind, "error");
  assert.equal(attentions[2].kind, "rate_limit");
  assert.match(attentions[2].body, /429/);
  notifier.dispose();
});
