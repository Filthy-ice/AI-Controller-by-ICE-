Change: QCK-078
Version: v0.1
Spec-Hash: 52a154196f4df35d7d84eee8e6d4b1ef7a38a0b266e296dcca9c272239b9cce1

# QCK-078 Design

## 实现与验证
- `crates/saobing-core/src/prompts.rs`：新增 `placeholder_desc` 覆盖全部注册占位符的中文含义；`list_files` 返回 `placeholder_items`；新增测试确保每个占位符都有说明。
- `crates/saobing-app/app/app.js`：占位符标签展示符号 + 占位符名 + 中文含义，并携带 `data-desc`；提示词编辑弹窗增加状态栏。
- `crates/saobing-app/app/dialog.js`：`prompt_edit` 脚本实时解析正文占位符：缺失标签橙色且仅显示缺失项、点击插入、正文删除自动恢复；全部齐全显示全部绿色标签；未知/括号错误实时提示；缺失或错误时保存按钮置灰。
- `crates/saobing-app/app/style.css`：占位符状态栏与橙/绿标签样式、隐藏标签规则、浅色主题适配。
- 验证：`cargo test --offline --workspace` 135 项通过；`node --check app.js/dialog.js`；服务重启后 `novel_prompt_list` 首项返回 6 个带中文说明的 `placeholder_items`；模型 PID 1036589 未重启。
