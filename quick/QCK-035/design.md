Change: QCK-035
Version: v0.1
Spec-Hash: c4f9a90a196c709a7a82a9f774860f57caaf3509665ca2b7702a5c64bc1bb467

# QCK-035 Design

## REQ-001 实现与验证
- `n06.rs` 增加 `NOVEL_BLUEPRINT_TEMPLATE` 固定格式（含家庭/修仙式人物成长、关键阶段例子）。
- `lib.rs`：`ask_blueprint` 传 `tpl`；`novel_detail` 返回 `blueprint_tpl`。
- `app.js`：blueprint 确认弹框用 `<details>` 展示固定格式/例子；「续写蓝图…」编辑框在无内容时预填模板。

## REQ-002 实现与验证
- `_novel_memory_prompt` 在 cont 时加入【原书现状】：原书 N 章已写完、续写从第 N+1 章开始、蓝图只规划 N+1 之后、建议总章数含原书 N 章。
- `generate_plan_from_blueprint` 以 `floor_no = parts.len()`（导入）或 0（新书）生成，章节计划从 floor_no+1 起排。

## REQ-003 实现与验证
- `node --check crates/saobing-app/app/app.js`；`cargo test --offline --workspace`（含原书现状提示词断言）。
