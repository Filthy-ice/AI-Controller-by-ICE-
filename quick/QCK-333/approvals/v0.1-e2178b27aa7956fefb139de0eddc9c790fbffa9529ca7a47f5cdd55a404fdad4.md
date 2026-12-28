# QCK-333 · 叙事角色推理挂点高内聚拆分（人物段闸前跑／势力段闸后补缺／全跑路收尾兜底）

## 原始意图与来源
用户 2026-12-28 会话以高内聚原则质疑 QCK-331 挂点设计：「还有我记得之前说过，高内聚，为什么人物的叙述角色非要等势力提取完后一起呢？」→ leader 承认原挂点是省一轮模型调用的取舍、提出按数据就绪时机拆段的重设计 → 2026-12-29 用户裁定「都做，还有内聚也做」＝全链授权（开票→实施→回归→审diff→提交推送→装载；装载前 leader 存盘确认闸照旧）。权威设计＝.qwen-progress/nrole333-lead.md（设计成稿表与挂点矩阵以该文件为准，逐字落盘）。

## 目标与非目标
目标：①`novel_cast_infer_roles` 加 mode 参数（Roles/Facs/Both）：Roles 只推 nrole（提示词不带势力段）、Facs 只补主要势力 important 空缺（不碰 nrole，空势力表早退不调模型）、Both＝现状全量；提示词组装与 important 补缺各抽一个可测纯函数。②三个挂点：**新挂点 A**——`pre_gate_cast_repair` 末尾加 Roles 轮（人物闸暂停前跑完，用户停人物闸时叙事角色列已有值）；**改挂点 B**——resume gate_faction 分支的 QCK-331 旧轮改 Facs（位置不动）；**新挂点 C**——`_with_cast_in_import_guarded` 的 Ok 臂且 phase==CastPhase::All 时跑 Both 轮（gates=false 全跑路收尾兜底，修 QCK-331 已知缺口）。③手动按钮与开书探测调用点补 Both 实参，行为零变化。④守卫测试与单测、回归四件套基线只增不减。
非目标：断点迁移特判（现存停 gate_cast 的老断点书续跑只有 Facs 轮，nrole 缺口由手动按钮兜底，如实接受）；gates=true 段路收尾（_timeline_import_tail 路）不加轮（避免第三轮重复烧模型）；ROLE_INFER_Q 常量文本、parse_role_lines/apply_role_lines/clip_roles_book_text/manual 铁律/60000 字采样口径零改动；前端 app.js/index.html/style.css 零改动（RPC 参数不含 mode）；文笔库表零触碰；九词词表与 QCK-332 全部语义零改动。
仓库范围：controller（crates/saobing-core：cast/refine.rs、cast.rs（仅 re-export）、novel/n08/with_cast_in_import.rs、novel/n06/novel_create.rs；crates/saobing-app：src/novel_ui.rs）。行号为快照（HEAD=aad8f3d），落盘前现场 re-grep。

## 事实与假设
| 标签 | 结论 | 来源 / commit / 环境 / 时间 |
|---|---|---|
| FACT | refine.rs:950 `novel_cast_infer_roles` 内 `has_facs = !fac_desc.is_empty()` 已控制 `__FAC_RULE__`/`__FACTS__` 占位（:1082-1094）——「势力表空只填 nrole」是现有行为，Roles 模式＝强制视为无势力表 | 源码审读 2026-12-29 |
| FACT | important 只填空缺逻辑内联在 :1115-1133（手动置过的 true/false 均不覆盖）；nrole 回填走 apply_role_lines（:1113，manual 跳过铁律在内） | 源码审读 |
| FACT | `pre_gate_cast_repair` :150-209 恰 1 定义＋4 调用（:989/:1060/:1215/:1680），源码守卫 :3276-3280 锁死计数；四处全在 pause_at_gate("gate_cast") 之前；函数内已有 store/pt 可用；现有五步 progress 0.08→0.58 | 源码审读＋守卫测试 |
| FACT | QCK-331 旧轮在 resume "gate_faction" 分支 :2003-2022（去重检查后、extract_items 前，progress 0.67+0.02×pc，label「推理叙事角色」） | 源码审读 |
| FACT | `_with_cast_in_import_guarded` :927-968 Ok(s)＝最终消息；生产代码 CastPhase::All 只从 :1745/:1824/:1878 三处进（全在 novel_import 的 gates=false 完成路径）；:2444/:2504/:2659 的 All 全是测试直调 `_with_cast_in_import`（不经 wrapper）；gates=true 段路收尾走 :2265 `_timeline_import_tail` 不经 wrapper——wrapper Ok 臂＋phase==All＝gates=false 完成点唯一单点 | 源码 grep＋审读 |
| FACT | 切章落盘发生在人物闸暂停前，pre_gate_cast_repair 时全书正文已在盘上（clip_roles_book_text 有料） | QCK-331 实测 |
| FACT | 调用点全集：with_cast_in_import.rs:2010、novel_create.rs:248（开书探测）、novel_ui.rs:988（手动 RPC）、app.js:8475（前端 startNovelJob，参数不含 mode） | grep cast_infer_roles |
| FACT | 回归基线：cargo 683 passed/0 failed/1 ignored、node 276 pass/0 fail、fmt 零、build exit0 | QCK-332 收口实测 |
| ASSUMPTION | 用户手头《爸爸给的性福.txt》停 gate_cast：断点在盘上，controller/GUI 重启安全；GUI 未存盘手改会被重载冲掉→装载前 leader 存盘确认闸 | with_cast_in_import.rs:42 暂停语义 |

## 行为与验收
### REQ-001: mode 参数与纯函数拆分（refine.rs）
新增 `pub enum RoleInferMode { Roles, Facs, Both }`（Clone/Copy/PartialEq/Debug），导出路径同 novel_cast_infer_roles（crate::cast:: 可见）；`novel_cast_infer_roles` 签名在 model 后加 mode。行为矩阵：Roles＝跳过势力表加载（fac_desc 恒空）、提示词不带势力段、只回填 nrole、不 save facs；Facs＝提示词带势力段、不跑 apply_role_lines 不 save cast、只做 important 补缺、势力表空时早退 `(true, "主要势力：没有势力表，跳过")` 不调模型；Both＝现状。提示词组装抽纯函数 `build_role_infer_q(people_desc, fac_desc, text, mode) -> String`（ROLE_INFER_Q 常量零改动，mode 决定 `__FAC_RULE__`/`__FACTS__` 是否置空）；important 补缺抽纯函数 `apply_fac_important(rows: &mut Vec<Value>, got_fac: &[String]) -> usize`（只填空缺、手动 true/false 均不覆盖、表外名跳过——:1124-1128 逻辑原样搬）。进度/消息文案按 mode 分流（Roles「叙事角色：…」、Facs「主要势力：…」、Both 现状不动）。
边界：parse_role_lines/apply_role_lines/clip_roles_book_text/manual 铁律/60000 字采样/act_log 丢弃行纪律零改动。

### REQ-002: 三挂点与调用点同步（with_cast_in_import.rs / novel_create.rs / novel_ui.rs）
挂点 A：`pre_gate_cast_repair` 末尾（infer_calls 步后、notes.join 前）加第六步——`progress("人物表：正在推理叙事角色…", 0.58)`、内层映射 `0.58+0.06×pc`、`guarded_cast_step("推理叙事角色（人物段）", …RoleInferMode::Roles…)`，说明进 notes；port=0 照尝试（失败出口出说明，链口径一致）；1 定义＋4 调用守卫计数不破。挂点 B：resume "gate_faction" 分支旧轮改 `RoleInferMode::Facs`、label「推理主要势力」、act_log「主要势力推理——{rmsg}」、注释改 QCK-333 口径；位置与 progress 映射（0.67+0.02×pc）不变。挂点 C：wrapper `Ok(s)` 臂、`phase == CastPhase::All` 时跑 `guarded_cast_step("推理叙事角色与主要势力", …Both…)`，progress `("导入收尾：推理叙事角色与主要势力…", 0.96)`＋内层 `0.96+0.03×pc`，结果只 act_log（「《{name}》导入（无断点全跑）：叙事角色推理——{msg}」），返回消息不改、不阻断；Err（panic）臂不跑。调用点同步：novel_create.rs:248、novel_ui.rs:988 补 Both 实参（行为零变化）；refine.rs 既有测试调用点补 mode 实参（断言意图不变）。
边界：现存停 gate_cast 老断点书续跑只跑 Facs 轮，nrole 缺口手动按钮兜底，不做迁移特判；gates=true 段路收尾（:2265）不加轮。

### REQ-003: 守卫测试与单测
Rust SHALL 有：①build_role_infer_q——Roles 提示词不含「【势力表】」段与 FAC_RULE 句、Facs/Both 含（有势力表时）；②apply_fac_important——只填空缺、手动 true/false 均不覆盖、表外名跳过；③Facs＋空势力表早退 (true, 跳过说明) 不调模型；④新源码守卫——wrapper Ok 臂含 phase==CastPhase::All 条件与 Both 轮、gate_faction 分支含 Facs、pre_gate_cast_repair 含 Roles（1 定义＋4 调用既有守卫不破）；⑤既有测试补 mode 实参后全绿。Node 零改动（前端不动），基线 276 持平。测试数量只增不减。

### REQ-004: 回归
回归四件套基线只增不减：cargo test --workspace --offline 683/0/1；node --test tests/*.test.mjs（cwd crates/saobing-app/app）276；cargo fmt --check 零；cargo build --offline exit0。日志 /tmp/qck333-cargo.log、/tmp/qck333-fmt.log、/tmp/qck333-node.log、/tmp/qck333-build.log。

### REQ-005: 装载
纯后端改动：无 app/ 变更→不需要 cargo clean -p saobing-app，普通 cargo build --offline；debug 二进制裸 grep「推理主要势力」「导入收尾：推理叙事角色与主要势力」各 ≥1（后端串明文可见）。空闲门双槽 busy:false（60s×15）→ restart controller＋GUI unit saobing-gui-qck333（停旧 qck332）→ IsViewable/_NET_WM_PID/lstart＞mtime → ping/pong → 双槽复查 → journal panic=0；8083/8089 不碰。**派装载收口单前 leader SHALL 先向用户确认 GUI 表内改动已存盘或可重载**（现存一本停人物闸的导入，断点在盘上安全）。

## 未决问题
无阻塞。

## 允许动作与停止条件
批准允许本地实现、验证与收口装载（用户全链授权原话在案；装载一步另经 leader 存盘确认）。停止条件：挂点 C 条件破绽（gates=true 段路误触发 Both 轮）、pre_gate_cast_repair 守卫计数被迫变更、mode 拆分导致 QCK-331/332 既有语义（manual 铁律、九词过滤、important 只填空缺）回归、cargo/node 基线回归 → 停下回报。事实推翻前提记 SPEC_DEVIATION 退回评审。

## 时间估算
refine.rs mode 拆分与纯函数约 40 分钟；三挂点与调用点同步约 30 分钟；测试与回归四件套约 40 分钟；票面收口约 15 分钟。

## 验收
V-001 cargo test --workspace --offline 全绿（基线 683/0/1 只增不减），日志 /tmp/qck333-cargo.log。
V-002 cargo fmt --check 零＋node --test tests/*.test.mjs 基线 276 只增不减，日志 /tmp/qck333-fmt.log、/tmp/qck333-node.log。
V-003 cargo build --offline exit0，日志 /tmp/qck333-build.log。
V-004 真机装载核验（纯后端口径：裸 grep 两串各 ≥1、空闲门、GUI unit saobing-gui-qck333；派单前 leader 存盘确认闸）——required:true，装载收口另起单。
