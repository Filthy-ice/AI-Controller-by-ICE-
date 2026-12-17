Change: QCK-091
Version: v0.1
Spec-Hash: 3b68061bf66c5e8ff70e872120138a740661f773ffe521c293b44e718eb71d80

# QCK-091 Design

## 实现与验证
- `crates/saobing-app/app/dialog.js`：`renderState` 按 focus（1 跳邻居及彼此关系）或 selected（仅端点包含选中人的边/标签）切换显隐；移除单击空白清除；新增 stage dblclick 空白清空 focus/selected。
- `crates/saobing-app/app/app.js`：工具条提示更新为“单击人物只看其关系边，双击人物或聚焦按钮看直接关系网，双击空白恢复”。
- 验证：无头交互测试覆盖选中边过滤、空白单击不取消、焦距/选中双击空白恢复；`node --check`、`cargo test --offline --workspace` 通过；OCR 2 个改动文件已审；服务/界面重启，模型 PID 1036589 未重启。
