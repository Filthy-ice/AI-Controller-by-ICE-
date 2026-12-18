Change: QCK-134
Version: v0.1
Spec-Hash: 3350750537364ba2eb7de8504490b25635e816e0ea9ebbb69ef8fc7fcacd1e67

# QCK-134 Design

## 实现与验证
- `crates/saobing-core/src/novel/n21.rs`：新增 `parse_timeline_advance`、`apply_chapter_advance`；提取提示要求第一行输出时间推进及现实时间换算规则，解析后用推进天数校正实际/跳转节点日期，保留回忆/闪前不动。
- 验证：`cargo test --offline --workspace` 156 passed；OCR rule、构建通过；服务与界面已重启。
