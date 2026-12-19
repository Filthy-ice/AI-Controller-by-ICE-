Change: QCK-221
Version: v0.1
Spec-Hash: 1ca9374d71790b30d68fefa8e98f7f9f971149873c510bcb14595477ef9757d3

# QCK-221 · Design

## REQ-001 实现与验证
- `app.js`：`k === 'revise'` 弹框移除候选口径单选项和自写输入框，仅展示问题列表，按钮改为「让模型按最优解重写」。
- `n16/novel_revise_problems.rs`：无显式口径时兜底改为“按最优方式解决这一条（优先与人物状态、上下文和作者已确认口径一致，不引入新矛盾）”；`novel_revise_hint` 末尾追加最后一句要求逐条以最优方式解决全部问题；更新单测。
- 验证：`cargo test --offline --workspace` 184 通过；重启界面。
