Change: QCK-144
Version: v0.1
Spec-Hash: 59ef0bab4ff7fa9bfa60f9811a4c7228d01896642b62caceabff9a3f2cc21b00

# QCK-144 Design

## 实现与验证
- `crates/saobing-core/src/novel/n21.rs`：`novel_timeline_plan_sync_scope` 读取全书总章数、已写章节与详细计划行；详细计划行照旧逐章生成，缺详细行的未写章节用 `novel_plan_hint` 的分卷规划拼入待生成批次，并提示模型每章生成 1 条概略计划节点（不跳过）；`story_day_label` 改为所有天数统一输出「第X年 第Y天」并更新测试。
- `crates/saobing-app/app/app.js`：`tlDayLabel` 统一输出「第X年 第Y天」；时间线图顶部列头恢复 `第N章 · 故事日`。
- 验证：`cargo test --offline --workspace` 通过；OCR rule、构建通过；服务与界面重启，模型进程保持存活。
