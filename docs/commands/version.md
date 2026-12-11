# `midway version` 与版本参数说明

`midway` 提供顶层 `--version` 选项及 `midway version` 子命令，用于输出当前二进制版本号（单一继承自工作区根 `Cargo.toml` 的 `[workspace.package].version`）。所有命令错误与 JSON 输出结构均遵循统一信封契约。

## 命令语法

```text
midway --version
midway -V
midway version [--json]
midway --help
```

## 参数与选项

| 参数 | 作用域 | 说明 |
| --- | --- | --- |
| `--version` / `-V` | 顶层 CLI | 打印单行人读版本号并退出 `0` |
| `version` | 子命令 | 查询当前 CLI 版本信息 |
| `--json` | 全局选项 | 以 `schema_version = "1"` 的 JSON 信封输出成功结果或结构化错误 |
| `--help` / `-h` | 全局选项 | 显示命令或子命令帮助并退出 `0` |

## 输出格式

### 人读模式

`midway --version` 与 `midway version` 在标准输出打印 `midway <版本号>`：

```sh
midway --version
# midway 0.1.0

midway version
# midway 0.1.0
```

### JSON 信封模式（`--json`）

启用 `--json` 后，标准输出返回统一信封格式，其中 `schema_version` 固定为字符串 `"1"`：

- 成功时：`ok` 为 `true`，包含 `data` 对象（不含 `error`）。
- 失败时：`ok` 为 `false`，包含 `error` 对象（`code`、`category`、`message`、`hint`、`retryable`），不含 `data`。

成功示例：

```sh
midway version --json
```

```json
{"schema_version":"1","ok":true,"data":{"version":"0.1.0"}}
```

## 错误与退出码

关于所有错误码及跨子系统语义，参见[错误码登记表](../error-codes.md)。

| 场景 | 错误码 | 退出码 | 说明 |
| --- | --- | --- | --- |
| 查询成功或显示帮助 | — | `0` | 正常返回版本或帮助信息 |
| 未知参数、非法选项或缺少子命令 | `MW-CLI-001` | `2` | 命令行参数或用法错误 |

人读模式失败示例（标准错误输出）：

```sh
midway --no-such-flag
# error[MW-CLI-001]: unexpected argument '--no-such-flag' found
# hint: Run `midway --help` for valid options and subcommands.
# exit code: 2
```

JSON 模式失败示例（标准输出）：

```sh
midway --no-such-flag --json
```

```json
{"schema_version":"1","ok":false,"error":{"code":"MW-CLI-001","category":"Cli","message":"unexpected argument '--no-such-flag' found","hint":"Run `midway --help` for valid options and subcommands.","retryable":false}}
```
