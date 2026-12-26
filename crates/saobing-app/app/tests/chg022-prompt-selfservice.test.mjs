// CHG-022 脱敏单测（源码守卫式，无纯逻辑块）：
// 断言类别列（CHG-027 内嵌面板 → CHG-029 升为第三顶层视图 #nv-skill-view 承载，app.js renderSkillPanel 表头/行/空态）、提示词编辑器注入预览与恢复默认入口与接线
// （dialog.js prompt_edit 分支含 novel_prompt_preview / novel_prompt_reset 调用、二次点击算账确认、reset 后重读回填）。
// 跑法：cd crates/saobing-app/app && node --test tests/*.test.mjs
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import path from 'node:path';

const here = path.dirname(fileURLToPath(import.meta.url));
const appSrc = readFileSync(path.join(here, '..', 'app.js'), 'utf8');
const dlgSrc = readFileSync(path.join(here, '..', 'dialog.js'), 'utf8');

test('app.js：类别列进表头、行与空态（colspan 5→6）', () => {
  const thead = appSrc.match(/<th style="width:90px">类型<\/th><th style="width:90px">类别<\/th>/);
  assert.ok(thead, '表头缺「类别」列（应在「类型」后）');
  assert.ok(/<td>\$\{esc\(it\.category \|\| \(it\._type === 'skill' \? '技能' : ''\)\)\}<\/td>/.test(appSrc), '行内类别 td 缺失');
  assert.ok(appSrc.includes('colspan="6" class="empty">没有') && !/colspan="5" class="empty">没有/.test(appSrc), '空态 colspan 未从 5 改 6');
  assert.ok(appSrc.includes('功能提示词按类别分组；编辑时可注入预览（示例数据）与恢复默认。'), '顶部说明缺追加句');
});

test('app.js：编辑器带 data-pid/data-ppath 与预览/恢复默认按钮和只读预览面板', () => {
  assert.ok(/class="prompt-editor" data-pid="\$\{esc\(it\.id \|\| ''\)\}" data-ppath="\$\{esc\(it\.path \|\| ''\)\}"/.test(appSrc), 'prompt-editor 容器缺 data-pid/data-ppath');
  assert.ok(appSrc.includes('data-ppreview="1"') && appSrc.includes('data-preset="1"'), '缺预览/恢复默认按钮 data 标记');
  assert.ok(appSrc.includes('data-ppanel="1"') && appSrc.includes('data-ppclose="1"'), '缺编辑器内只读预览面板');
  assert.ok(appSrc.includes("script: 'prompt_edit', onEvent:") && appSrc.includes("action === 'toast'"), 'prompt_edit modal 未接 onEvent（窗内 toast 无法转达）');
});

const htmlSrc = readFileSync(path.join(here, '..', 'index.html'), 'utf8');

test('CHG-029 面板挂载位：Skill 面板由第三顶层视图 #nv-skill-view 承载（全页互斥显隐）', () => {
  assert.match(htmlSrc, /<div id="nv-skill-view" class="hidden">/);
  const iSkill = htmlSrc.indexOf('<div id="nv-skill-view"');
  const iDetail = htmlSrc.indexOf('id="nv-detail"');
  const region = htmlSrc.slice(iSkill, iDetail);
  assert.ok(region.includes('id="nv-skill-panel"') && region.includes('id="nv-skill-note"'), 'note/面板不在 #nv-skill-view 区段内');
  assert.match(htmlSrc, /data-nvt="skill">Skill与提示词</);
});

test('CHG-029 对齐旧弹框（78bad75 openNovelSkills）逐项：双 tab/未调试/类别/状态字数/路径/编辑分流/编辑器恢复默认', () => {
  assert.ok(appSrc.includes('<button type="button" class="subtab on" data-skill-tab="local">本地模型</button>'), '缺本地/远程双 tab');
  assert.ok(appSrc.includes('data-skill-tab="remote"') && appSrc.includes('未调试'), '远程 tab 或未调试 badge 缺失');
  assert.ok(appSrc.includes('<th style="width:90px">类别</th>'), '缺类别列');
  assert.ok(appSrc.includes('已创建') && appSrc.includes('未创建') && appSrc.includes(' 字</span>'), '缺已创建/未创建状态或字数');
  assert.ok(appSrc.includes("<td class=\"mono clip\" title=\"${esc(it.path || '')}\">"), '缺路径列（title 全路径）');
  assert.ok(/if \(it\._type === 'prompt'\) await openPromptEditor\(it\);\s*\n\s*else await editSkillFile\(it\);/.test(appSrc), '编辑入口未按类型分流到提示词编辑器/Skill 编辑器');
  assert.ok(appSrc.includes('data-preset="1"') && appSrc.includes('title="恢复默认"'), '编辑器缺恢复默认入口');
  assert.ok(appSrc.includes("renderSkillPanel(); // 编辑结束回面板即刷新状态与字数"), '编辑后未回刷面板');
});

const pe = dlgSrc.match(/key === 'prompt_edit'\) \{[\s\S]*?\n  \} else if \(key === 'novel_snaps'\)/);
assert.ok(pe, "dialog.js 里找不到 prompt_edit 分支（至 novel_snaps 前）");
const peSrc = pe[0];

test('dialog.js prompt_edit：注入预览走 novel_prompt_preview 并展示示例数据', () => {
  assert.ok(peSrc.includes("call('novel_prompt_preview', { id })"), '缺 novel_prompt_preview 调用');
  assert.ok(peSrc.includes('dataset.pid'), '预览取容器 data-pid 缺失');
  assert.ok(peSrc.includes('（示例数据·不跑模型）'), '预览面板标题缺示例数据标注');
  assert.ok(peSrc.includes("classList.remove('hidden')"), '预览面板未展示（remove hidden 缺失）');
});

test('dialog.js prompt_edit：恢复默认先算账二次确认，reset 后重读回填', () => {
  assert.ok(peSrc.includes('确认覆盖：当前 ') && peSrc.includes("' 字 → 出厂默认'"), '缺二次点击算账文案（当前 X 字 → 出厂默认）');
  assert.ok(/now - rReadyAt > 5000/.test(peSrc), '缺 5 秒二次确认窗口');
  assert.ok(peSrc.includes("call('novel_prompt_reset', { path })"), '缺 novel_prompt_reset 调用');
  const iReset = peSrc.indexOf("call('novel_prompt_reset'");
  const iRead = peSrc.indexOf("call('novel_prompt_read'");
  assert.ok(iReset > 0 && iRead > iReset, '恢复默认后未按「先 reset 再重读」顺序回填');
  assert.ok(peSrc.includes('ta.value = rd.text'), '重读后未回填 textarea');
  assert.ok(!peSrc.includes('rm'), 'prompt_edit 分支不应出现删除逻辑');
});

test('既有占位符校验逻辑未动（sync/ph_status/prompt_err 仍在）', () => {
  assert.ok(peSrc.includes('const sync = () => {'), 'sync 纯校验被挪走/删除');
  assert.ok(peSrc.includes("#ph_status") || peSrc.includes("querySelector('#ph_status')"), 'ph_status 接线缺失');
  assert.ok(peSrc.includes("querySelector('#prompt_err')"), 'prompt_err 接线缺失');
});
