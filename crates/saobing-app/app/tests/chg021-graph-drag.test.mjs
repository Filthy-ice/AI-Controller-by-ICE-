// CHG-021 脱敏单测：从 dialog.js 的 BEGIN/END-CHG021-LOGIC 标记块提取关系图拖动纯逻辑四函数，
// 断言边几何（边界命中/平移随动/ bow 方向）、位置合并、画布包围盒、存储键形式；另加前端源码守卫。
// 跑法：cd crates/saobing-app/app && node --test tests/*.test.mjs
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import path from 'node:path';

const here = path.dirname(fileURLToPath(import.meta.url));
const appSrc = readFileSync(path.join(here, '..', 'app.js'), 'utf8');
const dlgSrc = readFileSync(path.join(here, '..', 'dialog.js'), 'utf8');

const m = dlgSrc.match(/\/\/ BEGIN-CHG021-LOGIC[\s\S]*?\/\/ END-CHG021-LOGIC/);
assert.ok(m, 'dialog.js 里找不到 CHG021 纯逻辑标记块');
const { cgEdgeGeom, cgPosKey, cgPosMerge, cgBounds } = new Function(m[0] + '\nreturn { cgEdgeGeom, cgPosKey, cgPosMerge, cgBounds };')();

const onEdge = (p, b, tol = 0.1) => {
  const onX = Math.abs(p.x - b.x) < tol || Math.abs(p.x - (b.x + b.w)) < tol;
  const onY = Math.abs(p.y - b.y) < tol || Math.abs(p.y - (b.y + b.h)) < tol;
  const inside = p.x >= b.x - tol && p.x <= b.x + b.w + tol && p.y >= b.y - tol && p.y <= b.y + b.h + tol;
  return onX || onY ? inside : false;
};

test('cgEdgeGeom 端点命中各自盒边界，d 为 M…Q… 形态', () => {
  const a = { x: 10, y: 10, w: 120, h: 52 };
  const b = { x: 300, y: 160, w: 100, h: 34 };
  const g = cgEdgeGeom(a, b, '人物甲', '人物乙');
  assert.ok(onEdge(g.p1, a), `p1 不在 a 盒边界: ${JSON.stringify(g.p1)}`);
  assert.ok(onEdge(g.p2, b), `p2 不在 b 盒边界: ${JSON.stringify(g.p2)}`);
  assert.ok(g.d.startsWith('M'), 'd 应以 M 开头');
  assert.ok(g.d.includes('Q'), 'd 应含 Q 二次曲线');
});

test('b 盒平移 +200/+100 后端点随动且线不断（仍命中新边界）', () => {
  const a = { x: 10, y: 10, w: 120, h: 52 };
  const b = { x: 300, y: 160, w: 100, h: 34 };
  const g1 = cgEdgeGeom(a, b, 'n1', 'n2');
  const b2 = { x: b.x + 200, y: b.y + 100, w: b.w, h: b.h };
  const g2 = cgEdgeGeom(a, b2, 'n1', 'n2');
  assert.ok(Math.abs(g2.p2.x - (g1.p2.x + 200)) > 0.0001 || Math.abs(g2.p2.y - (g1.p2.y + 100)) > 0.0001, 'p2 未随 b 平移重算');
  assert.ok(onEdge(g2.p2, b2), `平移后 p2 不在 b 新边界: ${JSON.stringify(g2.p2)}`);
  assert.ok(onEdge(g2.p1, a), '平移后 p1 应仍在 a 盒边界');
});

test('aid<bid 与 aid>bid 的 bow 方向相反', () => {
  const a = { x: 0, y: 0, w: 100, h: 40 };
  const b = { x: 400, y: 120, w: 100, h: 40 };
  const fwd = cgEdgeGeom(a, b, '势力甲', '人物乙');
  const rev = cgEdgeGeom(a, b, '人物乙', '势力甲');
  const offF = (fwd.qx + fwd.qy) - ((fwd.p1.x + 2 * fwd.qx + fwd.p2.x) / 4 + (fwd.p1.y + 2 * fwd.qy + fwd.p2.y) / 4);
  const offR = (rev.qx + rev.qy) - ((rev.p1.x + 2 * rev.qx + rev.p2.x) / 4 + (rev.p1.y + 2 * rev.qy + rev.p2.y) / 4);
  assert.ok(Math.sign(fwd.qx - (fwd.p1.x + fwd.p2.x) / 2) === -Math.sign(rev.qx - (rev.p1.x + rev.p2.x) / 2), 'bow 未按 id 序反向（qx）');
  assert.ok(offF !== 0 && offR !== 0);
});

test('cgPosMerge 不改 old、新键写入、坐标四舍五入到 0.1', () => {
  const old = { 人物甲: [1.0, 2.0] };
  const next = cgPosMerge(old, '人物乙', 3.14159, 2.966);
  assert.deepEqual(old, { 人物甲: [1.0, 2.0] }, 'old 不应被修改');
  assert.deepEqual(next['人物乙'], [3.1, 3.0]);
  assert.deepEqual(next['人物甲'], [1.0, 2.0], '既有键应保留');
});

test('cgBounds 越界盒扩到盒外＋pad；无越界不小于原 0..nw/0..nh', () => {
  const far = [{ x: -60, y: 20, w: 50, h: 30 }, { x: 10, y: 10, w: 100, h: 40 }];
  const vb = cgBounds(far, 300, 200, 40);
  assert.ok(vb.x <= -60 - 40 + 0.0001 && vb.y <= 20 - 40 + 0.0001, '左上越界应扩');
  assert.ok(vb.x + vb.w >= (-60 + 50) + 40 && vb.y + vb.h >= (20 + 30) + 40 - 80, '右下覆盖应扩');
  const inside = [{ x: 20, y: 20, w: 100, h: 40 }];
  const vb2 = cgBounds(inside, 300, 200, 40);
  assert.ok(vb2.x <= 0 && vb2.y <= 0 && vb2.x + vb2.w >= 300 && vb2.y + vb2.h >= 200, '无越界时不小于原范围');
});

test('cgPosKey 形式 cg_pos_<book>_<kind>_<center>', () => {
  assert.equal(cgPosKey('测试书甲', 'person', '人物甲'), 'cg_pos_测试书甲_person_人物甲');
  assert.equal(cgPosKey('测试书甲', 'fac', '势力甲'), 'cg_pos_测试书甲_fac_势力甲');
});

test('源码守卫：castGraphSvg 节点输出含 data-name', () => {
  // QCK-331：class 值改带 nr-* 插值后仍守卫 data-id＋data-name 输出不变
  assert.ok(/class="cg-node\$\{nr \? ' ' \+ nr : ''\}\$\{imp \? ' nr-fac-imp' : ''\}" data-id="\$\{esc\(n\.id\)\}" data-name="\$\{esc\(n\.full\)\}"/.test(appSrc), 'app.js cg-node 应带 data-name');
  assert.ok(/n\.full = lines\[0\] \|\| n\.id;/.test(appSrc), 'app.js 应记录标签首行全称 n.full');
});

test('源码守卫：人物图/势力图两处视图都含 data-greset 与 data-book 与 data-gvariant', () => {
  const person = appSrc.match(/graph-viewer" data-center="[\s\S]*?graph-stage" id="g_stage" data-gvariant="main"/);
  assert.ok(person, '人物图视图未找到（data-center→stage 区域）');
  assert.ok(person[0].includes('data-greset') && person[0].includes('data-book'), '人物图视图缺 data-greset/data-book');
  const fac = appSrc.match(/graph-viewer" data-facdrill="1"[\s\S]*?graph-stage" id="g_stage" data-gvariant="main"/);
  assert.ok(fac, '势力图视图未找到（data-facdrill→stage 区域）');
  assert.ok(fac[0].includes('data-greset') && fac[0].includes('data-book'), '势力图视图缺 data-greset/data-book');
});

test('源码守卫：dialog.js 拖动持久化与既有平移/光标口径', () => {
  assert.ok(dlgSrc.includes('localStorage.setItem(posKey'), 'dialog.js 应写 localStorage(posKey');
  assert.ok(dlgSrc.includes('localStorage.removeItem(posKey'), 'dialog.js 重置应清 localStorage(posKey');
  assert.ok(/stage\.addEventListener\('mousedown'[\s\S]{0,200}closest\('\.cg-node'\)\) return;/.test(dlgSrc), 'stage 平移 mousedown 应仍跳过 .cg-node');
  assert.ok(dlgSrc.includes("ns.dataset.gvariant = showAll ? 'all' : 'main';"), 'glayer 切换应写新 stage 变体');
  const css = readFileSync(path.join(here, '..', 'style.css'), 'utf8');
  assert.ok(/\.cg-node \{ cursor: grab;/.test(css), '.cg-node 光标应为 grab');
  assert.ok(css.includes('.graph-stage.dragging-node, .graph-stage.dragging-node .cg-node { cursor: grabbing; }'), '缺 dragging-node grabbing 规则');
});
