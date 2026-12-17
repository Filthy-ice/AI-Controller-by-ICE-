Change: QCK-089
Version: v0.1
Spec-Hash: 32ecd5090c13047d9894a2a0f4404e37111dcdf55147eb329b4560c82cf775ad

# QCK-089 Design

## 实现与验证
- `crates/saobing-app/app/app.js`：SVG 节点改为 `.cg-node[data-id]`，边路径增加 `data-a/data-b`，标签组改为 `.cg-lbl-g[data-a/data-b]`；工具条提示增加双击说明。
- `crates/saobing-app/app/dialog.js`：`graph_view` 计算双击人物的直接关系人集合，切换节点/边/标签 `is-focus/is-dim`；再次双击同一人或点空白恢复；拖动空白不误清空；节点上不启动平移。
- `crates/saobing-app/app/style.css`：增加聚焦高亮与淡出过渡样式。
- 验证：无头交互测试验证双击 n0/n1 聚焦与取消/空白恢复；`node --check`、`cargo test --offline --workspace` 通过；OCR 3 个改动文件已审；服务/界面重启，模型 PID 1036589 未重启。
