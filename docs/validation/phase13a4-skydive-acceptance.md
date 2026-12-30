# Phase 13A-4 Windows 实机签收证据归档（Codex Skydive）

> **证据性质说明**：本报告归档 **外部实机验收证据**，由 Codex 使用 Skydive 在 Windows 10.0.29728 真实环境与现有 Edge 登录态下于 `2026-12-30` 独立执行并获得用户认可。本记录保留真实来源、时间、产物身份与适用边界，不与后续自动化门禁或正式 CI 发布产物混为一谈。

## 1. 验收结论与阶段状态

| 项目 | 状态 |
|---|---|
| 签收日期 | `2026-12-30` |
| 签收状态 | `PHASE13A4_SKYDIVE_PASS` |
| P1-03（Watch 书签增量边界与任务计数） | `CLOSED` (`PASS`) |
| Phase 13A 整体验收 | `ACCEPTED` |
| `v0.7.0-pre2` 发布建议 | `GO`（需由 `v0.7.0-pre2` 正式源码重新构建发布产物） |

## 2. 验收产物与环境身份

- **Git 基线**：`dev` @ `3618f59d88788b5b6d1a63c6975bde3e9bbb7893` + Phase 13A-4 未提交源码修改。
- **验收便携包（隔离临时目录）**：`%TEMP%\tw2tg-phase13a4-build\XArchive-v0.7.0-pre1-phase13a4-windows-x64-full.zip`
  - **ZIP SHA-256**：`FBC7FFE8A39FF357CC76EA2D334C4136C226865C19F0E677F2F3A8191C5E4FAE`
  - **Desktop (`xarchive-desktop.exe`) SHA-256**：`616594A55AA2CB671A9394A5F59B31D9AF2579BFA3E33DD3B34033A2A364DA4C`
  - **Worker (`sidecar\xarchive-downloader\xarchive-downloader.exe`) SHA-256**：`9EBE08066A86973C398B07BC95C87351C8D5B7A65D9D42940F08EEB27DDDD393`
  - **`gallery-dl` (`sidecar\gallery-dl\gallery-dl.exe`)**：版本 `1.33.0-dev:2026.12.07`，SHA-256 `51D940617A67EAB75C4B4401D786A9E423652F80759D33F38926C9F168E7079A`
  - 以上四项哈希在实机验收前均已完整核验匹配。
- **运行环境**：
  - OS：`Windows 10.0.29728`
  - 执行器：Codex Skydive + 现有 Edge 登录态 + 全新隔离便携目录
  - 初始状态：SQLite `jobs = 0`，`Extension WebSocket = CONNECTED`

> 注意：上述便携包为 `pre1-phase13a4` 验收产物，并非最终 `v0.7.0-pre2` GitHub Release 产物。正式发布产物须由 `v0.7.0-pre2` 对应源码通过正式流水线重新构建。

## 3. 背景对照：Phase 13A-3 失败现象 vs Phase 13A-4 修复结果

- **Phase 13A-3 复现缺陷**：
  - 在相同配置（`max_tweets_per_run=26`、`max_candidates=52`、`consecutive_known_stop=5`）下，首轮结束后 `DOWNLOADING=1, QUEUED=25`，立即触发第二轮时：
    - 仅以 `tweets.archived_at IS NOT NULL` 构造已知 ID，导致尚未完成归档的活跃任务未参与书签提前终止，第二轮仍扫描满 52 条并触发 `MAX_CANDIDATES`；
    - `watch/runner.rs` 将 `new_enqueued_count` 赋值为 `pass.submitted`，把 24 条复用已有 `job_id` 的候选误计为新创建任务（实测 `new_enqueued_count = 26`，而 SQLite 实际新增仅 2 条）。
- **Phase 13A-4 修复验证**：
  - 书签已知 ID 扩展纳入活跃及完成态归档任务（排除 `FAILED`/`CANCELLED`/`INTERRUPTED`/`AUTH_REQUIRED` 及未提交候选），并按 `(st_mtime_ns, path)` 保持 Sidecar 候选顺序；
  - `BatchDispatchPass` 精确拆分 `submitted`、`created`、`reused`、`skipped`，`new_enqueued_count` 改为 `pass.created`，并在 `lifecycle.rs` 使用 `TransactionBehavior::Immediate` 保障并发原子性。

## 4. P1-03 实机双轮 Watch 验收数据

### 4.1 实机配置

```text
Global Watch: OFF
Bookmarks target: ENABLED
max_tweets_per_run: 26
max_candidates: 52
consecutive_known_stop: 5
Trigger: manual
```

### 4.2 两轮 Watch 运行结果

| 指标 | 第一轮 | 第二轮 |
|---|---:|---:|
| `started_at` (UTC) | `2026-12-30T02:31:01Z` | `2026-12-30T02:31:17Z` |
| `finished_at` (UTC) | `2026-12-30T02:31:12Z` | `2026-12-30T02:31:26Z` |
| 耗时 | `11s` | `9s` |
| `trigger_kind` | `manual` | `manual` |
| `status` | `SUCCEEDED` | `SUCCEEDED` |
| `discovered_count` | `52` | `5` |
| `new_enqueued_count` | `26` | `0` |
| `error_code` | `NULL` | `NULL` |

第一轮结束时任务队列状态：`DOWNLOADING = 1`、`QUEUED = 25`。第二轮在第一轮结束后恰好 5 秒启动，未等待第一轮媒体下载完成。

### 4.3 `DiscoveryStats` 实测记录

| 字段 | 第一轮 | 第二轮 |
|---|---:|---:|
| `raw_records` | `52` | `5` |
| `parsed_records` | `52` | `5` |
| `rejected_records` | `0` | `0` |
| `filtered_records` | `0` | `0` |
| `emitted_candidates` | `52` | `5` |
| `stop_reason` | `MAX_CANDIDATES` | `KNOWN_BOUNDARY` |

第二轮扫描候选数由 `52` 降至 `5`（减少 `90.38%`）。

### 4.4 `watch_dispatch_summary` 实测记录

| 字段 | 第一轮 | 第二轮 |
|---|---:|---:|
| `known_ids_count` | `0` | `26` |
| `submitted_count` | `26` | `4` |
| `created_count` | `26` | `0` |
| `reused_count` | `0` | `4` |
| `skipped_count` | `26` | `1` |

第二轮 5 条候选中：4 条复用已有活跃任务、1 条因 `ALREADY_ARCHIVED` 跳过、0 条创建新任务。

### 4.5 SQLite 只读交叉核验（`mode=ro`）

| 核验项 | 结果 |
|---|---:|
| 第一轮候选数 | `52` |
| 第二轮候选数 | `5` |
| 两轮候选交集 | `5` |
| 第二轮新增候选 | `0` |
| 第二轮实际新增 jobs | `0` |
| 第二轮复用相同 `job_id` | `4` |
| 第二轮 `ALREADY_ARCHIVED` | `1` |
| 累计 `SUBMITTED` 记录 | `30` |
| 独立 `job_id` | `26` |
| `jobs` 总数 | `26` |
| 独立 `tweet_id` | `26` |
| 同推文重复创建任务数 | `0` |
| `telegram_archive_intents` | `0` |

计数恒等式核验：
- `actual_created_jobs = created_count = watch_runs.new_enqueued_count = 0`
- `actual_reused_jobs = reused_count = 4`
- `emitted_candidates = created_count + reused_count + skipped_count = 0 + 4 + 1 = 5`

## 5. 同阶段已关闭项目与证据来源区分

| 项目 | 结果 | 证据来源与摘要 |
|---|---|---|
| P1-01 | `PASS` | Phase 13A-3/13A-4 实机：真实书签跨页发现 52 条候选 |
| P1-02 | `PASS` | 此前构建（Phase 13A-2）实机：离线约 50 秒后自动重连，恢复耗时约 27.68 秒，峰值单连接（代码在 13A-4 未变更） |
| P1-03 | `PASS` | 本轮 Phase 13A-4 实机：第二轮命中 `KNOWN_BOUNDARY`，`created_count = 0`，`reused_count = 4` |
| P2-03 | `PASS` | 此前构建（Phase 13A-2）实机：WebSocket 约 3.32 秒恢复，侧栏与工作台约 3.74 秒自动更新（代码在 13A-4 未变更） |
| `gallery-dl` 成品一致性 | `PASS` | 固定版本 `1.33.0-dev:2026.12.07` 及 SHA-256 一致 |
| PyInstaller Worker 入口 | `PASS` | 成品入口正常，真实 Watch 执行成功 |

## 6. 覆盖边界与验收收尾

- **未触发实机分支**：本次实机第二轮期间书签顶部无新增帖子，真实新增 `K > 0` 场景未在实机触发；该场景已由自动化单元测试与 Sidecar/Watch 回归测试覆盖（`test_bookmarks_discovery_new_larger_ids_written_before_known_smaller_ids_not_missed`、`watch::tests` 与 `batch::tests` 24+2 / 22+4 计数回归），并保留为 Phase 13B 实机补验候选。
- **历史书签补抓边界**：首轮发现 52 条并按 `max_tweets_per_run = 26` 提交后，剩余 26 条候选保持 `FILTERED_LIMIT` 且不进入已知 ID；后续增量 Watch 若顶部未形成连续 5 条已知边界会自然补抓，位于连续 5 条已知边界以下的历史旧书签需通过手动账号/书签批量任务或提高单轮上限回填。
- **环境清理确认**：隔离版 Desktop 已关闭、残留进程数为 0、临时 Edge 标签页已关闭、未发送 Telegram、未改动用户正式扩展/Native Host 注册表及正式数据库，`git diff --check` 返回 0。
