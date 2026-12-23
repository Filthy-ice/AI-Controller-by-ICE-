# QCK-293 · 整本导入分段＋人物闸/关系闸暂停续跑

## 原始意图与来源
用户原话：「能不能把那个叫什么？这整个流程拆成多段。比如说，提取完人物之后，我可以改人物卡。我清洗完记忆卡之后，我可以先改一下记忆卡。然后有一个什么？比如播放键，然后让它继续接着提取。我只改最初的那一版，中间的还是他们。」整本导入是一串重活＋模型烧钱段，用户在人物表/关系表刚生成时最想手改，但现状一口气跑完，改表窗口只能等全跑完（且后续模型步会把改动盖掉/绕掉）。本单把导入拆三段、在两个人工闸处暂停（任务正常结束、界面不锁），断点写盘（重启不丢），GUI 进度区加 ▶ 继续按钮。

## 目标与非目标
目标一：`novel_import` 新增 `gates: bool` 入参（payload 缺省 false＝旧行为一字不变）：gates=true 时段1（现有步骤1~13：校验/切章/落盘/文风/预扫描/记忆卡蓝图/分镜等）跑完即写断点文件 `<书目录>/.导入进度.json` 并返回暂停语义 `(true, "PAUSED:gate_cast")`，保留 `.导入中` 标记、不做导入临时件清理。
目标二：`_with_cast_in_import` 新增阶段参数 `CastPhase { All, ScanClean, ModelChain }`：All＝现行为；ScanClean＝段2（分支B novel_cast_scan 含补尾轮＋空表清理＋机械补性别落盘；分支A 机械 fill_sex/fill_profile＋save），完成后写断点 stage=gate_relations 并返回 `"PAUSED:gate_relations"`；ModelChain＝段3，先从盘上重新 load 人物表（暂停期间用户手改必须以盘上为准），跑七个模型步（对账/补年龄性别/复核/补缺/完善2轮/核称呼/补空称呼）＋入库（cast_age_sync_book）＋_timeline_import_tail，成功收口删 `.导入进度.json`、`.导入中` 并做 novel_import_temp_cleanup。
目标三：新增 `pub fn novel_import_resume(name, progress, stop)`：读断点文件按 stage 续跑（gate_cast→段2，gate_relations→段3）；文件不存在返回 `(false,"这本书没有暂停中的导入")`；段2/段3 各模型步照旧 guarded_cast_step 包 panic；取消语义与现有一致——不清断点文件，下次 ▶ 可再续；resume 不重新过"拒绝重导"守卫；续跑轮 no_cache 强制按已消费处理（断点记录 no_cache 仅供段2空表清理，段3一律 false，绝不再挪表）。
目标四：saobing-app 接线——`novel_job` 的 "import" 臂透传 `gates`；新增 "import_resume" 臂（同 import 模板 job_begin("novel:import")/thread::spawn/job_finish）；结果带 PAUSED 前缀时 `job_finish(true, 闸文案, "novel:import_paused")`（不带 novel: 前缀会被 checkNovelJob 的 kind 过滤挡掉，故 last_kind 用 "novel:import_paused"）；新增只读命令 `novel_import_gate`（payload {name} → {ok,paused,stage}）。
目标五：GUI——进度区 `.nv-jobrow` 内 #nv-cancel 旁加图标按钮 `#nv-resume`（data-nvact="resume"，▶ 图标＋悬停提示，默认隐藏，尺寸与既有图标按钮一致，不引入横向滚动）；checkNovelJob 在 `!busy && last.kind=="novel:import_paused"` 时显示 ▶ 并把 #nv-job-stage 文案置为 last.msg；onNvButton 加 resume 分支（startNovelJob('import_resume', {...nvSrv()}, 当前书)）；导入表单加复选框「分段导入（人物、关系提取后各暂停一次，人工修改完点 ▶ 继续）」默认勾选并透传 gates；openBookDetail（切书进入详情）查 novel_import_gate，paused 则显示 ▶ 并 toast 提示停在哪个闸。
非目标：不改段1内部任何步骤与进度口径；不改 gates=false 的任何行为路径；不动 ask_ui/PENDING 通道（暂停＝任务结束，不是挂起等待）；不加 JOB_PAUSE 位；不迁移旧版进度文件；不改其他 QCK 单；不读任何小说正文/人物卡/关系数据（测试沙箱自造数据除外）；外部副作用（commit/push/服务重启）按用户本轮简报授权执行。

## 事实与假设
| 标签 | 结论 | 来源 / commit / 环境 / 时间 |
|---|---|---|
| FACT | novel_import 本体 with_cast_in_import.rs:599-972，三个出口分支 :849/:870/:930 都调 _with_cast_in_import_guarded；.导入中 :728 写、成功收口删 | 本机源码 main@8ca73309 2026-12-24 |
| FACT | _with_cast_in_import 分支A（沿用表 :107-239，机械 fill＋七个模型步，无入库）与分支B（扫建 :240-472，scan＋空表清理＋七个模型步＋cast_age_sync_book 入库）；每步 guarded_cast_step；cast 表每步落盘书目录 .人物/（非内存传递） | 同上 :15-473 |
| FACT | novel_job "import" 臂 novel_ui.rs:1175-1198；job_finish 线程尾部通用 finish；失败/取消清理钩子只匹配 kind=="import"，"import_resume" 不命中（取消不清中间件，符合续跑要求） | 本机源码 2026-12-24 |
| FACT | checkNovelJob app.js:2852 起对 kind 非 "novel:"/"style:" 前缀直接 return——last_kind 必须带 novel: 前缀，GUI 才看得到 import_paused | 本机 app.js:2855-2858 |
| FACT | formBox type:'check' 字段返回布尔；nvSrv() 提供 port/model/ctx；openBookDetail app.js:2384 是切书入口（curBook 在此赋值）；applyNvArchiveLock 白名单外的 data-nvact 归档书自动禁用 | 本机 app.js |
| ASSUMPTION | port=0（无服务）时段2/段3无模型可烧：段2 直接落 gate_relations 断点（服务起来后 ▶ 可续段3），段3 直接收口删断点——与现状"无服务＝跳过人物表"一致且不吞断点 | 设计推演 2026-12-24 |

## 断点文件契约
路径 `<书目录>/.导入进度.json`（与 .导入中/时间线.json 同目录同惯例）。JSON 字段：`stage`（"gate_cast"|"gate_relations"）、`name`、`src_path`（原书 txt，段2 扫描要用）、`gates:true`、`no_cache`（段1 是否勾了忽略缓存——仅段2 空表清理判据，段3 强制视同 false）、`saved_at`。写点：段1 出口＝gate_cast；段2 出口＝gate_relations（此时 no_cache 记 false＝已消费）。删点：段3 成功收口。取消/失败不删。`novel_import_gate` 只读该文件。

## 行为与验收
### REQ-001: 核心分段与断点
with_cast_in_import.rs SHALL 新增 `pub enum CastPhase{All,ScanClean,ModelChain}`、`PAUSED:<stage>` 暂停语义、`.导入进度.json` 写/读/删按上述契约；`novel_import` 三出口 gates=true SHALL 在调 _with_cast_in_import_guarded 之前返回 `(true,"PAUSED:gate_cast")` 并保留 .导入中；`_with_cast_in_import(phase)` SHALL 按上述三阶段行为；`novel_import_resume` SHALL 按 stage 续跑并在段3 成功收口删断点＋.导入中＋临时件清理；gates=false/phase=All 行为 SHALL 与现状逐字一致。

### REQ-002: app 接线
novel_ui.rs "import" 臂 SHALL 透传 `gates`（缺省 false）；新增 "import_resume" 臂 SHALL 调 novel_import_resume（name 取 payload，服务参数同 nvSrv 通道 set_env）；job 线程收口 SHALL 对 PAUSED 前缀结果 `job_finish(true, 闸文案, "novel:import_paused")`；SHALL 新增只读命令 `novel_import_gate`（lib.rs dispatch 一行），书不存在/无断点返回 `paused:false`（不崩）。

### REQ-003: GUI
index.html SHALL 在 .nv-jobrow 内 #nv-cancel 旁加默认隐藏的 `#nv-resume` 图标按钮（title/data-tip 悬停提示）；style.css SHALL 给 #nv-resume 与 #nv-cancel 同款 flex 布局挂点；app.js SHALL 实现：checkNovelJob 依 `!busy && last.kind=="novel:import_paused"` 显隐 ▶ 且 #nv-job-stage 文案=last.msg；onNvButton resume 分支 startNovelJob('import_resume',{...nvSrv()},activeBook())；导入表单新增默认勾选的 gates 复选框并透传；openBookDetail 查 novel_import_gate，paused 显示 ▶＋toast；`node --check app.js` SHALL 通过。

### REQ-004: 测试与回归
core guard_tests SHALL 新增分段用例（port=0 沙箱，照 fresh/env_at/demo_cast 套路）：①gates=true 停人物闸（断点 stage=gate_cast、.导入中 在、返回 PAUSED:gate_cast）②resume 到关系闸（断点 stage=gate_relations）③再 resume 完成（.导入进度.json 与 .导入中 均删）④gates=false 全程无断点一次跑完⑤暂停期间改盘上人物表（机械加一条边）段3 续跑后改动仍在。回归：cargo fmt --all 零漂移；cargo test --offline --workspace 0 失败（基线 core 419＋app 8，新增允许 +N；已知 flake opencode::tests::清会话 Text file busy 可重试≤2）。

## 交付动作（用户简报授权，非行为需求）
SDD Quick 全流程（approve by=user 引用用户原话，plan-stamp→seal-plan→IMPLEMENTING→task-done→check→VERIFIED）。finalize 脚本 /tmp/qck293-finalize.sh（stepA0-E，仿 qck292 结构，systemd-run PATH 须含 cargo/rg/node），日志 /tmp/qck293-finalize.log、构建 /tmp/qck293-build.log、报告 /tmp/qck293-final-report.txt。stepA0 用 /tmp/qck290_refresh.py 批量重录 tree_hash 漂移的 VERIFIED 单证据（不改旧单 spec/design）；stepA ./sdd validate --offline 全绿；stepB git add（代码＋quick/QCK-293＋重录证据）commit（trailer CHANGE-ID: QCK-293@v0.1、Spec-SHA256）push origin main；stepC socket 确认 busy=false（轮询≤30min）→ ss -ltnp 记 8083/8089 模型 PID（绝不 kill）→ debug 产物新于 HEAD → systemctl --user restart saobing-controller.service → 起 GUI → 服务活/模型 PID 不变/窗口 IsViewable；stepD 冒烟 __ping__=pong、busy=false、novel_import_gate 对不存在的书不崩、模型 PID 前后一致；stepE 报告末行 FINALIZE_DONE/FAILED。以 systemd-run --user --unit=qck293-run --collect 挂起执行，确认首行日志即返回。

## 未决问题
无。真机带服务（port≠0）的三段全流程依赖用户下次真实导入观察，不在本单判定（沙箱只验断点/收口/盘上为准的机械链）。

## 允许动作与停止条件
批准仅允许：with_cast_in_import.rs 分段改造＋novel_import_resume、novel_ui.rs/lib.rs 接线、index.html/style.css/app.js GUI 改动、新增 core 单测、跑 fmt/test/build、tree_hash 漂移历史 VERIFIED 单证据按合规路径重录、stepB commit/push、stepC 空闲重启、stepD 冒烟。发现简报行号/路径与源码不符（如前端实际在 crates/saobing-app/app/ 而非 frontend/）以源码为准实施并在回报说明；绝不 kill 8083/8089；busy=true 超 30 分钟跳过重启并记 WAIT_IDLE；不读任何书稿正文/人物卡/关系数据、不打印 API key/env 值。

## 时间估算
开发：约 1.5 小时（核心分段重构＋5 测试＋接线＋GUI）。验证：cargo test --workspace 约 3-6 分钟＋fmt＋debug/release build。外部等待：busy 轮询最多 30 分钟。
