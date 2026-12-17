# Midway 长期功能规划

## 文档职责与维护协议

本文维护长期能力组合与依赖路线图，供维护者判断值得解决的问题、架构边界和验收条件。发布日期、负责人和逐项任务由日期计划承接。具体实现、迁移和选型实验进入 `plan-YYYYMMDD[-<words>].md`，涉及长期取舍时链接对应 ADR。

| 状态 | 含义 |
|---|---|
| 候选 | 有问题线索，但 Midway 缺口、架构适配或证据尚不足。 |
| 已验证 | 已对照外部参照与 Midway 当前源码、测试基线，确认问题与可执行缺口。 |
| 已排期 | 已有日期计划明确承接范围，并从本文链接。 |
| 实施中 | 日期计划已有合入切片，长期完成判据仍有未完成项。 |
| 已实现 | Midway 自身代码、测试、用户与兼容文档及发布证据共同证明全部完成判据已满足。 |
| 历史封存 | 曾满足完成判据并有发布证据，对应产品面随后正式拆除。保留历史证据，重新启动须重新评估。 |
| 已替代 | 原问题仍有效，记录承接该问题的新编号或机制。 |
| 不采纳 | 经审计确认不适合 Midway，保留编号与理由。 |

2026-12-10 初始化时，Midway 基线为 `main@7be08f94470380f9482fe04e9ee8082ea851ebb997e58902b5ee5bc7d54f7868`，初始提交仅含 README、许可证和忽略规则。同日完成首份治理提交后，`main` 基线为 `3900f0d80cbe553dfb86c2dc3e55561272432521f0ce4ff1cf3e97b0104cc146`，已签发并批准 [`plan-template.md`](plan-template.md) `v1.0`，仍无 Rust workspace、源码、测试或 CI。上游代码仅提供来源与行为参照。进入「已实现」必须核对 Midway 同一交付版本的四类证据。

## 产品定位与规划原则

Midway 面向在 Linux、macOS 和 Windows 上用 Docker Compose 文件运行本地开发环境的人，提供轻量容器引擎、可脚本化的 CLI 和桌面 GUI。

1. 复用与解耦并行。优先评估 rk8s 的 OCI 类型和运行时契约，剥离 Kubernetes 控制面。
2. 机器接口先行。先冻结 Rust Core API、Daemon/IPC 契约、CLI `--json`、事件流和 `MW-*` 错误码，GUI 经同一接口操作。
3. 统一资源语义，按平台加速。Linux 采用原生 youki/libcontainer 路线，macOS 评估轻量 microVM，Windows 评估 WSL2/WSLC。
4. 从架构设计期支持 Compose，把多服务拓扑、网络、卷、健康检查与配置纳入资源模型。
5. 安全默认 fail-closed。挂载边界、同用户 IPC 或镜像校验失败即终止操作，凭据与 Secret 在诊断输出前脱敏。
6. 持久化资源身份、归属与操作进度，重启后对账，回收孤儿容器、VM 与端口转发进程。
7. 按需拉起 daemon 和 VM。以空闲内存、CPU、启动耗时与停机后的残留资源衡量轻量性。
8. 逐项核对 Midway 的代码与测试，记录已验证的缺口。上游更新只触发重新评估。

## 上游准备基线与生态参照

固定来源为 `rk8s-dev/rk8s@c862eea340b63aef22435614793cc668aa77b926`，提交时间 `2026-07-26T13:23:31Z`，核对日期 2026-12-10。下表的消费方式均待日期计划验证。[上游固定版本](https://github.com/rk8s-dev/rk8s/tree/c862eea340b63aef22435614793cc668aa77b926)

| 上游路径 | 已核对的资产与缺口 | 复用/消费方式评估 |
|---|---|---|
| `project/rk8s-oci` v0.1.0 | 独立 workspace，MIT OR Apache-2.0。ImageReference 解析与 Docker Hub 规范化、RegistryMirrorConfig、Digest/Descriptor、Platform、MediaType 和 tests/core.rs 均独立于运行时。 | MW-02 优先评估固定版本直接依赖，以平台选择与摘要校验测试约束升级。 |
| `project/rk8s-runtime-api` v0.1.0 | 独立 workspace，双许可证，publish = false。ContainerRuntime 覆盖 name/status/create/start/stop/delete/exec/inspect/list，含 ContainerId、Image/OciBundle/Rootfs 来源、ProcessSpec、请求、状态、能力枚举和 tests/runtime_contract.rs。缺挂载/卷、端口映射、网络、日志流、资源统计、交互 PTY attach/resize 与健康检查。 | MW-03 评估以固定源码依赖承接公共类型，在 Midway 适配层扩展并测试契约。 |
| `project/rkforge/src/commands/compose/{spec.rs,mod.rs,config.rs,network.rs}` | 原型支持 up/down/ps，描述项目、服务、卷、配置、网络与 Secret，含基础 depends_on、ConfigManager 与 NetworkManager。耦合 Linux libcontainer/libruntime/netavark。缺 environment/env_file、build、entrypoint、working_dir、user、restart、healthcheck、depends_on 条件、labels、profiles、资源限制、`${VAR:-default}` 插值与多文件 -f 覆盖合并。 | DC-01 评估提取独立解析 crate，DC-02/03 仅参照行为重建执行层。 |
| `project/rkforge/src/{image,pull,push,registry.rs,storage.rs,overlayfs}` | 使用 oci-client、dockerfile-parser、tar、flate2 处理拉取、推送、构建及镜像层存储。 | MW-02 评估提取内容存储 crate，隔离 Linux overlayfs。 |
| `project/rkforge/src/sandbox/`、`project/rkforge/docs/sandbox-design/architecture.md` | MicroVmSandboxBackend、LibkrunVmBackend 与 firecracker.rs 描述 create → boot → ready → exec → stop → remove。vsock 连接 shim、guest agent 与 guest-init。 | MW-05 参照生命周期与握手行为，实测宿主引擎后再定适配器。 |
| `project/libruntime` | youki/libcontainer v0.6.0、libcgroups 与 OCI bundle、卷辅助函数提供 Linux 原生操作。 | MW-04 评估 Linux 专用依赖，隔离 cgroup 与 bundle 类型。 |
| `project/rfuse3`、`project/libfuse-fs` | 跨平台 FUSE 支持 macOS 上的 macFUSE。`libfuse-fs` 已迁移至 `asyncfuse`，直接依赖版本为 `0.1.12`。 | MW-07 评估可选共享适配器，验证权限与宿主安装成本。 |
| `project/aardvark-dns`、`project/libnetwork`、`project/libcni` | 提供 Linux DNS 与容器网络组件。 | MW-07 按需消费 Linux DNS/网络能力，以独立接口表达宿主端口及项目隔离。 |
| `docs/refactoring_plan.md` | 将开发者 CLI rkforge 的 build/push/pull/run/compose 与 Kubernetes worker daemon rkl 分离。 | 参照职责划分，明确不引入 rkl 或集群控制面。 |

生态参照采用净室原则，从公开接口和可观察行为提出问题，以独立编写的样例验收。

| 参照对象 | Midway 应学的问题 | 不应照搬 |
|---|---|---|
| OrbStack | 冷启动后多久可访问服务，退出后资源能否回收？ | 专有实现与未经同条件测量的性能指标。 |
| Docker Desktop | 同一 Compose 项目在三端的端口、卷和错误提示是否一致？ | 专有扩展市场与账户依赖。 |
| Podman Desktop | 后端能力不可用时，界面如何解释并恢复？ | 通用集群管理与插件平台。 |
| Colima / Lima | 宿主目录共享、端口转发与 VM 停机如何验证？ | 让开发者手工管理整套 VM 配置。 |
| Apple Container | 宿主与 Linux guest 的资源和故障边界如何呈现？ | 将单平台 API 暴露为跨平台公共契约。 |

## 能力总览与依赖

| 类别 | 编号 | 长期能力 | 当前状态 |
|---|---|---|---|
| A | MW-01 | 工程基座、Workspace、控制面契约、错误码与 CI | 已实现 |
| A | MW-02 | OCI 镜像与内容存储引擎（复用 `rk8s-oci`） | 候选 |
| A | MW-03 | 跨平台运行时契约扩展与适配器抽象（基于 `rk8s-runtime-api`） | 已排期 |
| A | MW-04 | Linux 原生轻量运行时后端（`youki`/`libcontainer`） | 候选 |
| A | MW-05 | macOS 轻量 microVM 后端（`libkrun`/Virtualization.framework + vsock + 文件共享） | 候选 |
| A | MW-06 | Windows 轻量运行时后端（WSL2/WSLC） | 候选 |
| A | MW-07 | 轻量网络、容器 DNS 与卷/目录共享 | 候选 |
| B | DC-01 | 跨平台 Compose Spec 解析、多文件合并、变量插值与校验引擎 | 已验证 |
| B | DC-02 | Compose 依赖拓扑编排、健康检查、状态机与幂等生命周期（`up/down/ps/logs/exec/restart`） | 候选 |
| B | DC-03 | Compose 网络/卷/Config/Secret/Build 与兼容测试矩阵（`COMPOSE_COMPATIBILITY.md`） | 候选 |
| C | UI-01 | 跨平台 GUI 技术栈选型 ADR（GPUI / Tauri / Iced）与控制面实时事件流协议 | 候选 |
| C | UI-02 | 容器与 Compose Stack 管理视图 | 候选 |
| C | UI-03 | 实时日志流、资源监控与交互式容器终端 PTY | 候选 |
| C | UI-04 | 镜像管理、Compose 可视化/YAML 编辑、系统托盘与资源配置 | 候选 |
| C | UI-05 | 跨平台打包、安装器与签名自动升级链 | 候选 |
| 横切工程安全与可靠性基线 | SB-01 | 消除生产 panic 与有界解析/解压防路径穿越 | 已排期 |
| 横切工程安全与可靠性基线 | SB-02 | 主机挂载逃逸防护、本地控制面同用户权限隔离与凭据/Secret 脱敏 | 候选 |
| 横切工程安全与可靠性基线 | SB-03 | 跨平台容器/VM/网络/子进程生命周期回收、崩溃恢复与测试隔离 | 候选 |

MW-01 工程基座已实现（40/40 已于 `v0.1.19` / `bb85e522...` 收口）。`MW-03` 与 `SB-01` 已由 [plan-20261214-runtime-contract.md](plan-20261214-runtime-contract.md) 认领（25 张卡中 `RT-12` 至 `FIX-05` 共 21 张已 `done` / `complete`，当前正推进已本地验收的 `FIX-04` PTY/挂载/端口/网络 7 项扩展方法，`FIX-06`、`FIX-03` 与 `HO-01` 暂置 `blocked`）：二者的长期能力状态暂时保持已排期，待 `FIX-04`（`v0.1.40`）、`FIX-06`（`v0.1.41`）、`FIX-03`（`v0.1.42`）与 `HO-01` 移交完成后再分别更新为已实现（`MW-03`）与实施中（`SB-01`：已交付有界预算函数，解压仍未交付，重启条件是 `DEFER-RC-03` 的 `MW-02` 计划开工）。`DC-01` 仍为已验证，并继续等待后续完整接收计划。`SB-02`、`SB-03`、`UI-01` 在该计划中只做基线切片或对照，能力状态仍是候选。其余条目仍需验证适配方案或使用场景。图中箭头从前置能力指向消费方，安全基线随各后端持续验收。

```mermaid
flowchart LR
  MW01["MW-01 工程基座"]
  MW02["MW-02 OCI镜像"]
  MW03["MW-03 运行时契约"]
  MW04["MW-04 Linux后端"]
  MW05["MW-05 macOS后端"]
  MW06["MW-06 Windows后端"]
  MW07["MW-07 网络与卷"]
  DC01["DC-01 Compose解析"]
  DC02["DC-02 Compose编排"]
  DC03["DC-03 兼容矩阵"]
  UI01["UI-01 GUI选型"]
  UI02["UI-02 管理视图"]
  UI03["UI-03 日志与终端"]
  UI04["UI-04 编辑与托盘"]
  UI05["UI-05 分发升级"]
  SB01["SB-01 有界解析"]
  SB02["SB-02 权限隔离"]
  SB03["SB-03 回收恢复"]
  MW01 --> MW03
  MW01 --> SB01
  MW01 --> SB02
  MW01 --> SB03
  MW01 --> MW02
  SB01 --> MW02
  MW03 --> MW07
  SB02 --> MW07
  SB03 --> MW07
  MW02 --> MW04
  MW03 --> MW04
  MW07 --> MW04
  MW03 --> MW05
  MW07 --> MW05
  MW02 --> MW05
  MW03 --> MW06
  MW07 --> MW06
  MW02 --> MW06
  MW01 --> DC01
  SB01 --> DC01
  DC01 --> DC02
  MW04 --> DC02
  DC02 --> DC03
  MW05 --> DC03
  MW06 --> DC03
  MW01 --> UI01
  MW03 --> UI01
  UI01 --> UI02
  DC02 --> UI02
  UI02 --> UI03
  MW03 --> UI03
  UI02 --> UI04
  UI03 --> UI04
  DC03 --> UI04
  UI04 --> UI05
  MW05 --> UI05
  MW06 --> UI05
```

## A. 核心架构、跨平台运行时与镜像引擎

### MW-01 工程基座、Workspace、控制面契约、错误码与 CI

已实现并收口，由 [plan-20261210-foundation-bootstrap.md](plan-20261210-foundation-bootstrap.md) 的 40 张卡（`FB-01..FB-36`、`FIX-01`、`FIX-02`、`FIX-03` 与 `FIX-04`）承接，已完成发布 `v0.1.0..v0.1.19`（含 `FIX-01..FIX-04` 前滚修复，20 个不可变 Release 全绿）及三张 no-release 文档/审计卡（`FB-08` `bf59596d...`、`FB-26` `a067257f...`、`FB-27` `bb85e522...` `CI 49149258173` **8/8**），并于 `bb85e522...` 通过最终内容树全量验收（`98/98`），40/40 全部 `done / complete`。`DEP-FB-04` 已交付并留痕。`MW-03` 与 `SB-01` 已由 [plan-20261214-runtime-contract.md](plan-20261214-runtime-contract.md) 认领为 `DEP-RC-01`（25 张卡中 `RT-12` 至 `FIX-05` 共 21 张已 `done / complete`，当前正推进 `FIX-04` 扩展 7 项方法并暂置 `FIX-06`、`FIX-03`、`HO-01` 为 `blocked`）：二者能力状态目前保持已排期，待 `FIX-04`（`v0.1.40`）、`FIX-06`（`v0.1.41`）、`FIX-03`（`v0.1.42`）与 `HO-01` 移交完成后再按交付事实更新（详见 `MW-03` 与 `SB-01` 小节，届时保留 `DEFER-RC-03` 解压重启条件）。`MW-02`、`DC-01`、`UI-01`、`SB-02`、`SB-03` 仍待后续计划按各自范围认领。

- **开发者问题**　脚本和 GUI 如何识别同一次失败？
- **目标能力**　建立 Rust workspace、版本化 IPC、结构化事件和 CLI JSON，维护 docs/error-codes.md 与 CI。
- **非目标**　实现平台运行时。
- **前置依赖**　无。
- **初步完成判据**　三端构建核心 CLI，成功和失败样例可反序列化，未知协议版本返回稳定错误码。

### MW-02 OCI 镜像与内容存储引擎（复用 `rk8s-oci`）

- **开发者问题**　中断或并发拉取能否得到相同的完整镜像？
- **目标能力**　基于 rk8s-oci 解析引用、选择平台、验证摘要，按内容寻址保存并发布完整镜像。
- **非目标**　通用分布式镜像仓库。
- **前置依赖**　MW-01、SB-01
- **初步完成判据**　并发拉取相同层仅保留一份有效内容，损坏层不可运行，中断重试后摘要一致。

### MW-03 跨平台运行时契约扩展与适配器抽象（基于 `rk8s-runtime-api`）

承接计划：[plan-20261214-runtime-contract.md](plan-20261214-runtime-contract.md)（`RT-12` 至 `FIX-05` 共 21/25 张卡已 `done / complete`，当前正推进已本地验收的 `FIX-04` 扩展 7 项方法，`FIX-06`、`FIX-03` 与 `HO-01` 暂置 `blocked`）。能力状态在 `FIX-04`（`v0.1.40`）、`FIX-06`（`v0.1.41`）、`FIX-03`（`v0.1.42`）与 `HO-01` 移交完成前保持已排期。该计划用假后端覆盖下面的初步完成判据，不实现宿主后端。

- **开发者问题**　上游 trait 无法表达端口或流式接口，调用方如何识别限制？
- **目标能力**　扩展挂载、网络、端口、日志、统计、PTY 与健康检查请求，协商后端能力。
- **非目标**　在公共类型中暴露宿主句柄。
- **前置依赖**　MW-01
- **初步完成判据**　同一契约套件验证成功、取消及不支持能力的错误，拒绝请求后无资源变更。

### MW-04 Linux 原生轻量运行时后端（`youki`/`libcontainer`）

- **开发者问题**　Linux 用户能否直接运行 OCI 工作负载？
- **目标能力**　通过 youki/libcontainer 实现创建、启动、执行、停止与删除，报告 cgroup 能力。
- **非目标**　为 Linux 默认启动 VM。
- **前置依赖**　MW-02、MW-03、MW-07
- **初步完成判据**　真实 Linux 上从固定摘要镜像启动服务，验证端口与退出码，删除后无残留进程或挂载。

### MW-05 macOS 轻量 microVM 后端（`libkrun`/Virtualization.framework + vsock + 文件共享）

- **开发者问题**　macOS 如何以较低空闲成本运行 Linux 容器？
- **目标能力**　开放 ADR 比较 libkrun 与直接封装 Apple Virtualization.framework，验证 vsock 握手、文件共享与按需休眠。
- **非目标**　预选引擎或运行 macOS guest。
- **前置依赖**　MW-03、MW-07、MW-02
- **初步完成判据**　同一负载实测启动、内存、共享目录语义及异常停机回收，记录 ADR，再以选定引擎通过契约套件。

### MW-06 Windows 轻量运行时后端（WSL2/WSLC）

- **开发者问题**　Windows 开发机如何处理 Linux 路径、权限与端口？
- **目标能力**　开放 ADR 对比受管 WSL2 发行版与 WSLC，明确宿主前提、生命周期和共享边界。
- **非目标**　预选发行版策略或支持任意 Windows 容器镜像。
- **前置依赖**　MW-03、MW-07、MW-02
- **初步完成判据**　两种策略记录可用条件与限制，所选后端在真实 Windows 通过端口、文件共享及重启恢复测试。

### MW-07 轻量网络、容器 DNS 与卷/目录共享

- **开发者问题**　同名服务与数据目录如何在项目间隔离？
- **目标能力**　定义项目网络、服务 DNS、宿主端口、命名卷和受控目录共享。
- **非目标**　集群网络控制器。
- **前置依赖**　MW-03、SB-02、SB-03
- **初步完成判据**　两个同名服务独立解析，端口冲突可诊断，拆除项目后保留声明的持久卷。

## B. Docker Compose 兼容与多容器编排

### DC-01 跨平台 Compose Spec 解析、多文件合并、变量插值与校验引擎

- **开发者问题**　多份 Compose 文件与环境值如何得到可预测的服务模型？
- **目标能力**　独立解析、逐文件插值、按字段规则合并，校验 profiles、依赖及未支持字段。
- **非目标**　创建任何运行资源。
- **前置依赖**　MW-01、SB-01
- **初步完成判据**　固定环境与多份 -f 样例产生预期模型，缺变量、类型冲突及循环依赖有可定位诊断。

### DC-02 Compose 依赖拓扑编排、健康检查、状态机与幂等生命周期（`up/down/ps/logs/exec/restart`）

- **开发者问题**　服务健康之前如何阻止依赖方启动，失败后如何重试？
- **目标能力**　按依赖条件推进持久化状态机，支持 up/down/ps/logs/exec/restart。
- **非目标**　多节点高可用调度。
- **前置依赖**　DC-01、MW-04
- **初步完成判据**　数据库健康前应用保持等待，重复 up 和中断重试不重复建容器，down 逆序释放资源。

### DC-03 Compose 网络/卷/Config/Secret/Build 与兼容测试矩阵（`COMPOSE_COMPATIBILITY.md`）

- **开发者问题**　同一份文件在哪些宿主上可完整运行？
- **目标能力**　对网络、卷、Config、Secret、Build 建立平台样例，将结果登记到 COMPOSE_COMPATIBILITY.md。
- **非目标**　以解析成功宣称执行兼容。
- **前置依赖**　DC-02、MW-05、MW-06
- **初步完成判据**　三端运行同一多服务样例，验证构建产物、DNS、挂载与配置内容，逐字段记录支持、限制及拒绝行为。

## C. 跨平台桌面 GUI 与分发体验

### UI-01 跨平台 GUI 技术栈选型 ADR（GPUI / Tauri / Iced）与控制面实时事件流协议

- **开发者问题**　哪种 GUI 栈能低成本消费同一控制面？
- **目标能力**　开放 ADR spike 比较 GPUI（参考 libra-gui 的可选依赖）、Tauri、Iced，确定事件订阅、游标恢复及快照重建协议。
- **非目标**　提前锁定框架。
- **前置依赖**　MW-01、MW-03
- **初步完成判据**　三端对比打包体积、空闲资源、终端输入与可访问性，记录取舍，验证断线恢复和纯 CLI 构建。

### UI-02 容器与 Compose Stack 管理视图

- **开发者问题**　如何识别失败服务并判断可执行操作？
- **目标能力**　展示容器与 Compose Stack 状态、依赖和操作结果，通过 IPC 提交动作。
- **非目标**　在 GUI 复制编排状态机。
- **前置依赖**　UI-01、DC-02
- **初步完成判据**　CLI 启停后视图同步，重连后与 ps 一致，后端拒绝操作时显示稳定错误码。

### UI-03 实时日志流、资源监控与交互式容器终端 PTY

- **开发者问题**　如何观测资源并进入运行中的容器诊断？
- **目标能力**　提供有界日志流、带时间戳的资源采样和支持 resize 的交互 PTY。
- **非目标**　宿主机通用终端。
- **前置依赖**　UI-02、MW-03
- **初步完成判据**　高流量慢消费者有界，断流有提示，PTY 输入、调整尺寸及退出均可验证，关闭视图释放订阅。

### UI-04 镜像管理、Compose 可视化/YAML 编辑、系统托盘与资源配置

- **开发者问题**　如何安全修改项目并控制本机资源？
- **目标能力**　管理镜像，提供 Compose 可视化与 YAML 编辑、变更预览、系统托盘和资源配置。
- **非目标**　静默重写未识别的 YAML 内容。
- **前置依赖**　UI-02、UI-03、DC-03
- **初步完成判据**　编辑往返保留无关字段，错误配置阻止应用，在用镜像删除有诊断，托盘与 CLI 显示一致的生效配置。

### UI-05 跨平台打包、安装器与签名自动升级链

- **开发者问题**　用户如何验证安装包并在升级失败后继续工作？
- **目标能力**　提供三端安装器、签名清单、更新校验与失败恢复。
- **非目标**　绕过系统信任机制或默认强制更新。
- **前置依赖**　UI-04、MW-05、MW-06
- **初步完成判据**　干净主机完成安装及跨版本升级，篡改包被拒，中断后仍可启动有效版本且用户项目完整。

## 横切工程安全与可靠性基线

### SB-01 消除生产 panic 与有界解析/解压防路径穿越

承接计划：[plan-20261214-runtime-contract.md](plan-20261214-runtime-contract.md)（`BD-01` 至 `BD-03` 已于 `v0.1.32..v0.1.34` `done` / `complete`，当前因 `FIX-02`、`FIX-01`、`FIX-05`、`FIX-04`、`FIX-06` 与 `FIX-03` 暂将 `HO-01` 置为 `blocked`）。能力状态在 `FIX-02`（`v0.1.37`）、`FIX-01`（`v0.1.38`）、`FIX-05`（`v0.1.39`）、`FIX-04`（`v0.1.40`）、`FIX-06`（`v0.1.41`）、`FIX-03`（`v0.1.42`）与 `HO-01` 移交完成前保持已排期；该计划只交付预算函数，不拉取镜像，也不解析 Compose，后续解压重启条件是 `DEFER-RC-03` 的 `MW-02` 计划开工。

- **开发者问题**　不可信镜像层和 YAML 如何安全解析？
- **目标能力**　限制字节数、深度、条目数与解压量，检查归档路径及链接，生产错误路径返回 Result。
- **非目标**　处理宿主挂载授权。
- **前置依赖**　MW-01
- **初步完成判据**　边界及超限样例覆盖解析、解压与路径穿越，进程存活，目标目录外无写入。

### SB-02 主机挂载逃逸防护、本地控制面同用户权限隔离与凭据/Secret 脱敏

- **开发者问题**　哪些本机用户、路径与凭据可进入控制面？
- **目标能力**　检查 IPC 对端身份与 ACL，限制挂载根及链接解析，统一脱敏。
- **非目标**　远程多租户授权。
- **前置依赖**　MW-01
- **初步完成判据**　异用户连接及越界挂载均遭拒绝，测试凭据在 JSON、日志与事件中均不可见。

### SB-03 跨平台容器/VM/网络/子进程生命周期回收、崩溃恢复与测试隔离

- **开发者问题**　中断时如何区分本项目遗留资源与其他项目的资源？
- **目标能力**　持久化资源归属和操作阶段，重启对账，隔离测试目录、网络、进程和端口。
- **非目标**　全机无差别清理。
- **前置依赖**　MW-01
- **初步完成判据**　逐步中断后重试，容器、VM、网络与子进程均可核账，并行项目及持久卷完好。

## 实施顺序

| 阶段 | 承接能力 | 进入下一阶段所需的结果 |
|---|---|---|
| Phase 0 工程基座与契约冻结 | MW-01、MW-03、SB-01..03 基线、UI-01 选型 | 机器契约、错误与事件样例可测试，安全边界和清理责任有定义，GUI ADR 有实验依据。 |
| Phase 1 Linux 与 Compose 核心 | MW-02、MW-04、MW-07、DC-01、DC-02 | Linux 从固定镜像启动多服务项目，健康依赖、网络、卷和重复启停通过验证。 |
| Phase 2 跨平台与 GUI 核心视图 | MW-05、MW-06、DC-03、UI-02、UI-03 | 三端有后端与兼容矩阵证据，GUI 可观测和操作真实项目。 |
| Phase 3 桌面编辑与分发 | UI-04、UI-05 | 编辑、托盘、资源配置及签名升级完成干净主机验收。 |

## 跨功能验收门禁

| 门禁 | 验收方式 |
|---|---|
| 数据正确性与状态恢复 | 在拉取、建栈、停止、清理中途终止 daemon，重启后对照持久记录与宿主资源，核实卷内容、资源归属、重复执行结果及孤儿数量。 |
| 安全与隔离 | 检查不可信归档、有界输入、越界挂载、异用户 IPC、Secret 输出与签名失败路径，逐项断言拒绝后的状态。 |
| 机器接口与 Compose 兼容 | 用固定输入比较 Rust API、CLI JSON 与 GUI 所见资源和错误码。按字段和平台记录 Compose 样例、期望模型与实跑结果。 |
| 跨平台性能与资源预算 | 日期计划先固定机型、镜像、负载与预算。三端记录冷启动到 ready、空闲 CPU/内存、共享目录吞吐及停机残留，区分宿主与 guest 开销。 |

## 不进入长期优先队列的项

完整 Kubernetes 控制面和多节点调度归属 rk8s。Docker Swarm、强绑定云账户或遥测、Docker Desktop 专有商业扩展生态均超出本地轻量开发环境范围。

## 日期与 Issue 计划索引及路线图维护

截至 2026-12-10 06:26:51 UTC 已登记首份日期计划（`MW-01` 工程基座）；模板 [`plan-template.md`](plan-template.md) `v1.0` 已于 `2026-12-10 06:14:41 UTC` 批准生效。2026-12-14 16:10:15 UTC 登记第二份日期计划（运行时契约，未启动）。新建日期计划（`plan-YYYYMMDD[-<words>].md`）或 Issue 计划（`issues/<number>[-<words>].md`）时，按模板填写范围、能力编号、验收证据与回退条件，并在下表登记一行。首列用相对链接直接指向该计划文件。

| 日期与 Issue 计划 | 主要归属 | 当前状态 | 说明 |
|---|---|---|---|
| [plan-20261210-foundation-bootstrap.md](plan-20261210-foundation-bootstrap.md) | MW-01 | 已收口 | REL-01 的 FB-01..31、FB-04（`v0.1.0`）、FIX-01（`v0.1.1`）、FIX-02（`v0.1.2`）、FB-05..FB-15、FB-25（`v0.1.3..v0.1.19`）与 FB-08、26、27（`no-release`，终版 `bb85e522...` `CI 8/8` + 全量 `98/98`）全部 `done / complete`（40/40 已收口）。`DEP-FB-04` 中的 `MW-03` 与 `SB-01` 已由 [plan-20261214-runtime-contract.md](plan-20261214-runtime-contract.md) 认领为 `DEP-RC-01`（25 张卡中 `RT-12` 至 `FIX-05` 共 21 张 `done / complete`，`FIX-04` 为 `in-progress`，`FIX-06`、`FIX-03` 与 `HO-01` 暂置 `blocked`；待 `FIX-04`、`FIX-06`、`FIX-03` 与 `HO-01` 收口完成接收，其余消费方待后续计划承接）。 |
| [plan-20261214-runtime-contract.md](plan-20261214-runtime-contract.md) | MW-03（并排期 SB-01 预算；SB-02/SB-03 只做基线切片；UI-01 只做不锁定框架的 spike） | 实施中 | 当前 25 张卡中 `RT-12` 至 `FIX-05`（21 张卡）为 `done` / `complete`，`FIX-04` 为 `in-progress` / `locally-accepted`，`FIX-06`、`FIX-03`、`HO-01`（3 张卡）均为 `blocked`（0 张 `pending`），工作区版本已推进至 `0.1.40`（`2026-12-17 03:06:00 UTC` 完成 `FIX-04` ER-05 r2 双审 `PASS` `0/0/0`：OpenCode `b8771a54-e82c-4b70-8d6c-d221b4959aaa`、Hermes `daae2806-de35-48ae-b63e-18c126eea5a8`，只覆盖 `0.1.39` 树 `663d1b74...` 等 9 文件，不覆盖 `0.1.40` 与本索引；完成 C.1 `4/4 PASS` `41631a25-d544-44d2-9eaa-c917df71241f`、C.2 bump 至 `0.1.40`、C.3 `Cargo.lock` 刷新、C.4 `fmt`/`clippy`/全量 `194/194 PASS` `19a12ec6-cd38-4569-8fe3-ace8d2b90b3e`、C.5 release 与 C.6 隔离冒烟 `midway 0.1.40` / `"0.1.40"`，待执行 C.7–C.9 与 D 组；此前 `02:58:00 UTC` 曾闭环 `FIX-04` r1 P2，`02:47:46 UTC` 曾核对 `FIX-05` `v0.1.39` `806f610e708474e7b1952fd154e39dd4cb05fa4bca55fdf9f6cdb7a9425c81de`、`publishedAt` `2026-12-17T02:36:49Z`、`ci.yml` `49960620852` 8/8 + `release.yml` `49960752555` 6/6 全为 `success` 并关闭 `FIX-05` 且完成 `FIX-04` 并行交付与本地验收 `runtime_adapter_ext` `7/7 PASS` run `f089d7ba-c23d-4c03-b58c-1376eb86178a`、`fmt`/`clippy` exit 0、`OK: zero hits`、`OK: zero forbidden constructs in core/runtime src`；此前 `02:33:46 UTC` 曾完成 `FIX-05` ER-05 r1 双审 `PASS`、`ae790d7b...`、`3f10dd74...` `187/187 PASS` 与 `0.1.39` C.1–C.6；此前 `02:11:44 UTC` 曾核对 `FIX-01` `v0.1.38` `4dc36d33792ff55dbcd59aa0170af2a7743d100c63c54384887b416c571d40c4`、`publishedAt` `2026-12-16T17:56:30Z`、`ci.yml` `49865244384` 8/8 + `release.yml` `49865425397` 6/6 全为 `success` 并关闭 `FIX-01` 且完成 `FIX-05` 本地并行交付 `8/8 PASS` run `1d5ed4c9-6155-402e-aba9-21cedaaac2f7`；此前 `2026-12-16 17:54:00 UTC` 曾为 `0.1.38` `FIX-01` ER-05 r3 双审 `PASS` 与 C.1–C.6 全量 `179/179 PASS`、`17:43:00 UTC` 曾保持 `0.1.37`）（23 张实现卡预留 `0.1.20` 至 `0.1.42`，`GS-01` 与 `HO-01` 为 `no-release`；`2026-12-16 17:36:37 UTC` 曾完成 `FIX-01` 本地验收：`runtime_adapter` `8/8 PASS` run `df4bc23f-47d0-4064-bdc1-f9a9c07b597a`、`fmt`/`clippy` exit 0、`OK: zero hits`、`architecture.md:64` 与 `tests/INDEX.md:44` 已同步；此前 `17:31:08 UTC` 写入 `FIX-02` `v0.1.37` C.7–C.9 与 D 组 14/14：`3ff1331da...`、`publishedAt` `2026-12-16T15:15:52Z`、`ci.yml` `49830037879` 8/8 + `release.yml` `49830280683` 6/6，关闭 `FIX-02` 为 `done / complete`；此前 `15:13:08 UTC` 取得 `FIX-02` ER-05 r5 双审 `PASS` `0/0/0` 与完成 C.1–C.6，`10:25:00 UTC` 拆卡为 `25` 张，`14:49:00 UTC` 完成 r4 闭环与 `EX-01` 追认；此前 `10:05:00 UTC` 曾拆出 `FIX-04` 为 23 卡；此前 `09:46:00 UTC` 曾登记 `FIX-02` r1 并完成 `runtime_log_cursor` 替换与验证（首跑 run `e8a81c54-7257-4c8a-9ef4-5c0cbf3b9c65`、`10:05:00 UTC` 复跑 run `680670ed-e484-4a86-a20e-3102e100add2`，Step 3b 重跑 run `08ba9d1e-b804-4621-9cdf-4f4a5cd35b2b`，`fmt`/`clippy` exit 0、`architecture.md:64` 与 `tests/INDEX.md:43` 已同步）；此前 `09:21:00 UTC` 曾登记 `FIX-01` ER-05 r1 并首拆 `FIX-02` 与在 `RT-11/BD-01..03` 核明 `[profile.ci]` 重试口径；`2026-12-16 08:55:01 UTC` 曾依 `ER-10` 开出 `FIX-01`；此前 `08:30:31 UTC` 曾处理 `HO-01` r1，当时（`08:10:30 UTC`）曾在 `0.1.36` 树通过全量 `168/168 PASS` run `e7db2d5d-3c75-4e38-9b56-117f849e4d6f`）。`2026-12-16 08:06:00 UTC` 同步 `LG-02`（`v0.1.36`，Commit `fc77f7a7dce03e01d0bdbc64990c692149f8255b108d6e423aed6379be0d4ad6`，`ci.yml` `49742268080` 8/8 + `release.yml` `49742563662` 6/6 全绿）与 `GS-01`（`no-release`，Commit `4666e2305472d5f62cc41e8e87b96c3059bcbd158c1ef9c479eb88fcb71669ac`，`CommitDate` `07:54:41 UTC`，`ci.yml` `49748129528` 8/8 `success`，关闭 `GS-01` 为 `done` / `complete`）的 D 组（历史：`06:39:00 UTC` 与 `06:54:00 UTC` 曾为 `LG-02` 本地验收与 r1 修订；`2026-12-16 06:31:20 UTC` 曾完成 `LG-01` ER-05 双审 `PASS` 与 C 组 ①–⑥ 并 bump 至 `0.1.35`；`06:11:00 UTC` 曾写入 `BD-03` D 组与 `LG-01` 本地验收；`2026-12-16 06:01:07 UTC` 曾完成 `BD-03` ER-05 双审 `PASS` 与 C 组 ①–⑥ 并 bump 至 `0.1.34`；`05:56:00 UTC` 曾写入 `BD-02` D 组与 `BD-03` 本地验收；`05:06:16 UTC` 曾为 `RT-11` ER-05 与 C 组 ①–⑥ 并改为 `0.1.31`；历史：`2026-12-16 01:46:28 UTC` 时曾为 `RT-12`、`RT-01`、`RT-02`、`RT-03` 与 `RT-04` `done` / `complete`、`RT-05` `in-progress` / `locally-accepted`、其余 13 张卡 `pending`）。`2026-12-15 14:59:27 UTC` 时曾为 `RT-04` `in-progress` / `locally-accepted`、其余 14 张卡 `pending`（此前 `2026-12-15 11:22:46 UTC` 曾把 `RT-04` 算作 `pending`、`RT-03` 算作 `in-progress`）。原 17 张实现卡（`RT-12` 与 `RT-01` 至 `LG-02`）已按 `0.1.20` 至 `0.1.36` 发布，现追加依 `ER-10` 与 `G-09` 拆出的 `FIX-02`（`0.1.37`）、`FIX-01`（`0.1.38`）、`FIX-05`（`0.1.39`）、`FIX-04`（`0.1.40`）、`FIX-06`（`0.1.41`）与 `FIX-03`（`0.1.42`）。`GS-01` 与 `HO-01` 为 `no-release`。计划级双审已由仓库外 R5 `PASS`。`RT-12` 至 `RT-04` 的 D 组均已写入各卡（最新 `RT-04` 为 `ci.yml` `49570922676` 8/8 与 `release.yml` `49571427760` 6/6 均 `success`，headSha `9cfef7ca8c1a95edd5d9f416bcb28da797406ccd92596dc01777a31f397e5142`）。`2026-12-16 01:46:28 UTC` 写入 `RT-05` 本地验收：`runtime_mount` 5/5 PASS（run `1bea8bc6-c7db-4cef-aae7-b9510108e8d6`），`error_catalog` 6/6 PASS（run `0235a0c9-8a2b-465a-adb8-8cf3dd08deeb`），零命中守卫输出 `OK: zero hits`，`fmt` 与 `clippy` exit 0，`RT-05` 为 `in-progress` / `locally-accepted`。工作区版本当时仍是 `0.1.24`（`2026-12-16 01:46:28 UTC` 记录）。`2026-12-16 01:58:40 UTC` 起工作区版本改为 `0.1.25`：`RT-05` 卡级 ER-05 已由仓库外 `PASS` 满足（被审摘要 `382c627951bbea642ae9d868a6fb8e002bae3284b7d73e068b6e10a85313d730`，不覆盖本索引，也不覆盖 `0.1.25`）；C 组 ① 4/4 PASS（run `303b0a29-c265-451a-85f1-4b72c3835e38`），C 组 ④ 至 ⑥ 全量 121/121 PASS（2 slow，run `de81e348-9f77-49a6-9a0b-595dad14adf2`），release 构建与隔离安装冒烟均为 `0.1.25`。本提交执行 C 组 ⑦，⑧⑨ 与 `RT-05` 的 D 组尚未写入，不开始 `RT-06`。`2026-12-16 02:11:40 UTC` 写入 `RT-05` D 组与 `RT-06` 本地验收：`RT-05` 的 `ci.yml` `49697807984` 8/8 与 `release.yml` `49698257896` 6/6 均为 success（`headSha` `9ea556dfab2de2ad5d34950d14447fb72d3b4d1da2372108e5520e8c2ed8462f`，`v0.1.25` `publishedAt` `2026-12-16T02:04:29Z`），`RT-05` 改为 `done` / `complete`；`RT-06` 完成 `runtime_port` 4/4 PASS（run `905abf6e-091f-411c-9430-3982275583bc`）、`error_catalog` 6/6 PASS（run `9858952a-65a2-4182-9633-40a5df8c9f87`）、零命中守卫 `OK: zero hits`、`fmt` 与 `clippy` exit 0，进入 `in-progress` / `locally-accepted`。当时 `RT-12` 至 `RT-05` 共 6 张卡曾为 `done` / `complete`，`RT-06` 为 `in-progress` / `locally-accepted`，其余 12 张卡为 `pending`。工作区版本仍是 `0.1.25`，不 bump，不开始 `RT-07`（`2026-12-16 02:11:40 UTC` 记录）。`2026-12-16 02:25:06 UTC` 起工作区版本改为 `0.1.26`：`RT-06` 卡级 ER-05 已由仓库外 `PASS` 满足（被审摘要 `62c496ffdd0caa35b9ede3ae40b9b49c9b9f915447ab05d8f02cd73d7f720205`，不覆盖本索引，也不覆盖 `0.1.26`）；C 组 ① 4/4 PASS（run `3f3c0ad8-5831-49de-9f67-349c6152d869`），C 组 ④ 至 ⑥ 全量 125/125 PASS（2 slow，run `de755495-1644-48e9-87fb-796f983bc466`），release 构建与隔离安装冒烟均为 `0.1.26`。本提交执行 C 组 ⑦，⑧⑨ 与 `RT-06` 的 D 组尚未写入，不开始 `RT-07`。`2026-12-16 02:32:09 UTC` 写入 `RT-06` D 组与 `RT-07` 本地验收：`RT-06` 的 `ci.yml` `49701678587` 8/8 与 `release.yml` `49701805375` 6/6 均为 success（`headSha` `cd9b5f6be7cde41964254f185285cec04864f630c89bea5f1749316673c888ad`，`v0.1.26` `publishedAt` `2026-12-16T02:28:20Z`），`RT-06` 改为 `done` / `complete`；`RT-07` 完成 `runtime_network` 4/4 PASS（run `dc34594f-7c15-4e25-bb10-ddbce0e1322b`）、`error_catalog` 6/6 PASS（run `075c7483-a8f7-4c17-b927-7489af789805`）、零命中守卫 `OK: zero hits`、`fmt` 与 `clippy` exit 0，进入 `in-progress` / `locally-accepted`。当时 `RT-12` 至 `RT-06` 共 7 张卡曾为 `done` / `complete`，`RT-07` 为 `in-progress` / `locally-accepted`，其余 11 张卡为 `pending`。工作区版本仍是 `0.1.26`，不 bump，不开始 `RT-08`（`2026-12-16 02:32:09 UTC` 记录）。`2026-12-16 02:46:34 UTC` 起工作区版本改为 `0.1.27`：`RT-07` 卡级 ER-05 已由仓库外 `PASS` 满足（被审摘要 `932b21a07a2fb7b8b1b05feab66eeaadfef4530743e39539107685bd0aa2c6c5`，不覆盖本索引，也不覆盖 `0.1.27`）；C 组 ① 4/4 PASS（run `e1f38a04-a91f-4898-82c6-66ce39962b15`），C 组 ④ 至 ⑥ 全量 129/129 PASS（2 slow，run `24b22446-41d0-4c56-8148-a977a1182719`），release 构建与隔离安装冒烟均为 `0.1.27`。本提交执行 C 组 ⑦，⑧⑨ 与 `RT-07` 的 D 组尚未写入，不开始 `RT-08`（`2026-12-16 02:46:34 UTC` 记录）。`2026-12-16 02:55:57 UTC` 写入 `RT-07` D 组与 `RT-08` 本地验收：`RT-07` 的 `ci.yml` `49704564824` 8/8 与 `release.yml` `49704816543` 6/6 均为 success（`headSha` `84128290c09ccb92add48bc12bd15ab2ed4a9b15a35cfd57fd07da4c67d43800`，`v0.1.27` `publishedAt` `2026-12-16T02:49:36Z`），`RT-07` 改为 `done` / `complete`；`RT-08` 完成 `runtime_logs` 4/4 PASS（`02:54:06 UTC`，run `b668798e-0007-4b2e-b0f3-f5668d519d41`）、`error_catalog` 6/6 PASS（run `e6f6b908-4e62-461b-a689-18d5b21fc4b4`）、零命中守卫 `OK: zero hits`、源码无禁止构造检查 `OK: zero forbidden constructs in core/runtime src`、`fmt` 与 `clippy` exit 0，进入 `in-progress` / `locally-accepted`。当时 `RT-12` 至 `RT-07` 共 8 张卡曾为 `done` / `complete`，`RT-08` 为 `in-progress` / `locally-accepted`，其余 10 张卡为 `pending`。工作区版本仍是 `0.1.27`，不 bump，不开始 `RT-09`。`2026-12-16 03:15:25 UTC` 写入 `RT-08` ER-05 r1 与修订：Hermes r1 `PASS`（不覆盖本修订），OpenCode r1 第 10 节含 3 条 P2（指出本行与 `plan-status.md:5/29` 段首旧句）并裁定 `FAIL`；本行段首与 `plan-status.md:5/29` 已改为当前 `8/1/10` 与 `0.1.27`，不 bump，等待 `RT-08` ER-05 r2 双审，不开始 `RT-09`。`2026-12-16 03:30:28 UTC` 起工作区版本改为 `0.1.28`：`RT-08` 卡级 ER-05 r2 已由仓库外 `PASS` 满足（被审摘要 `461ba368bf0a11c3ad2b2528b7dc8445aebf00bfb04e2f3ce285875e0498d6c6`，不覆盖本索引，也不覆盖 `0.1.28`）；C 组 ① 4/4 PASS（`03:28:40 UTC`，run `57c78560-1334-43fb-951b-74068f37b4e3`），C 组 ④ 至 ⑥ 全量 133/133 PASS（2 slow，run `ca65ae18-cabc-403d-8ffa-4213ca201703`，`03:30:24 UTC`），release 构建与隔离安装冒烟均为 `0.1.28`。本提交执行 C 组 ⑦，⑧⑨ 与 `RT-08` 的 D 组尚未写入，不开始 `RT-09`。`2026-12-16 03:46:29 UTC` 写入 `RT-08` D 组与 `RT-09` 本地验收：`RT-08` 的 `ci.yml` `49710907096` 8/8 与 `release.yml` `49711037718` 6/6 均为 success（`headSha` `9dbfc2696f445083dc295a2c49194a547d7733b4ae659285035803584c985cc8`，`v0.1.28` `publishedAt` `2026-12-16T03:33:50Z`），`RT-08` 改为 `done` / `complete`；`RT-09` 完成 `runtime_stats` 2/2 PASS（`03:36:17 UTC`，run `36a1f46a-64d7-4cbe-ad00-5b1836c757e6`）、零命中守卫 `OK: zero hits`、源码无禁止构造检查 `OK: zero forbidden constructs in core/runtime src`、`fmt` 与 `clippy` exit 0，进入 `in-progress` / `locally-accepted`。当时 `RT-12` 至 `RT-08` 共 9 张卡曾为 `done` / `complete`，`RT-09` 为 `in-progress` / `locally-accepted`，其余 9 张卡为 `pending`。工作区版本仍是 `0.1.28`，不 bump，不开始 `RT-10`。`2026-12-16 03:59:12 UTC` 登记 `RT-09` ER-05 r1 与修订：Hermes r1 `PASS`（不覆盖本修订），OpenCode r1 `FAIL`（1 条 P2 指出 `plan-status.md:41` 将 `RT-08` C 组 ⑦–⑨ 误归入 `03:30:28 UTC`）；已更正为 C 组 ①–⑥ 在 `03:30:28 UTC`、⑦–⑨ 随后于 `03:32:33 UTC` / `03:33:50 UTC` 完成，等待 `RT-09` ER-05 r2 双审，不开始 `RT-10`。`2026-12-16 04:20:51 UTC` 起工作区版本改为 `0.1.29`：`RT-09` 卡级 ER-05 r2 已由仓库外 `PASS` 满足（被审摘要 `5807ddd2104b8001c469d6de20c45606cd4d9b562de7889d44113d100cfc102e`，不覆盖本索引，也不覆盖 `0.1.29`）；C 组 ① 4/4 PASS（`04:19:08 UTC`，run `bca25ac6-0507-4d2e-b0bc-da88c02fbdd0`），C 组 ④ 至 ⑥ 全量 135/135 PASS（2 slow，run `61bdc1dd-e818-4a32-b75d-b51c5a92a542`，`04:20:48 UTC`），release 构建（`04:20:48 UTC`）与隔离安装冒烟（`04:20:51 UTC`）均为 `0.1.29`。本提交执行 C 组 ⑦，⑧⑨ 与 `RT-09` 的 D 组尚未写入，不开始 `RT-10`。`2026-12-16 04:31:36 UTC` 写入 `RT-09` D 组与 `RT-10` 本地验收：`RT-09` 的 `ci.yml` `49717778844` 8/8 与 `release.yml` `49717893871` 6/6 均为 success（`headSha` `bf9a2dacbc1fa1f09b2c17e0b2ef78997b23b4366976f5723c3f5b46aae679ce`，`v0.1.29` `publishedAt` `2026-12-16T04:23:49Z`），`RT-09` 改为 `done` / `complete`；`RT-10` 完成 `runtime_health` 3/3 PASS（`04:28:06 UTC`，run `6f5ff454-76a3-4c64-8e95-5f61524acccb`）、零命中守卫 `OK: zero hits`、源码无禁止构造检查 `OK: zero forbidden constructs in core/runtime src`、`fmt` 与 `clippy` exit 0，进入 `in-progress` / `locally-accepted`。当时 `RT-12` 至 `RT-09` 共 10 张卡曾为 `done` / `complete`，`RT-10` 为 `in-progress` / `locally-accepted`，其余 8 张卡为 `pending`。工作区版本仍是 `0.1.29`，不 bump，不开始 `RT-11`。`2026-12-16 04:44:39 UTC` 起工作区版本改为 `0.1.30`：`RT-10` 卡级 ER-05 已由仓库外 `PASS` 满足（被审摘要 `1a4b4539079a28c5a1ecee65beabd471679e85233e861a6c8a26f7894e0d8b12`，不覆盖本索引，也不覆盖 `0.1.30`）；C 组 ① 4/4 PASS（`04:43:04 UTC`，run `86dd942c-3f65-4ef6-9da6-3f1d28e31571`），C 组 ④ 至 ⑥ 全量 138/138 PASS（2 slow，run `ac684ac7-a7bc-4fcd-aaf9-9c323df217a4`，`04:44:38 UTC`），release 构建（`04:44:38 UTC`）与隔离安装冒烟（`04:44:39 UTC`）均为 `0.1.30`。本提交执行 C 组 ⑦，⑧⑨ 与 `RT-10` 的 D 组尚未写入，不开始 `RT-11`。`2026-12-16 04:51:20 UTC` 写入 `RT-10` D 组与 `RT-11` 本地验收：`RT-10` 的 `ci.yml` `49720891986` 8/8 与 `release.yml` `49721003556` 6/6 均为 success（`headSha` `58cdb5ac123ef6adf82f79e789d7915b0621efa7d88a69845773bcf7aab65471`，`v0.1.30` `publishedAt` `2026-12-16T04:47:00Z`），`RT-10` 改为 `done` / `complete`；`RT-11` 完成 `runtime_events` 3/3 PASS（`04:51:15 UTC`，run `bf14129c-902c-471f-b969-7b0302076c98`）、`error_catalog` 6/6 PASS（`04:51:16 UTC`，run `e0377f71-2ef3-4bea-804b-7534001e6ff6`）、零命中守卫 `OK: zero hits`、源码无禁止构造检查 `OK: zero forbidden constructs in core/runtime src`、`fmt` 与 `clippy` exit 0，进入 `in-progress` / `locally-accepted`。当时（`04:51:20 UTC`）`RT-12` 至 `RT-10` 共 11 张卡曾为 `done` / `complete`，`RT-11` 为 `in-progress` / `locally-accepted`，其余 7 张卡为 `pending`。`RT-11` C 组 ⑦–⑨（`v0.1.31`）与 D 组（`49724153106` 8/8、`49724382454` 6/6）已关闭；当时（`05:34:05 UTC`）`BD-01` 曾待 C 组 ⑦–⑨。`BD-01` C 组 ⑦–⑨（`v0.1.32`）与 D 组（`49727833328` 8/8、`49727948302` 6/6）已关闭；当时（`05:47:32 UTC`）`BD-02` 曾待 C 组 ⑦–⑨。`BD-02` C 组 ⑦–⑨（`v0.1.33`）与 D 组（`49729484477` 8/8、`49729743361` 6/6）已关闭；当时（`06:01:07 UTC`）`BD-03` 曾待完成 C 组 ⑦–⑨；`2026-12-16 06:11:00 UTC` 写入 `BD-03` C 组 ⑦–⑨（`v0.1.34` `publishedAt` `2026-12-16T06:02:56Z`，`headSha` `7171bb68c70599ec2a22925efd5be1e3f475d3874b15f5cbb081dc97a4d43594`）与 D 组（`ci.yml` `49731302182` 8/8、`release.yml` `49731427486` 6/6 全为 `success`），关闭 `BD-03` 为 `done` / `complete`；当时（`06:31:20 UTC`）`LG-01` 曾待完成 C 组 ⑦–⑨；`2026-12-16 06:39:00 UTC` 写入 `LG-01` C 组 ⑦–⑨（`v0.1.35` `publishedAt` `2026-12-16T06:34:09Z`，`headSha` `442b8d21981b0aca11b65b041c84a1888bcccbe7f3edd25db357058d75c27eef`）与 D 组（`ci.yml` `49735852334` 8/8、`release.yml` `49735986253` 6/6 全为 `success`），关闭 `LG-01` 为 `done` / `complete`；`LG-02` 当时（`07:09:40 UTC`）曾已完成 ER-05 r2 双审 `PASS`（`0/0/0`）与 C 组 ①–⑥（全量 `168/168 PASS`），待 C 组 ⑦–⑨。 |

日期计划或 Issue 计划启动、切片合入或版本发布时，同步核对本表、能力总览和执行台账。跨多个编号的计划应列出各自覆盖的判据。已引用的编号永久保留，替代或封存时登记去向与依据。上游换版或平台架构变化时重新核对固定版本、接口缺口和受影响的验收样例。[计划状态台账](plan-status.md)
