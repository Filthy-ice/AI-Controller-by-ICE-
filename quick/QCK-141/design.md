Change: QCK-141
Version: v0.1
Spec-Hash: 6c02b256531380da5889a70b36804753dc6991f401b987cd5ffb6f10776208cc

# QCK-141 Design

## 实现与验证
- `crates/saobing-core/src/novel/n14.rs`：草稿检查提示要求写清具体问题并过滤纯人名行；选项提示改为 `人物=xxx｜口径…`、口径 6~40 字具体可执行；`clean_draft_options` 拒绝纯人名/空话并重试；草稿节选 3000→8000 字；补充单测。
- 验证：`cargo test --offline --workspace` 158 passed；OCR rule、构建通过；服务与界面已重启。
