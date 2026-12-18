Change: QCK-125
Version: v0.1
Spec-Hash: e991736a2989858bd00f1d98eff77599623e8516c153ad0c1694ce4eac099fc3

# QCK-125 Design

## 实现与验证
- `crates/saobing-app/app/index.html`：时间线图与表格放入 `.tl-split`，左 `.tl-graph-pane` 右 `.tl-table-pane`。
- `crates/saobing-app/app/style.css`：两栏各 `flex:1 1 50%`；图区填满左栏，表格区内部滚动且 `min-width:560px`。
- 验证：`node --check`、OCR rule、构建通过；服务与界面已重启。
