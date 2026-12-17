# QCK-051 · 远程模型属性列与思考强度

## 原始意图与来源
- 2026-12-17 用户：远程模型属性应展示思考强度、显示状态、上下文长度；不要 GiB、端口、引擎、预估显存、装不装得下判定和实测。

## 目标与非目标
- 目标：远程模型独立标签页的表格列改为显示名称 / 模型 ID / 厂商 / 上下文长度 / 思考强度 / 状态 / 接口地址 / 操作；移除硬件/显存/端口/引擎/判定/实测列；添加远程模型表单新增思考强度（自动/关闭/低/中/高），保存到本机配置并在快照列表显示中文档位；远程调用按厂商映射思考强度（OpenAI 兼容 reasoning_effort、Anthropic thinking budget、Gemini thinkingConfig）；添加成功提示不再显示虚拟端口。
- 非目标：不改本地模型表格和运行逻辑；不调用真实外部厂商 API 做在线验证。

## 事实与假设
| 标签 | 结论 | 来源 / commit / 环境 / 时间 |
|---|---|---|
| VERIFIED_CODE | `remote.rs` 新增 `RemoteModel.think`（缺省 auto）、档位归一化/中文名/list_ui 输出、各协议请求体映射；`lib.rs remote_add` 透传 think 并更新提示；`index.html`/`app.js` 远程表列与表单字段调整 | remote.rs、lib.rs、index.html、app.js，2026-12-17 |
| VERIFIED_RUNTIME | 本机 socket 添加 think=high 临时远程模型，snapshot 返回 think=high/think_name=高，删除清理成功；模型 PID 1036589 未重启 | 2026-12-17 |

## 行为与验收
### REQ-001: 远程属性列
WHEN 打开远程模型标签页 THEN 表格 SHALL 展示显示名称、模型 ID、厂商、上下文长度、思考强度、状态、接口地址、操作；SHALL NOT 展示 GiB、端口、引擎、预估显存、判定、实测列。
### REQ-002: 思考强度配置与调用
WHEN 添加远程模型 THEN 可选择思考强度（自动/关闭/低/中/高），保存后显示在列表；WHEN 调用远程模型 THEN 按档位在请求中传递相应思考参数（OpenAI 兼容 reasoning_effort；Anthropic thinking budget；Gemini thinkingConfig）；API Key SHALL 不显示在列表。
### REQ-003: 回归
WHEN 验证 THEN `node --check crates/saobing-app/app/app.js`、`cargo test --offline --workspace` 与本机 socket 添加/列出/删除冒烟 SHALL 通过。

## 未决问题
- 无。
## 允许动作与停止条件
- 本地修改与验证；不调用真实外部厂商 API。
## 时间估算
- 约 0.4 小时。
