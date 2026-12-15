# Midway 计划执行状况总表（plan-status.md）

> **最后快照：** `2026-12-15 15:03:36 UTC`
>
> **执行摘要：** `MW-01` 全 **40/40** 张任务卡（`FB-01..FB-36` + `FIX-01..FIX-04`）已全部 **`done / complete` 并完成计划收口（已归档至第七节）**。Phase 0（`v0.1.0`）、前滚修复 `FIX-01..FIX-04`（`v0.1.1`/`v0.1.2`/`v0.1.13`/`v0.1.17`）、`FB-05..FB-25`（`v0.1.3..v0.1.19`，20 个不可变 Release 全绿）与末三张 `no-release` 卡（`FB-08` `bf59596d...`、`FB-26` `a067257f...`、`FB-27` `bb85e522...` `CI 49149258173` **8/8**）均取得完整三端 D 组实证，并在最终内容树 `bb85e522...` 通过全套本地计划级验收（`fmt`、host/Linux/Windows `clippy`、10 次 `docs_check.py`、10 次 `panic_guard.py`、`ci_guard` 6/6、`workflow_common`、`actionlint`、`version_surface_sync` 4/4 与全量 `nextest` `98/98`）。`DEP-FB-04` 已由运行时契约计划认领为 `DEP-RC-01`，计划已开工（`RT-12` 为 `done` / `complete`），不记接收完成。`DEFER-FB-02` 的承接位置改为该计划，尚未关闭。`2026-12-14 16:10:15 UTC` 登记 [运行时契约计划](plan-20261214-runtime-contract.md)。计划级双审已由仓库外 R5 报告满足（计划摘要 `354872ea118d5a7d5b6e2d560526f9aa1f683ab0ba59aca0084abb281427409d`，OpenCode 与 Hermes 均为 `VERDICT: PASS`，P0/P1/P2 为 0）。当前 `RT-12`、`RT-01`、`RT-02` 与 `RT-03` 为 `done` / `complete`，`RT-04` 为 `in-progress` / `locally-accepted`，其余 14 张卡为 `pending`。上一处其余 14 张卡把 `RT-03` 算作 `in-progress`。`2026-12-15 11:22:46 UTC` 的其余 15 张卡把 `RT-04` 算作 `pending`。上一处其余 15 张卡把 `RT-02` 算作 `in-progress`。`RT-12` 的 D 组已写入：`ci.yml` `49484339299` 与 `release.yml` `49484783655` 均为 success，`headSha` `85356e2d501486a4785398e51781b048abfc692ae2c8db4410676290af309459`。工作区版本改为 `0.1.21`。`RT-01` 卡级 ER-05 已由仓库外 r2 `PASS` 满足（被审计划摘要 `24406863d2dde03583f86e4bec344c9cc4d9d696268a5728014d59ebcc593298`，不覆盖本快照，也不覆盖 `0.1.21`）。C 组 ④ 至 ⑥ 已通过：fmt、clippy、全量 102/102（run `1df79699-7a64-4b20-a33b-3b350f38387b`）、release 构建与隔离安装冒烟均为 `0.1.21`。上一提交执行 `RT-01` 的 C 组 ⑦。`v0.1.21` 已推送并创建 Release。`ci.yml` `49488758241` 与 `release.yml` `49489302119` 均为 success，`headSha` `6bf69dffdfe98b13679302c624b58751ad2cb1069026a28aeeefc6415863c402`。`RT-01` 的逐作业 D 组已写入，该卡为 `done` / `complete`。工作区版本改为 `0.1.22`。`RT-02` 卡级 ER-05 已由仓库外 `PASS` 满足（被审摘要 `9a8e8ec6cf331e8c815d5e63d67ec3e995137b1b7552ff22072c31c043c4b78b`，不覆盖本快照，也不覆盖 `0.1.22`）。C 组 ① 在 bump 前 4/4 PASS。fmt 与 clippy exit 0。全量 107/107 PASS（run `ce94a6b3-0bf2-4713-bf7a-884ed32660a9`）。release 构建与隔离安装冒烟均为 `0.1.22`。本提交执行 `RT-02` 的 C 组 ⑦。⑧⑨ 与 `RT-02` 的 D 组尚未写入。`2026-12-15 08:11:28 UTC`：`v0.1.22` Release 已创建，publishedAt `2026-12-15T07:59:39Z`，远端 `14e40d96a689aee17a8ba65421082b86fae1382928255b02353b957960b8efe4`。逐作业 D 组尚未写入，所以 `RT-02` 不改为 `done`。不开始 `RT-04`。纯记账收口提交的 CI `49151808435` 已补记为 **8/8** success。`2026-12-15 11:22:46 UTC` 起工作区版本改为 `0.1.23`。`RT-03` 卡级 ER-05 已由仓库外 `PASS` 满足（被审摘要 `7938f9015623102deda54e58eeed74c6158ace57a892b10ac24ebde56236d72a`，不覆盖本快照，也不覆盖 `0.1.23`）。`2026-12-15 11:31:35 UTC` 核对 `RT-02` 的 D 组：`ci.yml` `49492680053` 与 `release.yml` `49493018640` 均为 success，`headSha` `14e40d96a689aee17a8ba65421082b86fae1382928255b02353b957960b8efe4`，所以 `RT-02` 改为 `done` / `complete`。`2026-12-15 11:29:09 UTC` 写入 C 组 ④ 至 ⑥：fmt 与 clippy exit 0，全量 111/111 PASS（2 slow，run `a8ea64ff-8b9d-41c8-af3a-3d5484dcae46`），release 构建与隔离安装冒烟均为 `0.1.23`。本提交执行 C 组 ⑦。⑧⑨ 与 `RT-03` 的 D 组尚未写入。不开始 `RT-04`。`2026-12-15 11:43:38 UTC`：`RT-04` 本地验收 `runtime_pty` 5/5 PASS，run `982d130b-5870-4e26-a153-ac77aa14a9d4`。版本仍是 `0.1.23`。不 bump。`v0.1.23` Release 已于 `2026-12-15 11:39:57 UTC` 创建，逐作业 D 组尚未写入，所以 `RT-03` 不改为 `done`。不开始 `RT-05`。`2026-12-15 14:41:11 UTC` 按 ER-02 把因 pty 能力位与 `pty_session` 插入而移动的行号改到当前文件。行为句不改。版本仍是 `0.1.23`。`2026-12-15 14:59:27 UTC` 起工作区版本改为 `0.1.24`。`RT-04` 卡级 ER-05 已由仓库外 `PASS` 满足（被审摘要 `de427f2ebb673c03e66fde9af5231beeb5dd4e1f80637e0cf28dff69546eca81`，不覆盖本快照，也不覆盖 `0.1.24`）。`2026-12-15 14:59:27 UTC` 核对 `RT-03` 的 D 组：`ci.yml` `49531038920` 与 `release.yml` `49531569092` 均为 success，`headSha` `4c89c1dbea0ede4796049f76d52112c9c49395bd1ca9a90d09007482b9de07a8`，所以 `RT-03` 改为 `done` / `complete`。C 组 ① 在 bump 前、版本仍是 `0.1.23` 时 4/4 PASS，run `9c2e4eaa-373f-401a-83d0-18157b9b2526`。`2026-12-15 15:01:24 UTC` 写入 C 组 ④ 至 ⑥：`cargo +nightly fmt --all --check` 在 `2026-12-15 15:00:09 UTC` exit 0。`cargo clippy --all-targets --all-features -- -D warnings` 在 `2026-12-15 15:00:12 UTC` exit 0。`source .env.test && cargo nextest run --all --no-fail-fast --retries 2` 在 `2026-12-15 15:01:23 UTC` 为 116/116 PASS（2 slow），run `25a9dd01-d213-4ea0-8482-98d12ad64b00`。`cargo build --release` 在 `2026-12-15 15:01:23 UTC` exit 0。隔离安装的 `midway --version` 为 `midway 0.1.24`，`version --json` 的 `data.version` 为 `"0.1.24"`。本提交执行 C 组 ⑦。⑧⑨ 与 `RT-04` 的 D 组尚未写入。不开始 `RT-05`。
>
> **仓库基线：** `midway` `origin/main` `7d7535556b8c9c601300f7f46208b2e082f634ae0c9f1ae34e9b3b5a87842e4c`（workspace `0.1.19`。收口 CI `49151808435` **8/8** success，`event=push`，`headBranch=main`，`headSha` 与该提交相同）。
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
| [plan-20261210-foundation-bootstrap.md](plan-20261210-foundation-bootstrap.md) | 日期计划 | 已收口 | 全 **40/40** 卡（`v0.1.0..v0.1.19` 及 `FB-08`/`FB-26`/`FB-27` `no-release`）均已 `done / complete`，终版树 `bb85e522...` 通过 `CI 8/8` 与全量 `98/98`（见第七节）。 |
| [plan-20261214-runtime-contract.md](plan-20261214-runtime-contract.md) | 日期计划 | 实施中 | 19 张卡中 `RT-12`、`RT-01`、`RT-02` 与 `RT-03` 为 `done` / `complete`，`RT-04` 为 `in-progress` / `locally-accepted`，其余 14 张卡为 `pending`。上一处其余 14 张卡把 `RT-03` 算作 `in-progress`。`2026-12-15 11:22:46 UTC` 的其余 15 张卡把 `RT-04` 算作 `pending`。上一处其余 15 张卡属于 `2026-12-15 08:11:28 UTC` 的修订，当时把 `RT-02` 算作 `in-progress`。计划级双审已由仓库外 R5 `PASS`。实现卡预留 `0.1.20..0.1.36`。工作区版本是 `0.1.24`。`RT-01` 的 D 组已写入。`RT-02` 卡级 ER-05 已由仓库外 `PASS` 满足（被审摘要 `9a8e8ec6cf331e8c815d5e63d67ec3e995137b1b7552ff22072c31c043c4b78b`，不覆盖本快照，也不覆盖 `0.1.22`）。`RT-02` 的 D 组已写入：`ci.yml` `49492680053` 与 `release.yml` `49493018640` 均为 success，`headSha` `14e40d96a689aee17a8ba65421082b86fae1382928255b02353b957960b8efe4`。`RT-03` 卡级 ER-05 已由仓库外 `PASS` 满足（被审摘要 `7938f9015623102deda54e58eeed74c6158ace57a892b10ac24ebde56236d72a`，不覆盖本快照，也不覆盖 `0.1.23`）。`runtime_exec` 4/4 PASS，run `b84e50ef-c257-4322-b66b-0552633a3943`。C 组 ① 在 bump 前、版本仍是 `0.1.22` 时 4/4 PASS，run `25f0518a-444f-4e23-80d1-65fefc6df292`。fmt 在 `2026-12-15 11:26:44 UTC` exit 0。clippy 在 `2026-12-15 11:26:46 UTC` exit 0。全量 111/111 PASS（2 slow），run `a8ea64ff-8b9d-41c8-af3a-3d5484dcae46`。release 构建与隔离安装冒烟均为 `0.1.23`。本提交执行 C 组 ⑦。⑧⑨ 与 `RT-03` 的 D 组尚未写入。不开始 `RT-04` 属于该 C 组提交。`2026-12-15 11:43:38 UTC` 起 `RT-04` 为 `in-progress` / `locally-accepted`。`runtime_pty` 5/5 PASS，run `982d130b-5870-4e26-a153-ac77aa14a9d4`。版本仍是 `0.1.23`。不 bump。`v0.1.23` 的逐作业 D 组尚未写入，所以 `RT-03` 不改为 `done`。不开始 `RT-05`。`2026-12-15 14:59:27 UTC` 起工作区版本改为 `0.1.24`。`RT-03` 的 D 组已写入：`ci.yml` `49531038920` 与 `release.yml` `49531569092` 均为 success，`headSha` `4c89c1dbea0ede4796049f76d52112c9c49395bd1ca9a90d09007482b9de07a8`，所以 `RT-03` 改为 `done` / `complete`。`RT-04` 卡级 ER-05 已由仓库外 `PASS` 满足（被审摘要 `de427f2ebb673c03e66fde9af5231beeb5dd4e1f80637e0cf28dff69546eca81`，不覆盖本快照，也不覆盖 `0.1.24`）。C 组 ① 在 bump 前、版本仍是 `0.1.23` 时 4/4 PASS，run `9c2e4eaa-373f-401a-83d0-18157b9b2526`。`2026-12-15 15:01:24 UTC` 写入 C 组 ④ 至 ⑥：`cargo +nightly fmt --all --check` 在 `2026-12-15 15:00:09 UTC` exit 0。`cargo clippy --all-targets --all-features -- -D warnings` 在 `2026-12-15 15:00:12 UTC` exit 0。`source .env.test && cargo nextest run --all --no-fail-fast --retries 2` 在 `2026-12-15 15:01:23 UTC` 为 116/116 PASS（2 slow），run `25a9dd01-d213-4ea0-8482-98d12ad64b00`。`cargo build --release` 在 `2026-12-15 15:01:23 UTC` exit 0。隔离安装的 `midway --version` 为 `midway 0.1.24`，`version --json` 的 `data.version` 为 `"0.1.24"`。本提交执行 C 组 ⑦。⑧⑨ 与 `RT-04` 的 D 组尚未写入。不开始 `RT-05`。 |

当前日期计划 2 份（已收口 1，实施中 1），Issue 计划 0 份。

## 二、未启动的计划与卡

当前未启动的计划 0 份。运行时契约计划已转入第三节。实现卡仍预留 `0.1.20` 至 `0.1.36`。`GS-01` 与 `HO-01` 为 `no-release`。`DEFER-FB-02` 尚未关闭。

[工程基座计划](plan-20261210-foundation-bootstrap.md)（归属 `MW-01`）已全部完成收口，40 张任务卡均为 `done / complete`（`0` pending / `0` in-progress / `0` blocked）。计划沿用 `ADR-FB-01..05`。第四节列出逐卡交付记录。第五、六节登记仍开放的延后事项与跨计划依赖。

## 三、实施中的计划与当前卡

当前实施中计划 1 份。[运行时契约计划](plan-20261214-runtime-contract.md) 的 `RT-12`（登记 `Runtime` 类别、退出码 30 与 `MW-RT-001`）为 `done` / `complete`。`RT-01` 为 `done` / `complete`。`RT-02` 为 `done` / `complete`。`RT-03` 为 `done` / `complete`。`RT-04` 为 `in-progress` / `locally-accepted`。其余 14 张卡为 `pending`。上一处其余 14 张卡把 `RT-03` 算作 `in-progress`。`2026-12-15 11:22:46 UTC` 的其余 15 张卡把 `RT-04` 算作 `pending`。工作区版本是 `0.1.24`。`v0.1.20` 的 D 组已写入：`ci.yml` `49484339299` 与 `release.yml` `49484783655` 均为 success，`headSha` `85356e2d501486a4785398e51781b048abfc692ae2c8db4410676290af309459`。`RT-01` 卡级 ER-05 已由仓库外 r2 `PASS` 满足（被审摘要 `24406863d2dde03583f86e4bec344c9cc4d9d696268a5728014d59ebcc593298`，不覆盖本快照，也不覆盖 `0.1.21`）。`RT-02` 卡级 ER-05 已由仓库外 `PASS` 满足（被审摘要 `9a8e8ec6cf331e8c815d5e63d67ec3e995137b1b7552ff22072c31c043c4b78b`，不覆盖本快照，也不覆盖 `0.1.22`）。`MW-01` 全 40 张卡均已完成并归档至第七节。`FB-27`（`bb85e522...`，`no-release`）已完成 `CI` `49149258173` **8/8**（Ubuntu `96/96`、macOS `98/98`、Windows `101/101`、三端 `idle-budget` 与 `idle-summary` `linux=1.450ms`/`macos=7.699ms`/`windows=8.049ms`）及终版树本地全量 `98/98`，收口为 `done / complete`。

## 四、当前执行指针（next action）

当前指针是 [plan-20261214-runtime-contract.md](plan-20261214-runtime-contract.md) 的 `RT-04`。`RT-12`、`RT-01`、`RT-02` 与 `RT-03` 已是 `done` / `complete`。`RT-03` 的 D 组已写入该卡：`ci.yml` `49531038920` 与 `release.yml` `49531569092` 均为 success，`headSha` `4c89c1dbea0ede4796049f76d52112c9c49395bd1ca9a90d09007482b9de07a8`。上一处其余 14 张卡把 `RT-03` 算作 `in-progress`。`RT-04` 为 `in-progress` / `locally-accepted`。`runtime_pty` 5/5 PASS，run `982d130b-5870-4e26-a153-ac77aa14a9d4`。工作区版本是 `0.1.24`。`RT-04` 卡级 ER-05 已由仓库外 PASS 满足（被审摘要 `de427f2ebb673c03e66fde9af5231beeb5dd4e1f80637e0cf28dff69546eca81`，不覆盖本指针，也不覆盖 `0.1.24`）。C 组 ① 在 bump 前、版本仍是 `0.1.23` 时 4/4 PASS，run `9c2e4eaa-373f-401a-83d0-18157b9b2526`。`2026-12-15 15:01:24 UTC` 写入 C 组 ④ 至 ⑥：`cargo +nightly fmt --all --check` 在 `2026-12-15 15:00:09 UTC` exit 0。`cargo clippy --all-targets --all-features -- -D warnings` 在 `2026-12-15 15:00:12 UTC` exit 0。`source .env.test && cargo nextest run --all --no-fail-fast --retries 2` 在 `2026-12-15 15:01:23 UTC` 为 116/116 PASS（2 slow），run `25a9dd01-d213-4ea0-8482-98d12ad64b00`。`cargo build --release` 在 `2026-12-15 15:01:23 UTC` exit 0。隔离安装的 `midway --version` 为 `midway 0.1.24`，`version --json` 的 `data.version` 为 `"0.1.24"`。本提交执行 C 组 ⑦。⑧⑨ 与 `RT-04` 的 D 组尚未写入。不开始 `RT-05`。

以下保留 `MW-01` 的历史指针与逐卡交付记录。

OpenCode 与 Hermes R1 至 R5 双审均为 `FAIL`。R6 中 Hermes 为 `PASS`（0 P0、0 P1、0 P2），OpenCode 为 `FAIL`（0 P0、3 P1、0 P2）。已按 R6 发现完成 `FB-03` 的 Nextest 重试与 checkout 核验、`FB-24` 的超限拒绝与分配时点核验、`FB-34` 的精确五步门补正，36 张卡不变。R7 中 OpenCode `VERDICT: PASS`（0 P0、0 P1、0 P2，368/368 实测），Hermes `VERDICT: PASS`（0 P0、0 P1、0 P2，全量终端 shell 实测）。计划级 review 门已通过，`FB-01` 可开工。

**Phase 0（18 张卡）** 中，`REL-01` 的十七张本地子卡各自完成本地 A/B、fmt、clippy 和 `ER-05` 独立评审，完成签名及 DCO 本地提交并登记 SHA 后解锁后继卡。子卡的 C/D 由唯一发布点 `FB-04` 汇总，集中推送并首发 `v0.1.0`。

**Phase 1（18 张卡 + 前滚修复 `FIX-01..FIX-04`）** 与 Phase 0 合计 40/40 张卡已全部完成 C/D 及三端 `main` CI 验收并收口，终版树（`bb85e522...`）全量验收 `98/98` 全过，本计划已收口归档。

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
| `FB-14` | `done` | `implementation` | `FB-17` | `v0.1.12` | `midway daemon serve` 子命令与接线 | 自 `FB-07` 拆出；`complete`（`51d3d428...`、`Release` `48986924271` 6/6 + `CI4` macOS/Ubuntu 绿，Windows CI 由 `FIX-03` 解除阻塞并补齐实证，保留 `v0.1.12` 不可变） |
| `FIX-03` | `done` | `implementation` | `FB-14` | `v0.1.13` | 修复 Windows ConPTY 下 `cli_daemon_serve` 控制台检测（前滚修复 `FB-14`） | `ER-10`/`ER-02` 前滚修复卡；`complete`（`b24c320f...`，`CI4` `49098574164` 4/4 含 Ubuntu `70/70`、macOS `72/72` & Windows `151031207020` `73/73` + `Release` `49098939111` 6/6 全绿，`release.sh D 0.1.13` exit 0） |
| `FB-07` | `done` | `implementation` | `FIX-03` | `v0.1.14` | `midway daemon status` 主路径 | 拆出 `FB-14`、`FB-20`、`FB-13`；`complete`（`5323f131...`，`CI` `49112975315` 4/4 含 Ubuntu `76/76`、macOS `78/78` & Windows `79/79` 含 6/6 `cli_status` + `Release` `49113498241` 6/6 全绿，`release.sh D 0.1.14` exit 0） |
| `FB-20` | `done` | `implementation` | `FB-07` | `v0.1.15` | CLI 统一错误格式化与退出码映射（20/10/1） | 自 `FB-07` 拆出；`complete`（`0c7a092d...`，`CI` `49119440009` 4/4 含 Ubuntu `84/84`、macOS `86/86` & Windows `87/87` 含 8/8 `cli_errors` + `Release` `49119733120` 6/6 全绿，`release.sh D 0.1.15` exit 0） |
| `FB-13` | `done` | `implementation` | `FB-20` | `v0.1.16` | `midway daemon events` 事件流入口 | 自 `FB-07` 拆出、拆出 `FB-15`；`complete`（`58211b3d...`、`Release` `49126504504` 6/6 全绿；Windows CI `151117796341` `cli_events::exit` 经 `FIX-04` `1f760170...` 补齐原生全绿后按 `blocked → in-progress → done` 收口，保留 `v0.1.16` 不可变） |
| `FIX-04` | `done` | `implementation` | `FB-13` | `v0.1.17` | 修复 Windows `NamedPipeStream::read` 断开 EOF 映射（前滚修复 `FB-13`） | `ER-10`/`ER-02` 前滚修复卡；`complete`（`1f760170...`、`CI` `49128996575` 4/4 含 Ubuntu `92/92`、macOS `94/94` & Windows `151127388578` `97/97` + `Release` `49129786284` 6/6 + 6 资产全绿） |
| `FB-15` | `done` | `implementation` | `FIX-04` | `v0.1.18` | 三端 60s 空闲 CPU/RSS 基准门 | 自 `FB-13` 拆出、拆出 `FB-25`；`complete`（`a1853166...`、`CI` `49135680483` **7/7** 含三端 `test` `94`/`96`/`99` 与 `idle-budget` 0% CPU / `3.34–6.53 MiB` Peak RSS + `Release` `49135848215` 6/6 + 6 资产全绿） |
| `FB-25` | `done` | `implementation` | `FB-15` | `v0.1.19` | 三端 Daemon 启动延迟基准与汇总门 | 自 `FB-15` 拆出；`complete`（`f8e27f04...`、`CI` `49140986850` **8/8** 含三端 `test` `96`/`98`/`101`、`idle-budget` & `startup_latency` `0.943`/`13.150`/`10.077 ms` 与 `idle-summary` + `Release` `49141134800` 6/6 + 6 资产全绿） |
| `FB-08` | `done` | `docs` | `FB-25` | `no-release` | 用户与架构文档交付（README、架构图、兼容性矩阵） | 拆出 `FB-26`、`FB-27`；`complete`（`bf59596d...`、`CI` `49144374243` **8/8** 含三端 `test` `96`/`98`/`101`、`idle-budget` & `idle-summary` 全绿） |
| `FB-26` | `done` | `docs` | `FB-08` | `no-release` | Agent 治理文档交付（AGENTS.md 与 CLAUDE.md） | 自 `FB-08` 拆出；`complete`（`a067257f...`、`CI` `49146914841` **8/8** 含三端 `test` `96`/`98`/`101`、`idle-budget` & `idle-summary` 全绿） |
| `FB-27` | `done` | `audit` | `FB-26` | `no-release` | 生产 Rust 静态安全审计门（panic_guard） | 自 `FB-08` 拆出；`complete`（`bb85e522...`、`CI` `49149258173` **8/8** 含三端 `test` `96`/`98`/`101`、`idle-budget` & `idle-summary` `1.450`/`7.699`/`8.049 ms`，并完成终版树全量 `98/98`） |

`FB-08`、`FB-26`、`FB-27` 的各自交付提交均已取得适用的 `main` CI 结果。纯记账收口提交 `7d7535556b8c9c601300f7f46208b2e082f634ae0c9f1ae34e9b3b5a87842e4c` 的 D 组已于 `2026-12-14 16:10:15 UTC` 补记：CI `49151808435` **8/8** success，`event=push`，`headBranch=main`，`headSha` 与该提交相同。

`MW-03` 与 `SB-01` 已由 [plan-20261214-runtime-contract.md](plan-20261214-runtime-contract.md) 排期，并认领 `DEP-FB-04` 为 `DEP-RC-01`。计划已开工（`RT-12` 为 `done` / `complete`），不记接收完成。`SB-02`、`SB-03`、`UI-01` 在该计划里只做基线切片或对照，能力状态仍是候选。`DC-01` 仍是已验证，并继续等待 `SB-01` 交付。

## 四·零、零依赖可立即启动的任务卡（入度为零）

| 计划 | 入口卡 | 卡要做什么（简述） | 内部前置 | 计划级 review 门 | 外部/跨计划门控 | 可立即开工 |
|---|---|---|---|---|---|---|
| [`plan-20261210-foundation-bootstrap.md`](plan-20261210-foundation-bootstrap.md) | `FB-01` | Workspace 骨架与 Core 错误/Lint 基座 | 无（DAG 起点） | R1–R5 双审均为 `FAIL`；R6 Hermes `PASS`，OpenCode `FAIL`（3 P1，已补正）。R7 双审 `PASS`：OpenCode 0 P0 / 0 P1 / 0 P2（368/368 实测），Hermes 0 P0 / 0 P1 / 0 P2（全量终端 shell 实测）。计划级 review 门 = PASS | `DEP-FB-01`（`plan-template.md v1.0` 已满足） | 是（历史记录：FB-01 当时可开工；该计划现已收口） |
| [`plan-20261214-runtime-contract.md`](plan-20261214-runtime-contract.md) | `RT-12` | 登记 `Runtime` 类别、退出码 30 与 `MW-RT-001`。自 `RT-01` 拆出 | 无（DAG 起点） | 计划级 review 门已由仓库外 R5 `PASS`（OpenCode 与 Hermes，0 P0 / 0 P1 / 0 P2，摘要 `354872ea118d5a7d5b6e2d560526f9aa1f683ab0ba59aca0084abb281427409d`） | `DEP-RC-01` 认领 `DEP-FB-04`，基线提交已在 `main`。不记接收完成 | 已开工 |

## 五、延后决策或实施项（DEFER-* 汇总）

| ID | 延后内容 | 原因 | 重启条件 | 承接位置 |
|---|---|---|---|---|
| `DEFER-FB-01` | `MW-02` OCI 镜像拉取与内容寻址存储（延至后续日期计划，前置依赖 `MW-01`、`SB-01`）。 | 镜像引擎依赖工程基座与安全解析基线。 | `MW-01`、`SB-01` 满足后，由后续日期计划承接。 | [路线图](plan-long.md) · [来源计划](plan-20261210-foundation-bootstrap.md) |
| `DEFER-FB-02` | `MW-03` 跨平台运行时契约扩展与适配器 trait（延至后续日期计划，参照 `rk8s-runtime-api` 评估）。 | 本期交付本地控制面，运行时适配器契约须单独评估。 | 后续计划承接 `DEP-FB-04` 并启动契约评估。 | [运行时契约计划](plan-20261214-runtime-contract.md) · [路线图](plan-long.md) · [来源计划](plan-20261210-foundation-bootstrap.md) |
| `DEFER-FB-03` | `MW-04` / `MW-05` / `MW-06`（Linux 原生、macOS microVM (libkrun / Virtualization.framework)、Windows WSL2/WSLC 运行时）。 | 各平台后端由专项目标承接。 | 相应平台的后续计划启动时评估。 | [路线图](plan-long.md) · [来源计划](plan-20261210-foundation-bootstrap.md) |
| `DEFER-FB-04` | `DC-01..03`（Docker Compose Spec 解析、拓扑编排与完整兼容性验证，仅在本计划由 `FB-08` 建 `COMPOSE_COMPATIBILITY.md` 骨架）。 | 本期只建立兼容性记录格式。 | 后续 Compose 计划承接解析、编排及兼容验证。 | [路线图](plan-long.md) · [来源计划](plan-20261210-foundation-bootstrap.md) |
| `DEFER-FB-05` | `UI-01..UI-05`（GUI 框架 GPUI/Tauri/Iced 选型 ADR 与桌面视图）。 | GUI 选型与桌面视图由后续计划承接。 | 计划长期能力依赖：需前置完成 MW-01 工程基座与 MW-03 运行时契约扩展（至少确认可订阅事件流能力）；ADR 选型可先按 DEP-FB-04 规划，实施启动须同时满足 MW-01 与 MW-03。 | [路线图](plan-long.md) · [来源计划](plan-20261210-foundation-bootstrap.md) |
| `DEFER-RC-01` | IPC 版本提升，使事件帧可以携带非秘密的资源 id。 | 现有 `detail` 恒为 `[REDACTED]`，加字段会破坏旧解码器。 | 有计划同时给出版本窗口和旧客户端行为。 | [运行时契约计划](plan-20261214-runtime-contract.md) |
| `DEFER-RC-02` | `MW-04`、`MW-05`、`MW-06`、`MW-07` 的真实后端与网络。 | 运行时契约计划只有假后端。 | `DEP-RC-04` 的接收计划开工。 | [路线图](plan-long.md) |
| `DEFER-RC-03` | `MW-02` 镜像拉取。 | 依赖预算函数，拉取本身不是本计划。 | `BD-03` 完成且 `DEP-RC-03` 被接收。 | [路线图](plan-long.md) |
| `DEFER-RC-04` | `DC-01` Compose 解析与合并。 | 本计划只提供文档预算，不建服务模型。 | `BD-03` 完成且接收计划开工。 | [路线图](plan-long.md) |
| `DEFER-RC-05` | GUI 实现。 | 运行时契约计划不选定框架。 | `DEP-RC-05` 的 ADR 选定一个栈。 | [路线图](plan-long.md) |
| `DEFER-RC-06` | GPUI、Tauri、Iced 的三端安装包体积与空闲 RSS。 | spike 时限内不做可运行原型。 | GUI ADR 允许原型预算。 | 该 ADR 所在计划 |

当前生效中的 `DEFER-*` 共 11 项。

## 六、跨计划依赖（DEP-* 现行生效项）

`MW-01` 的依赖以[工程基座计划的依赖登记表](plan-20261210-foundation-bootstrap.md#依赖登记表)为准。运行时契约计划的依赖以[该计划的依赖登记表](plan-20261214-runtime-contract.md#依赖登记表)为准。

| DEP-ID | 方向 | 所属计划 / 类型 | 对象与判据 | 现状 |
|---|---|---|---|---|
| `DEP-FB-01` | `incoming` | 工程基座 / 治理 | `FB-01` 使用维护者 Eli Ma 于 `2026-12-10 06:14:41 UTC` 批准的[模板 v1.0](plan-template.md)。 | 模板基线已满足，R7 计划级双审已通过。 |
| `DEP-FB-02` | `incoming` | 工程基座 / CI 与发布 | 15 张消费卡依次为 `FB-03`、`FB-33`、`FB-18`、`FB-21`、`FB-34`、`FB-10`、`FB-35`、`FB-28`、`FB-22`、`FB-29`、`FB-19`、`FB-30`、`FB-23`、`FB-31`、`FB-04`。各卡开工前须核验 `libra-tools/midway` 的三端 runner 可用性、仓库权限、标签规则及工作流写权限，并记录证据；核验范围按卡的实际用途确定。仅同一身份、仓库、权限策略及可用 runner 的当次证据可以继承；沿用上游核验证据时须注明来源，并在当前开工前确认仍然有效，任何条件变化均须重新核验，不能以一次旧核验覆盖后续全部卡。 | 已核验（`2026-12-11 15:07:21 UTC` & `15:16:49 UTC`：`gh auth` `genedna` 具备 `gist,read:org,repo,workflow` 具 tag/Release/workflow 权限；`libra-tools/midway` `admin:true,push:true,visibility:public`；`rulesets?includes_parents=true:[]`、`branches/main/protection` 404、`tags:[]`、`releases:[]`；`actions enabled:true,allowed_actions:all`、`default_workflow_permissions:read`（允许 job 显式声明 `contents:write`，FB-03 仅需 `contents:read`）；`actions/runners total_count:0`，公有仓使用标准 GitHub 托管三端 runner，API `/rate_limit` `4982/5000`；注：org 级 `orgs/libra-tools/actions/permissions` 返回 403/`billing/actions` 返回 410，因无 `admin:org` scope）。后续同会话继承并在 `FB-04` 前及实际 D 表复核。 |
| `DEP-FB-03` | `incoming` | 工程基座 / 上游参考 | 已于 `2026-12-10` 核对 [rk8s-dev/rk8s@c862eea340b63aef22435614793cc668aa77b926](https://github.com/rk8s-dev/rk8s/commit/c862eea340b63aef22435614793cc668aa77b926)。 | `reference-only` 上游基线参照，`MW-01` 不引入 `rk8s` 代码依赖，不阻塞卡内流转。 |
| `DEP-FB-04` | `outgoing` | 工程基座 / 下游交接 | M2 后向 `MW-02`、`MW-03`、`DC-01`、`UI-01`、`SB-01..03` 移交冻结的 workspace、错误码、IPC v1、daemon、CLI JSON 与 `.env.test.example` 隔离契约。接收方负责认领。 | **已交付并留痕**（`v0.1.19` `f8e27f04...` + `FB-27` `bb85e522...` `CI 49149258173` **8/8** + 终版全量 `98/98`，随附 `README.md`、[`architecture.md`](../architecture.md)、[`COMPOSE_COMPATIBILITY.md`](../../../COMPOSE_COMPATIBILITY.md)、[`AGENTS.md`](../../../AGENTS.md)、[`CLAUDE.md`](../../../CLAUDE.md) 与 `.env.test.example`）。已由 [plan-20261214-runtime-contract.md](plan-20261214-runtime-contract.md) 认领为 `DEP-RC-01`。计划已开工（`RT-12` 为 `done` / `complete`），不记接收完成。 |
| `DEP-RC-01` | `incoming` | 运行时契约 / 跨计划 | 认领 `DEP-FB-04`：workspace、错误目录、IPC v1、daemon、CLI JSON、`.env.test.example` 已在 `main`。 | 基线 `HEAD=7d7535556b8c9c601300f7f46208b2e082f634ae0c9f1ae34e9b3b5a87842e4c`，`v0.1.19`，收口 CI `49151808435` **8/8** success。计划已开工（`RT-12` 为 `done` / `complete`），不记接收完成。 |
| `DEP-RC-02` | `incoming` | 运行时契约 / 上游 rk8s | `rk8s-dev/rk8s@c862eea340b63aef22435614793cc668aa77b926` 的 `project/rk8s-runtime-api` 只作清单，不加入 `Cargo.toml`。 | `reference-only`。核对日期 `2026-12-10`。不阻塞卡内流转。 |
| `DEP-RC-03` | `outgoing` | 运行时契约 / 下游预算 | 未来的 `MW-02`、`DC-01` 必须先调用 `BD-01`、`BD-02`、`BD-03` 的函数，才能写层或建模型。 | 接收方计划尚未建立。本计划不实现拉取或解析。 |
| `DEP-RC-04` | `outgoing` | 运行时契约 / 下游后端 | 未来的 `MW-04`、`MW-05`、`MW-06`、`MW-07` 实现本计划的 trait，不另起错误码。 | 接收方计划尚未建立。本计划不启动宿主运行时。 |
| `DEP-RC-05` | `outgoing` | 运行时契约 / 下游 GUI | 先有选定框架的 ADR，再改生产 GUI 代码。 | 本计划的 spike 不解锁 GUI 实现。 |

当前生效中的 `DEP-*` 共 9 项（其中 upstream 复用预登记已收编为 `DEP-FB-03`）。

## 七、完成计划清单（已收口）

| 计划 | 类型 | 最终状态 | 最终版本与核心证据 |
|---|---|---|---|
| [plan-20261210-foundation-bootstrap.md](plan-20261210-foundation-bootstrap.md) | 日期计划 | 已收口（`40/40 done / complete`） | `v0.1.0..v0.1.19`（20 不可变 Release 全绿，末版 `v0.1.19` `f8e27f04...`）及 `FB-08`/`FB-26`/`FB-27`（终版 `bb85e522...` `CI 49149258173` **8/8** + 终版本地全量 `98/98`、host/Linux/Windows `clippy`、10 次 `docs_check.py`、10 次 `panic_guard.py`、`ci_guard` 6/6）。`DEP-FB-04` 已由 `plan-20261214-runtime-contract.md` 认领为 `DEP-RC-01`，计划已开工（`RT-12` 为 `done` / `complete`），不记接收完成。纯记账收口提交 CI `49151808435` **8/8** success，`event=push`，`headBranch=main`，`headSha=7d7535556b8c9c601300f7f46208b2e082f634ae0c9f1ae34e9b3b5a87842e4c`，观察 `2026-12-14 16:10:15 UTC` |

当前已收口计划 1 份。
