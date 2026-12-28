Change: QCK-333
Version: v0.1
Spec-Hash: e2178b27aa7956fefb139de0eddc9c790fbffa9529ca7a47f5cdd55a404fdad4

# QCK-333 · Design

## 实现方案
QCK-331 推理轮的高内聚重排，分四块。core（crates/saobing-core/src/cast/refine.rs）：①新增 `pub enum RoleInferMode { Roles, Facs, Both }`（Clone/Copy/PartialEq/Debug），cast.rs 照 novel_cast_infer_roles 同款 re-export；`novel_cast_infer_roles` 签名 model 后加 mode。②提示词组装抽纯函数 `build_role_infer_q(people_desc: &[String], fac_desc: &[String], text: &str, mode: RoleInferMode) -> String`：内部沿用 ROLE_INFER_Q 的 `__FAC_RULE__`/`__PEOPLE__`/`__FACTS__`/`__TEXT__` 四占位替换（常量文本零改动）；Roles 强制 fac 段空（等价现有"无势力表"路径），Facs/Both 按 fac_desc 实际空否。③important 补缺抽纯函数 `apply_fac_important(rows: &mut Vec<Value>, got_fac: &[String]) -> usize`（现 :1115-1133 内联逻辑原样搬：只填空缺、手动 true/false 均不覆盖、表外名跳过）。④函数体按 mode 分流：Roles——跳过 faction_load（fac_desc/fac_lookup 恒空）、apply 阶段只跑 apply_role_lines、不 faction_save；Facs——早退闸 `if fac_desc.is_empty() { return (true, "主要势力：没有势力表，跳过".into()) }` 置于模型调用前、apply 阶段跳过 apply_role_lines 与 cast save、只跑 apply_fac_important＋faction_save；Both——现状。进度/消息文案分流：Roles「叙事角色：正在按叙事视角推理人物角色…」「叙事角色：标了 N 人…」；Facs「主要势力：正在推理…」「主要势力：标了 N 个…」；Both 现状文案不动。挂点（crates/saobing-core/src/novel/n08/with_cast_in_import.rs）：⑤挂点 A——`pre_gate_cast_repair`（:150-209）末尾 infer_calls 步后、notes.join 前加第六步：`progress("人物表：正在推理叙事角色…", 0.58)`，内层 `|st, pc| progress(st, 0.58 + 0.06 * pc.clamp(0.0, 1.0))`，`guarded_cast_step("推理叙事角色（人物段）", || crate::cast::novel_cast_infer_roles(&novel_root(), &store, name, pt, &cur_model(), RoleInferMode::Roles, &mut nprog))`，说明非空进 notes；port=0 照尝试（函数内模型调用失败出口出说明，与链上五步口径一致）；1 定义＋4 调用守卫（:3276-3280）不破。⑥挂点 B——resume "gate_faction" 分支（:2003-2022）旧轮改 `RoleInferMode::Facs`、guarded label 改「推理主要势力」、act_log 改「《{name}》导入：主要势力推理——{rmsg}」、注释改 QCK-333 口径（人物段已在人物闸前跑，此处只补主要势力空缺）；位置（去重检查后、extract_items 前）与 progress 映射 0.67+0.02×pc 不变。⑦挂点 C——`_with_cast_in_import_guarded`（:927-968）`Ok(s)` 臂：`phase == CastPhase::All` 时（生产 All 仅 :1745/:1824/:1878 三入口＝gates=false 全跑路完成点；:2444/:2504/:2659 为测试直调不经 wrapper；gates=true 段路收尾走 :2265 不经 wrapper——单点覆盖、不会重复打段路）跑 `guarded_cast_step("推理叙事角色与主要势力", || …RoleInferMode::Both…)`，progress `("导入收尾：推理叙事角色与主要势力…", 0.96)`＋内层 `0.96+0.03×pc`，结果只 act_log（「《{name}》导入（无断点全跑）：叙事角色推理——{msg}」），返回 s 不改、不阻断；Err（panic）臂不跑。⑧调用点同步：novel_create.rs:248（开书探测）、novel_ui.rs:988（手动 RPC）补 `RoleInferMode::Both` 实参，行为零变化；refine.rs 既有测试调用点补 mode 实参（断言意图不变）。前端零改动（app.js:8475 RPC 参数不含 mode）。测试：⑨新增 build_role_infer_q 三 mode 断言、apply_fac_important 三态断言、Facs 空表早退断言（port=1 无服务亦可测：早退先于 chat）、源码守卫（wrapper Ok 臂含 All 条件＋Both 轮、gate_faction 分支含 Facs、pre_gate_cast_repair 含 Roles）。装载：⑩纯后端——不 cargo clean，普通 build；裸 grep 二进制「推理主要势力」「导入收尾：推理叙事角色与主要势力」各 ≥1；空闲门、GUI unit saobing-gui-qck333；派收口单前 leader 存盘确认闸。权威设计＝.qwen-progress/nrole333-lead.md（行为矩阵与挂点成稿逐字落盘）。行号为快照（HEAD=aad8f3d），落盘前现场 re-grep。文笔库表零改动。

## REQ-001 实现与验证
refine.rs：RoleInferMode 枚举＋re-export、签名加 mode、build_role_infer_q 与 apply_fac_important 两纯函数、函数体三 mode 分流（Roles 跳势力加载/nrole only；Facs 空表早退/important only；Both 现状）、文案分流；ROLE_INFER_Q/parse_role_lines/apply_role_lines/clip_roles_book_text/manual 铁律/采样口径零改动。验证：单测（三 mode 提示词断言、apply_fac_important 三态、Facs 早退）＋cargo 全绿。

## REQ-002 实现与验证
with_cast_in_import.rs 挂点 A（pre_gate_cast_repair 第六步 Roles，progress 0.58+0.06×pc，guarded，port=0 照尝试）、挂点 B（gate_faction 分支改 Facs＋label/act_log/注释，位置与映射不变）、挂点 C（wrapper Ok 臂 phase==All 跑 Both，0.96+0.03×pc，act_log only，panic 臂不跑）；novel_create.rs/novel_ui.rs 补 Both；既有测试调用点补实参。验证：源码守卫（三挂点各自断言＋1 定义 4 调用计数不破）＋cargo 全绿；真机行为留 V-004 后用户目视。

## REQ-003 实现与验证
Rust 新增单测四组＋守卫三条（见实现方案⑨）；node 套件零改动。验证：cargo test 计数只增不减＋node 276 持平。

## REQ-004 实现与验证
回归四件套：cargo test --workspace --offline 683/0/1 只增不减；cargo fmt --check 零；node --test tests/*.test.mjs（cwd crates/saobing-app/app，显式 glob）276 持平；cargo build --offline exit0。日志 /tmp/qck333-{cargo,fmt,node,build}.log。

## REQ-005 实现与验证
装载 V-004：普通 cargo build（无前端变更不 clean）→裸 grep 二进制「推理主要势力」「导入收尾：推理叙事角色与主要势力」各 ≥1→空闲门双槽 busy:false（60s×15）→restart controller＋GUI unit saobing-gui-qck333（停旧 qck332）→IsViewable/_NET_WM_PID/lstart＞mtime→ping/pong→双槽复查→journal panic=0；8083/8089 不碰；派单前 leader 存盘确认闸。

## 影响与回滚
行为变化仅两处用户可感：①分段导入停人物闸时叙事角色列已有值（原来空着）；②势力闸过闸轮只补势力（原来 nrole＋important 一起）。gates=false 全跑路收尾多一轮 Both（原来零轮）。老断点书（停 gate_cast）续跑只跑 Facs，nrole 缺口手动按钮兜底——spec 边界如实记录。model 调用次数：分段路总轮数不变（一拆为二），全跑路＋1 轮（补缺口）。回滚：revert 本票提交即恢复 QCK-332 现状，无数据结构变更、无迁移。

## 验证层次
本地：V-001 cargo、V-002 fmt＋node、V-003 build。装载核验 V-004（纯后端口径，见 REQ-005）——required，装载收口另起单。无沙箱/生产/跨仓契约，environment local。ACCEPTED 留给用户真机业务验收（下一本导入停人物闸时看叙事角色列）。
