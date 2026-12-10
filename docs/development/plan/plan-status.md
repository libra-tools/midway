# Midway 计划执行状况总表（plan-status.md）

> **最后快照：** `2026-12-10 06:14:41 UTC`
>
> **仓库基线：** `midway` `origin/main` `7be08f94470380f9482fe04e9ee8082ea851ebb997e58902b5ee5bc7d54f7868`（`Initial commit`）。仓库处于初始化阶段，尚无 `Cargo.toml`、`src/` 或发布版本。
>
> **治理与路线图基线：** 模板 [`plan-template.md`](plan-template.md) `v1.0`（`2026-12-10 06:14:41 UTC` 由维护者 Eli Ma 批准生效；改编自 Libra `plan-template.md` `v2.16`），长期路线图见 [`plan-long.md`](plan-long.md)。
>
> **上游参考基线：** `rk8s-dev/rk8s@c862eea340b63aef22435614793cc668aa77b926`（提交时间 `2026-07-26T13:23:31Z`，核对日期 `2026-12-10`）。

**维护规则（强制）**

1. 推进或完成任务卡时，在同一变更中同步更新「一、计划一览」对应行、展开小节与 UTC 时间。`Lifecycle` 的正常路径为 `pending` → `in-progress` → `done`。遇到阻塞并恢复时，按 `in-progress` → `blocked` → `in-progress` 更新，禁止从 `blocked` 直接进入 `done`。同步记录 `Acceptance`（空 / `locally-accepted` / `remote-pending` / `complete`），仅当 `Acceptance=complete` 时才可进入 `done`。
2. 计划收口、按 `G-09` 拆卡、合并发布（`REL-*`）、新增或关闭 `DEFER-*` / `DEP-*` 时，同步更新「五、延后决策或实施项」与「六、跨计划依赖」。
3. 新建日期计划（`plan-YYYYMMDD[-<words>].md`）或 Issue 计划（`issues/<number>[-<words>].md`）时，须在「一、计划一览」按下列五种状态登记一行，在「二」或「三」展开，并更新 [`plan-long.md`](plan-long.md) 的「日期与 Issue 计划索引」。
4. 「一、计划一览」是跨计划的权威视图，其余小节按需展开。发现冲突时，交叉核对任务卡自身的 `Lifecycle / Acceptance` 与 [`plan-long.md`](plan-long.md)，据此修正总表。
5. 所有快照时间、状态变更与修订行均使用 `YYYY-MM-DD HH:MM:SS UTC`（24 小时制，精确到秒）。每次同步时更新文首的快照时间。
6. 证据只写入对应计划文件，不新建证据目录或文件。对于终止链末端仅作记账的纯文档提交，按 [`plan-template.md`](plan-template.md) 协议，在本文件下一次例行同步时补记 D 组远端结果。

## 一、计划一览

每份日期计划或 Issue 计划占一行。`未启动` 表示已建计划、尚未开工，`已排期` 表示已安排执行时间、尚待开工，`实施中` 表示已开始执行，`已收口` 表示已完成收口，`已取代` 表示后续计划已接替原计划。

| 计划 | 类别 | 状态 | 一句话进度（卡片状态） |
|---|---|---|---|

当前日期计划 0 份，Issue 计划 0 份。基础治理文件 [`plan-template.md`](plan-template.md)、[`plan-status.md`](plan-status.md) 与 [`plan-long.md`](plan-long.md) 于 `2026-12-10 03:42:15 UTC` 建立，[`plan-template.md`](plan-template.md) `v1.0` 已于 `2026-12-10 06:14:41 UTC` 获批生效，等待首份日期计划。

## 二、未启动的计划与卡

本节列出待开工计划、入口卡及各卡的启动条件。当前无待开工计划或任务卡。

## 三、实施中的计划与当前卡

本节列出执行中的计划、当前任务卡的 `Lifecycle / Acceptance` 及阻塞原因。当前无实施中的计划或任务卡。

## 四、当前执行指针（next action）

1. 维护者审阅并确认 [`plan-long.md`](plan-long.md) 中 Midway 的能力边界与 `rk8s` 复用策略。
2. 起草首份日期计划，建议优先安排工程基座及两项技术选型验证（spike）。

   - **`MW-01`（工程基座）** 初始化 Rust Workspace，搭建 CLI、Daemon 与本地 IPC 骨架，建立 `MW-*` 错误码体系、测试与 CI 基线。
   - **`MW-03`（运行时契约扩展）** 对照 `rk8s-runtime-api` 评估缺口，冻结容器挂载、端口映射、网络、日志流、统计、健康检查与状态观测、交互式 PTY（连接与窗口缩放）契约。
   - **`UI-01`（GUI 技术栈选型 Spike）** 比较 GPUI（参考 `libra-gui`）、Tauri 与 Iced 在 Linux、macOS、Windows 上的打包、PTY 终端交互与日志流渲染能力，将验证结果和选型理由记入 `ADR-*`。

## 四·零、零依赖可立即启动的任务卡（入度为零）

| 计划 | 入口卡 | 卡要做什么（简述） | 内部前置 | 计划级 review 门 | 外部/跨计划门控 | 可立即开工 |
|---|---|---|---|---|---|---|

当前尚无日期计划任务卡。首份计划建卡后，将无内部前置的入口卡列入本表。计划级评审通过且外部与跨计划依赖均满足时，方可标记为可立即开工。

## 五、延后决策或实施项（DEFER-* 汇总）

| ID | 延后内容 | 原因 | 重启条件 | 承接位置 |
|---|---|---|---|---|

仓库初始化时，生效中的 `DEFER-*` 共 0 项。

## 六、跨计划依赖（DEP-* 现行生效项）

| DEP-ID | 方向 | 所属计划 / 类型 | 对象与判据 | 现状 |
|---|---|---|---|---|

当前生效的阻塞性 `DEP-*` 共 0 项。

**上游复用预登记（仅供立项参考）**　Midway 拟基于 `rk8s-dev/rk8s@c862eea340b63aef22435614793cc668aa77b926` 复用 `rk8s-oci` 的 OCI 镜像原语，以 `rk8s-runtime-api` 为运行时契约扩展的起点，并参考 `rkforge` 的 Compose 原型与 sandbox 生命周期设计。实施开始前，须在首份日期计划中将预登记转为具体条目，用 `DEP-*` 记录所需上游能力与满足判据，用 `ADR-*` 记录复用边界和适配决策。

## 七、完成计划清单（已收口）

| 计划 | 类型 | 最终状态 | 最终版本与核心证据 |
|---|---|---|---|

当前已收口计划 0 份。
