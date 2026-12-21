# QCK-277 · 关系表第一关系优先口径注入六入口＋人物关系保存静默丢弃修复与机械修正透出

## 原始意图与来源
- 2026-12-21 用户会话：某书人物关系表里同一对人物被建成多层并存边（亲缘层与配偶/情人层同时挂），用户确认新口径并原话（存 approve reference）：「明显的多层也是只保留第一。第一关系。」「要遵守常识和伦理道德…仅用于人物关系之间…我们这个表只记录第一关系」。同轮用户反馈关系表手改保存后条目消失无提示（静默丢弃），要求缺项行指明第几行缺什么并阻止保存，保存时机械修正要看得见。
- 本单推翻 QCK-275 的「多层并存/不得用常识伦理否定」口径：该口径让模型把有依据的多层全保留，导致亲缘与配偶/情人层并挂在同一对人物上。
- 2026-12-21 用户会话（v0.2 细化）：血亲/非血亲区分口径原话（存 approve reference）：「血亲只留第一关系；非血亲（岳母/女婿、姐夫/小姨子、叔嫂等）原文明写的配偶/情人第二层并存保留；玩笑称呼不算明写」。v0.1 版「一律只留第一关系」把姻亲/无亲属间真实成立的第二层也压掉，与用户细化口径冲突，本版修正。
- 本规格全脱敏：只用「测试书甲／人物甲／人物乙／关系行／第N行」等通用词，不含任何真实书名、人物名、剧情正文。

## 目标与非目标
- 目标（一，第一关系优先口径·v0.2 血亲/非血亲细化）：`crates/saobing-core/src/cast.rs:62` 统一口径常量 `REL_PRIMARY_RULES`——同一对人物第一关系（最基础亲缘/辈分层）优先、必须报必须留；区分血亲与非血亲：①血亲（父母子女、祖孙、兄弟姐妹等直系/旁系血亲）之间按常识与伦理配偶/情人层不成立，即使原文明写、即使有暧昧称呼也只保留血亲这条第一关系，不另留配偶/情人边，玩笑/打趣/昵称式称呼不构成配偶/情人层依据、更不得否定或顶掉血亲；②非血亲（姻亲如岳母/女婿、姐夫/小姨子、叔嫂，或无亲属关系）之间，原文明写成立的配偶/情人第二层与原有关系层并存保留，这种第二层真实、要留；③第二层是否真实看原文是否明写，玩笑/昵称/打趣式称呼不算明写；是否血亲、是否明写由模型按原文判断；原文没有亲缘、只有配偶/情人依据时按配偶/情人层正常建边；亲缘内部多层（如父亲/外祖父）仍只留最基础那条。该口径仅注入人物关系提示词入口，只作用于人物之间关系判断，不影响其他抽取内容。
- 目标（二，六入口注入＋闭包同步）：`REL_PRIMARY_RULES` 在 scan_core.rs:512（扫描）、refine.rs:271（完善）、relation_audit.rs:244（关系审核）、card_relations.rs:374（卡片补边）、update.rs:452（章节更新）、prompt_graph.rs:797（对账）各注入恰好一次；calls.rs:545 关系闭包提示词（REL_CLOSURE_Q 规则2）同步为「血亲成立时不要另补配偶/情人层，非血亲之间原文明写的配偶/情人第二层可补」；六处原「多层并存/不得用常识伦理否定」旧字面删除，改为「同一对人物最终保留哪几层按末尾的统一口径执行」等指向新版；prompt_graph.rs RECONCILE_Q 中「父亲(外祖父)同属长辈亲缘层只按最基础亲缘层出一条边」属血亲内部多层裁剪，符合血亲只留第一，保留不动。
- 目标（三，代码不做语义闸门）：`sanitize_relation_gender`（merge.rs）仍只做机械校验（性别/方向一致性、同 rel+无序 pair 去重、aa 方向修正），不按关系词组合语义摘边；第一关系取舍由模型按提示词规则判断。守护测试 `sanitizer_is_mechanical_and_never_judges_relation_layers` 断言亲缘＋配偶两条边同时进 sanitize 都保留、无摘边 notes。
- 目标（四，保存静默丢弃修复）：前端 `crates/saobing-app/app/app.js` buildCastOut/saveCast——关系行整行全空静默跳过；缺甲名/乙名/关系词或甲乙同名 → 收集为「第N行缺甲名、关系词」「第N行甲乙是同一人（人物甲）」问题清单，saveCast 用 toast 指明并阻止保存（不再静默丢条目）；`relFromParentRoles`（app.js:4218）在 ar/br 为明确父母子女角色（一端长辈一端晚辈）且 rel 空时按方向机械补关系词（父子/父女/母子/母女），口径同后端 `rel_from_parent_child`，不做语义判断。
- 目标（五，机械修正透出）：后端 `crates/saobing-app/src/lib.rs` cast_save（:1593）保存前跑 sanitize，把机械修正 notes（最多 6 条）拼进返回 msg「人物表已保存（机械修正：…）」；`crates/saobing-core/src/cast/relation_audit.rs` 复核入口把保存前机械修正拼成「保存前机械修正：…；」前缀进复核结果 msg（含 edges 为空的提前返回路径 :285-291）。
- 目标（六，测试）：core 守卫测试 `第一关系优先口径注入与旧并存字面清零`（六入口各恰好一次、旧并存字面拼接构造防自命中清零、calls.rs 含第一关系、禁具体例子）、`sanitizer_is_mechanical_and_never_judges_relation_layers`；app 测试 `cast_save_返回机械修正提示`（用 测试书甲/人物甲/人物乙 造临时表）。
- 非目标：不改业务代码之外的任何东西；不动开书写章链其他提示词；不重启服务/GUI（8083/8089 不动）、不 kill 进程、不读写任何真实书稿内容/人物表数据、不读 API key/env 值；存量已并挂多层边的书数据不手改，由软件关系完善/对账入口按新口径重建（真机业务验收待用户）。

## 事实与假设
| 标签 | 结论 | 来源 / commit / 环境 / 时间 |
|---|---|---|
| VERIFIED_CODE | `REL_PRIMARY_RULES` 定义于 cast.rs:62；六入口注入行号 scan_core.rs:512／refine.rs:271／relation_audit.rs:244／card_relations.rs:374／update.rs:452／prompt_graph.rs:797，各恰好 1 次（grep -c 实测均=1）。 | 本单工作树（基线 4d68797＋未提交），2026-12-21 |
| VERIFIED_CODE | calls.rs:545 REL_CLOSURE_Q 规则2 内嵌「第一关系（最基础的亲缘/辈分层）优先；血亲成立时不要另补配偶/情人层，非血亲之间原文明写的配偶/情人第二层可补」，不 import 常量。 | v0.2 工作树，2026-12-21 |
| VERIFIED_CODE | v0.2 细化落码：cast.rs REL_PRIMARY_RULES 整段替换为血亲/非血亲三层语义（关键短语「区分血亲与非血亲」「只保留血亲这条第一关系」「原文明写成立的配偶/情人第二层与原有关系层并存保留」「不算明写」）；merge.rs 守卫测试同步新短语断言＋旧一刀切字面（「亲缘成立时不要另补配偶/情人层」）清零断言；全 crates grep「亲缘成立时/一律只留第一」命中 0（除本 spec 快照引用）。 | /tmp/qck278-s1-diff.patch，2026-12-21 |
| VERIFIED_CODE | v0.2 回归：core 367 passed／0 failed（/tmp/qck278-core-test.log）、app 8 passed／0 failed（/tmp/qck278-app-test.log）、build Finished（/tmp/qck278-build.log）、fmt 通过。 | 2026-12-21 |
| VERIFIED_CODE | 旧口径字面「不得用现实常识、伦理或亲属逻辑去否定原文明写的关系层」在 crates/saobing-core/src 下 grep 命中 0（实测）。 | 同上 |
| VERIFIED_CODE | app.js：relFromParentRoles:4218（父亲/妈妈/爹/娘/养继系词表→父子/父女/母子/母女方向映射）、buildCastOut 整行全空跳过＋缺项/同名 problems＋`out.__edgeProblems`、saveCast problems 非空 toast 阻断返回 false。 | /tmp/qck277-s1-diff.patch:5-73 |
| VERIFIED_CODE | lib.rs:1593 cast_save 先 sanitize 取 notes，成功 msg 拼「人物表已保存（机械修正：…take(6)…）」；app 测试 cast_save_返回机械修正提示 在 /tmp/qck277-app-test.log:817 ok。 | 同上、/tmp/qck277-app-test.log |
| VERIFIED_CODE | relation_audit.rs:152-166 pre_note「保存前机械修正：…」拼进 :288/:291 复核 msg 与空表提前返回。 | /tmp/qck277-s1-diff.patch:360-422 |
| VERIFIED_CODE | 回归：`cargo test -p saobing-core --lib` 367 passed／0 failed（/tmp/qck277-core-test.log:820 区段）、`cargo test -p saobing-app` 8 passed／0 failed（/tmp/qck277-app-test.log:820）、`cargo build --workspace` Finished（/tmp/qck277-build.log）、`node --check app.js` OK；改动 11 文件 +157/−51（/tmp/qck277-s1-diff.patch）。 | 2026-12-21 |
| ASSUMPTION | 真机跑关系完善/对账后，测试对象书同一对人物不再并挂亲缘＋配偶/情人多层边——需真机业务验收。 | 假设，2026-12-21 |

## 行为与验收
### REQ-001: REL_PRIMARY_RULES 统一口径（v0.2 血亲/非血亲细化）
软件 SHALL 提供 `REL_PRIMARY_RULES` 常量，语义为：同一对人物第一关系（最基础亲缘/辈分层）优先；区分血亲与非血亲——血亲之间按常识与伦理配偶/情人层不成立，明写也不留、只保留血亲这条第一关系，玩笑/打趣/昵称式称呼不构成依据更不得顶掉血亲；非血亲（姻亲如岳母/女婿、姐夫/小姨子、叔嫂，或无亲属关系）之间原文明写成立的配偶/情人第二层与原有关系层并存保留；第二层真实性看原文是否明写，玩笑/昵称不算明写；是否血亲、是否明写由模型按原文判断；无亲缘、只有配偶/情人依据时正常建边；亲缘内部多层只留最基础那条。该口径 SHALL 仅用于人物之间关系判断入口。SHALL NOT 残留「不得用现实常识、伦理或亲属逻辑去否定原文明写的关系层」旧字面，SHALL NOT 残留 v0.1「一律只留第一（不分血亲/非血亲）」一刀切字面。

### REQ-002: 六入口注入恰好一次＋闭包同步
WHEN 扫描、完善、关系审核、卡片补边、章节更新、对账六处组装关系提示词 THEN `REL_PRIMARY_RULES` SHALL 各注入恰好一次（守护测试断言每文件出现次数==1）；calls.rs 关系闭包提示词 SHALL 含「血亲成立时不要另补配偶/情人层，非血亲之间原文明写的配偶/情人第二层可补」；旧「多层并存」字面 SHALL 在 6 入口＋calls.rs＋merge.rs＋cast.rs 清零（禁字面拼接构造防自命中）。

### REQ-003: 代码不做关系组合语义闸门
`sanitize_relation_gender` SHALL 只保留机械校验（性别/方向、同层去重、aa 修正），SHALL NOT 按关系词组合语义摘边；亲缘＋配偶两条边同时进 sanitize SHALL 全保留且 notes 为空；第一关系取舍由模型按注入的提示词规则判断。

### REQ-004: 关系行保存不再静默丢弃＋机械补关系词
WHEN 用户在关系表编辑后保存 THEN 整行全空 SHALL 静默跳过；缺甲名/乙名/关系词或甲乙同名 SHALL 生成「第N行缺××」/「第N行甲乙是同一人」提示并阻止保存（SHALL NOT 静默丢条目）；ar/br 明确父母子女角色（一端长辈一端晚辈）且 rel 空时 SHALL 按方向映射机械补关系词，映射口径同后端 `rel_from_parent_child`，SHALL NOT 做语义判断。

### REQ-005: 机械修正透出到保存/复核消息
cast_save 成功返回 msg 在 sanitize notes 非空时 SHALL 为「人物表已保存（机械修正：…）」（最多拼 6 条）；关系复核入口 SHALL 把保存前机械修正拼为「保存前机械修正：…；」前缀进复核结果消息（含无关系行的提前返回路径）。

### REQ-006: 守卫测试与回归全绿
core 守卫 `第一关系优先口径注入与旧并存字面清零`、`sanitizer_is_mechanical_and_never_judges_relation_layers` 与 app 测试 `cast_save_返回机械修正提示` SHALL 通过；`cargo test -p saobing-core --lib`（367 passed／0 failed）、`cargo test -p saobing-app`（8 passed／0 failed）、`cargo build --workspace` SHALL 全绿；改动文件 SHALL 恰为本单 11 个文件。

## 未决问题
- 真机业务验收待用户执行：跑一轮关系完善/对账确认同一对不再并挂多层边、手改关系表缺项行被指明。本单只到 VERIFIED，不 accept。
- 存量数据不手改：已并挂多层边的书由软件入口按新口径重建，属后续业务验收，不阻塞 VERIFIED。无阻塞 Q 项。

## 允许动作与停止条件
- 本地验证命令（cargo test/build、测试名过滤、grep 结构守卫、node --check）、SDD 记录、tree_hash 失效旧 Quick 的证据刷新（replan→封存→重跑 check→VERIFIED）、按用户授权提交推送。
- 不改业务代码（已实现）；不重启服务/模型（8083/8089 不动）、不 kill 进程、不读写任何真实书稿/人物表数据、不读 API key/env 值；发现 grep/测试与源码不符即停并如实回报，不冒充通过。

## 时间估算
- 开发约 1.5 人时（已完成：11 文件，口径常量＋六入口注入＋闭包同步＋sanitize 守护改向＋前端保存修复＋后端透出＋守卫测试）；验证约 0.5 人时（回归＋旧 Quick 证据刷新）；SDD 记录约 0.5 人时；真机业务验收不计入本单。
