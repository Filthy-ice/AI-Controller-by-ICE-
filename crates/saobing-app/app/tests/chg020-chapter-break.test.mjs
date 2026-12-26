// CHG-020 脱敏单测：从 app.js 的 BEGIN/END-CHG020-LOGIC 标记块提取章节拆解合并纯函数 nvChapterBreak，
// 断言两级数据源口径；另加前端源码守卫（表头 7 列 / 空表 colspan）。
// 跑法：cd crates/saobing-app/app && node --test tests/*.test.mjs
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import path from 'node:path';

const here = path.dirname(fileURLToPath(import.meta.url));
const appSrc = readFileSync(path.join(here, '..', 'app.js'), 'utf8');
const htmlSrc = readFileSync(path.join(here, '..', 'index.html'), 'utf8');

const m = appSrc.match(/\/\/ BEGIN-CHG020-LOGIC[\s\S]*?\/\/ END-CHG020-LOGIC/);
assert.ok(m, 'app.js 里找不到 CHG020 纯逻辑标记块');
const { nvChapterBreak } = new Function(m[0] + '\nreturn { nvChapterBreak };')();

test('有已写计划任务行优先取任务行（即便分镜摘要同章也有数据）', () => {
  const wr = [{ no: 1, task: true, events: ['甲进屋'], mood: '1.甲：平→紧', hook: '钩子甲' }];
  const sb = [{ no: 1, events: ['摘要事件'], mood: '1.摘要', hook: '摘要钩子' }];
  const br = nvChapterBreak(1, wr, sb);
  assert.deepEqual(br.events, ['甲进屋']);
  assert.equal(br.mood, '1.甲：平→紧');
  assert.equal(br.hook, '钩子甲');
});

test('无任务行取分镜摘要兜底', () => {
  const sb = [{ no: 2, events: ['乙出门'], mood: '2.乙：怒→释', hook: '钩子乙' }];
  const br = nvChapterBreak(2, [], sb);
  assert.deepEqual(br.events, ['乙出门']);
  assert.equal(br.hook, '钩子乙');
});

test('两者皆无返回 null（前端渲染居中破折号）', () => {
  assert.equal(nvChapterBreak(3, [{ no: 1, task: true, events: ['x'] }], []), null);
  assert.equal(nvChapterBreak(9, null, undefined), null);
});

test('task=false 且事件/情绪/钩子全空的计划行不挡分镜兜底', () => {
  const wr = [{ no: 4, task: false, events: [], mood: '', hook: '' }];
  const sb = [{ no: 4, events: ['丁过桥'], mood: '4.丁：疑→明', hook: '钩子丁' }];
  const br = nvChapterBreak(4, wr, sb);
  assert.deepEqual(br.events, ['丁过桥']);
  assert.equal(br.mood, '4.丁：疑→明');
});

test('源码守卫：index.html 已写章节表头 7 列且保留字数', () => {
  const row = htmlSrc.match(/<table id="nv-chapters"><thead><tr>([\s\S]*?)<\/tr><\/thead>/);
  assert.ok(row, 'index.html 找不到 nv-chapters 表头');
  const ths = row[1].match(/<th[^>]*>([^<]*)<\/th>/g) || [];
  assert.equal(ths.length, 7, `表头应 7 列，实际 ${ths.length}`);
  assert.ok(row[1].includes('字数'), '字数列不许丢');
  for (const name of ['章号', '章节', '事件', '情绪', '钩子', '写入时间']) {
    assert.ok(row[1].includes(name), `表头缺列：${name}`);
  }
});

test('源码守卫：app.js 章节表渲染含 colspan="7" 与分镜缓存失效三处', () => {
  assert.ok(appSrc.includes('class="empty">还没有章节</td></tr>'), '空表行必须在');
  const empty = appSrc.match(/<tr><td colspan="7" class="empty">还没有章节<\/td><\/tr>/);
  assert.ok(empty, '章节表空态必须 colspan="7"');
  const inv = appSrc.match(/invalidateNvSbSum\(\);/g) || [];
  assert.equal(inv.length, 2, '失效点两处调用（busy→idle 与 sbrecalc）＋定义一处不计');
  assert.ok(/if \(prevBusy && !js\.busy\) \{\s*\n\s*invalidateNvSbSum\(\);/.test(appSrc), '作业落定必须失效');
  assert.ok(/sbrecalc[\s\S]*?invalidateNvSbSum\(\)/.test(appSrc), '重算分镜必须失效');
});
