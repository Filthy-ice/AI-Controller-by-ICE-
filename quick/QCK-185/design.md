Change: QCK-185
Version: v0.1
Spec-Hash: 3f5d6a78ab0f47d1c7bd7398663bb4cc4447325a899b26aa7412906e75df9cc0

Change: QCK-185
Version: v0.1

# QCK-185 Design

## 实现与验证
- `cast/book.rs`：`novel_cast_load` 补入状态卡性别后在内存执行 `sanitize_relation_gender`。
- `cast/prompt_graph.rs`：`novel_cast_block` 读取补性别后先兜底；`cast_prompt_block` 构建关系提示时按人物性别与方向过滤不符合 `relation_gender_ok` 的边。
- `cast/reconcile.rs`：`novel_cast_cleanup` 顺序改为 `fill_sex_from_card → fill_profile_from_card → fix_kinds_gender → fill_card_relations → 关系修正收口 → sanitize`。
- `cast.rs`：`rel_expected_sexes` 不再把代码按广义公婆-儿媳使用的 `婆媳` 限定女女，避免误伤推导/已有边。
- 验证：`cargo test --offline --workspace` 180 通过、`cargo clippy` 无阻断错误；构建重启服务与界面。
