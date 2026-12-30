# Phase 13B / 13B-1 Windows 实机签收证据归档（Codex Skydive）

> **证据性质说明**：本报告归档 **外部实机验收证据**，由 Codex 使用 Skydive 在 Windows 真实环境与现有 Edge 登录态下于 `2026-12-30` 执行并获得用户认可。本记录保留真实来源、产物身份与适用边界，不与自动化回归测试或正式 CI 发布产物混为一谈。

## 1. 验收结论与阶段状态

| 项目 | 状态 |
|---|---|
| 签收日期 | `2026-12-30` |
| 签收状态 | `PHASE13B1_SKYDIVE_PASS` |
| Phase 13B Watch 诊断 UI 与 SQLite 0029 持久化 | `CLOSED` (`PASS`) |
| Phase 13B-1 历史书签并发回填新建额度隔离与防误标保护 | `CLOSED` (`PASS`) |
| Phase 13B 整体验收 | `ACCEPTED` |
| 后续发布建议 | `GO`（准备 `v0.7.0` 正式版清单，停在 `main` 合并与打标签前待确认） |

## 2. 验收产物与环境身份

- **Git 基线**：`dev` @ `0a83a77ebf8957a846dde16911e9b9c09f71decd`（`v0.7.0-pre2`）+ Phase 13B / 13B-1 未提交源码修改。
- **验收便携包（隔离临时目录）**：`%TEMP%\tw2tg-phase13b1-build\XArchive-v0.7.0-pre2-phase13b1-windows-x64-full.zip`
  - **ZIP SHA-256**：`3E0ABF65AEF4B27602E1C03516D9A529A0BDD0635AD4B0828F6E23E5B8721F0F`
  - **Desktop (`xarchive-desktop.exe`) SHA-256**：`F9B81DDAA1B205F748F8842045C06626F8C673B973004F0DE46007D3FDFC4C40`
  - **Debug Desktop (`xarchive-desktop_debug.exe`) SHA-256**：`59F931A6447B12D7BA19B210C605804D18298DF1F4D2D98B9DF78DC657BCAAA5`
  - **Worker (`sidecar\xarchive-downloader\xarchive-downloader.exe`) SHA-256**：`CA38BFC24C99182E1ED2E1CC8FBEE3FE954DE30178294BC2F57BE9AAB09CB546`
  - **`gallery-dl` (`sidecar\gallery-dl\gallery-dl.exe`)**：版本 `1.33.0-dev:2026.12.07`，SHA-256 `51D940617A67EAB75C4B4401D786A9E423652F80759D33F38926C9F168E7079A`
- **运行环境**：
  - 执行器：Codex Skydive + 现有 Edge 登录态 + 全新隔离便携目录（无真实数据库污染、不发送 Telegram）。

## 3. 背景对照：Phase 13B 初测发现 vs Phase 13B-1 修复结果

- **Phase 13B 初测（`tw2tg-phase13b-build`）**：
  - Watch 运行诊断 UI（`发现 N · 新建 X · 复用 Y · 跳过 Z`、中文 `stop_reason` badge、书签卡片回填状态 badge 及操作按钮）与 SQLite `0029_watch_run_diagnostics_and_backfill.sql` 诊断持久化均验证 **PASS**。
  - 实机复现缺陷：首轮常规同步新建 26 条任务后、未等下载完成立即触发历史回填（`max_tweets_per_run = 26`），Sidecar 正确发现 52 条候选（`stop_reason = MAX_NEW_CANDIDATES`），但 `dispatch.rs` 将 23 条活跃复用任务计入 `dispatch_limit = 26` 配额，导致本轮仅新建 3 条任务、其余 23 条未知历史书签被 `FILTERED_LIMIT` 截断。
- **Phase 13B-1 修复验证（`tw2tg-phase13b1-build`）**：
  - `batch/{selection,dispatch}.rs` 将可选候选筛选与新建额度隔离，活跃任务幂等复用（`reused += 1`、`submitted += 1`）及 `ALREADY_ARCHIVED` 跳过不再消耗 `created < dispatch_limit` 配额；
  - `BatchDispatchPass` 与 `WatchRunOutcome::Succeeded` 透传 `filtered_limit_count`，`WatchScheduler` 仅在 `SOURCE_EXHAUSTED` / `EMPTY_SOURCE` **且 `filtered_limit_count == 0`** 时才自动切为 `completed`。

## 4. Phase 13B-1 三轮实机签收结果

| 轮次 | 场景 | 关键实测结果 | 结论 |
|---|---|---|---|
| 第一轮 | 常规书签 Watch（`max_tweets_per_run = 26`） | `created = 26`，`stop_reason = MAX_CANDIDATES` | **PASS** |
| 第二轮 | 首轮任务活跃在途时立即触发历史书签回填 | `created = 26`，`reused = 24`，`filtered_limit = 0`；SQLite 独立任务总数 `52`，同推文重复创建 `0` | **PASS** |
| 第三轮 | 停止历史回填后执行常规增量同步 | 命中 `stop_reason = KNOWN_BOUNDARY`，恢复增量早停边界 | **PASS** |

## 5. 窗口关闭退出策略核查结论（Skydive 尾注项）

针对实机收尾阶段观察到的“点击关闭窗口后进程短暂驻留后台”现象，核查 `desktop/src-tauri/src/lib.rs`、`desktop/src-tauri/src/executor/runtime.rs` 与 `desktop/src-tauri/src/watch/scheduler.rs`：

- `desktop/src-tauri/src/lib.rs` **未配置**系统托盘或 `CloseRequested` `prevent_close` 拦截逻辑；关闭主窗口直接触发标准 `tauri::RunEvent::Exit`。
- 退出路径依次停止 `ReconcileWatcher` 与 `WatchScheduler`，写出自动迁移快照，随后释放 `RuntimeState` 并触发 `JobExecutor::drop`（调用 `self.handle.shutdown()` + `worker.join()` + `runner.join()`）。
- **结论**：当下载队列为空时关闭窗口会立即退出且残留进程数为 `0`（已在 `v0.7.0-pre2` 冒烟中验证）；当存在正在下载的活跃任务（如 `DOWNLOADING = 1`）时，进程会等待当前在途 `runner` 操作优雅收尾后再退出，以避免 SQLite 或媒体文件半写入损坏。该行为属于既有优雅退出设计，并非 Phase 13B 引入的僵尸驻留缺陷，本次保持既有实现并在 `v0.7.0` 发行说明中注明。

## 6. 未覆盖实机边界说明

以下两个边界未在本轮真实 X 书签账号下触发实机分支，但已由确定性自动化单测/集成测试覆盖：

1. **自然触底 `SOURCE_EXHAUSTED`（真实全量书签扫底）**：自动化覆盖见 `sidecar/tests/test_discovery_backfill.py` 与 `desktop/src-tauri/src/watch/backfill_tests.rs`（含 `filtered_limit_count > 0` 不误标 `completed`、`filtered_limit_count == 0` 自动切换 `completed`）。
2. **顶部新增 `K > 0` 书签的常规增量同步**：自动化覆盖见 `sidecar/tests/test_discovery.py`、`desktop/src-tauri/src/watch/tests.rs` 与 `desktop/src-tauri/src/batch/tests.rs`。
