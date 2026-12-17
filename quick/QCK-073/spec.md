# QCK-073 · 远程写作Skill独立文件与小说工坊Skill列表编辑

## 原始意图与来源
- 2026-12-17 用户：远程模型用的提示词/Skill 文件必须和本地分开；暂时不再调试远程写章；在提交/文档声明远程未调试、需用户自行适配；小说工坊主页列出所有用到的 Skill 文件并可直接修改；当前提示词是针对本机模型的，换其他本地模型也未必直接跑通。

## 目标与非目标
- 目标：新增 `写作技能-远程.md`（全局/书内独立）；当前调用模型为远程（`srv_info(port).engine == "remote"`）时只读远程 Skill（书内远程→全局远程→创建全局远程默认），不与本地 `写作技能.md` 混用；首次创建远程默认文件时复制当前全局本地 Skill 内容到独立文件并加「尚未针对远程模型调试」提示；本地模型行为不变；小说工坊主页新增 Skill 文件面板，列出全局与每本书的本地/远程写作技能及每本书文笔格式（路径/存在/字数/说明），每个文件可直接编辑保存；README 与提交说明声明远程写章未调试、需要用户按远程/本地模型自行调整；提供 skill list/read/write 接口并校验仅小说目录下允许的 Skill/文笔文件名。
- 非目标：不继续调试远程写章；不改其他内置提示词；不修改用户现有本地 `写作技能.md`。

## 事实与假设
| 标签 | 结论 | 来源 / commit / 环境 / 时间 |
|---|---|---|
| VERIFIED_CODE | `n10.rs` 增加 `NOVEL_SKILL_FILE_REMOTE`、`skill_file_name/current_is_remote_model/remote_skill_*`、`novel_skill_path_for`、`novel_skill_block` 按远程选择、`skill_files_list/skill_file_read/skill_file_write`；`lib.rs` 新增 `novel_skill_list/read/write`；`app.js/index.html/dialog.js/style.css` 小说工坊主页新增 Skill 面板与编辑弹框；README 增加远程未调试说明 | n10.rs、lib.rs、app.js、index.html、dialog.js、style.css、README.md，2026-12-17 |
| VERIFIED_RUNTIME | 本机 socket `novel_skill_list` 返回 8 项（全局本地/远程、两本书本地/远程写作技能+文笔格式）；全局 `写作技能-远程.md` 自动创建（813 字，含未调试提示），本地 `写作技能.md` 保留（754 字）；read/write 冒烟通过；重建重启界面；模型 PID 1036589 未重启 | 2026-12-17 |
| VERIFIED_CODE | `cargo test --offline --workspace` 132 项通过 | 2026-12-17 |

## 行为与验收
### REQ-001: 本地/远程Skill隔离
WHEN 写章/改章/润色读取 Skill THEN 本地模型 SHALL 读 `写作技能.md`，远程模型 SHALL 读 `写作技能-远程.md`；均支持书内优先于全局；远程全局缺省 SHALL 自动生成带未调试提示的独立文件，不覆盖本地 Skill。
### REQ-002: Skill列表与编辑
WHEN 打开小说工坊主页 THEN SHALL 列出所有全局/每本书写作技能与每本书文笔格式，显示模型类型、路径、是否创建/字数；点编辑 SHALL 打开文本编辑弹框并可保存。
### REQ-003: 声明远程未调试
README 与提交说明 SHALL 说明远程模型写章未调通/未针对性调试、Skill 默认模板未调试，需用户自行适配；其他本地模型也可能需要调整。
### REQ-004: 回归
WHEN 验证 THEN `cargo test --offline --workspace`、本机 skill list/read/write 冒烟 SHALL 通过。

## 未决问题
- 远程写章适配仍暂停，待用户后续决定是否继续；当前只有 Skill 文件隔离与编辑入口。
## 允许动作与停止条件
- 本地修改与验证；不继续消耗远程 token。
## 时间估算
- 约 0.7 小时。
