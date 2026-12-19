Change: QCK-212
Version: v0.1
Spec-Hash: d3d0a4363e8aded400c802cff98ae4d247df0630bd7f885fd952c14f55e143c9

# QCK-212 · Design

## REQ-001 实现与验证
- `n14.rs`：草稿审阅循环新增 `draft_check_hint`，初始为传入 `hint`；作者回答后把「上一轮问题＋作者确认口径」追加进复核要求块，不再追加到容易截断的 `draft_ctx`；计划回写成功后再把最新计划追加进复核要求块；`check_chapter_draft` 改用 `draft_check_hint`。
- `n14/draft.rs`：`check_chapter_draft` 提示明确上一轮已按口径改好的旧问题不得重复列出，仍有残留时按当前草稿实际剩余问题描述；独立列出含作者确认口径的修改要求块。
- 验证：`cargo test --offline --workspace` 全通过；构建重启服务与界面。
