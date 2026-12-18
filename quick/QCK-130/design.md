Change: QCK-130
Version: v0.1
Spec-Hash: 5d41e989a4fe64b62600c0d62c5663cdbf78bacbda84f55cbdf7d4c1c9700b41

# QCK-130 Design

## 实现与验证
- `crates/saobing-core/src/novel/n21.rs`：事件按 (chapter,scene,order,day,id) 叙事排序；支持 jump 状态解析、校验（允许跳回且之后从该日继续）、当前故事时间更新、提示词与 [时间跳转] 标记；补充叙事顺序与 jump 单测。
- `crates/saobing-app/app/app.js`、`style.css`：时间线排序按叙事顺序；图按章分列（无章按天）并标时间/故事日；表与图显示时间跳转徽章/样式。
- 验证：`cargo test --offline --workspace` 154 passed；`node --check`、OCR rule、构建通过；服务与界面已重启。
