// CHG-015 脱敏单测：从 app.js 的 BEGIN/END-CHG015-LOGIC 标记块提取纯逻辑
// （归属格按钮条件真值表＋势力关系行展开切换/行删除重排）跑断言。
// 跑法：cd crates/saobing-app/app && node --test tests/*.test.mjs
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import path from 'node:path';

const here = path.dirname(fileURLToPath(import.meta.url));
const src = readFileSync(path.join(here, '..', 'app.js'), 'utf8');
const m = src.match(/\/\/ BEGIN-CHG015-LOGIC[\s\S]*?\/\/ END-CHG015-LOGIC/);
assert.ok(m, 'app.js 里找不到 CHG015 纯逻辑标记块');
const { affilBtnShown, fedgeToggleExpanded, fedgeRemoveRow } = new Function(
  m[0] + '\nreturn { affilBtnShown, fedgeToggleExpanded, fedgeRemoveRow };',
)();

test('归属格按钮条件真值表：只有 facExist 为真时不显示（八组合）', () => {
  const F = (t) => (t ? '势力甲' : '');
  const rows = [
    // [affilTxt, hasEv, facExist, 期望]
    [F(0), false, false, false],
    [F(0), false, true,  false], // 收紧点：旧口径 (…||facExist) 会显示，现在不显示
    [F(0), true,  false, true],
    [F(0), true,  true,  true],
    [F(1), false, false, true],
    [F(1), false, true,  true],
    [F(1), true,  false, true],
    [F(1), true,  true,  true],
  ];
  for (const [a, e, x, want] of rows) {
    assert.equal(affilBtnShown(a, e, x), want, `affilTxt=${!!a} hasEv=${e} facExist=${x}`);
  }
});

test('归属格按钮条件：空白归属文字按假值处理', () => {
  assert.equal(affilBtnShown('   ', false, true), false); // 调用方传入前已 trim；纯函数按真值判定
  assert.equal(affilBtnShown('', false, true), false);
});

test('fedge 展开切换：加入→再点收起，不可变（原集合不动）', () => {
  const a = new Set();
  const b = fedgeToggleExpanded(a, 2);
  assert.deepEqual([...b], [2]);
  assert.deepEqual([...a], []); // 原集合不被改写
  const c = fedgeToggleExpanded(b, 2);
  assert.deepEqual([...c], []);
  const d = fedgeToggleExpanded(b, 0);
  assert.deepEqual([...d].sort(), [0, 2]); // 多行可同开
});

test('fedge 行删除：剔除该行、下标前移，选中/展开集同步', () => {
  const rows = [{ a: '势力甲' }, { a: '势力乙' }, { a: '势力丙' }, { a: '势力丁' }];
  const sel = new Set([0, 3]);
  const exp = new Set([2, 3]);
  const r = fedgeRemoveRow(rows, sel, exp, 1); // 删「势力乙」
  assert.deepEqual(r.fedges.map((x) => x.a), ['势力甲', '势力丙', '势力丁']);
  assert.deepEqual([...r.selFE].sort(), [0, 2]); // 3→2，0 不动
  assert.deepEqual([...r.expanded].sort(), [1, 2]); // 2→1，3→2
});

test('fedge 行删除：删末行不牵动前部下标', () => {
  const rows = [{ a: '势力甲' }, { a: '势力乙' }];
  const r = fedgeRemoveRow(rows, new Set([0]), new Set([0]), 1);
  assert.equal(r.fedges.length, 1);
  assert.deepEqual([...r.selFE], [0]);
  assert.deepEqual([...r.expanded], [0]);
});
