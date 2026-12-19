Change: QCK-205
Version: v0.1
Spec-Hash: a60c37b082fb17883c5b8ee5398dfbdd2b6a52291fe6c05bc1043fa4dc5cec32

# QCK-205 · Design

## 实现方案
- 界面：`crates/saobing-app/app/app.js` 在时间线图中用排序后的同一索引生成 `seqOf`，卡片显示 `#序号` 并加入 `data-tlseq` 与提示；右侧表格新增序号列（`data-tlseq`），表头 `index.html` 增加序号列，空态 `colspan` 从 10 改为 11；`style.css` 增加卡片序号和表格序号样式并修正列选择器。
- 时间线：`crates/saobing-core/src/novel/n21.rs` 在计划时间线同步前调用模型读取续写蓝图、已有时间线末端和未写章节计划，生成逐章故事日锚点，并用独立审查调用核对蓝图总时间跨度、人物年龄、关键阶段和章节停滞/压缩；锚点校验覆盖全部待排章节、不得早于基准日、不得倒退、不得越过后续已排上限；计划节点校验要求每章第一场严格等于锚点、章内不越过下一章锚点。若蓝图存在，批量生成计划时间线的提示也注入蓝图并强调总时间跨度；锚点生成失败时保留原有分批生成路径，不阻断导入/重建。

## REQ-001 实现与验证
- `tlSortEvents` 后列表索引即序号；图渲染和表渲染使用同一排序列表，删除/重排后重新渲染自动重排序号；双击编辑仍按节点 id/行索引工作。
- 验证：离线测试通过；界面由重启后的 GUI 加载新静态资源。

## REQ-002 实现与验证
- `plan_timeline_anchors`：模型生成 `章=数字｜故事日=第X天｜时间依据=…` 锚点，独立调用审查后采用；`parse_plan_anchor_lines`/`validate_plan_anchors` 机械校验覆盖与单调性；`validate_plan_nodes_with_anchors` 机械校验节点落入锚点。新增单元测试覆盖解析、缺失、倒退、越界、锚点匹配与越过下一章。
- 验证：`cargo test --offline --workspace` 全部通过；clippy 无新增阻断错误；构建并重启服务与界面，保留模型端口。

## 影响与回滚
- 涉及 `app.js`、`index.html`、`style.css`、`n21.rs`；不改变时间线文件结构，仅新增可选 `data-tlseq` DOM 属性与计划节点日期。回滚按上述文件还原即可。

## 验证层次
- 本地单测与编译检查；界面静态资源构建加载；真实模型调用由重启后的软件按用户操作触发，不读取或打印用户内容。
