# QCK-253 · 开册不再迁移文笔库人物表；忽略缓存重导先挪旧表进历史；原书 txt 不在显式报错

## 原始意图与来源
- 用户 2026-12-20 本会话确认三条改法（对 QCK-253 简报回复「确认」）：
  1. 开册（在工坊打开/解析这本书）不再把文笔库旧人物表迁移进书目录；
  2. 勾「忽略缓存，重新提取」重导入时，先把现存的工坊主表＋保存点挪进历史，再整本重扫；重扫失败/取消期间保持「没有旧表」；
  3. 登记的原书 txt 不在时，重扫／建表／忽略缓存重导一律显式报错或显式提示，不许静默沿用旧表。
- **本单推翻 QCK-248 已批准行为中的「开册一次性迁移拷贝」**（`ensure_report` 在工坊无 `.人物/` 时把文笔库主表＋保存点整树＋历史整树复制进书目录）。推翻依据＝用户本次对三条改法的明确确认取代旧批准；QCK-248 的「已有 `.人物/`＝不再迁移（删表不复活）」守卫与「文笔库一个字节都不动」口径继续保留。
- 实测背景（用户现场，不复测）：某在册书的工坊主表是文笔库旧表的逐字节拷贝（schema2、无 age_src），其登记 src 已不存在；最近一次勾「忽略缓存」的导入停在文风弹窗取消，重扫没跑成 → 旧表原样留在工坊位，看不出重扫有没有发生。
- 基线＝HEAD `4866472`（QCK-252 已 ACCEPTED；开工前 `git status` 干净）。仓库 controller：`/home/zhanghaobing/骚冰控制器-rs`，分支 main。
- 本规格、设计、任务与证据一律脱敏：只出现「测试书甲／人物甲／X岁／第 N 章」一类占位，不含真实书名、人物名、年龄、书稿内容；证据只含结构断言、测试数字与构建输出。

## 目标与非目标
- 目标一：`cast::workshop::ensure_report` 不再有复制迁移这一步——工坊没有主表时只返回 (存储根, 钥匙) ＋ 引导文案；`migrate` 与其专用辅助函数（`copy_file_atomic`/`copy_dir_tree`）随调用方消失一并删除。
- 目标二：新增 `cast::workshop::stash_for_rebuild`——把工坊现存主表 json **rename** 进 `.人物/历史/<钥匙>/重扫前主表.<ts>.json`（符合 `hist_list` 正则，历史界面能列能还原），把 `.人物/保存点/<钥匙>/` 整树 **rename** 进同目录 `保存点.<ts>/`，并在同目录 `还原说明.txt` 追加原位置／原书／条数／两条 mv 还原命令；`.人物/` 目录保留；只挪不删；不碰文笔库。
- 目标三：导入链路 `no_cache` 分支改用 `stash_for_rebuild` 留底（取代原来的 `hist_save(label="import")` 拷贝），并把说明串带进最终消息；未勾「忽略缓存」时留底逻辑一字不改。
- 目标四：原书 txt 不在时三处都显式化——「给这本书建人物表…」「重新提取」两个入口拒绝且不动旧表；蓝图前预扫不再静默 return，给出「没有人物事实注入、不拿旧表顶替」的进度提示。
- 目标五：前端两处文案与事实一致（勾选项说明、空表状态行），并把后端引导文案带出去作优先显示；不改按钮顺序、图标、排布，不新增 RPC。
- 非目标：不清理已被 QCK-248 迁移进书目录的旧拷贝（用户勾忽略缓存重导或删表重建时才挪走）；不改文笔库侧任何代码路径（提取前置建表等仍只认文笔库根）；不改 QCK-250 的彻底删除口径；不动 QCK-251；不改 `cast_scan` 停止时「存进度档」的既有行为；不在本单重启进程、不 push、不 accept。

## 事实与假设
| 标签 | 结论 | 来源 / commit / 环境 / 时间 |
|---|---|---|
| VERIFIED_CODE | `cast/workshop.rs:151-202`（HEAD 4866472）`ensure_report` 在工坊无主表且 `.人物/` 不在时收集 sources 调 `migrate:120-147` 复制文笔库表／保存点／历史；`:169-176` 是「`.人物/` 已在＝不再迁移」守卫。 | 同上 |
| VERIFIED_CODE | `migrate` 只有 `ensure_report` 一处调用；`copy_dir_tree`/`copy_file_atomic` 只被 `migrate`（及 `copy_dir_tree` 自身）使用；`book_src` 另有 `prompt_graph.rs:1681` 调用者。删除迁移不伤及其它链路。 | 全仓 grep，HEAD 4866472 |
| VERIFIED_CODE | `cast/history.rs:30-52` `hist_list` 用正则 `^(.+)\.(\d{8}-\d{6})(?:-(\d+))?\.json$` 列历史；`:62-70` `stash_note` 向目录追加 `还原说明.txt`；`hist_root＝.人物/历史/<ckpt_key(anchor)>/`，`snapshots.rs` `snap_root＝保存点/<ckpt_key(表文件绝对路径)>`。 | 同上 |
| VERIFIED_CODE | `n08/with_cast_in_import.rs:85-91` 导入前用 `cast_hist_save(..., "import")` 留历史拷贝；`:98` 沿用分支条件 `people_n>0 && !no_cache`；`:250-254` 原为 `no_cache → (resume=false, merge=false)`；`:447-525` 蓝图前预扫在无表且 src 不在时静默 return。 | 同上 |
| VERIFIED_CODE | `cast/scan_core.rs:191-197` resume=true 读现存表的 `scan.offset` 续扫，读不到＝从空表 offset 0 整本扫；`:244-246` 循环第一句就是 `stop()` 检查，故 stop 恒真时不落任何网络调用。 | 同上 |
| VERIFIED_CODE | `novel_ui.rs:911-916`（cast_build）与 `:976-981`（cast_reextract）已显式检查原书 txt 并拒绝、不动旧表；`app.js:3118` 勾选项 label、`:3367` 空表状态行。 | 同上 |
| ASSUMPTION | no_cache 时旧表已挪走 ⇒ `ensure_import_cast_for_blueprint` 的无表分支会在空表上以 (resume=true, merge=true) 整本预扫，导入末尾的同一套参数只会续扫剩余轮次，不会重复烧整本模型；预扫没跑成（src 不在／被中断）时这里同样从空表整本扫或显式失败。 | 2026-12-20，由 V-001/V-002 断言代码路径与用例覆盖，真机模型消耗由下一单冒烟复核 |
| ASSUMPTION | 重扫被取消时 `cast_scan` 仍会落一份 0 人的进度档（既有行为）：工坊位「没有旧表内容」成立，但文件可能以空表存在，界面显示 0 人而不是引导文案。 | 同上，本单不改 `cast_scan` |

## 行为与验收
### REQ-001: 开册不再从文笔库迁移人物表
WHEN 工坊这本书没有主表（无论 `.人物/` 在不在）THEN `ensure_report` SHALL NOT 读取或复制文笔库任何文件，并 SHALL 返回 `(Some((书目录, 钥匙)), Some(引导文案))`；引导文案 SHALL 同时提到「点『给这本书建人物表…』整本扫建」「原书 txt 不在会明确报错」「不会拿文笔库旧表顶替」。WHEN 书目录不在或钥匙解析不到 THEN SHALL 返回 `(None, Some(原因))`。`migrate`／`copy_dir_tree`／`copy_file_atomic` SHALL 随调用方消失而删除。验收＝V-001 用例「开册不再迁移_工坊无表只给引导文案且文笔库一个字节没动」＋ V-002 结构断言 A1。

### REQ-002: 忽略缓存重导先把旧表连保存点挪进历史
WHEN 用户勾「忽略缓存，重新提取」且工坊有主表 THEN 导入链路 SHALL 先调 `stash_for_rebuild`：主表 json 以 **rename** 落 `.人物/历史/<钥匙>/重扫前主表.<ts>.json`（SHALL 能被 `hist_list` 以标签「重扫前主表」列出并原样搬回），保存点整树以 **rename** 落同目录 `保存点.<ts>/`，SHALL 在同目录 `还原说明.txt` 追加原位置／原书／人数／关系数与两条 `mv` 还原命令；`.人物/` 目录 SHALL 保留（不再迁移的守卫靠它）；SHALL NOT 删除任何文件，SHALL NOT 触碰文笔库。WHEN 工坊没有主表 THEN SHALL 返回 None 且不建任何目录。WHEN 未勾「忽略缓存」THEN 留底逻辑 SHALL 与基线完全一致（历史里留 `import` 拷贝、旧表留在原地）。验收＝V-001 用例「重扫前旧表连保存点一起挪进历史且可还原／工坊没主表时挪移不给结果也不建任何目录／忽略缓存重导先挪旧表进历史且取消后不沿用旧表／没勾忽略缓存时旧表留在原地只存历史拷贝」＋ V-002 A2/A3。

### REQ-003: 原书 txt 不在时显式报错或显式提示
WHEN 「给这本书建人物表…」或「重新提取人物表」拿到的原书路径为空或文件不在 THEN 系统 SHALL 直接返回失败说明（分别说明「没登记原书 txt」与「原书 txt 不在（路径）」），并且 SHALL NOT 挪走、删除或改写任何已有表。WHEN 蓝图前的预扫发现原书 txt 不在且工坊没有表 THEN SHALL 输出一条进度提示，写明「原书 txt 不在（路径）」「这次没有人物事实注入」「人物表不会拿旧表顶替」，并 SHALL NOT 从文笔库复制表来顶替。验收＝V-001 用例「预扫在原书txt不在时给显式提示且不顶替旧表」「原书路径为空与文件不在都给出拒绝文案」＋ V-002 A4。

### REQ-004: 前端文案与实际口径一致
`app.js` 勾选项 label SHALL 在原句末尾追加「勾上会把这本书现有人物表挪进历史（可还原），重扫完成前人物表页显示无表」；空表状态行 SHALL 改为「《书名》工坊还没有自己的人物表：点『给这本书建人物表…』（原书 txt 不在会明确报错，不拿文笔库旧表顶替）」，并在 `novel_detail` 带回的 `cast_guide` 非空时优先显示后端引导文案。按钮顺序、图标、其它排布与其它 label SHALL 零改动。验收＝V-002 A5/A6 ＋ V-005 静态复核。

### REQ-005: 回归不劣化
「已有 `.人物/`＝不再迁移（删表不复活）」守卫、`ensure_local`／`load_book_local` 不迁移入口、`delete_book` 暂存口径、文笔库侧链路 SHALL 保持不变；`cargo test --workspace` SHALL 全绿且 passed 数不低于基线 304（本单新增 6 条用例后为 310），`cargo fmt --all -- --check` SHALL 无 diff，`cargo build -p saobing-app` SHALL Finished。验收＝V-001＋V-003＋V-004。

## 未决问题
- 无阻塞问题。真机冒烟（开一本在册书勾忽略缓存重导、看历史里能否列到「重扫前主表」并还原）与 accept/push 由下一单做；本单不重启任何进程。
- 已被 QCK-248 迁移进书目录的旧拷贝不在本单清理范围（用户勾忽略缓存重导或删表重建时才挪进历史）。

## 允许动作与停止条件
- 允许：编辑 `crates/saobing-core/src/cast/{workshop,history}.rs`、`crates/saobing-core/src/novel/n08/with_cast_in_import.rs`、`crates/saobing-core/src/novel/rt.rs`、`crates/saobing-core/src/cast.rs`、`crates/saobing-app/src/novel_ui.rs`、`crates/saobing-app/app/app.js` 及对应测试；跑 fmt/test/build 与结构断言；提交本仓（不 push）。
- 停止：若发现 `migrate` 还有本单未登记的调用方、或 `stash_for_rebuild` 的 rename 目标与历史界面正则不符，停止并汇报；若发现测试需要真实模型服务，改用桩／取消路径而不是起服务；不重启控制器或界面，不碰 8083/8089，不删任何用户的书，不改文笔库侧代码路径。

## 时间估算
- 实施（core 删迁移＋新增挪移＋导入链路＋app 侧守卫＋前端文案）约 60 分钟；测试改写与新增用例约 40 分钟；回归（fmt/test/build）约 15 分钟；SDD 记录与提交约 20 分钟。合计约 2 小时，无外部等待。
