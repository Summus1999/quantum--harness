# Quantum Harness 架构图解

[架构总纲](architecture.md) · [模块职责](system-modules.md) · [超导量子实验室场景](design/00-superconducting-lab.md)

设计稿 v0.2 · 首版只读复盘历史实验。点击任一图可单独放大，或进入[16 篇模块详细设计](design/modules/README.md)。

## 01　系统全景

Electron 负责交互，Rust 负责任务和实验判断。左侧执行新任务，右侧直接查询已有报告。

[![10 个一级模块与执行、查询两条路径](diagrams/01-system.svg)](diagrams/01-system.svg)

## 02　桌面与通信 · M01–M03

窗口重载时，桌面取回快照和后续事件。回执只证明命令已受理，分析结果单独返回。

[![用户提交补录并在窗口重载后恢复报告的时序](diagrams/02-desktop.svg)](diagrams/02-desktop.svg)

[M01 工作台](design/modules/M01.md) · [M02 主进程](design/modules/M02.md) · [M03 协议](design/modules/M03.md)

## 03　Agent 与工具 · M04–M07

模型提出建议，引擎安排执行。权限模块核对目标和授权，工作区保留原始输入，另存分析结果。

[![执行引擎、模型适配、权限判断和工作区协作](diagrams/03-execution.svg)](diagrams/03-execution.svg)

[M04 执行引擎](design/modules/M04.md) · [M05 模型适配](design/modules/M05.md) · [M06 权限](design/modules/M06.md) · [M07 工作区](design/modules/M07.md)

## 04　量子实验 · M08 的七个子模块

先核实器件和链路，再计算数值、判定证据范围。虚线标出 P2 才加入的校准依赖与实验记忆。

[![从器件身份、测控链路和历史采集到数值分析及科学结论](diagrams/04-lab.svg)](diagrams/04-lab.svg)

[器件](design/modules/M08.1.md) · [链路](design/modules/M08.2.md) · [采集](design/modules/M08.3.md) · [分析](design/modules/M08.4.md) · [校准](design/modules/M08.5.md) · [实验记忆](design/modules/M08.6.md) · [科学证据](design/modules/M08.7.md)

## 05　存储与可观测性 · M09–M10

采集时间用来还原实验，事件序号用来恢复任务。大数组按需读取，绘图降采样不参与科学计算。

[![本地存储、按需取数、实验与执行时间线以及性能诊断](diagrams/05-observability.svg)](diagrams/05-observability.svg)

[M09 持久化](design/modules/M09.md) · [M10 可观测性与视图](design/modules/M10.md)

## 06　案例 · 补交本振记录

在[合成扫频样例](design/00-superconducting-lab.md)中，补录前能确认两路之间的频差变化。补录后还可以确认单路射频谷底的变化。两版结论分别保留。

[![同样的 350 kHz 分别对应相对频差变化和单路射频谷底变化](diagrams/06-readout.svg)](diagrams/06-readout.svg)
