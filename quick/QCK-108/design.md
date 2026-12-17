Change: QCK-108
Version: v0.1
Spec-Hash: 7a175d584bca45f81ef6c83792025710dc45e2e43405072ce3e2ad551ee83c85

# QCK-108 Design

## 实现与验证
- `crates/saobing-core/src/novel/n16.rs`：`novel_card_items(name,n)` 过滤时间线只保留旧章（无章号保留），物品/时间线条目使用旧章历史文案并加 `旧章历史` 标记；`novel_req_set` 传当前章号。
- `crates/saobing-core/src/novel/n15.rs`：`_audit_prompt` 对旧章历史条目用【约束·旧章历史】标记并明确本轮新时间/地点/场景不算违反；新增判定提示单测。
- `crates/saobing-core/src/novel/n18.rs`：写章其他事实块补充说明旧章记录不是本章场景要求。
- 验证：`cargo test --offline --workspace` 145 passed；OCR 已审；重新构建并重启服务（PID 3969755），界面未改未重启，模型 PID 1036589 保留。
