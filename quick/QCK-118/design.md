Change: QCK-118
Version: v0.1
Spec-Hash: 1b9eba99ef3bd98a1055780571a78fd7f742be7527fd7f12cce22eefdca3a0a8

# QCK-118 Design

## 实现与验证
- `crates/saobing-app/app/app.js`：`canRevise = hasProbs && Number(pl.round || 0) < 2`；达到两轮修改上限后选项控件不渲染，问题仅作文字提示，主按钮切为「确认草稿，写正文」（`draft_use`）；未达上限时主按钮仍为「按我选的改一遍草稿」。
- 验证：`cargo test --offline --workspace` 148 passed；`node --check`、OCR rule、构建通过；服务与界面重启完成。
