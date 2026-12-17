Change: QCK-047
Version: v0.1
Spec-Hash: 47158b0ed4e44f1e3631544d295890e4bc51627dce28312a8122c7dae69a4f69

# QCK-047 Design

## REQ-001/002 实现与验证
- `n16.rs`：新增人物状态块解析、死亡判断、后续计划/蓝图命中检索；人物状态压缩 prompt 注入特别规则及必须保守保留名单。
- `validate_compressed_card`：校验首行精确 `# 卡名`；故事线保留 主线/已发生/在跑的线索/下一章接点，其他保留原有小节顺序；人物状态头部无杂说明、每行保持 `- 字段：值`、必须保留人物块、活人/后续命中人物字段齐全。
- 压缩输出统一重建首行 `# 卡名`；校验失败不保存并报原因；`app.js` 说明同步。

## REQ-003 实现与验证
- `node --check`；`cargo test --offline --workspace`。
