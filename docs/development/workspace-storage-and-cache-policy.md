# 本地工作目录存储、编译缓存与生命周期管理规范

> 本文档用于规范 Windows 本地工作区（`E:\Shiraishi\VSCode Workspace\Tw2Tg`）中编译缓存、验证产物、运行日志、半永久化离线资产与持久化数据目录的存放位置、保留周期和清理策略，防止因多轮 Rust/Tauri 构建与历史验证副本累积导致磁盘占用失控。
>
> 正式跨平台 Git 交接与受控验证证据路由仍以 [`git-platform-handoff.md`](git-platform-handoff.md)、[`../validation/validation-policy.md`](../validation/validation-policy.md) 和 [`../architecture/repository-map.md`](../architecture/repository-map.md) 为准；本规范不改变任何受 Git 跟踪的源码契约或发布门槛。

---

## 1. 目录生命周期五级分类

| 级别 | 定位 | 典型目录 | 保留策略 | 容量目标 |
|---|---|---|---|---|
| **L1 永久受控** | Git 跟踪源码、文档、脚本、CI 与仓库元数据 | `crates/`、`desktop/src*`、`extension/`、`sidecar/src/`、`docs/`、`scripts/`、`.git/` | 永久保留；`.git/` 定期执行 `git gc` | 源码 < 20 MiB；`.git/` 无松散对象膨胀（当前单 pack 约 2.18 GiB） |
| **L2 半永久化** | 跨轮次复用的离线运行时、工具二进制、开发依赖与当前基线便携包 | `validation-artifacts/webview2-fixed-*`、`manual-validation/driver-*`、`aria2/1.37.0/`、`gallery-dl/`、`dist-portable/`（限保留项）、`node_modules/`、`.venv*`、`X-Archive/` | 仅保留当前目标版本与活跃 handoff 引用版本；升级后淘汰旧版 | **< 2 GiB** |
| **L3 编译缓存** | 可 100% 重建的 Rust / Node / Python 构建中间产物 | 根目录 `target/`、`desktop/src-tauri/target/`、`desktop/dist/`、`.vite/`、`sidecar/{build,dist,xarchive-downloader}/` | 仅保留**单一主 `target/`**；禁止在多份检出或历史验证目录保留独立 `target/` | 活跃期 **< 35 GiB**；闲置可清至 0 |
| **L4 验证与日志** | 本机测试运行过程产物、E2E 诊断日志、截图与临时媒体根 | `validation-artifacts/<batch>/`、`desktop/test-artifacts/`、`desktop/logs/`、`aria2/runtime-test*`、`manual-validation/<ts>/` | 仅保留当前活跃批次；完结并提取受控证据后 7 天内清理 | **< 500 MiB** |
| **L5 一次性临时** | 单次故障注入、ACL 测试、大容量媒体下载测试数据 | `%TEMP%\tw2tg-*`、`*pytest-temp*`、隔离盘符测试根 | 测试进程退出前即时清理；严禁写入大媒体到工作区内部 | 用完即删（0） |

**总体容量红线**：日常开发含增量编译缓存时工作区总占用控制在 **40 GiB 以内**；清理编译缓存后的静默基线应低于 **5 GiB**。

---

## 2. 编译缓存目录规范（L3）

### 2.1 允许存在的编译缓存位置

| 路径 | 所属工具链 | `.gitignore` 状态 | 清理方式 |
|---|---|---|---|
| `target/` | 根目录 Cargo workspace（`debug/`、`release/`、`x86_64-pc-windows-msvc/`） | 已忽略 | `cargo clean` 或按需删除 `target/debug/incremental/`、`target/release/` |
| `desktop/src-tauri/target/` | Tauri CLI 独立调用时的产物缓存 | 已忽略 | 同上 |
| `desktop/dist/`、`desktop/.vite/` | Vite 前端构建缓存 | 已忽略 | `npm run build` 自动覆盖或直接删除 |
| `sidecar/build/`、`sidecar/dist/`、`sidecar/xarchive-downloader/` | PyInstaller 打包中间文件与本地输出 | 未忽略（需注意勿提交） | 仅本地验证 sidecar 打包时生成，可随时重建 |
| `**/__pycache__/`、`.pytest_cache/`、`.ruff_cache/` | Python / pytest / ruff 缓存 | 已忽略 | 随需要删除 |

### 2.2 强制约束：禁止多份 `target/` 并存

1. **禁止在 `validation-artifacts/<batch>/` 内残留 `target/`**：历史验证目录膨胀至百 GB 的首要原因是每个批次保留了 7–15 GiB 的 `target/`、`target-release/` 或 `tauri-target/`。验证脚本应在采集完 `.exe` 哈希、`.log` 和 `.json` 回执后立即移除临时 `target/`。
2. **禁止在嵌套 Git 检出中保留独立 `target/`**：如 `.windows-validation-<sha>/target/{debug,release}`。若需隔离源码工作树进行构建，应通过环境变量将 `CARGO_TARGET_DIR` 指向统一的外部缓存目录或根目录 `target/`，并在批次结束后清理 `debug/` 与 `release/`，仅保留轻量的文本 `.log` 证据。
3. **局部瘦身优先于全清**：日常仅需释放空间但希望保留依赖编译缓存时，可先删除 `target/debug/incremental/`（通常占 8–12 GiB）和 `target/x86_64-pc-windows-msvc/`，保留 `target/debug/deps/`。

---

## 3. 验证文件与产物目录规范（L4）

### 3.1 仓库内受控证据 vs 本地临时产物

- **受控永久证据（可提交 Git）**：位于 `docs/validation/evidence/<batch>/`，只允许存放精简后的文本日志、`.json` receipt/manifest、关键验证脚本与压缩后的核验截图（`.jpg`/`.png`）。
- **本地非受控产物（`validation-artifacts/`）**：位于工作区根目录 `validation-artifacts/<batch>/`，**严禁**提交进 Git（当前 `.gitignore` 未显式屏蔽该目录，操作 `git add` 时务必确认未误加）。
- **WDIO E2E 产物（`desktop/test-artifacts/wdio/`）**：由 `desktop/wdio.conf.mjs` 默认 `WDIO_LOG_DIR ?? "test-artifacts/wdio"` 写入（已被 `.gitignore` 忽略），启动诊断快照位于其 `startup/` 子目录（`session-start.json`、`failure.json` 等，参见 `desktop/e2e/support/native-startup.mjs`）。

### 3.2 清理与安全防护要求

1. **批次闭环即清理**：当一个 Windows 验证批次完成交接（对应结果已写入 `docs/validation/` 且不再需要本地二进制调试）时，只保留必要日志文件或直接归档至受控 evidence 后删除 `validation-artifacts/<batch>/`。
2. **严禁使用会穿透 Junction/Symlink 的递归删除**：`npm` workspace 测试（如 `npm-cleanroom/node_modules/@tw2tg/*`）和路径逃逸探针（如 `junction-probe/`）会在产物目录中创建 NTFS Junction / 符号链接。清理前必须检查 `FILE_ATTRIBUTE_REPARSE_POINT`（`0x400`），仅卸载重解析点本身而不递归其目标目录。
3. **ACL 测试目录必须自清理**：涉及 `icacls` 拒绝访问或只读故障注入的测试（如 `pytest-temp`），必须在测试 `finally` 阶段恢复原始安全描述符后再删除；否则会留下当前非提权会话无法删除的 `WinError 5` 残留目录。
4. **嵌套目录清理**：禁止将大型验证目录再生成到 `desktop/src-tauri/validation-artifacts/` 等子包目录下，统一收口到根级 `validation-artifacts/` 或系统 `%TEMP%`。

---

## 4. 日志目录规范（L4 / 运行时）

| 日志类别 | 标准路径 | 轮转与上限约束 | 说明 |
|---|---|---|---|
| **Desktop 应用运行时日志** | `<portable_root>/logs/xarchive-*.log` | 由 `desktop/src-tauri/src/logging.rs` 控制：默认最多保留 5 个文件、单文件 8 MiB 轮转、单行 16 KiB 截断并脱敏 | 便携版运行根目录由 `XARCHIVE_PORTABLE_ROOT` 或 `.exe` 所在目录决定（`portable.rs`） |
| **WDIO / E2E 运行日志** | `desktop/test-artifacts/wdio/` 或通过 `WDIO_LOG_DIR` 重定向至 `validation-artifacts/<batch>/wdio/` | 按轮次覆盖或手清 | 避免继续往 `desktop/logs/` 累积零散 `wdio-*.log` |
| **本地测试日志** | `desktop/logs/`、`aria2/runtime-test*/` | 单批完成后清理；勿将含本地路径或凭据的原始日志提交 Git | `desktop/logs/` 当前未在 `.gitignore` 中，注意勿误提交 |

---

## 5. 半永久化保存目录规范（L2）

以下目录用于避免重复下载大型离线组件、丢失当前活跃 handoff 绑定的构建产物或破坏本地工具状态，**清理时应优先保留，仅按版本淘汰**：

### 5.1 离线浏览器运行时与驱动缓存

- `validation-artifacts/webview2-fixed-<version>/`（例如 `webview2-fixed-153.0.4234.48/`，约 678 MiB）：用于固定版本的离线 WebView2 回归验证。
- `manual-validation/driver-<version>/`（例如 `driver-153.0.4234.48/`，约 43 MiB）：与目标 WebView2 主版本匹配的 `msedgedriver.exe`。
- `validation-artifacts/migration-tools/`（约 56 MiB）：本地迁移辅助工具包。
- **保留规则**：每个主版本仅保留 **1 份最新可用版本**；确认新版本可用后删除旧版本。

### 5.2 便携版输出目录（`dist-portable/`）

由 `desktop/scripts/build-portable-windows.mjs` 与 `desktop/scripts/portable-package.mjs` 管理的唯一相对输出命名空间。

- **应保留的内容**：
  1. 默认本地构建目录：`dist-portable/XArchive/`；
  2. **当前活跃 handoff 文档明确引用的构建包与校验压缩包**：例如 `docs/status/platform-handoff.md` 与 `docs/validation/evidence/windows-f3-20261018/` 绑定的 `XArchive-0.2.1-dev-dc731cc-windows-x64-full/` 及 `*-validated.zip`；
  3. **最新 1–2 个测试/预发布构建**：例如最新 `v0.3.0-pre10/` 及当前带测试数据库的 `local-pre9-fix/`。
- **应定期清理的内容**：历史已作废或已迭代的 `v0.3.0-pre1` ~ `pre9`、`XArchive-0.2.1-dev-<old_sha>*` 与旧日期压缩包（每份 40–140 MiB，极易累积至数 GiB）。

### 5.3 本地工具二进制与运行时依赖

- `aria2/1.37.0/`、`gallery-dl/`、`sidecar/aria2/`、`sidecar/gallery-dl/`：受固定版本约束的本地外部工具二进制（合计约 55 MiB），长期保留以支持离线启动与测试。
- `node_modules/`、`desktop/node_modules/`、`.venv/`、`.venv-windows-validation/`：本地 Node 与 Python 虚拟环境（合计约 230 MiB），除非更换依赖版本或修复损坏环境，否则保持不动。

### 5.4 本地状态、内存快照与隔离测试数据库

- `.antigravity/`（如 `memory/architecture_decisions.md`、`memory/backlog.md`）、`.codex/`：本地 Agent 会话恢复文档与配置快照，禁止删除。
- `X-Archive/`（含 `_database/` 与 `_staging/`，`.gitignore` 已忽略）：本地轻量级验证数据库，保留但**禁止存入真实账号凭据或海量媒体下载文件**；高容量下载/导入回归测试统一使用 `%TEMP%\tw2tg-*` 或 `TW2TG_WINDOWS_FIXTURE_ROOT` / `TW2TG_GUI_MATRIX_ROOT` 指向的独立一次性目录。
- `.windows-validation-<sha>/`：若存在本地尚未合入远端的独立验证分支或未复核的日志，保留其 Git 仓库与 `.log`/`.json` 文本证据，**禁止保留其中的 `target/debug` 和 `target/release`**。

---

## 6. `.git/` 仓库体积维护规范

Windows 频繁切换分支、重放或强制中断构建/测试操作会积累大量未打包松散对象（loose objects）与中断产生的 `tmp_obj_*` 文件。

- **检查对象占用**：
  ```powershell
  git count-objects -vH
  ```
- **触发阈值与处理**：当 `size`（松散对象总大小）超过 **500 MiB** 或出现大量 `garbage`（`tmp_obj_*`）时，在标准非沙箱终端执行：
  ```powershell
  git gc
  ```
- **注意**：在受限沙箱环境（对 `.git/` 目录设有写拒绝 ACL）中，`git gc` 会因无法创建 `.git/gc.pid.lock` 而失败，需在本地正常权限终端运行。

---

## 7. 日常巡检与安全清理清单

### 7.1 清理前必查项

1. **检查 `docs/status/platform-handoff.md` 与当前活跃 `docs/validation/`**：确认目标 `dist-portable/` 或 `validation-artifacts/` 子目录未被当前活跃游标引用。
2. **检查未提交改动**：执行 `git status --short`，对嵌套检出执行 `git -C <nested_dir> status --short`，确认不误删未提交的测试或源码修改。
3. **检查大媒体与数据库**：确认待删目录中无用户个人有效 `archive.sqlite3` 数据或需保留的外部导出文件。
4. **验证脚本路径安全**：构建便携包时依赖 `validatePortableOutputDir` 校验，手工清理时切勿使用带 `*` 的宽泛路径且不要跟随 NTFS 重解析点。

### 7.2 推荐空间巡检命令（PowerShell）

查看仓库顶层各目录当前占用（需忽略符号链接/Junction 重复计算）：

```powershell
Get-ChildItem -Force | ForEach-Object {
  $item = $_
  if ($item.PSIsContainer -and -not ($item.Attributes -band [IO.FileAttributes]::ReparsePoint)) {
    $sum = (Get-ChildItem $item.FullName -Recurse -File -Force -ErrorAction SilentlyContinue |
      Where-Object { -not ($_.Attributes -band [IO.FileAttributes]::ReparsePoint) } |
      Measure-Object -Property Length -Sum).Sum
    [PSCustomObject]@{ Name = $item.Name; GiB = [Math]::Round($sum / 1GB, 3) }
  }
} | Sort-Object GiB -Descending | Format-Table -AutoSize
```

### 7.3 快速安全清理命令参考

- **仅清理根目录增量编译缓存（保留依赖缓存 `deps/`）**：
  ```powershell
  Remove-Item -Recurse -Force .\target\debug\incremental, .\target\x86_64-pc-windows-msvc -ErrorAction SilentlyContinue
  ```
- **彻底清理根目录 Cargo 编译缓存**：
  ```powershell
  cargo clean
  ```
- **清理前一次手工/自动化临时目录**：
  ```powershell
  Remove-Item -Recurse -Force .\aria2\runtime-test*, .\desktop\test-artifacts\wdio -ErrorAction SilentlyContinue
  ```
- **处理测试遗留的拒绝访问 `pytest-temp` 目录（需在具备所有权或管理员权限的终端执行）**：
  ```powershell
  icacls "<locked-pytest-temp-path>" /reset /T /C /Q
  Remove-Item -Recurse -Force "<locked-pytest-temp-path>"
  ```
