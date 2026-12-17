# QCK-076 · 功能提示词可插拔模板与固定占位符校验

## 原始意图与来源
- 2026-12-17 用户：同意把功能性提示词（全书计划、细化章节计划、校准大纲、细化本卷、写下一章）做成可插拔模板；插入的文件内容由程序固定注入不可改，周边提示词可编辑；模板必须包含必需占位符，缺占位符无法保存；占位符可从界面选择性插入且不可修改。

## 目标与非目标
- 目标：新增 `prompts.rs` 注册表与 `~/小说/提示词/` 本地/远程模板文件（默认模板内置）；支持 6 个功能模板：`plan_from_blueprint`、`plan_extend`、`plan_calibrate`、`detail_volume`、`detail_volume_confirmed`、`write_chapter`；`render(id, vars)` 按当前模型选择本地/远程模板并注入固定数据块；模板保存校验必需占位符齐全、拒绝未定义占位符；安装目录默认生成模板；Skill/提示词弹窗列出软件级 Skill + 功能提示词，编辑弹窗提供占位符插入按钮（选择性插入 `{{name}}`）、保存前校验缺少/未知占位符并阻止关闭保存；README 说明。
- 非目标：不改记忆卡/人物表等其他内置提示词；不改变数据文件内容；不继续调试远程模型写章。

## 事实与假设
| 标签 | 结论 | 来源 / commit / 环境 / 时间 |
|---|---|---|
| VERIFIED_CODE | `prompts.rs` 注册表/占位符校验/render/文件读写与默认模板；`prompt_defaults/*.md` 6 个模板；n06 全书计划/细化章节、n04 校准大纲、n05 细化本卷、n14 写下一章改为 `prompts::render` 并传入固定数据块；`lib.rs` 新增 `novel_prompt_list/read/write`；`app.js/dialog.js/style.css` 组合列表、占位符按钮与保存校验；README 更新 | prompts.rs、prompt_defaults、n04/n05/n06/n14、lib.rs、app.js、dialog.js、style.css、README.md，2026-12-17 |
| VERIFIED_RUNTIME | `novel_prompt_list` 返回 12 个提示词文件（6 模板×本地/远程）；`novel_prompt_read` 成功；删去 `{{name}}` 后 `novel_prompt_write` 返回失败（缺少必需占位符）；原样保存成功；重建重启界面；模型 PID 1036589 未重启 | 2026-12-17 |
| VERIFIED_CODE | `cargo test --offline --workspace` 134 项通过（含默认模板占位符校验、缺/未知占位符拒绝测试）；`node --check app.js/dialog.js` 通过 | 2026-12-17 |

## 行为与验收
### REQ-001: 可插拔功能模板
WHEN 执行全书计划/细化章节/校准大纲/细化本卷/写下一章 THEN 系统 SHALL 从 Prompt Registry 按当前模型选本地/远程模板并用固定数据块替换占位符渲染；模板损坏或缺占位符 SHALL 回退默认模板。
### REQ-002: 占位符不可改与选择性插入
WHEN 编辑功能提示词 THEN 弹窗 SHALL 提供固定占位符按钮可插入到光标处；模板 SHALL 必须包含全部必需占位符且不得包含未定义占位符，否则保存失败并提示缺失项。
### REQ-003: 列表与默认文件
WHEN 打开小说工坊 Skill/提示词弹窗 THEN SHALL 列出软件级写作 Skill（本地/远程）和功能提示词（本地/远程）并可编辑；首次运行 SHALL 在 `~/小说/提示词/` 生成默认模板文件。
### REQ-004: 回归
WHEN 验证 THEN `cargo test --offline --workspace`、`node --check`、本机 prompt list/read/write 冒烟 SHALL 通过。

## 未决问题
- 其余内置提示词（验收/修订/记忆/人物表等）尚未模板化，后续按同一 Registry 迁移。
## 允许动作与停止条件
- 本地修改与验证；不调用真实远程模型。
## 时间估算
- 约 1 小时。
