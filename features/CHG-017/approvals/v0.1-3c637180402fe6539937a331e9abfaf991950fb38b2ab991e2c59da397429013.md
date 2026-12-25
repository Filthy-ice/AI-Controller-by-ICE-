# CHG-017 · 导入提取三段核对闸（人物→势力→物品）＋物品初始入册事件

## 原始意图与来源
- 用户 2026-12-26 消息（问题清单第 3 条）："应该是先势力，然后人物，然后物品。……或者分开也行，但是停顿确认需要更多次：提取势力后停顿等用户核对，提取人物后等用户核对，提取物品后等用户核对。"＋同日"开始吧……你设计好再派活"（批准并授权主会话定稿设计）。
- 主会话定稿说明：生成顺序技术上必须人物在先（势力提取以人物表为输入、物品提取以人物＋势力为输入），已向用户说明；核对停顿按用户描述的三段式落地，核对序＝人物→势力→物品。
- 用户 2026-12-26 消息（问题清单第 4 条）："我点开后全是'还没有事件'，这东西怎么用？为什么没有事件？"——物品账初始提取只落起始状态不落事件，弹框空；本单一并修口径：初始提取生成「入册」事件。

## 目标与非目标
- 目标：
  1. 分段导入的核对停顿由一段改三段：人物闸（gate_cast）→势力闸（gate_faction，新）→物品闸（gate_items，新）→原有后继（记忆段/收尾段）；
  2. 断点续跑（▶）逐闸推进；旧断点（只有 gate_cast/gate_memory/gate_relations 的）兼容不炸不重扫；
  3. 物品初始提取为每件物品生成一条「入册」事件（act＝入册，cue＝该行原文依据，day/no＝模型可判定的首现章/故事日，判不出＝0），事件弹框不再天生全空；折叠语义不变。
- 非目标：不改三类提取的模型提示词主体与扫描批处理结构（仅物品提示词加两个可选字段）；不改记忆闸（gate_memory）及其后继；不做"势力先于人物"的生成顺序（技术上不成立，已与用户对齐）。

## 事实与假设
| 标签 | 结论 | 来源 |
|---|---|---|
| FACT | 现状：ScanClean 段尾 5 个落闸入口先跑 extract_factions＋extract_items 再 pause_at_gate("gate_cast")（with_cast_in_import.rs :757-768、:777-788、:867、:1098、:1679） | 现树代码 |
| FACT | novel_import_resume（:1883 起）按断点 stage 分流："gate_cast"＋memory→记忆段→gate_memory；"gate_cast"/"gate_memory"/"gate_relations"→收尾段；mem_phase="cards" 补跑尾巴 | 现树代码 |
| FACT | pause_at_gate 写断点＋播 import_gate_label(stage)＋进度值硬编码 0.62；闸名→文案单源在 core，UI 共用 | with_cast_in_import.rs :48-55、:122-133 |
| FACT | extract_factions/extract_items 幂等：表已建（first-version-wins）即跳过只记说明；失败不阻断落闸，▶ 可重试 | 现树代码（QCK-298/CHG-012） |
| FACT | ITEM_ACTS 受控词表含「入册」（items.rs:20-23）；写章更新路径已有"新物品＝整行＋入册事件"先例（CHG-012） | items.rs |
| FACT | item_row_from_model 现落 events:[]（items.rs:551-565）；fold_item_current：state_to/where_to 空＝用 state0/where0，dq=0 不动数量 | items.rs :251-276 |
| ASSUMPTION | 旧断点用户续跑时多按两次 ▶（势力/物品已建即跳过提取只停闸核对）可接受，不做特判 | 口径（主会话定稿） |

## 行为与验收
### REQ-001: 三段核对闸
段1（ScanClean）SHALL 只扫人物＋补称呼后落 gate_cast，5 个落闸入口 SHALL 全部移除 extract_factions/extract_items 调用；resume gate_cast SHALL 跑 extract_factions（幂等）后落 gate_faction；resume gate_faction SHALL 跑 extract_items（幂等）后落 gate_items；resume gate_items SHALL 接原 gate_cast 的后继分流（memory→记忆段→gate_memory；否则收尾段）；gate_relations 旧名兼容映射 SHALL 不变。import_gate_label SHALL 新增两闸文案（"已暂停：势力表已提取，暂停等你核对，改完点 ▶ 继续"/"已暂停：物品账已提取，暂停等你核对，改完点 ▶ 继续"），gate_cast 文案不变；pause_at_gate 进度值 SHALL 按闸分段（cast 0.62/faction 0.66/items 0.70）。提取失败 SHALL 照旧只记说明不阻断落闸（▶ 可重试）。验收：既有闸位链单测全绿＋新增三闸链单测（port=1 模型全失败也走完整闸位链，脱敏夹具）。

### REQ-002: 旧断点兼容
WHEN 断点 stage＝gate_cast（旧版落下，势力/物品已提取） THEN 新 resume SHALL 照常推进：extract_factions/extract_items 幂等跳过、逐闸停顿、不重扫不炸；WHEN stage＝gate_memory/gate_relations THEN 行为 SHALL 与现版一致。验收：单测覆盖旧断点三支（gate_cast 旧断点走满三闸、gate_memory、gate_relations）。

### REQ-003: 物品初始入册事件
item_scan_prompt SHALL 增加两个可选输出字段「首现章」「首现日」（提示词写明：只抄原文可判定的，判不出留空，不许编；JSON 首字符＝{ 等既有纪律沿用）；item_row_from_model SHALL 把 events:[] 改为首条 {day:首现日|0, no:首现章|0, act:"入册", dq:0, state_to:"", where_to:"", people_delta:[], cue:该行原文依据}；同名归并 SHALL 只保留最早一条入册（按 (day,no) 序）不重复；fold_item_current 折叠结果 SHALL 与加事件前一致（state_to/where_to 空、dq=0）；手动加行（UI iadd）不自动生成事件（保持现状）。验收：脱敏单测（入册事件生成/归并去重/折叠不变 三支）＋既有 items 18 测全绿。

## 未决问题
无。

## 允许动作与停止条件
- 批准范围 local-delivery：本地设计、实现、离线测试、写本 SDD 记录；实机导入验证留待用户授权（不跑真书）。
- 只改 crates/saobing-core（with_cast_in_import.rs/items.rs）＋必要的 UI 文案跟随（core 标签单源，UI 不另抄则不动 app）；不动 faction.rs 折叠与 items_guard。
- 闸位链改动若与记忆段/收尾段既有断点语义冲突解不开：停下回报，不自行改设计。

## 时间估算
- 开发 3–4h；离线验证 1h；实机导入核对等用户。
