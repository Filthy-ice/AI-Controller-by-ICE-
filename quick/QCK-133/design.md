Change: QCK-133
Version: v0.1
Spec-Hash: ffe538e91595d5f0d7753583566b494e7f30efedd4899945da81255771d2c6fd

# QCK-133 Design

## 实现与验证
- `crates/saobing-core/src/novel/n11.rs`：分镜提示要求换场/在场人物变化要交代进出，对白只在在场人物间且切换要有过渡。
- `crates/saobing-core/src/novel/n14.rs`：主写作提示词追加场景转换与对白衔接硬规则；按场提示注入上一场/本场时间地点在场人物与对白连续性规则；草稿检查与改稿默认清单加入跨场/换人/对白突变问题。
- `crates/saobing-core/src/novel/n12.rs`：章内转场核对新增“新出现人物缺进出线索”检查。
- 验证：`cargo test --offline --workspace` 155 passed；OCR rule、构建通过；服务与界面已重启。
