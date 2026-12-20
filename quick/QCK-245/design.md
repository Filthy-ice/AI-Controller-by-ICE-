Change: QCK-245
Version: v0.1
Spec-Hash: 424bc0376b16831e39cfc79a47aa6f27b74a77996cd6ce845802727255247e27

# QCK-245 · Design

## 实现方案
- 仓库与分支：controller（`/home/zhanghaobing/骚冰控制器-rs`，main），实现基线 commit 9955967 ＋ QCK-244 落地后的工作树。
- 分两派：
  - T-001（本派）＝后端：`crates/saobing-core/src/novel/n08/novel_import_cache.rs`（归属索引＋清单/清理）、`crates/saobing-core/src/novel/n08/with_cast_in_import.rs`、`crates/saobing-core/src/novel/n08/novel_extract_material.rs`、`crates/saobing-core/src/novel/n10.rs`（三个写缓存点后登记）、`crates/saobing-core/src/novel/n01.rs`（删书清账＋回收站判据抽取）、`crates/saobing-app/src/novel_ui.rs`（三个 op＋只读名单）。对应 REQ-001/002/003/005。
  - T-002（下一派）＝前端：`crates/saobing-app/app/app.js`、`crates/saobing-app/app/dialog.js`。对应 REQ-004/005。本派不动 `crates/saobing-app/app/`。
- 可测性总原则：所有缓存内部函数一律带 `root: &Path` 参数（`index_path_in`/`load_index_in`/`save_index_in`/`note_owner_in`/`info_in`/`unknown_in`/`purge_for_in`/`clear_all_in`/`clear_unknown_in`/`clear_in`/`scan_dats_in`/`dat_path_in`/`dat_size_in`），公共 API（`note_cache_owner`/`import_cache_info`/`import_cache_unknown`/`import_cache_purge_for`/`import_cache_clear`）只是用 `cache_root()` 套一层。单元测试只调 `_in` 变体打 `std::env::temp_dir()` 下的临时根，绝不读写真实 `~/.cache/modelcontrollerrs`。
- 导出链无需补：`n08.rs:168/185` 与 `novel.rs` 都是 `pub use ...::*` glob，新增公共函数自动经 `novel::` 暴露（已实测 `cargo check` 通过）。
- 脱敏：代码注释、测试、SDD 一律用 测试书甲/乙、第N章、X岁 占位，不含真实书名/人名/剧情。

## REQ-001 实现与验证
- 索引落点：`<cache_root>/novel-import/index.json`，形状 `{"version":1,"entries":[{"kind","key","book","src","ts","bytes"}…]}`；`ts` 用 Unix 秒（`now_ts()`，`SystemTime::now().duration_since(UNIX_EPOCH)`，取不到记 0），全模块统一该口径（不用 `stamp()` 字符串，避免清单里还要再解析）。写盘走 `index.json.tmp`→rename，失败静默。
- `write_cache` 由 `()` 改为返回 `bool`（rename 成功才算写盘成功，失败时清掉遗留 `.tmp`）；`save_split_cache`/`save_material_cache`/`save_style_cache` 相应返回 `bool`（调用点原有写法兼容，忽略返回值不报警）。
- `note_cache_owner(kind,key,book,src)`：先 stat `<root>/<kind>/<key>.dat` 取实际字节数，取不到（写盘没成功/文件已不在）就直接返回，不登记；命中则按 `(kind,key)` upsert（同键覆盖旧条目，索引不涨条数）。全程吞掉 IO 错误，绝不 panic、绝不影响导入作业。
- 登记时机（写盘成功后）：
  1. `with_cast_in_import.rs` 切章点：`save_split_cache(...) == true` 后 `note_cache_owner("split", &split_cache_key(&text, 4000), &name, path)`——键公式抽成 `pub fn split_cache_key`，`load_split_cache`/`save_split_cache` 复用它（与原 `SHA256("split-v1|{n}|{全文}")` 完全一致，旧缓存键不变、命中不受影响）。
  2. `novel_extract_material.rs` 提料点：`ask` 闭包前算一次 `cache_src = novel_meta(name)["src"]`，`save_material_cache(&ckey,&r.text)` 并入原条件链后 `note_cache_owner("material",&ckey,name,&cache_src)`。
  3. `n10.rs` 文笔点：`save_style_cache(&style_ckey,&data)` 成功后 `note_cache_owner("style",&style_ckey,name,src)`，src 同样取 `novel_meta(name)["src"]`（取不到给空串）。
- 验证：`cargo test --offline --workspace` 中 `登记后清单能列出归属与字节`、`未登记的旧缓存标未知归属且书名为空`、`同键重复登记只留一条`、`索引损坏或缺失时清单照常且不panic` 四条覆盖；断言清单返回体不含写入的占位正文（`info.to_string()` 不含正文串）以证明只出元数据。

## REQ-002 实现与验证
- `purge_for_in(root,book,src)`：读索引 → 命中条件＝`entry_owned_by(e,book,src)`＝「e.book 非空且等于 book」或「e.src 非空且等于 src」（空值不匹配，故未知归属永不被删）；命中即累加字节、`remove_file` 对应 `.dat`、从索引剔除；`book` 与 `src` 全空直接 `(0,0)` 返回；有剔除才回写索引。公共包装 `import_cache_purge_for(book,src)->(usize,u64)`。
- `n01.rs::novel_delete`：进函数（书目录确认存在之后、任何删挪动作之前）取 `src = novel_meta(name)["src"]`——软删会把目录整个挪走，索引里的 src 必须提前拿到。两个成功分支末尾各调一次 `import_cache_purge_for(name,&src)`，再经 `cache_purge_note(msg,n,bytes,unknown)` 追加清账：`n>0` 才追加「；导入缓存已清 N 条（X B/KB/MB）」，`import_cache_unknown()>0` 才追加「；另有 N 条未知归属的导入缓存没动，可在设置页「导入缓存」里清」；两者皆 0 时消息与改动前逐字节相同（不多余分隔符）。hard 分支原有的「同时清理根回收站旧备份 N 项」文案保持不变，清账接在其后。
- 失败路径不碰缓存：`!d.is_dir()` 早退、`remove_dir_all`/`move_path` 的 `Err` 分支都直接返回 `os_err`，不调 purge。
- `novel_book_trash_count(name)->usize`：把原先内联在 `cleanup_book_trash` 里的判据抽成共用私有函数——`is_book_trash_name(fname,name)`（纯字符串形状判断：`{name}.` 前缀 ＋ 尾部 15 位/'-'@8 或 11 位/'-'@4）与 `book_trash_matches(roots,name)`（按给定根列举）；`book_trash_roots()` 给出两个真实根。`cleanup_book_trash` 改为复用 `book_trash_matches`（删除逻辑不变、不复制判据），`novel_book_trash_count` 只数不删。
- 验证：`按书清只删这本书不碰别本与未知归属`（另一本与未知归属的 `.dat` 仍在、返回条数/字节正确、重复清返回 (0,0)、空参不误伤）；`回收站备份名的形状判据`、`临时回收站只数这本书的旧备份项`（临时目录造 `<测试书甲>.<两种时间戳形状>` ＋ `.md`/`备份`/另一本书名等不匹配项，断言计数；因 `novel_book_trash_count` 依赖全局 `novel_root()`，改测可注入 roots 的 `book_trash_matches` 与纯判据函数，公共包装只做 roots 组装）。

## REQ-003 实现与验证
- `import_cache_info()->Value`：`scan_dats_in` 遍历 `split`/`material`/`style` 三目录的 `*.dat`（`.tmp` 与其他扩展名忽略），与索引合并成 rows `{kind,key,book,src,ts,bytes,known}`，按 `kind → book → key` 排序；索引缺项标 `known:false` 且 book/src 为空串；返回 `{ok:true,rows,total,total_bytes,unknown}`。只读、只含元数据。
- `import_cache_clear(scope,book,src)->(usize,u64,String)`：`all`＝`clear_all_in`（删三目录全部 `.dat`＋遗留 `.tmp`＋整个 index.json，消息里带「含未知归属 N 条」）；`unknown`＝`clear_unknown_in`（只删没登记的 `.dat`，索引不动）；`book`＝`purge_for_in` 后附「另有未知归属 N 条没动，可在设置页「导入缓存」里清」；其他 scope 返回 `(0,0,"不认识的清理范围：X")`。字节数经 `import_cache_bytes_text` 格式化（B/KB/MB）。三个 scope 都 SHALL NOT 触碰书目录、人物表、归档包。
- UI 落点（`novel_ui.rs::novel_sync`）：
  - `read_only` 名单（原 :212-224）追加 `"import_cache_info"`、`"delete_residue"`；`import_cache_clear` 不入名单（归档书要先回档才能清，与其他写操作一致）。
  - `"import_cache_info" => novel::import_cache_info()`。
  - `"import_cache_clear"`：`scope = p["scope"]`（缺省 `unknown`）白名单校验（非法直接 `fail`）；`scope=="book"` 时 `name` 必填、src 取 `novel::novel_meta(name)["src"]`；返回 `{ok:true,count,bytes,msg}`。
  - `"delete_residue"`：`name` 必填；`{cache:{count,bytes,unknown}, cast:{has_table,people,edges}, trash, msg}`——缓存条目按 `row.book==name || (src 非空且 row.src==src)` 从 info 里过滤（未知归属不计入这本书），人物表用 `cast::anchor(&novel_root,&style_root,name)` ＋ `cast::load(&style_root,&anchor)` 数 `people`/`edges`（无表一律 0），`trash` 用 `novel::novel_book_trash_count(name)`；`msg` 是一行给确认框直接用的中文账目。
- 验证：`三种清理范围各自口径`（unknown 只清未知、book 按书名清并提示未知归属、all 全清含未登记且索引消失、非法 scope 不动盘）＋`索引损坏或缺失时清单照常且不panic`（损坏/缺失索引下 info 仍把 `.dat` 列为未知归属）覆盖后端语义；UI arm 由 `cargo check/test --offline --workspace` 编译与既有 novel_ui 测试守护（本派不做真机点击）。

## REQ-004 实现与验证
- 本派不实现、不改前端，仅锁定接口契约给 T-002：`delete_residue` 供删书确认框列账（`cache.count/bytes`、`cast.has_table/people/edges`、`trash`），`delete_book` 继续传 `drop_cast`（后端 `novel_ui.rs:321` 已支持，默认不勾＝`None`＝既有自动口径）；`import_cache_clear {scope:"book",name}` 供导入表单「忽略缓存，重新提取」勾选在起作业前按书清；`import_cache_info` ＋ `import_cache_clear {scope:"all"|"unknown"}` 供设置页「导入缓存」行（刷新清单／清空全部／只清未知归属，清空走按钮二次点击式确认）。
- T-002 验收：`node --check crates/saobing-app/app/app.js` 通过 ＋ 真机三处入口可见可用（由 leader 另派验收）。

## REQ-005 实现与验证
- 测试全部放在被测模块的 `#[cfg(test)] mod tests`：缓存用例 6 条在 `novel_import_cache.rs`，回收站判据 2 条在 `n01.rs`；临时根用 `std::env::temp_dir().join(format!("sb-impcache-{}-{}", std::process::id(), tag))` 形式，开头 `remove_dir_all` 清历史、结尾 `remove_dir_all` 收干净；占位书名 测试书甲/乙，正文用「占位内容」一类假串，不读任何真实书。
- 既有断言一律不放宽：`save_*_cache` 只改返回类型不改键公式与写盘时序（`.tmp`→rename），旧缓存仍能命中；`novel_delete` 的失败返回、hard 分支原有文案、`novel_cast_on_delete` 完全未动。
- 验证命令：`cargo fmt --all` → `cargo test --offline --workspace`（全量日志 `/tmp/qck245-test.log`）→ `cargo build --offline`（`/tmp/qck245-build.log`）→ `cargo fmt --all -- --check`（`/tmp/qck245-fmt.log`，退出码 0）。

## 影响与回滚
- 涉及仓库/文件：controller 六个 Rust 文件（见「实现方案」）；`crates/saobing-app/app/` 零改动（`git status --porcelain` 核验）；无新增依赖、无数据库/共享配置变更。
- 兼容性：旧 `.dat` 键公式与内容格式不变，历史缓存在本次改动后仍会被命中（只是清单里标为未知归属）；`index.json` 是新增文件，缺失/损坏时清单退化为「全部未知归属」、清理退化为只按 `.dat` 存在性判断，不影响导入与删书。
- 数据影响：删书会额外删除归属这本书的缓存 `.dat`（这是用户授权的行为）；`import_cache_clear scope=all` 会删全部导入缓存与索引——都不碰小说正文、人物表、归档包。
- 回滚：`git checkout -- <六个文件>` 即回到改动前行为（索引文件残留无害，可手工删 `index.json`）；不需要数据迁移或反向脚本。

## 验证层次
- 本地离线：`cargo fmt --all -- --check`、`cargo test --offline --workspace`、`cargo build --offline`（V-001）；`node --check`（V-002，属 T-002 前端范围）。
- 无 Mock/跨仓契约/沙箱/生产写操作；不重启服务、不碰 8083/8089、不做真机点击验收。
- 业务验收（重新导入是否还瞬间弹出文笔、残留清单是否与设置页一致）待 T-002 落地后由用户在真机确认，本派不记录 VERIFIED/ACCEPTED。
