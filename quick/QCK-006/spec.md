# QCK-006 · 所有表格固定值列居中显示

## 原始意图与来源
- 2026-12-17 用户：“所有表中像这种固定值的居中显示”。

## 目标与非目标
- 目标：全软件所有表格里固定值列（数字/复选框/徽标状态/有-无/操作按钮）一律居中；长文本列保持左对齐、首列保持左对齐。
- 非目标：不改表格数据与列内容，不改长文本列对齐方式。

## 事实与假设
| 标签 | 结论 | 来源 / commit / 环境 / 时间 |
|---|---|---|
| VERIFIED_CODE | `style.css` 后段「对齐修正」块 `table td, table td:not(:first-child){text-align:left}` 与早先的 `table td.ctr{text-align:center}` 同优先级但更靠后，导致 `.ctr/.ck/.ops` 等固定值列全部被左对齐覆盖；`td.num` 也被后段改回右对齐；`.ops` 被改为 flex-start；作品列表操作列 `<td>` 没有类 | `crates/saobing-app/app/style.css:475-477, 774-786`、`app/app.js:1451`，2026-12-17 |

## 行为与验收
### REQ-001: 固定值列居中
WHEN 显示任意表格 THEN 数字列(th/td.num)、标记 ctr/ck/ops/row-ops 的列、以及单元格内仅含徽标/复选框/图标按钮的列 SHALL 居中对齐显示；长文本列与首列 SHALL 保持左对齐；数字列不再右对齐。
### REQ-002: 其它不变
WHEN 回归 THEN `node --check` 通过、`cargo test --offline --workspace` 全绿、各表格内容与交互不变。

## 未决问题
- 无。
## 允许动作与停止条件
- 本地修改与验证（CSS 覆盖 + 类名补齐 + 语法/回归测试 + 实机目检）。
## 时间估算
- 约 0.4 小时。
