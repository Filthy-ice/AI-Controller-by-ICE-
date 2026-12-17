Change: QCK-044
Version: v0.1
Spec-Hash: 79363b6e7316a853c760a534bed9717b60f824c1429f6b09f479488134d03fb0

# QCK-044 Design

## REQ-001 实现与验证
- `lib.rs`：恢复 `ask_blueprint` 调用 `ask_ui("blueprint")`，create/import 传 `Some(&bp_cb)`。
- `app.js`：`handleNovelAsk` blueprint 弹框新增「跳过」按钮 value `'skip'`；返回 `{text: draft}`；更新新书/导入想法标签和 BTN_META 说明。
- `n06.rs` 已有逻辑照旧：草稿/编辑稿保存后续生成计划；取消清理半成品。

## REQ-002 实现与验证
- `node --check`；`cargo test --offline --workspace`。
