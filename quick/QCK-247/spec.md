# QCK-247 · 人物表残留：删书随书进回收站＋忽略缓存时整本重扫

## 原始意图与来源
- 用户实测报告（2026-12-20，本会话）：「勾『忽略缓存，重新提取』重新导入后，文笔文风不再秒弹（QCK-246 已修好），但人物表还是瞬间弹出之前那批人物和旧年龄。」——即 QCK-246 修的是 split/material/style 三类导入缓存，人物表阶段完全没被「忽略缓存」覆盖，旧表（含错年龄）仍被沿用。
- 上一条用户授权：「你把这块规划好，然后再把任务具体怎么执行交给执行」——授权按本单口径规划并交执行实施。
- 基线＝HEAD `09854c0`（QCK-246 已合入，工作树干净），仓库 controller：`/home/zhanghaobing/骚冰控制器-rs`，main。
- 规格与测试全部使用 测试书甲/乙、第N章、X岁 一类占位符，不含任何真实书名、人物名、剧情，不含 API Key。

## 目标与非目标
- 目标一：导入作业带 `nocache:true`（勾「忽略缓存，重新提取」）时，人物表阶段不再「沿用已有」，整本重新扫描重建（`resume=false, merge=false`，与 `cast_reextract` 按钮同口径），旧表仍先存历史快照可回退；消息里写明这件事。
- 目标二：删书时人物表默认随书移进文笔库回收站（可还原），不再「还原成导入之前那张表」、不再留孤儿表；勾「连人物表一起彻底删」＝真删（不进回收站）。自建书与导入书同一口径。
- 目标三：前端勾选文案与删书清账文案同步到新口径；未勾选时绝不传 `drop_cast:false`（传 false＝「明确不动表」，属回归）。
- 非目标：不做「按内容反查缓存归属」；不清历史未知归属缓存；不改缓存索引口径；不改 `cast_reextract`/`cast_age_recheck` 两个自愈按钮口径；不改导入早退（书已有章节仍拒绝，`with_cast_in_import.rs:549-558`）；不改 `cast_hist_save`/`cast_restore_snap`/`cast_hist_pick` 函数本身（只改调用口径，函数保留）；不改文笔缓存命中即返回那段（`n10.rs:478-490`）；不做真机点选验收。

## 事实与假设
| 标签 | 结论 | 来源 / commit / 环境 / 时间 |
|---|---|---|
| VERIFIED_CODE | 每次导入**无条件**把当前人物表存成 `"import"` 历史快照：`crates/saobing-core/src/novel/n08/with_cast_in_import.rs:77-82`（`cast_hist_save(a0p, h, "import")`，没表也留空档）。第二次及以后导入时，这份快照就是**上一次导入生成的表**。 | HEAD 09854c0，2026-12-20 |
| VERIFIED_CODE | 「沿用已有」早退：`with_cast_in_import.rs:89` `if people_n > 0 {` → :96-99 消息「沿用已有（N 人 / M 条关系），没再整本扫」→ :221-226 直接 `_timeline_import_tail` 返回；整本扫分支（:228 起）根本不执行。 | 同上 |
| VERIFIED_CODE | 整本扫调用：`style_cast_scan(Path::new(&abspath(path)), &mut adapt, stop, true, true, None, genre.trim())`（`with_cast_in_import.rs:239-247`），第 4/5 个 bool 硬编码 `resume=true, merge=true`，即增量续扫＋合并进旧表。 | 同上 |
| VERIFIED_CODE | 删书「还原成导入之前那张表」分支：`crates/saobing-core/src/novel/n01.rs:211-241`，条件 `drop.is_none() && imported` → `cast_hist_pick(&anchor,"import")`（:212）→ `cast_restore_snap(&fnp,&snap,&stash,…)`（:219-227）→ 成功才 `_cast_hist_retire`（:236-238）。`imported` 判定在 :180-181（`meta.imported` 为真，或表锚点不在书目录下）。 | 同上 |
| VERIFIED_CODE | `novel_cast_on_delete(name, hard, drop)` 全分支 `n01.rs:167-258`：① `drop==Some(true) || (drop.is_none() && hard)` → :182-207 移除表（`style_cast_delete_file(&fnp, hard)` :187）＋历史快照退役（:197-204）；② `!fnp.is_file()` → :208-210 返回空串；③ :211-241 还原分支（见上）；④ :242-257 「没跟着删，还在 …」文案。唯一调用方 `crates/saobing-app/src/novel_ui.rs:324`，`drop_cast` 取自在 :323 `p["drop_cast"].as_bool()`（未传即 `None`）。 | 同上 |
| VERIFIED_CODE | `style_cast_delete_file(fn_path, hard)` ＝ `cast::delete_file(&style_root(), fn_path, hard)`（`crates/saobing-core/src/novel/rt.rs:385-387`）：`hard=false` 把表文件移进 文笔库/回收站（可还原），`hard=true` 真删。 | 同上 |
| VERIFIED_CODE | 前端勾选框：`crates/saobing-app/app/app.js:624`（id `dlg_drop_cast`，`confirmDeleteBox` 内，弹窗 height 360），文案仍是旧口径「连人物表一起删（不勾＝按来历自动处理：导入的书还原成导入前那张表，彻底删除时连表一起清）」；collect 在 `dialog.js:134-137` 按 id 收 bool。 | 同上 |
| VERIFIED_CODE | 删书流程：`app.js:2913-2930`——先 `novel_sync {op:"delete_residue"}`（:2915）查残留，清账文案拼接在 :2923（含「书本身默认挪进回收站可还原，勾『彻底删除』才真删」，无「人物表默认去向」），:2927-2929 `const delArgs = {op:'delete_book',name:ab,hard:dbk.hard}` ＋注释 ＋ `if (dbk.drop_cast) delArgs.drop_cast = true;`（只有勾选才传）。 | 同上 |
| VERIFIED_CODE | `delete_residue` op 在 `crates/saobing-app/src/novel_ui.rs:362+`：只读回报 `cast.has_table / people / edges`（:382-397）与缓存、回收站计数，不改任何状态。 | 同上 |
| VERIFIED_CODE | QCK-246 的「忽略缓存」只让三类**导入缓存**读不到：`with_cast_in_import.rs:542-546` 建 `ignore_cache_guard()`；人物表阶段不在其中，也没有任何重扫开关。 | 同上 |
| VERIFIED_CODE | 离线基线：`cargo test --offline --workspace` 在 HEAD `09854c0` 为 272 passed（本单 V-001 复测）。 | 同上 |
| ASSUMPTION | 「删书→表移进回收站」后，用户从回收站还原书时表不会自动回来：`novel_restore`（`n01.rs`）不做表配对还原，需手动到 文笔库 → 人物表 还原对应表。本单只把这件事写进文案，不做自动配对还原。 | 2026-12-20，待真机验收 |

## 行为与验收
### REQ-001: 忽略缓存时人物表整本重新提取
WHEN 导入作业带 `nocache:true` 且已有表里有人（`people_n > 0`）THEN 人物表阶段 SHALL NOT 走「沿用已有」早退分支，SHALL 整本重新扫描重建，且扫描参数 SHALL 用 `resume=false, merge=false`（与 `cast_reextract` 按钮同口径），其余入参不变。WHEN 走整本重扫 THEN SHALL 在扫描前把旧表存进历史快照（保留既有 `with_cast_in_import.rs:77-82` 行为，重扫也要留底），progress 与最终消息 SHALL 写明「忽略缓存：人物表整本重新提取（旧表已存历史快照，可回退）」，让用户看得见。WHEN `nocache:false`（或未勾）THEN 既有「沿用已有」行为 SHALL 与改动前逐路径一致（含消息文案、快照留底、状态卡对账等后处理）。测试：`no_cache` 参数 SHALL 贯通 `_with_cast_in_import`、`_with_cast_in_import_guarded` 与三处调用点（静态自检逐条核对），不造真模型测试。

### REQ-002: 删书时人物表去向由可单测纯判据决定
WHEN 删书需要决定人物表去向 THEN 软件 SHALL 由纯函数 `cast_on_delete_action(drop: Option<bool>, has_table: bool) -> &'static str` 决定，取值域 `"keep"`/`"trash"`/`"purge"`：`drop==Some(false)` → `"keep"`（明确不动表，不论有无表）；`drop==Some(true)` → `"purge"`（真删表，不论书是软删还是真删）＋历史快照退役；`drop==None` → 有表则 `"trash"`（移进文笔库回收站，可还原）＋历史快照退役，无表则 `"keep"`（空操作）。WHEN `"purge"` THEN SHALL 以 `hard=true` 口径删除表文件；无表时消息 SHALL 写明「这本书还没有表，没什么可删的」。WHEN `"trash"` THEN 消息 SHALL 写明「人物表已移进文笔库回收站（可还原）；书还原后需到 文笔库 → 人物表 还原对应表」。WHEN `"keep"` 且 `drop==Some(false)` THEN 消息 SHALL 说明「按你的选择没动表」；`"keep"` 且无表场景 SHALL NOT 伪造删除说明。软件 SHALL NOT 再调用「还原成导入之前那张表」的分支（`cast_hist_pick`/`cast_restore_snap` 调用从 `novel_cast_on_delete` 移除，函数本身保留），SHALL NOT 按 `imported`/`hard` 对默认口径分叉。`delete_book` 未勾 `drop_cast` 时 SHALL 继续传 `None`（后端默认口径），SHALL NOT 出现前端传 `drop_cast:false` 的路径。单测 ≥6 条，只打纯函数：`Some(false)`×有表/无表 → keep；`Some(true)`×有表/无表 → purge；`None`×有表 → trash；`None`×无表 → keep；测试名与断言全部脱敏。

### REQ-003: 前端文案与传值口径同步
WHEN 展示删书勾选框 THEN 文案 SHALL 为「连人物表一起彻底删（不进回收站，无法还原；不勾＝人物表移进文笔库回收站，可还原）」；控件 id `dlg_drop_cast` 与弹窗高度 SHALL NOT 变。WHEN 展示删书清账文案 THEN SHALL 说明人物表默认去向：补一句「人物表默认随书移进文笔库回收站（可还原），勾『连人物表一起彻底删』才真删」。WHEN 提交删书 THEN `delete_book` 调用 SHALL 保持「只有勾选时才传 `drop_cast:true`」，未勾选 SHALL NOT 传该字段（既不排除不了后端默认口径，传 false 会降级成「明确不动表」，属回归）。`dialog.js` 的 collect 逻辑不动。验证：`node --check crates/saobing-app/app/app.js` 通过＋静态自检核对文案与 `if (dbk.drop_cast)` 仍在。

### REQ-004: 离线回归与门禁
WHEN 跑 `cargo test --offline --workspace` THEN SHALL 全绿（基线 272 passed 之上只增不减、不放宽既有断言，本单新增用例后应 ≥278）。WHEN 跑 `cargo build --offline` THEN SHALL 构建成功。WHEN 跑 `cargo fmt --all -- --check` THEN SHALL 无差异（退出码 0）。WHEN 跑 `node --check crates/saobing-app/app/app.js` THEN SHALL 通过。测试 SHALL 只打临时目录或纯函数，SHALL NOT 读写真实 `~/.cache/modelcontrollerrs`、真实文笔库/小说目录，SHALL NOT 触发弹窗、真导入、写章。

## 未决问题
- 书从回收站还原后人物表**不会**自动回来，需用户手动到 文笔库 → 人物表 还原对应表（表与书是两套回收站，本单不做自动配对还原）。
- 已经因旧口径残留错年龄的历史快照（`"import"` 标签）不做批量清理；用户可用 人物表 → 「重新提取」/「年龄复核」两个自愈按钮，或按本单勾「忽略缓存」重导一次。

## 允许动作与停止条件
- 允许：本地修改 Rust（`saobing-core`、`saobing-app/src`）与前端 `app.js`、`cargo fmt/test/build --offline`、`node --check`、静态自检、SDD 记录到 IMPLEMENTING/VERIFIED/ACCEPTED、按用户授权提交并推送 main、空闲时（`novel_job_status` busy:false）重启控制器与 GUI。
- 停止条件：不 kill 8083（basalt python3）/8089（llama-server bge-m3）；忙时不重启；不做任何会弹窗的测试（不跑真导入、不跑写章、不调 `dialog_open`、不点真按钮）；不 force push、不 amend、不 `--no-verify`、不改 git config。
- `/home/zhanghaobing/小说` 与 `/home/zhanghaobing/文笔库` 一律不读内容；不输出任何 API Key；报告/日志/注释/测试只用占位书名。
- 风险自评估（quick 门禁要求逐项排除）：删书默认口径改为「移进回收站」，属可还原操作、不真删用户数据（真删只在用户明确勾选时发生），且改动全在本地单机文件行为，无消息队列/RPC/redis/数据库/权限/跨仓/外部写；如实施中发现会不可逆丢失用户数据，停止并回报，不在本单里扩大改动面。
- 若源码现实推翻本单事实表（行号、条件、函数签名不符），以源码为准并记录 SPEC_DEVIATION 退回 SPEC_REVIEW。

## 时间估算
- 后端（`no_cache` 贯通＋删书判据与三路分叉＋6 条单测）：40 分钟；前端（两处文案、传值不变）：10 分钟；验证（node --check/静态自检/全量 test/build/fmt，全量 test 约 2～4 分钟一轮）：35 分钟；SDD 立单与收口：25 分钟；提交推送＋空闲重启与只读冒烟：25 分钟。合计约 2 小时，无外部等待。
