Change: QCK-081
Version: v0.1
Spec-Hash: 815d6d16a9fc72a0f472efa9137d19e92c0409d868fc1ff5969e3ee7b057aafa

# QCK-081 Design

## 实现与验证
- `crates/saobing-app/app/app.js`：`openNovelSkills` 用「本地模型」「远程模型」两个标签页分组渲染，行编辑按钮保留原列表索引；编辑 Skill/提示词弹窗标题带模型类型。
- `crates/saobing-app/app/dialog.js`：`skill_pick` 脚本增加标签页切换与面板显隐。
- `crates/saobing-app/app/style.css`：Skill 标签页与面板样式。
- 验证：`node --check app.js/dialog.js` 通过；`cargo test --offline --workspace` 通过；界面已重启加载。
