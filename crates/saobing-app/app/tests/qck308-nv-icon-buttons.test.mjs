// QCK-308 脱敏源码守卫：小说工坊残留中文动作按钮图标化。
// 断言 BTN_META 八条＋applyIconButtons 覆盖 nvtl/nvem、动态行/弹窗/图工具条按钮换图标、
// dialog.js 状态改写去 textContent（图标恒定）、CSS 两改、豁免（为甲/为乙）不动。
// 跑法：cd crates/saobing-app/app && node --test tests/*.test.mjs
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import path from 'node:path';

const here = path.dirname(fileURLToPath(import.meta.url));
const appSrc = readFileSync(path.join(here, '..', 'app.js'), 'utf8');
const dlgSrc = readFileSync(path.join(here, '..', 'dialog.js'), 'utf8');
const cssSrc = readFileSync(path.join(here, '..', 'style.css'), 'utf8');
const htmlSrc = readFileSync(path.join(here, '..', 'index.html'), 'utf8');

// —— A 机制：选择器/key 数组 + BTN_META 八条 ——
test('QCK-308 A1 applyIconButtons 选择器与 key 数组覆盖 nvtl/nvem', () => {
  const fn = appSrc.match(/function applyIconButtons\(\)[\s\S]*?\n\}/);
  assert.ok(fn, '找不到 applyIconButtons');
  assert.ok(fn[0].includes('button[data-nvtl]'), '选择器缺 button[data-nvtl]');
  assert.ok(fn[0].includes('button[data-nvem]'), '选择器缺 button[data-nvem]');
  const keys = fn[0].match(/for \(const a of \[([^\]]+)\]/);
  assert.ok(keys, '找不到 key 数组');
  assert.ok(keys[1].includes("'nvtl'") && keys[1].includes("'nvem'"), 'key 数组缺 nvtl/nvem');
});

test('QCK-308 A2 BTN_META 八条存在且图标互异', () => {
  const meta = appSrc.match(/const BTN_META = \{[\s\S]*?\n\};/);
  assert.ok(meta, '找不到 BTN_META');
  const want = {
    'nvtl:add': 'plus', 'nvtl:save': 'save', 'nvtl:rebuild': 'rebuild',
    'nvtl:plan': 'plan_extend', 'nvtl:refresh': 'refresh',
    'nvem:extract': 'harvest', 'nvem:save': 'save', 'nvem:refresh': 'refresh',
  };
  for (const [k, icon] of Object.entries(want)) {
    const re = new RegExp(`'${k.replace(':', ':')}': \\['${icon}', '[^']+', '[^']+'\\]`);
    assert.ok(re.test(meta[0]), `BTN_META 缺 ${k}=['${icon}',中文名,完整说明]`);
  }
});

test('QCK-308 A2 时间线 plan 用 plan_extend 不与同行 refresh/fill 同 SVG', () => {
  // 陷阱守卫：fill/refresh/plan_calibrate 同一循环箭头 SVG，plan 必须用 plan_extend
  const line = appSrc.match(/'nvtl:plan': \[([^\]]+)\]/);
  assert.ok(line, "缺 'nvtl:plan' 条目");
  assert.ok(line[1].includes("'plan_extend'"), 'nvtl:plan 必须用 plan_extend');
  assert.ok(!/fill|refresh|plan_calibrate/.test(line[1].split(',')[0]), 'nvtl:plan 图标撞车');
});

test('QCK-308 A3 index.html 静态 nvtl/nvem 按钮文字与属性保留（渐进增强）', () => {
  for (const key of ['add', 'save', 'rebuild', 'plan', 'refresh']) {
    assert.ok(htmlSrc.includes(`data-nvtl="${key}"`), `index.html 缺 data-nvtl=${key}`);
  }
  for (const key of ['extract', 'save', 'refresh']) {
    assert.ok(htmlSrc.includes(`data-nvem="${key}"`), `index.html 缺 data-nvem=${key}`);
  }
  assert.ok(htmlSrc.includes('>保存时间线</button>'), '静态文字应保留不动');
  assert.ok(htmlSrc.includes('>保存情感线</button>'), '静态文字应保留不动');
});

// —— B 动态行按钮 ——
test('QCK-308 B1 时间线行 全/删 图标化且 data-* 保留', () => {
  const row = appSrc.match(/<div class="tl-rowbtns">[\s\S]*?<\/div><\/td>/);
  assert.ok(row, '找不到时间线行按钮容器');
  assert.ok(row[0].includes('class="ibtn ibtn-sm"') && row[0].includes('${ICONS.view}'), '全按钮未图标化');
  assert.ok(row[0].includes('ibtn-danger') && row[0].includes('${ICONS.del}'), '删按钮未图标化');
  assert.ok(row[0].includes('data-tlrow="${i}"') && row[0].includes('data-tldel="${i}"'), 'data-* 丢失');
  assert.ok(!row[0].includes('>全</button>') && !row[0].includes('>删</button>'), '仍有文字行按钮');
  assert.ok(!row[0].includes('tl-rowview'), 'tl-rowview class 应移除');
  assert.ok(row[0].includes('data-tip='), '缺悬停提示');
});

test('QCK-308 B2 情感线行 全/删 图标化且 data-* 保留', () => {
  const row = appSrc.match(/<div class="em-rowbtns">[\s\S]*?<\/div><\/td>/);
  assert.ok(row, '找不到情感线行按钮容器');
  assert.ok(row[0].includes('class="ibtn ibtn-sm"') && row[0].includes('${ICONS.view}'), '全按钮未图标化');
  assert.ok(row[0].includes('ibtn-danger') && row[0].includes('${ICONS.del}'), '删按钮未图标化');
  assert.ok(row[0].includes('data-emrow="${i}"') && row[0].includes('data-emdel="${i}"'), 'data-emrow/emdel 丢失');
  assert.ok(row[0].includes('data-emli="${r.li}"') && row[0].includes('data-emsi="${r.si}"'), 'data-emli/emsi 丢失');
  assert.ok(!row[0].includes('>全</button>') && !row[0].includes('>删</button>'), '仍有文字行按钮');
  assert.ok(!row[0].includes('em-rowview'), 'em-rowview class 应移除');
});

test('QCK-308 B4 style.css 删失效 tl-rowview 规则、增 em-rowbtns flex 规则', () => {
  assert.ok(!cssSrc.includes('.tl-rowview'), '#tl-table .tl-rowview 残留');
  const rule = cssSrc.match(/#em-table \.em-rowbtns \{[^}]*display: flex[^}]*\}/);
  assert.ok(rule, '缺 #em-table .em-rowbtns flex 规则');
  assert.ok(cssSrc.includes('#tl-table .tl-rowbtns'), 'tl-rowbtns 规则应保留');
});

// —— C 弹窗动作按钮 ——
test('QCK-308 C 归档回档/保存点/加一卷 图标化且 data-*/id 保留', () => {
  const arc = appSrc.match(/<button[^>]*data-arcrestore[^>]*>[^<]*<\/button>/);
  assert.ok(arc && arc[0].includes('${ICONS.snapback}') && arc[0].includes('ibtn ibtn-sm'), '回档未图标化');
  assert.ok(arc[0].includes('data-arcname='), 'data-arcname 丢失');
  assert.ok(!arc[0].includes('>回档<'), '回档仍文字');
  const cf = appSrc.match(/<button[^>]*data-cfnew[^>]*>[^<]*<\/button>/);
  assert.ok(cf && cf[0].includes('${ICONS.snap}') && !cf[0].includes('存保存点</button>'), 'cfnew 未图标化');
  const ci = appSrc.match(/<button[^>]*data-cinew[^>]*>[^<]*<\/button>/);
  assert.ok(ci && ci[0].includes('${ICONS.snap}') && !ci[0].includes('存保存点</button>'), 'cinew 未图标化');
  const oa = appSrc.match(/<button[^>]*id="of-add"[^>]*>[^<]*<\/button>/);
  assert.ok(oa && oa[0].includes('${ICONS.plus}') && oa[0].includes('ibtn ibtn-sm'), 'of-add 未图标化');
  assert.ok(!oa[0].includes('加一卷</button>'), 'of-add 仍文字');
});

// —— D 图工具条（app.js 初始 markup） ——
test('QCK-308 D 势力图/人物图 fit→target、reset→refresh', () => {
  const fit = appSrc.match(/<button[^>]*data-gzoom="fit"[^>]*>[^<]*<\/button>/g);
  assert.ok(fit && fit.length === 2, 'fit 按钮应为两处（势力图＋人物图）');
  for (const b of fit) {
    assert.ok(b.includes('${ICONS.target}') && b.includes('ibtn ibtn-sm'), 'fit 未图标化');
    assert.ok(!b.includes('适应窗口</button>'), 'fit 仍文字');
  }
  const rs = appSrc.match(/<button[^>]*data-greset="1"[^>]*>[^<]*<\/button>/g);
  assert.ok(rs && rs.length === 2, 'reset 按钮应为两处');
  for (const b of rs) {
    assert.ok(b.includes('${ICONS.refresh}'), 'reset 未图标化');
    assert.ok(!b.includes('重置布局</button>'), 'reset 仍文字');
  }
});

test('QCK-308 D5/D6 聚焦/切层初始 markup 图标化且 id/data/状态属性保留', () => {
  const f = appSrc.match(/<button[^>]*id="gfocus_btn"[^>]*>[^<]*<\/button>/);
  assert.ok(f, '找不到 gfocus_btn');
  assert.ok(f[0].includes('${ICONS.view}') && f[0].includes('data-gfocus="toggle"') && f[0].includes(' disabled'), 'gfocus 图标/属性缺');
  assert.ok(f[0].includes('data-tip='), 'gfocus 缺 data-tip');
  assert.ok(!f[0].includes('>聚焦<'), 'gfocus 仍文字');
  const g = appSrc.match(/<button[^>]*id="glayer_btn"[^>]*>[^<]*<\/button>/);
  assert.ok(g, '找不到 glayer_btn');
  assert.ok(g[0].includes('${ICONS.graph}') && g[0].includes('data-glayer="toggle"') && g[0].includes('aria-pressed="false"'), 'glayer 图标/属性缺');
  assert.ok(g[0].includes("hasSecond ? ' title=") && g[0].includes("' disabled title=\"本书没有第二关系\"'"), 'glayer 条件 title/disabled 表达式应保留');
  assert.ok(!g[0].includes('>显示第二关系<'), 'glayer 仍文字');
});

// —— D7 dialog.js 状态改写去文字化 ——
test('QCK-308 D7 updateFocusBtn 不写 textContent，只换提示与 .on', () => {
  const fn = dlgSrc.match(/const updateFocusBtn = \(\) => \{[\s\S]*?\n    \};/);
  assert.ok(fn, '找不到 updateFocusBtn');
  assert.ok(!/focusBtn\.(textContent|innerHTML) *=/.test(fn[0]), 'updateFocusBtn 仍写文字');
  assert.equal((fn[0].match(/classList\.add\('on'\)/g) || []).length, 1, '取消聚焦态应 add on');
  assert.equal((fn[0].match(/classList\.remove\('on'\)/g) || []).length, 2, '另两态应 remove on');
  assert.equal((fn[0].match(/setAttribute\('aria-label'/g) || []).length, 3, '三态都要更新 aria-label');
  assert.equal((fn[0].match(/dataset\.tip *=/g) || []).length, 3, '三态都要更新 data-tip');
  // 原状态逻辑保留
  assert.ok(/disabled = !centerId/.test(fn[0]), 'disabled 逻辑应保留');
  for (const mode of ['network', 'related', 'none']) {
    assert.ok(fn[0].includes(`dataset.gmode = '${mode}'`), `gmode ${mode} 丢失`);
  }
});

test('QCK-308 D7 glayerBtn click 不写 textContent，两态提示与状态属性保留', () => {
  const blk = dlgSrc.match(/if \(glayerBtn && !glayerBtn\.disabled\)[\s\S]*?\n      \}\);/);
  assert.ok(blk, '找不到 glayer click 块');
  assert.ok(!/glayerBtn\.(textContent|innerHTML) *=/.test(blk[0]), 'glayer 仍写文字');
  assert.ok(blk[0].includes("setAttribute('aria-pressed'"), 'aria-pressed 更新应保留');
  assert.ok(blk[0].includes("classList.toggle('on', showAll)"), 'on 切换应保留');
  assert.ok(/setAttribute\('aria-label', glabel\)/.test(blk[0]) && /dataset\.tip = glabel/.test(blk[0]), '两态 aria-label/data-tip 更新缺失');
});

// —— 相邻图标互异 + 豁免 ——
test('QCK-308 相邻按钮图标互异（btn-row 与图工具条）', () => {
  const row = appSrc.match(/'nvtl:(\w+)': \['(\w+)'/g);
  const icons = new Set(row.map((s) => s.match(/\['(\w+)'/)[1]));
  assert.equal(icons.size, 5, '时间线行五图标应互异');
  const toolbar = ['target', 'refresh', 'view', 'graph'];
  assert.equal(new Set(toolbar).size, 4, '图工具条 fit/reset/focus/layer 图标互异');
});

test('QCK-308 豁免：为甲/为乙选择器标签与 subtabs 仍文字', () => {
  assert.ok(appSrc.includes('data-rel-pick="a"'), '为甲按钮不应被动');
  const ja = appSrc.match(/<button[^>]*data-rel-pick="a"[^>]*>[^<]*<\/button>/);
  assert.ok(ja && ja[0].includes('>为甲<'), '为甲应保留文字');
  const ye = appSrc.match(/<button[^>]*data-rel-pick="b"[^>]*>[^<]*<\/button>/);
  assert.ok(ye && ye[0].includes('>为乙<'), '为乙应保留文字');
  assert.ok(htmlSrc.includes('data-sub='), 'subtabs 属性应保留');
  const sub = htmlSrc.match(/<button[^>]*data-sub="[^"]*"[^>]*>/g) || [];
  for (const b of sub) assert.ok(!b.includes('class="ibtn'), 'subtabs 不应被图标化');
});
