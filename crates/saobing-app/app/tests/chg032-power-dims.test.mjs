// CHG-032 脱敏单测（B 组）：维度 ID 独立列／确认弹窗加行／针对选择器／targets 留空全书／保存预检。
// 纯函数 pwTargetsLabel 直接提取；其余为 app.js/dialog.js/index.html 源码守卫。夹具全脱敏。
// 跑法：cd crates/saobing-app/app && node --test tests/*.test.mjs
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import path from 'node:path';

const here = path.dirname(fileURLToPath(import.meta.url));
const appSrc = readFileSync(path.join(here, '..', 'app.js'), 'utf8');
const dlgSrc = readFileSync(path.join(here, '..', 'dialog.js'), 'utf8');
const htmlSrc = readFileSync(path.join(here, '..', 'index.html'), 'utf8');

const mt = appSrc.match(/function pwTargetsLabel\(tg\) \{[\s\S]*?\n\}/);
assert.ok(mt, 'app.js 缺 pwTargetsLabel');
const { pwTargetsLabel } = new Function(mt[0] + '\nreturn { pwTargetsLabel };')();

test('pwTargetsLabel：空＝全书；已选顿号连接', () => {
  assert.equal(pwTargetsLabel([]), '全书');
  assert.equal(pwTargetsLabel(undefined), '全书');
  assert.equal(pwTargetsLabel([{ kind: 'char', name: '人物甲' }, { kind: 'faction', name: '势力甲' }]), '人物甲、势力甲');
});
test('REQ-006 持久维度表：ID 独立列、名称格不再塞 div、空态 colspan 9', () => {
  const fn = appSrc.slice(appSrc.indexOf('function renderPowerDimsTable'), appSrc.indexOf('function renderPowerChangeTable'));
  assert.ok(!fn.includes('<div class="pw-dim-id">'), '名称格仍塞 ID div（撑高错位未修）');
  assert.ok(fn.includes('<td class="pw-dim-id ctr"'), '缺 ID 只读独立列');
  assert.ok(fn.includes('colspan="9" class="empty"'), '空态 colspan 未同步 9');
  const th = htmlSrc.match(/<table id="pw-dim-table"[^>]*><thead><tr>([\s\S]*?)<\/tr>/);
  assert.ok(th && (th[1].match(/<th/g) || []).length === 9, 'index.html 维度表头应 9 列');
  assert.ok(th[1].includes('>ID</th>') && th[1].includes('>针对</th>'), '表头缺 ID/针对列');
});
test('REQ-006 确认弹窗表：ID 列＋针对列（10 列，QCK-327 加操作列）＋data-ptargets 初值', () => {
  const blk = appSrc.slice(appSrc.indexOf("k === 'power_dimensions'"), appSrc.indexOf('k === \'blueprint\''));
  assert.ok(blk.includes('<td class="pdim-id">'), '弹窗缺 ID 列');
  const th = blk.match(/<thead><tr>([\s\S]*?)<\/tr>/);
  assert.ok(th && (th[1].match(/<th/g) || []).length === 10, '弹窗表头应 10 列（含 QCK-327 操作列）');
  assert.ok(blk.includes('data-ptargets='), '行初值缺 data-ptargets');
});
test('REQ-007 加行：弹窗脚本 #pdim_add 克隆空白行、D{n} 自动编号、collect 含新增行与 targets', () => {
  assert.ok(dlgSrc.includes("key === 'power_dims'"), 'dialog.js 缺 power_dims 脚本块');
  assert.ok(dlgSrc.includes("body.querySelector('#pdim_add')"), '缺加行按钮接线');
  assert.ok(/cloneNode\(true\)/.test(dlgSrc) && /dataset\.ptargets = '\[\]'/.test(dlgSrc), '加行须克隆结构并清 targets');
  assert.ok(/#\/\^D\(\\d\+\)\$/.test(dlgSrc) || /\^D\(\\d\+\)\$/.test(dlgSrc), 'D{n} 编号规则缺失');
  assert.ok(dlgSrc.includes('targets: pdkTargets(tr)'), 'collectKind power_dims 未回传 targets（含新增行）');
  assert.ok(dlgSrc.includes("function pdkTargets(tr)"), '缺 pdkTargets 读取器');
});
test('REQ-008 针对选择器：确认弹窗行内展开面板＋持久表 modal 弹框，留空＝全书', () => {
  const blk = appSrc.slice(appSrc.indexOf("k === 'power_dimensions'"), appSrc.indexOf('k === \'blueprint\''));
  assert.ok(blk.includes('data-ptedit') && blk.includes('id="pdim_cast"') && blk.includes("script: 'power_dims'"), '确认弹窗缺针对按钮/JSON 岛/脚本声明');
  const dlg = dlgSrc.slice(dlgSrc.indexOf("key === 'power_dims'"));
  assert.ok(dlg.includes('pdim-tg-panel') && dlg.includes("colSpan = 10"), '弹窗行内展开面板缺失（QCK-327 后 colSpan=10）');
  assert.ok(dlg.includes('一个都不勾＝全书'), '面板缺留空＝全书口径提示');
  assert.ok(appSrc.includes('async function openPowerDimTargets(di)'), '持久表缺针对弹框');
  assert.ok(appSrc.includes("collectKind: 'pdtargets'") && dlgSrc.includes("kind === 'pdtargets'"), 'pdtargets 收集链缺失');
  assert.ok(appSrc.includes('d.targets = t;'), '选定未写 dim.targets');
});
test('REQ-008 图标按钮约定：针对编辑钮守 data-tip+title+aria-label', () => {
  const all = [...(appSrc.match(/<button[^>]*data-pwtg[^>]*>/g) || []), ...(appSrc.match(/<button[^>]*data-ptedit[^>]*>/g) || [])];
  assert.ok(all.length >= 2, '针对编辑按钮不齐两入口');
  for (const b of all) {
    assert.ok(b.includes('data-tip=') && b.includes('title=') && b.includes('aria-label='), `按钮缺约定属性：${b}`);
  }
});
test('REQ-010 保存预检：targets 越界名剔除＋提示；cast 不可用跳过不误杀', () => {
  const fn = appSrc.slice(appSrc.indexOf('async function savePowerTab'), appSrc.indexOf('async function onNvPowerAct'));
  assert.ok(fn.includes('const cast = mapCastFor(curBook);'), '预检未走 mapCast');
  assert.ok(/known\[k\]\.has/.test(fn) && fn.includes('dropped.push'), '缺机械成员判定＋越界收集');
  assert.ok(fn.includes('针对范围剔除 '), '缺越界剔除提示');
  assert.ok(/if \(cast && \(cast\.people\.length \|\| cast\.factions\.length\)\)/.test(fn), 'cast 缓存不可用应跳过预检（不误杀）');
});
