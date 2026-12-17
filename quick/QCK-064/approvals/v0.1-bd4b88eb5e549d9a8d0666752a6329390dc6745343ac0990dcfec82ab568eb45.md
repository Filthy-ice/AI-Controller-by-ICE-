# QCK-064 · 远程模型输出长度设置与思考预算修复

## 原始意图与来源
- 2026-12-17 用户：用远程模型 D老师 跑测试书完整回归；发现远程返回 finish=length 内容为空；询问是否输出超长、改了什么、要求添加远程模型时提供输出长度设置；并问为什么远程写东西时间长。

## 事实与根因
- 远程模型 D老师 配置 think=medium；OpenAI 兼容请求一直带 reasoning_effort=medium，且忽略调用方显式 `opts.think=false`；思考 token 会占用 `max_tokens` 预算，导致记忆/人物表/文笔等请求 finish=length 且 content 为空。
- 修复：`remote.rs` 新增 `effective_think(rm, opts)`：显式 think=false 时发送 reasoning_effort=none；显式 true 或 None 时按模型配置档位；按思考档位给 max_tokens 预留思考余量（low +4096 / medium +8192 / high +16384），并让 Anthropic/Gemini 也使用同一档位判断。
- 输出长度设置：`RemoteModel.max_out`（默认 16384，兼容旧配置）保存到 remote_models.json；添加远程模型表单新增「最大输出长度」下拉（4K/8K/16K/32K/64K/128K，默认 16K）；远程模型表新增「最大输出」列；OpenAI/Anthropic/Gemini 请求按 max_out 作为输出上限并叠加思考余量。

## 目标与非目标
- 目标：远程模型输出上限可配置；思考预算不吞正文；旧配置默认 16K 正常工作。
- 非目标：不改本地模型；不降低远程思考档位默认值，不改变任务流程的调用次数。

## 事实与假设
| 标签 | 结论 | 来源 / commit / 环境 / 时间 |
|---|---|---|
| VERIFIED_CODE | `remote.rs` 增加 effective_think/think_headroom、RemoteModel.max_out 默认 16384、list_ui 返回 max_out、add 接收 max_out；`lib.rs remote_add` 透传；`app.js/index.html` 表单/表格增加最大输出；单测更新 | remote.rs、lib.rs、app.js、index.html，2026-12-17 |
| VERIFIED_RUNTIME | 用远程模型 D老师 完整导入测试书成功：5 章 → 4 张记忆卡、续写蓝图、30 章计划排到 15 章、5 章场景表、11 人/32+ 关系、称呼补全、文笔格式；耗时 261 秒；模型 PID 1036589 未重启 | 2026-12-17 |
| VERIFIED_CODE | `cargo test --offline --workspace` 131 项通过 | 2026-12-17 |

## 行为与验收
### REQ-001: 思考预算与显式关闭
WHEN 调用方显式 think=false THEN 远程请求 SHALL 关闭思考（reasoning_effort=none）；WHEN 开启思考 THEN 请求 max_tokens SHALL 额外预留思考余量，避免 finish=length 正文为空。
### REQ-002: 输出长度设置
WHEN 添加远程模型 THEN 可选择最大输出长度（4K/8K/16K/32K/64K/128K，默认 16K）；保存后列表显示该值；请求按该上限作为输出预算并叠加思考余量；旧配置缺省按 16K。
### REQ-003: 回归
WHEN 验证 THEN `cargo test --offline --workspace` 通过；用 D老师导入测试书完整流程成功。

## 未决问题
- 无。
## 允许动作与停止条件
- 本地修改与验证；调用用户配置的远程模型做测试书回归。
## 时间估算
- 约 0.5 小时。
