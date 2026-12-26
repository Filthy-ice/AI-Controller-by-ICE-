// CHG-026 脱敏单测：章节计划工具条「补已写章事件钩子」前端接线源码守卫——
// written_fill 按钮、BTN_META 键＋tip 完整说明、图标互异（避开 fill=refresh=plan_calibrate 同形陷阱）、
// 确认弹框接线（忙守卫先于确认、确认发 job written_plan_extract force=true、取消不发、不走 novel_sync 写口）、
// 归档锁禁用、已写章节表两级来源/情感实力自动提取一次守卫只读回归、index.html 无内联 style/script（QCK-309 同口径）。
// 夹具全脱敏：不涉真实书名人名。
// 跑法：cd crates/saobing-app/app && node --test tests/*.test.mjs
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import path from 'node:path';

const here = path.dirname(fileURLToPath(import.meta.url));
const appSrc = readFileSync(path.join(here, '..', 'app.js'), 'utf8');
const htmlSrc = readFileSync(path.join(here, '..', 'index.html'), 'utf8');
const dlgSrc = readFileSync(path.join(here, '..', 'dialog.js'), 'utf8');

const metaLine = appSrc.match(/'nvplan:written_fill': \[([^\]]+)\]/);
const branch = appSrc.match(/if \(op === 'written_fill'\) \{[\s\S]*?\n  \}/);

test('G-按钮：index.html nvplan 工具条有 written_fill（title 中文名，插在补任务单与计划体检之间）', () => {
  assert.ok(htmlSrc.includes('data-nvplan="written_fill"'), '缺按钮 data-nvplan="written_fill"');
  const btn = htmlSrc.match(/<button[^>]*data-nvplan="written_fill"[^>]*>/);
  assert.ok(btn, 'written_fill 按钮 markup 缺失');
  assert.ok(/title="补已写章事件钩子"/.test(btn[0]), '静态 markup 缺 title 中文名');
  const iFill = htmlSrc.indexOf('data-nvplan="fill"');
  const iWf = htmlSrc.indexOf('data-nvplan="written_fill"');
  const iHealth = htmlSrc.indexOf('data-nvplan="health"');
  assert.ok(iFill > 0 && iFill < iWf && iWf < iHealth, 'written_fill 应排在 fill 与 health 之间');
});

test('G-BTN_META：written_fill 键＝图标＋中文名＋完整说明（已写计划/备份回收站/未写行不动/情感实力自动重提）', () => {
  assert.ok(metaLine, 'BTN_META 缺 nvplan:written_fill');
  const parts = metaLine[1].split("', '");
  const name = parts[1];
  const desc = parts.slice(2).join("', '").replace(/'\]$/, '');
  assert.ok(name.includes('补已写章事件钩子'), '中文名须为「补已写章事件钩子」');
  for (const kw of ['分镜', '【已写计划】', '回收站', '未写章行不动', '情感线', '实力线', '自动重提']) {
    assert.ok(desc.includes(kw), '完整说明缺关键词：' + kw);
  }
});

test('G-图标互异：written_fill 与相邻 fill/health 不同形，且避开同形圆箭头陷阱', () => {
  assert.ok(metaLine, 'BTN_META 缺 nvplan:written_fill');
  const icon = metaLine[1].match(/^\s*'([a-z_0-9]+)'/)[1];
  const fillIcon = appSrc.match(/'nvplan:fill': \['([a-z_0-9]+)'/)[1];
  const healthIcon = appSrc.match(/'nvplan:health': \['([a-z_0-9]+)'/)[1];
  assert.notEqual(icon, fillIcon, '与左邻 fill 同图标');
  assert.notEqual(icon, healthIcon, '与右邻 health 同图标');
  assert.ok(!['fill', 'refresh', 'plan_calibrate', 'target', 'bfit'].includes(icon), '落入已知同形图标陷阱：' + icon);
  assert.ok(new RegExp('\\n\\s*' + icon + ':').test(appSrc), 'ICONS 里没有该图标键：' + icon);
});

test('G-图标化接线：applyIconButtons 选择器与 key 数组含 nvplan（现树口径回归守卫）', () => {
  assert.ok(appSrc.includes('button[data-nvplan]'), 'applyIconButtons 选择器缺 button[data-nvplan]');
  assert.ok(/for \(const a of \[[^\]]*'nvplan'/.test(appSrc), 'applyIconButtons key 数组缺 nvplan');
});

test('G-确认弹框接线：忙守卫先于确认；确认后才发 job；取消 return 不发；force=true', () => {
  assert.ok(branch, 'onNvPlanAct 缺 written_fill 分支');
  const b = branch[0];
  const iBusy = b.indexOf('nvJobWasBusy');
  const iConfirm = b.indexOf('confirmBox');
  const iJob = b.indexOf("startNovelJob('written_plan_extract'");
  assert.ok(iBusy >= 0 && iBusy < iConfirm, '忙守卫须在确认弹框之前');
  assert.ok(iConfirm >= 0 && iConfirm < iJob, 'job 须在确认之后发起');
  assert.ok(/confirmBox\([\s\S]{0,400}\)\)\) return;/.test(b.slice(0, iJob)), '取消分支须 return 不发 job');
  assert.ok(b.includes("force: true"), '手动补提取须 force=true');
  assert.ok(b.includes('将按分镜反推已写章的事件/情绪/钩子'), '确认文案须讲清写入【已写计划】口径');
  assert.ok(b.includes('备份到回收站'), '确认文案须说明旧行备份');
  assert.ok(b.includes('自动重提'), '确认文案须说明情感线/实力线随计划变更自动重提');
});

test('G-job 口径：kind 串与后端一致，不经 novel_sync 写口，不新增 RPC', () => {
  assert.ok(branch && branch[0].includes("startNovelJob('written_plan_extract'"), 'job kind 须为 written_plan_extract');
  assert.ok(branch && !branch[0].includes('novel_sync'), 'written_fill 分支不得调 novel_sync');
  assert.ok(!appSrc.includes("op: 'written_plan"), '不得新增 novel_sync 写口');
});

test('G-刷新链：走 startNovelJob 既有机制（忙标记＋轮询落定 loadNovel 重读，已写表/情感线随动）', () => {
  const sj = appSrc.match(/async function startNovelJob\(kind, args, bookOverride\) \{[\s\S]*?\n\}/);
  assert.ok(sj, '缺 startNovelJob 定义');
  assert.ok(sj[0].includes('nvJobWasBusy = true') && sj[0].includes('checkNovelJob()'), 'startNovelJob 须带忙标记与轮询钩子');
  const ck = appSrc.match(/async function checkNovelJob\(\) \{[\s\S]*?\n\}/);
  assert.ok(ck && ck[0].includes('invalidateNvSbSum()') && ck[0].includes('await loadNovel()'), '作业落定须失效分镜缓存并重读（已写章节表随动）');
});

test('G-归档锁：data-nvplan 只读白名单不含 written_fill（归档即禁用）＋选择器覆盖', () => {
  const wl = appSrc.match(/'data-nvplan': \[([^\]]*)\]/);
  assert.ok(wl, "applyNvArchiveLock 缺 'data-nvplan' 白名单");
  assert.ok(!wl[1].includes('written_fill'), 'written_fill 不得进只读白名单（归档书必须禁用补提取）');
  assert.ok(wl[1].includes("'health'") && wl[1].includes("'view'") && wl[1].includes("'written'"), '既有只读白名单三项须原样保留');
  assert.ok(appSrc.includes("'[data-nvact],[data-nvch],[data-nvplan],[data-nvcard]"), '归档锁选择器缺 data-nvplan 覆盖');
});

test('G-回归：已写章节表两级来源口径不变（计划行→分镜摘要→空占位，本票不改）', () => {
  const m = appSrc.match(/\/\/ BEGIN-CHG020-LOGIC[\s\S]*?\/\/ END-CHG020-LOGIC/);
  assert.ok(m, '缺 CHG020 两级来源标记块');
  const iW = m[0].indexOf('w.task || (w.events || []).length || w.mood || w.hook');
  const iS = m[0].indexOf('const s = (sbRows || []).find');
  const iN = m[0].indexOf('return null;');
  assert.ok(iW >= 0 && iS > iW && iN > iS, '两级来源次序须为 已写计划行→分镜摘要→空');
});

test('G-回归：情感线/实力线自动提取一次守卫未动（force=false 每书一次，忙/归档不触发）', () => {
  assert.ok(/emPlanReady && !nvArchived && !nvJobWasBusy[\s\S]{0,120}startNovelJob\('emotion_extract', \{ \.\.\.nvSrv\(\), force: false \}\)/.test(appSrc), '情感线自动提取守卫被改动');
  assert.ok(/pwPlanReady && !nvArchived && !nvJobWasBusy[\s\S]{0,160}startNovelJob\('power_extract', \{ \.\.\.nvSrv\(\), force: false \}\)/.test(appSrc), '实力线自动提取守卫被改动');
  assert.ok(appSrc.includes("startNovelJob('emotion_extract', { ...nvSrv(), force: true });"), '情感线手动重建口径须保留');
  assert.ok(appSrc.includes("startNovelJob('power_extract', { ...nvSrv(), force: true });"), '实力线手动重建口径须保留');
});

test('G-index.html 无内联 style/script（QCK-309 G1/G2 同口径）', () => {
  assert.ok(!htmlSrc.includes('<style'), 'index.html 出现内联 <style>');
  assert.ok(!/<script(?![^>]*src=)/.test(htmlSrc), 'index.html 出现无 src 内联 <script>');
});

test('G-dialog.js 零扩面：通用确认弹框即可，无 written 新分支', () => {
  assert.ok(!dlgSrc.includes('written_plan') && !dlgSrc.includes('written_fill'), 'dialog.js 不应新增 written 确认分支');
  assert.ok(/function confirmBox\(title, msg\)/.test(appSrc), '通用 confirmBox 须在且镜像取消即 false 语义');
});
