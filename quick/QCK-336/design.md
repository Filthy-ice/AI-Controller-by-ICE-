Change: QCK-336
Version: v0.1
Spec-Hash: b8f8bb87ebd1966a8e430ed70fd95aed8667b7cbb1f15575da312885ca1f2905

# QCK-336 · Design

## 实现方案
纯后端流程重排，两文件：with_cast_in_import.rs（闸序＋挂点）与 import_plan_judged_finished.rs（tail 拆分）。行号快照 HEAD=a6acd29，落盘前现场 re-grep。

①tail 拆分（先做，REQ-002）：import_plan_judged_finished.rs:143 novel_memory_plan_tail 现捆"蓝图确认＋排计划"。拆为两个 pub 入口：novel_memory_blueprint_confirm（两道校对 :174/:185＋blueprint_after_confirm 弹层，返回 (ok, msgs)，取消→ok=false 断点原样保留）与 novel_memory_plan_build（排计划＋审计＋落盘段）。原 tail 保留为薄壳按序调两者（既有调用点/守卫测试兼容），或调用点直接改调两个新入口——以现场结构最小改为准；共享状态（bp_raw/plan_raw 消费、落盘时序）拆不开即停回报。

②记忆段前半整块前移（REQ-001）：现行 resume "gate_items" if memory 分支（with_cast_in_import.rs:2121-2232：扫表补建→port 检查→reread 分流 novel_model_reread/_novel_import_memory→逐章摘要→ctx2{mem_phase:"cards",bp_raw,plan_raw}→pause_at_gate("gate_memory")）整块搬到 resume "gate_cast" 的 memory 路：即 "gate_cast" 分支改为——memory=true 时跑本块（内部逻辑零增删），memory=false 时照现行 extract_factions→停 gate_faction。原 "gate_items" if memory 分支保留作老断点兼容入口（REQ-004 旧断点 stage=gate_items+memory=true 仍从这里进，行为＝同一块代码，幂等）。

③槽位提取新挂点（REQ-003）：在②搬来的块内、逐章摘要之后 ctx2 组装之前插入：progress("槽位表：正在从设定提取装备槽位…", <新相位值>)＋guarded_cast_step("提取装备槽位", ‖ crate::cast::novel_cast_extract_slots(...))（参数照段1 旧挂点原样迁移），说明非空 push 进消息。段1 pre_gate_cast_repair 第七步（:228 附近 progress 0.64＋guarded 调用＋notes.push）整段删除，函数尾 notes.join 结构还原为六步版。守卫测试：QCK-334 的"提取装备槽位"计数守卫（标签/文案字面量各恰 1）断言位置改到记忆段前移块内（用与 QCK-334 同款字面量拆分拼接防自计数）；段1 六步守卫与 CHG-018 修补链守卫按删步后现状改造。

④闸序重排（REQ-001）：resume 分流改为——"gate_memory"（mem_phase="cards"）：调 novel_memory_blueprint_confirm（取消→return 断点保留）→extract_factions（幂等）→act_log→pause_at_gate("gate_faction")；"gate_faction"：现行块不动（CHG-033 去重检查＋QCK-333 主要势力推理＋extract_items→停 gate_items）；"gate_items"：cards 相位（新序进来的）调 novel_memory_plan_build→finish_segmented_import；"gate_memory" 无 mem_phase（旧版）与 "gate_relations"：照现行收口语义（plan_build 或直接 finish，与现行为等效）。注意：新序 gate_items 断点不再携带 mem_phase="cards"（cards 相位在 gate_memory 已消费）——gate_items 分支判据改为"蓝图已确认"（确认产物落盘即凭据，以现场结构定：tail 前半确认后的落盘文件/断点字段，最简方案＝gate_memory 分支确认成功后把 mem_phase 改写为 "bp_done" 随断点存盘，gate_items 见 bp_done 才排计划；老断点无 bp_done 按现行语义收口）。

⑤老断点兼容（REQ-004）：旧 gate_cast（memory 路旧版＝势力已提）→新 gate_cast memory 分支会跑记忆段前半：扫表/四卡均幂等（已建跳过），不会重复烧模型——以 extract/memory 各函数既有幂等为准，单测验证。旧 gate_items+memory→②保留分支等效。旧 gate_memory cards→新④蓝图确认起。gate_relations→照现行。

⑥测试：新序闸位链单测（port=1 全败模型走满 gate_cast→gate_memory→gate_faction→gate_items→收口，断言各停点 stage 与消息前缀，脱敏夹具照 CHG-017 样板）；无记忆路单测（gate_cast→gate_faction→gate_items→收口，现行测试改造）；老断点四支单测；蓝图确认取消路径单测（断点保留 cards）；既有守卫测试改造：记忆闸卡停续跑补完蓝图确认再收口（按新序）、停闸点唯一守卫、gate_faction 续跑拒收文案守卫、gate_items 闸文案守卫、CHG-017 进度分段守卫（映射不变应全绿）。

## REQ-001 实现与验证
实现＝②④（分支搬运＋分流重排＋bp_done 相位记号）。验证：新序/无记忆路闸位链单测＋既有闸位守卫改造全绿。
## REQ-002 实现与验证
实现＝①（confirm/plan_build 两入口，取消语义保持）。验证：取消路径单测＋tail 相关守卫测试改造全绿。
## REQ-003 实现与验证
实现＝③（段1 删第七步、记忆段前半新挂点、守卫迁移）。验证："提取装备槽位"计数与挂点断言＋段1 六步守卫。
## REQ-004 实现与验证
实现＝⑤（旧断点三支等效续跑，幂等依赖既有函数）。验证：老断点四支单测（port=1 脱敏夹具）。
## REQ-005 实现与验证
cargo 701/0/1 只增＋node 286 持平＋fmt 零＋build exit0；装载后端票口径（不 clean、裸 grep 新挂点串在/旧 0.64 文案不在、空闲门、restart＋__ping__、GUI 不换代、panic=0）。

## 影响与回滚
用户可感变化：导入停闸顺序变为 人物→记忆（蓝图确认）→势力→物品→收口，▶ 次数不变；蓝图提前两停可见；装备栏在势力闸前即有定义数据；物品槽位注记开始生效（词表非空）。老断点书续跑自动按新序等效推进。回滚：revert 本票提交即恢复 QCK-335 现状（两文件＋测试）。

## 验证层次
本地：V-001 单测＋cargo、V-002 fmt＋node、V-003 build。装载核验 V-004（后端票口径）——required。实机真书导入＝用户下一本书自验（ACCEPTED 留用户）。
