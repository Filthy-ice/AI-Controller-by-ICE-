Change: QCK-178
Version: v0.1
Spec-Hash: 11ec46edfb64cab41ef8d601bbe0e3f541d154ad1c9fd0cf82a2efbe30afc658

# QCK-178 Design

## 实现与验证
- Token 上限：`novel.rs` MAX_OUT 8192→32768；`n16.rs` NOVEL_MAX_OUT 复用 MAX_OUT；`n14.rs` 思考上限 12288→24576；`n15.rs` 验收基数 1200→3000 且每项 60→150；续排/计划/卡片/蓝图/时间线/卷细化/章节计划/场景/人物表/文笔提取等调用固定上限普遍提高（2–4 倍，能从 MAX_OUT 的随全局提升）。
- 分卷：`plan_volume.rs` 在蓝图阶段范围连续覆盖续写区间时直接以这些范围为目标卷（不额外加已写章节卷），复用已有同范围描述，缺描述时让模型按固定阶段补内容；`n05/plan_rows.rs` 计划体检 out_vol 只查未写章节。
- 验证：`cargo test --offline --workspace` 176 通过；`cargo clippy` 无阻断错误；服务与界面已重启，8083/8089 保持运行。
