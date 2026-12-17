# 骚冰模型控制器（Rust 版·重新迁移·全部完成）

2026-12-15 重启的**全新重迁**：旧 Rust 工程整份归档到
`~/骚冰留底/20261215-214441-旧Rust迁移移除前/`，这里从当前旧源码（`~/llama-console.py`
21,772 行、`~/llama-gui.py` 8,850 行）重新开始，全部 8 页与核心逻辑逐片搬。

- 计划与进度：`规格/00-总纲.md`
- 跑起来：`cargo run --offline -p saobing-app`；检查：`cargo test --offline --workspace`
- 旧 Python 文件只读，本工程不改它们一行


迁移状态：8 页与核心逻辑已全部从当前旧源码重迁完成（2026-12-15）；界面用 `cargo run --offline -p saobing-app` 启动。
