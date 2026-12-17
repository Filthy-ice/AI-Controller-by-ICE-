Change: QCK-046
Version: v0.1
Spec-Hash: 930a3f718988271519fdb2166539154e63fcd903c02bbefd084ae85c2d88192a

# QCK-046 Design

## REQ-001/002 实现与验证
- `n05.rs::novel_detail_volume` 读取 `_plan["total"]`，对卷范围 `b` 取 min；`a > b` 返回错误。
- `n06.rs`：`novel_extend_outline` 解析模型行时循环过滤 `< n`/`> total`/重复；`generate_plan_from_blueprint` 过滤 `<= floor_no`/`> total`/重复。

## REQ-003 实现与验证
- `cargo test --offline --workspace`。
