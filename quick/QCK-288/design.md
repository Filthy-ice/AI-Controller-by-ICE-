Change: QCK-288
Version: v0.1
Spec-Hash: 10b1be32c5949ebc6a767e7a22cc4f4a61f8f33906a26da7ef386e7ac48a3833

# QCK-288 设计：亲属边证据规则注入全部建边与复核口

## REQ-001 实现与验证
在 crates/saobing-core/src/cast.rs 的 `pub const REL_PRIMARY_RULES`（:62）末尾追加统一证据规则，原有全部字句不动（merge.rs QCK-279 守卫的 contains 依赖既有短语，且禁字面清单要求新措辞不得含旧窄口径字面）。追加语义（通用开放枚举，不写死关系词组合/人名/剧情）：亲属/血亲/姻亲关系边的依据必须明确指向关系两端这两个具名人物之间——原文明写两人之间的这层关系、或双方互称能坐实才建/留；对白里出现的亲属称谓词只是线索，指向谁就是谁的关系，不得仅凭对白里的称谓词在说话人与听话人之间新建亲属边；文中未具名的亲属（如只写「她爸爸」「岳父」而没有名字）不得映射到任何已具名人物头上、不得据此建边；拿不准一律不写。原文明写的多层关系照旧并存保留，本条只约束无依据推断。
验证：V-002 静态守卫断言新短语在位；V-004 断言 QCK-279 既有守卫仍过。

## REQ-002 实现与验证
逐入口扩写（行号按当前源码，先读后改）：
- cast/scan_core.rs:141 规则 7.1：在「转述第三人称谓」句后扩为任何对白称谓词口径＋未具名亲属规则＋拿不准一律不报。
- cast/update.rs:24 规则 7：同一位置追加同语义。
- cast/refine.rs:191 规则段：追加同语义（依据必须指向两端本人、未具名亲属不建边、拿不准不写）。
- cast/card_relations.rs:255 按卡补边规则：追加同语义。
- cast/card_relations.rs REL_FILL_Q 规则 6（:504）：补一句「该称谓必须能坐实是这两端本人之间的互称；文中未具名的亲属不得落成具名人物」。
约束：不动各文件 `REL_PRIMARY_RULES` 注入（每文件字面恰好一次，QCK-279 守卫检查）；不加机械闸。
验证：V-002 静态守卫逐文件数生产代码关键短语。

## REQ-003 实现与验证
- cast/calls.rs REL_CLOSURE_Q（:542-550）规则 2 处追加：亲属边依据必须明确指向两端具名人物本人，链上出现未具名亲属不得映射建边、不得据此补边；REL_VERIFY_Q（:552-557）判错清单追加同判据（无明确指向两端本人的依据、涉及未具名亲属映射的补边判「错」）。
- cast/relation_audit.rs:238 复核判据第 1 条：把「转述第三人」扩展为任何对白称谓词口径＋未具名亲属规则＋「只有明确指向该关系两端两个具名人物本人的依据才算，拿不准一律判删除」；:242 层口径行不动。
- cast/prompt_graph.rs RECONCILE_Q（:608）：在「判对错/补」规矩处加一条同语义证据规则（未具名亲属不落具名人物，拿不准一律不补、不判留）。
同步复查：全仓 grep「第一层＝血亲/明面关系」「每一层关系只要有原文」确认除上述落点与 merge.rs 测试外无其它内嵌副本；saobing-app 内若有引用不在本单范围（另一执行器负责），如发现回报即可。
验证：V-002 静态守卫覆盖 calls/relation_audit/prompt_graph 生产段。

## REQ-004 实现与验证
在 cast/merge.rs 测试模块新增静态守卫测试（仿「第一关系优先口径注入与旧并存字面清零」）：生产代码取 `src.split("#[cfg(test)]").next().unwrap_or(src)`；断言 cast.rs 常量与七个入口文件生产段含关键短语「未具名」「不得仅凭对白里的称谓词」「拿不准一律不写」（calls.rs 按「未具名」＋补边/核对两处各一次以上口径），REL_PRIMARY_RULES 原有 QCK-279 关键短语（第一关系优先、第一层＝血亲/明面关系、玩笑昵称不算明写、全由你按原文判断）仍在。测试内字面直接写（非禁字面，无需拼接）。
验证：V-002。

## REQ-005 实现与验证
纯提示词与测试改动，无运行时逻辑变化；不改 norm_layer/merge 机械路径、不加按关系词组合的语义闸（QCK-279 边界）。
验证：V-001 cargo test -p saobing-core 全绿（基线 416 过，新增后上涨）、V-003 cargo fmt -p saobing-core --check。

## 落点清单（文件:行号，实施时以 Read 现状为准）
1. crates/saobing-core/src/cast.rs:62
2. crates/saobing-core/src/cast/scan_core.rs:141
3. crates/saobing-core/src/cast/update.rs:24
4. crates/saobing-core/src/cast/refine.rs:191
5. crates/saobing-core/src/cast/card_relations.rs:255
6. crates/saobing-core/src/cast/card_relations.rs:504
7. crates/saobing-core/src/cast/calls.rs:546（REL_CLOSURE_Q 规则2）
8. crates/saobing-core/src/cast/calls.rs:555（REL_VERIFY_Q 规则行）
9. crates/saobing-core/src/cast/relation_audit.rs:238
10. crates/saobing-core/src/cast/prompt_graph.rs:608（RECONCILE_Q 规矩区）
11. crates/saobing-core/src/cast/merge.rs 测试模块（新增守卫测试）
