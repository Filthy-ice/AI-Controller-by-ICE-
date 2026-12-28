// CHG-032 脱敏单测（A 组）：地图增强纯逻辑＋源码守卫。
// wheelScroll 滚轮双向四态；rankPerson/factionOwnerRank/pwSortEntities/emSortLines 机械排序（用户给定优先级）；
// fitSvgText 溢出实测裁剪、sticky 名栏、行隔离、表高限幅、cast 缓存接线为 app.js/style.css/index.html 源码守卫。
// 夹具全脱敏：人物甲/乙/丙、势力甲。跑法：cd crates/saobing-app/app && node --test tests/*.test.mjs
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import path from 'node:path';

const here = path.dirname(fileURLToPath(import.meta.url));
const appSrc = readFileSync(path.join(here, '..', 'app.js'), 'utf8');
const cssSrc = readFileSync(path.join(here, '..', 'style.css'), 'utf8');
const htmlSrc = readFileSync(path.join(here, '..', 'index.html'), 'utf8');

const m32 = appSrc.match(/\/\/ BEGIN-CHG032-LOGIC[\s\S]*?\/\/ END-CHG032-LOGIC/);
assert.ok(m32, 'app.js 里找不到 CHG032 纯逻辑标记块');
const L32 = new Function(m32[0] + '\nreturn { wheelScroll, rankPerson, factionOwnerRank, pwSortEntities, emSortLines };')();
const { wheelScroll, rankPerson, factionOwnerRank, pwSortEntities, emSortLines } = L32;

// pwLayout 与 CHG032 块联抽（块内守卫函数在拼接后可见）
const m24 = appSrc.match(/\/\/ BEGIN-CHG024-LOGIC[\s\S]*?\/\/ END-CHG024-LOGIC/);
assert.ok(m24, 'app.js 里找不到 CHG024 纯逻辑标记块');
const { pwLayout } = new Function(m32[0] + m24[0] + '\nreturn { pwLayout };')();

test('wheelScroll：仅横向溢出→deltaY 左右（保持旧行为）', () => {
  const d = wheelScroll({ deltaY: 120, deltaX: 0 }, true, false);
  assert.deepEqual(d, { dx: 120, dy: 0 });
});
test('wheelScroll：纵向也溢出→deltaY 上下，Shift+deltaY 左右，原生 deltaX 左右', () => {
  assert.deepEqual(wheelScroll({ deltaY: 100, deltaX: 0 }, true, true), { dx: 0, dy: 100 });
  assert.deepEqual(wheelScroll({ deltaY: 100, deltaX: 0, shiftKey: true }, true, true), { dx: 100, dy: 0 });
  assert.deepEqual(wheelScroll({ deltaY: 0, deltaX: 40 }, true, true), { dx: 40, dy: 0 });
});
test('wheelScroll：无对应溢出方向不产生位移；ctrl 由调用方拦截缩放', () => {
  assert.deepEqual(wheelScroll({ deltaY: 100, deltaX: 0 }, false, false), { dx: 0, dy: 0 });
  assert.deepEqual(wheelScroll({ deltaY: 0, deltaX: 50 }, false, true), { dx: 0, dy: 0 });
  const em = appSrc.match(/initEmotionGraphPan[\s\S]*?wheelScroll/);
  const pw = appSrc.match(/initPowerGraphPan[\s\S]*?wheelScroll/);
  assert.ok(em && pw, '两图滚轮 handler 未接 wheelScroll');
});
test('rankPerson（QCK-331 新口径）：主角系1／配偶子女红颜2／重要反派3／朋友4／其他5', () => {
  const cast = {
    people: [
      { name: '人物乙', kinds: '主角', aliases: [], affil: ['势力甲'] },
      { name: '人物甲', kinds: '', aliases: ['大嫂'], affil: [] },
      { name: '人物丙', kinds: '', aliases: [], affil: [] },
      { name: '路人丁', kinds: '', aliases: [], affil: [] },
    ],
    edges: [
      { a: '人物乙', b: '人物甲', rel: '妻子' },
      { a: '人物乙', b: '人物丙', rel: '挚友' },
    ],
    factions: [{ name: '势力甲', aliases: [] }],
  };
  assert.equal(rankPerson('人物乙', cast), 1);
  assert.equal(rankPerson('人物甲', cast), 2); // 配偶边
  assert.equal(rankPerson('人物丙', cast), 4); // 朋友边（QCK-331：反派组插队后朋友降为4）
  assert.equal(rankPerson('路人丁', cast), 5); // 其他（新口径 4→5）
  assert.equal(rankPerson('大嫂', cast), 2); // 别称回落到同一人物
  const kid = JSON.parse(JSON.stringify(cast));
  kid.edges.push({ a: '人物乙', b: '路人丁', rel: '女儿' });
  assert.equal(rankPerson('路人丁', kid), 2);
  const noCast = rankPerson('人物甲', null);
  assert.equal(noCast, 5, '无 cast 不炸');
});
test('rankPerson（QCK-331）：nrole 优先——男主1、重要反派3、词表兜底不变', () => {
  const cast = {
    people: [
      { name: '人物甲', kinds: '', aliases: [], affil: [], nrole: '男主' },
      { name: '人物乙', kinds: '', aliases: [], affil: [], nrole: '重要反派' },
      { name: '人物丙', kinds: '主角', aliases: [], affil: [] },
      { name: '路人丁', kinds: '', aliases: [], affil: [], nrole: '乱填越界' },
    ],
    edges: [],
    factions: [],
  };
  assert.equal(rankPerson('人物甲', cast), 1); // nrole 男主＝主角系，先于 kinds 词表主角
  assert.equal(rankPerson('人物乙', cast), 3); // 重要反派独立组
  assert.equal(rankPerson('人物丙', cast), 1); // kinds 词表兜底照旧主角
  assert.equal(rankPerson('路人丁', cast), 5); // 自定义词＝档 5（QCK-332 口径）
});
test('rankPerson（QCK-332 扩档）：反派/灰度3、配角4、路人/自定义5、主角系词表不扩', () => {
  const cast = {
    people: [
      { name: '人物甲', kinds: '', aliases: [], affil: [], nrole: '女主' },
      { name: '人物乙', kinds: '', aliases: [], affil: [], nrole: '反派' },
      { name: '人物丙', kinds: '', aliases: [], affil: [], nrole: '灰度' },
      { name: '人物丁', kinds: '', aliases: [], affil: [], nrole: '配角' },
      { name: '人物戊', kinds: '', aliases: [], affil: [], nrole: '路人' },
      { name: '人物己', kinds: '', aliases: [], affil: [], nrole: '白月光' },
      { name: '中性主角', kinds: '', aliases: [], affil: [], nrole: '主角' },
    ],
    edges: [
      { a: '人物甲', b: '人物丁', rel: '挚友' }, // 配角＋朋友边＝同档 4
      { a: '人物甲', b: '人物戊', rel: '朋友' }, // 路人档压过朋友边＝5
      { a: '人物甲', b: '人物己', rel: '朋友' }, // 自定义档压过朋友边＝5
    ],
    factions: [],
  };
  assert.equal(rankPerson('人物乙', cast), 3); // 反派并入档 3
  assert.equal(rankPerson('人物丙', cast), 3); // 灰度并入档 3
  assert.equal(rankPerson('人物丁', cast), 4); // 配角＝档 4
  assert.equal(rankPerson('人物戊', cast), 5); // 路人＝档 5（不被朋友边抬到 4）
  assert.equal(rankPerson('人物己', cast), 5); // 自定义词＝档 5
  assert.equal(rankPerson('中性主角', cast), 1); // 主角仍在档 1（词表扩档不动主角线）
  // 主角线词表仍是三 lead 词：反派/灰度/配角/路人/自定义都不算主角
  const cast2 = {
    people: [
      { name: '人物甲', kinds: '', aliases: [], affil: [], nrole: '女主' },
      { name: '人物乙', kinds: '', aliases: [], affil: [], nrole: '反派' },
      { name: '人物己', kinds: '', aliases: [], affil: [], nrole: '白月光' },
    ],
    edges: [],
    factions: [],
  };
  assert.equal(rankPerson('人物甲', cast2), 1); // 女主＝lead
  assert.equal(rankPerson('人物乙', cast2), 3);
  assert.equal(rankPerson('人物己', cast2), 5);
});
test('factionOwnerRank：按归属人物最优组；无归属＝其他', () => {
  const cast = {
    people: [
      { name: '人物乙', kinds: '主角', aliases: [], affil: ['势力甲'] },
      { name: '人物丙', kinds: '', aliases: [], affil: ['势力乙'] },
    ],
    edges: [],
    factions: [{ name: '势力甲', aliases: [] }, { name: '势力乙', aliases: [] }, { name: '势力丙', aliases: [] }],
  };
  assert.equal(factionOwnerRank('势力甲', cast), 1);
  assert.equal(factionOwnerRank('势力乙', cast), 5); // QCK-331：其他组 4→5
  assert.equal(factionOwnerRank('势力丙', cast), 5);
});
test('pwSortEntities：主角＞主角势力＞妻子红颜儿女＞其势力＞朋友＞朋友势力＞其他；组内稳定原序；无 cast 原序', () => {
  const cast = {
    people: [
      { name: '人物乙', kinds: '主角', aliases: [], affil: ['势力甲'] },
      { name: '人物甲', kinds: '', aliases: [], affil: ['势力丁'] },
      { name: '人物丙', kinds: '', aliases: [], affil: ['势力戊'] },
      { name: '路人丁', kinds: '', aliases: [], affil: [] },
    ],
    edges: [{ a: '人物乙', b: '人物甲', rel: '妻子' }, { a: '人物乙', b: '人物丙', rel: '兄弟' }],
    factions: [{ name: '势力甲', aliases: [] }, { name: '势力丁', aliases: [] }, { name: '势力戊', aliases: [] }, { name: '势力丙', aliases: [] }],
  };
  const ents = [
    { name: '路人丁', kind: 'char' }, { name: '势力丙', kind: 'faction' }, { name: '人物丙', kind: 'char' },
    { name: '势力戊', kind: 'faction' }, { name: '人物甲', kind: 'char' }, { name: '势力丁', kind: 'faction' },
    { name: '势力甲', kind: 'faction' }, { name: '人物乙', kind: 'char' },
  ];
  const got = pwSortEntities(ents, cast).map((e) => e.name);
  // QCK-331 组间插入反派组后相对序不变：主角1＞主角势力2＞妻儿3＞其势力4＞（反派5＞反派势力6）＞朋友7＞其势力8＞其他9＞无主势力10
  assert.deepEqual(got, ['人物乙', '势力甲', '人物甲', '势力丁', '人物丙', '势力戊', '路人丁', '势力丙']);
  const flat = pwSortEntities(ents, null).map((e) => e.name);
  assert.deepEqual(flat, ents.map((e) => e.name), '无 cast＝原序零回归');
});
test('pwLayout 接 cast 后泳道序重排；既有坐标/自适应断言口径不变', () => {
  const changes = [
    { entity: '路人丁', entity_kind: 'char', anchor: 2 },
    { entity: '人物乙', entity_kind: 'char', anchor: 1 },
  ];
  const cast = { people: [{ name: '人物乙', kinds: '主角', aliases: [], affil: [] }], edges: [], factions: [] };
  const L = pwLayout(changes, 1, undefined, cast);
  assert.deepEqual(L.lanes.map((ln) => ln.name), ['人物乙', '路人丁']);
  const L0 = pwLayout(changes, 1);
  assert.deepEqual(L0.lanes.map((ln) => ln.name), ['路人丁', '人物乙'], '不传 cast 保原序（既有测试口径）');
});
test('emSortLines：按成员最优 rank 升序、同 rank 稳定；势力经归属映射；无 cast 原序', () => {
  const cast = {
    people: [
      { name: '人物乙', kinds: '主角', aliases: [], affil: ['势力甲'] },
      { name: '人物丙', kinds: '', aliases: [], affil: [] },
    ],
    edges: [],
    factions: [{ name: '势力甲', aliases: [] }],
  };
  const lines = [
    { label: '丙线', pair: ['人物丙'] },
    { label: '势线', pair: ['势力甲'] },
    { label: '主角线', pair: ['人物乙'] },
  ];
  const got = emSortLines(lines, cast).map((l) => l.label);
  assert.deepEqual(got, ['势线', '主角线', '丙线']);
  // QCK-331：nrole 主角系进线序——反派线排主角线后、其他线前
  const cast2 = JSON.parse(JSON.stringify(cast));
  cast2.people.push({ name: '人物戊', kinds: '', aliases: [], affil: [], nrole: '重要反派' });
  const lines2 = [
    { label: '丁线', pair: ['路人丁'] },
    { label: '戊线', pair: ['人物戊'] },
    { label: '主角线', pair: ['人物乙'] },
  ];
  assert.deepEqual(emSortLines(lines2, cast2).map((l) => l.label), ['主角线', '戊线', '丁线']);
  assert.deepEqual(emSortLines(lines, null), lines);
});
test('fitSvgText：存在、两图调用、maxW=cardW-20、测量不可用降级不报错', () => {
  assert.ok(/function fitSvgText\(textEl, maxW\)/.test(appSrc), '缺 fitSvgText');
  assert.ok(appSrc.includes('textEl.getComputedTextLength() <= maxW'), '未用 getComputedTextLength 实测');
  assert.ok(/\.join\(''\) \+ \(n > 0 \? '…' : ''\)/.test(appSrc), '缺逐字裁＋…');
  const calls = appSrc.match(/fitSvgText\(el, L\.cardW - 20\)/g) || [];
  assert.equal(calls.length, 2, `fitSvgText 两图调用应各 1（实测 ${calls.length}）`);
  assert.ok(/catch \(e\) \{ return; \}/.test(appSrc.match(/function fitSvgText[\s\S]*?\n}/)[0]), '缺降级不报错');
});
test('REQ-002 固定名栏＋行隔离：rail sticky、名栏 HTML 化、SVG 旧 lane text 移除、rowsep 线', () => {
  assert.ok(appSrc.includes('<div class="pw-lane-rail"'), '实力图缺 sticky 名栏');
  assert.ok(appSrc.includes('<div class="em-lane-rail"'), '情感图缺 sticky 名栏');
  assert.ok(!appSrc.includes('class="pw-lane-label"') && !appSrc.includes('class="em-lane-label"'), 'SVG 泳道名 text 未移除');
  assert.ok(/class="pw-rowsep"/.test(appSrc) && /class="em-rowsep"/.test(appSrc), '缺行隔离线');
  assert.ok(/#pw-graph \.pw-lane-rail, #em-graph \.em-lane-rail \{ position: sticky; left: 0;/.test(cssSrc), '名栏缺 sticky left 钉住');
  assert.ok(/background: var\(--map-rail\)/.test(cssSrc.match(/#pw-graph \.pw-lane-name[^}]*\}/)[0]), '名栏缺面板底色遮罩（QCK-317 口径：不透明 --map-rail）');
  assert.ok(/\.pw-rowsep, #em-graph \.em-rowsep \{ stroke: var\(--line-soft\)/.test(cssSrc), 'rowsep 缺 --line-soft 描边');
  assert.ok(/data-gutter/.test(appSrc) && appSrc.includes("querySelectorAll('.pw-lane-name')"), '缩放同步名栏缺接线');
});
test('REQ-004 表高限幅：pw-cap/em-cap 类入 markup 且 40vh 规则压过旧上限', () => {
  assert.ok(htmlSrc.includes('table-wrap pw-cap') , '维度表容器缺 pw-cap');
  assert.ok(htmlSrc.includes('table-wrap tall em-cap'), '情感线表容器缺 em-cap');
  const cap = cssSrc.match(/#nv-detail \.table-wrap\.pw-cap, #nv-detail \.table-wrap\.tall\.em-cap \{[^}]*max-height: 40vh[^}]*overflow: auto[^}]*\}/);
  assert.ok(cap, '缺 40vh 限幅规则');
  assert.ok(cssSrc.indexOf(cap[0]) > cssSrc.indexOf('#nv-detail .table-wrap.tall { max-height: 470px; }'), '限幅规则须排在旧上限之后（同特异后者胜）');
});
test('REQ-005 cast 缓存接线：mapCast 书键控、ensureMapCast 走 cast_view、两 tab 到位重渲', () => {
  assert.ok(/function mapCastFor\(book\)/.test(appSrc) && appSrc.includes('mapCast.book === book'), 'mapCastFor 未按书键控');
  assert.ok(/async function ensureMapCast\(\)/.test(appSrc) && appSrc.includes("call('cast_view', { file: cf })"), 'ensureMapCast 未走既有 cast_view RPC');
  assert.equal((appSrc.match(/ensureMapCast\(\)\.then\(\(\) => \{ if \(curBook === bk\) render(Power|Emotion)Tab\(\); \}\)/g) || []).length, 2, '两 tab 重渲接线不齐');
  assert.ok(appSrc.includes('pwLayout(derived, have, undefined, mapCastFor(curBook))'), '实力图未接 cast');
  assert.ok(/emSortLines\(emDeriveStages\(nvEmotion\.lines \|\| \[\], have\), mapCastFor\(curBook\)\)/.test(appSrc), '情感线入口未接排序');
});
