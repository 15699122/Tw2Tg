(function (global) {
  if (typeof document === "undefined" && typeof global.XArchiveContentPanel !== "undefined") return;

  const DOCK_POSITION_KEY = "xarchive_dock_position";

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
      const skipComplete = options.skipComplete !== false;
      const excludeReplies = Boolean(options.excludeReplies);
      const isRepost = Boolean(item?.isRepost ?? tweet?.isRepost ?? tweet?.is_repost);
      const isReply = Boolean(item?.isReply ?? tweet?.isReply ?? tweet?.tweet_type === "reply");
      if (excludeReposts && isRepost) return false;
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

  function themeTokens(dark) {
    return dark
      ? {
          bg: "rgba(24, 24, 27, 0.96)",
          surface: "#27272a",
          track: "#27272a",
          segmentActive: "#09090b",
          footerBg: "rgba(39, 39, 42, 0.45)",
          btnBg: "#18181b",
          border: "rgba(255, 255, 255, 0.14)",
          text: "#f3f4f6",
          muted: "#a1a1aa",
          primary: "#fafafa",
          primaryText: "#09090b",
          accent: "#4eb894",
          accentBg: "rgba(78, 184, 148, 0.16)",
          danger: "#ff8580",
          dangerBorder: "rgba(255, 133, 128, 0.48)",
          dangerBg: "rgba(255, 133, 128, 0.14)",
          online: "#4eb894",
          offline: "#ff8580",
          shadow: "0 12px 32px rgba(0, 0, 0, 0.5)",
        }
      : {
          bg: "rgba(255, 255, 255, 0.98)",
          surface: "#f4f4f5",
          track: "#f4f4f5",
          segmentActive: "#ffffff",
          footerBg: "#fafafa",
          btnBg: "#ffffff",
          border: "#e4e4e7",
          text: "#0f1419",
          muted: "#71717a",
          primary: "#09090b",
          primaryText: "#ffffff",
          accent: "#2e6f59",
          accentBg: "rgba(46, 111, 89, 0.12)",
          danger: "#b42318",
          dangerBorder: "rgba(180, 35, 24, 0.36)",
          dangerBg: "rgba(180, 35, 24, 0.08)",
          online: "#16a34a",
          offline: "#dc2626",
          shadow: "0 12px 32px rgba(9, 9, 11, 0.12)",
        };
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

  function mountFloatingPanel(options = {}) {
    if (typeof document === "undefined" || !document.body) return null;
    if (document.getElementById("xarchive-floating-root")) return null;

    const getItems = options.getVisibleItems || (() => []);
    const onPushSelected = options.onPushSelected || (async () => ({ ok: 0, fail: 0, succeededIds: [], failedTweets: [] }));
    const onAccountBatch = options.onAccountBatch || (async () => {});
    const getProfile = options.getProfile || (() => null);
    const getPageContext = options.getPageContext || (() => defaultPageContext(getProfile()));
    const getActiveDiscovery = options.getActiveDiscovery || (() => null);
    const onStopDiscovery = options.onStopDiscovery || (() => {});
    const getDesktopOnline = options.getDesktopOnline || (() => null);
    const isDark = options.isDark || (() => false);
    const storage = options.storage || (typeof chrome !== "undefined" ? chrome.storage?.local : null);
    const scrollStep = options.scrollStep || (() => {
      if (typeof window !== "undefined") {
        window.scrollBy?.(0, Math.round((window.innerHeight || 800) * 0.85));
      }
    });

    const store = createSelectionStore();
    const autoScrollTracker = createAutoScrollTracker({ maxIdleScreens: 3 });
    let mode = "off"; // "off" | "select" | "exclude"
    let panelOpen = false;
    let excludeReposts = true;
    let skipComplete = true;
    let excludeReplies = false;
    let archivedViewMode = "normal"; // "normal" | "dim" | "hide"
    let mediaKind = "all"; // "all" | "media" | "photo" | "video"
    let sincePreset = "all"; // "all" | "7" | "30" | "since_last"
    let limitPreset = 0; // 0 | 20 | 50 | 100
    let autoScrollTimer = null;
    let pushing = false;
    let statusMessage = "";
    let lastClickedId = null;
    let lastFailedTweets = [];
    let accountSummary = null;
    let accountSummaryUser = "";
    let commonTags = [];
    let commonTagsLoaded = false;
    let tagsSectionOpen = false;
    let extraTagsInput = "";

    function parseExtraTags() {
      return [...new Set(
        String(extraTagsInput || "")
          .split(/[\s,，]+/)
          .map((t) => t.trim())
          .filter(Boolean),
      )];
    }

    function formatMonthDay(iso) {
      if (!iso || typeof iso !== "string") return "";
      const d = new Date(iso);
      if (Number.isNaN(d.getTime())) return iso.slice(5, 10);
      const mm = String(d.getMonth() + 1).padStart(2, "0");
      const dd = String(d.getDate()).padStart(2, "0");
      return `${mm}-${dd}`;
    }

    function fetchBridgeMetadata(profile) {
      const runtime = globalThis.chrome?.runtime;
      if (!runtime?.sendMessage) return;
      if (profile?.username && !profile.is_bookmarks && !profile.is_likes && accountSummaryUser !== profile.username) {
        accountSummaryUser = profile.username;
        runtime.sendMessage({ type: "query_account_summary", username: profile.username }, (res) => {
          if (res?.message_type === "account_summary") {
            accountSummary = res;
            render();
          }
        });
      }
      if (!commonTagsLoaded) {
        commonTagsLoaded = true;
        runtime.sendMessage({ type: "list_common_tags", limit: 12 }, (res) => {
          if (res?.message_type === "common_tags" && Array.isArray(res.tags)) {
            commonTags = res.tags;
            render();
          }
        });
      }
    }

    function currentFilterOptions() {
      const days = sincePreset === "7" ? 7 : sincePreset === "30" ? 30 : 0;
      const sinceDate =
        sincePreset === "since_last" && accountSummary?.last_archived_at
          ? String(accountSummary.last_archived_at).slice(0, 10)
          : days > 0
            ? formatSinceDateOffset(days)
            : "";
      return {
        excludeReposts,
        skipComplete,
        excludeReplies,
        mediaKind,
        sinceDate,
        limit: limitPreset,
      };
    }

    function stopAutoScroll(reason = "") {
      if (autoScrollTimer) {
        clearInterval(autoScrollTimer);
        autoScrollTimer = null;
      }
      autoScrollTracker.stop(reason);
      if (reason) statusMessage = reason;
    }

    function startAutoScroll() {
      if (autoScrollTracker.getState().active) return;
      const initialItems = getItems();
      autoScrollTracker.start(initialItems);
      const initialAdded = store.selectAllVisible(initialItems, currentFilterOptions());
      syncItemHighlights();
      const { selected } = store.counts();
      if (limitPreset > 0 && selected >= limitPreset) {
        stopAutoScroll(`已达上限 ${limitPreset}`);
        return;
      }
      statusMessage = `自动滚动收集中… 已选 ${selected} 条（本次 +${initialAdded}）`;
      autoScrollTimer = setInterval(() => {
        const state = autoScrollTracker.getState();
        if (!state.active || state.paused) return;
        scrollStep();
        const items = getItems();
        store.selectAllVisible(items, currentFilterOptions());
        syncItemHighlights();
        const { selected: nextSelected } = store.counts();
        if (sincePreset === "since_last" && accountSummary?.last_archived_at) {
          const cutoffMs = Date.parse(accountSummary.last_archived_at);
          if (!Number.isNaN(cutoffMs)) {
            const reachedCutoff = items.some((item) => {
              const ts = Date.parse(item?.tweet?.created_at || "");
              return !Number.isNaN(ts) && ts <= cutoffMs;
            });
            if (reachedCutoff) {
              stopAutoScroll(`已触达上次归档时间（${formatMonthDay(accountSummary.last_archived_at)}），共选中 ${nextSelected} 条`);
              render();
              return;
            }
          }
        }
        const res = autoScrollTracker.step(items, { selectedCount: nextSelected, limit: limitPreset });
        if (res.stopped) {
          stopAutoScroll(res.reason);
          render();
          return;
        }
        statusMessage = `收集中 ${limitPreset > 0 ? `${nextSelected}/${limitPreset}` : nextSelected} · 已滚 ${res.screens} 屏`;
        render();
      }, 1100);
    }

    const host = document.createElement("div");
    host.id = "xarchive-floating-root";
    host.style.cssText = "position:fixed;right:14px;top:42%;z-index:99999;font-family:-apple-system,BlinkMacSystemFont,'Segoe UI',sans-serif";

    const dockBtn = document.createElement("button");
    dockBtn.type = "button";
    dockBtn.setAttribute("aria-label", "打开 XArchive 批量助手");
    dockBtn.style.cssText = "display:inline-flex;align-items:center;gap:6px;height:36px;padding:0 12px;border-radius:9999px;cursor:grab;font:600 12px/1 -apple-system,BlinkMacSystemFont,'Segoe UI',sans-serif;backdrop-filter:blur(8px);transition:transform .12s ease,background-color .15s ease;user-select:none";

    const panel = document.createElement("section");
    panel.setAttribute("aria-label", "XArchive 批量助手");
    panel.style.cssText = "display:none;position:fixed;right:14px;bottom:72px;width:324px;border-radius:10px;padding:0;overflow:hidden;backdrop-filter:blur(12px);box-sizing:border-box";

    host.append(dockBtn, panel);
    (document.documentElement || document.body).append(host);

    function applyDockPosition(pos) {
      if (!pos || !Number.isFinite(Number(pos.left)) || !Number.isFinite(Number(pos.top))) return;
      const vw = typeof window !== "undefined" ? window.innerWidth || 1280 : 1280;
      const vh = typeof window !== "undefined" ? window.innerHeight || 720 : 720;
      const left = Math.max(8, Math.min(vw - 140, Math.round(Number(pos.left))));
      const top = Math.max(8, Math.min(vh - 44, Math.round(Number(pos.top))));
      host.style.left = `${left}px`;
      host.style.top = `${top}px`;
      host.style.right = "auto";
    }

    if (storage?.get) {
      try {
        storage.get(DOCK_POSITION_KEY, (stored) => {
          if (stored?.[DOCK_POSITION_KEY]) {
            applyDockPosition(stored[DOCK_POSITION_KEY]);
          }
        });
      } catch {
        // Ignore storage read failures.
      }
    }

    let dragState = null;
    let suppressNextDockClick = false;
    const onPointerMove = (event) => {
      if (!dragState) return;
      const dx = event.clientX - dragState.startX;
      const dy = event.clientY - dragState.startY;
      if (!dragState.moved && Math.hypot(dx, dy) > 4) {
        dragState.moved = true;
        dockBtn.style.cursor = "grabbing";
      }
      if (dragState.moved) {
        applyDockPosition({ left: dragState.originLeft + dx, top: dragState.originTop + dy });
      }
    };
    const onPointerUp = () => {
      if (!dragState) return;
      const wasMoved = dragState.moved;
      dragState = null;
      dockBtn.style.cursor = "grab";
      document.removeEventListener("pointermove", onPointerMove);
      document.removeEventListener("pointerup", onPointerUp);
      if (wasMoved) {
        suppressNextDockClick = true;
        const rect = host.getBoundingClientRect?.();
        if (rect && storage?.set) {
          try {
            storage.set({ [DOCK_POSITION_KEY]: { left: Math.round(rect.left), top: Math.round(rect.top) } });
          } catch {
            // Ignore storage write failures.
          }
        }
      }
    };
    dockBtn.addEventListener("pointerdown", (event) => {
      if (event.button !== undefined && event.button !== 0) return;
      const rect = host.getBoundingClientRect?.() || { left: 0, top: 0 };
      dragState = {
        startX: event.clientX || 0,
        startY: event.clientY || 0,
        originLeft: rect.left,
        originTop: rect.top,
        moved: false,
      };
      document.addEventListener("pointermove", onPointerMove);
      document.addEventListener("pointerup", onPointerUp);
    });

    function syncItemHighlights() {
      for (const item of getItems()) {
        const el = item?.element;
        const id = item?.tweet?.tweet_id;
        if (!el?.style || !id) continue;
        const isSelected = store.isSelected(id);
        const isExcluded = store.isExcluded(id);
        const isComplete = item?.state === "complete";

        if (isComplete && archivedViewMode === "hide") {
          el.style.display = "none";
        } else if (el.style.display === "none") {
          el.style.display = "";
        }

        if (el.dataset) {
          if (isSelected) {
            el.dataset.xarchiveSelected = "true";
          } else {
            delete el.dataset.xarchiveSelected;
          }
        }
        const badge = el.querySelector?.("[data-xarchive-media-badge]");
        if (badge?.style) {
          badge.style.opacity = isSelected ? "1" : "0";
        }

        if (isExcluded) {
          el.style.outline = "2px dashed #b42318";
          el.style.outlineOffset = "-2px";
          el.style.opacity = "0.52";
        } else if (isSelected) {
          el.style.outline = "2px solid #2e6f59";
          el.style.outlineOffset = "-2px";
          el.style.opacity = "1";
        } else if (isComplete && archivedViewMode === "dim") {
          el.style.outline = "";
          el.style.outlineOffset = "";
          el.style.opacity = "0.42";
        } else {
          el.style.outline = "";
          el.style.outlineOffset = "";
          el.style.opacity = "";
        }
      }
    }

    async function executePush(tweets, isRetry = false) {
      if (!Array.isArray(tweets) || tweets.length === 0 || pushing) return;
      stopAutoScroll();
      pushing = true;
      statusMessage = isRetry
        ? `正在重试 ${tweets.length} 条失败项…`
        : `正在推送 0/${tweets.length} 到 Desktop…`;
      render();
      try {
        const result = await onPushSelected(tweets, (prog) => {
          statusMessage = `正在推送 ${prog.done}/${prog.total}（成功 ${prog.ok}，失败 ${prog.fail}）…`;
          render();
        });
        const succeededIds = Array.isArray(result?.succeededIds) ? result.succeededIds : null;
        if (succeededIds) {
          store.deselectIds(succeededIds);
        } else if ((result?.fail ?? 0) === 0) {
          store.clearSelection();
        }
        if (Array.isArray(result?.failedTweets)) {
          lastFailedTweets = result.failedTweets;
        } else if (succeededIds) {
          const okSet = new Set(succeededIds.map(String));
          lastFailedTweets = tweets.filter((t) => !okSet.has(String(t.tweet_id)));
        } else if ((result?.fail ?? 0) === 0) {
          lastFailedTweets = [];
        }
        syncItemHighlights();
        statusMessage = result?.fail > 0
          ? `推送完成：成功 ${result?.ok ?? 0}，失败 ${result?.fail ?? 0}`
          : `推送完成：成功 ${result?.ok ?? 0}，失败 0`;
      } catch (err) {
        lastFailedTweets = tweets.slice();
        statusMessage = `推送失败：${err?.message || "请确认 Desktop 已连接"}`;
      } finally {
        pushing = false;
        render();
      }
    }

    let lastRenderKey = "";
    function render(force = false) {
      const dark = Boolean(isDark(host));
      const t = themeTokens(dark);
      const { selected, excluded } = store.counts();
      const mediaTotal = store.estimatedMediaCount();
      const visible = getItems();
      const pageContext = getPageContext() || defaultPageContext(getProfile());
      const discovery = getActiveDiscovery();
      const online = getDesktopOnline();
      const scrollState = autoScrollTracker.getState();
      const renderKey = [
        dark,
        panelOpen,
        mode,
        excludeReposts,
        skipComplete,
        excludeReplies,
        archivedViewMode,
        mediaKind,
        sincePreset,
        limitPreset,
        scrollState.active,
        scrollState.paused,
        scrollState.screens,
        pushing,
        statusMessage,
        visible.length,
        selected,
        excluded,
        mediaTotal,
        lastFailedTweets.length,
        online,
        pageContext.kind,
        pageContext.label,
        accountSummary?.last_archived_at || "",
        commonTags.join(","),
        tagsSectionOpen,
        extraTagsInput,
        discovery?.batchId || "",
        discovery?.sentCount || 0,
        Boolean(discovery?.stoppedByUser),
      ].join("|");
      if (!force && renderKey === lastRenderKey) return;
      lastRenderKey = renderKey;

      const dotColor = online === true ? t.online : online === false ? t.offline : t.muted;
      const onlineTitle = online === true ? "Desktop 已连接" : online === false ? "Desktop 未连接" : "Desktop 状态检测中";

      dockBtn.style.background = t.bg;
      dockBtn.style.color = t.text;
      dockBtn.style.border = `1px solid ${mode === "exclude" ? t.dangerBorder : t.border}`;
      dockBtn.style.boxShadow = t.shadow;
      const dockText = discovery
        ? `XArchive · 发现中 (${discovery.sentCount})`
        : `XArchive · 已选 ${selected}`;
      dockBtn.innerHTML = `<span title="${onlineTitle}" style="display:inline-block;width:7px;height:7px;border-radius:50%;background:${dotColor};flex:none"></span><span>${dockText}</span>`;

      panel.style.display = panelOpen ? "block" : "none";
      panel.style.background = t.bg;
      panel.style.color = t.text;
      panel.style.border = `1px solid ${mode === "exclude" ? t.dangerBorder : t.border}`;
      panel.style.boxShadow = t.shadow;

      const outlineBtnStyle = (active = false, danger = false) =>
        `display:inline-flex;align-items:center;justify-content:center;gap:5px;text-align:center;height:30px;padding:0 10px;border-radius:6px;font:500 12px/1 -apple-system,BlinkMacSystemFont,'Segoe UI',sans-serif;cursor:pointer;border:1px solid ${
          active ? (danger ? t.danger : t.primary) : t.border
        };background:${
          active ? (danger ? t.dangerBg : t.surface) : t.btnBg
        };color:${active ? (danger ? t.danger : t.text) : t.text};box-sizing:border-box`;

      const ghostBtnStyle = () =>
        `display:inline-flex;align-items:center;justify-content:center;gap:5px;text-align:center;height:30px;padding:0 8px;border-radius:6px;font:500 12px/1 -apple-system,BlinkMacSystemFont,'Segoe UI',sans-serif;cursor:pointer;border:1px solid transparent;background:transparent;color:${t.muted};box-sizing:border-box`;

      if (!panelOpen) return;
      panel.innerHTML = "";

      const header = document.createElement("div");
      header.style.cssText = `display:flex;align-items:center;justify-content:space-between;padding:10px 14px;border-bottom:1px solid ${t.border}`;
      const title = document.createElement("div");
      title.innerHTML = `<div style="font-size:13px;font-weight:600;line-height:1.25;color:${t.text}">XArchive 批量助手</div><div style="display:flex;align-items:center;gap:5px;font-size:11px;color:${t.muted};margin-top:2px;line-height:1.2"><span title="${onlineTitle}" style="display:inline-block;width:6px;height:6px;border-radius:50%;background:${dotColor};flex:none"></span><span>${pageContext.label}</span></div>`;

      const headerActions = document.createElement("div");
      headerActions.style.cssText = "display:inline-flex;align-items:center;gap:4px";

      const collapseBtn = document.createElement("button");
      collapseBtn.type = "button";
      collapseBtn.textContent = "—";
      collapseBtn.title = "折叠为悬浮胶囊";
      collapseBtn.setAttribute("aria-label", "折叠面板");
      collapseBtn.style.cssText = `display:inline-flex;align-items:center;justify-content:center;width:26px;height:26px;border-radius:6px;border:none;background:transparent;color:${t.muted};cursor:pointer;font-size:13px;line-height:1`;
      collapseBtn.addEventListener("click", () => {
        panelOpen = false;
        render();
      });

      const closeBtn = document.createElement("button");
      closeBtn.type = "button";
      closeBtn.textContent = "×";
      closeBtn.setAttribute("aria-label", "关闭面板");
      closeBtn.style.cssText = `display:inline-flex;align-items:center;justify-content:center;width:26px;height:26px;border-radius:6px;border:none;background:transparent;color:${t.muted};cursor:pointer;font-size:16px;line-height:1`;
      closeBtn.addEventListener("click", () => {
        panelOpen = false;
        render();
      });

      headerActions.append(collapseBtn, closeBtn);
      header.append(title, headerActions);

      const body = document.createElement("div");
      body.style.cssText = "padding:12px 14px;display:flex;flex-direction:column;gap:8px";

      if (discovery) {
        const stopDiscBtn = document.createElement("button");
        stopDiscBtn.type = "button";
        stopDiscBtn.disabled = discovery.stoppedByUser;
        stopDiscBtn.textContent = discovery.stoppedByUser
          ? "正在停止后台发现…"
          : `停止后台发现 (@${discovery.username} · 已发现 ${discovery.sentCount})`;
        stopDiscBtn.style.cssText = `${outlineBtnStyle(true, true)};width:100%`;
        stopDiscBtn.addEventListener("click", () => {
          onStopDiscovery();
          statusMessage = "已请求停止本次后台发现 (user_stopped)";
          render();
        });
        body.append(stopDiscBtn);
      }

      const modeRow = document.createElement("div");
      modeRow.style.cssText = `display:grid;grid-template-columns:1fr 1fr;gap:3px;padding:3px;border-radius:9999px;background:${t.track};border:1px solid ${mode === "exclude" ? t.dangerBorder : "transparent"}`;
      const segModeStyle = (active, danger = false) =>
        `display:inline-flex;align-items:center;justify-content:center;gap:5px;text-align:center;height:28px;padding:0 10px;border-radius:9999px;border:${
          active && danger ? `1px solid ${t.dangerBorder}` : "1px solid transparent"
        };font:500 12px/1 -apple-system,BlinkMacSystemFont,'Segoe UI',sans-serif;cursor:pointer;background:${
          active ? t.segmentActive : "transparent"
        };color:${active ? (danger ? t.danger : t.text) : t.muted};box-shadow:${
          active ? "0 1px 3px rgba(0,0,0,0.10)" : "none"
        }`;

      const selectModeBtn = document.createElement("button");
      selectModeBtn.type = "button";
      selectModeBtn.textContent = mode === "select" ? "退出手动选择" : "手动选择作品";
      selectModeBtn.style.cssText = segModeStyle(mode === "select", false);
      selectModeBtn.addEventListener("click", () => {
        mode = mode === "select" ? "off" : "select";
        lastClickedId = null;
        statusMessage = mode === "select" ? "点击页面推文/图片多选（支持 Shift 区间连选）" : "";
        render();
      });

      const excludeModeBtn = document.createElement("button");
      excludeModeBtn.type = "button";
      excludeModeBtn.style.cssText = segModeStyle(mode === "exclude", true);
      excludeModeBtn.innerHTML = mode === "exclude"
        ? `<span style="display:inline-block;width:6px;height:6px;border-radius:50%;background:${t.danger};flex:none"></span><span>退出手动排除</span>`
        : "手动排除作品";
      excludeModeBtn.addEventListener("click", () => {
        mode = mode === "exclude" ? "off" : "exclude";
        lastClickedId = null;
        statusMessage = mode === "exclude" ? "点击页面推文/图片标记排除（支持 Shift 区间连选）" : "";
        render();
      });
      modeRow.append(selectModeBtn, excludeModeBtn);

      const filterBox = document.createElement("div");
      filterBox.style.cssText = `padding:8px 10px;border-radius:8px;border:1px solid ${t.border};display:flex;flex-direction:column;gap:6px`;

      const makeSegmentedRow = (labelText, items, currentValue, onSelect) => {
        const row = document.createElement("div");
        row.style.cssText = "display:flex;align-items:center;gap:8px";
        const lbl = document.createElement("span");
        lbl.style.cssText = `width:38px;flex:none;font-size:11px;color:${t.muted}`;
        lbl.textContent = labelText;
        const group = document.createElement("div");
        group.style.cssText = `flex:1;display:grid;grid-template-columns:repeat(${items.length},1fr);gap:2px;padding:2px;border-radius:6px;background:${t.track}`;
        for (const item of items) {
          const b = document.createElement("button");
          b.type = "button";
          b.textContent = item.label;
          const isActive = currentValue === item.value;
          b.style.cssText = `display:inline-flex;align-items:center;justify-content:center;text-align:center;height:24px;padding:0 4px;border-radius:4px;border:none;font:500 11px/1 -apple-system,BlinkMacSystemFont,'Segoe UI',sans-serif;cursor:pointer;background:${
            isActive ? t.segmentActive : "transparent"
          };color:${isActive ? t.text : t.muted};box-shadow:${
            isActive ? "0 1px 2px rgba(0,0,0,0.08)" : "none"
          }`;
          b.addEventListener("click", () => {
            onSelect(item.value);
            syncItemHighlights();
            render();
          });
          group.append(b);
        }
        row.append(lbl, group);
        return row;
      };

      const persistPrefs = () => {
        try {
          if (typeof chrome !== "undefined" && chrome.storage?.local?.set) {
            chrome.storage.local.set({
              xarchive_panel_prefs: {
                mediaKind,
                sincePreset,
                limitPreset,
                excludeReposts,
              },
            });
          }
        } catch {
          // ignore storage failures
        }
      };

      filterBox.append(
        makeSegmentedRow(
          "媒体",
          [
            { label: "全部", value: "all" },
            { label: "仅媒体", value: "media" },
            { label: "图片", value: "photo" },
            { label: "视频", value: "video" },
          ],
          mediaKind,
          (v) => {
            mediaKind = v;
            persistPrefs();
          },
        ),
        makeSegmentedRow(
          "时间",
          [
            { label: "不限", value: "all" },
            { label: "近7天", value: "7" },
            { label: "近30天", value: "30" },
            ...(accountSummary?.last_archived_at
              ? [{ label: `上次至今(${formatMonthDay(accountSummary.last_archived_at)})`, value: "since_last" }]
              : []),
          ],
          sincePreset,
          (v) => {
            sincePreset = v;
          },
        ),
        makeSegmentedRow(
          "上限",
          [
            { label: "不限", value: 0 },
            { label: "20", value: 20 },
            { label: "50", value: 50 },
            { label: "100", value: 100 },
          ],
          limitPreset,
          (v) => {
            limitPreset = v;
          },
        ),
        makeSegmentedRow(
          "已归档",
          [
            { label: "正常", value: "normal" },
            { label: "淡化", value: "dim" },
            { label: "隐藏", value: "hide" },
          ],
          archivedViewMode,
          (v) => {
            archivedViewMode = v;
          },
        ),
      );

      const togglesRow = document.createElement("div");
      togglesRow.style.cssText = "display:flex;flex-wrap:wrap;gap:8px;padding-top:2px";
      const makeCheckbox = (labelText, checked, onToggle) => {
        const btn = document.createElement("button");
        btn.type = "button";
        btn.setAttribute("role", "checkbox");
        btn.setAttribute("aria-checked", String(checked));
        btn.style.cssText = `display:inline-flex;align-items:center;gap:5px;padding:2px 0;border:none;background:transparent;font:400 11px/1.2 -apple-system,BlinkMacSystemFont,'Segoe UI',sans-serif;color:${checked ? t.text : t.muted};cursor:pointer`;
        const box = document.createElement("span");
        box.setAttribute("aria-hidden", "true");
        box.style.cssText = `display:inline-flex;align-items:center;justify-content:center;width:13px;height:13px;border-radius:3px;flex:none;border:1px solid ${
          checked ? t.primary : t.border
        };background:${checked ? t.primary : "transparent"};color:${t.primaryText}`;
        box.innerHTML = checked
          ? '<svg width="9" height="9" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="3.2" stroke-linecap="round" stroke-linejoin="round"><polyline points="20 6 9 17 4 12"/></svg>'
          : "";
        btn.append(box, document.createTextNode(labelText));
        btn.addEventListener("click", () => {
          onToggle();
          render();
        });
        return btn;
      };
      togglesRow.append(
        makeCheckbox("跳过转帖", excludeReposts, () => {
          excludeReposts = !excludeReposts;
        }),
        makeCheckbox("跳过已归档", skipComplete, () => {
          skipComplete = !skipComplete;
        }),
        makeCheckbox("跳过纯回复", excludeReplies, () => {
          excludeReplies = !excludeReplies;
        }),
      );
      filterBox.append(togglesRow);

      const quickRow = document.createElement("div");
      quickRow.style.cssText = "display:grid;grid-template-columns:1fr auto auto;gap:6px";
      const selectAllBtn = document.createElement("button");
      selectAllBtn.type = "button";
      selectAllBtn.textContent = "全选筛选结果";
      selectAllBtn.style.cssText = outlineBtnStyle(false);
      selectAllBtn.addEventListener("click", () => {
        const added = store.selectAllVisible(getItems(), currentFilterOptions());
        statusMessage = `按条件新增选中 ${added} 条当前屏可见项`;
        syncItemHighlights();
        render();
      });

      const invertBtn = document.createElement("button");
      invertBtn.type = "button";
      invertBtn.textContent = "反选";
      invertBtn.style.cssText = outlineBtnStyle(false);
      invertBtn.addEventListener("click", () => {
        const res = store.invertSelection(getItems(), currentFilterOptions());
        statusMessage = `反选完成：+${res.added} / -${res.removed}`;
        syncItemHighlights();
        render();
      });

      const clearBtn = document.createElement("button");
      clearBtn.type = "button";
      clearBtn.textContent = "清空选择";
      clearBtn.style.cssText = ghostBtnStyle();
      clearBtn.addEventListener("click", () => {
        stopAutoScroll();
        store.clearSelection();
        store.clearExcluded();
        lastClickedId = null;
        lastFailedTweets = [];
        statusMessage = "已清空选择与排除标记";
        syncItemHighlights();
        render();
      });
      quickRow.append(selectAllBtn, invertBtn, clearBtn);

      let scrollControl;
      if (scrollState.active) {
        scrollControl = document.createElement("div");
        scrollControl.style.cssText = `padding:8px 10px;border-radius:8px;border:1px solid ${t.border};background:${t.surface};display:flex;flex-direction:column;gap:6px`;
        const topLine = document.createElement("div");
        topLine.style.cssText = "display:flex;align-items:center;justify-content:space-between;gap:6px";
        const progressLabel = document.createElement("span");
        progressLabel.style.cssText = `font-size:11px;font-weight:500;color:${t.text};font-variant-numeric:tabular-nums`;
        const progressTarget = limitPreset > 0 ? `${selected}/${limitPreset}` : `${selected}`;
        progressLabel.textContent = `${scrollState.paused ? "已暂停" : "收集中"} ${progressTarget} · 已滚 ${scrollState.screens} 屏`;

        const ctrlBtns = document.createElement("div");
        ctrlBtns.style.cssText = "display:inline-flex;align-items:center;gap:4px";
        const pauseBtn = document.createElement("button");
        pauseBtn.type = "button";
        pauseBtn.textContent = scrollState.paused ? "继续" : "暂停";
        pauseBtn.style.cssText = `height:22px;padding:0 8px;border-radius:4px;border:1px solid ${t.border};background:${t.btnBg};color:${t.text};font:500 11px/1 -apple-system,BlinkMacSystemFont,'Segoe UI',sans-serif;cursor:pointer`;
        pauseBtn.addEventListener("click", () => {
          if (autoScrollTracker.getState().paused) {
            autoScrollTracker.resume();
          } else {
            autoScrollTracker.pause();
          }
          render();
        });
        const stopBtn = document.createElement("button");
        stopBtn.type = "button";
        stopBtn.textContent = "停止";
        stopBtn.style.cssText = `height:22px;padding:0 8px;border-radius:4px;border:1px solid ${t.dangerBorder};background:${t.dangerBg};color:${t.danger};font:500 11px/1 -apple-system,BlinkMacSystemFont,'Segoe UI',sans-serif;cursor:pointer`;
        stopBtn.addEventListener("click", () => {
          stopAutoScroll("已手动停止");
          render();
        });
        ctrlBtns.append(pauseBtn, stopBtn);
        topLine.append(progressLabel, ctrlBtns);

        const barTrack = document.createElement("div");
        barTrack.style.cssText = `height:4px;border-radius:9999px;background:${t.border};overflow:hidden`;
        const barFill = document.createElement("div");
        const pct = limitPreset > 0 ? Math.min(100, Math.round((selected / limitPreset) * 100)) : Math.min(100, (scrollState.screens * 15) % 100 || 20);
        barFill.style.cssText = `height:100%;width:${pct}%;background:${t.accent};transition:width .25s ease`;
        barTrack.append(barFill);

        scrollControl.append(topLine, barTrack);
      } else {
        scrollControl = document.createElement("button");
        scrollControl.type = "button";
        scrollControl.textContent = "自动滚动并按条件收集";
        scrollControl.style.cssText = `${outlineBtnStyle(false)};width:100%`;
        scrollControl.addEventListener("click", () => {
          startAutoScroll();
          render();
        });
      }

      body.append(modeRow, filterBox, quickRow, scrollControl);

      const footer = document.createElement("div");
      footer.style.cssText = `padding:10px 14px 12px;border-top:1px solid ${t.border};background:${t.footerBg};display:flex;flex-direction:column;gap:8px`;

      const filterOpts = currentFilterOptions();
      const matchingCount = visible.filter((item) => store.matchesFilter(item, filterOpts)).length;
      const stats = document.createElement("div");
      stats.style.cssText = `display:flex;align-items:center;justify-content:space-between;gap:6px;font-size:11px;color:${t.muted};font-variant-numeric:tabular-nums`;
      const numSpan = (val, highlight = false) =>
        `<span style="font-weight:${val > 0 && highlight ? "600" : "500"};color:${val > 0 && highlight ? t.text : t.muted}">${val}</span>`;
      const excludedPart = excluded > 0 ? ` · 排除 ${numSpan(excluded)}` : "";
      stats.innerHTML = `<span>当前屏可见 ${numSpan(visible.length)} · 匹配 ${numSpan(matchingCount, true)}</span><span>已选 ${numSpan(selected, true)} 帖 · 约 ${numSpan(mediaTotal, true)} 媒体${excludedPart}</span>`;

      const pushBtn = document.createElement("button");
      pushBtn.type = "button";
      pushBtn.disabled = pushing || selected === 0;
      pushBtn.textContent = pushing ? "正在推送到 Desktop…" : `推送已选到 Desktop 下载 (${selected})`;
      pushBtn.style.cssText = `display:inline-flex;align-items:center;justify-content:center;text-align:center;width:100%;height:34px;border-radius:6px;border:none;background:${t.primary};color:${t.primaryText};font:600 12px/1 -apple-system,BlinkMacSystemFont,'Segoe UI',sans-serif;cursor:${selected === 0 || pushing ? "not-allowed" : "pointer"};opacity:${selected === 0 || pushing ? "0.45" : "1"}`;
      pushBtn.addEventListener("click", () => {
        const extraTags = parseExtraTags();
        const tweets = store.getSelectedTweets().map((tw) =>
          extraTags.length > 0 ? { ...tw, tags: extraTags } : tw,
        );
        void executePush(tweets, false);
      });

      const tagsToggle = document.createElement("button");
      tagsToggle.type = "button";
      const parsedTagCount = parseExtraTags().length;
      tagsToggle.textContent = tagsSectionOpen
        ? `收起附加标签${parsedTagCount ? ` (${parsedTagCount})` : ""}`
        : `附加标签（可选）${parsedTagCount ? ` · 已选 ${parsedTagCount}` : ""}`;
      tagsToggle.style.cssText = `display:flex;align-items:center;justify-content:space-between;width:100%;padding:4px 0;border:none;background:transparent;color:${t.muted};font:500 11px/1.3 -apple-system,BlinkMacSystemFont,'Segoe UI',sans-serif;cursor:pointer;text-align:left`;
      tagsToggle.addEventListener("click", () => {
        tagsSectionOpen = !tagsSectionOpen;
        render();
      });
      footer.append(stats, tagsToggle);

      if (tagsSectionOpen) {
        const tagsWrap = document.createElement("div");
        tagsWrap.style.cssText = "display:flex;flex-direction:column;gap:6px";
        const tagsInput = document.createElement("input");
        tagsInput.type = "text";
        tagsInput.placeholder = "输入标签，用逗号或空格分隔";
        tagsInput.value = extraTagsInput;
        tagsInput.style.cssText = `width:100%;box-sizing:border-box;padding:5px 8px;border-radius:6px;border:1px solid ${t.border};background:transparent;color:${t.text};font-size:11px`;
        tagsInput.addEventListener("input", (e) => {
          extraTagsInput = e.target.value;
        });
        tagsWrap.append(tagsInput);
        if (commonTags.length > 0) {
          const pills = document.createElement("div");
          pills.style.cssText = "display:flex;flex-wrap:wrap;gap:4px";
          const activeSet = new Set(parseExtraTags());
          for (const tag of commonTags) {
            const pill = document.createElement("button");
            pill.type = "button";
            const isActive = activeSet.has(tag);
            pill.textContent = `#${tag}`;
            pill.style.cssText = `padding:2px 6px;border-radius:9999px;border:1px solid ${isActive ? t.primary : t.border};background:${isActive ? t.primary : "transparent"};color:${isActive ? t.primaryText : t.muted};font-size:10px;cursor:pointer`;
            pill.addEventListener("click", () => {
              const cur = new Set(parseExtraTags());
              if (cur.has(tag)) cur.delete(tag);
              else cur.add(tag);
              extraTagsInput = [...cur].join(", ");
              render();
            });
            pills.append(pill);
          }
          tagsWrap.append(pills);
        }
        footer.append(tagsWrap);
      }

      footer.append(pushBtn);

      if (pageContext.canAccountBatch && pageContext.profile) {
        const profile = pageContext.profile;
        const batchBtn = document.createElement("button");
        batchBtn.type = "button";
        const isBookmarks = Boolean(profile.is_bookmarks || profile.username === "bookmarks");
        const isLikes = Boolean(profile.is_likes || profile.username === "likes");
        batchBtn.textContent = isBookmarks
          ? "发送 书签 (@bookmarks) 批量抓取到 Desktop"
          : isLikes
            ? "发送 喜欢 (@likes) 批量抓取到 Desktop"
            : `发送 @${profile.username} 账号批量抓取到 Desktop`;
        batchBtn.style.cssText = `${outlineBtnStyle(false)};width:100%`;
        batchBtn.addEventListener("click", async () => {
          batchBtn.disabled = true;
          statusMessage = isBookmarks
            ? "正在发送书签批量意图…"
            : isLikes
              ? "正在发送喜欢列表批量意图…"
              : "正在发送账号批量意图…";
          render();
          try {
            await onAccountBatch(profile, currentFilterOptions());
            statusMessage = isBookmarks
              ? "已发送书签批量抓取及当前筛选条件到 Desktop"
              : isLikes
                ? "已发送喜欢列表批量抓取及当前筛选条件到 Desktop"
                : `已发送 @${profile.username} 及当前筛选条件到 Desktop`;
          } catch {
            statusMessage = "发送失败：Desktop 未连接";
          }
          render();
        });
        footer.append(batchBtn);
      }

      if (statusMessage || lastFailedTweets.length > 0) {
        const feedbackRow = document.createElement("div");
        feedbackRow.style.cssText = "display:flex;align-items:center;justify-content:space-between;gap:8px";
        const msg = document.createElement("div");
        msg.style.cssText = `font-size:11px;color:${t.muted};line-height:1.4;flex:1`;
        msg.textContent = statusMessage;
        feedbackRow.append(msg);
        if (lastFailedTweets.length > 0 && !pushing) {
          const retryBtn = document.createElement("button");
          retryBtn.type = "button";
          retryBtn.textContent = `重试失败 (${lastFailedTweets.length})`;
          retryBtn.style.cssText = `flex:none;height:24px;padding:0 8px;border-radius:5px;border:1px solid ${t.dangerBorder};background:${t.dangerBg};color:${t.danger};font:500 11px/1 -apple-system,BlinkMacSystemFont,'Segoe UI',sans-serif;cursor:pointer`;
          retryBtn.addEventListener("click", () => {
            void executePush(lastFailedTweets.slice(), true);
          });
          feedbackRow.append(retryBtn);
        }
        footer.append(feedbackRow);
      }

      panel.append(header, body, footer);
    }

    dockBtn.addEventListener("click", () => {
      if (suppressNextDockClick) {
        suppressNextDockClick = false;
        return;
      }
      panelOpen = !panelOpen;
      if (panelOpen) fetchBridgeMetadata(getProfile());
      render();
    });

    const onDocumentClick = (event) => {
      if (mode === "off") return;
      if (host.contains(event.target)) return;
      if (event.target?.closest?.("button[data-xarchive-archive]")) return;
      const container = event.target?.closest?.("[data-xarchive-archive]");
      if (!container) return;
      const visibleItems = getItems();
      const item = visibleItems.find((entry) => entry.element === container);
      if (!item?.tweet) return;
      event.preventDefault();
      event.stopPropagation();
      if (event.shiftKey && lastClickedId) {
        store.applyRange(visibleItems, lastClickedId, item.tweet.tweet_id, mode);
      } else if (mode === "select") {
        store.toggleSelect(item.tweet);
      } else if (mode === "exclude") {
        store.toggleExclude(item.tweet.tweet_id);
      }
      lastClickedId = item.tweet.tweet_id;
      syncItemHighlights();
      render();
    };

    document.addEventListener("click", onDocumentClick, true);
    render();

    return {
      refresh: () => {
        syncItemHighlights();
        render();
      },
      toggleOpen: () => {
        panelOpen = !panelOpen;
        render(true);
      },
      setPrefs: (prefs = {}) => {
        if (prefs.mediaKind) mediaKind = prefs.mediaKind;
        if (prefs.sincePreset) sincePreset = prefs.sincePreset;
        if (Number.isFinite(Number(prefs.limitPreset))) limitPreset = Number(prefs.limitPreset);
        if (typeof prefs.excludeReposts === "boolean") excludeReposts = prefs.excludeReposts;
        if (typeof prefs.skipComplete === "boolean") skipComplete = prefs.skipComplete;
        if (typeof prefs.excludeReplies === "boolean") excludeReplies = prefs.excludeReplies;
        if (prefs.archivedViewMode) archivedViewMode = prefs.archivedViewMode;
        syncItemHighlights();
        render(true);
      },
      triggerSelectAll: () => {
        panelOpen = true;
        const added = store.selectAllVisible(getItems(), currentFilterOptions());
        statusMessage = `按条件新增选中 ${added} 条当前屏可见项`;
        syncItemHighlights();
        render(true);
      },
      toggleAutoScroll: () => {
        panelOpen = true;
        if (autoScrollTracker.getState().active) {
          stopAutoScroll("已手动停止");
        } else {
          startAutoScroll();
        }
        render(true);
      },
      destroy: () => {
        stopAutoScroll();
        document.removeEventListener("click", onDocumentClick, true);
        document.removeEventListener("pointermove", onPointerMove);
        document.removeEventListener("pointerup", onPointerUp);
        host.remove();
      },
      store,
      autoScrollTracker,
    };
  }

  global.XArchiveContentPanel = {
    createSelectionStore,
    createAutoScrollTracker,
    formatSinceDateOffset,
    themeTokens,
    mountFloatingPanel,
  };
})(globalThis);
