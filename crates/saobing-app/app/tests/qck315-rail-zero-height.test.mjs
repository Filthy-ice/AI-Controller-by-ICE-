// QCK-315 脱敏源码守卫：地图名栏零高度 sticky 修脱节＋维度/情感表容器禁压缩。
// 断言全为 app.js/style.css 源码机械核验（沿用 chg032-map-enhance.test.mjs 口径），夹具零真实书名人名。
// 跑法：cd crates/saobing-app/app && node --test tests/*.test.mjs
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import path from 'node:path';

const here = path.dirname(fileURLToPath(import.meta.url));
const appSrc = readFileSync(path.join(here, '..', 'app.js'), 'utf8');
const cssSrc = readFileSync(path.join(here, '..', 'style.css'), 'utf8');

test('QCK-315 REQ-001：pw/em 两处 rail 模板零高度（width 保留、height:0），stage 整幅高不动', () => {
  assert.ok(appSrc.includes('<div class="pw-lane-rail" style="width:${L.left}px;height:0">'), '实力图 rail 未零高度化');
  assert.ok(appSrc.includes('<div class="em-lane-rail" style="width:${L.left}px;height:0">'), '情感图 rail 未零高度化');
  assert.ok(!appSrc.includes('lane-rail" style="width:${L.left}px;height:${L.H}px'), 'rail 仍有整幅 inline 高度残留');
  assert.ok(appSrc.includes('id="pw-graph-stage" data-gutter="${L.left}" style="width:${L.W}px;height:${L.H}px"'), 'pw stage 整幅高被误改');
  assert.ok(appSrc.includes('id="em-graph-stage" data-gutter="${L.left}" style="width:${L.W}px;height:${L.H}px"'), 'em stage 整幅高被误改');
  // zoom 同步只写 rail 栏宽与人名 top/width，不重设 rail height
  assert.equal((appSrc.match(/rail\.style\.height/g) || []).length, 0, '存在重设 rail height 的接线');
});

test('QCK-315 REQ-001：名栏 sticky 规则保留 left 钉住、去 top 钉顶', () => {
  const rule = cssSrc.match(/#pw-graph \.pw-lane-rail, #em-graph \.em-lane-rail \{[^}]*\}/);
  assert.ok(rule, '名栏 sticky 规则缺失');
  assert.ok(/position: sticky/.test(rule[0]) && /left: 0/.test(rule[0]), '名栏缺 sticky left 钉住');
  assert.ok(!/top:/.test(rule[0]), '名栏仍带 top 钉顶（竖滚脱节根因）');
  assert.ok(/z-index: 2/.test(rule[0]) && /pointer-events: none/.test(rule[0]), '名栏层级/透传口径被误改');
});

test('QCK-315 REQ-002：pw/em 轴线 x1 归位 gutter，无 L.left - 10 残线', () => {
  assert.ok(appSrc.includes('x1="${L.left}" y1="26" x2="${axisEnd}" y2="26" class="pw-axis"'), 'pw 轴线 x1 未归位');
  assert.ok(appSrc.includes('x1="${L.left}" y1="26" x2="${axisEnd}" y2="26" class="em-axis"'), 'em 轴线 x1 未归位');
  assert.ok(!appSrc.includes('L.left - 10'), 'app.js 仍有 L.left - 10 残留');
});

test('QCK-315 REQ-003：维度/情感表容器禁压缩（flex 0 0 auto）且 40vh 限幅保留', () => {
  const cap = cssSrc.match(/#nv-detail \.table-wrap\.pw-cap, #nv-detail \.table-wrap\.tall\.em-cap \{[^}]*\}/);
  assert.ok(cap, '表容器限幅规则缺失');
  assert.ok(/flex: 0 0 auto/.test(cap[0]), '表容器缺 flex-shrink 保护（小窗被压半行根因）');
  assert.ok(/min-height: 0/.test(cap[0]), '表容器缺 min-height:0');
  assert.ok(/max-height: 40vh/.test(cap[0]) && /overflow: auto/.test(cap[0]), '40vh 内滚口径被误改');
  // 压缩量让给地图：地图容器弹性链不动
  assert.ok(/#pw-graph \{ flex: 1 1 auto[^}]*min-height: 0/.test(cssSrc), 'pw 地图区吸收压缩链被误改');
  assert.ok(/#em-graph \{ flex: 1 1 auto[^}]*min-height: 0/.test(cssSrc), 'em 地图区吸收压缩链被误改');
});
