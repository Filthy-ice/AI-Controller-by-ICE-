# QCK-046 · 计划生成去重与细化本卷总章数封顶

## 原始意图与来源
- 2026-12-17 用户要求主动再想缺陷；复查发现细化本卷未按总章数封顶、模型生成计划行可能重复/越界/回填已写章。

## 目标与非目标
- 目标：细化本卷把卷范围截到不超过全书总章数，卷起点已超总章数时明确报错；续排章节计划与按蓝图生成计划时过滤已写章号之前、超过总章数及重复章号的行。
- 非目标：不改总章数/卷说明内容；不删除合法的总章数内计划行。

## 事实与假设
| 标签 | 结论 | 来源 / commit / 环境 / 时间 |
|---|---|---|
| VERIFIED_CODE | `n05.rs::novel_detail_volume` `b = b_raw.min(total_cap)` 且 a>b 报错；`n06.rs::novel_extend_outline` 解析后过滤 `no < n`/`no > total`/重复；`generate_plan_from_blueprint` 过滤 `no <= floor_no`/`no > total`/重复 | n05.rs、n06.rs，2026-12-17 |

## 行为与验收
### REQ-001: 细化本卷封顶
WHEN 卷范围超过全书总章数 THEN 细化目标 SHALL 截止到总章数；WHEN 卷起点超过总章数 THEN SHALL 返回明确错误不调用模型。
### REQ-002: 计划行去重过滤
WHEN 续排或按蓝图生成计划 THEN 小于下一章号、超过总章数或重复章号的行 SHALL 被过滤掉，不落盘。
### REQ-003: 回归
WHEN 验证 THEN `cargo test --offline --workspace` SHALL 通过。

## 未决问题
- 无。
## 允许动作与停止条件
- 本地修改与验证。
## 时间估算
- 约 0.2 小时。
