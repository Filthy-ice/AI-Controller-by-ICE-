// QCK-331 源码守卫（QCK-332 改组合框口径）：叙事角色链路（装载/保存映射、人物表列、重推按钮、关系图分级配色＋图例、
// 势力星标、感情线主角线、排序新口径、CSS --nr-* 变量族）。跑法：cd crates/saobing-app/app && node --test tests/*.test.mjs
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import path from 'node:path';

const here = path.dirname(fileURLToPath(import.meta.url));
const appSrc = readFileSync(path.join(here, '..', 'app.js'), 'utf8');
const cssSrc = readFileSync(path.join(here, '..', 'style.css'), 'utf8');
const htmlSrc = readFileSync(path.join(here, '..', 'index.html'), 'utf8');

test('装载/保存映射接 nrole 与 important', () => {
  assert.ok(/nrole: nroleRaw\(p\.nrole\),/.test(appSrc), 'castPeople 装载未接 nrole 原词');
  assert.ok(/nroleManual: p\.nrole_manual === true/.test(appSrc), 'castPeople 装载未接 nroleManual');
  assert.ok(/if \(p\.nrole\) o\.nrole = p\.nrole;/.test(appSrc), 'buildCastOut 没带 nrole');
  assert.ok(/if \(p\.nroleManual\) o\.nrole_manual = true;/.test(appSrc), 'buildCastOut 没带 nrole_manual');
  assert.ok(/important: f\.important === true/.test(appSrc), 'castFactions 装载未接 important');
  assert.ok(/if \(f\.important\) o\.important = true;/.test(appSrc), 'buildFacOut 没带 important');
  assert.ok(/nrole: nroleRaw\(p\.nrole\),\n      \}\)\);/.test(appSrc), 'ensureMapCast people 映射未接 nrole 原词');
});

test('人物表：叙事角色可编辑组合框＋行底色类＋徽标（QCK-332）', () => {
  assert.ok(/<input type="text" list="nrole-dl" data-pf="nrole"/.test(appSrc), '缺组合框 input[list=nrole-dl]');
  assert.ok(/<datalist id="nrole-dl">/.test(htmlSrc), 'index.html 缺全局 datalist');
  assert.equal((htmlSrc.match(/<datalist id="nrole-dl">[\s\S]*?<\/datalist>/)[0].match(/<option /g) || []).length, 9, 'datalist 非九项');
  for (const wd of ['男主','女主','主角','重要配角','配角','重要反派','反派','灰度','路人']) assert.ok(htmlSrc.includes(`<option value="${wd}">`), `datalist 缺 ${wd}`);
  assert.ok(!/nrOptions/.test(appSrc), 'nrOptions 未退役');
  assert.ok(!/select data-pf="nrole"/.test(appSrc), 'select 控件残留');
  assert.ok(/p\.nrole \? ' ' \+ nrClass\(p\.nrole\) : ''/.test(appSrc), '行 class 未接 nr-* 底色');
  assert.ok(/nr-badge \$\{nrClass\(p\.nrole\)\}/.test(appSrc), '名字旁缺徽标');
  assert.ok(/row\.nroleManual = true;/.test(appSrc), '改动未置 nroleManual');
  assert.ok(/input\[data-pf="nrole"\]/.test(appSrc) && /addEventListener\('blur'/.test(appSrc), '缺 change＋blur 提交');
  assert.ok(/<th class="col-nrole"[^>]*>叙事角色<\/th>/.test(htmlSrc), 'index.html 人物表头缺「叙事角色」列');
});

test('工具栏：castrow:nrole 重推按钮＋confirmBox→job→重载链路', () => {
  assert.ok(/'castrow:nrole':/.test(appSrc), '按钮提示未登记');
  assert.ok(/act === 'nrole'/.test(appSrc), '缺 nrole 分支');
  assert.ok(/startNovelJob\('cast_infer_roles'/.test(appSrc), '没接 cast_infer_roles RPC');
  assert.ok(/confirmBox\('重推叙事角色'/.test(appSrc), '缺确认框');
  assert.ok(/data-castrow="nrole"/.test(htmlSrc), 'index.html 缺按钮');
});

test('关系图：nr-* 十类分级配色＋图例只列出现过的角色（含自定义词）＋中心优先主角系', () => {
  for (const c of ['nr-male', 'nr-female', 'nr-lead', 'nr-villain', 'nr-support', 'nr-minvil', 'nr-cast', 'nr-gray', 'nr-pass', 'nr-custom']) {
    assert.ok(appSrc.includes(c), `app.js 缺类名 ${c}`);
    assert.ok(cssSrc.includes('.' + c), `style.css 缺类名 ${c}`);
  }
  assert.ok(/class="cg-node\$\{nr \? ' ' \+ nr : ''\}\$\{imp \? ' nr-fac-imp' : ''\}"/.test(appSrc), '节点未接 nr 类');
  assert.ok(/cg-nr-legend/.test(appSrc) && /nr-chip/.test(appSrc), '缺图例结构');
  assert.ok(/nrWordSeen/.test(appSrc), '图例未按出现词收集（含自定义词）');
  assert.ok(/主要势力★/.test(appSrc), '势力图图例缺主要势力项');
  assert.ok(/for \(const cls of \['nr-male', 'nr-female', 'nr-lead'\]\)/.test(appSrc), '中心未优先取主角系');
});

test('势力：星标切换＋势力图金色加粗', () => {
  assert.ok(/data-fstar=/.test(appSrc), '缺星标按钮');
  assert.ok(/row\.important = !row\.important;/.test(appSrc), '星标未切换 important');
  assert.ok(/\.cg-node\.nr-fac-imp \.cg-box \{ stroke: var\(--nr-male\)/.test(cssSrc), '势力图缺金色加粗样式');
  assert.ok(/<th class="ctr"[^>]*>主要<\/th>/.test(htmlSrc), '势力表头缺「主要」列');
});

test('感情线：主角线徽标＋卡片/行底色', () => {
  assert.ok(/em-lead-badge/.test(appSrc) && /★主角线/.test(appSrc), '卡片缺主角线徽标');
  assert.ok(/isLead \? ' em-lead' : ''/.test(appSrc), '卡片 g 缺 lead class');
  assert.ok(/class="nr-badge lead-badge">主角线/.test(appSrc), '表格行缺主角线徽标');
  assert.ok(/\.em-card\.em-lead > rect/.test(cssSrc) && /tr\.em-lead-row/.test(cssSrc), 'CSS 缺主角线底色');
});

test('排序口径（QCK-332）：sortPeopleByRole 块序 九词→自定义→kinds→n', () => {
  const m = appSrc.match(/\/\/ BEGIN-CHG013-LOGIC[\s\S]*?\/\/ END-CHG013-LOGIC/);
  assert.ok(m, 'CHG013 标记块丢失');
  const body = m[0];
  assert.ok(/const NROLE_SORT_ORDER = \['男主', '女主', '主角', '重要反派', '反派', '重要配角', '配角', '灰度', '路人'\];/.test(body), '排序词表序不成稿');
  assert.ok(/return \[\.\.\.nblk, \.\.\.cust, \.\.\.lead, \.\.\.rest\]/.test(body), '块序不成稿（九词→自定义→kinds→n）');
});

test('CSS：--nr-* 变量族深浅主题各定义一次，零硬编码暗底', () => {
  const vars = ['--nr-male', '--nr-female', '--nr-lead', '--nr-villain', '--nr-support', '--nr-minvil', '--nr-cast', '--nr-gray', '--nr-pass', '--nr-custom'];
  const rootBlock = cssSrc.match(/:root \{[\s\S]*?\n\}/)[0];
  const lightBlock = cssSrc.match(/html\[data-theme="light"\] \{[\s\S]*?\n\}/)[0];
  for (const v of vars) {
    assert.equal((rootBlock.match(new RegExp(v + ':', 'g')) || []).length >= 1, true, `:root 缺 ${v}`);
    assert.equal((lightBlock.match(new RegExp(v + ':', 'g')) || []).length >= 1, true, `light 缺 ${v}`);
  }
  // 行底色/节点底色规则只引用语义变量（徽标白字是成稿指定，不算底色硬编码）
  assert.ok(/background: var\(--nr-male-bg\)/.test(cssSrc));
  assert.ok(/fill: var\(--nr-villain-node\)/.test(cssSrc));
  assert.ok(/fill: var\(--nr-custom-node\)/.test(cssSrc), '自定义节点底色缺语义变量');
  assert.ok(/--nr-minvil: #c084fc/.test(cssSrc) && /--nr-minvil: #7c3aed/.test(cssSrc), '反派档双色值不成稿');
  assert.ok(/--nr-cast: #34d399/.test(cssSrc) && /--nr-cast: #047857/.test(cssSrc), '配角档双色值不成稿');
  assert.ok(/--nr-gray: #cbd5e1/.test(cssSrc) && /--nr-gray: #334155/.test(cssSrc), '灰度档双色值不成稿');
  assert.ok(/--nr-pass: #94a3b8/.test(cssSrc) && /--nr-pass: #64748b/.test(cssSrc), '路人档双色值不成稿');
  assert.ok(/--nr-custom: #a3e635/.test(cssSrc) && /--nr-custom: #65a30d/.test(cssSrc), '自定义档双色值不成稿');
});
