# QCK-248 · 小说工坊人物表独立存储，与文笔库彻底分开

## 原始意图与来源
- 用户 2026-12-20 本会话要求（原话）：「对，修改这个」「小说工坊这边用到的人物表，都得是小说工坊的。你不能说小说工坊人物表还掺杂用那个文底库」——即工坊与文笔库各持一份人物表，工坊链路上任何一步都不许读写文笔库那份。
- 现状问题：人物表＋关系表只有一份，落在 `文笔库/.人物/<原书txt路径哈希>.json`（`people` 人物、`edges` 关系统一存这份 json）。小说工坊每次写章/导入都在改这份文笔库资产，两边互相污染。
- 基线＝HEAD `3197d20`（QCK-247 已合入，工作树干净），仓库 controller：`/home/zhanghaobing/骚冰控制器-rs`，main。
- 规格、设计与测试全部使用 测试书甲/乙、人物甲/乙、第N章、X岁 一类占位符，不含任何真实书名、人物名、剧情，不含 API Key。

## 目标与非目标
- 目标一：工坊侧人物表存储根改成**书目录**——表文件 `<小说根>/<书名>/.人物/<anchor哈希>.json`，保存点 `<书目录>/.人物/保存点/<表文件哈希>/`，历史 `<书目录>/.人物/历史/<anchor哈希>/`。人物与关系仍同一份 json，不拆文件。
- 目标二：工坊侧所有人物表读写口（load/save/scan/merge/hist/snap/rollback/删表）一律经工坊自己的存储根，日常解析只认工坊信息（meta `src` → 工坊表目录里 `book` 字段的「导入自」兜底 → 自建书 `<书目录>/<书名>.txt`）。
- 目标三：一次性复制迁移——工坊还没表而文笔库有对应表时，把表 json＋保存点目录＋历史目录**复制**进书目录；文笔库原件一个字节都不动，也不搬走、不删除。
- 目标四：删书口径改为「表随书走」——表在书目录里，软删把整个书目录挪进 `小说/回收站/`，真删整目录 rm，文笔库自己那份不受影响；不再还原成导入前那张表，不再把表挪进文笔库回收站。
- 目标五：工坊表/保存点被删时的暂存目录落在 `小说/回收站/`，不落书目录、不落文笔库回收站。
- 目标六：整本书保存点（`<书>/保存点/<ts>/`）纳入 `.人物/`，工坊表随书的保存点一起存、一起还原。
- 目标七：忽略缓存重导时跳过 `ensure_import_cast_for_blueprint` 对旧表的那次关系复核（随后整本重扫会覆盖，白烧一次模型调用）。
- 目标八（下一单实施）：前端 novel_ui/cast_ui/app.js/dialog.js 全部改接工坊根并摘掉「连人物表一起彻底删」勾选，删书清账文案改「人物表随书一起进回收站；文笔库自己那份不受影响」。
- 非目标：不改 `crates/saobing-core/src/style/**`（incremental/harvest 等）、不改 `style_ui.rs`、不改 `cast_ui.rs`、不改 `app.js`/`dialog.js`、不改 `novel_ui.rs:324` 那行调用（属前端单）；不改 cast 子模块（calls/age/refine/update/relation_audit/relations/reconcile/prompt_graph/scan_core/merge）的内部逻辑与函数签名（root 参数含义不变，只是工坊调用方传书目录）；不改任何语义判定口径，不新增关键词正则猜剧情，不在提示词里硬编码人名/关系组合/剧情例子；不重启控制器与模型服务（8083/8089 不动）；不做真机点选验收。

## 事实与假设
| 标签 | 结论 | 来源 / commit / 环境 / 时间 |
|---|---|---|
| VERIFIED_CODE | cast 模块是 root 参数化的：`cast_dir(root)=root/.人物`（`crates/saobing-core/src/cast.rs:106`），`cast_file(root,path)=cast_dir(root)/<style::ckpt_key(path)>.json`（`cast/store.rs:6`）。把 root 传成书目录即等于把表放进书目录。 | HEAD 3197d20，2026-12-20 |
| VERIFIED_CODE | cast 子模块里 `style_root` 参数只用于人物表存取（`anchor`/`load`/`save`/`hist_*`/`cast_file`），`style::` 仅调纯函数 `norm`/`ckpt_key`/`verbatim_find`，不读写文笔库目录。 | 同上 |
| VERIFIED_CODE | 工坊侧现存全部走文笔库根：`crates/saobing-core/src/novel/rt.rs:365-373,385,401,446-455,471-481,484-515,563-607` 的 shim 都传 `style_root()`；`n08/with_cast_in_import.rs:115,123,137,151,164,178,193,207,285,288,298,312,326,339,353,368,382,474,516`、`n01.rs:209`、`n18/memory_ckpt.rs:601` 亦传 `&style_root()`。 | 同上 |
| VERIFIED_CODE | 删除暂存根写死在 root 上：`cast/store.rs:181` 用 `style_root/回收站/人物表.<ts>/`；`cast/snapshots.rs:165` 用 `style_root/回收站/人物表回退剔除/`；`snapshots.rs:223` 用 `style_root/回收站/人物表保存点/`。文笔库调用方（`style/incremental.rs`、`style_ui.rs`）依赖该现口径，故只加 `_in` 版本、原函数保留为包装。 | 同上 |
| VERIFIED_CODE | 保存点根跟着表文件走：`cast/snapshots.rs:7 snap_root(fn_path)=fn_path.parent()/保存点/<表文件哈希>`，表搬进书目录后保存点自动落 `<书目录>/.人物/保存点/`；历史根 `cast/history.rs:7 hist_root(root,anchor)=root/.人物/历史/<anchor哈希>` 需把 root 换成书目录。 | 同上 |
| VERIFIED_CODE | 工坊钥匙解析现依赖文笔库目录：`cast/book.rs:7 book_src` 在 meta 无 `src` 时用正则「导入自 …」扫 `cast_dir(style_root)` 里各表的 `book` 字段；`book.rs:47 anchor` 再兜底 `<书目录>/<书名>.txt`。 | 同上 |
| VERIFIED_CODE | `novel_list` 的字数/章数只取 `novel::chapters`＝`<书>/章节/*.md`（`crates/saobing-core/src/novel.rs:247-258`），`.人物/*.json` 既不算章也不算字数，无需额外排除。 | 同上 |
| VERIFIED_CODE | 整本书保存点是挑文件复制，不复制整目录：`crates/saobing-core/src/novel/n18/snap_root.rs` 的 `novel_snap_save` 只拷 `NOVEL_SNAP_CARDS` 九张卡＋`章节/*.md`＋`分镜/*.md`＋`novel.json`，**不含 `.人物/`**；`novel_snap_restore` 同样只回这些。故必须显式把 `.人物/` 纳入存与还原。 | 同上 |
| VERIFIED_CODE | 写前三件复制的是工坊表本身：`n06/novel_snapshot_before_write.rs:23-27`、`n06/novel_refresh_prewrite.rs:29-35`、`n06/novel_restore_prewrite.rs:25-29` 都用 `style_cast_file(&anchor)`（＝`cast_file(style_root(), anchor)`）与 `<书>/.写前/第NNN章/_人物表.json` 互拷；根换成书目录后三件天然指向同一份工坊表。 | 同上 |
| VERIFIED_CODE | QCK-247 的删书判据与调用面：`n01.rs:168 cast_on_delete_action`、`n01.rs:192 novel_cast_on_delete`（keep/trash/purge 三路，内部调 `style_cast_delete_file`/`_cast_hist_retire`）＋ `n01.rs:1285-1320` 7 条判据单测；唯一调用方 `crates/saobing-app/src/novel_ui.rs:324`。 | 同上 |
| VERIFIED_CODE | `ensure_import_cast_for_blueprint`（`n08/with_cast_in_import.rs:455-522`）在 `has_people` 为真时仍调一次 `novel_cast_audit_relations`（:472-478）；调用点 :760 位于 `memory && srv_on` 分支，随后 :778/:838/:880 的 `_with_cast_in_import_guarded` 在 `no_cache` 为真时走 `resume=false,merge=false` 整本重扫（:251-255），那次复核结果被整体覆盖。 | 同上 |
| ASSUMPTION | 用户机器上已存在的工坊书，其人物表当前都在 `文笔库/.人物/`；迁移后首次访问工坊侧任一表口时按钥匙复制过来。老书若 meta 无 `src` 且工坊目录还没有任何表，本次 ensure 允许读一次文笔库表目录做「导入自」兜底以定位复制源。 | 2026-12-20，待真机验收 |
| ASSUMPTION | 前端（novel_ui/cast_ui/app.js/dialog.js）改完前，`saobing-app` 侧仍有以文笔库根直调 `cast::` 的入口（`novel_ui.rs:22,139,384,900-960,1142`）；本单靠保留 `novel_cast_on_delete` 过渡实现使 workspace 编译通过，这些入口由下一单改接工坊根。 | 同上 |

## 行为与验收
### REQ-001: 工坊人物表存储根＝书目录
WHEN 小说工坊链路要读写这本书的人物表 THEN 软件 SHALL 以书目录为存储根：表文件 SHALL 落在 `<小说根>/<书名>/.人物/<anchor哈希>.json`，保存点 SHALL 落在 `<书目录>/.人物/保存点/<表文件哈希>/`，历史 SHALL 落在 `<书目录>/.人物/历史/<anchor哈希>/`；人物与关系 SHALL 继续同存这一份 json（不拆文件）。WHEN 书目录不存在 THEN 工坊侧解析 SHALL 返回「没有这本书」的空结果而非创建目录。单测 SHALL 断言工坊表/保存点/历史三条路径前缀都在书目录内。

### REQ-002: 工坊链路上零读写文笔库那份表
WHEN 工坊侧解析人物表钥匙 THEN 软件 SHALL 只用工坊自己的信息：meta 的 `src` 优先 → 否则扫 `<书目录>/.人物/` 里各表 json 的 `book` 字段做「导入自 …」兜底 → 否则自建书用 `<书目录>/<书名>.txt`。WHEN 工坊表已存在 THEN 解析与读写 SHALL NOT 读、写、列举或 stat 文笔库人物表目录任何路径。WHEN 在 `saobing-core/src/novel/**` 与 `saobing-core/src/cast/workshop.rs` 之外的工坊读写口搜索 `style_root()` 用于人物表 load/save/hist/scan/merge/delete THEN SHALL 零命中（唯一允许处是 `workshop::ensure` 内部那次一次性迁移复制的源路径）。测试：静态自检脚本逐条列出命中并给出允许理由，落盘核对。

### REQ-003: 一次性复制迁移且文笔库原件字节不变
WHEN 工坊侧还没有这本书的表而文笔库有对应表 THEN 软件 SHALL 一次性复制表 json＋`文笔库/.人物/保存点/<表文件哈希>/` 整目录＋`文笔库/.人物/历史/<anchor哈希>/` 整目录到工坊对应位置，并返回工坊的 (store_root, anchor)。WHEN 迁移完成 THEN 文笔库三份原件 SHALL 逐字节不变（不移动、不删除、不改写）。WHEN 复制中途失败 THEN 软件 SHALL NOT panic、SHALL NOT 在工坊位置留下半截表（表 json 先写临时文件再 rename；目录逐文件复制，任一失败即返回可诊断说明）。WHEN 工坊已有表 THEN 再次解析 SHALL 是纯读取、零副作用，SHALL NOT 覆盖工坊表、SHALL NOT 读文笔库；此时文笔库那份被改也不影响工坊内容。单测 SHALL 覆盖：复制后工坊三处都在＋文笔库 sha256 前后一致；二次 ensure 幂等；工坊侧写表后文笔库字节不变（隔离 A）；文笔库侧写表后工坊字节不变（隔离 B）。

### REQ-004: 删书时人物表随书走
WHEN 删整本书（软删）THEN 书目录（含 `.人物/` 表、保存点、历史）SHALL 作为一个整体进 `小说/回收站/<书名>.<ts>/`，文笔库自己那份 SHALL NOT 被动。WHEN 彻底删除（hard）THEN 书目录连同 `.人物/` SHALL 一起真删，文笔库那份 SHALL 仍在原地。WHEN 删书 THEN 软件 SHALL NOT 再「还原成导入之前那张表」、SHALL NOT 把工坊表挪进文笔库回收站。本单 SHALL 移除 QCK-247 的 `cast_on_delete_action` 纯判据与其 7 条单测（口径被本单取代），并 SHALL 把 `novel_cast_on_delete(name, hard, drop)` 保留为过渡实现：只返回一句说明「人物表在书目录里，随书一起进回收站/一起删除；文笔库自己那份不受影响」，不再动任何表文件、不再调 `style_cast_delete_file`/`_cast_hist_retire`，签名不变以便 `novel_ui.rs:324` 继续编译（下一单彻底摘掉）。单测 SHALL 覆盖软删与 hard 两条：工坊表随书进小说回收站、文笔库原件仍在。

### REQ-005: 工坊表与保存点删除暂存进小说回收站
WHEN 工坊侧删除表文件或保存点（软删）THEN 暂存目录 SHALL 落在 `小说/回收站/` 之下（`人物表.<ts>/`、`人物表回退剔除/`、`人物表保存点/`），SHALL NOT 落在书目录里，也 SHALL NOT 落在文笔库回收站。WHEN 为文笔库保留既有行为 THEN `cast::delete_file`/`cast::snap_restore`/`cast::snap_delete` 三个原函数 SHALL 保留为「暂存根＝自身 root」的包装，签名与行为不变，新增 `_in` 版本（`delete_file_in`/`snap_restore_in`/`snap_delete_in`）接受显式暂存根，命名照既有 `read_cache_in`/`write_cache_in` 惯例。WHEN 工坊侧 hard 真删 THEN SHALL 直接删表并清该表的保存点与历史目录，不进任何回收站。单测 SHALL 断言 `delete_file_in` 的落点是小说回收站，且书目录与文笔库回收站都没有出现该暂存目录。

### REQ-006: 忽略缓存时跳过旧表复核
WHEN 导入作业带 `no_cache:true`（勾「忽略缓存，重新提取」）THEN `ensure_import_cast_for_blueprint` SHALL NOT 再对旧表跑 `novel_cast_audit_relations`（随后整本重扫 `resume=false` 会整体覆盖，属多烧一次模型调用），并 SHALL 在进度里说明「忽略缓存：跳过旧表复核，随后整本重建」。WHEN `no_cache:false` THEN 既有复核行为 SHALL 与改动前一致。验证：`no_cache` 参数 SHALL 贯通函数与调用点（静态自检核对），不造真模型测试。

### REQ-007: 整本书保存点包含工坊人物表
WHEN 存整本书保存点 THEN 软件 SHALL 把 `<书目录>/.人物/` 一并复制进 `<书>/保存点/<ts>/.人物/`（含表 json、保存点子树、历史子树），并在保存点消息/清单里体现人物表份数。WHEN 回到某保存点 THEN `<书目录>/.人物/` SHALL 换回那个点的副本，被换下来的现表 SHALL 先进书目录回收站留底（与现有「回退剔除」同套路）。WHEN 保存点里没有 `.人物/`（老快照）THEN 还原 SHALL 保持原样不报错，并在说明里写明那时没有工坊表。单测 SHALL 覆盖存＋还原一条链：改表→存保存点→改回→还原后工坊表内容＝保存点那份。

### REQ-008: 书目列表与字数不受新目录影响
WHEN `novel_list` 统计章数与字数 THEN SHALL 仍只取 `<书>/章节/*.md`，`.人物/` 下的 json SHALL NOT 被当成章节、SHALL NOT 计入字数。验证：静态自检核对 `novel::chapters` 取值路径未变＋单测在书目录里建 `.人物/x.json` 后断言章数/字数不含它。

### REQ-009: 文笔库侧零改动
WHEN 本单实施 THEN `crates/saobing-core/src/style/**`、`crates/saobing-app/src/style_ui.rs`、`crates/saobing-app/src/cast_ui.rs`、`crates/saobing-app/app/app.js`、`crates/saobing-app/app/dialog.js`、`crates/saobing-app/src/novel_ui.rs` SHALL 与基线零 diff（`git diff --name-only` 里不出现这些路径）。WHEN 文笔库继续用它自己那份表 THEN 行为 SHALL 与改动前逐路径一致。

### REQ-010: 前端改接工坊根（下一单实施，本单留 todo）
WHEN 实施前端单 THEN `crates/saobing-app/src/novel_ui.rs` 的 `cast_file`（:22-31,:139-173）与 `delete_residue`（:384-414）、`cast_*` 作业（:807,:860-955,:1142）SHALL 改接工坊存储根并彻底摘掉 `novel::novel_cast_on_delete` 调用（:324）；`cast_ui.rs` SHALL 按表文件所在路径判定暂存根（在 `小说/` 下用小说回收站，在 `文笔库/` 下用文笔库回收站）；`app.js` SHALL 去掉 `#dlg_drop_cast` 勾选与 `delArgs.drop_cast`；`dialog.js` 的 `delete_confirm` collect SHALL 去掉 `drop_cast`；删书清账文案 SHALL 改为「人物表随书一起进回收站；文笔库自己那份不受影响」。本单不动这些文件，仅记录要求。

### REQ-011: 离线回归与门禁
WHEN 跑 `cargo test --offline --workspace` THEN SHALL 全绿：基线 279 passed 之上删除 QCK-247 的 7 条判据用例、新增不少于 8 条工坊隔离/迁移/删书/暂存根用例（预期 ≥280）。WHEN 跑 `cargo build --offline --workspace` THEN SHALL 构建成功（退出码 0）。WHEN 跑 `cargo fmt --all -- --check` THEN SHALL 无差异（退出码 0）。WHEN 跑静态自检脚本 THEN 工坊链路（`saobing-core/src/novel/**`）上以 `style_root()` 读写人物表的命中 SHALL 为 0（`workshop.rs` 迁移源除外）。测试 SHALL 只打临时目录或占位书名，SHALL NOT 读写用户真实书稿/文笔库段落，SHALL NOT 触发弹窗、真导入、写章、真模型调用。

## 未决问题
- 老书（meta 无 `src`、工坊目录里也还没有表）的迁移源识别依赖读一次文笔库表目录的 `book` 字段；一旦复制完成，后续解析只认工坊目录。若某本老书在文笔库里也没有对应表，则工坊从空表开始，不视为失败。
- 迁移后文笔库那份仍留在原地（用户可自行去 文笔库 → 人物表 处理），本单不做清理，也不提供「删除文笔库旧副本」按钮。
- 书从 `小说/回收站/` 还原后，工坊表随目录一起回来（同目录整体搬运），无需额外配对。

## 允许动作与停止条件
- 允许：本地修改 Rust（`saobing-core`）、离线跑 `cargo test/build --offline`、`cargo fmt --check`、静态自检脚本、SDD 记录到 IMPLEMENTING 并把本单做完的后端任务标 done；写/读 `/tmp` 与临时目录。
- 不允许（本单）：改前端文件、`sdd check/accept`、`git commit/push`、重启控制器或 GUI、起停任何进程（尤其 8083 python3 与 8089 llama-server）、碰 systemd、新增 README/说明文档。
- `/home/zhanghaobing/小说` 与 `/home/zhanghaobing/文笔库` 的真实内容一律不读、不输出；如需真书路径只用 `/home/zhanghaobing/小说/测试专用书`，且不手改任何用户书数据；不输出任何 API Key；报告/日志/注释/测试只用占位书名。
- 语义判定口径不变：本单只做存储/路径/文件搬运，不新增关键词正则猜剧情，不在提示词里硬编码关系组合、人名或剧情例子，不改既有按钮位置与分组。
- 停止条件：若发现设计上拿不到书名/存储根、或某处必须改 cast 子模块内部逻辑才能落书目录，停止并回报，不自行改架构；若源码现实推翻本单事实表（行号、条件、签名不符），以源码为准并记录 SPEC_DEVIATION 退回 SPEC_REVIEW。

## 时间估算
- 后端（新增 `cast/workshop.rs`＋三个 `_in` 版本＋rt.rs shim 改接＋n01/n06/n07/n08/n18 调用点＋保存点纳入 `.人物/`＋≥8 条单测）：约 90 分钟。
- 验证（全量 test 一轮 2～4 分钟、build、fmt、静态自检脚本编写与跑）：约 35 分钟。
- SDD 立单、批准、计划封存与任务收口：约 25 分钟。
- 前端单（下一单）与交付（提交/推送/重启冒烟）：另计约 60 分钟，本单不含，无外部等待。
