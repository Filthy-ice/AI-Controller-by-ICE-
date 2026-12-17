Change: QCK-077
Version: v0.1
Spec-Hash: c62bc97f5f9951b3ff8fe392c169e2f370c832679db027ac8121a674ae06384f

# QCK-077 Design

## 实现与验证
- `crates/saobing-core/src/remote.rs`：`effective_think` 只读 `opts.think.unwrap_or(crate::novel::THINK_DEFAULT)`，开启返回 `high`、关闭返回 `off`；OpenAI/Anthropic/Gemini 请求沿用该结果与思考预算预留。
- `crates/saobing-core/src/remote.rs` 测试：`remote_chat_openai_mock` 用旧配置 `think=high` 验证默认调用发 `reasoning_effort:none`，显式 `think: Some(true)` 发 `high`。
- `crates/saobing-app/app/app.js`、`index.html`：远程模型表移除思考/思考强度列和事件，添加远程模型表单移除思考模式/强度，服务与小说模型下拉不再显示思考强度，面板提示改为按调用自动开关。
- `crates/saobing-app/src/lib.rs`：移除 `remote_think_set` 分发与处理函数，添加成功消息不再带思考字段，novel_view 不再带 think_name。
- 验证：`cargo test --offline --workspace` 134 项通过；`node --check crates/saobing-app/app/app.js` 通过；重建重启服务+界面，snapshot 正常，模型 PID 1036589 未重启。
