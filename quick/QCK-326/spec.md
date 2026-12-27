# QCK-326 · 物品提取后自动语义去重（自动并账＋既有 gate_items 暂停不变）

## 原始意图与来源
用户 2026-12-28 对话裁定（脱敏）：物品账没有语义去重——同一物品因词序变体等叫法差异被建成两行（用户例：「广口塑料瓶」与「塑料广口瓶」，脱敏后以物品甲A/物品甲A变体类夹具表述）。用户明确流程与边界：①「提取后自动去重，怎么还整了个常住按钮？我要改我直接就在表里改了」——不加常驻按钮、不加确认弹窗、不落 pending，判出即自动并账；②「自动去重，去重完再暂停然后我修改，然后继续，物品提取完成，让模型去重，然后继续」——去重发生在提取建账后，随后停在既有暂停闸，用户核对/手改后 ▶ 继续；③沿用手「判断和对比只交给 ai，我们给的应该只有规则」——异名同物判定全归模型，代码只机械并账；④「守卫要挂在缺陷复发的每一个入口」——去重挂在导入提取入口，账已建过幂等跳过不重复去重。主会话成稿 `.qwen-progress/item-dedup-auto.md`（权威设计）。本票独立于 QCK-325（势力侧，已 VERIFIED），只参照其行式解析口径，不改势力侧任何本体。

## 目标与非目标
目标：物品账提取建账后、落暂停闸前，新增一步模型语义去重——模型判「异名同物」组（宁漏勿错），代码机械自动并账（被并行归名到标准名→复用同名并账口径），并账前 snap_save 留底，报告加一句去重结果；随后照旧停在既有 gate_items 暂停闸等用户核对修改，▶ 继续。模型失败/空输出降级为现状行为，零回归。
非目标：不加按钮/弹窗/pending/GUI 改动；不新增 RPC 命令；不改 gate_items 文案与断点机制；不改同名并账口径本体（build_items_table 机械合并语义）；不改势力去重侧（faction_dedup.rs 本体、确认闸）；不在代码做任何语义判定（不判同物、不猜标准名）；不装载不重启（V-004 另需空闲门授权）；书籍数据文件不读。
仓库范围：controller（crates/saobing-core：cast/items.rs、cast/items_dedup.rs 新增、prompt_defaults/item_dedup.md 新增、prompts.rs、novel/n08/with_cast_in_import.rs、novel/n24.rs 按需）。行号为快照（HEAD=fe72413），落盘前现场 re-grep。

## 事实与假设
| 标签 | 结论 | 来源 / commit / 环境 / 时间 |
|---|---|---|
| FACT | 物品账只在 name 完全相等时并账（空字段后补/rank 取正/owner 空补/holders 并集/events 拼接＋dedup_enroll_events 入册去重单点），无别名机制、无语义去重 | items.rs:774 build_items_table / :797 同名合并分支 / :250 dedup_enroll_events（HEAD=fe72413） |
| FACT | 更新提示词纪律「已有物品一律用标准名…绝不重复新建」靠模型自觉，拦不住词序变体 | update.rs:29 |
| FACT | 导入链路已有 gate_items 暂停闸「已暂停：物品账已提取，暂停等你核对，改完点 ▶ 继续」；items_run 建账后 items_save 落盘；账已建过幂等跳过 | with_cast_in_import.rs:54 / :563-755 / :752 / :754 / :577-580 |
| FACT | 势力去重行式 `标准名\|被并名1、被并名2\|依据` 与 parse_groups 机械校验（名字须在表、组不相交、不自并）、chat_opt 口径（temperature 0.1、ctx 钳制、think None）可参照 | faction_dedup.rs:94 parse_groups / :217 dedup_call |
| ASSUMPTION | 提取后自动去重＋既有暂停闸人工核对，词序变体类分裂行被并、基线不回归 | V-001..V-004 验证 |

## 行为与验收
### REQ-001: 模型物品去重步
WHEN items_run 建账完成且账内物品行数 ≥2 THEN 系统 SHALL 调模型物品去重：喂物品表材料（名字｜类别｜品级｜说明，行数/令牌按 ctx 硬限幅，超限截断并标注），新增提示词 item_dedup.md（脱敏通用口径，适配所有书籍种类），模型逐行输出 `标准名|被并名1、被并名2|依据`。异名同物判定（词序变体/简称/别称叫法等）全归模型，规则要求宁漏勿错：拿不准不并；代码逐行机械校验（标准名与被并名都须在账、组间不相交、不自并、坏行跳过记警告），零语义判定。
异常路径：模型调用失败/只思考无正文/空输出/整段不可认 → 零组，不并不阻断，流程照旧走落盘与暂停闸。
边界：账内行数 <2 → 跳过去重（无可去重对象）；材料超 ctx → 截断＋标注。

### REQ-002: 机械自动并账
WHEN 模型判出至少一组异名同物 THEN 系统 SHALL 自动机械并账：先 snap_save 留底，再把被并行 name 归一到标准名，然后复用同名行机械并账口径（与 build_items_table 同款语义：grade/desc/note 空字段后补、rank 取正、owner 空补、holders 并集去重、events 拼接＋dedup_enroll_events 入册去重单点），并账后 items_save 落盘，报告加一句「物品去重：并了 N 组疑似异名同物」。
约束：并账全程零语义判定——标准名以模型输出为准，代码不改写、不猜测、不重排；组间不相交由机械校验保证。
异常路径：并账中任何机械错误（标准名不在账等，校验已拦）→ 该组跳过记警告，其余组照并，不阻断。
边界：零组 → 不 snap、不改账、报告不加句，与现状完全一致。

### REQ-003: 挂点与既有闸不变
WHEN 导入续跑进入 items_run THEN 系统 SHALL 在 build_items_table 建账后、items_save 落盘前执行去重并账；gate_items 暂停闸文案「已暂停：物品账已提取，暂停等你核对，改完点 ▶ 继续」、落闸机制、断点续跑全部不动——用户暂停期间直接在表里改，改完 ▶ 继续。账已建过幂等跳过（不重扫、不重去重）；去重步在 guarded_cast_step 口径内，任何失败绝不阻断落闸。
边界：没起模型服务 → 现状文案「没起模型服务，物品提取没做」不变；手动/其它入口不在本票范围（守卫挂在导入提取这一复发入口）。

### REQ-004: 降级零回归与守卫
WHEN 任何路径 THEN 系统 SHALL 保持：模型失败/空/不可认 → 现状行为（账照落、闸照停、报告照旧）；build_items_table 同名并账本体、dedup_enroll_events、items_guard 机械级联、势力去重侧全部不动。
回归：node 套件 254 pass、cargo 651/0/1、fmt 零不回归；新增脱敏夹具单测覆盖：词序变体判出并账（物品甲A/物品甲A变体）、行式机械校验（名字不在账/组相交/自并→坏行跳过）、模型失败降级零组、行数<2 跳过、并账前留底存在、并账后字段口径（holders 并集/events 入册去重/owner 空补）。

## 未决问题
无阻塞问题。自动并账无确认闸为用户明确裁定，安全性靠 snap_save 留底＋gate_items 暂停人工核对兜底；模型误并可在暂停期直接改表或从留底回退。

## 允许动作与停止条件
批准仅允许本地实现与验证（V-004 装载目视另需空闲门授权，QCK-311 铁律：socket 双槽 busy:false 才可重启）。停止条件：任一测试回归、代码出现语义判定（判同物/猜标准名）、gate_items 闸或同名并账口径被改动、模型失败未降级、势力侧本体被触碰 → 停下回报。事实推翻前提记 SPEC_DEVIATION 退回评审，不自行尝试替代业务写路径。

## 时间估算
提示词＋注册＋守卫挂载约 25 分钟；去重壳＋行式解析约 35 分钟；机械并账纯函数＋留底＋报告约 40 分钟；挂点接线约 20 分钟；单测约 45 分钟；回归（cargo+node+fmt）约 20 分钟；票面收口约 15 分钟。无外部等待（装载另单）。

## 验收
V-001 node --test tests/*.test.mjs 全绿（cwd crates/saobing-app/app，显式 glob，node v24；基线 254 pass），日志 /tmp/qck326-node.log。
V-002 cargo test --workspace --offline 全绿（仓库根；基线 651 passed/0 failed/1 ignored，含新增脱敏单测），日志 /tmp/qck326-cargo.log。
V-003 cargo fmt --check 零＋cargo build --offline exit0，日志 /tmp/qck326-fmt.log、/tmp/qck326-build.log。
V-004 真机装载目视（导入物品提取后：分裂行自动并账、报告出现去重句、gate_items 暂停照常、留底存在）——required:true，本单无装载授权，预期未录前 transition VERIFIED 被拦、ledger 留 IMPLEMENTING 如实回报，装载收口另起空闲门装载单。
