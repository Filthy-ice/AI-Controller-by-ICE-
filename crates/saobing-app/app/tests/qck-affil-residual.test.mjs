// QCK-322 脱敏源码守卫：saveCast 成功后回填人物归属内存，弹框不再残留已删势力。
// 断言全为 app.js 源码机械核验（沿用 qck315..321 口径），夹具零真实书名人名（人物甲/乙、势力甲/乙、测试书甲）。
// 本票后端/RPC/数据文件/dialog.js 零改动；不回填 castFactions/castFedges/选中态，另设不回归锚。
// 跑法：cd crates/saobing-app/app && node --test tests/*.test.mjs
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import path from 'node:path';

const here = path.dirname(fileURLToPath(import.meta.url));
const appSrc = readFileSync(path.join(here, '..', 'app.js'), 'utf8');

// 夹具字面量（仅用于「源码不得硬编码名字」反证，不喂任何真实数据）
const FIXTURES = ['人物甲', '人物乙', '势力甲', '势力乙', '测试书甲'];

const fnMatch = appSrc.match(/async function saveCast\([\s\S]*?\n\}/);
assert.ok(fnMatch, 'saveCast 函数缺失');
const saveCastSrc = fnMatch[0];
const facIdx = saveCastSrc.indexOf('if (args.fac) {');
// 回填块精确界定：起于 if (args.fac) {，止于其 10 空格缩进闭括号（内层 for 为 12 空格不误配）
const facBlockMatch = facIdx >= 0 ? saveCastSrc.slice(facIdx).match(/^if \(args\.fac\) \{[\s\S]*?\n {10}\}/) : null;
const backfillBlock = facBlockMatch ? facBlockMatch[0] : '';

test('QCK-322 REQ-001：saveCast 成功路径 vr.ok 块状化，args.fac 分支回填三全局量（读 vr.affil_derived/affil_events/faction_warnings）', () => {
  assert.ok(/if \(vr\.ok\) \{/.test(saveCastSrc), 'vr.ok 未块状化（仍是单行）');
  assert.ok(facIdx > 0, '成功路径缺 if (args.fac) 回填分支');
  assert.ok(backfillBlock, '回填块闭括号锚定失败');
  assert.ok(backfillBlock.includes('castFacDerived = vr.affil_derived || {};'), 'castFacDerived 未从 vr.affil_derived 回填');
  assert.ok(backfillBlock.includes('castFacEvents = vr.affil_events || {};'), 'castFacEvents 未从 vr.affil_events 回填');
  assert.ok(backfillBlock.includes('castFacWarnings = vr.faction_warnings || [];'), 'castFacWarnings 未从 vr.faction_warnings 回填');
});

test('QCK-322 REQ-001：遍历 castPeople 按 trim 名从 vr.affil_events[nm] 重置 p.affil（Array.isArray 守卫＋浅拷贝）', () => {
  assert.ok(backfillBlock.includes('for (const p of castPeople) {'), '回填分支缺 castPeople 遍历');
  assert.ok(backfillBlock.includes("const nm = (p.name || '').trim();"), '缺 trim 名取值');
  assert.ok(backfillBlock.includes('const evs = (vr.affil_events && Array.isArray(vr.affil_events[nm])) ? vr.affil_events[nm] : [];'), '缺 Array.isArray 守卫式取 vr.affil_events[nm]');
  assert.ok(backfillBlock.includes('p.affil = evs.map((x) => x);'), '缺 p.affil 浅拷贝重置');
});

test('QCK-322 REQ-001：回填分支内调用 renderCastEditors() 刷新归属格', () => {
  assert.ok(backfillBlock.includes('renderCastEditors();'), '回填后缺 renderCastEditors()');
});

test('QCK-322 不回归锚①：applyItemsBlock(vr, false) 仍在位且先于 args.fac 回填；filter 保留/还原与 renderItemsEditors 次序不变', () => {
  const itemsIdx = saveCastSrc.indexOf('applyItemsBlock(vr, false);');
  assert.ok(itemsIdx > 0, '物品回填 applyItemsBlock(vr, false) 被误删');
  assert.ok(itemsIdx < facIdx, '物品回填须先于归属回填分支');
  const keepIdx = saveCastSrc.indexOf('const keepFilter = itemsBagFilter;');
  const restoreIdx = saveCastSrc.indexOf('itemsBagFilter = keepFilter;');
  const renderIdx = saveCastSrc.indexOf('renderItemsEditors();');
  assert.ok(0 < keepIdx && keepIdx < restoreIdx && restoreIdx < renderIdx, 'itemsBagFilter 保留/还原与 renderItemsEditors 次序被改动');
  assert.equal((saveCastSrc.match(/await call\('cast_view'/g) || []).length, 1, 'cast_view 重取次数应仍为一次');
});

test('QCK-322 不回归锚②：回填块不触碰 castFactions/castFedges/选中态、无新增 RPC 调用、无硬编码夹具名', () => {
  for (const bad of ['castFactions =', 'castFedges =', 'castSelF =', 'castSelFE =']) {
    assert.ok(!backfillBlock.includes(bad), '回填块不应改 ' + bad.replace(' =', '') + '（选中/展开态保留）');
  }
  assert.ok(!backfillBlock.includes('call('), '回填分支不应新增 RPC 调用');
  assert.ok(!backfillBlock.match(/'[^']*[\u4e00-\u9fff][^']*'/), '回填块不应硬编码中文名字面量（须名字无关）');
  for (const fx of FIXTURES) {
    assert.ok(!backfillBlock.includes(fx), '回填块不应出现夹具字面量：' + fx);
  }
});

test('QCK-322 不回归锚③：fdel 本地过滤与 openAffilModal 读 p.affil 口径零改动（本票只补内存回填）', () => {
  const fdel = appSrc.match(/else if \(act === 'fdel'\) \{[\s\S]*?\n  \} else if \(act === 'feadd'\)/);
  assert.ok(fdel, 'fdel 分支锚定失败');
  assert.ok(fdel[0].includes('const cascadeOn = !!(fmt.del_people || fmt.del_items);'), 'fdel 级联开关口径被误改');
  assert.ok(fdel[0].includes('castFactions = castFactions.filter((_, i) => !castSelF.has(i));'), 'fdel 本地过滤势力行口径被误改');
  assert.ok(!/\.affil\s*=/.test(fdel[0]), 'fdel 不应出现对人物 .affil 的直接写（级联清理留 core 保存侧＋本票 saveCast 回填）');
  const modal = appSrc.match(/async function openAffilModal\([\s\S]*?\n\}/);
  assert.ok(modal && modal[0].includes('const evs = p.affil || [];'), 'openAffilModal 读 p.affil 口径被误改');
});
