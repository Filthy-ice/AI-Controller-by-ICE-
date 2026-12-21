Change: QCK-278
Version: v0.1
Spec-Hash: 1fd7e043e89bbb3ad3b66a65de49bc9500298698fa3b0eb96444a06c83168184

# QCK-278 · Design

## 实现方案
- 仓库：controller（`/home/zhanghaobing/骚冰控制器-rs`，branch main，基线 commit 622e53c＋未提交工作树）。
- 14 个文件（git diff --stat：+527/−99）：`crates/saobing-core/src/cast.rs`、`cast/{calls,card_relations,merge,prompt_graph,refine,relation_audit,relations,scan_core,update}.rs`；`crates/saobing-app/src/cast_ui.rs`、`crates/saobing-app/app/{app.js,dialog.js,style.css}`。
- 改动性质：提示词口径文本＋注入点、关系边新增 `layer` 机械字段、渲染函数与 RPC 返回值增量补键、前端表格分组折叠与图开关样式。不改数据库/schema（人物表本就是整表 JSON 落盘）、不写任何真实书数据、无业务状态机变化、`cast_view` 只加键不改既有键。提交推送按用户授权。
- 边界延续：判层/取舍语义全在提示词交模型；代码只做 `norm_layer` 夹取与随边保留，`sanitize_relation_gender` 不因层级产生摘边 notes（QCK-275 删互斥矩阵、QCK-277「代码不做语义闸门」的边界不变）。
- 兼容性：存量人物表无 `layer` 键 → `norm_layer(None)`==1，等同旧行为；不提供迁移脚本、不手改书数据。
- 全脱敏：设计与测试只用「测试书甲／人物甲／人物乙／人物丙」通用词。

## REQ-001 实现与验证
- cast.rs:62 `REL_PRIMARY_RULES` 整段替换：血亲段改「血亲就是第一关系；原文若明写了配偶/情人第二层，也保存为第二关系、不再删除，但写章与判断以血亲这条第一关系为准。玩笑、打趣、昵称式称呼不算明写，不建第二关系，更不得用来否定或顶掉血亲第一关系」；非血亲段改「原有亲属/身份层就是第一关系；原文明写的配偶/情人作为第二关系并存保留」；结尾补「每条边用 layer 标层级：第一关系=1，第二关系=2，第三层=3」。六入口注入行（`push_str(&format!("\n{REL_PRIMARY_RULES}"))`）不动，仍各 1 次；calls.rs:545 闭包规则2 同步「血亲成立时血亲就是第一关系，原文明写的配偶/情人第二层可补可留…玩笑、昵称式称呼不算明写，不补第二层」。
- 验证：V-001（关键句 grep＋六入口计数＋旧「不另留配偶/情人边」「只保留血亲这条第一关系」清零）、V-006（core 回归含口径守卫测试 `第一关系优先口径注入与旧并存字面清零`）。

## REQ-002 实现与验证
- cast.rs:66 `pub(crate) fn norm_layer(v: Option<&Value>) -> i64`：Number/String 两种写法都读，`unwrap_or(1).clamp(1,3)`，不做关系词判层。
- 机械保留：merge.rs:125 新建边带 `layer`、:145 同 rel|pair 合并只在缺层侧补 `norm_layer`（空值不覆盖已标层）；sanitize 的重建/`flip_edge` 路径整值克隆边→层号不丢（测试断言翻正后仍为 2/3）；relations.rs:317、scan_core.rs:634、refine.rs:349、card_relations.rs:455、update.rs:340 建边处写 `norm_layer`；relation_audit.rs:117 模型给了合法 layer 才回填、:221 渲染现表带层；prompt_graph.rs:822 对账入参带层。落盘走 `cast_save` 整表 JSON 原样写，无需改动。
- 六入口提示词补「每条边标 layer：最基础亲缘/辈分层=1，原文明写的配偶/情人等第二层=2，第三层=3；血亲对的血亲层=1，非血亲对的原有亲属/身份层=1；玩笑昵称不算明写、不建第二层」并把 `"layer":1` 写进 JSON 模板（scan_core.rs:131、refine.rs:192、card_relations.rs:259、update.rs:27、relation_audit.rs:243、prompt_graph.rs:608）。
- 验证：V-002（core 测试 `并表保留关系层layer`／`并表合并同键边不覆盖已有层`／`sanitize与方向修正后层号仍在`／`sanitizer_is_mechanical_and_never_judges_relation_layers` 过滤运行）。

## REQ-003 实现与验证
- prompt_graph.rs:1372 `cast_prompt_block`：按无序对分组后 :1640 `sort_by_key(norm_layer)` 层升序，取 layer==1 那条作主句，:1669-1674 把其余层行内追加「第二关系：X（原文明写并存）」／「第三关系：…」，同对只输出一行；`aa/ba` 称呼渲染合并且 `info.edges` 按合并后的行数计。
- 验证：V-003（core 测试 `写章人物块同对多层合并成一行`：同一对过滤后恰 1 行、含第一关系主句与「第二关系：情人（原文明写并存）」、`info.edges==1`）。

## REQ-004 实现与验证
- prompt_graph.rs:1812-1824：`graph_render(cast)` 保留旧签名→内部 `graph_render_with(cast, false)`；新增 `graph_render_all(cast) -> (String,String,String,bool)` → `graph_render_with(cast, true)`。`:1865` `if !all && layer > 1 { continue }` 实现默认只画第一层；`:1898` layer 标签后缀；`:1908` `dashed = der || layer >= 2`（Mermaid `-.->`、DOT `style=dashed`）；`:1979` 返回 `has_secondary`。
- cast_ui.rs:25 `cast_view` 追加 `mermaid_all`/`dot_all`/`has_secondary` 三键，原 `mermaid`/`dot`/`graph_note`/`cast`/`ok` 不变。
- 验证：V-004（core 测试 `关系图默认只画第一关系全层版含虚线`＋cast_ui.rs grep `mermaid_all`/`has_secondary`）。

## REQ-005 实现与验证
- app.js：`:530 castExpandedPairs`（Set，键＝无序对）＋`:4073` 重载时清空；`:4188` 分组层升序；`edgeRow` `:4195-4219` 主行渲染 ▶/▼（`cast-exp-btn`）与子行（`cast-subrow`，└ `cast-submark`）；`:4202` 每行 `layer-sel` 下拉＋`:4237` 改写 `castEdges[i].layer`；`:531 castLayerClamp`（只夹取 1..3）；`:4314 buildCastOut` 带 `layer`；`:4769` 新增关系行默认 `layer:1`；`:4467` 解析 `-.->` 为 `dashed`、`:4670` 输出 `cg-dashed` class；`:4804` 初始用 `r.mermaid`、`:4811 window._castGraph` 缓存两套源码、`:4818 #glayer_btn`（`has_secondary` 假→`disabled`）。
- dialog.js `:512-530`：`script==='graph_view'` 时绑 `#glayer_btn` click，切 `showAll` 后取 `mermaid_all`/`mermaid` 重渲染 `#g_stage`，同步 `aria-pressed`、文案「显示第二关系」↔「只看第一关系」与 `.on` 样式。
- style.css：新增 `#cast-edges` 的 `.cast-exp-btn`/`.cast-submark`/`.layer-sel`/`tr.cast-subrow`（含浅色主题变体）与 `.graph-tools #glayer_btn.on`、`.cg-dashed{stroke-dasharray:6 4}`。
- 验证：V-005（`node --check app.js`/`dialog.js`＋关键标识 rg：`castExpandedPairs`/`layer-sel`/`glayer_btn`/`cg-dashed`/`mermaid_all`/`o.layer = castLayerClamp`）。

## REQ-006 实现与验证
- 回归（本刀重跑取最终证据）：core 372 passed／0 failed（/tmp/qck278-core-test.log）、app 8 passed／0 failed（/tmp/qck278-app-test.log）、build Finished（/tmp/qck278-build.log）、fmt 无输出（/tmp/qck278-fmt.log）、node check 双 OK（/tmp/qck278-node-check.log）。旧 VERIFIED quick 因 tree_hash 变化按 validate 结果逐个 replan→封存→重跑。
- 验证：V-006（当场重跑 core/app 回归＋build，不复用旧日志）。

## 风险与回退
- 口径反转风险：血亲对从「不建第二层」改为「建而标注第二关系」，写章侧靠第一关系为准的口径句抑制矛盾——by design（用户口径）；回退即 revert 本 commit，无数据回滚（layer 键旧版读取时被忽略）。
- 前端分组折叠改动关系表 DOM 与事件绑定，可能影响既有编辑/删除/保存点交互——由 `node --check`＋app 回归＋代码走查覆盖，真机交互验收留后续切片。
- 验证命令均为本地只读/测试类，无外部副作用。
