Change: QCK-147
Version: v0.1
Spec-Hash: fffc47a615df973dbbe7f7a93179bcf4feed36035114421faccb6d8f869534b7

# QCK-147 Design

## 实现与验证
- `n10.rs::novel_style_profile_propose`：max_tokens 从 1800 提高到 `MAX_OUT.min(6144)`；每轮检查 `finish == "length"`、`【当前文笔和文风】` 与 `【优化后的文笔和文风】` 段是否齐全；不合格带原因重试一次；两次都不完整则返回明确错误，不返回截断半成品。
- 验证：`cargo test --offline --workspace` 158 通过；OCR rule、构建通过；服务与界面重启，模型 PID 保持存活。
