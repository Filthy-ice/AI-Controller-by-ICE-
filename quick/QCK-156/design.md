Change: QCK-156
Version: v0.1
Spec-Hash: b44e3b491d363a5a8ee40d0ad5667d8fa58f1cd68d9a8ed3833e717991dc355f

# QCK-156 Design

## 实现与验证
- `lib.rs`：`save_plan`、`card_write` 的「大纲」改为备份后调用 `novel_outline_write` 拆分写回；`plan_text_save`/`plan_full_save`/`save_plan`/大纲卡写后调用 `with_plan_timeline`；`plan_put_line` 调用 `with_plan_timeline_one`。
- `n14.rs`：`revise_chapter_draft` 明确以当前草稿为底稿只做最小修改，禁止按旧蓝图/旧计划/旧分场表重生成；草稿回答回写计划后把最新计划附加进 `draft_hint`（保留已有回答块）并同步追加进 `author_blk`。
- 验证：`cargo test --offline --workspace` 158 通过；OCR rule、JS 语法检查通过。
