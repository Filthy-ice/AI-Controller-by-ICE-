Change: QCK-247
Version: v0.1
Spec-Hash: b4db1199f6d5aab7a639e51fb7be012d7562356db5cab02e495b61bd91c83b81

# QCK-247 · Design

## 实现方案
- 仓库与分支：controller（`/home/zhanghaobing/骚冰控制器-rs`，main），基线 commit `09854c0`。
- 改动面（3 个文件，无新公共 API）：
  1. `crates/saobing-core/src/novel/n08/with_cast_in_import.rs`——人物表阶段贯通 `no_cache`：`_with_cast_in_import`（:65-72）与 `_with_cast_in_import_guarded`（:32-39）各加末参 `no_cache: bool`，:42 与三处调用 :753/:812/:854 全传下去（`novel_import` 已有第 15 参 `no_cache`，:517）；:89 早退条件加 `&& !no_cache`；整本扫的 `resume/merge` 按 `no_cache` 分叉；重扫前补一条 progress 说明并拼进最终消息。
  2. `crates/saobing-core/src/novel/n01.rs`——删书人物表口径：新增可单测纯判据 `cast_on_delete_action(drop, has_table)`，`novel_cast_on_delete`（:167-258）按 keep/trash/purge 三路分叉，删掉 :211-241 的「还原成导入之前那张表」分支，`:242-257` 的 keep 文案与新勾选口径对齐；附 6 条纯函数单测。
  3. `crates/saobing-app/app/app.js`——:624 勾选文案、:2923 清账文案改新口径；:2927-2929 的条件传值与注释保持不变。
- 为什么不再按 `imported`/`hard` 分叉：`with_cast_in_import.rs:77-82` 每次导入都无条件存 `"import"` 快照，第二次以后导入时这份快照就是**上一次导入生成的表**。「还原成导入之前那张表」于是等于把旧表（含错年龄）原样放回，下次导入 `people_n>0` 又走「沿用已有」早退（:89-227）不整本扫——错年龄永久自我复制。删书不再猜来历，只按用户是否勾选决定「彻底删／进回收站／不动」。
- 可测性：删书口径的核心决策抽成不打 IO 的纯函数 `cast_on_delete_action`，单测只打纯函数；`no_cache` 贯通与文案改动用静态自检脚本逐条 grep 核对（不造真模型/真导入测试）。测试与注释一律 测试书甲/乙、第N章、X岁 占位。
- 回滚：`git revert` 本单提交即可；两张表（快照函数、删除函数）都保留原实现，未删任何函数，回滚不丢历史档。

## REQ-001 实现与验证
- `_with_cast_in_import_guarded(name, path, msg, progress, stop, genre, no_cache)` 与 `_with_cast_in_import(..., no_cache)` 末参新增，:42 的转传补上；:753/:812/:854 三处调用把 `novel_import` 作用域内的 `no_cache`（:517）传进去。
- :89 改为 `if people_n > 0 && !no_cache {`：勾了忽略缓存就不再进「沿用已有」早退，落到底下的整本扫。
- :77-82 的 `cast_hist_save(a0p, h, "import")` 原样保留——重扫之前照样留旧表底，用户可从 文笔库 → 人物表 → 历史 回退。
- 整本扫前（:228 附近）新增：`if no_cache && people_n > 0 { progress("忽略缓存：人物表整本重新提取（旧表已存历史快照，可回退）…", 0.54); }`，并用同一句话拼进最终 `say`/消息，让状态栏与活动日志都看得见。
- :239-247 的 `style_cast_scan` 两个 bool 改为先算 `let (resume, merge) = if no_cache { (false, false) } else { (true, true) };` 再传入；其余入参（path、adapt、stop、known=None、genre）不动，即与 `cast_reextract` 按钮同口径。
- 验证：`cargo build --offline` 保证签名贯通无漏传；静态自检核对「guarded 与内部函数都有 `no_cache` 形参」「三处调用都传了」「早退条件是 `people_n > 0 && !no_cache`」「resume/merge 按 no_cache 分叉」，落 `/tmp/qck247-assert.txt`。

## REQ-002 实现与验证
- 新增 `pub fn cast_on_delete_action(drop: Option<bool>, has_table: bool) -> &'static str`（放在 `novel_cast_on_delete` 上方，便于测试与复用）：`Some(false)`→`"keep"`；`Some(true)`→`"purge"`；`None`→`has_table ? "trash" : "keep"`。注释写明为什么不再按 imported/hard 分叉（还原快照会把上一次导入生成的表复制回来）。
- `novel_cast_on_delete` 用 `let has_table = fnp.is_file();` 先算表在不在，再按判据三路：
  - `"purge"`：`style_cast_delete_file(&fnp, true)`（强制真删，不进回收站）＋`_cast_hist_retire(&hist, 文笔库/回收站/人物表历史.<stamp>)`；`has_table=false` 时文案「人物关系表：这本书还没有表，没什么可删的」并照样退役历史档。
  - `"trash"`：`style_cast_delete_file(&fnp, false)`（移进文笔库回收站，可还原）＋同一份历史退役；文案「人物表已移进文笔库回收站（可还原）；书还原后需到 文笔库 → 人物表 还原对应表」。
  - `"keep"`：沿用 :242-257 的「没跟着删，还在 …」结构，把尾句「或者删书时勾上『同时移除人物关系表』」改成与新勾选文案一致（「勾上『连人物表一起彻底删』」）；`drop==Some(false)` 时说明改成「按你的选择没动表」。
- 删除 :211-241 整段还原分支（`cast_hist_pick`/`cast_restore_snap` 调用点消失；函数定义留在 `cast/history.rs`、`rt.rs` 不动）。`imported` 变量若仅用于文案可保留，不再参与口径判断。
- 单测（`n01.rs` 内 `#[cfg(test)]`，只打纯函数，6 条以上，全脱敏）：`some_false_has_table_is_keep`、`some_false_no_table_is_keep`、`some_true_has_table_is_purge`、`some_true_no_table_is_purge`、`none_has_table_is_trash`、`none_no_table_is_keep`（中文注释与断言消息，不用真实数据）。
- 验证：`cargo test --offline --workspace` 覆盖上述纯函数用例；静态自检核对 `n01.rs` 已无 `cast_hist_pick`/`cast_restore_snap` 调用、`cast_on_delete_action` 存在且被 `novel_cast_on_delete` 使用。

## REQ-003 实现与验证
- `app.js:624` 勾选 `<span>` 文本改为「连人物表一起彻底删（不进回收站，无法还原；不勾＝人物表移进文笔库回收站，可还原）」；`id="dlg_drop_cast"`、`modal(...,{width:560,height:360})` 不变，`dialog.js:134-137` collect 不动。
- `app.js:2923` 清账文案在人物表那段之后补一句「人物表默认随书移进文笔库回收站（可还原），勾『连人物表一起彻底删』才真删」。
- `app.js:2927-2929`：`const delArgs = {op:'delete_book',name:ab,hard:dbk.hard}` 与 `if (dbk.drop_cast) delArgs.drop_cast = true;` 及不变量注释逐字保留——未勾选时请求体里根本没有 `drop_cast` 字段，后端 `as_bool()` 得 `None`，正是 REQ-002 的默认口径。
- 验证：`node --check crates/saobing-app/app/app.js`；静态自检核对新文案存在、旧文案消失、条件传值仍是 `if (dbk.drop_cast)`、不存在 `drop_cast: false` 字面量。

## REQ-004 实现与验证
- 四条命令各为独立验证条目（不用 shell 串命令）：V-001 `cargo test --offline --workspace`（应 ≥278 passed，基线 272 只增不减）、V-002 `cargo fmt --all -- --check`、V-003 `cargo build --offline`、V-004 `node --check crates/saobing-app/app/app.js`。
- 不放宽既有断言：`n10.rs:478-490` 文笔缓存段、`with_cast_in_import.rs:549-558` 导入早退段 SHALL 与 HEAD 零 diff，用 `git diff 09854c0 -- <file>` 的静态自检佐证。
- 测试只打临时目录/纯函数；不启真实服务、不写真实缓存根。

## 影响与回滚
- 影响：`novel_cast_on_delete` 的默认（未勾选）行为从「导入的书还原旧表／自建书不动表」变成「有表就随书进文笔库回收站」——用户可见的行为变更，可还原；`novel_import` 在勾选忽略缓存时会重跑整本扫（耗时增加，属用户明确诉求）。`_with_cast_in_import` 是 `pub(super)`，签名变更只影响本模块内三处调用。
- 不影响：`cast_reextract`/`cast_age_recheck` 按钮、缓存索引与归属口径、导入早退、文笔缓存命中返回、历史快照函数本体。
- 回滚：`git revert <本单提交>`；无数据迁移、无格式变更，历史快照与回收站文件保持原样。

## 验证层次
- 本地离线：`cargo test/build --offline`、`cargo fmt --check`、`node --check`、静态自检脚本（无真模型、无弹窗、无真实书目读取）。
- 真机业务验收：留给用户点选（勾忽略缓存重导看人物表是否重扫、删书看表是否进回收站），本单不做，也不在证据里声称做过。
