Change: QCK-017
Version: v0.1
Spec-Hash: 4ee3ed31a9db0075e299e09f8f13aeb459d8cdc9fbdac2f5ac1fbac7a9ba9725

# QCK-017 Design

## REQ-001 实现与验证
- `app/index.html`：`<pre id="cast-detail" class="logbox">` → `<div id="cast-detail" class="cast-graph">`。
- `app/app.js`：新增 `castGraphSvg(src)` 解析 mermaid（节点 `id["label"]`、边 `A -->|"label"| B`），忽略环做层级（DFS 标记 back edge），层内水平居中排布，节点框宽按文本截断（名字≤12 字、身份词≤16 字），边用贝塞尔曲线 + 箭头 marker，标签带底色圆角；`onCastRowAct('graph')` 调 `castGraphSvg(r.mermaid)` 写入 `#cast-detail.innerHTML`。
- `app/style.css`：`#cast-detail{max-height:320px;overflow:auto;...}` 与 `.cg-box/.cg-name/.cg-kinds/.cg-edge/.cg-arrowhead/.cg-lbl-bg/.cg-lbl` 使用本应用 CSS 变量（随明暗主题）。
- 验证：`node --check` + 实机点「看关系图」。
