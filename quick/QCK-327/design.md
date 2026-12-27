Change: QCK-327
Version: v0.1
Spec-Hash: c39d997a0c56c8b52f762071b26deca14227c699868b1e684468894b9c1e2d21

# QCK-327 · Design

## 实现方案
入口：实力维度确认弹窗（app.js handleNovelAsk power_dimensions 分支渲染 → dialog.js script:'power_dims' 绑定 → collectKind:'power_dims' 收集）。仓库 controller，分支 main，基线 HEAD＝origin/main（ce6d9f9）。源码位置：app/app.js:3230-3249（行模板/thead/＋加一行/modal 参数）、app/dialog.js:1238-1303（power_dims 脚本块：openPanel:1252、colSpan=9:1264、ptedit 委托:1275、pdim_add:1282）、app/dialog.js:230-249（收集器，零改动）。纯前端草稿态改动，后端 saobing-core 零改动。每个需求对应下方设计小节。

## REQ-001 实现与验证
app.js 弹窗表格：thead（:3243）在「弃用」列后加第 10 列 `<th style="width:46px">操作</th>`；行模板（:3230-3239）在弃用单元格后加操作单元格，成稿逐字如下（leader 定稿）：
`<td><div class="pw-rowbtns"><button type="button" class="ibtn ibtn-sm ibtn-danger" data-pdim-del data-tip="删除该行\n\n点了立即从表里移除（等同弃用，不写盘）；误删可点「取消」重来" title="删除该行" aria-label="删除该行">${ICONS.del}</button></div></td>`
dialog.js power_dims 脚本块加 body 级事件委托（照 data-ptedit 委托 :1275 同款惯例）：click 命中 [data-pdim-del] → preventDefault → closest('tr[data-pdim-row]')，先 remove 其后紧邻 .pdim-tg-panel（若在）再 remove 行本身；未命中行则无操作。openPanel 的 cell.colSpan 9→10（:1264）。pdim_add 克隆首行（:1293 cloneNode(true)）天然带新按钮，克隆逻辑零改动。样式复用 pw-rowbtns/ibtn-danger 既有类，style.css 预计零改动（若列宽挤压再最小调整并回报）。验证：qck327 新测试断言模板含 data-pdim-del 与第 10 列表头、dialog.js 含委托与 colSpan=10；node 全绿。

## REQ-002 实现与验证
dialog.js:230-249 收集器段 diff 为零（勾弃用跳过 :233、空名跳过 :236、targets :245 原样）；删除的行不在 DOM 自然不被 querySelectorAll('#pdim_tbl tbody tr[data-pdim-row]') 收集——删行/弃用/空名三态对回传结果等价，无需任何收集侧代码。后端 power_save、维度落盘、主面板三表删除（pwdel/pwcdel/pwedel）全部不触碰。验证：qck327 测试断言收集器关键行原样在（源码文本级）；git diff 自查 dialog.js 收集器段零改动；cargo 全套不回归（Rust 零改动）。

## REQ-003 实现与验证
tests/chg032-power-dims.test.mjs：结构断言按新列数/新按钮同步（只改断言常量与文本匹配，不改测试意图）；tests/chg024-power-system.test.mjs:224-226 若断言涉及列数/结构则同步，否则不动。新增 tests/qck327-pdim-rowdel.test.mjs（源码文本级断言，夹具脱敏）：①app.js 行模板含 data-pdim-del 按钮与「操作」表头列；②dialog.js power_dims 块含 [data-pdim-del] 委托、面板连带移除（.pdim-tg-panel 判断在 tr.remove 前）、colSpan = 10；③收集器三关键行原样（勾弃用＝不写盘、空名不回传、targets 回传）；④pdim_add 克隆段原样。验证：node --test tests/*.test.mjs 全绿。

## REQ-004 实现与验证
回归四件套：node（cwd crates/saobing-app/app，显式 glob，node v24）254 基线之上只增不减；cargo test --workspace --offline 660/0/1；cargo fmt --check 零；cargo build --offline exit0（前端 JS brotli 重嵌进二进制，装载后新按钮才生效——V-004 前置）。验证：日志落 /tmp/qck327-*.log，票面 record。

## 影响与回滚
涉及 controller 前端三文件（app.js/dialog.js/tests）＋可能 style.css 微调；后端与数据结构零改动、无新增持久化字段、无 RPC 变化。兼容性：老书签存的维度文件不受影响（本票只动弹窗草稿态 DOM）。回滚：revert 本票提交即恢复现状（弃用/空名兜底仍在）。

## 验证层次
本地：V-001 node、V-002 cargo、V-003 fmt+build。装载目视 V-004（弹窗删行/加行带按钮/面板连带/确认保存行为不变）——required，另需空闲门授权。无沙箱/生产/跨仓契约，environment local。
