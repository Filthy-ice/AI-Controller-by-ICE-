Change: QCK-015
Version: v0.1
Spec-Hash: 16d73359bd44c0f3c456591e95251919b30b8a77d1c01c3dc68e3b30a60c9024

# QCK-015 Design

## REQ-001 实现与验证
- `app/style.css` 末尾追加紧凑覆盖：
  `.panel{padding:10px 12px;margin-bottom:10px}`、`.panel-head{gap:8px;margin-bottom:6px}`、`.panel.inner{padding:8px 10px}`、`.col-stack,.novel-grid .col-stack{gap:8px}`、`.btn-row{margin-top:6px}`、`.form-row{gap:8px 12px;margin-bottom:6px}`、`.logbox{margin:6px 0 0;padding:6px 8px;min-height:28px}`、`.jobbar{margin-top:6px}`、`.nv-jobstrip{padding:5px 10px}`、`th,td{padding:6px 8px}`、`.edit-tbl td{padding:3px 5px}`、`.edit-tbl th{padding:4px 6px}`、`#nv-detail{gap:6px}`、`#nv-detail .panel{padding:9px 11px;margin-bottom:8px}`、`#nv-detail .panel.inner{padding:7px 9px;margin-bottom:0}`、`.nv-subrow{gap:6px}`、`.nv-detail-bar{gap:8px}`。
- 验证：实机目检各页面间距。

## REQ-002 实现与验证
- `app/index.html`：`#cast-detail` 改为空文本；`app/app.js`：`loadNovelCastTab` 无表分支与 `loadCastFile` 无 graph_note 时把 `cast-detail` 置空（有 graph_note 仍显示）；`style.css`：`#cast-detail:empty{display:none}`。
- 验证：`node --check` + 实机目检（未点看关系图时无底部占位；点后出现）。
