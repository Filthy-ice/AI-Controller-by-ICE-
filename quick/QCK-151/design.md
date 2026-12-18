Change: QCK-151
Version: v0.1
Spec-Hash: 8f2bcd7957339b425533702253f314f2564d24319cb5d55f27868f14b7b84b14

# QCK-151 Design

## 实现与验证
- `n21.rs::novel_timeline_plan_sync_scope`：计划时间线批次 max_tokens 从 2200 提高到 MAX_OUT；增加 finish=length 检测；重试次数 2→3。
- `n21.rs::novel_timeline_rebuild`：计划时间线补齐失败时不再吞掉 plan_msg，返回 false 并在消息/日志中写明“计划时间线没补完：原因”；已生成章节节点保留。
- 验证：`cargo test --offline --workspace` 158 通过；OCR rule 通过；当前有导入任务等待确认，未重启。
