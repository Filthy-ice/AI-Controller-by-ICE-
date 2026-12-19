# QCK-233 · 改后复核弹窗恢复按改后草稿写正文与取消按钮

## 原始意图与来源
- 2026-12-20 用户要求：改后复核（草稿第 2 轮）弹窗不要只剩一颗「让模型按最优解写正文」，恢复之前的「按改后的草稿写正文」和「取消」两颗按钮。

## 目标与非目标
- 目标：草稿第 2 轮（round>=1）复核弹窗提供「取消本章」与「按改后的草稿写正文」两颗按钮；后者把作者编辑后的草稿以 action=use 交回后端直接写正文，取消则终止本章不落盘；移除唯一最优解按钮及其已无入口的 collect 特例（draft_revise_opt）。
- 非目标：不改后端第 2 轮 use/revise 处理逻辑；不改第 1 轮（round0）草稿弹窗的标题/提示/按钮；不改校验问答弹窗；不改后端 cancel 路径。

## 事实与假设
| 标签 | 结论 | 来源 / commit / 环境 / 时间 |
|---|---|---|
| VERIFIED_CODE | 草稿弹窗 round>=1 分支当前只渲染一颗「让模型按最优解写正文」（collectKind: draft_revise_opt），round0 两分支均含「取消本章」。 | `crates/saobing-app/app/app.js:2633-2646`，commit b532446，2026-12-20 |
| VERIFIED_CODE | dialog.js collect 中 draft_use/draft_revise/draft_revise_opt 共用分支；draft_revise_opt 特例直接返回 action=revise、answers=[]。 | `crates/saobing-app/app/dialog.js:93-99`，commit b532446，2026-12-20 |
| VERIFIED_CODE | 后端第 2 轮 review：action2=="revise" 按最优解重写草稿再写正文；否则（含 "use"）直接确认草稿写正文；edited2 非空且不同则采纳作者手改草稿；cancel 已处理。后端无需改动。 | `crates/saobing-core/src/novel/n14.rs:1448-1500`，commit b532446，2026-12-20 |
| ASSUMPTION | round>=1 弹窗仍渲染剩余问题列表但无单选控件，draft_use 收集时 answers 各条目为 {pick:-1,text:'',keep:false}，action=use 时后端不消费这些答案。 | `crates/saobing-app/app/dialog.js:100-115`，2026-12-20 |

## 行为与验收
### REQ-001: 改后复核弹窗恢复两颗按钮
WHEN 草稿第 2 轮（round>=1）复核弹窗展示 THEN 软件 SHALL 提供「取消本章」与「按改后的草稿写正文」两颗按钮：点「按改后的草稿写正文」时把 textarea 中作者编辑后的草稿以 action=use 交回后端直接写正文；点「取消本章」或关闭弹窗时走既有 cancel 路径终止本章不落盘；同时 tip 文案不再提"唯一按钮/最优解"；collect 中 draft_revise_opt 特例随入口移除而删除。

## 未决问题
- 无。

## 允许动作与停止条件
- 本地修改、语法检查、离线测试、构建、空闲重启控制器与界面、提交推送。

## 时间估算
- 约 10 分钟。
