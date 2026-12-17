Change: QCK-018
Version: v0.1
Spec-Hash: ee5155c55c09e0253abc800becb7355ef005d4d775f13e5adbb3101869e03b43

# QCK-018 Design

## REQ-001 实现与验证
- `app/app.js`：graph 分支取 r.mermaid → `castGraphSvg` 得 svg → 按图尺寸估算弹框 width/height（clamp 720–1200 / 480–860）→ `modal('关系图 · ' + (curBook || castObj.title || ''), '<div class="cast-graph">' + svg + '</div>', [{label:'关闭', value:1, cls:'btn-primary'}], {width, height})`；不再写 `#cast-detail`。
- `app/style.css`：新增 `.cast-graph` 作用域样式（复制 `.cg-*` 规则，SVG 居中；弹框内 `max-width:100%;height:auto`）。
- 验证：`node --check` + 实机点「看关系图」出现弹框。
