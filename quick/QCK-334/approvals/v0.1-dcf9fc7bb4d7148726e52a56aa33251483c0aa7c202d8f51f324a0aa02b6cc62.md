# QCK-334 · 人物装备槽位数据链（槽位表三层数据＋提取链＋物品注记＋注入＋占用维护）

## 原始意图与来源
用户 2026-12-28 逐条确认装备槽位口径基线（.qwen-progress/slot-rule.md:55-64），QCK-328/329 只落了规则文本层，数据链（B）与 UI（C）明确另立票。2026-12-29 用户睡前指令：「你做完B，就做C。我去睡觉了，你做完后执行一次性关机。……我想看到完整的实现。」＝B/C 全链授权（开票→批准→实施→回归→审diff→装载→VERIFIED→提交推送）。权威设计＝.qwen-progress/slot-bc-lead.md（B 设计成稿逐字为准）。本票＝B（数据链），C（装备栏 UI）另票 QCK-335 串行在后。

## 目标与非目标
目标：①新书级配对表「槽位表」三层数据（槽位定义行＋人物例外行＋占用快照行）照势力表样板落 `.人物/槽位/<ckpt_key>.json`；②物品行加 slot 注记字段（受控词表＝槽位名照抄，数据层不做外键硬校验）；③导入提取链按基线顺位：pre_gate_cast_repair 第七步单次模型调用同时产槽位定义＋每人物适用子集（只认设定文本），extract_items 搭便车对齐物品注记并生成初始占用；④写后物品更新链三点跟调占用机械同步（零新流程零模型调用）；⑤写章注入槽位小表＋例外行＋占用清单（结构化小数据，不注入设定长文）；⑥RPC 三件：cast_view 加槽位段、cast_save 加槽位载荷、新增 cast_slots_reextract 手动重提（备份＋差异返回、不自动合并、man 行不覆盖）；⑦守卫测试与回归基线只增不减。
非目标：前端 UI 零改动（装备栏页面＝QCK-335）；老书迁移（无槽位文件→空骨架→注入跳过→界面全？，零迁移代码）；PLAN_STATE_COMPAT_RULE/n15 第九条规则文本零改动；九词 nrole 语义、QCK-331/332/333 全部行为零改动；互斥开关字段（容量派生：cap==1 即互斥，不设独立布尔）；性别槽位枚举模板（适用子集由模型按人物事实＋设定判定）；文笔库表零触碰。
仓库范围：controller（crates/saobing-core：cast/slots.rs（新）、cast.rs（mod/re-export）、cast/items.rs、cast/items_guard.rs、cast/reconcile.rs、cast/prompt_graph.rs、novel/n08/with_cast_in_import.rs；crates/saobing-app：src/cast_ui.rs、src/lib.rs、src/novel_ui.rs）。行号为快照（HEAD=c7f5c14），落盘前现场 re-grep。

## 事实与假设
| 标签 | 结论 | 来源 / commit / 环境 / 时间 |
|---|---|---|
| FACT | 势力表＝书级配对表全套样板：faction.rs:11 file（人物表同级子目录机械推导）、:19 empty（kind/book/key/title/ts/schema 头）、:35 load（kind 不符拒读）、:52 save（刷元数据＋pretty_write）、:868 view_block、:888 validate、:1099 cast_save_faction_payload（改前双 snap_save） | 源码审读 2026-12-29 |
| FACT | 物品表：items.rs:94 file、:116 load、:132 save；行字段 name/cat/grade/qty0/state0/where0/holders[]/owner/desc/pos/rank/note/events[]（词表常量 :12-18）；行构造 :621-650、item_validate :957-1024、cast_save_item_payload :1169 | 源码审读 |
| FACT | extract_items＝with_cast_in_import.rs:585-616（幂等 items_built 即跳）、item_scan_prompt :620-649（函数产提示词，输出 JSON 中文键）、item_scan_run :653、items_save 落点 :788/:805/:819；resume gate_faction 分支 :2043 跑 extract_items → :2082 pause gate_items | 侦察单 a005173f 实测 |
| FACT | pre_gate_cast_repair 现有 6 步（末步 QCK-333 Roles 轮 0.58+0.06×pc），1 定义＋4 调用守卫＋QCK-333 mode 字面量守卫在案 | QCK-333 diff 审阅 |
| FACT | 写后物品更新点（items_save 成功处）：items_guard.rs:274、:339；reconcile.rs:444。faction_dedup.rs:824 为去重合并点不挂 | grep items_save 全仓 |
| FACT | 注入链：prompt_graph.rs:1769 novel_cast_block（:1792 faction_load、:1797 items_load）、inject_faction_context :1929、inject_items_context :2057 为样板 | 源码审读 |
| FACT | RPC：路由 lib.rs:141-166、cast_save lib.rs:1661（:1701 faction 载荷、:1721 items 载荷）、cast_view cast_ui.rs:38-76（:52/:54 两 view_block）、novel_ui.rs cast_reextract :1080 为手动重提样板 | 源码审读 |
| FACT | 回归基线：cargo 687/0/1、node 276、fmt 零、build exit0（QCK-333 收口实测） | /tmp/qck333-*.log |
| ASSUMPTION | 设定文本源＝书目录 设定卡.md（沿用现有记忆卡读取惯例，超长截头部断并在返回说明记录）；实施时 re-grep 现有设定卡读取入口照用 | 基线「只认设定文本」 |
| ASSUMPTION | 前端 app.js 对 cast_view 新增段与 cast_save 新载荷键向后兼容（多回一段被忽略、不传 slots 键后端跳过）——B 阶段前端零改动可用 | cast_view/cast_save 载荷结构审读 |

## 行为与验收
### REQ-001: 槽位表数据层（cast/slots.rs 新文件）
`slots_file(cast_fn)`＝人物表同级 `槽位/` 子目录同名文件（照 faction_file 机械推导）；`slots_empty()`＝`{kind:"slots",book:"",key:"",title:"",ts:0,schema:1,slots:[],exc:[],occ:[],note:""}`；`slots_load` kind!="slots" 拒读回空表＋警告；`slots_save` 刷 book/key/title＋ts＋pretty_write。行结构：slots 行 `{name,cap,src,note,who:[],man?}`（name 唯一；cap 整数 **0＝不限**、1＝互斥派生；src 设定出处；note 备注自由文本＝特殊互斥语义所在；who 适用人物名数组；man 手改标记）；exc 行 `{who,slot,cap,man?}`；occ 行 `{who,slot,state,item,man?}`（state ∈ "occ"/"empty"/"unknown"，视图渲染 占用(物品名)/空/？）。`slots_validate` 机械校验（name 非空不重、cap 整数≥0、exc/occ 字段非空字符串——不做外键硬校验）；`slots_view_block` 视图文本（槽位小表＋例外行＋占用清单）；`cast_save_slot_payload` 照 cast_save_faction_payload 样板（改前双 snap_save＋validate）。`slots_occ_sync(cast_fn)`：从物品表机械重算——slot×who 存在物品行 slot==槽位名且 holders/owner 含 who → occ；否则保留现有 empty/unknown；man:true 行一律不动；无现有行填 unknown；纯机械零模型。cast.rs 挂 mod＋re-export。

### REQ-002: 物品行 slot 注记（items.rs）
物品行新增字段 `slot`（字符串，受控词表＝槽位名照抄；空串＝非槽位物品）：行构造补默认空、item_validate 接受 slot（仅字符串类型校验）、cast_save_item_payload 链路不回归。词表约束在提取提示词与 UI（C 票），数据层不做外键硬校验。

### REQ-003: 提取链三顺位（with_cast_in_import.rs / slots.rs / items_guard.rs / reconcile.rs）
②＋③一步：pre_gate_cast_repair 末尾（第六步 Roles 轮后、notes.join 前）加第七步——`progress("槽位表：正在从设定提取装备槽位…", 0.64)`、内层 `0.64+0.06×pc`、`guarded_cast_step("提取装备槽位", || novel_cast_extract_slots(...))`；单次模型调用产槽位定义＋适用人物子集（输入＝设定文本＋人物表摘要，只认设定文本不扫全书）；新函数三件套照 refine.rs 惯例（SLOTS_EXTRACT_Q 常量＋parse_slot_rows＋apply_slot_rows，man 行不覆盖铁律）；输出中文键（槽位名/容量/设定出处/备注/适用人物/例外）；slots_save 落盘；说明非空进 notes；port=0 照尝试；1 定义＋4 调用守卫与 QCK-333 mode 守卫全不破。④搭便车：item_scan_prompt 注入槽位词表＋要求输出「槽位」键（照抄词表或留空）、解析映射「槽位」→slot、extract_items 收尾 items_save 后调 slots_occ_sync（导入只产 occ 与 unknown）。写后维护：items_guard.rs:274/:339 与 reconcile.rs:444 的 items_save 成功后跟调 slots_occ_sync。

### REQ-004: 写章注入（prompt_graph.rs）
novel_cast_block 内 items_load 后加 slots_load；新增 `inject_slots_context`（照 inject_items_context 样板）注入槽位小表（槽位名｜容量｜适用｜例外）＋占用清单（人物：槽位→物品/空/？）；结构化小数据不注入设定长文；空表跳过不注入；判定顺序照 PLAN_STATE_COMPAT_RULE ④既有文本（该文本零改动）。

### REQ-005: RPC 三件（cast_ui.rs / lib.rs / novel_ui.rs）
cast_view 加 slots_view_block 段；cast_save 加 slots 载荷分支→cast_save_slot_payload（不传该键时跳过＝向后兼容）；novel_ui.rs 新增 `cast_slots_reextract`（照 cast_reextract :1080 样板）：snap_save 备份→novel_cast_extract_slots→与现有表 diff（man 行不动）→**返回差异清单不自动合并**（合并由前端过目后走 cast_save）；lib.rs:141-166 路由注册补一行。

### REQ-006: 测试与回归
Rust 单测：slots_load 拒读异 kind／slots_save 刷元数据／slots_validate 各非法态／slots_occ_sync 三态推导＋man 保护＋empty 保留／parse_slot_rows 中文键解析／item_scan_prompt 含槽位词表与「槽位」键／inject_slots_context 小表格式。源码守卫：第七步字面量「提取装备槽位」恰 1、三处写后跟调、extract_items 含 occ_sync、既有守卫（pre_gate_cast_repair 计数、QCK-333 mode）全不破。回归四件套：cargo 687/0/1 只增不减、node 276 持平（前端零改动）、fmt 零、build exit0；日志 /tmp/qck334-{cargo,fmt,node,build}.log。

### REQ-007: 装载
纯后端＋RPC（前端零改动）：不 cargo clean，普通 cargo build --offline；裸 grep debug 二进制「提取装备槽位」「槽位表：正在从设定提取装备槽位」各 ≥1（后端串明文）；空闲门双槽 busy:false（60s×15）→ controller restart（GUI unit saobing-gui-qck333 不换代不重启——无前端改动）→ ping/pong → 双槽复查 → journal panic=0；8083/8089 不碰。用户已确认 GUI 无未存盘手改（2026-12-29 睡前指令），存盘确认闸豁免记录在案。

## 未决问题
无阻塞。设定卡超长截断口径由实施时按现有材料加载惯例对齐（假设表在案）。

## 允许动作与停止条件
批准允许本地实现、验证与收口装载（用户睡前全链授权原话在案）。停止条件：与 slot-rule.md:55-64 基线语义冲突、pre_gate_cast_repair/QCK-333 既有守卫被迫变更、占用同步破坏 man 行保护、cargo/node 基线回归、cast_save 向后兼容破裂（旧前端载荷报错）→ 停下回报。事实推翻前提记 SPEC_DEVIATION 退回评审。

## 时间估算
slots.rs 数据层约 50 分钟；物品 slot 字段＋提取链挂点约 50 分钟；注入＋RPC 约 40 分钟；测试与回归约 50 分钟；票面收口约 15 分钟。

## 验收
V-001 cargo test --workspace --offline 全绿（基线 687/0/1 只增不减），日志 /tmp/qck334-cargo.log。
V-002 cargo fmt --check 零＋node --test tests/*.test.mjs 基线 276 持平，日志 /tmp/qck334-fmt.log、/tmp/qck334-node.log。
V-003 cargo build --offline exit0，日志 /tmp/qck334-build.log。
V-004 真机装载核验（纯后端口径：裸 grep 两串各 ≥1、空闲门、controller restart、GUI 不换代）——required:true，装载收口另起单。
