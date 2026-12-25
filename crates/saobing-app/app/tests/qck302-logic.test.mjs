// QCK-302 脱敏单测：从 app.js 的 BEGIN/END-QCK302-LOGIC 标记块提取纯逻辑（串书守卫）跑断言。
// 跑法：node --test crates/saobing-app/app/tests/
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import path from 'node:path';

const here = path.dirname(fileURLToPath(import.meta.url));
const src = readFileSync(path.join(here, '..', 'app.js'), 'utf8');
const m = src.match(/\/\/ BEGIN-QCK302-LOGIC[\s\S]*?\/\/ END-QCK302-LOGIC/);
assert.ok(m, 'app.js 里找不到 QCK302 纯逻辑标记块');
const { needCastReload } = new Function(m[0] + '\nreturn { needCastReload };')();

test('同书有表：内存可直接渲染，不需重载', () => {
  assert.equal(needCastReload('/书/测试书甲.cast', '测试书甲', '测试书甲'), false);
});

test('异书：内存属于别书，fac/items 入口必须重载', () => {
  assert.equal(needCastReload('/书/测试书乙.cast', '测试书乙', '测试书甲'), true);
  assert.equal(needCastReload('/书/测试书乙.cast', '测试书乙', ''), true); // 未开书
});

test('无表：castFile 空一律重载', () => {
  assert.equal(needCastReload('', '', '测试书甲'), true);
  assert.equal(needCastReload('', '测试书甲', '测试书甲'), true); // 表被清但归属残留也重载
});
