Change: QCK-154
Version: v0.1
Spec-Hash: e3a680d8e7fe2213a8a20d8145c8f47326f47beca2441568836c9a1663d6b344

# QCK-154 Design

## 实现与验证
- `srv.rs`：新增 `svc_state_lock` 全局互斥；`start` 插入记录、就绪后更新均锁内重新读盘写；`stop` 先在锁内移除并保存记录再发信号等待退出，strata 检查也在锁内读取；`server_status` 锁内加载、清理保存锁内基于最新状态执行。
- 验证：`cargo test --offline --workspace` 158 通过；OCR rule 通过；未重启运行中实例。
