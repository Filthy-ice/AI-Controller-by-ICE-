Change: QCK-318
Version: v0.1
Spec-Hash: db1e9bd49d870489212cdffb7f243813bd8b3b3e52204623b022a646754b4444

# QCK-318 · Design

## 实现方案
单仓 controller（本仓库），branch main，基线 HEAD=a8b1c00（CHG-033）。根因＝dialog_open 同轮「拆旧窗＋建新窗＋显示」三步挤在同一 WebProcess 生命周期窗口里，WebKitGTK 2.52.6 首帧竞态间歇性灰窗。方案＝握手延后：Rust 建窗不再显示，弹框文档 boot 后第一条语句自报 dialog_loaded，由该命令统一做 place/show/present/focus＋关旧窗；主窗 modal 轮询加双档看门狗（2500ms 未握手 rekick+reload，6000ms 仍未握手则关窗＋toast＋finish(null) 自愈）。改动面＝main.rs（DialogState＋dialog_open/loaded/rekick/result 四臂）＋dialog.js（boot 一行）＋app.js（modal 看门狗）＋style.css（针对列两规则）＋新守卫测试。不动 Cargo.toml、不装载不重启。

## REQ-001 实现与验证
main.rs:13-24 DialogState 结构体尾增 `loaded: bool, prev_label: Option<String>, width: f64, height: f64`。dialog_open 臂（现 :108-215）：width/height 解析后，`let prev_label = cur_dialog_label();` 记录旧 label；删除 :124-129 关旧窗块（注释同步说明移交 dialog_loaded）；`*g = Some(DialogState { ..., loaded: false, prev_label, width, height })`（:142-153 初始化补全，三处透传铁律之二）；Ok(w) 分支（:191-209）删 place×2/show/present/set_focus，仅保留 `set_icon(window_icon())` 与 linux cfg 下 `gw.set_icon_name(...)`（删 gw.present()），返回 ok:true。Err 分支回滚语义不改。验证：守卫断言 dialog_open 臂源码无 `.show()`；编译通过。

## REQ-002 实现与验证
main.rs dialog_cmd 增 "dialog_loaded" 臂（放 dialog_get 之后）：锁内 match state——id 不匹配返回 ok:false；st.loaded 已 true 返回 ok:true（幂等 no-op）；否则置 loaded=true，克隆 label/width/height，取走并清 prev_label（同锁内置 None，防重复关）。锁外：窗口存在 → `place_dialog_over_main(app, &w, (width, height))`（show 前兜底定位防闪角落）→ `show()` → 再 place 一次（realize 后精确定位，沿用原双 place 口径）→ linux cfg `gw.present()` → `set_focus()`；随后 prev_label 存在且 ≠ 当前 label 且窗口存在 → `close()`。路由无需动 invoke_handler：main.rs:493 `name.starts_with("dialog_")` 前缀统一进 dialog_cmd，dialog_cmd 匹配臂即注册点（现场 re-grep 推翻简报「逐命令注册进 invoke_handler 与 run_dispatch 白名单」的措辞——dialog_* 系列本就不在那两处逐条登记）。验证：守卫断言该臂含 show 与 prev 关闭逻辑。

## REQ-003 实现与验证
main.rs dialog_cmd 增 "dialog_rekick" 臂：锁内 id 匹配且 !loaded → 取 label/width/height；已 loaded → ok:true no-op；不匹配 → ok:false。锁外窗口存在 → place → show → present → set_focus → `w.reload()`（tauri WebviewWindow::reload，重载后 boot 重跑再报 dialog_loaded，链自愈）。验证：守卫断言该臂含 reload；cargo 编译通过。

## REQ-004 实现与验证
main.rs dialog_result 臂（:256-273）：命中态 json! 增 `"loaded": st.loaded`；未命中态（`_` 分支）增 `"loaded": false`。ready/value/events/closed 既有键与语义零改动。三处透传铁律（结构体/open 初始化/result 返回）由守卫③逐处断言，缺一即红。验证：守卫断言 dialog_result 臂含 loaded。

## REQ-005 实现与验证
dialog.js:1316 `async function boot()` 函数体第一行插 `call('dialog_loaded', { id }).catch(() => {});`（先于标题栏绑定与 :1334 dialog_get；catch 吞掉确保后续骨架逻辑照跑）。验证：守卫断言 boot 源码切片内 indexOf('dialog_loaded') < indexOf('dialog_get') 且为其后第一条语句。

## REQ-006 实现与验证
app.js modal()（:699 起）：dialog_open ok 判后（:733 前）加 `let t0 = Date.now(); let rekicked = false;`；:735 setInterval 回调在既有 `if (res.ready) ... else if (res.closed) ...` 链尾追加 `else if (res.ok && !res.loaded) { const now = Date.now(); if (!rekicked && now - t0 > 2500) { rekicked = true; call('dialog_rekick', { id }).catch(() => {}); } else if (rekicked && now - t0 > 6000) { clearInterval(timer); call('dialog_close', { id }).catch(() => {}); toast('弹框加载失败，请重试', false); finish(null); } }`。ready/closed/事件泵路径不动。验证：守卫断言 2500/6000/rekick/toast 文案四要素齐全。

## REQ-007 实现与验证
style.css:1426 行规则 `.pdim-tbl td.pdim-tg, #pw-dim-table td.pw-dim-tg` 体内增 `text-align: center;`；紧随其后新增规则 `.pdim-tbl td.pdim-tg .ibtn, #pw-dim-table td.pw-dim-tg .ibtn { vertical-align: middle; }`。:1427 .tg-txt 规则不动。验证：守卫断言两规则存在。

## REQ-008 实现与验证
新增 tests/qck318-dialog-load.test.mjs：readFileSync ../main.rs ../app/dialog.js ../app/app.js ../style.css，源码切片机械断言四组（口径见 Spec REQ-008），夹具零真实书名人名。全量回归：cd crates/saobing-app/app && node --test tests/*.test.mjs（/tmp/qck318-node.log）；仓库根 cargo test --workspace --offline（/tmp/qck318-test.log）、cargo fmt --check（/tmp/qck318-fmt.log）、cargo build --offline exit0（/tmp/qck318-build.log，brotli 重嵌记 mtime）。

## 影响与回滚
影响面＝弹框出现时序（晚约 100-200ms，换零灰窗——已向用户说明）＋针对列观感；dialog_answer/emit/drag/resize/fit/close 语义不动；主界面其余命令链零触碰。回滚：git revert 本票提交。CHG-033 改动全保留不回归。

## 验证层次
本地 node/cargo/fmt/build 全量（V-001..003 record）；V-004 整机装载＋真机目视 required:true——本单不装载（硬闸禁 restart/stop/kill，装载另单＝CHG-033＋QCK-317＋QCK-318 联合装载单），账本收口至 V-001..003，V-004 未录前 ledger 留 IMPLEMENTING 如实回报。
