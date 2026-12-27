// QCK-318 脱敏源码守卫：弹框灰窗竞态修复（loaded 握手＋看门狗）＋针对列对齐。
// 断言全为 main.rs/dialog.js/app.js/style.css 源码机械核验（沿用 qck315/316/317 源码守卫口径），夹具零真实书名人名。
// 跑法：cd crates/saobing-app/app && node --test tests/*.test.mjs
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import path from 'node:path';

const here = path.dirname(fileURLToPath(import.meta.url));
const root = path.join(here, '..');
const rsSrc = readFileSync(path.join(here, '..', '..', 'src', 'main.rs'), 'utf8');
const dlgSrc = readFileSync(path.join(root, 'dialog.js'), 'utf8');
const appSrc = readFileSync(path.join(root, 'app.js'), 'utf8');
const cssSrc = readFileSync(path.join(root, 'style.css'), 'utf8');

function arm(from, to) {
  const s = rsSrc.indexOf(from);
  assert.ok(s >= 0, `main.rs 缺命令臂 ${from}`);
  const e = to ? rsSrc.indexOf(to, s) : -1;
  assert.ok(e > s, `main.rs 命令臂 ${from} 终止锚缺失`);
  return rsSrc.slice(s, e);
}

test('QCK-318 REQ-001：dialog_open 只建窗不显示——臂内无 show/place/present/focus，旧窗关闭移交握手', () => {
  const a = arm('"dialog_open" =>', '"dialog_get" =>');
  assert.ok(!/\.show\(\)/.test(a), 'dialog_open 臂仍残留 .show()');
  assert.ok(!/place_dialog_over_main/.test(a), 'dialog_open 臂仍残留 place_dialog_over_main');
  assert.ok(!/present\(\)/.test(a), 'dialog_open 臂仍残留 present()');
  assert.ok(!/set_focus/.test(a), 'dialog_open 臂仍残留 set_focus');
  assert.ok(!/w\.close\(\)/.test(a), 'dialog_open 臂不应再直接关旧窗');
  assert.ok(/prev_label = cur_dialog_label\(\)/.test(a), 'dialog_open 未记录 prev_label');
  assert.ok(/\.visible\(false\)/.test(a) && /\.decorations\(false\)/.test(a) && /\.always_on_top\(true\)/.test(a), '建窗隐藏/无边框/置顶口径不回归');
  assert.ok(/set_icon\(window_icon\(\)\)/.test(a) && /set_icon_name\(Some\("saobing-model-controller-rs"\)\)/.test(a), 'set_icon/gtk icon_name 无显示副作用步骤应保留');
});

test('QCK-318 REQ-001/004：DialogState 三处透传铁律齐全（结构体＋open 初始化＋result 返回）', () => {
  const st = rsSrc.slice(rsSrc.indexOf('struct DialogState'), rsSrc.indexOf('static DIALOG'));
  assert.ok(/loaded: bool/.test(st) && /prev_label: Option<String>/.test(st), 'DialogState 缺 loaded/prev_label');
  assert.ok(/width: f64/.test(st) && /height: f64/.test(st), 'DialogState 缺放置用 width/height');
  const open = arm('"dialog_open" =>', '"dialog_get" =>');
  assert.ok(/loaded: false/.test(open) && /prev_label,/.test(open), 'dialog_open 初始化缺 loaded:false/prev_label');
  const res = arm('"dialog_result" =>', '"dialog_drag" =>');
  assert.ok(/"loaded": st\.loaded/.test(res), 'dialog_result 命中态未透传 loaded');
  assert.ok(/"loaded": false/.test(res), 'dialog_result !ready 分支未透传 loaded');
});

test('QCK-318 REQ-002：dialog_loaded 臂＝握手显示链＋关 prev 旧窗＋幂等', () => {
  const a = arm('"dialog_loaded" =>', '"dialog_rekick" =>');
  assert.ok(/st\.loaded = true/.test(a), 'dialog_loaded 未置 loaded=true');
  assert.ok(/if st\.loaded \{[\s\S]*?\{"ok": true\}/.test(a), 'dialog_loaded 幂等 no-op 缺失');
  assert.ok(/_ => return json!\(\{"ok": false\}\)/.test(a), 'dialog_loaded id 不匹配应 ok:false 不动作');
  assert.ok(/place_dialog_over_main\(app, &w, fallback\)/.test(a), 'dialog_loaded 缺 place（存的 width/height 回退）');
  assert.ok(/\.show\(\)/.test(a) && /gw\.present\(\)/.test(a) && /set_focus/.test(a), 'dialog_loaded 缺 show/present/set_focus');
  assert.ok(/st\.prev_label\.take\(\)/.test(a), 'dialog_loaded 应取走并清 prev_label');
  assert.ok(/if old != label \{[\s\S]*?\.close\(\)/.test(a), 'dialog_loaded 未在新窗显示后关 prev 旧窗（≠当前 label 才关）');
});

test('QCK-318 REQ-003：dialog_rekick 臂＝!loaded 补救＋reload；已 loaded no-op', () => {
  const a = arm('"dialog_rekick" =>', '"dialog_answer" =>');
  assert.ok(/if st\.loaded \{[\s\S]*?\{"ok": true\}/.test(a), 'dialog_rekick 已 loaded 应 no-op ok');
  assert.ok(/\.show\(\)/.test(a) && /place_dialog_over_main/.test(a) && /gw\.present\(\)/.test(a) && /set_focus/.test(a), 'dialog_rekick 缺 show/place/present/set_focus');
  assert.ok(/w\.reload\(\)/.test(a), 'dialog_rekick 缺 reload（握手链自愈）');
});

test('QCK-318 REQ-002/003：新命令经 dialog_ 前缀路由注册进 dialog_cmd（现场口径：非 invoke_handler 逐条登记）', () => {
  assert.ok(rsSrc.includes('fn dialog_cmd'), 'dialog_cmd 入口缺失');
  assert.ok(/name\.starts_with\("dialog_"\)/.test(rsSrc), 'cmd 命令入口 dialog_ 前缀路由不回归');
  assert.ok(rsSrc.includes('"dialog_loaded" =>') && rsSrc.includes('"dialog_rekick" =>'), '新命令未进 dialog_cmd 匹配臂');
});

test('QCK-318 REQ-005：dialog.js boot 第一条语句报 dialog_loaded 且先于 dialog_get', () => {
  const s = dlgSrc.indexOf('async function boot()');
  assert.ok(s >= 0, 'boot() 缺失');
  const e = dlgSrc.indexOf('\nboot();', s);
  assert.ok(e > s, 'boot() 调用点缺失');
  const body = dlgSrc.slice(s, e);
  assert.ok(body.indexOf("call('dialog_loaded'") < body.indexOf("call('dialog_get'"), 'dialog_loaded 未先于 dialog_get');
  // 第一条可执行语句：boot 体剥掉行注释后第一行非空即握手回执（逐行口径，勿用 [^]* 全文剥块）
  const first = body
    .slice(body.indexOf('{') + 1)
    .split('\n')
    .map((l) => l.trim())
    .filter((l) => l && !l.startsWith('//'))
    .shift();
  assert.ok(first === "call('dialog_loaded', { id }).catch(() => {});", `boot 首语句非握手回执：${first}`);
});

test('QCK-318 REQ-006：app.js modal 看门狗双档常量＋rekick 一次＋超时关窗 toast 齐全', () => {
  const s = appSrc.indexOf('function modal(title, bodyHtml, buttons, opts = {})');
  assert.ok(s >= 0, 'modal() 缺失');
  const e = appSrc.indexOf('function confirmBox', s);
  const body = appSrc.slice(s, e);
  assert.ok(/const t0 = Date\.now\(\);/.test(body) && /let rekicked = false;/.test(body), '看门狗 t0/rekicked 缺失');
  assert.ok(/now - t0 > 2500/.test(body), '缺 2500ms rekick 档');
  assert.ok(/now - t0 > 6000/.test(body), '缺 6000ms 兜底档');
  assert.ok(/!rekicked[\s\S]*?call\('dialog_rekick', \{ id \}\)/.test(body), 'dialog_rekick 未挂 !rekicked 仅一次');
  assert.ok(/rekicked && now - t0 > 6000\) \{[\s\S]*?clearInterval\(timer\);[\s\S]*?call\('dialog_close', \{ id \}\)[\s\S]*?toast\('弹框加载失败，请重试', false\);[\s\S]*?finish\(null\);/.test(body), '6000ms 兜底链缺 clearInterval/dialog_close/toast/finish(null)');
  assert.ok(/res\.ok && !res\.loaded/.test(body), '轮询未按 loaded 判握手');
  // 不回归：ready/closed 原语义链保留
  assert.ok(/if \(res\.ready\) \{/.test(body) && /else if \(res\.closed\) \{/.test(body), 'ready/closed 原语义被误改');
});

test('QCK-318 REQ-007：针对列水平居中＋按钮基线对齐（两表同修），文本省略号口径不回归', () => {
  const tg = cssSrc.match(/^\.pdim-tbl td\.pdim-tg, #pw-dim-table td\.pw-dim-tg \{([^}]*)\}/m);
  assert.ok(tg, '针对列单元格规则缺失');
  assert.ok(/text-align: center/.test(tg[1]), '针对列缺 text-align: center');
  assert.ok(/font-size: 11px/.test(tg[1]), '针对列 font-size: 11px 不回归');
  const ib = cssSrc.match(/^\.pdim-tbl td\.pdim-tg \.ibtn, #pw-dim-table td\.pw-dim-tg \.ibtn \{([^}]*)\}/m);
  assert.ok(ib, '针对列 .ibtn 垂直对齐规则缺失');
  assert.ok(/vertical-align: middle/.test(ib[1]), '针对列 .ibtn 缺 vertical-align: middle');
  const txt = cssSrc.match(/^\.pdim-tbl \.pdim-tg-txt, #pw-dim-table \.pw-dim-tg-txt \{([^}]*)\}/m);
  assert.ok(txt && /vertical-align: middle/.test(txt[1]), '.tg-txt 已 middle 口径不应被动');
});
