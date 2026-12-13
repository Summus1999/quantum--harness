# Quantum Harness · v0.4 设计联审

2026-12-13 · [架构总纲](docs/architecture.md) · [16 个模块](docs/design/modules/README.md) · [八个技术专题](docs/design/README.md) · [联审矩阵](docs/design/v0.4-review.md)

当前为设计评审稿。下一步按以下顺序让科学计算、引擎、存储和桌面开发人员对照同一输入确认预期。勾选项尚未验收。没有接入真实仪器，未执行应用或性能测试。

## 第一轮 · 两份调查共用一份更正

- [ ] 从[双任务图](docs/diagrams/revision-impact.svg)和[补录记录](docs/design/examples/correction-events.json)确认导入取消、派生和发布的提交顺序。甲 13–16 作为整组显示，乙仅追加本地失效记录 42。
- [ ] 按[通信样例](docs/design/examples/communication.json)核对丢回执、丢尾通知和同名通道取片。旧授权不能重读源文件，控制快照不能半份生效。
- [ ] 按[混合证据](docs/design/examples/mixed-evidence.json)独立核对 42 个样本。R3 身份歧义不应抹去 R2 的证据。两个 +350 kHz 必须能分别追到来源。
- [ ] 按[模型样例](docs/design/examples/agent-runtime.json)核对旧解释、重复尝试和远端状态不明。确认只有有效候选可以进入下一步。

## 第二轮 · 执行和恢复

- [ ] 对照[启动前](docs/design/examples/sandbox.json)与[放行后](docs/design/examples/export-recovery.json)的分支，核对取消先到、正常放行和结果未知。核查入口不依赖原工具名额。
- [ ] 按[存储与恢复](docs/design/03-storage-and-recovery.md)核对回收和复用同时发生、历史回滚、磁盘不足、迁移中断。按[桌面与观测](docs/design/07-observability-and-desktop.md)明确每种故障的用户提示和诊断依据。
- [ ] 回看 [v0.3 的四个原始反例](docs/design/v0.3-review.md)，确认没有退回旧的发布、复算、解锁和同步行为。

## 进入 P1 前需选定

首个实际平台与打包方式、一种脱敏导出格式及独立人工对照、模型供应商和批准的出站字段、硬件负载档及资源预算。按[专题 08](docs/design/08-deployment-and-release.md)保留平台验证依据。P2 的校准和记忆设计不扩大 P0 权限，设备控制留待 P3。
