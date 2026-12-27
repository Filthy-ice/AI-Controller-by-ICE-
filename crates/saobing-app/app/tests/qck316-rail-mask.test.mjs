// QCK-316 脱敏源码守卫：地图名栏整幅底色遮罩修横滚叠字。
// 断言全为 app.js/style.css 源码机械核验（沿用 qck315-rail-zero-height.test.mjs 口径），夹具零真实书名人名。
// 跑法：cd crates/saobing-app/app && node --test tests/*.test.mjs
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import path from 'node:path';

const here = path.dirname(fileURLToPath(import.meta.url));
const appSrc = readFileSync(path.join(here, '..', 'app.js'), 'utf8');
const cssSrc = readFileSync(path.join(here, '..', 'style.css'), 'utf8');

test('QCK-316 REQ-001：pw/em 两处 rail 模板内含整幅高遮罩子层且排在人名之前', () => {
  // QCK-319 口径演进：mask 后新增 rail-head 表头格（仍在人名之前，遮罩→表头→人名 DOM 序不回归）
  assert.ok(appSrc.includes('<div class="pw-lane-rail" style="width:${L.left}px;height:0"><div class="pw-rail-mask" style="height:${L.H}px"></div><div class="pw-rail-head">人物</div>${rail}</div>'), '实力图 rail 缺遮罩子层或顺序/inline 高度不符');
  assert.ok(appSrc.includes('<div class="em-lane-rail" style="width:${L.left}px;height:0"><div class="em-rail-mask" style="height:${L.H}px"></div><div class="em-rail-head">人物</div>${rail}</div>'), '情感图 rail 缺遮罩子层或顺序/inline 高度不符');
});

test('QCK-316 REQ-002：CSS 遮罩规则整幅实底、不吃鼠标靠继承', () => {
  const rule = cssSrc.match(/#pw-graph \.pw-rail-mask, #em-graph \.em-rail-mask \{[^}]*\}/);
  assert.ok(rule, '遮罩 CSS 规则缺失');
  assert.ok(/position: absolute/.test(rule[0]), '遮罩缺 position:absolute');
  assert.ok(/left: 0/.test(rule[0]) && /top: 0/.test(rule[0]), '遮罩缺左上归位');
  assert.ok(/width: 100%/.test(rule[0]), '遮罩缺整幅宽');
  assert.ok(/background: var\(--map-rail\)/.test(rule[0]), '遮罩底色未用语义变量（QCK-317 口径：不透明 --map-rail，浅色不适配）');
  assert.ok(!/pointer-events/.test(rule[0]), '遮罩自设 pointer-events（应继承 rail none）');
});

test('QCK-316 REQ-003：applyPwZoom/applyEmZoom 同步遮罩全高，且全仓仅此两处重设', () => {
  const pw = appSrc.match(/function applyPwZoom\(\) \{[\s\S]*?\n\}/);
  const em = appSrc.match(/function applyEmZoom\(\) \{[\s\S]*?\n\}/);
  assert.ok(pw && em, 'zoom 函数缺失');
  assert.ok(/querySelector\('\.pw-rail-mask'\)/.test(pw[0]) && /mask\.style\.height = Math\.round\(h \* z\)/.test(pw[0]), 'pw zoom 未同步遮罩高度');
  assert.ok(/querySelector\('\.em-rail-mask'\)/.test(em[0]) && /mask\.style\.height = Math\.round\(h \* z\)/.test(em[0]), 'em zoom 未同步遮罩高度');
  assert.equal((appSrc.match(/mask\.style\.height/g) || []).length, 2, '存在 zoom 之外的遮罩 height 重设');
  // 与 stage 同口径：两 zoom 内 stage.style.height 亦用 Math.round(h * z)
  assert.ok(/stage\.style\.height = Math\.round\(h \* z\)/.test(pw[0]) && /stage\.style\.height = Math\.round\(h \* z\)/.test(em[0]), 'stage height 口径被误改（遮罩同式基准失守）');
});

test('QCK-316 REQ-004：QCK-315 口径不回归（rail 零高度、sticky 无 top、表容器禁压缩）', () => {
  assert.equal((appSrc.match(/lane-rail" style="width:\$\{L\.left\}px;height:0"/g) || []).length, 2, 'rail 零高度模板被改动');
  assert.ok(!appSrc.includes('lane-rail" style="width:${L.left}px;height:${L.H}px"'), 'rail 重新带上整幅 inline 高度');
  const railRule = cssSrc.match(/#pw-graph \.pw-lane-rail, #em-graph \.em-lane-rail \{[^}]*\}/);
  assert.ok(railRule && /position: sticky/.test(railRule[0]) && /left: 0/.test(railRule[0]) && !/top:/.test(railRule[0]), '名栏 sticky 钉住口径被误改');
  const cap = cssSrc.match(/#nv-detail \.table-wrap\.pw-cap, #nv-detail \.table-wrap\.tall\.em-cap \{[^}]*\}/);
  assert.ok(cap && /flex: 0 0 auto/.test(cap[0]) && /max-height: 40vh/.test(cap[0]), '表容器禁压缩/40vh 限幅口径被误改');
});
