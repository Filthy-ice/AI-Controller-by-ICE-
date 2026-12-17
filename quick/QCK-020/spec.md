# QCK-020 · 移除记忆卡里的整理状态卡按钮

## 原始意图与来源
- 2026-12-17 用户：“整理状态卡按钮可以移除了”。

## 目标与非目标
- 目标：从小说工坊「记忆卡」子标签工具栏移除「整理状态卡…」按钮（`data-nvcard="statefmt"`）；不再有界面入口。
- 非目标：不删后端 `novel_state_upgrade` 与 `state_format` 任务（保留给内部/旧数据）。

## 事实与假设
| 标签 | 结论 | 来源 / commit / 环境 / 时间 |
|---|---|---|
| VERIFIED_CODE | 唯一界面入口在记忆卡工具栏：`<button ... data-nvcard="statefmt">整理状态卡…</button>`；对应 handler onNvCardAct('statefmt') 与 BTN_META nvcard:statefmt | `app/index.html:213`、`app/app.js:155,1995`，2026-12-17 |

## 行为与验收
### REQ-001: 移除按钮
WHEN 打开「记忆卡」子标签 THEN 工具栏 SHALL 不再出现「整理状态卡…」按钮；其它按钮保持原样、功能不变。

## 未决问题
- 无。
## 允许动作与停止条件
- 本地修改与验证（HTML 断言 + 实机目检）。
## 时间估算
- 约 0.1 小时。
