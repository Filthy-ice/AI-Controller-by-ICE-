Change: QCK-189
Version: v0.1
Spec-Hash: 74d83ddfa4975fc88d20ced464bd7e95aba89a06ae15e0c3696e09e1064e4da9

Change: QCK-189
Version: v0.1

# QCK-189 Design

## 实现与验证
- `novel_archive_path.rs`：新增 `audit_blueprint_against_plan(name, draft, author_idea)`，使用独立系统提示，把作者原始续写规划/想法（参数优先，其次 meta `author_idea`，新书 meta `idea`）和 `必须遵守.md` 与蓝图草稿交给模型逐项核对并返回修正后的完整蓝图；失败/空规划时返回原草稿。
- 接入：`import_plan_judged_finished.rs` 在 `audit_blueprint_characters` 后、作者确认前调用；`novel_create.rs` 同样在人物校对后、作者确认前调用。
- 测试/验证：`cargo test --offline --workspace` 181 通过、clippy 无阻断错误；构建重启服务与界面。
