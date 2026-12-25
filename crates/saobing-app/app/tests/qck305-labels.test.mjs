// QCK-305 脱敏单测：从 app.js 的 BEGIN/END-QCK305-LOGIC 标记块提取闸名/兜底文案映射纯函数，
// 并与 core import_gate_label 源文逐字比对（单源防漂移）。
// 跑法：cd crates/saobing-app/app && node --test tests/*.test.mjs
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import path from 'node:path';

const here = path.dirname(fileURLToPath(import.meta.url));
const appSrc = readFileSync(path.join(here, '..', 'app.js'), 'utf8');
const coreSrc = readFileSync(path.join(here, '..', '..', '..', 'saobing-core', 'src', 'novel', 'n08', 'with_cast_in_import.rs'), 'utf8');

const m = appSrc.match(/\/\/ BEGIN-QCK305-LOGIC[\s\S]*?\/\/ END-QCK305-LOGIC/);
assert.ok(m, 'app.js 里找不到 QCK305 纯逻辑标记块');
const { gateFallbackMsg, gateNameLabel } = new Function(
  m[0] + '\nreturn { gateFallbackMsg, gateNameLabel };',
)();

// 从 core import_gate_label 的 match 臂提取 stage→文案（单源）
function coreGateLabels() {
  const fn = coreSrc.match(/pub fn import_gate_label\([^)]*\)[^{]*\{([\s\S]*?)\n\}/);
  assert.ok(fn, 'core 里找不到 import_gate_label');
  const out = {};
  for (const arm of fn[1].matchAll(/"([A-Za-z_]+)"\s*=>\s*"([^"]+)"/g)) {
    if (arm[1] !== '_') out[arm[1]] = arm[2];
  }
  return out;
}

test('兜底文案四条与 core import_gate_label 逐字一致', () => {
  const core = coreGateLabels();
  for (const stage of ['gate_cast', 'gate_faction', 'gate_items', 'gate_memory', 'gate_relations']) {
    assert.ok(core[stage], `core 缺 ${stage} 臂`);
    assert.equal(gateFallbackMsg(stage), core[stage], `${stage} 兜底文案与 core 不一致`);
  }
});

test('闸名映射：四 stage→人物闸/势力闸/物品闸，旧名与未知→记忆闸', () => {
  assert.equal(gateNameLabel('gate_cast'), '人物闸');
  assert.equal(gateNameLabel('gate_faction'), '势力闸');
  assert.equal(gateNameLabel('gate_items'), '物品闸');
  assert.equal(gateNameLabel('gate_memory'), '记忆闸');
  assert.equal(gateNameLabel('gate_relations'), '记忆闸'); // 旧版断点名按记忆闸接续
  assert.equal(gateNameLabel('gate_unknown'), '记忆闸');
  assert.equal(gateNameLabel(undefined), '记忆闸');
});

test('兜底文案：未知 stage 按记忆闸文案', () => {
  assert.equal(gateFallbackMsg('gate_unknown'), coreGateLabels().gate_memory);
});

test('checkImportGate 消费点已走纯函数（无残留硬编码三元）', () => {
  assert.match(appSrc, /nvGateMsg = g\.msg \|\| gateFallbackMsg\(g\.stage\);/);
  assert.match(appSrc, /const gate = gateNameLabel\(g\.stage\);/);
  assert.doesNotMatch(appSrc, /g\.stage === 'gate_cast' \? '已暂停/, '兜底 msg 仍有旧的两分支硬编码');
  assert.doesNotMatch(appSrc, /g\.stage === 'gate_cast' \? '人物闸'/, '闸名仍有旧的两分支硬编码');
});

test('index.html nv-resume 提示覆盖四闸', () => {
  const html = readFileSync(path.join(here, '..', 'index.html'), 'utf8');
  const tip = html.match(/id="nv-resume"[^>]*data-tip="([^"]+)"/);
  assert.ok(tip, '找不到 nv-resume data-tip');
  for (const w of ['人物闸', '势力闸', '物品闸', '记忆闸']) {
    assert.ok(tip[1].includes(w), `data-tip 缺 ${w}`);
  }
});
