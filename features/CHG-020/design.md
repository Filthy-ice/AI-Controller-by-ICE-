Change: CHG-020
Version: v0.1
Spec-Hash: 9b6efd75c135c769e53b3936ab939d920a0a10409b6d4399907c38d508afb470

# CHG-020 设计

按主会话实施单 .qwen-progress/chg020-written-chapter-breakdown.md 设计成稿 A-E 落地；行号以现树 grep 为准；代码成稿逐字照实施单，闭包/借用/竞态守卫与现树冲突时做最小机械调整语义不变，调整记入偏差。基线 main HEAD=57cce38。

## A. novel_detail written_rows（REQ-001）
- novel_ui.rs novel_detail（:131）plan_rows_pack 块（:178）：`let all = novel::novel_plan_rows(name);` 之后、窗口裁剪之前，克隆 written==true 行为 written_rows: Vec<Value>；返回 json! 在 "plan_rows" 旁加 `"written_rows": written_rows,`。注意 :197 现有 `all.into_iter()` 会移动 all——written_rows 借用先行收集（克隆）后 all 仍可被移动，无需改动原句。行形状沿用 novel_plan_rows，不改 core。

## B. 分镜摘要 core 函数＋只读 RPC（REQ-002/REQ-003）
- B1 novel_storyboard_dir.rs 新增 pub fn novel_storyboard_summaries(name) -> Vec<Value>，放 _novel_storyboard_row_text 附近；helper 用现树既有 _read（rt.rs:88，经 super::* 可见）/_novel_storyboard_dir/_novel_storyboard_parse_table/vstr（common.rs:33）；Regex 同文件既有写法。逐文件：文件名 ^第(\d+)章· 取 no（<=0 跳）；7 列表 → moods（emotions 空回退 mood_owner→mood_how，与 _novel_storyboard_table 取法同款）；正文行扫「- 事件（原话）：」按 \s+(?=\d+\.) 拆场去行首编号；「- 钩子（原话）：」取原话；mood 拼「1.x 2.x」；全空章跳过；按 no 升序。只读不改分镜。
- B2 暴露：n11.rs:205 已是 `pub use novel_storyboard_dir::*;`、novel.rs:1313 `pub use n11::*;`，新 pub fn 自动到 novel:: 命名空间，无需另加 re-export 行（与 _novel_storyboard_find 同路径）。
- B3 novel_ui.rs novel_sync：read_only matches! 列表加 | "storyboard_summaries"；storyboard_view 臂后加 "storyboard_summaries" => json!({"ok": true, "rows": novel::novel_storyboard_summaries(name)}),。

## C. 前端 7 列＋两级数据＋按书缓存（REQ-004）
- C1 app.js renderNvPlanRows 附近加 let nvSbSum = { book: '', rows: null }; async ensureNvSbSum()（同书有缓存直接返回；call novel_sync op=storyboard_summaries；await 后 curBook 已变则丢弃不缓存直接返回——照现树竞态写法）；invalidateNvSbSum()；BEGIN/END-CHG020-LOGIC 块内纯函数 nvChapterBreak(no, writtenRows, sbRows)（任务行有 task 或 events/mood/hook 任一非空优先；否则分镜摘要；皆无 null）。
- C2 失效三处：checkNovelJob（:2981+）prevBusy && !js.busy 分支内加 invalidateNvSbSum()；onNvChAct sbrecalc（:3408）startNovelJob 成功返回后加 invalidateNvSbSum()；切书由 nvSbSum.book !== curBook 自然失效。
- C3 loadNovelDetail（:2519）章节表渲染前 await ensureNvSbSum()（命中缓存零 RPC）。
- C4 章节表渲染（:2563-2570）改 7 列：wrows=d.written_rows、sbrows=缓存行（仅当 nvSbSum.book===curBook）；br=nvChapterBreak；事件/钩子 .clip＋title 悬停全文；情绪 split(/\s+(?=\d+\.)/) 逐场 <br>；无 br 时三列居中「—」（现树弱化类为 .muted，替实施单占位的 .dim）；空表 colspan="7"；点击/双击/右键绑定不动。
- C5 index.html:261 表头：章号/章节/事件/情绪/钩子/字数/写入时间 七个 th（章号/字数 class="num"）；列宽走既有 setupTableResize 通用机制，不加滚动、不加固定 px。

## D. 测试（REQ-005 及守卫）
- D1 core 行为测试（tempdir 夹具 测试书甲，照本仓既有夹具风格）：novel_storyboard_summaries 两章分镜（7 列表＋事件原话行「1.甲做甲事 2.乙做乙事」＋钩子原话行）断言 events 拆两条去编号、mood「1.人物甲：平静→紧张 2.…」、hook 原话；无分镜目录空；只有表无事件/钩子行仍出 moods。测试名带 chg020 前缀供 V-001 过滤。
- D2 node 单测 crates/saobing-app/app/tests/chg020-chapter-break.test.mjs：照 qck305 提取 BEGIN/END-CHG020-LOGIC，四断言（任务行优先/无任务行取分镜/皆无 null/task=false 全空计划行不挡兜底）。
- D3 源码守卫：node 单测内加 index.html nv-chapters 表头恰 7 th 且含「字数」；app.js 章节表渲染含 colspan="7"。
- D4 全仓 grep 既有测试对 nv-chapters 4 列/colspan="4" 断言最小同步（开工实测：现树 app.js:2570 唯一 colspan="4" 即本处，tests/ 无命中）。

## 边界
- 不碰 core 提示词与伏笔链路、8083/8089、服务进程；不读真实书稿；cargo --offline；大输出落 /tmp。
