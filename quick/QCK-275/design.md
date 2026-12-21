Change: QCK-275
Version: v0.2
Spec-Hash: 80e714a1914b8459234fdb2bb1af7b153c796cfcebe548201f7cf31d1a59e906

# QCK-275 · Design

## 实现方案
- 仓库：controller（`/home/zhanghaobing/骚冰控制器-rs`，branch main，基线 commit 3876e0e＋未提交工作树）。
- 纯 `crates/saobing-core/src/cast/` 8 个 Rust 文件 +68/−170（diff /tmp/qck275-s1b-diff.patch）；不改 Tauri RPC 契约、不改 app.js、不写任何书数据文件、无外部写。
- 全脱敏：设计描述只用「人物甲／人物乙／配偶层／亲子层」通用词。

## REQ-001 实现与验证
- `crates/saobing-core/src/cast/merge.rs`：删除 `sanitize_relation_gender` 内关系层互斥机械摘边整段——`layer_of`（配偶/父母子女/兄弟姐妹/祖孙/其他亲属五类词表归类）、`layers_conflict` 冲突矩阵、`pairs` 无序对聚合、`drop_conflict` 摘除集与「摘掉与 … 关系层互相排斥的 …」note（原 :340–:493 段，−154 行）；函数签名、返回结构与全部 16 处调用点不动。
- 保留机械守卫：性别/方向一致性与改名/对调（:335「摘掉关系 …（性别/角色对不上）」）、同 rel＋无序 pair 去重（:236/:255/:322 `seen_keys`）、aa 称呼方向守卫（:803/:864）。
- 验证：V-001（workspace 回归）、V-004（merge.rs 无 layers_conflict/drop_conflict/互斥 note 残留的否定式 grep）、V-007（并存断言测试过滤跑）。

## REQ-002 实现与验证
- 八处提示词并存改写：`scan_core.rs:141`（规则 7.1）、`refine.rs:191`（规则段）、`update.rs:24`（规则 7）、`relation_audit.rs:214`（规则 1）、`card_relations.rs:255/:258`（规则 2／4.1）、`prompt_graph.rs:608` RECONCILE_Q 并存条＋【补】「同层查重」条、`calls.rs:545/:546`（REL_CLOSURE_Q 规则 2／3）。
- 统一口径：同一对可多层并存（含亲缘与配偶/情人）；每层有原文/卡依据就保留；只删无依据或原文明确否定的层；不得用现实常识/伦理/亲属逻辑否定原文明写的层；揭示新身份可更新/补齐但不得据此删其他有依据层；去重口径「同层不重复」。
- v0.2 取代说明：本条「多层并存」口径已被 QCK-277 v0.2 第一关系优先（血亲/非血亲区分）取代，旧并存关键句字面删除，六入口改「按末尾的统一口径执行」指针指向 `REL_PRIMARY_RULES`；仍有效部分是「不留互斥/单边字面、取舍交模型」。
- 验证：V-001、V-005（v0.2 改核：旧并存字面全 cast 目录清零＋六入口统一口径指针在位）、V-006（现守卫测试 `第一关系优先口径注入与旧并存字面清零` 过滤跑）。

## REQ-003 实现与验证
- `merge.rs:903` `sanitizer_drops_mutually_exclusive_relation_layers` 改写为并存断言（v0.2 现名 `sanitizer_is_mechanical_and_never_judges_relation_layers`）：同一对夫妻层＋亲子层两条边全保留、`assert!(notes.is_empty())`。
- `merge.rs:985` 措辞守卫测试（v0.2 现名 `第一关系优先口径注入与旧并存字面清零`）：「互相排斥/无法并存/每对最多一条/只留一条关系边/只建一条边」与旧并存关键句禁字面在受控文件集清零（拼接构造防守卫自命中）；REL_PRIMARY_RULES 六入口各恰好一次。
- `merge.rs:920` 性别/方向摘边与改名反向用例原样保留。
- 验证：V-001、V-006、V-007（v0.2 按现测试名过滤跑）。

## REQ-004 实现与验证
- 豁免：`crates/saobing-core/src/novel/n13.rs:1245` 与 `crates/saobing-core/src/novel/n14/draft.rs:512` 的「互相排斥」是选择题选项/修改口径互斥语义，与人物关系链路无关，本单不改、不纳入受控文件集。
- 存量数据：本单 diff 不含任何书数据文件；被误删的亲缘边由软件自身人物表完善/对账入口按原文重建（真机业务验收，见验证层次）。
- 验证：V-001、V-008（豁免字面仍在位 grep 计数）。

## REQ-005 实现与验证
- `cargo fmt --all -- --check` 通过（空输出 exit 0）；`cargo test --workspace` saobing-core 360 passed／0 failed、saobing-app 7 passed／0 failed；`cargo build -p saobing-app` 成功；其他 Quick 守卫不受影响。
- 验证：V-001、V-002、V-003。

## 影响与回滚
- 涉及仓库：controller 仅 8 个 saobing-core cast 文件。无盘上 schema 变化、无数据迁移。
- 行为面：落盘边数可能变多（有依据的多层不再被机械压掉）；无依据矛盾层改由模型审核与人工编辑纠正（spec 已知取舍）。
- 回滚：`git checkout -- crates/saobing-core/src/cast/{merge,scan_core,refine,update,relation_audit,card_relations,prompt_graph,calls}.rs` 回基线 3876e0e 工作树。

## 验证层次
- 本地：`cargo test --workspace`（V-001）、`cargo fmt --all -- --check`（V-002）、`cargo build -p saobing-app`（V-003）、结构守卫 grep（V-004、V-005、V-008）、过滤测试子集（V-006、V-007）。
- 运行态：真机对受影响书重跑完善/对账（亲缘边按原文重建；多层取舍按 QCK-277 v0.2 血亲/非血亲口径）——待用户业务验收，本单停在 VERIFIED 不 accept。
- 记录：check 输出落 `quick/QCK-275/evidence/`；既有日志 /tmp/qck275-s1b-test.log、/tmp/qck275-s1b-build.log、/tmp/qck275-s1b-fmt.log、diff /tmp/qck275-s1b-diff.patch。
