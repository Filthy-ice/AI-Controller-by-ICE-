Change: CHG-028
Version: v0.1
Spec-Hash: 1b6d87905f59f1cb4659f4b730ac948dc0c21c293cc78b2103875a1a73ed2b7b

# CHG-028 设计（实施镜像 .qwen-progress/chg028-foreshadow-rules.md 已确认方案）

统一规则块 R1-R4 挂全三语义入口＋两道机械守卫（G1 埋章越界丢弃、G2 整理/写章后全跨度状态复核）；只动 saobing-core，无前端改动。

## REQ-001 实现与验证
E1 crates/saobing-core/src/novel/n08/novel_extract_prompt.rs 逐章提料「伏笔：」规则句改写（逐章视角：埋=/收=，当章自埋自收两头不写，挂全 R1-R4）；
E2 crates/saobing-core/src/prompt_defaults/foreshadow_ledger.md 清单整理规则段改写（清单视角挂全 R1-R4）；
E3 crates/saobing-core/src/novel/n09.rs novel_foreshadow_update 主闸提示词：回收定义加 R3 全跨度含当章措辞，新埋闸加 R1/R2/R4 排除句。
验证：V-002（三入口关键词锚点断言 chg028_rule_block_present_in_all_three_entries）。

## REQ-002 实现与验证
n08/novel_ledger_cards.rs：纯函数 foreshadow_g1_filter(text, frontier)（只认「第X章埋」章号，X＞已写前沿的行丢弃＋计数）；
novel_ledger_cards 在伏笔清单段写盘前套用（frontier 与 foreshadow_done 同口径 novel_chapters 最大章号），丢弃计数进返回消息「丢 N 行埋章超已写前沿」，全丢则不落盘。
验证：V-001（chg028_g1_drops_rows_beyond_written_frontier＋cargo workspace 全绿）。

## REQ-003 实现与验证
n08/novel_ledger_cards.rs：纯函数 foreshadow_recheck_apply(lines, recheck json, frontier)（受控补丁：只把命中 [未回收] 行改标 [已回收] …（第X章埋 / 第Y章收），其余行逐字不动；条号/收章越界、重复条号程序忽略）；
foreshadow_material_summaries 从 _逐章素材.md 批头【第X～Y章】内按组序机械拼装「章号→内容行」摘要（不喂全文、不喂计划）；
薄封装 foreshadow_recheck(name, extra 新章正文可选, progress)：列全部未回收条目（条号在前）＋章摘要一次 chat_auto JSON 二值判定（镜像 n09 复核口径 sys/4096/0.2）；命中先 _novel_bak 伏笔清单.md 再落盘，meta foreshadow_sha 同步（镜像 n09 既有口径）；
挂载两处：① n08/novel_model_reread_2.rs novel_ledger_cards 成功后；② n09.rs novel_foreshadow_update 应用完回收/新埋后（章摘要＋「第N章：新章正文」追加行喂入，结果并入 note）。brace_json 改 pub 供 n08 复用。
验证：V-001（apply 夹具/越界忽略/未命中逐字/素材拼装/备份与 sha 同步夹具）。

## REQ-004 实现与验证
prompts.rs golden_ledger_prompt oracle 由新 foreshadow_ledger.md 逐字节镜像重生成（default_text 本身 include_str 随动）；黄金回归「伏笔清单默认模板与原字面量逐字节等价」断言 render 与 oracle 等价。
验证：V-001（黄金回归随 workspace 全绿）＋V-002（oracle 源文件锚点断言）。

## REQ-005 实现与验证
Rust 单测六支落 n08/novel_ledger_cards.rs chg028_tests（G1 丢弃、G2 apply 两分支、素材拼装、commit 备份＋sha、三入口锚点）；
回归 cargo test --offline --workspace＋cargo fmt --check --all 全落 /tmp/chg028-*.log；node 不受影响不跑（无前端改动）。
验证：V-003（fmt 零漂移）＋单票 validate。
