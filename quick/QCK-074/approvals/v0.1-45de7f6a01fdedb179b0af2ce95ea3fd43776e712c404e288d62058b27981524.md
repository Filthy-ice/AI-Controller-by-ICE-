# QCK-074 · Skill文件改为按钮弹窗且只列软件级写作技能

## 原始意图与来源
- 2026-12-17 用户：只需一个按钮列出所有 Skill 提示词文件；列表应是软件级 Skill，不是每本书的写作技能；每本书只有文笔格式。

## 目标与非目标
- 目标：移除小说工坊主页常驻 Skill 面板，改为「Skill 文件…」按钮；点击弹窗只列出软件级写作 Skill（全局本地 `写作技能.md`、全局远程 `写作技能-远程.md`），可点编辑保存；`novel_skill_path_for` 不再读取书内 `写作技能.md`（写作 Skill 只按全局本地/远程选择）；每本书 `文笔格式.md` 仍按书注入但不列入 Skill 弹窗；README 同步说明。
- 非目标：不做 Rust 架构插件化重构（用户说代码优化等会再说）；不改文笔格式生成/注入。

## 事实与假设
| 标签 | 结论 | 来源 / commit / 环境 / 时间 |
|---|---|---|
| VERIFIED_CODE | `n10.rs` `novel_skill_path_for` 改为只读全局 Skill，`skill_files_list` 只返回全局本地/远程两项；`index.html` 去掉面板加 `data-nv=skills` 按钮；`app.js` 用 `openNovelSkills/editSkillFile` 弹窗列表与编辑；`dialog.js` 新增 `skill_pick` 脚本；`style.css` 清理面板样式；README 更新 | n10.rs、index.html、app.js、dialog.js、style.css、README.md，2026-12-17 |
| VERIFIED_RUNTIME | socket `novel_skill_list` 返回 2 项（全局本地/远程）；重建重启界面；模型 PID 1036589 未重启 | 2026-12-17 |
| VERIFIED_CODE | `cargo test --offline --workspace` 132 项通过；`node --check app.js/dialog.js` 通过 | 2026-12-17 |

## 行为与验收
### REQ-001: 软件级Skill列表
WHEN 点小说工坊主页「Skill 文件…」按钮 THEN 弹窗 SHALL 只列全局本地/远程写作技能文件、状态/字数与编辑按钮；SHALL NOT 列每本书的写作技能或文笔格式。
### REQ-002: 编辑与注入
WHEN 点编辑 THEN 可查看/修改并保存对应全局 Skill；写章/改章/润色按当前模型选择全局本地/远程 Skill，不读书内写作技能。
### REQ-003: 回归
WHEN 验证 THEN `cargo test --offline --workspace`、`node --check`、socket 列表冒烟 SHALL 通过。

## 未决问题
- Rust 架构/设计模式优化待用户后续安排。
## 允许动作与停止条件
- 本地修改与验证。
## 时间估算
- 约 0.2 小时。
