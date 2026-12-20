Change: QCK-253
Version: v0.1
Spec-Hash: 88ca0099143222c1a0c1371a357b0201c783fd21ca9ed7a3f6f1aabd9edc1653

# QCK-253 · Design

## 实现方案
- 仓库／分支：controller `/home/zhanghaobing/骚冰控制器-rs`，main，基线 HEAD `4866472`。
- 改动面：`crates/saobing-core/src/cast/workshop.rs`（砍迁移＋新增 `stash_for_rebuild`＋测试）、`crates/saobing-core/src/novel/n08/with_cast_in_import.rs`（导入链路留底与续扫口径＋预扫显式提示＋测试）、`crates/saobing-app/src/novel_ui.rs`（原书 txt 守卫抽成可测函数＋`novel_detail` 带回引导文案）、`crates/saobing-app/app/app.js`（两处文案＋优先用后端引导文案）、注释性文档同步：`crates/saobing-core/src/cast.rs`、`crates/saobing-core/src/novel/rt.rs`。
- 不动：`ensure_local`／`load_book_local`／`file`／`delete_book`／`read_table`／`owner_store`；`hist_*`、`snap_*` 本体；`cast_scan` 停止时存进度档的行为；文笔库侧全部链路。
- 每个需求的小节见下；验证命令见 `traceability.json`。

## REQ-001 实现与验证
`ensure_report` 由「书目录在 → 解析钥匙 → 有表就返回 / 无表且 `.人物/` 不在就迁移 sources」压成三步纯读：
1. `store_root` 不在 → `(None, Some("《名》的书目录不存在，工坊人物表没处放"))`；
2. `resolve_anchor` 解析不到 → `(None, Some("《名》找不到工坊人物表的钥匙"))`；
3. 主表 json 在 → `(Some((store, anchor)), None)`；不在 → `(Some((store, anchor)), Some(guide_no_cast(name)))`。
`guide_no_cast` 是新私有辅助，产出含「给这本书建人物表／原书 txt 不在／不会拿文笔库旧表顶替」三要素的一句。原 `.人物/` 分支被第 3 步覆盖（无表＝引导，不复制），守卫语义（不复活）等价保留并由既有用例「人物目录已存在但表不在时不再迁移」「软删/真删工坊表后重新打开不复活」继续钉住。
`migrate` 删除（全仓 grep 确认唯一调用方就是 `ensure_report`）；`copy_dir_tree`/`copy_file_atomic` 随之无调用方一并删除；`book_src` 仍有 `prompt_graph.rs` 调用者，保留。参数 `style_root` 变为未用 → 改名 `_style_root` 保持签名兼容（`ensure`/`file`/`load_book`/`save_book`/`delete_book` 与 app 侧调用零改动）。
验证：V-001 用例「开册不再迁移_工坊无表只给引导文案且文笔库一个字节没动」（断言主表不存在、连 `.人物/` 都没造出来、文笔库表目录 sha 内容与 mtime 逐项不变、引导文案三要素齐备、`load_book` 给路径不给表）＋ V-002 A1（源码里无 `migrate` 定义与调用）。

## REQ-002 实现与验证
新增 `pub fn stash_for_rebuild(store: &Path, anchor: &Path, name: &str) -> Option<String>`（放 `cast::workshop`，与模块风格一致；不接 `style_root`，因为整条链路只认工坊根）：
- 主表 json 不在 → 直接 `None`，不建任何目录；
- `hist_root(store, anchor)` 建不出来 → 返回「⚠ 历史目录建不出来…旧表原样留着没挪」，绝不丢表；
- `move_path`（rename，跨设备时 store.rs 内已带复制回退）把主表挪成 `历史/<key>/重扫前主表.<stamp()>.json`，同秒冲突按 `hist_list` 认得的 `-N` 后缀避让；
- `snap_root(表文件)` 整树 rename 成同目录 `保存点.<stamp()>`（同名冲突同样 `-N`）；挪不动只记警告，不影响主表已挪成功的事实；
- `stash_note(历史目录, …)` 追加 `还原说明.txt`：标题行说明这是勾「忽略缓存」时被挪开的旧表、原位置、原书（表内 `book` 字段）、人数／关系数、两条 `mv` 命令（主表回原位、保存点树回原位）。
挪移前先 `load_file` 取计数，因此挪走之后仍能报出「旧表 X 人 / Y 条关系」。
导入链路 `_with_cast_in_import`：`no_cache` 且有钥匙时改调 `stash_for_rebuild`（`!no_cache` 走原 `cast_hist_save(name, h, "import")` 拷贝，一字未动）；`people_n`/`edges` 计数取自挪移前已读进内存的 `have`，故消息里的数字仍是旧表的数字；`rescanned = no_cache && people_n > 0` 不变；提示句 `stash_say`＝「忽略缓存：旧表 X 人 / Y 条关系已挪进历史（重扫前主表.<ts>.json，可还原）；本轮整本重扫建新表」，同时用于 progress 行与最终 `cmsg`（成功与失败两条出口都带）。
`:250` 的 `(resume, merge)` 由 `no_cache → (false,false)` 改为恒定 `(true,true)`：no_cache 时旧表已挪走＝空表续扫即整本扫；蓝图前预扫已扫过的部分靠 `scan.offset` 接续，不重复烧模型。
验证：V-001 用例「重扫前旧表连保存点一起挪进历史且可还原」（历史列到、结构不变、说明含 mv、`.人物/` 保留、搬回即原表、文笔库字节不变）、「工坊没主表时挪移不给结果也不建任何目录」、「忽略缓存重导先挪旧表进历史且取消后不沿用旧表」（取消后工坊位 0 人、保存点目录已不在原位、文笔库那张字节不变）、「没勾忽略缓存时旧表留在原地只存历史拷贝」＋ V-002 A2/A3。

## REQ-003 实现与验证
app 侧：新增 `pub(super) fn src_txt_guard(name, path, action) -> Option<String>` ＋ `missing_src_txt`（空路径＝「没登记原书 txt，没法{action}；先在这本书的登记里填上原书路径」；路径不在＝「《名》的原书 txt 不在（路径），没法{action}；旧表一个字节没动，也没有别的表会顶替它」）。`cast_build` 与 `cast_reextract` 各改成一次 guard 调用后 `break`（拒绝文案含 action 提示，行为与基线一致：只拒绝，不动表）。
core 侧：`ensure_import_cast_for_blueprint` 里 `!Path::new(&src).is_file()` 的静默 `return` 前加一条 progress：「原书 txt 不在（{src}），蓝图这次没有人物事实注入；人物表不会拿旧表顶替，要建表就在人物表页点「给这本书建人物表…」并填对原书路径」。「有表且 no_cache → 跳过旧表复核」分支保留为守卫。
验证：V-001 用例「预扫在原书txt不在时给显式提示且不顶替旧表」（提示三要素齐备、工坊位仍无表、不造 `.人物/`）＋ app 用例「原书路径为空与文件不在都给出拒绝文案」＋ V-002 A4。

## REQ-004 实现与验证
`app.js`：勾选项 label 末尾追加「；勾上会把这本书现有人物表挪进历史（可还原），重扫完成前人物表页显示无表」；`loadNovelCastTab` 里新增 `cg`（与 `cf` 同来源，优先 `nvDetail.cast_guide`，缺了再取 `novel_detail` 返回值），空表分支 `$('cast-state').textContent = cg || '《书名》工坊还没有自己的人物表：点『给这本书建人物表…』（原书 txt 不在会明确报错，不拿文笔库旧表顶替）'`。
`novel_ui.rs` `novel_detail`：把原先 `load_book` 换成 `ensure_report`＋`read_table`（等价取路径与表），并多返回一个 `cast_guide` 字段。不新增 RPC、不改其它字段。
验证：V-002 A5/A6（label 片段、状态行片段、`cast_guide` 三处存在且旧文案不再出现）＋ V-005 静态复核。

## REQ-005 实现与验证
迁移相关既有用例按新行为改写而非删除：「迁移是复制…」→「开册不再迁移…」；「已有工坊表时二次解析…」与「文笔库侧写表不碰工坊那份」改为显式在工坊建表（原来靠迁移副作用造表）；「老书只有导入自时迁移后…」→「…工坊建表后…」，并新增断言「没建表前只会落在自建书名的兜底钥匙上」。`ensure_local`／`load_book_local`／`delete_book` 与 `.人物/` 守卫用例（不复活、不造目录、文笔库字节不变）原样保留。
回归：`cargo test --workspace` 310 passed / 0 failed（基线 304，本单净增 6 条用例）、`cargo fmt --all -- --check` 无 diff、`cargo build -p saobing-app` Finished。

## 影响与回滚
- 影响：工坊侧「开册」不再产生任何文件写入；勾忽略缓存重导会让主表位短暂为空（旧表在 `.人物/历史/` 里，可 mv 还原）；`no_cache` 的扫建从「从零」变为「空表续扫」，语义等价但不重复烧已预扫的轮次。
- 兼容：历史目录里新增两类条目（`重扫前主表.*.json`、`保存点.*` 目录）；`hist_list` 只匹配 `.json` 正则，目录条目被忽略，不影响既有列表；还原走的仍是既有 `restore_snap` 路径。
- 数据影响：只挪不删，无任何删除；已被 QCK-248 迁移进书目录的旧拷贝本单不清理。
- 回滚条件：真机冒烟发现重扫期间界面异常或历史里挪出的条目还原不了；回滚方法＝`git revert` 本单提交（无数据迁移，回滚即恢复旧行为）。

## 验证层次
- 本地单测（temp dir，脱敏）：覆盖不迁移、挪移可还原、取消后不沿用、没勾不挪、原书不在显式化。
- 结构断言脚本：源码与前端文案的存在性检查（不落网络、不读真实书稿）。
- 静态复核：V-005（文案口径与交互一致性，人工判断）。
- 真机冒烟＋业务验收：留给下一单（本单不重启进程、不 accept、不 push）。

## 收尾单补口（2026-12-20，实现位置补全，行为范围不变）
- VERIFIED_CODE：`n08/with_cast_in_import.rs` 的 `novel_import` 在「已经有 N 章拒绝重导」return 之后、读原文之前新增 no_cache 提前挪表（`stash_for_rebuild(&store, &anchor, &name)` ＋进度说明「旧人物表已挪进历史（可还原），重扫完成前人物表页显示无表」）。此前挪表发生在人物表步，切章/提料/文风弹窗阶段的取消会让旧表原封不动继续显示（用户报「勾忽略缓存还是瞬间弹旧表」的实际死法）。人物表步内调用保留作兜底。
- VERIFIED_CODE：`_with_cast_in_import` no_cache 分支在 `novel_cast_scan` 返回后（成功/失败两出口共用）检测主表 `people==0 && edges==0` 即 `remove_file` 清掉本轮产生的空档（`scan_core.rs` 中断/失败出口也会落 0 人表），消息追加「重扫没产出人物，空表已清掉；旧表在历史『重扫前主表』可还原」（后半句仅确有挪表时）。!no_cache 路径一字未动。
- spec.md 未改动：行为范围仍是用户批准的三条（批准哈希 88ca…1653 对 spec 正文逐字节校验，sdd.py:131；补事实表＝触发漂移强制 revise＋用户重批准，本单不可得），补口两条事实记录于此。
