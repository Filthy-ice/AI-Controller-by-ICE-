Change: QCK-282
Version: v0.2
Spec-Hash: b9459e746d2644a28ba891690a97bf96950587ba29aa3778f77594da1e4df3ea

# QCK-282 · Design

## 实现方案
- 仓库：controller（`/home/zhanghaobing/骚冰控制器-rs`，branch main，基线 commit bfe83b0＋未提交工作树）。
- 改动文件：`crates/saobing-core/src/cast/model.rs`（新增 canon_edge_endpoints＋dangling_endpoints 辅助）、`crates/saobing-core/src/cast/scan_core.rs`（逐块回喂＋提示词纪律＋cast_merge 悬空判定＋18 入口中 scan_core 6 处＋新单测）、`crates/saobing-core/src/cast/{calls,relations,refine,age,relation_audit,update,reconcile}.rs`（其余 12 处 save 前挂 canon）。
- 根因链：扫描每块 `__KNOWN__` 恒空（known_line 在循环外算一次且调用方恒传 None）→ 模型对已认人物/别称失忆、同一人各块各报各的写法 → 边端点挂原始字面且唯一归一段只在 cast_merge 成功尾部跑一次 → 早退/后续各入口再写盘时分裂边固化。
- 修法分三层，全部机械兜底**绝不删边**：
  1. **源头（B）**：`build_known_block(people:&[Value], seed:Option<&Value>)->String` 纯函数——把 seed 册行与当前累积 people 按 name/alias 命中合并（别称取并集、不新建重复行），调 `roster_line(&json!({"people":merged}),40)`，非空时返回 `"9. {line} 补充纪律：…\n"`；while 循环内每块现算现注入。注入文本补通用规则（关系两头用标准名/新叫法进那个人 aliases/确实是新人才新建），SCAN_PROMPT 的 name/aliases/a/b schema 同步强化；既有纪律与条数上限、逐字依据等逐字保留。
  2. **兜底（C）**：`pub fn canon_edge_endpoints(cast:&mut Value)->(usize,usize)`：先只读收集 people 的 name+aliases（cast_short 12，首行优先，与 update.rs:59 `_cast_canon` 同口径）映射表；再改写 edges a/b（命中才改，未命中原样）；最后按 `rel|无序对` 去重合并（n 相加、cues 去重≤3、aa 去重≤4、ar/br 先非空、layer 取 norm_layer 后最小、at 先非空、保持首现顺序）；返回（改写端点数,合并边数）。挂在 18 个落盘入口 save 之前就地执行（变量均为 mut 绑定；cast_merge 早退分支归一后若有改动则 save 再返回）；:1177-1193 手工 canon 闭包段删除、改调本函数。
  3. **模型侧补判（D）**：cast_merge 并组提示词在存在悬空端点（`dangling_endpoints` 辅助：端点字面不在任何人 name/aliases）时追加「悬空端点」段：逐边给 rel＋两端字面＋cues 首条≤30字，要求模型对每条输出对象 `{"what":"端点","lit":"悬空写法","as":"确认归属的标准名，判不是同一人或看不准就写空串"}`，与分组数组混在同一个 JSON 数组里返回（groups() 对非数组元素本就跳过，互不干扰）。代码只应用 as 非空且命中最终人物行标准名的条目：把 lit 加进那人 aliases（走既有人数/长度约束），其余计数保留；模型失败/空返回/判否→一条不动。条数写进返回 msg（`边端点归一 X 处、并掉重复边 Y 条、悬空保留 Z 条`）＋`novel::act_log`。
- 存量修复（E）：reconcile.rs 三入口即界面「人物表检查」链，经 C 层守卫在最终 save 前自动归一历史表；无任何针对用户书的直接改写。
- 边界：不改 tools/sdd.py；不改关系图渲染/layer 语义/sanitize 边界；不动 roster_line 既有文案；本单不跑全量回归、不提交、不重启。

## REQ-001 实现与验证
- scan_core.rs：:465-468 循环外 known_line 删除；while 内 :499-503 改 `let known_block = build_known_block(&people, opts.known);`；`build_known_block` 为纯函数：seed 册行与累积 people 按 name/alias 命中合并（aliases 取并集不丢）、`roster_line(&json!({"people":merged}),40)`、非空返回 `"9. {line}{补充纪律}\n"`。
- 验证：V-002 静态守卫（旧 `"8. {known_line}"` 注入字面清零、编号 "9." 在位、known_line 在循环体内现算）＋T1 单测。

## REQ-002 实现与验证
- SCAN_PROMPT :130-131 的 name/aliases/a/b schema 字面强化为册子标准名口径；注入块补「关系两头照册子标准名；新叫法进那个人 aliases（原文真出现过才收）；确实是新人才新建」通用规则；其余纪律逐字保留。
- 验证：V-002（既有 8 条规则条数与关键字面 grep 保留）＋V-004（新增文本零硬编码具体关系组合/人名）＋T1。

## REQ-003 实现与验证
- model.rs 新增 `pub fn canon_edge_endpoints(cast:&mut Value)->(usize,usize)`：映射表口径与 update.rs:59 `_cast_canon` 一致（cast_short 12、首行优先）；只改写命中端点，未命中（含空 a/b、自环）原样保留，函数内无任何 retain/remove。
- 验证：V-003（函数内无删边原语）＋T2 单测（未知端点边数不减、字面原样）。

## REQ-004 实现与验证
- 改写后按 `rel|无序对(小‖大)` 合并：n 相加、cues 去重≤3、aa 去重≤4、ar/br 先非空、layer 取 norm_layer 后最小、at 先非空，保持首现顺序；返回（改写端点数, 合并边数）。
- 验证：V-003＋T4 单测（n 相加、cues/aa 去重、layer 最小）。

## REQ-005 实现与验证
- cast_merge 并组提示词追加「悬空端点」段（`dangling_endpoints` 辅助：端点不在任何人 name/aliases；每边输出 rel＋两端字面＋cues 首条≤30字，条数上限 20）；模型以 `{"what":"端点","lit":…,"as":…}` 对象与分组数组混排返回，groups() 跳过对象、分组循环跳过非数组元素互不干扰；代码只应用 as 非空且命中最终人物行标准名的条目（lit 加进那人 aliases＋改端点，再走 canon 合并），判否/看不准/as 非法/模型失败→原样保留并计数写进 msg＋`novel::act_log`。
- 验证：V-004（该段无具体关系组合硬编码）＋V-003（应用逻辑仅在确认分支，无删边路径）。

## REQ-006 实现与验证
- 18 个 save 调用点（scan_core.rs:548/812/834/871/926/1198、calls.rs:491、relations.rs:345、refine.rs:553/882、age.rs:749、relation_audit.rs:297、update.rs:792/895/1022、reconcile.rs:101/180/409）前就地 `canon_edge_endpoints(&mut …)`；scan_core:812 处归一后回写局部 edges 保持内存一致；cast_merge 三早退（people<2、模型失败、空 groups）归一后有改动则 save 再返回；:1177-1193 手工闭包删除改调同函数。
- 验证：V-003 静态计数（rg `canon_edge_endpoints` 在 18 入口＋3 早退＋canon 替换处；旧 `let canon = ` 闭包清零）＋T3/T6 单测。

## REQ-007 实现与验证
- 「人物表检查」三入口（novel_cast_cleanup/novel_cast_reconcile_card/novel_cast_update）最终 save 经 REQ-006 守卫自动归一存量表；本单不触碰任何真实用户书文件。
- 验证：T5 单测（临时目录表文件＋假 port 走模型失败路径，cleanup 落盘后端点已归一、未知端点保留）。

## REQ-008 实现与验证
- scan_core/model tests 内新增脱敏单测 T1..T6（std::env::temp_dir 唯一目录，不碰用户书数据；假 port 连接拒绝模拟模型失败，不启真实模型）。
- 验证：V-001 `cargo test --offline -p saobing-core cast::` 全绿（/tmp/qck282-targeted.log）。

## 验证层次（本单跑 V-001..V-004，全量回归归下一单）
- V-001 定向：`cargo test --offline -p saobing-core cast::` 全绿（/tmp/qck282-targeted.log），新增 T1..T6 全在册。
- V-002 静态守卫：known_block 编号 9、旧 "8. {known_line}" 字面清零、build_known_block 在 while 内调用。
- V-003 静态守卫：canon_edge_endpoints 挂点 grep==18 处 save 前＋cast_merge 3 早退；旧手工 canon 闭包删除。
- V-004 脱敏：本单新增提示词/注释/测试 grep 无基线外真实书名/人名字面（用通用词），无写死关系组合示例。
- （下一单）V-005 workspace 回归＋build＋fmt＋node --check；V-006 ./sdd validate＋真机重扫业务验收。

## 风险与回退
- canon 使旧表在任意入口首次保存时发生一次性端点改写/边合并：语义上只并同一人同关系重复边、零删除；快照/历史查看不受影响（save 本来就走 sanitize 克隆）。回退＝revert 本 commit。
- 逐块回喂加长 prompt：roster_line limit=40 截断；模型若因册子行长放弃 JSON，纪律条款要求「看不准可留空」，最坏退回现行为＋canon 兜底。
- 混排 groups+端点对象依赖模型输出纪律：解析端对非法元素一律跳过、原样保留边，失败面=不改，不引入删边风险。
