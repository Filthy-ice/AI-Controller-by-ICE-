Change: QCK-295
Version: v0.1
Spec-Hash: 45988023acfd61c026d7cac5e935717c2735253380b13732e542f2a82a5a3171

# QCK-295 · Design

## 实现方案
入口：crates/saobing-core/src/novel/n08/with_cast_in_import.rs（仓库 controller，main 分支，基线 ff7d236）。改动四块：
1. with_cast_in_import.rs：断点上下文扩展（ImportGateCtx{memory,reread,cont,author_idea} 进 write_import_gate/pause_at_gate）、新增 supplement_cast_calls（fill_calls＋infer_calls，guarded_cast_step 容错，进度文案含「补称呼」）、ScanClean 语义改为"扫描/沿用清洗＋补称呼后停 gate_cast"、novel_import 三出口删 cast_gate_or_pause 改在预扫后落闸（memory 路）或先落断点再跑 ScanClean（memory=false 路）、resume 重写为 gate_cast→记忆段→gate_memory→模型链收口，gate_memory 收口统一走 finish_model_chain（ModelChain→分镜→时间线→删断点）。
2. novel_storyboard_dir.rs：新增 _novel_storyboard_text_fp(name, body)（正文＋人物表文件内容哈希＋人物状态.md 内容哈希），novel_storyboard_from_text 存盘与 novel_storyboard_decompose_book only_stale 判定共用。
3. novel_ui.rs："import_resume" 分支补 blueprint 回调并传给 novel_import_resume（签名新增 Option<BlueprintCb>）。
4. app.js/index.html：暂停态 #nv-cancel 隐藏、#nv-resume 原位显示；▶ 悬停文案「继续导入（从断点续跑）」；闸名文案更新。
行号按函数名 grep 定位；不改变 gates=false 行为。

## REQ-001 实现与验证
memory 路：novel_import 在 `if memory && srv_on { ensure_import_cast_for_blueprint(...) }` 之后（表第一次齐全点），gates=true 时先 supplement_cast_calls 再 pause_at_gate("gate_cast") 返回 (true, PAUSED:gate_cast)，随后代码不再达旧挂点。memory=false（含 port=0）路：出口 a 处 gates=true 时 write_import_gate 先落 gate_cast 断点（失败可重试），再 _with_cast_in_import_guarded(ScanClean)；ScanClean 内四处原 pause_at_gate("gate_relations") 全部改为"补称呼后 pause_at_gate("gate_cast")"，其中 port=0 与无书目录出口也要尝试 supplement_cast_calls（port=0 走失败说明）再落闸。cast_gate_or_pause 删除。验证：V-001 新增 port=0 用例断言进度序列「补称呼」下标 < 返回 PAUSED:gate_cast，断点 JSON 含新字段；沿用既有段1 停闸用例。

## REQ-002 实现与验证
import_gate_label 改为 gate_cast＝"已暂停：人物表已提取并补称呼，暂停等你修改"、gate_memory＝"已暂停：记忆卡已完成，暂停等你核对"、gate_relations 映射到 gate_memory 文案；全仓不再有 gate_relations 落闸点（仅 resume 兼容分支与文案映射引用该字符串）。resume(gate_cast 且 memory=true)：reread=true 走 novel_model_reread(name, progress, stop, None, None, cont, author_idea, blueprint_cb)（盘上重建 parts）；reread=false 从 novel_chapters 重建 parts/titles 后 _novel_import_memory(..., material="", ...) ＋ novel_import_summaries(NOVEL_SUM_PATHS)；被取消（含"已取消"）→ (false, msg) 保留断点；成功→ pause_at_gate("gate_memory")。port=0 时记忆段不可跑：返回友好错误且保留断点。验证：V-001 更新 QCK-293 用例：段1 停人物闸→resume 停 PAUSED:gate_memory（memory=true 断点手造）；memory=false 断点 resume 直接收口无二停。

## REQ-003 实现与验证
_with_cast_in_import：phase==ModelChain 成功出口不再调 _timeline_import_tail（直接返回拼接消息），其余 phase 行为不变；guard panic 兜底出口保持带时间线（降级路径可接受）。novel_import_resume 的 finish_model_chain(name, src, genre, progress, stop, msg0)：_with_cast_in_import_guarded(ModelChain)（链尾第二轮 fill_calls/infer_calls 原样保留）→ cur_port!=0 且未取消时 novel_storyboard_decompose_book(only_stale=true) 拼"场景表："→ _timeline_import_tail → remove_file(断点)、remove_file(.导入中)、novel_import_temp_cleanup → (true, msg)。gate_cast(memory=false)、gate_memory、兼容旧 gate_relations/旧版无 memory 的 gate_cast 一律走它。novel_ui.rs import_resume 传 `let bp_cb = |draft, idea2| ask_blueprint(&name, draft, idea2);`。验证：V-001 手改盘上表后 resume 收口保留改动＋断点删除；收口消息含"场景表："或直接时间线尾。

## REQ-004 实现与验证
读取点核对结论（事实表已录）：cast::workshop::read_table/cast::load_file、novel_context、novel::read 均每次现读盘，OnceLock 仅编译正则，无内容缓存偷渡；分镜 prompt 的【人物当前状态】经 novel_context 现读。分镜指纹：_novel_storyboard_text_fp = sha1_hex8(body.trim() + 分隔符 + sha1_hex8(人物表文件字节 or 空) + sha1_hex8(人物状态.md or 空))，人物表路径经 novel_cast_store_local→cast::cast_file 现取；from_text 存 fp 与 decompose_book only_stale 比对同函数，表/卡一改指纹必变→重拆。验证：V-001 在 novel_storyboard_dir.rs 新增单测：同正文固定表与卡时指纹稳定；改表或改状态卡指纹变化；文件缺失时按空串仍可用。

## REQ-005 实现与验证
新断点 JSON 在既有字段上增写 memory/reread/cont/author_idea。resume 读取：memory 缺字段（旧文件）→false；reread 缺→false；cont 缺→true；author_idea 缺→空串。stage=="gate_cast" 且无 memory 字段与 stage=="gate_relations" 同走 finish_model_chain（记忆段视为已完成，不重烧模型）；未知 stage 保持现有提示且不清断点。验证：V-001 手写两种旧格式断点文件后 resume 一次收口、断点删除；未知 stage 报错保留断点。

## REQ-006 实现与验证
app.js checkNovelJob：resume 显隐判定不变（busy=false 且闸在/last_kind novel:import_paused 且书匹配）；show 时 `$('nv-cancel').classList.toggle('hidden', show)`，否则恢复显示（disabled 仍按 busy）；index.html #nv-resume 的 data-tip/title 改「继续导入（从断点续跑）」；checkImportGate 闸名提示 gate_cast＝人物闸、其余（gate_memory/gate_relations）＝记忆闸。novel_import_gate/novel:import_paused 字段不动。验证：V-001 saobing-app src guard 用例断言源码含暂停态 nv-cancel 隐藏逻辑与 novel:import_paused；V-004 服务冒烟记录 novel_import_gate 对不存在书 ok=true paused=false、busy=false、ping=pong、模型 pid 不变、窗口 IsViewable。

## REQ-007 实现与验证
`cargo test --offline` 全绿（报新数字）；`cargo fmt --check` 零漂移；`cargo build` debug 产物成功；重启 systemd --user saobing-controller.service（重启前 novel_job_status busy=false，ss -ltnp 前后核对 8083 pid 14324 / 8089 pid 9792 不变）；socket 冒烟 ping=pong、busy=false、novel_import_gate paused:false、DISPLAY=:0 窗口 IsViewable；`./sdd validate` 与 `--offline` green。输出落 /tmp/qck295-test.log、/tmp/qck295-validate.log、/tmp/qck295-smoke.log。验证：V-001/V-002/V-003 check ＋ V-004 record。

## 影响与回滚
涉及文件：crates/saobing-core/src/novel/n08/with_cast_in_import.rs、crates/saobing-core/src/novel/n11/novel_storyboard_dir.rs、crates/saobing-app/src/novel_ui.rs、crates/saobing-app/app/app.js、crates/saobing-app/app/index.html、quick/QCK-295/。断点格式向后兼容；分镜指纹算法变更使升级前存过的"原文指纹"场景表在下次 only_stale 重拆时过期一次（重拆为既有正常路径，无数据丢失）。gates=false 与写作期分镜任务单路（task 指纹）零改动。回滚：git revert 本票提交；旧断点文件对新旧代码均可读（旧代码不认识新字段但按 stage 工作）。

## 验证层次
本地单测（V-001 覆盖 port=0/port=1 分支的闸位、resume、兼容、指纹）、静态 fmt（V-002）、全量 validate（V-003）、服务重启＋socket/GUI 冒烟人工记录（V-004）。不做真书导入冒烟（用户自验）；不碰 8083/8089。

## 账目回刷（2026-12-30，无行为变更）
QCK-297（029914e）与 QCK-298（26cfc55）改动了本票引用的 with_cast_in_import.rs / novel_storyboard_dir.rs / novel_ui.rs，按 QCK-294 逐文件哈希语义本票 VERIFIED 证据过期。本次仅 replan→seal-plan→transition IMPLEMENTING，再按原验证定义在当前树重录 V-001（cargo test --offline）、V-002（cargo fmt --check）、V-003（./sdd validate 全量）；实现范围与验收口径不改。
V-004 是真机冒烟记录（重启 saobing-controller.service 后 ping=pong、busy=false、novel_import_gate paused:false、8083/8089 模型 pid 前后一致、DISPLAY=:0 窗口 IsViewable）：当前服务 MainPID 2563 跑的是含 QCK-297 不含 QCK-298 的旧构建，且 8083 模型重启后未监听，冒烟前提对本树不成立。本票不伪造、不拿旧冒烟产物重录，V-004 留 pending，票保持 IMPLEMENTING，待下次用户授权重启窗口补冒烟后重录 V-004 再收 VERIFIED。验证定义未改。
