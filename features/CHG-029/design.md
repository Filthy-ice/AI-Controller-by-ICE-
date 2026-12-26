Change: CHG-029
Version: v0.1
Spec-Hash: e32219d57263675f569d292f306251399a989cb179dfd2df26292a1998a32124

Change: CHG-029
Version: v0.1

# CHG-029 设计（实施镜像 .qwen-progress/chg029-skill-top.md 已确认方案）

纯前端结构重组：Skill 面板从流程页下半升为第三顶层视图 #nv-skill-view 全页承载，与旧弹框（78bad75 openNovelSkills）功能逐项对齐；核心零改动、不跑 cargo。

## REQ-001 实现与验证
index.html #page-novel .nv-top-tabs 扩第三钮 data-nvt="skill"「Skill与提示词」；
app.js setNvTopTab 三态归一（flow/skill/books），selectNvTopView 重写为三视图互斥显隐（先全隐 #nv-list-view/#nv-flow-view/#nv-skill-view，flow→懒载 novel_pipeline＋renderFlowTab；skill→renderSkillPanel；books→按 nvDetailOpen 还原详情或列表），默认作品；
openBookDetail 进详情同步隐藏 #nv-skill-view；loadNovel 守卫由 nvTopView === 'flow' 放宽为 !== 'books'。
验证：V-001（chg025 守卫三钮＋互斥接线＋顺序断言）。

## REQ-002 实现与验证
index.html 新增 #nv-skill-view（默认 hidden，位于 #nv-flow-view 之后、#nv-detail 之前）承载「Skill 与提示词」panel（#nv-skill-note＋#nv-skill-panel 整体从 #nv-flow-view 移出）；流程视图只留图舞台＋重置布局工具行；
style.css CHG-027 块内加 #nv-skill-view 与其 .panel flex 规则（全语义变量），.table-wrap 既有 max-height/overflow 口径保留（小窗可见＝互斥显隐天然全页高）。
验证：V-001（chg025 flow 区段无面板＋chg022 面板挂载位断言＋CSS 块断言）。

## REQ-003 实现与验证
对齐审计（/tmp/chg029-parity.md）：面板表格内容与旧弹框逐列同源（说明段/双 tab＋未调试/6 列表/编辑分流/编辑后回刷/注入预览/恢复默认全在），实缺＝入口可达性与小窗可见性（REQ-001/002 结构修复）＋dialog.js skill_pick 死分支；
dialog.js 删 script 分支 skill_pick（无调用方），collect kind skill_edit 保留（editSkillFile 在用）；renderSkillPanel 失败文案改顶层视图口径。
验证：V-001（chg022 对齐项断言＋chg025 skill_pick 删净/skill_edit 存活断言）＋V-002（对齐清单逐项核，落 /tmp/chg029-parity.md）。

## REQ-004 实现与验证
节点弹框「查看本步提示词」不动（openFlowPrompt 直开 openPromptEditor，口径同 CHG-027）；面板行编辑按钮 data-tip/title/aria-label 三件套 markup 原样保留；不新增跳视图入口。
验证：V-001（chg025 既有双入口断言不丢）。

## REQ-005 实现与验证
守卫：chg025-pipeline-view.test.mjs 改三钮＋#nv-skill-view＋流程视图无面板＋互斥接线＋dialog 死分支删净断言；chg022-prompt-selfservice.test.mjs 加面板挂载位与对齐项两支；G1/G2 无内联 style/script 与语义变量断言保留。
回归：cd crates/saobing-app/app && node --test tests/*.test.mjs 全绿（无 rust 改动不跑 cargo/fmt）。
验证：V-001（两套守卫）＋V-003（全套 node 计数）＋单票 validate。
