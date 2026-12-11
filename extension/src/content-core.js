(function (global) {
  const BUTTON_ATTRIBUTE = "data-xarchive-archive";
  const TWEET_LINK_SELECTOR = 'a[href*="/status/"]';
  const QUOTE_LINK_SELECTOR = 'div[role="link"] a[href*="/status/"]';
  const ARTICLE_SELECTOR = 'article[data-testid="tweet"], article';
  const STATUS_BATCH_SIZE = 100;
  // Tweet identity may only come from these exact hosts. The allowlist has to be
  // checked on the parsed URL host: a substring test on the raw string is also
  // satisfied by a path, query, or fragment component such as
  // `https://evil.example/twitter.com/status/1` or `https://x.com.evil.example/`.
  const TWEET_HOSTS = new Set(["x.com", "twitter.com"]);
  const TWEET_STATUS_SEGMENTS = new Set(["status", "statuses"]);
  const TWEET_ID_PATTERN = /^\d+$/;

  function pageBaseUrl() {
    return typeof document !== "undefined" ? document?.baseURI : undefined;
  }

  // Parse one href into a validated host and Tweet ID, or return null when the
  // link is not an https X/Twitter status link. Relative hrefs resolve against
  // the current page only, so a link cannot be attributed to a foreign origin.
  function parseTweetTarget(href, base) {
    if (typeof href !== "string" || !href) return null;
    let parsed;
    try {
      parsed = new URL(href, base || pageBaseUrl());
    } catch {
      return null;
    }
    if (parsed.protocol !== "https:") return null;
    // `xarchive-protocol`'s `extract_tweet_id` compares the whole authority, so
    // embedded credentials, a port, or a subdomain must not be accepted here
    // either: the Extension would otherwise emit a URL the Desktop rejects.
    if (parsed.username || parsed.password || parsed.port) return null;
    const host = parsed.hostname.toLowerCase();
    if (!TWEET_HOSTS.has(host)) return null;
    const segments = parsed.pathname.split("/").filter(Boolean);
    for (let index = 1; index < segments.length - 1; index += 1) {
      if (!TWEET_STATUS_SEGMENTS.has(segments[index])) continue;
      const tweetId = segments[index + 1];
      if (TWEET_ID_PATTERN.test(tweetId)) return { host, tweetId };
    }
    return null;
  }

  function parseTweetId(url, base) {
    return parseTweetTarget(url, base)?.tweetId ?? null;
  }

  function canonicalTweetUrl(url, base) {
    const target = parseTweetTarget(url, base);
    if (!target) return null;
    return `https://${target.host}/i/status/${target.tweetId}`;
  }

  function textContent(node) {
    return node?.textContent?.replace(/\s+/g, " ").trim() || "";
  }

  function firstText(root, selectors) {
    for (const selector of selectors) {
      const value = textContent(root.querySelector?.(selector));
      if (value) return value;
    }
    return null;
  }

  function queryAll(root, selector) {
    if (!root?.querySelectorAll) return [];
    return [...root.querySelectorAll(selector)];
  }

  function linkHref(link) {
    return link?.href || link?.getAttribute?.("href") || "";
  }

  function quoteLinkFor(article) {
    const link = article?.querySelector?.(QUOTE_LINK_SELECTOR);
    return link && parseTweetId(linkHref(link)) ? link : null;
  }

  function statusLinksFor(article) {
    const links = queryAll(article, TWEET_LINK_SELECTOR);
    if (links.length) return links;
    const fallback = article?.querySelector?.(TWEET_LINK_SELECTOR);
    return fallback ? [fallback] : [];
  }

  function isQuoteLink(link, quoteLink) {
    if (!link || !quoteLink) return false;
    return link === quoteLink || parseTweetId(linkHref(link)) === parseTweetId(linkHref(quoteLink));
  }

  function primaryTweetLink(article) {
    const links = statusLinksFor(article);
    const quoteLink = quoteLinkFor(article);
    const nonQuoteLinks = links.filter((link) => !isQuoteLink(link, quoteLink));
    if (nonQuoteLinks.length === 1) return nonQuoteLinks[0];

    const time = article?.querySelector?.("time");
    const timeLink = time?.closest?.(TWEET_LINK_SELECTOR);
    if (timeLink && !isQuoteLink(timeLink, quoteLink)) return timeLink;
    return nonQuoteLinks[0] || links[0] || null;
  }

  function replyLinkFor(article, primaryLink, quoteLink) {
    return statusLinksFor(article).find((link) => {
      if (link === primaryLink || isQuoteLink(link, quoteLink)) return false;
      const id = parseTweetId(linkHref(link));
      return id && id !== parseTweetId(linkHref(primaryLink));
    }) || null;
  }

  function extractQuotedTweet(article) {
    const quoteLink = quoteLinkFor(article);
    if (!quoteLink) return null;
    const href = linkHref(quoteLink);
    const quotedTweetId = parseTweetId(href);
    if (!quotedTweetId) return null;
    const quoteCard = quoteLink.closest?.('div[role="link"]') || quoteLink.parentElement;
    return {
      tweet_id: quotedTweetId,
      url: canonicalTweetUrl(href),
      username: firstText(quoteCard, ['[data-testid="User-Name"] a[href^="/"]']),
      display_name: firstText(quoteCard, ['[data-testid="User-Name"]']),
      text: firstText(quoteCard, ['[data-testid="tweetText"]']),
      created_at: quoteCard?.querySelector?.("time")?.dateTime || null,
      tweet_type: "post",
      reply_to: null,
      quoted_tweet: null,
    };
  }

  function extractTweet(article) {
    const link = primaryTweetLink(article);
    const href = linkHref(link);
    const tweetId = parseTweetId(href);
    if (!tweetId) return null;
    const time = article.querySelector?.("time");
    const text = firstText(article, ['[data-testid="tweetText"]']);
    const socialContext = textContent(article.querySelector?.('[data-testid="socialContext"]'));
    const quoteLink = quoteLinkFor(article);
    const replyTo = replyLinkFor(article, link, quoteLink);
    const isReply = /reply/i.test(socialContext || "");
    const isQuote = Boolean(quoteLink && parseTweetId(linkHref(quoteLink)) !== tweetId);
    return {
      tweet_id: tweetId,
      url: canonicalTweetUrl(href),
      username: firstText(article, ['[data-testid="User-Name"] a[href^="/"]']),
      display_name: firstText(article, ['[data-testid="User-Name"]']),
      text: text || "",
      created_at: time?.dateTime || null,
      tweet_type: isQuote ? "quote" : isReply ? "reply" : "post",
      reply_to: isReply && replyTo ? parseTweetId(linkHref(replyTo)) : null,
      quoted_tweet: isQuote ? extractQuotedTweet(article) : null,
    };
  }

  function findTweetArticles(root) {
    root = root || document;
    return queryAll(root, ARTICLE_SELECTOR).filter((article) => extractTweet(article));
  }

  function articlesForMutation(root, mutation) {
    if (mutation?.target?.closest?.("#xarchive-floating-root")) return [];
    const articles = new Set();
    for (const node of mutation?.addedNodes || []) {
      if (node?.matches?.(`button[${BUTTON_ATTRIBUTE}]`) || node?.closest?.("#xarchive-floating-root")) continue;
      if (node?.matches?.(ARTICLE_SELECTOR)) articles.add(node);
      for (const article of findTweetArticles(node)) articles.add(article);
      const parent = node?.closest?.(ARTICLE_SELECTOR);
      if (parent) articles.add(parent);
    }
    return [...articles].filter((article) => extractTweet(article));
  }

  const MEDIA_TILE_ATTRIBUTE = "data-xarchive-media-tile";
  const MEDIA_BUTTON_ATTRIBUTE = "data-xarchive-media-button";
  const TWITTER_EPOCH_MS = 1288834974657n;

  function tweetIdToIsoTimestamp(tweetId) {
    if (typeof tweetId !== "string" || !/^\d{7,32}$/.test(tweetId)) return null;
    try {
      const id = BigInt(tweetId);
      if (id <= 4194304n) return null;
      const millis = Number((id >> 22n) + TWITTER_EPOCH_MS);
      if (!Number.isFinite(millis) || millis <= 0) return null;
      return new Date(millis).toISOString();
    } catch {
      return null;
    }
  }

  function extractMediaTileHandle(href) {
    if (!href) return null;
    try {
      const parsed = new URL(href, pageBaseUrl());
      const segments = parsed.pathname.split("/").filter(Boolean);
      if (segments.length >= 3 && TWEET_STATUS_SEGMENTS.has(segments[1])) {
        const candidateHandle = segments[0].replace(/^@/, "").trim();
        if (candidateHandle && candidateHandle.toLowerCase() !== "i") {
          return candidateHandle;
        }
      }
    } catch {
      // Ignore malformed URL.
    }
    return null;
  }

  function extractMediaTileInfo(link) {
    if (!link || link.closest?.(ARTICLE_SELECTOR)) return null;
    const rawHref = linkHref(link);
    const target = parseTweetTarget(rawHref);
    if (!target?.tweetId) return null;
    const hasVisualMedia = Boolean(
      link.querySelector?.('img, video, [data-testid="tweetPhoto"], [data-testid="videoPlayer"]'),
    );
    if (!hasVisualMedia) return null;
    const handle = extractMediaTileHandle(rawHref);
    const container = link.closest?.('li[role="listitem"], li') || link.parentElement || link;
    return {
      container,
      tweet: {
        tweet_id: target.tweetId,
        url: `https://${target.host}/${handle || "i"}/status/${target.tweetId}`,
        username: handle,
        display_name: null,
        text: null,
        created_at: tweetIdToIsoTimestamp(target.tweetId),
        tweet_type: "post",
        reply_to: null,
        quoted_tweet: null,
      },
    };
  }

  function findMediaTileTargets(root) {
    root = root || document;
    const byContainer = new Set();
    const tiles = [];
    for (const link of queryAll(root, TWEET_LINK_SELECTOR)) {
      const info = extractMediaTileInfo(link);
      if (!info || byContainer.has(info.container)) continue;
      byContainer.add(info.container);
      tiles.push(info);
    }
    return tiles;
  }

  function mediaTilesForMutation(root, mutation) {
    if (mutation?.target?.closest?.("#xarchive-floating-root")) return [];
    const byContainer = new Set();
    const tiles = [];
    const addTile = (info) => {
      if (!info || byContainer.has(info.container)) return;
      byContainer.add(info.container);
      tiles.push(info);
    };
    for (const node of mutation?.addedNodes || []) {
      if (node?.matches?.(`button[${BUTTON_ATTRIBUTE}]`) || node?.closest?.("#xarchive-floating-root")) continue;
      if (node?.matches?.(TWEET_LINK_SELECTOR)) addTile(extractMediaTileInfo(node));
      for (const link of queryAll(node, TWEET_LINK_SELECTOR)) addTile(extractMediaTileInfo(link));
      const parentLink = node?.closest?.(TWEET_LINK_SELECTOR);
      if (parentLink) addTile(extractMediaTileInfo(parentLink));
    }
    return tiles;
  }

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
  const RESERVED_X_PROFILE_SEGMENTS = new Set([
    "home",
    "explore",
    "notifications",
    "messages",
    "settings",
    "search",
    "i",
    "compose",
    "login",
    "signup",
    "tos",
    "privacy",
    "intent",
    "hashtag",
  ]);
  const ACCOUNT_SUBROUTES = new Set(["", "media", "with_replies", "likes", "highlights"]);

  function extractAccountProfile(locationLike) {
    const loc = locationLike || global.location;
    if (!loc) return null;
    let url;
    try {
      url = typeof loc === "string" ? new URL(loc) : new URL(loc.href || `https://${loc.hostname || ""}${loc.pathname || ""}`);
    } catch {
      return null;
    }
    if (url.protocol !== "https:" || (url.hostname !== "x.com" && url.hostname !== "twitter.com") || url.port || url.username || url.password) {
      return null;
    }
    const segments = url.pathname.split("/").filter(Boolean);
    const origin = url.hostname === "twitter.com" ? "https://twitter.com" : "https://x.com";
    if (segments.length === 2 && segments[0].toLowerCase() === "i" && segments[1].toLowerCase() === "bookmarks") {
      return {
        username: "bookmarks",
        profile_url: `${origin}/i/bookmarks`,
        is_bookmarks: true,
      };
    }
    if (segments.length === 0 || segments.length > 2) return null;
    const handle = segments[0];
    if (!/^[A-Za-z0-9_]{1,15}$/.test(handle) || RESERVED_X_PROFILE_SEGMENTS.has(handle.toLowerCase())) {
      return null;
    }
    if (segments.length === 2 && !ACCOUNT_SUBROUTES.has(segments[1].toLowerCase())) {
      return null;
    }
    return {
      username: handle,
      profile_url: `${origin}/${handle}`,
    };
  }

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

  function unwrapTweetResult(rawResult) {
    let current = rawResult;
    while (current && typeof current === "object") {
      if (current.__typename === "TweetWithVisibilityResults" && current.tweet) {
        current = current.tweet;
        continue;
      }
      break;
    }
    if (!current || typeof current !== "object") return null;
    if (current.__typename === "TweetTombstone") return null;
    return current;
  }

  function parseTwitterTimestampIso(value) {
    if (typeof value !== "string" || !value.trim()) return null;
    const millis = Date.parse(value);
    if (!Number.isFinite(millis)) return null;
    return new Date(millis).toISOString();
  }

  function tweetResultToCandidate(rawResult, isPinned = false) {
    const tweet = unwrapTweetResult(rawResult);
    if (!tweet) return null;
    const legacy = tweet.legacy || {};
    const tweetId = String(tweet.rest_id || legacy.id_str || "").trim();
    if (!/^[0-9]{1,32}$/.test(tweetId)) return null;

    const userResult = unwrapTweetResult(tweet.core?.user_results?.result);
    const userLegacy = userResult?.legacy || {};
    const userCore = userResult?.core || {};
    const username = String(userLegacy.screen_name || userCore.screen_name || "").trim() || null;
    const displayName = String(userLegacy.name || userCore.name || "").trim() || null;
    const userId = String(userResult?.rest_id || legacy.user_id_str || "").trim() || null;

    const repostResult = unwrapTweetResult(legacy.retweeted_status_result?.result);
    const isRepost = Boolean(repostResult);
    const textSource = repostResult || tweet;
    const textLegacy = textSource.legacy || legacy;
    const rawText = textSource.note_tweet?.note_tweet_results?.result?.text ?? textLegacy.full_text ?? null;
    const text = typeof rawText === "string" ? rawText : null;
    const replyTo = String(legacy.in_reply_to_status_id_str || "").trim() || null;
    let quotedTweet = null;
    const quotedResult = unwrapTweetResult(tweet.quoted_status_result?.result);
    if (quotedResult) {
      const qLegacy = quotedResult.legacy || {};
      const qId = String(quotedResult.rest_id || qLegacy.id_str || "").trim();
      if (/^[0-9]{1,32}$/.test(qId)) {
        const qUser = unwrapTweetResult(quotedResult.core?.user_results?.result);
        const qUserLegacy = qUser?.legacy || {};
        const qUserCore = qUser?.core || {};
        const qUsername = String(qUserLegacy.screen_name || qUserCore.screen_name || "").trim() || null;
        const qDisplayName = String(qUserLegacy.name || qUserCore.name || "").trim() || null;
        const qText = quotedResult.note_tweet?.note_tweet_results?.result?.text ?? qLegacy.full_text ?? null;
        quotedTweet = {
          tweet_id: qId,
          url: `https://x.com/${qUsername || "i"}/status/${qId}`,
          username: qUsername,
          display_name: qDisplayName,
          text: typeof qText === "string" ? qText : null,
          created_at: parseTwitterTimestampIso(qLegacy.created_at),
          tweet_type: "post",
        };
      }
    }
    const mediaSource = repostResult?.legacy || legacy;
    const mediaList = Array.isArray(mediaSource.extended_entities?.media)
      ? mediaSource.extended_entities.media
      : Array.isArray(mediaSource.entities?.media)
        ? mediaSource.entities.media
        : [];
    const mediaCount = mediaList.length;
    const mediaUrls = [];
    for (let idx = 0; idx < mediaList.length && mediaUrls.length < 16; idx += 1) {
      const m = mediaList[idx];
      if (!m || typeof m !== "object") continue;
      const mType = m.type === "video" || m.type === "animated_gif" ? m.type : "photo";
      let chosenUrl = null;
      if (mType === "photo" && typeof m.media_url_https === "string") {
        const raw = m.media_url_https.trim();
        if (raw.startsWith("https://pbs.twimg.com/")) {
          chosenUrl = raw.includes("name=") ? raw : `${raw}${raw.includes("?") ? "&" : "?"}name=orig`;
        }
      } else if ((mType === "video" || mType === "animated_gif") && Array.isArray(m.video_info?.variants)) {
        const mp4s = m.video_info.variants
          .filter((v) => v?.content_type === "video/mp4" && typeof v?.url === "string" && v.url.startsWith("https://video.twimg.com/"))
          .sort((a, b) => (Number(b.bitrate) || 0) - (Number(a.bitrate) || 0));
        if (mp4s.length > 0) chosenUrl = mp4s[0].url;
      }
      if (chosenUrl) {
        const mediaId = String(m.id_str || "").trim() || null;
        mediaUrls.push({
          url: chosenUrl,
          media_type: mType,
          index: idx,
          ...(mediaId ? { media_id: mediaId } : {}),
        });
      }
    }

    let tweetType = "post";
    if (isRepost) {
      tweetType = "retweet";
    } else if (tweet.quoted_status_result?.result || legacy.is_quote_status) {
      tweetType = "quote";
    } else if (legacy.in_reply_to_status_id_str) {
      tweetType = "reply";
    }

    const createdAt = parseTwitterTimestampIso(legacy.created_at);
    return {
      tweet_id: tweetId,
      url: `https://x.com/${username || "i"}/status/${tweetId}`,
      created_at: createdAt,
      tweet_type: tweetType,
      is_repost: isRepost,
      has_media: mediaCount > 0,
      media_count: mediaCount,
      user_id: userId,
      username,
      pinned: Boolean(isPinned),
      ...(mediaCount > 0 ? { media_kind: mediaUrls.some((m) => m.media_type === "video" || m.media_type === "animated_gif") ? "video" : "photo" } : {}),
      ...(displayName ? { display_name: displayName } : {}),
      ...(text !== null ? { text } : {}),
      ...(replyTo ? { reply_to: replyTo } : {}),
      ...(quotedTweet ? { quoted_tweet: quotedTweet } : {}),
      ...(mediaUrls.length > 0 ? { media_urls: mediaUrls } : {}),
    };
  }

  function parseGraphqlTimelineEntries(payload) {
    const userResult = unwrapTweetResult(payload?.data?.user?.result);
    const bookmarkTimeline =
      payload?.data?.bookmark_timeline_v2?.timeline ||
      payload?.data?.bookmark_timeline?.timeline ||
      null;
    const instructions =
      userResult?.timeline_v2?.timeline?.instructions ||
      userResult?.timeline?.timeline?.instructions ||
      bookmarkTimeline?.instructions ||
      [];
    if (!Array.isArray(instructions)) return [];

    const results = [];
    const pushItem = (itemContent, isPinned = false) => {
      const candidate = tweetResultToCandidate(itemContent?.tweet_results?.result, isPinned);
      if (candidate) results.push(candidate);
    };

    for (const instruction of instructions) {
      if (!instruction || typeof instruction !== "object") continue;
      if (instruction.type === "TimelinePinEntry" && instruction.entry?.content?.itemContent) {
        pushItem(instruction.entry.content.itemContent, true);
        continue;
      }
      if (instruction.type === "TimelineAddEntries" && Array.isArray(instruction.entries)) {
        for (const entry of instruction.entries) {
          const content = entry?.content;
          if (!content) continue;
          if (content.itemContent) {
            pushItem(content.itemContent, false);
          } else if (Array.isArray(content.items)) {
            for (const item of content.items) {
              const itemContent = item?.item?.itemContent || item?.itemContent;
              if (itemContent) {
                pushItem(itemContent, false);
              }
            }
          }
        }
        continue;
      }
      if (instruction.type === "TimelineAddToModule" && Array.isArray(instruction.moduleItems)) {
        for (const item of instruction.moduleItems) {
          const itemContent = item?.item?.itemContent || item?.itemContent;
          if (itemContent) {
            pushItem(itemContent, false);
          }
        }
      }
    }
    return results;
  }

  function evaluateDiscoveryStop({ entries = [], since = null, limit = null, collectedCount = 0 }) {
    if (Number.isFinite(limit) && limit > 0 && collectedCount >= limit) {
      return "limit_reached";
    }
    if (typeof since === "string" && /^\d{4}-\d{2}-\d{2}$/.test(since.trim())) {
      const sinceMs = Date.parse(`${since.trim()}T00:00:00.000Z`);
      if (Number.isFinite(sinceMs)) {
        const nonPinnedOlder = entries.some((entry) => {
          if (!entry || entry.pinned || !entry.created_at) return false;
          const createdMs = Date.parse(entry.created_at);
          return Number.isFinite(createdMs) && createdMs < sinceMs;
        });
        if (nonPinnedOlder) {
          return "since_reached";
        }
      }
    }
    return null;
  }

  function extractArticleHandle(article, tweet) {
    const link = primaryTweetLink(article);
    const href = linkHref(link);
    if (href) {
      try {
        const parsed = new URL(href, pageBaseUrl());
        const segments = parsed.pathname.split("/").filter(Boolean);
        if (segments.length >= 3 && TWEET_STATUS_SEGMENTS.has(segments[1])) {
          const handle = segments[0].replace(/^@/, "").trim();
          if (handle && handle.toLowerCase() !== "i") return handle;
        }
      } catch {
        // Ignore malformed link href.
      }
    }
    const profileLinks = queryAll(article, '[data-testid="User-Name"] a[href^="/"]');
    for (const anchor of profileLinks) {
      const rawHref = anchor?.getAttribute?.("href") || "";
      const firstSegment = rawHref.split("/").filter(Boolean)[0]?.replace(/^@/, "").trim() || "";
      if (firstSegment && !["i", "intent", "search", "hashtag"].includes(firstSegment.toLowerCase())) {
        return firstSegment;
      }
    }
    const rawUsername = typeof tweet?.username === "string" ? tweet.username.trim().replace(/^@/, "") : "";
    return /^[A-Za-z0-9_]{1,30}$/.test(rawUsername) ? rawUsername : null;
  }

  function extractDomTimelineCandidates(root, targetUsername = null) {
    const articles = findTweetArticles(root);
    const seen = new Set();
    const candidates = [];
    const normalizedTarget = typeof targetUsername === "string" && targetUsername.trim()
      ? targetUsername.trim().replace(/^@/, "").toLowerCase()
      : null;
    for (const article of articles) {
      const tweet = extractTweet(article);
      if (!tweet?.tweet_id || seen.has(tweet.tweet_id)) continue;
      seen.add(tweet.tweet_id);
      const isRepost = Boolean(article.querySelector?.('[data-testid="socialContext"]'));
      const extractedHandle = extractArticleHandle(article, tweet);
      const username = extractedHandle || (!isRepost ? normalizedTarget : null);
      if (username && normalizedTarget && username.toLowerCase() !== normalizedTarget && !isRepost) {
        continue;
      }
      const timeNode = article.querySelector?.("time[datetime]") || article.querySelector?.("time");
      const rawDate = timeNode?.getAttribute?.("datetime") || null;
      const createdAt = rawDate ? parseTwitterTimestampIso(rawDate) : tweetIdToIsoTimestamp(tweet.tweet_id);
      const mediaNodes = queryAll(
        article,
        '[data-testid="tweetPhoto"], [data-testid="videoPlayer"], video, img[src*="pbs.twimg.com/media/"]',
      );
      const hasMedia = mediaNodes.length > 0;
      const tweetType = isRepost
        ? "retweet"
        : quoteLinkFor(article)
          ? "quote"
          : replyLinkFor(article)
            ? "reply"
            : "post";
      candidates.push({
        tweet_id: tweet.tweet_id,
        url: tweet.url || `https://x.com/${username || "i"}/status/${tweet.tweet_id}`,
        created_at: createdAt,
        tweet_type: tweetType,
        is_repost: isRepost,
        has_media: hasMedia,
        media_count: hasMedia ? Math.min(mediaNodes.length, 64) : 0,
        user_id: null,
        username,
        pinned: false,
      });
    }
    // X's /media?filter=photo|video grid renders status links with thumbnails
    // instead of <article data-testid="tweet"> elements.
    const mediaLinks = queryAll(root, TWEET_LINK_SELECTOR);
    for (const link of mediaLinks) {
      const target = parseTweetTarget(linkHref(link));
      if (!target?.tweetId || seen.has(target.tweetId)) continue;
      let handle = null;
      try {
        const parsed = new URL(linkHref(link), pageBaseUrl());
        const segments = parsed.pathname.split("/").filter(Boolean);
        if (segments.length >= 3 && TWEET_STATUS_SEGMENTS.has(segments[1])) {
          const candidateHandle = segments[0].replace(/^@/, "").trim();
          if (candidateHandle && candidateHandle.toLowerCase() !== "i") {
            handle = candidateHandle;
          }
        }
      } catch {
        // Ignore malformed URL.
      }
      if (handle && normalizedTarget && handle.toLowerCase() !== normalizedTarget) {
        continue;
      }
      const hasVisualMedia = Boolean(
        link.querySelector?.('img, video, [data-testid="tweetPhoto"], [data-testid="videoPlayer"]'),
      );
      if (!hasVisualMedia) continue;
      seen.add(target.tweetId);
      candidates.push({
        tweet_id: target.tweetId,
        url: `https://${target.host}/${handle || normalizedTarget || "i"}/status/${target.tweetId}`,
        created_at: tweetIdToIsoTimestamp(target.tweetId),
        tweet_type: "post",
        is_repost: false,
        has_media: true,
        media_count: 1,
        user_id: null,
        username: handle || normalizedTarget,
        pinned: false,
      });
    }
    return candidates;
  }

  global.XArchiveContent = {
    parseTweetId,
    parseTweetTarget,
    canonicalTweetUrl,
    primaryTweetLink,
    createStatusPoller,
    replyLinkFor,
    quoteLinkFor,
    articlesForMutation,
    createStatusQueryBatches,
    archiveStatusToUiState,
    setArchiveButtonState,
    applyArchiveStatus,
    extractTweet,
    findTweetArticles,
    findMediaTileTargets,
    createArchiveButton,
    createMediaTileArchiveButton,
    installArchiveButtons,
    tweetIdToIsoTimestamp,
    extractAccountProfile,
    setAccountBatchButtonState,
    installAccountBatchButton,
    startContentScript,
    isDarkPageBackground,
    parseGraphqlTimelineEntries,
    evaluateDiscoveryStop,
    extractDomTimelineCandidates,
  };
})(globalThis);