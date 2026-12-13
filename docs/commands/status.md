# `midway daemon status` 查询守护进程状态

`midway daemon status` 查询本机守护进程的就绪状态、进程号和监听端点，输出一行结果后退出。命令不会自动启动守护进程，也不会根据 PID 文件判断服务是否就绪。

## 命令语法

```text
midway daemon status [--json]
midway --json daemon status
midway daemon --help
midway daemon status --help
```

## 参数与选项

| 参数 | 作用域 | 说明 |
| --- | --- | --- |
| `daemon status` | 子命令 | 查询一次当前状态，无需位置参数 |
| `--json` | 全局选项 | 输出 JSON 信封，可放在 `daemon status` 之前或之后 |

请在查询终端设置与[前台守护进程](daemon.md)对应的 `MIDWAY_HOME`、`MIDWAY_CONFIG_PATH` 和 `MIDWAY_SOCKET_PATH`。三者均不能为空。若启动时使用了 `daemon serve --config PATH`，请将查询终端的 `MIDWAY_CONFIG_PATH` 指向该配置文件。

## 查询过程

CLI 先检查配置路径是否位于 `MIDWAY_HOME` 内，再检查文件类型、权限并加载 TOML。校验失败时不会连接端点。校验通过后，CLI 通过本机 IPC 客户端连接指定端点，只发送一次协议版本为 `1` 的 `Status` 请求，无需先发送 `Hello`。CLI 核对响应的请求标识，所有状态字段均取自这一次响应。

## 输出格式

查询成功时，标准输出只有一行，以换行符结束，标准错误为空。退出码 `0` 表示查询成功。脚本应读取 `data.ready` 判断服务是否就绪。

### 人读模式

```text
ready pid=4123 endpoint=/tmp/mw-demo/midway.sock
```

首字段为 `ready`（已就绪）或 `not-ready`（尚未就绪）。`pid` 是提供服务的进程号。`endpoint` 是实际绑定的 Unix 套接字路径或完整的 Windows 命名管道名，例如 `\\.\pipe\midway-test-demo`。

### JSON 信封模式（`--json`）

```json
{"schema_version":"1","ok":true,"data":{"protocol_version":1,"pid":4123,"endpoint":"/tmp/mw-demo/midway.sock","ready":true}}
```

成功信封中的 `schema_version` 是字符串 `"1"`，`ok` 为 `true`，不含 `error` 字段。`data` 中的 `protocol_version` 和 `pid` 是数字，`endpoint` 是字符串，`ready` 是布尔值。

## 错误与退出码

常见结果如下，完整说明见[错误码登记表](../error-codes.md)。

| 场景 | 错误码 | 退出码 | 说明 |
| --- | --- | --- | --- |
| 查询成功或显示帮助 | — | `0` | 查询成功时返回守护进程报告的状态 |
| 内部错误 | `MW-CORE-001` | `1` | 例如无法写出查询结果 |
| 参数错误 | `MW-CLI-001` | `2` | 检查 `midway daemon status --help` |
| 配置无效 | `MW-CFG-001` | `10` | 检查隔离环境变量、TOML 语法和配置版本 |
| 路径不安全 | `MW-CFG-002` | `10` | 检查隔离目录、文件类型和权限 |
| 协议版本不兼容 | `MW-IPC-001` | `20` | 检查 CLI 和守护进程支持的协议版本 |
| 守护进程离线或无法连接 | `MW-IPC-002` | `20` | 运行 `midway daemon serve` 启动守护进程，然后重试 |

CLI 通过 `output::error` 统一渲染错误。人读模式将 `error[CODE]: MESSAGE` 写到标准错误，标准输出为空；存在恢复提示时，另行写入 `hint: HINT`。`MW-IPC-002` 未携带提示时会补充以下独立提示行：

```text
hint: Start the daemon with midway daemon serve, then retry.
```

使用 `--json` 时，标准输出为一行以换行符结尾的紧凑 `Envelope::err` JSON，包含 `ok: false` 和 `error`，不包含 `data`，标准错误为空。`error.hint` 为字符串或 `null`；离线错误的提示同时包含 `midway daemon serve` 和 `retry`。参数错误不会回显原始参数值或 Clap 错误正文。
