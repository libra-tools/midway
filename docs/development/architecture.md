# 当前用户的控制面配置与状态

`midway-core` 在内存中解析当前用户的配置和状态。两个模型分别使用整数 `schema_version` 管理格式版本。加载操作只读取传入的 JSON 文本，不访问宿主运行时，也不迁移镜像、容器或虚拟机数据。

| 模型 | 版本 1 的字段与默认值 | 加载规则 |
| --- | --- | --- |
| `MidwayConfig` | `schema_version` 默认为 `1`，`disable_host_runtime` 默认为 `true` | 空文本、纯空白文本和 `{}` 均生成默认配置。对象可以单独覆盖布尔型的运行时隔离偏好。 |
| `MidwayState` | `new()` 将 `schema_version` 设为 `1`，将控制面配置档名称列表 `profiles` 设为空列表 | 已保存的状态必须显式声明版本。省略 `profiles` 时加载为空列表。 |

两个加载器都拒绝不受支持的版本、未知字段、重复字段和类型错误。调用方将 `ConfigError` 或 `StateError` 转为 `MidwayError` 后，得到错误码 `MW-CFG-001` 和固定的公开消息。配置可通过 `to_json_string()` 序列化，重新加载后各字段值保持一致。
