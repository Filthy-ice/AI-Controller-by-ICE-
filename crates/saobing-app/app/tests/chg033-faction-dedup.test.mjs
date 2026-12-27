// CHG-033 脱敏源码守卫：势力语义去重——按钮三件套／确认弹框勾选与两动作／已绑拒收与解绑提示／pending 徽标。
// 断言全为 app.js/index.html/dialog.js 源码机械核验（沿用 qck315/316/317 口径），夹具零真实书名人名。
// 跑法：cd crates/saobing-app/app && node --test tests/*.test.mjs
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import path from 'node:path';

const here = path.dirname(fileURLToPath(import.meta.url));
const appSrc = readFileSync(path.join(here, '..', 'app.js'), 'utf8');
const htmlSrc = readFileSync(path.join(here, '..', 'index.html'), 'utf8');
const dlgSrc = readFileSync(path.join(here, '..', 'dialog.js'), 'utf8');

test('CHG-033 REQ-004：势力页工具条去重按钮三件套与 BTN_META 登记', () => {
  const btn = htmlSrc.match(/<button[^>]*data-castrow="fdedup"[^>]*>/);
  assert.ok(btn, 'index.html 缺 data-castrow="fdedup" 按钮');
  assert.ok(/title="势力去重"/.test(btn[0]), '按钮缺 title');
  assert.ok(/data-tip="势力去重[^"]*"/.test(btn[0]), '按钮缺 data-tip');
  assert.ok(/aria-label="势力去重"/.test(btn[0]), '按钮缺 aria-label');
  assert.ok(
    appSrc.includes("'castrow:fdedup': ['rescan', '势力去重',"),
    'BTN_META 未登记 castrow:fdedup'
  );
  assert.ok(
    appSrc.includes("} else if (act === 'fdedup') {"),
    'onCastRowAct 缺 fdedup 分支'
  );
});

test('CHG-033 REQ-003：确认弹框逐组勾选默认全选＋合并所选/全部拒绝两动作', () => {
  assert.ok(
    /openFactionDedupModal\(groups\)/.test(appSrc),
    '缺确认弹框函数'
  );
  assert.ok(
    appSrc.includes('class="fdg-pick" data-g="${i}" checked'),
    '组勾选框缺失或默认未全选'
  );
  assert.ok(appSrc.includes('合并所选并绑定') && appSrc.includes('合并所选'), '缺〔合并所选〕动作（导入场景带并绑定文案）');
  assert.ok(appSrc.includes("'全部拒绝'"), '缺〔全部拒绝〕动作');
  assert.ok(dlgSrc.includes("if (kind === 'fdgroups')") && /return \{ act: 'apply', idx \};/.test(dlgSrc), 'dialog.js 缺 fdgroups 勾选收集');
  assert.ok(
    appSrc.includes("call('faction_dedup_apply', { file: castFile, approved: idx, reject_all: false })"),
    '合并所选未走 faction_dedup_apply'
  );
  assert.ok(
    appSrc.includes("call('faction_dedup_apply', { file: castFile, approved: [], reject_all: true })"),
    '全部拒绝未走 faction_dedup_apply'
  );
});

test('CHG-033 REQ-004：已绑拒收提示＋解绑全部归属动作；未绑才起扫描 job', () => {
  assert.ok(appSrc.includes('if (st.bound) {'), '缺已绑拒收分支');
  assert.ok(
    appSrc.includes('去重必须先于绑定（去重后才绑）'),
    '已绑拒收缺「先去重后绑」口径文案'
  );
  assert.ok(appSrc.includes("'解绑全部归属'"), '缺〔解绑全部归属〕动作');
  assert.ok(
    appSrc.includes("call('faction_affil_unbind', { file: castFile })"),
    '解绑动作未走 faction_affil_unbind'
  );
  assert.ok(
    appSrc.includes("startNovelJob('faction_dedup_scan'"),
    '未绑路径未起去重扫描 job'
  );
  assert.ok(appSrc.includes('chg033WaitNovelIdle'), '缺去重扫描作业等待');
  const boundAt = appSrc.indexOf('if (st.bound) {');
  const scanAt = appSrc.indexOf("startNovelJob('faction_dedup_scan'");
  assert.ok(boundAt >= 0 && scanAt > boundAt, '已绑拒收必须先于起扫描（顺序闸）');
});

test('CHG-033 REQ-003/004：pending 徽标行文案与机械预检 toast 不调模型', () => {
  const hint = htmlSrc.match(/<div id="cast-fac-dedup-hint"[^>]*>[\s\S]*?<\/div>/);
  assert.ok(hint, 'index.html 缺 pending 徽标行');
  assert.ok(hint[0].includes('疑似重复势力待确认（归属绑定已暂停）'), '徽标文案缺「归属绑定已暂停」');
  assert.ok(
    appSrc.includes("dedupHint.classList.toggle('hidden', !fdPending)"),
    'renderFactionEditors 未按 fdPending 切徽标'
  );
  assert.ok(appSrc.includes("return toast('还没建势力表', false)"), '缺无表/空表机械预检');
  assert.ok(appSrc.includes("return toast('势力不足两个，无需去重', false)"), '缺不足两行机械预检');
  assert.ok(
    appSrc.includes('if (st.has_pending) return openFactionDedupModal(st.groups || []);'),
    'pending 存在时按钮必须直接开确认弹框'
  );
  assert.ok(
    appSrc.includes("call('faction_dedup_state', { file: castFile })"),
    '状态入口未走 faction_dedup_state'
  );
});
