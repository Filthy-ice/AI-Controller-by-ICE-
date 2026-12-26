// CHG-025/027 脱敏单测：从 app.js 的 BEGIN/END-CHG025-LOGIC 标记块提取流程视图纯函数，
// 断言 mermaid 源生成（nodes/edges→flowchart 行）、全局布局记忆键（CHG-027）、位置取整合并、
// 边几何与画布扩张镜像、入口选择器拆解与提示词条目选取；
// 另加 CHG-027 顶层「作品｜流程」切换/书内无 flow/#nv-flow-view 内嵌面板/重置/弹框双入口（含无书禁用）/
// 图标化/样式外置/逻辑只读/独立只读 RPC novel_pipeline 源码守卫。夹具全脱敏：人物甲、势力甲、测试书甲。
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

test('CHG-027：拖拽布局记忆键改全局单键（去书名；旧按书键自然失效不迁移）', () => {
  assert.equal(flowPosKey(), 'cg_pos_flow_global');
  assert.ok(!flowPosKey().includes('测试书甲'));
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

test('CHG-027/029 index.html：顶层三钮「作品｜流程｜Skill与提示词」＋#nv-flow-view（只图舞台）＋#nv-skill-view 承载面板，书内无 flow 子页签、作品工具栏无 skills 按钮', () => {
  assert.match(htmlSrc, /<div class="subtabs nv-top-tabs"[^>]*>\s*<button type="button" class="subtab on" data-nvt="books">作品<\/button>\s*<button type="button" class="subtab" data-nvt="flow">流程<\/button>\s*<button type="button" class="subtab" data-nvt="skill">Skill与提示词<\/button>/);
  assert.match(htmlSrc, /<div id="nv-flow-view" class="hidden">/);
  assert.match(htmlSrc, /<div id="flow-graph"><\/div>/);
  assert.match(htmlSrc, /data-nvflow="reset">重置布局</);
  assert.match(htmlSrc, /<div id="nv-skill-view" class="hidden">/);
  assert.match(htmlSrc, /<div id="nv-skill-panel"><\/div>/);
  // CHG-029：Skill 面板已移出流程视图——#nv-flow-view 区段内不得再出现面板/提示词 note
  const iFlowStart = htmlSrc.indexOf('<div id="nv-flow-view"');
  const iSkillStart = htmlSrc.indexOf('<div id="nv-skill-view"');
  assert.ok(iFlowStart >= 0 && iSkillStart > iFlowStart, '结构顺序：流程视图在 Skill 视图之前');
  const flowRegion = htmlSrc.slice(iFlowStart, iSkillStart);
  assert.ok(!/nv-skill-panel|nv-skill-note/.test(flowRegion), '流程视图仍内嵌 Skill 面板（应移入 #nv-skill-view）');
  assert.ok(/nv-skill-note[\s\S]*nv-skill-panel/.test(htmlSrc.slice(iSkillStart, htmlSrc.indexOf('id="nv-detail"'))), '#nv-skill-view 应同时承载 note 与面板');
  // 书内结构：flow 子页签与 pane 已删（#flow-graph 只存在于顶层视图一次）
  assert.ok(!/data-sub="flow"/.test(htmlSrc), '书内 flow 子页签未删净');
  assert.ok(!/data-pane="nv" data-val="flow"/.test(htmlSrc), '书内 flow pane 未删净');
  assert.equal((htmlSrc.match(/id="flow-graph"/g) || []).length, 1, '#flow-graph 应只在顶层视图出现一次');
  // 作品工具栏 Skill 按钮已删
  assert.ok(!/data-nv="skills"/.test(htmlSrc), '作品工具栏 Skill 文件按钮未删');
  // 三顶层视图在 nv-list-view 之后、nv-detail 之前互斥排布
  const iList = htmlSrc.indexOf('id="nv-list-view"');
  const iFlow = htmlSrc.indexOf('id="nv-flow-view"');
  const iSkill = htmlSrc.indexOf('id="nv-skill-view"');
  const iDetail = htmlSrc.indexOf('id="nv-detail"');
  assert.ok(iList >= 0 && iList < iFlow && iFlow < iSkill && iSkill < iDetail, '结构顺序：作品列表→流程视图→Skill视图→书详情');
});

test('index.html 无内联 style/script（QCK-309 CSP 守卫同口径 G1/G2）', () => {
  assert.ok(!/<style[\s>]/i.test(htmlSrc), 'index.html 出现内联 <style>');
  assert.ok(!/<script(?![^>]*\bsrc=)[^>]*>/i.test(htmlSrc), 'index.html 出现无 src 内联 <script>');
});

test('style.css：CHG-027 顶层视图块（语义变量零硬编码）＋CHG-025 #flow-* 块存在', () => {
  const b27 = cssSrc.match(/\/\* CHG-027 流程顶层视图样式[\s\S]*?(?=\/\* CHG-025 )/);
  assert.ok(b27, 'style.css 找不到 CHG-027 样式块');
  assert.ok(b27[0].includes('.nv-top-tabs') && b27[0].includes('#nv-flow-view') && b27[0].includes('#nv-skill-view') && b27[0].includes('#nv-skill-panel'));
  assert.ok(!/#[0-9a-fA-F]{3,8}\b/.test(b27[0]), 'CHG-027 块出现十六进制硬编码颜色');
  assert.ok(!/rgba?\(/.test(b27[0]), 'CHG-027 块出现 rgb/rgba 硬编码颜色');
  const bm = cssSrc.match(/\/\* CHG-025 流程视图样式[\s\S]*?@keyframes flow-flash-kf[^@]*$/);
  assert.ok(bm, 'style.css 找不到 CHG-025 样式块');
  assert.ok(bm[0].includes('#flow-graph .cg-box'));
  assert.ok(!/#[0-9a-fA-F]{3,8}\b/.test(bm[0]), '#flow-* 块出现十六进制硬编码颜色');
  assert.ok(!/rgba?\(/.test(bm[0]), '#flow-* 块出现 rgb/rgba 硬编码颜色');
});

test('CHG-027 app.js 接线：顶层切换函数＋独立只读 RPC novel_pipeline＋书详情不再携带 pipeline＋进书记录', () => {
  assert.match(appSrc, /async function selectNvTopView\(view\) \{/);
  assert.match(appSrc, /function setNvTopTab\(view\) \{/);
  assert.match(appSrc, /document\.querySelectorAll\('#page-novel \.nv-top-tabs \[data-nvt\]'\)\.forEach\(\(b\) => b\.addEventListener\('click', \(\) => selectNvTopView\(b\.dataset\.nvt\)\)\);/);
  assert.match(appSrc, /await call\('novel_pipeline', \{\}\)/);
  assert.ok(!/nvPipeline = d\.pipeline/.test(appSrc), 'loadNovelDetail 仍在读 novel_detail.pipeline');
  assert.ok(!/if \(key === 'nv' && val === 'flow'\)/.test(appSrc), 'applySub 书内 flow 分支未删净');
  assert.ok(!/'nv:skills'/.test(appSrc), 'BTN_META nv:skills 未删净');
  assert.ok(!/act === 'skills'/.test(appSrc), 'onNvButton skills 分支未删净');
  // CHG-029：第三顶层视图接线——setNvTopTab 三态、selectNvTopView 三视图互斥显隐、进详情隐藏 Skill 视图、非作品视图不重刷显隐
  assert.match(appSrc, /view === 'flow' \? 'flow' : view === 'skill' \? 'skill' : 'books'/);
  assert.match(appSrc, /const skill = \$\('nv-skill-view'\);/);
  assert.match(appSrc, /\$\('nv-list-view'\)\.classList\.add\('hidden'\);\n  flow\.classList\.add\('hidden'\);\n  skill\.classList\.add\('hidden'\);/);
  assert.match(appSrc, /\$\('nv-skill-view'\)\.classList\.add\('hidden'\);\n  \$\('nv-list-view'\)\.classList\.add\('hidden'\);/);
  assert.match(appSrc, /if \(nvTopView !== 'books'\)/);
  assert.match(appSrc, /let nvPipeline = null;/);
  assert.match(appSrc, /let nvPromptCache = null;/);
  assert.match(appSrc, /let nvLastBook = '';/);
  assert.match(appSrc, /nvLastBook = name;/);
});

test('重置布局接线：removeItem(flowPosKey()) 全局键后重渲染（只清视图不动逻辑）', () => {
  assert.match(appSrc, /localStorage\.removeItem\(flowPosKey\(\)\)/);
  assert.match(appSrc, /const posKey = flowPosKey\(\);/);
  assert.match(appSrc, /document\.querySelectorAll\('\[data-nvflow\]'\)\.forEach\(\(b\) => b\.addEventListener\('click', \(\) => onNvFlowAct\(b\.dataset\.nvflow\)\)\);/);
});

test('节点弹框双入口接线：goto＝依赖 nvLastBook（无书 disabled＋三件套说明），prompt＝无书也直开编辑器', () => {
  assert.match(appSrc, /flow_act: 'goto'/);
  assert.match(appSrc, /flow_act: 'prompt'/);
  assert.match(appSrc, /if \(v\.flow_act === 'goto'\) flowJumpEntry\(v\.sub, v\.act\);/);
  assert.match(appSrc, /await openPromptEditor\(\{ \.\.\.it, _type: 'prompt' \}\);/);
  assert.match(appSrc, /applySub\('nv', sub\);/);
  assert.match(appSrc, /btn\.classList\.add\('flow-flash'\);/);
  assert.match(appSrc, /novel_prompt_list/);
  // CHG-027：无书上下文时跳转入口禁用＋需先进入一本书（data-tip/title/aria-label 三件套由 dialog.js disabled 分支落）
  assert.match(appSrc, /const gotoOk = !!nvLastBook;/);
  assert.match(appSrc, /disabled: true, tip: '需先进入一本书'/);
  assert.match(appSrc, /if \(!nvLastBook\) return toast\('需先进入一本书', false\);/);
});

test('CHG-027 dialog.js：modal 按钮支持 disabled＋data-tip/title/aria-label 三件套', () => {
  const dlgSrc = readFileSync(path.join(here, '..', 'dialog.js'), 'utf8');
  assert.match(dlgSrc, /if \(b\.disabled\) \{/);
  assert.match(dlgSrc, /el\.disabled = true;/);
  assert.match(dlgSrc, /el\.setAttribute\('data-tip', tip\);/);
  assert.match(dlgSrc, /el\.setAttribute\('aria-label', tip\);/);
  assert.match(dlgSrc, /el\.title = tip;/);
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

test('CHG-027/029 Skill 面板：renderSkillPanel 渲染进 #nv-skill-panel 并由第三顶层视图触发，弹框形态（openNovelSkills＋dialog.js skill_pick 死分支）已删净，功能要素保留', () => {
  assert.match(appSrc, /async function renderSkillPanel\(\) \{/);
  assert.match(appSrc, /const box = \$\('nv-skill-panel'\);/);
  assert.match(appSrc, /skill\.classList\.remove\('hidden'\);\n    renderSkillPanel\(\);/);
  assert.ok(!/function openNovelSkills/.test(appSrc), 'openNovelSkills 弹框函数未删');
  assert.ok(!/script: 'skill_pick'/.test(appSrc), '仍有弹框 skill_pick 形态调用');
  const dlg = readFileSync(path.join(here, '..', 'dialog.js'), 'utf8');
  assert.ok(!/skill_pick/.test(dlg), 'dialog.js skill_pick 死分支未删净');
  // skill_edit 收集仍活着（editSkillFile 使用），不得误删
  assert.match(dlg, /kind === 'skill_edit'/);
  assert.match(appSrc, /collectKind: 'skill_edit'/);
  // 功能零丢失：类别表头/类别列/本地远程标签页/编辑/状态字数/novel_skill_list＋novel_prompt_list 装载
  assert.ok(appSrc.includes("data-skill-pane=\"local\"") && appSrc.includes("data-skill-pane=\"remote\""));
  assert.match(appSrc, /box\.querySelectorAll\('\[data-skill-tab\]'\)/);
  assert.match(appSrc, /box\.querySelectorAll\('\[data-skill-pick\]'\)/);
  assert.match(appSrc, /call\('novel_skill_list', \{\}\), call\('novel_prompt_list', \{\}\)/);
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
