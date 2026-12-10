# 项目现状盘点与路线图评审（2026-12-10）

> 本报告基于分支 `dev`（commit `b50f343` / 预发布标签 `v0.3.1-pre1`，领先 `main` @ `b94c8dd` 共 14 个提交）的**实际源码、SQLite 迁移脚本、CI 工作流与实机运行日志**完成只读盘点。本文件为**评审与规划基线**，不替代实现状态（[`../development/status.md`](../development/status.md)）或 Windows 实机验证记录（[`../validation/windows-queue.md`](../validation/windows-queue.md)）。
>
> **后续执行进度补充（`dev` @ `14f82ae`）：** 本评审第 5 节推荐的 `v0.3.1` 稳定化收口 Batch 1–4（`direct_media_bypass` 元数据与 403 刷新对齐、真流式派发 + 90s 超时 + 双向 `user_stopped`/暂停、孤儿任务 `mark_orphan_job_interrupted` 与 `batch_candidates.job_id` 清理、`media_kind` 批次过滤、「清空显示」分页计数修复、`EXTENSION_URL` 更新、`windows-release.yml` `--prerelease` 自动识别、`platform-handoff.md` 与 `overview.md` 同步）已在 `dev` @ `14f82ae` 提交落地并通过相关单元/文档检查，当前待完成对应 Windows 实机复验；其余 P2 技术债与第 4 节新功能提案（提案 1–4）仍待后续规划推进。

---

## 1. Current Capabilities Matrix（核心功能现状表）

| 核心模块 / 能力 | 当前状态 | 关键文件证据 | 现状与文档差异备注 |
| :--- | :--- | :--- | :--- |
| **单帖归档与状态回显**（时间线 & `/media` 悬浮按钮） | **Implemented & Verified** | [`content-core.js`](../../extension/src/content-core.js#L211-L493)、[`content.js`](../../extension/src/content.js#L359-L394) | 支持时间线 `<article>` 与 `/media` 缩略图直接注入深浅色自适应按钮、Snowflake 时间戳推导及幂等状态轮询；Windows Edge 实机与 `75/75` 扩展单测通过。 |
| **页内悬浮批量助手 & 三分栏 Popup**（多选/排除/筛选/自动滚动/推送） | **Implemented & Verified** | [`content-panel.js`](../../extension/src/content-panel.js)、[`popup.js`](../../extension/popup.js)、[`popup.css`](../../extension/popup.css) | 已完成阶段 A/B 与 Vercel/Shadcn 视觉重构、PPD 风格「抓取/筛选/连接」三分栏及 `chrome.storage.local` 同步；Edge 实机验证通过。 |
| **Extension 拦截式账号批量发现**（GraphQL 游标直连翻页 + 软限流 + DOM 兜底） | **Implemented & Verified**（评审时存在流式派发与取消闭环缺口） | [`page-interceptor.js`](../../extension/src/page-interceptor.js)、[`content.js`](../../extension/src/content.js#L83-L260)、[`transport.rs`](../../desktop/src-tauri/src/transport.rs#L456-L615) | 主链路与 `EXTENSION_NO_TAB` / `EXTENSION_NO_DATA` 自动回退 Sidecar 已跑通；评审基线 `b50f343` 仅在 `DiscoveryComplete` 后触发派发，与 [`extension-batch-discovery.md`](../architecture/extension-batch-discovery.md#L94-L96)「边发现边消费下载」描述不一致（已在 `14f82ae` 补齐）。 |
| **`media_urls` 直链免 `gallery-dl extract` 旁路** | **Partial / Stubbed**（评审时存在元数据缺失隐患） | [`runtime_cookies.rs`](../../desktop/src-tauri/src/runtime_cookies.rs#L27-L114)、[`sidecar_operations.rs`](../../desktop/src-tauri/src/production/sidecar_operations.rs#L28-L44)、[`browser.rs`](../../crates/xarchive-protocol/src/browser.rs#L152-L202) | 协议白名单与 `extract_v2` 内存缓存旁路已接通，但评审基线构造的 `ExtractionResult` 中 `text`/`display_name`/`reply_to`/`quoted_tweet`/`media_id` 全为 `None`（已在 `14f82ae` 补齐并在缺失时安全回退）。 |
| **浏览器自动配对（Native Host + Loopback WebSocket）& 运行时 Cookie 透传** | **Implemented & Verified** | [`websocket_transport.rs`](../../desktop/src-tauri/src/websocket_transport.rs)、[`windows_transport.rs`](../../desktop/src-tauri/src/windows_transport.rs)、[`background.js`](../../extension/src/background.js) | Ticket 鉴权、Named Pipe 引导、Option B 内存态 `cookies.txt` 即用即删与 Option A 文件回退均已在 Windows 实机验证。 |
| **账号批量调度、去重与增量预设（`last_archived_at`）** | **Implemented & Verified** | [`batch.rs`](../../desktop/src-tauri/src/batch.rs)、[`selection.rs`](../../desktop/src-tauri/src/batch/selection.rs)、[`batches-page.jsx`](../../desktop/src/pages/batches-page.jsx) | 支持 `evaluate_archive_completeness` 完整性去重、`YYYY-MM-DD` 闭区间过滤及 `从上次归档至今` 增量起点；`b50f343` 尚缺按媒体类型（仅图/仅视频）过滤（已在 `14f82ae` 补齐）。 |
| **`aria2-only` 媒体传输与进程隔离（cgroup v2 / Windows Job Object + Keeper）** | **Implemented & Verified** | [`transfer.rs`](../../desktop/src-tauri/src/production/transfer.rs)、[`windows_containment.rs`](../../crates/xarchive-workflow/src/windows_containment.rs)、[`aria2.rs`](../../desktop/src-tauri/src/aria2.rs) | 生产路径已强制收敛为 `aria2-only`（评审时 [`overview.md`](../architecture/overview.md#L26) 与 `.antigravity/memory/architecture_decisions.md` 中旧描述已过时，前者已于 `14f82ae` 更新）。 |
| **事务化存储、InternalV1/V2 崩溃恢复与记录/配置交换** | **Partial / Stubbed**（无日志 `DOWNLOADING` 孤儿任务未自动接管） | [`archive_service.rs`](../../crates/xarchive-storage/src/archive_service.rs)、[`startup.rs`](../../desktop/src-tauri/src/executor/runtime/startup.rs)、[`records.rs`](../../desktop/src-tauri/src/commands/records.rs) | 已提交/PREPARED 清单可恢复；但崩溃前处于 `DOWNLOADING` 且无 V1/V2 journal 的任务在重启时被拒绝恢复并滞留为「下载中」（`14f82ae` 已提供手动「标记为中断」）。 |
| **任务记录页与双模式清空** | **Implemented & Verified**（评审时存在分页计数与残留孤儿状态细节问题） | [`download-jobs-page.jsx`](../../desktop/src/pages/download-jobs-page.jsx)、[`jobs.rs`](../../crates/xarchive-storage/src/database/jobs.rs#L897-L920) | 已支持「清空显示」与带警告确认的「清空并删除历史」（级联清理 `events`/`job_requests`/`download_task_metrics` 等外键表）。 |
| **Telegram Outbox 发送、凭据代际与 Windows Credential Manager** | **Implemented (Unverified on v0.3.1-pre1)** | [`telegram_send.rs`](../../desktop/src-tauri/src/telegram_send.rs)、[`upload.rs`](../../crates/xarchive-telegram/src/upload.rs)、[`telegram-settings.jsx`](../../desktop/src/components/telegram-settings.jsx) | Rust/存储单测齐全（含 UTF-8 续发、MediaGroup、凭据轮换仲裁），但近期批次未在配置真实 Bot Token 的环境下复测端到端发送。 |
| **便携式应用内更新器（Updater）** | **Implemented (Unverified E2E)** | [`updater.rs`](../../desktop/src-tauri/src/updater.rs)、[`settings-page.jsx`](../../desktop/src/pages/settings-page.jsx) | 仅查询 `/releases/latest` 正式版并做 SHA-256 校验下载，不覆盖运行中二进制；跨版本实机下载与打开目录闭环仍为 `NOT_RUN`。 |
| **Windows CI 5 产物构建与独立 WDIO 门禁** | **Implemented & Verified** | [`windows-release.yml`](../../.github/workflows/windows-release.yml)、[`pre-release.yml`](../../.github/workflows/pre-release.yml) | `v0.3.1-pre1`（Run `48254303198`）三项任务全绿并产出 5 项产物；`b50f343` 时 Tag 直推路径绕过了 `pre-release.yml` 校验。 |
| **本地归档库检索/浏览视图** | **Planned / Not Started** | — | 目前 Desktop 仅有「工作台」「账号归档」「任务记录」，缺少对已归档本地推文/媒体的检索、预览与打开目录入口。 |

---

## 2. Gaps & Bottlenecks（主链路缺口、跨平台隐患与代码健康度）

### 2.1 功能闭环缺口（高优先级主链路缺陷）

1. **`direct_media_bypass` 导致批量归档推文丢失正文与引用元数据，且 403 刷新必败**
   - **根因**：[`selection.rs`](../../desktop/src-tauri/src/batch/selection.rs#L300-L317) 的 `candidate_archive_request` 设计假设「由执行期 Sidecar 重新提取正文和引用关系」，因此构造的 `BrowserTweet` 中 `text`/`display_name`/`reply_to`/`quoted_tweet` 全为 `None`。而新增的 [`runtime_cookies.rs`](../../desktop/src-tauri/src/runtime_cookies.rs#L73-L114) `take_direct_extraction` 跳过 `gallery-dl extract` 时，同样把 `text`、`display_name`、`reply_to`、`quoted_tweet`、`media_id` 全部置为 `None`。
   - **后果**：① 命中直链旁路的批量归档推文，落库及导出的 `tweet.json` / `tweet.yaml` / Telegram 消息会**丢失推文正文、作者昵称与回复/引用上下文**；② 一旦某张图/视频触发 HTTP 403/404 进入 [`transfer.rs`](../../desktop/src-tauri/src/production/transfer.rs#L344-L401) 的 `transfer_with_one_refresh`，二次调用 `gallery-dl extract` 返回真实 `media_id` 与原始文件名，与首次合成的 `(None, "{tweet_id}_{index}.jpg")` 在 `ensure_same_media_collection` 比对中必然不一致，直接报错 `EXTRACTION_RESULT_CHANGED`。
2. **扩展流式发现「假流式派发」、无超时兜底、且暂停/取消双向未闭环**
   - **未真正流式派发 & 缓存溢出失效**：[`websocket_transport.rs`](../../desktop/src-tauri/src/websocket_transport.rs#L560-L603) 仅在收到 `AccountBatchDiscoveryComplete` 时才调用 `spawn_batch_dispatch`，收到 `AccountBatchDiscoveryChunk` 时并不启动下载派发。同时 `DIRECT_MEDIA_CACHE` 在超过 `2000` 条时直接整表 `store.clear()`（[`runtime_cookies.rs`](../../desktop/src-tauri/src/runtime_cookies.rs#L39-L41)），大账号发现超过 2000 条后才开始派发，直链缓存刚好被清空。
   - **标签页关闭导致批次永久卡死**：若 `discovery_state == "RUNNING"` 期间用户关闭/刷新 X 标签页或浏览器崩溃，扩展不会发出 `Failed`，Desktop 亦无心跳/空闲超时监控，批次将永久卡在 `ACTIVE / RUNNING`。
   - **双向停止语义错位**：① 在 Desktop 点击「暂停」或「取消」批次（[`commands/batches.rs`](../../desktop/src-tauri/src/commands/batches.rs#L264-L361)）不会向 WebSocket 下发停止指令，浏览器后台仍在继续翻页请求 X GraphQL；② 在扩展面板点击「停止后台发现」上报 `stopped_reason: "user_stopped"` 后，[`transport.rs`](../../desktop/src-tauri/src/transport.rs#L565) 无条件将其标记为 `COMPLETED` 并继续派发全部已入库候选，而非暂停批次。
3. **重启后 `recovery refused` 的孤儿任务永久卡在「下载中」且无法清理或重试**
   - **实机证据**：实机日志 `xarchive-1796727179554.log` 出现 `warning app: executor: recovery refused job=archive-2129748979600765134...; durable attempt retained for retry/review`。
   - **后果**：此类崩溃前处于 `DOWNLOADING` 的任务在 GUI「工作台」和「任务记录」中永久显示黄色 **`下载中`** 徽标；既不能被 `clear_terminal_jobs` 删除（因状态非终态），GUI 上也**没有任何「取消 / 标记失败 / 重试」入口**。

### 2.2 用户体验短板

- **扩展与 Desktop 的媒体类型筛选断层**：扩展悬浮面板和 Popup 提供 `媒体：全部 / 图片 / 视频` 筛选，但点击「发送 `@username` 账号批量抓取到 Desktop」时，`AccountBatchRequest` 与 Rust `BatchFilters`（[`selection.rs`](../../desktop/src-tauri/src/batch/selection.rs#L45-L55)）均无 `media_kind` 字段，用户选好的「仅图片/仅视频」在进入 Desktop 批次后静默失效。
- **「任务记录」仅清空显示模式的分页割裂**：[`download-jobs-page.jsx`](../../desktop/src/pages/download-jobs-page.jsx#L30-L33) 仅在前端对当前页 20 条 `jobs` 按 `clearedDisplayAt` 过滤，而 `totalJobs` 与底部翻页器仍按数据库总数计算，导致点击「清空显示」后出现「显示 0 / 共 35 条」且仍展示「第 1 / 2 页」的困惑状态。
- **配置与链接细节陈旧**：[`settings-page.jsx`](../../desktop/src/pages/settings-page.jsx#L16) 中 `EXTENSION_URL` 仍硬编码旧仓库地址 `https://github.com/Un1Gfn/Tw2Tg/...`；[`popup.html`](../../extension/popup.html) 仍使用原生 `<input type="checkbox">` 而未对齐悬浮面板的自定义 Shadcn 复选框。

### 2.3 跨平台、治理与发布流程隐患

- **Tag 直推绕过 `pre-release.yml` 门禁**：直接 `git push origin v0.3.1-pre1` 只触发 [`windows-release.yml`](../../.github/workflows/windows-release.yml#L639)，其 `gh release create` 未带 `--prerelease` 且写入英文占位说明，需人工事后修补；同时缺少本地 `scripts/pre-release-check.mjs` 预检 `--locked` 与版本号一致性。
- **跨平台所有权交接与 Linux 复验欠账**：`dev` 上最近 14 个提交包含多项 `CROSS_PLATFORM_CHANGE_REQUIRED` 共享契约变更（`xarchive-protocol`、`xarchive-storage`），均在嵌套 Windows 工作树 `.windows-validation-4ae46ed3` 直接完成，尚未在 Linux 原生环境跑完整 `cargo test --workspace` + `pytest sidecar/tests`，且 [`platform-handoff.md`](../status/platform-handoff.md) 仍停留在 `v0.3.0` GA。
- **工作区拓扑与文档漂移**：外层根目录仍停留在旧分支 `codex/windows-f3-c1-followup-20261018`（`9acd84d`），实际开发在嵌套目录 `.windows-validation-4ae46ed3`；[`overview.md`](../architecture/overview.md)、`.antigravity/memory/architecture_decisions.md`、`.antigravity/memory/backlog.md` 均落后于 `v0.3.1-pre1` 现状；[`desktop/third-party/gallery-dl/metadata.json`](../../desktop/third-party/gallery-dl/metadata.json) 子依赖哈希仍停留在 `2026.09.20` 审计快照。

### 2.4 架构与代码健康度（大文件与耦合）

全仓无 `TODO`/`FIXME`/`todo!()` 占位残留，测试基线扎实（Extension `75`、Desktop JS `292`、Protocol `33`、Storage `175+`、Desktop Rust `368+`），但存在 **12 个超 1000 行的生产源码文件**（另有 4 个超 1000 行测试文件）：
- [`telegram_send.rs`](../../desktop/src-tauri/src/telegram_send.rs)（**1,954 行**）：混合了 Outbox 轮询 worker、状态机转换、错误分类与凭据代际检查；
- [`windows_containment.rs`](../../crates/xarchive-workflow/src/windows_containment.rs)（**1,390 行**）、[`records.rs`](../../desktop/src-tauri/src/commands/records.rs)（**1,259 行**）、[`transport.rs`](../../desktop/src-tauri/src/transport.rs)（**1,147 行**）、[`windows_transport.rs`](../../desktop/src-tauri/src/windows_transport.rs)（**1,146 行**）、[`startup.rs`](../../desktop/src-tauri/src/executor/runtime/startup.rs)（**1,121 行**）、[`sidecar_v2.rs`](../../crates/xarchive-protocol/src/sidecar_v2.rs)（**1,111 行**）；
- [`settings.rs`](../../desktop/src-tauri/src/commands/settings.rs)（**1,038 行**）、[`archive.rs`](../../desktop/src-tauri/src/archive.rs)（**1,032 行**）、[`batch.rs`](../../desktop/src-tauri/src/batch.rs)（**1,029 行**，主逻辑已拆子模块但内嵌大量回归测试）、[`content-core.js`](../../extension/src/content-core.js)（**1,026 行**，耦合 DOM 解析、按钮样式、轮询器与 GraphQL 解析）、[`application_service.rs`](../../desktop/src-tauri/src/executor/runtime/application_service.rs)（**1,008 行**）。

---

## 3. Recommended Next Steps (P0–P2 现有能力完善路线图)

### P0（必须优先 — 修复数据完整性与卡死故障，阻塞 `v0.3.1` 正式版）

1. **补全 `direct_media_bypass` 完整推文元数据与 403 刷新兼容性**（`CROSS_PLATFORM_CHANGE_REQUIRED`）
   - 在 `BrowserDiscoveredCandidate` 与 [`content-core.js`](../../extension/src/content-core.js#L820-L895) GraphQL 解析中携带完整 `text`（`full_text` / NoteTweet 长文）、`display_name`、`reply_to`、`quoted_tweet` 及每个媒体的 `media_id`（`id_str`）；若任一关键元数据缺失（如 DOM 兜底模式），自动回退 `gallery-dl extract` 而非写入空正文；同时修正 403 刷新时的 `media_id` 对齐逻辑。
2. **补齐孤儿任务收敛与手动处置入口**（`CROSS_PLATFORM_CHANGE_REQUIRED`）
   - 对启动时 `recovery refused` 的滞留非终态任务（如上次强退遗留的 `DOWNLOADING`），在 GUI「任务记录 / 工作台」提供显式「标记失败 / 重新排队 / 取消」操作（或在确认无存活 writer 后自动收敛为 `INTERRUPTED`），解决永久显示「下载中」且无法清理的问题；同时在 `clear_terminal_jobs` 中将 `batch_candidates.job_id` 置空避免悬空引用。
3. **打通扩展批量发现的真流式派发、超时收敛与双向停止**（`CROSS_PLATFORM_CHANGE_REQUIRED`）
   - 在首个 `AccountBatchDiscoveryChunk` 到达时即按需唤醒 `spawn_batch_dispatch` 边发现边下载（并将 `DIRECT_MEDIA_CACHE` 改为有界 FIFO/LRU 淘汰而非整表清空）；
   - 为 `discovery_state == "RUNNING"` 增加分块空闲超时（如 90s 无新 chunk 自动收敛为 `FAILED`），支持 Desktop `暂停/取消` 向扩展下发 `StopAccountBatchDiscovery`，以及将扩展上报的 `user_stopped` 正确映射为批次 `PAUSED`（或可恢复停止）状态。

### P1（近期推荐 — 消除交互断层与发布/交接风险）

1. **统一 `windows-release.yml` 预发布门禁与本地 `pre-release-check` 脚本**：在 `windows-release.yml` 自动识别 `-pre` 标签添加 `--prerelease` 并读取 `docs/release/notes/<tag>.md` 作为说明；新增 `node scripts/check-release-ready.mjs` 一次性校验各处版本号、`Cargo.lock --locked`、`docs-audit` 与架构基线。
2. **端到端打通 `media_kind`（仅图片 / 仅视频）批次过滤**：在 `BatchFilters`、`AccountBatchRequest` 与 `BatchesPage` 增加媒体类型过滤，使扩展面板选定的「仅图片/仅视频」透传到 Desktop 后真实生效。
3. **修复「任务记录」仅清空显示的分页计数、更新 `EXTENSION_URL` 并对齐 Popup Checkbox 样式**：将 `cleared_display_at` 作为可选过滤参数传入分页查询（或前端修正过滤后计数与分页隐藏），修复 `Un1Gfn` 旧链接并统一 `popup.html` 复选框视觉。
4. **同步架构/交接文档与完成 Linux Cross-platform 复验**：更新 `platform-handoff.md`、`overview.md`、`.antigravity/memory/*` 及 `gallery-dl` 第三方许可证哈希，整理正规化工作树拓扑。

### P2（技术债 / 中期 — 模块拆分与未验项收口）

1. **大文件模块化拆分**：优先将 `telegram_send.rs`（1,954L）拆分为 `outbox_worker` / `retry_policy` / `credentials_guard`；将 `extension/src/content-core.js`（1,026L）拆分为 `dom-extractor` / `graphql-parser` / `button-ui`；将 `batch.rs` 内嵌的 900+ 行测试迁入 `batch/tests.rs`。
2. **补齐剩余实机验证队列**：执行便携式 Updater 跨版本下载校验实机闭环、Telegram 实机发送回归，以及 `100% DPI` 桌面端视觉巡检。

---

## 4. New Feature Proposals（按 ROI 排序的新功能提案）

### 提案 1：本地归档媒体库浏览与全文检索页（Local Archive Library & Search）
- **功能名称与目标**：在 Desktop 新增「归档库」主导航页，支持按作者（`@username`）、关键词（推文正文）、标签（`TagEngine`）、媒体类型（图/视频）与时间范围检索已归档推文，内置缩略图网格预览与「一键打开本地归档文件夹 / 原帖链接」。
- **解决的痛点 / 使用场景**：当前 XArchive 只有「任务队列」视角，归档了几千条推文后，用户想回顾某位画师的作品或查找某条推文只能去资源管理器翻找目录；增加归档库视图能直接把工具从「一次性下载器」升级为完整的「本地优先归档管理器」。
- **架构契合度与涉及模块**：100% 复用现有 SQLite `tweets` / `users` / `user_names` / `media` / `tags` 表（[`crates/xarchive-storage`](../../crates/xarchive-storage)）与 Tauri 本地文件协议/打开目录命令（[`desktop/src-tauri/src/commands`](../../desktop/src-tauri/src/commands)），无需引入外部索引服务（可利用 SQLite `LIKE` 或轻量 FTS5 虚拟表）。
- **预估复杂度与回归风险**：**Medium**（只读查询与独立新页面，不触碰下载与恢复事务主链路，回归风险 **Low**）。
- **Ownership 归属**：`CROSS_PLATFORM_OWNER`（存储查询与 React 页面）+ `WINDOWS_PLATFORM_OWNER`（Windows Explorer 打开路径与 WebView2 本地图片渲染验证）。
- **MVP 最小可行实现范围**：分页查询已归档 `tweets`（`archived_at IS NOT NULL`）+ 作者/正文关键词过滤 + 列表/卡片展示（正文、首图预览、媒体数、归档时间）+「打开本地文件夹」按钮。

### 提案 2：书签（Bookmarks）与喜欢列表（Likes）流式批量归档
- **功能名称与目标**：支持在 X 的 `https://x.com/i/bookmarks`（书签）页面直接启动拦截式流式批量归档（含「增量归档新收藏书签」）。
- **解决的痛点 / 使用场景**：重度 X 用户最核心的高频归档场景除了「追更特定画师主页」，就是「平时随手点书签，定期把书签里的图文视频集中归档到本地并同步 Telegram」，而第三方外部工具（包括 `gallery-dl`）对书签接口的反爬与翻页稳定性极差。
- **架构契合度与涉及模块**：高度复用现有 `extension-batch-discovery` 架构——仅需在 [`page-interceptor.js`](../../extension/src/page-interceptor.js) 扩展匹配 `Bookmarks` GraphQL 操作名，复用完全相同的 `parseGraphqlTweetResult`、游标直连翻页、软限流以及 Desktop `archive_batches`（以 `@bookmarks` 虚拟批次源标识）派发与完整性去重管线。
- **预估复杂度与回归风险**：**Low–Medium**（复用 90% 现有拦截与批次派发管线，回归风险 **Low**）。
- **Ownership 归属**：`CROSS_PLATFORM_OWNER`（协议/批次源标识与扩展拦截规则）+ `WINDOWS_PLATFORM_OWNER`（Edge 实机书签翻页验证）。
- **MVP 最小可行实现范围**：在 `/i/bookmarks` 页面悬浮批量助手中开放「批量抓取全部/增量书签到 Desktop」，拦截 `Bookmarks` GraphQL 响应并复用 `AccountBatchDiscoveryChunk` 流式入库下载。

### 提案 3：已关注账号「一键增量巡检队列」（Multi-Account Watchlist Incremental Sync）
- **功能名称与目标**：基于历史已归档账号列表（或用户勾选的关注列表），在 Desktop「账号归档」页提供「已归档账号增量同步」面板，一键为所选账号按各自的 `last_archived_at` 顺序排队创建增量抓取批次。
- **解决的痛点 / 使用场景**：追更 10–30 个创作者时，目前仍需逐一打开主页或逐个输入用户名点「从上次归档至今 -> 创建」；聚合为关注清单后可一键顺序增量同步最新作品。
- **架构契合度与涉及模块**：直接复用刚落地的 `Database::account_last_archived_at`（[`tweets.rs`](../../crates/xarchive-storage/src/database/tweets.rs#L322-L353)）、`users`/`archive_batches` 历史账号统计与现有 `create_account_batch` 顺序调度，无需新建后台守护服务。
- **预估复杂度与回归风险**：**Medium**（需控制多批次串行排队避免并发触发 X 15 分钟 300 次软限流，回归风险 **Low–Medium**）。
- **Ownership 归属**：`CROSS_PLATFORM_OWNER`。
- **MVP 最小可行实现范围**：从 `archive_batches` / `user_names` 列出历史归档过的账号及其 `last_archived_at`，支持多选后按队列逐个（前一批次完成后启动下一批次）发起 `since = last_archived_at` 的增量批次。

### 提案 4：归档完整性巡检与一键补齐（Archive Health Audit & Repair）
- **功能名称与目标**：在「存储设置 / 归档库」提供手动触发的「归档完整性校验」，扫描已归档目录是否存在缺图、文件被误删或大小/SHA-256 不一致，并支持将残缺推文一键重新加入下载队列补齐。
- **解决的痛点 / 使用场景**：用户手动整理本地磁盘文件夹、迁移硬盘后可能误删部分媒体文件，导致数据库认为「已归档」而跳过下载；巡检功能可发现并修复磁盘与 SQLite 事实不一致。
- **架构契合度与涉及模块**：底层核心校验函数 `evaluate_archive_completeness`（含 fast 大小检查与可选 SHA-256 摘要校验）**已经存在于** [`archive_completeness.rs`](../../crates/xarchive-storage/src/archive_completeness.rs)；只需封装一个分页扫描 Tauri 命令与前端进度/修复按钮。
- **预估复杂度与回归风险**：**Low**（底层算法已完备并有充分单测，回归风险 **Low**）。
- **Ownership 归属**：`CROSS_PLATFORM_OWNER`。
- **MVP 最小可行实现范围**：提供 Fast（文件存在 + 字节大小）与 Deep（SHA-256）两档扫描报告，列出缺失/损坏的 `tweet_id` 并支持一键重新提交归档任务。

---

## 5. Suggested Next Batch（下一轮开发 Batch 推荐组合）

建议将下一轮开发拆分为 **「先稳固 `v0.3.1` 正式版收口 Batch，再开启 `v0.4.0` 增量功能 Batch」** 两步走：

1. **[P0 必做] 修复 `direct_media_bypass` 元数据完整性与 403 刷新对齐**：扩展 GraphQL 提取补齐 `text` / `display_name` / `reply_to` / `quoted_tweet` / `media_id` 透传，缺失时安全回退 `gallery-dl extract`。（`dev` @ `14f82ae` 已实现，待 Windows 实机复验）
2. **[P0 必做] 扩展发现真流式派发 + 超时保护 + 双向暂停/取消闭环**：首包 chunk 触发派发、`DIRECT_MEDIA_CACHE` 有界淘汰、90s 发现断流超时收敛、Desktop 暂停/取消联动扩展及 `user_stopped` 映射为 `PAUSED`。（`dev` @ `14f82ae` 已实现，待 Windows 实机复验）
3. **[P0 必做] 滞留孤儿任务（`recovery refused`）手动重置/取消与 `batch_candidates.job_id` 清理**：消除界面上永远卡在「下载中」无法清理的历史僵尸任务。（`dev` @ `14f82ae` 已实现，待 Windows 实机复验）
4. **[P1 顺带收口] 补齐 `media_kind`（仅图/仅视频）批次过滤 + 修复 `清空显示` 分页展示与 `windows-release.yml` `--prerelease` 自动识别 + 同步 `platform-handoff.md` / `overview.md`**，随后合入 `main` 发布 **`v0.3.1` GA**。（`dev` @ `14f82ae` 已实现，待 Windows 实机复验与收尾）
5. **[后续 `v0.4.0` 优先新功能]**：优先推荐 **提案 2（Bookmarks 书签批量归档）** 与 **提案 1（本地归档库浏览与检索页）**，配合 **P2 大文件模块化拆分** 与 **Linux Cross-platform 复验** 分批推进。
