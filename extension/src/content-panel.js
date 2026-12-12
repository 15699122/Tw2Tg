(function (global) {
  if (typeof document === "undefined" && typeof global.XArchiveContentPanel !== "undefined") return;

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
      const isRepost = Boolean(item?.isRepost ?? tweet?.isRepost ?? tweet?.is_repost);
      if (excludeReposts && isRepost) return false;
      if (skipComplete && item?.state === "complete") return false;
      const mediaKind = options.mediaKind || "all";
      if (mediaKind !== "all") {
        const itemKind = item?.mediaKind || tweet?.mediaKind || "text";
        if (itemKind !== mediaKind) return false;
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
      deselectIds,
      clearSelection,
      clearExcluded,
      getSelectedTweets: () => [...selected.values()],
      isSelected: (id) => selected.has(id),
      isExcluded: (id) => excluded.has(id),
      counts: () => ({ selected: selected.size, excluded: excluded.size }),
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
          dangerBg: "rgba(255, 133, 128, 0.14)",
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
          dangerBg: "rgba(180, 35, 24, 0.08)",
          shadow: "0 12px 32px rgba(9, 9, 11, 0.12)",
        };
  }

  function mountFloatingPanel(options = {}) {
    if (typeof document === "undefined" || !document.body) return null;
    if (document.getElementById("xarchive-floating-root")) return null;

    const getItems = options.getVisibleItems || (() => []);
    const onPushSelected = options.onPushSelected || (async () => ({ ok: 0, fail: 0, succeededIds: [] }));
    const onAccountBatch = options.onAccountBatch || (async () => {});
    const getProfile = options.getProfile || (() => null);
    const getActiveDiscovery = options.getActiveDiscovery || (() => null);
    const onStopDiscovery = options.onStopDiscovery || (() => {});
    const isDark = options.isDark || (() => false);
    const scrollStep = options.scrollStep || (() => {
      if (typeof window !== "undefined") {
        window.scrollBy?.(0, Math.round((window.innerHeight || 800) * 0.85));
      }
    });

    const store = createSelectionStore();
    let mode = "off"; // "off" | "select" | "exclude"
    let panelOpen = false;
    let excludeReposts = true;
    let mediaKind = "all"; // "all" | "photo" | "video"
    let sincePreset = "all"; // "all" | "7" | "30"
    let limitPreset = 0; // 0 | 20 | 50 | 100
    let autoScrolling = false;
    let autoScrollTimer = null;
    let autoScrollIdleTicks = 0;
    let autoScrollLastCount = 0;
    let pushing = false;
    let statusMessage = "";

    function currentFilterOptions() {
      const days = sincePreset === "7" ? 7 : sincePreset === "30" ? 30 : 0;
      return {
        excludeReposts,
        skipComplete: true,
        mediaKind,
        sinceDate: days > 0 ? formatSinceDateOffset(days) : "",
        limit: limitPreset,
      };
    }

    function stopAutoScroll(reason = "") {
      if (autoScrollTimer) {
        clearInterval(autoScrollTimer);
        autoScrollTimer = null;
      }
      autoScrolling = false;
      autoScrollIdleTicks = 0;
      if (reason) statusMessage = reason;
    }

    function startAutoScroll() {
      if (autoScrolling) return;
      autoScrolling = true;
      autoScrollIdleTicks = 0;
      autoScrollLastCount = getItems().length;
      const initialAdded = store.selectAllVisible(getItems(), currentFilterOptions());
      syncItemHighlights();
      statusMessage = `自动滚动收集中… 已选 ${store.counts().selected} 条（本次 +${initialAdded}）`;
      autoScrollTimer = setInterval(() => {
        if (!autoScrolling) return;
        scrollStep();
        const items = getItems();
        const filterOpts = currentFilterOptions();
        store.selectAllVisible(items, filterOpts);
        syncItemHighlights();
        const { selected } = store.counts();
        if (limitPreset > 0 && selected >= limitPreset) {
          stopAutoScroll(`已达到上限 ${limitPreset} 条，停止自动滚动`);
          render();
          return;
        }
        if (items.length <= autoScrollLastCount) {
          autoScrollIdleTicks += 1;
        } else {
          autoScrollIdleTicks = 0;
          autoScrollLastCount = items.length;
        }
        if (autoScrollIdleTicks >= 4) {
          stopAutoScroll(`已无更多新内容，共选中 ${selected} 条`);
          render();
          return;
        }
        statusMessage = `滚动收集中… 可见 ${items.length} · 已选 ${selected}`;
        render();
      }, 1100);
    }

    const host = document.createElement("div");
    host.id = "xarchive-floating-root";
    host.style.cssText = "position:fixed;right:14px;top:42%;z-index:99999;font-family:-apple-system,BlinkMacSystemFont,'Segoe UI',sans-serif";

    const dockBtn = document.createElement("button");
    dockBtn.type = "button";
    dockBtn.setAttribute("aria-label", "打开 XArchive 批量助手");
    dockBtn.style.cssText = "display:inline-flex;align-items:center;gap:6px;height:36px;padding:0 12px;border-radius:9999px;cursor:pointer;font:600 12px/1 -apple-system,BlinkMacSystemFont,'Segoe UI',sans-serif;backdrop-filter:blur(8px);transition:transform .12s ease,background-color .15s ease";

    const panel = document.createElement("section");
    panel.setAttribute("aria-label", "XArchive 批量助手");
    panel.style.cssText = "display:none;position:fixed;right:14px;bottom:72px;width:316px;border-radius:8px;padding:0;overflow:hidden;backdrop-filter:blur(12px);box-sizing:border-box";

    host.append(dockBtn, panel);
    (document.documentElement || document.body).append(host);

    function syncItemHighlights() {
      for (const item of getItems()) {
        const el = item?.element;
        const id = item?.tweet?.tweet_id;
        if (!el?.style || !id) continue;
        if (store.isExcluded(id)) {
          el.style.outline = "2px dashed #b42318";
          el.style.outlineOffset = "-2px";
          el.style.opacity = "0.52";
        } else if (store.isSelected(id)) {
          el.style.outline = "2px solid #2e6f59";
          el.style.outlineOffset = "-2px";
          el.style.opacity = "1";
        } else {
          el.style.outline = "";
          el.style.outlineOffset = "";
          el.style.opacity = "";
        }
      }
    }

    let lastRenderKey = "";
    function render(force = false) {
      const dark = Boolean(isDark(host));
      const t = themeTokens(dark);
      const { selected, excluded } = store.counts();
      const visible = getItems();
      const profile = getProfile();
      const discovery = getActiveDiscovery();
      const renderKey = `${dark}|${panelOpen}|${mode}|${excludeReposts}|${mediaKind}|${sincePreset}|${limitPreset}|${autoScrolling}|${pushing}|${statusMessage}|${visible.length}|${selected}|${excluded}|${profile?.username || ""}|${discovery?.batchId || ""}|${discovery?.sentCount || 0}|${Boolean(discovery?.stoppedByUser)}`;
      if (!force && renderKey === lastRenderKey) return;
      lastRenderKey = renderKey;

      dockBtn.style.background = t.bg;
      dockBtn.style.color = t.text;
      dockBtn.style.border = `1px solid ${t.border}`;
      dockBtn.style.boxShadow = t.shadow;
      dockBtn.textContent = discovery
        ? `XArchive · 发现中 (${discovery.sentCount})`
        : selected > 0
          ? `XArchive · 已选 ${selected}`
          : mode === "select"
            ? "XArchive · 多选中"
            : mode === "exclude"
              ? "XArchive · 排除中"
              : "XArchive 助手";

      panel.style.display = panelOpen ? "block" : "none";
      panel.style.background = t.bg;
      panel.style.color = t.text;
      panel.style.border = `1px solid ${t.border}`;
      panel.style.boxShadow = t.shadow;

      const outlineBtnStyle = (active = false, danger = false) =>
        `display:inline-flex;align-items:center;justify-content:center;gap:5px;text-align:center;height:32px;padding:0 10px;border-radius:6px;font:500 12px/1 -apple-system,BlinkMacSystemFont,'Segoe UI',sans-serif;cursor:pointer;border:1px solid ${
          active ? (danger ? t.danger : t.primary) : t.border
        };background:${
          active ? (danger ? t.dangerBg : t.surface) : t.btnBg
        };color:${active ? (danger ? t.danger : t.text) : t.text};box-sizing:border-box`;

      const ghostBtnStyle = () =>
        `display:inline-flex;align-items:center;justify-content:center;gap:5px;text-align:center;height:32px;padding:0 10px;border-radius:6px;font:500 12px/1 -apple-system,BlinkMacSystemFont,'Segoe UI',sans-serif;cursor:pointer;border:1px solid transparent;background:transparent;color:${t.muted};box-sizing:border-box`;

      if (!panelOpen) return;
      panel.innerHTML = "";

      const header = document.createElement("div");
      header.style.cssText = `display:flex;align-items:center;justify-content:space-between;padding:11px 14px;border-bottom:1px solid ${t.border}`;
      const title = document.createElement("div");
      const profileLabel = profile
        ? profile.is_bookmarks || profile.username === "bookmarks"
          ? "书签 (@bookmarks) · 当前页直接抓取"
          : profile.is_likes || profile.username === "likes"
            ? "喜欢 (@likes) · 当前页直接抓取"
            : `@${profile.username} · 当前页直接抓取`
        : "当前页面流";
      title.innerHTML = `<div style="font-size:13px;font-weight:600;line-height:1.25;color:${t.text}">XArchive 批量助手</div><div style="font-size:11px;color:${t.muted};margin-top:2px;line-height:1.2">${profileLabel}</div>`;
      const closeBtn = document.createElement("button");
      closeBtn.type = "button";
      closeBtn.textContent = "×";
      closeBtn.setAttribute("aria-label", "关闭面板");
      closeBtn.style.cssText = `display:inline-flex;align-items:center;justify-content:center;width:26px;height:26px;border-radius:6px;border:none;background:transparent;color:${t.muted};cursor:pointer;font-size:16px;line-height:1`;
      closeBtn.addEventListener("click", () => {
        panelOpen = false;
        render();
      });
      header.append(title, closeBtn);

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
      modeRow.style.cssText = `display:grid;grid-template-columns:1fr 1fr;gap:2px;padding:2px;border-radius:6px;background:${t.track}`;
      const segModeStyle = (active, danger = false) =>
        `display:inline-flex;align-items:center;justify-content:center;text-align:center;height:28px;padding:0 8px;border-radius:5px;border:none;font:500 12px/1 -apple-system,BlinkMacSystemFont,'Segoe UI',sans-serif;cursor:pointer;background:${
          active ? (danger ? t.dangerBg : t.segmentActive) : "transparent"
        };color:${active ? (danger ? t.danger : t.text) : t.muted};box-shadow:${
          active && !danger ? "0 1px 2px rgba(0,0,0,0.08)" : "none"
        }`;

      const selectModeBtn = document.createElement("button");
      selectModeBtn.type = "button";
      selectModeBtn.textContent = mode === "select" ? "退出手动选择" : "手动选择作品";
      selectModeBtn.style.cssText = segModeStyle(mode === "select");
      selectModeBtn.addEventListener("click", () => {
        mode = mode === "select" ? "off" : "select";
        statusMessage = mode === "select" ? "点击页面推文或图片即可多选" : "";
        render();
      });

      const excludeModeBtn = document.createElement("button");
      excludeModeBtn.type = "button";
      excludeModeBtn.textContent = mode === "exclude" ? "退出手动排除" : "手动排除作品";
      excludeModeBtn.style.cssText = segModeStyle(mode === "exclude", true);
      excludeModeBtn.addEventListener("click", () => {
        mode = mode === "exclude" ? "off" : "exclude";
        statusMessage = mode === "exclude" ? "点击页面推文或图片即可标记排除" : "";
        render();
      });
      modeRow.append(selectModeBtn, excludeModeBtn);

      const filterBox = document.createElement("div");
      filterBox.style.cssText = `padding:8px 10px;border-radius:8px;border:1px solid ${t.border};display:flex;flex-direction:column;gap:6px`;

      const makeSegmentedRow = (labelText, items, currentValue, onSelect) => {
        const row = document.createElement("div");
        row.style.cssText = "display:flex;align-items:center;gap:8px";
        const lbl = document.createElement("span");
        lbl.style.cssText = `width:32px;flex:none;font-size:12px;color:${t.muted}`;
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
            render();
          });
          group.append(b);
        }
        row.append(lbl, group);
        return row;
      };

      filterBox.append(
        makeSegmentedRow(
          "媒体",
          [
            { label: "全部", value: "all" },
            { label: "图片", value: "photo" },
            { label: "视频", value: "video" },
          ],
          mediaKind,
          (v) => {
            mediaKind = v;
          },
        ),
        makeSegmentedRow(
          "时间",
          [
            { label: "不限", value: "all" },
            { label: "近7天", value: "7" },
            { label: "近30天", value: "30" },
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
      );

      const filterToggleBtn = document.createElement("button");
      filterToggleBtn.type = "button";
      filterToggleBtn.setAttribute("role", "checkbox");
      filterToggleBtn.setAttribute("aria-checked", String(excludeReposts));
      filterToggleBtn.style.cssText = `display:flex;align-items:center;gap:7px;padding:3px 0 0;border:none;background:transparent;font:400 11px/1.3 -apple-system,BlinkMacSystemFont,'Segoe UI',sans-serif;color:${t.muted};cursor:pointer;text-align:left`;
      const checkBox = document.createElement("span");
      checkBox.setAttribute("aria-hidden", "true");
      checkBox.style.cssText = `display:inline-flex;align-items:center;justify-content:center;width:14px;height:14px;border-radius:4px;flex:none;border:1px solid ${
        excludeReposts ? t.primary : t.border
      };background:${excludeReposts ? t.primary : "transparent"};color:${t.primaryText}`;
      checkBox.innerHTML = excludeReposts
        ? '<svg width="10" height="10" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="3.2" stroke-linecap="round" stroke-linejoin="round"><polyline points="20 6 9 17 4 12"/></svg>'
        : "";
      filterToggleBtn.append(checkBox, document.createTextNode("全选/滚动时跳过转帖与已归档"));
      filterToggleBtn.addEventListener("click", () => {
        excludeReposts = !excludeReposts;
        render();
      });
      filterBox.append(filterToggleBtn);

      const quickRow = document.createElement("div");
      quickRow.style.cssText = "display:grid;grid-template-columns:1fr 1fr;gap:6px";
      const selectAllBtn = document.createElement("button");
      selectAllBtn.type = "button";
      selectAllBtn.textContent = "全选筛选结果";
      selectAllBtn.style.cssText = outlineBtnStyle(false);
      selectAllBtn.addEventListener("click", () => {
        const added = store.selectAllVisible(getItems(), currentFilterOptions());
        statusMessage = `按条件新增选中 ${added} 条可见项`;
        syncItemHighlights();
        render();
      });

      const clearBtn = document.createElement("button");
      clearBtn.type = "button";
      clearBtn.textContent = "清空选择/排除";
      clearBtn.style.cssText = ghostBtnStyle();
      clearBtn.addEventListener("click", () => {
        stopAutoScroll();
        store.clearSelection();
        store.clearExcluded();
        statusMessage = "已清空选择与排除标记";
        syncItemHighlights();
        render();
      });
      quickRow.append(selectAllBtn, clearBtn);

      const scrollBtn = document.createElement("button");
      scrollBtn.type = "button";
      scrollBtn.textContent = autoScrolling ? "停止自动滚动收集" : "自动滚动并按条件收集";
      scrollBtn.style.cssText = `${outlineBtnStyle(autoScrolling)};width:100%`;
      scrollBtn.addEventListener("click", () => {
        if (autoScrolling) {
          stopAutoScroll(`已手动停止滚动，当前已选 ${store.counts().selected} 条`);
        } else {
          startAutoScroll();
        }
        render();
      });

      body.append(modeRow, filterBox, quickRow, scrollBtn);

      const footer = document.createElement("div");
      footer.style.cssText = `padding:10px 14px 12px;border-top:1px solid ${t.border};background:${t.footerBg};display:flex;flex-direction:column;gap:8px`;

      const filterOpts = currentFilterOptions();
      const matchingCount = visible.filter((item) => store.matchesFilter(item, filterOpts)).length;
      const stats = document.createElement("div");
      stats.style.cssText = `display:flex;align-items:center;justify-content:space-between;font-size:11px;color:${t.muted};font-variant-numeric:tabular-nums`;
      const numSpan = (val, highlight = false) =>
        `<span style="font-weight:${val > 0 && highlight ? "600" : "500"};color:${val > 0 && highlight ? t.text : t.muted}">${val}</span>`;
      stats.innerHTML = `<span>可见 ${numSpan(visible.length)} · 匹配 ${numSpan(matchingCount, true)}</span><span>已选 ${numSpan(selected, true)} · 已排除 ${numSpan(excluded)}</span>`;

      const pushBtn = document.createElement("button");
      pushBtn.type = "button";
      pushBtn.disabled = pushing || selected === 0;
      pushBtn.textContent = pushing ? "正在推送到 Desktop…" : `推送已选到 Desktop 下载 (${selected})`;
      pushBtn.style.cssText = `display:inline-flex;align-items:center;justify-content:center;text-align:center;width:100%;height:34px;border-radius:6px;border:none;background:${t.primary};color:${t.primaryText};font:600 12px/1 -apple-system,BlinkMacSystemFont,'Segoe UI',sans-serif;cursor:${selected === 0 || pushing ? "not-allowed" : "pointer"};opacity:${selected === 0 || pushing ? "0.45" : "1"}`;
      pushBtn.addEventListener("click", async () => {
        const tweets = store.getSelectedTweets();
        if (tweets.length === 0 || pushing) return;
        stopAutoScroll();
        pushing = true;
        statusMessage = `正在推送 0/${tweets.length} 到 Desktop…`;
        render();
        try {
          const result = await onPushSelected(tweets, (prog) => {
            statusMessage = `正在推送 ${prog.done}/${prog.total}（成功 ${prog.ok}，失败 ${prog.fail}）…`;
            render();
          });
          if (Array.isArray(result?.succeededIds)) {
            store.deselectIds(result.succeededIds);
          } else if ((result?.fail ?? 0) === 0) {
            store.clearSelection();
          }
          syncItemHighlights();
          statusMessage = result?.fail > 0
            ? `推送完成：成功 ${result?.ok ?? 0}，失败 ${result?.fail ?? 0}（失败项已保留选中可重试）`
            : `推送完成：成功 ${result?.ok ?? 0}，失败 0`;
        } catch (err) {
          statusMessage = `推送失败：${err?.message || "请确认 Desktop 已连接"}`;
        } finally {
          pushing = false;
          render();
        }
      });

      footer.append(stats, pushBtn);

      if (profile) {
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

      if (statusMessage) {
        const msg = document.createElement("div");
        msg.style.cssText = `font-size:11px;color:${t.muted};line-height:1.4`;
        msg.textContent = statusMessage;
        footer.append(msg);
      }

      panel.append(header, body, footer);
    }

    dockBtn.addEventListener("click", () => {
      panelOpen = !panelOpen;
      render();
    });

    const onDocumentClick = (event) => {
      if (mode === "off") return;
      if (host.contains(event.target)) return;
      if (event.target?.closest?.("button[data-xarchive-archive]")) return;
      const container = event.target?.closest?.("[data-xarchive-archive]");
      if (!container) return;
      const item = getItems().find((entry) => entry.element === container);
      if (!item?.tweet) return;
      event.preventDefault();
      event.stopPropagation();
      if (mode === "select") {
        store.toggleSelect(item.tweet);
      } else if (mode === "exclude") {
        store.toggleExclude(item.tweet.tweet_id);
      }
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
        render(true);
      },
      triggerSelectAll: () => {
        panelOpen = true;
        const added = store.selectAllVisible(getItems(), currentFilterOptions());
        statusMessage = `按条件新增选中 ${added} 条可见项`;
        syncItemHighlights();
        render(true);
      },
      toggleAutoScroll: () => {
        panelOpen = true;
        if (autoScrolling) {
          stopAutoScroll(`已手动停止滚动，当前已选 ${store.counts().selected} 条`);
        } else {
          startAutoScroll();
        }
        render(true);
      },
      destroy: () => {
        stopAutoScroll();
        document.removeEventListener("click", onDocumentClick, true);
        host.remove();
      },
      store,
    };
  }

  global.XArchiveContentPanel = {
    createSelectionStore,
    formatSinceDateOffset,
    themeTokens,
    mountFloatingPanel,
  };
})(globalThis);
