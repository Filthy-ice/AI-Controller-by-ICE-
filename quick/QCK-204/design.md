Change: QCK-204
Version: v0.1
Spec-Hash: db0a805b551f08180ab864ed81592ae4e4e17047dbbd8c2d7565b13b845b6a38

Change: QCK-204
Version: v0.1

# QCK-204 Design

## 实现与验证
- `n02.rs`：移除 `novel_task_parse` 标题/情绪/钩子截断及 `novel_task_line` 对事件/标题/情绪/钩子的 `.take` 截断和事件条数截断，内容原样保留。
- `n03.rs`：`_task_seed_name` 不再按标题上限切字；计划提示词改为每场约 12～20 字、最多 25 字并说明程序不会替模型截断。
- `n01.rs`、`novel_extend_outline.rs`：同步更新计划格式提示中的事件长度引导。
- 验证：`cargo test --offline --workspace` 181 通过、clippy 无阻断错误；构建重启服务与界面。
