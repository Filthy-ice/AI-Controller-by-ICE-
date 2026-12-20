Change: QCK-257
Version: v0.1
Spec-Hash: bb3737adb0ebc216f56efafcfac60b47c1cd5449257bf97c80f13c1c483e1462

# QCK-257 · Design

## 实现方案
- 仓库：controller（`/home/zhanghaobing/骚冰控制器-rs`，branch main，基线 commit 352db86 已落库；证据刷新时 HEAD 5eba477）。
- 链路：切片（`n06/blueprint_stage.rs` ＋ `n06/blueprint_regex.rs`）→ 注入（首批 `n06/novel_archive_path.rs`、续排 `n06/novel_extend_outline.rs`、细化 `n05/volume.rs`、分卷 `n06/plan_volume.rs`）→ 核查（`audit_plan_against_blueprint`）。
- 本批只做四件事：核查解耦到整篇蓝图、全软桶回退整篇、固定措辞日志、源码级守卫断言；切片命中口径与落盘逻辑不动。

## REQ-001 实现与验证
- 位置：`n04.rs:154/187/212/517/885/1249`、`n05/plan_clean.rs:30`、`n05/plan_rows.rs:261`、`n06/novel_archive_path.rs:26`、`n06/plan_volume.rs:125`、`n06/blueprint_stage.rs:93`（上一批已落，本批纳入规格覆盖）。
- 验证：脱敏用例 `blueprint_stage.rs:650-673` 用 阶段A/B…＋人物甲乙＋第16～25章 等 9 种分隔符断言区间与硬命中；V-002 全量测试。

## REQ-002 实现与验证
- 位置：`n06/blueprint_regex.rs`（`sha256_hex:15`、`bp_regex_cache_valid:25`、`cached_blueprint_regex:30`、`check_blueprint_regex:61`、`ensure_blueprint_regex:144`、`stage_ranges_by_model:226`）；接名入口 `blueprint_stage_slice_detail_named`（`blueprint_stage.rs:282`），切片处先 `ensure_blueprint_regex(name, bp, progress)` 再切（`novel_archive_path.rs:868`、`novel_extend_outline.rs:463`、`n05/volume.rs:166`、`n06/plan_volume.rs:332`）。
- 调用链：调用方 → ensure（sha 命中→读缓存零模型调用；否则模型出正则→六硬门→写缓存）→ 切片按缓存优先抠区间。
- 验证：`blueprint_regex.rs` 内脱敏用例（BP5＋MODEL_RX，:291-397）覆盖缓存 sha 失效、硬门拒绝、越界分隔符；V-002。

## REQ-003 实现与验证
- 签名改造：`audit_plan_against_blueprint(name: &str, bp_full: &str, win_from: i64, win_to: i64, lines: &mut Vec<String>)`（`novel_archive_path.rs:556-562`）。
- 提示词：`:576-580` 组装 `win_txt`（`win_from<=0` → 「全计划（本次审查不限定章号窗口）」，否则「第A-B章」），:589 窗口行、:591 逐阶段硬性要求，:596 注入 `bp_full.trim()`；核查提示词内原无「由你判断归属」措辞，无需删除（守卫断言按源码不含该串钉死）。
- 四处调用：首批 `novel_archive_path.rs:1081-1087` 传 `bp`＋`start_no..first_win_end`；手动校准 `:1237` 传 `&bp, 0, 0`；续排 `novel_extend_outline.rs:961-967` 传 `bp_full.trim()`＋`n..want_end` 并删除 `bp_for_audit` 选择；细化 `n05/volume.rs:1095` 传 `bp_full.trim()`＋`a..b` 并删除 `bp_for_audit`。
- 验证：V-004 静态 grep＋守卫用例（去空白源码比对）。

## REQ-004 实现与验证
- `BlueprintSlice::has_hard()`（`blueprint_stage.rs:59-62`）＋ `BLUEPRINT_NO_ANCHOR_NOTE`（:274）；分桶结束后 hard 空时把固定措辞追加进 `reason`（:451-456，保留原「没写出可与第A-B章相交的章号区间」子串以免摘掉既有断言）。
- 回退条件：`novel_archive_path.rs:871`（`is_empty() || !has_hard()` → `bp.to_string()`，日志按两种触发分别取「没切出…」/「本批蓝图阶段无章号锚点，回退整篇蓝图注入：{reason}」）；`novel_extend_outline.rs:465`（有硬命中才用切片；无卷时回退 `novel_blueprint_block` 并记无锚点日志，有卷时保留原「回退按卷说明排」日志）；`n05/volume.rs:168`（细化本卷回退整篇＋区分两种措辞）；`n06/plan_volume.rs:336`（`!has_hard() || !covered` → 用 reason 作阶段定位受限说明，不记日志）。
- 验证：V-005 grep 固定措辞与 `has_hard()` 出现位置＋守卫用例。

## REQ-005 实现与验证
- 新增用例：`blueprint_stage.rs:818` 全无章号锚点判定；`:833` 核查解耦与四处兜底源码断言（含 `压掉空白` 辅助，避免 rustfmt 换行使断言脆断）；既有 `include_str!` 断言（:684-812）保持不变。
- 脱敏：测试数据只用 测试书甲／人物甲／阶段A／第N章；`./sdd scan` 无命中。
- 验证：V-001 fmt、V-002 全量测试（刷新基线 341 passed／0 failed，含 QCK-260/263 新增用例）、V-003 `cargo build -p saobing-app`。

## 影响与回滚
- 涉及：`n06/blueprint_stage.rs`、`n06/novel_archive_path.rs`、`n06/novel_extend_outline.rs`、`n06/plan_volume.rs`、`n05/volume.rs`（＋上一批已改的 11 处字符类与 `n06/blueprint_regex.rs`）。
- 兼容性：核查提示词变长（整篇蓝图），单次核查 token 上升；全软批次由「喂 soft 桶」改为「喂整篇蓝图」，注入量上升但偏差可被查出。不改磁盘结构、不改配置、不改前端与 cast 模块。
- 回滚：`git checkout -- <5 个文件>` 即回到本批前工作树；行为回滚只需把四处 audit 调用改回切片参数并去掉 `has_hard` 条件。

## 验证层次
- 本地静态：fmt check、脱敏单测、build、grep 守卫（V-001..V-005）。
- 记录：`/tmp/qck258-diff.patch`、`/tmp/qck258-test.log`、`/tmp/qck258-build.log`、`/tmp/qck258-fmt.log`、`/tmp/qck258-report.txt`。
- 业务验收：真机续排/细化观察窗口外阶段是否被报出——本批未做，停在 VERIFIED，不 accept。
