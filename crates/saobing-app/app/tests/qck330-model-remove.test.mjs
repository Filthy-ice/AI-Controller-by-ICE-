// QCK-330 源码守卫：文本模型服务页每行「移除」按钮＋后端 model_remove 双口径删除。
// 断言 app.js 行按钮/处理器三段关键锚点＋models_ui.rs 守卫与文案关键串齐备。
// 跑法：cd crates/saobing-app/app && node --test tests/*.test.mjs
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import path from 'node:path';

const here = path.dirname(fileURLToPath(import.meta.url));
const appSrc = readFileSync(path.join(here, '..', 'app.js'), 'utf8');
const rsSrc = readFileSync(path.join(here, '..', '..', 'src', 'models_ui.rs'), 'utf8');

test('QCK-330 B1 ops 数组追加 data-row-remove 红色移除按钮', () => {
  assert.ok(appSrc.includes('data-row-remove="${i}"'), 'ops 缺 data-row-remove 按钮');
  assert.ok(appSrc.includes('title="移除">${ICONS.del}</button>'), '移除按钮缺 ICONS.del');
  assert.ok(appSrc.includes('ibtn-sm ibtn-danger" data-row-remove'), '移除按钮不是 danger 样式');
});

test('QCK-330 B2 处理器：confirmDeleteBox＋model_remove 调用＋running 硬拦', () => {
  const h = appSrc.match(/tb\.querySelectorAll\('\[data-row-remove\]'\)[\s\S]*?\n  \}\)\);/);
  assert.ok(h, '找不到 data-row-remove 处理器');
  assert.ok(h[0].includes("confirmDeleteBox('移除模型'"), '处理器缺 confirmDeleteBox(移除模型)');
  assert.ok(h[0].includes("call('model_remove'"), '处理器缺 model_remove 调用');
  assert.ok(h[0].includes('hard: !!d.hard'), '处理器没透传 hard');
  assert.ok(h[0].includes('先点停止再移除'), '处理器缺 running 前端硬拦');
  assert.ok(h[0].includes('if (r.ok) refreshService();'), '成功后缺 refreshService');
});

test('QCK-330 A 后端守卫与文案关键串', () => {
  assert.ok(rsSrc.includes('只允许移除模型目录'), '缺越界拒绝文案');
  assert.ok(rsSrc.includes('还有服务在用它'), '缺运行守卫文案');
  assert.ok(rsSrc.includes('回收站与模型目录同盘'), '缺回收站同盘提示');
  assert.ok(rsSrc.includes('fn model_remove_group'), '缺分片纯函数');
  assert.ok(rsSrc.includes('fn model_remove_candidate_keys'), '缺候选键纯函数');
  assert.ok(rsSrc.includes('已清理配置残留'), '缺清理计数文案');
  assert.ok(rsSrc.includes('（无配置残留）'), '缺 N=0 文案');
});
