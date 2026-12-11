# 测试索引

| target | 平台集 | feature/env gate | 一句话目的 | 相关源码 |
| --- | --- | --- | --- | --- |
| paths_isolation | linux, macos, windows | .env.test | 验证工作区版本、lint 继承、隔离环境变量缺失报错及宿主运行时拒绝 | crates/midway-core/src/paths/mod.rs |
