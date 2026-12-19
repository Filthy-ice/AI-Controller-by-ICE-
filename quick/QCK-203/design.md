Change: QCK-203
Version: v0.1
Spec-Hash: 49783d9a941d8066204b8137c0c27edb353d9e2718626d592ec3a4342b8f359c

Change: QCK-203
Version: v0.1

# QCK-203 Design

## 实现与验证
- `n02.rs`：`NOVEL_TASK_EVENT_CHARS` 30→300、`NOVEL_PLAN_TITLE_MAX` 20→60、钩子 40→120，避免计划行规范化时截断事件/标题/钩子。
- `plan_audit.rs`：`plan_line_title`/`ensure_plan_title`；`is_plan_fix_line` 要求非空且非占位章名；全计划时间线复核扫描缺章名章节并在提示中列出要求模型补标题；改写保留原标题兜底。
- `import_plan_judged_finished.rs`：`generate_plan_from_blueprint` 失败后自动调用 `novel_extend_outline_stop` 分批续排重试并记录；成功后把计划结果加入导入消息。
- 验证：`cargo test --offline --workspace` 181 通过、clippy 无阻断错误；构建重启服务；对当前书校准后缺章名两章已补标题。
