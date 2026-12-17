Change: QCK-100
Version: v0.1
Spec-Hash: f8ccb9989a6bd21cca6b10b114602b79a2490f5712db615ef919f207ae9a3c82

# QCK-100 Design

## 实现与验证
- `crates/saobing-app/app/app.js`：新增 `nvJobWatchSeq` 与 `watchNovelJobBook(nm)`，在导入/新建小说成功启动后调用，独立轮询直到任务结束，设置 `listSelBook=nm` 后等待 `loadNovel()` 重画作品列表；`checkNovelJob` 以进入时 `prevBusy` 判断任务完成并等待 `loadNovel()`；导入/新建/开始任务成功后立即设 `nvJobWasBusy=true`。
- 验证：`node --check`、`cargo test --offline --workspace` 140 passed；OCR 已审；已重新编译二进制，按用户要求未重启服务与界面。
