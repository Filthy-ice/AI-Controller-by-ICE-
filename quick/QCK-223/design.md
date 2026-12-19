Change: QCK-223
Version: v0.1
Spec-Hash: b077ef11c69b21ccd1d6b574c11ca0980baed0ba45746b031d2b9ac17f4ae925

# QCK-223 · Design

## REQ-001 实现与验证
- `app.js`：草稿弹框第二轮也渲染每条问题的候选口径和自写输入；按钮增加「按我选的改完并写正文」和「按最优解重写并写正文」，均触发 draft_revise/draft_revise_opt；更新提示文案。
- `dialog.js`：新增 `draft_revise_opt` 收集分支，返回 action=revise、answers=[]，让后端走无口径最优解；draft_revise 正常收集所选答案。
- `n14.rs`：第二轮修改后继续 `break cur` 自动进入正文，日志改为“按本轮回答/最优方式改完，自动确认并直接写正文”。
- 验证：`cargo test --offline --workspace` 185 通过；界面重启。
