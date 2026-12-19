Change: QCK-218
Version: v0.1
Spec-Hash: 1b5e68d2c158d2135433506419cd1c757b827a5de46ad3800aa251adea54d900

# QCK-218 · Design

## REQ-001 实现与验证
- `index.html`/`app.js`：移除章节计划工具栏勾选项与列表绑定；导入小说表单新增 `allow_same_day` 勾选项并随 `novel_job` 参数传递。
- `novel_ui.rs` / `with_cast_in_import.rs`：`novel_import` 接收 `allow_same_day` 并写入 `novel.json.allow_same_day_start`，规划阶段直接读取该值。
- 验证：`cargo test --offline --workspace` 通过。

## REQ-002 实现与验证
- `index.html`：计划文本查看按钮改为 `ibtn ibtn-sm` SVG 图标按钮并加 `data-tip`/`title`/`aria-label`。
- `style.css`：`.panel-head` 允许收缩，`h2` 固定不换行，右侧 `.hint` 占据剩余宽度并省略。
- 验证：`node --check` 与本地构建通过；重启界面。
