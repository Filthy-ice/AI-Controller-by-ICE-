Change: QCK-298
Version: v0.1
Spec-Hash: fe0e68245d5e5d22a2be54e53541cd052a60b2142c5759bb3da31d708809d9e7

# QCK-298 · Design

## 实现方案
仓库 controller，main 分支，基线 029914e。改动集中在 crates/saobing-core/src/novel/n11/novel_storyboard_dir.rs（函数本体＋新测试）、crates/saobing-core/src/novel/n08/with_cast_in_import.rs、crates/saobing-core/src/novel/n08/novel_model_reread_2.rs（导入内调用点）、crates/saobing-app/src/novel_ui.rs（手动入口调用点）。不碰服务运行态、不碰书目录、不碰 QCK-296 守卫与 QCK-297 闸位逻辑。

1. novel_storyboard_decompose_book 加 skip_existing 参数（REQ-001）：
   - 签名改 `pub fn novel_storyboard_decompose_book(name, progress, stop, only_stale: bool, skip_existing: bool, chapters: Option<&[i64]>) -> (bool, String)`。
   - 扫描循 :1274 改：`if want.is_none() && (only_stale || skip_existing)` 进入读 `_novel_storyboard_load`；`kind == "task" || kind == "text"` 时，skip_existing=true 直接 continue（不看指纹），skip_existing=false 维持现状（task 即跳、text 比指纹）。两参同 true 时 skip_existing 优先。todo 收集处即"从没拆过"（kind 空串）的章。
   - todo 空收口 :1302-1308 文案按 skip_existing 区分：true → `《x》没有没拆过的章：N 章都有场景表，补漏遍一章都不用拆`；false → 现文案逐字不变。
   - 待拆循环进度消息 :1320 与收口消息 :1330 在 skip_existing=true 时用"补拆未拆章"口径（进度 `补拆未拆章 {i}/{n}…`，结果 `补拆未拆章 {done} 章`），false 时逐字不变。
2. 调用点（REQ-002）：
   - with_cast_in_import.rs :1194、:1540 与 novel_model_reread_2.rs :188 改传 `true, true, None`（补漏遍）。
   - novel_ui.rs :1157 手动 storyboard_book job 改传 `a["only_stale"].as_bool().unwrap_or(true), false, None`——手动态逐字维持现行为。
   - 全仓 grep 确认无其它调用点。
3. 测试（REQ-003）：
   - 新增 core 测试 导入补漏遍不重拆已拆章：假书两章（章节文件落 novel 目录，正文各 >50 字）→ `_novel_storyboard_save("补漏书", 1, "deadbeef", 表体, "text", "")` 预置第 1 章分镜 → 写 人物状态.md 使第 1 章指纹过期 → port=0 set_env → decompose_book(only_stale=true, skip_existing=true)：断言消息不含"第 1 章"、含"第 2 章"（port=0 下第 2 章被尝试即报"第 2 章拆场景没成"）、且分镜文件读回内容与预置逐字相同。
   - 同测试内对照断言：skip_existing=false（手动态）同盘状态再跑：消息含"第 1 章"（指纹过期被重尝试），证明手动语义未变。
   - 既有 分镜正文指纹含人物表与状态卡哈希（:1686）与 storyboard prompt 测试不动保持绿；三处调用点＋手动入口签名同步编译。

## REQ-001 实现与验证
第 1 点；验证＝新测试 skip_existing=true 断言＋false 对照断言＋既有指纹测试绿。

## REQ-002 实现与验证
第 2 点；验证＝cargo build 通过（签名同步）＋grep 调用点清单与 spec FACT 一致。

## REQ-003 实现与验证
第 3 点；验证＝cargo test --offline 全绿（基线 core 438/app 9，报新数字，全量落 /tmp/qck298-test.log）。

## 影响与回滚
涉及文件：novel_storyboard_dir.rs、with_cast_in_import.rs、novel_model_reread_2.rs、novel_ui.rs、quick/QCK-298/。函数为 pub 跨 crate 调用，签名变更以编译期强制全部同步；无持久化格式变化、无配置/数据影响。手动态行为逐字不变。回滚：git revert 本票提交。

## 验证层次
本地离线：cargo test --offline --workspace、cargo fmt --all --check、cargo build --offline --workspace、./sdd validate QCK-298（全量＋--offline）。无 Mock 服务之外的外部依赖（port=0 纯离线）；无沙箱/生产观察；业务验收留用户下次实测。
