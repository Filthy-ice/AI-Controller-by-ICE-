Change: QCK-045
Version: v0.1
Spec-Hash: 9dd2137c54dcac0bb71fe3aa2d2d881fdd190eca2a6dd4143bd2acf4d61c280f

# QCK-045 Design

## REQ-001/002 实现与验证
- `n06.rs::novel_extend_outline` 开头读取 `plan["total"]`：`pmax > total` 调用 `novel_plan_trim_after_total` 并返回清理结果；`n > total` 直接返回已排满提示，不调用模型；解析模型输出后过滤 `no > total` 的行。
- `n06.rs::generate_plan_from_blueprint` 解析后按 `cl["total"]` 过滤超界行。
- `n05.rs::novel_plan_trim_after_total` 重写 `大纲.md【章节计划】`，只保留章号 ≤ total 的行；清掉测试书 36–45 章。

## REQ-003 实现与验证
- `cargo test --offline --workspace`；本机 socket 调 `plan_extend` 验证测试书清空超界行，仅剩第35章结局章。
