Change: QCK-279
Version: v0.1
Spec-Hash: 4c474b11703f00f33dd70bfc86589234a21523850c54d77a48de4872faf911a1

# QCK-279 · Design

## 实现方案
- 仓库：controller（`/home/zhanghaobing/骚冰控制器-rs`，branch main，基线 commit 7ef99fa＋未提交工作树）。
- 11 个文件（git diff --stat：+330/−68）：`crates/saobing-core/src/cast.rs`、`cast/{calls,card_relations,merge,prompt_graph,refine,relation_audit,scan_core,update}.rs`；`crates/saobing-app/app/{app.js,style.css}`。
- 改动性质：提示词口径文本改写（全称开放）、`graph_render_with`/`cast_prompt_block` 的纯机械层运算（每对最小层＋组内相对层序）、前端关系表新增一个图标按钮与 click handler 与两条 CSS。不动 RPC 契约（`cast_view` 仅沿用 QCK-278 已落的键，不改返回结构）、不改数据库/schema（人物表整表 JSON 原样落盘，layer 字段 QCK-278 已落盘，本单无新增字段、无迁移，旧表缺 layer 按 1 读取）、无业务状态机变化。提交推送按用户授权。
- 边界延续：判层语义（是否血亲/明面、是否明写、哪层第一）全在提示词交模型；代码只做 `norm_layer` 夹取、`pair_min`/`pair_layers` 机械扫描与组内 rank 标注；`sanitize` 不因层级产生 notes（QCK-275 删互斥矩阵、QCK-277「代码不做语义闸门」边界不变）。
- 全脱敏：设计与测试只用「测试书甲／人物甲／人物乙／人物丙」通用词与合成 JSON。

## REQ-001 实现与验证
- cast.rs:62 `REL_PRIMARY_RULES` 整段替换为全称开放表述（第一层＝血亲/明面关系；第二层＝别的关系，情人等不限于配偶/情人，与第一层并存；第三层同理；无血亲/明面关系时别的关系就作为第一层，绝不因为没亲缘第一层就不报/不显示/丢掉；玩笑昵称打趣不算明写）。calls.rs:545 `REL_CLOSURE_Q` 规则2 同步；六入口 schema layer 说明（scan_core.rs:131、refine.rs:192、card_relations.rs:255、relation_audit.rs:242、update.rs:24、prompt_graph.rs:608 RECONCILE_Q）同改「第一层＝血亲/明面关系（…没有血亲/明面关系时别的关系如情人等就作为第一层）=1，第二层＝别的关系（情人等，不限于配偶/情人，原文明写才建）=2」。六注入行不动，仍各 1 次。
- 验证：V-004（关键句 grep＋旧窄化字面「区分血亲与非血亲」「血亲就是第一关系」「非血亲（姻亲如岳母/女婿」等在 cast.rs/calls.rs/六注入文件清零＋`rg -c REL_PRIMARY_RULES` 六入口计数==1）。

## REQ-002 实现与验证
- prompt_graph.rs:1879-1984 `graph_render_with`：预扫描 `all_edges` 建 `pair_min`（无序对→最小层）与 `pair_layers`（无序对→去重升序层表）；逐边 `is_first = layer <= pmin`（pmin 缺省 1），默认图 `!all && !is_first` 跳边；`has_secondary` 由 `layer>=2` 改为 `!is_first`；层标签由绝对 match 改为组内 `position(layer)+1` 的 rank（rank≥3→（第三关系），否则（第二关系），is_first 无后缀）；虚线条件 `dashed = der || !is_first`。`graph_render`/`graph_render_all`/`cast_view` 签名与返回键不变。
- 测试：core `关系图无亲缘对正常建边且按相对层序标注`（合成对 人物甲/乙 layer=2/3：默认图含该对第一关系边、全层版第二层标「（第二关系）」）与 `关系图默认只画第一关系全层版含虚线`（更新到最小层口径）。
- 验证：V-005。

## REQ-003 实现与验证
- prompt_graph.rs:1662-1696 `cast_prompt_block`：分组后建组内去重升序 `group_layers`；`min_l` 取组内首条（升序后最小层）为主句锚；`g[1..]` 中 `l2 <= min_l` → 「并存关系」，否则 rank＝`position(l2)+1`，rank≥3→「第三关系」、否则「第二关系」，主句永远显示。
- 测试：core `写章人物块无亲缘对主句照常显示按相对层序标注`（无亲缘对 [2,3]：主句显示、较高层标「第二关系：…」）＋`写章人物块同对多层合并成一行` 回归。
- 验证：V-006。

## REQ-004 实现与验证
- app.js:4205-4288：主行 `addBtn`（`!isSub && pairKey(e)!==null` 时渲染 `button.cast-exp-btn.cast-addlayer[data-addlayer=i]`，title「给这一对补第二/第三关系」）；click handler：取 `castEdges[i]` 底层规范方向 `base.a/base.b`（不用显示翻转方向），扫该对现有最大层，push 新边 `{a, b, ar:'', br:'', rel:'', aa:'', ba:'', layer:min(maxLayer+1,3), orig:{}}`，`castExpandedPairs.add(k)`、`castDirty=true`、重渲染后聚焦新行 `input[data-ef="rel"]`。style.css:1105-1106 `.cast-addlayer` 字号与浅色主题变体。
- 验证：V-007（app.js `data-addlayer`/`cast-addlayer`＋style.css `cast-addlayer`＋`node --check`）。

## REQ-005 实现与验证
- merge.rs 测试模块：守卫 `第一关系优先口径注入与旧并存字面清零` 更新到全称关键句＋旧窄化字面（concat 拼接构造防自命中）清零＋注入计数==1；`sanitizer_is_mechanical_and_never_judges_relation_layers` 保持。
- 回归（本刀当场重跑取最终证据）：`cargo test --workspace`（core 374／0、app 8／0；flaky opencode 用例 Text file busy 时单独重跑）、`cargo build --workspace`、`cargo fmt --check`、`node --check`。旧 VERIFIED quick（QCK-278 等）因 tree_hash 变化逐个 replan→封存→重跑 check→VERIFIED。
- 验证：V-001（workspace 回归）、V-002（build＋fmt）、V-003（node --check）。

## 风险与回退
- 口径反转风险：图默认层从绝对 `layer<=1` 改每对最小层，旧数据里模型错标 layer≥2 的独层对会从「消失」变「显示」——by design（用户口径「第2层的东西不能消失」）；回退即 revert 本 commit，无数据回滚（不改落盘格式）。
- 相对层序标注依赖模型给的 layer 相对顺序正确；绝对数字错但顺序对时显示仍正确，属机械容错。
- 补层按钮新增 DOM 与事件绑定，可能影响关系表既有编辑/删除/保存点交互——由 `node --check`＋app 回归＋代码走查覆盖，真机交互验收留后续切片。
- 风险位判断（全部 false，依据）：cast_view 仅沿用已落键不改契约（rpc false）；人物表整表 JSON 落盘无 schema 迁移、旧表缺 layer 按 1 读取（database/config false）；无业务状态机变化（business-state false）；纯本地提示词/渲染/前端改动，不涉消息、redis、权限、个人数据、外部写、跨仓（其余 false）。
- 验证命令均为本地只读/测试类，无外部副作用。
