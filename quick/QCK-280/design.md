Change: QCK-280
Version: v0.1
Spec-Hash: a71dac8464c52c236c46b76bbf1d3634e083cfaeb4bdb5038a947c9e848c68fa

# QCK-280 · Design

## 实现方案
- 仓库：controller（`/home/zhanghaobing/骚冰控制器-rs`，branch main，基线 commit 9919596＋未提交工作树）。
- 改动文件恰两个（git diff --stat：app.js +17/−11、style.css +10/−8）：`crates/saobing-app/app/app.js`、`crates/saobing-app/app/style.css`。`crates/saobing-app/app/index.html` 只作核对未改（表头本就 6 列、无「操作」列）。无 Rust 源码改动、无 core 测试改动。
- 改动性质：纯前端渲染与交互——关系表第一关系主行的前置按钮从「▶/▼ ＋ ＋补层」两个改回一个「▶/▼」；＋补层入口整体下移到展开区末尾的沉底提示行；CSS 选择器从按类名点到点改为在 `#cast-edges` 作用域内泛化。不动 RPC 契约（`cast_view` 返回键不变）、不改数据库/schema（人物表整表 JSON 原样落盘，layer 字段 QCK-278 已落，本单无新增字段、无迁移）、无业务状态机变化。提交推送按用户授权。
- 取代关系：本单取代 QCK-279 REQ-004 的「主行＋补层按钮」位置与标题（用户新口径：默认是下拉、下拉后才有添加、收起后＋自动消失）。补层入口的行为契约（用底层规范方向建更高层边、`layer=min(该对最大层+1,3)`、展开该对、置脏重渲染、聚焦新行关系词输入）逐字保留，只是渲染位置从主行移到展开区提示行、title 由「给这一对补第二/第三关系」改为「添加一行第二层关系」。
- 边界延续：判层语义（是否血亲/明面、是否明写、哪层第一）全在提示词交模型；代码只做机械层算术、分组、渲染；`sanitize` 不因层级产生 notes（QCK-275 删互斥矩阵、QCK-277「代码不做语义闸门」边界不变）。
- 全脱敏：设计与测试只用「测试书甲／人物甲／人物乙」通用词与合成 JSON。

## REQ-001 实现与验证
- app.js:4198-4202：真实对（含单层对）主行的 `lead` 只渲染 `<button class="cast-exp-btn" data-exp=... title="展开查看／添加第二层关系"/"收起第二层关系">▶/▼`；子行 `lead` 为 `└`（class cast-submark）；solo 行 `lead` 为空且不进 `castPairGroups`、无展开区。QCK-279 在主行 push 的 `addBtn` 变量与其模板串已删除，故 `cast-addlayer` 在 app.js 中只出现 1 处（提示行 4227）。
- app.js:4208：人名格 `<td class="cast-ea${lead ? ' has-lead' : ''}">` 只据单个 `lead` 判 has-lead；style.css:1110 `#cast-edges td.cast-ea.has-lead input { width: calc(100% - 23px); }` 与「一个前置 23px 元素」严格对应，两个前置会把人名输入框挤没——本单消除第二个前置。
- 验证：V-004（`data-exp` 在位、`rg -c cast-addlayer app.js` == 1、旧主行标题「给这一对补第二/第三关系」清零）、V-003（node --check）。

## REQ-002 实现与验证
- app.js:4224-4229：展开态行序列为 `arr.slice(1)`（已有第二/第三层子行，└ 缩进）后接一行提示行 `<tr class="cast-addrow"><td colspan="6">`，内含 `<button class="cast-exp-btn cast-addlayer" data-addlayer="${arr[0].i}" title="添加一行第二层关系">＋</button>` 与 `<span class="cast-addhint">点击＋号添加一行第二层关系</span>`；提示行模板恒在子行之后 push，故永远沉底。收起（`expanded` 假）时子行与提示行都不进数组。`cast-addrow` 无 `data-ei`。
- index.html:342 `cast-edges` 表头保持 6 个 `<th>`，不新增「操作」列（QCK-279 曾评估加列方案，用户否掉）。
- style.css:1103-1104 选择器由 `.cast-exp-btn`/`.cast-addlayer` 点类改为 `#cast-edges .cast-exp-btn`（含 `:hover`）以同时覆盖主行箭头与提示行＋；1108 新增 `#cast-edges tr.cast-addrow td`；1109 新增 `#cast-edges .cast-addhint`；1116-1117 浅色主题同步泛化。
- 验证：V-005（app.js 四个标记、index.html 恰 6 列且无 `<th>操作</th>`、style.css 三个标记）。

## REQ-003 实现与验证
- app.js:4265-4294：`button[data-addlayer]` click handler 逻辑与 QCK-279 一致——取主行底层规范方向 `base.a/base.b`（不用显示翻转方向），扫该对现有最大层 `maxLayer`，push 新边 `{a, b, ar:'', br:'', rel:'', aa:'', ba:'', layer: Math.min(maxLayer + 1, 3), orig:{}}`，`castExpandedPairs.add(k)`、`castDirty = true`、重渲染后聚焦新行 `input[data-ef="rel"]`。因新行是带 `data-ei` 的真实行、提示行不带，重渲染后新行排在提示行之上，实现「点了之后提示行自动往下走」。
- 提示行无 `data-ei`：行选中/删除/`buildCastOut` 保存均按 `data-ei`/`castEdges` 索引取数，故提示行不会被数据操作命中。
- 验证：V-006（`Math.min(maxLayer + 1, 3)`、`castExpandedPairs.add`、`data-addlayer` 固定串在位）。

## REQ-004 实现与验证
- 回归（当场重跑取最终证据）：`cargo test --workspace`（core 374／0、app 8／0；flaky opencode 用例 Text file busy 时单独重跑，不改代码掩盖）、`cargo build --workspace`、`cargo fmt --check`（无输出）、`node --check app.js`/`dialog.js`。
- 前端结构守卫由上一刀随代码落盘，本单不新增 core 测试（无 Rust 改动）。
- 验证：V-001（workspace 回归）、V-002（build＋fmt）、V-003（node --check）。

## 风险与回退
- 交互回退风险：＋从主行移到展开区，未展开时看不到补层入口——by design（用户「默认的应该是下拉而不是添加」）；回退即 revert 本 commit 回到 QCK-279 主行＋位置，无数据回滚（不改落盘格式）。
- CSS 选择器泛化风险：`#cast-edges .cast-exp-btn` 会作用于该表内所有该样式元素（主行箭头、提示行＋、未来同型按钮），视觉一致为预期；若某行需区分尺寸，靠追加类而非恢复点类选择器。
- 提示行 `colspan="6"` 硬编码与表头列数耦合：表头若增减列需同步该行；本单显式加 V-005 锁 6 列，防静默漂移。
- 风险位判断（全部 false，依据）：纯前端渲染与交互，不改 `cast_view` RPC 契约（rpc false）；人物表整表 JSON 落盘、无 schema 迁移、layer 字段 QCK-278 已落（database/config false）；无业务状态机变化（business-state false）；不改服务/进程、不发消息、不涉 redis、无权限判定、无个人数据、无外部写、单仓 controller 无跨仓（其余 false）。
- 验证命令均为本地只读/测试类，无外部副作用；真机业务验收待用户，本单只到 VERIFIED。
