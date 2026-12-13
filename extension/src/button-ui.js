(function (global) {
  const {
    BUTTON_ATTRIBUTE,
    MEDIA_TILE_ATTRIBUTE,
    MEDIA_BUTTON_ATTRIBUTE,
    STATUS_BATCH_SIZE,
    queryAll,
    extractTweet,
    findTweetArticles,
    articlesForMutation,
    findMediaTileTargets,
    mediaTilesForMutation,
    extractAccountProfile,
  } = global.XArchiveDomExtractor;

  function installArchiveButtonsForArticles(articles, onArchive, documentRef) {
    let count = 0;
    for (const article of articles) {
      if (createArchiveButton(article, onArchive, documentRef)) count += 1;
    }
    return count;
  }

  function installArchiveButtonsForMediaTiles(tiles, onArchive, documentRef) {
    let count = 0;
    for (const tile of tiles) {
      if (createMediaTileArchiveButton(tile, onArchive, documentRef)) count += 1;
    }
    return count;
  }

  function createStatusQueryBatches(tweetIds, batchSize = STATUS_BATCH_SIZE) {
    const uniqueIds = [...new Set((tweetIds || []).map(String).filter((id) => /^\d+$/.test(id)))];
    const batches = [];
    for (let index = 0; index < uniqueIds.length; index += batchSize) {
      batches.push(uniqueIds.slice(index, index + batchSize));
    }
    return batches;
  }

  function archiveStatusToUiState(status) {
    if (!status || status.state === "NOT_ARCHIVED") return "idle";
    if (status.state === "QUEUED") return "queued";
    if (["VALIDATING", "METADATA_READY", "DOWNLOADING", "DOWNLOADED", "TG_METADATA_SENDING", "TG_METADATA_SENT", "TG_MEDIA_UPLOADING"].includes(status.state)) return "running";
    if (status.state === "COMPLETE") return "complete";
    if (status.state === "AUTH_REQUIRED") return "auth_required";
    if (["FAILED", "CANCELLED", "INTERRUPTED"].includes(status.state)) return "failed";
    return "failed";
  }

  function isDarkPageBackground(node) {
    try {
      const doc = node?.ownerDocument || document;
      const bodyBg = doc?.defaultView?.getComputedStyle?.(doc.body)?.backgroundColor || "";
      const match = bodyBg.match(/rgba?\((\d+),\s*(\d+),\s*(\d+)/);
      if (match) {
        const lum = (Number(match[1]) * 299 + Number(match[2]) * 587 + Number(match[3]) * 114) / 1000;
        return lum < 128;
      }
      return Boolean(doc?.defaultView?.matchMedia?.("(prefers-color-scheme: dark)")?.matches);
    } catch {
      return false;
    }
  }

  function applyArchiveButtonAppearance(button, state, hovered) {
    if (!button?.style) return;
    const isMediaOverlay = Boolean(button.hasAttribute?.(MEDIA_BUTTON_ATTRIBUTE));
    const dark = isDarkPageBackground(button);
    const dot = button.querySelector?.("[data-xarchive-dot]");
    if (state === "complete") {
      button.style.borderColor = dark ? "rgba(78,184,148,0.55)" : (isMediaOverlay ? "rgba(46,111,89,0.45)" : "#2e6f59");
      button.style.color = dark ? "#4eb894" : "#2e6f59";
      button.style.background = isMediaOverlay
        ? (dark ? "rgba(18,42,34,0.88)" : "rgba(240,250,246,0.92)")
        : (dark ? "#1d3a31" : "rgba(46,111,89,0.10)");
      if (dot?.style) {
        dot.style.display = "inline-block";
        dot.style.background = dark ? "#4eb894" : "#2e6f59";
      }
      return;
    }
    if (["checking", "submitting", "queued", "running"].includes(state)) {
      button.style.borderColor = dark ? "rgba(241,189,98,0.45)" : "rgba(154,91,0,0.40)";
      button.style.color = dark ? "#f1bd62" : "#9a5b00";
      button.style.background = isMediaOverlay
        ? (dark ? "rgba(52,41,20,0.88)" : "rgba(255,248,235,0.94)")
        : (dark ? "#40351f" : "rgba(154,91,0,0.12)");
      if (dot?.style) {
        dot.style.display = "inline-block";
        dot.style.background = dark ? "#f1bd62" : "#9a5b00";
      }
      return;
    }
    if (state === "failed" || state === "disconnected" || state === "auth_required") {
      button.style.borderColor = dark ? "rgba(255,133,128,0.45)" : "rgba(180,35,24,0.35)";
      button.style.color = dark ? "#ff8580" : "#b42318";
      button.style.background = isMediaOverlay
        ? (dark ? "rgba(58,25,24,0.88)" : "rgba(254,242,242,0.94)")
        : (dark ? "#462725" : (hovered ? "rgba(180,35,24,0.10)" : "rgba(180,35,24,0.05)"));
      if (dot?.style) {
        dot.style.display = "inline-block";
        dot.style.background = dark ? "#ff8580" : "#b42318";
      }
      return;
    }
    if (isMediaOverlay) {
      button.style.borderColor = dark
        ? (hovered ? "rgba(255,255,255,0.45)" : "rgba(255,255,255,0.24)")
        : (hovered ? "rgba(15,20,25,0.30)" : "rgba(15,20,25,0.16)");
      button.style.color = dark ? "#ffffff" : "#0f1419";
      button.style.background = dark
        ? (hovered ? "rgba(15,20,25,0.92)" : "rgba(15,20,25,0.78)")
        : (hovered ? "rgba(255,255,255,0.98)" : "rgba(255,255,255,0.90)");
      button.style.boxShadow = dark
        ? "0 2px 8px rgba(0,0,0,0.28)"
        : "0 2px 8px rgba(15,20,25,0.14)";
      if (dot?.style) dot.style.display = "none";
      return;
    }
    button.style.borderColor = dark
      ? (hovered ? "#555e69" : "#3b414a")
      : (hovered ? "rgba(128,128,128,0.42)" : "rgba(128,128,128,0.28)");
    button.style.color = dark ? "#f3f4f6" : "inherit";
    button.style.background = dark
      ? (hovered ? "#292d33" : "#202328")
      : (hovered ? "rgba(128,128,128,0.14)" : "rgba(128,128,128,0.06)");
    if (dot?.style) dot.style.display = "none";
  }

  function setArchiveButtonState(button, state) {
    if (!button) return;
    const labels = {
      idle: "保存",
      checking: "检测中…",
      submitting: "提交中…",
      queued: "排队中",
      running: "归档中",
      complete: "已归档",
      auth_required: "需要登录",
      failed: "重试",
      disconnected: "重试",
    };
    const text = labels[state] || labels.failed;
    const disabled = ["checking", "submitting", "queued", "running", "complete"].includes(state);
    button.dataset.xarchiveState = state;
    button.disabled = disabled;
    button.setAttribute("aria-busy", String(["checking", "submitting", "running"].includes(state)));
    button.setAttribute("aria-label", `XArchive：${text}`);
    const labelNode = button.querySelector?.("[data-xarchive-label]");
    if (labelNode) {
      labelNode.textContent = text;
    } else {
      button.textContent = text;
    }
    applyArchiveButtonAppearance(button, state, false);
  }

  function applyArchiveStatus(button, status) {
    const state = archiveStatusToUiState(status);
    setArchiveButtonState(button, state);
    return state;
  }

  function createArchiveButton(article, onArchive, documentRef) {
    documentRef = documentRef || document;
    if (!article || article.hasAttribute?.(BUTTON_ATTRIBUTE)) return null;
    const tweet = extractTweet(article);
    if (!tweet) return null;
    const button = documentRef.createElement("button");
    button.type = "button";
    button.setAttribute(BUTTON_ATTRIBUTE, tweet.tweet_id);
    button.style.cssText = "margin:0 4px;display:inline-flex;align-items:center;align-self:center;flex-shrink:0;white-space:nowrap;gap:5px;height:24px;padding:0 7px;border:1px solid rgba(128,128,128,0.28);border-radius:7px;color:inherit;background:rgba(128,128,128,0.06);cursor:pointer;font:500 12px/1 -apple-system,BlinkMacSystemFont,'Segoe UI',sans-serif;vertical-align:middle;transition:background-color .15s ease,border-color .15s ease";
    const icon = documentRef.createElement("span");
    icon.setAttribute("aria-hidden", "true");
    icon.style.cssText = "display:inline-flex;align-items:center";
    icon.innerHTML = '<svg width="13" height="13" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M21 8v13H3V8"/><path d="M1 3h22v5H1z"/><path d="M10 12h4"/></svg>';
    const dot = documentRef.createElement("span");
    dot.setAttribute("data-xarchive-dot", "true");
    dot.setAttribute("aria-hidden", "true");
    dot.style.cssText = "display:none;width:6px;height:6px;border-radius:50%;flex:none";
    const label = documentRef.createElement("span");
    label.setAttribute("data-xarchive-label", "true");
    button.append?.(icon, dot, label);
    setArchiveButtonState(button, "idle");
    button.addEventListener("mouseenter", () => applyArchiveButtonAppearance(button, button.dataset.xarchiveState || "idle", true));
    button.addEventListener("mouseleave", () => applyArchiveButtonAppearance(button, button.dataset.xarchiveState || "idle", false));
    button.addEventListener("click", () => onArchive(tweet, button));
    const toolbar = article.querySelector?.('[role="group"]') || article;
    toolbar.append(button);
    article.setAttribute(BUTTON_ATTRIBUTE, tweet.tweet_id);
    article.__xarchiveTweet = tweet;
    return button;
  }

  function createMediaTileArchiveButton(tile, onArchive, documentRef) {
    documentRef = documentRef || document;
    const container = tile?.container;
    const tweet = tile?.tweet;
    if (!container || !tweet?.tweet_id) return null;
    if (container.hasAttribute?.(MEDIA_TILE_ATTRIBUTE) || container.querySelector?.(`button[${BUTTON_ATTRIBUTE}]`)) {
      return null;
    }
    if (container.style) {
      const computedPos = container.ownerDocument?.defaultView?.getComputedStyle?.(container)?.position;
      if (!computedPos || computedPos === "static") {
        container.style.position = "relative";
      }
    }
    const button = documentRef.createElement("button");
    button.type = "button";
    button.setAttribute(BUTTON_ATTRIBUTE, tweet.tweet_id);
    button.setAttribute(MEDIA_BUTTON_ATTRIBUTE, "true");
    button.style.cssText = "position:absolute;right:8px;bottom:8px;z-index:3;margin:0;display:inline-flex;align-items:center;gap:5px;height:26px;padding:0 9px;border:1px solid rgba(255,255,255,0.24);border-radius:9999px;background:rgba(15,20,25,0.76);backdrop-filter:blur(6px);color:#ffffff;cursor:pointer;font:600 12px/1 -apple-system,BlinkMacSystemFont,'Segoe UI',sans-serif;box-shadow:0 2px 8px rgba(0,0,0,0.28);transition:background-color .15s ease,border-color .15s ease";
    const icon = documentRef.createElement("span");
    icon.setAttribute("aria-hidden", "true");
    icon.style.cssText = "display:inline-flex;align-items:center";
    icon.innerHTML = '<svg width="13" height="13" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.1" stroke-linecap="round" stroke-linejoin="round"><path d="M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4"/><polyline points="7 10 12 15 17 10"/><line x1="12" y1="15" x2="12" y2="3"/></svg>';
    const dot = documentRef.createElement("span");
    dot.setAttribute("data-xarchive-dot", "true");
    dot.setAttribute("aria-hidden", "true");
    dot.style.cssText = "display:none;width:6px;height:6px;border-radius:50%;flex:none";
    const label = documentRef.createElement("span");
    label.setAttribute("data-xarchive-label", "true");
    button.append?.(icon, dot, label);
    setArchiveButtonState(button, "idle");
    button.addEventListener("mouseenter", () => applyArchiveButtonAppearance(button, button.dataset.xarchiveState || "idle", true));
    button.addEventListener("mouseleave", () => applyArchiveButtonAppearance(button, button.dataset.xarchiveState || "idle", false));
    button.addEventListener("click", (event) => {
      event?.preventDefault?.();
      event?.stopPropagation?.();
      onArchive?.(tweet, button);
    });
    container.append(button);
    const hasVideo = tile?.mediaKind === "video" || Boolean(container.querySelector?.('video, [data-testid="videoPlayer"], [data-testid="playButton"]'));
    const photoCount = Number(tile?.mediaCount) || queryAll(container, '[data-testid="tweetPhoto"], img[src*="pbs.twimg.com/media/"]').length || 1;
    const badgeText = hasVideo ? "视频" : photoCount > 1 ? `${photoCount}P` : "";
    if (badgeText) {
      const badge = documentRef.createElement("span");
      badge.setAttribute("data-xarchive-media-badge", "true");
      badge.textContent = badgeText;
      badge.style.cssText = "position:absolute;left:8px;top:8px;z-index:3;pointer-events:none;display:inline-flex;align-items:center;height:20px;padding:0 6px;border-radius:9999px;background:rgba(15,20,25,0.78);color:#ffffff;font:600 11px/1 -apple-system,BlinkMacSystemFont,'Segoe UI',sans-serif;backdrop-filter:blur(4px);opacity:0;transition:opacity .15s ease";
      container.append(badge);
      container.addEventListener?.("mouseenter", () => {
        badge.style.opacity = "1";
      });
      container.addEventListener?.("mouseleave", () => {
        if (container.dataset?.xarchiveSelected !== "true") {
          badge.style.opacity = "0";
        }
      });
    }
    container.setAttribute(BUTTON_ATTRIBUTE, tweet.tweet_id);
    container.setAttribute(MEDIA_TILE_ATTRIBUTE, tweet.tweet_id);
    container.__xarchiveTweet = tweet;
    return button;
  }

  function installArchiveButtons(root, onArchive) {
    root = root || document;
    onArchive = onArchive || function () {};
    const doc = root.ownerDocument || document;
    const articleCount = installArchiveButtonsForArticles(findTweetArticles(root), onArchive, doc);
    const tileCount = installArchiveButtonsForMediaTiles(findMediaTileTargets(root), onArchive, doc);
    return articleCount + tileCount;
  }

  const ACCOUNT_BATCH_BUTTON_ATTRIBUTE = "data-xarchive-account-batch";
  function setAccountBatchButtonState(button, state) {
    if (!button) return;
    const labels = {
      idle: "批量归档",
      submitting: "发送中…",
      accepted: "已发送到桌面端",
      failed: "重试批量",
      disconnected: "未连接",
    };
    const text = labels[state] || labels.idle;
    button.dataset.xarchiveState = state;
    button.disabled = state === "submitting";
    button.setAttribute("aria-busy", String(state === "submitting"));
    button.setAttribute("aria-label", `XArchive 账号批量归档：${text}`);
    const labelNode = button.querySelector?.("[data-xarchive-label]");
    if (labelNode) {
      labelNode.textContent = text;
    } else {
      button.textContent = text;
    }
    applyArchiveButtonAppearance(button, state === "accepted" ? "complete" : state, false);
  }

  function isVisibleCandidate(node) {
    if (!node) return false;
    if (typeof node.getBoundingClientRect === "function") {
      const rect = node.getBoundingClientRect();
      if (rect && rect.width === 0 && rect.height === 0) return false;
    }
    return true;
  }

  function findPreferredActionAnchor(root) {
    const selectors = [
      '[data-testid="userActions"]',
      '[data-testid="placementTracking"]',
      '[data-testid="editProfileButton"]',
    ];
    for (const selector of selectors) {
      const candidates = queryAll(root, selector);
      const list = candidates.length ? candidates : [root.querySelector?.(selector)].filter(Boolean);
      const visible = list.find((node) => node?.parentElement && isVisibleCandidate(node));
      if (visible) return visible;
      const withParent = list.find((node) => node?.parentElement);
      if (withParent) return withParent;
    }
    return null;
  }

  function installAccountBatchButton(root, onAccountBatch, locationLike) {
    root = root || document;
    const profile = extractAccountProfile(locationLike);
    const existing = root.querySelector?.(`button[${ACCOUNT_BATCH_BUTTON_ATTRIBUTE}]`);
    if (!profile) {
      existing?.remove?.();
      return null;
    }
    const actionButton = findPreferredActionAnchor(root);
    const actionBar = actionButton?.parentElement || null;
    const fallbackContainer = root.querySelector?.('[data-testid="UserName"]');
    if (!actionBar && !fallbackContainer) {
      existing?.remove?.();
      return null;
    }
    const matchesUser = existing && existing.getAttribute(ACCOUNT_BATCH_BUTTON_ATTRIBUTE) === profile.username;
    const isConnected = existing ? existing.isConnected !== false : false;
    const expectedParent = actionBar || fallbackContainer;
    const inExpectedParent = Boolean(existing && expectedParent && existing.parentElement === expectedParent);
    if (matchesUser && isConnected && inExpectedParent) {
      return existing;
    }
    existing?.remove?.();
    const documentRef = root.ownerDocument || document;
    const button = documentRef.createElement("button");
    button.type = "button";
    button.setAttribute(ACCOUNT_BATCH_BUTTON_ATTRIBUTE, profile.username);
    button.style.cssText = "box-sizing:border-box;margin:0 8px 12px 0;display:inline-flex;align-items:center;align-self:flex-start;flex-shrink:0;white-space:nowrap;gap:5px;height:34px;padding:0 10px;border:1px solid rgba(128,128,128,0.32);border-radius:7px;color:inherit;background:rgba(128,128,128,0.08);cursor:pointer;font:650 14px/1 -apple-system,BlinkMacSystemFont,'Segoe UI',sans-serif;vertical-align:middle;transition:background-color .15s ease,border-color .15s ease";
    const icon = documentRef.createElement("span");
    icon.setAttribute("aria-hidden", "true");
    icon.style.cssText = "display:inline-flex;align-items:center";
    icon.innerHTML = '<svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round"><path d="M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4"/><polyline points="7 10 12 15 17 10"/><line x1="12" y1="15" x2="12" y2="3"/></svg>';
    const dot = documentRef.createElement("span");
    dot.setAttribute("data-xarchive-dot", "true");
    dot.setAttribute("aria-hidden", "true");
    dot.style.cssText = "display:none;width:6px;height:6px;border-radius:50%;flex:none";
    const label = documentRef.createElement("span");
    label.setAttribute("data-xarchive-label", "true");
    button.append?.(icon, dot, label);
    setAccountBatchButtonState(button, "idle");
    button.addEventListener("mouseenter", () => applyArchiveButtonAppearance(button, button.dataset.xarchiveState === "accepted" ? "complete" : button.dataset.xarchiveState || "idle", true));
    button.addEventListener("mouseleave", () => applyArchiveButtonAppearance(button, button.dataset.xarchiveState === "accepted" ? "complete" : button.dataset.xarchiveState || "idle", false));
    button.addEventListener("click", (event) => {
      event?.stopPropagation?.();
      onAccountBatch?.(profile, button);
    });
    if (actionBar && typeof actionBar.insertBefore === "function") {
      actionBar.insertBefore(button, actionButton);
    } else {
      (actionBar || fallbackContainer).append(button);
    }
    return button;
  }

  function startContentScript(options) {
    options = options || {};
    const root = options.root || document;
    const syncAccountBatch = () => {
      if (options.onAccountBatch) {
        installAccountBatchButton(root, options.onAccountBatch, options.location);
      }
    };
    installArchiveButtons(root, options.onArchive);
    syncAccountBatch();
    const Observer = options.observerClass || MutationObserver;
    const observer = new Observer((mutations) => {
      const articles = new Set();
      const tilesByContainer = new Set();
      const tiles = [];
      for (const mutation of mutations || []) {
        for (const article of articlesForMutation(root, mutation)) articles.add(article);
        for (const tile of mediaTilesForMutation(root, mutation)) {
          if (!tilesByContainer.has(tile.container)) {
            tilesByContainer.add(tile.container);
            tiles.push(tile);
          }
        }
      }
      const affectedArticles = [...articles];
      const doc = root.ownerDocument || document;
      if (affectedArticles.length > 0 || tiles.length > 0) {
        installArchiveButtonsForArticles(affectedArticles, options.onArchive, doc);
        installArchiveButtonsForMediaTiles(tiles, options.onArchive, doc);
        options.onArticles?.([...affectedArticles, ...tiles.map((tile) => tile.container)]);
      }
      if ((mutations || []).some((mutation) => !mutation?.target?.closest?.("#xarchive-floating-root"))) {
        syncAccountBatch();
      }
    });
    observer.observe(root.body || root, { childList: true, subtree: true });
    global.addEventListener?.("popstate", syncAccountBatch);
    root.addEventListener?.("visibilitychange", syncAccountBatch);
    options.onArticles?.([...findTweetArticles(root), ...findMediaTileTargets(root).map((tile) => tile.container)]);
    return () => {
      observer.disconnect();
      global.removeEventListener?.("popstate", syncAccountBatch);
      root.removeEventListener?.("visibilitychange", syncAccountBatch);
    };
  }

  function createStatusPoller(options) {
    options = options || {};
    const queryStatuses = options.queryStatuses;
    const isDocumentHidden = options.isDocumentHidden || (() => false);
    const intervalMs = options.intervalMs ?? 1500;
    const maxAttempts = options.maxAttempts ?? 120;
    const setTimer = options.setTimer || setTimeout;
    const clearTimer = options.clearTimer || clearTimeout;

    const pending = new Map();
    let attempts = 0;
    let timerId = null;
    let inFlight = false;

    function clearScheduled() {
      if (timerId !== null) {
        clearTimer(timerId);
        timerId = null;
      }
    }

    function scheduleNext(delay) {
      if (timerId !== null || inFlight || pending.size === 0 || attempts >= maxAttempts || isDocumentHidden()) {
        return;
      }
      timerId = setTimer(() => {
        timerId = null;
        return pollOnce();
      }, delay ?? intervalMs);
    }

    async function pollOnce() {
      if (inFlight || pending.size === 0 || isDocumentHidden()) {
        return;
      }
      if (attempts >= maxAttempts) {
        clearScheduled();
        return;
      }
      attempts += 1;
      inFlight = true;
      try {
        await queryStatuses([...pending.values()]);
      } finally {
        inFlight = false;
        if (pending.size > 0 && attempts < maxAttempts && !isDocumentHidden()) {
          scheduleNext(intervalMs);
        }
      }
    }

    function track(tweetId, article, state) {
      const key = String(tweetId || "");
      if (!key) return;
      if (state === "queued" || state === "running") {
        if (article) pending.set(key, article);
        attempts = 0;
        scheduleNext(intervalMs);
      } else {
        pending.delete(key);
        if (pending.size === 0) {
          clearScheduled();
        }
      }
    }

    function onVisibilityChange() {
      if (isDocumentHidden()) {
        clearScheduled();
      } else if (pending.size > 0 && attempts < maxAttempts) {
        scheduleNext(0);
      }
    }

    function stop() {
      pending.clear();
      clearScheduled();
    }

    return {
      track,
      pollOnce,
      onVisibilityChange,
      stop,
      pendingCount: () => pending.size,
    };
  }

  global.XArchiveButtonUi = {
    createStatusQueryBatches,
    archiveStatusToUiState,
    isDarkPageBackground,
    setArchiveButtonState,
    applyArchiveStatus,
    createArchiveButton,
    createMediaTileArchiveButton,
    installArchiveButtons,
    setAccountBatchButtonState,
    installAccountBatchButton,
    startContentScript,
    createStatusPoller,
  };
})(globalThis);
