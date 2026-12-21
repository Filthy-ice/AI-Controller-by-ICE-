# QCK-275 · 关系层并存：删机械互斥摘边矩阵＋八处提示词统一多层并存口径

> **取代关系（v0.2）**：本单 REQ-002 的「多层并存/不得用现实常识、伦理或亲属逻辑否定原文明写的关系层」提示词口径已被 **QCK-277 v0.2「第一关系优先（血亲/非血亲区分）」** 合法取代（用户确认原话见 QCK-277 approve reference：「明显的多层也是只保留第一。第一关系」「我们这个表只记录第一关系」，及后续细化「血亲只留第一关系；非血亲原文明写的配偶/情人第二层并存保留；玩笑称呼不算明写」）。八处提示词的旧并存字面已按 QCK-277 删除并改指「末尾统一口径」（REL_PRIMARY_RULES）。本单 v0.2 仍有效的验收点：REQ-001 删互斥摘边矩阵＋sanitize 仅机械守卫（代码绝不写按关系词组合的语义闸门）、REQ-004 豁免与存量不动、REQ-005 回归。REQ-002/REQ-003 的验收按取代后的当前代码如实重核（断言改指统一口径指针与现测试名），不伪造旧字面存在。

## 原始意图与来源
- 2026-12-21 用户会话报告「人物之间的关系建立不出来…爸爸和女儿没有关系」；排查确认两道闸把有原文依据的亲缘边压掉，用户确认原因与修复方案后原话「按这个方案改，测试构建提交推送一起做完」——授权实施＋验证＋提交推送。
- 现状（改动前）：①代码侧——`cast/merge.rs` `sanitize_relation_gender` 内按关系类别（配偶／父母子女／兄弟姐妹／祖孙／其他亲属）的冲突矩阵（`layer_of`／`layers_conflict`／`pairs`／`drop_conflict`）机械摘边，并写「摘掉与 … 关系层互相排斥的 …」note；该函数在扫描落盘／完善／对账／关系审核／存表／读表／提示词渲染等处被调，模型提出来的边落盘即被删。②提示词侧——八处写「现实人际／亲属逻辑中互相排斥的关系层不能并存」或「每对最多一条／只建一条边／只留一条关系边」，模型据此不输出或审核删层。
- 本规格全脱敏：只用「人物甲／人物乙／配偶层／亲子层」等通用词，不含任何真实书名、人物名、剧情正文，也不含特定书里的具体关系组合示例。

## 目标与非目标
- 目标（一，代码侧）：删除 merge.rs 关系层互斥机械摘边整段（`layer_of`／`layers_conflict`／`pairs`／`drop_conflict` 及互斥 note）；`sanitize_relation_gender` 只保留机械守卫——两端性别／关系词方向一致性（可改则改名/对调，修不好摘边带 note）、同 rel＋无序 pair 去重、aa 称呼方向守卫；语义互斥判断归模型与审核提示词，代码不再兜底。
- 目标（二，提示词侧）：八处（scan_core.rs 规则 7.1、refine.rs 关系规则、update.rs 规则 7、relation_audit.rs 规则 1、card_relations.rs 规则 2 与 4.1、prompt_graph.rs RECONCILE_Q 并存条与【补】查重条、calls.rs REL_CLOSURE_Q 规则 2／3）统一改写为并存规则：同一对可多层并存（含亲缘与配偶／情人并存）；每层有原文/人物状态卡依据就保留；只删无依据或原文明确否定的层；不得用现实常识/伦理/亲属逻辑否定原文明写的层；后续揭示新身份可更新/改对/补齐，但不得据此删其他有依据的层；去重口径从「每对一条」改为「同层不重复」。
- 目标（三，测试）：原互斥摘边测试改为并存断言（同一对夫妻层＋亲子层两条边都保留、notes 为空）；性别/方向摘边与改名反向用例保留；新增措辞守卫测试（并存关键句在六提示词文件各≥1，旧互斥/单边字面在受控文件集清零，禁字面用字符串拼接构造避免守卫自命中）。
- 非目标：不改 n13.rs:1245 与 n14/draft.rs:512 的「互相排斥」（选择题选项互斥语义，与人物关系链路无关）；不手改任何书的数据文件——存量误删边由软件自身人物表完善/对账入口按原文重建；不改人物表 schema、RPC 契约、模型服务接口；不 accept；不重启服务/GUI、不 kill 进程。
- 已知取舍：去掉机械守卫后，无依据的矛盾层只能靠模型审核与作者人工编辑纠正——原互斥矩阵会误删有原文依据的边（关键人物关系建不出来），伤害大于收益，故语义判断让位给模型。

## 事实与假设
| 标签 | 结论 | 来源 / commit / 环境 / 时间 |
|---|---|---|
| VERIFIED_CODE | 互斥摘边整段已删：`sanitize_relation_gender`（merge.rs:219）内 `grep` 无 `layer_of`／`layers_conflict`／`drop_conflict`／「关系层互相排斥」残留。 | 本单工作树（基线 3876e0e＋未提交），2026-12-21 |
| VERIFIED_CODE | 机械守卫保留：性别/方向修正与摘边 note（merge.rs:335「摘掉关系 …（性别/角色对不上）」）、同 rel＋无序 pair 去重（merge.rs:236/:255/:322 `seen_keys`）、aa 称呼方向守卫（merge.rs:803/:864）；函数签名与全部调用点不变。 | 同上 |
| VERIFIED_CODE | 八处提示词并存口径落点：scan_core.rs:141（规则 7.1）、refine.rs:191、update.rs:24（规则 7）、relation_audit.rs:214（规则 1）、card_relations.rs:255 与 :258（规则 2／4.1）、prompt_graph.rs:608（RECONCILE_Q 并存条＋【补】同层查重条）、calls.rs:545 与 :546（REL_CLOSURE_Q 规则 2／3）。六文件均含关键句「不得用现实常识、伦理或亲属逻辑去否定原文明写的关系层」。 | 同上 |
| VERIFIED_CODE | 测试改造：merge.rs:903 `sanitizer_keeps_coexisting_relation_layers_for_same_pair`（两条边全保留、notes 空断言）；:920 `sanitizer_flips_and_renames_relations_then_drops_unfixable`（性别/方向反向用例保留）；:985 `关系层并存措辞守卫与旧互斥字面清零`（六文件关键句≥1、八受控文件旧互斥/单边字面清零、禁字面拼接构造、calls.rs「同一对可多层并存」与 card_relations.rs「可以有多层关系边」新口径断言）。 | 同上 |
| VERIFIED_CODE | 豁免照旧：n13.rs:1245 与 n14/draft.rs:512 的「互相排斥」字面原样在位（选项互斥语义，未纳入受控文件集）。 | 同上 |
| VERIFIED_CODE | 回归：`cargo test --workspace` saobing-core 360 passed／0 failed、saobing-app 7 passed／0 failed；`cargo build -p saobing-app` 成功；`cargo fmt --all -- --check` 通过（空输出，exit 0）；改动 8 文件 +68/−170。 | /tmp/qck275-s1b-test.log、/tmp/qck275-s1b-build.log、/tmp/qck275-s1b-fmt.log、/tmp/qck275-s1b-diff.patch，2026-12-21 |
| ASSUMPTION | 修好后真机对受影响书重跑人物表完善/对账，被误删的亲缘边按原文重建——多层取舍按 QCK-277 v0.2 血亲/非血亲口径执行——需真机业务验收。 | 假设，2026-12-21 |
| VERIFIED_CODE（v0.2 重核） | 旧并存关键句「不得用现实常识、伦理或亲属逻辑去否定原文明写的关系层」在六入口文件 grep 命中 0（被 QCK-277 合法删除）；六入口以「按末尾的统一口径执行」指针指向 REL_PRIMARY_RULES，各注入恰好一次；守卫测试现为 `第一关系优先口径注入与旧并存字面清零` 与 `sanitizer_is_mechanical_and_never_judges_relation_layers`，全绿。 | QCK-277 v0.2 工作树，/tmp/qck278-core-test.log，2026-12-21 |

## 行为与验收
### REQ-001: 删机械互斥摘边，同对多层并存
WHEN `sanitize_relation_gender` 处理同一对人物之间的多层关系边 THEN 软件 SHALL 保留所有性别/方向一致的边，SHALL NOT 按关系类别冲突矩阵摘边，SHALL NOT 产生「关系层互相排斥」类摘边 note。软件 SHALL 继续保留机械守卫：两端性别与关系词方向必须一致（可改则改名/对调，修不好摘边并在 notes 说明）、同一关系词＋无序人物对去重、aa 称呼方向守卫；函数签名与全部调用点 SHALL 不变。

### REQ-002: 八处提示词关系条款不留互斥/单边字面、指向统一口径（v0.2 按取代后如实改核）
原「统一并存规则」措辞已被 QCK-277 第一关系优先口径取代，本条验收随之如实调整：受控文件集（scan_core/refine/update/relation_audit/card_relations/prompt_graph/calls/merge/cast）SHALL NOT 残留旧「互相排斥/无法并存」「每对最多一条/只建一条边/只留一条关系边」互斥单边字面，亦 SHALL NOT 残留本单旧并存字面「不得用现实常识、伦理或亲属逻辑去否定原文明写的关系层」；六处关系入口 SHALL 以「同一对人物最终保留哪几层按末尾的统一口径执行」等指针指向 `REL_PRIMARY_RULES`（各恰好注入一次，由 QCK-277 守卫测试保证）。

### REQ-003: 测试改造与措辞守卫（v0.2 按取代后如实改核）
互斥摘边测试 SHALL 已改为并存/机械断言且通过：现测试名 `sanitizer_is_mechanical_and_never_judges_relation_layers`（QCK-277 改名，断言同一对两条边进 sanitize 全保留、notes 空）与 `第一关系优先口径注入与旧并存字面清零`（QCK-277 改名，断言旧互斥/单边/旧并存字面在受控文件集清零、禁字面拼接构造防守卫自命中）；性别/方向摘边与改名反向用例 SHALL 保留并通过。

### REQ-004: 豁免与存量数据不动
n13.rs:1245 与 n14/draft.rs:512 的「互相排斥」选项互斥字面 SHALL 原样保留；本单 SHALL NOT 写任何书的数据文件；存量被误删的亲缘边 SHALL 由软件自身完善/对账入口按原文重建，不做手工补数据。

### REQ-005: 收尾回归
`cargo fmt --all -- --check`、`cargo test --workspace`、`cargo build -p saobing-app` SHALL 全绿；既有其他 Quick 的守卫测试与提示词 SHALL 不受影响。

## 未决问题
- 真机业务验收待用户执行：对受影响书重跑人物表完善/对账后，被删的亲缘边按原文重建、同一对多层并存。本单只到 VERIFIED，不 accept。无阻塞 Q 项。

## 允许动作与停止条件
- 本地验证命令（cargo test/fmt/build、grep 结构守卫、过滤测试子集）、SDD 记录刷新、按用户「按这个方案改，测试构建提交推送一起做完」授权提交推送。
- 不重启服务/模型（8083/8089 不动）、不 kill 进程、不读写任何真实书目录内容、不读 API key/环境变量值；发现 grep/测试与源码不符即停并如实回报，不改业务代码冒充通过。

## 时间估算
- 开发约 1.5 人时（已完成：8 文件 +68/−170，含并存断言与措辞守卫测试改写）；验证约 0.5 人时（workspace 回归＋8 个旧 Quick 证据逐个刷新）；SDD 记录约 0.5 人时；真机业务验收不计入本单。
