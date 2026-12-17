Change: CHG-003
Version: v0.1
Spec-Hash: 6e8fe236f5839dbfbe18d024fb839da91117e7b9ca2ee6851e6f8dcb85709e8e

# CHG-003 Design

## REQ-001 实现与验证
- `app/index.html`：人物表 tabpane 内删除 `.cast-grid` 左栏「有表的书」面板与 `data-cast="refresh"` 按钮，右栏 `.col-stack`（人表/关系表）直接放面板里占满宽度。
- `app/app.js`：`loadNovelCastTab` 改为按 `pendingCastBook || curBook || activeBook()` 在 `style_view.casts` 中匹配当前书：命中则 `loadCastFile(hit.file)`（切换前若 `castDirty` 先 `saveCast`）；未命中清空表并显示提示；不再调用 `loadCastList`（删除该函数与 `castRows`）。`onCastAct('kill')`/`refresh` 改走 `loadNovelCastTab()`；`onCastAct/onCastRowAct` 无表提示改为「这本书还没建人物表…」。
- 验证：`node --check` + 实机目检。

## REQ-002 实现与验证
- `app/style.css`：删除/停用 `cast-grid` 对人物表的双栏布局（两表全宽）；`.edit-tbl` 保持自适应宽度；`tauri.conf.json` 主窗口 `minWidth` 980→1100、`minHeight` 640→700。
- 验证：实机把窗口缩到最小看两张表是否完整显示。

## REQ-003 实现与验证
- `crates/saobing-app/src/lib.rs` `novel_view`：对 `books` 每个书补 `has_cards`（书目录下 设定卡/人物状态/前情摘要/故事线 任一存在且非空）与 `has_cast`（`cast::list(style_root)` 中存在 title==书名 或 book 路径基名匹配书名/txt 名）。
- `app/index.html` `#nv-books` 表头加「记忆卡」「人物表」两列；`app/app.js` `loadNovel` 行模板加两格（有/无 badge），空行 colspan 6→8。
- 验证：`cargo test --offline --workspace` + 实机目检。
