# Midway

Midway `0.1.37` 是阶段 `MW-01` 的当前用户本地控制面。它管理隔离配置、本机守护进程和 JSON 契约，不修改宿主上的容器或虚拟机。

## 工作区

工作区有五个 crate。包名 `midway` 的源码在 `crates/midway-cli`，二进制名也是 `midway`。依赖方向是 `midway`、`midway-daemon`、`midway-ipc`、`midway-runtime`、`midway-core`：上层可以使用下层，下层不反向依赖上层。`midway` 与 `midway-daemon` 另外直接依赖 `midway-core`，`midway-daemon` 也依赖 `midway-runtime`。`midway-runtime` 只依赖 `midway-core`。

| crate | 路径 | 职责 |
| --- | --- | --- |
| `midway` | `crates/midway-cli` | 命令行：版本、守护进程、状态与事件 |
| `midway-daemon` | `crates/midway-daemon` | 本机传输、实例生命周期、请求分派与事件 |
| `midway-ipc` | `crates/midway-ipc` | IPC v1 长度前缀帧的编解码 |
| `midway-runtime` | `crates/midway-runtime` | 内存中的运行时契约；不访问宿主运行时 |
| `midway-core` | `crates/midway-core` | 配置、状态、隔离路径、错误目录与 JSON 信封 |

逐边清单见 [架构里的依赖图](docs/development/architecture.md#依赖图)。

## 本期边界

- 隔离根是 `MIDWAY_HOME`。需要连接守护进程时，还要设置非空的 `MIDWAY_CONFIG_PATH` 与 `MIDWAY_SOCKET_PATH`。
- `MIDWAY_DISABLE_HOST_RUNTIME=1` 时，路径层拒绝宿主运行时访问。配置模型 `MidwayConfig.disable_host_runtime` 默认为 `true`。
- `MW-01` 不创建、启动、停止或删除宿主容器与虚拟机。
- Docker Compose 的执行延后到 `DC-01`、`DC-02` 与 `DC-03`。分级骨架见 [Compose 兼容分级](COMPOSE_COMPATIBILITY.md)。图形界面为 `N/A`。

## 快速核对

下面的命令只查询已安装的 `midway` 二进制，不连接守护进程，因此在守护进程未运行时也会成功。

```sh
midway --version
midway version --json
midway --help
midway daemon --help
```

`midway --version` 向标准输出打印一行版本号：

```text
midway 0.1.37
```

`midway version --json` 向标准输出打印一行成功信封。`schema_version` 是字符串 `"1"`，`ok` 为 `true`，`data.version` 为 `"0.1.37"`：

```json
{"schema_version":"1","ok":true,"data":{"version":"0.1.37"}}
```

`midway daemon status` 与 `midway daemon events` 需要正在运行的守护进程，所以不放在上面的命令块里。用法分别见 [状态](docs/commands/status.md) 与 [事件](docs/commands/events.md)。前台启动见 [daemon serve](docs/commands/daemon.md)。

## 文档

- [Compose 兼容分级](COMPOSE_COMPATIBILITY.md)
- [架构](docs/development/architecture.md)
- [IPC 协议](docs/development/ipc-protocol.md)
- [CI 与发布](docs/development/ci-and-release.md)
- [错误码](docs/error-codes.md)
- [version](docs/commands/version.md)
- [daemon serve](docs/commands/daemon.md)
- [daemon status](docs/commands/status.md)
- [daemon events](docs/commands/events.md)
- [测试索引](tests/INDEX.md)
