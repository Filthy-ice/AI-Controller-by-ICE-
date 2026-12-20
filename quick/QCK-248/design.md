Change: QCK-248
Version: v0.1
Spec-Hash: c626d41649799a478156fe4699089ba1abcd39c0c1eb235a6d46449ec66cab7f

# QCK-248 · Design

## 实现方案
- 仓库与分支：controller（`/home/zhanghaobing/骚冰控制器-rs`，main），基线 commit `3197d20`。
- 核心手法：cast 模块已经是 root 参数化的（`cast_dir(root)=root/.人物`），所以「把工坊的表搬进书目录」＝工坊调用方把 root 从 `style_root()` 换成**书目录**，cast 子模块（calls/age/refine/update/relation_audit/relations/reconcile/prompt_graph/scan_core/merge）的内部逻辑与签名一律不动——它们内部只会用这个 root 去 `anchor`/`load`/`save`/`hist_*`。
- 改动面（后端）：
  1. 新增 `crates/saobing-core/src/cast/workshop.rs`（`cast.rs` 里 `mod workshop; pub use workshop::*;`）：`store_root`、`resolve_anchor`、`ensure`/`try_ensure`、`file`、`anchor_of`、`store_of`、一次性复制迁移的内部 `migrate`。
  2. `cast/store.rs` 加 `delete_file_in(store_root, fn_path, hard, trash_root)`，`delete_file` 变包装；`cast/snapshots.rs` 加 `snap_restore_in`、`snap_delete_in`，原函数变包装。
  3. `novel/rt.rs` 的工坊 shim 改接工坊根：只接 `path`/`anchor` 的改成接 `name`（`style_cast_file/style_cast_load/style_cast_save/style_cast_delete_file/cast_hist_save/cast_hist_list/cast_hist_pick`），`cast_rollback_chapter/novel_cast_anchor/novel_cast_load/novel_cast_block/novel_cast_update` 内部换成 `workshop::ensure` 拿到的书目录；`style_cast_scan/style_cast_merge` 这类只拿到原书路径的，按路径反查它在工坊里属于哪本书（`workshop::owner_store`）后再以书目录为根。`style_cast_load_file/save_file` 是纯路径版，原样保留。
  4. `n06/novel_snapshot_before_write.rs`、`novel_refresh_prewrite.rs`、`novel_restore_prewrite.rs`：三件都改用工坊表路径（同一份表）。
  5. `n07.rs:405-418`：删章回退走工坊根。
  6. `n08/with_cast_in_import.rs`：所有 `&style_root()` 传参换成工坊 store_root；`ensure_import_cast_for_blueprint` 加 `no_cache` 参（调用点 :760 同传）。
  7. `n18/memory_ckpt.rs:601`：`cast_age_sync_book` 的 root 换工坊 store_root。
  8. `n18/snap_root.rs`：整本书保存点存/还原纳入 `<书目录>/.人物/`。
  9. `n01.rs`：删 `cast_on_delete_action` 与其 7 条单测；`novel_cast_on_delete` 改过渡实现（只回一句说明，不动任何表）。
- 为什么不改 cast 子模块：它们的 root 参数在文笔库语境里是「表放哪」，在工坊语境里换成书目录就是「工坊的表放哪」；改了签名会波及 `style/incremental.rs` 与 `style_ui.rs`，而本单要求文笔库侧零改动。
- 为什么迁移只复制不搬走：文笔库那份是段落素材库的按人筛资产（`style/incremental.rs` 按段落 book 路径 load/save），搬走会立刻让文笔库段落失去人物归属；用户要求的是「两边各有一份」，不是「只留工坊这份」。
- 可测性：迁移/隔离/删书/暂存根全部用临时目录（`std::env::temp_dir()` 下 `sb-workshop-*` 前缀）搭「假小说根＋假文笔库」，通过 `novel::rt::set_env` 或直接打 cast 公共函数验证；不启模型服务、不打真实书路径。
- 回滚：`git revert` 本单提交即可；迁移是纯复制，回滚后工坊目录里多出的副本不影响文笔库原件，文笔库继续用它自己那份。

## REQ-001 实现与验证
- `workshop::store_root(novel_root, name)`：`novel::book_dir(novel_root, name)` 存在（`is_dir()`）才返回 `Some`，否则 `None`（不创建目录）。工坊表文件＝`cast_file(store_root, anchor)`，即 `<书目录>/.人物/<anchor哈希>.json`。
- 保存点无需改代码：`snapshots.rs:7 snap_root(fn_path)` 取的是表文件的父目录，表在书目录里 → 保存点自然落 `<书目录>/.人物/保存点/<表文件哈希>/`。
- 历史：`hist_root(root, anchor)` 的 root 由工坊调用方传书目录 → 落 `<书目录>/.人物/历史/<anchor哈希>/`。
- 验证：新增单测断言 `workshop::file(...)`、`snap_root(表文件)`、`hist_root(store_root, anchor)` 三条路径都以书目录为前缀。

## REQ-002 实现与验证
- `workshop::resolve_anchor(novel_root, store_root, name)`：① `novel::meta(novel_root,name)["src"]` 非空 → `abspath(src)`；② 否则取 idea 里「导入自 …」的基名，扫 `cast_dir(store_root)` 里各表 json 的 `book` 字段匹配（照 `cast/book.rs:18-43` 同一条正则与比较口径，只把目录换成书目录）；③ 否则书目录存在时返回 `<书目录>/<书名>.txt`。全程不碰 `cast_dir(style_root)`。
- `rt.rs` 里凡是把 `style_root()` 传给 `cast::load/save/hist_*/cast_scan/cast_merge/delete_file` 的行全部改掉；改完工坊链路（`saobing-core/src/novel/**`）不再出现 `style_root()` 与 cast 读写同行的代码。
- 验证：静态自检脚本（落 `/tmp` 后执行）在 `crates/saobing-core/src/novel/` 搜 `style_root` 与 cast 相关调用，逐条列出命中（预期 0 条，`workshop.rs` 的迁移源单独核）；＋隔离 A/隔离 B 两条单测。

## REQ-003 实现与验证
- `workshop::try_ensure(novel_root, style_root, name) -> (Option<(PathBuf, PathBuf)>, Option<String>)`：
  1. `store_root` 取不到 → `(None, Some("没有这本书的目录"))`。
  2. `resolve_anchor` 得工坊钥匙；表文件已在 → 直接 `Some((store, anchor))`（纯读，零副作用）。
  3. 表不在 → 先按工坊钥匙在 `cast_file(style_root, anchor)` 找文笔库副本；找不到再走一次「文笔库目录的导入自兜底」（仅此迁移期允许读文笔库）；命中即 `migrate`，成功后返回 `(store, 复制源的 anchor)`，让工坊沿用同一把钥匙（表 json 的 `book` 字段跟着复制过来，之后 `resolve_anchor` 只扫工坊目录也能认出）。
  4. 三处都没表 → 返回 `(store, 工坊钥匙)`，调用方按「还没建表」处理。
- `ensure` ＝ `try_ensure(..).0`。
- `migrate(store, style_root, anchor)`：复制 ① 表 json（`copy_file_atomic`：写 `<dst>.tmp` 再 rename，绝不留半截）② `snap_root(源表)` → `snap_root(工坊表)` 整目录 ③ `hist_root(style_root, anchor)` → `hist_root(store, anchor)` 整目录（`copy_dir_tree` 逐文件 `std::fs::copy`，任一失败 `Err(说明)`，源文件只读不动）。复制前后不写、不删、不 chmod 文笔库任何路径。
- 验证：单测「迁移是复制」（sha256 前后比对表＋保存点＋历史三处）、「二次 ensure 幂等」（改文笔库内容→ensure 后工坊不变且文笔库也没被改）、「隔离 A」「隔离 B」。

## REQ-004 实现与验证
- `n01.rs`：删 `cast_on_delete_action`（:161-183）与其 7 条单测（:1285-1320）；`novel_cast_on_delete(name, _hard, _drop)` 保留签名，函数体换成过渡说明：「人物表在书目录里，随书一起进回收站／一起删除；文笔库自己那份不受影响」，不再调 `novel_cast_anchor`/`style_cast_file`/`style_cast_delete_file`/`_cast_hist_retire`，也不写活动日志里的删除结果（保留 `act_log` 一句去向说明）。
- `novel_delete`（`n01.rs:111-159`）本身不动：软删 `move_path(书目录 → 小说/回收站/<名>.<ts>)` 天然把 `.人物/` 一起搬走，hard `remove_dir_all(书目录)` 天然连表一起真删。
- 验证：单测两条——软删后工坊表出现在 `小说/回收站/.../.人物/` 且文笔库那份仍在原地；hard 后工坊表消失且文笔库那份仍在。

## REQ-005 实现与验证
- `cast::delete_file_in(store_root, fn_path, hard, trash_root)`：软删落 `trash_root/回收站/人物表.<ts>/`，hard 仍清 `snap_root(fn_path)` 与 `hist_root(store_root, book)`；`delete_file(store_root, fn_path, hard) = delete_file_in(store_root, fn_path, hard, store_root)`（文笔库调用方零改动）。
- `cast::snap_restore_in(fn_path, ts, trash_root)`（现函数形参里的 `style_root` 只用于暂存路径，保留包装）、`cast::snap_delete_in(store_root, fn_path, ts, hard, trash_root)` 同法。
- `rt.rs`：`style_cast_delete_file(name, hard)` 内部 `delete_file_in(&store, &fnp, hard, &novel_root())`；工坊保存点还原/删除同样传 `novel_root()` 当 trash_root。
- 验证：单测断言工坊表软删后出现在 `<假小说根>/回收站/人物表.<ts>/`，且 `<书目录>/回收站` 与 `<假文笔库根>/回收站` 都没有该次暂存目录。

## REQ-006 实现与验证
- `ensure_import_cast_for_blueprint(name, path, progress, stop, genre, no_cache)`：`no_cache==true` 时跳过 `has_people` 分支里那次 `novel_cast_audit_relations`，直接 progress「忽略缓存：跳过旧表复核，随后整本重建」并 `return`；调用点 `novel_import` 里把作用域内的 `no_cache` 传进去。
- 验证：静态自检核对函数形参、调用点传参、早退分支存在；`cargo build --offline` 保证签名贯通无漏传。

## REQ-007 实现与验证
- `n18/snap_root.rs::novel_snap_save`：在拷 `novel.json` 之后，把 `<书目录>/.人物`（若是目录）整树拷进 `<保存点>/.人物`，清单加 `"cast_files": n`（n＝表 json 份数），消息补「＋人物表 N 份」。
- `novel_snap_restore`：还原时若 `<保存点>/.人物` 存在 → 先把现 `<书目录>/.人物` 挪进 `<书>/回收站/回退剔除/<ts>/人物表/` 留底，再从保存点拷回；不存在 → 说明里写「那个点还没有工坊人物表」，不动现表。
- 验证：单测走一遍「改表→存保存点→再改成别的→还原」后工坊表内容＝保存点那份；＋保存点目录里存在 `.人物/` 前缀路径。

## REQ-008 实现与验证
- 事实核对结论：`novel_list` 的章数/字数只来自 `novel::chapters`＝`<书>/章节/*.md`（`novel.rs:247-258`），`.人物/*.json` 不会被算进去；`novel_snap_*` 用 `list_md` 只取 `.md`，也不受新增目录影响。故本单只在单测里锁住这个结论，不加额外排除代码。
- 验证：单测在书目录里造 `.人物/测试书甲.json`，断言 `novel::chapters` 长度不变、`rt::novel_list()` 的 `words/chapters` 不把它计入。

## REQ-009 实现与验证
- 本单不改 `style/**`、`style_ui.rs`、`cast_ui.rs`、`app.js`、`dialog.js`、`novel_ui.rs`；`cast` 侧只新增 `_in` 版本与 `workshop.rs`，原函数行为逐路径不变。
- 验证：`git diff --name-only` 结果里不得出现上述路径（静态自检核对）；`cargo test --offline --workspace` 里文笔库既有 cast/段落用例（含 `cast.rs` 底部两条表存取用例）全绿即为零回归证据。

## REQ-010 实现与验证
- 下一单实施（本单只登记要求，不动文件）：`novel_ui.rs` 的 `cast_file`（:22-31,:139-173）、`delete_residue`（:384-414）、`cast_*` 作业（:807,:860-955,:1142）改接工坊根；摘掉 :324 的 `novel_cast_on_delete` 调用并把后端过渡实现一并删除；`cast_ui.rs` 按表文件路径前缀（`小说/` 还是 `文笔库/`）判定 `delete_file_in`/`snap_*_in` 的暂存根；`app.js` 去掉 `#dlg_drop_cast` 勾选与 `delArgs.drop_cast`；`dialog.js` 的 `delete_confirm` collect 去掉 `drop_cast`；删书清账文案改「人物表随书一起进回收站；文笔库自己那份不受影响」。
- 验证：前端单跑 `node --check crates/saobing-app/app/app.js`＋前端静态自检＋真机点选；本单不执行，故状态留 todo。

## REQ-011 实现与验证
- 四条命令各为独立验证条目（不用 shell 串联，输出全部落 `/tmp/qck248-core-*.log`）：V-001 `cargo test --offline --workspace`（≥280 passed 且 0 failed：基线 279 − 删 7 ＋ 新增 ≥8）、V-002 `cargo fmt --all -- --check`、V-003 `cargo build --offline --workspace`、V-004 静态自检脚本（工坊链路 `style_root()` 读写人物表命中数＝0、文笔库/前端文件零 diff、`_in` 版本存在）。
- 单测全部脱敏：书名「测试书甲/乙」、人物「人物甲/乙」、年龄写「X岁」或具体数字，临时目录前缀 `sb-workshop-`。

## 影响与回滚
- 影响：工坊写章/导入/删章/删书不再改 `文笔库/.人物/`；工坊首次访问某本书时会多出一份复制来的表（磁盘占用增加，可整目录删）；删书不再产生「文笔库回收站里孤儿人物表」；整本书保存点体积增加（含 `.人物/`）。
- 不影响：文笔库段落按人筛、称呼回填、`style_cast_scan`（文笔库入口）、`cast_reextract`/`cast_age_recheck` 的语义口径、关系/年龄的模型判定规则、导入缓存归属。
- 已知中间态（交前端单收口）：`saobing-app` 仍有以文笔库根直调 cast 的入口（`novel_ui.rs:22,139,384,900-960,1142`），且 `novel_ui.rs:324` 还在调过渡版 `novel_cast_on_delete`；`novel::style_cast_scan(path,..)` 在路径反查不到工坊归属时返回「这本书没在工坊建过表」的失败说明，前端单会改成按书名传参。
- 回滚：`git revert <本单提交>`；无删除用户数据、无格式变更；工坊目录里已复制出的 `.人物/` 副本可手工删除，文笔库原件全程未动。
