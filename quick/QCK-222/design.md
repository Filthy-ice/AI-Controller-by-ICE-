Change: QCK-222
Version: v0.1
Spec-Hash: 3281f98a15bf3b0f61608b99c36b91781e1dd0b7c510dbdd87dcf7991acee45e

# QCK-222 · Design

## REQ-001 实现与验证
- `app.js`：`revise` 弹框恢复每条问题的候选修改口径单选项、自写输入框和「按我答的整章重写」按钮。
- `n16/novel_revise_problems.rs`：新增 `novel_revise_qa_records` 生成可累积的“问题+作者回答”记录；无作答时兜底最优口径；新增单测。
- `n14.rs`：正文校验回答追加到 `next_author` 后再递归整章重写，`author_blk` 在整个写作流程累积，传给草稿重写、正文、事实复核和再次验收。
- 验证：`cargo test --offline --workspace` 通过。

## REQ-002 实现与验证
- `app.js`：草稿第二轮按钮文案改为「让模型按最优解重写并写正文」。
- `n14.rs`：确认递归重写沿用 `draft_seed=Some(&draft_full)` 与草稿二轮修改后直接 `break cur` 写正文，不重新调用 `make_chapter_draft`。
