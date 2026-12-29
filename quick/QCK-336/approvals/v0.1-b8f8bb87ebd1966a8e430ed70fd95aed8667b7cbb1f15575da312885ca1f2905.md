# QCK-336 · 导入闸序重排：记忆段前移＋槽位提取挂点修复

## 原始意图与来源
用户 2026-12-29 真实导入实测：走到势力闸时装备栏全空。leader 查明根因＝双重时序错位：①槽位定义提取只认书目录 设定卡.md（slots.rs:812，无卡即跳过"这本书没有设定卡内容，装备槽位提取跳过"），而设定卡是记忆段四卡之一，现行顺序记忆段排在物品闸后——段1 第七步提取时设定卡必然不存在，新导入永远空跑；②连带段3 物品提取注入的槽位词表为空，物品行不带槽位注记。用户同日对话确认闸序重排方向（蓝图提前到第 2 停、排计划放最后）并原话授权：「我当前那本书已经全部删了，你现在先改bug，然后再说这个流程的问题，最后再说优化可视化」；内聚原则用户点题：「注意高内聚。你在人物表前面把这个定义给弄好干嘛？」——每层贴着自己的数据源站。权威设计＝.qwen-progress/import-reorder.md。

## 目标与非目标
目标（新五段顺序，▶ 次数不变仍 4 次，闸名文案不变）：
1. 段1：切章→文笔/素材→人物扫建＋修补链（六步，**槽位提取第七步删除**）→ 停 gate_cast。
2. ▶1（resume gate_cast，memory 路）：现行"gate_items if memory"分支整块**原样前移**——扫表补建（段1 没服务时）→ 记忆段前半（reread 走 novel_model_reread / 否则 _novel_import_memory，四卡含设定卡＋蓝图/计划草稿）→ 逐章摘要 → **槽位定义提取新挂点**（设定卡已落盘，guarded_cast_step("提取装备槽位") 容错，说明进消息）→ 停 gate_memory。
3. ▶2（resume gate_memory，mem_phase="cards"）：novel_memory_plan_tail 拆出的**前半＝蓝图确认**（audit_blueprint_against_plan→audit_blueprint_characters→blueprint_after_confirm 弹层）→ extract_factions（幂等）→ 停 gate_faction。
4. ▶3（resume gate_faction）：CHG-033 去重提案未决拒续跑照旧→主要势力推理照旧→extract_items（槽位词表此时非空，注记＋收尾 slots_occ_sync 生效）→ 停 gate_items。
5. ▶4（resume gate_items）：tail 拆出的**后半＝排章节计划**→ finish_segmented_import 收口。
6. 无记忆路（memory=false）保持现行序：gate_cast→extract_factions→gate_faction→extract_items→gate_items→收口。
7. 老断点兼容：stage=gate_cast（新/旧版）、gate_items（旧断点，含 memory 字段与否两支）、gate_memory（cards 与旧版无 mem_phase 两支）、gate_relations 按新序续跑不炸不重扫，幂等跳过已完成段。
8. pause_at_gate 进度值按闸名映射不变（cast/memory 0.62、faction 0.66、items 0.70）——新序下天然单调不回跳。

非目标：novel_create 开书链零触碰；提取/校对/去重/记忆段内部逻辑零改动（纯挂点与闸序搬运）；前端零改动（闸名与文案不变，app.js:3347 注释如与新序矛盾仅允许改注释文本）；PLAN_STATE_COMPAT_RULE/n15/九词语义零改动；不做纸娃娃可视化（另票）；不做"人物闸大改自动提示重提槽位"（另议）。
仓库范围：controller（crates/saobing-core/src/novel/n08/with_cast_in_import.rs、crates/saobing-core/src/novel/n06/import_plan_judged_finished.rs；守卫测试同文件内）。行号为快照（HEAD=a6acd29），落盘前现场 re-grep。

## 事实与假设
| 标签 | 结论 | 来源 / commit / 环境 / 时间 |
|---|---|---|
| FACT | 槽位提取输入＝设定卡.md＋人物表摘要，无卡跳过（slots.rs:812-817"这本书没有设定卡内容，装备槽位提取跳过"）；设定卡＝记忆段四卡产物 | leader 现场核读 2026-12-29 |
| FACT | 现行 resume 分流（with_cast_in_import.rs:2065-2259）："gate_cast"→extract_factions→停gate_faction；"gate_faction"→去重检查＋主要势力推理＋extract_items→停gate_items；"gate_items" if memory→扫表补建＋记忆段前半（reread 分流 :2163-2221）→停gate_memory（mem_phase="cards"，bp_raw/plan_raw 随断点存盘）；"gate_items"\|"gate_memory"\|"gate_relations"→cards 时补跑 novel_memory_plan_tail→finish_segmented_import | 现树代码 leader 核读 |
| FACT | 段1 修补链第七步＝progress("槽位表：正在从设定提取装备槽位…",0.64)＋guarded_cast_step("提取装备槽位",‖novel_cast_extract_slots)（:228 附近，QCK-334 加）；QCK-334 守卫测试锁"提取装备槽位"字面量计数与挂点存在 | 现树代码＋/tmp/qck334-impl.diff |
| FACT | novel_memory_plan_tail（import_plan_judged_finished.rs:143）现捆蓝图确认＋排计划一体；audit 两道 :174/:185；blueprint_after_confirm 弹层确认，取消即中止 | 现树代码 grep |
| FACT | pause_at_gate 进度映射 :136-139（faction 0.66/items 0.70/默认 0.62）；import_gate_label :52-56 五闸文案；CHG-017 守卫测试锁闸位链与进度分段 | 现树代码 |
| FACT | port=1 全败模型走满闸位链的单测惯例（CHG-017 REQ-001 验收先例，脱敏夹具） | features/CHG-017/spec.md |
| ASSUMPTION | 记忆段前半（四卡落盘）返回后设定卡已在盘上，槽位提取可直接读——若实测四卡落盘发生在 tail 而非前半，停下回报（违反 QCK-297"本轮只到四张卡落盘＋逐章摘要"记载的可能性低） | QCK-297 票面＋待实施时现场验证 |

## 行为与验收
### REQ-001: 闸序重排（记忆段前移＋排计划殿后）
resume 分流 SHALL 重排为目标节第 2-5 步：gate_cast（memory 路）→记忆段前半整块前移→停 gate_memory；gate_memory（cards）→蓝图确认（tail 前半）→extract_factions→停 gate_faction；gate_faction→现行为不变（去重检查＋主要势力推理＋extract_items）→停 gate_items；gate_items→排章节计划（tail 后半）→finish_segmented_import。memory=false 路 SHALL 保持现行序。闸名文案 SHALL 不变，进度值按闸名映射 SHALL 不变。验收：新序闸位链单测（port=1 全败模型走满 gate_cast→gate_memory→gate_faction→gate_items→收口）＋无记忆路单测不回归＋既有守卫测试改造后全绿。
### REQ-002: novel_memory_plan_tail 拆分
tail SHALL 拆为蓝图确认段（两道校对＋blueprint_after_confirm）与排计划段两个可独立调用的入口（拆两函数或带相位参数，以实际结构最小改为准）；取消/失败语义 SHALL 保持：蓝图确认取消→断点原样保留（仍 cards）下次 ▶ 重试；排计划失败→断点停在 gate_items 可重试。拆分点共享状态不可分时 SHALL 停下回报。验收：既有"记忆闸卡停续跑补完蓝图确认再收口"守卫测试按新序改造全绿＋取消路径单测。
### REQ-003: 槽位提取挂点迁移
段1 pre_gate_cast_repair 第七步（progress 0.64 文案＋guarded_cast_step）SHALL 删除；新挂点＝记忆段前半完成后、停 gate_memory 前，guarded_cast_step("提取装备槽位", ‖ novel_cast_extract_slots(...))，说明非空进消息，失败只记说明不阻断落闸；"提取装备槽位"字面量计数守卫 SHALL 随迁移（计数不变，挂点断言改到新位置）；"槽位表：正在从设定提取装备槽位"进度文案挂点同步迁移。验收：守卫测试迁移后全绿＋新挂点存在性断言＋段1 修补链六步守卫不回归。
### REQ-004: 老断点兼容
WHEN stage=gate_items 且 memory=true（旧版断点，记忆段未跑）THEN SHALL 按新序等效推进（记忆段前半→停 gate_memory，已完成段幂等跳过）；WHEN stage=gate_memory（cards）THEN 走蓝图确认→势力→物品→收口新序；WHEN stage=gate_memory（无 mem_phase 旧版）/gate_relations THEN 照现行收口语义（直接排计划＋收口）。不重扫、不炸、不重复落卡。验收：四支老断点单测（脱敏夹具，port=1）。
### REQ-005: 回归与装载
cargo test --workspace --offline 701/0/1 持平只增；node --test 286 持平（前端零改动）；cargo fmt --check 零；cargo build --offline exit0；日志 /tmp/qck336-{cargo,node,fmt,build}.log。装载＝后端票口径：不 clean、裸 grep debug 二进制验证串迁移（新挂点串在、段1 旧文案 0.64 不在）、空闲门双槽 busy:false、controller restart＋__ping__=pong、GUI 不换代（saobing-gui-qck335 保留）、panic=0、8083/8089 不碰。

## 未决问题
无。蓝图确认与排计划的拆分点以 import_plan_judged_finished.rs 实际结构为准，拆不开即停回报（REQ-002 停止条件）。

## 允许动作与停止条件
批准允许本地实现、验证与收口装载（用户 2026-12-29 原话在案）。停止条件：tail 共享状态拆不开；四卡落盘时机与 ASSUMPTION 不符（设定卡不在前半落盘）；记忆段前移与场景表拆解/收尾段既有断点语义冲突解不开；基线回归。事实推翻前提记 SPEC_DEVIATION 退回评审。实机真书导入验证留用户下一本书，本票不跑真书。

## 时间估算
闸序重排＋整块前移约 60 分钟；tail 拆分约 40 分钟；挂点迁移与守卫改造约 30 分钟；老断点兼容单测约 40 分钟；票面收口约 15 分钟。

## 验收
V-001 闸序/tail 拆分/挂点迁移/老断点兼容单测全绿＋cargo 全量（日志 /tmp/qck336-cargo.log）。
V-002 cargo fmt --check 零＋node 286 持平（日志 /tmp/qck336-fmt.log、/tmp/qck336-node.log 合并 /tmp/qck336-v002.log）。
V-003 cargo build --offline exit0（日志 /tmp/qck336-build.log）。
V-004 真机装载核验（后端票口径：裸 grep 串迁移、空闲门、controller restart＋__ping__、GUI 不换代、panic=0）——required:true。
