# QCK-323 · 导入人物表锚定收口整块后移到时间线重建之后

## 原始意图与来源
用户 2026-12-27 原话：「然后修这个内聚问题。」＋内聚原则「一个模块的流程应该放在一起，如果流程冲突就把A整体挪到B后面。」＝三单串行第二单，方案由主会话定稿（单一方案），见 `.qwen-progress/import-anchor-cohesion.md`。语义：导入流程中人物表「锚定收口」两步（年龄锚 cast_age_sync_book＋归属补日 anchor_affil_days）都依赖时间线故事钟，却排在时间线重建之前→新导入时年龄锚静默不打、归属事件 day 留 0 后续折叠截断致跳转「—」。把这两步整块（不拆）抽成内聚 helper `cast_anchor_tail`，改到时间线重建之后调用。只改 crates/saobing-core/src/novel/n08/with_cast_in_import.rs；不碰 app.js（第一单 QCK-322 已改）、后端其余、RPC、数据文件、Cargo.toml；不新增 RPC；不装载不重启。

## 目标与非目标
目标：
1. 新增 `fn cast_anchor_tail(name: &str) -> String`（with_cast_in_import.rs，放 anchor_affil_days 附近）：年龄锚（novel_cast_store_local 现取 store→cast_age_sync_book，注记措辞照搬原 :1161-1190「年龄推进 N 人（…）」「状态卡年龄同步 N 处（…）」「年龄锚点：」take(4)）＋归属补日（anchor_affil_days，注记「归属补日：」）两步同块，原样搬入。
2. All 整本新建路径（_with_cast_in_import，cok=true）：删原 :1160-1195 内联锚定块（年龄锚＋补日，含 cmsg 累加）；act_log 的 cmsg 不再含锚定注记；ModelChain 分支照旧 return（锚定推迟到 finish_segmented_import）；末段改为先 `_timeline_import_tail` 后 `cast_anchor_tail` 追加独立行。
3. 分段续跑收口 finish_segmented_import：在 `_timeline_import_tail` 之后、remove_file 之前追加 `cast_anchor_tail` 注记。

非目标：沿用旧表路径（:930-1016，:1010 直接进时间线）原本就没有锚定块，本单不动它；写章后年龄锚 rt.rs:788 是另一调用点不受影响；不改 anchor_affil_days/cast_age_sync_book 本体；不改后端其余/RPC/数据文件/dialog.js/app.js；不装载。

## 事实与假设
| 标签 | 结论 | 来源 / commit / 环境 / 时间 |
|---|---|---|
| FACT | 年龄锚内联块 :1160-1190（cast_age_sync_book 调用 :1161-1162，注记累加进 cmsg）；补日调用 :1192-1195（anchor_affil_days(name)，累加 cmsg）；act_log :1196；ModelChain 分支 return :1200-1202（不跑时间线）；`return _timeline_import_tail(...)` :1204-1209 | 0759c16 现场 re-grep 2026-12-27 |
| FACT | anchor_affil_days 函数体 :766-818（自包含：novel_cast_store_local :767 现取 store；:786-788 无可读时间线→「没有可读时间线，N 条归属事件的故事日先缺省」不补） | 同上 |
| FACT | 时间线重建 novel_timeline_rebuild（n21.rs:1985）在 _timeline_import_tail（:1230-1262，:1246 调用）内，只读章节＋章节计划（n21.rs:1990-2043），不反向依赖人物表→锚定块后移安全 | 同上 |
| FACT | finish_segmented_import :2102-2177：ModelChain（_with_cast_in_import 内 :1200 return 前不再跑锚定）→分镜补漏 :2129→已写章任务单 :2140→实力 :2150→`let out = _timeline_import_tail(name, out, progress, stop);` :2172→remove_file :2173 | 同上 |
| FACT | 守卫 update.rs:1363 qck260_call_sites_wired 钉 with_cast_in_import.rs 含 `cast_age_sync_book(`——helper 留本文件仍含，不撞 | crates/saobing-core/src/cast/update.rs 现场 |
| FACT | 守卫 n25.rs:847「导入收口尾巴挂钩恰一处且guarded不阻断」钉 finish_segmented_import 体内 written_plan_extract 恰 1 处、分镜(a)<已写章任务单(b)<时间线(c)、guarded 包 force=false——锚定追加在 (c) 之后，a<b<c 不变，不撞 | crates/saobing-core/src/novel/n25.rs 现场 |
| FACT | 全仓无测试钉「年龄锚点：」「归属补日：」注记出现在「人物关系表：」行内（grep 零命中）→无口径演进例外 | 2026-12-27 grep crates + app/tests |
| ASSUMPTION | novel_cast_store_local 与 cast_age_sync_book/anchor_affil_days 均已在文件作用域可见（同文件既有调用 :900/:151/:767） | 编译验证 V-002 |

## 行为与验收
### REQ-001: 新增内聚 helper cast_anchor_tail
with_cast_in_import.rs 在 anchor_affil_days 之后新增：`fn cast_anchor_tail(name: &str) -> String`——内部先年龄锚（`if let Some((store, _anchor)) = novel_cast_store_local(name)` 则调 `crate::cast::cast_age_sync_book(&novel_root(), &store, name, 0, None)`，非空注记按原措辞「年龄推进 {} 人（{}）」「状态卡年龄同步 {} 处（{}）」（take(4)）合成「年龄锚点：…」段）；再 `anchor_affil_days(name)` 非空则追加「归属补日：…」段；两段以「；」连接返回。两步必须同块（内聚），不得拆散。

### REQ-002: All 整本新建路径锚定后移到时间线之后
_with_cast_in_import cok=true 分支：删原内联锚定块（年龄锚 :1160-1190＋补日 :1192-1195，含 cmsg 累加），act_log 与「人物关系表：」行不再含锚定注记；ModelChain 分支 `return format!("{}\n人物关系表：{}", msg, cmsg);` 照旧；末段改为：
```
let out = _timeline_import_tail(name, format!("{}\n人物关系表：{}", msg, cmsg), progress, stop);
let am = cast_anchor_tail(name);
if am.is_empty() { return out; }
return format!("{}\n{}", out, am);
```

### REQ-003: 分段续跑收口锚定后移到时间线之后
finish_segmented_import 在 `let out = _timeline_import_tail(name, out, progress, stop);` 之后、`let _ = std::fs::remove_file(fp);` 之前插入：
```
let am = cast_anchor_tail(name);
let out = if am.is_empty() { out } else { format!("{}\n{}", out, am) };
```
既有尾巴次序（分镜<已写章任务单<时间线）与 guarded 语义不变；remove_file 与 (true, out) 收口不动。

### REQ-004: 既有守卫全量回归零撞
update.rs qck260_call_sites_wired、n25.rs 导入收口尾巴守卫、with_cast_in_import.rs 内 chg018 两守卫（收尾段界锚为「卡对账…0.63」→「入库…0.985」，锚定块在其后，不受删块影响）全绿；node 侧 254 基线零回归；如出现口径冲突按 QCK-317 先例如实报例外并改断言（提交信息与票面注明），不得静默。

## 验收
V-001 node --test tests/*.test.mjs 全绿（cwd crates/saobing-app/app，显式 glob，node v24；基线 254），输出落 /tmp/import-anchor-node.log。
V-002 cargo test --workspace --offline 全绿（仓库根；基线 648 passed/0 failed/1 ignored，口径演进例外如实报），输出落 /tmp/import-anchor-test.log。
V-003 cargo fmt --check 零输出；cargo build --offline exit0（brotli 重嵌，二进制 mtime＞源 mtime），输出落 /tmp/import-anchor-fmt.log、/tmp/import-anchor-build.log。
V-004 真机装载目视（整本导入→收口消息出现「年龄锚点：/归属补日：」独立行且在时间线注记之后；新导入归属事件 day 补齐、弹框跳转不再「—」；QCK-322 弹框不回归）——required:true：本单不装载（硬闸禁 restart/stop/kill，无装载授权），账本收口至 V-001..003，V-004 未录前 ledger 留 IMPLEMENTING 如实回报。

## 风险
risk_assessment: 全部 false（单仓单文件 Rust 内部重构＋消息拼接次序调整，纯可逆；行为语义＝锚定从「时间线前静默空跑」变为「时间线后可真跑」，不动模型调用/落盘格式/RPC；不装载；V-004 装载目视留后续联合装载单）。
