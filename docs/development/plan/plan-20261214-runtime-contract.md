# Midway 运行时契约计划（2026-12-14）

制定时间 `2026-12-14 15:50:37 UTC`。采用 Eli Ma 于 `2026-12-10 06:14:41 UTC` 批准的 [计划模板 v1.0](plan-template.md)。本文只规划任务，不宣称全部实现完成。`RT-12` 开工前，OpenCode 与 Hermes 必须对本计划各给出一次 `VERDICT: PASS`。该条件已由仓库外 R5 报告满足：计划摘要 `354872ea118d5a7d5b6e2d560526f9aa1f683ab0ba59aca0084abb281427409d`，两份报告首行都是 `VERDICT: PASS`，P0、P1、P2 都是 0。那些报告审的不是本修订。`RT-12` 的卡级 ER-05 已由仓库外报告满足，被审计划摘要 `7ea0996aef3b78c4f4dc692e849064065fdcde09aeef7aaae2ae4c972826511c`，两份报告首行都是 `VERDICT: PASS`，P0、P1、P2 都是 0。那些报告不覆盖本修订，也不覆盖 `0.1.20`。本修订（`2026-12-15 06:57:15 UTC`）把工作区版本改为 `0.1.20`。`RT-12` 仍是 `in-progress` / `locally-accepted`。`v0.1.20` 已推送并创建 Release，远端提交 `85356e2d501486a4785398e51781b048abfc692ae2c8db4410676290af309459`。D 组结论尚未写入。`2026-12-15 07:10:29 UTC` 起 `RT-01` 为 `in-progress` / `locally-accepted`，版本仍是 `0.1.20`。`2026-12-15 07:19:40 UTC` 改正执行台账的状态计数：`RT-12` 与 `RT-01` 均为 `in-progress` / `locally-accepted`，其余 17 张卡为 `pending`。第一次 `RT-01` 卡级 ER-05 为 FAIL，不记 PASS。版本仍是 `0.1.20`。`2026-12-15 07:26:23 UTC` 起 `RT-12` 为 `done` / `complete`：`ci.yml` `49484339299` 与 `release.yml` `49484783655` 均为 success，`headSha` `85356e2d501486a4785398e51781b048abfc692ae2c8db4410676290af309459`。`RT-01` 卡级 ER-05 r2 已由仓库外报告满足，被审计划摘要 `24406863d2dde03583f86e4bec344c9cc4d9d696268a5728014d59ebcc593298`，不覆盖本修订，也不覆盖 `0.1.21`。本修订把工作区版本改为 `0.1.21`。`RT-01` 仍是 `in-progress` / `locally-accepted`。其余 17 张卡为 `pending`。`2026-12-15 07:43:26 UTC` 起 `RT-02` 为 `in-progress` / `locally-accepted`。`RT-12` 为 `done` / `complete`。`RT-01` 仍是 `in-progress` / `locally-accepted`：`v0.1.21` 已推送并创建 Release，`ci.yml` `49488758241` 与 `release.yml` `49489302119` 均为 success，`headSha` `6bf69dffdfe98b13679302c624b58751ad2cb1069026a28aeeefc6415863c402`，逐作业编号尚未写入 `RT-01` 卡。其余 16 张卡为 `pending`。版本仍是 `0.1.21`。`2026-12-15 07:48:09 UTC` 起 `RT-01` 为 `done` / `complete`：逐作业 D 组已写入该卡，`headSha` `6bf69dffdfe98b13679302c624b58751ad2cb1069026a28aeeefc6415863c402`。`RT-02` 卡级 ER-05 已由仓库外报告满足，被审计划摘要 `9a8e8ec6cf331e8c815d5e63d67ec3e995137b1b7552ff22072c31c043c4b78b`，不覆盖本修订，也不覆盖 `0.1.22`。本修订把工作区版本改为 `0.1.22`。`RT-02` 仍是 `in-progress` / `locally-accepted`。其余 16 张卡为 `pending`。`2026-12-15 08:11:28 UTC` 起 `RT-03` 为 `in-progress` / `locally-accepted`。`RT-12` 与 `RT-01` 为 `done` / `complete`。`RT-02` 仍是 `in-progress` / `locally-accepted`：`v0.1.22` Release 已创建，publishedAt `2026-12-15T07:59:39Z`，远端 `14e40d96a689aee17a8ba65421082b86fae1382928255b02353b957960b8efe4`，逐作业 D 组尚未写入，所以 `RT-02` 不改为 `done`。上一句的其余 16 张卡属于 `2026-12-15 07:48:09 UTC` 的修订。其余 15 张卡为 `pending`。版本仍是 `0.1.22`。不开始 `RT-04`。`2026-12-15 11:22:46 UTC` 起 `RT-02` 为 `done` / `complete`：`ci.yml` `49492680053` 与 `release.yml` `49493018640` 均为 success，`headSha` `14e40d96a689aee17a8ba65421082b86fae1382928255b02353b957960b8efe4`。`RT-03` 卡级 ER-05 已由仓库外报告满足，被审计划摘要 `7938f9015623102deda54e58eeed74c6158ace57a892b10ac24ebde56236d72a`，不覆盖本修订，也不覆盖 `0.1.23`。本修订把工作区版本改为 `0.1.23`。`RT-03` 仍是 `in-progress` / `locally-accepted`。上一句的其余 15 张卡把 `RT-02` 算作 `in-progress`。其余 15 张卡为 `pending`。不开始 `RT-04`。`2026-12-15 11:43:38 UTC` 起 `RT-04` 为 `in-progress` / `locally-accepted`。`runtime_pty` 5/5 PASS，run `982d130b-5870-4e26-a153-ac77aa14a9d4`。版本仍是 `0.1.23`。不 bump。`v0.1.23` Release 已于 `2026-12-15 11:39:57 UTC` 创建，逐作业 D 组尚未写入，所以 `RT-03` 不改为 `done`。上一句的其余 15 张卡把 `RT-04` 算作 `pending`。其余 14 张卡为 `pending`。不开始 `RT-05`。`2026-12-15 14:41:11 UTC` 按 ER-02 把因 pty 能力位与 `pty_session` 插入而移动的行号改到当前文件。行为句不改。版本仍是 `0.1.23`。不 bump。`2026-12-15 14:59:27 UTC` 起 `RT-03` 为 `done` / `complete`：`ci.yml` `49531038920` 与 `release.yml` `49531569092` 均为 success，`headSha` `4c89c1dbea0ede4796049f76d52112c9c49395bd1ca9a90d09007482b9de07a8`。`RT-04` 卡级 ER-05 已由仓库外报告满足，被审计划摘要 `de427f2ebb673c03e66fde9af5231beeb5dd4e1f80637e0cf28dff69546eca81`，不覆盖本修订，也不覆盖 `0.1.24`。本修订把工作区版本改为 `0.1.24`。`RT-04` 仍是 `in-progress` / `locally-accepted`。上一句的其余 14 张卡把 `RT-03` 算作 `in-progress`。其余 14 张卡在 `2026-12-15 14:59:27 UTC` 时为 `pending`。不开始 `RT-05` 属于该修订。`2026-12-16 01:46:28 UTC` 起 `RT-04` 为 `done` / `complete`：`ci.yml` `49570922676` 与 `release.yml` `49571427760` 均为 success，`headSha` `9cfef7ca8c1a95edd5d9f416bcb28da797406ccd92596dc01777a31f397e5142`。同日 `RT-05` 改为 `in-progress` / `locally-accepted`：`runtime_mount` 5/5 PASS（run `1bea8bc6-c7db-4cef-aae7-b9510108e8d6`），`error_catalog` 6/6 PASS（run `0235a0c9-8a2b-465a-adb8-8cf3dd08deeb`），零命中守卫输出 `OK: zero hits`。其余 13 张卡为 `pending`。版本仍是 `0.1.24`，不 bump 属于该本地验收。`RT-05` 卡级 ER-05 已由仓库外报告满足，被审计划摘要 `382c627951bbea642ae9d868a6fb8e002bae3284b7d73e068b6e10a85313d730`，不覆盖本修订，也不覆盖 `0.1.25`。`2026-12-16 01:58:40 UTC` 把工作区版本改为 `0.1.25` 并写入 C 组 ① 至 ⑥：`RT-05` 仍是 `in-progress` / `locally-accepted`，其余 13 张卡为 `pending`，不开始 `RT-06`。`2026-12-16 02:11:40 UTC` 起 `RT-05` 改为 `done` / `complete`：`ci.yml` `49697807984` 8/8 与 `release.yml` `49698257896` 6/6 均为 success，`headSha` `9ea556dfab2de2ad5d34950d14447fb72d3b4d1da2372108e5520e8c2ed8462f`（`v0.1.25` Release `publishedAt` `2026-12-16T02:04:29Z`）。同日 `RT-06` 改为 `in-progress` / `locally-accepted`：`runtime_port` 4/4 PASS（run `905abf6e-091f-411c-9430-3982275583bc`），`error_catalog` 6/6 PASS（run `9858952a-65a2-4182-9633-40a5df8c9f87`），零命中守卫输出 `OK: zero hits`，`fmt` 与 `clippy` exit 0。`RT-12` 至 `RT-05` 共 6 张卡为 `done` / `complete`，`RT-06` 为 `in-progress` / `locally-accepted`，其余 12 张卡为 `pending`。工作区版本仍是 `0.1.25`，不 bump，不开始 `RT-07`。`RT-06` 卡级 ER-05 已由仓库外报告满足，被审计划摘要 `62c496ffdd0caa35b9ede3ae40b9b49c9b9f915447ab05d8f02cd73d7f720205`，不覆盖本修订，也不覆盖 `0.1.26`。`2026-12-16 02:25:06 UTC` 把工作区版本改为 `0.1.26` 并写入 C 组 ① 至 ⑥：`RT-06` 仍是 `in-progress` / `locally-accepted`，`RT-12` 至 `RT-05` 共 6 张卡为 `done` / `complete`，其余 12 张卡为 `pending`，不开始 `RT-07`。`2026-12-16 02:32:09 UTC` 起 `RT-06` 改为 `done` / `complete`：`ci.yml` `49701678587` 8/8 与 `release.yml` `49701805375` 6/6 均为 success，`headSha` `cd9b5f6be7cde41964254f185285cec04864f630c89bea5f1749316673c888ad`（`v0.1.26` Release `publishedAt` `2026-12-16T02:28:20Z`）。同日 `RT-07` 改为 `in-progress` / `locally-accepted`：`runtime_network` 4/4 PASS（run `dc34594f-7c15-4e25-bb10-ddbce0e1322b`），`error_catalog` 6/6 PASS（run `075c7483-a8f7-4c17-b927-7489af789805`），零命中守卫输出 `OK: zero hits`，`fmt` 与 `clippy` exit 0。`RT-12` 至 `RT-06` 共 7 张卡为 `done` / `complete`，`RT-07` 为 `in-progress` / `locally-accepted`，其余 11 张卡为 `pending`。工作区版本仍是 `0.1.26`，不 bump，不开始 `RT-08`。`RT-07` 卡级 ER-05 已由仓库外报告满足，被审计划摘要 `932b21a07a2fb7b8b1b05feab66eeaadfef4530743e39539107685bd0aa2c6c5`，不覆盖本修订，也不覆盖 `0.1.27`。`2026-12-16 02:46:34 UTC` 把工作区版本改为 `0.1.27` 并写入 C 组 ① 至 ⑥：`RT-07` 仍是 `in-progress` / `locally-accepted`，`RT-12` 至 `RT-06` 共 7 张卡为 `done` / `complete`，其余 11 张卡为 `pending`，不开始 `RT-08`。`2026-12-16 02:55:57 UTC` 写入 `RT-07` D 组（`ci.yml` `49704564824` 8/8 与 `release.yml` `49704816543` 6/6 均为 success，`headSha` `84128290c09ccb92add48bc12bd15ab2ed4a9b15a35cfd57fd07da4c67d43800`，`v0.1.27` `publishedAt` `2026-12-16T02:49:36Z`），`RT-07` 改为 `done` / `complete`；同日完成 `RT-08` 本地验收并进入 `in-progress` / `locally-accepted`：`runtime_logs` 4/4 PASS（run `b668798e-0007-4b2e-b0f3-f5668d519d41`），`error_catalog` 6/6 PASS（run `e6f6b908-4e62-461b-a689-18d5b21fc4b4`），零命中守卫 `OK: zero hits`，`fmt` 与 `clippy` exit 0。当前 `RT-12` 至 `RT-07` 共 8 张卡为 `done` / `complete`，`RT-08` 为 `in-progress` / `locally-accepted`，其余 10 张卡为 `pending`。工作区版本仍是 `0.1.27`，不 bump，不开始 `RT-09`。`2026-12-16 03:15:25 UTC` 登记 `RT-08` 卡级 ER-05 r1 结果并关闭 3 条 P2：Hermes r1 为 `VERDICT: PASS`（0/0/0，只覆盖修订前摘要 `b17710efeee2eb94ba3607bd8410fcf1af2084543e259ae5e754f30ba140638f`，不覆盖本修订），OpenCode r1 首行误写 `VERDICT: PASS` 但第 10 节列出 3 条未接受 P2（`plan-status.md:5/29` 与 `plan-long.md:330` 段首旧句未加历史标定）并裁定 `FAIL`，按 `FAIL` 登记与关闭；已同步该三处段首为当前 `8/1/10` 与 `0.1.27`，并将 `OK: zero forbidden constructs in core/runtime src` 原文及 `事实基线` `尚无 MW-RT-012` 补齐。`RT-08` 卡级 ER-05 r2 已由仓库外 OpenCode 与 Hermes 满足（各自首行 `VERDICT: PASS`，P0、P1、P2 都是 0，被审摘要 `461ba368bf0a11c3ad2b2528b7dc8445aebf00bfb04e2f3ce285875e0498d6c6`，不覆盖本修订，也不覆盖 `0.1.28`）。`2026-12-16 03:30:28 UTC` 把工作区版本改为 `0.1.28` 并写入 C 组 ① 至 ⑥：`RT-08` 仍是 `in-progress` / `locally-accepted`，`RT-12` 至 `RT-07` 共 8 张卡为 `done` / `complete`，其余 10 张卡为 `pending`，不开始 `RT-09`。`2026-12-16 03:46:29 UTC` 写入 `RT-08` D 组（`ci.yml` `49710907096` 8/8 与 `release.yml` `49711037718` 6/6 均为 success，`headSha` `9dbfc2696f445083dc295a2c49194a547d7733b4ae659285035803584c985cc8`，`v0.1.28` `publishedAt` `2026-12-16T03:33:50Z`），`RT-08` 改为 `done` / `complete`；修复「独立评审记录」引言重文并恢复表头行；同日完成 `RT-09` 本地验收并进入 `in-progress` / `locally-accepted`：`runtime_stats` 2/2 PASS（`03:36:17 UTC`，run `36a1f46a-64d7-4cbe-ad00-5b1836c757e6`），零命中守卫 `OK: zero hits`，源码无禁止构造检查 `OK: zero forbidden constructs in core/runtime src`，`fmt` 与 `clippy` exit 0。当前 `RT-12` 至 `RT-08` 共 9 张卡为 `done` / `complete`，`RT-09` 为 `in-progress` / `locally-accepted`，其余 9 张卡为 `pending`。工作区版本仍是 `0.1.28`，不 bump，不开始 `RT-10`。`2026-12-16 03:59:12 UTC` 登记 `RT-09` ER-05 r1 结果并关闭 OpenCode P2-01：Hermes r1 为 `VERDICT: PASS`（0/0/0，只覆盖修订前计划 `bd002038affaab04a25394676962f336b2b34c658cef58a5a2e126a04bda5bbc` 等 11 个文件哈希，不覆盖本修订），OpenCode r1 为 `VERDICT: FAIL`（0/0/1 P2 指出 `plan-status.md:41` 将 `RT-08` C 组 ⑦–⑨ 误记在 `03:30:28 UTC`）；已将该行拆分为 `03:30:28 UTC` 完成 C 组 ①–⑥、随后于 `03:32:33 UTC` 提交与 `03:33:50 UTC` Release 完成 C 组 ⑦–⑨，等待 `RT-09` ER-05 r2 双审，不开始 `RT-10`。`RT-09` 卡级 ER-05 r2 已由仓库外 OpenCode 与 Hermes 满足（各自首行 `VERDICT: PASS`，P0、P1、P2 都是 0，被审摘要 `5807ddd2104b8001c469d6de20c45606cd4d9b562de7889d44113d100cfc102e`，不覆盖本修订，也不覆盖 `0.1.29`）。`2026-12-16 04:20:51 UTC` 把工作区版本改为 `0.1.29` 并写入 C 组 ① 至 ⑥：`RT-09` 仍是 `in-progress` / `locally-accepted`，`RT-12` 至 `RT-08` 共 9 张卡为 `done` / `complete`，其余 9 张卡为 `pending`，不开始 `RT-10`。`2026-12-16 04:31:36 UTC` 写入 `RT-09` D 组（`ci.yml` `49717778844` 8/8 与 `release.yml` `49717893871` 6/6 均为 success，`headSha` `bf9a2dacbc1fa1f09b2c17e0b2ef78997b23b4366976f5723c3f5b46aae679ce`，`v0.1.29` Release `publishedAt` `2026-12-16T04:23:49Z`），`RT-09` 改为 `done` / `complete`；同日完成 `RT-10` 本地验收并进入 `in-progress` / `locally-accepted`：`runtime_health` 3/3 PASS（`04:28:06 UTC`，run `6f5ff454-76a3-4c64-8e95-5f61524acccb`），零命中守卫 `OK: zero hits`，源码无禁止构造检查 `OK: zero forbidden constructs in core/runtime src`，`fmt` 与 `clippy` exit 0。当前 `RT-12` 至 `RT-09` 共 10 张卡为 `done` / `complete`，`RT-10` 为 `in-progress` / `locally-accepted`，其余 8 张卡为 `pending`。`RT-10` 卡级 ER-05 已由仓库外 OpenCode 与 Hermes 满足（各自首行 `VERDICT: PASS`，P0、P1、P2 都是 0，被审摘要 `1a4b4539079a28c5a1ecee65beabd471679e85233e861a6c8a26f7894e0d8b12`，不覆盖本修订，也不覆盖 `0.1.30`）。`2026-12-16 04:44:39 UTC` 把工作区版本改为 `0.1.30` 并写入 C 组 ① 至 ⑥：`RT-10` 仍是 `in-progress` / `locally-accepted`，不开始 `RT-11`。`2026-12-16 04:51:20 UTC` 写入 `RT-10` D 组（`ci.yml` `49720891986` 8/8 与 `release.yml` `49721003556` 6/6 均为 success，`headSha` `58cdb5ac123ef6adf82f79e789d7915b0621efa7d88a69845773bcf7aab65471`，`v0.1.30` Release `publishedAt` `2026-12-16T04:47:00Z`），`RT-10` 改为 `done` / `complete`；同日完成 `RT-11` 本地验收并进入 `in-progress` / `locally-accepted`：`runtime_events` 3/3 PASS（`04:51:15 UTC`，run `bf14129c-902c-471f-b969-7b0302076c98`），`error_catalog` 6/6 PASS（`04:51:16 UTC`，run `e0377f71-2ef3-4bea-804b-7534001e6ff6`），零命中守卫 `OK: zero hits`，源码无禁止构造检查 `OK: zero forbidden constructs in core/runtime src`，`fmt` 与 `clippy` exit 0。当时（`2026-12-16 06:01:07 UTC`）`RT-12` 至 `BD-02` 共 14 张卡为 `done` / `complete`，`BD-03` 为 `in-progress` / `verified`，其余 4 张卡为 `pending`。工作区版本已推进至 `0.1.34`（`2026-12-16 06:01:07 UTC` 完成 `BD-03` ER-05 双审 `PASS` 与 C 组 ①–⑥，全量 `159/159 PASS`），当时待完成 C 组 ⑦–⑨；不开始 `LG-01`。`2026-12-16 06:11:00 UTC` 写入 `BD-03` D 组与 `LG-01` 本地验收：核对 `v0.1.34`（`publishedAt` `2026-12-16T06:02:56Z`，`headSha` `7171bb68c70599ec2a22925efd5be1e3f475d3874b15f5cbb081dc97a4d43594`），`ci.yml` `49731302182` 8/8 与 `release.yml` `49731427486` 6/6 全为 `success`，`BD-03` 改为 `done` / `complete`；当时（`06:11:00 UTC`）`LG-01` 曾完成本地验收并进入 `in-progress` / `locally-accepted`，工作区版本曾是 `0.1.34`。`2026-12-16 06:31:20 UTC` 起工作区版本改为 `0.1.35`：`LG-01` 卡级 ER-05 双审已由仓库外 `PASS` 满足（`0 P0 / 0 P1 / 0 P2`，被审摘要 `aab50c09258ccd84a4e22e406401200ab8b2208cf7a571446dcb84f120272d06`，不覆盖本修订，也不覆盖 `0.1.35`）；完成 C 组 ①–⑥（`version_surface_sync` 4/4 PASS、全量 `163/163 PASS`、release smoke `midway 0.1.35` / `"0.1.35"`）。当时（`2026-12-16 06:31:20 UTC`）`LG-01` 曾为 `in-progress` / `verified`，工作区版本为 `0.1.35`。`2026-12-16 06:39:00 UTC` 写入 `LG-01` D 组与 `LG-02` 本地验收：核对 `v0.1.35`（`publishedAt` `2026-12-16T06:34:09Z`，`headSha` `442b8d21981b0aca11b65b041c84a1888bcccbe7f3edd25db357058d75c27eef`），`ci.yml` `49735852334` 8/8 与 `release.yml` `49735986253` 6/6 全为 `success`，`LG-01` 改为 `done` / `complete`；同日完成 `LG-02` 本地验收并进入 `in-progress` / `locally-accepted`（`ledger_reconcile` 5/5 PASS、`error_catalog` 6/6 PASS、`fmt` 与 `clippy` exit 0、静态守卫与未修改边界通过）。当时（`06:39:00 UTC` / `06:54:00 UTC`）`RT-12` 至 `LG-01` 共 16 张卡曾为 `done` / `complete`，`LG-02` 曾为 `in-progress` / `locally-accepted`，其余 2 张卡为 `pending`，工作区版本曾是 `0.1.35`（`2026-12-16 06:54:00 UTC` 曾登记 `LG-02` ER-05 r1 意见并修订关闭全部 P2，等待 r2）。当时（`2026-12-16 07:09:40 UTC`）`RT-12` 至 `LG-01` 共 16 张卡曾为 `done` / `complete`，`LG-02` 曾为 `in-progress` / `verified`，其余 2 张卡为 `pending`，工作区版本曾为 `0.1.36`（`LG-02` ER-05 r2 双审 `PASS` 且完成 C 组 ①–⑥，当时待 C 组 ⑦–⑨）。`2026-12-16 07:32:00 UTC` 写入 `LG-02` C 组 ⑦–⑨（Commit `fc77f7a7dce03e01d0bdbc64990c692149f8255b108d6e423aed6379be0d4ad6`，`CommitDate` `2026-12-16 07:16:21 UTC`，`entries=163` `a402b998deffda0c88573a955031cfbb22cefbc8c8b7d135e924c28d81bbd622`，`v0.1.36` `publishedAt` `2026-12-16T07:18:42Z`）与 D 组（`ci.yml` `49742268080` 8/8 与 `release.yml` `49742563662` 6/6 全为 `success`），`LG-02` 改为 `done` / `complete`；同日完成 `GS-01` 本地产出与验证并进入 `in-progress` / `locally-accepted`（新增 `docs/development/ui-01-spike.md` 138 行，不选定框架且无三端实测数值，两项 Python 验收脚本返回 `OK`，`libra status` 严格限三文件白名单，故意不改 `plan-long.md` 并将在 `HO-01` 同步）。当时（`GS-01` r2 报告落盘 Hermes mtime `07:52:41 UTC` 与 OpenCode mtime `07:53:34 UTC`、`CommitDate` `07:54:41 UTC`、CI 创建 `07:55:04 UTC`，原 `07:55:00 UTC` 记账条曾将审批置后并已按实测更正）`GS-01` 曾推进为 `in-progress` / `verified`。`2026-12-16 08:06:00 UTC` 写入 `GS-01` C 组 ⑦–⑧ 与 D 组并关闭 `GS-01` 为 `done` / `complete`；随后在 `08:06:00..08:30:31 UTC` 曾尝试 `HO-01` 并完成 `0.1.36` 树全量 `168/168 PASS`（run `e7db2d5d-3c75-4e38-9b56-117f849e4d6f`）。`2026-12-16 08:55:01 UTC` 依 `ER-10` 登记 `HO-01` ER-05 r2 结果（Hermes `PASS` `0/0/0`；OpenCode `FAIL` `0/1/5` 指出 `P1-01` 缺失同步适配器 trait 与 `P2-01..P2-05`），暂将 `HO-01` 置为 `blocked` / `locally-accepted` 并恢复移交前能力/延后状态，按写集新增并本地交付前滚修复卡 `FIX-01`（`v0.1.37`，`crates/midway-runtime` 新增 `pub trait RuntimeAdapter`、`FakeRuntime` 27 方法委托与 `tests/runtime_adapter.rs` `3/3 PASS` run `865845d0-80d3-48c8-8a85-3bd96aa0edd0`，`fmt`/`clippy` exit 0、`architecture.md:64` 与 `tests/INDEX.md:43` 已同步）并同步关闭 `P2-01..P2-05`。目前待 `FIX-02` ER-05 双审。本修订（`2026-12-16 09:21:00 UTC`）：`FIX-01` ER-05 r1 中 OpenCode 判 `FAIL`（`0/1/0 P1-01`：外部实现缺 `ContainerId` 构造与 `LogCursor` 位置读写原语）、Hermes 判 `FAIL`（`0/0/4 P2-01..P2-04`：G-03 AC 超 8、G-04 `landing` 多算 `lib.rs`、异常值不合表、`.config/nextest.toml:4-5` 重试仅限 `profile.ci`），二者均只覆盖修订前 `565c7487...` 等 10 文件；依 `G-03`/`G-09` 自 `FIX-01` 拆出 `FIX-02`（`v0.1.37`，暂存原未提交 `FIX-01` 代码后于 `lifecycle/mod.rs` 公开 `ContainerId::from_raw`、`logs/mod.rs` 公开 `LogCursor::from_position/position/set_position`、`tests/runtime_primitives.rs` 4/4 PASS run `de460209-e036-493c-b8de-4984cda4eace`、`fmt`/`clippy` exit 0），`FIX-01` 顺延 `v0.1.38` 并暂置 `blocked / 空`，`HO-01` 仍为 `blocked / locally-accepted`，并补全 `RT-11/BD-01..03` `profile.ci` 重试口径说明与 `RT-02` ER-02 行号。当时（`09:21:00 UTC`）共 21 张卡中 `RT-12` 至 `GS-01` 共 18 张为 `done` / `complete`，`FIX-02` 为 `in-progress` / `locally-accepted`，`FIX-01` 为 `blocked` / `空`，`HO-01` 为 `blocked` / `locally-accepted`，`0` 张 `pending`，当时版本 `0.1.36`。当时（`09:46:00 UTC`）共 22 张卡中 `RT-12` 至 `GS-01` 共 18 张为 `done / complete`，`FIX-02` 为 `in-progress / locally-accepted`，`FIX-01`、`FIX-03`、`HO-01` 为 `blocked`，当时版本 `0.1.36` 并重跑 `runtime_log_cursor` 3/3 PASS（run `08ba9d1e-b804-4621-9cdf-4f4a5cd35b2b`）。`2026-12-16 10:05:00 UTC`：登记 `FIX-02` ER-05 r2 结果（OpenCode `VERDICT: FAIL` `0/0/3 P2-01..P2-03`、Hermes `VERDICT: FAIL` `0/0/4 P2-01..P2-04`；`FIX-02` 代码、`tests/runtime_log_cursor.rs` 3/3、`architecture.md:64` 与 `tests/INDEX.md:43` 均独立通过）并依 `G-03`/`G-09` 完成 23 卡拆卡与整改：同步 `### 成功定义`（`0.1.20..0.1.36 -> GS-01 -> 0.1.37..0.1.40 -> HO-01`）；将 `RuntimeAdapter` 27 项方法拆分为 `FIX-01`（`v0.1.38`，核心 13 方法，`AC=8/8`、`landing=2/3`）与 `FIX-04`（`v0.1.39`，`split-from=FIX-01`、`deps=FIX-01`，扩展 14 方法，`AC=7/8`、`landing=2/2`，暂置 `blocked / 空`）；将 `FIX-03` 顺延至 `v0.1.40`（`deps=FIX-04`，`AC=8/8` 严格单谓词、`landing=1/1`）；修正 `HO-01` row 1 证据锚点为 `HO-01 ER-05 r2` 实际表行并将 `HO-01` `Granularity` 与 `Dependencies` 对齐 `deps=GS-01,FIX-03`；追加 `FIX-02 ER-05 r2` 评审行与表后范围声明。当时（`2026-12-16 10:05:00 UTC`）23 张卡中 18 张为 `done / complete`，`FIX-02` 为 `in-progress / locally-accepted`，`FIX-01`、`FIX-04`、`FIX-03`、`HO-01` 共 4 张为 `blocked`，`0` 张 `pending`，工作区版本保持 `0.1.36`。本修订（`2026-12-16 10:25:00 UTC`）：登记 `FIX-02` ER-05 r3 结果（OpenCode `VERDICT: FAIL` `0/0/3` `P2-01..P2-03`、Hermes `VERDICT: FAIL` `0/0/3` `P2-01..P2-03`；`FIX-02` 游标代码、全部 8 条 AC、`tests/runtime_log_cursor.rs` `3/3 PASS` 与文档索引均独立通过）；依 `G-03`/`G-09` 关闭 r3 `P2-01..P2-03` 并扩展为 25 卡严格单谓词链（`FIX-02` `0.1.37` → `FIX-01` `0.1.38` 核心 8 方法 `8/8` → `FIX-05` `0.1.39` exec/sink 5 方法 `8/8` → `FIX-04` `0.1.40` PTY/挂载/端口/网络 7 方法 `7/8` → `FIX-06` `0.1.41` 日志/采样/健康 7 方法 `7/8` → `FIX-03` `0.1.42` `ContainerId::from_raw` 与外部适配器 `8/8` → `HO-01` `no-release`）：① 更正 `FIX-02` `Out of scope` 至 `FIX-03`（`v0.1.42`）与本地验收记录；② 自 `FIX-01` 拆出 `FIX-05`（`v0.1.39`，`split-from=FIX-01`，`deps=FIX-01`），将 `FIX-01` 收敛为核心 8 方法 8 条单结果 AC，将 `exec` 与四项 `*_with_sink` 移入 `FIX-05` 的 8 条单结果 AC；③ 自 `FIX-04` 拆出 `FIX-06`（`v0.1.41`，`split-from=FIX-04`，`deps=FIX-04`），将 `FIX-04` 收敛为 `attach`/`resize`/`pty_size`/`close`/`mount`/`bind_port`/`reserve_network` 7 项方法（`7/8` 单结果 AC），将 `logs`/`stats`/`health` 7 项方法移入 `FIX-06`（`7/8` 单结果 AC）；④ `FIX-03` 保留 8 条已审 AC 并顺延 `v0.1.42`（`deps=FIX-06`），同步 `HO-01` 行号、25 卡审计表、`### 成功定义`、`check_plan_hygiene.py` 与 `make_review_briefs.py`。当时（`2026-12-16 17:43:00 UTC`）曾保持 `0.1.37` 并闭环 `FIX-01` ER-05 r2 P2：当时 25 张卡中曾为 19 张 `done / complete`，`FIX-01` 为 `in-progress / locally-accepted`，`FIX-05`、`FIX-04`、`FIX-06`、`FIX-03`、`HO-01` 共 5 张为 `blocked`，`0` 张 `pending`。此前（`2026-12-16 17:54:00 UTC`）曾将工作区版本改为 `0.1.38`：`FIX-01` 卡级 ER-05 r3 已由仓库外 OpenCode（run `8cec50ac-becc-443e-9023-6b37bac87ed6`）与 Hermes（run `10a14d0f-8f04-40a5-95ae-d8762913d531`）各给出首行 `VERDICT: PASS`（`0/0/0`，只覆盖 `0.1.37` 树计划 `43ba1a52...` 等 10 文件，不覆盖当时修订与 `0.1.38`），完成 C.1–C.6（全量 `179/179 PASS`、冒烟 `midway 0.1.38`）；当时 25 张卡中曾为 19 张 `done / complete`，`FIX-01` 为 `in-progress / locally-accepted`（待 C.7–C.9 与 D 组），`FIX-05`、`FIX-04`、`FIX-06`、`FIX-03`、`HO-01` 共 5 张为 `blocked`。`2026-12-17 02:11:44 UTC`：写入 `FIX-01` `v0.1.38` 提交 `4dc36d33792ff55dbcd59aa0170af2a7743d100c63c54384887b416c571d40c4` C.7–C.9 与 D 组 14/14（`ci.yml` `49865244384` 8/8、`release.yml` `49865425397` 6/6 全为 `success`）并关闭 `FIX-01` 为 `done / complete`，完成 `FIX-05` 同 Rex session 并行交付与本地验收（`runtime_adapter_exec_events` `8/8 PASS` run `1d5ed4c9-6155-402e-aba9-21cedaaac2f7`、`fmt`/`clippy` exit 0、`OK: zero hits`、`OK: zero forbidden constructs in core/runtime src`）；当前 25 张卡中 `RT-12` 至 `FIX-01` 共 20 张为 `done / complete`，当时（`2026-12-17 02:11:44 UTC`）曾完成 `FIX-05` 同 Rex session 并行交付与本地验收（`runtime_adapter_exec_events` `8/8 PASS` run `1d5ed4c9-6155-402e-aba9-21cedaaac2f7`、`fmt`/`clippy` exit 0、`OK: zero hits`、`OK: zero forbidden constructs in core/runtime src`），当时工作区版本为 `0.1.38`。当时（`2026-12-17 02:33:46 UTC`）曾将工作区版本改为 `0.1.39`：`FIX-05` 卡级 ER-05 r1 已由仓库外 OpenCode（run `984e3e06-61ab-4e0f-8718-31f57b62d003`）与 Hermes（run `0f5c26b2-fc08-4a74-b546-0ab9a28bc6fc`）各给出首行 `VERDICT: PASS`（`0/0/0`，只覆盖 `0.1.38` 树计划 `ecbde0fd...` 等 9 文件，不覆盖当时修订与 `0.1.39`），完成 C.1–C.6（`version_surface_sync` 4/4 `ae790d7b...`、全量 `187/187 PASS` `3f10dd74...`、冒烟 `midway 0.1.39`）；当时 25 张卡中曾为 20 张 `done / complete`，`FIX-05` 为 `in-progress / locally-accepted`，`FIX-04`、`FIX-06`、`FIX-03`、`HO-01` 共 4 张为 `blocked`。`2026-12-17 02:47:46 UTC`：写入 `FIX-05` `v0.1.39` 提交 `806f610e708474e7b1952fd154e39dd4cb05fa4bca55fdf9f6cdb7a9425c81de` C.7–C.9 与 D 组 14/14（`ci.yml` `49960620852` 8/8、`release.yml` `49960752555` 6/6 全为 `success`）并关闭 `FIX-05` 为 `done / complete`，完成 `FIX-04` 同 Rex session 并行交付与本地验收（`runtime_adapter_ext` `7/7 PASS` run `f089d7ba-c23d-4c03-b58c-1376eb86178a`、`fmt`/`clippy` exit 0、`OK: zero hits`、`OK: zero forbidden constructs in core/runtime src`）；当时（`2026-12-17 02:47:46 UTC`）曾完成 `FIX-04` 本地并行交付与验收。`2026-12-17 02:58:00 UTC`：登记 `FIX-04` ER-05 r1 结果（OpenCode `VERDICT: FAIL` `0/0/2` nextest run `62fa2f07-f42a-4674-93f9-be28f34c90e6`、Hermes `VERDICT: FAIL` `0/0/2` nextest run `72cb8f82-da3f-45ea-ad70-8cc87b1c4975`，二者确认 `FIX-04` 7 条 AC、`7/7 PASS`、`fake/mod.rs:1-453` 零改动与 `FIX-05` D 组 14/14 全部通过，仅提出同源 `P2-01` `plan-status.md:41` 末尾旧写 `最新 FIX-01` 与 `P2-02` `adapter/mod.rs:85` doc 误写 `lexically`）并闭环 r1 P2：① 更新 `plan-status.md:41` 为 `RT-12` 至 `FIX-05`（`v0.1.20..v0.1.39`）与 `GS-01` D 组已写入各卡且最新为 `FIX-05`（`49960620852` 8/8、`49960752555` 6/6、`806f610e...`）；② 将 `crates/midway-runtime/src/adapter/mod.rs:85` doc 改为 `Records a path that resolves strictly inside allowed_root without mounting.`；当时（`2026-12-17 02:58:00 UTC`）曾保持 `0.1.39` 并闭环 `FIX-04` r1 P2：当时 25 张卡中 `RT-12` 至 `FIX-05` 共 21 张为 `done / complete`，`FIX-04` 为 `in-progress / locally-accepted`，`FIX-06`、`FIX-03`、`HO-01` 共 3 张为 `blocked`，`0` 张 `pending`。`2026-12-17 03:06:00 UTC` 把工作区版本改为 `0.1.40` 并写入 `FIX-04` C 组 ①–⑥：`FIX-04` 卡级 ER-05 r2 已由仓库外 OpenCode（run `b8771a54-e82c-4b70-8d6c-d221b4959aaa`）与 Hermes（run `daae2806-de35-48ae-b63e-18c126eea5a8`）各给出首行 `VERDICT: PASS`（`0/0/0`，只覆盖 `0.1.39` 树计划 `663d1b74...` 等 9 文件，不覆盖本修订与 `0.1.40`）；完成 C.1–C.6（`version_surface_sync` 4/4 PASS `41631a25-d544-44d2-9eaa-c917df71241f`、全量 `194/194 PASS` `19a12ec6-cd38-4569-8fe3-ace8d2b90b3e`、冒烟 `midway 0.1.40`），待执行 C.7–C.9 与 D 组。当前 25 张卡中 `RT-12` 至 `FIX-05` 共 21 张为 `done / complete`，`FIX-04` 仍为 `in-progress / locally-accepted`，`FIX-06`、`FIX-03`、`HO-01` 共 3 张为 `blocked`，`0` 张 `pending`，不开始 `FIX-06`。

### 使用规则

每次推进任务卡，须在同一变更同步 [计划执行台账](plan-status.md) 的任务状态、版本或提交和 UTC 时间。日期计划登记于 [长期路线图](plan-long.md)。证据只写入本文件的任务卡与「实施证据汇总」；禁止另建证据目录或证据文件。

若 `HO-01` 推送并完成其自身 D 组之后，仍需要一笔纯记账收口提交，该提交的 D 组按模板终止链例外，由下一次 `plan-status.md` 例行同步补记。此协议在执行前预登记。`HO-01` 自身不是该例外：它推送后须取得自己的 D 组。

## 文档职责

本文冻结跨平台运行时契约、有界解析预算和资源账本模型，使后续镜像、网络与平台后端可以接同一套错误码和假后端。目标是在不启动宿主容器或虚拟机的前提下，用假后端证明成功、取消和不支持能力都不会留下资源。

### 适用范围

- 新 crate `midway-runtime` 的同步契约、假后端和错误码 `MW-RT-*`
- `midway-core` 中的归档预算、文档预算和 `resources.json` 账本
- 既有 IPC v1 事件环上的四个生命周期事件名称
- 平台集 `linux`、`macos`、`windows` 上的同一套契约测试
- 一份不选定框架的 GUI 对照说明

### 非目标

- 不拉取 OCI 镜像，不实现内容寻址存储（`MW-02`，`DEFER-RC-03`）
- 不解析或合并 Compose 文件（`DC-01`，`DEFER-RC-04`）
- 不实现 Linux、macOS、Windows 真实后端，也不做真实网络、DNS 或挂载系统调用（`MW-04`、`MW-05`、`MW-06`、`MW-07`，`DEFER-RC-02`）
- 不新增 CLI 子命令，不修改 IPC 帧种类，不把容器 id 放进事件帧（`DEFER-RC-01`）
- 不选定 GPUI、Tauri 或 Iced，不测量安装包体积（`DEFER-RC-05`、`DEFER-RC-06`）

### 成功定义

- 假后端上，成功路径留下声明的记录；取消返回 `MW-RT-004` 且记录数不变；缺少能力时返回 `MW-RT-001` 且记录数不变
- 归档与文档超限返回 `MW-BND-*`，调用前后目标目录之外没有新文件
- `resources.json` 可往返；对账函数不改写输入账本
- 四个生命周期名称能经现有事件环回放，`detail` 为 `[REDACTED]`
- 按版本顺序完成 `0.1.20` 至 `0.1.36` 发布后以 `no-release` 推送 `GS-01`，再完成 `0.1.37` 至 `0.1.42` 的逐卡发布，最后以 `no-release` 推送 `HO-01`；全部非延后卡 `Lifecycle=done` 且 `Acceptance=complete`

## 事实基线

> 行号在 `2026-12-14 15:50:37 UTC` 对照 `HEAD=7d7535556b8c9c601300f7f46208b2e082f634ae0c9f1ae34e9b3b5a87842e4c` 读取。`2026-12-15 06:42:31 UTC` 按 ER-02 刷新错误码行。`2026-12-15 06:57:15 UTC` 按 ER-02 把 Workspace 行的版本改为 `0.1.20`。`2026-12-15 07:10:29 UTC` 按 ER-02 写入 `midway-runtime` 成员。`2026-12-15 07:26:23 UTC` 按 ER-02 把 Workspace 行的版本改为 `0.1.21`。`2026-12-15 07:43:26 UTC` 按 ER-02 写入 `MW-RT-002`、`MW-RT-003`、`MW-RT-004`，并刷新架构行号。`2026-12-15 07:48:09 UTC` 按 ER-02 把 Workspace 行的版本改为 `0.1.22`。`2026-12-15 08:11:28 UTC` 按 ER-02 写入 `MW-RT-005`，并把 `RT-01`、`RT-02` 里因 exec 能力位与 `exec_records` 插入而移动的行号改到当前文件。行为句不改。被审 `RT-12` 树的版本仍是 `0.1.19`。其余行仍是开工前的 `HEAD`，除非该行另有刷新时间。`rk8s` 只作为外部参照。`2026-12-15 11:22:46 UTC` 按 ER-02 把 Workspace 行的版本改为 `0.1.23`。`2026-12-15 11:43:38 UTC` 按 ER-02 写入 `MW-RT-006`。行为句不改既有生命周期与 exec 句。`2026-12-15 14:41:11 UTC` 按 ER-02 把 `RT-01`、`RT-02`、`RT-03` 里因 pty 能力位与 `pty_session` 插入而移动的行号改到当前文件。行为句不改。`2026-12-15 14:59:27 UTC` 按 ER-02 把 Workspace 行的版本改为 `0.1.24`。`2026-12-16 01:46:28 UTC` 按 ER-02 写入 `MW-RT-007`，并把 `RT-01`、`RT-02`、`RT-03`、`RT-04` 里因 mount 能力位与 `mount` 插入而移动的行号改到当前文件。行为句不改。版本仍是 `0.1.24`。`2026-12-16 01:58:40 UTC` 按 ER-02 把 Workspace 行的版本改为 `0.1.25`。`2026-12-16 02:11:40 UTC` 按 ER-02 写入 `MW-RT-008` 与 `MW-RT-009`，并把 `RT-01` 至 `RT-05` 里因 port 能力位与 `bind_port` 插入而移动的 `contract/mod.rs` 与 `fake/mod.rs` 行号改到当前文件。行为句不改。工作区版本仍是 `0.1.25`。`2026-12-16 02:25:06 UTC` 按 ER-02 把 Workspace 行的版本改为 `0.1.26`。`2026-12-16 02:32:09 UTC` 按 ER-02 写入 `MW-RT-010`，并把 `RT-01` 至 `RT-06` 里因 network 能力位与 `reserve_network` 插入而移动的 `contract/mod.rs` 与 `fake/mod.rs` 行号改到当前文件。行为句不改。工作区版本仍是 `0.1.26`。`2026-12-16 02:46:34 UTC` 按 ER-02 把 Workspace 行的版本改为 `0.1.27`。`2026-12-16 02:55:57 UTC` 按 ER-02 写入 `MW-RT-011`，并把 `RT-01` 至 `RT-07` 里因 logs 能力位与日志环插入而移动的 `contract/mod.rs` 与 `fake/mod.rs` 行号改到当前文件。行为句不改。工作区版本仍是 `0.1.27`。`2026-12-16 03:15:25 UTC` 补写 `MW-RT-012` 尚未登记句，版本仍是 `0.1.27`。`2026-12-16 03:30:28 UTC` 按 ER-02 把 Workspace 行的版本改为 `0.1.28`。`2026-12-16 03:46:29 UTC` 按 ER-02 把 `RT-01` 至 `RT-08` 里因 stats 能力位与 `latest_stats` 插入而移动的 `contract/mod.rs` 与 `fake/mod.rs` 行号改到当前文件。行为句不改。工作区版本当时仍是 `0.1.28`。`2026-12-16 04:20:51 UTC` 按 ER-02 把 Workspace 行的版本改为 `0.1.29`。`2026-12-16 04:31:36 UTC` 按 ER-02 把 `RT-01` 至 `RT-09` 里因 health 能力位与 `health_status` 插入而移动的 `contract/mod.rs` 与 `fake/mod.rs` 行号改到当前文件。行为句不改。工作区版本当时仍是 `0.1.29`。`2026-12-16 04:44:39 UTC` 按 ER-02 把 Workspace 行的版本改为 `0.1.30`。`2026-12-16 04:51:20 UTC` 按 ER-02 写入 `MW-RT-012`、刷新 `docs/development/architecture.md:68` 行号，并把 `RT-01` 至 `RT-10` 里因 `events` 导入与四个 `*_with_sink` 方法插入而移动的 `fake/mod.rs` 行号改到当前文件。行为句不改。工作区版本已推进至 `0.1.31`。`2026-12-16 05:18:00 UTC` 与 `05:26:30 UTC` 按 ER-02 写入 `MW-BND-001`、刷新 `architecture.md:72`、`lib.rs:3-10`、`catalog.rs:6-13`、`catalog.rs:59-71`、`envelope/mod.rs:81-90` 与 `RT-12` 至 `RT-11` 30 处 `catalog.rs` 引用；`2026-12-16 05:34:05 UTC` 按 ER-02 把 Workspace 行的版本改为 `0.1.32`；`2026-12-16 05:42:00 UTC` 按 ER-02 写入 `MW-BND-002` 并刷新 `docs/error-codes.md:65`（`40` 退出码行）；`2026-12-16 05:47:32 UTC` 按 ER-02 把 Workspace 行的版本改为 `0.1.33`；`2026-12-16 05:56:00 UTC` 按 ER-02 写入 `MW-BND-003` 并刷新 `docs/error-codes.md:66`（`40` 退出码行）；`2026-12-16 06:01:07 UTC` 按 ER-02 把 Workspace 行的版本改为 `0.1.34`；`2026-12-16 06:11:00 UTC` 按 ER-02 写入 `MW-LED-001`、刷新 `docs/development/architecture.md:76`、`crates/midway-core/src/lib.rs:3-11`（第 7 行已含 `ledger` 模块，第 `18-21` 行导出账本类型）、`crates/midway-core/src/error/catalog.rs:6-14`、`catalog.rs:60-75`、`envelope/mod.rs:81-91`、`docs/error-codes.md:40-55`、`docs/error-codes.md:67`、`docs/development/architecture.md:108` 与 `RT-12` 至 `BD-03` 因 `ErrorCategory::Ledger` 与账本节插入而移动的行号；`2026-12-16 06:31:20 UTC` 按 ER-02 把 Workspace 行的版本改为 `0.1.35`；`2026-12-16 06:39:00 UTC` 按 ER-02 写入 `MW-LED-002` 并刷新 `crates/midway-core/src/error/catalog.rs:60-76`、`docs/error-codes.md:40-56`、`BD-01` 至 `BD-03` `docs/error-codes.md:68`、`LG-01` `docs/error-codes.md:69`、`crates/midway-core/src/ledger/mod.rs:23-131` / `137-201` 与 `LG-02` `crates/midway-core/src/lib.rs:3-11`（`06:54:00 UTC` 补齐 `BD-01..BD-03` `docs/error-codes.md:68` 引用）；`2026-12-16 07:09:40 UTC` 按 ER-02 把 Workspace 行的版本改为 `0.1.36`。`2026-12-16 09:46:00 UTC` 按 ER-02 将 `lifecycle/mod.rs` 还原回 `HEAD`（`RT-02` 恢复 `:48-55` 与 `:85-102`），保持 `logs/mod.rs:170-185`（`:1-168` 不变），同步 `architecture.md:64` 与 `tests/INDEX.md:43` 为 `runtime_log_cursor`；`2026-12-16 15:13:08 UTC` 完成 `FIX-02` C.2 bump 并刷新 `docs/development/architecture.md:32`，工作区版本改为 `0.1.37`。`2026-12-16 17:36:37 UTC` 按 ER-02 刷新因 `FIX-01` 新增 `adapter` 模块（`crates/midway-runtime/src/lib.rs:3`、`crates/midway-runtime/src/lib.rs:17`）后顺移的 `lib.rs` 导出行号（`:25` 为 `lifecycle`、`:26` 为 `logs`），并登记 `crates/midway-runtime/src/adapter/mod.rs:1-32`、`fake/mod.rs:455-487`、`tests/runtime_adapter.rs:1-157`、`docs/development/architecture.md:64` 与 `tests/INDEX.md:44`，当时工作区版本保持 `0.1.37`。`2026-12-16 17:49:23 UTC` 完成 `FIX-01` C.2 bump 并刷新 `docs/development/architecture.md:32`，工作区版本改为 `0.1.38`。`2026-12-17 02:11:44 UTC` 按 ER-02 登记 `FIX-05` 本地交付：`crates/midway-runtime/src/adapter/mod.rs:1-66`（新增 `events`/`exec` 导入与 5 项 trait 方法）、`crates/midway-runtime/src/fake/mod.rs:455-524`（`:1-453` 零改动）、`crates/midway-runtime/tests/runtime_adapter_exec_events.rs:1-174`、`docs/development/architecture.md:64` 与 `tests/INDEX.md:45`；当时工作区版本仍保持 `0.1.38`。`2026-12-17 02:32:10 UTC` 完成 `FIX-05` C.2 bump 并刷新 `docs/development/architecture.md:32`，工作区版本改为 `0.1.39`。`2026-12-17 02:47:46 UTC` 闭环 `FIX-05` D 组 14/14 后按 ER-02 登记 `FIX-04` 本地交付：`crates/midway-runtime/src/adapter/mod.rs:1-108`（顶部新增 `std::path::Path` 与 4 项 `crate::` 导入，将 `FIX-01` 核心 8 方法顺移至 `:16-39`、`FIX-05` 5 方法顺移至 `:41-71`，末尾追加 7 项扩展方法至 `:73-108`）、`crates/midway-runtime/src/fake/mod.rs:525-567`（`:1-453` 零改动）、`crates/midway-runtime/tests/runtime_adapter_ext.rs:1-179`、`docs/development/architecture.md:64` 与 `tests/INDEX.md:46`；工作区版本仍保持 `0.1.39`（后已于 `2026-12-17 03:06:00 UTC` 完成 `FIX-04` C.2 bump 并刷新 `docs/development/architecture.md:32`，工作区版本改为 `0.1.40`）。

| 类别 | 当前事实 | 证据 |
|---|---|---|
| Workspace / crates | 成员为 `midway-core`、`midway-cli`、`midway-daemon`、`midway-ipc`、`midway-runtime`。workspace 版本 `0.1.40`。 | `Cargo.toml:3-5`、`Cargo.toml:6` |
| 控制面 core 模型 | 状态 `schema_version` 为 1 | `crates/midway-core/src/state/mod.rs:7` |
| 控制面 core 模型 | 状态字段只有 `profiles` | `crates/midway-core/src/state/mod.rs:11-15` |
| 控制面 core 模型 | 状态拒绝未知字段 | `crates/midway-core/src/state/mod.rs:25` |
| 控制面 core 模型 | 配置 `schema_version` 为 1 | `crates/midway-core/src/config/mod.rs:10` |
| 控制面 core 模型 | 配置拒绝未知字段 | `crates/midway-core/src/config/mod.rs:31` |
| Daemon / IPC | 请求种类只有 `Hello`、`Status`、`SubscribeEvents` | `crates/midway-ipc/src/codec.rs:21-37` |
| Daemon / IPC | 帧上限 1 MiB，JSON 深度上限 32 | `crates/midway-ipc/src/codec.rs:9-13` |
| Daemon / IPC | 协议版本闭区间 `[1, 1]` | `crates/midway-daemon/src/server.rs:20-23`、`docs/development/ipc-protocol.md:146` |
| 运行时适配器 | 架构写明 `MW-01` 不创建宿主容器或虚拟机 | `docs/development/architecture.md:76` |
| 运行时适配器 | `midway-core` 模块列表没有运行时契约模块 | `crates/midway-core/src/lib.rs:3-11` |
| 镜像与内容存储 | workspace 成员名单没有 OCI crate | `Cargo.toml:3` |
| Compose 引擎 | 本文不解释或执行 Compose 文件 | `COMPOSE_COMPATIBILITY.md:3` |
| Compose 引擎 | 宿主执行标为 `unsupported` | `COMPOSE_COMPATIBILITY.md:41-43` |
| 本地状态库 | `MidwayState` 不记录容器、虚拟机、网络或进程。 | `crates/midway-core/src/state/mod.rs:11-15` |
| CLI 命令 | 已有 `version` 与 `daemon`（`serve`、`status`、`events`）。 | `docs/development/architecture.md:36` |
| JSON 输出与事件流 | 事件帧为 `Subscribed`、`Event`、`Lagged`。环容量 256 | `crates/midway-daemon/src/events.rs:16`、`crates/midway-daemon/src/events.rs:21-34` |
| JSON 输出与事件流 | `publish` 接收 `RedactedString`。帧字段 `detail` 保存 `to_string()` 的结果 `[REDACTED]` | `crates/midway-daemon/src/events.rs:93-99`、`crates/midway-core/src/redaction/mod.rs:35-38` |
| 错误码 | 类别含 `Core`、`Config`、`Cli`、`Ipc`、`Runtime`、`Bounds`、`Ledger`。`MW-RT-001` 至 `MW-RT-012` 退出码是 30，`MW-BND-001` 至 `MW-BND-003` 退出码是 40，`MW-LED-001` 至 `MW-LED-002` 退出码是 50，`retryable` 都是 false。`category_label` 对 `Runtime` 返回 `Runtime`，对 `Bounds` 返回 `Bounds`，对 `Ledger` 返回 `Ledger`。 | `crates/midway-core/src/error/catalog.rs:6-14`、`crates/midway-core/src/error/catalog.rs:60-76`、`crates/midway-core/src/envelope/mod.rs:81-91`、`docs/error-codes.md:40-56` |
| 桌面 GUI | 无 GUI crate。兼容矩阵把图形界面标为 `unsupported`。 | `COMPOSE_COMPATIBILITY.md:41-43` |
| 打包与 CI | `ci.yml` 作业为 `fmt-clippy`、`test`、`idle-budget`、`idle-summary`。`release.yml` 作业为 `release`、`verify-release`。 | `.github/workflows/ci.yml:12`、`.github/workflows/ci.yml:28`、`.github/workflows/ci.yml:62`、`.github/workflows/ci.yml:150`、`.github/workflows/release.yml:9`、`.github/workflows/release.yml:80` |
| 文档 | 架构、IPC、错误码、兼容矩阵和测试索引已随 `MW-01` 建立。 | `docs/development/architecture.md`、`tests/INDEX.md:1-6` |
| 测试 | 隔离变量含 `MIDWAY_DISABLE_HOST_RUNTIME=1` | `.env.test.example:19-20` |
| 测试 | 全量测试 98/98 属于 `MW-01` 终版，不是本计划的运行时覆盖 | `docs/development/plan/plan-status.md:5` |
| 外部参照 | `rk8s-dev/rk8s@c862eea340b63aef22435614793cc668aa77b926` 的 `project/rk8s-runtime-api`。`ContainerRuntime` 有 name/status/create/start/stop/delete/exec/inspect/list。缺挂载、端口、网络、日志流、统计、PTY、健康检查。核对日期 `2026-12-10`。 | [plan-long.md](plan-long.md) 上游表 |

### 当前缺口

| ID | 缺口 | 影响 | 证据 | 计划动作 |
|---|---|---|---|---|
| GAP-01 | 无运行时 crate、能力位和不支持错误 | 后端无法声明自己不会做的操作 | `Cargo.toml:3-5` | RT-12、RT-01 |
| GAP-02 | 无容器生命周期与取消语义 | 失败请求可能被当成已创建 | `docs/development/architecture.md:59-66` | RT-02 |
| GAP-03 | 无有界 exec | 输出可以无界增长 | `plan-long.md` MW-03 缺口 | RT-03 |
| GAP-04 | 无 PTY 会话尺寸与关闭 | 交互会话没有释放语义 | 同上 | RT-04 |
| GAP-05 | 无允许根之内的挂载判定 | 路径可以逃出允许根 | 同上 | RT-05 |
| GAP-06 | 无宿主端口冲突模型 | 端口冲突无法用稳定错误表达 | 同上 | RT-06 |
| GAP-07 | 无项目内网络名保留 | 同名网络无法拒绝 | 同上 | RT-07 |
| GAP-08 | 无有界容器日志 | 慢消费者可以撑大内存 | 同上 | RT-08 |
| GAP-09 | 无单条资源采样 | 统计可能变成无界序列 | 同上 | RT-09 |
| GAP-10 | 无健康状态，且没有「不启动探针」的证明 | 调用方会以为状态查询执行了命令 | 同上 | RT-10 |
| GAP-11 | 事件环的 `name` 仍是开放字符串，尚无四个生命周期名称 | GUI 后续无法订阅运行时名称 | `crates/midway-daemon/src/events.rs:16`、`crates/midway-daemon/src/events.rs:27` | RT-11 |
| GAP-12 | 无归档条目、体积、压缩比上限 | 后续镜像层没有拒绝点 | `plan-long.md` SB-01 | BD-01 |
| GAP-13 | 无归档路径与链接目标限制 | 解包路径可以逃出目标目录 | 同上 | BD-02 |
| GAP-14 | 无文档字节与深度上限 | 后续 YAML 没有拒绝点 | 同上 | BD-03 |
| GAP-15 | 无独立资源账本 | 不能记录容器、虚拟机、网络、进程、端口的归属 | `crates/midway-core/src/state/mod.rs:11-15` | LG-01 |
| GAP-16 | 无纯对账函数 | 后端会出现各自的清理规则 | `plan-long.md` SB-03 | LG-02 |
| GAP-17 | 无 GUI 栈对照，也未记录事件帧的身份限制 | 选型会在测量之前被写死 | `plan-long.md` UI-01 | GS-01 |
| GAP-18 | 路线图尚未改到本计划的交付状态 | 下游会重复认领 | `plan-status.md` 第六节 | HO-01 |

## 与其它计划的关系

| 计划/文档 | 关系 | 本计划处理 |
|---|---|---|
| [plan-long.md](plan-long.md) | `MW-03` 与 `SB-01` 由本计划排期。`SB-02`、`SB-03` 只做基线切片。`UI-01` 只做对照，不完成选型。 | 登记时把 `MW-03`、`SB-01` 改为已排期。`HO-01` 再按完成判据改状态。 |
| [plan-status.md](plan-status.md) | 单一执行状况视图 | 本文件建立时登记为未启动。每卡同变更更新。 |
| [plan-20261210-foundation-bootstrap.md](plan-20261210-foundation-bootstrap.md) | 前置。认领 `DEP-FB-04` 与 `DEFER-FB-02`。 | 不重做控制面。`DEFER-FB-02` 在 `HO-01` 关闭。 |
| `docs/error-codes.md`、`docs/development/ipc-protocol.md`、`docs/development/architecture.md` | 契约事实源 | 引入错误码或事件名称的卡同卡更新。 |
| `rk8s-dev/rk8s@c862eea340b63aef22435614793cc668aa77b926:project/rk8s-runtime-api` | 行为清单，不引入 Cargo 依赖 | `DEP-RC-02`、`ADR-RC-01` |

## 评审结论与修订记录

| 维度 | 结论 | 修订动作 |
|---|---|---|
| 合理性 | 平台后端和 Compose 执行都要先有同一套拒绝语义 | 本计划只做契约、预算和账本 |
| 可行性 | 假后端与纯函数不需要宿主虚拟化 | 真实后端留在 `DEFER-RC-02` |
| 任务卡粒度 | 每卡一个行为轴，公开类型变更用 `M`，无 `L`/`XL` | 写集相交的卡排成一条链 |
| 依赖与顺序 | 链无环。任务边只指向直接前驱。外部前提写成 `DEP-*` | 实施顺序与各卡 `Dependencies` 使用同一条任务边 |
| 完整性 | 每个新错误码有目录行、标签和测试 | 不另开补文档卡 |
| 安全性 | 缺能力、取消、路径逃逸、超限都不留下资源或文件 | 常数见 `ADR-RC-03`、`ADR-RC-06` |
| 功能正确性 | 成功、取消、不支持分属各卡的验收 | 事件名称封闭 |
| 接口兼容 | 不增加 IPC 请求种类，不改 `STATE_SCHEMA_VERSION` | 新错误类别是加法 |
| 跨平台一致性 | 契约测试三端同一 target。符号链接按操作系统分别编译 | 索引写明平台集 |
| 数据流与控制流 | 取消发生在提交之前。对账不写文件 | `ADR-RC-07` |
| 性能与容量 | 日志、归档、文档都有字节上限 | `ADR-RC-06` |
| 可靠性与容错 | 账本用新文件，旧二进制忽略它 | 不迁移 `state.json` |
| 可维护性 | 错误码仍只在 `midway-core` 目录 | 运行时 crate 只依赖 core |

### 修订历史

| 时间 | 触发 | 变更内容 | 原卡 → 新卡 | 受影响的引用 |
|---|---|---|---|---|
| `2026-12-14 15:50:37 UTC` | 初版成稿 | 18 张卡。`MW-03` 契约、`SB-01` 预算、账本基线、`UI-01` 对照 | — | 实施顺序、依赖登记、审计表、里程碑、`plan-status.md`、`plan-long.md` |
| `2026-12-14 16:10:15 UTC` | 登记前按目录重计落点 | 原 crate 卡有 6 个落点，超过 M 的 4。拆出 `RT-01` 只登记 `Runtime` 类别。crate 卡改为 `RT-02`。`RT-12` 不再改 `lifecycle/`。其后编号与版本顺延。19 张卡，实现卡 17 张，版本 `0.1.20` 至 `0.1.36`。该重编号违反 G-09，不作为最终编号 | 原 `RT-01` → `RT-01` + `RT-02`；原 `RT-02..RT-11` → `RT-03..RT-12` | 实施顺序、版本表、审计表、追溯表、里程碑 |
| `2026-12-15 03:36:48 UTC` | R1 双审 FAIL 后按 G-09 纠正 | 撤销 16:10:15 的重编号。G-09 不可豁免，原编号留在主轴。crate 卡收回 `RT-01`。15:50:37 的 `RT-02` 至 `RT-11` 收回原编号。错误类别卡追加为 `RT-12`，写明自 `RT-01` 拆出。`RT-01` 写明拆出 `RT-12`。任务卡 `UI-01` 改名为 `GS-01`，路线图能力 `UI-01` 不改。会发版卡的 Rollback mode 改为 `immutable-release`。入口卡改为 `RT-12`。R1 的 P1 与 P2 由本修订关闭。审查结果保持 FAIL，不记 PASS。Hermes 曾建议在错误编号上补拆出句而不再改号。台账当时引用的是尚未 PASS 的工作区编号。本行按 G-09 收回原编号，同一次修订改完 `plan-status.md` 与 `plan-long.md`。 | 纠正前类别 `RT-01` → `RT-12`；纠正前 crate `RT-02` → `RT-01`；纠正前 `RT-03`..`RT-12` → `RT-02`..`RT-11`；任务 `UI-01` → `GS-01` | 实施顺序、依赖登记、版本表、审计表、追溯表、测试矩阵、里程碑、风险表、`plan-status.md`、`plan-long.md` |
| `2026-12-15 03:50:38 UTC` | 事实锚点与依赖摘要 | 事实表、`ADR-RC-05`、`GS-01` 证据改为 `publish` 接收 `RedactedString`，帧字段 `detail` 保存 `to_string()` 的结果。依赖摘要改为任务边只指向直接前驱，外部前提写成 `DEP-*`。评审记录表去掉分隔行后的空行。 | — | 事实表、`ADR-RC-05`、`GS-01`、评审结论 |
| `2026-12-15 04:06:46 UTC` | R2 双审 FAIL | 完成判据改为反映 `HO-01` 的九条断言。`plan-long.md` 索引把 `0.1.20` 至 `0.1.36` 记在 17 张实现卡上，含 `RT-12`。`plan-status.md` 文首快照改为本次写入时间。R2 的 P2 由本修订关闭。审查结果保持 FAIL，不记 PASS。 | — | 完成判据、评审记录、`plan-status.md`、`plan-long.md` |
| `2026-12-15 04:20:50 UTC` | R3 一审 FAIL | `plan-status.md` 执行摘要里的登记时间写成 `2026-12-14 16:10:15 UTC`。文首快照改为本次写入时间。R3 的 OpenCode `PASS` 针对上一版字节，不覆盖本行之后的文本。Hermes 的 P2 由本修订关闭。入口卡仍不可开工。 | — | `plan-status.md`、评审记录 |
| `2026-12-15 04:33:47 UTC` | R4 双审 FAIL | 删去评审表里 R3 OpenCode 的 `PASS` 行。该结论只属于 `2026-12-15 04:06:46 UTC` 的字节，表内 Result 不再出现 `PASS`。R4 的 P2 由本修订关闭。入口卡仍不可开工。 | — | 评审记录 |
| `2026-12-15 06:44:38 UTC` | 仓库外 R5 双审 PASS 后开工 `RT-12` | 登记 `Runtime`、退出码 30 与 `MW-RT-001`，并让 `category_label` 返回 `Runtime`。既有 `error_catalog` 的域名单与精确码表同卡放行 `RT`。`RT-12` 改为 `in-progress` / `locally-accepted`。计划级 `PASS` 仍只在仓库外 R5 报告，摘要 `354872ea118d5a7d5b6e2d560526f9aa1f683ab0ba59aca0084abb281427409d`。本表不追加计划级 `PASS` 行。不 bump，不提交。 | — | `RT-12`、事实表、`plan-status.md`、`plan-long.md` |
| `2026-12-15 06:57:15 UTC` | `RT-12` 卡级 ER-05 通过后做 C 组版本 bump | 仓库外 OpenCode 与 Hermes 对计划摘要 `7ea0996aef3b78c4f4dc692e849064065fdcde09aeef7aaae2ae4c972826511c` 与十个文件哈希各给出 `VERDICT: PASS`，P0、P1、P2 都是 0。评审记录追加这两行，并写明不覆盖本行，也不覆盖 `0.1.20`。权威版本改为 `0.1.20`。`architecture.md` 的工作区版本句与 `README.md` 的当前版本例句同步。`README.md` 不在被审写集内，本次只同步用户可见的版本例句，不新增落点。`RT-12` 保持 `in-progress` / `locally-accepted`。不记 `done`，不关闭 `DEFER-FB-02`，不把 `DEP-RC-01` 记为接收完成，不改 `MW-03` 与 `SB-01` 的已排期。C 组 ④ 至 ⑨ 与 D 组留到实测之后写入。 | — | `RT-12`、事实表、评审记录、`Cargo.toml`、`README.md`、`architecture.md`、`plan-status.md`、`plan-long.md` |
| `2026-12-15 07:01:13 UTC` | 写入 `RT-12` 的 C 组 ④ 至 ⑥ | `cargo +nightly fmt --all --check` 与 `cargo clippy --all-targets --all-features -- -D warnings` 在 `2026-12-15 06:57:55 UTC` exit 0。`source .env.test && cargo nextest run --all --no-fail-fast --retries 2` 在 `2026-12-15 06:59:32 UTC` 为 99/99 PASS，run `f61c7f88-8a42-4a78-8533-be7beb2b71cd`。`cargo build --release` 在 `2026-12-15 06:59:54 UTC` exit 0。隔离安装的 `midway --version` 为 `midway 0.1.20`，`version --json` 的 `data.version` 为 `"0.1.20"`，时间 `2026-12-15 06:59:55 UTC`。本提交执行 C 组 ⑦。⑧⑨ 与 D 组尚未写入。`RT-12` 保持 `in-progress` / `locally-accepted`。 | — | `RT-12`、`plan-status.md`、`plan-long.md` |
| `2026-12-15 07:10:29 UTC` | `RT-01` 本地验收 | 建立 `midway-runtime`。未声明能力返回 `MW-RT-001`，资源数保持 0。不重复登记 `Runtime`。版本仍是 `0.1.20`。`runtime_caps` 3/3 PASS，run `a8fbe0d3-3d59-4a6d-8a04-92d014761a4e`。`v0.1.20` 的推送与 Release 已完成，D 组结论尚未写入，所以 `RT-12` 不改为 `done`。不关闭 `DEFER-FB-02`，不把 `DEP-RC-01` 记为接收完成，不改 `MW-03` 与 `SB-01` 的已排期。`README.md` 同步 crate 名单，不计入落点。 | — | `RT-01`、事实表、`README.md`、`plan-status.md`、`plan-long.md` |
| `2026-12-15 07:19:40 UTC` | `RT-01` 第一次卡级 ER-05 双审 FAIL | 仓库外 OpenCode 与 Hermes 均为 `VERDICT: FAIL`，P0 与 P1 为 0，各有 1 条未接受的 P2。三处执行台账把其余 18 张卡写成 `pending`，同时又把 `RT-01` 写成 `in-progress`。改为 `RT-12` 与 `RT-01` 均为 `in-progress` / `locally-accepted`，其余 17 张卡为 `pending`。不记 PASS。不 bump。不把 `RT-12` 改为 `done`。D 组结论仍未写入。 | — | `plan-status.md`、`plan-long.md`、评审记录 |
| `2026-12-15 07:26:23 UTC` | `RT-01` 卡级 ER-05 r2 通过后做 C 组版本 bump，并写入 `RT-12` 的 D 组 | 仓库外 OpenCode 与 Hermes 对计划摘要 `24406863d2dde03583f86e4bec344c9cc4d9d696268a5728014d59ebcc593298` 与十四个文件哈希各给出 `VERDICT: PASS`，P0、P1、P2 都是 0。评审记录追加这两行，并写明不覆盖本行，也不覆盖 `0.1.21`。`RT-12` 改为 `done` / `complete`。`ci.yml` `49484339299` 与 `release.yml` `49484783655` 均为 success，`headSha` `85356e2d501486a4785398e51781b048abfc692ae2c8db4410676290af309459`。权威版本改为 `0.1.21`。`architecture.md` 的工作区版本句与 `README.md` 的当前版本例句同步。`RT-01` 保持 `in-progress` / `locally-accepted`。不关闭 `DEFER-FB-02`，不把 `DEP-RC-01` 记为接收完成，不改 `MW-03` 与 `SB-01` 的已排期。C 组 ④ 至 ⑨ 与 `RT-01` 的 D 组留到实测之后写入。 | — | `RT-12`、`RT-01`、事实表、评审记录、`Cargo.toml`、`README.md`、`architecture.md`、`plan-status.md`、`plan-long.md` |
| `2026-12-15 07:30:26 UTC` | 写入 `RT-01` 的 C 组 ④ 至 ⑥ | `cargo +nightly fmt --all --check` 与 `cargo clippy --all-targets --all-features -- -D warnings` 在 `2026-12-15 07:28:55 UTC` exit 0。`source .env.test && cargo nextest run --all --no-fail-fast --retries 2` 在 `2026-12-15 07:30:11 UTC` 为 102/102 PASS，run `1df79699-7a64-4b20-a33b-3b350f38387b`。`cargo build --release` 在 `2026-12-15 07:30:25 UTC` exit 0。隔离安装的 `midway --version` 为 `midway 0.1.21`，`version --json` 的 `data.version` 为 `"0.1.21"`，时间 `2026-12-15 07:30:26 UTC`。本提交执行 C 组 ⑦。⑧⑨ 与 `RT-01` 的 D 组尚未写入。`RT-01` 保持 `in-progress` / `locally-accepted`。 | — | `RT-01`、`plan-status.md`、`plan-long.md` |
| `2026-12-15 07:43:26 UTC` | `RT-02` 本地验收 | 假后端完成 create、start、stop、delete、inspect、list。同名返回 `MW-RT-002`，未知 id 返回 `MW-RT-003`，提交前取消返回 `MW-RT-004`，能力关闭返回 `MW-RT-001`。`runtime_lifecycle` 5/5 PASS，run `79da3dd5-953c-4cc0-9354-3d57030e3525`。版本仍是 `0.1.21`。不 bump。`v0.1.21` 的推送与 Release 已完成，逐作业 D 组尚未写入 `RT-01`，所以 `RT-01` 不改为 `done`。`RT-02` 改为 `in-progress` / `locally-accepted`。其余 16 张卡为 `pending`。不关闭 `DEFER-FB-02`，不把 `DEP-RC-01` 记为接收完成，不改 `MW-03` 与 `SB-01` 的已排期。 | — | `RT-02`、事实表、`plan-status.md`、`plan-long.md` |
| `2026-12-15 07:48:09 UTC` | `RT-02` 卡级 ER-05 通过后做 C 组版本 bump，并写入 `RT-01` 的 D 组 | 仓库外 OpenCode 与 Hermes 对计划摘要 `9a8e8ec6cf331e8c815d5e63d67ec3e995137b1b7552ff22072c31c043c4b78b` 与十四个文件哈希各给出 `VERDICT: PASS`，P0、P1、P2 都是 0。评审记录追加这两行，并写明不覆盖本行，也不覆盖 `0.1.22`。`RT-01` 改为 `done` / `complete`。`ci.yml` `49488758241` 与 `release.yml` `49489302119` 均为 success，`headSha` `6bf69dffdfe98b13679302c624b58751ad2cb1069026a28aeeefc6415863c402`。权威版本改为 `0.1.22`。`architecture.md` 的工作区版本句与 `README.md` 的当前版本例句同步。`README.md` 不在被审写集内，本次只同步用户可见的版本例句，不新增落点。C 组 ① 在 bump 前、版本仍是 `0.1.21` 时 4/4 PASS，run `57ae862b-98da-49a8-97b7-b41959c401c1`，时间 `2026-12-15 07:48:00 UTC`。`RT-02` 保持 `in-progress` / `locally-accepted`。其余 16 张卡为 `pending`。不关闭 `DEFER-FB-02`，不把 `DEP-RC-01` 记为接收完成，不改 `MW-03` 与 `SB-01` 的已排期。C 组 ④ 至 ⑨ 与 `RT-02` 的 D 组留到实测之后写入。 | — | `RT-01`、`RT-02`、事实表、评审记录、`Cargo.toml`、`Cargo.lock`、`README.md`、`architecture.md`、`plan-status.md`、`plan-long.md` |
| `2026-12-15 07:55:11 UTC` | 写入 `RT-02` 的 C 组 ④ 至 ⑥ | `cargo +nightly fmt --all --check` 与 `cargo clippy --all-targets --all-features -- -D warnings` 在 `2026-12-15 07:48:11 UTC` exit 0。`source .env.test && cargo nextest run --all --no-fail-fast --retries 2` 在 `2026-12-15 07:53:09 UTC` 为 107/107 PASS（2 slow），run `ce94a6b3-0bf2-4713-bf7a-884ed32660a9`。`cargo build --release` 在 `2026-12-15 07:55:09 UTC` exit 0。隔离安装的 `midway --version` 为 `midway 0.1.22`，`version --json` 的 `data.version` 为 `"0.1.22"`，时间 `2026-12-15 07:55:11 UTC`。本提交执行 C 组 ⑦。⑧⑨ 与 `RT-02` 的 D 组尚未写入。`RT-02` 保持 `in-progress` / `locally-accepted`。 | — | `RT-02`、`plan-status.md`、`plan-long.md` |
| `2026-12-15 08:11:28 UTC` | `RT-03` 本地验收 | 假 exec 在能力已声明时，调用未取消，输出长度不超过 65536 字节则提交退出码 0。长度大于 65536 返回 `MW-RT-005`，不保留成功记录。提交前取消返回 `MW-RT-004`。能力关闭返回 `MW-RT-001`。检查顺序是能力、取消、长度。`runtime_exec` 4/4 PASS，run `b84e50ef-c257-4322-b66b-0552633a3943`。零命中守卫输出 `OK: zero hits`。版本仍是 `0.1.22`。不 bump。`v0.1.22` Release 已于 `2026-12-15T07:59:39Z` 创建，逐作业 D 组尚未写入，所以 `RT-02` 不改为 `done`。`RT-03` 改为 `in-progress` / `locally-accepted`。其余 15 张卡为 `pending`。exec 能力位写入既有 `RuntimeCaps`，因此写集加入 `contract/mod.rs`，粒度改为 landing=4、prod-files=5。`error_catalog.rs` 只放行 `MW-RT-005`，`plan-long.md` 只同步状态计数，二者都不计入落点。不关闭 `DEFER-FB-02`，不把 `DEP-RC-01` 记为接收完成，不改 `MW-03` 与 `SB-01` 的已排期。不开始 `RT-04`。 | — | `RT-03`、事实表、`plan-status.md`、`plan-long.md` |
| `2026-12-15 11:22:46 UTC` | `RT-03` 卡级 ER-05 通过后做 C 组版本 bump，并写入 `RT-02` 的 D 组 | 仓库外 OpenCode 与 Hermes 对计划摘要 `7938f9015623102deda54e58eeed74c6158ace57a892b10ac24ebde56236d72a` 与十四个文件哈希各给出 `VERDICT: PASS`，P0、P1、P2 都是 0。评审记录追加这两行，并写明不覆盖本行，也不覆盖 `0.1.23`。`RT-02` 改为 `done` / `complete`。`ci.yml` `49492680053` 与 `release.yml` `49493018640` 均为 success，`headSha` `14e40d96a689aee17a8ba65421082b86fae1382928255b02353b957960b8efe4`。权威版本改为 `0.1.23`。`architecture.md` 的工作区版本句与 `README.md` 的当前版本例句同步。`README.md` 不在被审写集内，本次只同步用户可见的版本例句，不新增落点。C 组 ① 在 bump 前、版本仍是 `0.1.22` 时 4/4 PASS，run `25f0518a-444f-4e23-80d1-65fefc6df292`，时间 `2026-12-15 11:21:43 UTC`。`RT-03` 保持 `in-progress` / `locally-accepted`。上一处其余 15 张卡把 `RT-02` 算作 `in-progress`。其余 15 张卡为 `pending`。不关闭 `DEFER-FB-02`，不把 `DEP-RC-01` 记为接收完成，不改 `MW-03` 与 `SB-01` 的已排期。C 组 ④ 至 ⑨ 与 `RT-03` 的 D 组留到实测之后写入。 | — | `RT-02`、`RT-03`、事实表、评审记录、`Cargo.toml`、`Cargo.lock`、`README.md`、`architecture.md`、`plan-status.md`、`plan-long.md` |
| `2026-12-15 11:29:09 UTC` | 写入 `RT-03` 的 C 组 ④ 至 ⑥ | `cargo +nightly fmt --all --check` 在 `2026-12-15 11:26:44 UTC` exit 0。`cargo clippy --all-targets --all-features -- -D warnings` 在 `2026-12-15 11:26:46 UTC` exit 0。`source .env.test && cargo nextest run --all --no-fail-fast --retries 2` 在 `2026-12-15 11:29:07 UTC` 为 111/111 PASS（2 slow），run `a8ea64ff-8b9d-41c8-af3a-3d5484dcae46`。`cargo build --release` 在 `2026-12-15 11:29:08 UTC` exit 0。隔离安装的 `midway --version` 为 `midway 0.1.23`，`version --json` 的 `data.version` 为 `"0.1.23"`，时间 `2026-12-15 11:29:09 UTC`。本提交执行 C 组 ⑦。⑧⑨ 与 `RT-03` 的 D 组尚未写入。`RT-03` 保持 `in-progress` / `locally-accepted`。 | — | `RT-03`、`plan-status.md`、`plan-long.md` |
| `2026-12-15 11:43:38 UTC` | `RT-04` 本地验收 | 假 PTY 在能力已声明时，调用未取消，列和行都在 `1..=512` 则记下会话。80 列 24 行读回原尺寸。调整为 40 列 20 行后读回新尺寸。关闭后会话数为 0。尺寸 0 或 513 返回 `MW-RT-006`，不创建会话。512 列 512 行可以读回。提交前取消返回 `MW-RT-004`。能力关闭返回 `MW-RT-001`。检查顺序是能力、取消、尺寸。`runtime_pty` 5/5 PASS，run `982d130b-5870-4e26-a153-ac77aa14a9d4`。`cargo clippy --all-targets --all-features -- -D warnings` 在 `2026-12-15 11:43:39 UTC` exit 0。零命中守卫输出 `OK: zero hits`。版本仍是 `0.1.23`。不 bump。`v0.1.23` Release 已于 `2026-12-15 11:39:57 UTC` 创建，逐作业 D 组尚未写入，所以 `RT-03` 不改为 `done`。`RT-04` 改为 `in-progress` / `locally-accepted`。上一处其余 15 张卡把 `RT-04` 算作 `pending`。其余 14 张卡为 `pending`。pty 能力位写入既有 `RuntimeCaps`，因此写集加入 `contract/mod.rs`，粒度改为 landing=4、prod-files=5。`error_catalog.rs` 只放行 `MW-RT-006`，`plan-long.md` 只同步状态计数，二者都不计入落点。不关闭 `DEFER-FB-02`，不把 `DEP-RC-01` 记为接收完成，不改 `MW-03` 与 `SB-01` 的已排期。不开始 `RT-05`。 | — | `RT-04`、事实表、`plan-status.md`、`plan-long.md` |
| `2026-12-15 14:41:11 UTC` | 刷新 pty 插入后的证据行号 | `RT-01`、`RT-02`、`RT-03` 里因 pty 能力位与 `pty_session` 插入而移动的 `fake/mod.rs` 与 `contract/mod.rs` 行号改到当前文件。行为句不改。`RT-04` 本地验收单元格去掉多出的一个反引号。版本仍是 `0.1.23`。不 bump。不开始 `RT-05`。 | — | `RT-01`、`RT-02`、`RT-03`、`RT-04`、事实表 |
| `2026-12-15 14:59:27 UTC` | `RT-04` 卡级 ER-05 通过后做 C 组版本 bump，并写入 `RT-03` 的 D 组 | 仓库外 OpenCode 与 Hermes 对计划摘要 `de427f2ebb673c03e66fde9af5231beeb5dd4e1f80637e0cf28dff69546eca81` 与十四个文件哈希各给出 `VERDICT: PASS`，P0、P1、P2 都是 0。评审记录追加这两行，并写明不覆盖本行，也不覆盖 `0.1.24`。`RT-03` 改为 `done` / `complete`。`ci.yml` `49531038920` 与 `release.yml` `49531569092` 均为 success，`headSha` `4c89c1dbea0ede4796049f76d52112c9c49395bd1ca9a90d09007482b9de07a8`。权威版本改为 `0.1.24`。`architecture.md` 的工作区版本句与 `README.md` 的当前版本例句同步。`README.md` 不在被审写集内，本次只同步用户可见的版本例句，不新增落点。C 组 ① 在 bump 前、版本仍是 `0.1.23` 时 4/4 PASS，run `9c2e4eaa-373f-401a-83d0-18157b9b2526`，时间 `2026-12-15 14:53:45 UTC`。`RT-04` 保持 `in-progress` / `locally-accepted`。上一处其余 14 张卡把 `RT-03` 算作 `in-progress`。其余 14 张卡为 `pending`。不关闭 `DEFER-FB-02`，不把 `DEP-RC-01` 记为接收完成，不改 `MW-03` 与 `SB-01` 的已排期。C 组 ④ 至 ⑨ 与 `RT-04` 的 D 组留到实测之后写入。 | — | `RT-03`、`RT-04`、事实表、评审记录、`Cargo.toml`、`Cargo.lock`、`README.md`、`architecture.md`、`plan-status.md`、`plan-long.md` |
| `2026-12-15 15:01:24 UTC` | 写入 `RT-04` 的 C 组 ④ 至 ⑥ | `cargo +nightly fmt --all --check` 在 `2026-12-15 15:00:09 UTC` exit 0。`cargo clippy --all-targets --all-features -- -D warnings` 在 `2026-12-15 15:00:12 UTC` exit 0。`source .env.test && cargo nextest run --all --no-fail-fast --retries 2` 在 `2026-12-15 15:01:23 UTC` 为 116/116 PASS（2 slow），run `25a9dd01-d213-4ea0-8482-98d12ad64b00`。`cargo build --release` 在 `2026-12-15 15:01:23 UTC` exit 0。隔离安装的 `midway --version` 为 `midway 0.1.24`，`version --json` 的 `data.version` 为 `"0.1.24"`，时间 `2026-12-15 15:01:24 UTC`。本提交执行 C 组 ⑦。⑧⑨ 与 `RT-04` 的 D 组尚未写入。`RT-04` 保持 `in-progress` / `locally-accepted`。 | — | `RT-04`、`plan-status.md`、`plan-long.md` |
| `2026-12-16 01:46:28 UTC` | 写入 `RT-04` D 组并完成 `RT-05` 本地验收 | 核对 `v0.1.24`（`publishedAt` `2026-12-15T15:06:28Z`，`headSha` `9cfef7ca8c1a95edd5d9f416bcb28da797406ccd92596dc01777a31f397e5142`）：`ci.yml` `49570922676` 8/8 与 `release.yml` `49571427760` 6/6 均为 success，`RT-04` 改为 `done` / `complete`。`RT-05` 本地验收：假挂载仅接受解析后严格位于允许根之内的绝对路径，提交 1 条记录且 `mount_syscalls` 保持 0；`..` 逃逸、指向允许根之外的符号链接或等于允许根均返回 `MW-RT-007` 且不写入记录也不创建文件；提交前取消返回 `MW-RT-004`；能力关闭返回 `MW-RT-001`；检查顺序为能力、取消、路径判定。`runtime_mount` 5/5 PASS（run `1bea8bc6-c7db-4cef-aae7-b9510108e8d6`），`error_catalog` 6/6 PASS（run `0235a0c9-8a2b-465a-adb8-8cf3dd08deeb`），零命中守卫输出 `OK: zero hits`，`fmt` 与 `clippy` exit 0。`RT-05` 改为 `in-progress` / `locally-accepted`，其余 13 张卡为 `pending`。mount 能力位落在既有 `RuntimeCaps`，写集加入 `contract/mod.rs`，粒度改为 landing=4、prod-files=5；`error_catalog.rs` 放行 `MW-RT-007`，`architecture.md` 退出码表更新至 `MW-RT-007`，`plan-long.md` 只同步状态计数，均不计入落点。刷新 `RT-01` 至 `RT-04` 因 mount 插入移动的 `contract/mod.rs` 与 `fake/mod.rs` 行号，行为句不改。版本仍是 `0.1.24`，不 bump。不关闭 `DEFER-FB-02`，不把 `DEP-RC-01` 记为接收完成，不改 `MW-03` 与 `SB-01` 的已排期，不开始 `RT-06`。 | — | `RT-01`、`RT-02`、`RT-03`、`RT-04`、`RT-05`、事实表、审计表、`plan-status.md`、`plan-long.md` |
| `2026-12-16 01:58:40 UTC` | `RT-05` 卡级 ER-05 通过后执行 C 组 ① 至 ⑥ 与版本 bump | 仓库外 OpenCode 与 Hermes 对计划摘要 `382c627951bbea642ae9d868a6fb8e002bae3284b7d73e068b6e10a85313d730` 与十四个文件哈希各给出 `VERDICT: PASS`，P0、P1、P2 都是 0。评审记录追加这两行，并写明不覆盖本行，也不覆盖 `0.1.25`。C 组 ① 在 bump 前、版本仍是 `0.1.24` 时 `version_surface_sync` 4/4 PASS（`2026-12-16 01:56:36 UTC`，run `303b0a29-c265-451a-85f1-4b72c3835e38`）。权威版本改为 `0.1.25`，`architecture.md` 工作区版本句与 `README.md` 版本例句同步，`cargo build` 刷新 `Cargo.lock`。`cargo +nightly fmt --all --check`（`01:57:01 UTC`）与 `cargo clippy --all-targets --all-features -- -D warnings`（`01:57:02 UTC`）均 exit 0；全量 `nextest` 121/121 PASS（2 slow，run `de81e348-9f77-49a6-9a0b-595dad14adf2`，`01:58:17 UTC`）；`cargo build --release` exit 0（`01:58:17 UTC`）；隔离安装冒烟 `midway --version` 为 `midway 0.1.25`、`version --json` 为 `"0.1.25"`（`01:58:19 UTC`）。本提交执行 C 组 ⑦，⑧⑨ 与 `RT-05` 的 D 组留待推送后补记。`RT-05` 保持 `in-progress` / `locally-accepted`，其余 13 张卡为 `pending`，不开始 `RT-06`。 | — | `RT-05`、事实表、评审记录、`Cargo.toml`、`Cargo.lock`、`README.md`、`architecture.md`、`plan-status.md`、`plan-long.md` |
| `2026-12-16 02:11:40 UTC` | 写入 `RT-05` D 组并完成 `RT-06` 本地验收 | 核对 `v0.1.25`（`publishedAt` `2026-12-16T02:04:29Z`，`LOCAL_SHA` = `REMOTE_SHA` = `9ea556dfab2de2ad5d34950d14447fb72d3b4d1da2372108e5520e8c2ed8462f`，C 组 ⑧ 清单 132 条两端 SHA-256 同为 `13e2fc55ace15664dc4ca065bc4b28e46899eb137687442d526ce54a06ccbb8e`）：`ci.yml` `49697807984` 8/8 与 `release.yml` `49698257896` 6/6 均为 success，`RT-05` 改为 `done` / `complete`。`RT-06` 本地验收：假端口绑定在同一项目首次绑非零端口提交 1 条记录，同项目同端口第二次绑定返回 `MW-RT-008` 且绑定数保持 1，不同项目同端口成功；端口 0 返回 `MW-RT-009` 且绑定数为 0；能力关闭返回 `MW-RT-001`；提交前取消返回 `MW-RT-004`；检查顺序为能力、取消、端口 0、同项目冲突，不打开套接字且不修改 `resources` 或 `probes_started`。`runtime_port` 4/4 PASS（run `905abf6e-091f-411c-9430-3982275583bc`），`error_catalog` 6/6 PASS（run `9858952a-65a2-4182-9633-40a5df8c9f87`），零命中守卫输出 `OK: zero hits`，`fmt` 与 `clippy` exit 0。`RT-06` 改为 `in-progress` / `locally-accepted`，`RT-12` 至 `RT-05` 共 6 张卡为 `done` / `complete`，其余 12 张卡为 `pending`。port 能力位落在既有 `RuntimeCaps`，写集加入 `contract/mod.rs`，粒度改为 landing=4、prod-files=5；`error_catalog.rs` 放行 `MW-RT-008` 与 `MW-RT-009`，`architecture.md` 退出码表更新至 `MW-RT-009`，`plan-long.md` 只同步状态计数，均不计入落点。刷新 `RT-01` 至 `RT-05` 因 port 插入移动的 `contract/mod.rs` 与 `fake/mod.rs` 行号，行为句不改。工作区版本仍是 `0.1.25`，不 bump，不关闭 `DEFER-FB-02`，不把 `DEP-RC-01` 记为接收完成，不改 `MW-03` 与 `SB-01` 的已排期，不开始 `RT-07`。 | — | `RT-01`、`RT-02`、`RT-03`、`RT-04`、`RT-05`、`RT-06`、事实表、审计表、`plan-status.md`、`plan-long.md` |
| `2026-12-16 02:25:06 UTC` | `RT-06` 卡级 ER-05 通过后执行 C 组 ① 至 ⑥ 与版本 bump | 仓库外 OpenCode 与 Hermes 对计划摘要 `62c496ffdd0caa35b9ede3ae40b9b49c9b9f915447ab05d8f02cd73d7f720205` 与十三个文件哈希各给出 `VERDICT: PASS`，P0、P1、P2 都是 0。评审记录追加这两行，并写明不覆盖本行，也不覆盖 `0.1.26`。C 组 ① 在 bump 前、版本仍是 `0.1.25` 时 `version_surface_sync` 4/4 PASS（`2026-12-16 02:23:20 UTC`，run `3f3c0ad8-5831-49de-9f67-349c6152d869`）。权威版本改为 `0.1.26`，`architecture.md` 工作区版本句与 `README.md` 版本例句同步，`cargo build`（`02:23:38 UTC`）刷新 `Cargo.lock`。`cargo +nightly fmt --all --check`（`02:23:38 UTC`）与 `cargo clippy --all-targets --all-features -- -D warnings`（`02:23:40 UTC`）均 exit 0；全量 `nextest` 125/125 PASS（2 slow，run `de755495-1644-48e9-87fb-796f983bc466`，`02:24:51 UTC`）；`cargo build --release` exit 0（`02:24:51 UTC`）；隔离安装冒烟 `midway --version` 为 `midway 0.1.26`、`version --json` 为 `"0.1.26"`（`02:24:52 UTC`）。本提交执行 C 组 ⑦，⑧⑨ 与 `RT-06` 的 D 组留待推送后补记。`RT-06` 保持 `in-progress` / `locally-accepted`，其余 12 张卡为 `pending`，不开始 `RT-07`。 | — | `RT-06`、事实表、评审记录、`Cargo.toml`、`Cargo.lock`、`README.md`、`architecture.md`、`plan-status.md`、`plan-long.md` |
| `2026-12-16 02:32:09 UTC` | 写入 `RT-06` D 组并完成 `RT-07` 本地验收 | 核对 `v0.1.26`（`publishedAt` `2026-12-16T02:28:20Z`，`LOCAL_SHA` = `REMOTE_SHA` = `cd9b5f6be7cde41964254f185285cec04864f630c89bea5f1749316673c888ad`，C 组 ⑧ 清单 135 条两端 SHA-256 同为 `1b1bce10decce15b2f3a9b4688f345ee915c9d96f45d6ef8be4fb2356b957e83`）：`ci.yml` `49701678587` 8/8 与 `release.yml` `49701805375` 6/6 均为 success，`RT-06` 改为 `done` / `complete`。`RT-07` 本地验收：假网络名保留在同一项目首次保留非空网络名提交 1 条记录，同项目同名第二次保留返回 `MW-RT-010` 且记录数保持 1，不同项目同名成功；空名或纯空白名返回 `MW-RT-010` 且记录数为 0；能力关闭返回 `MW-RT-001`；提交前取消返回 `MW-RT-004`；检查顺序为能力、取消、空名称、同项目冲突，不创建网桥且不修改 `resources` 或 `probes_started`。`runtime_network` 4/4 PASS（run `dc34594f-7c15-4e25-bb10-ddbce0e1322b`），`error_catalog` 6/6 PASS（run `075c7483-a8f7-4c17-b927-7489af789805`），零命中守卫输出 `OK: zero hits`，`fmt` 与 `clippy` exit 0。`RT-07` 改为 `in-progress` / `locally-accepted`，`RT-12` 至 `RT-06` 共 7 张卡为 `done` / `complete`，其余 11 张卡为 `pending`。network 能力位落在既有 `RuntimeCaps`，写集加入 `contract/mod.rs`，粒度改为 landing=4、prod-files=5；`error_catalog.rs` 放行 `MW-RT-010`，`architecture.md` 退出码表更新至 `MW-RT-010`，`plan-long.md` 只同步状态计数，均不计入落点。刷新 `RT-01` 至 `RT-06` 因 network 插入移动的 `contract/mod.rs` 与 `fake/mod.rs` 行号，行为句不改。工作区版本仍是 `0.1.26`，不 bump，不关闭 `DEFER-FB-02`，不把 `DEP-RC-01` 记为接收完成，不改 `MW-03` 与 `SB-01` 的已排期，不开始 `RT-08`。 | — | `RT-01`、`RT-02`、`RT-03`、`RT-04`、`RT-05`、`RT-06`、`RT-07`、事实表、审计表、`plan-status.md`、`plan-long.md` |
| `2026-12-16 02:46:34 UTC` | `RT-07` 卡级 ER-05 通过后执行 C 组 ① 至 ⑥ 与版本 bump | 仓库外 OpenCode 与 Hermes 对计划摘要 `932b21a07a2fb7b8b1b05feab66eeaadfef4530743e39539107685bd0aa2c6c5` 与十三个文件哈希各给出 `VERDICT: PASS`，P0、P1、P2 都是 0。评审记录追加这两行，并写明不覆盖本行，也不覆盖 `0.1.27`。C 组 ① 在 bump 前、版本仍是 `0.1.26` 时 `version_surface_sync` 4/4 PASS（`2026-12-16 02:44:32 UTC`，run `e1f38a04-a91f-4898-82c6-66ce39962b15`）。权威版本改为 `0.1.27`，`architecture.md` 工作区版本句与 `README.md` 版本例句同步，`cargo build`（`02:44:58 UTC`）刷新 `Cargo.lock`。`cargo +nightly fmt --all --check`（`02:44:58 UTC`）与 `cargo clippy --all-targets --all-features -- -D warnings`（`02:45:02 UTC`）均 exit 0；全量 `nextest` 129/129 PASS（2 slow，run `24b22446-41d0-4c56-8148-a977a1182719`，`02:46:20 UTC`）；`cargo build --release` exit 0（`02:46:20 UTC`）；隔离安装冒烟 `midway --version` 为 `midway 0.1.27`、`version --json` 为 `"0.1.27"`（`02:46:23 UTC`）。本提交执行 C 组 ⑦，⑧⑨ 与 `RT-07` 的 D 组留待推送后补记。`RT-07` 保持 `in-progress` / `locally-accepted`，其余 11 张卡为 `pending`，不开始 `RT-08`。 | — | `RT-07`、事实表、评审记录、`Cargo.toml`、`Cargo.lock`、`README.md`、`architecture.md`、`plan-status.md`、`plan-long.md` |
| `2026-12-16 02:55:57 UTC` | 写入 `RT-07` D 组并完成 `RT-08` 本地验收 | 核对 `v0.1.27`（`publishedAt` `2026-12-16T02:49:36Z`，`LOCAL_SHA` = `REMOTE_SHA` = `84128290c09ccb92add48bc12bd15ab2ed4a9b15a35cfd57fd07da4c67d43800`，C 组 ⑧ 清单 138 条两端 SHA-256 同为 `f2db62629c0cd26791cf4b2c90f902fe3a492b19072addeed38d5273683349fd`）：`ci.yml` `49704564824` 8/8 与 `release.yml` `49704816543` 6/6 均为 success，`RT-07` 改为 `done` / `complete`。`RT-08` 本地验收：有界容器日志环上限 256 条、单条上限 16384 字节，写 257 条 1 字节日志后保留不超过 256 条且订阅端读到滞后，单条超 16384 返回 `MW-RT-011`、能力关闭返回 `MW-RT-001`、提交前取消返回 `MW-RT-004` 且保留数不变，检查顺序为能力、取消、长度，与 daemon 事件环完全独立且不修改 `resources` 或 `probes_started`。`runtime_logs` 4/4 PASS（`02:54:06 UTC`，run `b668798e-0007-4b2e-b0f3-f5668d519d41`），`error_catalog` 6/6 PASS（run `e6f6b908-4e62-461b-a689-18d5b21fc4b4`），零命中守卫输出 `OK: zero hits`，源码无禁止构造检查输出 `OK: zero forbidden constructs in core/runtime src`，`fmt` 与 `clippy` exit 0。`RT-08` 改为 `in-progress` / `locally-accepted`，`RT-12` 至 `RT-07` 共 8 张卡为 `done` / `complete`，其余 10 张卡为 `pending`。logs 能力位落在既有 `RuntimeCaps`，写集加入 `contract/mod.rs`，粒度改为 landing=4、prod-files=5；`error_catalog.rs` 放行 `MW-RT-011`，`architecture.md` 退出码表更新至 `MW-RT-011`，`plan-long.md` 只同步状态计数，均不计入落点。刷新 `RT-01` 至 `RT-07` 因 logs 插入移动的 `contract/mod.rs` 与 `fake/mod.rs` 行号，行为句不改。工作区版本仍是 `0.1.27`，不 bump，不关闭 `DEFER-FB-02`，不把 `DEP-RC-01` 记为接收完成，不改 `MW-03` 与 `SB-01` 的已排期，不开始 `RT-09`。 | — | `RT-01`、`RT-02`、`RT-03`、`RT-04`、`RT-05`、`RT-06`、`RT-07`、`RT-08`、事实表、审计表、`plan-status.md`、`plan-long.md` |
| `2026-12-16 03:15:25 UTC` | `RT-08` 第一次卡级 ER-05 修订关闭 OpenCode P2 与基线/原样字符串 | OpenCode r1 第 10 节列出 3 条未接受 P2（指出 `plan-status.md:5/29` 与 `plan-long.md:330` 段首旧句未加历史标定，尽管报告首行误写 `VERDICT: PASS`，正文裁定 `FAIL`）按 `FAIL` 处理；Hermes r1 为 `VERDICT: PASS`（0/0/0）。二者均只覆盖修订前摘要 `b17710efeee2eb94ba3607bd8410fcf1af2084543e259ae5e754f30ba140638f` 等 14 个文件哈希，不覆盖本修订。将 `plan-status.md` 第 5/29 行与 `plan-long.md:330` 段首旧句更新为当前 `8/1/10` 与 `0.1.27` 并标明历史口径，将 `OK: zero constructs` 还原为实测原样字符串 `OK: zero forbidden constructs in core/runtime src`，并在 `事实基线` 补写 `尚无 MW-RT-012`。版本仍是 `0.1.27`，不 bump，等待 `RT-08` ER-05 r2 双审，不开始 `RT-09`。 | — | 事实表、`RT-08`、评审记录、`plan-status.md`、`plan-long.md` |
| `2026-12-16 03:30:28 UTC` | `RT-08` 卡级 ER-05 r2 通过后执行 C 组 ① 至 ⑥ 与版本 bump | 仓库外 OpenCode 与 Hermes 对计划摘要 `461ba368bf0a11c3ad2b2528b7dc8445aebf00bfb04e2f3ce285875e0498d6c6` 与十四个文件哈希各给出 `VERDICT: PASS`，P0、P1、P2 都是 0。评审记录追加这两行，并写明不覆盖本行，也不覆盖 `0.1.28`。C 组 ① 在 bump 前、版本仍是 `0.1.27` 时 `version_surface_sync` 4/4 PASS（`2026-12-16 03:28:40 UTC`，run `57c78560-1334-43fb-951b-74068f37b4e3`）。权威版本改为 `0.1.28`，`architecture.md` 工作区版本句与 `README.md` 版本例句同步，`cargo build`（`03:29:00 UTC`）刷新 `Cargo.lock`。`cargo +nightly fmt --all --check`（`03:29:00 UTC`）与 `cargo clippy --all-targets --all-features -- -D warnings`（`03:29:04 UTC`）均 exit 0；全量 `nextest` 133/133 PASS（2 slow，run `ca65ae18-cabc-403d-8ffa-4213ca201703`，`03:30:24 UTC`）；`cargo build --release` exit 0（`03:30:24 UTC`）；隔离安装冒烟 `midway --version` 为 `midway 0.1.28`、`version --json` 为 `"0.1.28"`（`03:30:28 UTC`）。本提交执行 C 组 ⑦，⑧⑨ 与 `RT-08` 的 D 组留待推送后补记。`RT-08` 保持 `in-progress` / `locally-accepted`，`RT-12` 至 `RT-07` 共 8 张卡为 `done` / `complete`，其余 10 张卡为 `pending`，不开始 `RT-09`。 | — | `RT-08`、事实表、评审记录、`Cargo.toml`、`Cargo.lock`、`README.md`、`architecture.md`、`plan-status.md`、`plan-long.md` |
| `2026-12-16 03:46:29 UTC` | 写入 `RT-08` D 组、修复评审表头并完成 `RT-09` 本地验收 | 核对 `v0.1.28`（`publishedAt` `2026-12-16T03:33:50Z`，`LOCAL_SHA` = `REMOTE_SHA` = `9dbfc2696f445083dc295a2c49194a547d7733b4ae659285035803584c985cc8`，C 组 ⑧ 清单 141 条两端 SHA-256 同为 `411e40b295b2e88612dcda76f4f06de71910e29167216b43f2abecfe35434d7f`）：`ci.yml` `49710907096` 8/8 与 `release.yml` `49711037718` 6/6 均为 success，`RT-08` 改为 `done` / `complete`。删去「独立评审记录」第 1925 行在 `0.1.28` C.7 混入的重文并恢复第 1926 行前的 `Round / Reviewer / Scope / Result / P0/P1 / P2 处置 / Evidence` 七列表头行。`RT-09` 本地验收：假资源采样连续两次采样后读取结果仅保留第二次快照、条数为 1，能力关闭返回 `MW-RT-001`、条数为 0，不修改 `resources` 或 `probes_started` 且不读取宿主 cgroup 或 `/proc`，不新增错误码。`runtime_stats` 2/2 PASS（`03:36:17 UTC`，run `36a1f46a-64d7-4cbe-ad00-5b1836c757e6`），零命中守卫输出 `OK: zero hits`，源码无禁止构造检查输出 `OK: zero forbidden constructs in core/runtime src`，`fmt` 与 `clippy` exit 0。`RT-09` 改为 `in-progress` / `locally-accepted`，`RT-12` 至 `RT-08` 共 9 张卡为 `done` / `complete`，其余 9 张卡为 `pending`。stats 能力位落在既有 `RuntimeCaps`，写集加入 `contract/mod.rs`，粒度改为 landing=3、prod-files=4；`plan-long.md` 只同步状态计数，不计入落点。刷新 `RT-01` 至 `RT-08` 因 stats 插入移动的 `contract/mod.rs` 与 `fake/mod.rs` 行号，行为句不改。工作区版本仍是 `0.1.28`，不 bump，不关闭 `DEFER-FB-02`，不把 `DEP-RC-01` 记为接收完成，不改 `MW-03` 与 `SB-01` 的已排期，不开始 `RT-10`。 | — | `RT-01`、`RT-02`、`RT-03`、`RT-04`、`RT-05`、`RT-06`、`RT-07`、`RT-08`、`RT-09`、事实表、审计表、评审记录、`plan-status.md`、`plan-long.md` |
| `2026-12-16 03:59:12 UTC` | `RT-09` 第一次卡级 ER-05 修订关闭 OpenCode P2-01 | OpenCode r1 为 `VERDICT: FAIL`（0 P0 / 0 P1 / 1 P2，指出 `plan-status.md:41` 将 `RT-08` C 组 ①–⑨ 均标为 `2026-12-16 03:30:28 UTC` 完成，而提交 `9dbfc269...` 与 tag/Release 实际时间为 `03:32:33 UTC` 与 `03:33:50 UTC`）；Hermes r1 为 `VERDICT: PASS`（0/0/0）。二者均只覆盖修订前计划 `bd002038affaab04a25394676962f336b2b34c658cef58a5a2e126a04bda5bbc` 等 11 个文件哈希，不覆盖本修订。已将 `plan-status.md:41` 更正为 `03:30:28 UTC` 完成 C 组 ①–⑥、随后于 `03:32:33 UTC` 与 `03:33:50 UTC` 完成 C 组 ⑦–⑨。工作区版本仍是 `0.1.28`，不 bump，等待 `RT-09` ER-05 r2 双审，不开始 `RT-10`。 | — | 评审记录、`plan-status.md`、`plan-long.md` |
| `2026-12-16 04:20:51 UTC` | `RT-09` 卡级 ER-05 r2 通过后执行 C 组 ① 至 ⑥ 与版本 bump | 仓库外 OpenCode 与 Hermes 对计划摘要 `5807ddd2104b8001c469d6de20c45606cd4d9b562de7889d44113d100cfc102e` 与十一个文件哈希各给出 `VERDICT: PASS`，P0、P1、P2 都是 0。评审记录追加这两行，并写明不覆盖本行，也不覆盖 `0.1.29`。C 组 ① 在 bump 前、版本仍是 `0.1.28` 时 `version_surface_sync` 4/4 PASS（`2026-12-16 04:19:08 UTC`，run `bca25ac6-0507-4d2e-b0bc-da88c02fbdd0`）。权威版本改为 `0.1.29`，`architecture.md` 工作区版本句与 `README.md` 版本例句同步，`cargo build`（`04:19:34 UTC`）刷新 `Cargo.lock`。`cargo +nightly fmt --all --check`（`04:19:34 UTC`）与 `cargo clippy --all-targets --all-features -- -D warnings`（`04:19:36 UTC`）均 exit 0；全量 `nextest` 135/135 PASS（2 slow，run `61bdc1dd-e818-4a32-b75d-b51c5a92a542`，`04:20:48 UTC`）；`cargo build --release` exit 0（`04:20:48 UTC`）；隔离安装冒烟 `midway --version` 为 `midway 0.1.29`、`version --json` 为 `"0.1.29"`（`04:20:51 UTC`）。本提交执行 C 组 ⑦，⑧⑨ 与 `RT-09` 的 D 组留待推送后补记。`RT-09` 保持 `in-progress` / `locally-accepted`，`RT-12` 至 `RT-08` 共 9 张卡为 `done` / `complete`，其余 9 张卡为 `pending`，不开始 `RT-10`。 | — | `RT-09`、事实表、评审记录、`Cargo.toml`、`Cargo.lock`、`README.md`、`architecture.md`、`plan-status.md`、`plan-long.md` |
| `2026-12-16 04:31:36 UTC` | 写入 `RT-09` D 组并完成 `RT-10` 本地验收 | 核对 `v0.1.29`（`publishedAt` `2026-12-16T04:23:49Z`，`LOCAL_SHA` = `REMOTE_SHA` = `bf9a2dacbc1fa1f09b2c17e0b2ef78997b23b4366976f5723c3f5b46aae679ce`，C 组 ⑧ 清单 144 条两端 SHA-256 同为 `7607b976f7012f2856ffa3b88885c8c17938b4b01697c2a16fa104701ec9b3a6`）：`ci.yml` `49717778844` 8/8 与 `release.yml` `49717893871` 6/6 均为 success，`RT-09` 改为 `done` / `complete`。`RT-10` 本地验收：假后端注入 `Healthy` 后读取结果为 `Healthy` 且 `probes_started` 为 0、不启动探针进程，能力关闭返回 `MW-RT-001`、提交前取消返回 `MW-RT-004` 且拒绝时状态保持 `None`，不新增错误码。`runtime_health` 3/3 PASS（`04:28:06 UTC`，run `6f5ff454-76a3-4c64-8e95-5f61524acccb`），零命中守卫输出 `OK: zero hits`，源码无禁止构造检查输出 `OK: zero forbidden constructs in core/runtime src`，`fmt` 与 `clippy` exit 0。`RT-10` 改为 `in-progress` / `locally-accepted`，`RT-12` 至 `RT-09` 共 10 张卡为 `done` / `complete`，其余 8 张卡为 `pending`。health 能力位落在既有 `RuntimeCaps`，写集加入 `contract/mod.rs`，粒度改为 landing=3、prod-files=4；`plan-long.md` 只同步状态计数，不计入落点。刷新 `RT-01` 至 `RT-09` 因 health 插入移动的 `contract/mod.rs` 与 `fake/mod.rs` 行号，行为句不改。工作区版本仍是 `0.1.29`，不 bump，不关闭 `DEFER-FB-02`，不把 `DEP-RC-01` 记为接收完成，不改 `MW-03` 与 `SB-01` 的已排期，不开始 `RT-11`。 | — | `RT-01`、`RT-02`、`RT-03`、`RT-04`、`RT-05`、`RT-06`、`RT-07`、`RT-08`、`RT-09`、`RT-10`、事实表、审计表、`plan-status.md`、`plan-long.md` |
| `2026-12-16 04:44:39 UTC` | `RT-10` 卡级 ER-05 通过后执行 C 组 ① 至 ⑥ 与版本 bump | 仓库外 OpenCode 与 Hermes 对计划摘要 `1a4b4539079a28c5a1ecee65beabd471679e85233e861a6c8a26f7894e0d8b12` 与十一个文件哈希各给出 `VERDICT: PASS`，P0、P1、P2 都是 0。评审记录追加这两行，并写明不覆盖本行，也不覆盖 `0.1.30`。C 组 ① 在 bump 前、版本仍是 `0.1.29` 时 `version_surface_sync` 4/4 PASS（`2026-12-16 04:43:04 UTC`，run `86dd942c-3f65-4ef6-9da6-3f1d28e31571`）。权威版本改为 `0.1.30`，`architecture.md` 工作区版本句与 `README.md` 版本例句同步，`cargo build`（`04:43:23 UTC`）刷新 `Cargo.lock`。`cargo +nightly fmt --all --check`（`04:43:23 UTC`）与 `cargo clippy --all-targets --all-features -- -D warnings`（`04:43:25 UTC`）均 exit 0；全量 `nextest` 138/138 PASS（2 slow，run `ac684ac7-a7bc-4fcd-aaf9-9c323df217a4`，`04:44:38 UTC`）；`cargo build --release` exit 0（`04:44:38 UTC`）；隔离安装冒烟 `midway --version` 为 `midway 0.1.30`、`version --json` 为 `"0.1.30"`（`04:44:39 UTC`）。本提交执行 C 组 ⑦，⑧⑨ 与 `RT-10` 的 D 组留待推送后补记。`RT-10` 保持 `in-progress` / `locally-accepted`，`RT-12` 至 `RT-09` 共 10 张卡为 `done` / `complete`，其余 8 张卡为 `pending`，不开始 `RT-11`。 | — | `RT-10`、事实表、评审记录、`Cargo.toml`、`Cargo.lock`、`README.md`、`architecture.md`、`plan-status.md`、`plan-long.md` |
| `2026-12-16 04:51:20 UTC` | 写入 `RT-10` D 组并完成 `RT-11` 本地验收 | 核对 `v0.1.30`（`publishedAt` `2026-12-16T04:47:00Z`，`LOCAL_SHA` = `REMOTE_SHA` = `58cdb5ac123ef6adf82f79e789d7915b0621efa7d88a69845773bcf7aab65471`，C 组 ⑧ 清单 147 条两端 SHA-256 同为 `e28c32beeccb1fae8a54fcfeda793b79c81afb2b673f1c0925a4102f8ab88335`）：`ci.yml` `49720891986` 8/8 与 `release.yml` `49721003556` 6/6 均为 success，`RT-10` 改为 `done` / `complete`。`RT-11` 本地验收：假后端在 `create`、`start`、`stop`、`delete` 成功后经 sink 依次发出 `runtime.container.created`、`runtime.container.started`、`runtime.container.stopped`、`runtime.container.deleted` 经 `EventBroker` 回放且 `detail` 为 `[REDACTED]`，取消的 create 返回 `MW-RT-004` 且不增加 `latest`，封闭词汇表外名称返回 `MW-RT-012` 且不触发 sink，`midway-daemon` 依赖 `midway-runtime`（不改 `contract/mod.rs`、`lifecycle/mod.rs` 与 IPC 帧种类）。`runtime_events` 3/3 PASS（`04:51:15 UTC`，run `bf14129c-902c-471f-b969-7b0302076c98`），`error_catalog` 6/6 PASS（`04:51:16 UTC`，run `e0377f71-2ef3-4bea-804b-7534001e6ff6`），零命中守卫输出 `OK: zero hits`，源码无禁止构造检查输出 `OK: zero forbidden constructs in core/runtime src`，`fmt` 与 `clippy` exit 0。`RT-11` 改为 `in-progress` / `locally-accepted`，`RT-12` 至 `RT-10` 共 11 张卡为 `done` / `complete`，其余 7 张卡为 `pending`。`error_catalog.rs` 放行 `MW-RT-012`，`docs/error-codes.md`、`ipc-protocol.md`、`architecture.md` 与 `tests/INDEX.md` 同步更新，`plan-long.md` 只同步状态计数，均不计入落点。刷新 `RT-01` 至 `RT-10` 因 `events` 插入移动的 `fake/mod.rs` 与 `architecture.md:68` 行号，行为句不改。工作区版本仍是 `0.1.30`，不 bump，不关闭 `DEFER-FB-02`，不把 `DEP-RC-01` 记为接收完成，不改 `MW-03` 与 `SB-01` 的已排期，不开始 `BD-01`。 | — | `RT-01`、`RT-02`、`RT-03`、`RT-04`、`RT-05`、`RT-06`、`RT-07`、`RT-08`、`RT-09`、`RT-10`、`RT-11`、事实表、`plan-status.md`、`plan-long.md` |
| `2026-12-16 05:06:16 UTC` | 完成 `RT-11` ER-05 双审 `PASS` 与 C 组 ①–⑥（`0.1.30 -> 0.1.31`） | `RT-11` 状态推进为 `in-progress` / `verified`；补录 OpenCode 与 Hermes ER-05 双审 `PASS`（16 个目标 SHA-256 与全量复测 run ID）；执行 C 组 ① `version_surface_sync` 4/4 PASS、② 版本 bump 至 `0.1.31`、③–⑥ `fmt` / `clippy` exit 0、全量 `141/141 PASS`（2 slow）与 release smoke（`midway 0.1.31` / `"0.1.31"`），待 C 组 ⑦–⑨ | — | `RT-11`、事实表、审查表、实施汇总、`plan-status.md`、`plan-long.md` |
| `2026-12-16 05:18:00 UTC` | 写入 `RT-11` D 组并完成 `BD-01` 本地验收 | 核对 `v0.1.31`（`publishedAt` `2026-12-16T05:11:50Z`，`LOCAL_SHA` = `REMOTE_SHA` = `7155132ed1f0b6bdc046f21b469fd7b175baa68e7a187cab2724e9c6f607e4d6`，C 组 ⑧ 清单 `entries=150`，两端 SHA-256 同为 `5197af3f3353095d974c722401dae4dd3822dd36ffa9c958270b48ccce3fea51`）：`ci.yml` `49724153106` 8/8 与 `release.yml` `49724382454` 6/6 全为 `success`；关闭 `RT-11` 为 `done` / `complete`。完成 `BD-01` 本地实现与测试（`bounds_budget` 6/6、`error_catalog` 6/6 PASS、`fmt` / `clippy` 与静态守卫通过），按 ER-02 刷新 `architecture.md:72`、`lib.rs:3-10`、`catalog.rs:6-13`、`envelope/mod.rs:81-90`；`BD-01` 记为 `in-progress` / `locally-accepted`，工作区版本保持 `0.1.31`，不 bump，不开始 `BD-02` | — | 事实表、`RT-12`、`RT-11`、`BD-01`、`plan-status.md`、`plan-long.md` |
| `2026-12-16 05:26:30 UTC` | 响应 `BD-01` ER-05 r1 意见：刷新 30 处 `catalog.rs` 错位引用并清零过期现状句 | 补录 OpenCode `FAIL`（0/0/2）与 Hermes `FAIL`（0/1/1）`BD-01 ER-05 r1` 记录；将 `plan:63` 精确为 `catalog.rs:59-71` 并把 `RT-12` 至 `RT-11` `Current evidence` 中 30 处 `catalog.rs:58..69` 按 ER-02 `+1` 刷新为 `59..70`；改写 `plan-status.md:5,29,41,45` 与 `plan-long.md:330` 消除旧 11/1/7 与 `RT-11` 指针冲突，准备 r2 | — | 事实表、`RT-12`–`RT-11`、审查表、`plan-status.md`、`plan-long.md` |
| `2026-12-16 05:34:05 UTC` | 完成 `BD-01` ER-05 r2 双审 `PASS` 与 C 组 ①–⑥（`0.1.31 -> 0.1.32`） | `BD-01` 状态推进为 `in-progress` / `verified`；补录 OpenCode 与 Hermes ER-05 r2 双审 `PASS`（14 个目标 SHA-256 与复跑 run ID）；执行 C 组 ① `version_surface_sync` 4/4 PASS、② 版本 bump 至 `0.1.32`（含 `Cargo.lock` 刷新）、③–⑥ `fmt` / `clippy` exit 0、全量 `147/147 PASS`（2 slow）与 release smoke（`midway 0.1.32` / `"0.1.32"`），待 C 组 ⑦–⑨ | — | `BD-01`、事实表、审查表、实施汇总、`plan-status.md`、`plan-long.md` |
| `2026-12-16 05:42:00 UTC` | 写入 `BD-01` D 组并完成 `BD-02` 本地验收 | 核对 `v0.1.32`（`publishedAt` `2026-12-16T05:37:25Z`，`LOCAL_SHA` = `REMOTE_SHA` = `04670e9a1a60bd6f1eb6364f11e5ae8e5554e96ed273736537f389a5cf3bbc94`，C 组 ⑧ 清单 `entries=154`，两端 SHA-256 同为 `4d8c4d1f66168b0c8172ff7e717a597e2d53845fba23efcc3d5b57356a8876dc`）：`ci.yml` `49727833328` 8/8 与 `release.yml` `49727948302` 6/6 全为 `success`；关闭 `BD-01` 为 `done` / `complete`。完成 `BD-02` 本地实现与测试（`bounds_path` 4/4、`error_catalog` 6/6 PASS、未触及 `lib.rs`/`envelope/mod.rs`、`fmt`/`clippy` 与静态守卫通过），按 ER-02 刷新 `docs/error-codes.md:65` 等行号；`BD-02` 记为 `in-progress` / `locally-accepted`，工作区版本保持 `0.1.32`，不 bump，不开始 `BD-03` | — | 事实表、`BD-01`、`BD-02`、`plan-status.md`、`plan-long.md` |
| `2026-12-16 05:47:32 UTC` | 完成 `BD-02` ER-05 双审 `PASS` 与 C 组 ①–⑥（`0.1.32 -> 0.1.33`） | `BD-02` 状态推进为 `in-progress` / `verified`；补录 OpenCode 与 Hermes ER-05 双审 `PASS`（12 个目标 SHA-256 与复跑 run ID）；执行 C 组 ① `version_surface_sync` 4/4 PASS、② 版本 bump 至 `0.1.33`（含 `Cargo.lock` 刷新）、③–⑥ `fmt` / `clippy` exit 0、全量 `151/151 PASS`（2 slow）与 release smoke（`midway 0.1.33` / `"0.1.33"`），待 C 组 ⑦–⑨ | — | `BD-02`、事实表、审查表、实施汇总、`plan-status.md`、`plan-long.md` |
| `2026-12-16 05:56:00 UTC` | 写入 `BD-02` D 组并完成 `BD-03` 本地验收 | 核对 `v0.1.33`（`publishedAt` `2026-12-16T05:50:43Z`，`LOCAL_SHA` = `REMOTE_SHA` = `86d1068079d86bd9e5b42f7229419723ca1e054ff4f5e380efe795c1aca21ca8`，C 组 ⑧ 清单 `entries=156`，两端 SHA-256 同为 `de8774e3831b6d84df776af901221adb048c43560b4694c650eeebdb2dbbaf60`）：`ci.yml` `49729484477` 8/8 与 `release.yml` `49729743361` 6/6 全为 `success`；关闭 `BD-02` 为 `done` / `complete`。完成 `BD-03` 本地实现与测试（`bounds_document` 8/8、`error_catalog` 6/6 PASS、`document.rs` 无 `serde`、未触及 `lib.rs`/`envelope/mod.rs`、`fmt`/`clippy` 与静态守卫通过），按 ER-02 刷新 `docs/error-codes.md:66` 等行号；`BD-03` 记为 `in-progress` / `locally-accepted`，工作区版本保持 `0.1.33`，不 bump，不开始 `LG-01` | — | 事实表、`BD-01`、`BD-02`、`BD-03`、`plan-status.md`、`plan-long.md` |
| `2026-12-16 06:01:07 UTC` | 完成 `BD-03` ER-05 双审 `PASS` 与 C 组 ①–⑥（`0.1.33 -> 0.1.34`） | `BD-03` 状态推进为 `in-progress` / `verified`；补录 OpenCode 与 Hermes ER-05 双审 `PASS`（12 个目标 SHA-256 与复跑 run ID）；执行 C 组 ① `version_surface_sync` 4/4 PASS、② 版本 bump 至 `0.1.34`（含 `Cargo.lock` 刷新）、③–⑥ `fmt` / `clippy` exit 0、全量 `159/159 PASS`（2 slow）与 release smoke（`midway 0.1.34` / `"0.1.34"`），待 C 组 ⑦–⑨ | — | `BD-03`、事实表、审查表、实施汇总、`plan-status.md`、`plan-long.md` |
| `2026-12-16 06:11:00 UTC` | 写入 `BD-03` D 组并完成 `LG-01` 本地验收 | 核对 `v0.1.34`（`publishedAt` `2026-12-16T06:02:56Z`，`LOCAL_SHA` = `REMOTE_SHA` = `7171bb68c70599ec2a22925efd5be1e3f475d3874b15f5cbb081dc97a4d43594`，C 组 ⑧ 清单 `entries=158`，两端 SHA-256 同为 `e8abfe73cffb603ad0eb6775117ee709043d88a8fd42b2f53032835c6e8b2709`）：`ci.yml` `49731302182` 8/8 与 `release.yml` `49731427486` 6/6 全为 `success`；关闭 `BD-03` 为 `done` / `complete`。完成 `LG-01` 本地实现与测试（`ledger_store` 4/4 PASS、`ledger_store` + `error_catalog` 10/10 PASS、`fmt` / `clippy` 与静态守卫通过，`state/*` / `config/*` / `bounds/*` / `Cargo.toml` / `README.md` 未修改），`error_catalog.rs` 放行 `MW-LED-001`，`plan-long.md` 只同步状态计数，均不计入落点；按 ER-02 刷新 `RT-12` 至 `BD-03` 受 `ErrorCategory::Ledger`、`lib.rs` 导出与 `architecture.md` 账本节移动的行号；`LG-01` 记为 `in-progress` / `locally-accepted`，工作区版本保持 `0.1.34`，不 bump，不开始 `LG-02` | — | 事实表、`RT-12`–`BD-03`、`LG-01`、`plan-status.md`、`plan-long.md` |
| `2026-12-16 06:31:20 UTC` | 完成 `LG-01` ER-05 双审 `PASS` 与 C 组 ①–⑥（`0.1.34 -> 0.1.35`） | `LG-01` 状态推进为 `in-progress` / `verified`；补录 OpenCode 与 Hermes ER-05 双审 `PASS`（13 个目标 SHA-256 与复跑 run ID）；执行 C 组 ① `version_surface_sync` 4/4 PASS、② 版本 bump 至 `0.1.35`（含 `Cargo.lock` 刷新）、③–⑥ `fmt` / `clippy` exit 0、全量 `163/163 PASS`（2 slow）与 release smoke（`midway 0.1.35` / `"0.1.35"`），待 C 组 ⑦–⑨ | — | `LG-01`、事实表、审查表、实施汇总、`Cargo.toml`、`Cargo.lock`、`README.md`、`architecture.md`、`plan-status.md`、`plan-long.md` |
| `2026-12-16 06:39:00 UTC` | 写入 `LG-01` D 组并完成 `LG-02` 本地验收 | 核对 `v0.1.35`（`publishedAt` `2026-12-16T06:34:09Z`，`LOCAL_SHA` = `REMOTE_SHA` = `442b8d21981b0aca11b65b041c84a1888bcccbe7f3edd25db357058d75c27eef`，C 组 ⑧ 清单 `entries=161`，两端 SHA-256 同为 `3c43e1e27fcb975b3ab6b38bee97bab67fe8a6d04b9fe4ae538883541a4f299b`）：`ci.yml` `49735852334` 8/8 与 `release.yml` `49735986253` 6/6 全为 `success`；关闭 `LG-01` 为 `done` / `complete`。完成 `LG-02` 本地实现与测试（`ledger_reconcile` 5/5 PASS、`error_catalog` 6/6 PASS、`fmt` / `clippy` / 静态守卫通过，`lib.rs` / `envelope/mod.rs` / `state/*` / `config/*` / `bounds/*` / `Cargo.toml` / `README.md` 未修改），`error_catalog.rs` 放行 `MW-LED-002`，`plan-long.md` 只同步状态计数，均不计入落点；按 ER-02 刷新 `BD-01` 至 `LG-01` `docs/error-codes.md` 退出码行、`LG-01` `ledger/mod.rs` 行号与 `LG-02` `lib.rs:3-11`；`LG-02` 记为 `in-progress` / `locally-accepted`，工作区版本保持 `0.1.35`，不 bump，不开始 `GS-01` | — | 事实表、`BD-01`–`LG-02`、`plan-status.md`、`plan-long.md` |
| `2026-12-16 06:54:00 UTC` | 登记并修订关闭 `LG-02` ER-05 r1 意见 | OpenCode r1 为 `VERDICT: FAIL`（0/0/1 P2 指出 `plan-status.md:5` 新增行保留历史句禁用连接词）；Hermes r1 为 `VERDICT: FAIL`（0/0/2 P2-01 指出 `BD-01..BD-03` 仍引用 `docs/error-codes.md:67` 而非 Bounds 行 `:68`，P2-02 指出 `plan-status.md:5` 同处禁用连接词）。已将 `BD-01..BD-03` 的 `docs/error-codes.md` 退出码引用补正为 `:68`、还原 `06:11:00 UTC` 历史 `facts` 基线注释为 `:67`、并改写 `plan-status.md:5` 该历史连接词；重跑 diff 禁词检查 `DIFF_PROSE_CLEAN` 通过。工作区版本保持 `0.1.35`，等待 `LG-02` ER-05 r2，不开始 `GS-01` | — | 事实表、`BD-01`–`BD-03`、审查表、实施汇总、`plan-status.md`、`plan-long.md` |
| `2026-12-16 07:09:40 UTC` | 完成 `LG-02` ER-05 r2 双审 `PASS` 与 C 组 ①–⑥（`0.1.35 -> 0.1.36`） | `LG-02` 状态推进为 `in-progress` / `verified`；补录 OpenCode 与 Hermes ER-05 r2 双审 `PASS`（12 个目标 SHA-256 与复跑 run ID）；执行 C 组 ① `version_surface_sync` 4/4 PASS、② 版本 bump 至 `0.1.36`（含 `Cargo.lock` 刷新）、③–⑥ `fmt` / `clippy` exit 0、全量 `168/168 PASS`（2 slow）与 release smoke（`midway 0.1.36` / `"0.1.36"`），待 C 组 ⑦–⑨，不开始 `GS-01` | — | `LG-02`、事实表、审查表、实施汇总、`Cargo.toml`、`Cargo.lock`、`README.md`、`architecture.md`、`plan-status.md`、`plan-long.md` |
| `2026-12-16 07:32:00 UTC` | 写入 `LG-02` C 组 ⑦–⑨ 与 D 组并完成 `GS-01` 本地验收（严格三文件白名单，未修改 `plan-long.md`） | 核对 `v0.1.36`（Commit `fc77f7a7dce03e01d0bdbc64990c692149f8255b108d6e423aed6379be0d4ad6`，`CommitDate` `2026-12-16 07:16:21 UTC`，`publishedAt` `2026-12-16T07:18:42Z`，C 组 ⑧ 清单 `entries=163` 两端 SHA-256 同为 `a402b998deffda0c88573a955031cfbb22cefbc8c8b7d135e924c28d81bbd622`）：`ci.yml` `49742268080` 8/8 与 `release.yml` `49742563662` 6/6 全为 `success`，关闭 `LG-02` 为 `done` / `complete`。新增 `docs/development/ui-01-spike.md`（138 行，含 GPUI/Tauri/Iced 各 5 个三级标题、`本计划不选定框架`、事件游标固定句、无三端测量数值），两项 `GS-01` Python 验收脚本返回 `OK`、`libra status` 严格限 `{docs/development/ui-01-spike.md, docs/development/plan/plan-20261214-runtime-contract.md, docs/development/plan/plan-status.md}`（故意不触及 `plan-long.md`，留待 `HO-01` 同步）；`GS-01` 记为 `in-progress` / `locally-accepted`，`17 done / 1 in-progress (GS-01) / 1 pending (HO-01)`，工作区版本保持 `0.1.36`（`no-release`），待 `GS-01` ER-05 双审，不开始 `HO-01` | — | `LG-02`、`GS-01`、`docs/development/ui-01-spike.md`、`plan-status.md` |
| `2026-12-16 07:45:00 UTC` | 登记并修订关闭 `GS-01` ER-05 r1 意见（OpenCode P2-01） | Hermes r1 首行 `VERDICT: PASS`（`0 P0 / 0 P1 / 0 P2`），OpenCode r1 为 `VERDICT: FAIL`（`0 P0 / 0 P1 / 1 P2`，指出 `GS-01` `Current evidence` 首行仍写 `无 GUI crate，无对照文档` 与新增 `docs/development/ui-01-spike.md` 冲突）；二者只覆盖修订前计划 `941321d1...` 等 4 个文件哈希。已将该行改写为 `无 GUI crate，三端仍把图形界面标为 unsupported`（`COMPOSE_COMPATIBILITY.md:41-43`），工作区版本保持 `0.1.36`（`no-release`），等待 `GS-01` ER-05 r2，不开始 `HO-01` | — | `GS-01`、审查表、实施汇总、`plan-status.md` |
| `2026-12-16 07:54:41 UTC`（记账条 `07:55:00 UTC` 已校正） | 登记 `GS-01` ER-05 r2 双审 `PASS` 报告落盘（Hermes mtime `07:52:41 UTC`、OpenCode mtime `07:53:34 UTC`）并完成 `GS-01` `no-release` 提交推送 | 仓库外 Hermes（mtime `07:52:41 UTC`）与 OpenCode（mtime `07:53:34 UTC`）对计划摘要 `7ed8a3f2eb566e53489713e05d4dd06e630e4dbdb977f2832f235e7b2b80e788` 等 4 个文件哈希各给出首行 `VERDICT: PASS`（`0 P0 / 0 P1 / 0 P2`），两项 `GS-01` Python 验收脚本均输出 `OK`；`GS-01` 推进为 `in-progress` / `verified` 后于 `07:54:41 UTC` 完成提交（`4666e230...`）并触发 `ci.yml` `49748129528`（创建于 `07:55:04 UTC`；原记账条曾将 `07:55:00 UTC` 写为审结待推送时刻并已更正），严格三文件白名单故意未修改 `plan-long.md`，工作区版本保持 `0.1.36`（`no-release`），确认 `ci.yml` 8/8 后再进入 `HO-01` | — | `GS-01`、审查表、实施汇总、`plan-status.md` |
| `2026-12-16 08:06:00 UTC` | 写入 `GS-01` C 组 ⑦–⑧ 与 D 组并启动 `HO-01` 九条断言移交 | 核对 `GS-01`（Commit `4666e2305472d5f62cc41e8e87b96c3059bcbd158c1ef9c479eb88fcb71669ac`，`CommitDate` `2026-12-16 07:54:41 UTC`，C 组 ⑧ 清单 `entries=164` 两端 SHA-256 同为 `87e39bd1ece9e761c268add03ea3280afb7d4ec37f03c5427956079a04d5066e`，`ci.yml` `49748129528` 8/8 `success`），关闭 `GS-01` 为 `done` / `complete`。曾启动 `HO-01` 并运行 `0.1.36` 树全量收口门；`2026-12-16 08:10:30 UTC` 补记全量收口门实测（`fmt` `08:08:46 UTC` 与 `clippy` `08:08:47 UTC` exit 0、`168/168 PASS` `2 slow` `08:09:50 UTC` run `e7db2d5d-3c75-4e38-9b56-117f849e4d6f`）与 `HO-01` Python 脚本 `OK` | — | `GS-01`、`HO-01`、`plan-long.md`、`plan-status.md` |
| `2026-12-16 08:30:31 UTC` | 登记并修订关闭 `HO-01` ER-05 r1 意见（`P2-01`） | OpenCode 与 Hermes r1 均为 `VERDICT: FAIL`（`0 P0 / 0 P1 / 1 P2`），均指出 `plan-long.md:147` 的 `MW-01` 段落仍保留 `二者能力状态仍是已排期`；二者只覆盖修订前计划 `bad87f08...` 与评审记录里的四个文件哈希，不覆盖本修订。已将 `plan-long.md:147` 更新为 `MW-03 已实现` 与 `SB-01 实施中`（保留 `DEFER-RC-03` 解压重启条件），同步清除 `plan-long.md:329` 与 `plan-status.md:100/137/149` 过期 `RT-12` 接收句，并在 `HO-01` 事实表与评审记录补齐 `r1` 依据与过期状态零命中核验；保持 `0.1.36` 与 `HO-01` 内嵌验证脚本原文不变，等待 `HO-01` ER-05 r2 | — | `HO-01`、审查表、实施汇总、`plan-long.md`、`plan-status.md` |
| `2026-12-16 08:55:01 UTC` | `ER-10` 前滚：登记 `HO-01` r2 结果、暂置 `HO-01` `blocked` 并新增 `FIX-01`（`RuntimeAdapter` trait，`v0.1.37`）回应 `P1-01` 与关闭 `P2-01/02/04/05`（部分披露 `P2-03`） | `HO-01` ER-05 r2 中 Hermes 为 `VERDICT: PASS`（`0/0/0`），OpenCode 为 `VERDICT: FAIL`（`0/1/5`：`P1-01` 指出 `crates/midway-runtime` 只有 `FakeRuntime` 固有方法与 `RuntimeEventSink`，缺少 `ADR-RC-01` / `DEP-RC-04` 承诺的同步适配器 trait；另指出 `P2-01` `GS-01` 时间顺序、`P2-02` 严格行列校验与负回归、`P2-03` 四卡旧 nextest 命令口径、`P2-04` `LG-01` 冗余 `envelope/mod.rs` 重叠、`P2-05` `RT-12` 表后摘要明确摘要）。依 `ER-10` 保留已发布的 `v0.1.20..v0.1.36` 与 `GS-01` 提交不变，将 `HO-01` 置为 `blocked / locally-accepted` 并恢复移交前能力/延后状态，在 `GS-01` 与 `HO-01` 间插入实现卡 `FIX-01`（当时暂设 `v0.1.37`，20 张卡）并关闭 `P2-01/02/04/05`（`P2-03` 于下一修订按 `[profile.ci]` 最终核明） | `HO-01` 暂置 `blocked`；当时新增 `FIX-01` | DAG、版本表、审计表、`ADR-RC-01`、`DEP-RC-04`、`RT-11`–`GS-01`、`FIX-01`、`HO-01`、审查表、`plan-long.md`、`plan-status.md` |
| `2026-12-16 09:21:00 UTC` | 登记 `FIX-01` r1 双审 `FAIL`、按 `G-03`/`G-09` 拆出 `FIX-02`（`v0.1.37`）并完成 `FIX-02` 本地验收，核明 `P2-04` | `FIX-01` ER-05 r1 中 OpenCode 为 `FAIL`（`0/1/0 P1-01`：外部后端无法公开构造 `ContainerId` 或读写/推进 `LogCursor`）、Hermes 为 `FAIL`（`0/0/4 P2-01..P2-04`：G-03 独立断言超 8、`landing` 多计 `lib.rs`、`exception` 含未登记文本、`[profile.ci]` 重试口径未核明）；二者只覆盖 `565c7487...` 等 10 文件。依 `G-09` 自 `FIX-01` 拆出 `FIX-02`（`v0.1.37`，`split-from=FIX-01`：`lifecycle/mod.rs` 公开 `ContainerId::from_raw`、`logs/mod.rs` 公开 `LogCursor::{from_position,position,set_position}`、`runtime_primitives` `4/4 PASS` run `de460209-e036-493c-b8de-4984cda4eace`、`fmt`/`clippy` exit 0、`architecture.md:64` 与 `tests/INDEX.md:43` 同步），暂存未提交 `FIX-01` 改动并将 `FIX-01` 顺延 `v0.1.38` 置 `blocked / 空`（各改写 `7/8` 单谓词 AC、准确 `landing`/`exception=N/A`），并将 `RT-11/BD-01..03` 重试说明明确标为 `[profile.ci]` 作用域、历史有效策略未核实，同步 `RT-02` `lifecycle/mod.rs` ER-02 行号，待 `FIX-02` ER-05 双审 | 拆出 `FIX-02`（`GS-01 -> FIX-02 -> FIX-01 -> HO-01`）；`FIX-01` 顺延 `v0.1.38` 暂置 `blocked` | 实施顺序、`DEP-RC-04`、版本表、审计表、`RT-02`、`RT-11..BD-03`、`FIX-02`、`FIX-01`、`HO-01`、测试矩阵、追溯表、M5、风险表、评审表、`完成判据`、`实施汇总`、`plan-status.md`、`plan-long.md` |
| `2026-12-16 09:46:00 UTC` | 登记 `FIX-02` r1 双审并依 `G-03`/`G-09` 拆为 22 卡（`FIX-02` `0.1.37` → `FIX-01` `0.1.38` → `FIX-03` `0.1.39` → `HO-01`），关闭 P2-01..P2-03 | `FIX-02` ER-05 r1 中 Hermes 为 `VERDICT: PASS`（`0/0/0`），OpenCode 为 `VERDICT: FAIL`（`0/0/3`：`P2-01` `plan-status.md:41` 误写 `FIX-01` C.2 bump 前；`P2-02` `FIX-02` 复合 AC 超过 8 条单谓词；`P2-03` `FIX-01` 复合 AC 超过 8 条单谓词）；二者仅覆盖 `fc68e815...` 等 9 文件。将 `lifecycle/mod.rs` 还原回 `HEAD`（`RT-02` 行号恢复 `:48-55` 与 `:85-102`），保留 `logs/mod.rs:170-185`（`FIX-02` `landing=1/1`、`AC=8/8`、`VER=2/8`）并将 `tests/runtime_primitives.rs` 替换为 `tests/runtime_log_cursor.rs`（`3/3 PASS` run `e8a81c54-7257-4c8a-9ef4-5c0cbf3b9c65`、`fmt`/`clippy` exit 0、守卫通过）；同步 `architecture.md:64` 与 `tests/INDEX.md:43`；将 `FIX-01`（`0.1.38`）收敛为 `AC=6/8`（`landing=2/3`），并拆出 `FIX-03`（`0.1.39`，`split-from=FIX-01`，`deps=FIX-01`，`landing=1/1`，`AC=7/8`，`VER=2/8`，暂置 `blocked / 空`，只引用 `HEAD` `lifecycle/mod.rs:31-44` 与 `lib.rs:23`）交付 `ContainerId::from_raw` 与 crate 外部无 `FakeRuntime` 全链路测试；`HO-01` 前置更新为 `GS-01` 与 `FIX-03`；改正 `plan-status.md:41` 为 `FIX-02` C.2 bump 前并同步 22 卡状态计数（`18/1/3/0`） | 自 `FIX-01`/`FIX-02` 拆出 `FIX-03`（`GS-01 -> FIX-02 -> FIX-01 -> FIX-03 -> HO-01`），总卡数 22 张 | 实施顺序、`DEP-RC-04`、版本表、审计表、`RT-02`、`FIX-02`、`FIX-01`、`FIX-03`、`HO-01`、测试矩阵、追溯表、M5、风险表、评审表、`完成判据`、`实施汇总`、`plan-status.md`、`plan-long.md` |
| `2026-12-16 10:05:00 UTC` | 登记 `FIX-02` r2 双审并依 `G-03`/`G-09` 拆出 `FIX-04`（总计 23 卡 `0.1.20..0.1.40`），全面关闭 OpenCode P2-01..03 与 Hermes P2-01..04 | `FIX-02` r2 中 OpenCode 为 `FAIL`（`0/0/3`：HO-01 `Granularity` 旧依赖 `FIX-01`、`FIX-01` 9 项能力往返超 G-03、`FIX-03` 含复合谓词）、Hermes 为 `FAIL`（`0/0/4`：`成功定义`倒置 `GS-01` 顺序、`FIX-01` 与 `FIX-03` 超 G-03、`HO-01` 错引 `plan-long.md` 充当 r2 结果）；`FIX-02` 代码与 `runtime_log_cursor` `3/3 PASS` 已独立通过，二者只覆盖 `c9fa4768...` 等 9 文件。现按 G-03/G-09 修订：① 更正 `### 成功定义` 顺序；② 将 `RuntimeAdapter` 27 方法拆分为 `FIX-01`（`v0.1.38`，核心 13 方法、`AC=8/8`、`landing=2/3`）与 `FIX-04`（`v0.1.39`，扩展 14 方法、7 项能力位每项一判据 `AC=7/8`、`landing=2/2`，只引现有 `fake/mod.rs` 与 `contract/mod.rs`）；③ 将 `FIX-03` 顺延 `v0.1.40`（`deps=FIX-04`，严格不可分单谓词 `AC=8/8`、`landing=1/1`）；④ `HO-01` row 1 改引 `HO-01 ER-05 r2` 评审行号且 `Granularity` 对齐 `deps=GS-01,FIX-03`；⑤ 在 `check_plan_hygiene.py` 新增任务卡与审计表字段一致性校验 | 自 `FIX-01` 拆出 `FIX-04`（`GS-01 -> FIX-02 -> FIX-01 -> FIX-04 -> FIX-03 -> HO-01`），总卡数 23 张 | 成功定义、实施顺序、`DEP-RC-04`、版本表、审计表、`FIX-01`、`FIX-04`、`FIX-03`、`HO-01`、测试矩阵、追溯表、M5、风险表、评审表、`完成判据`、`实施汇总`、`plan-status.md`、`plan-long.md` |
| `2026-12-16 10:25:00 UTC` | 登记 `FIX-02` r3 双审并依 `G-03`/`G-09` 拆出 `FIX-05` 与 `FIX-06`（总计 25 卡 `0.1.20..0.1.42`），全面关闭 OpenCode 与 Hermes 同源 P2-01..P2-03 | `FIX-02` ER-05 r3 中 OpenCode 与 Hermes 均为 `FAIL`（各自 `0/0/3`：`P2-01` `FIX-02` `Out of scope` 仍写 `FIX-03` `v0.1.39`、`P2-02` `FIX-01` 捆绑容器生命周期与查询往返、`P2-03` `FIX-04` 捆绑 `attach`/`resize`/`pty_size`/`close`），`FIX-02` 代码与 `runtime_log_cursor` `3/3 PASS` 已独立通过，二者只覆盖 `a7ccbc67...` 等 9 文件。现按 G-03/G-09 无 waiver 拆分 27 方法（`8+5+7+7=27`）：① 修正 `FIX-02` `Out of scope` 为 `FIX-03`（`v0.1.42`）并更新本地验收说明；② 自 `FIX-01` 拆出 `FIX-05`（`v0.1.39`，`exec` 与 4 项 `*_with_sink` 共 5 方法、`AC=8/8`、`landing=2/2`），将 `FIX-01`（`v0.1.38`）收敛为核心 8 方法（`status`/`query`/`create`/`start`/`stop`/`delete`/`inspect`/`list`、`AC=8/8`、`landing=2/3`）；③ 自 `FIX-04` 拆出 `FIX-06`（`v0.1.41`，`logs`/`stats`/`health` 共 7 方法、`AC=7/8`、`landing=2/2`），将 `FIX-04`（`v0.1.40`）收敛为 `pty`/`mount`/`port`/`network` 共 7 方法（`AC=7/8`、`landing=2/2`）；④ `FIX-03` 保留 8 条已审单谓词 AC 并顺延 `v0.1.42`（`deps=FIX-06`）；⑤ 在 `check_plan_hygiene.py` 新增 AC/VER 复选框计数校验与版本表跨引用版本一致性检查 | 自 `FIX-01` 拆出 `FIX-05`、自 `FIX-04` 拆出 `FIX-06`（`GS-01 -> FIX-02 -> FIX-01 -> FIX-05 -> FIX-04 -> FIX-06 -> FIX-03 -> HO-01`），总卡数 25 张 | 成功定义、实施顺序、`DEP-RC-04`、版本表、审计表、`FIX-02`、`FIX-01`、`FIX-05`、`FIX-04`、`FIX-06`、`FIX-03`、`HO-01`、测试矩阵、追溯表、M5、风险表、评审表、`完成判据`、`实施汇总`、`plan-status.md`、`plan-long.md` |
| `2026-12-16 14:49:00 UTC` | 登记 `FIX-02` ER-05 r4 双审、完成 `EX-01` 追认与 r4 余项闭环 | `FIX-02` ER-05 r4 中 OpenCode 为 `FAIL`（`0/0/2`：`P2-01` `FIX-05` AC #3..#6 缺 `runtime.` 前缀；`P2-02` 25 卡审计表 `RT-02`/`RT-04`/`RT-05` 历史独立 AC 超 8），Hermes 为 `FAIL`（`0/0/3`：`P2-01` `FIX-05` AC #1 比较未暴露 stdout 字节；`P2-02` `FIX-05` AC #3..#6 缺 `runtime.` 前缀；`P2-03` `HO-01` Verification 遗漏 `FIX-05`/`FIX-06`）；二者只覆盖 `4a43460c...` 等 9 文件，`FIX-02` 代码与 `runtime_log_cursor` `3/3 PASS` 已独立通过。由维护者 Eli Ma 依 `G-09`/`ER-12` 追认 `EX-01` 后完成闭环：① 将 `FIX-05` AC #1 改为验证启用 exec 且未取消时调用 `exec(b"abcd", CancelFlag::proceed())` 返回 `ExecOutcome { exit_code: 0 }`，并为 AC #3..#6 补全 `runtime.container.*` 前缀；② 在 `HO-01` Verification 补入 `FIX-05` 与 `FIX-06`；③ 将 `LG-01` `Granularity` `axis` 修正为 `资源账本文件` 并在 `check_plan_hygiene.py` 新增 `axis` 一致性校验；④ 同步 `FIX-02`、`HO-01` 自指行号、`plan-status.md` 与 `plan-long.md`，等待 `FIX-02` ER-05 r5 双审 | 不变（`25` 张卡，`EX-01` 追认已入档） | `EX-01`、审计表、`LG-01`、`FIX-02`、`FIX-05`、`HO-01`、评审表、`实施汇总`、`plan-status.md`、`plan-long.md` |
| `2026-12-16 15:13:08 UTC` | 登记 `FIX-02` ER-05 r5 双审 `PASS`、执行 `0.1.37` C.2 bump 与 C.1–C.6 本地发布门 | `FIX-02` ER-05 r5 中 OpenCode（`602663aa-c344-4613-affd-a515f13deb78`）与 Hermes（`ff0a3b7a-f167-49ce-9532-b4e6c09521c6`）均为 `VERDICT: PASS`（`0/0/0`），只覆盖 `8d459ab3...` 等 9 文件。完成 C.1 `version_surface_sync` 4/4 PASS（run `54d81582-4757-4a3c-83ce-fddf4abec814` on `0.1.36`）、C.2 bump 至 `0.1.37`（`Cargo.toml:6`、`README.md:3/40/43/46`、`architecture.md:32`）、C.3 `Cargo.lock` 刷新、C.4 `fmt`/`clippy` exit 0 与全量 `171/171 PASS`（2 slow，run `89026f60-2489-463a-9b64-f0beb00d91d4`）、C.5 release 构建与 C.6 隔离安装冒烟 `midway 0.1.37` / `"0.1.37"`，待执行 C.7–C.9 与 D 组 | 不变（`FIX-02` 保持 `in-progress / locally-accepted`，未开始 `FIX-01`） | `事实基线`、`FIX-02`、评审表、`实施汇总`、`Cargo.toml`、`Cargo.lock`、`README.md`、`architecture.md`、`plan-status.md`、`plan-long.md` |
| `2026-12-16 17:31:08 UTC` | 登记 `FIX-02` C.7–C.9 与 D 组 14/14 放行，关闭 `FIX-02` 并解除 `FIX-01` 阻塞 | 核对 `FIX-02` 提交 `3ff1331da991f8bfcaecba73b48d78758cff716afbfc10176fad767ec6caba78`（C.7 Signed/DCO 10 文件，C.8 推送两端一致、清单 165 条 SHA-256 `a1ca637a...` 一致，C.9 `v0.1.37` Release `publishedAt` `2026-12-16T15:15:52Z`）、`ci.yml` `49830037879` 8/8 `success` 与 `release.yml` `49830280683` 6/6 `success`（总计 14/14）；将 `FIX-02` 置为 `done / complete` 并解除 `FIX-01` 阻塞为 `in-progress / 空` | `FIX-02` 闭环，`FIX-01` 开工（`19 done / 1 in-progress / 5 blocked`） | `FIX-02`、`FIX-01`、`实施汇总`、`plan-status.md`、`plan-long.md` |
| `2026-12-16 17:36:37 UTC` | 完成 `FIX-01` 本地并行实现与本地验收（`v0.1.38` 待审），按 ER-02 刷新顺移 `lib.rs` 引用 | 同 Rex session 下 Codex（`adapter/mod.rs` + `lib.rs`）、Grok（`fake/mod.rs:455-487`）、Claude（`tests/runtime_adapter.rs`）与 Pi（`architecture.md:64` + `tests/INDEX.md:44`）并行交付核心 8 方法 `RuntimeAdapter` trait 与委托实现（`fake/mod.rs:1-453` 零改动）。`runtime_adapter` `8/8 PASS`（run `df4bc23f-47d0-4064-bdc1-f9a9c07b597a`），`fmt`、`clippy` exit 0，禁止构造与宿主运行时零命中；按 ER-02 将 `FIX-02` `lib.rs:24` 刷新至 `:26`、将 `FIX-03` `lib.rs:23` 刷新至 `:25`；工作区版本仍保持 `0.1.37`，待 `FIX-01` ER-05 双审 | `FIX-01` 转为 `in-progress / locally-accepted` | `事实基线`、`FIX-02`、`FIX-01`、`FIX-03`、`adapter/mod.rs`、`lib.rs`、`fake/mod.rs`、`runtime_adapter.rs`、`architecture.md`、`tests/INDEX.md`、`plan-status.md`、`plan-long.md` |
| `2026-12-16 17:43:00 UTC` | 登记 `FIX-01` ER-05 r2 双审并闭环 r2 P2-01..P2-04 文档一致项 | `FIX-01` ER-05 r2 中 OpenCode 为 `FAIL`（`0/0/4`：nextest run `f7db247c-8e6c-4e31-a321-3e25a9b8247b` 8/8 PASS）、Hermes 为 `FAIL`（`0/0/3`：nextest run `367b1691-9e6c-4af2-b1a6-8d9d232e46e0` 8/8 PASS），双方均确认 `FIX-01` 核心 8 方法代码、8/8 AC、`fake/mod.rs:1-453` 零改动与 `FIX-02` D 组 14/14 全部通过；二者只覆盖 `9608e6c0...` 等 10 文件。本修订关闭全部 r2 P2：① 更新 `FIX-01` Description 移除待 `FIX-02` 解除阻塞旧句；② 更新 `plan-status.md` 执行指针、`DEFER-FB-02`、`DEP-FB-04`/`DEP-RC-01` 与收口表至 `19/1/5/0`；③ 同步 `plan-long.md:82,147,165` 为 `19/25 done`（`FIX-01` 当前、`FIX-05..HO-01` `blocked`）；④ 标明 `FIX-05`/`FIX-04`/`FIX-06` `Current evidence` 仅余各自未纳入 trait 的固有方法；等待 `FIX-01` ER-05 r3 双审 | 不变（`FIX-01` 保持 `in-progress / locally-accepted`，版本仍 `0.1.37`） | `FIX-01`、`FIX-05`、`FIX-04`、`FIX-06`、评审表、`实施汇总`、`plan-status.md`、`plan-long.md` |
| `2026-12-16 17:54:00 UTC` | 登记 `FIX-01` ER-05 r3 双审 `PASS`，执行 `0.1.38` C.2 bump 与 C.1–C.6 本地发布门 | `FIX-01` ER-05 r3 中 OpenCode（`8cec50ac-becc-443e-9023-6b37bac87ed6`）与 Hermes（`10a14d0f-8f04-40a5-95ae-d8762913d531`）均为 `VERDICT: PASS`（`0/0/0`），只覆盖 `43ba1a52...` 等 10 文件。完成 C.1 `version_surface_sync` 4/4 PASS（run `6d026d9b-6bd7-49a7-b405-a74c7fbe1ec9` on `0.1.37`）、C.2 bump 至 `0.1.38`（`Cargo.toml:6`、`README.md:3/40/43/46`、`architecture.md:32`）、C.3 `Cargo.lock` 刷新、C.4 `fmt`/`clippy` exit 0 与全量 `179/179 PASS`（2 slow，run `da3aff2c-a58c-4f62-9774-2d98f9628446`）、C.5 release 构建与 C.6 隔离安装冒烟 `midway 0.1.38` / `"0.1.38"`，待执行 C.7–C.9 与 D 组 | 不变（`FIX-01` 保持 `in-progress / locally-accepted`，未开始 `FIX-05`） | `事实基线`、`FIX-01`、`FIX-02`、`HO-01`、评审表、`实施汇总`、`Cargo.toml`、`Cargo.lock`、`README.md`、`architecture.md`、`plan-status.md`、`plan-long.md` |
| `2026-12-17 02:11:44 UTC` | 写入 `FIX-01` C.7–C.9 与 D 组 14/14 关闭 `FIX-01`，并完成 `FIX-05` 本地并行交付与验收（`v0.1.39` 待审） | 核对 `FIX-01` 提交 `4dc36d33792ff55dbcd59aa0170af2a7743d100c63c54384887b416c571d40c4`（`CommitDate` `2026-12-16T17:55:19Z`，`LOCAL_SHA`=`REMOTE_SHA`，清单 `entries=168` 两端 SHA-256 同为 `d9d642b04bfb1da9cbe2624582a20ab273f8794f7f9ceb9d63eadc0bbf8c0f6a`，`v0.1.38` `publishedAt` `2026-12-16T17:56:30Z`）、`ci.yml` `49865244384` 8/8 `success` 与 `release.yml` `49865425397` 6/6 `success`（14/14），将 `FIX-01` 置为 `done / complete` 并解除 `FIX-05` 阻塞。同 Rex session 下 Codex（`adapter/mod.rs`）、Grok（`fake/mod.rs:488-524`，`:1-453` 零改动）、Claude（`tests/runtime_adapter_exec_events.rs`）与 Pi（`architecture.md:64` + `tests/INDEX.md:45`）并行交付 `FIX-05` 有界执行与生命周期事件下沉 5 项方法（`exec`、`*_with_sink`）；`runtime_adapter_exec_events` `8/8 PASS`（`02:11:15 UTC`，run `1d5ed4c9-6155-402e-aba9-21cedaaac2f7`），`fmt`/`clippy` exit 0、`OK: zero hits`、`OK: zero forbidden constructs in core/runtime src`、`SELF_ANCHORS_AND_GUARDS_OK` 0 错。工作区版本保持 `0.1.38`，不 bump，不开始 `FIX-04`，等待 `FIX-05` ER-05 双审 | `FIX-01` 闭环，`FIX-05` 转为 `in-progress / locally-accepted`（`20 done / 1 in-progress / 4 blocked / 0 pending`） | `事实基线`、`FIX-01`、`FIX-05`、`FIX-04`、`FIX-06`、`adapter/mod.rs`、`fake/mod.rs`、`runtime_adapter_exec_events.rs`、`architecture.md`、`tests/INDEX.md`、`plan-status.md`、`plan-long.md` |
| `2026-12-17 02:33:46 UTC` | 登记 `FIX-05` ER-05 r1 双审 `PASS`，执行 `0.1.39` C.2 bump 与 C.1–C.6 本地发布门 | `FIX-05` ER-05 r1 中 OpenCode（`984e3e06-61ab-4e0f-8718-31f57b62d003`）与 Hermes（`0f5c26b2-fc08-4a74-b546-0ab9a28bc6fc`）均为 `VERDICT: PASS`（`0/0/0`），只覆盖 `ecbde0fd...` 等 9 文件。完成 C.1 `version_surface_sync` 4/4 PASS（run `ae790d7b-ebeb-4876-9fbf-70ff258c8d27` on `0.1.38`）、C.2 bump 至 `0.1.39`（`Cargo.toml:6`、`README.md:3/40/43/46`、`architecture.md:32`）、C.3 `Cargo.lock` 刷新与 dev 构建、C.4 `fmt`/`clippy` exit 0 与全量 `187/187 PASS`（2 slow，run `3f10dd74-afb9-44dc-b021-8199b6381794`）、C.5 release 构建与 C.6 隔离安装冒烟 `midway 0.1.39` / `"0.1.39"`，待执行 C.7–C.9 与 D 组 | 不变（`FIX-05` 保持 `in-progress / locally-accepted`，不开始 `FIX-04`） | `事实基线`、`FIX-05`、`FIX-04`、评审表、`实施汇总`、`Cargo.toml`、`Cargo.lock`、`README.md`、`architecture.md`、`plan-status.md`、`plan-long.md` |
| `2026-12-17 02:47:46 UTC` | 写入 `FIX-05` C.7–C.9 与 D 组 14/14 关闭 `FIX-05`，并完成 `FIX-04` 本地并行交付与验收（`v0.1.40` 待审） | 核对 `FIX-05` 提交 `806f610e708474e7b1952fd154e39dd4cb05fa4bca55fdf9f6cdb7a9425c81de`（`CommitDate` `2026-12-17T02:35:32Z`，`LOCAL_SHA`=`REMOTE_SHA`，清单 `entries=169` 两端 SHA-256 同为 `b56dfcda554b35f974aac8b01b4a06437fb95cb2be7702d337b5dcef5a790417`，`v0.1.39` `publishedAt` `2026-12-17T02:36:49Z`）、`ci.yml` `49960620852` 8/8 `success` 与 `release.yml` `49960752555` 6/6 `success`（14/14），关闭 `FIX-05` 为 `done / complete` 并解除 `FIX-04` 阻塞。同 Rex session 下 Codex（`adapter/mod.rs:1-108`）、Grok（`fake/mod.rs:525-567`，`:1-453` 零改动）、Claude（`tests/runtime_adapter_ext.rs:1-179`）与 Pi（`architecture.md:64` + `tests/INDEX.md:46`）并行交付 `FIX-04` 7 项扩展方法；`runtime_adapter_ext` `7/7 PASS`（`02:47:46 UTC`，run `f089d7ba-c23d-4c03-b58c-1376eb86178a`），`fmt`/`clippy` exit 0、`OK: zero hits`、`OK: zero forbidden constructs in core/runtime src`，按 ER-02 刷新 `FIX-01`/`:16-39` 与 `FIX-05`/`:41-71` 引用。工作区版本保持 `0.1.39`，不 bump，不开始 `FIX-06`，等待 `FIX-04` ER-05 双审 | `FIX-05` 闭环，`FIX-04` 转为 `in-progress / locally-accepted`（`21 done / 1 in-progress / 3 blocked / 0 pending`） | `事实基线`、`FIX-01`、`FIX-05`、`FIX-04`、`FIX-06`、`adapter/mod.rs`、`fake/mod.rs`、`runtime_adapter_ext.rs`、`architecture.md`、`tests/INDEX.md`、`plan-status.md`、`plan-long.md` |
| `2026-12-17 02:58:00 UTC` | 登记 `FIX-04` ER-05 r1 双审并闭环同源 `P2-01..P2-02` | `FIX-04` ER-05 r1 中 OpenCode 为 `FAIL`（`0/0/2`：nextest run `62fa2f07-f42a-4674-93f9-be28f34c90e6` 7/7 PASS）、Hermes 为 `FAIL`（`0/0/2`：nextest run `72cb8f82-da3f-45ea-ad70-8cc87b1c4975` 7/7 PASS），双方均确认 `FIX-04` 7 项代码、7/7 AC、`fake/mod.rs:1-453` 零改动与 `FIX-05` D 组 14/14 全部通过；二者只覆盖 `09432f8f...` 等 9 文件。本修订关闭全部 r1 P2：① 更新 `plan-status.md:41` 末尾 D 组汇总至 `FIX-05`（`v0.1.39`、`49960620852` 8/8、`49960752555` 6/6、`806f610e...`）；② 将 `crates/midway-runtime/src/adapter/mod.rs:85` doc 改为 `Records a path that resolves strictly inside allowed_root without mounting.`；复跑 `runtime_adapter_ext` 7/7、`fmt`/`clippy` 与全部文档/守卫脚本通过，等待 `FIX-04` ER-05 r2 双审 | 不变（`FIX-04` 保持 `in-progress / locally-accepted`，版本仍 `0.1.39`） | `FIX-04`、评审表、`实施汇总`、`adapter/mod.rs`、`plan-status.md`、`plan-long.md` |
| `2026-12-17 03:06:00 UTC` | 登记 `FIX-04` ER-05 r2 双审 `PASS`，执行 `0.1.40` C.2 bump 与 C.1–C.6 本地发布门 | `FIX-04` ER-05 r2 中 OpenCode（`b8771a54-e82c-4b70-8d6c-d221b4959aaa`）与 Hermes（`daae2806-de35-48ae-b63e-18c126eea5a8`）均为 `VERDICT: PASS`（`0/0/0`），只覆盖 `663d1b74...` 等 9 文件。完成 C.1 `version_surface_sync` `4/4 PASS`（run `41631a25-d544-44d2-9eaa-c917df71241f` on `0.1.39`）、C.2 bump 至 `0.1.40`（`Cargo.toml:6`、`README.md:3/40/43/46`、`architecture.md:32`）、C.3 `Cargo.lock` 刷新与 dev 构建、C.4 `fmt`/`clippy` exit 0 与全量 `194/194 PASS`（2 slow，run `19a12ec6-cd38-4569-8fe3-ace8d2b90b3e`）、C.5 release 构建与 C.6 隔离安装冒烟 `midway 0.1.40` / `"0.1.40"`，待执行 C.7–C.9 与 D 组 | 不变（`FIX-04` 保持 `in-progress / locally-accepted`，不开始 `FIX-06`） | `事实基线`、`FIX-04`、评审表、`实施汇总`、`Cargo.toml`、`Cargo.lock`、`README.md`、`architecture.md`、`plan-status.md`、`plan-long.md` |

## 已决议设计决策

实现时若要偏离本节，先改本计划。未写成 Accepted 的选型不得在代码里锁死。

### ADR-RC-01: 运行时类型归 Midway，不依赖 rk8s crate

- **Status:** Accepted
- **Context:** `rk8s-runtime-api` 为 `publish = false`，且缺少挂载、端口、网络、日志、统计、PTY 和健康检查。`MW-01` 没有引入 rk8s 代码。
- **Decision:** 新建 workspace 成员 `crates/midway-runtime`。它只依赖 `midway-core`、`serde`、`thiserror`。对外同步契约通过对象安全的 `RuntimeAdapter` trait（`FakeRuntime` 实现）暴露。公共类型只有请求、状态、能力位和错误，没有宿主句柄、文件描述符或进程句柄。
- **Alternatives considered:** 路径依赖 rk8s。拒绝原因是无法随 Midway 扩展缺口字段，并会把未发布的 crate 引进 workspace。
- **Platform impact:** 三端共用这一个 crate。平台后端以后各自实现 `RuntimeAdapter` trait，不在本计划出现。
- **Consequences:** 上游 trait 的方法名只作清单。名称以本计划各卡为准。
- **Revisit when:** rk8s 发布含上述缺口字段的稳定版本，并有人提出替换。

### ADR-RC-02: 错误码仍只登记在 midway-core

- **Status:** Accepted
- **Context:** `category_label` 全匹配现有四个类别。新增类别而不改该函数会编译失败。
- **Decision:** 新类别与退出码为：`Runtime` / `30`、`Bounds` / `40`、`Ledger` / `50`。全部 `retryable = false`。代码表见下。已有代码不改义。
- **Alternatives considered:** 把运行时错误只放在 `midway-runtime`。拒绝原因是 CLI 与目录会有第二份事实源。
- **Platform impact:** 三端同一目录。本计划没有新的 CLI 子命令，因此不改命令帮助。
- **Consequences:** 引入新类别的卡必须同时改 `catalog.rs` 与 `envelope/mod.rs` 的 `category_label`。
- **Revisit when:** 某类别需要可重试语义。

| 代码 | 卡 | 含义 |
|---|---|---|
| `MW-RT-001` | RT-12 | 能力未声明。资源数不变 |
| `MW-RT-002` | RT-02 | 容器名冲突 |
| `MW-RT-003` | RT-02 | 容器不存在 |
| `MW-RT-004` | RT-02 | 提交前取消。记录数不变 |
| `MW-RT-005` | RT-03 | exec 标准输出超过 65536 字节 |
| `MW-RT-006` | RT-04 | PTY 尺寸非法或会话不存在 |
| `MW-RT-007` | RT-05 | 挂载路径逃出允许根 |
| `MW-RT-008` | RT-06 | 宿主端口冲突 |
| `MW-RT-009` | RT-06 | 宿主端口为 0 |
| `MW-RT-010` | RT-07 | 网络名为空或冲突 |
| `MW-RT-011` | RT-08 | 单条日志超过 16384 字节 |
| `MW-RT-012` | RT-11 | 事件名称不在封闭词汇内 |
| `MW-BND-001` | BD-01 | 归档条目数、体积或压缩比超限 |
| `MW-BND-002` | BD-02 | 归档路径或链接目标逃出目标目录 |
| `MW-BND-003` | BD-03 | 文档字节或深度超限 |
| `MW-LED-001` | LG-01 | 账本 schema 不是 1 |
| `MW-LED-002` | LG-02 | 对账输入的 kind 未知。不产出计划 |

### ADR-RC-03: 缺能力与取消都不提交

- **Status:** Accepted
- **Context:** 完成判据要求拒绝后无资源变更。
- **Decision:** `RuntimeCaps` 是能力位集合。未置位的操作返回 `MW-RT-001`，并且不写该操作的存储。`CancelFlag` 在写入之前检查；已取消时返回 `MW-RT-004`，存储与调用前相同。
- **Alternatives considered:** 用 `Option` 表示不支持。拒绝原因是调用方无法区分「没有这种对象」和「后端不会做」。
- **Platform impact:** 三端相同。
- **Consequences:** 每个会改存储的卡都要有一条不支持用例和一条取消用例，除只读采样卡按该卡验收所列。
- **Revisit when:** 出现需要部分提交的操作。本计划不允许。

### ADR-RC-04: 假后端不做宿主 I/O

- **Status:** Accepted
- **Context:** `MIDWAY_DISABLE_HOST_RUNTIME=1` 是现有测试隔离。
- **Decision:** `FakeRuntime` 只保存内存记录。它不打开套接字，不调用 `mount`，不创建进程。`probes_started` 计数保持 0。
- **Alternatives considered:** 在测试里调用 Docker。拒绝原因是本计划的平台集无法用本机 Docker 代表三端。
- **Platform impact:** 三端跑同一假后端。
- **Consequences:** 真实执行留到平台后端计划。
- **Revisit when:** `MW-04` 引入 live 测试。

### ADR-RC-05: 事件沿用 IPC v1 帧

- **Status:** Accepted
- **Context:** `publish` 接收 `RedactedString`。帧字段 `detail` 保存 `to_string()` 的结果 `[REDACTED]`。给 `Event` 加字段会破坏 `deny_unknown_fields` 的旧解码器。协议版本仍是 `[1, 1]`。
- **Decision:** 成功的 create、start、stop、delete 各发布一个名称：`runtime.container.created`、`runtime.container.started`、`runtime.container.stopped`、`runtime.container.deleted`。`detail` 仍是脱敏后的 `[REDACTED]`。容器 id 不进入帧。取消不发布。其它名称返回 `MW-RT-012`。`IpcRequest` 仍只有 `Hello`、`Status`、`SubscribeEvents`。
- **Alternatives considered:** 把 id 编码进 `name`。拒绝原因是名称不再是封闭词汇。
- **Platform impact:** 三端同一帧。
- **Consequences:** 订阅方能看到「发生了哪类生命周期事件」和游标，不能从帧还原容器 id。`DEFER-RC-01`。
- **Revisit when:** 有计划提升 IPC 版本并给出旧客户端兼容窗口。

### ADR-RC-06: 预算常数

- **Status:** Accepted
- **Context:** `SB-01` 要求在构建模型或写盘之前拒绝超限输入。
- **Decision:** 常数为：文档字节 `1_048_576`；文档深度 `32`；归档条目 `10_000`；单条声明未压缩大小 `67_108_864`（64 MiB）；声明未压缩合计 `268_435_456`（256 MiB）；`declared_uncompressed / compressed` 大于 `100` 时拒绝，`compressed = 0` 直接拒绝。exec 标准输出 `65_536`。PTY 的列和行都在 `1..=512`。日志保留 `256` 条，单条 `16_384` 字节。这些函数在拒绝时不调用写入回调。
- **Alternatives considered:** 先接入解压库再限制。拒绝原因是本计划不拉镜像，解压实现会变成第二个行为轴。
- **Platform impact:** 纯函数，三端相同。
- **Consequences:** `MW-02` 与 `DC-01` 必须调用这些函数才能开始写层或建模型。见 `DEP-RC-03`。
- **Revisit when:** 真实层体积测量要求改上限。改上限须新卡，不在本计划内改常数。

文档深度算法：先比字节长度。扫描时忽略双引号字符串内的括号，字符串支持反斜杠转义。花括号与方括号的嵌套超过 32 即失败。不在引号内时，行首空格数除以 2 的商超过 32 即失败。行首出现制表符即失败。不调用 serde。

### ADR-RC-07: 账本是隔离根内的新文件

- **Status:** Accepted
- **Context:** 给 `MidwayState` 加字段会破坏拒绝未知字段的旧二进制。
- **Decision:** 账本文件名为隔离根下的 `resources.json`，`schema_version` 为 `1`。记录字段为 `id`、`kind`（`container`、`vm`、`network`、`process`、`port`）、`owner`、`phase`（`pending`、`committed`、`released`）。不读写 `state.json` 或 `config.toml`，不改 `STATE_SCHEMA_VERSION`。对账函数只返回 `keep`、`cleanup`、`adopt`，不写文件，不枚举操作系统进程。
- **Alternatives considered:** 把记录放进 `MidwayState` 并升到 schema 2。拒绝原因是旧二进制会拒绝用户现有状态文件。
- **Platform impact:** 路径仍走 `MidwayPaths` 的隔离根。三端文件名相同。
- **Consequences:** 真实进程回收仍要等后端。本计划只固定模型。
- **Revisit when:** 后端需要把 `pending` 记录转成真实资源。

### ADR-RC-08: GUI 对照不选定框架

- **Status:** Accepted
- **Context:** `UI-01` 的长期非目标是提前锁定框架。事件帧目前不能携带容器 id。
- **Decision:** 任务 `GS-01` 只写 `docs/development/ui-01-spike.md`。能力编号仍是 `UI-01`。三个二级标题为 GPUI、Tauri、Iced。每节有五个三级标题：打包模型、空闲资源、终端输入、可访问性、事件游标。事件游标节必须包含这句：「IPC v1 的事件 detail 恒为 [REDACTED]，容器 id 不在事件帧上」。文档必须包含「本计划不选定框架」。不改 `src`、`Cargo.toml`、`Cargo.lock`。
- **Alternatives considered:** 本卡做三个可运行原型。拒绝原因是超过 spike 的 2 人日上限，并且会碰生产依赖。
- **Platform impact:** 文档不声称三端已经测量。
- **Consequences:** GUI 实现仍须另一次 ADR 选定框架。`DEFER-RC-05`、`DEFER-RC-06`。
- **Revisit when:** 那次 ADR 开工。

### ADR-RC-09: 本计划的 D 组矩阵

- **Status:** Accepted
- **Context:** 每张会推送的卡都触发同一套远端作业。把每个作业写进 `Verification` 会把全局门算进 G-03。
- **Decision:** D 组不计入各卡 `VER`。会发版卡在 C 组 ⑧⑨ 之后记录：`ci.yml` 的 `fmt-clippy`、`test`（`ubuntu-latest`、`macos-latest`、`windows-latest`）、`idle-budget`（同上三端）、`idle-summary` 均为 `success`，`event=push`，`headBranch=main`，`headSha` 等于该卡 `REMOTE_SHA`。`release.yml` 的 `release` 与 `verify-release` 及其开工时现场提取的矩阵维均为 `success`，`event=push`，`headBranch` 等于 `v<该卡版本>`，`headSha` 等于同一 `REMOTE_SHA`。版本来自 package 名 `midway`。单独推送的 `no-release` 卡只记录 `ci.yml` 的上述 push 条件，不建 tag。
- **Alternatives considered:** 每卡复制全部 `gh run` 命令到 `Verification`。拒绝原因是那些命令是 ER-04 全局门。
- **Platform impact:** 本地命令只证明 macOS。Linux 与 Windows 只来自上述矩阵。
- **Consequences:** 作业名若在开工前变了，按 ER-02 改本 ADR 再开工。
- **Revisit when:** workflow 增减作业。

## 全局工程约束

以下各项对所有卡生效。

- **GC-01 至 GC-13** 按 [计划模板](plan-template.md) 执行。与本计划有关的具体化如下。
- 测试从仓库根执行 `source .env.test`。`MIDWAY_DISABLE_HOST_RUNTIME` 保持为 `1`。
- 新生产代码不新增裸 `unwrap()`、`expect()` 或 `panic!()`。
- 本计划不修改 `IpcRequest` 的种类，不修改 `STATE_SCHEMA_VERSION`。
- 会发版卡的 C 组按模板 ER-04 的 ① 至 ⑨ 执行。权威版本在根 `Cargo.toml` 的 `workspace.package.version`。`Cargo.lock` 只由 `cargo build` 刷新。`GH_REPO=libra-tools/midway`。发布包名是 `midway`。
- D 组取证按 `ADR-RC-09`。
- 每卡同变更更新本文件该卡的 `Lifecycle / Acceptance` 与 `plan-status.md`。这两份文件属于写集，不计入 G-04 的生产文件数。

## 执行检查必备需求（强制）

`ER-01` 至 `ER-14` 按模板执行，不在此复写命令。本计划没有冷启动例外。`Full-suite trigger` 为 `T-1` 的卡，在已 bump 的树上执行 `source .env.test && cargo nextest run --all --no-fail-fast --retries 2`。该命令不写入各卡 `Verification`。

## 实施顺序

写集在 `crates/midway-runtime/src/lib.rs`、`crates/midway-core/src/error/catalog.rs`、`docs/error-codes.md`、`tests/INDEX.md`、本文件和 `plan-status.md` 上相交，因此整条链串行。语义上后面的契约卡依赖 `RT-12` 登记的类别和 `RT-01` 的 `FakeRuntime`；边仍然指向直接前驱，避免并发。

- `RT-12` → `RT-01`
- `RT-01` → `RT-02`
- `RT-02` → `RT-03`
- `RT-03` → `RT-04`
- `RT-04` → `RT-05`
- `RT-05` → `RT-06`
- `RT-06` → `RT-07`
- `RT-07` → `RT-08`
- `RT-08` → `RT-09`
- `RT-09` → `RT-10`
- `RT-10` → `RT-11`
- `RT-11` → `BD-01`
- `BD-01` → `BD-02`
- `BD-02` → `BD-03`
- `BD-03` → `LG-01`
- `LG-01` → `LG-02`
- `LG-02` → `GS-01`
- `GS-01` → `FIX-02`
- `FIX-02` → `FIX-01`
- `FIX-01` → `FIX-05`
- `FIX-05` → `FIX-04`
- `FIX-04` → `FIX-06`
- `FIX-06` → `FIX-03`
- `FIX-03` → `HO-01`

### 依赖登记表

| ID | direction | 类型 | 对象 | Owner | 产物与可用性判据 | 证据 | 超时与失败策略 |
|---|---|---|---|---|---|---|---|
| DEP-RC-01 | incoming | 跨计划 | `plan-20261210-foundation-bootstrap.md` 的 `DEP-FB-04` | 本计划 | workspace、错误目录、IPC v1、daemon、CLI JSON、`.env.test.example` 已在 `main` | `HEAD=7d7535556b8c9c601300f7f46208b2e082f634ae0c9f1ae34e9b3b5a87842e4c`；`v0.1.19`；收口 CI `49151808435` 8/8 success | 基线提交不在 `main` 时停止，不另找替代契约 |
| DEP-RC-02 | incoming | 上游 rk8s | `rk8s-dev/rk8s@c862eea340b63aef22435614793cc668aa77b926:project/rk8s-runtime-api` | 本计划 | 只读清单。不加入 `Cargo.toml` | `plan-long.md` 上游表，核对日期 `2026-12-10` | 路径无法再读时停止并记录，不改用浮动 `main` |
| DEP-RC-03 | outgoing | 跨计划 | 未来的 `MW-02`、`DC-01` 计划 | 接收方计划（尚未建立） | 必须调用 `BD-01`、`BD-02`、`BD-03` 的函数之后才能写层或建模型 | 本文件 `ADR-RC-06` | 接收方未建立前，本计划不实现拉取或解析 |
| DEP-RC-04 | outgoing | 跨计划 | 未来的 `MW-04`、`MW-05`、`MW-06`、`MW-07` | 接收方计划（尚未建立） | 实现本文件的 `RuntimeAdapter` trait，而不是另起一套错误码 | `ADR-RC-01`、`ADR-RC-02`、`FIX-02`、`FIX-01`、`FIX-05`、`FIX-04`、`FIX-06`、`FIX-03` | 接收方未建立前，本计划不启动宿主运行时 |
| DEP-RC-05 | outgoing | 跨计划 | 未来的 GUI 实现计划 | 接收方计划（尚未建立） | 先有选定框架的 ADR，再改生产 GUI 代码 | `ADR-RC-08` | 本计划的 spike 不解锁 GUI 实现 |

### 发布分组与并发窗口

无 `REL-*`。每张 `implementation` 卡独立发布。下表只记录版本顺序。

| 卡 | 发布版本 |
|---|---|
| RT-12 | `0.1.20` |
| RT-01 | `0.1.21` |
| RT-02 | `0.1.22` |
| RT-03 | `0.1.23` |
| RT-04 | `0.1.24` |
| RT-05 | `0.1.25` |
| RT-06 | `0.1.26` |
| RT-07 | `0.1.27` |
| RT-08 | `0.1.28` |
| RT-09 | `0.1.29` |
| RT-10 | `0.1.30` |
| RT-11 | `0.1.31` |
| BD-01 | `0.1.32` |
| BD-02 | `0.1.33` |
| BD-03 | `0.1.34` |
| LG-01 | `0.1.35` |
| LG-02 | `0.1.36` |
| GS-01 | `no-release` |
| FIX-02 | `0.1.37` |
| FIX-01 | `0.1.38` |
| FIX-05 | `0.1.39` |
| FIX-04 | `0.1.40` |
| FIX-06 | `0.1.41` |
| FIX-03 | `0.1.42` |
| HO-01 | `no-release` |

**并发声明:** 全串行。

**发布者:** 同一时刻只有一个协调者执行 C 组的 bump、构建、安装、提交、推送和 `gh release create`，并跟踪 D 组。

**交付路径:** 直推 `main`（`libra push origin main`）。

**审查者:** OpenCode 与 Hermes。二者都不是该卡的实现者。计划级双审通过之前，`RT-12` 不得改为 `in-progress`。该条件已由仓库外 R5 满足，见文首。本卡的 ER-05 已由仓库外 OpenCode 与 Hermes 各给一次 `VERDICT: PASS`。范围是计划摘要 `7ea0996aef3b78c4f4dc692e849064065fdcde09aeef7aaae2ae4c972826511c` 与评审记录里的十个文件哈希，不覆盖本修订，也不覆盖 `0.1.20`。

**发布窗口顺序:** 版本表从 `0.1.20` 到 `0.1.36`，然后 `GS-01`，然后 `FIX-02`（`0.1.37`），然后 `FIX-01`（`0.1.38`），然后 `FIX-05`（`0.1.39`），然后 `FIX-04`（`0.1.40`），然后 `FIX-06`（`0.1.41`），然后 `FIX-03`（`0.1.42`），然后 `HO-01`。

### Phase 0: 契约与预算

**目标:** 假后端和纯函数覆盖 `MW-03` 与 `SB-01` 的初步完成判据，并写下账本与 GUI 对照。

**进入条件:**

- `DEP-RC-01` 的 `HEAD` 仍是上表那一枚，或 ER-02 已把行号刷新到更新的 `main`
- OpenCode 与 Hermes 对本文件的计划级审查都是 `VERDICT: PASS`

**退出条件:**

- 全部 25 张任务卡均为 `done / complete`
- `0.1.20` 至 `0.1.42` 的 Release 与 `ADR-RC-09` 的 D 组齐全
- 「完成判据」的全量收口门全绿

### Phase 1: 不适用

**目标:** 不适用。真实后端、镜像拉取和 Compose 解析不在本计划。

**进入条件:**

- 不适用

**退出条件:**

- 不适用

## 任务卡

### 字段全局默认与例外

- **Release boundary 默认:** `independent`
- **Task type 默认:** `implementation`
- **Version increment 默认:** `patch`
- **Rollback mode 默认:** `immutable-release`。已发布的 tag 与 GitHub Release 保留。恢复方式是下一补丁。上一 tag 仍可运行。新错误码与类型只做加法。调用方留在上一补丁。旧二进制忽略 `resources.json`。`no-release` 卡偏离为 `revert`。
- **Platform set 默认:** `linux, macos, windows`。本地验收位置是 `[local:macos]`。Linux 与 Windows 由 `ADR-RC-09` 覆盖。
- **Migration and rollback 默认:** `N/A`。不修改 `STATE_SCHEMA_VERSION`，不读写 `state.json` 或 `config.toml`。
- **Security and privacy 默认:** 继承 GC-07、GC-11、GC-13。从仓库根 `source .env.test`。不连接宿主容器引擎。
- **Performance budget 默认:** 继承 GC-10 与 `ADR-RC-06`。

**默认覆盖:**

| 任务 | 偏离的字段 | 取值与理由 |
|---|---|---|
| GS-01 | Release boundary、Version increment、Task type、Rollback mode | `no-release`、`N/A`、`spike`、`revert`。不改生产代码 |
| HO-01 | Release boundary、Version increment、Task type、Rollback mode | `no-release`、`N/A`、`handoff`、`revert` |
| 全部 `implementation` | Full-suite trigger | `T-1`：修改 `midway-runtime` 或错误目录或账本 schema |

**规则 waiver:**

| 例外 ID | 任务（或 `ALL/<作用域>`） | 豁免项 | 理由与补偿措施 | Approver | Review round | 证据 | 有效期 |
|---|---|---|---|---|---|---|---|
| EX-01 | `ALL/历史已交付卡（RT-02、RT-04、RT-05）` | G-03 条目上限（门族型验收） | 三张历史已交付不可变发布卡（`RT-02` `v0.1.22`、`RT-04` `v0.1.24`、`RT-05` `v0.1.25`）在同一恢复轴上以 fake 后端逐操作检验错误码与状态不变式，事后拆卡违反 `ER-10` 不可变发布与历史证据保留；补偿：三卡均在卡内「判据规范（非计数正文）」逐条枚举全部独立谓词与可复制具名 `nextest` 命令，其余历史卡补正独立谓词分子至 `<=8/8`，所有 `FIX-*` 新卡严格保持 `<=8/8` 与 `exception=N/A` | Eli Ma | FIX-02 ER-05 r4 | Eli Ma 于 `2026-12-16` 针对 `FIX-02` ER-05 r4 OpenCode `P2-02` 明确批准追认 `EX-01`；三卡门族清单见各卡「判据规范（非计数正文）」与既有 D 组发布 `v0.1.22` / `v0.1.24` / `v0.1.25` | 本计划内 |

#### 任务卡粒度审计表

| 任务 | type | axis | recovery | complete | self-contained | AC | VER | landing / prod-files | scope | platforms | deps | writeset | release | split-from | exception |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| RT-12 | implementation | Runtime 错误类别 | immutable-release：下一补丁，tag 与 Release 保留 | yes | yes | 4/8 | 1/8 | 2/2 | M | linux,macos,windows | DEP-RC-01 | 序列化于链首 | independent | RT-01 | N/A |
| RT-01 | implementation | 能力查询与不支持错误 | immutable-release：下一补丁，tag 与 Release 保留 | yes | yes | 5/8 | 2/8 | 4/5 | M | linux,macos,windows | RT-12,DEP-RC-01,DEP-RC-02 | 序列化于 RT-12 | independent | N/A | N/A |
| RT-02 | implementation | 容器生命周期与取消 | immutable-release：下一补丁，tag 与 Release 保留 | yes | yes | 13/8@EX-01 | 1/8 | 3/4 | M | linux,macos,windows | RT-01 | 序列化于 RT-01 | independent | N/A | EX-01 |
| RT-03 | implementation | 有界 exec | immutable-release：下一补丁，tag 与 Release 保留 | yes | yes | 8/8 | 1/8 | 4/5 | M | linux,macos,windows | RT-02 | 序列化于 RT-02 | independent | N/A | N/A |
| RT-04 | implementation | PTY 会话 | immutable-release：下一补丁，tag 与 Release 保留 | yes | yes | 12/8@EX-01 | 1/8 | 4/5 | M | linux,macos,windows | RT-03 | 序列化于 RT-03 | independent | N/A | EX-01 |
| RT-05 | implementation | 允许根挂载判定 | immutable-release：下一补丁，tag 与 Release 保留 | yes | yes | 11/8@EX-01 | 1/8 | 4/5 | M | linux,macos,windows | RT-04 | 序列化于 RT-04 | independent | N/A | EX-01 |
| RT-06 | implementation | 宿主端口绑定 | immutable-release：下一补丁，tag 与 Release 保留 | yes | yes | 8/8 | 1/8 | 4/5 | M | linux,macos,windows | RT-05 | 序列化于 RT-05 | independent | N/A | N/A |
| RT-07 | implementation | 项目网络名 | immutable-release：下一补丁，tag 与 Release 保留 | yes | yes | 8/8 | 1/8 | 4/5 | M | linux,macos,windows | RT-06 | 序列化于 RT-06 | independent | N/A | N/A |
| RT-08 | implementation | 有界容器日志 | immutable-release：下一补丁，tag 与 Release 保留 | yes | yes | 8/8 | 1/8 | 4/5 | M | linux,macos,windows | RT-07 | 序列化于 RT-07 | independent | N/A | N/A |
| RT-09 | implementation | 单条资源采样 | immutable-release：下一补丁，tag 与 Release 保留 | yes | yes | 4/8 | 1/8 | 3/4 | M | linux,macos,windows | RT-08 | 序列化于 RT-08 | independent | N/A | N/A |
| RT-10 | implementation | 健康状态而不执行探针 | immutable-release：下一补丁，tag 与 Release 保留 | yes | yes | 6/8 | 1/8 | 3/4 | M | linux,macos,windows | RT-09 | 序列化于 RT-09 | independent | N/A | N/A |
| RT-11 | implementation | 生命周期事件名称 | immutable-release：下一补丁，tag 与 Release 保留 | yes | yes | 8/8 | 1/8 | 4/5 | M | linux,macos,windows | RT-10 | 序列化于 RT-10 | independent | N/A | N/A |
| BD-01 | implementation | 归档体积预算 | immutable-release：下一补丁，tag 与 Release 保留 | yes | yes | 7/8 | 1/8 | 3/5 | M | linux,macos,windows | RT-11 | 序列化于 RT-11 | independent | N/A | N/A |
| BD-02 | implementation | 归档路径限制 | immutable-release：下一补丁，tag 与 Release 保留 | yes | yes | 8/8 | 1/8 | 2/3 | M | linux,macos,windows | BD-01 | 序列化于 BD-01 | independent | N/A | N/A |
| BD-03 | implementation | 文档字节与深度 | immutable-release：下一补丁，tag 与 Release 保留 | yes | yes | 8/8 | 1/8 | 2/3 | M | linux,macos,windows | BD-02 | 序列化于 BD-02 | independent | N/A | N/A |
| LG-01 | implementation | 资源账本文件 | immutable-release：下一补丁，tag 与 Release 保留 | yes | yes | 7/8 | 1/8 | 3/4 | M | linux,macos,windows | BD-03 | 序列化于 BD-03 | independent | N/A | N/A |
| LG-02 | implementation | 纯对账 | immutable-release：下一补丁，tag 与 Release 保留 | yes | yes | 7/8 | 1/8 | 2/3 | M | linux,macos,windows | LG-01 | 序列化于 LG-01 | independent | N/A | N/A |
| GS-01 | spike | GUI 三栈对照 | 删除本卡文档即撤回 | yes | yes | 7/8 | 2/8 | 0/0 | M | agnostic | LG-02 | 序列化于 LG-02 | no-release | N/A | N/A |
| FIX-02 | implementation | 公开日志游标位置读写原语 | immutable-release：下一补丁，tag 与 Release 保留 | yes | yes | 8/8 | 2/8 | 1/1 | M | linux,macos,windows | GS-01 | 序列化于 GS-01 | independent | FIX-01 | N/A |
| FIX-01 | implementation | 同步运行时适配器核心 trait 与生命周期委托 | immutable-release：下一补丁，tag 与 Release 保留 | yes | yes | 8/8 | 2/8 | 2/3 | M | linux,macos,windows | FIX-02 | 序列化于 FIX-02 | independent | N/A | N/A |
| FIX-05 | implementation | 同步运行时适配器有界执行与事件下沉 | immutable-release：下一补丁，tag 与 Release 保留 | yes | yes | 8/8 | 2/8 | 2/2 | M | linux,macos,windows | FIX-01 | 序列化于 FIX-01 | independent | FIX-01 | N/A |
| FIX-04 | implementation | 同步运行时适配器扩展能力（PTY/挂载/端口/网络） | immutable-release：下一补丁，tag 与 Release 保留 | yes | yes | 7/8 | 2/8 | 2/2 | M | linux,macos,windows | FIX-05 | 序列化于 FIX-05 | independent | FIX-01 | N/A |
| FIX-06 | implementation | 同步运行时适配器可观测能力（日志/采样/健康） | immutable-release：下一补丁，tag 与 Release 保留 | yes | yes | 7/8 | 2/8 | 2/2 | M | linux,macos,windows | FIX-04 | 序列化于 FIX-04 | independent | FIX-04 | N/A |
| FIX-03 | implementation | 公开容器标识与外部适配器验证 | immutable-release：下一补丁，tag 与 Release 保留 | yes | yes | 8/8 | 2/8 | 1/1 | M | linux,macos,windows | FIX-06 | 序列化于 FIX-06 | independent | FIX-01 | N/A |
| HO-01 | handoff | 路线图状态移交 | revert 本卡文档 | yes | yes | 9/20 | 1/20 | 0/0 | S | agnostic | GS-01,FIX-03 | 序列化于 FIX-03 | no-release | N/A | N/A |

#### Verification 判定口径

零命中守卫使用模板中的三段 `rg` 退出码写法。本卡新增测试在命令末尾标 `(new)`。D 组不写入下列复选框。

### Task RT-12: Runtime 错误类别

**Task type:** implementation

**Lifecycle / Acceptance:** done / complete

**Description:** 在 `midway-core` 登记类别 `Runtime`、退出码 30 和代码 `MW-RT-001`。`category_label` 对这个类别返回 `Runtime`。本卡不创建运行时 crate。本卡自 `RT-01` 拆出。

**Out of scope:**

- `midway-runtime` crate 与假后端：由 RT-01 承接
- 其余 `MW-RT-*` 代码：由 RT-02 至 RT-11 各自登记

**Platform set:** linux, macos, windows。本地为 `[local:macos]`。

**Current evidence:**

| 事实 | 证据 |
|---|---|
| `ErrorCategory` 含 `Runtime` | `crates/midway-core/src/error/catalog.rs:6-14` |
| `MW-RT-001` 退出码 30，`retryable` 为 false | `crates/midway-core/src/error/catalog.rs:60` |
| `category_label` 对 `Runtime` 返回 `Runtime` | `crates/midway-core/src/envelope/mod.rs:81-91` |
| 本地验收 | `2026-12-15 06:42:31 UTC`，`[local:macos]`。`source .env.test && cargo nextest run -p midway-core --test runtime_category`：1/1 PASS（run `a4914ec8-59c2-4c69-9d6a-0f3119a543a0`）。同次 `error_catalog` 6/6 PASS。`cargo clippy --all-targets --all-features -- -D warnings` exit 0。版本仍是 `0.1.19` |
| 卡级 ER-05 | `2026-12-15 06:57:15 UTC` 登记。OpenCode 与 Hermes 的仓库外报告首行都是 `VERDICT: PASS`，P0、P1、P2 都是 0。被审计划摘要 `7ea0996aef3b78c4f4dc692e849064065fdcde09aeef7aaae2ae4c972826511c`。该结论不覆盖本行，也不覆盖 `0.1.20` |
| 版本 bump | `2026-12-15 06:57:15 UTC` 将根 `Cargo.toml` 的 `workspace.package.version` 改为 `0.1.20`。C 组 ④ 至 ⑥ 见下列行。C 组 ⑦ 已提交。`v0.1.20` 已推送并创建 Release，远端 `85356e2d501486a4785398e51781b048abfc692ae2c8db4410676290af309459`。D 组见下列两行 |
| C 组 ④ fmt | `2026-12-15 06:57:55 UTC`，`[local:macos]`。`cargo +nightly fmt --all --check` exit 0 |
| C 组 ④ clippy | `2026-12-15 06:57:55 UTC`，`[local:macos]`。`cargo clippy --all-targets --all-features -- -D warnings` exit 0 |
| C 组 ④ 全量 | `2026-12-15 06:59:32 UTC`，`[local:macos]`。`source .env.test && cargo nextest run --all --no-fail-fast --retries 2`：99/99 PASS（2 slow），run `f61c7f88-8a42-4a78-8533-be7beb2b71cd` |
| C 组 ⑤ | `2026-12-15 06:59:54 UTC`，`[local:macos]`。`cargo build --release` exit 0 |
| C 组 ⑥ | `2026-12-15 06:59:55 UTC`，`[local:macos]`。隔离临时前缀 `cargo install --path crates/midway-cli --locked`。`midway --version` 打印 `midway 0.1.20`。`midway version --json` 的 `data.version` 为 `"0.1.20"` |
| D 组 `ci.yml` | `2026-12-15 07:26:23 UTC` 核对。run `49484339299`，`event=push`，`headBranch=main`，`headSha=85356e2d501486a4785398e51781b048abfc692ae2c8db4410676290af309459`，conclusion `success`。`fmt-clippy` `152335266057`；`test (ubuntu-latest)` `152335266491`；`test (macos-latest)` `152335266610`；`test (windows-latest)` `152335266567`；`idle-budget (ubuntu-latest)` `152335266404`；`idle-budget (macos-latest)` `152335266488`；`idle-budget (windows-latest)` `152335266514`；`idle-summary` `152337099708`。均为 success |
| D 组 `release.yml` | 同一核对。run `49484783655`，`event=push`，`headBranch=v0.1.20`，同一 `headSha`，conclusion `success`。`release (ubuntu-latest, x86_64-unknown-linux-gnu, tar.gz)` `152336722793`；`release (macos-latest, aarch64-apple-darwin, tar.gz)` `152336723137`；`release (windows-latest, x86_64-pc-windows-msvc, zip)` `152336723287`；`verify-release (ubuntu-latest, x86_64-unknown-linux-gnu, tar.gz)` `152338946117`；`verify-release (macos-latest, aarch64-apple-darwin, tar.gz)` `152338946085`；`verify-release (windows-latest, x86_64-pc-windows-msvc, zip)` `152338946119`。均为 success |

**Acceptance criteria:**

- [x] `ERROR_CATALOG` 中 `MW-RT-001` 的类别是 `Runtime`
- [x] 该代码的退出码是 30
- [x] 该代码的 `retryable` 是 false
- [x] `category_label(Runtime)` 返回 `Runtime`

**Verification:**

- [x] `[local:macos] source .env.test && cargo nextest run -p midway-core --test runtime_category` (new)。`2026-12-15 06:42:31 UTC`，1/1 PASS，run `a4914ec8-59c2-4c69-9d6a-0f3119a543a0`

**Full-suite trigger:** `T-1: 新增错误类别与稳定错误码`

**Dependencies:** `DEP-RC-01`。无内部前驱。计划级双审 PASS 是开工条件，不是任务边。

**Implementation write set:** `crates/midway-core/src/error/catalog.rs`、`crates/midway-core/src/envelope/mod.rs`、`crates/midway-core/tests/runtime_category.rs`、`crates/midway-core/tests/error_catalog.rs`（既有 `unique` 与 `exact` 锁定域名单和码表，同卡放行 `RT` 与 `MW-RT-001`）、`docs/error-codes.md`、`docs/development/architecture.md`、`tests/INDEX.md`、本文件、`docs/development/plan/plan-status.md`、`docs/development/plan/plan-long.md`、`README.md`（只同步当前版本例句，不计入落点）、根 `Cargo.toml`（C 组权威版本；`Cargo.lock` 只由 `cargo build` 刷新）

**Release write set:** Inherited

**Files likely touched:** 同上

**Docs and compatibility impact:** `docs/error-codes.md` 增加类别 `Runtime`、退出码 30 和 `MW-RT-001`，`retryable` 为否。`docs/development/architecture.md` 的退出码表增加一行：退出码 30、类别 `Runtime`、代码 `MW-RT-001`。`tests/INDEX.md` 增加 `runtime_category`，平台集 `linux, macos, windows`，gate 为 `.env.test`。无新 CLI 命令。`COMPOSE_COMPATIBILITY.md` 不改。 `architecture.md` 的工作区版本句与 `README.md` 的当前版本例句改为 `0.1.20`。

**Rollback mode:** immutable-release。已发布的 tag 与 GitHub Release 保留。恢复方式是下一补丁。上一 tag 仍可运行。新错误码与类型只做加法。调用方留在上一补丁。旧二进制忽略 `resources.json`。

**Estimated scope:** M

**Version increment:** patch（`0.1.19` → `0.1.20`）

**Release boundary:** independent

**C/D coverage from:** self

**Granularity:** `type=implementation; axis=Runtime 错误类别; recovery=immutable-release 下一补丁，tag 与 Release 保留; complete=yes; self-contained=yes; AC=4/8; VER=1/8; landing=2; prod-files=2; scope=M; platforms=linux,macos,windows; deps=DEP-RC-01; writeset=序列化于链首; release=independent; split-from=RT-01; exception=N/A`

### Task RT-01: 运行时 crate 与不支持错误

**Task type:** implementation

**Lifecycle / Acceptance:** done / complete

**Description:** 建立 `midway-runtime`。能力未声明时返回 `MW-RT-001`，假后端资源数保持 0。本卡拆出 `RT-12`。

**Out of scope:**

- `Runtime` 类别与 `MW-RT-001` 的目录登记：由 RT-12 承接
- 生命周期、exec、PTY、挂载、端口、网络、日志、统计、健康检查：由 RT-02 至 RT-10 承接
- 真实容器：尚未排期，重启条件是 `DEP-RC-04` 的接收计划开工
- rk8s Cargo 依赖：永久非目标，理由见 `ADR-RC-01`

**Platform set:** linux, macos, windows。本地为 `[local:macos]`。

**Current evidence:**

| 事实 | 证据 |
|---|---|
| workspace 成员含 `midway-runtime`。本地验收时版本是 `0.1.20`。本提交改为 `0.1.21` | `Cargo.toml:3`、`Cargo.toml:6` |
| C 组 ① | `2026-12-15 07:26:23 UTC`，`[local:macos]`。bump 前 `source .env.test && cargo nextest run --no-tests fail -p midway --test version_surface_sync`：4/4 PASS，run `b8747396-4bc8-4e7f-807b-83113bafcbc2` |
| 版本 bump | `2026-12-15 07:26:23 UTC` 将根 `Cargo.toml` 的 `workspace.package.version` 改为 `0.1.21`。C 组 ④ 至 ⑥ 见下列行。C 组 ⑦ 已提交。`v0.1.21` 已推送并创建 Release，远端 `6bf69dffdfe98b13679302c624b58751ad2cb1069026a28aeeefc6415863c402`。D 组见下列两行 |
| C 组 ④ fmt | `2026-12-15 07:28:55 UTC`，`[local:macos]`。`cargo +nightly fmt --all --check` exit 0 |
| C 组 ④ clippy | `2026-12-15 07:28:55 UTC`，`[local:macos]`。`cargo clippy --all-targets --all-features -- -D warnings` exit 0 |
| C 组 ④ 全量 | `2026-12-15 07:30:11 UTC`，`[local:macos]`。`source .env.test && cargo nextest run --all --no-fail-fast --retries 2`：102/102 PASS（2 slow），run `1df79699-7a64-4b20-a33b-3b350f38387b` |
| C 组 ⑤ | `2026-12-15 07:30:25 UTC`，`[local:macos]`。`cargo build --release` exit 0 |
| C 组 ⑥ | `2026-12-15 07:30:26 UTC`，`[local:macos]`。隔离临时前缀 `cargo install --path crates/midway-cli --locked`。`midway --version` 打印 `midway 0.1.21`。`midway version --json` 的 `data.version` 为 `"0.1.21"` |
| D 组 `ci.yml` | `2026-12-15 07:51:03 UTC` 核对。run `49488758241`，`event=push`，`headBranch=main`，`headSha=6bf69dffdfe98b13679302c624b58751ad2cb1069026a28aeeefc6415863c402`，conclusion `success`。`fmt-clippy` `152349899792`；`test (ubuntu-latest)` `152349899609`；`test (macos-latest)` `152349899902`；`test (windows-latest)` `152349899485`；`idle-budget (ubuntu-latest)` `152349899765`；`idle-budget (macos-latest)` `152349899820`；`idle-budget (windows-latest)` `152349899652`；`idle-summary` `152351651887`。均为 success |
| D 组 `release.yml` | 同一核对。run `49489302119`，`event=push`，`headBranch=v0.1.21`，同一 `headSha`，conclusion `success`。`release (ubuntu-latest, x86_64-unknown-linux-gnu, tar.gz)` `152351711166`；`release (macos-latest, aarch64-apple-darwin, tar.gz)` `152351711641`；`release (windows-latest, x86_64-pc-windows-msvc, zip)` `152351712012`；`verify-release (ubuntu-latest, x86_64-unknown-linux-gnu, tar.gz)` `152352613332`；`verify-release (macos-latest, aarch64-apple-darwin, tar.gz)` `152352613294`；`verify-release (windows-latest, x86_64-pc-windows-msvc, zip)` `152352613385`。均为 success |
| normal 依赖只有 `midway-core`、`serde`、`thiserror` | `crates/midway-runtime/Cargo.toml:11-14` |
| 未声明能力返回目录码 `MW-RT-001`，不在本 crate 再登记该码 | `crates/midway-runtime/src/contract/mod.rs:206-215`、`crates/midway-core/src/error/catalog.rs:60` |
| 缺少能力时资源数与 `probes_started` 保持 0 | `crates/midway-runtime/src/fake/mod.rs:23-24`、`crates/midway-runtime/src/fake/mod.rs:72-78` |
| 本地验收 | `2026-12-15 07:10:29 UTC`，`[local:macos]`。`source .env.test && cargo nextest run -p midway-runtime --test runtime_caps`：3/3 PASS，run `a8fbe0d3-3d59-4a6d-8a04-92d014761a4e`。零命中守卫输出 `OK: zero hits` |

**Acceptance criteria:**

- [x] `cargo metadata` 里存在 package `midway-runtime`，其 normal dependencies 只有 `midway-core`、`serde`、`thiserror`
- [x] 假后端缺少被请求的能力时返回 `MW-RT-001`，资源数为 0
- [x] `crates/midway-runtime` 源码没有 `docker.sock`、`podman`、`orbstack`

**Verification:**

- [x] `[local:macos] source .env.test && cargo nextest run -p midway-runtime --test runtime_caps` (new)。`2026-12-15 07:10:29 UTC`，3/3 PASS，run `a8fbe0d3-3d59-4a6d-8a04-92d014761a4e`
- [x] `[local:macos] bash -ec 'if rg -n "docker\.sock|podman|orbstack" crates/midway-runtime; then echo "FAIL: forbidden pattern found"; exit 1; else rc=$?; if [ "$rc" -ne 1 ]; then echo "ERROR: rg failed with exit $rc"; exit "$rc"; fi; echo "OK: zero hits"; fi'` (new)。`2026-12-15 07:10:29 UTC`，输出 `OK: zero hits`

**Full-suite trigger:** `T-1: 新增 workspace 成员与契约 crate`

**Dependencies:** `RT-12` 的 `Runtime` 类别与 `MW-RT-001`。另有 `DEP-RC-01`、`DEP-RC-02`。

**Implementation write set:** `Cargo.toml`、`crates/midway-runtime/Cargo.toml`、`crates/midway-runtime/src/lib.rs`、`crates/midway-runtime/src/contract/mod.rs`、`crates/midway-runtime/src/fake/mod.rs`、`crates/midway-runtime/tests/runtime_caps.rs`、`docs/development/architecture.md`、`COMPOSE_COMPATIBILITY.md`、`tests/INDEX.md`、本文件、`docs/development/plan/plan-status.md`、`docs/development/plan/plan-long.md`、`README.md`（只同步 crate 名单，不计入落点）、`Cargo.lock`（`cargo` 写入 `midway-runtime` 包条目，不手改）

**Release write set:** Inherited

**Files likely touched:** 同上

**Docs and compatibility impact:** `docs/error-codes.md` 不改：`MW-RT-001` 已由 RT-12 登记。`docs/development/architecture.md` 增加「运行时契约」节，写明此 crate 不访问宿主运行时。`COMPOSE_COMPATIBILITY.md` 的 `unsupported` 节加一句：运行时 crate 的存在不表示宿主 Compose 已经执行。`tests/INDEX.md` 增加 `runtime_caps` 行，平台集 `linux, macos, windows`，gate 为 `.env.test`。无新 CLI 命令文档。`README.md` 的 crate 名单加入 `midway-runtime`。

**Rollback mode:** immutable-release。已发布的 tag 与 GitHub Release 保留。恢复方式是下一补丁。上一 tag 仍可运行。新错误码与类型只做加法。调用方留在上一补丁。旧二进制忽略 `resources.json`。

**Estimated scope:** M

**Version increment:** patch（`0.1.20` → `0.1.21`）

**Release boundary:** independent

**C/D coverage from:** self

**Granularity:** `type=implementation; axis=能力查询与不支持错误; recovery=immutable-release 下一补丁，tag 与 Release 保留; complete=yes; self-contained=yes; AC=5/8; VER=2/8; landing=4; prod-files=5; scope=M; platforms=linux,macos,windows; deps=RT-12,DEP-RC-01,DEP-RC-02; writeset=序列化于 RT-12; release=independent; split-from=N/A; exception=N/A`

### Task RT-02: 容器生命周期与取消

**Task type:** implementation

**Lifecycle / Acceptance:** done / complete

**Description:** 在假后端上完成 create、start、stop、delete、inspect、list。提交前取消不留下容器。

**Out of scope:**

- exec 与 PTY：由 RT-03、RT-04 承接
- 事件发布：由 RT-11 承接
- 真实进程：尚未排期，重启条件见 `DEP-RC-04`

**Platform set:** linux, macos, windows。本地为 `[local:macos]`。

**Current evidence:**

| 事实 | 证据 |
|---|---|
| create 提交后记录状态为 `Created` | `crates/midway-runtime/src/fake/mod.rs:81-105`、`crates/midway-runtime/src/lifecycle/mod.rs:48-55` |
| start 写成 `Running`，stop 写成 `Stopped` | `crates/midway-runtime/src/fake/mod.rs:108-115` |
| delete 移除记录 | `crates/midway-runtime/src/fake/mod.rs:118-125` |
| 同名 create 返回 `MW-RT-002`，不插入第二条 | `crates/midway-runtime/src/fake/mod.rs:90-92`、`crates/midway-core/src/error/catalog.rs:61` |
| 未知 id 的 inspect 返回 `MW-RT-003` | `crates/midway-runtime/src/fake/mod.rs:173-179`、`crates/midway-core/src/error/catalog.rs:62` |
| 提交前取消返回 `MW-RT-004`，不插入 | `crates/midway-runtime/src/fake/mod.rs:87-89`、`crates/midway-core/src/error/catalog.rs:63` |
| 能力关闭返回 `MW-RT-001`，不插入 | `crates/midway-runtime/src/fake/mod.rs:439-445`、`crates/midway-core/src/error/catalog.rs:60` |
| 生命周期错误映射到目录码 | `crates/midway-runtime/src/lifecycle/mod.rs:85-102` |
| 本地验收 | `2026-12-15 07:43:26 UTC`，`[local:macos]`。`source .env.test && cargo nextest run -p midway-runtime --test runtime_lifecycle`：5/5 PASS，run `79da3dd5-953c-4cc0-9354-3d57030e3525`。零命中守卫输出 `OK: zero hits`。版本仍是 `0.1.21` |
| 卡级 ER-05 | `2026-12-15 07:48:09 UTC` 登记。OpenCode 与 Hermes 的仓库外报告首行都是 `VERDICT: PASS`，P0、P1、P2 都是 0。被审计划摘要 `9a8e8ec6cf331e8c815d5e63d67ec3e995137b1b7552ff22072c31c043c4b78b`。该结论不覆盖本行，也不覆盖 `0.1.22` |
| C 组 ① | `2026-12-15 07:48:00 UTC`，`[local:macos]`。bump 前、版本仍是 `0.1.21`。`source .env.test && cargo nextest run --no-tests fail -p midway --test version_surface_sync`：4/4 PASS，run `57ae862b-98da-49a8-97b7-b41959c401c1` |
| 版本 bump | `2026-12-15 07:48:09 UTC` 将根 `Cargo.toml` 的 `workspace.package.version` 改为 `0.1.22`。C 组 ④ 至 ⑥ 见下列行。C 组 ⑦ 已提交。`v0.1.22` 已推送并创建 Release，远端 `14e40d96a689aee17a8ba65421082b86fae1382928255b02353b957960b8efe4`。D 组见下列两行 |
| C 组 ④ fmt | `2026-12-15 07:48:11 UTC`，`[local:macos]`。`cargo +nightly fmt --all --check` exit 0 |
| C 组 ④ clippy | `2026-12-15 07:48:11 UTC`，`[local:macos]`。`cargo clippy --all-targets --all-features -- -D warnings` exit 0 |
| C 组 ④ 全量 | `2026-12-15 07:53:09 UTC`，`[local:macos]`。`source .env.test && cargo nextest run --all --no-fail-fast --retries 2`：107/107 PASS（2 slow），run `ce94a6b3-0bf2-4713-bf7a-884ed32660a9` |
| C 组 ⑤ | `2026-12-15 07:55:09 UTC`，`[local:macos]`。`cargo build --release` exit 0 |
| C 组 ⑥ | `2026-12-15 07:55:11 UTC`，`[local:macos]`。隔离临时前缀 `cargo install --path crates/midway-cli --locked`。`midway --version` 打印 `midway 0.1.22`。`midway version --json` 的 `data.version` 为 `"0.1.22"` |
| D 组 `ci.yml` | `2026-12-15 11:31:35 UTC` 核对。run `49492680053`，`event=push`，`headBranch=main`，`headSha=14e40d96a689aee17a8ba65421082b86fae1382928255b02353b957960b8efe4`，conclusion `success`。`fmt-clippy` `152362949337`；`test (ubuntu-latest)` `152362949353`；`test (macos-latest)` `152362949287`；`test (windows-latest)` `152362949315`；`idle-budget (ubuntu-latest)` `152362949066`；`idle-budget (macos-latest)` `152362949388`；`idle-budget (windows-latest)` `152362949318`；`idle-summary` `152365062349`。均为 success |
| D 组 `release.yml` | 同一核对。run `49493018640`，`event=push`，`headBranch=v0.1.22`，同一 `headSha`，conclusion `success`。`release (ubuntu-latest, x86_64-unknown-linux-gnu, tar.gz)` `152364085680`；`release (macos-latest, aarch64-apple-darwin, tar.gz)` `152364085514`；`release (windows-latest, x86_64-pc-windows-msvc, zip)` `152364085201`；`verify-release (ubuntu-latest, x86_64-unknown-linux-gnu, tar.gz)` `152365512725`；`verify-release (macos-latest, aarch64-apple-darwin, tar.gz)` `152365512659`；`verify-release (windows-latest, x86_64-pc-windows-msvc, zip)` `152365512827`。均为 success |

**Acceptance criteria:**

- [x] create 之后 list 只含该 id，状态为 `Created`
- [x] start 之后状态为 `Running`
- [x] stop 之后状态为 `Stopped`
- [x] delete 之后 list 为空
- [x] 同名第二次 create 返回 `MW-RT-002`，list 长度仍为 1
- [x] 未知 id 的 inspect 返回 `MW-RT-003`，资源数与调用前相同
- [x] create 在提交前取消时返回 `MW-RT-004`，资源数为 0
- [x] 能力关闭时的 create 返回 `MW-RT-001`，资源数为 0

**判据规范（非计数正文）:** 依据 `EX-01`（G-03 门族型验收）逐条枚举 13 项独立谓词，保留既有历史复选框与发布证据不变：

| # | 独立谓词 | 对应历史条目 | 可复制执行的具名命令 |
|---|---|---|---|
| 1 | `create` 后 `list()` 长度等于 `1` 且仅含返回 `id` | AC #1 | `source .env.test && cargo nextest run -p midway-runtime --test runtime_lifecycle -E 'test(=create_start_stop_delete_round_trip)'` |
| 2 | `create` 后容器状态为 `ContainerState::Created` | AC #1 | `source .env.test && cargo nextest run -p midway-runtime --test runtime_lifecycle -E 'test(=create_start_stop_delete_round_trip)'` |
| 3 | `start` 后容器状态为 `ContainerState::Running` | AC #2 | `source .env.test && cargo nextest run -p midway-runtime --test runtime_lifecycle -E 'test(=create_start_stop_delete_round_trip)'` |
| 4 | `stop` 后容器状态为 `ContainerState::Stopped` | AC #3 | `source .env.test && cargo nextest run -p midway-runtime --test runtime_lifecycle -E 'test(=create_start_stop_delete_round_trip)'` |
| 5 | `delete` 后 `list()` 返回空列表 | AC #4 | `source .env.test && cargo nextest run -p midway-runtime --test runtime_lifecycle -E 'test(=create_start_stop_delete_round_trip)'` |
| 6 | 同名第二次 `create` 返回 `MW-RT-002` | AC #5 | `source .env.test && cargo nextest run -p midway-runtime --test runtime_lifecycle -E 'test(=duplicate_name_keeps_one_record)'` |
| 7 | 同名第二次 `create` 失败后 `list()` 长度仍为 `1` | AC #5 | `source .env.test && cargo nextest run -p midway-runtime --test runtime_lifecycle -E 'test(=duplicate_name_keeps_one_record)'` |
| 8 | 未知 `id` 的 `inspect` 返回 `MW-RT-003` | AC #6 | `source .env.test && cargo nextest run -p midway-runtime --test runtime_lifecycle -E 'test(=unknown_id_inspect_leaves_resource_count)'` |
| 9 | 未知 `id` 的 `inspect` 失败后 `status().resources` 与调用前相同 | AC #6 | `source .env.test && cargo nextest run -p midway-runtime --test runtime_lifecycle -E 'test(=unknown_id_inspect_leaves_resource_count)'` |
| 10 | `create` 在提交前取消时返回 `MW-RT-004` | AC #7 | `source .env.test && cargo nextest run -p midway-runtime --test runtime_lifecycle -E 'test(=cancel_before_commit_stores_nothing)'` |
| 11 | `create` 在提交前取消后 `status().resources` 为 `0` | AC #7 | `source .env.test && cargo nextest run -p midway-runtime --test runtime_lifecycle -E 'test(=cancel_before_commit_stores_nothing)'` |
| 12 | 能力关闭时的 `create` 返回 `MW-RT-001` | AC #8 | `source .env.test && cargo nextest run -p midway-runtime --test runtime_lifecycle -E 'test(=missing_capability_create_stores_nothing)'` |
| 13 | 能力关闭时的 `create` 失败后 `status().resources` 为 `0` | AC #8 | `source .env.test && cargo nextest run -p midway-runtime --test runtime_lifecycle -E 'test(=missing_capability_create_stores_nothing)'` |

**Verification:**

- [x] `[local:macos] source .env.test && cargo nextest run -p midway-runtime --test runtime_lifecycle` (new)。`2026-12-15 07:43:26 UTC`，5/5 PASS，run `79da3dd5-953c-4cc0-9354-3d57030e3525`

**Full-suite trigger:** `T-1: 修改契约 crate 并新增 MW-RT-002、MW-RT-003、MW-RT-004`

**Dependencies:** `RT-01`

**Implementation write set:** `crates/midway-runtime/src/lifecycle/mod.rs`、`crates/midway-runtime/src/lib.rs`、`crates/midway-runtime/src/fake/mod.rs`、`crates/midway-core/src/error/catalog.rs`、`crates/midway-core/tests/error_catalog.rs`（既有 `exact` 锁定码表，同卡放行 `MW-RT-002`、`MW-RT-003`、`MW-RT-004`）、`crates/midway-runtime/tests/runtime_lifecycle.rs`、`docs/error-codes.md`、`docs/development/architecture.md`、`tests/INDEX.md`、本文件、`docs/development/plan/plan-status.md`、`docs/development/plan/plan-long.md`（只同步状态计数，不计入落点）、`README.md`（只同步当前版本例句，不计入落点，不在被审写集内）、根 `Cargo.toml`（C 组权威版本）、`Cargo.lock`（只由 `cargo` 刷新，不手改）

**Release write set:** Inherited

**Files likely touched:** 同上

**Docs and compatibility impact:** `docs/error-codes.md` 增加 `MW-RT-002`、`MW-RT-003`、`MW-RT-004`。`docs/development/architecture.md` 的运行时节增加生命周期状态名。`tests/INDEX.md` 增加 `runtime_lifecycle`。`COMPOSE_COMPATIBILITY.md` 不改：执行等级仍是 `unsupported`。无新 CLI 文档。 `architecture.md` 的工作区版本句与 `README.md` 的当前版本例句改为 `0.1.22`。

**Rollback mode:** immutable-release。已发布的 tag 与 GitHub Release 保留。恢复方式是下一补丁。上一 tag 仍可运行。新错误码与类型只做加法。调用方留在上一补丁。旧二进制忽略 `resources.json`。

**Estimated scope:** M

**Version increment:** patch（`0.1.21` → `0.1.22`）

**Release boundary:** independent

**C/D coverage from:** self

**Granularity:** `type=implementation; axis=容器生命周期与取消; recovery=immutable-release 下一补丁，tag 与 Release 保留; complete=yes; self-contained=yes; AC=13/8@EX-01; VER=1/8; landing=3; prod-files=4; scope=M; platforms=linux,macos,windows; deps=RT-01; writeset=序列化于 RT-01; release=independent; split-from=N/A; exception=EX-01`

### Task RT-03: 有界 exec

**Task type:** implementation

**Lifecycle / Acceptance:** done / complete

**Description:** 假 exec 返回退出码，并在标准输出超过 65536 字节时拒绝，不保留成功记录。

**Out of scope:**

- 交互式 PTY：由 RT-04 承接
- 在容器里执行真实命令：尚未排期，重启条件见 `DEP-RC-04`

**Platform set:** linux, macos, windows。本地为 `[local:macos]`。

**Current evidence:**

| 事实 | 证据 |
|---|---|
| 已声明 exec，4 字节输出提交退出码 0 | `crates/midway-runtime/src/fake/mod.rs:189-199`、`crates/midway-runtime/src/exec/mod.rs:74` |
| 成功记录只保存退出码，不保留标准输出字节 | `crates/midway-runtime/src/fake/mod.rs:195-197`、`crates/midway-runtime/src/exec/mod.rs:17-21` |
| 长度等于 65536 可以提交。长度大于 65536 返回 `MW-RT-005`，不写入成功记录 | `crates/midway-runtime/src/exec/mod.rs:71-72`、`crates/midway-core/src/error/catalog.rs:64` |
| 提交前取消先于长度检查，返回 `MW-RT-004` | `crates/midway-runtime/src/exec/mod.rs:68-69`、`crates/midway-core/src/error/catalog.rs:63` |
| 能力关闭先于取消与长度检查，返回 `MW-RT-001` | `crates/midway-runtime/src/exec/mod.rs:65-66`、`crates/midway-core/src/error/catalog.rs:60` |
| exec 能力位与容器能力位互相保留 | `crates/midway-runtime/src/contract/mod.rs:62-85` |
| 本地验收 | `2026-12-15 08:11:28 UTC`，`[local:macos]`。`source .env.test && cargo nextest run -p midway-runtime --test runtime_exec`：4/4 PASS，run `b84e50ef-c257-4322-b66b-0552633a3943`。零命中守卫输出 `OK: zero hits`。版本仍是 `0.1.22` |
| 卡级 ER-05 | `2026-12-15 11:22:46 UTC` 登记。OpenCode 与 Hermes 的仓库外报告首行都是 `VERDICT: PASS`，P0、P1、P2 都是 0。被审计划摘要 `7938f9015623102deda54e58eeed74c6158ace57a892b10ac24ebde56236d72a`。该结论不覆盖本行，也不覆盖 `0.1.23` |
| C 组 ① | `2026-12-15 11:21:43 UTC`，`[local:macos]`。bump 前、版本仍是 `0.1.22`。`source .env.test && cargo nextest run --no-tests fail -p midway --test version_surface_sync`：4/4 PASS，run `25f0518a-444f-4e23-80d1-65fefc6df292` |
| 版本 bump | `2026-12-15 11:22:46 UTC` 将根 `Cargo.toml` 的 `workspace.package.version` 改为 `0.1.23`。`Cargo.toml` 的写入时间是 `2026-12-15 11:22:45 UTC`。`README.md` 与 `architecture.md` 的版本句在 `2026-12-15 11:22:46 UTC` 同步。C 组 ④ 至 ⑥ 见下列行。C 组 ⑦ 已提交。`v0.1.23` 已推送并创建 Release，远端 `4c89c1dbea0ede4796049f76d52112c9c49395bd1ca9a90d09007482b9de07a8`。D 组见下列两行 |
| C 组 ④ fmt | `2026-12-15 11:26:44 UTC`，`[local:macos]`。`cargo +nightly fmt --all --check` exit 0 |
| C 组 ④ clippy | `2026-12-15 11:26:46 UTC`，`[local:macos]`。`cargo clippy --all-targets --all-features -- -D warnings` exit 0 |
| C 组 ④ 全量 | `2026-12-15 11:29:07 UTC`，`[local:macos]`。`source .env.test && cargo nextest run --all --no-fail-fast --retries 2`：111/111 PASS（2 slow），run `a8ea64ff-8b9d-41c8-af3a-3d5484dcae46` |
| C 组 ⑤ | `2026-12-15 11:29:08 UTC`，`[local:macos]`。`cargo build --release` exit 0 |
| C 组 ⑥ | `2026-12-15 11:29:09 UTC`，`[local:macos]`。隔离临时前缀 `cargo install --path crates/midway-cli --locked`。`midway --version` 打印 `midway 0.1.23`。`midway version --json` 的 `data.version` 为 `"0.1.23"` |
| D 组 `ci.yml` | `2026-12-15 14:59:27 UTC` 核对。run `49531038920`，`event=push`，`headBranch=main`，`headSha=4c89c1dbea0ede4796049f76d52112c9c49395bd1ca9a90d09007482b9de07a8`，conclusion `success`。`fmt-clippy` `152495098774`；`test (ubuntu-latest)` `152495098282`；`test (macos-latest)` `152495098680`；`test (windows-latest)` `152495098815`；`idle-budget (ubuntu-latest)` `152495098845`；`idle-budget (macos-latest)` `152495098653`；`idle-budget (windows-latest)` `152495098744`；`idle-summary` `152497351221`。均为 success |
| D 组 `release.yml` | 同一核对。run `49531569092`，`event=push`，`headBranch=v0.1.23`，同一 `headSha`，conclusion `success`。`release (ubuntu-latest, x86_64-unknown-linux-gnu, tar.gz)` `152496937284`；`release (macos-latest, aarch64-apple-darwin, tar.gz)` `152496936436`；`release (windows-latest, x86_64-pc-windows-msvc, zip)` `152496936945`；`verify-release (ubuntu-latest, x86_64-unknown-linux-gnu, tar.gz)` `152497652706`；`verify-release (macos-latest, aarch64-apple-darwin, tar.gz)` `152497653209`；`verify-release (windows-latest, x86_64-pc-windows-msvc, zip)` `152497652946`。均为 success |

**Acceptance criteria:**

- [x] 已声明 exec 能力，输出长度为 4 字节时，结果退出码为 0
- [x] 同一次调用的成功记录数为 1
- [x] 输出长度大于 65536 时返回 `MW-RT-005`，成功记录数为 0
- [x] 提交前取消返回 `MW-RT-004`，成功记录数为 0
- [x] 能力关闭时返回 `MW-RT-001`，成功记录数为 0

**Verification:**

- [x] `[local:macos] source .env.test && cargo nextest run -p midway-runtime --test runtime_exec` (new)。`2026-12-15 08:11:28 UTC`，4/4 PASS，run `b84e50ef-c257-4322-b66b-0552633a3943`

**Full-suite trigger:** `T-1: 修改契约 crate 并新增 MW-RT-005`

**Dependencies:** `RT-02`

**Implementation write set:** `crates/midway-runtime/src/exec/mod.rs`、`crates/midway-runtime/src/lib.rs`、`crates/midway-runtime/src/fake/mod.rs`、`crates/midway-runtime/src/contract/mod.rs`（exec 能力位必须落在既有 `RuntimeCaps`，因此本卡增列该文件）、`crates/midway-core/src/error/catalog.rs`、`crates/midway-core/tests/error_catalog.rs`（既有 `exact` 锁定码表，同卡放行 `MW-RT-005`）、`crates/midway-runtime/tests/runtime_exec.rs`、`docs/error-codes.md`、`docs/development/architecture.md`、`tests/INDEX.md`、本文件、`docs/development/plan/plan-status.md`、`docs/development/plan/plan-long.md`（只同步状态计数，不计入落点）、`README.md`（只同步当前版本例句，不计入落点，不在被审写集内）、根 `Cargo.toml`（C 组权威版本）、`Cargo.lock`（只由 `cargo` 刷新，不手改）

**Release write set:** Inherited

**Files likely touched:** 同上

**Docs and compatibility impact:** `docs/error-codes.md` 增加 `MW-RT-005`。架构运行时节写明上限 65536。`tests/INDEX.md` 增加 `runtime_exec`。exec 能力位加在既有 `RuntimeCaps`。无 CLI 与兼容矩阵变更。`architecture.md` 的工作区版本句与 `README.md` 的当前版本例句改为 `0.1.23`。`README.md` 不在被审写集内，本次只同步用户可见的版本例句，不新增落点。

**Rollback mode:** immutable-release。已发布的 tag 与 GitHub Release 保留。恢复方式是下一补丁。上一 tag 仍可运行。新错误码与类型只做加法。调用方留在上一补丁。旧二进制忽略 `resources.json`。

**Estimated scope:** M

**Version increment:** patch（`0.1.22` → `0.1.23`）

**Release boundary:** independent

**C/D coverage from:** self

**Granularity:** `type=implementation; axis=有界 exec; recovery=immutable-release 下一补丁，tag 与 Release 保留; complete=yes; self-contained=yes; AC=8/8; VER=1/8; landing=4; prod-files=5; scope=M; platforms=linux,macos,windows; deps=RT-02; writeset=序列化于 RT-02; release=independent; split-from=N/A; exception=N/A`

### Task RT-04: PTY 会话

**Task type:** implementation

**Lifecycle / Acceptance:** done / complete

**Description:** 假 PTY 记录列与行，关闭后会话消失。尺寸 0 不创建会话。

**Out of scope:**

- 真实终端与字节流：尚未排期，重启条件是 GUI 或后端计划需要可输入的 PTY
- 把 PTY 尺寸放进 IPC 帧：永久非目标，直到 `DEFER-RC-01`

**Platform set:** linux, macos, windows。本地为 `[local:macos]`。

**Current evidence:**

| 事实 | 证据 |
|---|---|
| attach 提交 80 列 24 行，读取结果相同 | `crates/midway-runtime/src/fake/mod.rs:309-326`、`crates/midway-runtime/src/pty/mod.rs:70-79` |
| resize 写成 40 列 20 行 | `crates/midway-runtime/src/fake/mod.rs:332-352` |
| close 移除会话 | `crates/midway-runtime/src/fake/mod.rs:368-376`、`crates/midway-runtime/src/pty/mod.rs:97-100` |
| 列或行为 0，或大于 512，返回 `MW-RT-006`，不写入会话 | `crates/midway-runtime/src/pty/mod.rs:76-77`、`crates/midway-core/src/error/catalog.rs:65` |
| 没有会话时读取返回 `MW-RT-006` | `crates/midway-runtime/src/fake/mod.rs:355-365` |
| 能力关闭先于取消与尺寸检查，返回 `MW-RT-001` | `crates/midway-runtime/src/pty/mod.rs:70-71`、`crates/midway-core/src/error/catalog.rs:60` |
| 提交前取消先于尺寸检查，返回 `MW-RT-004` | `crates/midway-runtime/src/pty/mod.rs:73-74`、`crates/midway-core/src/error/catalog.rs:63` |
| pty 能力位与既有能力位互相保留 | `crates/midway-runtime/src/contract/mod.rs:62-96` |
| 本地验收 | `2026-12-15 11:43:38 UTC`，`[local:macos]`。`source .env.test && cargo nextest run -p midway-runtime --test runtime_pty`：5/5 PASS，run `982d130b-5870-4e26-a153-ac77aa14a9d4`。零命中守卫输出 `OK: zero hits`。版本仍是 `0.1.23` |
| 卡级 ER-05 | `2026-12-15 14:59:27 UTC` 登记。OpenCode 与 Hermes 的仓库外报告首行都是 `VERDICT: PASS`，P0、P1、P2 都是 0。被审计划摘要 `de427f2ebb673c03e66fde9af5231beeb5dd4e1f80637e0cf28dff69546eca81`。该结论不覆盖本行，也不覆盖 `0.1.24` |
| C 组 ① | `2026-12-15 14:53:45 UTC`，`[local:macos]`。bump 前、版本仍是 `0.1.23`。`source .env.test && cargo nextest run --no-tests fail -p midway --test version_surface_sync`：4/4 PASS，run `9c2e4eaa-373f-401a-83d0-18157b9b2526` |
| 版本 bump | `2026-12-15 14:59:27 UTC` 将根 `Cargo.toml` 的 `workspace.package.version` 改为 `0.1.24`。`Cargo.toml` 的写入时间是 `2026-12-15 14:59:27 UTC`。`README.md` 的版本例句在 `2026-12-15 14:59:27 UTC` 同步。`architecture.md` 的工作区版本句在 `2026-12-15 14:59:27 UTC` 同步。C 组 ④ 至 ⑥ 见下列行。C 组 ⑦ 已提交。`v0.1.24` 已推送并创建 Release，publishedAt `2026-12-15T15:06:28Z`，远端 `9cfef7ca8c1a95edd5d9f416bcb28da797406ccd92596dc01777a31f397e5142`。D 组见下列两行 |
| C 组 ④ fmt | `2026-12-15 15:00:09 UTC`，`[local:macos]`。`cargo +nightly fmt --all --check` exit 0 |
| C 组 ④ clippy | `2026-12-15 15:00:12 UTC`，`[local:macos]`。`cargo clippy --all-targets --all-features -- -D warnings` exit 0 |
| C 组 ④ 全量 | `2026-12-15 15:01:23 UTC`，`[local:macos]`。`source .env.test && cargo nextest run --all --no-fail-fast --retries 2`：116/116 PASS（2 slow），run `25a9dd01-d213-4ea0-8482-98d12ad64b00` |
| C 组 ⑤ | `2026-12-15 15:01:23 UTC`，`[local:macos]`。`cargo build --release` exit 0 |
| C 组 ⑥ | `2026-12-15 15:01:24 UTC`，`[local:macos]`。隔离临时前缀 `cargo install --path crates/midway-cli --locked`。`midway --version` 打印 `midway 0.1.24`。`midway version --json` 的 `data.version` 为 `"0.1.24"` |
| D 组 `ci.yml` | `2026-12-16 01:46:28 UTC` 核对。run `49570922676`，`event=push`，`headBranch=main`，`headSha=9cfef7ca8c1a95edd5d9f416bcb28da797406ccd92596dc01777a31f397e5142`，conclusion `success`。`fmt-clippy` `152635924575`；`test (ubuntu-latest)` `152635925168`；`test (macos-latest)` `152635925111`；`test (windows-latest)` `152635925205`；`idle-budget (ubuntu-latest)` `152635925062`；`idle-budget (macos-latest)` `152635924944`；`idle-budget (windows-latest)` `152635924940`；`idle-summary` `152646818466`。均为 success |
| D 组 `release.yml` | 同一核对。run `49571427760`，`event=push`，`headBranch=v0.1.24`，同一 `headSha`，conclusion `success`。`release (ubuntu-latest, x86_64-unknown-linux-gnu, tar.gz)` `152652183594`；`release (macos-latest, aarch64-apple-darwin, tar.gz)` `152652076815`；`release (windows-latest, x86_64-pc-windows-msvc, zip)` `152652158042`；`verify-release (ubuntu-latest, x86_64-unknown-linux-gnu, tar.gz)` `152652078626`；`verify-release (macos-latest, aarch64-apple-darwin, tar.gz)` `152652076312`；`verify-release (windows-latest, x86_64-pc-windows-msvc, zip)` `152652079410`。均为 success |

**Acceptance criteria:**

- [x] attach 请求 80 与 24 后，读取到的列是 80、行是 24
- [x] resize 到 40 与 20 后，读取到的列是 40、行是 20
- [x] close 之后会话数为 0
- [x] 列或行为 0 时返回 `MW-RT-006`，会话数为 0
- [x] 能力关闭时返回 `MW-RT-001`，会话数为 0
- [x] 列或行为 513 时返回 `MW-RT-006`，会话数为 0
- [x] 列与行都为 512 时，读取到的列是 512、行是 512
- [x] 提交前取消返回 `MW-RT-004`，会话数为 0

**判据规范（非计数正文）:** 依据 `EX-01`（G-03 门族型验收）逐条枚举 12 项独立谓词，保留既有历史复选框与发布证据不变：

| # | 独立谓词 | 对应历史条目 | 可复制执行的具名命令 |
|---|---|---|---|
| 1 | `attach(80, 24)` 后 `pty_size()` 读取列是 `80`、行是 `24` | AC #1 | `source .env.test && cargo nextest run -p midway-runtime --test runtime_pty -E 'test(=attach_resize_close_round_trip)'` |
| 2 | `resize(40, 20)` 后 `pty_size()` 读取列是 `40`、行是 `20` | AC #2 | `source .env.test && cargo nextest run -p midway-runtime --test runtime_pty -E 'test(=attach_resize_close_round_trip)'` |
| 3 | `close` 之后 `pty_session_count()` 为 `0` | AC #3 | `source .env.test && cargo nextest run -p midway-runtime --test runtime_pty -E 'test(=attach_resize_close_round_trip)'` |
| 4 | 列或行为 `0`（覆盖 `cols=0` 与 `rows=0`）时返回 `MW-RT-006` | AC #4 | `source .env.test && cargo nextest run -p midway-runtime --test runtime_pty -E 'test(=zero_or_513_stores_nothing)'` |
| 5 | 列或行为 `0` 拒绝后 `pty_session_count()` 为 `0` | AC #4 | `source .env.test && cargo nextest run -p midway-runtime --test runtime_pty -E 'test(=zero_or_513_stores_nothing)'` |
| 6 | PTY 能力关闭时返回 `MW-RT-001` | AC #5 | `source .env.test && cargo nextest run -p midway-runtime --test runtime_pty -E 'test(=missing_pty_capability_rejects_before_the_size)'` |
| 7 | PTY 能力关闭拒绝后 `pty_session_count()` 为 `0` | AC #5 | `source .env.test && cargo nextest run -p midway-runtime --test runtime_pty -E 'test(=missing_pty_capability_rejects_before_the_size)'` |
| 8 | 列或行为 `513`（覆盖 `cols=513` 与 `rows=513`）时返回 `MW-RT-006` | AC #6 | `source .env.test && cargo nextest run -p midway-runtime --test runtime_pty -E 'test(=zero_or_513_stores_nothing)'` |
| 9 | 列或行为 `513` 拒绝后 `pty_session_count()` 为 `0` | AC #6 | `source .env.test && cargo nextest run -p midway-runtime --test runtime_pty -E 'test(=zero_or_513_stores_nothing)'` |
| 10 | 列与行都为 `512` 时 `pty_size()` 读取列是 `512`、行是 `512` | AC #7 | `source .env.test && cargo nextest run -p midway-runtime --test runtime_pty -E 'test(=exact_max_reads_512)'` |
| 11 | 提交前取消时 `attach` 返回 `MW-RT-004` | AC #8 | `source .env.test && cargo nextest run -p midway-runtime --test runtime_pty -E 'test(=cancel_of_zero_size_stores_nothing)'` |
| 12 | 提交前取消拒绝后 `pty_session_count()` 为 `0` | AC #8 | `source .env.test && cargo nextest run -p midway-runtime --test runtime_pty -E 'test(=cancel_of_zero_size_stores_nothing)'` |

**Verification:**

- [x] `[local:macos] source .env.test && cargo nextest run -p midway-runtime --test runtime_pty` (new)。`2026-12-15 11:43:38 UTC`，5/5 PASS，run `982d130b-5870-4e26-a153-ac77aa14a9d4`

**Full-suite trigger:** `T-1: 修改契约 crate 并新增 MW-RT-006`

**Dependencies:** `RT-03`

**Implementation write set:** `crates/midway-runtime/src/pty/mod.rs`、`crates/midway-runtime/src/lib.rs`、`crates/midway-runtime/src/fake/mod.rs`、`crates/midway-runtime/src/contract/mod.rs`（pty 能力位必须落在既有 `RuntimeCaps`，因此本卡增列该文件）、`crates/midway-core/src/error/catalog.rs`、`crates/midway-runtime/tests/runtime_pty.rs`、`docs/error-codes.md`、`docs/development/architecture.md`、`tests/INDEX.md`、`crates/midway-core/tests/error_catalog.rs`（既有 `exact` 锁定码表，同卡放行 `MW-RT-006`）、本文件、`docs/development/plan/plan-status.md`、`docs/development/plan/plan-long.md`（只同步状态计数，不计入落点）、`README.md`（只同步当前版本例句，不计入落点，不在被审写集内）、根 `Cargo.toml`（C 组权威版本）、`Cargo.lock`（只由 `cargo` 刷新，不手改）

**Release write set:** Inherited

**Files likely touched:** 同上

**Docs and compatibility impact:** `docs/error-codes.md` 增加 `MW-RT-006`。架构节写明尺寸闭区间 `1..=512`。`tests/INDEX.md` 增加 `runtime_pty`。无 CLI 与兼容矩阵变更。`architecture.md` 的工作区版本句与 `README.md` 的当前版本例句改为 `0.1.24`。`README.md` 不在被审写集内，本次只同步用户可见的版本例句，不新增落点。

**Rollback mode:** immutable-release。已发布的 tag 与 GitHub Release 保留。恢复方式是下一补丁。上一 tag 仍可运行。新错误码与类型只做加法。调用方留在上一补丁。旧二进制忽略 `resources.json`。

**Estimated scope:** M

**Version increment:** patch（`0.1.23` → `0.1.24`）

**Release boundary:** independent

**C/D coverage from:** self

**Granularity:** `type=implementation; axis=PTY 会话; recovery=immutable-release 下一补丁，tag 与 Release 保留; complete=yes; self-contained=yes; AC=12/8@EX-01; VER=1/8; landing=4; prod-files=5; scope=M; platforms=linux,macos,windows; deps=RT-03; writeset=序列化于 RT-03; release=independent; split-from=N/A; exception=EX-01`

### Task RT-05: 允许根之内的挂载判定

**Task type:** implementation

**Lifecycle / Acceptance:** done / complete

**Description:** 只接受解析后仍在允许根之内的路径。逃逸路径不产生挂载记录，也不发起挂载系统调用。

**Out of scope:**

- 调用操作系统 mount：尚未排期，重启条件见 `DEP-RC-04`
- 归档条目路径：由 BD-02 承接

**Platform set:** linux, macos, windows。符号链接用例在 Unix 与 Windows 上分别编译，索引分别登记。本地跑 Unix 用例。

**Current evidence:**

| 事实 | 证据 |
|---|---|
| 允许根之内的绝对路径提交 1 条挂载记录，`mount_syscalls` 保持 0，不修改 `resources` 与 `probes_started` | `crates/midway-runtime/src/fake/mod.rs:233-257`、`crates/midway-runtime/src/mount/mod.rs:68-69` |
| 含 `..` 逃逸、指向允许根之外的符号链接、未解析至严格位于允许根之内（含等于允许根）返回 `MW-RT-007`，不写入挂载记录也不创建文件 | `crates/midway-runtime/src/mount/mod.rs:76-137`、`crates/midway-core/src/error/catalog.rs:66` |
| 能力关闭先于取消与路径判定，返回 `MW-RT-001` | `crates/midway-runtime/src/mount/mod.rs:62-64`、`crates/midway-core/src/error/catalog.rs:60` |
| 提交前取消先于路径判定，返回 `MW-RT-004` | `crates/midway-runtime/src/mount/mod.rs:65-67`、`crates/midway-core/src/error/catalog.rs:63` |
| mount 能力位与既有能力位互相保留 | `crates/midway-runtime/src/contract/mod.rs:62-107` |
| 本地验收 | `2026-12-16 01:45:24 UTC`，`[local:macos]`。`source .env.test && cargo nextest run -p midway-runtime --test runtime_mount`：5/5 PASS，run `1bea8bc6-c7db-4cef-aae7-b9510108e8d6`。`error_catalog` 6/6 PASS，run `0235a0c9-8a2b-465a-adb8-8cf3dd08deeb`。零命中守卫输出 `OK: zero hits`。`cargo +nightly fmt --all --check` 与 `cargo clippy --all-targets --all-features -- -D warnings` exit 0。版本仍是 `0.1.24` |
| 卡级 ER-05 | `2026-12-16 01:58:40 UTC` 登记。OpenCode 与 Hermes 的仓库外报告首行都是 `VERDICT: PASS`，P0、P1、P2 都是 0。被审计划摘要 `382c627951bbea642ae9d868a6fb8e002bae3284b7d73e068b6e10a85313d730`。该结论不覆盖本行，也不覆盖 `0.1.25` |
| C 组 ① | `2026-12-16 01:56:36 UTC`，`[local:macos]`。bump 前、版本仍是 `0.1.24`。`source .env.test && cargo nextest run --no-tests fail -p midway --test version_surface_sync`：4/4 PASS，run `303b0a29-c265-451a-85f1-4b72c3835e38` |
| 版本 bump | `2026-12-16 01:58:40 UTC` 将根 `Cargo.toml` 的 `workspace.package.version` 改为 `0.1.25`。`README.md` 与 `architecture.md` 的版本句同步。`cargo build` 刷新 `Cargo.lock`。C 组 ④ 至 ⑥ 见下列行。C 组 ⑦–⑨ 已完成：`LOCAL_SHA` = `REMOTE_SHA` = `9ea556dfab2de2ad5d34950d14447fb72d3b4d1da2372108e5520e8c2ed8462f`（C 组 ⑧ 全量树清单 `entries=132`，两端 SHA-256 同为 `13e2fc55ace15664dc4ca065bc4b28e46899eb137687442d526ce54a06ccbb8e`），`v0.1.25` 已推送并创建 Release，`publishedAt` `2026-12-16T02:04:29Z`。D 组见下列两行 |
| C 组 ④ fmt | `2026-12-16 01:57:01 UTC`，`[local:macos]`。`cargo +nightly fmt --all --check` exit 0 |
| C 组 ④ clippy | `2026-12-16 01:57:02 UTC`，`[local:macos]`。`cargo clippy --all-targets --all-features -- -D warnings` exit 0 |
| C 组 ④ 全量 | `2026-12-16 01:58:17 UTC`，`[local:macos]`。`source .env.test && cargo nextest run --all --no-fail-fast --retries 2`：121/121 PASS（2 slow），run `de81e348-9f77-49a6-9a0b-595dad14adf2` |
| C 组 ⑤ | `2026-12-16 01:58:17 UTC`，`[local:macos]`。`cargo build --release` exit 0 |
| C 组 ⑥ | `2026-12-16 01:58:19 UTC`，`[local:macos]`。隔离临时前缀 `cargo install --path crates/midway-cli --locked`。`midway --version` 打印 `midway 0.1.25`。`midway version --json` 的 `data.version` 为 `"0.1.25"` |
| D 组 `ci.yml` | `2026-12-16 02:11:40 UTC` 核对。run `49697807984`，`event=push`，`headBranch=main`，`headSha=9ea556dfab2de2ad5d34950d14447fb72d3b4d1da2372108e5520e8c2ed8462f`，conclusion `success`。`fmt-clippy` `153087331821`；`test (ubuntu-latest)` `153087331342`；`test (macos-latest)` `153087331844`；`test (windows-latest)` `153087331947`；`idle-budget (ubuntu-latest)` `153087331754`；`idle-budget (macos-latest)` `153087331920`；`idle-budget (windows-latest)` `153087331835`；`idle-summary` `153091474180`。均为 success |
| D 组 `release.yml` | 同一核对。run `49698257896`，`event=push`，`headBranch=v0.1.25`，同一 `headSha`，conclusion `success`。`release (ubuntu-latest, x86_64-unknown-linux-gnu, tar.gz)` `153088854441`；`release (macos-latest, aarch64-apple-darwin, tar.gz)` `153088854108`；`release (windows-latest, x86_64-pc-windows-msvc, zip)` `153088854456`；`verify-release (ubuntu-latest, x86_64-unknown-linux-gnu, tar.gz)` `153089863383`；`verify-release (macos-latest, aarch64-apple-darwin, tar.gz)` `153089863322`；`verify-release (windows-latest, x86_64-pc-windows-msvc, zip)` `153089863370`。均为 success |

**Acceptance criteria:**

- [x] 允许根之内的绝对路径形成 1 条挂载记录
- [x] 同一次调用的 `mount_syscalls` 为 0
- [x] 含 `..` 并逃出允许根的路径返回 `MW-RT-007`，挂载数为 0
- [x] 符号链接目标在允许根之外时返回 `MW-RT-007`，挂载数为 0，允许根之外没有新文件
- [x] 能力关闭时返回 `MW-RT-001`，挂载数为 0
- [x] 提交前取消返回 `MW-RT-004`，挂载数为 0

**判据规范（非计数正文）:** 依据 `EX-01`（G-03 门族型验收）逐条枚举 11 项独立谓词，保留既有历史复选框与发布证据不变：

| # | 独立谓词 | 对应历史条目 | 可复制执行的具名命令 |
|---|---|---|---|
| 1 | 允许根之内的绝对路径形成 `1` 条挂载记录 | AC #1 | `source .env.test && cargo nextest run -p midway-runtime --test runtime_mount -E 'test(=absolute_path_inside_root_records_one_and_zero_syscalls)'` |
| 2 | 同一允许根挂载调用的 `mount_syscalls()` 为 `0` | AC #2 | `source .env.test && cargo nextest run -p midway-runtime --test runtime_mount -E 'test(=absolute_path_inside_root_records_one_and_zero_syscalls)'` |
| 3 | 含 `..` 并逃出允许根的路径返回 `MW-RT-007` | AC #3 | `source .env.test && cargo nextest run -p midway-runtime --test runtime_mount -E 'test(=parent_dir_escape_returns_mw_rt_007)'` |
| 4 | 含 `..` 逃逸拒绝后 `mount_count()` 为 `0` | AC #3 | `source .env.test && cargo nextest run -p midway-runtime --test runtime_mount -E 'test(=parent_dir_escape_returns_mw_rt_007)'` |
| 5 | 符号链接目标在允许根之外时返回 `MW-RT-007` | AC #4 | `source .env.test && cargo nextest run -p midway-runtime --test runtime_mount -E 'test(=symlink_outside_root_returns_mw_rt_007)'` |
| 6 | 符号链接逃逸拒绝后 `mount_count()` 为 `0` | AC #4 | `source .env.test && cargo nextest run -p midway-runtime --test runtime_mount -E 'test(=symlink_outside_root_returns_mw_rt_007)'` |
| 7 | 符号链接逃逸拒绝后允许根之外目录前后条目一致（无新文件） | AC #4 | `source .env.test && cargo nextest run -p midway-runtime --test runtime_mount -E 'test(=symlink_outside_root_returns_mw_rt_007)'` |
| 8 | 挂载能力关闭时返回 `MW-RT-001` | AC #5 | `source .env.test && cargo nextest run -p midway-runtime --test runtime_mount -E 'test(=capability_off_returns_mw_rt_001)'` |
| 9 | 挂载能力关闭拒绝后 `mount_count()` 为 `0` | AC #5 | `source .env.test && cargo nextest run -p midway-runtime --test runtime_mount -E 'test(=capability_off_returns_mw_rt_001)'` |
| 10 | 提交前取消时 `mount` 返回 `MW-RT-004` | AC #6 | `source .env.test && cargo nextest run -p midway-runtime --test runtime_mount -E 'test(=cancel_before_commit_returns_mw_rt_004)'` |
| 11 | 提交前取消拒绝后 `mount_count()` 为 `0` | AC #6 | `source .env.test && cargo nextest run -p midway-runtime --test runtime_mount -E 'test(=cancel_before_commit_returns_mw_rt_004)'` |

**Verification:**

- [x] `[local:macos] source .env.test && cargo nextest run -p midway-runtime --test runtime_mount` (new)。`2026-12-16 01:45:24 UTC`，5/5 PASS，run `1bea8bc6-c7db-4cef-aae7-b9510108e8d6`

**Full-suite trigger:** `T-1: 修改契约 crate 并新增 MW-RT-007`

**Dependencies:** `RT-04`

**Implementation write set:** `crates/midway-runtime/src/mount/mod.rs`、`crates/midway-runtime/src/lib.rs`、`crates/midway-runtime/src/fake/mod.rs`、`crates/midway-runtime/src/contract/mod.rs`（mount 能力位必须落在既有 `RuntimeCaps`，因此本卡增列该文件）、`crates/midway-core/src/error/catalog.rs`、`crates/midway-core/tests/error_catalog.rs`（既有 `exact` 锁定码表，同卡放行 `MW-RT-007`）、`crates/midway-runtime/tests/runtime_mount.rs`、`docs/error-codes.md`、`docs/development/architecture.md`、`tests/INDEX.md`、本文件、`docs/development/plan/plan-status.md`、`docs/development/plan/plan-long.md`（只同步状态计数，不计入落点）、`README.md`（只同步当前版本例句，不计入落点，不在被审写集内）、根 `Cargo.toml`（C 组权威版本）、`Cargo.lock`（只由 `cargo` 刷新，不手改）

**Release write set:** Inherited

**Files likely touched:** 同上

**Docs and compatibility impact:** `docs/error-codes.md` 增加 `MW-RT-007`。`docs/development/architecture.md` 运行时节写明挂载判定不调用 mount，退出码 `30` 行更新为 `MW-RT-001` 至 `MW-RT-007`。`tests/INDEX.md` 为 `runtime_mount` 登记三行：`lexical` 为三端，`symlink` 为 `cfg(unix)` 与 `cfg(windows)` 各一条。mount 能力位加在既有 `RuntimeCaps`。无 CLI 与兼容矩阵变更。`architecture.md` 的工作区版本句与 `README.md` 的当前版本例句改为 `0.1.25`。`README.md` 不在被审写集内，本次只同步用户可见的版本例句，不新增落点。

**Rollback mode:** immutable-release。已发布的 tag 与 GitHub Release 保留。恢复方式是下一补丁。上一 tag 仍可运行。新错误码与类型只做加法。调用方留在上一补丁。旧二进制忽略 `resources.json`。

**Security and privacy:** 拒绝 `..` 与指向允许根之外的符号链接。测试在临时目录创建链接，结束后目录可删除。

**Estimated scope:** M

**Version increment:** patch（`0.1.24` → `0.1.25`）

**Release boundary:** independent

**C/D coverage from:** self

**Granularity:** `type=implementation; axis=允许根挂载判定; recovery=immutable-release 下一补丁，tag 与 Release 保留; complete=yes; self-contained=yes; AC=11/8@EX-01; VER=1/8; landing=4; prod-files=5; scope=M; platforms=linux,macos,windows; deps=RT-04; writeset=序列化于 RT-04; release=independent; split-from=N/A; exception=EX-01`

### Task RT-06: 宿主端口绑定

**Task type:** implementation

**Lifecycle / Acceptance:** done / complete

**Description:** 同一项目里，同一个宿主端口只能有一条绑定。端口 0 不创建绑定。假后端不打开套接字。

**Out of scope:**

- 真实监听与端口转发：尚未排期，重启条件见 `DEP-RC-04`
- 网络名：由 RT-07 承接

**Platform set:** linux, macos, windows。本地为 `[local:macos]`。

**Current evidence:**

| 事实 | 证据 |
|---|---|
| 同一项目首次绑非零端口提交 1 条绑定记录，不修改 `resources`、`probes_started` 且不打开套接字；不同项目同端口互不冲突 | `crates/midway-runtime/src/fake/mod.rs:285-305`、`crates/midway-runtime/src/port/mod.rs:59-85` |
| 同一项目同端口第二次绑定返回 `MW-RT-008`，不插入第二条 | `crates/midway-runtime/src/port/mod.rs:75-80`、`crates/midway-core/src/error/catalog.rs:67` |
| 端口 0 返回 `MW-RT-009`，不写入绑定记录 | `crates/midway-runtime/src/port/mod.rs:72-74`、`crates/midway-core/src/error/catalog.rs:68` |
| 能力关闭先于取消与端口校验，返回 `MW-RT-001` | `crates/midway-runtime/src/port/mod.rs:66-68`、`crates/midway-core/src/error/catalog.rs:60` |
| 提交前取消先于端口 0 与冲突校验，返回 `MW-RT-004` | `crates/midway-runtime/src/port/mod.rs:69-71`、`crates/midway-core/src/error/catalog.rs:63` |
| port 能力位与既有能力位互相保留 | `crates/midway-runtime/src/contract/mod.rs:62-118` |
| 本地验收 | `2026-12-16 02:11:40 UTC`，`[local:macos]`。`source .env.test && cargo nextest run -p midway-runtime --test runtime_port`：4/4 PASS，run `905abf6e-091f-411c-9430-3982275583bc`。`error_catalog` 6/6 PASS，run `9858952a-65a2-4182-9633-40a5df8c9f87`。零命中守卫输出 `OK: zero hits`。`cargo +nightly fmt --all --check` 与 `cargo clippy --all-targets --all-features -- -D warnings` exit 0。工作区版本仍是 `0.1.25` |
| 卡级 ER-05 | `2026-12-16 02:25:06 UTC` 登记。OpenCode 与 Hermes 的仓库外报告首行都是 `VERDICT: PASS`，P0、P1、P2 都是 0。被审计划摘要 `62c496ffdd0caa35b9ede3ae40b9b49c9b9f915447ab05d8f02cd73d7f720205`。该结论不覆盖本行，也不覆盖 `0.1.26` |
| C 组 ① | `2026-12-16 02:23:20 UTC`，`[local:macos]`。bump 前、版本仍是 `0.1.25`。`source .env.test && cargo nextest run --no-tests fail -p midway --test version_surface_sync`：4/4 PASS，run `3f3c0ad8-5831-49de-9f67-349c6152d869` |
| 版本 bump | `2026-12-16 02:25:06 UTC` 将根 `Cargo.toml` 的 `workspace.package.version` 改为 `0.1.26`。`README.md` 与 `architecture.md` 的版本句同步。`cargo build`（`02:23:38 UTC`）刷新 `Cargo.lock`。C 组 ④ 至 ⑥ 见下列行。C 组 ⑦–⑨ 已完成：`LOCAL_SHA` = `REMOTE_SHA` = `cd9b5f6be7cde41964254f185285cec04864f630c89bea5f1749316673c888ad`（C 组 ⑧ 全量树清单 `entries=135`，两端 SHA-256 同为 `1b1bce10decce15b2f3a9b4688f345ee915c9d96f45d6ef8be4fb2356b957e83`），`v0.1.26` 已推送并创建 Release，`publishedAt` `2026-12-16T02:28:20Z`。D 组见下列两行 |
| C 组 ④ fmt | `2026-12-16 02:23:38 UTC`，`[local:macos]`。`cargo +nightly fmt --all --check` exit 0 |
| C 组 ④ clippy | `2026-12-16 02:23:40 UTC`，`[local:macos]`。`cargo clippy --all-targets --all-features -- -D warnings` exit 0 |
| C 组 ④ 全量 | `2026-12-16 02:24:51 UTC`，`[local:macos]`。`source .env.test && cargo nextest run --all --no-fail-fast --retries 2`：125/125 PASS（2 slow），run `de755495-1644-48e9-87fb-796f983bc466` |
| C 组 ⑤ | `2026-12-16 02:24:51 UTC`，`[local:macos]`。`cargo build --release` exit 0 |
| C 组 ⑥ | `2026-12-16 02:24:52 UTC`，`[local:macos]`。隔离临时前缀 `cargo install --path crates/midway-cli --locked`。`midway --version` 打印 `midway 0.1.26`。`midway version --json` 的 `data.version` 为 `"0.1.26"` |
| D 组 `ci.yml` | `2026-12-16 02:32:09 UTC` 核对。run `49701678587`，`event=push`，`headBranch=main`，`headSha=cd9b5f6be7cde41964254f185285cec04864f630c89bea5f1749316673c888ad`，conclusion `success`。`fmt-clippy` `153100288768`；`test (ubuntu-latest)` `153100288685`；`test (macos-latest)` `153100288760`；`test (windows-latest)` `153100288908`；`idle-budget (ubuntu-latest)` `153100288440`；`idle-budget (macos-latest)` `153100288824`；`idle-budget (windows-latest)` `153100289017`；`idle-summary` `153102124543`。均为 success |
| D 组 `release.yml` | 同一核对。run `49701805375`，`event=push`，`headBranch=v0.1.26`，同一 `headSha`，conclusion `success`。`release (ubuntu-latest, x86_64-unknown-linux-gnu, tar.gz)` `153100709071`；`release (macos-latest, aarch64-apple-darwin, tar.gz)` `153100709168`；`release (windows-latest, x86_64-pc-windows-msvc, zip)` `153100708592`；`verify-release (ubuntu-latest, x86_64-unknown-linux-gnu, tar.gz)` `153101712686`；`verify-release (macos-latest, aarch64-apple-darwin, tar.gz)` `153101712688`；`verify-release (windows-latest, x86_64-pc-windows-msvc, zip)` `153101712801`。均为 success |

**Acceptance criteria:**

- [x] 同一项目同一端口的第二次绑定返回 `MW-RT-008`，绑定数为 1
- [x] 端口 0 返回 `MW-RT-009`，绑定数为 0
- [x] 能力关闭时返回 `MW-RT-001`，绑定数为 0
- [x] 提交前取消返回 `MW-RT-004`，绑定数为 0

**Verification:**

- [x] `[local:macos] source .env.test && cargo nextest run -p midway-runtime --test runtime_port` (new)。`2026-12-16 02:11:40 UTC`，4/4 PASS，run `905abf6e-091f-411c-9430-3982275583bc`

**Full-suite trigger:** `T-1: 修改契约 crate 并新增 MW-RT-008、MW-RT-009`

**Dependencies:** `RT-05`

**Implementation write set:** `crates/midway-runtime/src/port/mod.rs`、`crates/midway-runtime/src/lib.rs`、`crates/midway-runtime/src/fake/mod.rs`、`crates/midway-runtime/src/contract/mod.rs`（port 能力位必须落在既有 `RuntimeCaps`，因此本卡增列该文件）、`crates/midway-core/src/error/catalog.rs`、`crates/midway-core/tests/error_catalog.rs`（既有 `exact` 锁定码表，同卡放行 `MW-RT-008` 与 `MW-RT-009`）、`crates/midway-runtime/tests/runtime_port.rs`、`docs/error-codes.md`、`docs/development/architecture.md`、`tests/INDEX.md`、本文件、`docs/development/plan/plan-status.md`、`docs/development/plan/plan-long.md`（只同步状态计数，不计入落点）、`README.md`（C 组同步当前版本例句，不计入落点，不在被审写集内）、根 `Cargo.toml`（C 组权威版本）、`Cargo.lock`（只由 `cargo` 刷新，不手改）

**Release write set:** Inherited

**Files likely touched:** 同上

**Docs and compatibility impact:** `docs/error-codes.md` 增加 `MW-RT-008` 与 `MW-RT-009`。`docs/development/architecture.md` 运行时节写明不打开套接字，退出码 `30` 行更新为 `MW-RT-001` 至 `MW-RT-009`。`tests/INDEX.md` 增加 `runtime_port`。port 能力位加在既有 `RuntimeCaps`。无 CLI 与兼容矩阵变更。`architecture.md` 的工作区版本句与 `README.md` 的当前版本例句改为 `0.1.26`。`README.md` 不在被审写集内，本次只同步用户可见的版本例句，不新增落点。

**Rollback mode:** immutable-release。已发布的 tag 与 GitHub Release 保留。恢复方式是下一补丁。上一 tag 仍可运行。新错误码与类型只做加法。调用方留在上一补丁。旧二进制忽略 `resources.json`。

**Estimated scope:** M

**Version increment:** patch（`0.1.25` → `0.1.26`）

**Release boundary:** independent

**C/D coverage from:** self

**Granularity:** `type=implementation; axis=宿主端口绑定; recovery=immutable-release 下一补丁，tag 与 Release 保留; complete=yes; self-contained=yes; AC=8/8; VER=1/8; landing=4; prod-files=5; scope=M; platforms=linux,macos,windows; deps=RT-05; writeset=序列化于 RT-05; release=independent; split-from=N/A; exception=N/A`

### Task RT-07: 项目网络名

**Task type:** implementation

**Lifecycle / Acceptance:** done / complete

**Description:** 一个项目内，网络名只能保留一次。空名称不创建记录。假后端不创建网桥。

**Out of scope:**

- DNS、子网与网桥：尚未排期，重启条件见 `DEP-RC-04`
- 端口：由 RT-06 承接，本卡不改端口模块

**Platform set:** linux, macos, windows。本地为 `[local:macos]`。

**Current evidence:**

| 事实 | 证据 |
|---|---|
| 同一项目首次保留非空网络名提交 1 条记录，不创建网桥且不修改 `resources` 或 `probes_started`；不同项目同名互不冲突 | `crates/midway-runtime/src/fake/mod.rs:261-281`、`crates/midway-runtime/src/network/mod.rs:53-79` |
| 同一项目同名第二次保留返回 `MW-RT-010`，不插入第二条 | `crates/midway-runtime/src/network/mod.rs:69-74`、`crates/midway-core/src/error/catalog.rs:69` |
| 空名或纯空白名返回 `MW-RT-010`，不写入记录 | `crates/midway-runtime/src/network/mod.rs:66-68`、`crates/midway-core/src/error/catalog.rs:69` |
| 能力关闭先于取消与空名校验，返回 `MW-RT-001` | `crates/midway-runtime/src/network/mod.rs:60-62`、`crates/midway-core/src/error/catalog.rs:60` |
| 提交前取消先于空名与冲突校验，返回 `MW-RT-004` | `crates/midway-runtime/src/network/mod.rs:63-65`、`crates/midway-core/src/error/catalog.rs:63` |
| network 能力位与既有能力位互相保留 | `crates/midway-runtime/src/contract/mod.rs:62-129` |
| 本地验收 | `2026-12-16 02:32:09 UTC`，`[local:macos]`。`source .env.test && cargo nextest run -p midway-runtime --test runtime_network`：4/4 PASS（`02:31:44 UTC`），run `dc34594f-7c15-4e25-bb10-ddbce0e1322b`。`error_catalog` 6/6 PASS，run `075c7483-a8f7-4c17-b927-7489af789805`。零命中守卫输出 `OK: zero hits`。`cargo +nightly fmt --all --check` 与 `cargo clippy --all-targets --all-features -- -D warnings` exit 0。工作区版本仍是 `0.1.26` |
| 卡级 ER-05 | `2026-12-16 02:46:34 UTC` 登记。OpenCode 与 Hermes 的仓库外报告首行都是 `VERDICT: PASS`，P0、P1、P2 都是 0。被审计划摘要 `932b21a07a2fb7b8b1b05feab66eeaadfef4530743e39539107685bd0aa2c6c5`。该结论不覆盖本行，也不覆盖 `0.1.27` |
| C 组 ① | `2026-12-16 02:44:32 UTC`，`[local:macos]`。bump 前、版本仍是 `0.1.26`。`source .env.test && cargo nextest run --no-tests fail -p midway --test version_surface_sync`：4/4 PASS，run `e1f38a04-a91f-4898-82c6-66ce39962b15` |
| 版本 bump | `2026-12-16 02:46:34 UTC` 将根 `Cargo.toml` 的 `workspace.package.version` 改为 `0.1.27`。`README.md` 与 `architecture.md` 的版本句同步。`cargo build`（`02:44:58 UTC`）刷新 `Cargo.lock`。C 组 ④ 至 ⑥ 见下列行。C 组 ⑦–⑨ 已完成：`LOCAL_SHA` = `REMOTE_SHA` = `84128290c09ccb92add48bc12bd15ab2ed4a9b15a35cfd57fd07da4c67d43800`（C 组 ⑧ 全量树清单 `entries=138`，两端 SHA-256 同为 `f2db62629c0cd26791cf4b2c90f902fe3a492b19072addeed38d5273683349fd`），`v0.1.27` 已推送并创建 Release，`publishedAt` `2026-12-16T02:49:36Z`。D 组见下列两行 |
| C 组 ④ fmt | `2026-12-16 02:44:58 UTC`，`[local:macos]`。`cargo +nightly fmt --all --check` exit 0 |
| C 组 ④ clippy | `2026-12-16 02:45:02 UTC`，`[local:macos]`。`cargo clippy --all-targets --all-features -- -D warnings` exit 0 |
| C 组 ④ 全量 | `2026-12-16 02:46:20 UTC`，`[local:macos]`。`source .env.test && cargo nextest run --all --no-fail-fast --retries 2`：129/129 PASS（2 slow），run `24b22446-41d0-4c56-8148-a977a1182719` |
| C 组 ⑤ | `2026-12-16 02:46:20 UTC`，`[local:macos]`。`cargo build --release` exit 0 |
| C 组 ⑥ | `2026-12-16 02:46:23 UTC`，`[local:macos]`。隔离临时前缀 `cargo install --path crates/midway-cli --locked`。`midway --version` 打印 `midway 0.1.27`。`midway version --json` 的 `data.version` 为 `"0.1.27"` |
| D 组 `ci.yml` | `2026-12-16 02:55:57 UTC` 核对。run `49704564824`，`event=push`，`headBranch=main`，`headSha=84128290c09ccb92add48bc12bd15ab2ed4a9b15a35cfd57fd07da4c67d43800`，conclusion `success`。`fmt-clippy` `153109881249`；`test (ubuntu-latest)` `153109881158`；`test (macos-latest)` `153109881138`；`test (windows-latest)` `153109881589`；`idle-budget (ubuntu-latest)` `153109881182`；`idle-budget (macos-latest)` `153109880913`；`idle-budget (windows-latest)` `153109881321`；`idle-summary` `153111551223`。均为 success |
| D 组 `release.yml` | 同一核对。run `49704816543`，`event=push`，`headBranch=v0.1.27`，同一 `headSha`，conclusion `success`。`release (ubuntu-latest, x86_64-unknown-linux-gnu, tar.gz)` `153110729195`；`release (macos-latest, aarch64-apple-darwin, tar.gz)` `153110728807`；`release (windows-latest, x86_64-pc-windows-msvc, zip)` `153110729041`；`verify-release (ubuntu-latest, x86_64-unknown-linux-gnu, tar.gz)` `153111895796`；`verify-release (macos-latest, aarch64-apple-darwin, tar.gz)` `153111895790`；`verify-release (windows-latest, x86_64-pc-windows-msvc, zip)` `153111895893`。均为 success |

**Acceptance criteria:**

- [x] 同一项目同名第二次保留返回 `MW-RT-010`，记录数为 1
- [x] 空名称返回 `MW-RT-010`，记录数为 0
- [x] 能力关闭时返回 `MW-RT-001`，记录数为 0
- [x] 提交前取消返回 `MW-RT-004`，记录数为 0

**Verification:**

- [x] `[local:macos] source .env.test && cargo nextest run -p midway-runtime --test runtime_network` (new)。`2026-12-16 02:31:44 UTC`，4/4 PASS，run `dc34594f-7c15-4e25-bb10-ddbce0e1322b`

**Full-suite trigger:** `T-1: 修改契约 crate 并新增 MW-RT-010`

**Dependencies:** `RT-06`

**Implementation write set:** `crates/midway-runtime/src/network/mod.rs`、`crates/midway-runtime/src/lib.rs`、`crates/midway-runtime/src/fake/mod.rs`、`crates/midway-runtime/src/contract/mod.rs`（network 能力位必须落在既有 `RuntimeCaps`，因此本卡增列该文件）、`crates/midway-core/src/error/catalog.rs`、`crates/midway-core/tests/error_catalog.rs`（既有 `exact` 锁定码表，同卡放行 `MW-RT-010`）、`crates/midway-runtime/tests/runtime_network.rs`、`docs/error-codes.md`、`docs/development/architecture.md`、`tests/INDEX.md`、本文件、`docs/development/plan/plan-status.md`、`docs/development/plan/plan-long.md`（只同步状态计数，不计入落点）、`README.md`（C 组同步当前版本例句，不计入落点，不在被审写集内）、根 `Cargo.toml`（C 组权威版本）、`Cargo.lock`（只由 `cargo` 刷新，不手改）

**Release write set:** Inherited

**Files likely touched:** 同上

**Docs and compatibility impact:** `docs/error-codes.md` 增加 `MW-RT-010`。`docs/development/architecture.md` 运行时节写明不创建网桥，退出码 `30` 行更新为 `MW-RT-001` 至 `MW-RT-010`。`tests/INDEX.md` 增加 `runtime_network`。network 能力位加在既有 `RuntimeCaps`。无 CLI 与兼容矩阵变更。`architecture.md` 的工作区版本句与 `README.md` 的当前版本例句改为 `0.1.27`。`README.md` 不在被审写集内，本次只同步用户可见的版本例句，不新增落点。

**Rollback mode:** immutable-release。已发布的 tag 与 GitHub Release 保留。恢复方式是下一补丁。上一 tag 仍可运行。新错误码与类型只做加法。调用方留在上一补丁。旧二进制忽略 `resources.json`。

**Estimated scope:** M

**Version increment:** patch（`0.1.26` → `0.1.27`）

**Release boundary:** independent

**C/D coverage from:** self

**Granularity:** `type=implementation; axis=项目网络名; recovery=immutable-release 下一补丁，tag 与 Release 保留; complete=yes; self-contained=yes; AC=8/8; VER=1/8; landing=4; prod-files=5; scope=M; platforms=linux,macos,windows; deps=RT-06; writeset=序列化于 RT-06; release=independent; split-from=N/A; exception=N/A`

### Task RT-08: 有界容器日志

**Task type:** implementation

**Lifecycle / Acceptance:** done / complete

**Description:** 假日志最多保留 256 条。第 257 条使订阅端得到一次滞后，而不是继续增长。超长单条被拒绝。

**Out of scope:**

- 把容器日志放进 daemon 的 256 事件环：永久非目标，两条环的容量各自独立
- 真实容器标准输出：尚未排期，重启条件见 `DEP-RC-04`

**Platform set:** linux, macos, windows。本地为 `[local:macos]`。

**Current evidence:**

| 事实 | 证据 |
|---|---|
| daemon 事件环容量 256，与容器日志无关 | `crates/midway-daemon/src/events.rs:16` |
| 写入 257 条 1 字节日志后保留不超过 256 条，覆盖淘汰使同一订阅端读到一次滞后，不修改 `resources` 或 `probes_started` | `crates/midway-runtime/src/fake/mod.rs:207-229`、`crates/midway-runtime/src/logs/mod.rs:121-160` |
| 单条超过 16384 字节返回 `MW-RT-011`，保留条数不变 | `crates/midway-runtime/src/logs/mod.rs:117-119`、`crates/midway-core/src/error/catalog.rs:70` |
| 能力关闭先于取消与长度检查，返回 `MW-RT-001`，保留数为 0 | `crates/midway-runtime/src/logs/mod.rs:111-113`、`crates/midway-core/src/error/catalog.rs:60` |
| 提交前取消先于长度检查，返回 `MW-RT-004`，保留条数不变 | `crates/midway-runtime/src/logs/mod.rs:114-116`、`crates/midway-core/src/error/catalog.rs:63` |
| logs 能力位与既有能力位互相保留 | `crates/midway-runtime/src/contract/mod.rs:62-140` |
| 本地验收 | `2026-12-16 02:55:57 UTC`，`[local:macos]`。`source .env.test && cargo nextest run -p midway-runtime --test runtime_logs`：4/4 PASS（`02:54:06 UTC`，run `b668798e-0007-4b2e-b0f3-f5668d519d41`）。`error_catalog` 6/6 PASS（run `e6f6b908-4e62-461b-a689-18d5b21fc4b4`）。零命中守卫输出 `OK: zero hits`，源码无禁止构造检查输出 `OK: zero forbidden constructs in core/runtime src`。`cargo +nightly fmt --all --check` 与 `cargo clippy --all-targets --all-features -- -D warnings` exit 0。工作区版本仍是 `0.1.27` |
| 卡级 ER-05 r2 | `2026-12-16 03:30:28 UTC` 登记。OpenCode 与 Hermes 的仓库外 r2 报告首行都是 `VERDICT: PASS`，P0、P1、P2 都是 0。被审计划摘要 `461ba368bf0a11c3ad2b2528b7dc8445aebf00bfb04e2f3ce285875e0498d6c6`。该结论不覆盖本行，也不覆盖 `0.1.28` |
| C 组 ① | `2026-12-16 03:28:40 UTC`，`[local:macos]`。bump 前、版本仍是 `0.1.27`。`source .env.test && cargo nextest run --no-tests fail -p midway --test version_surface_sync`：4/4 PASS，run `57c78560-1334-43fb-951b-74068f37b4e3` |
| 版本 bump | `2026-12-16 03:30:28 UTC` 将根 `Cargo.toml` 的 `workspace.package.version` 改为 `0.1.28`。`README.md` 与 `architecture.md` 的版本句同步。`cargo build`（`03:29:00 UTC`）刷新 `Cargo.lock`。C 组 ④ 至 ⑥ 见下列行。C 组 ⑦–⑨ 已完成：`LOCAL_SHA` = `REMOTE_SHA` = `9dbfc2696f445083dc295a2c49194a547d7733b4ae659285035803584c985cc8`（C 组 ⑧ 全量树清单 `entries=141`，两端 SHA-256 同为 `411e40b295b2e88612dcda76f4f06de71910e29167216b43f2abecfe35434d7f`），`v0.1.28` 已推送并创建 Release，`publishedAt` `2026-12-16T03:33:50Z`。D 组见下列两行 |
| C 组 ④ fmt | `2026-12-16 03:29:00 UTC`，`[local:macos]`。`cargo +nightly fmt --all --check` exit 0 |
| C 组 ④ clippy | `2026-12-16 03:29:04 UTC`，`[local:macos]`。`cargo clippy --all-targets --all-features -- -D warnings` exit 0 |
| C 组 ④ 全量 | `2026-12-16 03:30:24 UTC`，`[local:macos]`。`source .env.test && cargo nextest run --all --no-fail-fast --retries 2`：133/133 PASS（2 slow），run `ca65ae18-cabc-403d-8ffa-4213ca201703` |
| C 组 ⑤ | `2026-12-16 03:30:24 UTC`，`[local:macos]`。`cargo build --release` exit 0 |
| C 组 ⑥ | `2026-12-16 03:30:28 UTC`，`[local:macos]`。隔离临时前缀 `cargo install --path crates/midway-cli --locked`。`midway --version` 打印 `midway 0.1.28`。`midway version --json` 的 `data.version` 为 `"0.1.28"` |
| D 组 `ci.yml` | `2026-12-16 03:46:29 UTC` 核对。run `49710907096`，`event=push`，`headBranch=main`，`headSha=9dbfc2696f445083dc295a2c49194a547d7733b4ae659285035803584c985cc8`，conclusion `success`。`fmt-clippy` `153130940835`；`test (ubuntu-latest)` `153130940690`；`test (macos-latest)` `153130941699`；`test (windows-latest)` `153130940685`；`idle-budget (ubuntu-latest)` `153130940937`；`idle-budget (macos-latest)` `153130940496`；`idle-budget (windows-latest)` `153130940839`；`idle-summary` `153132836596`。均为 success |
| D 组 `release.yml` | 同一核对。run `49711037718`，`event=push`，`headBranch=v0.1.28`，同一 `headSha`，conclusion `success`。`release (ubuntu-latest, x86_64-unknown-linux-gnu, tar.gz)` `153131370406`；`release (macos-latest, aarch64-apple-darwin, tar.gz)` `153131370678`；`release (windows-latest, x86_64-pc-windows-msvc, zip)` `153131370791`；`verify-release (ubuntu-latest, x86_64-unknown-linux-gnu, tar.gz)` `153134159616`；`verify-release (macos-latest, aarch64-apple-darwin, tar.gz)` `153134159625`；`verify-release (windows-latest, x86_64-pc-windows-msvc, zip)` `153134159540`。均为 success |

**Acceptance criteria:**

- [x] 写入 257 条 1 字节日志后，保留条数不超过 256
- [x] 同一订阅读到一次滞后
- [x] 单条长度大于 16384 时返回 `MW-RT-011`，保留条数与调用前相同
- [x] 能力关闭时返回 `MW-RT-001`，保留条数为 0
- [x] 提交前取消返回 `MW-RT-004`，保留条数与调用前相同

**Verification:**

- [x] `[local:macos] source .env.test && cargo nextest run -p midway-runtime --test runtime_logs` (new)。`2026-12-16 02:54:06 UTC`，4/4 PASS，run `b668798e-0007-4b2e-b0f3-f5668d519d41`

**Full-suite trigger:** `T-1: 修改契约 crate 并新增 MW-RT-011`

**Dependencies:** `RT-07`

**Implementation write set:** `crates/midway-runtime/src/logs/mod.rs`、`crates/midway-runtime/src/lib.rs`、`crates/midway-runtime/src/fake/mod.rs`、`crates/midway-runtime/src/contract/mod.rs`（logs 能力位必须落在既有 `RuntimeCaps`，因此本卡增列该文件）、`crates/midway-core/src/error/catalog.rs`、`crates/midway-core/tests/error_catalog.rs`（既有 `exact` 锁定码表，同卡放行 `MW-RT-011`）、`crates/midway-runtime/tests/runtime_logs.rs`、`docs/error-codes.md`、`docs/development/architecture.md`、`tests/INDEX.md`、本文件、`docs/development/plan/plan-status.md`、`docs/development/plan/plan-long.md`（只同步状态计数，不计入落点）、`README.md`（C 组同步当前版本例句，不计入落点，不在被审写集内）、根 `Cargo.toml`（C 组权威版本）、`Cargo.lock`（只由 `cargo` 刷新，不手改）

**Release write set:** Inherited

**Files likely touched:** 同上

**Docs and compatibility impact:** `docs/error-codes.md` 增加 `MW-RT-011`。架构节写明 256 条与 16384 字节，并写明这不是 daemon 事件环，退出码 `30` 行更新为 `MW-RT-001` 至 `MW-RT-011`。`tests/INDEX.md` 增加 `runtime_logs`。logs 能力位加在既有 `RuntimeCaps`。无 CLI 与兼容矩阵变更。

**Rollback mode:** immutable-release。已发布的 tag 与 GitHub Release 保留。恢复方式是下一补丁。上一 tag 仍可运行。新错误码与类型只做加法。调用方留在上一补丁。旧二进制忽略 `resources.json`。

**Performance budget:** 保留上限 256 乘 16384 字节，即 4 MiB。测试使用 1 字节条目，不分配 4 MiB。

**Estimated scope:** M

**Version increment:** patch（`0.1.27` → `0.1.28`）

**Release boundary:** independent

**C/D coverage from:** self

**Granularity:** `type=implementation; axis=有界容器日志; recovery=immutable-release 下一补丁，tag 与 Release 保留; complete=yes; self-contained=yes; AC=8/8; VER=1/8; landing=4; prod-files=5; scope=M; platforms=linux,macos,windows; deps=RT-07; writeset=序列化于 RT-07; release=independent; split-from=N/A; exception=N/A`

### Task RT-09: 单条资源采样

**Task type:** implementation

**Lifecycle / Acceptance:** done / complete

**Description:** 假采样只保留最新的一条 CPU 与内存快照，不保留历史序列。

**Out of scope:**

- 时间序列与图表：尚未排期，重启条件是 GUI 计划需要历史
- 读取真实 cgroup：尚未排期，重启条件见 `DEP-RC-04`

**Platform set:** linux, macos, windows。本地为 `[local:macos]`。

**Current evidence:**

| 事实 | 证据 |
|---|---|
| 连续两次采样仅保留第二次数值，条数为 1，不读取宿主 cgroup 或 `/proc` 且不修改 `resources` 或 `probes_started` | `crates/midway-runtime/src/fake/mod.rs:384-409`、`crates/midway-runtime/src/stats/mod.rs:37-49` |
| 能力关闭返回 `MW-RT-001`，条数为 0 | `crates/midway-runtime/src/stats/mod.rs:24-44`、`crates/midway-runtime/src/contract/mod.rs:62-151`、`crates/midway-core/src/error/catalog.rs:60` |
| 本地验收 | `2026-12-16 03:46:29 UTC`，`[local:macos]`。`source .env.test && cargo nextest run -p midway-runtime --test runtime_stats`：2/2 PASS（`03:36:17 UTC`，run `36a1f46a-64d7-4cbe-ad00-5b1836c757e6`）。零命中守卫输出 `OK: zero hits`，源码无禁止构造检查输出 `OK: zero forbidden constructs in core/runtime src`。`cargo +nightly fmt --all --check` 与 `cargo clippy --all-targets --all-features -- -D warnings` exit 0。工作区版本当时仍是 `0.1.28` |
| 卡级 ER-05 r2 | `2026-12-16 04:20:51 UTC` 登记。OpenCode 与 Hermes 的仓库外 r2 报告首行都是 `VERDICT: PASS`，P0、P1、P2 都是 0。被审计划摘要 `5807ddd2104b8001c469d6de20c45606cd4d9b562de7889d44113d100cfc102e`。该结论不覆盖本行，也不覆盖 `0.1.29` |
| C 组 ① | `2026-12-16 04:19:08 UTC`，`[local:macos]`。bump 前、版本仍是 `0.1.28`。`source .env.test && cargo nextest run --show-progress=none --test version_surface_sync`：4/4 PASS，run `bca25ac6-0507-4d2e-b0bc-da88c02fbdd0` |
| 版本 bump | `2026-12-16 04:20:51 UTC` 将根 `Cargo.toml` 的 `workspace.package.version` 改为 `0.1.29`。`README.md` 与 `architecture.md` 的版本句同步。`cargo build`（`04:19:34 UTC`）刷新 `Cargo.lock`。C 组 ④ 至 ⑥ 见下列行。C 组 ⑦–⑨ 已完成：`LOCAL_SHA` = `REMOTE_SHA` = `bf9a2dacbc1fa1f09b2c17e0b2ef78997b23b4366976f5723c3f5b46aae679ce`（C 组 ⑧ 全量树清单 `entries=144`，两端 SHA-256 同为 `7607b976f7012f2856ffa3b88885c8c17938b4b01697c2a16fa104701ec9b3a6`），`v0.1.29` 已推送并创建 Release，`publishedAt` `2026-12-16T04:23:49Z`。D 组见下列两行 |
| C 组 ④ fmt | `2026-12-16 04:19:34 UTC`，`[local:macos]`。`cargo +nightly fmt --all --check` exit 0 |
| C 组 ④ clippy | `2026-12-16 04:19:36 UTC`，`[local:macos]`。`cargo clippy --all-targets --all-features -- -D warnings` exit 0 |
| C 组 ④ 全量 | `2026-12-16 04:20:48 UTC`，`[local:macos]`。`source .env.test && cargo nextest run --all --no-fail-fast --retries 2`：135/135 PASS（2 slow），run `61bdc1dd-e818-4a32-b75d-b51c5a92a542` |
| C 组 ⑤ | `2026-12-16 04:20:48 UTC`，`[local:macos]`。`cargo build --release` exit 0 |
| C 组 ⑥ | `2026-12-16 04:20:51 UTC`，`[local:macos]`。隔离临时前缀 `cargo install --path crates/midway-cli --locked`。`midway --version` 打印 `midway 0.1.29`。`midway version --json` 的 `data.version` 为 `"0.1.29"` |
| D 组 `ci.yml` | `2026-12-16 04:31:36 UTC` 核对。run `49717778844`，`event=push`，`headBranch=main`，`headSha=bf9a2dacbc1fa1f09b2c17e0b2ef78997b23b4366976f5723c3f5b46aae679ce`，conclusion `success`。`fmt-clippy` `153153632262`；`test (ubuntu-latest)` `153153632365`；`test (macos-latest)` `153153632214`；`test (windows-latest)` `153153631831`；`idle-budget (ubuntu-latest)` `153153632448`；`idle-budget (macos-latest)` `153153632318`；`idle-budget (windows-latest)` `153153632271`；`idle-summary` `153155494326`。均为 success |
| D 组 `release.yml` | 同一核对。run `49717893871`，`event=push`，`headBranch=v0.1.29`，同一 `headSha`，conclusion `success`。`release (ubuntu-latest, x86_64-unknown-linux-gnu, tar.gz)` `153154009197`；`release (macos-latest, aarch64-apple-darwin, tar.gz)` `153154009354`；`release (windows-latest, x86_64-pc-windows-msvc, zip)` `153154009314`；`verify-release (ubuntu-latest, x86_64-unknown-linux-gnu, tar.gz)` `153156929185`；`verify-release (macos-latest, aarch64-apple-darwin, tar.gz)` `153156929151`；`verify-release (windows-latest, x86_64-pc-windows-msvc, zip)` `153156929096`。均为 success |

**Acceptance criteria:**

- [x] 连续两次采样后，读取结果只有第二次的数值，条数为 1
- [x] 能力关闭时返回 `MW-RT-001`，条数为 0

**Verification:**

- [x] `[local:macos] source .env.test && cargo nextest run -p midway-runtime --test runtime_stats` (new)。`2026-12-16 03:36:17 UTC`，2/2 PASS，run `36a1f46a-64d7-4cbe-ad00-5b1836c757e6`

**Full-suite trigger:** `T-1: 修改契约 crate`

**Dependencies:** `RT-08`

**Implementation write set:** `crates/midway-runtime/src/stats/mod.rs`、`crates/midway-runtime/src/lib.rs`、`crates/midway-runtime/src/fake/mod.rs`、`crates/midway-runtime/src/contract/mod.rs`（stats 能力位必须落在既有 `RuntimeCaps`，因此本卡增列该文件）、`crates/midway-runtime/tests/runtime_stats.rs`、`docs/development/architecture.md`、`tests/INDEX.md`、本文件、`docs/development/plan/plan-status.md`、`docs/development/plan/plan-long.md`（只同步状态计数，不计入落点）、`README.md`（C 组同步当前版本例句，不计入落点，不在被审写集内）、根 `Cargo.toml`（C 组权威版本）、`Cargo.lock`（只由 `cargo` 刷新，不手改）

**Release write set:** Inherited

**Files likely touched:** 同上

**Docs and compatibility impact:** 架构节写明只保留最新一条。`tests/INDEX.md` 增加 `runtime_stats`。stats 能力位加在既有 `RuntimeCaps`。不新增错误码。`docs/error-codes.md` 与 `COMPOSE_COMPATIBILITY.md` 不改。无 CLI 文档。

**Rollback mode:** immutable-release。已发布的 tag 与 GitHub Release 保留。恢复方式是下一补丁。上一 tag 仍可运行。新错误码与类型只做加法。调用方留在上一补丁。旧二进制忽略 `resources.json`。

**Estimated scope:** M

**Version increment:** patch（`0.1.28` → `0.1.29`）

**Release boundary:** independent

**C/D coverage from:** self

**Granularity:** `type=implementation; axis=单条资源采样; recovery=immutable-release 下一补丁，tag 与 Release 保留; complete=yes; self-contained=yes; AC=4/8; VER=1/8; landing=3; prod-files=4; scope=M; platforms=linux,macos,windows; deps=RT-08; writeset=序列化于 RT-08; release=independent; split-from=N/A; exception=N/A`

### Task RT-10: 健康状态

**Task type:** implementation

**Lifecycle / Acceptance:** done / complete

**Description:** 假后端可以报告 `Healthy`，并且 `probes_started` 保持 0。本卡不执行探针命令。

**Out of scope:**

- 按 Compose `healthcheck` 启动进程：尚未排期，重启条件是 `DC-02` 的计划开工
- 把健康状态写进 IPC：由后续协议计划承接，本卡不改帧

**Platform set:** linux, macos, windows。本地为 `[local:macos]`。

**Current evidence:**

| 事实 | 证据 |
|---|---|
| 注入 `Healthy` 后读取结果为 `Healthy`，`probes_started` 保持 0 且不启动探针进程 | `crates/midway-runtime/src/fake/mod.rs:412-437`、`crates/midway-runtime/src/health/mod.rs:47-59` |
| 能力关闭返回 `MW-RT-001`，状态保持 `None` | `crates/midway-runtime/src/health/mod.rs:29-59`、`crates/midway-runtime/src/fake/mod.rs:412-437`、`crates/midway-core/src/error/catalog.rs:60` |
| 提交前取消返回 `MW-RT-004`，状态保持 `None` | `crates/midway-runtime/src/health/mod.rs:29-59`、`crates/midway-core/src/error/catalog.rs:63` |
| health 能力位与既有能力位互相保留 | `crates/midway-runtime/src/contract/mod.rs:62-163` |
| 本地验收 | `2026-12-16 04:31:36 UTC`，`[local:macos]`。`source .env.test && cargo nextest run -p midway-runtime --test runtime_health`：3/3 PASS（`04:28:06 UTC`，run `6f5ff454-76a3-4c64-8e95-5f61524acccb`）。零命中守卫输出 `OK: zero hits`，源码无禁止构造检查输出 `OK: zero forbidden constructs in core/runtime src`。`cargo +nightly fmt --all --check` 与 `cargo clippy --all-targets --all-features -- -D warnings` exit 0。工作区版本当时仍是 `0.1.29` |
| 卡级 ER-05 | `2026-12-16 04:44:39 UTC` 登记。OpenCode 与 Hermes 的仓库外 r1 报告首行都是 `VERDICT: PASS`，P0、P1、P2 都是 0。被审计划摘要 `1a4b4539079a28c5a1ecee65beabd471679e85233e861a6c8a26f7894e0d8b12`。该结论不覆盖本行，也不覆盖 `0.1.30` |
| C 组 ① | `2026-12-16 04:43:04 UTC`，`[local:macos]`。bump 前、版本仍是 `0.1.29`。`source .env.test && cargo nextest run --show-progress=none -p midway --test version_surface_sync`：4/4 PASS，run `86dd942c-3f65-4ef6-9da6-3f1d28e31571` |
| 版本 bump | `2026-12-16 04:44:39 UTC` 将根 `Cargo.toml` 的 `workspace.package.version` 改为 `0.1.30`。`README.md` 与 `architecture.md` 的版本句同步。`cargo build`（`04:43:23 UTC`）刷新 `Cargo.lock`。C 组 ④ 至 ⑥ 见下列行。C 组 ⑦–⑨ 已完成：`LOCAL_SHA` = `REMOTE_SHA` = `58cdb5ac123ef6adf82f79e789d7915b0621efa7d88a69845773bcf7aab65471`（C 组 ⑧ 全量树清单 `entries=147`，两端 SHA-256 同为 `e28c32beeccb1fae8a54fcfeda793b79c81afb2b673f1c0925a4102f8ab88335`），`v0.1.30` 已推送并创建 Release，`publishedAt` `2026-12-16T04:47:00Z`。D 组见下列两行 |
| C 组 ④ fmt | `2026-12-16 04:43:23 UTC`，`[local:macos]`。`cargo +nightly fmt --all --check` exit 0 |
| C 组 ④ clippy | `2026-12-16 04:43:25 UTC`，`[local:macos]`。`cargo clippy --all-targets --all-features -- -D warnings` exit 0 |
| C 组 ④ 全量 | `2026-12-16 04:44:38 UTC`，`[local:macos]`。`source .env.test && cargo nextest run --all --no-fail-fast --retries 2`：138/138 PASS（2 slow），run `ac684ac7-a7bc-4fcd-aaf9-9c323df217a4` |
| C 组 ⑤ | `2026-12-16 04:44:38 UTC`，`[local:macos]`。`cargo build --release` exit 0 |
| C 组 ⑥ | `2026-12-16 04:44:39 UTC`，`[local:macos]`。隔离临时前缀 `cargo install --path crates/midway-cli --locked`。`midway --version` 打印 `midway 0.1.30`。`midway version --json` 的 `data.version` 为 `"0.1.30"` |
| D 组 `ci.yml` | `2026-12-16 04:51:20 UTC` 核对。run `49720891986`，`event=push`，`headBranch=main`，`headSha=58cdb5ac123ef6adf82f79e789d7915b0621efa7d88a69845773bcf7aab65471`，conclusion `success`。`fmt-clippy` `153163908856`；`test (ubuntu-latest)` `153163909154`；`test (macos-latest)` `153163909234`；`test (windows-latest)` `153163909201`；`idle-budget (ubuntu-latest)` `153163909204`；`idle-budget (macos-latest)` `153163909238`；`idle-budget (windows-latest)` `153163909058`；`idle-summary` `153165617204`。均为 success |
| D 组 `release.yml` | 同一核对。run `49721003556`，`event=push`，`headBranch=v0.1.30`，同一 `headSha`，conclusion `success`。`release (ubuntu-latest, x86_64-unknown-linux-gnu, tar.gz)` `153164282844`；`release (macos-latest, aarch64-apple-darwin, tar.gz)` `153164283254`；`release (windows-latest, x86_64-pc-windows-msvc, zip)` `153164283232`；`verify-release (ubuntu-latest, x86_64-unknown-linux-gnu, tar.gz)` `153165211913`；`verify-release (macos-latest, aarch64-apple-darwin, tar.gz)` `153165211935`；`verify-release (windows-latest, x86_64-pc-windows-msvc, zip)` `153165211927`。均为 success |

**Acceptance criteria:**

- [x] 注入 `Healthy` 后读取结果为 `Healthy`
- [x] 同一次注入之后 `probes_started` 为 0
- [x] 能力关闭时返回 `MW-RT-001`，状态保持 `None`
- [x] 提交前取消返回 `MW-RT-004`，状态保持 `None`

**Verification:**

- [x] `[local:macos] source .env.test && cargo nextest run -p midway-runtime --test runtime_health` (new)。`2026-12-16 04:28:06 UTC`，3/3 PASS，run `6f5ff454-76a3-4c64-8e95-5f61524acccb`

**Full-suite trigger:** `T-1: 修改契约 crate`

**Dependencies:** `RT-09`

**Implementation write set:** `crates/midway-runtime/src/health/mod.rs`、`crates/midway-runtime/src/lib.rs`、`crates/midway-runtime/src/fake/mod.rs`、`crates/midway-runtime/src/contract/mod.rs`（health 能力位必须落在既有 `RuntimeCaps`，因此本卡增列该文件）、`crates/midway-runtime/tests/runtime_health.rs`、`docs/development/architecture.md`、`tests/INDEX.md`、本文件、`docs/development/plan/plan-status.md`、`docs/development/plan/plan-long.md`（只同步状态计数，不计入落点）、`README.md`（C 组同步当前版本例句，不计入落点，不在被审写集内）、根 `Cargo.toml`（C 组权威版本）、`Cargo.lock`（只由 `cargo` 刷新，不手改）

**Release write set:** Inherited

**Files likely touched:** 同上

**Docs and compatibility impact:** 架构节写明健康查询不启动进程。`tests/INDEX.md` 增加 `runtime_health`。health 能力位加在既有 `RuntimeCaps`。不新增错误码。无 CLI 与兼容矩阵变更。

**Rollback mode:** immutable-release。已发布的 tag 与 GitHub Release 保留。恢复方式是下一补丁。上一 tag 仍可运行。新错误码与类型只做加法。调用方留在上一补丁。旧二进制忽略 `resources.json`。

**Estimated scope:** M

**Version increment:** patch（`0.1.29` → `0.1.30`）

**Release boundary:** independent

**C/D coverage from:** self

**Granularity:** `type=implementation; axis=健康状态而不执行探针; recovery=immutable-release 下一补丁，tag 与 Release 保留; complete=yes; self-contained=yes; AC=6/8; VER=1/8; landing=3; prod-files=4; scope=M; platforms=linux,macos,windows; deps=RT-09; writeset=序列化于 RT-09; release=independent; split-from=N/A; exception=N/A`

### Task RT-11: 生命周期事件名称

**Task type:** implementation

**Lifecycle / Acceptance:** done / complete

**Description:** 成功的 create、start、stop、delete 由 `FakeRuntime` 在生命周期函数返回成功之后调用 sink，发出 `ADR-RC-05` 的四个名称。不修改 `lifecycle/mod.rs`。daemon 测试把 sink 接到现有 `EventBroker`，回放时 `detail` 为 `[REDACTED]`。

**Out of scope:**

- 新的 IPC 请求种类或事件字段：永久非目标，直到 `DEFER-RC-01`
- 在 `detail` 里放容器 id：永久非目标，同一重启条件

**Platform set:** linux, macos, windows。本地为 `[local:macos]`。

**Current evidence:**

| 事实 | 证据 |
|---|---|
| `publish` 把 `detail` 格式化成 `[REDACTED]` | `crates/midway-daemon/src/events.rs:93-99`、`crates/midway-core/src/redaction/mod.rs:35-38` |
| `IpcRequest` 只有三种 | `crates/midway-ipc/src/codec.rs:21-37` |
| 仅在 `create`、`start`、`stop`、`delete` 返回 `Ok` 后按序发出四个封闭名称且提交前取消返回 `MW-RT-004` 不发出事件 | `crates/midway-runtime/src/fake/mod.rs:128-170`、`crates/midway-runtime/src/events/mod.rs:6-39` |
| 封闭词汇表外名称返回 `MW-RT-012` 而不触发 `sink.emit` | `crates/midway-runtime/src/events/mod.rs:41-77`、`crates/midway-core/src/error/catalog.rs:71`、`docs/error-codes.md:51` |
| 本地验收 | `2026-12-16 04:51:20 UTC`，`[local:macos]`。`source .env.test && cargo nextest run -p midway-daemon --test runtime_events`：3/3 PASS（`04:51:15 UTC`，run `bf14129c-902c-471f-b969-7b0302076c98`）；`error_catalog` 6/6 PASS（`04:51:16 UTC`，run `e0377f71-2ef3-4bea-804b-7534001e6ff6`）。零命中守卫输出 `OK: zero hits`，源码无禁止构造检查输出 `OK: zero forbidden constructs in core/runtime src`。`cargo +nightly fmt --all --check` 与 `cargo clippy --all-targets --all-features -- -D warnings` exit 0。工作区版本仍是 `0.1.30`；卡级 ER-05（`2026-12-16 05:03:27 UTC` Hermes 与 `05:04:07 UTC` OpenCode 双审 `PASS`，`0 P0 / 0 P1 / 0 P2`）；C 组 ① `source .env.test && cargo nextest run --show-progress=none -p midway --test version_surface_sync`（`0.1.30`，`05:04:40 UTC`，4/4 PASS，run `170dd1e0-e6a6-49e5-942e-7084d2aba68f`）；② 版本 bump 至 `0.1.31`（`Cargo.toml:6`、`README.md:3`、`README.md:7`、`README.md:40`、`README.md:43`、`README.md:46`、`docs/development/architecture.md:32`）；③–⑥ `run_c3_c6.sh 0.1.31`（`05:04:55..05:06:16 UTC`）：`cargo +nightly fmt --all --check`（`05:04:59 UTC`）与 `cargo clippy --all-targets --all-features -- -D warnings`（`05:05:01 UTC`）exit 0、全量 `source .env.test && cargo nextest run --workspace --all-targets --all-features` `141/141 PASS`（2 slow，run `f47442bb-8cfd-43a0-a553-a8fbbf427577`，`05:06:14 UTC`；注：`.config/nextest.toml:4-5` 的 `retries = 2` 仅属于 `[profile.ci]`，`.env.test` 未设定 `NEXTEST_PROFILE`，当时实跑命令未显式传 `--profile ci`、`--retries 2` 或 `--no-fail-fast`，故当时实际生效重试策略无法由原记录核实，原全量跑 0 失败；后续 `LG-01`、`LG-02` 与 `0.1.36` 收口门均按本文「执行纪律」节规定原样执行 `--all --no-fail-fast --retries 2`）、`cargo build --release -p midway`（`05:06:14 UTC`）及 release smoke（`midway 0.1.31` / `"0.1.31"`，`05:06:16 UTC`）；C 组 ⑦–⑨ 已完成：`LOCAL_SHA` = `REMOTE_SHA` = `7155132ed1f0b6bdc046f21b469fd7b175baa68e7a187cab2724e9c6f607e4d6`（C 组 ⑧ 全量树清单 `entries=150`，两端 SHA-256 同为 `5197af3f3353095d974c722401dae4dd3822dd36ffa9c958270b48ccce3fea51`），`v0.1.31` 已推送并创建 Release，`publishedAt` `2026-12-16T05:11:50Z`。D 组见下列两行 |
| D 组 `ci.yml` | `2026-12-16 05:18:00 UTC` 核对。run `49724153106`，`event=push`，`headBranch=main`，`headSha=7155132ed1f0b6bdc046f21b469fd7b175baa68e7a187cab2724e9c6f607e4d6`，conclusion `success`。`fmt-clippy` `153174581227`；`test (ubuntu-latest)` `153174581416`；`idle-budget (ubuntu-latest)` `153174581418`；`idle-budget (macos-latest)` `153174581420`；`test (macos-latest)` `153174581509`；`idle-budget (windows-latest)` `153174581556`；`test (windows-latest)` `153174581716`；`idle-summary` `153176465683`。均为 success |
| D 组 `release.yml` | 同一核对。run `49724382454`，`event=push`，`headBranch=v0.1.31`，同一 `headSha`，conclusion `success`。`release (macos-latest, aarch64-apple-darwin, tar.gz)` `153175311121`；`release (ubuntu-latest, x86_64-unknown-linux-gnu, tar.gz)` `153175311339`；`release (windows-latest, x86_64-pc-windows-msvc, zip)` `153175311497`；`verify-release (macos-latest, aarch64-apple-darwin, tar.gz)` `153176335709`；`verify-release (ubuntu-latest, x86_64-unknown-linux-gnu, tar.gz)` `153176335739`；`verify-release (windows-latest, x86_64-pc-windows-msvc, zip)` `153176335792`。均为 success |

**Acceptance criteria:**

- [x] 依次成功 create、start、stop、delete 后，回放名称依次为 `runtime.container.created`、`runtime.container.started`、`runtime.container.stopped`、`runtime.container.deleted`
- [x] 这四条回放的 `detail` 文本是 `[REDACTED]`
- [x] 提交前取消的 create 不增加 broker 的 `latest`
- [x] 词汇表之外的名称返回 `MW-RT-012`，broker 的 `latest` 不变

**Verification:**

- [x] `[local:macos] source .env.test && cargo nextest run -p midway-daemon --test runtime_events` (new)。`2026-12-16 04:51:15 UTC`，3/3 PASS，run `bf14129c-902c-471f-b969-7b0302076c98`

**Full-suite trigger:** `T-1: 修改契约 crate、稳定错误码，并让 daemon 依赖 midway-runtime`

**Dependencies:** `RT-10`

**Implementation write set:** `crates/midway-runtime/src/events/mod.rs`、`crates/midway-runtime/src/fake/mod.rs`、`crates/midway-runtime/src/lib.rs`、`crates/midway-core/src/error/catalog.rs`、`crates/midway-core/tests/error_catalog.rs`（既有 `exact` 锁定码表，同卡放行 `MW-RT-012`）、`crates/midway-daemon/Cargo.toml`、`crates/midway-daemon/tests/runtime_events.rs`、`docs/error-codes.md`、`docs/development/ipc-protocol.md`、`docs/development/architecture.md`、`tests/INDEX.md`、本文件、`docs/development/plan/plan-status.md`、`docs/development/plan/plan-long.md`（只同步状态计数，不计入落点）、`README.md`（C 组同步当前版本例句与依赖方向，不计入落点，不在被审写集内）、根 `Cargo.toml`（C 组权威版本）、`Cargo.lock`（只由 `cargo` 刷新，不手改）

**Release write set:** Inherited

**Files likely touched:** 同上

**Docs and compatibility impact:** `docs/error-codes.md` 增加 `MW-RT-012`。`docs/development/ipc-protocol.md` 的事件节列出四个名称，并写明 `detail` 仍是 `[REDACTED]`、请求种类不增加。`tests/INDEX.md` 增加 `runtime_events`，相关源码含 `events.rs`。无 CLI 文档。`COMPOSE_COMPATIBILITY.md` 不改。

**Rollback mode:** immutable-release。已发布的 tag 与 GitHub Release 保留。恢复方式是下一补丁。上一 tag 仍可运行。新错误码与类型只做加法。调用方留在上一补丁。旧二进制忽略 `resources.json`。

**Estimated scope:** M

**Version increment:** patch（`0.1.30` → `0.1.31`）

**Release boundary:** independent

**C/D coverage from:** self

**Granularity:** `type=implementation; axis=生命周期事件名称; recovery=immutable-release 下一补丁，tag 与 Release 保留; complete=yes; self-contained=yes; AC=8/8; VER=1/8; landing=4; prod-files=5; scope=M; platforms=linux,macos,windows; deps=RT-10; writeset=序列化于 RT-10; release=independent; split-from=N/A; exception=N/A`

### Task BD-01: 归档体积预算

**Task type:** implementation

**Lifecycle / Acceptance:** done / complete

**Description:** 对调用方给出的条目元数据检查条目数、单条大小、合计大小和压缩比。拒绝时不调用写入回调。

**Out of scope:**

- 路径与链接：由 BD-02 承接
- 真实 tar 或 gzip：尚未排期，重启条件是 `DEP-RC-03` 的 `MW-02` 计划开工

**Platform set:** linux, macos, windows。本地为 `[local:macos]`。

**Current evidence:**

| 事实 | 证据 |
|---|---|
| 新增 `ErrorCategory::Bounds` 与 `MW-BND-001`（exit `40`、不可重试），`category_label` 返回 `"Bounds"` | `crates/midway-core/src/error/catalog.rs:12`、`crates/midway-core/src/error/catalog.rs:72`、`crates/midway-core/src/envelope/mod.rs:88` |
| `bounds` 模块导出 `BoundsError` 与 `check_archive_budget`，`lib.rs` 按字母序暴露 `bounds` 与三项公有符号 | `crates/midway-core/src/bounds/mod.rs:1-22`、`crates/midway-core/src/lib.rs:3`、`crates/midway-core/src/lib.rs:13` |
| `check_archive_budget` 校验条目数 `<= 10_000`、单条 `<= 67_108_864`、合计 `<= 268_435_456`、压缩比 `<= 100`（`u128` 防溢出）且 `compressed == 0` 直接拒绝，全程不调用 `_on_write` | `crates/midway-core/src/bounds/budget.rs:5-54` |
| 注册表、架构 `ADR-RC-06` 预算与测试索引同步（工作区版本保持 `0.1.31`） | `docs/error-codes.md:52`、`docs/error-codes.md:68`、`docs/development/architecture.md:44`、`docs/development/architecture.md:66-68`、`docs/development/architecture.md:108`、`tests/INDEX.md:21` |
| 本地验收 | `2026-12-16 05:18:00 UTC`，`[local:macos]`。`source .env.test && cargo nextest run -p midway-core --test bounds_budget`：6/6 PASS（`05:16:35 UTC`，run `12b17501-3e46-4001-a8e7-76bbadb13a91`）；`error_catalog` 6/6 PASS（`05:16:36 UTC`，run `dcae874f-ba8c-4d7a-ad14-d35b52960a4a`）。源码无禁止构造检查输出 `OK: zero forbidden constructs in core/runtime src`，零命中守卫输出 `OK: zero hits`。`cargo +nightly fmt --all --check` 与 `cargo clippy --all-targets --all-features -- -D warnings` exit 0。工作区版本仍是 `0.1.31`；卡级 ER-05 r2（`2026-12-16 05:30:25 UTC` OpenCode 与 `05:31:41 UTC` Hermes 双审 `PASS`，`0 P0 / 0 P1 / 0 P2`）；C 组 ① `source .env.test && cargo nextest run --show-progress=none -p midway --test version_surface_sync`（`0.1.31`，`05:32:26 UTC`，4/4 PASS，run `50dfb9bf-349d-42be-9f9c-b6a5aec595c2`）；② 版本 bump 至 `0.1.32`（`Cargo.toml:6`、`README.md:3`、`README.md:40`、`README.md:43`、`README.md:46`、`docs/development/architecture.md:32`）；③–⑥ `run_c3_c6.sh 0.1.32`（`05:32:46..05:34:05 UTC`）：`cargo +nightly fmt --all --check`（`05:32:48 UTC`）与 `cargo clippy --all-targets --all-features -- -D warnings`（`05:32:50 UTC`）exit 0、全量 `source .env.test && cargo nextest run --workspace --all-targets --all-features` `147/147 PASS`（2 slow，run `97d75bfc-d0e7-4c81-ae73-d472a2f152a1`，`05:34:04 UTC`；注：`.config/nextest.toml:4-5` 的 `retries = 2` 仅属于 `[profile.ci]`，`.env.test` 未设定 `NEXTEST_PROFILE`，当时实跑命令未显式传 `--profile ci`、`--retries 2` 或 `--no-fail-fast`，故当时实际生效重试策略无法由原记录核实，原全量跑 0 失败；后续 `LG-01`、`LG-02` 与 `0.1.36` 收口门均按本文「执行纪律」节规定原样执行 `--all --no-fail-fast --retries 2`）、`cargo build --release -p midway`（`05:34:04 UTC`）及 release smoke（`midway 0.1.32` / `"0.1.32"`，`05:34:05 UTC`）；C 组 ⑦–⑨ 已完成：`LOCAL_SHA` = `REMOTE_SHA` = `04670e9a1a60bd6f1eb6364f11e5ae8e5554e96ed273736537f389a5cf3bbc94`（C 组 ⑧ 全量树清单 `entries=154`，两端 SHA-256 同为 `4d8c4d1f66168b0c8172ff7e717a597e2d53845fba23efcc3d5b57356a8876dc`），`v0.1.32` 已推送并创建 Release，`publishedAt` `2026-12-16T05:37:25Z`。D 组见下列两行 |
| D 组 `ci.yml` | `2026-12-16 05:42:00 UTC` 核对。run `49727833328`，`event=push`，`headBranch=main`，`headSha=04670e9a1a60bd6f1eb6364f11e5ae8e5554e96ed273736537f389a5cf3bbc94`，conclusion `success`。`fmt-clippy` `153186518072`；`test (ubuntu-latest)` `153186518178`；`test (macos-latest)` `153186517739`；`test (windows-latest)` `153186518079`；`idle-budget (ubuntu-latest)` `153186518321`；`idle-budget (macos-latest)` `153186518085`；`idle-budget (windows-latest)` `153186518036`；`idle-summary` `153188239090`。均为 success |
| D 组 `release.yml` | 同一核对。run `49727948302`，`event=push`，`headBranch=v0.1.32`，同一 `headSha`，conclusion `success`。`release (ubuntu-latest, x86_64-unknown-linux-gnu, tar.gz)` `153186897383`；`release (macos-latest, aarch64-apple-darwin, tar.gz)` `153186897780`；`release (windows-latest, x86_64-pc-windows-msvc, zip)` `153186897846`；`verify-release (macos-latest, aarch64-apple-darwin, tar.gz)` `153187775895`；`verify-release (ubuntu-latest, x86_64-unknown-linux-gnu, tar.gz)` `153187775954`；`verify-release (windows-latest, x86_64-pc-windows-msvc, zip)` `153187775962`。均为 success |

**Acceptance criteria:**

- [x] 1 条合法元数据返回 `Ok`，写入回调次数为 0
- [x] 10001 条返回 `MW-BND-001`
- [x] 单条声明大小大于 67108864 返回 `MW-BND-001`
- [x] 声明合计大于 268435456 返回 `MW-BND-001`
- [x] 压缩比为 101 时返回 `MW-BND-001`
- [x] 压缩长度为 0 时返回 `MW-BND-001`

**Verification:**

- [x] `[local:macos] source .env.test && cargo nextest run -p midway-core --test bounds_budget` (new)。`2026-12-16 05:16:35 UTC`，6/6 PASS，run `12b17501-3e46-4001-a8e7-76bbadb13a91`

**Full-suite trigger:** `T-1: 新增 Bounds 类别与 MW-BND-001`

**Dependencies:** `RT-11`。相交文件是 `catalog.rs` 与 `docs/error-codes.md`。

**Implementation write set:** `crates/midway-core/src/bounds/mod.rs`、`crates/midway-core/src/bounds/budget.rs`、`crates/midway-core/src/lib.rs`、`crates/midway-core/src/error/catalog.rs`、`crates/midway-core/src/envelope/mod.rs`、`crates/midway-core/tests/bounds_budget.rs`、`crates/midway-core/tests/error_catalog.rs`（既有 `exact` 锁定码表，同卡放行 `MW-BND-001`）、`docs/error-codes.md`、`docs/development/architecture.md`、`tests/INDEX.md`、本文件、`docs/development/plan/plan-status.md`、`docs/development/plan/plan-long.md`（只同步状态计数，不计入落点）、`README.md`（C 组同步当前版本例句，不计入落点）、根 `Cargo.toml`（C 组权威版本）、`Cargo.lock`（只由 `cargo` 刷新，不手改）

**Release write set:** Inherited

**Files likely touched:** 同上

**Docs and compatibility impact:** `docs/error-codes.md` 增加类别 `Bounds`、退出码 40 和 `MW-BND-001`。架构节列出 `ADR-RC-06` 的四个归档常数。`tests/INDEX.md` 增加 `bounds_budget`。无 CLI 与兼容矩阵变更。

**Rollback mode:** immutable-release。已发布的 tag 与 GitHub Release 保留。恢复方式是下一补丁。上一 tag 仍可运行。新错误码与类型只做加法。调用方留在上一补丁。旧二进制忽略 `resources.json`。

**Estimated scope:** M

**Version increment:** patch（`0.1.31` → `0.1.32`）

**Release boundary:** independent

**C/D coverage from:** self

**Granularity:** `type=implementation; axis=归档体积预算; recovery=immutable-release 下一补丁，tag 与 Release 保留; complete=yes; self-contained=yes; AC=7/8; VER=1/8; landing=3; prod-files=5; scope=M; platforms=linux,macos,windows; deps=RT-11; writeset=序列化于 RT-11; release=independent; split-from=N/A; exception=N/A`

### Task BD-02: 归档路径限制

**Task type:** implementation

**Lifecycle / Acceptance:** done / complete

**Description:** 条目路径和链接目标必须词法上落在目标目录之内。函数不创建文件。

**Out of scope:**

- 宿主挂载的符号链接：由 RT-05 承接
- 真实解包：尚未排期，重启条件见 `DEP-RC-03`

**Platform set:** linux, macos, windows。本地为 `[local:macos]`。本卡只检查字符串，不创建符号链接。

**Current evidence:**

| 事实 | 证据 |
|---|---|
| `MW-BND-002`（`ArchivePathEscaped`、Bounds、exit `40`、不可重试）与 `BoundsError::ArchivePathEscaped` 转换已登记，`bounds::check_archive_entry_path` 暴露在 `bounds` 下（不改 `lib.rs`） | `crates/midway-core/src/error/catalog.rs:73`、`crates/midway-core/src/bounds/mod.rs:1-29`、`crates/midway-core/src/lib.rs:3` |
| `check_archive_entry_path` 对 `entry_path` 与 `Some(link_target)` 执行纯词法检查，拒绝空串、NUL、前导 `/` 或 `\`、盘符/UNC 前缀与 `..` 段，不执行文件系统调用 | `crates/midway-core/src/bounds/path.rs:11-42` |
| 注册表、架构说明与测试索引同步（工作区版本保持 `0.1.32`） | `docs/error-codes.md:53`、`docs/error-codes.md:68`、`docs/development/architecture.md:68`、`docs/development/architecture.md:108`、`tests/INDEX.md:22` |
| 本地验收 | `2026-12-16 05:42:00 UTC`，`[local:macos]`。`source .env.test && cargo nextest run -p midway-core --test bounds_path`：4/4 PASS（`05:40:25 UTC`，run `f41ff63c-9aed-4a05-9c4e-e51fad84d43b`）；`error_catalog` 6/6 PASS（`05:40:26 UTC`，run `bc1de945-51e7-4c39-8112-9fb79756819f`）。源码无禁止构造检查输出 `OK: zero forbidden constructs in core/runtime src`，零命中守卫输出 `OK: zero hits`，`Cargo.toml` / `README.md` / `lib.rs` / `envelope/mod.rs` 未修改。`cargo +nightly fmt --all --check` 与 `cargo clippy --all-targets --all-features -- -D warnings` exit 0。工作区版本仍是 `0.1.32`；卡级 ER-05（`2026-12-16 05:44:13 UTC` OpenCode 与 `05:45:13 UTC` Hermes 双审 `PASS`，`0 P0 / 0 P1 / 0 P2`）；C 组 ① `source .env.test && cargo nextest run --show-progress=none -p midway --test version_surface_sync`（`0.1.32`，`05:45:46 UTC`，4/4 PASS，run `69f7bb3e-79ef-4398-9dba-d695dfa080b7`）；② 版本 bump 至 `0.1.33`（`Cargo.toml:6`、`README.md:3`、`README.md:40`、`README.md:43`、`README.md:46`、`docs/development/architecture.md:32`）；③–⑥ `run_c3_c6.sh 0.1.33`（`05:46:04..05:47:32 UTC`）：`cargo +nightly fmt --all --check`（`05:46:06 UTC`）与 `cargo clippy --all-targets --all-features -- -D warnings`（`05:46:10 UTC`）exit 0、全量 `source .env.test && cargo nextest run --workspace --all-targets --all-features` `151/151 PASS`（2 slow，run `6aa38329-dbb4-437c-8783-6ca092ae9324`，`05:47:30 UTC`；注：`.config/nextest.toml:4-5` 的 `retries = 2` 仅属于 `[profile.ci]`，`.env.test` 未设定 `NEXTEST_PROFILE`，当时实跑命令未显式传 `--profile ci`、`--retries 2` 或 `--no-fail-fast`，故当时实际生效重试策略无法由原记录核实，原全量跑 0 失败；后续 `LG-01`、`LG-02` 与 `0.1.36` 收口门均按本文「执行纪律」节规定原样执行 `--all --no-fail-fast --retries 2`）、`cargo build --release -p midway`（`05:47:30 UTC`）及 release smoke（`midway 0.1.33` / `"0.1.33"`，`05:47:32 UTC`）；C 组 ⑦–⑨ 已完成：`LOCAL_SHA` = `REMOTE_SHA` = `86d1068079d86bd9e5b42f7229419723ca1e054ff4f5e380efe795c1aca21ca8`（C 组 ⑧ 全量树清单 `entries=156`，两端 SHA-256 同为 `de8774e3831b6d84df776af901221adb048c43560b4694c650eeebdb2dbbaf60`），`v0.1.33` 已推送并创建 Release，`publishedAt` `2026-12-16T05:50:43Z`。D 组见下列两行 |
| D 组 `ci.yml` | `2026-12-16 05:56:00 UTC` 核对。run `49729484477`，`event=push`，`headBranch=main`，`headSha=86d1068079d86bd9e5b42f7229419723ca1e054ff4f5e380efe795c1aca21ca8`，conclusion `success`。`fmt-clippy` `153191918653`；`test (ubuntu-latest)` `153191918570`；`test (macos-latest)` `153191918677`；`test (windows-latest)` `153191918563`；`idle-budget (ubuntu-latest)` `153191918615`；`idle-budget (macos-latest)` `153191918646`；`idle-budget (windows-latest)` `153191918310`；`idle-summary` `153193688852`。均为 success |
| D 组 `release.yml` | 同一核对。run `49729743361`，`event=push`，`headBranch=v0.1.33`，同一 `headSha`，conclusion `success`。`release (ubuntu-latest, x86_64-unknown-linux-gnu, tar.gz)` `153192760211`；`release (macos-latest, aarch64-apple-darwin, tar.gz)` `153192760240`；`release (windows-latest, x86_64-pc-windows-msvc, zip)` `153192759767`；`verify-release (macos-latest, aarch64-apple-darwin, tar.gz)` `153193681062`；`verify-release (ubuntu-latest, x86_64-unknown-linux-gnu, tar.gz)` `153193681120`；`verify-release (windows-latest, x86_64-pc-windows-msvc, zip)` `153193681426`。均为 success |

**Acceptance criteria:**

- [x] 相对路径 `a/b` 返回 `Ok`，调用后临时目录仍为空
- [x] 路径 `../x` 返回 `MW-BND-002`，临时目录仍为空
- [x] 绝对路径返回 `MW-BND-002`，临时目录仍为空
- [x] 链接目标为绝对路径或含 `..` 时返回 `MW-BND-002`，临时目录仍为空

**Verification:**

- [x] `[local:macos] source .env.test && cargo nextest run -p midway-core --test bounds_path` (new)。`2026-12-16 05:40:25 UTC`，4/4 PASS，run `f41ff63c-9aed-4a05-9c4e-e51fad84d43b`

**Full-suite trigger:** `T-1: 新增 MW-BND-002`

**Dependencies:** `BD-01` 的 `Bounds` 类别与 `bounds` 模块

**Implementation write set:** `crates/midway-core/src/bounds/path.rs`、`crates/midway-core/src/bounds/mod.rs`、`crates/midway-core/src/error/catalog.rs`、`crates/midway-core/tests/bounds_path.rs`、`crates/midway-core/tests/error_catalog.rs`（既有 `exact` 锁定码表，同卡放行 `MW-BND-002`）、`docs/error-codes.md`、`docs/development/architecture.md`、`tests/INDEX.md`、本文件、`docs/development/plan/plan-status.md`、`docs/development/plan/plan-long.md`（只同步状态计数，不计入落点）、`README.md`（C 组同步当前版本例句，不计入落点）、根 `Cargo.toml`（C 组权威版本）、`Cargo.lock`（只由 `cargo` 刷新，不手改）

**Release write set:** Inherited

**Files likely touched:** 同上

**Docs and compatibility impact:** `docs/error-codes.md` 增加 `MW-BND-002`。架构节写明本函数不创建文件。`tests/INDEX.md` 增加 `bounds_path`。无 CLI 与兼容矩阵变更。

**Rollback mode:** immutable-release。已发布的 tag 与 GitHub Release 保留。恢复方式是下一补丁。上一 tag 仍可运行。新错误码与类型只做加法。调用方留在上一补丁。旧二进制忽略 `resources.json`。

**Security and privacy:** 绝对路径、`..` 和逃逸链接目标都拒绝。测试断言临时目录为空。

**Estimated scope:** M

**Version increment:** patch（`0.1.32` → `0.1.33`）

**Release boundary:** independent

**C/D coverage from:** self

**Granularity:** `type=implementation; axis=归档路径限制; recovery=immutable-release 下一补丁，tag 与 Release 保留; complete=yes; self-contained=yes; AC=8/8; VER=1/8; landing=2; prod-files=3; scope=M; platforms=linux,macos,windows; deps=BD-01; writeset=序列化于 BD-01; release=independent; split-from=N/A; exception=N/A`

### Task BD-03: 文档字节与深度

**Task type:** implementation

**Lifecycle / Acceptance:** done / complete

**Description:** 按 `ADR-RC-06` 的算法拒绝超长或过深的文本。函数不返回 serde 值。

**Out of scope:**

- YAML 合并、插值和服务模型：尚未排期，重启条件见 `DEP-RC-03` 的 `DC-01`
- IPC JSON 深度：已由 `MW-IPC-006` 覆盖，本卡不改 `midway-ipc`

**Platform set:** linux, macos, windows。本地为 `[local:macos]`。

**Current evidence:**

| 事实 | 证据 |
|---|---|
| IPC 深度上限是 32，只覆盖帧 | `crates/midway-ipc/src/codec.rs:12-13` |
| `MW-BND-003`（`DocumentBudgetExceeded`、Bounds、exit `40`、不可重试）与 `BoundsError::DocumentBudgetExceeded` 转换已登记，`bounds::check_document_budget` 与常数暴露在 `bounds` 下（不改 `lib.rs`） | `crates/midway-core/src/error/catalog.rs:74`、`crates/midway-core/src/bounds/mod.rs:1-36`、`crates/midway-core/src/lib.rs:3` |
| `check_document_budget` 线性扫描实现 `ADR-RC-06`：超 1048576 字节或引号外括号/缩进深度超 32（或行首制表符）返回 `DocumentBudgetExceeded`，转义引号与引号内括号不计深度且不调用 `serde` | `crates/midway-core/src/bounds/document.rs:5-81` |
| 注册表、架构说明与测试索引同步（工作区版本保持 `0.1.33`） | `docs/error-codes.md:54`、`docs/error-codes.md:68`、`docs/development/architecture.md:68`、`docs/development/architecture.md:108`、`tests/INDEX.md:23` |
| 本地验收 | `2026-12-16 05:56:00 UTC`，`[local:macos]`。`source .env.test && cargo nextest run -p midway-core --test bounds_document`：8/8 PASS（`05:54:19 UTC`，run `8ee5ccbd-66e0-4b64-bb45-0676393d9c91`）；`error_catalog` 6/6 PASS（`05:54:20 UTC`，run `352b3806-9382-4204-b684-d67435364baa`）。源码无禁止构造检查输出 `OK: zero forbidden constructs in core/runtime src`，零命中守卫输出 `OK: zero hits`，`document.rs` 无 `serde` / `toml`，`Cargo.toml` / `README.md` / `lib.rs` / `envelope/mod.rs` 未修改。`cargo +nightly fmt --all --check` 与 `cargo clippy --all-targets --all-features -- -D warnings` exit 0。工作区版本仍是 `0.1.33`；卡级 ER-05（`2026-12-16 05:58:03 UTC` OpenCode 与 `05:58:53 UTC` Hermes 双审 `PASS`，`0 P0 / 0 P1 / 0 P2`）；C 组 ① `source .env.test && cargo nextest run --show-progress=none -p midway --test version_surface_sync`（`0.1.33`，`05:59:30 UTC`，4/4 PASS，run `cbf506f1-9838-4671-8eb9-4de8b0fa6b5e`）；② 版本 bump 至 `0.1.34`（`Cargo.toml:6`、`README.md:3`、`README.md:40`、`README.md:43`、`README.md:46`、`docs/development/architecture.md:32`）；③–⑥ `run_c3_c6.sh 0.1.34`（`05:59:45..06:01:07 UTC`）：`cargo +nightly fmt --all --check`（`05:59:46 UTC`）与 `cargo clippy --all-targets --all-features -- -D warnings`（`05:59:49 UTC`）exit 0、全量 `source .env.test && cargo nextest run --workspace --all-targets --all-features` `159/159 PASS`（2 slow，run `ff483be8-0b67-4400-96a9-0252649e9352`，`06:01:03 UTC`；注：`.config/nextest.toml:4-5` 的 `retries = 2` 仅属于 `[profile.ci]`，`.env.test` 未设定 `NEXTEST_PROFILE`，当时实跑命令未显式传 `--profile ci`、`--retries 2` 或 `--no-fail-fast`，故当时实际生效重试策略无法由原记录核实，原全量跑 0 失败；后续 `LG-01`、`LG-02` 与 `0.1.36` 收口门均按本文「执行纪律」节规定原样执行 `--all --no-fail-fast --retries 2`）、`cargo build --release -p midway`（`06:01:03 UTC`）及 release smoke（`midway 0.1.34` / `"0.1.34"`，`06:01:07 UTC`）；C 组 ⑦–⑨ 已完成：`LOCAL_SHA` = `REMOTE_SHA` = `7171bb68c70599ec2a22925efd5be1e3f475d3874b15f5cbb081dc97a4d43594`（C 组 ⑧ 全量树清单 `entries=158`，两端 SHA-256 同为 `e8abfe73cffb603ad0eb6775117ee709043d88a8fd42b2f53032835c6e8b2709`），`v0.1.34` 已推送并创建 Release，`publishedAt` `2026-12-16T06:02:56Z`。D 组见下列两行 |
| D 组 `ci.yml` | `2026-12-16 06:11:00 UTC` 核对。run `49731302182`，`event=push`，`headBranch=main`，`headSha=7171bb68c70599ec2a22925efd5be1e3f475d3874b15f5cbb081dc97a4d43594`，conclusion `success`。`idle-budget (macos-latest)` `153197785007`；`test (ubuntu-latest)` `153197785265`；`idle-budget (ubuntu-latest)` `153197785298`；`test (macos-latest)` `153197785321`；`fmt-clippy` `153197785333`；`test (windows-latest)` `153197785362`；`idle-budget (windows-latest)` `153197785363`；`idle-summary` `153199884227`。均为 success |
| D 组 `release.yml` | 同一核对。run `49731427486`，`event=push`，`headBranch=v0.1.34`，同一 `headSha`，conclusion `success`。`release (windows-latest, x86_64-pc-windows-msvc, zip)` `153198195173`；`release (ubuntu-latest, x86_64-unknown-linux-gnu, tar.gz)` `153198195345`；`release (macos-latest, aarch64-apple-darwin, tar.gz)` `153198195495`；`verify-release (windows-latest, x86_64-pc-windows-msvc, zip)` `153198970922`；`verify-release (macos-latest, aarch64-apple-darwin, tar.gz)` `153198970937`；`verify-release (ubuntu-latest, x86_64-unknown-linux-gnu, tar.gz)` `153198970941`。均为 success |

**Acceptance criteria:**

- [x] 深度 32 的括号样例返回 `Ok`
- [x] 深度 33 的括号样例返回 `MW-BND-003`
- [x] 长度 1048576 的输入返回 `Ok`
- [x] 长度 1048577 的输入返回 `MW-BND-003`
- [x] 双引号字符串内有 33 层括号时返回 `Ok`
- [x] 反斜杠转义引号后仍位于字符串内的括号样例返回 `Ok`
- [x] 行首空格数除以 2 的商大于 32 时返回 `MW-BND-003`
- [x] 行首是制表符时返回 `MW-BND-003`

**Verification:**

- [x] `[local:macos] source .env.test && cargo nextest run -p midway-core --test bounds_document` (new)。`2026-12-16 05:54:19 UTC`，8/8 PASS，run `8ee5ccbd-66e0-4b64-bb45-0676393d9c91`

**Full-suite trigger:** `T-1: 新增 MW-BND-003`

**Dependencies:** `BD-02`

**Implementation write set:** `crates/midway-core/src/bounds/document.rs`、`crates/midway-core/src/bounds/mod.rs`、`crates/midway-core/src/error/catalog.rs`、`crates/midway-core/tests/bounds_document.rs`、`crates/midway-core/tests/error_catalog.rs`（既有 `exact` 锁定码表，同卡放行 `MW-BND-003`）、`docs/error-codes.md`、`docs/development/architecture.md`、`tests/INDEX.md`、本文件、`docs/development/plan/plan-status.md`、`docs/development/plan/plan-long.md`（只同步状态计数，不计入落点）、`README.md`（C 组同步当前版本例句，不计入落点）、根 `Cargo.toml`（C 组权威版本）、`Cargo.lock`（只由 `cargo` 刷新，不手改）

**Release write set:** Inherited

**Files likely touched:** 同上

**Docs and compatibility impact:** `docs/error-codes.md` 增加 `MW-BND-003`。架构节复述深度算法的括号、缩进和制表符规则。`tests/INDEX.md` 增加 `bounds_document`。无 CLI 与兼容矩阵变更。

**Rollback mode:** immutable-release。已发布的 tag 与 GitHub Release 保留。恢复方式是下一补丁。上一 tag 仍可运行。新错误码与类型只做加法。调用方留在上一补丁。旧二进制忽略 `resources.json`。

**Estimated scope:** M

**Version increment:** patch（`0.1.33` → `0.1.34`）

**Release boundary:** independent

**C/D coverage from:** self

**Granularity:** `type=implementation; axis=文档字节与深度; recovery=immutable-release 下一补丁，tag 与 Release 保留; complete=yes; self-contained=yes; AC=8/8; VER=1/8; landing=2; prod-files=3; scope=M; platforms=linux,macos,windows; deps=BD-02; writeset=序列化于 BD-02; release=independent; split-from=N/A; exception=N/A`

### Task LG-01: 资源账本文件

**Task type:** implementation

**Lifecycle / Acceptance:** done / complete

**Description:** 在调用方给出的隔离根里读写 `resources.json`。schema 不是 1 时拒绝，并且不改写原文件。

**Out of scope:**

- 对账：由 LG-02 承接
- 修改 `MidwayState`：永久非目标，理由见 `ADR-RC-07`
- 枚举真实进程：尚未排期，重启条件见 `DEP-RC-04`

**Platform set:** linux, macos, windows。本地为 `[local:macos]`。

**Current evidence:**

| 事实 | 证据 |
|---|---|
| 状态 schema 为 1，只有 profiles | `crates/midway-core/src/state/mod.rs:7-15` |
| 新增 `ErrorCategory::Ledger` 与 `MW-LED-001`（`UnsupportedLedgerSchema`、Ledger、exit `50`、不可重试），`category_label` 返回 `"Ledger"` | `crates/midway-core/src/error/catalog.rs:13`、`crates/midway-core/src/error/catalog.rs:75`、`crates/midway-core/src/envelope/mod.rs:89` |
| `lib.rs` 按字母序暴露 `pub mod ledger;` 与四项账本核心类型 | `crates/midway-core/src/lib.rs:7`、`crates/midway-core/src/lib.rs:18-21` |
| `LEDGER_SCHEMA_VERSION=1`、`LEDGER_FILE_NAME="resources.json"`、`ResourceLedger` / `ResourceRecord`（`deny_unknown_fields`）、`from_json_str` 先检版本再反序列化与 `LedgerError` / `From<LedgerError> for MidwayError` 映射 | `crates/midway-core/src/ledger/mod.rs:23-131` |
| `save_ledger` / `load_ledger` 经 `ensure_isolated_write_target` 拒绝根外路径，写路径使用同级 `0o600` 临时文件 + `sync_all` + `drop` + `rename` 原子替换且版本/解析失败不改写文件 | `crates/midway-core/src/ledger/mod.rs:137-201` |
| 注册表、架构 `## 资源账本` 与测试索引同步（不修改 `state/*`、`config/*`、`bounds/*`、`Cargo.toml` 与 `README.md`，工作区版本保持 `0.1.34`） | `docs/error-codes.md:55`、`docs/error-codes.md:69`、`docs/development/architecture.md:70-72`、`docs/development/architecture.md:109`、`tests/INDEX.md:24` |
| 本地验收 | `2026-12-16 06:11:00 UTC`，`[local:macos]`。`source .env.test && cargo nextest run -p midway-core --test ledger_store`：4/4 PASS（run `68f47299-43a6-46ab-abdf-dc5bdbacf44b`）；`cargo nextest run -p midway-core --test ledger_store --test error_catalog`：10/10 PASS（`ledger_store` 4/4 + `error_catalog` 6/6，run `3f8f5f15-d380-4b3f-a02a-53649fc6f6bb`）。源码无禁止构造检查输出 `OK: zero forbidden constructs in core/runtime src`，零命中守卫与 `DIFF_PROSE_CLEAN` 通过，`state/*` / `config/*` / `bounds/*` / `Cargo.toml` / `README.md` 未修改，`cargo +nightly fmt --all --check` 与 `cargo clippy --all-targets --all-features -- -D warnings` exit 0，工作区版本仍是 `0.1.34`；卡级 ER-05（`2026-12-16 06:25 UTC` Hermes run `4baacfc8-145b-4d1b-8bfb-686af1962699` / `8c053750-bdcb-419e-b37f-fdf85aaa13df` 与 `06:28 UTC` OpenCode run `a22e6ea9-64b5-4de6-91c7-aafff98b167e` / `2707d895-270f-4c8e-b794-436a44ac4e9f` 双审 `PASS`，`0 P0 / 0 P1 / 0 P2`）；C 组 ① `source .env.test && cargo nextest run --show-progress=none -p midway --test version_surface_sync`（`0.1.34`，`06:29:30 UTC`，4/4 PASS，run `b48e6e06-1dfa-44b6-8756-ba2b76282f18`）；② 版本 bump 至 `0.1.35`（`Cargo.toml:6`、`README.md:3`、`README.md:40`、`README.md:43`、`README.md:46`、`docs/development/architecture.md:32`）；③–⑥ `run_c3_c6.sh 0.1.35`（`06:29:46..06:31:08 UTC`）：`cargo build` 刷新 `Cargo.lock`、`cargo +nightly fmt --all --check`（`06:29:48 UTC`）与 `cargo clippy --all-targets --all-features -- -D warnings`（`06:29:51 UTC`）exit 0、全量 `source .env.test && cargo nextest run --all --no-fail-fast --retries 2` `163/163 PASS`（2 slow，run `02d7e6ed-5f2c-4103-94a7-d3fee874c763`，`06:31:06 UTC`）、`cargo build --release`（`06:31:06 UTC`）及隔离安装 smoke（`midway 0.1.35` / `"0.1.35"`，`06:31:08 UTC`）；C 组 ⑦–⑨ 已完成：`LOCAL_SHA` = `REMOTE_SHA` = `442b8d21981b0aca11b65b041c84a1888bcccbe7f3edd25db357058d75c27eef`（`06:32:54 UTC`，C 组 ⑧ 全量树清单 `entries=161`，两端 SHA-256 同为 `3c43e1e27fcb975b3ab6b38bee97bab67fe8a6d04b9fe4ae538883541a4f299b`），`v0.1.35` 已推送并创建 Release，`publishedAt` `2026-12-16T06:34:09Z`。D 组见下列两行 |
| D 组 `ci.yml` | `2026-12-16 06:39:00 UTC` 核对。run `49735852334`，`event=push`，`headBranch=main`，`headSha=442b8d21981b0aca11b65b041c84a1888bcccbe7f3edd25db357058d75c27eef`，conclusion `success`。`test (ubuntu-latest)` `153212626140`；`test (macos-latest)` `153212626282`；`idle-budget (windows-latest)` `153212626322`；`idle-budget (ubuntu-latest)` `153212626326`；`idle-budget (macos-latest)` `153212626332`；`test (windows-latest)` `153212626385`；`fmt-clippy` `153212626462`；`idle-summary` `153214537934`。均为 success |
| D 组 `release.yml` | 同一核对。run `49735986253`，`event=push`，`headBranch=v0.1.35`，同一 `headSha`，conclusion `success`。`release (ubuntu-latest, x86_64-unknown-linux-gnu, tar.gz)` `153213064523`；`release (macos-latest, aarch64-apple-darwin, tar.gz)` `153213064825`；`release (windows-latest, x86_64-pc-windows-msvc, zip)` `153213064911`；`verify-release (windows-latest, x86_64-pc-windows-msvc, zip)` `153214033897`；`verify-release (ubuntu-latest, x86_64-unknown-linux-gnu, tar.gz)` `153214033906`；`verify-release (macos-latest, aarch64-apple-darwin, tar.gz)` `153214033937`。均为 success |

**Acceptance criteria:**

- [x] 空账本往返后 `schema_version` 为 1，记录长度为 0
- [x] 写入一条 `committed` 记录并重新加载后，`id`、`kind`、`owner`、`phase` 与写入值相同
- [x] `schema_version` 为 2 的文本返回 `MW-LED-001`，目标文件字节与调用前相同
- [x] 目标路径不在隔离根内时被拒绝，该路径不存在

**Verification:**

- [x] `[local:macos] source .env.test && cargo nextest run -p midway-core --test ledger_store` (new)。`2026-12-16 06:10:42 UTC`，4/4 PASS，run `68f47299-43a6-46ab-abdf-dc5bdbacf44b`

**Full-suite trigger:** `T-1: 新增 Ledger 类别、MW-LED-001 与账本文件 schema`

**Dependencies:** `BD-03`。相交文件是 `catalog.rs`。

**Implementation write set:** `crates/midway-core/src/ledger/mod.rs`、`crates/midway-core/src/lib.rs`、`crates/midway-core/src/error/catalog.rs`、`crates/midway-core/src/envelope/mod.rs`、`crates/midway-core/tests/ledger_store.rs`、`crates/midway-core/tests/error_catalog.rs`（既有 `exact` 锁定码表，同卡放行 `MW-LED-001`）、`docs/error-codes.md`、`docs/development/architecture.md`、`tests/INDEX.md`、本文件、`docs/development/plan/plan-status.md`、`docs/development/plan/plan-long.md`（只同步状态计数，不计入落点）、`README.md`（C 组同步当前版本例句，不计入落点）、根 `Cargo.toml`（C 组权威版本）、`Cargo.lock`（只由 `cargo` 刷新，不手改）

**Release write set:** Inherited

**Files likely touched:** 同上

**Docs and compatibility impact:** `docs/error-codes.md` 增加类别 `Ledger`、退出码 50 和 `MW-LED-001`。架构节写明文件名 `resources.json`、字段和「不修改 state.json」。`tests/INDEX.md` 增加 `ledger_store`。无 CLI 与兼容矩阵变更。

**Rollback mode:** immutable-release。已发布的 tag 与 GitHub Release 保留。恢复方式是下一补丁。上一 tag 仍可运行。新错误码与类型只做加法。调用方留在上一补丁。旧二进制忽略 `resources.json`。

**Migration and rollback:** 状态角色是项目/Stack 状态。allowlist 只有隔离根内的 `resources.json`。不创建 `state.json` 或 `config.toml`。旧二进制不读这个新文件。revert 本卡后，已写的测试文件随临时目录消失；用户隔离根在本卡测试中不得被使用。

**Security and privacy:** 写入前使用现有隔离根检查。拒绝根外路径。测试目录来自 `.env.test` 的 `MIDWAY_HOME` 或 `tempfile`，断言不写 `<HOME>/.midway`。

**Estimated scope:** M

**Version increment:** patch（`0.1.34` → `0.1.35`）

**Release boundary:** independent

**C/D coverage from:** self

**Granularity:** `type=implementation; axis=资源账本文件; recovery=immutable-release 下一补丁，tag 与 Release 保留; complete=yes; self-contained=yes; AC=7/8; VER=1/8; landing=3; prod-files=4; scope=M; platforms=linux,macos,windows; deps=BD-03; writeset=序列化于 BD-03; release=independent; split-from=N/A; exception=N/A`

### Task LG-02: 纯对账

**Task type:** implementation

**Lifecycle / Acceptance:** done / complete

**Description:** `reconcile` 根据账本和调用方给的观察列表返回 keep、cleanup、adopt。它不写文件，不扫描操作系统。

**Out of scope:**

- 按计划杀死进程或删除网桥：尚未排期，重启条件见 `DEP-RC-04`
- 观察列表的采集：由未来后端提供，本卡的测试自己构造列表

**Platform set:** linux, macos, windows。本地为 `[local:macos]`。

**Current evidence:**

| 事实 | 证据 |
|---|---|
| `midway-core` 模块列表已包含 `bounds` 与 `ledger`（无运行时契约模块） | `crates/midway-core/src/lib.rs:3-11` |
| 新增 `ErrorCode::UnknownLedgerKind`（`MW-LED-002`、Ledger、exit `50`、不可重试） | `crates/midway-core/src/error/catalog.rs:76` |
| `ledger/mod.rs` 暴露 `pub mod reconcile;` 与六项对账符号，新增 `LedgerError::UnknownKind` 及 `UnknownLedgerKind` 映射（不修改 `lib.rs` 与 `envelope/mod.rs`） | `crates/midway-core/src/ledger/mod.rs:16-21`、`crates/midway-core/src/ledger/mod.rs:106-131` |
| `reconcile` / `reconcile_into` 纯内存比对 `ledger` 与 `observed`，`Committed`/`Pending` 缺失→`Cleanup`、在观测中→`Keep`、`Released` 在观测中→`Cleanup`、未入账观测→`Adopt`；预检全量 `parse_resource_kind`，未知 `kind` 返回 `UnknownKind` 并保持 `plan` 为空且零 I/O / 进程枚举 / 账本改写 | `crates/midway-core/src/ledger/reconcile.rs:10-105` |
| 注册表、架构 `## 资源账本` 与测试索引同步（不修改 `lib.rs`、`envelope/mod.rs`、`state/*`、`config/*`、`bounds/*`、`Cargo.toml` 与 `README.md`，工作区版本保持 `0.1.35`） | `docs/error-codes.md:56`、`docs/error-codes.md:69`、`docs/development/architecture.md:72`、`docs/development/architecture.md:109`、`tests/INDEX.md:25` |
| 本地验收 | `2026-12-16 06:38:34 UTC`，`[local:macos]`。`source .env.test && cargo nextest run -p midway-core --test ledger_reconcile`：5/5 PASS（`06:38:29 UTC`，run `109d95ef-a445-46a3-942d-fbca4b261408`）；`error_catalog` 6/6 PASS（`06:38:30 UTC`，run `823b5360-93f7-45bf-a4ea-02530c879d78`）。源码无禁止构造检查输出 `OK: zero forbidden constructs in core/runtime src`，零命中守卫与 `DIFF_PROSE_CLEAN` 通过，`lib.rs` / `envelope/mod.rs` / `state/*` / `config/*` / `bounds/*` / `Cargo.toml` / `README.md` 未修改，`cargo +nightly fmt --all --check` 与 `cargo clippy --all-targets --all-features -- -D warnings` exit 0，当时工作区版本仍是 `0.1.35`；卡级 ER-05 r2（`2026-12-16` OpenCode run `a999359f-5b28-44f8-9e1e-de78e7311cf6` / `c1397264-fdc1-4eae-8b58-705461a20f97` 与 Hermes run `81f44efe-f45d-4636-a90a-9801a585a6c7` / `c6b0a47b-34cd-42f1-9e9d-df51896d624d` 双审 `PASS`，`0 P0 / 0 P1 / 0 P2`）；`2026-12-16 07:09:40 UTC` 完成 C 组 ①–⑥：① `source .env.test && cargo nextest run --show-progress=none -p midway --test version_surface_sync`（`0.1.35`，`07:07:50 UTC`，4/4 PASS，run `f12e405c-2e31-404e-a672-e7f488e44c0a`）；② 版本 bump 至 `0.1.36`（`Cargo.toml:6`、`README.md:3`、`README.md:40`、`README.md:43`、`README.md:46`、`docs/development/architecture.md:32`）；③–⑥ `run_c3_c6.sh 0.1.36`（`07:08:06..07:09:29 UTC`）：`cargo build` 刷新 `Cargo.lock`、`cargo +nightly fmt --all --check`（`07:08:08 UTC`）与 `cargo clippy --all-targets --all-features -- -D warnings`（`07:08:11 UTC`）exit 0、全量 `source .env.test && cargo nextest run --all --no-fail-fast --retries 2` `168/168 PASS`（2 slow，run `d157b1ab-fab7-4703-8631-12798bef87d4`，`07:09:27 UTC`）、`cargo build --release`（`07:09:27 UTC`）与隔离安装 smoke（`midway 0.1.36` / `"0.1.36"`，`07:09:29 UTC`）；C 组 ⑦–⑨ 已完成：`LOCAL_SHA` = `REMOTE_SHA` = `fc77f7a7dce03e01d0bdbc64990c692149f8255b108d6e423aed6379be0d4ad6`（`CommitDate` `2026-12-16 07:16:21 UTC`，C 组 ⑧ 全量树清单 `entries=163`，两端 SHA-256 同为 `a402b998deffda0c88573a955031cfbb22cefbc8c8b7d135e924c28d81bbd622`），`v0.1.36` 已推送并创建 Release，`publishedAt` `2026-12-16T07:18:42Z`。D 组见下列两行 |
| D 组 `ci.yml` | `2026-12-16 07:32:00 UTC` 核对。run `49742268080`，`event=push`，`headBranch=main`，`headSha=fc77f7a7dce03e01d0bdbc64990c692149f8255b108d6e423aed6379be0d4ad6`，conclusion `success`。`fmt-clippy` `153233500177`；`test (macos-latest)` `153233500475`；`idle-budget (ubuntu-latest)` `153233500531`；`test (ubuntu-latest)` `153233500539`；`test (windows-latest)` `153233500540`；`idle-budget (windows-latest)` `153233500601`；`idle-budget (macos-latest)` `153233500761`；`idle-summary` `153235495976`。均为 success |
| D 组 `release.yml` | 同一核对。run `49742563662`，`event=push`，`headBranch=v0.1.36`，同一 `headSha`，conclusion `success`。`release (ubuntu-latest, x86_64-unknown-linux-gnu, tar.gz)` `153234463131`；`release (windows-latest, x86_64-pc-windows-msvc, zip)` `153234463510`；`release (macos-latest, aarch64-apple-darwin, tar.gz)` `153234463550`；`verify-release (ubuntu-latest, x86_64-unknown-linux-gnu, tar.gz)` `153237810337`；`verify-release (windows-latest, x86_64-pc-windows-msvc, zip)` `153237810358`；`verify-release (macos-latest, aarch64-apple-darwin, tar.gz)` `153237810396`。均为 success |

**Acceptance criteria:**

- [x] phase 为 `committed` 的记录出现在观察列表中时，结果为 `keep`
- [x] phase 为 `committed` 的记录不在观察列表中时，结果为 `cleanup`
- [x] phase 为 `committed` 的记录不在观察列表中时，输入账本的记录数与调用前相同
- [x] 观察列表中的 id 在账本中不存在时，结果为 `adopt`
- [x] phase 为 `pending` 的记录不在观察列表中时，结果为 `cleanup`
- [x] kind 不在 `ADR-RC-07` 的五个值里时返回 `MW-LED-002`
- [x] kind 不在 `ADR-RC-07` 的五个值里时，计划长度为 0

**Verification:**

- [x] `[local:macos] source .env.test && cargo nextest run -p midway-core --test ledger_reconcile` (new)。`2026-12-16 06:38:29 UTC`，5/5 PASS，run `109d95ef-a445-46a3-942d-fbca4b261408`

**Full-suite trigger:** `T-1: 新增 MW-LED-002`

**Dependencies:** `LG-01` 的账本类型与 `Ledger` 类别

**Implementation write set:** `crates/midway-core/src/ledger/reconcile.rs`、`crates/midway-core/src/ledger/mod.rs`、`crates/midway-core/src/error/catalog.rs`、`crates/midway-core/tests/ledger_reconcile.rs`、`crates/midway-core/tests/error_catalog.rs`（既有 `exact` 锁定码表，同卡放行 `MW-LED-002`）、`docs/error-codes.md`、`docs/development/architecture.md`、`tests/INDEX.md`、本文件、`docs/development/plan/plan-status.md`、`docs/development/plan/plan-long.md`（只同步状态计数，不计入落点）、`README.md`（C 组同步当前版本例句，不计入落点）、根 `Cargo.toml`（C 组权威版本）、`Cargo.lock`（只由 `cargo` 刷新，不手改）

**Release write set:** Inherited

**Files likely touched:** 同上

**Docs and compatibility impact:** `docs/error-codes.md` 增加 `MW-LED-002`。架构节写明对账不写文件、不枚举进程。`tests/INDEX.md` 增加 `ledger_reconcile`。无 CLI 与兼容矩阵变更。

**Rollback mode:** immutable-release。已发布的 tag 与 GitHub Release 保留。恢复方式是下一补丁。上一 tag 仍可运行。新错误码与类型只做加法。调用方留在上一补丁。旧二进制忽略 `resources.json`。

**Migration and rollback:** 不写 `resources.json`。输入值由测试放在栈上。

**Estimated scope:** M

**Version increment:** patch（`0.1.35` → `0.1.36`）

**Release boundary:** independent

**C/D coverage from:** self

**Granularity:** `type=implementation; axis=纯对账; recovery=immutable-release 下一补丁，tag 与 Release 保留; complete=yes; self-contained=yes; AC=7/8; VER=1/8; landing=2; prod-files=3; scope=M; platforms=linux,macos,windows; deps=LG-01; writeset=序列化于 LG-01; release=independent; split-from=N/A; exception=N/A`

### Task GS-01: GUI 三栈对照

**Task type:** spike

**Lifecycle / Acceptance:** done / complete

**Description:** 用公开资料比较 GPUI、Tauri、Iced，并写明 IPC v1 事件帧不能携带容器 id。本卡不选定框架，时限 2 人日。任务编号是 `GS-01`。产物路径沿用能力编号 `UI-01`，文件仍是 `docs/development/ui-01-spike.md`。

**Out of scope:**

- 选定框架并改生产依赖：尚未排期，重启条件见 `DEP-RC-05`
- 三端安装包体积和空闲 RSS 测量：尚未排期，重启条件见 `DEFER-RC-06`
- 原型 crate：永久非目标，理由见 `ADR-RC-08`

**Platform set:** agnostic。文档不按平台声称已测量。

**Current evidence:**

| 事实 | 证据 |
|---|---|
| 无 GUI crate，三端仍把图形界面标为 unsupported | `COMPOSE_COMPATIBILITY.md:41-43` |
| 帧字段 `detail` 来自 `RedactedString` 的 `Display` | `crates/midway-daemon/src/events.rs:93-99`、`crates/midway-core/src/redaction/mod.rs:35-38` |
| `docs/development/ui-01-spike.md` 范围与无选型/无测量声明（`本计划不选定框架`、`ADR-RC-08`、`DEFER-RC-05`、`DEFER-RC-06`、`Platform set: agnostic`） | `docs/development/ui-01-spike.md:1-7` |
| `## GPUI`（`打包模型`、`空闲资源`、`终端输入`、`可访问性`、`事件游标` 与固定事件句） | `docs/development/ui-01-spike.md:9-43`、`docs/development/ui-01-spike.md:37` |
| `## Tauri`（`打包模型`、`空闲资源`、`终端输入`、`可访问性`、`事件游标` 与固定事件句） | `docs/development/ui-01-spike.md:45-104`、`docs/development/ui-01-spike.md:100` |
| `## Iced`（`打包模型`、`空闲资源`、`终端输入`、`可访问性`、`事件游标` 与固定事件句） | `docs/development/ui-01-spike.md:106-138`、`docs/development/ui-01-spike.md:134` |
| 本地验收 | `2026-12-16 07:32:00 UTC`（`07:45:00 UTC` 修订关闭 r1 P2-01），`agnostic` / `[local:macos]`。两项 `GS-01` Python 验收脚本均输出 `OK`；`libra --no-pager status --short` 严格仅含 `{docs/development/ui-01-spike.md, docs/development/plan/plan-20261214-runtime-contract.md, docs/development/plan/plan-status.md}`（故意未修改 `plan-long.md`，留待 `HO-01` 同步）；`SPIKE_PROSE_CLEAN`、`LITERAL_DIFF_PROSE_CLEAN`、`hygiene` 与 `consistency` 通过；`no-release` 不改动 `src` / `Cargo.toml` / `Cargo.lock`，工作区版本保持 `0.1.36`；`GS-01` 卡级 ER-05 r2 双审 `PASS`（OpenCode `tmp/midway-rc-plan/opencode-review-gs01-r2.md` mtime `07:53:34 UTC` 与 Hermes `tmp/midway-rc-plan/hermes-review-gs01-r2.md` mtime `07:52:41 UTC`，`0 P0 / 0 P1 / 0 P2`，被审计划 `7ed8a3f2eb566e53489713e05d4dd06e630e4dbdb977f2832f235e7b2b80e788` 等 4 个文件，两项脚本均为 `OK`）；C 组 ⑦–⑧ 于 `2026-12-16 07:54:41 UTC` 提交并推送（`LOCAL_SHA` = `REMOTE_SHA` = `4666e2305472d5f62cc41e8e87b96c3059bcbd158c1ef9c479eb88fcb71669ac`，`CommitDate` `2026-12-16 07:54:41 UTC`，CI `49748129528` 创建于 `07:55:04 UTC`，C 组 ⑧ 全量树清单 `entries=164`，两端 SHA-256 同为 `87e39bd1ece9e761c268add03ea3280afb7d4ec37f03c5427956079a04d5066e`，`no-release` 不建 tag；原记账曾将 `07:55:00 UTC` 写为审结待推送时刻并已按实测更正）；`2026-12-16 08:06:00 UTC` 登记 D 组见下行 |
| D 组 `ci.yml` | `2026-12-16 08:06:00 UTC` 核对。run `49748129528`，`event=push`，`headBranch=main`，`headSha=4666e2305472d5f62cc41e8e87b96c3059bcbd158c1ef9c479eb88fcb71669ac`，conclusion `success`。`fmt-clippy` `153252633398`；`idle-budget (windows-latest)` `153252633642`；`idle-budget (macos-latest)` `153252633806`；`test (windows-latest)` `153252633823`；`test (macos-latest)` `153252633866`；`test (ubuntu-latest)` `153252633868`；`idle-budget (ubuntu-latest)` `153252633945`；`idle-summary` `153256579545`。均为 success（`no-release`，不运行 `release.yml`） |

**Acceptance criteria:**

- [x] `docs/development/ui-01-spike.md` 有二级标题 GPUI、Tauri、Iced
- [x] 三节的三级标题「打包模型」之下都有非空正文
- [x] 三节的三级标题「空闲资源」之下都有非空正文
- [x] 三节的三级标题「终端输入」之下都有非空正文
- [x] 三节的三级标题「可访问性」之下都有非空正文
- [x] 三节的三级标题「事件游标」之下都包含「IPC v1 的事件 detail 恒为 [REDACTED]，容器 id 不在事件帧上」
- [x] 文档包含「本计划不选定框架」

**Verification:**

- [x] `[local:macos]` (new) `2026-12-16 07:32:00 UTC`，`OK`
  ```bash
  python3 - <<'PY'
  import sys
  from pathlib import Path
  text = Path("docs/development/ui-01-spike.md").read_text(encoding="utf-8")
  if "本计划不选定框架" not in text:
      sys.exit("FAIL: framework sentence")
  parts = []
  cur = None
  buf = []
  for line in text.splitlines():
      if line.startswith("## ") and not line.startswith("### "):
          if cur is not None:
              parts.append((cur, buf))
          cur = line[3:].strip()
          buf = []
      else:
          buf.append(line)
  if cur is not None:
      parts.append((cur, buf))
  if [title for title, _ in parts] != ["GPUI", "Tauri", "Iced"]:
      sys.exit("FAIL: h2")
  sentence = "IPC v1 的事件 detail 恒为 [REDACTED]，容器 id 不在事件帧上"
  for title, body in parts:
      subs = []
      heading = None
      block = []
      for line in body:
          if line.startswith("### "):
              if heading is not None:
                  subs.append((heading, block))
              heading = line[4:].strip()
              block = []
          else:
              block.append(line)
      if heading is not None:
          subs.append((heading, block))
      found = {name: "\n".join(lines).strip() for name, lines in subs}
      for name in ("打包模型", "空闲资源", "终端输入", "可访问性"):
          if not found.get(name, ""):
              sys.exit("FAIL: " + title + " " + name)
      if sentence not in found.get("事件游标", ""):
          sys.exit("FAIL: " + title + " cursor")
  print("OK")
  PY
  ```
- [x] `[local:macos]` (new) `2026-12-16 07:32:00 UTC`，`OK`
  ```bash
  python3 - <<'PY'
  import subprocess
  import sys
  proc = subprocess.run(
      ["libra", "--no-pager", "status", "--short", "--branch"],
      capture_output=True,
      text=True,
  )
  if proc.returncode != 0:
      sys.exit(proc.returncode or 1)
  allow = {
      "docs/development/ui-01-spike.md",
      "docs/development/plan/plan-20261214-runtime-contract.md",
      "docs/development/plan/plan-status.md",
  }
  saw = False
  for line in proc.stdout.splitlines():
      if not line or line.startswith("#"):
          continue
      path = line.split()[-1]
      if path not in allow:
          sys.exit("FAIL: " + path)
      if path == "docs/development/ui-01-spike.md":
          saw = True
  if not saw:
      sys.exit("FAIL: spike doc missing from status")
  print("OK")
  PY
  ```

**Full-suite trigger:** `N/A（no-release：不执行 C 组 ④）`

**Dependencies:** `LG-02`。事件句以 `ADR-RC-05` 与 `ADR-RC-08` 为准。

**Deliverables:** `docs/development/ui-01-spike.md`

**Implementation write set:** `docs/development/ui-01-spike.md`、本文件、`docs/development/plan/plan-status.md`

**Release write set:** `N/A`

**Files likely touched:** 同上

**Docs and compatibility impact:** 只新增 `docs/development/ui-01-spike.md`。不改命令文档、`COMPOSE_COMPATIBILITY.md`、`docs/error-codes.md`。

**Rollback mode:** revert

**Estimated scope:** M

**Version increment:** `N/A`。产物随本卡推送到 `main`，不建 tag。

**Release boundary:** no-release

**C/D coverage from:** self

**Granularity:** `type=spike; axis=GUI 三栈对照; recovery=删除 docs/development/ui-01-spike.md; complete=yes; self-contained=yes; AC=7/8; VER=2/8; landing=0; prod-files=0; scope=M; platforms=agnostic; deps=LG-02; writeset=序列化于 LG-02; release=no-release; split-from=N/A; exception=N/A`

### Task FIX-02: 公开日志游标位置读写原语

**Task type:** implementation

**Lifecycle / Acceptance:** done / complete

**Description:** 自 `FIX-01` 拆出（`ER-10` 前滚修复后依 `FIX-01` r1 OpenCode `P1-01` 与 `FIX-02` r1 OpenCode `P2-02` 拆分）。在 `crates/midway-runtime` 公开暴露 `LogCursor::from_position(last_seq: u64)`、`position(self) -> u64` 与 `set_position(&mut self, last_seq: u64)`，使外部后端与测试不借用 `FakeRuntime` 即可独立维护多订阅读位置、断点续读、判断流尾与恢复滞后。

**Out of scope:**

- 公开暴露 `ContainerId::from_raw(u64)` 与实现完整 crate 外部 27 方法 `RuntimeAdapter`：拆出至 `FIX-03`（`v0.1.42`）；`RuntimeAdapter` 27 项方法定义与 `FakeRuntime` 委托分由 `FIX-01`（`v0.1.38`）、`FIX-05`（`v0.1.39`）、`FIX-04`（`v0.1.40`）与 `FIX-06`（`v0.1.41`）依次交付
- 修改 `FakeRuntime` 既有行为、错误码、事件名称或日志环内部实现：`crates/midway-runtime/src/logs/mod.rs:1-168` 与 `fake/mod.rs` 保持不变
- 任何真实宿主容器、VM、网络、端口或文件系统实现：延后至 `DEFER-RC-02`
- 新增 Cargo 依赖：仍只依赖 `midway-core`、`serde`、`thiserror`

**Platform set:** linux, macos, windows。本地为 `[local:macos]`。

**Current evidence:**

| 事实 | 证据 |
|---|---|
| `crates/midway-runtime/src/logs/mod.rs` 保留 `:1-168` 零行号偏移并在末尾追加 `LogCursor::from_position`、`position` 与 `set_position` | `crates/midway-runtime/src/logs/mod.rs:40-50`、`crates/midway-runtime/src/logs/mod.rs:170-185` |
| `crates/midway-runtime/src/lib.rs` 已重导出 `LogCursor`、`LogEntry` 与 `LogEvent`（`FIX-01` 增补 `adapter` 后按 ER-02 自 `:24` 顺移至 `:26`）；normal 依赖保持 `midway-core`、`serde`、`thiserror` | `crates/midway-runtime/src/lib.rs:26`、`crates/midway-runtime/Cargo.toml:11-14` |
| `crates/midway-runtime/tests/runtime_log_cursor.rs` 不引入 `FakeRuntime` 与 `ContainerId`，以纯外部有界环验证游标初值、独立复制、断点续读、流尾与滞后报告 | `crates/midway-runtime/tests/runtime_log_cursor.rs:1-107` |
| `docs/development/architecture.md` `## 运行时契约` 与 `tests/INDEX.md` 已同步登记公开游标原语与 `runtime_log_cursor` target | `docs/development/architecture.md:64`、`tests/INDEX.md:43` |
| 本地验收 | `2026-12-16 09:46:00 UTC`，`[local:macos]`。依 `FIX-02` r1 意见将 `lifecycle/mod.rs` 还原回 `HEAD` 并把 `tests/runtime_primitives.rs` 替换为 `tests/runtime_log_cursor.rs`：`source .env.test && cargo nextest run -p midway-runtime --test runtime_log_cursor`：3/3 PASS（首跑 run `e8a81c54-7257-4c8a-9ef4-5c0cbf3b9c65`；`10:05:00 UTC` 复跑 run `680670ed-e484-4a86-a20e-3102e100add2`）；`cargo +nightly fmt --all --check` 与 `cargo clippy --all-targets --all-features -- -D warnings` exit 0；零命中守卫输出 `OK: zero hits`；源码无禁止构造检查输出 `OK: zero forbidden constructs in core/runtime src`。历史评审：`FIX-02` ER-05 r2（OpenCode `FAIL 0/0/3`、Hermes `FAIL 0/0/4`，`docs/development/plan/plan-20261214-runtime-contract.md:2589-2590`）、r3（OpenCode `FAIL 0/0/3`、Hermes `FAIL 0/0/3`，`docs/development/plan/plan-20261214-runtime-contract.md:2591-2592`）与 r4（OpenCode `FAIL 0/0/2`、Hermes `FAIL 0/0/3`，`docs/development/plan/plan-20261214-runtime-contract.md:2593-2594`）均确认游标实现、8 条 AC 与 `runtime_log_cursor` 3/3 独立通过；`2026-12-16 14:49:00 UTC` 完成 `EX-01` 追认与 r4 余项闭环后，`FIX-02` ER-05 r5 双审（OpenCode `PASS 0/0/0` run `602663aa-c344-4613-affd-a515f13deb78`、Hermes `PASS 0/0/0` run `ff0a3b7a-f167-49ce-9532-b4e6c09521c6`，`docs/development/plan/plan-20261214-runtime-contract.md:2595-2596`）一致通过。C 组：① `0.1.36` 上 `version_surface_sync` 4/4 PASS（run `54d81582-4757-4a3c-83ce-fddf4abec814`）；② `15:11:36 UTC` bump 至 `0.1.37`（`Cargo.toml:6`、`README.md:3`、`README.md:40`、`README.md:43`、`README.md:46`、`docs/development/architecture.md:32`）；③ `15:11:43..15:11:44 UTC` 刷新 `Cargo.lock`；④ `15:11:44..15:13:07 UTC` `fmt`、`clippy` exit 0 与全量 `nextest` `171/171 PASS`（2 slow：`macos_cpu`、`macos_rss`，run `89026f60-2489-463a-9b64-f0beb00d91d4`）；⑤ `15:13:07 UTC` `cargo build --release` exit 0；⑥ `15:13:07..15:13:08 UTC` 隔离安装冒烟 `midway 0.1.37` / `{"schema_version":"1","ok":true,"data":{"version":"0.1.37"}}`；⑦ `15:14:29 UTC` 提交 `3ff1331da991f8bfcaecba73b48d78758cff716afbfc10176fad767ec6caba78`（Signed-off-by + PGP）；⑧ `LOCAL_SHA`=`REMOTE_SHA`=`3ff1331da...`，清单 `entries=165` 两端 SHA-256 同为 `a1ca637a375f0670e4cecd622f7000cf311ea03d43d448f8cd2d1e6cf828bc80`；⑨ `v0.1.37` Release `publishedAt` `2026-12-16T15:15:52Z`，D 组见下两行 |
| D 组 `ci.yml` | `2026-12-16 17:31:08 UTC` 核对。run `49830037879`，`event=push`，`headBranch=main`，`headSha=3ff1331da991f8bfcaecba73b48d78758cff716afbfc10176fad767ec6caba78`，conclusion `success`。`idle-budget (macos-latest)` `153634192275`；`idle-budget (ubuntu-latest)` `153634194160`；`test (windows-latest)` `153634195737`；`idle-budget (windows-latest)` `153634195798`；`fmt-clippy` `153634268487`；`test (macos-latest)` `153634279860`；`test (ubuntu-latest)` `153634298414`；`idle-summary` `153637316348`（共 8/8 `success`） |
| D 组 `release.yml` | `2026-12-16 15:24:52 UTC` 核对。run `49830280683`，`event=push`，`headBranch=v0.1.37`，`headSha=3ff1331da991f8bfcaecba73b48d78758cff716afbfc10176fad767ec6caba78`，conclusion `success`。`release (windows-latest, x86_64-pc-windows-msvc, zip)` `153536097019`；`release (ubuntu-latest, x86_64-unknown-linux-gnu, tar.gz)` `153536097994`；`release (macos-latest, aarch64-apple-darwin, tar.gz)` `153536098032`；`verify-release (ubuntu-latest, x86_64-unknown-linux-gnu, tar.gz)` `153541286234`；`verify-release (windows-latest, x86_64-pc-windows-msvc, zip)` `153541286346`；`verify-release (macos-latest, aarch64-apple-darwin, tar.gz)` `153541286348`（共 6/6 `success`） |

**Acceptance criteria:**

- [x] 公开的 `LogCursor::new()` 初始游标经 `position()` 读回 `0`
- [x] 公开的 `LogCursor::from_position(seq)` 构造的游标经 `position()` 读回传入的 `seq`
- [x] 复制 `LogCursor` 后调用副本的 `set_position(next)`，副本 `position()` 更新为 `next`
- [x] 复制 `LogCursor` 后修改副本位置，原游标 `position()` 保持复制前数值
- [x] 两个外部独立 `LogCursor` 订阅同一有界日志流时各自按序读取全量条目
- [x] 保存的 `LogCursor` 断点副本在另一游标前进后仍从断点继续读取后续条目
- [x] 外部游标读至最新条目之后再次读取外部有界日志流返回 `None`
- [x] 旧条目淘汰后，滞后 `LogCursor` 再次读取外部有界日志流返回 `LogEvent::Lagged { missed, next_seq }`

**Verification:**

- [x] `[local:macos] source .env.test && cargo nextest run -p midway-runtime --test runtime_log_cursor` (new)。`2026-12-16 09:46:00 UTC`，3/3 PASS，run `e8a81c54-7257-4c8a-9ef4-5c0cbf3b9c65`
- [x] `[local:macos] bash -ec 'if rg -n "docker\.sock|podman|orbstack" crates/midway-runtime; then echo "FAIL: forbidden pattern found"; exit 1; else rc=$?; if [ "$rc" -ne 1 ]; then echo "ERROR: rg failed with exit $rc"; exit "$rc"; fi; echo "OK: zero hits"; fi'`。`2026-12-16 09:46:00 UTC`，输出 `OK: zero hits`

**Full-suite trigger:** `T-1: 新增公开 LogCursor 位置读写原语`

**Dependencies:** `GS-01`

**Implementation write set:** `crates/midway-runtime/src/logs/mod.rs`、`crates/midway-runtime/tests/runtime_log_cursor.rs`、`docs/development/architecture.md`、`tests/INDEX.md`、本文件、`docs/development/plan/plan-status.md`、`docs/development/plan/plan-long.md`、`README.md`（C 组同步当前版本例句，不计入落点）、根 `Cargo.toml`（C 组权威版本）、`Cargo.lock`（只由 `cargo` 刷新，不手改）

**Release write set:** Inherited

**Files likely touched:** 同上

**Docs and compatibility impact:** `docs/development/architecture.md:64` 增补一句说明 `LogCursor` 位置读写原语（`from_position`、`position`、`set_position`）公开暴露。`tests/INDEX.md:43` 登记 `runtime_log_cursor` 行，平台集 `linux, macos, windows`，gate 为 `.env.test`。无新错误码、无 IPC 协议与 CLI 文档变更。

**Rollback mode:** immutable-release。已发布的 tag 与 GitHub Release 保留。恢复方式是下一补丁。上一 tag 仍可运行。新公开构造方法只做加法。

**Estimated scope:** M

**Version increment:** patch（`0.1.36` → `0.1.37`）

**Release boundary:** independent

**C/D coverage from:** self

**Granularity:** `type=implementation; axis=公开日志游标位置读写原语; recovery=immutable-release 下一补丁，tag 与 Release 保留; complete=yes; self-contained=yes; AC=8/8; VER=2/8; landing=1; prod-files=1; scope=M; platforms=linux,macos,windows; deps=GS-01; writeset=序列化于 GS-01; release=independent; split-from=FIX-01; exception=N/A`

### Task FIX-01: 同步运行时适配器核心 trait 与生命周期委托

**Task type:** implementation

**Lifecycle / Acceptance:** done / complete

**Description:** 已拆出 `FIX-02`、`FIX-05`、`FIX-04`、`FIX-06` 与 `FIX-03`。在 `crates/midway-runtime` 暴露同步且对象安全的 `RuntimeAdapter` trait，由 `FakeRuntime` 委托实现核心 8 项方法（`status`、`query`、`create`、`start`、`stop`、`delete`、`inspect`、`list`），覆盖状态查询、未声明能力拒绝与容器生命周期状态迁移与查询（`ER-10` 前滚修复 `HO-01` ER-05 r2 `P1-01`）。前置 `FIX-02`（`v0.1.37`）与本卡（`v0.1.38`）均已完成 D 组 14/14 并闭环为 `done / complete`。

**Out of scope:**

- 有界执行 `exec` 与四项生命周期事件下沉 `*_with_sink`：拆出至 `FIX-05`（`v0.1.39`）
- `RuntimeAdapter` 扩展方法（PTY、挂载、端口、网络）：拆出至 `FIX-04`（`v0.1.40`）
- `RuntimeAdapter` 可观测方法（日志、采样、健康）：拆出至 `FIX-06`（`v0.1.41`）
- 公开暴露 `ContainerId::from_raw` 与 crate 外部无 `FakeRuntime` 全链路 `RuntimeAdapter` 测试：拆出至 `FIX-03`（`v0.1.42`）
- 新增或修改 `FakeRuntime` 既有行为、错误码、事件名称或取消/能力语义：已有 `RT-12..RT-11` 保持不变
- 任何真实宿主容器、VM、网络、端口或文件系统实现：延后至 `DEFER-RC-02`
- 新增 Cargo 依赖：仍只依赖 `midway-core`、`serde`、`thiserror`

**Platform set:** linux, macos, windows。本地为 `[local:macos]`。

**Current evidence:**

| 事实 | 证据 |
|---|---|
| `crates/midway-runtime/src/adapter/mod.rs` 新增公开同步对象安全 `RuntimeAdapter` trait（`FIX-01` 交付核心 8 项方法；`FIX-04` 增补导入与方法后顺移至 `:16-39`，仅引用公开契约类型） | `crates/midway-runtime/src/adapter/mod.rs:16-39` |
| `crates/midway-runtime/src/lib.rs` 按字母序插入 `mod adapter;`（`:3`）与 `pub use adapter::RuntimeAdapter;`（`:17`），normal 依赖保持 `midway-core`、`serde`、`thiserror` | `crates/midway-runtime/src/lib.rs:1-31`、`crates/midway-runtime/Cargo.toml:11-14` |
| `crates/midway-runtime/src/fake/mod.rs` 保留 `:1-453` 零改动，在末尾追加 `impl crate::adapter::RuntimeAdapter for FakeRuntime` 委托 8 项核心方法（`:455-486`） | `crates/midway-runtime/src/fake/mod.rs:61-185`、`crates/midway-runtime/src/fake/mod.rs:455-486` |
| `crates/midway-runtime/tests/runtime_adapter.rs` 以 `&mut dyn RuntimeAdapter` 与泛型 `R: RuntimeAdapter` 覆盖本卡 8 条单谓词 AC | `crates/midway-runtime/tests/runtime_adapter.rs:1-157` |
| `docs/development/architecture.md` 与 `tests/INDEX.md` 已同步登记核心 8 方法 trait 委托与 `runtime_adapter` target | `docs/development/architecture.md:64`、`tests/INDEX.md:44` |
| 本地验收 | `2026-12-16 17:36:37 UTC`，`[local:macos]`。`source .env.test && cargo nextest run --show-progress=none -p midway-runtime --test runtime_adapter`：8/8 PASS（run `df4bc23f-47d0-4064-bdc1-f9a9c07b597a`）；`cargo +nightly fmt --all --check` 与 `cargo clippy --all-targets --all-features -- -D warnings` exit 0；源码无禁止构造检查与 `docker.sock`/`podman`/`orbstack` 零命中守卫均为 0 命中。历史评审：`FIX-01` ER-05 r2（OpenCode `FAIL 0/0/4` nextest run `f7db247c-8e6c-4e31-a321-3e25a9b8247b`、Hermes `FAIL 0/0/3` nextest run `367b1691-9e63-4af2-b1a6-8d9d232e46e0`，`docs/development/plan/plan-20261214-runtime-contract.md:2597-2598`）均确认本卡核心 8 方法代码与 8/8 AC 通过；`2026-12-16 17:43:00 UTC` 闭环 r2 文档一致项后，`FIX-01` ER-05 r3 双审（OpenCode `PASS 0/0/0` run `8cec50ac-becc-443e-9023-6b37bac87ed6`、Hermes `PASS 0/0/0` run `10a14d0f-8f04-40a5-95ae-d8762913d531`，`docs/development/plan/plan-20261214-runtime-contract.md:2599-2600`）一致通过。C 组：① `0.1.37` 上 `version_surface_sync` 4/4 PASS（run `6d026d9b-6bd7-49a7-b405-a74c7fbe1ec9`）；② `17:49:23 UTC` bump 至 `0.1.38`（`Cargo.toml:6`、`README.md:3`、`README.md:40`、`README.md:43`、`README.md:46`、`docs/development/architecture.md:32`）；③ `17:49:29 UTC` 刷新 `Cargo.lock`；④ `17:49:31..17:50:51 UTC` `fmt`、`clippy` exit 0 与全量 `nextest` `179/179 PASS`（2 slow：`macos_cpu`、`macos_rss`，run `da3aff2c-a58c-4f62-9774-2d98f9628446`）；⑤ `17:50:51 UTC` `cargo build --release` exit 0；⑥ `17:50:51..17:50:52 UTC` 隔离安装冒烟 `midway 0.1.38` / `{"schema_version":"1","ok":true,"data":{"version":"0.1.38"}}`；⑦ `17:55:19 UTC` 提交 `4dc36d33792ff55dbcd59aa0170af2a7743d100c63c54384887b416c571d40c4`（Signed-off-by + PGP）；⑧ `LOCAL_SHA`=`REMOTE_SHA`=`4dc36d33...`，清单 `entries=168` 两端 SHA-256 同为 `d9d642b04bfb1da9cbe2624582a20ab273f8794f7f9ceb9d63eadc0bbf8c0f6a`；⑨ `v0.1.38` Release `publishedAt` `2026-12-16T17:56:30Z`，D 组见下两行 |
| D 组 `ci.yml` | `2026-12-17 02:11:44 UTC` 核对。run `49865244384`，`event=push`，`headBranch=main`，`headSha=4dc36d33792ff55dbcd59aa0170af2a7743d100c63c54384887b416c571d40c4`，conclusion `success`。`idle-budget (macos-latest)` `153736839938`；`test (macos-latest)` `153736842035`；`test (ubuntu-latest)` `153736843405`；`test (windows-latest)` `153736843566`；`idle-budget (windows-latest)` `153736844379`；`idle-budget (ubuntu-latest)` `153736922144`；`fmt-clippy` `153736941688`；`idle-summary` `153739195027`（共 8/8 `success`） |
| D 组 `release.yml` | `2026-12-17 02:11:44 UTC` 核对。run `49865425397`，`event=push`，`headBranch=v0.1.38`，`headSha=4dc36d33792ff55dbcd59aa0170af2a7743d100c63c54384887b416c571d40c4`，conclusion `success`。`release (macos-latest, aarch64-apple-darwin, tar.gz)` `153661168120`；`release (ubuntu-latest, x86_64-unknown-linux-gnu, tar.gz)` `153661168601`；`release (windows-latest, x86_64-pc-windows-msvc, zip)` `153661168751`；`verify-release (macos-latest, aarch64-apple-darwin, tar.gz)` `153665883990`；`verify-release (ubuntu-latest, x86_64-unknown-linux-gnu, tar.gz)` `153665884320`；`verify-release (windows-latest, x86_64-pc-windows-msvc, zip)` `153665884383`（共 6/6 `success`） |

**Acceptance criteria:**

- [x] `midway_runtime::RuntimeAdapter` 为公开同步对象安全 trait，可经 `&mut dyn RuntimeAdapter` 调用 `status()`
- [x] `RuntimeAdapter` 本卡 8 项方法签名仅使用本 crate 公开契约类型，不含宿主句柄
- [x] 经泛型 `R: RuntimeAdapter` 调用 `FakeRuntime::create` 后由 `inspect` 返回 `ContainerState::Created`
- [x] 经泛型 `R: RuntimeAdapter` 对已创建容器调用 `FakeRuntime::start` 后由 `inspect` 返回 `ContainerState::Running`
- [x] 经泛型 `R: RuntimeAdapter` 对运行中容器调用 `FakeRuntime::stop` 后由 `inspect` 返回 `ContainerState::Stopped`
- [x] 经泛型 `R: RuntimeAdapter` 调用 `FakeRuntime::list` 返回当前已创建容器列表
- [x] 经泛型 `R: RuntimeAdapter` 调用 `FakeRuntime::delete` 后再次 `inspect` 同一标识返回 `MW-RT-003`
- [x] 经 `&mut dyn RuntimeAdapter` 在 `RuntimeCaps::none()` 下调用 `query` 返回 `MW-RT-001`

**Verification:**

- [x] `[local:macos] source .env.test && cargo nextest run -p midway-runtime --test runtime_adapter` (new)。`2026-12-16 17:36:37 UTC`，8/8 PASS，run `df4bc23f-47d0-4064-bdc1-f9a9c07b597a`
- [x] `[local:macos] bash -ec 'if rg -n "docker\.sock|podman|orbstack" crates/midway-runtime; then echo "FAIL: forbidden pattern found"; exit 1; else rc=$?; if [ "$rc" -ne 1 ]; then echo "ERROR: rg failed with exit $rc"; exit "$rc"; fi; echo "OK: zero hits"; fi'`。`2026-12-16 17:36:37 UTC`，输出 `OK: zero hits`

**Full-suite trigger:** `T-1: 新增公开 RuntimeAdapter trait 核心 8 项方法与 FakeRuntime 适配实现`

**Dependencies:** `FIX-02`

**Implementation write set:** `crates/midway-runtime/src/adapter/mod.rs`、`crates/midway-runtime/src/fake/mod.rs`、`crates/midway-runtime/src/lib.rs`、`crates/midway-runtime/tests/runtime_adapter.rs`、`docs/development/architecture.md`、`tests/INDEX.md`、本文件、`docs/development/plan/plan-status.md`、`docs/development/plan/plan-long.md`、`README.md`（C 组同步当前版本例句，不计入落点）、根 `Cargo.toml`（C 组权威版本）、`Cargo.lock`（只由 `cargo` 刷新，不手改）

**Release write set:** Inherited

**Files likely touched:** 同上

**Docs and compatibility impact:** `docs/development/architecture.md:64` 增补一句说明 `RuntimeAdapter` 核心 8 项方法暴露与 `FakeRuntime` 实现。`tests/INDEX.md:44` 增加 `runtime_adapter` 行，平台集 `linux, macos, windows`，gate 为 `.env.test`。无新错误码、无 IPC 协议与 CLI 文档变更。

**Rollback mode:** immutable-release。已发布的 tag 与 GitHub Release 保留。恢复方式是下一补丁。上一 tag 仍可运行。新 trait 与类型只做加法。

**Estimated scope:** M

**Version increment:** patch（`0.1.37` → `0.1.38`）

**Release boundary:** independent

**C/D coverage from:** self

**Granularity:** `type=implementation; axis=同步运行时适配器核心 trait 与生命周期委托; recovery=immutable-release 下一补丁，tag 与 Release 保留; complete=yes; self-contained=yes; AC=8/8; VER=2/8; landing=2; prod-files=3; scope=M; platforms=linux,macos,windows; deps=FIX-02; writeset=序列化于 FIX-02; release=independent; split-from=N/A; exception=N/A`

### Task FIX-05: 同步运行时适配器有界执行与生命周期事件下沉

**Task type:** implementation

**Lifecycle / Acceptance:** done / complete

**Description:** 自 `FIX-01` 拆出（`2026-12-16 10:25:00 UTC` 依 `G-03`/`G-09` 与 `FIX-02` r3 `P2-02` 拆分）。向 `RuntimeAdapter` 与 `FakeRuntime` 增补有界执行与生命周期事件下沉 5 项方法（`exec`、`create_with_sink`、`start_with_sink`、`stop_with_sink`、`delete_with_sink`），逐项以单谓词验证执行输出、提交前取消错误码与四类生命周期事件下沉。前置 `FIX-01`（`v0.1.38`）与本卡（`v0.1.39`）均已完成 D 组 14/14 并闭环为 `done / complete`。

**Out of scope:**

- 修改 `FIX-01` 引入的核心 8 项 `RuntimeAdapter` 方法签名或既有 `FakeRuntime` 行为：已有 `RT-12..RT-11` 与 `FIX-01` 保持不变
- `RuntimeAdapter` 扩展方法（PTY、挂载、端口、网络）：由 `FIX-04`（`v0.1.40`）交付
- `RuntimeAdapter` 可观测方法（日志、采样、健康）：由 `FIX-06`（`v0.1.41`）交付
- 公开暴露 `ContainerId::from_raw` 与 crate 外部无 `FakeRuntime` 全链路 `RuntimeAdapter` 测试：由 `FIX-03`（`v0.1.42`）交付
- 任何真实宿主容器、VM、网络、端口或文件系统实现：延后至 `DEFER-RC-02`
- 新增 Cargo 依赖：仍只依赖 `midway-core`、`serde`、`thiserror`

**Platform set:** linux, macos, windows。本地为 `[local:macos]`。

**Current evidence:**

| 事实 | 证据 |
|---|---|
| `crates/midway-runtime/src/adapter/mod.rs` 按字母序引入 `events`/`exec` 并在 `RuntimeAdapter` 末尾追加 5 项同步对象安全方法（`exec`、`create_with_sink`、`start_with_sink`、`stop_with_sink`、`delete_with_sink`；`FIX-04` 增补导入与方法后顺移至 `:41-71`），保留前 8 项签名与 `lib.rs` 不变 | `crates/midway-runtime/src/adapter/mod.rs:41-71`、`crates/midway-runtime/src/lib.rs:17`、`crates/midway-runtime/Cargo.toml:11-14` |
| `crates/midway-runtime/src/fake/mod.rs` 保留 `:1-453` 零改动，并在 `impl crate::adapter::RuntimeAdapter for FakeRuntime` 末尾委托实现 5 项新方法（`:488-523`） | `crates/midway-runtime/src/fake/mod.rs:128-199`、`crates/midway-runtime/src/fake/mod.rs:488-523`、`crates/midway-runtime/src/events/mod.rs:62-77` |
| `crates/midway-runtime/tests/runtime_adapter_exec_events.rs` 经泛型 `R: RuntimeAdapter` 与 `&mut dyn RuntimeAdapter` 验证本卡 8 条单谓词 AC | `crates/midway-runtime/tests/runtime_adapter_exec_events.rs:1-174` |
| `docs/development/architecture.md` 与 `tests/INDEX.md` 已同步登记 `exec` 与四项 `*_with_sink` 委托及 `runtime_adapter_exec_events` target | `docs/development/architecture.md:64`、`tests/INDEX.md:45` |
| 本地验收 | `2026-12-17 02:11:44 UTC`，`[local:macos]`。同 Rex session 下 Codex（`crates/midway-runtime/src/adapter/mod.rs`）、Grok（`crates/midway-runtime/src/fake/mod.rs:488-523`）、Claude（`crates/midway-runtime/tests/runtime_adapter_exec_events.rs`）与 Pi（`docs/development/architecture.md:64`、`tests/INDEX.md:45`）并行交付；`source .env.test && cargo nextest run --show-progress=none -p midway-runtime --test runtime_adapter_exec_events`：8/8 PASS（`02:11:15 UTC`，run `1d5ed4c9-6155-402e-aba9-21cedaaac2f7`）；`cargo +nightly fmt --all --check` 与 `cargo clippy --all-targets --all-features -- -D warnings` exit 0；`crates/midway-runtime/src/fake/mod.rs:1-453` 与 `HEAD` 字节一致；源码无禁止构造检查输出 `OK: zero forbidden constructs in core/runtime src`、零命中守卫输出 `OK: zero hits`。`FIX-05` ER-05 双审（OpenCode `PASS 0/0/0` run `984e3e06-61ab-4e0f-8718-31f57b62d003`、Hermes `PASS 0/0/0` run `0f5c26b2-fc08-4a74-b546-0ab9a28bc6fc`，`docs/development/plan/plan-20261214-runtime-contract.md:2601-2602`）均在 `0.1.38` 树一致通过。C 组 ① `02:32:04 UTC` 在 `0.1.38` 树上 `version_surface_sync` `4/4 PASS`（run `ae790d7b-ebeb-4876-9fbf-70ff258c8d27`）；② `02:32:10 UTC` bump 至 `0.1.39`（`Cargo.toml:6`、`README.md:3`、`README.md:40`、`README.md:43`、`README.md:46`、`docs/development/architecture.md:32`）；③ `02:32:19..02:32:20 UTC` 刷新 `Cargo.lock` 与 dev 构建 exit 0；④ `02:32:20..02:33:45 UTC` `fmt`/`clippy` exit 0 与全量 `nextest` `187/187 PASS`（2 slow：`macos_cpu`、`macos_rss`，run `3f10dd74-afb9-44dc-b021-8199b6381794`）；⑤ `02:33:45 UTC` `cargo build --release` exit 0；⑥ `02:33:45..02:33:46 UTC` 隔离安装冒烟 `midway 0.1.39` / `{"schema_version":"1","ok":true,"data":{"version":"0.1.39"}}`；⑦ `02:35:32 UTC` 提交 `806f610e708474e7b1952fd154e39dd4cb05fa4bca55fdf9f6cdb7a9425c81de`（Signed-off-by + PGP）；⑧ `LOCAL_SHA`=`REMOTE_SHA`=`806f610e...`，清单 `entries=169` 两端 SHA-256 同为 `b56dfcda554b35f974aac8b01b4a06437fb95cb2be7702d337b5dcef5a790417`；⑨ `v0.1.39` Release `publishedAt` `2026-12-17T02:36:49Z`，D 组见下两行 |
| D 组 `ci.yml` | `2026-12-17 02:45:04 UTC` 核对。run `49960620852`，`event=push`，`headBranch=main`，`headSha=806f610e708474e7b1952fd154e39dd4cb05fa4bca55fdf9f6cdb7a9425c81de`，conclusion `success`。`test (windows-latest)` `153994694842`；`idle-budget (windows-latest)` `153994695143`；`idle-budget (ubuntu-latest)` `153994695193`；`idle-budget (macos-latest)` `153994695315`；`fmt-clippy` `153994695340`；`test (macos-latest)` `153994695375`；`test (ubuntu-latest)` `153994695420`；`idle-summary` `153998524044`（共 8/8 `success`） |
| D 组 `release.yml` | `2026-12-17 02:45:04 UTC` 核对。run `49960752555`，`event=push`，`headBranch=v0.1.39`，`headSha=806f610e708474e7b1952fd154e39dd4cb05fa4bca55fdf9f6cdb7a9425c81de`，conclusion `success`。`release (macos-latest, aarch64-apple-darwin, tar.gz)` `153995133128`；`release (ubuntu-latest, x86_64-unknown-linux-gnu, tar.gz)` `153995133444`；`release (windows-latest, x86_64-pc-windows-msvc, zip)` `153995133717`；`verify-release (ubuntu-latest, x86_64-unknown-linux-gnu, tar.gz)` `153998094435`；`verify-release (macos-latest, aarch64-apple-darwin, tar.gz)` `153998094436`；`verify-release (windows-latest, x86_64-pc-windows-msvc, zip)` `153998094482`（共 6/6 `success`） |

**Acceptance criteria:**

- [x] 经泛型 `R: RuntimeAdapter` 在启用 exec 且未取消时调用 `FakeRuntime::exec(b"abcd", CancelFlag::proceed())` 返回 `ExecOutcome { exit_code: 0 }`
- [x] 经 `&mut dyn RuntimeAdapter` 在 `CancelFlag` 已置位时调用 `exec` 返回 `MW-RT-004`
- [x] 经 `&mut dyn RuntimeAdapter` 调用 `create_with_sink` 成功路径向 sink 发出 `runtime.container.created`
- [x] 经 `&mut dyn RuntimeAdapter` 调用 `start_with_sink` 成功路径向 sink 发出 `runtime.container.started`
- [x] 经 `&mut dyn RuntimeAdapter` 调用 `stop_with_sink` 成功路径向 sink 发出 `runtime.container.stopped`
- [x] 经 `&mut dyn RuntimeAdapter` 调用 `delete_with_sink` 成功路径向 sink 发出 `runtime.container.deleted`
- [x] 经 `&mut dyn RuntimeAdapter` 在 `CancelFlag` 已置位时调用 `create_with_sink` 返回 `MW-RT-004`
- [x] 经 `&mut dyn RuntimeAdapter` 在 `CancelFlag` 已置位时调用 `create_with_sink` 不向 sink 发出事件

**Verification:**

- [x] `[local:macos] source .env.test && cargo nextest run -p midway-runtime --test runtime_adapter_exec_events` (new)。`2026-12-17 02:11:15 UTC`，8/8 PASS，run `1d5ed4c9-6155-402e-aba9-21cedaaac2f7`
- [x] `[local:macos] bash -ec 'if rg -n "docker\.sock|podman|orbstack" crates/midway-runtime; then echo "FAIL: forbidden pattern found"; exit 1; else rc=$?; if [ "$rc" -ne 1 ]; then echo "ERROR: rg failed with exit $rc"; exit "$rc"; fi; echo "OK: zero hits"; fi'`。`2026-12-17 02:11:16 UTC`，输出 `OK: zero hits`

**Full-suite trigger:** `T-1: 向 RuntimeAdapter 与 FakeRuntime 增补有界执行与生命周期事件下沉 5 项方法`

**Dependencies:** `FIX-01`

**Implementation write set:** `crates/midway-runtime/src/adapter/mod.rs`、`crates/midway-runtime/src/fake/mod.rs`、`crates/midway-runtime/tests/runtime_adapter_exec_events.rs`、`docs/development/architecture.md`、`tests/INDEX.md`、本文件、`docs/development/plan/plan-status.md`、`docs/development/plan/plan-long.md`、`README.md`（C 组同步当前版本例句，不计入落点）、根 `Cargo.toml`（C 组权威版本）、`Cargo.lock`（只由 `cargo` 刷新，不手改）

**Release write set:** Inherited

**Files likely touched:** 同上

**Docs and compatibility impact:** `docs/development/architecture.md:64` 增补说明 `RuntimeAdapter` 的 `exec` 与四项 `*_with_sink` 方法由 `FakeRuntime` 委托实现。`tests/INDEX.md:45` 增加 `runtime_adapter_exec_events` 行，平台集 `linux, macos, windows`，gate 为 `.env.test`。无新错误码、无 IPC 协议与 CLI 文档变更。

**Rollback mode:** immutable-release。已发布的 tag 与 GitHub Release 保留。恢复方式是下一补丁。上一 tag 仍可运行。trait 扩展方法只做加法。

**Estimated scope:** M

**Version increment:** patch（`0.1.38` → `0.1.39`）

**Release boundary:** independent

**C/D coverage from:** self

**Granularity:** `type=implementation; axis=同步运行时适配器有界执行与事件下沉; recovery=immutable-release 下一补丁，tag 与 Release 保留; complete=yes; self-contained=yes; AC=8/8; VER=2/8; landing=2; prod-files=2; scope=M; platforms=linux,macos,windows; deps=FIX-01; writeset=序列化于 FIX-01; release=independent; split-from=FIX-01; exception=N/A`

### Task FIX-04: 同步运行时适配器扩展能力（PTY、挂载、端口与网络）

**Task type:** implementation

**Lifecycle / Acceptance:** in-progress / locally-accepted

**Description:** 自 `FIX-01` 拆出并进一步拆出 `FIX-06`（`2026-12-16 10:25:00 UTC` 依 `G-03`/`G-09` 与 `FIX-02` r3 `P2-03` 拆分）。向 `RuntimeAdapter` 与 `FakeRuntime` 增补 PTY、挂载、端口与网络 7 项扩展方法（`attach`、`resize`、`pty_size`、`close`、`mount`、`bind_port`、`reserve_network`）。前置 `FIX-05`（`v0.1.39`）已完成 D 组 14/14 并闭环为 `done / complete`；本卡已完成本地并行交付与 `runtime_adapter_ext` 7/7 PASS，待 `FIX-04` ER-05 双审。

**Out of scope:**

- 修改 `FIX-01` 与 `FIX-05` 引入的 13 项 `RuntimeAdapter` 方法签名或既有 `FakeRuntime` 行为：已有 `RT-12..RT-11`、`FIX-01` 与 `FIX-05` 保持不变
- `RuntimeAdapter` 可观测方法（日志、采样、健康）：拆出至 `FIX-06`（`v0.1.41`）
- 公开暴露 `ContainerId::from_raw` 与 crate 外部无 `FakeRuntime` 全链路 `RuntimeAdapter` 测试：由 `FIX-03`（`v0.1.42`）交付
- 任何真实宿主容器、VM、网络、端口或文件系统实现：延后至 `DEFER-RC-02`
- 新增 Cargo 依赖：仍只依赖 `midway-core`、`serde`、`thiserror`

**Platform set:** linux, macos, windows。本地为 `[local:macos]`。

**Current evidence:**

| 事实 | 证据 |
|---|---|
| `crates/midway-runtime/src/adapter/mod.rs` 按字母序引入 `std::path::Path` 与 `mount`/`network`/`port`/`pty`，在 `RuntimeAdapter` 末尾追加 7 项同步对象安全扩展方法（`attach`、`resize`、`pty_size`、`close`、`mount`、`bind_port`、`reserve_network`），保留前 13 项方法签名与 `lib.rs` 不变 | `crates/midway-runtime/src/adapter/mod.rs:1-108`、`crates/midway-runtime/src/lib.rs:3-31`、`crates/midway-runtime/Cargo.toml:11-14` |
| `crates/midway-runtime/src/fake/mod.rs` 保留 `:1-453` 零改动，在 `impl crate::adapter::RuntimeAdapter for FakeRuntime` 末尾委托实现 7 项扩展方法（`:525-566`，`mount` 参数内联使用 `&std::path::Path`） | `crates/midway-runtime/src/fake/mod.rs:233-376`、`crates/midway-runtime/src/fake/mod.rs:525-566`、`crates/midway-runtime/src/contract/mod.rs:8-43` |
| `crates/midway-runtime/tests/runtime_adapter_ext.rs` 经泛型 `R: RuntimeAdapter` 与 `pin_ext_signatures::<R>()` 覆盖本卡 7 条单结果 AC | `crates/midway-runtime/tests/runtime_adapter_ext.rs:1-179` |
| `docs/development/architecture.md` 与 `tests/INDEX.md` 已同步登记 PTY/挂载/端口/网络 7 项方法委托与 `runtime_adapter_ext` target | `docs/development/architecture.md:64`、`tests/INDEX.md:46` |
| 本地验收 | `2026-12-17 02:47:46 UTC`，`[local:macos]`。同 Rex session 下 Codex（`crates/midway-runtime/src/adapter/mod.rs:1-108`）、Grok（`crates/midway-runtime/src/fake/mod.rs:525-567`）、Claude（`crates/midway-runtime/tests/runtime_adapter_ext.rs:1-179`）与 Pi（`docs/development/architecture.md:64`、`tests/INDEX.md:46`）并行交付；`source .env.test && cargo nextest run --show-progress=none -p midway-runtime --test runtime_adapter_ext`：7/7 PASS（`02:47:46 UTC`，run `f089d7ba-c23d-4c03-b58c-1376eb86178a`；`02:58:00 UTC` 复跑 7/7 PASS run `dc13baee-5f43-48d1-ab2e-584cbd65fb50`）；`cargo +nightly fmt --all --check` 与 `cargo clippy --all-targets --all-features -- -D warnings` exit 0；`crates/midway-runtime/src/fake/mod.rs:1-453` 与 `HEAD` 字节一致；源码无禁止构造检查输出 `OK: zero forbidden constructs in core/runtime src`、零命中守卫输出 `OK: zero hits`。历史评审：`FIX-04` ER-05 r1（OpenCode `FAIL 0/0/2` nextest run `62fa2f07-f42a-4674-93f9-be28f34c90e6`、Hermes `FAIL 0/0/2` nextest run `72cb8f82-da3f-45ea-ad70-8cc87b1c4975`，`docs/development/plan/plan-20261214-runtime-contract.md:2603-2604`）均确认本卡 7 项方法代码与 7/7 AC 通过，指出 `docs/development/plan/plan-status.md:41` 末尾旧写 `最新 FIX-01` 与 `crates/midway-runtime/src/adapter/mod.rs:85` doc 误写 `lexically`；`02:58:00 UTC` 已闭环该二项后，`FIX-04` ER-05 r2 双审（OpenCode `PASS 0/0/0` run `b8771a54-e82c-4b70-8d6c-d221b4959aaa`、Hermes `PASS 0/0/0` run `daae2806-de35-48ae-b63e-18c126eea5a8`，`docs/development/plan/plan-20261214-runtime-contract.md:2605-2606`）均在 `0.1.39` 树一致通过。C 组 ① `03:03:16 UTC` 在 `0.1.39` 树上 `version_surface_sync` `4/4 PASS`（run `41631a25-d544-44d2-9eaa-c917df71241f`）；② `03:03:20 UTC` bump 至 `0.1.40`（`Cargo.toml:6`、`README.md:3`、`README.md:40`、`README.md:43`、`README.md:46`、`docs/development/architecture.md:32`）；③ `03:03:32..03:03:33 UTC` 刷新 `Cargo.lock` 与 dev 构建 exit 0；④ `03:03:33..03:04:55 UTC` `fmt`/`clippy` exit 0 与全量 `nextest` `194/194 PASS`（2 slow：`macos_cpu`、`macos_rss`，run `19a12ec6-cd38-4569-8fe3-ace8d2b90b3e`）；⑤ `03:04:55..03:04:56 UTC` `cargo build --release` exit 0；⑥ `03:04:56..03:04:57 UTC` 隔离安装冒烟 `midway 0.1.40` / `{"schema_version":"1","ok":true,"data":{"version":"0.1.40"}}`，待执行 C.7–C.9 与 D 组 |

**Acceptance criteria:**

- [x] 经泛型 `R: RuntimeAdapter` 调用 `FakeRuntime::attach` 后由 `pty_size` 返回初始 `PtySize`
- [x] 经泛型 `R: RuntimeAdapter` 调用 `FakeRuntime::resize` 后由 `pty_size` 返回调整后的 `PtySize`
- [x] 经泛型 `R: RuntimeAdapter` 对已打开会话调用 `FakeRuntime::close` 返回 `Ok(())`
- [x] 经泛型 `R: RuntimeAdapter` 调用 `FakeRuntime::close` 后再次 `pty_size` 返回 `MW-RT-006`
- [x] 经泛型 `R: RuntimeAdapter` 调用 `FakeRuntime::mount` 在允许根内返回 `MountRecord`
- [x] 经泛型 `R: RuntimeAdapter` 调用 `FakeRuntime::bind_port` 返回预期的 `PortBinding`
- [x] 经泛型 `R: RuntimeAdapter` 调用 `FakeRuntime::reserve_network` 返回预期的 `NetworkRecord`

**Verification:**

- [x] `[local:macos] source .env.test && cargo nextest run -p midway-runtime --test runtime_adapter_ext` (new)。`2026-12-17 02:47:46 UTC`，7/7 PASS，run `f089d7ba-c23d-4c03-b58c-1376eb86178a`
- [x] `[local:macos] bash -ec 'if rg -n "docker\.sock|podman|orbstack" crates/midway-runtime; then echo "FAIL: forbidden pattern found"; exit 1; else rc=$?; if [ "$rc" -ne 1 ]; then echo "ERROR: rg failed with exit $rc"; exit "$rc"; fi; echo "OK: zero hits"; fi'`。`2026-12-17 02:47:46 UTC`，输出 `OK: zero hits`

**Full-suite trigger:** `T-1: 向 RuntimeAdapter 与 FakeRuntime 增补 PTY、挂载、端口与网络 7 项扩展方法`

**Dependencies:** `FIX-05`

**Implementation write set:** `crates/midway-runtime/src/adapter/mod.rs`、`crates/midway-runtime/src/fake/mod.rs`、`crates/midway-runtime/tests/runtime_adapter_ext.rs`、`docs/development/architecture.md`、`tests/INDEX.md`、本文件、`docs/development/plan/plan-status.md`、`docs/development/plan/plan-long.md`、`README.md`（C 组同步当前版本例句，不计入落点）、根 `Cargo.toml`（C 组权威版本）、`Cargo.lock`（只由 `cargo` 刷新，不手改）

**Release write set:** Inherited

**Files likely touched:** 同上

**Docs and compatibility impact:** `docs/development/architecture.md:64` 增补说明 `RuntimeAdapter` 扩展 7 项方法（PTY/挂载/端口/网络）由 `FakeRuntime` 委托实现。`tests/INDEX.md:46` 增加 `runtime_adapter_ext` 行，平台集 `linux, macos, windows`，gate 为 `.env.test`。无新错误码、无 IPC 协议与 CLI 文档变更。

**Rollback mode:** immutable-release。已发布的 tag 与 GitHub Release 保留。恢复方式是下一补丁。上一 tag 仍可运行。trait 扩展方法只做加法。

**Estimated scope:** M

**Version increment:** patch（`0.1.39` → `0.1.40`）

**Release boundary:** independent

**C/D coverage from:** self

**Granularity:** `type=implementation; axis=同步运行时适配器扩展能力（PTY/挂载/端口/网络）; recovery=immutable-release 下一补丁，tag 与 Release 保留; complete=yes; self-contained=yes; AC=7/8; VER=2/8; landing=2; prod-files=2; scope=M; platforms=linux,macos,windows; deps=FIX-05; writeset=序列化于 FIX-05; release=independent; split-from=FIX-01; exception=N/A`

### Task FIX-06: 同步运行时适配器可观测能力（日志、采样与健康）

**Task type:** implementation

**Lifecycle / Acceptance:** blocked / 空

**Description:** 自 `FIX-04` 拆出（`2026-12-16 10:25:00 UTC` 依 `G-03`/`G-09` 与 `FIX-02` r3 `P2-03` 拆分）。向 `RuntimeAdapter` 与 `FakeRuntime` 增补日志、采样与健康 7 项扩展方法（`subscribe_logs`、`append_log`、`read_log`、`record_stats`、`latest_stats`、`set_health`、`health`）。当前待前置 `FIX-04`（`v0.1.40`）完成 D 组后解除阻塞。

**Out of scope:**

- 修改 `FIX-01`、`FIX-05` 与 `FIX-04` 引入的 20 项 `RuntimeAdapter` 方法签名或既有 `FakeRuntime` 行为：已有 `RT-12..RT-11` 与前三张适配器卡保持不变
- 公开暴露 `ContainerId::from_raw` 与 crate 外部无 `FakeRuntime` 全链路 `RuntimeAdapter` 测试：由 `FIX-03`（`v0.1.42`）交付
- 任何真实宿主容器、VM、网络、端口或文件系统实现：延后至 `DEFER-RC-02`
- 新增 Cargo 依赖：仍只依赖 `midway-core`、`serde`、`thiserror`

**Platform set:** linux, macos, windows。本地为 `[local:macos]`。

**Current evidence:**

| 事实 | 证据 |
|---|---|
| `crates/midway-runtime` 已在 `FIX-01`（`v0.1.38`）、`FIX-05`（`v0.1.39`）与本工作树 `FIX-04`（本地验收中）建立 20 项 `RuntimeAdapter` 方法（`crates/midway-runtime/src/adapter/mod.rs:1-108`、`crates/midway-runtime/src/fake/mod.rs:455-566`）；本卡 7 项可观测方法（`logs` `:207-224`、`stats`/`health` `:384-432`）当前仅存 `FakeRuntime` 固有实现，待 `FIX-04`（`v0.1.40`）放行后并入 trait | `crates/midway-runtime/src/fake/mod.rs:207-224`、`crates/midway-runtime/src/fake/mod.rs:384-432`、`crates/midway-runtime/src/contract/mod.rs:8-43`、`crates/midway-runtime/Cargo.toml:11-14` |
| `FIX-06` 拆分与阻塞依据 | `2026-12-16 10:25:00 UTC` 依 `FIX-02` r3 `P2-03` 与 `G-03`/`G-09` 自 `FIX-04` 拆出本卡（`v0.1.41`）并暂置 `blocked / 空`，待 `FIX-02`（`v0.1.37`）、`FIX-01`（`v0.1.38`）、`FIX-05`（`v0.1.39`）与 `FIX-04`（`v0.1.40`）先后取得 D 组 14/14 后解除阻塞，补齐最后 7 项方法与 `tests/runtime_adapter_obs.rs` |

**Acceptance criteria:**

- [ ] 经泛型 `R: RuntimeAdapter` 调用 `FakeRuntime::subscribe_logs` 返回 `position()` 为 `0` 的 `LogCursor`
- [ ] 经泛型 `R: RuntimeAdapter` 调用 `FakeRuntime::append_log` 返回递增的日志序号 `u64`
- [ ] 经泛型 `R: RuntimeAdapter` 调用 `FakeRuntime::read_log` 按序返回已写入的 `LogEvent::Entry`
- [ ] 经泛型 `R: RuntimeAdapter` 在未记录采样时调用 `FakeRuntime::latest_stats` 返回 `Ok(None)`
- [ ] 经泛型 `R: RuntimeAdapter` 调用 `FakeRuntime::record_stats` 后由 `latest_stats` 返回该 `ResourceSample`
- [ ] 经泛型 `R: RuntimeAdapter` 在未设置健康状态时调用 `FakeRuntime::health` 返回 `Ok(None)`
- [ ] 经泛型 `R: RuntimeAdapter` 调用 `FakeRuntime::set_health` 后由 `health` 返回对应的 `HealthStatus`

**Verification:**

- [ ] `[local:macos] source .env.test && cargo nextest run -p midway-runtime --test runtime_adapter_obs` (new)
- [ ] `[local:macos] bash -ec 'if rg -n "docker\.sock|podman|orbstack" crates/midway-runtime; then echo "FAIL: forbidden pattern found"; exit 1; else rc=$?; if [ "$rc" -ne 1 ]; then echo "ERROR: rg failed with exit $rc"; exit "$rc"; fi; echo "OK: zero hits"; fi'`

**Full-suite trigger:** `T-1: 向 RuntimeAdapter 与 FakeRuntime 增补日志、采样与健康 7 项扩展方法`

**Dependencies:** `FIX-04`

**Implementation write set:** `crates/midway-runtime/src/adapter/mod.rs`、`crates/midway-runtime/src/fake/mod.rs`、`crates/midway-runtime/tests/runtime_adapter_obs.rs`、`docs/development/architecture.md`、`tests/INDEX.md`、本文件、`docs/development/plan/plan-status.md`、`docs/development/plan/plan-long.md`、`README.md`（C 组同步当前版本例句，不计入落点）、根 `Cargo.toml`（C 组权威版本）、`Cargo.lock`（只由 `cargo` 刷新，不手改）

**Release write set:** Inherited

**Files likely touched:** 同上

**Docs and compatibility impact:** `docs/development/architecture.md:64` 增补说明 `RuntimeAdapter` 可观测 7 项方法（日志/采样/健康）由 `FakeRuntime` 委托实现。`tests/INDEX.md:47` 增加 `runtime_adapter_obs` 行，平台集 `linux, macos, windows`，gate 为 `.env.test`。无新错误码、无 IPC 协议与 CLI 文档变更。

**Rollback mode:** immutable-release。已发布的 tag 与 GitHub Release 保留。恢复方式是下一补丁。上一 tag 仍可运行。trait 扩展方法只做加法。

**Estimated scope:** M

**Version increment:** patch（`0.1.40` → `0.1.41`）

**Release boundary:** independent

**C/D coverage from:** self

**Granularity:** `type=implementation; axis=同步运行时适配器可观测能力（日志/采样/健康）; recovery=immutable-release 下一补丁，tag 与 Release 保留; complete=yes; self-contained=yes; AC=7/8; VER=2/8; landing=2; prod-files=2; scope=M; platforms=linux,macos,windows; deps=FIX-04; writeset=序列化于 FIX-04; release=independent; split-from=FIX-04; exception=N/A`

### Task FIX-03: 公开容器标识构造方法与外部适配器全链路验证

**Task type:** implementation

**Lifecycle / Acceptance:** blocked / 空

**Description:** 自 `FIX-01` 拆出（`2026-12-16 09:46:00 UTC` 首拆，`2026-12-16 10:25:00 UTC` 对齐 `G-03`/`G-09` 25 卡链）。在 `crates/midway-runtime` 公开暴露 `ContainerId::from_raw(raw: u64)`，并以 crate 外部结构体（不引入 `FakeRuntime`）实现全部 27 项 `RuntimeAdapter` 方法，通过 `&mut dyn RuntimeAdapter` 与 `LogCursor` 位置原语验证外部适配器可用性。当前待前置 `FIX-06`（`v0.1.41`）完成 D 组后解除阻塞。

**Out of scope:**

- 修改 `FakeRuntime` 既有实现或 `RuntimeAdapter` 27 项方法签名：`fake/mod.rs` 与 `adapter/mod.rs` 保持不变
- 任何真实宿主容器、VM、网络、端口或文件系统实现：延后至 `DEFER-RC-02`
- 新增 Cargo 依赖：仍只依赖 `midway-core`、`serde`、`thiserror`

**Platform set:** linux, macos, windows。本地为 `[local:macos]`。

**Current evidence:**

| 事实 | 证据 |
|---|---|
| `crates/midway-runtime/src/lifecycle/mod.rs` 中的 `ContainerId::from_raw(raw: u64)` 当前为 `pub(crate) const fn`，尚未对 crate 外部公开 | `crates/midway-runtime/src/lifecycle/mod.rs:31-44` |
| `crates/midway-runtime/src/lib.rs` 已公开重导出 `ContainerId`（无须新增 `lib.rs` 导出项，按 ER-02 自 `:23` 顺移至 `:25`）；normal 依赖保持 `midway-core`、`serde`、`thiserror` | `crates/midway-runtime/src/lib.rs:25`、`crates/midway-runtime/Cargo.toml:11-14` |
| `FIX-03` 拆分与阻塞依据 | `2026-12-16 10:25:00 UTC` 依 25 卡严格单谓词链保持本卡 r3 已审的 8 条严格不可分单谓词 AC 不变并顺延至 `v0.1.42`（`deps=FIX-06`），维持 `blocked / 空`，待 `FIX-02`（`v0.1.37`）、`FIX-01`（`v0.1.38`）、`FIX-05`（`v0.1.39`）、`FIX-04`（`v0.1.40`）与 `FIX-06`（`v0.1.41`）先后取得 D 组 14/14 后解除阻塞，公开 `ContainerId::from_raw` 并补齐 `tests/runtime_external_adapter.rs` |

**Acceptance criteria:**

- [ ] 外部调用方经公开的 `ContainerId::from_raw(raw)` 传入不同数值构造互不相等的 `ContainerId`
- [ ] 外部调用方经 `ContainerId::get()` 读回与 `from_raw(raw)` 一致的原始 `u64` 数值
- [ ] `crates/midway-runtime/tests/runtime_external_adapter.rs` 源码不含 `FakeRuntime`
- [ ] crate 外部结构体实现 `RuntimeAdapter` 全部 27 项方法并可作为 `&mut dyn RuntimeAdapter` 调用 `status()`
- [ ] 外部 `&mut dyn RuntimeAdapter` 调用 `create` 后由 `inspect` 返回 `ContainerState::Created`
- [ ] 外部 `&mut dyn RuntimeAdapter` 调用 `delete` 后再次 `inspect` 同一容器标识返回 `MW-RT-003`
- [ ] 外部 `&mut dyn RuntimeAdapter` 的 `read_log` 借助公开 `LogCursor` 位置原语向两个独立订阅游标各自按序返回 `LogEvent::Entry`
- [ ] 外部 `&mut dyn RuntimeAdapter` 的 `read_log` 在旧条目淘汰后借助公开 `LogCursor` 位置原语向滞后游标返回 `LogEvent::Lagged { missed, next_seq }`

**Verification:**

- [ ] `[local:macos] source .env.test && cargo nextest run -p midway-runtime --test runtime_external_adapter` (new)
- [ ] `[local:macos] bash -ec 'if rg -n "docker\.sock|podman|orbstack" crates/midway-runtime; then echo "FAIL: forbidden pattern found"; exit 1; else rc=$?; if [ "$rc" -ne 1 ]; then echo "ERROR: rg failed with exit $rc"; exit "$rc"; fi; echo "OK: zero hits"; fi'`

**Full-suite trigger:** `T-1: 公开 ContainerId::from_raw 并补充外部 RuntimeAdapter 集成测试`

**Dependencies:** `FIX-06`

**Implementation write set:** `crates/midway-runtime/src/lifecycle/mod.rs`、`crates/midway-runtime/tests/runtime_external_adapter.rs`、`docs/development/architecture.md`、`tests/INDEX.md`、本文件、`docs/development/plan/plan-status.md`、`docs/development/plan/plan-long.md`、`README.md`（C 组同步当前版本例句，不计入落点）、根 `Cargo.toml`（C 组权威版本）、`Cargo.lock`（只由 `cargo` 刷新，不手改）

**Release write set:** Inherited

**Files likely touched:** 同上

**Docs and compatibility impact:** `docs/development/architecture.md:64` 增补说明公开暴露 `ContainerId::from_raw`。`tests/INDEX.md:48` 增加 `runtime_external_adapter` 行，平台集 `linux, macos, windows`，gate 为 `.env.test`。无新错误码、无 IPC 协议与 CLI 文档变更。

**Rollback mode:** immutable-release。已发布的 tag 与 GitHub Release 保留。恢复方式是下一补丁。上一 tag 仍可运行。公开构造方法只做加法。

**Estimated scope:** M

**Version increment:** patch（`0.1.41` → `0.1.42`）

**Release boundary:** independent

**C/D coverage from:** self

**Granularity:** `type=implementation; axis=公开容器标识与外部适配器验证; recovery=immutable-release 下一补丁，tag 与 Release 保留; complete=yes; self-contained=yes; AC=8/8; VER=2/8; landing=1; prod-files=1; scope=M; platforms=linux,macos,windows; deps=FIX-06; writeset=序列化于 FIX-06; release=independent; split-from=FIX-01; exception=N/A`

### Task HO-01: 路线图移交

**Task type:** handoff

**Lifecycle / Acceptance:** blocked / locally-accepted

**Description:** 在前述各卡已经 `done / complete` 之后，把路线图和台账改成与交付范围一致的状态。

**Out of scope:**

- 新的运行时行为：永久非目标，本卡是移交
- 替未建立的 `MW-02` 或 `DC-01` 计划写正文：那些计划由接收方建立

**Platform set:** agnostic

**Current evidence:**

| 事实 | 证据 |
|---|---|
| `HO-01` r1 整改已合入，`r2` 中 Hermes `VERDICT: PASS`（`0/0/0`），OpenCode `VERDICT: FAIL`（`0/1/5`：指出 `P1-01` 缺失同步适配器 trait，并提出 `P2-01..P2-05`）；依 `ER-10` 暂置 `HO-01` 为 `blocked` | `docs/development/plan/plan-20261214-runtime-contract.md:2583-2584`、`docs/development/plan/plan-long.md:65`、`docs/development/plan/plan-long.md:78`、`docs/development/plan/plan-long.md:147` |
| 移交前能力与延后状态已临时恢复（`MW-03` 与 `SB-01` 为 `已排期`、`DEFER-FB-02` 为 `生效中`、索引第 3 列为 `实施中`），待 `FIX-02`（`v0.1.37`）、`FIX-01`（`v0.1.38`）、`FIX-05`（`v0.1.39`）、`FIX-04`（`v0.1.40`）、`FIX-06`（`v0.1.41`）与 `FIX-03`（`v0.1.42`）先后完成 D 组后再解除阻塞并重新执行 9 条移交断言 | `docs/development/plan/plan-long.md:82`、`docs/development/plan/plan-long.md:165`、`docs/development/plan/plan-long.md:277`、`docs/development/plan/plan-long.md:330`、`docs/development/plan/plan-status.md:114`、`docs/development/plan/plan-status.md:136-137` |
| 前次全量门与 `P2` 闭环记录 | `2026-12-16 08:10:30 UTC` 曾在 `0.1.36` 树通过全量收口门（`fmt` `08:08:46 UTC` / `clippy` `08:08:47 UTC` exit 0、`168/168 PASS` `2 slow` run `e7db2d5d-3c75-4e38-9b56-117f849e4d6f`）；`2026-12-16 08:55:01 UTC` 关闭 `HO-01` r2 `P2-01/02/04/05`（部分披露 `P2-03`），`2026-12-16 09:21:00 UTC` 按 `FIX-01` r1 Hermes `P2-04` 彻底核明 `[profile.ci]` 重试口径。待 `FIX-02`（`v0.1.37`）、`FIX-01`（`v0.1.38`）、`FIX-05`（`v0.1.39`）、`FIX-04`（`v0.1.40`）、`FIX-06`（`v0.1.41`）与 `FIX-03`（`v0.1.42`）完成后在 `0.1.42` `HO-01` 树重跑全量收口门、`HO-01` 脚本与 `r3` 双审 |

**Acceptance criteria:**

- [ ] `plan-long.md` 能力总览里 `MW-03` 的状态为已实现
- [ ] 同一表里 `SB-01` 的状态为实施中
- [ ] `plan-long.md` 的 `SB-01` 节包含「解压仍未交付，重启条件是 DEFER-RC-03 的 MW-02 计划开工」
- [ ] 同一表里 `SB-02` 的状态为候选
- [ ] 同一表里 `SB-03` 的状态为候选
- [ ] 同一表里 `UI-01` 的状态为候选
- [ ] `plan-status.md` 里 `DEFER-FB-02` 标为已关闭，关闭原因指向本计划的契约交付
- [ ] `plan-status.md` 里 `DEP-FB-04` 写明 `MW-03` 与 `SB-01` 已由本计划认领
- [ ] `plan-long.md` 索引里本计划的状态为已收口

**Verification:**

- [ ] `[local:macos]` (new) 待 `FIX-02`、`FIX-01`、`FIX-05`、`FIX-04`、`FIX-06` 与 `FIX-03` 完成后在解除阻塞后的 `HO-01` 树重跑：`OK`
  ```bash
  python3 - <<'PY'
  import sys
  from pathlib import Path
  long = Path("docs/development/plan/plan-long.md").read_text(encoding="utf-8")
  status = Path("docs/development/plan/plan-status.md").read_text(encoding="utf-8")

  def rows(text):
      found = []
      for line in text.splitlines():
          if not line.startswith("|") or set(line) <= set("|-: "):
              continue
          cells = [cell.strip().strip("`") for cell in line.strip().strip("|").split("|")]
          found.append(cells)
      return found

  def status_of(text, code):
      for cells in rows(text):
          if len(cells) >= 4 and cells[1] == code:
              return cells[3]
      return None

  expect = {
      "MW-03": "已实现",
      "SB-01": "实施中",
      "SB-02": "候选",
      "SB-03": "候选",
      "UI-01": "候选",
  }
  for code, want in expect.items():
      got = status_of(long, code)
      if got != want:
          sys.exit("FAIL: " + code + " " + str(got))
  start = long.find("### SB-01")
  end = long.find("\n### ", start + 1)
  section = long[start:end].replace("`", "")
  needle = "解压仍未交付，重启条件是 DEFER-RC-03 的 MW-02 计划开工"
  if needle not in section:
      sys.exit("FAIL: SB-01 decompress")
  closed = False
  for cells in rows(status):
      if cells and cells[0] == "DEFER-FB-02":
          blob = " ".join(cells)
          if "已关闭" in blob and "plan-20261214-runtime-contract" in blob:
              closed = True
  if not closed:
      sys.exit("FAIL: DEFER-FB-02")
  claimed = False
  for cells in rows(status):
      if cells and cells[0] == "DEP-FB-04":
          blob = " ".join(cells)
          if "MW-03" in blob and "SB-01" in blob and "认领" in blob:
              claimed = True
  if not claimed:
      sys.exit("FAIL: DEP-FB-04")
  closed_plan = False
  for cells in rows(long):
      blob = " ".join(cells)
      if "plan-20261214-runtime-contract.md" in blob and "已收口" in blob:
          closed_plan = True
  if not closed_plan:
      sys.exit("FAIL: plan index")
  print("OK")
  PY
  ```

**Full-suite trigger:** `N/A（no-release：不执行 C 组 ④）`

**Dependencies:** `GS-01` 与 `FIX-03`。本卡假设版本表里的每一张 implementation 卡已是 `done / complete`；若任一前驱不是，本卡保持 `blocked` 或 `pending`。

**Deliverables:** 更新后的 `plan-long.md`、`plan-status.md`、本文件

**Implementation write set:** `docs/development/plan/plan-long.md`、`docs/development/plan/plan-status.md`、本文件

**Release write set:** `N/A`

**Files likely touched:** 同上

**Docs and compatibility impact:** `N/A`。不改用户命令、兼容矩阵或错误码。理由是本卡只改计划状态。

**Rollback mode:** revert

**Estimated scope:** S

**Version increment:** `N/A`

**Release boundary:** no-release

**C/D coverage from:** self

**Granularity:** `type=handoff; axis=路线图状态移交; recovery=revert 本卡提交后索引回到未收口; complete=yes; self-contained=yes; AC=9/20; VER=1/20; landing=0; prod-files=0; scope=S; platforms=agnostic; deps=GS-01,FIX-03; writeset=序列化于 FIX-03; release=no-release; split-from=N/A; exception=N/A`

## 测试矩阵

| 类别 | 必须覆盖 | 平台 | Target / command |
|---|---|---|---|
| 单元 | 能力、生命周期、exec、PTY、挂载、端口、网络、日志、采样、健康、公开游标原语、适配器核心与扩展 trait、公开容器标识与外部适配器、预算、路径、文档、账本、对账 | linux, macos, windows | `source .env.test && cargo nextest run -p midway-runtime --test runtime_caps`、`runtime_log_cursor`、`runtime_adapter`、`runtime_adapter_exec_events`、`runtime_adapter_ext`、`runtime_adapter_obs`、`runtime_external_adapter` 及其余各卡同形命令 |
| 集成 | 四个生命周期名称经 `EventBroker` 回放 | linux, macos, windows | `source .env.test && cargo nextest run -p midway-daemon --test runtime_events` |
| Compose 兼容 | 执行等级保持 `unsupported`。RT-01 只加一句说明 | agnostic | 阅读 `COMPOSE_COMPATIBILITY.md` 的 unsupported 节 |
| 跨平台运行时与 VM | 假后端契约。无真实 VM | 三端 CI `test` | `ADR-RC-09` |
| GUI | 对照文档的标题与固定句 | agnostic | GS-01 的 Python 断言 |
| 迁移 | 不适用。不改 `state.json` | agnostic | `N/A` |
| 安全 | 挂载逃逸、归档路径、超限拒绝、隔离根外账本路径 | 三端 | `runtime_mount`、`bounds_path`、`bounds_budget`、`ledger_store` |
| 性能 | 日志条数上限、文档字节上限 | 三端 | `runtime_logs`、`bounds_document` |
| live/gated | 不适用 | 不适用 | 本计划不设 live feature |

## 追溯表

| 任务 | 来源/证据 | Midway 落点 | 文档/兼容动作 | 指定测试 |
|---|---|---|---|---|
| RT-12 | GAP-01 | `error/` 与 `envelope/` | 错误码、架构退出码表 | `runtime_category` |
| RT-01 | GAP-01，`plan-long.md` MW-03 | `src/contract/` 与 `src/fake/` | 架构、兼容矩阵一句 | `runtime_caps` |
| RT-02 | GAP-02 | `src/lifecycle` | 错误码、架构 | `runtime_lifecycle` |
| RT-03 | GAP-03 | `src/exec` | 错误码、架构 | `runtime_exec` |
| RT-04 | GAP-04 | `src/pty` | 错误码、架构 | `runtime_pty` |
| RT-05 | GAP-05，SB-02 切片 | `src/mount` | 错误码、架构 | `runtime_mount` |
| RT-06 | GAP-06 | `src/port` | 错误码、架构 | `runtime_port` |
| RT-07 | GAP-07 | `src/network` | 错误码、架构 | `runtime_network` |
| RT-08 | GAP-08 | `src/logs` | 错误码、架构 | `runtime_logs` |
| RT-09 | GAP-09 | `src/stats` | 架构 | `runtime_stats` |
| RT-10 | GAP-10 | `src/health` | 架构 | `runtime_health` |
| RT-11 | GAP-11，`ADR-RC-05` | `src/events` 与 daemon 测试 | IPC 协议、错误码 | `runtime_events` |
| BD-01 | GAP-12，SB-01 | `src/bounds/budget.rs` | 错误码、架构 | `bounds_budget` |
| BD-02 | GAP-13，SB-01 | `src/bounds/path.rs` | 错误码、架构 | `bounds_path` |
| BD-03 | GAP-14，SB-01 | `src/bounds/document.rs` | 错误码、架构 | `bounds_document` |
| LG-01 | GAP-15，SB-03 切片 | `src/ledger/mod.rs` | 错误码、架构 | `ledger_store` |
| LG-02 | GAP-16，SB-03 切片 | `src/ledger/reconcile.rs` | 错误码、架构 | `ledger_reconcile` |
| GS-01 | GAP-17，`ADR-RC-08` | `docs/development/ui-01-spike.md` | 该文档自身 | GS-01 的 Python 断言 |
| FIX-02 | `FIX-01` r1 `P1-01`、`FIX-02` r1 `P2-02`，`G-09` 自 `FIX-01` 拆出 | `src/logs/mod.rs` | 架构、测试索引 | `runtime_log_cursor` |
| FIX-01 | `HO-01` r2 `P1-01`，`ADR-RC-01`，`MW-03` | `src/adapter/mod.rs`、`src/fake/mod.rs`、`src/lib.rs` | 架构、测试索引 | `runtime_adapter` |
| FIX-05 | `FIX-02` r3 `P2-02`，`G-09` 自 `FIX-01` 拆出 | `src/adapter/mod.rs`、`src/fake/mod.rs` | 架构、测试索引 | `runtime_adapter_exec_events` |
| FIX-04 | `FIX-02` r2 `P2-02`、`FIX-02` r3 `P2-03`，`G-09` 自 `FIX-01` 拆出 | `src/adapter/mod.rs`、`src/fake/mod.rs` | 架构、测试索引 | `runtime_adapter_ext` |
| FIX-06 | `FIX-02` r3 `P2-03`，`G-09` 自 `FIX-04` 拆出 | `src/adapter/mod.rs`、`src/fake/mod.rs` | 架构、测试索引 | `runtime_adapter_obs` |
| FIX-03 | `FIX-01` r1 `P1-01`、`FIX-02` r1/r2 `P2-02/03`，`G-09` 自 `FIX-01` 拆出 | `src/lifecycle/mod.rs` | 架构、测试索引 | `runtime_external_adapter` |
| HO-01 | GAP-18 | `plan-long.md`、`plan-status.md` | 计划状态 | HO-01 的 Python 断言 |

## 里程碑验收与回滚

| 里程碑 | 完成条件 | 发布/证据 | 回滚或前滚 |
|---|---|---|---|
| M0 | 计划级双审 PASS，尚无本计划代码 | 评审记录在本文件 | 改计划文本 |
| M1 | RT-01 `done / complete` | `0.1.21` 与 `ADR-RC-09` | immutable-release：tag 与 Release 保留，下一补丁前滚 |
| M2 | RT-11 `done / complete` | `0.1.31`。四个事件名称可回放 | 同上 |
| M3 | BD-03 `done / complete` | `0.1.34`。三类预算测试通过 | 同上 |
| M4 | LG-02 `done / complete` | `0.1.36` | 同上 |
| M5 | FIX-02（`0.1.37`）、FIX-01（`0.1.38`）、FIX-05（`0.1.39`）、FIX-04（`0.1.40`）、FIX-06（`0.1.41`）、FIX-03（`0.1.42`）、GS-01 与 HO-01 `done / complete`，全量收口门全绿 | `0.1.37`、`0.1.38`、`0.1.39`、`0.1.40`、`0.1.41`、`0.1.42` 与两张 `no-release` 的 `main` CI | `0.1.37`、`0.1.38`、`0.1.39`、`0.1.40`、`0.1.41` 与 `0.1.42` 保留不可变并下补丁前滚；`no-release` revert 文档提交 |

### 故障恢复矩阵

| 故障点 | 可接受残留 | 恢复动作 | 禁止结果 |
|---|---|---|---|
| 假后端在提交前取消 | 无新记录 | 返回 `MW-RT-004` | 出现半条容器、会话或绑定 |
| 归档或文档检查失败 | 无新文件 | 返回 `MW-BND-*`，不调用写入回调 | 目标目录之外出现文件 |
| 账本 schema 不为 1 | 原文件字节不变 | 返回 `MW-LED-001` | 把版本 2 的文件改写成版本 1 |
| 对账函数中途返回错误 | 输入账本不变 | 返回 `MW-LED-002` 或空计划 | 函数自己删文件或杀进程 |

## 风险登记

| 风险 | 影响 | 缓解 | 任务 |
|---|---|---|---|
| Windows 上创建符号链接需要特权 | 中。`runtime_mount` 的 Windows 用例可能在 CI 失败 | 用例只在 `cfg(windows)` 编译。失败时按 ER-10 另开 `FIX-*`，不把 Unix 结果写成 Windows 通过 | RT-05 |
| 事件帧不能带容器 id | 中。GUI 不能只靠事件还原列表 | `ADR-RC-05` 写明限制。`DEFER-RC-01` | RT-11、GS-01 |
| 23 次独立 Release（原 17 次加 ER-10 与 G-09 增设的 FIX-02、FIX-01、FIX-05、FIX-04、FIX-06 与 FIX-03）拉长日历 | 中。中间版本只有契约、没有可运行容器 | 每卡仍独立 bump。不合并发布 | 全部 implementation |
| 下游不调用预算函数就写层 | 高。`SB-01` 的库会形同虚设 | `DEP-RC-03` 规定 `MW-02` 与 `DC-01` 必须调用 | BD-01、BD-02、BD-03 |
| 计划级审查已由仓库外 R5 通过 | 入口卡可以按已审文本开工 | `RT-12` 为 `done` / `complete`。评审表不追加计划级 `PASS` 行 | M0 |

## 性能与容量摘要

| 操作 | 单次成本 | 累积成本 | 预算/上限 | 平台 | 验证 |
|---|---|---|---|---|---|
| 容器日志保留 | 一条最多 16384 字节 | 最多 256 条 | 4 MiB | 三端 | `runtime_logs` |
| 文档检查 | 一次线性扫描 | 不保留语法树 | 1048576 字节，深度 32 | 三端 | `bounds_document` |
| 归档预算 | 只看元数据 | 不解压 | 10000 条，单条 64 MiB，合计 256 MiB，压缩比 100 | 三端 | `bounds_budget` |
| daemon 事件环 | 不变 | 仍是 256 条帧 | 与容器日志分开 | 三端 | 既有 `daemon_events` 加 `runtime_events` |

## 兼容与文档收口

- [ ] `COMPOSE_COMPATIBILITY.md` 只在 RT-01 增加一句，执行等级保持 `unsupported`
- [ ] 无新 CLI 命令，命令文档为 `N/A`
- [ ] 无 Compose 用户文档变更。GUI 只有 `GS-01` 的开发对照
- [ ] `docs/development/architecture.md` 与 `docs/development/ipc-protocol.md` 由对应卡更新
- [ ] `docs/error-codes.md` 收齐 `ADR-RC-02` 的代码
- [ ] `tests/INDEX.md` 收齐各卡 target
- [ ] 新测试位于 crate 的 `tests/` 下，由 Cargo 发现，不需要额外 `[[test]]`
- [ ] `plan-long.md` 与 `plan-status.md` 在建立时和 `HO-01` 各更新一次

## 独立评审记录 (Review log)

Result 只允许 `PASS` 或 `FAIL`。下表只记录仓库外的独立审查。起草者的自审写在「评审结论与修订记录」，不记为 `VERDICT`。R1、R2 与 R4 均为 FAIL。R3 的 Hermes 为 FAIL。OpenCode 曾在 `2026-12-15 04:06:46 UTC` 那一版字节上给出 `PASS`，该版不是本文件。计划级 Result 没有 `PASS`。仓库外 R5 对摘要 `354872ea118d5a7d5b6e2d560526f9aa1f683ab0ba59aca0084abb281427409d` 的两份 `VERDICT: PASS` 不是本文件的字节。`RT-12` 已按该外部结论开工。下表另有两行 `RT-12` 卡级 ER-05 `PASS`。它们只覆盖计划摘要 `7ea0996aef3b78c4f4dc692e849064065fdcde09aeef7aaae2ae4c972826511c` 与 Scope 中的十个文件哈希。这两行不覆盖本段之后新增的文本，也不覆盖 `0.1.20` bump。下表另有两行 `RT-01` 第一次卡级 ER-05 `FAIL`。它们只覆盖当时的计划 `319898e5f89cc488b285e3b40490489874588e6e84f7f857b0e58e7ee6e15b40` 与 `plan-status.md` `66d8334370931597a4a6a302f68492b18c5d41628e2f9e8653a8b8a3a1f5e3a8`，不覆盖 `2026-12-15 07:19:40 UTC` 的修订。下表另有两行 `RT-01` 卡级 ER-05 r2 `PASS`。它们只覆盖计划 `24406863d2dde03583f86e4bec344c9cc4d9d696268a5728014d59ebcc593298` 与评审记录里的十四个文件哈希，不覆盖本行，也不覆盖 `0.1.21`。下表另有两行 `RT-02` 卡级 ER-05 `PASS`。它们只覆盖计划 `9a8e8ec6cf331e8c815d5e63d67ec3e995137b1b7552ff22072c31c043c4b78b` 与评审记录里的十四个文件哈希，不覆盖本行，也不覆盖 `0.1.22`。下表另有两行 `RT-03` 卡级 ER-05 `PASS`。它们只覆盖计划 `7938f9015623102deda54e58eeed74c6158ace57a892b10ac24ebde56236d72a` 与评审记录里的十四个文件哈希，不覆盖本行，也不覆盖 `0.1.23`。下表另有两行 `RT-04` 卡级 ER-05 `PASS`。它们只覆盖计划 `de427f2ebb673c03e66fde9af5231beeb5dd4e1f80637e0cf28dff69546eca81` 与评审记录里的十四个文件哈希，不覆盖本行，也不覆盖 `0.1.24`。下表另有两行 `RT-05` 卡级 ER-05 `PASS`。它们只覆盖计划 `382c627951bbea642ae9d868a6fb8e002bae3284b7d73e068b6e10a85313d730` 与评审记录里的十四个文件哈希，不覆盖本行，也不覆盖 `0.1.25`。下表另有 `RT-06` 至 `RT-07` 的卡级 ER-05 `PASS`（分别只覆盖其被审树计划摘要 `62c496ff...`、`932b21a0...` 及对应十三个文件哈希，不覆盖本行与后续版本 bump），以及 `RT-08` 第一次卡级 ER-05 r1（OpenCode 第 10 节 P2 裁定 `FAIL`、Hermes `PASS`，只覆盖修订前 `b17710efeee2eb94ba3607bd8410fcf1af2084543e259ae5e754f30ba140638f` 等 14 个文件哈希，不覆盖 `2026-12-16 03:15:25 UTC` 修订），以及 `RT-08` 卡级 ER-05 r2 的两行 `PASS`（只覆盖摘要 `461ba368bf0a11c3ad2b2528b7dc8445aebf00bfb04e2f3ce285875e0498d6c6` 与评审记录里的十四个文件哈希，不覆盖本行与 `0.1.28` bump），以及 `RT-09` 第一次卡级 ER-05 r1（OpenCode `FAIL` 0/0/1 P2、Hermes `PASS` 0/0/0，只覆盖修订前 `bd002038affaab04a25394676962f336b2b34c658cef58a5a2e126a04bda5bbc` 等 11 个文件哈希，不覆盖 `2026-12-16 03:59:12 UTC` 修订）。

| Round | Reviewer | Scope | Result | P0/P1 | P2 处置 | Evidence |
|---|---|---|---|---|---|---|
| R1 | OpenCode | 全部任务卡 | FAIL | 0/5 | 4 条未接受；本修订关闭，不由评审者接受 | 仓库外 `tmp/midway-rc-plan/opencode-review-r1.md` |
| R1 | Hermes | 全部任务卡 | FAIL | 0/6 | 3 条未接受；本修订关闭，不由评审者接受 | 仓库外 `tmp/midway-rc-plan/hermes-review-r1.md` |
| R2 | OpenCode | 全部任务卡 | FAIL | 0/0 | 3 条未接受；本修订关闭，不由评审者接受 | 仓库外 `tmp/midway-rc-plan/opencode-review-r2.md` |
| R2 | Hermes | 全部任务卡 | FAIL | 0/0 | 2 条未接受；本修订关闭，不由评审者接受 | 仓库外 `tmp/midway-rc-plan/hermes-review-r2.md` |
| R3 | Hermes | 全部任务卡 | FAIL | 0/0 | 1 条未接受；本修订关闭，不由评审者接受 | 仓库外 `tmp/midway-rc-plan/hermes-review-r3.md` |
| R4 | OpenCode | 全部任务卡，计划 `9d71374211164ad509c2e0a9ba2105759642f866c9dd482061d9b262a9e5398c` | FAIL | 0/0 | 1 条未接受；本修订关闭，不由评审者接受 | 仓库外 `tmp/midway-rc-plan/opencode-review-r4.md` |
| R4 | Hermes | 全部任务卡，计划 `9d71374211164ad509c2e0a9ba2105759642f866c9dd482061d9b262a9e5398c` | FAIL | 0/0 | 1 条未接受；本修订关闭，不由评审者接受 | 仓库外 `tmp/midway-rc-plan/hermes-review-r4.md` |
| RT-12 ER-05 | OpenCode | `RT-12` 被审树。计划 `7ea0996aef3b78c4f4dc692e849064065fdcde09aeef7aaae2ae4c972826511c`。`catalog.rs` `4ec892ae64dda95bc68174d4794294c7ba9ec737ac51d9f65a1557874a285212`；`envelope/mod.rs` `947428f1edbc263bfc67aa3f2ed20cb2f0ebf0e8e2cf1809b9b1220f0fb3ad0e`；`runtime_category.rs` `97f1c868f83afc20c9524a725da796f753e1203be57e8c646d01a86e9ddb2b47`；`error_catalog.rs` `6df6f8c7969c6831b0cf7f3ca17771b56cc1a65293f9d42189dfc9a783d66ba8`；`error-codes.md` `41bfd4ec2d2592a3109e2701fe2bc86ddeb336964b2d2f6685236c9a3155c680`；`architecture.md` `7d3e1fbcc6dd6f349e2207639d074dd1c5c546c46b4d49e2fab1c384f426794b`；`tests/INDEX.md` `06bbdbc7b55ec2ab18dcf15fbb3749374c7dced04ae5c710a380e04d19188080`；`plan-status.md` `18c266ca018e9e5fca9aae9dba347d5d967bd595a0418d5b0622e0a14482a08d`；`plan-long.md` `ba253611229d6ff22bdfc9508543c88c6c3d65b7bf2267fb2069757a5711269c`。本行与 `0.1.20` bump 不在范围内 | PASS | 0/0 | 0 | 仓库外 `tmp/midway-rc-plan/opencode-review-rt12.md`。首行 `VERDICT: PASS`。复跑 run `30929d92-e63e-4f69-8475-e8946b70c5a3`，1/1 PASS |
| RT-12 ER-05 | Hermes | `RT-12` 被审树。计划 `7ea0996aef3b78c4f4dc692e849064065fdcde09aeef7aaae2ae4c972826511c`。`catalog.rs` `4ec892ae64dda95bc68174d4794294c7ba9ec737ac51d9f65a1557874a285212`；`envelope/mod.rs` `947428f1edbc263bfc67aa3f2ed20cb2f0ebf0e8e2cf1809b9b1220f0fb3ad0e`；`runtime_category.rs` `97f1c868f83afc20c9524a725da796f753e1203be57e8c646d01a86e9ddb2b47`；`error_catalog.rs` `6df6f8c7969c6831b0cf7f3ca17771b56cc1a65293f9d42189dfc9a783d66ba8`；`error-codes.md` `41bfd4ec2d2592a3109e2701fe2bc86ddeb336964b2d2f6685236c9a3155c680`；`architecture.md` `7d3e1fbcc6dd6f349e2207639d074dd1c5c546c46b4d49e2fab1c384f426794b`；`tests/INDEX.md` `06bbdbc7b55ec2ab18dcf15fbb3749374c7dced04ae5c710a380e04d19188080`；`plan-status.md` `18c266ca018e9e5fca9aae9dba347d5d967bd595a0418d5b0622e0a14482a08d`；`plan-long.md` `ba253611229d6ff22bdfc9508543c88c6c3d65b7bf2267fb2069757a5711269c`。本行与 `0.1.20` bump 不在范围内 | PASS | 0/0 | 0 | 仓库外 `tmp/midway-rc-plan/hermes-review-rt12.md`。首行 `VERDICT: PASS`。复跑 run `6a6bf498-aa53-4b80-b23e-bc9f9b578cfa`，1/1 PASS |
| RT-01 ER-05 r1 | OpenCode | `RT-01` 第一次被审树。计划 `319898e5f89cc488b285e3b40490489874588e6e84f7f857b0e58e7ee6e15b40`。`plan-status.md` `66d8334370931597a4a6a302f68492b18c5d41628e2f9e8653a8b8a3a1f5e3a8`。本行不在范围内 | FAIL | 0/0 | 1 条未接受；`2026-12-15 07:19:40 UTC` 修订关闭，不由评审者接受 | 仓库外 `tmp/midway-rc-plan/opencode-review-rt01.md`。首行 `VERDICT: FAIL` |
| RT-01 ER-05 r1 | Hermes | `RT-01` 第一次被审树。计划 `319898e5f89cc488b285e3b40490489874588e6e84f7f857b0e58e7ee6e15b40`。`plan-status.md` `66d8334370931597a4a6a302f68492b18c5d41628e2f9e8653a8b8a3a1f5e3a8`。本行不在范围内 | FAIL | 0/0 | 1 条未接受；`2026-12-15 07:19:40 UTC` 修订关闭，不由评审者接受 | 仓库外 `tmp/midway-rc-plan/hermes-review-rt01.md`。首行 `VERDICT: FAIL` |
| RT-01 ER-05 r2 | OpenCode | `RT-01` 被审树。计划 `24406863d2dde03583f86e4bec344c9cc4d9d696268a5728014d59ebcc593298`。`Cargo.toml` `cf164161ec0cc6d5ec9f37793c1df0992a214136791018f880d54519f6b866a0`；`Cargo.lock` `523435ddbbc10aaac1416e0707412ad88e8ba020f54d113c9bf80f14733dccd1`；`README.md` `321b48911fa08427e13fa7b26eb510c69295a13288af01a90d25c59e7a1327f8`；`COMPOSE_COMPATIBILITY.md` `6a2f8dcf2a6c4ea7ccd14b8f37b1e47abb825dea498c62784cb9555912e4640e`；`crates/midway-runtime/Cargo.toml` `48afc491fb1987489c141c08348fd26b191fa842f5852cfaf4ac912396aa8b55`；`src/lib.rs` `e8d88b0d9d71f95851811bd82916ecdd635692327129ef989182dd1638766726`；`contract/mod.rs` `ae7c22b195cff45f13c8c85ca862127523a02feeed7e6b84d08921938027c0b8`；`fake/mod.rs` `fe31437c15efce1fbce9ca70e874e1fdbbfe54cc7c8650dbb9cf6446251e600c`；`tests/runtime_caps.rs` `287eab7d4f3e2deccb27139ca0210b1365169b98c3b9b8e3718d558bb0c7fd91`；`architecture.md` `782ecd42d828f7575facc4ac4dd993d2ef1404b011f5820e033e755461b5489f`；`tests/INDEX.md` `245d53efaab383cf30104cce726f2c469dc24e8764098aab4fb7de90a4d0c247`；`plan-status.md` `f2dfd369774b085d2cc1508b3f5fad50c10f9e08a5dcfa561b6d13911c163619`；`plan-long.md` `39828ceb518086c7ccf50ea291c439586c3fed4a85072960378be0a729f2d14e`。本行与 `0.1.21` bump 不在范围内 | PASS | 0/0 | 0 | 仓库外 `tmp/midway-rc-plan/opencode-review-rt01-r2.md`。首行 `VERDICT: PASS`。复跑 run `1b492f75-c4b0-4036-b94d-ddd339938457`，3/3 PASS |
| RT-01 ER-05 r2 | Hermes | `RT-01` 被审树。计划 `24406863d2dde03583f86e4bec344c9cc4d9d696268a5728014d59ebcc593298`。`Cargo.toml` `cf164161ec0cc6d5ec9f37793c1df0992a214136791018f880d54519f6b866a0`；`Cargo.lock` `523435ddbbc10aaac1416e0707412ad88e8ba020f54d113c9bf80f14733dccd1`；`README.md` `321b48911fa08427e13fa7b26eb510c69295a13288af01a90d25c59e7a1327f8`；`COMPOSE_COMPATIBILITY.md` `6a2f8dcf2a6c4ea7ccd14b8f37b1e47abb825dea498c62784cb9555912e4640e`；`crates/midway-runtime/Cargo.toml` `48afc491fb1987489c141c08348fd26b191fa842f5852cfaf4ac912396aa8b55`；`src/lib.rs` `e8d88b0d9d71f95851811bd82916ecdd635692327129ef989182dd1638766726`；`contract/mod.rs` `ae7c22b195cff45f13c8c85ca862127523a02feeed7e6b84d08921938027c0b8`；`fake/mod.rs` `fe31437c15efce1fbce9ca70e874e1fdbbfe54cc7c8650dbb9cf6446251e600c`；`tests/runtime_caps.rs` `287eab7d4f3e2deccb27139ca0210b1365169b98c3b9b8e3718d558bb0c7fd91`；`architecture.md` `782ecd42d828f7575facc4ac4dd993d2ef1404b011f5820e033e755461b5489f`；`tests/INDEX.md` `245d53efaab383cf30104cce726f2c469dc24e8764098aab4fb7de90a4d0c247`；`plan-status.md` `f2dfd369774b085d2cc1508b3f5fad50c10f9e08a5dcfa561b6d13911c163619`；`plan-long.md` `39828ceb518086c7ccf50ea291c439586c3fed4a85072960378be0a729f2d14e`。本行与 `0.1.21` bump 不在范围内 | PASS | 0/0 | 0 | 仓库外 `tmp/midway-rc-plan/hermes-review-rt01-r2.md`。首行 `VERDICT: PASS`。复跑 run `b62abd00-5c81-424f-9783-d056be967883`，3/3 PASS |
| RT-02 ER-05 | OpenCode | `RT-02` 被审树。计划 `9a8e8ec6cf331e8c815d5e63d67ec3e995137b1b7552ff22072c31c043c4b78b`。`Cargo.toml` `dee0805de334a3de0132f020b09d3dc692c71c8bca5bdd4f0b47c5a0b7940fb8`；`catalog.rs` `98ae39f60c31b129390263d2d6301a3050c872953fd3623d5d264c66dc712aa2`；`error_catalog.rs` `8cf7b0055c6861ef7e98777f029d392b06338b70f874bfb90bff5d579b95eac8`；`src/lib.rs` `ea881cd94b9841ce235d395669cb55eeeca050f74eeb5c5cec108af4f6e4c9c6`；`contract/mod.rs` `ae7c22b195cff45f13c8c85ca862127523a02feeed7e6b84d08921938027c0b8`；`fake/mod.rs` `06e2ee63ee8e1906324d7a7c5f7cd45fee0152e328e551dc7b1ffb22f2f653ab`；`lifecycle/mod.rs` `2911121fac01ca226dd0a131ad3f5c2fc6e0729409a0720e280479f827ed36fa`；`tests/runtime_lifecycle.rs` `e4a3bf16ac756f601614c48b4819c8fc9887dc6a17822614caeda5bbd1e2bb85`；`error-codes.md` `302bd5bd0ac0b130a254b801281d83c71625039ae113be2cb406dc1b6d2bc9a3`；`architecture.md` `185db86768a87c55ba4792e3177bc6171df49a73443e603fd1196bbecf1b98f1`；`tests/INDEX.md` `7b9b2b96c54b98e5df2f5676fc7f619b2085d461ee5ff1e43a40baa5b72f48ea`；`plan-status.md` `53dc5dbdad079f38cac321fb3e262209a9ffe760f037d64b5f402249150c2557`；`plan-long.md` `1bfcf4fa2a27bc4865b5e13a88f1f558f8100c19e69baa3490f5f0e6ffbe0e4a`。本行与 `0.1.22` bump 不在范围内 | PASS | 0/0 | 0 | 仓库外 `tmp/midway-rc-plan/opencode-review-rt02.md`。首行 `VERDICT: PASS`。复跑 run `e61e35f5-7091-474a-8084-cfdc2782cabe`，5/5 PASS |
| RT-02 ER-05 | Hermes | `RT-02` 被审树。计划 `9a8e8ec6cf331e8c815d5e63d67ec3e995137b1b7552ff22072c31c043c4b78b`。`Cargo.toml` `dee0805de334a3de0132f020b09d3dc692c71c8bca5bdd4f0b47c5a0b7940fb8`；`catalog.rs` `98ae39f60c31b129390263d2d6301a3050c872953fd3623d5d264c66dc712aa2`；`error_catalog.rs` `8cf7b0055c6861ef7e98777f029d392b06338b70f874bfb90bff5d579b95eac8`；`src/lib.rs` `ea881cd94b9841ce235d395669cb55eeeca050f74eeb5c5cec108af4f6e4c9c6`；`contract/mod.rs` `ae7c22b195cff45f13c8c85ca862127523a02feeed7e6b84d08921938027c0b8`；`fake/mod.rs` `06e2ee63ee8e1906324d7a7c5f7cd45fee0152e328e551dc7b1ffb22f2f653ab`；`lifecycle/mod.rs` `2911121fac01ca226dd0a131ad3f5c2fc6e0729409a0720e280479f827ed36fa`；`tests/runtime_lifecycle.rs` `e4a3bf16ac756f601614c48b4819c8fc9887dc6a17822614caeda5bbd1e2bb85`；`error-codes.md` `302bd5bd0ac0b130a254b801281d83c71625039ae113be2cb406dc1b6d2bc9a3`；`architecture.md` `185db86768a87c55ba4792e3177bc6171df49a73443e603fd1196bbecf1b98f1`；`tests/INDEX.md` `7b9b2b96c54b98e5df2f5676fc7f619b2085d461ee5ff1e43a40baa5b72f48ea`；`plan-status.md` `53dc5dbdad079f38cac321fb3e262209a9ffe760f037d64b5f402249150c2557`；`plan-long.md` `1bfcf4fa2a27bc4865b5e13a88f1f558f8100c19e69baa3490f5f0e6ffbe0e4a`。本行与 `0.1.22` bump 不在范围内 | PASS | 0/0 | 0 | 仓库外 `tmp/midway-rc-plan/hermes-review-rt02.md`。首行 `VERDICT: PASS`。复跑 run `753e5c03-3347-484f-9380-d88c1b0a1a4a`，5/5 PASS |
| RT-03 ER-05 | OpenCode | `RT-03` 被审树。计划 `7938f9015623102deda54e58eeed74c6158ace57a892b10ac24ebde56236d72a`。`Cargo.toml` `65713e17e251712d46d0484b37fab0f8467fb9c2ce9a110aadf35258a4d11f62`；`catalog.rs` `358f060b3f96b2f4f3cc4fd13553a1072a562e8f21862e8929083cde78475f7a`；`error_catalog.rs` `26521ab0289ce8028322133b81c51641f8039d82ddb7dcc34d2af75e2a6c6141`；`src/lib.rs` `04537f313c490d7fa4233d85120749e0b7b61791355d7f9f29a4680f20b06d8a`；`contract/mod.rs` `727a88d0d933979fffeb05097ac0cfbab8c7fd740b4a47e729826a292242d69e`；`exec/mod.rs` `cb0c61afef7161fca22c312e73200ea1f5bde989c2a90b2d2c77f0195fd099e9`；`fake/mod.rs` `9fdd4ed29e0806f0dd0bec8b88658650780d8fcd207a62297bef006fd09503e8`；`tests/runtime_exec.rs` `2e68d7675486cddfde74e9278812acf9d3d1fbc09482c30ae4ec37ddea8ce4e7`；`error-codes.md` `e517b38ff7bd64462c6e2cceb5e6adc8cec0b4191c7a4ac1245690cb3adc58e6`；`architecture.md` `51f66f50291746c0b35575cc46cbcdee4d3742d1568e3027d0137b27475fe824`；`tests/INDEX.md` `ae22b64183ed411e6a94190c6b1c2a950c371f5f228b168eb2cf2aeed06c4902`；`plan-status.md` `974a60c39e1e1b2897d0c8448b4d8bcf4fbfcfab6ed09f990e19068224d1f1c0`；`plan-long.md` `5f42f92ece1f1241eb2a94c270193317bc6275c0c029e9df0411e4fc3474fc43`。本行与 `0.1.23` bump 不在范围内 | PASS | 0/0 | 0 | 仓库外 `tmp/midway-rc-plan/opencode-review-rt03.md`。首行 `VERDICT: PASS`。复跑 run `7d54e23d-0f39-48f6-a95c-28ebcfec8493`，4/4 PASS |
| RT-03 ER-05 | Hermes | `RT-03` 被审树。计划 `7938f9015623102deda54e58eeed74c6158ace57a892b10ac24ebde56236d72a`。`Cargo.toml` `65713e17e251712d46d0484b37fab0f8467fb9c2ce9a110aadf35258a4d11f62`；`catalog.rs` `358f060b3f96b2f4f3cc4fd13553a1072a562e8f21862e8929083cde78475f7a`；`error_catalog.rs` `26521ab0289ce8028322133b81c51641f8039d82ddb7dcc34d2af75e2a6c6141`；`src/lib.rs` `04537f313c490d7fa4233d85120749e0b7b61791355d7f9f29a4680f20b06d8a`；`contract/mod.rs` `727a88d0d933979fffeb05097ac0cfbab8c7fd740b4a47e729826a292242d69e`；`exec/mod.rs` `cb0c61afef7161fca22c312e73200ea1f5bde989c2a90b2d2c77f0195fd099e9`；`fake/mod.rs` `9fdd4ed29e0806f0dd0bec8b88658650780d8fcd207a62297bef006fd09503e8`；`tests/runtime_exec.rs` `2e68d7675486cddfde74e9278812acf9d3d1fbc09482c30ae4ec37ddea8ce4e7`；`error-codes.md` `e517b38ff7bd64462c6e2cceb5e6adc8cec0b4191c7a4ac1245690cb3adc58e6`；`architecture.md` `51f66f50291746c0b35575cc46cbcdee4d3742d1568e3027d0137b27475fe824`；`tests/INDEX.md` `ae22b64183ed411e6a94190c6b1c2a950c371f5f228b168eb2cf2aeed06c4902`；`plan-status.md` `974a60c39e1e1b2897d0c8448b4d8bcf4fbfcfab6ed09f990e19068224d1f1c0`；`plan-long.md` `5f42f92ece1f1241eb2a94c270193317bc6275c0c029e9df0411e4fc3474fc43`。本行与 `0.1.23` bump 不在范围内 | PASS | 0/0 | 0 | 仓库外 `tmp/midway-rc-plan/hermes-review-rt03.md`。首行 `VERDICT: PASS`。复跑 run `eceb8e16-62df-418f-810b-6ad4939a3f9a`，4/4 PASS |
| RT-04 ER-05 | OpenCode | `RT-04` 被审树。计划 `de427f2ebb673c03e66fde9af5231beeb5dd4e1f80637e0cf28dff69546eca81`。`Cargo.toml` `4c01fee36d1e715fbc91ea2a33c5a02d91c9c09d352a6757294c92fdb17f5106`；`catalog.rs` `3b8da3744151cd6ecef05fd25d544d754f41cd0a2990ed5aeb797f565e7675d8`；`error_catalog.rs` `881a8d562d312a21f2a7616f87136ebd38f5699302f0157b578ad0476ac02836`；`src/lib.rs` `262400aae349490fa1ae9e1cd2189b24700e9922c5e65e3c91240516331e9211`；`contract/mod.rs` `159083cd2d9c22318715c06eb7415ebf6fde0659d75e25be94cf6869fe716f6e`；`fake/mod.rs` `3d47326254fa5dfedbbc21f33cfe90c1f302e86c70e4949042612a72eabf2098`；`pty/mod.rs` `64fdde854cf48149dbc72caefa9343b6699c695a774495a6376e49557fbd4c5d`；`tests/runtime_pty.rs` `9e511048f082d690af1f0c59811bc8cc7595c30770561c6d3e5bae8ccee6997a`；`error-codes.md` `0a64c2d4bde1a67235e2dc2f982dffc4962086c541d820edac10fc3680734067`；`architecture.md` `cdab2f10eba7c8d9de6b8cfb6dd626d16ed3c16699351f9e92b5efc7ee981ff8`；`tests/INDEX.md` `8045a0e243bdb6bd73d259b586f64034abc3616bc32fb950730799547c3c18b1`；`plan-status.md` `3b16cef4631d17ecbc625c407fb82c1cde2677bf8587f33e7ac930e01a6a11ff`；`plan-long.md` `4eeddeb197f863c8fa1351ceceb4a12c9da42ef4075d108ca83b4e2ca9d1b60c`。本行与 `0.1.24` bump 不在范围内 | PASS | 0/0 | 0 | 仓库外 `tmp/midway-rc-plan/opencode-review-rt04.md`。首行 `VERDICT: PASS`。复跑 run `b0312301-4619-46f5-9250-75018d28e466`，5/5 PASS |
| RT-04 ER-05 | Hermes | `RT-04` 被审树。计划 `de427f2ebb673c03e66fde9af5231beeb5dd4e1f80637e0cf28dff69546eca81`。`Cargo.toml` `4c01fee36d1e715fbc91ea2a33c5a02d91c9c09d352a6757294c92fdb17f5106`；`catalog.rs` `3b8da3744151cd6ecef05fd25d544d754f41cd0a2990ed5aeb797f565e7675d8`；`error_catalog.rs` `881a8d562d312a21f2a7616f87136ebd38f5699302f0157b578ad0476ac02836`；`src/lib.rs` `262400aae349490fa1ae9e1cd2189b24700e9922c5e65e3c91240516331e9211`；`contract/mod.rs` `159083cd2d9c22318715c06eb7415ebf6fde0659d75e25be94cf6869fe716f6e`；`fake/mod.rs` `3d47326254fa5dfedbbc21f33cfe90c1f302e86c70e4949042612a72eabf2098`；`pty/mod.rs` `64fdde854cf48149dbc72caefa9343b6699c695a774495a6376e49557fbd4c5d`；`tests/runtime_pty.rs` `9e511048f082d690af1f0c59811bc8cc7595c30770561c6d3e5bae8ccee6997a`；`error-codes.md` `0a64c2d4bde1a67235e2dc2f982dffc4962086c541d820edac10fc3680734067`；`architecture.md` `cdab2f10eba7c8d9de6b8cfb6dd626d16ed3c16699351f9e92b5efc7ee981ff8`；`tests/INDEX.md` `8045a0e243bdb6bd73d259b586f64034abc3616bc32fb950730799547c3c18b1`；`plan-status.md` `3b16cef4631d17ecbc625c407fb82c1cde2677bf8587f33e7ac930e01a6a11ff`；`plan-long.md` `4eeddeb197f863c8fa1351ceceb4a12c9da42ef4075d108ca83b4e2ca9d1b60c`。本行与 `0.1.24` bump 不在范围内 | PASS | 0/0 | 0 | 仓库外 `tmp/midway-rc-plan/hermes-review-rt04.md`。首行 `VERDICT: PASS` |
| RT-05 ER-05 | OpenCode | `RT-05` 被审树。计划 `382c627951bbea642ae9d868a6fb8e002bae3284b7d73e068b6e10a85313d730`。`Cargo.toml` `de6ff829b58f07d095505ee3e2007b9dec2d28908ecbcdea9652c0a2e167bbc9`；`catalog.rs` `54bfb1631d44d5e9beb73bed8da2437d6688e36184ad61c766c3551354ddc0ed`；`error_catalog.rs` `28fc66a1c654dd5ca40f01ab95b2e8bf040507b71ff16d2223bfc687d5465cc4`；`src/lib.rs` `6295358a4a9b47eebe77ccacaeaea8d5d753f2eaa75abbc3f433bab9dce767f8`；`contract/mod.rs` `fe4820d250cdb1489e18a3af2d6f11b7ebe123d1aedc9b0b6ca18feaac29e886`；`fake/mod.rs` `b95ec5bafcf6384c6a5589a29b76e76b310647910dce7c540c48b490fc84fcb9`；`mount/mod.rs` `f5691c45d2d7d9dc69084fc15dd228296349e2fd4bdffd812e82598c86bec883`；`tests/runtime_mount.rs` `342ac5f3f37da6f3732391c66597e79db3116b038f37c56b62b6a1cd96e02fee`；`error-codes.md` `231b2a8a242a89540fadd3c6fa85ed763880d358c2deeb63f7c9b0b8993aa2e7`；`architecture.md` `1e870b7ebf5375ed2b422e4b06e199ec2ddf12bfb460d435273f0bd83fc2b1f5`；`tests/INDEX.md` `0ece031a9f30f0383a3fcc23130f153e78573d89dcda58d788baf30cfac997cd`；`plan-status.md` `84d8afc2a93ad5052ed13bac68150e7070c78196ba8a3795e443e104b038316a`；`plan-long.md` `8a7420d814333d6f8ccbedae66a5dfe9ceb8b320c5b94d9947567e5ec686a873`。本行与 `0.1.25` bump 不在范围内 | PASS | 0/0 | 0 | 仓库外 `tmp/midway-rc-plan/opencode-review-rt05.md`。首行 `VERDICT: PASS`。复跑 `runtime_mount` 5/5（run `a1eaae71-e474-4ff1-9f1f-ab96885f8731`）与 `error_catalog` 6/6（run `4bb7d315-9f10-4675-b52e-c3ab332877bd`） |
| RT-05 ER-05 | Hermes | `RT-05` 被审树。计划 `382c627951bbea642ae9d868a6fb8e002bae3284b7d73e068b6e10a85313d730`。`Cargo.toml` `de6ff829b58f07d095505ee3e2007b9dec2d28908ecbcdea9652c0a2e167bbc9`；`catalog.rs` `54bfb1631d44d5e9beb73bed8da2437d6688e36184ad61c766c3551354ddc0ed`；`error_catalog.rs` `28fc66a1c654dd5ca40f01ab95b2e8bf040507b71ff16d2223bfc687d5465cc4`；`src/lib.rs` `6295358a4a9b47eebe77ccacaeaea8d5d753f2eaa75abbc3f433bab9dce767f8`；`contract/mod.rs` `fe4820d250cdb1489e18a3af2d6f11b7ebe123d1aedc9b0b6ca18feaac29e886`；`fake/mod.rs` `b95ec5bafcf6384c6a5589a29b76e76b310647910dce7c540c48b490fc84fcb9`；`mount/mod.rs` `f5691c45d2d7d9dc69084fc15dd228296349e2fd4bdffd812e82598c86bec883`；`tests/runtime_mount.rs` `342ac5f3f37da6f3732391c66597e79db3116b038f37c56b62b6a1cd96e02fee`；`error-codes.md` `231b2a8a242a89540fadd3c6fa85ed763880d358c2deeb63f7c9b0b8993aa2e7`；`architecture.md` `1e870b7ebf5375ed2b422e4b06e199ec2ddf12bfb460d435273f0bd83fc2b1f5`；`tests/INDEX.md` `0ece031a9f30f0383a3fcc23130f153e78573d89dcda58d788baf30cfac997cd`；`plan-status.md` `84d8afc2a93ad5052ed13bac68150e7070c78196ba8a3795e443e104b038316a`；`plan-long.md` `8a7420d814333d6f8ccbedae66a5dfe9ceb8b320c5b94d9947567e5ec686a873`。本行与 `0.1.25` bump 不在范围内 | PASS | 0/0 | 0 | 仓库外 `tmp/midway-rc-plan/hermes-review-rt05.md`。首行 `VERDICT: PASS`。复跑 `runtime_mount` 5/5（run `3d419252-3e95-4a77-971c-26084048d39c`）与 `error_catalog` 6/6（run `4a0bf88e-8315-4b90-8fb7-16a686de8eb9`） |
| RT-06 ER-05 | OpenCode | `RT-06` 被审树。计划 `62c496ffdd0caa35b9ede3ae40b9b49c9b9f915447ab05d8f02cd73d7f720205`。`Cargo.toml` `fb25a86b2c4e44d6b1ac40e0c8753a8cda7a44ae7fde88571a7400cf63b6f493`；`catalog.rs` `f0d8591d56456820b67b7cab689b8d5c137d9953f1375f71a27310e8dfb34c8d`；`error_catalog.rs` `fc7959b110c6110785f1b4b059c91862c97f0dc2c5cf31763f08746408adddc8`；`src/lib.rs` `3a3a69afc2b756d1385148347fd9795987b7bc4fe7027da7a3d862439dfdcc68`；`contract/mod.rs` `f77cafdeac0b882de88d611bd7fad9090f0db1ae1119b17925b96177058864f3`；`fake/mod.rs` `ec1bf2ff4363f5b24bc33fb521299b70fb467ffcd56facd56743a760e069891c`；`port/mod.rs` `6f9da647b256b0ba8988c1237cbe175dfe9ba8454d6768c87b401f32ea181e4a`；`tests/runtime_port.rs` `33b4619aa7a5520daf813ace7fbd2cc4dd45da8d6dc8ec900416df1b7da85483`；`error-codes.md` `b005bc5c2421033ba8893a25739e156a1e2e1bdb59a631689ca970d1cfab8b20`；`architecture.md` `e25420189c7d20c2d8e0e3740ca8a04ff1e125cae4cab194782e9cc81fd9b24b`；`tests/INDEX.md` `c208e94d4b2d7ba7c7a864c04c2518b5be8917a8790e416a6088bbfaf04ade16`；`plan-status.md` `56808c0f7f64bcbc691a48a38eda2af7c11958d8da1f4608de5fb8f6b0fdd81e`；`plan-long.md` `6aff16742c5170626de59f874e0438d6c22d2c31a96ffb3b7abb2074e322321f`。本行与 `0.1.26` bump 不在范围内 | PASS | 0/0 | 0 | 仓库外 `tmp/midway-rc-plan/opencode-review-rt06.md`。首行 `VERDICT: PASS`。复跑 `runtime_port` 4/4（run `b7c13f1d-b07c-43f4-9384-b5ee665786e7`）与 `error_catalog` 6/6（run `febaff0d-9431-42b3-808b-ee7bcf1063ee`） |
| RT-06 ER-05 | Hermes | `RT-06` 被审树。计划 `62c496ffdd0caa35b9ede3ae40b9b49c9b9f915447ab05d8f02cd73d7f720205`。`Cargo.toml` `fb25a86b2c4e44d6b1ac40e0c8753a8cda7a44ae7fde88571a7400cf63b6f493`；`catalog.rs` `f0d8591d56456820b67b7cab689b8d5c137d9953f1375f71a27310e8dfb34c8d`；`error_catalog.rs` `fc7959b110c6110785f1b4b059c91862c97f0dc2c5cf31763f08746408adddc8`；`src/lib.rs` `3a3a69afc2b756d1385148347fd9795987b7bc4fe7027da7a3d862439dfdcc68`；`contract/mod.rs` `f77cafdeac0b882de88d611bd7fad9090f0db1ae1119b17925b96177058864f3`；`fake/mod.rs` `ec1bf2ff4363f5b24bc33fb521299b70fb467ffcd56facd56743a760e069891c`；`port/mod.rs` `6f9da647b256b0ba8988c1237cbe175dfe9ba8454d6768c87b401f32ea181e4a`；`tests/runtime_port.rs` `33b4619aa7a5520daf813ace7fbd2cc4dd45da8d6dc8ec900416df1b7da85483`；`error-codes.md` `b005bc5c2421033ba8893a25739e156a1e2e1bdb59a631689ca970d1cfab8b20`；`architecture.md` `e25420189c7d20c2d8e0e3740ca8a04ff1e125cae4cab194782e9cc81fd9b24b`；`tests/INDEX.md` `c208e94d4b2d7ba7c7a864c04c2518b5be8917a8790e416a6088bbfaf04ade16`；`plan-status.md` `56808c0f7f64bcbc691a48a38eda2af7c11958d8da1f4608de5fb8f6b0fdd81e`；`plan-long.md` `6aff16742c5170626de59f874e0438d6c22d2c31a96ffb3b7abb2074e322321f`。本行与 `0.1.26` bump 不在范围内 | PASS | 0/0 | 0 | 仓库外 `tmp/midway-rc-plan/hermes-review-rt06.md`。首行 `VERDICT: PASS`。复跑 `runtime_port` 4/4（run `e19ff1ea-0ef5-4059-82b9-a1a52dc6261b`）与 `error_catalog` 6/6（run `5efce179-1d66-4642-af9c-3d8e8090edfa`） |
| RT-07 ER-05 | OpenCode | `RT-07` 被审树。计划 `932b21a07a2fb7b8b1b05feab66eeaadfef4530743e39539107685bd0aa2c6c5`。`Cargo.toml` `491d71576e59a255c2b675e78dac6ca05eaa4c8044d1302bd395bf5f64410a16`；`catalog.rs` `66e97380cadfa4a8f33193915d755c2d657214c5293d18261b76d200a843d95a`；`error_catalog.rs` `01df5bf85280dc5c23dec2ebe290ac631c7b6cb6ef4968bb62e4bff2f568bf29`；`src/lib.rs` `acad3bb3c3256df33182bd1cbb3a42b2e8862259e39e76cf48de2dedd51a6304`；`contract/mod.rs` `0c207b781d1cebbc67a4fc1e9adf7a51d0c04d19e0ee34de3245ef61e4cadb6b`；`fake/mod.rs` `55513f175e9fd47d275c609ebfa8e23658376e1626a326e3762531e1646a2949`；`network/mod.rs` `ee6b56d7f0ab1d9d49477b6680960f00a7589bed40aa81cf902cbc7e85d040e1`；`tests/runtime_network.rs` `e2f9004b6fa82da2f5ff89084b3e22bf653c53336fb9619debe6cd59b90595eb`；`error-codes.md` `692e0060d6e30b68d629c25053309574d31b18839a98a05f53f9d78727ac968c`；`architecture.md` `b6e742df9381e59a7dd3e265e5c3494e407ce427cda7ac94177975de97616102`；`tests/INDEX.md` `62ff4cefb24464484bb14267792a27ecc15f678182d8bab5c899d4a48f9cf849`；`plan-status.md` `19bb404f0ed441ebc9d4bd7ff373804de511a4e8b20fd85553802ab28d44d7aa`；`plan-long.md` `2f93acde15221a7dffd62600a73c02d5522060f8dadf144981a5db95d40f12c1`。本行与 `0.1.27` bump 不在范围内 | PASS | 0/0 | 0 | 仓库外 `tmp/midway-rc-plan/opencode-review-rt07.md`。首行 `VERDICT: PASS`。复跑 `runtime_network` 4/4（run `c5d23352-c5c8-4c48-826f-3e177bd63976`）与 `error_catalog` 6/6（run `4f566408-58a2-40f1-baba-345cab23b75f`） |
| RT-07 ER-05 | Hermes | `RT-07` 被审树。计划 `932b21a07a2fb7b8b1b05feab66eeaadfef4530743e39539107685bd0aa2c6c5`。`Cargo.toml` `491d71576e59a255c2b675e78dac6ca05eaa4c8044d1302bd395bf5f64410a16`；`catalog.rs` `66e97380cadfa4a8f33193915d755c2d657214c5293d18261b76d200a843d95a`；`error_catalog.rs` `01df5bf85280dc5c23dec2ebe290ac631c7b6cb6ef4968bb62e4bff2f568bf29`；`src/lib.rs` `acad3bb3c3256df33182bd1cbb3a42b2e8862259e39e76cf48de2dedd51a6304`；`contract/mod.rs` `0c207b781d1cebbc67a4fc1e9adf7a51d0c04d19e0ee34de3245ef61e4cadb6b`；`fake/mod.rs` `55513f175e9fd47d275c609ebfa8e23658376e1626a326e3762531e1646a2949`；`network/mod.rs` `ee6b56d7f0ab1d9d49477b6680960f00a7589bed40aa81cf902cbc7e85d040e1`；`tests/runtime_network.rs` `e2f9004b6fa82da2f5ff89084b3e22bf653c53336fb9619debe6cd59b90595eb`；`error-codes.md` `692e0060d6e30b68d629c25053309574d31b18839a98a05f53f9d78727ac968c`；`architecture.md` `b6e742df9381e59a7dd3e265e5c3494e407ce427cda7ac94177975de97616102`；`tests/INDEX.md` `62ff4cefb24464484bb14267792a27ecc15f678182d8bab5c899d4a48f9cf849`；`plan-status.md` `19bb404f0ed441ebc9d4bd7ff373804de511a4e8b20fd85553802ab28d44d7aa`；`plan-long.md` `2f93acde15221a7dffd62600a73c02d5522060f8dadf144981a5db95d40f12c1`。本行与 `0.1.27` bump 不在范围内 | PASS | 0/0 | 0 | 仓库外 `tmp/midway-rc-plan/hermes-review-rt07.md`。首行 `VERDICT: PASS`。复跑 `runtime_network` 4/4（run `0f3b665c-8f93-4ed7-a78d-38cbb2dcfcbb`）与 `error_catalog` 6/6（run `a59c67d4-e5d5-4fc2-829b-9af6f40d6395`） |
| RT-08 ER-05 r1 | OpenCode | `RT-08` 第一次被审树。计划 `b17710efeee2eb94ba3607bd8410fcf1af2084543e259ae5e754f30ba140638f`。`Cargo.toml` `ea51d9084998358809578c1ba22696e61e0eb5b7a048b02a064fa95440fc77e5`；`catalog.rs` `49b0c204fadeb472d12e94e9640a918ccc2e2fb6f2ea677223cec0e626856849`；`error_catalog.rs` `ef0239ac2c045ff9c193ed3951055ee65629252d199b50c1c8f5b61f41384ecd`；`src/lib.rs` `a02cf119b1a7328160b8813819794b0946881708fb2b5c89b6619606cee78ee7`；`contract/mod.rs` `96e7ee35c54f7115d7ec3fb18154dc33f0b2c856982b7caf5b5e77370f40527d`；`fake/mod.rs` `649eaba54869e38178f2918398899f3016718e20029399d24cd818aa18852739`；`logs/mod.rs` `55cadc14c25adbabc84d7882979b15e1f08f10716da003513403cc10a194222c`；`tests/runtime_logs.rs` `60f9e29056ebbb916226fbbb158266e0c03e5c4a02c05a2fe779f95a2c19df82`；`error-codes.md` `eb6e3719f87d92fe04a38f3a792a7686c204c6590b1b7050a86b3df1cc2eb2f1`；`architecture.md` `e332fdc8caccc041da083dafff4a3db4065e776cc187f1fda055be45ed7f04da`；`tests/INDEX.md` `0c5289392691bf8983b5385ec746bcb2fcb17a09e348809099f1bc04c3a77360`；`plan-status.md` `332ee9efd7030cd58dbb89b3bc3c54059456a37f67b1fbcec157a6c33220e037`；`plan-long.md` `653862bb5a935c89b4effad89f26d4499c543c02153b9872f55277e2ad9597dd`。本行与 `2026-12-16 03:15:25 UTC` 修订不在范围内 | FAIL | 0/0 | 3 条未接受（第 10 节 P2 与首行 PASS 矛盾，按 FAIL 处理）；`2026-12-16 03:15:25 UTC` 修订关闭，不由评审者接受 | 仓库外 `tmp/midway-rc-plan/opencode-review-rt08.md`。第 10 节裁定 `FAIL`。复跑 `runtime_logs` 4/4（run `93295939-f310-47a7-ac5f-32b2f14b7bf2`）与 `error_catalog` 6/6（run `c8c4d84c-6bf6-408e-a7ce-d5905bc77646`） |
| RT-08 ER-05 r1 | Hermes | `RT-08` 第一次被审树。计划 `b17710efeee2eb94ba3607bd8410fcf1af2084543e259ae5e754f30ba140638f`。`Cargo.toml` `ea51d9084998358809578c1ba22696e61e0eb5b7a048b02a064fa95440fc77e5`；`catalog.rs` `49b0c204fadeb472d12e94e9640a918ccc2e2fb6f2ea677223cec0e626856849`；`error_catalog.rs` `ef0239ac2c045ff9c193ed3951055ee65629252d199b50c1c8f5b61f41384ecd`；`src/lib.rs` `a02cf119b1a7328160b8813819794b0946881708fb2b5c89b6619606cee78ee7`；`contract/mod.rs` `96e7ee35c54f7115d7ec3fb18154dc33f0b2c856982b7caf5b5e77370f40527d`；`fake/mod.rs` `649eaba54869e38178f2918398899f3016718e20029399d24cd818aa18852739`；`logs/mod.rs` `55cadc14c25adbabc84d7882979b15e1f08f10716da003513403cc10a194222c`；`tests/runtime_logs.rs` `60f9e29056ebbb916226fbbb158266e0c03e5c4a02c05a2fe779f95a2c19df82`；`error-codes.md` `eb6e3719f87d92fe04a38f3a792a7686c204c6590b1b7050a86b3df1cc2eb2f1`；`architecture.md` `e332fdc8caccc041da083dafff4a3db4065e776cc187f1fda055be45ed7f04da`；`tests/INDEX.md` `0c5289392691bf8983b5385ec746bcb2fcb17a09e348809099f1bc04c3a77360`；`plan-status.md` `332ee9efd7030cd58dbb89b3bc3c54059456a37f67b1fbcec157a6c33220e037`；`plan-long.md` `653862bb5a935c89b4effad89f26d4499c543c02153b9872f55277e2ad9597dd`。本行与 `2026-12-16 03:15:25 UTC` 修订不在范围内 | PASS | 0/0 | 0 | 仓库外 `tmp/midway-rc-plan/hermes-review-rt08.md`。首行 `VERDICT: PASS`。复跑 `runtime_logs` 4/4（run `21f461fc-daf6-4b12-b875-467ec94ff5b5`）与 `error_catalog` 6/6（run `0b70b8ff-6905-4b9d-91a9-5602bf7d8485`） |
| RT-08 ER-05 r2 | OpenCode | `RT-08` 第二次被审树。计划 `461ba368bf0a11c3ad2b2528b7dc8445aebf00bfb04e2f3ce285875e0498d6c6`。`Cargo.toml` `ea51d9084998358809578c1ba22696e61e0eb5b7a048b02a064fa95440fc77e5`；`catalog.rs` `49b0c204fadeb472d12e94e9640a918ccc2e2fb6f2ea677223cec0e626856849`；`error_catalog.rs` `ef0239ac2c045ff9c193ed3951055ee65629252d199b50c1c8f5b61f41384ecd`；`src/lib.rs` `a02cf119b1a7328160b8813819794b0946881708fb2b5c89b6619606cee78ee7`；`contract/mod.rs` `96e7ee35c54f7115d7ec3fb18154dc33f0b2c856982b7caf5b5e77370f40527d`；`fake/mod.rs` `649eaba54869e38178f2918398899f3016718e20029399d24cd818aa18852739`；`logs/mod.rs` `55cadc14c25adbabc84d7882979b15e1f08f10716da003513403cc10a194222c`；`tests/runtime_logs.rs` `60f9e29056ebbb916226fbbb158266e0c03e5c4a02c05a2fe779f95a2c19df82`；`error-codes.md` `eb6e3719f87d92fe04a38f3a792a7686c204c6590b1b7050a86b3df1cc2eb2f1`；`architecture.md` `e332fdc8caccc041da083dafff4a3db4065e776cc187f1fda055be45ed7f04da`；`tests/INDEX.md` `0c5289392691bf8983b5385ec746bcb2fcb17a09e348809099f1bc04c3a77360`；`plan-status.md` `191404212b4510d691257fe2bae4e8fc149fb2c15c34bb9f1df269699210fed8`；`plan-long.md` `dc2140a711bf22714d33e43cbf8efc0e5c743e0229f38b9cd578ad28cc6db624`。本行与 `0.1.28` bump 不在范围内 | PASS | 0/0 | 0 | 仓库外 `tmp/midway-rc-plan/opencode-review-rt08-r2.md`。首行 `VERDICT: PASS`。复跑 `runtime_logs` 4/4（run `31cbf883-a1fb-4122-9865-7041f113e424`）与 `error_catalog` 6/6（run `1c673b21-0556-4c8c-bebe-3452b7296fcf`） |
| RT-08 ER-05 r2 | Hermes | `RT-08` 第二次被审树。计划 `461ba368bf0a11c3ad2b2528b7dc8445aebf00bfb04e2f3ce285875e0498d6c6`。`Cargo.toml` `ea51d9084998358809578c1ba22696e61e0eb5b7a048b02a064fa95440fc77e5`；`catalog.rs` `49b0c204fadeb472d12e94e9640a918ccc2e2fb6f2ea677223cec0e626856849`；`error_catalog.rs` `ef0239ac2c045ff9c193ed3951055ee65629252d199b50c1c8f5b61f41384ecd`；`src/lib.rs` `a02cf119b1a7328160b8813819794b0946881708fb2b5c89b6619606cee78ee7`；`contract/mod.rs` `96e7ee35c54f7115d7ec3fb18154dc33f0b2c856982b7caf5b5e77370f40527d`；`fake/mod.rs` `649eaba54869e38178f2918398899f3016718e20029399d24cd818aa18852739`；`logs/mod.rs` `55cadc14c25adbabc84d7882979b15e1f08f10716da003513403cc10a194222c`；`tests/runtime_logs.rs` `60f9e29056ebbb916226fbbb158266e0c03e5c4a02c05a2fe779f95a2c19df82`；`error-codes.md` `eb6e3719f87d92fe04a38f3a792a7686c204c6590b1b7050a86b3df1cc2eb2f1`；`architecture.md` `e332fdc8caccc041da083dafff4a3db4065e776cc187f1fda055be45ed7f04da`；`tests/INDEX.md` `0c5289392691bf8983b5385ec746bcb2fcb17a09e348809099f1bc04c3a77360`；`plan-status.md` `191404212b4510d691257fe2bae4e8fc149fb2c15c34bb9f1df269699210fed8`；`plan-long.md` `dc2140a711bf22714d33e43cbf8efc0e5c743e0229f38b9cd578ad28cc6db624`。本行与 `0.1.28` bump 不在范围内 | PASS | 0/0 | 0 | 仓库外 `tmp/midway-rc-plan/hermes-review-rt08-r2.md`。首行 `VERDICT: PASS`。复跑 `runtime_logs` 4/4（run `45947b16-a3ce-4f31-8ce7-eb2112f0a017`）与 `error_catalog` 6/6（run `350ee899-ff04-4a26-b8ea-c67ffbf4d6eb`） |
| RT-09 ER-05 r1 | OpenCode | `RT-09` 第一次被审树。计划 `bd002038affaab04a25394676962f336b2b34c658cef58a5a2e126a04bda5bbc`。`Cargo.toml` `75cfa0be817e5fe3b2c864b0cdff788ee4b9616f01312bbda50cc3d66abdb2e4`；`src/lib.rs` `37b98c89bcdc7557c01ecb34b19cfe33e582435bfb0869c6a5de9c1ffdcf085e`；`contract/mod.rs` `104268d2aee088dfb425e18434760f4cb35aceb85db6a198f406ac863ef71951`；`fake/mod.rs` `72a1d03c5556483d895a8a084b104c55cc930ca1e815b98c4d9b4adad17625b9`；`stats/mod.rs` `a3bb24933e9936d9bef08f473267f52b7a3682568ebb31b5ab5b9fac244d3b25`；`tests/runtime_stats.rs` `473d8361c6fd6dfbc724468bd587a0699d64500bc7d6128a7c675edc7577aaa2`；`architecture.md` `730f9a773198b32f4e05ccf6240ccb15e3d75e2b1c770fdb27a264f6154cd311`；`tests/INDEX.md` `8b9bae0e0b28060923deb0531ff538445f5ac87896018a83ade313dad0a32217`；`plan-status.md` `83b93ef434dcdb8d0089efe2a5e2bfa85cbea5f659a81260554b927642c6c644`；`plan-long.md` `dbe1ff98198d3640afc906e0a357a7504042285360cdbdb019b6fce94dfbb52e`。本行与 `2026-12-16 03:59:12 UTC` 修订不在范围内 | FAIL | 0/0 | 1 条未接受（`plan-status.md:41` C 组完成时间标定）；`2026-12-16 03:59:12 UTC` 修订关闭，不由评审者接受 | 仓库外 `tmp/midway-rc-plan/opencode-review-rt09.md`。首行 `VERDICT: FAIL`。复跑 `runtime_stats` 2/2（run `d1366ea3-b678-4aba-a52a-1904d38a3a17`） |
| RT-09 ER-05 r1 | Hermes | `RT-09` 第一次被审树。计划 `bd002038affaab04a25394676962f336b2b34c658cef58a5a2e126a04bda5bbc`。`Cargo.toml` `75cfa0be817e5fe3b2c864b0cdff788ee4b9616f01312bbda50cc3d66abdb2e4`；`src/lib.rs` `37b98c89bcdc7557c01ecb34b19cfe33e582435bfb0869c6a5de9c1ffdcf085e`；`contract/mod.rs` `104268d2aee088dfb425e18434760f4cb35aceb85db6a198f406ac863ef71951`；`fake/mod.rs` `72a1d03c5556483d895a8a084b104c55cc930ca1e815b98c4d9b4adad17625b9`；`stats/mod.rs` `a3bb24933e9936d9bef08f473267f52b7a3682568ebb31b5ab5b9fac244d3b25`；`tests/runtime_stats.rs` `473d8361c6fd6dfbc724468bd587a0699d64500bc7d6128a7c675edc7577aaa2`；`architecture.md` `730f9a773198b32f4e05ccf6240ccb15e3d75e2b1c770fdb27a264f6154cd311`；`tests/INDEX.md` `8b9bae0e0b28060923deb0531ff538445f5ac87896018a83ade313dad0a32217`；`plan-status.md` `83b93ef434dcdb8d0089efe2a5e2bfa85cbea5f659a81260554b927642c6c644`；`plan-long.md` `dbe1ff98198d3640afc906e0a357a7504042285360cdbdb019b6fce94dfbb52e`。本行与 `2026-12-16 03:59:12 UTC` 修订不在范围内 | PASS | 0/0 | 0 | 仓库外 `tmp/midway-rc-plan/hermes-review-rt09.md`。首行 `VERDICT: PASS`。复跑 `runtime_stats` 2/2（run `db8b8677-432b-4ed7-9fc5-e01097c1b06f`） |
| RT-09 ER-05 r2 | OpenCode | `RT-09` 第二次被审树。计划 `5807ddd2104b8001c469d6de20c45606cd4d9b562de7889d44113d100cfc102e`。`Cargo.toml` `75cfa0be817e5fe3b2c864b0cdff788ee4b9616f01312bbda50cc3d66abdb2e4`；`src/lib.rs` `37b98c89bcdc7557c01ecb34b19cfe33e582435bfb0869c6a5de9c1ffdcf085e`；`contract/mod.rs` `104268d2aee088dfb425e18434760f4cb35aceb85db6a198f406ac863ef71951`；`fake/mod.rs` `72a1d03c5556483d895a8a084b104c55cc930ca1e815b98c4d9b4adad17625b9`；`stats/mod.rs` `a3bb24933e9936d9bef08f473267f52b7a3682568ebb31b5ab5b9fac244d3b25`；`tests/runtime_stats.rs` `473d8361c6fd6dfbc724468bd587a0699d64500bc7d6128a7c675edc7577aaa2`；`architecture.md` `730f9a773198b32f4e05ccf6240ccb15e3d75e2b1c770fdb27a264f6154cd311`；`tests/INDEX.md` `8b9bae0e0b28060923deb0531ff538445f5ac87896018a83ade313dad0a32217`；`plan-status.md` `6899e373df584346f6c48dd1ac4829c1da82fddfffd5f53e9ae4196cae01ac5b`；`plan-long.md` `3fefc0bb8705db4642a33929d37417fd42194b59506d7a67f724d487f7302037`。本行与 `0.1.29` bump 不在范围内 | PASS | 0/0 | 0 | 仓库外 `tmp/midway-rc-plan/opencode-review-rt09-r2.md`。首行 `VERDICT: PASS`。复跑 `runtime_stats` 2/2（run `987f0230-5363-41de-9971-a5ed4074a36d`） |
| RT-09 ER-05 r2 | Hermes | `RT-09` 第二次被审树。计划 `5807ddd2104b8001c469d6de20c45606cd4d9b562de7889d44113d100cfc102e`。`Cargo.toml` `75cfa0be817e5fe3b2c864b0cdff788ee4b9616f01312bbda50cc3d66abdb2e4`；`src/lib.rs` `37b98c89bcdc7557c01ecb34b19cfe33e582435bfb0869c6a5de9c1ffdcf085e`；`contract/mod.rs` `104268d2aee088dfb425e18434760f4cb35aceb85db6a198f406ac863ef71951`；`fake/mod.rs` `72a1d03c5556483d895a8a084b104c55cc930ca1e815b98c4d9b4adad17625b9`；`stats/mod.rs` `a3bb24933e9936d9bef08f473267f52b7a3682568ebb31b5ab5b9fac244d3b25`；`tests/runtime_stats.rs` `473d8361c6fd6dfbc724468bd587a0699d64500bc7d6128a7c675edc7577aaa2`；`architecture.md` `730f9a773198b32f4e05ccf6240ccb15e3d75e2b1c770fdb27a264f6154cd311`；`tests/INDEX.md` `8b9bae0e0b28060923deb0531ff538445f5ac87896018a83ade313dad0a32217`；`plan-status.md` `6899e373df584346f6c48dd1ac4829c1da82fddfffd5f53e9ae4196cae01ac5b`；`plan-long.md` `3fefc0bb8705db4642a33929d37417fd42194b59506d7a67f724d487f7302037`。本行与 `0.1.29` bump 不在范围内 | PASS | 0/0 | 0 | 仓库外 `tmp/midway-rc-plan/hermes-review-rt09-r2.md`。首行 `VERDICT: PASS`。复跑 `runtime_stats` 2/2（run `edfd66cc-d42d-432b-9649-db874679078e`） |
| RT-10 ER-05 | OpenCode | `RT-10` 被审树。计划 `1a4b4539079a28c5a1ecee65beabd471679e85233e861a6c8a26f7894e0d8b12`。`Cargo.toml` `86dde4688927631ec30f13797711d36824d7535ca5d0946220cdf75481edbebd`；`src/lib.rs` `7336ef41058d7573abb4e812ea7e3ca3f8a92dbd26435f692bb99b689a26956d`；`contract/mod.rs` `f1b73ac8db6f48fdd8813b3a02bab5cc0499fac88048aab9b8360ad80bfc0d64`；`fake/mod.rs` `6e7c56d89dc0ffc9336add4e1783acd88b6616331d085a86f2b042a5815f6171`；`health/mod.rs` `7f253f3c4b4c89e715c2a79f2cb678ece51e6baf7971dc5b48d0c879227206c3`；`tests/runtime_health.rs` `17631a2eaeb9cb5fa903b609d9d1c1c23f00542b35a61ec40282a94d47819b48`；`architecture.md` `fadb6ef7a197778248997ad50abe2859c694c60038c13748d775311e63cf4289`；`tests/INDEX.md` `70716e767780cd2ad79f34f7be428a810d2b93a96f59885489a5b0412530dfb4`；`plan-status.md` `d169dcd627408105816cfa7684670ec3a99a0431442a9ea3b7e40081c8203ea7`；`plan-long.md` `64c2218f36fd1c82c58e913ca94108f906297af0e77239a0d501f68966fb6c9d`。本行与 `0.1.30` bump 不在范围内 | PASS | 0/0 | 0 | 仓库外 `tmp/midway-rc-plan/opencode-review-rt10.md`。首行 `VERDICT: PASS`。复跑 `runtime_health` 3/3（run `4c2a7c22-3aee-49fb-a962-edbb18192def`） |
| RT-10 ER-05 | Hermes | `RT-10` 被审树。计划 `1a4b4539079a28c5a1ecee65beabd471679e85233e861a6c8a26f7894e0d8b12`。`Cargo.toml` `86dde4688927631ec30f13797711d36824d7535ca5d0946220cdf75481edbebd`；`src/lib.rs` `7336ef41058d7573abb4e812ea7e3ca3f8a92dbd26435f692bb99b689a26956d`；`contract/mod.rs` `f1b73ac8db6f48fdd8813b3a02bab5cc0499fac88048aab9b8360ad80bfc0d64`；`fake/mod.rs` `6e7c56d89dc0ffc9336add4e1783acd88b6616331d085a86f2b042a5815f6171`；`health/mod.rs` `7f253f3c4b4c89e715c2a79f2cb678ece51e6baf7971dc5b48d0c879227206c3`；`tests/runtime_health.rs` `17631a2eaeb9cb5fa903b609d9d1c1c23f00542b35a61ec40282a94d47819b48`；`architecture.md` `fadb6ef7a197778248997ad50abe2859c694c60038c13748d775311e63cf4289`；`tests/INDEX.md` `70716e767780cd2ad79f34f7be428a810d2b93a96f59885489a5b0412530dfb4`；`plan-status.md` `d169dcd627408105816cfa7684670ec3a99a0431442a9ea3b7e40081c8203ea7`；`plan-long.md` `64c2218f36fd1c82c58e913ca94108f906297af0e77239a0d501f68966fb6c9d`。本行与 `0.1.30` bump 不在范围内 | PASS | 0/0 | 0 | 仓库外 `tmp/midway-rc-plan/hermes-review-rt10.md`。首行 `VERDICT: PASS`。复跑 `runtime_health` 3/3（run `845b8bce-bf0d-453e-ba2f-e48a66a2893a`） |
| RT-11 ER-05 | OpenCode | `RT-11` 被审树。计划 `0530284207d5106d39aae4efe9af0e9ea17dc5e4f762f5c995f83f072d98891d`。`Cargo.toml` `e89f1faeb5341d9da08fe6eeedfae01cb8e28b0c516eb1811ff97beb4d9c598e`；`Cargo.lock` `43c7de38d0bf269b28f765c59ed16d6b5aaaf4c1ef1c6d9932e82c256d9c010c`；`catalog.rs` `9a3a6cd3238dd6303700ed451af4060f3763805dd56aa78d38fb5054c3ce4608`；`error_catalog.rs` `c40c750603c72eaf4bc7bffab3ca374a78d17ed181e82d6078cc6c1c0361b8e8`；`midway-daemon/Cargo.toml` `93570f45a52844ae33c6908e0cddc2dfbb3e815e82e196419724c47d3441c77f`；`tests/runtime_events.rs` `2cc1abc2e8f6404011d41835d2b74a6752c80af2b0f42808259ee124fff0a983`；`events/mod.rs` `e98ff3387c17f24ce9729ae099b60a1fd2cf5e9df6006f112c1c463d08a11bb2`；`fake/mod.rs` `25169104799f5746d0b4ae27e7ddba0b830c1825b80ea704169be9821d518f71`；`src/lib.rs` `56099c90c22d924f98155a4b9685737165e8f677156055b68259005c697edd90`；`error-codes.md` `41c8019a348ac0a6afbe49e0c03616f405d883aaf08072df8134b0c8ee3de189`；`ipc-protocol.md` `4891f4d909c2095fb5199a4f36b870538275c14356bafd7cdd6d45c6a72fc1da`；`architecture.md` `a2f598e3262659e60fa04a103d25386a817c6cb1ee232e2f025119fb5457c046`；`tests/INDEX.md` `fea92ce71dd78b397c97a7603895d2dc41933323483fcb4d29030ee7f7667db0`；`plan-status.md` `6f1d46c100daf1ab63b025b5df39323413dd3425e50fac206ebb42cd1198d918`；`plan-long.md` `d995adcace3bc07734e8f0d5f7e2874c53fb6383fd212b45a7298ec2fb51e627`。本行与 `0.1.31` bump 不在范围内 | PASS | 0/0 | 0 | 仓库外 `tmp/midway-rc-plan/opencode-review-rt11.md`。首行 `VERDICT: PASS`。复跑 `runtime_events` 3/3（run `24b791cc-b462-4655-b3ef-7cfb66369e49`）与 `error_catalog` 6/6（run `e165cece-dd36-4b1a-a60d-2fb5feef7e4f`） |
| RT-11 ER-05 | Hermes | `RT-11` 被审树。计划 `0530284207d5106d39aae4efe9af0e9ea17dc5e4f762f5c995f83f072d98891d`。`Cargo.toml` `e89f1faeb5341d9da08fe6eeedfae01cb8e28b0c516eb1811ff97beb4d9c598e`；`Cargo.lock` `43c7de38d0bf269b28f765c59ed16d6b5aaaf4c1ef1c6d9932e82c256d9c010c`；`catalog.rs` `9a3a6cd3238dd6303700ed451af4060f3763805dd56aa78d38fb5054c3ce4608`；`error_catalog.rs` `c40c750603c72eaf4bc7bffab3ca374a78d17ed181e82d6078cc6c1c0361b8e8`；`midway-daemon/Cargo.toml` `93570f45a52844ae33c6908e0cddc2dfbb3e815e82e196419724c47d3441c77f`；`tests/runtime_events.rs` `2cc1abc2e8f6404011d41835d2b74a6752c80af2b0f42808259ee124fff0a983`；`events/mod.rs` `e98ff3387c17f24ce9729ae099b60a1fd2cf5e9df6006f112c1c463d08a11bb2`；`fake/mod.rs` `25169104799f5746d0b4ae27e7ddba0b830c1825b80ea704169be9821d518f71`；`src/lib.rs` `56099c90c22d924f98155a4b9685737165e8f677156055b68259005c697edd90`；`error-codes.md` `41c8019a348ac0a6afbe49e0c03616f405d883aaf08072df8134b0c8ee3de189`；`ipc-protocol.md` `4891f4d909c2095fb5199a4f36b870538275c14356bafd7cdd6d45c6a72fc1da`；`architecture.md` `a2f598e3262659e60fa04a103d25386a817c6cb1ee232e2f025119fb5457c046`；`tests/INDEX.md` `fea92ce71dd78b397c97a7603895d2dc41933323483fcb4d29030ee7f7667db0`；`plan-status.md` `6f1d46c100daf1ab63b025b5df39323413dd3425e50fac206ebb42cd1198d918`；`plan-long.md` `d995adcace3bc07734e8f0d5f7e2874c53fb6383fd212b45a7298ec2fb51e627`。本行与 `0.1.31` bump 不在范围内 | PASS | 0/0 | 0 | 仓库外 `tmp/midway-rc-plan/hermes-review-rt11.md`。首行 `VERDICT: PASS`。复跑 `runtime_events` 3/3（run `21ef528b-b14b-4678-a717-ddb00061e57c`）与 `error_catalog` 6/6（run `0f7f221e-cadc-47e1-89f8-d6ac54198410`） |
| BD-01 ER-05 r1 | OpenCode | `BD-01` 第一次被审树。计划 `9b1ff73cf88488485065953500355be010bc5b4d07fdbef8227e4c0246944f89`。`Cargo.toml` `30fca0784012c2dbf567e18e40174b8d2291435a68b83b0a448aa315bcdd2e16`；`bounds/budget.rs` `456cb29e075f591b5f32627ca19a273915d5319b65915c11a6c55002445fc93f`；`bounds/mod.rs` `c6382efbe959cfbbef35191610f2455e943bd7bf1b3e738e19479e52bd688a79`；`envelope/mod.rs` `1457bacea48a53cacbe7e6375a385c91d60000afffb024b8ccf90668b429fdc6`；`catalog.rs` `2d8efe6d2cfb72a16c89be65851c21af12d58ffea7af5565ceab388d5abee806`；`src/lib.rs` `c51137af9de56b3a5bf31ae5ce8783a47f15cd2e6a3da3648d053f4702547222`；`tests/bounds_budget.rs` `55f66c264b6c7f1de089f49fe13f45386d979143b78de961cb6231b5ea427592`；`error_catalog.rs` `d03362bcf4f7b7b3a25aed8610e651be74e44c9af5219db331e3a839db880eb2`；`error-codes.md` `5c42332d2c7b7fd5a69f33af8f390f634646eb4b3d6e0c1602099ce9a133e0b3`；`architecture.md` `0e608ff1fc47acb3bc7c1dc3147906a3b937db46e8f32eba1aff57289486ae09`；`tests/INDEX.md` `2f1648cdd426dda83dd30aa5eb61217c7195c8ed4977bb4d3502aa63629bae07`；`plan-status.md` `99f79f2e4505f163ca7e0e1821f6982557b70acba792f400a808b46e40c0f323`；`plan-long.md` `8318cf265b74d45f6b407937343695dda58d712d01cde6d5377555c6219eb7ae`。本行与 r1 修订不在范围内 | FAIL | 0/0 | 2 条未接受（`plan-status.md`/`plan-long.md` 现状计数与指针冲突、30 处 `catalog.rs` 行号需 +1）；`2026-12-16 05:26:30 UTC` 修订关闭，不由评审者接受 | 仓库外 `tmp/midway-rc-plan/opencode-review-bd01.md`。首行 `VERDICT: FAIL`。复跑 `bounds_budget` 6/6（run `c3661a56-3bcd-41fa-a959-2d980ac79c70`）与 `error_catalog` 6/6（run `a4aaac15-8e5e-42f1-9b13-e396ca4238f9`） |
| BD-01 ER-05 r1 | Hermes | `BD-01` 第一次被审树。计划 `9b1ff73cf88488485065953500355be010bc5b4d07fdbef8227e4c0246944f89`。`Cargo.toml` `30fca0784012c2dbf567e18e40174b8d2291435a68b83b0a448aa315bcdd2e16`；`bounds/budget.rs` `456cb29e075f591b5f32627ca19a273915d5319b65915c11a6c55002445fc93f`；`bounds/mod.rs` `c6382efbe959cfbbef35191610f2455e943bd7bf1b3e738e19479e52bd688a79`；`envelope/mod.rs` `1457bacea48a53cacbe7e6375a385c91d60000afffb024b8ccf90668b429fdc6`；`catalog.rs` `2d8efe6d2cfb72a16c89be65851c21af12d58ffea7af5565ceab388d5abee806`；`src/lib.rs` `c51137af9de56b3a5bf31ae5ce8783a47f15cd2e6a3da3648d053f4702547222`；`tests/bounds_budget.rs` `55f66c264b6c7f1de089f49fe13f45386d979143b78de961cb6231b5ea427592`；`error_catalog.rs` `d03362bcf4f7b7b3a25aed8610e651be74e44c9af5219db331e3a839db880eb2`；`error-codes.md` `5c42332d2c7b7fd5a69f33af8f390f634646eb4b3d6e0c1602099ce9a133e0b3`；`architecture.md` `0e608ff1fc47acb3bc7c1dc3147906a3b937db46e8f32eba1aff57289486ae09`；`tests/INDEX.md` `2f1648cdd426dda83dd30aa5eb61217c7195c8ed4977bb4d3502aa63629bae07`；`plan-status.md` `99f79f2e4505f163ca7e0e1821f6982557b70acba792f400a808b46e40c0f323`；`plan-long.md` `8318cf265b74d45f6b407937343695dda58d712d01cde6d5377555c6219eb7ae`。本行与 r1 修订不在范围内 | FAIL | 0/1 | 1 条未接受（P1 `plan-status.md`/`plan-long.md` 指针与现状计数冲突；P2 30 处 `catalog.rs` 行号需 +1）；`2026-12-16 05:26:30 UTC` 修订关闭，不由评审者接受 | 仓库外 `tmp/midway-rc-plan/hermes-review-bd01.md`。首行 `VERDICT: FAIL`。复跑 `bounds_budget` 6/6（run `f7a072f3-ab6e-483c-90aa-1930bceaa99e`）与 `error_catalog` 6/6（run `10ce6f4e-db9e-4889-8ddb-75b3aca0f129`） |
| BD-01 ER-05 r2 | OpenCode | `BD-01` 第二次被审树。计划 `ac2e826f620d78a567de08125f1b68544e03d6cbed1b965b64fdb0f7d5071d6f`。`Cargo.toml` `30fca0784012c2dbf567e18e40174b8d2291435a68b83b0a448aa315bcdd2e16`；`bounds/budget.rs` `456cb29e075f591b5f32627ca19a273915d5319b65915c11a6c55002445fc93f`；`bounds/mod.rs` `c6382efbe959cfbbef35191610f2455e943bd7bf1b3e738e19479e52bd688a79`；`envelope/mod.rs` `1457bacea48a53cacbe7e6375a385c91d60000afffb024b8ccf90668b429fdc6`；`catalog.rs` `2d8efe6d2cfb72a16c89be65851c21af12d58ffea7af5565ceab388d5abee806`；`src/lib.rs` `c51137af9de56b3a5bf31ae5ce8783a47f15cd2e6a3da3648d053f4702547222`；`tests/bounds_budget.rs` `55f66c264b6c7f1de089f49fe13f45386d979143b78de961cb6231b5ea427592`；`error_catalog.rs` `d03362bcf4f7b7b3a25aed8610e651be74e44c9af5219db331e3a839db880eb2`；`error-codes.md` `5c42332d2c7b7fd5a69f33af8f390f634646eb4b3d6e0c1602099ce9a133e0b3`；`architecture.md` `0e608ff1fc47acb3bc7c1dc3147906a3b937db46e8f32eba1aff57289486ae09`；`tests/INDEX.md` `2f1648cdd426dda83dd30aa5eb61217c7195c8ed4977bb4d3502aa63629bae07`；`plan-status.md` `b3459f11b5f10a4b0a3fbbb36a6869f9a3389c61a21629bee90a78646fc23c59`；`plan-long.md` `94b20904bb9ca1141d9fdfcaba8105cb7babd5b078e36dc133f9b261bb1c1397`。本行与 `0.1.32` bump 不在范围内 | PASS | 0/0 | 0 | 仓库外 `tmp/midway-rc-plan/opencode-review-bd01-r2.md`。首行 `VERDICT: PASS`。复跑 `bounds_budget` 6/6（run `1d7d726a-ee51-4244-bfd4-60750d4c3afb`）与 `error_catalog` 6/6（run `d0844c63-eb72-48e0-8daa-3ad8ae22230f`） |
| BD-01 ER-05 r2 | Hermes | `BD-01` 第二次被审树。计划 `ac2e826f620d78a567de08125f1b68544e03d6cbed1b965b64fdb0f7d5071d6f`。`Cargo.toml` `30fca0784012c2dbf567e18e40174b8d2291435a68b83b0a448aa315bcdd2e16`；`bounds/budget.rs` `456cb29e075f591b5f32627ca19a273915d5319b65915c11a6c55002445fc93f`；`bounds/mod.rs` `c6382efbe959cfbbef35191610f2455e943bd7bf1b3e738e19479e52bd688a79`；`envelope/mod.rs` `1457bacea48a53cacbe7e6375a385c91d60000afffb024b8ccf90668b429fdc6`；`catalog.rs` `2d8efe6d2cfb72a16c89be65851c21af12d58ffea7af5565ceab388d5abee806`；`src/lib.rs` `c51137af9de56b3a5bf31ae5ce8783a47f15cd2e6a3da3648d053f4702547222`；`tests/bounds_budget.rs` `55f66c264b6c7f1de089f49fe13f45386d979143b78de961cb6231b5ea427592`；`error_catalog.rs` `d03362bcf4f7b7b3a25aed8610e651be74e44c9af5219db331e3a839db880eb2`；`error-codes.md` `5c42332d2c7b7fd5a69f33af8f390f634646eb4b3d6e0c1602099ce9a133e0b3`；`architecture.md` `0e608ff1fc47acb3bc7c1dc3147906a3b937db46e8f32eba1aff57289486ae09`；`tests/INDEX.md` `2f1648cdd426dda83dd30aa5eb61217c7195c8ed4977bb4d3502aa63629bae07`；`plan-status.md` `b3459f11b5f10a4b0a3fbbb36a6869f9a3389c61a21629bee90a78646fc23c59`；`plan-long.md` `94b20904bb9ca1141d9fdfcaba8105cb7babd5b078e36dc133f9b261bb1c1397`。本行与 `0.1.32` bump 不在范围内 | PASS | 0/0 | 0 | 仓库外 `tmp/midway-rc-plan/hermes-review-bd01-r2.md`。首行 `VERDICT: PASS`。复跑 `bounds_budget` 6/6（run `e1de6004-5953-4a19-b706-bc16ecb4c50b`）与 `error_catalog` 6/6（run `7c6cbc03-7379-48ca-938d-de950436d478`） |
| BD-02 ER-05 | OpenCode | `BD-02` 被审树。计划 `ba0e8131bcdc76e28cf865698b6ecd2602f9d57ca6517f36a80876e9e7e3713e`。`Cargo.toml` `fd084ee2f7e38a97c2fa0cf3d74d9b5b8d8428464a06ade80b74399a8f2b261d`；`bounds/path.rs` `7c6e07dd1e3acb381cbe14b3ab4ea2ff6496f3f3849cede44f9872208563e876`；`bounds/mod.rs` `d095c9931f81e2bbcb7c343ecdd408ee5278373ce08f62f73b95f81a9d9085e0`；`catalog.rs` `5055d8c0580d6801b0ebabaaed298da78c68242e577de2ebcfb4f20b6704ed64`；`tests/bounds_path.rs` `b6f391a01d9ef54737e8f291e104cd66dab1bccaf6d98e80f3c14abbdf36bc96`；`error_catalog.rs` `53276b2f5064daa9d4340f5e7211bf71bef28040403c4830daed4a572468a6aa`；`error-codes.md` `34185b5c8162a2c5b63e403b12e13636c675d7b7440b56908c3344ab2220c2ec`；`architecture.md` `4f5b45be2da64a867f229243f2abf16ef2d40fd5f166de63f11c16f75aee0558`；`tests/INDEX.md` `c1971cadedcda7072ab2ef7cdad17a973bba412a1ec1ceac57514a70868307ac`；`plan-status.md` `f6566709e10f9ebdd498940a1eb42ae9836f555d9f1bc752613ab3eea775940e`；`plan-long.md` `45a91c86aa6320538c7554d20d6ec8c586ca0757c469db4e4c091266547fec78`。本行与 `0.1.33` bump 不在范围内 | PASS | 0/0 | 0 | 仓库外 `tmp/midway-rc-plan/opencode-review-bd02.md`。首行 `VERDICT: PASS`。复跑 `bounds_path` 4/4（run `c6e145dc-7c51-49ff-97d6-59feb88a43b4`）与 `error_catalog` 6/6（run `fc43a3bd-e3a7-4d13-bfdc-855fd9f4619a`） |
| BD-02 ER-05 | Hermes | `BD-02` 被审树。计划 `ba0e8131bcdc76e28cf865698b6ecd2602f9d57ca6517f36a80876e9e7e3713e`。`Cargo.toml` `fd084ee2f7e38a97c2fa0cf3d74d9b5b8d8428464a06ade80b74399a8f2b261d`；`bounds/path.rs` `7c6e07dd1e3acb381cbe14b3ab4ea2ff6496f3f3849cede44f9872208563e876`；`bounds/mod.rs` `d095c9931f81e2bbcb7c343ecdd408ee5278373ce08f62f73b95f81a9d9085e0`；`catalog.rs` `5055d8c0580d6801b0ebabaaed298da78c68242e577de2ebcfb4f20b6704ed64`；`tests/bounds_path.rs` `b6f391a01d9ef54737e8f291e104cd66dab1bccaf6d98e80f3c14abbdf36bc96`；`error_catalog.rs` `53276b2f5064daa9d4340f5e7211bf71bef28040403c4830daed4a572468a6aa`；`error-codes.md` `34185b5c8162a2c5b63e403b12e13636c675d7b7440b56908c3344ab2220c2ec`；`architecture.md` `4f5b45be2da64a867f229243f2abf16ef2d40fd5f166de63f11c16f75aee0558`；`tests/INDEX.md` `c1971cadedcda7072ab2ef7cdad17a973bba412a1ec1ceac57514a70868307ac`；`plan-status.md` `f6566709e10f9ebdd498940a1eb42ae9836f555d9f1bc752613ab3eea775940e`；`plan-long.md` `45a91c86aa6320538c7554d20d6ec8c586ca0757c469db4e4c091266547fec78`。本行与 `0.1.33` bump 不在范围内 | PASS | 0/0 | 0 | 仓库外 `tmp/midway-rc-plan/hermes-review-bd02.md`。首行 `VERDICT: PASS`。复跑 `bounds_path` 4/4（run `ae69f7be-12b0-41cc-bcaf-ddf74d4b86ee`）与 `error_catalog` 6/6（run `f0fc00b0-0ae5-41b9-bc19-d1d3dcc027e1`） |
| BD-03 ER-05 | OpenCode | `BD-03` 被审树。计划 `40a1857ebe7a43d0c484d408f2144e30e6ac8fea690bf60d110ff5cd0206b065`。`Cargo.toml` `8e8d4b427d9f62d85f12ebb58ab14caa73b94d1cf8840d6b918534c717c3a48c`；`bounds/document.rs` `7785b0804219bce16a4465fd546f75436e728b16223436a668046025a42e41d9`；`bounds/mod.rs` `1472b022c9cb2f441e35e21d2b8ada687babf3a4af5eba872820f804fd8bfbff`；`catalog.rs` `dc7d8420976a756b8110376cc8c65599070d2079e221e3d2451b381e060f0ddc`；`tests/bounds_document.rs` `41de710403ef58c092d98ced088c093ffdc26ebb518cc21337141012e4dfe1d7`；`error_catalog.rs` `6dd62d65d21149ee143f9ed555460b9c1485de482acb383c280ecc94939e126a`；`error-codes.md` `597db7f493ff3f889a76661f2f1b21441cf4e219b898fba81d8b7f3e21589e26`；`architecture.md` `b1f6ea65d8d9020776c14870727c89320d35ce224cecb076717f49fc86a22c80`；`tests/INDEX.md` `ee8ccdc83e221610864821b6b7527fca33fab7f0540c8707b560e1bcccdfc89f`；`plan-status.md` `7e3034eb65b335bc2fccd10dd4d2af853b2e780900629fa674482f87f8c661fc`；`plan-long.md` `5e32907ba2733eb55f3500a99edce1108832577673a70d975a88e1375c3fd727`。本行与 `0.1.34` bump 不在范围内 | PASS | 0/0 | 0 | 仓库外 `tmp/midway-rc-plan/opencode-review-bd03.md`。首行 `VERDICT: PASS`。复跑 `bounds_document` 8/8（run `ead4f3ea-32c7-4b1f-b29c-7b6d13c62353`）与 `error_catalog` 6/6（run `7072d4dd-566a-45f9-9be4-e7d9d4dc366f`） |
| BD-03 ER-05 | Hermes | `BD-03` 被审树。计划 `40a1857ebe7a43d0c484d408f2144e30e6ac8fea690bf60d110ff5cd0206b065`。`Cargo.toml` `8e8d4b427d9f62d85f12ebb58ab14caa73b94d1cf8840d6b918534c717c3a48c`；`bounds/document.rs` `7785b0804219bce16a4465fd546f75436e728b16223436a668046025a42e41d9`；`bounds/mod.rs` `1472b022c9cb2f441e35e21d2b8ada687babf3a4af5eba872820f804fd8bfbff`；`catalog.rs` `dc7d8420976a756b8110376cc8c65599070d2079e221e3d2451b381e060f0ddc`；`tests/bounds_document.rs` `41de710403ef58c092d98ced088c093ffdc26ebb518cc21337141012e4dfe1d7`；`error_catalog.rs` `6dd62d65d21149ee143f9ed555460b9c1485de482acb383c280ecc94939e126a`；`error-codes.md` `597db7f493ff3f889a76661f2f1b21441cf4e219b898fba81d8b7f3e21589e26`；`architecture.md` `b1f6ea65d8d9020776c14870727c89320d35ce224cecb076717f49fc86a22c80`；`tests/INDEX.md` `ee8ccdc83e221610864821b6b7527fca33fab7f0540c8707b560e1bcccdfc89f`；`plan-status.md` `7e3034eb65b335bc2fccd10dd4d2af853b2e780900629fa674482f87f8c661fc`；`plan-long.md` `5e32907ba2733eb55f3500a99edce1108832577673a70d975a88e1375c3fd727`。本行与 `0.1.34` bump 不在范围内 | PASS | 0/0 | 0 | 仓库外 `tmp/midway-rc-plan/hermes-review-bd03.md`。首行 `VERDICT: PASS`。复跑 `bounds_document` 8/8（run `d9e6c260-12a6-416f-ba7e-43af733e07c3`）与 `error_catalog` 6/6（run `3bba79f7-a492-4ed4-bcc9-a5bb32a20370`） |
| LG-01 ER-05 | OpenCode | `LG-01` 被审树。计划 `aab50c09258ccd84a4e22e406401200ab8b2208cf7a571446dcb84f120272d06`。`Cargo.toml` `99da7e4c0e4cfc599a0990b34c6a6ac5c981e80a7989b2b636cb3079446f9e1b`；`ledger/mod.rs` `47af5f77bd4722c6cb0aff269323c909fa2a1953fa6bd82268115a342783022a`；`lib.rs` `1dcb930fe26a481453bfcc5d9c8bcfdaf423a9dc8fd036b28eafeda4670f7571`；`envelope/mod.rs` `6e207fbab7a6fa37ba26d550d4213880fa866b3740c09237f3979dabde2d9567`；`catalog.rs` `64cc4c06ed8cd501da3cd57cc36763dc27b94aadc20c592c025b1a276d575eac`；`tests/ledger_store.rs` `69cb1930b31a635262671db7be33eae67265293ee79e0f284c5d08c523878659`；`error_catalog.rs` `51efe7486525802d9a9bf14bb7e6d9f840e22abb08efd92780c8966155c587d6`；`error-codes.md` `a3463be561a42ca5ebaf4616bc3615c1cb8dd474928a97df0db4be1e53f6363e`；`architecture.md` `1aac654055ce3f9c4ebea1b4b6579777c464257e05df5ba7e11da5569ee388a6`；`tests/INDEX.md` `317eada45d729217285a5f9c934a9edb520f0a522a06c923205516d164dfae23`；`plan-status.md` `c2a7102cd5f8c9842daefd6c522358c730fe026ad4a8f554521cd08b04e603c8`；`plan-long.md` `1cdb5805d2cd4cd7ee975a4b56c31602a96d0dac254e601c240e7f58e4126d7c`。本行与 `0.1.35` bump 不在范围内 | PASS | 0/0 | 0 | 仓库外 `tmp/midway-rc-plan/opencode-review-lg01.md`。首行 `VERDICT: PASS`。复跑 `ledger_store` 4/4（run `a22e6ea9-64b5-4de6-91c7-aafff98b167e`）与 `error_catalog` 6/6（run `2707d895-270f-4c8e-b794-436a44ac4e9f`） |
| LG-01 ER-05 | Hermes | `LG-01` 被审树。计划 `aab50c09258ccd84a4e22e406401200ab8b2208cf7a571446dcb84f120272d06`。`Cargo.toml` `99da7e4c0e4cfc599a0990b34c6a6ac5c981e80a7989b2b636cb3079446f9e1b`；`ledger/mod.rs` `47af5f77bd4722c6cb0aff269323c909fa2a1953fa6bd82268115a342783022a`；`lib.rs` `1dcb930fe26a481453bfcc5d9c8bcfdaf423a9dc8fd036b28eafeda4670f7571`；`envelope/mod.rs` `6e207fbab7a6fa37ba26d550d4213880fa866b3740c09237f3979dabde2d9567`；`catalog.rs` `64cc4c06ed8cd501da3cd57cc36763dc27b94aadc20c592c025b1a276d575eac`；`tests/ledger_store.rs` `69cb1930b31a635262671db7be33eae67265293ee79e0f284c5d08c523878659`；`error_catalog.rs` `51efe7486525802d9a9bf14bb7e6d9f840e22abb08efd92780c8966155c587d6`；`error-codes.md` `a3463be561a42ca5ebaf4616bc3615c1cb8dd474928a97df0db4be1e53f6363e`；`architecture.md` `1aac654055ce3f9c4ebea1b4b6579777c464257e05df5ba7e11da5569ee388a6`；`tests/INDEX.md` `317eada45d729217285a5f9c934a9edb520f0a522a06c923205516d164dfae23`；`plan-status.md` `c2a7102cd5f8c9842daefd6c522358c730fe026ad4a8f554521cd08b04e603c8`；`plan-long.md` `1cdb5805d2cd4cd7ee975a4b56c31602a96d0dac254e601c240e7f58e4126d7c`。本行与 `0.1.35` bump 不在范围内 | PASS | 0/0 | 0 | 仓库外 `tmp/midway-rc-plan/hermes-review-lg01.md`。首行 `VERDICT: PASS`。复跑 `ledger_store` 4/4（run `4baacfc8-145b-4d1b-8bfb-686af1962699`）与 `error_catalog` 6/6（run `8c053750-bdcb-419e-b37f-fdf85aaa13df`） |
| LG-02 ER-05 r1 | OpenCode | `LG-02` 第一次被审树。计划 `81fc0a3a22437268fd02cf4cb1627c3726800323928e0b9aa809cfb9c662e4a1`。`Cargo.toml` `eed50ad714af094da6c17e1664458c8ffef88b910c1e4a59e4acd88e1a33ab21`；`ledger/reconcile.rs` `71559ef62257c6e2cb7e3a1be7d97a432853d38a0eb4c7375fb6188951c3ead1`；`ledger/mod.rs` `a2b6a930f9fe52e9fdf1ac30a556a7bc951514b274c57fe29ff8117f6e3c8519`；`catalog.rs` `d28bb3a272ce5c8e6d7d342e382c2d1ff2b26c796f807ab489ca88d737faac0d`；`tests/ledger_reconcile.rs` `9ed2794764087825c2fb57fc4884670acda363a284e70e39104e7f9f1bc7b255`；`error_catalog.rs` `6f5fb1d83c7217322aa9cd25fb85db512ee2e5d735f9126d94b69823862f9654`；`error-codes.md` `647a812fa847036be5e0a5a5fd260647fd46b9c07f629496b1e91f2971a56467`；`architecture.md` `89dcd448f47fc7bbf7f029534ab0fd4cf1fafd40e9338b546cb4496ca7b14e12`；`tests/INDEX.md` `0d4fe7019be35eba916923ac07af4c34ffd937edac0837a6a71c133adb42a56d`；`plan-status.md` `39c8580c6f74c6b8c92b1c2e156873d77d8c510b2ef1b499e76f2ec7ac5c5fe9`；`plan-long.md` `29b0f6f1f6903bb215ac458a08d6dbbfefdb25dc2b2c0031114c720e9b216eb8`。本行与 `2026-12-16 06:54:00 UTC` 修订不在范围内 | FAIL | 0/0 | 1 条未接受（`plan-status.md:5` 新增行含历史句禁用连接词）；`2026-12-16 06:54:00 UTC` 修订关闭，不由评审者接受 | 仓库外 `tmp/midway-rc-plan/opencode-review-lg02.md`。首行 `VERDICT: FAIL`。复跑见该报告 |
| LG-02 ER-05 r1 | Hermes | `LG-02` 第一次被审树。计划 `81fc0a3a22437268fd02cf4cb1627c3726800323928e0b9aa809cfb9c662e4a1`。`Cargo.toml` `eed50ad714af094da6c17e1664458c8ffef88b910c1e4a59e4acd88e1a33ab21`；`ledger/reconcile.rs` `71559ef62257c6e2cb7e3a1be7d97a432853d38a0eb4c7375fb6188951c3ead1`；`ledger/mod.rs` `a2b6a930f9fe52e9fdf1ac30a556a7bc951514b274c57fe29ff8117f6e3c8519`；`catalog.rs` `d28bb3a272ce5c8e6d7d342e382c2d1ff2b26c796f807ab489ca88d737faac0d`；`tests/ledger_reconcile.rs` `9ed2794764087825c2fb57fc4884670acda363a284e70e39104e7f9f1bc7b255`；`error_catalog.rs` `6f5fb1d83c7217322aa9cd25fb85db512ee2e5d735f9126d94b69823862f9654`；`error-codes.md` `647a812fa847036be5e0a5a5fd260647fd46b9c07f629496b1e91f2971a56467`；`architecture.md` `89dcd448f47fc7bbf7f029534ab0fd4cf1fafd40e9338b546cb4496ca7b14e12`；`tests/INDEX.md` `0d4fe7019be35eba916923ac07af4c34ffd937edac0837a6a71c133adb42a56d`；`plan-status.md` `39c8580c6f74c6b8c92b1c2e156873d77d8c510b2ef1b499e76f2ec7ac5c5fe9`；`plan-long.md` `29b0f6f1f6903bb215ac458a08d6dbbfefdb25dc2b2c0031114c720e9b216eb8`。本行与 `2026-12-16 06:54:00 UTC` 修订不在范围内 | FAIL | 0/0 | 2 条未接受（P2-01 `BD-01..BD-03` `docs/error-codes.md:67->68`；P2-02 `plan-status.md:5` 禁用连接词）；`2026-12-16 06:54:00 UTC` 修订关闭，不由评审者接受 | 仓库外 `tmp/midway-rc-plan/hermes-review-lg02.md`。首行 `VERDICT: FAIL`。复跑 `ledger_reconcile` 5/5（run `0dbae4d7-9ab2-4ed1-96ef-d805e39b03a9`）与 `error_catalog` 6/6（run `b154abf5-9ead-47d0-becc-7d4fed850bdb`） |
| LG-02 ER-05 r2 | OpenCode | `LG-02` 第二次被审树。计划 `fb31ee1cdb679c8da8c89858d6705e022bc8a65de27369b1d6b9c4b596c1bff9`。`Cargo.toml` `eed50ad714af094da6c17e1664458c8ffef88b910c1e4a59e4acd88e1a33ab21`；`ledger/reconcile.rs` `71559ef62257c6e2cb7e3a1be7d97a432853d38a0eb4c7375fb6188951c3ead1`；`ledger/mod.rs` `a2b6a930f9fe52e9fdf1ac30a556a7bc951514b274c57fe29ff8117f6e3c8519`；`catalog.rs` `d28bb3a272ce5c8e6d7d342e382c2d1ff2b26c796f807ab489ca88d737faac0d`；`tests/ledger_reconcile.rs` `9ed2794764087825c2fb57fc4884670acda363a284e70e39104e7f9f1bc7b255`；`error_catalog.rs` `6f5fb1d83c7217322aa9cd25fb85db512ee2e5d735f9126d94b69823862f9654`；`error-codes.md` `647a812fa847036be5e0a5a5fd260647fd46b9c07f629496b1e91f2971a56467`；`architecture.md` `89dcd448f47fc7bbf7f029534ab0fd4cf1fafd40e9338b546cb4496ca7b14e12`；`tests/INDEX.md` `0d4fe7019be35eba916923ac07af4c34ffd937edac0837a6a71c133adb42a56d`；`plan-status.md` `c6f7bff202de6095935ad752ed8c74fc0faad46e70e950ef340eea4cc396d20c`；`plan-long.md` `77c005af5e5775c182472ba361d957dd16baf68973991b5cee5a7756c5ae1b08`。本行与 `0.1.36` bump 不在范围内 | PASS | 0/0 | 0 | 仓库外 `tmp/midway-rc-plan/opencode-review-lg02-r2.md`。首行 `VERDICT: PASS`。复跑 `ledger_reconcile` 5/5（run `a999359f-5b28-44f8-9e1e-de78e7311cf6`）与 `error_catalog` 6/6（run `c1397264-fdc1-4eae-8b58-705461a20f97`） |
| LG-02 ER-05 r2 | Hermes | `LG-02` 第二次被审树。计划 `fb31ee1cdb679c8da8c89858d6705e022bc8a65de27369b1d6b9c4b596c1bff9`。`Cargo.toml` `eed50ad714af094da6c17e1664458c8ffef88b910c1e4a59e4acd88e1a33ab21`；`ledger/reconcile.rs` `71559ef62257c6e2cb7e3a1be7d97a432853d38a0eb4c7375fb6188951c3ead1`；`ledger/mod.rs` `a2b6a930f9fe52e9fdf1ac30a556a7bc951514b274c57fe29ff8117f6e3c8519`；`catalog.rs` `d28bb3a272ce5c8e6d7d342e382c2d1ff2b26c796f807ab489ca88d737faac0d`；`tests/ledger_reconcile.rs` `9ed2794764087825c2fb57fc4884670acda363a284e70e39104e7f9f1bc7b255`；`error_catalog.rs` `6f5fb1d83c7217322aa9cd25fb85db512ee2e5d735f9126d94b69823862f9654`；`error-codes.md` `647a812fa847036be5e0a5a5fd260647fd46b9c07f629496b1e91f2971a56467`；`architecture.md` `89dcd448f47fc7bbf7f029534ab0fd4cf1fafd40e9338b546cb4496ca7b14e12`；`tests/INDEX.md` `0d4fe7019be35eba916923ac07af4c34ffd937edac0837a6a71c133adb42a56d`；`plan-status.md` `c6f7bff202de6095935ad752ed8c74fc0faad46e70e950ef340eea4cc396d20c`；`plan-long.md` `77c005af5e5775c182472ba361d957dd16baf68973991b5cee5a7756c5ae1b08`。本行与 `0.1.36` bump 不在范围内 | PASS | 0/0 | 0 | 仓库外 `tmp/midway-rc-plan/hermes-review-lg02-r2.md`。首行 `VERDICT: PASS`。复跑 `ledger_reconcile` 5/5（run `81f44efe-f45d-4636-a90a-9801a585a6c7`）与 `error_catalog` 6/6（run `c6b0a47b-34cd-42f1-9e9d-df51896d624d`） |
| GS-01 ER-05 r1 | OpenCode | `GS-01` 第一次被审树。计划 `941321d1170e91f540ba9015fb79ba83cdf54c543e779a9db413c74ca9578fb1`。`ui-01-spike.md` `6600a0805da062acc31574bda056b65fe8dae559d43d4e57e6062e8ff8ae8922`；`plan-status.md` `bfc85beeb52601bb6cf02468a7d349754d81c2ce6feabfb2081ebf01d284ee6f`；`Cargo.toml` `c43d5a44329c9a706a06a50442ad35683c5c019556e15389701e7bf0adec2a87`。本行与 `2026-12-16 07:45:00 UTC` 修订不在范围内 | FAIL | 0/0 | 1 条未接受（P2-01：`GS-01` `Current evidence` 首行仍保留 `无对照文档`）；`2026-12-16 07:45:00 UTC` 修订关闭，不由评审者接受 | 仓库外 `tmp/midway-rc-plan/opencode-review-gs01.md`。首行 `VERDICT: FAIL`。两项 Python 脚本均为 `OK` |
| GS-01 ER-05 r1 | Hermes | `GS-01` 第一次被审树。计划 `941321d1170e91f540ba9015fb79ba83cdf54c543e779a9db413c74ca9578fb1`。`ui-01-spike.md` `6600a0805da062acc31574bda056b65fe8dae559d43d4e57e6062e8ff8ae8922`；`plan-status.md` `bfc85beeb52601bb6cf02468a7d349754d81c2ce6feabfb2081ebf01d284ee6f`；`Cargo.toml` `c43d5a44329c9a706a06a50442ad35683c5c019556e15389701e7bf0adec2a87`。本行与 `2026-12-16 07:45:00 UTC` 修订不在范围内 | PASS | 0/0 | 0 | 仓库外 `tmp/midway-rc-plan/hermes-review-gs01.md`。首行 `VERDICT: PASS`。两项 Python 脚本均为 `OK` |
| GS-01 ER-05 r2 | OpenCode | `GS-01` 第二次被审树。计划 `7ed8a3f2eb566e53489713e05d4dd06e630e4dbdb977f2832f235e7b2b80e788`。`ui-01-spike.md` `6600a0805da062acc31574bda056b65fe8dae559d43d4e57e6062e8ff8ae8922`；`plan-status.md` `108b3e2d7b6456acd51aa43e0ef3bf11f643bd3e0a10f47d001d757a556d39bf`；`Cargo.toml` `c43d5a44329c9a706a06a50442ad35683c5c019556e15389701e7bf0adec2a87`。本行不在范围内 | PASS | 0/0 | 0 | 仓库外 `tmp/midway-rc-plan/opencode-review-gs01-r2.md`。首行 `VERDICT: PASS`。两项 Python 脚本均为 `OK` |
| GS-01 ER-05 r2 | Hermes | `GS-01` 第二次被审树。计划 `7ed8a3f2eb566e53489713e05d4dd06e630e4dbdb977f2832f235e7b2b80e788`。`ui-01-spike.md` `6600a0805da062acc31574bda056b65fe8dae559d43d4e57e6062e8ff8ae8922`；`plan-status.md` `108b3e2d7b6456acd51aa43e0ef3bf11f643bd3e0a10f47d001d757a556d39bf`；`Cargo.toml` `c43d5a44329c9a706a06a50442ad35683c5c019556e15389701e7bf0adec2a87`。本行不在范围内 | PASS | 0/0 | 0 | 仓库外 `tmp/midway-rc-plan/hermes-review-gs01-r2.md`。首行 `VERDICT: PASS`。两项 Python 脚本均为 `OK` |
| HO-01 ER-05 r1 | OpenCode | `HO-01` 第一次被审树。计划 `bad87f081cdd351778df1efa4a299360b04e6fbed4fa672350e3ac0e1f793d38`。`Cargo.toml` `c43d5a44329c9a706a06a50442ad35683c5c019556e15389701e7bf0adec2a87`；`plan-status.md` `4259323c0d5173cf85cb218aa0fbc3b677b9440ff3ff85954d9804c5531fe17d`；`plan-long.md` `7518dd862fd75f6f82ce138293fac501c97a0c09be5013c00fb599e4fe1fd3ea`。本行与 `2026-12-16 08:30:31 UTC` 修订不在范围内 | FAIL | 0/0 | 1 条未接受（P2-01：`plan-long.md:147` 仍保留 `二者能力状态仍是已排期`）；`2026-12-16 08:30:31 UTC` 修订关闭，不由评审者接受 | 仓库外 `tmp/midway-rc-plan/opencode-review-ho01.md`。首行 `VERDICT: FAIL`。`HO-01` 脚本 `OK`、`fmt`/`clippy` exit 0 |
| HO-01 ER-05 r1 | Hermes | `HO-01` 第一次被审树。计划 `bad87f081cdd351778df1efa4a299360b04e6fbed4fa672350e3ac0e1f793d38`。`Cargo.toml` `c43d5a44329c9a706a06a50442ad35683c5c019556e15389701e7bf0adec2a87`；`plan-status.md` `4259323c0d5173cf85cb218aa0fbc3b677b9440ff3ff85954d9804c5531fe17d`；`plan-long.md` `7518dd862fd75f6f82ce138293fac501c97a0c09be5013c00fb599e4fe1fd3ea`。本行与 `2026-12-16 08:30:31 UTC` 修订不在范围内 | FAIL | 0/0 | 1 条未接受（P2-01：`plan-long.md:147` 仍保留 `二者能力状态仍是已排期`）；`2026-12-16 08:30:31 UTC` 修订关闭，不由评审者接受 | 仓库外 `tmp/midway-rc-plan/hermes-review-ho01.md`。首行 `VERDICT: FAIL`。`HO-01` 脚本 `OK`、`fmt`/`clippy` exit 0 |
| HO-01 ER-05 r2 | OpenCode | `HO-01` 第二次被审树。计划 `a125c07efb48004eb75681ae1f7db2f504dee5e367188853d9974c62cd03b325`。`Cargo.toml` `c43d5a44329c9a706a06a50442ad35683c5c019556e15389701e7bf0adec2a87`；`plan-status.md` `1858aff63013ebee62cb218a5991e3dedce01977f67a390dd74472fef336fe81`；`plan-long.md` `004e498deb1b33a4aa655fedf3edc334fae258cfdd7b6e9154c7c3d87890cbb0`。本行与 `2026-12-16 08:55:01 UTC` `ER-10` / `P2-01..P2-05` 修订不在范围内 | FAIL | 0/1 | 5 条未接受（P1-01 缺失同步适配器 trait；P2-01..P2-05：`GS-01` 时间顺序、严格行列校验、`RT-11/BD-01..03` nextest 命令口径、`LG-01` 重叠、`RT-12` 表后摘要）；`2026-12-16 08:55:01 UTC` 开 `FIX-01` 并修订关闭 | 仓库外 `tmp/midway-rc-plan/opencode-review-ho01-r2.md`。首行 `VERDICT: FAIL`。`HO-01` 脚本 `OK`、`fmt`/`clippy` exit 0 |
| HO-01 ER-05 r2 | Hermes | `HO-01` 第二次被审树。计划 `a125c07efb48004eb75681ae1f7db2f504dee5e367188853d9974c62cd03b325`。`Cargo.toml` `c43d5a44329c9a706a06a50442ad35683c5c019556e15389701e7bf0adec2a87`；`plan-status.md` `1858aff63013ebee62cb218a5991e3dedce01977f67a390dd74472fef336fe81`；`plan-long.md` `004e498deb1b33a4aa655fedf3edc334fae258cfdd7b6e9154c7c3d87890cbb0`。本行与 `2026-12-16 08:55:01 UTC` 修订不在范围内 | PASS | 0/0 | 0 | 仓库外 `tmp/midway-rc-plan/hermes-review-ho01-r2.md`。首行 `VERDICT: PASS`。`HO-01` 脚本 `OK`、`fmt`/`clippy` exit 0 |
| FIX-01 ER-05 r1 | OpenCode | `FIX-01` 第一次被审树。计划 `565c748793e044c283c4aa11d484eb20986f3d95b505abd816dbb6208f211547`。`Cargo.toml` `c43d5a44329c9a706a06a50442ad35683c5c019556e15389701e7bf0adec2a87`；`adapter/mod.rs` `c6f16d3e70c0c219b4e10ef8ef7ada4a81db6453525e99eb2db9a7ecba56b751`；`fake/mod.rs` `eb90ca42285ef2482641b6ece7b3c6436ea2a5cb02826eb9d19742c352d00a96`；`lib.rs` `f361172ae1a522521007d3915f5d391bf2b803ad65a1931438fd5b145aef2ce6`；`runtime_adapter.rs` `51c957c825dff6717a1956c5159b20ba241cac0544e7ce939a8e56608b2e3fd6`；`architecture.md` `c0cc88aa022503f0ae0f0d912d3f32b58ced8c30f1cfefc3afb62f87da01188d`；`tests/INDEX.md` `f61ad7aef4209f0b76949bdec684d8e101c712a0a7db16ac2795ce5e53bea79e`；`plan-status.md` `120b5d817f71617d802979274ddd49a4393ec0ed63dbd29266343a63247601c1`；`plan-long.md` `cc5c4275b425f94e0cdf8ba32c0c3c6cbe641d20b77f23cb96d2635516e76429`。本行与 `2026-12-16 09:21:00 UTC` 拆分修订不在范围内 | FAIL | 0/1 | 0 | 仓库外 `tmp/midway-rc-plan/opencode-review-fix01.md`。首行 `VERDICT: FAIL`。P1-01：外部后端缺少 `ContainerId` 与 `LogCursor` 公开构造/读写原语。复跑 `runtime_adapter` 3/3（run `bee89dc6-5d74-4095-8ec2-5be979455c5b`） |
| FIX-01 ER-05 r1 | Hermes | `FIX-01` 第一次被审树。计划 `565c748793e044c283c4aa11d484eb20986f3d95b505abd816dbb6208f211547`。`Cargo.toml` `c43d5a44329c9a706a06a50442ad35683c5c019556e15389701e7bf0adec2a87`；`adapter/mod.rs` `c6f16d3e70c0c219b4e10ef8ef7ada4a81db6453525e99eb2db9a7ecba56b751`；`fake/mod.rs` `eb90ca42285ef2482641b6ece7b3c6436ea2a5cb02826eb9d19742c352d00a96`；`lib.rs` `f361172ae1a522521007d3915f5d391bf2b803ad65a1931438fd5b145aef2ce6`；`runtime_adapter.rs` `51c957c825dff6717a1956c5159b20ba241cac0544e7ce939a8e56608b2e3fd6`；`architecture.md` `c0cc88aa022503f0ae0f0d912d3f32b58ced8c30f1cfefc3afb62f87da01188d`；`tests/INDEX.md` `f61ad7aef4209f0b76949bdec684d8e101c712a0a7db16ac2795ce5e53bea79e`；`plan-status.md` `120b5d817f71617d802979274ddd49a4393ec0ed63dbd29266343a63247601c1`；`plan-long.md` `cc5c4275b425f94e0cdf8ba32c0c3c6cbe641d20b77f23cb96d2635516e76429`。本行与 `2026-12-16 09:21:00 UTC` 拆分修订不在范围内 | FAIL | 0/0 | 4 条未接受（P2-01 G-03 AC 超 8；P2-02 G-04 landing 多计 `lib.rs`；P2-03 `exception` 非 N/A；P2-04 `.config/nextest.toml:4-5` 重试属 `[profile.ci]`）；`2026-12-16 09:21:00 UTC` 拆分关闭，不由评审者接受 | 仓库外 `tmp/midway-rc-plan/hermes-review-fix01.md`。首行 `VERDICT: FAIL`。复跑 `runtime_adapter` 3/3（run `2b976381-ce65-4c11-bf3f-0da55bde9098`） |
| FIX-02 ER-05 r1 | OpenCode | `FIX-02` 第一次被审树。计划 `fc68e815152113c3357ada93744ea711e51fd77436ce0e59605dcad7ac199df7`。`Cargo.toml` `c43d5a44329c9a706a06a50442ad35683c5c019556e15389701e7bf0adec2a87`；`lifecycle/mod.rs` `896b5b0f7c3fadd245960bf711275a8c337fc5ab3811be757d6196dfdf044f07`；`logs/mod.rs` `7f6c7b04b535ed36e8afa0c5509dbb9ad87278b1ba8e83c118e56848dc8fbae0`；`runtime_primitives.rs` `bf751cf0680a5a3d1c74737028fd8ad8dd73d2c0f07740acdee3c9ac02266d64`；`architecture.md` `b42f946e02d3e6c91c5960fb341647924bfd48ab9138f82b96d5b09b5591b1c5`；`tests/INDEX.md` `606df4a37b235d4b783819d86362d6bcf37c3ebcfa1fda2185d37d6a97802404`；`plan-status.md` `e2263a0aecb3c6abea3e07803ee7ebb7a1fd67d23da146910078620771dcd2cf`；`plan-long.md` `7cb1c65d306b16b79b1cf53c794a509b28e1a6a01d2a98a09f215abce5c32a54`。本行与 `2026-12-16 09:46:00 UTC` 拆分修订不在范围内 | FAIL | 0/0 | 3 条未接受（P2-01 `plan-status.md:41` 错指 `FIX-01` C.2；P2-02 `FIX-02` AC 超 8；P2-03 `FIX-01` AC 超 8）；`2026-12-16 09:46:00 UTC` 修订关闭，不由评审者接受 | 仓库外 `tmp/midway-rc-plan/opencode-review-fix02.md`。首行 `VERDICT: FAIL`。复跑 `runtime_primitives` 4/4（run `4080e427-ea27-4a49-824e-f162ea0fc533`） |
| FIX-02 ER-05 r1 | Hermes | `FIX-02` 第一次被审树。计划 `fc68e815152113c3357ada93744ea711e51fd77436ce0e59605dcad7ac199df7`。`Cargo.toml` `c43d5a44329c9a706a06a50442ad35683c5c019556e15389701e7bf0adec2a87`；`lifecycle/mod.rs` `896b5b0f7c3fadd245960bf711275a8c337fc5ab3811be757d6196dfdf044f07`；`logs/mod.rs` `7f6c7b04b535ed36e8afa0c5509dbb9ad87278b1ba8e83c118e56848dc8fbae0`；`runtime_primitives.rs` `bf751cf0680a5a3d1c74737028fd8ad8dd73d2c0f07740acdee3c9ac02266d64`；`architecture.md` `b42f946e02d3e6c91c5960fb341647924bfd48ab9138f82b96d5b09b5591b1c5`；`tests/INDEX.md` `606df4a37b235d4b783819d86362d6bcf37c3ebcfa1fda2185d37d6a97802404`；`plan-status.md` `e2263a0aecb3c6abea3e07803ee7ebb7a1fd67d23da146910078620771dcd2cf`；`plan-long.md` `7cb1c65d306b16b79b1cf53c794a509b28e1a6a01d2a98a09f215abce5c32a54`。本行与 `2026-12-16 09:46:00 UTC` 拆分修订不在范围内 | PASS | 0/0 | 0 | 仓库外 `tmp/midway-rc-plan/hermes-review-fix02.md`。首行 `VERDICT: PASS`。复跑 `runtime_primitives` 4/4（run `fd95c8e5-1010-43c0-9321-fd81308cafad`） |
| FIX-02 ER-05 r2 | OpenCode | `FIX-02` 第二次被审树。计划 `c9fa4768c646d401e09b1204585a3931f3d1f0ec10051746b313b0755e435dfb`。`Cargo.toml` `c43d5a44329c9a706a06a50442ad35683c5c019556e15389701e7bf0adec2a87`；`lifecycle/mod.rs` `2911121fac01ca226dd0a131ad3f5c2fc6e0729409a0720e280479f827ed36fa`；`logs/mod.rs` `7f6c7b04b535ed36e8afa0c5509dbb9ad87278b1ba8e83c118e56848dc8fbae0`；`runtime_log_cursor.rs` `fd9949df89b3b6eddf2359530c854675a5f5c263831b6856b8245369d58265ff`；`architecture.md` `dbe0899100ca51695c92ebf343eb143449baccb0330735c1e8a775cac357b057`；`tests/INDEX.md` `a60d0e9440286ed9096bfc7fb3b0793865c93f83a2f66380298473ec7b45c75f`；`plan-status.md` `0df576a73f86196001f78f7c89da9f1829f2761e767ca00efd91d7f2ebbcd3fe`；`plan-long.md` `0276736eb65046d796342b57b42cca61f2a9ac00da49ff34ae7c85db4e974545`。本行与 `2026-12-16 10:05:00 UTC` 修订不在范围内 | FAIL | 0/0 | 3 条未接受（P2-01 HO-01 粒度行旧写 FIX-01；P2-02 FIX-01 9 项能力往返超 G-03；P2-03 FIX-03 含复合谓词）；`2026-12-16 10:05:00 UTC` 修订关闭，不由评审者接受 | 仓库外 `tmp/midway-rc-plan/opencode-review-fix02-r2.md`。首行 `VERDICT: FAIL`。复跑 `runtime_log_cursor` 3/3（run `29d572b4-9ed5-4853-afa6-4f5f60f2fbff`） |
| FIX-02 ER-05 r2 | Hermes | `FIX-02` 第二次被审树。计划 `c9fa4768c646d401e09b1204585a3931f3d1f0ec10051746b313b0755e435dfb`。`Cargo.toml` `c43d5a44329c9a706a06a50442ad35683c5c019556e15389701e7bf0adec2a87`；`lifecycle/mod.rs` `2911121fac01ca226dd0a131ad3f5c2fc6e0729409a0720e280479f827ed36fa`；`logs/mod.rs` `7f6c7b04b535ed36e8afa0c5509dbb9ad87278b1ba8e83c118e56848dc8fbae0`；`runtime_log_cursor.rs` `fd9949df89b3b6eddf2359530c854675a5f5c263831b6856b8245369d58265ff`；`architecture.md` `dbe0899100ca51695c92ebf343eb143449baccb0330735c1e8a775cac357b057`；`tests/INDEX.md` `a60d0e9440286ed9096bfc7fb3b0793865c93f83a2f66380298473ec7b45c75f`；`plan-status.md` `0df576a73f86196001f78f7c89da9f1829f2761e767ca00efd91d7f2ebbcd3fe`；`plan-long.md` `0276736eb65046d796342b57b42cca61f2a9ac00da49ff34ae7c85db4e974545`。本行与 `2026-12-16 10:05:00 UTC` 修订不在范围内 | FAIL | 0/0 | 4 条未接受（P2-01 `成功定义` 倒置 GS-01；P2-02 FIX-01 超 G-03；P2-03 FIX-03 超 G-03；P2-04 HO-01 错引 `plan-long.md`）；`2026-12-16 10:05:00 UTC` 修订关闭，不由评审者接受 | 仓库外 `tmp/midway-rc-plan/hermes-review-fix02-r2.md`。首行 `VERDICT: FAIL`。复跑 `runtime_log_cursor` 3/3（run `b35a3373-85a5-4ff0-b161-fe83d98dbb39`） |
| FIX-02 ER-05 r3 | OpenCode | `FIX-02` 第三次被审树。计划 `a7ccbc67c3629a6b9724f4d267b3dcfb6ec5fc54abbedefb7844148637dd64d2`。`Cargo.toml` `c43d5a44329c9a706a06a50442ad35683c5c019556e15389701e7bf0adec2a87`；`lifecycle/mod.rs` `2911121fac01ca226dd0a131ad3f5c2fc6e0729409a0720e280479f827ed36fa`；`logs/mod.rs` `7f6c7b04b535ed36e8afa0c5509dbb9ad87278b1ba8e83c118e56848dc8fbae0`；`runtime_log_cursor.rs` `fd9949df89b3b6eddf2359530c854675a5f5c263831b6856b8245369d58265ff`；`architecture.md` `dbe0899100ca51695c92ebf343eb143449baccb0330735c1e8a775cac357b057`；`tests/INDEX.md` `a60d0e9440286ed9096bfc7fb3b0793865c93f83a2f66380298473ec7b45c75f`；`plan-status.md` `f60dd3ca6b5882c6108e5657647f5ac622d014c3a6b156ab87d9b1fc83db0036`；`plan-long.md` `9c5c1780dc0d7d2b3344eaaffba2a243b38a4821593942d07387cafb2083b0f7`。本行与 `2026-12-16 10:25:00 UTC` 修订不在范围内 | FAIL | 0/0 | 3 条未接受（P2-01 `plan:1826` 错指 FIX-03 `v0.1.39`；P2-02 FIX-01 捆绑容器往返；P2-03 FIX-04 捆绑 PTY 往返）；`2026-12-16 10:25:00 UTC` 25 卡拆卡修订关闭，不由评审者接受 | 仓库外 `tmp/midway-rc-plan/opencode-review-fix02-r3.md`。首行 `VERDICT: FAIL`。复跑 `runtime_log_cursor` 3/3（run `77cd2d6d-7d24-4261-80ca-4b1e4fbb0de9`） |
| FIX-02 ER-05 r3 | Hermes | `FIX-02` 第三次被审树。计划 `a7ccbc67c3629a6b9724f4d267b3dcfb6ec5fc54abbedefb7844148637dd64d2`。`Cargo.toml` `c43d5a44329c9a706a06a50442ad35683c5c019556e15389701e7bf0adec2a87`；`lifecycle/mod.rs` `2911121fac01ca226dd0a131ad3f5c2fc6e0729409a0720e280479f827ed36fa`；`logs/mod.rs` `7f6c7b04b535ed36e8afa0c5509dbb9ad87278b1ba8e83c118e56848dc8fbae0`；`runtime_log_cursor.rs` `fd9949df89b3b6eddf2359530c854675a5f5c263831b6856b8245369d58265ff`；`architecture.md` `dbe0899100ca51695c92ebf343eb143449baccb0330735c1e8a775cac357b057`；`tests/INDEX.md` `a60d0e9440286ed9096bfc7fb3b0793865c93f83a2f66380298473ec7b45c75f`；`plan-status.md` `f60dd3ca6b5882c6108e5657647f5ac622d014c3a6b156ab87d9b1fc83db0036`；`plan-long.md` `9c5c1780dc0d7d2b3344eaaffba2a243b38a4821593942d07387cafb2083b0f7`。本行与 `2026-12-16 10:25:00 UTC` 修订不在范围内 | FAIL | 0/0 | 3 条未接受（P2-01 `plan:1826` 错指 FIX-03 `v0.1.39`；P2-02 FIX-01 超 8 谓词；P2-03 FIX-04 PTY 超 7 谓词）；`2026-12-16 10:25:00 UTC` 25 卡拆卡修订关闭，不由评审者接受 | 仓库外 `tmp/midway-rc-plan/hermes-review-fix02-r3.md`。首行 `VERDICT: FAIL`。复跑 `runtime_log_cursor` 3/3（run `aa7aa088-7abe-46b5-a1a6-98706ea776ec`） |
| FIX-02 ER-05 r4 | OpenCode | `FIX-02` 第四次被审树。计划 `4a43460c03ccd2196742c888a39e523dd46aa1ee3f81d6e7542ecbdb76bccb3d`。`Cargo.toml` `c43d5a44329c9a706a06a50442ad35683c5c019556e15389701e7bf0adec2a87`；`lifecycle/mod.rs` `2911121fac01ca226dd0a131ad3f5c2fc6e0729409a0720e280479f827ed36fa`；`logs/mod.rs` `7f6c7b04b535ed36e8afa0c5509dbb9ad87278b1ba8e83c118e56848dc8fbae0`；`runtime_log_cursor.rs` `fd9949df89b3b6eddf2359530c854675a5f5c263831b6856b8245369d58265ff`；`architecture.md` `dbe0899100ca51695c92ebf343eb143449baccb0330735c1e8a775cac357b057`；`tests/INDEX.md` `a60d0e9440286ed9096bfc7fb3b0793865c93f83a2f66380298473ec7b45c75f`；`plan-status.md` `f6650d21f856265ef7936df83c570f515b79f98d388875d58a4888ee393a6963`；`plan-long.md` `b2ec55251a1f0f778f0ccfcb518d6aa84d84be00b3dfa4a7f86d5e5b3dab702b`。本行与 `EX-01` 追认及 `2026-12-16 14:49:00 UTC` 修订不在范围内 | FAIL | 0/0 | 2 条未接受（P2-01 `FIX-05` AC #3..#6 缺 `runtime.` 前缀；P2-02 25 卡审计表 `RT-02`/`RT-04`/`RT-05` 历史独立 AC 超 8）；`EX-01` 与 `2026-12-16 14:49:00 UTC` 修订关闭，不由评审者接受 | 仓库外 `tmp/midway-rc-plan/opencode-review-fix02-r4.md`。首行 `VERDICT: FAIL`。复跑 `runtime_log_cursor` 3/3（run `94755ea6-6a75-426f-986d-c602a4a0b40d`） |
| FIX-02 ER-05 r4 | Hermes | `FIX-02` 第四次被审树。计划 `4a43460c03ccd2196742c888a39e523dd46aa1ee3f81d6e7542ecbdb76bccb3d`。`Cargo.toml` `c43d5a44329c9a706a06a50442ad35683c5c019556e15389701e7bf0adec2a87`；`lifecycle/mod.rs` `2911121fac01ca226dd0a131ad3f5c2fc6e0729409a0720e280479f827ed36fa`；`logs/mod.rs` `7f6c7b04b535ed36e8afa0c5509dbb9ad87278b1ba8e83c118e56848dc8fbae0`；`runtime_log_cursor.rs` `fd9949df89b3b6eddf2359530c854675a5f5c263831b6856b8245369d58265ff`；`architecture.md` `dbe0899100ca51695c92ebf343eb143449baccb0330735c1e8a775cac357b057`；`tests/INDEX.md` `a60d0e9440286ed9096bfc7fb3b0793865c93f83a2f66380298473ec7b45c75f`；`plan-status.md` `f6650d21f856265ef7936df83c570f515b79f98d388875d58a4888ee393a6963`；`plan-long.md` `b2ec55251a1f0f778f0ccfcb518d6aa84d84be00b3dfa4a7f86d5e5b3dab702b`。本行与 `EX-01` 追认及 `2026-12-16 14:49:00 UTC` 修订不在范围内 | FAIL | 0/0 | 3 条未接受（P2-01 `FIX-05` AC #1 不可观测 stdout 字节比较；P2-02 `FIX-05` AC #3..#6 缺 `runtime.` 前缀；P2-03 `HO-01` Verification 遗漏 `FIX-05`/`FIX-06`）；`2026-12-16 14:49:00 UTC` 修订关闭，不由评审者接受 | 仓库外 `tmp/midway-rc-plan/hermes-review-fix02-r4.md`。首行 `VERDICT: FAIL`。复跑 `runtime_log_cursor` 3/3（run `0bd5cd05-cc9a-43bb-82ab-35d3d2b65777`） |
| FIX-02 ER-05 r5 | OpenCode | `FIX-02` 第五次被审树。计划 `8d459ab3ed1b1dcd4dd25d3cb501711358258349bf454aa3f0ebc7b1efe60c85`。`Cargo.toml` `c43d5a44329c9a706a06a50442ad35683c5c019556e15389701e7bf0adec2a87`；`lifecycle/mod.rs` `2911121fac01ca226dd0a131ad3f5c2fc6e0729409a0720e280479f827ed36fa`；`logs/mod.rs` `7f6c7b04b535ed36e8afa0c5509dbb9ad87278b1ba8e83c118e56848dc8fbae0`；`runtime_log_cursor.rs` `fd9949df89b3b6eddf2359530c854675a5f5c263831b6856b8245369d58265ff`；`architecture.md` `dbe0899100ca51695c92ebf343eb143449baccb0330735c1e8a775cac357b057`；`tests/INDEX.md` `a60d0e9440286ed9096bfc7fb3b0793865c93f83a2f66380298473ec7b45c75f`；`plan-status.md` `399fd122acd34a21a8ea1fcbbee1122218228e8aa4becf67a2566efc2b6016e1`；`plan-long.md` `6c5140bce7f3cc0f7491a339f62605646e7c509e5e63eec8c968193763bf5138`。本行与 `0.1.37` bump 及本修订不在范围内 | PASS | 0/0 | 0 | 仓库外 `tmp/midway-rc-plan/opencode-review-fix02-r5.md`。首行 `VERDICT: PASS`。复跑 `runtime_log_cursor` 3/3（run `602663aa-c344-4613-affd-a515f13deb78`） |
| FIX-02 ER-05 r5 | Hermes | `FIX-02` 第五次被审树。计划 `8d459ab3ed1b1dcd4dd25d3cb501711358258349bf454aa3f0ebc7b1efe60c85`。`Cargo.toml` `c43d5a44329c9a706a06a50442ad35683c5c019556e15389701e7bf0adec2a87`；`lifecycle/mod.rs` `2911121fac01ca226dd0a131ad3f5c2fc6e0729409a0720e280479f827ed36fa`；`logs/mod.rs` `7f6c7b04b535ed36e8afa0c5509dbb9ad87278b1ba8e83c118e56848dc8fbae0`；`runtime_log_cursor.rs` `fd9949df89b3b6eddf2359530c854675a5f5c263831b6856b8245369d58265ff`；`architecture.md` `dbe0899100ca51695c92ebf343eb143449baccb0330735c1e8a775cac357b057`；`tests/INDEX.md` `a60d0e9440286ed9096bfc7fb3b0793865c93f83a2f66380298473ec7b45c75f`；`plan-status.md` `399fd122acd34a21a8ea1fcbbee1122218228e8aa4becf67a2566efc2b6016e1`；`plan-long.md` `6c5140bce7f3cc0f7491a339f62605646e7c509e5e63eec8c968193763bf5138`。本行与 `0.1.37` bump 及本修订不在范围内 | PASS | 0/0 | 0 | 仓库外 `tmp/midway-rc-plan/hermes-review-fix02-r5.md`。首行 `VERDICT: PASS`。复跑 `runtime_log_cursor` 3/3（run `ff0a3b7a-f167-49ce-9532-b4e6c09521c6`） |
| FIX-01 ER-05 r2 | OpenCode | `FIX-01` 第二次被审树。计划 `9608e6c078fdd8a5acaf907fc161deb553cc472f61f9978526d287aeab5f3379`。`Cargo.toml` `16e24f3f36b68f58d997af11a2db4f2d5f643b8f83a105c95380ecc1b04ba7ee`；`adapter/mod.rs` `622bb9532372fd4db5bab1e1a520f6ee5c3a9fbc5ae293e1391ad1f05787368b`；`lib.rs` `a7a99285ee42e6d3b781ef42f6519c9499a8c0cb6f9ea90c581f186c74c71858`；`fake/mod.rs` `a6cc6164959ebbff0ec3fb98e23ecd8992e03053f864a3770283f02411b1207b`；`runtime_adapter.rs` `f2bb4fde82a40b752a233046cd3c6e4decca571a401e0df043d211ab8830fde8`；`architecture.md` `926b7e67f484e319217cfe85479e48785cc3c21e4edd7ad43d228bb6eadac7bb`；`tests/INDEX.md` `38fa0ab6e0ba957087955411ea00ad418250acf628aa38e942a096e1e856f67c`；`plan-status.md` `4327a350a0f7ebafc7faf9453967b9434b580ab8c96d05bb14b4f13768d7f10c`；`plan-long.md` `b63d4d7e35f70859873d105eae1faaad57f4db0cc5a4cb8fba178d82b0b06f10`。本行与 `2026-12-16 17:43:00 UTC` 修订不在范围内 | FAIL | 0/0 | 4 条未接受（P2-01 `plan:1957` 旧待阻塞句；P2-02 `plan-status.md` 执行指针/依赖/收口表旧句；P2-03 `plan-long.md:82,147,165` 旧指 `FIX-02`；P2-04 `FIX-05/04/06` 证据旧叙预备句）；`2026-12-16 17:43:00 UTC` 修订关闭，不由评审者接受 | 仓库外 `tmp/midway-rc-plan/opencode-review-fix01-r2.md`。首行 `VERDICT: FAIL`。复跑 `runtime_adapter` 8/8（run `f7db247c-8e6c-4e31-a321-3e25a9b8247b`） |
| FIX-01 ER-05 r2 | Hermes | `FIX-01` 第二次被审树。计划 `9608e6c078fdd8a5acaf907fc161deb553cc472f61f9978526d287aeab5f3379`。`Cargo.toml` `16e24f3f36b68f58d997af11a2db4f2d5f643b8f83a105c95380ecc1b04ba7ee`；`adapter/mod.rs` `622bb9532372fd4db5bab1e1a520f6ee5c3a9fbc5ae293e1391ad1f05787368b`；`lib.rs` `a7a99285ee42e6d3b781ef42f6519c9499a8c0cb6f9ea90c581f186c74c71858`；`fake/mod.rs` `a6cc6164959ebbff0ec3fb98e23ecd8992e03053f864a3770283f02411b1207b`；`runtime_adapter.rs` `f2bb4fde82a40b752a233046cd3c6e4decca571a401e0df043d211ab8830fde8`；`architecture.md` `926b7e67f484e319217cfe85479e48785cc3c21e4edd7ad43d228bb6eadac7bb`；`tests/INDEX.md` `38fa0ab6e0ba957087955411ea00ad418250acf628aa38e942a096e1e856f67c`；`plan-status.md` `4327a350a0f7ebafc7faf9453967b9434b580ab8c96d05bb14b4f13768d7f10c`；`plan-long.md` `b63d4d7e35f70859873d105eae1faaad57f4db0cc5a4cb8fba178d82b0b06f10`。本行与 `2026-12-16 17:43:00 UTC` 修订不在范围内 | FAIL | 0/0 | 3 条未接受（P2-01 `plan:1957` 旧待阻塞句；P2-02 `plan-status.md` 指针/依赖/延后句；P2-03 `plan-long.md:82,147,165` 旧指 `FIX-02`）；`2026-12-16 17:43:00 UTC` 修订关闭，不由评审者接受 | 仓库外 `tmp/midway-rc-plan/hermes-review-fix01-r2.md`。首行 `VERDICT: FAIL`。复跑 `runtime_adapter` 8/8（run `367b1691-9e63-4af2-b1a6-8d9d232e46e0`） |
| FIX-01 ER-05 r3 | OpenCode | `FIX-01` 第三次被审树。计划 `43ba1a52cd5789ec12090c9e33d58dc8a0208ac526e3f01749b5fc5624eab205`。`Cargo.toml` `16e24f3f36b68f58d997af11a2db4f2d5f643b8f83a105c95380ecc1b04ba7ee`；`adapter/mod.rs` `622bb9532372fd4db5bab1e1a520f6ee5c3a9fbc5ae293e1391ad1f05787368b`；`lib.rs` `a7a99285ee42e6d3b781ef42f6519c9499a8c0cb6f9ea90c581f186c74c71858`；`fake/mod.rs` `a6cc6164959ebbff0ec3fb98e23ecd8992e03053f864a3770283f02411b1207b`；`runtime_adapter.rs` `f2bb4fde82a40b752a233046cd3c6e4decca571a401e0df043d211ab8830fde8`；`architecture.md` `926b7e67f484e319217cfe85479e48785cc3c21e4edd7ad43d228bb6eadac7bb`；`tests/INDEX.md` `38fa0ab6e0ba957087955411ea00ad418250acf628aa38e942a096e1e856f67c`；`plan-status.md` `b6162d083daa6a02bc7d81e5c496a9abebc5eada516791acc46c0be39b0ba4ad`；`plan-long.md` `fdbd4e5fd38cbacf26b8ee3118f3a60a0b092c3c9c3778b966e5f90d271f7b85`。本行与 `0.1.38` bump 及本修订不在范围内 | PASS | 0/0 | 0 | 仓库外 `tmp/midway-rc-plan/opencode-review-fix01-r3.md`。首行 `VERDICT: PASS`。复跑 `runtime_adapter` 8/8（run `8cec50ac-becc-443e-9023-6b37bac87ed6`） |
| FIX-01 ER-05 r3 | Hermes | `FIX-01` 第三次被审树。计划 `43ba1a52cd5789ec12090c9e33d58dc8a0208ac526e3f01749b5fc5624eab205`。`Cargo.toml` `16e24f3f36b68f58d997af11a2db4f2d5f643b8f83a105c95380ecc1b04ba7ee`；`adapter/mod.rs` `622bb9532372fd4db5bab1e1a520f6ee5c3a9fbc5ae293e1391ad1f05787368b`；`lib.rs` `a7a99285ee42e6d3b781ef42f6519c9499a8c0cb6f9ea90c581f186c74c71858`；`fake/mod.rs` `a6cc6164959ebbff0ec3fb98e23ecd8992e03053f864a3770283f02411b1207b`；`runtime_adapter.rs` `f2bb4fde82a40b752a233046cd3c6e4decca571a401e0df043d211ab8830fde8`；`architecture.md` `926b7e67f484e319217cfe85479e48785cc3c21e4edd7ad43d228bb6eadac7bb`；`tests/INDEX.md` `38fa0ab6e0ba957087955411ea00ad418250acf628aa38e942a096e1e856f67c`；`plan-status.md` `b6162d083daa6a02bc7d81e5c496a9abebc5eada516791acc46c0be39b0ba4ad`；`plan-long.md` `fdbd4e5fd38cbacf26b8ee3118f3a60a0b092c3c9c3778b966e5f90d271f7b85`。本行与 `0.1.38` bump 及本修订不在范围内 | PASS | 0/0 | 0 | 仓库外 `tmp/midway-rc-plan/hermes-review-fix01-r3.md`。首行 `VERDICT: PASS`。复跑 `runtime_adapter` 8/8（run `10a14d0f-8f04-40a5-95ae-d8762913d531`） |
| FIX-05 ER-05 r1 | OpenCode | `FIX-05` 第一次被审树。计划 `ecbde0fd54340ef04ca5ab09b83c0026cb0a6b01727ffa6d42f9f09d79f52735`。`Cargo.toml` `9beea08d490604dc9106588758be42e1df3d1fc533d0339c421f093a5259c3d5`；`adapter/mod.rs` `7a9607554ca6ae5063d52df43ec1a36a58274d4644ed7bfa0ec7cf57d7f3aee5`；`fake/mod.rs` `76fd3db0aa9a3b013a67ce08047d0ee96868c3158c35bdff78772605afea71dd`；`runtime_adapter_exec_events.rs` `ce7c5b1676ea7375d97364994b0077e2473cdab4a0f105596183a81183f49e91`；`architecture.md` `2f60cc558ad5be5d0864169ac03b4c0bfed8ffdf1fe282638b9cd07f48ffd90c`；`tests/INDEX.md` `1f72fe5f41fbe9d9f6b21ad0f074d88ca5377c06e46b1a5c53343c47e53d484b`；`plan-status.md` `8c6d8d22cdc87d691c6a425613d61a5d873ceb7fee337dde282a9b4f870a834a`；`plan-long.md` `09172370ef96db89e030fb0620caf97f78c96a35f26aef39d2bf74080f8f8c06`。本行与 `0.1.39` bump 及本修订不在范围内 | PASS | 0/0 | 0 | 仓库外 `tmp/midway-rc-plan/opencode-review-fix05.md`。首行 `VERDICT: PASS`。复跑 `runtime_adapter_exec_events` 8/8（run `984e3e06-61ab-4e0f-8718-31f57b62d003`） |
| FIX-05 ER-05 r1 | Hermes | `FIX-05` 第一次被审树。计划 `ecbde0fd54340ef04ca5ab09b83c0026cb0a6b01727ffa6d42f9f09d79f52735`。`Cargo.toml` `9beea08d490604dc9106588758be42e1df3d1fc533d0339c421f093a5259c3d5`；`adapter/mod.rs` `7a9607554ca6ae5063d52df43ec1a36a58274d4644ed7bfa0ec7cf57d7f3aee5`；`fake/mod.rs` `76fd3db0aa9a3b013a67ce08047d0ee96868c3158c35bdff78772605afea71dd`；`runtime_adapter_exec_events.rs` `ce7c5b1676ea7375d97364994b0077e2473cdab4a0f105596183a81183f49e91`；`architecture.md` `2f60cc558ad5be5d0864169ac03b4c0bfed8ffdf1fe282638b9cd07f48ffd90c`；`tests/INDEX.md` `1f72fe5f41fbe9d9f6b21ad0f074d88ca5377c06e46b1a5c53343c47e53d484b`；`plan-status.md` `8c6d8d22cdc87d691c6a425613d61a5d873ceb7fee337dde282a9b4f870a834a`；`plan-long.md` `09172370ef96db89e030fb0620caf97f78c96a35f26aef39d2bf74080f8f8c06`。本行与 `0.1.39` bump 及本修订不在范围内 | PASS | 0/0 | 0 | 仓库外 `tmp/midway-rc-plan/hermes-review-fix05.md`。首行 `VERDICT: PASS`。复跑 `runtime_adapter_exec_events` 8/8（run `0f5c26b2-fc08-4a74-b546-0ab9a28bc6fc`） |
| FIX-04 ER-05 r1 | OpenCode | `FIX-04` 第一次被审树。计划 `09432f8f620d705e7908803844ad19873390378eb2093b126f84d313bf781c23`。`Cargo.toml` `6c292d585837b322549944c50ac846ca3e682bf7d887822ba3324ac2a97ee6cd`；`adapter/mod.rs` `010d00caf83ff795f66afe5486bdcaef3be94a44b4bdbc97c9b7202bb7b25565`；`fake/mod.rs` `8fec4b3ff23389be911c903e2e846c84cc6a44e59f18211a4a2b6704a26f8b0b`；`runtime_adapter_ext.rs` `6b44442bdf82c4eb1b045c6056d6e182eded9d8a732db86b5c4cd52e772953e2`；`architecture.md` `8739c2c7110f33fed9bd4b98f14bc0f8550d6d4e9e7997231ed5052c36003c1e`；`tests/INDEX.md` `e79a5c65427654a4eba3ab59e338dd97d1f652856fa973cd73d158c38d5e52fd`；`plan-status.md` `0b7331066280bd90706f15a97581a38013be381faf8394af6f0934573a0b4bc5`；`plan-long.md` `8780a6895de89fe91ff2d973fb0b5fea64ebea200a4cfc6671b0f9d7d5451a48`。本行与 `2026-12-17 02:58:00 UTC` 修订不在范围内 | FAIL | 0/0 | 2 条未接受（P2-01 `plan-status.md:41` 末尾旧写 `最新 FIX-01`；P2-02 `adapter/mod.rs:85` doc 误写 `lexically`）；`2026-12-17 02:58:00 UTC` 修订关闭，不由评审者接受 | 仓库外 `tmp/midway-rc-plan/opencode-review-fix04.md`。首行 `VERDICT: FAIL`。复跑 `runtime_adapter_ext` 7/7（run `62fa2f07-f42a-4674-93f9-be28f34c90e6`） |
| FIX-04 ER-05 r1 | Hermes | `FIX-04` 第一次被审树。计划 `09432f8f620d705e7908803844ad19873390378eb2093b126f84d313bf781c23`。`Cargo.toml` `6c292d585837b322549944c50ac846ca3e682bf7d887822ba3324ac2a97ee6cd`；`adapter/mod.rs` `010d00caf83ff795f66afe5486bdcaef3be94a44b4bdbc97c9b7202bb7b25565`；`fake/mod.rs` `8fec4b3ff23389be911c903e2e846c84cc6a44e59f18211a4a2b6704a26f8b0b`；`runtime_adapter_ext.rs` `6b44442bdf82c4eb1b045c6056d6e182eded9d8a732db86b5c4cd52e772953e2`；`architecture.md` `8739c2c7110f33fed9bd4b98f14bc0f8550d6d4e9e7997231ed5052c36003c1e`；`tests/INDEX.md` `e79a5c65427654a4eba3ab59e338dd97d1f652856fa973cd73d158c38d5e52fd`；`plan-status.md` `0b7331066280bd90706f15a97581a38013be381faf8394af6f0934573a0b4bc5`；`plan-long.md` `8780a6895de89fe91ff2d973fb0b5fea64ebea200a4cfc6671b0f9d7d5451a48`。本行与 `2026-12-17 02:58:00 UTC` 修订不在范围内 | FAIL | 0/0 | 2 条未接受（P2-01 `plan-status.md:41` 末尾旧写 `最新 FIX-01`；P2-02 `adapter/mod.rs:85` doc 误写 `lexically`）；`2026-12-17 02:58:00 UTC` 修订关闭，不由评审者接受 | 仓库外 `tmp/midway-rc-plan/hermes-review-fix04.md`。首行 `VERDICT: FAIL`。复跑 `runtime_adapter_ext` 7/7（run `72cb8f82-da3f-45ea-ad70-8cc87b1c4975`） |
| FIX-04 ER-05 r2 | OpenCode | `FIX-04` 第二次被审树。计划 `663d1b741c1ede9f8989cdd9db3b46e6f21077f3432ec786ba79b228c519053e`。`Cargo.toml` `6c292d585837b322549944c50ac846ca3e682bf7d887822ba3324ac2a97ee6cd`；`adapter/mod.rs` `5fd3bde0d8dc22ceb6377b4af1830e4728502c48dac0bfed1879dd61efcb4bdf`；`fake/mod.rs` `8fec4b3ff23389be911c903e2e846c84cc6a44e59f18211a4a2b6704a26f8b0b`；`runtime_adapter_ext.rs` `6b44442bdf82c4eb1b045c6056d6e182eded9d8a732db86b5c4cd52e772953e2`；`architecture.md` `8739c2c7110f33fed9bd4b98f14bc0f8550d6d4e9e7997231ed5052c36003c1e`；`tests/INDEX.md` `e79a5c65427654a4eba3ab59e338dd97d1f652856fa973cd73d158c38d5e52fd`；`plan-status.md` `5e9a16b35560fc6b5d16209f5c05681d90bc26bdd1970dac4d8ce9fadf90c6c0`；`plan-long.md` `db537a134cb7c30fd97d73802e734791a5aaddb8dbc2a1f3fd008636974d8a06`。本行与 `0.1.40` bump 及本修订不在范围内 | PASS | 0/0 | 0 | 仓库外 `tmp/midway-rc-plan/opencode-review-fix04-r2.md`。首行 `VERDICT: PASS`。复跑 `runtime_adapter_ext` 7/7（run `b8771a54-e82c-4b70-8d6c-d221b4959aaa`） |
| FIX-04 ER-05 r2 | Hermes | `FIX-04` 第二次被审树。计划 `663d1b741c1ede9f8989cdd9db3b46e6f21077f3432ec786ba79b228c519053e`。`Cargo.toml` `6c292d585837b322549944c50ac846ca3e682bf7d887822ba3324ac2a97ee6cd`；`adapter/mod.rs` `5fd3bde0d8dc22ceb6377b4af1830e4728502c48dac0bfed1879dd61efcb4bdf`；`fake/mod.rs` `8fec4b3ff23389be911c903e2e846c84cc6a44e59f18211a4a2b6704a26f8b0b`；`runtime_adapter_ext.rs` `6b44442bdf82c4eb1b045c6056d6e182eded9d8a732db86b5c4cd52e772953e2`；`architecture.md` `8739c2c7110f33fed9bd4b98f14bc0f8550d6d4e9e7997231ed5052c36003c1e`；`tests/INDEX.md` `e79a5c65427654a4eba3ab59e338dd97d1f652856fa973cd73d158c38d5e52fd`；`plan-status.md` `5e9a16b35560fc6b5d16209f5c05681d90bc26bdd1970dac4d8ce9fadf90c6c0`；`plan-long.md` `db537a134cb7c30fd97d73802e734791a5aaddb8dbc2a1f3fd008636974d8a06`。本行与 `0.1.40` bump 及本修订不在范围内 | PASS | 0/0 | 0 | 仓库外 `tmp/midway-rc-plan/hermes-review-fix04-r2.md`。首行 `VERDICT: PASS`。复跑 `runtime_adapter_ext` 7/7（run `daae2806-de35-48ae-b63e-18c126eea5a8`） |

`RT-12` 的开工条件已在本修订之前满足：OpenCode 与 Hermes 对摘要 `354872ea118d5a7d5b6e2d560526f9aa1f683ab0ba59aca0084abb281427409d` 各有一份仓库外 `VERDICT: PASS`，P0、P1、P2 都是 0，范围覆盖当时全部任务卡。本表不追加对应计划级 `PASS` 行。`RT-12` 卡级 ER-05 的两行 `PASS` 只覆盖计划 `7ea0996aef3b78c4f4dc692e849064065fdcde09aeef7aaae2ae4c972826511c` 与十个文件哈希。`RT-01` 第一次卡级 ER-05 的两行 `FAIL` 只覆盖上一段列出的旧摘要，不覆盖本修订。r2 的两行 `PASS` 只覆盖计划 `24406863d2dde03583f86e4bec344c9cc4d9d696268a5728014d59ebcc593298` 与十四个文件哈希，不覆盖本行，也不覆盖 `0.1.21`。`RT-02` 的两行 `PASS` 只覆盖计划 `9a8e8ec6cf331e8c815d5e63d67ec3e995137b1b7552ff22072c31c043c4b78b` 与十四个文件哈希，不覆盖本行，也不覆盖 `0.1.22`。`RT-03` 的两行 `PASS` 只覆盖计划 `7938f9015623102deda54e58eeed74c6158ace57a892b10ac24ebde56236d72a` 与十四个文件哈希，不覆盖本行，也不覆盖 `0.1.23`。`RT-04` 的两行 `PASS` 只覆盖计划 `de427f2ebb673c03e66fde9af5231beeb5dd4e1f80637e0cf28dff69546eca81` 与十四个文件哈希，不覆盖本行，也不覆盖 `0.1.24`。`RT-05` 的两行 `PASS` 只覆盖计划 `382c627951bbea642ae9d868a6fb8e002bae3284b7d73e068b6e10a85313d730` 与十四个文件哈希，不覆盖本行，也不覆盖 `0.1.25`。`RT-06` 的两行 `PASS` 只覆盖计划 `62c496ffdd0caa35b9ede3ae40b9b49c9b9f915447ab05d8f02cd73d7f720205` 与十三个文件哈希，不覆盖本行，也不覆盖 `0.1.26`。`RT-07` 的两行 `PASS` 只覆盖计划 `932b21a07a2fb7b8b1b05feab66eeaadfef4530743e39539107685bd0aa2c6c5` 与十三个文件哈希，不覆盖本行，也不覆盖 `0.1.27`。`RT-08` 第一次卡级 ER-05 r1 的两行（OpenCode 第 10 节 P2 裁定 `FAIL`、Hermes `PASS`）只覆盖修订前计划 `b17710efeee2eb94ba3607bd8410fcf1af2084543e259ae5e754f30ba140638f` 等 14 个文件哈希，不覆盖 `2026-12-16 03:15:25 UTC` 修订。`RT-08` 卡级 ER-05 r2 的两行 `PASS` 只覆盖计划 `461ba368bf0a11c3ad2b2528b7dc8445aebf00bfb04e2f3ce285875e0498d6c6` 与十四个文件哈希，不覆盖本行，也不覆盖 `0.1.28`。`RT-09` 第一次卡级 ER-05 r1 的两行（OpenCode `FAIL` 0/0/1 P2、Hermes `PASS` 0/0/0）只覆盖修订前计划 `bd002038affaab04a25394676962f336b2b34c658cef58a5a2e126a04bda5bbc` 等 11 个文件哈希，不覆盖 `2026-12-16 03:59:12 UTC` 修订。`RT-09` 卡级 ER-05 r2 的两行 `PASS` 只覆盖计划 `5807ddd2104b8001c469d6de20c45606cd4d9b562de7889d44113d100cfc102e` 与十一个文件哈希，不覆盖本行，也不覆盖 `0.1.29`。`RT-10` 卡级 ER-05 的两行 `PASS` 只覆盖计划 `1a4b4539079a28c5a1ecee65beabd471679e85233e861a6c8a26f7894e0d8b12` 与十一个文件哈希，不覆盖本行，也不覆盖 `0.1.30`。`RT-11` 卡级 ER-05 的两行 `PASS` 只覆盖计划 `0530284207d5106d39aae4efe9af0e9ea17dc5e4f762f5c995f83f072d98891d` 与十六个文件哈希，不覆盖本行，也不覆盖 `0.1.31`。`BD-01` 第一次卡级 ER-05 r1 的两行（OpenCode `FAIL` 0/0/2、Hermes `FAIL` 0/1/1）只覆盖修订前计划 `9b1ff73cf88488485065953500355be010bc5b4d07fdbef8227e4c0246944f89` 等 14 个文件哈希，不覆盖 `2026-12-16 05:26:30 UTC` 修订。`BD-01` 卡级 ER-05 r2 的两行 `PASS` 只覆盖计划 `ac2e826f620d78a567de08125f1b68544e03d6cbed1b965b64fdb0f7d5071d6f` 与十四个文件哈希，不覆盖本行，也不覆盖 `0.1.32`。`BD-02` 卡级 ER-05 的两行 `PASS` 只覆盖计划 `ba0e8131bcdc76e28cf865698b6ecd2602f9d57ca6517f36a80876e9e7e3713e` 与十二个文件哈希，不覆盖本行，也不覆盖 `0.1.33`。`BD-03` 卡级 ER-05 的两行 `PASS` 只覆盖计划 `40a1857ebe7a43d0c484d408f2144e30e6ac8fea690bf60d110ff5cd0206b065` 与十二个文件哈希，不覆盖本行，也不覆盖 `0.1.34`。`LG-01` 卡级 ER-05 的两行 `PASS` 只覆盖计划 `aab50c09258ccd84a4e22e406401200ab8b2208cf7a571446dcb84f120272d06` 与十三个文件哈希，不覆盖本行，也不覆盖 `0.1.35`。`LG-02` 第一次卡级 ER-05 r1 的两行（OpenCode `FAIL` 0/0/1 P2、Hermes `FAIL` 0/0/2 P2）只覆盖修订前计划 `81fc0a3a22437268fd02cf4cb1627c3726800323928e0b9aa809cfb9c662e4a1` 与十二个文件哈希，不覆盖 `2026-12-16 06:54:00 UTC` 修订。`LG-02` 卡级 ER-05 r2 的两行 `PASS` 只覆盖计划 `fb31ee1cdb679c8da8c89858d6705e022bc8a65de27369b1d6b9c4b596c1bff9` 与十二个文件哈希，不覆盖本行，也不覆盖 `0.1.36`。`GS-01` 第一次卡级 ER-05 r1 的两行（OpenCode `FAIL` 0/0/1 P2-01、Hermes `PASS` 0/0/0）只覆盖修订前计划 `941321d1170e91f540ba9015fb79ba83cdf54c543e779a9db413c74ca9578fb1` 与评审记录里的四个文件哈希，不覆盖 `2026-12-16 07:45:00 UTC` 修订。`GS-01` 卡级 ER-05 r2 的两行 `PASS` 只覆盖计划 `7ed8a3f2eb566e53489713e05d4dd06e630e4dbdb977f2832f235e7b2b80e788` 与评审记录里的四个文件哈希，不覆盖本行。`HO-01` 第一次卡级 ER-05 r1 的两行（OpenCode `FAIL` 0/0/1 P2-01、Hermes `FAIL` 0/0/1 P2-01）只覆盖修订前计划 `bad87f081cdd351778df1efa4a299360b04e6fbed4fa672350e3ac0e1f793d38` 与评审记录里的四个文件哈希，不覆盖 `2026-12-16 08:30:31 UTC` 修订。`HO-01` 第二次卡级 ER-05 r2 的两行（OpenCode `FAIL` 0/1/5、Hermes `PASS` 0/0/0）只覆盖修订前计划 `a125c07efb48004eb75681ae1f7db2f504dee5e367188853d9974c62cd03b325` 与评审记录里的四个文件哈希，不覆盖 `2026-12-16 08:55:01 UTC` 修订。`FIX-01` 第一次卡级 ER-05 r1 的两行（OpenCode `FAIL` 0/1/0 `P1-01`、Hermes `FAIL` 0/0/4 `P2-01..P2-04`）只覆盖修订前计划 `565c748793e044c283c4aa11d484eb20986f3d95b505abd816dbb6208f211547` 与评审记录里的十个文件哈希，不覆盖 `2026-12-16 09:21:00 UTC` `G-09` 拆出 `FIX-02`、`P2-04` `[profile.ci]` 重试核明与 `FIX-02` 本地交付修订。`FIX-02` 第一次卡级 ER-05 r1 的两行（OpenCode `FAIL` `0/0/3` `P2-01..P2-03`、Hermes `PASS` `0/0/0`）只覆盖修订前计划 `fc68e815152113c3357ada93744ea711e51fd77436ce0e59605dcad7ac199df7` 与评审记录里的八个目标文件哈希，不覆盖 `2026-12-16 09:46:00 UTC` 依 `G-03`/`G-09` 拆出 `FIX-03` 与重整 `FIX-02`/`FIX-01` AC 的修订。`FIX-02` 第二次卡级 ER-05 r2 的两行（OpenCode `FAIL` `0/0/3`、Hermes `FAIL` `0/0/4`）只覆盖修订前计划 `c9fa4768c646d401e09b1204585a3931f3d1f0ec10051746b313b0755e435dfb` 与评审记录里的八个目标文件哈希，不覆盖 `2026-12-16 10:05:00 UTC` 自 `FIX-01` 拆出 `FIX-04` 与关闭全部 r2 P2 的修订。`FIX-02` 第三次卡级 ER-05 r3 的两行（OpenCode `FAIL` `0/0/3`、Hermes `FAIL` `0/0/3`）只覆盖修订前计划 `a7ccbc67c3629a6b9724f4d267b3dcfb6ec5fc54abbedefb7844148637dd64d2` 与评审记录里的八个目标文件哈希，不覆盖 `2026-12-16 10:25:00 UTC` 25 卡严格单谓词拆分修订。`FIX-02` 第四次卡级 ER-05 r4 的两行（OpenCode `FAIL` `0/0/2`、Hermes `FAIL` `0/0/3`）只覆盖修订前计划 `4a43460c03ccd2196742c888a39e523dd46aa1ee3f81d6e7542ecbdb76bccb3d` 与评审记录里的八个目标文件哈希，不覆盖 `EX-01` 追认与 `2026-12-16 14:49:00 UTC` 余项闭环修订。`FIX-02` 第五次卡级 ER-05 r5 的两行（OpenCode `PASS` `0/0/0`、Hermes `PASS` `0/0/0`）只覆盖 bump 前计划 `8d459ab3ed1b1dcd4dd25d3cb501711358258349bf454aa3f0ebc7b1efe60c85` 与评审记录里的八个目标文件哈希，不覆盖 `2026-12-16 15:13:08 UTC` `0.1.37` C.1–C.6 修订，也不覆盖 `0.1.37` 版本号。`FIX-01` 第二次卡级 ER-05 r2 的两行（OpenCode `FAIL` `0/0/4`、Hermes `FAIL` `0/0/3`）只覆盖修订前计划 `9608e6c078fdd8a5acaf907fc161deb553cc472f61f9978526d287aeab5f3379` 与评审记录里的九个目标文件哈希，不覆盖 `2026-12-16 17:43:00 UTC` P2 闭环修订。`FIX-01` 第三次卡级 ER-05 r3 的两行（OpenCode `PASS` `0/0/0`、Hermes `PASS` `0/0/0`）只覆盖 bump 前计划 `43ba1a52cd5789ec12090c9e33d58dc8a0208ac526e3f01749b5fc5624eab205` 与评审记录里的九个目标文件哈希，不覆盖 `2026-12-16 17:54:00 UTC` `0.1.38` C.1–C.6 修订，也不覆盖 `0.1.38` 版本号。`FIX-05` 第一次卡级 ER-05 r1 的两行（OpenCode `PASS` `0/0/0`、Hermes `PASS` `0/0/0`）只覆盖 bump 前计划 `ecbde0fd54340ef04ca5ab09b83c0026cb0a6b01727ffa6d42f9f09d79f52735` 与评审记录里的八个目标文件哈希，不覆盖 `2026-12-17 02:33:46 UTC` `0.1.39` C.1–C.6 修订，也不覆盖 `0.1.39` 版本号。`FIX-04` 第一次卡级 ER-05 r1 的两行（OpenCode `FAIL` `0/0/2`、Hermes `FAIL` `0/0/2`）只覆盖修订前计划 `09432f8f620d705e7908803844ad19873390378eb2093b126f84d313bf781c23` 与评审记录里的八个目标文件哈希，不覆盖 `2026-12-17 02:58:00 UTC` `P2-01..P2-02` 闭环修订。`FIX-04` 第二次卡级 ER-05 r2 的两行（OpenCode `PASS` `0/0/0`、Hermes `PASS` `0/0/0`）只覆盖 bump 前计划 `663d1b741c1ede9f8989cdd9db3b46e6f21077f3432ec786ba79b228c519053e` 与评审记录里的八个目标文件哈希，不覆盖 `2026-12-17 03:06:00 UTC` `0.1.40` C.1–C.6 修订，也不覆盖 `0.1.40` 版本号。

## 非目标与延后项

| ID | 延后内容 | 原因 | 重启条件 | 承接位置 |
|---|---|---|---|---|
| DEFER-RC-01 | IPC 版本提升，使事件帧可以携带非秘密的资源 id | 现有 `detail` 恒为 `[REDACTED]`，加字段会破坏旧解码器 | 有计划同时给出版本窗口和旧客户端行为 | `plan-long.md` 的后续 IPC 计划 |
| DEFER-RC-02 | `MW-04`、`MW-05`、`MW-06`、`MW-07` 的真实后端与网络 | 本计划只有假后端 | `DEP-RC-04` 的接收计划开工 | `plan-long.md` |
| DEFER-RC-03 | `MW-02` 镜像拉取 | 依赖本计划的预算函数，但拉取本身不是本计划 | `BD-03` 完成且 `DEP-RC-03` 被接收 | `plan-long.md` MW-02 |
| DEFER-RC-04 | `DC-01` Compose 解析与合并 | 本计划只提供文档预算，不建服务模型 | `BD-03` 完成且接收计划开工 | `plan-long.md` DC-01 |
| DEFER-RC-05 | GUI 实现 | 本计划不选定框架 | `DEP-RC-05` 的 ADR 选定一个栈 | `plan-long.md` UI-02 及以后 |
| DEFER-RC-06 | GPUI、Tauri、Iced 的三端安装包体积与空闲 RSS | spike 时限内不做可运行原型 | GUI ADR 允许原型预算 | 该 ADR 所在计划 |

## 完成判据

- [ ] 审计表 25 行都达标，无未登记的 L 卡，无合并发布
- [ ] 全部 25 张任务卡均为 `Lifecycle=done` 且 `Acceptance=complete`
- [ ] 各卡 `Verification` 已写入本文件，并标明 `[local:macos]` 或文档断言
- [ ] 全量收口门在 `HO-01` 的树上执行过：`cargo +nightly fmt --all --check`、`cargo clippy --all-targets --all-features -- -D warnings`、`source .env.test && cargo nextest run --all --no-fail-fast --retries 2`。三端覆盖来自该树的 `ci.yml`
- [ ] 全量暴露的失败已前滚修复并重跑至全绿，或带基线复现证据登记为 `FIX-*` 或 `DEFER-*`
- [ ] 错误码、架构、IPC 事件名称、测试索引已按各卡写集更新
- [ ] 每张 `implementation` 卡的 `Rollback mode` 是 `immutable-release`：已发布的 tag 与 GitHub Release 保留，恢复方式是下一补丁。`GS-01` 与 `HO-01` 是 `revert`。没有状态迁移要另证
- [ ] OpenCode 与 Hermes 的最终计划级审查为 `PASS`。每张实现卡还有自己的 ER-05 `PASS`
- [ ] `0.1.20` 至 `0.1.42` 均已按 ER-08 发布。`GS-01` 与 `HO-01` 为 `no-release`
- [ ] 提交满足 ER-07 的签名头与 DCO。暂存是逐文件的
- [ ] 修订历史包含成稿后的规范性变更
- [ ] 没有新建证据文件
- [ ] `plan-status.md` 与 `plan-long.md` 已反映 `HO-01` 的九条断言

## 实施证据汇总

`RT-12` 本地验收见该卡 `Current evidence`（`2026-12-15 06:42:31 UTC`，`runtime_category` 1/1 PASS，当时版本 `0.1.19`）。卡级 ER-05 已由仓库外 OpenCode 与 Hermes `VERDICT: PASS` 满足，范围见评审记录，不覆盖本修订。`2026-12-15 07:01:13 UTC` 写入 C 组 ④ 至 ⑥：fmt 与 clippy exit 0，全量 99/99 PASS（run `f61c7f88-8a42-4a78-8533-be7beb2b71cd`），release 构建与隔离安装冒烟均为 `0.1.20`。C 组 ⑦ 已提交。推送与 Release 已完成，远端 `85356e2d501486a4785398e51781b048abfc692ae2c8db4410676290af309459`。`2026-12-15 07:26:23 UTC` 写入 D 组：`ci.yml` `49484339299` 与 `release.yml` `49484783655` 均为 success。`RT-12` 改为 `done` / `complete`。`RT-01` 本地验收见该卡 `Current evidence`（`2026-12-15 07:10:29 UTC`，`runtime_caps` 3/3 PASS，run `a8fbe0d3-3d59-4a6d-8a04-92d014761a4e`）。卡级 ER-05 r2 已由仓库外 `VERDICT: PASS` 满足，范围见评审记录，不覆盖本修订，也不覆盖 `0.1.21`。本修订把版本改为 `0.1.21`。`2026-12-15 07:30:26 UTC` 写入 C 组 ④ 至 ⑥：fmt 与 clippy exit 0，全量 102/102 PASS（run `1df79699-7a64-4b20-a33b-3b350f38387b`），release 构建与隔离安装冒烟均为 `0.1.21`。本提交执行 C 组 ⑦。⑧⑨ 尚未写入。`RT-01` 仍是 `in-progress` / `locally-accepted`。`2026-12-15 07:43:26 UTC`：`v0.1.21` 已推送并创建 Release，`ci.yml` `49488758241` 与 `release.yml` `49489302119` 均为 success，`headSha` `6bf69dffdfe98b13679302c624b58751ad2cb1069026a28aeeefc6415863c402`。`2026-12-15 07:43:26 UTC` 时逐作业编号尚未写入 `RT-01` 卡，因此当时不改为 `done`。`2026-12-15 07:48:09 UTC` 写入该卡，`RT-01` 改为 `done` / `complete`。`RT-02` 本地验收见该卡（`runtime_lifecycle` 5/5 PASS，run `79da3dd5-953c-4cc0-9354-3d57030e3525`）。卡级 ER-05 已由仓库外 `VERDICT: PASS` 满足，范围见评审记录，不覆盖本修订，也不覆盖 `0.1.22`。本修订把版本改为 `0.1.22`。C 组 ① 在 bump 前、版本仍是 `0.1.21` 时 4/4 PASS，run `57ae862b-98da-49a8-97b7-b41959c401c1`。fmt 与 clippy 在 `2026-12-15 07:48:11 UTC` exit 0。`2026-12-15 07:55:11 UTC` 写入 C 组 ④ 至 ⑥：全量 107/107 PASS（run `ce94a6b3-0bf2-4713-bf7a-884ed32660a9`），release 构建与隔离安装冒烟均为 `0.1.22`。本提交执行 C 组 ⑦。⑧⑨ 与 `RT-02` 的 D 组尚未写入。`RT-02` 仍是 `in-progress` / `locally-accepted`。其余 16 张卡为 `pending`。验收计数写回该卡，不另建文件。`2026-12-15 08:11:28 UTC`：`RT-03` 本地验收见该卡，`runtime_exec` 4/4 PASS，run `b84e50ef-c257-4322-b66b-0552633a3943`。版本仍是 `0.1.22`。`v0.1.22` Release 已创建，逐作业 D 组尚未写入，所以 `RT-02` 仍是 `in-progress` / `locally-accepted`。`RT-03` 为 `in-progress` / `locally-accepted`。上一句的其余 16 张卡属于 `2026-12-15 07:55:11 UTC` 的计数。其余 15 张卡为 `pending`。不开始 `RT-04`。验收计数写回该卡，不另建文件。`2026-12-15 11:22:46 UTC`：`RT-02` 的 D 组已写入该卡，`RT-02` 改为 `done` / `complete`。`RT-03` 卡级 ER-05 见评审记录，不覆盖本修订，也不覆盖 `0.1.23`。本修订把版本改为 `0.1.23`。C 组 ① 在 bump 前、版本仍是 `0.1.22` 时 4/4 PASS，run `25f0518a-444f-4e23-80d1-65fefc6df292`。上一句的其余 15 张卡把 `RT-02` 算作 `in-progress`。`RT-12`、`RT-01`、`RT-02` 为 `done` / `complete`。`RT-03` 仍是 `in-progress` / `locally-accepted`。其余 15 张卡为 `pending`。`2026-12-15 11:29:09 UTC` 写入 C 组 ④ 至 ⑥：fmt 与 clippy exit 0，全量 111/111 PASS（2 slow，run `a8ea64ff-8b9d-41c8-af3a-3d5484dcae46`），release 构建与隔离安装冒烟均为 `0.1.23`。本提交执行 C 组 ⑦。⑧⑨ 与 `RT-03` 的 D 组尚未写入。不开始 `RT-04`。验收计数写回该卡，不另建文件。`2026-12-15 11:43:38 UTC`：`RT-04` 本地验收见该卡，`runtime_pty` 5/5 PASS，run `982d130b-5870-4e26-a153-ac77aa14a9d4`。版本仍是 `0.1.23`。不 bump。`v0.1.23` Release 已创建，逐作业 D 组尚未写入，所以 `RT-03` 仍是 `in-progress` / `locally-accepted`。`RT-04` 为 `in-progress` / `locally-accepted`。上一句的其余 15 张卡把 `RT-04` 算作 `pending`。其余 14 张卡为 `pending`。不开始 `RT-05`。验收计数写回该卡，不另建文件。`2026-12-15 14:59:27 UTC`：`RT-03` 的 D 组已写入该卡，`RT-03` 改为 `done` / `complete`。`RT-04` 卡级 ER-05 见评审记录，不覆盖本修订，也不覆盖 `0.1.24`。本修订把版本改为 `0.1.24`。C 组 ① 在 bump 前、版本仍是 `0.1.23` 时 4/4 PASS，run `9c2e4eaa-373f-401a-83d0-18157b9b2526`。上一句的其余 14 张卡把 `RT-03` 算作 `in-progress`。`RT-12`、`RT-01`、`RT-02`、`RT-03` 为 `done` / `complete`。`RT-04` 仍是 `in-progress` / `locally-accepted`。其余 14 张卡为 `pending`。`2026-12-15 15:01:24 UTC` 写入 C 组 ④ 至 ⑥：`cargo +nightly fmt --all --check` 在 `2026-12-15 15:00:09 UTC` exit 0。`cargo clippy --all-targets --all-features -- -D warnings` 在 `2026-12-15 15:00:12 UTC` exit 0。`source .env.test && cargo nextest run --all --no-fail-fast --retries 2` 在 `2026-12-15 15:01:23 UTC` 为 116/116 PASS（2 slow），run `25a9dd01-d213-4ea0-8482-98d12ad64b00`。`cargo build --release` 在 `2026-12-15 15:01:23 UTC` exit 0。隔离安装的 `midway --version` 为 `midway 0.1.24`，`version --json` 的 `data.version` 为 `"0.1.24"`。本提交执行 C 组 ⑦。⑧⑨ 与 `RT-04` 的 D 组尚未写入。不开始 `RT-05`。验收计数写回该卡，不另建文件。`2026-12-16 01:46:28 UTC`：`RT-04` 的 D 组已写入该卡，`ci.yml` `49570922676` 8/8 与 `release.yml` `49571427760` 6/6 均为 success，`headSha` `9cfef7ca8c1a95edd5d9f416bcb28da797406ccd92596dc01777a31f397e5142`，`RT-04` 改为 `done` / `complete`。`RT-05` 本地验收见该卡，`runtime_mount` 5/5 PASS（run `1bea8bc6-c7db-4cef-aae7-b9510108e8d6`），`error_catalog` 6/6 PASS（run `0235a0c9-8a2b-465a-adb8-8cf3dd08deeb`），零命中守卫输出 `OK: zero hits`，`fmt` 与 `clippy` exit 0。`RT-12`、`RT-01`、`RT-02`、`RT-03`、`RT-04` 为 `done` / `complete`，`RT-05` 为 `in-progress` / `locally-accepted`，其余 13 张卡为 `pending`。版本仍是 `0.1.24`，不 bump，不开始 `RT-06`。验收计数写回该卡，不另建文件。`2026-12-16 01:58:40 UTC`：`RT-05` 卡级 ER-05 见评审记录，不覆盖本修订，也不覆盖 `0.1.25`。C 组 ① 在 bump 前、版本仍是 `0.1.24` 时 4/4 PASS（run `303b0a29-c265-451a-85f1-4b72c3835e38`）。本修订把版本改为 `0.1.25`，写入 C 组 ④ 至 ⑥：fmt（`01:57:01 UTC`）与 clippy（`01:57:02 UTC`）exit 0，全量 121/121 PASS（2 slow，run `de81e348-9f77-49a6-9a0b-595dad14adf2`，`01:58:17 UTC`），release 构建（`01:58:17 UTC`）与隔离安装冒烟（`01:58:19 UTC`）均为 `0.1.25`。本提交执行 C 组 ⑦，⑧⑨ 与 `RT-05` 的 D 组尚未写入。`RT-05` 保持 `in-progress` / `locally-accepted`，其余 13 张卡为 `pending`，不开始 `RT-06`。验收计数写回该卡，不另建文件。`2026-12-16 02:11:40 UTC`：`RT-05` 的 D 组已写入该卡（`ci.yml` `49697807984` 8/8 与 `release.yml` `49698257896` 6/6 均为 success，`headSha` `9ea556dfab2de2ad5d34950d14447fb72d3b4d1da2372108e5520e8c2ed8462f`，`v0.1.25` `publishedAt` `2026-12-16T02:04:29Z`），`RT-05` 改为 `done` / `complete`。`RT-06` 本地验收见该卡：`runtime_port` 4/4 PASS（run `905abf6e-091f-411c-9430-3982275583bc`），`error_catalog` 6/6 PASS（run `9858952a-65a2-4182-9633-40a5df8c9f87`），零命中守卫输出 `OK: zero hits`，`fmt` 与 `clippy` exit 0。`RT-12` 至 `RT-05` 共 6 张卡为 `done` / `complete`，`RT-06` 为 `in-progress` / `locally-accepted`，其余 12 张卡为 `pending`。工作区版本仍是 `0.1.25`，不 bump，不开始 `RT-07`。验收计数写回该卡，不另建文件。`2026-12-16 02:25:06 UTC`：`RT-06` 卡级 ER-05 见评审记录，不覆盖本修订，也不覆盖 `0.1.26`。C 组 ① 在 bump 前、版本仍是 `0.1.25` 时 4/4 PASS（`02:23:20 UTC`，run `3f3c0ad8-5831-49de-9f67-349c6152d869`）。本修订把版本改为 `0.1.26`，`cargo build`（`02:23:38 UTC`）刷新 `Cargo.lock`，写入 C 组 ④ 至 ⑥：fmt（`02:23:38 UTC`）与 clippy（`02:23:40 UTC`）exit 0，全量 125/125 PASS（2 slow，run `de755495-1644-48e9-87fb-796f983bc466`，`02:24:51 UTC`），release 构建（`02:24:51 UTC`）与隔离安装冒烟（`02:24:52 UTC`）均为 `0.1.26`。本提交执行 C 组 ⑦，⑧⑨ 与 `RT-06` 的 D 组尚未写入。`RT-06` 保持 `in-progress` / `locally-accepted`，其余 12 张卡为 `pending`，不开始 `RT-07`。验收计数写回该卡，不另建文件。`2026-12-16 02:32:09 UTC`：`RT-06` 的 D 组已写入该卡（`ci.yml` `49701678587` 8/8 与 `release.yml` `49701805375` 6/6 均为 success，`headSha` `cd9b5f6be7cde41964254f185285cec04864f630c89bea5f1749316673c888ad`，`v0.1.26` `publishedAt` `2026-12-16T02:28:20Z`），`RT-06` 改为 `done` / `complete`。`RT-07` 本地验收见该卡：`runtime_network` 4/4 PASS（`02:31:44 UTC`，run `dc34594f-7c15-4e25-bb10-ddbce0e1322b`），`error_catalog` 6/6 PASS（run `075c7483-a8f7-4c17-b927-7489af789805`），零命中守卫输出 `OK: zero hits`，`fmt` 与 `clippy` exit 0。`RT-12` 至 `RT-06` 共 7 张卡为 `done` / `complete`，`RT-07` 为 `in-progress` / `locally-accepted`，其余 11 张卡为 `pending`。工作区版本仍是 `0.1.26`，不 bump，不开始 `RT-08`。验收计数写回该卡，不另建文件。`2026-12-16 02:46:34 UTC`：`RT-07` 卡级 ER-05 见评审记录，不覆盖本修订，也不覆盖 `0.1.27`。C 组 ① 在 bump 前、版本仍是 `0.1.26` 时 4/4 PASS（`02:44:32 UTC`，run `e1f38a04-a91f-4898-82c6-66ce39962b15`）。本修订把版本改为 `0.1.27`，`cargo build`（`02:44:58 UTC`）刷新 `Cargo.lock`，写入 C 组 ④ 至 ⑥：fmt（`02:44:58 UTC`）与 clippy（`02:45:02 UTC`）exit 0，全量 129/129 PASS（2 slow，run `24b22446-41d0-4c56-8148-a977a1182719`，`02:46:20 UTC`），release 构建（`02:46:20 UTC`）与隔离安装冒烟（`02:46:23 UTC`）均为 `0.1.27`。本提交执行 C 组 ⑦，⑧⑨ 与 `RT-07` 的 D 组尚未写入。`RT-07` 保持 `in-progress` / `locally-accepted`，其余 11 张卡为 `pending`，不开始 `RT-08`。验收计数写回该卡，不另建文件。`2026-12-16 02:55:57 UTC`：`RT-07` 的 D 组已写入该卡（`ci.yml` `49704564824` 8/8 与 `release.yml` `49704816543` 6/6 均为 success，`headSha` `84128290c09ccb92add48bc12bd15ab2ed4a9b15a35cfd57fd07da4c67d43800`，`v0.1.27` `publishedAt` `2026-12-16T02:49:36Z`），`RT-07` 改为 `done` / `complete`。`RT-08` 本地验收见该卡：`runtime_logs` 4/4 PASS（`02:54:06 UTC`，run `b668798e-0007-4b2e-b0f3-f5668d519d41`），`error_catalog` 6/6 PASS（run `e6f6b908-4e62-461b-a689-18d5b21fc4b4`），零命中守卫输出 `OK: zero hits`，源码无禁止构造检查输出 `OK: zero forbidden constructs in core/runtime src`，`fmt` 与 `clippy` exit 0。`RT-12` 至 `RT-07` 共 8 张卡为 `done` / `complete`，`RT-08` 为 `in-progress` / `locally-accepted`，其余 10 张卡为 `pending`。工作区版本仍是 `0.1.27`，不 bump，不开始 `RT-09`。验收计数写回该卡，不另建文件。`2026-12-16 03:15:25 UTC`：`RT-08` 卡级 ER-05 r1 结果已写入评审记录（Hermes r1 `PASS` 0/0/0，OpenCode r1 第 10 节 3 条 P2 与首行 PASS 矛盾、按 `FAIL` 处置）；修订关闭 P2（`plan-status.md:5/29` 与 `plan-long.md:330` 段首同步为 `8/1/10` 与 `0.1.27`，`OK: zero forbidden constructs in core/runtime src` 原文与 `事实基线` `尚无 MW-RT-012` 补齐），工作区版本仍是 `0.1.27`，等待 `RT-08` ER-05 r2 双审，不开始 `RT-09`。`2026-12-16 03:30:28 UTC`：`RT-08` 卡级 ER-05 r2 见评审记录，不覆盖本修订，也不覆盖 `0.1.28`。C 组 ① 在 bump 前、版本仍是 `0.1.27` 时 4/4 PASS（`03:28:40 UTC`，run `57c78560-1334-43fb-951b-74068f37b4e3`）。本修订把版本改为 `0.1.28`，`cargo build`（`03:29:00 UTC`）刷新 `Cargo.lock`，写入 C 组 ④ 至 ⑥：fmt（`03:29:00 UTC`）与 clippy（`03:29:04 UTC`）exit 0，全量 133/133 PASS（2 slow，run `ca65ae18-cabc-403d-8ffa-4213ca201703`，`03:30:24 UTC`），release 构建（`03:30:24 UTC`）与隔离安装冒烟（`03:30:28 UTC`）均为 `0.1.28`。本提交执行 C 组 ⑦，⑧⑨ 与 `RT-08` 的 D 组尚未写入。`RT-08` 保持 `in-progress` / `locally-accepted`，`RT-12` 至 `RT-07` 共 8 张卡为 `done` / `complete`，其余 10 张卡为 `pending`，不开始 `RT-09`。验收计数写回该卡，不另建文件。`2026-12-16 03:46:29 UTC`：`RT-08` 的 D 组已写入该卡（`ci.yml` `49710907096` 8/8 与 `release.yml` `49711037718` 6/6 均为 success，`headSha` `9dbfc2696f445083dc295a2c49194a547d7733b4ae659285035803584c985cc8`，`v0.1.28` `publishedAt` `2026-12-16T03:33:50Z`），`RT-08` 改为 `done` / `complete`。`RT-09` 本地验收见该卡：`runtime_stats` 2/2 PASS（`03:36:17 UTC`，run `36a1f46a-64d7-4cbe-ad00-5b1836c757e6`），零命中守卫输出 `OK: zero hits`，源码无禁止构造检查输出 `OK: zero forbidden constructs in core/runtime src`，`fmt` 与 `clippy` exit 0。`RT-12` 至 `RT-08` 共 9 张卡为 `done` / `complete`，`RT-09` 为 `in-progress` / `locally-accepted`，其余 9 张卡为 `pending`。工作区版本仍是 `0.1.28`，不 bump，不开始 `RT-10`。验收计数写回该卡，不另建文件。`2026-12-16 03:59:12 UTC`：`RT-09` 卡级 ER-05 r1 结果已写入评审记录（Hermes r1 `PASS` 0/0/0，OpenCode r1 `FAIL` 0/0/1 P2 指出 `plan-status.md:41` 将 `RT-08` C 组 ⑦–⑨ 误归入 `03:30:28 UTC`）；已将该行拆分为 `03:30:28 UTC` 完成 C 组 ①–⑥、随后于 `03:32:33 UTC` 提交与 `03:33:50 UTC` Release 完成 C 组 ⑦–⑨，工作区版本仍是 `0.1.28`，等待 `RT-09` ER-05 r2 双审，不开始 `RT-10`。`2026-12-16 04:20:51 UTC`：`RT-09` 卡级 ER-05 r2 见评审记录，不覆盖本修订，也不覆盖 `0.1.29`。C 组 ① 在 bump 前、版本仍是 `0.1.28` 时 4/4 PASS（`04:19:08 UTC`，run `bca25ac6-0507-4d2e-b0bc-da88c02fbdd0`）。本修订把版本改为 `0.1.29`，`cargo build`（`04:19:34 UTC`）刷新 `Cargo.lock`，写入 C 组 ④ 至 ⑥：fmt（`04:19:34 UTC`）与 clippy（`04:19:36 UTC`）exit 0，全量 135/135 PASS（2 slow，run `61bdc1dd-e818-4a32-b75d-b51c5a92a542`，`04:20:48 UTC`），release 构建（`04:20:48 UTC`）与隔离安装冒烟（`04:20:51 UTC`）均为 `0.1.29`。本提交执行 C 组 ⑦，⑧⑨ 与 `RT-09` 的 D 组尚未写入。`RT-09` 保持 `in-progress` / `locally-accepted`，`RT-12` 至 `RT-08` 共 9 张卡为 `done` / `complete`，其余 9 张卡为 `pending`，不开始 `RT-10`。验收计数写回该卡，不另建文件。`2026-12-16 04:31:36 UTC`：`RT-09` 的 D 组已写入该卡（`ci.yml` `49717778844` 8/8 与 `release.yml` `49717893871` 6/6 均为 success，`headSha` `bf9a2dacbc1fa1f09b2c17e0b2ef78997b23b4366976f5723c3f5b46aae679ce`，`v0.1.29` `publishedAt` `2026-12-16T04:23:49Z`），`RT-09` 改为 `done` / `complete`。`RT-10` 本地验收见该卡：`runtime_health` 3/3 PASS（`04:28:06 UTC`，run `6f5ff454-76a3-4c64-8e95-5f61524acccb`），零命中守卫输出 `OK: zero hits`，源码无禁止构造检查输出 `OK: zero forbidden constructs in core/runtime src`，`fmt` 与 `clippy` exit 0。`RT-12` 至 `RT-09` 共 10 张卡为 `done` / `complete`，`RT-10` 为 `in-progress` / `locally-accepted`，其余 8 张卡为 `pending`。工作区版本仍是 `0.1.29`，不 bump，不开始 `RT-11`。验收计数写回该卡，不另建文件。`2026-12-16 04:44:39 UTC`：`RT-10` 卡级 ER-05 见评审记录，不覆盖本修订，也不覆盖 `0.1.30`。C 组 ① 在 bump 前、版本仍是 `0.1.29` 时 4/4 PASS（`04:43:04 UTC`，run `86dd942c-3f65-4ef6-9da6-3f1d28e31571`）。本修订把版本改为 `0.1.30`，`cargo build`（`04:43:23 UTC`）刷新 `Cargo.lock`，写入 C 组 ④ 至 ⑥：fmt（`04:43:23 UTC`）与 clippy（`04:43:25 UTC`）exit 0，全量 138/138 PASS（2 slow，run `ac684ac7-a7bc-4fcd-aaf9-9c323df217a4`，`04:44:38 UTC`），release 构建（`04:44:38 UTC`）与隔离安装冒烟（`04:44:39 UTC`）均为 `0.1.30`。本提交执行 C 组 ⑦，⑧⑨ 与 `RT-10` 的 D 组尚未写入。`RT-10` 保持 `in-progress` / `locally-accepted`，`RT-12` 至 `RT-09` 共 10 张卡为 `done` / `complete`，其余 8 张卡为 `pending`，不开始 `RT-11`。验收计数写回该卡，不另建文件。`2026-12-16 04:51:20 UTC`：`RT-10` 的 D 组已写入该卡（`ci.yml` `49720891986` 8/8 与 `release.yml` `49721003556` 6/6 均为 success，`headSha` `58cdb5ac123ef6adf82f79e789d7915b0621efa7d88a69845773bcf7aab65471`，`v0.1.30` `publishedAt` `2026-12-16T04:47:00Z`），`RT-10` 改为 `done` / `complete`。`RT-11` 本地验收见该卡：`runtime_events` 3/3 PASS（`04:51:15 UTC`，run `bf14129c-902c-471f-b969-7b0302076c98`），`error_catalog` 6/6 PASS（`04:51:16 UTC`，run `e0377f71-2ef3-4bea-804b-7534001e6ff6`），零命中守卫输出 `OK: zero hits`，源码无禁止构造检查输出 `OK: zero forbidden constructs in core/runtime src`，`fmt` 与 `clippy` exit 0。当时（`06:01:07 UTC`）`RT-12` 至 `BD-02` 共 14 张卡曾为 `done` / `complete`，`BD-03` 曾为 `in-progress` / `verified`，其余 4 张卡为 `pending`；工作区版本已推进至 `0.1.34`（`2026-12-16 06:01:07 UTC` 完成 `BD-03` ER-05 双审 `PASS` 与 C 组 ①–⑥，全量 `159/159 PASS`）。`2026-12-16 06:11:00 UTC` 写入 `BD-03` C 组 ⑦–⑨（`v0.1.34` `publishedAt` `2026-12-16T06:02:56Z`，`LOCAL_SHA` = `REMOTE_SHA` = `7171bb68c70599ec2a22925efd5be1e3f475d3874b15f5cbb081dc97a4d43594`，C 组 ⑧ 清单 `entries=158`，两端 SHA-256 同为 `e8abfe73cffb603ad0eb6775117ee709043d88a8fd42b2f53032835c6e8b2709`）与 D 组（`ci.yml` `49731302182` 8/8、`release.yml` `49731427486` 6/6 全为 `success`），`BD-03` 改为 `done` / `complete`；同日完成 `LG-01` 本地验收并进入 `in-progress` / `locally-accepted`：`ledger_store` 4/4 PASS（run `68f47299-43a6-46ab-abdf-dc5bdbacf44b`），`ledger_store` + `error_catalog` 10/10 PASS（run `3f8f5f15-d380-4b3f-a02a-53649fc6f6bb`），`cargo +nightly fmt --all --check` 与 `cargo clippy --all-targets --all-features -- -D warnings` exit 0，源码无禁止构造检查输出 `OK: zero forbidden constructs in core/runtime src`，零命中守卫与未修改文件检查通过。当时（`06:11:00 UTC`）`RT-12` 至 `BD-03` 共 15 张卡曾为 `done` / `complete`，`LG-01` 曾为 `in-progress` / `locally-accepted`，其余 3 张卡为 `pending`，工作区版本曾是 `0.1.34`。`2026-12-16 06:31:20 UTC` 起工作区版本改为 `0.1.35`：`LG-01` 卡级 ER-05 见评审记录，不覆盖本修订，也不覆盖 `0.1.35`；C 组 ① 在 bump 前（`0.1.34`，`06:29:30 UTC`）`version_surface_sync` 4/4 PASS（run `b48e6e06-1dfa-44b6-8756-ba2b76282f18`）；② 版本 bump 至 `0.1.35`；③–⑥ `cargo build` 刷新 `Cargo.lock`、`fmt`（`06:29:48 UTC`）与 `clippy`（`06:29:51 UTC`）exit 0、全量 `163/163 PASS`（2 slow，run `02d7e6ed-5f2c-4103-94a7-d3fee874c763`，`06:31:06 UTC`）、`cargo build --release`（`06:31:06 UTC`）与隔离安装冒烟 `midway 0.1.35` / `"0.1.35"`（`06:31:08 UTC`）。本提交执行 C 组 ⑦，⑧⑨ 与 `LG-01` D 组尚未写入。当时（`06:31:20 UTC`）`RT-12` 至 `BD-03` 共 15 张卡曾为 `done` / `complete`，`LG-01` 曾为 `in-progress` / `verified`，其余 3 张卡为 `pending`。`2026-12-16 06:39:00 UTC` 写入 `LG-01` C 组 ⑦–⑨（`v0.1.35` `publishedAt` `2026-12-16T06:34:09Z`，`LOCAL_SHA` = `REMOTE_SHA` = `442b8d21981b0aca11b65b041c84a1888bcccbe7f3edd25db357058d75c27eef`，C 组 ⑧ 全量树清单 `entries=161`，两端 SHA-256 同为 `3c43e1e27fcb975b3ab6b38bee97bab67fe8a6d04b9fe4ae538883541a4f299b`）与 D 组（`ci.yml` `49735852334` 8/8、`release.yml` `49735986253` 6/6 全为 `success`），`LG-01` 改为 `done` / `complete`；同日完成 `LG-02` 本地验收并进入 `in-progress` / `locally-accepted`：`ledger_reconcile` 5/5 PASS（`06:38:29 UTC`，run `109d95ef-a445-46a3-942d-fbca4b261408`），`error_catalog` 6/6 PASS（`06:38:30 UTC`，run `823b5360-93f7-45bf-a4ea-02530c879d78`），源码无禁止构造检查输出 `OK: zero forbidden constructs in core/runtime src`，零命中守卫与 `DIFF_PROSE_CLEAN` 通过，`lib.rs` / `envelope/mod.rs` / `state/*` / `config/*` / `bounds/*` / `Cargo.toml` / `README.md` 未修改，`cargo +nightly fmt --all --check` 与 `cargo clippy --all-targets --all-features -- -D warnings` exit 0。当时（`06:39:00 UTC` / `06:54:00 UTC`）`RT-12` 至 `LG-01` 共 16 张卡曾为 `done` / `complete`，`LG-02` 曾为 `in-progress` / `locally-accepted`，其余 2 张卡为 `pending`，工作区版本曾是 `0.1.35`（`2026-12-16 06:54:00 UTC` 曾登记 `LG-02` ER-05 r1 意见并修订关闭全部 P2，等待 r2）。`2026-12-16 07:09:40 UTC` 起工作区版本改为 `0.1.36`：`LG-02` 卡级 ER-05 r2 见评审记录，不覆盖本修订，也不覆盖 `0.1.36`。C 组 ① 在 bump 前（`0.1.35`，`07:07:50 UTC`）`version_surface_sync` 4/4 PASS（run `f12e405c-2e31-404e-a672-e7f488e44c0a`）；② 版本 bump 至 `0.1.36`（`Cargo.toml:6`、`README.md:3/40/43/46`、`docs/development/architecture.md:32`）；③–⑥ `run_c3_c6.sh 0.1.36`（`07:08:06..07:09:29 UTC`）：`cargo build` 刷新 `Cargo.lock`、`cargo +nightly fmt --all --check`（`07:08:08 UTC`）与 `cargo clippy --all-targets --all-features -- -D warnings`（`07:08:11 UTC`）exit 0、全量 `source .env.test && cargo nextest run --all --no-fail-fast --retries 2` `168/168 PASS`（2 slow，run `d157b1ab-fab7-4703-8631-12798bef87d4`，`07:09:27 UTC`）、`cargo build --release`（`07:09:27 UTC`）与隔离安装冒烟 `midway 0.1.36` / `"0.1.36"`（`07:09:29 UTC`）。当时（`07:09:40 UTC`）`RT-12` 至 `LG-01` 共 16 张卡曾为 `done` / `complete`，`LG-02` 曾为 `in-progress` / `verified`，其余 2 张卡为 `pending`，工作区版本曾推进至 `0.1.36`（待 C 组 ⑦–⑨）。`2026-12-16 07:32:00 UTC` 写入 `LG-02` C 组 ⑦–⑨（`CommitDate` `2026-12-16 07:16:21 UTC`，`LOCAL_SHA` = `REMOTE_SHA` = `fc77f7a7dce03e01d0bdbc64990c692149f8255b108d6e423aed6379be0d4ad6`，C 组 ⑧ 清单 `entries=163`，两端 SHA-256 同为 `a402b998deffda0c88573a955031cfbb22cefbc8c8b7d135e924c28d81bbd622`，`v0.1.36` `publishedAt` `2026-12-16T07:18:42Z`）与 D 组（`ci.yml` `49742268080` 8/8 与 `release.yml` `49742563662` 6/6 全为 `success`），关闭 `LG-02` 为 `done` / `complete`；同日完成 `GS-01` 本地产出与验证并进入 `in-progress` / `locally-accepted`（新增 `docs/development/ui-01-spike.md` 138 行，含 `本计划不选定框架`、GPUI/Tauri/Iced 各 5 节与事件游标固定句、无三端实测数值，两项 `GS-01` Python 验收脚本均返回 `OK`，`libra status` 严格限 3 文件白名单、按 `GS-01` Verification #2 故意未改 `plan-long.md` 并将在 `HO-01` 同步）。当时（`GS-01` r2 报告落盘 Hermes mtime `07:52:41 UTC` 与 OpenCode mtime `07:53:34 UTC`、`CommitDate` `07:54:41 UTC`、CI 创建 `07:55:04 UTC`，原记账曾将 `07:55:00 UTC` 写为待推送并已更正）`GS-01` 曾为 `in-progress` / `verified`。`2026-12-16 08:06:00 UTC` 写入 `GS-01` C 组 ⑦–⑧（`CommitDate` `2026-12-16 07:54:41 UTC`，`LOCAL_SHA` = `REMOTE_SHA` = `4666e2305472d5f62cc41e8e87b96c3059bcbd158c1ef9c479eb88fcb71669ac`，C 组 ⑧ 清单 `entries=164`，两端 SHA-256 同为 `87e39bd1ece9e761c268add03ea3280afb7d4ec37f03c5427956079a04d5066e`，`no-release`）与 D 组（`ci.yml` `49748129528` 创建于 `07:55:04 UTC` 并取得 8/8 `success`），关闭 `GS-01` 为 `done` / `complete`；随后在 `08:06:00..08:30:31 UTC` 曾尝试 `HO-01` 并完成 `0.1.36` 树全量收口门实测（`168/168 PASS` `2 slow` run `e7db2d5d-3c75-4e38-9b56-117f849e4d6f`）。`2026-12-16 08:55:01 UTC`：`HO-01` ER-05 r2 中 Hermes 为 `VERDICT: PASS`（`0/0/0`），OpenCode 为 `VERDICT: FAIL`（`0/1/5`，指出 `P1-01` 缺失同步适配器 trait 与 `P2-01..P2-05`）；依 `ER-10` 暂将 `HO-01` 置为 `blocked / locally-accepted` 并恢复移交前能力/延后状态，按当时设计开出 `FIX-01` 并关闭 `P2-01/02/04/05`。`2026-12-16 09:21:00 UTC`：`FIX-01` ER-05 r1 中 OpenCode 为 `FAIL`（`0/1/0 P1-01`：外部后端无法公开构造 `ContainerId` 或读写/推进 `LogCursor`）、Hermes 为 `FAIL`（`0/0/4 P2-01..P2-04`）；依 `G-03`/`G-09` 自 `FIX-01` 拆出 `FIX-02`（`v0.1.37`，暂存原未提交 `FIX-01` 代码后于 `lifecycle/mod.rs:33-45` 公开 `ContainerId::from_raw`、`logs/mod.rs:170-185` 公开 `LogCursor` 位置读写原语、`tests/runtime_primitives.rs` `4/4 PASS` run `de460209-e036-493c-b8de-4984cda4eace`、`fmt`/`clippy` exit 0、`OK: zero hits`、`OK: zero forbidden constructs in core/runtime src`、`architecture.md:64` 与 `tests/INDEX.md:43` 已同步），`FIX-01` 顺延 `v0.1.38` 暂置 `blocked / 空`，`HO-01` 仍 `blocked / locally-accepted`，另在 `RT-11/BD-01..03` 彻底核明 `[profile.ci]` 重试口径（关闭 `P2-04`）。当时（`09:46:00 UTC`）共 22 张卡中 `RT-12` 至 `GS-01` 共 18 张卡为 `done` / `complete`，`FIX-02` 为 `in-progress` / `locally-accepted`，`FIX-01`、`FIX-03`、`HO-01` 共 3 张为 `blocked`，`0` 张 `pending`，当时版本 `0.1.36`（`runtime_log_cursor` 已重跑 `3/3 PASS` run `08ba9d1e-b804-4621-9cdf-4f4a5cd35b2b`；原 `09:46:00 UTC` 首跑 run `e8a81c54-7257-4c8a-9ef4-5c0cbf3b9c65` 亦为 `3/3 PASS`）。`2026-12-16 10:05:00 UTC`：登记 `FIX-02` r2 双审（OpenCode `FAIL 0/0/3`、Hermes `FAIL 0/0/4`）并依 `G-03`/`G-09` 拆为 23 卡关闭全部 P2：`### 成功定义` 改为 `0.1.20..0.1.36 -> GS-01 -> 0.1.37..0.1.40 -> HO-01`；`FIX-01`（`0.1.38`）改为核心 13 方法 `8/8` AC、`landing=2/3`；拆出 `FIX-04`（`0.1.39`）覆盖扩展 14 方法与 7 项能力位 `7/8` AC、`landing=2/2` 暂置 `blocked / 空`；`FIX-03`（`0.1.40`）改为严格不可分 `8/8` AC、`landing=1/1` 暂置 `blocked / 空`；`HO-01` row 1 补充 `HO-01 ER-05 r2` 行号且 `Granularity` 对齐 `GS-01,FIX-03`。当时（`10:05:00 UTC`）23 张卡中 18 张为 `done / complete`，`FIX-02` 为 `in-progress / locally-accepted`，`FIX-01`、`FIX-04`、`FIX-03`、`HO-01` 共 4 张为 `blocked`，工作区版本保持 `0.1.36`。`2026-12-16 10:25:00 UTC`：登记 `FIX-02` ER-05 r3 结果（OpenCode `FAIL 0/0/3` nextest run `77cd2d6d-7d24-4261-80ca-4b1e4fbb0de9` 3/3 PASS、Hermes `FAIL 0/0/3` nextest run `aa7aa088-7abe-46b5-a1a6-98706ea776ec` 3/3 PASS；双方确认 `FIX-02` 代码、8 条 AC 与文档均独立通过）；依 `G-03`/`G-09` 关闭 r3 `P2-01..P2-03` 并扩展为 25 卡严格单谓词链（`FIX-02` `0.1.37` → `FIX-01` `0.1.38` 核心 8 方法 `8/8`、`FIX-05` `0.1.39` `exec`/`*_with_sink` 5 方法 `8/8`、`FIX-04` `0.1.40` `pty`/`mount`/`port`/`network` 7 方法 `7/8`、`FIX-06` `0.1.41` `logs`/`stats`/`health` 7 方法 `7/8`、`FIX-03` `0.1.42` 保留 8 条已审 AC、`HO-01` `no-release`），同步更新 `FIX-02` `Out of scope` 至 `v0.1.42` 与本地验收、25 卡审计表、`HO-01` 评审行号（`:2501-2502`）与校验脚本。当时（`17:43:00 UTC`）曾保持 `0.1.37` 并闭环 `FIX-01` r2 P2：当时 25 张卡中 19 张为 `done / complete`，`FIX-01` 为 `in-progress / locally-accepted`，其余 5 张 `blocked`。此前（`2026-12-16 17:54:00 UTC`）曾将工作区版本改为 `0.1.38`：`FIX-01` 卡级 ER-05 r3 见评审记录，不覆盖当时修订，也不覆盖 `0.1.38`。C 组 ① 在 bump 前（`0.1.37`）`version_surface_sync` 4/4 PASS（run `6d026d9b-6bd7-49a7-b405-a74c7fbe1ec9`）；② `17:49:23 UTC` bump 至 `0.1.38`；③ `17:49:29 UTC` 刷新 `Cargo.lock`；④ `17:49:31..17:50:51 UTC` `fmt` 与 `clippy` exit 0、全量 `179/179 PASS`（2 slow，run `da3aff2c-a58c-4f62-9774-2d98f9628446`）；⑤ `17:50:51 UTC` `cargo build --release` exit 0；⑥ `17:50:51..17:50:52 UTC` 隔离安装冒烟 `midway 0.1.38` / `"0.1.38"`。`2026-12-17 02:11:44 UTC`：写入 `FIX-01` C.7–C.9（`CommitDate` `2026-12-16T17:55:19Z`，`LOCAL_SHA`=`REMOTE_SHA`=`4dc36d33792ff55dbcd59aa0170af2a7743d100c63c54384887b416c571d40c4`，清单 `entries=168` 两端 SHA-256 同为 `d9d642b04bfb1da9cbe2624582a20ab273f8794f7f9ceb9d63eadc0bbf8c0f6a`，`v0.1.38` `publishedAt` `2026-12-16T17:56:30Z`）与 D 组 14/14（`ci.yml` `49865244384` 8/8 与 `release.yml` `49865425397` 6/6 全为 `success`），关闭 `FIX-01` 为 `done / complete`；同日完成 `FIX-05` 同 Rex session 并行本地交付与验收：`runtime_adapter_exec_events` `8/8 PASS`（`02:11:15 UTC`，run `1d5ed4c9-6155-402e-aba9-21cedaaac2f7`）、`fmt`/`clippy` exit 0、`crates/midway-runtime/src/fake/mod.rs:1-453` 字节不变、`OK: zero hits`、`OK: zero forbidden constructs in core/runtime src`。当时（`2026-12-17 02:33:46 UTC`）曾将工作区版本改为 `0.1.39`：`FIX-05` 卡级 ER-05 r1 见评审记录，不覆盖当时修订，也不覆盖 `0.1.39`。C 组 ① 在 bump 前（`0.1.38`）`version_surface_sync` `4/4 PASS`（run `ae790d7b-ebeb-4876-9fbf-70ff258c8d27`）；② `02:32:10 UTC` bump 至 `0.1.39`；③ `02:32:19..02:32:20 UTC` 刷新 `Cargo.lock` 与 dev 构建 exit 0；④ `02:32:20..02:33:45 UTC` `fmt` 与 `clippy` exit 0、全量 `187/187 PASS`（2 slow，run `3f10dd74-afb9-44dc-b021-8199b6381794`）；⑤ `02:33:45 UTC` `cargo build --release` exit 0；⑥ `02:33:45..02:33:46 UTC` 隔离安装冒烟 `midway 0.1.39` / `"0.1.39"`。`2026-12-17 02:47:46 UTC`：写入 `FIX-05` C.7–C.9（`CommitDate` `2026-12-17T02:35:32Z`，`LOCAL_SHA`=`REMOTE_SHA`=`806f610e708474e7b1952fd154e39dd4cb05fa4bca55fdf9f6cdb7a9425c81de`，清单 `entries=169` 两端 SHA-256 同为 `b56dfcda554b35f974aac8b01b4a06437fb95cb2be7702d337b5dcef5a790417`，`v0.1.39` `publishedAt` `2026-12-17T02:36:49Z`）与 D 组 14/14（`ci.yml` `49960620852` 8/8 与 `release.yml` `49960752555` 6/6 全为 `success`），关闭 `FIX-05` 为 `done / complete`；同日完成 `FIX-04` 同 Rex session 并行本地交付与验收：`runtime_adapter_ext` `7/7 PASS`（`02:47:46 UTC`，run `f089d7ba-c23d-4c03-b58c-1376eb86178a`）、`fmt`/`clippy` exit 0、`crates/midway-runtime/src/fake/mod.rs:1-453` 字节不变、`OK: zero hits`、`OK: zero forbidden constructs in core/runtime src`。`2026-12-17 02:58:00 UTC`：闭环 `FIX-04` ER-05 r1 两份同源 `P2-01..P2-02`（`plan-status.md:41` 末尾旧写 `最新 FIX-01`、`adapter/mod.rs:85` doc 误写 `lexically`）。`2026-12-17 03:06:00 UTC` 起工作区版本改为 `0.1.40`：`FIX-04` 卡级 ER-05 r2 见评审记录，不覆盖本修订，也不覆盖 `0.1.40`。C 组 ① `03:03:16 UTC` 在 bump 前（`0.1.39`）`version_surface_sync` `4/4 PASS`（run `41631a25-d544-44d2-9eaa-c917df71241f`）；② `03:03:20 UTC` bump 至 `0.1.40`（`Cargo.toml:6`、`README.md:3/40/43/46`、`docs/development/architecture.md:32`）；③ `03:03:32..03:03:33 UTC` 刷新 `Cargo.lock` 与 dev 构建 exit 0；④ `03:03:33..03:04:55 UTC` `fmt` 与 `clippy` exit 0、全量 `194/194 PASS`（2 slow，run `19a12ec6-cd38-4569-8fe3-ace8d2b90b3e`）；⑤ `03:04:55..03:04:56 UTC` `cargo build --release` exit 0；⑥ `03:04:56..03:04:57 UTC` 隔离安装冒烟 `midway 0.1.40` / `"0.1.40"`。本提交执行 C 组 ⑦，⑧⑨ 与 `FIX-04` D 组尚未写入。当前 25 张卡中 `RT-12` 至 `FIX-05` 共 21 张为 `done` / `complete`，`FIX-04` 为 `in-progress` / `locally-accepted`，`FIX-06`、`FIX-03`、`HO-01` 共 3 张为 `blocked`，`0` 张 `pending`，工作区版本为 `0.1.40`，不开始 `FIX-06`。验收计数写回该卡，不另建文件。
