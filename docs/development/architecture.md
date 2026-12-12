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
