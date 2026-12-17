Change: QCK-101
Version: v0.1
Spec-Hash: a75871315572a728b1a3bbe8f1b42b0bbee0b3a31f313a4cda487dfcb9582d8d

# QCK-101 Design

## 实现与验证
- `crates/saobing-app/app/app.js`：`jobKindOf` 分辨任务归属；`liveRefreshNovel` 在小说任务运行时节流刷新作品列表或详情表（输入中跳过）；导入/新建监视循环在等待期间也刷新列表并选中新书；`loadNovelCastTab` 仅在 `castDirty` 时保留旧表，否则同文件重载；任务完成时可见人物表自动重载；`checkStyleJob` 全局轮询并按 `style:` kind 过滤，运行中节流刷新文笔表（搜索模式不打断），小说页的人物表任务由 `checkNovelJob` 处理并刷新人物表；`bwhoall` 启动后进入检查；移除文笔页重复 interval。
- 验证：`node --check`、`cargo test --offline --workspace` 140 passed；OCR 已审；已重新编译二进制，未重启服务/界面。
