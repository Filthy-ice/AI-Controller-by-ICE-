Change: QCK-072
Version: v0.1
Spec-Hash: e2ffd4e1f5be983d9a84a1561b125d703f1c074c940cf341648f62284a06e6b0

# QCK-072 Design

## 实现与验证
- `crates/saobing-core/src/novel/n14.rs`：在整章润色前、补收尾/钩子前、事实复核前、验收前、修订选项生成后、按口径递归重写前加入 `stop()` 检查，取消即返回「已中断，本章没有保存」。
- 运行时：停止写第 6 章的远程循环并重启服务/界面；任务状态恢复空闲，测试书仍 5 章；模型 PID 1036589 未重启。
- 验证：`cargo test --offline --workspace` 132 项通过。
