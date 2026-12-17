# QCK-052 · 远程厂商默认地址、拉取模型列表与厂商Logo

## 原始意图与来源
- 2026-12-17 用户：选厂商后接口默认地址要显示且可以修改；厂商模型 ID 做成下拉，从厂商远程接口自动获取当前可用模型 ID；远程模型表格的厂商列直接显示厂商 Logo，不显示厂商名（一个厂商一个 Logo）。

## 目标与非目标
- 目标：添加远程模型弹框选择厂商时自动填充接口默认地址并允许编辑；填写 API Key 后自动尝试（也可点按钮）调用后端从厂商接口拉取可用模型列表并填充模型 ID 下拉，保留手动填写兜底；后端支持 OpenAI 兼容 `/models`、Anthropic `/v1/models`、Gemini `/v1beta/models` 拉取；远程表厂商列只显示各厂商 Logo（悬停提示厂商名）。
- 非目标：不调用真实付费外部接口做验证；不改远程聊天协议和已有模型配置格式。

## 事实与假设
| 标签 | 结论 | 来源 / commit / 环境 / 时间 |
|---|---|---|
| VERIFIED_CODE | `remote.rs` 抽出通用 curl GET/POST 请求并新增 `fetch_models`（按协议解析模型列表）；`lib.rs` 增加 `remote_fetch_models` 调度；`dialog.js` 新增 `remote_model` 内置脚本（厂商切换填充默认地址、自动/按钮拉取模型下拉、竞态保护）与表单收集；`app.js` 新增厂商 Logo 映射与自定义添加远程模型弹框，表格厂商列仅渲染 Logo；`style.css` 增加行内布局/Logo 样式 | remote.rs、lib.rs、dialog.js、app.js、index.html、style.css，2026-12-17 |
| VERIFIED_CODE | 单测 `fetch_models_openai_mock` 通过本地 mock HTTP 校验 GET `/v1/models` 与 Bearer 头并解析模型列表；`cargo test --offline --workspace` 131 项通过 | 2026-12-17 |
| VERIFIED_RUNTIME | 本机 socket 调 `remote_fetch_models` 对本地 mock 服务返回 2 个模型（mock-alpha/mock-beta）；snapshot 厂商列表含默认地址；模型 PID 1036589 未重启 | 2026-12-17 |

## 行为与验收
### REQ-001: 厂商默认地址显示与可改
WHEN 在添加远程模型弹框选择厂商 THEN 接口地址输入框 SHALL 自动填入该厂商默认地址并可直接修改；WHEN 切换厂商 THEN 接口地址更新为新厂商默认地址且已获取的模型下拉清空。
### REQ-002: 模型 ID 远程下拉
WHEN 填写 API Key 或点击「获取模型列表」THEN 系统 SHALL 从当前厂商/接口地址拉取当前可用模型并填充模型 ID 下拉；获取失败 SHALL 显示原因并允许手动填写模型 ID；保存时下拉选择优先，手动填写非空则以手动为准。
### REQ-003: 厂商Logo
WHEN 显示远程模型表格 THEN 厂商列 SHALL 只显示对应厂商 Logo（不显示厂商文字），悬停 SHALL 显示厂商名；未知厂商使用通用 Logo。
### REQ-004: 回归
WHEN 验证 THEN `node --check`（app.js/dialog.js）、`cargo test --offline --workspace`、本地 mock 拉取模型列表冒烟 SHALL 通过。

## 未决问题
- 无。
## 允许动作与停止条件
- 本地修改与验证；不调用真实外部厂商 API。
## 时间估算
- 约 0.5 小时。
