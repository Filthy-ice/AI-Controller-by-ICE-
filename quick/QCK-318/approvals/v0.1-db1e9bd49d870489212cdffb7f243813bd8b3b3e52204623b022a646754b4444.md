# QCK-318 · 弹框灰窗竞态修复（loaded握手＋看门狗）＋针对列对齐

## 背景
用户间歇性报「点查看弹框整窗灰、文档从未绘制、只能 dock 右键关」，探针已证实（/tmp/probe-dialog/ 与 .qwen-progress/probe-dialog-gray.md）：运行时 WebKitGTK 2.52.6 首帧/加载竞态——dialog_open 隐藏建窗后同一轮内 show/place/present/focus，旧窗拆除与新 webview 初始化共享 WebProcess 相互干扰 → 间歇性整窗灰。已排除 brotli 内嵌资产缺失与 GDK_BACKEND 假线索。另：弹框针对列单元格无水平居中且按钮基线与文本不一致（水平＋垂直双错位）。

## 需求
### REQ-001: dialog_open 只建窗不显示（握手前置改造）
crates/saobing-app/src/main.rs：DialogState 增字段 loaded: bool、prev_label: Option<String>、width: f64、height: f64（放置兜底尺寸，类型跟随 place_dialog_over_main 的 fallback 参数）。dialog_open 臂：覆盖 DialogState 前记录 prev_label＝当前弹框 label；删除「关旧窗」块（原 :124-129，旧窗关闭移交 dialog_loaded）；建窗保持 visible(false)/decorations(false)/always_on_top(true)；删除建窗成功分支内的 place/show/place/set_icon 之外的 show/place/present/set_focus 显示动作，仅保留 set_icon 与 gtk set_icon_name 等无显示副作用步骤，返回 ok。
### REQ-002: 新命令 dialog_loaded（握手回执＝真正显示时点）
main.rs dialog_cmd 增 "dialog_loaded" 臂：state.id 匹配才处理（不匹配返回 ok:false 不动作）；置 loaded=true；窗口存在则 place_dialog_over_main（用 DialogState 存的 width/height 回退）→ show → present → set_focus；随后关 prev_label 旧窗（存在且 ≠ 当前 label 才关）并清 prev_label。幂等：已 loaded 再调＝no-op ok。路由：dialog_* 前缀在 cmd 命令入口统一进 dialog_cmd（非逐命令 invoke_handler 注册），dialog_cmd 匹配臂即注册点。
### REQ-003: 新命令 dialog_rekick（看门狗补救）
main.rs dialog_cmd 增 "dialog_rekick" 臂：state 匹配且 !loaded 且窗口存在 → place → show → present → set_focus → w.reload()；已 loaded → no-op ok；id 不匹配 → ok:false。reload 后 dialog.js boot 重跑会再报 dialog_loaded，握手链自愈。
### REQ-004: dialog_result 透传 loaded（三处透传铁律）
main.rs dialog_result 臂返回体增 loaded 字段：命中态返回 st.loaded；未命中（!ready）态同样返回 loaded:false（缺＝前端静默 undefined）。既有 ready/closed/id 不匹配语义一律不改。loaded 字段必须 DialogState 结构体＋dialog_open 初始化＋dialog_result 返回三处齐全。
### REQ-005: dialog.js boot 第一条语句报握手
crates/saobing-app/app/dialog.js boot()：**第一条语句**（先于 dialog_get，亦先于标题栏绑定）`call('dialog_loaded', { id }).catch(() => {});`。效果：即使 dialog_get 失败/挂起，骨架＋自绘关闭按钮也已可见可关（修掉「只能 dock 右键关」）。
### REQ-006: app.js modal 看门狗
crates/saobing-app/app/app.js modal()：dialog_open ok 后记 t0=Date.now()、rekicked=false；既有 120ms 轮询内 res.ok 且 !res.loaded 且非 ready/closed 时：!rekicked 且 now-t0>2500 → rekicked=true，call('dialog_rekick',{id})（仅一次）；rekicked 且 now-t0>6000 → clearInterval＋call('dialog_close',{id})＋toast('弹框加载失败，请重试',false)＋finish(null)。loaded=true 走原路径不变；ready/closed 原语义不变。
### REQ-007: style.css 针对列对齐
crates/saobing-app/app/style.css 规则 `.pdim-tbl td.pdim-tg, #pw-dim-table td.pw-dim-tg`（现 :1426）增 text-align: center;；新增规则 `.pdim-tbl td.pdim-tg .ibtn, #pw-dim-table td.pw-dim-tg .ibtn { vertical-align: middle; }`（.tg-txt 已 middle 不动）。两表（权力维度表＋确认弹框 pdim 表）同修。
### REQ-008: 新守卫＋全量回归
新增 crates/saobing-app/app/tests/qck318-dialog-load.test.mjs（源码级机械断言，照 qck315/316/317 先例，夹具零真实书名人名）：① dialog.js boot 内 dialog_loaded 调用位置先于 dialog_get；② app.js 看门狗常量 2500/6000、dialog_rekick 调用、toast 文案「弹框加载失败，请重试」齐全；③ main.rs dialog_open 臂内无 .show()、dialog_loaded 臂含 show＋关 prev、dialog_result 含 loaded、DialogState 含 loaded/prev_label、dialog_rekick 臂含 reload、新命令已进 dialog_cmd；④ style.css 针对列规则含 text-align: center 且 .ibtn vertical-align: middle 规则存在。回归：node --test 全绿＋cargo test --workspace --offline 全绿＋cargo fmt --check 零漂移＋cargo build --offline exit0（brotli 重嵌）。

## 验收
V-001 node --test tests/*.test.mjs 全绿（含新守卫 qck318，老守卫零回归），输出落 /tmp/qck318-node.log。
V-002 cargo test --workspace --offline 全绿（记 passed/failed/ignored）＋cargo build --offline exit0（brotli 重嵌，二进制 mtime＞源文件 mtime），输出落 /tmp/qck318-test.log 与 /tmp/qck318-build.log。
V-003 cargo fmt --check 零漂移，输出落 /tmp/qck318-fmt.log。
V-004 整机装载＋真机目视（点「查看」弹框不再整窗灰、首帧即见标题栏可关；慢加载时看门狗 rekick/超时 toast 生效；针对列表头与单元格水平居中、按钮与文本基线一致）——required:true：本单不装载（硬闸禁 restart/stop/kill，装载另单空闲门＝CHG-033＋QCK-317＋QCK-318 联合装载单），账本收口至 V-001..003，V-004 未录前 ledger 留 IMPLEMENTING 如实回报。

## 风险
risk_assessment: 全部 false（单仓桌面壳：main.rs 弹框命令时序改造＋前端两文件＋CSS 一文件＋守卫测试；无 RPC 契约/业务状态/数据库/配置/权限/个人数据/外部写/跨仓触碰；纯可逆。权衡已向用户说明：弹框出现晚约 100-200ms，换零灰窗）。
