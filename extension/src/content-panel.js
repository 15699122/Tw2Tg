// @ts-check
(function (global) {
  if (typeof document === "undefined" && typeof global.XArchiveContentPanel !== "undefined") return;

  const {
    createSelectionStore,
    createAutoScrollTracker,
    formatSinceDateOffset,
    formatMonthDay,
    parseExtraTags,
    defaultPageContext,
  } = global.XArchiveContentPanelState || {};
  const {
    themeTokens,
    syncItemHighlights: applyItemHighlights,
    renderPanelContent,
  } = global.XArchiveContentPanelView || {};

  const DOCK_POSITION_KEY = "xarchive_dock_position";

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
    let excludeQuotes = false;
    let skipComplete = true;
    let excludeReplies = false;
    let archivedViewMode = "normal"; // "normal" | "dim" | "hide"
    let mediaKind = "all"; // "all" | "media" | "photo" | "video"
    let sincePreset = "all"; // "all" | "7" | "30" | "since_last"
    let limitPreset = 0; // 0 | 20 | 50 | 100
    /** @type {ReturnType<typeof setInterval> | null} */
    let autoScrollTimer = null;
    let pushing = false;
    let statusMessage = "";
    /** @type {string | null} */
    let lastClickedId = null;
    /** @type {Array<{ tweet_id: string }>} */
    let lastFailedTweets = [];
    /** @type {{ last_archived_at?: string } | null} */
    let accountSummary = null;
    let accountSummaryUser = "";
    /** @type {string[]} */
    let commonTags = [];
    let commonTagsLoaded = false;
    let tagsSectionOpen = false;
    let extraTagsInput = "";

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
        excludeQuotes,
        skipComplete,
        excludeReplies,
        mediaKind,
        sinceDate,
        limit: limitPreset,
      };
    }

    function persistPrefs() {
      try {
        if (typeof chrome !== "undefined" && chrome.storage?.local?.set) {
          chrome.storage.local.set({
            xarchive_panel_prefs: {
              mediaKind,
              sincePreset,
              limitPreset,
              excludeReposts,
              excludeQuotes,
            },
          });
        }
      } catch {
        // ignore storage failures
      }
    }

    function syncItemHighlights() {
      applyItemHighlights({ items: getItems(), store, archivedViewMode });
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

    /** @type {{ startX: number, startY: number, originLeft: number, originTop: number, moved: boolean } | null} */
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
        const errMessage = err instanceof Error ? err.message : "";
        statusMessage = `推送失败：${errMessage || "请确认 Desktop 已连接"}`;
      } finally {
        pushing = false;
        render();
      }
    }

    const viewCallbacks = {
      onClosePanel: () => {
        panelOpen = false;
        render();
      },
      onStopDiscoveryClick: () => {
        onStopDiscovery();
        statusMessage = "已请求停止本次后台发现 (user_stopped)";
        render();
      },
      onToggleSelectMode: () => {
        mode = mode === "select" ? "off" : "select";
        lastClickedId = null;
        statusMessage = mode === "select" ? "点击页面推文/图片多选（支持 Shift 区间连选）" : "";
        render();
      },
      onToggleExcludeMode: () => {
        mode = mode === "exclude" ? "off" : "exclude";
        lastClickedId = null;
        statusMessage = mode === "exclude" ? "点击页面推文/图片标记排除（支持 Shift 区间连选）" : "";
        render();
      },
      onSelectMediaKind: (value) => {
        mediaKind = value;
        persistPrefs();
        syncItemHighlights();
        render();
      },
      onSelectSincePreset: (value) => {
        sincePreset = value;
        syncItemHighlights();
        render();
      },
      onSelectLimitPreset: (value) => {
        limitPreset = value;
        syncItemHighlights();
        render();
      },
      onSelectArchivedViewMode: (value) => {
        archivedViewMode = value;
        syncItemHighlights();
        render();
      },
      onToggleExcludeReposts: () => {
        excludeReposts = !excludeReposts;
        persistPrefs();
        render();
      },
      onToggleExcludeQuotes: () => {
        excludeQuotes = !excludeQuotes;
        persistPrefs();
        render();
      },
      onToggleSkipComplete: () => {
        skipComplete = !skipComplete;
        render();
      },
      onToggleExcludeReplies: () => {
        excludeReplies = !excludeReplies;
        render();
      },
      onSelectAll: () => {
        const added = store.selectAllVisible(getItems(), currentFilterOptions());
        statusMessage = `按条件新增选中 ${added} 条当前屏可见项`;
        syncItemHighlights();
        render();
      },
      onInvertSelection: () => {
        const res = store.invertSelection(getItems(), currentFilterOptions());
        statusMessage = `反选完成：+${res.added} / -${res.removed}`;
        syncItemHighlights();
        render();
      },
      onClearSelection: () => {
        stopAutoScroll();
        store.clearSelection();
        store.clearExcluded();
        lastClickedId = null;
        lastFailedTweets = [];
        statusMessage = "已清空选择与排除标记";
        syncItemHighlights();
        render();
      },
      onTogglePauseScroll: () => {
        if (autoScrollTracker.getState().paused) {
          autoScrollTracker.resume();
        } else {
          autoScrollTracker.pause();
        }
        render();
      },
      onStopScroll: () => {
        stopAutoScroll("已手动停止");
        render();
      },
      onStartScroll: () => {
        startAutoScroll();
        render();
      },
      onPushClick: () => {
        const extraTags = parseExtraTags(extraTagsInput);
        const tweets = store.getSelectedTweets().map((tw) =>
          extraTags.length > 0 ? { ...tw, tags: extraTags } : tw,
        );
        void executePush(tweets, false);
      },
      onToggleTagsSection: () => {
        tagsSectionOpen = !tagsSectionOpen;
        render();
      },
      onTagsInputChange: (value) => {
        extraTagsInput = value;
      },
      onToggleTagPill: (tag) => {
        const cur = new Set(parseExtraTags(extraTagsInput));
        if (cur.has(tag)) cur.delete(tag);
        else cur.add(tag);
        extraTagsInput = [...cur].join(", ");
        render();
      },
      onAccountBatchClick: async (profile, batchBtn) => {
        const isBookmarks = Boolean(profile.is_bookmarks || profile.username === "bookmarks");
        const isLikes = Boolean(profile.is_likes || profile.username === "likes");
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
      },
      onRetryFailed: () => {
        void executePush(lastFailedTweets.slice(), true);
      },
    };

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
        excludeQuotes,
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

      const filterOpts = currentFilterOptions();
      const matchingCount = visible.filter((item) => store.matchesFilter(item, filterOpts)).length;
      renderPanelContent({
        dockBtn,
        panel,
        t,
        state: {
          panelOpen,
          mode,
          excludeReposts,
          excludeQuotes,
          skipComplete,
          excludeReplies,
          archivedViewMode,
          mediaKind,
          sincePreset,
          limitPreset,
          scrollState,
          pushing,
          statusMessage,
          visibleCount: visible.length,
          matchingCount,
          selected,
          excluded,
          mediaTotal,
          lastFailedCount: lastFailedTweets.length,
          online,
          pageContext,
          accountSummary,
          commonTags,
          tagsSectionOpen,
          extraTagsInput,
          parsedTags: parseExtraTags(extraTagsInput),
          discovery,
          formatMonthDay,
        },
        callbacks: viewCallbacks,
      });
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
        if (typeof prefs.excludeQuotes === "boolean") excludeQuotes = prefs.excludeQuotes;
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
