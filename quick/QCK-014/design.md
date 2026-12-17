Change: QCK-014
Version: v0.1
Spec-Hash: 0cad4e459ee8ce5c8987928d6e55e735546711ce7d719bb8e69de0285f19c2fe

# QCK-014 Design

## REQ-001 实现与验证
- `app/index.html`：把 `data-castrow=padd/pdel` 两个按钮移入「人」panel-head 内右侧 `<span class="ph-actions">`；`eadd/ecopy/edel/ecall/graph` 同理移入「关系」panel-head；删除两处表下 `.btn-row wrap`；给两个 panel-head 加 `cast-ph`。
- `app/style.css`：`.panel-head.cast-ph{align-items:center}`、`.panel-head .ph-actions{margin-left:auto;display:inline-flex;align-items:center;gap:4px}`。
- 验证：实机目检。

## REQ-002 实现与验证
- `app/style.css`：`.nv-subrow .subtabs{margin-bottom:0;flex:0 0 auto}`，补偿 `#nv-detail > .subtabs` 失效；`.nv-subrow{align-items:center}` 已存在。
- 验证：实机目检两张截图对应位置。

## REQ-003 实现与验证
- `app/app.js` `renderCastEditors`：去掉 age 的 `style="width:70px"` 与 ar/br/rel 的 `style="width:64px"`，由 `.edit-tbl input:not([type=checkbox]){width:100%}` 随列拉伸。
- 验证：`node --check` + 实机目检。
