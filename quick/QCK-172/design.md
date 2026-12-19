Change: QCK-172
Version: v0.1
Spec-Hash: 97e3b5996f30ce82bedb6c17f7d6a20a37c08a64cf81c5aa8a8353821ea0f4df

# QCK-172 Design

## 实现与验证
- 新增 `novel/n06/plan_state.rs`：`PlanTempCards::from_book` 读正式四张卡到内存；`update_plan_temp_cards` 让模型根据一批计划更新四张临时卡副本并校验完整段落，输出截断/缺段带原因重试，失败保持旧副本不变。
- `novel_extend_outline.rs`：续排前按 10 行分块滚动已有未写计划行建立临时副本；每批生成并审计后用 `update_plan_temp_cards` 滚动更新副本再排下一批；把临时状态/摘要/故事线/其他注入批次提示词和连续性审查；删除前文计划 18,000 字截断，改为全量前文计划；正式记忆卡只读不改。
- `plan_chunk.rs`：新增 `novel_plan_temp_cleanup` 清理 `_章节计划续排.json` 及可能的临时记忆卡文件；续排完成与导入成功路径调用。
- 验证：`cargo test --offline --workspace` 173 通过（含清理单测）；`cargo clippy` 无阻断错误；服务重启后 8083/8089 保持运行。
