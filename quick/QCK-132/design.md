Change: QCK-132
Version: v0.1
Spec-Hash: 3f2a47de65b44add4351877dfa2e5c2870f9d86030d814deab434a75c5590169

# QCK-132 Design

## 实现与验证
- `crates/saobing-core/src/novel/n21.rs`：status 增加 preview（闪前/序章）解析与标记；当前故事时间与单调校验排除 preview；提示词要求序章/闪前标【闪前】且不改主线当前时间；补充单测。
- `crates/saobing-app/app/app.js`、`style.css`：表格/图徽章显示闪前/序章，图节点样式区分。
- 验证：`cargo test --offline --workspace` 155 passed；`node --check`、OCR rule、构建通过；服务与界面已重启。
