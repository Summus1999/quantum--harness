# Quantum Harness

**[开发看板](NEXT.md)** · [领取任务与验收](docs/progress/README.md) · [架构追溯表](docs/progress/trace.md) · [v0.5 七项联审](docs/design/v0.5-review.md) · [工程依赖与规则索引](docs/design/engineering-boundaries.md)

面向**超导量子器件与微波测控实验室**的本地优先 AI 桌面工作台，采用 Rust 和 Electron。当前正在开发 P0 科学核心，桌面应用尚未交付。

首个建议场景是复盘两批读出扫频数据。实验人员可以从一条异常结论回查器件、链路、原始采集和分析版本，判断哪些变化值得复测。

## 开始开发

运行 `node scripts/progress.mjs` 查看当前可领取、待复核和阻塞的任务。从 [QH-101](docs/progress/P0.1.md#qh-101) 的 Rust 测试入口开始，先验证 42 点原始样本和 966 点合成样本不会把答案交给分析器。任务卡列出前置依赖、交付物、样例、通过条件和应保留的证据。

按[五个里程碑](NEXT.md)依次开发。运行 `node scripts/progress.mjs check` 校验管理记录，运行 `node scripts/progress.mjs gate P0.1` 查看第一阶段是否通过验收。

### 复跑 QH-101 至 QH-103

使用支持 Rust 2024 的稳定工具链和本机链接器。在干净检出的仓库根目录运行以下命令。首次运行需下载 `Cargo.lock` 锁定的依赖，已有缓存可用 `cargo test --locked --offline`。

```sh
rustc -V
cargo -V
cargo test --locked
cargo test --locked --test analysis_spec -- --show-output
cargo test --locked --test capture_references -- --show-output --test-threads=1
cargo tree --locked --edges normal
```

本机若使用项目内的独立工具链，先在仓库根目录执行以下两行。已安装系统工具链的开发者可以跳过。工具链和编译产物均不随 Git 分发。

```sh
export RUSTUP_HOME="$PWD/.tools/rust/rustup" CARGO_HOME="$PWD/.tools/rust/cargo"
export PATH="$CARGO_HOME/bin:$PATH"
```

[测试适配器](tests/support/mod.rs)直接读取设计样例。[42 点样例](docs/design/examples/mixed-evidence.json)保留整数 I/Q，四个变体从同一份原始输入独立派生。[966 点样例](docs/design/examples/readout-comparison.json)在测试端生成复响应，支持三种频率参照条件。

[QH-101 测试](tests/sweep_inputs.rs)核对采样维度、变体和答案隔离。[QH-102 测试](tests/analysis_spec.rs)输出规范化清单的十六进制字节、正反向 SHA-256 及拒绝原因。[QH-103 测试](tests/capture_references.rs)输出各批通道的器件、端口、修订和可用参照。引擎用 `sha2` 计算摘要，用 `time` 解析带时区的采集记录，JSON 只在测试端使用。

### 冻结扫频请求

[SPEC-01](docs/design/04-scientific-data-model.md) 的完整[规格](src/domain/spec.rs)由 `SweepInput.spec` 持有，替代原先分开的索引窗与请求量。用 `validate_spec` 检查请求，用 [`AnalysisManifest::freeze`](src/science/manifest.rs) 复核并接管两批输入。调用方独立给出每批允许的通道和已核实的实现、环境标识。清单只提供共享引用。

- [方法登记](src/science/method.rs)限于 `grid-min-v1` 和样例中的四个规则版本。唯一参数集为 `{}`。测试用登记模块的源码摘要标识本次实现，尚未执行谷底算法。
- `window_for` 按采集与通道返回声明的半开窗。索引按有效覆盖窗检查上界。缺失 LO 时保留 RF 窗和原请求位置，实际选点、特征提取与结论留给后续任务。
- [规范化编码](src/science/canonical.rs)按版本固定字段顺序。规格为 v1，原有整批 IF 清单沿用 v2。两批范围不同、时间缺失、仿真、历史映射、通道本振组差异或 RF 轴使用 v3。长度为大端 u64，文本为 UTF-8，整数为大端 i64，缺失有独立标签。规格摘要覆盖全部有序请求、窗口、方法和规则。清单另含完整规格字节、两批来源与修订、工况、解码、环境及逐路内联数据摘要。通道内容按原轴、掩码和原始 I/Q 依次编码。任务、用途、代次与尝试身份不进入科学摘要。

### 核对采集时刻的证据

先用 `SweepInput::order_imports` 按规格中的采集标识重排完整批次，冻结后调用 [`AnalysisManifest::references`](src/science/references.rs)。为避免把一次装片或时钟沿用到另一批，实验室、芯片、装片、降温周期、命名空间和时钟移入 `Capture.scope`。调用层按每批范围、通道及修订交付历史记录。[绑定解析](src/science/binding.rs)只使用与采集半开区间相交的记录，要求唯一、全程覆盖。冲突或缺项保留原观测。

原 `Channel.if_hz` 改为 `Channel.axis`，用 `raw_hz()` 读取原始刻度。[十进制入口](src/science/frequency.rs)保留原文并拒绝有损取整。已确认 RF 轴直接使用，只有单级上边带的非负 IF 才能加上可信的本振读回。只有缺少数值且两路有同一稳定参照、选窗不依赖该数值时，才允许抵消本振。

966 点样例按[专题 00 的仿真约定](docs/design/00-superconducting-lab.md)使用所列谐振器标识和读出线，整批有效，不虚构仪器时刻。当前接口核对计算前的身份和频率依据，尚不提取谷底、判定质量或形成科学结论。

## 设计资料

- **[更新、复现与对照](docs/diagrams/analysis-purpose.svg)** · 复现旧条件时，如何保留当前报告的发布与审阅状态？[三种用途样例](docs/design/examples/analysis-purpose.json)
- **[逐项科学判断](docs/design/modules/M08.7.md)** · 分别展示可计算的值、工况差异及物理解释边界。[反向频差、偏置与并列谷底样例](docs/design/examples/mixed-evidence.json)
- **[工具执行、审批与沙箱](docs/design/05-tools-approvals-and-sandbox.md)** · 从 R2 复算到另存报告，核对数据范围、启动许可和异常恢复。[M06 沙箱详细设计](docs/design/modules/M06-sandbox.md) · [结构图](docs/design/modules/figures/M06-sandbox.svg) · [决策样例](docs/design/examples/sandbox.json)
- **[双任务更正与恢复](docs/diagrams/revision-impact.svg)** · 甲补录并复算，乙的通知丢失。对照[持久事件](docs/design/examples/correction-events.json)和[桌面通信](docs/design/examples/communication.json)，核实两边各自看到的状态。
- **[架构图解](docs/architecture-diagrams.md)** · 系统全景、进程与工具、科学证据、跨轴选点、沙箱和共享更正。
- **[16 篇模块详细设计](docs/design/modules/README.md)** · 每篇有独立结构图、流程或时序图、模块接口、运行约束和验收场景。
- [超导量子实验室产品设计](docs/design/00-superconducting-lab.md) · 读出扫频复盘、I/Q 分类器对照、校准提案和[合成样例](docs/design/examples/readout-comparison.json)。
- [桌面技术方案 v0.5](docs/architecture.md) · 产品定位、进程分工、执行循环、可观测性和[分阶段实施范围](docs/design/08-deployment-and-release.md)。
- [系统模块划分与职责设计](docs/system-modules.md) · 10 个一级模块、7 个量子实验子模块，以及补交本振记录时的协作流程。
- [详细设计路线](docs/design/README.md) · 从[状态与事件](docs/design/01-lifecycle-and-events.md)、[存储](docs/design/03-storage-and-recovery.md)及[科学数据](docs/design/04-scientific-data-model.md)到[运行时](docs/design/06-agent-runtime.md)和[版本发布](docs/design/08-deployment-and-release.md)。
- [四个 Harness 项目的源码对照](docs/harness-comparison.md) · Agent Orchestrator、Codex、Claude Code 和 DeepSeek Harness 的关键实现与取舍。
