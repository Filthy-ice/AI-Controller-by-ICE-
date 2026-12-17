Change: QCK-083
Version: v0.1
Spec-Hash: a09c1ba75389b89997eebfb57bc88a38667d3c302b825a513cc842962a107a6f

# QCK-083 Design

## 实现与验证
- `crates/saobing-app/app/app.js`：`castGraphSvg` 用无环 DFS 按关系代际差分层，忽略冲突/循环边并按连通分量归零；补全伯公/伯婆/叔公/婶婆和侄辈等角色词；压缩空层、减小行距与同层连线通道高度。最新测试书关系图 776×740、6/4/2 三行。
- `crates/saobing-core/src/novel/n14.rs`：写章调用 `novel_update_memory` 时把内部进度映射到 0.75~0.90。
- `crates/saobing-app/src/lib.rs`：远程写章进度按最近实测 617 秒重排（写作 0.02~0.31、记忆 0.31~0.36、人物表 0.36~0.995），本地保持原映射。
- 验证：`cargo test --offline --workspace` 136 项通过；服务与界面重启，模型 PID 1036589 未重启；最新关系图 Node 验证 776×740。
