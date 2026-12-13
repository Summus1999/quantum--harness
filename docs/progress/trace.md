# 从架构追到开发和验收

[总看板](../../NEXT.md) · [工作方法](README.md) · [架构追溯](trace.md) · [放行条件](../design/08-deployment-and-release.md)

点击任务编号查看验收条件和历次证据。覆盖表示已安排任务，是否通过以有效验收记录为准。

## 七项联审

每个反例先在对应环节核对，最后在同一候选构建上重跑。

| [反例](../design/v0.5-review.md) | 开发任务 | 联合验收 | 已验收卡数 |
| --- | --- | --- | --- |
| D-01 算哪些量，继承哪次分析 | [QH-102](P0.1.md#qh-102)、[QH-106](P0.1.md#qh-106)、[QH-204](P0.2.md#qh-204) | [QH-501](P0.5.md#qh-501)、[QH-504](P0.5.md#qh-504) | 1/5 |
| D-02 数学并列被误排 | [QH-104](P0.1.md#qh-104)、[QH-105](P0.1.md#qh-105)、[QH-106](P0.1.md#qh-106) | [QH-501](P0.5.md#qh-501)、[QH-504](P0.5.md#qh-504) | 0/5 |
| D-03 只停解释 | [QH-302](P0.3.md#qh-302)、[QH-401](P0.4.md#qh-401)、[QH-403](P0.4.md#qh-403) | [QH-501](P0.5.md#qh-501)、[QH-503](P0.5.md#qh-503) | 0/5 |
| D-04 无标识的核查入口 | [QH-302](P0.3.md#qh-302)、[QH-406](P0.4.md#qh-406) | [QH-501](P0.5.md#qh-501)、[QH-502](P0.5.md#qh-502)、[QH-503](P0.5.md#qh-503) | 0/5 |
| D-05 旧计算失效后立即退出 | [QH-205](P0.2.md#qh-205)、[QH-207](P0.2.md#qh-207)、[QH-303](P0.3.md#qh-303) | [QH-501](P0.5.md#qh-501)、[QH-502](P0.5.md#qh-502) | 0/5 |
| D-06 权限收窄后旧数据迟到 | [QH-306](P0.3.md#qh-306)、[QH-402](P0.4.md#qh-402) | [QH-501](P0.5.md#qh-501)、[QH-502](P0.5.md#qh-502) | 0/4 |
| D-07 历史复现误伤当前版 | [QH-206](P0.2.md#qh-206)、[QH-207](P0.2.md#qh-207)、[QH-305](P0.3.md#qh-305) | [QH-501](P0.5.md#qh-501)、[QH-504](P0.5.md#qh-504) | 0/5 |

## 规则

| 规则 | 关联任务 | 已验收卡数 |
| --- | --- | --- |
| [LIFE-01](../design/01-lifecycle-and-events.md) | [QH-201](P0.2.md#qh-201)、[QH-203](P0.2.md#qh-203)、[QH-204](P0.2.md#qh-204)、[QH-207](P0.2.md#qh-207)、[QH-302](P0.3.md#qh-302)、[QH-401](P0.4.md#qh-401)、[QH-403](P0.4.md#qh-403)、[QH-501](P0.5.md#qh-501)、[QH-502](P0.5.md#qh-502) | 0/9 |
| [IPC-01](../design/02-communication-protocol.md) | [QH-203](P0.2.md#qh-203)、[QH-301](P0.3.md#qh-301)、[QH-302](P0.3.md#qh-302)、[QH-303](P0.3.md#qh-303)、[QH-304](P0.3.md#qh-304)、[QH-306](P0.3.md#qh-306)、[QH-403](P0.4.md#qh-403)、[QH-406](P0.4.md#qh-406)、[QH-501](P0.5.md#qh-501)、[QH-502](P0.5.md#qh-502)、[QH-503](P0.5.md#qh-503)、[QH-505](P0.5.md#qh-505) | 0/12 |
| [TX-01](../design/03-storage-and-recovery.md) | [QH-201](P0.2.md#qh-201)、[QH-202](P0.2.md#qh-202)、[QH-203](P0.2.md#qh-203)、[QH-204](P0.2.md#qh-204)、[QH-205](P0.2.md#qh-205)、[QH-206](P0.2.md#qh-206)、[QH-207](P0.2.md#qh-207)、[QH-303](P0.3.md#qh-303)、[QH-405](P0.4.md#qh-405)、[QH-406](P0.4.md#qh-406)、[QH-501](P0.5.md#qh-501)、[QH-502](P0.5.md#qh-502)、[QH-505](P0.5.md#qh-505) | 0/13 |
| [SPEC-01](../design/04-scientific-data-model.md) | [QH-101](P0.1.md#qh-101)、[QH-102](P0.1.md#qh-102)、[QH-103](P0.1.md#qh-103)、[QH-105](P0.1.md#qh-105)、[QH-106](P0.1.md#qh-106)、[QH-204](P0.2.md#qh-204)、[QH-206](P0.2.md#qh-206)、[QH-501](P0.5.md#qh-501)、[QH-504](P0.5.md#qh-504) | 3/9 |
| [AUTH-01](../design/05-tools-approvals-and-sandbox.md) | [QH-202](P0.2.md#qh-202)、[QH-404](P0.4.md#qh-404)、[QH-405](P0.4.md#qh-405)、[QH-406](P0.4.md#qh-406)、[QH-501](P0.5.md#qh-501)、[QH-502](P0.5.md#qh-502)、[QH-505](P0.5.md#qh-505) | 0/7 |
| [EXEC-01](../design/06-agent-runtime.md) | [QH-401](P0.4.md#qh-401)、[QH-402](P0.4.md#qh-402)、[QH-403](P0.4.md#qh-403)、[QH-404](P0.4.md#qh-404)、[QH-503](P0.5.md#qh-503) | 0/5 |
| [VIEW-01](../design/07-observability-and-desktop.md) | [QH-303](P0.3.md#qh-303)、[QH-304](P0.3.md#qh-304)、[QH-305](P0.3.md#qh-305)、[QH-306](P0.3.md#qh-306)、[QH-402](P0.4.md#qh-402)、[QH-405](P0.4.md#qh-405)、[QH-502](P0.5.md#qh-502)、[QH-503](P0.5.md#qh-503)、[QH-504](P0.5.md#qh-504) | 0/9 |
| [REL-01](../design/08-deployment-and-release.md) | [QH-301](P0.3.md#qh-301)、[QH-501](P0.5.md#qh-501)、[QH-503](P0.5.md#qh-503)、[QH-505](P0.5.md#qh-505) | 0/4 |
| [PUB-01](../design/modules/M08.3.md) | [QH-204](P0.2.md#qh-204)、[QH-205](P0.2.md#qh-205)、[QH-206](P0.2.md#qh-206)、[QH-207](P0.2.md#qh-207)、[QH-305](P0.3.md#qh-305)、[QH-501](P0.5.md#qh-501)、[QH-505](P0.5.md#qh-505) | 0/7 |
| [NUM-01](../design/modules/M08.4.md) | [QH-104](P0.1.md#qh-104)、[QH-105](P0.1.md#qh-105)、[QH-106](P0.1.md#qh-106)、[QH-501](P0.5.md#qh-501)、[QH-504](P0.5.md#qh-504) | 0/5 |
| [SCI-01](../design/modules/M08.7.md) | [QH-103](P0.1.md#qh-103)、[QH-106](P0.1.md#qh-106)、[QH-205](P0.2.md#qh-205)、[QH-304](P0.3.md#qh-304)、[QH-402](P0.4.md#qh-402)、[QH-501](P0.5.md#qh-501)、[QH-504](P0.5.md#qh-504)、[QH-505](P0.5.md#qh-505) | 1/8 |

## 模块

| 模块 | 关联任务 | 已验收卡数 |
| --- | --- | --- |
| [M01](../design/modules/M01.md) | [QH-301](P0.3.md#qh-301)、[QH-302](P0.3.md#qh-302)、[QH-303](P0.3.md#qh-303)、[QH-304](P0.3.md#qh-304)、[QH-305](P0.3.md#qh-305)、[QH-306](P0.3.md#qh-306)、[QH-403](P0.4.md#qh-403)、[QH-405](P0.4.md#qh-405)、[QH-406](P0.4.md#qh-406)、[QH-501](P0.5.md#qh-501)、[QH-503](P0.5.md#qh-503) | 0/11 |
| [M02](../design/modules/M02.md) | [QH-301](P0.3.md#qh-301)、[QH-302](P0.3.md#qh-302)、[QH-306](P0.3.md#qh-306)、[QH-405](P0.4.md#qh-405)、[QH-406](P0.4.md#qh-406)、[QH-502](P0.5.md#qh-502)、[QH-505](P0.5.md#qh-505) | 0/7 |
| [M03](../design/modules/M03.md) | [QH-301](P0.3.md#qh-301)、[QH-302](P0.3.md#qh-302)、[QH-303](P0.3.md#qh-303)、[QH-304](P0.3.md#qh-304)、[QH-306](P0.3.md#qh-306)、[QH-403](P0.4.md#qh-403)、[QH-406](P0.4.md#qh-406)、[QH-501](P0.5.md#qh-501)、[QH-502](P0.5.md#qh-502)、[QH-503](P0.5.md#qh-503) | 0/10 |
| [M04](../design/modules/M04.md) | [QH-201](P0.2.md#qh-201)、[QH-203](P0.2.md#qh-203)、[QH-204](P0.2.md#qh-204)、[QH-205](P0.2.md#qh-205)、[QH-207](P0.2.md#qh-207)、[QH-401](P0.4.md#qh-401)、[QH-402](P0.4.md#qh-402)、[QH-403](P0.4.md#qh-403)、[QH-404](P0.4.md#qh-404)、[QH-501](P0.5.md#qh-501)、[QH-502](P0.5.md#qh-502)、[QH-503](P0.5.md#qh-503) | 0/12 |
| [M05](../design/modules/M05.md) | [QH-402](P0.4.md#qh-402)、[QH-403](P0.4.md#qh-403) | 0/2 |
| [M06](../design/modules/M06.md) | [QH-401](P0.4.md#qh-401)、[QH-404](P0.4.md#qh-404)、[QH-405](P0.4.md#qh-405)、[QH-406](P0.4.md#qh-406)、[QH-501](P0.5.md#qh-501)、[QH-502](P0.5.md#qh-502)、[QH-505](P0.5.md#qh-505) | 0/7 |
| [M06-sandbox](../design/modules/M06-sandbox.md) | [QH-404](P0.4.md#qh-404) | 0/1 |
| [M07](../design/modules/M07.md) | [QH-202](P0.2.md#qh-202)、[QH-207](P0.2.md#qh-207)、[QH-404](P0.4.md#qh-404)、[QH-405](P0.4.md#qh-405)、[QH-406](P0.4.md#qh-406)、[QH-502](P0.5.md#qh-502) | 0/6 |
| [M08.1](../design/modules/M08.1.md) | [QH-103](P0.1.md#qh-103)、[QH-106](P0.1.md#qh-106)、[QH-504](P0.5.md#qh-504) | 1/3 |
| [M08.2](../design/modules/M08.2.md) | [QH-103](P0.1.md#qh-103)、[QH-105](P0.1.md#qh-105)、[QH-106](P0.1.md#qh-106)、[QH-504](P0.5.md#qh-504) | 1/4 |
| [M08.3](../design/modules/M08.3.md) | [QH-101](P0.1.md#qh-101)、[QH-102](P0.1.md#qh-102)、[QH-202](P0.2.md#qh-202)、[QH-203](P0.2.md#qh-203)、[QH-204](P0.2.md#qh-204)、[QH-205](P0.2.md#qh-205)、[QH-206](P0.2.md#qh-206)、[QH-305](P0.3.md#qh-305)、[QH-501](P0.5.md#qh-501)、[QH-504](P0.5.md#qh-504) | 2/10 |
| [M08.4](../design/modules/M08.4.md) | [QH-101](P0.1.md#qh-101)、[QH-102](P0.1.md#qh-102)、[QH-104](P0.1.md#qh-104)、[QH-105](P0.1.md#qh-105)、[QH-106](P0.1.md#qh-106)、[QH-206](P0.2.md#qh-206)、[QH-501](P0.5.md#qh-501)、[QH-504](P0.5.md#qh-504) | 2/8 |
| [M08.7](../design/modules/M08.7.md) | [QH-106](P0.1.md#qh-106)、[QH-205](P0.2.md#qh-205)、[QH-304](P0.3.md#qh-304)、[QH-402](P0.4.md#qh-402)、[QH-501](P0.5.md#qh-501)、[QH-504](P0.5.md#qh-504)、[QH-505](P0.5.md#qh-505) | 0/7 |
| [M09](../design/modules/M09.md) | [QH-201](P0.2.md#qh-201)、[QH-202](P0.2.md#qh-202)、[QH-203](P0.2.md#qh-203)、[QH-204](P0.2.md#qh-204)、[QH-205](P0.2.md#qh-205)、[QH-206](P0.2.md#qh-206)、[QH-207](P0.2.md#qh-207)、[QH-301](P0.3.md#qh-301)、[QH-303](P0.3.md#qh-303)、[QH-305](P0.3.md#qh-305)、[QH-401](P0.4.md#qh-401)、[QH-403](P0.4.md#qh-403)、[QH-405](P0.4.md#qh-405)、[QH-406](P0.4.md#qh-406)、[QH-501](P0.5.md#qh-501)、[QH-502](P0.5.md#qh-502)、[QH-503](P0.5.md#qh-503)、[QH-505](P0.5.md#qh-505) | 0/18 |
| [M10](../design/modules/M10.md) | [QH-207](P0.2.md#qh-207)、[QH-302](P0.3.md#qh-302)、[QH-303](P0.3.md#qh-303)、[QH-304](P0.3.md#qh-304)、[QH-305](P0.3.md#qh-305)、[QH-306](P0.3.md#qh-306)、[QH-402](P0.4.md#qh-402)、[QH-502](P0.5.md#qh-502)、[QH-503](P0.5.md#qh-503)、[QH-504](P0.5.md#qh-504)、[QH-505](P0.5.md#qh-505) | 0/11 |

[M08.5 校准依赖](../design/modules/M08.5.md)和 [M08.6 长期记忆](../design/modules/M08.6.md)纳入 P2。M06-sandbox 是 M06 的内部设计。

## 样例

| 样例 | 关联任务 | 已验收卡数 |
| --- | --- | --- |
| [agent-runtime](../design/examples/agent-runtime.json) | [QH-401](P0.4.md#qh-401)、[QH-402](P0.4.md#qh-402)、[QH-403](P0.4.md#qh-403)、[QH-501](P0.5.md#qh-501)、[QH-503](P0.5.md#qh-503) | 0/5 |
| [analysis-purpose](../design/examples/analysis-purpose.json) | [QH-204](P0.2.md#qh-204)、[QH-206](P0.2.md#qh-206)、[QH-207](P0.2.md#qh-207)、[QH-305](P0.3.md#qh-305)、[QH-501](P0.5.md#qh-501)、[QH-504](P0.5.md#qh-504) | 0/6 |
| [communication](../design/examples/communication.json) | [QH-203](P0.2.md#qh-203)、[QH-301](P0.3.md#qh-301)、[QH-302](P0.3.md#qh-302)、[QH-303](P0.3.md#qh-303)、[QH-304](P0.3.md#qh-304)、[QH-306](P0.3.md#qh-306)、[QH-403](P0.4.md#qh-403)、[QH-406](P0.4.md#qh-406)、[QH-501](P0.5.md#qh-501)、[QH-502](P0.5.md#qh-502)、[QH-503](P0.5.md#qh-503) | 0/11 |
| [correction-events](../design/examples/correction-events.json) | [QH-201](P0.2.md#qh-201)、[QH-202](P0.2.md#qh-202)、[QH-204](P0.2.md#qh-204)、[QH-205](P0.2.md#qh-205)、[QH-207](P0.2.md#qh-207)、[QH-303](P0.3.md#qh-303)、[QH-304](P0.3.md#qh-304)、[QH-305](P0.3.md#qh-305)、[QH-401](P0.4.md#qh-401)、[QH-501](P0.5.md#qh-501)、[QH-502](P0.5.md#qh-502)、[QH-505](P0.5.md#qh-505) | 0/12 |
| [export-recovery](../design/examples/export-recovery.json) | [QH-405](P0.4.md#qh-405)、[QH-406](P0.4.md#qh-406)、[QH-501](P0.5.md#qh-501)、[QH-502](P0.5.md#qh-502)、[QH-505](P0.5.md#qh-505) | 0/5 |
| [mixed-evidence](../design/examples/mixed-evidence.json) | [QH-101](P0.1.md#qh-101)、[QH-102](P0.1.md#qh-102)、[QH-103](P0.1.md#qh-103)、[QH-104](P0.1.md#qh-104)、[QH-105](P0.1.md#qh-105)、[QH-106](P0.1.md#qh-106)、[QH-304](P0.3.md#qh-304)、[QH-501](P0.5.md#qh-501)、[QH-504](P0.5.md#qh-504)、[QH-505](P0.5.md#qh-505) | 3/10 |
| [readout-comparison](../design/examples/readout-comparison.json) | [QH-101](P0.1.md#qh-101)、[QH-103](P0.1.md#qh-103)、[QH-104](P0.1.md#qh-104)、[QH-105](P0.1.md#qh-105)、[QH-106](P0.1.md#qh-106)、[QH-202](P0.2.md#qh-202)、[QH-504](P0.5.md#qh-504) | 2/7 |
| [sandbox](../design/examples/sandbox.json) | [QH-404](P0.4.md#qh-404)、[QH-405](P0.4.md#qh-405) | 0/2 |

<!-- 由 node scripts/progress.mjs render 生成。任务改 plan.json，状态用命令更新。 -->
