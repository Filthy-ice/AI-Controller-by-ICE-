Change: QCK-277
Version: v0.1
Spec-Hash: 2325b61b66bafdd3a775a2501a6d38566f4848b73800eb9b5c2a8d5d0c904fed

# QCK-277 · Design

## 实现方案
- 仓库：controller（`/home/zhanghaobing/骚冰控制器-rs`，branch main，基线 commit 4d68797＋未提交工作树）。
- 11 个文件（/tmp/qck277-s1-diff.patch，+157/−51）：`crates/saobing-core/src/cast.rs`、`cast/{calls,card_relations,merge,prompt_graph,refine,relation_audit,scan_core,update}.rs`；`crates/saobing-app/src/lib.rs`、`crates/saobing-app/app/app.js`。
- 改动性质：提示词口径文本＋注入点、前端保存校验、后端消息透出与测试；不改 RPC 命令契约与参数结构、不改数据库/schema、不写任何真实书数据、无业务状态机变化。提交推送按用户授权。
- 全脱敏：设计与测试只用「测试书甲／人物甲／人物乙」通用词。

## REQ-001 实现与验证
- cast.rs:62 新增 `pub const REL_PRIMARY_RULES`（第一关系优先；亲缘成立时配偶/情人层明写也不留；玩笑/昵称不构成依据；无亲缘时配偶/情人正常建边；仅注入关系入口）。
- 验证：V-001（core 回归含口径断言）、V-004（旧字面清零 grep）。

## REQ-002 实现与验证
- 注入行号：scan_core.rs:512、refine.rs:271、relation_audit.rs:244、card_relations.rs:374、update.rs:452、prompt_graph.rs:797（均 `push_str(&format!("\n{REL_PRIMARY_RULES}"))`，各恰好 1 次）；calls.rs:545 REL_CLOSURE_Q 规则2 内嵌第一关系口径（不 import 常量）。六处旧「多层并存」规则句改为「同一对人物最终保留哪几层按末尾的统一口径执行」并删除「不得用现实常识、伦理或亲属逻辑去否定原文明写的关系层」字面。
- 验证：V-005（守卫测试 `第一关系优先口径注入与旧并存字面清零`：每文件出现次数==1、旧字面拼接构造清零、calls.rs 含第一关系）、V-004（src 全量 grep 旧字面 0 命中）。

## REQ-003 实现与验证
- merge.rs sanitize 本体未动（QCK-275 已删互斥摘边矩阵），本单将并存断言测试改名/改向为 `sanitizer_is_mechanical_and_never_judges_relation_layers`：亲缘＋配偶两条边同进 sanitize 全保留、notes 空——断言代码不判层，语义归模型。
- 验证：V-005（sanitizer 守卫）、V-001。

## REQ-004 实现与验证
- app.js:4218 `relFromParentRoles`：角色词表（父亲/爸爸/爹/父/养父/继父；母亲/妈妈/娘/母/养母/继母；儿子/子/养子/继子；女儿/闺女/女/养女/继女）→ 一长辈一晚辈时按性别方向返 父子/父女/母子/母女，口径同后端 rel_from_parent_child；buildCastOut 改 forEach：整行全空跳过、rel 空先机械补词、缺甲名/乙名/关系词或甲乙同名收集 `第N行…` 到 `out.__edgeProblems`；saveCast problems 非空 toast（最多列 6 条）返回 false 阻止保存，成功路径 delete 临时键。
- 验证：V-002（app 回归）、`node --check app.js`（见 V-003 build 日志同轮执行记录）。

## REQ-005 实现与验证
- lib.rs:1593 cast_save：`let (notes, _) = cast::sanitize_relation_gender(&cast);` 成功 msg 拼「人物表已保存（机械修正：take(6) join "；"）」；app 测试 `cast_save_返回机械修正提示`（tmp 目录 测试书甲.json，人物甲/乙＋父女/夫妻边＋重复边触发 notes）。
- relation_audit.rs:152-166 pre_note「保存前机械修正：take(6)…；」拼进 :288/:291 复核 msg，空 edges 提前返回路径 :167 也带 pre_note。
- 验证：V-006（app 测试过滤运行）。

## REQ-005 边界
- 透出只改消息文本，不改 RPC 返回结构（仍 {ok,msg}）；不改保存落盘内容（sanitize 结果本就落盘）。

## REQ-006 实现与验证
- 回归：`cargo test -p saobing-core --lib` 367/0（/tmp/qck277-core-test.log）、`cargo test -p saobing-app` 8/0（/tmp/qck277-app-test.log:820）、`cargo build --workspace` Finished（/tmp/qck277-build.log）、`node --check` OK。
- 验证：V-001、V-002、V-003 当场重跑（check），不复用旧日志结果。

## 风险与回退
- 口径回归风险：第一关系优先会摘掉旧口径下保留的配偶/情人并挂层——by design（用户口径）；回退即 revert 本 commit，数据无需回滚。
- 验证命令均为本地只读/测试类，无外部副作用。
