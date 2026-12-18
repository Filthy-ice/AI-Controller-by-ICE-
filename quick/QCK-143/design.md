Change: QCK-143
Version: v0.1
Spec-Hash: 38c07aebb1b9a936bdbc8b54a3f507d3c97f3d974d714d5a2e13362c929cf9a6

# QCK-143 Design

## 实现与验证
- `crates/saobing-core/src/novel/n21.rs`：恢复通用时长规则+具体校准示例（孕育≈280天、满月30、周岁365、2岁到10岁=8×365、闭关/周期状态按正文时长），明确 `时间推进` 只算上一节点到本章开头并要求第二行输出 `时间依据`；`parse_timeline_advance` 兼容可选“约/大约/近”与 月/年/周/天 单位换算；补对应单元测试。
- `crates/saobing-app/app/app.js`：`renderTimelineGraph` 列头主标题只显示 `tlDayLabel` 故事日，章节号放列头 `<title>` 悬停提示及卡片头部。
- 验证：`cargo test --offline --workspace` 通过；OCR rule、构建通过；服务与界面重启，模型进程保持存活。
