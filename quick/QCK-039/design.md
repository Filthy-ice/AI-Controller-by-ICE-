Change: QCK-039
Version: v0.1
Spec-Hash: 86134b7970600b4b74939eb3de41e00d0e5540eff24da91902e33a7798350a6d

# QCK-039 Design

## REQ-001 实现与验证
- `n06.rs`：`_novel_plot_card` 返回完整卡片+其他；`novel_archive_block` 注入全部归档行；没有自动截断和 `.take(160)`；`_novel_memory_prompt` 不再省略章节标题。
- `n18.rs`：`novel_other_facts_block` 不再按 cap 截断；移除 `_novel_update_memory` 的自动 `novel_archive_maybe`，压缩/归档由按钮手动触发。
- `n09.rs`：`novel_prev_chapter_block` 返回上一章全文，不再掐头留尾省略。
- `n05.rs`：细化本卷中的蓝图/阶段摘要不再用 `head_chars` 裁切。

## REQ-002 实现与验证
- `n16.rs::novel_compress_memory`：逐张读取选中/默认卡片，调用模型输出完整压缩后卡片；校验无未回收线索丢失、输出非截断；改前备份到回收站/修改前/记忆卡。
- `lib.rs`：novel job 新增 `compress_memory`；`app.js`：`nvact:compress_memory` 按钮与确认文案；`index.html`：记忆卡工具栏新增「压缩记忆…」按钮。

## REQ-003 实现与验证
- `node --check crates/saobing-app/app/app.js`；`cargo test --offline --workspace`。
