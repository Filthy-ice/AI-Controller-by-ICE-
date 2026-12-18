Change: QCK-112
Version: v0.1
Spec-Hash: dac974130d422b06e360907a294ee119bc4e6bfc1cf03acf68517439d303d88d

# QCK-112 Design

## 实现与验证
- `crates/saobing-core/src/novel/n14.rs`：新增草稿检查 `check_chapter_draft`/问题解析；初版草稿生成后若有 `draft_review` 回调则进入循环：检查问题→弹窗→用户确认（采用编辑文本）或轻微修改（基于当前文本按问题修改后重新检查并再次弹窗）或取消；确认后才进入 `prose`。
- `crates/saobing-core/src/novel/n12.rs`、`crates/saobing-app/src/lib.rs`：透传 `draft_review` 回调并桥接 `ask_ui("draft")`；双书写章保持无交互自动改稿。
- `crates/saobing-app/src/progress.rs`：`wait` 阶段不记录耗时，避免用户检查时间污染权重。
- `crates/saobing-app/app/app.js`、`dialog.js`、`style.css`：草稿审阅弹框展示可编辑草稿和问题列表，按钮「轻微修改草稿」「确认草稿，写正文」「取消本章」并回传 `{action,draft}`。
- 验证：`cargo test --offline --workspace` 146 passed；`cargo build --offline --workspace` 通过；OCR rule 已审；JS 语法检查通过；服务与界面重启完成。
