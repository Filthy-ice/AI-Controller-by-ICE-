Change: QCK-121
Version: v0.1
Spec-Hash: c59c3563f3b80c6c1d25577c238618415e5eb6d93910e0bc5f2a306a7e775445

# QCK-121 Design

## 实现与验证
- `crates/saobing-app/app/app.js`：草稿弹窗输出空 textarea 和隐藏的 `#draft_seed` 文本容器。
- `crates/saobing-app/app/dialog.js`：innerHTML 后读取 `#draft_seed.textContent` 赋给 `#draft_edit.value` 并移除隐藏节点。
- `crates/saobing-app/app/style.css`：`.draft-left` 固定 `calc(55% - 6px)` 且 `min-width: 260px`，右栏自适应。
- 验证：`cargo test --offline --workspace` 148 passed；`node --check`、OCR rule、构建通过；服务与界面重启完成。
