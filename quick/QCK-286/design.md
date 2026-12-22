Change: QCK-286
Version: v0.1
Spec-Hash: df85e07119d130367c11be5c3fc7c6e97b2c37fde2c43caf6ee10c82f1a2ddd1

# QCK-286 设计与实现要点

## 总览
- 改动文件仅 4 个：crates/saobing-app/app/app.js（formBox 扩展＋导入表单字段改造）、crates/saobing-app/app/dialog.js（runBuiltin 新增 key mf_deps）、crates/saobing-app/app/style.css（.mf.switch 与 .mf[hidden] 规则＋light 主题）、crates/saobing-app/src/main.rs（纯新增 dialog_fit op 分支）。
- 折叠机制＝渲染期属性（data-dep/hidden）＋弹框内置脚本同步（change 监听）＋后端程序化改窗高（dialog_fit）。整条链只碰显示层。
- CSP 约束：dialog.js 运行于 script-src 'self'，禁 eval/new Function/内联 onclick，交互一律走 runBuiltin 的 key 分发，故折叠逻辑放 dialog.js 新 key mf_deps，而不是行内事件。

## collect 不改的理由
collect('mf')（dialog.js:68-78）按 `[id^="mf_"]` 遍历 DOM 收值，checkbox 取 checked、其它取 value，与元素是否 hidden 完全无关。隐藏字段仍在 DOM 中，提交值原样保留——这正好满足 REQ-003「折叠仅影响显示」。若改 collect 反而引入「隐藏＝不提交」的新语义，连带后端要补默认值分支，扩大改动面并触碰 QCK-284 已验收的门控链。故本单显式禁止改 collect，并用静态守卫验证其字节未动。

## REQ-001 实现与验证
- app.js formBox 新增 type:'switch' 分支，markup 复用 .sw：label.mf.switch > span(短标签) + span.sw > input[type=checkbox]#mf_cont + span.sw-track。
- style.css 在 .mf.check 之后新增 `.mf.switch { flex-direction: row; align-items: center; justify-content: space-between; gap: 10px; color: #d4e3f7; }`、`.mf.switch > span:first-child { flex: 1 1 auto; }`、`.mf.switch .sw { flex: none; }`；.sw 本体（:1146-1152）一字不动。
- 验证：V-002 静态 grep（sw-track、type: 'switch'）；真机观感交用户（REQ-007）。

## REQ-002 实现与验证
- app.js 导入表单字段数组重排：path/name/genre/cont(switch)/idea/requirements/memory/allow_same_day/styleprofile/nocache；idea/memory/allow_same_day/styleprofile/nocache 五项加 `dep: 'cont'`。
- formBox 渲染时对带 dep 字段输出 `data-dep="cont"`，并按 fields 中该 key 的 value（cont 默认 true）计算初始 hidden；打开表单即全展开，关一下开关触发折叠。
- dialog.js runBuiltin 链尾新增 `else if (key === 'mf_deps')`：对每个 [data-dep] 找 `#mf_<dep>`，change 时 syncAll（el.hidden = !cb.checked）＋fit；初始化先同步一次并延时 fit 一次。
- formBox 调用处仅导入表单传第三参 `{ script: 'mf_deps' }`；modal opts.script 已有透传链（app.js:581）。
- 验证：V-002 grep（data-dep、script: 'mf_deps'、mf_deps 分支）。

## REQ-003 实现与验证
- 不改 dialog.js collect('mf')；不改 app.js 提交映射行（memory: f.memory, reread: f.memory, cont: f.cont, allow_same_day: f.allow_same_day, styleprofile: f.styleprofile, nocache: f.nocache）。
- 后端不动：cont=false 时 idea/requirements「本次不用但会保存」由 QCK-284 链保证，本单零后端语义改动。
- 验证：V-003 命令 grep collect 关键行与映射行原文仍在；`key: 'requirements'` 行不含 dep。

## REQ-004 实现与验证
- formBox 全分支 label 统一注入 `title="${esc(f.tip)}"`（tip 缺省不加属性）。
- 导入表单短标签：续写想法（可留空）/本书写作要求（硬性规定）/导入时逐章重读（推荐）/首章计划允许同一天/提取文笔文风（推荐）/忽略缓存，重新提取；完整原文说明进 tip。
- idea/requirements tip 的「不勾下面的续写开关时本次不用…」改为「关掉上面的续写开关时本次不用…」，与开关新位置（两字段上方）和新形态一致。
- 验证：V-002 grep tip 短标签与「上面的续写开关」措辞。

## REQ-005 实现与验证
- main.rs 在 dialog_resize 之后新增 `"dialog_fit"` 分支：`h = p["h"].as_f64()`；cur_dialog_label() 取窗口；`inner_size()/scale_factor()` 换算保持逻辑宽度不变；`set_size(tauri::LogicalSize::new(w_logical, h.clamp(300.0, 1000.0)))`；返回 {"ok":true}。纯新增，无删行。
- dialog.js mf_deps 的 fit()：chrome = window.innerHeight - document.body.clientHeight；h = body.scrollHeight + chrome + 24（scrollHeight 已含 padding）；call('dialog_fit',{h})。
- formBox 初始高度改用可见字段数（visFields.length）与 visFields.some(textarea) 计算。
- 验证：V-001 node 语法＋cargo build（dialog_fit 编译通过）；V-002 grep main.rs "dialog_fit" 与 .mf[hidden] 规则；真机无空白观感交用户。

## REQ-006 实现与验证
- 禁止项落实：collect 不改、提交映射不改、novel 后端 .rs 零改动、开新书表单与其它 formBox 调用不动（boxOpts 为可选第三参，缺省 `modal` 传 script:''，行为与原一致）。
- 不新增任何书级标志位/落盘：本单改动全部在弹框显示层。
- 边界：main.rs 属 app 层通用 op，不在 novel 后端范围；diff 性质用 V-003 的「main.rs numstat 删除行=0」机械守卫＋证据文件中的 git diff --name-only 清单佐证（工作区中 crates/saobing-core 下的既有改动属 QCK-285 基线，不由本单产生，本单证据链不触碰其内容）。
- 局限（如实声明）：脱敏 grep 不能证明 core 既有未提交改动与本单无关的归属，归属依据是本单改动文件清单（4 个文件）与基线 git status 快照比对，已写入 spec 原始意图一节。

## REQ-007 实现与验证
- 验证登记：V-001（node --check ×2 ＋ cargo build --offline -p saobing-app）、V-002（开关/折叠/提示静态标记）、V-003（collect 与映射未改＋requirements 无 dep＋dep:'cont' 计数=5）、V-004（单据门禁静态记录，source=/tmp 日志与静态证据文件）。
- 全仓 ./sdd validate 因其它 VERIFIED 单 tree_hash 过期为红，属后续提交片既定动作，本单只保证 QCK-286 单卡绿，并在 V-004 摘要中注明。
- 脱敏：验证与证据只引用代码行与结构词；不含书名、人物名、章节文本；不读写用户书目录。
- 真机业务验收（弹框开关形态/折叠/高度）待用户界面观察，本单不重启服务。
