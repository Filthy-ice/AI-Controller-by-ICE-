// QCK-314 脱敏源码守卫：工坊人物表工具栏清理（文笔库入口归位＋提取图标守卫）。
// 断言 index.html 工坊 data-cast 区删净四个文笔库钮、文笔库页 data-st 钮齐、
// BTN_META 删 cast 侧四条增 st:bwho/st:bwhoall、cast:scan→ICONS.cast 映射有效、
// applyIconButtons 覆盖 data-cast、onCastAct 无残留分支、onStyleAct 接同款 style_job backfill_who。
// 跑法：cd crates/saobing-app/app && node --test tests/*.test.mjs
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import path from 'node:path';

const here = path.dirname(fileURLToPath(import.meta.url));
const appSrc = readFileSync(path.join(here, '..', 'app.js'), 'utf8');
const htmlSrc = readFileSync(path.join(here, '..', 'index.html'), 'utf8');

// 取顶层函数体（从声明到下一个行首 function/async function 之前的边界）。
function fnBody(src, name) {
  const start = src.search(new RegExp(`(?:async )?function ${name}\\(`));
  assert.ok(start >= 0, `找不到函数 ${name}`);
  const rest = src.slice(start);
  const nxt = rest.slice(1).match(/\n(?:async )?function /);
  return nxt ? rest.slice(0, nxt.index + 1) : rest;
}

// —— A 工坊人物表工具栏删文笔库钮 ——
test('QCK-314 A1 index.html 工坊 data-cast 区无 bwho/bwhoall/fitbackfill/review', () => {
  for (const dead of ['bwho', 'bwhoall', 'fitbackfill', 'review']) {
    assert.ok(!htmlSrc.includes(`data-cast="${dead}"`), `工坊区仍残留 data-cast=${dead}`);
  }
});

test('QCK-314 A2 工坊 data-cast 保留钮齐（scan/rescan/snap/snapback/revert/dir/kill）', () => {
  for (const keep of ['scan', 'rescan', 'snap', 'snapback', 'revert', 'dir', 'kill']) {
    assert.ok(htmlSrc.includes(`data-cast="${keep}"`), `工坊区缺 data-cast=${keep}`);
  }
});

// —— B 文笔库独立页入口归位 ——
test('QCK-314 B1 index.html 文笔库页含 data-st=bwho/bwhoall/review/bfit 且不重复', () => {
  for (const key of ['bwho', 'bwhoall', 'review', 'bfit']) {
    const n = (htmlSrc.match(new RegExp(`data-st="${key}"`, 'g')) || []).length;
    assert.equal(n, 1, `data-st=${key} 应恰一个，实得 ${n}`);
  }
});

test('QCK-314 B2 BTN_META st:bwho/st:bwhoall 存在且复用 bwho/bwhoall 图标键', () => {
  const meta = appSrc.match(/const BTN_META = \{[\s\S]*?\n\};/);
  assert.ok(meta, '找不到 BTN_META');
  assert.ok(/'st:bwho': \['bwho', '补在场人物（这本）', '[^']+'\]/.test(meta[0]), "缺 'st:bwho'=['bwho',…]");
  assert.ok(/'st:bwhoall': \['bwhoall', '补在场人物（全库）', '[^']+'\]/.test(meta[0]), "缺 'st:bwhoall'=['bwhoall',…]");
});

test('QCK-314 B3 BTN_META 无 cast:bwho/cast:bwhoall/cast:fitbackfill/cast:review 残留', () => {
  const meta = appSrc.match(/const BTN_META = \{[\s\S]*?\n\};/);
  for (const dead of ['cast:bwho', 'cast:bwhoall', 'cast:fitbackfill', 'cast:review']) {
    assert.ok(!meta[0].includes(`'${dead}'`), `BTN_META 残留 ${dead}`);
  }
});

// —— C cast:scan 图标守卫（防回归） ——
test('QCK-314 C1 BTN_META cast:scan→cast 且 ICONS.cast 非空含 <svg>', () => {
  const meta = appSrc.match(/const BTN_META = \{[\s\S]*?\n\};/);
  assert.ok(/'cast:scan': \['cast', /.test(meta[0]), "BTN_META['cast:scan'] 首元素须为 'cast'");
  const icons = appSrc.match(/const ICONS = \{[\s\S]*?\n\};/);
  assert.ok(icons, '找不到 ICONS');
  const cast = icons[0].match(/\n  cast: '([^']+)'/);
  assert.ok(cast, 'ICONS 缺 cast 条目');
  assert.ok(cast[1].includes('<svg'), 'ICONS.cast 必须是内联 svg');
});

test('QCK-314 C2 applyIconButtons 选择器含 button[data-cast] 且 key 循环含 cast 且启动调用在', () => {
  const fn = fnBody(appSrc, 'applyIconButtons');
  assert.ok(fn.includes('button[data-cast]'), '选择器缺 button[data-cast]');
  const keys = fn.match(/for \(const a of \[([^\]]+)\]/);
  assert.ok(keys, '找不到 key 数组');
  assert.ok(keys[1].includes("'cast'"), "key 数组缺 'cast'");
  assert.ok(/applyIconButtons\(\);/.test(appSrc), 'applyIconButtons 启动调用丢失');
});

// —— D 动作分发迁移 ——
test('QCK-314 D1 onCastAct 无 bwho/bwhoall/fitbackfill/review 分支残留', () => {
  const body = fnBody(appSrc, 'onCastAct');
  for (const dead of ["act === 'bwho'", "act === 'bwhoall'", "act === 'fitbackfill'", "act === 'review'"]) {
    assert.ok(!body.includes(dead), `onCastAct 仍含 ${dead}`);
  }
});

test('QCK-314 D2 onStyleAct 接 bwho/bwhoall 调同款 style_job backfill_who RPC', () => {
  const body = fnBody(appSrc, 'onStyleAct');
  assert.ok(body.includes("act === 'bwho'") && body.includes("act === 'bwhoall'"), 'onStyleAct 缺 bwho/bwhoall 分支');
  assert.equal((body.match(/kind: 'backfill_who'/g) || []).length, 2, 'backfill_who 调用应为两支');
  assert.ok(body.includes("args: { dry: false, book }"), 'bwho 分支缺 book 参数口径');
  assert.ok(body.includes("(castObj && castObj.book) || ''"), "bwho 书路径口径应为 '(castObj && castObj.book) || '''");
});

test('QCK-314 D3 onStyleAct bwho/bwhoall 确认框文案逐字保留＋成功后 checkStyleJob', () => {
  const body = fnBody(appSrc, 'onStyleAct');
  assert.ok(body.includes('拿文笔库自己那张表回头 grep 文笔库里这本书的段落，补上 who（纯程序匹配）。'), 'bwho 确认文案漂移');
  assert.ok(body.includes('把「这段里是谁」补上（纯程序匹配，不问模型）。'), 'bwhoall 确认文案漂移');
  assert.ok(body.includes('动的是文笔库自己那份人物表，不影响小说工坊这份。继续？'), '确认文案缺工坊隔离承诺句');
  assert.ok((body.match(/checkStyleJob\(\)/g) || []).length >= 2, '两支成功路径须接 checkStyleJob');
});

// —— E 接线与范围 ——
test('QCK-314 E1 data-st/data-cast 点击接线不变', () => {
  assert.ok(/\[data-st\][\s\S]{0,120}onStyleAct/.test(appSrc), 'data-st 未接 onStyleAct');
  assert.ok(/\[data-cast\][\s\S]{0,120}onCastAct/.test(appSrc), 'data-cast 未接 onCastAct');
});

test('QCK-314 E2 全文件无 fitbackfill 残留引用', () => {
  assert.ok(!appSrc.includes('fitbackfill'), 'app.js 仍含 fitbackfill');
  assert.ok(!htmlSrc.includes('fitbackfill'), 'index.html 仍含 fitbackfill');
});
