Change: QCK-109
Version: v0.1
Spec-Hash: 81bf922871d44e640fd9c0805d8ed5622c4ca7bcbdb46a3c405fdc67a4faff52

# QCK-109 Design

## 实现与验证
- `crates/saobing-app/src/lib.rs`：任务清理提示合并为「已清理本次未完成：…」；单行结果用分号接在主消息后，多行结果保留换行追加。
- `crates/saobing-app/app/style.css`：`.joblast` 增加 `overflow-wrap: anywhere`。
- 验证：`cargo test --offline --workspace` 145 passed；OCR 已审；重启服务 PID 3974383、界面 PID 3974446（晚于二进制 02:39:53），模型 PID 1036589 保留。
