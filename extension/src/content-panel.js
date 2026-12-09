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
          bg: "rgba(22, 24, 28, 0.94)",
          surface: "rgba(32, 35, 40, 0.92)",
          border: "rgba(255, 255, 255, 0.14)",
          text: "#f3f4f6",
          muted: "#9ca3af",
          accent: "#4eb894",
          accentBg: "rgba(78, 184, 148, 0.16)",
          danger: "#ff8580",
          dangerBg: "rgba(255, 133, 128, 0.14)",
          shadow: "0 12px 32px rgba(0, 0, 0, 0.45)",
        }
      : {
          bg: "rgba(255, 255, 255, 0.96)",
          surface: "#f4f4f5",
          border: "rgba(15, 20, 25, 0.14)",
          text: "#0f1419",
          muted: "#536471",
          accent: "#2e6f59",
          accentBg: "rgba(46, 111, 89, 0.12)",
          danger: "#b42318",
          dangerBg: "rgba(180, 35, 24, 0.08)",
          shadow: "0 12px 32px rgba(15, 20, 25, 0.14)",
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
    panel.style.cssText = "display:none;position:fixed;right:14px;bottom:72px;width:308px;border-radius:12px;padding:14px;backdrop-filter:blur(12px);box-sizing:border-box";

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

      const btnStyle = (active, danger = false) =>
        `height:30px;padding:0 10px;border-radius:7px;font:500 12px/1 inherit;cursor:pointer;border:1px solid ${
          active ? (danger ? t.danger : t.accent) : t.border
        };background:${
          active ? (danger ? t.dangerBg : t.accentBg) : t.surface
        };color:${active ? (danger ? t.danger : t.accent) : t.text}`;

      if (!panelOpen) return;
      panel.innerHTML = "";

      const header = document.createElement("div");
      header.style.cssText = "display:flex;align-items:center;justify-content:space-between;margin-bottom:10px";
      const title = document.createElement("div");
      title.innerHTML = `<div style="font-size:13px;font-weight:700">XArchive 批量助手</div><div style="font-size:11px;color:${t.muted};margin-top:2px">${profile ? `@${profile.username} · 当前页直接抓取` : "当前页面流"}</div>`;
      const closeBtn = document.createElement("button");
      closeBtn.type = "button";
      closeBtn.textContent = "×";
      closeBtn.setAttribute("aria-label", "关闭面板");
      closeBtn.style.cssText = `width:26px;height:26px;border-radius:6px;border:1px solid ${t.border};background:transparent;color:${t.muted};cursor:pointer;font-size:16px;line-height:1`;
      closeBtn.addEventListener("click", () => {
        panelOpen = false;
        render();
      });
      header.append(title, closeBtn);

      const modeRow = document.createElement("div");
      modeRow.style.cssText = "display:grid;grid-template-columns:1fr 1fr;gap:6px;margin-bottom:8px";
      const selectModeBtn = document.createElement("button");
      selectModeBtn.type = "button";
      selectModeBtn.textContent = mode === "select" ? "退出手动选择" : "手动选择作品";
      selectModeBtn.style.cssText = btnStyle(mode === "select");
      selectModeBtn.addEventListener("click", () => {
        mode = mode === "select" ? "off" : "select";
        statusMessage = mode === "select" ? "点击页面推文或图片即可多选" : "";
        render();
      });

      const excludeModeBtn = document.createElement("button");
      excludeModeBtn.type = "button";
      excludeModeBtn.textContent = mode === "exclude" ? "退出手动排除" : "手动排除作品";
      excludeModeBtn.style.cssText = btnStyle(mode === "exclude", true);
      excludeModeBtn.addEventListener("click", () => {
        mode = mode === "exclude" ? "off" : "exclude";
        statusMessage = mode === "exclude" ? "点击页面推文或图片即可标记排除" : "";
        render();
      });
      modeRow.append(selectModeBtn, excludeModeBtn);

      const filterBox = document.createElement("div");
      filterBox.style.cssText = `padding:8px;border-radius:8px;background:${t.surface};border:1px solid ${t.border};margin-bottom:8px;display:flex;flex-direction:column;gap:6px`;

      const pillBtnStyle = (active) =>
        `height:24px;padding:0 8px;border-radius:6px;font:500 11px/1 inherit;cursor:pointer;border:1px solid ${
          active ? t.accent : t.border
        };background:${active ? t.accentBg : "transparent"};color:${active ? t.accent : t.muted}`;

      const makeSegmentedRow = (labelText, items, currentValue, onSelect) => {
        const row = document.createElement("div");
        row.style.cssText = "display:flex;align-items:center;justify-content:space-between;gap:6px";
        const lbl = document.createElement("span");
        lbl.style.cssText = `font-size:11px;color:${t.muted};flex:none`;
        lbl.textContent = labelText;
        const group = document.createElement("div");
        group.style.cssText = "display:flex;gap:4px;flex-wrap:wrap;justify-content:flex-end";
        for (const item of items) {
          const b = document.createElement("button");
          b.type = "button";
          b.textContent = item.label;
          b.style.cssText = pillBtnStyle(currentValue === item.value);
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

      const filterLabel = document.createElement("label");
      filterLabel.style.cssText = `display:flex;align-items:center;gap:6px;font-size:11px;color:${t.muted};cursor:pointer;margin-top:2px`;
      const repostCheckbox = document.createElement("input");
      repostCheckbox.type = "checkbox";
      repostCheckbox.checked = excludeReposts;
      repostCheckbox.addEventListener("change", () => {
        excludeReposts = repostCheckbox.checked;
        render();
      });
      filterLabel.append(repostCheckbox, document.createTextNode("全选/滚动时跳过转帖与已归档"));
      filterBox.append(filterLabel);

      const quickRow = document.createElement("div");
      quickRow.style.cssText = "display:grid;grid-template-columns:1fr 1fr;gap:6px;margin-bottom:8px";
      const selectAllBtn = document.createElement("button");
      selectAllBtn.type = "button";
      selectAllBtn.textContent = "全选筛选结果";
      selectAllBtn.style.cssText = btnStyle(false);
      selectAllBtn.addEventListener("click", () => {
        const added = store.selectAllVisible(getItems(), currentFilterOptions());
        statusMessage = `按条件新增选中 ${added} 条可见项`;
        syncItemHighlights();
        render();
      });

      const clearBtn = document.createElement("button");
      clearBtn.type = "button";
      clearBtn.textContent = "清空选择/排除";
      clearBtn.style.cssText = btnStyle(false);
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
      scrollBtn.style.cssText = `${btnStyle(autoScrolling)};width:100%;margin-bottom:8px`;
      scrollBtn.addEventListener("click", () => {
        if (autoScrolling) {
          stopAutoScroll(`已手动停止滚动，当前已选 ${store.counts().selected} 条`);
        } else {
          startAutoScroll();
        }
        render();
      });

      const filterOpts = currentFilterOptions();
      const matchingCount = visible.filter((item) => store.matchesFilter(item, filterOpts)).length;
      const stats = document.createElement("div");
      stats.style.cssText = `font-size:11px;color:${t.muted};padding:6px 8px;border-radius:7px;background:${t.surface};margin-bottom:8px`;
      stats.textContent = `可见 ${visible.length} · 匹配 ${matchingCount} · 已选 ${selected} · 已排除 ${excluded}`;

      const pushBtn = document.createElement("button");
      pushBtn.type = "button";
      pushBtn.disabled = pushing || selected === 0;
      pushBtn.textContent = pushing ? "正在推送到 Desktop…" : `推送已选到 Desktop 下载 (${selected})`;
      pushBtn.style.cssText = `width:100%;height:34px;border-radius:8px;border:none;background:${t.accent};color:#ffffff;font:600 12px/1 inherit;cursor:${selected === 0 || pushing ? "not-allowed" : "pointer"};opacity:${selected === 0 || pushing ? "0.48" : "1"};margin-bottom:8px`;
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

      panel.append(header);

      if (discovery) {
        const stopDiscBtn = document.createElement("button");
        stopDiscBtn.type = "button";
        stopDiscBtn.disabled = discovery.stoppedByUser;
        stopDiscBtn.textContent = discovery.stoppedByUser
          ? "正在停止后台发现…"
          : `停止后台发现 (@${discovery.username} · 已发现 ${discovery.sentCount})`;
        stopDiscBtn.style.cssText = `${btnStyle(true, true)};width:100%;margin-bottom:8px`;
        stopDiscBtn.addEventListener("click", () => {
          onStopDiscovery();
          statusMessage = "已请求停止本次后台发现 (user_stopped)";
          render();
        });
        panel.append(stopDiscBtn);
      }

      panel.append(modeRow, filterBox, quickRow, scrollBtn, stats, pushBtn);

      if (profile) {
        const batchBtn = document.createElement("button");
        batchBtn.type = "button";
        batchBtn.textContent = `发送 @${profile.username} 账号批量抓取到 Desktop`;
        batchBtn.style.cssText = `width:100%;height:32px;border-radius:8px;border:1px solid ${t.border};background:${t.surface};color:${t.text};font:500 12px/1 inherit;cursor:pointer;margin-bottom:6px`;
        batchBtn.addEventListener("click", async () => {
          batchBtn.disabled = true;
          statusMessage = "正在发送账号批量意图…";
          render();
          try {
            await onAccountBatch(profile, currentFilterOptions());
            statusMessage = `已发送 @${profile.username} 及当前筛选条件到 Desktop`;
          } catch {
            statusMessage = "发送失败：Desktop 未连接";
          }
          render();
        });
        panel.append(batchBtn);
      }

      if (statusMessage) {
        const msg = document.createElement("div");
        msg.style.cssText = `font-size:11px;color:${t.muted};margin-top:4px;line-height:1.4`;
        msg.textContent = statusMessage;
        panel.append(msg);
      }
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
