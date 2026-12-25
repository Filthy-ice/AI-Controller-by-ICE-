Change: CHG-016
Version: v0.1
Spec-Hash: 479757260400f9e4c6a84bb6fd1d1232802899dba0e53af82bbad5b773ffe244

# CHG-016 设计

## formBox 扩 checkbox 字段
- dialog.js formBox 字段描述新增 `type:'check'`：渲染 `<label class="mf mf-check"><input type="checkbox" id="mf_<key>" checked?> <span>label</span></label>`（沿用现有 mf 栅格款式，style.css 补一条对齐）；收集时布尔值并入返回对象；其余字段类型行为不变（向后兼容：无 type 字段照旧文本）。
- 确认文案区保留：formBox 已有说明文字位则用之，没有就在字段前插一段 `<p class="hint">` 说明默认不勾＝只清引用。

## 删势力级联（fdel 流）
- app.js fdel 分支：现 confirmBox 改 formBox（说明＋两个 check 字段 `del_people`/`del_items`，默认不勾）。确认后按选中序对每个势力 F 依次：
  1. 记 F 的标准名与别称集合（castFactions 行 name/aliases，经 facCanonMap 归一）。
  2. del_people：遍历 castPeople——用 castFacDerived[人物标准名]（现值）：恰好＝[F] → 删该人物行，并删 castEdges 中甲/乙任一端命中该人物标准名或别称的关系行；含 F 但还有其他归属 → 只过滤 p.affil 里 f 归一后＝F 的事件（castFacEvents 同步），不删行。
  3. del_items：遍历 castItems——owner 且 owner.type＝势力类且 owner.name 归一＝F → 删行。
  4. 原有动作照旧：删 castFactions 行、删 castFedges 两端命中 F 的行、castFacDerived/castFacEvents 清 F（现有 :5876 一带逻辑）。
- 命中计数累加，setFacDirty/setPeopleDirty/setEdgesDirty/setItemsDirty 按实际改动置（走 CHG-014 自动保存＋改前留底）。
- 注意顺序：先算人物/物品级联（要用删除前的 derived 映射），最后才删势力行与清映射。

## 删人物级联（pdel 流）
- app.js pdel 分支：confirmBox 改 formBox（`del_edges`/`del_items`，默认不勾）。对每个选中人物 P（标准名＋aliases 集合）：
  1. 删 castPeople 行（原有）。
  2. del_edges：删 castEdges 中 a/b 归一命中 P 名集的行；不勾时不动（core 保存校验会清悬空关系行，现行为）。
  3. del_items：castItems 行——owner.type＝人物类且 owner.name 归一＝P → 删行；holders 归一后恰好＝[P] → 删行；holders 含 P 且还有他人 → 不动（既有守卫除名）。
- 回执 toast：删了什么各几行＋"已自动留底"。

## 守卫与回归
- 机械规则抽纯函数进可测区（如 cascadeFacDelete(people, derived, edges, items, F名集, 勾选) / cascadePersonDelete(...)，输入输出全 JSON，不碰 DOM），tests/chg016-logic.test.mjs 覆盖 spec 列的各支（夹具脱敏：人物甲/人物乙/势力甲/物品甲）。
- grep 删行入口清单（fdel/pdel 之外有无）落 /tmp/chg016-guard.txt。
- node --check app.js dialog.js；cargo test --offline --workspace；装载后目检（弹框两勾选、默认不勾零级联、勾选后行数与回执、保存点可还原）。
