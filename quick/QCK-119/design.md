Change: QCK-119
Version: v0.1
Spec-Hash: bda7abc457590b5d92782f4c071a9549bc10506dd4946344c86447646328531e

# QCK-119 Design

## 实现与验证
- `crates/saobing-app/app/app.js`：`eng/nv/st/wiz-job-fill` 按 `!busy && last.ok === false` 切换 `fail` 类。
- `crates/saobing-app/app/style.css`：新增 `.bar > i.fail` 红色渐变与浅色主题配色。
- 验证：`cargo test --offline --workspace` 148 passed；`node --check`、OCR rule、构建通过；服务与界面重启完成。
