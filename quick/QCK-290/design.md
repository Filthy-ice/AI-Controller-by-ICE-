Change: QCK-290
Version: v0.1
Spec-Hash: 3052607c7b06e3423dffa52e6cf4fac0c1b70471af79072f9744a0af28dc4b49

# QCK-290 设计：第一层只报一条＋种类互斥坐实豁免注入口径

## 实现方案
仓库 controller（main@e8fdace）。纯提示词字面追加＋静态守卫扩展，无运行时逻辑变化。S1/S2 逐字字面以 spec REQ-001 为准，全部落点只追加不替换。

## REQ-001 实现与验证
cast.rs:62 REL_PRIMARY_RULES 常量体内：找到种类互斥句末「也不得把与第一层同种的关系换方向重复建边。」，其后紧接 S2；再在常理互斥句「两种关系能否在同一对人物身上同时成立」之前插入 S1。其余字面逐字不动（QCK-279 保留句、QCK-289 v0.2 既有句均原样）。六注入口（scan_core/update/refine/card_relations/relation_audit/prompt_graph 各 push_str(&format!("\n{REL_PRIMARY_RULES}"))）随常量自动带上，不改注入行。
验证：V-002 静态守卫断言 S1/S2 在 REL_PRIMARY_RULES 在位；V-003 证 QCK-279 字句逐字保留。

## REQ-002 实现与验证
- calls.rs REL_CLOSURE_Q 规则2：种类句末「也不得把与第一层同种的关系换方向重复补。」后紧接 S2，随后接 S1，再接原「两种关系能否同时成立按正常人的常识判断…」。
- calls.rs REL_VERIFY_Q 规则行：「不要改关系，不要新增关系。」后插入 S1（该口无种类句，不插 S2）。
- card_relations.rs CARD_REL_Q 规则2 末（「玩笑昵称不算关系成立、不建第二层。」后）插入 S1；REL_FILL_Q 规则1 末（「…不要因为同住/同姓/一起吃饭就补关系。」后）插入 S1。两口无种类句，不插 S2。
- 各口依据逐字抄写、防中间人推导、方向/性别核对等防误规则不动。
验证：V-002 逐常量断言 S1 在位、REL_CLOSURE_Q 含 S2。

## REQ-003 实现与验证
merge.rs 测试「第二层种类互斥口径注入全部关系口」内新增：以 const 字面定义 S1/S2（与 spec 逐字一致），断言 REL_PRIMARY_RULES 含 S1、S2；REL_CLOSURE_Q/REL_VERIFY_Q/CARD_REL_Q/REL_FILL_Q（pub(super)，测试模块经 crate::cast:: 全路径直引常量本体）各含 S1；REL_CLOSURE_Q 含 S2。既有断言（QCK-279 短语表、切片禁字面、六文件注入恰好一次、calls 常理≥2、旧判据清零）全部不动；QCK-279 守卫一字不改（S1/S2 不含其禁字面清单任何拼接目标，且守卫切片起点「同一对人物已有第一层血亲/明面关系时」在其注入点之前，新句随之进入切片内核验——S1/S2 无「夫妻/父女/姐弟/兄妹/原文明写」字面，通过）。测试内数据全脱敏。
验证：V-002。

## REQ-004 实现与验证
纯提示词与测试改动；不动 norm_layer/union/merge 机械路径、不加按关系词组合的机械闸、不动 age.rs。
验证：V-001 cargo test --offline --workspace 0 失败（日志 /tmp/qck290-tests.log；flake 重试≤2）、V-004 cargo fmt --all --check、V-005 cargo build --offline -p saobing-app -p saobing-core -p saobing-cli（日志 /tmp/qck290-build.log）。

## 影响与回滚
影响文件：cast.rs、cast/calls.rs、cast/card_relations.rs、cast/merge.rs 共 4 个；仅提示词字符串与测试断言追加。回滚：git checkout 该 4 文件即恢复（本单不 commit）。

## 落点清单（文件:行号，实施以当前源码为准）
1. crates/saobing-core/src/cast.rs:62（常量追加 S2＋S1）
2. crates/saobing-core/src/cast/calls.rs:546（REL_CLOSURE_Q 种类句后 S2＋S1）
3. crates/saobing-core/src/cast/calls.rs:555（REL_VERIFY_Q 规则行 S1）
4. crates/saobing-core/src/cast/card_relations.rs:255（CARD_REL_Q 规则2 末 S1）
5. crates/saobing-core/src/cast/card_relations.rs:499（REL_FILL_Q 规则1 末 S1）
6. crates/saobing-core/src/cast/merge.rs（QCK-289 守卫扩展断言）

## 验证层次
本地静态守卫＋全量回归＋fmt＋build；无外部契约、无沙箱、无生产观察。真机业务验收待后续单/用户观察，不在本单。
