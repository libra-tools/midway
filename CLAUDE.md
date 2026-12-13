# Midway 的 Claude Code 协调指南

## 汇总交付

从[计划状态](docs/development/plan/plan-status.md)核对当前卡、依赖和发布分组。只用 Libra 管理本仓库。执行 `libra --no-pager status --ignored --short --branch` 并记录 HEAD，核对分支与上游。按[协作指南](AGENTS.md)划分文件归属，指定一人串行维护台账和执行获授权的提交、推送与发布操作。

逐份核对执行报告与实际文件。用[架构](docs/development/architecture.md)检查依赖，用 [IPC 协议](docs/development/ipc-protocol.md)和[错误码目录](docs/error-codes.md)检查对外契约。对照 [README](README.md) 和 [Compose 兼容分级](COMPOSE_COMPATIBILITY.md)确认说明没有超出已实现能力。按[测试索引](tests/INDEX.md)复核覆盖范围，在合并后的最终内容上重跑适用检查。

## 串行提交与发布

1. 确认授权范围和任务卡的发布边界。`no-release` 卡不升版本、不打标签、不创建 Release。保留其他人的工作。若暂存区混入无关路径，停止提交并联系所有者。
2. 逐文件暂存并复查 `libra --no-pager diff --cached`。签名提交后完成下方 ER-07 两项检查。若 HEAD 发生变化，重新确认内容及检查所对应的提交。
3. 按计划指定的直推或 PR 路径交付。显式指定 `GH_REPO=libra-tools/midway`，分别读取并记录本地 `LOCAL_SHA` 和远端 `REMOTE_SHA`，核对远端提交内容和签名证据。按 [CI 与发布流程](docs/development/ci-and-release.md)核对目标提交的工作流结果。远端检查未完成时保持待验证状态，仅在获授权时更新台账。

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
