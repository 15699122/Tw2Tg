// @ts-check
(function (global) {
  if (typeof document === "undefined" && typeof global.XArchiveContentPanelState !== "undefined") return;

  function createSelectionStore() {
    const selected = new Map();
    const excluded = new Set();

    function select(tweet) {
      if (!tweet?.tweet_id || excluded.has(tweet.tweet_id)) return false;
      selected.set(tweet.tweet_id, tweet);
      return true;
    }

    function toggleSelect(tweet) {
      if (!tweet?.tweet_id) return false;
      if (selected.has(tweet.tweet_id)) {
        selected.delete(tweet.tweet_id);
        return false;
      }
      excluded.delete(tweet.tweet_id);
      selected.set(tweet.tweet_id, tweet);
      return true;
    }

    function toggleExclude(tweetId) {
      if (!tweetId) return false;
      if (excluded.has(tweetId)) {
        excluded.delete(tweetId);
        return false;
      }
      selected.delete(tweetId);
      excluded.add(tweetId);
      return true;
    }

    function matchesFilter(item, options = {}) {
      const tweet = item?.tweet || item;
      if (!tweet?.tweet_id) return false;
      if (excluded.has(tweet.tweet_id)) return false;
      const excludeReposts = options.excludeReposts !== false;
      const excludeQuotes = Boolean(options.excludeQuotes);
      const skipComplete = options.skipComplete !== false;
      const excludeReplies = Boolean(options.excludeReplies);
      const isRepost = Boolean(item?.isRepost ?? tweet?.isRepost ?? tweet?.is_repost);
      const isQuote = Boolean(item?.isQuote ?? tweet?.isQuote ?? (tweet?.tweet_type === "quote" || tweet?.quoted_tweet));
      const isReply = Boolean(item?.isReply ?? tweet?.isReply ?? tweet?.tweet_type === "reply");
      if (excludeReposts && isRepost) return false;
      if (excludeQuotes && isQuote) return false;
      if (skipComplete && item?.state === "complete") return false;
      if (excludeReplies && isReply) return false;
      const mediaKind = options.mediaKind || "all";
      if (mediaKind !== "all") {
        const itemKind = item?.mediaKind || tweet?.mediaKind || tweet?.media_kind || "text";
        if (mediaKind === "media") {
          if (itemKind !== "photo" && itemKind !== "video") return false;
        } else if (itemKind !== mediaKind) {
          return false;
        }
      }
      const sinceDate = typeof options.sinceDate === "string" ? options.sinceDate.trim() : "";
      if (sinceDate && typeof tweet.created_at === "string" && tweet.created_at.length >= 10) {
        if (tweet.created_at.slice(0, 10) < sinceDate) return false;
      }
      return true;
    }

    function selectAllVisible(tweets, options = {}) {
      const limit = Number(options.limit) || 0;
      let added = 0;
      for (const item of tweets || []) {
        if (limit > 0 && selected.size >= limit) break;
        const tweet = item?.tweet || item;
        if (!matchesFilter(item, options)) continue;
        if (!selected.has(tweet.tweet_id)) {
          selected.set(tweet.tweet_id, tweet);
          added += 1;
        }
      }
      return added;
    }

    function applyRange(items, fromId, toId, mode = "select") {
      if (!fromId || !toId || !Array.isArray(items) || items.length === 0) return 0;
      const fromIdx = items.findIndex((entry) => (entry?.tweet || entry)?.tweet_id === fromId);
      const toIdx = items.findIndex((entry) => (entry?.tweet || entry)?.tweet_id === toId);
      if (fromIdx === -1 || toIdx === -1) return 0;
      const start = Math.min(fromIdx, toIdx);
      const end = Math.max(fromIdx, toIdx);
      let count = 0;
      for (let i = start; i <= end; i += 1) {
        const tweet = items[i]?.tweet || items[i];
        const id = tweet?.tweet_id;
        if (!id) continue;
        if (mode === "exclude") {
          selected.delete(id);
          excluded.add(id);
          count += 1;
        } else {
          excluded.delete(id);
          selected.set(id, tweet);
          count += 1;
        }
      }
      return count;
    }

    function invertSelection(items, options = {}) {
      let added = 0;
      let removed = 0;
      for (const item of items || []) {
        const tweet = item?.tweet || item;
        const id = tweet?.tweet_id;
        if (!id) continue;
        if (selected.has(id)) {
          selected.delete(id);
          removed += 1;
        } else if (matchesFilter(item, options)) {
          selected.set(id, tweet);
          added += 1;
        }
      }
      return { added, removed };
    }

    function estimatedMediaCount() {
      let total = 0;
      for (const tweet of selected.values()) {
        const explicit = Number(tweet?.media_count);
        if (Number.isFinite(explicit) && explicit > 0) {
          total += explicit;
        } else if (
          tweet?.has_media ||
          tweet?.media_kind === "photo" ||
          tweet?.media_kind === "video" ||
          tweet?.mediaKind === "photo" ||
          tweet?.mediaKind === "video"
        ) {
          total += 1;
        }
      }
      return total;
    }

    function deselectIds(ids) {
      for (const id of ids || []) {
        selected.delete(String(id));
      }
    }

    function clearSelection() {
      selected.clear();
    }

    function clearExcluded() {
      excluded.clear();
    }

    return {
      select,
      toggleSelect,
      toggleExclude,
      matchesFilter,
      selectAllVisible,
      applyRange,
      invertSelection,
      estimatedMediaCount,
      deselectIds,
      clearSelection,
      clearExcluded,
      getSelectedTweets: () => [...selected.values()],
      isSelected: (id) => selected.has(id),
      isExcluded: (id) => excluded.has(id),
      counts: () => ({ selected: selected.size, excluded: excluded.size }),
    };
  }

  function createAutoScrollTracker(options = {}) {
    const maxIdleScreens = Number(options.maxIdleScreens) > 0 ? Number(options.maxIdleScreens) : 3;
    const seenIds = new Set();
    let active = false;
    let paused = false;
    let screens = 0;
    let idleTicks = 0;
    let stopReason = "";

    function collectIds(items) {
      let newCount = 0;
      for (const item of items || []) {
        const id = (item?.tweet || item)?.tweet_id;
        if (id && !seenIds.has(id)) {
          seenIds.add(id);
          newCount += 1;
        }
      }
      return newCount;
    }

    function start(initialItems = []) {
      seenIds.clear();
      collectIds(initialItems);
      active = true;
      paused = false;
      screens = 0;
      idleTicks = 0;
      stopReason = "";
    }

    function step(items = [], { selectedCount = 0, limit = 0 } = {}) {
      if (!active) {
        return { stopped: true, paused: false, reason: stopReason, newIds: 0, screens, idleTicks };
      }
      if (paused) {
        return { stopped: false, paused: true, reason: "", newIds: 0, screens, idleTicks };
      }
      screens += 1;
      const newIds = collectIds(items);
      if (limit > 0 && selectedCount >= limit) {
        active = false;
        paused = false;
        stopReason = `已达上限 ${limit}`;
        return { stopped: true, paused: false, reason: stopReason, newIds, screens, idleTicks };
      }
      if (newIds === 0) {
        idleTicks += 1;
      } else {
        idleTicks = 0;
      }
      if (idleTicks >= maxIdleScreens) {
        active = false;
        paused = false;
        stopReason = `连续 ${maxIdleScreens} 屏无新推文`;
        return { stopped: true, paused: false, reason: stopReason, newIds, screens, idleTicks };
      }
      return { stopped: false, paused: false, reason: "", newIds, screens, idleTicks };
    }

    function pause() {
      if (active) paused = true;
    }

    function resume() {
      if (active) paused = false;
    }

    function stop(reason = "已手动停止") {
      active = false;
      paused = false;
      idleTicks = 0;
      if (reason) stopReason = reason;
    }

    return {
      start,
      step,
      pause,
      resume,
      stop,
      getState: () => ({ active, paused, screens, idleTicks, stopReason, seenCount: seenIds.size }),
    };
  }

  function formatSinceDateOffset(days) {
    if (!Number.isFinite(days) || days <= 0) return "";
    const now = new Date();
    now.setUTCDate(now.getUTCDate() - days);
    return now.toISOString().slice(0, 10);
  }

  function formatMonthDay(iso) {
    if (!iso || typeof iso !== "string") return "";
    const d = new Date(iso);
    if (Number.isNaN(d.getTime())) return iso.slice(5, 10);
    const mm = String(d.getMonth() + 1).padStart(2, "0");
    const dd = String(d.getDate()).padStart(2, "0");
    return `${mm}-${dd}`;
  }

  function parseExtraTags(rawInput) {
    return [...new Set(
      String(rawInput || "")
        .split(/[\s,，]+/)
        .map((t) => t.trim())
        .filter(Boolean),
    )];
  }

  function defaultPageContext(profile) {
    if (!profile) {
      return { kind: "timeline", label: "当前页面流", canAccountBatch: false, profile: null };
    }
    if (profile.is_bookmarks || profile.username === "bookmarks") {
      return { kind: "bookmarks", label: "书签 (@bookmarks) · 当前页直接抓取", canAccountBatch: true, profile };
    }
    if (profile.is_likes || profile.username === "likes") {
      return { kind: "likes", label: "喜欢 (@likes) · 当前页直接抓取", canAccountBatch: true, profile };
    }
    return { kind: "profile", label: `@${profile.username} · 当前页直接抓取`, canAccountBatch: true, profile };
  }

  global.XArchiveContentPanelState = {
    createSelectionStore,
    createAutoScrollTracker,
    formatSinceDateOffset,
    formatMonthDay,
    parseExtraTags,
    defaultPageContext,
  };
})(globalThis);
