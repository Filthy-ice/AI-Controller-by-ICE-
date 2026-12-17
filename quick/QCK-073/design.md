Change: QCK-073
Version: v0.1
Spec-Hash: f1df8e1d6d51e573a47e207ee2cd65cc3e2516a28f14c77e8bd3b2eb98c9b205

# QCK-073 Design

## 实现与验证
- `crates/saobing-core/src/novel/n10.rs`：新增远程 Skill 文件名 `写作技能-远程.md`；`current_is_remote_model` 按 `srv_info(cur_port()).engine == "remote"` 选择；`novel_skill_path_for` 书内优先/全局回退且本地远程隔离；首次自动创建全局远程 Skill 时复制当前本地 Skill 并加未调试提示；新增 `skill_files_list`（全局/每本书本地远程技能+每本书文笔格式）与校验过的 `skill_file_read/write`。
- `crates/saobing-app/src/lib.rs`：新增 `novel_skill_list/read/write`。
- `app.js/index.html/dialog.js/style.css`：小说工坊主页新增「写作 Skill 文件」面板，列范围/模型/类型/文件/路径/状态，编辑按钮打开文本弹框保存。
- `README.md`：声明远程模型写章尚未调通/未针对远程调试，Skill 默认模板未调试，需按实际远程或本地模型自行修改适配。
- 验证：`cargo test --offline --workspace` 132 项；socket 验证 skill list 8 项、远程默认 Skill 创建且本地 Skill 未动、read/write 通过；模型 PID 1036589 未重启。
