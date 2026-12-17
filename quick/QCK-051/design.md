Change: QCK-051
Version: v0.1
Spec-Hash: 1218a5b3aca70294e285ef045921f8dbfd6859f89975184ce9da4789a70e5d90

# QCK-051 Design

## REQ-001/002 实现与验证
- `crates/saobing-core/src/remote.rs`：`RemoteModel` 新增 `think`（默认 auto，兼容旧配置）；`normalize_think`/`think_name` 提供 auto/off/low/medium/high 与中文名；`list_ui` 返回 think/think_name；`add` 接收并归一化 think；`chat_openai` 传 `reasoning_effort`（off→none），`chat_anthropic` 传 `thinking` + budget（按 max_tokens 收敛并置 temperature=1），`chat_gemini` 传 `thinkingConfig.thinkingBudget`；补单测验证 reasoning_effort 与档位归一化。
- `crates/saobing-app/src/lib.rs`：`remote_add` 透传 think；成功提示改为厂商+思考强度，不再提虚拟端口。
- `crates/saobing-app/app/index.html`/`app.js`：远程表头改为显示名称/模型 ID/厂商/上下文长度/思考强度/状态/接口地址/操作；行渲染对应字段；添加远程模型表单增加思考强度下拉。

## REQ-003 实现与验证
- `node --check crates/saobing-app/app/app.js`；`cargo test --offline --workspace`（130 项）；本机 socket 添加 think=high 临时远程模型、snapshot 校验、删除清理；模型 PID 1036589 未重启。
