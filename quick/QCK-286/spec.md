# QCK-286 · 导入续写开关改滑动开关并按开关折叠续写字段

## 原始意图与来源
- 2026-12-22 用户原话（看着导入小说弹框）：「没有开关啊？关着的时候下面这一坨除了类型只留必须要遵守的要求。而且开关需要是类似于左右移动按钮的那种。」
- 解读：导入表单的「续写开关」现为普通勾选框且关闭时下方字段不收起；用户要求 (a) 改成左右滑动的滑动开关形态，(b) 关闭时折叠续写相关整块字段，只留必要项（书名/类型/开关/本书写作要求等）。
- 后端 cont 语义已在 QCK-284 修好（cont=false 只跳过续写类步骤，落盘与保存语义不变）。本单**只改前端呈现＋一个弹框自适应高度的后端 op**，不改任何 novel 后端业务语义、不新增书级标志位。
- 基线（本仓 controller，开工前核对）：
  - formBox 位于 crates/saobing-app/app/app.js:633（type 分支 textarea/check/select/默认），modal 在 :553，opts.script 透传 dialog_open（:581）。
  - 导入表单字段数组 app.js:3111-3122（path/name/genre/idea/requirements/memory/cont/allow_same_day/styleprofile/nocache），提交映射 app.js:3129（memory/reread/cont/allow_same_day/styleprofile/nocache）。
  - dialog.js collect('mf') 在 :68-78（按 [id^="mf_"] 收值，checkbox 取 checked，与可见性无关）；runBuiltin 按 key 分发内置脚本（CSP script-src 'self'，禁 eval/内联 onclick），分发点 :1070-1081。
  - style.css：.mf/.mf.check 在 :293-297，light 主题 .mf.check 在 :788；现成滑动开关样式 .sw/.sw-track 在 :1146-1152（此前无人使用，本单直接复用）。
  - main.rs dialog_resize op 在 :276-295（只有交互式拖拽 resize，无程序化设尺寸）。

## 目标与非目标
- 目标：导入表单续写开关改为左右滑动开关（复用 .sw），位置移到「类型（可选）」之后；关闭时折叠 idea/memory/allow_same_day/styleprofile/nocache 五字段，只留已选文本文件/书名/类型/开关/本书写作要求；打开时恢复全部字段。
- 目标：折叠只影响显示；隐藏字段的值照常提交与保存；冗长标签改短标签＋悬停提示（title）；弹框高度随折叠自适应不留大片空白（新增 dialog_fit op）。
- 非目标：不改 collect('mf')；不改提交映射与 novel 后端 .rs（main.rs 只加 dialog_fit）；不新增书级「是否续写/是否规划过」标志位；不动开新书表单与其它 formBox 调用；不删 .sw 现有样式；本单不提交、不推送、不重启服务与界面、不跑全量回归、不读写任何真实书稿内容。

## 事实与假设
| 标签 | 结论 | 来源 / commit / 环境 / 时间 |
|---|---|---|
| VERIFIED_CODE | collect('mf') 按 DOM 中 [id^="mf_"] 元素收值，与 hidden/可见性无关，隐藏字段提交值不受影响 | dialog.js:68-78，基线 bfe4cdb，2026-12-22 |
| VERIFIED_CODE | modal 已支持 opts.script 透传给 dialog_open，dialog.js boot 会按 script key 分发 runBuiltin 内置脚本 | app.js:580-581、dialog.js:1070-1081，基线 bfe4cdb |
| VERIFIED_CODE | .sw/.sw-track 滑动开关样式已存在且未被任何 markup 使用，可直接复用；.mf 为 display:flex，会盖过 UA 的 [hidden]{display:none}，需补 .mf[hidden] 规则 | style.css:1146-1152、:293，基线 bfe4cdb |
| VERIFIED_CODE | main.rs 弹框 ops 通过 cur_dialog_label() 取当前弹框窗口，dialog_resize 同款模式可复制用于 dialog_fit | main.rs:268-295，基线 bfe4cdb |
| ASSUMPTION | 弹框高度自适应算法 h = dlg-body.scrollHeight + (window.innerHeight - document.body.clientHeight) + 24 在 dark/light 两主题下误差可接受；clamp 由后端兜底（300..1000） | 推断，2026-12-22，真机观感交用户验收 |

## 行为与验收
### REQ-001: 续写开关为滑动开关形态
导入表单 cont 字段 SHALL 采用 type:'switch'；formBox 渲染 SHALL 输出 `<label class="mf switch"><span>短标签</span><span class="sw"><input type="checkbox" id="mf_cont"><span class="sw-track"></span></span></label>` 结构，复用 style.css 现成 .sw/.sw-track 样式（:1146-1152），SHALL NOT 新造开关样式体系；整行 label 可点即切换。开/关视觉为滑轨左右滑动。

### REQ-002: 开关位置与关闭折叠范围
cont 字段 SHALL 位于 genre（类型（可选））之后、idea 之前。关闭开关时 SHALL 隐藏 idea/memory/allow_same_day/styleprofile/nocache 五个字段，可见字段 SHALL 只剩：已选文本文件、书名、类型（可选）、续写开关、本书写作要求。重新打开时全部字段 SHALL 恢复显示。折叠 SHALL 由 formBox 渲染的 data-dep 属性与 dialog.js 内置脚本 mf_deps 驱动（监听 #mf_<dep> 的 change，同步 hidden 属性），初始渲染即按依赖开关默认值定可见性与初始高度。

### REQ-003: 折叠仅影响显示，提交与保存语义不变
collect('mf') SHALL NOT 改动，隐藏字段值 SHALL 照常提交；导入提交映射（memory/reread/cont/allow_same_day/styleprofile/nocache）SHALL NOT 改动。关掉开关时续写想法与本书写作要求「本次不用但会保存，之后续写仍可用」的既有语义（QCK-284 口径）SHALL 不变；后端各步骤的 cont 门控 SHALL NOT 因本单改变。

### REQ-004: 短标签＋悬停提示
formBox 字段 SHALL 支持 tip 属性，对全部 type 在 label 上加 `title="${esc(f.tip)}"`。导入表单七个说明冗长的字段 label SHALL 缩短，原文完整说明 SHALL 移入悬停提示；idea 与 requirements 的 tip 中「不勾下面的续写开关」措辞 SHALL 改为「关掉上面的续写开关」（开/关措辞与滑动开关形态一致，且开关现位于其上方）。

### REQ-005: 弹框高度随折叠自适应
main.rs SHALL 新增 dialog_fit op：取 cur_dialog_label() 的窗口，保持宽度（逻辑像素）不变，按参数 h（clamp 300..1000）set_size(LogicalSize)，返回 {"ok":true}。mf_deps 每次同步可见性后 SHALL 调用 dialog_fit，h = dlg-body.scrollHeight + chrome（window.innerHeight - document.body.clientHeight）+ 24。formBox 初始高度 SHALL 按「初始可见字段数」与可见字段中是否含 textarea 计算。关闭开关后弹框 SHALL 不保留大片空白。

### REQ-006: 不改后端语义、不新增书级标志位
本单 SHALL NOT 改任何 novel 后端 .rs 与 novel 前端提交语义；main.rs 的改动 SHALL 仅为纯新增 dialog_fit 分支（对 main.rs 的 diff 删除行数＝0）。SHALL NOT 新增书级「是否续写/是否 AI 规划过」标志位或落盘动作。开新书表单与其它 formBox 调用 SHALL 不受影响（第三参 boxOpts 为可选，缺省行为与原先一致）。

### REQ-007: 验证与脱敏
V-001..V-003 SHALL 以可执行命令登记并跑通（node 语法检查、cargo build、静态 grep 证据、collect/映射不变守卫）；V-004 为单据门禁静态记录。全部证据 SHALL 只含代码与脱敏结构信息，不含真实书名、人物名、章节正文、书稿计划。真机弹框观感（开关形态、折叠/展开、高度自适应）由用户界面验收，本单不重启服务与界面。

## 未决问题
无阻塞问题。开关默认值维持 cont=true（与 QCK-284 一致），弹框打开即为全字段展开态。

## 允许动作与停止条件
批准仅允许本地前端/后端 op 设计、实现与验证（local-delivery）。不部署、不推送、不重启服务、不动用户书数据。若发现折叠会实际丢失提交值（推翻 REQ-003 前提），记录 SPEC_DEVIATION 退回评审，不自行改 collect。

## 时间估算
前端改造＋Rust op＋样式约 1 小时；验证与单据门禁约 0.5 小时；无外部等待。真机观感验收为用户时间，不计入开发。
