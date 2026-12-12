import test from "node:test";
import assert from "node:assert/strict";
import "../src/dom-extractor.js";
import "../src/graphql-parser.js";
import "../src/button-ui.js";
import "../src/content-core.js";

const { parseGraphqlTimelineEntries, evaluateDiscoveryStop } = globalThis.XArchiveContent;

test("parseGraphqlTimelineEntries extracts pinned, timeline, and repost candidates", () => {
  const payload = {
    data: {
      user: {
        result: {
          timeline_v2: {
            timeline: {
              instructions: [
                {
                  type: "TimelinePinEntry",
                  entry: {
                    content: {
                      itemContent: {
                        tweet_results: {
                          result: {
                            rest_id: "1001",
                            core: {
                              user_results: {
                                result: {
                                  rest_id: "42",
                                  legacy: { screen_name: "slime2078" },
                                },
                              },
                            },
                            legacy: {
                              created_at: "Mon Dec 01 10:00:00 +0000 2025",
                              extended_entities: { media: [{ type: "photo" }] },
                            },
                          },
                        },
                      },
                    },
                  },
                },
                {
                  type: "TimelineAddEntries",
                  entries: [
                    {
                      content: {
                        itemContent: {
                          tweet_results: {
                            result: {
                              __typename: "TweetWithVisibilityResults",
                              tweet: {
                                rest_id: "2002",
                                core: {
                                  user_results: {
                                    result: {
                                      rest_id: "42",
                                      legacy: { screen_name: "slime2078" },
                                    },
                                  },
                                },
                                legacy: {
                                  created_at: "Sun Dec 07 05:00:00 +0000 2026",
                                  extended_entities: { media: [{ type: "photo" }, { type: "video" }] },
                                },
                              },
                            },
                          },
                        },
                      },
                    },
                    {
                      content: {
                        itemContent: {
                          tweet_results: {
                            result: {
                              rest_id: "2003",
                              core: {
                                user_results: {
                                  result: {
                                    rest_id: "42",
                                    legacy: { screen_name: "slime2078" },
                                  },
                                },
                              },
                              legacy: {
                                created_at: "Sat Dec 06 12:00:00 +0000 2026",
                                retweeted_status_result: {
                                  result: {
                                    rest_id: "999",
                                    legacy: { entities: { media: [{ type: "photo" }] } },
                                  },
                                },
                              },
                            },
                          },
                        },
                      },
                    },
                  ],
                },
              ],
            },
          },
        },
      },
    },
  };

  const entries = parseGraphqlTimelineEntries(payload);
  assert.equal(entries.length, 3);
  assert.deepEqual(entries[0], {
    tweet_id: "1001",
    url: "https://x.com/slime2078/status/1001",
    created_at: "2025-12-01T10:00:00.000Z",
    tweet_type: "post",
    is_repost: false,
    has_media: true,
    media_count: 1,
    user_id: "42",
    username: "slime2078",
    pinned: true,
    media_kind: "photo",
  });
  assert.equal(entries[1].media_count, 2);
  assert.equal(entries[1].pinned, false);
  assert.equal(entries[2].is_repost, true);
  assert.equal(entries[2].tweet_type, "retweet");
});

test("evaluateDiscoveryStop ignores pinned tweets for since_reached and stops on non-pinned or limit", () => {
  const pinnedOld = { tweet_id: "1", created_at: "2024-01-01T00:00:00.000Z", pinned: true };
  const recent = { tweet_id: "2", created_at: "2026-12-06T00:00:00.000Z", pinned: false };
  const older = { tweet_id: "3", created_at: "2026-12-04T23:59:59.000Z", pinned: false };

  assert.equal(
    evaluateDiscoveryStop({ entries: [pinnedOld, recent], since: "2026-12-05", limit: 10, collectedCount: 2 }),
    null,
  );
  assert.equal(
    evaluateDiscoveryStop({ entries: [pinnedOld, recent, older], since: "2026-12-05", limit: 10, collectedCount: 3 }),
    "since_reached",
  );
  assert.equal(
    evaluateDiscoveryStop({ entries: [recent], since: "2026-12-05", limit: 2, collectedCount: 2 }),
    "limit_reached",
  );
});

test("page-interceptor replays cursor pagination directly and falls back on HTTP 429", async () => {
  const vm = await import("node:vm");
  const fs = await import("node:fs");
  const source = fs.readFileSync(new URL("../src/page-interceptor.js", import.meta.url), "utf8");

  const posted = [];
  const listeners = [];
  const fetchCalls = [];
  let pageCount = 0;

  const page1Payload = {
    data: {
      user: {
        result: {
          timeline_v2: {
            timeline: {
              instructions: [
                {
                  type: "TimelineAddEntries",
                  entries: [
                    {
                      content: {
                        entryType: "TimelineTimelineCursor",
                        cursorType: "Bottom",
                        value: "CURSOR_PAGE_2",
                      },
                    },
                  ],
                },
              ],
            },
          },
        },
      },
    },
  };

  const sandbox = {
    URL,
    Date,
    Math,
    JSON,
    Array,
    Object,
    String,
    Number,
    Boolean,
    setTimeout,
    clearTimeout,
    Headers: globalThis.Headers,
  };
  sandbox.window = sandbox;
  sandbox.location = { origin: "https://x.com" };
  sandbox.addEventListener = (type, fn) => {
    if (type === "message") listeners.push(fn);
  };
  sandbox.postMessage = (data, origin) => {
    posted.push({ data, origin });
  };
  sandbox.fetch = async (url, init) => {
    fetchCalls.push({ url, init });
    pageCount += 1;
    if (pageCount === 1) {
      return {
        ok: true,
        status: 200,
        headers: new Headers({ "x-rate-limit-remaining": "480" }),
        clone() {
          return this;
        },
        async json() {
          return page1Payload;
        },
      };
    }
    return {
      ok: false,
      status: 429,
      headers: new Headers({ "x-rate-limit-remaining": "0" }),
      clone() {
        return this;
      },
      async json() {
        return {};
      },
    };
  };

  const vmWindow = vm.runInNewContext(`${source}\n;window;`, sandbox);

  // Initial page load intercepted by X's own fetch
  await sandbox.fetch(
    "https://x.com/i/api/graphql/abc123/UserTweets?variables=%7B%22userId%22%3A%2242%22%2C%22count%22%3A20%7D",
    { headers: { authorization: "Bearer token", "x-csrf-token": "ct0" } },
  );
  await new Promise((r) => setTimeout(r, 20));
  assert.equal(sandbox.__xarchiveGraphqlContext.nextCursor, "CURSOR_PAGE_2");

  // Direct cursor pagination without DOM scroll (first direct call waits ~0ms because lastDirectFetchAt === 0)
  for (const fn of listeners) {
    fn({
      source: vmWindow,
      origin: "https://x.com",
      data: { source: "xarchive-content", type: "xarchive-fetch-next-page", requestId: "req-429" },
    });
  }
  await new Promise((r) => setTimeout(r, 40));

  assert.equal(fetchCalls.length, 2, `posted=${JSON.stringify(posted)}`);
  const replayedUrl = new URL(fetchCalls[1].url);
  assert.equal(JSON.parse(replayedUrl.searchParams.get("variables")).cursor, "CURSOR_PAGE_2");
  const reply = posted.find((item) => item.data?.type === "graphql_next_page_result");
  assert.equal(reply?.data?.ok, false);
  assert.equal(reply?.data?.status, 429);
  assert.equal(reply?.data?.fallbackToScroll, true);
});

test("extractDomTimelineCandidates extracts media-grid tiles on /media without article elements", () => {
  const { extractDomTimelineCandidates } = globalThis.XArchiveContent;
  const mediaLink = {
    href: "https://x.com/slime2078/status/2129721800481525977/photo/1",
    getAttribute: (name) => (name === "href" ? "/slime2078/status/2129721800481525977/photo/1" : null),
    querySelector: (sel) => (sel.includes("img") ? { tagName: "IMG" } : null),
  };
  const foreignLink = {
    href: "https://x.com/otheruser/status/9999999999999999999/photo/1",
    getAttribute: (name) => (name === "href" ? "/otheruser/status/9999999999999999999/photo/1" : null),
    querySelector: (sel) => (sel.includes("img") ? { tagName: "IMG" } : null),
  };
  const fakeRoot = {
    querySelectorAll(selector) {
      if (selector.includes("article")) return [];
      if (selector.includes("/status/")) return [mediaLink, foreignLink];
      return [];
    },
  };
  const candidates = extractDomTimelineCandidates(fakeRoot, "slime2078");
  assert.equal(candidates.length, 1);
  assert.equal(candidates[0].tweet_id, "2129721800481525977");
  assert.equal(candidates[0].username, "slime2078");
  assert.equal(candidates[0].has_media, true);
  assert.ok(typeof candidates[0].created_at === "string" && candidates[0].created_at.endsWith("Z"));
});

test("installArchiveButtons injects overlay download button on /media tiles and prevents lightbox navigation", () => {
  const { installArchiveButtons } = globalThis.XArchiveContent;
  const appended = [];
  const attrs = new Map();
  let archivedTweet = null;
  let prevented = false;
  let stopped = false;

  const container = {
    style: { position: "static" },
    setAttribute: (k, v) => attrs.set(k, v),
    hasAttribute: (k) => attrs.has(k),
    querySelector: () => null,
    append: (el) => appended.push(el),
  };
  const mediaLink = {
    href: "https://x.com/slime2078/status/2129721800481525977/photo/1",
    parentElement: container,
    getAttribute: (name) => (name === "href" ? "/slime2078/status/2129721800481525977/photo/1" : null),
    querySelector: (sel) => (sel.includes("img") ? { tagName: "IMG" } : null),
    closest: () => null,
  };
  const fakeDoc = {
    createElement: () => {
      const listeners = {};
      const btnAttrs = new Map();
      const children = [];
      return {
        style: {},
        dataset: {},
        setAttribute: (k, v) => btnAttrs.set(k, v),
        getAttribute: (k) => btnAttrs.get(k) ?? null,
        hasAttribute: (k) => btnAttrs.has(k),
        append: (...nodes) => children.push(...nodes),
        querySelector: () => null,
        addEventListener: (ev, fn) => { listeners[ev] = fn; },
        clickWith: (ev) => listeners.click?.(ev),
      };
    },
  };
  const fakeRoot = {
    ownerDocument: fakeDoc,
    querySelectorAll(selector) {
      if (selector.includes("article")) return [];
      if (selector.includes("/status/")) return [mediaLink];
      return [];
    },
  };

  const count = installArchiveButtons(fakeRoot, (tweet) => {
    archivedTweet = tweet;
  });
  assert.equal(count, 1);
  assert.equal(appended.length, 1);
  assert.equal(container.style.position, "relative");
  assert.equal(attrs.get("data-xarchive-archive"), "2129721800481525977");
  assert.equal(appended[0].getAttribute("data-xarchive-media-button"), "true");

  appended[0].clickWith({
    preventDefault: () => { prevented = true; },
    stopPropagation: () => { stopped = true; },
  });
  assert.equal(prevented, true);
  assert.equal(stopped, true);
  assert.equal(archivedTweet?.tweet_id, "2129721800481525977");
  assert.equal(archivedTweet?.username, "slime2078");
  assert.ok(archivedTweet?.created_at?.endsWith("Z"));
});

test("extractAccountProfile recognizes /i/bookmarks and /<user>/likes virtual batch sources", () => {
  const { extractAccountProfile } = globalThis.XArchiveContent;
  assert.deepEqual(extractAccountProfile("https://x.com/i/bookmarks"), {
    username: "bookmarks",
    profile_url: "https://x.com/i/bookmarks",
    is_bookmarks: true,
  });
  assert.deepEqual(extractAccountProfile("https://x.com/alice/likes"), {
    username: "likes",
    profile_url: "https://x.com/alice/likes",
    is_likes: true,
  });
  assert.deepEqual(extractAccountProfile("https://x.com/i/likes"), {
    username: "likes",
    profile_url: "https://x.com/i/likes",
    is_likes: true,
  });
});

test("parseGraphqlTimelineEntries extracts candidates from bookmark_timeline_v2", () => {
  const payload = {
    data: {
      bookmark_timeline_v2: {
        timeline: {
          instructions: [
            {
              type: "TimelineAddEntries",
              entries: [
                {
                  content: {
                    itemContent: {
                      tweet_results: {
                        result: {
                          rest_id: "3003",
                          core: {
                            user_results: {
                              result: {
                                rest_id: "99",
                                legacy: { screen_name: "nasa", name: "NASA" },
                              },
                            },
                          },
                          legacy: {
                            full_text: "Hello from bookmarks",
                            created_at: "Fri Dec 11 08:00:00 +0000 2026",
                            extended_entities: {
                              media: [{ id_str: "m1", type: "photo", media_url_https: "https://pbs.twimg.com/media/abc.jpg" }],
                            },
                          },
                        },
                      },
                    },
                  },
                },
              ],
            },
          ],
        },
      },
    },
  };
  const entries = parseGraphqlTimelineEntries(payload);
  assert.equal(entries.length, 1);
  assert.equal(entries[0].tweet_id, "3003");
  assert.equal(entries[0].username, "nasa");
  assert.equal(entries[0].display_name, "NASA");
  assert.equal(entries[0].text, "Hello from bookmarks");
  assert.equal(entries[0].media_kind, "photo");
  assert.equal(entries[0].media_urls.length, 1);
});
