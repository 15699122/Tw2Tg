(function () {
  if (typeof document === "undefined" || typeof MutationObserver === "undefined" || !globalThis.XArchiveContent) return;

  const {
    applyArchiveStatus,
    createStatusPoller,
    createStatusQueryBatches,
    evaluateDiscoveryStop,
    extractAccountProfile,
    extractPageContext,
    extractDomTimelineCandidates,
    parseGraphqlTimelineEntries,
    setAccountBatchButtonState,
    setArchiveButtonState,
  } = globalThis.XArchiveContent;
  const inFlightStatusIds = new Set();
  const discoveredById = new Map();
  let activeDiscovery = null;

  function toProtocolCandidate(entry) {
    const candidate = {
      tweet_id: entry.tweet_id,
      url: entry.url,
      created_at: entry.created_at || undefined,
      tweet_type: entry.tweet_type || "post",
      is_repost: Boolean(entry.is_repost),
      has_media: Boolean(entry.has_media),
      media_count: Number(entry.media_count) || 0,
      user_id: entry.user_id || undefined,
      username: entry.username || undefined,
    };
    if (entry.display_name) candidate.display_name = entry.display_name;
    if (typeof entry.text === "string") candidate.text = entry.text;
    if (entry.reply_to) candidate.reply_to = entry.reply_to;
    if (entry.quoted_tweet) candidate.quoted_tweet = entry.quoted_tweet;
    if (entry.media_kind) candidate.media_kind = entry.media_kind;
    if (Array.isArray(entry.media_urls) && entry.media_urls.length > 0) {
      candidate.media_urls = entry.media_urls;
    }
    return candidate;
  }

  const pendingNextPageWaiters = new Map();

  function requestDirectNextPage(timeoutMs = 15000) {
    if (typeof window === "undefined" || typeof window.postMessage !== "function") {
      return Promise.resolve({ ok: false, fallbackToScroll: true, reason: "no_window" });
    }
    const requestId = `next-${Date.now()}-${Math.random().toString(36).slice(2, 8)}`;
    return new Promise((resolve) => {
      const timer = setTimeout(() => {
        pendingNextPageWaiters.delete(requestId);
        resolve({ ok: false, fallbackToScroll: true, reason: "timeout" });
      }, timeoutMs);
      pendingNextPageWaiters.set(requestId, (result) => {
        clearTimeout(timer);
        pendingNextPageWaiters.delete(requestId);
        resolve(result);
      });
      window.postMessage(
        { source: "xarchive-content", type: "xarchive-fetch-next-page", requestId },
        window.location.origin,
      );
    });
  }

  if (typeof window !== "undefined" && typeof window.addEventListener === "function") {
    window.addEventListener("message", (event) => {
      if (event.source !== window || event.origin !== window.location.origin) return;
      if (event.data?.source !== "xarchive-page-interceptor") return;
      if (event.data?.type === "graphql_next_page_result" && event.data?.requestId) {
        const waiter = pendingNextPageWaiters.get(event.data.requestId);
        if (waiter) waiter(event.data);
        return;
      }
      if (event.data?.type !== "graphql_timeline") return;
      const entries = parseGraphqlTimelineEntries(event.data.payload);
      for (const entry of entries) {
        if (!discoveredById.has(entry.tweet_id)) {
          discoveredById.set(entry.tweet_id, entry);
        }
      }
      if (activeDiscovery) {
        activeDiscovery.onNewEntries(entries);
      }
    });
    window.postMessage(
      { source: "xarchive-content", type: "xarchive-flush-graphql-buffer" },
      window.location.origin,
    );
  }

  async function runInterceptedDiscovery(command) {
    const batchId = String(command.batch_id || "");
    const targetUser = String(command.username || "").trim().replace(/^@/, "").toLowerCase();
    const sentIds = new Set();
    let stoppedReason = null;

    const flushPending = async (hasMore) => {
      const pending = [];
      for (const [tweetId, entry] of discoveredById.entries()) {
        if (sentIds.has(tweetId)) continue;
        if (entry.username && targetUser && entry.username.toLowerCase() !== targetUser && !entry.is_repost) {
          continue;
        }
        sentIds.add(tweetId);
        pending.push(toProtocolCandidate(entry));
      }
      for (let i = 0; i < pending.length; i += 50) {
        const chunk = pending.slice(i, i + 50);
        const chunkMore = hasMore || i + 50 < pending.length;
        await sendRuntimeMessage({
          type: "account_batch_discovery_chunk",
          request_id: `chunk-${batchId}-${Date.now()}-${i}`,
          batch_id: batchId,
          candidates: chunk,
          has_more: chunkMore,
        });
      }
      return pending.length;
    };

    activeDiscovery = {
      batchId,
      username: targetUser,
      stoppedByUser: false,
      getSentCount: () => sentIds.size,
      onNewEntries: (entries) => {
        const stop = evaluateDiscoveryStop({
          entries,
          since: command.since || null,
          limit: command.limit ?? null,
          collectedCount: sentIds.size,
        });
        if (stop && !stoppedReason) {
          stoppedReason = stop;
        }
      },
    };
    floatingPanel?.refresh?.();

    const collectDomFallbackIfNeeded = () => {
      if (typeof extractDomTimelineCandidates !== "function") return 0;
      const domEntries = extractDomTimelineCandidates(document, targetUser);
      let added = 0;
      for (const entry of domEntries) {
        if (!discoveredById.has(entry.tweet_id)) {
          discoveredById.set(entry.tweet_id, entry);
          added += 1;
        }
      }
      return added;
    };

    try {
      if (discoveredById.size === 0) {
        collectDomFallbackIfNeeded();
      }
      await flushPending(true);
      const initialStop = evaluateDiscoveryStop({
        entries: [...discoveredById.values()],
        since: command.since || null,
        limit: command.limit ?? null,
        collectedCount: sentIds.size,
      });
      if (initialStop) {
        stoppedReason = initialStop;
      }

      // Phase 1: Direct GraphQL cursor pagination (no DOM scroll required).
      // Falls back to Phase 2 DOM scroll if cursor is unavailable, rate-limited,
      // or rejected by X (e.g. x-client-transaction-id / 403 / 429).
      let directFinishedCleanly = false;
      const MAX_DIRECT_CURSOR_PAGES = 100;
      for (let page = 0; !stoppedReason && page < MAX_DIRECT_CURSOR_PAGES; page += 1) {
        if (activeDiscovery?.stoppedByUser) {
          stoppedReason = "user_stopped";
          directFinishedCleanly = true;
          break;
        }
        const result = await requestDirectNextPage();
        if (!result?.ok) {
          break;
        }
        await flushPending(true);
        floatingPanel?.refresh?.();
        if (activeDiscovery?.stoppedByUser) {
          stoppedReason = "user_stopped";
          directFinishedCleanly = true;
          break;
        }
        const stop = evaluateDiscoveryStop({
          entries: [...discoveredById.values()],
          since: command.since || null,
          limit: command.limit ?? null,
          collectedCount: sentIds.size,
        });
        if (stop) {
          stoppedReason = stop;
          directFinishedCleanly = true;
          break;
        }
        if (!result.hasNextCursor) {
          directFinishedCleanly = true;
          break;
        }
      }

      // Phase 2: DOM auto-scroll fallback when direct cursor pagination did not
      // complete the timeline cleanly.
      let idleScrolls = 0;
      while (!stoppedReason && !directFinishedCleanly && idleScrolls < 5) {
        if (activeDiscovery?.stoppedByUser) {
          stoppedReason = "user_stopped";
          break;
        }
        const beforeCount = discoveredById.size;
        const articles = document.querySelectorAll?.('article[data-testid="tweet"], article');
        const lastArticle = articles && articles.length > 0 ? articles[articles.length - 1] : null;
        if (idleScrolls > 0) {
          window.scrollBy?.(0, -180);
          await new Promise((resolve) => setTimeout(resolve, 150));
        }
        if (typeof lastArticle?.scrollIntoView === "function") {
          lastArticle.scrollIntoView({ behavior: "auto", block: "center" });
        }
        window.scrollBy?.(0, Math.max(700, window.innerHeight || 800));
        window.scrollTo?.(0, document.documentElement?.scrollHeight || document.body?.scrollHeight || 0);
        const baseDelay = idleScrolls > 0 ? 2200 : 1400;
        const jitterMs = baseDelay + Math.floor(Math.random() * 1200);
        await new Promise((resolve) => setTimeout(resolve, jitterMs));
        if (discoveredById.size === beforeCount) {
          collectDomFallbackIfNeeded();
        }
        const newlySent = await flushPending(true);
        const stop = evaluateDiscoveryStop({
          entries: [...discoveredById.values()],
          since: command.since || null,
          limit: command.limit ?? null,
          collectedCount: sentIds.size,
        });
        if (stop) {
          stoppedReason = stop;
          break;
        }
        if (discoveredById.size === beforeCount && newlySent === 0) {
          idleScrolls += 1;
        } else {
          idleScrolls = 0;
        }
      }
      await flushPending(false);
      if (sentIds.size === 0 && discoveredById.size === 0 && typeof extractDomTimelineCandidates === "function") {
        const domEntries = extractDomTimelineCandidates(document, targetUser);
        for (const entry of domEntries) {
          if (!discoveredById.has(entry.tweet_id)) {
            discoveredById.set(entry.tweet_id, entry);
          }
        }
        await flushPending(false);
      }
      if (sentIds.size === 0 && discoveredById.size === 0) {
        await sendRuntimeMessage({
          type: "account_batch_discovery_failed",
          request_id: `failed-${batchId}-${Date.now()}`,
          batch_id: batchId,
          error_code: "EXTENSION_NO_DATA",
          error_message: "no timeline GraphQL or DOM entries captured on active X tab; falling back to sidecar",
        });
        return;
      }
      await sendRuntimeMessage({
        type: "account_batch_discovery_complete",
        request_id: `complete-${batchId}-${Date.now()}`,
        batch_id: batchId,
        total_discovered: sentIds.size,
        stopped_reason: stoppedReason || "completed",
      });
    } catch (error) {
      await sendRuntimeMessage({
        type: "account_batch_discovery_failed",
        request_id: `failed-${batchId}-${Date.now()}`,
        batch_id: batchId,
        error_code: "EXTENSION_DISCOVERY_FAILED",
        error_message: String(error?.message || error || "extension discovery failed").slice(0, 500),
      }).catch(() => {});
    } finally {
      activeDiscovery = null;
      floatingPanel?.refresh?.();
    }
  }

  if (typeof chrome !== "undefined" && chrome.runtime?.onMessage?.addListener) {
    chrome.runtime.onMessage.addListener((message, _sender, sendResponse) => {
      if (message?.type === "toggle_floating_panel") {
        floatingPanel?.toggleOpen?.();
        sendResponse?.({ ok: true });
        return false;
      }
      if (message?.type === "select_all_filtered") {
        floatingPanel?.triggerSelectAll?.();
        sendResponse?.({ ok: true });
        return false;
      }
      if (message?.type === "toggle_auto_scroll") {
        floatingPanel?.toggleAutoScroll?.();
        sendResponse?.({ ok: true });
        return false;
      }
      if (message?.type === "update_panel_prefs" && message.prefs) {
        floatingPanel?.setPrefs?.(message.prefs);
        sendResponse?.({ ok: true });
        return false;
      }
      if (message?.type === "stop_account_batch_discovery") {
        if (activeDiscovery && (!message.batch_id || activeDiscovery.batchId === message.batch_id)) {
          activeDiscovery.stoppedByUser = true;
          floatingPanel?.refresh?.();
        }
        sendResponse?.({ ok: true });
        return false;
      }
      if (message?.type !== "start_account_batch_discovery") return false;
      const currentProfile = extractAccountProfile(window.location);
      const targetUser = String(message.username || "").trim().replace(/^@/, "").toLowerCase();
      if (!currentProfile || currentProfile.username.toLowerCase() !== targetUser) {
        sendResponse({ ok: false, error_code: "EXTENSION_NO_TAB" });
        return false;
      }
      sendResponse({ ok: true });
      void runInterceptedDiscovery(message);
      return false;
    });
  }

  function buttonForArticle(article) {
    return article?.querySelector?.("button[data-xarchive-archive]") || null;
  }

  function sendRuntimeMessage(message) {
    return new Promise((resolve, reject) => {
      if (typeof chrome === "undefined" || !chrome.runtime?.sendMessage) {
        reject(Object.assign(new Error("Native Messaging is unavailable"), { code: "NATIVE_HOST_UNAVAILABLE", retryable: true }));
        return;
      }
      chrome.runtime.sendMessage(message, (response) => {
        const runtimeError = chrome.runtime.lastError;
        if (runtimeError) {
          reject(Object.assign(new Error(runtimeError.message), { code: "NATIVE_HOST_ERROR", retryable: true }));
          return;
        }
        if (response?.message_type === "error") {
          reject(Object.assign(new Error(response.error_message || "Native Host error"), {
            code: response.error_code || "NATIVE_HOST_ERROR",
            retryable: response.retryable !== false,
          }));
          return;
        }
        resolve(response);
      });
    });
  }

  function updateArticleButton(article, status) {
    const button = buttonForArticle(article);
    if (!button) return null;
    return applyArchiveStatus(button, status);
  }

  const poller = createStatusPoller({
    isDocumentHidden: () => Boolean(document.hidden),
    queryStatuses: (articles) => queryStatuses(articles, { showChecking: false }),
  });

  function queryStatuses(articles, options = {}) {
    const showChecking = options.showChecking !== false;
    const articleById = new Map();
    for (const article of articles || []) {
      const tweetId = article?.getAttribute?.("data-xarchive-archive");
      const button = buttonForArticle(article);
      if (!tweetId || !button || inFlightStatusIds.has(tweetId)) continue;
      articleById.set(tweetId, article);
      if (showChecking) setArchiveButtonState(button, "checking");
    }
    const requests = createStatusQueryBatches([...articleById.keys()]).map((batch) => {
      batch.forEach((tweetId) => inFlightStatusIds.add(tweetId));
      return sendRuntimeMessage({
        type: "query_status",
        request_id: `status-${Date.now()}-${batch[0]}`,
        tweet_ids: batch,
      })
        .then((response) => {
          for (const status of response?.statuses || []) {
            const tweetId = String(status.tweet_id);
            const article = articleById.get(tweetId);
            if (!article) continue;
            const nextState = updateArticleButton(article, status);
            if (nextState) poller.track(tweetId, article, nextState);
          }
        })
        .catch(() => {
          poller.stop();
          for (const tweetId of batch) {
            const article = articleById.get(tweetId);
            const button = buttonForArticle(article);
            if (button) setArchiveButtonState(button, "disconnected");
          }
        })
        .finally(() => batch.forEach((tweetId) => inFlightStatusIds.delete(tweetId)));
    });
    return Promise.all(requests);
  }

  document.addEventListener?.("visibilitychange", () => poller.onVisibilityChange());

  let floatingPanel = null;
  let desktopOnline = null;

  function isStatusOnline(status) {
    if (!status || typeof status !== "object") return false;
    if (status.channel === "websocket") {
      return Boolean(status.websocket?.authenticated || status.websocket?.state === "authenticated");
    }
    if (status.channel === "native") {
      return status.native?.state === "connected";
    }
    return false;
  }

  function pollDesktopStatus() {
    if (document.hidden) return;
    sendRuntimeMessage({ type: "get_extension_status", observe_only: true })
      .then((status) => {
        desktopOnline = isStatusOnline(status);
        floatingPanel?.refresh?.();
      })
      .catch(() => {
        desktopOnline = false;
        floatingPanel?.refresh?.();
      });
  }

  globalThis.XArchiveContent.startContentScript({
    onArchive: (tweet, button) => {
      setArchiveButtonState(button, "submitting");
      const requestId = `archive-${tweet.tweet_id}-${Date.now()}`;
      sendRuntimeMessage({ type: "archive_request", request_id: requestId, tweet })
        .then((response) => {
          const nextState = applyArchiveStatus(button, response);
          const article = button?.closest?.("article") || button?.closest?.(`[data-xarchive-archive="${tweet.tweet_id}"]`) || document.querySelector?.(`[data-xarchive-archive="${tweet.tweet_id}"]`);
          if (article) poller.track(tweet.tweet_id, article, nextState);
        })
        .catch(() => {
          poller.stop();
          setArchiveButtonState(button, "disconnected");
        });
    },
    onAccountBatch: (profile, button) => {
      setAccountBatchButtonState(button, "submitting");
      const requestId = `batch-${profile.username}-${Date.now()}`;
      sendRuntimeMessage({
        type: "account_batch_request",
        request_id: requestId,
        username: profile.username,
        profile_url: profile.profile_url,
      })
        .then(() => {
          setAccountBatchButtonState(button, "accepted");
        })
        .catch(() => {
          setAccountBatchButtonState(button, "disconnected");
        });
    },
    onArticles: (articles) => {
      queryStatuses(articles, { showChecking: true });
      floatingPanel?.refresh?.();
    },
  });

  floatingPanel = globalThis.XArchiveContentPanel?.mountFloatingPanel?.({
    getVisibleItems: () => {
      const nodes = [...(document.querySelectorAll?.("[data-xarchive-archive]") || [])];
      const items = [];
      for (const node of nodes) {
        if (node.tagName === "BUTTON" || !node.__xarchiveTweet) continue;
        const btn = buttonForArticle(node);
        const domExt = globalThis.XArchiveDomExtractor;
        const isRepost = domExt?.isRepostArticle
          ? domExt.isRepostArticle(node)
          : Boolean(node.querySelector?.('[data-testid="socialContext"]'));
        const isQuote = domExt?.isQuoteArticle
          ? domExt.isQuoteArticle(node, node.__xarchiveTweet)
          : Boolean(node.__xarchiveTweet?.tweet_type === "quote" || node.__xarchiveTweet?.quoted_tweet);
        const isReply = Boolean(node.__xarchiveTweet?.tweet_type === "reply" || node.__xarchiveTweet?.reply_to);
        const ownMediaNodes = (selector) => {
          const all = [...(node.querySelectorAll?.(selector) || [])];
          return domExt?.isInsideQuoteCard ? all.filter((el) => !domExt.isInsideQuoteCard(el, node)) : all;
        };
        const hasVideo = ownMediaNodes('video, [data-testid="videoPlayer"], [data-testid="playButton"]').length > 0;
        const photoNodes = ownMediaNodes('[data-testid="tweetPhoto"], img[src*="pbs.twimg.com/media/"], img[src*="pbs.twimg.com/ext_tw_video_thumb/"]');
        const hasPhoto = photoNodes.length > 0;
        const mediaKind = hasVideo ? "video" : hasPhoto ? "photo" : "text";
        const mediaCount = hasVideo || hasPhoto ? (hasVideo ? 1 : photoNodes.length) : 0;
        const tweet = {
          ...node.__xarchiveTweet,
          has_media: hasVideo || hasPhoto,
          media_kind: mediaKind,
          media_count: mediaCount,
        };
        items.push({
          element: node,
          tweet,
          state: btn?.dataset?.xarchiveState || "idle",
          isRepost,
          isQuote,
          isReply,
          mediaKind,
          mediaCount,
        });
      }
      return items;
    },
    getProfile: () => extractAccountProfile(window.location),
    getPageContext: () => extractPageContext(window.location),
    getDesktopOnline: () => desktopOnline,
    getActiveDiscovery: () =>
      activeDiscovery
        ? {
            batchId: activeDiscovery.batchId,
            username: activeDiscovery.username,
            sentCount: activeDiscovery.getSentCount?.() || 0,
            stoppedByUser: Boolean(activeDiscovery.stoppedByUser),
          }
        : null,
    onStopDiscovery: () => {
      if (activeDiscovery) {
        activeDiscovery.stoppedByUser = true;
        floatingPanel?.refresh?.();
      }
    },
    isDark: (el) => globalThis.XArchiveContent.isDarkPageBackground?.(el) || false,
    onAccountBatch: async (profile, filterOpts = {}) => {
      const requestId = `batch-${profile.username}-${Date.now()}`;
      const payload = {
        type: "account_batch_request",
        request_id: requestId,
        username: profile.username,
        profile_url: profile.profile_url,
      };
      if (filterOpts?.sinceDate) payload.since = filterOpts.sinceDate;
      if (Number(filterOpts?.limit) > 0) payload.limit = Number(filterOpts.limit);
      if (typeof filterOpts?.excludeReposts === "boolean") {
        payload.include_reposts = !filterOpts.excludeReposts;
      }
      if (filterOpts?.mediaKind === "media" || filterOpts?.mediaKind === "photo" || filterOpts?.mediaKind === "video") {
        payload.media_kind = filterOpts.mediaKind;
      }
      await sendRuntimeMessage(payload);
    },
    onPushSelected: async (tweets, onProgress) => {
      let ok = 0;
      let fail = 0;
      const succeededIds = [];
      const failedTweets = [];
      const total = (tweets || []).length;
      for (const tweet of tweets || []) {
        const container = document.querySelector?.(`[data-xarchive-archive="${tweet.tweet_id}"]:not(button)`);
        const button = buttonForArticle(container);
        if (button) setArchiveButtonState(button, "submitting");
        try {
          const response = await sendRuntimeMessage({
            type: "archive_request",
            request_id: `archive-${tweet.tweet_id}-${Date.now()}`,
            tweet,
          });
          if (button) {
            const nextState = applyArchiveStatus(button, response);
            if (container) poller.track(tweet.tweet_id, container, nextState);
          }
          ok += 1;
          succeededIds.push(tweet.tweet_id);
        } catch {
          if (button) setArchiveButtonState(button, "disconnected");
          fail += 1;
          failedTweets.push(tweet);
        }
        onProgress?.({ done: ok + fail, total, ok, fail });
        await new Promise((resolve) => setTimeout(resolve, 50));
      }
      return { ok, fail, succeededIds, failedTweets };
    },
  });

  if (typeof chrome !== "undefined" && chrome.storage?.local?.get && floatingPanel?.setPrefs) {
    chrome.storage.local.get("xarchive_panel_prefs", (stored) => {
      if (stored?.xarchive_panel_prefs) {
        floatingPanel.setPrefs(stored.xarchive_panel_prefs);
      }
    });
  }
  pollDesktopStatus();
  if (typeof setInterval === "function") {
    setInterval(pollDesktopStatus, 15000);
  }
})();