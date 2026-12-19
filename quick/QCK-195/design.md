Change: QCK-195
Version: v0.1
Spec-Hash: f6c0244581367a303965bf37e671b80429b13d62631a16d8360a8698725164af

Change: QCK-195
Version: v0.1

# QCK-195 Design

## 实现与验证
- `app.js`：`formBox` 新增 `plan_idea` 字段，渲染双模式 UI（直接写想法 / 按卷填写），按卷模式默认一行可增删并隐藏提交 `mf_idea`；开新书与导入均改用该字段。
- `dialog.js`：新增内置 `plan_idea` 脚本，负责模式切换、按卷行增删、自动前缀与序号更新、序列化为「续写第X卷（第A-B章）：内容」/「新书第X卷…」。
- `style.css`：补充双模式与卷行样式。
- `plan_volume.rs`：新增 `normalize_author_volumes_by_model`，把自由文本/无章号卷行整理成 JSON 分卷（起/止/内容），校验连续覆盖 floor_no+1..total 后采用；`ensure_volumes_in_block` 优先采用。
- `novel_create.rs`：新书元信息提前保存，保证分卷解析能读到作者规划。
- 验证：`cargo test --offline --workspace` 183 通过、clippy 无阻断错误；`node --check` 校验前端 JS；构建并重启服务与界面。
