Change: QCK-092
Version: v0.1
Spec-Hash: 39a56d1b926403708d7fc2b117e0dcae00d8c5edbee6891d5d6834380792ea90

# QCK-092 Design

## 实现与验证
- `crates/saobing-app/app/app.js`：`castGraphSvg` 返回的 `<svg>` 增加 `data-center-id="${esc(center.id)}"`，传递当前关系表中心人物。
- `crates/saobing-app/app/dialog.js`：`graph_view` 初始化读取 `svg.dataset.centerId`，调用 `applyFocus(initFocus)` 完成默认聚焦；双击空白、双击人物、聚焦按钮共享 `focusId`/`selectedId` 与 `renderState`，每次状态变化都同步 `updateFocusBtn`。
- 验证：无头交互测试验证默认聚焦、空白双击后按钮同步「聚焦」禁用、按钮聚焦、聚焦后空白双击、人物双击聚焦；`node --check`、`cargo test --offline --workspace` 136 passed；OCR 2 个改动文件已审；重新构建并重启服务与界面，模型 PID 1036589 保持存活。
