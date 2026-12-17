Change: QCK-030
Version: v0.1
Spec-Hash: cc081a361988ee73d054fd7c4cec04b94b1c529fbe5a399880b24944b8e3d2c5

# QCK-030 · Design

## REQ 实现与验证
## REQ-001 实现与验证
- `app.js::renderCastEditors` 计算 `visEdges`：按 `castRelPerson` 过滤，`castRelRole` 为 `b` 时反转 a/b/ar/br/aa↔ba 的显示；编辑事件按 `data-rev` 写入对应原字段；`loadCastFile` 默认第一个人员、`a` 角色；切换人物时清空 `castSelE` 防误删。
- 新增「查看关系」列按钮 `为甲`/`为乙`，双击人物等同为甲；空状态按当前角色提示。

## REQ-002 实现与验证
- `index.html` 关系表仅保留「甲称呼乙（、隔开）」；`buildCastOut` 保留 `ba`；`BTN_META`/确认框文案更新为完整人物表推理只补空位；`checkNovelJob` 仅在 `!castDirty` 时刷新人物表，避免丢弃未保存编辑。

## REQ-003 实现与验证
- `index.html` 给「照字面」列加 `col-fixed-text` 与 `data-tip`/`title` 例子；`style.css` 固定列不省略、左右内边距收紧；`setupTableResize` 按字符宽+内边距算 `fixedPx`（最小 44px），固定列不挂拖柄且拖动邻列时阻止。

## REQ-004 实现与验证
- `node --check crates/saobing-app/app/app.js`；`cargo test --offline --workspace`。

## 影响与回滚
- 涉及仓库：`controller`；改动集中在 `crates/saobing-core`、`crates/saobing-app` 与 SDD 记录。回滚方式：Git 回退本次提交即可；不改变外部服务配置与用户数据格式的向后兼容读取。
