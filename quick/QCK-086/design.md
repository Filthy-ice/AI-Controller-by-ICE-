Change: QCK-086
Version: v0.1
Spec-Hash: 953a5e50bd2a800d97532c1e3deb7a197d4f7f54ea61925bdeffd410819995e0

# QCK-086 Design

## 实现与验证
- `crates/saobing-app/app/style.css`：`.topbar` 由 sticky 改为 relative；opencode/SillyTavern/logs 页面与面板固定为 flex 单面板，直接子项不压缩，日志框改为 `flex:1 1 0; min-height:0; overflow:auto`；ComfyUI 两页的 tabpane/panel/table-wrap 同样收紧。
- 验证：无头 1280×880 与 1280×600 测量日志页/opencode/SillyTavern 按钮与日志框无重叠且可滚动；`node --check app.js`、`cargo test --offline --workspace` 通过；服务/界面重启，模型 PID 1036589 未重启。
