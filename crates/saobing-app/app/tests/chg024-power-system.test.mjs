// CHG-024 脱敏单测：从 app.js 的 BEGIN/END-CHG024-LOGIC 标记块提取实力体系纯函数，
// 断言派生点亮（与 Rust n23 同规则）、全局 seq 图↔表对齐、行编辑回传剔除派生字段、
// 势力组合行解析越界丢弃、章号横轴×实体泳道布局坐标与 frontier/自适应画布；
// 另加子页签/渲染/确认弹窗/图标化/样式外置源码守卫。夹具全脱敏：人物甲/乙、势力甲、测试书甲。
// 跑法：cd crates/saobing-app/app && node --test tests/*.test.mjs
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import path from 'node:path';

const here = path.dirname(fileURLToPath(import.meta.url));
const appSrc = readFileSync(path.join(here, '..', 'app.js'), 'utf8');
const htmlSrc = readFileSync(path.join(here, '..', 'index.html'), 'utf8');
const cssSrc = readFileSync(path.join(here, '..', 'style.css'), 'utf8');
const dlgSrc = readFileSync(path.join(here, '..', 'dialog.js'), 'utf8');

const m = appSrc.match(/\/\/ BEGIN-CHG024-LOGIC[\s\S]*?\/\/ END-CHG024-LOGIC/);
assert.ok(m, 'app.js 里找不到 CHG024 纯逻辑标记块');
const { PW_KNOWN_TYPES, pwIsDual, pwDimName, pwDeriveChanges, pwSeqAssign, pwApplyChangeEdits, pwKnownToText, pwKnownFromText, pwUnrevealedLabel, pwLayout } =
  new Function(m[0] + '\nreturn { PW_KNOWN_TYPES, pwIsDual, pwDimName, pwDeriveChanges, pwSeqAssign, pwApplyChangeEdits, pwKnownToText, pwKnownFromText, pwUnrevealedLabel, pwLayout };')();

// 夹具全脱敏
const dimsFixture = () => [
  { id: 'D1', name: '战力', kind: '武斗', dual: true, scale: '一到十', anchor_rule: '明写战果', expr: '以破坏面呈现' },
  { id: 'D2', name: '资源', kind: '底蕴', dual: false, scale: '档位', anchor_rule: '明写储备', expr: '以家底呈现' },
];
const changesFixture = () => [
  { id: 'C1', anchor: 1, entity: '人物甲', entity_kind: 'char', dim: 'D1', direction: '升', magnitude: '一档', reason: '奇遇', expr: '剑势更沉', source: 'plan' },
  { id: 'C2', anchor: 3, entity: '人物甲', entity_kind: 'char', dim: 'D1', direction: '降', magnitude: '', reason: '重伤', expr: '', source: 'extract' },
  { id: 'C3', anchor: 2, entity: '势力甲', entity_kind: 'faction', dim: 'D2', direction: '升', magnitude: '未知', reason: '吞并', expr: '', source: 'plan' },
];

test('pwIsDual 与后端 v_dual 同口径：true/1/是/yes/y 为真，其余假', () => {
  assert.equal(pwIsDual(true), true);
  assert.equal(pwIsDual('是'), true);
  assert.equal(pwIsDual('YES'), true);
  assert.equal(pwIsDual(2), true);
  assert.equal(pwIsDual(0), false);
  assert.equal(pwIsDual(false), false);
  assert.equal(pwIsDual(undefined), false);
  assert.equal(pwIsDual('否'), false);
});

test('pwDimName：id 与名称双通道解析；解析不到原样回传', () => {
  const dims = dimsFixture();
  assert.equal(pwDimName(dims, 'D1'), '战力');
  assert.equal(pwDimName(dims, '战力'), '战力');
  assert.equal(pwDimName(dims, 'D9'), 'D9');
});

test('派生点亮：have=0（新书未写）→ 全 locked、无 lit、无 current', () => {
  const d = pwDeriveChanges(changesFixture(), 0);
  for (const c of d) {
    assert.equal(c.lit, false);
    assert.equal(c.locked, true);
    assert.equal(c.current, false);
  }
});

test('派生点亮：have=3 → anchor<=3 lit、anchor>3 locked、每实体每 dim 最后 lit 为 current', () => {
  const cs = changesFixture().concat([{ id: 'C4', anchor: 5, entity: '人物甲', entity_kind: 'char', dim: 'D1', direction: '升', magnitude: '', reason: '突破', expr: '', source: 'extract' }]);
  const d = pwDeriveChanges(cs, 3);
  assert.deepEqual(d.map((c) => c.id), ['C1', 'C3', 'C2', 'C4']); // 按 anchor 稳定排
  assert.deepEqual(d.map((c) => c.lit), [true, true, true, false]);
  assert.deepEqual(d.map((c) => c.current), [false, true, true, false]); // C2＝甲·D1 最后 lit；C3＝势力甲·D2
});

test('派生点亮：同 anchor 同实体同 dim 多条 → current 取排序后末条（镜像后端逐条覆盖）', () => {
  const cs = [
    { id: 'A', anchor: 2, entity: '人物甲', dim: 'D1', direction: '升' },
    { id: 'B', anchor: 2, entity: '人物甲', dim: 'D1', direction: '降' },
  ];
  const d = pwDeriveChanges(cs, 2);
  assert.deepEqual(d.map((c) => c.current), [false, true]);
});

test('pwSeqAssign 图↔表对齐：全局 seq 按 (anchor, 原序) 稳定编号 1..N', () => {
  const d = pwDeriveChanges(changesFixture(), 0);
  const seq = pwSeqAssign(d);
  assert.equal(seq.get(0), 1);
  assert.equal(seq.get(1), 2);
  assert.equal(seq.get(2), 3);
});

test('pwApplyChangeEdits：只回传可编辑字段；id/entity/entity_kind/source 透传；seq/lit/locked/current 剔除', () => {
  const base = pwDeriveChanges(changesFixture(), 3); // 带派生字段
  const edits = [
    { ci: 0, anchor: 4, magnitude: '两档', reason: '奇遇改' },
    { ci: 2, direction: '降' },
    { ci: 9, reason: '越界忽略' },
  ];
  const out = pwApplyChangeEdits(base, edits);
  assert.equal(out[0].anchor, 4);
  assert.equal(out[0].magnitude, '两档');
  assert.equal(out[0].reason, '奇遇改');
  assert.equal(out[2].direction, '降');
  assert.equal(out[0].id, 'C1');
  assert.equal(out[0].entity, '人物甲');
  assert.equal(out[0].entity_kind, 'char');
  assert.equal(out[0].source, 'plan');
  assert.equal(out[2].source, 'extract');
  for (const c of out) {
    assert.ok(!('lit' in c) && !('locked' in c) && !('current' in c) && !('seq' in c),
      'collect 回传不得携带派生字段（后端重编重派生）');
  }
});

test('pwApplyChangeEdits：空 dim/方向编辑不回退原值；锚点负数钳到 0', () => {
  const out = pwApplyChangeEdits([{ id: 'C1', anchor: -3, entity: '人物甲', dim: 'D1', direction: '升', source: 'plan' }], [{ ci: 0, dim: '', direction: '' }]);
  assert.equal(out[0].anchor, 0);
  assert.equal(out[0].dim, 'D1');
  assert.equal(out[0].direction, '升');
});

test('势力组合行解析：越界类型或空引用丢弃、全字段透传、往返一致', () => {
  const known = [
    { type: '人物', ref: '人物甲', contribution: '主力', evidence: '第1章' },
    { type: '底蕴', ref: '庚城', contribution: '', evidence: '' },
  ];
  assert.equal(pwKnownFromText(pwKnownToText(known)).length, 2);
  const junk = pwKnownFromText('护山阵｜ missing ｜无此类型\n人物｜｜空引用\n物品｜物品甲｜库藏｜第2章');
  assert.equal(junk.length, 1);
  assert.deepEqual(junk[0], { type: '物品', ref: '物品甲', contribution: '库藏', evidence: '第2章' });
  assert.deepEqual(PW_KNOWN_TYPES, ['人物', '底蕴', '关系', '物品', '持有者']);
});

test('pwUnrevealedLabel：存在→含推断程度；未标注≠无余量（未知是一等合法状态）', () => {
  assert.equal(pwUnrevealedLabel({ exists: true, note: '灭亡都未全展示', confidence: '低' }), '存在 · 推断程度：低 · 灭亡都未全展示');
  assert.equal(pwUnrevealedLabel({ exists: true, note: '', confidence: '' }), '存在');
  assert.equal(pwUnrevealedLabel({ exists: false, note: '', confidence: '' }), '未标注');
  assert.equal(pwUnrevealedLabel(null), '未标注');
});

test('pwLayout：章号横轴×实体泳道、同 anchor 错位、画布自适应含 pad、frontier 居中列间隙', () => {
  const d = pwDeriveChanges(changesFixture(), 2);
  d.forEach((c, i) => { c.seq = i + 1; });
  const L = pwLayout(d, 2);
  assert.equal(L.lanes.length, 2); // 人物甲 / 势力甲
  const c1 = L.cards.find((c) => c.ci === 0);
  assert.equal(c1.x, L.left); // anchor=1 列首
  const c3 = L.cards.find((c) => c.ci === 1);
  assert.equal(c3.anchor, 2);
  assert.equal(c3.x, L.left + 1 * L.colW);
  assert.ok(L.W >= c3.x + L.cardW + L.pad, '画布按内容自适应含 pad（不裁剪）');
  assert.equal(L.frontierX, L.left + 2 * L.colW - Math.round((L.colW - L.cardW) / 2));
});

test('pwLayout：同实体同 anchor 双卡片错位不重叠', () => {
  const cs = [
    { anchor: 2, entity: '人物甲', dim: 'D1', direction: '升', lit: true },
    { anchor: 2, entity: '人物甲', dim: 'D2', direction: '升', lit: true },
  ];
  const L = pwLayout(cs, 3);
  assert.equal(L.cards.length, 2);
  assert.notEqual(L.cards[0].x, L.cards[1].x);
});

// ---------- 源码守卫 ----------

test('G-子页签：index.html 有 power 子页签＋pane 关键节点（pw-split/pw-graph/pw-table-toggle/四表/维度区）', () => {
  assert.ok(htmlSrc.includes('data-sub="power"'), '缺实力子页签按钮');
  assert.ok(htmlSrc.includes('data-pane="nv" data-val="power"'), '缺实力 pane');
  assert.ok(htmlSrc.includes('id="pw-split"'), '缺 pw-split 双栏');
  assert.ok(htmlSrc.includes('id="pw-graph"'), '缺 #pw-graph 变化时间线');
  assert.ok(htmlSrc.includes('id="pw-table-toggle"'), '缺 #pw-table-toggle 折叠拖宽');
  assert.ok(htmlSrc.includes('id="pw-dim-table"'), '缺维度配置表');
  assert.ok(htmlSrc.includes('id="pw-change-table"'), '缺实力变化表');
  assert.ok(htmlSrc.includes('id="pw-char-table"'), '缺人物实力表');
  assert.ok(htmlSrc.includes('id="pw-faction-table"'), '缺势力实力表');
  for (const t of ['pw-dim-table', 'pw-change-table', 'pw-char-table', 'pw-faction-table']) {
    const tbl = htmlSrc.match(new RegExp('id="' + t + '"[^>]*'));
    assert.ok(/class="edit-tbl"/.test(tbl[0]) && /data-equal-cols="1"/.test(tbl[0]), t + ' 须 edit-tbl＋data-equal-cols 无横向滚动');
  }
});

test('G-btn-row：data-nvpw 四按钮齐（dimensions/extract/save/refresh）', () => {
  for (const a of ['dimensions', 'extract', 'save', 'refresh']) {
    assert.ok(htmlSrc.includes('data-nvpw="' + a + '"'), '缺按钮 data-nvpw=' + a);
  }
});

test('G-BTN_META：nvpw 四条齐＋applyIconButtons 选择器/key 数组含 nvpw＋行内相邻图标互异', () => {
  for (const a of ['dimensions', 'extract', 'save', 'refresh']) {
    assert.ok(appSrc.includes("'nvpw:" + a + "'"), 'BTN_META 缺 nvpw:' + a);
  }
  assert.ok(appSrc.includes('button[data-nvpw]'), 'applyIconButtons 选择器缺 button[data-nvpw]');
  assert.ok(/for \(const a of \[[^\]]*'nvpw'/.test(appSrc), 'applyIconButtons key 数组缺 nvpw');
  const icons = ['dimensions', 'extract', 'save', 'refresh'].map((a) => appSrc.match(new RegExp("'nvpw:" + a + "': \\['([a-z_]+)'"))[1]);
  assert.equal(icons[0], 'ledger');
  for (let i = 0; i < icons.length - 1; i++) assert.notEqual(icons[i], icons[i + 1], '行内相邻按钮图标不得重复');
  assert.equal(new Set(icons).size, icons.length);
});

test('G-接线：applySub power 钩子＋loadNovelDetail 取 d.power＋归档锁 data-nvpw＋换书重置＋监听器', () => {
  assert.ok(/key === 'nv' && val === 'power'[\s\S]{0,80}loadNovelDetail\(\)[\s\S]{0,40}renderPowerTab\(\)/.test(appSrc), 'applySub 缺 power 钩子');
  assert.ok(appSrc.includes('nvPower = d.power ||'), 'loadNovelDetail 未取 d.power');
  assert.ok(appSrc.includes("[data-nvtl],[data-nvem],[data-nvpw]')"), 'applyNvArchiveLock 选择器缺 data-nvpw');
  assert.ok(/nvEmoAutoBook = '';\n  nvPower = null;/.test(appSrc), 'openBookDetail 缺换书重置 nvPower');
  assert.ok(appSrc.includes("querySelectorAll('[data-nvpw]')"), '缺 data-nvpw 点击监听');
});

test('G-自动提取一次：plan 就绪＋维度已定义＋变化缺才 force=false，每书一次，归档/忙不触发；手动 force=true', () => {
  assert.ok(/pwPlanReady && !nvArchived && !nvJobWasBusy && \(nvPower\.dimensions \|\| \[\]\)\.length && !\(nvPower\.changes \|\| \[\]\)\.length && nvPwAutoBook !== curBook/.test(appSrc), '自动提取守卫条件不符');
  assert.ok(appSrc.includes("startNovelJob('power_extract', { ...nvSrv(), force: false });"), '自动提取须 force=false');
  assert.ok(appSrc.includes("nvPwAutoBook = curBook;"), '每书一次记账缺失');
  assert.ok(appSrc.includes("startNovelJob('power_extract', { ...nvSrv(), force: true });"), '手动重建须 force=true');
});

test('G-单值隐里列：hidden 输入仅双值维度渲染；collect 单值维度不回传 hidden；全单值整列隐', () => {
  assert.ok(/const hid = dual[\s\S]{0,400}: '<td class="pw-col-hid muted">—<\/td>'/.test(appSrc), 'renderPowerEntTable 单值维度行须显示占位不渲染里值输入');
  assert.ok(appSrc.includes('if (dualById[dim]) o.hidden = ed.hidden;'), 'collectPowerDoc 单值维度不得回传 hidden（后端越界整条剔除）');
  assert.ok(appSrc.includes("table.classList.toggle('pw-nodual', !dualAny)"), '全维度单值时须整列隐里值');
});

test('G-势力视图不臆造总和：known/unrevealed 只标注展示，无求和逻辑', () => {
  const seg = appSrc.slice(appSrc.indexOf('// ---------- 实力体系标签页（CHG-024） ----------'), appSrc.indexOf('// ---------- 人物表标签页 ----------'));
  assert.ok(seg.includes('pwKnownToText') && seg.includes('pwUnrevealedLabel'), '势力组合/未揭示展示缺失');
  assert.ok(!/reduce\s*\(/.test(seg), '实力前端不得出现求和逻辑（势力总和绝不臆造）');
  assert.ok(!/总战力|合计/.test(seg), '不得出现总战力/合计文案');
  assert.ok(seg.includes('绝不臆造总和'), '未揭示标注须带不臆造口径提示');
});

test('G-确认弹窗：handleNovelAsk power_dimensions 分支＋应答 {dimensions}/cancel＋dialog.js power_dims 收集', () => {
  assert.ok(appSrc.includes("} else if (k === 'power_dimensions') {"), 'handleNovelAsk 缺 power_dimensions 分支');
  assert.ok(appSrc.includes("collectKind: 'power_dims'"), '确认按钮缺 collectKind power_dims');
  assert.ok(appSrc.includes('answer = { cancel: true };'), '取消应答缺失');
  assert.ok(dlgSrc.includes("if (kind === 'power_dims')"), 'dialog.js 缺 power_dims 收集分支');
  assert.ok(dlgSrc.includes("return { dimensions };"), 'power_dims 应答结构须为 {dimensions:[...]}');
  assert.ok(dlgSrc.includes('data-pdim-row') && dlgSrc.includes('drop'), '弃用行不回传');
});

test('G-样式外置：style.css 含 CHG-024 #pw-* 块（语义变量零硬编码暗底）＋index.html 无内联 style/script（QCK-309 同口径）', () => {
  assert.ok(/\/\* CHG-024 实力体系子页签样式/.test(cssSrc), 'style.css 缺 CHG-024 块注释锚点');
  const graphRules = cssSrc.match(/^#pw-graph[^{]*\{/gm) || [];
  assert.ok(graphRules.length >= 10, '#pw-graph 作用域规则不足');
  assert.ok(/#pw-graph \{[^}]*background: var\(--map-rail\)/.test(cssSrc), '缺 #pw-graph 容器规则（QCK-319 口径：不透明 --map-rail 实底）');
  const bad = (cssSrc.match(/#pw-[^{]*\{[^}]*(background|color|border[^:]*):\s*#[0-9a-fA-F]{3,8}/g) || []);
  assert.equal(bad.length, 0, 'CHG-024 样式出现硬编码色值：' + bad.join(' | '));
  assert.ok(!htmlSrc.includes('<style'), 'index.html 出现内联 <style>（QCK-309 G1 同口径）');
  assert.ok(!/<script(?![^>]*src=)/.test(htmlSrc), 'index.html 出现无 src 内联 <script>（QCK-309 G2 同口径）');
});

test('G-QCK310-收起特异性：#pw-split .tl-table-pane 规则体不得含 display/flex-direction，收起规则 display:none 须存在', () => {
  const block = cssSrc.match(/#pw-split \.tl-table-pane \{([^}]*)\}/);
  assert.ok(block, 'style.css 缺 #pw-split .tl-table-pane 规则');
  assert.ok(!/\bdisplay\s*:/.test(block[1]), 'QCK-310：#pw-split .tl-table-pane 内的 display 声明会以 ID 特异性 (1-1-0) 压过收起规则 (0-3-0)，致收起不完全');
  assert.ok(!/flex-direction\s*:/.test(block[1]), 'QCK-310：flex-direction 由基规则提供，pw 覆盖规则不得重复声明');
  assert.ok(/\.tl-split\.table-collapsed \.tl-table-pane \{[^}]*display:\s*none/.test(cssSrc), '收起规则 .tl-split.table-collapsed .tl-table-pane{display:none} 缺失');
  assert.ok(/\.tl-table-pane \{[^}]*display:\s*flex[^}]*flex-direction:\s*column/.test(cssSrc), '基规则 .tl-table-pane 须提供 display:flex 与 flex-direction:column');
});
