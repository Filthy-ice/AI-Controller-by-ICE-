Change: QCK-213
Version: v0.1
Spec-Hash: 681f551dee792aad166d13be4d31c8e64b5d0f0a0f8c09b30627217b9146d00c

# QCK-213 · Design

## REQ-001 实现与验证
- `n14.rs`：草稿审阅循环移除 `round >= 1` 强制转 use 的上限，允许每轮用户点继续修改。
- `n14/draft.rs`：无修改口径时改为“按最优方式解决本条（优先与上下文、人物状态和作者已确认口径一致，不引入新矛盾）”；`draft_issue_prompt` 末尾和 `revise_chapter_draft` 提示末尾追加“最后一句”要求逐一按最优、最稳妥且不破坏已确认内容的方式解决问题。
- `app.js`：第二轮及以后显示剩余问题、增加「按最优方式再改一遍草稿」主按钮和「确认草稿，写正文」按钮；提示文案更新。
- 验证：`cargo test --offline --workspace` 通过；构建重启服务与界面。
