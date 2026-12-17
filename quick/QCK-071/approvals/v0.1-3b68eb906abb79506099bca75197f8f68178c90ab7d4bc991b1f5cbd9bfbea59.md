# QCK-071 · 远程模型表下拉与API Key单元格居中

## 原始意图与来源
- 2026-12-17 用户：远程模型表里这些固定长度的文字在输入框/下拉框里不是居中的，API Key 也不是居中。

## 目标与非目标
- 目标：远程模型表所有表头/单元格文字居中；表内下拉 `.row-sel` 选中项文字居中；API Key 单元格整体（掩码+按钮）居中、掩码文字居中。
- 非目标：不改其他表、不改字段内容/功能。

## 事实与假设
| 标签 | 结论 | 来源 / commit / 环境 / 时间 |
|---|---|---|
| VERIFIED_CODE | `style.css` 末尾增加 `#remote-models-table th/td` 居中、`.row-sel` `text-align/text-align-last:center`、`.key-cell justify-content:center`、`.key-mask` 居中覆盖此前左对齐规则 | style.css，2026-12-17 |
| VERIFIED_RUNTIME | 重建并重启界面；模型 PID 1036589 未重启 | 2026-12-17 |

## 行为与验收
### REQ-001: 居中
WHEN 显示远程模型表 THEN 单元格文字、下拉选中项文字、API Key 掩码及按钮组 SHALL 水平居中。
### REQ-002: 回归
WHEN 验证 THEN `node --check crates/saobing-app/app/app.js` 与界面重启 SHALL 通过。

## 未决问题
- 无。
## 允许动作与停止条件
- 本地修改与验证。
## 时间估算
- 约 0.05 小时。
