# Midway MW-01 工程基座计划（2026-12-10）

制定时间 `2026-12-10 06:26:51 UTC`。采用 Eli Ma 于 `2026-12-10 06:14:41 UTC` 批准的 [计划模板 v1.0](plan-template.md)。**已收口（40/40 `done / complete`，M2 已完成）**：Phase 0（`v0.1.0`）、前滚修复 `FIX-01..FIX-04`（`v0.1.1`、`v0.1.2`、`v0.1.13`、`v0.1.17`）、Phase 1 功能与性能门 `FB-05..FB-25`（`v0.1.3..v0.1.19`，20 个不可变 Release 全数成立）及末三张 `no-release` 文档/审计卡（`FB-08` `bf59596d...`、`FB-26` `a067257f...`、`FB-27` `bb85e522...`，均已通过三端 `CI 8/8`），于最终内容树 `bb85e522...` 重建 `.env.test` 通过全部计划级全量验收（`fmt`、host/Linux/Windows `clippy`、10 次 `docs_check.py`、10 次 `panic_guard.py`、`ci_guard` 6/6、`version_surface_sync` 4/4 与全量 `nextest` `98/98`）并以本纯记账提交收口（本记账提交自身 D 结果适用模板终止链例外）。
### 使用规则

每次推进任务卡，须在同一变更同步[计划执行台账](plan-status.md)的任务状态、版本或提交和 UTC 时间。日期计划已登记于[长期路线图](plan-long.md)。
证据写在本计划的任务卡与实施证据汇总中；仓库内禁止另建证据目录、日志、截图或测试结果文件。本次编制只交付计划。FB-27 实质交付后先等其自身 main CI，再执行计划级全量；仅最终纯记账提交自身的 D 结果适用模板第 72 行例外，由发布者在下一次例行同步补记。
## 文档职责
### 适用范围
从空工程建立 Rust 工作区，让本机用户在三个平台通过同一 CLI 查询 daemon 状态和订阅脱敏事件，并建立可核验的版本与发布链。
### 非目标
OCI 存储、运行时适配器、Compose 执行及桌面 GUI 由后续计划承接。此处仅冻结控制面和测试隔离约定。
### 成功定义

v0.1.0 至 v0.1.19 的提交、三端产物与发布测试可追溯；支持版本、状态、事件及可操作的错误；FB-08、26 的文档及 FB-27 审计记录可供下一份计划直接消费。
## 事实基线

| 项目 | 已核对的制定基线 |
|---|---|
| 仓库 | libra-tools/midway，main@3900f0d80cbe553dfb86c2dc3e55561272432521f0ce4ff1cf3e97b0104cc146 已推送 origin/main，Libra SHA-256、签名启用 |
| 七个已跟踪文件 | .gitignore、.libraignore、LICENSE、README.md、docs/development/plan/ 下的 plan-template.md、plan-status.md、plan-long.md |
| 工具链 | aarch64-apple-darwin，rustc 1.99.1、cargo 1.99.1、clippy 0.1.99、cargo-nextest 0.9.143、libra 0.30.767、gh 2.106.0 |
| 格式化 | cargo +nightly 1.101.0-nightly、rustfmt 1.11.0-nightly |
| 来源 | rk8s-dev/rk8s@c862eea340b63aef22435614793cc668aa77b926，提交于 2026-07-26T13:23:31Z，核对于 2026-12-10。MW-01 直接代码依赖为零。 |
固定基线核对方法：BASE 为上述完整 SHA。先用 baseline.sh 一次读取全树，再按精确行验证七个已有文件与本卡缺失路径。命令读取失败立即停止。已有依据为 .gitignore:1-24、.libraignore:1-24、plan-template.md:36-63、485、492、plan-long.md:35-48。上游固定提交中实际参照 project/rkforge/src/commands/compose/、project/rk8s-oci、project/rk8s-runtime-api。
### 当前缺口

| 编号 | 缺少的可交付物 | 承接 |
|---|---|---|
| GAP-01 | 无工作区、错误目录与 tracing | FB-01、FB-09 |
| GAP-02 | 无 CLI 版本及 JSON 信封 | FB-02 |
| GAP-03 | 无 CI 与原生发布制品验证 | FB-03、33、18、21、34、10、35、28、22、29、19、30、23、31 |
| GAP-04 | 无初始 Release | FB-04 |
| GAP-05 | 无配置模型与平台加载机制 | FB-05、11 |
| GAP-06 | 无本地 IPC、广播与恢复 | FB-06、16、24、36、12、32、17 |
| GAP-07 | 无公开 daemon 命令、统一错误及预算数据 | FB-14、07、20、13、15、25 |
| GAP-08 | 无开发指引与兼容骨架 | FB-08、26、27 |
## 与其它计划的关系

| 对象 | 本计划关系 |
|---|---|
| [长期路线图](plan-long.md) | MW-01 已实现并收口（40/40 `done / complete`，`v0.1.0..v0.1.19` 发布证据与 `FB-27` 终版全量验收均齐备）。 |
| [执行台账](plan-status.md) | 已登记 40 卡（含前滚修复 `FIX-01`、`FIX-02`、`FIX-03`、`FIX-04`）；随执行推进同步追踪 DEP、DEFER 与验收结果。 |
| [治理模板](plan-template.md) | v1.0 为规范性基线，完整检查步骤按模板执行。 |
| [rk8s 固定版本](https://github.com/rk8s-dev/rk8s/tree/c862eea340b63aef22435614793cc668aa77b926) | 参照 OCI 与运行时边界，禁止在本期 workspace 引入其 crate。 |
## 评审结论与修订记录

| 自审维度 | 规划判断与落实位置 |
|---|---|
| 合理性 | 先提供 CLI 与稳定机器接口，GUI 可后续独立接入。 |
| 可行性 | 本机覆盖 macOS，Linux 与 Windows 按具名 CI job 留证。 |
| 任务卡粒度 | 单轴交付，计数见 16 列审计表。 |
| 依赖与顺序 | 共享清单与文档由串行 DAG 保护。 |
| 完整性 | 每个公开命令对应用户文档与 target。 |
| 安全性 | 同用户端点、有界帧、凭据脱敏与隔离根分别验收。 |
| 功能正确性 | 版本不支持、daemon 不可用与订阅落后有明确结果。 |
| 接口兼容 | schema_version、退出码与 IPC 版本分别冻结。 |
| 跨平台一致性 | Windows 权限由真实 Named Pipe 用例判定。 |
| 数据流与控制流 | 命令解析进入协议客户端，服务端验证后回复或订阅。 |
| 性能与容量 | 限制帧和广播容量，慢客户端不能扩大共享队列。 |
| 可靠性与容错 | 校验端点归属后才清理，封存已发 tag。 |
| 可维护性 | 核心错误与 JSON envelope 共享，版本单一继承。 |
### 修订历史

| 时间 | 触发 | 变更内容 | 原卡 → 新卡 | 受影响的引用 |
|---|---|---|---|---|
| 2026-12-10 06:26:51 UTC | 初版成稿 | 八卡基线 | — | 路线图、台账、四个发布窗口 |
| 2026-12-10 07:00:22 UTC | R1 双审收敛 (G-09) | 保留原编号，拆出五个可独立恢复的切片 | FB-01 → FB-01/09；FB-03 → FB-03/10；FB-05 → FB-05/11；FB-06 → FB-06/12；FB-07 → FB-07/13 | 实施顺序、REL-01、审计表、D 门表、测试矩阵、追溯表、里程碑、plan-status.md、plan-long.md |
| 2026-12-10 07:16:03 UTC | R2 双审修订（G-09） | 修正执行守卫、独立谓词与公共门归属 | FB-07 → FB-07/14；FB-13 → FB-13/15 | DAG、版本、D 门、卡表、测试、追溯、里程碑、台账与路线图 |
| 2026-12-10 07:33:39 UTC | R3 双审整改，Codex | CI 与发布验后、Unix/Windows 传输、生命周期、CLI 错误面分卡 | FB-03 → FB-18；FB-10 → FB-19；FB-06 → FB-16；FB-12 → FB-17；FB-07 → FB-20 | 20 卡 DAG、所有权、版本、D 表、台账与路线图 |
| 2026-12-11 01:57:28 UTC | R4 双审整改 | 20 → 31 卡，发布与静态检查加固 | FB-16..FB-31 | 脚本、DAG、版本、所有权与路线图 |
| 2026-12-11 02:37:51 UTC | R5 双审整改 | 31 → 36 卡，拆分 FB-03/18/21/10/22/19/24/12 的判据与职责 | FB-32..FB-36 | docs_check.py、rel_guard.py、ci_guard.py、family.sh、版本矩阵与路线图 |
| 2026-12-11 03:12:49 UTC | R6 定点微调 | FB-03 重试与 checkout、FB-24 超限拒绝与分配时点、FB-34 精确五步 | FB-03/24/34，36 卡不变 | 审计表、守卫及 R7 复审门 |
| 2026-12-11 06:51:31 UTC | R7 双审 PASS 记账 | 登记 OpenCode 与 Hermes R7 PASS 结论并打开 FB-01 开工门（任务卡与脚本零实质修改） | —，36 卡不变 | 概述、Review log、plan-long.md、plan-status.md |
| 2026-12-11 17:34:17 UTC | ER-10 / ER-02（FB-04 `v0.1.0` D 组失败前滚） | `v0.1.0`（`f3126947...`）因 `actions/checkout@v4` 不兼容 Git SHA-256 仓库在远端全平台失败；依 `immutable-release` 保留 `v0.1.0` tag/Release 不变，新建前滚修复卡 `FIX-01`（`v0.1.1`，升级 `actions/checkout@v6` 并使 `paths_isolation::root` 检查匹配当前严格 semver）解除 `FB-04` 阻塞；后续十五卡顺延为 `v0.1.2..v0.1.16` 并将 `docs_check.py` 终版断言更新为 `'0.1.16'` | FB-04 (`blocked`) → FIX-01 (`v0.1.1`) → FB-05..25 (`v0.1.2..v0.1.16`)，37 卡 | DAG、版本表、FB-04/FB-05、docs_check.py、ci-and-release.md、plan-status.md、plan-long.md |
| 2026-12-11 18:08:41 UTC | ER-10 / ER-02（FIX-01 `v0.1.1` Windows Release 缺 `shasum` 前滚） | `FIX-01`（`ce2a9391...`）`CI4` 4/4 全绿且 Linux Release 成功，但 `v0.1.1` `release (windows-latest)`（job `150177722820`）在 `checksum` 步因 Git Bash 缺失 `shasum` 退出 127；依 `immutable-release` 保留 `v0.1.0`、`v0.1.1` 不变，新建前滚修复卡 `FIX-02`（`v0.1.2`，在 `.github/workflows/release.yml` 的 `checksum` 与 `integrity` 改用可移植 Python `hashlib.file_digest` 生成/校验严格 ASCII LF `.sha256`）；后续十五卡顺延为 `v0.1.3..v0.1.17` 并同步 `rel_guard.py`（`checksum`/`integrity`）与 `docs_check.py`（`'0.1.17'`） | FIX-01 (`blocked`) → FIX-02 (`v0.1.2`) → FB-05..25 (`v0.1.3..v0.1.17`)，38 卡 | DAG、版本表、FIX-01/FIX-02/FB-05、rel_guard.py、docs_check.py、ci-and-release.md、plan-status.md、plan-long.md |
| 2026-12-12 05:32:58 UTC | ER-02 定点修订（FB-11 `VER-5` 滤名避让 Rust 2024 关键字） | Rust 2024 中 `unsafe` 为保留关键字，实测 `fn r#unsafe()` 在 libtest/nextest 注册名为 `r#unsafe`，导致 `-E 'test(=unsafe)'` 返回退出码 4（`error: no tests to run`）；按 ER-02 审批结果将 `Task FB-11` `VER-5` exact filter 由 `test(=unsafe)` 定点修订为 `test(=unsafe_perms)`，作用域严格限于 `FB-11` 单项过滤名，不改变版本序列与 DAG | —，38 卡不变 | `Task FB-11` `VER-5`、`FB-11` R1 双审门复核 |
| 2026-12-12 14:52:59 UTC | ER-10 / ER-02（FB-14 `v0.1.12` Windows CI `AllocConsole` 失败前滚） | `FB-14`（`51d3d428...`）`Release` `48986924271` 6/6 `success` 且 `ci.yml` `48986777170` `fmt-clippy`/`ubuntu-latest` 70/70/`macos-latest` 72/72 全绿，但 `test (windows-latest)` `150671966010`（68 passed / 5 failed）全部 5 项 `cli_daemon_serve` 测试均在 `prepare_console()` `AllocConsole()` 因 ConPTY 下 `GetConsoleWindow()` 返回 `NULL` 且进程已绑定控制台而触发 `Access is denied. (os error 5)`；依 `immutable-release` 保留 `v0.1.12` 不可变并置 `FB-14` 为 `blocked`，新建前滚修复卡 `FIX-03`（`v0.1.13`，改用 `GetConsoleProcessList` 判定控制台绑定并在 `ERROR_ACCESS_DENIED` 时继续设置 `SetConsoleCtrlHandler`）；后续五张发版卡 `FB-07..25` 顺延为 `v0.1.14..v0.1.18` 并同步 `docs_check.py`（`'0.1.18'`） | FB-14 (`blocked`) → FIX-03 (`v0.1.13`) → FB-07..25 (`v0.1.14..v0.1.18`)，39 卡 | DAG、版本表、FB-14/FIX-03/FB-07..25、docs_check.py、plan-status.md、plan-long.md |
| 2026-12-13 15:22:00 UTC | ER-10 / ER-02（FB-13 `v0.1.16` Windows CI `cli_events::exit` 失败前滚） | `FB-13`（`58211b3d...`）`Release` `49126504504` 6/6 `success`（`release.sh D 0.1.16` exit 0）且 `ci.yml` `49126006307` `fmt-clippy`（`151117796059`）、`ubuntu-latest`（`151117796319` 92/92）、`macos-latest`（`151117796400` 94/94）全绿，但 `test (windows-latest)` `151117796341`（94 passed / 1 failed）中 `cli_events::exit` 在 `broker.close(); server.shutdown()` 后触发 `cli_events.rs:211:5` 退出码 `Some(1) != Some(0)`；根因为服务端 `PipeHandle::drop` 调用 `DisconnectNamedPipe` 后，客户端 `crates/midway-daemon/src/transport/windows.rs` `NamedPipeStream::read` 仅将 `ERROR_BROKEN_PIPE` 与 `ERROR_NO_DATA` 映射为 `Ok(0)` 而遗漏 `ERROR_PIPE_NOT_CONNECTED`（服务端 `PipeReader::read_overlapped` 已包含三者）；依 `immutable-release` 保留 `v0.1.16` 不可变并置 `FB-13` 为 `blocked / remote-pending`，新建前滚修复卡 `FIX-04`（`v0.1.17`，在 `NamedPipeStream::read` 补充 `ERROR_PIPE_NOT_CONNECTED` 至 `EOF_PIPE_ERRORS` 并新增 2 项 Windows 管道断开 EOF 单元测试）；后续两张发版卡 `FB-15`、`FB-25` 顺延为 `v0.1.18..v0.1.19` 并同步 `docs_check.py`（`'0.1.19'`） | FB-13 (`blocked`) → FIX-04 (`v0.1.17`) → FB-15..25 (`v0.1.18..v0.1.19`)，40 卡 | DAG、版本表、FB-13/FIX-04/FB-15..25、docs_check.py、plan-status.md、plan-long.md |
| 2026-12-13 18:57:41 UTC | M2 / 40/40 纯记账收口 | 全 40 张任务卡均完成 D 组全绿并收口（`FB-25` `v0.1.19` `f8e27f04...`、`FB-08` `bf59596d...`、`FB-26` `a067257f...`、`FB-27` `bb85e522...` `CI 49149258173` **8/8**）；于干净 `bb85e522...` 最终内容树重建 `.env.test` 并通过全部计划级全量验收（`fmt`、host/Linux/Windows `clippy`、10 次 `docs_check.py`、10 次 `panic_guard.py`、`ci_guard` 6/6、`workflow_common`、`actionlint`、`version_surface_sync` 4/4 与全量 `nextest` `98/98`），记录 `DEP-FB-04` 已交付待下游认领，同步归档 `plan-status.md` 第七节与 `plan-long.md` `MW-01` 为 `已实现` / `已收口`（纯记账提交自身 D 结果适用终止链例外） | FB-27 (`done / complete`)，40/40 收口 | 完成判据、性能摘要、实施证据汇总、Review log、`plan-status.md`（第六/七节）、`plan-long.md` |
## 已决议设计决策
### ADR-FB-01 工作区与 crate 边界

**Status: Accepted**　**Context:** 三端调用方需要同一份类型定义。

| Decision | Alternatives considered | Platform impact |
|---|---|---|
| 虚拟 workspace 使用 resolver = "3"、edition = "2024"、MIT、repository = "https://github.com/libra-tools/midway"。midway-core 管错误、MidwayPaths 和 JSON envelope；midway-ipc 管 IPC；midway-daemon 管端点与订阅；crates/midway-cli 的包名与二进制名均为 midway。 | 单 crate 难以隔离平台依赖；直接嵌入 rk8s 会提前绑定后端。 | 平台 transport 仅在 daemon 内条件编译。 |

**Consequences:** 所有成员继承 workspace 元数据，CLI 和协议可独立测试。 **Revisit when:** 下游需要新增公共接口时重新审查依赖方向。
### ADR-FB-02 版本来源与冷启动

**Status: Accepted**　**Context:** 空仓没有可作基准的已发布版本。

| Decision | Alternatives considered | Platform impact |
|---|---|---|
| 根 Cargo.toml 的 [workspace.package].version 唯一定版，成员 version.workspace = true。FB-01 定 0.1.0，FB-02 注册 version_surface_sync 并在最终树首绿，FB-04 首发。 | 各 crate 独立 bump 会造成版本漂移。 | 三端二进制与同一 tag 对齐。 |

**Consequences:** Phase 1 十五张代码卡依次独立 patch，每次验收并发版。 **Revisit when:** 出现独立分发且不兼容的 crate 时再审。
### ADR-FB-03 IPC v1 与隔离

**Status: Accepted**　**Context:** 本地端点必须可鉴别用户，协议必须能拒绝异常输入。

| Decision | Alternatives considered | Platform impact |
|---|---|---|
| 采用四字节大端长度前缀 JSON，MAX_FRAME_BYTES = 1 MiB，分配前校验，MAX_JSON_DEPTH = 32。Hello、Status、SubscribeEvents 带版本；不支持的版本返回 MW-IPC-001 和支持范围。 | 换行分帧也可行；长度前缀便于读取正文前判限。默认 TCP 无本地用户边界。 | Unix 使用 MIDWAY_HOME 内 0600 UDS 并验证对端；Windows 使用限当前用户的本地 Named Pipe。 |

**Consequences:** 测试按 GC-13 独立分配 home、配置和端点；协议错误不得触发 panic。 **Revisit when:** 远程控制或二进制帧进入范围时重新协商。
### ADR-FB-04 CLI 契约与文档

**Status: Accepted**　**Context:** 脚本需要可判断的错误语义。

| Decision | Alternatives considered | Platform impact |
|---|---|---|
| --json 固定 schema_version = "1"、ok、成功 data 或 error { code, category, message, hint, retryable }。MW-* 采用域和三位序号，CORE/CFG/CLI/IPC 登记于 docs/error-codes.md。 | 仅返回人读错误会破坏脚本。 | 三端退出码同义：0 成功，2 参数，10 领域/配置，20 IPC，1 内部。 |

**Consequences:** docs/commands/ 下 zh-CN 单一权威；英语待另立 ADR。FB-08 建 COMPOSE_COMPATIBILITY.md 分级骨架。 **Revisit when:** 增加语言、错误域或不兼容 schema 时复审。
### ADR-FB-05 三平台流水线

**Status: Accepted**　**Context:** macOS 本机不能证明另外两个平台的行为。

| Decision | Alternatives considered | Platform impact |
|---|---|---|
| ci.yml 执行 fmt-clippy 和三端 test，固定 nextest 0.9.143；release.yml 只响应 push.tags v*，构建三端二进制及 .sha256，上传对应 GitHub Release。 | 单平台交叉编译无法证明端点权限。 | ubuntu-latest、macos-latest、windows-latest 分别执行测试。 |

**Consequences:** release job 等待发布者创建对应 release，超时即失败，禁止隐式创建或覆盖异 SHA 产物。 **Revisit when:** runner、目标架构或发布目的地变化时复审。
## 全局工程约束

完整继承模板 GC-01..GC-13、ER-01..ER-14、G-01..G-11。每卡开工前逐项执行 ER-01..03，冻结范围、当前 HEAD、工作树和实际注册的测试目标。以下为本计划适用口径。

| 规则 | 约束落点 |
|---|---|
| GC-01、GC-02 | 核对仓库与来源，只有 core 定义错误与 envelope，midway-ipc 定义线格式。 |
| GC-03、GC-04、GC-05、GC-06 | 平台差异可见；错误、用户文档、兼容分级和测试索引同卡同步。 |
| GC-07、GC-08、GC-09 | 限同用户，校验资源归属，超时和取消释放句柄，按进程身份辨别陈旧端点。 |
| GC-10、GC-11、GC-12 | 有界事件流，生产路径返回 Result，只按核准文件精确暂存。 |

| GC-13 状态角色 | 本期允许读写与隔离 |
|---|---|
| 项目/Stack 状态 | 空集合，不创建数据库。 |
| 全局应用配置 | 测试仅允许独立 MIDWAY_HOME、MIDWAY_CONFIG_PATH、MIDWAY_SOCKET_PATH，进程退出恢复环境。 |
| 镜像与内容缓存 | 空集合，不探测宿主 registry 或容器 socket。 |
| VM 磁盘与运行时资产 | 空集合；MIDWAY_DISABLE_HOST_RUNTIME=1，不枚举或启动 VM。 |

.env.test.example 提交无密钥样例；.env.test 与 .env.live-test 同时加入两份 ignore。执行测试前从样例创建私有环境，按用例重定向 HOME/XDG/APPDATA，Windows 使用唯一 pipe 名。缺少隔离配置立即失败。
## 执行检查必备需求（强制）

| 规则 | 执行约定 |
|---|---|
| ER-01..03 | 核对仓库、分支、工作树、前置产物；发现偏差先登记修订。 |
| ER-04、ER-05 | A 按实际表面、B 按任务类型验收，按卡做 focused；OpenCode 与 Hermes 对相同内容各自只读审查，修改后重新获取双方结论。 |
| ER-06、ER-06a | 同卡逐文件验收文档、测试索引、命令语言与示例，记录依据。 |
| ER-07、ER-08 | DCO 与 PGP 签名，根版本经 workspace 继承；根清单、锁文件、二进制、tag、Release 对齐。 |
| ER-09、ER-10 | push 失败先核对远端；禁止强推。服务/CI 故障依模板有界重试，持续失败登记阻塞或 FIX。 |
| ER-11、ER-12 | 证据脱敏保存于本计划，唯一发布者串行推进。 |
| ER-13、ER-14 | 实施期 focused，收口按触发器全量；CI 与开发说明固定 cargo-nextest 0.9.143。 |

### 家族本地交付与发布边界

FB-01、09、02、03、33、18、21、34、10、35、28、22、29、19、30、23、31 各自完成 A/B、fmt、clippy、双审、精确暂存及签名/DCO 本地提交，记录完整 SHA；family.sh child 核验后 locally-accepted 即解锁下一卡。首推仅在 FB-04；首推前逆序 revert，已推送历史不可改写。FB-04 记录的 START_SHA 为首子卡的父提交。十七个 SHA 按实际本地记录输入，禁止缩写。
### 公共 ER-04 / ER-08 门

| 门 | 执行时点 | 证据 |
|---|---|---|
| A/B 与 ER-05 | 开工安全检查、变更面 focused、类型门；双审同一最终树通过 | 卡内另列特有判据，基础门及强制逐文件文档门单独记录 |
| ER-04 B 工作流表面门 | 每张修改 workflow 的卡对当前文件执行 `actionlint "$workflow"`，并执行 `python3 "$checkdir/workflow_common.py" "$workflow"` | 对每个现有 job 调用 steps()：禁止 if、continue-on-error 仅可缺省或 false、step ID 唯一。此公共门不计入 G-03。 |
| B 文档门 | 模板第 333 行：对变更文档检查链接、标题锚点及表格 | docs_check.py links / anchors / tables，属于公共门 |
| C①–③ | 版本守卫、按卡 bump、cargo build 刷新锁文件 | FB-02 引导首绿。此后各卡开工运行 version_surface_sync；独立发布卡 bump 前后各重跑一次 |
| C④–⑥ | fmt、clippy、隔离全量、release build、临时根安装与真实 CLI 冒烟 | 十七个家族子卡由 FB-04 聚合；FB-08、26、27 无产品 Release |
| C⑦–⑧ | 精确暂存、PGP 与 DCO；推送后检查远端 Git SHA、消息、完整树与 DCO | C⑧ 核实的发布树必须是执行 release.sh 时的工作树；该包须继承根版本 |
| C⑨ | release.sh C9 从当前 Cargo metadata 唯一包 midway 得到版本；校验外部 VERSION 后才访问远端 | 40/64 位真实 ref、原子 POST（失败即停）、pre/post peel、--verify-tag |
| D | release.sh D 检查正式版属性；按公共 D 表追踪 CI、上传及上传后三端独立验证 | headSha、event、ref、job ID、run ID、UTC、资产摘要、原生运行结果 |
| no-release | FB-27 实质文档推送后取得自己的 CI；最终内容树跑计划级全量，另作纯记账提交 | 仅纯记账提交自身 D 结果按模板 72 行在下次例行同步补记 |

全局版本门为 `source .env.test && cargo nextest run --no-tests fail -p midway --test version_surface_sync`。FB-02/04 在 bootstrap 上下文独立核对根版本恰为 0.1.0；后续 tag 树上检验根版本与 GITHUB_REF_NAME。全量采用 `cargo +nightly fmt --all --check`、`cargo clippy --all-targets --all-features -- -D warnings`、`source .env.test && cargo nextest run --all --no-fail-fast --retries 2`。FB-03 先创建 profile；FB-18 追加 test 矩阵，FB-34 在 macOS 复演实际命令。正式版隔离试装使用 cargo install --locked --path crates/midway-cli --root "$install_root"。
## 实施顺序

```mermaid
flowchart LR
  F01["FB-01"] --> F09["FB-09"] --> F02["FB-02"] --> F03["FB-03"] --> F33["FB-33"] --> F18["FB-18"] --> F21["FB-21"] --> F34["FB-34"] --> F10["FB-10"] --> F35["FB-35"] --> F28["FB-28"] --> F22["FB-22"] --> F29["FB-29"] --> F19["FB-19"] --> F30["FB-30"] --> F23["FB-23"] --> F31["FB-31"] --> F04["FB-04"] --> FIX01["FIX-01"] --> FIX02["FIX-02"] --> F05["FB-05"] --> F11["FB-11"] --> F06["FB-06"] --> F16["FB-16"] --> F24["FB-24"] --> F36["FB-36"] --> F12["FB-12"] --> F32["FB-32"] --> F17["FB-17"] --> F14["FB-14"] --> FIX03["FIX-03"] --> F07["FB-07"] --> F20["FB-20"] --> F13["FB-13"] --> FIX04["FIX-04"] --> F15["FB-15"] --> F25["FB-25"] --> F08["FB-08"] --> F26["FB-26"] --> F27["FB-27"]
```

### 依赖登记表

| ID | direction | 类型 | 对象 | Owner | 产物与可用性判据 | 证据 | 超时与失败策略 |
|---|---|---|---|---|---|---|---|
| DEP-FB-01 | incoming | 治理 | 模板 v1.0 | Eli Ma | 2026-12-10 06:14:41 UTC 批准 | plan-template.md 版本记录 | 版本不符停 FB-01 重审 |
| DEP-FB-02 | incoming | 外部服务 | 三端 runner、tag/Release 权限 | Claude Code / 唯一发布者 | FB-03、FB-33、FB-18、FB-21、FB-34、FB-10、FB-35、FB-28、FB-22、FB-29、FB-19、FB-30、FB-23、FB-31、FB-04 启动前逐次确认；仅同一身份、仓库、权限策略和可用 runner 的当次证据可继承，变化即重查。核对 runner 配额与可用性、repo 权限、tag 规则及 workflow contents:write | 记录 gh 身份、权限响应、维护者核对及 runner 状态，实际运行按 D 表复核 | 最多 5 次或 30 分钟，先到即停，登记 blocked 并交维护者 |
| DEP-FB-03 | incoming | reference-only，非阻塞参照 | 上述 rk8s 固定 SHA | MW-01 维护者 | 核对三处参照路径，无代码依赖 | plan-long.md:35-48 | 不可核实记录缺口，禁止改用浮动依赖 |
| DEP-FB-04 | outgoing | 非阻塞接口交接 | MW-02、MW-03、DC-01、UI-01、SB-01..03 | 唯一发布者及下游计划负责人 | M2 提供 workspace、错误、IPC、daemon、CLI、隔离样例与版本 | 已交付：`v0.1.19`（`f8e27f04...`）与 `FB-27` 终版树（`bb85e522...` `CI 49149258173` 8/8、本地全量 `98/98`），含 `README.md`、`docs/development/architecture.md`、`COMPOSE_COMPATIBILITY.md`、`AGENTS.md`、`CLAUDE.md` 与 `.env.test.example` | 已交付并留痕；下游计划尚未建立，保留待认领状态，不虚记接收，供后续计划直接认领 |

### 发布分组与并发窗口

| 组 | 顺序 | 承接 |
|---|---|---|
| Phase 0：REL-01，18 卡 | FB-01 → 09 → 02 → 03 → 33 → 18 → 21 → 34 → 10 → 35 → 28 → 22 → 29 → 19 → 30 → 23 → 31 → 04 | 前十七卡不推送；FB-04 首发 v0.1.0；因远端 checkout@v4 失败及 Windows 缺 shasum 经 FIX-01（v0.1.1）与 FIX-02（v0.1.2）前滚解除 |
| Phase 1：18 卡 + FIX-01..04 | FIX-01 → FIX-02 → FB-05 → 11 → 06 → 16 → 24 → 36 → 12 → 32 → 17 → 14 → FIX-03 → 07 → 20 → 13 → FIX-04 → 15 → 25 → 08 → 26 → 27 | FIX-01 发布 v0.1.1、FIX-02 发布 v0.1.2、FIX-03 发布 v0.1.13、FIX-04 发布 v0.1.17，十五张特性卡依次发布 v0.1.3..v0.1.12、v0.1.14..v0.1.16 与 v0.1.18..v0.1.19；FB-08、26、27 均 no-release |

进入 Phase 0 的 R7 双审门已 PASS（OpenCode & Hermes 均 0 P0/0 P1/0 P2，可启动 FB-01；36 卡保持 pending）。Phase 1 须 FIX-02（v0.1.2）全部 C/D 完成并依次解除 FIX-01 与 FB-04 阻塞后启动，出口为 v0.1.19、FB-27 及最终治理记账。唯一发布者 Claude Code，OpenCode 与 Hermes 独立只读双审。各卡治理写集含本计划与台账，首次切片合入及最终收口同步路线图。
### 文件所有权矩阵

| 物理文件 | 首位写入者 | 顺序接手者 | 行为边界 |
|---|---|---|---|
| .github/workflows/ci.yml | FB-03 创建 triggers 与 fmt-clippy | FB-33 样式 → FB-18 矩阵 → FB-21 安装 → FB-34 执行门 → FIX-01 检出升级 v6 → FB-15 idle-budget → FB-25 idle-summary | FB-03 本地交付后 FB-33 开工。后续只更新对应步骤或追加 job。 |
| .github/workflows/release.yml | FB-10 创建 release 上下文 | FB-35 矩阵 → FB-28 构建 → FB-22 打包 → FB-29 上传 → FB-19 只读作业 → FB-30 下载 → FB-23 解包 → FB-31 验后 → FIX-01 检出升级 v6 → FIX-02 Python 校验与完整性移植 | 不在 FB-10 的开工门要求下一卡的 job 已经存在。 |
| crates/midway-ipc/Cargo.toml、crates/midway-ipc/src/codec.rs | FB-24 | FB-36 接手 codec.rs；FB-12 消费 IPC crate | daemon/src/server.rs 由 FB-12 首写，FB-32 写 events.rs 并在 lib.rs 注册模块；FB-17 接手生命周期 |
| Cargo.toml、错误文档、测试索引与治理文档 | 各卡按实施写集 | 顺序由 DAG 确定 | 版本及锁文件的发布写集由唯一发布者持有。 |

模板 G-10（第 664 行）禁止并发 I–I 交叠，允许用顺序依赖边解决同路径交叠。以上按完整物理文件核算，40 卡的 780 个卡对均可由 DAG 比较，无并发窗口；job 名只用于说明负责的变更内容。G-04 单卡落点和生产文件按下表及各卡路径复算。
## 任务卡
#### 字段全局默认与例外

standard 指模板 implementation，三端默认，Unix/Windows 卡限定平台。无状态格式降级迁移；独立发布按 patch，immutable-release 只允许前滚发新版。REL-01 已定 0.1.0，FB-04 不 bump；零 EX-* 豁免。按模板 638–639 行，每条 AC-n 只登记一个独立通过/失败谓词；VER 按独立可执行门计数，一次脚本调用可为多条 AC 输出回执，相同命令不得重复计数。下表 AC/VER 只统计卡特有门，docs 和 audit 的 AC 与 VER 独立上限各为 20；FB-08、26、27 同时满足合计 ≤20。FB-08 与 FB-26 的 VER 栏计执行门数，门内输出的 VER-n 回执分别对应 AC-n。
#### 任务卡粒度审计表

| 任务 | type | axis | recovery | complete | self-contained | AC | VER | landing / prod-files | scope | platforms | deps | writeset | release | split-from | exception |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| FB-01 | implementation | Workspace 骨架与 Core 错误/Lint 基座 | revert | yes | yes | 7/8 | 7/8 | 4/5 | M | linux,macos,windows | DEP-FB-01 | no-overlap | family child of REL-01 | N/A | N/A |
| FB-09 | implementation | 错误目录、脱敏类型与 Tracing 基座 | revert | yes | yes | 6/8 | 6/8 | 3/5 | M | linux,macos,windows | FB-01 | 序列化于 FB-01 | family child of REL-01 | FB-01 | N/A |
| FB-02 | implementation | CLI 骨架与 JSON 信封基础设施 | revert | yes | yes | 7/8 | 7/8 | 4/6 | M | linux,macos,windows | FB-09 | 序列化于 FB-09 | family child of REL-01 | N/A | N/A |
| FB-03 | implementation | Nextest 配置与 CI 触发条件 | revert | yes | yes | 8/8 | 3/8 | 2/2 | M | linux,macos,windows | FB-02,DEP-FB-02 | 序列化于 FB-02 | family child of REL-01 | N/A | N/A |
| FB-33 | implementation | CI Format 与 Clippy 步骤 | revert | yes | yes | 4/8 | 1/8 | 2/2 | M | linux,macos,windows | FB-03,DEP-FB-02 | 序列化于 FB-03 | family child of REL-01 | FB-03 | N/A |
| FB-18 | implementation | CI 三端矩阵与 Bash 环境 | revert | yes | yes | 8/8 | 2/8 | 1/1 | M | linux,macos,windows | FB-33,DEP-FB-02 | 序列化于 FB-33 | family child of REL-01 | FB-03 | N/A |
| FB-21 | implementation | CI Nextest 安装与版本校验 | revert | yes | yes | 4/8 | 1/8 | 1/1 | M | linux,macos,windows | FB-18,DEP-FB-02 | 序列化于 FB-18 | family child of REL-01 | FB-18 | N/A |
| FB-34 | implementation | CI Nextest 执行与本地复演 | revert | yes | yes | 5/8 | 3/8 | 1/1 | M | linux,macos,windows | FB-21,DEP-FB-02 | 序列化于 FB-21 | family child of REL-01 | FB-21 | N/A |
| FB-10 | implementation | Release 标签触发与作业上下文 | revert | yes | yes | 6/8 | 1/8 | 1/1 | M | linux,macos,windows | FB-34,DEP-FB-02 | 序列化于 FB-34 | family child of REL-01 | FB-03 | N/A |
| FB-35 | implementation | Release 三端矩阵与目标环境 | revert | yes | yes | 5/8 | 1/8 | 1/1 | M | linux,macos,windows | FB-10,DEP-FB-02 | 序列化于 FB-10 | family child of REL-01 | FB-10 | N/A |
| FB-28 | implementation | Release Nextest 固定校验、Parity 与构建 | revert | yes | yes | 7/8 | 2/8 | 1/1 | M | linux,macos,windows | FB-35,DEP-FB-02 | 序列化于 FB-35 | family child of REL-01 | FB-10 | N/A |
| FB-22 | implementation | Release 精确路径打包、摘要与本地预演 | revert | yes | yes | 8/8 | 5/8 | 1/1 | M | linux,macos,windows | FB-28,DEP-FB-02 | 序列化于 FB-28 | family child of REL-01 | FB-10 | N/A |
| FB-29 | implementation | Release 等待发布、资产上传与十步顺序门 | revert | yes | yes | 6/8 | 2/8 | 1/1 | M | linux,macos,windows | FB-22,DEP-FB-02 | 序列化于 FB-22 | family child of REL-01 | FB-22 | N/A |
| FB-19 | implementation | verify-release 只读上下文与目标环境变量 | revert | yes | yes | 8/8 | 1/8 | 1/1 | M | linux,macos,windows | FB-29,DEP-FB-02 | 序列化于 FB-29 | family child of REL-01 | FB-10 | N/A |
| FB-30 | implementation | verify-release 三端矩阵、下载与严格摘要核验 | revert | yes | yes | 8/8 | 3/8 | 1/1 | M | linux,macos,windows | FB-19,DEP-FB-02 | 序列化于 FB-19 | family child of REL-01 | FB-19 | N/A |
| FB-23 | implementation | verify-release 归档成员核查、提取与原生架构检查 | revert | yes | yes | 7/8 | 3/8 | 1/1 | M | linux,macos,windows | FB-30,DEP-FB-02 | 序列化于 FB-30 | family child of REL-01 | FB-19 | N/A |
| FB-31 | implementation | verify-release 版本/帮助校验、七步顺序与原生复演 | revert | yes | yes | 6/8 | 4/8 | 1/1 | M | linux,macos,windows | FB-23,DEP-FB-02 | 序列化于 FB-23 | family child of REL-01 | FB-23 | N/A |
| FB-04 | release | v0.1.0 基线发布验证 | immutable-release | yes | yes | 4/12 | 4/12 | 0/0 | S | linux,macos,windows | FB-31,DEP-FB-02 | 序列化于 FB-31 | family release point of REL-01 | N/A | N/A |
| FIX-01 | implementation | 升级 actions/checkout@v6 与 semver 根版本测试（前滚修复 FB-04） | immutable-release | yes | yes | 6/8 | 5/8 | 2/2 | S | linux,macos,windows | FB-04 | 序列化于 FB-04 | independent | N/A | ER-10/ER-02 前滚修复 |
| FIX-02 | implementation | 移植 Release checksum 与 integrity 至 Python hashlib（前滚修复 FIX-01） | immutable-release | yes | yes | 5/8 | 4/8 | 1/1 | S | linux,macos,windows | FIX-01 | 序列化于 FIX-01 | independent | N/A | ER-10/ER-02 前滚修复 |
| FB-05 | implementation | 状态/配置 Schema 与核心加载逻辑 | immutable-release | yes | yes | 5/8 | 5/8 | 2/3 | M | linux,macos,windows | FIX-02 | 序列化于 FIX-02 | independent | N/A | N/A |
| FB-11 | implementation | 跨平台目录解析、安全权限与 TOML 解析 | immutable-release | yes | yes | 7/8 | 7/8 | 2/4 | M | linux,macos,windows | FB-05 | 序列化于 FB-05 | independent | FB-05 | N/A |
| FB-06 | implementation | Unix UDS 本地 IPC 传输层 | immutable-release | yes | yes | 8/8 | 8/8 | 2/5 | M | linux,macos | FB-11 | 序列化于 FB-11 | independent | N/A | N/A |
| FB-16 | implementation | Windows Named Pipe 传输与 DACL 校验 | immutable-release | yes | yes | 6/8 | 6/8 | 2/3 | M | windows | FB-06 | 序列化于 FB-06 | independent | FB-06 | N/A |
| FB-24 | implementation | IPC 信封编解码与边界 | immutable-release | yes | yes | 7/8 | 7/8 | 2/4 | M | linux,macos,windows | FB-16 | 序列化于 FB-16 | independent | FB-12 | N/A |
| FB-36 | implementation | IPC 畸形输入拒绝 | immutable-release | yes | yes | 5/8 | 5/8 | 1/1 | M | linux,macos,windows | FB-24 | 序列化于 FB-24 | independent | FB-24 | N/A |
| FB-12 | implementation | Daemon 请求分派与版本协商 | immutable-release | yes | yes | 6/8 | 6/8 | 2/3 | M | linux,macos,windows | FB-36 | 序列化于 FB-36 | independent | FB-06 | N/A |
| FB-32 | implementation | Daemon 事件广播与滞后通知 | immutable-release | yes | yes | 5/8 | 5/8 | 2/2 | M | linux,macos,windows | FB-12 | 序列化于 FB-12 | independent | FB-12 | N/A |
| FB-17 | implementation | Daemon PID/Socket 生命周期与陈旧恢复 | immutable-release | yes | yes | 6/8 | 6/8 | 2/3 | M | linux,macos,windows | FB-32 | 序列化于 FB-32 | independent | FB-12 | N/A |
| FB-14 | implementation | midway daemon serve 子命令与接线 | immutable-release | yes | yes | 5/8 | 5/8 | 2/4 | M | linux,macos,windows | FB-17 | 序列化于 FB-17 | independent | FB-07 | N/A |
| FIX-03 | implementation | 修复 Windows ConPTY 下 cli_daemon_serve 控制台检测（前滚修复 FB-14） | immutable-release | yes | yes | 4/8 | 4/8 | 0/0 | S | linux,macos,windows | FB-14 | 序列化于 FB-14 | independent | N/A | ER-10/ER-02 前滚修复 |
| FB-07 | implementation | midway daemon status 主路径 | immutable-release | yes | yes | 6/8 | 6/8 | 1/3 | M | linux,macos,windows | FIX-03 | 序列化于 FIX-03 | independent | N/A | N/A |
| FB-20 | implementation | CLI 统一错误格式化与退出码映射 | immutable-release | yes | yes | 8/8 | 8/8 | 2/3 | M | linux,macos,windows | FB-07 | 序列化于 FB-07 | independent | FB-07 | N/A |
| FB-13 | implementation | midway daemon events 事件流入口 | immutable-release | yes | yes | 6/8 | 6/8 | 1/3 | M | linux,macos,windows | FB-20 | 序列化于 FB-20 | independent | FB-07 | N/A |
| FIX-04 | implementation | 修复 Windows NamedPipeStream 客户端断开连接 EOF 映射（前滚修复 FB-13） | immutable-release | yes | yes | 4/8 | 4/8 | 1/1 | S | linux,macos,windows | FB-13 | 序列化于 FB-13 | independent | N/A | ER-10/ER-02 前滚修复 |
| FB-15 | implementation | 三端 60s 空闲 CPU/RSS 基准门 | immutable-release | yes | yes | 6/8 | 6/8 | 1/1 | M | linux,macos,windows | FIX-04 | 序列化于 FIX-04 | independent | FB-13 | N/A |
| FB-25 | implementation | 三端 Daemon 启动延迟基准与汇总门 | immutable-release | yes | yes | 4/8 | 4/8 | 1/1 | M | linux,macos,windows | FB-15 | 序列化于 FB-15 | independent | FB-15 | N/A |
| FB-08 | docs | 用户与架构文档交付 | revert | yes | yes | 12/20 | 4/20 | 0/0 | S | agnostic | FB-25 | 序列化于 FB-25 | no-release | N/A | N/A |
| FB-26 | docs | Agent 治理文档交付 | revert | yes | yes | 18/20 | 2/20 | 0/0 | S | agnostic | FB-08 | 序列化于 FB-08 | no-release | FB-08 | N/A |
| FB-27 | audit | 生产 Rust 静态安全审计门 | revert | yes | yes | 9/20 | 9/20 | 0/0 | S | agnostic | FB-26 | 序列化于 FB-26 | no-release | FB-08 | N/A |

#### Verification 判定口径

将下列命名脚本提取到私有临时 checkdir。Bash、Python 3.11+、PyYAML、jq、actionlint 与 nextest 0.9.143 为先决。每个新 exact 用例必须实际命中一例。REPO 指向 Midway 根，BASE 为固定完整提交；START_SHA 和十七个 SHA 取自已核验本地提交。docs_check 的工作目录为产品 workspace，PATH 首位是临时根安装的本树 CLI，真实运行时禁用。支持反引号和波浪线围栏；仅实际标题构成片段。两份治理文档都须分别列出 trailer 查询与对四空格缩进输出的断言。

**FB-03 的 .config/nextest.toml**。nextest 0.9.143 的 show-config 需要子命令。执行卡内 test-groups 命令，预期输出 group: mw-ci 以及 override for ci profile，并显示至少一个匹配用例。单纯读取 TOML 不构成生效证据。

```toml
[test-groups.mw-ci]
max-threads = 1
[profile.ci]
retries = 2
[[profile.ci.overrides]]
filter = 'all()'
test-group = 'mw-ci'
```

FB-28 的 release job 使用 taiki-e/install-action@v2 安装固定 tool，执行 nextest.sh 验证实际版本。FB-30 的 verify-release 需从发布端重新下载两份文件，runner 的工作目录必须全新，GH_TOKEN 仅有 contents:read。评审 FB-22/31 前，在仓库根执行 `cargo build --locked --release -p midway --target aarch64-apple-darwin`，供 dry/native 使用。FB-34 本机复演时，从样例加载 .env.test，依次执行 nextest.sh 与 CI 中的 run_tests 命令。以下 rel_guard.py 中 expected 映射是各 run 步骤的具体命令。构建侧与验证侧设置相同的 ARCHIVE、TARGET 和 GITHUB_REF_NAME；核查 archive 包装仅含预期原生二进制并保留 Unix 执行位。归档及摘要必须是当前 tag 的资产。校验失败立即停止，禁止使用上传前的本地产物代替。
**baseline.sh**

```bash
set -euo pipefail
TREE="$(cd "$REPO" && libra --no-pager ls-tree -r --name-only "$BASE")" || exit $?
required=(.gitignore .libraignore LICENSE README.md docs/development/plan/{plan-template,plan-status,plan-long}.md)
for f in "${required[@]}"; do grep -Fxq -- "$f" <<<"$TREE"; done
test "$(wc -l <<<"$TREE")" -eq 7
rc=0; grep -Fxq -- "$2" <<<"$TREE" || rc=$?
case "$1:$rc" in present:0|absent:1) ;; *) exit 1;; esac
```

**family.sh**

```bash
set -eu
check_commit() {
  local LOCAL_SHA="$1" raw trailers
  [[ "$LOCAL_SHA" =~ ^[0-9a-f]{64}$ ]] || return 1
  raw=$(libra --no-pager log -1 --no-walk --pretty=raw "$LOCAL_SHA") || return 1
  sed '/^$/,$d' <<<"$raw" | rg -q '^gpgsig(-sha256)? ' || return 1
  trailers=$(libra --no-pager log -1 --no-walk --only-trailers --trailer Signed-off-by "$LOCAL_SHA") || return 1
  rg -q '^    Signed-off-by: .+ <[^<>]+>$' <<<"$trailers" || return 1
}
case "$1" in
  child) LOCAL_SHA="$(libra rev-parse HEAD)"; check_commit "$LOCAL_SHA"; printf '%s\n' "$LOCAL_SHA";;
  signatures|chain)
    shas=("$SHA31" "$SHA23" "$SHA30" "$SHA19" "$SHA29" "$SHA22" "$SHA28" "$SHA35" "$SHA10" "$SHA34" "$SHA21" "$SHA18" "$SHA33" "$SHA03" "$SHA02" "$SHA09" "$SHA01")
    if [[ $1 == signatures ]]; then
      for sha in "${shas[@]}"; do check_commit "$sha"; done
    else
      chain=$(libra --no-pager log --format='%H %P' -n 17)
      shas+=("$START_SHA")
      for sha in "${shas[@]}"; do [[ "$sha" =~ ^[0-9a-f]{64}$ ]]; done
      expected=$(for ((i=0;i<17;i++)); do printf '%s %s\n' "${shas[i]}" "${shas[i+1]}"; done)
      test "$chain" = "$expected"
    fi;;
  *) exit 2;;
esac
```

**nextest_retry.sh**

```bash
set -eu
ABS_CONFIG_FILE=$(python3 -c 'import pathlib,sys;print(pathlib.Path(sys.argv[1]).resolve(strict=True))' "${CONFIG_FILE:-.config/nextest.toml}")
config_rc=0
python3 - "$ABS_CONFIG_FILE" <<'PY' || config_rc=$?
import sys, tomllib
with open(sys.argv[1], 'rb') as f:
    retries = tomllib.load(f)['profile']['ci'].get('retries')
if type(retries) is not int or retries != 2:
    sys.exit('expected profile.ci.retries = 2')
PY
work=$(mktemp -d /tmp/midway-retry.XXXXXXXX)
trap 'rm -rf -- "$work"' EXIT
cd "$work"
mkdir tests
cat >Cargo.toml <<'TOML'
[workspace]
[package]
name = "midway-retry-probe"
version = "0.0.0"
edition = "2024"
TOML
cat >tests/retry.rs <<'RS'
#[test]
fn succeeds_on_third_attempt() {
    let path = std::env::var("ATTEMPT_FILE").unwrap();
    let previous: u32 = match std::fs::read_to_string(&path) {
        Ok(text) => text.trim().parse().unwrap(),
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => 0,
        Err(err) => panic!("{err}"),
    };
    let count = previous + 1;
    std::fs::write(path, count.to_string()).unwrap();
    assert_eq!(count, 3);
}
RS
export ATTEMPT_FILE="$work/attempts" CARGO_TARGET_DIR="$work/target"
live_rc=0
cargo nextest run --profile ci --config-file "$ABS_CONFIG_FILE" || live_rc=$?
attempts=$(cat "$ATTEMPT_FILE" 2>/dev/null || echo 0)
printf 'config_rc=%s live_rc=%s attempts=%s\n' "$config_rc" "$live_rc" "$attempts"
test "$config_rc" -eq 0 && test "$live_rc" -eq 0 && test "$attempts" = 3
```

**nextest.sh**

```bash
set -euo pipefail
NEXTEST_VER_OUT="$(cargo nextest --version)" || exit $?
NEXTEST_REL="$(awk '$1=="release:" {if (NF!=2) exit 2; print $2}' <<<"$NEXTEST_VER_OUT")"
test "$(wc -l <<<"$NEXTEST_REL")" -eq 1
test "$NEXTEST_REL" = 0.9.143
```

**release.sh**

```bash
set -euo pipefail
stop() { printf 'STOP: %s\n' "$*" >&2; exit 1; }
: "${REMOTE_SHA:?}" "${GH_REPO:?}"
CARGO_VERSION="$(cargo metadata --no-deps --format-version 1 | jq -er '[.packages[] | select(.name=="midway") | .version] | select(length==1) | .[0]')" || stop "cannot resolve unique midway package"
semver='^[0-9]+\.[0-9]+\.[0-9]+$'
[[ "$CARGO_VERSION" =~ $semver ]] || stop "invalid Cargo version"
if [[ ${VERSION+x} ]]; then
  [[ "$VERSION" =~ $semver ]] || stop "invalid VERSION"
  [[ "$VERSION" == "$CARGO_VERSION" ]] || stop "VERSION differs from Cargo"
else
  VERSION="$CARGO_VERSION"
fi
if (( $# > 2 )); then stop "usage: release.sh C9|D [version]"; fi
if (( $# == 2 )); then
  [[ "$2" =~ $semver && "$2" == "$CARGO_VERSION" ]] || stop "argument differs from Cargo"
fi
tag="v$VERSION"
check_sha() { [[ "$1" =~ ^([0-9a-f]{40}|[0-9a-f]{64})$ && ${#1} -eq ${#REMOTE_SHA} ]]; }
check_sha "$REMOTE_SHA"
peel_tag() {
  local obj kind sha depth=0
  obj=$(gh api "repos/$GH_REPO/git/ref/tags/$tag") || return 1
  [[ "$(jq -er '.ref' <<<"$obj")" == "refs/tags/$tag" ]] || return 1
  while :; do
    kind=$(jq -er '.object.type' <<<"$obj") || return 1
    sha=$(jq -er '.object.sha' <<<"$obj") || return 1
    check_sha "$sha" || return 1
    case "$kind" in commit) printf '%s\n' "$sha"; return 0;; tag) ((depth+=1)); ((depth<=16)) || return 1;; *) return 1;; esac
    obj=$(gh api "repos/$GH_REPO/git/tags/$sha") || return 1
  done
}
case "$1" in
  C9)
    [[ -s "${NOTES_FILE:-}" ]] && grep -Fq "midway version" "$NOTES_FILE" || stop "reviewed notes required"
    if ! response=$(gh api --include "repos/$GH_REPO/git/ref/tags/$tag"); then
      [[ "${response%%$'\n'*}" =~ ^HTTP/[^[:space:]]+[[:space:]]404([[:space:]]|$) ]] || exit 1
      gh api -X POST "repos/$GH_REPO/git/refs" -f ref="refs/tags/$tag" -f sha="$REMOTE_SHA" || exit 1
    fi
    PRE_TAG_COMMIT="$(peel_tag)"; test "$PRE_TAG_COMMIT" = "$REMOTE_SHA"
    gh release create "$tag" -R "$GH_REPO" --verify-tag --title "$tag" --notes-file "$NOTES_FILE"
    POST_TAG_COMMIT="$(peel_tag)"; test "$POST_TAG_COMMIT" = "$REMOTE_SHA";;
  D)
    RELEASE_JSON="$(gh release view "v${VERSION}" -R "$GH_REPO" --json tagName,isDraft,isPrerelease,body)" || exit 1
    test -n "$RELEASE_JSON"
    jq -e '.body | contains("midway version")' <<<"$RELEASE_JSON" >/dev/null
    jq -e --arg tag "$tag" 'type=="object" and .tagName==$tag and .isDraft==false and .isPrerelease==false' <<<"$RELEASE_JSON" >/dev/null;;
  *) exit 2;;
esac
```

**workflow_common.py**

```python
import sys,yaml
from pathlib import Path
oses=['ubuntu-latest','macos-latest','windows-latest']
targets=['x86_64-unknown-linux-gnu','aarch64-apple-darwin','x86_64-pc-windows-msvc']
matrix='${{ matrix.os }}'
def load(name):
    return yaml.load(Path('.github/workflows/'+name+'.yml').read_text(),Loader=yaml.BaseLoader)
def steps(job):
    assert 'if' not in job and job.get('continue-on-error','false')=='false'
    ss=job['steps']
    assert all('if' not in s and s.get('continue-on-error','false')=='false' for s in ss)
    ret={s['id']:s for s in ss};assert len(ret)==len(ss)
    return ret
def order(ss,ids):
    assert [k for k in ss if k in ids]==ids
def bash(job):
    assert job["defaults"]["run"]["shell"]=="bash"
    for step in steps(job).values():
        if 'run' in step: assert step.get('shell',job.get('defaults',{}).get('run',{}).get('shell'))=='bash'
if __name__=='__main__':
    workflow=yaml.load(Path(sys.argv[1]).read_text(),Loader=yaml.BaseLoader)
    for job in workflow['jobs'].values():steps(job)
```

**ci_guard.py**

```python
from workflow_common import *
w=load('ci'); jobs=w['jobs']; f=jobs['fmt-clippy']; fs=steps(f)
mode=sys.argv[1]; assert mode in ['events','style','matrix','shell','version','tests']
if mode not in ('events','style'): t=jobs['test']; ts=steps(t)
if mode=='events': assert set(w['on'])=={'push','pull_request'} and w['on']['push']=={'branches':['main']} and w['on']['pull_request'] =={'branches':['main']}
if mode=='events':
    assert f['runs-on']=='ubuntu-latest'
    assert 'checkout' in fs and fs['checkout'].get('uses','').startswith('actions/checkout@')
if mode=='style':
    assert f['permissions']=={'contents':'read'}
    assert f['runs-on']=='ubuntu-latest'
    assert list(fs)==['checkout','toolchain','fmt','clippy']
    assert fs['fmt']['run']=='cargo +nightly fmt --all --check'
    assert fs['clippy']['run']=='cargo clippy --all-targets --all-features -- -D warnings'
if mode=='matrix':
    assert t['runs-on']==matrix and t['strategy']['fail-fast']=='false'
    rows=t['strategy']['matrix']['os'];assert len(rows)==3 and set(rows)==set(oses)
if mode=='shell':bash(t)
if mode=='version':
    assert t['permissions']=={'contents':'read'}
    assert ts['install_nextest']['uses']=='taiki-e/install-action@v2'
    assert ts['install_nextest']['with']['tool']=='cargo-nextest@0.9.143'
    assert ts['verify_nextest']['run'].strip()==Path(__file__).with_name('nextest.sh').read_text().strip()
if mode=='tests':
    assert list(ts)==['checkout','toolchain','install_nextest','verify_nextest','run_tests']
    assert ts['checkout'].get('uses','').startswith('actions/checkout@')
    assert ts['toolchain'].get('uses','').startswith('dtolnay/rust-toolchain@')
    assert t['permissions']=={'contents':'read'}
    assert ts['run_tests']['run'].strip().splitlines()==['cp .env.test.example .env.test','source .env.test && cargo nextest run --workspace --profile ci --no-tests fail --no-fail-fast --retries 2']

receipts={
    'events': (3, [4, 5, 6, 7, 8]),
    'style': (33, [1, 2, 3, 4]),
    'matrix': (18, [1, 2, 3, 4, 5, 6]),
    'shell': (18, [7, 8]),
    'version': (21, [1, 2, 3, 4]),
    'tests': (34, [1, 2, 3]),
}
card,criteria=receipts[mode]
for criterion in criteria:print(f'FB-{card:02} AC-{criterion} PASS')
```

**rel_guard.py**

```python
from workflow_common import *
w=load('release'); assert 'release' in w['jobs'] and set(w['jobs'])<={'release','verify-release'}
j=w['jobs']['release']; ss=steps(j); mode=sys.argv[1]
assert mode in ['package_meta','verify_matrix','matrix','build','dry','native','events','order','linux','macos','windows','assets','pin','verify','needs','download','integrity','inspect_archive','extract','arch','version','help']
if mode!='package_meta':assert j['runs-on']==matrix
if mode in ('pin','order','verify'):
    assert ss['install_nextest']['uses']=='taiki-e/install-action@v2' and ss['install_nextest']['with']['tool']=='cargo-nextest@0.9.143'
    assert ss['verify_nextest']['run'].strip()==Path(__file__).with_name('nextest.sh').read_text().strip()
package='set -euo pipefail\nexport COPYFILE_DISABLE=1\ncase "$TARGET" in\n x86_64-unknown-linux-gnu) tar -czf "$ARCHIVE" -C target/x86_64-unknown-linux-gnu/release midway ;;\n aarch64-apple-darwin) tar -czf "$ARCHIVE" -C target/aarch64-apple-darwin/release midway ;;\n x86_64-pc-windows-msvc) dest="$PWD/$ARCHIVE"; cd target/x86_64-pc-windows-msvc/release; test -f midway.exe; 7z a "$dest" midway.exe ;;\n *) exit 1 ;;\nesac'
if mode!='package_meta':
    assert j['permissions']=={'contents':'write'} and j['strategy']['fail-fast']=='false'
    bash(j)
if mode=='matrix':
    assert j['env']['TARGET']=='${{ matrix.target }}'
    rows=j['strategy']['matrix']['include']; assert len(rows)==3
    assert {(r['os'],r['target'],r['ext']) for r in rows}==set(zip(oses,targets,['tar.gz','tar.gz','zip']))
if mode=='build':
    assert j['env']['TARGET']=='${{ matrix.target }}'
    order(ss,['install_nextest','verify_nextest','parity','build'])
    assert ss['build']['run']=='cargo build --locked --release -p midway --target "$TARGET"'
    assert ss['parity']['run'].splitlines()==['cp .env.test.example .env.test','source .env.test && cargo nextest run --no-tests fail -p midway --test version_surface_sync']
if mode in ('dry','native'):
    import os, subprocess, tempfile
    binary=Path('target/aarch64-apple-darwin/release/midway').resolve()
    assert binary.is_file() and ss['package']['run'].strip()==package
    with tempfile.TemporaryDirectory() as tmp:
        import shutil,tarfile
        bindir=Path(tmp)/'target/aarch64-apple-darwin/release';bindir.mkdir(parents=True)
        env=dict(os.environ,TARGET=targets[1],ARCHIVE='native.tar.gz')
        def run(command):return subprocess.run(['bash','-eo','pipefail','-c',command],cwd=tmp,env=env).returncode
        shutil.copy2(binary,bindir/'midway-old');assert run(package)!=0
        (bindir/'midway-old').rename(bindir/'midway');assert run(package)==0
        with tarfile.open(Path(tmp)/'native.tar.gz') as a:assert a.getnames()==['midway']
        if mode=='native':
            vsteps=steps(w['jobs']['verify-release'])
            for key in ['inspect_archive','extract','verify_arch','verify_version','verify_help']:assert run(vsteps[key]['run'])==0
            for extra in ('extra.c','extra.txt'):
                with tarfile.open(Path(tmp)/'native.tar.gz','w:gz') as a:
                    for name in ('midway',extra):a.add(binary,arcname=name)
                assert run(vsteps['inspect_archive']['run'])!=0
if mode=='events':assert w['on']=={'push':{'tags':['v*']}}
if mode=='order':
    order(ss,['install_nextest','verify_nextest','parity','build','package','checksum','wait_release','upload'])
    assert ss['parity']['run'].strip().splitlines()==['cp .env.test.example .env.test','source .env.test && cargo nextest run --no-tests fail -p midway --test version_surface_sync']
    assert ss['build']['run'].strip()=='cargo build --locked --release -p midway --target "$TARGET"'
if mode in ['linux','macos','windows']:
    i=['linux','macos','windows'].index(mode); rows=j['strategy']['matrix']['include']; assert len(rows)==3
    row,=[r for r in rows if r['os']==oses[i]]
    assert row=={'os':oses[i],'target':targets[i],'ext':'zip' if i==2 else 'tar.gz'}
    assert j['env']['TARGET']=='${{ matrix.target }}'
    assert ss['package']['run'].strip()==package
    assert 'target/' in ss['package']['run'] and 'midway' in ss['package']['run'] and '"$ARCHIVE"' in ss['package']['run']
    if i==2:bash(j)
if mode=='assets':
    assert set(ss)==set('checkout toolchain install_nextest verify_nextest parity build package checksum wait_release upload'.split())
    assert ss['upload']['run'].strip()=='gh release upload "$GITHUB_REF_NAME" "$ARCHIVE" "$ARCHIVE.sha256" --repo "$GITHUB_REPOSITORY"'
    assert ss['wait_release']['run'].strip()=='for _ in {1..60}; do gh release view "$GITHUB_REF_NAME" --repo "$GITHUB_REPOSITORY" >/dev/null && exit 0; sleep 5; done; exit 1'
if mode in ('assets','package_meta'):
    assert j['env']['ARCHIVE']=='midway-${{ github.ref_name }}-${{ matrix.target }}.${{ matrix.ext }}'
    assert ss['checksum']['run'].strip()=="""PY=python3; python3 -c '' >/dev/null 2>&1 || PY=python\n"$PY" - <<'PYGEN'\nimport hashlib, os, pathlib\nname=os.environ['ARCHIVE']\nwith pathlib.Path(name).open('rb') as f: digest=hashlib.file_digest(f,'sha256').hexdigest()\npathlib.Path(name+'.sha256').write_bytes((digest+'  '+name+'\\n').encode('ascii'))\nPYGEN"""
if mode=='package_meta':
    prefix=set('checkout toolchain install_nextest verify_nextest parity build package checksum'.split())
    assert set(ss) in (prefix,prefix|{'wait_release','upload'})
if mode=='assets':
    for k,v in ss.items():
        if 'uses' in v:
            assert k in {'checkout','toolchain','install_nextest'}
            assert v['uses'].split('@')[0] in {'actions/checkout','dtolnay/rust-toolchain','taiki-e/install-action'}
        elif k not in {'wait_release','upload'}:
            import re
            assert not re.search(r'curl|wget|scp|rsync|aws |gcloud |gh |https?://',v['run'])
if mode in {'verify_matrix','verify','needs','download','integrity','inspect_archive','extract','arch','version','help'}:
    v=w['jobs']['verify-release']; assert v['permissions']=={'contents':'read'} and v['env']['GH_TOKEN']=='${{ github.token }}' and v['strategy']['fail-fast']=='false'; vs=steps(v);bash(v)
    assert v['needs'] in ('release',['release']) and v['runs-on']==matrix
    if mode not in ('needs',):
        rows=v['strategy']['matrix']['include']
        assert len(rows)==3 and {(r['os'],r['target'],r['ext']) for r in rows}==set(zip(oses,targets,['tar.gz','tar.gz','zip']))
        assert v['env']['ARCHIVE']=='midway-${{ github.ref_name }}-${{ matrix.target }}.${{ matrix.ext }}'
    if mode!='needs':assert v['env']['TARGET']=='${{ matrix.target }}'
    expected={
      'download':'gh release download "$GITHUB_REF_NAME" -R "$GITHUB_REPOSITORY" -p "$ARCHIVE" -p "$ARCHIVE.sha256"',
      'integrity':"""PY=python3; python3 -c '' >/dev/null 2>&1 || PY=python\n"$PY" - <<'PYHASH'\nimport hashlib, os, pathlib, re\nname=os.environ['ARCHIVE']\nassert re.fullmatch(r'[A-Za-z0-9][A-Za-z0-9._-]*', name) and '..' not in name\np=pathlib.Path(name)\nrecord=pathlib.Path(name+'.sha256').read_bytes()\nwith p.open('rb') as f: digest=hashlib.file_digest(f,'sha256').hexdigest()\nassert record==(digest+'  '+name+'\\n').encode('ascii')\nPYHASH""",
      'inspect_archive':'set -euo pipefail\ncase "$TARGET" in\n *windows*) \n # shellcheck disable=SC2016\n pwsh -NoProfile -Command \'$ErrorActionPreference="Stop"; $z=[IO.Compression.ZipFile]::OpenRead($env:ARCHIVE); try { $e=$z.Entries; if ($e.Count -ne 1 -or $e[0].FullName -cne "midway.exe" -or -not $e[0].Name -or ($e[0].ExternalAttributes -band 16) -or (($e[0].ExternalAttributes -shr 16 -band 61440) -notin 0,32768)) {exit 1} } finally {$z.Dispose()}\' ;;\n *) listing=$(tar -tvzf "$ARCHIVE"); [[ "$listing" == -* && "$listing" != *$\'\\n\'* ]]; test "$(tar -tzf "$ARCHIVE")" = midway\n python3 - "$ARCHIVE" <<\'PYTAR\'\nimport sys,tarfile\nwith tarfile.open(sys.argv[1],\'r:gz\') as archive:\n    entry,=archive.getmembers()\n    assert entry.name==\'midway\' and entry.isfile()\nPYTAR\n ;;\nesac',
      'extract':'mkdir verified && case "$TARGET" in *windows*) 7z e "$ARCHIVE" -overified -y ;; *) tar -xzf "$ARCHIVE" -C verified && test -x verified/midway ;; esac',
      'verify_arch':'''case "$TARGET" in
  *linux*) file verified/midway | grep -E 'ELF 64-bit.*x86-64' ;;
  *apple*) test "$(lipo -archs verified/midway)" = arm64 ;;
  *windows*) file verified/midway.exe | grep -E 'PE32[+].*x86-64' ;;
esac''',
      'verify_version':'bin=verified/midway; [[ "$TARGET" != *windows* ]] || bin+=.exe; got=$("$bin" --version) && test "$got" = "midway ${GITHUB_REF_NAME#v}"',
      'verify_help':'bin=verified/midway; [[ "$TARGET" != *windows* ]] || bin+=.exe; "$bin" --help'}
    if mode=='verify':
        assert list(vs)==list(expected)
        for key,cmd in expected.items(): assert vs[key]['run'].strip()==cmd
    elif mode in ('arch','version','help'):assert vs['verify_'+mode]['run'].strip()==expected['verify_'+mode]
    elif mode in expected:assert vs[mode]['run'].strip()==expected[mode]

receipts={
    'events': (10, [1, 2, 3, 4, 5, 6]),
    'matrix': (35, [1, 2, 3, 4, 5]),
    'pin': (28, [1, 2, 3]),
    'build': (28, [4, 5, 6, 7]),
    'linux': (22, [2]),
    'macos': (22, [3]),
    'windows': (22, [4, 5]),
    'package_meta': (22, [1, 6]),
    'dry': (22, [7, 8]),
    'assets': (29, [1, 2, 3, 4, 5]),
    'order': (29, [6]),
    'needs': (19, [1, 2, 3, 4, 5, 6, 7, 8]),
    'verify_matrix': (30, [1, 2, 3, 4, 5, 6]),
    'download': (30, [7]),
    'integrity': (30, [8]),
    'inspect_archive': (23, [1, 2]),
    'extract': (23, [3, 4]),
    'arch': (23, [5, 6, 7]),
    'version': (31, [1]),
    'help': (31, [2]),
    'verify': (31, [3]),
    'native': (31, [4, 5, 6]),
}
card,criteria=receipts[mode]
for criterion in criteria:print(f'FB-{card:02} AC-{criterion} PASS')
```

**panic_guard.py**

```python
import re, sys
from pathlib import Path
# 例外按源文件、精确生产表达式及紧邻注释登记；本期生产清单为空。
def violations(src, name, allow=frozenset(),rule=None):
    chars=list(src); i=0; comments={}
    def hide(a,b):
        for j in range(a,b):
            if chars[j]!='\n': chars[j]=' '
    while i<len(src):
        a=i
        if src.startswith('//',i):
            i=src.find('\n',i); i=len(src) if i<0 else i
            if not src[src.rfind('\n',0,a)+1:a].strip():
                comments[src.count('\n',0,a)+1]=src[a:i].strip()
        elif src.startswith('/*',i):
            level=1;i+=2
            while level and i<len(src):
                if src.startswith('/*',i):level+=1;i+=2
                elif src.startswith('*/',i):level-=1;i+=2
                else:i+=1
            if level: raise ValueError("unterminated comment")
        elif (m:=re.match(r'(?:br|cr|r)(#*)"',src[i:])):
            end='"'+m[1]; i=src.find(end,i+m.end())
            if i<0:raise ValueError("unterminated raw literal")
            i+=len(end)
        elif (m:=re.match(r'(?:b|c)?"',src[i:])):
            i+=m.end()
            while i<len(src) and src[i]!='"':i+=2 if src[i]=='\\' else 1
            if i>=len(src):raise ValueError("unterminated string")
            i+=1
        elif (m:=re.match(r"(?:b)?'(?:\\(?:u\{[\da-fA-F_]+\}|x[\da-fA-F]{2}|.)|[^'\\\n])'",src[i:])):i+=m.end()
        else:i+=1;continue
        hide(a,i)
    code=''.join(chars)
    # Keep token offsets in the original file. Arrow tokens are not generic closers.
    tokens=list(re.finditer(r"->|=>|::|[A-Za-z_]\w*|'\w+|[^\s]",code))
    words=[m.group() for m in tokens]
    pairs={};stack=[]
    for i,w in enumerate(words):
        if w in ('(','[','{'):stack.append(i)
        elif w in (')',']','}'):
            left=stack.pop()
            if words[left]!={')':'(',']':'[','}':'{'}[w]:raise ValueError('bad delimiter')
            pairs[left]=i
    if stack:raise ValueError('unclosed delimiter')
    def item_end(j):
        while words[j]=='#' and words[j+1]=='[':j=pairs[j+1]+1
        if words[j]=='pub':
            j+=1
            if words[j]=='(':j=pairs[j]+1
        while words[j] in ('unsafe','default','async','const','extern'):
            if words[j]=='const' and words[j+1] not in ('unsafe','extern','async','fn'):break
            if words[j]=='extern' and words[j+1]=='{':break
            j+=1
        kind=words[j];j+=1;angles=0
        while j<len(words):
            w=words[j]
            if w=='<' :angles+=1
            elif w=='>':angles=max(0,angles-1)
            elif w==';' and not angles:return j
            elif w in ('(','[','{'):
                j=pairs[j]
                if w=='{' and not angles and kind not in ('static','type','const','use'):return j
            j+=1
        raise ValueError('missing item end')
    containers=[];i=0
    while i<len(words):
        w=words[i]
        if w=='{':containers.append(pairs[i])
        if containers and i==containers[-1]:containers.pop()
        if w=='#':
            inner=words[i+1:i+2]==['!'];j=i+1+int(inner)
            if words[j:j+6]==['[','cfg','(','test',')',']']:
                if inner:
                    end=containers[-1] if containers else len(words)
                    hide(tokens[i].start(),tokens[end].start() if end<len(words) else len(code));i=end;continue
                end=item_end(j+6);hide(tokens[i].start(),tokens[end].end());i=end+1;continue
        i+=1
    code=''.join(chars);bad=[]
    for m in re.finditer(r'(?:\.\s*(?:unwrap|expect)\s*\(|\b(?:panic|todo|unimplemented|unreachable)\s*!\s*[({\[])',code,re.S):
        if rule and rule!=re.search(r'[a-z]+',m.group())[0]:continue
        pos=m.start();line=code.count('\n',0,pos)+1;end=code.find(';',m.end())
        expr=src[pos:end+1].strip() if end!=-1 else ''
        note=comments.get(line-1,'')
        if not (note.startswith('// INVARIANT: ') and (name,line,expr,note) in allow):bad.append(line)
    return bad
if __name__=='__main__':
    import argparse
    parser=argparse.ArgumentParser()
    parser.add_argument('root',type=Path)
    parser.add_argument('--rule',choices=['panic','todo','unimplemented','unreachable','unwrap','expect','cfg','literal','comment'])
    args=parser.parse_args();root=args.root
    if args.rule=='cfg':
        example='struct X<const N:usize>; #[cfg(test)] pub const extern "C" fn f()->X<{1+2}>{panic!()}'
        assert not violations(example,'case.rs')
        assert violations(example+' fn prod(){panic!()}', 'case.rs')
    elif args.rule in ('literal','comment'):
        sample = """const S:&str=r#"todo!()"#; let _=b"panic!()"; let _='!'; let _="unreachable!()";"""
        if args.rule=='comment':sample='// todo!()\n/* outer /* panic![] */ unreachable!() */' 
        assert not violations(sample,'case.rs')
        assert violations(sample+' fn prod(){unreachable!()}', 'case.rs')
    else:
        files=sorted(root.glob("*/src/**/*.rs") if root.name=="crates" else root.rglob("*.rs"));assert files
        for p in files:
            bad=violations(p.read_text(),str(p),rule=args.rule)
            if bad:sys.exit(f'{p}: {bad}')
```

**docs_check.py**

```python
import json,re,shlex,subprocess,sys,tomllib,unicodedata
from pathlib import Path
from urllib.parse import unquote,urlsplit
files=list(map(Path,'AGENTS.md CLAUDE.md COMPOSE_COMPATIBILITY.md README.md docs/development/architecture.md'.split()))
grades=set('supported partial unsupported intentionally-different'.split())
def tables(p):
    blocks=re.findall(r'(?m)(?:^\|.*\|[ \t]*(?:\n|$))+',fenced(p.read_text())[0])
    return [[[v.strip().strip(chr(96)) for v in row.strip('|').split('|')] for row in block.strip().splitlines()] for block in blocks]
def data(p,head):
    t,=[t for t in tables(p) if t[0]==head];return t[2:]
def fenced(text):
    plain=[]; blocks=[]; mark=''; size=0
    indent=0
    for line in text.splitlines():
        line=re.sub(r'^(?: {0,3}> ?)+','',line)
        if not mark and (item:=re.match(r'^ *(?:[-+*]|\d+[.)]) +',line)):
            indent=item.end();line=line[indent:]
        elif indent and line.startswith(' '*indent):line=line[indent:]
        elif line.strip():indent=0
        if mark:
            if re.fullmatch(r' {0,3}'+re.escape(mark)+'{'+str(size)+r',}[ \t]*',line):
                blocks.append((lang,body));mark=''
            else:body.append(line)
        else:
            m=re.match(r'^ {0,3}(\x60{3,}|~{3,})(.*)$',line)
            if m:
                mark=m[1][0];size=len(m[1]);lang=m[2].strip();body=[]
            else:plain.append(line)
    if mark:raise ValueError("unclosed fence")
    return '\n'.join(plain),blocks
def headings(p):
    text,_=fenced(p.read_text())
    seen=set()
    for title in re.findall(r'(?m)^#{1,6}[ \t]+(.+?) *$',text)+re.findall(r'(?m)^([^\n]+)\n(?:=+|-+) *$',text):
        slug=''.join(c for c in title.strip().lower() if c in '-_ ' or unicodedata.category(c)[0] in 'LMN').replace(' ','-')
        v=slug;i=0
        while v in seen:i+=1;v=f'{slug}-{i}'
        seen.add(v)
    return seen
mode=sys.argv[1]
if mode=='compose':
    rows=data(files[2],['grade','linux','macos','windows'])
    assert {r[0] for r in rows}==grades
    for i,name in enumerate(('supported','partial','unsupported','intentionally-different'),1):
        assert sum(r[0]==name for r in rows)==1
        print(f'FB-08 VER-{i} {name}')
    for i,name in enumerate(('linux','macos','windows'),1):
        assert all(r[i] in grades for r in rows)
        print(f'FB-08 VER-{i+4} {name}')
    assert all(len(r)==4 and set(r[1:])<=grades for r in rows)
elif mode=='agents':
    selected=files[:2] if len(sys.argv)==2 else [Path(sys.argv[3])]
    assert len(sys.argv)==2 or (sys.argv[2]=='--file' and selected[0] in files[:2])
    for p in selected:
        rows=set(map(tuple,data(p,['rule','command'])))
        for index,(rule,cmd) in enumerate([('ER-04','cargo +nightly fmt --all --check'),('ER-04','cargo clippy --all-targets --all-features -- -D warnings'),('ER-07','libra --no-pager log -1 --no-walk --pretty=raw "$LOCAL_SHA"'),('ER-07','^gpgsig(-sha256)? '),('ER-07','libra --no-pager log -1 --no-walk --only-trailers --trailer Signed-off-by "$LOCAL_SHA"'),('ER-07','^    Signed-off-by: .+ '+chr(60)+'[^'+chr(60)+chr(62)+']+'+chr(62)+'$'),('ER-13','source .env.test'),('ER-14','source .env.test && cargo nextest run --all --no-fail-fast --retries 2'),('GC-12','libra add 逐文件精确路径')],1):
            print(f"FB-26 VER-{index+(9 if p==files[1] else 0)} {p} {rule}",flush=True)
            assert (rule,cmd.rstrip()) in {(r,v.rstrip()) for r,v in rows}
elif mode=='arch':
    root=tomllib.loads(Path('Cargo.toml').read_text()); members=root['workspace']['members']
    pkgs=[tomllib.loads((Path(d)/'Cargo.toml').read_text()) for d in members]
    names={p['package']['name'] for p in pkgs};order=['midway','midway-daemon','midway-ipc','midway-core'];assert names==set(order)
    edges=set()
    for p in pkgs:
        sections=[p,*p.get('target',{}).values()]
        for alias,d in ((a,d) for section in sections for kind in ('dependencies','dev-dependencies','build-dependencies') for a,d in section.get(kind,{}).items()):
            if isinstance(d,dict) and d.get('workspace'):d=root['workspace']['dependencies'][alias]
            dep=d.get('package',alias) if isinstance(d,dict) else alias
            if dep in names:edges.add((p['package']['name'],dep))
    assert edges==set(map(tuple,data(files[4],['consumer','depends-on'])))
    assert set(zip(order,order[1:]))<=edges and all(order.index(a)<order.index(b) for a,b in edges)
    print('FB-08 VER-8 graph')
elif mode=='examples':
    for lang,lines in fenced(files[3].read_text())[1]:
        for line in lines:
            assert not re.match(r'^\s*#\s*example[- ]only\b',line,re.I)
            if lang in ('sh','bash','shell') and line.strip() and not line.lstrip().startswith('#'):
                args=shlex.split(line);assert args[0]=='midway'
                subprocess.run(args,timeout=15,check=True)
    print('FB-08 AC-11 commands\nFB-08 AC-12 directives')
elif mode=='readme':
    cmds=[]
    for lang,block in fenced(files[3].read_text())[1]:
        if lang not in ('sh','bash','shell'):continue
        assert not any(re.match(r'^\s*#\s*example[- ]only\b',l,re.I) for l in block)
        lines=[l.strip() for l in block if l.strip() and not l.lstrip().startswith('#')];assert lines
        for s in lines:
            args=shlex.split(s);assert args[0]=='midway'
            out=subprocess.check_output(args,text=True,timeout=15);cmds.append(args)
            if args==['midway','--version']: assert out.strip()=='midway 0.1.19'
            if args==['midway','version','--json']:
                j=json.loads(out);assert j['ok'] is True and j['schema_version']=='1' and j['data']['version']=='0.1.19'
    assert len(cmds)>=2 and ['midway','--version'] in cmds and ['midway','version','--json'] in cmds
    print('FB-08 VER-9 --version\nFB-08 VER-10 version --json')
elif mode in {'links','anchors'}:
    for p in files:
        text=fenced(p.read_text())[0]
        pattern=r'(?m)^ {0,3}\[([^\]]+)\]:\s*(\S+).*?$'
        refs={k.casefold():v.strip('<>') for k,v in re.findall(pattern,text)}
        text=re.sub(pattern,'',text)
        # In inline links a title follows whitespace outside the destination.
        inline=re.compile(r"""\[[^\]\n]*\]\(\s*(?:<([^<>\n]*)>|((?:[^\s()<>]|\([^()\n]*\))*))(?:[ \t]+(?:"[^"\n]*"|'[^'\n]*'|\([^()\n]*\)))?\s*\)""")
        urls=[m[1] if m[1] is not None else m[2] for m in inline.finditer(text)]
        text=inline.sub('',text)
        for m in re.finditer(r'\[([^\]\n]+)\](?:\[([^\]\n]*)\])?',text):
            key=(m[2] or m[1]).casefold()
            if m[2] is not None or key in refs:urls.append(refs[key])
        for url in urls:
            u=urlsplit(url)
            if u.scheme or u.netloc: continue
            dest=p.parent/unquote(u.path) if u.path else p
            assert dest.exists()
            if mode=='anchors' and u.fragment:assert unquote(u.fragment) in headings(dest)
elif mode=='tables':
    for p in files:
        for t in tables(p):assert len(t)>=2 and all(len(row)==len(t[0]) for row in t) and all(re.fullmatch(':?-{3,}:?',v) for v in t[1])
else:raise ValueError(mode)
```

### Task FB-01 Workspace 骨架与 Core 错误/Lint 基座

**Task type:** implementation　**Lifecycle / Acceptance:** done / complete　**Platform set:** linux,macos,windows
**Description:** 虚拟 workspace 使用 resolver 3、edition 2024。定义 core Result 边界及隔离变量，ERR 目录属 FB-09。两份 ignore 仅随附登记测试环境；先复制 .env.test.example。 拆出 FB-09。
**Out of scope:** 限于本卡所列行为；产品后端归 DEFER。
**Current evidence:** 2026-12-11 14:37:41 UTC（R1 修复后复验）及 2026-12-11 14:41:50 UTC（ER-05 R2 双审 PASS & 本地签名提交）：`SHA01=e6ffbc13e4877f09548a1cbed7c9699a8c9d3fec7f3c187a4a678d51ba1b12a1`（父提交 `START_SHA=33bc6aca...`，`family.sh child` PASS，未推送）；`baseline.sh absent Cargo.toml` exit 0；`cargo +nightly fmt --all --check` exit 0；`cargo clippy --all-targets --all-features -- -D warnings` exit 0（含 Linux/Windows 交叉 clippy 均 0 warning）；`panic_guard.py crates` exit 0；`paths_isolation` 7/7 PASS。OpenCode R2 与 Hermes R2 均 `VERDICT: PASS`（0 P0/0 P1/0 P2）。未跟踪 `Cargo.lock` 保留给 FB-04。
**Dependencies:** DEP-FB-01　**Full-suite trigger:** N/A（由 FB-04 承接）
**Acceptance criteria:**

- [x] AC-1 工作区权威版本为 0.1.0。
- [x] AC-2 成员继承 workspace lint。
- [x] AC-3 单独撤去 MIDWAY_HOME 返回配置错误。
- [x] AC-4 单独撤去 MIDWAY_CONFIG_PATH 返回配置错误。
- [x] AC-5 单独撤去 MIDWAY_SOCKET_PATH 返回配置错误。
- [x] AC-6 隔离根外写入数为零。
- [x] AC-7 测试模式拒绝宿主运行时。

**Verification:**

- [x] VER-1 [local:macos] `source .env.test && cargo nextest run --no-tests fail -p midway-core --test paths_isolation -E 'test(=root)'` (new)
- [x] VER-2 [local:macos] `source .env.test && cargo nextest run --no-tests fail -p midway-core --test paths_isolation -E 'test(=lint)'` (new)
- [x] VER-3 [local:macos] `source .env.test && cargo nextest run --no-tests fail -p midway-core --test paths_isolation -E 'test(=missing_home)'` (new)
- [x] VER-4 [local:macos] `source .env.test && cargo nextest run --no-tests fail -p midway-core --test paths_isolation -E 'test(=missing_config)'` (new)
- [x] VER-5 [local:macos] `source .env.test && cargo nextest run --no-tests fail -p midway-core --test paths_isolation -E 'test(=missing_socket)'` (new)
- [x] VER-6 [local:macos] `source .env.test && cargo nextest run --no-tests fail -p midway-core --test paths_isolation -E 'test(=outside)'` (new)
- [x] VER-7 [local:macos] `source .env.test && cargo nextest run --no-tests fail -p midway-core --test paths_isolation -E 'test(=disabled)'` (new)

#### 全局/公共 ER-04 门（不计入 G-03 卡特有上限）

依公共表执行适用门与 ER-06a 文档同步。本地签名后解锁后继；C/D 由 FB-04 汇聚。 版本 target 尚未创建。
**Implementation write set:** 生产 `Cargo.toml`、`crates/midway-core/Cargo.toml`、`crates/midway-core/src/lib.rs`、`crates/midway-core/src/paths/mod.rs`、`.env.test.example`。随附 tests/INDEX.md、crates/midway-core/tests/paths_isolation.rs、.gitignore、.libraignore；另含治理记账。
**Files likely touched:** 同写集。**行为落点:** `Cargo.toml`、`crates/midway-core/Cargo.toml`、`crates/midway-core/src/paths`、`.env.test.example`。
**Docs and compatibility impact:** tests/INDEX.md。本期不增加 Compose 执行或 GUI。
**Deliverables:** N/A。　**Release write set:** N/A。
**Rollback mode:** revert　**Migration and rollback:** 未推送子卡或文档可单独撤回。
**Security and privacy:** GC-07/11/13。　**Performance budget:** 见 FB-15。　**Estimated scope:** M
**Version increment:** N/A（家族子卡）　**Release boundary:** family child of REL-01　**C/D coverage from:** FB-04
**Granularity:** `type=implementation; axis=Workspace 骨架与 Core 错误/Lint 基座; recovery=revert; complete=yes; self-contained=yes; AC=7/8; VER=7/8; landing=4; prod-files=5; scope=M; platforms=linux,macos,windows; deps=DEP-FB-01; writeset=no-overlap; release=family child of REL-01; split-from=N/A; exception=N/A`

### Task FB-09 错误目录、脱敏类型与 Tracing 基座

**Task type:** implementation　**Lifecycle / Acceptance:** done / complete　**Platform set:** linux,macos,windows
**Description:** MW-CORE-001、MW-CFG-001..002、MW-CLI-001、MW-IPC-001..006 为唯一码表；RedactedString 输出 [REDACTED]。 自 FB-01 拆出。
**Out of scope:** 限于本卡所列行为；产品后端归 DEFER。
**Current evidence:** 2026-12-11 14:46:38 UTC（本地复验）及 2026-12-11 14:52:56 UTC（ER-05 双审 PASS & 本地签名提交）：`SHA09=58e76a71109518b2cf01c7a45eebdc0acfe1ae2b8716f85277cbc4df33615595`（父提交 `SHA01=e6ffbc13...`，`family.sh child` PASS，未推送）；`baseline.sh absent crates/midway-core/src/error/mod.rs` exit 0；`cargo +nightly fmt --all --check` exit 0；`cargo clippy`（macOS/Linux/Windows）均 exit 0；`panic_guard.py crates` exit 0；`error_catalog` 6/6 PASS；回归 `paths_isolation` 7/7 PASS；OpenCode R1 与 Hermes R1 均 `VERDICT: PASS`（0 P0/0 P1/0 P2）；`Cargo.lock` 留待 FB-04。
**Dependencies:** FB-01　**Full-suite trigger:** N/A（由 FB-04 承接）
**Acceptance criteria:**

- [x] AC-1 错误码无重复。
- [x] AC-2 错误码集合与登记表一致。
- [x] AC-3 Display 输出脱敏标记。
- [x] AC-4 Debug 输出脱敏标记。
- [x] AC-5 Serialize 输出脱敏标记。
- [x] AC-6 tracing 字段不含测试密钥。

**Verification:**

- [x] VER-1 [local:macos] `source .env.test && cargo nextest run --no-tests fail -p midway-core --test error_catalog -E 'test(=unique)'` (new)
- [x] VER-2 [local:macos] `source .env.test && cargo nextest run --no-tests fail -p midway-core --test error_catalog -E 'test(=exact)'` (new)
- [x] VER-3 [local:macos] `source .env.test && cargo nextest run --no-tests fail -p midway-core --test error_catalog -E 'test(=display)'` (new)
- [x] VER-4 [local:macos] `source .env.test && cargo nextest run --no-tests fail -p midway-core --test error_catalog -E 'test(=debug)'` (new)
- [x] VER-5 [local:macos] `source .env.test && cargo nextest run --no-tests fail -p midway-core --test error_catalog -E 'test(=serialize)'` (new)
- [x] VER-6 [local:macos] `source .env.test && cargo nextest run --no-tests fail -p midway-core --test error_catalog -E 'test(=trace)'` (new)

#### 全局/公共 ER-04 门（不计入 G-03 卡特有上限）

依公共表执行适用门与 ER-06a 文档同步。本地签名后解锁后继；C/D 由 FB-04 汇聚。 版本 target 尚未创建。
**Implementation write set:** 生产 `crates/midway-core/src/error/mod.rs`、`crates/midway-core/src/error/catalog.rs`、`crates/midway-core/src/redaction/mod.rs`、`crates/midway-core/src/telemetry/mod.rs`、`crates/midway-core/src/lib.rs`。随附 docs/error-codes.md、tests/INDEX.md、crates/midway-core/tests/error_catalog.rs；另含治理记账。
**Files likely touched:** 同写集。**行为落点:** `crates/midway-core/src/error`、`crates/midway-core/src/redaction`、`crates/midway-core/src/telemetry`。
**Docs and compatibility impact:** docs/error-codes.md、tests/INDEX.md。本期不增加 Compose 执行或 GUI。
**Deliverables:** N/A。　**Release write set:** N/A。
**Rollback mode:** revert　**Migration and rollback:** 未推送子卡或文档可单独撤回。
**Security and privacy:** GC-07/11/13。　**Performance budget:** 见 FB-15。　**Estimated scope:** M
**Version increment:** N/A（家族子卡）　**Release boundary:** family child of REL-01　**C/D coverage from:** FB-04
**Granularity:** `type=implementation; axis=错误目录、脱敏类型与 Tracing 基座; recovery=revert; complete=yes; self-contained=yes; AC=6/8; VER=6/8; landing=3; prod-files=5; scope=M; platforms=linux,macos,windows; deps=FB-01; writeset=序列化于 FB-01; release=family child of REL-01; split-from=FB-01; exception=N/A`

### Task FB-02 CLI 骨架与 JSON 信封基础设施

**Task type:** implementation　**Lifecycle / Acceptance:** done / complete　**Platform set:** linux,macos,windows
**Description:** crates/midway-cli/Cargo.toml 声明 package.name="midway"，二进制同名。core 定义共享信封，CLI 只渲染。version_surface_sync 在本卡最终树首绿，tag 环境校验 GITHUB_REF_NAME。
**Out of scope:** 限于本卡所列行为；产品后端归 DEFER。
**Current evidence:** 2026-12-11 15:00:12 UTC（本地复验）及 2026-12-11 15:06:47 UTC（ER-05 双审 PASS & 本地签名提交）：`SHA02=2b36c0c11ae93f072efbed6d236a2f7228ceb983efcaa960777981e38d55483d`（父提交 `SHA09=58e76a71...`，`family.sh child` PASS，未推送）；`baseline.sh absent Cargo.toml` exit 0；`fmt` / 三端 `clippy` / `panic_guard` exit 0；`version_surface_sync` 4/4 & `cli_version` 3/3 & 全量 20/20 PASS；OpenCode R1 与 Hermes R1 均 `VERDICT: PASS`（0 P0/0 P1/0 P2）；`Cargo.lock` 留待 FB-04。
**Dependencies:** FB-09　**Full-suite trigger:** N/A（由 FB-04 承接）
**Acceptance criteria:**

- [x] AC-1 引导模式根版本为 0.1.0。
- [x] AC-2 CLI 清单继承 workspace 版本。
- [x] AC-3 --version 的版本号等于根版本。
- [x] AC-4 version --json 的版本号等于根版本。
- [x] AC-5 成功信封 schema_version 为字符串 1。
- [x] AC-6 错误参数退出 2。
- [x] AC-7 错误参数返回 MW-CLI-001。

**Verification:**

- [x] VER-1 [local:macos] `source .env.test && MIDWAY_BOOTSTRAP_EXPECT=0.1.0 cargo nextest run --no-tests fail -p midway --test version_surface_sync -E 'test(=bootstrap_pin)'` (new)
- [x] VER-2 [local:macos] `source .env.test && cargo nextest run --no-tests fail -p midway --test version_surface_sync -E 'test(=inherits)'` (new)
- [x] VER-3 [local:macos] `source .env.test && cargo nextest run --no-tests fail -p midway --test version_surface_sync -E 'test(=human)'` (new)
- [x] VER-4 [local:macos] `source .env.test && cargo nextest run --no-tests fail -p midway --test version_surface_sync -E 'test(=json)'` (new)
- [x] VER-5 [local:macos] `source .env.test && cargo nextest run --no-tests fail -p midway --test cli_version -E 'test(=schema)'` (new)
- [x] VER-6 [local:macos] `source .env.test && cargo nextest run --no-tests fail -p midway --test cli_version -E 'test(=arg_exit)'` (new)
- [x] VER-7 [local:macos] `source .env.test && cargo nextest run --no-tests fail -p midway --test cli_version -E 'test(=arg_code)'` (new)

#### 全局/公共 ER-04 门（不计入 G-03 卡特有上限）

依公共表执行适用门与 ER-06a 文档同步。本地签名后解锁后继；C/D 由 FB-04 汇聚。 本卡注册版本 target 并取得首绿。
**Implementation write set:** 生产 `Cargo.toml`、`crates/midway-cli/Cargo.toml`、`crates/midway-cli/src/main.rs`、`crates/midway-cli/src/cmd/version.rs`、`crates/midway-core/src/lib.rs`、`crates/midway-core/src/envelope/mod.rs`。随附 docs/commands/version.md、tests/INDEX.md、crates/midway-cli/tests/cli_version.rs、crates/midway-cli/tests/version_surface_sync.rs；另含治理记账。
**Files likely touched:** 同写集。**行为落点:** `Cargo.toml`、`crates/midway-cli/src/cmd`、`crates/midway-cli/src/main.rs`、`crates/midway-core/src/envelope`。
**Docs and compatibility impact:** docs/commands/version.md、tests/INDEX.md。本期不增加 Compose 执行或 GUI。
**Deliverables:** N/A。　**Release write set:** N/A。
**Rollback mode:** revert　**Migration and rollback:** 未推送子卡或文档可单独撤回。
**Security and privacy:** GC-07/11/13。　**Performance budget:** 见 FB-15。　**Estimated scope:** M
**Version increment:** N/A（家族子卡）　**Release boundary:** family child of REL-01　**C/D coverage from:** FB-04
**Granularity:** `type=implementation; axis=CLI 骨架与 JSON 信封基础设施; recovery=revert; complete=yes; self-contained=yes; AC=7/8; VER=7/8; landing=4; prod-files=6; scope=M; platforms=linux,macos,windows; deps=FB-09; writeset=序列化于 FB-09; release=family child of REL-01; split-from=N/A; exception=N/A`

### Task FB-03 Nextest 配置与 CI 触发条件

**Task type:** implementation　**Lifecycle / Acceptance:** done / complete　**Platform set:** linux,macos,windows
**Description:** Nextest 配置与 CI 触发条件。拆出 FB-33、FB-18、FB-10。
**Out of scope:** 限于本卡所列行为；产品后端归 DEFER。
**Current evidence:** 2026-12-11 15:07:21 UTC & 15:16:49 UTC（DEP-FB-02 核验，涵盖身份/仓库/权限/标签规则/runner/工作流）：`gh auth status` 为 `genedna`（scopes `gist,read:org,repo,workflow`，具 tag/Release/workflow 写权限）；`gh api repos/libra-tools/midway` 返回 `visibility: "public"`、`permissions: {admin: true, maintain: true, pull: true, push: true, triage: true}`；`rulesets?includes_parents=true` 为 `[]`、`branches/main/protection` 为 HTTP 404、`tags` 为 `[]`、`releases` 为 `[]`（无标签/分支规则阻断）；`actions/permissions` 为 `enabled: true, allowed_actions: all, sha_pinning_required: false`、`actions/permissions/workflow` 为 `default_workflow_permissions: read`（支持按 job 显式声明 `permissions: contents: write`，且 FB-03 本卡仅涉 `ci.yml`）；`actions/runners` 返回 `total_count: 0`（公有仓库使用 GitHub 托管标准三端 runner `ubuntu-latest`/`macos-latest`/`windows-latest`，无自建 runner 需求且公有仓无分钟配额限制；`/rate_limit` `remaining: 4982/5000`；注：`orgs/libra-tools/actions/permissions` 因 token 无 `admin:org` scope 返回 HTTP 403，`orgs/.../billing/actions` 返回 HTTP 410，真实三端 runner 与 `contents: write` 实跑按 DEP-FB-02 约定在 FB-04 推送后按 D 表复核）。2026-12-11 15:12:11 UTC（本地复验）：`baseline.sh absent .config/nextest.toml` exit 0；`cargo nextest show-config test-groups --profile ci --groups mw-ci` 输出 `group: mw-ci (max threads = 1)` 与 `override for ci profile` 匹配 20 测试；`nextest_retry.sh` exit 0（`config_rc=0 live_rc=0 attempts=3`）；`ci_guard.py events` exit 0（AC-4..8 PASS）；`actionlint .github/workflows/ci.yml` exit 0；`workflow_common.py .github/workflows/ci.yml` exit 0；`version_surface_sync` 4/4 PASS；`fmt`/`clippy` exit 0；`docs/development/ci-and-release.md`（zh-CN）校验 PASS；`Cargo.lock` 留待 FB-04。2026-12-11 15:23:39 UTC：OpenCode & Hermes R2 双审 PASS（0/0/0），Claude Code 本地签名 + DCO 提交 `SHA03=37efb8349331d817808f379b5673e5ef410a32d209de047a5a0744e9341a325b`（parent=`SHA02`、`family.sh child` PASS、不推送）。
**Dependencies:** FB-02,DEP-FB-02　**Full-suite trigger:** N/A（由 FB-04 承接）
**Acceptance criteria:**

- [x] AC-1 测试组 mw-ci 的 max-threads 等于 1。
- [x] AC-2 ci profile 的有效重试次数等于 2。
- [x] AC-3 ci profile 的 all() 覆盖规则将测试分配至 mw-ci。
- [x] AC-4 ci.yml 的事件键集合恰为 push 与 pull_request。
- [x] AC-5 push 的 branches 为 [main]。
- [x] AC-6 pull_request 的 branches 为 [main]。
- [x] AC-7 fmt-clippy 使用 ubuntu-latest runner。
- [x] AC-8 fmt-clippy 的 checkout 步骤使用 actions/checkout@*。

**Verification:**

- [x] VER-1 [local:macos] `cargo nextest show-config test-groups --profile ci --groups mw-ci`（AC-1、AC-3，核对线程上限和 all() 的匹配结果）
- [x] VER-2 [local:macos] `bash "$checkdir/nextest_retry.sh"`（AC-2）
- [x] VER-3 [local:macos] `python3 "$checkdir/ci_guard.py" events`（AC-4..8）

#### 全局/公共 ER-04 门（不计入 G-03 卡特有上限）

依公共表执行适用门与 ER-06a 文档同步。本地签名后解锁后继；C/D 由 FB-04 汇聚。 开工预检 version_surface_sync，发生 bump 时前后各复核一次。
**Implementation write set:** 生产 `.config/nextest.toml`、`.github/workflows/ci.yml`。随附 docs/development/ci-and-release.md；另含治理记账。
**Files likely touched:** 同写集。**行为落点:** `.config/nextest.toml`、`.github/workflows/ci.yml`。
**Docs and compatibility impact:** docs/development/ci-and-release.md。本期不增加 Compose 执行或 GUI。
**Deliverables:** N/A。　**Release write set:** N/A。
**Rollback mode:** revert　**Migration and rollback:** 未推送子卡或文档可单独撤回。
**Security and privacy:** GC-07/11/13。　**Performance budget:** 见 FB-15。　**Estimated scope:** M
**Version increment:** N/A（家族子卡）　**Release boundary:** family child of REL-01　**C/D coverage from:** FB-04
**Granularity:** `type=implementation; axis=Nextest 配置与 CI 触发条件; recovery=revert; complete=yes; self-contained=yes; AC=8/8; VER=3/8; landing=2; prod-files=2; scope=M; platforms=linux,macos,windows; deps=FB-02,DEP-FB-02; writeset=序列化于 FB-02; release=family child of REL-01; split-from=N/A; exception=N/A`

### Task FB-33 CI Format 与 Clippy 步骤

**Task type:** implementation　**Lifecycle / Acceptance:** done / complete　**Platform set:** linux,macos,windows
**Description:** CI Format 与 Clippy 步骤。自 FB-03 拆出。
**Out of scope:** 限于本卡所列行为；产品后端归 DEFER。
**Current evidence:** 2026-12-11 15:28:17 UTC（基于 `SHA03=37efb834...`）：继承同会话 `DEP-FB-02` 有效核验（`genedna`、`libra-tools/midway` 权限/runner/workflow 无变更，本卡仅增 `contents: read` 的 `ubuntu-latest` 格式与 Clippy 步骤）；`baseline.sh absent .config/nextest.toml` exit 0；`version_surface_sync` 4/4 PASS。由 Pi 实施 `.github/workflows/ci.yml`（`fmt-clippy` 精确四步 `checkout`、`toolchain`、`fmt`、`clippy` 与只读权限）与 `docs/development/ci-and-release.md`（zh-CN），`midway-verifier` 独立复验 `ci_guard.py style`（AC-1..4 PASS）、`ci_guard.py events`（PASS）、`actionlint`（exit 0）、`workflow_common.py`（exit 0）、`cargo +nightly fmt --all --check`（exit 0）、`cargo clippy --all-targets --all-features -- -D warnings`（exit 0）、`version_surface_sync`（4/4 PASS）；`Cargo.lock` 留待 FB-04。2026-12-11 15:35:05 UTC：OpenCode & Hermes R1 双审 PASS（0/0/0），Claude Code 本地签名 + DCO 提交 `SHA33=1272db39bea680a5484bc18df5d91a801c0a6214d8d5208c1b13b10ae67dbdad`（parent=`SHA03`、`family.sh child` PASS、不推送）。
**Dependencies:** FB-03,DEP-FB-02　**Full-suite trigger:** N/A（由 FB-04 承接）
**Acceptance criteria:**

- [x] AC-1 `fmt-clippy.permissions == {'contents': 'read'}`。
- [x] AC-2 `fmt` step runs `cargo +nightly fmt --all --check`。
- [x] AC-3 `clippy` step runs `cargo clippy --all-targets --all-features -- -D warnings`。
- [x] AC-4 `fmt-clippy` step list strictly equals `['checkout', 'toolchain', 'fmt', 'clippy']`。

**Verification:**

- [x] VER-1 [local:macos] `python3 "$checkdir/ci_guard.py" style`（AC-1..4）

#### 全局/公共 ER-04 门（不计入 G-03 卡特有上限）

依公共表执行适用门与 ER-06a 文档同步。本地签名后解锁后继；C/D 由 FB-04 汇聚。 开工预检 version_surface_sync，发生 bump 时前后各复核一次。
**Implementation write set:** 生产 `.config/nextest.toml`、`.github/workflows/ci.yml`。随附 docs/development/ci-and-release.md；另含治理记账。
**Files likely touched:** 同写集。**行为落点:** `.config/nextest.toml`、`.github/workflows/ci.yml`。
**Docs and compatibility impact:** docs/development/ci-and-release.md。本期不增加 Compose 执行或 GUI。
**Deliverables:** N/A。　**Release write set:** N/A。
**Rollback mode:** revert　**Migration and rollback:** 未推送子卡或文档可单独撤回。
**Security and privacy:** GC-07/11/13。　**Performance budget:** 见 FB-15。　**Estimated scope:** M
**Version increment:** N/A（家族子卡）　**Release boundary:** family child of REL-01　**C/D coverage from:** FB-04
**Granularity:** `type=implementation; axis=CI Format 与 Clippy 步骤; recovery=revert; complete=yes; self-contained=yes; AC=4/8; VER=1/8; landing=2; prod-files=2; scope=M; platforms=linux,macos,windows; deps=FB-03,DEP-FB-02; writeset=序列化于 FB-03; release=family child of REL-01; split-from=FB-03; exception=N/A`

### Task FB-18 CI 三端矩阵与 Bash 环境

**Task type:** implementation　**Lifecycle / Acceptance:** done / complete　**Platform set:** linux,macos,windows
**Description:** CI 三端矩阵与 Bash 环境。自 FB-03 拆出。拆出 FB-21。
**Out of scope:** 限于本卡所列行为；产品后端归 DEFER。
**Current evidence:** 2026-12-11 15:40:16 UTC（基于 `SHA33=1272db39bea680a5484bc18df5d91a801c0a6214d8d5208c1b13b10ae67dbdad`）：继承同会话 `DEP-FB-02` 有效核验（`genedna`、公有仓 `libra-tools/midway` 标准 GitHub 托管三端 runner `ubuntu-latest`/`macos-latest`/`windows-latest`）；`baseline.sh absent .github/workflows/ci.yml` exit 0；`version_surface_sync` 4/4 PASS。由 Pi 追加 `jobs.test` 三端矩阵、`fail-fast: false`、`defaults.run.shell: bash`、`checkout` 与 `dtolnay/rust-toolchain@stable` 并同步更新 `docs/development/ci-and-release.md`（zh-CN）；`midway-verifier` 独立复验 `ci_guard.py matrix`（AC-1..6 PASS）、`ci_guard.py shell`（AC-7..8 PASS）、`ci_guard.py style/events` PASS、`actionlint` exit 0、`workflow_common.py` exit 0、`version_surface_sync` 4/4 PASS；`Cargo.lock` 留待 FB-04。2026-12-11 15:43:20 UTC：OpenCode & Hermes R1 双审 PASS（0/0/0），Claude Code 本地签名 + DCO 提交 `SHA18=cf1e322a16b34c53c08f46a8ea165d729d9b95607fb06b29de16a2b0671e72b5`（parent=`SHA33`、`family.sh child` PASS、不推送）。
**Dependencies:** FB-33,DEP-FB-02　**Full-suite trigger:** N/A（由 FB-04 承接）
**Acceptance criteria:**

- [x] AC-1 `test.runs-on == '${{ matrix.os }}'`。
- [x] AC-2 `matrix.os` contains `'ubuntu-latest'`。
- [x] AC-3 `matrix.os` contains `'macos-latest'`。
- [x] AC-4 `matrix.os` contains `'windows-latest'`。
- [x] AC-5 `matrix.os` has exact length 3 (no extra runner)。
- [x] AC-6 `test.strategy.fail-fast == 'false'`。
- [x] AC-7 `test.defaults.run.shell == 'bash'`。
- [x] AC-8 Every `run` step in `test` uses `bash` (no non-bash shell override)。

**Verification:**

- [x] VER-1 [local:macos] `python3 "$checkdir/ci_guard.py" matrix`（AC-1..6）
- [x] VER-2 [local:macos] `python3 "$checkdir/ci_guard.py" shell`（AC-7..8）

#### 全局/公共 ER-04 门（不计入 G-03 卡特有上限）

依公共表执行适用门与 ER-06a 文档同步。本地签名后解锁后继；C/D 由 FB-04 汇聚。 开工预检 version_surface_sync，发生 bump 时前后各复核一次。
**Implementation write set:** 生产 `.github/workflows/ci.yml`。随附 docs/development/ci-and-release.md；另含治理记账。
**Files likely touched:** 同写集。**行为落点:** `.github/workflows/ci.yml`。
**Docs and compatibility impact:** docs/development/ci-and-release.md。本期不增加 Compose 执行或 GUI。
**Deliverables:** N/A。　**Release write set:** N/A。
**Rollback mode:** revert　**Migration and rollback:** 未推送子卡或文档可单独撤回。
**Security and privacy:** GC-07/11/13。　**Performance budget:** 见 FB-15。　**Estimated scope:** M
**Version increment:** N/A（家族子卡）　**Release boundary:** family child of REL-01　**C/D coverage from:** FB-04
**Granularity:** `type=implementation; axis=CI 三端矩阵与 Bash 环境; recovery=revert; complete=yes; self-contained=yes; AC=8/8; VER=2/8; landing=1; prod-files=1; scope=M; platforms=linux,macos,windows; deps=FB-33,DEP-FB-02; writeset=序列化于 FB-33; release=family child of REL-01; split-from=FB-03; exception=N/A`

### Task FB-21 CI Nextest 安装与版本校验

**Task type:** implementation　**Lifecycle / Acceptance:** done / complete　**Platform set:** linux,macos,windows
**Description:** CI Nextest 安装与版本校验。自 FB-18 拆出。拆出 FB-34。
**Out of scope:** 限于本卡所列行为；产品后端归 DEFER。
**Current evidence:** 2026-12-11 15:46:12 UTC（基于 `SHA18=cf1e322a16b34c53c08f46a8ea165d729d9b95607fb06b29de16a2b0671e72b5`）：继承同会话 `DEP-FB-02` 有效核验（`genedna`、`libra-tools/midway` `contents: read` 权限与三端标准 runner 策略不变）；`baseline.sh absent .github/workflows/ci.yml` exit 0；`version_surface_sync` 4/4 PASS。由 Pi 为 `jobs.test` 增设 `permissions: contents: read`、`install_nextest`（`taiki-e/install-action@v2` `cargo-nextest@0.9.143`）与 `verify_nextest`（严格匹配 `nextest.sh`）并更新 `docs/development/ci-and-release.md`（zh-CN）；`midway-verifier` 独立复验 `ci_guard.py version`（AC-1..4 PASS）、`matrix/shell/style/events` PASS、`actionlint` exit 0、`workflow_common.py` exit 0、`bash nextest.sh` exit 0、`version_surface_sync` 4/4 PASS；`Cargo.lock` 留待 FB-04。2026-12-11 15:49:15 UTC：OpenCode & Hermes R1 双审 PASS（0/0/0），Claude Code 本地签名 + DCO 提交 `SHA21=0c50e7137251db258d413c094c61a015e207b627cfc598a82ea3cb5be76a721c`（parent=`SHA18`、`family.sh child` PASS、不推送）。
**Dependencies:** FB-18,DEP-FB-02　**Full-suite trigger:** N/A（由 FB-04 承接）
**Acceptance criteria:**

- [x] AC-1 `install_nextest.uses == 'taiki-e/install-action@v2'`。
- [x] AC-2 `install_nextest.with.tool == 'cargo-nextest@0.9.143'`。
- [x] AC-3 `verify_nextest.run` equals exact `nextest.sh`。
- [x] AC-4 `test.permissions == {'contents': 'read'}`。

**Verification:**

- [x] VER-1 [local:macos] `python3 "$checkdir/ci_guard.py" version`（AC-1..4）

#### 全局/公共 ER-04 门（不计入 G-03 卡特有上限）

依公共表执行适用门与 ER-06a 文档同步。本地签名后解锁后继；C/D 由 FB-04 汇聚。 开工预检 version_surface_sync，发生 bump 时前后各复核一次。
**Implementation write set:** 生产 `.github/workflows/ci.yml`。随附 docs/development/ci-and-release.md；另含治理记账。
**Files likely touched:** 同写集。**行为落点:** `.github/workflows/ci.yml`。
**Docs and compatibility impact:** docs/development/ci-and-release.md。本期不增加 Compose 执行或 GUI。
**Deliverables:** N/A。　**Release write set:** N/A。
**Rollback mode:** revert　**Migration and rollback:** 未推送子卡或文档可单独撤回。
**Security and privacy:** GC-07/11/13。　**Performance budget:** 见 FB-15。　**Estimated scope:** M
**Version increment:** N/A（家族子卡）　**Release boundary:** family child of REL-01　**C/D coverage from:** FB-04
**Granularity:** `type=implementation; axis=CI Nextest 安装与版本校验; recovery=revert; complete=yes; self-contained=yes; AC=4/8; VER=1/8; landing=1; prod-files=1; scope=M; platforms=linux,macos,windows; deps=FB-18,DEP-FB-02; writeset=序列化于 FB-18; release=family child of REL-01; split-from=FB-18; exception=N/A`

### Task FB-34 CI Nextest 执行与本地复演

**Task type:** implementation　**Lifecycle / Acceptance:** done / complete　**Platform set:** linux,macos,windows
**Description:** CI Nextest 执行与本地复演。自 FB-21 拆出。
**Out of scope:** 限于本卡所列行为；产品后端归 DEFER。
**Current evidence:** 2026-12-11 15:59:09 UTC（基于 `SHA21=0c50e7137251db258d413c094c61a015e207b627cfc598a82ea3cb5be76a721c`）：继承同会话 `DEP-FB-02` 有效核验（`genedna`、`libra-tools/midway` `contents: read` 权限与三端标准 runner 策略不变）；`baseline.sh absent .github/workflows/ci.yml` exit 0；`version_surface_sync` 4/4 PASS。由 Pi 为 `jobs.test` 追加 `run_tests` 精确步骤并更新 `docs/development/ci-and-release.md`（zh-CN）；`midway-verifier` 独立复验 `ci_guard.py tests/version/matrix/shell/style/events` 全部 PASS、`actionlint` exit 0、`workflow_common.py` exit 0、`bash nextest.sh` exit 0（`0.9.143`），本地 macOS CI 全工作区命令 `cp .env.test.example .env.test && (source .env.test && cargo nextest run --workspace --profile ci --no-tests fail --no-fail-fast --retries 2)` exit 0（`20 tests run: 20 passed, 0 skipped`）；`Cargo.lock` 留待 FB-04。2026-12-11 16:01:45 UTC：OpenCode & Hermes R1 双审 PASS（0/0/0），Claude Code 本地签名 + DCO 提交 `SHA34=b515891e8d106abbb00004e67081b1f77f0f8ff4d7111c1d97cf641f05bea1d6`（parent=`SHA21`、`family.sh child` PASS、不推送）。
**Dependencies:** FB-21,DEP-FB-02　**Full-suite trigger:** N/A（由 FB-04 承接）
**Acceptance criteria:**

- [x] AC-1 `run_tests` copies `.env.test.example` to `.env.test`。
- [x] AC-2 `run_tests` executes `source .env.test && cargo nextest run --workspace --profile ci --no-tests fail --no-fail-fast --retries 2`。
- [x] AC-3 test job 精确步骤序列等于 `['checkout', 'toolchain', 'install_nextest', 'verify_nextest', 'run_tests']`。
- [x] AC-4 Local macOS `bash "$checkdir/nextest.sh"` exits `0`。
- [x] AC-5 Local macOS CI command (`cp .env.test.example .env.test && source .env.test && cargo nextest run --workspace --profile ci --no-tests fail --no-fail-fast --retries 2`) exits `0`。

**Verification:**

- [x] VER-1 [local:macos] `python3 "$checkdir/ci_guard.py" tests`（AC-1..3）
- [x] VER-2 [local:macos] `bash "$checkdir/nextest.sh"`（AC-4）
- [x] VER-3 [local:macos] `cp .env.test.example .env.test && source .env.test && cargo nextest run --workspace --profile ci --no-tests fail --no-fail-fast --retries 2`（AC-5）

#### 全局/公共 ER-04 门（不计入 G-03 卡特有上限）

依公共表执行适用门与 ER-06a 文档同步。本地签名后解锁后继；C/D 由 FB-04 汇聚。 开工预检 version_surface_sync，发生 bump 时前后各复核一次。
**Implementation write set:** 生产 `.github/workflows/ci.yml`。随附 docs/development/ci-and-release.md；另含治理记账。
**Files likely touched:** 同写集。**行为落点:** `.github/workflows/ci.yml`。
**Docs and compatibility impact:** docs/development/ci-and-release.md。本期不增加 Compose 执行或 GUI。
**Deliverables:** N/A。　**Release write set:** N/A。
**Rollback mode:** revert　**Migration and rollback:** 未推送子卡或文档可单独撤回。
**Security and privacy:** GC-07/11/13。　**Performance budget:** 见 FB-15。　**Estimated scope:** M
**Version increment:** N/A（家族子卡）　**Release boundary:** family child of REL-01　**C/D coverage from:** FB-04
**Granularity:** `type=implementation; axis=CI Nextest 执行与本地复演; recovery=revert; complete=yes; self-contained=yes; AC=5/8; VER=3/8; landing=1; prod-files=1; scope=M; platforms=linux,macos,windows; deps=FB-21,DEP-FB-02; writeset=序列化于 FB-21; release=family child of REL-01; split-from=FB-21; exception=N/A`

### Task FB-10 Release 标签触发与作业上下文

**Task type:** implementation　**Lifecycle / Acceptance:** done / complete　**Platform set:** linux,macos,windows
**Description:** Release 标签触发与作业上下文。自 FB-03 拆出。拆出 FB-35、FB-28、FB-22、FB-19。
**Out of scope:** 限于本卡所列行为；产品后端归 DEFER。
**Current evidence:** 2026-12-11 16:05:20 UTC（基于 `SHA34=b515891e8d106abbb00004e67081b1f77f0f8ff4d7111c1d97cf641f05bea1d6`）：继承同会话 `DEP-FB-02` 有效核验（`genedna`、`libra-tools/midway` `default_workflow_permissions: read` 支持工作流显式声明 `permissions: contents: write`，无分支/tag 阻断规则）；`baseline.sh absent .github/workflows/release.yml` exit 0；`version_surface_sync` 4/4 PASS。由 Pi 创建 `.github/workflows/release.yml`（`push.tags: ['v*']`、`permissions: contents: write`、`fail-fast: false`、`shell: bash`、`checkout`）并更新 `docs/development/ci-and-release.md`（zh-CN）；`midway-verifier` 独立复验 `rel_guard.py events`（AC-1..6 PASS）、`actionlint` exit 0、`workflow_common.py` exit 0、`version_surface_sync` 复跑 4/4 PASS；`Cargo.lock` 留待 FB-04。2026-12-11 16:08:05 UTC：OpenCode & Hermes R1 双审 PASS（0/0/0），Claude Code 本地签名 + DCO 提交 `SHA10=73533389fa5b716cf9bf66b6452e455da147309d8db5b92441026d32efcc03b4`（parent=`SHA34`、`family.sh child` PASS、不推送）。
**Dependencies:** FB-34,DEP-FB-02　**Full-suite trigger:** N/A（由 FB-04 承接）
**Acceptance criteria:**

- [x] AC-1 `release.yml` `on == {'push': {'tags': ['v*']}}`。
- [x] AC-2 `release.runs-on == '${{ matrix.os }}'`。
- [x] AC-3 `release.permissions == {'contents': 'write'}`。
- [x] AC-4 `release.strategy.fail-fast == 'false'`。
- [x] AC-5 `release.defaults.run.shell == 'bash'`。
- [x] AC-6 Every `run` step in `release` uses `bash` (no non-bash shell override)。

**Verification:**

- [x] VER-1 [local:macos] `python3 "$checkdir/rel_guard.py" events`（AC-1..6）

#### 全局/公共 ER-04 门（不计入 G-03 卡特有上限）

依公共表执行适用门与 ER-06a 文档同步。本地签名后解锁后继；C/D 由 FB-04 汇聚。 开工预检 version_surface_sync，发生 bump 时前后各复核一次。
**Implementation write set:** 生产 `.github/workflows/release.yml`。随附 docs/development/ci-and-release.md；另含治理记账。
**Files likely touched:** 同写集。**行为落点:** `.github/workflows/release.yml`。
**Docs and compatibility impact:** docs/development/ci-and-release.md。本期不增加 Compose 执行或 GUI。
**Deliverables:** N/A。　**Release write set:** N/A。
**Rollback mode:** revert　**Migration and rollback:** 未推送子卡或文档可单独撤回。
**Security and privacy:** GC-07/11/13。　**Performance budget:** 见 FB-15。　**Estimated scope:** M
**Version increment:** N/A（家族子卡）　**Release boundary:** family child of REL-01　**C/D coverage from:** FB-04
**Granularity:** `type=implementation; axis=Release 标签触发与作业上下文; recovery=revert; complete=yes; self-contained=yes; AC=6/8; VER=1/8; landing=1; prod-files=1; scope=M; platforms=linux,macos,windows; deps=FB-34,DEP-FB-02; writeset=序列化于 FB-34; release=family child of REL-01; split-from=FB-03; exception=N/A`

### Task FB-35 Release 三端矩阵与目标环境

**Task type:** implementation　**Lifecycle / Acceptance:** done / complete　**Platform set:** linux,macos,windows
**Description:** Release 三端矩阵与目标环境。自 FB-10 拆出。
**Out of scope:** 限于本卡所列行为；产品后端归 DEFER。
**Current evidence:** 2026-12-11 16:11:57 UTC（基于 `SHA10=73533389fa5b716cf9bf66b6452e455da147309d8db5b92441026d32efcc03b4`）：继承同会话 `DEP-FB-02` 有效核验（`genedna`、公有仓 `libra-tools/midway` 标准 GitHub 托管三端 runner 与 `contents: write` 策略不变）；`baseline.sh absent .github/workflows/release.yml` exit 0；`version_surface_sync` 4/4 PASS。由 Pi 更新 `.github/workflows/release.yml` 增加三端 `matrix.include` 与 `env.TARGET` 并更新 `docs/development/ci-and-release.md`（zh-CN）；`midway-verifier` 独立复验 `rel_guard.py matrix`（AC-1..5 PASS）、`rel_guard.py events`（PASS）、`actionlint` exit 0、`workflow_common.py` exit 0、`version_surface_sync` 4/4 PASS；`Cargo.lock` 留待 FB-04。2026-12-11 16:14:40 UTC：OpenCode & Hermes R1 双审 PASS（0/0/0），Claude Code 本地签名 + DCO 提交 `SHA35=0ba6a8532b1471f692a899c4b332309732be5acad95b77fc1a08396c6e04f6c2`（parent=`SHA10`、`family.sh child` PASS、不推送）。
**Dependencies:** FB-10,DEP-FB-02　**Full-suite trigger:** N/A（由 FB-04 承接）
**Acceptance criteria:**

- [x] AC-1 `matrix.include` Linux row `(ubuntu-latest, x86_64-unknown-linux-gnu, tar.gz)`。
- [x] AC-2 `matrix.include` macOS row `(macos-latest, aarch64-apple-darwin, tar.gz)`。
- [x] AC-3 `matrix.include` Windows row `(windows-latest, x86_64-pc-windows-msvc, zip)`。
- [x] AC-4 `matrix.include` has exact length 3。
- [x] AC-5 `release.env.TARGET == '${{ matrix.target }}'`。

**Verification:**

- [x] VER-1 [local:macos] `python3 "$checkdir/rel_guard.py" matrix`（AC-1..5）

#### 全局/公共 ER-04 门（不计入 G-03 卡特有上限）

依公共表执行适用门与 ER-06a 文档同步。本地签名后解锁后继；C/D 由 FB-04 汇聚。 开工预检 version_surface_sync，发生 bump 时前后各复核一次。
**Implementation write set:** 生产 `.github/workflows/release.yml`。随附 docs/development/ci-and-release.md；另含治理记账。
**Files likely touched:** 同写集。**行为落点:** `.github/workflows/release.yml`。
**Docs and compatibility impact:** docs/development/ci-and-release.md。本期不增加 Compose 执行或 GUI。
**Deliverables:** N/A。　**Release write set:** N/A。
**Rollback mode:** revert　**Migration and rollback:** 未推送子卡或文档可单独撤回。
**Security and privacy:** GC-07/11/13。　**Performance budget:** 见 FB-15。　**Estimated scope:** M
**Version increment:** N/A（家族子卡）　**Release boundary:** family child of REL-01　**C/D coverage from:** FB-04
**Granularity:** `type=implementation; axis=Release 三端矩阵与目标环境; recovery=revert; complete=yes; self-contained=yes; AC=5/8; VER=1/8; landing=1; prod-files=1; scope=M; platforms=linux,macos,windows; deps=FB-10,DEP-FB-02; writeset=序列化于 FB-10; release=family child of REL-01; split-from=FB-10; exception=N/A`

### Task FB-28 Release Nextest 固定校验、Parity 与构建

**Task type:** implementation　**Lifecycle / Acceptance:** done / complete　**Platform set:** linux,macos,windows
**Description:** Release Nextest 固定校验、Parity 与构建。自 FB-10 拆出。
**Out of scope:** 限于本卡所列行为；产品后端归 DEFER。
**Current evidence:** 2026-12-11 16:18:04 UTC（基于 `SHA35=0ba6a8532b1471f692a899c4b332309732be5acad95b77fc1a08396c6e04f6c2`）：继承同会话 `DEP-FB-02` 有效核验（`genedna`、公有仓 `libra-tools/midway` 三端托管 runner 与 `contents: write` 策略不变）；`baseline.sh absent .github/workflows/release.yml` exit 0；`version_surface_sync` 4/4 PASS。由 Pi 为 `jobs.release` 追加 `toolchain`、`install_nextest`（`taiki-e/install-action@v2` `cargo-nextest@0.9.143`）、`verify_nextest`、`parity` 与单行 `build` 步骤并更新 `docs/development/ci-and-release.md`（zh-CN）；`midway-verifier` 独立复验 `rel_guard.py pin`（AC-1..3 PASS）、`rel_guard.py build`（AC-4..7 PASS）、`matrix/events` PASS、`actionlint` exit 0、`workflow_common.py` exit 0、`version_surface_sync` 4/4 PASS（顺序复跑 0 leak）；`Cargo.lock` 留待 FB-04。2026-12-11 16:20:45 UTC：OpenCode & Hermes R1 双审 PASS（0/0/0），Claude Code 本地签名 + DCO 提交 `SHA28=f6b3e98228c744bdcc0116e8a0beef1e05a88fc9ff956fc91c7bd1acec346af6`（parent=`SHA35`、`family.sh child` PASS、不推送）。
**Dependencies:** FB-35,DEP-FB-02　**Full-suite trigger:** N/A（由 FB-04 承接）
**Acceptance criteria:**

- [x] AC-1 `install_nextest.uses == 'taiki-e/install-action@v2'`。
- [x] AC-2 `install_nextest.with.tool == 'cargo-nextest@0.9.143'`。
- [x] AC-3 `verify_nextest.run` equals exact `nextest.sh`。
- [x] AC-4 `parity` copies `.env.test.example` to `.env.test`。
- [x] AC-5 `parity` executes `source .env.test && cargo nextest run --no-tests fail -p midway --test version_surface_sync`。
- [x] AC-6 `build` executes `cargo build --locked --release -p midway --target "$TARGET"`。
- [x] AC-7 Step order `install_nextest -> verify_nextest -> parity -> build`。

**Verification:**

- [x] VER-1 [local:macos] `python3 "$checkdir/rel_guard.py" pin`（AC-1..3）
- [x] VER-2 [local:macos] `python3 "$checkdir/rel_guard.py" build`（AC-4..7）

#### 全局/公共 ER-04 门（不计入 G-03 卡特有上限）

依公共表执行适用门与 ER-06a 文档同步。本地签名后解锁后继；C/D 由 FB-04 汇聚。 开工预检 version_surface_sync，发生 bump 时前后各复核一次。
**Implementation write set:** 生产 `.github/workflows/release.yml`。随附 docs/development/ci-and-release.md；另含治理记账。
**Files likely touched:** 同写集。**行为落点:** `.github/workflows/release.yml`。
**Docs and compatibility impact:** docs/development/ci-and-release.md。本期不增加 Compose 执行或 GUI。
**Deliverables:** N/A。　**Release write set:** N/A。
**Rollback mode:** revert　**Migration and rollback:** 未推送子卡或文档可单独撤回。
**Security and privacy:** GC-07/11/13。　**Performance budget:** 见 FB-15。　**Estimated scope:** M
**Version increment:** N/A（家族子卡）　**Release boundary:** family child of REL-01　**C/D coverage from:** FB-04
**Granularity:** `type=implementation; axis=Release Nextest 固定校验、Parity 与构建; recovery=revert; complete=yes; self-contained=yes; AC=7/8; VER=2/8; landing=1; prod-files=1; scope=M; platforms=linux,macos,windows; deps=FB-35,DEP-FB-02; writeset=序列化于 FB-35; release=family child of REL-01; split-from=FB-10; exception=N/A`

### Task FB-22 Release 精确路径打包、摘要与本地预演

**Task type:** implementation　**Lifecycle / Acceptance:** done / complete　**Platform set:** linux,macos,windows
**Description:** Release 精确路径打包、摘要与本地预演。自 FB-10 拆出。拆出 FB-29。
**Out of scope:** 限于本卡所列行为；产品后端归 DEFER。
**Current evidence:** 2026-12-11 16:25:19 UTC（基于 `SHA28=f6b3e98228c744bdcc0116e8a0beef1e05a88fc9ff956fc91c7bd1acec346af6`）：继承同会话 `DEP-FB-02` 有效核验；`baseline.sh absent .github/workflows/release.yml` exit 0；`version_surface_sync` 4/4 PASS。由 Pi 添加 `env.ARCHIVE`、精确路径 `package` 与 `checksum` 并更新 `docs/development/ci-and-release.md`（zh-CN）；经 `cargo build --locked --release -p midway --target aarch64-apple-darwin` 后，`midway-verifier` 独立复验 `rel_guard.py`（`linux`/`macos`/`windows`/`package_meta`/`dry`/`build`/`pin`/`matrix`/`events` 9 模式全部 PASS，`dry` 负例按预期拒绝仅含 `midway-old` 目录）、`actionlint` exit 0、`workflow_common.py` exit 0、`version_surface_sync` 4/4 PASS；`Cargo.lock` 留待 FB-04。2026-12-11 16:28:00 UTC：OpenCode & Hermes R1 双审 PASS（0/0/0），Claude Code 本地签名 + DCO 提交 `SHA22=08baaf8cf2920e5dbcd32ba8cd70876967e0bfeaa01979bcf8479ebcabd09dfd`（parent=`SHA28`、`family.sh child` PASS、不推送）。
**Dependencies:** FB-28,DEP-FB-02　**Full-suite trigger:** N/A（由 FB-04 承接）
**Acceptance criteria:**

- [x] AC-1 `release.env.ARCHIVE == 'midway-${{ github.ref_name }}-${{ matrix.target }}.${{ matrix.ext }}'`。
- [x] AC-2 Linux packaging packs exact `target/x86_64-unknown-linux-gnu/release/midway`。
- [x] AC-3 macOS packaging packs exact `target/aarch64-apple-darwin/release/midway`。
- [x] AC-4 Windows packaging checks `test -f midway.exe` in `target/x86_64-pc-windows-msvc/release`。
- [x] AC-5 Windows packaging creates `$ARCHIVE` via `7z a "$dest" midway.exe`。
- [x] AC-6 `checksum` runs `shasum -a 256 "$ARCHIVE" > "$ARCHIVE.sha256"`。
- [x] AC-7 Local macOS dry-run packs compiled `midway` into single-member archive `midway`。
- [x] AC-8 Local macOS dry-run fails when directory contains only `midway-old`。

**Verification:**

- [x] VER-1 [local:macos] `python3 "$checkdir/rel_guard.py" linux`（AC-2）
- [x] VER-2 [local:macos] `python3 "$checkdir/rel_guard.py" macos`（AC-3）
- [x] VER-3 [local:macos] `python3 "$checkdir/rel_guard.py" windows`（AC-4..5）
- [x] VER-4 [local:macos] `python3 "$checkdir/rel_guard.py" package_meta`（AC-1, AC-6）
- [x] VER-5 [local:macos] `python3 "$checkdir/rel_guard.py" dry`（AC-7..8）

#### 全局/公共 ER-04 门（不计入 G-03 卡特有上限）

依公共表执行适用门与 ER-06a 文档同步。本地签名后解锁后继；C/D 由 FB-04 汇聚。 开工预检 version_surface_sync，发生 bump 时前后各复核一次。
**Implementation write set:** 生产 `.github/workflows/release.yml`。随附 docs/development/ci-and-release.md；另含治理记账。
**Files likely touched:** 同写集。**行为落点:** `.github/workflows/release.yml`。
**Docs and compatibility impact:** docs/development/ci-and-release.md。本期不增加 Compose 执行或 GUI。
**Deliverables:** N/A。　**Release write set:** N/A。
**Rollback mode:** revert　**Migration and rollback:** 未推送子卡或文档可单独撤回。
**Security and privacy:** GC-07/11/13。　**Performance budget:** 见 FB-15。　**Estimated scope:** M
**Version increment:** N/A（家族子卡）　**Release boundary:** family child of REL-01　**C/D coverage from:** FB-04
**Granularity:** `type=implementation; axis=Release 精确路径打包、摘要与本地预演; recovery=revert; complete=yes; self-contained=yes; AC=8/8; VER=5/8; landing=1; prod-files=1; scope=M; platforms=linux,macos,windows; deps=FB-28,DEP-FB-02; writeset=序列化于 FB-28; release=family child of REL-01; split-from=FB-10; exception=N/A`

### Task FB-29 Release 等待发布、资产上传与十步顺序门

**Task type:** implementation　**Lifecycle / Acceptance:** done / complete　**Platform set:** linux,macos,windows
**Description:** Release 等待发布、资产上传与十步顺序门。自 FB-22 拆出。
**Out of scope:** 限于本卡所列行为；产品后端归 DEFER。
**Current evidence:** 2026-12-11 16:31:19 UTC（基于 `SHA22=08baaf8cf2920e5dbcd32ba8cd70876967e0bfeaa01979bcf8479ebcabd09dfd`）：继承同会话 `DEP-FB-02` 有效核验（`genedna`、`contents: write` 权限、`tags/releases` 空基线）；`baseline.sh absent .github/workflows/release.yml` exit 0；`version_surface_sync` 4/4 PASS。由 Pi 为 `jobs.release` 增设 `env.GH_TOKEN: ${{ github.token }}`、`wait_release` 与 `upload` 形成完整十步并更新 `docs/development/ci-and-release.md`（zh-CN）；`midway-verifier` 独立复验 `rel_guard.py`（`assets`/`order`/`package_meta`/`linux`/`macos`/`windows`/`build`/`pin`/`matrix`/`events` 10 模式全过，AC-1..6 PASS）、`actionlint` exit 0、`workflow_common.py` exit 0、`version_surface_sync` 4/4 PASS；`Cargo.lock` 留待 FB-04。2026-12-11 16:34:05 UTC：OpenCode & Hermes R1 双审 PASS（0/0/0），Claude Code 本地签名 + DCO 提交 `SHA29=fb243a32e9b987a2c7333612bd8e3fb4b8a7dcfc4070527bc05c0d04e8fbb3d0`（parent=`SHA22`、`family.sh child` PASS、不推送）。
**Dependencies:** FB-22,DEP-FB-02　**Full-suite trigger:** N/A（由 FB-04 承接）
**Acceptance criteria:**

- [x] AC-1 `wait_release` polls `gh release view "$GITHUB_REF_NAME" --repo "$GITHUB_REPOSITORY"`。
- [x] AC-2 `upload` uploads `$ARCHIVE` & `$ARCHIVE.sha256` to `${GITHUB_REF_NAME}` Release。
- [x] AC-3 `release` job exact 10-step ID set `{'checkout','toolchain','install_nextest','verify_nextest','parity','build','package','checksum','wait_release','upload'}`。
- [x] AC-4 Only whitelisted actions (`actions/checkout`, `dtolnay/rust-toolchain`, `taiki-e/install-action`) allowed。
- [x] AC-5 Zero unauthorized network commands (`curl|wget|scp|rsync|aws|gcloud|gh|https?://`) in non-upload steps。
- [x] AC-6 `release` job 8-step order `install_nextest -> verify_nextest -> parity -> build -> package -> checksum -> wait_release -> upload`。

**Verification:**

- [x] VER-1 [local:macos] `python3 "$checkdir/rel_guard.py" assets`（AC-1..5）
- [x] VER-2 [local:macos] `python3 "$checkdir/rel_guard.py" order`（AC-6）

#### 全局/公共 ER-04 门（不计入 G-03 卡特有上限）

依公共表执行适用门与 ER-06a 文档同步。本地签名后解锁后继；C/D 由 FB-04 汇聚。 开工预检 version_surface_sync，发生 bump 时前后各复核一次。
**Implementation write set:** 生产 `.github/workflows/release.yml`。随附 docs/development/ci-and-release.md；另含治理记账。
**Files likely touched:** 同写集。**行为落点:** `.github/workflows/release.yml`。
**Docs and compatibility impact:** docs/development/ci-and-release.md。本期不增加 Compose 执行或 GUI。
**Deliverables:** N/A。　**Release write set:** N/A。
**Rollback mode:** revert　**Migration and rollback:** 未推送子卡或文档可单独撤回。
**Security and privacy:** GC-07/11/13。　**Performance budget:** 见 FB-15。　**Estimated scope:** M
**Version increment:** N/A（家族子卡）　**Release boundary:** family child of REL-01　**C/D coverage from:** FB-04
**Granularity:** `type=implementation; axis=Release 等待发布、资产上传与十步顺序门; recovery=revert; complete=yes; self-contained=yes; AC=6/8; VER=2/8; landing=1; prod-files=1; scope=M; platforms=linux,macos,windows; deps=FB-22,DEP-FB-02; writeset=序列化于 FB-22; release=family child of REL-01; split-from=FB-22; exception=N/A`

### Task FB-19 verify-release 只读上下文与目标环境变量

**Task type:** implementation　**Lifecycle / Acceptance:** done / complete　**Platform set:** linux,macos,windows
**Description:** verify-release 只读上下文与目标环境变量。自 FB-10 拆出。拆出 FB-30、FB-23。
**Out of scope:** 限于本卡所列行为；产品后端归 DEFER。
**Current evidence:** 2026-12-11 16:39:37 UTC（基于 `SHA29=fb243a32e9b987a2c7333612bd8e3fb4b8a7dcfc4070527bc05c0d04e8fbb3d0`）：继承同会话 `DEP-FB-02` 有效核验（`genedna`、`contents: read` 只读权限）；`baseline.sh absent .github/workflows/release.yml` exit 0；`version_surface_sync` 4/4 PASS。由 Pi 在 `.github/workflows/release.yml` 追加 `jobs.verify-release`（`needs: release`、`permissions: contents: read`、`GH_TOKEN`、`fail-fast: false`、`shell: bash` 与 `verify_context` 占位步）并更新 `docs/development/ci-and-release.md`（zh-CN）；`midway-verifier` 独立复验 `rel_guard.py needs`（AC-1..8 PASS）、`assets`/`order` PASS、`actionlint` exit 0、`workflow_common.py` exit 0、`version_surface_sync` 4/4 PASS；`Cargo.lock` 留待 FB-04。2026-12-11 16:43:00 UTC：OpenCode & Hermes R1 双审均 PASS（0 P0 / 0 P1 / 0 P2），Claude Code 本地签名 + DCO 提交 `SHA19=342ddc94ad22fa5f586a6734a8ec8e98b38394bec235f6a6385def5a22a1e63b`（parent=`SHA29`、`family.sh child` PASS、不推送）。
**Dependencies:** FB-29,DEP-FB-02　**Full-suite trigger:** N/A（由 FB-04 承接）
**Acceptance criteria:**

- [x] AC-1 `release.yml` job keys strictly equal `{'release', 'verify-release'}`。
- [x] AC-2 `verify-release.needs` depends on `'release'`。
- [x] AC-3 `verify-release.permissions == {'contents': 'read'}`。
- [x] AC-4 `verify-release.env.GH_TOKEN == '${{ github.token }}'`。
- [x] AC-5 `verify-release.strategy.fail-fast == 'false'`。
- [x] AC-6 `verify-release.runs-on == '${{ matrix.os }}'`。
- [x] AC-7 `verify-release.defaults.run.shell == 'bash'`。
- [x] AC-8 Every `run` step in `verify-release` uses `bash` (no non-bash override)。

**Verification:**

- [x] VER-1 [local:macos] `python3 "$checkdir/rel_guard.py" needs`（AC-1..8）

#### 全局/公共 ER-04 门（不计入 G-03 卡特有上限）

依公共表执行适用门与 ER-06a 文档同步。本地签名后解锁后继；C/D 由 FB-04 汇聚。 开工预检 version_surface_sync，发生 bump 时前后各复核一次。
**Implementation write set:** 生产 `.github/workflows/release.yml`。随附 docs/development/ci-and-release.md；另含治理记账。
**Files likely touched:** 同写集。**行为落点:** `.github/workflows/release.yml`。
**Docs and compatibility impact:** docs/development/ci-and-release.md。本期不增加 Compose 执行或 GUI。
**Deliverables:** N/A。　**Release write set:** N/A。
**Rollback mode:** revert　**Migration and rollback:** 未推送子卡或文档可单独撤回。
**Security and privacy:** GC-07/11/13。　**Performance budget:** 见 FB-15。　**Estimated scope:** M
**Version increment:** N/A（家族子卡）　**Release boundary:** family child of REL-01　**C/D coverage from:** FB-04
**Granularity:** `type=implementation; axis=verify-release 只读上下文与目标环境变量; recovery=revert; complete=yes; self-contained=yes; AC=8/8; VER=1/8; landing=1; prod-files=1; scope=M; platforms=linux,macos,windows; deps=FB-29,DEP-FB-02; writeset=序列化于 FB-29; release=family child of REL-01; split-from=FB-10; exception=N/A`

### Task FB-30 verify-release 三端矩阵、下载与严格摘要核验

**Task type:** implementation　**Lifecycle / Acceptance:** done / complete　**Platform set:** linux,macos,windows
**Description:** verify-release 三端矩阵、下载与严格摘要核验。自 FB-19 拆出。
**Out of scope:** 限于本卡所列行为；产品后端归 DEFER。
**Current evidence:** 2026-12-11 16:49:08 UTC（基于 `SHA19=342ddc94ad22fa5f586a6734a8ec8e98b38394bec235f6a6385def5a22a1e63b`）：继承同会话 `DEP-FB-02` 有效核验；`baseline.sh absent .github/workflows/release.yml` exit 0；`version_surface_sync` 4/4 PASS。由 Pi 在 `.github/workflows/release.yml` 的 `verify-release` 中补齐三端 `matrix.include`、`TARGET`/`ARCHIVE` 环境变量、`download` 与严格 `integrity`（正则文件名检查 + `hashlib.file_digest` SHA-256 字节全等核验）并更新 `docs/development/ci-and-release.md`（zh-CN）；`midway-verifier` 独立复验 `rel_guard.py verify_matrix`（AC-1..6 PASS）、`download`（AC-7 PASS）、`integrity`（AC-8 PASS）、`needs`/`assets`/`order` PASS、`actionlint` exit 0、`workflow_common.py` exit 0、`version_surface_sync` 4/4 PASS、`ci-and-release.md` 格式与语义一致；`Cargo.lock` 留待 FB-04。2026-12-11 16:52:30 UTC：OpenCode & Hermes R1 双审均 PASS（0 P0 / 0 P1 / 0 P2），Claude Code 本地签名 + DCO 提交 `SHA30=12794f907604be661465b1c963b5fea033e86b51a5dd15a4583fd944147d0a38`（parent=`SHA19`、`family.sh child` PASS、不推送）。
**Dependencies:** FB-19,DEP-FB-02　**Full-suite trigger:** N/A（由 FB-04 承接）
**Acceptance criteria:**

- [x] AC-1 `verify-release.matrix.include` Linux row。
- [x] AC-2 macOS row。
- [x] AC-3 Windows row。
- [x] AC-4 `matrix.include` exact length 3。
- [x] AC-5 `verify-release.env.TARGET == '${{ matrix.target }}'`。
- [x] AC-6 `verify-release.env.ARCHIVE == 'midway-${{ github.ref_name }}-${{ matrix.target }}.${{ matrix.ext }}'`。
- [x] AC-7 `download` downloads exact `$ARCHIVE` & `$ARCHIVE.sha256` from `${GITHUB_REF_NAME}`。
- [x] AC-8 `integrity` validates exact 1-line `64 位小写十六进制  安全归档名\n` vs direct `$ARCHIVE` SHA-256。

**Verification:**

- [x] VER-1 [local:macos] `python3 "$checkdir/rel_guard.py" verify_matrix`（AC-1..6）
- [x] VER-2 [local:macos] `python3 "$checkdir/rel_guard.py" download`（AC-7）
- [x] VER-3 [local:macos] `python3 "$checkdir/rel_guard.py" integrity`（AC-8）

#### 全局/公共 ER-04 门（不计入 G-03 卡特有上限）

依公共表执行适用门与 ER-06a 文档同步。本地签名后解锁后继；C/D 由 FB-04 汇聚。 开工预检 version_surface_sync，发生 bump 时前后各复核一次。
**Implementation write set:** 生产 `.github/workflows/release.yml`。随附 docs/development/ci-and-release.md；另含治理记账。
**Files likely touched:** 同写集。**行为落点:** `.github/workflows/release.yml`。
**Docs and compatibility impact:** docs/development/ci-and-release.md。本期不增加 Compose 执行或 GUI。
**Deliverables:** N/A。　**Release write set:** N/A。
**Rollback mode:** revert　**Migration and rollback:** 未推送子卡或文档可单独撤回。
**Security and privacy:** GC-07/11/13。　**Performance budget:** 见 FB-15。　**Estimated scope:** M
**Version increment:** N/A（家族子卡）　**Release boundary:** family child of REL-01　**C/D coverage from:** FB-04
**Granularity:** `type=implementation; axis=verify-release 三端矩阵、下载与严格摘要核验; recovery=revert; complete=yes; self-contained=yes; AC=8/8; VER=3/8; landing=1; prod-files=1; scope=M; platforms=linux,macos,windows; deps=FB-19,DEP-FB-02; writeset=序列化于 FB-19; release=family child of REL-01; split-from=FB-19; exception=N/A`

### Task FB-23 verify-release 归档成员核查、提取与原生架构检查

**Task type:** implementation　**Lifecycle / Acceptance:** done / complete　**Platform set:** linux,macos,windows
**Description:** verify-release 归档成员核查、提取与原生架构检查。自 FB-19 拆出。拆出 FB-31。
**Out of scope:** 限于本卡所列行为；产品后端归 DEFER。
**Current evidence:** 2026-12-11 16:57:35 UTC（基于 `SHA30=12794f907604be661465b1c963b5fea033e86b51a5dd15a4583fd944147d0a38`）：继承同会话 `DEP-FB-02` 有效核验；`baseline.sh absent .github/workflows/release.yml` exit 0；`version_surface_sync` 4/4 PASS。由 Pi 在 `.github/workflows/release.yml` 的 `verify-release` 追加 `inspect_archive`（Windows 单一 `midway.exe` 非目录 zip 核验、Unix 单一普通文件 `midway` tar 核验与精确空白格式）、`extract`（解包至 `verified/` 并校验 Unix `+x` 权限）与 `verify_arch`（三端架构核查），并更新 `docs/development/ci-and-release.md`（zh-CN）；`midway-verifier` 独立复验 `rel_guard.py inspect_archive`/`extract`/`arch`/`verify_matrix`/`download`/`integrity`/`needs`/`assets`/`order` 全 PASS、`actionlint`（含 `shellcheck`）exit 0、`workflow_common.py` exit 0、`version_surface_sync` 4/4 PASS、macOS 实机归档正反测试及 `ci-and-release.md` 语义格式均 PASS；`Cargo.lock` 留待 FB-04。2026-12-11 17:00:23 UTC：OpenCode & Hermes R1 双审均 PASS（0 P0 / 0 P1 / 0 P2），Claude Code 本地签名 + DCO 提交 `SHA23=ae7eef9a3c5e808ed042d0ee91f9f0a79712bd42bdac544ff12149a6b7f8e873`（parent=`SHA30`、`family.sh child` PASS、不推送）。
**Dependencies:** FB-30,DEP-FB-02　**Full-suite trigger:** N/A（由 FB-04 承接）
**Acceptance criteria:**

- [x] AC-1 Unix `inspect_archive` asserts exact 1 regular file `midway`。
- [x] AC-2 Windows `inspect_archive` asserts exact 1 non-dir zip entry `midway.exe`。
- [x] AC-3 `extract` unpacks into fresh `verified/` directory。
- [x] AC-4 `extract` asserts Unix `verified/midway` preserves `+x`。
- [x] AC-5 `verify_arch` Linux `ELF 64-bit.*x86-64`。
- [x] AC-6 `verify_arch` macOS `arm64`。
- [x] AC-7 `verify_arch` Windows `PE32+.*x86-64`。

**Verification:**

- [x] VER-1 [local:macos] `python3 "$checkdir/rel_guard.py" inspect_archive`（AC-1..2）
- [x] VER-2 [local:macos] `python3 "$checkdir/rel_guard.py" extract`（AC-3..4）
- [x] VER-3 [local:macos] `python3 "$checkdir/rel_guard.py" arch`（AC-5..7）

#### 全局/公共 ER-04 门（不计入 G-03 卡特有上限）

依公共表执行适用门与 ER-06a 文档同步。本地签名后解锁后继；C/D 由 FB-04 汇聚。 开工预检 version_surface_sync，发生 bump 时前后各复核一次。
**Implementation write set:** 生产 `.github/workflows/release.yml`。随附 docs/development/ci-and-release.md；另含治理记账。
**Files likely touched:** 同写集。**行为落点:** `.github/workflows/release.yml`。
**Docs and compatibility impact:** docs/development/ci-and-release.md。本期不增加 Compose 执行或 GUI。
**Deliverables:** N/A。　**Release write set:** N/A。
**Rollback mode:** revert　**Migration and rollback:** 未推送子卡或文档可单独撤回。
**Security and privacy:** GC-07/11/13。　**Performance budget:** 见 FB-15。　**Estimated scope:** M
**Version increment:** N/A（家族子卡）　**Release boundary:** family child of REL-01　**C/D coverage from:** FB-04
**Granularity:** `type=implementation; axis=verify-release 归档成员核查、提取与原生架构检查; recovery=revert; complete=yes; self-contained=yes; AC=7/8; VER=3/8; landing=1; prod-files=1; scope=M; platforms=linux,macos,windows; deps=FB-30,DEP-FB-02; writeset=序列化于 FB-30; release=family child of REL-01; split-from=FB-19; exception=N/A`

### Task FB-31 verify-release 版本/帮助校验、七步顺序与原生复演

**Task type:** implementation　**Lifecycle / Acceptance:** done / complete　**Platform set:** linux,macos,windows
**Description:** verify-release 版本/帮助校验、七步顺序与原生复演。自 FB-23 拆出。
**Out of scope:** 限于本卡所列行为；产品后端归 DEFER。
**Current evidence:** 2026-12-11 17:07:32 UTC（基于 `SHA23=ae7eef9a3c5e808ed042d0ee91f9f0a79712bd42bdac544ff12149a6b7f8e873`）：继承同会话 `DEP-FB-02` 有效核验；`baseline.sh absent .github/workflows/release.yml` exit 0；`version_surface_sync` 4/4 PASS。由 Pi 在 `.github/workflows/release.yml` 的 `verify-release` 追加 `verify_version` 与 `verify_help` 完成精确 7 步链，重编 `aarch64-apple-darwin` release 并实测 `rel_guard.py version/help/verify/native` 全 PASS，同步更新 `docs/development/ci-and-release.md`（zh-CN）；`midway-verifier` 独立复验 `rel_guard.py version/help/verify/native`（含单文件 Mach-O 通过及 `extra.c`/`extra.txt` 拒绝）、17 项回归模式全 exit 0、`actionlint`（含 `shellcheck`）exit 0、`workflow_common.py` exit 0、`version_surface_sync` 4/4 PASS 及 `ci-and-release.md` 语义格式 PASS；`Cargo.lock` 留待 FB-04。2026-12-11 17:10:38 UTC：OpenCode & Hermes R1 双审均 PASS（0 P0 / 0 P1 / 0 P2），Claude Code 本地签名 + DCO 提交 `SHA31=fbd85a46557240192c0272fa1e787a2aa731f97a98aaace1175453511a3a9b22`（parent=`SHA23`、`family.sh child` PASS、不推送）。
**Dependencies:** FB-23,DEP-FB-02　**Full-suite trigger:** N/A（由 FB-04 承接）
**Acceptance criteria:**

- [x] AC-1 `verify_version` asserts native `--version == "midway ${GITHUB_REF_NAME#v}"`。
- [x] AC-2 `verify_help` asserts native `--help` exits `0`。
- [x] AC-3 `verify-release` exact 7-step list & order (`download -> integrity -> inspect_archive -> extract -> verify_arch -> verify_version -> verify_help`)。
- [x] AC-4 Local macOS live verification passes valid single-member Mach-O archive。
- [x] AC-5 Local macOS live verification rejects archive containing `extra.c`。
- [x] AC-6 Local macOS live verification rejects archive containing `extra.txt`。

**Verification:**

- [x] VER-1 [local:macos] `python3 "$checkdir/rel_guard.py" version`（AC-1）
- [x] VER-2 [local:macos] `python3 "$checkdir/rel_guard.py" help`（AC-2）
- [x] VER-3 [local:macos] `python3 "$checkdir/rel_guard.py" verify`（AC-3）
- [x] VER-4 [local:macos] `GITHUB_REF_NAME=v0.1.0 python3 "$checkdir/rel_guard.py" native`（AC-4..6）

#### 全局/公共 ER-04 门（不计入 G-03 卡特有上限）

依公共表执行适用门与 ER-06a 文档同步。本地签名后解锁后继；C/D 由 FB-04 汇聚。 开工预检 version_surface_sync，发生 bump 时前后各复核一次。
**Implementation write set:** 生产 `.github/workflows/release.yml`。随附 docs/development/ci-and-release.md；另含治理记账。
**Files likely touched:** 同写集。**行为落点:** `.github/workflows/release.yml`。
**Docs and compatibility impact:** docs/development/ci-and-release.md。本期不增加 Compose 执行或 GUI。
**Deliverables:** N/A。　**Release write set:** N/A。
**Rollback mode:** revert　**Migration and rollback:** 未推送子卡或文档可单独撤回。
**Security and privacy:** GC-07/11/13。　**Performance budget:** 见 FB-15。　**Estimated scope:** M
**Version increment:** N/A（家族子卡）　**Release boundary:** family child of REL-01　**C/D coverage from:** FB-04
**Granularity:** `type=implementation; axis=verify-release 版本/帮助校验、七步顺序与原生复演; recovery=revert; complete=yes; self-contained=yes; AC=6/8; VER=4/8; landing=1; prod-files=1; scope=M; platforms=linux,macos,windows; deps=FB-23,DEP-FB-02; writeset=序列化于 FB-23; release=family child of REL-01; split-from=FB-23; exception=N/A`

### Task FB-04 v0.1.0 基线发布验证

**Task type:** release　**Lifecycle / Acceptance:** done / complete　**Platform set:** linux,macos,windows
**Description:** 聚合 REL-01，DEP-FB-03 仅作上游参照。发布前准备 notes 草稿，发布点校验引导定值。PGP、DCO、临时安装、Release 状态与原生制品证据均归公共门。
**Out of scope:** 限于本卡所列行为；产品后端归 DEFER。
**Current evidence:** 2026-12-11 17:13:24 UTC（基于 `HEAD=SHA31`）：
- **17 笔家族子卡全长 64 位 SHA 链（`family.sh signatures` PASS、`family.sh chain` PASS、`baseline.sh absent Cargo.lock` PASS）：**
  `START_SHA=33bc6acaa980f3b0a23cc99741bd712c920639388e01f9665e4b16489e565abe` -> `SHA01=e6ffbc13e4877f09548a1cbed7c9699a8c9d3fec7f3c187a4a678d51ba1b12a1` -> `SHA09=58e76a71109518b2cf01c7a45eebdc0acfe1ae2b8716f85277cbc4df33615595` -> `SHA02=2b36c0c11ae93f072efbed6d236a2f7228ceb983efcaa960777981e38d55483d` -> `SHA03=37efb8349331d817808f379b5673e5ef410a32d209de047a5a0744e9341a325b` -> `SHA33=1272db39bea680a5484bc18df5d91a801c0a6214d8d5208c1b13b10ae67dbdad` -> `SHA18=cf1e322a16b34c53c08f46a8ea165d729d9b95607fb06b29de16a2b0671e72b5` -> `SHA21=0c50e7137251db258d413c094c61a015e207b627cfc598a82ea3cb5be76a721c` -> `SHA34=b515891e8d106abbb00004e67081b1f77f0f8ff4d7111c1d97cf641f05bea1d6` -> `SHA10=73533389fa5b716cf9bf66b6452e455da147309d8db5b92441026d32efcc03b4` -> `SHA35=0ba6a8532b1471f692a899c4b332309732be5acad95b77fc1a08396c6e04f6c2` -> `SHA28=f6b3e98228c744bdcc0116e8a0beef1e05a88fc9ff956fc91c7bd1acec346af6` -> `SHA22=08baaf8cf2920e5dbcd32ba8cd70876967e0bfeaa01979bcf8479ebcabd09dfd` -> `SHA29=fb243a32e9b987a2c7333612bd8e3fb4b8a7dcfc4070527bc05c0d04e8fbb3d0` -> `SHA19=342ddc94ad22fa5f586a6734a8ec8e98b38394bec235f6a6385def5a22a1e63b` -> `SHA30=12794f907604be661465b1c963b5fea033e86b51a5dd15a4583fd944147d0a38` -> `SHA23=ae7eef9a3c5e808ed042d0ee91f9f0a79712bd42bdac544ff12149a6b7f8e873` -> `SHA31=fbd85a46557240192c0272fa1e787a2aa731f97a98aaace1175453511a3a9b22`。
- **DEP-FB-02 实时复核：** `gh api repos/libra-tools/midway` 返回 `default_branch=main`、`visibility=public`、`admin/push/maintain=true`；Actions `enabled=true`、`allowed_actions=all`、`default_workflow_permissions=read`；远端 `tags=[]`、`releases=[]`、`actions/runs.total_count=0`，`origin/main` 位于 `START_SHA`。
- **midway-verifier C①–⑥ 完整门禁 & C⑦–⑨ 发布（`verify-fb04.md`、`publish-fb04.md`）：** 本地 20/20 与 4/4 通过，R1 双审 PASS；Claude Code 提交推送 `LOCAL_SHA=REMOTE_SHA=f3126947e4f941f559b678e0ca1fd3d3e10a9aebda3468fd8194ceca9706f310`；`c8_parity.sh` PASS（`entries=54`、`local=remote=87ffa3182a3529fe24bcc56d0aeb95c3b01ca3d97a2346b43f793692e11a1c21`）；`release.sh C9 0.1.0` 创建 `refs/tags/v0.1.0`（peel=`REMOTE_SHA`）与 Release `https://github.com/libra-tools/midway/releases/tag/v0.1.0`（正文含 `midway version`、`assets=0`）。
- **D 组远端失败记录与前滚解除（`blocked` → `in-progress` → `done`）：** `ci.yml` run `48835031762` 与 `release.yml` run `48835192530` 在 `actions/checkout@v4` 因 SHA-256 仓库检出失败后置 `blocked` 并保留 `v0.1.0` 不可变；经前滚修复 `FIX-01`（`v0.1.1`、`CI4` 4/4 全绿）与 `FIX-02`（`v0.1.2`、`2026-12-12 04:42:21 UTC` CI `48846006604` attempt 3 4/4 `success` + Release `48846168360` 6/6 `success`、`release.sh D 0.1.2` exit 0），继承与前滚阻塞全部解除，连同 `FB-01..FB-31`（17 张家族子卡）于 `2026-12-12 04:53:12 UTC` 同步收口为 `done / complete`。
**Dependencies:** FB-31,DEP-FB-02,FIX-01　**Full-suite trigger:** T-2（家族发布点）
**Acceptance criteria:**

- [x] AC-1 十七笔本地提交父链精确匹配。
- [x] AC-2 首发根版本恰为 0.1.0。
- [x] AC-3 首版 Release 说明登记离线版本命令。
- [x] AC-4 已发布 body 含 midway version（`v0.1.0` 不可变保留，`FIX-01`/`FIX-02` 已补齐 D 组全绿闭环）。

**Verification:**

- [x] VER-1 [local:macos] `bash "$checkdir/family.sh" chain`
- [x] VER-2 [local:macos] `python3 -c 'assert __import__("tomllib").load(open("Cargo.toml","rb"))["workspace"]["package"]["version"]=="0.1.0"'`
- [x] VER-3 [local:macos] `grep -Fq "midway version" "$NOTES_FILE"`
- [x] VER-4 [local:macos] `bash "$checkdir/release.sh" D`（`v0.1.0` 保留不可变；`FIX-02` `v0.1.2` `release.sh D 0.1.2` 于 `2026-12-12 04:41:31 UTC` 验证 exit 0）

#### 全局/公共 ER-04 门（不计入 G-03 卡特有上限）

依公共表执行适用门与 ER-06a 文档同步。本卡承担完整 C/D。 开工预检 version_surface_sync，发生 bump 时前后各复核一次。
**Implementation write set:** 生产 无。随附 docs/development/ci-and-release.md；另含治理记账。
**Files likely touched:** 同写集。**行为落点:** 无。
**Docs and compatibility impact:** 本计划记录聚合证据，GitHub Release 说明覆盖 v0.1.0 兼容基线；逐项核对 docs/development/ci-and-release.md。
**Deliverables:** N/A。　**Release write set:** Cargo.toml、Cargo.lock、release artifact v0.1.0。
**Rollback mode:** immutable-release　**Migration and rollback:** 参见逐版本降级表，保留不可变制品并以前滚版本修复。
**Security and privacy:** GC-07/11/13。　**Performance budget:** 见 FB-15。　**Estimated scope:** S
**Version increment:** N/A（首版 0.1.0）　**Release boundary:** family release point of REL-01　**C/D coverage from:** self
**Granularity:** `type=release; axis=v0.1.0 基线发布验证; recovery=immutable-release; complete=yes; self-contained=yes; AC=4/12; VER=4/12; landing=0; prod-files=0; scope=S; platforms=linux,macos,windows; deps=FB-31,DEP-FB-02,FIX-01; writeset=序列化于 FB-31; release=family release point of REL-01; split-from=N/A; exception=N/A`

### Task FIX-01 升级 actions/checkout@v6 与 semver 根版本测试（前滚修复 FB-04）

**Task type:** implementation　**Lifecycle / Acceptance:** done / complete　**Platform set:** linux,macos,windows
**Description:** 按 ER-10 / ER-02 响应 FB-04 `v0.1.0` 远端 `actions/checkout@v4` 检出 SHA-256 仓库失败：保留 `v0.1.0` 不可变记录，将 CI 与 Release 工作流的 `actions/checkout@v4` 升级为 `actions/checkout@v6`（含 PR #2439 SHA-256 初始化支持），同步更新 `docs/development/ci-and-release.md` 并在 `crates/midway-core/tests/paths_isolation.rs` 将根版本断言从固定 `"0.1.0"` 泛化为严格 semver + `CARGO_PKG_VERSION` 一致性校验，发版 `v0.1.1`。
**Out of scope:** 限于本卡所列工作流检出升级、semver 测试及对应文档更新；不改产品架构边界。
**Current evidence:** 2026-12-11 17:34:06 UTC：开机 `version_surface_sync` 4/4 PASS（`0.1.0`）、`libra status` 干净。由 Pi 按写集修改 `.github/workflows/ci.yml`、`.github/workflows/release.yml`、`docs/development/ci-and-release.md`、`crates/midway-core/tests/paths_isolation.rs`（`report-fix01-pi.md`），随后递增 `Cargo.toml` 至 `0.1.1` 并通过 `cargo build` 刷新 `Cargo.lock`，准备 `notes-v0.1.1.md`（含 `midway version`）。`midway-verifier` 独立运行 15/15 门禁全部 PASS（`verify-fix01.md`）：`Cargo.toml` 与 `cargo metadata` 版本均为 `0.1.1`、`version_surface_sync` 4/4 PASS、`cargo +nightly fmt --all -- --check` exit 0、`cargo clippy --workspace --all-targets -- -D warnings` exit 0、`panic_guard.py crates` exit 0、全量 `cargo nextest run --all --no-fail-fast --retries 2` 20/20 PASS（6 二进制、0 skipped、0 failed）、release 构建与 `--target aarch64-apple-darwin` 构建 exit 0、临时根目录 `cargo install --locked --path crates/midway-cli --root "$tmp"` 冒烟返回 `midway 0.1.1` 与 JSON `{"schema_version":"1","ok":true,"data":{"version":"0.1.1"}}`、`ci_guard.py` 6/6、`rel_guard.py` 20/20、`GITHUB_REF_NAME=v0.1.1 rel_guard.py native` PASS、`actionlint` 与 `workflow_common.py` PASS；协调员已同步更新 `ci-and-release.md` 本地示例命令与 `FIX-01` 段落。2026-12-11 17:43:44 UTC：OpenCode R1 FAIL（0/0/1：`plan-long.md:147` 概述）、Hermes R1 FAIL（0/1/0：`plan-20261210-foundation-bootstrap.md:204` 37 卡/666 卡对与 `plan-long.md:147`）；已按要求统一同步上述两处及主计划 `:3`/`:42-43` 为 37 卡（666 卡对）与 `v0.1.0..v0.1.16`。2026-12-11 17:45:47 UTC：OpenCode & Hermes R2 双审均 PASS（0 P0 / 0 P1 / 0 P2）。Claude Code 提交推送 9 文件至 `origin/main`（`LOCAL_SHA=REMOTE_SHA=ce2a93910374c05a062d4c2ee863802b24a9781ebf7bffc9ed063839d32d598c`，`c8_parity.sh` 54 entries PASS），并创建不可变 `v0.1.1` tag/Release（`release.sh C9/D 0.1.1` PASS）。远端 `ci.yml`（run `48839995969`）全部 4 个 job（`fmt-clippy` `150177040670`、`test (macos-latest)` `150177041118`、`test (windows-latest)` `150177041286`、`test (ubuntu-latest)` `150177041306`）均为 `completed / success`，证实 `actions/checkout@v6` 已修复 SHA-256 检出。`release.yml`（run `48840186509`）`release (ubuntu-latest)` `150177722884` `completed / success`，但 `release (windows-latest)` `150177722820` 在 `checksum` 步因 Git Bash 缺乏 `shasum` 失败（exit 127）；按 ER-10 / `immutable-release` 保留 `v0.1.1` 不变，先置 `blocked` 并由 `FIX-02`（`v0.1.2`）前滚修复。2026-12-12 04:42:21 UTC：`FIX-02`（`v0.1.2`）`CI4` 与 `Release`（含 Windows `checksum`/`integrity` 与 `verify-release`）全绿通过，本卡按 `blocked` → `in-progress` → `done` 完成解除阻塞并收口为 `done / complete`。
**Dependencies:** FB-04　**Full-suite trigger:** T-1 / T-2（独立发布）
**Acceptance criteria:**

- [x] AC-1 `.github/workflows/ci.yml` 全部 `checkout` 使用支持 SHA-256 仓库的 `actions/checkout@v6`。
- [x] AC-2 `.github/workflows/release.yml` 全部 `checkout` 使用支持 SHA-256 仓库的 `actions/checkout@v6`。
- [x] AC-3 `crates/midway-core/tests/paths_isolation.rs` `fn root()` 校验 `[workspace.package].version` 为严格 `X.Y.Z` semver 且等于 `CARGO_PKG_VERSION`。
- [x] AC-4 工作区版本递增为 `0.1.1`，`Cargo.lock` 同步刷新且 `version_surface_sync` 与隔离安装冒烟一致输出 `0.1.1`。
- [x] AC-5 `docs/development/ci-and-release.md`、`docs_check.py` 与计划台账同步升级说明、SHA-256 原由及 `v0.1.1..v0.1.16` 顺延口径。
- [x] AC-6 全部现有 `ci_guard.py`（6 项）、`rel_guard.py`（20 项 + `native`）、`actionlint` 与 `workflow_common.py` 保持全绿。

**Verification:**

- [x] VER-1 [local:macos] `for m in events style matrix shell version tests; do python3 "$checkdir/ci_guard.py" "$m"; done`（AC-1、6）
- [x] VER-2 [local:macos] `for m in events matrix pin build linux macos windows package_meta assets order needs verify_matrix download integrity inspect_archive extract arch version help verify; do python3 "$checkdir/rel_guard.py" "$m"; done && GITHUB_REF_NAME=v0.1.1 python3 "$checkdir/rel_guard.py" native`（AC-2、6）
- [x] VER-3 [local:macos] `(source .env.test && cargo nextest run --no-tests fail -p midway-core --test paths_isolation -E 'test(=root)' && cargo nextest run --no-tests fail -p midway --test version_surface_sync) 2>&1 | cat`（AC-3、4）
- [x] VER-4 [local:macos] `actionlint .github/workflows/ci.yml .github/workflows/release.yml && python3 "$checkdir/workflow_common.py" .github/workflows/ci.yml && python3 "$checkdir/workflow_common.py" .github/workflows/release.yml`（AC-1、2、6）
- [x] VER-5 [remote:linux,macos,windows] `ci.yml`（CI4）与 `v0.1.1` `release.yml`（TAG3 + VERIFY3）及 `bash "$checkdir/release.sh" D 0.1.1` 全绿（AC-1、2、4；`CI4` `48839995969` 4/4 `success`，`v0.1.1` `release` Windows `checksum` 缺 `shasum` 不可变保留，已由 `FIX-02` `v0.1.2` `48846168360` 6/6 全绿完成前滚修复）

#### 全局/公共 ER-04 门（不计入 G-03 卡特有上限）

依公共表执行适用门与 ER-06a 文档同步。本卡承担完整 C/D。 开工与 bump 前后复核 `version_surface_sync`。
**Implementation write set:** 生产 `.github/workflows/ci.yml`、`.github/workflows/release.yml`。随附 crates/midway-core/tests/paths_isolation.rs、docs/development/ci-and-release.md；另含治理记账。
**Files likely touched:** 同写集。**行为落点:** `.github/workflows/ci.yml`、`.github/workflows/release.yml`、`crates/midway-core/tests/paths_isolation.rs`。
**Docs and compatibility impact:** docs/development/ci-and-release.md、plan-20261210-foundation-bootstrap.md、plan-status.md、plan-long.md。本期不增加 Compose 执行或 GUI。
**Deliverables:** N/A。　**Release write set:** Cargo.toml、Cargo.lock、release artifact v0.1.1。
**Rollback mode:** immutable-release　**Migration and rollback:** 参见逐版本降级表，保留不可变制品并以前滚版本修复。
**Security and privacy:** GC-07/11/13。　**Performance budget:** 见 FB-15。　**Estimated scope:** S
**Version increment:** patch → v0.1.1　**Release boundary:** independent　**C/D coverage from:** self
**Granularity:** `type=implementation; axis=升级 actions/checkout@v6 与 semver 根版本测试（前滚修复 FB-04）; recovery=immutable-release; complete=yes; self-contained=yes; AC=6/8; VER=5/8; landing=2; prod-files=2; scope=S; platforms=linux,macos,windows; deps=FB-04; writeset=序列化于 FB-04; release=independent; split-from=N/A; exception=ER-10/ER-02 前滚修复`

### Task FIX-02 移植 Release checksum 与 integrity 至 Python hashlib（前滚修复 FIX-01）

**Task type:** implementation　**Lifecycle / Acceptance:** done / complete　**Platform set:** linux,macos,windows
**Description:** 按 ER-10 / ER-02 响应 `FIX-01` `v0.1.1` 远端 `release (windows-latest)` `checksum` 因缺乏 `shasum` 失败：保留 `v0.1.0`、`v0.1.1` 不可变记录，将 `.github/workflows/release.yml` 的 `checksum` 与 `integrity` 统一改用可移植 Python 探测（`PY=python3; python3 -c '' >/dev/null 2>&1 || PY=python`）与 `hashlib.file_digest` 生成/校验严格 ASCII LF `.sha256`；同步更新 `docs/development/ci-and-release.md`、`rel_guard.py`、`docs_check.py` 与计划台账，发版 `v0.1.2`。
**Out of scope:** 限于 `.github/workflows/release.yml` 的 `checksum`/`integrity`、版本递增与对应说明/守卫文档；不改产品代码边界。
**Current evidence:** 2026-12-11 18:08:41 UTC：开机预检 `version_surface_sync` 4/4 PASS（`0.1.1`）、`libra status` 干净；Pi 等 4 个 Rex 代理重置至新会话。由 Pi 按写集更新 `.github/workflows/release.yml`（`checksum` 与 `integrity`）与 `docs/development/ci-and-release.md`（`report-fix02-pi.md`），随后递增 `Cargo.toml` 至 `0.1.2` 并通过 `cargo build` 刷新 `Cargo.lock`，准备 `notes-v0.1.2.md`（含 `midway version`）。`midway-verifier` 独立运行 15/15 门禁全部 PASS（`verify-fix02.md`）：`Cargo.toml` 与 `cargo metadata` 版本均为 `0.1.2`、`version_surface_sync` 4/4 PASS、`cargo +nightly fmt --all -- --check` exit 0、`cargo clippy --workspace --all-targets -- -D warnings` exit 0、`panic_guard.py crates` exit 0、全量 `cargo nextest run --all --no-fail-fast --retries 2` 20/20 PASS（6 二进制、0 skipped、0 failed）、release 构建与 `--target aarch64-apple-darwin` 构建 exit 0、临时根目录 `cargo install --locked --path crates/midway-cli --root "$tmp"` 冒烟返回 `midway 0.1.2` 与 JSON `{"schema_version":"1","ok":true,"data":{"version":"0.1.2"}}`、`ci_guard.py` 6/6、`rel_guard.py` 22/22（含 `dry` 与 `GITHUB_REF_NAME=v0.1.2 native`）、真实 `checksum -> integrity` 108B ASCII LF 实测及 CRLF/篡改拒绝验证 PASS、`actionlint -shellcheck=/opt/homebrew/bin/shellcheck` 与 `workflow_common.py` PASS；协调员已同步更新 `rel_guard.py`、`docs_check.py`（`'0.1.17'`）、`plan-long.md`、`plan-status.md` 与本计划至 38 卡（703 卡对）/ `v0.1.0..v0.1.17`。2026-12-11 18:18:29 UTC：OpenCode & Hermes `FIX-02 R1` 双审均 PASS（0 P0 / 0 P1 / 0 P2：`review-fix02-opencode-r1.md`、`review-fix02-hermes-r1.md`），交由 Claude Code 提交推送 7 文件（`LOCAL_SHA=REMOTE_SHA=c4b265fdc008dcf620473f850e81046485e402b8a00adae187a28cc3c1b3e408`、`c8_parity.sh` 54 entries `local=remote=8a99c0a6d08783c4adbbb731960f1f975ea1184c57148e79ee2ae7b7c3ea55aa`）并创建 `v0.1.2` tag/Release（peel=`c4b265fd...`）。远端 D 组全绿证据：`release.yml` run `48846168360`（`push` `v0.1.2`、`headSha=c4b265fd...`）6/6 `success`（`release`: Windows `150199041255`、macOS `150199041856`、Linux `150199041942`；`verify-release`: Windows `150206314207`、macOS `150206314215`、Linux `150206314283`），`release.sh D 0.1.2` exit 0（6 份资产：`midway-v0.1.2-aarch64-apple-darwin.tar.gz` 373512B `.sha256` 108B、`midway-v0.1.2-x86_64-pc-windows-msvc.zip` 259180B `.sha256` 107B、`midway-v0.1.2-x86_64-unknown-linux-gnu.tar.gz` 433016B `.sha256` 112B）；`ci.yml` run `48846006604`（`push` `main`、`headSha=c4b265fd...`）经 `ER-10` 第 3 次重跑于 `2026-12-12 04:42:21 UTC` 取得 4/4 `success`（`fmt-clippy` `150496656662`、`test (ubuntu-latest)` `150496696412`、`test (windows-latest)` `150496656008`、`test (macos-latest)` `150496654817` @ `GitHub Actions 1000019383`）。
**Dependencies:** FIX-01　**Full-suite trigger:** T-1 / T-2（独立发布）
**Acceptance criteria:**

- [x] AC-1 `.github/workflows/release.yml` `release` 作业的 `checksum` 步改用 `PY=python3; python3 -c '' >/dev/null 2>&1 || PY=python` 与 `hashlib.file_digest` 输出严格 ASCII LF `<hex>  <ARCHIVE>\n`，不依赖 `shasum`。
- [x] AC-2 `.github/workflows/release.yml` `verify-release` 作业的 `integrity` 步同步使用该可移植 Python 选择逻辑与 `hashlib.file_digest` 校验路径安全、ASCII LF 与完整摘要。
- [x] AC-3 工作区版本递增为 `0.1.2`，`Cargo.lock` 同步刷新且 `version_surface_sync` 与隔离安装冒烟一致输出 `0.1.2`。
- [x] AC-4 `docs/development/ci-and-release.md`、`rel_guard.py`、`docs_check.py` 与计划台账同步说明、`v0.1.3..v0.1.17` 顺延与 38 卡 / 703 卡对口径。
- [x] AC-5 全部现有 `ci_guard.py`（6 项）、`rel_guard.py`（20 项基础 + `dry` + `native`，共 22 项）、`checksum -> integrity` 实测、`actionlint` 与 `workflow_common.py` 保持全绿。

**Verification:**

- [x] VER-1 [local:macos] `for m in events matrix pin build linux macos windows package_meta assets order needs verify_matrix download integrity inspect_archive extract arch version help verify dry; do python3 "$checkdir/rel_guard.py" "$m"; done && GITHUB_REF_NAME=v0.1.2 python3 "$checkdir/rel_guard.py" native` 与 `checksum -> integrity` ASCII LF / CRLF / 篡改拒绝实测（AC-1、2、4、5）
- [x] VER-2 [local:macos] `actionlint -shellcheck=/opt/homebrew/bin/shellcheck .github/workflows/ci.yml .github/workflows/release.yml && python3 "$checkdir/workflow_common.py" .github/workflows/release.yml && for m in events style matrix shell version tests; do python3 "$checkdir/ci_guard.py" "$m"; done`（AC-1、2、5）
- [x] VER-3 [local:macos] `(source .env.test && cargo nextest run --no-tests fail -p midway --test version_surface_sync) 2>&1 | cat` 与临时根 `cargo install --locked --path crates/midway-cli --root "$tmp"`（`0.1.2`）（AC-3）
- [x] VER-4 [remote:linux,macos,windows] `ci.yml`（CI4 4 jobs）与 `v0.1.2` `release.yml`（TAG3 + VERIFY3 共 6 jobs）及 `bash "$checkdir/release.sh" D 0.1.2` 全绿（AC-1..5）

#### 全局/公共 ER-04 门（不计入 G-03 卡特有上限）

依公共表执行适用门与 ER-06a 文档同步。本卡承担完整 C/D。 开工与 bump 前后复核 `version_surface_sync`。
**Implementation write set:** 生产 `.github/workflows/release.yml`。随附 docs/development/ci-and-release.md；另含治理记账。
**Files likely touched:** 同写集。**行为落点:** `.github/workflows/release.yml`。
**Docs and compatibility impact:** docs/development/ci-and-release.md、plan-20261210-foundation-bootstrap.md、plan-status.md、plan-long.md。本期不增加 Compose 执行或 GUI。
**Deliverables:** N/A。　**Release write set:** Cargo.toml、Cargo.lock、release artifact v0.1.2。
**Rollback mode:** immutable-release　**Migration and rollback:** 参见逐版本降级表，保留不可变制品并以前滚版本修复。
**Security and privacy:** GC-07/11/13。　**Performance budget:** 见 FB-15。　**Estimated scope:** S
**Version increment:** patch → v0.1.2　**Release boundary:** independent　**C/D coverage from:** self
**Granularity:** `type=implementation; axis=移植 Release checksum 与 integrity 至 Python hashlib（前滚修复 FIX-01）; recovery=immutable-release; complete=yes; self-contained=yes; AC=5/8; VER=4/8; landing=1; prod-files=1; scope=S; platforms=linux,macos,windows; deps=FIX-01; writeset=序列化于 FIX-01; release=independent; split-from=N/A; exception=ER-10/ER-02 前滚修复`

### Task FB-05 状态/配置 Schema 与核心加载逻辑

**Task type:** implementation　**Lifecycle / Acceptance:** done / complete　**Platform set:** linux,macos,windows
**Description:** 版本化状态与配置模型只作用于本用户控制面，不迁移镜像、容器或 VM 数据。 拆出 FB-11。
**Out of scope:** 限于本卡所列行为；产品后端归 DEFER。
**Current evidence:** 2026-12-12 04:53:12 UTC（基于 `HEAD=c4b265fdc008dcf620473f850e81046485e402b8a00adae187a28cc3c1b3e408`）：开工 `libra status --short --branch` 干净、`version_surface_sync` 4/4 PASS（`0.1.2`）。由 Codex 创建 `crates/midway-core/src/config/mod.rs`（`CONFIG_SCHEMA_VERSION=1`、`MidwayConfig`、`ConfigError` -> `MW-CFG-001`）、`crates/midway-core/src/state/mod.rs`（`STATE_SCHEMA_VERSION=1`、`MidwayState::new()`、`StateError` -> `MW-CFG-001`）、`crates/midway-core/tests/schema_load.rs`（5 用例）、`docs/development/architecture.md`（zh-CN 控制面架构基线）并更新 `crates/midway-core/src/lib.rs` 与 `tests/INDEX.md`（`report-fb05-codex.md`）。随后将 `Cargo.toml` 递增至 `0.1.3` 并通过 `cargo build` 刷新 `Cargo.lock`。`midway-verifier` 独立验证 8/8 门禁全部 PASS（`verify-fb05.md`）：`Cargo.toml` 为 `0.1.3`、`version_surface_sync` 4/4 PASS、`schema_load` 5 条精确过滤（`defaults`、`state`、`future`、`malformed`、`roundtrip`）逐一 exit 0、`panic_guard.py crates` exit 0、`cargo +nightly fmt --all --check` exit 0、`cargo clippy --all-targets --all-features -- -D warnings` exit 0、T-1 全量 `cargo nextest run --all --no-fail-fast --retries 2` 25/25 PASS（7 二进制、0 skipped、0 failed）、`cargo build --release` exit 0、临时根 `cargo install --locked --path crates/midway-cli --root "$tmp"` 冒烟返回 `midway 0.1.3` 与 `{"schema_version":"1","ok":true,"data":{"version":"0.1.3"}}`、`architecture.md` 与 `tests/INDEX.md` 表格及 13 处路径校验 PASS、`Cargo.lock` 仅刷新 `midway`/`midway-core` 至 `0.1.3`。R1 双审已由 OpenCode 与 Hermes 并行 PASS（0 P0 / 0 P1 / 0 P2：`review-fb05-opencode-r1.md`、`review-fb05-hermes-r1.md`）。2026-12-12 05:20:02Z 由 Claude Code 提交推送 11 文件（`LOCAL_SHA=REMOTE_SHA=dbb38cc431da0335d2acd989b9cf66b6e091d9ac37808da77ca04b027f948ff2`、带 DCO 与 PGP 签名、`c8_parity.sh` 60 entries `local=remote=f714c2a76ab89dc0129173adf1f52dd1d1730d025333806c40516d26d7a19703`）并创建 `v0.1.3` tag/Release（peel=`dbb38cc4...`，`publish-fb05.md`；`v0.1.0..v0.1.2` 不变）。远端 D 组全绿证据：`ci.yml` run `48935656490`（`push` `main`、`headSha=dbb38cc4...`）4/4 `success`（`fmt-clippy` `150508229542`、`test (windows-latest)` `150508229786`、`test (macos-latest)` `150508229855`、`test (ubuntu-latest)` `150508229858`）；`release.yml` run `48935850638`（`push` `v0.1.3`、`headSha=dbb38cc4...`）6/6 `success`（`release`: macOS `150508860112`、Windows `150508860321`、Linux `150508860330`；`verify-release`: Linux `150509332099`、Windows `150509332125`、macOS `150509332128`）；`release.sh D 0.1.3` exit 0，6 份资产验证完成（`midway-v0.1.3-aarch64-apple-darwin.tar.gz` 373462B `.sha256` 108B、`midway-v0.1.3-x86_64-pc-windows-msvc.zip` 259213B `.sha256` 107B、`midway-v0.1.3-x86_64-unknown-linux-gnu.tar.gz` 433708B `.sha256` 112B）。
**Dependencies:** FIX-02　**Full-suite trigger:** T-1（改变本卡工程契约）
**Acceptance criteria:**

- [x] AC-1 空配置生成规范默认值。
- [x] AC-2 新状态包含 schema 版本。
- [x] AC-3 未知 schema 版本被拒绝。
- [x] AC-4 结构错误映射 MW-CFG-001。
- [x] AC-5 有效配置序列化后语义不变。

**Verification:**

- [x] VER-1 [local:macos] `source .env.test && cargo nextest run --no-tests fail -p midway-core --test schema_load -E 'test(=defaults)'` (new)
- [x] VER-2 [local:macos] `source .env.test && cargo nextest run --no-tests fail -p midway-core --test schema_load -E 'test(=state)'` (new)
- [x] VER-3 [local:macos] `source .env.test && cargo nextest run --no-tests fail -p midway-core --test schema_load -E 'test(=future)'` (new)
- [x] VER-4 [local:macos] `source .env.test && cargo nextest run --no-tests fail -p midway-core --test schema_load -E 'test(=malformed)'` (new)
- [x] VER-5 [local:macos] `source .env.test && cargo nextest run --no-tests fail -p midway-core --test schema_load -E 'test(=roundtrip)'` (new)

#### 全局/公共 ER-04 门（不计入 G-03 卡特有上限）

依公共表执行适用门与 ER-06a 文档同步。本卡承担完整 C/D。 开工预检 version_surface_sync，发生 bump 时前后各复核一次。
**Implementation write set:** 生产 `crates/midway-core/src/config/mod.rs`、`crates/midway-core/src/state/mod.rs`、`crates/midway-core/src/lib.rs`。随附 docs/development/architecture.md、tests/INDEX.md、crates/midway-core/tests/schema_load.rs；另含治理记账。
**Files likely touched:** 同写集。**行为落点:** `crates/midway-core/src/config`、`crates/midway-core/src/state`。
**Docs and compatibility impact:** docs/development/architecture.md、tests/INDEX.md。本期不增加 Compose 执行或 GUI。
**Deliverables:** N/A。　**Release write set:** Cargo.toml、Cargo.lock、release artifact v0.1.3。
**Rollback mode:** immutable-release　**Migration and rollback:** 参见逐版本降级表，保留不可变制品并以前滚版本修复。
**Security and privacy:** GC-07/11/13。　**Performance budget:** 见 FB-15。　**Estimated scope:** M
**Version increment:** patch → v0.1.3　**Release boundary:** independent　**C/D coverage from:** self
**Granularity:** `type=implementation; axis=状态/配置 Schema 与核心加载逻辑; recovery=immutable-release; complete=yes; self-contained=yes; AC=5/8; VER=5/8; landing=2; prod-files=3; scope=M; platforms=linux,macos,windows; deps=FIX-02; writeset=序列化于 FIX-02; release=independent; split-from=N/A; exception=N/A`

### Task FB-11 跨平台目录解析、安全权限与 TOML 解析

**Task type:** implementation　**Lifecycle / Acceptance:** done / complete　**Platform set:** linux,macos,windows
**Description:** 仅消费 FB-05 的 schema；使用临时 HOME/XDG/APPDATA。平台特有路径分别用具名平台测试。 自 FB-05 拆出。
**Out of scope:** 限于本卡所列行为；产品后端归 DEFER。
**Current evidence:** 2026-12-12 05:38:54 UTC（基于 `HEAD=dbb38cc431da0335d2acd989b9cf66b6e091d9ac37808da77ca04b027f948ff2`）：开工前 `libra status --short --branch` 干净、`version_surface_sync` 4/4 PASS（`0.1.3`）；按已批复 `ER-02` 定点修订 `VER-5` 为 `test(=unsafe_perms)`。由 Codex 按写集实现 `crates/midway-core/Cargo.toml`（接入 `toml.workspace = true`）、`crates/midway-core/src/paths/mod.rs`（`ConfigPlatform`、`config_path`/`config_path_for_platform`/`config_root_for_platform` 及 Unix 目录/文件 `0o077`/符号链接/常规文件安全校验）、`crates/midway-core/src/config/mod.rs`、`crates/midway-core/src/config/toml.rs`（`parse_toml`/`load_toml`）、`crates/midway-core/tests/config_paths.rs`（7 项非 ignore 测试）、`docs/development/architecture.md`、`docs/error-codes.md`、`tests/INDEX.md`（`report-fb11-codex.md`）。协调员递增 `Cargo.toml` 至 `0.1.4` 并通过 `cargo build` 刷新 `Cargo.lock`（备妥 `notes-v0.1.4.md`）。`midway-verifier` 独立验证 10/10 门禁全部 PASS（`verify-fb11.md`）：`Cargo.toml` 与 `cargo metadata` 版本均 `0.1.4`、`version_surface_sync` 4/4 PASS、`config_paths` 7 条精确过滤（`explicit`、`mac_path`、`linux_path`、`windows_path`、`unsafe_perms`、`parse`、`invalid`）逐一 exit 0、无 `#[ignore]`/无函数级平台 `#[cfg]`/`std::env::set_var`、`x86_64-pc-windows-msvc` check & clippy 与 `x86_64-unknown-linux-gnu` check 均 exit 0、`panic_guard.py crates` exit 0、`cargo +nightly fmt --all --check` exit 0、`cargo clippy --all-targets --all-features -- -D warnings` exit 0、T-1 全量 `cargo nextest run --all --no-fail-fast --retries 2` 32/32 PASS（8 二进制、0 skipped、0 failed）、`cargo build --release` exit 0、临时根 `cargo install --locked --path crates/midway-cli --root "$tmp"` 冒烟返回 `midway 0.1.4` 与 `{"schema_version":"1","ok":true,"data":{"version":"0.1.4"}}`。R1 仅 `notes-v0.1.4.md:4` 措辞 1 P2，修正并登记 `FB-11 R1` 后 OpenCode & Hermes R2 双审均 PASS（0 P0 / 0 P1 / 0 P2：`review-fb11-opencode-r2.md`、`review-fb11-hermes-r2.md`）。2026-12-12 05:49:13Z 由 Claude Code 提交推送 13 文件（`LOCAL_SHA=REMOTE_SHA=9e47aa90081f3e156afd509777dec5e1b4fe28638569abae36ed5a2cd042b8a0`、带 DCO 与 PGP 签名、`c8_parity.sh` 62 entries `local=remote=f1e392d0fd5e6b2bfbf995c12a647d5f33099b27479cd6904cd71e35fcea804c`）并创建 `v0.1.4` tag/Release（peel=`9e47aa90...`，`publish-fb11.md`；`v0.1.0..v0.1.3` 不变）。远端 D 组全绿证据：`ci.yml` run `48938265463`（`push` `main`、`headSha=9e47aa90...`）4/4 `success`（`fmt-clippy` `150516755146`、`test (windows-latest)` `150516755354`、`test (ubuntu-latest)` `150516755406`、`test (macos-latest)` `150516755418`），已直接查验 `ubuntu-latest`（`150516755406`）含 `linux_path` 32/32 PASS 与 `windows-latest`（`150516755354`）含 `windows_path` 32/32 PASS；`release.yml` run `48938362253`（`push` `v0.1.4`、`headSha=9e47aa90...`）6/6 `success`（`release`: Linux `150517061487`、macOS `150517061768`、Windows `150517061798`；`verify-release`: macOS `150517636006`、Linux `150517636050`、Windows `150517636062`）；`release.sh D 0.1.4` exit 0，6 份资产验证完成（`midway-v0.1.4-aarch64-apple-darwin.tar.gz` 373507B `.sha256` 108B、`midway-v0.1.4-x86_64-pc-windows-msvc.zip` 259203B `.sha256` 107B、`midway-v0.1.4-x86_64-unknown-linux-gnu.tar.gz` 445345B `.sha256` 112B）。
**Dependencies:** FB-05　**Full-suite trigger:** T-1（改变本卡工程契约）
**Acceptance criteria:**

- [x] AC-1 显式配置路径优先。
- [x] AC-2 macOS 根目录按用户作用域解析。
- [x] AC-3 Linux 根目录遵循 XDG（Ubuntu `ci.yml` `150516755406` `linux_path` PASS）。
- [x] AC-4 Windows 用户配置根位于 APPDATA（Windows `ci.yml` `150516755354` `windows_path` PASS）。
- [x] AC-5 不安全配置权限被拒绝。
- [x] AC-6 有效 TOML 可读取。
- [x] AC-7 坏 TOML 返回 MW-CFG-001。

**Verification:**

- [x] VER-1 [local:macos] `source .env.test && cargo nextest run --no-tests fail -p midway-core --test config_paths -E 'test(=explicit)'` (new)
- [x] VER-2 [local:macos] `source .env.test && cargo nextest run --no-tests fail -p midway-core --test config_paths -E 'test(=mac_path)'` (new)
- [x] VER-3 [D:ci.yml/test/ubuntu-latest] `source .env.test && cargo nextest run --no-tests fail -p midway-core --test config_paths -E 'test(=linux_path)'` (new)
- [x] VER-4 [D:ci.yml/test/windows-latest] `source .env.test && cargo nextest run --no-tests fail -p midway-core --test config_paths -E 'test(=windows_path)'` (new)
- [x] VER-5 [local:macos] `source .env.test && cargo nextest run --no-tests fail -p midway-core --test config_paths -E 'test(=unsafe_perms)'` (new)
- [x] VER-6 [local:macos] `source .env.test && cargo nextest run --no-tests fail -p midway-core --test config_paths -E 'test(=parse)'` (new)
- [x] VER-7 [local:macos] `source .env.test && cargo nextest run --no-tests fail -p midway-core --test config_paths -E 'test(=invalid)'` (new)

#### 全局/公共 ER-04 门（不计入 G-03 卡特有上限）

依公共表执行适用门与 ER-06a 文档同步。本卡承担完整 C/D。 开工预检 version_surface_sync，发生 bump 时前后各复核一次。
**Implementation write set:** 生产 `crates/midway-core/src/config/toml.rs`、`crates/midway-core/src/config/mod.rs`、`crates/midway-core/src/paths/mod.rs`、`crates/midway-core/Cargo.toml`。随附 docs/development/architecture.md、docs/error-codes.md、tests/INDEX.md、crates/midway-core/tests/config_paths.rs；另含治理记账。
**Files likely touched:** 同写集。**行为落点:** `crates/midway-core/src/config`、`crates/midway-core/src/paths`。
**Docs and compatibility impact:** docs/development/architecture.md、docs/error-codes.md、tests/INDEX.md。本期不增加 Compose 执行或 GUI。
**Deliverables:** N/A。　**Release write set:** Cargo.toml、Cargo.lock、release artifact v0.1.4。
**Rollback mode:** immutable-release　**Migration and rollback:** 参见逐版本降级表，保留不可变制品并以前滚版本修复。
**Security and privacy:** GC-07/11/13。　**Performance budget:** 见 FB-15。　**Estimated scope:** M
**Version increment:** patch → v0.1.4　**Release boundary:** independent　**C/D coverage from:** self
**Granularity:** `type=implementation; axis=跨平台目录解析、安全权限与 TOML 解析; recovery=immutable-release; complete=yes; self-contained=yes; AC=7/8; VER=7/8; landing=2; prod-files=4; scope=M; platforms=linux,macos,windows; deps=FB-05; writeset=序列化于 FB-05; release=independent; split-from=FB-05; exception=N/A`

### Task FB-06 Unix UDS 本地 IPC 传输层

**Task type:** implementation　**Lifecycle / Acceptance:** done / complete　**Platform set:** linux,macos
**Description:** 只交付 cfg(unix) 的传输，不引入 Windows 实现。按运行时原生可用性分别在 Linux/macOS 执行。 拆出 FB-16,FB-12。
**Out of scope:** 限于本卡所列行为；产品后端归 DEFER。
**Current evidence:** 2026-12-12 06:20:08 UTC（基于 `HEAD=9e47aa90081f3e156afd509777dec5e1b4fe28638569abae36ed5a2cd042b8a0`）：开工前 `libra status --short --branch` 干净、`version_surface_sync` 4/4 PASS（`0.1.4`）。由 Pi 按写集创建 `crates/midway-daemon`（`Cargo.toml`、`src/lib.rs`、`src/transport/mod.rs`、`src/transport/unix.rs`、`tests/uds.rs` 8 用例 `#![cfg(unix)]`）与 `docs/development/ipc-protocol.md` 并更新根 `Cargo.toml`（接入 `crates/midway-daemon` 与离线 `libc = "0.2.191"`）及 `tests/INDEX.md`（`report-fb06-pi.md`）。协调员递增 `Cargo.toml` 至 `0.1.5` 并通过 `cargo build` 刷新 `Cargo.lock`（备妥 `notes-v0.1.5.md`）。`midway-verifier` 首次复核发现 `unix.rs` 重复绑定未处理 `EADDRINUSE` (`AddrInUse`)；协调员已修复 `AlreadyExists | AddrInUse -> MW-IPC-005` 并在 `mac_mode`/`linux_mode` 补充重复绑定冲突及 `0600` 保留断言。随后 `midway-verifier` 独立重验 11/11 门禁全部 PASS（`verify-fb06.md`）：`Cargo.toml` 与 `cargo metadata` 三包均为 `0.1.5`、`version_surface_sync` 4/4 PASS、`uds` 6 条 macOS 过滤（`mac_mode`、`mac_same`、`mac_other`、`mac_unknown`、`long_path`、`no_tcp`）逐一 exit 0、`/tmp` 链接 `libmidway_daemon.rlib` 重复绑定探针返回 `MW-IPC-005`、`panic_guard.py crates` exit 0、`cargo +nightly fmt --all --check` exit 0、`cargo clippy --all-targets --all-features -- -D warnings` exit 0、`x86_64-pc-windows-msvc` 与 `x86_64-unknown-linux-gnu` 的 `check` & `clippy` 均 exit 0、T-1 全量 `cargo nextest run --all --no-fail-fast --retries 2` 38/38 PASS（10 二进制、0 skipped、0 failed）、`cargo build --release` exit 0、临时根 `cargo install --locked --path crates/midway-cli --root "$tmp"` 冒烟返回 `midway 0.1.5` 与 `{"schema_version":"1","ok":true,"data":{"version":"0.1.5"}}`。R1 双审已由 OpenCode 与 Hermes 并行 PASS（0 P0 / 0 P1 / 0 P2：`review-fb06-opencode-r1.md`、`review-fb06-hermes-r1.md`）。2026-12-12 06:29:04Z 由 Claude Code 提交推送 12 文件（`LOCAL_SHA=REMOTE_SHA=4071a6ce30c9d2be34725dc5f236147bfd0cc5ce7fa766b24de0500699d449fc`、带 DCO 与 PGP 签名、`c8_parity.sh` 72 entries `local=remote=3acba4dc222580657d61dc6ef2ea66fe92ef453fc811b68b3c61ce0975594f7b`）并创建 `v0.1.5` tag/Release（peel=`4071a6ce...`，`release.sh D 0.1.5` exit 0，`publish-fb06.md`；`v0.1.0..v0.1.4` 不变）。远端 D 组全绿证据：`ci.yml` run `48941796056`（`push` `main`、`headSha=4071a6ce...`）4/4 `success`（`fmt-clippy` `150528309276`、`test (ubuntu-latest)` `150528309578`、`test (macos-latest)` `150528309592`、`test (windows-latest)` `150528309599`），已直接查验 `ubuntu-latest`（`150528309578`）日志 36/36 PASS（含 `midway-daemon::uds linux_mode` 与 `linux_peer`）；`release.yml` run `48941909424`（`push` `v0.1.5`、`headSha=4071a6ce...`）6/6 `success`（`release`: macOS `150528660446`、Ubuntu `150528660685`、Windows `150528660717`；`verify-release`: Windows `150529271363`、Ubuntu `150529271366`、macOS `150529271412`）；`gh release view v0.1.5` 确认 6 份资产上传并核验通过（`midway-v0.1.5-aarch64-apple-darwin.tar.gz` 373516B `sha256:8daacd00...` & `.sha256` 108B、`midway-v0.1.5-x86_64-pc-windows-msvc.zip` 259211B `sha256:bf4849e1...` & `.sha256` 107B、`midway-v0.1.5-x86_64-unknown-linux-gnu.tar.gz` 445336B `sha256:667174bc...` & `.sha256` 112B）。
**Dependencies:** FB-11　**Full-suite trigger:** T-1（改变本卡工程契约）
**Acceptance criteria:**

- [x] AC-1 macOS socket 权限为 0600。
- [x] AC-2 LOCAL_PEERCRED 同用户获准。
- [x] AC-3 异用户被拒绝。
- [x] AC-4 未知对端身份返回 MW-IPC-005。
- [x] AC-5 Linux socket 权限为 0600（Ubuntu `ci.yml` `150528309578` `linux_mode` PASS）。
- [x] AC-6 SO_PEERCRED 同用户获准（Ubuntu `ci.yml` `150528309578` `linux_peer` PASS）。
- [x] AC-7 超长 socket 路径返回 MW-CFG-002。
- [x] AC-8 创建 TCP listener 数为零。

**Verification:**

- [x] VER-1 [local:macos] `source .env.test && cargo nextest run --no-tests fail -p midway-daemon --test uds -E 'test(=mac_mode)'` (new)
- [x] VER-2 [local:macos] `source .env.test && cargo nextest run --no-tests fail -p midway-daemon --test uds -E 'test(=mac_same)'` (new)
- [x] VER-3 [local:macos] `source .env.test && cargo nextest run --no-tests fail -p midway-daemon --test uds -E 'test(=mac_other)'` (new)
- [x] VER-4 [local:macos] `source .env.test && cargo nextest run --no-tests fail -p midway-daemon --test uds -E 'test(=mac_unknown)'` (new)
- [x] VER-5 [D:ci.yml/test/ubuntu-latest] `source .env.test && cargo nextest run --no-tests fail -p midway-daemon --test uds -E 'test(=linux_mode)'` (new)
- [x] VER-6 [D:ci.yml/test/ubuntu-latest] `source .env.test && cargo nextest run --no-tests fail -p midway-daemon --test uds -E 'test(=linux_peer)'` (new)
- [x] VER-7 [local:macos] `source .env.test && cargo nextest run --no-tests fail -p midway-daemon --test uds -E 'test(=long_path)'` (new)
- [x] VER-8 [local:macos] `source .env.test && cargo nextest run --no-tests fail -p midway-daemon --test uds -E 'test(=no_tcp)'` (new)

#### 全局/公共 ER-04 门（不计入 G-03 卡特有上限）

依公共表执行适用门与 ER-06a 文档同步。本卡承担完整 C/D。 开工预检 version_surface_sync，发生 bump 时前后各复核一次。
**Implementation write set:** 生产 `Cargo.toml`、`crates/midway-daemon/Cargo.toml`、`crates/midway-daemon/src/lib.rs`、`crates/midway-daemon/src/transport/mod.rs`、`crates/midway-daemon/src/transport/unix.rs`。随附 docs/development/ipc-protocol.md、tests/INDEX.md、crates/midway-daemon/tests/uds.rs；另含治理记账。
**Files likely touched:** 同写集。**行为落点:** `Cargo.toml`、`crates/midway-daemon/src/transport`。
**Docs and compatibility impact:** docs/development/ipc-protocol.md、tests/INDEX.md。本期不增加 Compose 执行或 GUI。
**Deliverables:** N/A。　**Release write set:** Cargo.toml、Cargo.lock、release artifact v0.1.5。
**Rollback mode:** immutable-release　**Migration and rollback:** 参见逐版本降级表，保留不可变制品并以前滚版本修复。
**Security and privacy:** GC-07/11/13。　**Performance budget:** 见 FB-15。　**Estimated scope:** M
**Version increment:** patch → v0.1.5　**Release boundary:** independent　**C/D coverage from:** self
**Granularity:** `type=implementation; axis=Unix UDS 本地 IPC 传输层; recovery=immutable-release; complete=yes; self-contained=yes; AC=8/8; VER=8/8; landing=2; prod-files=5; scope=M; platforms=linux,macos; deps=FB-11; writeset=序列化于 FB-11; release=independent; split-from=N/A; exception=N/A`

### Task FB-16 Windows Named Pipe 传输与 DACL 校验

**Task type:** implementation　**Lifecycle / Acceptance:** done / complete　**Platform set:** windows
**Description:** 只注册 cfg(windows) 后端。创建时传入 SECURITY_ATTRIBUTES，从真实句柄用 GetSecurityInfo 核对 owner/DACL，再执行实际连接与拒绝测试。 自 FB-06 拆出。
**Out of scope:** 限于本卡所列行为；产品后端归 DEFER。
**Current evidence:** 2026-12-12 07:10:53 UTC（基于 `HEAD=4071a6ce30c9d2be34725dc5f236147bfd0cc5ce7fa766b24de0500699d449fc`）：开工前 `libra status --short --branch` 干净、`version_surface_sync` 4/4 PASS（`0.1.5`）。由 Kimi Code 按写集更新 `crates/midway-daemon/Cargo.toml`（仅在 `[target.'cfg(windows)'.dependencies]` 接入离线 `windows-sys 0.61.2`）、`crates/midway-daemon/src/transport/mod.rs`、`docs/development/ipc-protocol.md`、`tests/INDEX.md` 并新建 `crates/midway-daemon/src/transport/windows.rs` 与 `crates/midway-daemon/tests/named_pipe.rs`（`#![cfg(windows)]` 六用例：`owner`、`dacl`、`connect`、`other`、`roundtrip`、`local`）（`report-fb16-kimi.md`）。协调员清理 `/tmp/midway-fb16-*`，递增根 `Cargo.toml` 至 `0.1.6` 并通过 `cargo build` 刷新 `Cargo.lock`（备妥 `notes-v0.1.6.md`）。`midway-verifier` 独立验证 10/10 门禁全部 PASS（`verify-fb16.md`）：`Cargo.toml` 与 `cargo metadata` 三包均为 `0.1.6`（`windows-sys` 未写入根 `Cargo.toml`）、精确 8 文件写集、`.env.test` 未修改、`version_surface_sync` 4/4 PASS、`x86_64-pc-windows-msvc` 与 `x86_64-unknown-linux-gnu` 的 `check --all-targets` 及 `clippy --all-targets -- -D warnings` 均 exit 0、`windows.rs`/`named_pipe.rs` 四项 Win32 约束与零 `TcpListener`/`AF_INET`/`AF_INET6` 源码审计 PASS、`panic_guard.py crates` exit 0、`cargo +nightly fmt --all --check` exit 0、`cargo clippy --all-targets --all-features -- -D warnings` exit 0、T-1 全量 `cargo nextest run --all --no-fail-fast --retries 2` 38/38 PASS（11 二进制、0 skipped、0 failed）、`cargo build --release` exit 0、临时根 `cargo install --locked --path crates/midway-cli --root "$tmp"` 冒烟返回 `midway 0.1.6` 与 `{"schema_version":"1","ok":true,"data":{"version":"0.1.6"}}`。R1 双审已由 OpenCode 与 Hermes 并行 PASS（0 P0 / 0 P1 / 0 P2：`review-fb16-opencode-r1.md`、`review-fb16-hermes-r1.md`）。2026-12-12 07:11:59Z 由 Claude Code 提交推送 11 文件（`LOCAL_SHA=REMOTE_SHA=b3ed59083dcf34f86ddfa19b306472c7c234d2108ab80496c76a07e487a451be`、带 DCO 与 PGP 签名、`c8_parity.sh` 74 entries `local=remote=ef07f8876bb0b4dbeb26d787f0c1ef356292a326dbb57e794b88269c367121a1`）并创建 `v0.1.6` tag/Release（peel=`b3ed5908...`，`publish-fb16.md`；`v0.1.0..v0.1.5` 不变）。远端 D 组全绿证据：`ci.yml` run `48945678050`（`push` `main`、`headSha=b3ed5908...`）4/4 `success`（`test (macos-latest)` `150540812457`、`fmt-clippy` `150540812712`、`test (ubuntu-latest)` `150540812726`、`test (windows-latest)` `150540812753`），已直接查验 `windows-latest`（`150540812753`）日志 38/38 PASS（`midway-daemon::named_pipe` 六用例 `connect`、`dacl`、`local`、`other`、`owner`、`roundtrip` 全部原生 PASS）；`release.yml` run `48945781485`（`push` `v0.1.6`、`headSha=b3ed5908...`）6/6 `success`（`release`: Windows `150541153423`、Ubuntu `150541153737`、macOS `150541153753`；`verify-release`: Ubuntu `150541638459`、Windows `150541638466`、macOS `150541638492`）；`release.sh D 0.1.6` exit 0，6 份资产验证完成（`midway-v0.1.6-aarch64-apple-darwin.tar.gz` 373496B `sha256:3fcb316c...` & `.sha256` 108B、`midway-v0.1.6-x86_64-pc-windows-msvc.zip` 259198B `sha256:5c9c9f9c...` & `.sha256` 107B、`midway-v0.1.6-x86_64-unknown-linux-gnu.tar.gz` 445343B `sha256:6039dea7...` & `.sha256` 112B）。
**Dependencies:** FB-06　**Full-suite trigger:** T-1（改变本卡工程契约）
**Acceptance criteria:**

- [x] AC-1 真实管道 owner SID 等于当前用户（Windows `ci.yml` `150540812753` `owner` PASS）。
- [x] AC-2 生效 DACL 等于 owner-only 授权表（Windows `ci.yml` `150540812753` `dacl` PASS）。
- [x] AC-3 owner 实连成功（Windows `ci.yml` `150540812753` `connect` PASS）。
- [x] AC-4 不同 SID 访问被拒（Windows `ci.yml` `150540812753` `other` PASS）。
- [x] AC-5 原生管道消息可往返（Windows `ci.yml` `150540812753` `roundtrip` PASS）。
- [x] AC-6 远程管道连接被拒绝（Windows `ci.yml` `150540812753` `local` PASS）。

**Verification:**

- [x] VER-1 [D:ci.yml/test/windows-latest] `source .env.test && cargo nextest run --no-tests fail -p midway-daemon --test named_pipe -E 'test(=owner)'` (new)
- [x] VER-2 [D:ci.yml/test/windows-latest] `source .env.test && cargo nextest run --no-tests fail -p midway-daemon --test named_pipe -E 'test(=dacl)'` (new)
- [x] VER-3 [D:ci.yml/test/windows-latest] `source .env.test && cargo nextest run --no-tests fail -p midway-daemon --test named_pipe -E 'test(=connect)'` (new)
- [x] VER-4 [D:ci.yml/test/windows-latest] `source .env.test && cargo nextest run --no-tests fail -p midway-daemon --test named_pipe -E 'test(=other)'` (new)
- [x] VER-5 [D:ci.yml/test/windows-latest] `source .env.test && cargo nextest run --no-tests fail -p midway-daemon --test named_pipe -E 'test(=roundtrip)'` (new)
- [x] VER-6 [D:ci.yml/test/windows-latest] `source .env.test && cargo nextest run --no-tests fail -p midway-daemon --test named_pipe -E 'test(=local)'` (new)

#### 全局/公共 ER-04 门（不计入 G-03 卡特有上限）

依公共表执行适用门与 ER-06a 文档同步。本卡承担完整 C/D。 开工预检 version_surface_sync，发生 bump 时前后各复核一次。
**Implementation write set:** 生产 `crates/midway-daemon/src/transport/mod.rs`、`crates/midway-daemon/src/transport/windows.rs`、`crates/midway-daemon/Cargo.toml`。随附 docs/development/ipc-protocol.md、tests/INDEX.md、crates/midway-daemon/tests/named_pipe.rs；另含治理记账。
**Files likely touched:** 同写集。**行为落点:** `crates/midway-daemon/src/transport`、`crates/midway-daemon/Cargo.toml`。
**Docs and compatibility impact:** docs/development/ipc-protocol.md、tests/INDEX.md。本期不增加 Compose 执行或 GUI。
**Deliverables:** N/A。　**Release write set:** Cargo.toml、Cargo.lock、release artifact v0.1.6。
**Rollback mode:** immutable-release　**Migration and rollback:** 参见逐版本降级表，保留不可变制品并以前滚版本修复。
**Security and privacy:** GC-07/11/13。　**Performance budget:** 见 FB-15。　**Estimated scope:** M
**Version increment:** patch → v0.1.6　**Release boundary:** independent　**C/D coverage from:** self
**Granularity:** `type=implementation; axis=Windows Named Pipe 传输与 DACL 校验; recovery=immutable-release; complete=yes; self-contained=yes; AC=6/8; VER=6/8; landing=2; prod-files=3; scope=M; platforms=windows; deps=FB-06; writeset=序列化于 FB-06; release=independent; split-from=FB-06; exception=N/A`

### Task FB-24 IPC 信封编解码与边界

**Task type:** implementation　**Lifecycle / Acceptance:** done / complete　**Platform set:** linux,macos,windows
**Description:** IPC 信封编解码与边界。自 FB-12 拆出。拆出 FB-36。
**Out of scope:** 限于本卡所列行为；产品后端归 DEFER。
**Current evidence:** 2026-12-12 07:36:48 UTC（基于 `HEAD=b3ed59083dcf34f86ddfa19b306472c7c234d2108ab80496c76a07e487a451be`）：开工前 `libra status --short --branch` 干净、`version_surface_sync` 4/4 PASS（`0.1.6`）。由 Grok 4.7 按写集新建 `crates/midway-ipc`（`Cargo.toml`、`src/lib.rs`、`src/codec.rs`、`tests/codec_envelope.rs` 7 项非 ignore/非平台隔离顶层用例），接入根 `Cargo.toml`（仅 `midway-ipc -> midway-core` 无环 DAG）并更新 `docs/development/ipc-protocol.md` 与 `tests/INDEX.md`（`report-fb24-grok.md`）。协调员递增根 `Cargo.toml` 至 `0.1.7` 并通过 `cargo build` 刷新 `Cargo.lock`，修正 `notes-v0.1.7.md` 第 7 行措辞使仅陈述已验证工作。`midway-verifier` 独立验证 10/10 门禁全部 PASS（`verify-fb24.md`）：四包均 `0.1.7`、精确 8 文件写集、`.env.test` clean、`version_surface_sync` 4/4 PASS、`codec_envelope` 7 条精确过滤（`envelope`、`bound_reject`、`bound_prealloc`、`depth`、`mac_roundtrip`、`linux_roundtrip`、`windows_roundtrip`）逐一 exit 0、89/93 字节夹具与 `MAX_FRAME_BYTES=1_048_576`/`MAX_JSON_DEPTH=32`/预分配零调用/`Deserializer::end()`/固定 `MidwayError` 描述/保留 `payload.version: u32`（不在编解码层生成 `MW-IPC-001`）源码审计 PASS、`x86_64-pc-windows-msvc` 与 `x86_64-unknown-linux-gnu` 的 `check --all-targets` 及 `clippy --all-targets -- -D warnings` 均 exit 0、`panic_guard.py crates` exit 0、`cargo +nightly fmt --all --check` exit 0、host `clippy` exit 0、T-1 全量 `cargo nextest run --all --no-fail-fast --retries 2` 45/45 PASS（13 二进制、0 skipped、0 failed）、`cargo build --release` exit 0、临时根 `cargo install --locked --path crates/midway-cli --root "$tmp"` 冒烟返回 `midway 0.1.7` 与 `{"schema_version":"1","ok":true,"data":{"version":"0.1.7"}}`。R1 双审已由 OpenCode 与 Hermes 并行 PASS（0 P0 / 0 P1 / 0 P2：`review-fb24-opencode-r1.md`、`review-fb24-hermes-r1.md`）。2026-12-12T07:37Z 由 Claude Code 提交推送 11 文件（`LOCAL_SHA=REMOTE_SHA=50df8ab713757e4b1dca9f7b942dfca24968827078fcca2196b3fa252d229cc8`、带 DCO 与 PGP 签名、`c8_parity.sh` 81 entries `local=remote=31ce49c704604902259fd67d65a7bc09ff284d2a86156fbb4d1698e301c89238`）并创建 `v0.1.7` tag/Release（peel=`50df8ab7...`，`publish-fb24.md`；`v0.1.0..v0.1.6` 不变）。远端 D 组全绿证据：`ci.yml` run `48947974997`（`push` `main`、`headSha=50df8ab7...`）4/4 `success`（`test (ubuntu-latest)` `150548211935`、`test (windows-latest)` `150548212100`、`fmt-clippy` `150548212178`、`test (macos-latest)` `150548212330`），已直接查验 `ubuntu-latest`（`150548211935`）43/43 PASS（含 `linux_roundtrip`）及 `windows-latest`（`150548212100`）45/45 PASS（含 `windows_roundtrip`）；`release.yml` run `48948080641`（`push` `v0.1.7`、`headSha=50df8ab7...`）6/6 `success`（`release`: macOS `150548555358`、Ubuntu `150548555554`、Windows `150548555631`；`verify-release`: Windows `150549065126`、Ubuntu `150549065189`、macOS `150549065198`）；`release.sh D 0.1.7` exit 0，6 份资产验证完成（`midway-v0.1.7-aarch64-apple-darwin.tar.gz` 373513B `sha256:5647b5ea...` & `.sha256` 108B、`midway-v0.1.7-x86_64-pc-windows-msvc.zip` 259204B `sha256:ca494e0a...` & `.sha256` 107B、`midway-v0.1.7-x86_64-unknown-linux-gnu.tar.gz` 445337B `sha256:4a3e0b6b...` & `.sha256` 112B）。
**Dependencies:** FB-16　**Full-suite trigger:** T-1（改变本卡工程契约）
**Acceptance criteria:**

- [x] AC-1 线协议信封的编解码结果与冻结的字节夹具一致。
- [x] AC-2 长度前缀超过 1 MiB（1_048_576 字节）时返回有类型的 IpcCodec 错误。
- [x] AC-3 超限前缀在分配载荷缓冲区前被拒绝（以载荷分配次数为零取证）。
- [x] AC-4 JSON 嵌套深度超过限制时返回有类型的 IpcCodec 错误。
- [x] AC-5 macOS 编解码往返测试退出 0。
- [x] AC-6 Linux 编解码往返测试退出 0（Ubuntu `ci.yml` `150548211935` `linux_roundtrip` PASS）。
- [x] AC-7 Windows 编解码往返测试退出 0（Windows `ci.yml` `150548212100` `windows_roundtrip` PASS）。

**Verification:**

- [x] VER-1 [local:macos] `source .env.test && cargo nextest run --no-tests fail -p midway-ipc --test codec_envelope -E 'test(=envelope)'` (new)
- [x] VER-2 [local:macos] `source .env.test && cargo nextest run --no-tests fail -p midway-ipc --test codec_envelope -E 'test(=bound_reject)'` (new)
- [x] VER-3 [local:macos] `source .env.test && cargo nextest run --no-tests fail -p midway-ipc --test codec_envelope -E 'test(=bound_prealloc)'` (new)
- [x] VER-4 [local:macos] `source .env.test && cargo nextest run --no-tests fail -p midway-ipc --test codec_envelope -E 'test(=depth)'` (new)
- [x] VER-5 [local:macos] `source .env.test && cargo nextest run --no-tests fail -p midway-ipc --test codec_envelope -E 'test(=mac_roundtrip)'` (new)
- [x] VER-6 [D:ci.yml/test/ubuntu-latest] `source .env.test && cargo nextest run --no-tests fail -p midway-ipc --test codec_envelope -E 'test(=linux_roundtrip)'` (new)
- [x] VER-7 [D:ci.yml/test/windows-latest] `source .env.test && cargo nextest run --no-tests fail -p midway-ipc --test codec_envelope -E 'test(=windows_roundtrip)'` (new)

#### 全局/公共 ER-04 门（不计入 G-03 卡特有上限）

依公共表执行适用门与 ER-06a 文档同步。本卡承担完整 C/D。 开工预检 version_surface_sync，发生 bump 时前后各复核一次。
**Implementation write set:** 生产 `Cargo.toml`、`crates/midway-ipc/Cargo.toml`、`crates/midway-ipc/src/lib.rs`、`crates/midway-ipc/src/codec.rs`。随附 docs/development/ipc-protocol.md、tests/INDEX.md、crates/midway-ipc/tests/codec_envelope.rs；另含治理记账。
**Files likely touched:** 同写集。**行为落点:** `Cargo.toml`、`crates/midway-ipc/src/codec.rs`。
**Docs and compatibility impact:** docs/development/ipc-protocol.md、tests/INDEX.md。本期不增加 Compose 执行或 GUI。
**Deliverables:** N/A。　**Release write set:** Cargo.toml、Cargo.lock、release artifact v0.1.7。
**Rollback mode:** immutable-release　**Migration and rollback:** 参见逐版本降级表，保留不可变制品并以前滚版本修复。
**Security and privacy:** GC-07/11/13。　**Performance budget:** 见 FB-15。　**Estimated scope:** M
**Version increment:** patch → v0.1.7　**Release boundary:** independent　**C/D coverage from:** self
**Granularity:** `type=implementation; axis=IPC 信封编解码与边界; recovery=immutable-release; complete=yes; self-contained=yes; AC=7/8; VER=7/8; landing=2; prod-files=4; scope=M; platforms=linux,macos,windows; deps=FB-16; writeset=序列化于 FB-16; release=independent; split-from=FB-12; exception=N/A`

### Task FB-36 IPC 畸形输入拒绝

**Task type:** implementation　**Lifecycle / Acceptance:** done / complete　**Platform set:** linux,macos,windows
**Description:** IPC 畸形输入拒绝。自 FB-24 拆出。
**Out of scope:** 限于本卡所列行为；产品后端归 DEFER。
**Current evidence:** 2026-12-12 08:32:13 UTC（闭环提交 `dd28cbd3dffbecf7d3c3aaf39f75917eebd6bfe527fb8794eac0c74003a069b7`，版本 `v0.1.8`，C⑧ parity 82/82 树根 `d7cf7b8357ad4f9754a12b419c79dcd37172fbbb92b19e53c421cdda8aa4c845`）：本地由 Codex 完善 `crates/midway-ipc/src/codec.rs`（`ensure_json_depth` 在顶层容器闭合 `depth == 0` 时停扫）与 `crates/midway-ipc/tests/codec_malformed.rs` 5 项测试，`midway-verifier` 10/10 PASS（50/50 nextest）及 OpenCode / Hermes R1 双审 0/0/0 PASS；Claude Code 推送后三端 D 组全绿：`CI` `48949423157` 4/4 `success`（`fmt-clippy` `150552834965`、`test (windows-latest)` `150552835025` 50/50 PASS 含 5/5 `codec_malformed`、`test (ubuntu-latest)` `150552835052` 48/48 PASS 含 5/5 `codec_malformed`、`test (macos-latest)` `150552835078`）、`Release` `48949534887` 6/6 `success`（`150553189078`、`150553189300`、`150553189467`、`150553546181`、`150553546185`、`150553546222`）、Release `v0.1.8` 六资产核验通过（`373507`/`108`/`259196`/`107`/`445331`/`112` 字节）且 `release.sh D 0.1.8` exit 0（`v0.1.0..v0.1.7` 保持不可变）。
**Dependencies:** FB-24　**Full-suite trigger:** T-1（改变本卡工程契约）
**Acceptance criteria:**

- [x] AC-1 Truncated frame returns typed `IpcCodec` error。
- [x] AC-2 Invalid UTF-8 returns typed `IpcCodec` error。
- [x] AC-3 Malformed JSON returns typed `IpcCodec` error。
- [x] AC-4 Unknown schema/version returns typed `IpcCodec` error。
- [x] AC-5 Trailing garbage bytes return typed `IpcCodec` error。

**Verification:**

- [x] VER-1 [local:macos] `source .env.test && cargo nextest run --no-tests fail -p midway-ipc --test codec_malformed -E 'test(=truncated)'` (new)
- [x] VER-2 [local:macos] `source .env.test && cargo nextest run --no-tests fail -p midway-ipc --test codec_malformed -E 'test(=invalid_utf8)'` (new)
- [x] VER-3 [local:macos] `source .env.test && cargo nextest run --no-tests fail -p midway-ipc --test codec_malformed -E 'test(=invalid_json)'` (new)
- [x] VER-4 [local:macos] `source .env.test && cargo nextest run --no-tests fail -p midway-ipc --test codec_malformed -E 'test(=unknown_schema)'` (new)
- [x] VER-5 [local:macos] `source .env.test && cargo nextest run --no-tests fail -p midway-ipc --test codec_malformed -E 'test(=trailing_bytes)'` (new)

#### 全局/公共 ER-04 门（不计入 G-03 卡特有上限）

依公共表执行适用门与 ER-06a 文档同步。本卡承担完整 C/D。 开工预检 version_surface_sync，发生 bump 时前后各复核一次。
**Implementation write set:** 生产 `crates/midway-ipc/src/codec.rs`。随附 crates/midway-ipc/tests/codec_malformed.rs、docs/development/ipc-protocol.md、tests/INDEX.md；另含治理记账。
**Files likely touched:** 同写集。**行为落点:** `crates/midway-ipc/src/codec.rs`。
**Docs and compatibility impact:** docs/development/ipc-protocol.md、tests/INDEX.md。本期不增加 Compose 执行或 GUI。
**Deliverables:** N/A。　**Release write set:** Cargo.toml、Cargo.lock、release artifact v0.1.8。
**Rollback mode:** immutable-release　**Migration and rollback:** 参见逐版本降级表，保留不可变制品并以前滚版本修复。
**Security and privacy:** GC-07/11/13。　**Performance budget:** 见 FB-15。　**Estimated scope:** M
**Version increment:** patch → v0.1.8　**Release boundary:** independent　**C/D coverage from:** self
**Granularity:** `type=implementation; axis=IPC 畸形输入拒绝; recovery=immutable-release; complete=yes; self-contained=yes; AC=5/8; VER=5/8; landing=1; prod-files=1; scope=M; platforms=linux,macos,windows; deps=FB-24; writeset=序列化于 FB-24; release=independent; split-from=FB-24; exception=N/A`

### Task FB-12 Daemon 请求分派与版本协商

**Task type:** implementation　**Lifecycle / Acceptance:** done / complete　**Platform set:** linux,macos,windows
**Description:** Daemon 请求分派与版本协商。自 FB-06 拆出。拆出 FB-24、FB-32、FB-17。
**Out of scope:** 限于本卡所列行为；产品后端归 DEFER。
**Current evidence:** 2026-12-12 12:29:34 UTC：R3 双审 `0/0/0 PASS` 后由 Claude Code `-s -S` 提交并推送（`REMOTE_SHA=dcd32575dfa7ff9371426148615bf6d01761bc409411a9624bdc8e35219d329b`，tree `9e63e935...` 84 项，`c8_parity.sh` exit 0，`publish-fb12.md`）；`ci.yml` `48973362194` 4/4 `success`（`fmt-clippy` `150629051172`、`test (macos-latest)` `150629051026` 56/56、`test (windows-latest)` `150629050770` 57/57 含 `shutdown_before_read_submission` 与 6/6 `daemon_dispatch`、`test (ubuntu-latest)` `150629051032` 54/54 含 6/6 `daemon_dispatch`）；`release.yml` `48973501676` 6/6 `success`（`release` `150629476657`/`150629476957`/`150629477177` + `verify-release` `150630004531`/`150630004562`/`150630004574`），Release `v0.1.9`（`479449040`）6 资产全绿（`373507`/`108`/`259202`/`107`/`445319`/`112` bytes），`release.sh D 0.1.9` exit 0。已收口 `done / complete`。
**Dependencies:** FB-36　**Full-suite trigger:** T-1（改变本卡工程契约）
**Acceptance criteria:**

- [x] AC-1 Hello 请求路由至 Hello 处理器。
- [x] AC-2 Status 请求返回就绪状态。
- [x] AC-3 兼容版本协商选中版本 1。
- [x] AC-4 不支持的版本返回 MW-IPC-001。
- [x] AC-5 不兼容响应报告支持区间 [1,1]。
- [x] AC-6 并发客户端响应返回各自请求方。

**Verification:**

- [x] VER-1 [local:macos] `source .env.test && cargo nextest run --no-tests fail -p midway-daemon --test daemon_dispatch -E 'test(=hello)'` (new)
- [x] VER-2 [local:macos] `source .env.test && cargo nextest run --no-tests fail -p midway-daemon --test daemon_dispatch -E 'test(=status)'` (new)
- [x] VER-3 [local:macos] `source .env.test && cargo nextest run --no-tests fail -p midway-daemon --test daemon_dispatch -E 'test(=negotiated)'` (new)
- [x] VER-4 [local:macos] `source .env.test && cargo nextest run --no-tests fail -p midway-daemon --test daemon_dispatch -E 'test(=unsupported)'` (new)
- [x] VER-5 [local:macos] `source .env.test && cargo nextest run --no-tests fail -p midway-daemon --test daemon_dispatch -E 'test(=range)'` (new)
- [x] VER-6 [local:macos] `source .env.test && cargo nextest run --no-tests fail -p midway-daemon --test daemon_dispatch -E 'test(=concurrent)'` (new)

#### 全局/公共 ER-04 门（不计入 G-03 卡特有上限）

依公共表执行适用门与 ER-06a 文档同步。本卡承担完整 C/D。 开工预检 version_surface_sync，发生 bump 时前后各复核一次。
**Implementation write set:** 生产 `crates/midway-daemon/src/server.rs`、`crates/midway-daemon/Cargo.toml`、`crates/midway-daemon/src/lib.rs`。随附 docs/development/ipc-protocol.md、docs/error-codes.md、tests/INDEX.md、crates/midway-daemon/tests/daemon_dispatch.rs；另含治理记账。
**Files likely touched:** 同写集。**行为落点:** `crates/midway-daemon/src/server`、`crates/midway-daemon/Cargo.toml`。
**Docs and compatibility impact:** docs/development/ipc-protocol.md、docs/error-codes.md、tests/INDEX.md。本期不增加 Compose 执行或 GUI。
**Deliverables:** N/A。　**Release write set:** Cargo.toml、Cargo.lock、release artifact v0.1.9。
**Rollback mode:** immutable-release　**Migration and rollback:** 参见逐版本降级表，保留不可变制品并以前滚版本修复。
**Security and privacy:** GC-07/11/13。　**Performance budget:** 见 FB-15。　**Estimated scope:** M
**Version increment:** patch → v0.1.9　**Release boundary:** independent　**C/D coverage from:** self
**Granularity:** `type=implementation; axis=Daemon 请求分派与版本协商; recovery=immutable-release; complete=yes; self-contained=yes; AC=6/8; VER=6/8; landing=2; prod-files=3; scope=M; platforms=linux,macos,windows; deps=FB-36; writeset=序列化于 FB-36; release=independent; split-from=FB-06; exception=N/A`

### Task FB-32 Daemon 事件广播与滞后通知

**Task type:** implementation　**Lifecycle / Acceptance:** done / complete　**Platform set:** linux,macos,windows
**Description:** Daemon 事件广播与滞后通知。自 FB-12 拆出。
**Out of scope:** 限于本卡所列行为；产品后端归 DEFER。
**Current evidence:** 2026-12-12 13:28:19 UTC：R1 双审 `0/0/0 PASS` 后由 Claude Code `-s -S` 提交并推送（`REMOTE_SHA=a77298975f0ae9c58ab3a62e0a03768725f92d9680962a39f3e1a0d39ee047c3`，tree `ccdd4df6...` 86 项，`c8_parity.sh` exit 0，`publish-fb32.md`）；`ci.yml` `48976447430` 4/4 `success`（`fmt-clippy` `150638902521`、`test (macos-latest)` `150638902596` 61/61、`test (windows-latest)` `150638902519` 62/62、`test (ubuntu-latest)` `150638902311` 59/59，三端 `daemon_events` 5/5 全过）；`release.yml` `48976597767` 6/6 `success`（`release` `150639377300`/`150639377387`/`150639377400` + `verify-release` `150639802386`/`150639802408`/`150639802417`），Release `v0.1.10` 6 资产全绿（`373507`/`109`/`259199`/`108`/`445310`/`113` bytes），`release.sh D 0.1.10` exit 0。已收口 `done / complete`。
**Dependencies:** FB-12　**Full-suite trigger:** T-1（改变本卡工程契约）
**Acceptance criteria:**

- [x] AC-1 订阅注册成功。
- [x] AC-2 广播顺序与事件序号一致。
- [x] AC-3 事件环最多保留 256 项。
- [x] AC-4 订阅落后时收到 Lagged。
- [x] AC-5 退订后的发布操作在测试时限内完成。

**Verification:**

- [x] VER-1 [local:macos] `source .env.test && cargo nextest run --no-tests fail -p midway-daemon --test daemon_events -E 'test(=subscribe)'` (new)
- [x] VER-2 [local:macos] `source .env.test && cargo nextest run --no-tests fail -p midway-daemon --test daemon_events -E 'test(=ordered)'` (new)
- [x] VER-3 [local:macos] `source .env.test && cargo nextest run --no-tests fail -p midway-daemon --test daemon_events -E 'test(=capacity)'` (new)
- [x] VER-4 [local:macos] `source .env.test && cargo nextest run --no-tests fail -p midway-daemon --test daemon_events -E 'test(=lagged)'` (new)
- [x] VER-5 [local:macos] `source .env.test && cargo nextest run --no-tests fail -p midway-daemon --test daemon_events -E 'test(=unsubscribe)'` (new)

#### 全局/公共 ER-04 门（不计入 G-03 卡特有上限）

依公共表执行适用门与 ER-06a 文档同步。本卡承担完整 C/D。 开工预检 version_surface_sync，发生 bump 时前后各复核一次。
**Implementation write set:** 生产 `crates/midway-daemon/src/lib.rs`、`crates/midway-daemon/src/events.rs`。随附 docs/development/ipc-protocol.md、docs/error-codes.md、tests/INDEX.md、crates/midway-daemon/tests/daemon_events.rs；另含治理记账。
**Files likely touched:** 同写集。**行为落点:** `crates/midway-daemon/src/lib.rs`、`crates/midway-daemon/src/events.rs`。
**Docs and compatibility impact:** docs/development/ipc-protocol.md、docs/error-codes.md、tests/INDEX.md。本期不增加 Compose 执行或 GUI。
**Deliverables:** N/A。　**Release write set:** Cargo.toml、Cargo.lock、release artifact v0.1.10。
**Rollback mode:** immutable-release　**Migration and rollback:** 参见逐版本降级表，保留不可变制品并以前滚版本修复。
**Security and privacy:** GC-07/11/13。　**Performance budget:** 见 FB-15。　**Estimated scope:** M
**Version increment:** patch → v0.1.10　**Release boundary:** independent　**C/D coverage from:** self
**Granularity:** `type=implementation; axis=Daemon 事件广播与滞后通知; recovery=immutable-release; complete=yes; self-contained=yes; AC=5/8; VER=5/8; landing=2; prod-files=2; scope=M; platforms=linux,macos,windows; deps=FB-12; writeset=序列化于 FB-12; release=independent; split-from=FB-12; exception=N/A`

### Task FB-17 Daemon PID/Socket 生命周期与陈旧恢复

**Task type:** implementation　**Lifecycle / Acceptance:** done / complete　**Platform set:** linux,macos,windows
**Description:** 在持有实例锁时同时比对 PID 与启动身份。Windows 对应句柄在结束时释放；禁止删除其他用户资源。 自 FB-12 拆出。
**Out of scope:** 限于本卡所列行为；产品后端归 DEFER。
**Current evidence:** 2026-12-12 14:24:32 UTC：R1 双审 `0/0/0 PASS` 后由 Claude Code `-s -S` 提交并推送（`REMOTE_SHA=477b305dcb08a5330c53afcebe4f2ab197b68db01edd936ed653b6d7840db96a`，tree `3c384344...` 89 项，`c8_parity.sh` exit 0，`publish-fb17.md`）；`ci.yml` `48981934804` 4/4 `success`（`fmt-clippy` `150656584669`、`test (macos-latest)` `150656584918` 67/67、`test (windows-latest)` `150656584904` 68/68、`test (ubuntu-latest)` `150656584891` 65/65，三端 `daemon_lifecycle` 6/6 全过）；`release.yml` `48982084513` 6/6 `success`（`release` `150657051669`/`150657051881`/`150657051955` + `verify-release` `150657519045`/`150657519048`/`150657519082`），Release `v0.1.11` 6 资产全绿（`373505`/`109`/`259193`/`108`/`445321`/`113` bytes），`release.sh D 0.1.11` exit 0。已收口 `done / complete`。
**Dependencies:** FB-32　**Full-suite trigger:** T-1（改变本卡工程契约）
**Acceptance criteria:**

- [x] AC-1 正常退出删除自有 PID 文件。
- [x] AC-2 Unix 正常退出释放 UDS。
- [x] AC-3 死实例的端点可接管。
- [x] AC-4 正在运行时二次启动返回 MW-IPC-005。
- [x] AC-5 冲突后原端点身份保持不变。
- [x] AC-6 PID 重用时拒绝误清理。

**Verification:**

- [x] VER-1 [local:macos] `source .env.test && cargo nextest run --no-tests fail -p midway-daemon --test daemon_lifecycle -E 'test(=pid)'` (new)
- [x] VER-2 [local:macos] `source .env.test && cargo nextest run --no-tests fail -p midway-daemon --test daemon_lifecycle -E 'test(=socket)'` (new)
- [x] VER-3 [local:macos] `source .env.test && cargo nextest run --no-tests fail -p midway-daemon --test daemon_lifecycle -E 'test(=stale)'` (new)
- [x] VER-4 [local:macos] `source .env.test && cargo nextest run --no-tests fail -p midway-daemon --test daemon_lifecycle -E 'test(=conflict)'` (new)
- [x] VER-5 [local:macos] `source .env.test && cargo nextest run --no-tests fail -p midway-daemon --test daemon_lifecycle -E 'test(=identity)'` (new)
- [x] VER-6 [local:macos] `source .env.test && cargo nextest run --no-tests fail -p midway-daemon --test daemon_lifecycle -E 'test(=reuse)'` (new)

#### 全局/公共 ER-04 门（不计入 G-03 卡特有上限）

依公共表执行适用门与 ER-06a 文档同步。本卡承担完整 C/D。 开工预检 version_surface_sync，发生 bump 时前后各复核一次。
**Implementation write set:** 生产 `crates/midway-daemon/src/lifecycle/mod.rs`、`crates/midway-daemon/src/server.rs`、`crates/midway-daemon/src/lib.rs`。随附 docs/development/ipc-protocol.md、tests/INDEX.md、crates/midway-daemon/tests/daemon_lifecycle.rs；另含治理记账。
**Files likely touched:** 同写集。**行为落点:** `crates/midway-daemon/src/lifecycle`、`crates/midway-daemon/src/server`。
**Docs and compatibility impact:** docs/development/ipc-protocol.md、tests/INDEX.md。本期不增加 Compose 执行或 GUI。
**Deliverables:** N/A。　**Release write set:** Cargo.toml、Cargo.lock、release artifact v0.1.11。
**Rollback mode:** immutable-release　**Migration and rollback:** 参见逐版本降级表，保留不可变制品并以前滚版本修复。
**Security and privacy:** GC-07/11/13。　**Performance budget:** 见 FB-15。　**Estimated scope:** M
**Version increment:** patch → v0.1.11　**Release boundary:** independent　**C/D coverage from:** self
**Granularity:** `type=implementation; axis=Daemon PID/Socket 生命周期与陈旧恢复; recovery=immutable-release; complete=yes; self-contained=yes; AC=6/8; VER=6/8; landing=2; prod-files=3; scope=M; platforms=linux,macos,windows; deps=FB-32; writeset=序列化于 FB-32; release=independent; split-from=FB-12; exception=N/A`

### Task FB-14 midway daemon serve 子命令与接线

**Task type:** implementation　**Lifecycle / Acceptance:** done / complete　**Platform set:** linux,macos,windows
**Description:** 将 daemon 现有启动与回收机制接入实际二进制；退出码统一格式归 FB-20。 自 FB-07 拆出。
**Out of scope:** 限于本卡所列行为；产品后端归 DEFER。
**Current evidence:** 2026-12-12 14:39:26 UTC（基于 `HEAD=477b305dcb08a5330c53afcebe4f2ab197b68db01edd936ed653b6d7840db96a`）：开工前 `libra status --short --branch` 干净、`version_surface_sync` 4/4 PASS（`0.1.11`）。由 Pi（`Max think:high`）交付 `crates/midway-cli/Cargo.toml`（新增 `midway-daemon` 与 `ctrlc` `termination` 特性，保持包名 `midway`）、`crates/midway-cli/src/main.rs`、`crates/midway-cli/src/cmd/mod.rs`（可扩展 `DaemonCommand::Serve`）、`crates/midway-cli/src/cmd/daemon.rs`（绑定前隔离/TOML 校验、`EventBroker` 挂载、`wait_ready` 后输出单行就绪态、condvar+`ctrlc` 无轮询关闭与退出码映射）、`crates/midway-cli/tests/cli_daemon_serve.rs`（5 项无门控顶层测试：`ready`/`hello`/`term`/`config`/`cleanup`）及 `docs/commands/daemon.md` 与 `tests/INDEX.md`（`report-fb14-pi.md` 全量 72/72 PASS）。协调员递增根 `Cargo.toml` 至 `0.1.12` 并刷新 `Cargo.lock`（备妥 `notes-v0.1.12.md`）。`midway-verifier` 独立验证 10/10 门禁全过（`verify-fb14.md`）；OpenCode & Hermes R1 独立双审均 `0/0/0 PASS`。2026-12-12 14:42:32 UTC：Claude Code `-s -S` 提交推送 12 文件至 `origin/main`（`LOCAL_SHA=REMOTE_SHA=51d3d4289d9c8379241fbda346dfa6b207252b4d1ad529596c77ad1d973104ed`，tree `478eb639...` 93 项，`c8_parity.sh` exit 0，`publish-fb14.md`），创建 `v0.1.12` tag/Release（peel=`51d3d428...`）。远端 `release.yml` `48986924271` 6/6 `success`（`release`: Ubuntu `150672425262`、Windows `150672425544`、macOS `150672425604`；`verify-release`: macOS `150673004276`、Windows `150673004277`、Ubuntu `150673004319`），6 资产已发布（`670933`/`109`/`535629`/`108`/`757488`/`113` bytes）；`ci.yml` `48986777170` `fmt-clippy`（`150671966133`）、`test (ubuntu-latest)`（`150671965828`，70/70）与 `test (macos-latest)`（`150671966184`，72/72）均为 `success`，仅 `test (windows-latest)`（`150671966010`，68/73）中 5 项 `cli_daemon_serve` 测试因 ConPTY 下 `GetConsoleWindow().is_null()` 误触发 `AllocConsole()` 失败，依 `immutable-release` 保留 `v0.1.12` 不变并暂置 `blocked`；经 `FIX-03`（`v0.1.13`，`b24c320f...`、`CI` `49098574164` 4/4 含 `windows-latest` `151031207020` `73/73` 含全部 5 项 `cli_daemon_serve` PASS + `Release` `49098939111` 6/6 `success`）完成前滚修复并解除阻塞，按 `blocked → in-progress → done / complete` 收口。
**Dependencies:** FB-17　**Full-suite trigger:** T-1（改变本卡工程契约）
**Acceptance criteria:**

- [x] AC-1 用户命令可建立隔离端点。
- [x] AC-2 外部客户端获得 Hello 响应。
- [x] AC-3 SIGTERM 后进程退出 0。
- [x] AC-4 坏配置返回配置错误。
- [x] AC-5 服务退出后用户端点释放。

**Verification:**

- [x] VER-1 [local:macos] `source .env.test && cargo nextest run --no-tests fail -p midway --test cli_daemon_serve -E 'test(=ready)'` (new)
- [x] VER-2 [local:macos] `source .env.test && cargo nextest run --no-tests fail -p midway --test cli_daemon_serve -E 'test(=hello)'` (new)
- [x] VER-3 [local:macos] `source .env.test && cargo nextest run --no-tests fail -p midway --test cli_daemon_serve -E 'test(=term)'` (new)
- [x] VER-4 [local:macos] `source .env.test && cargo nextest run --no-tests fail -p midway --test cli_daemon_serve -E 'test(=config)'` (new)
- [x] VER-5 [local:macos] `source .env.test && cargo nextest run --no-tests fail -p midway --test cli_daemon_serve -E 'test(=cleanup)'` (new)

#### 全局/公共 ER-04 门（不计入 G-03 卡特有上限）

依公共表执行适用门与 ER-06a 文档同步。本卡承担完整 C/D。 开工预检 version_surface_sync，发生 bump 时前后各复核一次。
**Implementation write set:** 生产 `crates/midway-cli/src/cmd/daemon.rs`、`crates/midway-cli/src/cmd/mod.rs`、`crates/midway-cli/src/main.rs`、`crates/midway-cli/Cargo.toml`。随附 docs/commands/daemon.md、tests/INDEX.md、crates/midway-cli/tests/cli_daemon_serve.rs；另含治理记账。
**Files likely touched:** 同写集。**行为落点:** `crates/midway-cli/src/cmd`、`crates/midway-cli/src/main.rs`。
**Docs and compatibility impact:** docs/commands/daemon.md、tests/INDEX.md。本期不增加 Compose 执行或 GUI。
**Deliverables:** N/A。　**Release write set:** Cargo.toml、Cargo.lock、release artifact v0.1.12。
**Rollback mode:** immutable-release　**Migration and rollback:** 参见逐版本降级表，保留不可变制品并以前滚版本修复。
**Security and privacy:** GC-07/11/13。　**Performance budget:** 见 FB-15。　**Estimated scope:** M
**Version increment:** patch → v0.1.12　**Release boundary:** independent　**C/D coverage from:** self
**Granularity:** `type=implementation; axis=midway daemon serve 子命令与接线; recovery=immutable-release; complete=yes; self-contained=yes; AC=5/8; VER=5/8; landing=2; prod-files=4; scope=M; platforms=linux,macos,windows; deps=FB-17; writeset=序列化于 FB-17; release=independent; split-from=FB-07; exception=N/A`

### Task FIX-03 修复 Windows ConPTY 下 cli_daemon_serve 控制台检测（前滚修复 FB-14）

**Task type:** implementation　**Lifecycle / Acceptance:** done / complete　**Platform set:** linux,macos,windows
**Description:** 按 ER-10 / ER-02 响应 `FB-14` `v0.1.12` 远端 `test (windows-latest)` `cli_daemon_serve` 五项测试全部因 ConPTY 下 `AllocConsole()` 失败退出：`v0.1.12` 保留不可变，将 `crates/midway-cli/tests/cli_daemon_serve.rs` 中的 `prepare_console()` 从 `GetConsoleWindow().is_null()` 改为 `GetConsoleProcessList` 检测是否已绑定控制台，并在 `AllocConsole()` 返回 `ERROR_ACCESS_DENIED` 时继续安装 `SetConsoleCtrlHandler`；保持 `CREATE_NEW_PROCESS_GROUP` 与信号流不变、不修改生产代码，同步计划/台账至 39 卡 / 741 卡对 / `v0.1.0..v0.1.18`，发版 `v0.1.13`。
**Out of scope:** 限于 `crates/midway-cli/tests/cli_daemon_serve.rs` 控制台绑定检测、版本递增、`notes-v0.1.13.md` 与对应计划/台账；不改生产源码边界。
**Current evidence:** 2026-12-13 10:34:18 UTC：OpenCode & Hermes 经 R1/R2 收敛后于 R3 独立双审均获 `0/0/0 PASS`（`review-fix03-opencode-r3.md`、`review-fix03-hermes-r3.md`），由 Claude Code `-s -S` 提交并推送 6 文件至 `origin/main`（`LOCAL_SHA=REMOTE_SHA=b24c320f8aca0819bff44c1e0c1e9506bde4c0381073024186c5e076201d782a`，`entries=93`，`local=remote=b92630f1e06eab9d89e98676143387149846f972db552c4876952f04fdbd4626`，`c8_parity.sh` exit 0，`publish-fix03.md`），创建 `v0.1.13` tag/Release（peel=`b24c320f...`）。远端 D 组全绿证据：`ci.yml` run `49098574164`（`push` `main`、`headSha=b24c320f...`）4/4 `success`（`fmt-clippy` `151031202826`、`test (ubuntu-latest)` `151031202998` 70/70、`test (macos-latest)` `151031203055` 72/72、`test (windows-latest)` `151031207020` **73/73 PASS** 含全部 5 项 `cli_daemon_serve` `cleanup`/`config`/`hello`/`ready`/`term` 原生通过）；`release.yml` run `49098939111`（`push` `v0.1.13`、`headSha=b24c320f...`）6/6 `success`（`release`: macOS `151032367057`、Ubuntu `151032367216`、Windows `151032367240`；`verify-release`: Ubuntu `151033148605`、Windows `151033148615`、macOS `151033148618`），`release.sh D 0.1.13` exit 0（6 份资产：`midway-v0.1.13-aarch64-apple-darwin.tar.gz` `670924`B `.sha256` `109`B、`midway-v0.1.13-x86_64-pc-windows-msvc.zip` `535577`B `.sha256` `108`B、`midway-v0.1.13-x86_64-unknown-linux-gnu.tar.gz` `757912`B `.sha256` `113`B），`v0.1.0..v0.1.12` 均未改动；已同步解除 `FB-14` 阻塞并双双收口 `done / complete`。
**Dependencies:** FB-14　**Full-suite trigger:** T-1 / T-2（独立发布）
**Acceptance criteria:**

- [x] AC-1 `crates/midway-cli/tests/cli_daemon_serve.rs` `prepare_console()` 改用 `GetConsoleProcessList` 判定是否已绑定控制台并在 `ERROR_ACCESS_DENIED` 下继续注册 `SetConsoleCtrlHandler`，保留 `CREATE_NEW_PROCESS_GROUP` 且不改生产源码。
- [x] AC-2 工作区版本递增为 `0.1.13`，`Cargo.lock` 同步刷新，且 `version_surface_sync` 与隔离试装一致输出 `0.1.13`。
- [x] AC-3 计划与台账（`plan-20261210-foundation-bootstrap.md`、`plan-status.md`、`plan-long.md` 及 `docs_check.py`）同步至 39 卡 / 741 卡对 / `v0.1.0..v0.1.18`（`FB-07..FB-25` 顺延至 `v0.1.14..v0.1.18`）。
- [x] AC-4 本地 `fmt`、host/Windows/Linux `check` & `clippy`、`panic_guard` 与全量 nextest（含 `cli_daemon_serve` 5/5），及远端 `ci.yml`（含 `windows-latest` `cli_daemon_serve` 5/5）与 `v0.1.13` `release.yml` 全绿。

**Verification:**

- [x] VER-1 [local:macos] `for t in ready hello term config cleanup; do (source .env.test && cargo nextest run --no-tests fail -p midway --test cli_daemon_serve -E "test(=$t)"); done`（AC-1、4）
- [x] VER-2 [local:macos] `(source .env.test && cargo nextest run --no-tests fail -p midway --test version_surface_sync) 2>&1 | cat && python3 /tmp/midway-mw01-checkdir/panic_guard.py crates`（AC-2、4）
- [x] VER-3 [local:macos] `cargo +nightly fmt --all -- --check && cargo clippy --all-targets --all-features -- -D warnings && cargo check --workspace --all-targets --target x86_64-pc-windows-msvc && cargo clippy --workspace --all-targets --target x86_64-pc-windows-msvc -- -D warnings && cargo check --workspace --all-targets --target x86_64-unknown-linux-gnu && cargo clippy --workspace --all-targets --target x86_64-unknown-linux-gnu -- -D warnings`（AC-1、3、4）
- [x] VER-4 [remote:linux,macos,windows] `ci.yml`（CI4 4 jobs，含 `test (windows-latest)` 73/73）与 `v0.1.13` `release.yml`（TAG3 + VERIFY3 共 6 jobs）及 `bash "$checkdir/release.sh" D 0.1.13` 全绿（AC-1..4）

#### 全局/公共 ER-04 门（不计入 G-03 卡特有上限）

依公共表执行适用门与 ER-06a 文档同步。本卡承担完整 C/D。 开工与 bump 前后复核 `version_surface_sync`。
**Implementation write set:** 生产 无。随附 `crates/midway-cli/tests/cli_daemon_serve.rs`；另含治理记账。
**Files likely touched:** 同写集。**行为落点:** 无。
**Docs and compatibility impact:** `plan-20261210-foundation-bootstrap.md`、`plan-status.md`、`plan-long.md`。本期不增加 Compose 执行或 GUI。
**Deliverables:** N/A。　**Release write set:** Cargo.toml、Cargo.lock、release artifact v0.1.13。
**Rollback mode:** immutable-release　**Migration and rollback:** 参见逐版本降级表，保留不可变制品并以前滚版本修复。
**Security and privacy:** GC-07/11/13。　**Performance budget:** 见 FB-15。　**Estimated scope:** S
**Version increment:** patch → v0.1.13　**Release boundary:** independent　**C/D coverage from:** self
**Granularity:** `type=implementation; axis=修复 Windows ConPTY 下 cli_daemon_serve 控制台检测（前滚修复 FB-14）; recovery=immutable-release; complete=yes; self-contained=yes; AC=4/8; VER=4/8; landing=0; prod-files=0; scope=S; platforms=linux,macos,windows; deps=FB-14; writeset=序列化于 FB-14; release=independent; split-from=N/A; exception=ER-10/ER-02 前滚修复`

### Task FB-07 midway daemon status 主路径

**Task type:** implementation　**Lifecycle / Acceptance:** done / complete　**Platform set:** linux,macos,windows
**Description:** 使用共享 IPC 客户端。三项成功判据分别取证；失败分类与渲染由 FB-20 交付。 拆出 FB-14,FB-20,FB-13。
**Out of scope:** 限于本卡所列行为；产品后端归 DEFER。
**Current evidence:** 2026-12-13 13:02:30 UTC（基于 `HEAD=b24c320f8aca0819bff44c1e0c1e9506bde4c0381073024186c5e076201d782a`）：由 Codex 交付 `status.rs`、`cmd/mod.rs`、`cli_status.rs`（6/6 PASS、全量 78/78）、`docs/commands/status.md` 与 `tests/INDEX.md`，协调员递增 `0.1.14`；`midway-verifier` 10/10 PASS，OpenCode & Hermes R2 `0/0/0 PASS`。2026-12-13 13:15:44 UTC（C/D 全绿收口）：Claude Code `-s -S` 提交推送至 `origin/main`（`LOCAL_SHA=REMOTE_SHA=5323f131c0093f7e1f8fc7a09d5bc2079e86d85213a3b5ef1634fac84b472771`，`c8_parity.sh` 96 项 `40369f66a6766383e7fff05a9816e306aa230788499c8567f30d1f710f6f37e1` exit 0、`release.sh C9 0.1.14` exit 0、`v0.1.0..v0.1.13` 不可变）；`CI` `49112975315` **4/4 `success`**（`fmt-clippy` `151076777482`、`ubuntu-latest` `151076777262` `76/76` 含 6/6 `cli_status`、`macos-latest` `151076777635` `78/78` 含 6/6 `cli_status`、`windows-latest` `151076777537` `79/79` 含 6/6 `cli_status`）；`Release` `49113498241`（`v0.1.14`，解引用同 SHA）**6/6 `success`**（`release` `151078428311`/`151078428587`/`151078428702` + `verify-release` `151079074259`/`151079074300`/`151079074330`；6 资产 `midway-v0.1.14-aarch64-apple-darwin.tar.gz` `686024` B + `.sha256` `109` B、`x86_64-pc-windows-msvc.zip` `556147` B + `.sha256` `108` B、`x86_64-unknown-linux-gnu.tar.gz` `774393` B + `.sha256` `113` B）；`release.sh D 0.1.14` exit 0。
**Dependencies:** FIX-03　**Full-suite trigger:** T-1（改变本卡工程契约）
**Acceptance criteria:**

- [x] AC-1 就绪状态查询退出 0。
- [x] AC-2 成功 JSON 的 schema_version 为字符串 1。
- [x] AC-3 状态查询业务往返恰为一次。
- [x] AC-4 人读输出展示当前状态。
- [x] AC-5 人读输出展示 daemon PID。
- [x] AC-6 人读输出展示本地端点。

**Verification:**

- [x] VER-1 [local:macos] `source .env.test && cargo nextest run --no-tests fail -p midway --test cli_status -E 'test(=exit)'` (new)
- [x] VER-2 [local:macos] `source .env.test && cargo nextest run --no-tests fail -p midway --test cli_status -E 'test(=schema)'` (new)
- [x] VER-3 [local:macos] `source .env.test && cargo nextest run --no-tests fail -p midway --test cli_status -E 'test(=rpc)'` (new)
- [x] VER-4 [local:macos] `source .env.test && cargo nextest run --no-tests fail -p midway --test cli_status -E 'test(=human)'` (new)
- [x] VER-5 [local:macos] `source .env.test && cargo nextest run --no-tests fail -p midway --test cli_status -E 'test(=pid)'` (new)
- [x] VER-6 [local:macos] `source .env.test && cargo nextest run --no-tests fail -p midway --test cli_status -E 'test(=endpoint)'` (new)

#### 全局/公共 ER-04 门（不计入 G-03 卡特有上限）

依公共表执行适用门与 ER-06a 文档同步。本卡承担完整 C/D。 开工预检 version_surface_sync，发生 bump 时前后各复核一次。
**Implementation write set:** 生产 `crates/midway-cli/src/cmd/status.rs`、`crates/midway-cli/src/cmd/mod.rs`、`crates/midway-cli/src/main.rs`。随附 docs/commands/status.md、tests/INDEX.md、crates/midway-cli/tests/cli_status.rs；另含治理记账。
**Files likely touched:** 同写集。**行为落点:** `crates/midway-cli/src/cmd`。
**Docs and compatibility impact:** docs/commands/status.md、tests/INDEX.md。本期不增加 Compose 执行或 GUI。
**Deliverables:** N/A。　**Release write set:** Cargo.toml、Cargo.lock、release artifact v0.1.14。
**Rollback mode:** immutable-release　**Migration and rollback:** 参见逐版本降级表，保留不可变制品并以前滚版本修复。
**Security and privacy:** GC-07/11/13。　**Performance budget:** 见 FB-15。　**Estimated scope:** M
**Version increment:** patch → v0.1.14　**Release boundary:** independent　**C/D coverage from:** self
**Granularity:** `type=implementation; axis=midway daemon status 主路径; recovery=immutable-release; complete=yes; self-contained=yes; AC=6/8; VER=6/8; landing=1; prod-files=3; scope=M; platforms=linux,macos,windows; deps=FIX-03; writeset=序列化于 FIX-03; release=independent; split-from=N/A; exception=N/A`

### Task FB-20 CLI 统一错误格式化与退出码映射

**Task type:** implementation　**Lifecycle / Acceptance:** done / complete　**Platform set:** linux,macos,windows
**Description:** 故障注入限制在测试 fixture。所有错误从共享 core 分类生成，禁止 CLI 私自重新注册。 自 FB-07 拆出。
**Out of scope:** 限于本卡所列行为；产品后端归 DEFER。
**Current evidence:** 2026-12-13 14:06:30 UTC（基于 `HEAD=5323f131c0093f7e1f8fc7a09d5bc2079e86d85213a3b5ef1634fac84b472771`）：由 Pi（`Max think:high`）交付 `output/mod.rs`、`output/error.rs`、`main.rs`、`cli_errors.rs`（8/8 PASS、全量 86/86，协调员加固 `std::io::pipe()` `closed_stdout`）、`docs/error-codes.md`、`docs/commands/status.md` 与 `tests/INDEX.md`，协调员递增 `0.1.15`；`midway-verifier` 10/10 PASS，OpenCode & Hermes R2 `0/0/0 PASS`。2026-12-13 14:14:51 UTC（C/D 全绿收口）：Claude Code `-s -S` 提交推送至 `origin/main`（`LOCAL_SHA=REMOTE_SHA=0c7a092dd6f07eaec6696bd9ab498ab16217a3c502ec274563d97e495a69eb5c`，`c8_parity.sh` 100 项 `4d5a811e242fcf871ec2cd19d89dd40fbe790dd91a899aabfcb7a69c0038d7a3` exit 0、`release.sh C9 0.1.15` exit 0、`v0.1.0..v0.1.14` 不可变）；`CI` `49119440009` **4/4 `success`**（`fmt-clippy` `151097132626`、`ubuntu-latest` `151097132856` `84/84` 含 8/8 `cli_errors`、`macos-latest` `151097132802` `86/86` 含 8/8 `cli_errors`、`windows-latest` `151097132863` `87/87` 含 8/8 `cli_errors`）；`Release` `49119733120`（`v0.1.15`，解引用同 SHA）**6/6 `success`**（`release` `151098046645`/`151098046823`/`151098046890` + `verify-release` `151098566466`/`151098566514`/`151098566662`；6 资产 `midway-v0.1.15-aarch64-apple-darwin.tar.gz` `685142` B + `.sha256` `109` B、`x86_64-pc-windows-msvc.zip` `554416` B + `.sha256` `108` B、`x86_64-unknown-linux-gnu.tar.gz` `770774` B + `.sha256` `113` B）；`release.sh D 0.1.15` exit 0。
**Dependencies:** FB-07　**Full-suite trigger:** T-1（改变本卡工程契约）
**Acceptance criteria:**

- [x] AC-1 daemon 不可达退出 20。
- [x] AC-2 不可达错误码为 MW-IPC-002。
- [x] AC-3 无效配置退出 10。
- [x] AC-4 配置错误码为 MW-CFG-001。
- [x] AC-5 内部故障退出 1。
- [x] AC-6 内部错误码为 MW-CORE-001。
- [x] AC-7 失败输出不含测试凭据。
- [x] AC-8 可重试错误提供恢复提示。

**Verification:**

- [x] VER-1 [local:macos] `source .env.test && cargo nextest run --no-tests fail -p midway --test cli_errors -E 'test(=offline_exit)'` (new)
- [x] VER-2 [local:macos] `source .env.test && cargo nextest run --no-tests fail -p midway --test cli_errors -E 'test(=offline_code)'` (new)
- [x] VER-3 [local:macos] `source .env.test && cargo nextest run --no-tests fail -p midway --test cli_errors -E 'test(=config_exit)'` (new)
- [x] VER-4 [local:macos] `source .env.test && cargo nextest run --no-tests fail -p midway --test cli_errors -E 'test(=config_code)'` (new)
- [x] VER-5 [local:macos] `source .env.test && cargo nextest run --no-tests fail -p midway --test cli_errors -E 'test(=fault_exit)'` (new)
- [x] VER-6 [local:macos] `source .env.test && cargo nextest run --no-tests fail -p midway --test cli_errors -E 'test(=fault_code)'` (new)
- [x] VER-7 [local:macos] `source .env.test && cargo nextest run --no-tests fail -p midway --test cli_errors -E 'test(=redact)'` (new)
- [x] VER-8 [local:macos] `source .env.test && cargo nextest run --no-tests fail -p midway --test cli_errors -E 'test(=hint)'` (new)

#### 全局/公共 ER-04 门（不计入 G-03 卡特有上限）

依公共表执行适用门与 ER-06a 文档同步。本卡承担完整 C/D。 开工预检 version_surface_sync，发生 bump 时前后各复核一次。
**Implementation write set:** 生产 `crates/midway-cli/src/output/error.rs`、`crates/midway-cli/src/output/mod.rs`、`crates/midway-cli/src/main.rs`。随附 docs/error-codes.md、docs/commands/status.md、tests/INDEX.md、crates/midway-cli/tests/cli_errors.rs；另含治理记账。
**Files likely touched:** 同写集。**行为落点:** `crates/midway-cli/src/output`、`crates/midway-cli/src/main.rs`。
**Docs and compatibility impact:** docs/error-codes.md、docs/commands/status.md、tests/INDEX.md。本期不增加 Compose 执行或 GUI。
**Deliverables:** N/A。　**Release write set:** Cargo.toml、Cargo.lock、release artifact v0.1.15。
**Rollback mode:** immutable-release　**Migration and rollback:** 参见逐版本降级表，保留不可变制品并以前滚版本修复。
**Security and privacy:** GC-07/11/13。　**Performance budget:** 见 FB-15。　**Estimated scope:** M
**Version increment:** patch → v0.1.15　**Release boundary:** independent　**C/D coverage from:** self
**Granularity:** `type=implementation; axis=CLI 统一错误格式化与退出码映射; recovery=immutable-release; complete=yes; self-contained=yes; AC=8/8; VER=8/8; landing=2; prod-files=3; scope=M; platforms=linux,macos,windows; deps=FB-07; writeset=序列化于 FB-07; release=independent; split-from=FB-07; exception=N/A`

### Task FB-13 midway daemon events 事件流入口

**Task type:** implementation　**Lifecycle / Acceptance:** done / complete　**Platform set:** linux,macos,windows
**Description:** CLI 逐条输出共享事件；退出及错误复用 FB-20 契约。 自 FB-07 拆出。拆出 FB-15。
**Out of scope:** 限于本卡所列行为；产品后端归 DEFER。
**Current evidence:** 2026-12-13 15:22:00 UTC（`v0.1.16` 远端发布与 Windows CI 前滚记录）：Claude Code `-s -S` 提交推送 `FB-13` 10 文件至 `origin/main`（`LOCAL_SHA=REMOTE_SHA=58211b3d521816b5a3fed56fea3953f0f242c3e53ca0ec5c55a1793d1fea231b`，`c8_parity.sh` 103 项 `7a4aa1a6b811bc0f2f1348f10bfd47853891809e03662b7c6c061355c6270d9d` exit 0、`release.sh C9/D 0.1.16` exit 0、`publish-fb13.md`、`v0.1.0..v0.1.15` 不可变）；`Release` `49126504504`（`v0.1.16`）**6/6 `success`**（`release` `151119381237`/`151119381564`/`151119381565` + `verify-release` `151119953852`/`151119953882`/`151119953886`；6 资产 `midway-v0.1.16-aarch64-apple-darwin.tar.gz` `729801` B / `.sha256` `109` B、`x86_64-pc-windows-msvc.zip` `596143` B / `.sha256` `108` B、`x86_64-unknown-linux-gnu.tar.gz` `822910` B / `.sha256` `113` B）；`CI` `49126006307` 中 `fmt-clippy` `151117796059`、`ubuntu-latest` `151117796319` `92/92` 与 `macos-latest` `151117796400` `94/94` 全绿，仅 `test (windows-latest)` `151117796341`（94/95）中 `cli_events::exit` 在服务端 `PipeHandle::drop` 调用 `DisconnectNamedPipe` 后失败，依 ER-10 / ER-02 保留 `v0.1.16` 不可变并暂置 `blocked`；经前滚修复卡 `FIX-04`（`v0.1.17`，`1f76017081fc195ec65a6f7c3fec1d47e99e5771b3b2b43babfe7191ac8fbec9`、`CI` `49128996575` 4/4 含 `test (windows-latest)` `151127388578` `97/97` 全绿含 `cli_events::exit` PASS + `Release` `49129786284` 6/6 `success`）补齐实证并解除阻塞，于 `2026-12-13 16:15:37 UTC` 按 `blocked → in-progress → done / complete` 收口。
**Dependencies:** FB-20　**Full-suite trigger:** T-1（改变本卡工程契约）
**Acceptance criteria:**

- [x] AC-1 --limit 3 输出三条记录。
- [x] AC-2 达到上限正常退出 0。
- [x] AC-3 --since 2 后首条事件序号大于 2。
- [x] AC-4 敏感字段显示 [REDACTED]。
- [x] AC-5 取消后活跃订阅数为零。
- [x] AC-6 离线错误复用 MW-IPC-002。

**Verification:**

- [x] VER-1 [local:macos] `source .env.test && cargo nextest run --no-tests fail -p midway --test cli_events -E 'test(=limit)'` (new)
- [x] VER-2 [local:macos] `source .env.test && cargo nextest run --no-tests fail -p midway --test cli_events -E 'test(=exit)'` (new)
- [x] VER-3 [local:macos] `source .env.test && cargo nextest run --no-tests fail -p midway --test cli_events -E 'test(=since)'` (new)
- [x] VER-4 [local:macos] `source .env.test && cargo nextest run --no-tests fail -p midway --test cli_events -E 'test(=human)'` (new)
- [x] VER-5 [local:macos] `source .env.test && cargo nextest run --no-tests fail -p midway --test cli_events -E 'test(=cancel)'` (new)
- [x] VER-6 [local:macos] `source .env.test && cargo nextest run --no-tests fail -p midway --test cli_events -E 'test(=offline)'` (new)

#### 全局/公共 ER-04 门（不计入 G-03 卡特有上限）

依公共表执行适用门与 ER-06a 文档同步。本卡承担完整 C/D。 开工预检 version_surface_sync，发生 bump 时前后各复核一次。
**Implementation write set:** 生产 `crates/midway-cli/src/cmd/events.rs`、`crates/midway-cli/src/cmd/mod.rs`、`crates/midway-cli/src/main.rs`。随附 docs/commands/events.md、tests/INDEX.md、crates/midway-cli/tests/cli_events.rs；另含治理记账。
**Files likely touched:** 同写集。**行为落点:** `crates/midway-cli/src/cmd`。
**Docs and compatibility impact:** docs/commands/events.md、tests/INDEX.md。本期不增加 Compose 执行或 GUI。
**Deliverables:** N/A。　**Release write set:** Cargo.toml、Cargo.lock、release artifact v0.1.16。
**Rollback mode:** immutable-release　**Migration and rollback:** 参见逐版本降级表，保留不可变制品并以前滚版本修复。
**Security and privacy:** GC-07/11/13。　**Performance budget:** 见 FB-15。　**Estimated scope:** M
**Version increment:** patch → v0.1.16　**Release boundary:** independent　**C/D coverage from:** self
**Granularity:** `type=implementation; axis=midway daemon events 事件流入口; recovery=immutable-release; complete=yes; self-contained=yes; AC=6/8; VER=6/8; landing=1; prod-files=3; scope=M; platforms=linux,macos,windows; deps=FB-20; writeset=序列化于 FB-20; release=independent; split-from=FB-07; exception=N/A`

### Task FIX-04 修复 Windows NamedPipeStream 客户端断开连接 EOF 映射（前滚修复 FB-13）

**Task type:** implementation　**Lifecycle / Acceptance:** done / complete　**Platform set:** linux,macos,windows
**Description:** 按 ER-10 / ER-02 响应 `FB-13` `v0.1.16` 远端 `test (windows-latest)` `cli_events::exit` 失败：`v0.1.16` 保留不可变，服务端 `PipeHandle::drop` 调用 `DisconnectNamedPipe` 后，将客户端 `crates/midway-daemon/src/transport/windows.rs` `NamedPipeStream::read` 的 `EOF_PIPE_ERRORS` 从 `[ERROR_BROKEN_PIPE, ERROR_NO_DATA]` 补全为 `&[ERROR_BROKEN_PIPE, ERROR_NO_DATA, ERROR_PIPE_NOT_CONNECTED]`（与服务端 `PipeReader::read_overlapped` 一致），并在 `windows.rs` `#[cfg(test)] mod tests` 补充 2 项单元测试；不新增 `Cargo.toml` 依赖、不改 `crates/midway-cli/` 与 POSIX 传输，同步计划/台账与 `docs_check.py` 至 `40 卡 / 780 卡对 / v0.1.0..v0.1.19`，发版 `v0.1.17`。
**Out of scope:** 限于 `crates/midway-daemon/src/transport/windows.rs` 客户端断开连接 EOF 映射与单元测试、版本递增、`notes-v0.1.17.md` 及对应计划/台账；不改其余生产 crate。
**Current evidence:** 2026-12-13 15:37:30 UTC 完成本地 R1（`midway-verifier` 10/10 与 OpenCode/Hermes R1 `0/0/0 PASS`）；Claude Code `-s -S` 提交推送 `FIX-04` 6 文件至 `origin/main`（`LOCAL_SHA=REMOTE_SHA=1f76017081fc195ec65a6f7c3fec1d47e99e5771b3b2b43babfe7191ac8fbec9`，parent=`58211b3d...`，`c8_parity.sh` 103 项 `73a22a72651ba5fc3daea59817a7b1d102833c65d105f0f95a27bbc13167d3e3` exit 0，`release.sh C9/D 0.1.17` exit 0，`publish-fix04.md`，`v0.1.0..v0.1.16` 不可变）。远端 D 组全绿：tag `v0.1.17` 解引用等于 `1f760170...`；`CI` run `49128996575` **4/4 `success`**（`fmt-clippy` `151127388512`、`test (ubuntu-latest)` `151127388488` `92/92`、`test (macos-latest)` `151127388215` `94/94`、`test (windows-latest)` `151127388578` **`97/97`** 含 `cli_events::exit` 与 `transport::windows::tests` 原生全绿）；`Release` run `49129786284`（`v0.1.17`）**6/6 `success`**（`release`: Ubuntu `151129924198`、Windows `151129924448`、macOS `151129924506`；`verify-release`: Ubuntu `151130504065`、Windows `151130504076`、macOS `151130504122`；6 资产 `midway-v0.1.17-aarch64-apple-darwin.tar.gz` `729822` B / `.sha256` `109` B、`midway-v0.1.17-x86_64-pc-windows-msvc.zip` `596133` B / `.sha256` `108` B、`midway-v0.1.17-x86_64-unknown-linux-gnu.tar.gz` `822967` B / `.sha256` `113` B）；于 `2026-12-13 16:15:37 UTC` 连同 `FB-13` 同步收口为 `done / complete`。
**Dependencies:** FB-13　**Full-suite trigger:** T-1 / T-2（独立发布）
**Acceptance criteria:**

- [x] AC-1 `crates/midway-daemon/src/transport/windows.rs` 在 `NamedPipeStream::read` 将 `ERROR_PIPE_NOT_CONNECTED` 并入 `EOF_PIPE_ERRORS` 返回 `Ok(0)`，并新增 `eof_pipe_errors_include_disconnect` 与 `disconnect_named_pipe_reads_clean_eof` 单元测试，不新增 `Cargo.toml` 依赖。
- [x] AC-2 工作区版本递增为 `0.1.17`，`Cargo.lock` 仅同步刷新 4 个工作区 crate，且 `version_surface_sync` 与隔离试装一致输出 `midway 0.1.17`。
- [x] AC-3 计划与台账（`plan-20261210-foundation-bootstrap.md`、`plan-status.md`、`plan-long.md` 及内嵌与工作区外 `docs_check.py`）同步至 40 卡 / 780 卡对 / `v0.1.0..v0.1.19`（`FB-15` -> `v0.1.18`、`FB-25` -> `v0.1.19`），保留 `v0.1.0..v0.1.16` 不可变。
- [x] AC-4 本地 `fmt`、`panic_guard`、host/Windows/Linux `check` & `clippy` 与全量 nextest `94/94` 通过，且远端 `ci.yml`（含 `windows-latest` `cli_events::exit` 与 `transport::windows::tests` 原生通过）与 `v0.1.17` `release.yml` 全绿。

**Verification:**

- [x] VER-1 [local:macos] `(set -a && source .env.test && set +a && cargo nextest run --no-tests fail -p midway --test cli_events)` 与全量 nextest（`94/94`）（AC-1、4）
- [x] VER-2 [local:macos] `(set -a && source .env.test && set +a && cargo nextest run --no-tests fail -p midway --test version_surface_sync)` 与 `python3 /tmp/midway-mw01-checkdir/panic_guard.py crates`（AC-2、4）
- [x] VER-3 [local:macos] `cargo +nightly fmt --all -- --check && cargo clippy --all-targets --all-features -- -D warnings && cargo check --workspace --all-targets --target x86_64-pc-windows-msvc && cargo clippy --workspace --all-targets --target x86_64-pc-windows-msvc -- -D warnings && cargo check --workspace --all-targets --target x86_64-unknown-linux-gnu && cargo clippy --workspace --all-targets --target x86_64-unknown-linux-gnu -- -D warnings`（AC-1、3、4）
- [x] VER-4 [remote:linux,macos,windows] `ci.yml`（CI4 4 jobs，含 `test (windows-latest)` `97/97`）与 `v0.1.17` `release.yml`（TAG3 + VERIFY3 共 6 jobs）及 `bash "$checkdir/release.sh" D 0.1.17` 全绿（AC-1..4）

#### 全局/公共 ER-04 门（不计入 G-03 卡特有上限）

依公共表执行适用门与 ER-06a 文档同步。本卡承担完整 C/D。 开工与 bump 前后复核 `version_surface_sync`。
**Implementation write set:** 生产 `crates/midway-daemon/src/transport/windows.rs`。随附 无；另含治理记账。
**Files likely touched:** 同写集。**行为落点:** `crates/midway-daemon/src/transport/windows.rs`。
**Docs and compatibility impact:** `plan-20261210-foundation-bootstrap.md`、`plan-status.md`、`plan-long.md`。本期不增加 Compose 执行或 GUI。
**Deliverables:** N/A。　**Release write set:** Cargo.toml、Cargo.lock、release artifact v0.1.17。
**Rollback mode:** immutable-release　**Migration and rollback:** 参见逐版本降级表，保留不可变制品并以前滚版本修复。
**Security and privacy:** GC-07/11/13。　**Performance budget:** 见 FB-15。　**Estimated scope:** S
**Version increment:** patch → v0.1.17　**Release boundary:** independent　**C/D coverage from:** self
**Granularity:** `type=implementation; axis=修复 Windows NamedPipeStream 客户端断开连接 EOF 映射（前滚修复 FB-13）; recovery=immutable-release; complete=yes; self-contained=yes; AC=4/8; VER=4/8; landing=1; prod-files=1; scope=S; platforms=linux,macos,windows; deps=FB-13; writeset=序列化于 FB-13; release=independent; split-from=N/A; exception=ER-10/ER-02 前滚修复`

### Task FB-15 三端 60s 空闲 CPU/RSS 基准门

**Task type:** implementation　**Lifecycle / Acceptance:** done / complete　**Platform set:** linux,macos,windows
**Description:** 新增 idle-budget 三端 job。release 二进制取当前树，ready 后采样 60 秒，至少 30 个样本，超时至少 90 秒。 自 FB-13 拆出。拆出 FB-25。
**Out of scope:** 限于本卡所列行为；产品后端归 DEFER。
**Current evidence:** 2026-12-13 16:40:08 UTC 完成本地 R1（`midway-verifier` 10/10 与 OpenCode/Hermes R1 `0/0/0 PASS`）；Claude Code `-s -S` 提交推送 `FB-15` 9 文件至 `origin/main`（`LOCAL_SHA=REMOTE_SHA=a1853166a82845e606eadd747365575ed131eba9647f6141e76666145805d323`，parent=`1f760170...`，tree `14bd2f0f...`，`c8_parity.sh` 104 项 `d7c0419b2fb89781b3ad7af02fb6dc132a95a70fc858a779f4e9591d3ee3232e` exit 0，`release.sh C9/D 0.1.18` exit 0，`publish-fb15.md`，`v0.1.0..v0.1.17` 不可变）。远端 D 组 100% 全绿：tag `v0.1.18` 解引用等于 `a1853166...`；`CI` run `49135680483` **7/7 `success`**（`fmt-clippy` `151148759991`、`test (ubuntu-latest)` `151148760240` `94/94`、`test (macos-latest)` `151148760277` `96/96`、`test (windows-latest)` `151148760168` `99/99`；`idle-budget (ubuntu-latest)` `151148760269` `linux_cpu` 34 样本 / `61.050253s` / `cpu_pct=0.000000` / `3.343750 MiB` & `linux_rss` 34 样本 / `61.050256s` / `cpu_pct=0.000000` / `3.355469 MiB`；`idle-budget (macos-latest)` `151148760242` `macos_cpu` 34 样本 / `61.102695s` / `cpu_pct=0.000000` / `6.531250 MiB` & `macos_rss` 34 样本 / `61.122505s` / `cpu_pct=0.000000` / `6.531250 MiB`；`idle-budget (windows-latest)` `151148760187` `windows_cpu` 34 样本 / `61.050123s` / `cpu_pct=0.000000` / `5.792969 MiB` & `windows_rss` 34 样本 / `61.050465s` / `cpu_pct=0.000000` / `5.726562 MiB`）；`Release` run `49135848215`（`v0.1.18`）**6/6 `success`**（`release`: `151149301572`/`151149301800`/`151149301843`；`verify-release`: `151150023079`/`151150023100`/`151150023124`；6 资产 `midway-v0.1.18-aarch64-apple-darwin.tar.gz` `729815` B / `.sha256` `109` B、`midway-v0.1.18-x86_64-pc-windows-msvc.zip` `596120` B / `.sha256` `108` B、`midway-v0.1.18-x86_64-unknown-linux-gnu.tar.gz` `822840` B / `.sha256` `113` B）；于 `2026-12-13 16:53:41 UTC` 收口为 `done / complete`。
**Dependencies:** FIX-04　**Full-suite trigger:** T-1（改变本卡工程契约）
**Acceptance criteria:**

- [x] AC-1 macOS 单核空闲 CPU 低于 0.5%。
- [x] AC-2 macOS 峰值 RSS 低于 32 MiB。
- [x] AC-3 Linux 单核空闲 CPU 低于 0.5%。
- [x] AC-4 Linux 峰值 RSS 低于 32 MiB。
- [x] AC-5 Windows 单核空闲 CPU 低于 0.5%。
- [x] AC-6 Windows 峰值 RSS 低于 32 MiB。

**Verification:**

- [x] VER-1 [local:macos] `source .env.test && cargo nextest run --no-tests fail -p midway --test idle_budget -E 'test(=macos_cpu)'` (new)
- [x] VER-2 [local:macos] `source .env.test && cargo nextest run --no-tests fail -p midway --test idle_budget -E 'test(=macos_rss)'` (new)
- [x] VER-3 [D:ci.yml/idle-budget/ubuntu-latest] `source .env.test && cargo nextest run --no-tests fail -p midway --test idle_budget -E 'test(=linux_cpu)'` (new)
- [x] VER-4 [D:ci.yml/idle-budget/ubuntu-latest] `source .env.test && cargo nextest run --no-tests fail -p midway --test idle_budget -E 'test(=linux_rss)'` (new)
- [x] VER-5 [D:ci.yml/idle-budget/windows-latest] `source .env.test && cargo nextest run --no-tests fail -p midway --test idle_budget -E 'test(=windows_cpu)'` (new)
- [x] VER-6 [D:ci.yml/idle-budget/windows-latest] `source .env.test && cargo nextest run --no-tests fail -p midway --test idle_budget -E 'test(=windows_rss)'` (new)

#### 全局/公共 ER-04 门（不计入 G-03 卡特有上限）

依公共表执行适用门与 ER-06a 文档同步。本卡承担完整 C/D。 开工预检 version_surface_sync，发生 bump 时前后各复核一次。
**Implementation write set:** 生产 `.github/workflows/ci.yml`。随附 docs/development/ci-and-release.md、tests/INDEX.md、crates/midway-cli/tests/idle_budget.rs；另含治理记账。
**Files likely touched:** 同写集。**行为落点:** `.github/workflows/ci.yml`。
**Docs and compatibility impact:** docs/development/ci-and-release.md、tests/INDEX.md。本期不增加 Compose 执行或 GUI。
**Deliverables:** N/A。　**Release write set:** Cargo.toml、Cargo.lock、release artifact v0.1.18。
**Rollback mode:** immutable-release　**Migration and rollback:** 参见逐版本降级表，保留不可变制品并以前滚版本修复。
**Security and privacy:** GC-07/11/13。　**Performance budget:** 见 FB-15。　**Estimated scope:** M
**Version increment:** patch → v0.1.18　**Release boundary:** independent　**C/D coverage from:** self
**Granularity:** `type=implementation; axis=三端 60s 空闲 CPU/RSS 基准门; recovery=immutable-release; complete=yes; self-contained=yes; AC=6/8; VER=6/8; landing=1; prod-files=1; scope=M; platforms=linux,macos,windows; deps=FIX-04; writeset=序列化于 FIX-04; release=independent; split-from=FB-13; exception=N/A`

### Task FB-25 三端 Daemon 启动延迟基准与汇总门

**Task type:** implementation　**Lifecycle / Acceptance:** done / complete　**Platform set:** linux,macos,windows
**Description:** 用单调时钟测量。idle-summary 下载三端记录并验证平台集合。 自 FB-15 拆出。
**Out of scope:** 限于本卡所列行为；产品后端归 DEFER。
**Current evidence:** 2026-12-13 17:46:17 UTC（`v0.1.19` D 组闭环，Claude Code 签名提交 `LOCAL_SHA=REMOTE_SHA=f8e27f04e0aa223edb0631d67c217132bb9a26c1ad8c35648f03b88befed7865`，tree `0244e1e7...`，`c8_parity.sh` 105 项 `5c0e61d0...` exit 0，`release.sh C9/D 0.1.19` exit 0，tag `v0.1.19` 解引用至 `f8e27f04...`，Release `480644611`）：`CI` run `49140986850` **8/8 `success`**（`fmt-clippy` `151165603123`；`test ubuntu-latest` `151165603366` `96/96`、`macos-latest` `151165603393` `98/98`、`windows-latest` `151165603357` `101/101`；`idle-budget ubuntu-latest` `151165603423` `linux_cpu`/`linux_rss` 34 样本 `61.05s` `0%` CPU / `3.375`–`3.453 MiB` Peak RSS 与 `linux_ready` `0.943 ms` / `943 us`、`macos-latest` `151165603376` `61.07s` `0%` / `6.531 MiB` 与 `macos_ready` `13.150 ms` / `13149 us`、`windows-latest` `151165603435` `61.05s` `0.051187%`/`0%` / `5.730`–`5.723 MiB` 与 `windows_ready` `10.077 ms` / `10077 us`；`idle-summary` `151166998863` 汇聚三端工件校验通过 `startup_latency summary version=0.1.19 linux_ms=0.943 macos_ms=13.150 windows_ms=10.077 linux_us=943 macos_us=13149 windows_us=10077`）；`Release` run `49141134800` **6/6 `success`**（`release` `151166084103`/`151166083763`/`151166084079`、`verify-release` `151166783356`/`151166783360`/`151166783390`，6 资产 `729776`+`109` / `596074`+`108` / `822906`+`113` B，已有 `v0.1.0..v0.1.18` 保持不可变）。
**Dependencies:** FB-15　**Full-suite trigger:** T-1（改变本卡工程契约）
**Acceptance criteria:**

- [x] AC-1 Linux 记录启动至 ready 毫秒。
- [x] AC-2 macOS 记录启动至 ready 毫秒。
- [x] AC-3 Windows 记录启动至 ready 毫秒。
- [x] AC-4 缺任一平台记录汇总失败。

**Verification:**

- [x] VER-1 [D:ci.yml/test/ubuntu-latest] `source .env.test && cargo nextest run --no-tests fail -p midway --test startup_latency -E 'test(=linux_ready)'` (new)
- [x] VER-2 [local:macos] `source .env.test && cargo nextest run --no-tests fail -p midway --test startup_latency -E 'test(=macos_ready)'` (new)
- [x] VER-3 [D:ci.yml/test/windows-latest] `source .env.test && cargo nextest run --no-tests fail -p midway --test startup_latency -E 'test(=windows_ready)'` (new)
- [x] VER-4 [local:macos] `source .env.test && cargo nextest run --no-tests fail -p midway --test startup_latency -E 'test(=summary)'` (new)

#### 全局/公共 ER-04 门（不计入 G-03 卡特有上限）

依公共表执行适用门与 ER-06a 文档同步。本卡承担完整 C/D。 开工预检 version_surface_sync，发生 bump 时前后各复核一次。
**Implementation write set:** 生产 `.github/workflows/ci.yml`。随附 docs/development/ci-and-release.md、tests/INDEX.md、crates/midway-cli/tests/startup_latency.rs；另含治理记账。
**Files likely touched:** 同写集。**行为落点:** `.github/workflows/ci.yml`。
**Docs and compatibility impact:** docs/development/ci-and-release.md、tests/INDEX.md。本期不增加 Compose 执行或 GUI。
**Deliverables:** N/A。　**Release write set:** Cargo.toml、Cargo.lock、release artifact v0.1.19。
**Rollback mode:** immutable-release　**Migration and rollback:** 参见逐版本降级表，保留不可变制品并以前滚版本修复。
**Security and privacy:** GC-07/11/13。　**Performance budget:** 见 FB-15。　**Estimated scope:** M
**Version increment:** patch → v0.1.19　**Release boundary:** independent　**C/D coverage from:** self
**Granularity:** `type=implementation; axis=三端 Daemon 启动延迟基准与汇总门; recovery=immutable-release; complete=yes; self-contained=yes; AC=4/8; VER=4/8; landing=1; prod-files=1; scope=M; platforms=linux,macos,windows; deps=FB-15; writeset=序列化于 FB-15; release=independent; split-from=FB-15; exception=N/A`

### Task FB-08 用户与架构文档交付

**Task type:** docs　**Lifecycle / Acceptance:** done / complete　**Platform set:** agnostic
**Description:** 逐项保留对应断言的执行记录。 拆出 FB-26,FB-27。
**Out of scope:** 限于本卡所列行为；产品后端归 DEFER。
**Current evidence:** 2026-12-13 18:12:00 UTC（`no-release` `main` CI 闭环，Claude Code 签名提交 `LOCAL_SHA=REMOTE_SHA=bf59596db964f53836aef465ea0204800bcb1241575f752c7b43bb91356cc3dd`，tree `7b5546b9...`，`c8_parity.sh` 106 项 `f2bde8d7...` exit 0，无新 tag/Release，`v0.1.0..v0.1.19` 20/20 保持不可变）：`CI` run `49144374243` **8/8 `success`**（`fmt-clippy` `151176456257`；`test ubuntu-latest` `151176456513` `96/96`、`macos-latest` `151176456656` `98/98`、`windows-latest` `151176456638` `101/101`；`idle-budget` `151176458983`/`151176456605`/`151176456578`；`idle-summary` `151177918172` `startup_latency summary version=0.1.19 linux_ms=1.303 macos_ms=5.167 windows_ms=10.737`）；承接 `midway-verifier` 10/10（`verify-fb08.md`）与 OpenCode/Hermes R1 `0/0/0 PASS` 收口为 `done / complete`（38/40）。
**Dependencies:** FB-25　**Full-suite trigger:** N/A（计划级全量另行执行）
**Acceptance criteria:**

- [x] AC-1 supported 分级存在。
- [x] AC-2 partial 分级存在。
- [x] AC-3 unsupported 分级存在。
- [x] AC-4 intentionally-different 分级存在。
- [x] AC-5 linux 列值有效。
- [x] AC-6 macos 列值有效。
- [x] AC-7 windows 列值有效。
- [x] AC-8 全部依赖类型与清单图一致。
- [x] AC-9 midway --version 示例实跑。
- [x] AC-10 midway version --json 示例实跑。
- [x] AC-11 shell 围栏中的命令均为可执行的 midway 示例。
- [x] AC-12 围栏中无 # example-only 指令。

**Verification:**

- [x] VER-1 [local:macos] `python3 "$checkdir/docs_check.py" compose`（AC-1..7）
- [x] VER-2 [local:macos] `python3 "$checkdir/docs_check.py" arch`（AC-8）
- [x] VER-3 [local:macos] `python3 "$checkdir/docs_check.py" readme`（AC-9..10）
- [x] VER-4 [local:macos] `python3 "$checkdir/docs_check.py" examples`（AC-11..12）

#### 全局/公共 ER-04 门（不计入 G-03 卡特有上限）

依公共表执行适用门与 ER-06a 文档同步。仅纯记账尾提交适用终止链例外。 开工预检 version_surface_sync，发生 bump 时前后各复核一次。
**Implementation write set:** 生产 无。随附 README.md、docs/development/architecture.md、COMPOSE_COMPATIBILITY.md；另含治理记账。
**Files likely touched:** 同写集。**行为落点:** 无。
**Docs and compatibility impact:** README.md、docs/development/architecture.md、COMPOSE_COMPATIBILITY.md。本期不增加 Compose 执行或 GUI。
**Deliverables:** README.md、docs/development/architecture.md、COMPOSE_COMPATIBILITY.md。　**Release write set:** N/A。
**Rollback mode:** revert　**Migration and rollback:** 未推送子卡或文档可单独撤回。
**Security and privacy:** GC-07/11/13。　**Performance budget:** 见 FB-15。　**Estimated scope:** S
**Version increment:** N/A（no-release）　**Release boundary:** no-release　**C/D coverage from:** self
**Granularity:** `type=docs; axis=用户与架构文档交付; recovery=revert; complete=yes; self-contained=yes; AC=12/20; VER=4/20; landing=0; prod-files=0; scope=S; platforms=agnostic; deps=FB-25; writeset=序列化于 FB-25; release=no-release; split-from=N/A; exception=N/A`

### Task FB-26 Agent 治理文档交付

**Task type:** docs　**Lifecycle / Acceptance:** done / complete　**Platform set:** agnostic
**Description:** 逐项保留对应断言的执行记录。 自 FB-08 拆出。
**Out of scope:** 限于本卡所列行为；产品后端归 DEFER。
**Current evidence:** 2026-12-13 18:33:00 UTC（`no-release` `main` CI 闭环，Claude Code 签名提交 `LOCAL_SHA=REMOTE_SHA=a067257f207e925d3f50abedd9c5bcfdbff2faec71cf274b889776fd80a9815f`，tree `bebcb134...`，`c8_parity.sh` 108 项 `1e8d2ad8...` exit 0，无新 tag/Release，`v0.1.0..v0.1.19` 20/20 保持不可变）：`CI` run `49146914841` **8/8 `success`**（`fmt-clippy` `151184641447`；`test ubuntu-latest` `151184641596` `96/96`、`macos-latest` `151184641665` `98/98`、`windows-latest` `151184641607` `101/101`；`idle-budget` `151184641583`/`151184641636`/`151184641685`；`idle-summary` `151186005876` `startup_latency summary version=0.1.19 linux_ms=1.496 macos_ms=7.118 windows_ms=10.641`）；承接 `midway-verifier` 10/10（`verify-fb26.md`）与 OpenCode/Hermes R1 `0/0/0 PASS` 收口为 `done / complete`（39/40）。
**Dependencies:** FB-08　**Full-suite trigger:** N/A（计划级全量另行执行）
**Acceptance criteria:**

- [x] AC-1 AGENTS.md 要求 nightly fmt。
- [x] AC-2 AGENTS.md 要求 clippy 拒绝 warning。
- [x] AC-3 AGENTS.md 要求 按 LOCAL_SHA 读取原始提交。
- [x] AC-4 AGENTS.md 要求 匹配签名头。
- [x] AC-5 AGENTS.md 要求 以 --no-walk --only-trailers 查询同一提交。
- [x] AC-6 AGENTS.md 要求 匹配 ^    Signed-off-by: 四空格。
- [x] AC-7 AGENTS.md 要求 加载 .env.test。
- [x] AC-8 AGENTS.md 要求 全量 nextest 两次重试。
- [x] AC-9 AGENTS.md 要求 逐文件精确暂存。
- [x] AC-10 CLAUDE.md 要求 nightly fmt。
- [x] AC-11 CLAUDE.md 要求 clippy 拒绝 warning。
- [x] AC-12 CLAUDE.md 要求 按 LOCAL_SHA 读取原始提交。
- [x] AC-13 CLAUDE.md 要求 匹配签名头。
- [x] AC-14 CLAUDE.md 要求 以 --no-walk --only-trailers 查询同一提交。
- [x] AC-15 CLAUDE.md 要求 匹配 ^    Signed-off-by: 四空格。
- [x] AC-16 CLAUDE.md 要求 加载 .env.test。
- [x] AC-17 CLAUDE.md 要求 全量 nextest 两次重试。
- [x] AC-18 CLAUDE.md 要求 逐文件精确暂存。

**Verification:**

- [x] VER-1 [local:macos] `python3 "$checkdir/docs_check.py" agents --file AGENTS.md`（AC-1..9）
- [x] VER-2 [local:macos] `python3 "$checkdir/docs_check.py" agents --file CLAUDE.md`（AC-10..18）

#### 全局/公共 ER-04 门（不计入 G-03 卡特有上限）

依公共表执行适用门与 ER-06a 文档同步。仅纯记账尾提交适用终止链例外。 开工预检 version_surface_sync，发生 bump 时前后各复核一次。
**Implementation write set:** 生产 无。随附 AGENTS.md、CLAUDE.md；另含治理记账。
**Files likely touched:** 同写集。**行为落点:** 无。
**Docs and compatibility impact:** AGENTS.md、CLAUDE.md。本期不增加 Compose 执行或 GUI。
**Deliverables:** AGENTS.md、CLAUDE.md。　**Release write set:** N/A。
**Rollback mode:** revert　**Migration and rollback:** 未推送子卡或文档可单独撤回。
**Security and privacy:** GC-07/11/13。　**Performance budget:** 见 FB-15。　**Estimated scope:** S
**Version increment:** N/A（no-release）　**Release boundary:** no-release　**C/D coverage from:** self
**Granularity:** `type=docs; axis=Agent 治理文档交付; recovery=revert; complete=yes; self-contained=yes; AC=18/20; VER=2/20; landing=0; prod-files=0; scope=S; platforms=agnostic; deps=FB-08; writeset=序列化于 FB-08; release=no-release; split-from=FB-08; exception=N/A`

### Task FB-27 生产 Rust 静态安全审计门

**Task type:** audit　**Lifecycle / Acceptance:** done / complete　**Platform set:** agnostic
**Description:** 逐项保留对应断言的执行记录。 自 FB-08 拆出。
**Out of scope:** 限于本卡所列行为；产品后端归 DEFER。
**Current evidence:** 2026-12-13 18:57:41 UTC（`no-release` `main` CI 闭环 + 终版树计划级全量验收通过，Claude Code 签名提交 `LOCAL_SHA=REMOTE_SHA=bb85e522276d754c4c11ff32a6d6c31ff2c3df00d68f7a911995540fdf0ca6cb`，tree `06ad6112...`，`c8_parity.sh` 108 项 `efc68031...` exit 0，无新 tag/Release，`v0.1.0..v0.1.19` 20/20 保持不可变）：`CI` run `49149258173` **8/8 `success`**（`fmt-clippy` `151192123172`；`test ubuntu-latest` `151192123149` `96/96`、`macos-latest` `151192123060` `98/98`、`windows-latest` `151192123128` `101/101`；`idle-budget` `151192123087`/`151192123169`/`151192122820`；`idle-summary` `151193343186` `startup_latency summary version=0.1.19 linux_ms=1.450 macos_ms=7.699 windows_ms=8.049`）。并于干净 `bb85e522...` 树重建 `.env.test` 完成计划级全量验收：`fmt`、`clippy`（host/Linux/Windows）、10 次 `docs_check.py`、10 次 `panic_guard.py`（27 文件 0 违规）、`ci_guard` 6/6、`workflow_common`、`actionlint`、`version_surface_sync` 4/4（`971ca935...`）与全量 `nextest`（`329acbad...` `98/98`，2 slow，0 skipped，0 failed）全过（`verify-closure.md`），收口为 `done / complete`（40/40）。
**Dependencies:** FB-26　**Full-suite trigger:** N/A（计划级全量另行执行）
**Acceptance criteria:**

- [x] AC-1 禁止 panic!。
- [x] AC-2 禁止 todo!。
- [x] AC-3 禁止 unimplemented!。
- [x] AC-4 禁止 unreachable!。
- [x] AC-5 禁止 跨行 unwrap。
- [x] AC-6 禁止 未登记 expect。
- [x] AC-7 按 Rust 项边界排除 cfg(test)。
- [x] AC-8 Rust 字面量中的文本免扫描。
- [x] AC-9 Rust 注释中的文本免扫描。

**Verification:**

- [x] VER-1 [local:macos] `python3 "$checkdir/panic_guard.py" crates --rule panic`
- [x] VER-2 [local:macos] `python3 "$checkdir/panic_guard.py" crates --rule todo`
- [x] VER-3 [local:macos] `python3 "$checkdir/panic_guard.py" crates --rule unimplemented`
- [x] VER-4 [local:macos] `python3 "$checkdir/panic_guard.py" crates --rule unreachable`
- [x] VER-5 [local:macos] `python3 "$checkdir/panic_guard.py" crates --rule unwrap`
- [x] VER-6 [local:macos] `python3 "$checkdir/panic_guard.py" crates --rule expect`
- [x] VER-7 [local:macos] `python3 "$checkdir/panic_guard.py" crates --rule cfg`
- [x] VER-8 [local:macos] `python3 "$checkdir/panic_guard.py" crates --rule literal`
- [x] VER-9 [local:macos] `python3 "$checkdir/panic_guard.py" crates --rule comment`

#### 全局/公共 ER-04 门（不计入 G-03 卡特有上限）

依公共表执行适用门与 ER-06a 文档同步。仅纯记账尾提交适用终止链例外。 开工预检 version_surface_sync，发生 bump 时前后各复核一次。
**Implementation write set:** 生产 无。随附 docs/development/plan/plan-20261210-foundation-bootstrap.md；另含治理记账。
**Files likely touched:** 同写集。**行为落点:** 无。
**Docs and compatibility impact:** docs/development/plan/plan-20261210-foundation-bootstrap.md。本期不增加 Compose 执行或 GUI。
**Deliverables:** docs/development/plan/plan-20261210-foundation-bootstrap.md。　**Release write set:** N/A。
**Rollback mode:** revert　**Migration and rollback:** 未推送子卡或文档可单独撤回。
**Security and privacy:** GC-07/11/13。　**Performance budget:** 见 FB-15。　**Estimated scope:** S
**Version increment:** N/A（no-release）　**Release boundary:** no-release　**C/D coverage from:** self
**Granularity:** `type=audit; axis=生产 Rust 静态安全审计门; recovery=revert; complete=yes; self-contained=yes; AC=9/20; VER=9/20; landing=0; prod-files=0; scope=S; platforms=agnostic; deps=FB-26; writeset=序列化于 FB-26; release=no-release; split-from=FB-08; exception=N/A`

## 公共 D 组验证矩阵

发布者逐次按 `gh run list -R "$GH_REPO" --workflow ci.yml --commit "$REMOTE_SHA" --json databaseId,event,headBranch,headSha,conclusion` 选中 push/main；标签工作流同法按 release.yml、push、确切 tag 及解引用 SHA 筛选。再用 `gh run view "$run_id" -R "$GH_REPO" --json jobs` 逐 job 核对 success，禁止用缺失、cancelled、skipped 或旧 SHA 放行。PR 路径另记 pull_request 的 head SHA、merge 测试 SHA 与各 job；合入后的 main 和标签仍独立验收。
CI4 为 main 或 PR 的 fmt-clippy 与三端 test，各 job 必须 success。TAG3 为 release.yml/release 三个原生 build/upload job；VERIFY3 为 release.yml/verify-release 的三个原生下载 job（needs: release）。后一组按各 OS 分别保存下载资产名、校验、架构、执行版本、help、tag、解引用 SHA、run/job ID 与 UTC。FB-15 增加 idle-budget，FB-25 增加 idle-summary。以下均为公共 D 门，不计入卡特有 AC/VER。
| 卡 | workflow / event / ref | job | 期望 SHA | 资产 |
| --- | --- | --- | --- | --- |
| FB-01 | 家族本地提交 | 公共 A/B，记录本地签名 | 本地 SHA，经 FB-04 汇入发布树 | C/D 继承 FB-04 |
| FB-09 | 家族本地提交 | 公共 A/B，记录本地签名 | 本地 SHA，经 FB-04 汇入发布树 | C/D 继承 FB-04 |
| FB-02 | 家族本地提交 | 公共 A/B，记录本地签名 | 本地 SHA，经 FB-04 汇入发布树 | C/D 继承 FB-04 |
| FB-03 | 家族本地提交 | 公共 A/B，记录本地签名 | 本地 SHA，经 FB-04 汇入发布树 | C/D 继承 FB-04 |
| FB-33 | 家族本地提交 | 公共 A/B，记录本地签名 | 本地 SHA，经 FB-04 汇入发布树 | C/D 继承 FB-04 |
| FB-18 | 家族本地提交 | 公共 A/B，记录本地签名 | 本地 SHA，经 FB-04 汇入发布树 | C/D 继承 FB-04 |
| FB-21 | 家族本地提交 | 公共 A/B，记录本地签名 | 本地 SHA，经 FB-04 汇入发布树 | C/D 继承 FB-04 |
| FB-34 | 家族本地提交 | 公共 A/B，记录本地签名 | 本地 SHA，经 FB-04 汇入发布树 | C/D 继承 FB-04 |
| FB-10 | 家族本地提交 | 公共 A/B，记录本地签名 | 本地 SHA，经 FB-04 汇入发布树 | C/D 继承 FB-04 |
| FB-35 | 家族本地提交 | 公共 A/B，记录本地签名 | 本地 SHA，经 FB-04 汇入发布树 | C/D 继承 FB-04 |
| FB-28 | 家族本地提交 | 公共 A/B，记录本地签名 | 本地 SHA，经 FB-04 汇入发布树 | C/D 继承 FB-04 |
| FB-22 | 家族本地提交 | 公共 A/B，记录本地签名 | 本地 SHA，经 FB-04 汇入发布树 | C/D 继承 FB-04 |
| FB-29 | 家族本地提交 | 公共 A/B，记录本地签名 | 本地 SHA，经 FB-04 汇入发布树 | C/D 继承 FB-04 |
| FB-19 | 家族本地提交 | 公共 A/B，记录本地签名 | 本地 SHA，经 FB-04 汇入发布树 | C/D 继承 FB-04 |
| FB-30 | 家族本地提交 | 公共 A/B，记录本地签名 | 本地 SHA，经 FB-04 汇入发布树 | C/D 继承 FB-04 |
| FB-23 | 家族本地提交 | 公共 A/B，记录本地签名 | 本地 SHA，经 FB-04 汇入发布树 | C/D 继承 FB-04 |
| FB-31 | 家族本地提交 | 公共 A/B，记录本地签名 | 本地 SHA，经 FB-04 汇入发布树 | C/D 继承 FB-04 |
| FB-04 | ci.yml push main；release.yml push v0.1.0 | CI4、TAG3、VERIFY3 | C⑧ REMOTE_SHA = peel(v0.1.0) | v0.1.0 六份文件（v0.1.0 checkout@v4 失败，由 FIX-01 补齐实证） |
| FIX-01 | ci.yml push main；release.yml push v0.1.1 | CI4、TAG3、VERIFY3 | C⑧ REMOTE_SHA = peel(v0.1.1) | v0.1.1 六份文件（CI4 4/4 成功，release Windows 缺 shasum 失败，由 FIX-02 补齐实证） |
| FIX-02 | ci.yml push main；release.yml push v0.1.2 | CI4、TAG3、VERIFY3 | C⑧ REMOTE_SHA = peel(v0.1.2) | v0.1.2 六份文件 |
| FB-05 | ci.yml push main；release.yml push v0.1.3 | CI4、TAG3、VERIFY3 | C⑧ REMOTE_SHA = peel(v0.1.3) | v0.1.3 六份文件 |
| FB-11 | ci.yml push main；release.yml push v0.1.4 | CI4、TAG3、VERIFY3 | C⑧ REMOTE_SHA = peel(v0.1.4) | v0.1.4 六份文件 |
| FB-06 | ci.yml push main；release.yml push v0.1.5 | CI4、TAG3、VERIFY3 | C⑧ REMOTE_SHA = peel(v0.1.5) | v0.1.5 六份文件 |
| FB-16 | ci.yml push main；release.yml push v0.1.6 | CI4、TAG3、VERIFY3 | C⑧ REMOTE_SHA = peel(v0.1.6) | v0.1.6 六份文件 |
| FB-24 | ci.yml push main；release.yml push v0.1.7 | CI4、TAG3、VERIFY3 | C⑧ REMOTE_SHA = peel(v0.1.7) | v0.1.7 六份文件 |
| FB-36 | ci.yml push main；release.yml push v0.1.8 | CI4、TAG3、VERIFY3 | C⑧ REMOTE_SHA = peel(v0.1.8) | v0.1.8 六份文件 |
| FB-12 | ci.yml push main；release.yml push v0.1.9 | CI4、TAG3、VERIFY3 | C⑧ REMOTE_SHA = peel(v0.1.9) | v0.1.9 六份文件 |
| FB-32 | ci.yml push main；release.yml push v0.1.10 | CI4、TAG3、VERIFY3 | C⑧ REMOTE_SHA = peel(v0.1.10) | v0.1.10 六份文件 |
| FB-17 | ci.yml push main；release.yml push v0.1.11 | CI4、TAG3、VERIFY3 | C⑧ REMOTE_SHA = peel(v0.1.11) | v0.1.11 六份文件 |
| FB-14 | ci.yml push main；release.yml push v0.1.12 | CI4、TAG3、VERIFY3 | C⑧ REMOTE_SHA = peel(v0.1.12) | v0.1.12 六份文件（Release 6/6 成功，Windows CI 5 项 cli_daemon_serve 因 ConPTY AllocConsole 失败，由 FIX-03 补齐实证） |
| FIX-03 | ci.yml push main；release.yml push v0.1.13 | CI4、TAG3、VERIFY3 | C⑧ REMOTE_SHA = peel(v0.1.13) | v0.1.13 六份文件 |
| FB-07 | ci.yml push main；release.yml push v0.1.14 | CI4、TAG3、VERIFY3 | C⑧ REMOTE_SHA = peel(v0.1.14) | v0.1.14 六份文件 |
| FB-20 | ci.yml push main；release.yml push v0.1.15 | CI4、TAG3、VERIFY3 | C⑧ REMOTE_SHA = peel(v0.1.15) | v0.1.15 六份文件 |
| FB-13 | ci.yml push main；release.yml push v0.1.16 | CI4、TAG3、VERIFY3 | C⑧ REMOTE_SHA = peel(v0.1.16) | v0.1.16 六份文件（Release 6/6 成功，Windows CI cli_events::exit 由 FIX-04 补齐实证） |
| FIX-04 | ci.yml push main；release.yml push v0.1.17 | CI4、TAG3、VERIFY3 | C⑧ REMOTE_SHA = peel(v0.1.17) | v0.1.17 六份文件 |
| FB-15 | ci.yml push main；release.yml push v0.1.18 | CI4、TAG3、VERIFY3、idle-budget | C⑧ REMOTE_SHA = peel(v0.1.18) | v0.1.18 六份文件 |
| FB-25 | ci.yml push main；release.yml push v0.1.19 | CI4、TAG3、VERIFY3、idle-budget、idle-summary | C⑧ REMOTE_SHA = peel(v0.1.19) = f8e27f04e0aa223edb0631d67c217132bb9a26c1ad8c35648f03b88befed7865 | v0.1.19 六份文件（CI `49140986850` 8/8 & Release `49141134800` 6/6 全绿；三端 startup_latency `linux=0.943ms`/`macos=13.150ms`/`windows=10.077ms`） |
| FB-08 | ci.yml push main | CI4、idle-budget、idle-summary | bf59596db964f53836aef465ea0204800bcb1241575f752c7b43bb91356cc3dd | 无（CI `49144374243` **8/8** `success`：`96`/`98`/`101`、三端 `idle-budget` & `idle-summary` `linux=1.303ms`/`macos=5.167ms`/`windows=10.737ms`） |
| FB-26 | ci.yml push main | CI4、idle-budget、idle-summary | a067257f207e925d3f50abedd9c5bcfdbff2faec71cf274b889776fd80a9815f | 无（CI `49146914841` **8/8** `success`：`96`/`98`/`101`、三端 `idle-budget` & `idle-summary` `linux=1.496ms`/`macos=7.118ms`/`windows=10.641ms`） |
| FB-27 | ci.yml push main | CI4、idle-budget、idle-summary | bb85e522276d754c4c11ff32a6d6c31ff2c3df00d68f7a911995540fdf0ca6cb | 无（CI `49149258173` **8/8** `success`：`96`/`98`/`101`、三端 `idle-budget` & `idle-summary` `linux=1.450ms`/`macos=7.699ms`/`windows=8.049ms`） |
| 纯记账 | ci.yml push main | 同末版 CI | 记账 SHA | 例行同步补记 |
| PR | ci.yml pull_request | 当期 CI jobs | 核对 head 与 merge 测试树 | 合入后再核对 main |

每个版本 V 含前导 v。精确资产集合如下，摘要文件需与归档来自同一平台任务：
| 目标 | 归档 | 校验文件 |
|---|---|---|
| Linux x86_64 | midway-{V}-x86_64-unknown-linux-gnu.tar.gz | midway-{V}-x86_64-unknown-linux-gnu.tar.gz.sha256 |
| macOS arm64 | midway-{V}-aarch64-apple-darwin.tar.gz | midway-{V}-aarch64-apple-darwin.tar.gz.sha256 |
| Windows x86_64 | midway-{V}-x86_64-pc-windows-msvc.zip | midway-{V}-x86_64-pc-windows-msvc.zip.sha256 |

## 测试矩阵

| 层级 | 具名命令或平台证据 | 归属 |
|---|---|---|
| 隔离/错误/版本 | paths_isolation、error_catalog、cli_version、version_surface_sync；按卡内 nextest 精确过滤 | FB-01/09/02 |
| 工作流 | ci_guard、rel_guard、actionlint、有效 profile；发布后在原生 verify-release job 复核 | FB-03/33/18/21/34/10/35/28/22/29/19/30/23/31/04 |
| 状态/配置 | schema_load、config_paths；三端按平台精确过滤 | FB-05/11 |
| 安全/传输 | macOS 与 Linux 的 uds；Windows 的 named_pipe，含真实 GetSecurityInfo | FB-06/16 |
| 协议/恢复 | codec_envelope、codec_malformed、daemon_dispatch、daemon_events、daemon_lifecycle；四字节 BE，超 1 MiB 为 MW-IPC-003，畸形帧 MW-IPC-004、深度超过 32 为 MW-IPC-006 | FB-24/36/12/32/17 |
| CLI | cli_daemon_serve、cli_status、cli_errors、cli_events；指定用户入口按卡验收 | FB-14/07/20/13 |
| 性能 | 当前树 release binary；三端 idle_budget 的 CPU、RSS 独立判定，idle-summary 核验三端启动延迟记录 | FB-15/25 |
| 文档/守卫 | docs_check 各模式、panic_guard；live/gated 宿主运行时 N/A | FB-08/26/27 |
## 追溯表

| 卡 | 长期归属 | 实现落点 | 测试或交付 |
| --- | --- | --- | --- |
| FB-01 | MW-01 | Workspace 骨架与 Core 错误/Lint 基座 | paths_isolation |
| FB-09 | MW-01 | 错误目录、脱敏类型与 Tracing 基座 | error_catalog |
| FB-02 | MW-01 | CLI 骨架与 JSON 信封基础设施 | cli_version |
| FB-03 | MW-01 | Nextest 配置与 CI 触发条件 | 工作流分段验证 |
| FB-33 | MW-01 | CI Format 与 Clippy 步骤 | 工作流分段验证 |
| FB-18 | MW-01 | CI 三端矩阵与 Bash 环境 | 工作流分段验证 |
| FB-21 | MW-01 | CI Nextest 安装与版本校验 | 工作流分段验证 |
| FB-34 | MW-01 | CI Nextest 执行与本地复演 | 工作流分段验证 |
| FB-10 | MW-01 | Release 标签触发与作业上下文 | 工作流分段验证 |
| FB-35 | MW-01 | Release 三端矩阵与目标环境 | 工作流分段验证 |
| FB-28 | MW-01 | Release Nextest 固定校验、Parity 与构建 | 工作流分段验证 |
| FB-22 | MW-01 | Release 精确路径打包、摘要与本地预演 | 工作流分段验证 |
| FB-29 | MW-01 | Release 等待发布、资产上传与十步顺序门 | 工作流分段验证 |
| FB-19 | MW-01 | verify-release 只读上下文与目标环境变量 | 工作流分段验证 |
| FB-30 | MW-01 | verify-release 三端矩阵、下载与严格摘要核验 | 工作流分段验证 |
| FB-23 | MW-01 | verify-release 归档成员核查、提取与原生架构检查 | 工作流分段验证 |
| FB-31 | MW-01 | verify-release 版本/帮助校验、七步顺序与原生复演 | 工作流分段验证 |
| FB-04 | MW-01 | v0.1.0 基线发布验证 | v0.1.0 Release |
| FIX-01 | MW-01 | 升级 actions/checkout@v6 与 semver 根版本测试（前滚修复 FB-04） | paths_isolation + v0.1.1 Release |
| FIX-02 | MW-01 | 移植 Release checksum 与 integrity 至 Python hashlib（前滚修复 FIX-01） | rel_guard + v0.1.2 Release |
| FB-05 | MW-01 | 状态/配置 Schema 与核心加载逻辑 | schema_load |
| FB-11 | MW-01 | 跨平台目录解析、安全权限与 TOML 解析 | config_paths |
| FB-06 | MW-01 | Unix UDS 本地 IPC 传输层 | uds |
| FB-16 | MW-01 | Windows Named Pipe 传输与 DACL 校验 | named_pipe |
| FB-24 | MW-01 | IPC 信封编解码与边界 | codec_envelope |
| FB-36 | MW-01 | IPC 畸形输入拒绝 | codec_malformed |
| FB-12 | MW-01 | Daemon 请求分派与版本协商 | daemon_dispatch |
| FB-32 | MW-01 | Daemon 事件广播与滞后通知 | daemon_events |
| FB-17 | MW-01 | Daemon PID/Socket 生命周期与陈旧恢复 | daemon_lifecycle |
| FB-14 | MW-01 | midway daemon serve 子命令与接线 | cli_daemon_serve |
| FIX-03 | MW-01 | 修复 Windows ConPTY 下 cli_daemon_serve 控制台检测（前滚修复 FB-14） | cli_daemon_serve + v0.1.13 Release |
| FB-07 | MW-01 | midway daemon status 主路径 | cli_status |
| FB-20 | MW-01 | CLI 统一错误格式化与退出码映射 | cli_errors |
| FB-13 | MW-01 | midway daemon events 事件流入口 | cli_events |
| FIX-04 | MW-01 | 修复 Windows NamedPipeStream 客户端断开连接 EOF 映射（前滚修复 FB-13） | transport::windows + cli_events + v0.1.17 Release |
| FB-15 | MW-01 | 三端 60s 空闲 CPU/RSS 基准门 | idle_budget |
| FB-25 | MW-01 | 三端 Daemon 启动延迟基准与汇总门 | startup_latency |
| FB-08 | MW-01 | 用户与架构文档交付 | 三份文档 |
| FB-26 | MW-01 | Agent 治理文档交付 | 治理文档 |
| FB-27 | MW-01 | 生产 Rust 静态安全审计门 | 静态审计 |
## 里程碑验收与回滚
| 里程碑 | 门槛 |
|---|---|
| M0 | 固定 R7 审查对象，OpenCode 与 Hermes 均 PASS 后开工。 |
| M1 | REL-01 十七个子卡本地交付，FB-04 经 C①–⑨、CI4、TAG3、VERIFY3，取得首版实际证据。 |
| M2 | 十五个独立 patch 均通过公共 D，性能结果齐备，FB-08、26、27 实质交付、最终树全量及记账闭环。 |

### 逐版本降级矩阵

先停当前服务，验证目标制品摘要与版本，使用同版本 CLI 和 daemon，不覆盖不兼容用户数据。保留已发制品；首次公开发布前可逆序撤回子卡。
| 当前版本 | 新增能力 | 降级后可用范围 |
| --- | --- | --- |
| v0.1.0 | v0.1.0 基线发布验证 | 无旧版，可卸载并保留配置（注：远端 `checkout@v4` 失败，已由 `v0.1.1` 前滚修复） |
| v0.1.1 | `FIX-01` 工作流 SHA-256 检出与 semver 测试修复 | 回退受 `checkout@v4` 限制的 `v0.1.0`（注：CI4 4/4 成功，release Windows 缺 `shasum` 由 `v0.1.2` 前滚修复） |
| v0.1.2 | `FIX-02` 移植 Release checksum 与 integrity 至 Python hashlib | 回退 `v0.1.1`（受 Windows `shasum` 缺失影响） |
| v0.1.3 | 状态/配置 Schema 与核心加载逻辑 | 回退 v0.1.2，仅使用该版已交付的接口 |
| v0.1.4 | 跨平台目录解析、安全权限与 TOML 解析 | 回退 v0.1.3，仅使用该版已交付的接口 |
| v0.1.5 | Unix UDS 本地 IPC 传输层 | 回退 v0.1.4，仅使用该版已交付的接口 |
| v0.1.6 | Windows Named Pipe 传输与 DACL 校验 | 回退 v0.1.5，仅使用该版已交付的接口 |
| v0.1.7 | IPC 信封编解码与边界 | 回退 v0.1.6，仅使用该版已交付的接口 |
| v0.1.8 | IPC 畸形输入拒绝 | 回退 v0.1.7，仅使用该版已交付的接口 |
| v0.1.9 | Daemon 请求分派与版本协商 | 回退 v0.1.8，仅使用该版已交付的接口 |
| v0.1.10 | Daemon 事件广播与滞后通知 | 回退 v0.1.9，仅使用该版已交付的接口 |
| v0.1.11 | Daemon PID/Socket 生命周期与陈旧恢复 | 回退 v0.1.10，仅使用该版已交付的接口 |
| v0.1.12 | midway daemon serve 子命令与接线 | 回退 v0.1.11，仅使用该版已交付的接口（注：Release 6/6 成功，Windows CI cli_daemon_serve ConPTY 测试由 v0.1.13 前滚修复） |
| v0.1.13 | `FIX-03` 修复 Windows ConPTY 下 cli_daemon_serve 控制台检测 | 回退 v0.1.12（受 Windows CI ConPTY 测试夹具 `AllocConsole` 限制） |
| v0.1.14 | midway daemon status 主路径 | 回退 v0.1.13，仅使用该版已交付的接口 |
| v0.1.15 | CLI 统一错误格式化与退出码映射 | 回退 v0.1.14，仅使用该版已交付的接口 |
| v0.1.16 | midway daemon events 事件流入口 | 回退 v0.1.15，仅使用该版已交付的接口（注：Release 6/6 成功，Windows CI cli_events::exit 客户端 DisconnectNamedPipe EOF 映射由 v0.1.17 前滚修复） |
| v0.1.17 | `FIX-04` 修复 Windows NamedPipeStream 客户端断开连接 EOF 映射 | 回退 v0.1.16（受 Windows NamedPipe `DisconnectNamedPipe` 返回 `ERROR_PIPE_NOT_CONNECTED` 影响） |
| v0.1.18 | 三端 60s 空闲 CPU/RSS 基准门 | 回退 v0.1.17，仅使用该版已交付的接口 |
| v0.1.19 | 三端 Daemon 启动延迟基准与汇总门 | 回退 v0.1.18，仅使用该版已交付的接口 |
### 故障恢复矩阵
| 故障 | 恢复与验证 |
|---|---|
| 端点残留 | 比对所有者、PID 与进程启动身份，活实例拒绝接管；恢复后重跑 daemon_lifecycle。 |
| 隔离环境缺失 | 退出并从样例创建私有环境，验证宿主状态未变。 |
| 发布中断 | 按 C⑧ SHA、tag、Release 和摘要对账；只重试缺失的同源制品，冲突停止并前滚。 |

## 风险登记
| 风险 | 承接与控制 |
|---|---|
| 版本共同漂移 | FB-02 独立定值断言，FB-04 重查；后续每卡三次 parity。 |
| CI 假绿 | FB-03/33/18/21/34/10/35/28/22/29/19/30/23/31 固定 runner、事件及版本，唯一发布者按公共 D 表逐 job 核验。 |
| 资源/权限泄漏 | FB-06、16、17 测对端身份及残留，FB-13 测取消，FB-15 测空闲资源。 |

## 性能与容量摘要
单帧不超过 1 MiB、JSON 深度不超过 32；错误映射 O(1)，事件环容量 256。Status 单次业务往返。FB-15 在每端记录 release daemon 的 60 秒空闲 RSS 峰值与进程 CPU 时间增量，CPU 百分比 = 100 × CPU 秒数 / 实际墙钟秒数。阈值严格小于 32 MiB、0.5%；CI 资源噪声应记录，超标须复核修正并重跑，不以本机代替其他平台。
- **三端 60s 空闲预算实测（远低于 `< 32 MiB` 与 `< 0.5%` 阈值）：** `v0.1.18`（`CI 49135680483`）Linux `0.000000%` CPU / `3.343750–3.355469 MiB` Peak RSS、macOS `0.000000%` / `6.531250 MiB`、Windows `0.000000%` / `5.726562–5.792969 MiB`；`v0.1.19`（`CI 49140986850`）Linux `0.000000%` / `3.375000–3.453125 MiB`、macOS `0.000000%` / `6.531250 MiB`、Windows `0.000000%–0.051187%` / `5.722656–5.730469 MiB`。
- **三端 Daemon 启动至 ready 延迟实测（`idle-summary` 汇总全过）：** `v0.1.19`（`CI 49140986850`）Linux `0.943 ms`（`943 us`）、macOS `13.150 ms`（`13149 us`）、Windows `10.077 ms`（`10077 us`）；`FB-27` 终版代码树（`CI 49149258173`）Linux `1.450 ms`（`1449 us`）、macOS `7.699 ms`（`7699 us`）、Windows `8.049 ms`（`8048 us`）。

## 兼容与文档收口
| 项目 | 逐项核对 |
|---|---|
| 兼容矩阵、GUI | FB-08 发布分级骨架，GUI N/A。 |
| CLI 用户文档、错误目录 | version 与 daemon serve/status/events 各自 zh-CN，错误注册与示例逐项对齐。 |
| 开发文档、贡献入口 | IPC、CI/Release、架构与双入口指引由所属卡交付。 |
| 测试索引、Cargo 注册 | 新目标登记平台、环境、作用；非自动发现目标显式注册。 |
| 路线图、台账 | 首次切片合入登记进展；所有门齐备后更新长期能力及完成清单。 |

## 独立评审记录 (Review log)
| 轮次 | 评审者 | 对象 | 结论 | P0/P1 | P2 | 处置 |
|---|---|---|---|---|---|---|
| R1 | OpenCode | 日期计划 2a5f107fed1ecd49001891e3f4218be2a85701aa386f4c7f6a6209e278cc0ca6、台账、路线图 | FAIL | 0 / 12 项已修订 | 5 项已修订 | opencode-review-r1.md，2026-12-10 07:00:22 UTC |
| R1 | Hermes | 同一日期计划 SHA、台账、路线图 | FAIL | 0 / 8 项已修订 | 4 项已修订 | hermes-review-r1.md，2026-12-10 07:00:22 UTC |
| R2 | OpenCode | 原 13 卡计划 SHA-256 29d75d0d7676b4b0f02ca290bd83ac040aad96f5b9c07819ea57e208813519df、台账、路线图 | FAIL | 0 / 8 项已修订 | 3 项已修订 | opencode-review-r2.md，2026-12-10 07:16:03 UTC |
| R2 | Hermes | 原 13 卡计划 SHA-256 29d75d0d7676b4b0f02ca290bd83ac040aad96f5b9c07819ea57e208813519df、台账、路线图 | FAIL | 0 / 4 项已修订 | 4 项已修订 | hermes-review-r2.md，2026-12-10 07:16:03 UTC |
| R3 | OpenCode | 日期计划 d4255221df3572c7a0d4c1e848ed20299a877aa637dd3657bca9fd999315fd19、台账、路线图 | FAIL | 0 / 3 项整改 | 3 项整改 | opencode-review-r3.md |
| R3 | Hermes | 日期计划 d4255221df3572c7a0d4c1e848ed20299a877aa637dd3657bca9fd999315fd19、台账、路线图 | FAIL | 0 / 1 项整改 | 2 项整改 | hermes-review-r3.md |
| R4 | OpenCode | 2026-12-10 07:48 UTC | FAIL | 0 / 2 项整改 | 5 项整改 | opencode-review-r4.md |
| R4 | Hermes | 2026-12-10 07:54 UTC | FAIL | 0 / 2 项整改 | 5 项整改 | hermes-review-r4.md |
| R5 | OpenCode | 31 卡稿 | FAIL | 0 / 2 项整改 | 2 项整改 | opencode-review-r5.md |
| R5 | Hermes | 31 卡稿 | FAIL | 0 / 0 项整改 | 2 项整改 | hermes-review-r5.md |
| R6 | OpenCode | 36 卡稿 | FAIL | 0 / 3 | 0 | opencode-review-r6.md |
| R6 | Hermes | 36 卡稿 | PASS | 0 / 0 | 0 | hermes-review-r6.md |
| R7 | OpenCode | FB-03/24/34 修订稿（SHA-256 34947a0958bdf901904c7296c4961fbe9eb08d58fec73ed1adea4b5837842d53） | PASS | 0 / 0 | 0 | opencode-review-r7.md（368/368 实测），记账于 2026-12-11 06:51:31 UTC |
| R7 | Hermes | FB-03/24/34 修订稿（SHA-256 34947a0958bdf901904c7296c4961fbe9eb08d58fec73ed1adea4b5837842d53） | PASS | 0 / 0 | 0 | hermes-review-r7.md（全量终端实测），记账于 2026-12-11 06:51:31 UTC |
| FB-01 R1 | OpenCode | FB-01 实施树（基于 HEAD 33bc6aca...） | FAIL | 0 / 1（Windows 管道名不唯一） | 1（根自身可通过） | review-fb01-opencode-r1.md；已在 R2 修复两项 |
| FB-01 R1 | Hermes | FB-01 实施树（基于 HEAD 33bc6aca...） | PASS | 0 / 0 | 1（P2-01 根自身可通过） | review-fb01-hermes-r1.md；已在 R2 一并修复并重新送审 |
| FB-01 R2 | OpenCode | FB-01 修复树（基于 HEAD 33bc6aca...） | PASS | 0 / 0 | 0 | review-fb01-opencode-r2.md（R1 P1/P2 已关闭，7/7 实测），记账于 2026-12-11 14:41:00 UTC |
| FB-01 R2 | Hermes | FB-01 修复树（基于 HEAD 33bc6aca...） | PASS | 0 / 0 | 0 | review-fb01-hermes-r2.md（R1 P1/P2 已关闭，7/7 实测），记账于 2026-12-11 14:41:00 UTC |
| FB-09 R1 | OpenCode | FB-09 实施树（基于 FB-01 SHA01 e6ffbc13...） | PASS | 0 / 0 | 0 | review-fb09-opencode-r1.md（6/6 error_catalog 实测），记账于 2026-12-11 14:52:11 UTC |
| FB-09 R1 | Hermes | FB-09 实施树（基于 FB-01 SHA01 e6ffbc13...） | PASS | 0 / 0 | 0 | review-fb09-hermes-r1.md（6/6 error_catalog 实测），记账于 2026-12-11 14:52:11 UTC |
| FB-02 R1 | OpenCode | FB-02 实施树（基于 FB-09 SHA09 58e76a71...） | PASS | 0 / 0 | 0 | review-fb02-opencode-r1.md（7/7 CLI/version_surface_sync 实测），记账于 2026-12-11 15:05:18 UTC |
| FB-02 R1 | Hermes | FB-02 实施树（基于 FB-09 SHA09 58e76a71...） | PASS | 0 / 0 | 0 | review-fb02-hermes-r1.md（7/7 CLI/version_surface_sync 实测），记账于 2026-12-11 15:05:18 UTC |
| FB-03 R1 | OpenCode | FB-03 实施树（基于 FB-02 SHA02 2b36c0c1...） | FAIL | 0 / 1（DEP-FB-02 缺 runner 配额/状态、tag/Release 与 contents:write 明细） | 0 | review-fb03-opencode-r1.md；已补齐 DEP-FB-02 完整 API 核验与边界说明并送 R2 |
| FB-03 R1 | Hermes | FB-03 实施树（基于 FB-02 SHA02 2b36c0c1...） | PASS | 0 / 0 | 0 | review-fb03-hermes-r1.md；因 R1 修改计划 DEP-FB-02 证据，按 ER-05 重送 R2 |
| FB-03 R2 | OpenCode | FB-03 实施树 + DEP-FB-02 补证（基于 FB-02 SHA02 2b36c0c1...） | PASS | 0 / 0 | 0 | review-fb03-opencode-r2.md（R1 P1 已关闭），记账于 2026-12-11 15:22:39 UTC |
| FB-03 R2 | Hermes | FB-03 实施树 + DEP-FB-02 补证（基于 FB-02 SHA02 2b36c0c1...） | PASS | 0 / 0 | 0 | review-fb03-hermes-r2.md（R1 P1 已关闭），记账于 2026-12-11 15:22:39 UTC |
| FB-33 R1 | OpenCode | FB-33 实施树（基于 FB-03 SHA03 37efb834...） | PASS | 0 / 0 | 0 | review-fb33-opencode-r1.md（style/events/actionlint/workflow_common 实测），记账于 2026-12-11 15:34:26 UTC |
| FB-33 R1 | Hermes | FB-33 实施树（基于 FB-03 SHA03 37efb834...） | PASS | 0 / 0 | 0 | review-fb33-hermes-r1.md（style/events/actionlint/workflow_common 实测），记账于 2026-12-11 15:34:26 UTC |
| FB-18 R1 | OpenCode | FB-18 实施树（基于 FB-33 SHA33 1272db39...） | PASS | 0 / 0 | 0 | review-fb18-opencode-r1.md（matrix/shell/style/events/actionlint/workflow_common 实测），记账于 2026-12-11 15:42:39 UTC |
| FB-18 R1 | Hermes | FB-18 实施树（基于 FB-33 SHA33 1272db39...） | PASS | 0 / 0 | 0 | review-fb18-hermes-r1.md（matrix/shell/style/events/actionlint/workflow_common 实测），记账于 2026-12-11 15:42:39 UTC |
| FB-21 R1 | OpenCode | FB-21 实施树（基于 FB-18 SHA18 cf1e322a...） | PASS | 0 / 0 | 0 | review-fb21-opencode-r1.md（version/matrix/shell/style/events/nextest.sh 实测），记账于 2026-12-11 15:48:46 UTC |
| FB-21 R1 | Hermes | FB-21 实施树（基于 FB-18 SHA18 cf1e322a...） | PASS | 0 / 0 | 0 | review-fb21-hermes-r1.md（version/matrix/shell/style/events/nextest.sh 实测），记账于 2026-12-11 15:48:46 UTC |
| FB-34 R1 | OpenCode | FB-34 实施树（基于 FB-21 SHA21 0c50e713...） | PASS | 0 / 0 | 0 | review-fb34-opencode-r1.md（tests..events/nextest.sh/20 实测全绿），记账于 2026-12-11 16:01:12 UTC |
| FB-34 R1 | Hermes | FB-34 实施树（基于 FB-21 SHA21 0c50e713...） | PASS | 0 / 0 | 0 | review-fb34-hermes-r1.md（tests..events/nextest.sh/20 实测全绿），记账于 2026-12-11 16:01:12 UTC |
| FB-10 R1 | OpenCode | FB-10 实施树（基于 FB-34 SHA34 b515891e...） | PASS | 0 / 0 | 0 | review-fb10-opencode-r1.md（events/actionlint/workflow_common 实测），记账于 2026-12-11 16:07:29 UTC |
| FB-10 R1 | Hermes | FB-10 实施树（基于 FB-34 SHA34 b515891e...） | PASS | 0 / 0 | 0 | review-fb10-hermes-r1.md（events/actionlint/workflow_common 实测），记账于 2026-12-11 16:07:29 UTC |
| FB-35 R1 | OpenCode | FB-35 实施树（基于 FB-10 SHA10 73533389...） | PASS | 0 / 0 | 0 | review-fb35-opencode-r1.md（matrix/events/actionlint/workflow_common 实测），记账于 2026-12-11 16:14:05 UTC |
| FB-35 R1 | Hermes | FB-35 实施树（基于 FB-10 SHA10 73533389...） | PASS | 0 / 0 | 0 | review-fb35-hermes-r1.md（matrix/events/actionlint/workflow_common 实测），记账于 2026-12-11 16:14:05 UTC |
| FB-28 R1 | OpenCode | FB-28 实施树（基于 FB-35 SHA35 0ba6a853...） | PASS | 0 / 0 | 0 | review-fb28-opencode-r1.md（pin/build/matrix/events/actionlint/workflow_common 实测），记账于 2026-12-11 16:20:12 UTC |
| FB-28 R1 | Hermes | FB-28 实施树（基于 FB-35 SHA35 0ba6a853...） | PASS | 0 / 0 | 0 | review-fb28-hermes-r1.md（pin/build/matrix/events/actionlint/workflow_common 实测），记账于 2026-12-11 16:20:12 UTC |
| FB-22 R1 | OpenCode | FB-22 实施树（基于 FB-28 SHA28 f6b3e982...） | PASS | 0 / 0 | 0 | review-fb22-opencode-r1.md（linux..events 含 dry 实测），记账于 2026-12-11 16:27:25 UTC |
| FB-22 R1 | Hermes | FB-22 实施树（基于 FB-28 SHA28 f6b3e982...） | PASS | 0 / 0 | 0 | review-fb22-hermes-r1.md（linux..events 含 dry 实测），记账于 2026-12-11 16:27:25 UTC |
| FB-29 R1 | OpenCode | FB-29 实施树（基于 FB-22 SHA22 08baaf8c...） | PASS | 0 / 0 | 0 | review-fb29-opencode-r1.md（assets/order..events 10 模式实测），记账于 2026-12-11 16:33:27 UTC |
| FB-29 R1 | Hermes | FB-29 实施树（基于 FB-22 SHA22 08baaf8c...） | PASS | 0 / 0 | 0 | review-fb29-hermes-r1.md（assets/order..events 10 模式实测），记账于 2026-12-11 16:33:27 UTC |
| FB-19 R1 | OpenCode | FB-19 实施树（基于 FB-29 SHA29 fb243a32...） | PASS | 0 / 0 | 0 | review-fb19-opencode-r1.md（needs/assets/order/actionlint/workflow_common 实测），记账于 2026-12-11 16:42:25 UTC |
| FB-19 R1 | Hermes | FB-19 实施树（基于 FB-29 SHA29 fb243a32...） | PASS | 0 / 0 | 0 | review-fb19-hermes-r1.md（needs/assets/order/actionlint/workflow_common 实测），记账于 2026-12-11 16:42:25 UTC |
| FB-30 R1 | OpenCode | FB-30 实施树（基于 FB-19 SHA19 342ddc94...） | PASS | 0 / 0 | 0 | review-fb30-opencode-r1.md（verify_matrix/download/integrity/needs/assets/order/actionlint/workflow_common 实测），记账于 2026-12-11 16:51:12 UTC |
| FB-30 R1 | Hermes | FB-30 实施树（基于 FB-19 SHA19 342ddc94...） | PASS | 0 / 0 | 0 | review-fb30-hermes-r1.md（verify_matrix/download/integrity/needs/assets/order/actionlint/workflow_common 实测），记账于 2026-12-11 16:51:12 UTC |
| FB-23 R1 | OpenCode | FB-23 实施树（基于 FB-30 SHA30 12794f90...） | PASS | 0 / 0 | 0 | review-fb23-opencode-r1.md（inspect_archive/extract/arch/verify_matrix/download/integrity/needs/actionlint/workflow_common 实测），记账于 2026-12-11 16:59:19 UTC |
| FB-23 R1 | Hermes | FB-23 实施树（基于 FB-30 SHA30 12794f90...） | PASS | 0 / 0 | 0 | review-fb23-hermes-r1.md（inspect_archive/extract/arch/verify_matrix/download/integrity/needs/actionlint/workflow_common 实测），记账于 2026-12-11 16:59:19 UTC |
| FB-31 R1 | OpenCode | FB-31 实施树（基于 FB-23 SHA23 ae7eef9a...） | PASS | 0 / 0 | 0 | review-fb31-opencode-r1.md（version/help/verify/native/actionlint/workflow_common 实测），记账于 2026-12-11 17:09:54 UTC |
| FB-31 R1 | Hermes | FB-31 实施树（基于 FB-23 SHA23 ae7eef9a...） | PASS | 0 / 0 | 0 | review-fb31-hermes-r1.md（version/help/verify/native/actionlint/workflow_common 实测），记账于 2026-12-11 17:09:54 UTC |
| FB-04 R1 | OpenCode | FB-04 发布前候选树（基于 FB-31 SHA31 fbd85a46... + Cargo.lock + plan-long.md） | PASS | 0 / 0 | 0 | review-fb04-opencode-r1.md（17-SHA 链/签名/baseline/DEP-FB-02/C①–⑥ 20/20/install/notes 实测），记账于 2026-12-11 17:19:00 UTC |
| FB-04 R1 | Hermes | FB-04 发布前候选树（基于 FB-31 SHA31 fbd85a46... + Cargo.lock + plan-long.md） | PASS | 0 / 0 | 0 | review-fb04-hermes-r1.md（17-SHA 链/签名/baseline/DEP-FB-02/C①–⑥ 20/20/install/notes 实测），记账于 2026-12-11 17:19:00 UTC |
| FIX-01 R1 | OpenCode | FIX-01 实施树（`v0.1.1`，9 文件） | FAIL | 0 / 0 | 1（`plan-long.md:147` 概述未同步 37 卡 / `v0.1.0..v0.1.16`） | review-fix01-opencode-r1.md；已修正并送 R2 |
| FIX-01 R1 | Hermes | FIX-01 实施树（`v0.1.1`，9 文件） | FAIL | 0 / 1（`:204` 仍写 36 卡 630 卡对 & `plan-long.md:147` 未同步） | 0 | review-fix01-hermes-r1.md；已修正 `:3`/`:42-43`/`:204` 与 `plan-long.md:147` 并送 R2 |
| FIX-01 R2 | OpenCode | FIX-01 R1 修正后最终树（`v0.1.1`，9 文件） | PASS | 0 / 0 | 0 | review-fix01-opencode-r2.md（R1 P2 关闭、37 卡/666 卡对、`version_surface_sync` 4/4、`paths_isolation` 7/7 实测），记账于 2026-12-11 17:45:47 UTC |
| FIX-01 R2 | Hermes | FIX-01 R1 修正后最终树（`v0.1.1`，9 文件） | PASS | 0 / 0 | 0 | review-fix01-hermes-r2.md（P1-01 关闭、`plan-long.md` & `plan-status.md` 一致、`version_surface_sync` 4/4、`paths_isolation` 7/7 实测），记账于 2026-12-11 17:45:47 UTC |
| FIX-02 R1 | OpenCode | FIX-02 最终候选树（`v0.1.2`，7 文件） | PASS | 0 / 0 | 0 | review-fix02-opencode-r1.md（`rel_guard` 22/22 + `dry` + `native`、108B ASCII LF 复演与 CRLF/篡改拒绝、`rel_guard.py`/`docs_check.py` 字节级一致、38 卡/703 卡对、`v0.1.0`/`v0.1.1` 不可变），记账于 2026-12-11 18:18:29 UTC |
| FIX-02 R1 | Hermes | FIX-02 最终候选树（`v0.1.2`，7 文件） | PASS | 0 / 0 | 0 | review-fix02-hermes-r1.md（`version_surface_sync` 4/4、`ci_guard` 6/6、`rel_guard` 20+dry、`actionlint`、`workflow_common`、38 卡/`v0.1.0..v0.1.17` 核验一致），记账于 2026-12-11 18:18:29 UTC |
| FB-05 R1 | OpenCode | FB-05 最终候选树（`v0.1.3`，11 文件） | PASS | 0 / 0 | 0 | review-fb05-opencode-r1.md（`schema_load` 5/5、`version_surface_sync` 4/4、`panic_guard` 0、`fmt`/`clippy` exit 0、`untagged, deny_unknown_fields`、`FIX-02` D 组核验一致），记账于 2026-12-12 04:58:00 UTC |
| FB-05 R1 | Hermes | FB-05 最终候选树（`v0.1.3`，11 文件） | PASS | 0 / 0 | 0 | review-fb05-hermes-r1.md（`schema_load` 5/5、`version_surface_sync` 4/4、`panic_guard` 0、`fmt`/`clippy` exit 0、5 份文档 32 链/锚与 20/38 + 1 台账一致），记账于 2026-12-12 04:58:00 UTC |
| FB-11 R1 | OpenCode | FB-11 候选树（`v0.1.4`，13 文件）及 `notes-v0.1.4.md` | FAIL | 0 / 0 | 1（`notes-v0.1.4.md:4` 声称 Unix ownership 校验） | review-fb11-opencode-r1.md；已删除 `notes-v0.1.4.md:4` 中的 `ownership` 误述并送 R2（代码/测试/台账 0 缺陷），记账于 2026-12-12 05:45:15 UTC |
| FB-11 R1 | Hermes | FB-11 候选树（`v0.1.4`，13 文件）及 `notes-v0.1.4.md` | FAIL | 0 / 0 | 1（`notes-v0.1.4.md:4` 声称 Unix ownership 校验） | review-fb11-hermes-r1.md；已删除 `notes-v0.1.4.md:4` 中的 `ownership` 误述并送 R2（代码/测试/台账 0 缺陷），记账于 2026-12-12 05:45:15 UTC |
| FB-11 R2 | OpenCode | FB-11 R1 修正后最终树（`v0.1.4`，13 文件）及 `notes-v0.1.4.md` | PASS | 0 / 0 | 0 | review-fb11-opencode-r2.md（R1 P2 关闭、`version_surface_sync` 4/4、`config_paths` 7/7、6 文档 32 链/4 表通过），记账于 2026-12-12 05:48:25 UTC |
| FB-11 R2 | Hermes | FB-11 R1 修正后最终树（`v0.1.4`，13 文件）及 `notes-v0.1.4.md` | PASS | 0 / 0 | 0 | review-fb11-hermes-r2.md（P2-01 关闭、源码/Cargo 摘要未变、`version_surface_sync` 4/4、`config_paths` 7/7 实测通过），记账于 2026-12-12 05:48:25 UTC |
| FB-06 R1 | OpenCode | FB-06 最终候选树（`v0.1.5`，12 文件）及 `notes-v0.1.5.md` | PASS | 0 / 0 | 0 | review-fb06-opencode-r1.md（`uds` 6/6 macOS、`version_surface_sync` 4/4、`panic_guard` 0、`fmt`/`clippy` exit 0、Win/Linux `check` exit 0、`AddrInUse` `MW-IPC-005`、`FB-11` D 组闭环与 22/38+1 台账一致），记账于 2026-12-12 06:28:13 UTC |
| FB-06 R1 | Hermes | FB-06 最终候选树（`v0.1.5`，12 文件）及 `notes-v0.1.5.md` | PASS | 0 / 0 | 0 | review-fb06-hermes-r1.md（`uds` 6/6 macOS、`version_surface_sync` 4/4、`panic_guard` 0、`fmt`/`clippy`/跨端 `check` exit 0、32 链/47 表校验与 `notes-v0.1.5.md` 边界一致），记账于 2026-12-12 06:28:13 UTC |
| FB-16 R1 | OpenCode | FB-16 最终候选树（`v0.1.6`，11 文件）及 `notes-v0.1.6.md` | PASS | 0 / 0 | 0 | review-fb16-opencode-r1.md（Win/Linux `check` & `clippy` exit 0、`version_surface_sync` 4/4、`panic_guard` 0、`fmt`/host `clippy` exit 0、T-1 38/38、四项 Win32 安全约束、`FB-06` D 组闭环与 23/38+1 台账及 `notes-v0.1.6.md` 边界一致），记账于 2026-12-12 07:10:53 UTC |
| FB-16 R1 | Hermes | FB-16 最终候选树（`v0.1.6`，11 文件）及 `notes-v0.1.6.md` | PASS | 0 / 0 | 0 | review-fb16-hermes-r1.md（Win/Linux `check` & `clippy` exit 0、`version_surface_sync` 4/4、`panic_guard` 0、`fmt`/host `clippy` exit 0、T-1 38/38、32 链/47 表校验、`FB-06` D 组与 `AC/VER` 未勾选状态及 `notes-v0.1.6.md` 边界一致），记账于 2026-12-12 07:10:53 UTC |
| FB-24 R1 | OpenCode | FB-24 最终候选树（`v0.1.7`，11 文件）及 `notes-v0.1.7.md` | PASS | 0 / 0 | 0 | review-fb24-opencode-r1.md（`codec_envelope` 7/7、`version_surface_sync` 4/4、`panic_guard` 0、`fmt`/host `clippy` exit 0、Win/Linux `check` & `clippy` exit 0、T-1 45/45、pre-alloc/depth-32/无环 DAG/`FB-16` D 组闭环与 `notes-v0.1.7.md` 一致），记账于 2026-12-12 07:36:48 UTC |
| FB-24 R1 | Hermes | FB-24 最终候选树（`v0.1.7`，11 文件）及 `notes-v0.1.7.md` | PASS | 0 / 0 | 0 | review-fb24-hermes-r1.md（`codec_envelope` 7/7、`version_surface_sync` 4/4、`panic_guard` 0、`fmt`/host `clippy`/跨端 `check`/`clippy` exit 0、T-1 45/45、32 链/48 表校验、`FB-16` D 组与 `AC-6/7`/`VER-6/7` 未勾选状态一致），记账于 2026-12-12 07:36:48 UTC |
| FB-36 R1 | OpenCode | FB-36 最终候选树（`v0.1.8`，9 文件）及 `notes-v0.1.8.md` | PASS | 0 / 0 | 0 | review-fb36-opencode-r1.md（`codec_malformed` 5/5、`codec_envelope` 7/7、`version_surface_sync` 4/4、`panic_guard` 0、`fmt`/host `clippy` exit 0、Win/Linux `check` & `clippy` exit 0、T-1 50/50、深度停扫与 `TrailingBytes`/`MW-IPC-004`、保留 `version: 99`、`FB-24` D 组与 `notes-v0.1.8.md` 一致），记账于 2026-12-12 07:53:10 UTC |
| FB-36 R1 | Hermes | FB-36 最终候选树（`v0.1.8`，9 文件）及 `notes-v0.1.8.md` | PASS | 0 / 0 | 0 | review-fb36-hermes-r1.md（`codec_malformed` 5/5、`codec_envelope` 7/7、`version_surface_sync` 4/4、`panic_guard` 0、`fmt`/host `clippy`/跨端 `check`/`clippy` exit 0、T-1 50/50、`FB-24` D 组与 25/38+1+12 台账及 5 文档表链校验一致），记账于 2026-12-12 07:53:10 UTC |
| FB-12 R1 | OpenCode | FB-12 R1 候选树（`v0.1.9`）及 `notes-v0.1.9.md` | FAIL | 0 / 2 | 0 | review-fb12-opencode-r1.md（P1-1: Windows `nMaxInstances=16` 第 16 路并发耗尽；P1-2: Windows `CancelIoEx` 停止检查与 I/O 提交关闭竞态；另提示 `ipc-protocol.md:3` 说明需同步），已在 R2 修复 |
| FB-12 R1 | Hermes | FB-12 R1 候选树（`v0.1.9`）及 `notes-v0.1.9.md` | FAIL | 0 / 1 | 0 | review-fb12-hermes-r1.md（P1: Windows `nMaxInstances=16` 第 16 个活跃客户端导致 `CreateNamedPipeW` `ERROR_PIPE_BUSY` 耗尽），已在 R2 修复 |
| FB-12 R2 | OpenCode | FB-12 R2 候选树（`v0.1.9`，11 文件）及 `notes-v0.1.9.md` | FAIL | 0 / 0 | 1 | review-fb12-opencode-r2.md（代码与 R1 两项 P1 修复均通过，仅 P2-1 指出 `plan-20261210-foundation-bootstrap.md` 将第 16 槽位成功接纳误记为“满槽拒连”），已更正表述并提请 R3 复核 |
| FB-12 R2 | Hermes | FB-12 R2 候选树（`v0.1.9`，11 文件）及 `notes-v0.1.9.md` | PASS | 0 / 0 | 0 | review-fb12-hermes-r2.md（`daemon_dispatch` 6/6、`version_surface_sync` 4/4、Win/Linux `check` & `clippy` exit 0、`panic_guard` 0、`fmt`/host `clippy` exit 0、全量 56/56 PASS、35 链/48 表校验及代码/台账门全过），记账于 2026-12-12 12:10:36 UTC |
| FB-12 R3 | OpenCode | FB-12 最终候选树（`v0.1.9`，11 文件）及 `notes-v0.1.9.md` | PASS | 0 / 0 | 0 | review-fb12-opencode-r3.md（8 项非台账文件 SHA-256 与 R2 逐字节一致、P2-1 更正闭环、`daemon_dispatch` 6/6、`version_surface_sync` 4/4、`fmt` & `panic_guard` exit 0、35 链/48 表与 26/38+1+11 台账校验一致），记账于 2026-12-12 12:17:50 UTC |
| FB-12 R3 | Hermes | FB-12 最终候选树（`v0.1.9`，11 文件）及 `notes-v0.1.9.md` | PASS | 0 / 0 | 0 | review-fb12-hermes-r3.md（8 项非台账文件 SHA-256 与 R2 逐字节一致、P2-1 更正闭环、`daemon_dispatch` 6/6、`version_surface_sync` 4/4、`fmt` & `panic_guard` exit 0、35 链/48 表与 26/38+1+11 台账校验一致），记账于 2026-12-12 12:17:50 UTC |
| FB-32 R1 | OpenCode | FB-32 最终候选树（`v0.1.10`，10 文件）及 `notes-v0.1.10.md` | PASS | 0 / 0 | 0 | review-fb32-opencode-r1.md（`daemon_events` 5/5、`version_surface_sync` 4/4、Win/Linux `check` & `clippy` exit 0、`panic_guard` 0、`fmt`/host `clippy` exit 0、全量 61/61 PASS、无轮询/EOF 回收/Lagged 数学与 27/38+1+10 台账及 FB-12 D 组/32 链/48 表核验一致），记账于 2026-12-12 12:51:03 UTC |
| FB-32 R1 | Hermes | FB-32 最终候选树（`v0.1.10`，10 文件）及 `notes-v0.1.10.md` | PASS | 0 / 0 | 0 | review-fb32-hermes-r1.md（14 组门禁全过、`daemon_events` 5/5、`version_surface_sync` 4/4、Win/Linux `check` & `clippy` exit 0、`panic_guard` 0、`fmt`/host `clippy` exit 0、全量 61/61 PASS、无轮询/锁序/256 环与 27/38+1+10 台账及 32 链/48 表校验一致），记账于 2026-12-12 12:51:03 UTC |
| FB-17 R1 | OpenCode | FB-17 最终候选树（`v0.1.11`，11 文件）及 `notes-v0.1.11.md` | PASS | 0 / 0 | 0 | review-fb17-opencode-r1.md（`daemon_lifecycle` 6/6、`version_surface_sync` 4/4、Win/Linux `check` & `clippy` exit 0、`panic_guard` 0、`fmt`/host `clippy` exit 0、全量 67/67 PASS、锁期/类型化启动身份/CIDR与UID/SID及重解析防护与 28/38+1+9 台账及 FB-32 D 组/35 链/49 表核验一致），记账于 2026-12-12 13:49:26 UTC |
| FB-17 R1 | Hermes | FB-17 最终候选树（`v0.1.11`，11 文件）及 `notes-v0.1.11.md` | PASS | 0 / 0 | 0 | review-fb17-hermes-r1.md（15 组门禁全过、`daemon_lifecycle` 6/6、`version_surface_sync` 4/4、Win/Linux `check` & `clippy` exit 0、`panic_guard` 0、`fmt`/host `clippy` exit 0、全量 67/67 PASS、锁序/原子落盘/身份校验清理与 28/38+1+9 台账及 32 链/49 表校验一致），记账于 2026-12-12 13:49:26 UTC |
| FB-14 R1 | OpenCode | FB-14 最终候选树（`v0.1.12`，12 文件）及 `notes-v0.1.12.md` | PASS | 0 / 0 | 0 | review-fb14-opencode-r1.md（`cli_daemon_serve` 5/5、`version_surface_sync` 4/4、Win/Linux `check` & `clippy` exit 0、`panic_guard` 0、`fmt`/host `clippy` exit 0、全量 72/72 PASS、绑定前校验/`EventBroker`/无轮询 condvar 关闭与 29/38+1+8 台账及 FB-17 D 组/33 链/46 表核验一致），记账于 2026-12-12 14:39:26 UTC |
| FB-14 R1 | Hermes | FB-14 最终候选树（`v0.1.12`，12 文件）及 `notes-v0.1.12.md` | PASS | 0 / 0 | 0 | review-fb14-hermes-r1.md（14 组门禁全过、`cli_daemon_serve` 5/5、`version_surface_sync` 4/4、Win/Linux `check` & `clippy` exit 0、`panic_guard` 0、`fmt`/host `clippy` exit 0、全量 72/72 PASS、前置校验/就绪态/信号退出与 29/38+1+8 台账及 33 链/46 表校验一致），记账于 2026-12-12 14:39:26 UTC |
| FIX-03 R1 | OpenCode | FIX-03 R1 候选树（`v0.1.13`，6 文件）及 `notes-v0.1.13.md` | FAIL | 0 / 0 | 1 | review-fix03-opencode-r1.md（代码与全部本地门禁 72/72、Win/Linux `check`/`clippy`、39 卡/741 卡对/`docs_check` 一致性全过，仅 P2-1 `plan-status.md:3` 文首快照时间停留在 `2026-12-12 14:39:26 UTC`），已修正并送 R2 |
| FIX-03 R1 | Hermes | FIX-03 R1 候选树（`v0.1.13`，6 文件）及 `notes-v0.1.13.md` | FAIL | 0 / 0 | 2 | review-fix03-hermes-r1.md（`GetConsoleProcessList` 修复与全部实测门禁全过、隔离 `midway 0.1.13` 及远端 `v0.1.0..v0.1.12` 核验一致，仅 P2-1 `plan-status.md:3` 快照时间滞后 & P2-2 非闭合集合 Acceptance 状态词），已统一修正并送 R2 |
| FIX-03 R2 | OpenCode | FIX-03 R2 候选树（`v0.1.13`，6 文件）及 `notes-v0.1.13.md` | FAIL | 0 / 0 | 1 | review-fix03-opencode-r2.md（P2-1 快照时间、`locally-accepted` 活动字段与全部 SHA-256 均已核验闭环，仅 P2-1 回顾文案两处残留旧词字面量触发零命中护栏），已改为中性措辞并送 R3 |
| FIX-03 R2 | Hermes | FIX-03 R2 候选树（`v0.1.13`，6 文件）及 `notes-v0.1.13.md` | FAIL | 0 / 0 | 1 | review-fix03-hermes-r2.md（P2-1/P2-2 实质与非台账文件字节一致、`docs_check.py`/Markdown 链接表格均 PASS，仅 P2-3 回顾文案两处残留旧词字面量触发零命中护栏），已改为中性措辞并送 R3 |
| FIX-03 R3 | OpenCode | FIX-03 最终候选树（`v0.1.13`，6 文件）及 `notes-v0.1.13.md` | PASS | 0 / 0 | 0 | review-fix03-opencode-r3.md（R2 零命中检查退出 1 归零、全部非台账文件与 `plan-long.md` 字节级一致、`plan-status.md:3` 与 `FIX-03` 同为 `2026-12-13 10:26:59 UTC`、`docs_check.py` 7100B 与 Markdown 32 链/1 锚点/43 表均 PASS），记账于 2026-12-13 10:29:14 UTC |
| FIX-03 R3 | Hermes | FIX-03 最终候选树（`v0.1.13`，6 文件）及 `notes-v0.1.13.md` | PASS | 0 / 0 | 0 | review-fix03-hermes-r3.md（R2 零命中检查 0 hits、`locally-accepted` 合法、39 卡 / 741 卡对一致、R1/R2 全部非台账实测与 `docs_check.py`/Markdown 核验全过），记账于 2026-12-13 10:29:14 UTC |
| FB-07 R1 | OpenCode | FB-07 R1 候选树（`v0.1.14`，10 文件）及 `notes-v0.1.14.md` | PASS | 0 / 0 | 0 | review-fb07-opencode-r1.md（`cli_status` 6/6、`version_surface_sync` 4/4、Win/Linux `check` & `clippy` exit 0、`panic_guard` 0、`fmt`/host `clippy` exit 0、全量 78/78 PASS、mock-peer 协议与 34 链/1 锚点/46 表核验全过） |
| FB-07 R1 | Hermes | FB-07 R1 候选树（`v0.1.14`，10 文件）及 `notes-v0.1.14.md` | FAIL | 0 / 0 | 1 | review-fb07-hermes-r1.md（代码/78/78 测试/跨目标/隔离发布冒烟/`FIX-03` 闭环及 Markdown 核验均过，仅 P2-01 仓库外 `verify-fb07.md` 三行 63 位截断 SHA-256），已仅修复 `verify-fb07.md` 并送 R2 |
| FB-07 R2 | OpenCode | FB-07 最终候选树（`v0.1.14`，10 文件，与 R1 字节一致）及 `verify-fb07.md` | PASS | 0 / 0 | 0 | review-fb07-opencode-r2.md（P2-01 已关闭，`verify-fb07.md` 12/12 位长 64 且与 R1/实时文件一致，承继全部 R1 实测门禁），记账于 2026-12-13 13:02:30 UTC |
| FB-07 R2 | Hermes | FB-07 最终候选树（`v0.1.14`，10 文件，与 R1 字节一致）及 `verify-fb07.md` | PASS | 0 / 0 | 0 | review-fb07-hermes-r2.md（P2-01 已关闭，12/12 实时 64 位 SHA-256 核验与 R1 基线一致，承继全部 R1 实测门禁），记账于 2026-12-13 13:02:30 UTC |
| FB-20 R1 | OpenCode | FB-20 R1 候选树（`v0.1.15`，12 文件）及 `notes-v0.1.15.md` | FAIL | 0 / 0 | 1 | review-fb20-opencode-r1.md（`cli_errors` 8/8、`version_surface_sync` 4/4、全量 86/86、Win/Linux `check`/`clippy`、`panic_guard` 0、`fmt`、`FB-07` D 组与 `verify-fb20.md` 14/14 SHA-256 全过，仅 P2-01 本文件第 3 行开头摘要未随同步更新），已修正并送 R2 |
| FB-20 R1 | Hermes | FB-20 R1 候选树（`v0.1.15`，12 文件）及 `notes-v0.1.15.md` | PASS | 0 / 0 | 0 | review-fb20-hermes-r1.md（`cli_errors` 8/8、86/86、Win/Linux `check`/`clippy`、`panic_guard` 0、`fmt`、隔离 `midway 0.1.15` 8 项冒烟、`FB-07` 闭环及 34 链/47 表核验全过，与 R1 修订同送 R2 复核） |
| FB-20 R2 | OpenCode | FB-20 最终候选树（`v0.1.15`，12 文件，非台账字节与 R1 一致） | PASS | 0 / 0 | 0 | review-fb20-opencode-r2.md（P2-01 已关闭，line `:3`、32/39、12/12 非台账 SHA-256 与 3 计划文档 32 链/1 锚点/43 表均过，承继 R1 全部实测门禁），记账于 2026-12-13 14:06:30 UTC |
| FB-20 R2 | Hermes | FB-20 最终候选树（`v0.1.15`，12 文件，非台账字节与 R1 一致） | PASS | 0 / 0 | 0 | review-fb20-hermes-r2.md（P2-01 已关闭，line `:3`、12/12 非台账 SHA-256 与 3 计划文档 32 链/43 表均过，承继 R1 全部实测门禁），记账于 2026-12-13 14:06:30 UTC |
| FB-13 R1 | OpenCode | FB-13 R1 候选树（`v0.1.16`，10 文件）与 `verify-fb13.md`/`notes-v0.1.16.md` | FAIL | 0 / 1 | 2 | review-fb13-opencode-r1.md（`P1-01` `check_depth` 对深度>32 尾随 JSON 返回 `MW-IPC-006` 而非 `MW-IPC-004`；`P2-01` `verify-fb13.md:88-89` 误写 `MW-IPC-003`；`P2-02` `notes-v0.1.16.md:7` 误称 `lock-free`；6 项精确过滤/92/92/交叉检查全过），已按三项意见修复并在 `events.rs` 新增 2 项单测（94/94）送 R2 |
| FB-13 R1 | Hermes | FB-13 R1 候选树（`v0.1.16`，10 文件）与 `verify-fb13.md`/`notes-v0.1.16.md` | PASS | 0 / 0 | 0 | review-fb13-hermes-r1.md（6 项 `cli_events`/4 项 `version_surface_sync`/Win&Linux `check`&`clippy`/`panic_guard`/92/92/隔离二进制冒烟与 `FB-20` 远端核验全过，12/12 SHA-256 与 39 卡台账一致），记账于 2026-12-13 14:49:00 UTC |
| FB-13 R2 | OpenCode | FB-13 最终候选树（`v0.1.16`，10 文件）与 `verify-fb13.md`/`notes-v0.1.16.md` | PASS | 0 / 0 | 0 | review-fb13-opencode-r2.md（P1-01/P2-01/P2-02 全关闭，12/12 64 位 SHA-256、6 项 `cli_events`、4 项 `version_surface_sync` `2ab367ac...`、94/94 `4141c790...`、Win/Linux `check` & `clippy` 与原始 UDS 33 层尾随嵌套返回 `MW-IPC-004` exit 20 均过），记账于 2026-12-13 15:05:00 UTC |
| FB-13 R2 | Hermes | FB-13 最终候选树（`v0.1.16`，10 文件）与 `verify-fb13.md`/`notes-v0.1.16.md` | PASS | 0 / 0 | 0 | review-fb13-hermes-r2.md（P1-01/P2-01/P2-02 全关闭，12/12 64 位 SHA-256、6 项 `cli_events`、4 项 `version_surface_sync`、94/94、隔离二进制冒烟、原始 UDS 33 层尾随嵌套 `MW-IPC-004` exit 20、`FB-20` 远端核验与 39 卡台账均过），记账于 2026-12-13 15:05:00 UTC |
| FIX-04 R1 | OpenCode | FIX-04 最终候选树（`v0.1.17`，6 文件）与 `verify-fix04.md`/`notes-v0.1.17.md` | PASS | 0 / 0 | 0 | review-fix04-opencode-r1.md（6 文件候选隔离、8/8 SHA-256、`windows.rs` 断开 EOF 与 2 项单测、`version_surface_sync` 4/4 `0.1.17`、`cli_events` 6/6、Win/Linux `check` & `clippy`、`panic_guard`/host `clippy`/`fmt`、全量 `c19a5b4c...` 94/94、隔离冒烟、`v0.1.16` 远端实证、40 卡/780 卡对及嵌入 `docs_check.py` `7100` B 一致性均过），记账于 2026-12-13 15:37:30 UTC |
| FIX-04 R1 | Hermes | FIX-04 最终候选树（`v0.1.17`，6 文件）与 `verify-fix04.md`/`notes-v0.1.17.md` | PASS | 0 / 0 | 0 | review-fix04-hermes-r1.md（6 文件候选隔离、8/8 SHA-256、`windows.rs` 断开 EOF 与 2 项单测、`version_surface_sync` 4/4 `0.1.17`、`cli_events` 6/6、Win/Linux `check` & `clippy`、`panic_guard`/`fmt`/host `clippy`、全量 94/94、隔离试装冒烟、`v0.1.16` 远端实证、40 卡/780 卡对及 Markdown 链接表格均过），记账于 2026-12-13 15:37:30 UTC |
| FB-15 R1 | OpenCode | FB-15 最终候选树（`v0.1.18`，9 文件）与 `verify-fb15.md`/`notes-v0.1.18.md`/`report-fb15-pi.md` | PASS | 0 / 0 | 0 | review-fb15-opencode-r1.md（9 文件隔离、11/11 SHA-256、`ci.yml` 前缀字节一致、`idle-budget` 6/6、`ci_guard` 6/6/`workflow_common`/`actionlint`、`version_surface_sync` 4/4 `0.1.18`、`macos_cpu`/`macos_rss` `--profile ci` `6555a8db...` 34 样本 `0%`/`6.53`–`6.52 MiB`、Win/Linux `check` & `clippy`、`panic_guard`/`fmt`/host `clippy`、全量 `e01a819a...` 96/96、隔离冒烟、`FIX-04` 远端审计、40 卡/780 卡对及 Markdown 全过），记账于 2026-12-13 16:40:08 UTC |
| FB-15 R1 | Hermes | FB-15 最终候选树（`v0.1.18`，9 文件）与 `verify-fb15.md`/`notes-v0.1.18.md`/`report-fb15-pi.md` | PASS | 0 / 0 | 0 | review-fb15-hermes-r1.md（9 文件隔离、11/11 SHA-256、`ci.yml` 前缀一致、`ci_guard` 6/6/`workflow_common`/`actionlint`、`version_surface_sync` 4/4 `0.1.18`、`macos_cpu`/`macos_rss` 34 样本 `0%`/`6.53 MiB`、Win/Linux `check` & `clippy`、`panic_guard`/`fmt`/host `clippy`、全量 96/96、隔离冒烟、`FIX-04` 远端审计、40 卡/780 卡对及 35/35 链 44 表全过），记账于 2026-12-13 16:40:08 UTC |
| FB-25 R1 | OpenCode | FB-25 最终候选树（`v0.1.19`，9 文件）与 `verify-fb25.md`/`notes-v0.1.19.md`/`report-fb25-codex.md` | PASS | 0 / 0 | 0 | review-fb25-opencode-r1.md（9 文件隔离、11/11 SHA-256、`ci.yml` `3749` B 前缀一致、`idle-summary` & `upload/download-artifact`、`ci_guard` 6/6/`workflow_common`/`actionlint`、`version_surface_sync` `4d975363...` 4/4 `0.1.19`、`macos_ready` `3.421 ms` & 正负外部 `summary` 模拟、Win/Linux `check` & `clippy`、`panic_guard`/`fmt`/host `clippy`、全量 `c82168c7...` 98/98、隔离冒烟、`FB-15` 远端审计与 40 卡/780 卡对全过），记账于 2026-12-13 17:15:22 UTC |
| FB-25 R1 | Hermes | FB-25 最终候选树（`v0.1.19`，9 文件）与 `verify-fb25.md`/`notes-v0.1.19.md`/`report-fb25-codex.md` | PASS | 0 / 0 | 0 | review-fb25-hermes-r1.md（9 文件隔离、11/11 SHA-256、`ci.yml` 前缀一致、`ci_guard` 6/6/`workflow_common`/`actionlint`、`version_surface_sync` 4/4 `0.1.19`、`macos_ready` `3.486 ms` & 正负外部 `summary` 模拟、Win/Linux `check` & `clippy`、`panic_guard`/`fmt`/host `clippy`、全量 98/98、隔离冒烟、`FB-15` 远端审计、40 卡/780 卡对及 35/35 链 45 表全过），记账于 2026-12-13 17:15:22 UTC |
| FB-25 R2 | OpenCode | FB-25 最终候选树（`v0.1.19`，9 文件，代码与工作流与 R1 字节一致）及 `notes-v0.1.19.md`/`verify-fb25.md` | PASS | 0 / 0 | 0 | review-fb25-opencode-r2.md（C9 `"midway version"` 已补齐、11/11 SHA-256、40 卡/780 卡对/35 本地链/45 表、`version_surface_sync` 4/4 `0.1.19` 与 `fmt` 均过，承继全部 R1 实测门禁），记账于 2026-12-13 17:30:10 UTC |
| FB-25 R2 | Hermes | FB-25 最终候选树（`v0.1.19`，9 文件，代码与工作流与 R1 字节一致）及 `notes-v0.1.19.md`/`verify-fb25.md` | PASS | 0 / 0 | 0 | review-fb25-hermes-r2.md（C9 `"midway version"` 已补齐、11/11 SHA-256、40 卡/780 卡对/35 本地链/43 表、`version_surface_sync` 4/4 `0.1.19` 与 `fmt` 均过，承继全部 R1 实测门禁），记账于 2026-12-13 17:30:10 UTC |
| FB-08 R1 | OpenCode | FB-08 最终候选树（`no-release`，6 文件）与 `verify-fb08.md`/`report-fb08-pi.md` | PASS | 0 / 0 | 0 | review-fb08-opencode-r1.md（6 文件隔离 `POST_HASH_OK`、`architecture.md` 前 28 行 `78704766...` 一致、5 条 Cargo 依赖边、`docs_check.py compose/arch/readme/examples`、`version_surface_sync` `1dbfe517...` 4/4 `0.1.19`、`fmt`/host & 跨端 `clippy`/`panic_guard`/全量 `98/98`、`FB-25` 远端 8/8 & 6/6 与 6 文档链接/表格均过），记账于 2026-12-13 18:02:30 UTC |
| FB-08 R1 | Hermes | FB-08 最终候选树（`no-release`，6 文件）与 `verify-fb08.md`/`report-fb08-pi.md` | PASS | 0 / 0 | 0 | review-fb08-hermes-r1.md（6 文件隔离 `POST_HASH_OK`、`architecture.md` 前 28 行与源码常量逐一核对、`docs_check.py compose/arch/readme/examples`、`version_surface_sync` 4/4 `0.1.19`、`fmt`/`clippy`/`panic_guard`/全量 `98/98` & `cli_daemon_serve::cleanup` 1/1、`FB-25` 远端日志与 75/75 本地链 50 表均过），记账于 2026-12-13 18:02:30 UTC |
| FB-26 R1 | OpenCode | FB-26 最终候选树（`no-release`，5 文件）与 `verify-fb26.md`/`report-fb26-codex.md` | PASS | 0 / 0 | 0 | review-fb26-opencode-r1.md（5 文件隔离 9/9 `POST_HASH_OK`、`AGENTS.md`/`CLAUDE.md` 9 行规则含末尾/四空格全对、10 次 `docs_check.py` 全过、`version_surface_sync` 4/4 `0.1.19`、`fmt`/`clippy`/`panic_guard`/全量 `3948908d...` `98/98`、`FB-08` 远端 8/8 与 94/94 本地链 52 表全过），记账于 2026-12-13 18:26:15 UTC |
| FB-26 R1 | Hermes | FB-26 最终候选树（`no-release`，5 文件）与 `verify-fb26.md`/`report-fb26-codex.md` | PASS | 0 / 0 | 0 | review-fb26-hermes-r1.md（5 文件隔离 `POST_HASH_OK`、双表精确字符与 10 次 `docs_check.py` 全过、`version_surface_sync` 4/4 `0.1.19`、`fmt`/`clippy`/`panic_guard`/全量 `98/98`、`FB-08` 远端 `96`/`98`/`101` & `idle-summary` 与 94/94 本地链 52 表全过），记账于 2026-12-13 18:26:15 UTC |
| FB-27 R1 | OpenCode | FB-27 最终候选树（`no-release`，3 计划文件）与 `verify-fb27.md` | PASS | 0 / 0 | 0 | review-fb27-opencode-r1.md（3 文件隔离 6/6 `POST_HASH_OK`、`crates` 27 个生产文件 9 规则 + 默认 `panic_guard` 0 违规且 24 处命中全在 `#[cfg(test)]`、10 次 `docs_check.py` 全过、`version_surface_sync` 4/4、`fmt`/`clippy`/全量 `e35d6128...` `98/98`、`FB-26` 远端 `8/8` 与 92/92 本地链 52 表全过），记账于 2026-12-13 18:48:35 UTC |
| FB-27 R1 | Hermes | FB-27 最终候选树（`no-release`，3 计划文件）与 `verify-fb27.md` | PASS | 0 / 0 | 0 | review-fb27-hermes-r1.md（3 文件隔离 `POST_HASH_OK`、27 个生产文件 9 规则 + 默认 `panic_guard` 0 违规、10 次 `docs_check.py` 全过、`version_surface_sync` 4/4 `0.1.19`、`fmt`/`clippy`/全量 `98/98`、`FB-26` 远端 `96`/`98`/`101` & `idle-summary` 与 92/92 本地链 52 表全过），记账于 2026-12-13 18:48:35 UTC |
| MW-01 Closure R1 | OpenCode | MW-01 纯记账收口候选树（`HEAD` `bb85e522...`，3 计划文件）与 `verify-closure.md` | PASS | 0 / 0 | 0 | review-closure-opencode-r1.md（3 文件隔离 `POST_HASH_OK`、20 tag/Release 不可变、`CI 49149258173` 8/8 含 `96`/`98`/`101` 与 `idle-summary` `1.450`/`7.699`/`8.049` ms、`49135680483`/`49140986850` 指标一致、`fmt`/host & 跨端 `clippy`/`panic_guard` 10/10（27 文件 0 违规）/`ci_guard` 6/6/`workflow_common`/`actionlint`/`docs_check` 10/10/`version_surface_sync` `b288203d...` 4/4/全量 `nextest` `a8f0e04b...` `98/98`（0 跳过）/40 卡 `done / complete`（780 卡对）/`DEP-FB-04` 待认领与终止链例外全过），记账于 2026-12-13 19:11:06 UTC |
| MW-01 Closure R1 | Hermes | MW-01 纯记账收口候选树（`HEAD` `bb85e522...`，3 计划文件）与 `verify-closure.md` | PASS | 0 / 0 | 0 | review-closure-hermes-r1.md（3 文件隔离 `POST_HASH_OK`、20 tag 与 `fb25-post-tags.tsv` 字节一致且 20 Release 无草稿/预发布、`CI 49149258173` 8/8 与 `49135680483`/`49140986850` 指标全对、`fmt`/host & 跨端 `clippy`/`panic_guard` 10/10（27 文件 0 违规）/`ci_guard` 6/6/`workflow_common`/`actionlint`/`docs_check` 10/10/`version_surface_sync` 4/4/全量 `nextest` `98/98`（2 slow，0 跳过）/8 文档 97/97 本地链与 52 表/40 卡 `done / complete`（780 卡对）/`DEP-FB-04` 待认领与终止链例外全过），记账于 2026-12-13 19:11:06 UTC |

## 非目标与延后项
| 编号 | 归属与重启条件 |
|---|---|
| DEFER-FB-01 | MW-02；MW-01 与 SB-01 满足后启动镜像内容存储。 |
| DEFER-FB-02 | MW-03；承接 DEP-FB-04，评估 rk8s-runtime-api。 |
| DEFER-FB-03 | MW-04..06；后续分别验证 Linux、macOS microVM、Windows WSL2/WSLC 后端。 |
| DEFER-FB-04 | DC-01..03；本期仅 FB-08 建兼容骨架。 |
| DEFER-FB-05 | UI-01..05 可先登记候选，UI-01 实施须 MW-01 与 MW-03 同时满足并承接 DEP-FB-04。 |

## 完成判据
1. FB-08、26 依次交付用户及治理文档；FB-27 实质提交交付审计结果。发布者等其 REMOTE_SHA 上真实 CI4、idle-summary 与 idle-budget 三端完成，期间 remote-pending。
2. 在该最终内容树重建隔离环境，发布者执行 fmt、clippy 与 `source .env.test && cargo nextest run --all --no-fail-fast --retries 2`，记录运行、跳过与失败数，并复核同树三端 main CI。任何失败前滚修复，重新评审并在新最终树重跑全部门。
3. 第二笔纯记账提交在证据成立后更新本计划（FB-27 done / complete）、plan-status.md 第七节与 plan-long.md（MW-01 已实现）。两笔提交均须精确暂存及签名；仅此记账提交自身的 CI 结果在下一次例行同步补记，最迟下一工作日执行模板约定。无其他提交可借用该例外。

## 实施证据汇总
| 时点 | 待执行时记录 | 当前状态 |
|---|---|---|
| 每卡开始/本地验收 | 当前树、实际版本、完整命令、测试数、逐文件文档验收、签名及 DCO | Phase 0 `FB-01..FB-31`、`FB-04`（`v0.1.0`）、`FIX-01`（`v0.1.1`）、`FIX-02`（`v0.1.2`）与 Phase 1 `FB-05`..`FB-15`（`v0.1.3..v0.1.18`）、`FB-25`（`v0.1.19`）、`FB-08`（`bf59596d...` `CI 49144374243` **8/8**）、`FB-26`（`a067257f...` `CI 49146914841` **8/8**）及 `FB-27`（`bb85e522...` `CI 49149258173` **8/8**）**全部 40/40 已 `done / complete`** |
| 每个发布点 | 三次版本门（首版依引导规则）、C⑧ 两种 SHA 与树、C⑨ 解引用、各 D run/job、制品摘要 | `v0.1.0`（`f3126947...`）、`v0.1.1`（`ce2a9391...`）、`v0.1.2`（`c4b265fd...`、CI `48846006604` 4/4 + Release `48846168360` 6/6）、`v0.1.3`（`dbb38cc4...`、CI `48935656490` 4/4 + Release `48935850638` 6/6）、`v0.1.4`（`9e47aa90...`、CI `48938265463` 4/4 + Release `48938362253` 6/6 + 6 资产全绿）、`v0.1.5`（`4071a6ce...`、CI `48941796056` 4/4 含 Ubuntu `150528309578` 36/36 + Release `48941909424` 6/6 + 6 资产全绿）、`v0.1.6`（`b3ed5908...`、CI `48945678050` 4/4 含 Windows `150540812753` 38/38 + Release `48945781485` 6/6 + 6 资产全绿）、`v0.1.7`（`50df8ab7...`、CI `48947974997` 4/4 含 Ubuntu `150548211935` 43/43 & Windows `150548212100` 45/45 + Release `48948080641` 6/6 + 6 资产全绿）、`v0.1.8`（`dd28cbd3...`、CI `48949423157` 4/4 含 Ubuntu `150552835052` 48/48 & Windows `150552835025` 50/50 + Release `48949534887` 6/6 + 6 资产全绿）、`v0.1.9`（`dcd32575...`、CI `48973362194` 4/4 含 Windows `150629050770` 57/57 & Ubuntu `150629051032` 54/54 + Release `48973501676` 6/6 + 6 资产全绿）、`v0.1.10`（`a7729897...`、CI `48976447430` 4/4 含 macOS 61/61 & Windows `150638902519` 62/62 & Ubuntu `150638902311` 59/59 + Release `48976597767` 6/6 + 6 资产全绿）、`v0.1.11`（`477b305d...`、CI `48981934804` 4/4 含 macOS 67/67 & Windows `150656584904` 68/68 & Ubuntu `150656584891` 65/65 + Release `48982084513` 6/6 + 6 资产全绿）、`v0.1.12`（`51d3d428...`、Release `48986924271` 6/6 + 6 资产全绿；Windows CI 由 `FIX-03` 补齐实证）、`v0.1.13`（`b24c320f...`、CI `49098574164` 4/4 含 Ubuntu `151031202998` 70/70 & macOS `151031203055` 72/72 & Windows `151031207020` 73/73 + Release `49098939111` 6/6 + 6 资产全绿）、`v0.1.14`（`5323f131...`、CI `49112975315` 4/4 含 Ubuntu `151076777262` 76/76 & macOS `151076777635` 78/78 & Windows `151076777537` 79/79 + Release `49113498241` 6/6 + 6 资产全绿）、`v0.1.15`（`0c7a092d...`、CI `49119440009` 4/4 含 Ubuntu `151097132856` 84/84 & macOS `151097132802` 86/86 & Windows `151097132863` 87/87 + Release `49119733120` 6/6 + 6 资产 `685142`/`109`/`554416`/`108`/`770774`/`113` B 全绿）、`v0.1.16`（`58211b3d...`、Release `49126504504` 6/6 + 6 资产 `729801`/`109`/`596143`/`108`/`822910`/`113` B 全绿；Windows CI `151117796341` `cli_events::exit` 由 `FIX-04` 补齐实证）、`v0.1.17`（`1f760170...`、CI `49128996575` 4/4 含 Ubuntu `92/92`、macOS `94/94` & Windows `151127388578` `97/97` + Release `49129786284` 6/6 + 6 资产全绿）、`v0.1.18`（`a1853166...`、CI `49135680483` **7/7** 含三端 `test` `94`/`96`/`99` 与 `idle-budget` 三端 `0%` CPU / `3.34–3.36`/`6.53`/`5.73–5.79 MiB` Peak RSS + Release `49135848215` 6/6 + 6 资产 `729815`/`109`/`596120`/`108`/`822840`/`113` B 全绿）与 `v0.1.19`（`f8e27f04...`、CI `49140986850` **8/8** 含三端 `test` `96`/`98`/`101`、`idle-budget` 三端 `0%–0.051%` / `3.38–6.53 MiB`、`startup_latency` `0.943`/`13.150`/`10.077 ms` 与 `idle-summary` `151166998863` + Release `49141134800` 6/6 + 6 资产 `729776`/`109`/`596074`/`108`/`822906`/`113` B 全绿）均已留痕（`v0.1.0..v0.1.19` 全数发布完成） |
| M2 / FB-27 | 三端预算、最终全量和 CI4、接收方及交接状态、纯记账提交后续 D 结果 | **已完成 M2 与最终全量收口（2026-12-13 18:57:41 UTC）**：于 `FB-27` 终版内容树 `bb85e522276d754c4c11ff32a6d6c31ff2c3df00d68f7a911995540fdf0ca6cb` 重建 `.env.test` 通过全部计划级验收：`fmt`、`clippy`（host/Linux/Windows）、10 次 `docs_check.py`、10 次 `panic_guard.py`（27 文件 0 违规）、`ci_guard` 6/6、`workflow_common`、`actionlint`、`version_surface_sync` 4/4（`971ca935...`）与全量 `nextest`（`329acbad...`：**98 运行 / 98 通过（2 slow）/ 0 跳过 / 0 失败**）；同树远端 `CI 49149258173` **8/8 `success`**（Ubuntu `96/96`、macOS `98/98`、Windows `101/101`、三端 `idle-budget` 与 `idle-summary` `linux=1.450ms`/`macos=7.699ms`/`windows=8.049ms`）。`DEP-FB-04` 已交付并留痕，下游尚未建计划，保留待认领状态。本次纯记账收口提交（exact 3 plan docs）自身的 D 组 CI 结果适用模板终止链例外，于下一次例行台账同步补记 |
