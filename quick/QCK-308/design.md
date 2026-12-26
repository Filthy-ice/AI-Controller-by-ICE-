Change: QCK-308
Version: v0.1
Spec-Hash: c2c8179d0b2a075d61ffe12a6f49cd5bc60c335192d655f2ffb5d7a2164c5436

# QCK-308 · Design

## 实现方案
单仓 controller（本仓库），branch main，提交基线 08521c3（CHG-023）。改动业务文件：crates/saobing-app/app/app.js、index.html（文字保留不动仅核验）、style.css、dialog.js（仅 graph_view 内 updateFocusBtn/glayerBtn 两处状态改写）；新增测试 crates/saobing-app/app/tests/qck308-nv-icon-buttons.test.mjs。实施单 .qwen-progress/qck308-nv-icon-buttons.md A-E（含 D7）为成稿口径。无 Rust/提示词/数据改动，不新增 ICONS SVG。

## REQ-001 实现与验证
app.js applyIconButtons 选择器（:275）追加 `,button[data-nvtl],button[data-nvem]`；key 数组（:278）在 'nvplan' 后追加 'nvtl','nvem'。BTN_META 在 'nvplan:volume' 条目后新增八条：nvtl:add(plus)/save(save)/rebuild(rebuild)/plan(plan_extend)/refresh(refresh)、nvem:extract(harvest)/save(save)/refresh(refresh)，各含中文名＋完整说明。index.html :302-306/:321-323 静态文字与 data-nvtl/data-nvem 属性保留（渐进增强，运行时 :7345 初始化转图标）。验证：node 守卫断言八条存在、nvtl:plan=plan_extend（非 fill/refresh）、选择器与 key 数组含 nvtl/nvem。

## REQ-002 实现与验证
时间线行模板（app.js:4232）：全→`class="ibtn ibtn-sm"`＋${ICONS.view}（title/aria-label「展开查看/编辑整行」，data-tip 加说明），删→`ibtn ibtn-sm ibtn-danger`＋${ICONS.del}（提示「删除节点」），data-tlrow/data-tldel 保留，去 tl-rowview class。情感线行（:4642）同理，data-emrow/data-emdel/emli/emsi 保留，去 em-rowview。data-tip 换行用模板字面量 \n\n（现树 :377 先例）。style.css：删 :1046 `#tl-table .tl-rowview` 规则；增 `#em-table .em-rowbtns { display:flex; gap:4px; align-items:center; justify-content:center; }`。验证：守卫断言 ibtn＋ICONS.view/del、无 >全</>删< 文字行按钮、data-* 保留；CSS 守卫旧规则 removed、新规则存在。

## REQ-003 实现与验证
归档列表 回档（app.js:2236）→ibtn ibtn-sm＋${ICONS.snapback}，data-arcrestore/data-arcname 保留；势力保存点（:6723 data-cfnew）与物品保存点（:6783 data-cinew）→ibtn ibtn-sm＋${ICONS.snap}；加一卷（:2165 id=of-add，事件 dialog.js closest('#of-add') 按 id 接线）→ibtn ibtn-sm＋${ICONS.plus}，id 保留。各补 data-tip/title/aria-label。验证：守卫断言四处对应 ICONS＋data-*/id 保留。

## REQ-004 实现与验证
app.js 势力图（:5093/:5095）与人物图（:6853/:6855）：适应窗口（data-gzoom="fit"）→ibtn ibtn-sm＋${ICONS.target}，重置布局（data-greset="1"）→ibtn ibtn-sm＋${ICONS.refresh}；聚焦（:6856 id=gfocus_btn data-gfocus="toggle" disabled）→ibtn ibtn-sm＋${ICONS.view}＋初始 data-tip「聚焦\n\n…」；显示第二关系（:6857 id=glayer_btn data-glayer="toggle" aria-pressed="false"＋条件 title/disabled 表达式原样保留）→ibtn ibtn-sm＋${ICONS.graph}＋初始 data-tip。－/＋/100%（btn-ghost small 符号）不动。D7 dialog.js：updateFocusBtn（:563-582）三态删 textContent 赋值，改为 classList add/remove('on')＋title/aria-label/data-tip 更新（口径见实施单 D7），disabled/dataset.gmode 逻辑原样保留；glayerBtn click（:704）textContent 行删除，改 aria-label＋data-tip 更新（title 行保留），aria-pressed/classList.toggle('on')/mount/视角回写不动。图标恒定：app.js 初始 markup 已含 ICONS.view/graph SVG，dialog.js 永不写 textContent/innerHTML。势力图无此二元素（querySelector 返回 null 早退）零回归。验证：守卫断言 fit→target/reset→refresh/focus→view/layer→graph、id/data/aria-pressed/disabled 保留；dialog.js updateFocusBtn 与 glayer click 块无 focusBtn.textContent=/glayerBtn.textContent= 赋值、含 data-tip/aria-label 更新与 classList 'on' 切换、disabled/gmode/aria-pressed 逻辑保留。

## REQ-005 实现与验证
豁免核验（不改）：为甲/为乙（cast-rel-btn data-rel-pick）仍文字、subtabs 仍文字、技法卡删（st 模块）与测试连接（模型配置弹窗）不在本票范围。回归：cd crates/saobing-app/app && node --test tests/*.test.mjs 全绿（基线 80＋本票新增）；cargo test --offline --workspace 全绿（基线 core 576＋app 12/0 failed/1 ignored 持平）；cargo fmt --check --all 零漂移；./sdd validate QCK-308 通过。验证：node 豁免守卫＋三套回归命令实跑 environment=local。

## 影响与回滚
仅影响小说工坊前端展示：按钮由中文文字变图标＋悬停提示；事件接线（data-*/id/监听器）全部保留，功能/顺序/位置不变。回滚：git revert 本票提交即可，无数据/配置迁移。

## 验证层次
本地 node --test＋cargo test --offline＋cargo fmt --check＋./sdd validate；无 Mock/跨仓/沙箱/生产观察需求。真机装载（rebuild＋restart）留给用户另开窗口，不在本票。
