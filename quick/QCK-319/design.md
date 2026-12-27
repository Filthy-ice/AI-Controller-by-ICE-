Change: QCK-319
Version: v0.1
Spec-Hash: 5b074b444478f0e9496895e0d2916fb04c8ab2637c2a57ceae52c1c1c68260b7

# QCK-319 · Design

## 实现方案
单仓 controller（本仓库），branch main，基线 575fb6a，纯前端两文件：app.js（两 zoom 函数 rail 分支几何同步、renderEmGraph/renderPowerGraph rail markup 表头格与整泳道人名格、renderPowerDimsTable 末尾机械测量）＋style.css（两容器底色 var(--map-rail)、新 rail-head 规则、人名条规则改整格口径、pw-cap thead sticky 实底新规则）。index.html、dialog.js、后端 Rust 零触碰。名栏仍为 sticky 覆盖层（SVG 图无法真表格），以表头/底色/行框与表体逐像素对齐达成 Office 冻结首列观感；权衡已在票面。

## REQ-001 实现与验证
style.css:1342 #em-graph、:1366 #pw-graph 两规则内 `background: var(--panel)` → `background: var(--map-rail)`，仅替换该声明值。验证：node 新守卫断言两规则含 background: var(--map-rail) 且不含 var(--panel)；老守卫 chg023/chg024/csp-inline-style 容器底色断言随口径演进改 var(--map-rail)（例外清单见 REQ-006）。

## REQ-002 实现与验证
app.js renderEmGraph:4926 与 renderPowerGraph:5535 rail 模板 innerHTML 内，`<div class="pw|em-rail-mask" style="height:${L.H}px"></div>` 之后、`${rail}` 之前插 `<div class="pw|rail-head">人物</div>`。style.css 遮罩规则后新增合并规则 `#pw-graph .pw-rail-head, #em-graph .em-rail-head { position: absolute; left: 0; top: 0; width: 100%; height: 27px; box-sizing: border-box; border-bottom: 2px solid var(--line); background: var(--map-rail); display: flex; align-items: flex-end; justify-content: center; padding-bottom: 5px; color: var(--dim); font-size: 10.5px; pointer-events: none; }`。rail 为 positioned（sticky）祖先，absolute 相对 rail 归位；rail 零高度口径不回归（qck315/316/317）。验证：node 守卫断言两 markup 串含 rail-head＋「人物」、CSS 规则含 height:27px 与 border-bottom:2px solid var(--line)。

## REQ-003 实现与验证
app.js:4901 em laneNames 由 `{ y: 中心 }` 改 `{ top: L.top + li * L.rowGap }`；:4925 人名 markup 改 `<div class="em-lane-name" data-top="${n.top}" data-rowh="${L.rowGap - 14}" style="top:${n.top}px;height:${L.rowGap - 14}px;width:${L.left}px" title=...>`（去 data-y/data-w 与 top=中心-8 口径）。pw :5530-5533 同构（top=L.top+ln.ei*L.rowGap）。style.css:1416 人名条规则：去 `line-height: 16px;`，`padding: 0 0 0 8px` → `padding: 0 8px 14px 8px`，增 `border-bottom: 1px solid var(--line-soft); display: flex; align-items: center;`；box-sizing:border-box/background var(--map-rail)/ellipsis 三件套/pointer-events:auto 保留。几何核算：pw rowGap=92→格高 78，border-box 内容 78-1border-14pad=63，文字中心=laneTop+31.5≈cardH/2=32；border-bottom 落 laneTop+78=rowsep y（y+rowGap-14）连续。验证：node 守卫断言 data-top/data-rowh＋CSS 规则 border-bottom:1px solid var(--line-soft)＋box-sizing:border-box 且无 line-height。

## REQ-004 实现与验证
applyEmZoom:4858-4861／applyPwZoom:5479-5482 人名循环改为：head=rail.querySelector('.pw|em-rail-head')，非空则 head.style.height=Math.round(27*z)、borderBottomWidth=Math.max(1,Math.round(2*z))、paddingBottom=Math.round(5*z)；人名格 el.style.top=data-top*z、height=data-rowh*z、width=stage.dataset.gutter*z、borderBottomWidth=Math.max(1,Math.round(1*z))、paddingBottom=14*z。mask 同步两行原样保留（全仓 mask.style.height 计数恰 2 不新增；rail.style.height 计数 0 不回归）。验证：node 守卫断言两 zoom 函数体含 head 三属性与人名格五属性，且 `mask\.style\.height` 全仓计数==2。

## REQ-005 实现与验证
renderPowerDimsTable 末尾（data-pwdel 循环后）加：`const wrap = tb.closest('.table-wrap'); if (wrap) { const trs = tb.querySelectorAll('tr'); const table = tb.closest('table'); const thead = table && table.querySelector('thead'); const firstRow = trs[0]; wrap.style.maxHeight = trs.length <= 5 ? 'none' : ((thead ? thead.offsetHeight : 0) + 5 * (firstRow ? firstRow.offsetHeight : 0)) + 'px'; }`（纯机械测量零业务判断；空表占位行 1≤5 走 none；用 tb.closest 取表不新增 $('pw-dim-table') 出现次数）。style.css:1421 40vh 规则保留；其后新增 `#nv-detail .table-wrap.pw-cap thead th { position: sticky; top: 0; z-index: 3; background: var(--map-rail); }`。验证：node 守卫断言函数体含 `closest('.table-wrap')`、`<= 5`、`thead.offsetHeight + 5 *`、'none' 回落；CSS 含 thead th sticky 规则实底 var(--map-rail)。

## REQ-006 实现与验证
新增 tests/qck319-frozen-col.test.mjs 六组源码机械断言（REQ-001..005 口径＋不回归：rail height:0 两模板、40vh 规则、mask 计数）。老守卫例外四处（口径演进，提交信息注明）：qck316 REQ-001 rail 模板全串两处加 `<div class="pw|rail-head">人物</div>` 段；chg023-emotion-map:157、chg024-power-system:237、csp-inline-style:31 容器底色 var(--panel)→var(--map-rail)。全量回归：node --test tests/*.test.mjs（基线 232＋新守卫，/tmp/qck319-node.log）、cargo test --workspace --offline（/tmp/qck319-test.log）、cargo fmt --check（/tmp/qck319-fmt.log）、cargo build --offline exit0 brotli 重嵌记 mtime（/tmp/qck319-build.log）。

## 影响与回滚
影响面＝实力/情感两地图名栏观感（表头格/实底/行框贯通）＋维度表默认视高；数据、RPC、后端、index.html 零触碰；QCK-315 竖滚对齐/横滚钉住、QCK-316 遮罩结构与计数、QCK-317 语义色、CHG-032 40vh 限幅口径保留。回滚：git revert 本提交（app.js/style.css＋五守卫测试文件）。

## 验证层次
本地 node/cargo/fmt/build 全量（V-001..003 record）；V-004 整机装载＋真机目视 required:true——本单不装载（硬闸禁 restart/stop/kill，装载另单空闲门），账本收口至 V-001..003，V-004 未录前 ledger 留 IMPLEMENTING 如实回报。
