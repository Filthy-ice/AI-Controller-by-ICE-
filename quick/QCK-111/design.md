Change: QCK-111
Version: v0.1
Spec-Hash: 80bc6e4202e876bc4cb1759d1f1969f9cc71d3a17d1583fd3ed63d84990fee48

# QCK-111 Design

## 实现与验证
- `crates/saobing-app/src/lib.rs`：`WRITE_PROGRESS_PLAN` 增加 `draft_revise` 阶段，顺序为 prepare、draft、draft_revise、prose、check、memory、cast；缺失新阶段的旧权重文件走默认值，下一次实测后自动写回。
- `crates/saobing-core/src/novel/n14.rs`：草稿生成发 `draft`，按口径/问题改稿发 `draft_revise`，正文发 `prose`；准备阶段文案改为“正在准备第 N 章”，正文阶段文案改为“正在写正文”。
- 验证：OCR rule 已审；`cargo test --offline --workspace` 145 passed；`cargo build --offline --workspace` 通过；重启 `saobing-controller.service` 成功，模型进程未重启。
