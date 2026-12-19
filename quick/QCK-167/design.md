Change: QCK-167
Version: v0.1
Spec-Hash: 7a9c73449dcdc0faf49bdc89cd5e9c585ff2aa490036db0442737d9766a3aad2

# QCK-167 Design

## 实现与验证
- `with_cast_in_import.rs`：新增 `guarded_cast_step` 包装人物表对账/补关系/补档案/多轮完善/核对称呼/补全称呼等模型步骤；`style_cast_scan` 与 `novel_timeline_rebuild` 各自加 `catch_unwind` 容错；`_with_cast_in_import_guarded` 作为整段关系表阶段兜底，异常时写带时间戳日志并调用时间线尾部继续完成导入。
- 单测验证 `guarded_cast_step` 捕获 panic 返回说明。
- 验证：`cargo test --offline --workspace` 170 通过；`cargo clippy` 无阻断错误；服务重启后 8083/8089 保持运行。
