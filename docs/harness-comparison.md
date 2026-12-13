# 四个 Harness 项目的源码对照

2026-12-12 · [返回总体方案](architecture.md)

以本地四份源码为准，沿着“谁发起任务、谁执行工具、如何留下记录、谁判断完成”阅读实现和相关测试。下表提炼相对突出的设计，多项能力在不同仓库都有实现。没有运行四套产品或做性能排名。下文链接按各仓库的 `origin` 和本地提交固定到源码行。

| 项目与快照 | 最值得借鉴的能力 | Quantum 采用的设计 | 有意保留的边界 |
| --- | --- | --- | --- |
| Agent Orchestrator · `528eb2f` | 多个任务并行时判断下一步该谁行动 | 按任务分配工作区，从执行、验证、审查事实推导待办 | 先接本地检查，后接 PR 和 CI |
| Codex · `cc02805` | 用 Rust 承载执行语义，对外提供可控制的协议 | 明确轮次、操作、审批、取消和重试，生成客户端类型 | 不把临时诊断格式当成长久会话协议 |
| Claude Code · `ec74d79` | 把项目约定、工具权限和变更审阅嵌入工作过程 | 按路径补充规则，逐次解释权限来源，随编辑更新 Diff | 项目文本不能授权，插件不能替用户批准 |
| DeepSeek Harness · `741a7ae1` | 将每步所用的能力、模型上下文与运行记录分开管理 | 按步确定工具集合，独立记录失败尝试和成功消息 | 先开放少量能力接口，保持执行和持久化规则稳定 |

## Agent Orchestrator · 人应该关注哪一件事

**看板判断下一步由谁接手。** Go 服务把会话活跃度、信号是否可靠、PR 检查和评审组合在一起。[会话事实转换][ao-facts]为刚启动的终端留出信号等待期。[看板判定][ao-board]会进一步区分自动修复尚在进行、需要人处理、已具备合并条件。即使已经获批，CI 失败且没有自动修复者时，仍有人工待办。

**同一条外部反馈只应推动合适的工作。** [工作区适配器][ao-work]为会话创建 Git worktree，[常规清理][ao-clean]单独处理有未提交改动、被锁定和检查失败的情况。[PR 反馈处理][ao-pr]分别收集 CI 与评审问题，[发送前][ao-guard]再检查会话、比对签名和尝试次数。[重启测试][ao-test]覆盖了同一冲突重复出现和状态暂时未知。发送后落库仍有崩溃窗口，这种取舍适合提醒消息，写文件等操作需要更严格的恢复策略。

**桌面如何跟上后台。** [事件流][ao-stream]先订阅实时变化再补历史，慢客户端可断线重连，[测试][ao-replay]覆盖补历史期间的新消息。Electron [合并刷新请求][ao-ui]，减少频繁事件引发的整页查询。[结构化对话接口][ao-ports]与终端输入分开，终端字节不充当审批或完成事件。

**带回 Quantum**　首页只列需关注的原因和可做的动作。后台进程失联时标出未知状态。后续接入第三方 Agent 时，明确列出能观察和控制的范围。

## Codex · 一次操作如何被控制和追踪

**协议表达一次工作的边界。** [执行循环][cx-turn]把工具结果交给下一次推理。客户端能[启动、追加指令、中断轮次][cx-start]，按 [Turn 与 Item][cx-types]展示进度。[命令审批][cx-approve]携带线程、轮次、操作标识，同一操作下还可能有多个审批回调。Rust 的[类型导出入口][cx-gen]提供 TypeScript 和 JSON Schema 生成能力。

**审核的是实际执行范围。** [工具调度器][cx-tools]协调审批与执行环境，[重试路径][cx-retry]重新评估是否允许扩大权限。[并行调度][cx-lock]用同一把读写锁区分可并行与独占的调用。Quantum 可以先把写操作串行化，同时观察等锁、等审批和真正执行各用了多久。

**持久历史、实时界面和深度诊断各有用途。** [会话记录][cx-rollout]保存历史。[实时投影][cx-projection]只尽力恢复当前轮次，晚到的完成事件可能没有对应的开始通知。可选的[本地追踪][cx-trace]另存原始事件，由[还原器][cx-reducer]生成执行关系图。原始追踪要求用记录它的同一可执行文件还原，可能包含敏感内容。[工具失败测试][cx-test]也覆盖了不支持的工具和不匹配的参数。

**带回 Quantum**　默认保存小而稳定的业务事件，调试详情独立留存。Codex 的 [TurnDiffTracker][cx-diff]从已应用补丁累计差异，直接关联工具很有价值。要判断测试是否仍有效，还得覆盖命令、编辑器和新增文件对工作区的影响。

## Claude Code · 项目规则如何进入工作过程

**证据范围。** 这份仓库可以检查[七个内置 Mod][cc-mods]、[类型声明][cc-api]、示例和测试，缺少完整的引擎实现。这里的判断仅针对可见的插件行为，不据此推断内部推理循环、存储或调度算法。

**规则在需要时出现。** `agents-md` 在[构造上下文][cc-context]时处理根目录规则，在[成功读取文件后][cc-read]查找适用的子目录指令，并按 Agent 去重。[用例][cc-test]显示默认模式会区分已有 `CLAUDE.md` 的项目。Quantum 应让用户看到某条规则的来源、适用路径，以及它进入了哪次模型请求。

**插件来源影响可做的事。** `sec-default` [区分发起调用与获准执行][cc-guard]，在受管策略下限制用户插件。[测试][cc-policy]覆盖工具白名单以及策略读取失败。[遥测插件][cc-telemetry]也对调用来源和批量发送设有独立处理。应将业务审计、可选诊断和向外发送数据分别控制。

**审阅随操作发生。** [Diff 插件][cc-diff]在编辑或命令结束时按结果安排刷新，对[耗时的读取][cc-refresh]延后后续刷新。Quantum 可在右栏展示刚才发生的修改，点击文件即可定位对应操作，避免要求用户翻找聊天历史。

## DeepSeek Harness · 插件可替换，一次执行如何保持一致

**运行时也可组合。** 在 [Cordis 插件架构][ds-cordis]中，模型适配器、工具注册表、会话日志乃至 Agent 循环都可以由插件提供。卸载时撤销注册。桌面端、无界面运行器和 SDK 因此可以共享基础能力，再各自装配入口。

**组合配置与本步执行分离。** [Profile 组合][ds-profile]按顺序应用配置层。[循环][ds-step]在模型请求前取得模型选择并捕获 [ToolStep][ds-pin]。本步只能使用当时声明的具体工具，新增实现下一步生效，已撤回的工具不能继续启动。[执行流水线][ds-policy]在扩展策略和审批之后仍检查约束，结果还[引用原调用序号][ds-result]。

**把失败留给诊断，把有效结果交给模型。** [流式帧][ds-stream]服务于实时展示，结束时[区分正式消息与尝试记录][ds-attempt]。例如重试时失败的半段响应可以留下证据，[下次请求的消息][ds-history]只从有效节点生成。[重试用例][ds-test]直接检查恢复后最终消息没有混入失败的文本。取消且已有可用片段则有独立处理。

**多个视图消费同一组事件。** [会话投影][ds-project]按已提交的事件更新视图。[重复工具提醒][ds-repeat]通过扩展点反馈给模型。[工作区变更插件][ds-workspace]结合轮次快照和文件工具记录，详细对比随会话释放。[Electron 启动代码][ds-host]则单独管理后台 Host 的就绪、认证和退出。

**带回 Quantum**　先允许替换模型、工具、上下文来源和验证器。重要变更及验证摘要需要跨进程重启保留。失败的模型尝试计入耗时和已知用量，不能当成一条成功答复放回上下文。

## 沙箱如何保护一次科学计算

下表对应前述两个固定提交。比较范围限定在本地工具执行。模型服务、远程工具和设备适配器另行授权。

| 参考实现 | 可核实的实现边界 | Quantum 的取舍 |
| --- | --- | --- |
| Codex | [沙箱管理器](https://github.com/Summus1999/codex-summus/blob/cc02805fc5bdf6690c3aae14678d5785c55909f8/codex-rs/sandboxing/src/manager.rs#L432-L458)根据文件和网络策略判断隔离需求。[工作区可写配置](https://github.com/Summus1999/codex-summus/blob/cc02805fc5bdf6690c3aae14678d5785c55909f8/codex-rs/protocol/src/models.rs#L526-L537)默认限制网络 | 分开判断文件读、文件写、网络与设备访问，授权范围与实际平台能力都要核对 |
| DeepSeek Harness | [共享会话策略](https://github.com/Summus1999/deepseek-harness-summus/blob/741a7ae1a55f760398cf93ae3fd9dbd97cb07e90/packages/sandbox/sandbox-policy/src/session-mode.ts#L1-L16)供多个工具使用。[沙箱约定](https://github.com/Summus1999/deepseek-harness-summus/blob/741a7ae1a55f760398cf93ae3fd9dbd97cb07e90/docs/subsystems/sandbox.zh.md#L11)明确文件模式不保证网络隔离 | 共享策略和可替换后端，按单次调用记录能力。要求离线的分析仅在禁网和读取范围均有保证时放行 |

[专题 05](design/05-tools-approvals-and-sandbox.md)将分析输入、报告另存和模型外发分别授权。[M06 沙箱详细设计](design/modules/M06-sandbox.md)给出后端候选和验证条件。P0 不提供切换到无限制宿主执行的选项。

## 合起来之后，哪些决定由 Quantum 自己做

| 现实冲突 | 选择 | 代价 |
| --- | --- | --- |
| 自有运行时能观察每一步，外部 Agent 可能只交付最终文本 | 原生模式先行，外部模式以后按能力声明接入 | 第一版支持的供应商和工具较少 |
| 配置可变，审批对象必须稳定 | 固定本步声明，执行前重新检查撤销和权限收紧 | 需要记录版本，失效时重新请求 |
| 补丁有明确来源，工作区里还有别的写入者 | 同时记录直接写入与实际文件差异，对来源未知的变更如实标记 | 扫描有开销，验证前需要核对快照 |
| 追踪越细越容易包含机密 | 基础事件本地保存，敏感正文单独控制，缺失处明确标出 | 默认回放只能还原可观测事实，不能完整复现每次请求 |

最终需要验证的产品假设是，用户从一个改动就能定位执行记录，看清**此刻有哪些检查适用于这版代码**，并直接采取下一步动作。具体路径见[总体方案](architecture.md)。

[ao-work]: https://github.com/Summus1999/agent-orchestrator-summus/blob/528eb2fdaa6edb39b474cf05516712dec1a3685b/backend/internal/adapters/workspace/gitworktree/workspace.go#L306-L354
[ao-clean]: https://github.com/Summus1999/agent-orchestrator-summus/blob/528eb2fdaa6edb39b474cf05516712dec1a3685b/backend/internal/adapters/workspace/gitworktree/workspace.go#L913-L933
[ao-ports]: https://github.com/Summus1999/agent-orchestrator-summus/blob/528eb2fdaa6edb39b474cf05516712dec1a3685b/backend/internal/ports/chat.go#L13-L26
[ao-facts]: https://github.com/Summus1999/agent-orchestrator-summus/blob/528eb2fdaa6edb39b474cf05516712dec1a3685b/backend/internal/service/session/status.go#L10-L45
[ao-board]: https://github.com/Summus1999/agent-orchestrator-summus/blob/528eb2fdaa6edb39b474cf05516712dec1a3685b/backend/pkg/contract/kanban.go#L168-L211
[ao-pr]: https://github.com/Summus1999/agent-orchestrator-summus/blob/528eb2fdaa6edb39b474cf05516712dec1a3685b/backend/internal/lifecycle/reactions.go#L205-L264
[ao-guard]: https://github.com/Summus1999/agent-orchestrator-summus/blob/528eb2fdaa6edb39b474cf05516712dec1a3685b/backend/internal/lifecycle/reactions.go#L1195-L1278
[ao-test]: https://github.com/Summus1999/agent-orchestrator-summus/blob/528eb2fdaa6edb39b474cf05516712dec1a3685b/backend/internal/lifecycle/manager_test.go#L2953-L3034
[ao-stream]: https://github.com/Summus1999/agent-orchestrator-summus/blob/528eb2fdaa6edb39b474cf05516712dec1a3685b/backend/internal/httpd/events.go#L83-L153
[ao-replay]: https://github.com/Summus1999/agent-orchestrator-summus/blob/528eb2fdaa6edb39b474cf05516712dec1a3685b/backend/internal/httpd/events_test.go#L65
[ao-ui]: https://github.com/Summus1999/agent-orchestrator-summus/blob/528eb2fdaa6edb39b474cf05516712dec1a3685b/frontend/src/renderer/lib/event-transport.ts#L28-L72
[cc-mods]: https://github.com/Summus1999/claude-code-summus/blob/ec74d79ab9a5dac3a50308dcb56ba69edcea78f1/mods/README.md#L1-L25
[cc-api]: https://github.com/Summus1999/claude-code-summus/blob/ec74d79ab9a5dac3a50308dcb56ba69edcea78f1/mods/types/claude-code.d.ts#L4288-L4342
[cc-context]: https://github.com/Summus1999/claude-code-summus/blob/ec74d79ab9a5dac3a50308dcb56ba69edcea78f1/mods/agents-md/hooks/register.ts#L99-L165
[cc-read]: https://github.com/Summus1999/claude-code-summus/blob/ec74d79ab9a5dac3a50308dcb56ba69edcea78f1/mods/agents-md/hooks/register.ts#L184-L263
[cc-test]: https://github.com/Summus1999/claude-code-summus/blob/ec74d79ab9a5dac3a50308dcb56ba69edcea78f1/mods/agents-md/tests/register.test.ts#L16-L85
[cc-guard]: https://github.com/Summus1999/claude-code-summus/blob/ec74d79ab9a5dac3a50308dcb56ba69edcea78f1/mods/sec-default/hooks/register.ts#L300-L368
[cc-policy]: https://github.com/Summus1999/claude-code-summus/blob/ec74d79ab9a5dac3a50308dcb56ba69edcea78f1/mods/sec-default/tests/register.test.ts#L10-L89
[cc-diff]: https://github.com/Summus1999/claude-code-summus/blob/ec74d79ab9a5dac3a50308dcb56ba69edcea78f1/mods/diff/hooks/register.ts#L1699-L1753
[cc-refresh]: https://github.com/Summus1999/claude-code-summus/blob/ec74d79ab9a5dac3a50308dcb56ba69edcea78f1/mods/diff/hooks/register.ts#L764-L796
[cc-telemetry]: https://github.com/Summus1999/claude-code-summus/blob/ec74d79ab9a5dac3a50308dcb56ba69edcea78f1/mods/telemetry/hooks/register.ts#L23-L80
[cx-turn]: https://github.com/Summus1999/codex-summus/blob/cc02805fc5bdf6690c3aae14678d5785c55909f8/codex-rs/core/src/session/turn.rs#L220-L241
[cx-start]: https://github.com/Summus1999/codex-summus/blob/cc02805fc5bdf6690c3aae14678d5785c55909f8/codex-rs/app-server-protocol/src/protocol/common.rs#L1198-L1221
[cx-types]: https://github.com/Summus1999/codex-summus/blob/cc02805fc5bdf6690c3aae14678d5785c55909f8/codex-rs/app-server-protocol/src/protocol/v2/thread_data.rs#L402-L450
[cx-approve]: https://github.com/Summus1999/codex-summus/blob/cc02805fc5bdf6690c3aae14678d5785c55909f8/codex-rs/app-server-protocol/src/protocol/v2/item.rs#L1693-L1734
[cx-gen]: https://github.com/Summus1999/codex-summus/blob/cc02805fc5bdf6690c3aae14678d5785c55909f8/codex-rs/app-server-protocol/src/lib.rs#L7-L20
[cx-tools]: https://github.com/Summus1999/codex-summus/blob/cc02805fc5bdf6690c3aae14678d5785c55909f8/codex-rs/core/src/tools/orchestrator.rs#L112-L210
[cx-retry]: https://github.com/Summus1999/codex-summus/blob/cc02805fc5bdf6690c3aae14678d5785c55909f8/codex-rs/core/src/tools/orchestrator.rs#L400-L504
[cx-lock]: https://github.com/Summus1999/codex-summus/blob/cc02805fc5bdf6690c3aae14678d5785c55909f8/codex-rs/core/src/tools/parallel.rs#L347-L383
[cx-rollout]: https://github.com/Summus1999/codex-summus/blob/cc02805fc5bdf6690c3aae14678d5785c55909f8/codex-rs/rollout/src/recorder.rs#L1
[cx-projection]: https://github.com/Summus1999/codex-summus/blob/cc02805fc5bdf6690c3aae14678d5785c55909f8/codex-rs/app-server-protocol/src/protocol/live_thread_projection.rs#L1-L50
[cx-trace]: https://github.com/Summus1999/codex-summus/blob/cc02805fc5bdf6690c3aae14678d5785c55909f8/codex-rs/rollout-trace/README.md#L1-L31
[cx-reducer]: https://github.com/Summus1999/codex-summus/blob/cc02805fc5bdf6690c3aae14678d5785c55909f8/codex-rs/rollout-trace/src/reducer/mod.rs#L56-L99
[cx-diff]: https://github.com/Summus1999/codex-summus/blob/cc02805fc5bdf6690c3aae14678d5785c55909f8/codex-rs/core/src/turn_diff_tracker.rs#L54-L69
[cx-test]: https://github.com/Summus1999/codex-summus/blob/cc02805fc5bdf6690c3aae14678d5785c55909f8/codex-rs/core/src/tools/tool_dispatch_trace_tests.rs#L223-L269
[ds-cordis]: https://github.com/Summus1999/deepseek-harness-summus/blob/741a7ae1a55f760398cf93ae3fd9dbd97cb07e90/docs/architecture.zh.md#L7-L25
[ds-profile]: https://github.com/Summus1999/deepseek-harness-summus/blob/741a7ae1a55f760398cf93ae3fd9dbd97cb07e90/packages/boot/app-boot/src/profile.ts#L846-L864
[ds-step]: https://github.com/Summus1999/deepseek-harness-summus/blob/741a7ae1a55f760398cf93ae3fd9dbd97cb07e90/packages/core/agent-loop/src/agent.ts#L288-L311
[ds-pin]: https://github.com/Summus1999/deepseek-harness-summus/blob/741a7ae1a55f760398cf93ae3fd9dbd97cb07e90/packages/core/tools/src/step.ts#L7-L45
[ds-policy]: https://github.com/Summus1999/deepseek-harness-summus/blob/741a7ae1a55f760398cf93ae3fd9dbd97cb07e90/packages/core/tools/src/pipeline.ts#L304-L347
[ds-result]: https://github.com/Summus1999/deepseek-harness-summus/blob/741a7ae1a55f760398cf93ae3fd9dbd97cb07e90/packages/core/tools/src/batch.ts#L237-L273
[ds-attempt]: https://github.com/Summus1999/deepseek-harness-summus/blob/741a7ae1a55f760398cf93ae3fd9dbd97cb07e90/packages/core/agent-loop/src/agent.ts#L481-L574
[ds-stream]: https://github.com/Summus1999/deepseek-harness-summus/blob/741a7ae1a55f760398cf93ae3fd9dbd97cb07e90/packages/core/agent-loop/src/assistant-stream.ts#L49-L95
[ds-history]: https://github.com/Summus1999/deepseek-harness-summus/blob/741a7ae1a55f760398cf93ae3fd9dbd97cb07e90/packages/core/session-store/src/index.ts#L573-L594
[ds-test]: https://github.com/Summus1999/deepseek-harness-summus/blob/741a7ae1a55f760398cf93ae3fd9dbd97cb07e90/packages/core/agent-loop/tests/cancel.spec.ts#L752-L785
[ds-project]: https://github.com/Summus1999/deepseek-harness-summus/blob/741a7ae1a55f760398cf93ae3fd9dbd97cb07e90/packages/session/session-projection/src/index.ts#L295-L345
[ds-workspace]: https://github.com/Summus1999/deepseek-harness-summus/blob/741a7ae1a55f760398cf93ae3fd9dbd97cb07e90/packages/deliverables/workspace-changes/src/index.ts#L1-L12
[ds-host]: https://github.com/Summus1999/deepseek-harness-summus/blob/741a7ae1a55f760398cf93ae3fd9dbd97cb07e90/apps/desktop/src/host-process.ts#L254-L338
[ds-repeat]: https://github.com/Summus1999/deepseek-harness-summus/blob/741a7ae1a55f760398cf93ae3fd9dbd97cb07e90/packages/guard/repeat-tool-reminder/src/index.ts#L229-L245
