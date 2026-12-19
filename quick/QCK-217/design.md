Change: QCK-217
Version: v0.1
Spec-Hash: c084947aac8867dbfb1e88deee40058d253f155a6a78c97eda53e2468983b7da

# QCK-217 · Design

## REQ-001 实现与验证
- `n02.rs`：新增 `novel_plan_allow_same_day` / `novel_plan_allow_same_day_set`，存 `novel.json.allow_same_day_start`（默认 false）；`novel_plan()` 输出该值；`novel_ui.rs` 增加 `plan_same_day_set` 操作；`index.html`/`app.js` 章节计划工具栏增加勾选项并保存。
- `n06/novel_extend_outline.rs`、`n06/novel_archive_path.rs`：已写内容后的首个计划章生成时注入时间规则（不勾选必须次日或更晚；勾选由模型决定）。
- `n21.rs`：计划时间线锚点、校验与批次提示对首个计划章增加最小故事日约束；未勾选时 `first_min_day=已写最后故事日+1`，锚点生成与独立审查均明确不得同日；勾选后不限制同日。
- 验证：`cargo test --offline --workspace` 通过；界面重启加载勾选项。

## REQ-002 实现与验证
- `n15.rs`：`novel_fact_audit` 增加 `prev_text`，提示增加物品件数/佩戴/持有状态核对和跨章连续事实规则，并附上一章结尾；`n14.rs` 写后事实复核传入上一章结尾节选。
- 验证：本地测试通过；规则由模型执行语义判断，不按代码关键词匹配。
