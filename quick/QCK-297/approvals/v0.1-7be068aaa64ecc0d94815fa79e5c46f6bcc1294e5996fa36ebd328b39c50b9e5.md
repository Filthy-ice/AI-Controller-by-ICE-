# QCK-297 · 分段导入暂停文案残留＋记忆闸提前到记忆卡落盘即停

## 原始意图与来源
用户实测（2026-12-24 主会话，QCK-295 分段导入首轮使用）两个缺陷，均已确认修复方案：

> "他提取完记忆卡之后，没有卡带。就是说，他没等我审核那个记忆卡。直接就走后面流程。"
> "下面的这一行提示还卡在哪？"

- 缺陷A：暂停文案行（nv-job-last）在 ▶ 续跑跑动期间残留不清，旧暂停提示挂一整轮；且暂停空闲时 stage 行与 last 行重复显示同一文案。
- 缺陷B：记忆闸（gate_memory）停得太晚——现停在"整个记忆段跑完"（记忆卡→续写蓝图确认→章节计划/排大纲之后），用户要求"记忆卡落盘即停"等他核对记忆卡，蓝图确认/排计划/收口放到 ▶ 之后。

## 目标与非目标
- 目标：
  - A：checkNovelJob 在任务 busy 时清空 nv-job-last；busy→idle 落定时若本轮是 import_paused 收口，不再重复写 last 行（stage 行已显示暂停文案），toast 保留。
  - B：记忆段拆成"写四张记忆卡"与"蓝图/计划尾巴"两段。gate_cast 续跑只跑写卡段（reread 时 reread 链内同样只到卡），跑完摘要即停 gate_memory，断点记 mem_phase="cards" 并携带模型顺带给出的 blueprint_raw/plan_txt；再 ▶ 先补跑尾巴（蓝图校对→作者确认→章节计划）再收口。尾巴里「人物状态」段改为盘上 人物状态.md 现读——暂停期用户改卡即以盘上为准。
- 非目标：不改段1 无记忆路、不勾分段路径、手动重读入口（novel_ui reread）与段1 内联记忆路的行为（一律 cards_only=false，行为与现状一致）；不改闸文案 import_gate_label；不改 novel_ui.rs 的 last_kind/gate 字段语义（QCK-295 守卫测试必须继续绿）；不碰 QCK-296 守卫代码与词表。

## 事实与假设
| 标签 | 结论 | 来源 / commit / 环境 / 时间 |
|---|---|---|
| FACT | 缺陷A 坐标：app.js checkNovelJob :2908-2910 只在 !js.busy 时写 nv-job-last（busy 期间无人清）；:2917-2920 busy→idle 再写 last.msg；:2892-2907 暂停态 show 分支把暂停文案写进 nv-job-stage（与 last 行重复） | HEAD=d6510cd Read，2026-12-24 |
| FACT | 缺陷B 坐标：with_cast_in_import.rs novel_import_resume :1323-1419 gate_cast+memory 续跑整段记忆（含蓝图确认/排计划）后 :1415-1418 才停 gate_memory；尾巴全在 n06/import_plan_judged_finished.rs _novel_import_memory :86-239（写卡 :55-76，拆分点在两者之间）；断点 ctx ImportGateCtx :72-88 | 同上 |
| FACT | _novel_import_memory 调用点：段1 内联（with_cast_in_import.rs :1150）、resume（:1393）、重读链（novel_model_reread_2.rs :133）、票内测试；novel_model_reread 调用点：novel_ui.rs :1078（手动重读）、段1 内联 :1216、resume :1364、测试 | grep 全仓，2026-12-24 |
| FACT | 蓝图/人物校对函数在模型不可用时原样返回草稿（audit_blueprint_characters/against_plan fail→draft），generate_plan_from_blueprint 失败走分批续排兜底且只记消息不 fail——port=1 离线测试可走通 tail 全链 | novel_archive_path.rs :384/:460，2026-12-24 |
| HYPOTHESIS | 旧断点（无 mem_phase 字段，含用户盘上现存那本）续跑直接收口即等价 QCK-295 现行为，兼容不破坏 | 代码路径推导＋既有测试 |

## 行为与验收
### REQ-001: 缺陷A——跑动期清空 last 行＋暂停落定去重
WHEN 小说任务 busy THEN 系统 SHALL 清空 nv-job-last 文本；WHEN 空闲且非 import_paused 收口且 last.ok 非空 THEN SHALL 写 last.msg；WHEN busy→idle 落定且 last.kind=='novel:import_paused' THEN SHALL NOT 再写 nv-job-last（stage 行已显示暂停文案），toast 与后续刷新保持不变。app.js include_str!/读文件守卫测试锁定 busy 分支含 nv-job-last 清空断言。

### REQ-002: 缺陷B——记忆卡落盘即停
拆分：_novel_import_memory 加 cards_only 参数并上交 (bp_raw, plan_raw)；cards_only=true 时写完四张卡（含 got 空判定）即返回，不跑蓝图/计划尾巴；cards_only=false 时写卡后直接调 novel_memory_plan_tail，行为与现状逐字一致。novel_memory_plan_tail（新 pub fn，同文件）承载原 :86-239 尾巴：已完结判定→蓝图校对（保留/确认分支）→作者确认→落蓝图→章节计划（失败分批续排兜底）→旧计划兼容→不续写模板；「人物状态」段改为盘上 人物状态.md 现读（不再依赖本次模型输出 sec）。novel_model_reread/_novel_model_reread 透传 cards_only 并上交 (bp_raw, plan_raw)；手动重读入口与段1 内联一律 cards_only=false。

### REQ-003: 断点扩展与续跑分流
ImportGateCtx 增 mem_phase/bp_raw/plan_raw（Default 空串），write_import_gate 落盘、resume 读取同步。gate_cast+memory 续跑：写卡段 cards_only=true（摘要照旧在停闸前跑完），停 gate_memory 时断点 mem_phase="cards" 且 bp_raw/plan_raw 入盘。gate_memory 续跑：mem_phase=="cards" → 按盘上章节重建 parts 长度 → novel_memory_plan_tail → 成功再 finish_segmented_import 收口删断点；tail 取消/失败 → 保留断点直接返回。mem_phase 空（旧断点）→ 直接收口，行为不变。import_gate_label 与 novel_ui.rs last_kind/gate 字段不动。

### REQ-004: 测试与回归
- 更新 记忆路断点续跑停记忆闸再收口：停闸时断点 mem_phase=="cards"、stage==gate_memory，且续写蓝图文件未出现（尾巴未跑）。
- 新增 gate_memory+mem_phase=cards 续跑：blueprint_cb 捕获确认流走到、落盘蓝图内容源自断点 bp_raw、收口后断点删除。
- 既有 分段导入记忆闸续跑完成清断点与导入中（旧 gate_memory 无 mem_phase）保持绿。
- app.js 清行守卫（novel_ui.rs 既有守卫测试内新增断言）。
- cargo test --offline 全绿（基线 core 436/app 9，报新数字）；cargo fmt --check 零漂移；cargo build --offline debug 成功；./sdd validate --offline 与全量 green。
- 边界：禁重启服务/GUI、禁 socket 任务命令、禁写任何书目录、禁调 8083/8089、不碰 QCK-296 守卫；测试全用假名假书目录。票收 VERIFIED，ACCEPTED 留用户下次开机实测。

## 未决问题
无阻塞项。

## 允许动作与停止条件
批准仅允许本地实现与离线验证（cargo test/build/fmt、sdd validate）、commit＋push origin main。禁止：重启/停止服务与 GUI、向 socket 发任务命令、修改任何书籍目录文件、调用 8083/8089 模型口、触碰 QCK-296 守卫代码与词表。证据与回报不得出现书里人名/剧情（测试固定假名）。事实推翻前提时记录 SPEC_DEVIATION 退回评审。

## 时间估算
开发 1-1.5h；离线回归 0.5h；无外部等待。
