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

  const PINNED_SOCIAL_CONTEXT_PATTERN = /\bpin(?:ned)?\b|置顶|固定済み|固定された|ピン留め|已固定|고정됨/i;

  function quoteLinkFor(article) {
    const link = article?.querySelector?.(QUOTE_LINK_SELECTOR);
    return link && parseTweetId(linkHref(link)) ? link : null;
  }

  function isQuoteCardContainer(element) {
    if (!element) return false;
    if (element.getAttribute?.("data-testid") === "quoteTweet") return true;
    const tag = typeof element.tagName === "string" ? element.tagName.toUpperCase() : "";
    if (tag === "DIV" && element.getAttribute?.("role") === "link") {
      return Boolean(element.querySelector?.('[data-testid="User-Name"], a[href*="/status/"]'));
    }
    return false;
  }

  function isInsideQuoteCard(node, article) {
    let cursor = node?.parentElement || null;
    while (cursor && cursor !== article) {
      if (isQuoteCardContainer(cursor)) return true;
      cursor = cursor.parentElement || null;
    }
    return false;
  }

  function isQuoteArticle(article, tweet = null) {
    if (tweet?.tweet_type === "quote" || tweet?.quoted_tweet) return true;
    if (quoteLinkFor(article)) return true;
    if (!article?.querySelectorAll) return false;
    if (article.querySelector?.('[data-testid="quoteTweet"]')) return true;
    const roleLinks = queryAll(article, 'div[role="link"]');
    return roleLinks.some((el) => el !== article && isQuoteCardContainer(el));
  }

  function isRepostArticle(article) {
    const social = article?.querySelector?.('[data-testid="socialContext"]');
    if (!social) return false;
    const text = textContent(social);
    if (text && PINNED_SOCIAL_CONTEXT_PATTERN.test(text)) return false;
    return true;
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
    const hasVideo = Boolean(
      container.querySelector?.('video, [data-testid="videoPlayer"], [data-testid="playButton"]') ||
        link.querySelector?.('video, [data-testid="videoPlayer"], [data-testid="playButton"]'),
    );
    const photoNodes = queryAll(container, '[data-testid="tweetPhoto"], img[src*="pbs.twimg.com/media/"]');
    const mediaCount = hasVideo ? 1 : Math.max(1, photoNodes.length);
    const mediaKind = hasVideo ? "video" : "photo";
    return {
      container,
      mediaKind,
      mediaCount,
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
        has_media: true,
        media_kind: mediaKind,
        media_count: mediaCount,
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
    if (
      segments.length === 2 &&
      segments[1].toLowerCase() === "likes" &&
      (segments[0].toLowerCase() === "i" ||
        (/^[A-Za-z0-9_]{1,15}$/.test(segments[0]) && !RESERVED_X_PROFILE_SEGMENTS.has(segments[0].toLowerCase())))
    ) {
      return {
        username: "likes",
        profile_url: `${origin}/${segments[0]}/likes`,
        is_likes: true,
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

  function extractPageContext(locationLike) {
    const profile = extractAccountProfile(locationLike);
    if (profile) {
      if (profile.is_bookmarks || profile.username === "bookmarks") {
        return {
          kind: "bookmarks",
          label: "书签 (@bookmarks) · 当前页直接抓取",
          canAccountBatch: true,
          profile,
        };
      }
      if (profile.is_likes || profile.username === "likes") {
        return {
          kind: "likes",
          label: "喜欢 (@likes) · 当前页直接抓取",
          canAccountBatch: true,
          profile,
        };
      }
      return {
        kind: "profile",
        label: `@${profile.username} · 当前页直接抓取`,
        canAccountBatch: true,
        profile,
      };
    }
    const loc = locationLike || global.location;
    if (!loc) {
      return { kind: "timeline", label: "当前页面流", canAccountBatch: false, profile: null };
    }
    let url;
    try {
      url = typeof loc === "string" ? new URL(loc) : new URL(loc.href || `https://${loc.hostname || ""}${loc.pathname || ""}`);
    } catch {
      return { kind: "timeline", label: "当前页面流", canAccountBatch: false, profile: null };
    }
    if (url.protocol === "https:" && (url.hostname === "x.com" || url.hostname === "twitter.com") && !url.port && !url.username && !url.password) {
      const segments = url.pathname.split("/").filter(Boolean);
      if (segments.length >= 1 && segments[0].toLowerCase() === "search") {
        return {
          kind: "search",
          label: "搜索结果 · 当前页直接抓取",
          canAccountBatch: false,
          profile: null,
        };
      }
      if (segments.length >= 3 && segments[0].toLowerCase() === "i" && segments[1].toLowerCase() === "lists" && /^\d+$/.test(segments[2])) {
        return {
          kind: "list",
          listId: segments[2],
          label: "列表流 · 当前页直接抓取",
          canAccountBatch: false,
          profile: null,
        };
      }
    }
    return { kind: "timeline", label: "当前页面流", canAccountBatch: false, profile: null };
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
      const isRepost = isRepostArticle(article);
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
      ).filter((el) => !isInsideQuoteCard(el, article));
      const hasMedia = mediaNodes.length > 0;
      const tweetType = isRepost
        ? "retweet"
        : isQuoteArticle(article, tweet)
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

  global.XArchiveDomExtractor = {
    BUTTON_ATTRIBUTE,
    MEDIA_TILE_ATTRIBUTE,
    MEDIA_BUTTON_ATTRIBUTE,
    TWEET_LINK_SELECTOR,
    QUOTE_LINK_SELECTOR,
    ARTICLE_SELECTOR,
    STATUS_BATCH_SIZE,
    pageBaseUrl,
    parseTweetTarget,
    parseTweetId,
    canonicalTweetUrl,
    textContent,
    firstText,
    queryAll,
    linkHref,
    quoteLinkFor,
    isQuoteCardContainer,
    isInsideQuoteCard,
    isQuoteArticle,
    isRepostArticle,
    statusLinksFor,
    isQuoteLink,
    primaryTweetLink,
    replyLinkFor,
    extractQuotedTweet,
    extractTweet,
    findTweetArticles,
    articlesForMutation,
    tweetIdToIsoTimestamp,
    extractMediaTileHandle,
    extractMediaTileInfo,
    findMediaTileTargets,
    mediaTilesForMutation,
    extractAccountProfile,
    extractPageContext,
    extractDomTimelineCandidates,
  };
})(globalThis);
