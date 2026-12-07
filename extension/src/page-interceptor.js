(function () {
  if (typeof window === "undefined" || window.__xarchivePageInterceptorInstalled) return;
  window.__xarchivePageInterceptorInstalled = true;

  var TARGET_OPERATIONS = /\/graphql\/[^/]+\/(UserTweets|UserTweetsAndReplies|UserMedia)(?:\?|$)/;
  var BUFFER_KEY = "__xarchiveGraphqlBuffer";
  var MAX_BUFFERED = 40;
  if (!Array.isArray(window[BUFFER_KEY])) {
    window[BUFFER_KEY] = [];
  }

  function matchOperation(url) {
    if (typeof url !== "string") return null;
    var match = url.match(TARGET_OPERATIONS);
    return match ? match[1] : null;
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
    var buffer = window[BUFFER_KEY];
    if (Array.isArray(buffer)) {
      buffer.push({ operation: operation, payload: payload });
      if (buffer.length > MAX_BUFFERED) {
        buffer.splice(0, buffer.length - MAX_BUFFERED);
      }
    }
    emitPayload(operation, payload);
  }

  window.addEventListener("message", function (event) {
    if (event.source !== window || event.origin !== window.location.origin) return;
    if (!event.data || event.data.source !== "xarchive-content" || event.data.type !== "xarchive-flush-graphql-buffer") return;
    var buffer = window[BUFFER_KEY];
    if (!Array.isArray(buffer) || buffer.length === 0) return;
    for (var i = 0; i < buffer.length; i += 1) {
      emitPayload(buffer[i].operation, buffer[i].payload);
    }
  });

  if (typeof window.fetch === "function") {
    var originalFetch = window.fetch;
    window.fetch = function (input, init) {
      var url = typeof input === "string" ? input : input && input.url ? input.url : "";
      var operation = matchOperation(url);
      var promise = originalFetch.apply(this, arguments);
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
    var originalSend = window.XMLHttpRequest.prototype.send;
    window.XMLHttpRequest.prototype.open = function (method, url) {
      this.__xarchiveOperation = matchOperation(typeof url === "string" ? url : String(url || ""));
      return originalOpen.apply(this, arguments);
    };
    window.XMLHttpRequest.prototype.send = function () {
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
