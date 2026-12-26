// QCK-307 脱敏单测：从 dialog.js 的 BEGIN/END-QCK307-LOGIC 标记块提取画布跟随扩张纯函数 cgGrow，
// 断言只扩不缩、四向扩张、多盒并集、pad 生效；另加 mount/onNMM 接线源码守卫。
// 跑法：cd crates/saobing-app/app && node --test tests/*.test.mjs
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import path from 'node:path';

const here = path.dirname(fileURLToPath(import.meta.url));
const dlgSrc = readFileSync(path.join(here, '..', 'dialog.js'), 'utf8');

const m = dlgSrc.match(/\/\/ BEGIN-QCK307-LOGIC[\s\S]*?\/\/ END-QCK307-LOGIC/);
assert.ok(m, 'dialog.js 里找不到 QCK307 纯逻辑标记块');
const { cgGrow } = new Function(m[0] + '\nreturn { cgGrow };')();

test('cgGrow：全部盒在画布内（含 pad 余量）→与入参画布完全相同（不缩不动）', () => {
  const inside = [
    { x: 50, y: 50, w: 120, h: 52 },   // 人物甲
    { x: 180, y: 100, w: 60, h: 30 },  // 人物乙
  ];
  const g = cgGrow(0, 0, 300, 200, inside, 40);
  assert.deepEqual(g, { x: 0, y: 0, w: 300, h: 200 });
});

test('cgGrow：负原点画布内同样不缩不动', () => {
  const g = cgGrow(-50, -30, 400, 300, [{ x: -10, y: 20, w: 100, h: 50 }], 40);
  assert.deepEqual(g, { x: -50, y: -30, w: 400, h: 300 });
});

test('cgGrow：右侧越界盒→右扩到盒外＋pad，另三边不缩', () => {
  const g = cgGrow(0, 0, 300, 200, [{ x: 320, y: 50, w: 100, h: 40 }], 40);
  assert.equal(g.x, 0);
  assert.equal(g.y, 0);
  assert.equal(g.h, 200);
  assert.equal(g.w, 320 + 100 + 40); // 460
});

test('cgGrow：下方越界盒→下扩＋pad，其余不缩', () => {
  const g = cgGrow(0, 0, 300, 200, [{ x: 50, y: 260, w: 100, h: 40 }], 40);
  assert.equal(g.x, 0);
  assert.equal(g.y, 0);
  assert.equal(g.w, 300);
  assert.equal(g.h, 260 + 40 + 40); // 340
});

test('cgGrow：左侧越界（含负坐标）→左扩，右/上/下不缩', () => {
  const g = cgGrow(0, 0, 300, 200, [{ x: -80, y: 50, w: 100, h: 40 }], 40);
  assert.equal(g.x, -120);
  assert.equal(g.y, 0);
  assert.equal(g.w, 300 + 120);
  assert.equal(g.h, 200);
});

test('cgGrow：上方越界→上扩，其余不缩', () => {
  const g = cgGrow(0, 0, 300, 200, [{ x: 50, y: -60, w: 100, h: 40 }], 40);
  assert.equal(g.x, 0);
  assert.equal(g.y, -100);
  assert.equal(g.w, 300);
  assert.equal(g.h, 200 + 100);
});

test('cgGrow：多盒混合（四向越界）→并集覆盖所有盒＋pad', () => {
  const boxes = [
    { x: 400, y: 20, w: 80, h: 30 },  // 右出界
    { x: 20, y: 350, w: 90, h: 30 },  // 下出界
    { x: -100, y: 100, w: 60, h: 40 }, // 左出界
    { x: 150, y: -50, w: 70, h: 35 },  // 上出界
    { x: 100, y: 100, w: 50, h: 50 },  // 界内（测试书甲夹具）
  ];
  const g = cgGrow(0, 0, 300, 300, boxes, 40);
  assert.equal(g.x, -140);
  assert.equal(g.y, -90);
  assert.equal(g.x + g.w, 520);
  assert.equal(g.y + g.h, 420);
});

test('cgGrow：pad=40 生效（右贴边盒也扩，其余边不动）', () => {
  const g = cgGrow(0, 0, 300, 200, [{ x: 250, y: 100, w: 50, h: 30 }], 40);
  assert.equal(g.w, 340); // 右边缘 300 → 250+50+40=340
  assert.equal(g.x, 0);
  assert.equal(g.y, 0);
  assert.equal(g.h, 200);
  const g0 = cgGrow(0, 0, 300, 200, [{ x: 250, y: 10, w: 50, h: 30 }], 0);
  assert.equal(g0.w, 300);
});

test('空盒列表→画布原样返回', () => {
  const g = cgGrow(-5, -7, 220, 180, [], 40);
  assert.deepEqual(g, { x: -5, y: -7, w: 220, h: 180 });
});

// —— 源码守卫 ——

test('守卫：onNMM 拖动段含 growToFit() 调用（实时跟随扩张）', () => {
  const m2 = dlgSrc.match(/const onNMM = \(ev\) => \{[\s\S]*?\n    \};/);
  assert.ok(m2, '找不到 onNMM 函数体');
  assert.ok(m2[0].includes('redrawEdges();'), 'onNMM 应保留 redrawEdges()');
  assert.ok(/redrawEdges\(\);\s*\n\s*growToFit\(\);/.test(m2[0]),
    'onNMM 应在 redrawEdges() 之后调用 growToFit()');
});

test('守卫：mount 内 growToFit 无条件调用（不在 if (offs.size) 块内）＋vb0 原点解析', () => {
  assert.ok(dlgSrc.includes("const vb0 = (svg.getAttribute('viewBox')"), '缺 viewBox 原点解析 vb0');
  assert.ok(dlgSrc.includes('let vx = isFinite(vb0[0])'), '缺 vx 解析');
  assert.ok(dlgSrc.includes('let vy = isFinite(vb0[1])'), '缺 vy 解析');
  // offs.size 块以 } 结束后紧跟独立 growToFit() 调用（无条件）
  const cond = dlgSrc.match(/if \(offs\.size\) \{[\s\S]*?\n    \}\n    growToFit\(\);/);
  assert.ok(cond, '未找到「if (offs.size) {...} 之后无条件 growToFit()」接线');
  // 旧的条件扩张（cgBounds 直改 viewBox）应已移除
  assert.ok(!/const vb = cgBounds\(boxes, nw, nh, 40\);/.test(dlgSrc),
    'mount 内旧 cgBounds 条件扩张块应已被 growToFit 取代');
});

test('守卫：growToFit 内调用 setSize(zoom) 同步 CSS 尺寸', () => {
  const m3 = dlgSrc.match(/const growToFit = \(\) => \{[\s\S]*?\n    \};/);
  assert.ok(m3, '找不到 growToFit 定义');
  assert.ok(m3[0].includes('setSize(zoom)'), 'growToFit 应调用 setSize(zoom)');
  assert.ok(m3[0].includes("svg.setAttribute('viewBox'"), 'growToFit 应重写 viewBox');
  assert.ok(m3[0].includes('cgGrow(vx, vy, nw, nh, boxes, 40)'), 'growToFit 应调用 cgGrow(...,40)');
});
