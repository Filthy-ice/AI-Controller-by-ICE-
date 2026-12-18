Change: QCK-114
Version: v0.1
Spec-Hash: a3144f7a36d142b0da88acc423f2d9a699756f9506d5de799b03228201bf7c9f

# QCK-114 Design

## 实现与验证
- `crates/saobing-app/app/app.js`：草稿 textarea 补 `rows="18"`；`handleNovelAsk` 把 `novel_job_answer` 和冷却设置移入 `try` 内、释放 `nvAsking` 之前，避免同一待答项被重复处理。
- `crates/saobing-app/app/style.css`：`.draft-split`、`.draft-left`、`.draft-right`、`.draft-probs`、`#draft_edit` 增加明确 `height: calc(100vh - …)` 与 `min-height`，保证 WebKitGTK 嵌套 flex 下左栏草稿始终可见可滚动。
- `crates/saobing-core/src/novel/n14.rs`：每轮弹窗前后记录草稿审阅字数/问题数/轮次到任务日志。
- 验证：`cargo test --offline --workspace` 147 passed；构建、JS 语法检查、OCR rule 通过；服务与界面重启完成。
