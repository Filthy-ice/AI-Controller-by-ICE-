Change: QCK-334
Version: v0.1
Spec-Hash: dcf9fc7bb4d7148726e52a56aa33251483c0aa7c202d8f51f324a0aa02b6cc62

# QCK-334 · Design

## 实现方案
装备槽位数据链（B），照 slot-bc-lead.md 成稿分六块。①数据层（新文件 crates/saobing-core/src/cast/slots.rs，cast.rs 挂 mod＋re-export）：slots_file 照 faction.rs:11 机械推导（人物表同级 槽位/ 子目录同名文件）；slots_empty 骨架 `{kind:"slots",book,key,title,ts,schema:1,slots:[],exc:[],occ:[],note}`；slots_load kind!="slots" 拒读回空表＋警告（照 faction.rs:35）；slots_save 刷 book/key/title＋ts＋pretty_write（照 faction.rs:52）；slots_validate 机械校验（name 非空不重、cap 整数≥0、exc/occ 字段非空字符串，不做外键硬校验）；slots_view_block 视图文本（槽位小表＋例外行＋占用清单，state 渲染 occ→占用(物品名)/empty→空/unknown→？）；cast_save_slot_payload 照 cast_save_faction_payload（faction.rs:1099）改前双 snap_save＋validate；slots_occ_sync(cast_fn) 纯机械重算——对每 slot×who（who∈slot.who 或有 exc 行）：物品行 slot==槽位名且 holders/owner 含 who→state="occ"+item；否则保留现有 empty/unknown；man:true 行一律不动；无现有行填 unknown；零模型调用。②物品行 slot 注记（items.rs）：行构造（:621-650）补 slot 默认空串、item_validate（:957-1024）接受 slot 仅字符串类型校验、词表约束在提示词与 UI 不在数据层。③提取链：新函数 novel_cast_extract_slots 放 slots.rs（SLOTS_EXTRACT_Q 常量＋parse_slot_rows＋apply_slot_rows 三件套照 refine.rs 惯例，man 行不覆盖铁律；输入＝设定文本（设定卡.md，沿用现有记忆卡读取惯例，超长截头部断并在说明记录）＋人物表摘要（性别/身份/种族事实）；输出中文键 槽位名/容量/设定出处/备注/适用人物/例外；cap 语义 0＝不限）；挂点＝pre_gate_cast_repair 末尾第七步（第六步 QCK-333 Roles 轮后、notes.join 前）：progress("槽位表：正在从设定提取装备槽位…",0.64)、内层 0.64+0.06×pc、guarded_cast_step("提取装备槽位",…)、说明进 notes、port=0 照尝试、1 定义＋4 调用守卫与 QCK-333 mode 字面量守卫全不破；④搭便车：item_scan_prompt（with_cast_in_import.rs:620-649）注入槽位词表＋要求输出「槽位」键（照抄词表或留空），解析映射「槽位」→slot，extract_items 收尾 items_save（:788/:805/:819 主路）后调 slots_occ_sync；写后维护＝items_guard.rs:274/:339 与 reconcile.rs:444 的 items_save 成功后跟调 slots_occ_sync。④注入（prompt_graph.rs）：novel_cast_block（:1769）内 items_load（:1797）后加 slots_load，新增 inject_slots_context 照 inject_items_context（:2057）样板注入槽位小表（槽位名｜容量｜适用｜例外）＋占用清单（人物：槽位→物品/空/？），空表跳过，结构化小数据不注入设定长文；PLAN_STATE_COMPAT_RULE（plan_audit.rs:107）零改动。⑤RPC：cast_view（cast_ui.rs:38-76，:52/:54 旁）加 slots_view_block；cast_save（lib.rs:1661，:1701/:1721 旁）加 slots 载荷分支（键缺省跳过＝旧前端向后兼容）；novel_ui.rs 新增 cast_slots_reextract 照 cast_reextract（:1080）样板：snap_save 备份→重提→与现有表 diff（man 行不动）→返回差异清单不自动合并；lib.rs:141-166 路由补一行。前端 app.js/index.html/style.css 零改动。测试：⑥单测七组（load 拒读/save 元数据/validate 非法态/occ_sync 三态＋man 保护＋empty 保留/parse_slot_rows 中文键/item_scan_prompt 含词表与「槽位」键/inject_slots_context 格式）＋源码守卫（「提取装备槽位」恰 1、三处写后跟调、extract_items 含 occ_sync、既有守卫不破）。装载：纯后端不 clean，裸 grep「提取装备槽位」「槽位表：正在从设定提取装备槽位」各 ≥1，空闲门，controller restart，GUI unit saobing-gui-qck333 不换代。权威设计＝.qwen-progress/slot-bc-lead.md。行号为快照（HEAD=c7f5c14），落盘前现场 re-grep。文笔库表零改动。

## REQ-001 实现与验证
slots.rs 全套（file/empty/load/save/validate/view_block/cast_save_slot_payload/occ_sync）＋cast.rs mod 挂载。验证：单测（拒读异 kind、save 刷元数据、validate 各非法态、occ_sync 三态推导＋man 保护＋empty 保留）＋cargo 全绿。

## REQ-002 实现与验证
items.rs：行构造补 slot 默认空、item_validate 接受 slot（字符串类型校验，无外键硬校验）、既有物品测试不回归。验证：cargo 全绿＋既有物品单测计数不减。

## REQ-003 实现与验证
novel_cast_extract_slots 三件套＋pre_gate_cast_repair 第七步挂点＋item_scan_prompt 词表与「槽位」键＋解析映射＋extract_items 收尾 occ_sync＋items_guard/reconcile 三处写后跟调。验证：单测（parse_slot_rows、item_scan_prompt 断言）＋源码守卫（第七步字面量恰 1、三处跟调、既有守卫不破）＋cargo 全绿。

## REQ-004 实现与验证
prompt_graph.rs：novel_cast_block 集成 slots_load＋inject_slots_context 新函数（小表＋占用清单，空表跳过）。验证：单测格式断言＋cargo 全绿；PLAN_STATE_COMPAT_RULE 文本零改动（守卫在案）。

## REQ-005 实现与验证
cast_view 加槽位段、cast_save 加 slots 载荷分支（键缺省跳过向后兼容）、cast_slots_reextract 手动重提（备份＋diff 返回不自动合并、man 行不动）、路由注册。验证：cargo 全绿＋旧载荷兼容单测。

## REQ-006 实现与验证
单测七组＋源码守卫四条；回归四件套 cargo 687/0/1 只增不减、node 276 持平、fmt 零、build exit0，日志 /tmp/qck334-{cargo,fmt,node,build}.log。

## REQ-007 实现与验证
装载 V-004：不 clean 普通 build→裸 grep 两串各 ≥1→空闲门双槽 busy:false（60s×15）→controller restart（GUI 不换代）→ping/pong→双槽复查→journal panic=0；8083/8089 不碰；存盘确认闸豁免（用户睡前指令已确认无手改）。

## 影响与回滚
用户可感变化：导入链在人物闸前多一步槽位提取（新模型调用一轮）；写章提示词多槽位小表段（空表书零变化）；物品行多 slot 字段（旧数据缺字段读为空串兼容）。老书零迁移：无槽位文件→空骨架→注入跳过。model 调用次数：导入＋1 轮（槽位提取），写章 0（注入是本地组装）。回滚：revert 本票提交即恢复 QCK-333 现状；物品行 slot 字段残留无害（读端容忍）。

## 验证层次
本地：V-001 cargo、V-002 fmt＋node、V-003 build。装载核验 V-004（纯后端口径）——required，装载收口另起单。无沙箱/生产/跨仓契约，environment local。ACCEPTED 留用户早晨真机业务验收（下一本导入看槽位表产出与注记对齐；C 票 UI 落地后一并目视）。
