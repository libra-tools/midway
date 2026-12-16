# Midway 错误码登记表

错误码采用 `MW-<DOMAIN>-<NNN>` 格式。`DOMAIN` 表示子系统，`NNN` 是该子系统内的三位十进制编号。调用方可按完整错误码识别原因，按退出码判断失败类别。命令成功时退出码为 `0`。

## 统一 CLI 错误输出

CLI 的 `output::error` 统一从核心错误目录读取错误码、类别、消息、提示、可重试标志和退出码，不在 CLI 中另行登记这些字段。

人读模式不向标准输出写入内容，标准错误使用以下格式；存在恢复提示时，`hint:` 独立占一行：

```text
error[CODE]: MESSAGE
hint: HINT
```

使用 `--json` 时，标准错误保持为空，标准输出只写入一行以换行符结尾的紧凑 `Envelope::err` JSON。失败信封的 `schema_version` 为 `"1"`，`ok` 为 `false`，不包含 `data`；`error.hint` 为字符串或 `null`。例如：

```json
{"schema_version":"1","ok":false,"error":{"code":"MW-IPC-002","category":"Ipc","message":"Midway daemon is unreachable","hint":"Start the daemon with midway daemon serve, then retry.","retryable":true}}
```

`MW-IPC-002` 表示守护进程离线或无法连接。若核心错误尚未提供提示，CLI 添加固定恢复提示 `Start the daemon with midway daemon serve, then retry.`；已有提示及其他错误保持原样。

CLI 参数解析错误固定映射为 `MW-CLI-001` 和退出码 `2`，提示为 `Run with --help for usage.`。为避免泄露凭据，CLI 不回显原始 Clap 错误正文、无效参数值、参数令牌、原始 TOML 或配置文件内容；脱敏后的消息仅保留 `[REDACTED]` 标记。无法写出 JSON 错误信封时，不会递归渲染错误，标准错误至多写入固定的 `error[MW-CORE-001]: Failed to write CLI error output`。

## 错误码目录

| 错误码 | 类别 | 退出码 | 可重试 | 含义 |
| --- | --- | --- | --- | --- |
| MW-CORE-001 | Core | 1 | 否 | 内部错误 |
| MW-CFG-001 | Config | 10 | 否 | 配置无效、不符合模式定义，或无法检查、读取 TOML 配置文件 |
| MW-CFG-002 | Config | 10 | 否 | 配置或路径不安全（如符号链接、非常规文件或过宽的 Unix 权限），或路径超长 |
| MW-CLI-001 | Cli | 2 | 否 | 命令行参数或用法错误 |
| MW-IPC-001 | Ipc | 20 | 否 | 不支持请求的 IPC 协议版本 |
| MW-IPC-002 | Ipc | 20 | 是 | 守护进程离线或无法连接 |
| MW-IPC-003 | Ipc | 20 | 否 | IPC 帧超过 1 MiB 上限 |
| MW-IPC-004 | Ipc | 20 | 否 | IPC 帧结构、UTF-8 编码、JSON 格式或数据模式无效 |
| MW-IPC-005 | Ipc | 20 | 否 | IPC 对端身份验证失败、权限不足或实例冲突 |
| MW-IPC-006 | Ipc | 20 | 否 | IPC 消息的 JSON 嵌套深度超过上限 |
| MW-RT-001 | Runtime | 30 | 否 | 能力未声明 |
| MW-RT-002 | Runtime | 30 | 否 | 容器名冲突 |
| MW-RT-003 | Runtime | 30 | 否 | 容器不存在 |
| MW-RT-004 | Runtime | 30 | 否 | 提交前取消 |
| MW-RT-005 | Runtime | 30 | 否 | 标准输出超过 65536 字节 |
| MW-RT-006 | Runtime | 30 | 否 | PTY 尺寸不在 1 到 512，或会话不存在 |
| MW-RT-007 | Runtime | 30 | 否 | 挂载路径逃出允许根 |
| MW-RT-008 | Runtime | 30 | 否 | 宿主端口冲突 |
| MW-RT-009 | Runtime | 30 | 否 | 宿主端口为 0 |
| MW-RT-010 | Runtime | 30 | 否 | 网络名为空或冲突 |
| MW-RT-011 | Runtime | 30 | 否 | 单条日志超过 16384 字节 |
| MW-RT-012 | Runtime | 30 | 否 | 事件名称不在封闭词汇内 |
| MW-BND-001 | Bounds | 40 | 否 | 归档条目数、体积或压缩比超限 |
| MW-BND-002 | Bounds | 40 | 否 | 归档路径或链接目标逃出目标目录 |
| MW-BND-003 | Bounds | 40 | 否 | 文档字节或深度超限 |
| MW-LED-001 | Ledger | 50 | 否 | 账本 schema 不是 1 |
| MW-LED-002 | Ledger | 50 | 否 | 对账输入的 kind 未知 |

“可重试”为“是”表示临时故障，守护进程恢复后可重试原请求。标为“否”时，应先排查对应原因。

## 退出码映射

- `0`：命令成功，或正常显示帮助、版本信息。
- `1`：`Core` 内部错误，包括安全写出错误输出失败。
- `2`：`Cli` 参数或用法错误。
- `10`：`Config` 配置无效或路径不安全。
- `20`：`Ipc` 连接、协议、帧或对端验证错误。
- `30`：`Runtime`。`MW-RT-001` 能力未声明，`MW-RT-002` 容器名冲突，`MW-RT-003` 容器不存在，`MW-RT-004` 提交前取消，`MW-RT-005` 标准输出超过 65536 字节，`MW-RT-006` PTY 尺寸不在 1 到 512，或会话不存在，`MW-RT-007` 挂载路径逃出允许根，`MW-RT-008` 宿主端口冲突，`MW-RT-009` 宿主端口为 0，`MW-RT-010` 网络名为空或冲突，`MW-RT-011` 单条日志超过 16384 字节，`MW-RT-012` 事件名称不在封闭词汇内。
- `40`：`Bounds`。`MW-BND-001` 归档条目数、体积或压缩比超限，`MW-BND-002` 归档路径或链接目标逃出目标目录，`MW-BND-003` 文档字节或深度超限。
- `50`：`Ledger`。`MW-LED-001` 账本 schema 不是 1，`MW-LED-002` 对账输入的 kind 未知。
