# Midway Docker Compose 兼容分级

本文是阶段 `MW-01`（`v0.1.19`）的 Docker Compose 兼容分级骨架。它只登记控制面能力在 Linux、macOS 与 Windows 上的等级，不解释或执行 Compose 文件，也不提供图形界面。

Compose 规范的执行延后到 `DC-01`、`DC-02` 与 `DC-03`（`DEFER-FB-04`）。图形界面在本期为 `N/A`。

## 分级词

矩阵单元格只能使用下列四个标识。说明写在本节和后文，不写进平台矩阵。

| 标识 | 含义 |
| --- | --- |
| `supported` | 该平台上，这一档能力已经由当前控制面交付，并且可以独立核对 |
| `partial` | 该平台上只识别或约束该能力的一部分，不执行其余部分 |
| `unsupported` | 该平台上，当前阶段明确不提供该能力 |
| `intentionally-different` | 该平台上有意采用与宿主 Docker 不同的边界 |

## 平台矩阵

下表是本文唯一的平台分级矩阵。每一行是一个等级，`linux`、`macos`、`windows` 三列给出该等级在对应平台上的判定。

| grade | linux | macos | windows |
| --- | --- | --- | --- |
| `supported` | `supported` | `supported` | `supported` |
| `partial` | `partial` | `partial` | `partial` |
| `unsupported` | `unsupported` | `unsupported` | `unsupported` |
| `intentionally-different` | `intentionally-different` | `intentionally-different` | `intentionally-different` |

## 各等级在 MW-01 的范围

### supported

三端都把当前用户控制面的已交付契约视为 `supported`：`midway` 命令行、人读版本号，以及 `schema_version` 为 `"1"` 的 JSON 成功或失败信封。配置、状态和错误码的登记方式也属于这一档。这些行为不启动宿主容器或虚拟机。

命令与错误码见 [版本](docs/commands/version.md) 和 [错误码登记表](docs/error-codes.md)。

### partial

三端都把“服务或运行时字段已被控制面模式识别”视为 `partial`。`MidwayConfig` 可以表达运行时隔离偏好，但识别字段不等于执行容器或虚拟机后端。后端执行不在 `MW-01`。

### unsupported

三端都把宿主 Compose 运行时执行和图形界面视为 `unsupported`。本期不连接宿主 Docker 套接字，不应用 Compose 工程，也不提供 GUI。运行时 crate 的存在不表示宿主 Compose 已经执行。

### intentionally-different

三端都把“当前用户隔离的控制面路径”视为 `intentionally-different`。Midway 使用调用方给出的 `MIDWAY_HOME`，而不是复用宿主 Docker 的默认套接字或守护进程。验收与测试设置 `MIDWAY_DISABLE_HOST_RUNTIME=1`。这是有意不同于宿主管控方式的边界，不是未完成的同一实现。

路径、配置权限和 crate 边界见 [架构](docs/development/architecture.md)。本地传输见 [IPC 协议](docs/development/ipc-protocol.md)。已登记测试见 [测试索引](tests/INDEX.md)。
