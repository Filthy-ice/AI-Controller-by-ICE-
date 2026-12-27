# QCK-322 · 删势力保存后回填人物归属内存，弹框不再残留已删势力

## 原始意图与来源
用户 2026-12-27 原话：「查清了，就排单先修删除势力人物归属残余。」＝明确排单（三单串行第一单）。方案已由主会话定稿（单一方案），见 `.qwen-progress/affil-residual.md`。语义：saveCast 成功后除物品回填外，追加人物归属内存回填（castFacDerived/castFacEvents/castFacWarnings/castPeople[].affil），使「查看/补记归属事件」弹框与归属格不再残留已删势力事件；只改前端 app.js，不改删除逻辑、不改数据、不碰后端。

## 目标与非目标
目标：app.js:7800 `if (vr.ok) applyItemsBlock(vr, false);` 改为块状——保留 applyItemsBlock，新增 `if (args.fac)` 分支：`castFacDerived = vr.affil_derived || {}; castFacEvents = vr.affil_events || {}; castFacWarnings = vr.faction_warnings || [];` 遍历 castPeople 按 `(p.name||'').trim()` 从 `vr.affil_events[nm]`（非数组则空）重置 `p.affil = evs.map((x) => x);`，随后 `renderCastEditors();`。args 于 :7782 定义、:7783 `if (castFacDirty) args.fac = buildFacOut();`，成功块内仍在作用域。
非目标：castFactions/castFedges/castSelF/castSelFE 不动（fdel 已本地维护，避免重置选中/展开态）；castObj 不动（buildCastOut :7596-7612 从 castPeople 重建 people，:7609 取 p.affil，castObj.people 残留无关）；itemsBagFilter 保留逻辑（:7798 keepFilter / :7801 还原）原样；renderItemsEditors()（:7802）原样；后端/RPC/数据文件/dialog.js/with_cast_in_import.rs 零改动；不新增 RPC；不装载不重启。

## 事实与假设
| 标签 | 结论 | 来源 / commit / 环境 / 时间 |
|---|---|---|
| FACT | saveCast 成功路径 :7786 `if (r.ok) {`；:7794 castObj=cast；:7798 keepFilter；:7799 `const vr = await call('cast_view', { file: castFile });`；:7800 `if (vr.ok) applyItemsBlock(vr, false);`；:7801 还原 filter；:7802 renderItemsEditors() | b707172 现场 re-grep 2026-12-27 |
| FACT | applyItemsBlock（:7273-7306）仅回填物品内存，不触碰 castFacDerived/castFacEvents/castFacWarnings/castPeople[].affil | 同上 |
| FACT | openAffilModal :7534，:7540 `const evs = p.affil \|\| [];` 直读前端内存 → 残留已删势力事件 | 同上 |
| FACT | 归属内存全局量 :649 castFacWarnings、:650 castFacDerived、:651 castFacEvents；castPeople[].affil 由 :7609 buildCastOut 取用 | 同上 |
| FACT | 复发读取源：归属格 :6678 facAffilText(name) 读 castFacDerived、:6679 hasEv 读 p.affil；jumpFactionTab :7032 读 castFacDerived[name]＋castFactions | 同上 |
| FACT | fdel 分支 :8273 起，:8297 cascadeOn = del_people\|\|del_items，cascadeOn=false 只本地过滤 castFactions/castFacDerived，不清 castPeople[].affil；级联清理在 core 保存（faction.rs:968 faction_prune_cascade 经 cast_save_faction_payload :1099 落盘） | 同上 |
| FACT | cast_view 返回（cast_ui.rs:61）含 `affil_derived`/`affil_events`/faction 块，为级联清理后盘上真值 | 同上 |
| ASSUMPTION | vr.affil_events 键为人物标准名、值为事件数组；缺键或非数组按空数组处理（方案第 4 步已含 Array.isArray 守卫） | 简报口径，实施按此 |

## 行为与验收
### REQ-001: saveCast 成功路径归属内存回填
app.js:7800 改块状：`if (vr.ok) { applyItemsBlock(vr, false); if (args.fac) { castFacDerived = vr.affil_derived || {}; castFacEvents = vr.affil_events || {}; castFacWarnings = vr.faction_warnings || []; for (const p of castPeople) { const nm = (p.name || '').trim(); const evs = (vr.affil_events && Array.isArray(vr.affil_events[nm])) ? vr.affil_events[nm] : []; p.affil = evs.map((x) => x); } renderCastEditors(); } }`。applyItemsBlock、keepFilter 保留/还原、renderItemsEditors() 次序与语义不变。

### REQ-002: 新守卫 tests/qck-affil-residual.test.mjs
源码级断言（cwd crates/saobing-app/app，夹具零真实书名人名：人物甲/乙、势力甲/乙、测试书甲）：①saveCast 成功路径在 `if (args.fac)` 分支内存在 `castFacDerived = vr.affil_derived`、`castFacEvents = vr.affil_events`、`castFacWarnings = vr.faction_warnings` 回填语句；②遍历 castPeople 用 `vr.affil_events[nm]` 重置 `p.affil`（含 Array.isArray 守卫式）；③回填分支内调用 renderCastEditors()；④applyItemsBlock(vr, false) 仍在位（物品回填不回归）；⑤castFactions/castFedges/castSelF/castSelFE 不出现在该回填块内（不重置势力选中/展开）；⑥后端/RPC 零扩面（call 名单无新增 cast_* RPC 名）。

### REQ-003: 既有守卫全量回归
tests/ 全量 node --test 通过（基线 248 pass＋本守卫新增）；老守卫如有口径冲突按 QCK-317 先例如实报例外并改断言（提交信息与票面注明），不得静默。

## 验收
V-001 node --test tests/*.test.mjs 全绿（cwd crates/saobing-app/app，显式 glob；基线 248＋qck-affil-residual 新守卫），输出落 /tmp/affil-residual-node.log。
V-002 cargo test --workspace --offline 全绿（基线 648 passed/0 failed/1 ignored），输出落 /tmp/affil-residual-test.log。
V-003 cargo fmt --check 零输出；cargo build --offline exit0（brotli 重嵌，二进制 mtime＞前端源 mtime），输出落 /tmp/affil-residual-fmt.log、/tmp/affil-residual-build.log。
V-004 真机装载目视（删势力→保存→「查看/补记归属事件」弹框无已删势力残留；归属格不留已删势力；「补已写章/物品回填」不回归；QCK-320/321 不回归）——required:true：本单不装载（硬闸禁 restart/stop/kill，无装载授权），账本收口至 V-001..003，V-004 未录前 ledger 留 IMPLEMENTING 如实回报。

## 风险
risk_assessment: 全部 false（单仓前端单文件 app.js 保存成功路径追加内存回填＋守卫测试，纯可逆、无 RPC/后端/数据/权限/外部写触碰；不新增 RPC；V-004 装载不在本票执行）。
