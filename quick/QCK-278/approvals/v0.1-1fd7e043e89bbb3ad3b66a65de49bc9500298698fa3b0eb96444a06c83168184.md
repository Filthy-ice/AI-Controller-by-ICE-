# QCK-278 · 人物关系第一关系优先口径细化（血亲明写第二关系也保存）＋关系层 layer 全链路＋关系表折叠＋关系图分层开关

## 原始意图与来源
- 2026-12-22 用户会话（QCK-277 v0.2 之后）：血亲之间的配偶/情人层不再删除，改为「也保存为第二关系」，写章与判断仍以血亲这条第一关系为准——用户原话（存 approve reference）：「血亲也保存明写第二关系（探究人性小说会有这种情况）」。QCK-277 v0.2 的「血亲之间明写也不留、只保留血亲这条第一关系」把有原文依据的第二层在提示词层压掉，与本轮口径冲突，本单细化取代该句。
- 同轮用户要求：关系表默认只显示第一关系，同一对的第二/第三层可点 ▼ 展开；关系图默认只画第一关系，另给「显示第二关系」开关，默认关。用户原话（存 approve reference）：「关系表默认显示第一关系＋▼展开第二/第三层；关系图默认只画第一关系＋『显示第二关系』开关默认关」。
- 为支撑上述两条，关系边新增 `layer` 层次编号并贯通全链路（模型输出→建边→并表→ sanitize→落盘→渲染→前端编辑）。层级判断（是否血亲、是否明写、哪层是第一关系）SHALL 由模型按原文判断，代码只做机械归一与保留，不写按关系词组合判层/删边的语义闸门（延续 QCK-275/QCK-277 的「语义归模型、代码只机械校验」边界）。
- 本单是 QCK-277 的后续细化，不推翻 QCK-275「删机械互斥摘边矩阵」的代码边界；QCK-277 v0.2 的「血亲明写也不留」提示词句被本单取代。
- 本规格全脱敏：只用「测试书甲／人物甲／人物乙／人物丙」等通用词，不含任何真实书名、人物名、剧情正文。

## 目标与非目标
- 目标（一，口径细化）：`crates/saobing-core/src/cast.rs:62` `REL_PRIMARY_RULES` 改为——血亲对的血亲就是第一关系，原文若明写配偶/情人第二层则**也保存为第二关系、不再删除**，但写章与判断**以血亲这条第一关系为准**；玩笑、打趣、昵称式称呼**不算明写**、不建第二关系、不得否定或顶掉血亲第一关系；非血亲（姻亲如岳母/女婿、姐夫/小姨子、叔嫂，或无亲属关系）对的原有亲属/身份层是第一关系、明写配偶/情人作第二关系并存；是否血亲/是否明写/哪层第一全交模型按原文判；无亲缘只有配偶/情人依据时正常建边；每条边用 `layer` 标层级（第一关系=1、第二关系=2、第三层=3）。该常量仍只在 6 个关系入口各注入恰好一次（scan_core/refine/relation_audit/card_relations/update/prompt_graph），小说工坊与文笔库共用 cast 两边同步；旧「不另留配偶/情人边」「只保留血亲这条第一关系」字面在 `crates/**/src` 清零。
- 目标（二，layer 全链路）：`cast.rs:66 norm_layer`（整数 1..=3，缺省/非法按 1，只夹取归一，绝不按关系词判层）＋机械保留点：merge.rs:125（新建边 carry layer）／:145（同 rel|pair 合并时空 layer 不覆盖已存在层）、sanitize 的 `flip_edge` 与重建路径保留 layer（层号随边不丢）、relations.rs:317、scan_core.rs:634、refine.rs:349、card_relations.rs:455、update.rs:340、relation_audit.rs:117（模型给了合法 layer 才机械回填，没给保持原值）／:221、prompt_graph.rs:822。六入口提示词 SHALL 要求模型为每条边输出 `layer`，JSON 模板含 `"layer":1`。`store` 落盘为整表 JSON 原样写入，layer 随边落盘。
- 目标（三，写章人物块同对合并）：`cast_prompt_block`（prompt_graph.rs:1372）同一对人物多层边按 layer 升序（prompt_graph.rs:1640）合并成一行：第一关系为主句，其余层行内追加「第二关系：X（原文明写并存）」／「第三关系：…」（:1669-1674），不再输出两条互相矛盾的独立行。
- 目标（四，关系图分层）：`graph_render`（prompt_graph.rs:1813）默认只画第一关系层（layer<=1，缺省按 1 算第一层）；`graph_render_all`（:1820，共用 `graph_render_with` :1824）画全层，layer>=2 的边用虚线（Mermaid `-.->`／DOT `style=dashed`）并在标签后缀「（第二关系）」「（第三关系）」（:1898），第 4 个返回值 `has_secondary`＝渲染边中是否存在 layer>=2；`cast_view`（cast_ui.rs:25）返回 `mermaid`/`dot`（仅第一层）＋`mermaid_all`/`dot_all`＋`has_secondary`。
- 目标（五，前端）：关系表按无序对分组（app.js:4188 层升序稳定排序），默认显示第一关系主行，多层对给 ▶/▼ 展开按钮（:4200）显示第二/第三层子行（`cast-subrow`，└ 缩进浅色），每行关系词旁 layer 下拉 1/2/3 可手改（:4202/:4237），`castLayerClamp`（:531）只夹取显示不判层；关系图弹框「显示第二关系」开关（:4818）默认关、`has_secondary` 为假时 disabled，切换时在 `mermaid`↔`mermaid_all` 间重渲染（dialog.js:512-530）；`castGraphSvg` 解析虚线边（app.js:4467 `-.->`）并按 `cg-dashed` 绘制（:4670，style.css）；`buildCastOut`（:4314）/`saveCast`/新增关系行（:4769）保留 `layer`。
- 目标（六，测试）：core 新增守卫 `并表保留关系层layer`、`并表合并同键边不覆盖已有层`、`sanitize与方向修正后层号仍在`、`关系图默认只画第一关系全层版含虚线`、`写章人物块同对多层合并成一行`；`sanitizer_is_mechanical_and_never_judges_relation_layers` 改向为血亲对第二层边（父女 layer1＋情人 layer2＋夫妻 layer1）三条全保留、layer 不丢、notes 为空；口径注入守卫 `第一关系优先口径注入与旧并存字面清零` 更新到新关键短语并断言旧「血亲摘第二层」字面清零（禁字面拼接构造防自命中）。
- 非目标：不改业务代码之外的任何东西；不动开书写章链其他提示词；不重启服务/GUI（8083/8089 不动）、不 kill 进程、不读写任何真实书稿内容/人物表数据、不读 API key/env 值；不手改任何存量书数据（旧表无 layer 字段按缺省 1 读取，无需迁移）；存量表里被旧口径压掉的第二层由软件关系完善/对账入口按原文重建（真机业务验收待用户）。

## 事实与假设
| 标签 | 结论 | 来源 / commit / 环境 / 时间 |
|---|---|---|
| VERIFIED_CODE | `REL_PRIMARY_RULES` 在 cast.rs:62 已含「也保存为第二关系、不再删除」「以血亲这条第一关系为准」「不算明写」「用 layer 标层级」；`norm_layer` 在 cast.rs:66（clamp 1..=3，缺省 1）。 | 本单工作树（基线 622e53c＋未提交），2026-12-22 |
| VERIFIED_CODE | 六入口 `REL_PRIMARY_RULES` 注入各恰好 1 次（`rg -c` 实测 scan_core/refine/relation_audit/card_relations/update/prompt_graph 均=1）；calls.rs:545 REL_CLOSURE_Q 规则2 同步「血亲成立时血亲就是第一关系，原文明写的配偶/情人第二层可补可留…玩笑、昵称式称呼不算明写，不补第二层」。 | /tmp/qck278-sdd.log（V-001 实跑），2026-12-22 |
| VERIFIED_CODE | 旧「血亲摘第二层」字面「不另留配偶/情人边」「只保留血亲这条第一关系」在 crates/**/src grep 命中 0（守卫测试用 concat 构造避免自命中）。 | /tmp/qck278-sdd.log（V-001），2026-12-22 |
| VERIFIED_CODE | layer 机械保留点实测行号：merge.rs:125/:145、relations.rs:317、scan_core.rs:634、refine.rs:349、card_relations.rs:455、update.rs:340、relation_audit.rs:117/:221、prompt_graph.rs:822/:1640/:1669。 | `rg -n norm_layer` 实测，2026-12-22 |
| VERIFIED_CODE | 写章块合并：prompt_graph.rs:1372 cast_prompt_block、:1640 按 layer 升序、:1669-1674 输出「第二关系」／「第三关系」行内标注；测试 `写章人物块同对多层合并成一行` 断言同一对只剩 1 行且含「第二关系：情人（原文明写并存）」、info.edges==1。 | /tmp/qck278-core-test.log，2026-12-22 |
| VERIFIED_CODE | 图分层：prompt_graph.rs:1813 graph_render（`!all && layer>1` 即 :1865 跳过）、:1820 graph_render_all、:1908 `dashed = der \|\| layer >= 2`、:1979 返回 has_secondary；cast_ui.rs:32-37 返回 mermaid_all/dot_all/has_secondary。 | `rg -n` 实测，2026-12-22 |
| VERIFIED_CODE | 前端：app.js:530 castExpandedPairs、:4188 分组层排序、:4200 ▶/▼、:4202 layer 下拉、:4237 改层、:4314 buildCastOut 带 layer、:4467/:4670 虚线解析与 `cg-dashed`、:4804 初始渲染用 r.mermaid、:4818 glayer_btn（无 has_secondary 时 disabled）；dialog.js:512-530 切换 mermaid↔mermaid_all 重渲染；style.css 新增 `.cast-exp-btn/.layer-sel/.cast-subrow/.cg-dashed/#glayer_btn.on`。 | /tmp/qck278-node-check.log、`rg -n` 实测，2026-12-22 |
| VERIFIED_CODE | 回归：`cargo test -p saobing-core --lib` 372 passed／0 failed（/tmp/qck278-core-test.log）、`cargo test -p saobing-app` 8 passed／0 failed（/tmp/qck278-app-test.log）、`cargo build --workspace` Finished（/tmp/qck278-build.log）、`cargo fmt --check` 无输出（/tmp/qck278-fmt.log）、`node --check app.js`／`dialog.js` OK（/tmp/qck278-node-check.log）。 | 2026-12-22 |
| VERIFIED_CODE | 改动 14 文件 +527/−99（git diff --stat）：11 个 Rust（cast.rs＋cast/{calls,card_relations,merge,prompt_graph,refine,relation_audit,relations,scan_core,update}.rs＋cast_ui.rs）＋前端 app.js/dialog.js/style.css。前两刀 patch：/tmp/qck278b-s1-diff-rust.patch、/tmp/qck278f-s1-diff.patch。 | 2026-12-22 |
| ASSUMPTION | 真机跑关系完善/对账后，血亲对明写的第二层能落盘为 layer=2、关系表默认只见第一行、展开子行与关系图开关按层生效——需真机业务验收。 | 假设，2026-12-22 |
| ASSUMPTION | 存量人物表无 layer 字段时按 1 读取即等同旧行为，不需要数据迁移；旧口径下被压掉的第二层需模型重扫原文才会补回。 | 假设（缺省 1 由 norm_layer 实测），2026-12-22 |

## 行为与验收
### REQ-001: 第一关系优先口径细化（血亲明写第二关系也保存）＋六入口注入与旧字面清零
`REL_PRIMARY_RULES` SHALL 表达：血亲对的血亲就是第一关系；原文若明写配偶/情人第二层，SHALL 也保存为第二关系、不再删除，但写章与判断以血亲这条第一关系为准；玩笑/打趣/昵称不算明写、不建第二关系、不得顶掉血亲第一关系；非血亲对的原有亲属/身份层为第一关系、明写配偶/情人作第二关系并存；是否血亲/是否明写/哪层第一 SHALL 全由模型按原文判断；无亲缘只有配偶/情人依据时正常建边；每条边用 layer 标层级 1/2/3。该常量 SHALL 仅在 6 个关系入口各注入恰好一次，且 `crates/**/src` SHALL NOT 残留「不另留配偶/情人边」「只保留血亲这条第一关系」旧字面，SHALL NOT 残留 QCK-275 旧并存/互斥字面。

### REQ-002: layer 字段全链路机械保留，代码不判层
WHEN 模型在扫描/完善/审核/补边/更新/对账输出带 `layer` 的边 THEN 软件 SHALL 用 `norm_layer` 机械归一（整数 1..=3，缺省或非法按 1）并 SHALL 在建边、并表（含同 rel\|pair 合并时不被空值覆盖已有层）、sanitize 的方向翻转与重建、审核回填、落盘与读表全链路保留该层号；同一对父女 layer=1 ＋情人 layer=2 SHALL 两条边都在（机械守护，代码不删）；软件 SHALL NOT 按关系词组合判层或摘边（sanitize notes 不因层级产生）。

### REQ-003: 写章人物提示词块同对多层合并单行
WHEN 写章人物块渲染同一对人物的多层关系 THEN `cast_prompt_block` SHALL 只输出一行：以第一关系为主句，其余层行内标注「第二关系：X（原文明写并存）」／「第三关系：…」，SHALL NOT 输出两条互相矛盾的独立行；原有称呼渲染与 `info.edges` 计数 SHALL 与该对一条合并行一致。

### REQ-004: 关系图默认仅第一关系＋全层版与 cast_view 新字段
`graph_render` SHALL 默认只画第一关系层（layer<=1）；`graph_render_all` SHALL 画全层，layer>=2 的边用虚线并后缀「（第二关系）」「（第三关系）」，并返回 `has_secondary`（是否存在 layer>=2 的边）；`cast_view` SHALL 返回 `mermaid`/`dot`（仅第一层）＋`mermaid_all`/`dot_all`＋`has_secondary`，且不改原有返回键与成功/失败结构。

### REQ-005: 关系表折叠分组与关系图分层开关
关系表 SHALL 按无序对分组、层升序稳定排序，默认显示第一关系主行；有多层的对 SHALL 提供 ▶/▼ 展开第二/第三层子行（缩进浅色）；每行 SHALL 有 layer 1/2/3 下拉可手改且只夹取不判层；`buildCastOut`/`saveCast`/新增关系行 SHALL 保留 `layer`。关系图弹框 SHALL 有「显示第二关系」开关，默认关（只画第一层），`has_secondary` 为假时 SHALL disabled，开启时在 `mermaid`↔`mermaid_all` 间重渲染，SVG 渲染 SHALL 支持虚线边样式；`node --check` SHALL 通过。

### REQ-006: 守卫测试与回归全绿
core 测试 `并表保留关系层layer`、`并表合并同键边不覆盖已有层`、`sanitize与方向修正后层号仍在`、`关系图默认只画第一关系全层版含虚线`、`写章人物块同对多层合并成一行`、`第一关系优先口径注入与旧并存字面清零`、`sanitizer_is_mechanical_and_never_judges_relation_layers` SHALL 通过；`cargo test -p saobing-core --lib`（372 passed／0 failed）、`cargo test -p saobing-app`（8 passed／0 failed）、`cargo build --workspace`、`cargo fmt --check`、`node --check app.js`／`dialog.js` SHALL 全绿；改动文件 SHALL 恰为本单 14 个文件。

## 未决问题
- 真机业务验收待用户执行：跑一轮关系完善/对账确认血亲对明写第二层落盘为 layer=2、关系表折叠展开与 layer 下拉手改、关系图开关切换渲染、写章人物块同对单行。本单只到 VERIFIED，不 accept。
- 存量数据不手改、无迁移脚本：旧表缺 layer 按 1 读取。真机界面截图/交互验证属后续切片，不阻塞 VERIFIED。无阻塞 Q 项。

## 允许动作与停止条件
- 本地验证命令（cargo test/build/fmt、测试名过滤、grep/rg 结构守卫、node --check）、SDD 记录、tree_hash 失效旧 Quick 的证据刷新（replan→封存→重跑 check→VERIFIED）、按用户授权提交推送。
- 不改业务代码（已实现；除非回归暴露缺陷才最小修复并如实记录）；不重启服务/模型（8083/8089 不动）、不 kill 进程、不读写任何真实书稿/人物表数据、不读 API key/env 值；发现 grep/测试与源码不符即停并如实回报，不冒充通过。

## 时间估算
- 开发约 2 人时（已完成：14 文件——口径细化＋layer 全链路＋写章块合并＋图分层＋前端折叠/开关/虚线＋守卫测试）；验证约 0.5 人时（回归＋旧 Quick 证据刷新）；SDD 记录与提交约 0.5 人时；真机业务验收不计入本单。
