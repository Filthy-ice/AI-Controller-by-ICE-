Change: QCK-202
Version: v0.1
Spec-Hash: 39c1d40332ca5a5c4db6947cf12fdfd0e1501878fdf2a1d399e1bddd63862b3d

Change: QCK-202
Version: v0.1

# QCK-202 Design

## 实现与验证
- `novel_archive_path.rs`：规划一致性校对规则去掉“保留分卷字段”表述，改为只保留时间跨度/结局走向/重要人物成长/关键阶段/建议总章数等已有字段，明确不另加分卷字段。
- 验证：`cargo test --offline --workspace` 181 通过、clippy 无阻断错误；构建重启服务与界面。
