// QCK-319 脱敏源码守卫：名栏改 Office 冻结首列观感（表头格/同色/整泳道行框，两图）＋维度表默认 5 行内滚。
// 断言全为 app.js/style.css 源码机械核验（沿用 qck315/316/317 口径），夹具零真实书名人名。
// 跑法：cd crates/saobing-app/app && node --test tests/*.test.mjs
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import path from 'node:path';

const here = path.dirname(fileURLToPath(import.meta.url));
const appSrc = readFileSync(path.join(here, '..', 'app.js'), 'utf8');
const cssSrc = readFileSync(path.join(here, '..', 'style.css'), 'utf8');

test('QCK-319 REQ-001：两地图容器底色改不透明 --map-rail 实底（消色缝）', () => {
  for (const id of ['#em-graph', '#pw-graph']) {
    const rule = cssSrc.match(new RegExp('^' + id + ' \\{[^}]*\\}', 'm'));
    assert.ok(rule, id + ' 容器规则缺失');
    assert.ok(/background: var\(--map-rail\)/.test(rule[0]), id + ' 底色未改 --map-rail');
    assert.ok(!/var\(--panel\)/.test(rule[0]), id + ' 仍残留 var(--panel) 半透明底色');
  }
});

test('QCK-319 REQ-002：两图 rail 含 rail-head「人物」表头格且 CSS 框线口径与 axis 重合', () => {
  for (const k of ['pw', 'em']) {
    assert.ok(appSrc.includes(`<div class="${k}-rail-mask" style="height:\${L.H}px"></div><div class="${k}-rail-head">人物</div>\${rail}`), k + ' rail 缺表头格或 DOM 序不符（遮罩→表头→人名）');
  }
  const rule = cssSrc.match(/#pw-graph \.pw-rail-head, #em-graph \.em-rail-head \{[^}]*\}/);
  assert.ok(rule, 'rail-head CSS 规则缺失');
  assert.ok(/height: 27px/.test(rule[0]), '表头格缺 height:27px（27-2=25→框线占 25-27 与 axis y=26 重合）');
  assert.ok(/border-bottom: 2px solid var\(--line\)/.test(rule[0]), '表头格缺 2px --line 下框线');
  assert.ok(/box-sizing: border-box/.test(rule[0]) && /background: var\(--map-rail\)/.test(rule[0]), '表头格缺 border-box/--map-rail 实底');
  assert.ok(/align-items: flex-end/.test(rule[0]) && /padding-bottom: 5px/.test(rule[0]), '表头格文字底对齐口径缺失');
  assert.ok(/pointer-events: none/.test(rule[0]), '表头格应透鼠标（继承 rail 口径自设 none）');
});

test('QCK-319 REQ-003：人名格改整泳道单元格（data-top/data-rowh＋行框连续＋flex 居中），旧中心定位口径移除', () => {
  assert.ok(appSrc.includes('<div class="em-lane-name" data-top="${n.top}" data-rowh="${L.rowGap - 14}" style="top:${n.top}px;height:${L.rowGap - 14}px;width:${L.left}px"'), 'em 人名格未改整泳道几何');
  assert.ok(appSrc.includes('<div class="pw-lane-name" data-top="${top}" data-rowh="${L.rowGap - 14}" style="top:${top}px;height:${L.rowGap - 14}px;width:${L.left}px"'), 'pw 人名格未改整泳道几何');
  assert.ok(!appSrc.includes('data-y="'), '人名格旧 data-y 口径残留');
  const rule = cssSrc.match(/#pw-graph \.pw-lane-name, #em-graph \.em-lane-name \{[^}]*\}/);
  assert.ok(rule, '人名条 CSS 规则缺失');
  assert.ok(/border-bottom: 1px solid var\(--line-soft\)/.test(rule[0]), '人名格缺 1px --line-soft 下框线（与 rowsep 连续）');
  assert.ok(/box-sizing: border-box/.test(rule[0]) && /display: flex/.test(rule[0]) && /align-items: center/.test(rule[0]), '人名格缺 border-box/flex 居中口径');
  assert.ok(/padding: 0 8px 14px 8px/.test(rule[0]), '人名格缺 0 8px 14px 8px 内边距（文字中心≈卡片中线）');
  assert.ok(!/line-height: 16px/.test(rule[0]), '旧 line-height:16 定位口径未移除');
  assert.ok(/background: var\(--map-rail\)/.test(rule[0]) && /text-overflow: ellipsis/.test(rule[0]) && /pointer-events: auto/.test(rule[0]), '底色/省略号/可点口径被误改');
});

test('QCK-319 REQ-004：两 zoom 同步表头格与人名格几何，mask.style.height 全仓计数仍恰 2', () => {
  const pw = appSrc.match(/function applyPwZoom\(\) \{[\s\S]*?\n\}/);
  const em = appSrc.match(/function applyEmZoom\(\) \{[\s\S]*?\n\}/);
  assert.ok(pw && em, 'zoom 函数缺失');
  for (const [src, k] of [[em[0], 'em'], [pw[0], 'pw']]) {
    assert.ok(new RegExp("querySelector\\('\\." + k + "-rail-head'\\)").test(src), k + ' zoom 未接表头格');
    assert.ok(/head\.style\.height = Math\.round\(27 \* z\)/.test(src), k + ' 表头格高度未随缩放');
    assert.ok(/head\.style\.borderBottomWidth = Math\.max\(1, Math\.round\(2 \* z\)\)/.test(src), k + ' 表头格框线未按 z 取整');
    assert.ok(/head\.style\.paddingBottom = Math\.round\(5 \* z\)/.test(src), k + ' 表头格底衬未随缩放');
    assert.ok(/el\.style\.top = Math\.round\(Number\(el\.dataset\.top \|\| 0\) \* z\)/.test(src), k + ' 人名格 top 未按 data-top×z');
    assert.ok(/el\.style\.height = Math\.round\(Number\(el\.dataset\.rowh \|\| 0\) \* z\)/.test(src), k + ' 人名格 height 未按 data-rowh×z');
    assert.ok(/el\.style\.width = Math\.round\(Number\(stage\.dataset\.gutter \|\| 0\) \* z\)/.test(src), k + ' 人名格 width 未按 gutter×z');
    assert.ok(/el\.style\.borderBottomWidth = Math\.max\(1, Math\.round\(1 \* z\)\)/.test(src), k + ' 人名格框线未按 z 取整');
    assert.ok(/el\.style\.paddingBottom = Math\.round\(14 \* z\)/.test(src), k + ' 人名格底衬未随缩放');
    assert.ok(!/el\.dataset\.y/.test(src), k + ' zoom 旧 data-y 口径残留');
  }
  assert.equal((appSrc.match(/mask\.style\.height/g) || []).length, 2, 'mask.style.height 赋值不再恰 2 处（qck317 计数守卫）');
  assert.equal((appSrc.match(/rail\.style\.height/g) || []).length, 0, 'rail height 重设接线出现（qck315 守卫）');
});

test('QCK-319 REQ-005：维度表默认 5 行机械测量＋thead sticky 实底规则', () => {
  const fn = appSrc.slice(appSrc.indexOf('function renderPowerDimsTable'), appSrc.indexOf('function renderPowerChangeTable'));
  assert.ok(/closest\('\.table-wrap'\)/.test(fn), '缺 wrapper=tb.closest(\'.table-wrap\') 接线');
  assert.ok(/trs\.length <= 5 \? 'none'/.test(fn), '缺 ≤5 行回落 none 口径');
  assert.ok(/thead\.offsetHeight : 0\) \+ 5 \* \(firstRow \? firstRow\.offsetHeight : 0\)/.test(fn), '缺 表头高＋5×首行高 机械测量');
  const rule = cssSrc.match(/#nv-detail \.table-wrap\.pw-cap thead th \{[^}]*\}/);
  assert.ok(rule, 'thead sticky 规则缺失');
  assert.ok(/position: sticky/.test(rule[0]) && /top: 0/.test(rule[0]) && /z-index: 3/.test(rule[0]), 'thead 钉住口径不全');
  assert.ok(/background: var\(--map-rail\)/.test(rule[0]), 'thead 缺实底防透字（QCK-316 同类陷阱）');
});

test('QCK-319 REQ-006：既有口径不回归（rail 零高度、遮罩 inline 高、40vh 限幅、轴/分隔线、em-cap 不动）', () => {
  assert.equal((appSrc.match(/lane-rail" style="width:\$\{L\.left\}px;height:0"/g) || []).length, 2, 'rail 零高度模板被改动');
  assert.equal((appSrc.match(/class="(?:pw|em)-rail-mask" style="height:\$\{L\.H\}px"/g) || []).length, 2, '遮罩 inline height:${L.H}px 子层缺失');
  const railRule = cssSrc.match(/#pw-graph \.pw-lane-rail, #em-graph \.em-lane-rail \{[^}]*\}/);
  assert.ok(railRule && /position: sticky/.test(railRule[0]) && /left: 0/.test(railRule[0]) && !/top:/.test(railRule[0]), '名栏 sticky 钉住口径被误改');
  const cap = cssSrc.match(/#nv-detail \.table-wrap\.pw-cap, #nv-detail \.table-wrap\.tall\.em-cap \{[^}]*\}/);
  assert.ok(cap && /flex: 0 0 auto/.test(cap[0]) && /max-height: 40vh/.test(cap[0]), '表容器禁压缩/40vh 限幅口径被误改');
  assert.ok(!/em-cap thead/.test(cssSrc), 'em-cap 不在本票范围（用户只点维度表）');
  assert.ok(appSrc.includes('x1="${L.left}" y1="26" x2="${axisEnd}" y2="26" class="pw-axis"'), 'pw 轴线口径被误改');
  assert.ok(appSrc.includes('x1="${L.left}" y1="26" x2="${axisEnd}" y2="26" class="em-axis"'), 'em 轴线口径被误改');
  assert.ok(/class="pw-rowsep"/.test(appSrc) && /class="em-rowsep"/.test(appSrc), '行隔离分隔线缺失');
});
