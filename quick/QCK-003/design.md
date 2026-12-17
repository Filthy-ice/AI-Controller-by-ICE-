Change: QCK-003
Version: v0.1
Spec-Hash: 7358fd949f6e93d886c7318dbf2010d5cfb24db9db87e1d3af42bd6d17880058

# QCK-003 Design

## REQ-001 实现与验证
- `crates/saobing-core/src/novel/n10.rs` `novel_state_upgrade`：判定提示词改为“下面这条人物状态描述的是已经发生过/正在发生的状态，还是尚未发生的计划、约定或未来情节？只回答「已发生」或「未发生」。【描述】…”；max_tokens 8→16；解析 `starts_with("未发生") → [未开始]`，否则 `[进行中]`。
- 验证：`cargo test --offline --workspace` + 对已导入书重跑 `state_format`（从 `.状态卡原始.md` 重读），3 条状态应标 `[进行中]` 而非全 `[未开始]`。

## REQ-002 实现与验证
- 仅改该提示词与解析；`cargo test --offline --workspace` 回归。
