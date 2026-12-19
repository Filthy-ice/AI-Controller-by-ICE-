Change: QCK-191
Version: v0.1
Spec-Hash: df38521aa56170cbcf2166a84f879706b98defce57e103c0accbe8a43a4f3b36

Change: QCK-191
Version: v0.1

# QCK-191 Design

## 实现与验证
- `cast/relation_audit.rs`：角色复核规则改为按说话人/听话人/第三人解析称谓指代，移除情趣叫法预设；验证 `cargo test --offline --workspace` 182 通过、clippy、构建与重启服务。
