// @ts-check
(function (global) {
  if (typeof document === "undefined" && typeof global.XArchiveContentPanelView !== "undefined") return;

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
          dangerBorder: "rgba(255, 133, 128, 0.48)",
          dangerBg: "rgba(255, 133, 128, 0.14)",
          online: "#4eb894",
          offline: "#ff8580",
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
          dangerBorder: "rgba(180, 35, 24, 0.36)",
          dangerBg: "rgba(180, 35, 24, 0.08)",
          online: "#16a34a",
          offline: "#dc2626",
          shadow: "0 12px 32px rgba(9, 9, 11, 0.12)",
        };
  }

  function syncItemHighlights({ items, store, archivedViewMode }) {
    for (const item of items) {
      const el = item?.element;
      const id = item?.tweet?.tweet_id;
      if (!el?.style || !id) continue;
      const isSelected = store.isSelected(id);
      const isExcluded = store.isExcluded(id);
      const isComplete = item?.state === "complete";

      if (isComplete && archivedViewMode === "hide") {
        el.style.display = "none";
      } else if (el.style.display === "none") {
        el.style.display = "";
      }

      if (el.dataset) {
        if (isSelected) {
          el.dataset.xarchiveSelected = "true";
        } else {
          delete el.dataset.xarchiveSelected;
        }
      }
      const badge = el.querySelector?.("[data-xarchive-media-badge]");
      if (badge?.style) {
        badge.style.opacity = isSelected ? "1" : "0";
      }

      if (isExcluded) {
        el.style.outline = "2px dashed #b42318";
        el.style.outlineOffset = "-2px";
        el.style.opacity = "0.52";
      } else if (isSelected) {
        el.style.outline = "2px solid #2e6f59";
        el.style.outlineOffset = "-2px";
        el.style.opacity = "1";
      } else if (isComplete && archivedViewMode === "dim") {
        el.style.outline = "";
        el.style.outlineOffset = "";
        el.style.opacity = "0.42";
      } else {
        el.style.outline = "";
        el.style.outlineOffset = "";
        el.style.opacity = "";
      }
    }
  }

  function renderPanelContent({ dockBtn, panel, t, state, callbacks }) {
    const {
      panelOpen,
      mode,
      excludeReposts,
      excludeQuotes,
      skipComplete,
      excludeReplies,
      archivedViewMode,
      mediaKind,
      sincePreset,
      limitPreset,
      scrollState,
      pushing,
      statusMessage,
      visibleCount,
      matchingCount,
      selected,
      excluded,
      mediaTotal,
      lastFailedCount,
      online,
      pageContext,
      accountSummary,
      commonTags,
      tagsSectionOpen,
      extraTagsInput,
      parsedTags,
      discovery,
      formatMonthDay,
    } = state;

    const dotColor = online === true ? t.online : online === false ? t.offline : t.muted;
    const onlineTitle = online === true ? "Desktop 已连接" : online === false ? "Desktop 未连接" : "Desktop 状态检测中";

    dockBtn.style.background = t.bg;
    dockBtn.style.color = t.text;
    dockBtn.style.border = `1px solid ${mode === "exclude" ? t.dangerBorder : t.border}`;
    dockBtn.style.boxShadow = t.shadow;
    const dockText = discovery
      ? `XArchive · 发现中 (${discovery.sentCount})`
      : `XArchive · 已选 ${selected}`;
    dockBtn.innerHTML = `<span title="${onlineTitle}" style="display:inline-block;width:7px;height:7px;border-radius:50%;background:${dotColor};flex:none"></span><span>${dockText}</span>`;

    panel.style.display = panelOpen ? "block" : "none";
    panel.style.background = t.bg;
    panel.style.color = t.text;
    panel.style.border = `1px solid ${mode === "exclude" ? t.dangerBorder : t.border}`;
    panel.style.boxShadow = t.shadow;

    const outlineBtnStyle = (active = false, danger = false) =>
      `display:inline-flex;align-items:center;justify-content:center;gap:5px;text-align:center;height:30px;padding:0 10px;border-radius:6px;font:500 12px/1 -apple-system,BlinkMacSystemFont,'Segoe UI',sans-serif;cursor:pointer;border:1px solid ${
        active ? (danger ? t.danger : t.primary) : t.border
      };background:${
        active ? (danger ? t.dangerBg : t.surface) : t.btnBg
      };color:${active ? (danger ? t.danger : t.text) : t.text};box-sizing:border-box`;

    const ghostBtnStyle = () =>
      `display:inline-flex;align-items:center;justify-content:center;gap:5px;text-align:center;height:30px;padding:0 8px;border-radius:6px;font:500 12px/1 -apple-system,BlinkMacSystemFont,'Segoe UI',sans-serif;cursor:pointer;border:1px solid transparent;background:transparent;color:${t.muted};box-sizing:border-box`;

    if (!panelOpen) return;
    panel.innerHTML = "";

    const header = document.createElement("div");
    header.style.cssText = `display:flex;align-items:center;justify-content:space-between;padding:10px 14px;border-bottom:1px solid ${t.border}`;
    const title = document.createElement("div");
    title.innerHTML = `<div style="font-size:13px;font-weight:600;line-height:1.25;color:${t.text}">XArchive 批量助手</div><div style="display:flex;align-items:center;gap:5px;font-size:11px;color:${t.muted};margin-top:2px;line-height:1.2"><span title="${onlineTitle}" style="display:inline-block;width:6px;height:6px;border-radius:50%;background:${dotColor};flex:none"></span><span>${pageContext.label}</span></div>`;

    const headerActions = document.createElement("div");
    headerActions.style.cssText = "display:inline-flex;align-items:center;gap:4px";

    const collapseBtn = document.createElement("button");
    collapseBtn.type = "button";
    collapseBtn.textContent = "—";
    collapseBtn.title = "折叠为悬浮胶囊";
    collapseBtn.setAttribute("aria-label", "折叠面板");
    collapseBtn.style.cssText = `display:inline-flex;align-items:center;justify-content:center;width:26px;height:26px;border-radius:6px;border:none;background:transparent;color:${t.muted};cursor:pointer;font-size:13px;line-height:1`;
    collapseBtn.addEventListener("click", callbacks.onClosePanel);

    const closeBtn = document.createElement("button");
    closeBtn.type = "button";
    closeBtn.textContent = "×";
    closeBtn.setAttribute("aria-label", "关闭面板");
    closeBtn.style.cssText = `display:inline-flex;align-items:center;justify-content:center;width:26px;height:26px;border-radius:6px;border:none;background:transparent;color:${t.muted};cursor:pointer;font-size:16px;line-height:1`;
    closeBtn.addEventListener("click", callbacks.onClosePanel);

    headerActions.append(collapseBtn, closeBtn);
    header.append(title, headerActions);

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
      stopDiscBtn.addEventListener("click", callbacks.onStopDiscoveryClick);
      body.append(stopDiscBtn);
    }

    const modeRow = document.createElement("div");
    modeRow.style.cssText = `display:grid;grid-template-columns:1fr 1fr;gap:3px;padding:3px;border-radius:9999px;background:${t.track};border:1px solid ${mode === "exclude" ? t.dangerBorder : "transparent"}`;
    const segModeStyle = (active, danger = false) =>
      `display:inline-flex;align-items:center;justify-content:center;gap:5px;text-align:center;height:28px;padding:0 10px;border-radius:9999px;border:${
        active && danger ? `1px solid ${t.dangerBorder}` : "1px solid transparent"
      };font:500 12px/1 -apple-system,BlinkMacSystemFont,'Segoe UI',sans-serif;cursor:pointer;background:${
        active ? t.segmentActive : "transparent"
      };color:${active ? (danger ? t.danger : t.text) : t.muted};box-shadow:${
        active ? "0 1px 3px rgba(0,0,0,0.10)" : "none"
      }`;

    const selectModeBtn = document.createElement("button");
    selectModeBtn.type = "button";
    selectModeBtn.textContent = mode === "select" ? "退出手动选择" : "手动选择作品";
    selectModeBtn.style.cssText = segModeStyle(mode === "select", false);
    selectModeBtn.addEventListener("click", callbacks.onToggleSelectMode);

    const excludeModeBtn = document.createElement("button");
    excludeModeBtn.type = "button";
    excludeModeBtn.style.cssText = segModeStyle(mode === "exclude", true);
    excludeModeBtn.innerHTML = mode === "exclude"
      ? `<span style="display:inline-block;width:6px;height:6px;border-radius:50%;background:${t.danger};flex:none"></span><span>退出手动排除</span>`
      : "手动排除作品";
    excludeModeBtn.addEventListener("click", callbacks.onToggleExcludeMode);
    modeRow.append(selectModeBtn, excludeModeBtn);

    const filterBox = document.createElement("div");
    filterBox.style.cssText = `padding:8px 10px;border-radius:8px;border:1px solid ${t.border};display:flex;flex-direction:column;gap:6px`;

    const makeSegmentedRow = (labelText, items, currentValue, onSelect) => {
      const row = document.createElement("div");
      row.style.cssText = "display:flex;align-items:center;gap:8px";
      const lbl = document.createElement("span");
      lbl.style.cssText = `width:38px;flex:none;font-size:11px;color:${t.muted}`;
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
        b.addEventListener("click", () => onSelect(item.value));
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
          { label: "仅媒体", value: "media" },
          { label: "图片", value: "photo" },
          { label: "视频", value: "video" },
        ],
        mediaKind,
        callbacks.onSelectMediaKind,
      ),
      makeSegmentedRow(
        "时间",
        [
          { label: "不限", value: "all" },
          { label: "近7天", value: "7" },
          { label: "近30天", value: "30" },
          ...(accountSummary?.last_archived_at
            ? [{ label: `上次至今(${formatMonthDay(accountSummary.last_archived_at)})`, value: "since_last" }]
            : []),
        ],
        sincePreset,
        callbacks.onSelectSincePreset,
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
        callbacks.onSelectLimitPreset,
      ),
      makeSegmentedRow(
        "已归档",
        [
          { label: "正常", value: "normal" },
          { label: "淡化", value: "dim" },
          { label: "隐藏", value: "hide" },
        ],
        archivedViewMode,
        callbacks.onSelectArchivedViewMode,
      ),
    );

    const togglesRow = document.createElement("div");
    togglesRow.style.cssText = "display:flex;flex-wrap:wrap;gap:8px;padding-top:2px";
    const makeCheckbox = (labelText, checked, onToggle) => {
      const btn = document.createElement("button");
      btn.type = "button";
      btn.setAttribute("role", "checkbox");
      btn.setAttribute("aria-checked", String(checked));
      btn.style.cssText = `display:inline-flex;align-items:center;gap:5px;padding:2px 0;border:none;background:transparent;font:400 11px/1.2 -apple-system,BlinkMacSystemFont,'Segoe UI',sans-serif;color:${checked ? t.text : t.muted};cursor:pointer`;
      const box = document.createElement("span");
      box.setAttribute("aria-hidden", "true");
      box.style.cssText = `display:inline-flex;align-items:center;justify-content:center;width:13px;height:13px;border-radius:3px;flex:none;border:1px solid ${
        checked ? t.primary : t.border
      };background:${checked ? t.primary : "transparent"};color:${t.primaryText}`;
      box.innerHTML = checked
        ? '<svg width="9" height="9" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="3.2" stroke-linecap="round" stroke-linejoin="round"><polyline points="20 6 9 17 4 12"/></svg>'
        : "";
      btn.append(box, document.createTextNode(labelText));
      btn.addEventListener("click", onToggle);
      return btn;
    };
    togglesRow.append(
      makeCheckbox("跳过转帖", excludeReposts, callbacks.onToggleExcludeReposts),
      makeCheckbox("跳过引用", excludeQuotes, callbacks.onToggleExcludeQuotes),
      makeCheckbox("跳过已归档", skipComplete, callbacks.onToggleSkipComplete),
      makeCheckbox("跳过纯回复", excludeReplies, callbacks.onToggleExcludeReplies),
    );
    filterBox.append(togglesRow);

    const quickRow = document.createElement("div");
    quickRow.style.cssText = "display:grid;grid-template-columns:1fr auto auto;gap:6px";
    const selectAllBtn = document.createElement("button");
    selectAllBtn.type = "button";
    selectAllBtn.textContent = "全选筛选结果";
    selectAllBtn.style.cssText = outlineBtnStyle(false);
    selectAllBtn.addEventListener("click", callbacks.onSelectAll);

    const invertBtn = document.createElement("button");
    invertBtn.type = "button";
    invertBtn.textContent = "反选";
    invertBtn.style.cssText = outlineBtnStyle(false);
    invertBtn.addEventListener("click", callbacks.onInvertSelection);

    const clearBtn = document.createElement("button");
    clearBtn.type = "button";
    clearBtn.textContent = "清空选择";
    clearBtn.style.cssText = ghostBtnStyle();
    clearBtn.addEventListener("click", callbacks.onClearSelection);
    quickRow.append(selectAllBtn, invertBtn, clearBtn);

    let scrollControl;
    if (scrollState.active) {
      scrollControl = document.createElement("div");
      scrollControl.style.cssText = `padding:8px 10px;border-radius:8px;border:1px solid ${t.border};background:${t.surface};display:flex;flex-direction:column;gap:6px`;
      const topLine = document.createElement("div");
      topLine.style.cssText = "display:flex;align-items:center;justify-content:space-between;gap:6px";
      const progressLabel = document.createElement("span");
      progressLabel.style.cssText = `font-size:11px;font-weight:500;color:${t.text};font-variant-numeric:tabular-nums`;
      const progressTarget = limitPreset > 0 ? `${selected}/${limitPreset}` : `${selected}`;
      progressLabel.textContent = `${scrollState.paused ? "已暂停" : "收集中"} ${progressTarget} · 已滚 ${scrollState.screens} 屏`;

      const ctrlBtns = document.createElement("div");
      ctrlBtns.style.cssText = "display:inline-flex;align-items:center;gap:4px";
      const pauseBtn = document.createElement("button");
      pauseBtn.type = "button";
      pauseBtn.textContent = scrollState.paused ? "继续" : "暂停";
      pauseBtn.style.cssText = `height:22px;padding:0 8px;border-radius:4px;border:1px solid ${t.border};background:${t.btnBg};color:${t.text};font:500 11px/1 -apple-system,BlinkMacSystemFont,'Segoe UI',sans-serif;cursor:pointer`;
      pauseBtn.addEventListener("click", callbacks.onTogglePauseScroll);

      const stopBtn = document.createElement("button");
      stopBtn.type = "button";
      stopBtn.textContent = "停止";
      stopBtn.style.cssText = `height:22px;padding:0 8px;border-radius:4px;border:1px solid ${t.dangerBorder};background:${t.dangerBg};color:${t.danger};font:500 11px/1 -apple-system,BlinkMacSystemFont,'Segoe UI',sans-serif;cursor:pointer`;
      stopBtn.addEventListener("click", callbacks.onStopScroll);
      ctrlBtns.append(pauseBtn, stopBtn);
      topLine.append(progressLabel, ctrlBtns);

      const barTrack = document.createElement("div");
      barTrack.style.cssText = `height:4px;border-radius:9999px;background:${t.border};overflow:hidden`;
      const barFill = document.createElement("div");
      const pct = limitPreset > 0 ? Math.min(100, Math.round((selected / limitPreset) * 100)) : Math.min(100, (scrollState.screens * 15) % 100 || 20);
      barFill.style.cssText = `height:100%;width:${pct}%;background:${t.accent};transition:width .25s ease`;
      barTrack.append(barFill);

      scrollControl.append(topLine, barTrack);
    } else {
      scrollControl = document.createElement("button");
      scrollControl.type = "button";
      scrollControl.textContent = "自动滚动并按条件收集";
      scrollControl.style.cssText = `${outlineBtnStyle(false)};width:100%`;
      scrollControl.addEventListener("click", callbacks.onStartScroll);
    }

    body.append(modeRow, filterBox, quickRow, scrollControl);

    const footer = document.createElement("div");
    footer.style.cssText = `padding:10px 14px 12px;border-top:1px solid ${t.border};background:${t.footerBg};display:flex;flex-direction:column;gap:8px`;

    const stats = document.createElement("div");
    stats.style.cssText = `display:flex;align-items:center;justify-content:space-between;gap:6px;font-size:11px;color:${t.muted};font-variant-numeric:tabular-nums`;
    const numSpan = (val, highlight = false) =>
      `<span style="font-weight:${val > 0 && highlight ? "600" : "500"};color:${val > 0 && highlight ? t.text : t.muted}">${val}</span>`;
    const excludedPart = excluded > 0 ? ` · 排除 ${numSpan(excluded)}` : "";
    stats.innerHTML = `<span>当前屏可见 ${numSpan(visibleCount)} · 匹配 ${numSpan(matchingCount, true)}</span><span>已选 ${numSpan(selected, true)} 帖 · 约 ${numSpan(mediaTotal, true)} 媒体${excludedPart}</span>`;

    const pushBtn = document.createElement("button");
    pushBtn.type = "button";
    pushBtn.disabled = pushing || selected === 0;
    pushBtn.textContent = pushing ? "正在推送到 Desktop…" : `推送已选到 Desktop 下载 (${selected})`;
    pushBtn.style.cssText = `display:inline-flex;align-items:center;justify-content:center;text-align:center;width:100%;height:34px;border-radius:6px;border:none;background:${t.primary};color:${t.primaryText};font:600 12px/1 -apple-system,BlinkMacSystemFont,'Segoe UI',sans-serif;cursor:${selected === 0 || pushing ? "not-allowed" : "pointer"};opacity:${selected === 0 || pushing ? "0.45" : "1"}`;
    pushBtn.addEventListener("click", callbacks.onPushClick);

    const tagsToggle = document.createElement("button");
    tagsToggle.type = "button";
    const parsedTagCount = parsedTags.length;
    tagsToggle.textContent = tagsSectionOpen
      ? `收起附加标签${parsedTagCount ? ` (${parsedTagCount})` : ""}`
      : `附加标签（可选）${parsedTagCount ? ` · 已选 ${parsedTagCount}` : ""}`;
    tagsToggle.style.cssText = `display:flex;align-items:center;justify-content:space-between;width:100%;padding:4px 0;border:none;background:transparent;color:${t.muted};font:500 11px/1.3 -apple-system,BlinkMacSystemFont,'Segoe UI',sans-serif;cursor:pointer;text-align:left`;
    tagsToggle.addEventListener("click", callbacks.onToggleTagsSection);
    footer.append(stats, tagsToggle);

    if (tagsSectionOpen) {
      const tagsWrap = document.createElement("div");
      tagsWrap.style.cssText = "display:flex;flex-direction:column;gap:6px";
      const tagsInput = document.createElement("input");
      tagsInput.type = "text";
      tagsInput.placeholder = "输入标签，用逗号或空格分隔";
      tagsInput.value = extraTagsInput;
      tagsInput.style.cssText = `width:100%;box-sizing:border-box;padding:5px 8px;border-radius:6px;border:1px solid ${t.border};background:transparent;color:${t.text};font-size:11px`;
      tagsInput.addEventListener("input", () => callbacks.onTagsInputChange(tagsInput.value));
      tagsWrap.append(tagsInput);
      if (commonTags.length > 0) {
        const pills = document.createElement("div");
        pills.style.cssText = "display:flex;flex-wrap:wrap;gap:4px";
        const activeSet = new Set(parsedTags);
        for (const tag of commonTags) {
          const pill = document.createElement("button");
          pill.type = "button";
          const isActive = activeSet.has(tag);
          pill.textContent = `#${tag}`;
          pill.style.cssText = `padding:2px 6px;border-radius:9999px;border:1px solid ${isActive ? t.primary : t.border};background:${isActive ? t.primary : "transparent"};color:${isActive ? t.primaryText : t.muted};font-size:10px;cursor:pointer`;
          pill.addEventListener("click", () => callbacks.onToggleTagPill(tag));
          pills.append(pill);
        }
        tagsWrap.append(pills);
      }
      footer.append(tagsWrap);
    }

    footer.append(pushBtn);

    if (pageContext.canAccountBatch && pageContext.profile) {
      const profile = pageContext.profile;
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
      batchBtn.addEventListener("click", () => callbacks.onAccountBatchClick(profile, batchBtn));
      footer.append(batchBtn);
    }

    if (statusMessage || lastFailedCount > 0) {
      const feedbackRow = document.createElement("div");
      feedbackRow.style.cssText = "display:flex;align-items:center;justify-content:space-between;gap:8px";
      const msg = document.createElement("div");
      msg.style.cssText = `font-size:11px;color:${t.muted};line-height:1.4;flex:1`;
      msg.textContent = statusMessage;
      feedbackRow.append(msg);
      if (lastFailedCount > 0 && !pushing) {
        const retryBtn = document.createElement("button");
        retryBtn.type = "button";
        retryBtn.textContent = `重试失败 (${lastFailedCount})`;
        retryBtn.style.cssText = `flex:none;height:24px;padding:0 8px;border-radius:5px;border:1px solid ${t.dangerBorder};background:${t.dangerBg};color:${t.danger};font:500 11px/1 -apple-system,BlinkMacSystemFont,'Segoe UI',sans-serif;cursor:pointer`;
        retryBtn.addEventListener("click", callbacks.onRetryFailed);
        feedbackRow.append(retryBtn);
      }
      footer.append(feedbackRow);
    }

    panel.append(header, body, footer);
  }

  global.XArchiveContentPanelView = {
    themeTokens,
    syncItemHighlights,
    renderPanelContent,
  };
})(globalThis);
