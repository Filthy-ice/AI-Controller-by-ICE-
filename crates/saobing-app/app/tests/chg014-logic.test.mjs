// CHG-014 脱敏单测：从 app.js 的 BEGIN/END-CHG014-LOGIC 标记块提取自动保存纯逻辑跑断言。
// 跑法：node --test crates/saobing-app/app/tests/chg014-logic.test.mjs
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import path from 'node:path';

const here = path.dirname(fileURLToPath(import.meta.url));
const src = readFileSync(path.join(here, '..', 'app.js'), 'utf8');
const m = src.match(/\/\/ BEGIN-CHG014-LOGIC[\s\S]*?\/\/ END-CHG014-LOGIC/);
assert.ok(m, 'app.js 里找不到 CHG014 纯逻辑标记块');
const { castShouldSave, castAutoSaveDecision, castAutoSaveAfterSave } = new Function(
  m[0] + '\nreturn { castShouldSave, castAutoSaveDecision, castAutoSaveAfterSave };',
)();

const clean = { castFile: '测试书甲/.人物/人物.json', castDirty: false, castPeopleDirty: false, castEdgesDirty: false, castFacDirty: false, castFacNoteDirty: false, itemsDirty: false, castItemsNoteDirty: false };

test('置脏聚合：全干净不保存；没建表不保存', () => {
  assert.equal(castShouldSave(clean), false);
  assert.equal(castShouldSave({ ...clean, castFile: '' }), false); // 未建表时任何脏旗都不落盘
});

test('置脏聚合：七个脏旗任一为真即该保存', () => {
  for (const k of ['castDirty', 'castPeopleDirty', 'castEdgesDirty', 'castFacDirty', 'castFacNoteDirty', 'itemsDirty', 'castItemsNoteDirty']) {
    assert.equal(castShouldSave({ ...clean, [k]: true }), true, `${k} 应触发保存`);
  }
});

test('调度决策：保存中置 again；已有定时器不重复排；空闲才排', () => {
  assert.equal(castAutoSaveDecision({ saving: true, timer: false }), 'again');
  assert.equal(castAutoSaveDecision({ saving: true, timer: true }), 'again'); // 保存中优先置 again
  assert.equal(castAutoSaveDecision({ saving: false, timer: true }), 'noop'); // 窗口内连续置脏只排一次
  assert.equal(castAutoSaveDecision({ saving: false, timer: false }), 'schedule');
});

test('保存收尾：again 为真再排一轮，否则回空闲', () => {
  assert.equal(castAutoSaveAfterSave(true), 'schedule'); // 保存中再改动 → 完成后再排一轮
  assert.equal(castAutoSaveAfterSave(false), 'idle');
});
