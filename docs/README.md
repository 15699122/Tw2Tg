# 文档索引

本目录保存 XArchive 的当前架构、开发方法、协议说明和平台验证文档。

## 阅读顺序

1. 项目使用者先阅读根目录 [`README.md`](../README.md)。
2. 新开发者阅读 [`development/setup.md`](development/setup.md) 和 [`architecture/repository-map.md`](architecture/repository-map.md)。
3. 理解系统边界时阅读 [`architecture/overview.md`](architecture/overview.md)、[`architecture/runtime-flow.md`](architecture/runtime-flow.md) 和 [`architecture/data-model.md`](architecture/data-model.md)。
4. 开始功能开发前阅读 [`development/status.md`](development/status.md)、[`development/roadmap.md`](development/roadmap.md) 和 [`development/testing.md`](development/testing.md)。
5. 涉及跨进程消息时阅读 [`protocols/overview.md`](protocols/overview.md)。
6. 正式跨平台交接前阅读 [`development/git-platform-handoff.md`](development/git-platform-handoff.md) 和 [`development/platform-handoff-prompts.md`](development/platform-handoff-prompts.md)。
7. 涉及 Windows 时阅读 [`development/cross-platform-validation.md`](development/cross-platform-validation.md)（流程导航与权威文档入口）、[`development/git-platform-handoff.md`](development/git-platform-handoff.md)、[`validation/windows.md`](validation/windows.md) 和当前 [`validation/windows-queue.md`](validation/windows-queue.md)。
8. 负责发布时按顺序阅读 [`release/release-policy.md`](release/release-policy.md)、[`release/release-checklist.md`](release/release-checklist.md) 和 [`release/release-history.md`](release/release-history.md)，再按需查 [`release/notes/`](release/notes/) 中的逐版本说明。

## 文档职责

| 目录/文档 | 权威内容 |
|---|---|
| `architecture/` | 稳定的组件边界、运行流、数据模型、ADR 和文件职责 |
| `development/status.md` | 当前实现状态、限制和外部依赖 |
| `development/roadmap.md` | 未来开发方向、依赖和完成标准 |
| `development/archive/v0.3.0-plan.md` | `v0.3.0` 开发计划（历史归档）：`InternalRenameV2`、账号批量归档、便携版更新、自动配对与 5 资产发布规范 |
| `development/desktop-download-output-plan.md` | 下载输出设置、任务快照、命名/恢复、工具参数、主题与配置交换的当前详细 Plan |
| `development/testing.md` | 测试层级、命令、fixture 和验证门槛 |
| `development/archive/` | 只读历史开发记录与已交付/过时批次计划归档（含 `v0.3.0-plan.md`、`branch-integration-release-plan.md`、`v0.2.x` 修复计划、`2026-10` Windows 批次计划等）；历史状态不代表当前实现 |
| `development/release-documentation-refactor-plan.md` | 发布文档归并批次的执行记录；该文件含状态口径差异，当前归档/关闭状态 `NEEDS_REVIEW` |
| `development/risk-register.md` | 当前仍有效的风险和缓解措施 |
| `development/security-remediation-plan.md` | 依赖与供应链安全告警的评估基线、分批整改计划和验收门槛（计划文档，非验证证据） |
| `development/archive/branch-integration-release-plan.md` | 分支收敛清单、`dev`/`main` 同步顺序与 `v0.2.0` 发布门槛（历史归档，非当前通用发布政策） |
| `development/release-documentation-refactor-plan.md` | 发布文档重构计划：统一为 `docs/release/` 的目标结构、迁移清理规则与验证方案（计划文档，非验证证据） |
| `development/documentation-governance-plan.md` | 文档治理与 Agent 工具接入升级计划：权威职责表、0-7 号执行批次、去重与归档规则、外部来源与许可证治理、Agent 指令分层（计划文档，非验证证据） |
| `development/agent-tooling.md` | Agent 接入记录：指令发现路径、skills 位置与发现状态、会话恢复顺序与长期记忆导航索引、已验证与仅为假设的事实、个人配置边界；不写入模型名或 CLI 子命令 |
| `development/shared-state-reconciliation-plan.md` | 当前 Plan：核销既有 dirty 源码、重封已评审架构基线、分离当前实现与既定目标、纠正会话记忆规则；不含 Windows 实现（计划文档，非验证证据） |
| `references/external-sources.md` | 外部来源登记：来源、固定版本、使用性质（参考/改编/补丁/再分发）、许可证状态与未决义务；`LICENSE_UNVERIFIED` 项不得当作已核实 |
| `release/release-policy.md` | 通用发布政策：RC 准入、分层门槛、延期的受限发布授权、Owner 职责与编号/tag 规则 |
| `release/release-checklist.md` | 每次发布复用的执行模板：按阶段记录状态、证据、责任人、阻塞原因与后续动作 |
| `release/release-history.md` | 各版本存在性与发布状态的索引；区分发布、资产、WDIO 与产品验收，未核实项显式标注 |
| `release/notes/` | 逐版本发布说明；每份必须区分已验证事实、未验证范围和授权情况 |
| `release/migration/` | 已退役 `pre.N` 编号的迁移记录与机器可读冻结台账（历史证据，只读） |
| `development/archive/desktop-ui-known-folder-fix-plan.md` | v0.2.0 修复批次计划（历史归档）：Dashboard 卡片等高、侧栏服务状态外观、Downloads known folder 解析 |
| `development/archive/desktop-ui-density-icon-fix-plan.md` | v0.2.1 界面紧凑化与高清图标修复批次计划（历史归档） |
| `development/desktop-settings-panels-plan.md` | 设置折叠面板与 Telegram 表单视觉统一批次计划、平台所有权和 Windows 验收范围（计划及实现记录，非 Windows 验证证据） |
| `development/desktop-ui-consistency-polish-plan.md` | 桌面端 UI 一致性与视觉打磨计划：工作台、账号归档、任务记录、记录导入、下载配置与设置页的卡片化、表单与按钮层级、错误/状态语义、双层滚动条、等宽字体与本地化排版（跨平台计划文档，非验证证据） |
| `development/telegram-local-bot-api-plan.md` | Telegram Local Bot API 计划：恢复被暂停的 Telegram 发送范围、外部 Local Bot API Server、流式上传、发送 Outbox／恢复、`file_id` 缓存、Unigram 接收端验收（计划文档，非验证证据） |
| `user-guide/telegram.md` | Telegram 当前未接入状态及凭据轮换/待发队列续接的目标用户行为；目标说明不表示生产发送能力已实现 |
| `development/browser-automatic-pairing-plan.md` | Browser Extension 与同机 Desktop 的 Native Messaging bootstrap、一次性 ticket、WebSocket、Windows Named Pipe/注册/冷启动分批计划；计划文档，不是实现或验证证据 |
| `review/` | 周期性工程审查报告：发现、证据、严重性/置信度与验证状态；不作为实现事实来源 |
| `review/engineering-audit-2026-09-26.md` | 2026-09-26 只读工程审查报告；整改计划见 `development/roadmap.md` R7，风险见 RISK-014 至 RISK-022 |
| `review/hybrid-architecture-audit-2026-11-27.md` | 2026-11-27 混合架构现状审计、跨语言/双平台风险清单、Phase 1–4 路线图与待拍板决策（计划与审计基线，非实现或验证证据） |
| `review/project-status-roadmap-review-2026-12-10.md` | 2026-12-10 项目现状盘点与路线图评审：核心能力矩阵、主链路缺口、P0–P2 完善计划与新功能提案（评审与规划基线，非验证证据） |
| `development/cross-platform-validation.md` | Linux ↔ Windows 开发与验证流程 |
| `validation/windows.md` | Windows 验证执行规范和报告模板 |
| `validation/windows-queue.md` | 当前 Windows Validation Queue，唯一当前队列事实源 |
| `validation/windows-validation-history.md` | 2026-10 起 Windows 验证历史索引与批次证据入口；不作为当前队列 |
| `development/windows-validation.md` | 2026-09 及更早 Windows 验证原始档案和兼容入口；独有证据逐项迁移状态为 `NEEDS_REVIEW`，不可删除或压缩 |
| `validation/windows-wdio-handoff.md` | WDIO Windows 后续操作配方及历史 handoff；当前 queue 仍有引用，可复用配方迁移和退役状态为 `NEEDS_REVIEW` |
| `protocols/` | 跨进程协议、消息顺序和 Schema 关系 |

## 事实来源优先级

1. 当前代码、配置和 Schema。
2. `architecture/` 中描述稳定行为的文档。
3. `development/status.md` 和 `roadmap.md`。
4. 当前验证队列和最新验证记录。
5. `aidlc-docs/` 中的 inception 文档；这些文档是初始设计快照，不覆盖当前实现。

## 文档维护规则

- 当前状态、未来计划和历史验证必须分开记录。
- README 不保存逐轮测试结果、内部工作流或 Windows 验证流水账。
- 新增或移动人工维护文件时，必须同步更新 `architecture/repository-map.md`。
- 文档中的 PASS、完成和阻塞状态必须有对应代码或验证证据。
- 旧路径在兼容期内保留索引或迁移说明，不复制整份内容。

## Ownership and handoff

- Platform ownership and handoff: development/platform-ownership.md
- Git-based cross-platform handoff: development/git-platform-handoff.md
- Daily owner prompts: development/platform-handoff-prompts.md
- Unified validation policy: validation/validation-policy.md
- Current platform handoff: status/platform-handoff.md
- Windows validation history: validation/windows-validation-history.md
- Code audit guidelines: review/code-audit-guidelines.md
- Repeatable workflows: ../.agents/skills/
