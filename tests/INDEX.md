# 测试索引

| target | 平台集 | feature/env gate | 一句话目的 | 相关源码 |
| --- | --- | --- | --- | --- |
| paths_isolation | linux, macos, windows | .env.test | 验证工作区版本、lint 继承、隔离环境变量缺失报错及宿主运行时拒绝 | crates/midway-core/src/paths/mod.rs |
| error_catalog | linux, macos, windows | .env.test | 验证错误码唯一性、登记表一致性、RedactedString 脱敏及 tracing 脱敏 | crates/midway-core/src/error/catalog.rs, crates/midway-core/src/redaction/mod.rs, crates/midway-core/src/telemetry/mod.rs |
| runtime_category | linux, macos, windows | .env.test | 验证 Runtime 类别、MW-RT-001 的退出码 30 与不可重试，以及信封类别标签 Runtime | crates/midway-core/src/error/catalog.rs, crates/midway-core/src/envelope/mod.rs |
| runtime_caps | linux, macos, windows | .env.test | 验证未声明能力返回 MW-RT-001 且资源数保持 0，并核对 midway-runtime 的 normal 依赖只有 midway-core、serde、thiserror | crates/midway-runtime/src/contract/mod.rs, crates/midway-runtime/src/fake/mod.rs |
| runtime_lifecycle | linux, macos, windows | .env.test | 验证假后端 create、start、stop、delete、inspect、list。同名返回 MW-RT-002，未知 id 返回 MW-RT-003，提交前取消返回 MW-RT-004，能力关闭返回 MW-RT-001 | crates/midway-runtime/src/lifecycle/mod.rs, crates/midway-runtime/src/fake/mod.rs |
| runtime_exec | linux, macos, windows | .env.test | 验证已声明 exec 时 4 字节输出退出码为 0，成功记录数为 1。长度大于 65536 返回 MW-RT-005。提交前取消返回 MW-RT-004。能力关闭返回 MW-RT-001。这三种拒绝的成功记录数都是 0 | crates/midway-runtime/src/exec/mod.rs, crates/midway-runtime/src/fake/mod.rs |
| runtime_pty | linux, macos, windows | .env.test | 验证已声明 pty 时 80 列 24 行可以读回，调整为 40 列 20 行后读回新尺寸，关闭后会话数为 0。尺寸 0 或 513 返回 MW-RT-006。512 列 512 行可以读回。提交前取消返回 MW-RT-004。能力关闭返回 MW-RT-001。这三种拒绝的会话数都是 0 | crates/midway-runtime/src/pty/mod.rs, crates/midway-runtime/src/fake/mod.rs |
| runtime_mount | linux, macos, windows | .env.test / lexical | 验证允许根之内的绝对路径形成 1 条挂载记录且该次调用的 mount_syscalls 为 0。含 .. 逃出允许根时返回 MW-RT-007，挂载数为 0。能力关闭返回 MW-RT-001。提交前取消返回 MW-RT-004。拒绝时挂载数都是 0 | crates/midway-runtime/src/mount/mod.rs, crates/midway-runtime/src/fake/mod.rs |
| runtime_mount | linux, macos | cfg(unix) | 验证符号链接目标在允许根之外时返回 MW-RT-007，挂载数为 0，允许根之外没有新文件 | crates/midway-runtime/tests/runtime_mount.rs |
| runtime_mount | windows | cfg(windows) | 验证符号链接目标在允许根之外时返回 MW-RT-007，挂载数为 0，允许根之外没有新文件 | crates/midway-runtime/tests/runtime_mount.rs |
| runtime_port | linux, macos, windows | .env.test | 验证同一项目同端口重复绑定返回 MW-RT-008 且绑定数为 1，端口 0 返回 MW-RT-009，能力关闭返回 MW-RT-001，提交前取消返回 MW-RT-004，且不打开套接字 | crates/midway-runtime/src/port/mod.rs, crates/midway-runtime/src/fake/mod.rs |
| runtime_network | linux, macos, windows | .env.test | 验证同一项目同名重复保留返回 MW-RT-010 且记录数为 1，空名称返回 MW-RT-010，能力关闭返回 MW-RT-001，提交前取消返回 MW-RT-004，且不创建网桥 | crates/midway-runtime/src/network/mod.rs, crates/midway-runtime/src/fake/mod.rs |
| version_surface_sync | linux, macos, windows | .env.test / MIDWAY_BOOTSTRAP_EXPECT / GITHUB_REF_NAME | 验证根版本引导锁定、workspace 继承、CLI 人读与 JSON 版本输出同步 | Cargo.toml, crates/midway-cli/Cargo.toml, crates/midway-cli/src/cmd/version.rs, crates/midway-core/src/envelope/mod.rs |
| cli_version | linux, macos, windows | .env.test | 验证版本 JSON 信封 schema_version 及无效参数退出码 2 与错误码 MW-CLI-001 | crates/midway-cli/src/main.rs, crates/midway-cli/src/cmd/version.rs, crates/midway-core/src/envelope/mod.rs |
| schema_load | linux, macos, windows | .env.test | 验证配置默认值、新状态版本、未知版本拒绝、结构错误映射及配置序列化往返 | crates/midway-core/src/config/mod.rs, crates/midway-core/src/state/mod.rs |
| config_paths | linux, macos, windows | .env.test | `explicit`、`mac_path`、`linux_path`、`windows_path` 验证路径选择，`unsafe_perms` 验证 Unix 权限与文件类型（ER-02 精确过滤 `test(=unsafe_perms)`），`parse`、`invalid` 验证 TOML 加载及错误码 | crates/midway-core/src/paths/mod.rs, crates/midway-core/src/config/toml.rs |
| uds | linux, macos | cfg(unix)；各平台原生测试 | 验证 UDS 0600 权限、原生 UID/GID 对端认证、未知/异用户拒绝、路径容量与纯本地字节流 | crates/midway-daemon/src/transport/mod.rs, crates/midway-daemon/src/transport/unix.rs |
| named_pipe | windows | cfg(windows)；windows-latest 原生测试 | 验证 Named Pipe 当前用户 owner、owner-only DACL、异 SID 拒绝、本地连接、双向字节流与远程拒绝 | crates/midway-daemon/src/transport/mod.rs, crates/midway-daemon/src/transport/windows.rs |
| codec_envelope | linux, macos, windows | .env.test | 验证 IPC 四字节大端信封与冻结字节夹具一致、超过 1 MiB 的长度在分配前拒绝、JSON 深度超过 32 拒绝，并在三端完成编解码往返 | crates/midway-ipc/src/codec.rs |
| codec_malformed | linux, macos, windows | .env.test | 验证截断帧、非法 UTF-8、非法 JSON、未知 schema_version 与帧内尾随非空白字节均返回 MW-IPC-004 | crates/midway-ipc/src/codec.rs |
| daemon_dispatch | linux, macos, windows | .env.test | 验证 Hello、Status、协议版本 1、超出 [1, 1] 的 MW-IPC-001 与结构化边界，以及半帧暂停时另一连接仍可完成 Status | crates/midway-daemon/src/server.rs |
| daemon_events | linux, macos, windows | .env.test | 验证订阅确认与脱敏、并发广播顺序、游标回放、256 条容量、滞后通知及空闲退订与关闭 | crates/midway-daemon/src/events.rs |
| daemon_lifecycle | linux, macos, windows | .env.test | 验证 PID 与原生启动身份、关闭清理、崩溃接管、实例冲突后端点与记录保持原样，以及 PID 重用时拒绝清理 | crates/midway-daemon/src/lifecycle/mod.rs, crates/midway-daemon/src/server.rs |
| cli_daemon_serve | linux, macos, windows | .env.test | `ready`、`hello`、`term`、`config`、`cleanup` 验证 `daemon serve` 的就绪行与存活连接、Hello、平台优雅终止退出 0、坏配置/不安全路径在绑定前失败，以及退出后 PID 与端点释放并可再次就绪 | crates/midway-cli/src/cmd/daemon.rs, crates/midway-cli/src/main.rs, crates/midway-cli/tests/cli_daemon_serve.rs |
| cli_status | linux, macos, windows | .env.test | `exit`、`schema`、`rpc`、`human`、`pid`、`endpoint` 验证 `daemon status` 的退出码、JSON 信封、单次 Status 请求及人读输出中的就绪状态、服务进程号与原生端点 | crates/midway-cli/src/cmd/status.rs, crates/midway-cli/src/cmd/mod.rs, crates/midway-cli/tests/cli_status.rs |
| cli_errors | linux, macos, windows | .env.test | `offline_exit`、`offline_code`、`config_exit`、`config_code`、`fault_exit`、`fault_code`、`redact`、`hint` 验证统一错误输出、退出码、断管处理、参数与配置脱敏及离线恢复提示 | crates/midway-cli/src/output/error.rs, crates/midway-cli/src/output/mod.rs, crates/midway-cli/src/main.rs |
| cli_events | linux, macos, windows | .env.test | `limit`、`exit`、`since`、`human`、`cancel`、`offline` 验证 `daemon events` 的逐行输出与计数、正常退出、游标回放与滞后通知、脱敏、取消与断管退订及离线错误 | crates/midway-cli/src/cmd/events.rs, crates/midway-cli/src/cmd/mod.rs, crates/midway-cli/tests/cli_events.rs |
| idle_budget | linux, macos, windows | .env.test / MIDWAY_RELEASE_BIN | `macos_cpu`、`macos_rss`、`linux_cpu`、`linux_rss`、`windows_cpu`、`windows_rss` 验证当前树 release 二进制在就绪后空闲采样不少于 60 秒且不少于 30 次，CPU 低于 0.5%（100 × CPU 秒 / 墙钟秒），峰值 RSS 低于 32 MiB | .github/workflows/ci.yml, crates/midway-cli/tests/idle_budget.rs |
| startup_latency | linux, macos, windows | .env.test / MIDWAY_RELEASE_BIN / MIDWAY_STARTUP_LATENCY_OUT / MIDWAY_STARTUP_LATENCY_DIR | `linux_ready`、`macos_ready`、`windows_ready` 测量从启动到首行就绪 JSON 的耗时并验证优雅退出，`summary` 校验三端记录的完整性、唯一性、版本和耗时 | .github/workflows/ci.yml, crates/midway-cli/tests/startup_latency.rs |
