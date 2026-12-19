Change: QCK-157
Version: v0.1
Spec-Hash: 1d10791486e3d8cd6382f270799e22f155cf3a66a2783460abfdcf55d2d5da48

# QCK-157 Design

## 实现与验证
- 新增 `crates/saobing-core/src/novel/common.rs`：统一提供 19 个纯工具函数；`novel.rs` 声明 `pub mod common; pub use common::*;`；各 `nXX.rs` 删除完全等价或语义等价的重复实现。
- 修复 clippy 阻断：`style.rs` 删除未使用且包含 Rust regex 不支持的 look-behind 的 `sent_re`；`n21.rs` 删除恒真条件。
- 大文件领域拆分、rustfmt 全仓统一、剩余 clippy 警告清理列为后续阶段。
- 验证：`cargo test --offline --workspace` 158 通过；`cargo clippy --offline --workspace --all-targets` 无阻断 error；OCR、脱敏扫描、SDD validate 通过。
