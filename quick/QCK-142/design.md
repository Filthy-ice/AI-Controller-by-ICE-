Change: QCK-142
Version: v0.1
Spec-Hash: 4b87f10959cb90fe1b1b104d3d95fc5f2de1864f8afc2f3aa81aebdb1e39518f

# QCK-142 Design

## 实现与验证
- `crates/saobing-core/src/novel/n06.rs`：新增归档条目解析/写回、5章基础概述生成、某层超过20条合并相邻两条到上一级的分层滚动算法，及 `novel_archive_sync`/`novel_archive_maybe`；注入块按条目输出。
- `crates/saobing-core/src/novel/n18.rs`：记忆更新末尾调用归档同步。
- `crates/saobing-core/src/novel/n16.rs`：手动压缩剧情卡前触发归档同步；压缩「其他」提示与校验要求线索/接点/物品/时间线原样保留。
- 验证：`cargo test --offline --workspace` 158 passed；OCR rule、构建通过；服务与界面已重启。
