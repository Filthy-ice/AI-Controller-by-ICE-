Change: QCK-012
Version: v0.1
Spec-Hash: dfaa5551c83f907ae039dcced567de2419264054f28b4deee74f256522fe5610

# QCK-012 Design

## REQ-001 实现与验证
- `app/index.html`：`#cast-people`、`#cast-edges` 外层 `<div class="table-wrap">` 改为 `<div class="table-wrap tall">`（复用既有 `#nv-detail .table-wrap.tall{max-height:300px}` 与 `th{position:sticky}`）。
- 验证：实机看两表各自出现滚动条。

## REQ-002 实现与验证
- `app/index.html`：`#nv-job` 内 `<div class="bar">…</div>` 与 `<div class="line nv-jobline">阶段+spacer+取消</div>` 合并为一个 `<div class="nv-jobrow">`：bar → `#nv-job-stage` → `#nv-cancel`。
- `app/style.css`：`.nv-jobstrip .nv-jobrow{display:flex;align-items:center;gap:8px}`、`.nv-jobrow .bar{flex:1 1 auto;margin-bottom:0}`、`#nv-job-stage{flex:0 0 auto;white-space:nowrap}`。
- 验证：`node --check` + 实机目检。
