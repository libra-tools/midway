# Midway CI 与 Release 流水线

Midway 将持续集成（CI）、隔离的测试执行和发布前验证组织为同一条质量保障链路：代码变更先进入 CI，测试通过 `cargo-nextest` 以统一配置执行，发布前再复用这些检查确认待发布版本的质量基线。

## CI 架构与触发条件

当前 `.github/workflows/ci.yml` 定义了 `CI` 工作流，仅在以下事件触发：

- 向 `main` 分支推送代码（`push`）；
- 以 `main` 为目标分支创建或更新 Pull Request（`pull_request`）。

工作流目前包含 `fmt-clippy` 作业，运行环境为 `ubuntu-latest`。作业权限显式限制为 `contents: read`，只允许读取仓库内容，遵循最小权限原则。该作业是格式化、静态检查、测试及发布质量门禁的接入点，步骤如下：

1. `checkout`：通过 `actions/checkout@v6` 获取代码。
2. `toolchain`：安装带 `clippy` 组件的 stable 工具链和带 `rustfmt` 组件的 nightly 工具链，并将 stable 设为默认工具链。
3. `fmt`：运行 `cargo +nightly fmt --all --check`，检查整个工作区的 Rust 代码格式，不自动修改文件。
4. `clippy`：运行 `cargo clippy --all-targets --all-features -- -D warnings`，检查所有目标和功能组合，并将全部警告视为错误。

`libra-tools/midway` 使用 SHA-256 对象格式，因此 CI 与 Release 工作流必须使用 `actions/checkout@v6`（`>= v6.0.3`，PR #2439）；旧版 `v4` 会初始化 SHA-1 的 `.git/`，导致无法拉取远端 64 个十六进制字符的引用。

这些步骤均不使用条件跳过或忽略失败；任一步骤失败都会使 `fmt-clippy` 作业失败，从而阻止不符合质量要求的变更通过 CI。

## 三端测试矩阵

工作流中的 `test` 作业通过矩阵在三个 GitHub Actions 运行环境执行：

- `ubuntu-latest`：Linux 环境；
- `macos-latest`：macOS 环境；
- `windows-latest`：Windows 环境。

矩阵设置 `fail-fast: false`，因此某个平台失败后，其余平台仍会继续运行，便于一次性收集完整的三端结果，而不会因首个失败提前取消其他平台。`test` 作业通过 `actions/checkout@v6` 获取代码，并使用 `dtolnay/rust-toolchain@stable` 配置 stable Rust 工具链。

作业的 `defaults.run.shell` 统一设置为 `bash`，使后续所有 `run` 步骤在 Linux、macOS 和 Windows 上使用一致的 Bash 环境，降低跨平台脚本行为差异。

`test` 作业同样显式设置 `permissions.contents: read`，仅授予仓库内容读取权限，不授予写入或其他额外权限。

## Nextest 安装与严格版本校验

`test` 作业通过 `install_nextest` 步骤使用 `taiki-e/install-action@v2`，并明确指定安装 `cargo-nextest@0.9.143`，确保三个平台使用相同的固定版本。

随后的 `verify_nextest` 步骤启用 `set -euo pipefail`，运行 `cargo nextest --version` 并严格解析其 `release:` 字段：输出必须且只能包含一个发布版本号，且该版本号必须精确等于 `0.9.143`。命令失败、版本输出格式不符合预期或版本不匹配都会使步骤失败，从而防止未经固定版本校验的测试继续执行。

## 测试执行门禁与本地复演

`test` 作业的最后一个步骤是 `run_tests`。该步骤先执行 `cp .env.test.example .env.test`，从模板复制隔离的测试环境配置，再加载 `.env.test` 并运行整个工作区的测试：

```bash
cp .env.test.example .env.test
source .env.test && cargo nextest run --workspace --profile ci --no-tests fail --no-fail-fast --retries 2
```

`--profile ci` 使用仓库统一的单线程测试组和重试配置，`--no-tests fail` 将未发现测试视为失败，`--no-fail-fast` 确保继续执行其余测试以收集完整结果，`--retries 2` 将失败测试最多重试两次。经过重试后仍存在失败，或没有可执行测试时，该步骤失败并阻断 CI 质量门禁。

开发者可在仓库根目录执行上述相同命令复演 CI 的测试行为；复制操作会以模板刷新本地 `.env.test`，执行前应确认其中无需保留的本地修改。

## 三端 60 秒空闲 CPU 与 RSS 预算门禁

`idle-budget` 作业在 `fmt-clippy` 与 `test` 之外，于三个 GitHub Actions 运行环境检查当前树 release 二进制的空闲资源预算：

- `ubuntu-latest`：Linux；
- `macos-latest`：macOS；
- `windows-latest`：Windows。

矩阵设置 `fail-fast: false`，因此某个平台失败后，其余平台仍会跑完。作业权限为 `permissions.contents: read`，`defaults.run.shell` 为 `bash`，`timeout-minutes` 为 15。作业本身和每一步都不使用 `if:` 条件，也不使用 `continue-on-error`。

步骤顺序为 `checkout`（`actions/checkout@v6`）、`toolchain`（`dtolnay/rust-toolchain@stable`）、`install_nextest`（`taiki-e/install-action@v2` 安装 `cargo-nextest@0.9.143`）、`verify_nextest`（与 `test` 作业相同的严格版本校验）、`build_release` 与 `run_idle_budget`。

`build_release` 在当前检出的源码树上构建 release 二进制：

```bash
cargo build --release --locked -p midway --bin midway
```

`run_idle_budget` 先复制 `.env.test.example` 为 `.env.test` 并加载它，再按 `RUNNER_OS` 把 `MIDWAY_RELEASE_BIN` 指向上一步生成的当前树 release 二进制：Windows 为 `target/release/midway.exe`，Linux 与 macOS 为 `target/release/midway`。随后使用 `cargo nextest run --no-tests fail --status-level pass --success-output immediate --profile ci -p midway --test idle_budget`，只运行该平台的 CPU 与 RSS 测试：

- Linux：`linux_cpu`、`linux_rss`；
- macOS：`macos_cpu`、`macos_rss`；
- Windows：`windows_cpu`、`windows_rss`。

未设置 `MIDWAY_RELEASE_BIN` 时，集成测试会在工作区根目录自行执行同一条 `cargo build --release --locked -p midway --bin midway`（优先采用 `CARGO_TARGET_DIR`，相对路径相对于工作区根解析），并要求 `midway version` 的输出与当前树的 `midway <CARGO_PKG_VERSION>` 一致。冷编译不计入 daemon 运行期限。

采样从 `midway daemon serve --json` 打印 `ready == true` 的 JSON 就绪行之后才开始。就绪之后的墙钟窗口不少于 60 秒，样本数不少于 30（约每 1.85 秒采样一次，目标采集至少 34 次）。从 release 二进制就绪到采样结束并优雅退出，内部总期限为 120 秒，不少于 90 秒。CPU 占用必须小于 0.5%：

```text
CPU% = 100 × CPU_s / wall_s
```

峰值 RSS 必须小于 32 MiB（`32 * 1024 * 1024` 字节）。各平台读取方式为：

- macOS：`proc_pidinfo`（`PROC_PIDTASKINFO`）读取 `pti_total_user + pti_total_system` 与 `pti_resident_size`，并用 `mach_timebase_info` 把 Mach 时钟刻度换算为纳秒；
- Linux：解析 `/proc/<pid>/stat` 在最后一个 `)` 之后的 `utime + stime`（除以 `sysconf(_SC_CLK_TCK)`），并从 `/proc/<pid>/status` 读取 `VmRSS` 与 `VmHWM`（KiB × 1024）；
- Windows：`OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION)` 后用 `GetProcessTimes` 汇总内核与用户时间（100 纳秒单位），并用 `K32GetProcessMemoryInfo` 读取 `WorkingSetSize` 与 `PeakWorkingSetSize`。

采样结束后向 daemon 发送平台优雅停止信号（Unix 为 `SIGINT`，Windows 为带 `CREATE_NEW_PROCESS_GROUP` 的 `CTRL_BREAK_EVENT`，并先做与 `cli_events` 相同的 ConPTY `prepare_console`），要求退出码为 0。

## 三端守护进程启动耗时与汇总

`idle-budget` 的每个矩阵作业在空闲预算检查通过后执行 `run_startup_latency`。它通过 `MIDWAY_RELEASE_BIN` 指定本次构建的 release 二进制，核对版本后运行对应的 `linux_ready`、`macos_ready` 或 `windows_ready`。普通 `test` 作业未设置该变量时使用 Cargo 提供的测试二进制。

测试在隔离目录中启动 `midway daemon serve --json`。单调时钟 `Instant` 从调用 `spawn()` 前一刻开始计时，读到标准输出刷新的第一行完整 JSON 时停止。首行必须满足 `ok == true`、`data.ready == true`，且 `data.pid` 与仍在运行的子进程一致。就绪上限为 20 秒。构建、版本检查、JSON 解析和优雅退出均不计入耗时。退出码必须为 0，标准错误必须为空。

`MIDWAY_STARTUP_LATENCY_OUT` 指向工作区下的 `target/startup-latency-<platform>.json`。每个文件包含一个 JSON 对象，字段如下。

| 字段 | 类型 | 含义 |
| --- | --- | --- |
| `platform` | 字符串 | `linux`、`macos` 或 `windows` |
| `ready_ms` | 浮点数 | 有限且大于零的毫秒数 |
| `ready_us` | 无符号整数 | 截去不足一微秒部分后的正微秒数 |
| `version` | 字符串 | 当前包的 `CARGO_PKG_VERSION` |

Nextest 在 `crates/midway-cli` 中运行集成测试，上传动作从工作区根目录查找文件。因此二进制、输出文件和汇总目录均以 `${{ github.workspace }}` 为起点传入绝对路径。未设置输出变量时不写产物。`upload_startup_latency` 将 `target/startup-latency-*.json` 上传为 `startup-latency-${{ matrix.os }}`，找不到文件时作业失败。

`idle-summary` 通过 `needs: [idle-budget]` 等待三端矩阵全部成功，在 `ubuntu-latest` 上运行，仅授予 `permissions.contents: read`，并设置 `timeout-minutes: 10`。它下载 `startup-latency-*` 产物并合并到 `target/startup-latency`，通过 `MIDWAY_STARTUP_LATENCY_DIR` 将目录传给 `startup_latency::summary`。汇总要求三个平台各有一条当前版本的有效记录，按 Linux、macOS、Windows 顺序打印毫秒数和微秒数。空目录、缺失、重复、未知平台、版本不符、无效 JSON 或非法耗时都会导致失败。

## 固定 cargo-nextest 版本

测试运行器固定为 **`cargo-nextest 0.9.143`**（ER-14）。开发环境与 CI 应使用这一版本，避免运行器升级导致测试分组、重试行为或输出格式发生非预期变化。固定版本也是发布前验证可复现的基础。

## Nextest 配置

仓库通过 `.config/nextest.toml` 统一 CI 测试策略：

- `mw-ci` 测试组设置 `max-threads = 1`，组内测试单线程执行，避免共享资源造成并发干扰；
- `ci` profile 设置 `retries = 2`，失败测试最多重试两次，用于降低瞬时环境波动的影响；
- `profile.ci.overrides` 使用 `filter = 'all()'`，将全部测试纳入 `mw-ci` 测试组。

执行 CI 测试时应选择 `ci` profile，例如：

```bash
cargo nextest run --profile ci
```

## 测试环境隔离

测试环境配置从 `.env.test.example` 复制为 `.env.test`（GC-13）：

```bash
cp .env.test.example .env.test
```

`.env.test.example` 是可纳入版本控制的模板，`.env.test` 则承载当前测试环境所需的实际配置。运行测试前加载该文件：

```bash
source .env.test
```

这样可以将测试配置与开发、生产环境分离，并为 CI 和发布前测试提供一致、隔离的环境入口。不要在 `.env.test` 中写入生产凭据，也不要将本地实际配置提交到仓库。

## Release 标签触发与作业上下文

`.github/workflows/release.yml` 定义 `Release` 工作流，仅在推送匹配 `v*` 的标签时通过 `push.tags` 触发。`release` 作业显式设置 `permissions.contents: write`，为后续发布步骤授予仓库内容写入权限，并设置 `fail-fast: false`，使矩阵中的作业不会因其他作业失败而提前取消。作业的 `defaults.run.shell` 统一设置为 `bash`，确保后续所有 `run` 步骤使用 Bash 执行。

`release` 作业通过 `strategy.matrix.include` 配置三端发布目标及对应的产物扩展名：

- `ubuntu-latest`：目标为 `x86_64-unknown-linux-gnu`，扩展名为 `tar.gz`；
- `macos-latest`：目标为 `aarch64-apple-darwin`，扩展名为 `tar.gz`；
- `windows-latest`：目标为 `x86_64-pc-windows-msvc`，扩展名为 `zip`。

每个矩阵项的 `target` 值通过作业级 `env.TARGET`（`${{ matrix.target }}`）暴露为 `TARGET` 环境变量，供后续发布步骤选择对应目标；`ext` 值用于区分各平台产物的扩展名。

## Release 工具链、Nextest 校验与构建

`toolchain` 步骤使用 `dtolnay/rust-toolchain@stable` 安装 stable Rust 工具链，并通过 `targets: ${{ matrix.target }}` 为当前矩阵项安装对应的编译目标。

`install_nextest` 步骤使用 `taiki-e/install-action@v2` 安装固定版本 **`cargo-nextest@0.9.143`**。随后的 `verify_nextest` 步骤启用 `set -euo pipefail`，严格检查 `cargo nextest --version` 的 `release:` 字段：输出必须且只能包含一个发布版本号，且必须精确等于 `0.9.143`，否则版本门禁失败。

`parity` 步骤从 `.env.test.example` 复制隔离测试环境并运行 `cargo nextest run --no-tests fail -p midway --test version_surface_sync`，将版本表面一致性测试作为发布构建前的 parity 门禁。

`build` 步骤执行 `cargo build --locked --release -p midway --target "$TARGET"`，使用锁定的依赖解析结果，为矩阵提供的 `TARGET` 构建 `midway` 的 release 版本。

## Release 精确路径打包与摘要

作业级 `ARCHIVE` 环境变量按 `midway-${{ github.ref_name }}-${{ matrix.target }}.${{ matrix.ext }}` 生成归档文件名。`package` 步骤启用 `set -euo pipefail` 并设置 `COPYFILE_DISABLE=1`，避免 macOS 归档包含额外的 AppleDouble 元数据文件，然后根据 `TARGET` 从精确的构建输出路径打包：

- Linux 从 `target/x86_64-unknown-linux-gnu/release` 将 `midway` 打入 `tar.gz`；
- macOS 从 `target/aarch64-apple-darwin/release` 将 `midway` 打入 `tar.gz`；
- Windows 进入 `target/x86_64-pc-windows-msvc/release`，确认 `midway.exe` 存在后使用 `7z` 生成 `zip`。

未识别的 `TARGET` 会立即失败。打包完成后，`checksum` 步骤先通过可移植 Python 解析器 `PY=python3; python3 -c '' >/dev/null 2>&1 || PY=python` 选择解释器：优先使用 `python3`，仅在其不可执行时回退到 `python`，避免依赖 Windows Store 的 `python3` 别名。随后使用 `hashlib.file_digest` 为每个归档计算 SHA-256，并将摘要写入 `$ARCHIVE.sha256`；文件内容严格为 ASCII 编码、以 LF 结尾的 `<64-hex>  <ARCHIVE>\n`，即 64 个小写十六进制字符、两个空格、归档名和一个换行，不再依赖 Windows Git Bash 中缺失的 `shasum`。

## Release 等待与资产上传

作业级 `GH_TOKEN` 环境变量使用 `${{ github.token }}`，为 GitHub CLI 的发布查询和资产上传提供身份验证。`wait_release` 步骤最多执行 60 次 `gh release view` 检查，每次失败后等待 5 秒；发现与 `GITHUB_REF_NAME` 对应的 Release 后立即成功，超时仍未发现则失败。随后的 `upload` 步骤使用 `gh release upload` 将 `$ARCHIVE` 和 `$ARCHIVE.sha256` 上传到 `GITHUB_REPOSITORY` 中对应的 Release。

`release` 作业严格按以下十步顺序执行：

1. `checkout`：获取仓库代码；
2. `toolchain`：安装 stable Rust 工具链和矩阵目标；
3. `install_nextest`：安装固定版本的 `cargo-nextest`；
4. `verify_nextest`：校验 Nextest 发布版本；
5. `parity`：运行版本表面一致性门禁；
6. `build`：构建锁定依赖的 release 目标；
7. `package`：从精确路径打包平台产物；
8. `checksum`：生成归档的 SHA-256 摘要；
9. `wait_release`：等待目标 Release 可供查询；
10. `upload`：上传归档及其摘要文件。

## Verify-release 只读验证作业

`verify-release` 作业通过 `needs: release` 依赖 `release` 作业，仅在发布作业完成后运行。该作业显式设置 `permissions.contents: read`，将仓库内容权限限制为只读。作业级 `GH_TOKEN` 环境变量使用 `${{ github.token }}`，为后续只读验证提供 GitHub 身份验证，同时不授予内容写入权限。

作业通过 `strategy.matrix.include` 配置与发布作业对应的三端验证矩阵：`ubuntu-latest` 使用 `x86_64-unknown-linux-gnu` 和 `tar.gz`，`macos-latest` 使用 `aarch64-apple-darwin` 和 `tar.gz`，`windows-latest` 使用 `x86_64-pc-windows-msvc` 和 `zip`。矩阵设置 `fail-fast: false`，避免某个平台失败后提前取消其他平台的验证；`defaults.run.shell` 统一设置为 `bash`，确保所有 `run` 步骤使用 Bash 执行。

每个矩阵项通过作业级 `env.TARGET` 暴露当前目标，并通过 `env.ARCHIVE` 生成 `midway-${{ github.ref_name }}-${{ matrix.target }}.${{ matrix.ext }}` 归档文件名。`download` 步骤运行 `gh release download`，从 `GITHUB_REPOSITORY` 中与 `GITHUB_REF_NAME` 对应的 Release 精确下载 `$ARCHIVE` 和 `$ARCHIVE.sha256` 两个资产。

`integrity` 步骤使用与 `checksum` 相同的可移植 Python 解析器 `PY=python3; python3 -c '' >/dev/null 2>&1 || PY=python`，优先选择 `python3`，不可执行时回退到 `python`，避免依赖 Windows Store 的 `python3` 别名或 Windows Git Bash 中缺失的 `shasum`。归档名必须完整匹配正则 `[A-Za-z0-9][A-Za-z0-9._-]*`，且不得包含 `..`，从而拒绝不符合命名约束的路径。随后使用 `hashlib.file_digest` 对下载的归档计算 SHA-256，并将结果与摘要文件的原始字节进行精确比较；摘要文件必须严格等于 ASCII 编码、以 LF 结尾的 `<64-hex>  <ARCHIVE>\n`，即 64 个小写十六进制字符、两个空格、归档名和单个换行，任何格式或内容偏差都会使验证失败。

`inspect_archive` 步骤启用 `set -euo pipefail`，并根据 `TARGET` 核查归档成员。Windows 使用 PowerShell 和 .NET 以只读方式打开 ZIP，要求归档仅包含一个名为 `midway.exe` 的非目录成员，并检查其外部属性只允许未标记类型或普通文件类型，最后无论检查是否成功都释放归档句柄。Linux 和 macOS 先确认 `tar -tvzf` 的详细列表以普通文件标记开头且不包含多行，再确认成员名严格为 `midway`；随后通过 Python `tarfile` 再次要求归档只有一个成员，且该成员名为 `midway`、类型为普通文件。

`extract` 步骤创建独立的 `verified` 目录。Windows 使用 `7z e` 将归档提取到该目录，Linux 和 macOS 使用 `tar -xzf` 提取，并通过 `test -x verified/midway` 确认提取出的可执行文件具有执行权限。

`verify_arch` 步骤检查提取产物的原生架构：Linux 使用 `file` 和正则确认产物为 x86-64 的 64 位 ELF，macOS 使用 `lipo -archs` 确认架构严格为 `arm64`，Windows 使用 `file` 和正则确认产物为 x86-64 的 PE32+ 文件。

`verify_version` 步骤根据目标平台选择 `verified/midway` 或 `verified/midway.exe`，执行 `--version` 并要求输出严格等于 `midway ${GITHUB_REF_NAME#v}`，即 `midway` 加去除标签前缀 `v` 后的版本号。`verify_help` 步骤对同一可执行文件运行 `--help`，确认程序能够启动并成功输出帮助信息。

`verify-release` 作业严格按以下七步顺序执行：

1. `download`：下载当前平台的归档及其 SHA-256 摘要；
2. `integrity`：严格校验归档名和摘要内容；
3. `inspect_archive`：核查归档成员、路径和文件类型；
4. `extract`：将唯一产物提取到 `verified` 目录；
5. `verify_arch`：确认产物的原生可执行文件架构；
6. `verify_version`：确认版本输出与 Release 标签一致；
7. `verify_help`：确认帮助命令成功执行。

本地 macOS 环境可先重新构建 `aarch64-apple-darwin` release 二进制，再通过 `native` 检查复演归档打包、成员核查、提取、架构、版本和帮助验证：

```bash
cargo build --locked --release -p midway --target aarch64-apple-darwin
GITHUB_REF_NAME="v$(cargo metadata --no-deps --format-version 1 | jq -er '.packages[] | select(.name=="midway") | .version')" python3 /tmp/midway-mw01-checkdir/rel_guard.py native
```

`native` 检查使用临时目录执行打包及后续验证，并确认包含额外成员的归档会被 `inspect_archive` 拒绝，不会修改发布资产。

## Release 质量基线

Release 应以同一套 CI 触发链路、固定版本的 `cargo-nextest`、`ci` profile 和隔离测试环境为验证基线。发布前应确认目标变更已在 `main` 的 CI 中通过，并在等价的 `.env.test` 环境下完成测试验证，从而使日常集成与发布检查保持一致。

`v0.1.0`（`FB-04` / `REL-01` 发布点）已完成本地全门禁基线核验：提交 `Cargo.lock` 后确认根包版本为 `0.1.0`、`version_surface_sync`（4/4）与全工作区 `cargo nextest`（20/20）通过、`cargo build --locked --release -p midway` 与临时根目录 `cargo install --locked --path crates/midway-cli` 离线版本输出一致，并随后推送 `main`、核验 C⑧ 树一致与创建 `v0.1.0` Tag/Release。随后 `v0.1.0` 远端 CI/Release 在 `actions/checkout@v4` 检出 SHA-256 仓库时失败；按不可变发布约束保留 `v0.1.0` tag/Release，并以前滚修复版本 `v0.1.1`（`FIX-01`）升级至 `actions/checkout@v6` 且将 `paths_isolation::root` 根版本检查泛化为严格 semver。`v0.1.2`（`FIX-02`）继续以前滚方式修复 `windows-latest` 缺少 `shasum` 导致的摘要生成失败，同时不可变地保留 `v0.1.1` tag/Release，不改写既有发布。
