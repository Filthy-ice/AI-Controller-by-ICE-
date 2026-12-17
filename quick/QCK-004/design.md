Change: QCK-004
Version: v0.1
Spec-Hash: f97c8bc4127011d1575e842ea5cddf1077b3c452f43c8f1005849e8e35c21500

# QCK-004 Design

## REQ-001 实现与验证
- `crates/saobing-app/src/main.rs` `dialog_open`：`WebviewWindowBuilder` 链上加 `.always_on_top(true)`；建窗成功后调用 `w.set_focus()`。
- 验证：`cargo test --offline --workspace` + 实机把弹框放在 Qoder 上点击输入框确认焦点留在弹框。

## REQ-002 实现与验证
- 仅加置顶与聚焦，不改其它弹框行为；`cargo test --offline --workspace` 回归。
