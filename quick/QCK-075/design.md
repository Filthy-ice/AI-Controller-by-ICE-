Change: QCK-075
Version: v0.1
Spec-Hash: d150e679885903cfa781403f23b6b8866b9b0dd6c4cca71aeab4603be91b1757

# QCK-075 Design

## 实现与验证
- `crates/saobing-app/app/app.js`：formBox 单 textarea 标记 `.mf.fill-edit` 并按 rows 设定弹框高度；Skill 编辑框改 `.fill-edit`。
- `crates/saobing-app/app/style.css`：`.mf.fill-edit` 与 `.dlg-content > .qa-body` flex 撑满、内部滚动、禁止 resize；覆盖章节/卡片/续写蓝图/确认等大文本框。
- `crates/saobing-app/app/dialog.js`：所有弹框 textarea 末尾输入自动 `scrollTop=scrollHeight`。
- 验证：`node --check app.js/dialog.js`；`cargo test --offline --workspace` 132 项；重建重启界面；模型 PID 1036589 未重启。
