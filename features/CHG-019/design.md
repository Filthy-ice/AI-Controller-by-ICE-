Change: CHG-019
Version: v0.1
Spec-Hash: 39ac32094aa84c9ba87e204c08f64866bb3f58a1681607ac43d742db96083156

# CHG-019 设计

按主会话实施单 .qwen-progress/chg019-foreshadow-single-source.md 设计成稿 A-G 落地；行号以现树 grep 为准；提示词替换文字逐字照实施单，不自行发挥措辞、不加个例子。基线 main HEAD=4639bb5。

## 口径收紧与回收放开（A1/A2/A3/A4）
- A1 novel_extract_prompt.rs（:36-37）：伏笔行两行替换为「只记本章刻意埋下、后文有明确兑现或揭晓安排的未决悬念（没揭开的谜、说好以后要做的事、关键信物、身份秘密等），前面写「埋=」；一笔带过没有后续安排的、情绪宣泄或条件式狠话（条件后文没触发也没兑现安排）、普通事件场景都不算。」＋收=行不动；保持 Rust 字面量续行风格。
- A2 novel_ledger_cards.rs（:15 与 :16-17）：已回收判定放开——写了「收=」照标；没写但后文明确揭晓/兑现/解决的也标[已回收]并写明收章；拿不准保持[未回收]。线索定义改统一口径（删「仇恨」、加排除句）；:13-14 未回收写法两句不动。
- A3 n09.rs（:1026-1028）：新埋判词两行改口径版（删「威胁」），其后证据/去重句与 JSON 形状不动；回收判词与回收复核判词不动。
- A4 n09.rs（:1208-1210）：新埋复核判词三行改口径版（删「威胁」；「不是」分支加排除句）。

## 拆第二本账（B1-B8）
- B1 n01.rs NOVEL_PLOT_FMT：四小标题改三小标题；删「在跑的线索」两行格式说明；其余三节不动。
- B2 n18/memory_ckpt.rs：③注释改「故事线：「已发生」照大纲重建，接点/物品/时间线按内容合并；伏笔只认伏笔清单」；prompt3「只输出下面五节」改「只输出下面四节」并删整段在跑的线索说明；「其他」节说明删「约定、」；apply_plot 解构改三元组 (built, other_built, src)；删 rev_txt 块与 count 行；日志改「故事线：主线/已发生/接点/物品/时间线已更新{src_txt}」；:523 摘要要求改口径（见 C2）。
- B3 n18/plot_fact_merge.rs plot_build：返回类型 (String, String, String)；删线索合并整块（_old_lead_txt…_tagged/leads_merge/正文核对问答/untagged 问答）；删 leads_txt；other_body 去掉「在跑的线索：\n{}\n」节（其余字面与实参照现树保留，接点空值兜底不动）；:386 注释改「故事线只留主线和已发生；接点/杂项放「其他.md」，伏笔只认伏笔清单」；返回改 (body, other_built, src)。主线/接点兜底/已发生/misc/items/timeline 逻辑不动；drop_plot_section/plot_no_leads/plot_no_hook/plot_no_other 保留。
- B4 n06/novel_create.rs：【其他】提示词改「只写下一章接点一节」＋接点行＋「设定卡里的三条主线伏笔留在设定卡；打算在前 10 章埋的钩子写进章节计划对应章的「钩子」栏，不要单列线索。」；规范化块改无条件（删 _leads/leads_show，_hook 从 _other 取，新书 故事线＝主线+已发生、其他＝接点+其他，绝不含线索节）；借用冲突做最小机械调整语义不变。
- B5 n06/plan_state.rs：故事线指令改「故事线：更新主线进度/已发生/下一章接点」；前情摘要指令见 C3。
- B6 n07.rs：删章回退注释改「2) 故事线：「已发生」按行删。」；删 re_lead；preds 改 [("已发生", &re_hap)]（数组长度注解同步）；:309 残留扫描列表保留；伏笔清单回退段不动。
- B7 n16/novel_revise_problems.rs：card_section_labels 故事线改 ["主线","已发生","下一章接点"]、其他改 ["下一章接点","物品与资源","时间线","其他"]；other_protected_lines 删两个「在跑的线索」头；压缩硬规则改三节版（「接点/时间线/物品都不能压掉。」）。
- B8 n16/novel_req_hard.rs：三处小标题保留清单删去「在跑的线索：」，删后语句通顺（字面量续行）。

## 前情摘要三处（C1-C3）
- C1 novel_memory_prompt.rs：「保留所有没揭晓的伏笔、约定、悬念和人物动机」改「保留关键既定事实和人物动机」。
- C2 memory_ckpt.rs（:523）：「保留所有还没揭晓的伏笔、约定、悬念和人物动机」改「保留关键既定事实和人物动机」。
- C3 plan_state.rs（:149）：「保留关键既定事实、未解决线索和人物变化」改「保留关键既定事实和人物变化」。
- 存量前情摘要.md 不机械改写。

## 死代码清理（D）
- 先全仓 grep（含 tests）零残留引用：n18/lead_items.rs 删 leads_merge/_lead_items/_lead_key（plot_section 保留；_style_norm 在 rt.rs 且 n09 等共用，保留）；n18.rs 删 NOVEL_LEAD_MAX_CLOSE 与 lead_tag_re/lead_tag/lead_tag_sub/lead_tag_remove。保留被动兼容：n15.rs NOVEL_CARD_KEYS「在跑的线索」、plot_refresh_happened.rs 正则、plot_fact_merge.rs STOPS、n07.rs 扫描列表、各处 plot_no_leads 调用。有残留引用则停下回报。

## 存量迁移与挂钩（E）
- n09.rs 在 novel_foreshadow_backfill 附近新增 pub fn novel_foreshadow_single_source(name) -> String：meta.get("foreshadow_single_source")==1 直接返回空；对 其他.md/故事线.md：plot_section 取「在跑的线索」非空才写 .bak 原文备份＋plot_no_leads 删节写回；置 flag 存 meta；仅有变动才 act_log。幂等（第二次零文件写）。用现树 helper：novel_meta/_novel_save_meta/_novel_dir/_read/_write/act_log，plot_section/plot_no_leads 经 n18 现树可达。
- novel_ui.rs novel_detail 在 novel_outline_read(name) 之后加一行调用（本票 novel_ui.rs 唯一改动），re-export 照 novel_foreshadow_backfill 既有暴露。

## 守卫与行为测试（F）
- F1 chg019_src_guard_口径：n09.rs 含「条件式狠话」≥2 且不含「、威胁、」「；威胁；」；novel_extract_prompt.rs 含「条件式狠话」；novel_ledger_cards.rs 含「拿不准的保持[未回收]」且不含旧「只有素材里真写了…」字面。字面量 split 拼接防自计数。
- F2 chg019_src_guard_单一来源：memory_ckpt.rs 含「只输出下面四节」不含「一章最多标 2 条」；plot_fact_merge.rs 不含「leads_merge(」与「在跑的线索：\n{}」；n01.rs 含「三个小标题」不含「回收了的也要留着标清楚」；novel_create.rs 含「不要单列线索」；plan_state.rs 不含「保留未回收线索」。
- F3 chg019_src_guard_摘要不罗列伏笔：novel_memory_prompt.rs 不含「保留所有没揭晓的伏笔」；memory_ckpt.rs 不含「保留所有还没揭晓的伏笔」；plan_state.rs 不含「未解决线索」。
- F4 chg019_src_guard_清单只增改不删：n09.rs 从 pub fn novel_foreshadow_update 到下一个 pub fn 区域含 starts_with("[未回收]") 与 lines.push(，不含 lines.retain/remove/drain/truncate。
- F5 chg019_迁移备份删节幂等：tempdir 夹具书（测试书甲），其他.md 含线索节+四节、故事线.md 含旧线索节+主线/已发生 → 迁移后线索节消失、其余节原样、.bak 等于原文、flag=1；再调一次不变且返回空；无线节书无 .bak、flag 照置。
- F6 全仓 grep 既有测试对线索机制/旧摘要要求的断言做最小同步，偏差回报。
