# QCK-298 · 导入过程分镜补漏不重拆已拆章

## 原始意图与来源
用户实测（2026-12-24 主会话）：一次导入里同一章的分镜被反复重拆——分段导入的多个尾段各跑一遍 `novel_storyboard_decompose_book(only_stale=true)`，而分镜指纹含人物表/人物状态哈希（QCK-295 语义），导入流程内表一变全章重拆。用户两句原话即批准口径：

> "没有必要拆多次。就用最开始那一版就行。"
> "他拆的是原书本身的，我觉得就没有多大必要。"

## 目标与非目标
- 目标：一次导入里每章最多拆一遍场景，第一版为准。导入流程内三处拆分遍改"补漏"语义——已有分镜文件（kind=="text" 或 "task"）的章一律跳过（不看指纹），只拆从没拆过的章；进度/结果文案按"补拆未拆章"口径，不再暗示全量重拆。
- 非目标：手动"重算分镜"入口（novel_ui.rs storyboard_book job）语义完全不动——仍走 only_stale 指纹过期重拆；`novel_storyboard_from_text` 单章覆盖式存盘不动；QCK-295 指纹含表语义与 :1684 指纹测试不动；不碰 QCK-296 守卫与 QCK-297 闸位逻辑。

## 事实与假设
| 标签 | 结论 | 来源 / commit / 环境 / 时间 |
|---|---|---|
| FACT | decompose_book 坐标：crates/saobing-core/src/novel/n11/novel_storyboard_dir.rs :1249-1350；only_stale 跳过后 todo 为空时报"场景表都是新的：N 章核对过…"，否则逐章 novel_storyboard_from_text 覆盖存盘 | HEAD=029914e Read，2026-12-24 |
| FACT | 指纹含人物表/人物状态哈希：_novel_storyboard_text_fp :167-176（正文+cast 文件+人物状态.md 现读），表一变全章过期 | 同上 |
| FACT | 导入流程内三处调用（全部 only_stale=true, chapters=None）：with_cast_in_import.rs :1194（单趟导入尾段）、:1540（finish_segmented_import 收口）、novel_model_reread_2.rs :188（记忆段重读尾段） | grep 全仓，2026-12-24 |
| FACT | 手动入口：crates/saobing-app/src/novel_ui.rs :1157 "storyboard_book" job → decompose_book(only_stale=参数默认 true, None)；全仓无其它 decompose_book 调用点 | grep，2026-12-24 |
| FACT | 跳过判定读 _novel_storyboard_load :146：无分镜文件时 kind 为空串；有则 "text"/"task"。测试可直接用 _novel_storyboard_save 预置 kind="text" 文件（分镜/第NNN章·题.md，头行 `# 第 N 章｜原文指纹 xxxxxxxx`） | Read，2026-12-24 |
| HYPOTHESIS | port=0（无模型）时 novel_storyboard_from_text 内 chat_opt_auto 立即失败返回"问模型失败"，decompose_book 待拆章记为 failed 不阻塞——测试可离线断言"哪几章被尝试" | 代码路径推导；测试实测验证 |

## 行为与验收
### REQ-001: decompose_book 新增 skip_existing 参数
WHEN 调用 novel_storyboard_decompose_book 传 skip_existing=true 且 chapters=None THEN 系统 SHALL 对已有分镜文件（kind=="text" 或 "task"）的章一律跳过、不看指纹，仅把从没拆过的章加入待拆；skip_existing=false 时行为与现状逐字一致（only_stale 指纹语义不动）。两参数同 true 时 skip_existing 优先。todo 为空的收口文案按 skip_existing 区分口径（补漏遍报"没有没拆过的章"，不报"旧的没变"）。

### REQ-002: 三处导入内调用改补漏语义，手动入口不变
with_cast_in_import.rs :1194、:1540 与 novel_model_reread_2.rs :188 改传 skip_existing=true；novel_ui.rs :1157 手动 job 改传 skip_existing=false（only_stale 参数行为原样）。导入内补漏遍的进度/结果消息 SHALL 用"补拆未拆章 N 章"口径，不再出现暗示全量重拆的"都是新的/旧的没变"字样。

### REQ-003: 测试
- 新增 core 测试"导入内补漏不重拆已拆章"：假书两章（正文各 >50 字），预置第 1 章 kind="text" 分镜 → 改人物状态.md 使第 1 章指纹过期 → decompose_book(only_stale=true, skip_existing=true)：第 1 章不在尝试之列（消息不含"第 1 章"）且盘上分镜文件内容逐字不变；第 2 章（未拆过）进入待拆（port=0 下报"第 2 章拆场景没成"即证被尝试）。
- 对照断言：skip_existing=false（手动态）同盘状态下第 1 章指纹过期被重尝试（消息含"第 1 章"），证明手动语义未变。
- 既有分镜指纹测试（:1684 手改人物表变指纹）与 storyboard prompt 测试保持绿；调用点签名同步（含 novel_ui.rs include_str! 守卫如涉及）。
- cargo test --offline 全绿（基线 core 438 / app 9，报新数字）；cargo fmt --check 零漂移；cargo build --offline 成功；./sdd validate QCK-298 全量与 --offline 均 green。

## 未决问题
无阻塞项。

## 允许动作与停止条件
批准仅允许本地实现与离线验证（cargo test/build/fmt、sdd validate）、commit＋push origin main。禁止：重启/停止服务与 GUI（服务 pid 969980）、向 socket 发任务命令、修改任何书籍目录文件、调用 8083/8089 模型口（14324/9792）、触碰 QCK-296 守卫与 QCK-297 闸位逻辑。测试全用假名假书目录，证据与回报不得出现书里人名/剧情。事实推翻前提时记录 SPEC_DEVIATION 退回评审。

## 时间估算
开发 0.5h；离线回归 0.5h；无外部等待。
