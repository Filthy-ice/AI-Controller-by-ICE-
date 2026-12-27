Change: CHG-031
Version: v0.1
Spec-Hash: 2eec51d097347fb0595fc17151f6f1f6a58301cc57962f0620f9e1090d4ab88b

# CHG-031 设计（实施镜像 .qwen-progress/chg031-module-recycle-bin.md 已确认方案 C1-C6）

纯前端改动：app.js/index.html/style.css（后端 Rust 零改动，8 自带页 id/name/sub 逐字不变）。行号以实施时工作树为准（成稿行号仅作参考，重新 grep 定位）。

## REQ-001 实现与验证
app.js PAGES（:36-45）每项尾追 `builtin: true, kind: 'page'`（id/name/sub 原文不动）。PAGES 之后加 BEGIN-CHG031-LOGIC/END-CHG031-LOGIC 标记块纯函数（不碰 DOM，供 node 脱敏提取单测）：moduleVisible(hidden,id)、hideModule(hidden,id)（slice 副本＋去重 append，空 id 忽略）、restoreModule(hidden,id)（filter）、activePages(pages,hidden)（保序 filter）、isBuiltin(pages,id)（找 builtin===true）、canDeleteModule(pages,id)＝!isBuiltin、parseHiddenList(raw)（JSON.parse try/catch，非数组＝[]，只留 string 项）、nextVisibleOnHide(active,currentId)（剔除后第一个 id，无则 ''）、hideBlockedByJob(id,busy)（busy[id] 机械查）。验证：V-002 纯函数夹具断言＋PAGES 字段守卫。

## REQ-002 实现与验证
模块态 `let modulesHidden = parseHiddenList(localStorage.getItem('sb_modules_hidden'))`（顶层 try/catch 包裹，异常＝[]）；saveModulesHidden() setItem JSON.stringify，try/catch 吞异常（同 sb_side_collapsed 先例）。hideModuleUI/restoreModuleUI 变更数组后立即持久化。验证：V-002 序列化往返＋非法输入夹具＋源码守卫（setItem('sb_modules_hidden'…) 存在）。

## REQ-003 实现与验证
renderNav（:793）：`const act = activePages(PAGES, modulesHidden)` 渲 nav-btn（其余 markup 与绑链不变）；scroll 监听加一次性绑定守卫（重复 renderNav 不叠监听）。nav-btn title/data-tip 加悬停提示「右键或拖到回收站可隐藏」。nav-add 说明弹窗文案改模块登记契约预留（含 ModuleSpec＋页面容器＋loadPage 钩子＋可选后端命令；扩展机制另立项字样），不假装能加。index.html：#nav 与 .side-foot 之间插 `#recycle-zone`（`#recycle-head` 钮＝回收站 svg＋「回收站」文字＋`#recycle-count` 徽标，data-tip/title/aria-label＋aria-expanded；`#recycle-list` 容器）。app.js renderRecycle()：徽标＝modulesHidden.length；列表列 hidden 模块（NAV_ICONS 图标＋名＋还原钮 data-rc="restore"）；空态「回收站是空的」；initRecycleBin() 绑标题钮折叠切换，状态持久化 sb_recycle_open（'1'/'0'，默认折叠'0'）。style.css：回收站区（标题钮/徽标/列表项/还原钮/折叠/空态/side-collapsed 窄化/drop 高亮）＋主题变量口径（零硬编码色值新色系）。验证：V-002 源码结构守卫＋index.html 标记＋计数渲染断言。

## REQ-004 实现与验证
右键：renderNav 内每个 nav-btn 绑 contextmenu→preventDefault＋stopPropagation（压过 :8688 document 关闭逻辑）→openNavCtxMenu(x,y,id)（复用 #ctx-menu 元素与 sel-item/ctx-item 结构，单入口「移入回收站」；busy 时 disabled＋title 提示；点击→hideModuleUI）。拖动：不引入 HTML5 native draggable（与 :1110 initButtonDrag 既有 mousedown/ghost 自定义管线冲突——同钮双机制会破既有 #nav 钮间排序，成稿 C3 技术细节按源码现实修正，用户可见行为不变）；扩展 onButtonDragMove：d.group.id==='nav' 时 elementFromPoint closest('#recycle-zone') 命中→d.rcZone＋zone 高亮类（清钮间 target）；onButtonDragUp：d.rcZone→hideModuleUI(d.btn.dataset.id) 不走排序；离开 zone 清高亮。与 nav 滚动（原生滚轮不受 ghost 影响）、侧栏收起把手（#side-toggle 不在 BTN_DRAG 钮集）、钮间排序共存。验证：V-002 源码守卫（contextmenu 绑链、rcZone 路由、stopPropagation）＋纯路由判定（拖动钮为 nav data-id 钮且悬停回收站才走回收分支）。

## REQ-005 实现与验证
renderRecycle 每项「还原」钮→restoreModuleUI(id)：modulesHidden=restoreModule(...)→saveModulesHidden→renderNav→renderRecycle→applyButtonLayouts（钮组顺序复原）。builtin 项不渲染删除钮（当前全 builtin＝回收站无删除钮）；deleteModuleUI(id) 桩：!canDeleteModule(PAGES,id) 即 toast「自带模块不可删除，可还原」＋return false（守卫接口留第一步，无用户自建对象不触发）。双闸：前端不渲染＋守卫拒。验证：V-002 canDeleteModule 双态断言＋源码守卫（还原钮存在、deleteModuleUI 含守卫、无 builtin 删除渲染路径）。

## REQ-006 实现与验证
hideModuleUI(id)：守卫（重复隐藏幂等返回＋REQ-007 busy 拒）→modulesHidden=hideModule(...)→持久化→若 current===id：showPage(nextVisibleOnHide(active,id))，无 active 则保留当前页容器不切（导航空极端兜底，page-title 不动）；非 current 则该页容器已在 showPage 语义外，直接补 hidden（页容器互斥由 showPage toggle 保证，隐藏钮移出导航即不可达）。仅 UI：不触任何 call()/RPC/timers 之外的后端动作；loadPage 分支零改动（还原后入口恢复即可用）。验证：V-002 nextVisibleOnHide 夹具＋源码守卫（hideModuleUI 无后端调用、showPage 切第一个）。

## REQ-007 实现与验证
顶层 `let nvSlotBusy=false, stSlotBusy=false`；checkNovelJob 在 jobKindOf 后加 `nvSlotBusy = !!(js && js.busy && kind.startsWith('novel:'))`（早返路径前），checkStyleJob 同款 style 槽（既有行为不动，只加快照行）；moduleJobBusy()＝{novel:nvSlotBusy,style:stSlotBusy}。hideModuleUI 首道 `if (hideBlockedByJob(id,moduleJobBusy())) return toast('任务运行中，暂不可隐藏',true)`；openNavCtxMenu 同步置灰。还原不设限。验证：V-002 hideBlockedByJob 夹具＋源码守卫（两快照行、提示文案、ctx disabled 分支）。

## REQ-008 实现与验证
新增 app/tests/chg031-module-recycle.test.mjs（脱敏：禁真实书名/人名，模块名用自带页名；提取 BEGIN-CHG031-LOGIC 块＋源码/index.html/style.css 结构断言：保序过滤、去重幂等、序列化、canDeleteModule、isBuiltin、current 切换、renderNav 只渲 active、回收站计数、拖动路由、任务守卫、nav-add 文案、builtin 无删除钮）。全量回归：cargo build --offline、cargo test --workspace、cargo fmt --check、node --test。V-005 整机装载＋真机目视 required:false 冻结待空闲门。验证：V-001/V-003 check 现场跑，V-002 node 本票测试，V-004 record（回归汇总）。
