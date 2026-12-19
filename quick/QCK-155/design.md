Change: QCK-155
Version: v0.1
Spec-Hash: 532100223467168d920a844810d0d52f2ed5514280c0e84e83f58edbe52c2c0e

# QCK-155 Design

## 实现与验证
- `n06.rs`：计划生成提示词注入“作者覆盖保存的蓝图优先级高于旧记忆卡/旧故事线/旧计划”，要求关键阶段/章序/时间跨度/人物成长/结局逐条落实；`audit_plan_against_blueprint` 改为逐章全量对照蓝图+必须遵守要求+设定/人物状态的审查，改写全部偏差章节行；新增 `novel_plan_align_blueprint` 对未写章节计划行审查改写并用 `novel_plan_put_line` 写回。
- `lib.rs`/`index.html`/`app.js`：新增 `plan_align_blueprint` 任务与「按蓝图校准计划」按钮；保存续写蓝图后弹窗询问是否立即按新蓝图校准章节计划。
- 验证：`cargo test --offline --workspace` 158 通过；OCR rule、node --check 通过；未打断进行中任务。
