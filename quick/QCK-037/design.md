Change: QCK-037
Version: v0.1
Spec-Hash: 62220933ea772c2201b6b08e7c8ca4cf0e710e6bb38ffce48099c3268d91d567

# QCK-037 Design

## REQ-001 实现与验证
- `n06.rs`：`NOVEL_BLUEPRINT_TEMPLATE`、`NOVEL_BLUEPRINT_IMPORT_FMT`、`NOVEL_BLUEPRINT_NEW_FMT` 增加「时间跨度」与「时间/阶段/预计章序」；新书空蓝图 fallback 也带时间跨度。
- 单元测试断言导入提示词包含「时间跨度」。

## REQ-002 实现与验证
- `generate_plan_from_blueprint` 硬规则增加时间轴要求（按蓝图时间跨度/年龄、章节跨天/月/年写进事件、不能挤同一天、年龄季节不倒退）。
- `novel_extend_outline` 注入【时间规则】；`n01` 的 `NOVEL_PLAN_FMT` 增加时间推进条目；`n05` 细化本卷（含补问）追加【时间规则】；`n04` 校准规则增加时间核对；`n14` 写章 rules 增加时间推进规则。

## REQ-003 实现与验证
- `node --check crates/saobing-app/app/app.js`；`cargo test --offline --workspace`。
