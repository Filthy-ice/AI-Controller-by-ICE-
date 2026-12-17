Change: QCK-049
Version: v0.1
Spec-Hash: cebdaa6364f196bb88069fe55b52723b0e6d72ab47dda0cc57e823ece9a99bed

# QCK-049 Design

## REQ-001/002 实现与验证
- `crates/saobing-core/src/remote.rs`：`RemoteModel` 配置（id/provider/protocol/base_url/model/api_key/ctx/port）存 `config_dir/remote_models.json`；`providers()` 内置厂商列表与默认 Base/协议；`add/remove/list_ui/find_by_port`；分配 59000–59999 虚拟端口；`chat()` 使用系统 curl（临时 0600 配置/请求体文件，不把 key 放命令行）分别调用 OpenAI 兼容 `/chat/completions`、Anthropic `/v1/messages`、Gemini `generateContent`。
- `novel.rs`：`chat_opt` 和 `srv_info` 先按端口查远程模型；`srv.rs`：`server_status` 追加远程服务行（engine=remote），`stop` 对远程返回无需停止提示。
- `lib.rs`：snapshot 返回 `remote_models/remote_providers`，novel_view 服务带 alias/engine，dispatch 新增 `remote_add/remote_remove`。
- `app.js/index.html/style.css`：添加模型弹框先选来源；远程表单含厂商/模型/接口地址/API Key/显示名/ctx；刷新模型页渲染远程模型列表与删除按钮；写章下拉显示厂商别名；在跑服务远程项只显示「远程」徽章。

## REQ-003 实现与验证
- `cargo test --offline --workspace`（129 项，含 mock 远程 OpenAI 调用测试）；`node --check`；本机 socket 添加/列出/删除冒烟通过。
