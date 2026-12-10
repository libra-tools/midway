# Midway 计划模板

本文是 `docs/development/plan/` 下新建计划的标准模板。新计划应复制本文件结构，替换 `<...>` 占位符，并删除不适用的说明性文字；强制章节不得删除，不适用时写 `N/A` 和原因。

Midway 是一个跨平台（Linux / macOS / Windows）的轻量容器管理工具，提供桌面 GUI，并支持 Docker Compose 文件格式。本模板约束的计划覆盖 Rust workspace、本地控制面（Daemon / IPC）、跨平台运行时适配器（Linux 原生、macOS microVM、Windows WSL2）、OCI 镜像与内容存储、Compose 引擎、CLI、桌面 GUI、打包分发与 CI。

**模板版本:** `v1.0`（`2026-12-10 06:14:41 UTC` 起正式生效；初版成稿 `2026-12-10 03:42:15 UTC`，经 OpenCode 与 Hermes R1–R5 双独立评审全数 `VERDICT: PASS`，并由维护者 Eli Ma 具名批准，详见「版本历史」；改编自 Libra `docs/development/plan/plan-template.md` `v2.16`，逐条对照结论见「与 Libra 模板（v2.16）的对照」）。

### 模板版本与迁移政策

- 生效日期当日及之后**新建**的计划必须整份符合本版模板。
- 本模板后续每次规范性修订都必须升版本号（`v1.1`、`v1.2`…，或破坏性修订升 `v2.0`），并在下方「版本历史」表追加一行：生效时间（`YYYY-MM-DD HH:MM:SS UTC`）、相对上一版的规范性变更、评审轮次与批准人。**不得覆盖、复用或回改已登记的版本号**；起草时若发现编号与已生效版本撞号，必须改用下一个未用编号，并在版本历史中如实登记更名经过。
- 生效日期之前成稿的计划（自 `v1.1` 起才可能出现）按**增量迁移**：只有本次被新增或做规范性修改的任务卡需要满足新版 `G-*` 与新增字段；未触碰的卡保持原样，不构成违规，也不要求整份回填。
- 存量计划整份迁移是一次独立的计划工作，必须单独立卡；不得作为其它任务的附带产物。
- 若某份存量计划因迁移成本暂时保留与新版冲突的口径（例如旧的门命令行、L/XL 卡），在该计划的「修订历史」登记一行例外与预期迁移时机即可。
- 放宽类修订（例如测试分层）不要求存量计划回填；收紧类修订自生效时间起适用于尚未执行的任务卡，已执行卡的历史命令、结果与提交保持事实原状，不倒改。
- 本模板的权威口径（ER-04 门、ER-07 提交签名、ER-13/ER-14 测试执行器）一旦在仓库根 `AGENTS.md` / `CLAUDE.md` 落地，二者必须与本模板同批同步；冲突时以本模板为准，并在同一变更中修正入口文件。截至 `v1.0`，仓库尚无 `AGENTS.md` / `CLAUDE.md`，由首个工程基座计划（`MW-01`）创建。

#### 版本历史

| 版本 | 生效时间 | 规范性变更 | 评审 / 批准 |
|---|---|---|---|
| `v1.0` | 批准生效 `2026-12-10 06:14:41 UTC`（初版成稿 `2026-12-10 03:42:15 UTC`） | 首版。以 Libra 计划模板 `v2.16` 为来源逐条改编：保留 `ER-01..ER-14`、`GC-01..GC-13`、`G-01..G-11` 的规范结构与 ID；将 Git 互操作、Libra 错误码、数据库迁移作用域、网站文档仓库与专有发布基础设施改写为 Midway 的 OCI / Compose / 跨平台运行时、`MW-*` 错误码、运行时与本地状态库隔离、GitHub Release 发布面；新增冷启动期（`MW-01` 之前）`no-release` 口径。 | 独立评审：OpenCode & Hermes R1–R5（R5 双审 `VERDICT: PASS`，0 P0/P1/P2）；维护者批准：Eli Ma（`2026-12-10 06:14:41 UTC`） |

### 与 Libra 模板（v2.16）的对照

本模板与 Libra 计划模板结构同源，但版本号独立演进、互不对应。对照对象（pin）：

- 仓库与 revision：`libra-tools/libra@37599334cccbcb637536839b7ac2460d8ec84f66`
- 文件：`docs/development/plan/plan-template.md`，模板版本 `v2.16`
- 文件 SHA-256：`f47c7d9bc6fb0954de4991b2f59a2c6d3530b590ee9c080dc6860510ad9ea7f9`
- 核对日期：`2026-12-10`

之后再次对照 Libra 更新版本时，在本表**追加**行并注明新的 pin，不改写既有行。下表是本模板中**唯一**允许出现 Libra 专有路径、计划名、错误码前缀与发布基础设施名称的位置；其余章节出现即视为改编泄漏，按 ER-05 记为 P1。

| Libra 条款 / 内容 | 处理 | Midway 落地与说明 |
|---|---|---|
| 文首「历史版本 v2.1～v2.15」逐版说明与迁移政策逐版条目 | 改写 | Midway 自 `v1.0` 起算，版本历史改为表格（「版本历史」）；Libra 的逐版迁移口径不继承，已吸收的规范内容直接成为 `v1.0` 正文 |
| v2.16 受限代码交付模式（`code-only`），及其具名范围 `plan-20261015.md`、`plan-20261025-qualification.md`、`GOV-LTR-CO-01` | 不采纳 | 仅对 Libra 具名计划生效；Midway 不存在 `code-only independent` / `code-only integration point` 边界取值，ER-04/05/08、G-07/08/10/11 中的 v2.16 限域文字全部删除 |
| v2.16 ER-07 对 `-S` / `--gpg-sign` 可用性的订正 | 采纳 | 见 ER-07；已用本机 `libra 0.30.767` 的 `libra commit --help` 复核（2026-12-10）：`-S, --gpg-sign[=<KEYID>]` 可用、KEYID 被忽略；`libra log` 不支持 `--show-signature`，无 `verify-commit` 子命令 |
| v2.1 每卡 `patch + 1`、`gh` 触发 `release.yml` 并上传 Cloudflare R2 / `download.libra.tools`；G-07a 废止批量推迟 bump | 采纳（适配） | 见 ER-08 与 G-07a。发布面改为 GitHub Release（`gh release create` / `v*` tag 触发 `.github/workflows/release.yml`，产物为跨平台二进制与安装包）；不使用 Cloudflare R2、D1、`download.libra.tools` 或任何 CDN 上传。新增**冷启动期**例外：`MW-01` 建立 `Cargo.toml` 与 `.github/workflows/release.yml` 之前，纯规划/文档卡显式声明 `Version increment = N/A`、`Release boundary = no-release`、D 门不适用 |
| v2.2 ER-13 测试执行分层、`Full-suite trigger` 字段、`T-1..T-6` | 采纳（适配） | 见 ER-13。`T-1` 跨切面表面改为 Midway 的 workspace 根 `Cargo.toml`、IPC/RPC 协议、`MW-*` 错误码、core 模型、状态库 schema、CI 与打包脚本；`T-4` 改为共享测试支撑（fake runtime、测试 support crate） |
| v2.3 ER-06a 命令与网站文档同步，相邻仓库 `../libra-backend/apps/tanstack-app/content/docs/` 与其 `cf` 分支、干净但超前 Git `cf` 的隔离克隆例外 | 部分采纳 | 只采纳「每卡必判定、逐文件登记文档影响、同卡同步」，见 ER-06a。Midway 没有独立网站仓库硬要求，`../libra-backend`、`cf` 分支前置与隔离克隆路径全部不采纳；若日后出现官网仓库，须由新版模板单独定义 |
| v2.4 GC-13 数据库迁移作用域与全局配置隔离（`Repository` / `GlobalConfig` / `SystemConfig` / `Derived`，`LIBRA_CONFIG_GLOBAL_DB` 等） | 改写 | 见 GC-13：改为「跨平台运行时与本地状态库迁移/隔离约束」——区分项目/Stack 状态与全局应用配置/镜像缓存；测试必须使用临时隔离根目录与隔离配置路径，禁止隐式读写宿主真实 Docker / OrbStack / Podman、用户 `~/.midway` 全局目录及运行中的容器/VM |
| v2.6、v2.7 双环境文件 nextest 全量执行器与 ER-14 | 采纳（适配） | 见 ER-13、ER-14。全量门为 `source .env.test && cargo nextest run --all --no-fail-fast --retries 2`；`.env.live-test` 不并入全量门，只服务于 live/gated 层（真实运行时、VM、registry）；`cargo test --all` 只作诊断 |
| v2.8 版本面集合以 `tests/compat/version_surface_sync.rs` / `compat_version_surface_sync` 为权威，三处版本面 `Cargo.toml`、`install.sh`、`install.ps1`；`web/`、`worker/` 在 0.23.x 拆除的历史说明 | 改写 | 见 ER-08：`Cargo.toml` 是唯一权威版本源；版本面集合随工作区演化扩展到跨平台安装器与打包清单，由 `MW-01` / `UI-05` 注册的版本面 parity 守卫 target 判定。`web/` / `worker/` 历史口径、`pnpm --dir web` 与 `pnpm --dir worker` 命令行与 `sql/publish/**` 行全部不采纳 |
| v2.9 ER-06/ER-06a 同卡必需文档门不计入 G-03；ER-07 对同一提交校验签名头与 DCO trailer | 采纳 | 见 G-03、ER-06、ER-07 |
| v2.10、v2.12 证据只写入计划文件，禁止 `evidence/`、`baseline/`、`scratch/` 等目录与独立证据文件 | 采纳 | 见「使用规则」。Libra 历史上的 `issues/577.md`、`issues/ci-baseline-20260920.md` 并入示例不继承 |
| v2.11 UTC 时钟时间 `YYYY-MM-DD HH:MM:SS UTC`、日期计划与 Issue 计划文件名 1～5 个小写单词后缀 | 采纳 | 见「使用规则」「修订历史」与 G-09；Midway 同时保留日期计划与 `issues/` Issue 计划两种形式 |
| v2.13 G-10 中 `no-release` 卡「不推送」的语义澄清 | 采纳 | 见 G-10：指不触发发布面推送（无 tag / artifact / `release.yml` 流水线），不禁止把该卡提交推送到 `main`。Libra 先例计划（`plan-20260924` ACF-09）不引用 |
| v2.14 终止链末端纯文档记账提交的 D 组证据补记协议 | 采纳 | 见「使用规则」：由下一次 `plan-status.md` 例行同步补记 SHA、run ID、结论与观察 UTC 时间；须执行前预登记 |
| 2026-08-06 与 v2.15 的 G-03 门族型验收 waiver（`implementation` / `migration` 卡） | 采纳 | 见「字段全局默认与例外」；Libra 已登记的 `EX-M2-01` 等具名先例不继承 |
| GC-03 Git 互操作与 Libra 扩展边界；`COMPATIBILITY.md` 四级 Git 兼容矩阵；Grit / Git 上游测试迁移 | 改写 / 不采纳 | GC-03 改为「OCI 与 Docker Compose 兼容及跨平台能力边界」，兼容矩阵为 `COMPOSE_COMPATIBILITY.md`（另含平台能力差异）。Git 兼容矩阵、Grit 与 Git 上游测试账本全部不采纳 |
| GC-04 稳定 `LBR-*` 错误码与 `docs/error-codes.md`；`--json` / `--machine` / 退出码分别验收 | 采纳（适配） | 见 GC-04：错误码前缀改为 `MW-*`（格式 `MW-<DOMAIN>-<NNN>`，与长期能力编号 `MW-<NN>` 区分）；验收面改为 `--json`、退出码、人读输出与 GUI 错误展示 |
| GC-08 / GC-09 / GC-10 中 HEAD、refs、index、worktree、SQLite、D1/R2、Agent session、SSE 等热路径与状态 | 改写 | 见 GC-08～GC-10：改为容器/Stack 状态库、镜像层与内容寻址存储、VM 磁盘与快照、网络资源分配、端口转发、PTY、日志流、指标采集与 GUI 渲染 |
| ER-04 A 组 `sql/migrations/**`、`sql/sqlite_*.sql`、`web/`、`worker/`、`install.sh` 行与 `base.yml` / `codeql.yml` 快照 | 改写 | 见 ER-04：A 组改为 Rust 单元/集成/bin、跨平台运行时与 VM 门、Compose 兼容门、GUI 组件/UI 门、状态库 schema 门、打包脚本与 CI workflow 行；workflow job 一律现场提取，不保存快照 |
| ER-05「Codex review」默认审查者与「Codex review log」章节名 | 改写 | 见 ER-05 与「Review log」：审查者由计划具名声明，须独立于实现者；不默认指定某一工具 |
| ER-07「`AGENTS.md` 同步入口（v2.16）」与 `src/command/commit.rs` 等源码行号 | 改写 | Midway 引用本机 Libra CLI 帮助事实而非 Libra 源码行号；`AGENTS.md` / `CLAUDE.md` 由 `MW-01` 创建后按「模板版本与迁移政策」同步 |
| ER-10 AI provider、MCP、R2/D1、release/download 服务错误 | 改写 | 见 ER-10：改为镜像 registry、GitHub API / Actions runner、VM 镜像与内核下载、代码签名/公证服务等 |
| GC-06 / 使用规则中 `tests/INDEX.md`、`tests/compat/*` 与 `Cargo.toml` `[[test]]` 注册 | 采纳（适配） | 见 GC-06：`tests/INDEX.md` 随第一个 `--test` target 由 `MW-01` 创建；跨平台与 feature-gated target 须注册平台条件 |
| `plan-long.md` 的 `LR-*` / `SB-*` / `UP-*` 编号 | 改写 | Midway 长期能力编号为 `MW-*`、`DC-*`、`UI-*`、`SB-*`（见 [`plan-long.md`](plan-long.md)） |
| `plan-status.md` 单一执行状况视图 | 采纳 | 见「使用规则」 |
| Libra 专有命令、计划与 CI 名称（`compat_matrix_alignment`、`network_remotes_test`、`LIBRA_*` 环境变量、`libra-ci-home` 等） | 不采纳 | 不出现在 Midway 正文；Midway 的 target 与环境变量名以本仓 `tests/INDEX.md` 与 `.env.test.example` 为准 |

## 使用规则

- 日期计划用于可执行的实现、迁移、发布或文档收敛任务，命名为 `plan-YYYYMMDD.md`，或 `plan-YYYYMMDD-<word>[-<word>]{0,4}.md`。`<word>` 是一个或多个小写英文字母（`[a-z]+`），词与词用单个 `-` 连接，共 1 至 5 个词，用来简短说明这份计划的内容。不带后缀的 `plan-YYYYMMDD.md` 仍然合法。同一日历日可以并存多份后缀不同的日期计划；后缀只作简述，不代替日期，也不使用大写、数字、下划线或空格；两份计划不得使用完全相同的文件名。
- Issue 计划放在 `docs/development/plan/issues/`，命名为 `<number>.md`，或 `<number>-<word>[-<word>]{0,4}.md`。`<number>` 是 `libra-tools/midway` GitHub Issue 的正整数；`<word>` 与日期计划相同，1 至 5 个。不带后缀的 `issues/<number>.md` 仍然合法。把本模板复制为 `docs/development/plan/issues/<number>[-<words>].md` 时，必须把同目录相对链接改为上一级：`plan-status.md` → `../plan-status.md`、`plan-long.md` → `../plan-long.md`（`plan-template.md` 同理），并在成稿前从 `issues/` 目录核验每个相对链接都能解析到现存文件。
- **更新时间（强制）：** 状态推进、`plan-status.md` 的当前快照，以及计划「修订历史」的每一新行，都记录这次写入时的 UTC 时钟时间，格式 `YYYY-MM-DD HH:MM:SS UTC`（24 小时制，精确到秒），便于多个 Agent 区分先后。已经写下的记录保持原样，不回改。
- **计划执行状况单一视图（强制）：** 计划目录下的 [`plan-status.md`](plan-status.md) 是全仓计划的单一执行状况视图，按任务卡粒度汇总每份计划的状态，并登记计划内延后决策/实施项（`DEFER-*`）与跨计划依赖（`DEP-*`）。**任何执行计划的 Agent 在完成或推进一张任务卡时，必须在同一变更中同步更新 `plan-status.md`**（状态、发布版本或 commit、`YYYY-MM-DD HH:MM:SS UTC`）；新建计划时必须在 `plan-status.md`「计划一览」登记一行，同时更新 [`plan-long.md`](plan-long.md)「日期与 Issue 计划索引」，并把本条更新义务写入新计划的「使用规则」或修订历史。`plan-status.md` 的「计划一览」表是跨计划状态的权威视图，冲突时以任务卡自身 `Lifecycle / Acceptance` 与 `plan-long.md`「日期与 Issue 计划索引」交叉核对。
- **证据只写入计划文件（强制）：** 执行、验收或评审计划时，不得新建证据文件，也不得新建证据文件夹。计划目录 `docs/development/plan/`（含 `issues/`）只承载计划正文、`plan-status.md`、`plan-long.md` 与 `plan-template.md`。禁止在计划目录内或仓库其它位置新建 `evidence/`、`baseline/`、`scratch/`、`*.review/` 等目录，也禁止新建 JUnit XML、逐文件 hash 清单、截图、日志摘录、录屏或其它证据文件。测试运行摘要与计数、SHA-256、run ID、C/D 组门结果、跨平台 CI 矩阵结果、安装包冒烟记录、基线与快照，全部写入**对应计划文件**的专门小节（「实施证据汇总」，或该卡的 `Current evidence` / `Verification`），并在该计划的修订历史登记。原始输出过长时，在计划文件内写成表格、计数或代码块。被忽略的 `target/` 下的本地构建/测试产物不入库，不属此列；`docs/` 下面向读者的产品与实现文档不是证据文件。仓库外已经存在的 GitHub Release asset、CI artifact URL 只在计划文件里引用，不另存一份文件。
  - **终止链末端提交例外：** 纯文档记账的最终登记提交，其 D 组门结果只能在推送后观察取得，允许不在该提交自身内登记（消除自引用循环）；其 SHA、run ID、结论与观察 UTC 时间由下一次 `plan-status.md` 例行同步补记——该补记即库内证据落点；补记搭车既有的例行同步提交，不为本计划专设新提交（若至下一工作日尚无例行同步，操作者以一笔明确的计划状态例行同步提交补记——该提交属 `plan-status.md` 维护，不属本计划终止链、不重启终止链）。采用该例外的计划须在执行前把该协议写入计划正文（预登记）；观察时运行尚未结束的，终止卡保持 `remote-pending`，不得把未结束的运行记成成功。
- 长期能力只进入 [`plan-long.md`](plan-long.md)（使用 `MW-*`、`DC-*`、`UI-*`、`SB-*` 编号）。日期计划可以链接长期能力编号，但不得把长期路线图复制成重复任务表。
- 每个计划必须以当前 checkout 的源码、测试、用户文档和兼容矩阵为事实基线。历史计划、截图、会议记录、竞品描述以及上游 `rk8s` 中已存在的代码都只能作为线索或复用来源，不能作为 Midway 已实现的证据。
- 每个任务卡必须能交给 Agent 独立执行：范围明确、依赖明确、文件落点明确、验收标准明确、验证命令明确。
- 每个任务卡必须满足「任务卡粒度规则」全部 `G-*` 条款：单一可独立恢复的行为轴、条目与规模在上限内、默认一张卡一个发布切片。粒度不合格的卡不得进入开工态，必须先拆分或合并。
- 涉及公开 CLI 命令、Compose 语义、Daemon/IPC 协议、配置、状态库 schema、错误码、镜像存储格式、网络与端口分配、宿主机挂载、权限或安全边界的计划，必须包含测试、文档、回滚和兼容处理；用户可见行为的文档处理必须遵守 ER-06a。
- 任何触及本地状态库 schema、镜像/内容存储布局、VM 磁盘格式、全局应用配置或运行时宿主资源的计划，必须遵守 GC-13：区分项目/Stack 状态与全局应用配置/镜像缓存，测试使用临时隔离根目录，不得隐式读写真实宿主运行时或用户全局目录。
- 测试成本按阶段分层（ER-13）：任务卡执行阶段默认只跑与本卡相关的 focused 测试，命中 ER-13 全量触发条件或另有特定要求时才跑全量；全部任务卡完成后必须跑一次全量收口门，并修复该次全量暴露的全部 Bug。
- 若计划使用外部项目或竞品作为参照（例如上游准备工作 `rk8s-dev/rk8s@<sha>`、OCI / Compose 规范、其它容器桌面工具），必须 pin 具体 revision、文件路径和核对日期；不得把浮动 `main` 当作规范。上游 `rk8s` 当前核对基线为 `rk8s-dev/rk8s@c862eea340b63aef22435614793cc668aa77b926`（核对日期 `2026-12-10`），计划引用更新 revision 时必须重新核对并登记。
- 新增或重命名 `--test` target 时必须更新 `tests/INDEX.md`；不在 Cargo 默认发现路径下的测试文件还必须在对应 crate 的 `Cargo.toml` 注册 `[[test]]`（未注册的文件根本不会运行），并标明平台条件与 feature gate（GC-06）。只改动既有用例时，仅当索引行的描述失真才更新。
- 生产代码不得新增未解释的 `unwrap()`、`expect()` 或 `panic!()`；如确属不可失败逻辑，必须有 `// INVARIANT:` 注释并在任务验收中说明（GC-11）。

### 规范性 ID 与术语

计划正文引用规范条款时一律用具体 ID（例如「按 G-03 拆卡」），不要用「上一节」「前面那条」或会随条款增删失效的范围表述。新增条款时必须同步下表。

| 前缀 | 含义 | 定义位置 |
|---|---|---|
| `ER-*` | 执行检查必备需求（开工、验收、发布、证据） | 「执行检查必备需求」 |
| `GC-*` | 全局工程约束（对全部任务生效） | 「全局工程约束」 |
| `G-*` | 任务卡粒度规则 | 「任务卡粒度规则」 |
| `T-*` | ER-13 全量测试触发条件 | ER-13 |
| `ADR-*` | 已决议设计决策（计划内惯例为 `ADR-<计划前缀>-NN`） | 「已决议设计决策」 |
| `GAP-*` | 事实基线缺口 | 「当前缺口」 |
| `DEP-*` | 依赖登记项（含跨计划与外部前置） | 「依赖登记表」 |
| `REL-*` | 发布分组（含家族卡窗口） | 「发布分组与并发窗口」 |
| `EX-*` | 白名单内的规则 waiver（需具名审批） | 「字段全局默认与例外」 |
| `FIX-*` | 执行期发现的越界修复卡（ER-10） | 对应 Phase 末尾 |
| `DEFER-*` | 延后项 | 「非目标与延后项」 |
| `M-*` | 里程碑（`M0`、`M1`… 亦可） | 「里程碑验收与回滚」 |

跨文档已存在、计划不得占用或改写的编号：

| 编号 | 归属 | 说明 |
|---|---|---|
| `MW-01..MW-07` | [`plan-long.md`](plan-long.md) A 类 | 核心架构、跨平台运行时与镜像引擎（长期能力编号，两位数字） |
| `DC-01..DC-03` | [`plan-long.md`](plan-long.md) B 类 | Docker Compose 兼容与多容器编排 |
| `UI-01..UI-05` | [`plan-long.md`](plan-long.md) C 类 | 跨平台桌面 GUI 与分发体验 |
| `SB-01..SB-03` | [`plan-long.md`](plan-long.md) 横切 | 工程安全与可靠性基线 |
| `MW-<DOMAIN>-<NNN>` | `docs/error-codes.md`（由 `MW-01` 创建） | 稳定错误码（例如 `MW-COMPOSE-001`）。与长期能力编号共用 `MW` 前缀，但必含大写域段与三位序号，二者不得混写 |

日期计划自有的任务前缀（如 `RT-*`、`CP-*`）不得与上表、`ER`、`GC`、`G`、`T` 冲突。

术语（全文统一，不要混用同义词）：

- **行为轴**：一个可独立恢复、对外语义自洽的变化方向（例如「Compose `depends_on` 条件等待」是一个轴，「Compose 健康检查探针执行」是另一个轴；「日志流协议版本协商」与「日志流背压阈值」也是两个轴）。
- **落点**：一个可枚举的代码或文档归属域，粒度为**一个具体目录**（如 `crates/midway-compose/src/merge/`、`crates/midway-runtime-macos/src/vm/`）或**一组同名文档**（如 `docs/commands/<cmd>.md` 及其语言副本）。仓库根、`crates/`、`src/`、`tests/`、`docs/` 这类顶层目录，以及「某个 crate 的 `src/` 整体」**不算**一个落点。
- **写集**：会被修改的文件/目录集合，分三类（G-10）——**实现写集 I**（每卡字段，决定能否并发）、**发布写集 R**（每卡字段，ER-08 版本面集合 + 由工具链刷新的 `Cargo.lock` + release artifact；不用于实现阶段的并发分组，但进入发布窗口后按 I–R / R–R 规则串行化）、**协调写集 C**（计划级，发布顺序与窗口记录，不进任务卡字段、不参与并发判定；「禁止多 Agent 并发发布」是 ER-12 的仓库级规则，不是 C 的状态）。
- **发布切片**：一次独立的 review + 验收 + **本卡版本 bump（默认 `patch + 1`）** + 提交 + 推送 + **`gh` 触发 GitHub Release（`release.yml`）**。冷启动期（ER-08）无发布面时，`no-release` 卡不构成发布切片。
- **focused 测试**：只覆盖本卡行为的测试集合 —— ER-04 A 组按本卡实际改动表面选出的命令，加上本卡 `Verification` 登记的指定用例。
- **全量测试**：`source .env.test && cargo nextest run --all --no-fail-fast --retries 2`（`--all` 覆盖整个 workspace；`--no-fail-fast` 保留完整失败集合；`--retries 2` 只按 nextest 报告的 retry/flake 语义记录，不得掩盖最终失败）。`cargo test --all` 仅用于诊断 nextest 自身问题，不能构成通过证据。若 GUI 技术栈（`UI-01` ADR）引入非 Cargo 构建的前端目录，其 `package.json` 中的 lint / test / build scripts 并入全量测试。fmt 与 clippy 是独立的静态门，不计入「测试」，任何会推送的卡都必须跑（ER-13）。
- **live/gated 测试**：依赖真实宿主运行时（Linux 原生容器、macOS microVM、Windows WSL2）、外部镜像 registry 或签名/公证服务的测试，必须以 Cargo feature 与环境变量双重门控，缺失前置时打印 `skipped (...)` 而不是失败；其环境由 `.env.live-test` 提供，不并入全量测试（ER-14）。
- **家族卡**：共用唯一发布点的一组子卡（G-08）。
- **恢复模式（字段名 `Rollback mode`）**：`revert` / `forward-only` / `compensating` / `immutable-release` 四种之一（G-01）。不可逆变更用后三种表达，不要求「一次 revert 撤销」。
- **平台集**：一张卡声称支持或改动的平台子集，取自 `linux` / `macos` / `windows`（GC-03）；跨平台行为必须逐平台登记验收归属（本地 A 组或 D 组 CI 矩阵）。

## 标题

`# <主题>计划（<YYYY-MM-DD>）`

## 文档职责

本文解决 `<问题/能力>`，目标是 `<可交付结果>`。

本文只规划任务，不宣称实现完成。落地时每个任务都必须先刷新源码锚点，再按任务卡验收。

### 适用范围

- `<包含的 CLI 命令 / Compose 子命令 / GUI 视图 / 用户工作流>`
- `<包含的 crate、Daemon/IPC 协议、状态库 schema、镜像存储或运行时后端>`
- `<包含的平台集（linux / macos / windows）>`
- `<包含的测试、文档、兼容矩阵或发布动作>`

### 非目标

- `<明确不做的能力>`
- `<延后到其它计划/ADR 或 plan-long.md 能力项的范围>`
- `<容易被误解但本计划不承诺的行为（例如某平台的性能对等、某 Compose 字段的完整语义）>`

### 成功定义

- `<用户或系统行为变化>`
- `<机器接口（CLI --json、IPC/事件流、错误码）或数据状态变化>`
- `<文档、测试、跨平台 CI、发布证据>`
- `<何时可标记计划完成>`

## 事实基线

> 所有行号和源码锚点必须在开工当天刷新。过期锚点只能作为历史线索。上游 `rk8s` 的代码只能作为「外部参照」或复用来源登记，不得填入 Midway 自身的「代码入口」列。

| 类别 | 当前事实 | 证据 |
|---|---|---|
| Workspace / crates | `<Cargo.toml [workspace] members；相关 crate 与 feature>` | `<Cargo.toml:line>` |
| 控制面 core 模型 | `<容器/Stack/镜像/网络/卷的单一事实源类型>` | `<crates/...:line>` |
| Daemon / IPC | `<本地 socket / named pipe / RPC 协议版本与消息>` | `<file:line>` |
| 运行时适配器 | `<linux 原生 / macOS microVM / Windows WSL2 后端与 trait 实现>` | `<file:line>` |
| 镜像与内容存储 | `<OCI 引用解析、层解包、内容寻址目录布局>` | `<file:line>` |
| Compose 引擎 | `<解析、合并、插值、依赖拓扑、生命周期状态机>` | `<file:line>` |
| 本地状态库 | `<状态库类型、schema 版本、所在路径角色（项目/Stack 或全局）>` | `<file:line>` |
| CLI 命令 | `<midway ...>` | `<file:line>` |
| JSON 输出与事件流 | `<--json schema、事件流消息、版本字段>` | `<file:line>` |
| 错误码 | `<MW-<DOMAIN>-<NNN>>` | `<docs/error-codes.md:line / 错误枚举 file:line>` |
| 桌面 GUI | `<视图、组件、与控制面的订阅方式>` | `<file:line>` |
| 打包与 CI | `<.github/workflows/*.yml job、打包脚本、版本面>` | `<file:line>` |
| 文档 | `<docs/...、COMPOSE_COMPATIBILITY.md>` | `<file:line>` |
| 测试 | `<tests/...、平台条件>` | `<target::test_fn>` |
| 外部参照 | `<rk8s-dev/rk8s@<sha> 的路径 / Compose Spec 版本 / OCI spec 版本>` | `<path + 核对日期>` |

### 当前缺口

| ID | 缺口 | 影响 | 证据 | 计划动作 |
|---|---|---|---|---|
| GAP-01 | `<问题>` | `<用户/平台/生产影响>` | `<file:line 或外部证据 repo@sha>` | `<任务 ID>` |

## 与其它计划的关系

| 计划/文档 | 关系 | 本计划处理 |
|---|---|---|
| [`plan-long.md`](plan-long.md) | `<关联 MW / DC / UI / SB 编号>` | `<链接、消费、更新状态或不触碰>` |
| [`plan-status.md`](plan-status.md) | 单一执行状况视图 | `<新建登记、逐卡同步>` |
| `plan-YYYYMMDD[-<words>].md` 或 `issues/<number>[-<words>].md` | `<前置/并行/替代/冲突>` | `<复用、不重做、迁移、关闭>` |
| `docs/...` | `<事实源或契约>` | `<同步方式>` |
| `rk8s-dev/rk8s@<sha>` | `<复用来源 / 行为参照 / 不引入>` | `<直接依赖、提取、改造或仅参照；对应 DEP-* / ADR-*>` |

## 评审结论与修订记录

计划成稿前必须从以下维度做一次自审；如果有阻断项，先修计划再开工。

| 维度 | 结论 | 修订动作 |
|---|---|---|
| 合理性 | `<目标是否值得做>` | `<调整>` |
| 可行性 | `<任务是否可拆、可交付；平台前置是否具备>` | `<调整>` |
| 任务卡粒度 | `<是否存在多轴卡、L/XL 卡、碎片卡、未登记的合并发布>` | `<按 G-* 拆分/合并/登记例外>` |
| 依赖与顺序 | `<DAG 是否无环、是否缺边、发布顺序是否可执行>` | `<调整>` |
| 完整性 | `<测试/文档/迁移/回滚是否齐全>` | `<调整>` |
| 安全性 | `<宿主挂载、IPC 权限、镜像校验、secret 脱敏、VM 隔离>` | `<调整>` |
| 功能正确性 | `<状态机、边界条件、错误路径>` | `<调整>` |
| 接口兼容 | `<CLI/--json/IPC/事件流/错误码/Compose 语义>` | `<调整>` |
| 跨平台一致性 | `<平台集声明、能力差异是否显式、CI 矩阵覆盖>` | `<调整>` |
| 数据流与控制流 | `<事务、幂等、并发、取消>` | `<调整>` |
| 性能与容量 | `<热路径、内存上界、UI 线程阻塞、空闲占用>` | `<调整>` |
| 可靠性与容错 | `<崩溃恢复、孤儿容器/VM/进程回收、资源释放>` | `<调整>` |
| 可维护性 | `<事实源、抽象边界、重复实现>` | `<调整>` |

### 修订历史

计划成稿后的每次规范性变更（任务卡拆分/合并、依赖调整、发布边界变化、决策反转）都必须在此登记一行，时间用 `YYYY-MM-DD HH:MM:SS UTC`；G-09 的拆分同步以本表为闭环凭证。

| 时间 | 触发 | 变更内容 | 原卡 → 新卡 | 受影响的引用 |
|---|---|---|---|---|
| `<YYYY-MM-DD HH:MM:SS UTC>` | `<自审 / review R<n> / 现状核对>` | `<做了什么规范性修改>` | `<TASK-ID> → <TASK-ID>, <TASK-ID>` | `<实施顺序、依赖登记表、REL-*、追溯表、测试矩阵、里程碑、风险表>` |

## 已决议设计决策

实现时若需偏离本节，必须先修改计划并说明原因，不得在代码中静默改语义。框架或后端选型（例如 GUI 技术栈、macOS 虚拟化引擎、Windows WSL2 策略）在未形成 `ADR-*` 之前不得在代码中事实锁定。

### ADR-<PREFIX>-01: <决策标题>

- **Status:** Accepted
- **Context:** `<为什么需要这个决策>`
- **Decision:** `<选定方案>`
- **Alternatives considered:** `<备选方案及拒绝理由>`
- **Platform impact:** `<对 linux / macos / windows 各自的影响与能力差异>`
- **Consequences:** `<带来的约束、风险、后续工作>`
- **Revisit when:** `<何时应重审>`

## 全局工程约束

以下约束对本文所有任务生效。任务条目不再逐条重复，违反任一项即视为任务未完成。

- **GC-01 现状核实前置:** 每个任务开工前重新核对计划、相关开发文档、用户文档、当前代码和测试，以及引用的上游 `rk8s` revision。如果已实现，则任务改为补测试、补文档、更新状态或关闭，不重复实现；上游已有实现不等于 Midway 已实现。
- **GC-02 单一事实源:** 容器/Stack 状态机、Compose 模型、IPC/RPC 消息 schema、`--json` 输出结构、错误码、权限策略、配置解析与共享 helper 必须有单一事实源。CLI、Daemon/RPC 服务端、Compose Engine、Desktop GUI 与测试 fixture 必须共享同一 core 模型与契约 crate，禁止各自复制类型、状态转移或错误映射；GUI 不得绕过控制面直接调用运行时后端。
- **GC-03 OCI 与 Docker Compose 兼容及跨平台能力边界:** 面向 Compose Spec、OCI Image / Distribution / Runtime 规范或 Docker CLI 习惯的表面，必须说明与规范/参照实现的一致点和有意差异，并同步 `COMPOSE_COMPATIBILITY.md`（按 `supported` / `partial` / `unsupported` / `intentionally-different` 分级，并逐平台标注）。跨平台能力差异必须显式声明：Linux 原生运行时、macOS 轻量 microVM、Windows WSL2 在文件共享语义、网络与端口转发、资源限制、性能特征上的差异，不得以「某平台暂不支持」静默降级或静默忽略 Compose 字段——未支持的字段必须产生可操作的警告或 `MW-*` 错误。Midway-only 扩展（不属于 Compose Spec / Docker CLI 的能力）必须说明替代工作流、用户影响和机器接口。
- **GC-04 输出与错误契约:** 用户可见错误使用稳定 `MW-<DOMAIN>-<NNN>` 错误码并同步 `docs/error-codes.md`；错误码一经发布不得改义或复用，删除走 deprecation。`--json` 输出（含 schema 版本字段）、事件流消息、进程退出码、人读输出与 GUI 错误展示（错误码、可操作提示、不泄露内部细节）必须分别验收。
- **GC-05 文档同步:** CLI 命令、Compose 行为或 GUI 公开行为变化必须同步对应用户文档（`docs/commands/<cmd>.md` 及其语言副本、Compose 用户文档、GUI 使用文档，具体信息架构以 `MW-01` 确立的 `docs/` 结构为准）、相关开发文档（`docs/development/**`）、`COMPOSE_COMPATIBILITY.md`、`docs/error-codes.md` 与测试索引。
- **GC-06 测试索引与跨平台/feature-gated 测试注册:** 新增或重命名 `--test` target 必须更新 `tests/INDEX.md`（随第一个 target 创建；格式：`target | 平台集 | feature/env gate | 一句话目的 | 相关源码`）；不在 Cargo 默认发现路径下的测试文件必须在对应 `Cargo.toml` 注册 `[[test]]`，需要 feature 的 target 写 `required-features`。平台限定用例必须以 `#[cfg(target_os = ...)]` 或运行时能力探测显式门控，并在 INDEX 中登记平台集；不得让某平台上的用例因编译排除而被误报为「已覆盖」。
- **GC-07 安全默认值:** 未满足下列前置时默认 fail-closed：宿主机路径挂载的规范化与允许根校验（拒绝 `..` 穿越与符号链接/junction 逃逸到允许根之外）、本地 Daemon / IPC / socket / named pipe 的同用户权限隔离（文件权限、对端凭据校验，禁止默认监听 TCP 或 world-writable socket）、镜像摘要校验（按 `Digest` 校验内容，签名校验启用后不得静默跳过）、Compose `environment` / `env_file` / `secrets` 及 registry 凭据在日志、`--json`、事件流、GUI 与错误消息中的脱敏。任何 fail-open 必须有显式用户选择、日志和测试。
- **GC-08 原子性与恢复:** 修改容器/Stack 状态库、镜像层解包与内容寻址存储、镜像引用索引、VM 磁盘与快照、网络资源分配（子网、IP、端口、DNS 记录）或发布状态时，必须定义事务边界、幂等键、崩溃窗口和回滚/前滚策略；解包与写入采用「临时位置 + 校验 + 原子 rename」，部分写入不得被读取为有效状态；重复执行同一 Compose `up` / `down` 必须幂等收敛。
- **GC-09 并发与资源生命周期:** 容器进程、microVM、端口转发、子进程（含 shim / guest agent）、文件挂载与共享、GUI PTY 会话、日志/事件订阅与后台任务必须有释放/恢复语义：正常关闭、取消、崩溃后重启都要清理或接管，禁止产生孤儿容器/VM/进程/端口占用；按 PID 回收资源前必须校验进程身份（启动时间或句柄）以防 PID 复用误杀。锁顺序、取消传播与超时必须写明。测试必须隔离，不得依赖宿主真实运行时或未隔离的全局状态（见 GC-13）。
- **GC-10 性能预算:** 容器/镜像/Stack 列表、日志流、指标采集、Compose 启动编排与 GUI 渲染热路径不得引入无界扫描、无界内存、N+1 IPC 调用或阻塞 UI 线程的同步 I/O；日志流与事件流必须有背压与内存上界（环形缓冲或分页），GUI 只渲染可见窗口。空闲态（无运行容器）Daemon/VM 的 CPU 与内存占用须有预算。需要时写出数据规模、平台与断言。
- **GC-11 生产 panic 禁止:** 生产路径不得新增裸 `unwrap()`、`expect()`、`panic!()`；必须用 `Result`、`anyhow::Context` 或领域错误返回可操作信息。确属不可失败逻辑时写 `// INVARIANT:` 注释并在任务验收中说明。解析外部输入（Compose YAML、镜像 manifest、tar 层、IPC 消息）必须有大小与深度上界，不得因恶意输入 panic 或无界分配。
- **GC-12 精确暂存:** 提交前只 `libra add <相关路径>`，不得使用 `libra commit -a` 或目录级大范围暂存。发现无关脏状态（例如仓库根未跟踪的 `.libraignore`）时保留并报告，不得清理、重置、暂存或混入提交。
- **GC-13 跨平台运行时与本地状态库迁移/隔离约束:** 任何触及本地状态库 schema、状态库 bootstrap、schema 兼容检查、镜像/内容存储布局、VM 磁盘格式或迁移 fixture 的计划与任务卡，都必须列出受影响的状态角色（至少从「项目/Stack 状态」「全局应用配置」「镜像与内容缓存」「VM 磁盘与运行时资产」中判定），以及每项迁移、bootstrap 与布局升级的作用域 allowlist；某一角色的迁移不得创建、写入或推进其它角色的 schema 版本，也不得在其存储中创建不属于该角色的表或目录。测试必须使用临时隔离根目录与隔离配置路径（以 `MW-01` 定义的环境变量覆盖，例如临时 `MIDWAY_HOME`、临时 HOME / XDG / `%APPDATA%`），以作用域守卫恢复原进程环境，并断言测试未触及隔离根之外的路径；任何测试或普通工具不得**隐式**读写真实宿主的 Docker / OrbStack / Podman 套接字与数据目录、用户 `~/.midway` 全局目录或平台等价位置，也不得操作宿主上正在运行的容器或 VM。需要真实运行时的用例归入 live/gated 层，只操作本用例创建并带唯一标签的资源，结束时清理。显式由用户确认的修复/迁移操作必须先只读分类、创建可验证的一致性备份，并以原子、可审计、fail-closed 的前滚步骤执行；禁止无备份覆盖、自动降级用户数据或通过路径猜测状态角色。

## 执行检查必备需求（强制）

任一要求未满足，对应任务不得标记完成。条目使用稳定 ID，正文引用时用 ID 而不是序号，便于后续插入条目而不破坏交叉引用。

1. **ER-01 开工前安全检查:** 运行 `libra status --short --branch`（`--branch` 才会输出 `## <branch>...<upstream>` 行），确认当前分支与计划指定分支一致、工作区脏状态、目标文件是否已有无关改动。若目标文件已有未确认用户改动，先报告并避免覆盖。已知的无关脏状态（例如未跟踪的 `.libraignore`）按 GC-12 保留。
2. **ER-02 先核对后实现:** 刷新本任务相关源码锚点、文档锚点、测试 target、CI workflow 与外部参照 revision（含 `rk8s-dev/rk8s@<sha>`、Compose Spec / OCI spec 版本），再决定实现、补测、补文档、关闭或降级。
3. **ER-03 粒度门禁:** 开工前按粒度规则 `G-*` 逐条复核本任务卡，并逐字段核对该卡的 `Granularity` 摘要行。若核对后发现范围已扩大（新增行为轴、新增平台、AC/Verification 超限、scope 升到 L、写集与其它在跑任务重叠），先修改计划拆卡再开工，不得在实现中静默扩张任务范围。
4. **ER-04 每卡验收门:** 门由 **A 表面 focused 门**（按实际改动的表面）+ **B 类型门**（按 `Task type`）+ **C 发布收口门**（覆盖要求对所有非延后卡生效，执行归属见下）+ **D 远端后置门**（有不可本地复现的 CI 语义时）四组组成，**所有适用行累加**，全部通过才算验收。权威口径分层：`cargo +nightly fmt --all --check` 与 `cargo clippy --all-targets --all-features -- -D warnings` 两门是**任何会推送的 Rust 改动**的完成契约，模板不得削弱、任何卡不得跳过；第三门 `source .env.test && cargo nextest run --all --no-fail-fast --retries 2` 在计划驱动的多任务卡工作中按 **ER-13** 分层执行 —— 执行阶段默认由本卡 A 组 focused 用例承担，只有命中 ER-13 全量触发条件的卡才在 C 组第 ④ 步跑全量，全部任务卡完成后由「完成判据」的全量收口门统一兜底并修复其暴露的 Bug。任务卡指定的 focused 用例用来证明本卡行为；在需要跑全量的卡上它是**附加**门，不是全量的替代品。权威口径变更时必须同批同步 `AGENTS.md` / `CLAUDE.md`（存在时）以及采用本模板当前版本的计划。

   **冷启动期口径:** 在 `MW-01` 建立 workspace 根 `Cargo.toml` 之前，仓库没有可执行的 Rust 门；此时只改文档的卡（`docs` / `audit` / `spike` / `handoff`）的 A 组为「只改文档 / 索引」行，fmt / clippy / nextest 在任务卡中写 `N/A（冷启动期：仓库尚无 Cargo.toml）`，C 组只执行 ⑦ 精确暂存与签名提交、⑧ 推送；ER-08 的冷启动例外同时生效。`MW-01` 落地后该口径自动失效，此后任何会推送的 Rust 改动都必须跑 fmt 与 clippy。

   **门不计入条目上限：** 本条列出的门是全局强制门，**不计入**任务卡 `Verification` 的 G-03 条目计数；`Verification` 只登记本卡特有的判据（指定用例、新增守卫、手工证据）。

   **两个正交状态字段（都在任务卡登记）:**
   - `Lifecycle`（执行生命周期）：`pending` | `in-progress` | `blocked`（ER-10 的越界故障置此值）| `done`。
   - `Acceptance`（验收状态）：空 | `locally-accepted` | `remote-pending`（仅当本卡有适用的 D 组远端后置门）| `complete`：
     - `locally-accepted` = 本卡适用的 **A 组 + B 组**门已过，但本卡的 **C 组覆盖**（自行执行或从承接卡继承，见下）尚未取得。此状态下**不得**对外报告「完成 / done」。
     - `remote-pending` = A/B 已过且**按下文「C 组覆盖与执行归属」表取得了本卡的 C 组覆盖**，但本卡适用或继承的 **D 组**远端后置门尚未全绿。此状态同样**不得**报告完成。C 组覆盖的判定按 `Release boundary` 区分：
       - 代码卡与发布点卡（`independent`、`batch-release child`、`batch-release point`、`family release point`，以及经继承取得覆盖的 `family child`）：C 组覆盖必须包含一次 C 组第 ④ 步收口测试门全绿的运行（按 ER-13 判定为全量或 fmt + clippy + 本卡 focused），其被测树状态包含本卡最终变更。
       - 单独推送的 `no-release` 卡（含冷启动期文档/计划卡）：不执行 C 组 ①～⑥ 与 ⑨，其 C 组覆盖 = A/B 已过 + ER-05 review PASS + C 组 ⑦～⑧ 已完成（精确暂存、签名与 DCO 提交、推送成功，并登记本地 Libra 提交 SHA 与远端 Git 提交 SHA，见 C 组 ⑧）。该推送触发了适用 D 组时进入 `remote-pending`；D 为 `N/A`（例如冷启动期无 workflow）时直接进入 `complete`。
       - 未单独推送的 `no-release` 卡：继承任务卡写明的承载点的 C 覆盖与 D 组。
     - `complete` = 本卡的 **A + B** 已过、按上一条取得了 **C 组覆盖**、且适用或继承的 **D 组**已全绿。无 D 时 C 覆盖到手即可 `complete`；有 D（含继承的 D）时必须先经 `remote-pending`。
     - 唯一状态转移路径：A/B 通过 → `locally-accepted` → ER-05 review PASS → 按「C 组覆盖与执行归属」表取得 C 组覆盖（代码/发布点卡含 C ④；单独推送的 `no-release` 卡为 C ⑦～⑧）→（无 D：`complete`；有 D：`remote-pending` → D 全绿 → `complete`）。
   - 两者独立取值：`blocked` 卡的 `Acceptance` 可以已是 `locally-accepted` 甚至 `complete`（例如变更已被门覆盖，但仍卡在外部前置）。`Lifecycle=done` 必须以 `Acceptance=complete` 为前提；`blocked` 必须先回到 `in-progress` 并完成剩余动作才能进入 `done`，**不允许**从 `blocked` 直接标 `done`。计划完成门另要求所有非延后任务都到 `done`（见「完成判据」）。`Granularity` 里的 `complete=yes` 是 G-02 的结构完整性判据，与本字段无关，不可混用。

   **C 组覆盖与执行归属（每张非延后卡都必须取得 C 覆盖，但不都自己执行）:**

   | `Release boundary` | C 组执行 | C 覆盖来源 | D 组 |
   |---|---|---|---|
   | `independent` | 自行执行完整 C 组（含 ER-08 bump 与 `gh` 发布） | `self` | 本卡适用的 D |
   | `family release point of REL-<n>` | 自行执行完整 C 组；按 ER-13 `T-2` 恒定跑全量 | `self` | 本卡适用的 D（覆盖全部子卡） |
   | `family child of REL-<n>` | 不 bump、不构建发布物；自跑 A 组 + fmt/clippy 并精确本地签名 + DCO 提交；家族发布点集成前**不得**单独推送 `main` | 家族唯一发布点（其收口测试门的被测树必须包含本子卡最终变更） | 继承发布点的 D |
   | `batch-release child of REL-<n>` | 与 `independent` 相同（自行执行完整 C 组，含本卡 bump 与发布；G-07a） | `self` | 本卡适用的 D |
   | `batch-release point of REL-<n>` | 只做聚合证据与窗口收口；不得替成员补做 bump | `self` | 本卡适用的 D |
   | `no-release`（`docs` / `audit` / `spike` / `handoff`） | 本卡不 bump；若本卡提交单独推送 `main`，自行执行 ⑦～⑧（登记本地 Libra 提交 SHA 与远端 Git 提交 SHA）并登记该推送触发的 CI；否则继承承载点 | `self`（单独推送时）或任务卡显式写明的承载发布点 / 计划收口点 ID，不得留空 | 本卡推送触发的 D，或继承承载点的 D |

   - 继承 D 组的卡同样要经过 `remote-pending`，直到被继承的 D 组证据全绿。
   - **不存在「用零命中守卫替代收口门」的通道**——零命中守卫只用于证明这类卡未改代码，不改变其在取得 C 覆盖前仍是 `locally-accepted` 的事实。

   门分四组，全部适用者累加：A/B/C 是本地可完成的门；D 只能在推送之后取得证据，因此**不阻塞** `locally-accepted` 与 ER-05 的 review 顺序。

   **A 表面 focused 门**（覆盖全部合法生产表面；`family child` 复用同一映射；每个实际改动的表面唯一命中一行，命中几行加几行）：

   | 实际改动的表面 | focused 门 |
   |---|---|
   | Rust 内部单元逻辑（测试写在 `#[cfg(test)]` 里） | `source .env.test && cargo nextest run -p <crate> --lib [<filter>]` |
   | Rust 集成 / CLI / IPC 行为（测试在 crate 的 `tests/**`） | `source .env.test && cargo nextest run -p <crate> --test <target> [<filter>]` |
   | Rust 二进制入口（CLI / Daemon / GUI bin，测试挂在 bin target 上） | `source .env.test && cargo nextest run -p <crate> --bin <name> [<filter>]` |
   | 跨平台运行时适配器 / VM / 网络与挂载（Linux 原生、macOS microVM、Windows WSL2 后端） | 本机平台：对应 crate 的 contract 测试（以 fake / mock 后端验证 `ContainerRuntime` 契约与错误映射）；平台集中其余平台及需要真实运行时的语义：在任务卡中逐平台登记为 live/gated 命令（本机可执行时）或 D 组 CI 矩阵 job（本机不可执行时），不得以本机结果冒充其它平台 |
   | Compose 解析 / 合并 / 插值 / 编排 | 对应 crate 的 focused 测试 + `COMPOSE_COMPATIBILITY.md` 所列受影响字段的 fixture 兼容用例（fixture 位于测试目录，逐字段指定 test fn） |
   | 本地状态库 schema / 迁移 / 存储布局 | forward 幂等重放、回滚或前滚验证、旧二进制读新库的兼容判定、GC-13 隔离断言，各自有指定用例 |
   | 桌面 GUI 组件 / 视图 / 前端 | GUI crate 的组件与视图模型测试（`cargo nextest run -p <gui-crate> [<filter>]`，按 `UI-01` ADR 选定的框架与 feature）；若技术栈含 Web 前端目录，并入该目录 `package.json` scripts 的 lint / test / build；视觉与交互手工证据以文字摘要写入计划文件 |
   | 打包脚本 / 安装器 / 签名与升级链 | 脚本语法检查（如 `bash -n <script>`、PowerShell 解析检查）+ 关键路径 dry-run 或安装冒烟证据；平台专属安装器归 D 组 CI 矩阵 |
   | 仓库配置与 CI（workspace 根 `Cargo.toml` 非版本行、`rustfmt.toml`、`clippy.toml`、`.config/nextest.toml`、`.github/workflows/**`） | 受影响 CI job 的本地等价命令，按下文「仓库配置与 CI 展开规则」现场提取；不可本地复现的部分归 D 组 |
   | 只改文档 / 索引（无代码、无配置） | 无表面 focused 门，只走 B 组的结构与链接门 |

   **Rust 行的修饰规则（不是独立表面）:** feature gate、平台条件与 env/线程约束是上面 Rust 行的**修饰条件**：先按测试归属唯一选中 `--lib` / `--test` / `--bin` 中的一行，再把该 target 实际需要的 `--features`、env 变量与线程约束**并入同一条命令**（`source .env.test &&` 前缀不可省略；示例必须是当前仓库实际注册的 feature/target）。不得另跑一条不带 feature 的裸命令充当「集成行」，也不得留未替换占位符。

   **不得**为了凑一条 Rust 命令而制造与本卡无关的用例；也不得因为「C 组已有全量测试」就跳过 A 组某个表面的行。

   **仓库配置与 CI 展开规则:** 受影响 job 必须**从本卡实际改动或实际触发的 workflow 文件现场提取**；模板不保存 job→命令的映射快照（必然漂移）。两步：

   ① 列出 job，且必须限定在 `jobs:` 节点内（裸 `rg` 会把 `on:` 下的 `push`、`permissions:` 下的 `contents` 误报为 job）：

   ```bash
   awk '/^jobs:/{in_jobs=1; next} in_jobs && /^[^[:space:]]/{exit} in_jobs && /^  [A-Za-z0-9_-]+:/{print FNR ":" $0}' .github/workflows/<file>.yml
   ```

   ② 读取受影响 job 的**完整定义**——`runs-on`、`permissions`、`strategy` / `matrix`（含 `fail-fast` 与平台维度）、job 与 step 级 `env`、`if`、`shell`、`run`、`uses`、`with`——再据此写判据。分流：
   - **本机可复现**的步骤 → 抄成命令进 A 组，保留其 `env`、shell、`--features`、线程约束等全部约束。**依赖 GitHub checkout 的 Git 命令不得照抄**（本仓库使用 Libra，见 ER-07）：写出保持同一判据的 Libra-native 等价实现，例如生成产物漂移检查用 `libra status --porcelain=v1 <artifact>`（输出非空即失败）。
   - **本机不可复现**的语义（其它平台的矩阵 job、需要 macOS 虚拟化权限或 Windows WSL2 的用例、代码签名与公证、CodeQL 类扫描、artifact 上传）→ 不得凭空造命令，归入下文 **D 组远端后置门**。

   **B 类型门**（按 `Task type` 取一行）：

   | Task type | 类型门 |
   |---|---|
   | `implementation` / `migration` / `removal` | 无额外类型门（由 A 组 + C 组构成完整验收；`family child` 自跑 A 组 + fmt/clippy，C 覆盖继承自家族唯一发布点） |
   | `docs` / `audit` / `handoff` | 结构与链接门：本卡产物文件存在且章节完整、内部链接与 `file:line` 锚点可解析、`libra status --short --branch` 无越界改动；涉及多语言用户文档时另加各语言副本存在性检查。这三类**必须保持 no-code / no-config**：一旦发现需要改动代码或配置，不得「就地升级门」，必须先按 ER-03 把卡重分类为 `implementation` / `migration` / `removal`，同步 `Release boundary`、`Version increment`、`Release write set`，重跑粒度门后再执行 |
   | `spike` | 产物门：结论文档或 ADR 已落盘、go/no-go 已判定、承接卡已登记；**allowlist diff 门**——`libra status --short --branch` 的全部变更必须落在本卡 `Deliverables` 声明的产物内，且生产表面零改动（至少覆盖各 crate 的 `src/**`、`build.rs`、`Cargo.toml` / `Cargo.lock`、打包脚本、CI 与仓库配置），用「Verification 判定口径」的退出码模板逐条守卫；原型代码只允许存在于 `Deliverables` 声明且不进入 workspace members 的位置，或不入库 |
   | `release` | 聚合守卫（本组引入的全部新守卫用例）+ 兼容证据 + release note |

   **C 发布收口门（由会推送的卡执行，顺序强制）:**

   ① 版本面集合 parity 预检（ER-08）→ ② 按 ER-08 对本卡做版本 bump（默认 `patch + 1`；patch 位**无上限**，可为任意非负整数，如 `0.1.9` → `0.1.10`、`0.1.99` → `0.1.100`）并按权威集合同步全部版本面 → ③ **禁止手改 `Cargo.lock`**：在已改 `Cargo.toml` 后执行 `cargo build`（或本卡所需的等价 `cargo check`），由 Rust 工具链刷新 `Cargo.lock`；若 lockfile 未因 bump 产生 diff，保留工具链产物即可 → ④ 在**已 bump 的状态**上跑本卡**收口测试门**：`cargo +nightly fmt --all --check` 与 `cargo clippy --all-targets --all-features -- -D warnings` **恒定必跑**；测试面按 **ER-13** 判定 —— 命中全量触发条件时跑 `source .env.test && cargo nextest run --all --no-fail-fast --retries 2`，未命中时跑本卡 A 组全部 focused 命令（同样必须在 bump 后重跑），并在卡内 `Full-suite trigger` 字段登记判定结果 → ⑤ `cargo build --release`（含本卡平台集内本机可构建的目标）→ ⑥ 本机安装冒烟（按计划声明，例如 `cargo install --path <bin crate> --locked --root <隔离临时前缀>` 后运行 `--version` 与一条只读命令；GUI 打包产物的安装冒烟归 D 组）→ ⑦ `libra add <相关路径>`（含权威集合内的版本面与工具链更新后的 `Cargo.lock`）+ `libra commit -s -m`（ER-07 的签名预检与提交后校验）→ ⑧ 推送并核验远端提交（见下方「⑧ 推送与远端提交核验」）→ ⑨ 发布步（见下方「⑨ 发布步」）。

   **⑧ 推送与远端提交核验:** 按计划在「发布分组与并发窗口」声明的交付路径推送：**直推**（`libra push origin main`）或 **PR 路径**（`PUSHED_BRANCH="<branch>"`，以 `libra push origin "$PUSHED_BRANCH"` 推送成功且远端 ref 已更新 → `gh pr create -R "$GH_REPO" --base main --head "$PUSHED_BRANCH"`（`.libra/` 检出没有 `.git`，省略 `--head` 时 `gh` 无法自动识别分支）→ 登记 `PR_HEAD_SHA="$(gh pr view <PR> -R "$GH_REPO" --json headRefOid --jq .headRefOid)"`，等适用 `pull_request` workflow 在该 `PR_HEAD_SHA` 上全绿 → 以保留 ER-07 签名与 DCO 的方式合并：若合并方式会产生未签名或无 DCO 的新 `main` 提交，则不得记作 ER-07 PASS，必须改用保留已验签提交的合并方式，否则 STOP）。本仓库是 `.libra/` 检出，没有 `.git` 目录，`gh` 无法隐式发现仓库：所有 `gh` 命令一律以 `GH_REPO="libra-tools/midway"` 环境变量或 `-R "$GH_REPO"` 显式指定仓库，`gh api` 一律写 `repos/${GH_REPO}/...`。**两种提交 ID 必须分别登记、不得混用：** 本仓库使用 `core.objectformat=sha256`，本地 Libra 提交 ID（`LOCAL_SHA="$(libra rev-parse HEAD)"`，sha256，64 位十六进制）与 GitHub 远端提交 ID（`REMOTE_SHA`）在两端**可能不同**（例如远端为 SHA-1），**也可能相同**（例如远端同为 sha256 或为一致镜像）。无论值是否相等，都必须在两端分别读取、分别登记：不得未经实查就假定两者相等，不得把本地提交 ID 直接传给 `gh`，也不得混用或互换这两个字段；两者相等本身也不能替代下方 ⓐ + ⓑ 的内容核验。`REMOTE_SHA` 是推送或合并后 GitHub `main` 上与本卡对应的提交：直推路径在单一发布者窗口内、推送后立即以 `gh api "repos/${GH_REPO}/commits/main" --jq .sha` 读取（ER-12）；PR 路径同样读取 `main` 的 tip，并要求它等于 `gh pr view <PR> -R "$GH_REPO" --json mergeCommit --jq .mergeCommit.oid`，否则 STOP。随后核验 `LOCAL_SHA` 与 `REMOTE_SHA` 对应同一变更，任一项不一致或不可核验即 STOP，不得进入 ⑨：
   - **ⓐ 提交消息逐字一致且带 DCO trailer：** 先确认 `LOCAL_SHA` 与 `REMOTE_SHA` 均非空；再以独立赋值**分别**读取 `libra --no-pager log -1 --format=%B "$LOCAL_SHA"` 与 `gh api "repos/${GH_REPO}/commits/${REMOTE_SHA}" --jq .commit.message`，各自检查退出码（任一读取失败即 STOP），再检查两侧均非空，然后要求两者逐字相同（命令替换只去掉末尾换行），最后用 Libra 的 trailer 解析器、严格限定在 `$LOCAL_SHA` 本身确认 DCO trailer：执行 `libra --no-pager log -1 --no-walk --only-trailers --trailer Signed-off-by "$LOCAL_SHA"`，检查其退出码，并要求输出的 trailer 块含 4 格缩进的 `    Signed-off-by: 姓名 <邮箱>` 行。必须带 `--no-walk`：`--trailer` 是提交过滤条件，缺少 `--no-walk` 时 `-1` 会沿祖先找到第一个带 sign-off 的提交，使本身没有 sign-off 的提交借父提交的 trailer 误判通过；也不得对整段消息正文 grep `Signed-off-by:`，正文中的示例行同样会造成误判。由于上一步已逐字确认 `LOCAL_MSG` 与 `REMOTE_MSG` 相同，确认 `$LOCAL_SHA` 带有结尾 DCO trailer 即同时证明两侧带有同一 trailer。不得把两条读取命令直接嵌进同一个 `[ "$(…)" = "$(…)" ]`：`[ … ]` 不传播命令替换的失败，两侧同时失败并输出空串时 `[ "" = "" ]` 会误判为通过。合并方式若生成了消息不同的新提交，本项必然失败，与 ER-07 的要求一致。
   - **ⓑ 完整树一致（不抽样）：** 对两侧树的**全部**条目逐项比较 **路径**、**对象类型**（`blob` / `tree`；`blob` 含 `120000` 符号链接）、**文件模式**（如 `100644`、`100755`、`120000`、`40000`，两侧统一去掉前导 `0` 后比较）与**内容摘要**。内容摘要统一对 blob 的原始字节计算 SHA-256：本地用 `libra cat-file blob <oid>` 读取，远端用 Git Blobs API 的 raw 媒体类型读取；符号链接按其 blob 内容（链接目标）比较；`tree` 条目比较路径、类型与模式，其内容由下级条目覆盖。**不得**拿本地 sha256 对象 ID 与另一对象格式（如 SHA-1）的远端对象 ID 直接比较；即使两端对象格式相同、提交或对象 ID 相等，也不得以 ID 相等替代本项逐条目的内容核验。出现 gitlink（`160000` / `commit`）条目时 STOP（跨对象格式无法逐字节核验，除非另有 ADR 定义核验方法）。远端读取 `git/trees/${REMOTE_SHA}?recursive=1` 时，只有响应为 `truncated: false` 才可直接使用；为 `truncated: true` 时必须改为逐子树分页遍历，直到 100% 条目取齐并核验。下方参考实现始终逐子树遍历：任何一次树响应 `truncated: true`、任何 blob 读取失败、路径含制表符、换行或需转义的字符等无法无歧义表示的条目，都视为不可核验并 STOP。比较清单只放在仓库外临时目录（`mktemp -d`），不入库。计划证据只登记 `LOCAL_SHA`、`REMOTE_SHA`、`PR_HEAD_SHA`（PR 路径）、条目数与两侧清单的 SHA-256。

   参考实现（以 `bash -euo pipefail` 执行；本地一侧已在含子目录、可执行位与符号链接的临时 Libra 仓库上验证）：

   ```bash
   export GH_REPO="libra-tools/midway"         # .libra/ 检出没有 .git：所有 gh 命令显式指定仓库
   LOCAL_SHA="$(libra rev-parse HEAD)"         # 本地 Libra 提交 ID（sha256）；与 REMOTE_SHA 可能相同也可能不同，一律分别读取与登记，ID 相等不能替代 ⓐ+ⓑ
   REMOTE_SHA="$(gh api "repos/${GH_REPO}/commits/main" --jq .sha)"   # 远端 GitHub 提交 ID；PR 路径另核其等于 mergeCommit.oid
   WORK="$(mktemp -d)"                         # 仓库外临时目录，不入库、不作为证据文件
   [ -n "$LOCAL_SHA" ] && [ -n "$REMOTE_SHA" ] || { echo "STOP: missing LOCAL_SHA or REMOTE_SHA" >&2; exit 1; }

   # ⓐ 提交消息逐字一致（分别校验退出码、非空内容与 DCO trailer）
   LOCAL_MSG="$(libra --no-pager log -1 --format=%B "$LOCAL_SHA")" || { echo "STOP: cannot read local commit message" >&2; exit 1; }
   REMOTE_MSG="$(gh api "repos/${GH_REPO}/commits/${REMOTE_SHA}" --jq .commit.message)" || { echo "STOP: cannot read remote commit message" >&2; exit 1; }
   [ -n "$LOCAL_MSG" ] && [ -n "$REMOTE_MSG" ] || { echo "STOP: empty commit message" >&2; exit 1; }
   [ "$LOCAL_MSG" = "$REMOTE_MSG" ] || { echo "STOP: commit message differs" >&2; exit 1; }
   DCO_TRAILERS="$(libra --no-pager log -1 --no-walk --only-trailers --trailer Signed-off-by "$LOCAL_SHA")" \
     || { echo "STOP: cannot inspect local DCO trailer" >&2; exit 1; }
   printf '%s\n' "$DCO_TRAILERS" | grep -Eq '^    Signed-off-by: .+ <[^<>]+>$' \
     || { echo "STOP: missing DCO Signed-off-by trailer" >&2; exit 1; }

   # ⓑ 完整树一致：路径 + 类型 + 模式 + 原始字节 SHA-256
   norm_mode() { printf '%s' "$1" | sed 's/^0*//'; }
   local_manifest() {
     local mode type oid path dig
     libra ls-tree -r -t --format='%(objectmode)%x09%(objecttype)%x09%(objectname)%x09%(path)' "$LOCAL_SHA" |
     while IFS=$'\t' read -r mode type oid path; do
       case "$path" in \"*|*\\*) echo "STOP: unrepresentable path $path" >&2; exit 1 ;; esac
       case "$type" in
         blob) dig="$(libra cat-file blob "$oid" | shasum -a 256 | cut -d' ' -f1)" ;;
         tree) dig="-" ;;
         *)    echo "STOP: unsupported entry $type $path" >&2; exit 1 ;;
       esac
       printf '%s\t%s\t%s\t%s\n' "$(norm_mode "$mode")" "$type" "$dig" "$path"
     done
   }
   remote_walk() {                             # $1 = tree/commit SHA，$2 = 路径前缀；逐子树遍历，不依赖 recursive=1
     local json mode type sha name dig          # 递归调用不得覆盖外层变量；先声明再赋值，保留命令替换的退出码
     json="$(gh api "repos/${GH_REPO}/git/trees/$1")"
     [ "$(jq -r .truncated <<<"$json")" = false ] || { echo "STOP: truncated tree ${2:-/}" >&2; exit 1; }
     jq -r '.tree[] | [.mode, .type, .sha, .path] | @tsv' <<<"$json" |
     while IFS=$'\t' read -r mode type sha name; do
       case "$name" in *\\*) echo "STOP: unrepresentable path $2$name" >&2; exit 1 ;; esac
       case "$type" in
         blob) dig="$(gh api -H 'Accept: application/vnd.github.raw+json' "repos/${GH_REPO}/git/blobs/${sha}" | shasum -a 256 | cut -d' ' -f1)" ;;
         tree) dig="-" ;;
         *)    echo "STOP: unsupported entry $type $2$name" >&2; exit 1 ;;
       esac
       printf '%s\t%s\t%s\t%s\n' "$(norm_mode "$mode")" "$type" "$dig" "$2$name"
       if [ "$type" = tree ]; then remote_walk "$sha" "$2$name/"; fi
     done
   }
   local_manifest | LC_ALL=C sort > "$WORK/local.tsv"
   remote_walk "$REMOTE_SHA" "" | LC_ALL=C sort > "$WORK/remote.tsv"
   diff "$WORK/local.tsv" "$WORK/remote.tsv" || { echo "STOP: tree differs" >&2; exit 1; }
   echo "entries=$(wc -l < "$WORK/local.tsv") local=$(shasum -a 256 < "$WORK/local.tsv" | cut -d' ' -f1) remote=$(shasum -a 256 < "$WORK/remote.tsv" | cut -d' ' -f1)"
   ```

   **⑨ 发布步（默认强制，不可省略为 `N/A`，除非本卡 `Release boundary` 为 `no-release` 或 `family child`）:** 在 ⑧ 已核验的 `REMOTE_SHA` 上建立与权威版本一致的 `v<version>` tag 与 GitHub Release，从而触发 `.github/workflows/release.yml`（`on.push.tags: v*`）在 GitHub Actions 上构建跨平台产物并上传到该 Release。**不得**把本地 `libra rev-parse HEAD` 的结果传给 `gh`。创建 Release 前必须先检查远端 `refs/tags/v${VERSION}`，并严格按下列唯一发布路径执行。

   **唯一发布路径（全部发布一律使用，不存在替代路径）：**
   1. 确认 `VERSION` 非空且为 semver。
   2. 以 `peel_tag` 读取远端 `refs/tags/v${VERSION}`：HTTP 404 视为不存在；其它 API 错误即 STOP；附注 tag（`.object.type == "tag"`）逐层剥离直到 `commit`，剥离失败、出现环（超过深度上限）或最终不是 `commit` 均 STOP。
   3. tag 不存在时，以 `gh api "repos/${GH_REPO}/git/refs"` 在 `REMOTE_SHA` 上原子创建 `refs/tags/v${VERSION}`（同名 ref 已存在时 API 失败，不覆盖），随后重新执行 `TAG_COMMIT="$(peel_tag)"`。
   4. 创建 Release 前断言 `TAG_COMMIT` 等于 `REMOTE_SHA`；tag 已存在但指向任何其它提交即 STOP。
   5. 以 `gh release create "v${VERSION}" -R "$GH_REPO" --verify-tag --title "v${VERSION}" --generate-notes` 创建 Release（`--verify-tag` 要求远端 tag 已存在，`gh` 不会隐式建 tag）。
   6. 单独一行赋值 `POST_TAG_COMMIT="$(peel_tag)"`，使后验失败不会被 `[ … ] || …` 吞掉，并断言其等于 `REMOTE_SHA`。
   7. 以 `gh release view "v${VERSION}" -R "$GH_REPO"` 核对 Release，并按 **workflow + `event == "push"` + `headBranch == "v${VERSION}"`（tag 名）+ `headSha == "$REMOTE_SHA"`** 过滤 `release.yml` run；不得只按 `headSha` 过滤，以免同一提交上的多个版本 tag 被混淆。

   **禁止 `gh release create --target`（由 `gh` 隐式建 tag）：** 在预检与 `gh release create --target` 之间，若其它操作者或 job 抢先创建了指向其它提交的 `v${VERSION}`，`gh` 会直接把公开 Release 绑定到这个既有 tag 及其提交（`--target` 不会移动已存在的 tag），而且发生在任何后验之前，后验只能发现、无法阻止错误发布。因此一律先以 `git/refs` 原子建 tag，再以 `--verify-tag` 创建 Release。

   推荐命令（接 ⑧ 的变量；`<bin-package>` 为 `MW-01` 确定的主二进制 package 名；`VERSION` 为无 `v` 前缀的 semver）：

   ```bash
   VERSION="$(cargo metadata --no-deps --format-version 1 | jq -r '.packages[] | select(.name=="<bin-package>") | .version')"
   # 1. VERSION 必须非空且为 semver
   [ -n "$VERSION" ] && printf '%s\n' "$VERSION" | grep -Eq '^[0-9]+\.[0-9]+\.[0-9]+$' || { echo "STOP: invalid VERSION '${VERSION}'" >&2; exit 1; }
   # 2. peel_tag：输出 v${VERSION} 解引用后的提交 SHA；HTTP 404 输出空串；其它 API 错误、剥离失败、环或非 commit 目标一律 STOP
   peel_tag() {
     local out otype osha tag_out depth=0
     if ! out="$(gh api "repos/${GH_REPO}/git/ref/tags/v${VERSION}" --jq '[.object.type, .object.sha] | @tsv' 2>"$WORK/ref.err")"; then
       if grep -q 'HTTP 404' "$WORK/ref.err"; then return 0; fi
       cat "$WORK/ref.err" >&2; echo "STOP: cannot read refs/tags/v${VERSION}" >&2; exit 1
     fi
     IFS=$'\t' read -r otype osha <<<"$out"
     while [ "$otype" = tag ]; do
       depth=$((depth + 1))
       [ "$depth" -le 8 ] || { echo "STOP: tag peel depth exceeded for v${VERSION}" >&2; exit 1; }
       tag_out="$(gh api "repos/${GH_REPO}/git/tags/${osha}" --jq '[.object.type, .object.sha] | @tsv')" \
         || { echo "STOP: cannot peel tag object ${osha}" >&2; exit 1; }
       IFS=$'\t' read -r otype osha <<<"$tag_out"
     done
     [ "$otype" = commit ] && [ -n "$osha" ] || { echo "STOP: v${VERSION} points to '${otype}'" >&2; exit 1; }
     printf '%s\n' "$osha"
   }
   TAG_COMMIT="$(peel_tag)"
   # 3. 不存在时以 git/refs 原子创建（同名 ref 已存在则 API 失败，set -e 即 STOP，绝不覆盖），再重新解引用
   if [ -z "$TAG_COMMIT" ]; then
     gh api "repos/${GH_REPO}/git/refs" -f ref="refs/tags/v${VERSION}" -f sha="$REMOTE_SHA" > /dev/null
     TAG_COMMIT="$(peel_tag)"
   fi
   # 4. 创建 Release 前断言 tag 指向 REMOTE_SHA
   [ "$TAG_COMMIT" = "$REMOTE_SHA" ] || { echo "STOP: v${VERSION} -> ${TAG_COMMIT:-<none>}, expected ${REMOTE_SHA}" >&2; exit 1; }
   # 5. --verify-tag：远端 tag 必须已存在，gh 不得隐式建 tag
   gh release create "v${VERSION}" -R "$GH_REPO" --verify-tag --title "v${VERSION}" --generate-notes
   # 6. 后验：单独一行赋值，确保 peel_tag 的失败不会被 [ … ] || … 吞掉
   POST_TAG_COMMIT="$(peel_tag)"
   [ "$POST_TAG_COMMIT" = "$REMOTE_SHA" ] || { echo "STOP: v${VERSION} moved after release creation" >&2; exit 1; }
   # 7. 核对 Release 与 tag 作用域内的 release.yml run
   RELEASE_TAG="$(gh release view "v${VERSION}" -R "$GH_REPO" --json tagName --jq .tagName)"
   [ "$RELEASE_TAG" = "v${VERSION}" ] || { echo "STOP: release view returned '${RELEASE_TAG}'" >&2; exit 1; }
   gh run list -R "$GH_REPO" --workflow=release.yml --event push --branch "v${VERSION}" \
     --json databaseId,event,headBranch,headSha,status,conclusion \
     --jq ".[] | select(.event == \"push\" and .headBranch == \"v${VERSION}\" and .headSha == \"${REMOTE_SHA}\")"
   ```

   上述任一步 STOP 时按 ER-09/ER-10 处理，不得改走 `gh release create --target` 或其它替代路径。不得用本地 `libra tag` 对 `LOCAL_SHA` 建 tag 后推送来代替。随后用 `gh release view "v${VERSION}" -R "$GH_REPO"` 与上方的 `gh run list` 过滤核对流水线；**不得**只推 `main` 就宣称已发布（`release.yml` 不由 branch push 触发）。

   收口测试门必须覆盖 bump 后的最终状态——bump 与 `Cargo.lock` 工具链刷新本身可能引入格式、lint 或编译回归，`cargo build --release` 不能替代 clippy 与测试门（无论本卡按 ER-13 跑的是全量还是 focused）。

   **C / D 边界（唯一口径）:** C 组**截止到已验证的推送 + 已用 `gh`（或等价 tag push）触发 release 的 ref**；推送之后由远端流水线产生的一切证据——CI 跨平台矩阵（Linux / macOS / Windows runner）、`release.yml` 多平台构建、安装包签名与公证、GitHub Release asset 上传与可下载性、安全扫描结果——全部归 **D 组**。任务卡必须为每个 D 组项登记：workflow 文件、job 名（含矩阵维度）、**触发事件与 ref**（例如 `release.yml` = `push` `v<version>` tag，由 C 组 ⑨ 在 `REMOTE_SHA` 上建立该 tag 触发）、**期望提交 SHA**（按下方 D 组的事件绑定规则），以及判据。

   **D 远端后置门（post-push，仅在有不可本地复现的 CI 语义时适用）:**
   - D 组**不属于**本地验收，不阻塞 `locally-accepted`，也不改变 ER-05「先本地验收再 review」与 C 组「review 通过后才提交推送 / `gh` 发布」的顺序。
   - 任务卡必须写明要看哪个 workflow 的哪个 job（含矩阵平台）、**触发事件与 ref**（哪条命令触发的：`libra push origin main`、PR，还是按 C 组 ⑨ 在 `REMOTE_SHA` 上建立的 `v<version>` tag）、判据是什么，并在推送后用显式指定仓库的命令取得结果（`GH_REPO=libra-tools/midway` 或 `--repo`/`-R "$GH_REPO"`：`gh run list -R "$GH_REPO" --workflow=<file> --event <event> --branch <ref> --json databaseId,event,headBranch,headSha,status,conclusion` / `gh run watch -R "$GH_REPO" <id>` / `gh run view -R "$GH_REPO" <id> --json jobs`）。**期望提交 SHA 按事件与 ref 绑定，不得对所有 run 套用同一个 SHA，也不得使用本地 Libra 提交 ID：**
     - `pull_request`：绑定 PR 编号、workflow、event，以及 ⑧ 登记的 `PR_HEAD_SHA`（run 的 `headSha`）；若该 workflow 实际检出的是 PR merge ref，则记录该 run 实际测试的 merge-ref 提交。**只有确实检出并测试了 `PR_HEAD_SHA`（或该受检 merge ref）的 `pull_request` run，才能作为 PR 候选代码通过测试的证据。** PR run 证明的是 PR head 或 merge ref，而不是合并后的 `main`。
     - `pull_request_target`：该事件默认在**基础仓库与默认分支（`main`）的上下文**中运行；仅凭它与某个 PR 关联或结果为绿色，**不得**当作 PR 候选代码通过测试的证据。任务卡若登记该事件，必须分别记录关联 PR、workflow、event、run 元数据，以及该 job **实际检出并测试的提交**。只检查默认分支或 PR 元数据的 `pull_request_target` job 只能满足相应的元数据或基分支门禁判据；PR 候选代码的验收仍必须引用上一条覆盖 `PR_HEAD_SHA`（或受检 merge ref）的 `pull_request` run。
     - `push` 到 `main`：绑定 workflow + `event == "push"` + `headBranch == "main"` + `headSha == REMOTE_SHA`（⑧ 已核验的 `main` 提交）。
     - `push` 到 tag `v<version>`（`release.yml`）：绑定 workflow + `event == "push"` + `headBranch == "v<version>"` + `headSha` 等于 tag 解引用后的提交（即 `REMOTE_SHA`）。
     - 若某项判据需要验证合并后的树（例如合并产生了新的 `main` 提交），必须登记覆盖 `REMOTE_SHA` 的实际 `push` `main`（或合并后）run，不得以 PR run 代替。
     - 被取消、被跳过或未触发的 run 不得记作 PASS。
   - 只有当适用的 D 组门也全绿，该卡的 `Acceptance` 才能到 `complete`；此前停在 `remote-pending`。
   - D 组失败一律**前滚修复**（新提交 / 新版本），不得回退已推送提交或已发布 artifact；修复卡按 ER-10 的越界规则处理。
   - 冷启动期（仓库尚无 `.github/workflows/`）推送不触发任何 workflow，D 组写 `N/A（冷启动期：无 workflow）`，不构成 `remote-pending`。

   「完成判据」的计划级门是最后一次总检查，不替代每张会推送的卡各自跑过的发布收口门。
5. **ER-05 独立 review 闭环:** 实现和本地验收完成后进行独立 review；审查者由计划在「发布分组与并发窗口」或任务卡中具名声明（人或 Agent），且不得是本卡实现者本身。review 输入必须绑定实际最终树（提交前的完整 diff）与门结果。review 问题修复后重跑相关验收，直到 review 明确给出 `PASS`；结论只允许 `PASS` 或 `FAIL`。P0/P1 必须关闭，不得以「residual risk 已接受」替代 PASS（仅 P2 可由具名责任人书面接受）。review 输出以摘要形式写入「Review log」，不另存文件。
6. **ER-06 文档与兼容同步:** 涉及公开行为的任务必须同步用户文档（各语言副本）、开发文档、`COMPOSE_COMPATIBILITY.md`、`docs/error-codes.md`、CLI help/examples 与测试索引。
   - **ER-06a 逐文件判定与同卡同步（每张任务卡必判定）：** 每张卡的 `Docs and compatibility impact` 与 `Implementation write set` 必须逐文件列出受影响的 CLI 命令文档、Compose 文档、GUI 使用文档、兼容矩阵及错误码文档，或在 `Docs and compatibility impact` 写 `N/A` 并给出基于当前源码/用户表面的理由；`Acceptance criteria` 可以引用这份逐文件清单的同卡完成门，不必重复列出每个文件。不得因任务是内部实现、测试或文档卡而省略该判定。凡新增、删除或改变用户可见命令行为、参数、输出、错误、配置、Compose 字段语义、GUI 行为或示例，必须在**同一张任务卡**同步更新对应文档的全部语言副本（语言集合以 `MW-01` 确立的文档约定为准）。每个受影响文件必须有逐文件交付和验收证据；不得用后续「补文档」卡拆开同一行为轴。本条不要求同步任何仓库外网站或相邻仓库。
   - **ER-06/ER-06a 同卡文档门的计数：** 由本卡公开行为变更触发的必需文档与兼容同步，是所有适用卡的全局强制门；与 ER-04 的强制门一样，**不计入** G-03 的任务卡特有 `Acceptance criteria` / `Verification` 条目上限。此计数口径只适用于必需同步，不豁免逐文件列写集、逐文件验收、同卡交付或本卡特有的文档语义判据；独立文档任务与本卡特有的判据仍按独立谓词计数。
7. **ER-07 Libra-native 工作流与提交签名:** 本仓库使用 Libra（`.libra/`，`core.objectformat=sha256`），不要把仓库当普通 Git 仓库处理：`libra status`、`libra add <相关路径>`、`libra commit -s -m "<scope>: <summary>"`、`libra push origin <ref>`。提交需同时带 DCO（`Signed-off-by`）与 PGP 签名。按本机 `libra 0.30.767` 的命令帮助（2026-12-10 核对）：`-s` 只添加 `Signed-off-by`；`-S` / `--gpg-sign[=<KEYID>]` 以仓库 vault key 强制签名（可选 KEYID 被接受但忽略），与 `--no-gpg-sign` 的最后一个显式标志生效；未显式指定时，`commit.gpgSign`（Git 级联；`false` 关闭、`true` 强制）优先于 `vault.signing` 默认（为 `true` 且 vault unseal key 可用时签名）。因此：
   - 预检必须**先读 `commit.gpgSign`**（`libra config get commit.gpgSign`），未设置时再回退 `libra config get vault.signing`；若本次显式 `-S`，记录强制签名覆盖配置的事实。`commit.gpgSign=false` 且未显式 `-S` 时不得当作「已启用签名」；严禁以 `--no-gpg-sign` 绕过本卡要求。
   - 每次提交后先用 `COMMIT_SHA="$(libra rev-parse HEAD)"` 固定一次提交 SHA，再用 `libra --no-pager log -1 --no-walk --pretty=raw "$COMMIT_SHA" | rg -q '^gpgsig(-sha256)? '` 检查签名头（sha256 对象格式下签名头为 `gpgsig-sha256`，本仓库 `HEAD` 即为此形式），并用 `libra --no-pager log -1 --no-walk --only-trailers --trailer Signed-off-by "$COMMIT_SHA" | rg -q '^    Signed-off-by: .+ <[^<>]+>$'` 检查**同一提交**的 DCO trailer（两条命令都必须带 `--no-walk`：`--trailer` 是提交过滤条件，缺少 `--no-walk` 时会沿祖先命中父提交的 trailer 而误判通过；本机 `libra log` 不实现 `--show-signature`，也没有 `verify-commit` 子命令；CLI 升级后如出现专用验签命令，由模板修订引入，不在计划中自行替换）。任一校验失败不得推送。
   - 只有在「字段全局默认与例外」的 waiver 表中存在 `豁免项 = ER-07 签名要求` 的 `EX-*`（含 Approver、Review round、证据、有效期）时，才允许以 sign-off-only 方式提交；「事实基线」最多链接该 `EX-*`，不构成独立授权路径。
   - 禁止 `libra commit -a`、`--force` 推送、改写已推送历史；`AGENTS.md` / `CLAUDE.md` 创建后必须写入同一口径。
8. **ER-08 版本与发布（每卡 patch bump + 版本面同步 + 工具链 lockfile + `gh` 发布）:** 版本权威源是 `Cargo.toml`：`MW-01` 必须在 ADR 中确定唯一权威位置（workspace 根 `[workspace.package].version` 由成员继承，或主二进制 crate 的 `[package].version`），此后全仓只认这一处（形如 `MAJOR.MINOR.PATCH`）。

   **每卡 bump（强制）:** 计划文件内每一张会独立完成并走 C 组的任务卡（`implementation` / `migration` / `removal` / `release`，以及按 G-07a 执行完整 C 组的 `batch-release child`）在**本卡行为验收通过、准备提交之前**必须把 `PATCH` **加 1**。不论当前 patch 是 `9`、`99`、`999` 还是更大，都继续 `+ 1`；**patch 位没有上限**（例如 `0.1.99` → `0.1.100`）。不得为了「好看」把 patch 归零或改写 minor/major，除非本卡 `Version increment` 按下方例外显式声明 `minor` / `major`（须有 ADR + 兼容窗口证据）。

   **版本面集合同步（强制）:** 版本面集合初始只有权威 `Cargo.toml` 一处。随工作区演化，凡携带产品版本号的跨平台安装与打包表面（例如 GUI 打包配置、macOS `Info.plist`、Windows 安装器清单、安装脚本默认版本）加入时，必须在同一卡内把它登记进版本面集合，并由 `MW-01` / `UI-05` 注册的**版本面 parity 守卫 target**（名称以 `tests/INDEX.md` 为准）断言全部表面数字 semver 一致；该 target 存在后即为版本面集合的唯一权威。发布前先做 parity 预检：目标集合内全部表面必须一致；**不一致时先建立修复卡对齐，禁止直接 bump**。**预检的适用前提是该 parity 守卫 target 已存在于本卡开工时的基线中：** 此时开工与每次 bump 前都必须现场运行该 target（`source .env.test && cargo nextest run -p <crate> --test <version-surface-target>`），集合变化时先更新本模板与受影响计划。**引导例外（仅限创建该 target 的卡）：** 建立初始权威版本源并注册 parity 守卫 target 的卡（`MW-01`；版本面首次扩展到打包表面时为 `UI-05` 或对应卡）在开工时无 target 可跑，改为在卡内声明初始权威版本源与版本面集合、在同卡注册该 target（含 `tests/INDEX.md` 行），并以该 target 在本卡最终树上的首次全绿运行作为本卡 C 组 ① 的证据；自该卡提交进入 `main` 起，此后所有卡的开工与 bump 前都必须执行上述预检，不得再援引本例外。

   **`Cargo.lock`（禁止手改）:** 不得手工编辑 `Cargo.lock` 中的 package 版本或 checksum。流程是：先改权威 `Cargo.toml`（及版本面集合其余表面）→ 再执行 `cargo build`（或本卡等价的 `cargo check`）→ 由 Rust 工具链更新 `Cargo.lock` → 把工具链产生的 lockfile diff 一并 `libra add`。若工具链未改动 lockfile，不得为「看起来同步」而手写一行。

   **提交后发布（强制）:** 本卡代码与版本面提交按 ER-04 C 组 ⑧ 的交付路径进入 `main` 并完成 `LOCAL_SHA` ↔ `REMOTE_SHA` 一致性核验后，必须调用 `gh` 在远端 Git 提交 `REMOTE_SHA` 上创建 `v<version>` tag / GitHub Release，触发 `.github/workflows/release.yml` 在 GitHub Actions 上构建跨平台产物并上传到该 Release。默认命令见 ER-04 C 组第 ⑨ 步。只推 `main`、不创建 `v*` tag / Release，**不算**完成本卡发布义务。

   **冷启动期例外（强制显式声明）:** 在 `MW-01` 建立 workspace 根 `Cargo.toml` 与 `.github/workflows/release.yml` **之前**，仓库没有版本面、没有构建产物、也没有发布流水线。此期间的纯规划/文档任务卡（`docs` / `audit` / `spike` / `handoff`）必须在计划合同（「字段全局默认与例外」）中显式声明 `Version increment = N/A`、`Release boundary = no-release`、`Release write set = N/A`，并把 D 组写为 `N/A（冷启动期：无 workflow）`；ER-04 C 组 ①～⑥ 与 ⑨ 不适用，⑦～⑧ 照常执行。冷启动期**不允许**存在 `implementation` / `migration` / `removal` / `release` 卡绕过 ER-08：建立 `Cargo.toml` 与 `release.yml` 的 `MW-01` 卡本身必须声明首个版本号的来源（例如初始 `0.1.0`，是否随该卡发出首个 GitHub Release 由 `MW-01` ADR 决定并登记），此后的会发版卡全部按本条每卡 bump。冷启动例外随 `MW-01` 落地自动失效，不得被后续计划援引。

   **`Version increment` 取值:**
   - `patch`（**默认，且对会发版卡几乎总是这个值**）：`PATCH + 1`，无上限。
   - `minor` / `major`：仅用于删除公开 surface 或破坏兼容的 schema / 协议 / Compose 语义变更；级别由 ADR + 兼容窗口证据决定，**不得**用 patch 夹带破坏性变更。递增后仍须同步版本面集合、工具链刷新 lockfile，并走 `gh` 发布。
   - `N/A`：`docs` / `audit` / `spike` / `handoff`（`no-release`）、`family child` 与冷启动期卡；必须写明产物随哪次提交或发布进入 `main` / 用户渠道。家族卡（G-08）的递增写在唯一发布点卡上，子卡为 `N/A`。

   其余步骤与顺序按 ER-04 的「发布收口门」执行（bump 后必须重跑收口测试门），并记录安装/发布与 `gh run` 证据。
9. **ER-09 push 失败策略:** 非 fast-forward 需要先 `libra fetch` / `libra pull`（或 rebase）后在新树上重新验收再推；禁止 `--force`。认证、权限、网络或服务端失败不 blind retry，记录原因，待下一次修复/发布窗口处理。
10. **ER-10 内部服务与构建/CI 错误（有界重试）:** 镜像 registry（拉取/推送、鉴权）、GitHub API 与 Actions runner、VM 内核/镜像下载、代码签名与公证服务、CI 构建等错误不得直接把任务宣告完成。先分类：确定性错误（4xx 参数/权限、schema 不符、编译或配置缺陷、平台 SDK 缺失）不重试，按范围决定归属——只有当修复落在**本卡行为轴内**，且先更新本卡 `Acceptance criteria` / `Verification` / `Implementation write set` / `Granularity` 后**重跑 ER-03 的全部 `G-*` 仍然通过**（含 G-10 写集不与在跑卡新冲突）时，才作为本卡修复项就地修；任一条不满足就新建修复卡 `FIX-*`、加一条 `FIX-* -> 当前卡` 的依赖边，并把当前卡置为 `blocked`，不得为了「顺手修完」突破粒度。暂时性错误（超时、5xx、限流、网络中断、runner 排队超时）按指数退避重试，并写明**最大尝试次数与总时间预算**（计划未另行规定时默认 ≤ 5 次、总计 ≤ 30 分钟）。超预算后把任务置为 `blocked` 并记录 sanitized 证据与升级对象，不得静默空转。发布类动作（push、tag、release、安装）不自动重试，按 ER-09 处理。
11. **ER-11 证据卫生:** 验收证据不得保存 secret、registry 凭据、token、签名证书或私钥材料、PII、未脱敏 transcript、绝对私有路径（以 `<HOME>`、`<TMP>` 等占位替代）、宿主机用户名或原始 tool payload。需要留存时只写 sanitized summary。
12. **ER-12 并发边界与串行发布:** 并发只适用于**实现与 review 阶段**：只有 `Implementation write set` 不相交（G-10）的卡可以并发推进。**发布动作一律串行，且由单一发布者执行**：
    - 计划必须在「发布分组与并发窗口」声明发布者（哪个 Agent/人负责 C 组的 bump、构建、安装、提交、推送、`gh release create`，以及推送后跟踪 D 组远端证据）。同一时刻只允许一个卡处于「已 bump 未完成推送 / 未触发 release」状态。
    - 进入发布前重新读取权威版本（ER-08 的 parity 预检），按顺序做完整套发布动作后才轮到下一张卡。
    - **禁止多 Agent 并发发布。** 本仓库没有仓库级发布锁；`libra push origin main` 推送的是本地 `main` 的整个 ref tip，无法在 push 之外提供 CAS 仲裁。若某计划确实需要并发发布，必须先用独立 ADR + 独立计划落地一个仓库级发布锁（含原子认领、fence 校验、超时回收、崩溃恢复与测试），并在本计划以 `DEFER-*` 登记；在该机制落地并通过验收之前，一律按本条串行执行。
    - 并发实现期间仍受 I–R 约束（G-10）：发布者持有发布窗口时，其它卡不得修改 `Release write set` 内的文件。

13. **ER-13 测试执行分层（执行阶段 focused，收口阶段全量）:** 计划的测试成本按阶段分层，默认**不**在每张任务卡上跑全量套件。

    **执行阶段（本卡开工到本卡推送）默认口径:** 只跑与本任务相关的测试 —— ER-04 A 组按本卡实际改动表面选出的 focused 命令，加上本卡 `Verification` 登记的指定用例。`cargo +nightly fmt --all --check` 与 `cargo clippy --all-targets --all-features -- -D warnings` 不属于「测试」，**任何会推送的 Rust 改动都必须跑**，不受本条豁免。不得为了省时间而缩减 A 组已命中的表面行（ER-04）。

    **必须跑全量的触发条件（命中任一条，本卡 C 组第 ④ 步就跑 `source .env.test && cargo nextest run --all --no-fail-fast --retries 2`）:**
    - `T-1` **跨切面表面**：workspace 根 `Cargo.toml` 非版本行（members、`[workspace.dependencies]`、profile、lint 配置）、GC-02 意义上的 core 模型 / 契约 crate 与共享 helper、Daemon/IPC/RPC 协议 schema 与事件流消息、稳定错误码与 `docs/error-codes.md`、CLI 命令注册或全局 flag、本地状态库 schema 与迁移、`build.rs`、`rustfmt.toml` / `clippy.toml` / `.config/nextest.toml`、`.github/workflows/**`、打包与安装脚本。
    - `T-2` **发布点与聚合卡**：`Task type = release`，或 `Release boundary` 为 `family release point` / `batch-release point`。
    - `T-3` **删除或重命名公开 surface**：公开命令 / flag / `--json` 字段 / IPC 消息 / 错误码 / Compose 字段支持 / `--test` target 的删除或重命名（含 `Task type = removal` / `migration`）。
    - `T-4` **共享测试基建**：改动测试 support crate、fake / mock 运行时后端、共享 fixture 目录，或任何被 3 个及以上 `--test` target 复用的 helper。
    - `T-5` **显式要求**：计划正文、任务卡或用户明确要求本卡跑全量。
    - `T-6` **信号不足**：focused 门出现无法归因的失败，或本卡改动影响面无法用 A 组命令圈定时，先跑全量再判定。

    **登记要求:** 每张会推送的卡在 `Full-suite trigger` 字段写 `none`（未命中，执行阶段只跑 focused）或 `T-<n>: <一句话依据>`；冷启动期写 `N/A（冷启动期：仓库尚无 Cargo.toml）`；字段缺失按 `none` 处理。`T-1`–`T-4` 客观命中却写 `none`，视为验收造假，该卡验收无效。

    **跨平台说明:** 本地全量门只证明本机平台；平台集中其余平台的全量覆盖由 D 组 CI 矩阵取得，二者不得互相替代。

    **收口阶段（全部任务卡完成后，强制）:** 计划必须跑一次「完成判据」的**全量收口门**（fmt + clippy + `source .env.test && cargo nextest run --all --no-fail-fast --retries 2`；若含 Web 前端目录则并入其 scripts），并**修复该次全量暴露的全部 Bug**：
    - 定位到本计划改动的失败 → **前滚修复**（已推送的提交与已发布的 artifact 不得回退，按 ER-10 与 D 组失败口径处理）；修复落在某张已完成卡的行为轴内可就地补记，否则新建 `FIX-*` 卡并加一条依赖边。
    - 判定为与本计划无关的既有失败 → 必须给出**在计划基线 commit 上同样失败**的复现证据，并登记 `FIX-*` 或 `DEFER-*`，不得以「本来就红」口头带过。
    - 修复后必须**重跑全量直至全绿**；只重跑修复用例不算收口。
    - 全量收口门未全绿之前，计划不得标记完成（见「完成判据」）。

    **风险归属（必须知情后再采用）:** 执行阶段跳过全量意味着单卡推送与 `gh` 发布可能带入未被本地全量覆盖的回归。远端 CI 须按实际 event/ref/job 取证，不能把远端成功代替本地强制全量，也不能把取消或未触发写成 PASS。回归按来源前滚修复。若某计划不接受 focused 阶段的风险（例如涉及状态库迁移、宿主挂载安全或发布通道），可在「全局工程约束」登记计划级全量例外。

14. **ER-14 发布集成测试执行器（nextest，强制）:** 发布切片（`gh` 触发 `release.yml`）之前，其**集成测试 / 全量验收证据只能由 `cargo-nextest` 产生**。测试面按 ER-13 判定：`T-2` 发布点/聚合卡恒定在 bump 树上跑 `source .env.test && cargo nextest run --all --no-fail-fast --retries 2`；未命中全量触发的独立发版卡跑本卡 A 组全部 focused 命令，这些命令同样以 nextest 执行。

    **执行器唯一性:** `cargo test --all`（同一测试二进制内线程并行、进程内共享全局状态，如进程环境变量与当前目录）**不得**充当 release 的集成测试，也不得作为其通过证据；它只允许用于诊断 nextest 自身问题。任何以 `cargo test --all` 绿色结果代替 nextest 全绿的发布一律视为该发布切片验收无效。`cargo-nextest` 版本由 `MW-01` 在 CI 与开发文档中 pin，本机与 CI 必须一致。

    **隔离环境变量文件约定（强制）:**
    - `.env.test.example`（入库，由 `MW-01` 创建）声明全部测试隔离变量（例如临时 `MIDWAY_HOME`、隔离配置路径、禁止连接宿主真实运行时的开关；名称以 `MW-01` 落地为准），只含非敏感默认值；干净 worktree 先 `cp .env.test.example .env.test`。
    - `.env.test`（不入库）是全量门与 focused 门的必需前置；`source` 失败时该门即 fail-closed，不得改用 `cargo test --all` 或去掉前缀跳过。
    - `.env.live-test`（不入库，由 operator 或 live 环境提供）只服务于 live/gated 层（真实运行时、VM、registry、签名服务），不并入全量门；其变量缺席时 live/gated 测试按各 target 的 gate helper 语义打印 skipped，而不是失败。
    - 两个本地文件都在 `.gitignore` / `.libraignore` 的忽略范围内，不得暂存；其内容不得写入计划证据（ER-11）。

    **与 ER-13 的关系:** ER-14 就是 ER-13 收口阶段全量门在发布切片上的落地形态——`T-2` 发布点卡恒定命中全量；发布切片必须在**已 bump 的树**上取得这次 nextest 全绿（fmt 与 clippy 照常前置）。`--retries 2` 只按 nextest 报告的 retry/flake 语义记录（出现 `FLAKY` 必须写明），不得掩盖最终失败；`--no-fail-fast` 保留完整失败集合。

    **不得替代:** 不得用 `cargo test --all`、`cargo build --release`、本地单测抽样、或 D 组远端流水线（CI 矩阵、`release.yml` 产物构建）替代本门；D 组证据在推送之后取得，不能反过来充当 C 组的发布集成测试。冷启动期无 Rust 代码时本条不适用，登记 `N/A（冷启动期）`。

## 实施顺序

依赖边格式：`A -> B` 表示 A 必须先于 B。依赖图必须无环，且每条边都指向具体任务卡而不是整个 Phase（G-06）；任务卡拆分后本节必须同步更新。

- `<TASK-01> -> <TASK-02>`
- `<TASK-02> -> <TASK-03>`

### 依赖登记表

本计划外的一切依赖关系（其它日期计划、上游 `rk8s` revision 或发布、外部服务、平台 SDK / 签名证书、人工审批），以及本计划向外移交的范围，都必须在此登记后才能被任务卡引用（G-06）。计划内任务之间的依赖直接写任务 ID，不进本表。

`direction` 区分方向：`incoming` = 本计划等待外部产物；`outgoing` = 本计划把范围移交给别的计划（此时 Owner 是接收方，「超时与失败策略」写接收方未接手时的回落处理）。

| ID | direction | 类型 | 对象 | Owner | 产物与可用性判据 | 证据 | 超时与失败策略 |
|---|---|---|---|---|---|---|---|
| DEP-01 | `<incoming / outgoing>` | `<跨计划 / 上游 rk8s / 外部服务 / 平台 SDK / 审批>` | `<plan-YYYYMMDD[-<words>]#TASK-ID、issues/<number>[-<words>]#TASK-ID、rk8s-dev/rk8s@<sha>:<path> 或外部对象>` | `<负责人/系统/接收方计划>` | `<交付什么、如何判定可用>` | `<file:line / commit / URL + 核对日期>` | `<等待上限、超时后降级或回落路径>` |

### 发布分组与并发窗口

默认每张卡独立发布（G-07）。只有需要合并发布或需要显式并发/串行窗口时才登记本表；登记项必须在任务卡 `Release boundary` 中被引用。

| ID | 成员 | 唯一发布点 | 窗口规则 | 失败回滚顺序 | 理由 |
|---|---|---|---|---|---|
| REL-01 | `<TASK-ID 列表>` | `<TASK-ID>` | `<例如：family 不推送窗口——子卡只本地签名提交，窗口期禁止插入其它发布切片>` | `<按依赖逆序前滚修复或 abort 未完成的 release run>` | `<为何需要协调窗口（不得用于推迟每卡 bump）>` |

**并发声明:** `<实现阶段可并发的卡组（实现写集互不相交）/ 全串行>`（G-10）

**发布者:** `<负责 C 组 bump/构建/安装/提交/推送/gh release create，并跟踪 D 组远端证据的唯一 Agent/人>`（ER-12：发布一律串行，禁止多 Agent 并发发布）

**交付路径:** `<直推 main / feature branch + PR（写明合并方式如何保留 ER-07 签名与 DCO）>`（ER-04 C 组 ⑧）

**审查者:** `<ER-05 的具名独立审查者>`

**发布窗口顺序:** `<按依赖与 REL-* 分组列出发布顺序；同一时刻只允许一张卡处于「已 bump 未完成推送 / 未触发 release」状态>`

并发执行时另需满足：实现写集不相交（G-10）。

### Phase 0: <基线冻结和消歧>

**目标:** `<本阶段目标>`

**进入条件:**

- `<前置条件>`

**退出条件:**

- `<阶段完成判据>`

### Phase 1: <实现第一个可发布切片>

**目标:** `<本阶段目标>`

**进入条件:**

- `<前置条件>`

**退出条件:**

- `<阶段完成判据>`

## 任务卡

任务 ID 使用稳定前缀，例如 `WS-01`、`RT-02`、`CP-03`（不得与「规范性 ID 与术语」中的保留编号冲突）。编号被引用后不重排；拆分出的新卡在所属 Phase 末尾追加新编号，因此**编号顺序 ≠ 执行顺序**，执行以「实施顺序」的依赖边和各卡 `Dependencies` 为准。废弃的编号保留并标记替代关系。

### 任务卡粒度规则（强制）

粒度是任务卡质量的第一判据：卡过大则无法 review、无法回滚、无法交给单个 Agent 完成；卡过碎则实现、测试与文档脱节，且每片都要付一次发布成本。新增或修改任务卡时必须逐条满足下列 `G-*` 规则。任一条不满足即为「粒度不合格」，必须在开工前拆分或合并，并同步实施顺序、依赖登记表、发布分组、追溯表、测试矩阵、里程碑、风险表的任务归属和修订历史。

- **G-01 单一行为轴与恢复模式（上限）:** 一张卡只承担一个**可独立恢复**的行为轴——该卡失败或需要撤回时，存在**单一已声明的恢复动作**，执行后系统停在一个自洽状态，不留半吊子中间态。这里的「恢复」不等于「一次 `libra revert`」：不可逆变更同样合格，只要恢复路径是单一且已写明的。禁止把「协议变更 + 容量门 + GUI 接入」「新增 macOS 后端 + 新增 Windows 后端」「新增能力 + 顺带重构既有实现」压进同一张卡。快速判据：`Description` 中出现两个以上并列的「并且 / 同时 / 顺带 / 以及」，先按「推荐拆分维度」拆。恢复形式必须在 `Rollback mode` 字段声明为四种模式之一：
  - `revert`：纯本地代码/文档变更，一次 revert 即完整撤销（默认）。
  - `forward-only`：已产生不可逆数据或迁移（状态库 schema、镜像存储布局、VM 磁盘格式），只能前滚修复；必须写出数据不变量、恢复验证命令和用户影响，**不得**为了凑「可 revert」而设计不安全的降级迁移。
  - `compensating`：对外部服务已有副作用（发布、registry 推送、远端写入），撤销靠补偿动作；必须写出补偿命令与幂等键。
  - `immutable-release`：已发布 artifact 不可撤回，只能发新版本；必须写出降级指引与兼容窗口。
- **G-02 完整可交付（下限）:** 一张卡必须是一个自洽的可验收增量。同一行为轴的实现、测试、文档、兼容矩阵与索引同步是**同一张卡**的验收内容，禁止拆成「实现卡 / 补测试卡 / 补文档卡」。只有当被拆出的部分本身就是独立可恢复的行为轴（G-01 意义上：独立迁移、独立 deprecation 收口、独立性能门、独立 GUI 切面、独立平台后端、跨计划移交）时才允许单独成卡。
- **G-03 条目上限与计数口径:** 上限按 `Task type` 取值，计数按**独立判据**而非行数。ER-04 的强制门（fmt / clippy / 全量测试 / 表面门）和 ER-06/ER-06a 由本卡公开行为变更触发的同卡必需文档同步门**不计入**本条的任务卡特有 `Acceptance criteria` / `Verification` 计数；每个受影响文件仍须在 `Docs and compatibility impact` 与 `Implementation write set` 逐文件列明并留下逐文件验收证据，独立文档任务与本卡特有的文档语义判据仍计数。`Verification` 的 G-03 计数只登记本卡特有的判据：

  | Task type | AC 上限 | Verification 上限 |
  |---|---|---|
  | `implementation` / `migration` / `removal` | 8 | 8 |
  | `spike` | 8 | 8 |
  | `docs` / `audit` / `handoff` | 20 | 20 |
  | `release` | 12 | 12（只计聚合守卫、release note、兼容证据等本卡特有项） |

  计数细则：
  - AC 按「独立 pass/fail 谓词」计。一条 checklist 内用「且 / 并且 / 以及 / 同时」连接的多个可分别失败的断言按多条计；嵌套子列表逐项计；表格行逐行计。逐平台分别判定的同一断言按平台数计。
  - Verification 按「独立验证门」计。判据是「是否构成一次独立的通过/失败判定」：环境准备前缀（`source .env.test`、`MIDWAY_*=1` 赋值、`cd`、`export`）与其后的命令合计为**一门**；一条命令中的多个 `--test` target 分别计；`&&` 串联两个都会独立判定的验收命令按两门计；D 组 CI 矩阵中每个被登记为本卡特有判据的平台 job 分别计；手工证据按项计。
  - 超限视为多轴信号，必须拆卡，**不得**通过合并长句、塞进表格或改写成「等等」来规避。
  - 文档 / 审计 / 索引-only 卡的条目是清单项、不构成独立行为轴，故适用 20 条上限；这类卡仍受 G-01 约束，且必须在任务卡 `Deliverables` 字段登记产物范围（具体文件清单）——这是常规登记，不是例外，无需进 waiver 表。需要突破本表上限时，只能在 waiver 白名单登记 `EX-*`（具名审批），不得私自改写分母。
- **G-04 规模上限（可计数）:** `Estimated scope` 的开工态只允许 `S` 或 `M`。`L`/`XL` 只能作为「必须再拆」的中间标注，计划成稿后不得存在 L/XL 卡。计数**只统计行为实现落点与生产文件**，不统计「随附同步集」：
  - **计入**：承载本卡行为变更的生产代码落点与文件（各 crate 的 `src/**`、状态库迁移文件、GUI 源码、打包脚本等）。
  - **不计入（随附同步集）**：本卡自己的测试文件与 fixture、按 GC-05/ER-06 强制同步的文档集（用户文档各语言副本、`docs/development/**`、`COMPOSE_COMPATIBILITY.md`、`docs/error-codes.md`）、测试索引（`tests/INDEX.md`、`Cargo.toml` 的 `[[test]]`）、以及 ER-08 的版本面集合。这些是每张卡的固定成本，不构成粒度信号；但仍要在写集字段中如实列出（文档/测试进 `Implementation write set`，版本面进 `Release write set`）。
  - **仓库根文件**（workspace 根 `Cargo.toml`、`COMPOSE_COMPATIBILITY.md` 等）按「单个文件」计，不各占一个落点；若某张卡的行为变更**就发生在**根文件本身（例如改 `build.rs` 逻辑或 workspace lint 配置），则该文件计为一个落点。
  - `S`：≤ 2 个行为落点、≤ 3 个生产文件，无 schema / 协议 / 公开接口变更。
  - `M`：≤ 4 个行为落点、≤ 12 个生产文件，最多一处公开行为或接口变化，仍是单一行为轴。
  - 超出 `M` 的计数即为 L：默认必须拆分。确实不可拆的机械变更（全仓重命名、批量删除、格式化、编译/类型系统强制的枚举或 trait 同型接线、跨文件同型 API 机械替换）可在「字段全局默认与例外」的 waiver 白名单中登记 `EX-*`（需具名审批人与 review 轮次），写明为何不可拆、如何 review、如何恢复；此时该卡 `Estimated scope` 写 `L-exception:EX-<n>`，这是全文唯一允许出现 `L` 字样的形式，`XL` 永不允许。
  - 把 `crates/`、某 crate 的 `src/` 整体、`tests/`、`docs/` 或仓库根算作「一个落点」是规避行为，按「粒度反模式速查」的「落点注水」处理。
- **G-05 Agent 可独立执行:** 一张卡必须能在不阅读其它卡正文的前提下被执行：`Current evidence` 给出可核对的 `file:line` 锚点，`Acceptance criteria` 自洽可判定，`Verification` 是可直接复制执行的确切命令，`Dependencies` 只引用「依赖登记表」中的 `DEP-*` / 任务 ID。禁止「见上文」「同上一卡」式跨卡隐式约定；确属跨卡共享的约定要提升为全局工程约束或 ADR。
- **G-06 依赖闭合且无环:** 依赖必须有向无环。本计划内依赖直接引用任务 ID；跨计划与外部前置（含上游 `rk8s` revision、平台 SDK、签名证书）必须先在「依赖登记表」登记为 `DEP-*` 再引用，不得在卡内自由描述。互相等待、循环依赖、以及「等某个 Phase 整体完成」都是拆分错误——把依赖收敛到具体前置卡。「实施顺序」的依赖边与各卡 `Dependencies` 必须一致；不一致时以「实施顺序」为准并当场修正卡片。
- **G-07 发布切片对齐（按任务类型）:** 默认「一张卡 = 一个发布切片」（独立 review + ER-04 门 + **本卡 `patch + 1`** + 提交 + 推送 + **`gh` 触发 `release.yml`**）。适用范围按 `Task type`（G-11）区分：`implementation` / `migration` / `removal` 必须走完整发布切片（含 ER-08）；`docs` / `audit` / `spike` / `handoff` 卡不 bump 版本、不产出 artifact，`Release boundary` 写 `no-release` 并说明其产物随哪次提交或发布进入用户可见渠道；`release` 卡本身就是发布点（家族卡的唯一发布点必须是 `release` 卡，见 G-08）。任何「多卡合并发布」都是例外，必须在「发布分组与并发窗口」登记 `REL-*`：成员、唯一发布点、窗口期禁止插入的内容、失败时的逆序回滚顺序。例外必须先修订计划并通过 ER-05 review 才可开工，**不得**在开工时凭笔记临时合并；且例外**不得**用来推迟每卡的 `patch + 1`（见 G-07a）。冷启动期按 ER-08 冷启动例外执行。
- **G-07a 批量发布组（`batch-release child`）——版本推迟禁止:** 不允许成员「推送但不 bump、收口时一次发版」，该口径与 ER-08「每卡 `patch + 1` + `gh` 发布」冲突。计划不得把 `batch-release child` 写成「不 bump / 不 tag / 不产 artifact」。若仍需 `REL-*` 协调窗口（例如串行化 R 写集），成员卡必须各自执行完整 C 组（含 bump、工具链刷新 `Cargo.lock`、`gh release create`）；发布点卡若存在，只做聚合证据与窗口收口，**不得**替成员补做它们跳过的 patch bump。
- **G-08 家族卡（不可分割变更的唯一出路）:** 当一次公开 surface 删除、或状态库 schema 与 reader 必须同时上线、或 IPC 协议服务端与 GUI 客户端必须同版本上线这类变更确实无法切成可独立发布的切片时，用「家族卡」表达：拆成多张各自 review、各自通过全部适用 ER-04 门、各自本地签名提交的子卡，共用一个唯一发布点卡；**该发布点卡的 `Task type` 必须是 `release`**（不引入新行为，只做版本、构建、安装、聚合守卫与发布证据），以保证它在 ER-04 的 B 组中唯一命中 `release` 行。家族内子卡仍受除 G-07 外的全部 `G-*` 约束；子卡 `Release boundary` 写 `family child of REL-<n>`，发布点卡写 `family release point of REL-<n>`，家族边界与「不推送窗口」写进 `REL-*` 登记；家族内部未完成的可写入口不得被子卡推向 `main`。
- **G-09 拆分协议:** 拆分已被引用的卡时，原编号保留给主轴，新子卡在所属 Phase 末尾追加新编号，不重排既有编号。原卡必须写明「拆出 `<ID>`、`<ID>`」，新卡写明「自 `<ID>` 拆出」，并同步实施顺序、依赖登记表、「发布分组与并发窗口」、追溯表、测试矩阵、里程碑、风险表、`plan-status.md`，以及「修订历史」中的一行（时间、原因、原卡、新卡、受影响引用；时间格式为 `YYYY-MM-DD HH:MM:SS UTC`）。
- **G-10 写集与并发:** 写集分三类，每张卡必须声明前两类（第三类由 ER-12 统一定义，卡内不重复）：
  - **`Implementation write set`（I）**：承载本卡行为的代码、测试、文档文件。
  - **`Release write set`（R）**：ER-08 的版本面集合、由工具链刷新的 `Cargo.lock`、release artifact。对所有会发版卡相同；`family child`、`no-release` 与冷启动期卡写 `N/A`，但二者的推送边界不同：
    - `family child`：不 bump、不产版本 artifact；只做精确本地签名 + DCO 提交，**在家族唯一发布点（`family release point`）集成之前不得单独推送 `main`**（G-08 的「不推送窗口」），其 C/D 覆盖继承自该发布点。
    - `no-release`（`docs` / `audit` / `spike` / `handoff`，含冷启动期文档/计划卡）：不 bump、不建 tag、不触发 `release.yml` 或任何 artifact 推送；计划允许其独立交付时，其提交可按 ER-04 C 组 ⑦～⑧ 逐卡推送到 `main`——`no-release` 的「不推送」只指不推送发布面，不禁止向 `main` 推送本卡提交。`batch-release child` 必须声明完整 R（与 `independent` 相同），不得写 `N/A` 以推迟 bump。
  - **协调写集（C）**：计划级的发布顺序与窗口记录（「发布分组与并发窗口」的发布者、发布顺序、`REL-*` 登记）。由 ER-12 的单一发布者串行维护，**不计入**任何卡的 I 或 R，也不参与并发判定。

  冲突规则：
  - **I–I 相交** → **禁止并发，无豁免通道**（G-10 不在 waiver 白名单内）：只有两个合法出路——补一条顺序依赖边，或把相交部分合并到唯一集成卡。共享的 core 模型 / 契约 crate 与 workspace 根 `Cargo.toml` 是高频相交点，计划应优先把它们的改动收敛到专门的契约卡。
  - **I–R 相交**（某卡把 `Cargo.toml` 或某个打包清单当行为落点，而它同时属于别的卡的 R）→ 在**已声明的串行发布窗口**内（ER-12），该窗口对 R 内文件是写锁：其它卡不得在此期间修改这些文件，必须等窗口结束或补顺序边。
  - **R–R 相交** → 由 ER-12 的串行发布窗口顺序化，不构成并发禁止条件。
  - `Files likely touched` 是估计值，并发判定以 `Implementation write set` 为准。
- **G-11 任务类型:** 每张卡必须声明 `Task type`，不同类型适用不同粒度口径：
  - `implementation`：默认类型，全部 `G-*` 条款全量适用。
  - `migration`：状态库 schema / 存储布局 / VM 磁盘格式迁移，`Rollback mode` 通常为 `forward-only`，必须有前滚验证与故障注入用例（迁移中途崩溃、磁盘满、旧二进制读新数据）；另必须按 GC-13 逐项登记状态角色、迁移作用域 allowlist、对应 schema 版本记录与旧/新二进制兼容判定，并以隔离根目录 fixture 证明本迁移不会推进其它角色的版本或改变其语义。
  - `removal`：公开 surface 删除（CLI 命令/flag、`--json` 字段、IPC 消息、错误码、Compose 字段支持），通常进入家族卡（G-08），必须先有 deprecation 窗口证据。
  - `spike`：探索/验证（例如 GUI 技术栈、macOS 虚拟化引擎、Windows WSL2 策略的可行性），**不得**改动生产代码。必须写出待回答的问题、时间箱、产物（结论 + ADR 或缺口登记）、go/no-go 退出标准与后续承接卡；不适用 G-04 的文件计数，`Estimated scope` 按时间箱判定：`S` ≤ 0.5 人日、`M` ≤ 2 人日，超出即拆成多个问题或直接转 ADR / `implementation` 卡。
  - `audit` / `docs`：只读核对或文档收敛，按 G-03 的文档-only 口径执行。规模上限按**产物文件数或人日**判定（不适用 G-04 的生产文件计数）：`S` ≤ 5 个产物文件或 ≤ 0.5 人日；`M` ≤ 15 个产物文件或 ≤ 2 人日；超出即拆卡。随代码卡强制同步的文档仍按 G-04 的随附同步集处理，不计入这里。
  - `release`：发布点卡，不引入新行为；只做版本、构建、安装、聚合守卫与发布证据。
  - `handoff`：跨计划移交，默认 `no-release`。**移入**（本计划承接他人）在「依赖登记表」登记 `direction: incoming`；**移出**（本计划把范围交给别的计划）登记 `direction: outgoing`，并写明接收方计划、移交日期、本计划不再重做的部分，以及接收方未接手时的回落处理。

#### 推荐拆分维度

超限卡按下列维度之一切开；切完每片仍须独立满足 G-01（单一行为轴 + 已声明的恢复模式）。

| 维度 | 切法 | 典型结果 |
|---|---|---|
| 数据 / 状态轴 | 状态库 schema 扩展 → 写入幂等与持久化 → 读取投影与崩溃恢复 | 3 张卡 |
| 协议轴 | IPC / 事件流协议版本与协商 → 容量 / 背压与性能门 → 消费端（CLI / GUI）接入 | 3 张卡 |
| 表面轴 | core runtime → 机器接口（`--json` / 事件 / 错误码） → GUI 视图或组件 | 2–3 张卡 |
| 平台轴 | 平台无关契约与 fake 后端 → Linux 原生后端 → macOS microVM 后端 → Windows WSL2 后端 | 每平台一卡 |
| Compose 字段轴 | 解析与校验 → 合并与插值 → 编排语义（依赖、健康检查、重启） → 兼容矩阵登记 | 按字段族分卡 |
| 生命周期轴 | 新实现上线 → 默认切换 → deprecation shim → 物理删除 | 按发布窗口分卡 |
| 安全轴 | IPC 身份与请求边界 → 宿主挂载 / 进程 posture → 敏感信息 redaction | 每轴一卡 |
| 清理轴 | 公开 surface 删除（家族卡） → 内部模块退场 → 依赖摘除 | 家族卡 + 普通卡 |

#### 粒度反模式速查

| 反模式 | 症状 | 处理 |
|---|---|---|
| 巨型卡 | `Estimated scope` = L；AC > 8；Description 含多个并列目标 | 按「推荐拆分维度」拆分（G-01/G-03/G-04） |
| 多平台捆绑 | 一张卡同时新增或改写两个以上平台后端 | 按平台轴拆分，平台无关契约先行（G-01） |
| 碎片卡 | 「补测试」「补文档」「改个字段名」单独成卡 | 合并回所属行为轴（G-02） |
| 多轴伪装 | 把多条 AC 合成一条长句、塞进表格或写「等等」以压到 8 条以内 | 按独立谓词还原计数后重新判定（G-03） |
| 落点注水 | 把 `crates/`、某 crate 的 `src/` 整体或仓库根算作「一个落点」以保住 S/M | 按目录级落点重新计数（G-04） |
| 隐式依赖 | Description 写「按 X 卡的约定」而 X 卡未交付该约定 | 写进本卡，或提升为全局约束 / ADR（G-05） |
| 幽灵验收 | `Verification` 只写全量 nextest，或零命中守卫不区分 `rg` 退出码 `1` 与 `>1`，或以本机结果冒充其它平台 | 指定 crate、target 与 test fn；按「Verification 判定口径」的退出码模板重写；其它平台登记 D 组矩阵 job（G-05） |
| 悬空依赖 | `Dependencies` 写「Phase N 完成」或自由描述外部前置（如「等 rk8s 更新」） | 收敛到具体前置卡 ID / `DEP-*`（G-06） |
| 假回滚 | 已发布或已迁移数据的卡仍写「一次 revert 撤销」 | 按实际选 `forward-only` / `compensating` / `immutable-release`（G-01） |
| 并发冲撞 | 两张无依赖的卡实现写集相交（常见于 core 模型 crate、workspace 根 `Cargo.toml`） | 只有两条出路：补顺序边，或合并到唯一集成卡（G-10 不可豁免）。版本面争用不算并发冲突，由 ER-12 的串行发布窗口处理 |
| 顺手合并 | 多张卡凭开工笔记合成一次发布 | 登记为 `REL-*` 家族卡，或拆回独立发布切片（G-07/G-08） |

#### 字段全局默认与例外

计划在本节声明字段的全局默认值后，任务卡中**取默认值的字段可以整行省略**，或写 `Inherited`；只有偏离默认的字段才在卡内展开并在下表登记。`Task type`、`Lifecycle / Acceptance`、`Docs and compatibility impact`、`Rollback mode`、`Implementation write set`、`Version increment`、`C/D coverage from`、`Granularity` 摘要行是每卡必填，不可省略；`Release write set` 可写 `Inherited` 或 `N/A`；`Deliverables` 对 `docs` / `audit` / `spike` / `handoff` 卡必填；`Platform set` 对触及运行时、打包或 GUI 的卡必填。

- **Release boundary 默认:** `<每张卡独立发布切片 / 冷启动期 no-release（ER-08）/ 其它>`
- **Task type 默认:** `<implementation / 其它>`
- **Version increment 默认:** `<patch / 冷启动期 N/A（ER-08）>`
- **Rollback mode 默认:** `<revert / 其它>`
- **Platform set 默认:** `<linux, macos, windows / 平台无关 / 其它>`
- **Migration and rollback 默认:** `<N/A：无状态库或存储布局迁移 / 其它>`
- **Security and privacy 默认:** `<继承 GC-07、GC-11、GC-13 / 其它>`
- **Performance budget 默认:** `<继承 GC-10 / 其它>`

**默认覆盖**（不是例外，只是取了非默认值，无需审批）：

| 任务 | 偏离的字段 | 取值与理由 |
|---|---|---|
| `<ID>` | `<Rollback mode>` | `<forward-only：状态库迁移不可逆，前滚修复 + 一致性校验>` |
| `<ID>` | `<Docs and compatibility impact>` | `<仅内部开发文档，无用户命令文档变化>` |

**规则 waiver（`EX-*`，需具名审批）**：可豁免的规则是**白名单**，只有下表各项；`G-01`、`G-02`、`G-05`、`G-06`、`G-07`、`G-08`、`G-09`、`G-10`、`G-11` **永不可豁免**（它们是可 review、可恢复、可并发的前提）。

| 可豁免项 | 允许的理由范围 |
|---|---|
| G-03 条目上限 | 清单型产物（文档 / 审计 / 索引）确实需要超过本类上限，且已写明产物文件清单 |
| G-03 条目上限（**门族型验收**） | `implementation` 或 `migration` 卡（两者上限同为 8）的验收本质是**同一恢复轴上的机械门族/fixture 清单**（例如同一 Compose 字段族的规范 fixture、同一运行时契约在 fake 后端上的逐方法门、同一 schema 的逐表投影门），逐门计数必然超过本类上限，而按门拆卡会违反 G-01/G-02 与「碎片卡」反模式。准入条件（缺一不可）：① 每个门都是**可复制执行的具名命令**，失败即整卡不达标；② 门族清单在卡内「判据规范（非计数正文）」块逐条枚举；③ 分子如实写作 `n/上限@EX-ID`，不得以合并长句掩盖；④ 门族增减时同批更新 waiver 行与粒度审计表 |
| G-04 规模上限（`L-exception`） | 不可拆的机械变更：全仓重命名、批量删除、格式化、编译/类型系统强制的枚举或 trait 同型接线、跨文件同型 API 机械替换 |
| ER-07 签名要求 | 仓库策略层面的具名豁免（sign-off-only） |

| 例外 ID | 任务（或 `ALL/<作用域>`） | 豁免项 | 理由与补偿措施 | Approver | Review round | 证据 | 有效期 |
|---|---|---|---|---|---|---|---|
| EX-01 | `<ID>` | `<G-03 条目上限>` | `<文档-only 卡，产物范围 = docs/commands/<cmd>.md 各语言副本；补偿 = 逐文件 checklist>` | `<具名审批人>` | `<R-n>` | `<file:line / review 结论>` | `<本计划内 / 至 YYYY-MM-DD>` |
| EX-02 | `<ID>` | `<G-04 规模上限>` | `<全仓重命名不可拆；review = 逐目录 diff 抽检 + 守卫用例；恢复 = revert 单提交>` | `<具名审批人>` | `<R-n>` | `<命令与守卫用例>` | `<本计划内>` |

#### 任务卡粒度审计表

计划成稿与每次规范性修订后填一次，逐卡汇总各卡 `Granularity` 行，便于机械核对与脚本校验。判定规则：任一列不达标即不得开工；`AC` / `VER` / `scope` 列超限时必须带 `@EX-ID` 或 `L-exception:EX-n`，且该 `EX-*` 必须同时满足：存在于 waiver 表、`任务` 列等于引用它的卡（或显式写 `ALL/<作用域>` 的计划级豁免）、`豁免项` 等于被超限的那条规则、理由落在白名单、且仍在有效期内。任一条不满足仍判为不达标。

| 任务 | type | axis | recovery | complete | self-contained | AC | VER | landing / prod-files | scope | platforms | deps | writeset | release | split-from | exception |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| `<ID>` | `<Task type>` | `<行为轴>` | `<恢复动作>` | `<yes>` | `<yes>` | `<n/上限[@EX-ID]>` | `<n/上限[@EX-ID]>` | `<n>/<n>` | `<S/M/L-exception:EX-n>` | `<linux,macos,windows/agnostic>` | `<TASK-ID/DEP-ID/none>` | `<no-overlap/序列化于 ID>` | `<independent/batch-release child/batch-release point/family child/family release point/no-release>` | `<ID/N/A>` | `<EX-ID/N/A>` |

#### Verification 判定口径

- **零命中守卫必须区分「无命中」与「命令失败」。** `rg` 的退出码是 `0` = 有命中、`1` = 零命中、`>1` = 执行失败（非法正则、路径不存在、I/O 错误）。`! rg …` 和 `if rg …; then exit 1; fi` 都会把 `>1` 误判为通过，**不得**单独作为证据。裸 `rg …; rc=$?` 也不行——在 `set -e` 下零命中会让脚本在取 `$?` 前就退出。使用下列模板（三条分支在 `bash -e` 与 `zsh -e` 下均成立）：

  ```bash
  if rg -n "<pattern>" <paths>; then
    echo "FAIL: forbidden pattern found"; exit 1
  else
    rc=$?
    if [ "$rc" -ne 1 ]; then echo "ERROR: rg failed with exit $rc"; exit "$rc"; fi
    echo "OK: zero hits"
  fi
  ```

- 「只允许 allowlist 命中」类守卫必须逐条比对固定 allowlist，并在任务记录中附命中 diff。
- 仅用于定位符号的 `rg` 必须注明「锚点定位用，非判据」。
- 本任务新增的 test fn / 场景过滤必须标 `(new)`，并确保其所属 `--test` target 已存在，或在同卡内注册（需要时在 `Cargo.toml` 增加 `[[test]]`）并同步 `tests/INDEX.md`。
- 平台限定的判据必须写明平台与执行位置：`[local:<platform>]` 表示本机执行，`[D:<workflow>/<job>/<matrix>]` 表示由 D 组 CI 矩阵取得；不得只写命令而不写平台。
- 全量 nextest 不能替代任务指定用例（ER-04）；反过来，指定用例也不能替代计划完成前的全量门（见「完成判据」）。
- 本卡执行阶段是否需要跑全量，按 ER-13 判定并写在 `Full-suite trigger` 字段；`Verification` 只登记本卡特有判据，**不要**把 `cargo nextest run --all --no-fail-fast --retries 2` 当作本卡判据行登记（它要么由 ER-13 的触发条件带出，要么由收口阶段的全量门覆盖）。

### Task <ID>: <任务标题>

**Task type:** `<implementation | migration | removal | spike | audit | docs | release | handoff>`（G-11）

**Lifecycle / Acceptance:** `<pending | in-progress | blocked | done>` / `<空 | locally-accepted | remote-pending | complete>`（ER-04；两者正交，`done` 以 `complete` 为前提）

**Description:** `<要做什么、为什么、现实影响。一句话点明本卡唯一的行为轴。>`

**Out of scope:** `<逐项列出本卡明确不做的内容，每项标注状态：「由 <ID> 承接」/「尚未排期，重启条件 …」/「永久非目标，理由 …」。不得为了填表制造虚假承接关系（ER-03）。>`

**Platform set:** `<linux / macos / windows 的子集，或 agnostic；逐平台注明验收位置：local 或 D 组矩阵 job>`（GC-03；触及运行时、打包或 GUI 的卡必填）

**Current evidence:**

| 事实 | 证据 |
|---|---|
| `<当前实现或缺口>` | `<file:line / test / rk8s-dev/rk8s@<sha>:<path>>` |

**Acceptance criteria:**

- [ ] `<用户可见或系统行为判据>`
- [ ] `<机器输出 / IPC 消息 / 错误码 / schema 判据>`
- [ ] `<失败路径 / 边界条件 / 平台差异判据>`
- [ ] `<ER-06/ER-06a 同卡强制门：Docs and compatibility impact 清单中每个受影响文档均已交付并逐文件验收；不计入任务卡特有 AC 上限>`

**Verification:**

- [ ] `[local:<platform>] <exact command>`
- [ ] `[local:<platform>] <exact command>`
- [ ] `[D:<workflow>/<job>/<matrix>] <判据>`
- [ ] `<manual/sanitized evidence, if required>`

**Full-suite trigger:** `<none（执行阶段只跑本卡 focused 测试）| T-<n>: <命中依据> | N/A（no-release / family child 等不执行 C 组 ④ 的卡，或冷启动期）>`（ER-13；不计入 `Verification` 条目上限）

**Dependencies:** `<无 / 本计划 Task ID + 本卡消费的具体产物（接口、文件、测试） / 「依赖登记表」中的 DEP-ID>`（G-06）

**Deliverables:** `<docs / audit / spike / handoff 卡必填：产物文件清单（G-03 的产物范围登记位置）。代码卡写 N/A 或 Inherited。>`

**Implementation write set:** `<承载本卡行为的代码/测试文件或目录；ER-06/ER-06a 命中的文档须逐文件列出。并发判定只看这一项：与并发在跑的卡不得相交，相交时只能补顺序边或合并到唯一集成卡>`（G-10）

**Release write set:** `<Inherited（= ER-08 版本面集合 + 由工具链刷新的 Cargo.lock + release artifact）/ N/A（family child / no-release / 冷启动期）>`（不用于实现阶段并发分组；进入发布窗口后按 G-10 的 I–R / R–R 规则串行化）

**Files likely touched:** `<crates/.../src/...>, <crates/.../tests/...>, <docs/...>`（估计值；并发判定以 `Implementation write set` 为准）

**Docs and compatibility impact:** `<每卡必填：逐文件列出受影响的 CLI 命令文档（各语言副本）、Compose / GUI 用户文档、COMPOSE_COMPATIBILITY.md、docs/error-codes.md、docs/development/** 等；或 N/A + 基于当前源码/用户表面的理由；逐文件交付验收证据>`（ER-06a）

**Rollback mode:** `<revert | forward-only | compensating | immutable-release>`（G-01）

**Migration and rollback:** `<N/A 或状态角色、迁移作用域 allowlist、前滚步骤、数据不变量、恢复验证命令、用户影响>`（GC-13）

**Security and privacy:** `<N/A 或宿主挂载、IPC 权限、镜像校验、secret redaction、VM/容器隔离约束>`（GC-07）

**Performance budget:** `<N/A 或数据规模、复杂度、内存上界、UI 帧预算、空闲占用、wall-clock/benchmark 断言>`（GC-10）

**Estimated scope:** `<S / M / L-exception:EX-<n>（仅限已登记的不可拆机械变更）>`（G-04；`XL` 永不允许作为开工态）

**Version increment:** `<patch（默认：本卡完成后 PATCH + 1，无上限）| minor | major | N/A（no-release / family child / 冷启动期）>`（ER-08；会发版卡禁止用批量收口推迟 patch）

**Release boundary:** `<independent（默认：完整 C 组含 patch bump + gh 发布）| batch-release child of REL-<n>（不得免除 bump/发布；G-07a）| batch-release point of REL-<n>（仅聚合证据；不得替成员补做 bump）| family child of REL-<n>（k/n；不 bump）| family release point of REL-<n>（G-08 家族卡专用；在此点 bump + gh）| no-release（docs/audit/spike/handoff，或冷启动期）>`（合并发布须先按 G-07/G-07a 登记 `REL-*`）

**C/D coverage from:** `<self（自行执行 C 组）| <TASK-ID>（继承该发布点/收口点的 C 覆盖与其 D 组）>`（ER-04；`family child` 与未单独推送的 `no-release` 卡必填具体 ID，不得留空）

**Granularity:** `type=<Task type>; axis=<本卡唯一的行为轴>; recovery=<失败/撤回时的单一恢复动作与恢复后的自洽状态>; complete=<yes：实现+测试+文档+索引同步都在本卡内>; self-contained=<yes：不读其它卡正文即可执行>; AC=<n>/<上限>[@EX-ID]; VER=<n>/<上限>[@EX-ID]; landing=<n>; prod-files=<n>; scope=<S|M|L-exception:EX-n>; platforms=<linux,macos,windows|agnostic>; deps=<none|TASK-ID,…|DEP-ID,…>; writeset=<no-overlap|序列化于 TASK-ID>; release=<independent|batch-release child|batch-release point|family child|family release point|no-release>; split-from=<TASK-ID|N/A>; exception=<EX-ID[,EX-ID…]|N/A>`

字段与规则的对应：`type`→G-11，`axis`/`recovery`→G-01，`complete`→G-02，`AC`/`VER`→G-03（分母按 G-03 的 Task type 上限表取值：代码卡与 spike 为 8，`release` 为 12，docs/audit/handoff 为 20；ER-04 强制门与由本卡公开行为变更触发的 ER-06/ER-06a 同卡必需文档同步门不计入）。**超限只有一种合规写法**：`AC=21/20@EX-01` —— 分子超过分母时必须紧跟豁免该列的 `EX-ID`，否则审计判为不达标；一张卡可同时需要多个豁免，`exception` 用逗号分隔并逐个说明所豁免的列；`landing`/`prod-files`/`scope`→G-04，`platforms`→GC-03，`self-contained`→G-05，`deps`→G-06，`release`→G-07/G-08，`split-from`→G-09，`writeset`→G-10，`exception`→已登记的 `EX-*`。这一行是 `G-*` 的机器可核对摘要，ER-03 开工前逐字段核对；写不出来就说明卡还没拆干净。计划级汇总见「任务卡粒度审计表」。

## 测试矩阵

本表登记「本计划最终必须被覆盖到什么」，不是「每张卡都要跑完整张表」。执行阶段按 ER-13 只跑与本卡相关的行；整张表由收口阶段的全量门与 D 组 CI 矩阵统一覆盖。

| 类别 | 必须覆盖 | 平台 | Target / command |
|---|---|---|---|
| 单元 | `<纯逻辑、Compose parser、状态机、错误映射>` | `<agnostic>` | `<source .env.test && cargo nextest run -p <crate> --lib ...>` |
| 集成 | `<真实 CLI / IPC 工作流，以 fake 运行时后端执行>` | `<本机 + D 矩阵>` | `<source .env.test && cargo nextest run -p <crate> --test ...>` |
| Compose 兼容 | `<COMPOSE_COMPATIBILITY.md 所列字段 fixture、多文件合并、变量插值>` | `<agnostic>` | `<source .env.test && cargo nextest run -p <compose-crate> --test ...>` |
| 跨平台运行时与 VM | `<运行时契约、Linux 原生 / macOS microVM / Windows WSL2 后端、网络与挂载>` | `<逐平台>` | `<contract 测试 + feature/env gated 真实后端命令 + D 矩阵 job>` |
| GUI | `<视图模型、组件、事件订阅、错误展示>` | `<逐平台>` | `<source .env.test && cargo nextest run -p <gui-crate> ...>`；若含 Web 前端目录，另列其 `package.json` scripts（lint / test / build） |
| 迁移 | `<状态库前滚、旧/新二进制、故障注入、GC-13 隔离断言>` | `<agnostic>` | `<source .env.test && cargo nextest run ...>` |
| 安全 | `<路径穿越与符号链接逃逸、IPC 同用户隔离、镜像摘要校验、secret 脱敏、恶意输入上界>` | `<逐平台>` | `<source .env.test && cargo nextest run ...>` |
| 性能 | `<列表规模、日志流背压、启动时延、空闲占用、GUI 帧预算>` | `<逐平台>` | `<criterion / wall-clock 断言>` |
| live/gated | `<真实宿主运行时、外部 registry、签名/公证服务>` | `<逐平台>` | `<source .env.test && source .env.live-test && cargo nextest run --features <live-feature> ...>` |

## 追溯表

| 任务 | 来源/证据 | Midway 落点 | 文档/兼容动作 | 指定测试 |
|---|---|---|---|---|
| `<ID>` | `<file:line / issue / rk8s-dev/rk8s@<sha>:<path> / plan-long 编号>` | `<crates/.../docs/...>` | `<用户文档、COMPOSE_COMPATIBILITY.md、docs/error-codes.md>` | `<target::test_fn>` |

## 里程碑验收与回滚

| 里程碑 | 完成条件 | 发布/证据 | 回滚或前滚 |
|---|---|---|---|
| M0 | `<基线冻结>` | `<commit/test/doc>` | `<N/A>` |
| M1 | `<首个可发布切片>` | `<version/test/review/CI 矩阵>` | `<rollback/forward fix>` |

### 故障恢复矩阵

| 故障点 | 可接受残留 | 恢复动作 | 禁止结果 |
|---|---|---|---|
| `<镜像层解包中途崩溃>` | `<临时目录中的未完成层>` | `<启动时按内容摘要校验并清理未提交临时目录>` | `<半解包层被当作有效层 / 内容寻址不一致>` |
| `<Compose up 中途失败>` | `<已创建但未启动的部分服务>` | `<按状态库记录幂等重试或 down 回收>` | `<孤儿容器/VM/端口占用 / 状态库与实际不一致>` |
| `<Daemon / VM 进程崩溃>` | `<残留 socket、PID 文件>` | `<校验进程身份后接管或清理；重建 socket>` | `<误杀复用 PID 的无关进程 / 静默成功>` |

## 风险登记

| 风险 | 影响 | 缓解 | 任务 |
|---|---|---|---|
| `<风险>` | `<高/中/低 + 影响（注明平台）>` | `<测试/设计/门禁>` | `<ID>` |

## 性能与容量摘要

| 操作 | 单次成本 | 累积成本 | 预算/上限 | 平台 | 验证 |
|---|---|---|---|---|---|
| `<操作>` | `<O(...)>` | `<O(...)>` | `<阈值>` | `<linux/macos/windows>` | `<测试/benchmark>` |

## 兼容与文档收口

- [ ] `COMPOSE_COMPATIBILITY.md` 已同步（字段分级与逐平台标注），或说明 `N/A`。
- [ ] 受影响 CLI 命令的用户文档（全部语言副本）已同步，或说明 `N/A`。
- [ ] Compose / GUI 用户文档已同步，或说明 `N/A`。
- [ ] `docs/development/**` 相关开发文档（含 IPC / 事件流协议说明）已同步，或说明 `N/A`。
- [ ] `docs/error-codes.md` 已同步（新增 `MW-<DOMAIN>-<NNN>` 均已登记），或说明 `N/A`。
- [ ] `tests/INDEX.md` 已同步（含平台集与 feature/env gate），或说明 `N/A`。
- [ ] `Cargo.toml` `[[test]]` / `required-features` 已同步，或说明 `N/A`。
- [ ] [`plan-long.md`](plan-long.md)「日期与 Issue 计划索引」或 `MW` / `DC` / `UI` / `SB` 能力状态已同步，或说明 `N/A`。
- [ ] [`plan-status.md`](plan-status.md) 计划一览与逐卡状态已同步。

## 独立评审记录 (Review log)

Result 只允许 `PASS` 或 `FAIL`。`FAIL` 必须列出 P0/P1 条目并在下一轮复审关闭；P2 可由具名责任人书面接受为 residual risk，但不改变本轮 `FAIL` 记录（ER-05）。审查者须在每行具名，且不得是被审内容的实现者。

| Round | Reviewer | Scope | Result | P0/P1 | P2 处置 | Evidence |
|---|---|---|---|---|---|---|
| R1 | `<具名审查者>` | `<files/tasks + 被审树 SHA>` | `<PASS / FAIL>` | `<条目与关闭状态>` | `<修复 / 具名接受人>` | `<test commands / 复审轮次>` |

## 非目标与延后项

| ID | 延后内容 | 原因 | 重启条件 | 承接位置 |
|---|---|---|---|---|
| DEFER-01 | `<内容>` | `<原因>` | `<何时重启>` | `<plan / ADR / plan-long.md 能力编号>` |

## 完成判据

计划只有在以下条件全部满足后才能标记完成：

- [ ] 所有任务卡满足粒度规则 `G-*`：无未登记的 L 例外、无 XL 卡、无碎片卡、无未登记的合并发布例外、实现写集冲突均已消解；「任务卡粒度审计表」已填齐。
- [ ] 所有非延后任务的 acceptance criteria 已满足，且 `Lifecycle=done` **且** `Acceptance=complete`（ER-04）。任何停在 `remote-pending` 的卡都必须先取得其 D 组远端后置门的绿色证据。任何仍为 `blocked` 的任务都必须先解除阻塞（`blocked` → `in-progress` → 完成剩余动作 → `done`）或按 `DEFER-*` 正式延后，不得带着 `blocked` 通过完成门。
- [ ] 所有任务的 Verification 命令已运行并记录结果（含逐平台判据的执行位置）。
- [ ] **计划完成门 / 全量收口门（ER-13；区别于每卡 focused gate）**：在全部任务卡完成后运行一次 —— `cargo +nightly fmt --all --check`、`cargo clippy --all-targets --all-features -- -D warnings`、`source .env.test && cargo nextest run --all --no-fail-fast --retries 2` 全绿（live/gated 用例未设置 env 时打印 skipped 可接受，失败不可接受）；若含 Web 前端目录，其 `package.json` scripts 的 lint / test / build 已通过；改动 feature-gated 代码时，写明实际 feature/target/env 的命令已通过（不得留未替换占位符）；平台集中其余平台的 CI 矩阵在计划最终提交上全绿。冷启动期纯文档计划写 `N/A（冷启动期：仓库尚无 Cargo.toml）`。
- [ ] **全量收口门暴露的 Bug 已全部处理（ER-13）**：定位到本计划的失败已前滚修复，并已**重跑全量至全绿**；判定为既有失败的用例已附「计划基线 commit 上同样失败」的复现证据并登记 `FIX-*` 或 `DEFER-*`。不得带着红色全量结果通过完成门。
- [ ] 必要的用户文档 / `COMPOSE_COMPATIBILITY.md` / `docs/error-codes.md` / 测试索引更新已完成。
- [ ] 必要的 migration、rollback、failure-recovery 验证已完成；每张卡的 `Rollback mode` 都已被实际验证或记录为不可验证的原因。
- [ ] 独立评审最终结论为 `PASS`，P0/P1 全部关闭；仅 P2 residual risk 允许保留，且有具名接受人（ER-05）。
- [ ] 如有发布要求：每张会发版卡已 `patch + 1`（或声明的 minor/major）、版本面集合一致（以版本面 parity 守卫 target 为准）、`Cargo.lock` 仅由工具链刷新、构建/安装/提交/推送完成，且已用 `gh release create v<version>`（或等价 tag push）触发 `release.yml` 并取得 GitHub Release 产物证据（ER-08）。冷启动期 `no-release` 卡写 `N/A` 并注明 ER-08 冷启动例外。
- [ ] 所有提交已通过 ER-07 同一提交的签名头与 DCO trailer 校验；无 `commit -a`、无 force 推送；无关脏状态（如 `.libraignore`）未被暂存（GC-12）。
- [ ] 「修订历史」已记录成稿后的全部规范性变更（G-09）。
- [ ] 本计划未新建证据文件或证据文件夹；验收摘要、计数、SHA-256、run ID、门结果与快照都写在本计划文件内；采用终止链末端例外的，其预登记协议已写入正文。
- [ ] [`plan-status.md`](plan-status.md) 与 [`plan-long.md`](plan-long.md) 相关状态或「日期与 Issue 计划索引」已同步，或明确 `N/A`。
