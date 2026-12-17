Change: QCK-105
Version: v0.1
Spec-Hash: f1be4d7a93cff179c769ea398551a7c96ba28c700e442d37877343f3a17bb6bc

# QCK-105 Design

## 实现与验证
- `crates/saobing-core/src/novel/n14.rs`：新增草稿阶段辅助函数；`_novel_write_chapter` 包装 `write_chapter_impl`（新增 `draft_seed`）；写正文前生成分场草稿并按检查清单/hint 修订；分场模式解析成每场草稿注入 `one_scene`，整章模式注入整章草稿；事实重写、修订问答重写、缺口重写三处递归传递草稿种子并先按新问题改草稿；新增解析单测。
- 验证：`cargo test --offline --workspace` 143 passed；OCR 已审；重新编译并重启服务/界面（service 3859173、UI 3859233），模型 PID 1036589 保留。
