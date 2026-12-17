Change: QCK-082
Version: v0.1
Spec-Hash: ae0a2f02a60128b9822335d448046ab27a006366df92cb7c95e0d76d9bbba6ad

# QCK-082 Design

## 实现与验证
- `n14.rs`：按场写时构造 `scene_base_prompt`，从每场上下文剥离整章 `scene_block` 与 `outline_hint`（两者含全章事件及“本章钩子哪一场都行”）；one_scene 只保留本场事件/情绪、分场进度、上一场结尾和最后一场钩子；并加强不重复提问/动作/场面的规则。
- `novel.rs`/`remote.rs`：远程正文采样返回 presence_penalty 0.5，OpenAI 兼容请求写 `presence_penalty`/`frequency_penalty`；JSON/语义调用不带这些正文惩罚。
- `n13.rs`：整章扩写与按场润色提示明确同一提问/对话/动作/场面整章只出现一次，只加厚原场面不复制新场面。
- 验证：`cargo test --offline --workspace` 136 项通过；真实测试书第 6 章写下一章成功保存（经历 3 次校验修订后通过），记忆卡与人物表更新完成，任务约 617 秒结束。
