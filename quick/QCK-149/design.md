Change: QCK-149
Version: v0.1
Spec-Hash: 3dc843e785943d5166872ad905bcb204072af85971a3ad9a747806c54d655db0

# QCK-149 Design

## 实现与验证
- `n06.rs`/`n07.rs`：新增大书阈值（300 章）/窗口（80 章或 25000 字）；公开素材上限；`generate_plan_from_blueprint` 增加作者指定总章数并按大小书在提示词里给不同规划要求；`novel_create` 支持 `plan_total` 并在蓝图/计划强制对齐总章数与完结章。
- `n08.rs`：新增 `big_book_windows` 与 `novel_big_rolling_digest`（滚动底稿五段、逐窗口 checkpoint `_分段汇总进度.json`、续跑、最终 `_分段总览.md`）；重读检测大书时分段滚动并将底稿交给记忆卡/伏笔汇总，小书复用原 `material`。
- `lib.rs`/`app.js`：开新书表单新增计划总章数输入并传 `plan_total`，提示超过 300 章按大书分卷分段规划。
- 验证：`cargo test --offline --workspace` 158 通过；OCR rule、`node --check` 通过；本轮按要求未重启服务与界面。
