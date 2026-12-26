Change: CHG-025
Version: v0.1
Spec-Hash: 6869218a8333ddb6bbb504d0d79dd7fe22e557682ef7e4e66e2609791d9ccbb0

# CHG-025 设计（实施镜像 .qwen-progress/chg025-pipeline-view.md 设计成稿）

后端纯只读投影＋前端复用 CHG-021 关系图机制渲染固定流程；无 per-book 文件、无写口、无作业。

## REQ-001 实现与验证
core n24（crates/saobing-core/src/novel/n24.rs）：PipelineNode 结构＋PIPELINE 常量登记表（8 节点：开书·导入→人物核对→记忆卡→大纲·蓝图→章节计划→写章→审阅·验收→保存点·收官，链式 7 依赖）；
FLOW_SUBS/FLOW_ACTS 前端入口白名单常量；pipeline_view() 输出 {version,nodes,edges}（edges 由 deps 派生，两次调用逐字节一致）。
novel.rs 挂载 n24（镜像 n23）；novel_ui.rs novel_detail 加 "pipeline": novel::pipeline_view()（镜像 "power"）；不加 novel_sync 写口、不加 job。
验证：V-001（Rust 内五支：id 唯一＋deps 存在、拓扑无环、prompt_ids 全在 PROMPTS 登记且无孤儿、entry 双白名单、节点/边黄金计数 8/7 与只读纯投影）。

## REQ-002 实现与验证
前端（crates/saobing-app/app）：index.html nv 子页签加 data-sub="flow"（实力之后）＋pane #flow-graph 舞台＋工具行（重置布局按钮＋hint）；
app.js BEGIN/END-CHG025-LOGIC 纯函数：flowMermaid（登记表→castGraphSvg 可解析 flowchart 源）、flowPosKey（cg_pos_书_flow）、flowPosMerge/flowEdgeGeom/flowGrow（镜像 dialog.js CHG-021 同名函数）；
renderFlowTab 复用 castGraphSvg 渲染；mountFlowGraph 复刻节点拖动＋连线跟随＋画布扩张＋平移缩放＋按书 localStorage 记忆（镜像 graph_view mount，去聚焦/钻取）；onNvFlowAct reset 清该键重渲染。
执行顺序/依赖无任何编辑 UI、无保存调用。
验证：V-002（node 守卫纯函数＋接线＋只读断言）。

## REQ-003 实现与验证
flowStepInfo 弹框（modal 独立窗，按钮 value 携带 flow_act）：desc＋序号/前置依赖名＋挂接提示词名（novel_prompt_list 缓存，本地版优先）；
「跳到操作入口」value={goto,sub,act} → flowJumpEntry：定位按钮所在容器（详情/列表），applySub 或 backToBookList，scrollIntoView＋flow-flash 高亮，归档禁用沿用 applyNvArchiveLock 既有口径（只读视图不在其选择器清单）；
逐条「查看提示词」value={prompt,id} → flowPickPromptItem 取条目 → openPromptEditor（支柱 A 编辑器）。链接 id 与 PROMPTS 登记一致（Rust 守卫兜底）。
验证：V-002（弹框双入口接线守卫）＋Rust entry/prompt_ids 白名单（V-001）。

## REQ-004 实现与验证
BTN_META 加 'nvflow:reset'（revert 图标，避开 fill/refresh/plan_calibrate 同形陷阱）；applyIconButtons 选择器与键数组加 nvflow；
弹框内入口按钮 iconSvg（external/view）＋modal 标题栏关闭；子页签/确认取消按全局豁免口径不图标化。
样式外置：style.css 末尾 /* CHG-025 流程视图样式 */ 块，#flow-* 全语义变量零硬编码颜色；index.html 零内联 style/无 src script。
验证：V-002（CSS 块＋G1/G2 同口径守卫）＋V-003（fmt）。

## REQ-005 实现与验证
Rust：n24.rs 内五支守卫（见 REQ-001）；node：app/tests/chg025-pipeline-view.test.mjs（纯函数九类断言＋源码守卫：子页签/pane/顺序、无内联 style、CSS 语义变量、applySub/loadNovelDetail/换书重置、重置接线、弹框双入口、BTN_META+applyIconButtons、拖拽存储复用、逻辑只读无写口无作业、归档口径）。
三套回归：node --test tests/*.test.mjs（130 基线＋新增全绿）、cargo test --offline --workspace、cargo fmt --check --all 零漂移。
验证：V-001/V-002/V-003。

## REQ-006 实现与验证
PIPELINE 节点 name/desc 与入口文案全通用语言（新建/导入、核对人物表势力物品、任务单、正文注入等），无真实书名人名剧情例子；
node 测试夹具只用 人物甲/势力甲/测试书甲；提示词条目按 PROMPTS 登记 id 引用，默认模板脱敏由 CHG-022/024/026 既有守卫覆盖。
验证：V-001（登记表文本断言非空＋结构）＋V-002（夹具脱敏与无写口）。
