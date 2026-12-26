// CHG-025 脱敏单测：从 app.js 的 BEGIN/END-CHG025-LOGIC 标记块提取流程视图纯函数，
// 断言 mermaid 源生成（nodes/edges→flowchart 行）、按书布局记忆键、位置取整合并、
// 边几何与画布扩张镜像、入口选择器拆解与提示词条目选取；
// 另加子页签/pane/重置/弹框双入口/图标化/样式外置/逻辑只读源码守卫。夹具全脱敏：人物甲、势力甲、测试书甲。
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

const m = appSrc.match(/\/\/ BEGIN-CHG025-LOGIC[\s\S]*?\/\/ END-CHG025-LOGIC/);
assert.ok(m, 'app.js 里找不到 CHG025 纯逻辑标记块');
const pureBlock = m[0];
const { flowMermaid, flowPosKey, flowPosMerge, flowEdgeGeom, flowGrow, flowPickPromptItem, flowActSel } =
  new Function(pureBlock + '\nreturn { flowMermaid, flowPosKey, flowPosMerge, flowEdgeGeom, flowGrow, flowPickPromptItem, flowActSel };')();

// 夹具全脱敏（通用语言，无真实书名人名剧情）
const flowFixture = () => ({
  version: 1,
  nodes: [
    { id: 'start', name: '开书·导入', desc: '新建或导入。', deps: [], prompt_ids: [], entry: { sub: 'write', act: 'nv:new' } },
    { id: 'cast', name: '人物核对', desc: '核对人物甲与势力甲。', deps: ['start'], prompt_ids: [], entry: { sub: 'cast', act: 'cast:scan' } },
    { id: 'plan', name: '章节计划', desc: '细化任务单。', deps: ['cast'], prompt_ids: ['plan_extend'], entry: { sub: 'plan', act: 'nvplan:fill' } },
  ],
  edges: [
    { from: 'start', to: 'cast' },
    { from: 'cast', to: 'plan' },
  ],
});

test('flowMermaid：nodes→声明行、edges→先于箭头行，首行 flowchart TD（castGraphSvg 可解析子集）', () => {
  const src = flowMermaid(flowFixture());
  const lines = src.split('\n');
  assert.equal(lines[0], 'flowchart TD');
  assert.ok(lines.includes('start["开书·导入<br/>第1步 · 起点"]'));
  assert.ok(lines.includes('cast["人物核对<br/>第2步 · 依赖 1 步"]'));
  assert.ok(lines.includes('start --> |"先于"| cast'));
  assert.ok(lines.includes('cast --> |"先于"| plan'));
});

test('flowMermaid：脏标签清洗掉会破坏行正则的字符；自环丢弃', () => {
  const pl = flowFixture();
  pl.nodes[0].name = '甲"乙[丙]<br>|&';
  pl.edges.push({ from: 'plan', to: 'plan' });
  const src = flowMermaid(pl);
  const decl = src.split('\n').find((l) => l.startsWith('start['));
  assert.equal((decl.match(/"/g) || []).length, 2, '节点行除包裹引号外不得再有裸引号');
  assert.ok(!decl.includes('<br><br'), '注入的 <br> 文本被清洗');
  assert.ok(!src.includes('plan --> |"先于"| plan'), '自环必须丢弃');
});

test('flowMermaid：空/缺输入回退为仅头行（渲染器拿不到节点时页面走空态文案）', () => {
  assert.equal(flowMermaid(null), 'flowchart TD');
  assert.equal(flowMermaid({}), 'flowchart TD');
});

test('拖拽布局记忆键＝书＋flow（cg_pos_ 前缀镜像关系图口径）', () => {
  assert.equal(flowPosKey('测试书甲'), 'cg_pos_测试书甲_flow');
  assert.ok(flowPosKey('书A').includes('书A'));
  assert.ok(flowPosKey('书B').endsWith('flow'));
});

test('flowPosMerge：一位小数取整、不改原对象（镜像 cgPosMerge）', () => {
  const old = { 人物甲步: [10, 20] };
  const next = flowPosMerge(old, '势力甲步', 12.34, 56.78);
  assert.deepEqual(next['势力甲步'], [12.3, 56.8]);
  assert.deepEqual(next['人物甲步'], [10, 20], '旧键原样带过去');
  assert.deepEqual(old, { 人物甲步: [10, 20] }, '原对象不许被就地改');
});

test('flowEdgeGeom：与 dialog.js cgEdgeGeom 同公式——方形边界收点＋同向弯曲＋中点公式', () => {
  const a = { x: 0, y: 0, w: 100, h: 40 };
  const b = { x: 200, y: 100, w: 100, h: 40 };
  const g = flowEdgeGeom(a, b, 'a', 'b');
  assert.match(g.d, /^M[\d.-]+,[\d.-]+ Q[\d.-]+,[\d.-]+ [\d.-]+,[\d.-]+$/);
  // 收点在 A 盒右下边界、B 盒左上边界附近（朝对方中心）
  assert.ok(g.p1.x >= a.x && g.p1.x <= a.x + a.w);
  assert.ok(g.p1.y >= a.y && g.p1.y <= a.y + a.h);
  assert.ok(g.p2.x >= b.x && g.p2.x <= b.x + b.w);
  assert.ok(g.p2.y >= b.y && g.p2.y <= b.y + b.h);
  // 二次曲线中点＝(p1+2q+p2)/4
  assert.equal(g.mid.x, (g.p1.x + 2 * g.qx + g.p2.x) / 4);
  assert.equal(g.mid.y, (g.p1.y + 2 * g.qy + g.p2.y) / 4);
  // bow 方向只取决于 id 字典序，不取决于几何位置
  assert.notEqual(flowEdgeGeom(a, b, 'a', 'b').qx, flowEdgeGeom(a, b, 'b', 'a').qx);
});

test('flowGrow：只扩不缩、四向都扩（镜像 cgGrow/QCK-307）', () => {
  const g = flowGrow(0, 0, 100, 100, [{ x: -30, y: 20, w: 10, h: 10 }, { x: 120, y: 130, w: 10, h: 10 }], 10);
  assert.equal(g.x, -40);
  assert.equal(g.y, 0);
  assert.equal(g.x + g.w, 140);
  assert.equal(g.y + g.h, 150);
  const same = flowGrow(0, 0, 100, 100, [{ x: 10, y: 10, w: 5, h: 5 }], 4);
  assert.deepEqual([same.x, same.y, same.w, same.h], [0, 0, 100, 100], '未越界不缩也扩不动');
});

test('flowActSel："attr:value" → 选择器片段；非法格式 null', () => {
  assert.deepEqual(flowActSel('nvplan:written_fill'), { attr: 'data-nvplan', val: 'written_fill' });
  assert.equal(flowActSel('bad'), null);
  assert.equal(flowActSel(''), null);
});

test('flowPickPromptItem：同 id 本地版优先、远程退回、无则 null', () => {
  const items = [
    { id: 'write_chapter', name: '写章', remote: true },
    { id: 'write_chapter', name: '写章', remote: false },
  ];
  assert.equal(flowPickPromptItem(items, 'write_chapter').remote, false);
  assert.equal(flowPickPromptItem([items[0]], 'write_chapter').remote, true);
  assert.equal(flowPickPromptItem(items, 'missing'), null);
});

// ---------------- 源码守卫 ----------------

test('index.html：流程子页签＋pane（#flow-graph 舞台＋重置布局按钮），位置在实力之后', () => {
  assert.match(htmlSrc, /<button class="subtab" data-sub="flow">流程<\/button>/);
  assert.match(htmlSrc, /<div class="tabpane hidden" data-pane="nv" data-val="flow">/);
  assert.match(htmlSrc, /<div id="flow-graph"><\/div>/);
  assert.match(htmlSrc, /data-nvflow="reset">重置布局</);
  const iPower = htmlSrc.indexOf('data-sub="power"');
  const iFlow = htmlSrc.indexOf('data-sub="flow"');
  const iPlan = htmlSrc.indexOf('data-sub="plan"');
  assert.ok(iPower >= 0 && iPower < iFlow && iFlow < iPlan, '子页签顺序：实力→流程→章节计划');
});

test('index.html 无内联 style/script（QCK-309 CSP 守卫同口径 G1/G2）', () => {
  assert.ok(!/<style[\s>]/i.test(htmlSrc), 'index.html 出现内联 <style>');
  assert.ok(!/<script(?![^>]*\bsrc=)[^>]*>/i.test(htmlSrc), 'index.html 出现无 src 内联 <script>');
});

test('style.css：CHG-025 #flow-* 语义变量块存在且零硬编码颜色', () => {
  const bm = cssSrc.match(/\/\* CHG-025 流程视图样式[\s\S]*?@keyframes flow-flash-kf[^@]*$/);
  assert.ok(bm, 'style.css 找不到 CHG-025 样式块');
  assert.ok(bm[0].includes('#flow-graph .cg-box'));
  assert.ok(!/#[0-9a-fA-F]{3,8}\b/.test(bm[0]), '#flow-* 块出现十六进制硬编码颜色');
  assert.ok(!/rgba?\(/.test(bm[0]), '#flow-* 块出现 rgb/rgba 硬编码颜色');
});

test('app.js 接线：applySub flow 分支、loadNovelDetail 装载、换书重置', () => {
  assert.match(appSrc, /if \(key === 'nv' && val === 'flow'\) \{ if \(!nvPipeline\) loadNovelDetail\(\); else renderFlowTab\(\); \}/);
  assert.match(appSrc, /nvPipeline = d\.pipeline \|\| null;\n\s*renderFlowTab\(\);/);
  assert.match(appSrc, /let nvPipeline = null;/);
  assert.match(appSrc, /let nvPromptCache = null;/);
});

test('重置布局接线：removeItem(flowPosKey(curBook)) 后重渲染（只清视图不动逻辑）', () => {
  assert.match(appSrc, /localStorage\.removeItem\(flowPosKey\(curBook\)\)/);
  assert.match(appSrc, /document\.querySelectorAll\('\[data-nvflow\]'\)\.forEach\(\(b\) => b\.addEventListener\('click', \(\) => onNvFlowAct\(b\.dataset\.nvflow\)\)\);/);
});

test('节点弹框双入口接线：goto＝applySub＋定位高亮，prompt＝取列表条目开编辑器', () => {
  assert.match(appSrc, /flow_act: 'goto'/);
  assert.match(appSrc, /flow_act: 'prompt'/);
  assert.match(appSrc, /if \(v\.flow_act === 'goto'\) flowJumpEntry\(v\.sub, v\.act\);/);
  assert.match(appSrc, /await openPromptEditor\(\{ \.\.\.it, _type: 'prompt' \}\);/);
  assert.match(appSrc, /applySub\('nv', sub\);/);
  assert.match(appSrc, /btn\.classList\.add\('flow-flash'\);/);
  assert.match(appSrc, /novel_prompt_list/);
});

test('图标化：BTN_META nvflow:reset＋applyIconButtons 选择器/键接入', () => {
  assert.match(appSrc, /'nvflow:reset': \['revert', '重置布局', '[^\n]*流程逻辑本身只读[^\n]*'\],/);
  assert.match(appSrc, /button\[data-nvflow\]/);
  assert.match(appSrc, /'nvpw', 'nvflow', 'st',/);
  // 相邻/同栏互异：reset 用 revert，不复用 refresh（fill=refresh=plan_calibrate 同形陷阱）
  const ic = appSrc.match(/const ICONS = \{[\s\S]*?\n\};/)[0];
  assert.match(ic, /^ {2}revert:/m, 'ICONS.revert 必须存在');
});

test('拖拽与渲染复用：castGraphSvg 渲染＋flowEdgeGeom 跟随＋CHG-021 存储口径', () => {
  assert.match(appSrc, /castGraphSvg\(flowMermaid\(pl\)/);
  assert.match(appSrc, /localStorage\.setItem\(posKey, JSON\.stringify\(saved\)\)/);
  assert.match(appSrc, /JSON\.parse\(localStorage\.getItem\(posKey\) \|\| '\{\}'\)/);
  assert.match(appSrc, /flowEdgeGeom\(effBox\(em\.a\), effBox\(em\.b\)/);
});

test('逻辑只读：CHG025 域无保存/增删/作业/写口 RPC，无流程编辑 UI', () => {
  assert.ok(!/pipeline_save|flow_save|pipeline_write|flow_delete/.test(appSrc));
  const flowFns = appSrc.slice(appSrc.indexOf('function renderFlowTab()'), appSrc.indexOf('function onNvFlowAct(act)') + 400);
  assert.ok(!/call\('novel_sync'/.test(flowFns), '流程视图不得走 novel_sync 写口');
  assert.ok(!/startNovelJob/.test(flowFns), '流程视图不得发起作业');
  assert.ok(!/addNode|delNode|删步骤|加步骤|改依赖/.test(flowFns), '流程逻辑不可编辑（无增删改 UI）');
});

test('归档口径：流程页签不在 applyNvArchiveLock 选择器清单里（只读视图归档后仍可看可拖）', () => {
  const lock = appSrc.match(/function applyNvArchiveLock[\s\S]*?\n\}/)[0];
  assert.ok(!/data-nvflow/.test(lock));
});
