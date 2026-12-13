# Quantum Harness

**[开发看板](NEXT.md)** · [领取任务与验收](docs/progress/README.md) · [架构追溯表](docs/progress/trace.md) · [v0.5 七项联审](docs/design/v0.5-review.md) · [工程依赖与规则索引](docs/design/engineering-boundaries.md)

面向**超导量子器件与微波测控实验室**的本地优先 AI 桌面工作台，采用 Rust 和 Electron。当前正在开发 P0 科学核心，桌面应用尚未交付。

首个建议场景是复盘两批读出扫频数据。实验人员可以从一条异常结论回查器件、链路、原始采集和分析版本，判断哪些变化值得复测。

## 开始开发

运行 `node scripts/progress.mjs` 查看当前可领取、待复核和阻塞的任务。从 [QH-101](docs/progress/P0.1.md#qh-101) 的 Rust 测试入口开始，先验证 42 点原始样本和 966 点合成样本不会把答案交给分析器。任务卡列出前置依赖、交付物、样例、通过条件和应保留的证据。

按[五个里程碑](NEXT.md)依次开发。运行 `node scripts/progress.mjs check` 校验管理记录，运行 `node scripts/progress.mjs gate P0.1` 查看第一阶段是否通过验收。

### 复跑 QH-101

使用支持 Rust 2024 的稳定工具链和本机链接器。在干净检出的仓库根目录运行以下命令。首次运行需下载 `Cargo.lock` 锁定的测试依赖，已有缓存可用 `cargo test --locked --offline`。

```sh
rustc -V
cargo -V
cargo test --locked
cargo tree --locked --edges normal
```

本机若使用项目内的独立工具链，先在仓库根目录执行以下两行。已安装系统工具链的开发者可以跳过。工具链和编译产物均不随 Git 分发。

```sh
export RUSTUP_HOME="$PWD/.tools/rust/rustup" CARGO_HOME="$PWD/.tools/rust/cargo"
export PATH="$CARGO_HOME/bin:$PATH"
```

[测试适配器](tests/support/mod.rs)直接读取设计样例。[42 点样例](docs/design/examples/mixed-evidence.json)保留整数 I/Q，四个变体从同一份原始输入独立派生。[966 点样例](docs/design/examples/readout-comparison.json)在测试端生成复响应，支持三种频率参照条件。

[集成测试](tests/sweep_inputs.rs)核对采样维度、变体和答案隔离。[领域类型](src/domain.rs)与[科学输入](src/science.rs)只接收观测与请求，常规依赖树只有 `quantum-engine`。本任务不计算谷底或出具物理结论。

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
