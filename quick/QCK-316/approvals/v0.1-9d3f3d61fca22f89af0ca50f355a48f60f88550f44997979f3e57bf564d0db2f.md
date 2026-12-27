# QCK-316 · 地图名栏整幅底色遮罩修横滚叠字

## 背景
用户 2026-12-27 截图报：实力/情感两地图横滚时，名栏（表头）锁定但「仅仅是文字」——节点与章轴 tick 文字滑进名栏区与人名叠在一起。
核清（QCK-315 收口后残留，CHG-032 起同根缺陷）：sticky 名栏 rail 零高度且自身无底色，仅 16px 人名条（.pw-lane-name/.em-lane-name）带 background: var(--panel)；横滚时 SVG 节点/章轴 tick 文字滑入名栏槽屏幕区，从人名条之间的透明缝透出与人名叠字。rail 槽其余部分始终透明，是叠字根因。

## 需求
### REQ-001: 名栏槽整幅实底遮罩（模板子层）
app.js pw（约 5509）/em（约 4903）两处 stage 模板：rail div 内、人名 `${rail}` 之前插遮罩子层 `<div class="pw-rail-mask" style="height:${L.H}px"></div>`（em 用 class="em-rail-mask" 同构）。rail 本身 `style="width:${L.left}px;height:0"` 与 sticky 口径不动（QCK-315 不回归）。业务口径：名栏槽屏幕区全幅实底，横滚时节点/章轴文字不透出叠字。
### REQ-002: 遮罩 CSS 规则＋浅色自动适配
style.css（约 1413 附近）新增 `#pw-graph .pw-rail-mask, #em-graph .em-rail-mask { position: absolute; left: 0; top: 0; width: 100%; background: var(--panel); }`。height 走 inline；底色用语义变量 var(--panel)，浅色主题自动适配；pointer-events 继承 rail 的 none（遮罩不吃鼠标，人名条 auto 不变）；DOM 序遮罩在前人名在后，人名画在遮罩之上。业务口径：遮罩不挡交互、人名可读性优先。
### REQ-003: 缩放口径同步
applyPwZoom（约 5450）/applyEmZoom（约 4832）在设 rail.style.width 的同一 if 块内，同步设遮罩 `style.height = Math.round(Number(svg.dataset.h || 0) * z) + 'px'`（与 stage.style.height 同口径 z，取 svg.dataset.h 现变量）。核验全仓无别处重设遮罩 height。业务口径：缩放后遮罩仍铺满名栏槽全高，底部不露缝。
### REQ-004: node 守卫＋全量回归
新增 node 脱敏守卫 qck316-rail-mask.test.mjs（沿用 qck315-rail-zero-height.test.mjs 源码守卫口径，夹具零真实书名人名）：①两模板 rail 内含 rail-mask 子层且 inline `height:${L.H}px`；②CSS 遮罩规则含 position: absolute、background: var(--panel)、width: 100%；③两 zoom 函数接线同步遮罩 height；④QCK-315 口径不回归（rail height:0 两处、名栏 sticky 规则无 top:、表容器 flex: 0 0 auto 与 max-height: 40vh）。回归：node --test 全绿＋cargo test --workspace --offline 全绿＋cargo fmt --check 零漂移＋cargo build --offline exit0（前端 brotli 重嵌）。

## 验收
V-001 node --test 全绿（含新守卫 qck316-rail-mask.test.mjs，老守卫 chg032/qck315 等零回归），输出落 /tmp/qck316-node.log。
V-002 cargo test --workspace --offline 全绿（记 passed/failed/ignored），输出落 /tmp/qck316-test.log；cargo build --offline exit0（brotli 重嵌，记二进制 mtime），输出落 /tmp/qck316-build.log。
V-003 cargo fmt --check 零漂移，输出落 /tmp/qck316-fmt.log。
V-004 整机装载＋真机目视（横滚节点/章轴文字不透出叠字、人名画在遮罩上、缩放后无露缝；浅色适配目视可选）——required:true：本单不装载（硬闸禁 restart/stop/kill，装载另单空闲门），账本收口至 V-001..003，V-004 未录前 ledger 留 IMPLEMENTING 如实回报。

## 风险
risk_assessment: 全部 false（单仓前端两文件模板/样式/缩放接线＋守卫测试，纯可逆、无 RPC/后端/数据/权限/外部写触碰；V-004 装载不在本单执行）。
