Change: QCK-337
Version: v0.2
Spec-Hash: 3e8bd68ad552eccc42d315eefa7e11ece49f7344b1530072e287f2a9331bf341

# QCK-337 · Design

## 实现方案
纯后端三文件：cast/slots.rs（派生视图）、cast/prompt_graph.rs（写章注入替换）、novel/n06/novel_archive_path.rs（排计划注入）。行号快照 HEAD=a760f90，落刀前现场 re-grep。

①派生视图（REQ-001，先做）：cast/slots.rs 新增 `pub fn equipment_block_text(cast: &Value, slots: &Value, items: &Value) -> String`（贴 slots_view_text :312 放；输入三张已加载的表，不自己读盘——读盘归调用方，与 slots_view_text 同款口径）。构建：
- 人物块：遍历人物表 people 行序；每人取 occ 行（who=人名 canon 归一后比对，state=occ）拼"- 槽位：物品"；背包＝物品表 owner={type:person,name=该人} 且物品名不在其 occ item 集合，"、"join；人物行头＝"名字：摘要"（摘要取人物表行既有身份/称呼类字段，现场看字段名，空则只写名字）；装备与背包都空→跳过该人。
- 势力块：物品表 owner.type=faction 按 name 分组，"势力名：物品A、物品B"；没货跳过；块头"【势力持有】"。
- 未归属节：物品表 owner=null 的行，物品名"、"join，节头"【未归属物品】"；没有则整节省略（用户定稿：无归属物品直接罗列，不按章匹配）。
- 全空→返回空串。
单测：装备行/背包/势力分组/未归属节/跳过/空表/man 行（occ 读盘即 man 生效，无需特判）。

②写章注入替换（REQ-002）：prompt_graph.rs:1888-1894 现有两段（inject_items_context＋槽位注入段）替换为：调用方加载人物表/槽位表/物品表（槽位加载口径 :1801-1804 已在）→ equipment_block_text 非空则整块注入（视图自带势力持有与未归属节）。inject_items_context(:2070)/inject_slots_context(:2149) 若替换后全仓无调用点（grep 确认，测试调用一并算）→ 连同专属测试删除；有其余调用点→保留函数只改本注入点。相关守卫测试（QCK-334 槽位注入守卫等）随迁改造。**day/no 核查**：读 inject_items_context 函数体确认 day/no 用途；若它做按章时间线状态重建（非纯展示过滤），停下回报现场证据。
③排计划注入（REQ-003）：novel_archive_path.rs:857 generate_plan_from_blueprint 内、state_cards（:877-892）拼装处：加载三表（函数内已有 _novel_dir/name，加载口径照 prompt_graph :1801 同款：警告进日志不炸）→ equipment_block_text 非空则以"【人物装备（姓名/槽位/随身物权威；计划中人物穿戴与持有必须与之一致或安排合理变更）】\n{块}"追加进 state_cards（同一视图整块，含势力持有与未归属节）。表空整段跳过。
④测试与回归（REQ-004）：新增单测全绿；cargo 703/0/1 只增、node 286 持平、fmt 零、build exit0；日志 /tmp/qck337-*.log；diff 落 /tmp/qck337-impl.diff。

## REQ-001 实现与验证
实现＝①。验证：equipment_block_text 单测组（含空表、跳过、势力分组、背包去重已穿戴）。
## REQ-002 实现与验证
实现＝②。验证：写章注入单测（块进提示词、空表跳过）＋守卫改造＋无调用点函数删除后全仓编译过。
## REQ-003 实现与验证
实现＝③。验证：排计划提示词含块单测＋空表零影响单测。
## REQ-004 实现与验证
cargo/node/fmt/build 四件套日志；装载后端票口径（裸 grep "【人物装备】"、空闲门、restart＋__ping__、GUI 不换代、panic=0）。

## 影响与回滚
用户可感变化：写章与排计划模型看到按人分组的装备块（含背包、势力持有与未归属物品），排计划开始感知谁穿着什么；写章提示词里平铺物品表消失、换成按人块。回滚：revert 本票提交。

## 验证层次
本地：V-001 单测＋cargo、V-002 fmt＋node、V-003 build。装载 V-004（后端票口径）required。实机写章/排计划效果＝用户下一本书自验（ACCEPTED 留用户）。
