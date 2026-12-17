Change: CHG-002
Version: v0.2
Spec-Hash: fe76f660c1950dc53f7fa1eff10b2ff8be4970e039b8568ba09cab378783124f

# CHG-002 Design

批准基线：`CHG-002@v0.1`。

## REQ-001 实现与验证
- `app/index.html` 作品列表面板：只删去工具条上的 `data-nv="enter"` 按钮；`data-nv="new"/"import"/"root"/"dir"/"export"/"delete"` 与 `#nv-root` 显示保持原样；表格行尾保留 `data-book-open` 进入按钮。
- 行右键菜单、双击进入、详情顶栏动作保持不变；整体按键重排留待后续变更。
- 验证：`node --check` + 实机目检。

## REQ-002 实现与验证
- `crates/saobing-app/src/lib.rs` 新增 dispatch `file_pick`：调本机 `zenity --file-selection`，带标题与文本文件过滤（`*.txt *.md`），返回 `{ok, path}` 或取消 `{ok:false, cancel:true}`。
- `crates/saobing-app/src/main.rs` `is_desktop_local` 加 `"file_pick" => true`，确保在界面进程（有显示环境）执行，不被转发给无 DISPLAY 的常驻服务。
- `app/app.js` `act === 'import'`：先 `call('file_pick', {title})`，取消直接 return；选到文件后 `formBox` 表单预填路径与书名（文件名去扩展名），其余选项（类型、导入逐章读、总结文笔格式）不变，再提交 `novel_job(kind=import)`。
- 验证：`node --check` + `cargo test --offline --workspace` + 实机点一次导入取消与选中（不真导）。

## REQ-003 实现与验证
- `app/index.html`：文笔库页删除 `.tabs` 与 `#stab-cast`，仅留 `#stab-items` 内容；把人物表面板整块移到小说工坊详情页，新增子标签 `data-sub="cast"` 与面板 `data-pane="nv" data-val="cast"`（保留原元素 id）。
- `app/app.js`：移除 `curStab`/`.tab` 切换逻辑（`loadStyleTab` 只做文笔条目）；新增 `loadNovelCastTab()` 复用原 cast 分支（`style_view` → `loadCastList` → `pendingCastBook` 选中本书或提示建表）；`showSub('nv','cast')` 时调用；`openBookCast()` 改为 `pendingCastBook = bk; showSub('nv','cast'); loadNovelCastTab();`；`openBookDetail` 若当前停在人物表子标签则按新书刷新；`PAGES.style.sub` 去掉「人物表与关系图」。
- 验证：`node --check` + 实机目检（详情页人物表子标签、文笔库只剩文笔）。

## REQ-004 实现与验证
- 后端仅新增 `file_pick` 命令，其余不动；`cargo test --offline --workspace` 全绿。
