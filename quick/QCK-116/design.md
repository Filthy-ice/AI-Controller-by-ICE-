Change: QCK-116
Version: v0.1
Spec-Hash: 653f18dcf9e7399ee8eced82a6dbe9957a69369e195c6072ea35b2b818e2e9cf

# QCK-116 Design

## 实现与验证
- `crates/saobing-core/src/novel/n14.rs`：选项格式改为 `编号. 人物｜短口径1｜短口径2`；解析时校验人物名并从人物状态卡块名归一，过滤超过 30 字的口径，首轮不足 2 个时回喂重试；新增 `draft_answer_text` 与 `write_kept_draft_answers`，对勾选 `keep` 的口径调用 `novel_confirm_write` 写入人物状态卡。
- `crates/saobing-app/app/app.js`、`dialog.js`：选项默认选中第一个，增加「这一条顺手写进人物状态卡 · 人物名（只这一章用就别勾）」复选框；`draft_use`/`draft_revise` 回传 `{pick,text,keep}`。
- 验证：`cargo test --offline --workspace` 148 passed；本地模型合成问题实测输出短口径；构建、OCR、JS 语法检查通过；服务与界面重启完成。
