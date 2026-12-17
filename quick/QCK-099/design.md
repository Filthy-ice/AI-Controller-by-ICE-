Change: QCK-099
Version: v0.1
Spec-Hash: 16ab02b9efdb88f4a455772fe0671bb07905e91349eefd0a6c404bc112af2e2c

# QCK-099 Design

## 实现与验证
- `crates/saobing-core/src/cast.rs`：`SCAN_PROMPT` 修改 age/sex/cue 字段说明，新增 3.1 上下文推断规则，放宽关系规则 6 为可按上下文推断性别；`CAST_UPDATE_PROMPT` 为新增人物增加年龄/性别上下文推断，保留已有角色年龄约束；新增 `norm_sex` 将 男性/女性/male/female 归一为 男/女，并应用到扫描、增量更新和状态卡补性别处；新增提示词断言单测。
- `crates/saobing-core/src/novel/n06.rs`：导入反推人物状态卡时要求性别/年龄按上下文推断补全（允许约数/范围，注明与设定卡“只写原文出现”区分）；新建作品提示词要求作者未写时合理设定年龄性别。
- 验证：`cargo build --offline --workspace`、`cargo test --offline --workspace` 140 passed；OCR 2 个改动文件已审；重启服务加载新提示词，模型 PID 1036589 保留。
