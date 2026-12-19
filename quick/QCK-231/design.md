Change: QCK-231
Version: v0.1
Spec-Hash: 64f1a55912a63b899f09a660a4ba19f5da4e7fc2d24e271829d5926fb5615eee

# QCK-231 · Design

## REQ-001 实现与验证
- `n16/novel_req_hard.rs`：新增 `state_people_in_scope`、`cast_person_in_scope`、`scope_has_any`，用当前章计划行+本章要求+本章正文作为 scope，过滤 `人物状态.md` 人物并支持人物表别名匹配；`novel_card_items` 增加 `scope_text` 参数，仅在本章涉及人物或亲属关系词时附带人物/关系通用约束，`cast_kin_dangling` 只保留与本章亲属词相关的提醒，通用跨章连续性约束保留。
- `n16/novel_req_hard.rs`：`novel_req_set` 增加 `body` 参数，把当前章计划行、要求和正文拼成 scope 后传入 `novel_card_items`。
- `n14.rs`、`n17/novel_revise_chapter.rs`、`n17/novel_clean_then_append.rs`：验收调用点传入当前章 `body`。
- 单测：新增脱敏单测验证未出场人物被过滤、本章出现人物保留、别名匹配生效。
- 验证：`cargo fmt --all`、`cargo test --offline --workspace` 187 通过、`cargo build --offline --workspace` 通过；重启控制器服务与界面。
