// QCK-335 源码守卫：装备栏 UI 页面＋后端预览通道最小增量。
// 断言面：子标签与两级一页、格子弹层三态、徽标纯派生、受控词表、man 标记、
// 重提取差异弹层（确认并入保存／取消 drop 零写入）、双向跳转、后端增量挂点。
// 跑法：cd crates/saobing-app/app && node --test tests/*.test.mjs
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import path from 'node:path';

const here = path.dirname(fileURLToPath(import.meta.url));
const appSrc = readFileSync(path.join(here, '..', 'app.js'), 'utf8');
const cssSrc = readFileSync(path.join(here, '..', 'style.css'), 'utf8');
const htmlSrc = readFileSync(path.join(here, '..', 'index.html'), 'utf8');
const slotsRs = readFileSync(path.join(here, '..', '..', '..', 'saobing-core', 'src', 'cast', 'slots.rs'), 'utf8');
const castUiRs = readFileSync(path.join(here, '..', '..', 'src', 'cast_ui.rs'), 'utf8');
const libRs = readFileSync(path.join(here, '..', '..', 'src', 'lib.rs'), 'utf8');

test('index.html：装备栏第四子标签＋独立 tabpane＋两级一页骨架', () => {
  assert.ok(/<button class="subtab" data-sub="slots">装备栏<\/button>/.test(htmlSrc), '缺 data-sub="slots" 装备栏子标签');
  assert.ok(/data-pane="nv" data-val="slots"/.test(htmlSrc), '缺 slots tabpane');
  assert.ok(/id="cast-slotdefs"/.test(htmlSrc), '缺槽位定义表容器');
  assert.ok(/id="slots-person"/.test(htmlSrc), '缺人物选择器');
  assert.ok(/id="slots-cells"/.test(htmlSrc), '缺占用格子区');
  assert.ok(/id="slots-loose"/.test(htmlSrc), '缺非槽位携带区');
  for (const a of ['sadd', 'sdel', 'sre']) assert.ok(htmlSrc.includes(`data-castrow="${a}"`), `缺工具按钮 ${a}`);
  // 物品页保留（降二级入口不删页）
  assert.ok(/<button class="subtab" data-sub="items">物品<\/button>/.test(htmlSrc), '物品子标签被误删');
});

test('renderSlotsEditors：定义表行内编辑＋手改置 man＋徽标纯派生无开关控件', () => {
  assert.ok(/function renderSlotsEditors\(\)/.test(appSrc), '缺 renderSlotsEditors');
  assert.ok(/renderSlotsEditors\(\);/.test(appSrc.split('async function loadCastFile')[1].split('\n}')[0]), 'loadCastFile 未挂渲染分发');
  assert.ok(/if \(key === 'nv' && val === 'slots'\)/.test(appSrc), 'applySub 未分发 slots 子页');
  assert.ok(/row\[f\] = nv;\n\s*row\.man = true;/.test(appSrc), '定义表手改未置 man:true');
  assert.ok(/function slotCapBadge\(cap\)/.test(appSrc), '缺 slotCapBadge 派生函数');
  assert.ok(/c === 1[\s\S]*互斥/.test(appSrc) && /可共享 \$\{c\}/.test(appSrc) && /sb-free">不限/.test(appSrc), '徽标三档派生不全');
  assert.ok(!/data-sf="share"/.test(appSrc) && !/slot-share/.test(appSrc) && !/slotShare/.test(appSrc), '出现独立共享开关控件（违反派生口径）');
  assert.ok(/data-sf="cap"[\s\S]*slotCapBadge\(sl\.cap\)/.test(appSrc), '容量列未接派生徽标');
});

test('格子弹层：三态渲染 occ/empty/unknown＋点击弹层改状态选物品＋例外编辑', () => {
  assert.ok(/st === 'occ' \? `<button type="button" class="slots-cell-item" data-sitem=/.test(appSrc), 'occ 态未渲染物品名跳链');
  assert.ok(/st === 'empty' \? '空' : '？'/.test(appSrc), 'empty/unknown 三态渲染缺失');
  assert.ok(/function openSlotCellModal\(person, slotName\)/.test(appSrc), '缺格子弹层函数');
  assert.ok(/id="sc_state"/.test(appSrc) && /id="sc_item"/.test(appSrc) && /id="sc_exccap"/.test(appSrc), '弹层缺三态/物品/例外编辑控件');
  assert.ok(/occ\.man = true;/.test(appSrc), '格子手改未置 man');
  assert.ok(/function slotAppliesTo\(sl, person\)/.test(appSrc), '缺 who 适用＋例外涉及判定');
});

test('空表态：未建槽位表出空态提示＋「从设定提取」按钮', () => {
  assert.ok(/id="cast-slots-empty-hint"/.test(htmlSrc) && /还没建装备槽位表/.test(htmlSrc), '缺空态提示条');
  assert.ok(/sre\.textContent = castSlotsExists \? '重新提取槽位' : '从设定提取'/.test(appSrc), '提取按钮未随空态改文案');
  assert.ok(/还没有槽位定义——提取或手建后这里出现占用格子/.test(appSrc), '下半区空态未出？格');
});

test('受控词表：物品槽位注记与格子弹层只出下拉，不放手输新名', () => {
  assert.ok(/itemSel\('slot', i, it\.slot \|\| '', slotNamesUi\(\)/.test(appSrc), '物品页槽位注记非现有槽位名下拉');
  assert.ok(/<td[^>]*>\s*<input data-if="slot"/.test(appSrc) === false, '物品页出现手输槽位名输入框');
  assert.ok(/<select id="sc_item">/.test(appSrc), '格子弹层物品非下拉');
  assert.ok(/<th data-min="84"[^>]*>槽位<\/th>/.test(htmlSrc), 'index.html 物品表头缺槽位列');
});

test('载荷组装：slots 键 {slots,exc,occ,note?}＋man 标记＋缺省不带（旧行为）', () => {
  assert.ok(/function buildSlotsOut\(\)/.test(appSrc), '缺 buildSlotsOut');
  assert.ok(/const out = \{ slots: rows, exc, occ \};/.test(appSrc), '载荷三数组结构缺失');
  assert.ok(/if \(castSlotsNoteDirty \|\| \(castSlotsNote \|\| ''\)\.trim\(\)\) out\.note = castSlotsNote;/.test(appSrc), 'note 可缺省键未实现');
  assert.ok(/if \(sl\.man\) o\.man = true;/.test(appSrc) && /if \(e\.man\) o\.man = true;/.test(appSrc) && /if \(x\.man\) o\.man = true;/.test(appSrc), '三数组 man 标记未随载荷');
  assert.ok(/if \(slotsDirty \|\| castSlotsNoteDirty\) args\.slots = buildSlotsOut\(\);/.test(appSrc), 'cast_save 载荷组装缺 slots 键');
  assert.ok(/slotsDirty = false;[\s\S]*castSlotsNoteDirty = false;/.test(appSrc.split('async function saveCast')[1]), '保存成功未清槽位脏旗');
});

test('重提取链路：novel_job kind＋完成钩子＋差异弹层确认/取消路径', () => {
  assert.ok(/startNovelJob\('cast_slots_reextract', \{ \.\.\.s \}\)/.test(appSrc), '未按既有惯例走 novel_job 启动重提');
  assert.ok(/last\.kind === 'novel:cast_slots_reextract'/.test(appSrc), 'checkNovelJob 缺完成钩子');
  assert.ok(/function openSlotsDiffModal\(diffMsg, pv\)/.test(appSrc), '缺差异过目弹层');
  assert.ok(/手动行不覆盖/.test(appSrc), '弹层缺 man 行标注');
  assert.ok(/if \(res === 'apply'\)/.test(appSrc) && /slotsDirty = true;\n\s*castDirty = true;\n\s*renderSlotsEditors\(\);\n\s*const okSave = await saveCast\(\);/.test(appSrc), '确认路径未并入状态→cast_save');
  assert.ok(/await call\('cast_slots_preview_drop', \{ file: castFile \}\)/.test(appSrc) && /await loadCastFile\(castFile\)/.test(appSrc), '取消路径未 drop＋重拉（零写入）');
  assert.ok(/applySlotsBlock\(r, true\)/.test(appSrc.split('async function loadCastFile')[1]), 'loadCastFile 未入槽位块内存');
  assert.ok(/r\.slot_exc/.test(appSrc) && /r\.slot_occ/.test(appSrc) && /r\.slots_exists/.test(appSrc) && /r\.slots_preview/.test(appSrc), 'applySlotsBlock 键名与盘上 cast_view 不符');
});

test('双向跳转：包按钮改落装备栏选中人物＋格子物品名跳物品页＋物品页占用人物回链', () => {
  assert.ok(/jumpToSlotsPerson\(nm\);\n\s*\}\)\n\s*\);/.test(appSrc), '「包」按钮未改跳装备栏');
  assert.ok(!/itemsBagFilter = nm;\n\s*showSub\('nv', 'items'\);/.test(appSrc), '「包」按钮旧物品页过滤路径残留');
  assert.ok(/function jumpToSlotsPerson\(name\)/.test(appSrc) && /function jumpToItemRow\(itemName\)/.test(appSrc), '缺跳转函数');
  assert.ok(/scrollIntoView\(\{ block: 'center' \}\)/.test(appSrc.split('function jumpToItemRow')[1]), '跳物品页未复用行定位口径');
  assert.ok(/data-itemocc="\$\{i\}"/.test(appSrc) && /slotOccupantsOf\(it && it\.name\)\[0\]/.test(appSrc), '物品页缺占用人物回链');
  assert.ok(/function slotOccupantsOf\(itemName\)/.test(appSrc) && /x\.state === 'occ'/.test(appSrc), '回链未按 slot_occ 反查');
});

test('样式配套：徽标/格子/例外子表类名落 style.css', () => {
  for (const c of ['slot-badge', 'slots-cell', 'slots-loose-item', 'slot-exc-tbl', 'slot-dv-keep']) {
    assert.ok(cssSrc.includes('.' + c), `style.css 缺 ${c}`);
  }
});

test('后端最小增量源码挂点：预览写读删＋cast_view 键＋路由＋保存清预览', () => {
  assert.ok(/pub fn slots_preview_file\(cast_fn: &Path\)/.test(slotsRs), 'slots.rs 缺 slots_preview_file');
  assert.ok(/pub fn slots_preview_load\(cast_fn: &Path\)/.test(slotsRs) && /slots_preview"\)\.then_some\(v\)/.test(slotsRs), 'slots.rs 缺 load＋kind 拒读');
  assert.ok(/pub fn slots_preview_drop\(cast_fn: &Path\) -> bool/.test(slotsRs), 'slots.rs 缺 drop');
  assert.ok(/重提预览\.json/.test(slotsRs) && /slots_preview_save\(&cast_fn, &pv\)/.test(slotsRs), '重提未写预览文件');
  assert.ok(/"slots_preview": cast::slots_preview_load\(&fp\)\.unwrap_or\(Value::Null\)/.test(castUiRs), 'cast_view 缺 slots_preview 键');
  assert.ok(/"cast_slots_preview_drop" =>/.test(libRs), 'lib.rs 缺 drop 路由');
  const saveSrc = libRs.split('if let Some(slots) = slots_payload')[1] || '';
  assert.ok(saveSrc.includes('cast::slots_preview_drop(&fp);'), 'cast_save 槽位分支未成功后清预览');
});
