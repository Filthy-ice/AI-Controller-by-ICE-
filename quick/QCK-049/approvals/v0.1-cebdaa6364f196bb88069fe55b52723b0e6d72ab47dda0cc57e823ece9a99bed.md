# QCK-049 · 添加模型支持远程厂商（OpenAI/Anthropic/Gemini等）

## 原始意图与来源
- 2026-12-17 用户：软件不只能本地模型，也可用远程模型；像 Qoder 一样，添加模型时可以选择厂商。

## 目标与非目标
- 目标：模型服务页「添加模型」先选本地 GGUF / 远程模型；远程可选厂商（OpenAI、Anthropic Claude、Google Gemini、DeepSeek、阿里云百炼/通义千问、月之暗面 Kimi、智谱 GLM、MiniMax、硅基流动、OpenRouter、xAI、Groq、自定义 OpenAI 兼容），填模型 ID/API Key/可选 Base URL/显示名/ctx；配置保存在本机配置目录；远程模型以虚拟端口 59000+ 出现在写章模型下拉和「在跑服务」，请求按协议（OpenAI 兼容/Anthropic/Gemini）走系统 curl 发送并解析回复；可删除远程模型；不占本地显存，不显示本地停止/日志按钮。
- 非目标：不再本轮实现账号 OAuth 登录或厂商模型自动拉取；不把 API Key 显示到界面列表/日志；不改本地 llama 服务起停。

## 事实与假设
| 标签 | 结论 | 来源 / commit / 环境 / 时间 |
|---|---|---|
| VERIFIED_CODE | 新增 `remote.rs`：配置读写 `remote_models.json`、厂商列表、远程模型 CRUD、虚拟端口分配、curl HTTPS 调用 OpenAI 兼容/Anthropic/Gemini 协议；`novel.rs::chat_opt`/`srv_info` 按虚拟端口路由；`srv.rs::server_status` 追加远程服务行、`stop` 提示远程无需停止；`lib.rs` snapshot/novel_view/dispatch 增加远程字段与 `remote_add`/`remote_remove`；`app.js/index.html/style.css` 添加模型来源选择、厂商表单、远程模型列表/删除、写章下拉别名和在跑服务远程标记 | remote.rs、novel.rs、srv.rs、lib.rs、app.js、index.html、style.css，2026-12-17 |
| VERIFIED_CODE | 单测 `remote_chat_openai_mock`：本地 mock HTTP 返回 OpenAI JSON，经 curl 调用解析成功；`cargo test --offline --workspace` 129 项通过 | 2026-12-17 |
| VERIFIED_RUNTIME | 本机 socket 冒烟：`remote_add` 自定义模型成功分配虚拟端口 59000，snapshot 的 remote_models/services（engine=remote）均可见，`remote_remove` 删除成功 | 2026-12-17 |

## 行为与验收
### REQ-001: 添加模型选择厂商
WHEN 点击添加模型 THEN 可选择本地模型（GGUF）或远程模型；WHEN 选远程模型 THEN 可选厂商、填模型 ID/API Key/可选 Base URL/显示名/ctx，保存后生成唯一虚拟端口配置。
### REQ-002: 远程模型接入调用
WHEN 选择远程模型运行小说/写作/整理等模型任务 THEN 系统 SHALL 按厂商协议通过 curl 发送请求并解析回答（OpenAI 兼容/Anthropic/Gemini）；远程模型 SHALL 出现在写章模型下拉与在跑服务列表，并可在模型页远程列表删除；API Key SHALL 不出现在列表显示。
### REQ-003: 回归
WHEN 验证 THEN `node --check crates/saobing-app/app/app.js` 与 `cargo test --offline --workspace` SHALL 通过，mock 远程调用成功。

## 未决问题
- 无。
## 允许动作与停止条件
- 本地修改与验证；不调用真实外部厂商 API（本轮用本地 mock 验证协议）。
## 时间估算
- 约 0.8 小时。
