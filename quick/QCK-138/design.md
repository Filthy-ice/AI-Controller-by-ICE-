Change: QCK-138
Version: v0.1
Spec-Hash: 62b2623430ea03973387ca66af31e861b0cc3b5fa1e4853248518215f9c62f7f

# QCK-138 Design

## 实现与验证
- `crates/saobing-core/src/novel/n21.rs`：时间线推进提示改为通用持续/周期状态规则，移除怀孕/成长特例示例。
- 验证：`cargo test --offline --workspace` 157 passed；构建通过；服务与界面已重启。
