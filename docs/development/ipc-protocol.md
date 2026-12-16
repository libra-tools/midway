# Midway 本地 IPC 传输与协议边界

本文记录当前用户控制面的本地 IPC 传输约束与 v1 帧格式。FB-06 交付 Unix Domain Socket（UDS）同步传输，FB-16 交付 Windows Named Pipe 同步传输，FB-24 交付长度前缀信封编解码。FB-12 交付请求分派与协议版本协商，FB-32 交付事件订阅与回放，FB-17 管理实例锁、进程身份及陈旧端点恢复。本期不创建任何网络监听器，也不访问镜像、容器或虚拟机后端。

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

单独调用传输层的 `UdsListener::bind` 时按以下顺序执行。通过 `serve` 启动守护进程时，先执行下一节的实例检查。

1. 在创建目录或绑定之前检查路径字节的嵌入 NUL，以及 `sockaddr_un.sun_path` 的实际容量。容量包含结尾 NUL 所需空间，因此路径字节数必须严格小于数组容量。
2. 使用 `DirBuilderExt::mode(0o700)` 创建端点父目录，再显式设置并验证父目录权限恰为 `0o700`。
3. 直接调用 `UnixListener::bind`。若端点已经存在，返回实例冲突；不得预先删除、替换或接管已有 socket。
4. 立即将新建 socket 节点设为 `0o600`，再通过 `symlink_metadata` 验证其确为 socket 且 `mode & 0o777 == 0o600`。
5. 若权限设置或验证失败，关闭 listener，并仅对本次成功绑定创建的节点执行尽力清理；不返回权限未经验证的 listener。

私有的 `0o700` 父目录是 socket 创建到 chmod 之间的本地用户隔离边界。实现不修改进程全局 `umask`，避免影响其他线程的文件创建。

## 守护进程实例与陈旧恢复

每个 `MIDWAY_HOME` 使用一个稳定的 `midway.lock` 和一份可替换的 `midway.pid`。Unix 将两者放在隔离根目录中。Windows 将两者放在根目录下的 `.midway-instance` 中，该目录及其元数据使用当前用户 SID 的受保护 DACL。调用方可用 `InstanceRecord::path` 定位 PID 文件。

启动时先打开锁文件。Unix 用 `flock(LOCK_EX | LOCK_NB)` 取得独占锁，Windows 用 `LockFileEx` 非阻塞地独占偏移零的一个字节。Unix 还检查隔离根的上级目录，拒绝其他账户能替换路径的目录；系统管理的粘滞临时目录可用。持锁实例绑定端点，在同一目录写好临时 JSON 文件，再通过重命名发布 PID 记录，最后报告就绪。正常退出后保留锁文件，下次启动仍锁定同一文件。

| PID 记录字段 | 含义 |
| --- | --- |
| `pid` | 操作系统进程号，正整数 |
| `owner` | Unix 有效 UID 的十进制字符串，或 Windows 进程令牌的用户 SID 字符串 |
| `endpoint` | 该实例绑定的 Unix socket 绝对路径或本地 Windows 管道名 |
| `start_id` | macOS 使用 `{seconds, microseconds}`，取自 `proc_pidinfo(PROC_PIDTBSDINFO)` 返回的进程启动时间。Linux 使用 `{boot_id, ticks}`，分别取自内核启动 UUID 和 `/proc/<pid>/stat` 的第 22 字段。Windows 使用 `{filetime}`，取自 `GetProcessTimes` 的 64 位创建时间，单位为 100 纳秒 |
| `socket` | 仅 Unix 写入，`{device, inode}` 标识绑定时的 socket 节点 |

锁已被占用时，第二个实例立即返回 `MW-IPC-005`。锁空闲但 PID 已有存活进程时，守护进程查询该进程的所有者和原生启动身份。身份一致表示实例仍在，启动身份不同表示 PID 已重用。两种情况均返回 `MW-IPC-005`，保留原 PID 记录、端点和存活进程。

只有确认记录中的进程已消失，且文件所有者、端点名和资源身份均匹配时，才允许接管。Unix 对残留 socket 核对 UID、设备号和 inode，只有非阻塞连接明确返回“连接被拒绝”时才移除该节点。Windows 通过首个命名管道实例确认名称可用，绑定成功后才替换旧 PID 记录。所有者不符、PID 记录损坏、身份查询不确定、符号链接、重解析点或身份未知的已有端点，均返回 `MW-IPC-005` 并保留待检查的资源。

关闭时先唤醒监听线程、连接和订阅，等待工作线程退出。仍持锁时，守护进程重新查询自己的 `(pid, start_id)` 和所有者，并核对磁盘上的 PID 记录及文件身份。Unix 还要核对 socket 节点的所有者、设备号和 inode，才删除自己的 socket 和 PID 文件。Windows 的最后一个管道实例随句柄关闭而释放。显式 `shutdown()` 会返回清理错误，直接释放 `ServerHandle` 也会尝试清理。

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

## 请求分派与版本协商

守护进程只在通过对端认证的本地连接上读取上一节的长度前缀帧。`DaemonRequest` 是 `IpcRequest` 的线兼容超集：`Hello` 与 `Status` 只携带整数 `version`；`SubscribeEvents` 另外携带可选的 `since`。`since` 缺省，并且在为空时不写入 JSON。已有客户端发送的三种请求都可按 `DaemonRequest` 解码。客户端可在订阅请求中指定 `since` 以回放事件。

支持的协议版本是闭区间 `[1, 1]`。常量是 `MIN_PROTOCOL_VERSION = 1` 与 `MAX_PROTOCOL_VERSION = 1`。分派在进入任何业务处理之前检查请求里的 `version`，包括作为第一帧的 `Status` 和 `SubscribeEvents`。选中的协议版本是整数 `1`。

`Hello` 的成功回复与请求使用同一个 `request_id`，载荷为 `{"kind":"Hello","protocol_version":1}`。`Status` 在同一次请求和同一次回复里完成协商，返回 `protocol_version`、守护进程 `pid`、实际绑定的 `endpoint`，以及该实例当前的 `ready`。这四个字段都来自正在服务的实例，而不是来自客户端自称的值。

请求版本不在 `[1, 1]` 内时，回复不是成功的 Hello 或 Status。`request_id` 仍与请求相同。载荷携带机器可读的错误码和支持边界：

```json
{"kind":"Unsupported","code":"MW-IPC-001","min":1,"max":1}
```

`code` 固定为错误目录中的 `MW-IPC-001`。`min` 与 `max` 是结构化边界；判断支持区间时不依赖中文或英文说明文字。

监听线程在 Unix 上通过 `poll` 同时等待监听 socket 和专用停止描述符，在 Windows 上等待 `ConnectNamedPipe` 完成。每条连接由独立工作线程读写，最多同时占用 16 个工作槽。一条连接停在半帧或长订阅上时，其他工作槽仍能处理 `Status`。工作槽用条件变量等待，关闭时会唤醒等待者。共享锁只保护登记和调度，不跨越连接上的读写。

Windows 并发服务为每份管道设置 `MAX_PIPE_INSTANCES = WORKER_SLOTS + 1`。17 个内核实例分别供 16 个工作槽和 1 个备用监听实例使用。每份管道都以 `PIPE_ACCESS_DUPLEX | FILE_FLAG_OVERLAPPED` 创建，只有第一份附加 `FILE_FLAG_FIRST_PIPE_INSTANCE`。安全描述符为当前用户的 owner-only SDDL `O:<sid>D:P(A;;FA;;;<sid>)`，句柄不可继承，每次创建后通过 `GetSecurityInfo` 核对所有者与唯一的 `FILE_ALL_ACCESS` ACE。名字冲突返回 `MW-IPC-005`。接受连接后，监听线程先创建备用实例，再将已连接实例交给工作线程。最后一个服务端引用释放时先调用 `DisconnectNamedPipe`，再关闭句柄。

关闭时，监听线程和工作线程共用的停止标志置位。两个平台的 `ActiveSet` 都在同一把锁内关闭登记并取出活动连接，此后无法再登记或启动工作线程。Unix 对活动连接调用 `shutdown(Shutdown::Both)`，并关闭专用 socket 对的一端以唤醒 `poll`。Windows 将手动复位的停止事件置为有信号状态并保持到关闭结束，对活动管道调用 `CancelIoEx`。连接、读取和写入操作各自使用独立的完成事件，同时等待停止事件；会话读写还等待本会话的取消事件。停止或取消优先于完成，即使关闭发生在检查标志之后、提交 I/O 之前，等待也会立即醒来。工作线程取消待完成的操作后，通过 `GetOverlappedResult` 等待内核完成，再释放缓冲区和操作结构。Windows 监听线程也直接由停止事件唤醒。服务端写入完成后数据已进入管道缓冲区，刷新操作无需等待客户端读取。

`SubscribeEvents` 通过版本检查后，订阅钩子接管双向字节流、`request_id`、`since` 和停止信号，并负责写回复。未安装钩子时关闭连接。事件订阅通过 `SessionIo::try_clone_reader` 独立等待对端 EOF，同时用原会话写事件。Windows 上两个方向的重叠 I/O 可以同时进行。`SessionIo::shutdown_io` 唤醒本会话的读写，包括克隆的读取器。守护进程取消活动连接后、汇合线程前调用 `SubscribeHandler::on_server_shutdown`，供订阅方唤醒等待事件的工作线程。就绪标志在监听线程开始等待前置位，`Status.ready` 读取该标志。生命周期的关闭钩子在线程汇合后运行。

## 事件订阅与回放

服务端在 `ServeOptions::with_subscribe_handler` 中安装该实例共享的 `Arc<EventBroker>`。客户端在一条专用连接上发送 `SubscribeEvents`。省略 `since` 时，服务端在同一把锁内登记订阅并记录此刻的最新序号，然后发送 `Subscribed` 确认。此后发布的事件都在订阅范围内。指定 `since: N` 时，客户端请求序号严格大于 N 的事件。N 为 0 表示从第一条开始，N 大于当前最新序号时，订阅会等待序号超过 N。

以下示例中，客户端已处理序号 40，服务端最早仍保留序号 44。请求的 JSON 正文为

```json
{"schema_version":"1","request_id":"events-1","payload":{"kind":"SubscribeEvents","version":1,"since":40}}
```

服务端依次发出以下三个信封。每个信封都有独立的四字节大端长度前缀，并沿用请求的 `request_id`。示例按行展示各帧的 JSON 正文。

```jsonl
{"schema_version":"1","request_id":"events-1","payload":{"kind":"Subscribed","protocol_version":1}}
{"schema_version":"1","request_id":"events-1","payload":{"kind":"Lagged","missed":3,"next_seq":44}}
{"schema_version":"1","request_id":"events-1","payload":{"kind":"Event","seq":44,"name":"started","detail":"[REDACTED]"}}
```

- `Subscribed` 是成功流的第一帧。版本不受支持时，第一帧为上一节的 `Unsupported`，服务端不会登记订阅。
- `Event.seq` 在每个守护进程实例内从 1 开始，每次成功发布增加 1。并发发布者共用这一序列。每个订阅按序读取，`name` 为公开事件名称，敏感字段 `detail` 在进入事件环前已替换为 `[REDACTED]`。
- 事件环最多保留最近 256 条事件。设订阅下一条应读序号为 E，环内最早可读序号为 O。当 E < O 时，先发送 `Lagged`，其中 `missed = O - E`、`next_seq = O`。通知本身不占用事件序号。随后从 O 继续读取。如果期间再次发生覆盖，会先收到下一条滞后通知。

没有可读事件时，订阅线程在条件变量上等待。发布者更新事件环后唤醒订阅线程，帧编码和连接写入均在锁外完成。客户端关闭订阅连接即可退订。即使没有新事件，读取线程也会通过 EOF 或读取错误唤醒订阅线程。守护进程关闭时同样会唤醒空闲订阅，并在释放工作槽前结束会话 I/O、等待该会话的读取线程退出。

容器生命周期事件只使用四个封闭名称：`runtime.container.created`、`runtime.container.started`、`runtime.container.stopped`、`runtime.container.deleted`。帧字段 `detail` 仍是脱敏后的 `[REDACTED]`，容器 id 不进入事件帧，也不新增 `IpcRequest` 种类。不在封闭词汇内的事件名称返回 `MW-RT-012`。
