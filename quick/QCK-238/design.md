Change: QCK-238
Version: v0.1
Spec-Hash: f9544813625a3103fa311bd4a73b09a385a99ad11a586763a55aae235849b96d

# QCK-238 · Design

Change: QCK-238 · Version: v0.1 · Spec-Hash: f9544813625a3103fa311bd4a73b09a385a99ad11a586763a55aae235849b96d

## 实现方案
- 仓库：controller（`/home/zhanghaobing/骚冰控制器-rs`，分支 main，提交基线 bceee0d）。
- `crates/saobing-core/src/novel/n05.rs:17-19`：OUTLINE_ORDER 追加 "已写计划"（放"已写章节"后、"原书目录"前）；OUTLINE_LOCKED 追加 "已写计划"；OUTLINE_FREE 不变（模型只给全书计划/章节计划两段）。
- `crates/saobing-core/src/novel/n05/outline.rs`：
  1. `novel_outline_split_txt` 的 is_plan 判定加 `head.starts_with("【已写计划")`，保证该节随其余三节落进 章节计划.md；`_outline_reorder` 对【已写计划】按章号去重＋升序（复用 `_plan_dedupe`），段序由 OUTLINE_ORDER 保证。
  2. 新增 `pub fn _sec_body(txt, key)`（取节正文，去标题行）与 `pub fn novel_plan_move_lines(txt, n, from_key, to_key) -> (String, usize)`：把源段里 `第N章…` 行整行摘出、追加进目标段（同章号旧行剔除），非章节说明行留在源段；重组后经 `_outline_reorder` 排序去重。纯字符串搬移，语义判断不问模型。
  3. `novel_outline_mark_written`（REQ-001 挪入）：读完合并文本后先 `novel_plan_move_lines(txt, n, "章节计划", "已写计划")`，再做既有【已写章节】摘要行追加/替换；两步合成一次 `novel_outline_write` 原子落盘；无计划行时 move 返回 0 行（容错，只记摘要）。调用方（n18/memory_ckpt.rs:311/313、n07 重压记忆 rebuild）不改。
  4. `novel_outline_read_at`（REQ-004 迁移）：两条返回路径都过 `_plan_migrate_written_at(d, merged)`——已有【已写计划】节、无已写正文（`chapters(root,name)` 章号集合空）或【章节计划】无可搬行 → 返回 None 不动盘；有搬移 → 合并留底原文到 回收站/修改前/记忆卡/章节计划.拆分已写.<ts>.md 后 `novel_outline_write_at` 落盘并返回新合并文本。节存在即跳过 → 幂等一次。
- `crates/saobing-core/src/novel/n07.rs`（REQ-002 挪回）：删章回退第 1) 步改为在同一合并文本上先删【已写章节】行，再 `novel_plan_move_lines(new_otxt, n, "已写计划", "章节计划")`（reorder 按章号插回原位）；有任一改动才写 olds/news，沿用既有留底与 `novel_outline_write_at` 落盘路径；`novel_rollback_chapter.rs:36` 的"只删最新一章"限制不动。
- `crates/saobing-core/src/novel/n02.rs`（REQ-004 统计）：`novel_plan` 的 `planned_max` 由【章节计划】∪【已写计划】两段章号取最大；`plan` 字段仍只含【章节计划】（未写语义不变）；新增 `plan_all`＝章节计划∪已写计划正文（去重由读方 seen 集合保证，章节计划在前）。
- 按章号找行的读取点切 `plan_all`（行为等价恢复拆分前"已写行仍可见"）：`n05/plan_rows.rs` novel_plan_rows union 两段（written 仍按正文文件推导）、novel_plan_hint 查行；`n03.rs` `_raw_line`/`novel_plan_task_of`；`n11/novel_storyboard_dir.rs` `_novel_storyboard_row_text`（分镜拆已写章）；`n04.rs:377` 校准 cast block；`n05/plan_clean.rs:83` novel_plan_audit 默认文本；`n17/novel_revise_chapter.rs`/`n17/novel_clean_then_append.rs` 改章核账上下文。`novel_task_expand`/按原话拆/续排写入目标段保持 `plan`（只动未写段）。
- `crates/saobing-app/src/novel_ui.rs`：窗口包不改（rows 已是 union；未写视图起点 start=have+1 语义保持；不新增字段）。
- REQ-005 限长：`n06/novel_extend_outline.rs` wlst 由"最近 10 行"改为"最近 ≤10 行且总长 ≤1500 字（从最近一章向前截，至少留 1 行）"；`n04.rs` 校准 wlst 同口径（≤12 行 + 1500 字）。写章上下文（n14）不新增已写计划注入。
- 前端（REQ-003）：
  1. `app/index.html` 章节计划按钮行 del 之后追加 `<button class="btn-ghost small" data-nvplan="written">查看已写</button>`（BTN_META 图标化为 eye 图标，最右位次不变其它按钮）。
  2. `app/app.js`：ICONS 加 `eye`；BTN_META 加 `'nvplan:written'`；模块级 `nvPlanShowWritten/nvPlanPack/nvPlanNoteBase`；表渲染抽出 `renderNvPlanRows()`——按 `nvPlanShowWritten` 用 `r.written` 过滤窗口包 rows（默认未写），同步按钮 `.on` 高亮态与 tooltip（查看已写/查看未写），说明行显示当前视图行数与另一视图行数；`onNvPlanAct` 加 `written` 分支＝纯客户端 toggle 重渲染，零后端往返；已写行的 手动编辑/删除/让模型改 前端拦截（【已写计划】为程序记账段，`novel_plan_put_line` 只写【章节计划】，避免产生跨段重复行）；归档只读白名单 `data-nvplan` 加 `written`；换书时重置回未写视图；`view` 全文查看优先展示 `plan_all` 合并两段计划行。

## REQ-001 实现与验证
- 调用链：写章落盘 → n18/memory_ckpt `novel_outline_mark_written` → `novel_plan_move_lines(章节计划→已写计划)` → 摘要行写入 → 一次 `novel_outline_write_at` 落两文件。
- 验证：单测 `move_lines_plan_to_written_and_back`（搬移后源段无行、目标段有行、摘要段不动、段序正确）。

## REQ-002 实现与验证
- 调用链：`novel_delete_chapter`（仅最新章）→ `_novel_rollback_chapter_raw` → 删【已写章节】行 + `novel_plan_move_lines(已写计划→章节计划)` → olds/news → 留底 + `novel_outline_write_at`。
- 验证：单测 `move_lines_plan_to_written_and_back` 的反向段（已写计划→章节计划按章号排序插回）。删章路径本身依赖真实书目录，离线不测，交由真机回归。

## REQ-003 实现与验证
- 状态流：`novel_detail` 窗口包 rows（union）→ `renderNvPlanRows` 按 written 过滤渲染；toggle 不落盘不发请求。
- 验证：JS `node --check` 语法通过；界面切换与按钮态由用户下次自然操作确认（本次不做屏幕测试）。

## REQ-004 实现与验证
- planned_max/体检/缺口/按章号找行全部走两段 union 或 `plan_all`；迁移钩子挂在 `novel_outline_read_at` 两条路径，幂等（节存在即跳过）、无搬移不落盘。
- 验证：单测 `split_puts_written_plan_in_plan_file`、`read_at_migrates_written_rows_once_and_backs_up`（首读搬移+留底1份、复读不搬不留底、无正文书不建空节）、`union_rows_read_both_sections_via_plan_all`、`move_lines_sorts_and_dedupes_target`（目标段同章号去重、按章号升序）。

## REQ-005 实现与验证
- 续排/校准的已写计划行注入在行数上限（10/12）基础上加 1500 字总长上限，从最近章向前截；写章上下文注入点无新增。
- 验证：离线不可测模型注入内容，代码走查＋编译保证；不新增关键词判定。

## 影响与回滚
- 涉及文件：n05.rs、n05/outline.rs、n05/plan_rows.rs、n05/plan_clean.rs、n02.rs、n03.rs、n04.rs、n06/novel_extend_outline.rs、n07.rs、n11/novel_storyboard_dir.rs、n17 两文件、saobing-app/src/novel_ui.rs（未改）、app/index.html、app/app.js；约 434 增 70 删。
- 兼容性：书数据仍为 markdown 分节，老书首次读自动迁移并留底（幂等）；`章节计划.md` 多一节对快照/回收站按文件名操作的路径无影响（方案 A 规避 R2）；模型可改段不变（R3：搬移走合并文本整体原子重写，不与 novel_plan_put_line 抢区间）。
- 已知限制：>400 行旧书的已写视图受窗口包起点限制只显示窗口内已写行（测试期不做复杂兼容）；用户在【已写计划】外手动往【章节计划】插已写章号行会造成跨段重复，union 以章节计划行为准，不自动清理。
- 回滚：`git revert` 本次提交；已迁移的书保留【已写计划】节（回滚后旧代码把它当普通未知段留在 章节计划.md，`_outline_cut` 不受影响），无数据丢失路径。
