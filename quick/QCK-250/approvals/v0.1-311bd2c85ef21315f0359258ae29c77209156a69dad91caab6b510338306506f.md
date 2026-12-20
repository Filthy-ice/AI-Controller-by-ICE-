# QCK-250 · 彻底删除这本书时清净工坊侧全部残留

## 原始意图与来源
- 用户 2026-12-20 本会话要求：点「彻底删除这本书」必须把**小说工坊侧**与这本书有关的东西全部删干净，让「使用缓存」勾选再也无法复活这本书的旧结果；文笔库侧一律不碰。用户对改法的原话确认为「确认，按 QCK-250 这个改法改」。
- 缺口一（导入缓存）：`crates/saobing-core/src/novel/n08/novel_import_cache.rs:302 purge_for_in` 只删归属索引里登记的条目（书名或原书路径命中）；目录里存在但索引没登记的「未知归属」旧条目一律不动（本机实测条数见证据附件，只读清单）。归属登记 `note_cache_owner` 是近期才补的（写盘＋命中两处），旧遗留永远未知 → 勾「使用缓存」重导入同一本书仍会命中旧切章/旧提料/旧文风。
- 缺口二（人物表软删备份）：`crates/saobing-core/src/cast/store.rs:201` 把表挪进 `<trash_root>/回收站/人物表.<时间戳>/`（工坊侧 trash_root＝小说根），并写 `还原说明.txt`（`:214-233`，含「原位置：<绝对路径>」行）。而 `crates/saobing-core/src/novel/n01.rs:35 is_book_trash_name` 只认 `<书名>.<时间戳>` 形状 → 彻底删书清不掉这些人物表备份，且它们留在小说根回收站里。
- 缺口三（删前账目）：`crates/saobing-app/src/novel_ui.rs:355-409`（`novel_sync` op=`delete_residue`）与 `crates/saobing-app/app/app.js:2914-2924` 的残留清账没报上面两类，用户点「彻底删除」前看不到会被清掉什么。
- 基线＝HEAD `88b1713`（QCK-249 已 ACCEPTED 并推送，工作树干净，origin 已同步），仓库 controller：`/home/zhanghaobing/骚冰控制器-rs`，main。
- 规格、设计与测试全部使用 测试书甲/测试书乙、`sb-impcache-*`/`sb-casttrash-*` 临时目录、人物甲一类占位，不含任何真实书名、人物名、年龄、剧情，不含 API Key。

## 目标与非目标
- 目标一：彻底删除（hard）一本书时，导入缓存按「归属命中」＋「未知归属旧条目」两段全清，并同步索引；四笔账（归属条数/字节、未知条数/字节、根回收站旧备份项、回收站人物表备份份）全部报进删除结果消息。
- 目标二：安全兜底——书名与原书路径都为空时一律不清未知归属（四个 0 直接返回），避免把整台机器的缓存当成这本书的清掉。
- 目标三：回收站里 `人物表.*` 备份按 `还原说明.txt` 的「原位置：」行归属，只在原位置落在 `<小说根>/<书名>/` 之下时才删；判定用路径分量前缀（`Path::starts_with`），《测试书甲》不许吃掉《测试书甲乙》的备份；说明缺失/读不出/无该行/路径为空一律跳过不删。
- 目标四：软删（不勾彻底删除）路径逐字不变——仍可还原，因此不清未知归属缓存、不清回收站人物表备份，仍只做 `import_cache_purge_for` ＋ 挪书进回收站。
- 目标五：`delete_residue` 只读账目增报 `cast_trash` 计数，文案补上「人物表备份 K 份」「无法归属的旧缓存 U 条（勾彻底删除时一并清掉）」；返回值仍然只有计数/字节/布尔，绝不返回缓存正文、人物表人名年龄、章节正文。
- 目标六：前端删前文案说清后果——勾「彻底删除」时未知归属旧缓存与这本书的人物表备份一起真删、不可还原；别的书若正好用到同一条缓存会重新提取一次（不丢书稿）。
- 非目标：不改 `import_cache_purge_for`/`purge_for_in`/`clear_unknown_in`/`clear_in`/`info_in` 的既有语义（软删与设置页清理还在用）；不改 `cast/store.rs`、`cast/workshop.rs`、`is_book_trash_name`、`book_trash_matches`、`cleanup_book_trash` 的实现；不碰文笔库根下任何东西（含 `文笔库/.人物/` 及其回收站备份）；不重排/换组任何既有按钮，不改 `confirmDeleteBox`（`app/dialog.js`/`app.js:621`）的单选形态、不新增勾选框；不改设置页「导入缓存」清理入口；不新增持久化字段；不跑真导入/真提取/真删书、不弹窗；不重启模型服务。

## 事实与假设
| 标签 | 结论 | 来源 / commit / 环境 / 时间 |
|---|---|---|
| VERIFIED_CODE | 缓存模块内部函数一律带 `root` 参数（`purge_for_in:302`、`clear_unknown_in:358`、`clear_all_in:333`、`unknown_in:283`、`info_in`），公共入口用 `cache_root()`（`:24`）＝`Paths::detect().cache_dir/novel-import`；单测全部打 `std::env::temp_dir()` 下的 `tmp_root(tag)`（`:536`）。 | HEAD 88b1713，2026-12-20 |
| VERIFIED_CODE | `purge_for_in` 只遍历索引条目并按 `entry_owned_by` 命中删 `.dat` 并回写索引，未知归属（不在索引里）永不被它删除；`clear_unknown_in` 只删「盘上有 `.dat`、索引里没有」的条目且不动索引，返回（条数，字节）。两者互补，合起来才覆盖「归属命中＋旧遗留」。 | 同上 |
| VERIFIED_CODE | `import_cache_unknown()`（`:297`）是删书消息里唯一用到未知计数的现成公共入口，hard 分支当前只提示不清（`n01.rs:91 cache_purge_note` 那句「可在设置页…里清」）。 | 同上 |
| VERIFIED_CODE | `cast::store::delete_file_in(store_root, fn_path, hard, trash_root)`（`store.rs:163`）软删时目标目录为 `trash_root/回收站/人物表.<stamp>`（`:201-209`，同秒冲突追加 `-2` 递增后缀），表文件挪进去后写 `还原说明.txt`（`:214-233`），其中一行形如 `原位置：<fn_path 绝对路径>`；工坊侧 trash_root＝小说根，故落在 `<小说根>/回收站/人物表.<ts>/`；hard 分支不产生该目录。 | 同上 |
| VERIFIED_CODE | `n01.rs` 现有可见性：`is_book_trash_name:35`、`book_trash_roots:45`、`book_trash_matches:53`、`cleanup_book_trash:70`、`novel_book_trash_count:86`、`cache_purge_note:91`、`novel_delete:111`（hard 分支 `:122-141`，soft 分支 `:143-158`）。`novel_root()`/`TRASH`/`stamp()`/`move_path()`/`_novel_dir()` 经 `use super::*` 可用（`novel/rt.rs:58`、`novel.rs:91`、`novel.rs:329`、`novel/common.rs:167`）。 | 同上 |
| VERIFIED_CODE | `novel_delete` 的 hard 分支已把整个书目录 `remove_dir_all`，因此书目录内产物（章节、记忆卡、大纲、计划、分镜、时间线、`.人物/` 及保存点、书内回收站与「修改前」、全书保存点、`.写前`）随之消失，本单不需要为它们另加清理。小说根级别的按书产物只有：书目录、`回收站/<书名>.<ts>`、`回收站/未完成/<书名>.<ts>`、`回收站/人物表.<ts>`，加导入缓存条目。 | 同上，QCK-247/QCK-248 口径 |
| VERIFIED_CODE | `novel_ui.rs:355-409 delete_residue` 现返回 `cache{count,bytes,unknown}`、`cast{has_table,people,edges}`、`trash`、`msg`；`unknown` 取自 `import_cache_info()["unknown"]`（只读）。`app.js:2918-2924` 按该 json 拼残留说明后调 `confirmDeleteBox`（`app.js:621`）。 | 同上 |
| VERIFIED_CODE | 测试基线：`cargo test --workspace` 在基线 HEAD 上为 299 passed（本会话实测，见 /tmp/qck250-test.log 的前后对照）。 | 2026-12-20 local |
| ASSUMPTION | `还原说明.txt` 的「原位置：」行写的是删除当时 `fn_path` 的绝对路径；若用户手工搬过备份目录导致该行为相对路径或指向别处，判定结果就是「不匹配、不删」——宁可不删也不误删别处的备份。 | 2026-12-20，待真机复核 |

## 行为与验收
### REQ-001: 彻底删除时导入缓存两段全清
WHEN 用户勾「彻底删除」删一本书 THEN 软件 SHALL 先按归属清（`purge_for_in` 语义）再清未知归属（`clear_unknown_in` 语义），并把两段合并在一个内部纯函数 `purge_book_total_in(root, book, src) -> (归属条数, 归属字节, 未知条数, 未知字节)` 里，公共入口 `import_cache_purge_book_total(book, src)` 只以真实 `cache_root()` 调用它。WHEN 归属段与未知段都有条目 THEN 索引 SHALL 只剩不归属这本书的登记项，磁盘 SHALL 不再留下这本书的 `.dat` 与任何未登记旧 `.dat`（其它书在索引里的条目不受影响）。单测 SHALL 覆盖：归属命中的清掉、未知归属的清掉、别的书的归属条目与它的 `.dat` 保留、再清一次为四个 0。

### REQ-002: 空归属兜底绝不碰未知条目
WHEN `book` 与 `src` 都为空 THEN `purge_book_total_in` SHALL 直接返回 `(0,0,0,0)` 且 SHALL NOT 删除任何 `.dat`、SHALL NOT 改写索引（未知条目一律留着），以免把整台机器的缓存当成这本书清掉。单测 SHALL 断言空归属调用后未知条目仍在盘上且索引不变。

### REQ-003: 既有缓存清理入口语义零改动
WHEN 本单实施 THEN `import_cache_purge_for`、`purge_for_in`、`clear_unknown_in`、`clear_all_in`、`clear_in`、`info_in`、`import_cache_unknown` 的签名与行为 SHALL 与基线一致（软删分支与设置页清理仍按旧口径），仅新增函数；`git diff` 里这些函数体 SHALL 零改动。单测 SHALL 保持 `三种清理范围各自口径`、`按书清只删这本书不碰别本与未知归属` 等既有用例原样通过。

### REQ-004: 回收站人物表备份按原位置分量前缀归属
WHEN 判定 `<小说根>/回收站/` 下某个 `人物表.*` 目录是否属于这本书 THEN 软件 SHALL 只认**目录**且名字以 `人物表.` 开头者，SHALL 读其 `还原说明.txt` 并只取「原位置：」那一行的路径，SHALL 用路径分量前缀（`Path::starts_with`）判断该路径是否落在 `<小说根>/<书名>/` 之下。WHEN 说明文件缺失、读不出、没有该行、或该行路径为空 THEN SHALL 跳过不删（无法归属就不动）。WHEN 原位置在小说根之外（含文笔库根下的表）THEN SHALL NOT 匹配，SHALL NOT 删除该备份。WHEN 书名为《测试书甲》而备份原位置在《测试书甲乙》目录下 THEN SHALL NOT 匹配（前缀陷阱）。SHALL 提供只读计数 `novel_cast_trash_count(name)`。单测 SHALL 覆盖上述四类（命中、别书、根外、坏说明）并断言返回值只含路径不含说明正文。

### REQ-005: hard 清人物表备份，soft 逐字不变
WHEN `novel_delete(name, hard=true)` 的 `remove_dir_all` 成功 THEN 软件 SHALL 依次做 `cleanup_book_trash`（现有）→ `cleanup_cast_trash`（新增，删掉判定为这本书的 `人物表.*` 备份目录）→ `import_cache_purge_book_total`（替换原 `import_cache_purge_for`）。WHEN `hard=false`（软删）THEN 分支代码 SHALL 与基线逐字一致：只 `move_path` 进 `<小说根>/回收站/<书名>.<ts>` 并 `import_cache_purge_for`，SHALL NOT 清未知归属、SHALL NOT 删回收站人物表备份（否则无法还原）。静态自检 SHALL 断言 soft 分支内仍出现 `import_cache_purge_for` 且 hard 分支内出现 `import_cache_purge_book_total` 与 `cleanup_cast_trash`。

### REQ-006: hard 消息报四笔账并写明后果
WHEN hard 删除成功 THEN 结果消息 SHALL 含四笔账：归属缓存 N 条（字节）、无法归属的旧缓存 U 条（字节，一并清掉）、根回收站旧备份 M 项、回收站人物表备份 K 份；计数为 0 的项 SHALL NOT 输出对应片段（沿用 `cache_purge_note` 的不加分隔符风格，hard 用专用拼消息函数）。WHEN U>0 THEN 消息 SHALL 说明后果：别的书若正好用到同一条缓存会重新提取一次（只花时间、不丢书稿）。WHEN K>0 THEN 消息 SHALL 说明人物表备份已删不可还原。消息 SHALL NOT 含章节正文、人物名、缓存正文。单测 SHALL 覆盖全 0、仅归属、仅未知三种拼装。

### REQ-007: delete_residue 增报人物表备份且只回计数
WHEN 前端查删前残留（`novel_sync` op=`delete_residue`）THEN 返回 json SHALL 新增 `"cast_trash": K`（`novel::novel_cast_trash_count(name)`），SHALL 保留 `cache.count/bytes/unknown`、`cast.has_table/people/edges`、`trash`。WHEN 拼 `msg` THEN SHALL 出现「回收站里这本书的人物表备份 K 份」与「无法归属的旧缓存 U 条（勾彻底删除时一并清掉）」。返回值 SHALL NOT 含缓存正文、人物表人名/年龄/性别、章节正文；本 arm SHALL 保持只读（不删任何文件）。

### REQ-008: 前端文案补齐且不新增勾选框
WHEN `app.js` 组装删前残留说明 THEN 文案 SHALL 补上「无法归属的旧缓存 U 条」与「回收站里这本书的人物表备份 K 份」两项，并 SHALL 说清：勾「彻底删除」时这两类一起真删、不可还原；别的书若正好用到同一条缓存会重新提取一次（不丢书稿）。WHEN 未勾「彻底删除」（软删）THEN 原有文案（挪进回收站可还原、人物表随书进回收站、文笔库那份不受影响）SHALL 保持不变。删书入口 SHALL NOT 新增勾选框、SHALL NOT 重排或换组任何既有按钮，`confirmDeleteBox` 仍为单选＋仅 `#dlg_hard` 一个勾选框。静态自检 SHALL 比对勾选框数量与按钮顺序未变。

### REQ-009: 离线回归与门禁
WHEN 跑 `cargo test --workspace` THEN SHALL 全绿：基线 299 passed 之上新增不少于 5 条测试函数（临时目录、脱敏、中文测试名），预期 ≥304。WHEN 跑 `cargo build` THEN 退出码 SHALL 为 0。WHEN 跑 `cargo fmt --check` THEN 退出码 SHALL 为 0。WHEN 跑静态自检脚本 `/tmp/qck250-assert.py` THEN SHALL 逐条给出 PASS/FAIL 并全为 PASS：①soft 分支未被改动且仍调 `import_cache_purge_for`；②hard 分支调 `import_cache_purge_book_total` 与 `cleanup_cast_trash`；③`cast_trash_matches` 用 `starts_with` 而非字符串前缀比较；④匹配判据以 `<小说根>/<书名>` 为前缀，故原位置在文笔库根下不可能被匹配；⑤`app.js` 未新增勾选框且 `confirmDeleteBox` 结构未变；⑥`git diff --name-only` 只含预期文件。测试 SHALL 只打临时目录，SHALL NOT 读写用户真实书稿/文笔库段落/真实缓存目录，SHALL NOT 触发弹窗、真导入、真模型调用、真删书。

### REQ-010: 隐私与真实数据边界
WHEN 本单实施与验证 THEN 软件代码 SHALL NOT 读取或输出任何用户小说内容（章节正文、章节计划、蓝图、时间线、文笔库段落、人物表人名/年龄/性别值）；`还原说明.txt` SHALL 只取「原位置：」那一行用于路径比较，SHALL NOT 回贴说明正文、书名、人名到消息、日志或证据。真机冒烟 SHALL 只调只读入口（`novel_job_status`、`delete_residue`、`import_cache_info`），SHALL NOT 对 `/home/zhanghaobing/小说/测试专用书` 或任何真实书执行删除，SHALL NOT 起停或杀 8083/8089 两个模型进程。规格、测试、证据一律占位名，无 API Key。

## 未决问题
- 未知归属缓存是全局清理（不分书）：因为「未知」的定义就是索引没登记，程序无从判断它属于谁。彻底删除一本书时把它一并清掉是刻意的取舍——代价是别的书可能多花一次重新提取的时间，收益是这本书的旧结果不可能再被复活。若后续要精确到「按内容哈希反查归属」，属独立单。
- 回收站里 `人物表.*` 备份若被用户手工改名（不再是 `人物表.` 前缀）就扫不到，保持不动——宁可不删。
- 本单不清 `修改前/`、`还原快照/`、`.写前`（都在书目录内，已随 `remove_dir_all` 消失）。

## 允许动作与停止条件
- 允许：本地修改 `crates/saobing-core/src/novel/n08/novel_import_cache.rs`、`crates/saobing-core/src/novel/n01.rs`、`crates/saobing-app/src/novel_ui.rs`、`crates/saobing-app/app/app.js` 及同文件单测；离线跑 `cargo test/build/fmt`；写并跑 `/tmp/qck250-assert.py`；SDD 立单—批准—计划封存—实施—验证—接受；提交并推送本仓 main；经用户既有授权重启控制器与 GUI 界面（不含模型进程）；真机只读冒烟。
- 不允许（本单）：改 `cast/**`、`style/**`、`is_book_trash_name`/`book_trash_*`/`cleanup_book_trash` 的实现、`dialog.js` 的勾选框结构、设置页缓存清理 arm；对任何真实书或真实缓存目录执行删除；起停/杀 8083 python3 与 8089 llama-server；跑真导入/真提取/真删书；新增 README 或说明文档；reset/checkout/stash/amend/强推；改 QCK-247/248/249 已 ACCEPTED 的规格与证据。
- 停止条件：若发现 `还原说明.txt` 的「原位置：」行在真实数据里普遍缺失或写成相对路径（导致本单判据失效），停止并回报，不自行改 `cast/store.rs` 的说明格式；若源码现实推翻本单事实表（行号、条件、签名不符），以源码为准并在回报里说明推翻哪一条。

## 时间估算
- 代码（缓存两个新函数＋`cast_trash_matches`/`cleanup_cast_trash`/`novel_cast_trash_count`＋hard 分支与消息拼装＋`delete_residue`＋前端文案）：约 35 分钟。
- 单测（≥5 条，临时目录＋前缀陷阱＋坏说明跳过＋消息拼装）：约 25 分钟。
- 验证（全量 test 一轮 2～4 分钟、build、fmt、静态自检脚本编写与跑）：约 30 分钟。
- SDD 立单、批准、计划封存、逐条 check、接受、validate/index：约 20 分钟。
- 交付（两个提交、推送、空闲检查、重启与只读冒烟）：约 20 分钟。无外部等待。
