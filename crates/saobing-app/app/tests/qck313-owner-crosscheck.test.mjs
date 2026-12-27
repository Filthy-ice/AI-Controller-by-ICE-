// QCK-313 脱敏源码守卫：前端保存预检（itemOwnerPrecheck）存在且在 saveCast 发 cast_save 请求之前、
// 错配时阻断（return false 保留脏旗）；cast_view 对账键入内存（items_owner_recheck）；
// 物品说明区显示「归属对账」。断言全为源码文本级，夹具不涉真实书名/人名。
// 跑法：cd crates/saobing-app/app && node --test tests/*.test.mjs
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import path from 'node:path';

const here = path.dirname(fileURLToPath(import.meta.url));
const appSrc = readFileSync(path.join(here, '..', 'app.js'), 'utf8');

test('G-QCK313-预检函数存在且双表机械成员判定', () => {
  assert.match(appSrc, /function itemOwnerPrecheck\(\)/, '缺 itemOwnerPrecheck 预检函数');
  assert.match(appSrc, /personCanonMap\(castPeople\)/, '预检未查人物表（含别称）');
  assert.match(appSrc, /facCanonMap\(\)/, '预检未查势力表（含别称）');
  assert.match(appSrc, /it\.ownerType/, '预检按 ownerType 分流');
  assert.match(appSrc, /第\$\{i \+ 1\}行/, '阻断信息须指明行号');
});

test('G-QCK313-saveCast 预检在请求前且错配阻断', () => {
  const i = appSrc.indexOf('async function saveCast');
  assert.ok(i > 0, '找不到 saveCast');
  const body = appSrc.slice(i, appSrc.indexOf('\nasync function', i + 1) > i ? appSrc.indexOf('\nasync function', i + 1) : undefined);
  const pre = body.indexOf('itemOwnerPrecheck()');
  const call = body.indexOf("call('cast_save'");
  assert.ok(pre > 0 && call > 0, 'saveCast 里预检调用或 cast_save 请求缺失');
  assert.ok(pre < call, '预检必须在发 cast_save 请求之前');
  const seg = body.slice(pre, call);
  assert.match(seg, /return false;/, '错配须阻断本次保存（return false）');
  assert.match(seg, /toast\(/, '阻断须 toast 指明');
});

test('G-QCK313-装载对账键入内存且说明区可见', () => {
  assert.match(appSrc, /r\.items_owner_recheck/, 'applyItemsBlock 未接对账键');
  assert.match(appSrc, /castItemsOwnerRecheck\.length/, '说明区未按对账数显示');
  assert.match(appSrc, /归属对账/, '说明区缺「归属对账」文案');
  assert.match(appSrc, /保存时会自动置空/, '文案须说明保存时自动置空');
});
