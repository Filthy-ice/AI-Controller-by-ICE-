# QCK-266 · 删除确认弹框「彻底删除」勾选移至底栏最左＋footerCheck 全链路透传

## 原始意图与来源
- 2026-12-20 用户会话：「彻底删除不能放在这个提醒里面，得放在下面这个操作栏，放在最左边」。原删除确认弹框把「彻底删除（不进回收站，删除后无法还原）」复选框连同提示文案一起塞在正文区，视觉上像提醒的一部分；要求把它挪到底部操作栏（取消／确定那一行）的最左，取消／确定仍靠右。
- 前端改动已落工作树（未提交）：`app/app.js`（modal payload 增加 `footerCheck` 透传，`confirmDeleteBox` 正文去掉内联复选框、改由 `opts.footerCheck` 声明）、`app/dialog.js`（`collect('delete_confirm')` 查询根由 `body` 改为 `document`；`boot` 在 `#dlg-btns` 最左 `insertBefore(label, btns.firstChild)` 插入 `label.modal-hard.bar-hard`）、`app/style.css`（`.modal-btns` 加 `align-items:center`，新增 `.modal-btns .modal-hard { margin: 0 auto 0 0; }`）。
- 断点（本单第 1 步修正）：Rust 侧 `crates/saobing-app/src/main.rs` 的 `DialogState`（:12）无 `footer_check` 字段，`dialog_open`（:102）不解析 `footerCheck`，`dialog_get`（:210）回包 data 不含 `footerCheck`；前端 `d.footerCheck` 永远 undefined → 底栏复选框不渲染。修正为字段＋透传＋回传三处。
- 本规格全脱敏：只用「删除确认弹框／第N章／保存点／人物表」等通用词，不含任何真实书名、人物、剧情。

## 目标与非目标
- 目标：删除确认弹框（`app.js` 六处共用 `confirmDeleteBox`）的「彻底删除」复选框从正文区移到 `#dlg-btns` 底部操作栏最左；取消／确定仍靠右；hard 采集口径不变（仍按复选框是否勾选得出 `hard` 布尔，仅查询根由 `body` 改 `document`）；`footerCheck` 经 `dialog_open → DialogState → dialog_get` 全链路透传；浅色主题沿用现有 `.modal-hard` 颜色，不新增配色。
- 非目标：不改删除的实际业务语义（进回收站 vs 彻底删除的分支由调用点照旧读取返回的 `hard` 决定）；不改按钮顺序、文案与 `collectKind`；不改其它弹框类型的渲染（仅当 `d.footerCheck` 为真才插底栏复选框）；不改 `.modal-hard` 的颜色定义；不新增 RPC；不 accept。

## 事实与假设
| 标签 | 结论 | 来源 / commit / 环境 / 时间 |
|---|---|---|
| VERIFIED_CODE | `confirmDeleteBox` 全文只有一处定义（`app/app.js:622`），被 6 处调用（`:2924/:3070/:3248/:3510/:4338/:4348`），本单只改这一处定义即覆盖全部删除确认入口。 | 工作树，2026-12-20 |
| VERIFIED_CODE | 正文去内联框：`confirmDeleteBox` 的 body 现为单段 `<p class="modal-msg">…</p>`，不再含内联 `<label class="modal-hard">`；复选框改由 `opts.footerCheck = { id:'dlg_hard', label:'彻底删除…' }` 声明（`app/app.js:622-627`）。 | 本单工作树改动，2026-12-20 |
| VERIFIED_CODE | modal 透传：`modal()` 在 `dialog_open` payload 里加 `footerCheck: opts.footerCheck || null`（`app/app.js:579`）。 | 同上 |
| VERIFIED_CODE | 底栏插入：`dialog.js` `boot()` 取 `btns = $('dlg-btns')`（:957），当 `d.footerCheck` 为真时建 `label.modal-hard.bar-hard`（:962）内含同 id 复选框与说明文字，`btns.insertBefore(lb, btns.firstChild)` 插到最左（先于按钮）。 | 同上 |
| VERIFIED_CODE | 采集口径不变：`collect('delete_confirm')` 现用 `document.querySelector('#dlg_hard')`（`app/dialog.js:135`），仍返回 `{ hard: !!(cb && cb.checked) }`；因复选框挂在按钮栏而非 body 容器，查询根从 `body` 改 `document`。 | 同上 |
| VERIFIED_CODE | 样式：`.modal-btns` 增 `align-items:center`（`app/style.css:291`），新增 `.modal-btns .modal-hard { margin: 0 auto 0 0; }`（:292）把复选框顶到最左；取消／确定的 `justify-content:flex-end` 未动；`.modal-hard` 原颜色定义（:290 `color:#f3b4b4`）未改。 | 同上 |
| VERIFIED_CODE（本单第 1 步修正） | Rust 三处：`DialogState` 加 `footer_check: serde_json::Value`（`main.rs:20`）；`dialog_open` 取 `let footer_check = p.get("footerCheck").cloned().unwrap_or(Value::Null)`（:112-116）并存入结构体字面量（:144）；`dialog_get` data 增 `"footerCheck": st.footer_check`（:215）。全库仅此一处 `DialogState {` 构造。 | 本单改动，2026-12-20 |
| VERIFIED_CODE | 干净回归合并态：`cargo fmt --all -- --check` 通过；`cargo test --workspace` 341 passed／0 failed；`cargo build -p saobing-app` Finished（本机日志 `/tmp/qck268-test.log`、`/tmp/qck268-build.log`）。 | 本机 2026-12-20 |
| ASSUMPTION | 真机浅色／深色主题下底栏复选框的实际观感、勾选后调用点按 `hard` 分支删除的效果，需重启后真机点删确认；本单只到 VERIFIED，冒烟仅验弹框链路渲染。 | 假设，2026-12-20 |

## 行为与验收
### REQ-001: 「彻底删除」复选框从正文区移到底部操作栏最左
WHEN 前端打开删除确认弹框（六处共用 `confirmDeleteBox`）THEN 软件 SHALL 不在正文区渲染「彻底删除」内联复选框，正文只留提示文案；SHALL 由 `opts.footerCheck`（含 `id` 与 `label`）声明该复选框，并在弹框底部按钮栏 `#dlg-btns` 的最左位置（`insertBefore(label, btns.firstChild)`，先于取消／确定按钮）插入带相同 `id`、`label.modal-hard.bar-hard` 样式的复选框与说明文字；WHEN `d.footerCheck` 缺省或为假 THEN SHALL NOT 插入底栏复选框（其它弹框渲染不变）。

### REQ-002: 取消／确定靠右不变且浅色主题沿用现有色
WHEN 底栏同时含复选框与按钮 THEN `.modal-btns` SHALL 保持 `justify-content:flex-end` 使取消／确定靠右，SHALL 以 `align-items:center` 垂直居中并以 `.modal-btns .modal-hard { margin:0 auto 0 0 }` 将复选框顶到最左；SHALL NOT 改动 `.modal-hard` 既有颜色定义（浅色主题沿用 `#f3b4b4` 等现有取值），SHALL NOT 新增配色或改变按钮顺序、文案、`cls`。

### REQ-003: hard 采集口径不变（查询根 body→document）
WHEN 用户点「确定」并采集 `delete_confirm` THEN 软件 SHALL 仍以 `#dlg_hard` 复选框是否 `checked` 得出 `{ hard: <bool> }`，语义与移动前一致；因复选框现渲染在按钮栏容器（非 `body` 子树）内，`collect('delete_confirm')` 的查询根 SHALL 由 `body.querySelector` 改为 `document.querySelector`；SHALL NOT 改变 `hard` 的取值规则或默认（未勾选为 false）。

### REQ-004: footerCheck 经 dialog_open→DialogState→dialog_get 全链路透传
WHEN 前端 `dialog_open` 携带 `footerCheck`（对象或 null）THEN Rust `dialog_open` SHALL 读取 `p.get("footerCheck")`，缺省存 `serde_json::Value::Null`，写入 `DialogState.footer_check`；WHEN 前端 `dialog_get` THEN 回包 data SHALL 含 `"footerCheck": st.footer_check`，供弹框页据此渲染底栏复选框；SHALL NOT 改变 `title/html/buttons/theme/script` 既有字段与其它 RPC 语义；本单第 1 步修的就是此断点（此前无该字段，`d.footerCheck` 恒 undefined）。

### REQ-005: 守卫测试与干净回归
WHEN 跑工作区测试 THEN 软件 SHALL 通过 `cargo fmt --all -- --check`、`cargo test --workspace`（341 passed／0 failed，业务用例数不变）、`cargo build -p saobing-app`（Finished）；SHALL 有逐点源串守卫断言 `footerCheck` 在 app.js（modal payload、confirmDeleteBox opts）／dialog.js（document 查询、bar-hard 插入）／style.css（align-items、margin）／main.rs（结构体字段、dialog_open 解析、dialog_get 回传）各出现；既有基线 SHALL NOT 回归；测试与记录 SHALL NOT 出现真实书名、人物名或剧情正文。

## 未决问题
- 真机点删时底栏复选框在浅色／深色主题的观感、勾选「彻底删除」后是否确实不进回收站（调用点分支），需重启后人工确认；本单只到 VERIFIED，冒烟只验弹框链路渲染，不 accept。

## 允许动作与停止条件
- 本地修改（本单仅 `main.rs` 三处＋前端三文件已在未提交工作树）、格式化、离线测试、构建、写本 SDD 记录、重启本机服务与只读冒烟、按用户授权提交推送。
- 不 kill 8083/8089；不触发真机删除／导入操作；冒烟弹框必须关掉；忙碌检查任一 `busy=true` 时不重启不提交并停下回报。
- `./sdd validate` 若因未到 ACCEPTED 阻断推送，按实回报，不伪造 accept。

## 时间估算
- 开发 0.1 人时（第 1 步 main.rs 三处）；验证 0.4 人时（fmt／全量回归／build／重启冒烟＋截图）；SDD 记录 0.3 人时；真机点删验收不计入本单。
