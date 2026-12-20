Change: QCK-266
Version: v0.1
Spec-Hash: 4003673d1aa427985ce45f1b394256b5bfb7c43eb2d70c5b5da47481f00477ec

# QCK-266 · Design

## 实现方案
- 仓库：controller（`/home/zhanghaobing/骚冰控制器-rs`，branch main，基线 commit 065b78e＋未提交工作树）。
- 链路：删除入口（`app/app.js` 六处 `confirmDeleteBox`）→ `modal()` 组 payload → RPC `dialog_open`（Rust `main.rs`）→ 存 `DialogState` → 弹框页 `dialog.js::boot()` 调 RPC `dialog_get` → 渲染正文＋按钮，并按 `d.footerCheck` 在 `#dlg-btns` 最左插入复选框 → 点确定 `collect('delete_confirm')` → RPC `dialog_answer` 回值 → 调用点读 `hard` 分支删除。
- 前端三文件（app.js/dialog.js/style.css）已在未提交工作树落定；本单第 1 步补 Rust 侧断点：`main.rs` 三处（结构体字段／dialog_open 解析／dialog_get 回传）。其余为干净全量回归确认合并态＋本记录。

## REQ-001 实现与验证（A 复选框移到 #dlg-btns 最左）
- 位置：`app/app.js:622-627` `confirmDeleteBox` body 现为单段 `<p class="modal-msg">…</p>`，去掉原内联 `<label class="modal-hard"><input id="dlg_hard">…</label>`；opts 增 `footerCheck:{ id:'dlg_hard', label:'彻底删除（不进回收站，删除后无法还原）' }`。`app/app.js:579` `modal()` 把 `footerCheck: opts.footerCheck || null` 加进 `dialog_open` payload。`app/dialog.js:957` 起 `boot()` 在 `d.footerCheck` 为真时建 `label.modal-hard.bar-hard`（:962）＋同 id 复选框＋说明 `span`，`btns.insertBefore(lb, btns.firstChild)` 插到 `#dlg-btns` 最左。
- 边界：`d.footerCheck` 缺省／null／假值不插入，其它弹框渲染不变；6 个调用点共用此函数，改一处即覆盖。
- 验证：V-001/V-002/V-003；V-005（app.js `footerCheck: { id: 'dlg_hard'`）；V-004（app.js `footerCheck: opts.footerCheck || null`）；V-006（dialog.js `modal-hard bar-hard`）；V-007（dialog.js `btns.insertBefore(lb, btns.firstChild)`）。

## REQ-002 实现与验证（B 按钮靠右不变＋沿用现有色）
- 位置：`app/style.css:291` `.modal-btns` 保留 `justify-content:flex-end`（取消／确定靠右），增 `align-items:center`；新增 `:292` `.modal-btns .modal-hard { margin: 0 auto 0 0; }` 把复选框顶到最左；`.modal-hard` 原定义（:290 `color:#f3b4b4` 等）不改，浅色主题沿用现有色。按钮顺序／文案／`cls` 未动。
- 验证：V-008（style.css `align-items: center; gap: 10px` 在 `.modal-btns` 行）；V-009（style.css `.modal-btns .modal-hard { margin: 0 auto 0 0; }`）。

## REQ-003 实现与验证（C 采集口径 document 查询）
- 位置：`app/dialog.js:135` `collect('delete_confirm')` 由 `body.querySelector('#dlg_hard')` 改为 `document.querySelector('#dlg_hard')`，返回仍 `{ hard: !!(cb && cb.checked) }`；因复选框现挂在 `#dlg-btns` 容器（非 `body` 子树）内，须从 document 根查询才命中。取值规则与默认不变。
- 验证：V-006 之外的 `grep document.querySelector('#dlg_hard')`（V-010）。

## REQ-004 实现与验证（D main.rs footerCheck 全链路·第 1 步断点修正）
- 位置（本单第 1 步）：`main.rs:20` `struct DialogState` 增 `footer_check: serde_json::Value`（:12 结构体）；`dialog_open`（:102）在 script 之后 `let footer_check = p.get("footerCheck").cloned().unwrap_or(serde_json::Value::Null);`（:112-116），并入 `*g = Some(DialogState { …, footer_check, … })`（:144）；`dialog_get`（:210）data json 增 `"footerCheck": st.footer_check`（:215）。
- 断点说明：修正前三处皆缺 → 前端 `d.footerCheck` 恒 undefined → 底栏复选框不渲染；修正后 `dialog_open` 存、`dialog_get` 回，链路闭合。全库仅一处 `DialogState {` 构造（已核实），其它逻辑未动。
- 验证：V-011（main.rs `footer_check: serde_json::Value`）；V-012（main.rs `.get("footerCheck")`）；V-013（main.rs `"footerCheck": st.footer_check`）。

## REQ-005 实现与验证（E 守卫与回归）
- 静态守卫：见各 REQ 的 V-004..V-013（对 app.js/dialog.js/style.css/main.rs 逐点 fixed-string grep）。
- 回归：`cargo fmt --all -- --check`（V-001）、`cargo test --workspace`（V-002，341 passed／0 failed，业务用例数不变）、`cargo build -p saobing-app`（V-003，Finished）。
- 记录：`/tmp/qck268-diff.patch`、`/tmp/qck268-test.log`、`/tmp/qck268-build.log`、`/tmp/qck268-report.txt`。测试与记录无真实书名／人物／剧情。
- 运行态冒烟（不计入 VERIFIED 硬门）：重启后 `dialog_open` 携 `footerCheck` → `dialog_get` 确认 `data.footerCheck` 非 null → `dialog_answer` 关闭；`xwd`/`convert` 可用则截图。

## 影响与回滚
- 涉及：`crates/saobing-app/src/main.rs`（本单第 1 步三处）、`crates/saobing-app/app/{app.js,dialog.js,style.css}`（前端已落）。
- 兼容性：无磁盘 schema、无新 RPC、无业务删除语义变更；`footerCheck` 缺省时行为回退到「无底栏复选框」；`dialog_get` 多回一个字段对旧前端无害（忽略）。
- 回滚：`git checkout -- crates/saobing-app/src/main.rs crates/saobing-app/app/app.js crates/saobing-app/app/dialog.js crates/saobing-app/app/style.css` 回基线 065b78e（复选框回正文区、Rust 无字段）。

## 验证层次
- 本地静态：fmt check／全量 test／build／逐点 grep（V-001..V-013）。
- 运行态：重启 `saobing-controller.service` 后只读冒烟 `novel_job_status`/`style_job_status`＋`dialog_open`/`dialog_get`/`dialog_answer` 链路（不碰书数据）；忙碌 `busy=true` 则不重启不提交。
- 业务验收：真机点删观察底栏复选框观感与 `hard` 分支效果——本单未做，停在 VERIFIED，不 accept。
