Change: QCK-080
Version: v0.1
Spec-Hash: 5c3b609d2c584165b3ee050af15d146c2323240395a031a13af892ec40198c7f

# QCK-080 Design

## 实现与验证
- `remote.rs`：新增 `apply_provider_think`，按 provider/model 写入厂商对应的思考开关字段（DeepSeek/Kimi/GLM/MiniMax 的 `thinking`、Qwen 的 `enable_thinking`、OpenRouter 的 `reasoning`、OpenAI/xAI 的 `reasoning_effort`；Groq 不发；Anthropic/Gemini 沿用各自实现）；`effective_think` 支持 `ChatOpts.remote_think` 覆盖并默认关闭。
- `novel.rs`/`rt.rs`：`ChatOpts` 增加 `remote_think`；新增 `chat_semantic_auto`（仅远程显式开思考，本地保持默认关闭）。
- `n06/n07/n08/n10/n18.rs`：导入记忆、初始化蓝图/计划、章节摘要、逐章素材、账本卡片/行、文笔格式、记忆卡运行等语义调用改用 `chat_semantic_auto`。
- `cast.rs`：`semantic_opts` 为人物表抽取、合并、更新、关系/称呼完善、补全/校验等调用对远程开思考；短调用 `infer_relation_for_call` 保持关闭。
- 验证：`cargo test --offline --workspace` 136 项通过（含厂商字段与 `remote_think` 覆盖单测）；服务已重建重启，模型 PID 1036589 未重启。
