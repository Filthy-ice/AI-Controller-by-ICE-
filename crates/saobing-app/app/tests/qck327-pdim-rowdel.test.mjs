// QCK-327 脱敏单测：实力维度确认弹窗行删除按钮（草稿态删行，弃用与收集逻辑零改动）。
// 源码文本级断言：①app.js 行模板含 data-pdim-del 删行钮＋「操作」表头列；②dialog.js power_dims 块含
// [data-pdim-del] 委托、面板连带移除在 tr.remove 前、colSpan = 10；③收集器三关键行原样；④pdim_add 克隆段原样。
// 跑法：cd crates/saobing-app/app && node --test tests/*.test.mjs
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import path from 'node:path';

const here = path.dirname(fileURLToPath(import.meta.url));
const appSrc = readFileSync(path.join(here, '..', 'app.js'), 'utf8');
const dlgSrc = readFileSync(path.join(here, '..', 'dialog.js'), 'utf8');

test('① app.js：弹窗行模板含 data-pdim-del 删行钮（ibtn-danger/pw-rowbtns/ICONS.del＋tip/title/aria 约定）', () => {
  const blk = appSrc.slice(appSrc.indexOf("k === 'power_dimensions'"), appSrc.indexOf("k === 'blueprint'"));
  const btn = blk.match(/<button[^>]*data-pdim-del[\s\S]*?<\/button>/);
  assert.ok(btn, '弹窗行模板缺 data-pdim-del 删行按钮');
  assert.ok(btn[0].includes('ibtn-danger') && blk.includes('pw-rowbtns'), '删行钮缺 pw-rowbtns/ibtn-danger 惯例');
  assert.ok(btn[0].includes('data-tip=') && btn[0].includes('title=') && btn[0].includes('aria-label='), '删行钮缺 data-tip/title/aria-label 约定');
  assert.ok(btn[0].includes('${ICONS.del}'), '删行钮缺 ICONS.del 图标');
  assert.ok(blk.includes('删除该行'), '删行钮 tip 缺「删除该行」口径');
});

test('① app.js：弹窗 thead 第 10 列「操作」（width:46px）', () => {
  const blk = appSrc.slice(appSrc.indexOf("k === 'power_dimensions'"), appSrc.indexOf("k === 'blueprint'"));
  const th = blk.match(/<thead><tr>([\s\S]*?)<\/tr>/);
  assert.ok(th && (th[1].match(/<th/g) || []).length === 10, '弹窗表头应 10 列');
  assert.ok(th[1].includes('<th style="width:46px">操作</th>'), '缺第 10 列「操作」表头');
});

test('② dialog.js：[data-pdim-del] 委托——先删紧邻针对面板再删行，未命中无操作', () => {
  const blk = dlgSrc.slice(dlgSrc.indexOf("key === 'power_dims'"));
  assert.ok(blk.includes("closest('[data-pdim-del]')"), '缺 [data-pdim-del] 点击委托');
  assert.ok(blk.includes("closest('tr[data-pdim-row]')"), '委托须锚定 tr[data-pdim-row]');
  assert.ok(blk.includes("if (!tr) return;"), '未命中行应无操作');
  const panelPos = blk.indexOf("nxt.classList.contains('pdim-tg-panel')");
  const rowDel = blk.indexOf('tr.remove();', panelPos);
  assert.ok(panelPos > -1 && rowDel > panelPos, '针对面板连带移除须在 tr.remove 之前');
});

test('② dialog.js：openPanel cell.colSpan = 10', () => {
  const blk = dlgSrc.slice(dlgSrc.indexOf("key === 'power_dims'"));
  assert.ok(blk.includes('cell.colSpan = 10;'), '面板 colSpan 未同步 10');
  assert.ok(!blk.includes('cell.colSpan = 9;'), '残留 colSpan = 9');
});

test('③ 收集器三关键行原样：勾弃用不写盘／空名不回传／targets 回传', () => {
  assert.ok(dlgSrc.includes('if ((tr.querySelector(\'[data-pdk="drop"]\') || {}).checked) return; // 勾弃用＝不写盘'), '勾弃用跳过行被改动');
  assert.ok(dlgSrc.includes("if (!name) return; // 空名不回传（后端同规则跳过）"), '空名跳过行被改动');
  assert.ok(dlgSrc.includes('targets: pdkTargets(tr),'), 'targets 回传行被改动');
  assert.ok(dlgSrc.includes("body.querySelectorAll('#pdim_tbl tbody tr[data-pdim-row]')"), '收集器行选择器被改动');
});

test('④ pdim_add 克隆段原样：克隆首行天然带删行钮，逻辑零改动', () => {
  const blk = dlgSrc.slice(dlgSrc.indexOf("key === 'power_dims'"));
  assert.ok(blk.includes('const c = trs[0].cloneNode(true);'), 'pdim_add 克隆首行被改动');
  assert.ok(blk.includes("c.dataset.ptargets = '[]';"), 'pdim_add targets 清空被改动');
  assert.ok(blk.includes("if (el.type === 'checkbox') el.checked = false; else el.value = '';"), 'pdim_add 清值逻辑被改动');
});
