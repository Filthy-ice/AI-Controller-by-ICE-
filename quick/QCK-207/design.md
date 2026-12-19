Change: QCK-207
Version: v0.1
Spec-Hash: e999152b60befb888af581acd2514e1a72fd61d266f1ce95fe3a5fbf04659105

# QCK-207 · Design

## REQ-001 实现与验证
- `index.html`：在「写计划全文…」旁新增只读按钮「看计划文本…」。
- `app.js`：`onNvPlanAct('view')` 使用 `nvDetail.plan.plan`（缺失时回退 `plan.txt`/`outline_txt`）以纯文本 `<pre>` 只读弹框展示；归档只读集合加入 `view`。
- `style.css`：增加 `.plan-text-view` 行高与换行样式。
- 验证：本地构建检查通过；重启界面加载新按钮。
