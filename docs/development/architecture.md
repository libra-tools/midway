# 当前用户的控制面配置与状态

`midway-core` 使用独立的整数 `schema_version` 管理当前用户的配置和状态。配置支持 JSON 和 TOML，状态使用 JSON。两者只描述控制面，不访问宿主运行时，也不迁移镜像、容器或虚拟机数据。

| 模型 | 版本 1 的字段与默认值 | 加载规则 |
| --- | --- | --- |
| `MidwayConfig` | `schema_version` 默认为 `1`，`disable_host_runtime` 默认为 `true` | 空文本、纯空白文本和 `{}` 均生成默认配置。对象可以单独覆盖布尔型的运行时隔离偏好。 |
| `MidwayState` | `new()` 将 `schema_version` 设为 `1`，将控制面配置档名称列表 `profiles` 设为空列表 | 已保存的状态必须显式声明版本。省略 `profiles` 时加载为空列表。 |

两个模型都拒绝不受支持的版本、未知字段、重复字段和类型错误。这些错误转为 `MidwayError` 后，公开错误码为 `MW-CFG-001`。配置可通过 `to_json_string()` 序列化，重新加载后各字段值保持一致。

## 配置文件位置

`MidwayPaths::config_path` 优先采用调用方显式传入的文件路径，其次采用环境变量 `MIDWAY_CONFIG_PATH` 指定的文件路径。这两种情况下都直接使用给定文件名。两者均未提供时，解析器才按平台选择默认文件。

| 平台 | 默认配置文件 |
| --- | --- |
| macOS | `$HOME/Library/Application Support/midway/config.toml` |
| Linux | `$XDG_CONFIG_HOME/midway/config.toml`；未设置 `XDG_CONFIG_HOME` 时使用 `$HOME/.config/midway/config.toml` |
| Windows | `%APPDATA%\midway\config.toml` |

路径解析不会创建目录。显式文件路径为空，或选中的环境变量为空、仅含空白时，解析失败。测试和隔离运行继续使用 `MidwayPaths::from_env` 指定的目录和端点。

## TOML 加载与权限

`parse_toml` 对空文本、纯空白和只有注释的 TOML 返回默认配置。`load_toml` 先检查文件及其直接父目录，再按 UTF-8 读取并使用同一解析器。父目录必须是目录，文件必须是普通文件，两者均拒绝符号链接。在 Unix 上，两者的权限位都必须满足 `mode & 0o077 == 0`，例如目录 `0700`、文件 `0600`。

不安全的类型或权限返回 `MW-CFG-002`。元数据检查失败、读取失败或 TOML 无效返回 `MW-CFG-001`。错误消息不包含原始文件路径或内容，加载器也不会更改权限。

## 工作区 crate

根目录 `Cargo.toml` 的工作区版本是 `0.1.40`。成员包的名字，按依赖方向从上层到下层，是 `midway`、`midway-daemon`、`midway-ipc`、`midway-runtime`、`midway-core`。包名 `midway` 的源码目录是 `crates/midway-cli`，发布出的二进制也叫 `midway`。`midway-runtime` 的源码目录是 `crates/midway-runtime`。

上文是 `midway-core` 里 `MidwayConfig`、`MidwayState`、配置路径和 TOML 权限的权威说明。本节只说明这些类型落在哪个 crate，以及 crate 之间的编译依赖。

`midway` 是命令行入口。它注册 `version` 与 `daemon`（`serve`、`status`、`events`），并用全局 `--json` 选择 JSON 信封。参数错误映射为 `MW-CLI-001`，退出码 `2`。它直接依赖 `midway-core` 与 `midway-daemon`，不直接依赖 `midway-ipc`。

`midway-daemon` 实现本机守护进程：`transport` 提供 Unix 域套接字和 Windows 命名管道，`lifecycle` 管理实例锁、PID 记录和陈旧端点，`server` 分派请求，`events` 保留事件环。它依赖 `midway-core`、`midway-ipc` 与 `midway-runtime`。平台专用的 `libc` 与 `windows-sys` 不是工作区成员，不进入下一节的依赖图。

`midway-ipc` 只提供 v1 帧编解码，不监听端口，也不分派业务。它在工作区内只依赖 `midway-core`。

`midway-runtime` 提供内存中的运行时契约。它在工作区内只依赖 `midway-core`。它不访问宿主运行时。

`midway-core` 提供配置、状态、隔离路径、有界预算、资源账本、错误目录、脱敏、跟踪和 CLI JSON 信封。它不依赖其他工作区成员。

## 依赖图

下表是工作区内的全部编译依赖边，包括 `dependencies`、`dev-dependencies`、`build-dependencies` 和按目标启用的依赖。当前树恰好有这七行；外部 crate 不在表中。消费者总是排在它所依赖的包之前，顺序为 `midway`、`midway-daemon`、`midway-ipc`、`midway-runtime`、`midway-core`。

| consumer | depends-on |
| --- | --- |
| `midway` | `midway-core` |
| `midway` | `midway-daemon` |
| `midway-daemon` | `midway-core` |
| `midway-daemon` | `midway-ipc` |
| `midway-daemon` | `midway-runtime` |
| `midway-ipc` | `midway-core` |
| `midway-runtime` | `midway-core` |

因此直接链路是 `midway` → `midway-daemon` → `midway-ipc` → `midway-core`，另外还有指向 `midway-core` 的捷径。`midway-runtime` 只指向 `midway-core`，命令行不直接依赖它，守护进程通过它发布封闭生命周期事件名称。

## 运行时契约

`midway-runtime` 只保存调用方传入的能力位和内存中的容器记录。记录状态是 `Created`、`Running`、`Stopped`。能力未声明时返回 `MW-RT-001`，资源数保持 0。同名 create 返回 `MW-RT-002`。未知 id 返回 `MW-RT-003`。提交前取消返回 `MW-RT-004`，资源数保持 0。已声明 exec 时，标准输出长度不超过 65536 字节则提交退出码 0，并留下一条成功记录。长度大于 65536 时返回 `MW-RT-005`，不保留成功记录。已声明 pty 时，列和行都在闭区间 `1..=512` 则记下该会话。尺寸为 0 或大于 512 时返回 `MW-RT-006`，不创建会话。没有会话时，读取、调整或关闭也返回 `MW-RT-006`。已声明 mount 时，解析后仍严格位于允许根之内的绝对路径记下一条挂载记录，该次调用的 mount_syscalls 保持 0。逃出允许根的路径返回 MW-RT-007，不产生挂载记录。挂载判定不调用 mount。已声明 port 时，同一项目内的非零宿主端口可记下一条绑定记录，重复绑定返回 MW-RT-008，端口 0 返回 MW-RT-009，均不打开套接字。已声明 network 时，同一项目内的非空网络名可记下一条保留记录，空名称或重复保留返回 MW-RT-010，且不创建网桥。已声明 logs 时，假日志环最多保留 256 条，单条不超过 16384 字节，第 257 条使订阅端收到滞后通知，超过 16384 字节返回 MW-RT-011；该日志环与 daemon 的事件环相互独立。已声明 stats 时，资源采样只保留最新一条 CPU 与内存快照，不保存历史序列，能力关闭返回 MW-RT-001。已声明 health 时，假后端只记录调用方注入的健康状态且 probes_started 保持 0，不启动探针进程；能力关闭返回 MW-RT-001，提交前取消返回 MW-RT-004。假后端在 create、start、stop、delete 成功后经 sink 发出封闭词汇表内的事件名称（`runtime.container.created`、`runtime.container.started`、`runtime.container.stopped`、`runtime.container.deleted`），取消时不发出事件，词汇表之外的名称返回 MW-RT-012。公开暴露 `LogCursor` 位置读写原语（`from_position`、`position`、`set_position`），供外部后端独立维护多订阅读位置。`midway_runtime::RuntimeAdapter` 是公开的同步、对象安全的运行时适配器 trait，`FakeRuntime` 将 `status`、`query`、`create`、`start`、`stop`、`delete`、`inspect`、`list` 这 8 个核心方法的调用委托给自身的同名方法。`FakeRuntime` 还将 `RuntimeAdapter` 的 `exec` 与四项事件下沉方法（`create_with_sink`、`start_with_sink`、`stop_with_sink`、`delete_with_sink`）委托给自身同名方法。`FakeRuntime` 还将 `RuntimeAdapter` 扩展 7 项方法（`attach`、`resize`、`pty_size`、`close`、`mount`、`bind_port`、`reserve_network`）委托给自身同名方法。此 crate 不访问宿主运行时，也不启动进程，也不打开终端。

## 有界解析预算

`ADR-RC-06` 归档预算常数：条目上限 10000、单条未压缩上限 67108864 字节（64 MiB）、合计未压缩上限 268435456 字节（256 MiB）、压缩比上限 100（压缩长度为 0 直接拒绝），拒绝时不调用写入回调。归档条目路径与链接目标只作词法检查，拒绝绝对路径与 `..` 逃逸，不创建任何文件。文档预算限制输入不超过 1048576 字节且深度不超过 32：线性扫描跳过双引号字符串（含反斜杠转义）内的括号，花括号与方括号嵌套超过 32 失败，引号外行首空格数除以 2 的商超过 32 失败，行首制表符直接失败，不调用 serde。

## 资源账本

账本文件为隔离根内的 `resources.json`，`schema_version` 为 `1`，记录字段为 `id`、`kind`（`container`、`vm`、`network`、`process`、`port`）、`owner`、`phase`（`pending`、`committed`、`released`）；写入前通过 `ensure_isolated_write_target` 校验；`schema_version` 不为 1 返回 `MW-LED-001` 且不改写原文件；不修改 `state.json`、`config.toml` 或 `STATE_SCHEMA_VERSION`。纯对账函数 `reconcile` 根据账本与调用方观察列表产出 `keep`、`cleanup` 或 `adopt`，不写文件也不枚举操作系统进程，遇到 `ADR-RC-07` 五个值之外的 `kind` 返回 `MW-LED-002` 且产出为空计划。

## 控制面与延后运行时

`MW-01` 只交付当前用户的本地控制面。它不创建、启动、停止或删除宿主容器与虚拟机，也不执行 Docker Compose。Compose 规范的执行延后到 `DC-01`、`DC-02` 与 `DC-03`（`DEFER-FB-04`）。图形界面为 `N/A`。平台分级见 [Compose 兼容分级](../../COMPOSE_COMPATIBILITY.md)。

调用 `MidwayPaths::from_env` 时，`MIDWAY_HOME`、`MIDWAY_CONFIG_PATH` 和 `MIDWAY_SOCKET_PATH` 都必须非空，避免退回宿主默认端点。写入前，`ensure_isolated_write_target` 把目标解析到绝对的 `MIDWAY_HOME` 之内。上文的 `config_path` 规则仍然决定配置文件选哪一条路径；该函数本身不创建目录。

`MidwayConfig.disable_host_runtime` 默认是 `true`，见上文的配置表。路径对象上的同名标志来自环境变量 `MIDWAY_DISABLE_HOST_RUNTIME`：未设置或空白时为 `false`，`1` 或 `true` 时为 `true`。标志为 `true` 时，`ensure_host_runtime_allowed` 拒绝宿主运行时访问。测试用的 `isolated_for_test` 固定关闭宿主运行时。

## IPC v1 与守护进程

传输只发生在本机。Unix 使用位于隔离根内的域套接字；Windows 使用 `\\.\pipe\` 下的命名管道。实现不打开 TCP 监听器。接受连接和发起连接之前都要核对对端身份。字节布局、错误码和实例恢复的细节见 [IPC 协议](ipc-protocol.md)。

一帧是 4 字节大端长度加上同长度的 UTF-8 JSON。长度超过 1 MiB 时返回 `MW-IPC-003`，JSON 容器深度超过 32 时返回 `MW-IPC-006`。信封字段顺序是 `schema_version`（字符串 `"1"`）、`request_id`、`payload`。`payload.kind` 为 `Hello`、`Status` 或 `SubscribeEvents`，并带整数 `version`。帧格式见 [帧与信封](ipc-protocol.md#帧与信封)。

守护进程只接受闭区间 `[1, 1]` 内的协议版本，越界返回 `MW-IPC-001`。`Hello` 的成功回复带 `protocol_version` `1`。`Status` 在同一次回复里给出该实例的 `protocol_version`、`pid`、`endpoint` 和 `ready`。分派规则见 [请求分派与版本协商](ipc-protocol.md#请求分派与版本协商)。

`midway daemon serve` 在绑定端点之前检查隔离路径和配置。就绪后打印一行记录，并在前台服务到收到关闭信号。每个 `MIDWAY_HOME` 有一把实例锁和一份 PID 记录。锁被占用，或 PID 仍对应存活实例时，后启动的进程返回 `MW-IPC-005`，并且不替换对方的端点。正常退出时删除本进程发布的 PID 记录和自己持有的端点。见 [前台守护进程](../commands/daemon.md) 与 [实例和陈旧恢复](ipc-protocol.md#守护进程实例与陈旧恢复)。

事件环保留最近 256 条。`midway daemon events` 可以用排他游标 `--since` 回放，过旧的游标先收到 `lagged`。订阅与回放见 [事件订阅与回放](ipc-protocol.md#事件订阅与回放) 和 [事件命令](../commands/events.md)。

CLI 的 `--json` 使用另一套信封：`ok`、`data` 与 `error`。它不是 IPC 帧里的 `request_id` / `payload` 信封。

## CLI JSON 契约

成功时标准输出是一行紧凑 JSON：`schema_version` 为 `"1"`，`ok` 为 `true`，包含 `data`，不包含 `error`。失败时 `ok` 为 `false`，包含 `error`（`code`、`category`、`message`、`hint`、`retryable`），不包含 `data`，标准错误为空。人读模式的失败写到标准错误，格式是 `error[CODE]: MESSAGE`，标准输出为空。

| 退出码 | 类别 | 何时使用 |
| --- | --- | --- |
| `0` | 成功 | 命令成功，或显示帮助、版本 |
| `1` | `Core` | `MW-CORE-001`，含无法写出错误信息 |
| `2` | `Cli` | `MW-CLI-001`，参数或用法错误 |
| `10` | `Config` | `MW-CFG-001` 或 `MW-CFG-002` |
| `20` | `Ipc` | `MW-IPC-001` 至 `MW-IPC-006` |
| `30` | `Runtime` | `MW-RT-001` 至 `MW-RT-012` |
| `40` | `Bounds` | `MW-BND-001` 至 `MW-BND-003` |
| `50` | `Ledger` | `MW-LED-001` 至 `MW-LED-002` |

`midway --version` 与 `midway version --json` 不需要守护进程。`daemon status` 和 `daemon events` 在守护进程不可达时返回 `MW-IPC-002`。字段说明见 [版本命令](../commands/version.md)、[状态命令](../commands/status.md) 和 [错误码目录](../error-codes.md#错误码目录)。

## 延伸阅读

- [版本命令](../commands/version.md)
- [前台守护进程](../commands/daemon.md)
- [状态命令](../commands/status.md)
- [事件命令](../commands/events.md)
- [错误码登记表](../error-codes.md)
- [IPC 协议](ipc-protocol.md)
- [CI 与发布](ci-and-release.md)
- [Compose 兼容分级](../../COMPOSE_COMPATIBILITY.md)
- [测试索引](../../tests/INDEX.md)
