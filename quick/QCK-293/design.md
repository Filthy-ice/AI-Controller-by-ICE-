Change: QCK-293
Version: v0.1
Spec-Hash: 0ab307055802fba75842870e520e1c5bb13b0fc8a5825ae209070e2475e5ae6d

# QCK-293 设计：整本导入分段＋人物闸/关系闸

## 实现方案
仓库 controller（main@8ca73309）。核心文件 crates/saobing-core/src/novel/n08/with_cast_in_import.rs（1336 行），接线 crates/saobing-app/src/novel_ui.rs、lib.rs，GUI crates/saobing-app/app/{index.html,style.css,app.js}（简报写作 frontend/，实际目录 app/，行号锚点按内容定位）。

### 闸位理由
- 人物闸（gate_cast）放段1 出口、_with_cast_in_import_guarded 之前：记忆卡/蓝图/分镜等重生成段全部在段1（novel_import 步骤 1~13），若在它们之前停，用户改的人物状态卡会被后续 _novel_import_memory/重读覆盖——所以人物闸必须在记忆卡/蓝图重生成之后。段1 三个出口分支（a 不生成记忆、b reread=false、c reread=true）都在调人物表管线前接同一个闸。
- 关系闸（gate_relations）放段2 出口、七个模型步之前：段2 只做扫描＋机械清洗（补性别落盘/空表清理），模型核对链（对账/复核/补缺/完善/称呼）会以表为输入烧模型并改写——闸必须在机械清洗后、模型核对前，用户手改的关系才不会被 QCK-279/290/291 那条链盖掉。

### CastPhase 与暂停语义
`pub enum CastPhase { All, ScanClean, ModelChain }`（默认 All＝现行为）。暂停返回值＝`"PAUSED:<stage>"`（常量 IMPORT_PAUSE_PREFIX）。`import_gate_label(stage)` 出闸文案（"已暂停：请修改人物表/人物状态卡，改完点 ▶ 继续" / "已暂停：请修改关系表，改完点 ▶ 继续"），core 与 app 共用不抄两份。`write_import_gate`/`import_gate_file` 落/定位 `<书目录>/.导入进度.json`（字段 stage/name/src_path/gates/no_cache/saved_at，见 spec 断点契约）。

### _with_cast_in_import(phase) 改造
- cur_port()==0 或拿不到书目录：ScanClean → 写 gate_relations 断点返回暂停（服务起来后 ▶ 续段3）；其余阶段维持原早退。
- 历史留底（"import" 拷贝 / no_cache stash）：ModelChain 轮跳过（段2 已做过；stash 段1 已消费）。
- 分支A（people_n>0 && !no_cache && phase!=ModelChain）：机械 fill_sex/fill_profile+save 后，ScanClean → act_log＋写 gate_relations＋返回暂停；All → 原模型串。
- 分支B：ModelChain 轮整体跳过 scan/空表清理，cok=true、cmsg="分段续跑：关系表模型核对（人物表以盘上为准）"；ScanClean 轮跑 scan＋空表清理＋机械补性别 save 后写 gate_relations 返回暂停，scan 失败/取消时不写闸、返回失败文案（断点仍停 gate_cast，▶ 可重试）。
- ModelChain 统一走分支B的模型串（七步进度 0.63→0.985）＋cast_age_sync_book 入库＋act_log＋_timeline_import_tail——入库对沿用表的书是纯机械补锚，多跑无害（spec 段3 契约含入库）。
- 段3"以盘上为准"由函数入口 novel_cast_load_local 天然满足（断点续跑是新的调用，无内存旧值）。

### novel_import(gates)
签名末位加 `gates: bool`（novel_ui 传 payload gates 缺省 false；core 测试同步补参）。三出口在 `_with_cast_in_import_guarded(..., CastPhase::All)` 之前：`if gates { return (true, pause_at_gate(name,"gate_cast",path,no_cache,progress)); }`——pause_at_gate 写断点＋progress(闸文案)＋返回标记；不做 temp_cleanup、不删 .导入中。guarded 调用全部补 CastPhase::All 实参。

### novel_import_resume(name, progress, stop)
读 `.导入进度.json`：不存在 → `(false,"这本书没有暂停中的导入")`；stage=gate_cast → guarded(ScanClean, no_cache=断点记录)：返回 PAUSED → `(true,"PAUSED:gate_relations")`，否则 `(false, out)`（取消/扫描失败，断点不动）；stage=gate_relations → guarded(ModelChain, no_cache=false) → 删断点＋.导入中＋novel_import_temp_cleanup → `(true, out)`；未知 stage → `(false, ...)`。src_path 空时回落 novel.json src；genre 取 novel.json。不走拒绝重导守卫。

### app 接线
- "import" 臂尾参加 `a["gates"].as_bool().unwrap_or(false)`。
- "import_resume" 臂：`novel::novel_import_resume(&name, &mut prog, &stop)`（name 取 payload p["name"]，服务参数沿用线程头 set_env 通道）。job 尾部清理 match 不含 import_resume → 取消不清中间件。
- 线程收口：`if let Some(stage)=novel::import_paused_stage(&res.1){ job_finish(true, novel::import_gate_label(&stage).to_string(), "novel:import_paused"); } else { job_finish(...) }`。
- `pub(super) fn novel_import_gate(p)`：Paths::detect → novel::book_dir(novel_root_of) → 读 .导入进度.json → `{"ok":true,"paused":bool,"stage":...}`；无文件/书目录不在 → `ok:true,paused:false,stage:""`。lib.rs dispatch 加 `"novel_import_gate" => novel_import_gate(&p),`。

### GUI
- index.html .nv-jobrow：#nv-cancel 后加 `<button ... id="nv-resume" class="btn-ghost small ibtn ibtn-sm hidden" data-nvact="resume" title/data-tip="继续导入（下一段）">▶ svg</button>`（play 三角，stroke 图标族）。
- style.css 968-969 挂点旁：`.nv-jobstrip .nv-jobrow #nv-resume { flex: 0 0 auto; }`。
- app.js checkNovelJob：cancel disabled 行后加——`paused = !js.busy && js.last && js.last.kind==="novel:import_paused"` → #nv-resume 显隐；paused 时 nv-job-stage 文案/标题＝js.last.msg。其他 busy/last_kind 一律隐藏。
- onNvButton：`resume` 分支 → `startNovelJob('import_resume', { ...nvSrv() }, activeBook() || curBook)`（无书 toast 拒绝）。startNovelJob 已带 busy 钩子。
- 导入表单：nocache 前加 `{ key:'gates', label:'分段导入（人物、关系提取后各暂停一次，人工修改完点 ▶ 继续）', type:'check', value:true }`；payload 加 `gates: !!f.gates`。
- openBookDetail：loadNovelDetail 链后 fire-and-forget `checkImportGate(name)`——call novel_import_gate，paused 则去 hidden＋写 nv-job-stage＋toast「该书有暂停中的导入（停在人物闸/关系闸），可点 ▶ 继续」。
- applyNvArchiveLock 白名单不含 resume：归档书自动禁用 ▶（novel_job 入口本就拒归档书，双保险）。

### 测试（guard_tests，port=0 沙箱）
env_at 泛化 env_port(nr,sr,port)（env_at 保持调 port=1 不动既有断言）。新增 5 条：分段导入停在人物闸／人物闸续跑停在关系闸／关系闸续跑完成清断点／不勾选分段导入无断点文件一次跑完／暂停期间改盘上人物表段3保留。全部 novel_import(gates)/novel_import_resume 直调，stop=||false。

## 兼容与风险
gates 缺省 false、CastPhase::All 默认路径＝旧行为逐字不变（三处调用点仅补实参）。last_kind 用 "novel:import_paused"（简报字面 "import_paused" 会被 checkNovelJob kind 过滤挡掉，GUI 永远看不到 ▶——推翻简报细节之一，spec 已记）。job_progress 每段是新 job（job_begin 重置 pct），阶段数字不回退。cancel_job 语义不碰（暂停＝任务已结束）。风险：段1 无服务（port=0）时分支 a 停人物闸，段2 resume 直接落关系闸、段3 收口——无模型参与，等价旧"没服务＝跳过"。

## REQ-001 实现与验证
with_cast_in_import.rs：新增 CastPhase/暂停常量/闸文件助手/label；_with_cast_in_import(_guarded) 加 phase 参数与三阶段分支；novel_import 加 gates 参数与三出口闸；新增 novel_import_resume。验证：V-001（5 条新单测）＋V-002（回归）。

## REQ-002 实现与验证
novel_ui.rs import 臂透传 gates、新增 import_resume 臂、收口 PAUSED 映射；lib.rs dispatch 加 novel_import_gate；novel_import_gate 函数。验证：V-002 回归（app 编译＋既有 8 测）＋V-003 冒烟（服务重启后对不存在的书调 novel_import_gate 不崩）。

## REQ-003 实现与验证
index.html/style.css/app.js 按上述 GUI 节。验证：V-004 node --check app.js＋字面锚点 grep。

## REQ-004 实现与验证
见测试节；回归口径照 spec。验证：V-001、V-002、V-005 fmt 零漂移、V-006 debug/release build 通过。
