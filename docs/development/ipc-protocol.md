# Midway 本地 IPC 传输与协议边界

本文记录当前用户控制面的本地 IPC 传输约束与 v1 帧格式。FB-06 交付 Unix Domain Socket（UDS）同步传输，FB-16 交付 Windows Named Pipe 同步传输，FB-24 交付长度前缀信封编解码。请求分派属于后续独立任务。本期不创建任何网络监听器，也不访问镜像、容器或虚拟机后端。

## 传输边界

`midway-daemon` 的 `transport` 模块提供平台无关错误映射，并分别在 Unix 和 Windows 上导出 `unix`、`windows` 后端。`UdsListener` 负责绑定与接受连接，`UdsStream` 负责客户端连接、保存已认证对端身份，并实现标准库的 `Read` 与 `Write` 委托。每次 UDS `accept` 和 `connect` 都必须先通过原生身份认证才能返回流。Windows 由 `NamedPipeListener` 与 `NamedPipeStream` 提供对应的本地同步字节流。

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

UDS 使用双向字节流。长度前缀帧格式见下文「帧与信封」。本传输层不定义请求分派或异步运行时。`no_tcp` 测试完成真实客户端/服务端双向字节交换并检查源码，证明本卡只构造本地 UDS。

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

## Windows Named Pipe 本地端点

Windows 端点直接使用 `MidwayPaths::socket_path` 中的 Win32 设备命名空间路径，不调用 `ensure_isolated_write_target`，因为 `\\.\pipe\...` 不属于 `MIDWAY_HOME` 文件系统树。生产校验只接受精确前缀 `\\.\pipe\`，其后的叶名称必须非空、不超过 240 个 UTF-16 代码单元，且不得包含反斜杠、正斜杠、NUL、`..` 或首尾空白。`\\localhost\pipe\...`、`\\127.0.0.1\pipe\...` 及其他远程 UNC 路径在调用 Win32 之前返回 `MW-CFG-002`。

`NamedPipeListener::create` 从当前进程令牌的 `TokenUser` 取得当前用户 SID，使用对齐缓冲区保存 SID，并构造 `O:<owner-sid>D:P(A;;FA;;;<owner-sid>)` 安全描述符。`D:P` 阻止继承 ACE，`FA` 对应 Named Pipe 内核文件对象的 `FILE_ALL_ACCESS`（`0x001F_01FF`）。显式 `SECURITY_ATTRIBUTES` 禁止句柄继承，并随 `CreateNamedPipeW` 传入；创建参数固定为：

- `PIPE_ACCESS_DUPLEX | FILE_FLAG_FIRST_PIPE_INSTANCE`；
- `PIPE_TYPE_BYTE | PIPE_READMODE_BYTE | PIPE_WAIT | PIPE_REJECT_REMOTE_CLIENTS`；
- 单实例、有界输入输出缓冲区和有限等待时间。

创建重复实例时，`ERROR_ACCESS_DENIED`、`ERROR_ALREADY_EXISTS` 或 `ERROR_PIPE_BUSY` 映射为 `MW-IPC-005`。客户端的 `ERROR_ACCESS_DENIED` 同样表示权限拒绝，`ERROR_FILE_NOT_FOUND` 映射为 `MW-IPC-002`，`ERROR_PIPE_BUSY` 仅通过有界 `WaitNamedPipeW` 等待。

## 真实句柄 owner 与 DACL 校验

创建成功后立即对真实服务端句柄调用 `GetSecurityInfo(..., SE_KERNEL_OBJECT, OWNER_SECURITY_INFORMATION | DACL_SECURITY_INFORMATION, ...)`。安全描述符由 `LocalFree` 的 RAII 包装释放，SID 与 ACL 仅在该描述符存活期间借用。校验必须同时满足：

1. owner SID 与当前进程令牌用户 SID 经 `EqualSid` 比较相同；
2. DACL 非空且 `AclSizeInformation.AceCount == 1`；
3. 唯一 ACE 为 `ACCESS_ALLOWED_ACE_TYPE`，`AceFlags == 0`；
4. 内核返回的 ACE mask 恰为 `FILE_ALL_ACCESS`，不是创建前的泛型 `GENERIC_ALL`；
5. ACE SID 与 owner SID 相同。

任一不符均返回 `MW-IPC-005` 并关闭句柄。`other` 测试通过 `GetEffectiveRightsFromAclW` 对真实 DACL 分别计算 `WinAnonymousSid`（`S-1-5-7`）与 `WinWorldSid`（`S-1-1-0`）的有效权限，两者都必须为零，并通过生产 `authorize_sid` 返回 `MW-IPC-005`，无需创建第二个操作系统账户。

## 本地连接与双向字节流

服务端通过 `ConnectNamedPipe` 接受连接，并将 `ERROR_PIPE_CONNECTED` 视为客户端已连接的成功状态。客户端只连接通过严格校验的 `\\.\pipe\...` 路径。`ReadFile`、`WriteFile` 与 `FlushFileBuffers` 实现标准 `Read`/`Write`，处理部分写入和断流 EOF，供后续长度前缀协议使用。

`PIPE_REJECT_REMOTE_CLIENTS` 在创建时固定传入，listener 记录该策略。`GetNamedPipeInfo` 只用于验证真实句柄是 `PIPE_SERVER_END` 且不是 `PIPE_TYPE_MESSAGE`，不用于读取远程拒绝标志。`local` 测试先验证远程 UNC 路径被生产校验拒绝，再用原生 `CreateFileW` 证明 localhost 与 127.0.0.1 形式无法打开活动管道，最后通过 `\\.\pipe\...` 对同一 listener 成功完成 owner 实连。

`crates/midway-daemon/tests/named_pipe.rs` 以 `#![cfg(windows)]` 隔离整个目标，在 Unix 上形成空且无警告的测试目标。六个用例 `owner`、`dacl`、`connect`、`other`、`roundtrip`、`local` 均在 `windows-latest` 原生执行，使用唯一管道名，不修改进程环境变量。

## 帧与信封

`midway-ipc` 定义 v1 线帧。一帧是 4 字节大端无符号长度，后接恰好该长度的 UTF-8 JSON。长度只计算 JSON 正文，不含这 4 个前缀字节。没有换行分帧。

`MAX_FRAME_BYTES` 为 `1_048_576`（1 MiB）。声明长度大于该值（含 `u32::MAX`）时，编解码器在分配任何载荷缓冲区之前返回 `MW-IPC-003`。声明长度恰为 `1_048_576` 仍在上限之内。

JSON 容器深度上限为 `32`。对象 `{` 与数组 `[` 各计一层；字符串内部的括号不计。深度达到 33 及以上时，在 `serde_json` 解析该值之前返回 `MW-IPC-006`。该判断不依赖 `serde_json` 默认的 128 层递归上限。

信封字段顺序固定为 `schema_version`（字符串 `"1"`）、`request_id`（字符串）、`payload`。`payload` 使用内部标签 `kind`，取值为 `Hello`、`Status` 或 `SubscribeEvents`，并带整数 `version`。冻结的 Hello 夹具正文为 89 字节，前缀为 `00 00 00 59`：

```json
{"schema_version":"1","request_id":"req-envelope","payload":{"kind":"Hello","version":1}}
```

| 条件 | 类型化错误 | 公开错误码 |
| --- | --- | --- |
| 声明长度超过 1_048_576 | `IpcCodecError::FrameTooLarge` | `MW-IPC-003` |
| JSON 容器深度超过 32 | `IpcCodecError::NestingTooDeep` | `MW-IPC-006` |
| 长度前缀不足 4 字节，或在读满声明的正文长度前遇到 EOF | `IpcCodecError::Truncated` | `MW-IPC-004` |
| 声明范围内的正文含非法 UTF-8 字节序列 | `IpcCodecError::InvalidUtf8` | `MW-IPC-004` |
| 正文含 JSON 语法错误，或 JSON 值不符合信封结构 | `IpcCodecError::InvalidJson` | `MW-IPC-004` |
| 信封的 `schema_version` 字符串取值未知，例如 `"2"` | `IpcCodecError::UnknownSchema` | `MW-IPC-004` |
| 完整信封之后、声明长度以内还有 JSON 空白以外的字符 | `IpcCodecError::TrailingBytes` | `MW-IPC-004` |

帧内允许尾随 JSON 空白（空格、制表符、回车、换行）。读取器只消费当前帧的声明长度，后续字节留给下一次读取。上述五类错误对外均使用错误目录中的固定消息。

信封的 `schema_version` 决定数据模式，未知值返回 `MW-IPC-004`。载荷的 `version` 用于协议协商。编解码器会原样保留 Hello、Status、SubscribeEvents 的 `u32` 版本。例如，`schema_version` 为 `"1"` 且 Hello 的 `version` 为 `99` 时解码成功。FB-12 的守护进程分派负责对超出支持区间的版本返回 `MW-IPC-001`，并告知支持区间 `[1, 1]`。CLI `--json` 使用独立的 `ok` / `data` / `error` 信封。
