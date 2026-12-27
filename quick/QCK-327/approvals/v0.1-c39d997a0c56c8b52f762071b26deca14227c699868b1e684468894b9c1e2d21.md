# QCK-327 · 实力维度确认弹窗行删除按钮（草稿态删行，弃用与收集逻辑零改动）

## 原始意图与来源
用户 2026-12-28 对话（脱敏）：「实力提取时怎么只能添加不能删除？我写一个然后后悔了怎么办？」——实力维度确认弹窗（「提议/重建维度…」及提取实力前被引去提议维度时弹出）表格里有「＋加一行」手动补维度（dialog.js:1282 pdim_add 克隆首行），但整行没有任何删除入口：加错或后悔只能勾「弃用」（不写盘但行留在表里）或清空名称，无法把行真正删掉。leader 核查确认：落盘后的实力面板三张表（维度/变化/实力值）每行都有删除按钮（app.js:5571 pwdel / :5626 pwcdel / :5681 pwedel），缺口仅在确认弹窗。用户对本票方案（弹窗每行加删行按钮）以「开始吧」点头。主会话成稿 `.qwen-progress/pdim-rowdel.md`（权威设计）。

## 目标与非目标
目标：确认弹窗表格每行（模型提议行＋手动加的行）行末加「操作」列 × 删行按钮，点了整行连同其下展开的针对面板立即从表里移除；删除只发生在弹窗草稿态（点「取消」什么都不写的既有语义不变），删行/勾弃用/空名三者对收集结果等价。
非目标：不加二次确认弹窗（草稿态误删可取消重来，零落盘风险）；不动「弃用」勾选与 power_dims 收集逻辑（dialog.js:230-249 diff 必须为零）；不动后端（saobing-core 零改动）；不动「＋加一行」克隆机制与主面板三张表的删除按钮；不改弹窗其余列与文案；不装载不重启（V-004 另需空闲门授权）。
仓库范围：controller（crates/saobing-app/app：app.js、dialog.js、style.css 按需、tests）。行号为快照（HEAD=ce6d9f9），落盘前现场 re-grep。

## 事实与假设
| 标签 | 结论 | 来源 / commit / 环境 / 时间 |
|---|---|---|
| FACT | 弹窗行模板与表头 9 列（名称/ID/类型/双值/刻度/锚点规则/注入表达措辞/针对/弃用），无删除入口；「＋加一行」克隆首行自动带全部单元格 | app.js:3230-3244（HEAD=ce6d9f9） |
| FACT | dialog.js power_dims 脚本块：针对面板 openPanel 用 cell.colSpan=9；data-ptedit 已有 body 级事件委托先例；pdim_add 克隆 trs[0] | dialog.js:1252-1264 / :1275-1281 / :1282-1302 |
| FACT | 收集器：勾弃用跳过（:233）、空名跳过（:236）、targets 回传（:245）；只收集 DOM 里存在的 tr[data-pdim-row] | dialog.js:230-249 |
| FACT | 主面板维度/变化/实力值三表每行已有删除（pwdel/pwcdel/pwedel），非本票范围 | app.js:5571/:5626/:5681 |
| FACT | 结构守卫测试断言弹窗结构与收集块文本 | tests/chg032-power-dims.test.mjs、tests/chg024-power-system.test.mjs:224-226 |
| ASSUMPTION | 加删行按钮后收集/弃用语义零变化、node 基线不回归 | V-001..V-004 验证 |

## 行为与验收
### REQ-001: 弹窗行删除按钮
WHEN 实力维度确认弹窗打开（模型提议行渲染后或「＋加一行」新增后）THEN 系统 SHALL 在每行末「操作」列显示 × 删行按钮（data-pdim-del，ibtn-danger 惯例样式）；点击后该 tr[data-pdim-row] 连同其后紧邻的 .pdim-tg-panel 展开面板（若在）立即从 DOM 移除，不弹二次确认。表头同步为 10 列，针对面板 cell.colSpan 同步为 10。
异常路径：点击事件目标不在行内（closest 未命中）→ 无操作；删到表空 → tbody 呈现既有空态行为（收集回传空 dimensions，与全部勾弃用等价）。
边界：「＋加一行」克隆首行天然带删行按钮，克隆逻辑零改动；删行只动 DOM，不落盘、不调后端。

### REQ-002: 弃用与收集语义零改动
WHEN 用户点「确认并保存」THEN 系统 SHALL 维持既有收集语义逐字节不变：勾「弃用」的行不回传、名称为空的行不回传、被删除的行因不在 DOM 自然不回传；targets（针对范围）回传不变；「取消」什么都不写不变；后端 power_save 及维度落盘规则零改动。
边界：删行与勾弃用对收集结果等价（都不回传）；dialog.js 收集器段（:230-249）diff 为零是本票验收硬条件。

### REQ-003: 结构守卫测试同步与新增
WHEN 本票落地 THEN 测试 SHALL 同步：chg032-power-dims.test.mjs 结构断言（列数/按钮/colSpan）更新；新增 qck327 脱敏测试断言——app.js 行模板含 data-pdim-del 删行按钮与第 10 列表头、dialog.js 含 [data-pdim-del] 事件委托与面板连带移除、colSpan=10、收集器关键行（勾弃用跳过/空名跳过/targets 回传）原样在。全部夹具脱敏（维度甲/人物甲/势力甲），不涉真实书名。

### REQ-004: 回归零破坏
WHEN 任何路径 THEN 系统 SHALL 保持：node --test tests/*.test.mjs 254 pass 基线之上只增不减；cargo test --workspace --offline 660/0/1 不回归（Rust 零改动应原样）；cargo fmt --check 零；cargo build --offline exit0（前端资源 brotli 重嵌进二进制）。主面板三表删除按钮、pdim_add、针对面板选择逻辑全部不动。

## 未决问题
无阻塞问题。不加二次确认为 leader 设计裁定（弹窗是草稿态、取消即整体作废，删行零落盘风险），用户已对整体方案点头。

## 允许动作与停止条件
批准仅允许本地实现与验证（V-004 装载目视另需空闲门授权，QCK-311 铁律：socket 双槽 busy:false 才可重启）。停止条件：node/cargo/fmt 任一回归、收集器段出现 diff、后端被触碰、pdim_add/针对面板逻辑被改动 → 停下回报。事实推翻前提记 SPEC_DEVIATION 退回评审。

## 时间估算
app.js 模板与表头约 15 分钟；dialog.js 委托与 colSpan 约 15 分钟；测试同步与新增约 25 分钟；回归（node+cargo+fmt+build）约 20 分钟；票面收口约 15 分钟。无外部等待（装载另单）。

## 验收
V-001 node --test tests/*.test.mjs 全绿（cwd crates/saobing-app/app，显式 glob，node v24；基线 254 pass＋新增），日志 /tmp/qck327-node.log。
V-002 cargo test --workspace --offline 全绿（仓库根；基线 660 passed/0 failed/1 ignored），日志 /tmp/qck327-cargo.log。
V-003 cargo fmt --check 零＋cargo build --offline exit0（brotli 重嵌），日志 /tmp/qck327-fmt.log、/tmp/qck327-build.log。
V-004 真机装载目视（弹窗每行 × 可删、删行连带面板、加行带按钮、弃用与确认保存行为不变）——required:true，本单无装载授权，预期未录前 transition VERIFIED 被拦、ledger 留 IMPLEMENTING 如实回报，装载收口另起空闲门装载单。
