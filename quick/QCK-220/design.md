Change: QCK-220
Version: v0.1
Spec-Hash: 80a536e5b25968d354116fff05c9fb464167c63a0693dc7be402d265fcfd027c

# QCK-220 · Design

## REQ-001 实现与验证
- `n14/draft.rs`：`DRAFT_CHECK_SYS` 和 `check_chapter_draft` 提示改为“明确错误不能漏报、不硬找”：逐项核对本章事件/情绪/钩子遗漏、重复、提前、矛盾、违反本章计划或口径、缺过场/凭空换场/对白对象切换；只按本章计划核对；无明确问题才输出「无」。
- 验证：`cargo test --offline --workspace` 通过。

## REQ-002 实现与验证
- 复核现有 `app.js` 草稿弹框：round 0 展示草稿+问题+候选口径，round 1 展示草稿+剩余问题+「按最优方式改完并写正文」；后端 round>=1 修改后直接 `break cur` 进入正文；无需再改代码，通过本次提示修复使首次检查能进入该流程。
