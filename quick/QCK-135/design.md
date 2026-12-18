Change: QCK-135
Version: v0.1
Spec-Hash: 5f1e557047b42b110a42d8b6ba1f63a0011c51bcf36e0a2dbb72731b4842d09f

# QCK-135 Design

## 实现与验证
- `crates/saobing-app/app/index.html`：`.tl-split` 增加 `#tl-table-toggle` 把手；默认 `table-collapsed`。
- `crates/saobing-app/app/app.js`：`nvTlTableOpen` 默认收起并记忆 localStorage；图卡片文字缩短到安全字符数并加 SVG clipPath 裁剪；`#tl-graph` 支持切换展开状态。
- `crates/saobing-app/app/style.css`：收起时隐藏右栏、图占满；把手窄条右缘样式。
- 验证：`cargo build --offline --workspace`、`node --check`、OCR rule 通过；服务与界面已重启。
