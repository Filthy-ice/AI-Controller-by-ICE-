Change: QCK-148
Version: v0.1
Spec-Hash: 7b6121447a76862b23d8a9d307559163b4240bf318cd5c764c9987399eae9c09

# QCK-148 Design

## 实现与验证
- `n10.rs::novel_style_profile_propose`：拆为阶段1（当前文笔和文风 + 缺点）与阶段2（优化后的文笔和文风，输入阶段1结果与原文样本）；两次 `chat_semantic_auto` 预算均使用 `MAX_OUT`（8192）；每阶段检查 `finish=length` 与必需标题，不合格带原因重试一次，仍失败返回明确错误。
- 验证：`cargo test --offline --workspace` 通过；OCR rule、构建通过；服务与界面重启，模型 PID 保持存活。
