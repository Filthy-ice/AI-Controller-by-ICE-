Change: QCK-289
Version: v0.2
Spec-Hash: bdc0942f35ace058066e464343a9588b1ea1662a13b13705139bd028de43295b

# QCK-289 设计：回退 QCK-288 字句并注入第二层种类互斥规则（v0.2 放宽成立口径）

## REQ-001 实现与验证
以 `git diff cfa7336^ cfa7336 -- crates/saobing-core/src/cast.rs crates/saobing-core/src/cast/` 生成反转 patch（已落 /tmp/qck288-code.diff），`git apply -R` 整段回退：cast.rs 常量追加句、calls.rs 两常量内联句、card_relations.rs 规则2 与 REL_FILL_Q 规则6、prompt_graph.rs RECONCILE_Q 新 bullet、refine.rs 规则段、relation_audit.rs 判据1、scan_core.rs 7.1、update.rs 规则7、merge.rs QCK-288 守卫测试。该路径范围内全部 hunks 均属 QCK-288，不含 QCK-287/证据重录/sdd.py。回退后逐字对照 cfa7336^ 校验一致。
验证：V-003（QCK-279 守卫仍过，证明 279 字句逐字保留）；V-002 断言 288 专属字面在生产段清零。

## REQ-002 实现与验证
v0.1：在回退后的 REL_PRIMARY_RULES 末尾（「第三层=3。」句后）追加新规则全文。v0.2：常量整体按 spec REQ-002 引用块改写——「凡原文明写的其它关系都算」→「凡你按原文能理解坐实的其它关系都算」、第一层兜底句「任何原文明写的关系」→「任何按原文能坐实的关系」、「第二层是否成立看原文是否明写：…不算明写」→「第二层是否成立由你按原文判断：能理解、能坐实…不必原文逐字写明；…不算关系成立」、「是否明写」→「是否成立」、v0.1 句「（原文明写的别的关系）」→「（按原文能坐实的别的关系）」并补「已放进第二层的第一层种类关系边判删」、保护条件「原文没有明写就不建…原文明写的多层关系照旧并存保留。本条只约束原文未明写的推断…是否明写」→「除非按原文能坐实多层都真实存在，否则不建…按原文能坐实的多层关系照旧并存保留。本条只约束无依据推断…是否成立」。QCK-279 保留句逐字在位；追加/改写句不含 merge.rs QCK-279 守卫禁字面清单任何拼接目标（逐条核对）。
验证：V-002 静态守卫断言新短语在位（含「判删」「按原文能坐实」「不必原文逐字写明」）＋切片内无具体关系组合与「原文明写」＋旧判据字面在生产段清零。

## REQ-003 实现与验证
- calls.rs REL_CLOSURE_Q 规则 2（v0.2 同步）：「原文明写的别的关系…可补可留；玩笑、昵称式称呼不算明写，不补第二层」→「按原文能坐实的别的关系…可补可留；玩笑、昵称式称呼不算关系成立，不补第二层」；「不得把另一种血亲/明面关系补进第二层」后补「已放进第二层的第一层种类关系边判删不留」；「常理上不能并存的关系原文没有明写就不补；原文明写的多层关系照旧可补可留并存」→「常理上不能并存的关系，除非按原文能坐实多层都真实存在，否则不补；按原文能坐实的多层关系照旧可补可留并存」。
- calls.rs REL_VERIFY_Q 规则行（v0.2 同步）：「…或按正常人的常识两种关系不能并存而原文并未明写的，判「错」；是否同种、是否常理互斥、是否明写…；原文明写的多层关系并存不判错」→「…第二层里出现第一层种类（血亲/明面）的关系边、或…不能并存而按原文坐实不了的，判「错」（该边判删）；…是否成立…；按原文能坐实的多层关系并存不判错」。
- 六口内联 layer 口径句（scan_core:131、update:24、refine:192、card_relations:255、relation_audit:242、prompt_graph:608）：「原文明写才建」→「按原文能坐实才建」，「玩笑昵称不算明写、不建第二层」→「玩笑昵称不算关系成立、不建第二层」。
- card_relations REL_FILL_Q：任务句「原文里有没有**直接**明确写出这两个人的关系」→「原文里有没有**直接**写出这两个人的关系，或按原文能理解坐实这两个人的关系」；规则1「原文没有直接写…就判 false」→「原文没写、按原文也坐实不出…就判 false」；防中间人推导与依据逐字抄写规则不动。
- 六口经 `push_str(&format!("\n{REL_PRIMARY_RULES}"))` 自动带上常量新句，逐口核对注入行仍在且每文件字面恰好一次。
- 全仓 grep 复核：年龄明写、卡上明写、prompt_graph.rs:1693「（原文明写并存）」展示标注、app.js 年龄 UI 文案均非成立判据语义，保留不改。
验证：V-002 数 calls.rs 生产段「不同种类」「判删」「按原文能坐实」「换方向」、「常理」≥2、六文件注入次数与新旧字面在位/清零。

## REQ-004 实现与验证
merge.rs 测试 `第二层种类互斥口径注入全部关系口`（v0.2 更新断言）：279 短语表「玩笑、昵称、打趣式称呼不算明写」→「…不算关系成立」；新句表加「按原文能坐实的多层关系照旧并存保留」「判删」「按原文能坐实」「不必原文逐字写明」；新规则切片禁字面加「原文明写」；六文件生产段断言「按原文能坐实才建」「不算关系成立、不建第二层」在位；calls.rs 断言加「判删」「按原文能坐实」「换方向」；sites 生产段旧判据字面（「原文明写才建」「不算明写」「凡原文明写」「是否明写」「原文没有明写」「并未明写」「明确写出这两个人的关系」）清零。QCK-279 守卫 `第一关系优先口径注入与旧并存字面清零` 同步两处断言到新字面（全称开放条款句与「不算关系成立」句），其余保留断言与禁字面清单不动。测试内数据全脱敏（人物甲/人物乙/关系A/测试书甲）。
验证：V-002。

## REQ-005 实现与验证
纯提示词与测试改动，无运行时逻辑变化；不动 norm_layer/merge 机械路径、不加按关系词组合的机械闸。
验证：V-001 cargo test --offline --workspace 0 失败（日志 /tmp/qck289-tests.log；已知 flake opencode::tests::清会话 Text file busy 可重试≤2）、V-004 cargo fmt --all --check、V-005 cargo build --offline（日志 /tmp/qck289-build.log）。

## 落点清单（文件:行号，实施时以回退后现状为准）
1. crates/saobing-core/src/cast.rs（REL_PRIMARY_RULES 回退＋末尾追加）
2. crates/saobing-core/src/cast/calls.rs（两常量回退＋内联同步）
3. crates/saobing-core/src/cast/scan_core.rs（回退）
4. crates/saobing-core/src/cast/update.rs（回退）
5. crates/saobing-core/src/cast/refine.rs（回退）
6. crates/saobing-core/src/cast/card_relations.rs（回退×2）
7. crates/saobing-core/src/cast/relation_audit.rs（回退）
8. crates/saobing-core/src/cast/prompt_graph.rs（回退）
9. crates/saobing-core/src/cast/merge.rs（删 288 守卫测试＋新增 289 守卫测试）
10. v0.2 增量落点：cast.rs 常量整体改写；calls.rs 两常量；card_relations.rs CARD_REL_Q＋REL_FILL_Q（任务句、规则1）；scan_core.rs/update.rs/refine.rs/relation_audit.rs/prompt_graph.rs 各口 layer 句；merge.rs 两守卫测试断言更新；spec.md/design.md 随 revise 升版。
