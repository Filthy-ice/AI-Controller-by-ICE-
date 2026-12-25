// CHG-016 脱敏单测：从 app.js 的 BEGIN/END-CHG016-LOGIC 标记块提取级联纯函数跑断言。
// 夹具全部脱敏命名：人物甲/人物乙/势力甲/势力乙/物品甲…。
// 跑法：cd crates/saobing-app/app && node --test tests/*.test.mjs
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import path from 'node:path';

const here = path.dirname(fileURLToPath(import.meta.url));
const src = readFileSync(path.join(here, '..', 'app.js'), 'utf8');
const m = src.match(/\/\/ BEGIN-CHG016-LOGIC[\s\S]*?\/\/ END-CHG016-LOGIC/);
assert.ok(m, 'app.js 里找不到 CHG016 纯逻辑标记块');
const { cascadeFacDelete, cascadePersonDelete, personCanonMap } = new Function(
  m[0] + '\nreturn { cascadeFacDelete, cascadePersonDelete, personCanonMap };',
)();

// 共用夹具：势力甲（别称「甲帮」）／势力乙；人物甲仅归属势力甲（别称「大甲」）；人物乙多归属（势力甲＋势力乙）
const mkFixture = () => ({
  people: [
    { name: '人物甲', aliases: '大甲', affil: [{ f: '势力甲', act: '加入' }] },
    { name: '人物乙', aliases: '', affil: [{ f: '势力甲', act: '加入' }, { f: '势力乙', act: '加入' }] },
  ],
  derived: { 人物甲: ['势力甲'], 人物乙: ['势力甲', '势力乙'] },
  edges: [
    { a: '大甲', b: '人物乙', rel: '结拜' },   // 甲端别称命中人物甲
    { a: '人物乙', b: '丙', rel: '师徒' },      // 不含人物甲
  ],
  items: [
    { name: '物品甲', ownerType: 'faction', ownerName: '甲帮', holders: '' },   // owner 别称命中势力甲
    { name: '物品乙', ownerType: 'faction', ownerName: '势力乙', holders: '' }, // 别的势力，不动
    { name: '物品丙', ownerType: '', ownerName: '', holders: '人物甲、人物乙' }, // 非势力归属，不动
  ],
  canon: { 势力甲: '势力甲', 甲帮: '势力甲', 势力乙: '势力乙' },
  facA: { std: '势力甲', names: ['势力甲', '甲帮'] },
});

test('势力级联·勾选删人物：单归属人物删行＋别称端点关系行删', () => {
  const f = mkFixture();
  const r = cascadeFacDelete(f.people, f.derived, f.edges, f.items, f.facA, { delPeople: true, delItems: false }, f.canon);
  assert.deepEqual(r.people.map((p) => p.name), ['人物乙']); // 仅归属势力甲的人物甲被删
  assert.deepEqual(r.removedPeople, ['人物甲']);
  assert.deepEqual(r.edges, [{ a: '人物乙', b: '丙', rel: '师徒' }]); // 大甲（别称）为端点的关系行删除
  assert.deepEqual(r.counts, { people: 1, edges: 1, affilEv: 1, items: 0 }); // 人物乙多归属：势力甲事件同时被清（REQ-001①）
  assert.deepEqual(r.items, f.items); // 未勾物品＝原样
});

test('势力级联·多归属人物：只清该势力归属事件不删行，原对象不被改写', () => {
  const f = mkFixture();
  const onlyB = {
    people: [{ name: '人物乙', aliases: '', affil: [{ f: '势力甲', act: '加入' }, { f: '势力乙', act: '加入' }] }],
    derived: { 人物乙: ['势力甲', '势力乙'] }, edges: [], items: [],
  };
  const r = cascadeFacDelete(onlyB.people, onlyB.derived, onlyB.edges, onlyB.items, f.facA, { delPeople: true, delItems: false }, f.canon);
  assert.equal(r.people.length, 1);            // 行保留
  assert.deepEqual(r.people[0].affil, [{ f: '势力乙', act: '加入' }]); // 归属事件清掉势力甲
  assert.deepEqual(onlyB.people[0].affil.length, 2);                  // 纯函数：输入不改写
  assert.equal(r.counts.affilEv, 1);
  assert.equal(r.counts.people, 0);
});

test('势力级联·勾选删物品：owner 别称归一命中势力才删', () => {
  const f = mkFixture();
  const r = cascadeFacDelete(f.people, f.derived, f.edges, f.items, f.facA, { delPeople: false, delItems: true }, f.canon);
  assert.deepEqual(r.items.map((i) => i.name), ['物品乙', '物品丙']);
  assert.equal(r.counts.items, 1);
  assert.equal(r.counts.people, 0); // 未勾人物＝零人物级联
  assert.deepEqual(r.people, f.people);
});

test('势力级联·默认不勾：零级联（人物/关系/物品全原样引用）', () => {
  const f = mkFixture();
  const r = cascadeFacDelete(f.people, f.derived, f.edges, f.items, f.facA, { delPeople: false, delItems: false }, f.canon);
  assert.equal(r.people, f.people);
  assert.equal(r.edges, f.edges);
  assert.equal(r.items, f.items);
  assert.deepEqual(r.counts, { people: 0, edges: 0, affilEv: 0, items: 0 });
  assert.deepEqual(r.removedPeople, []);
});

// 人物级联夹具：人物甲（别称大甲）＋人物乙；物品丁唯一持有人甲／物品戊多持有人／物品己 owner＝甲／物品庚 owner 别称
const mkPerson = () => ({
  people: [{ name: '人物甲', aliases: '大甲' }, { name: '人物乙', aliases: '' }],
  edges: [
    { a: '人物甲', b: '人物乙', rel: '仇敌' },
    { a: '大甲', b: '丁', rel: '救命恩人' },  // 别称端点
    { a: '人物乙', b: '丁', rel: '同门' },     // 不含甲，不动
  ],
  items: [
    { name: '物品丁', ownerType: '', ownerName: '', holders: '大甲' },          // 别称唯一持有人→删
    { name: '物品戊', ownerType: '', ownerName: '', holders: '人物甲、人物乙' }, // 多持有人→不动
    { name: '物品己', ownerType: 'person', ownerName: '大甲', holders: '' },     // owner 别称命中→删
    { name: '物品庚', ownerType: 'faction', ownerName: '势力甲', holders: '' },  // 势力 owner→不动
  ],
});

test('人物级联·勾选删关系：端点命中标准名或别称都删', () => {
  const f = mkPerson();
  const pcanon = personCanonMap(f.people);
  const r = cascadePersonDelete(f.edges, f.items, ['人物甲', '大甲'], { delEdges: true, delItems: false }, pcanon);
  assert.deepEqual(r.edges, [{ a: '人物乙', b: '丁', rel: '同门' }]);
  assert.equal(r.counts.edges, 2);
  assert.equal(r.counts.items, 0);
  assert.equal(r.items, f.items);
});

test('人物级联·勾选删物品：唯一持有人删行、多持有人不动、owner 命中删行', () => {
  const f = mkPerson();
  const pcanon = personCanonMap(f.people);
  const r = cascadePersonDelete(f.edges, f.items, ['人物甲', '大甲'], { delEdges: false, delItems: true }, pcanon);
  assert.deepEqual(r.items.map((i) => i.name), ['物品戊', '物品庚']);
  assert.equal(r.counts.items, 2);
  assert.equal(r.counts.edges, 0);
  assert.equal(r.edges, f.edges); // 未勾关系＝原样
});

test('人物级联·默认不勾：零级联', () => {
  const f = mkPerson();
  const pcanon = personCanonMap(f.people);
  const r = cascadePersonDelete(f.edges, f.items, ['人物甲', '大甲'], { delEdges: false, delItems: false }, pcanon);
  assert.equal(r.edges, f.edges);
  assert.equal(r.items, f.items);
  assert.deepEqual(r.counts, { edges: 0, items: 0 });
});

test('personCanonMap：标准名优先、别称映射、无名行不入表', () => {
  const m2 = personCanonMap([
    { name: '人物甲', aliases: '大甲、甲哥' },
    { name: '', aliases: '幽灵' },
    { name: '人物乙', aliases: '人物甲' }, // 别称撞已有标准名：标准名优先不覆盖
  ]);
  assert.equal(m2['大甲'], '人物甲');
  assert.equal(m2['甲哥'], '人物甲');
  assert.equal(m2['人物乙'], '人物乙');
  assert.equal(m2['人物甲'], '人物甲');
  assert.ok(!('幽灵' in m2));
});
