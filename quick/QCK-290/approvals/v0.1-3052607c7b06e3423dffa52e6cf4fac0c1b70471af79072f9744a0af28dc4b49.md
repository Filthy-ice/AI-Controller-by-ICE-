# QCK-290 · 同一对人物第一层只报一条与种类互斥坐实豁免提示词口径

## 原始意图与来源
用户报告 QCK-289 v0.2 上线后的残留缺陷（2026-12-24，脱敏）：扫描口给同一对人物建了两条 layer=1 边（一条夫妻类、一条父女类，常理互斥，且后者 cues 不含双方名字）。用户确认方案原话：「确认，就按这个方案改」——即 QCK-289 v0.2 的判删句只管「第一层种类关系被放进第二层」，对「同一对人物出现两条第一层边」是规则空白；需补「同一对人物第一层只报一条」句，并给种类互斥句补「坐实即豁免」下半句。具体关系组合只是用户举例，禁止写进提示词或代码。

## 目标与非目标
目标一：在 cast.rs REL_PRIMARY_RULES 常量注入句追加两条通用全称口径字面（S1/S2，全文见 REQ-001），六注入口随注入链自动带上。
目标二：无注入链的 4 个内联口同步同字面——calls.rs REL_CLOSURE_Q/REL_VERIFY_Q、card_relations.rs CARD_REL_Q/REL_FILL_Q 各追加 S1；含「不同种类」种类句的内联口（仅 REL_CLOSURE_Q）追加 S2（REQ-002）。
目标三：merge.rs QCK-289 守卫扩展断言 S1/S2 在位（REQ-003）。
非目标：不改 QCK-279 既有字句（逐字保留）；不删 QCK-289 v0.2 任何既有字面（本次只追加不替换）；不动 norm_layer/union 等机械链与任何运行时逻辑；不加按关系词组合的机械判断；不动年龄/卡依据等无关「明写」字面与 age.rs；不 commit/push、不重启服务、不跑真书、不读任何书稿正文/状态卡/cues/真实人名书名。

## 事实与假设
| 标签 | 结论 | 来源 / commit / 环境 / 时间 |
|---|---|---|
| FACT | 现状 REL_PRIMARY_RULES（cast.rs:62）种类互斥句只约束「另一种血亲/明面关系放进第二层」与「同种换方向重复建边」，对「同对两条 layer=1 边」无判删句 | 本机源码 main@e8fdace 2026-12-24 |
| FACT | REL_PRIMARY_RULES 运行时注入恰好六处：scan_core.rs:547、update.rs:453、refine.rs:271、card_relations.rs:374、relation_audit.rs:255、prompt_graph.rs:797；改常量自动覆盖 | grep 本机源码 2026-12-24 |
| FACT | 无注入链内联口四处：calls.rs REL_CLOSURE_Q（542-550，种类句在规则2 约546）/REL_VERIFY_Q（552-557）、card_relations.rs CARD_REL_Q（251-260）/REL_FILL_Q（496-507） | 本机源码 2026-12-24 |
| FACT | 守卫在 merge.rs：QCK-279「第一关系优先口径注入与旧并存字面清零」（含禁字面拼接清单，覆盖 merge.rs 自身）、QCK-289「第二层种类互斥口径注入全部关系口」（新规则切片禁「夫妻/父女/姐弟/兄妹/原文明写」字面、六文件常量引用恰好一次） | merge.rs 999-1230 |
| FACT | CARD_REL_Q/REL_FILL_Q/REL_VERIFY_Q 三处现无「不同种类」种类句；仅 REL_CLOSURE_Q 有 | 本机源码 2026-12-24 |
| HYPOTHESIS | S1/S2 字面不触碰 QCK-279 守卫禁字面拼接清单与 QCK-289 守卫切片禁字面清单（逐条核对过：均不含旧窄口径、旧并存、具体关系组合或「原文明写」字面），实施时以守卫测试实跑为准 | 比对 merge.rs 1001-1018/1160 |

## 行为与验收
### REQ-001: 常量本体追加 S1/S2
cast.rs REL_PRIMARY_RULES SHALL 在种类互斥句「同一对人物已有第一层血亲/明面关系时……也不得把与第一层同种的关系换方向重复建边。」末尾追加 S2，并在常理互斥句「两种关系能否在同一对人物身上同时成立……」之前插入 S1，其余字面逐字不动：
- S1＝「同一对人物第一层只报一条：按原文最基础、最坐实的那条血亲/明面关系；另一种第一层种类关系与之常理互斥、按原文又坐实不了同时存在的，不建、已建的判删；按原文能坐实两者都真实存在的，照旧并存保留。」
- S2＝「按原文能坐实两者都真实存在的照旧并存保留，不受本句种类限制。」
S1/S2 为通用全称判断，SHALL NOT 含任何具体关系组合/人名/剧情例子字面。

### REQ-002: 四内联口同步
REL_CLOSURE_Q（种类句「……也不得把与第一层同种的关系换方向重复补。」末尾）、REL_VERIFY_Q（规则行「不要改关系，不要新增关系。」之后）、CARD_REL_Q（规则2 末尾）、REL_FILL_Q（规则1 末尾）SHALL 各插入 S1 逐字全文；REL_CLOSURE_Q 种类句后 SHALL 追加 S2。其余三口无种类句，SHALL NOT 插入 S2。各口原有防误设计（依据逐字抄写、防中间人推导、方向/性别核对等）SHALL 不动。

### REQ-003: 守卫扩展
merge.rs QCK-289 守卫「第二层种类互斥口径注入全部关系口」SHALL 扩展断言：S1 在 REL_PRIMARY_RULES 与 REL_CLOSURE_Q/REL_VERIFY_Q/CARD_REL_Q/REL_FILL_Q 四内联常量在位；S2 在 REL_PRIMARY_RULES 与 REL_CLOSURE_Q 在位；六注入口每文件 REL_PRIMARY_RULES 引用恰好一次断言保留；既有 QCK-279 守卫 SHALL 一字不动。

### REQ-004: 回归不变
cargo test --offline --workspace SHALL 0 失败（基线 core 417＋app 8，本次不加删测试数目不变；已知 flake opencode::tests::清会话 Text file busy 可重试≤2）；cargo fmt --all 只应触碰本次改动文件；cargo build --offline 通过；本单不改任何运行时逻辑、不加机械闸。

## 未决问题
无。S1/S2 实际净化效果依赖后续真机导入观察，不在本单范围。

## 允许动作与停止条件
批准仅允许：cast.rs 常量追加 S1/S2、calls.rs 两常量与 card_relations.rs 两常量内联插入、merge.rs QCK-289 守卫扩展断言、跑 fmt/test/build、过期历史 VERIFIED 证据按合规路径刷新。发现某口现状与本 Spec 落点清单不符（如种类句缺失位置不同），以源码实际为准同步并在回报说明；不扩大改动面、不动 age.rs 与无关「明写」字面、不改旧单 spec/design 业务契约、不 commit/push/重启/改数据。

## 时间估算
开发：0.5 小时（1 常量＋4 内联插入＋1 守卫扩展）。验证：cargo test --workspace 约 3-6 分钟＋fmt＋build。外部等待：无。
