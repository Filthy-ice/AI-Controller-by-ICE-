Change: QCK-140
Version: v0.1
Spec-Hash: 783f8c3d152a3003a3f668765523a00a3c130ef055b04b0ec12d95fcb7783ba9

# QCK-140 Design

## 实现与验证
- `crates/saobing-core/src/novel/n08.rs`：逐章提料要求每重要人物一条“人物线”，单章送料上限提高到 12000 字。
- `crates/saobing-core/src/novel/n06.rs`：导入记忆提示增加人物状态/前情摘要/故事线/蓝图层级的按人名归属硬规则，蓝图优先用人物线。
- `crates/saobing-core/src/cast.rs`：SCAN_PROMPT 增加多人片段 cue/关系 a-b 归属约束。
- 验证：`cargo test --offline --workspace` 157 passed；OCR rule、构建通过；服务与界面已重启。
