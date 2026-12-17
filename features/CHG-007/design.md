Change: CHG-007
Version: v0.1
Spec-Hash: dfee0242eae8fec42508181fca3c7363b9b1537cc0140765632ff9de12228b40

# CHG-007 Design

## REQ-001 实现与验证
- `cast.rs` 新增 `const CAST_UPDATE_PROMPT`：输入【现有人物】（姓名｜性别｜年龄｜身份｜全部别称）＋【现有关系】（a(ar)-rel-b(br)｜a叫b：aa）＋【本次正文】；规则：只输出本章变化、已有别称不许新建人物、年龄只在明确新年龄/时间流逝时更新、身份/称呼用增/删两表、已有关系不得重复、原文逐字引用；输出 JSON `{新增人物, 更新人物, 新增关系}`。
- 新增 `pub fn apply_cast_patch(base:&Value, patch:&Value, text:&str) -> (Value, Vec<String>)`：建 canon 映射（姓名+别名→标准名）；处理更新/新增人物（映射到已有→补别名/性别/年龄/身份增删/称呼增删；未知→新增行 {name,sex,age,kinds,kind,aliases,n,cues}）；处理新增关系（解析 a/b 到标准名、去重 rel+无序 pair、校验原文、aa 过滤）；校验原文引用（非空时 verbatim_find 本章正文）。
- 新增 `cast_update_from_text(...)` 组装 prompt 调模型解析 JSON 调 apply_cast_patch；`novel_cast_update` 逐章改用它可以替代 temp cast_scan。
- 验证：单测（见 T-003）。

## REQ-002/REQ-003 实现与验证
- 提示词显式给【现有关系】与全部别称；apply_cast_patch 对 pair+rel 去重；别名映射阻止重复人物/关系。
- 单测：已有关系重复→跳过；新增人物名=已有别名→归并入 aliases 不新增行。

## REQ-004 实现与验证
- `cast.rs`：people 增加 `sex`；`SCAN_PROMPT` 人物加 `"sex"`；`cast_scan` 新建/更新人时填 sex（空才填，合法值 男/女）；`union` 合并 sex 空补；`cast_merge` 保留 sex 且 `new_name` 优先用 base 人物原名；新增 `fill_sex_from_card(cast, card_txt)` 从人物状态卡 `## 姓名`/`- 性别：` 补空 sex，`novel_cast_update` 保存前调用。
- `index.html` cast-people 表头加「性别」列；`app.js`：`loadCastFile` people 映射加 sex，`renderCastEditors` 加 sex input（宽随列），`buildCastOut` 写 `o.sex`，`padd` 新行含 sex:''。
- 验证：单测 + `node --check` + 实机目检。

## REQ-005 实现与验证
- 无模型路径保持 `bad.push("没有可用的模型服务")`；`cargo test --offline --workspace`。
