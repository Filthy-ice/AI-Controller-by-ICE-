Change: QCK-117
Version: v0.1
Spec-Hash: d4ef25ad44d766d329b78821980a9208a83b6b96dbac79b5ee84ab2800f5e1a5

# QCK-117 Design

## 实现与验证
- `crates/saobing-app/app/app.js`：草稿弹窗根据 `hasProbs` 决定按钮：有问题时只给「取消本章」和主按钮「按我选的改一遍草稿」（`draft_revise`）；无问题时给「取消本章」和「确认草稿，写正文」（`draft_use`）；同步更新提示文案。
- 验证：`cargo test --offline --workspace` 148 passed；`node --check`、OCR rule、构建通过；服务与界面重启完成。
