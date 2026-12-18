Change: QCK-153
Version: v0.1
Spec-Hash: c895301d1d7b9ae83e3b356a48242a9034eb28ee565a87bd348fcb28610a6a36

# QCK-153 Design

## 实现与验证
- `n06.rs`：新增 `NOVEL_REQUIREMENTS_FILE="必须遵守.md"`、`novel_requirements_read/save/block`；创建/导入/蓝图/记忆提示词/plan_from_blueprint/plan_extend/计划审查/续排/校准/细化卷均注入要求块。
- `n08.rs`：导入新增 requirements 参数并在切章后保存。
- `n14.rs`：写章入口把必须遵守要求并入 author_blk（草稿/改稿/事实复核/验收全程携带，防递归重复）。
- `lib.rs`/`app.js`：novel_detail 返回 requirements_txt；novel_sync 增加 requirements_read/write（空内容删除文件）；开新书/导入表单新增输入框；右键菜单新增「编辑必须遵守的要求…」编辑框。
- 验证：`cargo test --offline --workspace` 158 通过；OCR rule、node --check 通过；按用户要求未重启运行中实例。
