Change: QCK-087
Version: v0.1
Spec-Hash: 9d1d35debe255a1530954316aefaa55ce732875caf2b1080073987069e6178ec

# QCK-087 Design

## 实现与验证
- `crates/saobing-app/app/app.js`：`castGraphSvg` 先生成所有边曲线并采样折线；标签在自身曲线多个 t 与法向偏移候选中按节点/已有标签/其他连线/偏移距离评分选最佳；关系图弹窗加入缩放工具条（缩小/比例/放大/适应窗口/100%）并指定 `graph_view` 脚本。
- `crates/saobing-app/app/dialog.js`：新增 `graph_view` 脚本，处理按钮缩放、Ctrl+滚轮以指针为焦点缩放、适应窗口/100%、拖动平移；改变 SVG width/height 实现整体等比缩放。
- `crates/saobing-app/app/style.css`：新增关系图工具条、可滚动缩放舞台与拖动光标样式。
- 验证：当前测试书 33 条关系标签不压节点/不互压/不跨其他连线；无头缩放测试 72%→100%→120%→100%→72%；`node --check`、`cargo test --offline --workspace` 通过；服务/界面重启，模型 PID 1036589 未重启。
