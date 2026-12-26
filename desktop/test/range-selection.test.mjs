import assert from "node:assert/strict";
import test from "node:test";
import { readFileSync } from "node:fs";
import { applyRangeSelection } from "../src/lib/range-selection.ts";

test("applyRangeSelection toggles single item and sets anchor without Shift", () => {
  const ordered = ["a", "b", "c", "d", "e"];
  const first = applyRangeSelection({
    orderedIds: ordered,
    selectedIds: new Set(),
    anchorId: null,
    targetId: "b",
    shiftKey: false,
  });
  assert.deepEqual([...first.selectedIds], ["b"]);
  assert.equal(first.nextAnchorId, "b");

  const second = applyRangeSelection({
    orderedIds: ordered,
    selectedIds: first.selectedIds,
    anchorId: first.nextAnchorId,
    targetId: "b",
    shiftKey: false,
  });
  assert.deepEqual([...second.selectedIds], []);
  assert.equal(second.nextAnchorId, "b");
});

test("applyRangeSelection selects forward and reverse ranges with Shift", () => {
  const ordered = ["a", "b", "c", "d", "e"];
  const start = applyRangeSelection({
    orderedIds: ordered,
    selectedIds: new Set(),
    anchorId: null,
    targetId: "b",
    shiftKey: false,
  });

  const forward = applyRangeSelection({
    orderedIds: ordered,
    selectedIds: start.selectedIds,
    anchorId: start.nextAnchorId,
    targetId: "e",
    shiftKey: true,
  });
  assert.deepEqual([...forward.selectedIds], ["b", "c", "d", "e"]);
  assert.equal(forward.nextAnchorId, "b");

  const reverseStart = applyRangeSelection({
    orderedIds: ordered,
    selectedIds: new Set(),
    anchorId: null,
    targetId: "d",
    shiftKey: false,
  });
  const reverse = applyRangeSelection({
    orderedIds: ordered,
    selectedIds: reverseStart.selectedIds,
    anchorId: reverseStart.nextAnchorId,
    targetId: "a",
    shiftKey: true,
  });
  assert.deepEqual([...reverse.selectedIds].sort(), ["a", "b", "c", "d"]);
});

test("applyRangeSelection deselects range when Shift-clicking an already selected item", () => {
  const ordered = [10, 20, 30, 40, 50];
  const res = applyRangeSelection({
    orderedIds: ordered,
    selectedIds: new Set([10, 20, 30, 40, 50]),
    anchorId: 20,
    targetId: 40,
    shiftKey: true,
  });
  assert.deepEqual([...res.selectedIds], [10, 50]);
});

test("applyRangeSelection falls back to single toggle when anchor is outside visible list", () => {
  const res = applyRangeSelection({
    orderedIds: ["x", "y", "z"],
    selectedIds: new Set(["old"]),
    anchorId: "old",
    targetId: "y",
    shiftKey: true,
  });
  assert.deepEqual([...res.selectedIds], ["old", "y"]);
  assert.equal(res.nextAnchorId, "y");
});

test("multi-select UI views wire applyRangeSelection and masonry CSS is present", () => {
  const librarySrc = readFileSync(new URL("../src/pages/library-page.tsx", import.meta.url), "utf8");
  const reconcileSrc = readFileSync(new URL("../src/components/reconcile-issues-panel.tsx", import.meta.url), "utf8");
  const previewSrc = readFileSync(new URL("../src/pages/preview-accept-page.tsx", import.meta.url), "utf8");
  const styleSrc = readFileSync(new URL("../src/style.css", import.meta.url), "utf8");

  assert.match(librarySrc, /applyRangeSelection/);
  assert.match(reconcileSrc, /applyRangeSelection/);
  assert.match(previewSrc, /applyRangeSelection/);
  assert.match(styleSrc, /\.library-grid\s*\{[^}]*column-width:/);
  assert.match(styleSrc, /\.settings-panel\s*\{\s*scroll-margin-top:\s*68px;/);
});
