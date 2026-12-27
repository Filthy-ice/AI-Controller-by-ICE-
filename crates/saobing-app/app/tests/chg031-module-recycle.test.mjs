// CHG-031 脱敏单测：模块登记表＋sb_modules_hidden 持久化＋侧栏回收站＋自带保护双闸＋隐藏语义＋任务守卫。
// 纯函数从 app.js 的 BEGIN-CHG031-LOGIC 标记块提取；UI/接线用源码结构断言。
// 夹具全脱敏：只用自带页 id/name，禁真实书名/人名；'mine' 为假想未来自建条目（仅测守卫，不登记进 PAGES）。
// 跑法：cd crates/saobing-app/app && node --test tests/chg031-module-recycle.test.mjs
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import path from 'node:path';

const here = path.dirname(fileURLToPath(import.meta.url));
const appSrc = readFileSync(path.join(here, '..', 'app.js'), 'utf8');
const htmlSrc = readFileSync(path.join(here, '..', 'index.html'), 'utf8');
const cssSrc = readFileSync(path.join(here, '..', 'style.css'), 'utf8');

const m = appSrc.match(/\/\/ BEGIN-CHG031-LOGIC[\s\S]*?\/\/ END-CHG031-LOGIC/);
assert.ok(m, 'app.js 里找不到 CHG031 纯逻辑标记块');
const {
  moduleVisible, hideModule, restoreModule, activePages, isBuiltin,
  canDeleteModule, parseHiddenList, nextVisibleOnHide, hideBlockedByJob,
} = new Function(m[0] + '\nreturn { moduleVisible, hideModule, restoreModule, activePages, isBuiltin, canDeleteModule, parseHiddenList, nextVisibleOnHide, hideBlockedByJob };')();

const FIX = [
  { id: 'service', builtin: true },
  { id: 'novel', builtin: true },
  { id: 'style', builtin: true },
  { id: 'logs', builtin: true },
  { id: 'mine', builtin: false }, // 假想用户自建（非 PAGES），仅断言守卫双态
];
const fnBody = (name) => {
  const fm = appSrc.match(new RegExp('function ' + name + '\\([^)]*\\) \\{[\\s\\S]*?\\n\\}'));
  assert.ok(fm, `app.js 里找不到函数 ${name}`);
  return fm[0];
};

// ---------------------------------------------------------------- REQ-001 登记表
test('PAGES 8 自带页 id/name/sub 逐字不变且每项补 builtin:true kind:page', () => {
  const pm = appSrc.match(/const PAGES = \[([\s\S]*?)\n\];/);
  assert.ok(pm, '找不到 PAGES 数组');
  const rows = pm[1].trim().split('\n');
  assert.equal(rows.length, 8, 'PAGES 仍须恰好 8 项');
  const want = [
    ['service', '文本模型服务'], ['novel', '小说工坊'], ['style', '文笔库'], ['comfy', 'ComfyUI'],
    ['opencode', 'opencode'], ['sillytavern', 'SillyTavern'], ['logs', '日志'], ['wizard', '安装向导'],
  ];
  want.forEach(([id, name], i) => {
    assert.ok(rows[i].includes(`id: '${id}'`), `第 ${i + 1} 行 id 应为 ${id}`);
    assert.ok(rows[i].includes(`name: '${name}'`), `第 ${i + 1} 行 name 应为 ${name}`);
    assert.ok(rows[i].includes('sub:'), `第 ${i + 1} 行应含 sub`);
    assert.ok(rows[i].includes('builtin: true'), `第 ${i + 1} 行缺 builtin:true`);
    assert.ok(rows[i].includes("kind: 'page'"), `第 ${i + 1} 行缺 kind:'page'`);
  });
});

test('moduleVisible：hidden 内不可见，否则可见', () => {
  assert.equal(moduleVisible(['novel'], 'novel'), false);
  assert.equal(moduleVisible(['novel'], 'service'), true);
  assert.equal(moduleVisible(undefined, 'service'), true);
});

test('activePages 保序过滤；默认全 active 零回归', () => {
  assert.deepEqual(activePages(FIX, []).map((p) => p.id), ['service', 'novel', 'style', 'logs', 'mine']);
  assert.deepEqual(activePages(FIX, ['novel']).map((p) => p.id), ['service', 'style', 'logs', 'mine']);
  assert.deepEqual(activePages(FIX, ['novel', 'style']).map((p) => p.id), ['service', 'logs', 'mine']);
  assert.deepEqual(activePages(FIX, ['ghost']).map((p) => p.id), FIX.map((p) => p.id), '未知 id 不误删');
  const pSrc = appSrc.match(/const PAGES = \[([\s\S]*?)\n\];/);
  const parsed = eval('[' + pSrc[1] + ']'); // eslint-disable-line no-eval
  assert.equal(activePages(parsed, []).length, 8);
  assert.equal(activePages(parsed, []).map((p) => p.id).join(','), 'service,novel,style,comfy,opencode,sillytavern,logs,wizard');
});

test('hideModule 去重 append 幂等；restoreModule filter 还原', () => {
  assert.deepEqual(hideModule([], 'service'), ['service']);
  assert.deepEqual(hideModule(['service'], 'service'), ['service'], '重复移入不加第二条');
  assert.deepEqual(hideModule(['service'], 'novel'), ['service', 'novel'], '移入先后即数组序');
  assert.deepEqual(hideModule([], ''), [], '空 id 忽略');
  assert.deepEqual(hideModule(undefined, 'x'), ['x']);
  const h1 = hideModule(hideModule([], 'service'), 'style');
  assert.deepEqual(restoreModule(h1, 'service'), ['style']);
  assert.deepEqual(restoreModule(h1, 'ghost'), h1, '还原未知 id 幂等');
  assert.deepEqual(restoreModule(h1, 'style'), ['service']);
});

test('hideModule 是纯函数（不改入参数组）', () => {
  const base = ['service'];
  hideModule(base, 'novel');
  restoreModule(base, 'service');
  assert.deepEqual(base, ['service'], 'reducer 不得原地改动 state');
});

// ---------------------------------------------------------------- REQ-002 持久化
test('parseHiddenList：合法数组/去非串项/非法与缺省＝[]', () => {
  assert.deepEqual(parseHiddenList('[]'), []);
  assert.deepEqual(parseHiddenList('["service","novel"]'), ['service', 'novel']);
  assert.deepEqual(parseHiddenList('["service",1,null,"novel",""]'), ['service', 'novel'], '非字符串与空串剔除');
  assert.deepEqual(parseHiddenList('not json'), [], '非法 JSON＝[] 全 active');
  assert.deepEqual(parseHiddenList('{"a":1}'), [], '非数组＝[]');
  assert.deepEqual(parseHiddenList(undefined), []);
  assert.deepEqual(parseHiddenList(''), []);
});

test('显隐持久化序列化往返（JSON 数组口径）', () => {
  let hidden = parseHiddenList('[]');
  hidden = hideModule(hidden, 'service');
  hidden = hideModule(hidden, 'style');
  hidden = hideModule(hidden, 'service'); // 幂等
  const blob = JSON.stringify(hidden);
  assert.equal(blob, '["service","style"]');
  assert.deepEqual(parseHiddenList(blob), hidden, '写后读回一致');
  assert.deepEqual(parseHiddenList(JSON.stringify(restoreModule(hidden, 'service'))), ['style']);
});

test('sb_modules_hidden 读写均有 try/catch 包裹（软件级持久化）', () => {
  assert.match(appSrc, /try \{ modulesHidden = parseHiddenList\(localStorage\.getItem\('sb_modules_hidden'\)\); \} catch/);
  assert.match(appSrc, /function saveModulesHidden\(\) \{ try \{ localStorage\.setItem\('sb_modules_hidden', JSON\.stringify\(modulesHidden\)\); \} catch \(e\) \{\} \}/);
});

// ---------------------------------------------------------------- REQ-003 renderNav＋回收站区
test('renderNav 只渲 activePages；重入安全（scroll 只绑一次）；悬停提示', () => {
  const body = fnBody('renderNav');
  assert.match(body, /const act = activePages\(PAGES, modulesHidden\);/);
  assert.match(body, /act\.map\(/);
  assert.doesNotMatch(body, /\n\s*PAGES\.map\(/, '不得再全量 PAGES.map 渲染导航');
  assert.match(body, /data-tip="右键或拖到回收站可隐藏"/);
  assert.match(body, /nav\.dataset\.scrollBound/, 'scroll 监听须一次性绑定（renderNav 隐藏/还原后重渲）');
});

test('nav-add 弹窗改模块登记契约预留，不假装能加模块', () => {
  const body = fnBody('renderNav');
  assert.match(body, /ModuleSpec＋页面容器＋loadPage 钩子＋可选后端命令/);
  assert.match(body, /扩展机制另立项/);
  assert.doesNotMatch(appSrc, /以后从「左侧栏 → ＋」进入扩展管理/, '旧「假装能加」文案须删净');
});

test('index.html 回收站常驻区：nav 外 sidebar 内，标题钮带 data-tip/title/aria-label＋计数徽标＋列表', () => {
  const navAt = htmlSrc.indexOf('<nav id="nav"');
  const zoneAt = htmlSrc.indexOf('id="recycle-zone"');
  const footAt = htmlSrc.indexOf('class="side-foot"');
  assert.ok(navAt > 0 && zoneAt > navAt && zoneAt < footAt, '回收站须在 nav 之后、side-foot 之前（侧栏底部）');
  const head = htmlSrc.match(/<button[^>]*id="recycle-head"[^>]*>/);
  assert.ok(head, '找不到 recycle-head');
  for (const attr of ['data-tip=', 'title=', 'aria-label=', 'aria-expanded=']) {
    assert.ok(head[0].includes(attr), `recycle-head 缺 ${attr}`);
  }
  assert.ok(htmlSrc.includes('id="recycle-count"'), '缺计数徽标');
  assert.ok(htmlSrc.includes('id="recycle-list"'), '缺折叠列表容器');
});

test('回收站折叠态 sb_recycle_open 持久化（默认折叠）', () => {
  const body = fnBody('initRecycleBin');
  assert.match(body, /localStorage\.getItem\('sb_recycle_open'\) \|\| '0'/);
  assert.match(body, /localStorage\.setItem\('sb_recycle_open', next \? '1' : '0'\)/);
  assert.match(body, /list\.classList\.toggle\('hidden', !open\)/);
});

test('renderRecycle 计数徽标＋空态＋还原钮，builtin 不渲染删除钮', () => {
  const body = fnBody('renderRecycle');
  assert.match(body, /badge\.textContent = String\(modulesHidden\.length\)/);
  assert.match(body, /回收站是空的/);
  assert.match(body, /data-rc="restore"/);
  assert.match(body, /aria-label="还原 \$\{esc\(p\.name\)\}"/, '还原钮缺 aria-label');
  assert.doesNotMatch(body, /data-rc="del"/, '第一步回收站不得渲染任何删除钮');
});

// ---------------------------------------------------------------- REQ-004 右键＋拖动
test('右键菜单：nav-btn contextmenu→openNavCtxMenu（复用 #ctx-menu），菜单含移入回收站', () => {
  const nav = fnBody('renderNav');
  assert.match(nav, /addEventListener\('contextmenu'/);
  assert.match(nav, /ev\.preventDefault\(\);/);
  assert.match(nav, /ev\.stopPropagation\(\);/);
  assert.match(nav, /openNavCtxMenu\(ev\.clientX, ev\.clientY, b\.dataset\.id\)/);
  const ctx = fnBody('openNavCtxMenu');
  assert.match(ctx, /\$\('ctx-menu'\)/);
  assert.match(ctx, /移入回收站/);
  assert.match(ctx, /hideBlockedByJob\(id, moduleJobBusy\(\)\)/, '菜单项须按 busy 置灰');
  assert.match(ctx, /disabled/, 'busy 置灰落 disabled');
});

test('拖动复用既有钮拖动管线（不开 native draggable，防与钮间排序冲突）', () => {
  assert.doesNotMatch(appSrc, /nav-btn[^"']*draggable/, '不得给 nav-btn 上 native draggable');
  assert.match(appSrc, /\.closest\('#recycle-zone'\)/, '拖动命中判定须走回收站区');
  const mv = fnBody('onButtonDragMove');
  assert.match(mv, /d\.group\.id === 'nav'/);
  assert.match(mv, /rcZone/, '拖动悬停须维护回收站高亮态');
  const up = fnBody('onButtonDragUp');
  assert.match(up, /if \(rcZone\)[\s\S]*hideModuleUI\(d\.btn\.dataset\.id\)/, '松手在回收站区→移入回收站');
  assert.match(up, /if \(d\.group\.id === 'nav' && d\.btn\.dataset\.id\) hideModuleUI/, '仅 nav 组带 id 钮走回收路由');
  assert.match(cssSrc, /\.recycle-zone\.recycle-drop-on/, 'style.css 缺拖动落区高亮');
});

// ---------------------------------------------------------------- REQ-005/006/007 操作与守卫
test('isBuiltin/canDeleteModule：自带恒不可删（双闸之一），非 builtin 可删（守卫态）', () => {
  assert.equal(isBuiltin(FIX, 'service'), true);
  assert.equal(isBuiltin(FIX, 'mine'), false);
  assert.equal(isBuiltin(FIX, 'ghost'), false);
  assert.equal(canDeleteModule(FIX, 'service'), false);
  assert.equal(canDeleteModule(FIX, 'novel'), false);
  assert.equal(canDeleteModule(FIX, 'mine'), true);
  const del = fnBody('deleteModuleUI');
  assert.match(del, /canDeleteModule\(PAGES, id\)/, '删除路径第一步即过守卫');
  assert.match(del, /自带模块不可删除，可还原/);
});

test('hideModuleUI：幂等＋busy 拒＋纯 UI（不碰后端 call）＋持久化', () => {
  const body = fnBody('hideModuleUI');
  assert.match(body, /modulesHidden\.includes\(id\)\) return false/, '重复移入幂等');
  assert.match(body, /hideBlockedByJob\(id, moduleJobBusy\(\)\)/);
  assert.match(body, /任务运行中，暂不可隐藏/);
  assert.match(body, /modulesHidden = hideModule\(modulesHidden, id\)/);
  assert.match(body, /saveModulesHidden\(\)/);
  assert.doesNotMatch(body, /\bcall\(/, '隐藏路径不得触发任何后端 RPC');
});

test('C5 隐藏语义：current 被隐藏切 active 第一个；无 active 兜底保留页容器；还原恢复入口', () => {
  const body = fnBody('hideModuleUI');
  assert.match(body, /if \(current === id\)/);
  assert.match(body, /nextVisibleOnHide\(activePages\(PAGES, modulesHidden\), id\)/);
  assert.match(body, /showPage\(nx\)/);
  const act = activePages(FIX, ['service']);
  assert.equal(nextVisibleOnHide(act, 'service'), 'novel', '切第一个 active');
  assert.equal(nextVisibleOnHide([{ id: 'x' }], 'x'), '', '无 active 返回空串（兜底不切页）');
  assert.match(body, /pg\.classList\.add\('hidden'\)/, '非 current 页容器收掉');
  const rs = fnBody('restoreModuleUI');
  assert.match(rs, /modulesHidden = restoreModule\(modulesHidden, id\)/);
  assert.match(rs, /renderNav\(\)/);
  assert.doesNotMatch(rs, /hideBlockedByJob|moduleJobBusy/, '还原不受任务限制');
});

test('C6 双槽 busy 快照挂在既有 1s 轮询里（只加不改）', () => {
  assert.match(appSrc, /nvSlotBusy = !!\(js && js\.busy && kind\.startsWith\('novel:'\)\)/);
  assert.match(appSrc, /stSlotBusy = !!\(js && js\.busy && kind\.startsWith\('style:'\)\)/);
  const nvPos = appSrc.indexOf('async function checkNovelJob');
  const stPos = appSrc.indexOf('async function checkStyleJob');
  const nvSet = appSrc.indexOf('nvSlotBusy = !!(js');
  const stSet = appSrc.indexOf('stSlotBusy = !!(js');
  assert.ok(nvSet > nvPos && nvSet - nvPos < 400, 'novel 快照须在 checkNovelJob 头部');
  assert.ok(stSet > stPos && stSet - stPos < 400, 'style 快照须在 checkStyleJob 头部');
  assert.deepEqual(hideBlockedByJob('novel', { novel: true, style: false }), true);
  assert.deepEqual(hideBlockedByJob('style', { novel: true, style: false }), false);
  assert.deepEqual(hideBlockedByJob('service', { novel: true, style: true }), false, '非双槽模块不受限');
  assert.equal(hideBlockedByJob('novel', undefined), false);
});

test('启动开第一个 active（service 被隐藏不直开 service）', () => {
  assert.match(appSrc, /showPage\(\(activePages\(PAGES, modulesHidden\)\[0\] \|\| PAGES\[0\]\)\.id\)/);
  assert.match(appSrc, /\ninitRecycleBin\(\);/);
});
