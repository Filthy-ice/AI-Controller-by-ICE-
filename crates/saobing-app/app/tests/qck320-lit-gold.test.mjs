// QCK-320 脱敏源码守卫：实力/情感两图「已点亮」观感改金黄全量＋已点亮节点间连线分段金黄＋hint 文案同步。
// 断言全为 app.js/style.css/index.html 源码机械核验（沿用 qck315..319 口径），夹具零真实书名人名。
// 判定逻辑（emDeriveStages/pwDeriveChanges 的 lit/current/locked derive）本票零改动，另设不回归锚。
// 跑法：cd crates/saobing-app/app && node --test tests/*.test.mjs
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import path from 'node:path';

const here = path.dirname(fileURLToPath(import.meta.url));
const appSrc = readFileSync(path.join(here, '..', 'app.js'), 'utf8');
const cssSrc = readFileSync(path.join(here, '..', 'style.css'), 'utf8');
const htmlSrc = readFileSync(path.join(here, '..', 'index.html'), 'utf8');

test('QCK-320 REQ-001：两图 lit 卡边框/标题改 --warn 金黄全量，cyan 口径移除，current 2.4 加粗保留', () => {
  for (const k of ['em', 'pw']) {
    const rect = cssSrc.match(new RegExp('^#' + k + '-graph \\.' + k + '-card\\.lit rect \\{([^}]*)\\}', 'm'));
    assert.ok(rect, k + ' .lit rect 规则缺失');
    assert.ok(/stroke: var\(--warn\)/.test(rect[1]), k + ' lit 边框未改 --warn 金黄');
    assert.ok(/stroke-width: 1\.6/.test(rect[1]), k + ' lit 边框缺 stroke-width:1.6');
    assert.ok(!/var\(--cyan/.test(rect[1]), k + ' lit 边框仍残留 cyan 口径');
    const head = cssSrc.match(new RegExp('^#' + k + '-graph \\.' + k + '-card\\.lit \\.' + k + '-card-head \\{([^}]*)\\}', 'm'));
    assert.ok(head, k + ' .lit head 规则缺失');
    assert.ok(/fill: var\(--warn\)/.test(head[1]), k + ' lit 标题未改 --warn 金黄');
    assert.ok(!/var\(--cyan/.test(head[1]), k + ' lit 标题仍残留 cyan-2 口径');
    const cur = cssSrc.match(new RegExp('^#' + k + '-graph \\.' + k + '-card\\.current rect \\{([^}]*)\\}', 'm'));
    assert.ok(cur && /stroke: var\(--warn\)/.test(cur[1]) && /stroke-width: 2\.4/.test(cur[1]), k + ' .current rect 2.4 加粗口径被误改');
    assert.ok(cssSrc.indexOf('.' + k + '-card.lit rect') < cssSrc.indexOf('.' + k + '-card.current rect'), k + ' lit/current 声明顺序颠倒（current 加粗将失效）');
  }
});

test('QCK-320 REQ-002：litline CSS 规则存在，两 render 泳道连线改按 x 排序逐段且双端 lit||current 判金黄', () => {
  const rule = cssSrc.match(/#em-graph \.em-litline, #pw-graph \.pw-litline \{[^}]*\}/);
  assert.ok(rule, 'litline 合并规则缺失');
  assert.ok(/stroke: var\(--warn\)/.test(rule[0]) && /stroke-width: 1\.6/.test(rule[0]) && /opacity: \.9/.test(rule[0]), 'litline 规则金黄/线宽/透明度口径不符');
  const em = appSrc.match(/function renderEmotionGraph\([\s\S]*?\n\}/);
  const pw = appSrc.match(/function renderPowerGraph\([\s\S]*?\n\}/);
  assert.ok(em && pw, '两 render 函数缺失');
  for (const [src, k] of [[em[0], 'em'], [pw[0], 'pw']]) {
    assert.ok(src.includes('.slice().sort((a, b) => a.x - b.x)'), k + ' 泳道卡未按 x 排序');
    assert.ok(src.includes('const x1 = a.x + a.w, x2 = b.x;'), k + ' 逐段几何未改相邻卡口径（x1=a.x+a.w、x2=b.x）');
    assert.ok(src.includes('if (x2 <= x1) continue'), k + ' 缺零长段跳过（重叠卡）');
    assert.ok(src.includes('const litPair = (a.lit || a.current) && (b.lit || b.current);'), k + ' 缺双端 lit||current 判定');
    assert.ok(src.includes("'" + k + "-litline' : '" + k + "-axis'"), k + ' 段类名金黄/淡线切换缺失');
    assert.ok(src.includes('opacity="0.6"'), k + ' 非点亮段淡线口径丢失');
    assert.ok(!src.includes('Math.min.apply(null, cs.map'), k + ' 旧单条 min→max 连线残留');
    assert.ok(src.includes('x1="${L.left}" y1="26" x2="${axisEnd}" y2="26" class="' + k + '-axis"'), k + ' 顶部轴线口径被误改（qck315/319 锚）');
  }
});

test('QCK-320 REQ-003：两图 hint 改金黄措辞（em/pw 各留原句尾词），旧「实色」口径移除', () => {
  assert.ok(!htmlSrc.includes('实色=已点亮'), '旧「实色=已点亮」文案残留');
  for (const tail of ['暗虚线带锁=锁定', '暗虚线带锁=未发生']) {
    assert.ok(htmlSrc.includes('金黄=已点亮（当前节点加粗）、金黄横线=已点亮节点间连线、' + tail), 'hint 缺句：' + tail);
  }
  assert.equal((htmlSrc.match(/金黄=已点亮（当前节点加粗）/g) || []).length, 2, 'hint 新措辞应恰两句');
});

test('QCK-320 不回归锚：lit/current/locked derive 判定逻辑零改动＋locked 暗虚线保留', () => {
  assert.ok(appSrc.includes('const lit = Number(s.anchor || 0) <= h;') && appSrc.includes('const lit = Number(c.anchor || 0) <= h;'), 'lit 全量判定（anchor<=已写数）被误改（em/pw derive 锚）');
  const lockedRule = cssSrc.match(/#em-graph \.em-card\.locked rect \{([^}]*)\}/);
  assert.ok(lockedRule && /stroke-dasharray: 4 3/.test(lockedRule[1]) && /opacity: \.45/.test(lockedRule[1]), 'locked 暗虚线口径被误改');
  assert.ok(cssSrc.includes('#em-graph .em-card-seq { fill: var(--warn); font-size: 10.5px; font-weight: 700; }'), 'seq 金黄口径被误改');
});
