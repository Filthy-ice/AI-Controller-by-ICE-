Change: QCK-124
Version: v0.1
Spec-Hash: 57fd0d5f61328e7d2ca94d4916045b8c73e0bbaa635ea6df43ead375e21a9d09

# QCK-124 Design

## 实现与验证
- `crates/saobing-core/src/novel/n21.rs`：带字段名行格式解析与旧格式兼容；场次/时段串栏纠正；字段校验与故事日单调校验，失败带原因与输出片段重试一次；`novel_timeline_plan_sync` 按未写章节计划批量生成 `[计划]` 节点并保留锁定节点；重建时保留未写章节的旧计划节点并在末尾同步计划时间线。
- `crates/saobing-core/src/novel/n08.rs`：重压记忆末尾同步计划时间线。
- `crates/saobing-app/src/lib.rs`：`with_plan_timeline` 接入 create/plan_extend/plan_calibrate/detail_volume/task_expand/task_split；新增 `timeline_plan` 后台任务。
- `crates/saobing-app/app/index.html`、`app.js`：时间线工具栏新增「按计划补齐时间线」。
- 验证：`cargo test --offline --workspace` 152 passed；构建、`node --check`、OCR rule 通过；服务与界面已重启。
