# QCK-078 · 功能提示词占位符说明与动态补齐交互

## 原始意图与来源
- 2026-12-17 用户：现在占位符看不出哪个有哪个没有，也不想从下面翻一个再去正文找；下方占位符要能按是否已插入用颜色区分；占位符本身展示不直观，用户不知道每个占位符代表什么内容；希望点一下占位符插入后，已插入的标签暂时消失，正文里删掉该占位符时标签自动恢复，所有必需占位符没补齐前确认按钮置灰。

## 目标与非目标
- 目标：为 6 个功能提示词模板的全部占位符提供中文含义说明并通过 `novel_prompt_list` 返回 `placeholder_items`；提示词编辑弹窗把占位符标签改成「符号 + 占位符名 + 中文含义」，按缺失/已插入用橙色/绿色区分；缺失时只显示缺失标签（已插入标签暂时隐藏），点击缺失标签插入到光标处，正文删除该占位符后标签自动恢复；全部占位符插入完成时显示全部绿色标签与说明；未知占位符、未闭合 `{{` 或多余 `}}` 实时提示；缺少占位符或存在错误时保存按钮置灰，补齐后自动恢复可点击；后端保存校验保持不变。
- 非目标：不改模板默认内容与已保存的提示词文件格式；不改其他弹框；不调用真实模型。

## 事实与假设
| 标签 | 结论 | 来源 / commit / 环境 / 时间 |
|---|---|---|
| VERIFIED_CODE | `prompts::placeholder_desc` 覆盖全部已注册占位符并返回中文含义；`list_files` 返回 `placeholder_items`；新增 `every_placeholder_has_description` 测试。| crates/saobing-core/src/prompts.rs，2026-12-17 |
| VERIFIED_CODE | `openPromptEditor` 渲染带含义的占位符标签；`prompt_edit` 脚本监听正文输入与标签点击，动态计算缺失/未知/括号错误，更新标签显隐与状态、切换主按钮 `disabled`；删除正文占位符会恢复缺失标签。| app.js、dialog.js、style.css，2026-12-17 |
| VERIFIED_CODE | `cargo test --offline --workspace` 135 项通过；`node --check app.js/dialog.js` 通过；服务重启后 `novel_prompt_list` 返回 12 项且首项含 6 个带中文说明的 `placeholder_items`。| 2026-12-17 |
| VERIFIED_RUNTIME | 服务与界面已重启，模型 PID 1036589 未重启。| 2026-12-17 |

## 行为与验收
### REQ-001: 占位符含义可读
WHEN 打开功能提示词编辑弹窗 THEN 每个占位符标签 SHALL 展示占位符名与中文含义（由后端 `placeholder_items` 提供），悬停提示 SHALL 说明插入的 `{{占位符}}` 与含义。
### REQ-002: 缺失/已插入状态与动态恢复
WHEN 正文缺少占位符 THEN 弹窗 SHALL 显示缺失标签（橙色）并暂时隐藏已插入标签，状态栏 SHALL 显示还缺数量；点击缺失标签 SHALL 在光标处插入并更新状态；正文删除占位符 THEN 对应标签 SHALL 自动恢复；全部必需占位符齐全 THEN 显示全部绿色标签与说明。
### REQ-003: 未补齐前禁止确认
WHEN 缺少必需占位符、存在未定义占位符或存在未闭合 `{{`/多余 `}}` THEN 保存按钮 SHALL 置灰并实时显示原因；全部满足后 SHALL 自动恢复可点击；后端保存校验 SHALL 保持阻止不合法模板。
### REQ-004: 回归
WHEN 验证 THEN `cargo test --offline --workspace`、`node --check`、服务重启后的 `novel_prompt_list` 冒烟 SHALL 通过。

## 未决问题
- 无。

## 允许动作与停止条件
- 本地修改、测试、重建重启服务与界面；不调用真实模型。
## 时间估算
- 约 30 分钟。
