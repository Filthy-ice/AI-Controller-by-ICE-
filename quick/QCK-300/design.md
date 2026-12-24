Change: QCK-300
Version: v0.1
Spec-Hash: 20a88ea38330579c0bf95d288909a5e893710257a1cb81a88c7856e4831dde65

# QCK-300 设计

## 现状锚点
- 全局保存按钮：index.html:199（data-cast="save"）；分发 app.js:4832 `if (act === 'save') return saveCast();`。
- saveCast：app.js:4782-4797；castDirty 时带人物/关系载荷，castFacDirty 时带 fac 载荷；成功清 castDirty/castFacDirty/castFacNoteDirty。
- 脏旗：castDirty :533、castFacDirty :542、castFacNoteDirty :544。castDirty=true 的置位点（改前 grep 复核）：:4252（人物字段）、:4387/:4394/:4432（关系编辑区）、:4567/:4598/:4618/:4672（势力）、:5197/:5220（人物行增删）、:5225/:5230/:5236（关系行增删复制）、:5240/:5263/:5268/:5274（势力行）。
- 面板标题：index.html:330（人）、:338（关系）、:357（势力）。
- 建表按钮：index.html:191（data-cast="scan"）。

## 改动
### index.html
1. 删除 :199 的 `<button class="btn-primary" data-cast="save">保存改动</button>`。
2. 三个 h2 后各插一个按钮（h2 与 hint span 之间）：
   `<button class="btn-ghost small" data-castsave="people" disabled>保存</button>`（关系＝edges、势力＝fac），默认暗态，亮灭由 JS 切 class＋disabled。
### app.js
1. 新增 `let castPeopleDirty = false; let castEdgesDirty = false;`（与 :533 同区）；载入/保存/放弃处与 castDirty 同时机清零（:4159、:4795-4797、:4861、:4901 一带 grep castDirty=false 全覆盖）。
2. 三个 setter：`setPeopleDirty()`、`setEdgesDirty()`、`setFacDirty()`——置各自细旗＋并集旗 castDirty=true（setFacDirty 同时置 castFacDirty=true，保持原并置语义），末尾调 `syncCastSaveBtns()`。把上文全部 castDirty=true 置位点按归属替换：改 castPeople 数组或人物字段＝people；改 castEdges＝edges；改 castFactions/castFacEdges/castFacNote＝fac（:4618 一类同时改 note 的站点保留 castFacNoteDirty=true 并走 setFacDirty）。一个站点同时改两表就调两个 setter。
3. `syncCastSaveBtns()`：遍历 `[data-castsave]`，按 people/edges/fac 读对应脏旗：真→class `btn-primary small`、disabled=false；假→class `btn-ghost small`、disabled=true；title 统一「三表同存、改前自动留底（人物＋关系＋势力一次落盘）」。调用点：setter 内、saveCast 成功分支、loadCast 完成、renderCastEditors 末尾、势力表渲染末尾、删表流程末尾。
4. 点击分发：现有 data-cast 分发处加 `data-castsave` 分支 → `saveCast()`（与原 act==='save' 同路径；原分支保留给其他入口）。
5. `syncCastScanBtn()`：data-cast="scan" 按钮，castFile 且 castObj 已载入→disabled＋btn-ghost＋title「已有的人物表：用表内操作或重新提取」；否则 btn-primary＋disabled=false＋还原原 title。调用点：loadCast 完成、scan 成功回调、删表后。
### style.css
先查 `.btn:disabled`/`.btn-ghost:disabled` 是否已有暗态（opacity/cursor）；没有才补一条统一规则（opacity:.45; cursor:not-allowed），不新增 per-button 样式。
### 后端
Rust 不动。

## 守卫与回归
- node --check app.js；cargo test --offline --workspace（输出落 /tmp）。
- 装载后目检（不在本票内）：三按钮亮灭切换、任一保存整套落盘、建表按钮暗态。
- 回归重点：切页守卫 :860、自动保存 :3465-3474、放弃改动 :4860-4861、保存点入口、势力 note 保存路径 :4778。
