Change: QCK-326
Version: v0.1
Spec-Hash: e84df978c7900a001e2a0c279cf13a65d3d55e5ca4f472bd666cf8cc7c02c4db

# QCK-326 · Design

## 实现方案
入口：导入链路物品提取（items_run）建账后、落盘前新增模型去重＋机械自动并账。仓库 controller，分支 main，基线 HEAD＝origin/main（fe72413）。源码位置：cast/items.rs（build_items_table:774、同名合并分支:797-825、dedup_enroll_events:250、items_save/items_load）、novel/n08/with_cast_in_import.rs（gate_items:54、items_run:563-755、build_items_table 调用:752、items_save:754、幂等跳过:577-580）、cast/faction_dedup.rs（parse_groups:94 行式与校验口径参照、dedup_call chat_opt 口径参照——本体不动）。新增 cast/items_dedup.rs、prompt_defaults/item_dedup.md。每个需求对应下方设计小节。不改已批准业务行为：gate_items 闸、同名并账口径、势力去重侧全部不动；新增去重属提取后判断增强，判断全归模型、代码只机械并账。

## REQ-001 实现与验证
新模块 cast/items_dedup.rs：item_dedup_call(port, items: &[Value], book_name, root) -> Vec<DedupGroup 同构>。材料拼装：每行「名字｜类别｜品级｜说明」（字段缺失留空），行数/字符按 ctx 硬限幅（参照 faction_dedup 预算口径 max(2000, ctx/4) 字符级），超限截断＋材料尾注「物品表已截断」。提示词 prompt_defaults/item_dedup.md（leader 亲自成稿逐字下发）：任务＝从物品表找「异名同物」组（词序变体/简称/别称叫法），规则宁漏勿错、拿不准不并、只依据表内名字与说明、不臆造表外名字，输出行式 `标准名|被并名1、被并名2|依据`（与势力侧同款）。壳复用 chat_opt 口径（temperature 0.1、max_tokens 按 ctx 钳制、think None）；prompts.rs 注册 item_dedup（placeholders name/material），n24.rs PIPELINE 按反向守卫要求把 item_dedup 挂到物品提取所属流程节点（现场核实节点名；faction_dedup/faction_keyperson 挂「人物核对」的先例照办）。解析 parse_item_groups(items, text)：逐行三段切分、标准名与被并名都须在账内名字集合、组间不相交（并查集式机械检查）、不自并、重复行跳过，坏行记警告——口径同 parse_groups，canon 改为物品账名字精确匹配（不做 faction_canon 归一）。验证：脱敏夹具单测（合法行解析/名字不在账坏行/组相交坏行/自并坏行/失败降级空组）＋prompts 注册守卫＋n24 反向守卫过。

## REQ-002 实现与验证
纯函数 merge_item_groups(items: Vec<Value>, groups) -> (Vec<Value>, usize)：对每组，被并行 name 字段改写为标准名（机械字符串赋值），随后按 name 相等聚簇并账——并账口径与 build_items_table:797-825 同名合并分支完全一致：grade/desc/note 空字段后补、rank 取正、owner 空补、holders 并集去重、events 拼接后过 dedup_enroll_events:250 入册去重单点；实现上优先把同名合并语义提为可复用 helper（从 build_items_table 提取或按同口径实现，两处行为必须一致，以现有单测护栏）。调用侧顺序：判出组数 >0 → snap_save 留底（既有机制，改前自动）→ merge_item_groups → items_save → 报告追加「物品去重：并了 N 组疑似异名同物」。零组 → 不 snap、不改、报告不追加。验证：脱敏夹具单测（物品甲A/物品甲A变体并账后单行、holders 并集、events 入册去重、owner 空补、留底文件存在、零组零副作用）。

## REQ-003 实现与验证
挂点 with_cast_in_import.rs items_run：build_items_table 调用（:752）之后、items_save（:754）之前——账行数 ≥2 时调 item_dedup_call＋merge_item_groups，并账结果替换落盘账本，再 items_save；整段在 guarded_cast_step 口径内（模型失败/panic 级异常不阻断落闸，参照势力去重挂点先例）。gate_items:54 文案、落闸机制、断点续跑、幂等跳过（:577-580 账已建过直接 return）全部不动。报告文案在既有 items_run 报告串上追加。验证：挂点编译＋现有导入链路 node/cargo 测试不回归＋单测覆盖「账已建过不重复去重」（幂等跳过路径不含去重调用）。

## REQ-004 实现与验证
降级：item_dedup_call 失败/think-only/空/不可认 → 返回空组＋警告日志，merge 不执行，流程与现状逐字节一致（账照落、闸照停、报告照旧）；没起模型服务 → 现状文案不变（去重在服务不可达时同失败降级）。不动清单：build_items_table 同名并账本体、dedup_enroll_events、items_guard.rs 机械级联、faction_dedup.rs 本体、确认闸、Cargo.toml。验证：降级路径单测（port=1 失败→零组不阻断）＋node 254＋cargo 651/0/1＋fmt 零不回归。

## 影响与回滚
涉及 controller：items_dedup.rs(新)/item_dedup.md(新)/items.rs（同名合并语义提 helper，行为不变）/prompts.rs/n24.rs/with_cast_in_import.rs＋测试。兼容性：无新增持久化字段、无 RPC、无 GUI 改动；提示词运行时覆盖回退内置（prompts.render 既有机制）。数据影响：并账会改写物品账文件——snap_save 留底＋gate_items 暂停人工核对双兜底。回滚：revert 本票提交即恢复现状（去重步降级路径已保证失败时现状行为）。

## 验证层次
本地：V-001 node 套件、V-002 cargo workspace（含新脱敏单测）、V-003 fmt+build。装载目视 V-004（真机导入物品提取：自动并账、报告句、闸照常、留底在）——required，另需空闲门授权。无沙箱/生产/跨仓契约。模型测试用脱敏夹具＋失败兜底单测（不碰真模型，port=1 失败路径），environment local。
