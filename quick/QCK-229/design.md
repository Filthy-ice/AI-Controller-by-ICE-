Change: QCK-229
Version: v0.1
Spec-Hash: 44ff83fc3a6dd2ecc06bb59831937ad4e0a2cf7898b041c90afbee3ae1656a00

# QCK-229 · Design

## REQ-001 实现与验证
- `app.js`：草稿弹框左侧 `<textarea id="draft_edit">` 直接填入 `${esc(pl.draft || '')}`，移除隐藏 `#draft_seed` 依赖。
- 验证：`node --check` 与 `cargo test --offline --workspace` 185 通过；重启界面。
