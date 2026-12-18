Change: QCK-137
Version: v0.1
Spec-Hash: ac45ce9b38cb64dfb6734fffa390062c019a1df80e673bab7992064650fca415

# QCK-137 Design

## 实现与验证
- `crates/saobing-core/src/novel/n21.rs`：推进天数换算提示补充十年/百年/千年/万年与年龄成长示例；`story_day_label` 格式为第X天/第X年 第Y天并接入注入块与节点行；补充单测。
- `crates/saobing-app/app/app.js`、`style.css`：时间线表/图/提示显示年月日格式；滚轮普通滚动改为横向滚动，Ctrl+滚轮保持缩放。
- 验证：`cargo test --offline --workspace` 157 passed；`node --check`、OCR rule、构建通过；服务与界面已重启。
