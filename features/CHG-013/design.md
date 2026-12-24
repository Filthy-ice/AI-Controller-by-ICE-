Change: CHG-013
Version: v0.1
Spec-Hash: 825f375a3a78e0a61e541696afa854bf940cd3ebf22d7491dbd3e82b296d32dc

# CHG-013 设计

## 势力关系图
- 入口：势力 panel-head ph-actions 加 `<button class="btn-ghost small" data-castrow="fgraph">看势力图</button>`；势力表空时暗态（syncCastScanBtn 同款 disabled 逻辑，挂进现有按钮状态同步）。
- 渲染：复用现有人物关系图渲染器（app.js graph handler → #cast-detail 容器）：节点=势力标准名；边=castFacEdges（边标关系词）；上级链边＝虚线/异色边型（渲染器若无边型参数则加 edgeStyle 字段，不改人物图调用）。图区标题注明"势力图"。

## 双击钻取成员
- 势力行 dblclick（势力表与关系表的标准名单元格）与图节点 dblclick → `castAffilFilter = 势力标准名` → 切 nv 子标签到 cast → renderCastEditors 应用过滤：仅保留 `castFacDerived[name]` 含 filter 的行；人物 pane 加过滤条 `<span id="cast-affil-filter">`（显示"归属＝X"＋清除按钮，清除＝filter=null 重渲染）。
- 空结果走现有 empty 行款式；过滤态下「加一个人」等行操作按钮禁用并 hover 提示"先清除归属过滤"。

## 身份排序主角前置
- 入口：人物 panel-head ph-actions 加 `<button class="btn-ghost small" data-castrow="psort">按身份排序（主角前置）</button>`。
- 动作：重排 castPeople 数组——块1＝kinds 含主角词表（主角·男主·女主·领衔）的行按词表序（同词表序内保持原相对序）；块2＝其余行按 n 降序（n 缺失=0，稳定排序）；重排后 setPeopleDirty()（走 QCK-300 setter 体系，保存与留底走既有链，不自动落盘）。

## 回归
- node --check；cargo test --offline --workspace（过滤与排序纯逻辑抽函数加脱敏单测）；装载后目检三件。
