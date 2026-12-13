# Midway 工程协作指南

## 认领任务

1. 从[计划状态](docs/development/plan/plan-status.md)找到任务卡，核对前置卡、目标分支、允许修改的文件和验收条件。只用 Libra 管理本仓库。先运行 `libra --no-pager status --ignored --short --branch`，记录基线。保留无关改动，目标文件已有未知改动时先与所有者协调。
2. 多人并行时，协调者为每个执行者分配互不重叠的文件。共享接口、计划台账和发布操作由指定负责人串行处理。执行者只交付约定文件，未经授权不暂存、提交或推送。
3. 对照[使用说明](README.md)和[Compose 兼容分级](COMPOSE_COMPATIBILITY.md)确认用户可见行为。MW-01 只管理本机控制面，测试不得操作宿主容器或虚拟机。

## 实现与交接

按[架构](docs/development/architecture.md)保持 CLI、daemon、IPC、core 的依赖方向。涉及帧或事件时核对 [IPC 协议](docs/development/ipc-protocol.md)，涉及失败响应时核对[错误码目录](docs/error-codes.md)。从[测试索引](tests/INDEX.md)选择相关用例，给并行运行分配独立的临时根和套接字。

交接时列出改动路径、各验收项对应的命令、退出码、运行平台和未验证项。交叉编译与原生运行分开记录。按 [CI 与发布流程](docs/development/ci-and-release.md)标明尚待远端验证的部分，交由[发布协调者](CLAUDE.md)复核最终文件。

## 验收与提交规则

[计划模板](docs/development/plan/plan-template.md) 是规则依据。规则变更时，同批同步两个入口文件和采用该版本的计划。若超出当前写入范围，交由协调者处理。

- **ER-04** 每张待推送的卡都要通过 nightly 格式检查和 Clippy，警告按错误处理。另按改动范围和任务类型逐项执行适用的验收命令。
- **ER-13 / ER-14** 从仓库根目录加载本地 `.env.test`，确认测试路径隔离且 `MIDWAY_DISABLE_HOST_RUNTIME=1`。不得提交环境文件或在报告中打印密钥。默认运行卡内专项测试。命中全量触发条件、任务明确要求或计划收口时，执行下表的全量命令，记录重试和最终失败。`cargo test --all` 仅供诊断。真实运行时测试另走 feature 和环境变量双重门控，不把 `.env.live-test` 混入全量测试。
- **GC-12** 仅获授权的提交者可以暂存。下表最后一行是规则简写，实际逐个执行 `libra --no-pager add <文件路径>`，禁止目录级暂存和 `commit -a`。
- **ER-07** 提交时同时使用 `-s` 添加 DCO 声明和 `-S` 强制 PGP 签名。提交后执行 `LOCAL_SHA="$(libra --no-pager rev-parse HEAD)"`，确认取得完整提交 ID。对同一 ID 依次运行下表两条日志命令，分别用紧随其后的扩展正则逐行匹配。签名头末尾有一个空格，DCO 行首有四个空格。任一命令失败或缺少匹配都要停止推送。签名头只能证明存在签名字段。

| rule | command |
|---|---|
| `ER-04` | `cargo +nightly fmt --all --check` |
| `ER-04` | `cargo clippy --all-targets --all-features -- -D warnings` |
| `ER-07` | `libra --no-pager log -1 --no-walk --pretty=raw "$LOCAL_SHA"` |
| `ER-07` | `^gpgsig(-sha256)? ` |
| `ER-07` | `libra --no-pager log -1 --no-walk --only-trailers --trailer Signed-off-by "$LOCAL_SHA"` |
| `ER-07` | `^    Signed-off-by: .+ <[^<>]+>$` |
| `ER-13` | `source .env.test` |
| `ER-14` | `source .env.test && cargo nextest run --all --no-fail-fast --retries 2` |
| `GC-12` | `libra add 逐文件精确路径` |
