Change: QCK-170
Version: v0.1
Spec-Hash: de9ea63a47b285ebbf5d4d3d18391ee00936aa7455def8eaec426cfa5d03ddd8

# QCK-170 Design

## 实现与验证
- UI（app.js/style.css/index.html）：记忆卡/章节/计划行双击改走编辑入口；时间线表格展开后拖动 `#tl-table-toggle` 竖条调整 `--tl-graph-pct` 并保存 localStorage；时间线图卡片或表格行双击、或点「全」打开整行编辑 `formBox`；输入框加 `title` 悬停全文。
- 时间线（novel/n21.rs）：新增 `validate_node_times`、`timeline_review_time`（模型时间校验员，读取上一章结尾+本章正文，输出时间推进与六选一时段）；提取时缺时段/数字时段/跨夜未推进先请模型校验修正，校验仍不过才重试提取；正文>80字拒绝输出「无」；重建失败章节保留旧 actual 节点；失败写带时间戳日志。
- 验证：测试专用书 timeline_rebuild 6/6 章成功且各章 day/time 有效；`cargo test --offline --workspace` 173 通过；`node --check app.js` 通过；服务与界面已重启，8083/8089 保持运行。
