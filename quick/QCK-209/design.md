Change: QCK-209
Version: v0.1
Spec-Hash: 3047ce6d8b28fbeb95221f86ddc5a8e0d1090cb5270b693bc2497da9ece1e8d8

# QCK-209 · Design

## REQ-001 实现与验证
- `index.html`：时间线表格加 `data-equal-cols="1"`；「锁定」「操作」表头加 `col-fixed` 与固定像素 `data-w`。
- `app.js`：`setupTableResize` 支持 `col-fixed` 固定宽度且不挂拖柄；`data-equal-cols` 表格默认给可调列相同比例；拖动时跨过固定列寻找最近可调列作为配对列。
- `style.css`：固定列收紧左右内边距。
- 验证：本地构建检查通过；重启界面加载新列宽策略。
