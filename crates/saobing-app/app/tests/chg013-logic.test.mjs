// CHG-013 脱敏单测：从 app.js 的 BEGIN/END-CHG013-LOGIC 标记块提取纯逻辑（过滤/排序/势力图 mermaid）跑断言。
// 跑法：node --test crates/saobing-app/app/tests/
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import path from 'node:path';

const here = path.dirname(fileURLToPath(import.meta.url));
const src = readFileSync(path.join(here, '..', 'app.js'), 'utf8');
const m = src.match(/\/\/ BEGIN-CHG013-LOGIC[\s\S]*?\/\/ END-CHG013-LOGIC/);
assert.ok(m, 'app.js 里找不到 CHG013 纯逻辑标记块');
const { peopleAffilMatch, sortPeopleByRole, facGraphMermaid, LEAD_ROLE_WORDS, NROLE_WORDS, NROLE_LEAD_WORDS, nroleNorm, nrClass, nrOptions, NROLE_CLS } = new Function(
  m[0] + '\nreturn { peopleAffilMatch, sortPeopleByRole, facGraphMermaid, LEAD_ROLE_WORDS, NROLE_WORDS, NROLE_LEAD_WORDS, nroleNorm, nrClass, nrOptions, NROLE_CLS };',
)();

const P = (name, kinds, n) => ({ name, kinds, orig: n === undefined ? {} : { n } });

test('钻取过滤：按推导归属含该势力命中', () => {
  const derived = { 人物甲: ['势力甲'], 人物乙: ['势力乙', '势力甲'], 人物丙: [] };
  assert.equal(peopleAffilMatch(derived, '人物甲', '势力甲'), true);
  assert.equal(peopleAffilMatch(derived, '人物乙', '势力甲'), true);
  assert.equal(peopleAffilMatch(derived, '人物丙', '势力甲'), false);
  assert.equal(peopleAffilMatch(derived, '人物甲', ''), true); // 空过滤＝全放行
  assert.equal(peopleAffilMatch(derived, '', '势力甲'), false); // 无名行过滤中不显示
});

test('身份排序：有主角——词表序前置＋其余 n 降序', () => {
  const rows = [
    P('人物甲', '龙套', 5),
    P('人物乙', '女主、门客', 2),
    P('人物丙', '主角', 9),
    P('人物丁', '路人', 1),
  ];
  const out = sortPeopleByRole(rows).map((p) => p.name);
  assert.deepEqual(out, ['人物丙', '人物乙', '人物甲', '人物丁']); // 主角先于女主（词表序），其余 5>2? 否：2在块1
});

test('身份排序：无主角——全表 n 降序且同 n 稳定', () => {
  const rows = [P('人物甲', '门客', 3), P('人物乙', '路人', 7), P('人物丙', '杂役', 3)];
  const out = sortPeopleByRole(rows).map((p) => p.name);
  assert.deepEqual(out, ['人物乙', '人物甲', '人物丙']);
});

test('身份排序：n 缺失按 0 处理', () => {
  const rows = [P('人物甲', '路人'), P('人物乙', '杂役', 1), P('人物丙', '领衔', 99)];
  const out = sortPeopleByRole(rows).map((p) => p.name);
  assert.deepEqual(out, ['人物丙', '人物乙', '人物甲']);
});

test('身份排序（QCK-331 新口径）：nrole 词表序最前块，kinds 词表与 n 降序兜底', () => {
  const P2 = (name, kinds, n, nrole) => ({ orig: { n }, name, kinds, nrole });
  const rows = [
    P2('人物甲', '路人', 9, ''),
    P2('人物乙', '门客', 2, '重要配角'),
    P2('人物丙', '主角', 3, ''),
    P2('人物丁', '掌柜', 7, '男主'),
    P2('人物戊', '修士', 1, '反派越界'),
    P2('人物己', '老板娘', 4, '女主'),
  ];
  const out = sortPeopleByRole(rows).map((p) => p.name);
  // 块0 nrole 词表序：男主丁＞女主己＞配角乙（越界戊不算）；块1 kinds 词表：主角丙；块2 n 降序：甲9＞戊1
  assert.deepEqual(out, ['人物丁', '人物己', '人物乙', '人物丙', '人物甲', '人物戊']);
  // 老书（全无 nrole）行为不变
  const legacy = [P2('人物甲', '路人', 9), P2('人物乙', '女主', 2)];
  assert.deepEqual(sortPeopleByRole(legacy).map((p) => p.name), ['人物乙', '人物甲']);
});
test('叙事角色词表与类名映射（QCK-331）', () => {
  assert.deepEqual(NROLE_WORDS, ['男主', '女主', '主角', '重要配角', '重要反派']);
  assert.deepEqual(NROLE_LEAD_WORDS, ['男主', '女主', '主角']);
  assert.equal(nroleNorm(' 男主 '), '男主');
  assert.equal(nroleNorm('反派'), '');
  assert.equal(nroleNorm(undefined), '');
  assert.equal(nrClass('重要反派'), 'nr-villain');
  assert.equal(nrClass('乱填'), '');
  assert.ok(/<option value="">/.test(nrOptions('')), '空选项在首位');
  assert.ok(/<option selected>女主<\/option>/.test(nrOptions('女主')));
});
test('势力图 mermaid：节点/上级链虚线/关系边实线带关系词', () => {
  const facs = [
    { name: '势力甲', type: '门派', parent: '势力乙' },
    { name: '势力乙', type: '总门', parent: '' },
  ];
  const fedges = [{ a: '势力甲', b: '势力乙', rel: '同盟' }, { a: '势力甲', b: '不存在的势力', rel: '敌对' }];
  const srcTxt = facGraphMermaid(facs, fedges);
  const lines = srcTxt.split('\n');
  // 与 castGraphSvg 同款解析正则逐行核验（防止生成出不被渲染器接受的行）
  assert.match(lines[0], /^(graph|flowchart)\s+/i);
  const nodeLines = lines.filter((l) => /^([A-Za-z0-9_]+)\["(.*)"\]$/.test(l));
  assert.equal(nodeLines.length, 2);
  const edgeLines = lines.filter((l) => /^([A-Za-z0-9_]+)\s*(-\.->|-->)\s*(?:\|"(.*?)"\|\s*)?([A-Za-z0-9_]+)$/.test(l));
  assert.equal(edgeLines.length, 2); // 上级链 + 同盟；指向未知势力的行被丢弃
  assert.ok(edgeLines.some((l) => l.includes('-.->') && l.includes('上级'))); // 上级链＝虚线边型
  assert.ok(edgeLines.some((l) => l.includes('-->') && l.includes('同盟'))); // 关系边＝实线＋关系词
  assert.deepEqual(LEAD_ROLE_WORDS, ['主角', '男主', '女主', '领衔']);
});
