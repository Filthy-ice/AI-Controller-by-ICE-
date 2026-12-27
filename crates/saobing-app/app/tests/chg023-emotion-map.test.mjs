// CHG-023 脱敏单测：从 app.js 的 BEGIN/END-CHG023-LOGIC 标记块提取情感线纯函数，
// 断言派生点亮（与 Rust n22 同规则）、全局 seq 图↔表对齐、行编辑回传剔除派生字段、
// 章号横轴×泳道布局坐标与 frontier/自适应画布；另加子页签/接线源码守卫。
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

const m = appSrc.match(/\/\/ BEGIN-CHG023-LOGIC[\s\S]*?\/\/ END-CHG023-LOGIC/);
assert.ok(m, 'app.js 里找不到 CHG023 纯逻辑标记块');
const { emSplitPair, emDeriveStages, emSeqAssign, emFlatRows, emApplyRowEdits, emLayout } =
  new Function(m[0] + '\nreturn { emSplitPair, emDeriveStages, emSeqAssign, emFlatRows, emApplyRowEdits, emLayout };')();

// 夹具全脱敏：人物甲/乙/丙、测试书甲
const linesFixture = () => [
  { id: 'L1', pair: ['人物甲', '人物乙'], label: '人物甲×人物乙', stages: [
    { id: 'S1', anchor: 1, title: '初遇试探', from: '陌生', to: '试探', note: '' },
    { id: 'S2', anchor: 3, title: '误会和解', from: '猜疑', to: '信任', note: '' },
    { id: 'S3', anchor: 5, title: '生死相托', from: '信任', to: '托付', note: '' },
  ] },
  { id: 'L2', pair: ['人物甲', '人物丙'], label: '', stages: [
    { id: 'S4', anchor: 2, title: '结盟', from: '陌生', to: '同盟', note: '' },
    { id: 'S5', anchor: 4, title: '反目', from: '同盟', to: '敌对', note: '' },
  ] },
];

test('派生点亮：have=0（新书未写）→ 全 locked、无 lit、无 current', () => {
  const d = emDeriveStages(linesFixture(), 0);
  for (const l of d) for (const s of l.stages) {
    assert.equal(s.lit, false);
    assert.equal(s.locked, true);
    assert.equal(s.current, false);
  }
});

test('派生点亮：have=3 → anchor<=3 lit、anchor>3 locked、每线 current＝最后 lit', () => {
  const d = emDeriveStages(linesFixture(), 3);
  const L1 = d[0].stages, L2 = d[1].stages;
  assert.deepEqual(L1.map((s) => s.lit), [true, true, false]);
  assert.deepEqual(L1.map((s) => s.locked), [false, false, true]);
  assert.deepEqual(L1.map((s) => s.current), [false, true, false]); // 第3章阶段为当前
  // L2 最后 lit 是 anchor=2（3<4）
  assert.deepEqual(L2.map((s) => s.lit), [true, false]);
  assert.deepEqual(L2.map((s) => s.current), [true, false]);
});

test('派生点亮：同 anchor 保原序（稳定排序），current 取末个 lit', () => {
  const lines = [{ id: 'L1', pair: ['人物甲', '人物乙'], stages: [
    { id: 'A', anchor: 3 }, { id: 'B', anchor: 1 }, { id: 'C', anchor: 3 },
  ] }];
  const d = emDeriveStages(lines, 3);
  assert.deepEqual(d[0].stages.map((s) => s.id), ['B', 'A', 'C']);
  assert.deepEqual(d[0].stages.map((s) => s.current), [false, false, true]); // 同 anchor 取后者
});

test('seq 图↔表对齐：全局 seq 跨线按 (anchor,线序,线内序) 稳定编号 1..N', () => {
  const d = emDeriveStages(linesFixture(), 0);
  const seqMap = emSeqAssign(d);
  // 锚定序列：1(L1S0) 2(L2S0) 3(L1S1) 4(L2S1) 5(L1S2) → seq 1..5
  assert.equal(seqMap.get('0:0'), 1);
  assert.equal(seqMap.get('1:0'), 2);
  assert.equal(seqMap.get('0:1'), 3);
  assert.equal(seqMap.get('1:1'), 4);
  assert.equal(seqMap.get('0:2'), 5);
  const flat = emFlatRows(d, seqMap);
  assert.equal(flat.length, 5);
  // 表按线序排（线内按 anchor），每行 seq 与 seqMap 一致（图卡 #seq＝表格序号列同一来源）
  assert.deepEqual(flat.map((r) => r.seq), [1, 3, 5, 2, 4]);
});

test('emApplyRowEdits：写回可编辑字段；派生只读字段（seq/lit/locked/current）被剔除不回传', () => {
  const base = emDeriveStages(linesFixture(), 3); // 带 lit/locked/current
  const edits = [
    { li: 0, si: 1, anchor: 4, title: '改名和解', note: '补注' },
    { li: 1, si: 0, pair: ['人物甲', '人物丙'], label: '甲丙同盟' },
    { li: 9, si: 0, title: '越界忽略' },
  ];
  const out = emApplyRowEdits(base, edits);
  assert.equal(out[0].stages[1].title, '改名和解');
  assert.equal(out[0].stages[1].anchor, 4);
  assert.equal(out[0].stages[1].note, '补注');
  assert.equal(out[1].label, '甲丙同盟');
  for (const l of out) for (const s of l.stages) {
    assert.ok(!('lit' in s) && !('locked' in s) && !('current' in s) && !('seq' in s),
      'collect 回传不得携带派生字段（后端重编重派生）');
  }
});

test('emApplyRowEdits：pair 非恰 2 人的编辑被忽略（后端丢弃线，前端不臆造）', () => {
  const out = emApplyRowEdits(linesFixture(), [{ li: 0, si: 0, pair: ['人物甲'] }]);
  assert.deepEqual(out[0].pair, ['人物甲', '人物乙']);
});

test('emSplitPair：顿号/逗号/×分隔去空', () => {
  assert.deepEqual(emSplitPair('人物甲、人物乙'), ['人物甲', '人物乙']);
  assert.deepEqual(emSplitPair('人物甲 , 人物乙 ,'), ['人物甲', '人物乙']);
  assert.deepEqual(emSplitPair('人物甲×人物乙'), ['人物甲', '人物乙']);
});

test('emLayout：x＝章号横轴、y＝泳道；同线同 anchor 卡片右移错位不叠死', () => {
  const lines = [{ id: 'L1', pair: ['人物甲', '人物乙'], stages: [
    { id: 'A', anchor: 1 }, { id: 'B', anchor: 3 }, { id: 'C', anchor: 3 },
  ] }];
  const d = emDeriveStages(lines, 2);
  const L = emLayout(d, 2);
  assert.equal(L.cards.length, 3);
  assert.equal(L.cards[0].x, L.left); // 第1章列
  assert.equal(L.cards[1].x, L.left + 2 * L.colW); // 第3章列
  assert.equal(L.cards[2].x, L.left + 2 * L.colW + Math.round(L.cardW * 0.4)); // 同列错位
  assert.equal(L.cards[0].y, L.cards[1].y); // 同泳道
});

test('emLayout：frontier 竖线在第 have 与 have+1 列分界；have=0 在首列左缘前', () => {
  const d = emDeriveStages(linesFixture(), 3);
  const L3 = emLayout(d, 3);
  assert.equal(L3.frontierX, L3.left + 3 * L3.colW - Math.round((L3.colW - L3.cardW) / 2));
  const L0 = emLayout(d, 0);
  assert.equal(L0.frontierX, L0.left - Math.round((L0.colW - L0.cardW) / 2));
});

test('emLayout：画布按内容自适应含 pad（最右卡片/最下泳道不被裁剪）', () => {
  const d = emDeriveStages(linesFixture(), 0);
  const L = emLayout(d, 0);
  const right = Math.max.apply(null, L.cards.map((c) => c.x + c.w));
  assert.ok(L.W >= right + L.pad, `W=${L.W} 应 ≥ ${right + L.pad}`);
  assert.ok(L.H >= L.top + 2 * L.rowGap + L.pad);
  assert.ok(L.W >= 560 && L.H >= 220); // 空/小内容下限
  assert.equal(L.maxAnchor, 5);
});

// ---------- 源码守卫 ----------

test('index.html：情感线子页签＋pane 注册（镜像 timeline pane）', () => {
  assert.ok(/<button class="subtab" data-sub="emotion">情感线<\/button>/.test(htmlSrc), '缺子页签按钮');
  assert.ok(/data-pane="nv" data-val="emotion"/.test(htmlSrc), '缺 pane 注册');
  const pane = htmlSrc.match(/<div class="tabpane hidden" data-pane="nv" data-val="emotion">[\s\S]*?<\/div>\s*\n\s*<div class="tabpane hidden" data-pane="nv" data-val="power">/);
  assert.ok(pane, 'emotion pane 结构异常');
  const p = pane[0];
  assert.ok(/id="em-note"/.test(p) && /id="em-split"/.test(p) && /id="em-graph"/.test(p) && /id="em-table-toggle"/.test(p) && /id="em-table"/.test(p), 'pane 内关键节点缺失');
  assert.ok(/class="tl-split table-collapsed" id="em-split"/.test(p), 'em-split 应镜像 tl-split 双栏结构');
  assert.ok(/<table id="em-table" class="edit-tbl" data-equal-cols="1">/.test(p), '表格应复用 edit-tbl＋data-equal-cols（无横向滚动自适应）');
  const ths = (p.match(/<th[\s>]/g) || []).length;
  assert.equal(ths, 9, '列＝序号|情感线|阶段|锚定章|起|终|状态|备注|操作 共 9 列');
  assert.ok(/data-nvem="extract"/.test(p) && /data-nvem="save"/.test(p) && /data-nvem="refresh"/.test(p), '按钮行缺 extract/save/refresh');
});

test('情感线样式用主题语义变量，不硬编码暗底（QCK-309 外移至 style.css；CHG-022 预览面板教训）', () => {
  const block = cssSrc.match(/\/\* CHG-023 情感线子页签样式[\s\S]*$/);
  assert.ok(block, 'style.css 缺 CHG-023 外移样式块');
  assert.ok(/#em-graph \{[^}]*background: var\(--map-rail\)/.test(block[0]), '#em-graph 底色须走不透明语义变量（QCK-319 口径：地图容器统一 --map-rail 实底）');
  assert.ok(!/rgba\(5, 9, 19/.test(block[0]), '不得复用硬编码暗底');
});

test('app.js：applySub/换书重置/loadNovelDetail 取数/归档锁 全链路接线', () => {
  assert.ok(/if \(key === 'nv' && val === 'emotion'\) \{ if \(!nvEmotion\) loadNovelDetail\(\); else renderEmotionTab\(\); \}/.test(appSrc), 'applySub 缺 emotion 钩子');
  assert.ok(/nvEmotion = d\.emotion \|\| \{ version: 1, have: 0, frontier: 0, lines: \[\] \};/.test(appSrc), 'loadNovelDetail 未取 d.emotion');
  assert.ok(/detail\.querySelectorAll\('\[data-nvact\][^']*\[data-nvem\]/.test(appSrc), 'applyNvArchiveLock 未含 data-nvem 禁用');
  const reset = appSrc.match(/nvTimeline = null;[\s\S]{0,120}nvEmoAutoBook = '';/);
  assert.ok(reset, '换书未重置情感线状态');
});

test('app.js：自动提取一次钩子（force=false＋每书一次＋归档/忙不触发），手动提取 force=true', () => {
  const auto = appSrc.match(/const emPlanReady = [^\n]+;[\s\S]{0,260}startNovelJob\('emotion_extract', \{ \.\.\.nvSrv\(\), force: false \}\);/);
  assert.ok(auto, '缺自动提取一次钩子');
  assert.ok(/!nvArchived/.test(auto[0]) && /nvEmoAutoBook !== curBook/.test(auto[0]) && /!nvJobWasBusy/.test(auto[0]), '自动触发须守：未归档/每书一次/作业空闲');
  assert.ok(/nvEmoAutoBook = curBook;\n\s*startNovelJob\('emotion_extract'/.test(appSrc), '发起前须先落每书一次标记');
  assert.ok(/startNovelJob\('emotion_extract', \{ \.\.\.nvSrv\(\), force: true \}\)/.test(appSrc), '手动提取/重建须 force=true');
});

test('app.js：save 走 novel_sync emotion_save＋novel_detail 重读（镜像 saveTimelineTab）', () => {
  assert.ok(/op: 'emotion_save', name: curBook, emotion: \{ lines: nvEmotion\.lines \}/.test(appSrc), 'save 未走 emotion_save 且只回传 lines');
  assert.ok(/const d = await call\('novel_detail', \{ name: curBook \}\);\s*\n\s*nvDetail = d;\s*\n\s*nvEmotion = d\.emotion/.test(appSrc), 'save 后未重读 novel_detail');
});

test('app.js：表格行编辑复用 formBox＋「全」「删」按钮＋删＝移除 stage 后保存', () => {
  assert.ok(/formBox\('情感线节点 · 查看\/编辑整行'/.test(appSrc), '行编辑器未复用 formBox');
  // QCK-308 最小同步：全/删由文字按钮改图标按钮（data-emrow/emdel 接线不变）
  assert.ok(/data-emrow="\$\{i\}"[\s\S]{0,200}\$\{ICONS\.view\}<\/button>/.test(appSrc), '缺「全」图标按钮');
  assert.ok(/data-emdel="\$\{i\}"[\s\S]{0,220}\$\{ICONS\.del\}<\/button>/.test(appSrc), '缺「删」图标按钮');
  const del = appSrc.match(/tb\.querySelectorAll\('\[data-emdel\]'[\s\S]*?await saveEmotionTab\(\);/);
  assert.ok(del && /lines\[li\]\.stages\.splice\(si, 1\)/.test(del[0]), '删须＝从 lines 移除该 stage 并保存（旧文件后端自动备份）');
});

test('app.js：拖宽/折叠走 localStorage sb_em_split_pct/sb_em_table_open；pan/zoom 镜像时间线 0.5–2', () => {
  assert.ok(/localStorage\.setItem\('sb_em_split_pct', emSplitPct\.toFixed\(1\)\)/.test(appSrc), '缺拖宽持久化');
  assert.ok(/localStorage\.setItem\('sb_em_table_open', nvEmTableOpen \? '1' : '0'\)/.test(appSrc), '缺折叠持久化');
  assert.ok(/nvEmZoom = Math\.max\(0\.5, Math\.min\(2, \(nvEmZoom \|\| 1\) \* \(ev\.deltaY < 0 \? 1\.1 : 0\.9\)\)\)/.test(appSrc), '缺 Ctrl+滚轮缩放 0.5–2');
  assert.ok(/ev\.target\.closest\('\.em-card'\)/.test(appSrc), '空白拖动平移须避开节点卡片');
  assert.ok(/document\.querySelectorAll\('\[data-nvem\]'\)\.forEach\(\(b\) => b\.addEventListener\('click', \(\) => onNvEmotionAct\(b\.dataset\.nvem\)\)\)/.test(appSrc), '缺 data-nvem 接线');
});

test('app.js：图卡 class 三态（lit/current/locked）＋frontier 竖线＋data-emseq 与表格序号同源', () => {
  const g = appSrc.match(/function renderEmotionGraph[\s\S]*?\nfunction collectEmotionRows/);
  assert.ok(g, '缺 renderEmotionGraph');
  assert.ok(/c\.locked \? 'locked' : \(c\.current \? 'current' : 'lit'\)/.test(g[0]), '缺三态 class');
  assert.ok(/class="em-frontier"/.test(g[0]), '缺已写 frontier 竖线');
  assert.ok(/data-emseq="\$\{r\.seq\}"/.test(g[0]), '图卡缺 data-emseq（与表格 #seq 同源对齐）');
});
