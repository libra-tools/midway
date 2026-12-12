# `midway daemon serve` 前台守护进程

`midway daemon serve` 在当前进程前台启动本地 Midway 守护进程：先校验隔离路径与配置，再绑定本机端点，输出一行就绪记录，并持续服务直到收到关闭信号。关闭时唤醒被阻塞的连接、回收 PID 记录与本进程持有的端点，然后以退出码 `0` 结束。`--foreground` 不改变行为，只是把默认的前台模式写明，便于服务管理器调用。

## 命令语法

```text
midway daemon serve [--foreground] [--config PATH] [--json]
midway --json daemon serve
midway daemon --help
midway daemon serve --help
```

全局 `--json` 放在子命令前后效果相同。没有隐藏的就绪、关闭或故障注入开关。

## 参数与选项

| 参数 | 作用域 | 说明 |
| --- | --- | --- |
| `daemon serve` | 子命令 | 前台绑定隔离端点并服务 Hello、Status 与事件订阅 |
| `--foreground` | `daemon serve` | 显式声明前台运行；省略时同样以前台运行 |
| `--config PATH` | `daemon serve` | 本次调用使用的配置文件，覆盖 `MIDWAY_CONFIG_PATH`。路径必须落在 `MIDWAY_HOME` 内，并经过权限与文件类型检查 |
| `--json` | 全局选项 | 以 `schema_version = "1"` 的 JSON 信封输出就绪结果或结构化错误 |

启动前必须已设置非空的 `MIDWAY_HOME`、`MIDWAY_CONFIG_PATH` 与 `MIDWAY_SOCKET_PATH`。守护进程不会在配置非法时绑定端点或发布 PID 记录。

## 输出格式

绑定完成并进入就绪后，标准输出恰好写入一行并立即刷新。标准错误在成功时为空。进程在打印该行后继续运行，直到关闭。

### 人读模式

```text
ready pid=4123 endpoint=/tmp/mw-demo/midway.sock
```

`pid` 是正在服务的进程号，`endpoint` 是实际绑定的本机端点（Unix 套接字路径或 Windows 命名管道名）。

### JSON 信封模式（`--json`）

成功时输出一行紧凑 JSON。`protocol_version` 与 `pid` 是数字，`endpoint` 是字符串，`ready` 是布尔值，且不含 `error`：

```json
{"schema_version":"1","ok":true,"data":{"protocol_version":1,"pid":4123,"endpoint":"/tmp/mw-demo/midway.sock","ready":true}}
```

## 关闭与清理

Unix 上的 `SIGINT`、`SIGTERM` 与 `SIGHUP`，以及 Windows 控制台的 Ctrl-C / Ctrl-Break，都请求同一次优雅关闭。信号处理只唤醒等待，真正的回收在服务线程上完成：停止接入、唤醒阻塞的读写与订阅、汇合工作线程、删除本进程发布的 PID 记录，并在 Unix 上删除本进程持有的套接字。Windows 上会释放全部管道句柄。持久的锁文件可以保留。

若在宣布就绪之前收到关闭信号，进程执行同样的回收，但不会打印就绪行。就绪行写出失败时也会先回收端点，再返回错误。

## 错误与退出码

错误码的完整语义见[错误码登记表](../error-codes.md)。

| 场景 | 错误码 | 退出码 | 说明 |
| --- | --- | --- | --- |
| 就绪后优雅关闭，或帮助信息 | — | `0` | 正常结束或显示帮助 |
| 意外内部失败 | `MW-CORE-001` | `1` | 无法安装关闭处理，或输出就绪行失败 |
| 未知参数或缺少子命令 | `MW-CLI-001` | `2` | 命令行用法错误 |
| 配置文档无法解析，或 schema 不被接受 | `MW-CFG-001` | `10` | 绑定之前失败，不创建端点或 PID 记录 |
| 配置路径越出隔离根、权限过宽或不是普通文件 | `MW-CFG-002` | `10` | 绑定之前失败，不创建端点或 PID 记录 |
| 同一隔离端点上已有存活实例 | `MW-IPC-005` | `20` | 不替换对方的端点或 PID 记录，也不打印就绪行 |

人读模式把 `error[CODE]: MESSAGE` 写到标准错误，标准输出为空。JSON 模式把一行失败信封写到标准输出，普通标准错误为空。
