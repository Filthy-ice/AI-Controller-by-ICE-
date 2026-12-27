# CHG-031 支柱C第一步：模块登记表＋侧栏回收站＋自带保护＋隐藏/还原

## 原始意图与来源
用户批准优化批次（2026-12-27）含支柱C（自助化架构 docs/design-selfservice-architecture.md §7：模块可隐藏/可回收/自带保护）。§7.5/§10 推荐分两步：本票＝第一步（纯前端：PAGES 升级模块登记表＋侧栏常驻可折叠回收站＋右键/拖转移入＋自带只隐藏可还原不可删＋显隐软件级持久化）。第二步（真正插件/扩展加载、用户自建模块增删）另立项不在本票。成稿设计＝ `.qwen-progress/chg031-module-recycle-bin.md`（已确认方案 C1-C6）。

## 目标与非目标
目标：8 自带页登记 builtin/kind 标志；显隐态 localStorage sb_modules_hidden 持久化（默认全 active 零回归）；renderNav 只渲 active；侧栏底部常驻可折叠回收站（计数徽标＋空态＋还原）；右键上下文菜单与拖拽两路径移入回收站；builtin 不可删（前端不渲染＋canDeleteModule 守卫双闸）；隐藏纯 UI 不停后端；current 被隐藏自动切 activePages 第一个；novel/style job busy 时该模块隐藏置灰。
非目标：不做扩展/插件加载与用户自建模块增删（删除路径仅留守卫接口第一步不触发）；后端 Rust 零改动；不改 8 自带页 id/name/sub（逐字不变）；不停任何后端服务/不动数据；不做整机装载与真机目视（空闲门冻结，另录）。

## 事实与假设
| 标签 | 结论 | 来源 / commit / 环境 / 时间 |
|---|---|---|
| FACT | PAGES（app.js:36-45）8 页 {id,name,sub}：service/novel/style/comfy/opencode/sillytavern/logs/wizard；NAV_ICONS（:25）id→svg；renderNav（:793）PAGES.map 渲 nav-btn＋nav-add 占位（说明弹窗）；showPage（:825）；loadPage（:840）；工作树 e66ba0b＋未提交改动 2026-12-27 核对 |
| FACT | 软件级持久化先例 localStorage sb_side_collapsed（try/catch，'1'/'0'）、sb_btn_order_ 组序；按钮自定义拖动 initButtonDrag（mousedown/ghost 机制，非 HTML5 draggable；#nav 在 BTN_DRAG_GROUP_SEL 内，data-id 钮可拖动排序）2026-12-27 核对 |
| FACT | 右键菜单先例：#ctx-menu（index.html:667）＋openBookCtxMenu/openChapterCtxMenu（app.js:2015/2056，自绘 items→sel-item ctx-item，document click/contextmenu 关闭）2026-12-27 核对 |
| FACT | 双槽 job 轮询 setInterval(checkNovelJob/checkStyleJob,1000)（app.js:8704-8705），js.busy 即槽忙；global toast()/modal()/esc() 就位 2026-12-27 核对 |
| ASSUMPTION | 移入回收站拖动复用现有自定义拖动管线（ghost/drop-target）而非 HTML5 dataTransfer：同一按钮若再开 native draggable 将与既有 nav 拖动排序冲突致回归（成稿 C3 技术细节按源码现实修正，行为目标不变） |

## 行为与验收
### REQ-001: 模块登记表与纯函数 reducer
WHEN 登记模块 THEN PAGES 每项 SHALL 增 builtin:true、kind:'page'（id/name/sub 逐字不变，8 项不增不删），PAGES 仍是自带模块唯一登记源；app.js SHALL 有 BEGIN-CHG031-LOGIC 标记块纯函数（不碰 DOM）：moduleVisible(hidden,id)、hideModule(hidden,id)（去重 append）、restoreModule(hidden,id)（filter）、activePages(pages,hidden)（保序过滤）、isBuiltin(pages,id)、canDeleteModule(pages,id)＝!isBuiltin（builtin 恒 false）、parseHiddenList(raw)（非法/非数组＝[]）、nextVisibleOnHide(active,currentId)、hideBlockedByJob(id,busy)。
### REQ-002: 显隐态软件级持久化
WHEN hide/restore 完成 THEN 系统 SHALL setItem localStorage sb_modules_hidden＝hidden id JSON 数组；WHEN 启动 THEN SHALL try/catch 解析（非法/缺省＝[]＝全 active 零回归）；读写异常不崩。
### REQ-003: renderNav 只渲 active＋回收站常驻可折叠区＋nav-add 契约文案
WHEN renderNav THEN 导航 SHALL 只渲 activePages(PAGES,hidden) 的 nav-btn（hidden 不渲导航），click→showPage 不变；WHEN 侧栏渲染 THEN 侧栏底部（nav 容器外、sidebar 内）SHALL 常驻可折叠回收站区（index.html）：标题钮（回收站图标＋data-tip/title/aria-label＋计数徽标＝hidden 数）＋折叠列表（展开列 hidden 模块名＋图标＋还原钮；空态「回收站是空的」；计数 0 仍可展开）；折叠态持久化 sb_recycle_open（'1'/'0'，同 sb_side_collapsed 机制）；nav-add SHALL 保留但说明弹窗文案改为模块登记契约预留（ModuleSpec＋页面容器＋loadPage 钩子＋可选后端命令；扩展机制另立项），不假装能加模块。
### REQ-004: 移入回收站双路径与共存
WHEN 右键 active nav-btn THEN SHALL 弹自绘上下文菜单（复用 #ctx-menu 机制，同 cast 右键菜单风格）含「移入回收站」；WHEN 拖动 nav-btn 到回收站区并松手 THEN SHALL 移入（高亮反馈；复用现有按钮拖动管线，与 nav 滚动、侧栏收起把手、钮间排序共存互不误触）；nav-btn SHALL 有悬停提示「右键或拖到回收站可隐藏」；菜单路径 SHALL 走同一 hideModuleUI 守卫入口。
### REQ-005: 回收站操作＋自带保护双闸
WHEN 回收站每项 THEN SHALL 有「还原」钮→restoreModule＋持久化＋重渲导航与回收站；builtin 项 SHALL 不渲染删除钮（前端不渲染＋任何删除路径先过 canDeleteModule 守卫拒，双闸；提示「自带模块不可删除，可还原」）；用户自建删除路径第一步无对象，仅留守卫接口不实际触发；还原不受任务与自带标志限制。
### REQ-006: 隐藏语义纯 UI
WHEN 模块隐藏 THEN SHALL 只移除导航入口与页面访问（页容器 hidden），后端服务/定时器/数据不动（隐藏模型服务页模型进程照跑）；WHEN current 被隐藏 THEN showPage SHALL 切 activePages 第一个（无 active 则保留当前页容器导航空兜底）；WHEN 还原 THEN 恢复入口与访问；隐藏不影响 loadPage 后端调用。
### REQ-007: 任务运行守卫
WHEN novel/style 模块对应槽 job busy（机械查双槽快照，复用现有 1s 轮询状态） THEN 该模块「移入回收站」SHALL 置灰＋提示「任务运行中，暂不可隐藏」，hideModuleUI SHALL 拒绝；其余模块不受限；还原不受任务限制。
### REQ-008: 守卫与回归
node 脱敏守卫（登记表字段/保序过滤/去重幂等/持久化序列化/canDeleteModule 双态/isBuiltin/current 被隐藏切第一个/回收站计数/右键与拖动逻辑/任务守卫/nav-add 文案/index.html 与 style.css 结构）全绿；cargo build --offline exit0；cargo test --workspace 全绿；cargo fmt --check 零漂移；node --test 全量全绿；后端 Rust 零改动；单票 validate 过。整机装载＋真机目视冻结待空闲门（required:false 另录）。
