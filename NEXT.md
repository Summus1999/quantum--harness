# Quantum Harness · v0.5 设计联审

2026-12-13 · [总纲](docs/architecture.md) · [规则归属](docs/design/engineering-boundaries.md) · [七项联审](docs/design/v0.5-review.md) · [阶段范围](docs/design/08-deployment-and-release.md)

当前为架构评审稿，尚无运行或平台验收结果。下方是下一轮要核对的决定。优先从 P0.1 开始，未勾选表示仍需验证。

## P0.1 · 同一输入只能有一种判定

- [ ] 按[有序请求](docs/design/examples/mixed-evidence.json)核对五条输出及 R1−R2 反向量。共同缩放下原始平方和均为 50 时，保留两个候选点，不能给出唯一谷底。
- [ ] 确认偏置缺失、偏置不同、并列谷底三种变体中，数值、工况和归因分别显示。核对 [M08.4 数值边界](docs/design/modules/M08.4.md)与 [M08.7 证据判据](docs/design/modules/M08.7.md)。

## P0.2–P0.3 · 持久事实与桌面

- [ ] [选择基线](docs/design/examples/analysis-purpose.json)后分别更新、复现、对照。确认第 18 代被取消后继承第 17 代的条件，不自动复活旧窗口。
- [ ] 对照[更正记录](docs/design/examples/correction-events.json)，甲 18–22 整组提交。乙空闲时停在 42，乙有在途更新时须直接应用到 44。重启后不能继续等待一个已被取代的旧结果。
- [ ] 从[空窗口](docs/design/examples/communication.json)开始，创建、查回、只读关联历史采集。再推演普通快照超限、撤权通知丢失、曲线迟到。不能依赖已知核查单号才能发现未决操作。

## P0.4–P0.5 · 运行与恢复

- [ ] [停止一次解释](docs/design/examples/agent-runtime.json)不影响手动分析。核对运行和工作各自的修订，过期停止请求不能作用于其他对象。
- [ ] [放行后退出](docs/design/examples/export-recovery.json)不重复写入。仍有其他可能写者时，不接受现状为稳定新基线。
- [ ] 对照[工程依赖](docs/design/engineering-boundaries.md)及 [08 阶段验收](docs/design/08-deployment-and-release.md)记录实测结果。外部脚本、真实模型和设备控制不进入 P0。
