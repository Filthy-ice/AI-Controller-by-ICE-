Change: QCK-009
Version: v0.1
Spec-Hash: 71684fc7c7eb876cb510275e9575a3adcf3db593c3cbd04e2c4b652dde01cd18

# QCK-009 Design

## REQ-001 实现与验证
- `app/index.html`：工具条删除 `data-nv="export"` 按钮；`#nv-books` 操作列表头宽度 64→96px。
- `app/app.js`：抽 `exportBook(book)`（formBox 默认 `/tmp/<book>.txt` → `novel_sync export`）；`onNvAct('export')` 改调它；`loadNovel` 行操作列在进入按钮前加导出图标按钮 `data-book-export`（`ICONS.export`）并绑定点击（stopPropagation）；`data-book-export` 点击不触发行选择/双击。
- 验证：`node --check` + 实机点某行导出按钮看弹框。

## REQ-002 实现与验证
- 仅挪动入口，不改后端与其它入口；`node --check`。
