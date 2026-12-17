Change: QCK-042
Version: v0.1
Spec-Hash: 1ee60d169439fe531e4fddf415e1f3b38bbc3f8d7097f21ce92dc17935982b80

# QCK-042 Design

## REQ-001 实现与验证
- `index.html`：删除大纲页按钮；在 `.nv-detail-bar` 人物表后加入 `data-nvact="blueprint"` 续写蓝图…按钮。
- `app.js`：更新 `nvact:blueprint` 提示说明。

## REQ-002 实现与验证
- `node --check`；`cargo test --offline --workspace`。
