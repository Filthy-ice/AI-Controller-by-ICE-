// QCK-309 脱敏源码守卫：CSP style-nonce 陷阱防复发。
// Tauri codegen 对 HTML 内联 <style> 注入 nonce，nonce 存在时 CSP 'unsafe-inline' 失效，
// 全部经 innerHTML 写入的 inline style 属性（进度条填充宽度等）被拦。
// 断言：index.html 不含内联 <style>；不含无 src 的内联 <script>；style.css 保留外移锚点规则。
// 跑法：cd crates/saobing-app/app && node --test tests/*.test.mjs
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import path from 'node:path';

const here = path.dirname(fileURLToPath(import.meta.url));
const htmlSrc = readFileSync(path.join(here, '..', 'index.html'), 'utf8');
const cssSrc = readFileSync(path.join(here, '..', 'style.css'), 'utf8');

test('QCK-309 G1 index.html 不含内联 <style>（防 Tauri style-nonce 令 unsafe-inline 失效）', () => {
  assert.ok(!htmlSrc.includes('<style'), 'index.html 出现内联 <style>，会使 CSP style-src 注入 nonce 并拦截全部 inline style 属性');
  assert.ok(!/<\/style>/.test(htmlSrc), 'index.html 残留 </style> 闭合标签');
});

test('QCK-309 G2 index.html 不含无 src 的内联 <script>', () => {
  assert.ok(!/<script(?![^>]*src=)/.test(htmlSrc), 'index.html 出现无 src 的内联 <script>，同理触发 script nonce 使 unsafe-inline 失效');
});

test('QCK-309 G3 style.css 保留外移块锚点选择器（#em-graph 与 #em-table 各至少一条）', () => {
  assert.ok(/\/\* CHG-023 情感线子页签样式/.test(cssSrc), 'style.css 缺 CHG-023 外移块注释锚点');
  const emGraph = cssSrc.match(/^#em-graph[^{]*\{/gm) || [];
  assert.ok(emGraph.length >= 1, 'style.css 缺 #em-graph 作用域规则');
  const emTable = cssSrc.match(/^#em-table[^{]*\{/gm) || [];
  assert.ok(emTable.length >= 1, 'style.css 缺 #em-table 作用域规则');
  assert.ok(/#em-graph \{[^}]*background: var\(--map-rail\)/.test(cssSrc), '缺 #em-graph 容器规则（QCK-319 口径：不透明 --map-rail 实底）');
  assert.ok(/#em-table th\.col-fixed/.test(cssSrc), '缺 #em-table 末条规则，外移疑似丢行');
});
