# QCK-335 · 装备栏 UI 页面（两级一页＋双向跳转＋手改优先＋受控词表）

## 原始意图与来源
用户 2026-12-28 逐条确认装备槽位口径基线（.qwen-progress/slot-rule.md:55-64），UI 部分明确另立票。2026-12-29 用户睡前指令：「你做完B，就做C。……我想看到完整的实现。」＝全链授权。前置票 QCK-334（数据链）提供 slots 数据结构与 RPC（cast_view 槽位段/cast_save slots 载荷/cast_slots_reextract 差异返回）。权威设计＝.qwen-progress/slot-bc-lead.md「C 设计成稿」节。本票＝C（前端装备栏页面）。

## 目标与非目标
目标：①「装备栏」第四子标签（data-sub="slots"），两级一页：上半区书级槽位定义表行内可编辑（槽位名/容量/设定出处/备注/适用人物＋例外行编辑入口），下半区单人物占用视图（人物选择器＋占用格子点击即改＋三态显示 占用(物品名)/空/？）＋非槽位携带区（slot 空的物品列表）；②互斥徽标是容量派生视图（cap==1→「互斥」、cap>1→「可共享 N」、cap==0→「不限」），不可独立编辑、无开关字段；③受控词表：物品的槽位注记与格子弹层用下拉选槽位名（select/datalist），杜绝手滑造新名；④手改优先：页面即编辑器，手改行打 man:true 写回同一份数据（cast_save slots 载荷）；重提取走 novel_job kind "cast_slots_reextract"→差异文本＋预览表（slots_preview，REQ-002 后端最小增量）过目→确认才 cast_save 合并（man 行后端已保护，前端展示差异时标注），取消走 cast_slots_preview_drop 零写入；⑤跳转改造：人物行「包」按钮（data-itembag）改落装备栏并选中该人物；物品页降二级入口；格子物品名→物品页定位该物品详情；物品页行加占用人物回链，双向通。
非目标：后端只允许 REQ-002 列明的重提预览通道最小增量（slots.rs 预览文件读写＋cast_view 加 slots_preview 键＋cast_slots_preview_drop 路由＋cast_save slots 分支成功后清预览文件），其余后端行为零改动（发现别的缺口→停下回报）；老书迁移（无槽位文件→全？＋非槽位区照现有状态卡数据渲染）；PLAN_STATE_COMPAT_RULE/n15/九词 nrole 语义零改动；文笔库表零触碰。
仓库范围：controller（前端 crates/saobing-app/app/index.html、app.js、style.css；node 测试 tests/*.test.mjs；后端最小增量 crates/saobing-core/src/cast/slots.rs、crates/saobing-app/src/cast_ui.rs、src/lib.rs、src/novel_ui.rs 如需）。行号为快照（QCK-334 收口后 HEAD），落盘前现场 re-grep。

## 事实与假设
| 标签 | 结论 | 来源 / commit / 环境 / 时间 |
|---|---|---|
| FACT | 子标签定义 index.html:213-215（data-sub="cast"/"fac"/"items"），第四标签照此加 | 侦察单 a005173f |
| FACT | app.js：loadCastFile :6419（call('cast_view')）、renderCastEditors :6781、renderFactionEditors :7324、renderItemsEditors :7484（三编辑器样板）、保存 :7934 call('cast_save')、items 载荷组装 :7632、facs 载荷 :7788、人物行「包」按钮 data-itembag :6795/:6854-6861（itemsBagFilter :669 过滤机制） | 侦察单实测 |
| FACT | QCK-334 as-built（leader 逐行审毕 ac4c2f4）：cast_view 顶层键 slots/slot_exc/slot_occ/slots_exists/slots_note/slots_warnings/slots_view_text（cast_ui.rs:73-75）；cast_save 收可选 slots 载荷 {slots,exc,occ,note?}，键缺省跳过（旧前端兼容单测在案）；重提＝novel_ui.rs:1156 novel_job kind "cast_slots_reextract"，job 通道只回字符串，差异文本在 slots.rs:971-987（「未合并，过目后保存才生效」「手动行 N 条未比对」），提议行不下发——合并缺口由本票 REQ-002 预览通道补齐；行结构 slots{name,cap,src,note,who[],man?}/exc{who,slot,cap,man?}/occ{who,slot,state,item,man?}，state ∈ occ/empty/unknown，cap 0＝不限 | leader diff 审阅 2026-12-29 |
| FACT | 前端 brotli 编译期嵌入：build.rs 不监视 app/，前端票装载必须 cargo clean -p saobing-app；验证以 target/debug/build/*/out/tauri-codegen-assets 解包 sha256 比对源文件（明文 grep 前端串是假阴性） | 项目记忆＋QCK-332 实测 |
| FACT | 回归基线：node 276 pass/0 fail、cargo 687+/0/1（QCK-334 后只增）、fmt 零 | QCK-333/334 |
| ASSUMPTION | QCK-334 已 VERIFIED 收口（ac4c2f4＋4b33709 已推送）；leader 已审 B 的 diff 并按实际实现修订本票（重提合并缺口→REQ-002 预览通道最小增量）——已解决，不再是假设 | 2026-12-29 收口核验 |

## 行为与验收
### REQ-001: 装备栏子标签与两级一页
index.html 第四子标签「装备栏」（data-sub="slots"）；app.js 新增 renderSlotsEditors（照 renderFactionEditors 样板）：上半区书级槽位定义表（行内编辑 name/cap/src/note/who＋例外行 exc 编辑入口＋增删行），下半区人物选择器（照 cast 子标签人物清单）＋该人物占用格子（每适用槽位一格：显示三态，点击弹层改状态/选物品）＋非槽位携带区（该人物 holders/owner 关联且 slot 空的物品列表）。互斥/可共享/不限徽标由 cap 派生渲染，无独立开关控件。空表（老书）：上半区空态提示＋「从设定提取」按钮（走 cast_slots_reextract），下半区全？。
### REQ-002: 受控词表与手改优先（含后端预览通道最小增量）
前端：物品槽位注记编辑（物品页行内＋格子弹层）一律下拉选现有槽位名（可留空），不放手输新名入口；任何手改行置 man:true 随 cast_save slots 载荷写回；「重提取」按钮照 cast_reextract 惯例走 novel_job 机制启动 kind="cast_slots_reextract"（异步＋进度轮询），任务完成消息＝差异文本（「槽位重提差异 N 处（未合并，过目后保存才生效）：…」＋「手动行 N 条未比对」）；随后刷新 cast_view 取 slots_preview（提议合并表）→差异弹层（差异文本＋预览表逐行对照，man 行标「手动行不覆盖」）→确认：slots_preview 并进页面状态→cast_save slots 载荷落盘；取消：call('cast_slots_preview_drop') 丢弃预览，零写入。
后端最小增量：①novel_cast_slots_reextract 在返回差异文本前把提议合并表写 `.人物/槽位/<key>.重提预览.json`——克隆现表，slots 行按 apply_slot_rows 语义（新增加、非 man 更新、man 行不动），exc 按 (who,slot) 键合并（非 man 更新、man 不动、新增加），occ 原样保留现表；②cast_view 加 slots_preview 键（预览文件在＝其内容，不在＝null）；③lib.rs 路由加 cast_slots_preview_drop（删预览文件，不存在也返回 ok）；④cast_save slots 分支保存成功后清预览文件。Rust 单测：预览生成（新增/更新/man 保护/occ 保留）、drop 幂等、cast_save 清预览。除此增量外后端零改动。
### REQ-003: 跳转改造
人物行「包」按钮改落装备栏子标签并选中该人物（itemsBagFilter 机制改造或并行新 filter）；物品页入口降二级（装备栏非槽位区/占用格子为主要入口，原 items 子标签保留但从装备栏与人物行进入）；格子物品名点击→切物品页并定位该物品行（详情）；物品页行加「占用人物」回链→切装备栏选中该人物该槽位。双向通。
### REQ-004: 测试与回归
node 测试新增：renderSlotsEditors 渲染断言（三态/徽标派生/空表态）、载荷组装含 slots＋man 标记、差异弹层确认/取消路径、跳转 filter 断言；基线 276 只增不减；cargo 698/0/1 持平只增（本票后端仅 REQ-002 最小增量，新增 Rust 单测计入）；fmt 零；build exit0。日志 /tmp/qck335-{node,cargo,fmt,build}.log。
### REQ-005: 装载
前端票口径：**cargo clean -p saobing-app**→cargo build --offline→brotli codegen 产物解包 sha256 与 app.js/index.html/style.css 源文件逐一比对 MATCH→裸 grep 二进制后端串「提取装备槽位」≥1（B 串照在，防 clean 误伤）→空闲门双槽 busy:false（60s×15）→controller restart＋GUI unit **saobing-gui-qck335**（停 qck333）→IsViewable/_NET_WM_PID/lstart＞mtime→ping/pong→双槽复查→journal panic=0；8083/8089 不碰；存盘确认闸豁免（用户睡前指令确认无手改）。

## 未决问题
无。B 实现与原 C 暂存稿的契约缺口（job 通道只回差异文本、提议行不下发，前端无从合并）已由 leader 修订为 REQ-002 后端预览通道最小增量。

## 允许动作与停止条件
批准允许本地实现、验证与收口装载（用户睡前全链授权原话在案）。停止条件：需要 REQ-002 最小增量以外的后端改动（越票）、node/cargo 基线回归、brotli 比对不 MATCH、跳转改造破坏既有人物/物品页功能→停下回报。事实推翻前提记 SPEC_DEVIATION 退回评审。

## 时间估算
子标签与 renderSlotsEditors 两级一页约 60 分钟；受控词表＋手改＋差异弹层约 40 分钟；跳转改造约 30 分钟；node 测试与回归约 40 分钟；票面收口约 15 分钟。

## 验收
V-001 node --test tests/*.test.mjs 全绿（基线 276 只增不减），日志 /tmp/qck335-node.log。
V-002 cargo test --workspace --offline 持平只增＋cargo fmt --check 零，日志 /tmp/qck335-cargo.log、/tmp/qck335-fmt.log。
V-003 cargo build --offline exit0（clean -p saobing-app 后），日志 /tmp/qck335-build.log。
V-004 真机装载核验（前端票口径：brotli sha256 比对 MATCH、裸 grep B 串、空闲门、GUI unit saobing-gui-qck335）——required:true，装载收口另起单。
