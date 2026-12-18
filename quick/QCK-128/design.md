Change: QCK-128
Version: v0.1
Spec-Hash: 895464b3e8741aa90114b0197d5f0be7482211bd70b94a31805c06d2dc671938

# QCK-128 Design

## 实现与验证
- `crates/saobing-core/src/novel/n21.rs`：`novel_timeline_plan_sync` 改为内部按范围过滤，新增 `novel_timeline_plan_sync_one`；按章刷新时参考更早章节计划节点确定起始故事日并保留其他节点/锁定节点。
- `crates/saobing-core/src/novel/n14.rs`：`sync_plan_with_answers` 保存计划行后若时间线文件存在，刷新该章计划时间线并记录日志。
- 验证：`cargo test --offline --workspace` 153 passed；`node --check`、OCR rule、构建通过；服务与界面已重启。
