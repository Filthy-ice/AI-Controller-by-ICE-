# QCK-295 · 整本导入暂停点改位＋人物表扫描后补称呼＋续跑重注入＋暂停时取消键原位变播放键

## 原始意图与来源
用户原话（2026-12-24，主会话确认方案）：「开拓提取完人物表，然后补称呼。补完称呼之后，就是在人物表完成之后先停一下。我就把那个取消任务的按钮变成播放键…然后记忆卡完成之后也改成这种…我点那个播放键，然后它再继续」；「对。我改动之后就要用我改动的。你不要，我改动之后还用的是他自己之前拿到的东西。肯定是重新注入我改动后的。」
现状缺陷（QCK-293 第一版分段）：暂停点一 gate_cast 挂在记忆段之后、人物表模型链之前（novel_import 三出口 cast_gate_or_pause），用户改表时人物表还没扫；暂停点二叫 gate_relations 挂在扫描+机械清洗后（ScanClean 内多处 pause_at_gate("gate_relations")），补称呼（fill_calls/infer_calls）只在链尾跑，用户第一次暂停时看不到称呼；续跑旧语义下 gate_cast→ScanClean→gate_relations→ModelChain 与新位置不符。

## 目标与非目标
目标一：暂停点一 gate_cast 新位置＝人物表扫描建表完成＋补称呼（novel_cast_fill_calls＋novel_cast_infer_calls，guarded_cast_step 容错）之后、记忆段之前：memory=true 路在 ensure_import_cast_for_blueprint 预扫（含 audit）后紧接补称呼落闸；memory=false 路段1 内扫描＋机械清洗＋补称呼后落闸（断点先落，扫描失败可 ▶ 重试）。删除旧三出口 cast_gate_or_pause 挂点。
目标二：暂停点二改名 gate_memory＝记忆段完成之后、人物表模型链之前：由 gate_cast 续跑触发——reread=true 路在 novel_model_reread（含账本卡/改章名）完成后落闸；reread=false 路在 _novel_import_memory＋novel_import_summaries 完成后落闸；memory=false 路不设暂停点二，gate_cast 续跑直接进模型链收口。gate_relations 挂点全部删除。
目标三：续跑分段＝gate_cast →（memory=true）记忆段 → 停 gate_memory →（▶）人物表模型链（ModelChain：不 stash、不重扫、不清空表、以盘上表为准，链尾保留第二轮 fill_calls/infer_calls 兜底用户改表后的新缺称呼）→ 分镜只重拆过期章 → 时间线 → 收口删断点；memory=false 的 gate_cast 续跑直接走后半程一次收口。
目标四：重新注入硬约束——续跑是新 job 线程，人物表/人物状态.md/设定卡.md/故事线.md/大纲.md/记忆卡各读取点必须现读盘上内容（核对无进程级内容缓存；OnceLock 仅正则编译不算偷渡）；分镜"沿用"指纹必须并入人物表文件与人物状态.md 的内容哈希：用户改表/改状态卡 → 指纹变 → 续跑后按新内容重拆场景表。
目标五：断点兼容——.导入进度.json 新文件增记 memory/reread/cont/author_idea；旧文件 stage=gate_relations 或无 memory 字段的旧 gate_cast 在 resume 时按"记忆段已完成"语义直接走模型链收口；未知 stage 保留现有友好提示；暂停文案更新（gate_cast＝人物表已提取并补称呼等你改；gate_memory＝记忆卡已完成等你核）。
目标六：GUI——暂停态（busy=false 且闸在）.nv-jobrow 隐藏 #nv-cancel、原位显示 #nv-resume（▶，hover「继续导入（从断点续跑）」）；busy 或未暂停反之；下方工具栏续扫键不动；last_kind 仍 novel:import_paused、novel_import_gate 响应字段不变。
非目标：不改无分段（gates=false）路径的整本一口气行为；不改分镜任务单路（task 指纹）与写作期流程；不改 memory=false&&gates=false 行为；不做真书导入冒烟（用户自验）；不改 SDD 工具。

## 事实与假设
| 标签 | 结论 | 来源 / commit / 环境 / 时间 |
|---|---|---|
| VERIFIED_CODE | QCK-293 分段基线：CastPhase{All,ScanClean,ModelChain}、pause_at_gate/cast_gate_or_pause、novel_import_resume、断点 {stage,name,src_path,gates,no_cache,saved_at} | crates/saobing-core/src/novel/n08/with_cast_in_import.rs（HEAD ff7d236），2026-12-24 |
| VERIFIED_CODE | 旧 gate_cast 挂点三处＝memory=false 出口、reread=false summaries 后、reread=true reread 后（cast_gate_or_pause）；旧 gate_relations 挂点四处＝ScanClean 内 port=0/无书目录/沿用清洗后/扫描成功收口后 | 同文件 :995/:1066/:1121 与 :171/:179/:236/:445 |
| VERIFIED_CODE | 补称呼两步＝crate::cast::novel_cast_fill_calls(root,store,name,port,model) 与 novel_cast_infer_calls(…,port,model,progress)，port=0 时走 chat_opt 失败出口不落网络，可 guarded 试跑 | crates/saobing-core/src/cast/calls.rs:10 refine.rs:603 |
| VERIFIED_CODE | novel_model_reread(parts=None) 自带从盘上章节重建 parts/titles；_novel_import_memory/novel_import_summaries 需 parts/titles，可由 novel_chapters 读盘重建 | crates/saobing-core/src/novel/n08/novel_model_reread_2.rs:31-52 |
| VERIFIED_CODE | 分镜沿用判定＝kind=="text" && fp==sha1_hex8(章正文.trim())，指纹只含正文不含人物表/状态卡；需并入两文件内容哈希 | crates/saobing-core/src/novel/n11/novel_storyboard_dir.rs（decompose_book only_stale 段＋novel_storyboard_from_text 存 fp 段） |
| VERIFIED_CODE | 人物表/卡片读取链（novel_cast_load_local→workshop::read_table→cast::load_file、novel_context、crate::novel::read）每次现读盘，cast/ 与 novel/ 无进程级内容缓存（OnceLock 仅 Regex/头部词表编译缓存） | crates/saobing-core/src/novel/rt.rs:531、cast/workshop.rs:234、novel/n09.rs:137，grep OnceLock/static 全量核对 |
| VERIFIED_CODE | 续跑由 novel_ui.rs "import_resume" 起 job；暂停收口 job_finish(true, import_gate_label(stage), "novel:import_paused")；GUI checkImportGate/checkNovelJob/onNvButton resume 分支与 #nv-resume/#nv-cancel 均在 QCK-293 就位 | crates/saobing-app/src/novel_ui.rs:1203/:1505、app/app.js:2857/:2890/:3099、index.html:174-175 |
| HYPOTHESIS | 旧版无 memory 字段的 gate_cast 断点其记忆段已跑完（QCK-293 语义即如此），续跑按模型链收口是保守正确选择 | 由 :995/:1066/:1121 旧挂点位置推得 |

## 行为与验收
### REQ-001: 暂停点一落在扫描建表＋补称呼之后
WHEN gates=true 且走 novel_import 段1 THEN 系统 SHALL 在人物表"第一次齐全"（memory=true 路＝ensure_import_cast_for_blueprint 扫描/复核完成；memory=false 路＝扫描＋机械清洗完成）之后立即跑 novel_cast_fill_calls＋novel_cast_infer_calls（各以 guarded_cast_step 容错，进度文案含「补称呼」），再 pause_at_gate("gate_cast") 落闸返回 PAUSED:gate_cast；WHEN port=0 且 memory=false THEN 补称呼两步 SHALL 仍被尝试（失败出说明文案）后落闸。旧三出口 cast_gate_or_pause SHALL 删除；gates=false 行为一字不变。
验收（V-001）：port=0 单测断言进度文案序列中「补称呼」先于 PAUSED:gate_cast；断点文件含 memory/reread/cont/author_idea 字段；段1 停闸时 .导入中 保留。

### REQ-002: 暂停点二 gate_memory 取代 gate_relations
WHEN gates=true 的记忆路从 gate_cast 续跑（断点 memory=true）THEN 系统 SHALL 按 reread 分流跑完记忆段（reread=true→novel_model_reread 从盘重建 parts；reread=false→_novel_import_memory＋novel_import_summaries 从盘重建 parts/titles）后 pause_at_gate("gate_memory") 返回 PAUSED:gate_memory；WHEN memory=false THEN gate_cast 续跑 SHALL 不设第二暂停点直接模型链收口。代码中 SHALL NOT 再有 gate_relations 落闸；import_gate_label SHALL 提供 gate_cast/gate_memory 新文案并把 gate_relations 映射到记忆闸文案。port=0 时无服务跑记忆段 SHALL 保留断点报友好错误。
验收（V-001）：旧闸位 guard 测试更新为新语义；memory=true 断点 resume 停 PAUSED:gate_memory。

### REQ-003: 续跑模型链收口与链序
WHEN 从 gate_memory（或兼容旧 gate_relations/旧版无 memory 字段的 gate_cast）续跑 THEN 系统 SHALL 以 CastPhase::ModelChain 跑人物表模型链（不 stash、不重扫、不清空表、盘上表原样进链，链尾保留第二轮 fill_calls/infer_calls），随后分镜 novel_storyboard_decompose_book(only_stale=true)，随后 _timeline_import_tail 时间线，最后删 .导入进度.json 与 .导入中 并 novel_import_temp_cleanup 收口，返回非 PAUSED 消息且 ok=true。ModelChain 段内 SHALL NOT 再自带时间线（避免分镜先于时间线错序），时间线唯一挂载点在收口步。
验收（V-001）：暂停期间手改盘上人物表（加边/别名）续跑收口后改动原样保留；gate_relations 旧断点续跑一次收口删断点；收口后无 PAUSED 前缀。

### REQ-004: 续跑一律重新注入盘上内容
WHEN 续跑线程读取人物表、人物状态.md、设定卡.md、故事线.md、大纲.md、记忆卡 THEN 系统 SHALL 每次现读盘（核对 cast/ novel/ 读取路径无进程级内容缓存；发现偷渡缓存即改为现读）。WHEN 分镜沿用判定 THEN 指纹 SHALL ＝sha1_hex8(章正文＋人物表文件内容哈希＋人物状态.md 内容哈希)（文件缺失按空串参与），存盘表头与 only_stale 比对共用同一函数；用户改表或状态卡后 only_stale 重拆 SHALL 判定过期重拆。分镜 prompt 注入的人物状态 SHALL 现读盘。
验收（V-001/V-002）：单测断言分镜文本指纹函数在改人物表/改状态卡后哈希变化、正文不变内容不变时稳定；grep 核对结论写入证据。

### REQ-005: 断点文件向后兼容
WHEN novel_import_resume 读到无 memory 字段的旧 gate_cast 或 stage=gate_relations 的旧断点 THEN 系统 SHALL 按"记忆段已完成"语义直接走 REQ-003 收口链（不重烧记忆段模型）；未知 stage SHALL 保留现有"阶段不认识"提示且不清断点；新字段缺失（reread/cont/author_idea）SHALL 取安全默认（false/true/空串）。
验收（V-001）：手写旧格式断点两例（gate_relations、无 memory 的 gate_cast）resume 均正常收口删断点；未知 stage 报错且断点保留。

### REQ-006: 暂停时取消键原位变播放键
WHEN GUI 检测到暂停态（novel_job_status.busy=false 且 novel_import_gate.paused=true 或 last_kind=="novel:import_paused"）THEN app.js SHALL 在 .nv-jobrow 内隐藏 #nv-cancel 并原位显示 #nv-resume（data-tip/title「继续导入（从断点续跑）」）；busy 或未暂停时 SHALL 显示 #nv-cancel（disabled 按 busy）并隐藏 #nv-resume；novel_import_gate 响应字段与 novel:import_paused 语义 SHALL 不变；下方工具栏续扫键不动。
验收（V-002/V-003）：saobing-app 源码 guard 测试断言 job_finish 仍带 novel:import_paused、pause 分支隐藏 nv-cancel/显示 nv-resume；服务冒烟 novel_import_gate 对不存在书返回 ok=true paused=false。

### REQ-007: 全量回归与工程收口
`cargo test --offline`（workspace）SHALL 全绿（基线 core 424/app 8，本票后报新数字）；`cargo fmt --check` SHALL 零漂移；debug 构建通过；服务重启（busy=false 前提，重启前后 8083/8089 模型 pid 不变）后 socket ping=pong、novel_job_status busy=false；GUI 窗口 IsViewable（DISPLAY=:0）；`./sdd validate` 离线与全量 green。
验收（V-001..V-004）：命令输出落 /tmp/qck295-test.log、/tmp/qck295-validate.log。

## 未决问题
无阻塞问题。补称呼两步在暂停点一与链尾各跑一遍（重复烧模型量＝每轮 2 次表级调用）由用户"补完称呼之后先停一下"原话授权；旧版无 memory 断点按记忆已完成的推断见 HYPOTHESIS 行。

## 允许动作与停止条件
批准仅允许本地设计、实现与验证（本仓文件编辑、cargo test/fmt/build、重启 saobing-controller.service 并冒烟、commit+push origin main 按用户指定）。禁止：杀/重载 8083、8089 模型进程；force push；读任何书籍正文；真书导入冒烟（用户自验）。前提被推翻（如模型 pid 变化、busy 无法落回 false）即停止并回报。

## 时间估算
开发约 1.5 小时（core 改位＋resume 重构＋指纹＋GUI 换键＋测试更新），验证约 1 小时（cargo test 全量、fmt、构建、服务重启冒烟、validate），无外部等待。
