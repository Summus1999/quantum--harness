# Quantum Harness · 下次开发讨论

**下一步联审一次本振补录。** 批次 B 的本振记录补齐后，怎样保留旧报告、只重算受影响的结果，并让窗口重载后看到正确版本？

2026-12-12 · [16 篇独立模块设计](docs/design/modules/README.md)均已形成评审稿。当前处于 P0 离线复盘设计阶段。性能预算是待验证建议，尚未实现桌面应用或连接仪器。

## 打开项目后先看这里

1. **看现象。** 打开[架构图解](docs/architecture-diagrams.md)第 06 图，确认旧版的相对频差和新版的单路变化为何同为 +350 kHz。
2. **看判断。** 依次读 [M08.2 链路](docs/design/modules/M08.2.md)、[M08.3 采集修订](docs/design/modules/M08.3.md)、[M08.4 复算](docs/design/modules/M08.4.md)和 [M08.7 科学证据](docs/design/modules/M08.7.md)。
3. **看提交与恢复。** 对照 [01 任务事件](docs/design/01-lifecycle-and-events.md)、[M09 存储](docs/design/modules/M09.md)和 [M10 视图](docs/design/modules/M10.md)，追踪一次补录如何进入报告。

## 下次要定的三个问题

| 待讨论 | 当前建议 |
| --- | --- |
| 补录后，旧报告和迟到的分析结果怎样显示？ | 旧报告保留原证据并提示待复核。新报告提交时再次核对输入修订，迟到的旧结果只进历史 |
| 实验室能导出哪些数据？ | 先确认一种实际格式，核对频轴与单位、复数响应、LO 读回、边带、芯片、降温周期、端口映射及采集时间。缺失值保留未知 |
| 什么证据允许下什么结论？ | 记录完整时报告 RF 谷底变化。缺 LO 数值但共用稳定本振和上边带可确认时，仅报告路间 RF 频差变化。映射也不明时只报告 IF 观测。三种情况都不自动写回参数 |

## 什么时候进入 02

- [ ] 确认首个产品场景、最小输入字段和报告样式。
- [ ] 核对 01 中三种记录条件下的可报告范围，确认补录版本、选择性复算和旧报告保留分别由哪个模块负责。
- [ ] 用[分页修复样例](docs/design/examples/paging.json)复核原有问题，包括独立重跑、批准后断线、旧验证过期。保留这个案例做通用引擎回归。

**02 Rust 与 Electron 协议的首个场景**　补录已受理但回执丢失，用户重载窗口。联读 [M01](docs/design/modules/M01.md)、[M02](docs/design/modules/M02.md)、[M03](docs/design/modules/M03.md) 和 [M04](docs/design/modules/M04.md)，确认如何恢复旧报告、接收新分析并避免重复发起工具调用。

每次讨论后更新本页的进度与下一步，设计结论写回对应专题。

[架构总纲](docs/architecture.md) · [八个技术专题与顺序](docs/design/README.md) · [四个参考项目的源码对照](docs/harness-comparison.md)
