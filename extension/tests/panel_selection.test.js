import test from "node:test";
import assert from "node:assert/strict";
import "../src/dom-extractor.js";
import "../src/content-panel-state.js";
import "../src/content-panel-view.js";
import "../src/content-panel.js";

const {
  createSelectionStore,
  createAutoScrollTracker,
  formatSinceDateOffset,
  themeTokens,
  mountFloatingPanel,
} = globalThis.XArchiveContentPanel;
const { extractPageContext } = globalThis.XArchiveDomExtractor;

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

test("createAutoScrollTracker handles virtual scroll constant DOM length and stops after 3 idle screens or limit", () => {
  const tracker = createAutoScrollTracker({ maxIdleScreens: 3 });
  const makeBatch = (start, count) =>
    Array.from({ length: count }, (_, idx) => ({ tweet: { tweet_id: String(start + idx) } }));

  // Screen 0: 10 visible items
  tracker.start(makeBatch(1, 10));
  assert.equal(tracker.getState().seenCount, 10);

  // Screen 1: virtual scroll keeps DOM length at 10, but 5 new IDs appear -> must NOT stop
  let res = tracker.step(makeBatch(6, 10), { selectedCount: 15, limit: 20 });
  assert.equal(res.stopped, false);
  assert.equal(res.newIds, 5);
  assert.equal(res.screens, 1);
  assert.equal(res.idleTicks, 0);

  // Pause and resume
  tracker.pause();
  res = tracker.step(makeBatch(6, 10), { selectedCount: 15, limit: 20 });
  assert.equal(res.paused, true);
  assert.equal(res.screens, 1);
  tracker.resume();

  // Screen 2: 5 more new IDs, reaches limit 20 -> stops with explicit limit reason
  res = tracker.step(makeBatch(11, 10), { selectedCount: 20, limit: 20 });
  assert.equal(res.stopped, true);
  assert.equal(res.reason, "已达上限 20");

  // Fresh run: 3 consecutive screens with 0 new IDs -> stops with explicit idle reason
  tracker.start(makeBatch(100, 10));
  assert.equal(tracker.step(makeBatch(100, 10), { selectedCount: 10, limit: 0 }).stopped, false);
  assert.equal(tracker.step(makeBatch(100, 10), { selectedCount: 10, limit: 0 }).stopped, false);
  res = tracker.step(makeBatch(100, 10), { selectedCount: 10, limit: 0 });
  assert.equal(res.stopped, true);
  assert.equal(res.reason, "连续 3 屏无新推文");
});

test("createSelectionStore supports Shift range selection, invertSelection, 3 independent filters, and media count estimate", () => {
  const store = createSelectionStore();
  const items = [
    { tweet: { tweet_id: "1", media_count: 2, has_media: true }, state: "idle", isRepost: false, isReply: false, mediaKind: "photo" },
    { tweet: { tweet_id: "2", media_count: 4, has_media: true }, state: "idle", isRepost: true, isReply: false, mediaKind: "photo" },
    { tweet: { tweet_id: "3", media_count: 1, has_media: true }, state: "complete", isRepost: false, isReply: false, mediaKind: "photo" },
    { tweet: { tweet_id: "4", media_count: 3, has_media: true, tweet_type: "reply" }, state: "idle", isRepost: false, isReply: true, mediaKind: "photo" },
    { tweet: { tweet_id: "5", media_count: 1, has_media: true }, state: "idle", isRepost: false, isReply: false, mediaKind: "video" },
  ];

  // 3 independent filters: excludeReposts, skipComplete, excludeReplies
  assert.equal(store.matchesFilter(items[1], { excludeReposts: true, skipComplete: false, excludeReplies: false }), false);
  assert.equal(store.matchesFilter(items[1], { excludeReposts: false, skipComplete: false, excludeReplies: false }), true);
  assert.equal(store.matchesFilter(items[2], { excludeReposts: false, skipComplete: true, excludeReplies: false }), false);
  assert.equal(store.matchesFilter(items[2], { excludeReposts: false, skipComplete: false, excludeReplies: false }), true);
  assert.equal(store.matchesFilter(items[3], { excludeReposts: false, skipComplete: false, excludeReplies: true }), false);
  assert.equal(store.matchesFilter(items[3], { excludeReposts: false, skipComplete: false, excludeReplies: false }), true);

  // Shift range select (1..3)
  assert.equal(store.applyRange(items, "1", "3", "select"), 3);
  assert.equal(store.counts().selected, 3);
  assert.equal(store.estimatedMediaCount(), 7); // 2 + 4 + 1

  // Shift range exclude (reverse order 5..4)
  assert.equal(store.applyRange(items, "5", "4", "exclude"), 2);
  assert.equal(store.counts().excluded, 2);
  assert.equal(store.isExcluded("4"), true);
  assert.equal(store.isExcluded("5"), true);

  // Invert selection (clear excluded first, keep 1 selected)
  store.clearExcluded();
  store.clearSelection();
  store.select(items[0].tweet);
  const inv = store.invertSelection(items, { excludeReposts: true, skipComplete: true, excludeReplies: true });
  assert.deepEqual(inv, { added: 1, removed: 1 }); // item 1 removed, item 5 added
  assert.equal(store.isSelected("1"), false);
  assert.equal(store.isSelected("5"), true);
  assert.equal(store.estimatedMediaCount(), 1);
});

test("extractPageContext supports /search and /i/lists/ without account batch button", () => {
  const searchCtx = extractPageContext("https://x.com/search?q=illustration&src=typed_query");
  assert.equal(searchCtx.kind, "search");
  assert.equal(searchCtx.canAccountBatch, false);
  assert.equal(searchCtx.profile, null);

  const listCtx = extractPageContext("https://x.com/i/lists/1234567890");
  assert.equal(listCtx.kind, "list");
  assert.equal(listCtx.listId, "1234567890");
  assert.equal(listCtx.canAccountBatch, false);
  assert.equal(listCtx.profile, null);

  const profileCtx = extractPageContext("https://x.com/alice/media");
  assert.equal(profileCtx.kind, "profile");
  assert.equal(profileCtx.canAccountBatch, true);
  assert.equal(profileCtx.profile.username, "alice");
});

test("mountFloatingPanel retries only failed items on retry button click", async () => {
  const listeners = new Map();
  function makeEl(tag) {
    const el = {
      tagName: tag.toUpperCase(),
      id: "",
      style: {},
      dataset: {},
      children: [],
      attributes: new Map(),
      _text: "",
      _html: "",
      setAttribute(k, v) { this.attributes.set(k, String(v)); },
      getAttribute(k) { return this.attributes.get(k) ?? null; },
      append(...nodes) {
        for (const n of nodes) this.children.push(n);
      },
      addEventListener(type, fn) {
        if (!this._ev) this._ev = new Map();
        const arr = this._ev.get(type) || [];
        arr.push(fn);
        this._ev.set(type, arr);
      },
      click() {
        for (const fn of this._ev?.get("click") || []) fn({ preventDefault() {}, stopPropagation() {} });
      },
      contains() { return false; },
      remove() {},
      getBoundingClientRect() { return { left: 100, top: 100 }; },
      get textContent() { return this._text; },
      set textContent(v) { this._text = String(v); },
      get innerHTML() { return this._html; },
      set innerHTML(v) { this._html = String(v); if (v === "") this.children = []; },
    };
    return el;
  }

  function findButtons(node, out = []) {
    if (!node || typeof node !== "object") return out;
    if (node.tagName === "BUTTON") out.push(node);
    for (const c of node.children || []) findButtons(c, out);
    return out;
  }

  const body = makeEl("body");
  const prevDoc = globalThis.document;
  globalThis.document = {
    body,
    documentElement: body,
    getElementById: () => null,
    createElement: makeEl,
    createTextNode: (t) => ({ textContent: t }),
    addEventListener(type, fn) { listeners.set(type, fn); },
    removeEventListener(type) { listeners.delete(type); },
  };

  try {
    const pushCalls = [];
    const items = [
      { element: makeEl("article"), tweet: { tweet_id: "901", media_count: 1 }, state: "idle", mediaKind: "photo" },
      { element: makeEl("article"), tweet: { tweet_id: "902", media_count: 2 }, state: "idle", mediaKind: "photo" },
    ];
    const panelApi = mountFloatingPanel({
      getVisibleItems: () => items,
      getPageContext: () => ({ kind: "search", label: "搜索结果 · 当前页直接抓取", canAccountBatch: false, profile: null }),
      getDesktopOnline: () => true,
      onPushSelected: async (tweets) => {
        pushCalls.push(tweets.map((t) => t.tweet_id));
        if (pushCalls.length === 1) {
          return { ok: 1, fail: 1, succeededIds: ["901"], failedTweets: [tweets[1]] };
        }
        return { ok: 1, fail: 0, succeededIds: ["902"], failedTweets: [] };
      },
    });

    panelApi.toggleOpen();
    panelApi.store.selectAllVisible(items);
    panelApi.refresh();

    const buttons1 = findButtons(body);
    // Search page must NOT render account batch button
    assert.equal(buttons1.some((b) => b.textContent.includes("账号批量抓取")), false);

    const pushBtn = buttons1.find((b) => b.textContent.includes("推送已选到 Desktop"));
    assert.ok(pushBtn);
    pushBtn.click();
    await new Promise((r) => setTimeout(r, 10));

    assert.deepEqual(pushCalls, [["901", "902"]]);
    const buttons2 = findButtons(body);
    const retryBtn = buttons2.find((b) => b.textContent === "重试失败 (1)");
    assert.ok(retryBtn);
    retryBtn.click();
    await new Promise((r) => setTimeout(r, 10));

    assert.deepEqual(pushCalls, [["901", "902"], ["902"]]);
    panelApi.destroy();
  } finally {
    globalThis.document = prevDoc;
  }
});

test("createSelectionStore mediaKind='media' keeps photo and video while excluding text", () => {
  const store = createSelectionStore();
  const items = [
    { tweet: { tweet_id: "301" }, state: "idle", mediaKind: "photo" },
    { tweet: { tweet_id: "302" }, state: "idle", mediaKind: "video" },
    { tweet: { tweet_id: "303" }, state: "idle", mediaKind: "text" },
    { tweet: { tweet_id: "304" }, state: "idle" },
  ];
  assert.equal(store.selectAllVisible(items, { mediaKind: "media" }), 2);
  assert.equal(store.counts().selected, 2);
  assert.equal(store.isSelected("301"), true);
  assert.equal(store.isSelected("302"), true);
  assert.equal(store.isSelected("303"), false);
  assert.equal(store.isSelected("304"), false);

  store.clearSelection();
  assert.equal(store.selectAllVisible(items, { mediaKind: "all" }), 4);
  assert.equal(store.counts().selected, 4);
});

test("mountFloatingPanel exposes '仅媒体', syncs prefs to storage, and forwards mediaKind='media' to onAccountBatch", async () => {
  const listeners = new Map();
  function makeEl(tag) {
    return {
      tagName: tag.toUpperCase(),
      id: "",
      style: {},
      dataset: {},
      children: [],
      attributes: new Map(),
      _text: "",
      _html: "",
      setAttribute(k, v) { this.attributes.set(k, String(v)); },
      getAttribute(k) { return this.attributes.get(k) ?? null; },
      append(...nodes) { for (const n of nodes) this.children.push(n); },
      addEventListener(type, fn) {
        if (!this._ev) this._ev = new Map();
        const arr = this._ev.get(type) || [];
        arr.push(fn);
        this._ev.set(type, arr);
      },
      click() {
        for (const fn of this._ev?.get("click") || []) fn({ preventDefault() {}, stopPropagation() {} });
      },
      contains() { return false; },
      remove() {},
      getBoundingClientRect() { return { left: 100, top: 100 }; },
      get textContent() { return this._text; },
      set textContent(v) { this._text = String(v); },
      get innerHTML() { return this._html; },
      set innerHTML(v) { this._html = String(v); if (v === "") this.children = []; },
    };
  }
  function findButtons(node, out = []) {
    if (!node || typeof node !== "object") return out;
    if (node.tagName === "BUTTON") out.push(node);
    for (const c of node.children || []) findButtons(c, out);
    return out;
  }

  const body = makeEl("body");
  const prevDoc = globalThis.document;
  const prevChrome = globalThis.chrome;
  const savedPrefs = [];
  const batchCalls = [];
  globalThis.document = {
    body,
    documentElement: body,
    getElementById: () => null,
    createElement: makeEl,
    createTextNode: (t) => ({ textContent: t }),
    addEventListener(type, fn) { listeners.set(type, fn); },
    removeEventListener(type) { listeners.delete(type); },
  };
  globalThis.chrome = {
    storage: {
      local: {
        set(obj) { savedPrefs.push(obj); },
      },
    },
  };

  try {
    const items = [
      { element: makeEl("article"), tweet: { tweet_id: "401", media_count: 1 }, state: "idle", mediaKind: "photo" },
      { element: makeEl("article"), tweet: { tweet_id: "402", media_count: 1 }, state: "idle", mediaKind: "video" },
      { element: makeEl("article"), tweet: { tweet_id: "403", media_count: 0 }, state: "idle", mediaKind: "text" },
    ];
    const panelApi = mountFloatingPanel({
      getVisibleItems: () => items,
      getProfile: () => ({ username: "alice", profile_url: "https://x.com/alice" }),
      getPageContext: () => ({
        kind: "profile",
        label: "@alice · 当前页直接抓取",
        canAccountBatch: true,
        profile: { username: "alice", profile_url: "https://x.com/alice" },
      }),
      getDesktopOnline: () => true,
      onAccountBatch: async (profile, filterOpts) => {
        batchCalls.push({ profile, filterOpts });
      },
    });

    panelApi.toggleOpen();
    const mediaOnlyBtn = findButtons(body).find((b) => b.textContent === "仅媒体");
    assert.ok(mediaOnlyBtn, "floating panel should render '仅媒体' segment");
    mediaOnlyBtn.click();

    assert.equal(savedPrefs.at(-1)?.xarchive_panel_prefs?.mediaKind, "media");
    panelApi.triggerSelectAll();
    assert.equal(panelApi.store.counts().selected, 2);
    assert.equal(panelApi.store.isSelected("401"), true);
    assert.equal(panelApi.store.isSelected("402"), true);
    assert.equal(panelApi.store.isSelected("403"), false);

    const batchBtn = findButtons(body).find((b) => b.textContent.includes("账号批量抓取"));
    assert.ok(batchBtn);
    batchBtn.click();
    await new Promise((r) => setTimeout(r, 10));
    assert.equal(batchCalls.length, 1);
    assert.equal(batchCalls[0].filterOpts.mediaKind, "media");
    panelApi.destroy();
  } finally {
    globalThis.document = prevDoc;
    globalThis.chrome = prevChrome;
  }
});

test("createSelectionStore excludeQuotes filters quote tweets independently of reposts", () => {
  const store = createSelectionStore();
  const items = [
    { tweet: { tweet_id: "501", tweet_type: "post" }, state: "idle", isRepost: false, isQuote: false, mediaKind: "photo" },
    { tweet: { tweet_id: "502", tweet_type: "quote" }, state: "idle", isRepost: false, isQuote: true, mediaKind: "photo" },
    { tweet: { tweet_id: "503", tweet_type: "retweet" }, state: "idle", isRepost: true, isQuote: false, mediaKind: "photo" },
  ];

  // excludeReposts alone keeps quote tweets, skips reposts.
  assert.equal(store.selectAllVisible(items, { excludeReposts: true, excludeQuotes: false }), 2);
  assert.equal(store.isSelected("501"), true);
  assert.equal(store.isSelected("502"), true);
  assert.equal(store.isSelected("503"), false);

  // excludeQuotes filters quote tweets out.
  store.clearSelection();
  assert.equal(store.selectAllVisible(items, { excludeReposts: true, excludeQuotes: true }), 1);
  assert.equal(store.isSelected("501"), true);
  assert.equal(store.isSelected("502"), false);
  assert.equal(store.isSelected("503"), false);
});

test("dom-extractor distinguishes pinned posts from reposts and ignores media inside quote cards", () => {
  const domExt = globalThis.XArchiveDomExtractor;
  assert.ok(domExt);

  const pinnedArticle = {
    querySelector(sel) {
      if (sel === '[data-testid="socialContext"]') return { textContent: "置顶" };
      return null;
    },
  };
  const repostArticle = {
    querySelector(sel) {
      if (sel === '[data-testid="socialContext"]') return { textContent: "Alice 已转帖" };
      return null;
    },
  };
  assert.equal(domExt.isRepostArticle(pinnedArticle), false);
  assert.equal(domExt.isRepostArticle(repostArticle), true);

  const outerArticle = { tagName: "ARTICLE", parentElement: null };
  const quoteCard = {
    tagName: "DIV",
    parentElement: outerArticle,
    getAttribute(name) {
      return name === "role" ? "link" : null;
    },
    querySelector(sel) {
      return sel.includes("User-Name") ? { tagName: "DIV" } : null;
    },
  };
  const quotedPhoto = { tagName: "DIV", parentElement: quoteCard };
  const outerPhoto = { tagName: "DIV", parentElement: outerArticle };
  assert.equal(domExt.isInsideQuoteCard(quotedPhoto, outerArticle), true);
  assert.equal(domExt.isInsideQuoteCard(outerPhoto, outerArticle), false);
});
