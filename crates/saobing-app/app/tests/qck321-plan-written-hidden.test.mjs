// QCK-321 脱敏源码守卫：章节计划表去掉「查看已写」视图，已写数据留后台。
// 断言全为 app.js/index.html 源码机械核验（沿用 qck315..320 口径），夹具零真实书名人名（人物甲/乙/丙、测试书甲）。
// written_fill 链路、两级来源、编辑守卫 toast、「查看」全文弹窗本票零改动，另设不回归锚。
// 跑法：cd crates/saobing-app/app && node --test tests/*.test.mjs
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import path from 'node:path';

const here = path.dirname(fileURLToPath(import.meta.url));
const appSrc = readFileSync(path.join(here, '..', 'app.js'), 'utf8');
const htmlSrc = readFileSync(path.join(here, '..', 'index.html'), 'utf8');
const chg026Src = readFileSync(path.join(here, 'chg026-written-plan.test.mjs'), 'utf8');

test('QCK-321 REQ-001 ①：index.html 无「查看已写」按钮（闭引号精确），written_fill 按钮不误伤', () => {
  assert.ok(!htmlSrc.includes('data-nvplan="written"'), 'index.html 仍残留 data-nvplan="written" 按钮');
  assert.ok(!htmlSrc.includes('查看已写'), 'index.html 仍残留「查看已写」文案');
  assert.ok(htmlSrc.includes('data-nvplan="written_fill"'), 'written_fill 按钮被误删');
});

test('QCK-321 REQ-001 ②：app.js 无 nvplan:written 键/状态/切换分支（闭引号精确），written_fill 键保留', () => {
  assert.ok(!appSrc.includes("'nvplan:written':"), "app.js 仍残留 'nvplan:written': BTN_META 键");
  assert.ok(!appSrc.includes('nvPlanShowWritten'), 'app.js 仍残留 nvPlanShowWritten 标识符');
  assert.ok(!appSrc.includes("op === 'written'"), "app.js 仍残留 op === 'written' 切换分支");
  assert.ok(appSrc.includes("'nvplan:written_fill':"), "written_fill BTN_META 键被误删");
});

test('QCK-321 REQ-002 ③：filter 恒 !r.written，note 定稿措辞，空态只留未写文案', () => {
  assert.ok(appSrc.includes('const prows = all.filter((r) => !r.written);'), 'filter 未改恒未写口径 all.filter((r) => !r.written)');
  assert.ok(!appSrc.includes('!!r.written'), 'filter 仍残留已写视图三元口径');
  const note = appSrc.match(/\$\('nv-plan-note'\)\.textContent = (.*)/);
  assert.ok(note, '缺 nv-plan-note 赋值行');
  assert.ok(note[1].includes('行未写'), 'note 未改「N 行未写」口径');
  assert.ok(note[1].includes('见已写章节表'), 'note 缺「事件/钩子见已写章节表」引导');
  assert.ok(!note[1].includes('视图'), 'note 仍残留视图措辞');
  assert.ok(!appSrc.includes('还没有搬进【已写计划】的章'), '空态仍残留已写视图文案');
  assert.ok(appSrc.includes('章节计划还是空的（点「细化章节计划…」「写计划全文…」或「插一行」）'), '未写空态文案被误改');
});

test('QCK-321 REQ-003 ④：归档锁白名单收窄为 health/view 两项', () => {
  const wl = appSrc.match(/'data-nvplan': \[([^\]]*)\]/);
  assert.ok(wl, "applyNvArchiveLock 缺 'data-nvplan' 白名单");
  assert.ok(!wl[1].includes("'written'"), "白名单仍残留 'written' 项");
  assert.ok(wl[1].includes("'health'") && wl[1].includes("'view'"), '白名单 health/view 两项须保留');
});

test('QCK-321 REQ-004 ⑤：保留项不回归——written_fill 确认链/两级来源/编辑守卫 toast/查看全文弹窗', () => {
  assert.ok(appSrc.includes("if (op === 'written_fill')"), "written_fill 分支被误删");
  assert.ok(appSrc.includes("startNovelJob('written_plan_extract', { ...s, force: true })"), 'written_fill 确认链 force=true 口径被误改');
  const chg020 = appSrc.match(/\/\/ BEGIN-CHG020-LOGIC[\s\S]*?\/\/ END-CHG020-LOGIC/);
  assert.ok(chg020, '缺 CHG020 两级来源标记块');
  assert.ok(appSrc.includes('已记账进【已写计划】'), '已写行编辑守卫 toast 被误删');
  assert.ok(appSrc.includes("if (op === 'view') {"), "缺「查看」全文弹窗 op==='view' 分支");
  assert.ok(appSrc.includes('nvDetail.plan.plan_all || nvDetail.plan.plan || nvDetail.plan.txt'), "op==='view' 缺 plan_all 未写＋已写合并口径");
});

test('QCK-321 REQ-004 ⑥：老守卫 chg026 白名单断言口径演进（删 written，保留 health/view）', () => {
  assert.ok(!chg026Src.includes("wl[1].includes(\"'written'\")") && !chg026Src.includes("既有只读白名单三项须原样保留"), "chg026:92 仍钉死白名单含 'written'");
  assert.ok(chg026Src.includes("wl[1].includes(\"'health'\") && wl[1].includes(\"'view'\")"), "chg026 白名单 health/view 断言须保留");
  assert.ok(chg026Src.includes('QCK-321'), 'chg026 口径演进未注明 QCK-321');
});
