Change: QCK-074
Version: v0.1
Spec-Hash: 45de7f6a01fdedb179b0af2ce95ea3fd43776e712c404e288d62058b27981524

# QCK-074 Design

## 实现与验证
- `crates/saobing-core/src/novel/n10.rs`：写作技能只从全局 `写作技能.md` / `写作技能-远程.md` 取，不再看书目录；`skill_files_list` 只返回全局本地/远程两项。
- `app.js/index.html/dialog.js/style.css`：主页 Skill 面板移除，工具栏新增「Skill 文件…」按钮；点击弹窗列表+编辑；新增 `skill_pick` 脚本。
- `README.md`：说明按钮只列软件级写作 Skill，每本书只有文笔格式。
- 验证：`cargo test --offline --workspace` 132 项；socket 列表返回 2 项；模型 PID 1036589 未重启。
