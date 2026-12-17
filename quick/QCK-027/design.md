Change: QCK-027
Version: v0.1
Spec-Hash: 716f3435efe1f2ff3586caa9084d4f5ab5a5f2405cabe764985199e099daaa82

# QCK-027 Design

## REQ-001 实现与验证
- `role_gender` 扩充：男加「先生」；女加「夫人」「女士」「姑娘」「媳妇」「女友」。
- `fix_aa_dir`：
  - 建 `sex_of(name)`：从 people_v 的 sex 字段按 name/aliases 查男/女。
  - 每行算 `ga = role_gender(ar).or(sex_of(a))`、`gb = role_gender(br).or(sex_of(b))`。
  - aa 词循环：原有「词在 a_set 不在 b_set」照旧进 back；否则若 `let Some(gt)=role_gender(t)` 且 `Some(gb)!=gt`：若 `ga.map(|g| g==gt).unwrap_or(true)` 则进 back（挂反），否则丢弃并记 notes（称呼性别两边对不上，摘掉）。
  - 既有 back 处理逻辑（挪到反向边或整条翻面/摘掉）不变。
- 单测：妻子(女)称丈夫(男)「太太」→ 整条翻成 丈夫->妻子 且 aa=太太；「老公」保留；两边都不符的摘掉。

## REQ-002 实现与验证
- `apply_cast_patch` 新增关系计算 aa 时：`let gb = role_gender(&br).or_else(|| sex_of...)`（可用 map 中 people 查 sex）；`if let Some(gt)=role_gender(&t) { if gb.map(|g| g!=gt).unwrap_or(false) { continue; } }`。
- 单测：新增夫妻关系里 甲称乙「太太」被过滤。

## REQ-003 实现与验证
- `cargo test --offline --workspace`。
