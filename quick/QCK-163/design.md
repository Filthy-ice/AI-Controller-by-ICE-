Change: QCK-163
Version: v0.1
Spec-Hash: cc08311d04be6ec45b554b83a52e20518a89a6c8f6677f38e26ef344cda396c9

# QCK-163 Design

## 实现与验证
- `novel/n05.rs` 拆为 tools/volume/volume_apply/plan_rows/outline/plan_clean 子模块并重导出公开 API。
- 验证：`cargo test --offline --workspace` 158 通过；构建重启后测试专用书 novel_detail/plan_health 回归 PASS。
