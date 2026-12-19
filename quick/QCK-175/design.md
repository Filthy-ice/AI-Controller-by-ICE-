Change: QCK-175
Version: v0.1
Spec-Hash: a8f10a071029b02a2f70121b419ab19f7ee5d9fb096a6e0f9c6fdf8284051e0d

# QCK-175 Design

## 实现与验证
- `novel_extend_outline.rs`：批次结束章改为 `min(当前卷.end, n+9)` 再受总章数约束；提示词的卷范围块显示整卷范围 + 本批在卷内的第几章到第几章，明确本卷后续批次会继续、不要越过本批范围；第一批预算也按同一 chunk 上限计算。
- 连贯性机制：每批复用当前卷说明 + 本卷已排前文锚点 + 滚动临时记忆卡副本（每批后模型更新）；每批连续性审查 + 蓝图硬约束审查；新卷不喂上一卷详细计划。
- `novel_archive_path.rs`：首批裁剪到当前卷且不超过卷内本批上限，提示词说明卷内每批最多 10 章、后续按批继续。
- 验证：`cargo test --offline --workspace` 175 通过；`cargo clippy` 无阻断错误；服务与界面已重启，8083/8089 保持运行。
