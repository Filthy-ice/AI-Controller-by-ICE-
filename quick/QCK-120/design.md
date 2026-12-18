Change: QCK-120
Version: v0.1
Spec-Hash: a9ae37da361dffcfc2a0a403428d68ec0ccacb47545a4584180f228228ea9545

# QCK-120 Design

## 实现与验证
- `crates/saobing-app/app/app.js`：把 `round` 与 `canRevise` 的声明移到 `probHtml` 映射之前，避免 TDZ 错误导致 `handleNovelAsk` 中断；删除后置重复声明。
- 验证：`cargo test --offline --workspace` 148 passed；`node --check`、OCR rule、构建通过；服务与界面重启完成。
