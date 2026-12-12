# Midway 本地 IPC 传输与协议边界

本文记录当前用户控制面的本地 IPC 传输约束。FB-06 只交付 Unix Domain Socket（UDS）同步传输；Windows Named Pipe 属于后续 FB-16，信封编解码与请求分派分别属于后续独立任务。本期不创建任何网络监听器，也不访问镜像、容器或虚拟机后端。

## 传输边界

`midway-daemon` 的 `transport` 模块提供平台无关错误映射，并在 Unix 上导出 `unix` 后端。`UdsListener` 负责绑定与接受连接，`UdsStream` 负责客户端连接、保存已认证对端身份，并实现标准库的 `Read` 与 `Write` 委托。每次 `accept` 和 `connect` 都必须先通过原生身份认证才能返回流。

| 内部错误 | 公开错误码 | 适用条件 |
| --- | --- | --- |
| `TransportError::UnsafePath` | `MW-CFG-002` | 端点逃逸隔离根、含 NUL、超过原生路径容量或文件类型/权限不安全 |
| `TransportError::PeerDenied` | `MW-IPC-005` | 凭据查询失败、凭据结构异常、UID/GID 不匹配或端点实例冲突 |
| `TransportError::Unreachable` | `MW-IPC-002` | 客户端无法连接守护进程端点 |
| `TransportError::Io` | `MW-CORE-001` | 服务端绑定、文件系统或流操作出现意外 I/O 错误 |

转换为 `MidwayError` 后只保留固定公开消息，不暴露原始路径、原生错误文本或可能的敏感信息。

## 隔离路径与绑定顺序

socket 端点来自 `MidwayPaths::socket_path`，并通过 `ensure_isolated_write_target` 解析为严格位于 `MIDWAY_HOME` 内的绝对路径。实现不使用工作目录回退或宿主默认端点。

绑定按以下顺序执行：

1. 在创建目录或绑定之前检查路径字节的嵌入 NUL，以及 `sockaddr_un.sun_path` 的实际容量。容量包含结尾 NUL 所需空间，因此路径字节数必须严格小于数组容量。
2. 使用 `DirBuilderExt::mode(0o700)` 创建端点父目录，再显式设置并验证父目录权限恰为 `0o700`。
3. 直接调用 `UnixListener::bind`。若端点已经存在，返回实例冲突；不得预先删除、替换或接管已有 socket。
4. 立即将新建 socket 节点设为 `0o600`，再通过 `symlink_metadata` 验证其确为 socket 且 `mode & 0o777 == 0o600`。
5. 若权限设置或验证失败，关闭 listener，并仅对本次成功绑定创建的节点执行尽力清理；不返回权限未经验证的 listener。

私有的 `0o700` 父目录是 socket 创建到 chmod 之间的本地用户隔离边界。实现不修改进程全局 `umask`，避免影响其他线程的文件创建。

## 原生对端身份

身份结构 `PeerIdentity` 包含有效 UID、有效 GID 和可选 PID。授权同时比较 UID 与 GID；任一不匹配均拒绝。存在 PID 时还必须为正数，未知或畸形身份不能放行。

| 平台 | 原生接口 | 结构校验 | 返回身份 |
| --- | --- | --- | --- |
| macOS | `getsockopt(fd, SOL_LOCAL, LOCAL_PEERCRED, ...)` | 返回长度必须等于 `xucred` 大小，`cr_version == XUCRED_VERSION`，且至少一个有效附加组 | `cr_uid`、首个 `cr_groups` 作为 GID，PID 为 `None` |
| Linux | `getsockopt(fd, SOL_SOCKET, SO_PEERCRED, ...)` | 返回长度必须等于 `ucred` 大小，且 `pid > 0` | 原生 PID、UID、GID |

所有 `getsockopt` 失败均映射为 `MW-IPC-005`，并在失败后立即保存原生错误作为内部 source。macOS 不使用其他凭据接口静默回退。无效 fd、未连接 socket、缺失凭据选项和结构长度异常都采用同一拒绝边界。

## 同步字节流

UDS 使用双向字节流，后续协议卡可在 `Read`/`Write` 之上实现长度前缀帧，而本卡不提前定义请求分派或异步运行时。`no_tcp` 测试完成真实客户端/服务端双向字节交换并检查源码，证明本卡只构造本地 UDS。

## 测试矩阵

`crates/midway-daemon/tests/uds.rs` 以 `#![cfg(unix)]` 隔离整个目标，Windows 上形成空且无警告的测试目标。每个用例使用独立 `TempDir` 和 `MidwayPaths::isolated_for_test`，不修改进程环境变量。

| 测试 | 平台 | 验证内容 |
| --- | --- | --- |
| `mac_mode` | macOS | socket `0600`、父目录 `0700` 与文件类型 |
| `mac_same` | macOS | 真实连接接受、`LOCAL_PEERCRED` 同 UID/GID 认证与重复查询 |
| `mac_other` | macOS | 合成异 UID、异 GID 均返回 `MW-IPC-005` |
| `mac_unknown` | macOS | 无效 fd 与非法 PID 均返回 `MW-IPC-005` |
| `linux_mode` | Linux | socket `0600`、父目录 `0700` 与文件类型 |
| `linux_peer` | Linux | `SO_PEERCRED` 正 PID、同 UID/GID 接受及异 UID/GID 拒绝 |
| `long_path` | Unix | 256 字节组件与嵌入 NUL 在创建父目录前返回 `MW-CFG-002` |
| `no_tcp` | Unix | 真实 UDS 双向流量、socket 文件类型及禁止网络构造的源码守卫 |
