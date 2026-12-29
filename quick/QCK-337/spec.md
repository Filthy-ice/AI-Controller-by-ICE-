# QCK-337 · 装备注入按人块：写章/排计划提示词的人物装备派生视图

## 原始意图与来源
用户 2026-12-29 对话：QCK-336 修完槽位提取时序后，leader 查明排章节计划提示词（generate_plan_from_blueprint state_cards）不含装备/物品信息，只有写章注入平铺物品表＋槽位表。用户定注入格式原话：「以后有人物挂在物品的结构，那么就不用一次注入多个物品了，还乱，就用 张三：xxxxx其他信息／装备：／- 颈环：梅林的狗链／- 左手环：世界专注／- 内裤：炮姐唯一的束缚／- 鞋子：邪门的猫爪鞋……这种格式，分人和槽位」「每个人物有背包，里面用'、'罗列当前人物的其他拥有物品，势力也用这种格式罗列」；用户定未归属物品口径（追加定稿，取代此前"下一章内容命中才罗列"的讨论口径）：「如果是没有归属的物品，就用未归属物品罗列」。权威设计＝.qwen-progress/equip-block-inject.md。

## 目标与非目标
目标：
1. 新增派生视图（纯机械零模型）：从盘上人物表＋槽位表 occ＋物品表 owner 生成"按人装备块"（人物行摘要＋装备行＋背包"、"罗列）、"势力持有块"（owner.type=faction 按势力分组"、"罗列）与"未归属物品节"（owner=null"、"罗列）。
2. 写章注入替换：现有平铺物品表注入＋槽位表注入两段合并替换为装备块（含势力持有与未归属节）。
3. 排计划注入补缺：generate_plan_from_blueprint 的 state_cards 新增装备块（同一视图整块注入）。
4. 空表零影响：人物/势力/槽位/物品任一为空则相应小节跳过，全空整块空串、注入段整段跳过（老书无槽位文件不受影响）。

非目标：势力级槽位机制（镇宗之宝/护宗灵兽槽、occ who=faction）、非人角色入人物表与雌性/雄性性别口径、装备栏 UI 势力视图——全部归后续票；前端零改动；提取链/占用同步逻辑零改动（本票只读盘派生＋注入）；不做时间旅行状态重建（以盘上当前状态为准，除非 day/no 语义核查另有结论）。
仓库范围：controller（crates/saobing-core/src/cast/slots.rs、crates/saobing-core/src/cast/prompt_graph.rs、crates/saobing-core/src/novel/n06/novel_archive_path.rs；相关守卫/单测同仓）。行号为快照（HEAD=a760f90），落盘前现场 re-grep。

## 事实与假设
| 标签 | 结论 | 来源 / commit / 环境 / 时间 |
|---|---|---|
| FACT | 物品行 owner＝{type: person\|faction, name}，两型都过人物表/势力表 canon 校验（items.rs:402-418 item_owner_validate、:460 crosscheck）——势力归属有数据基础 | 现树代码 leader 核读 2026-12-29 |
| FACT | 槽位表 occ 行＝{who,slot,state,item,man?}，state∈occ/empty/unknown；slots_view_text（slots.rs:312）现有平铺视图给 cast_view 与注入共用 | 现树代码 |
| FACT | 写章注入点：prompt_graph.rs:1888 inject_items_context(&text, its, day, no)＋:1891-1894 槽位注入段（inject_slots_context :2149，QCK-334"结构化小数据不注设定长文"口径）；槽位表加载口径 :1801-1804 | 现树代码 grep |
| FACT | 排计划提示词 state_cards＝设定卡＋人物状态＋前情摘要＋故事线＋人物表关系表（novel_archive_path.rs:877-892），**不含**装备槽位与物品信息 | 现树代码 leader 核读 |
| FACT | QCK-336 新闸序下占用同步（slots_occ_sync）挂在 extract_items 收尾，排计划（▶4）时装备数据已在盘 | 提交 71aaa32 |
| ASSUMPTION | inject_items_context 的 day/no 参数语义待实施时核清：若承载按章时间线过滤（防剧透/状态回溯），装备块以盘上当前状态为准可能与之冲突——冲突解不开停下回报 | 待实施现场验证 |
| ASSUMPTION | 人物表行有可用作"身份一行摘要"的既有字段（身份/称呼类），具体字段名实施时现场定；无则该人物只写名字 | 待实施现场验证 |

## 行为与验收
### REQ-001: 按人装备块派生视图
新增纯机械派生函数（放 cast/slots.rs，贴 slots_view_text）：输入盘上人物表、槽位表、物品表，输出装备块文本。规则：人物顺序照人物表；装备行＝occ state=occ 的"- 槽位：物品名"（空/?不列，man 行天然生效）；背包＝owner.type=person 归该人且不在其 occ item 集合的物品名"、"分隔（无则省略背包行）；人物行＝"名字：身份摘要"（无摘要只写名字）；无装备且无背包的人物跳过；势力持有块＝owner.type=faction 按势力名分组"、"罗列，没货跳过，块头"【势力持有】"；未归属物品节＝owner=null 物品名"、"罗列，块头"【未归属物品】"，没有则整节省略；全空返回空串。验收：派生视图单测（装备/背包/势力/未归属/跳过/空表/man 行读盘生效）。
### REQ-002: 写章注入替换
写章提示词的物品表＋槽位表两段注入 SHALL 合并替换为装备块单段（视图含势力持有与未归属节，无需按章匹配）。inject_items_context/inject_slots_context 若无其余调用点则连同专属测试删除（不留兼容壳）；相关守卫测试随迁不留死守卫。day/no 时间线语义若与盘上当前状态口径冲突且解不开 SHALL 停下回报。验收：写章注入单测（装备块进提示词、空表整段跳过）＋既有注入守卫改造全绿。
### REQ-003: 排计划注入补缺
generate_plan_from_blueprint 的 state_cards SHALL 新增装备块（同一视图整块，含势力持有与未归属节）；表空整段跳过。验收：排计划提示词含装备块的单测＋空表单测（老书零影响）。
### REQ-004: 回归与装载
cargo test --workspace --offline 703/0/1 持平只增；node --test 286 持平（前端零改动）；cargo fmt --check 零；cargo build --offline exit0；日志 /tmp/qck337-{cargo,node,fmt,build}.log。装载＝后端票口径：不 clean、裸 grep debug 二进制验证新串（"【人物装备】"在）、空闲门双槽 busy:false、controller restart＋__ping__=pong、GUI 不换代、panic=0、8083/8089 不碰。

## 未决问题
无。day/no 语义与身份摘要字段名以实施现场为准，前者冲突即停回报。

## 允许动作与停止条件
批准允许本地实现、验证与收口装载（用户 2026-12-29 对话授权在案）。停止条件：inject_items_context day/no 时间线语义与当前状态口径冲突解不开；人物表无可用摘要字段且影响格式（降级只写名字即可，不算停止）；基线回归。事实推翻前提记 SPEC_DEVIATION 退回评审。实机写章/排计划效果验证留用户下一本书。

## 时间估算
派生视图＋单测约 50 分钟；写章注入替换＋守卫约 40 分钟；排计划注入约 20 分钟；回归与票面收口约 25 分钟。

## 验收
V-001 派生视图/写章注入/排计划注入单测全绿＋cargo 全量（日志 /tmp/qck337-cargo.log）。
V-002 cargo fmt --check 零＋node 286 持平（日志合并 /tmp/qck337-v002.log）。
V-003 cargo build --offline exit0（日志 /tmp/qck337-build.log）。
V-004 真机装载核验（后端票口径）——required:true。
