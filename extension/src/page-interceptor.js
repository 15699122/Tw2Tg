(function () {
  if (typeof window === "undefined" || window.__xarchivePageInterceptorInstalled) return;
  window.__xarchivePageInterceptorInstalled = true;

  var TARGET_OPERATIONS = /\/graphql\/[^/]+\/(UserTweets|UserTweetsAndReplies|UserMedia[A-Za-z]*|Bookmarks|BookmarksSearchTimeline|Likes)(?:\?|$)/;
  var BUFFER_KEY = "__xarchiveGraphqlBuffer";
  var CONTEXT_KEY = "__xarchiveGraphqlContext";
  var MAX_BUFFERED = 40;

  // Temporary soft rate-limit for direct GraphQL cursor pagination (Option A).
  // Publicly observed X internal GraphQL (`UserTweets` / `UserMedia`) rolling
  // limit is ~500 requests per 15-minute window per user-context (`auth_token`
  // + `ct0`), and `gallery-dl` recommends `sleep-request: 2.0`s (~30 req/min).
  // We stay well below those thresholds and fall back to DOM scroll on 429 or
  // low `x-rate-limit-remaining`.
  var SOFT_MIN_INTERVAL_MS = 1500;
  var SOFT_JITTER_MS = 500;
  var SOFT_MAX_PER_MINUTE = 30;
  var SOFT_MAX_PER_15MIN = 300;
  var SOFT_MIN_RATE_LIMIT_REMAINING = 5;
  var ONE_MINUTE_MS = 60 * 1000;
  var FIFTEEN_MINUTES_MS = 15 * 60 * 1000;
  var requestTimestamps = [];
  var lastDirectFetchAt = 0;

  if (!Array.isArray(window[BUFFER_KEY])) {
    window[BUFFER_KEY] = [];
  }
  if (!window[CONTEXT_KEY] || typeof window[CONTEXT_KEY] !== "object") {
    window[CONTEXT_KEY] = {
      operation: null,
      url: null,
      headers: {},
      nextCursor: null,
      seenCursors: {},
    };
  }

  function matchOperation(url) {
    if (typeof url !== "string") return null;
    var match = url.match(TARGET_OPERATIONS);
    return match ? match[1] : null;
  }

  function normalizeHeaders(rawHeaders) {
    var result = {};
    if (!rawHeaders) return result;
    if (typeof Headers !== "undefined" && rawHeaders instanceof Headers) {
      rawHeaders.forEach(function (value, key) {
        if (key && value !== undefined && value !== null) {
          result[String(key).toLowerCase()] = String(value);
        }
      });
      return result;
    }
    if (Array.isArray(rawHeaders)) {
      for (var i = 0; i < rawHeaders.length; i += 1) {
        var pair = rawHeaders[i];
        if (Array.isArray(pair) && pair[0] && pair[1] !== undefined) {
          result[String(pair[0]).toLowerCase()] = String(pair[1]);
        }
      }
      return result;
    }
    if (typeof rawHeaders === "object") {
      var keys = Object.keys(rawHeaders);
      for (var j = 0; j < keys.length; j += 1) {
        var key = keys[j];
        if (rawHeaders[key] !== undefined && rawHeaders[key] !== null) {
          result[String(key).toLowerCase()] = String(rawHeaders[key]);
        }
      }
    }
    return result;
  }

  function mergeHeaders(base, extra) {
    var out = {};
    var sources = [base, extra];
    for (var s = 0; s < sources.length; s += 1) {
      var src = sources[s];
      if (!src || typeof src !== "object") continue;
      var keys = Object.keys(src);
      for (var i = 0; i < keys.length; i += 1) {
        out[keys[i]] = src[keys[i]];
      }
    }
    return out;
  }

  function extractBottomCursor(payload) {
    try {
      var userResult = payload && payload.data && payload.data.user && payload.data.user.result;
      if (userResult && userResult.result) userResult = userResult.result;
      var bookmarkTimeline =
        (payload && payload.data && payload.data.bookmark_timeline_v2 && payload.data.bookmark_timeline_v2.timeline) ||
        (payload && payload.data && payload.data.bookmark_timeline && payload.data.bookmark_timeline.timeline) ||
        null;
      var instructions =
        (userResult && userResult.timeline_v2 && userResult.timeline_v2.timeline && userResult.timeline_v2.timeline.instructions) ||
        (userResult && userResult.timeline && userResult.timeline.timeline && userResult.timeline.timeline.instructions) ||
        (bookmarkTimeline && bookmarkTimeline.instructions) ||
        [];
      if (!Array.isArray(instructions)) return null;
      for (var i = 0; i < instructions.length; i += 1) {
        var inst = instructions[i];
        if (!inst || typeof inst !== "object") continue;
        if (inst.type === "TimelineAddEntries" && Array.isArray(inst.entries)) {
          for (var j = 0; j < inst.entries.length; j += 1) {
            var content = inst.entries[j] && inst.entries[j].content;
            if (
              content &&
              (content.entryType === "TimelineTimelineCursor" || content.__typename === "TimelineTimelineCursor") &&
              content.cursorType === "Bottom" &&
              typeof content.value === "string" &&
              content.value
            ) {
              return content.value;
            }
          }
        }
        if (
          inst.type === "TimelineReplaceEntry" &&
          inst.entry &&
          inst.entry.content &&
          inst.entry.content.cursorType === "Bottom" &&
          typeof inst.entry.content.value === "string" &&
          inst.entry.content.value
        ) {
          return inst.entry.content.value;
        }
      }
    } catch {
      // Ignore malformed cursor shapes.
    }
    return null;
  }

  function saveRequestTemplate(operation, url, headers) {
    if (!operation || !url) return;
    var ctx = window[CONTEXT_KEY];
    if (!ctx || typeof ctx !== "object") return;
    if (ctx.url !== url) {
      ctx.seenCursors = {};
    }
    ctx.operation = operation;
    ctx.url = url;
    if (headers && Object.keys(headers).length > 0) {
      ctx.headers = mergeHeaders(ctx.headers, headers);
    }
  }

  function emitPayload(operation, payload) {
    try {
      window.postMessage(
        {
          source: "xarchive-page-interceptor",
          type: "graphql_timeline",
          operation: operation,
          payload: payload,
        },
        window.location.origin,
      );
    } catch {
      // Ignore cross-origin or serialization errors on unrelated frames.
    }
  }

  function postTimelinePayload(operation, payload) {
    if (!operation || !payload || typeof payload !== "object") return;
    var ctx = window[CONTEXT_KEY];
    if (ctx && typeof ctx === "object") {
      var nextCursor = extractBottomCursor(payload);
      if (nextCursor && !ctx.seenCursors[nextCursor]) {
        ctx.nextCursor = nextCursor;
      } else {
        ctx.nextCursor = null;
      }
    }
    var buffer = window[BUFFER_KEY];
    if (Array.isArray(buffer)) {
      buffer.push({ operation: operation, payload: payload });
      if (buffer.length > MAX_BUFFERED) {
        buffer.splice(0, buffer.length - MAX_BUFFERED);
      }
    }
    emitPayload(operation, payload);
  }

  function pruneRequestTimestamps(now) {
    var cutoff = now - FIFTEEN_MINUTES_MS;
    while (requestTimestamps.length > 0 && requestTimestamps[0] < cutoff) {
      requestTimestamps.shift();
    }
  }

  function checkSoftRateLimit(now) {
    pruneRequestTimestamps(now);
    if (requestTimestamps.length >= SOFT_MAX_PER_15MIN) {
      return "soft_limit_15m";
    }
    var minuteCutoff = now - ONE_MINUTE_MS;
    var inLastMinute = 0;
    for (var i = requestTimestamps.length - 1; i >= 0; i -= 1) {
      if (requestTimestamps[i] >= minuteCutoff) {
        inLastMinute += 1;
      } else {
        break;
      }
    }
    if (inLastMinute >= SOFT_MAX_PER_MINUTE) {
      return "soft_limit_1m";
    }
    return null;
  }

  function buildCursorUrl(templateUrl, cursor) {
    var parsed = new URL(templateUrl, window.location.origin);
    var rawVariables = parsed.searchParams.get("variables");
    if (!rawVariables) return null;
    var variables = JSON.parse(rawVariables);
    if (!variables || typeof variables !== "object") return null;
    variables.cursor = cursor;
    parsed.searchParams.set("variables", JSON.stringify(variables));
    return parsed.toString();
  }

  function replyNextPage(requestId, payload) {
    try {
      window.postMessage(
        mergeHeaders(
          {
            source: "xarchive-page-interceptor",
            type: "graphql_next_page_result",
            requestId: requestId,
          },
          payload,
        ),
        window.location.origin,
      );
    } catch {
      // Ignore serialization errors.
    }
  }

  var rawFetch = typeof window.fetch === "function" ? window.fetch : null;

  function handleFetchNextPage(requestId) {
    var ctx = window[CONTEXT_KEY];
    if (!rawFetch || !ctx || !ctx.url || !ctx.operation || !ctx.nextCursor) {
      replyNextPage(requestId, { ok: false, fallbackToScroll: true, reason: "no_cursor" });
      return;
    }
    var now = Date.now();
    var limitReason = checkSoftRateLimit(now);
    if (limitReason) {
      replyNextPage(requestId, { ok: false, fallbackToScroll: true, reason: limitReason });
      return;
    }
    var cursor = ctx.nextCursor;
    var nextUrl = null;
    try {
      nextUrl = buildCursorUrl(ctx.url, cursor);
    } catch {
      nextUrl = null;
    }
    if (!nextUrl) {
      replyNextPage(requestId, { ok: false, fallbackToScroll: true, reason: "invalid_template" });
      return;
    }
    ctx.seenCursors[cursor] = true;
    ctx.nextCursor = null;

    var elapsed = now - lastDirectFetchAt;
    var targetDelay = SOFT_MIN_INTERVAL_MS + Math.floor(Math.random() * SOFT_JITTER_MS);
    var waitMs = elapsed < targetDelay ? targetDelay - elapsed : 0;

    setTimeout(function () {
      var sentAt = Date.now();
      var postLimit = checkSoftRateLimit(sentAt);
      if (postLimit) {
        replyNextPage(requestId, { ok: false, fallbackToScroll: true, reason: postLimit });
        return;
      }
      lastDirectFetchAt = sentAt;
      requestTimestamps.push(sentAt);
      var reqHeaders = mergeHeaders({}, ctx.headers);
      delete reqHeaders["content-length"];
      rawFetch(nextUrl, {
        method: "GET",
        headers: reqHeaders,
        credentials: "include",
      })
        .then(function (response) {
          if (!response || !response.ok) {
            var status = response ? response.status : 0;
            replyNextPage(requestId, {
              ok: false,
              status: status,
              fallbackToScroll: true,
              reason: status === 429 ? "http_429" : "http_error",
            });
            return;
          }
          var remainingHeader = response.headers && typeof response.headers.get === "function"
            ? response.headers.get("x-rate-limit-remaining")
            : null;
          var remaining = remainingHeader !== null ? Number(remainingHeader) : NaN;
          response
            .json()
            .then(function (payload) {
              postTimelinePayload(ctx.operation, payload);
              var nearLimit = Number.isFinite(remaining) && remaining <= SOFT_MIN_RATE_LIMIT_REMAINING;
              replyNextPage(requestId, {
                ok: true,
                hasNextCursor: Boolean(ctx.nextCursor) && !nearLimit,
                rateLimitRemaining: Number.isFinite(remaining) ? remaining : null,
                nearRateLimit: nearLimit,
              });
            })
            .catch(function () {
              replyNextPage(requestId, { ok: false, fallbackToScroll: true, reason: "parse_error" });
            });
        })
        .catch(function () {
          replyNextPage(requestId, { ok: false, fallbackToScroll: true, reason: "network_error" });
        });
    }, waitMs);
  }

  window.addEventListener("message", function (event) {
    if (event.source !== window || event.origin !== window.location.origin) return;
    if (!event.data || event.data.source !== "xarchive-content") return;
    if (event.data.type === "xarchive-flush-graphql-buffer") {
      var buffer = window[BUFFER_KEY];
      if (!Array.isArray(buffer) || buffer.length === 0) return;
      for (var i = 0; i < buffer.length; i += 1) {
        emitPayload(buffer[i].operation, buffer[i].payload);
      }
      return;
    }
    if (event.data.type === "xarchive-fetch-next-page") {
      handleFetchNextPage(event.data.requestId);
    }
  });

  if (rawFetch) {
    window.fetch = function (input, init) {
      var url = typeof input === "string" ? input : input && input.url ? input.url : "";
      var operation = matchOperation(url);
      if (operation) {
        var reqHeaders = mergeHeaders(
          input && typeof input === "object" && input.headers ? normalizeHeaders(input.headers) : null,
          init && init.headers ? normalizeHeaders(init.headers) : null,
        );
        saveRequestTemplate(operation, url, reqHeaders);
      }
      var promise = rawFetch.apply(this, arguments);
      if (operation && promise && typeof promise.then === "function") {
        promise.then(function (response) {
          if (!response || !response.ok || typeof response.clone !== "function") return;
          response
            .clone()
            .json()
            .then(function (payload) {
              postTimelinePayload(operation, payload);
            })
            .catch(function () {});
        }).catch(function () {});
      }
      return promise;
    };
  }

  if (typeof window.XMLHttpRequest === "function") {
    var originalOpen = window.XMLHttpRequest.prototype.open;
    var originalSetHeader = window.XMLHttpRequest.prototype.setRequestHeader;
    var originalSend = window.XMLHttpRequest.prototype.send;
    window.XMLHttpRequest.prototype.open = function (method, url) {
      var urlStr = typeof url === "string" ? url : String(url || "");
      this.__xarchiveOperation = matchOperation(urlStr);
      this.__xarchiveUrl = urlStr;
      this.__xarchiveHeaders = {};
      return originalOpen.apply(this, arguments);
    };
    window.XMLHttpRequest.prototype.setRequestHeader = function (name, value) {
      if (this.__xarchiveOperation && name) {
        if (!this.__xarchiveHeaders) this.__xarchiveHeaders = {};
        this.__xarchiveHeaders[String(name).toLowerCase()] = String(value);
      }
      return originalSetHeader.apply(this, arguments);
    };
    window.XMLHttpRequest.prototype.send = function () {
      if (this.__xarchiveOperation) {
        saveRequestTemplate(this.__xarchiveOperation, this.__xarchiveUrl, this.__xarchiveHeaders);
      }
      if (this.__xarchiveOperation && !this.__xarchiveListenerBound) {
        this.__xarchiveListenerBound = true;
        this.addEventListener("load", function () {
          if (this.status < 200 || this.status >= 300) return;
          try {
            var text = typeof this.responseText === "string" ? this.responseText : "";
            if (!text) return;
            postTimelinePayload(this.__xarchiveOperation, JSON.parse(text));
          } catch {
            // Ignore malformed JSON responses.
          }
        });
      }
      return originalSend.apply(this, arguments);
    };
  }
})();
