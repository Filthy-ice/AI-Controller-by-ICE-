// QCK-317 脱敏源码守卫：名栏遮罩改不透明语义色 --map-rail＋地图容器左右贴边消缝。
// 断言全为 app.js/style.css 源码机械核验（沿用 qck316-rail-mask.test.mjs 口径），夹具零真实书名人名。
// 跑法：cd crates/saobing-app/app && node --test tests/*.test.mjs
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import path from 'node:path';

const here = path.dirname(fileURLToPath(import.meta.url));
const appSrc = readFileSync(path.join(here, '..', 'app.js'), 'utf8');
const cssSrc = readFileSync(path.join(here, '..', 'style.css'), 'utf8');

test('QCK-317 REQ-001：:root 与浅色根各含不透明 --map-rail 语义色', () => {
  const root = cssSrc.match(/^:root \{[\s\S]*?\}/m);
  assert.ok(root, ':root 块缺失');
  assert.ok(/--map-rail: #0e1728;/.test(root[0]), ':root 缺暗色不透明 --map-rail: #0e1728');
  const light = cssSrc.match(/html\[data-theme="light"\] \{[\s\S]*?\}/);
  assert.ok(light, '浅色根块缺失');
  assert.ok(/--map-rail: #ffffff;/.test(light[0]), '浅色根缺不透明 --map-rail: #ffffff');
});

test('QCK-317 REQ-002：遮罩与人名条两规则换挂 var(--map-rail) 不再借半透明 --panel', () => {
  const mask = cssSrc.match(/#pw-graph \.pw-rail-mask, #em-graph \.em-rail-mask \{[^}]*\}/);
  assert.ok(mask, '遮罩 CSS 规则缺失');
  assert.ok(/background: var\(--map-rail\)/.test(mask[0]), '遮罩底色未改 --map-rail');
  assert.ok(!/var\(--panel\)/.test(mask[0]), '遮罩仍残留 var(--panel) 半透明');
  const name = cssSrc.match(/#pw-graph \.pw-lane-name, #em-graph \.em-lane-name \{[^}]*\}/);
  assert.ok(name, '人名条 CSS 规则缺失');
  assert.ok(/background: var\(--map-rail\)/.test(name[0]), '人名条底色未改 --map-rail');
  assert.ok(!/var\(--panel\)/.test(name[0]), '人名条仍残留 var(--panel) 半透明');
});

test('QCK-317 REQ-003：#pw-graph/#em-graph 容器左右贴边（padding: 8px 0）', () => {
  for (const id of ['#pw-graph', '#em-graph']) {
    const rule = cssSrc.match(new RegExp('^' + id + ' \\{[^}]*\\}', 'm'));
    assert.ok(rule, id + ' 容器规则缺失');
    assert.ok(/padding: 8px 0;/.test(rule[0]), id + ' 未改 padding: 8px 0');
    assert.ok(!/padding: 8px 10px/.test(rule[0]), id + ' 仍残留左右 10px 内边距');
    assert.ok(/overflow: auto/.test(rule[0]), id + ' overflow 口径被误改');
    assert.ok(/flex: 1 1 auto/.test(rule[0]), id + ' 弹性链口径被误改');
  }
});

test('QCK-317 REQ-004：QCK-315/316 口径不回归（rail 零高度、sticky 无 top、遮罩 inline 高度与 zoom 同步、表容器禁压缩）', () => {
  assert.equal((appSrc.match(/lane-rail" style="width:\$\{L\.left\}px;height:0"/g) || []).length, 2, 'rail 零高度模板被改动');
  assert.equal((appSrc.match(/class="(?:pw|em)-rail-mask" style="height:\$\{L\.H\}px"/g) || []).length, 2, '遮罩 inline height:${L.H}px 子层缺失');
  const railRule = cssSrc.match(/#pw-graph \.pw-lane-rail, #em-graph \.em-lane-rail \{[^}]*\}/);
  assert.ok(railRule && /position: sticky/.test(railRule[0]) && /left: 0/.test(railRule[0]) && !/top:/.test(railRule[0]), '名栏 sticky 钉住口径被误改');
  assert.equal((appSrc.match(/mask\.style\.height/g) || []).length, 2, '存在 zoom 之外的遮罩 height 重设');
  const cap = cssSrc.match(/#nv-detail \.table-wrap\.pw-cap, #nv-detail \.table-wrap\.tall\.em-cap \{[^}]*\}/);
  assert.ok(cap && /flex: 0 0 auto/.test(cap[0]) && /max-height: 40vh/.test(cap[0]), '表容器禁压缩/40vh 限幅口径被误改');
});
