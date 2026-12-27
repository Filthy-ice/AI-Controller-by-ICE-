Change: CHG-033
Version: v0.1
Spec-Hash: 12ab7271905f555ce60b6988290ab0aecee2995773ec4b4240e1a044b0c5739c

# CHG-033 设计

## REQ-001 实现与验证
新模块 crates/saobing-core/src/cast/faction_dedup.rs（cast/mod.rs 注册 pub mod）：
- parse_groups(out:&str, facs:&Value) -> (Vec<Group>, Vec<String>)：逐行 split('|')，三段；名 trim 过 faction_canon；校验在表/标准名在表/组不相交/拒自并；坏行跳过记警告；`无`/空/不可认→零组。Group{std:String, merged:Vec<String>, why:String}。
- 模型调用壳 dedup_call(port, facs, book_name, progress)：material＝每行「标准名｜别称｜类型｜上级｜描述」拼接；提示词经 prompts.rs 注册表取（运行时覆盖＋占位符校验现成机制）；chat_opt temperature 0.1，max_tokens 2048 起按 ctx 机械钳制（照 faction_scan_run :351 口径）；失败→零组＋说明。
- prompts.rs 增 PromptSpec{id:"faction_dedup", name:"势力语义去重", file:"faction_dedup.md", category:照现有势力/人物类取值, role:"user", placeholders:&["name","material"], optional_placeholders:&[], default_text:include_str!("prompt_defaults/faction_dedup.md"), note:"判势力表异名同势力合并组；占位符由程序插入，必须保留。"}；placeholder_desc 补 material 已有则不动。
- 提示词全文逐字见 .qwen-progress/chg033-faction-dedup.md「提示词逐字稿」。
验证：Rust 纯函数测（脱敏夹具）；cargo test/node 全量。

## REQ-002 实现与验证
with_cast_in_import.rs faction_scan_run：:383 建表后插 dedup_call＋parse；零组→原 :384-396 绑定落盘不变；有组→faction_save 未合并表＋pending 落盘＋返回提示消息，不写人物表。pending 文件＝faction_file 同目录 faction_dedup_pending.json｛kind:"faction_dedup_pending", groups, new_people(可空), ts｝；读写纯函数在 faction_dedup.rs；cast/faction/items 的 load 不读它（独立文件）。
强制停闸：有组时无论 gates 选项，走现有 pause_at_gate(...,"gate_faction",...) 路径（gates off 分支也停；具体挂点现场 re-grep :1728-1830 段与 pause_at_gate 签名）。
续跑分支 :1826 gate_faction：先查 pending，存在→返回拒收消息（不跑物品提取）。
势力步入口：pending 已存在→不重扫，直接返回暂停消息（幂等）。
验证：Rust 测照 with_cast_in_import.rs 现有测试夹具模式（:2690 起）；零组零回归用老测试全绿证明。

## REQ-003 实现与验证
faction_dedup.rs apply(factions_path, approved:Vec<usize>, reject_all:bool)：读 pending＋现表；校验 approved 索引在 groups 内、组仍与现表匹配（名在表）；合并用 merge_faction_row（faction.rs:305）＋别称并入标准行别称列＋faction_validate（:888）归一 parent/fedges；物品 items_load→owner.type==faction 名过新 faction_canon 回刷→items_save（计数）；人物＝pending.new_people（可空＝手动场景无人物改动）经 cast_save_faction_payload（:1099）落盘；删 pending；返回说明（合并 N 组/归属 M 条/物品回刷 K 处）。reject_all＝原表＋new_people 照落＋删 pending。
命令注册：saobing-app 服务命令表（现场 re-grep castrow/faction 现有命令注册处）增 faction_dedup_state/faction_dedup_scan/faction_dedup_apply/faction_affil_unbind；scan 走现有 novel job 槽（单槽口径）。
GUI app.js：势力页工具条（:270-275 castrow 区）加 castrow:fdedup 图标按钮（data-tip+title+aria-label）；renderFactionEditors（:7092）pending 存在时顶部提示行「有 N 组疑似重复势力待确认（归属绑定已暂停）」；弹框照 :8262 modal 模式：组表（标准名/被并名/依据＋勾选默认全选）＋〔合并所选〕〔全部拒绝〕；手动场景无 new_people 时按钮文案不带「并绑定」。
验证：node 守卫断言源码模式；Rust 测 apply 纯函数；装载目视另单。

## REQ-004 实现与验证
faction_dedup.rs state(cast_fn) -> {bound:bool, pending:Option<...>, fac_n:usize}：bound＝任何人 affil_events（faction.rs:183）非空。
unbind(cast_fn)：清空所有人 affil（机械），走 cast::save（自动留底）；GUI 先 confirmBox。
按钮流程：state→pending 有→直接弹框；bound→拒收弹框含〔解绑全部归属〕；未绑且 fac_n>=2→confirmBox→scan job→轮询 job 状态→完成读 pending→弹框；fac_n<2/无表→toast。
验证：Rust 测 state/unbind；node 守卫断言流程分支与文案。

## REQ-005 实现与验证
cast/update.rs cast_update_from_text 入口：pending 存在→返回 (false, "势力去重确认还没处理，本次人物表更新未做：先处理去重确认再读章", 原样)；闸在函数本体，reconcile 及任何调用方都过。
验证：Rust 测（pending 在→拒收；不在→放行）。

## REQ-006 实现与验证
Rust 新守卫集中在 faction_dedup.rs tests＋with_cast_in_import.rs/update.rs 各加入口测；node 新守卫 tests/chg033-faction-dedup.test.mjs（源码模式断言，照 qck315/316/317 先例）。老守卫全过；node v24 目录参数陷阱：显式 glob tests/*.test.mjs。cargo fmt --check 零漂移；cargo build --offline 重嵌（brotli）。
