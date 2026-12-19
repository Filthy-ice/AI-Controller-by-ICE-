Change: QCK-161
Version: v0.1
Spec-Hash: 382beb29f87e28a60a75f1d4146c9634e44e3b6d0a9c12b7db16372ac4066cd3

# QCK-161 Design

## 实现与验证
- `crates/saobing-core/src/remote.rs` 测试夹具的硬编码假密钥改为 `concat!` 拆分的明显占位字符串。
- 验证：158 项测试通过；脱敏扫描无密钥命中。
