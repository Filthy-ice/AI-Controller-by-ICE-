# QCK-081 · Skill文件按本地远程标签页区分

## 原始意图与来源
- 2026-12-17 用户：Skill 文件弹窗里本地和远程混在一个列表，要用标签页分开（之前误改到模型服务列表，已撤回）。

## 目标与非目标
- 目标：Skill / 提示词文件弹窗增加「本地模型」「远程模型」两个标签页，每个标签页只列对应模型的写作 Skill 与功能提示词；远程页保留“未调试”徽标；表格列去掉重复模型列；编辑 Skill/提示词弹窗标题带上模型类型。
- 非目标：不改 Skill/提示词文件内容与读取写入接口；不改模型服务列表。

## 事实与假设
| 标签 | 结论 | 来源 / commit / 环境 / 时间 |
|---|---|---|
| VERIFIED_CODE | `app.js` 的 `openNovelSkills` 按 `remote` 分组渲染两个标签页，行按钮仍引用原 `items` 索引；`dialog.js` 的 `skill_pick` 增加标签切换；编辑标题带模型类型；`style.css` 增加标签页/面板样式。 | app.js、dialog.js、style.css，2026-12-17 |
| VERIFIED_CODE | `node --check app.js/dialog.js` 通过；`cargo test --offline --workspace` 通过；界面已重启加载。 | 2026-12-17 |

## 行为与验收
### REQ-001: 标签页分组
WHEN 打开 Skill / 提示词文件弹窗 THEN 顶部 SHALL 显示「本地模型」「远程模型」两个标签页，默认本地；切换标签页只显示对应模型的写作 Skill 与功能提示词。
### REQ-002: 编辑入口
WHEN 点击任意标签页中的编辑按钮 THEN SHALL 打开对应 Skill 或提示词编辑器；编辑弹窗标题 SHALL 标明本地/远程模型。
### REQ-003: 回归
WHEN 验证 THEN `node --check`、`cargo test --offline --workspace` 与界面重启 SHALL 通过。

## 未决问题
- 无。

## 允许动作与停止条件
- 本地修改、检查、构建、提交并推送；不调用真实远程模型。
## 时间估算
- 约 15 分钟。
