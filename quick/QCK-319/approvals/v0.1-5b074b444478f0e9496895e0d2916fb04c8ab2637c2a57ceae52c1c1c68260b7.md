# QCK-319 · 名栏改冻结首列观感（表头/同色/同框，两图）＋维度表默认 5 行内滚

## 背景
用户 2026-12-27 反馈（QCK-318 装载后残留观感问题）原话：「还是有问题，像是贴上去一样，能和office表格一样，这列也有表头，然后他本身也是表格中的一列，只不过这一列锁定吗？颜色，表格框都一样。」＋「情感线也有这个问题」＋「还有维度默认显示5行，多出的下拉。」
核清（主会话只读定位）：实力/情感两图为 SVG＋sticky HTML 名栏覆盖层（renderEmGraph app.js:4925-4926、renderPowerGraph :5530-5535）。名栏区无表头格、无行框，SVG 框线（axis y=26、rowsep）只从名栏右缘 x1=L.left 起；容器底色 var(--panel) 半透明 ≠ mask 实底 --map-rail → 色缝＋"贴块"观感。维度表容器 40vh 限幅（style.css:1421）行多即整表滚动且表头不钉住。
设计已定稿（单一方案 A-F）：名栏仍为 sticky 覆盖层（SVG 图无法真表格），但表头/底色/行框与表体逐像素对齐＝Office 冻结首列观感。

## 需求
### REQ-001: 两地图容器统一实底（A）
style.css:1342 #em-graph 与 :1366 #pw-graph 规则 background: var(--panel) → background: var(--map-rail)（不透明实底双主题自适应，QCK-317 已建语义色）。其余声明不动。业务口径：表体/名栏/_stage 以下空区同色消缝；卡片 --panel-2 浮于实底之上观感一致。
### REQ-002: 名栏表头格（B）
两图 rail markup 内 mask 之后各新增 `<div class="pw-rail-head">人物</div>`／`<div class="em-rail-head">人物</div>`；style.css 新规则：position:absolute;left:0;top:0;width:100%;height:27px;box-sizing:border-box;border-bottom:2px solid var(--line);background:var(--map-rail);display:flex;align-items:flex-end;justify-content:center;padding-bottom:5px;color:var(--dim);font-size:10.5px;pointer-events:none。业务口径：27-2=25→框线占 25-27 与 SVG axis y=26 stroke2 重合；文字底对齐 y≈20 与章 tick 基线齐——名栏成为"冻结首列"的表头格。
### REQ-003: 人名格改整泳道单元格（C）
两图人名 div 保留 class（em-lane-name/pw-lane-name）与 bg var(--map-rail)（老守卫钉死），改几何：markup 新增 data-top=laneTop、data-rowh=rowGap-14；inline top=laneTop、height=rowGap-14、width=L.left（整列宽，不再 L.left-14）。style.css 人名条规则去 line-height:16 定位口径，增 border-bottom:1px solid var(--line-soft);display:flex;align-items:center;，padding 0 0 0 8px → 0 8px 14px 8px（box-sizing:border-box 已有）。title/ellipsis/pointer-events:auto 保留。业务口径：border-bottom 落 laneTop+rowGap-14＝SVG rowsep y 完全连续（行框贯通）；border-box 内容区（pw：78-1-14=63）文字中心≈laneTop+32=cardH/2 与卡片中线齐。
### REQ-004: zoom 同步扩展（D）
applyEmZoom/applyPwZoom 的 rail 分支内扩展：head height=27*z、border-bottom-width=max(1,round(2*z))、padding-bottom=5*z；人名格 top=data-top*z、height=data-rowh*z、width=gutter*z、border-bottom-width=max(1,round(1*z))、padding-bottom=14*z（去旧 data-y×z-8 与 data-w 口径）。mask.style.height 赋值全仓保持恰 2 处不新增（qck316/qck317 计数守卫）。业务口径：zoom≠1 时框线宽按 z 取整同步，与 SVG stroke 缩放同口径。
### REQ-005: 维度表默认 5 行内滚（E）
renderPowerDimsTable 末尾纯机械测量：wrapper=tb.closest('.table-wrap')；tbody 行数≤5 → style.maxHeight='none'（回落 40vh CSS 但内容更矮无滚动），否则 thead.offsetHeight+5×首行 offsetHeight px。style.css 新增 `#nv-detail .table-wrap.pw-cap thead th { position: sticky; top: 0; z-index: 3; background: var(--map-rail); }`（实底防竖滚/横滚透字）。style.css:1421 的 40vh 规则保留不动（qck315/316/317/chg032 守卫钉死；inline 覆盖之）。em-cap 不动（用户只点维度表）。
### REQ-006: 守卫更新＋新守卫＋全量回归（F）
① 新增 tests/qck319-frozen-col.test.mjs（源码级机械断言，夹具零真实书名人名）：两容器 bg var(--map-rail)；两 markup 含 rail-head＋「人物」且 head CSS border-bottom:2px solid var(--line)＋height:27px；人名格 data-top/data-rowh＋border-bottom:1px solid var(--line-soft)＋box-sizing:border-box；两 zoom 同步含 head/人名格几何且 mask.style.height 计数仍 2；renderPowerDimsTable 含 5 行测量 maxHeight＋sticky thead 实底规则。② 老守卫口径演进（按 QCK-317 先例如实改断言，提交信息注明）：qck316 REQ-001 rail 模板串加 rail-head 段；chg023:157、chg024:237、csp-inline-style:31 的容器底色断言 var(--panel)→var(--map-rail)。③ 回归：node --test 全绿＋cargo test --workspace --offline 全绿＋cargo fmt --check 零漂移＋cargo build --offline exit0（前端 brotli 重嵌）。

## 验收
V-001 node --test tests/*.test.mjs 全绿（基线 232＋新守卫 qck319；老守卫零回归，例外仅限 REQ-006② 四处口径演进），输出落 /tmp/qck319-node.log。
V-002 cargo test --workspace --offline 全绿（基线 648 passed/0 failed/1 ignored），输出落 /tmp/qck319-test.log；cargo build --offline exit0（brotli 重嵌，二进制 mtime＞源文件 mtime），输出落 /tmp/qck319-build.log。
V-003 cargo fmt --check 零漂移，输出落 /tmp/qck319-fmt.log。
V-004 整机装载＋真机目视（两图名栏＝表头格/同色/行框连续无"贴块"感、横滚钉住不回归、zoom 缩放框线同步、维度表默认 5 行内滚表头钉住；浅色主题适配）——required:true：本单不装载（硬闸禁 restart/stop/kill，装载另单空闲门），账本收口至 V-001..003，V-004 未录前 ledger 留 IMPLEMENTING 如实回报。

## 风险
risk_assessment: 全部 false（单仓前端两文件 app.js/style.css 几何与样式改动＋守卫测试，纯可逆、无 RPC/后端/数据/权限/外部写触碰；index.html markup 不改；V-004 装载不在本单执行）。
