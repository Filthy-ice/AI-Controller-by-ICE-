Change: QCK-227
Version: v0.1
Spec-Hash: 97413d260cf973e20022fb736c93db86cdd0f55423ce1face4c17c7b68e6d0c5

# QCK-227 · Design

## REQ-001 实现与验证
- `n14.rs`：交互写章 `ask` 条件增加 `draft_review.is_none()`，不再写前问答；草稿分支重写为显式流程：首次检查无问题直接返回；有问题调 review(round=0) 并按答案改一次、复核；复核无问题直接返回；仍有问题调 review(round=1)，只按最优解改一次并返回；草案始终基于当前 cur，不重新生成。
- `app.js`/`index.html`：移除写作台写前问答勾选项及 ask 参数；草稿第 1 轮显示草稿+问题+答案+「按我选的改一遍草稿」；第 2 轮只显示草稿+剩余问题，只保留一个「让模型按最优解写正文」按钮。
- `dialog.js`：恢复 `draft_revise_opt` 收集分支（返回 action=revise、answers=[]）。
- 验证：`cargo test --offline --workspace` 185 通过；重启界面。
