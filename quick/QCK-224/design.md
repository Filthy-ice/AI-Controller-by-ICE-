Change: QCK-224
Version: v0.1
Spec-Hash: 963b546c7c71a59f2180e154338627452e9419e7912271ab4ef7a36e0819b6ce

# QCK-224 · Design

## REQ-001 实现与验证
- `app.js`：草稿二轮有剩余问题时仅保留取消、按我选的改完并写正文、按最优解重写并写正文三按钮；去掉带问题二轮的确认草稿按钮；更新提示文案。
- 验证：`node --check` 与 `cargo test --offline --workspace` 通过；界面重启。
