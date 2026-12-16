# UI-01 GUI 三栈对照（GPUI / Tauri / Iced）

本计划不选定框架。本文对应 [长期路线图](plan/plan-long.md) 的 `UI-01` 能力条目，由 [运行时契约计划](plan/plan-20261214-runtime-contract.md) 的 `GS-01` 任务卡产出。

范围与约束（`ADR-RC-05`、`ADR-RC-08`、`DEFER-RC-01`、`DEFER-RC-05`、`DEFER-RC-06`）：本文只整理公开架构与契约接入机制对照，不做可运行原型，不修改源码、`Cargo.toml` 或 `Cargo.lock`。三端安装包体积与空闲 RSS 实测受 `DEFER-RC-06` 延后，本文不声称三端测量数值（`Platform set: agnostic`）。[兼容分级矩阵](../../COMPOSE_COMPATIBILITY.md#L41-L43) 中图形界面在三端的等级仍为 `unsupported`，生产 GUI 实施仍须先由独立 ADR 选定技术栈（`DEP-RC-05`）。

事件与 IPC 基线：`crates/midway-daemon/src/events.rs:16-34` 固定事件环容量 `EVENT_RING_CAPACITY = 256` 与 `EventFrame`（`Subscribed`、`Event`、`Lagged`）；`crates/midway-daemon/src/events.rs:93-99` 与 `crates/midway-core/src/redaction/mod.rs:35-38` 决定 `Event.detail` 经 `RedactedString` 的 `Display` 输出 `[REDACTED]`；`docs/development/ipc-protocol.md:146-190` 固定协议版本闭区间 `[1, 1]`、三类请求（`Hello`、`Status`、`SubscribeEvents`）与四个封闭容器生命周期事件名称。

## GPUI

### 打包模型

Zed 所用的 GPUI 是 Rust 原生 GPU 界面框架，混合即时模式与保留模式。视图跨帧保留状态，收到变更通知后按当前状态构建元素树，经布局与绘制生成提交给 GPU 的渲染场景。Midway 的 GUI 可编译为单个 Rust 可执行文件，直接链接 `midway-core` 与 `midway-ipc`，无需随包分发 WebView 运行时。守护进程仍独立运行。

Linux 通过 Wayland 或 X11 创建窗口；Zed 早期 Linux 路径通过 Blade 调用 Vulkan，新近 Linux 窗口路径引入了 `gpui_wgpu`。macOS 使用 Cocoa（AppKit）与 Metal。Windows 使用 Win32，其上游安装要求列出 DirectX 11，因此不能把 DirectX 12 列为唯一硬件门槛。

发布阶段可用 cargo-bundle 生成应用包，用 WiX 制作 Windows MSI，或接入各平台原生安装工具链。构建阶段需核对 Metal 着色器的编译与打包方式，并在 Linux 验证 Vulkan 着色器编译、首次管线创建开销与目标机驱动兼容性。按 `ADR-RC-08` 与 `DEFER-RC-05`，本节只记录候选机制，生产依赖变更留待 GUI 选型 ADR。

### 空闲资源

静态窗口可按需重绘。光标闪烁、动画或持续到达的终端输出仍会请求新帧。停止重绘后，GPU 上下文、交换链缓冲区与字形图集仍可能继续驻留显存或内存。按 `DEFER-RC-06`，三端安装包体积、空闲 RSS 与 CPU 占用留待后续 ADR 立项后用原型实测。后续测量应区分静态窗口、终端光标闪烁与窗口最小化三种状态，单独统计 GPU 资源驻留。

### 终端输入

Rust 侧按焦点分派原始按键事件，先处理应用快捷键，再将终端接管的方向键、功能键与组合键按终端模式编码后写入 PTY。输入法（IME）预编辑文本只在光标处显示，待提交后再写入 PTY，避免同一次输入经按键与文本两套回调重复发送。

原型可按 `midway-runtime` 的 PTY 契约收发字节，用 `alacritty_terminal` 一类 ANSI 状态机解析输出并维护离屏字符网格。自定义 GPUI 元素负责等宽文本布局，在画布上绘制可见行、选区与光标。该路径省去 XTerm.js 的 DOM 层，但仍需自研宽字符占位、候选窗定位与窗口缩放后的行列数同步。

### 可访问性

GPUI 上游已接入 AccessKit（`accesskit`）。平台桥接目标为 macOS 的 NSAccessibility、Windows 的 UI Automation 与 Linux 的 AT-SPI。桥接层可传递语义树与辅助操作，但自绘终端的像素本身不自动生成文本语义。

自定义控件需提供稳定的节点标识、角色、名称、边界与焦点状态。终端还需暴露可读文本、插入点与选区，并处理辅助技术发起的导航操作。三端实际覆盖度仍需分别配合 VoiceOver、Narrator 与 Orca 实测，重点检查滚屏后焦点稳定性与增量输出朗读去重。

### 事件游标

IPC v1 的事件 detail 恒为 [REDACTED]，容器 id 不在事件帧上。进程内可用异步任务管理专用订阅连接，通过有界通道通知 GPUI 主线程。Unix 使用同用户 UDS，Windows 使用仅所有者可访问的 Named Pipe。按 `docs/development/ipc-protocol.md`，客户端发送版本为 1 的 `SubscribeEvents`。现有 `midway-ipc` 的 `IpcRequest::SubscribeEvents` 仅含 `version`，携带可选游标 `since` 时需按服务端 `DaemonRequest` 的线格式编码。

- 首次订阅省略 `since`，从登记后的新事件开始；收到 `Subscribed` 确认协议版本后再触发初始快照查询。
- 处理 `Event { seq, name, detail }` 后记录 `seq`。经 `Status` 返回的 `pid` 确认仍为同一守护进程实例时，重连传入 `since: N` 只回放序号大于 N 的事件；无法确认实例连续性时丢弃旧游标，重新订阅并全量刷新。
- `crates/midway-daemon/src/events.rs` 的事件环最多保留最近 256 条事件。收到 `Lagged { missed, next_seq }` 时记录缺口、将列表标为失效，继续读取服务端从 `next_seq` 开始的回放；通知本身不推进已处理事件的游标。

四个容器生命周期事件名称（`runtime.container.created`、`runtime.container.started`、`runtime.container.stopped`、`runtime.container.deleted`）只触发列表刷新请求，不从事件名称或序号推断容器身份。连续失效事件合并为一次在途查询；查询期间若再次收到新事件，完成后至多补查一次。快照须来自独立的容器查询路径，IPC v1 的 `Status` 只报告守护进程状态；事件携带非秘密资源 id 留待 `DEFER-RC-01` 升版处理。

## Tauri

### 打包模型

Tauri v2 是混合架构。应用主体是 Rust 进程，负责窗口、系统集成与本地 IPC。界面由 HTML、CSS 与 JavaScript 构建，交给操作系统提供的 WebView 渲染：macOS 使用 WKWebView，Windows 使用 WebView2，Linux 使用 WebKitGTK。安装包默认不随包携带 Chromium，渲染引擎版本由宿主系统决定，同一套前端须在三种引擎上分别验证。

打包由内置的 `tauri-bundler` 完成。

| 平台 | 产物 | WebView 来源 |
|---|---|---|
| macOS | `.app`、`.dmg` | 系统自带 WKWebView，版本随系统更新 |
| Windows | `.msi`（WiX）、NSIS `-setup.exe` | 系统已安装的 WebView2 Runtime，缺失时由安装器处理 |
| Linux | `.deb`、`.rpm` | 软件包声明对发行版 WebKitGTK 4.1 的依赖 |
| Linux | AppImage | 随包携带依赖库，不依赖发行版软件包管理器 |

按 Tauri v2 Windows 安装器机制，默认在运行时缺失时下载 WebView2 引导程序，也可配置内嵌引导程序、内嵌离线安装包或固定运行时版本；后两档面向离线环境，会把运行时体积并入分发物。`.msi` 只能在 Windows 构建，NSIS 可有条件地交叉构建。Tauri v2 更新插件要求更新包带签名并由内置公钥校验，且该签名不替代 macOS 公证或 Windows Authenticode。

Midway 若采用此路径，发布流程会增加前端构建、前端依赖审计与多套签名密钥维护，而既有 Rust crate 可直接留在主进程复用。三端安装包体积实测受 `DEFER-RC-06` 延后；后续原型须按产物格式与 WebView2 捆绑方式分别记录，不得将 AppImage 与 `.deb` 合并统计。

### 空闲资源

空闲开销分布在多个进程中。Rust 主进程持有窗口、后台任务与守护进程订阅连接；WebView 另起渲染、网络、GPU 等辅助进程，具体划分取决于宿主引擎。WebView2 运行一组 `msedgewebview2.exe` 进程，WebKit 系引擎使用独立的网页内容进程与网络进程，仅统计主进程会低估整体开销。

窗口空闲时，已加载的脚本、样式、字体、DOM 与 JavaScript 堆继续驻留渲染进程；前端持有的终端回滚缓冲区也计入其中。定时器、CSS 动画与光标闪烁会持续唤醒渲染线程，需要在窗口隐藏后停用。后台窗口常见三类策略：

- **保留 WebView：** 恢复显示最快，渲染进程常驻。
- **依赖引擎节流或挂起：** Tauri 的 `backgroundThrottling` 配置在桌面端仅支持 macOS 14 及以上，Windows 与 Linux 不支持，无法假定三端行为一致。
- **销毁 WebView 仅留 Rust 主进程：** 可释放前端堆，但再次打开需重建页面；因此订阅游标与会话状态必须留在 Rust 侧恢复。

本节不给出 RSS 或 CPU 数值，实测受 `DEFER-RC-06` 延后。后续原型须按完整进程树口径分别测量前台空闲、窗口隐藏与销毁 WebView 三种状态，并在 macOS 留意系统托管的 WebKit 辅助进程归集。

### 终端输入

常见做法是在 WebView 中运行 xterm.js 一类终端组件，在前端解析转义序列并用 DOM、Canvas 或 WebGL 绘制，键盘输入经 Tauri IPC 送达 Rust 主进程，再写入 PTY 后端。Tauri 文档指出普通事件机制使用 JSON 载荷、并非面向低延迟或高吞吐场景，因此终端字节流应使用保序的 `Channel` 批量写入，并由前端回执消费进度形成背压。

目前仓库内该链路仍无宿主 PTY 传输：`IpcRequest` 仅有 `Hello`、`Status`、`SubscribeEvents`；`midway-runtime` 只有内存 `pty` 契约且将行列约束在 `1..=512`，不打开真实终端。后续接入时，前端上报的终端尺寸须在 Rust 侧按同一闭区间校验。

输入法组合由三种渲染引擎各自实现，须分别验证：

| 引擎 | 需要验证的输入法行为 |
|---|---|
| WKWebView | `compositionend` 与确认键 `keydown` 的先后顺序，避免上屏回车误当作终端命令提交 |
| WebView2 | 组合期间 `keydown` 的 `keyCode` 为 `229`，不得直接编码写入 PTY |
| WebKitGTK | 依赖 GTK 输入法模块，须在 IBus/Fcitx、X11/Wayland 组合下检查预编辑与候选窗位置 |

三端均须保证组合结束时文本只提交一次。浏览器加速键与系统菜单也会竞争终端快捷键：WebView2 需评估关闭默认浏览器加速键（避免 `Ctrl+R`、`F5` 刷新丢失前端状态或抢走 shell 历史搜索）；Windows 与 Linux 下须按选区区分或重新映射 `Ctrl+C`，粘贴前需确认多行并遵循终端括号粘贴模式。

### 可访问性

常规表单、列表、按钮与对话框可直接继承浏览器引擎的可访问性实现：语义化 HTML 与 WAI-ARIA 由 WebView 映射到 macOS NSAccessibility、Windows UI Automation 与 Linux AT-SPI，前提是前端保证焦点顺序、对话框关闭后还原焦点并响应系统高对比度与减少动画设置。WebKitGTK 与 Orca 仍须单独实测。

终端视图是主要例外。绘制在 `<canvas>` 或 WebGL 上的像素对读屏器透明，须依赖像 xterm.js `screenReaderMode` 那样的 DOM 覆盖层暴露可见行，并通过 ARIA live region 节流播报增量输出。后续原型应使用 VoiceOver、NVDA 与 Orca 核验逐行回读、当前输入行播报与高频输出中断能力。

### 事件游标

IPC v1 的事件 detail 恒为 [REDACTED]，容器 id 不在事件帧上。前端从单条 `Event` 只能获知序号与四个生命周期事件名，无法识别具体容器身份。四个生命周期名称（`runtime.container.created`、`runtime.container.started`、`runtime.container.stopped`、`runtime.container.deleted`）在 Tauri 中只能作为状态失效信号使用。

订阅连接必须由 Rust 主进程独占，经同用户 UDS 或仅 owner 访问的 Named Pipe 保持单条经过身份校验的 `SubscribeEvents` 连接，避免多个窗口耗尽守护进程工作槽；`Status` 查询走另一条连接。主进程仅经 Tauri `Channel` 或事件向 WebView 发送去抖的「容器列表失效」提示，不暴露 socket 路径、管道句柄或通用 IPC 透传命令。

游标恢复规则为：首次连接省略 `since`，在 `Subscribed` 之后再拉取列表；断线后先经 `Status` 核对 `pid` 是否为同一守护进程实例，一致时带上次已处理的 `seq` 作为排他 `since` 重连，若 `pid` 变化或无法确认连续性则清零游标全量重连；收到 256 条环溢出触发的 `Lagged { missed, next_seq }` 后触发列表失效与整体刷新，并从 `next_seq` 续读。`missed` 只代表丢失条数，不可用于推断容器 id。按容器增量更新留待后续 IPC 列表查询与 `DEFER-RC-01` 升版解决。

## Iced

### 打包模型

Iced 采用受 Elm 启发的纯 Rust 架构，应用状态由 `update` 演进，界面由 `view` 描述。窗口与原生事件来自 `winit`，GPU 渲染由 `wgpu` 覆盖 Metal、Vulkan、DirectX 12，另可启用 `tiny-skia` 软件渲染后端。GUI 可构建为普通 Cargo 二进制，直接复用 `midway-core` 与 `midway-ipc`，不引入 Chromium 或系统 WebView 运行时。

生成 macOS、Windows、Linux 安装包仍需 `cargo-packager`、WiX、`create-dmg` 等外部工具处理签名、图标、安装器与分发格式。系统运行依赖主要是窗口系统、GPU 驱动或 Wayland/X11 客户端库；在虚拟机或无硬件加速环境下可由软件光栅化提供回退，具体组合须待锁定 Iced 与后端版本后实测验证。三端安装包体积实测按 `DEFER-RC-06` 延后，本文不给出体积数值。

### 空闲资源

Iced 应用通常在单进程内运行 `update` / `view` 消息循环。无界面交互或事件到达时，`iced::Subscription` 驱动的异步流挂起等待连接、定时器或其他消息源，不需轮询业务状态，实际唤醒频率取决于订阅、动画与窗口事件。

空闲不等于渲染资源释放：`wgpu` 的 surface、纹理、交换链缓冲区与字体图集可能继续驻留，软件后端的帧缓冲与字体缓存也占用内存；窗口遮挡、最小化、后端选择与字体规模均会影响实测结果。三端空闲 RSS 与 CPU 实测按 `DEFER-RC-06` 延后，本文不给出测量数值。

### 终端输入

终端部件需在 widget 层接收 `keyboard::Event`，处理按键、修饰键、文本提交与 IME preedit，再编码为 PTY 字节流。中文等组合输入须区分预编辑显示与最终提交，避免将未上屏文本提前写入 PTY。

Iced 没有内置完整终端 widget。支持交互式 PTY 需自研 `canvas` 或 `shader` 绘制网格，并接入 `alacritty_terminal` 一类 ANSI 状态机维护转义序列、光标、行列与屏幕缓冲；选区、剪贴板、回滚、焦点、鼠标事件与终端尺寸同步均须应用层显式实现。

### 可访问性

Iced 的跨平台可访问性依赖其版本对应的 `accesskit` 集成深度。内置标准控件能否向 macOS NSAccessibility、Windows UI Automation 与 Linux AT-SPI 暴露一致语义，须锁定版本后分平台实测，不能仅从纯 Rust API 推定三端读屏行为相同。

自定义 `canvas` 或 `shader` 终端没有内建文本、光标与选区语义，实现者须显式维护 `AccessKit` 节点树映射角色、名称、值、焦点与动作，并在高频终端输出下控制树更新频率以防事件风暴。

### 事件游标

IPC v1 的事件 detail 恒为 [REDACTED]，容器 id 不在事件帧上。事件接入可建模为 `iced::Subscription` 流：在专用同用户 UDS 或仅 owner 访问的 Named Pipe 连接上发送版本 1 的 `SubscribeEvents`（携带可选 `since`），读取 4 字节大端长度前缀 JSON 帧。连接端点仍受现有本地同用户隔离规则约束。

订阅流将解码结果转为类型化 `Message` 派发给 `update`：`Subscribed` 确认 `protocol_version`，`Event` 传递 `seq`、`name`、`detail`，`Lagged` 报告 `missed` 与 `next_seq`。客户端用已处理的 `Event.seq` 更新排他游标，收到 `Lagged` 后触发列表状态失效并从 `next_seq` 恢复读取，重连前经 `Status` 比对守护进程 `pid` 避免跨重启游标错配。`EventBroker` 环容量为 256 条，过旧游标会优先收到滞后通知。

`runtime.container.created`、`runtime.container.started`、`runtime.container.stopped`、`runtime.container.deleted` 或 `Lagged` 到达时，`update` 应调度去抖的状态重同步以收敛突发事件。实现不得尝试从 `Event.detail`、序号或事件名推断容器 id；细粒度事件携带非秘密 id 留待 `DEFER-RC-01` 后续计划评估。
