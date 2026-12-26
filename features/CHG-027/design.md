Change: CHG-027
Version: v0.1
Spec-Hash: a5e3b8652d925d66c69c7ed6a7f2ea55a2c6b035b0f4a309528953e39745fad1

# CHG-027 设计（实施镜像 .qwen-progress/chg027-flow-top.md 已确认方案）

纯 UI 结构重组＋只读 RPC 换位：流程从书内子页签升为工坊顶层视图，Skill 弹框并入同页；n24 登记表、写口、数据零改动。

## REQ-001 实现与验证
前端（crates/saobing-app/app）：index.html #page-novel 顶部加 .nv-top-tabs 切换行（data-nvt="books|flow"，默认作品），#nv-list-view 之后、#nv-detail 之前插 #nv-flow-view（默认 hidden）＝上图面板（#flow-graph 舞台＋重置布局工具行整体移入）＋下 Skill 面板（#nv-skill-panel）纵向同页滚动，不左右分栏；
app.js setNvTopTab（高亮同步）＋selectNvTopView（显隐 list/flow，进 flow 时懒载 novel_pipeline＋renderFlowTab＋renderSkillPanel，nvDetailOpen 时详情一并隐藏、切回 books 还原）；进书详情仍从作品视图进（openBookDetail/backToBookList 同步切回 books），返回回作品视图。
验证：V-002（chg025 守卫 index.html 结构＋接线断言）。

## REQ-002 实现与验证
删旧入口：index.html 删 data-sub="flow" 子页签＋book 内 flow pane、删作品工具栏 data-nv="skills" 按钮；
app.js 删 BTN_META 'nv:skills'、onNvButton skills 分支、applySub flow 分支；openNovelSkills 弹框函数改写为 renderSkillPanel 内嵌渲染（类别表头/类别列/本地远程标签页/编辑/状态字数/路径全保留，pick 后回面板自动刷新）；loadNovel 在 flow 视图下不重刷作品/详情显隐。
验证：V-002（无 skills 按钮、无 openNovelSkills、功能要素断言）＋chg022 既有类别列断言不丢。

## REQ-003 实现与验证
后端（crates/saobing-app/src）：novel_ui.rs 加 pub(super) fn novel_pipeline() → novel::pipeline_view()（无参只读）；novel_detail 删 "pipeline" 字段；lib.rs dispatch 加 "novel_pipeline"（照 novel_detail 挂载口径）；n24.rs 零改动，novel_sync 白名单不加写口。
前端改调 novel_pipeline；loadNovelDetail 不再读 d.pipeline。
验证：V-001（cargo workspace 全绿，n24 五守卫不动）＋V-002（RPC 名断言）。

## REQ-004 实现与验证
flowPosKey 去参数改全局单键 'cg_pos_flow_global'（旧按书键不迁移自然失效）；mountFlowGraph posKey 与 onNvFlowAct reset removeItem 同步；渲染/拖动/缩放/重置机制不变。
验证：V-002（flowPosKey 单测＋removeItem(flowPosKey()) 接线断言）。

## REQ-005 实现与验证
会话进书记录 nvLastBook（openBookDetail 时写）；flowStepInfo「跳到操作入口」按钮无书时 disabled＋tip「需先进入一本书」三件套（dialog.js modal 按钮新增 b.disabled/b.tip 通用分支：disabled＋data-tip/title/aria-label）；「查看本步提示词」不依赖书直开 openPromptEditor；flowJumpEntry 有书则必要时 openBookDetail(nvLastBook) 等装载后定位＋flow-flash 高亮（重试轮询），列表级入口回列表定位。
验证：V-002（双入口接线＋dialog.js 三件套断言）。

## REQ-006 实现与验证
守卫：chg025-pipeline-view.test.mjs 改新结构断言（顶层切换/#nv-flow-view/书内无 flow/无 skills 按钮/全局记忆键/弹框双入口含无书禁用/RPC 名/Skill 内嵌/dialog disabled 三件套），保留 G1/G2 无内联 style/script、CSS 语义变量（CHG-027 新块插于 CHG-025 块之前，两块零硬编码色值）、逻辑只读断言；chg022-prompt-selfservice.test.mjs 注释同步内嵌面板口径（功能断言不丢）。
样式外置：style.css /* CHG-027 流程顶层视图样式 */ 语义变量块；index.html 零内联。
文案全脱敏（通用语言，无真实书名人名剧情）。
三套回归：node --test tests/*.test.mjs、cargo test --offline --workspace、cargo fmt --check --all。
验证：V-001/V-002/V-003。
