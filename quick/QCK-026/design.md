Change: QCK-026
Version: v0.1
Spec-Hash: 9c29b342a690fe2fdd86bd7e23533f5a083d2429fdb5c2055e6e7da71b69c45d

# QCK-026 Design

## REQ-001 实现与验证
- `cast.rs novel_cast_block`：`let mut cast = load(...)` 后 `fill_sex(&mut cast, state)` 再 `cast_prompt_block`；`cast_prompt_block` 的 plines 在姓名/年龄/身份间加 `｜性别：{sex}`（非空才写）。

## REQ-002 实现与验证
- `cast.rs novel_cast_update`：把 `card_txt` 读取提前到 base 加载后，`base = fill_sex_from_card(&base,&card_txt)`（旧表未落盘时补上再进 `_cast_people_ctx`）；删除后面重复的 `let card_txt` 行。

## REQ-003 实现与验证
- `n08.rs _with_cast_in_import`：`style_cast_scan` 成功后 `novel_cast_load`（含 fill_sex）→ `cast::save(&style_root(), &a, &c)` 落盘；失败忽略。
- 验证：`cargo test --offline --workspace` + 实机；单测覆盖 fill_sex_from_card 已有；可用测试专用书跑一遍更新。
