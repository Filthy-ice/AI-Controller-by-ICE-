# QCK-077 · 远程模型思考跟随每次调用参数

## 原始意图与来源
- 2026-12-17 用户：远程模型写不了小说还是因为思考问题；本地模型写小说时思考时开时关（写正文时基本是关的）；远程模型不用单独给思考开关，按软件本身每次调用传的 think 参数自动开关即可。

## 目标与非目标
- 目标：远程模型请求的思考开关与本地模型一致，只看本次调用 `ChatOpts.think`（未传时按 `THINK_DEFAULT=false` 默认关；显式开启才思考）；移除远程模型列表的思考开关/思考强度列、添加表单的思考模式/强度项及对应设置入口；远程模型列表提示说明思考由软件按调用自动开关；保留旧配置字段兼容但不参与请求决策。
- 非目标：不改本地模型调用参数与采样；不调用真实远程模型花费 token；不改远程模型其他配置（上下文/最大输出/API Key/状态）。

## 事实与假设
| 标签 | 结论 | 来源 / commit / 环境 / 时间 |
|---|---|---|
| VERIFIED_CODE | 本地 `novel::chat_payload` 用 `opts.think.unwrap_or(THINK_DEFAULT)`，`THINK_DEFAULT=false`；写正文传 `Some(false)`/`None`，规划类调用显式传 `Some(true)`。| crates/saobing-core/src/novel.rs、n04/n05/n06/n14，2026-12-17 |
| VERIFIED_CODE | `remote::effective_think` 改为按 `opts.think.unwrap_or(THINK_DEFAULT)` 返回 off/high，不再读取模型级 `think`；OpenAI mock 验证默认 `reasoning_effort=none`、显式 `Some(true)` 时 `high`（即使配置里旧 think=high）。| crates/saobing-core/src/remote.rs，2026-12-17 |
| VERIFIED_CODE | 远程模型列表删除思考/思考强度列与事件，添加远程模型表单删除思考模式/强度并移除 `remote_think_set` 分发；服务/小说下拉不再显示思考强度；远程模型面板提示思考由软件按调用自动开关。| app.js、index.html、saobing-app/src/lib.rs，2026-12-17 |
| VERIFIED_RUNTIME | `cargo test --offline --workspace` 134 项通过；`node --check` 通过；服务重启后 snapshot 正常、模型 PID 1036589 未重启。| 2026-12-17 |

## 行为与验收
### REQ-001: 远程思考跟随调用参数
WHEN 远程模型收到一次聊天调用 THEN 系统 SHALL 仅按本次 `ChatOpts.think` 决定思考：`Some(true)` 开启高思考并预留思考预算，`Some(false)` 或未传（默认 false）关闭思考（OpenAI `reasoning_effort=none`，Anthropic/Gemini 关闭思考）；模型配置里的旧 `think/think_level` SHALL NOT 覆盖调用参数。
### REQ-002: 界面移除远程思考设置
WHEN 查看远程模型列表或添加远程模型 THEN 界面 SHALL 不再提供思考开关/思考强度设置，列表 SHALL 提示思考由软件按每次调用自动开关（写正文默认关）；相关设置入口 SHALL 不再暴露。
### REQ-003: 回归与兼容
WHEN 验证 THEN `cargo test --offline --workspace`、`node --check`、服务重启冒烟 SHALL 通过；旧远程配置中的 think 字段 SHALL 保持可读取且不导致加载失败。

## 未决问题
- 无。

## 允许动作与停止条件
- 本地修改、测试、重建重启服务与界面；不调用真实远程模型。
## 时间估算
- 约 20 分钟。
