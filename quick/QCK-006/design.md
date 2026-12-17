Change: QCK-006
Version: v0.1
Spec-Hash: e7c69a0b246bd6fa6839292c1a3ba3214817fd30506a7b4b728c6bbac34b383c

# QCK-006 Design

## REQ-001 实现与验证
- `app/style.css` 末尾追加「固定值列居中」覆盖块：`table th/td.num`、`.ctr`、`td.ck`、`td.ops/row-ops` 居中；重新 `justify-content:center`（`table td .ops`、`#models .row-ops .ops`）；`td:has(> .badge)`、`td:has(> input[type=checkbox])`、`td:has(> .ibtn)` 居中。
- `app/app.js` 作品列表操作列 `<td>` 加 `class="ctr"`。
- 验证：`node --check` + CSS 断后位置断言 + 实机目检。

## REQ-002 实现与验证
- 仅样式与一个类名；`cargo test --offline --workspace` 回归。
