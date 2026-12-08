import test from "node:test";
import assert from "node:assert/strict";
import "../src/content-panel.js";

const { createSelectionStore, themeTokens } = globalThis.XArchiveContentPanel;

test("createSelectionStore handles manual select, exclude, and selectAllVisible filtering", () => {
  const store = createSelectionStore();
  const item1 = { tweet: { tweet_id: "101", isRepost: false }, state: "idle" };
  const item2 = { tweet: { tweet_id: "102", isRepost: true }, state: "idle" };
  const item3 = { tweet: { tweet_id: "103", isRepost: false }, state: "complete" };
  const item4 = { tweet: { tweet_id: "104", isRepost: false }, state: "idle" };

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

test("themeTokens returns distinct high-contrast palettes for light and dark themes", () => {
  const light = themeTokens(false);
  const dark = themeTokens(true);
  assert.notEqual(light.bg, dark.bg);
  assert.equal(light.text, "#0f1419");
  assert.equal(dark.text, "#f3f4f6");
});
