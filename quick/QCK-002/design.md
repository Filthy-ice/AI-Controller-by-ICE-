Change: QCK-002
Version: v0.1
Spec-Hash: c6f75905e961b44ca678afb6bd113b7be1b3472c06fe6829bd768734b0fdbbf1

# QCK-002 Design

## REQ-001 实现与验证
- `crates/saobing-core/src/novel/n06.rs` `_novel_memory_prompt`：`【人物状态】` 指令改为新版一人一块格式（与 n06:505 / n18:1468 一致，导入场景写“只写结尾时的最新状态”）。
- `_novel_import_memory`：写 `人物状态.md` 前对解析出的内容过一遍 `novel_state_fmt`（已是 `## ` 块原样返回；旧「｜」行格式转一人一块）。
- 验证：单测断言 `_novel_memory_prompt` 含「## 姓名」「一人一块」且不含旧「每个人物一行」；`cargo test --offline --workspace`。

## REQ-002 实现与验证
- 只改人物状态一段；其它卡解析/写入不动；`cargo test --offline --workspace` 回归。
