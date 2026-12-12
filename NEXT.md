# Quantum Harness · 下次开发讨论

**下一步先看 [v0.3 四项联审](docs/design/v0.3-review.md)。** 用一次本振更正推演四个问题，确认通过条件后进入专题 02。

2026-12-13 · 在[总纲 v0.3](docs/architecture.md)上补充[专题 05 工具执行、审批与沙箱](docs/design/05-tools-approvals-and-sandbox.md)及 [M06 内部设计](docs/design/modules/M06-sandbox.md)。当前仍处于 P0 离线复盘设计阶段，尚未实现或验证沙箱。下方勾选项用于设计评审。

## 本轮要确认的四个判断

- [ ] **发布。** 同一批数据只换分析窗口，第 18 代取消后，第 17 代迟到也只能入历史。[发布规则](docs/design/modules/M08.3.md)
- [ ] **复用。** 固定射频窗更正本振前后都取 40 个点，实际索引不同，旧谷底不得直接复用。[窗口图](docs/diagrams/rf-window.svg) · [缓存规则](docs/design/modules/M08.4.md)
- [ ] **恢复。** 另存结果未知时保持核查入口，隔离冲突写入。确认旧执行停止并提交结案后才逐项解除限制。[恢复模式](docs/design/modules/M02.md) · [决定权限](docs/design/modules/M06.md)
- [ ] **同步。** 丢失第 42 条通知且没有第 43 条时，窗口主动核对并补读。心跳时效和过期提示是否适合实验室使用？[协议](docs/design/modules/M03.md) · [视图](docs/design/modules/M10.md)

## 沙箱增补联审

- [ ] 按[三项决策样例](docs/design/examples/sandbox.json)确认内置复算、报告另存、外部脚本各自的执行边界。内置执行不显示操作系统隔离标记。模型外发独立授权。
- [ ] 分别在登记意图后、放行前和放行后取消。核对旧协议、历史备份和重复回执均不能重新启动写入。
- [ ] 外部工具开放前选定首个目标平台，验证读写、禁网、设备隔离、配额与进程树回收。必要能力未知时禁止运行外部代码。

## 之后的设计议题

| 顺序 | 待讨论 |
| --- | --- |
| 下一篇 · 02 通信协议 | 快照超过单帧限制时怎样分片、确认完整性、断点续传？补录回执丢失后怎样按原命令找回？ |
| 后续评审 | 模型流与总时限、AI 定量解释核验、实验报告审阅状态、磁盘配额、未知坐标的展示规则 |
| 真实数据接入前 | 确认一种导出格式，核对频轴与单位、复数响应、LO 读回、边带、芯片、降温周期、端口映射及采集时间 |

**评审材料**　[事件模型](docs/design/01-lifecycle-and-events.md) · [合成扫频样例](docs/design/examples/readout-comparison.json) · [通用引擎回归样例](docs/design/examples/paging.json)

每次讨论后更新本页的进度与下一步，设计结论写回对应专题。

[架构总纲](docs/architecture.md) · [八个技术专题与顺序](docs/design/README.md) · [四个参考项目的源码对照](docs/harness-comparison.md)
