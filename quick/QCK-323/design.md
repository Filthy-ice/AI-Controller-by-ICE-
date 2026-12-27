Change: QCK-323
Version: v0.1
Spec-Hash: 53e21cc7f3168663b1fc864f4e7291690bdf8e46ab62719b96871819ce2d3c0b

# QCK-323 · Design

## 实现方案
单仓 controller（本仓库），branch main，基线 0759c16，单文件 Rust 重构：crates/saobing-core/src/novel/n08/with_cast_in_import.rs。把导入收口的「锚定」两步（年龄锚 cast_age_sync_book＋归属补日 anchor_affil_days）从时间线重建之前整块后移之后：新增内聚 helper `cast_anchor_tail(name)`（放 anchor_affil_days 之后，两步同块，注记措辞照搬原 :1161-1195），All 整本新建路径删内联块并改为「先 _timeline_import_tail 后 cast_anchor_tail 追加独立行」，分段续跑收口 finish_segmented_import 在 _timeline_import_tail 之后、remove_file 之前追加同款注记。ModelChain 分支照旧提前 return（锚定由 finish_segmented_import 承接）；沿用旧表路径（:930-1016）无锚定块不动；app.js/后端其余/RPC/数据文件/Cargo.toml 零触碰；不装载不重启。

## REQ-001 实现与验证
helper 逐字按 spec 形态落盘：年龄锚段（store 由 novel_cast_store_local 现取，同 anchor_affil_days :767；注记「年龄推进 N 人（…）」「状态卡年龄同步 N 处（…）」take(4)，合成「年龄锚点：…」）＋补日段（anchor_affil_days，「归属补日：…」）join("；")。验证：V-002 cargo 编译＋全量测试；V-003 fmt/build。

## REQ-002 实现与验证
_with_cast_in_import cok=true 分支删 :1160-1195 内联锚定块（年龄锚注释起至补日 if 块止），ModelChain return 不动，:1204 改先时间线后 cast_anchor_tail 两行拼接（am 空则原样 return）。act_log cmsg 不再含锚定注记。验证：V-001/V-002/V-003 回归；V-004 装载目视（留后续装载单）。

## REQ-003 实现与验证
finish_segmented_import :2172 之后、remove_file 之前插入 cast_anchor_tail 两行（let out 遮蔽）。既有尾巴守卫钉的 a<b<c 次序与 guarded 语义不变。验证：V-002（n25.rs 尾巴守卫全绿即次序未破）。

## REQ-004 实现与验证
全量回归：node --test（基线 254）、cargo test --workspace --offline（基线 648/0/1，含 update.rs qck260、n25.rs 尾巴守卫、本文件 chg018 两守卫）、fmt、build。已 grep 确认全仓无测试钉锚定注记在「人物关系表：」行内，预期零口径演进；如撞按 QCK-317 先例如实报例外并改断言。验证：V-001/V-002/V-003。

## V-004 装载目视
required:true，本单不装载（硬闸），留三单联合装载单；未录前 ledger 留 IMPLEMENTING。
