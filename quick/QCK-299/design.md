Change: QCK-299
Version: v0.1
Spec-Hash: 62ade61e48b88352892862afbcd7ceea3e80a54ee8cb2119eea5f411e74b18cd

# QCK-299 设计 · 势力面板升级为顶栏独立标签页

## 布局（index.html）
- 子页签栏 `crates/saobing-app/app/index.html:180-188`（`.subtabs[data-subs="nv"]`）：在「人物表」(:183) 之后加 `<button class="subtab" data-sub="fac">势力</button>`。
- 新 pane：仿 :317 的 cast pane，加 `<div class="tabpane hidden" data-pane="nv" data-val="fac">`；把 cast pane 内第三个 `panel inner`（势力面板整块，:344-357：panel-head 五按钮＋#cast-factions 表＋#cast-fedges 表＋#cast-fac-desc 说明行）**整块剪切**进新 pane，cast pane 不留痕迹。JS 全按 id 取元素，DOM 搬家零改逻辑。
- `#nv-sub-actions`（:189，建人物表/续扫按钮）保持 cast 专属（showSub 现逻辑 :846-847 不动）；势力 pane 内自带空态提示（无势力表时显示「还没建势力表（加行保存即建）」，文案沿用现 hint）。

## 接线（app.js）
- `showSub`（:840-851）加两件事：
  1. `if (key==='nv' && val==='fac')`：未加载人物表文件时走 `loadNovelCastTab()`（cast_view 一次回全量势力数据），已加载则直接 `renderFactionEditors()`。
  2. 脏标记守卫：key==='nv' 且当前 on 页签 ∈ {cast,fac}、目标 ∉ {cast,fac}、且 `castDirty||castFacDirty||castFacNoteDirty` 时先 confirmBox（文案照现有「有未保存的…」口径），取消则 return 不切。cast↔fac 互切不提示（同一保存入口，不丢改动）。当前值从 bar 上 `.subtab.on` 的 dataset.sub 读。
- 归属格入口拆分：人表行模板（:4241 一带）双击归属格改为 `jumpFactionTab(第一个归属标准名)`＝`showSub('nv','fac')`→`castSelF=new Set([名])`→`renderFactionEditors()`→目标行 `scrollIntoView({block:'center'})`；无归属双击不跳不报错。「明」按钮继续 `openAffilModal`（事件明细＋手动记一笔，口径不变）。
- `renderFactionEditors`/`buildFacOut`/`saveCast`/fsnap 流程零改动（容器 id 随 DOM 搬走）。

## 保存链
零改动：单入口 `saveCast` 一次落人物/势力两文件＋双快照口径不变；RPC（cast_view/cast_save/cast_snap）字节级不变。

## 验证
- `node --check app.js dialog.js`；`cargo test --offline --workspace` 预期零变化（无 Rust 改动）；GUI 约定不破（按钮 hover 提示随面板搬、表格百分比自适应）。
- 实机目检并入 CHG-008 验收重启窗口：看页签同级、双击跳转选中、明按钮弹框、脏提示、保存落两文件。

## 影响与回滚
- 涉及文件：`app/index.html`、`app/app.js`（或加少量 style.css 空态样式）。
- 回滚：git revert；无数据层影响。
