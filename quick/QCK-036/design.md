Change: QCK-036
Version: v0.1
Spec-Hash: fc87c19eb0afdbfda9beb23f39db3a3a88005a2c781764892c94fc636c6db3de

# QCK-036 Design

## REQ-001 实现与验证
- `n06.rs::novel_blueprint_block` 与 `generate_plan_from_blueprint` 提示词明确「作者可能按固定格式或随手写自由文本，先按语义理解，不得因格式不工整而拒绝、遗漏或改变走向」。
- `app.js` 蓝图编辑框标签注明可按格式或随手写自由文本。

## REQ-002 实现与验证
- `node --check crates/saobing-app/app/app.js`；`cargo test --offline --workspace`。
