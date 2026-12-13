# Quantum Harness 架构图解

[架构总纲](architecture.md) · [模块职责](system-modules.md) · [超导量子实验室场景](design/00-superconducting-lab.md)

设计稿 v0.5 · [16 篇模块详细设计](design/modules/README.md) · [工程依赖图](design/engineering-boundaries.md) · [跨模块联审](design/v0.5-review.md)

## 本轮联审 · 分析用途

选择原始条件独立复现，或更换窗口进行对照，都不改变当前报告。[对照样例](design/examples/analysis-purpose.json)同时覆盖取消后的基线选择。

[![一份输入与三条分析路径](diagrams/analysis-purpose.svg)](diagrams/analysis-purpose.svg)

## 本轮联审 · 共享更正

同一配置更正影响两项调查，只有申请更新的一方得到新代次。下图展示乙没有在途工作的情况。另见[双任务事件中的在途分支](design/examples/correction-events.json)和[通信样例](design/examples/communication.json)。

[![一份本振记录，影响两项调查](diagrams/revision-impact.svg)](diagrams/revision-impact.svg)

## 01　系统全景

Electron 负责交互，Rust 负责任务和实验判断。左侧执行新任务，右侧直接查询已有报告。

[![10 个一级模块与执行、查询两条路径](diagrams/01-system.svg)](diagrams/01-system.svg)

## 02　桌面与通信 · M01–M03

窗口重载时，桌面取回快照和后续事件。正常连接时也定期核对持久提交序号，最后一条通知丢失仍能补读。

[![用户提交补录并在窗口重载后恢复报告的时序](diagrams/02-desktop.svg)](diagrams/02-desktop.svg)

[M01 工作台](design/modules/M01.md) · [M02 主进程](design/modules/M02.md) · [M03 协议](design/modules/M03.md)

## 03　Agent 与工具 · M04–M07

模型提出建议，引擎安排执行。另存中断且效果不明时隔离冲突资源，保留独立的人工核查入口。

[![执行引擎、模型适配、权限判断和工作区协作](diagrams/03-execution.svg)](diagrams/03-execution.svg)

[M04 执行引擎](design/modules/M04.md) · [M05 模型适配](design/modules/M05.md) · [M06 权限](design/modules/M06.md) · [M07 工作区](design/modules/M07.md)

### M06 内部 · 一次调用获得哪些权限

批准复算只覆盖选定数据。另存报告由 M07 单独执行，外部代码要先通过隔离能力核对。详见[专题 05](design/05-tools-approvals-and-sandbox.md)、[执行沙箱接口](design/modules/M06-sandbox.md)和[决策样例](design/examples/sandbox.json)。

[![三条执行路径及结果检查边界](design/modules/figures/M06-sandbox.svg)](design/modules/figures/M06-sandbox.svg)

## 04　量子实验 · M08 的七个子模块

先核实器件和链路，再计算数值、判定证据范围。虚线标出 P2 才加入的校准依赖与实验记忆。

[![从器件身份、测控链路和历史采集到数值分析及科学结论](diagrams/04-lab.svg)](diagrams/04-lab.svg)

[器件](design/modules/M08.1.md) · [链路](design/modules/M08.2.md) · [采集](design/modules/M08.3.md) · [分析](design/modules/M08.4.md) · [校准](design/modules/M08.5.md) · [实验记忆](design/modules/M08.6.md) · [科学证据](design/modules/M08.7.md)

## 05　存储与可观测性 · M09–M10

采集时间用来还原实验，事件序号用来恢复任务。大数组按需读取，绘图降采样不参与科学计算。

[![本地存储、按需取数、实验与执行时间线以及性能诊断](diagrams/05-observability.svg)](diagrams/05-observability.svg)

[M09 持久化](design/modules/M09.md) · [M10 可观测性与视图](design/modules/M10.md)

## 06　案例 · 补交本振记录

在[合成扫频样例](design/00-superconducting-lab.md)中，用户固定中频窗口。补录前能确认两路之间的频差变化，补录后还可以确认单路射频谷底的变化。仅最新受理且仍有效的分析可以更新当前报告。

[![同样的 350 kHz 分别对应相对频差变化和单路射频谷底变化](diagrams/06-readout.svg)](diagrams/06-readout.svg)

### 反例 · 固定的是射频窗口

更正本振后，原始取点变了。两窗各有 40 个点，旧谷底不能直接复用。[查看完整判定规则](design/modules/M08.4.md)

[![本振更正改变实际选中的中频样本](diagrams/rf-window.svg)](diagrams/rf-window.svg)
