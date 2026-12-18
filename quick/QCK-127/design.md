Change: QCK-127
Version: v0.1
Spec-Hash: a05a718e25df2cef66296f06fa76d235cc0be26927fc33d81862f9d19cc66ef5

# QCK-127 Design

## 实现与验证
- `crates/saobing-core/src/novel/n14.rs`：`write_chapter_impl` 增加 `carried_answers`，汇总写前问答与草稿问题回答为 `author_blk`；主提示词、草稿检查上下文、改稿提示词、按场/整章正文 extra、事实复核、验收条目与递归重写均携带；`revise_chapter_draft` 新增作者口径参数；草稿改写时同步更新计划并重载。
- `crates/saobing-core/src/novel/n15.rs`：`novel_fact_audit` 增加作者口径参数并优先于旧状态卡。
- 验证：`cargo test --offline --workspace` 153 passed；`node --check`、OCR rule、构建通过；服务与界面已重启。
