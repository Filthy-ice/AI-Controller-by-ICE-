Change: QCK-250
Version: v0.1
Spec-Hash: 311bd2c85ef21315f0359258ae29c77209156a69dad91caab6b510338306506f

# QCK-250 · Design

## 实现方案
- 仓库与分支：controller（`/home/zhanghaobing/骚冰控制器-rs`，main），基线 commit `88b1713`。
- 改动文件四个：`crates/saobing-core/src/novel/n08/novel_import_cache.rs`（新增 2 个函数）、`crates/saobing-core/src/novel/n01.rs`（新增 3 个函数＋hard 分支改造＋hard 专用拼消息函数）、`crates/saobing-app/src/novel_ui.rs`（`delete_residue` 增一项计数与文案）、`crates/saobing-app/app/app.js`（删前文案补两句）。
- 为什么分两段清而不是给未知条目补登记：未知归属的定义就是「索引没登记」，程序拿不到它的书名/原书路径，只能整体清掉。彻底删除的语义是「这本书的旧结果不可能再被复用」，所以宁可让别的书重花一次提取时间，也不留可能复活旧切章的条目（REQ-001 取舍，写进消息）。
- 为什么用路径分量前缀：`Path::starts_with` 按分量比较，`<小说根>/测试书甲` 不是 `<小说根>/测试书甲乙/.人物/x.json` 的前缀分量；字符串 `starts_with` 会把《测试书甲》的备份判给《测试书甲乙》，反之会让《测试书甲》吃掉《测试书甲乙》的备份并删掉它（REQ-004 硬要求）。
- 缓存侧新函数（全在既有 `root` 参数约定内，测试只打临时目录）：
  1. `fn purge_book_total_in(root, book, src) -> (usize, u64, usize, u64)`：空归属先返回四个 0；否则 `purge_for_in` ＋ `clear_unknown_in` 串起来。
  2. `pub fn import_cache_purge_book_total(book, src)`：用 `cache_root()` 调上面那个。
- n01 侧新函数：
  1. `fn cast_trash_matches(trash_root, novel_root, name) -> Vec<PathBuf>`：扫 `trash_root` 下 `人物表.` 开头的目录，读 `还原说明.txt` 找 `原位置：` 行，`Path::new(loc).starts_with(novel_root.join(name))` 判定。
  2. `fn cleanup_cast_trash(name) -> usize`：对匹配项 `remove_dir_all`，返回成功删除份数。
  3. `pub fn novel_cast_trash_count(name) -> usize`：只读计数，给 `delete_residue` 用。
  4. `fn hard_delete_note(msg, owned, owned_bytes, unknown, unknown_bytes, trash, casts) -> String`：hard 专用拼账，0 项不拼片段，带后果说明；`cache_purge_note` 原样留给 soft 分支。
- hard 分支新顺序（`remove_dir_all` 成功后）：`cleanup_book_trash` → `cleanup_cast_trash` → `import_cache_purge_book_total` → `hard_delete_note`。soft 分支（`n01.rs:143-158`）逐字不动。
- `delete_residue` 复用现成 arm 结构，只加 `let cast_trash = novel::novel_cast_trash_count(name);`、json 加 `"cast_trash"`、`msg` 补两句；仍然只回计数，不读表内容（`cast::workshop::load_book` 已只取 `people`/`edges` 数组长度）。
- 前端：`app.js` 的 `residue` 模板串补 `c.unknown` 与 `rs.cast_trash` 两项并加后果说明；`confirmDeleteBox`（`app.js:621`）与按钮 DOM 一律不动。
- 可测性：`purge_book_total_in`、`cast_trash_matches`、`hard_delete_note` 都是纯函数/仅盘上判断，测试用 `std::env::temp_dir()` 下 `sb-impcache-*`、`sb-casttrash-*` 目录；不调 `novel_delete`（它经 `Paths::detect()` 打开真实缓存索引，违反只用临时目录的规矩，沿用 QCK-248 先例）。
- 回滚：`git revert` 本单提交即可——hard 分支回到「只清归属缓存、不碰人物表备份」的旧行为，已删掉的东西不回得来但无任何结构变更。

## REQ-001 实现与验证
- `purge_book_total_in` 先 `purge_for_in(root, book, src)`（删归属命中并回写索引），再 `clear_unknown_in(root)`（删盘上有、索引无的旧 `.dat`，不动索引；此时索引里已无这本书的条目）。返回 `(n, bytes, u, ub)`。
- 公共入口 `import_cache_purge_book_total` 用 `cache_root()`；`novel_delete` hard 分支改调它。
- 验证：单测 `彻底清同时干掉未知归属且别本保留`（三条 `.dat`＋一条未登记旧档，断言归属两条与未知一条被删、别本条目与它的索引登记仍在、二次调用四个 0）。

## REQ-002 实现与验证
- 函数开头 `if book.is_empty() && src.is_empty() { return (0,0,0,0); }`，与 `purge_for_in:303` 同口径兜底，且额外保证不进 `clear_unknown_in`。
- 验证：单测 `空归属兜底不碰未知条目`（空书名空路径调用后未知 `.dat` 仍在、索引字节不变）。

## REQ-003 实现与验证
- 只在文件里新增两个函数，不改任何既有函数体；`import_cache_purge_for`/`clear_in`/`info_in` 调用点与语义零变化。
- 验证：既有用例（`按书清只删这本书不碰别本与未知归属`、`三种清理范围各自口径`、`索引损坏或缺失时清单照常且不panic`）原样通过；静态自检比对 `git diff` 里这些函数所在行未被改写。

## REQ-004 实现与验证
- 判据链：`read_dir(trash_root)` → `file_name` 以 `人物表.` 开头 → `path.is_dir()` → `read_to_string(path/"还原说明.txt")` → `lines().find_map(|l| l.strip_prefix("原位置："))` → `trim()` 非空 → `Path::new(loc).starts_with(novel_root.join(name))`。任一环节失败即 `continue`（跳过不删）。
- 只把匹配到的目录 `PathBuf` 放进返回值；说明正文（含书名、人数、关系数）不读进消息、不写日志、不进证据。
- 验证：单测 `人物表备份按原位置分量前缀归属` 在临时目录里造四个备份目录：原位置在《测试书甲》下（命中）、在《测试书甲乙》下（不命中，前缀陷阱）、在假文笔库根下（不命中）、说明缺失或无该行或路径为空（不命中）；断言只返回命中那一个。

## REQ-005 实现与验证
- `cleanup_cast_trash(name)` 对 `cast_trash_matches(&novel_root().join(TRASH), &novel_root(), name)` 逐个 `remove_dir_all`，成功计数（备份是目录，不做 `remove_file` 分支）。
- `novel_delete` hard 分支按「书目录 → 根回收站 → 人物表备份 → 缓存两段」顺序清理；soft 分支整段不动（还原能力依赖它）。
- 验证：静态自检在 `novel_delete` 函数体内取 hard/soft 两段，断言 hard 段含 `cleanup_cast_trash(` 与 `import_cache_purge_book_total(`、不含裸 `import_cache_purge_for(`；soft 段仍含 `import_cache_purge_for(` 且不含 `clear_unknown`/`cleanup_cast_trash`。

## REQ-006 实现与验证
- `hard_delete_note` 逐段 `if x > 0 { push_str("；…") }`，段序：根回收站旧备份 → 人物表备份（附「不可还原」）→ 归属缓存（带 `import_cache_bytes_text`）→ 未知归属缓存（带字节与「别的书会重新提取一次（只花时间，不丢书稿）」）。全 0 时消息末尾无多余分隔符。
- 验证：单测 `彻底删账消息零项不多加分隔符` 断言三种拼装的有无与不含正文；真机消息只在冒烟里看数字，不打印真实内容。

## REQ-007 实现与验证
- arm 内 `let cast_trash = novel::novel_cast_trash_count(name);`；`json!` 增加 `"cast_trash": cast_trash`；`msg` 追加「回收站里这本书的人物表备份 K 份」与「无法归属的旧缓存 U 条（勾彻底删除时一并清掉）」。
- 该 arm 仍全程只读（`import_cache_info`、`cast::workshop::load_book`、两个计数函数），不删任何文件。
- 验证：真机只读冒烟调 `delete_residue` 取 `cache.count/bytes/unknown`、`cast.*`、`trash`、`cast_trash` 数字入证据附件；静态自检确认 arm 内无删除调用、无表内容字段。

## REQ-008 实现与验证
- 只在 `residue` 模板串里补两项与一句后果，软删那句原文不动。
- 静态自检：统计 `app.js` 中 `type="checkbox"` 数量与 `dlg_hard` 出现次数与基线一致（未新增勾选框）；`git diff` 不触碰按钮渲染与 `confirmDeleteBox` 定义。

## REQ-009 实现与验证
- `cargo test --workspace` → `/tmp/qck250-test.log`；`cargo build` → `/tmp/qck250-build.log`；`cargo fmt --check` → `/tmp/qck250-fmt.log`；`python3 /tmp/qck250-assert.py` → `/tmp/qck250-assert.log`。
- 静态自检六条逐项 PASS/FAIL 并给出命中行；任一 FAIL 视为门禁不过。

## REQ-010 实现与验证
- 新增代码只读路径与说明文件的路径行；缓存侧只碰 `.dat` 与 `index.json` 的存在性与字节数；`delete_residue` 只回计数。
- 冒烟前查 `novel_job_status`/`style_job_status` 空闲（`/run/user/1000/saobing-controller.sock`），只调只读 op，不对真实书执行删除；8083/8089 进程不碰。
- 验证：证据附件只含路径、计数、字节、布尔；`sdd scan`/`tools/check_staged.py` 敏感信息门禁通过。
