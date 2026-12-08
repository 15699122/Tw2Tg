import test from "node:test";
import assert from "node:assert/strict";
import "../src/content-panel.js";

const { createSelectionStore, formatSinceDateOffset, themeTokens } = globalThis.XArchiveContentPanel;

test("createSelectionStore handles manual select, exclude, and selectAllVisible filtering", () => {
  const store = createSelectionStore();
  const item1 = { tweet: { tweet_id: "101", isRepost: false }, state: "idle", isRepost: false, mediaKind: "photo" };
  const item2 = { tweet: { tweet_id: "102", isRepost: true }, state: "idle", isRepost: true, mediaKind: "photo" };
  const item3 = { tweet: { tweet_id: "103", isRepost: false }, state: "complete", isRepost: false, mediaKind: "photo" };
  const item4 = { tweet: { tweet_id: "104", isRepost: false }, state: "idle", isRepost: false, mediaKind: "video" };

  assert.equal(store.toggleExclude("104"), true);
  assert.equal(store.isExcluded("104"), true);
  assert.equal(store.select(item4.tweet), false);

  const added = store.selectAllVisible([item1, item2, item3, item4], {
    excludeReposts: true,
    skipComplete: true,
  });
  assert.equal(added, 1);
  assert.deepEqual(store.counts(), { selected: 1, excluded: 1 });
  assert.equal(store.isSelected("101"), true);

  assert.equal(store.toggleSelect(item1.tweet), false);
  assert.deepEqual(store.counts(), { selected: 0, excluded: 1 });

  store.clearExcluded();
  assert.deepEqual(store.counts(), { selected: 0, excluded: 0 });
});

test("createSelectionStore filters by mediaKind, sinceDate, limit, and supports partial deselectIds", () => {
  const store = createSelectionStore();
  const recent = new Date().toISOString();
  const items = [
    { tweet: { tweet_id: "201", created_at: "2020-01-01T00:00:00.000Z" }, state: "idle", mediaKind: "photo" },
    { tweet: { tweet_id: "202", created_at: recent }, state: "idle", mediaKind: "video" },
    { tweet: { tweet_id: "203", created_at: recent }, state: "idle", mediaKind: "photo" },
    { tweet: { tweet_id: "204", created_at: recent }, state: "idle", mediaKind: "photo" },
  ];

  const added = store.selectAllVisible(items, {
    mediaKind: "photo",
    sinceDate: formatSinceDateOffset(7),
    limit: 1,
  });
  assert.equal(added, 1);
  assert.equal(store.isSelected("203"), true);
  assert.equal(store.isSelected("204"), false);

  store.select(items[1].tweet);
  assert.equal(store.counts().selected, 2);
  store.deselectIds(["203"]);
  assert.equal(store.isSelected("203"), false);
  assert.equal(store.isSelected("202"), true);
});

test("themeTokens returns distinct high-contrast palettes for light and dark themes", () => {
  const light = themeTokens(false);
  const dark = themeTokens(true);
  assert.notEqual(light.bg, dark.bg);
  assert.equal(light.text, "#0f1419");
  assert.equal(dark.text, "#f3f4f6");
});
