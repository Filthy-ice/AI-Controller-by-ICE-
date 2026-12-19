Change: QCK-226
Version: v0.1
Spec-Hash: 9cf004241269f86ae671fc05fcb73223fee33daddec8eb6a8e03a902fc79ed8a

# QCK-226 · Design

## REQ-001 实现与验证
- `n14.rs`：`note_audit` 只拼 `note` 与 `novel_requirements_read`（本书硬性要求），不再把包含写前/草稿/验收问答的 `author_blk` 传给 `novel_req_set`；`author_blk` 仍用于写正文、改稿和事实复核。
- 验证：`cargo test --offline --workspace` 185 通过；重启服务与界面。
