# QCK-276 · 连续性口径三层语义：持续事实默认延续＋可变属性自然变化，计划蓝图链全链路注入

## 原始意图与来源
- 2026-12-21 用户会话：某书续写计划重排中，人物持续拥有/持有的物件被章节计划写成「已丢失/没了」，并被计划审核判倒退或乱改行；排查后用户确认注入范围与三层口径修正，最后放行「开工吧」（授权实施＋验证＋提交推送）。确认过程中用户原话（存 approve reference）：「一直佩戴/持有且无改变交代的物件默认延续 这个口径也不对…我戴眼镜，晚上也是要摘的」「（摘下/放下/换上）不光是这些，带上脱下等等」。
- 缺陷一（计划链无口径）：蓝图→章节计划链（续写蓝图生成、两道蓝图校对、蓝图→全书计划、分批续排、本卷细化、单章计划补排、校准、计划审核、临时状态卡推进）没有写章链 QCK-239 的连续性统一口径，全是「状态一律不许倒退」死规则，持续持有的物件被计划写成「没了」后被审核判不过/乱改行。
- 缺陷二（旧口径混层）：QCK-239 旧口径把「拥有/持有事实」与「具体时刻佩戴/持有状态」混为一谈（「一直佩戴/持有且无改变交代的物件默认延续」），随场景自然摘戴被误判违反连续性。
- 本规格全脱敏：只用「人物／物件／计划行／状态卡」等通用词，不含任何真实书名、人物名、剧情正文或特定书里的具体物件名举例。

## 目标与非目标
- 目标（一，三常量三层语义修正）：`common.rs` 的 `CONTINUITY_RULES`／`CONTINUITY_RULES_SHORT`／`CONTINUITY_OLD_HISTORY_EXEMPT` 统一为三层语义——①持续/恒定事实（长期身份关系、不可逆事实、物件的拥有/持有本身与长期稳定的佩戴习惯）无明确改变交代默认延续；②具体时刻佩戴/持有状态属可变属性，随场景/时段/活动按生活常理自然变化（戴上、脱下、摘下、放下、换上等，不限于所列）不需要交代、不算矛盾，某一刻该不该延续由模型按物件性质与场景判断；③有明确改变记录以最新为准；同章同时点自相矛盾、不可逆口径、跨度内不可能、数量/件数错照报。写章链四道关经共用常量自动跟随。`CONTINUITY_RULES_SHORT` 压到 `NOVEL_REQ_ITEM_CHARS=60` 字上限内（实测 58 字）。
- 目标（二，新增两个口径版）：新增 `CONTINUITY_RULES_PLAN`（计划版：同三层语义＋「计划没提到某持续事实不等于改变/丢失，不得据此判倒退或改写」）与 `CONTINUITY_RULES_BLUEPRINT`（蓝图版：起点承接原书结尾/已写内容的既定事实，蓝图可规划后续改变但不得无依据把起点写成已改变，校对时蓝图没提到某持续事实不算矛盾）。
- 目标（三，全链路注入）：续写蓝图生成（novel_memory_prompt.rs 拼装处）、两道蓝图校对（novel_archive_path.rs `audit_blueprint_characters`／`audit_blueprint_against_plan`）、蓝图→全书计划（plan_from_blueprint.md 占位符＋组装段）、分批续排（novel_extend_outline.rs total_rule＋单章补排 q2）、本卷细化两模板（detail_volume／detail_volume_confirmed 占位符＋volume.rs 渲染处）、单章计划补排（volume.rs）、校准（plan_calibrate.md 占位符＋n04.rs）、计划审核六道（plan_audit.rs）＋蓝图对齐审核（novel_archive_path.rs:649）、临时状态卡推进新增第 4 条（plan_state.rs「不得从卡上删掉」）；各处「不许倒退」死规则句加口径限定。
- 目标（四，占位符注册）：prompts.rs 为 4 个模板注册 `continuity_plan` 占位符并补含义说明。
- 目标（五，测试）：新增 7 守卫（三层语义关键短语、旧混写口径清零〔禁字面拼接防自命中〕、PLAN 版进各计划入口计数、模板占位符＋注册表、BLUEPRINT 版进蓝图链且开书蓝图豁免、临时卡不得删条、口径与注入代码不举具体物件例子）；n15/n16 旧断言更新到新措辞。
- 非目标（豁免不加）：开书蓝图 `NOVEL_BLUEPRINT_NEW_FMT`／novel_create.rs、n21.rs 时间线锚点、write_chapter.md 写章生成提示词、导入提取、n18/plot_fact_merge.rs；不重启服务/GUI、不 kill 进程（8083/8089 不动）、不读写任何真实书稿内容、不改任何书的数据文件、不改业务代码（本单只走 SDD 记录与提交）。
- 已知机制提示（非缺陷）：`prompts::render` 对磁盘手改模板做占位符校验，缺新占位符会退回默认模板（历次加占位符同现象）；本单只对手改模板做只读探测统计，不修改盘上任何手改模板。

## 事实与假设
| 标签 | 结论 | 来源 / commit / 环境 / 时间 |
|---|---|---|
| VERIFIED_CODE | 三层语义常量落点：common.rs:206 `CONTINUITY_RULES`、:219 `CONTINUITY_RULES_SHORT`、:223 `CONTINUITY_OLD_HISTORY_EXEMPT`、:230 `CONTINUITY_RULES_PLAN`、:243 `CONTINUITY_RULES_BLUEPRINT`；SHORT 实测 58 字（不含换行）≤60。 | 本单工作树（基线 1c2586f＋未提交），2026-12-21 |
| VERIFIED_CODE | PLAN 版注入计划链：plan_audit.rs 6 处（:38/:346/:361/:392/:479/:545）、novel_archive_path.rs:649/:955/:971、novel_extend_outline.rs:710/:891、volume.rs:251/:281/:690、n04.rs:491。 | 同上 |
| VERIFIED_CODE | BLUEPRINT 版注入蓝图链：novel_memory_prompt.rs:118（续写蓝图生成拼装）、novel_archive_path.rs:381/:488（两道蓝图校对）。 | 同上 |
| VERIFIED_CODE | 临时状态卡推进第 4 条：plan_state.rs:61「持续/恒定事实……计划没提到不等于改变或丢失，不得从卡上删掉」。 | 同上 |
| VERIFIED_CODE | 占位符注册：prompts.rs:27/:71/:105/:135 四处 `continuity_plan`＋:218 含义说明；plan_from_blueprint.md、plan_calibrate.md、detail_volume.md、detail_volume_confirmed.md 四模板含 `{{continuity_plan}}`。 | 同上 |
| VERIFIED_CODE | 7 守卫测试（common.rs tests mod）：连续性口径三层语义关键短语在位／旧连续性混写口径已清零／章节计划版口径注入各计划入口／计划模板含连续性占位符且已注册／蓝图链注入蓝图版口径且开书蓝图豁免／临时状态卡推进含持续事实不得删条／口径与注入代码不举具体物件例子。 | 同上 |
| VERIFIED_CODE | 回归：`cargo test --workspace` saobing-core 367 passed／0 failed、saobing-app 7 passed／0 failed；`cargo build -p saobing-app` 成功；`cargo fmt --all -- --check` 通过（空输出 exit 0）；改动 15 文件（含 n15.rs、n16/novel_req_hard.rs 旧断言更新）。 | /tmp/qck276-s1-test.log、/tmp/qck276-s1-build.log、/tmp/qck276-s1-fmt.log、/tmp/qck276-s1-diff.patch，2026-12-21 |
| VERIFIED_CODE | 豁免确认：git diff 名单 15 文件不含 novel_create.rs、n21.rs、write_chapter.md、n18/plot_fact_merge.rs。 | 同上 |
| ASSUMPTION | 真机对受影响书重排计划后，持续持有物件不再被写成丢失、审核不再误判倒退——需真机业务验收。 | 假设，2026-12-21 |

## 行为与验收
### REQ-001: 写章链三常量三层语义
WHEN 写章链任一提示词组装连续性条款 THEN 软件 SHALL 按三层语义表述：持续/恒定事实（身份关系、不可逆事实、物件拥有/持有本身与长期稳定佩戴习惯）无明确改变交代默认延续；具体时刻佩戴/持有状态属可变属性，随场景/时段/活动按生活常理自然变化（戴上、脱下、摘下、放下、换上等，不限于所列）不需要交代、不算矛盾，某一刻是否延续由模型按物件性质与场景判断；有明确改变记录以最新为准；同章同时点自相矛盾、不可逆口径、跨度内不可能、数量/件数错照报。SHALL NOT 残留「一直佩戴/持有且无改变交代的物件默认延续」混写口径。`CONTINUITY_RULES_SHORT` SHALL ≤60 字。

### REQ-002: 新增计划版与蓝图版口径常量
软件 SHALL 新增 `CONTINUITY_RULES_PLAN`（含「计划没提到某持续事实不等于它改变/丢失，不得据此判倒退或改写」）与 `CONTINUITY_RULES_BLUEPRINT`（蓝图起点承接既定事实；可规划后续改变但不得无依据把起点写成已改变；校对时没提到某持续事实不算矛盾）。

### REQ-003: 计划/蓝图链全链路注入与死规则限定
WHEN 续写蓝图生成、两道蓝图校对、蓝图→全书计划、分批续排、单章补排、本卷细化、校准、计划审核六道、蓝图对齐审核、临时状态卡推进组装提示词或推进状态 THEN 对应口径 SHALL 注入到位；各处「不许倒退」死规则句 SHALL 带口径限定；临时状态卡 SHALL NOT 因计划行未提及而删掉持续事实条目。

### REQ-004: continuity_plan 占位符注册与四模板
prompts.rs SHALL 为 plan_from_blueprint、plan_calibrate、detail_volume、detail_volume_confirmed 四模板注册 `continuity_plan` 占位符并给含义说明；四默认模板 SHALL 含 `{{continuity_plan}}` 占位符。

### REQ-005: 豁免名单不改
开书蓝图（NOVEL_BLUEPRINT_NEW_FMT／novel_create.rs）、n21.rs 时间线锚点、write_chapter.md 写章生成提示词、导入提取、n18/plot_fact_merge.rs SHALL NOT 出现在本单 diff；本单 SHALL NOT 写任何书的数据文件或盘上手改模板。

### REQ-006: 守卫测试与回归全绿
7 个新增守卫测试 SHALL 通过；n15/n16 旧断言 SHALL 更新到新措辞并通过；`cargo fmt --all -- --check`、`cargo test --workspace`、`cargo build -p saobing-app` SHALL 全绿；既有其他 Quick 守卫不受影响。

## 未决问题
- 真机业务验收待用户执行：对受影响书重排计划后，持续持有物件不再被写成丢失、审核不再误判倒退。本单只到 VERIFIED，不 accept。无阻塞 Q 项。
- 盘上手改模板探测（只读）：哪些书目录的 `提示词/` 下手改四模板缺 `{{continuity_plan}}`——仅统计，运行态缺占位符时 render 退回默认模板属已知机制，不阻塞 VERIFIED。

## 允许动作与停止条件
- 本地验证命令（cargo test/fmt/build、过滤测试子集、grep 结构守卫、豁免名单核对）、只读模板探测、SDD 记录与旧 Quick 证据刷新、按用户「开工吧」及确认范围提交推送。
- 不重启服务/模型（8083/8089 不动）、不 kill 进程、不读写任何真实书稿内容、不读 API key/环境变量值、不改业务代码；发现 grep/测试与源码不符即停并如实回报，不冒充通过。

## 时间估算
- 开发约 2 人时（已完成：15 文件，三常量修正＋两新常量＋全链路注入＋4 模板占位符＋7 守卫测试）；验证约 1 人时（workspace 回归＋9 个旧 Quick 证据逐个刷新＋模板只读探测）；SDD 记录约 0.5 人时；真机业务验收不计入本单。
