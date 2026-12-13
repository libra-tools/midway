# 订阅守护进程事件

```text
midway daemon events [--since SEQ] [--limit N] [--json]
```

连接前，CLI 先从环境变量解析路径，检查配置路径的隔离性并加载 TOML。检查失败时不会连接守护进程。

## 选择起点和记录数

- 省略 `--since` 时，从服务端登记订阅时的最新序号开始，只接收之后的新事件。
- `--since SEQ` 使用排他游标。例如，`--since 2` 从序号 3 开始回放，随后继续接收新事件。序号只在当前守护进程的生命周期内有效。
- 服务端保留最近 256 条事件。若游标过旧，先输出一条 `lagged` 通知。`missed` 表示游标之后已被淘汰的事件数，`next_seq` 是下一条可回放的序号。
- `--limit N` 要求正整数。事件和滞后通知各计一条，订阅确认不显示也不计数。输出第 N 条后立即退出。省略上限时持续订阅。

例如，若序号 1 至 5 已被淘汰，运行 `midway daemon events --since 1 --limit 2` 会得到以下两行。游标已包含序号 1，因此缺失的是序号 2 至 5。

```text
lagged missed=4 next_seq=6
6 changed [REDACTED]
```

## 输出与退出

每条记录独占一行，以 LF 结尾并立即刷新。事件依次显示序号、名称和详情。两种输出格式都将详情固定显示为 `[REDACTED]`。

全局选项 `--json` 可放在 `daemon events` 前或后。输出为 NDJSON，每行一个独立的 JSON 信封。

```jsonl
{"schema_version":"1","ok":true,"data":{"kind":"lagged","missed":4,"next_seq":6}}
{"schema_version":"1","ok":true,"data":{"kind":"event","seq":6,"name":"changed","detail":"[REDACTED]"}}
```

达到上限、按 Ctrl-C、下游关闭输出管道，或服务端在确认订阅后于两帧之间正常关闭连接时，CLI 释放订阅并退出，退出码为 0。

| 退出码 | 原因 | 错误码 |
| --- | --- | --- |
| 2 | 参数无效，如 `--limit 0` | `MW-CLI-001` |
| 10 | 配置无效或路径不安全 | `MW-CFG-001`、`MW-CFG-002` |
| 20 | 守护进程离线，请用 `midway daemon serve` 启动后重试 | `MW-IPC-002` |
| 20 | 协议不兼容、帧过大、帧损坏或确认前断开、身份验证失败、嵌套过深 | `MW-IPC-001`、`MW-IPC-003` 至 `MW-IPC-006` |
| 1 | 内部读写等错误 | `MW-CORE-001` |

发生错误时，已输出的记录保持不变。默认模式向标准错误写入诊断信息，JSON 模式向标准输出追加一行 `ok=false` 的失败信封。详见[错误码目录](../error-codes.md)。
