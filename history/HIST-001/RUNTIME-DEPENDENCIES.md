# HIST-001 运行时的依赖关系（存量基线补充说明）

> 本文件是 `history/HIST-001` 的基线补充说明（不改批准快照与 Spec 哈希），说明小说工坊与文笔库不是独立模块：**小说本身是一条按章节串行的状态机**，文笔库/人物表/全局任务锁都在这条链上读写或阻塞。

## 1. 一本书 = 按章串行的状态机

```mermaid
flowchart LR
  C1["第 1 章写出"] --> S1["章节/第001章 落盘\n记忆卡更新\n人物表更新\n.写前/第001章快照"]
  S1 --> IN2["写第 2 章输入：\n人物状态/前情摘要/故事线/其他/未回收伏笔\n+ 第1章全文 + 人物表 + 文笔参考"]
  IN2 --> C2["第 2 章写出"]
  C2 --> S2["章节/第002章 落盘\n记忆卡更新\n人物表更新\n.写前/第002章快照"]
  S2 --> IN3["写第 3 章输入（同上 + 跨章检索 .章节检索.json 召回 <= N-2 章）\n+ 分镜/第003章（依赖任务单与第2章尾指纹）"]
  IN3 --> C3["第 3 章写出"]
  C3 --> SN["删章只能删最新章：\n.写前/第NNN章 整张还原卡片/novel.json/人物表\n或按章号回退卡片 + cast 历史档 chNNN"]
```

### 1.1 第 N 章的运行时输入（`n14::_novel_write_chapter`）

| 输入 | 来源 | 运行时说明 / 代码 |
|---|---|---|
| 设定卡 / 人物状态 / 大纲 / 前情摘要 / 故事线 / 伏笔清单（未回收） | `~/小说/<书>/*.md` | `n09::novel_context`（`n09.rs:156-178`）：故事线掐头留尾 4000 字，伏笔只喂未回收 800 字；`next_no = 已存最大章号 + 1` |
| 上一章全文（头 4000＋尾 cap，最多 8000） | `章节/第(N-1)章` | `n09::novel_prev_chapter_block`（`n09.rs:185-217`）；开头必须接住上一章场景 |
| 本章计划 / 任务单（事件、情绪、钩子、分卷） | `大纲.md` 解析结果 | `novel_plan` / `novel_plan_task_of`（`n02.rs:250`、`n03.rs:750`）；缺任务单时写前先 `novel_task_expand`（`n14.rs:192-257`） |
| 写前常识核对 / 事实核对 / 写前问答 | 计划行+人物状态卡；`ask_ui` 题 | `n14.rs:284/301/319`；这些步骤依赖当前卡片，作者在对话框回答的「口径」可写进人物状态卡 |
| 分镜 / 场景账 | `分镜/第NNN章*.md`；任务单事件 + 上一章尾指纹 | `n11::novel_storyboard`（`n11.rs:928`）：任务单指纹或上一章指纹变化即过期重算；分镜覆盖任务单事件与情绪 |
| 跨章检索片段 | `~/小说/<书>/.章节检索.json`（旧章切块向量）＋ 8089 编码器 | `n09::novel_retrieve_block`（`n09.rs:433`）：只召回 `<= N-2` 的旧章（不召回上一章），query=计划+本章要求+上一章尾 700；`novel_retrieve_index`（`n09.rs:326`）按章 mtime/size 增量重编 |
| 人物关系表 | `~/文笔库/.人物/<hash>.json` | `novel_cast_block`（`n14.rs:502`）经 `rt` 读 cast；用于提示词里锁定关系与称呼方向 |
| 文笔参考 | `~/文笔库/index.json` + `条目/*.md` + `向量/*.f32` + 可选 8089 | `n14.rs:456 style_pick_for_chapter` → `style::pick_for_chapter`（`style.rs:3828`）：跳过 `fit_state=="存疑"` 条目，按类目词/首标签/向量命中抽样 30 段、每段≤200 字；无模型/无编码器时降级为标签兜底 |
| 文笔格式 / 写作技能 / 人名池 / 时间线 / 物品其他事实 | `文笔格式.md`、`写作技能.md`、`小说名字池.json`、`前情/其他/分镜时间线` | `n10` 风格档案与技能块、`n11::novel_timeline_block`（`n11.rs:1387`）、`n18::novel_other_facts_block`（`n18.rs:732`） |

### 1.2 第 N 章的运行时输出（写出后立刻成为下一章依赖）

1. **章节文件**：`章节/第NNN章·名.md`（`n14.rs:1735-1740` 写盘；写前 `.写前/第NNN章/` 快照在 `n14.rs:186`，含设定卡/人物状态/大纲/前情摘要/故事线/其他/伏笔清单/novel.json/.记忆进度.json/_人物表.json）。
2. **长期记忆卡**：`novel_update_memory`（`n14.rs:1810` 调 `n18.rs:1233`）：人物状态、前情摘要、故事线、其他、伏笔清单、`.记忆进度.json` 断点；下一章的 `novel_context` 立即读新卡。若卡更新失败只附警告不阻止章节保存 → 下一章会拿到旧卡（运行时一致性风险）。
3. **人物表**：`lib.rs` 写章任务在章节完成后调 `cast::novel_cast_update`（`lib.rs:1867`；改章在 `lib.rs:1965`）：用新正文抽人/关系并 `union` + `hist_save(chNNN)` + `cast_merge`/`drop_folded` + 读 `人物状态.md` 做 `card_sync`/`card_reconcile`，写回 `.人物/<hash>.json`。下一章提示词的人物关系表、文笔库按在场人物筛选都会立即受它影响。
4. **novel.json**：追加本次 history（`req_score/req_hard/redo/sb/ts` 等）、当前 model/port、完结标记（`n14.rs:1780-1805` 一带）。
5. **分镜同步**：写完章后分镜文件名与章节文件名对齐（`_novel_storyboard_sync_name`，`n14.rs:1741` 一带）。

### 1.3 并发与锁的运行时约束

- **同一本书只能一路写**：`novel_book_lock`（`n12.rs:1006-1058`）用书目录 `.写.lock` 文件锁 + 线程内可重入计数 `NOVEL_LOCKS_OWNED`；`novel_write_chapter` 用非阻塞锁（`n12.rs:1088`），锁不到直接报错；`novel_update_memory` 重新拿同一把锁（`n18.rs:1233-1240`，同线程可重入）。
- **两本一起写**：`novel_job(write_two)` 用两个线程分别写不同书（`lib.rs:2075/2080`），单书锁允许不同书并行。
- **全局只有一条任务槽**：`novel_job`、`style_job`、`wizard_job` 共用 `job_begin` 互斥（`lib.rs:195`）、`JOB_CANCEL`（`lib.rs:175/249`）和 `PENDING`+`Condvar` 的 `ask_ui`（`lib.rs:283-295`）。因此：
  - 小说写章/导入运行中，文笔库提取/复核/回填无法同时跑（反之亦然）。
  - `cancel_job` 取消当前活跃任务并 `novel::cancel_all()` 断开在飞模型连接。
  - 写前要求/写前问答/验收硬缺口只用 `PENDING` 等前端 `novel_job_answer`；界面靠全局 1s 轮询 `checkNovelJob` 弹框回话（离开页面/已有弹框占用会挂起整条任务并占住任务槽）。

## 2. 删章 / 修改 / 保存点的运行时依赖

- **只能删最新一章**：`novel_delete_chapter`（`n06.rs:1440`）校验目标章号 == 最大章号；中间章后面章节依赖它的记忆状态，不允许抽掉留编号空缺。删章先把正文挪 `回收站/`，再 `novel_rollback_chapter`（`n06.rs:1427`）：
  - 优先用 `.写前/第NNN章` 快照整张还原卡片/`novel.json`/`.记忆进度.json`/`_人物表.json`；
  - 没有快照时按章号从 大纲【已写章节】/故事线/前情摘要/伏笔清单 回退，并调 `cast::rollback_chapter`（`cast.rs:696`）按历史档 `chNNN` 回退人物表；分镜关联文件挪回收站。
- **改章/质检**：`revise_chapter` 完成后同样跑 `novel_cast_update` 回写人物表并处理分镜/记忆（`lib.rs:1965`）；改章会改变下一章读到的正文与卡片。
- **保存点**：`novel_snap_save`（`n18.rs:1732`）保存整套书目录状态；恢复时比保存点晚的章节挪 `回收站/回退剔除/`，下一章 `next_no` 与检索索引随之变化。

## 3. 小说工坊 ↔ 文笔库的运行时耦合

### 3.1 写章运行时（小说 → 读文笔库）

- 只在**取参考/查重**时读文笔库：`pick_for_chapter` 读 `index.json`、条目正文、按需 8089 编码；`style_overlap`（`n14.rs:1549/1599`）用文笔库/前文段落查重；**写章流程不会写文笔库条目**。
- 写章时如果 8089 没起：类目词走标签兜底、跨章检索 `.章节检索.json` 跳过（`n09.rs:327` 直接返回空），任务继续但参考/召回降级，报告需说明。
- 若作者/文笔库任务改了条目 `fit_state`（复核/回填）或删了条目，下一章 `pick_for_chapter` 的参考池立即变化；若改了条目 who/标签，按人物/标签搜索的结果变化。

### 3.2 人物表是两边共同写入口（双向强耦合）

```
小说工坊写操作                              文笔库/人物表页写操作
  novel_import ──cast_scan(genre)──┐          cast_save / cast_delete
  write/revise 完成 ─novel_cast_update┤        cast_snap restore/delete
  删章 ─rollback_chapter(chNNN)─────┼──▶  ~/文笔库/.人物/<hash>.json + 历史/
  删书 ─novel_cast_on_delete ───────┘        cast_scan / cast_merge / backfill_calls
        ▲                                            │
        └────── novel_cast_block / style scene_filter ┘
```

- **小说 → 人物表**：`novel_import` 调 `cast_scan` 建表；写章/改章完成调 `novel_cast_update`（`cast.rs:3365`）更新人/关系/并组/卡核对并写历史档；删章 `cast::rollback_chapter`；删书 `n01::novel_cast_on_delete`（`n01.rs:105`，导入书还原成导入前那张/可选同时删表）。
- **人物表 → 小说**：写章提示词通过 `novel_cast_block` 读关系表；`novel_cast_update` 读 `人物状态.md` 做 `card_sync`/`card_reconcile`（只读卡、写回表，不改人物状态卡）。
- **人物表 → 文笔库搜索/写作参考**：`style::search_filtered` 在勾选按在场人物/身份词/关系筛时调 `scene_filter`（`style.rs` 里 `crate::cast::load`/`cast::who`），读取 `.人物` 表判定每段在场人；`novel_retrieve_index`/`pick_for_chapter` 的 8089 不可用时也会降级但仍可运行。
- **取消/失败传播**：`novel_cast_update` 接收 `stop`（`cast.rs:3365-...`）并在子步骤间检查；取消时返回“已取消，人物表没更新”不落盘。文笔库 `style_job` 共用 `JOB_CANCEL`，所以文笔库提取/复核也会因同一任务槽被串行化。

### 3.3 运行时依赖风险清单（按当前实现）

1. **卡片更新失败但章节已保存**（`n14.rs:1810`）：下一章读旧卡，前后文状态可能分叉；补救靠日志/手动「只更新记忆」。
2. **人物表与卡片双写非事务**：写章后章节、卡片、人物表三步顺序执行；中途取消/失败停在某一步会留下“章节已写但表/卡未更新”的部分状态（可删章回退或重跑更新记忆）。
3. **全局任务槽串行**：写章中不能在文笔库提取；`ask_ui` 等界面回话时整槽被占，界面弹框被占/离开小说页会挂住任务。
4. **搜索/导出语义不同**：`style_search` 命中向量/模糊/人物筛；`style_st_export` 仍按标签字面包含；依赖人物表的搜索与导出结果可能不一致。
5. **删章回退依赖快照存在性**：有 `.写前/第NNN章` 走整张还原，没有则按章号文本回退；两种路径对人物状态卡/人物表恢复范围不同，代码地图与 UI 必须提示。
6. **跨章检索索引 `.章节检索.json` 依赖旧章 mtime/size**：改章后该章会重编，但删章/回滚后索引章节范围需重算（`novel_retrieve_index` 只按当前章节列表增量维护）。
