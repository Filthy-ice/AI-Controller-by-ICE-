Change: QCK-122
Version: v0.1
Spec-Hash: db514aa5056a72291c0f984c5d0f7b07742857094275230e45a2493867136f23

# QCK-122 Design

## 实现与验证
- `crates/saobing-app/app/app.js`：`canRevise = hasProbs && round < 1`；一轮改完后按钮只留取消和「确认草稿，写正文」，更新提示文案。
- `crates/saobing-core/src/novel/n14.rs`：后端遇到 `action == "revise" && round >= 1` 时按确认处理；`check_chapter_draft` 与 `revise_chapter_draft` 提示词声明作者当前草稿/手动修改优先，分场表仅作补漏参考。
- 验证：`cargo test --offline --workspace` 148 passed；`node --check`、OCR rule、构建通过；服务与界面重启完成。
