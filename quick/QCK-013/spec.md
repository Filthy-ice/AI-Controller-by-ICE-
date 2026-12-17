# QCK-013 · 人物表两表真正内滚（修 CSS 覆盖）

## 原始意图与来源
- 2026-12-17 用户：“现在不能滚动啊”。

## 目标与非目标
- 目标：人物表「人」「关系」两张表各自限高并在表内滚动；内容多时能滚到全部行（之前被 `#nv-detail .table-wrap.tall{max-height:none}` 与 `#nv-detail .tabpane>.panel{overflow:hidden}` 组合裁掉且不可滚）。整个 col-stack 也可滚动兜底。
- 非目标：不改其它页面表格。

## 事实与假设
| 标签 | 结论 | 来源 / commit / 环境 / 时间 |
|---|---|---|
| VERIFIED_CODE | `#nv-detail .table-wrap.tall { flex:1 1 auto; min-height:100px; max-height:none; overflow:auto }` 覆盖了 max-height，且 `.col-stack` 没有 flex/min-height 约束，内容被 `#nv-detail .tabpane > .panel{overflow:hidden}` 裁掉无法滚动 | `app/style.css:448-452, 297`，2026-12-17 |

## 行为与验收
### REQ-001: 人物表两表内滚可达全部内容
WHEN 人/关系表行数超过可视高度 THEN 该表容器 SHALL 限高并在表内出现纵向滚动条，可滚到每一行；整个 `.col-stack` 区域在窗口很小时 SHALL 也能纵向滚动，不再被裁掉。

## 未决问题
- 无。
## 允许动作与停止条件
- 本地修改与验证（CSS + 实机目检）。
## 时间估算
- 约 0.2 小时。
