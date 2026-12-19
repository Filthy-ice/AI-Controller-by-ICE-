Change: QCK-177
Version: v0.1
Spec-Hash: 4205b36e70ef69445ac7b12336e38e14694fc1743950114363d8e94cc736dd1f

# QCK-177 Design

## 实现与验证
- `plan_state.rs`：`update_plan_temp_cards` 改为 `update_one_card` 逐卡调用（人物状态、前情摘要、故事线，其他仅已有内容时更新）；每卡单独 2 次重试、截断检测、标题剥离与空输出校验；任一关键卡失败返回 Err 且旧副本不变。
- `novel_extend_outline.rs`：分卷固化失败、当前批续排失败、临时卡更新失败写 `act-log`（带时间戳）。
- `import_plan_judged_finished.rs`：续写计划自动续排未完成时写活动日志，不再只在内存消息里。
- 验证：`cargo test --offline --workspace` 176 通过；`cargo clippy` 无阻断错误；服务与界面已重启，8083/8089 保持运行。
