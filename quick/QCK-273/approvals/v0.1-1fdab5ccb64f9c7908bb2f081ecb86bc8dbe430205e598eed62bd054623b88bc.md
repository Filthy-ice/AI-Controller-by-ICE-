# QCK-273 · 删人物连带删除其全部关系边＋确认点数与删前自动保存点

## 原始意图与来源
- 2026-12-21 用户会话：「可以删人物和关系。以及这个。都开始改。」——确认人物表删选中行时连带删除该人物作为甲或乙的全部关系边，并在删除前给用户点数与自动保存点。
- 现状（改动前）：`crates/saobing-app/app/app.js` `onCastRowAct` 的 `pdel` 分支只过滤 `castPeople`，`castEdges` 中指向被删人物的关系边成为悬空引用；无确认、无保存点。
- 本规格全脱敏：只用「人物甲／人物乙／关系边」等通用词，不含任何真实书名、人物、剧情正文。

## 目标与非目标
- 目标：pdel 删除选中人物行时——①按标准名＋别称集合匹配，连带过滤 `castEdges` 中甲或乙命中的全部关系边；②删除前 confirmBox 点数（N 个人物／M 条关系）并说明可经保存点恢复；③有未落盘修改时先 `saveCast()` 落盘，成功后再 `cast_snap op:save` 留「删人物前自动保存点」；④`castRelPerson` 指向被删人物时回退表首人；清空 `castSelE`；完成后 toast 报删除计数。
- 非目标：不改后端 `cast_snap`/`cast` 读写 RPC 契约；不动人物表其他行操作（新增/编辑/撤销）；不做删除事务回滚（恢复走保存点）；不 accept。

## 事实与假设
| 标签 | 结论 | 来源 / commit / 环境 / 时间 |
|---|---|---|
| VERIFIED_CODE | pdel 分支位于 `crates/saobing-app/app/app.js:4652-4674`：`gone`=被选行；`names` 由 `p.name` 与 `splitList(p.aliases)` 汇集（trim 后入集合）；`hit`=甲或乙命中 `names` 的 `castEdges` 条数。 | 本单工作树，2026-12-21 |
| VERIFIED_CODE | 确认与保存点顺序：`await confirmBox('删除人物', …N 个人物…M 条关系…继续？)` 取消即 return；`if (castDirty && !(await saveCast())) return;` 先落盘；再 `castFile` 存在时 `call('cast_snap', { op: 'save', file: castFile, title: '删人物前自动保存点' })`，失败仅 toast 不中断。 | app.js:4661-4667 |
| VERIFIED_CODE | 删除生效：`castPeople`/`castEdges` 分别按 `castSelP`/`names` 过滤（:4668-4669）；`names.has(castRelPerson)` 时回退 `(castPeople[0].name)||''`（:4670）；清空 `castSelP`/`castSelE`（:4671-4672）；`castDirty=true`、`renderCastEditors()`、toast「已删 N 个人物、连带 M 条关系，点「保存」落盘」。 | app.js:4668-4674 |
| VERIFIED_CODE | `node --check crates/saobing-app/app/app.js` exit 0；`cargo test --workspace` 350 passed／0 failed（纯前端改动，回归不受影响，与 QCK-272 同工作树共测）。 | /tmp/qck272-test.log，2026-12-21；diff /tmp/qck273-s1-diff.patch、/tmp/qck273-s2-diff.patch |
| ASSUMPTION | 别称匹配以 `splitList(p.aliases)` 为准，若关系边用了别名表之外的写法则不命中；真机删人物→刷新→保存点恢复的往返需 GUI 复核；本单只到 VERIFIED。 | 假设，2026-12-21 |

## 行为与验收
### REQ-001: 删人物连带删除其全部关系边
WHEN 人物表点选若干行触发 pdel THEN 软件 SHALL 以被删人物的标准名＋全部别称构成名称集，SHALL 过滤 `castEdges` 中甲（e.a）或乙（e.b）trim 后命中该集合的全部关系边；SHALL NOT 留下悬空关系边；未命中边不受影响。

### REQ-002: 删除前 confirmBox 点数
WHEN pdel 有选中行 THEN 软件 SHALL 先弹 confirmBox，文案含被删人物数 N 与连带关系数 M 及「删除前自动留一个保存点，可在「保存点」里恢复」；用户取消 THEN SHALL 直接返回，SHALL NOT 改动任何内存数据或留保存点。

### REQ-003: 存点前先落盘再自动保存点
WHEN 用户确认删除 THEN 软件 SHALL 在 `castDirty` 时先 `await saveCast()`，落盘失败即中止（不留点不删行）；成功后若 `castFile` 存在 SHALL 调 `cast_snap { op:'save', title:'删人物前自动保存点' }`；该调用失败 SHALL 仅 toast 提示且不阻断删除；SHALL NOT 改动 cast_snap 后端契约。

### REQ-004: 删除后的状态一致性
WHEN 删除生效 THEN 软件 SHALL 在 `castRelPerson` 命中被删集合时回退为人物表首人标准名（空表回退空串）；SHALL 清空 `castSelP` 与 `castSelE`；置 `castDirty=true` 并重渲染；SHALL toast 报「已删 N 个人物、连带 M 条关系，点「保存」落盘」。

## 未决问题
- 真机 GUI 上删除→保存点列表→恢复的完整往返需人工复核；本单只到 VERIFIED，不 accept。

## 允许动作与停止条件
- 本地修改（app.js 已在工作树）、语法检查、写本 SDD 记录、按用户 standing 授权提交推送。
- 不 kill 8083/8089；不重启 GUI；不手改用户书数据文件；不触发真机删除操作；不伪造 accept。

## 时间估算
- 开发 0.3 人时（pdel 分支约 22 行）；验证 0.1 人时（node --check＋回归共测）；SDD 记录 0.2 人时；真机复核不计入本单。
