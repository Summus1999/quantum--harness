# Quantum Harness

**[下次开发讨论从这里开始 → NEXT.md](NEXT.md)** · 当前进度、待定问题和下一步。

面向**超导量子器件与微波测控实验室**的本地优先 AI 桌面工作台，采用 Rust 和 Electron，当前处于方案设计阶段。

首个建议场景是复盘两批读出扫频数据。实验人员可以从一条异常结论回查器件、链路、原始采集和分析版本，判断哪些变化值得复测。

- **[工具执行、审批与沙箱](docs/design/05-tools-approvals-and-sandbox.md)** · 从 R2 复算到另存报告，核对数据范围、启动许可和异常恢复。[M06 沙箱详细设计](docs/design/modules/M06-sandbox.md) · [结构图](docs/design/modules/figures/M06-sandbox.svg) · [决策样例](docs/design/examples/sandbox.json)
- **[v0.3 四项架构联审](docs/design/v0.3-review.md)** · 用本振补录、窗口更正和中断恢复核对报告发布、缓存、资源隔离与同步。
- **[架构图解](docs/architecture-diagrams.md)** · 六张总览图和一张射频窗口选点图。
- **[16 篇模块详细设计](docs/design/modules/README.md)** · 每篇有独立结构图、流程或时序图、模块接口、运行约束和验收场景。
- [超导量子实验室产品设计](docs/design/00-superconducting-lab.md) · 读出扫频复盘、I/Q 分类器对照、校准提案和[合成样例](docs/design/examples/readout-comparison.json)。
- [桌面技术方案 v0.3](docs/architecture.md) · 产品定位、进程分工、执行循环、可观测性和分阶段验收。
- [系统模块划分与职责设计](docs/system-modules.md) · 10 个一级模块、7 个量子实验子模块，以及补交本振记录时的协作流程。
- [详细设计路线](docs/design/README.md) · 各模块的设计顺序、依赖和验收方法，从[任务生命周期与事件模型](docs/design/01-lifecycle-and-events.md)开始。
- [四个 Harness 项目的源码对照](docs/harness-comparison.md) · Agent Orchestrator、Codex、Claude Code 和 DeepSeek Harness 的关键实现与取舍。
