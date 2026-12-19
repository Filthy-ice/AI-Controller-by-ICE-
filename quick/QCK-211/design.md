Change: QCK-211
Version: v0.1
Spec-Hash: 768272bd71a835f2a4d230eec11efd6780de62fe3b12d8aee4c54560bc8eef98

# QCK-211 · Design

## REQ-001 实现与验证
- `app.js`：`setupTableResize` 记录列宽状态；新增 `updateTableColumnMin` 在不重置其他列比例的前提下按最小宽度扩展目标列；`renderTimelineTab` 与年份输入 `input` 事件实时更新故事日列最小宽度；年份输入仍使用弹性宽度，日输入固定。
- 验证：`node --check` 与本地构建通过；重启界面后输入更大年份无需保存即可完整显示。
