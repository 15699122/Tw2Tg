# 仓库文件职责地图

本文说明人工维护文件的职责、入口、运行关系和测试位置。生成物、缓存、依赖和机器本地数据不逐文件登记。

## 根目录

持续目标流程入口：[`../development/continuous-goal-execution.md`](../development/continuous-goal-execution.md)
定义多批次执行、停止条件和续跑提示词；由根 AGENTS 与 agent-tooling 路由，
读取 Plan 并更新 platform-handoff 游标，不替代验证/所有权规则。
维护时运行 `node scripts/docs-audit.mjs` 与 `git diff --check`；不维护机器本地配置。

| Path | 职责 | 维护说明 |
|---|---|---|
| `README.md` | 用户和项目概览 | 不写验证历史和内部 Plan |
| `AGENTS.md` | Agent 强制开发与文档治理规则 | 只保留规则摘要，详细流程链接到 `docs/` |
| `Cargo.toml` | Rust workspace 成员和共享 lint/license | 新 crate 必须加入 workspace 并更新本地图 |
| `package.json` | Node workspaces 和根级命令；`postinstall` 触发 WDIO 依赖兼容补丁（`@wdio/tauri-service` 横幅正则 + `@wdio/native-core` `shell: false`） | 命令变化同步 `docs/development/setup.md`；`postinstall` 必须保持幂等、无网络副作用，且不得借机修改业务代码或依赖版本 |
| `rust-toolchain.toml` | 固定 Rust toolchain 版本与 `rustfmt`/`clippy` 组件（ENG-16），使本地与 CI 解析同一编译器 | 升级 channel 必须有意识地单独提交，并重跑 Linux 验证集与相关 Windows 队列项；不得为了让构建通过而临时改动 |
| `scripts/check-architecture.mjs` | 模块化架构检查器：文件类别行数上限、已评审基线增量、JS/TS 相对导入环、声明边界违规、基线重命名与不可解析导入 | 基线是评审快照，只允许显式提交更新，禁止 CI 自动重写；策略在 `architecture-policy.json`，例外在 `architecture-exceptions.json`，规则见 [`docs/architecture/MODULAR_DESIGN_POLICY.md`](../architecture/MODULAR_DESIGN_POLICY.md)；单元测试 `scripts/check-architecture.test.mjs` |
| `crates/xarchive-storage/src/file_store/tests/` | `file_store.rs` 的内联测试分区（P12a）：`path_safety.rs`、`try_staging.rs` | 生产结构未变；13 个测试逐字迁移，`temp_root` 留在父 `mod tests`；符号链接与穿越断言未改 |
| `desktop/src-tauri/src/archive/completion_tests/` | `archive.rs` 的内联测试分区（P12b）：`completion_settings.rs`、`attempt_staging.rs`、`writer_drain.rs` | 生产结构未变，`PendingArchivePublication` 仍 move-only、字段私有、由 `finalize` 消费；9 个测试逐字迁移；2 个 `#[ignore]` 与 `#[cfg(target_os = "linux")]` 随测试进入 `writer_drain`，Desktop ignored 仍 13 |
| `desktop/src-tauri/src/runtime/tests/` | `runtime.rs` 的内联测试分区（P12b）：`startup_recovery.rs`、`telegram_provider.rs`、`executor_transport.rs`、`sidecar_args.rs` | 生产结构未变，`RuntimeState` 组合根生命周期未拆；11 个测试逐字迁移；`browser_tool_compatibility_tests` 原为独立模块，位置未动 |
| `desktop/src-tauri/src/websocket_transport/tests/` | `websocket_transport.rs` 的内联测试分区（P12b）：`state_and_defaults.rs`、`authentication.rs`、`deadline_and_lifecycle.rs`、`preauth_limits.rs` | 生产结构未变，认证/deadline/连接状态/stop 仍是同一状态机；12 个测试逐字迁移，`client`/`credentials` 两个 helper 留在父模块 |
| `crates/xarchive-download/src/supervisor/tests/` | `supervisor.rs` 的内联测试分区（P12c）：`secret_lifecycle.rs`、`command_line.rs`、`debug_redaction.rs`、`network_proxy.rs` | 生产结构未变，spawn/wait/terminate/Drop 仍内聚；14 个测试逐字迁移，`config` helper 留父模块；一处 `super::super::super::tests::` 路径因多一层模块而调整 |
| `crates/xarchive-workflow/src/writer_lifecycle/` | `writer_lifecycle.rs` 的两个测试模块外置（P12c）：`lifecycle_tests.rs`、`tests.rs` | 生产结构未变，permit/evidence 构造权限与借用/消费语义未触碰；两个 `#[cfg]` 属性与 10 个测试全保留，两个同名测试函数分属各自模块、未合并去重 |
| `crates/xarchive-protocol/src/sidecar_v2/tests/` | `sidecar_v2.rs` 的内联测试分区（P12a）：`extract.rs`、`discovery.rs`、`download.rs`、`rejection.rs`、`fixtures.rs` | 生产结构未变；14 个测试逐字迁移，共享 helper 留在父模块；`include_str!` 层级随目录深度由 `../../../` 改为 `../../../../../` |
| `desktop/src-tauri/src/config/tests/` | `config.rs` 的内联测试分区（P12a）：`exchange.rs`、`logging.rs`、`network_proxy.rs`、`telegram.rs`、`paths.rs` | 生产结构未变；34 个测试逐字迁移，`load_document` 留在父 `mod tests` |
| `desktop/src-tauri/src/proxy/tests/` | `proxy.rs` 的内联测试分区（P12a）：`routing.rs`、`client_cache.rs`、`redaction.rs`、`socks.rs` | 生产结构未变；21 个测试逐字迁移；165 行 resolver 假体（含 `struct`/`impl`）留在父模块 |
| `docs/architecture/modules/` | 已拆分模块的职责说明，按 [`module-template.md`](../architecture/module-template.md) 模板编写 | 每个新增或被拆分出的模块必须有对应说明；说明描述职责与契约，不是验证记录，也不得替代 gate 状态 |
| `.env.example` | 非敏感本地配置示例 | 不放真实凭据 |
| `THIRD_PARTY_NOTICES.md` | 第三方运行时和依赖许可证说明 | 按实际分发内容维护 |

## Rust crates

F3 exchange boundary: Core `record_exchange.rs` validates versioned JSON/YAML,
including nested allowed fields and duplicate keys without changing legacy
metadata readers. Storage `record_evidence.rs` checks local evidence;
`database/tweets.rs` exposes canonical metadata readback for export. Desktop
`commands.rs` connects preview/download-record apply/export/cancellation; archive
apply uses the approved P1 directory mapping on Linux. Migration
`0020_record_exchange_ledger.sql` stores complete version/kind/account/tweet
transcripts; `record_import.rs` commits ledger and archive/media facts atomically.
Regression tests live in `record_import/tests.rs` and `record_evidence.rs`.
Archive export revalidates published facts and supports imported Tweet IDs.
Windows apply remains Windows-owned implementation work. The frontend
`src/lib/record-import.js` preserves original selected indices; regressions live
in `desktop/test/record-import.test.mjs` and native dashboard E2E IPC checks.

| Path | 入口/职责 | 维护与测试 |
|---|---|---|
| `crates/xarchive-core/src/` | Job 状态、重试策略、TagEngine、稳定用户目录名和领域模型 | 纯 Rust 单元测试；不依赖 Tauri、SQLite 或平台 API |
| `crates/xarchive-protocol/src/` | `lib.rs` 组合并 re-export 公共 API；`browser.rs` 负责 Browser 消息和 Tweet 校验；`sidecar_v2.rs` 负责 Sidecar v2 extraction/download 命令与事件（`download` 命令携带绝对 `staging_dir`，`DownloadResult` 校验 staging 相对路径）；`media.rs` 定义 commit 路径使用的 durable `DownloadFile`；`jsonl.rs` 负责 JSONL 编解码；`error.rs` 负责协议错误 | 修改时同步 `shared/protocol-schema/`、Extension、Sidecar 和 Native Host；v1 Sidecar 命令/事件类型已在 U8 删除，不得重新引入 |
| `crates/xarchive-native-host/src/` | Native Messaging framing、请求校验和 forwarding 核心；`error.rs` 错误、`framing.rs` 编解码、`forwarding.rs` 转发 | framing/transport fake 测试；Windows endpoint 在平台层验证 |
| `crates/xarchive-sidecar-supervisor/src/` | `lib.rs` 管理进程生命周期，`error.rs` 定义监督错误，`events.rs` 定义事件，`readers.rs` 解析 stdout/stderr 并只接受 protocol v2 event（其他版本记为 `ProtocolError`）；`send_v2_discover` 以 batch id 作为 v2 `job_id` 发送 `discover` | `spawn_ready_v2` capability handshake、v2 event 解析、legacy protocol line 拒绝和真实 Python worker 测试；`readers.rs` 使用有界行读取（`MAX_OUTPUT_LINE_BYTES` 单行上限，ENG-05），stdout/stderr 共用该上限 |
| `crates/xarchive-storage/src/` | `lib.rs` 负责 Database 连接、migration 和模块组合；`database/users.rs`、`tags.rs`、`tweets.rs`、`jobs.rs`、`settings.rs`、`telegram.rs`、`batches.rs` 分别负责对应 repository；`error.rs` 定义 StorageError；`models.rs` 定义公开 persistence/profile models；`file_store.rs` 负责 staging、profile、hash、commit 和 reparse/path 防护（`archive_path` 供批次 skip 校验解析已提交归档路径；`resolve_within` 逐段校验中间目录 symlink/junction，ENG-03，`safe_staging_child` 在 job ID 校验后仍拒绝中间链接）；`metadata.rs` 负责 Sidecar metadata 归一化；`archive_service.rs` 负责本地归档提交和 profile refresh；`jobs.rs` 在 failure 落库前脱敏 URL/query secrets，事件查询正确表达可为空的 `payload_json`；migration 位于 `crates/xarchive-storage/migrations/`（`0005_account_batches.sql` 定义批次/候选，`0006_batch_discovery_paused.sql` 以表重建方式增加 `PAUSED` discovery constraint 并保留行/索引/FK） | storage 单元、v5→v6 保留/FK 升级测试、reparse 逃逸负向回归；repository 子模块共享 `Database.connection`，保持事务、migration 和 public API 不变 |
| `crates/xarchive-workflow/`（初始纯逻辑实现） | 定义 attempt identity、stale-attempt fence helper、ACTIVE/PREPARED/COMMITTED 转换；无 OS/SQLite/FileStore 依赖，无生产调用 | 单元测试覆盖 identity/fence/transition；OS coordination、文件重放、DB adapter 与 Desktop 接线未实现；多进程/平台适配契约仍需 `CROSS_PLATFORM_CHANGE_REQUIRED` |
| `crates/xarchive-download/src/` | `lib.rs` 组合并 re-export 公共 API；`model.rs` aria2 传输模型；`plan.rs` 从 typed extraction result 构建 allowlisted `MediaTransferPlan`；`driver.rs` aria2-only transfer driver；`refresh.rs` URL expiry 一次性 refresh 与 stable media matching；`rpc.rs` JSON-RPC 请求/响应和解析；`client.rs` loopback HTTP client；`supervisor.rs` aria2 进程生命周期；`error.rs` 错误模型 | plan/refresh/driver fake backend 测试和 fake HTTP server/配置测试；旧 `DownloadRouter` gallery-dl/aria2 fallback 已在 U8 删除，不得重新引入；`supervisor.rs` 的 RPC secret 经短期 owner-only `--conf-path` 文件传递，不进入 argv（ENG-13），proxy 凭据经子进程环境变量传递；真实 aria2/Windows 集成另行验证 |
| `crates/xarchive-telegram/src/lib.rs` | SecretStore abstraction、Telegram request/transport、formatter 和幂等发送契约；测试已按职责移入 `src/tests/` | `src/tests/` 内 contract、delivery/outbox/retry、upload、formatting/planning、cache 五组回归套件；Plan 见 `docs/development/telegram-local-bot-api-plan.md` |

## Desktop

| Path | 入口/职责 | 维护说明 |
|---|---|---|
| `desktop/src-tauri/src/main.rs` | Tauri native entry，调用 library `run()` | 保持极薄 |
| `desktop/src-tauri/src/lib.rs` | Tauri library 入口、模块组合、`ArchiveTweetRequest`、`run()`、Tauri command 注册和 Debug-only localhost MCP Bridge 注册 | 保持入口与模块组合职责；MCP Bridge 只在 Debug 构建注册并绑定 `127.0.0.1`；不承载归档、RuntimeState、平台或 aria2 业务实现 |
| `desktop/src-tauri/src/commands.rs` | App status（包含 database、Sidecar 和 executor 生命周期状态）、Sidecar 生命周期、Job 查询、executor submit/query/cancel/shutdown commands、archive root、archive/Extension 文件夹打开、Extension 文件状态和 runtime health commands；submit 负责短事务写入 BrowserTweet/user/Job/spec，真实 worker context 由 ExecutorRuntime 创建 | 保持 command API；submit 不得 lease 生产 Sidecar；真实 SQLite/Sidecar/FileStore/ArchiveService I/O 不得放回 RuntimeState 全局锁；Extension status 必须分离文件、Registry/Native Host 和浏览器 transport 状态，不得把文件存在误报为浏览器已连接；Windows registration side effects 应放在平台适配边界 |
| `desktop/src-tauri/src/archive.rs` | `ArchiveExecutionContext` resource bundle、`ArchiveExecutionJob` execution-port adapter、Browser user/relationship merge、v2 extraction/transfer 调用、ArchiveService 提交、Job 事件/失败状态 | 保持 metadata identity binding 和 context 独立资源 ownership；只通过 `production.rs` 的 v2 extraction/transfer orchestration 归档；`archive_tweet` 同步 fallback 已在 U8 删除 |
| `desktop/src-tauri/src/production/` | Desktop production 编排子模块目录（P8，2026-11-09）：`tool_compatibility.rs`（`revalidate_tool_compatibility`、`resolved_tool_version`、`executable_version`）、`discovery.rs`（`DiscoveryRequest`/`DiscoveryOutcome`/`execute_v2_discovery`）、`sidecar_operations.rs`（`extract_v2`、`download_v2`、`verify_downloaded_files`）、`transfer.rs`（aria2 transfer、两个 `transfer_once` 变体、`TransferAttemptFailure` 与 retained-owner drain、`transfer_with_one_refresh`、`ensure_same_media_collection`）、`result_mapping.rs`（`execute_gallery_dl_archive`、`media_type_name`） | containment 失败必须直接失败，不得 fallback 普通 spawn；retained owner 与其 drain、单次 refresh、媒体集合身份校验必须留在同一模块；fixture `production_transfer_fixture.rs` 经 `include!` 展开到 `production` 作用域，**未移动未修改**，父模块以 `pub(crate) use` 桥接原路径；aria2 真实验收仍未进行，不因拆分被视为完成 |
| `desktop/src-tauri/src/production.rs` | U7 production 编排兼容根（P8）：保留组合入口 `execute_v2_archive`（按 `use_aria2` 路由到 aria2 或 gallery-dl 路径）、模块声明、兼容重导出与两个测试模块 | `execute_v2_archive` 是唯一组合入口，不得把编排决策分散到子模块；extraction 路径上的 discovery/download 事件、discovery 与 download 路径上的 extraction 事件均按协议违规报错而不是静默忽略；不得写入 signed URL/header/GID durable metadata |
| `desktop/src-tauri/src/batch.rs` | 账号批次发现持久化与派发选择的兼容根（P6，2026-11-09）：仅保留共用错误辅助 `storage_error`/`truncate_message` 与未改动的测试模块；发现、选择、提交契约、派发协调已迁至 `batch/` 子模块并经 `pub(crate) use` 保留原路径 | 13 个测试路径仍为 `batch::d1_batch_tests::*` 与 `batch::tests::*`；`crate::batch::BatchFilters` 与 `crate::batch::spawn_batch_dispatch` 两个外部调用点不变；skip 仅表示「已提交归档目录 + 记录媒体文件均在磁盘上」，归档完整性判定仍属单 Tweet commit 路径；未知时间戳候选不因日期范围被静默丢弃 |
| `desktop/src-tauri/src/batch/` | Desktop 账号批次子模块目录（P6）：`discovery.rs`（`SKIP_*` 常量、`DiscoverySummary`、候选持久化与每次运行的 durable 状态）、`selection.rs`（`BatchFilters` 与 `exclusion`、选择扫描、批次上限、已归档判定、`candidate_archive_request`）、`submission.rs`（`inherited_execution_spec`、v4 metadata 快照）、`dispatch.rs`（`dispatch_batch_pass`、`BatchCancellationGuard` 与其 `Drop`、`reconcile_batch_candidates`、`spawn_batch_dispatch`、`spawn_account_batch`） | 子模块不扩大外部可见性：`mod batch;` 本就是 crate 私有；跨父子/兄弟访问一律用 `pub(in crate::batch)`，既有 crate 可见面保持 `pub(crate)`；筛选顺序、limit、已归档判定、execution spec 继承、取消 guard 的 Drop 清理与线程生命周期不得改变 |
| `desktop/src-tauri/src/executor.rs` | R1 Job executor command/state model；`ExecutorConfig`、`ProductionExecutionFactory`、`ExecutorRuntime`、`ArchiveApplicationService`、`JobExecutorHandle`、`JobPersistence`/`JobExecution` ports、独立 SQLite adapter、execution spec persistence、attempt fencing、recovery/completion/cancel/shutdown、运行中 cancellation、`ArchiveJobSubmissionAdapter`、execution result/error contract、ExecutorEvent/JobEvent 映射、bounded control worker 和 single active runner；测试已外置到 `executor/tests/`（P4，2026-11-09） | `ExecutorRuntime` 由 `RuntimeState` 持有，但 runner 通过 `ProductionExecutionFactory` 自主打开 Database/FileStore/Sidecar 并创建 ArchiveExecutionJob；control worker 不执行长 I/O；startup recovery 读取 final/staging facts 并执行 commit action；Windows 实际进程终止和文件锁行为仍需平台验证；`#[cfg(test)] mod tests;` 与 `#[cfg(all(test, unix))] mod session_boundary_tests;` 的模块路径保持不变 |
| `desktop/src-tauri/src/telegram_send/` | Telegram 发送能力子模块目录（P5，2026-11-09）：`credentials.rs`（rotation-resume 决策与已验证凭据激活）、`intent_planning.rs`（`ArchiveSendIntent` 及不可变计划排队/恢复）、`payload.rs`（version-1 快照重建、归档事实路径解析、过期 claim 恢复）、`delivery.rs`（单条/相册请求执行与 confirmed-file cache）、`runner.rs`（bounded claim 循环、lease heartbeat、generation 围栏、cooperative stop） | `mod telegram_send;` 本就是 crate 私有，子模块不扩大外部可见性；原公共路径经父模块 `pub use` 保留；`run_active_archived_sends_cooperative` 维持既有 `pub(crate)`（`telegram_worker.rs` 依赖），其余父子桥接全部是 `pub(in crate::telegram_send)`；30 个测试仍留在父模块 `telegram_send::tests::*`，未改名未移动；`auto_send_enabled` 是 archive 路径的纯配置谓词，留在父模块 |
| `desktop/src-tauri/src/commands/records.rs` | Record / configuration exchange 命令入口的兼容根（P7a，2026-11-09）：保留全部 **7 个** `#[tauri::command]`（`export_configuration_exchange`、`preview_configuration_exchange`、`apply_configuration_exchange`、`export_record_exchange`、`preview_record_import`、`cancel_record_import`、`accept_record_import`）与 `RecordImportWait`／`RECORD_IMPORT_CANCELLATION`；导出、导入文档解析、证据校验已迁至 `records/` 子模块 | `lib.rs` 的 7 处 `commands::records::<name>` 注册路径未改；`generate_handler!` 仍解析到同一批符号；取消注册与 `RecordImportWait` 必须同归属，不得分开；命令名、参数形状、序列化字段与错误字符串是已注册 IPC 契约，不得变更 |
| `desktop/src-tauri/src/commands/records/` | Exchange 命令子模块目录（P7a）：`export.rs`（批次与单记录导出、拒绝私有 URL/非便携路径）、`import_document.rs`（`RecordImportDocument` 与其 `parse`/`records`/`evidence`、根目录与 revision 绑定、三个预览响应类型）、`import_evidence.rs`（媒体探针 `record_import_media_probe`、维护 drain 后的整体复检 `verify_accepted_media_evidence`） | 子模块项只通过 `pub(super)` 暴露给 `commands::records` 子树；三个响应结构保持原 `pub(crate)`；导出不得被 UI 页大小截断；revision 变化必须使旧预览失效；过期或变更的证据不得只导入有效前缀 |
| `desktop/src-tauri/src/transport.rs` | Browser `ArchiveRequest`/`QueryStatus` 到 executor application service 的协议 transport adapter 兼容根（P7b，2026-11-09）：保留 `BrowserTransportAdapter` 与其全部 `impl`、协议错误映射（`error_response`/`error_error_code`）、`now_iso`，并统一 BrowserRequest 校验、request_id 保留、Job submit/query 响应 | Unix server 仅负责 framing、独立 SQLite persistence context 和短请求处理；Windows Named Pipe/ACL backend 仍属平台适配；不得将 Unix socket 测试外推为 Windows PASS；`crate::transport::{DesktopTransportServer, transport_endpoint}` 两个路径由 `#[cfg(unix)] pub(crate) use` 保留，外部调用点不得改动 |
| `desktop/src-tauri/src/transport/unix.rs` | Linux/Unix Desktop transport endpoint（P7b）：`DesktopTransportServer`（`MAX_ACTIVE_CONNECTIONS`、`CONNECTION_TIMEOUT`、`start`/`start_with_pairing`）、其 `Drop`（停止 accept、join 线程、删除 socket）、`handle_unix_connection`、`transport_endpoint` | socket 必须 `0600`（bootstrap 会发放凭据）；陈旧 endpoint 必须先替换；bootstrap 帧先于任何 Job 工作应答，pairing 不可用时 fail-closed 为 `DESKTOP_NOT_READY`；每连接独立 persistence context，且不得跨 transport I/O 持有 runtime 锁；`#[cfg(unix)]` 边界不得移除 |
| desktop/wdio.conf.mjs | WebdriverIO 本地 runner 与 @wdio/tauri-service 配置；根据 `WDIO_ADVANCED` 选择普通 smoke 或高级 plugin spec，解析 Tauri binary、Windows external Edge WebDriver、driver 端口、日志和环境变量；默认关闭 driver 自动安装/下载 | 普通 smoke 不启用高级 spec；高级 spec 使用 `wdio-e2e` artifact；Windows release workflow 负责固定并校验 tauri-driver/msedgedriver；Windows 原生验收结果写入验证文档 |
| `desktop/scripts/windows-ui-readiness-preflight.ps1` | Windows release UI gate 前置诊断：记录工具链/WebView2、进程/端口状态、Edge driver banner 兼容性，并直接启动最终 executable 做 10 秒进程 smoke | 仅用于 Windows 验证，不替代 WebDriver/Dashboard readiness；失败证据写入 workflow diagnostics 目录，不修改业务配置；banner 检查供诊断使用，不声明 service 已可创建 session |
| `desktop/src-tauri/src/executor/runtime/` | Executor runtime 子模块目录（P9，2026-11-09）：`startup.rs`（`impl ExecutorRuntime` 全部——构造、containment 供给、startup recovery 调用、shutdown/join）、`application_service.rs`（`ArchiveApplicationService` 与其 `impl`） | startup 只**调用**既有 recovery，不实现第二套恢复；containment 供给无环境推断、无 uncontained fallback；shutdown 必须 drain 并 join worker/runner 后才返回；service 只委派 admission/cancel 给 `JobExecutorHandle`，不自排队、不重复 admission；V2 enrollment 非显式供给时必须保持关闭；`ExecutorRuntime` 的两个构造器为 `pub(crate)`（比原 `pub(super)` 更宽，仍限 crate 内），是本次唯一的作用域放宽 |
| `desktop/src-tauri/src/executor/` | Desktop executor 子模块目录：`runtime.rs`（`ExecutorRuntime`、`ArchiveApplicationService`、`JobExecutorHandle`、`JobExecutor`、控制循环）、`session.rs`、`recovery.rs`、`factory.rs`、`containment.rs`、`contracts.rs`、`traits.rs`，以及 `tests/`（6 个责任分组 + 23 共享夹具 + 2 自启动选择器测试）与 `session_boundary_tests.rs` | 多个 crate 内模块通过 `crate::executor::*` 使用 `executor.rs` 重导出的类型；子模块保持在 `executor.rs` 的模块树内，不改变 crate 内路径；测试子模块经 `use super::*;` 取用父级夹具，祖先私有项对后代可见，不需要扩大可见性；`session_boundary_tests` 仅 Unix 编译，边界本身跨平台；P9 后 `runtime.rs` 保留 `JobRecord`、`Command`/`RunnerCommand`、`OwnedRunnerAdmission`、`CancellationRegistry`、`JobExecutor`/`JobExecutorHandle`、`run_runner`/`run_worker`/`handle_command`/`transition_job`/`cancel_job`/`sidecar_crash`，控制面不得被拆散 |
| `desktop/wdio.conf.mjs` | WebdriverIO 本地 runner 与 @wdio/tauri-service 配置；解析 Tauri binary、driver 端口、日志和环境变量；可显式钉住 msedgedriver 版本（`TAURI_DRIVER_EDGE_VERSION`/`EDGEDRIVER_VERSION`）、指定 tauri-driver 与 EdgeDriver 路径（`TAURI_DRIVER_PATH`/`EDGEDRIVER_PATH`，后者在 Windows 前置 PATH 并校验存在）、固定 WebView2 runtime（`WEBVIEW2_BROWSER_EXECUTABLE_FOLDER`）并关闭自动下载（`WDIO_AUTO_DOWNLOAD_EDGE_DRIVER=0`）；`WDIO_EDGE_BINARY_PROBE=1` 时把同一 app binary 额外写入 W3C `ms:edgeOptions`；`outputDir` 与 logDir 指向同一目录 | 普通 smoke 不启用高级 spec；高级 spec 使用 `wdio-e2e` artifact；上述通道默认关闭，默认 capability 形状不变（Windows 上 `tauri:options` 附带 `webviewOptions: {}`）；探针不得改动 `browserName`（`@wdio/tauri-service` 只接受 `tauri`/`wry`，Windows batch 3 已因此失败一次）；形状与透传由 `desktop/test/wdio-config.test.mjs` 覆盖，探针的实际转发结论仍只能在 Windows 取得并写入验证文档 |
| `desktop/scripts/wdio-tauri-service.mjs` | WDIO worker/launcher 适配层；复用官方 launcher，跳过依赖 `plugin:wdio` 的单窗口 focus probe，避免 service 与 spec 重复清理 mock/session；teardown 前快照 driver PID 与**实际分配的 driver 端口**（优先读 driver pool，缺失时回退配置端口对），teardown 后清理幸存进程树；win32 `taskkill` 失败会输出 exit code/stderr | 不改变普通 artifact 的 capability/guest JS 边界；高级 spec 负责显式 mock restore；端口快照必须在 `super.onComplete` 之前完成（上游会清空 driver pool）；Windows 实机回收仍需验证 |
| `desktop/scripts/run-wdio-advanced.mjs` | 跨平台启动高级 WDIO E2E，使用当前 Node 进程加载 workspace 的 WDIO CLI，并设置 `WDIO_ADVANCED`/`WDIO_CAPTURE_LOGS` | 不直接调用平台 `.cmd` shim；保持 Windows PowerShell/CMD 与 Linux 命令行为一致，并透传 runner 退出码 |
| `desktop/scripts/edge-driver-banner.mjs` | Linux 可验证的 Edge driver banner 兼容性诊断模型：复刻已安装 `@wdio/tauri-service@1.4.0` 的 `MSEdgeDriver x.y` 解析与 preflight 的双 banner 接受行为 | 仅用于测试基础设施诊断，不修改 UI 断言、Tauri capability、driver 版本、下载策略或生产行为；不声明已可用 session；Windows 结果仍以实机 `Driver: unknown`/session 证据为准 |
| `desktop/test/patch-wdio-tauri-service.test.mjs` | patch 脚本的幂等性、原 pattern 改写、已补丁识别、缺失 pattern 容忍和双 banner 契约测试 | 仅断言正则改写与脚本行为；不得把 Linux 补丁测试或 hook 存在性当作 WebDriver session/Dashboard readiness 证据 |
| `desktop/test/edge-driver-banner.test.mjs` | Edge driver banner 解析契约测试：已安装 service 只接受 legacy banner、preflight 诊断同时接受两种 banner | 固定诊断模型行为；不代表会话创建成功，也不替代 Windows 原生 UI readiness |
| `desktop/scripts/build-tauri-wdio.mjs` | 跨平台启动 `wdio-e2e` 专用 Tauri 构建，使用当前 Node 进程加载 Tauri CLI，并设置 `VITE_WDIO_E2E=1` | 不直接调用平台 `.cmd` shim；专用构建才注入 WDIO guest JS 和 `wdio-e2e` feature |
| `desktop/src-tauri/capabilities/wdio.json` | 专用 WDIO capability，授予 `wdio:default` 和测试窗口权限 | 不加入默认 capability；仅随 Debug/专用 E2E 验证使用 |
| `desktop/src-tauri/tauri.wdio.conf.json` | 高级 WDIO 构建的配置 overlay，只选择 `wdio` capability | 通过 `build:tauri:wdio` 使用；普通构建只选择 `default` |
| `desktop/e2e/specs/dashboard.e2e.mjs` | Tauri 原生窗口最小 DOM smoke，验证 Dashboard heading、main、导航和概览区域 | 必须在已构建的 Windows Tauri artifact 上运行；不能替代 Native Host、真实 IPC、DPI 或辅助技术验证 |
| `desktop/e2e/specs/wdio-plugin.e2e.mjs` | 高级 Tauri plugin E2E，验证 plugin availability、frontend execute、command mocking 和 cleanup | 必须使用 `build:tauri:wdio` artifact；Windows 日志桥接和 WebView2 行为仍需平台验证 |

| `desktop/e2e/support/native-startup.mjs` | 通用应用文档与窗口发现支持：窗口 handle 枚举、按产品标记（`#root`、`data-xarchive-startup`、fallback、title）识别应用文档、`waitForApplicationDocument` 状态机（`NO_WINDOW_HANDLES`/`ONLY_BLANK_DOCUMENTS`/`APPLICATION_DOCUMENT_NOT_FOUND`/`APPLICATION_DOCUMENT_FOUND`）、`waitForStartupContract`（root 存在 + `react_mount_completed` + fallback 缺失）、`snapshotSessionStart`（session 建立后初始 handle/URL/title 快照写入 `startup/session-start.json`）、失败时写入 `failure.json`、handle timeline、page source、screenshot（不再静默吞错） | 只使用标准 WebDriver 命令；不恢复 `plugin:wdio` focus probe；best-effort：采集异常不得改变用例判定或掩盖原始错误，读取失败记为 `<unavailable: …>`；证据输出到 `WDIO_LOG_DIR/startup`（兼容 `READINESS_DIAGNOSTICS`，默认 `desktop/test-artifacts/wdio/startup`，已 ignore）；取证不替代 Windows 人工观察 |
| `desktop/test/native-startup.test.mjs` | 上述支持模块的 Linux 单元测试，包含 blank document 识别、XArchive 文档标记识别、应用文档判断和 artifact 路径契约 | 作为 `desktop/test/` 状态的一部分，在 `desktop test` 阶段运行 |

| `desktop/scripts/patch-wdio-tauri-service.mjs` | 幂等的依赖补丁：把 `@wdio/tauri-service` 的 Edge WebDriver 版本横幅正则改为同时接受 `MSEdgeDriver` 与 `Microsoft Edge WebDriver`，并把 `@wdio/native-core` 的 `shell: process.platform === 'win32'` 改为 `shell: false`（含空格路径不再被 cmd 拆分）；只重写 `node_modules`，写入后校验，未命中模式仅告警 | 由根 `postinstall` 与 desktop `pretest:e2e*` 触发，`npm ci` 后即可用；不得改动业务代码、断言、capability 或 driver 版本；上游修复后应删除；行为由 `desktop/test/patch-wdio-tauri-service.test.mjs` 覆盖 |
| `docs/validation/windows-wdio-handoff.md` | WDIO Windows handoff 与配方历史入口；复用步骤逐步收敛至 `docs/validation/windows.md`，历史记录只读 | 新的通用 WDIO 执行步骤维护在 `windows.md`；当前任务以 `windows-queue.md` 为准，结果写入 `windows-validation-history.md` 或有明确标记的 legacy archive；本文件迁移状态 `NEEDS_REVIEW` |
| `desktop/src-tauri/src/runtime.rs` | RuntimeState、便携 root、config/cache/download/logs 路径初始化、SQLite 和 executor 初始化；管理 Native/WS transport 启停与 executor replacement | portable root 来自 `XARCHIVE_PORTABLE_ROOT`、`.exe` 父目录或受控 fallback；最终归档和 staging 使用分离根目录 |
| `desktop/src-tauri/src/websocket_transport.rs` | tungstenite 随机 loopback listener、精确 Origin/路径、首帧 ticket、读 deadline/预算、连接/帧限额、worker shutdown 和 Browser adapter 转发 | ticket 不进 URL/日志/持久配置；测试在模块内，Windows browser acceptance 单独记录 |
| `desktop/src-tauri/src/browser_pairing.rs` | listener-scoped in-memory ticket coordinator；bootstrap 签发、TTL/单次消费、固定 origin、代际/停机失效与容量/频率限额 | Runtime 创建于实际 listener bind 后；IPC adapter 调用；模块内测试 TTL/replay/并发/stop |
| `crates/xarchive-native-host/src/windows_pipe.rs` | Windows bootstrap Named Pipe bounded I/O；absolute deadline、stop、nonblocking backpressure 与 bounded response retention | Windows-only；不使用无限 flush/limbo；原生 timeout/backpressure tests |
| `crates/xarchive-native-host/tests/windows_bootstrap_process.rs` | Windows Host subprocess bootstrap/framing regression through a real local Pipe | fixture evidence；不是浏览器、Registry、ACL multiuser 或 GUI 验收 |
| `extension/src/browser-pairing.js`、`extension/tests/browser-pairing.test.js` | 已有 pairing 契约的严格 JS 消费与 bootstrap/MV3/generation/sender 恢复测试 | 不重写 schema；Native bridge 和 WebSocket bridge 消费；Node tests 不替代实际浏览器 |
| `crates/xarchive-native-host/tests/bootstrap_process.rs` | Unix Host subprocess 连续 control/business framing 回归 | fixture IPC，无真实浏览器/Registry；Windows 原生集成另测 |
| `desktop/src-tauri/src/portable.rs` | portable root、config/cache/download/logs/sidecar/extension 路径派生及系统 Downloads fallback | 相对路径以 portable root 为基准；不创建 telegram；Windows Known Folder/权限/reparse 行为仍需实机验证 |
| `desktop/src-tauri/src/config.rs` | `config/config.yaml` 的 YAML 模型、日志等级、日志数量、路径解析、校验和原子保存 | `logging.level` 允许 error/warning/info/debug/silent 且为可选字段；`None` 表示跟随构建渠道默认值，`Some` 为用户显式选择并在升级时保持不变；secret 不进入配置 |
| `desktop/src-tauri/src/build_channel.rs` | 编译期构建渠道（dev/prerelease/release）与渠道默认日志等级解析 | 由 `XARCHIVE_RELEASE_CHANNEL` 在编译期固化；pre-release 与 dev 默认 debug，release 默认 info；未知渠道显式失败而不是回退；仅决定默认值，用户显式选择始终优先 |
| `desktop/scripts/build-tauri.mjs` | 解析发布渠道并在 `tauri build` 前注入 `XARCHIVE_RELEASE_CHANNEL`，`build:tauri` 的实际入口 | 优先使用显式渠道，其次从已校验的 `XARCHIVE_RELEASE_TAG` 推导（带预发布标识符为 prerelease），否则 dev；标签格式非法或渠道未知时退出码非 0 |
| `desktop/scripts/make-icon.py` | 由矢量图元生成 `icon.png`、多尺寸 `icon.ico`（16/24/32/48/64/128/256）与 bundler 用 PNG | 图标源为脚本内的形状描述，所有尺寸由同一来源渲染并超采样缩小；生成结果提交入库，正常构建不需执行；Windows 渲染效果仍需实机验证 |
| `desktop/src-tauri/src/components.rs` | U9 ComponentManager、embedded catalog schema、目录 artifact hash/size/layout/license/probe 校验、safe path、atomic activation 和 rollback；2026-11-22 起还提供 `load_catalog_file` / `from_package_catalog` 加载并校验随包 catalog | 只接受固定 catalog 与本地已获取 artifact；不执行动态网络下载或 ZIP 解压；catalog 文件存在但非法时 fail-closed，不回退空 catalog；模块单元测试覆盖 catalog/path/hash/install/rollback 与 package catalog，Windows 文件权限/EXE probe/真实 assets 进入 validation queue |
| `desktop/scripts/release-assets.mjs` | U11 release asset 命名/manifest 契约校验（tag、资产名、kind、SHA-256、size、license）；纯 Node、无网络、无文件副作用 | 测试在 `desktop/test/release-assets.test.mjs`；真实资产构建/哈希/签名/上传只能在 Windows/CI 完成，进入 Windows queue |
| `desktop/test/release-assets.test.mjs` | U11 release manifest 契约测试 | 覆盖 versioned tag、asset kind、hash/size/license 拒绝用例 |
| `desktop/scripts/release-manifest-cli.mjs` | Windows runner 读取五类真实 release asset，生成并校验版本化 JSON manifest 与 `SHA256SUMS` | 只在 runner 对已生成文件计算 hash/size；上传前必须通过 `release-assets.mjs` 校验；测试在 `desktop/test/release-manifest-cli.test.mjs` |
| `desktop/test/release-manifest-cli.test.mjs` | release manifest CLI 的五资产、文件名、hash/size 和 SHA256SUMS 契约测试 | 使用临时 fixture，不代表真实 Windows 构建或发布 PASS |
| `desktop/scripts/native-host-package.mjs` | U12 Native Host/Extension 安装包纯逻辑契约；校验 MV3 manifest、Extension ID、Native Messaging host manifest 和 Windows x64 安装布局 manifest | 无 Registry、浏览器或 Named Pipe 副作用；测试在 `desktop/test/native-host-package.test.mjs`；实际 Registry/ACL/浏览器加载进入 Windows queue |
| `desktop/test/native-host-package.test.mjs` | U12 Native Host/Extension 安装契约测试 | 覆盖 Extension ID、MV3 权限、host manifest、release tag 和安装布局校验 |
| `desktop/scripts/offline-bundle-package.mjs` | U13 Offline Bundle 组件清单、相对路径、SHA-256/size/license、运行时目录排除和 Release/catalog parity 契约；2026-11-22 起还负责装配（`assembleOfflineBundle`）、回读校验（`verifyOfflineBundle`）与 embedded catalog 生成（`createEmbeddedCatalog`），digest 与 `components.rs::tree_digest` 同算法 | 纯 Node、无下载/签名/Registry/浏览器副作用；只从已有文件派生 hash/size，不生成或伪造 Windows artifact；测试在 `desktop/test/offline-bundle-package.test.mjs`；真实 Windows artifact 组装与发布验收进入 Windows queue |
| `desktop/test/offline-bundle-package.test.mjs` | U13 Offline Bundle manifest/parity 与装配契约测试 | 覆盖组件完整性、重复/缺失组件、路径逃逸、runtime 目录排除、parity mismatch、tree digest 顺序与 framing、组件描述、完整装配+回读校验、篡改检测以及不完整集合/已存在输出/重叠 artifact 的拒绝 |
| `docs/release/notes/v0.2.0-pre.2.md` | U10/U11 Windows x64 pre-release notes、资产边界、外部依赖来源和已知限制 | 只记录实际发布范围；资产状态以 GitHub Release 和 workflow 结果为准，不把 BLOCKED/PENDING Windows 项目写成 PASS |
| `docs/release/notes/v0.2.0-pre.3.md` | U12/U13/U14 pre-release notes、Linux verification evidence、Windows validation boundaries and expected assets | Release Notes must distinguish expected assets from actual GitHub Release assets; Windows BLOCKED/PENDING items remain traceable to the validation queue |
| `docs/release/notes/v0.2.0-pre.4.md` | 基于 current source 的 Windows runner pre-release notes、资产范围和验证边界 | 必须以对应 tag commit、workflow run 和实际 Release assets 为准；不得把 local build、startup smoke 或局部 WDIO PASS 扩大为完整 Windows runtime PASS |
| `docs/release/notes/v0.2.0-pre.5.md` | UI/Extension 状态/NativeBridge/Native Host 打包 pre-release notes、Linux 验证清单和 Windows 验证边界 | 使用中文正文；技术协议名、组件名和资产文件名保留官方写法；Windows run `35507188780` 失败与空资产事实必须保留，不得改写为 PASS |
| `docs/release/notes/v0.2.0-pre.6.md` | E1–E4 Browser protocol、DOM、NativeBridge、页面状态同步的 pre-release notes、Linux 验证事实和 Windows handoff | 必须以 `v0.2.0-pre.6` tag、对应 workflow run 和实际 Release assets 为准；不得把 Linux PASS 或历史 Windows evidence 写成当前 Windows production PASS |
| `docs/release/notes/v0.2.0-pre.7.md` | Extension identity、release workflow parity、Extension ZIP 与五资产 metadata 门禁的 pre-release notes | 必须以 `v0.2.0-pre.7` tag、对应 source SHA、workflow run 和实际 Release assets 为准；Windows Named Pipe、Registry、浏览器集成和最终资产验证仍需按 queue 记录 |
| `docs/release/notes/v0.2.0-pre.8.md` | Windows UI startup diagnostics、`extensionBusy`/startup marker 修复、发布前 UI readiness gate 的 pre-release notes | 必须以 `v0.2.0-pre.8` tag、对应 source SHA、GitHub Actions run 和实际 Release assets 为准；Windows 修复后 artifact、Registry、Named Pipe、浏览器集成和真实 runtime 状态不得写成 PASS |
| `docs/release/notes/v0.2.0-pre.9.md` | 已作废发布的 tombstone：tag `v0.2.0-pre.9`（`4578bb8`）保留，Windows run `35695698631` 因 readiness gate 脚本重复 `New-Item` 未执行 WDIO 即失败，无任何发布资产 | 只记录作废事实与 run 编号；不得把该版本的任何 Windows 项目写成 PASS，也不得向该 tag 补传资产 |
| `docs/release/notes/v0.2.0-pre.10.md` | Windows WebDriver 驱动探测修复（服务 banner 补丁 + `postinstall`/`pretest:e2e*` hooks）、WebDriver 工具链规则修正、readiness 诊断与发布门禁接线（含 gate `New-Item` 幂等修复）、取代作废的 pre.9 | 必须以 `v0.2.0-pre.10` tag、对应 source SHA、GitHub Actions run 和实际 Release assets 为准；Windows hosted-runner session、Registry、Named Pipe、浏览器集成和真实 runtime 状态不得写成 PASS |
| `docs/release/notes/v0.2.0-pre.1.md` | U12/U13 之前的 Sidecar v2、extraction-only 和 aria2-only 预发布说明 | 使用中文正文；技术协议名、组件名和资产文件名保留官方写法；同步对应 GitHub Release |
| `docs/release/notes/v0.2.0-pre.11.md` | v0.2.0 整合基线的**未产生资产的发布链路演练**记录：Linux 演练 run 成功、Windows run 在就绪门因 `TAURI_DRIVER_PATH` 导出为目录而 `spawn ... ENOENT` 失败、并发 secret 测试的 CI-only 修复；发布页资产为 0（不承诺真实 X 归档成功、不保证其它设备可用）、七个资产清单（1 个 `.exe` + 4 个 `.7z` + release manifest + SHA256SUMS）、Extension 独立包由 ZIP 改为真实 7z | 演练说明必须写明 Windows 本机集中验证尚未执行、资产只用于核对发布链路命名/格式/哈希/manifest；正式 `v0.2.0` 在 Windows 验证后从已验收 commit 单独发布 |
| `docs/release/notes/v0.2.0-pre.12.md` | **未产生资产的发布链路演练**记录：Linux 演练 run 成功、Windows run 的 driver spawn 已修复后仍在就绪门因"所有 window handle 停留在空白文档"失败（tauri-driver 不向 webdriver 9.x 传递应用二进制），发布页资产为 0 | 必须写明"演练未产生资产"与失败根因；取代它的是 `v0.2.0-pre.13` |
| `docs/release/notes/v0.2.0-pre.14.md` | 直连 msedgedriver capability 修复后的发布链路演练说明；记录修复范围、预期七项资产与 Windows 验证边界 | 必须以对应 tag、workflow run 和实际 Release assets 为准；Windows 队列仍保持 `PENDING`，不得将 hosted-runner readiness gate 扩大为完整 Windows 验收 |
| `docs/release/notes/v0.2.0-pre.13.md` | v0.2.0 整合基线的**发布链路演练**说明（pre.12 失败后的重跑）：个人用途口径（不承诺真实 X 归档、不保证其它设备可用）、七个资产清单（1 个 `.exe` + 4 个 `.7z` + release manifest + SHA256SUMS）、Extension 独立包由 ZIP 改为真实 7z，并说明就绪门改用直连 msedgedriver 配方 | 演练说明必须写明 Windows 本机集中验证尚未执行、资产只用于核对发布链路命名/格式/哈希/manifest；正式 `v0.2.0` 在 Windows 验证后从已验收 commit 单独发布 |

| `docs/release/notes/v0.1.1.md` | v0.1.1 稳定版本发布说明 | 使用中文正文；同步对应 GitHub Release，并保留历史资产事实 |
| `desktop/src-tauri/src/commands.rs::get_component_bootstrap_status` | U10 Core Bootstrap 状态查询；报告 catalog version、active/missing component、ready/message | 只读取固定 embedded catalog 和本地 activation marker；不下载、不激活、不绕过 ComponentManager；Rust command test 与 Desktop UI wiring test |
| `desktop/src/bootstrap.js` | 前端启动阶段 marker、全局异常捕获、启动 fallback/diagnostic event 的可测试边界 | 必须在 React App mount 前运行；不得记录凭据、signed URL 或归档内容；契约测试位于 `desktop/test/startup-contract.test.mjs` 和 `ui-wiring.test.mjs` |
| `desktop/index.html` | WebView 入口文档、非 React 启动占位和资源加载 fallback | 不能只依赖 React ErrorBoundary；修改启动占位或 asset 引用时同步 dist contract 与 Windows release readiness 验证 |
| `desktop/src/components/error-boundary.jsx` | 页面级与 root 级 React render failure fallback | root boundary 必须覆盖 App shell；页面 boundary 继续隔离单页错误；错误详情需限长并脱敏 |
| `desktop/src-tauri/src/commands.rs::log_frontend_event` | 接收受限 frontend startup/exception event 并写入应用日志 | 只接受 event、限长字段和安全上下文；Rust boundary test 已覆盖字符长度，Windows 日志验证仍需同步 |
| `desktop/test/startup-contract.test.mjs`、`ui-wiring.test.mjs` | dist asset contract、bootstrap error、普通 release/WDIO guest 隔离和 native readiness wiring 契约 | 不以延长 selector timeout 代替产品验证；最终 Windows native smoke 使用同一发布 artifact |
| `desktop/scripts/build-portable-windows.mjs` | 组装 Windows Full/Core portable 目录并生成 `package-manifest.json`；Full 额外组装 Native Host executable、host manifest 和 installation manifest，并在组装前校验 manifest key 与 `XARCHIVE_EXTENSION_ID` 一致 | `PORTABLE_PACKAGE_TYPE=full|core`；输出目录先经 `validatePortableOutputDir` 校验，required 组件、Extension 与 Native Host 检查先于 `rm`；组件复制经 `filterPackageFiles` 排除本地文件；Full 缺少 Extension ID、identity 不匹配、Native Host 或其他必需组件时失败，Core 不包含 gallery-dl/Extension/Native Host；不生成 installer、不预创建 `download/`；Windows Registry registration 和真实 `.exe` 组装仍需验证 |
| `desktop/scripts/extension-identity.mjs` | Extension identity 单一校验入口：由 manifest public `key`（DER）派生 32 位 Chromium ID、校验 `[a-p]{32}`、比较配置 ID，并提供 `derive`/`verify` CLI | 不读取私钥、不写文件；`verify` 在 ID 与 manifest key 不一致时必须以非零退出；测试位于 `desktop/test/extension-identity.test.mjs`；浏览器实际加载 ID 仍由 Windows queue 验证 |
| `desktop/test/extension-identity.test.mjs` | manifest `key` 派生、`a-p` 字母表、canonical base64/DER 校验、synthetic key 区分度、CLI `verify`/`derive` 和缺 key 失败路径 | 使用仓库真实 `extension/manifest.json` 断言 canonical ID；不得把 synthetic key 结果当作发布 ID |
| `desktop/scripts/native-host-manifest-cli.mjs` | 生成 Native Host manifest 的单一入口：先校验 manifest key 与期望 ID 一致，再用 `createNativeHostManifest` 写出 `allowed_origins`/`path` | workflow 不再手写 host manifest JSON；测试位于 `desktop/test/native-host-package.test.mjs`；不要在脚本内执行 Registry 副作用 |
| `desktop/src-tauri/src/logging.rs` | 日志等级/数量/路径配置、日志文件创建、等级过滤、`xarchive-*.log` 数量轮转，以及写入前的 `redact_line` 脱敏（已配置 secret、URL 凭据、敏感 query，U7 P2-A） | 默认最多 5 个；仅管理匹配命名的 `.log`；单行 16 KiB 截断（按字符边界）、单文件 8 MiB 轮转、换行折叠防注入（ENG-14）；`read_recent` 仅读尾部 512 KiB；运行期完整日志接入和 Windows 文件权限仍需验证 |
| `desktop/src-tauri/src/clock.rs` | 生产 UTC 时间戳来源（`YYYY-MM-DDTHH:MM:SSZ`，无依赖 civil-from-days）与共享测试断言 | 供 `executor.rs`/`transport.rs` 使用；持久化按字典序排序时间戳，格式变更必须同步 migration 与查询；纪元前时间不得 panic |
| `desktop/scripts/portable-package.mjs` | portable 包类型校验、输出目录安全校验、发布文件排除规则、组件规划和 Full/Core manifest 纯逻辑，声明 Full 的 `native-host/` 边界，并派生产品版本（`PORTABLE_APP_VERSION` 覆盖，否则取 `tauri.conf.json`）与 `vX.Y.Z` release tag 形式 | `validatePortableOutputDir` 必须在任何构建/删除前拒绝文件系统根、项目根及其祖先、家目录及命名空间外路径；`filterPackageFiles` 不得放行 `.env`、SQLite、日志、缓存与测试产物，但必须保留 PyInstaller 运行时 `.pyd`/`.dll`；无文件系统副作用；测试位于 `desktop/test/portable-package.test.mjs`；修改包边界时同步更新 Windows Validation Queue |
| `sidecar/pyinstaller/xarchive-downloader.spec` | Windows PyInstaller worker 的入口、模块收集和 executable 构建定义 | 只生成 worker，不捆绑 gallery-dl；由 `.github/workflows/windows-worker-artifact.yml` 执行；真实 `.exe` smoke、哈希和运行仍需 Windows 验证 |
| `sidecar/pyinstaller/entrypoint_v2.py` | 当前 PyInstaller worker artifact 的唯一入口，委托 `xarchive_downloader.main` 解析 `--gallery-dl` 并启动 `worker_v2` | 当前 spec 必须指向该入口；v1 fallback 入口 `entrypoint_v1.py` 和重复入口 `entrypoint.py` 已在 U8 删除 |
| `.github/workflows/windows-worker-artifact.yml` | 在 Windows runner 上生成、smoke check、打包并上传 PyInstaller worker artifact | 只构建 Sidecar worker，不反向同步 artifact；修改 worker 入口或依赖时同步更新 spec、Windows Queue 和 artifact 哈希记录 |
| `desktop/src-tauri/src/aria2.rs` | aria2 release allowlist、`latest_aria2_release` 最新版本语义、SHA-256 校验、可执行文件发现/版本检测/路径校验（`validate_aria2_path`）、Windows 下载解压和 aria2 Tauri commands | 保持官方版本 allowlist、错误脱敏和 Windows-only 下载边界；真实 aria2 业务集成仍由 Windows 队列验证 |
| `desktop/src/components/settings-section.jsx` | Desktop 设置页共享折叠卡片：控制标题/描述/图标、可访问 disclosure 状态、独立动作槽及隐藏内容 | 展开态由 `main.jsx` 持有，使折叠不卸载表单；测试在 `desktop/test/ui-wiring.test.mjs`；WebView2、键盘和 DPI 需 Windows 验收 |
| `desktop/src/components/telegram-settings.jsx` | Telegram 设置 disclosure、服务状态、表单、凭据轮换与受确认保护的发送动作 | `telegram-state.js` 规范化持久化输入；凭据不写配置；视觉和 WebView2 键盘验收由 Windows 完成 |
| `docs/development/desktop-settings-panels-plan.md` | 设置折叠面板与 Telegram 表单视觉批次的实现边界和 Windows 验收计划 | Linux 事实及正式 revision 见 `docs/status/platform-handoff.md`；不作为 Windows PASS 证据 |
| `desktop/src-tauri/src/platform.rs` | 平台相关命令和路径行为，包括 hide console window、平台 open command 构造 | Registry/Native Messaging Host install/repair/unregister 尚未实现，不得在文档中写成已存在；Windows Registry/ACL/Named Pipe 逻辑必须保持在平台适配层，落地时补充非 Windows 编译边界和 Windows queue 验证 |
| `.github/workflows/windows-release.yml` | Windows release runner 的 Tauri、Native Host、worker、外部依赖构建、WebDriver 工具链准备、readiness gate 以及 repository-dependencies/full archive 组装；checkout 显式绑定 `release_tag`，并在构建前校验 tag/source parity 与 Extension identity | `XARCHIVE_EXTENSION_ID` 必须来自 GitHub secret/variable 且与 manifest key 一致；`workflow_dispatch` 必须用 `--ref <tag>` 触发；工具链步骤固定 `tauri-driver 2.1.0-alpha.0`、要求 PATH 上 `msedgedriver` 的 major 与 WebView2 runtime 一致（`EDGEDRIVER_VERSION` 仅作显式精确 pin）、禁用隐式下载并记录 SHA-256；gate 失败必须阻断资产上传；workflow 静态修改不能替代 Windows run 证据；Release asset/hash/license/parity 结果写入 Windows queue |
| `desktop/src-tauri/migrations/` | 不再使用；migration ownership 已迁移到 storage crate | 不应重新添加 migration |
| `desktop/src/main.jsx` | React Dashboard 的工作台/设置页入口、Tauri command adapter、任务概览、组件设置、Extension 加载指南和错误反馈 | 保持页面组合层；工作台只放高频概览，详细配置放设置页；新增 Tauri command 时同步 Rust 注册、测试和 Windows 队列 |
| `docs/development/desktop-settings-panels-plan.md` | 设置折叠面板与 Telegram 表单视觉批次的实现边界和 Windows 验收计划 | Linux 事实及正式 revision 见 `docs/status/platform-handoff.md`；不作为 Windows PASS 证据 |
| `desktop/src/components/icon.jsx` | 统一 SVG `Icon` 组件（导航、状态、操作图标） | 图标几何/尺寸变更同步 Windows GUI/DPI 队列 |
| `desktop/src/components/copyable-path.jsx` | 可复制路径显示组件（显示名 + 等宽完整路径 + 复制反馈） | 剪贴板写入必须走 `copy_text_to_clipboard` Tauri 命令；WebView2 行为由 Windows 队列验证 |
| `desktop/src/components/connection-status.jsx` | `ConnectionStatus` 与 `ExtensionConnectionStatus`；Extension 状态使用显式枚举映射，文件缺失不得显示为"检测中…" | 状态语义变更同步 Extension 检测命令与测试 |
| `desktop/src/lib/ui-state.js` | 前端共享纯逻辑：显示名提取、aria2 状态文案、Extension 状态映射 | 无 Tauri 依赖；测试在 `desktop/test/ui-state.test.mjs` |
| `desktop/src/lib/log-lines.js` | 运行日志行解析、等级过滤、搜索前处理和轮询快照合并 | 无 Tauri 依赖；测试在 `desktop/test/log-lines.test.mjs`；日志读取由 `LogsPage` 调用 Tauri command |
| `desktop/src/pages/logs-page.jsx` | 运行日志页面：历史日志读取、1 秒轮询、等级筛选、搜索、自动跟随、复制和打开日志目录 | 真实 WebView2、剪贴板和窗口行为由 Windows Validation Queue 验证 |
| `desktop/src/style.css` | Dashboard 全局样式、字体栈、图标容器、工作台/设置页布局和响应式设计 token | 使用本地系统字体 fallback；视觉变更同步 Windows GUI/DPI/辅助技术队列 |
| `desktop/src/lib/utils.js` | 前端共享工具 | 保持无 Tauri 状态依赖 |
| `desktop/src-tauri/tauri.conf.json` | Tauri build、窗口、CSP 和 bundle 配置 | bundle 当前关闭，不能假设存在安装器 |

## Browser Extension

| Path | 职责 | 维护说明 |
|---|---|---|
| `extension/manifest.json` | MV3 权限、host、content script、service worker 声明和固定 Extension identity 的 public `key` | 遵循最小权限；权限变化需安全审查；`key` 是公钥，私钥必须留在仓库外；ID 派生与一致性由 `desktop/scripts/extension-identity.mjs` 校验 |
| `extension/src/content-core.js` | 纯 DOM Tweet/quote/reply 提取；E2 已实现主 permalink/quote 排除、reply parent 防 self-ID 和 mutation 影响范围筛选 | 不访问 Cookie、文件或 Tauri；DOM selector 变化必须有 fixture/回归证据；真实 X DOM 仍需 Windows 浏览器验证 |
| `extension/src/content.js` | 页面注入、按钮和 MutationObserver；E4 负责初始/增量 query_status、archive_status_batch 消费和按钮状态机 | 只调用 background bridge；不持久化 Cookie、signed URL、本地路径或媒体数据；真实 browser/Desktop 状态同步由 Windows queue 验证 |
| `extension/src/background.js` | Native Messaging/WebSocket transport 组合、request_id 路由、状态/设置/重连消息；E3 的 timeout、duplicate-id、structured error 和 generation fencing 保持有效 | 与 Browser protocol/schema 同步维护；WebSocket 只在认证/连接阶段失败时回退 Native，已发出的业务请求不自动重放 |
| `extension/src/websocket-settings.js` | WebSocket `enabled`、端口和配对 token 的 storage contract | token 只保存于 Extension storage；默认值和非法端口归一化固定在纯逻辑模块 |
| `extension/src/websocket-bridge.js` | 浏览器内建 WebSocket、认证 envelope、request timeout、pending 清理和有限退避重连 | 不实现 RFC 6455；连接断开拒绝 pending；service worker 重启重新读取 storage |
| `extension/popup.html` / `extension/popup.js` / `extension/popup.css` | 当前通信通道、Desktop/页面状态、重新连接和打开设置 | 紧凑面板参考用户截图的信息层级；不复制无关编辑器字段；浏览器实测需 Windows queue |
| `extension/options.html` / `extension/options.js` / `extension/options.css` | WebSocket 开关、端口、配对 token、保存/重连和 Native fallback 状态 | 输入失败保留；token 不写入日志/归档消息；真实配对需 Windows Edge/Chrome 验收 |
| `extension/tests/` | DOM、bridge、断线、消息、状态映射、批处理和 DOM fixture/状态机测试 | 新消息字段、状态枚举或 selector 必须增加契约/回归测试；真实浏览器状态同步不在 Node 单元测试中伪造 |
| `extension/manifest.json` + `desktop/scripts/native-host-package.mjs` | U12/U18 版本化 Extension/Native Host 发布边界：host manifest、installation manifest 和 `allowed_origins` 生成，以及 manifest key 与 `XARCHIVE_EXTENSION_ID` 的一致性校验 | Extension 使用开发者模式加载；固定 Extension ID 由 manifest public `key` 决定（私钥在仓库外），ID 必须是 `[a-p]{32}`；synthetic ID 只能出现在测试中；Windows host registration、Registry、ACL 和浏览器 reload 由 queue 验证 |

## Python Sidecar

| Path | 职责 | 维护说明 |
|---|---|---|
| `sidecar/src/xarchive_downloader/__init__.py` | worker 公共入口：`--gallery-dl` CLI 解析、`main()` 和 `run_v2_worker` 导出 | 只启动 protocol v2 worker；v1 worker 和 v1 `download` command 已在 U8 删除。v2 的 `download` 命令属于可选下载模式，仅它可携带 `staging_dir` |
| `sidecar/src/xarchive_downloader/worker_v2.py` | Sidecar v2 command reader / single extraction-or-download task / terminal event fence | cancel/shutdown、busy、EOF、JSONL serialisation；`download` 命令发出 `download_started`/`download_completed` |
| `sidecar/src/xarchive_downloader/protocol_v2.py` | v2 command/event/capability 校验、typed extraction result 与 download result 序列化；`download` 命令要求绝对 `staging_dir`，`DownloadResult` 校验相对路径/顺序/大小/身份 | valid/invalid fixture、v1 rejection、unknown field、secret/header allowlist、download 路径与大小边界 |
| `sidecar/src/xarchive_downloader/extraction.py` | gallery-dl adapter：`build_extraction_command`/`ExtractionRunner` 为 extraction-only（强制 `--skip-download`、stable identity、安全 filename）；`build_download_command`/`DownloadRunner` 用于可选的直接下载模式 | `extract` 路径不写媒体主体文件且 result 不携带下载事实；`download` 路径写入 staging、只上报 staging 相对路径，并在上报前清除 `info.json` 等元数据 |
| `sidecar/src/xarchive_downloader/process.py` | gallery-dl 子进程的跨平台进程树隔离与终止（POSIX session、Windows `taskkill /T`） | 取消/超时必须回收整个 extraction 子树；Windows 进程树行为由 Windows 队列验证 |
| `sidecar/src/xarchive_downloader/models.py` | gallery-dl metadata 归一化（MediaItem/QuotedTweet/ExtractedTweet） | 与 protocol metadata identity 规则同步；不建模已下载文件 |
| `sidecar/src/xarchive_downloader/errors.py` | gallery-dl 错误分类 | 对外错误必须保持稳定、安全、有限长度 |
| `sidecar/tests/` | v2 worker/entrypoint、extraction adapter 和 metadata 测试 | 运行时依赖项目 Python 环境和 pytest；v1 worker/gallery 测试已在 U8 删除 |

### 规划中的新架构模块

以下路径是总体 Plan 的 `PLANNED` 模块，不代表当前文件已经存在；创建或移动文件时必须同步补充本表的职责、入口、运行关系、维护约束和测试位置。

| Planned path | 计划职责 | 计划测试/约束 |
|---|---|---|
| `crates/xarchive-download/src/transfer.rs` | 历史规划路径；当前 driver boundary 已由 `driver.rs` 承担 | 不再新增；保持 map 与实际实现一致 |
| `crates/xarchive-download/src/aria2.rs` | 历史规划路径；当前 aria2 implementation 已由 `driver.rs` + `client.rs` + `supervisor.rs` 承担 | 不再新增；保持 map 与实际实现一致 |
| `desktop/src-tauri/src/archive/{extraction,transfer,orchestrator,commit}.rs` | extraction、transfer、orchestration、commit 职责拆分 | executor integration、staging verification、recovery |
| `desktop/src-tauri/src/components/` | ComponentManager、catalog、safe install、probe、rollback | hash/layout/safe extraction/rollback |
| `shared/protocol-schema/sidecar-v2/` | Sidecar v2 JSON Schema 和 fixtures | cross-language contract validation |

## Protocol schemas and fixtures

| Path | 职责 |
|---|---|
| `shared/protocol-schema/browser-request.schema.json`、`browser-response.schema.json`、Sidecar/aria2 schemas | Rust、JavaScript、Python 之间的字段和边界契约；Browser request/response 以 browser schemas 为唯一 source |
| `shared/protocol-schema/fixtures/` | 跨语言有效/无效消息、aria2 response 和 JSONL 样例 |

Sidecar v1 的 `download-command.schema.json`、`download-event.schema.json` 和对应 fixtures 已在 U8 删除；`fixtures/sidecar-v1-rejected.jsonl` 保留，用于证明 v2 消费者拒绝 legacy 命令。修改 Schema 时必须检查所有 producer、consumer、fixture 和相关测试。

## 文档与验证

| Path | 职责 |
|---|---|
| `docs/architecture/` | 稳定架构、数据模型、运行流、ADR 和文件地图 |
| `docs/architecture/internal-v1-recovery-authority-proposal.md` | InternalV1 PREPARED recovery-authority 的待批准跨平台契约提案；比较 recovery session 与派生 capability，列出授权/生命周期/环境前置条件 | 只作为 proposal，不等于已接受 ADR；共享 API 实施前须取得具体用户批准；批准后按提案执行 production runner recovery，并保持 V2 fail-closed |
| `docs/architecture/runtime-flow.md` | 当前浏览器、Desktop、Sidecar、storage、download 和 Telegram 运行流 |
| `docs/protocols/overview.md` | Browser/Desktop/Sidecar 跨进程命令、事件顺序、Schema 关系和 v1→v2 迁移边界 |
| `docs/development/status.md` | 当前实现状态 |
| `docs/development/roadmap.md` | 未来方向、U0–U17 依赖和完成标准；U17 维护 Extension E0–E10 开发计划 | Extension 计划不得把 Windows pending 项写成已完成 |
| `docs/development/desktop-download-output-plan.md` | Desktop 输出设置、execution-spec v1/v2/v3 兼容、批次快照、媒体命名/恢复、用户元数据、下载器参数、主题和配置交换的详细实施 Plan | 当前产品事实以 `status.md` 为准；此文件记录用户确认的目标契约、批次依赖与验收；版本兼容、batch settings persistence、归档恢复测试位置见 Desktop executor/config、Storage、计划中的 workflow crate 与 `batch.rs` 模块条目 |
| `docs/development/testing.md` | 测试策略、命令和增量验证范围选择/升级规则 |
| `docs/development/testing-strategy.md`、`docs/development/non-windows-completion.md` | 旧路径短兼容入口；历史正文位于 `docs/development/archive/`，不作为当前测试策略或实现状态来源 |
| `docs/development/archive/` | 只读历史开发记录与已交付/过时批次计划归档（含 `v0.3.0-plan.md`、`branch-integration-release-plan.md`、`desktop-ui-known-folder-fix-plan.md`、`desktop-ui-density-icon-fix-plan.md`、`desktop-logs-release-icon-fix-plan.md`、`windows-*-plan.md` 等）；现行状态以对应 status、Plan、validation policy 和 queue 为准 |
| `docs/development/risk-register.md` | 当前仍有效的风险、状态、责任模块和验证入口 |
| `docs/development/security-remediation-plan.md` | 2026-09-30 GitHub Security 告警评估基线、A–D 整改批次与验收门槛；只记录计划与当前状态，不作为验证证据或实现事实来源 |
| `docs/development/archive/branch-integration-release-plan.md` | 2026-09-30 分支收敛清单与处置、`dev`/`main` 同步顺序、`v0.2.0` 发布门槛（历史归档，不作为验证证据或发布许可） |
| `docs/development/telegram-local-bot-api-plan.md` | Telegram 发送范围、共享 Bot API/outbox 合同、Desktop 接线批次与 Windows/Unigram 验收计划；计划文档，不作为实现或验证证据 |
| `docs/user-guide/telegram.md` | Telegram 当前未接入状态及凭据轮换/待发队列续接目标用户行为；目标说明不表示生产发送能力已实现 |
| `docs/development/archive/desktop-ui-known-folder-fix-plan.md` | v0.2.0 修复批次计划（历史归档）：Dashboard 卡片等高、侧栏服务状态外观、Downloads known folder 解析 |
| `docs/development/archive/desktop-ui-density-icon-fix-plan.md` | v0.2.1 界面紧凑化与高清图标修复批次计划（历史归档） |
| `docs/development/browser-automatic-pairing-plan.md` | Browser Extension 同机 Desktop 自动配对计划：bootstrap/ticket、WebSocket、Windows Native Messaging/Named Pipe、分阶段 Owner 与验收矩阵；不作为实现或验证证据 |
| `docs/review/` | 周期性工程审查报告目录：按日期命名，含发现、证据、严重性/置信度与验证状态 |
| `docs/review/engineering-audit-2026-09-26.md` | 2026-09-26 只读工程审查报告；对应 roadmap R7、RISK-014 至 RISK-022 与 `WQ-ENG-01` 至 `WQ-ENG-08`；不作为实现事实来源 |
| `docs/review/hybrid-architecture-audit-2026-11-27.md` | 2026-11-27 混合架构现状审计、跨语言/双平台风险清单与 Phase 1–4 路线图 |
| `docs/review/project-status-roadmap-review-2026-12-10.md` | 2026-12-10 项目现状盘点与路线图评审：核心能力矩阵、主链路缺口、P0–P2 完善计划与新功能提案 |
| `docs/development/cross-platform-validation.md` | 跨平台开发/验证流程，含 Linux/Windows 增量验证范围和 Windows 重验判定规则 |
| `docs/development/agent-tooling.md` | Agent 接入记录：指令发现路径、skills 位置与发现状态、已验证与仅为假设的事实、个人配置边界；同时定义会话恢复顺序、长期记忆的导航索引、持久化触发条件、session handoff 与正式平台 handoff 的区别及陈旧信息处置；不作为项目规则来源 |
| `docs/development/documentation-governance-plan.md` | 文档治理与 Agent 工具接入升级计划：权威职责表、0-7 号批次、外部来源与许可证治理、Agent 指令分层；计划文档，不作为验证证据或发布许可 |
| `docs/development/release-documentation-refactor-plan.md` | 发布文档结构迁移执行记录；正文记录了 `IN_PROGRESS` 与已勾选步骤的状态口径差异，关闭/归档结论 `NEEDS_REVIEW` |
| `docs/development/git-platform-handoff.md` | 正式 Git-based 跨平台交接流程、revision 记录、branch 策略和 direct-sync scratch 边界 | 正式交接必须走 Git；直接文件同步只用于诊断实验 |
| `docs/development/platform-handoff-prompts.md` | Linux / Windows 长期保存的日常交接 Prompt 模板 | 模板内容必须与 `git-platform-handoff.md` 和根 `AGENTS.md` 保持一致 |
| `docs/validation/windows.md` | Windows 验证规范和报告模板，含最小验证范围、重验判定和 Validated/Not required/Deferred/Blocked 结论要求 |
| `docs/validation/windows-wdio-handoff.md` | WDIO 后续执行配方及历史 handoff 入口；共享配方逐项复核和迁移前保留，状态 `NEEDS_REVIEW` |
| `docs/validation/windows-manual-steps.md` | 当前可执行 Windows 验证项汇总、BLOCKED/NOT RUN 项的手工验证步骤、证据要求与 Owner 待决事项；不构成验收或发布许可 |
| `docs/validation/windows-queue.md` | 当前 Windows Validation Queue 的唯一事实源，含重验元数据与增量重验规则 |
| `docs/status/platform-handoff-history.md` | 历史交接原文归档；含当时 batch 内容、验证结果与下一 Owner；只读，不作为当前状态来源 |
| `docs/status/platform-handoff.md` | 跨平台 handoff 当前批次状态：branch/revision、工作树状态、Owner、本 batch 内容与下一 batch 队列索引；历史交接与验证证据不可追加到当前页 |
| `docs/validation/windows-validation-history.md` | 当前历史 Windows 验证索引与批次证据入口；只读历史记录，不是当前队列 |
| `docs/development/windows-validation.md` | 2026-09 及更早 Windows 验证原始档案（只读兼容入口）；独有记录尚未逐项迁移，完整迁移状态 `NEEDS_REVIEW` |
| `docs/release/` | 唯一发布文档目录：`release-policy.md`（准入与门槛）、`release-checklist.md`（执行模板）、`release-history.md`（版本索引）、`notes/`（逐版本说明）、`migration/`（退役编号记录与冻结台账） | 三份流程文档是发布决策的固定入口，不得记录逐轮测试流水账；`notes/` 每份必须区分已验证事实、未验证范围与授权情况；`migration/` 为只读历史证据，台账仍被 `pre-release-series-migration.yml` 与 `desktop/test/pre-release-migration-cli.test.mjs` 消费；`docs/releases/` 已废弃并移除，不保留跳转文件 |
| `aidlc-docs/inception/` | 初始需求、设计和工作包快照，不覆盖当前代码事实 |
| `docs/references/` | 外部来源与许可证登记：来源、固定版本、使用性质、许可证状态与未决义务 | 未核实项写 `LICENSE_UNVERIFIED`，不得以链接或推测代替核实；不构成法律意见 |
| `scripts/docs-audit.mjs` | 只读文档结构审计：失效相对链接、无入口文档、钉在过期分支的 GitHub 链接、skills 缺少 frontmatter、release notes 未被索引引用；`--json` 输出机器可读结果，结构性问题返回非零退出码 | 只报告结构信号，不判断正文真伪；不得用于推断产品状态或验证结论 |
| `scripts/docs-audit.test.mjs` | 审计脚本的正反例测试：每个用例在临时 Git 仓库上运行真实脚本；含行首锚定、分支斜杠截断、目录级引用、索引前缀重叠四个回归用例 | 覆盖脚本行为，不覆盖文档内容真伪 |

## 不登记为人工维护源文件的内容

以下内容由工具生成或属于机器本地状态，不应写入 repository map 的功能职责表：

- `node_modules/`、`.venv/`、`target/`、`dist/`、`.vite/`；
- `__pycache__/`、`.pytest_cache/`、IDE cache；
- `X-Archive/`、SQLite、日志和 secrets；
- Tauri `gen/` 和本地构建 artifacts；
- `Cargo.lock`、`package-lock.json` 等锁文件只需在依赖变更时更新。
|  | 通用应用文档与窗口发现支持：窗口 handle 枚举、按产品标记（、、fallback、title）识别应用文档、 状态机（///）、（root 存在 +  + fallback 缺失）、失败时写入 、handle timeline、page source、screenshot（不再静默吞错） | 只使用标准 WebDriver 命令；不恢复  focus probe；Linux 单元测试覆盖目标识别与 artifact 路径 |

|  | 上述支持模块的 Linux 单元测试，包含 blank document 识别、XArchive 文档标记识别、应用文档判断和 artifact 路径契约 | 作为  状态的一部分，在  阶段运行 |

## Governance documents

| Path | Responsibility |
|---|---|
| docs/development/platform-ownership.md | Dual Owner boundaries, routing, handoff states, and integration rules |
| docs/development/git-platform-handoff.md | Formal Git-based cross-platform handoff workflow, revision recording, branch strategy, and direct-sync scratch boundary |
| docs/development/platform-handoff-prompts.md | Long-term Linux and Windows daily owner prompts for batch handoff |
| docs/validation/validation-policy.md | Risk-based incremental validation, deferred Windows work, and Computer Use fallback |
| docs/status/platform-handoff.md | Current active handoff batch only |
| docs/validation/windows-validation-history.md | Historical Windows validation batches and evidence |
| docs/review/code-audit-guidelines.md | Audit evidence and ownership routing |
| docs/development/internal-v1-completion-and-refactor-plan.md | Historical InternalV1 R0–R7 source-bound gates and results; active large-file plan is separate and the current cursor remains in `docs/status/platform-handoff.md` |
| docs/development/large-file-capability-refactor-plan.md | Historical P0–P13 plan for 22-file inventory, business-capability extraction and test organization; preserves compatibility/ownership/ADR-015 constraints. Status `COMPLETE`. Successor is `docs/development/shared-state-reconciliation-plan.md`. |
| docs/validation/large-file-capability-refactor-evidence.md | Source-bound validation slots and round evidence for the large-file plan; result and evidence rules come from `validation-policy.md` |
| docs/development/shared-state-reconciliation-plan.md | Active plan: reconcile the pre-existing dirty source changes, reseal the reviewed architecture baseline, separate current implementation from stated goals, and correct the session-memory rules. Authorizes staging/commit/push and a reviewed baseline update only as recorded in its own §2. |
| docs/validation/shared-state-reconciliation-evidence.md | Evidence page for the reconciliation plan: per-file review conclusions for the 11 pre-existing source changes, baseline delta accounting, and round validation records. Results and required fields come from `validation-policy.md`. |
| docs/validation/linux-production-gate-20261114.md | Linux production-gate batch on `57a8a92c`: module baseline plus re-execution of the B5 finalize, B6 post-commit recovery and B7 shutdown/join ignored production gates and 11 delegated container tests, re-bound to this revision because the earlier PASS records were `REVALIDATION_REQUIRED`. Also records the located failure point of the deferred V2 fixture (`ROOT_CAUSE_ESTABLISHED`, still `FAIL`), the Act-batch corrections that downgraded the D1 and F2 acceptance claims to `NOT_CLOSED` with the exact uncovered behaviours listed, and the second-stage batch that closed F2's three remaining findings (`exchange_apply_wait` classification, production-flow test, slot serialisation) and recorded the still-unproven Tauri IPC/GUI layer. Linux-only; proves no Windows behaviour. |
| .agents/skills/ | Repeatable project-code-audit, cross-platform-handoff, and windows-validation procedures |
