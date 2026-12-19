Change: QCK-197
Version: v0.1
Spec-Hash: faeaecc624bc56e015025290650948ff7e7eedac2b234299003c2bb8271fff69

Change: QCK-197
Version: v0.1

# QCK-197 Design

## 实现与验证
- `novel_archive_path.rs`：三套续写蓝图格式模板新增“分卷：第一卷（第A-B章）：…”字段，要求卷范围连续覆盖续写范围且不把已写章节另算一卷；蓝图人物校对与作者规划一致性校对要求把作者明确的分卷数量/范围/内容落实到蓝图分卷；蓝图人物校对保留分卷结构。
- `plan_volume.rs`：`planning_hint_text` 只返回续写蓝图（不再拼接作者原始想法）；分卷从蓝图解析，缺失范围时由模型整理蓝图关键阶段/分卷为结构化卷；`blueprint_branch_text` 同时按当前卷过滤落盘的分卷行和关键阶段分支，并识别分卷段落。
- `app.js`/`dialog.js`：开新书与导入的作者输入恢复为自由想法 textarea，不再要求按卷填写。
- 验证：`cargo test --offline --workspace` 184 通过、clippy 无阻断错误、前端 JS `node --check` 通过；构建并重启服务与界面。
