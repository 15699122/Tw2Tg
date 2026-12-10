# 总体架构

XArchive 是一个本地优先的 X/Twitter 归档系统。浏览器 Extension 负责发现内容和发起动作，Tauri/Rust Desktop 负责所有业务状态，Python Sidecar 负责适应 X 的提取变化，Telegram 只作为人类友好的展示层。

```mermaid
flowchart LR
    E[MV3 Extension] --> N[Rust Native Host]
    N --> P[Windows Named Pipe]
    P --> R[Tauri/Rust Desktop]
    R --> DB[(SQLite)]
    R <--> S[Python gallery-dl Sidecar]
    R -. optional .-> A[aria2 RPC]
    R --> T[Telegram Bot API]
```

## 组件边界

- **Extension**：识别 Tweet、提取当前 DOM metadata、注入按钮、批量查询状态，并在用户显式发起账号批量归档等动作时读取当前已登录 `x.com`/`twitter.com` 会话 Cookie 透传给 Desktop；不访问本地文件、不调用 Telegram。当前已实现 classic content script、Tweet DOM adapter、MutationObserver、按钮去重、Native Messaging / WebSocket Bridge 与 `chrome.cookies` 会话透传。后续扩展端拦截式账号批量发现演进见 [extension-batch-discovery.md](extension-batch-discovery.md)。
- **Native Host**：Native Messaging 与 Named Pipe 的 framing、校验和转发；不保存业务数据。当前已实现 Chromium 长度前缀 framing、消息校验和结构化错误响应，以及 Windows Named Pipe server、ACL 与浏览器安装接线；真实 Windows 注册与浏览器验收仍待执行。
- **Desktop/Rust**：Archive Manager、Job Queue、SQLite、Metadata Merger、FileStore、executor、Sidecar/aria2 Supervisor、Telegram、恢复和 GUI；U8 后不再有旧 `DownloadRouter` fallback 或同步 `archive_tweet` 业务入口。
- **事务与工作流边界（生产 publication 接线已存在；InternalV1 验收仍进行中）**：独立 `xarchive-workflow` crate 定义 attempt identity、协调与 writer 生命周期抽象；Unix `flock` adapter 有真实跨进程锁测试。Desktop `SessionExecutionBoundary` 持有 Job/destination scopes 并在 guard 下执行 durable claim；attempt facts 与 pending publication 为 move-only，生产 InternalV1 publication 经真实 `PublicationPermit` facade 完成。旧的跨 crate 可见性阻塞已解决，不得继续作为当前状态。PREPARED/cancel 仲裁、attempt/path/hash 检查和 COMMITTED terminal-gap 收敛路径存在；journaled InternalV1 runner recovery 与 session-derived adapter drain evidence 已接线，仍需相应生产验收。Recovery Option B 于 2026-11-01 获用户批准，可信 adapter-minted drain-evidence boundary 于 2026-11-02 获用户批准；批准不是实现或验收证据。bounded no-journal `DOWNLOADING` successor retirement/CAS/takeover 已获准在既有范围内实施，shared contract 标为 `CROSS_PLATFORM_CHANGE_REQUIRED`；当前仍属未完成目标。当前 dirty-source validation 及授权限制见 [active platform handoff](../status/platform-handoff.md)。aria2 专属验收由用户明确延期并保持 NOT_RUN。SQLite 数据事实事务与文件移动是分离的可恢复步骤，Telegram 网络发送不属于本地 finalize 事务。目标范围是同主机受支持本地工作区，不承诺跨主机或网络文件系统分布式执行。Windows coordination/no-replace adapter、NTFS 与原生进程/GUI验收由 Windows Owner 负责；缺少该 adapter 不阻止共享 Linux 实现。
- **Python Sidecar**：长驻 JSONL Worker，使用固定版本 gallery-dl 完成 extraction 与（可选的）直接下载；日志写 stderr，stdout 只输出 protocol v2 事件。
- **gallery-dl Adapter**：通过参数数组调用 CLI，使用 metadata/staging 目录归一化 typed extraction result；不让 gallery-dl 内部对象直接进入 Rust 协议。`extract` 命令只提取元数据；`download` 命令在可选下载模式下把媒体字节直接写入命令指定的 staging 目录。
- **媒体结果契约**：Sidecar 报告 typed metadata/media plan；生产构建已按 Phase 2.1 强制收敛为 `aria2-only`（`use_aria2 = true`）由 aria2 将媒体写入 staging，Rust 负责最终路径、大小、reparse 和 hash 校验；legacy `gallery-dl` 直接下载路径仅保留在 `#[cfg(test)]` 测试夹具中。
- **aria2**：生产唯一媒体 transfer backend，只负责已提取直链的传输，不能替代 gallery-dl 的 X extractor（注：当扩展批量发现提供通过域名白名单校验且包含完整正文/媒体 ID 的直链候选时，允许在 `extract_v2` 入口旁路二次 `gallery-dl extract`，仍统一交由 `aria2` 下载）。关闭 `use_aria2` 在生产配置写入时 fail-closed 拒绝。
- **aria2 协议层**：`xarchive-download` 已定义 RPC 请求、GID、状态和文件进度模型，并提供跨平台 loopback HTTP JSON-RPC client 与 `Aria2Supervisor` 进程监督层，生产路径已全面收敛至 `aria2-only` 传输与容器/Job 进程隔离。
- **Downloader 参数信任边界（共享 E3 Linux 验收通过；Windows 验收待办）**：Rust 是用户自定义 downloader 参数策略的唯一验证权威；Sidecar 只负责协议结构与 argv 边界，不重复维护用户选项 allowlist。生产任务和批次写入 v3 快照，执行前复验参数策略与所选工具兼容性；Linux 实际 spawn 测试覆盖 aria2 supervisor argv/secret-file 顺序，以及 gallery-dl DownloadRunner 的 argv 边界。gallery-dl allowlist 仍为空，故拒绝其所有用户参数；这不代表用户参数功能已对 gallery-dl 启用。Windows Named Pipe、原生子进程及打包 artifact 验收仍未执行，见下载输出 Plan 和 Windows Validation Queue。
- **Sidecar v2 task arguments（结构与传递已实现；gallery-dl 用户参数仍关闭）**：`download` 可选携带 `user_args: string[]`，Rust 命令模型和 Python worker 做结构/长度验证，Python 仅在该次 gallery-dl download 的 argv 中逐项传递。共享 Linux 测试经 `DownloadRunner` 实际 spawn 验证 argv 边界；生产设置仍因空 allowlist 拒绝 gallery-dl 用户参数，且不得把参数传递接线表述为该功能已启用。
- **Telegram contract/transport**：`xarchive-telegram` 提供 SecretStore abstraction、Bot API request models、metadata formatter、UTF-8 continuation、media group 分组和基于 `reqwest` + Rustls 的 HTTPS transport；发送持久化与恢复、sender worker、命令和 UI 已在 Desktop 接线。Windows Credential Manager adapter 与真实账号发送仍属 Windows 工作。
- **Reliability/TagEngine**：`xarchive-core` 提供错误类别、retry/backoff policy、Windows-safe 用户目录名和确定性的 TagEngine 规则匹配。
- **IDM**：不进入核心架构，最多作为未来个人环境中的实验性外部提交功能。

## 关键不变量

1. Rust/主 SQLite 是唯一业务事实来源。
2. Sidecar/aria2 只产生执行事件，不能自行决定归档最终成功。
3. 当前下载使用 Job staging；C1 目标改为 attempt 隔离的 staging，由 Rust 校验并经可恢复工作流提交最终目录。不同进程可并发处理不同 Job；同 Job 和最终目的地竞争须由经过同进程与跨进程验证的协调及 no-replace 文件操作保护。现有 helper 与跨进程测试不构成生产保证；该目标尚未实现。
4. Extension 与 Desktop 只传 metadata、命令、状态及用户显式授权的临时会话 Cookie（用于绕过运行中浏览器 Cookie 文件锁与 App-Bound Encryption，见 [runtime-cookie-handoff.md](runtime-cookie-handoff.md)）；Cookie 不落入 SQLite 或日志，仅写入即用即删的受限临时文件供 Sidecar `--cookies` 使用。不传媒体二进制。
5. 同一 Tweet ID 的活动归档任务必须幂等。