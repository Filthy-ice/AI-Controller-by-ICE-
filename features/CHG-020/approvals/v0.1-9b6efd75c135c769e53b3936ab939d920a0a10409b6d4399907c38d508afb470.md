# CHG-020 · 已写章节表展示事件情绪钩子

## 原始意图与来源
- 用户 2026-12-26 原话："还有，现在的已写章节应该也以计划章节那种方式展示，毕竟也拆了情绪和钩子什么的。但是字数列不要丢。"
- 主会话定稿（实施单 .qwen-progress/chg020-written-chapter-breakdown.md 设计成稿 A-E）。

## 目标与非目标
- 目标：
  1. 已写章节表由 4 列（章号/章节/字数/写入时间）升级为 7 列（章号/章节/事件/情绪/钩子/字数/写入时间），展示样式与章节计划表同款（事件/钩子单行省略＋悬停全文，情绪按场分行）；
  2. 数据两级来源：优先该章【已写计划】任务行（后端 novel_detail 去窗口全量返回 written_rows），其次该章分镜摘要（事件＝逐场事件原话、情绪＝逐场人物情绪过渡、钩子＝本章钩子原话），两者皆无显示「—」；
  3. 分镜摘要新增只读 core 函数与只读 RPC，前端按书缓存，只在进书/作业 busy→idle/重算分镜后刷新，轮询命中缓存零 RPC。
- 非目标：不改 novel_plan_rows 的行形状与 core 解析；不改分镜文件生成/重算链路（novel_storyboard/save/parse 不动）；不改章节计划表渲染；不碰 core 提示词与伏笔链路；不加横向滚动或固定 px 列宽；不迁移旧列宽 localStorage 记录。

## 事实与假设
| 标签 | 结论 | 来源 / commit / 环境 / 时间 |
|---|---|---|
| FACT | novel_plan_rows 行形状 {no,title,events[],mood,moods[],hook,written,task}，已写行 written=true | 现树 n05/plan_rows.rs 行构造 |
| FACT | 分镜文件按章存于 分镜/第NNN章·标题.md，含 7 列场景表＋「- 事件（原话）：1.… 2.…」＋「- 钩子（原话）：…」行 | 现树 _novel_storyboard_save / _novel_storyboard_table |
| FACT | novel_sync 已有 read_only op 列表（含 storyboard_view）；n11.rs 对 novel_storyboard_dir 为 glob re-export，novel.rs 对 n11 亦 glob re-export，新 pub fn 自动暴露到 novel:: 命名空间 | 现树 novel_ui.rs / n11.rs:205 / novel.rs:1313 |
| FACT | 前端弱化文本类现树为 .muted（.dim 仅 badge 变体）；.clip/.ctr/.num/.mono 均已有 | 现树 style.css |
| ASSUMPTION | 旧列宽 localStorage 4 列记录与新 7 列长度不匹配时 setupTableResize 自动回退默认，无需迁移代码 | 主会话定稿；实测行为以现树通用机制为准 |

## 行为与验收
### REQ-001: novel_detail 返回 written_rows（去窗口）
novel_detail 的 plan_rows_pack 块内，在取到全部计划行后、窗口裁剪之前，过滤 written==true 的行克隆为 written_rows（不受窗口 start/limit 影响）；返回 JSON 增加 "written_rows" 字段（与 "plan_rows" 并列）。行形状沿用 novel_plan_rows 现有字段，不改 core 解析。验收：源码守卫——novel_ui.rs novel_detail 区域含 written_rows 过滤与返回字段；cargo 全量回归绿。

### REQ-002: core 只读分镜摘要函数 novel_storyboard_summaries
novel_storyboard_dir.rs 新增 pub fn novel_storyboard_summaries(name) -> Vec<Value>：遍历分镜目录 *.md（文件名 ^第(\d+)章· 提取章号，no<=0 跳过），每章——事件＝「- 事件（原话）：」行按「空格+数字.」拆场并去行首编号；情绪＝7 列表逐场 emotions（空则 mood_owner→mood_how），拼成与计划行 mood 同形的「1.x 2.x」串并给出 moods 数组；钩子＝「- 钩子（原话）：」行原话。事件/情绪/钩子全空的章跳过；按章号升序返回 {no,events[],mood,moods[],hook}。只读文件，不改任何分镜；无分镜目录返回空。经既有 glob re-export 链暴露到 novel:: 命名空间。验收：行为测试（tempdir 夹具书脱敏 人物甲/测试书甲）——两章夹具断言 events 拆两条去编号、mood 形如「1.人物甲：平静→紧张 2.…」、hook 原话；无分镜目录返回空；只有表无事件/钩子行的章仍出 moods。

### REQ-003: novel_sync 只读 RPC storyboard_summaries
"storyboard_summaries" 加入 novel_sync 只读 op 列表；match 新增该臂，返回 {ok:true, rows: novel::novel_storyboard_summaries(name)}。不写文件、不参与归档锁以外的状态变更。验收：源码守卫——novel_ui.rs 含该 op 与臂；cargo 全量回归绿。

### REQ-004: 前端已写章节表 7 列＋两级数据＋按书缓存
app.js：新增按书缓存 nvSbSum 与 ensureNvSbSum（同书已有缓存直接返回，零 RPC；切书自然失效；await 后 curBook 已变则不缓存错书数据，照现树 loadNovelDetail 竞态写法最小实现）；纯函数 nvChapterBreak(no, writtenRows, sbRows)——有任务行（task 或 events/mood/hook 任一非空）取任务行，否则取分镜摘要行，皆无返回 null（BEGIN/END-CHG020-LOGIC 标记块包裹供 node 单测提取）；loadNovelDetail 渲染章节表前 await ensureNvSbSum()；章节表渲染改 7 列，事件/钩子 .clip＋title 悬停全文，情绪按场 <br> 分行，无数据三列显示居中「—」，空表 colspan="7"；失效三处——checkNovelJob busy→idle 转变分支加 invalidateNvSbSum()，onNvChAct sbrecalc 成功启动后加 invalidateNvSbSum()，切书由 nvSbSum.book!==curBook 自然失效。index.html nv-chapters 表头改 7 个 th：章号/章节/事件/情绪/钩子/字数/写入时间；列宽走既有 setupTableResize 通用机制。点击/双击/右键三个既有事件绑定不动。验收：node 单测四断言（任务行优先/分镜兜底/皆无 null/空任务行不挡兜底）；源码守卫——index.html 表头含 7 th 且含「字数」；app.js 章节表渲染含 colspan="7"。

### REQ-005: 既有测试同步与全量回归
全仓 grep 既有测试对 nv-chapters 旧 4 列/colspan="4" 的硬断言并最小同步（无则不动）。cargo test --offline --workspace 全绿、node --test 全绿、cargo fmt --check 零漂移。验收：回归命令实际输出落日志。

## 未决问题
无。

## 允许动作与停止条件
批准仅允许本地设计、实现与验证（cargo --offline、node 单测、本仓账本）。不部署、不重启服务、不碰 8083/8089 模型进程、不读真实书稿、不打印 key/env。只动 novel_ui.rs / novel_storyboard_dir.rs / app.js / index.html / 测试 / 本票账本；超出即停。设计成稿闭包/借用/竞态守卫与现树冲突时做最小机械调整且语义不变，调整记入偏差回报；外部契约推翻前提时记录 SPEC_DEVIATION 退回评审。

## 时间估算
开发 1-2 小时（后端两函数＋RPC 臂、前端缓存与渲染、测试四件）；验证 0.5 小时（cargo --offline 全量约数分钟＋node 秒级）；无外部等待。
