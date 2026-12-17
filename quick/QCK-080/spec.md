# QCK-080 · 远程思考按厂商适配并按任务开启

## 原始意图与来源
- 2026-12-17 用户：不是所有厂商/模型都使用同一个思考开关，要按厂商区分；同时比较远程思考常开与本地运行的取舍，取其精华，把适合思考的语义任务显式开启，写作等保持关闭。

## 目标与非目标
- 目标：远程模型请求按厂商生成正确的思考字段（DeepSeek/Kimi/GLM/MiniMax 用 `thinking`，通义用 `enable_thinking`，OpenRouter 用 `reasoning`，OpenAI/xAI 用 `reasoning_effort`，Groq 不发；Anthropic/Gemini 沿用各自参数），对不支持关闭思考的型号降级为低强度；新增 `ChatOpts.remote_think`，让语义类任务仅对远程模型显式开思考、本地模型保持原有开关习惯；导入理解、章节摘要/素材、记忆卡/文笔、人物表建表/关系对账/称呼补全、蓝图与计划生成等远程语义任务开思考；正文写作/扩写/润色、分镜、清理与短 JSON 任务保持关闭。
- 非目标：不改本地模型默认采样/思考预算策略；不改正文写作与校验闭环的提示词；不调用真实模型跑回归。

## 事实与假设
| 标签 | 结论 | 来源 / commit / 环境 / 时间 |
|---|---|---|
| VERIFIED_CODE | `remote.rs` 新增 `apply_provider_think` 按 provider/model 写对应字段；`effective_think` 支持 `remote_think` 覆盖；新增厂商字段与覆盖单测。 | crates/saobing-core/src/remote.rs，2026-12-17 |
| VERIFIED_CODE | `novel.rs` 的 `ChatOpts` 增加 `remote_think`；`rt.rs` 新增 `chat_semantic_auto`；`n06/n07/n08/n10/n18` 导入、摘要、素材、记忆、文笔、计划/蓝图生成改用语义调用；`cast.rs` 人物表/关系/称呼/对账相关调用对远程开启思考，`infer_relation_for_call` 等短调用保持关闭。 | cast.rs、novel.rs、rt.rs、n06/n07/n08/n10/n18.rs，2026-12-17 |
| VERIFIED_CODE | `cargo test --offline --workspace` 136 项通过；重建重启服务，模型 PID 1036589 未重启。 | 2026-12-17 |

## 行为与验收
### REQ-001: 厂商思考字段适配
WHEN 远程模型发起聊天 THEN 系统 SHALL 按 provider/model 写入该厂商支持的思考开/关与强度字段；SHALL NOT 对所有 OpenAI 兼容厂商统一只发 `reasoning_effort`。
### REQ-002: 按任务开启远程思考
WHEN 执行导入理解、章节摘要/素材、记忆卡/文笔、人物表抽取/关系对账/称呼补全、蓝图/计划生成 THEN 远程模型 SHALL 显式开启思考；本地模型 SHALL 保持原有调用参数；正文写作/扩写/润色、分镜与结构化清理 SHALL 保持关闭思考。
### REQ-003: 回归
WHEN 验证 THEN `cargo test --offline --workspace` SHALL 通过；服务重启后本地模型 PID 保持不变。

## 未决问题
- 第 6 章远程写章回归目前卡在事实复核的重复场面问题，继续单独处理。

## 允许动作与停止条件
- 本地修改、测试与重启服务；不调用真实模型跑回归。
## 时间估算
- 约 30 分钟。
