Change: QCK-193
Version: v0.1
Spec-Hash: ba1ea98993f971ab5aa353336978a4dc2119bba9ceea4b24b18594eb1185e825

Change: QCK-193
Version: v0.1

# QCK-193 Design

## 实现与验证
- `crates/saobing-app/src/main.rs`：`dialog_open` 创建前尝试 `parent(&main)` 设 transient 父窗（失败回退无父窗）；建窗隐藏，调用 `place_dialog_over_main` 按主窗口 outer 位置/尺寸居中并用当前显示器边界 clamp，再 show/present/focus。
- 验证：`cargo test --offline --workspace` 182 通过、clippy 无阻断错误；构建并重启控制器与界面服务。
