(function (global) {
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

  global.XArchiveGraphqlParser = {
    unwrapTweetResult,
    parseTwitterTimestampIso,
    tweetResultToCandidate,
    parseGraphqlTimelineEntries,
    evaluateDiscoveryStop,
  };
})(globalThis);
