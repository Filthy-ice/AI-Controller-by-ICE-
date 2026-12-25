Change: CHG-017
Version: v0.1
Spec-Hash: 3c637180402fe6539937a331e9abfaf991950fb38b2ab991e2c59da397429013

# CHG-017 设计

## 三段核对闸改造（crates/saobing-core/src/novel/n08/with_cast_in_import.rs）
- 段1 五个落闸入口（:757-768、:777-788、:867、:1098、:1679 一带，以现树 grep pause_at_gate("gate_cast") 为准）：删除各入口前的 extract_factions/extract_items 调用及其 act_log 两行，只留 pause_at_gate(name,"gate_cast",…)。
- pause_at_gate（:122-133）：进度值由硬编码 0.62 改为按 stage 查表 {gate_cast:0.62, gate_faction:0.66, gate_items:0.70, gate_memory:维持现值}；其余逻辑（写断点＋播标签＋返回暂停标记）不变。
- import_gate_label（:48-55）：新增 "gate_faction" => "已暂停：势力表已提取，暂停等你核对，改完点 ▶ 继续"、"gate_items" => "已暂停：物品账已提取，暂停等你核对，改完点 ▶ 继续"；gate_cast/gate_memory/gate_relations 文案不变。UI 共用此单源，app 侧不另抄（如 app.js 有闸名硬编码文案，grep gate_cast 核对并跟随，预计无需改）。
- novel_import_resume（:1883 起）分流重排：
  1. stage=="gate_cast"（无论 memory）→ extract_factions(name,&src,progress,&stop)＋act_log（"段2 势力提取——{fnote}"口径同现文案）→ return pause_at_gate(name,"gate_faction",…)。
  2. stage=="gate_faction" → extract_items ＋act_log → return pause_at_gate(name,"gate_items",…)。
  3. stage=="gate_items" → 接入原 gate_cast 的后继逻辑：memory=true 走原 :1954 分支（记忆段→pause gate_memory）；否则走原 :2066 收尾分支（ModelChain）。实现＝把 :1954 的 `"gate_cast" if memory =>` 改为 `"gate_items" if memory =>`，:2066 的 `"gate_cast" | "gate_memory" | "gate_relations" =>` 改为 `"gate_items" | "gate_memory" | "gate_relations" =>`，gate_cast/gate_faction 两个新分支排在其前。
  4. mem_phase=="cards" 补跑尾巴等 gate_memory 既有语义零改动。
- extract_factions/extract_items 幂等（表已建 first-version-wins 跳过、失败只记说明）与调用签名不变，只是挪到 resume 路径。

## 旧断点兼容
- 旧版落的 gate_cast 断点（势力/物品已提取）：新 resume 照常跑 extract_factions（跳过只记说明）→停 gate_faction→extract_items（跳过）→停 gate_items→后继；用户多按两次 ▶，不重扫不炸，不做特判。
- gate_memory/gate_relations 断点：分支不动，行为与现版一致。
- 单测（既有 :2778 记忆路闸位链测试改为新链＋新增）：①port=1 模型全失败也走满 gate_cast→gate_faction→gate_items→（memory）gate_memory→收尾 全链；②旧 gate_cast 断点＋势力/物品表已建：resume 两跳均"已建跳过"、无重扫（断言说明文案含跳过口径）；③gate_memory、gate_relations 旧断点行为不变（既有测试保持绿）。夹具脱敏（测试书甲/人物甲/势力甲/物品甲）。

## 物品初始入册事件（crates/saobing-core/src/cast/items.rs＋with_cast_in_import.rs 提示词）
- item_scan_prompt（with_cast_in_import.rs :457 起）：输出字段清单增「首现章」「首现日」两个可选数字字段，提示词写明：只抄原文可判定的首现位置，判不出留空/给 0，不许编；既有 JSON 纪律（首字符＝{ 等）沿用不改。
- item_row_from_model（items.rs :485-567）：events 由 [] 改为首条入册事件——{day: 首现日（item_qty_of 读 ["首现日","day"]，缺省 0，负数夹 0）, no: 首现章（同法）, act:"入册", dq:0, state_to:"", where_to:"", people_delta:[], cue: s(r,"原文").trim()}。
- 同名归并去重：在既有 build/merge 路径（faction 侧 merge_chunk 同款位置的 items 归并函数）加机械规则——归并后 events 里 act=="入册" 的只保留 (day,no) 最早一条，其余入册剔除，非入册事件原样保序；该规则挂归并单点，扫描累积与写章更新两路共用（写章路 cast_update_from_text 的"新物品＝整行＋入册"先例不动，经归并自然去重）。
- fold_item_current 语义不变（state_to/where_to 空＝用 state0/where0；dq=0 不动数量）——单测断言加入册事件前后折叠结果逐字段一致。
- UI 手动加行（iadd）不生成事件，保持现状；前端弹框列表将显示入册行（act 列＝入册），无需改前端。
- 单测：①行构建带/不带首现章日两支；②归并两条同名各带入册→只留最早；③折叠不变性；既有 items 18 测全绿。

## 回归
- cargo test --offline --workspace（with_cast_in_import 既有闸位测试全数修绿＋新增；items 新旧测全绿）；cargo fmt 本单文件；账本 T/V 记录；提交推送 trailer CHANGE-ID: CHG-017@v0.1＋Spec-SHA256 现值。
- 实机导入三段核对目检留待用户（不跑真书）。
