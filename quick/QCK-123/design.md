Change: QCK-123
Version: v0.1
Spec-Hash: 701988a6b3b5d3a5c954147a00156f35f55515a440d7e1b205f1a7d254d48aa4

# QCK-123 Design

## 实现与验证
- `crates/saobing-core/src/novel/n21.rs`：时间线 JSON 读写/归一化/current 推导、写章注入块、行格式模型提取、按章替换与整本重建、备份到 `回收站/修改前/时间线/`，带解析与回忆不倒退单测。
- `crates/saobing-core/src/novel/n14.rs`、`n13.rs`：写章与前情注入优先用 canonical 时间线（无数据才回退旧分镜时间线）。
- `crates/saobing-core/src/novel/n18.rs`、`n08.rs`：记忆更新后追加本章时间线提取；重压记忆先清空时间线逐章重建；导入完成追加时间线重建。
- `crates/saobing-core/src/novel/n06.rs`、`n03.rs`：排大纲延续与补任务单提示词注入当前时间线。
- `crates/saobing-app/src/lib.rs`：novel_detail 返回 timeline；支持 timeline_get/timeline_save；novel_job 增加 timeline_rebuild。
- `crates/saobing-app/app/index.html`、`app.js`、`style.css`：小说详情新增「时间线」子标签，表格可编辑+SVG 横向时间轴图，支持拖拽平移/Ctrl+滚轮缩放/加删/保存/刷新/重建。
- 验证：`cargo test --offline --workspace` 150 passed；`cargo build --offline --workspace`、`node --check`、OCR rule 通过；按用户要求未重启服务与界面。
