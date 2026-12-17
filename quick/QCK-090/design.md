Change: QCK-090
Version: v0.1
Spec-Hash: 3d5671f4268d0b798a162371fc73de983e5774c85911111e0e4384945fe4e996

# QCK-090 Design

## 实现与验证
- `crates/saobing-app/app/app.js`：工具条增加 `#gfocus_btn[data-gfocus]` 聚焦按钮与操作提示。
- `crates/saobing-app/app/dialog.js`：增加 selectedId/selectNode/updateFocusBtn；单击节点选中并点亮按钮，点击按钮切换聚焦/取消聚焦，保留双击和点空白恢复逻辑。
- `crates/saobing-app/app/style.css`：增加 `.cg-node.is-selected` 选中高亮，聚焦样式覆盖选中。
- 验证：无头交互测试覆盖初始禁用→单击选中→按钮聚焦→取消聚焦→双击→空白清空；`node --check`、`cargo test --offline --workspace` 通过；OCR 3 个改动文件已审；服务/界面重启，模型 PID 1036589 未重启。
