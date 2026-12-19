Change: QCK-201
Version: v0.1
Spec-Hash: f52d2589fd2947c63befe4c75c73abc4b04609c98996dd8dc46ebb2e808872d0

Change: QCK-201
Version: v0.1

# QCK-201 Design

## 实现与验证
- `novel_archive_path.rs`：移除导入蓝图、新书蓝图、蓝图模板中的“分卷：”字段；蓝图人物校对/规划一致性校对改为要求作者分卷数量与范围落实到关键阶段的章号范围与每阶段内容，不再引用蓝图分卷字段。
- `plan_volume.rs`：拆分蓝图提示增加优先级：同时存在按章节/阶段详细内容与其他概括性卷/分段说明时，以按章节/阶段详细内容为准；每卷内容必须按顺序保留该范围内全部关键阶段细节。
- 验证：`cargo test --offline --workspace` 181 通过、clippy 无阻断错误；构建重启服务与界面。
