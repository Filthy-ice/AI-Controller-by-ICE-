Change: QCK-029
Version: v0.1
Spec-Hash: f1d076609be4e549bce4d7fb0b6a033e2deadd4874aad6675fef9d07b6b3dc31

# QCK-029 · Design

## REQ 实现与验证
## REQ-001 实现与验证
- `cast.rs`：`novel_cast_fill_relations` 按原文段落候选对补直接关系（逐字依据+两人出现+性别角色校验）；`novel_cast_refine_p` 2 轮完善 `refine_relations_round`（新增/修正/删除候选）和 `novel_cast_fill_calls`；`fix_relation_words`/`fix_rank_and_dup_sex`/`fix_ancestor_roles_by_age` 收口；删除项仅拼入说明。
- 进度与入口：`novel_cast_update`、`n08.rs::_with_cast_in_import` 调用完善流程，依次报告关系/称呼/补全/入库阶段。

## REQ-002 实现与验证
- `cast.rs::novel_cast_infer_calls` 分块读取空 aa/ba，prompt 注入完整人物表（性别/年龄/身份/别称）、关系表和原文；结果经人物名/身份词/职场头衔/亲属角色匹配校验后只填空白；`lib.rs` 新增任务 `cast_calls_fill`；`app.js` 按钮改走该任务。
- 自动调用：`n08.rs::_with_cast_in_import`（新建与沿用分支）和 `cast.rs::novel_cast_update` 在称呼核对后调用；按钮与自动链路共用实现。

## REQ-003 实现与验证
- `cast.rs::_first_json_obj` 标准解析失败时回退 `parse_loose_json_obj`：去代码围栏、修字符串内未转义双引号、忽略空白与换行转义；`cast_update_from_text` 失败仍返回错误。
- 写章回归中出现模型返回代码块 JSON 的失败样本，修复后真实写章人物表更新成功。

## REQ-004 实现与验证
- `cargo test --offline --workspace`；2026-12-17 真实测试专用书导入 5 章与写第 6 章回归均成功，日志包含自动补全空称呼阶段与新增称呼数量。

## 影响与回滚
- 涉及仓库：`controller`；改动集中在 `crates/saobing-core`、`crates/saobing-app` 与 SDD 记录。回滚方式：Git 回退本次提交即可；不改变外部服务配置与用户数据格式的向后兼容读取。
