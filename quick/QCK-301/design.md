Change: QCK-301
Version: v0.1
Spec-Hash: f0b93553e0d1eca16affa053afbca5c230aeeda7b78ce8b44d0ad8a85fd1b9ed

# QCK-301 设计

## 现状锚点
- 行模板：app.js:4235（归属 td，含无条件「明」按钮）。
- 事件/势力源：p.affil、castFactions；文本 facAffilText(name)（app.js:4488）。
- 列宽：index.html:334 `data-min="120"`。
- 势力行增删 handler：app.js:5240/:5263/:5268/:5274 一带（data-castrow fadd/fdel/feadd/fedel 分发）。

## 改动
1. app.js:4235 模板：渲染前算 `const affilTxt = facAffilText((p.name||'').trim()); const hasEv = Array.isArray(p.affil) && p.affil.length > 0; const facExist = castFactions.length > 0;`；按钮仅在 `affilTxt || hasEv || facExist` 时输出，否则单元格只输出 `esc(affilTxt) || '<span class="muted">—</span>'`。td 的 title/双击属性不变。
2. index.html:334：data-min="120" → data-min="160"。
3. 势力行增删四个 handler 末尾各加一次 renderCastEditors()（若其流程已重渲染人物行则不重复加，以 grep 核实为准）；loadCast 完成路径本就重渲染，不另加。
4. 其余不动（弹框、跳转、推导、列宽机制）。

## 守卫与回归
- node --check app.js；cargo test --offline --workspace（落 /tmp）。
- 装载后目检：0 势力 0 事件时归属列只有「—」；建势力后按钮出现；列宽空态≥160px。
- 回归重点：openAffilModal 记一笔、双击跳转、拖拽列宽保存键（sb_colw_cast-people_2）不受影响。
