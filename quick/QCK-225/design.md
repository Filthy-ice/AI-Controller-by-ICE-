Change: QCK-225
Version: v0.1
Spec-Hash: 1e75ff276138885ab106ef3e085c9d95aca8a79afe035be9217f8699cc11bbd9

# QCK-225 · Design

## REQ-001 实现与验证
- `n14.rs`：草稿回答分支改稿后直接 `break cur`，删除 `round += 1; continue;` 第二轮复查；日志改为按本轮回答修改一次直接写正文。
- `app.js`：草稿弹框只保留单轮 UI：有问题时按钮「取消本章」「按我选的改完并写正文」，没问题时「取消本章」「确认草稿，写正文」；移除第二轮按钮分支和最优解按钮。
- `dialog.js`：移除仅第二轮使用的 `draft_revise_opt` 分支。
- 验证：`cargo test --offline --workspace` 185 通过；界面重启。
