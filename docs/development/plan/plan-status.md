# Midway 计划执行状况总表（plan-status.md）

> **最后快照：** `2026-12-13 10:29:14 UTC`
>
> **执行摘要：** `MW-01` 已登记 39 张任务卡（`FB-01..FB-36` + `FIX-01` + `FIX-02` + `FIX-03`）：`FIX-02`（`v0.1.2`）、`FB-05`（`v0.1.3`）、`FB-11`（`v0.1.4`）、`FB-06`（`v0.1.5`）、`FB-16`（`v0.1.6`）、`FB-24`（`v0.1.7`）、`FB-36`（`v0.1.8`）、`FB-12`（`v0.1.9`）、`FB-32`（`v0.1.10`）与 `FB-17`（`v0.1.11`，`CI4` `48981934804` 4/4 `success` 含 macOS 67/67、Windows `150656584904` 68/68 & Ubuntu `150656584891` 65/65 + `Release` `48982084513` 6/6 `success`、`release.sh D 0.1.11` exit 0）均已完成 D 组全绿并收口，合计 **29/39 已完成**（`FB-01..FB-31`、`FB-04`、`FIX-01`、`FIX-02`、`FB-05`、`FB-11`、`FB-06`、`FB-16`、`FB-24`、`FB-36`、`FB-12`、`FB-32`、`FB-17` 均 `done / complete`）；1 张阻塞（`FB-14` `v0.1.12`，`blocked / remote-pending`：`51d3d428...` `Release` `48986924271` 6/6 `success` 且 `fmt-clippy`/`ubuntu-latest` 70/70/`macos-latest` 72/72 全绿，但 `windows-latest` `150671966010` 5 项 `cli_daemon_serve` 因 ConPTY 下 `AllocConsole` 返回 `ERROR_ACCESS_DENIED` 失败，保留 `v0.1.12` 不可变），Phase 1 推进中 1 张（`FIX-03` `v0.1.13`，`in-progress / remote-pending`，Pi 已交付 `cli_daemon_serve.rs` `GetConsoleProcessList` 修复，`Cargo.toml` 递增至 `0.1.13`，`verify-fix03.md` 10/10 PASS，OpenCode & Hermes R3 双审均 `0/0/0 PASS`，正由 Claude Code 提交并发布 `v0.1.13`），待开工 8 张（`FB-07..FB-25` 顺延对应 `v0.1.14..v0.1.18`，末三张 `FB-08`/`FB-26`/`FB-27` `no-release`）。现有 4 项依赖（`DEP-FB-01..04`）与 5 项延后事项（`DEFER-FB-01..05`）。
>
> **仓库基线：** `midway` `origin/main` `3900f0d80cbe553dfb86c2dc3e55561272432521f0ce4ff1cf3e97b0104cc146`（已提交 `.libraignore` 与 `v1.0` 批准后的计划治理基线文件；尚无 `Cargo.toml`、`src/` 或发布版本）。
>
> **治理与路线图基线：** 模板 [`plan-template.md`](plan-template.md) `v1.0`（`2026-12-10 06:14:41 UTC` 由维护者 Eli Ma 批准生效；改编自 Libra `plan-template.md` `v2.16`），长期路线图见 [`plan-long.md`](plan-long.md)。
>
> **上游参考基线：** `rk8s-dev/rk8s@c862eea340b63aef22435614793cc668aa77b926`（提交时间 `2026-07-26T13:23:31Z`，核对日期 `2026-12-10`）。

**维护规则（强制）**

1. 推进或完成任务卡时，在同一变更中同步更新「一、计划一览」对应行、展开小节与 UTC 时间。`Lifecycle` 的正常路径为 `pending` → `in-progress` → `done`。遇到阻塞并恢复时，按 `in-progress` → `blocked` → `in-progress` 更新，禁止从 `blocked` 直接进入 `done`。同步记录 `Acceptance`（空 / `locally-accepted` / `remote-pending` / `complete`），仅当 `Acceptance=complete` 时才可进入 `done`。
2. 计划收口、按 `G-09` 拆卡、合并发布（`REL-*`）、新增或关闭 `DEFER-*` / `DEP-*` 时，同步更新「五、延后决策或实施项」与「六、跨计划依赖」。
3. 新建日期计划（以 `plan-` 加八位日期命名）或 Issue 计划（在 `issues/` 下以编号命名）时，两类文件均可追加以连字符分隔的描述词，扩展名均为 `.md`。登记时，须在「一、计划一览」按下列五种状态登记一行，在「二」或「三」展开，并更新 [`plan-long.md`](plan-long.md) 的「日期与 Issue 计划索引」。
4. 「一、计划一览」是跨计划的权威视图，其余小节按需展开。发现冲突时，交叉核对任务卡自身的 `Lifecycle / Acceptance` 与 [`plan-long.md`](plan-long.md)，据此修正总表。
5. 所有快照时间、状态变更与修订行均使用 `YYYY-MM-DD HH:MM:SS UTC`（24 小时制，精确到秒）。每次同步时更新文首的快照时间。
6. 证据只写入对应计划文件，不新建证据目录或文件。对于终止链末端仅作记账的纯文档提交，按 [`plan-template.md`](plan-template.md) 协议，在本文件下一次例行同步时补记 D 组远端结果。

## 一、计划一览

每份日期计划或 Issue 计划占一行。`未启动` 表示已建计划、尚未开工，`已排期` 表示已安排执行时间、尚待开工，`实施中` 表示已开始执行，`已收口` 表示已完成收口，`已取代` 表示后续计划已接替原计划。

| 计划 | 类别 | 状态 | 一句话进度（卡片状态） |
|---|---|---|---|
| [plan-20261210-foundation-bootstrap.md](plan-20261210-foundation-bootstrap.md) | 日期计划 | 实施中 | `FB-01..FB-31`、`FB-04`（`v0.1.0`）、`FIX-01`（`v0.1.1`）、`FIX-02`（`v0.1.2`）、`FB-05`（`v0.1.3`）、`FB-11`（`v0.1.4`）、`FB-06`（`v0.1.5`）、`FB-16`（`v0.1.6`）、`FB-24`（`v0.1.7`）、`FB-36`（`v0.1.8`）、`FB-12`（`v0.1.9`）、`FB-32`（`v0.1.10`）与 `FB-17`（`v0.1.11`）均已 `done / complete`（29/39）；`FB-14`（`v0.1.12`）`blocked / remote-pending`；`FIX-03`（`v0.1.13`）`in-progress / remote-pending`；Phase 1 余 5 张发版卡顺延对应 `v0.1.14..v0.1.18`，末三张 `no-release`。 |

当前日期计划 1 份（实施中 1），Issue 计划 0 份。

## 二、未启动的计划与卡

当前未启动的计划 0 份。[工程基座计划](plan-20261210-foundation-bootstrap.md)已转入实施中，归属 `MW-01`；`FB-01..FB-31`、`FB-04`（`f3126947...`，`v0.1.0`）、`FIX-01`（`ce2a9391...`，`v0.1.1`）、`FIX-02`（`c4b265fd...`，`v0.1.2`）、`FB-05`（`dbb38cc4...`，`v0.1.3`）、`FB-11`（`9e47aa90...`，`v0.1.4`）、`FB-06`（`4071a6ce...`，`v0.1.5`）、`FB-16`（`b3ed5908...`，`v0.1.6`）、`FB-24`（`50df8ab7...`，`v0.1.7`）、`FB-36`（`dd28cbd3...`，`v0.1.8`）、`FB-12`（`dcd32575...`，`v0.1.9`）、`FB-32`（`a7729897...`，`v0.1.10`）与 `FB-17`（`477b305d...`，`v0.1.11`）均已完成 D 组全绿并收口为 `done / complete`（29/39）。`FB-14`（`51d3d428...`，`v0.1.12`）因 `windows-latest` CI `150671966010` 5 项 `cli_daemon_serve` 用例于 `AllocConsole` 触发 `ERROR_ACCESS_DENIED` 置 `blocked / remote-pending`，保留 `v0.1.12` 不可变；当前正执行前滚修复 `FIX-03`（`v0.1.13`，`in-progress / remote-pending`）；Phase 1 其余 8 张卡为 `pending / -`（发版版本顺延为 `v0.1.14..v0.1.18`，末三张 `no-release`）。计划沿用 `ADR-FB-01..05`。第四节列出逐卡前置、发布版本与拆分来源，第五、六节分别登记 5 项延后事项与 4 项跨计划依赖。

## 三、实施中的计划与当前卡

当前实施中计划 1 份：已完成 29 张卡（`FB-01..FB-31`、`FB-04`、`FIX-01`、`FIX-02`、`FB-05`、`FB-11`、`FB-06`、`FB-16`、`FB-24`、`FB-36`、`FB-12`、`FB-32`、`FB-17` 均 `done / complete`）+ 阻塞 1 张（`FB-14` `v0.1.12` `blocked / remote-pending`）+ 执行中 1 张（`FIX-03` `v0.1.13` `in-progress / remote-pending`）+ 待开工 8 张（`FB-07..FB-27`）= 39 张。`FB-14`（`51d3d428...`、`Release` `48986924271` 6/6 `success`、`CI4` `48986777170` `fmt-clippy`/`ubuntu` 70/70/`macos` 72/72 均绿）因 `windows-latest` `150671966010` 5 项 `cli_daemon_serve` 测试在 `AllocConsole` 失败置 `blocked` 并保留 `v0.1.12` 不可变；`FIX-03` 已由 Pi 修复 `cli_daemon_serve.rs` `GetConsoleProcessList` 检测并由协调员递增工作区至 `0.1.13`（备妥 `notes-v0.1.13.md`），`midway-verifier` 验证 10/10 门禁全过（`verify-fix03.md`：全量 72/72 PASS、Win/Linux `check` & `clippy` PASS、隔离安装 `midway 0.1.13`），OpenCode & Hermes 经 R1/R2 修正后于 R3 独立双审均获 `0/0/0 PASS`，正由 Claude Code 提交并发布 `v0.1.13`。

## 四、当前执行指针（next action）

OpenCode 与 Hermes R1 至 R5 双审均为 `FAIL`。R6 中 Hermes 为 `PASS`（0 P0、0 P1、0 P2），OpenCode 为 `FAIL`（0 P0、3 P1、0 P2）。已按 R6 发现完成 `FB-03` 的 Nextest 重试与 checkout 核验、`FB-24` 的超限拒绝与分配时点核验、`FB-34` 的精确五步门补正，36 张卡不变。R7 中 OpenCode `VERDICT: PASS`（0 P0、0 P1、0 P2，368/368 实测），Hermes `VERDICT: PASS`（0 P0、0 P1、0 P2，全量终端 shell 实测）。计划级 review 门已通过，`FB-01` 可开工。

**Phase 0（18 张卡）** 中，`REL-01` 的十七张本地子卡各自完成本地 A/B、fmt、clippy 和 `ER-05` 独立评审，完成签名及 DCO 本地提交并登记 SHA 后解锁后继卡。子卡的 C/D 由唯一发布点 `FB-04` 汇总，集中推送并首发 `v0.1.0`。

**Phase 1（18 张卡 + 前滚修复 `FIX-01`、`FIX-02`、`FIX-03`）** 已完成 `FIX-02`（`v0.1.2`）、`FB-05`（`v0.1.3`）、`FB-11`（`v0.1.4`）、`FB-06`（`v0.1.5`）、`FB-16`（`v0.1.6`）、`FB-24`（`v0.1.7`）、`FB-36`（`v0.1.8`）、`FB-12`（`v0.1.9`）、`FB-32`（`v0.1.10`）与 `FB-17`（`v0.1.11`）C/D 全绿；`FB-14`（`v0.1.12`）因 `windows-latest` ConPTY `AllocConsole` 失败暂置 `blocked` 并保留不可变，当前执行前滚修复 `FIX-03`（`v0.1.13`）。待 `FIX-03` C/D 全绿并解除 `FB-14` 阻塞后，余下五张实现卡各自完成 C/D，逐卡发布 `v0.1.14` 至 `v0.1.18`，再由 `FB-08`、`FB-26`、`FB-27` 依次完成不发版的文档与审计交付。

| 任务卡 | 状态 | 类型 | 直接前置卡 | 发布版本 | 交付内容 | 拆分与收口 |
|---|---|---|---|---|---|---|
| `FB-01` | `done` | `implementation` | — | `v0.1.0` | Workspace 骨架与 Core 错误/Lint 基座 | 拆出 `FB-09`；`complete`（`SHA01=e6ffbc13...`，经 `FB-04`/`FIX-02` 闭环） |
| `FB-09` | `done` | `implementation` | `FB-01` | `v0.1.0` | 错误目录、脱敏类型与 Tracing 基座 | 自 `FB-01` 拆出；`complete`（`SHA09=58e76a71...`，经 `FB-04`/`FIX-02` 闭环） |
| `FB-02` | `done` | `implementation` | `FB-09` | `v0.1.0` | CLI 骨架与 JSON 信封基础设施 | `complete`（`SHA02=2b36c0c1...`，经 `FB-04`/`FIX-02` 闭环） |
| `FB-03` | `done` | `implementation` | `FB-02` | `v0.1.0` | Nextest 配置与 CI 触发条件 | 拆出 `FB-33`、`FB-18`、`FB-10`；`complete`（`SHA03=37efb834...`，经 `FB-04`/`FIX-02` 闭环） |
| `FB-33` | `done` | `implementation` | `FB-03` | `v0.1.0` | CI Format 与 Clippy 步骤 | 自 `FB-03` 拆出；`complete`（`SHA33=1272db39...`，经 `FB-04`/`FIX-02` 闭环） |
| `FB-18` | `done` | `implementation` | `FB-33` | `v0.1.0` | CI 三端矩阵与 Bash 环境 | 自 `FB-03` 拆出、拆出 `FB-21`；`complete`（`SHA18=cf1e322a...`，经 `FB-04`/`FIX-02` 闭环） |
| `FB-21` | `done` | `implementation` | `FB-18` | `v0.1.0` | CI Nextest 安装与版本校验 | 自 `FB-18` 拆出、拆出 `FB-34`；`complete`（`SHA21=0c50e713...`，经 `FB-04`/`FIX-02` 闭环） |
| `FB-34` | `done` | `implementation` | `FB-21` | `v0.1.0` | CI Nextest 执行与本地复演 | 自 `FB-21` 拆出；`complete`（`SHA34=b515891e...`，经 `FB-04`/`FIX-02` 闭环） |
| `FB-10` | `done` | `implementation` | `FB-34` | `v0.1.0` | Release 标签触发与作业上下文 | 自 `FB-03` 拆出、拆出 `FB-35`、`FB-28`、`FB-22`、`FB-19`；`complete`（`SHA10=73533389...`，经 `FB-04`/`FIX-02` 闭环） |
| `FB-35` | `done` | `implementation` | `FB-10` | `v0.1.0` | Release 三端矩阵与目标环境 | 自 `FB-10` 拆出；`complete`（`SHA35=0ba6a853...`，经 `FB-04`/`FIX-02` 闭环） |
| `FB-28` | `done` | `implementation` | `FB-35` | `v0.1.0` | Release Nextest 固定校验、Parity 与构建 | 自 `FB-10` 拆出；`complete`（`SHA28=f6b3e982...`，经 `FB-04`/`FIX-02` 闭环） |
| `FB-22` | `done` | `implementation` | `FB-28` | `v0.1.0` | Release 精确路径打包、摘要与本地预演 | 自 `FB-10` 拆出、拆出 `FB-29`；`complete`（`SHA22=08baaf8c...`，经 `FB-04`/`FIX-02` 闭环） |
| `FB-29` | `done` | `implementation` | `FB-22` | `v0.1.0` | Release 等待发布、资产上传与十步顺序门 | 自 `FB-22` 拆出；`complete`（`SHA29=fb243a32...`，经 `FB-04`/`FIX-02` 闭环） |
| `FB-19` | `done` | `implementation` | `FB-29` | `v0.1.0` | `verify-release` 只读上下文与目标环境变量 | 自 `FB-10` 拆出、拆出 `FB-30`、`FB-23`；`complete`（`SHA19=342ddc94...`，经 `FB-04`/`FIX-02` 闭环） |
| `FB-30` | `done` | `implementation` | `FB-19` | `v0.1.0` | `verify-release` 三端矩阵、下载与严格摘要核验 | 自 `FB-19` 拆出；`complete`（`SHA30=12794f90...`，经 `FB-04`/`FIX-02` 闭环） |
| `FB-23` | `done` | `implementation` | `FB-30` | `v0.1.0` | `verify-release` 归档成员核查、提取与原生架构检查 | 自 `FB-19` 拆出、拆出 `FB-31`；`complete`（`SHA23=ae7eef9a...`，经 `FB-04`/`FIX-02` 闭环） |
| `FB-31` | `done` | `implementation` | `FB-23` | `v0.1.0` | `verify-release` 版本/帮助校验、七步顺序与原生复演 | 自 `FB-23` 拆出；`complete`（`SHA31=fbd85a46...`，经 `FB-04`/`FIX-02` 闭环） |
| `FB-04` | `done` | `release` | `FB-31, DEP-FB-02` | `v0.1.0` | v0.1.0 基线发布验证 | `REL-01` 唯一发布点；`complete`（`f3126947...`，经 `FIX-01`/`FIX-02` 解除阻塞） |
| `FIX-01` | `done` | `implementation` | `FB-04` | `v0.1.1` | 升级 `actions/checkout@v6` 兼容 SHA-256 仓库与 semver 测试 | `ER-10`/`ER-02` 前滚修复；`complete`（`ce2a9391...`，经 `FIX-02` 解除阻塞） |
| `FIX-02` | `done` | `implementation` | `FIX-01` | `v0.1.2` | 跨平台可移植 Python SHA-256 `checksum`/`integrity` | `ER-10`/`ER-02` 前滚修复卡；`complete`（`c4b265fd...`，`CI4` `48846006604` 4/4 + `Release` `48846168360` 6/6 全绿） |
| `FB-05` | `done` | `implementation` | `FIX-02` | `v0.1.3` | 状态/配置 Schema 与核心加载逻辑 | 拆出 `FB-11`；`complete`（`dbb38cc4...`，`CI4` `48935656490` 4/4 + `Release` `48935850638` 6/6 全绿，`release.sh D 0.1.3` exit 0） |
| `FB-11` | `done` | `implementation` | `FB-05` | `v0.1.4` | 跨平台目录解析、安全权限与 TOML 解析 | 自 `FB-05` 拆出；`complete`（`9e47aa90...`，`CI4` `48938265463` 4/4 + `Release` `48938362253` 6/6 全绿，`release.sh D 0.1.4` exit 0） |
| `FB-06` | `done` | `implementation` | `FB-11` | `v0.1.5` | Unix UDS 本地 IPC 传输层 | 拆出 `FB-16`、`FB-12`；`complete`（`4071a6ce...`，`CI4` `48941796056` 4/4 含 Ubuntu `150528309578` 36/36 + `Release` `48941909424` 6/6 全绿，`release.sh D 0.1.5` exit 0） |
| `FB-16` | `done` | `implementation` | `FB-06` | `v0.1.6` | Windows Named Pipe 传输与 DACL 校验 | 自 `FB-06` 拆出；`complete`（`b3ed5908...`，`CI4` `48945678050` 4/4 含 Windows `150540812753` 38/38 含 `named_pipe` 六用例 + `Release` `48945781485` 6/6 全绿，`release.sh D 0.1.6` exit 0） |
| `FB-24` | `done` | `implementation` | `FB-16` | `v0.1.7` | IPC 信封编解码与边界 | 自 `FB-12` 拆出、拆出 `FB-36`；`complete`（`50df8ab7...`，`CI4` `48947974997` 4/4 含 Ubuntu `150548211935` `linux_roundtrip` & Windows `150548212100` `windows_roundtrip` + `Release` `48948080641` 6/6 全绿，`release.sh D 0.1.7` exit 0） |
| `FB-36` | `done` | `implementation` | `FB-24` | `v0.1.8` | IPC 畸形输入拒绝 | 自 `FB-24` 拆出；`complete`（`dd28cbd3...`，`CI4` `48949423157` 4/4 含 Ubuntu `150552835052` 48/48 & Windows `150552835025` 50/50 + `Release` `48949534887` 6/6 全绿，`release.sh D 0.1.8` exit 0） |
| `FB-12` | `done` | `implementation` | `FB-36` | `v0.1.9` | Daemon 请求分派与版本协商 | 自 `FB-06` 拆出、拆出 `FB-24`、`FB-32`、`FB-17`；`complete`（`dcd32575...`，`CI4` `48973362194` 4/4 含 Windows `150629050770` 57/57 & Ubuntu `150629051032` 54/54 + `Release` `48973501676` 6/6 全绿，`release.sh D 0.1.9` exit 0） |
| `FB-32` | `done` | `implementation` | `FB-12` | `v0.1.10` | Daemon 事件广播与滞后通知（事件环上限 256 项） | 自 `FB-12` 拆出；`complete`（`a7729897...`，`CI4` `48976447430` 4/4 含 macOS 61/61、Windows `150638902519` 62/62 & Ubuntu `150638902311` 59/59 + `Release` `48976597767` 6/6 全绿，`release.sh D 0.1.10` exit 0） |
| `FB-17` | `done` | `implementation` | `FB-32` | `v0.1.11` | Daemon PID/Socket 生命周期与陈旧恢复 | 自 `FB-12` 拆出；`complete`（`477b305d...`，`CI4` `48981934804` 4/4 含 macOS 67/67、Windows `150656584904` 68/68 & Ubuntu `150656584891` 65/65 + `Release` `48982084513` 6/6 全绿，`release.sh D 0.1.11` exit 0） |
| `FB-14` | `blocked` | `implementation` | `FB-17` | `v0.1.12` | `midway daemon serve` 子命令与接线 | 自 `FB-07` 拆出；`remote-pending`（`51d3d428...`、`Release` `48986924271` 6/6 `success`、`CI4` `48986777170` `fmt-clippy`/`ubuntu` 70/70/`macos` 72/72 均绿，`windows-latest` `150671966010` 5 项 `cli_daemon_serve` 于 `AllocConsole` 触发 `ERROR_ACCESS_DENIED`，保留 `v0.1.12` 不可变，由 `FIX-03` 前滚修复） |
| `FIX-03` | `in-progress` | `implementation` | `FB-14` | `v0.1.13` | 修复 Windows ConPTY 下 `cli_daemon_serve` 控制台检测（前滚修复 `FB-14`） | `ER-10`/`ER-02` 前滚修复卡；`remote-pending`（Pi 已交付 `GetConsoleProcessList` 修复，`Cargo.toml` `0.1.13`，`verify-fix03.md` 10/10 PASS 含全量 72/72 与 Win/Linux `check`/`clippy` exit 0，OpenCode & Hermes R3 双审 `0/0/0 PASS`，正由 Claude Code 提交发布） |
| `FB-07` | `pending` | `implementation` | `FIX-03` | `v0.1.14` | `midway daemon status` 主路径 | 拆出 `FB-14`、`FB-20`、`FB-13` |
| `FB-20` | `pending` | `implementation` | `FB-07` | `v0.1.15` | CLI 统一错误格式化与退出码映射（20/10/1） | 自 `FB-07` 拆出 |
| `FB-13` | `pending` | `implementation` | `FB-20` | `v0.1.16` | `midway daemon events` 事件流入口 | 自 `FB-07` 拆出、拆出 `FB-15` |
| `FB-15` | `pending` | `implementation` | `FB-13` | `v0.1.17` | 三端 60s 空闲 CPU/RSS 基准门 | 自 `FB-13` 拆出、拆出 `FB-25` |
| `FB-25` | `pending` | `implementation` | `FB-15` | `v0.1.18` | 三端 Daemon 启动延迟基准与汇总门 | 自 `FB-15` 拆出 |
| `FB-08` | `pending` | `docs` | `FB-25` | `no-release` | 用户与架构文档交付（README、架构图、兼容性矩阵） | 拆出 `FB-26`、`FB-27` |
| `FB-26` | `pending` | `docs` | `FB-08` | `no-release` | Agent 治理文档交付（AGENTS.md 与 CLAUDE.md） | 自 `FB-08` 拆出 |
| `FB-27` | `pending` | `audit` | `FB-26` | `no-release` | 生产 Rust 静态安全审计门（panic_guard） | 自 `FB-08` 拆出 |

`FB-08`、`FB-26`、`FB-27` 的各自交付提交均须取得适用的 `main` CI 结果。在最终树完成计划级全量验收后，记录 `DEP-FB-04` 移交情况并以纯记账提交收口。该记账提交自身的 D 组结果按模板约定在下一次例行同步补记。

下游候选 `MW-03` 通过 `DEP-FB-04` 承接工程基座，对照 `rk8s-runtime-api` 评估挂载、端口映射、网络、日志流、统计、健康检查与状态观测、交互式 PTY 契约。`UI-01` 可先按 `DEP-FB-04` 规划 GPUI、Tauri 与 Iced 选型 ADR，待 `MW-01` 与 `MW-03` 均完成并确认可订阅事件流能力后启动实施。

## 四·零、零依赖可立即启动的任务卡（入度为零）

| 计划 | 入口卡 | 卡要做什么（简述） | 内部前置 | 计划级 review 门 | 外部/跨计划门控 | 可立即开工 |
|---|---|---|---|---|---|---|
| [`plan-20261210-foundation-bootstrap.md`](plan-20261210-foundation-bootstrap.md) | `FB-01` | Workspace 骨架与 Core 错误/Lint 基座 | 无（DAG 起点） | R1–R5 双审均为 `FAIL`；R6 Hermes `PASS`，OpenCode `FAIL`（3 P1，已补正）。R7 双审 `PASS`：OpenCode 0 P0 / 0 P1 / 0 P2（368/368 实测），Hermes 0 P0 / 0 P1 / 0 P2（全量终端 shell 实测）。计划级 review 门 = PASS | `DEP-FB-01`（`plan-template.md v1.0` 已满足） | 是（FB-01 可开工） |

## 五、延后决策或实施项（DEFER-* 汇总）

| ID | 延后内容 | 原因 | 重启条件 | 承接位置 |
|---|---|---|---|---|
| `DEFER-FB-01` | `MW-02` OCI 镜像拉取与内容寻址存储（延至后续日期计划，前置依赖 `MW-01`、`SB-01`）。 | 镜像引擎依赖工程基座与安全解析基线。 | `MW-01`、`SB-01` 满足后，由后续日期计划承接。 | [路线图](plan-long.md) · [来源计划](plan-20261210-foundation-bootstrap.md) |
| `DEFER-FB-02` | `MW-03` 跨平台运行时契约扩展与适配器 trait（延至后续日期计划，参照 `rk8s-runtime-api` 评估）。 | 本期交付本地控制面，运行时适配器契约须单独评估。 | 后续计划承接 `DEP-FB-04` 并启动契约评估。 | [路线图](plan-long.md) · [来源计划](plan-20261210-foundation-bootstrap.md) |
| `DEFER-FB-03` | `MW-04` / `MW-05` / `MW-06`（Linux 原生、macOS microVM (libkrun / Virtualization.framework)、Windows WSL2/WSLC 运行时）。 | 各平台后端由专项目标承接。 | 相应平台的后续计划启动时评估。 | [路线图](plan-long.md) · [来源计划](plan-20261210-foundation-bootstrap.md) |
| `DEFER-FB-04` | `DC-01..03`（Docker Compose Spec 解析、拓扑编排与完整兼容性验证，仅在本计划由 `FB-08` 建 `COMPOSE_COMPATIBILITY.md` 骨架）。 | 本期只建立兼容性记录格式。 | 后续 Compose 计划承接解析、编排及兼容验证。 | [路线图](plan-long.md) · [来源计划](plan-20261210-foundation-bootstrap.md) |
| `DEFER-FB-05` | `UI-01..UI-05`（GUI 框架 GPUI/Tauri/Iced 选型 ADR 与桌面视图）。 | GUI 选型与桌面视图由后续计划承接。 | 计划长期能力依赖：需前置完成 MW-01 工程基座与 MW-03 运行时契约扩展（至少确认可订阅事件流能力）；ADR 选型可先按 DEP-FB-04 规划，实施启动须同时满足 MW-01 与 MW-03。 | [路线图](plan-long.md) · [来源计划](plan-20261210-foundation-bootstrap.md) |

当前生效中的 `DEFER-*` 共 5 项。

## 六、跨计划依赖（DEP-* 现行生效项）

依赖的责任方、证据与失败处理以[日期计划的依赖登记表](plan-20261210-foundation-bootstrap.md#依赖登记表)为准。

| DEP-ID | 方向 | 所属计划 / 类型 | 对象与判据 | 现状 |
|---|---|---|---|---|
| `DEP-FB-01` | `incoming` | 工程基座 / 治理 | `FB-01` 使用维护者 Eli Ma 于 `2026-12-10 06:14:41 UTC` 批准的[模板 v1.0](plan-template.md)。 | 模板基线已满足，R7 计划级双审已通过。 |
| `DEP-FB-02` | `incoming` | 工程基座 / CI 与发布 | 15 张消费卡依次为 `FB-03`、`FB-33`、`FB-18`、`FB-21`、`FB-34`、`FB-10`、`FB-35`、`FB-28`、`FB-22`、`FB-29`、`FB-19`、`FB-30`、`FB-23`、`FB-31`、`FB-04`。各卡开工前须核验 `libra-tools/midway` 的三端 runner 可用性、仓库权限、标签规则及工作流写权限，并记录证据；核验范围按卡的实际用途确定。仅同一身份、仓库、权限策略及可用 runner 的当次证据可以继承；沿用上游核验证据时须注明来源，并在当前开工前确认仍然有效，任何条件变化均须重新核验，不能以一次旧核验覆盖后续全部卡。 | 已核验（`2026-12-11 15:07:21 UTC` & `15:16:49 UTC`：`gh auth` `genedna` 具备 `gist,read:org,repo,workflow` 具 tag/Release/workflow 权限；`libra-tools/midway` `admin:true,push:true,visibility:public`；`rulesets?includes_parents=true:[]`、`branches/main/protection` 404、`tags:[]`、`releases:[]`；`actions enabled:true,allowed_actions:all`、`default_workflow_permissions:read`（允许 job 显式声明 `contents:write`，FB-03 仅需 `contents:read`）；`actions/runners total_count:0`，公有仓使用标准 GitHub 托管三端 runner，API `/rate_limit` `4982/5000`；注：org 级 `orgs/libra-tools/actions/permissions` 返回 403/`billing/actions` 返回 410，因无 `admin:org` scope）。后续同会话继承并在 `FB-04` 前及实际 D 表复核。 |
| `DEP-FB-03` | `incoming` | 工程基座 / 上游参考 | 已于 `2026-12-10` 核对 [rk8s-dev/rk8s@c862eea340b63aef22435614793cc668aa77b926](https://github.com/rk8s-dev/rk8s/commit/c862eea340b63aef22435614793cc668aa77b926)。 | `reference-only` 上游基线参照，`MW-01` 不引入 `rk8s` 代码依赖，不阻塞卡内流转。 |
| `DEP-FB-04` | `outgoing` | 工程基座 / 下游交接 | M2 后向 `MW-02`、`MW-03`、`DC-01`、`UI-01`、`SB-01..03` 移交冻结的 workspace、错误码、IPC v1、daemon、CLI JSON 与 `.env.test.example` 隔离契约。接收方负责认领。 | 移交项不阻塞 `FB-01` 入口启动。待全部卡落地后交付并记录移交闭环。若下游尚未建计划或尚未接手，保留交付证据，在[路线图](plan-long.md)及本表登记待认领，由后续计划接续。 |

当前生效中的 `DEP-*` 共 4 项（其中 upstream 复用预登记已收编为 `DEP-FB-03`）。

## 七、完成计划清单（已收口）

| 计划 | 类型 | 最终状态 | 最终版本与核心证据 |
|---|---|---|---|

当前已收口计划 0 份。
