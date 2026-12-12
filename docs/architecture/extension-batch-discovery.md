# Extension 端拦截式账号批量发现与 Desktop 批量下载设计

- **状态**：Proposed（`CROSS_PLATFORM_CHANGE_REQUIRED`）
- **日期**：2026-12-06
- **相关文档**：[总体架构](overview.md)、[运行时 Cookie 透传评估](runtime-cookie-handoff.md)

## 1. 背景与动机

在 Windows 实机验证（`v0.3.0-pre3` ~ `v0.3.0-pre7`）中，完全依赖 `Python Sidecar + gallery-dl` 执行账号时间线发现暴露出以下结构性瓶颈：

1. **运行中浏览器 Cookie 锁定与加密**：Windows 上运行中的 Edge/Chrome 会独占锁定磁盘 `Cookies` 数据库，且受 App-Bound Encryption 保护，外部进程无法稳定读取 `--cookies-from-browser edge`。
2. **X 反爬签名与客户端指纹易碎**：外部进程请求 X GraphQL 接口需解析 `ondemand.s.*.js` 计算 `x-client-transaction-id`，一旦 X 前端更新或网络波动即触发 `404` / `AUTH_REQUIRED`。
3. **缺少发现阶段提前终止**：当前 `since` / `limit` 仅在 Rust 派发阶段过滤，大账号即使只同步最近 1 天也会触发完整时间线扫描。

借鉴浏览器端批量抓取工具（如 `PixivBatchDownloader` 的「前端发现/过滤/限速控制 + 下游统一队列下载」分离模式）并针对 X 高频轮换 GraphQL `queryId` 的特性，本设计提出：**由已登录 X 的浏览器 Extension 在页面上下文拦截原生 GraphQL 响应完成发现，再将结构化候选流式推送至 Desktop 执行去重、aria2 下载、原子提交与 Telegram 发送。**

## 2. 架构边界与不变量

本方案严格遵守 [总体架构](overview.md) 的既有边界：

```mermaid
flowchart LR
    X["X Web 页面 (已登录会话)"] -->|"fetch/XHR 拦截 UserTweets / UserMedia"| CS["Extension Content / Page Bridge"]
    CS -->|"结构化候选批 + 游标状态"| BG["Extension Background (WebSocket / Native Host)"]
    BG -->|"AccountBatchDiscoveryChunk / Complete"| R["Tauri/Rust Desktop (BrowserTransportAdapter)"]
    R -->|"persist_discovered_candidates (幂等)"| DB[("SQLite (archive_batches / batch_candidates)")]
    DB -->|"select_dispatch_candidates (完整性去重 + 筛选)"| A["aria2 RPC (主传输)"]
    R -.->|"可选降级 / 无媒体直链时"| S["Python gallery-dl Sidecar"]
    R -->|"最终提交后"| T["Telegram Bot API"]
```

- **Extension 仅做发现与流式上报**：不接触本地文件系统、不直接下载媒体二进制、不调用 Telegram；
- **Desktop/SQLite 仍是唯一事实来源**：批次状态机、`ALREADY_ARCHIVED` 完整性去重（`evaluate_archive_completeness`）、`since/until/limit` 筛选、`aria2` staging 与原子提交全部保留在 Rust 端；
- **Sidecar `gallery-dl` 保留为无扩展兜底**：当用户未安装扩展或仅在 Desktop 后台无浏览器标签页运行时，仍可通过 `cookies.txt` / `auth_token+ct0` 路径走 Sidecar。

## 3. 协议扩展（`crates/xarchive-protocol/src/browser.rs`）

在 `BrowserRequest` / `BrowserResponse` 中新增流式发现消息（`CROSS_PLATFORM_CHANGE_REQUIRED`）：

1. **`AccountBatchDiscoveryChunk`（Extension → Desktop）**
   - `protocol_version`, `request_id`, `batch_id`
   - `candidates: Vec<BrowserDiscoveredCandidate>`（单批上限如 `50` 条）：
     - `tweet_id`, `url`, `created_at` (ISO-8601 UTC), `tweet_type`, `is_repost`, `has_media`, `media_count`, `user_id`, `username`, `text`
     - 可选 `media_urls: Vec<BrowserDiscoveredMedia>`（原图 `name=orig` 或最高码率 MP4 直链 + `media_type` + `index`）
   - `has_more: bool`
2. **`AccountBatchDiscoveryComplete`（Extension → Desktop）**
   - `protocol_version`, `request_id`, `batch_id`
   - `total_discovered: u64`
   - `stopped_reason`: `"completed" | "since_reached" | "limit_reached" | "user_stopped"`
3. **`AccountBatchDiscoveryFailed`（Extension → Desktop）**
   - `protocol_version`, `request_id`, `batch_id`
   - `error_code`, `error_message`（边界校验长度与字符集，禁止泄露 Cookie/Token）

> 兼容策略：Native Host（`xarchive-native-host`）与 `websocket_transport.rs` 共用 `xarchive-protocol` 校验与转发，升级协议版本或扩展消息枚举时两端同步编译发布。

## 4. Extension 发现引擎设计（`extension/src/`）

### 4.1 GraphQL 响应拦截（主路径）

- 在 `https://x.com/*` 与 `https://twitter.com/*` 注入轻量 page-world hook，包装 `window.fetch` / `XMLHttpRequest` 响应读取，仅匹配 `UserTweets`、`UserTweetsAndReplies`、`UserMedia` 操作响应；
- **优势**：完全复用 X 前端自身的 `queryId`、`features`、`x-client-transaction-id` 与登录会话，不受 X 定期轮换参数影响；
- 页面脚本仅提取公开推文结构并经 `window.postMessage` 发给 `content.js`，`content.js` 严格校验消息来源与 `x.com` URL 白名单。

### 4.2 GraphQL Cursor 直连翻页（方案 A）与临时软限流

- **直连游标翻页（免手动/免 DOM 滚动主路径）**：
  - `extension/src/page-interceptor.js` 在拦截到首包 `UserTweets` / `UserTweetsAndReplies` / `UserMedia` 请求后，缓存请求模板（URL、`queryId`、`variables`、`features`、请求头）并提取响应中的 `Bottom` 分页游标（`TimelineTimelineCursor`）；
  - `extension/src/content.js` 优先通过 `xarchive-fetch-next-page` 消息在 `MAIN` world 直接替换 `variables.cursor` 发起后续 `fetch`，无需滚动页面即可按 `since` / `limit` 向后定位；
  - 若遇到无游标、HTTP `403` / `404` / `429` 或 `x-client-transaction-id` 校验失败，自动无缝回退到第 4.3 节的 DOM 自动滚动兜底。
- **临时软限流参数（基于公开观测数据）**：
  - 公开社区（`twscrape` / `twitter-api-client` / `gallery-dl`）对 X 内部 Web GraphQL（`UserTweets` / `UserMedia`）的观测窗口为 **每 15 分钟约 500 次请求**（按登录账号 `auth_token` + `ct0` 绑定，`x-rate-limit-limit: 500`，`gallery-dl` 建议 `sleep-request: 2.0s`）。
  - 本项目在 `extension/src/page-interceptor.js` 中采用保守的**临时软限流**：
    - 单次直连翻页最小间隔：`1500ms + 0~500ms` 随机抖动（`≤ 0.67 req/s`）；
    - 滑动 1 分钟上限：`30` 次请求（`SOFT_MAX_PER_MINUTE = 30`）；
    - 滑动 15 分钟上限：`300` 次请求（`SOFT_MAX_PER_15MIN = 300`，预留 40% 余量给正常浏览）；
    - 响应头 `x-rate-limit-remaining <= 5` 或返回 `429` 时立即停止直连翻页并回退。

### 4.3 限速自动滚动兜底与提前终止

- **限速与防风控**：当直连游标翻页不可用或被拒时，自动滚动兜底按 `1.4s–3.4s` 随机抖动（含回拉微调以触发 X 无限加载监听）继续分页；遇到连续空页或 `429` 提示时自动退避并允许用户一键暂停/停止；
- **提前终止判定**：
  - 按每条非置顶推文的 `created_at` 判断：一旦连续非置顶推文早于批次 `since` 下界，立即停止滚动并发送 `AccountBatchDiscoveryComplete { stopped_reason: "since_reached" }`；
  - 置顶推文（pinned tweet）不触发 `since` 提前终止，避免错漏时间线上的新推文；
  - 若配置了 `limit` 且已发现足够非过滤候选，可提前结束发现。

### 4.4 增量与时间预设支持

- Desktop 侧向扩展下发或由扩展读取账号最近一次成功归档时间 `last_archived_at`（如“从上次归档至今”快捷选项，以及 `近 1 天 / 近 3 天 / 近 7 天 / 近 30 天` 预设），减少重复翻页。

## 5. Desktop 端接入与下载复用（`desktop/src-tauri/src/`）

1. **批次创建与发现来源标记**：
   - `archive_batches` 记录发现模式（`extension` / `sidecar`）；扩展发起并处于连接态时默认使用 `extension` 流式发现，扩展断开或用户手动选择后台模式时走 `sidecar`。
2. **流式入库与即时派发**：
   - Desktop 收到 `AccountBatchDiscoveryChunk` 后，直接复用 `persist_discovered_candidates` 幂等写入 `batch_candidates`（按 `(batch_id, tweet_id)` 去重）；
   - 派发器无需等待全部翻页结束即可按现有 `select_dispatch_candidates` 逻辑开始消费 `PENDING` 候选：已完整归档的推文直接标记 `ALREADY_ARCHIVED` 跳过，其余进入 `aria2` 下载；
   - 若候选已携带有效且通过域名白名单校验的 `media_urls`，`aria2` 可直接下载而无需二次调用 `gallery-dl extract`；若缺失直链或需要补充元数据时，再由 Sidecar `extract` 补齐。
3. **异常收口**：
   - 收到 `AccountBatchDiscoveryFailed` 或扩展心跳超时时，同步将 `discovery_state` 与外层 `batch.state` 收敛为 `FAILED` 并允许「重试失败」。

## 6. 分阶段实施路线

1. **Phase 1（短期止血，已完成）**：修复 `v0.3.0-pre7` 已定位的 Option B `RUNTIME_COOKIES` 实机失效、Option A `save_cookies_file_path` JSON 序列化 Bug、以及 `SettingsPage` / `LogsPage` / `BatchesPage` UI 细节。
2. **Phase 2（协议与 Desktop 流式入库，已完成）**：在 `xarchive-protocol` 与 `desktop` 实现 `AccountBatchDiscoveryChunk` / `Complete` / `Failed` 接入，打通与现有 `persist_discovered_candidates` / `select_dispatch_candidates` 的衔接。
3. **Phase 3（Extension 拦截器与悬浮批量助手，已完成）**：在 `extension` 实现 `UserTweets` / `UserMedia` 响应拦截、方案 A 游标直连翻页 + 软限流、DOM 自动滚动兜底、`since` 提前终止、`/media` 直接抓取、页内悬浮批量助手（阶段 A/B），以及 Desktop 侧账号级 `last_archived_at`（「从上次归档至今」与快捷时间预设）查询。
4. **Phase 4（后续增量能力，已完成）**：
   - **媒体直链透传（`media_urls`，已完成）**：已在 `xarchive-protocol` 新增 `BrowserDiscoveredMedia` / `media_urls` 及 `pbs.twimg.com` / `video.twimg.com` 域名白名单校验，扩展端从 GraphQL `extended_entities.media` 提取原图与最高码率 MP4 直链随候选上报，Desktop 端通过进程内有界缓存（`runtime_cookies::take_direct_extraction`）在 `extract_v2` 入口直接构建 `ExtractionResult` 交由 `aria2` 下载，免二次调用 Sidecar `gallery-dl extract`（消费后自动回退）。
   - **发现阶段一键暂停/手动停止（`user_stopped`，已完成）**：扩展端已为 `start_account_batch_discovery` 后台发现流程补齐悬浮面板「停止后台发现」按钮与 `user_stopped` 状态上报。
   - **面板筛选条件联动账号批量归档（已完成）**：已将扩展悬浮面板中选定的 `since` / `limit` / `include_reposts` 透传至 Desktop `PendingAccountBatchIntent` 并自动预填至 `BatchesPage`。
   - **书签与喜欢列表虚拟批次源（`@bookmarks` / `@likes`，已完成）**：`page-interceptor.js` 拦截 `Bookmarks` / `BookmarksSearchTimeline` / `Likes` GraphQL 响应并支持游标翻页；`content-core.js` 将 `/i/bookmarks` 与 `/<user>/likes`（及 `/i/likes`）分别映射为虚拟批次源 `@bookmarks` / `@likes`；`xarchive-protocol`、`xarchive-storage`（含 `account_last_archived_at` 虚拟批次增量查询）与 `desktop` 在流式派发与去重中保持批次源标识不被单条作者覆盖。
