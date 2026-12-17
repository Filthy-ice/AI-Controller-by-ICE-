Change: QCK-011
Version: v0.1
Spec-Hash: 99b5887764b2bb3e87a82ef6a41294bd04117ba48bdb1363c177293db6e7cda5

# QCK-011 Design

## REQ-001 实现与验证
- `app/index.html`：用 `.nv-subrow` 包住 `.subtabs[data-subs="nv"]` 与新增 `#nv-sub-actions`（内含原整行 `data-cast` 按钮）；删除 cast 面板内 `panel-head` 与按钮行。
- `app/style.css`：`.nv-subrow{display:flex;align-items:center;gap:10px;flex-wrap:wrap}`、`#nv-sub-actions{margin-left:auto;display:flex;flex-wrap:wrap;gap:4px}`。
- `app/app.js`：`showSub` 中切换 `#nv-sub-actions` 仅在 `key==='nv' && val==='cast'` 显示；`loadNovelCastTab` 删除对已移除 `cast-count` 的赋值。
- 验证：`node --check` + 实机目检。
