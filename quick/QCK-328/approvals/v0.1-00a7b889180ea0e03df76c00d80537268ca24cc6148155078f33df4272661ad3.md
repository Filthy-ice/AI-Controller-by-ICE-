# QCK-328 · 章节计划状态与活动物理常识相容规则注入（物品/体态/互斥：生成＋常识核查＋写前闸）

## 原始意图与来源
用户 2026-12-28 对话（已脱敏，口述示例场景不逐字记录，只保留抽象定位）：报告蓝图→章节计划生成的事件里出现三类"同一时刻的状态与活动在物理常识上不相容"的错位——①人物处于某物品使用状态，同时进行按生活常理必须先移除/停用该物品的活动，计划却写成物品仍在用；②人物体态/体位使某身体部位不可触及（如接触面被压住贴合、被遮挡），计划却直接写针对该部位的活动、无形态过渡；③同一时段同一身体部位被写成同时参与多个需要独占占用该部位的动作/状态（互斥按「部位是否被独占占用」判定；多人互动场景逐人判断）。用户纠正定位：问题在**生成侧**（根据蓝图写出的章节计划），不是状态跟踪口径；并要求"正文那边也一起查一下有没有同样的问题"（写章侧扩查结论见事实表）。批准方案时绑定两条裁定：「记得不能有具体例子，而是规则类」，随后澄清「我的意思是可以给例子，但是呢，规则才是驱动，而不是以后遇到这种事情我要穷举」——即例子允许但只作示意，判定必须由通用规则驱动并带开放式收尾，不得做成穷举清单。后续追加扩围裁定：本票同类收编体态/体位相容与同一时段同一部位互斥两类；再追加互斥细化裁定：互斥不搞一刀切，按「身体部位是否被独占占用」判定，多个动作作用于同一部位、物理上可共存且不需独占（如多人同时捧扶同一肢体，示意已抽象化）属相容共享，不算冲突、不得误判。leader 核查确认：计划生成共用常识硬规则 PLAN_PLAUSIBILITY_RULE（plan_audit.rs:104）只管人物年龄/身份/代际，物品/体态/部位互斥零提及；计划现实常识核查 audit_plan_plausibility 规则 4（plan_audit.rs:341）只泛泛一句「物品必须符合现实世界常识」，无可执行判定口径；写前常识核对 plan_common_sense_prompt（n15.rs:932，毛病清单 :942-948）五类毛病（时间词/身体条件/数量/器械场所手续/身份）不含物品活动相容、姿态可及性、部位互斥三类。主会话成稿 .qwen-progress/item-activity-rule.md（权威设计，规则文本 A/B 条以该文件为准）。

## 目标与非目标
目标：新增共享规则常量 PLAN_STATE_COMPAT_RULE（三子条同一规则驱动：①物品使用状态与活动相容、②身体姿态/体位与活动相容、③同一时段同一身体部位互斥（按部位是否被独占占用判定，可共存共享不算冲突）；示意例子带「不限于所列」开放收尾，零具体物件/部位场景字面），注入四层——蓝图→全书/章节计划生成硬规则（novel_archive_path.rs:995 处）、续排/细化生成硬规则（novel_extend_outline.rs:750 处）、计划现实常识核查提示（audit_plan_plausibility 第一道）、写前常识核对毛病分类清单（plan_common_sense_prompt 第六/七/八条）——使生成侧不产出该类错位、核查侧兜住改写、写前闸拦截漏网计划。
非目标：连续性五常量（common.rs CONTINUITY_RULES/SHORT/OLD_HISTORY_EXEMPT/PLAN/BLUEPRINT）零改动（防误报豁免语义，方向不同）；写后事实复核（n15.rs:1399）与验收硬约束（novel_req_hard.rs）零改动；audit_plan_plausibility 第二道年龄专项不加（只管人物年龄/身份/代际）；前端文件零改动；无任何逻辑代码改动（纯提示词规则文本＋守卫测试）；不新增模板占位符（手改模板两套不受影响）。
仓库范围：controller（crates/saobing-core：plan_audit.rs、n15.rs、novel_archive_path.rs、novel_extend_outline.rs）。行号为快照（HEAD=8215f53），落盘前现场 re-grep。

## 事实与假设
| 标签 | 结论 | 来源 / commit / 环境 / 时间 |
|---|---|---|
| FACT | PLAN_PLAUSIBILITY_RULE 只含人物年龄/身份/代际/生理相容，无物品/体态/部位互斥条款；注入且仅注入两处生成入口 | plan_audit.rs:104；novel_archive_path.rs:995；novel_extend_outline.rs:750（HEAD=8215f53，grep「现实常识硬规则」全仓仅 2 处） |
| FACT | audit_plan_plausibility 第一道提示规则 4 泛提「物品…必须符合现实世界常识」但无判定口径；base 已有 PLAN_TIME_PRESERVE/CONTINUITY_RULES_PLAN 追加先例；裁决回写走 normalize_plan_line/parse_fix_verdicts 既有链路 | plan_audit.rs:325-352 |
| FACT | plan_common_sense_prompt 毛病清单五类，「身体的条件不允许」只列年龄/生产方式/伤/孕周/体力，不含姿态可及性与部位互斥 | n15.rs:940-952 |
| FACT | 连续性口径三层语义为防误报豁免（自然摘戴不算矛盾），与「在用状态/姿态/互斥与活动冲突」是反向问题，互不覆盖 | common.rs:202-248（QCK-276 注释） |
| FACT | 既有脱敏守卫禁字表（拼接构造防自命中）覆盖 plan_audit.rs 等注入文件 | common.rs:453-499 |
| ASSUMPTION | 纯提示词文本注入不改行为逻辑，cargo 660/0/1 基线不回归、新增守卫测试全绿 | V-001..V-004 验证 |

## 行为与验收
### REQ-001: 共享规则常量与生成侧注入
WHEN 蓝图→全书/章节计划或续排/细化组装生成提示 THEN 系统 SHALL 在人物现实常识硬规则之后追加「状态与活动物理常识硬规则：{PLAN_STATE_COMPAT_RULE}」；常量文本为 leader 成稿（.qwen-progress/item-activity-rule.md A 条）逐字：三子条规则驱动、示意带「不限于所列」开放收尾、含「需要先移除、放下或停用」「不可触及」「独占占用」「不得泛化误伤」判定句、零具体物件与部位场景字面。
边界：两处注入文本与格式一致；除追加注入行与 format! 占位参数外，两个生成文件的其余内容零改动。

### REQ-002: 计划常识核查注入
WHEN audit_plan_plausibility 第一道（PLAN_PLAUSIBILITY_SYS）组装核查提示 THEN 系统 SHALL 照 PLAN_TIME_PRESERVE/CONTINUITY_RULES_PLAN 既有追加模式把 PLAN_STATE_COMPAT_RULE 追加进 base；第二道年龄专项（PLAN_AGE_SYS）不追加。核查模型据此改写冲突行，裁决回写沿用既有 normalize_plan_line/parse_fix_verdicts 链路零改动。

### REQ-003: 写前常识核对清单扩三条
WHEN plan_common_sense_prompt 组装写前闸提示 THEN 毛病分类清单 SHALL 在第五条后追加第六/七/八条（成稿 B 条逐字，同风格，含活动/姿态示意与「不限于所列」开放收尾）：物品在用状态与活动不相容、身体姿态/体位与活动不相容、同一时段同一身体部位参与互斥动作/状态（互斥按部位是否被独占占用判定，可共存且不需独占的共享不构成冲突）；清单其余五条、JSON 输出格式、拿不准按成立处理等既有文本零改动。

### REQ-004: 守卫测试与回归
WHEN 本票落地 THEN 新增守卫测试 SHALL 断言：①常量三子条关键判定句在（含「不限于所列」开放收尾）；②两处生成入口注入行在（include_str!）；③audit_plan_plausibility 第一道含常量追加且 age_base 组装段不含；④n15.rs 含第六/七/八条关键句；⑤禁字表守卫——规则新文本不含既有脱敏禁字、具体物件例子字面与具体部位场景字面（拼接构造防自命中，照 common.rs 惯例），活动/姿态/共享类示意须与「不限于所列」同文出现（防退化成穷举清单）。回归：cargo test --workspace --offline 基线 660/0/1 之上只增不减；cargo fmt --check 零；node --test tests/*.test.mjs 260 原样（前端零改动）；cargo build --offline exit0。

## 未决问题
无阻塞问题。规则文本按用户裁定定稿：规则驱动为主，三子条同一通则；例子（活动/姿态类）只作示意并带「不限于所列」开放收尾，不做穷举清单、不出现具体物件与部位场景字面（含用户口述的场景物件与部位）。

## 允许动作与停止条件
批准仅允许本地实现与验证（V-004 装载目视另需空闲门授权，QCK-311 铁律：socket 双槽 busy:false 才可重启；8083/8089 模型进程不碰）。停止条件：规则文本被改写、连续性五常量/写后复核/验收硬约束/前端出现 diff、cargo 或 node 基线回归 → 停下回报。事实推翻前提记 SPEC_DEVIATION 退回评审。

## 时间估算
常量与四处注入约 30 分钟；守卫测试约 25 分钟；回归四件套约 25 分钟；票面收口约 15 分钟。无外部等待（装载另单）。

## 验收
V-001 cargo test --workspace --offline 全绿（基线 660 passed/0 failed/1 ignored＋新增守卫测试），日志 /tmp/qck328-cargo.log。
V-002 cargo fmt --check 零＋node --test tests/*.test.mjs 260 原样（cwd crates/saobing-app/app，显式 glob），日志 /tmp/qck328-fmt.log、/tmp/qck328-node.log。
V-003 cargo build --offline exit0，日志 /tmp/qck328-build.log。
V-004 真机装载核验（空闲门双槽 busy:false 过门；Rust 提示词文本非 brotli、裸 grep 二进制可验新规则句；restart controller＋GUI 惯例流程）——required:true，本单无装载授权，预期未录前 transition VERIFIED 被拦、ledger 留 IMPLEMENTING 如实回报，装载收口另起空闲门装载单。
