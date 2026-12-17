Change: QCK-025
Version: v0.1
Spec-Hash: 1f1e92fb2010660ade9c922e42fc08475193d1b9b9789e1e59c499ee334bf85b

# QCK-025 Design

## REQ-001 实现与验证
- `app/index.html` `#nv-books` 表头加最左 `<th style="width:30px"></th>`；空表 colspan 8→9。
- `app/app.js loadNovel`：
  - 读取 `localStorage['sb_book_order']`（数组书名），`books.sort` 稳定排序：已在顺序表的按索引在前，未记录的在后面保持后端顺序。
  - 每行加 `<td class="drag-cell"><span class="drag-grip" title="拖动排序">⋮⋮</span></td>`；渲染后给 `.drag-grip` 绑 mousedown：阻止冒泡，拖动中按鼠标 Y 与各 `tr[data-book]` 中线比较 `insertBefore` 实时移动，mouseup 收集 DOM 行序写入 `sb_book_order` 并 `loadNovel()` 重排；容器加 `.dragging` 半透明。
- `app/style.css`：`.drag-grip{cursor:grab;color:var(--faint);user-select:none}`、`#nv-books tr.dragging{opacity:.55}`。
- 验证：`node --check` + 实机拖动目检。
