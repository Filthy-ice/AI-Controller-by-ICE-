Change: QCK-335
Version: v0.1
Spec-Hash: c7f64b94ba5dcf20b9abf09e8255bf95998a6774d8f693c67e636d04548245ea

# QCK-335 · Design

## 实现方案
装备栏 UI（C），照 slot-bc-lead.md「C 设计成稿」分四块，前端三文件＋node 测试。①子标签与页面骨架：index.html:213-215 旁加 data-sub="slots"「装备栏」；app.js 新增 renderSlotsEditors（照 renderFactionEditors :7324 样板）挂进 loadCastFile（:6419）后的渲染分发；页面两级一区：上半＝书级槽位定义表行内编辑（列：槽位名/容量/设定出处/备注/适用人物 who（逗号分隔或 chips）/操作；例外行 exc 子表编辑入口；增删行按钮），徽标派生渲染 cap==1→「互斥」、cap>1→「可共享 N」、cap==0→「不限」（纯派生，无开关控件无独立字段）；下半＝人物选择器（照 cast 页人物清单来源）＋选中人物的占用格子区（该人物 who 适用＋exc 涉及的槽位各一格：state 渲染 occ→物品名/empty→空/unknown→？，点击弹层：三态切换＋物品下拉（受控词表＝该槽位可占物品或全部物品照 slots 数据）＋例外编辑入口）＋非槽位携带区（holders/owner 关联该人物且 slot 空的物品列表）；空表态（老书无槽位文件）：上半空态＋「从设定提取」按钮、下半全？。②数据流与手改优先：loadCastFile 解 cast_view 顶层键 slots/slot_exc/slot_occ/slots_exists/slots_note/slots_warnings（cast_ui.rs:73-75 as-built）进页面状态；任何编辑置 man:true；保存走既有 :7934 call('cast_save') 载荷组装处（:7632/:7788 旁）加 slots 载荷 {slots,exc,occ,note?}（三数组原样＋man 标记；键缺省后端跳过＝旧行为）；「重提取」照 cast_reextract 惯例走 novel_job 机制启动 kind="cast_slots_reextract"（异步＋进度轮询），完成消息＝差异文本（slots.rs:971-987「未合并，过目后保存才生效」「手动行 N 条未比对」）→前端刷新 cast_view 取 slots_preview→差异弹层（差异文本＋预览表逐行对照，man 行标「手动行不覆盖」）→确认：预览表并进页面状态→cast_save 落盘（后端保存成功后清预览文件）；取消：call('cast_slots_preview_drop') 丢弃预览零写入。②b 后端预览通道最小增量（B 实现缺口补齐，除此后端零改动）：slots.rs——novel_cast_slots_reextract 返回前把提议合并表写 `.人物/槽位/<key>.重提预览.json`（克隆现表：slots 行 apply_slot_rows 语义 新增/非man更新/man不动，exc 按 (who,slot) 键 新增/非man更新/man不动，occ 原样保留），新增 slots_preview_load（读预览，kind 校验）与 slots_preview_drop（删文件幂等）；cast_ui.rs——cast_view 加 slots_preview 键（无预览＝null）；lib.rs——路由表加 cast_slots_preview_drop，cast_save slots 分支成功后调 slots_preview_drop。Rust 单测：预览生成三态（新增/更新/man 保护＋occ 保留）、drop 幂等、cast_save 清预览、cast_view 无预览回 null。③跳转改造：人物行「包」按钮（data-itembag :6795/:6854-6861）目标改装备栏子标签＋选中该人物（itemsBagFilter :669 机制改造为 slotsPersonFilter 或并行新增）；物品页（items 子标签）降二级入口（保留原页，主入口改从装备栏非槽位区/占用格子与人物行进入）；格子物品名→切物品页定位该行（复用现有行定位/高亮机制，re-grep 物品页现有详情入口）；物品页行加「占用人物」回链（occ 数据反查）→切装备栏选中该人物。④测试：node 新增 renderSlotsEditors 三态/徽标派生/空表态断言、slots 载荷组装＋man 标记断言、差异弹层确认/取消路径断言、跳转 filter 断言；基线 276 只增。装载：前端票——cargo clean -p saobing-app→build→brotli codegen 产物解包 sha256 与三源文件比对 MATCH→裸 grep「提取装备槽位」≥1（防 clean 误伤后端串）→空闲门→controller restart＋GUI unit saobing-gui-qck335（停 qck333）→健康核验→panic=0。权威设计＝.qwen-progress/slot-bc-lead.md。行号快照（QCK-334 收口后 HEAD=ac4c2f4），落盘前现场 re-grep。后端 Rust 仅限 ②b 预览通道最小增量（发现别的缺口停下回报）。文笔库零触碰。

## REQ-001 实现与验证
index.html 第四子标签＋app.js renderSlotsEditors 两级一页（上半定义表行内编辑＋徽标派生、下半人物选择器＋占用格子＋非槽位携带区＋空表态）＋style.css 配套。验证：node 渲染断言（三态/徽标/空表态）＋真机目视（V-004 后用户早晨验收）。

## REQ-002 实现与验证
受控词表下拉（槽位名不放手输）＋手改 man:true 写回＋重提取走 novel_job kind "cast_slots_reextract"→差异文本＋slots_preview 预览表弹层（确认合并进页面状态随 cast_save 落盘并清预览/取消 cast_slots_preview_drop 零写入）；后端预览通道最小增量（slots.rs 预览写读删＋cast_view slots_preview 键＋lib.rs 路由与 cast_save 清预览）。验证：node 载荷与弹层路径断言＋Rust 单测（预览生成 man 保护/drop 幂等/cast_save 清预览/cast_view null）。

## REQ-003 实现与验证
「包」按钮改落装备栏选中人物、物品页降二级、格子物品名→物品详情、物品页占用人物回链，双向通。验证：node filter/跳转断言＋既有物品页测试不回归。

## REQ-004 实现与验证
node 276 只增不减、cargo 698/0/1 持平只增（REQ-002 后端增量新增 Rust 单测计入）、fmt 零、build exit0；日志 /tmp/qck335-{node,cargo,fmt,build}.log。

## REQ-005 实现与验证
装载 V-004：cargo clean -p saobing-app→build→brotli sha256 比对 MATCH→裸 grep B 串≥1→空闲门→controller＋GUI unit saobing-gui-qck335→IsViewable/_NET_WM_PID/lstart＞mtime→ping/pong→双槽复查→panic=0；8083/8089 不碰。

## 影响与回滚
用户可感变化：新增装备栏子标签；人物行「包」按钮跳转目标变更；物品页入口降级（页面保留）；重提取多一步差异过目弹层。老书零迁移：无槽位文件→空表态＋全？。后端仅预览通道最小增量（新文件 `.人物/槽位/<key>.重提预览.json` 只在重提后短暂存在，cast_save/取消即清）。回滚：revert 本票提交即恢复 QCK-334 现状（前端三文件＋测试＋slots.rs/cast_ui.rs/lib.rs 增量段）。

## 验证层次
本地：V-001 node、V-002 cargo＋fmt、V-003 build。装载核验 V-004（前端票 brotli 口径）——required，装载收口另起单。ACCEPTED 留用户早晨真机目视（装备栏编辑/跳转/重提取差异过目全链）。
