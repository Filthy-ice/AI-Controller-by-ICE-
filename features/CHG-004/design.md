Change: CHG-004
Version: v0.3
Spec-Hash: 1e8db0b3d7c255d721e6f6416f39cc71ff831ef0cc95104786c22fc697e4e897

# CHG-004 Design

## REQ-001 实现与验证
- `app/app.js` `exportBook(book)`：先 `call('file_pick', {title:'选择导出到的文件夹', dir:true})`（取消即中止）；再 `formBox('导出 · '+book, [已选文件夹(dir=所选路径), 格式(fmt select), 按章拆分(split check)])`；确定后 `out = split&&fmt!=="epub" ? "<文件夹>/<书名>" : "<文件夹>/<书名>.<ext>"`，调 `novel_sync {op:'export', name, out, format, split}`。行内/右键/详情顶栏导出都走它。
- 验证：`node --check` + 实机点行内导出看下拉。

## REQ-002 实现与验证
- `crates/saobing-app/src/lib.rs` `file_pick`：支持 `dir:true` → zenity `--file-selection --directory`（不传 dir 时保持原文件过滤）。
- `crates/saobing-core/src/novel/n08.rs`：抽出 `_export_chapters(name) -> Vec<(标题, 正文)>`；`novel_export` 改为 `novel_export_as(name, out, "txt", false)`；新增 `novel_export_as`、`_export_txt/_export_md/_export_html/_export_chapter_html/_export_epub`，手写 `_crc32/_zip_store`（store 不压缩，mimetype 第一条）；路径按扩展名/目录规则归一。
- `crates/saobing-app/src/lib.rs` `export` 分支改调 `novel_export_as(name, out, format, split)`。
- 验证：本机用真实书导出 txt/md/html/epub 到 /tmp，检查文件非空、EPUB 用 python zipfile 列出条目并读 content.opf。

## REQ-003 实现与验证
- `novel_export_as`：`split && fmt != "epub"` 时把 out 归一为目录（若为文件或带 txt/md/html 扩展名则去扩展名），逐章写 `{:03}-{安全标题}.{ext}`；返回拆分个数与目录。EPUB 忽略拆分。
- 验证：导出 split 到 /tmp 目录检查文件数=章数。

## REQ-004 实现与验证
- `novel_export` 包装保持旧签名；`cargo test --offline --workspace` 回归。
