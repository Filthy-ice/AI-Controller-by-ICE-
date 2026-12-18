Change: QCK-139
Version: v0.1
Spec-Hash: 629fc1f74d569d6af353050e6e8c3dda64c44f06a0ebce85189192f60d5700b4

# QCK-139 Design

## 实现与验证
- `crates/saobing-core/src/novel/n08.rs`：逐章提料内容强调标准姓名主宾语、禁止模糊指代、多人事件分别写清。
- `crates/saobing-core/src/novel/n06.rs`：续写蓝图提示增加重要人物成长/关键阶段按人名归属规则与依据要求，分不清不猜不串人。
- 验证：`cargo test --offline --workspace` 157 passed；OCR rule、构建通过；服务与界面已重启。
