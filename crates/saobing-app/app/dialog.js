// 独立弹框窗口脚本：渲染主子进程发来的 HTML/按钮，回传结果与事件
const invoke = window.__TAURI__.core.invoke;
const call = (name, p = {}) => invoke('cmd', { name, p });
const $ = (id) => document.getElementById(id);
const id = new URLSearchParams(location.search).get('id') || '';

// BEGIN-CHG021-LOGIC
// CHG-021 关系图节点拖动纯逻辑（供 node 单测提取）。cgEdgeGeom 镜像 app.js castGraphSvg 的 edgePoint/bow 公式——拖动时边按同款几何实时重算，线不断。
function cgEdgeGeom(a, b, aid, bid) {
  const edgePoint = (n, tx, ty) => {
    const nx = n.x + n.w / 2, ny = n.y + n.h / 2;
    const dx = tx - nx, dy = ty - ny;
    if (!dx && !dy) return { x: nx, y: ny };
    const sx = dx ? (n.w / 2) / Math.abs(dx) : Infinity;
    const sy = dy ? (n.h / 2) / Math.abs(dy) : Infinity;
    const t = Math.min(sx, sy);
    return { x: nx + dx * t, y: ny + dy * t };
  };
  const ac = { x: a.x + a.w / 2, y: a.y + a.h / 2 };
  const bc = { x: b.x + b.w / 2, y: b.y + b.h / 2 };
  const p1 = edgePoint(a, bc.x, bc.y), p2 = edgePoint(b, ac.x, ac.y);
  const mx = (p1.x + p2.x) / 2, my = (p1.y + p2.y) / 2;
  const vx = p2.x - p1.x, vy = p2.y - p1.y;
  const len = Math.hypot(vx, vy) || 1;
  const bow = len * 0.10 * (String(aid) < String(bid) ? 1 : -1);
  const qx = mx - vy / len * bow, qy = my + vx / len * bow;
  const d = `M${p1.x.toFixed(1)},${p1.y.toFixed(1)} Q${qx.toFixed(1)},${qy.toFixed(1)} ${p2.x.toFixed(1)},${p2.y.toFixed(1)}`;
  return { p1, p2, qx, qy, d, mid: { x: (p1.x + 2 * qx + p2.x) / 4, y: (p1.y + 2 * qy + p2.y) / 4 } };
}
function cgPosKey(book, kind, center) { return `cg_pos_${book}_${kind}_${center}`; }
function cgPosMerge(old, name, x, y) {
  const m = Object.assign({}, old);
  m[name] = [Math.round(x * 10) / 10, Math.round(y * 10) / 10];
  return m;
}
function cgBounds(boxes, nw, nh, pad) {
  let minX = 0, minY = 0, maxX = nw, maxY = nh;
  for (const b of boxes) {
    minX = Math.min(minX, b.x); minY = Math.min(minY, b.y);
    maxX = Math.max(maxX, b.x + b.w); maxY = Math.max(maxY, b.y + b.h);
  }
  return { x: minX - pad, y: minY - pad, w: maxX - minX + pad * 2, h: maxY - minY + pad * 2 };
}
// END-CHG021-LOGIC

// 画布跟随扩张（QCK-307）：与当前画布 [vx,vy,vx+nw,vy+nh] 取并集＋pad，构造上只扩不缩，四向都扩。
// BEGIN-QCK307-LOGIC
function cgGrow(vx, vy, nw, nh, boxes, pad) {
  let x0 = vx, y0 = vy, x1 = vx + nw, y1 = vy + nh;
  for (const b of boxes) {
    x0 = Math.min(x0, b.x - pad); y0 = Math.min(y0, b.y - pad);
    x1 = Math.max(x1, b.x + b.w + pad); y1 = Math.max(y1, b.y + b.h + pad);
  }
  return { x: x0, y: y0, w: x1 - x0, h: y1 - y0 };
}
// END-QCK307-LOGIC

function escHtml(v) {
  return String(v ?? '').replace(/[&<>"']/g, (c) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' }[c]));
}

function fmtCtx(v) {
  const n = Number(v) || 0;
  if (n >= 1000000 && n % 1000000 === 0) return (n / 1000000) + 'M';
  if (n >= 1000) return Math.round(n / 1000) + 'K';
  return String(n);
}

function computeOutlineRows(startNo, total, rows) {
  const n = rows.length;
  const out = [];
  let cur = startNo;
  for (let i = 0; i < n; i++) {
    const r = rows[i] || {};
    const remain = n - i;
    const want = parseInt(r.end, 10) || 0;
    let end;
    if (i === n - 1) {
      end = Math.max(cur, total);
    } else if (want >= cur) {
      end = Math.min(want, Math.max(cur, total - (remain - 1)));
    } else {
      const span = Math.max(0, total - cur + 1);
      const take = Math.max(1, Math.floor(span / remain));
      end = Math.min(Math.max(cur, total), cur + take - 1);
    }
    out.push({ start: cur, end, content: (r.content || '').trim() });
    cur = end + 1;
  }
  return out;
}

function outlineFormRead(body) {
  const root = body.querySelector('#of-root');
  const start = parseInt((root && root.dataset.start) || '1', 10) || 1;
  const defTotal = parseInt((root && root.dataset.defTotal) || '0', 10) || 0;
  const tin = body.querySelector('#of_total');
  const total = Math.max(1, parseInt((tin && tin.value) || '', 10) || defTotal || 1);
  const ending = (((body.querySelector('#of_ending') || {}).value) || '').trim();
  const rawRows = [...body.querySelectorAll('.of-vol')].map((r) => ({
    end: ((r.querySelector('.of-end') || {}).value) || '',
    content: ((r.querySelector('.of-content') || {}).value) || '',
  }));
  return { start, total, ending, rawRows, rows: computeOutlineRows(start, total, rawRows) };
}

function outlineFormPaint(body) {
  const c = outlineFormRead(body);
  const rows = [...body.querySelectorAll('.of-vol')];
  rows.forEach((r, i) => {
    const calc = c.rows[i] || { start: c.start, end: c.total };
    const st = r.querySelector('.of-start');
    if (st) st.textContent = String(calc.start);
    const en = r.querySelector('.of-end');
    if (en) en.placeholder = '自动 ' + calc.end;
  });
}

function collect(kind) {
  const body = $('dlg-body');
  if (!kind) return undefined;
  if (kind === 'mf') {
    const out = {};
    body.querySelectorAll('[id^="mf_"]').forEach((el) => {
      const k = el.id.slice(3);
      out[k] = el.type === 'checkbox' ? el.checked : el.value;
    });
    return out;
  }
  if (kind === 'fdgroups') {
    // CHG-033：势力去重确认弹框——收集勾选的组下标
    const idx = [];
    body.querySelectorAll('.fdg-pick').forEach((c) => {
      if (c.checked) idx.push(Number(c.dataset.g));
    });
    return { act: 'apply', idx };
  }
  if (kind === 'qa') {
    const items = [...body.querySelectorAll('.qa-item')];
    const answers = items.map((it, i) => {
      const sel = it.querySelector(`input[name="q${i}_r"]:checked`);
      let a = '';
      if (sel && sel.value === '__other__') {
        const inp = it.querySelector('input.qa-other');
        a = ((inp && inp.value) || '').trim();
      } else if (sel) a = sel.value;
      const keep = !!(it.querySelector('input[data-qkeep]') || {}).checked;
      return [a || null, keep];
    });
    return { answers };
  }
  if (kind === 'draft_use' || kind === 'draft_revise') {
    const el = body.querySelector('#draft_edit');
    const out = { action: kind === 'draft_use' ? 'use' : 'revise', draft: el ? el.value : '' };
    const items = [...body.querySelectorAll('#draft_probs .qa-item')];
    out.answers = items.map((it, i) => {
      const sel = it.querySelector(`input[name="dq${i}_r"]:checked`);
      let text = '';
      let pick = -1;
      if (sel && sel.value === '__other__') {
        const inp = it.querySelector('input.qa-other');
        text = ((inp && inp.value) || '').trim();
      } else if (sel) {
        pick = parseInt(sel.value, 10);
        if (isNaN(pick)) pick = -1;
      }
      const keep = !!(it.querySelector('input[data-qkeep]') || {}).checked;
      return { pick, text, keep };
    });
    return out;
  }
  if (kind === 'revise') {
    const items = [...body.querySelectorAll('.qa-item')];
    const answers = items.map((it, i) => {
      const sel = it.querySelector(`input[name="q${i}_r"]:checked`);
      let text = '';
      let pick = -1;
      if (sel && sel.value === '__other__') {
        const inp = it.querySelector('input.qa-other');
        text = ((inp && inp.value) || '').trim();
      } else if (sel) {
        pick = parseInt(sel.value, 10);
        if (isNaN(pick)) pick = -1;
      }
      return { pick, text };
    });
    return { answers };
  }
  if (kind === 'outline_form') {
    const c = outlineFormRead(body);
    return { total: c.total, ending: c.ending, volumes: c.rows.map((x) => ({ start: x.start, end: x.end, content: x.content })) };
  }
  if (kind === 'delete_confirm') {
    const cb = document.querySelector('#dlg_hard');
    return { hard: !!(cb && cb.checked) };
  }
  if (kind === 'confirmBody') {
    const el = body.querySelector('#qa_confirm_body');
    const v = el ? el.value : '';
    return { ok: !!v.trim(), body: v };
  }
  if (kind === 'blueprint') {
    const el = body.querySelector('#bp_edit');
    return { text: el ? el.value : '' };
  }
  if (kind === 'style_orig' || kind === 'style_opt') {
    const original = kind === 'style_orig';
    const el = body.querySelector(original ? '#style_orig' : '#style_opt');
    return { choice: original ? 'original' : 'optimized', text: el ? el.value : '' };
  }
  if (kind === 'remote_model') {
    const out = {};
    body.querySelectorAll('input[id^="rm_"], select[id^="rm_"], textarea[id^="rm_"]').forEach((el) => {
      out[el.id.slice(3)] = el.type === 'checkbox' ? el.checked : el.value;
    });
    return out;
  }
  if (kind === 'remote_key_edit') {
    const el = body.querySelector('#rk_key');
    return { api_key: el ? el.value : '' };
  }
  if (kind === 'skill_edit') {
    const el = body.querySelector('#skill_edit');
    return { text: el ? el.value : '' };
  }
  if (kind === 'prompt_edit') {
    const el = body.querySelector('#prompt_edit');
    return { text: el ? el.value : '' };
  }
  if (kind === 'power_dims') {
    const dimensions = [];
    body.querySelectorAll('#pdim_tbl tbody tr[data-pdim-row]').forEach((tr) => {
      if ((tr.querySelector('[data-pdk="drop"]') || {}).checked) return; // 勾弃用＝不写盘
      const get = (k) => { const el = tr.querySelector('[data-pdk="' + k + '"]'); return el ? String(el.value || '').trim() : ''; };
      const name = get('name');
      if (!name) return; // 空名不回传（后端同规则跳过）
      dimensions.push({
        id: tr.dataset.pdid || '',
        name,
        kind: get('kind'),
        dual: !!(tr.querySelector('[data-pdk="dual"]') || {}).checked,
        scale: get('scale'),
        anchor_rule: get('anchor_rule'),
        expr: get('expr'),
        targets: pdkTargets(tr), // CHG-032 REQ-007/008：新增行与勾选的针对范围一并回传（空＝全书）
      });
    });
    return { dimensions };
  }
  if (kind === 'pdtargets') {
    const chars = [];
    const factions = [];
    body.querySelectorAll('input[data-ptk]:checked').forEach((el) => (el.dataset.ptk === 'faction' ? factions : chars).push(String(el.value || '')));
    return { chars, factions };
  }
  if (typeof kind === 'string' && kind.startsWith('sel:')) {
    const el = body.querySelector(kind.slice(4));
    return el ? el.value : null;
  }
  return null;
}

// 弹框内置脚本（CSP script-src 'self' 下不能用 eval/new Function，按 key 分发）
function runBuiltin(key, ctx) {
  const body = ctx.body, call = ctx.call, emit = ctx.emit;
  if (key === 'settings') {
    const themeBtns = [...body.querySelectorAll('[data-theme-set]')];
    const resolveDlgSys = async () => {
      try {
        const r = await call('system_theme_get', {});
        if (r && r.ok && (r.theme === 'light' || r.theme === 'dark')) return r.theme;
      } catch (e) {}
      return window.matchMedia('(prefers-color-scheme: dark)').matches ? 'dark' : 'light';
    };
    const setDlgTheme = async (v) => {
      const eff = v === 'system' ? await resolveDlgSys() : (v === 'light' ? 'light' : 'dark');
      document.documentElement.dataset.theme = eff;
      document.documentElement.style.colorScheme = eff;
    };
    let selectedTheme = (themeBtns.find((x) => x.classList.contains('on')) || {}).dataset?.themeSet || '';
    themeBtns.forEach((b) => b.addEventListener('click', async () => {
      const v = b.dataset.themeSet;
      const r = await call('settings_set', { key: 'theme', value: v });
      if (r.ok) {
        selectedTheme = v;
        themeBtns.forEach((x) => x.classList.toggle('on', x === b));
        await setDlgTheme(v);
        emit('theme', { value: v });
      } else emit('toast', { msg: r.msg, ok: false });
    }));
    setInterval(async () => {
      if (selectedTheme !== 'system') return;
      const eff = await resolveDlgSys();
      if (selectedTheme === 'system' && document.documentElement.dataset.theme !== eff) {
        document.documentElement.dataset.theme = eff;
        document.documentElement.style.colorScheme = eff;
      }
    }, 2000);
    const auto = body.querySelector('#set-autostart');
    if (auto) auto.addEventListener('change', async () => {
      const r = await call('settings_set', { key: 'autostart', value: auto.checked });
      if (!r.ok) auto.checked = !auto.checked;
      emit('toast', { msg: r.msg, ok: r.ok });
    });
    const tray = body.querySelector('#set-tray');
    if (tray) tray.addEventListener('change', async () => {
      const r = await call('settings_set', { key: 'close_to_tray', value: tray.checked });
      if (!r.ok) tray.checked = !tray.checked;
      emit('toast', { msg: r.msg, ok: r.ok });
    });
    const benchStop = body.querySelector('#set-bench-stop');
    if (benchStop) benchStop.addEventListener('click', async () => {
      const r = await call('bench_cancel', {});
      emit('toast', { msg: r.msg || (r.ok ? '已请求停止实测' : '停止实测失败'), ok: !!r.ok });
    });
    body.querySelectorAll('[data-open-dir]').forEach((b) => b.addEventListener('click', async () => {
      const r = await call('open_path', { path: b.dataset.openDir });
      emit('toast', { msg: r.msg, ok: r.ok });
    }));
    // 导入缓存清单：行文本一律用 textContent 拼装，避免把书名等用户数据当 HTML 注入
    const cacheSum = body.querySelector('#set-cache-sum');
    const cacheList = body.querySelector('#set-cache-list');
    const fmtBytes = (n) => {
      const v = Number(n) || 0;
      if (v < 1024) return `${v} B`;
      if (v < 1024 * 1024) return `${(v / 1024).toFixed(1)} KB`;
      return `${(v / 1024 / 1024).toFixed(1)} MB`;
    };
    let cacheTotal = 0;
    let cacheUnknown = 0;
    const clearBtns = [body.querySelector('#set-cache-clear-unknown'), body.querySelector('#set-cache-clear-all')].filter(Boolean);
    const clearBase = new Map(clearBtns.map((b) => [b, { tip: b.dataset.tip || '', title: b.title || '' }]));
    let armTimer = 0;
    const disarmCache = () => {
      if (armTimer) clearTimeout(armTimer);
      armTimer = 0;
      clearBtns.forEach((b) => {
        delete b.dataset.armed;
        const o = clearBase.get(b);
        if (o) { b.dataset.tip = o.tip; b.title = o.title; }
      });
    };
    const armCache = (b, n) => {
      disarmCache();
      b.dataset.armed = '1';
      const t = `再点一次确认清空（${n} 条）`;
      b.dataset.tip = t;
      b.title = t;
      armTimer = setTimeout(disarmCache, 5000);
    };
    const refreshCache = async () => {
      disarmCache();
      if (!cacheSum) return;
      let r = null;
      try {
        r = await call('novel_sync', { op: 'import_cache_info' });
      } catch (e) {
        r = null;
      }
      if (!r || !r.ok) {
        cacheTotal = 0;
        cacheUnknown = 0;
        cacheSum.textContent = '读取失败';
        if (cacheList) cacheList.textContent = '';
        return;
      }
      cacheTotal = Number(r.total) || 0;
      cacheUnknown = Number(r.unknown) || 0;
      cacheSum.textContent = `共 ${cacheTotal} 条 / ${fmtBytes(r.total_bytes)} / 其中无归属 ${cacheUnknown} 条`;
      if (!cacheList) return;
      cacheList.textContent = '';
      const rows = Array.isArray(r.rows) ? r.rows : [];
      if (!rows.length) {
        cacheList.textContent = '（没有导入缓存）';
        return;
      }
      rows.forEach((row) => {
        const line = document.createElement('div');
        const book = row.book ? String(row.book) : '未知归属';
        const day = row.ts ? new Date((Number(row.ts) || 0) * 1000).toLocaleDateString() : '—';
        line.textContent = `${row.kind || '—'} · ${book} · ${fmtBytes(row.bytes)} · ${day}`;
        cacheList.appendChild(line);
      });
    };
    const bindCacheClear = (btn, scope) => {
      if (!btn) return;
      btn.addEventListener('click', async () => {
        const n = scope === 'all' ? cacheTotal : cacheUnknown;
        if (btn.dataset.armed !== '1') {
          armCache(btn, n);
          emit('toast', { msg: `再点一次确认清空（${n} 条），5 秒内有效`, ok: true });
          return;
        }
        disarmCache();
        const r = await call('novel_sync', { op: 'import_cache_clear', scope });
        emit('toast', { msg: r.msg || (r.ok ? '已清理导入缓存' : '清理导入缓存失败'), ok: !!r.ok });
        if (r.ok) await refreshCache();
      });
    };
    const cacheRefresh = body.querySelector('#set-cache-refresh');
    if (cacheRefresh) cacheRefresh.addEventListener('click', refreshCache);
    bindCacheClear(body.querySelector('#set-cache-clear-unknown'), 'unknown');
    bindCacheClear(body.querySelector('#set-cache-clear-all'), 'all');
    // 点了缓存区之外的任何按钮，立即复位二次确认状态
    body.addEventListener('click', (ev) => {
      const b = ev.target && ev.target.closest ? ev.target.closest('button') : null;
      if (!clearBtns.includes(b)) disarmCache();
    });
    refreshCache();
  } else if (key === 'graph_view') {
    let zoom = 1;
    let mounted = false;
    let detach = null;
    const mount = () => {
    if (detach) { detach(); detach = null; }
    body.querySelectorAll('[data-gzoom], [data-gfocus], [data-greset]').forEach((b) => b.replaceWith(b.cloneNode(true)));
    const stage = body.querySelector('#g_stage');
    const svg = stage && stage.querySelector('svg');
    if (!stage || !svg) return;
    let nw = parseFloat(svg.getAttribute('width')) || 0; // CHG-021: 应用保存位置后可能扩画布，let
    let nh = parseFloat(svg.getAttribute('height')) || 0;
    // QCK-307: 解析 viewBox 原点，画布扩张时与宽高一并维护
    const vb0 = (svg.getAttribute('viewBox') || '').trim().split(/\s+/).map(Number);
    let vx = isFinite(vb0[0]) ? vb0[0] : 0;
    let vy = isFinite(vb0[1]) ? vb0[1] : 0;
    const val = body.querySelector('#gzoom_val');
    const MIN = 0.25, MAX = 4;
    const clamp = (z) => Math.max(MIN, Math.min(MAX, z));
    const setSize = (z) => {
      zoom = clamp(z);
      svg.style.width = (nw * zoom).toFixed(1) + 'px';
      svg.style.height = (nh * zoom).toFixed(1) + 'px';
      if (val) val.textContent = Math.round(zoom * 100) + '%';
    };
    const zoomAt = (z, clientX, clientY) => {
      const sr = stage.getBoundingClientRect();
      const old = zoom;
      const px = clientX == null ? sr.left + sr.width / 2 : clientX;
      const py = clientY == null ? sr.top + sr.height / 2 : clientY;
      const contentX = (px - sr.left + stage.scrollLeft) / old;
      const contentY = (py - sr.top + stage.scrollTop) / old;
      setSize(z);
      stage.scrollLeft = Math.max(0, contentX * zoom - (px - sr.left));
      stage.scrollTop = Math.max(0, contentY * zoom - (py - sr.top));
    };
    const fit = () => {
      const sw = stage.clientWidth - 8, sh = stage.clientHeight - 8;
      if (!nw || !nh || sw <= 0 || sh <= 0) return setSize(1);
      setSize(Math.min(1, sw / nw, sh / nh));
      stage.scrollLeft = 0;
      stage.scrollTop = 0;
    };
    body.querySelectorAll('[data-gzoom]').forEach((btn) => btn.addEventListener('click', (ev) => {
      ev.preventDefault();
      ev.stopPropagation();
      const act = btn.dataset.gzoom;
      if (act === 'in') zoomAt(zoom * 1.2);
      else if (act === 'out') zoomAt(zoom / 1.2);
      else if (act === 'fit') fit();
      else if (act === '100') zoomAt(1);
    }));
    stage.addEventListener('wheel', (ev) => {
      if (!ev.ctrlKey && !ev.metaKey) return;
      ev.preventDefault();
      zoomAt(zoom * (ev.deltaY < 0 ? 1.12 : 1 / 1.12), ev.clientX, ev.clientY);
    }, { passive: false });
    let drag = null;
    stage.addEventListener('mousedown', (ev) => {
      if (ev.button !== 0) return;
      if (ev.target && ev.target.closest && ev.target.closest('.cg-node')) return;
      drag = { x: ev.clientX, y: ev.clientY, left: stage.scrollLeft, top: stage.scrollTop };
      stage.classList.add('dragging');
      ev.preventDefault();
    });
    const onMM = (ev) => {
      if (!drag) return;
      stage.scrollLeft = drag.left - (ev.clientX - drag.x);
      stage.scrollTop = drag.top - (ev.clientY - drag.y);
    };
    const onMU = () => {
      if (!drag) return;
      drag = null;
      stage.classList.remove('dragging');
    };
    window.addEventListener('mousemove', onMM);
    window.addEventListener('mouseup', onMU);
    detach = () => {
      window.removeEventListener('mousemove', onMM);
      window.removeEventListener('mouseup', onMU);
      window.removeEventListener('mousemove', onNMM);
      window.removeEventListener('mouseup', onNMU);
      detach = null;
    };
    const nodeEls = [...svg.querySelectorAll('.cg-node')];
    const edgeEls = [...svg.querySelectorAll('.cg-edge')];
    const labelEls = [...svg.querySelectorAll('.cg-lbl-g')];
    // CHG-021: 节点拖动＋连线实时跟随＋位置按「书＋图种＋中心人物」存 localStorage（节点键用 data-name 稳定名）
    const viewer = body.querySelector('.graph-viewer');
    const book = (viewer && viewer.dataset.book) || '';
    const kind = viewer && viewer.dataset.facdrill ? 'fac' : 'person';
    const center = (viewer && viewer.dataset.center) || svg.dataset.centerId || '';
    const posKey = cgPosKey(book, kind, center);
    const base = new Map();
    nodeEls.forEach((el) => {
      const r = el.querySelector('.cg-box');
      base.set(el.dataset.id, {
        x: parseFloat(r.getAttribute('x')), y: parseFloat(r.getAttribute('y')),
        w: parseFloat(r.getAttribute('width')), h: parseFloat(r.getAttribute('height')),
        name: el.dataset.name || el.dataset.id, el,
      });
    });
    const offs = new Map();
    let saved = {};
    try { saved = JSON.parse(localStorage.getItem(posKey) || '{}') || {}; } catch (e) { saved = {}; }
    const effBox = (id) => {
      const b = base.get(id); const o = offs.get(id) || { dx: 0, dy: 0 };
      return { x: b.x + o.dx, y: b.y + o.dy, w: b.w, h: b.h };
    };
    const edgeModel = edgeEls.map((el) => ({ el, a: el.dataset.a, b: el.dataset.b, g: null, baseMid: null }));
    const lblModel = labelEls.map((el) => ({ el, a: el.dataset.a, b: el.dataset.b }));
    for (const em of edgeModel) {
      if (!base.has(em.a) || !base.has(em.b)) continue;
      em.baseMid = cgEdgeGeom(base.get(em.a), base.get(em.b), em.a, em.b).mid;
    }
    const redrawEdges = () => {
      for (const em of edgeModel) {
        if (!base.has(em.a) || !base.has(em.b)) continue;
        em.g = cgEdgeGeom(effBox(em.a), effBox(em.b), em.a, em.b);
        em.el.setAttribute('d', em.g.d);
      }
      for (const lm of lblModel) {
        const em = edgeModel.find((x) => x.a === lm.a && x.b === lm.b && x.g);
        if (!em || !em.baseMid) continue;
        const dx = em.g.mid.x - em.baseMid.x, dy = em.g.mid.y - em.baseMid.y;
        lm.el.setAttribute('transform', `translate(${dx.toFixed(1)},${dy.toFixed(1)})`);
      }
    };
    const growToFit = () => {
      const boxes = [...base.keys()].map(effBox);
      const g = cgGrow(vx, vy, nw, nh, boxes, 40);
      if (g.x === vx && g.y === vy && g.w === nw && g.h === nh) return;
      vx = g.x; vy = g.y; nw = Math.ceil(g.w); nh = Math.ceil(g.h);
      svg.setAttribute('viewBox', `${vx.toFixed(1)} ${vy.toFixed(1)} ${nw} ${nh}`);
      svg.setAttribute('width', String(nw));
      svg.setAttribute('height', String(nh));
      setSize(zoom); // 同步 CSS 尺寸＝扩 stage 滚动范围；zoom 不变、scroll 不动
    };
    for (const [id, b] of base) {
      const s = saved[b.name];
      if (Array.isArray(s) && isFinite(s[0]) && isFinite(s[1])) offs.set(id, { dx: s[0] - b.x, dy: s[1] - b.y });
    }
    if (offs.size) {
      for (const [id, o] of offs) base.get(id).el.setAttribute('transform', `translate(${o.dx.toFixed(1)},${o.dy.toFixed(1)})`);
      redrawEdges();
    }
    growToFit(); // QCK-307: 无条件跟随扩张（越界→扩，未越界→no-op）
    let ndrag = null;
    let suppressClick = false;
    svg.addEventListener('mousedown', (ev) => {
      if (ev.button !== 0) return;
      const node = ev.target && ev.target.closest ? ev.target.closest('.cg-node') : null;
      if (!node || !base.has(node.dataset.id)) return;
      const o = offs.get(node.dataset.id) || { dx: 0, dy: 0 };
      ndrag = { id: node.dataset.id, x: ev.clientX, y: ev.clientY, dx: o.dx, dy: o.dy, moved: false };
      ev.preventDefault();
      ev.stopPropagation();
    });
    const onNMM = (ev) => {
      if (!ndrag) return;
      if (!ndrag.moved && Math.hypot(ev.clientX - ndrag.x, ev.clientY - ndrag.y) < 4) return;
      ndrag.moved = true;
      stage.classList.add('dragging-node');
      const o = { dx: ndrag.dx + (ev.clientX - ndrag.x) / zoom, dy: ndrag.dy + (ev.clientY - ndrag.y) / zoom };
      offs.set(ndrag.id, o);
      base.get(ndrag.id).el.setAttribute('transform', `translate(${o.dx.toFixed(1)},${o.dy.toFixed(1)})`);
      redrawEdges();
      growToFit(); // QCK-307: 拖动实时跟随扩张，消除 svg 视口裁剪造成的空气墙/遮罩
    };
    const onNMU = () => {
      if (!ndrag) return;
      const was = ndrag; ndrag = null;
      stage.classList.remove('dragging-node');
      if (!was.moved) return;
      suppressClick = true;
      const b = base.get(was.id); const o = offs.get(was.id);
      saved = cgPosMerge(saved, b.name, b.x + o.dx, b.y + o.dy);
      try { localStorage.setItem(posKey, JSON.stringify(saved)); } catch (e) {}
    };
    window.addEventListener('mousemove', onNMM);
    window.addEventListener('mouseup', onNMU);
    svg.addEventListener('click', (ev) => {
      if (suppressClick) { suppressClick = false; ev.stopPropagation(); ev.preventDefault(); }
    }, true);
    const focusBtn = body.querySelector('[data-gfocus]');
    let focusId = null;
    let selectedId = null;
    const updateFocusBtn = () => {
      if (!focusBtn) return;
      const centerId = svg.dataset.centerId || '';
      if (focusId) {
        focusBtn.disabled = false;
        focusBtn.classList.add('on'); // QCK-308: 图标恒定（app.js 初始 markup 的 ICONS.view），聚焦态只加 .on，不写 textContent
        focusBtn.title = '回到全部显示（失焦），也可双击空白';
        focusBtn.setAttribute('aria-label', '取消聚焦');
        focusBtn.dataset.tip = '取消聚焦\n\n回到全部显示（失焦），也可双击空白';
        focusBtn.dataset.gmode = 'network';
      } else if (selectedId) {
        focusBtn.disabled = false;
        focusBtn.classList.remove('on');
        focusBtn.title = '展开该人物的直接关系网，也可双击人物';
        focusBtn.setAttribute('aria-label', '聚焦关系网');
        focusBtn.dataset.tip = '聚焦关系网\n\n展开该人物的直接关系网，也可双击人物';
        focusBtn.dataset.gmode = 'related';
      } else {
        focusBtn.disabled = !centerId;
        focusBtn.classList.remove('on');
        focusBtn.title = centerId ? '聚焦下方关系表当前人物，也可双击人物' : '先选中一个人物';
        focusBtn.setAttribute('aria-label', '聚焦');
        focusBtn.dataset.tip = '聚焦\n\n' + focusBtn.title;
        focusBtn.dataset.gmode = 'none';
      }
    };
    const renderState = () => {
      const near = new Set();
      if (focusId) {
        near.add(focusId);
        for (const ed of edgeEls) {
          if (ed.dataset.a === focusId) near.add(ed.dataset.b);
          if (ed.dataset.b === focusId) near.add(ed.dataset.a);
        }
      }
      const keepEdge = (a, b) => {
        if (focusId) return near.has(a) && near.has(b);
        if (selectedId) return a === selectedId || b === selectedId;
        return true;
      };
      nodeEls.forEach((el) => {
        const on = el.dataset.id || '';
        el.classList.toggle('is-selected', !!selectedId && on === selectedId);
        el.classList.toggle('is-focus', !!focusId && on === focusId);
        el.classList.toggle('is-dim', !!focusId && !near.has(on));
      });
      edgeEls.forEach((el) => {
        el.classList.toggle('is-dim', !keepEdge(el.dataset.a || '', el.dataset.b || ''));
      });
      labelEls.forEach((el) => {
        el.classList.toggle('is-dim', !keepEdge(el.dataset.a || '', el.dataset.b || ''));
      });
      updateFocusBtn();
    };
    const selectNode = (id) => {
      selectedId = id || null;
      renderState();
    };
    const applyFocus = (id) => {
      if (id && id === focusId) focusId = null;
      else focusId = id || null;
      if (focusId) selectedId = focusId;
      renderState();
    };
    const clearAll = () => {
      focusId = null;
      selectedId = null;
      renderState();
    };
    const initFocus = svg.dataset.centerId || '';
    if (initFocus) applyFocus(initFocus);
    svg.addEventListener('click', (ev) => {
      const node = ev.target && ev.target.closest ? ev.target.closest('.cg-node') : null;
      if (!node) return;
      ev.stopPropagation();
      const id = node.dataset.id || '';
      if (focusId && focusId !== id) focusId = null;
      selectNode(id);
    });
    svg.addEventListener('dblclick', (ev) => {
      const node = ev.target && ev.target.closest ? ev.target.closest('.cg-node') : null;
      if (!node) return;
      ev.preventDefault();
      ev.stopPropagation();
      // CHG-013 T-002：势力图模式（data-facdrill）下双击节点＝向宿主发钻取事件并关窗；人物图行为不变
      const viewer = body.querySelector('.graph-viewer[data-facdrill]');
      if (viewer) {
        let nm = '';
        try {
          const pairs = JSON.parse(viewer.dataset.facmap || '[]');
          nm = (pairs.find((pr) => pr[0] === node.dataset.id) || [])[1] || '';
        } catch (e) {}
        emit('facdrill', { name: nm });
        answer(1);
        return;
      }
      applyFocus(node.dataset.id || '');
    });
    if (focusBtn) focusBtn.addEventListener('click', (ev) => {
      ev.preventDefault();
      ev.stopPropagation();
      if (focusId) clearAll();
      else if (selectedId) applyFocus(selectedId);
      else if (svg.dataset.centerId) applyFocus(svg.dataset.centerId);
    });
    stage.addEventListener('dblclick', (ev) => {
      if (ev.target && ev.target.closest && ev.target.closest('.cg-node')) return;
      ev.preventDefault();
      clearAll();
    });
    const resetBtn = body.querySelector('[data-greset]');
    if (resetBtn) resetBtn.addEventListener('click', (ev) => {
      ev.preventDefault();
      ev.stopPropagation();
      try { localStorage.removeItem(posKey); } catch (e) {}
      const variant = stage.dataset.gvariant || 'main';
      const srcEl = body.querySelector('.g-src[data-gsrc="' + (variant === 'all' ? 'mermaid_all' : 'mermaid') + '"]');
      if (srcEl && srcEl.innerHTML.trim()) stage.innerHTML = srcEl.innerHTML;
      mount();
    });
    if (mounted) {
      setSize(zoom);
    } else {
      mounted = true;
      setTimeout(fit, 30);
    }
    };
    mount();
    const glayerBtn = body.querySelector('#glayer_btn');
    if (glayerBtn && !glayerBtn.disabled) {
      let showAll = false;
      glayerBtn.addEventListener('click', (ev) => {
        ev.preventDefault();
        ev.stopPropagation();
        const old = body.querySelector('#g_stage');
        if (!old) return;
        // QCK-303：整体换节点会把滚动清零视角跳回左上角，先记下切换前的视角
        const sl = old.scrollLeft, st = old.scrollTop;
        showAll = !showAll;
        const ns = document.createElement('div');
        ns.className = old.className;
        ns.id = 'g_stage';
        ns.dataset.gvariant = showAll ? 'all' : 'main'; // CHG-021: 切层后新 stage 记下变体，mount 重跑自动重应用保存位置
        const srcEl = body.querySelector('.g-src[data-gsrc="' + (showAll ? 'mermaid_all' : 'mermaid') + '"]');
        const nextHtml = srcEl && srcEl.innerHTML.trim() ? srcEl.innerHTML : old.innerHTML;
        ns.innerHTML = nextHtml;
        old.replaceWith(ns);
        glayerBtn.setAttribute('aria-pressed', showAll ? 'true' : 'false');
        glayerBtn.classList.toggle('on', showAll);
        glayerBtn.title = showAll ? '当前含第二/第三关系（虚线），点一下切回只显示第一关系' : '打开后同时画第二/第三关系（虚线）';
        const glabel = showAll ? '只看第一关系' : '显示第二关系'; // QCK-308: 图标恒定 ICONS.graph，两态只换提示与 .on，不写 textContent
        glayerBtn.setAttribute('aria-label', glabel);
        glayerBtn.dataset.tip = glabel + '\n\n' + glayerBtn.title;
        mount();
        ns.scrollLeft = sl; // QCK-303：新 stage 回写视角（超范围浏览器自动夹取）
        ns.scrollTop = st;
      });
    }
  } else if (key === 'prompt_edit') {
    const ta = body.querySelector('#prompt_edit');
    const bar = body.querySelector('#ph_bar');
    const status = body.querySelector('#ph_status');
    const err = body.querySelector('#prompt_err');
    const req = ((ta && ta.dataset.placeholders) || '').split(',').filter(Boolean);
    const chips = bar ? [...bar.querySelectorAll('.ph-chip')] : [];
    const primaryBtn = () => document.querySelector('#dlg-btns .btn-primary, #dlg-btns .ibtn-primary');
    const sync = () => {
      const txt = (ta && ta.value) || '';
      const toks = [...txt.matchAll(/\{\{([A-Za-z0-9_-]+)\}\}/g)].map((m) => m[1]);
      const missing = req.filter((x) => !toks.includes(x));
      const unknown = [...new Set(toks.filter((x) => !req.includes(x)))];
      const stripped = txt.replace(/\{\{[A-Za-z0-9_-]+\}\}/g, '');
      const badBraces = stripped.includes('{{') || stripped.includes('}}');
      const onlyMissing = missing.length > 0;
      chips.forEach((b) => {
        const name = b.dataset.ph || '';
        const miss = missing.includes(name);
        const present = !miss && toks.includes(name);
        b.classList.toggle('is-missing', miss);
        b.classList.toggle('is-present', present);
        b.hidden = onlyMissing && !miss;
        const desc = b.dataset.desc || '程序插入的固定内容';
        b.title = (miss ? '点击插入 ' : '已插入 ') + '{{' + name + '}}：' + desc;
      });
      const bad = unknown.length > 0 || badBraces;
      if (status) {
        status.classList.toggle('done', !missing.length && !bad);
        status.classList.toggle('bad', bad);
        if (missing.length) {
          status.textContent = `还缺 ${missing.length} 个必需占位符（共 ${req.length} 个）：点橙色标签插入，插入后自动隐藏`;
        } else if (bad) {
          status.textContent = '占位符有误，修正后才能保存';
        } else {
          status.textContent = `必需占位符已全部插入（共 ${req.length} 个），可以保存`;
        }
      }
      if (err) {
        const bits = [];
        if (unknown.length) bits.push('存在未定义占位符：' + unknown.map((x) => '{{' + x + '}}').join('、'));
        if (badBraces) bits.push('存在未闭合的 {{ 或多余的 }}');
        err.textContent = bits.join('；');
      }
      const pb = primaryBtn();
      if (pb) pb.disabled = missing.length > 0 || bad;
    };
    chips.forEach((b) => b.addEventListener('click', (ev) => {
      ev.preventDefault();
      ev.stopPropagation();
      if (!ta) return;
      if (!b.classList.contains('is-missing')) return;
      const tok = '{{' + (b.dataset.ph || '') + '}}';
      if (window.sbEditorInsertText && window.sbEditorInsertText(ta, tok)) {
        sync();
        return;
      }
      const s0 = ta.selectionStart == null ? ta.value.length : ta.selectionStart;
      const e0 = ta.selectionEnd == null ? s0 : ta.selectionEnd;
      ta.value = ta.value.slice(0, s0) + tok + ta.value.slice(e0);
      const pos = s0 + tok.length;
      ta.focus();
      ta.selectionStart = pos;
      ta.selectionEnd = pos;
      sync();
      if (ta.selectionStart === ta.value.length && ta.selectionEnd === ta.value.length) {
        ta.scrollTop = ta.scrollHeight;
      }
    }));
    if (ta) ta.addEventListener('input', sync);
    sync();
    // CHG-022 注入预览（脱敏示例数据，编辑器内只读面板；弹框单实例不能叠嵌套 modal）
    const pedit = body.querySelector('.prompt-editor');
    const ppanel = body.querySelector('[data-ppanel]');
    const pbtn = body.querySelector('[data-ppreview]');
    if (pbtn) pbtn.addEventListener('click', async () => {
      const id = (pedit && pedit.dataset.pid) || '';
      const pv = await call('novel_prompt_preview', { id });
      if (!pv || !pv.ok) { emit('toast', { msg: (pv && pv.msg) || '注入预览失败', ok: false }); return; }
      const pt = body.querySelector('#pp_title');
      const pb = body.querySelector('#pp_body');
      if (pt) pt.textContent = '注入预览 · ' + (pv.name || id) + '（示例数据·不跑模型）';
      if (pb) pb.textContent = pv.text || '';
      if (ppanel) ppanel.classList.remove('hidden');
    });
    const pcb = body.querySelector('[data-ppclose]');
    if (pcb) pcb.addEventListener('click', () => { if (ppanel) ppanel.classList.add('hidden'); });
    // CHG-022 恢复默认：二次点击算账确认（先「当前 X 字 → 出厂默认」再执行）；覆盖不删除
    const rbtn = body.querySelector('[data-preset]');
    let rReadyAt = 0, rIcon = null;
    if (rbtn) rbtn.addEventListener('click', async () => {
      const now = Date.now();
      if (now - rReadyAt > 5000) {
        rReadyAt = now;
        if (!rIcon) rIcon = { html: rbtn.innerHTML, title: rbtn.title };
        const n = ((ta && ta.value) || '').length;
        rbtn.classList.add('ibtn-danger');
        rbtn.innerHTML = '确认覆盖：当前 ' + n + ' 字 → 出厂默认';
        rbtn.title = '再点一次用出厂默认覆盖当前编辑（5 秒内有效）';
        return;
      }
      rReadyAt = 0;
      rbtn.classList.remove('ibtn-danger');
      if (rIcon) { rbtn.innerHTML = rIcon.html; rbtn.title = rIcon.title; }
      const path = (pedit && pedit.dataset.ppath) || '';
      const rs = await call('novel_prompt_reset', { path });
      if (!rs || !rs.ok) { emit('toast', { msg: (rs && rs.msg) || '恢复默认失败', ok: false }); return; }
      const rd = await call('novel_prompt_read', { path });
      if (rd && rd.ok && ta) { ta.value = rd.text || ''; sync(); }
      emit('toast', { msg: rs.msg || '已恢复默认并重读', ok: true });
    });
  } else if (key === 'novel_snaps') {
    const nb = body.querySelector('#snap-new');
    if (nb) nb.addEventListener('click', () => ctx.answer({ act: 'new' }));
    body.querySelectorAll('[data-snapback]').forEach((b) => b.addEventListener('click', () => ctx.answer({ act: 'back', ts: b.dataset.snapback })));
    body.querySelectorAll('[data-snapdel]').forEach((b) => b.addEventListener('click', () => ctx.answer({ act: 'del', ts: b.dataset.snapdel })));
  } else if (key === 'cast_snaps') {
    body.querySelectorAll('[data-csback]').forEach((b) => b.addEventListener('click', () => ctx.answer({ act: 'back', ts: b.dataset.csback })));
    body.querySelectorAll('[data-csdel]').forEach((b) => b.addEventListener('click', () => ctx.answer({ act: 'del', ts: b.dataset.csdel })));
  } else if (key === 'cast_fsnap') {
    const nb = body.querySelector('[data-cfnew]');
    if (nb) nb.addEventListener('click', () => ctx.answer({ act: 'new' }));
    body.querySelectorAll('[data-cfsback]').forEach((b) => b.addEventListener('click', () => ctx.answer({ act: 'back', ts: b.dataset.cfsback })));
    body.querySelectorAll('[data-cfsdel]').forEach((b) => b.addEventListener('click', () => ctx.answer({ act: 'del', ts: b.dataset.cfsdel })));
  } else if (key === 'cast_isnap') {
    const nb = body.querySelector('[data-cinew]');
    if (nb) nb.addEventListener('click', () => ctx.answer({ act: 'new' }));
    body.querySelectorAll('[data-cisback]').forEach((b) => b.addEventListener('click', () => ctx.answer({ act: 'back', ts: b.dataset.cisback })));
    body.querySelectorAll('[data-cidel]').forEach((b) => b.addEventListener('click', () => ctx.answer({ act: 'del', ts: b.dataset.cidel })));
  } else if (key === 'novel_archives') {
    body.querySelectorAll('[data-arcrestore]').forEach((b) => b.addEventListener('click', () => ctx.answer({ act: 'restore', id: b.dataset.arcrestore, name: b.dataset.arcname || '' })));
  } else if (key === 'remote_model') {
    const providerInput = body.querySelector('#rm_provider');
    const providerDd = body.querySelector('#rm_provider_dd');
    const providerBtn = body.querySelector('#rm_provider_btn');
    const providerMenu = body.querySelector('#rm_provider_menu');
    const baseInp = body.querySelector('#rm_base_url');
    const keyInp = body.querySelector('#rm_api_key');
    const modelInput = body.querySelector('#rm_model');
    const modelDd = body.querySelector('#rm_model_dd');
    const modelBtn = body.querySelector('#rm_model_btn');
    const modelVal = body.querySelector('#rm_model_val');
    const modelMenu = body.querySelector('#rm_model_menu');
    const note = body.querySelector('#rm_fetch_note');
    const ctxInput = body.querySelector('#rm_ctx');
    const ctxRange = body.querySelector('#rm_ctx_range');
    const ctxVal = body.querySelector('#rm_ctx_val');
    const ctxTicks = body.querySelector('#rm_ctx_ticks');
    const testBtn = body.querySelector('#rm_test');
    const testNote = body.querySelector('#rm_test_note');
    const modelManual = body.querySelector('#rm_model_manual');
    const primaryBtn = () => document.querySelector('#dlg-btns .btn-primary, #dlg-btns .ibtn-primary');
    const setTestState = (ok, text) => {
      if (primaryBtn()) primaryBtn().disabled = !ok;
      if (!testNote) return;
      if (text) testNote.textContent = text;
      testNote.classList.remove('ok', 'bad');
      if (ok === true) testNote.classList.add('ok');
      if (ok === false) testNote.classList.add('bad');
    };
    const invalidateTest = () => setTestState(false, '内容已变更，请重新测试连接，通过后才能点确定');
    setTestState(false, '先测试连接，通过后才能点确定');
    const setNote = (text, ok) => {
      if (!note) return;
      note.textContent = text;
      note.classList.remove('ok', 'bad');
      if (ok === true) note.classList.add('ok');
      if (ok === false) note.classList.add('bad');
    };
    let fetchSeq = 0;
    let modelsLoaded = false;
    let ctxOptions = [];
    let providerCtxOptions = [];
    let providerCtxDefault = 128000;
    const normalizeCtx = (list) => [...new Set((list || []).map(Number).filter((n) => n > 0))].sort((a, b) => a - b);
    const parseCtxOpts = (text) => normalizeCtx(String(text || '').split(',').map((x) => Number(x.trim())));
    const setCtxIndex = (idx) => {
      if (!ctxOptions.length) return;
      const i = Math.max(0, Math.min(ctxOptions.length - 1, Number(idx) || 0));
      if (ctxRange) ctxRange.value = String(i);
      const v = ctxOptions[i];
      if (ctxInput) ctxInput.value = String(v);
      if (ctxVal) ctxVal.textContent = fmtCtx(v);
    };
    const paintCtx = () => {
      if (ctxTicks) ctxTicks.innerHTML = ctxOptions.map((v) => `<span>${escHtml(fmtCtx(v))}</span>`).join('');
      if (ctxRange) {
        ctxRange.min = '0';
        ctxRange.max = String(Math.max(0, ctxOptions.length - 1));
      }
    };
    const setCtxOptions = (opts, defaultVal) => {
      ctxOptions = normalizeCtx(opts);
      if (!ctxOptions.length) ctxOptions = [32000, 64000, 128000, 200000, 400000, 1000000];
      paintCtx();
      const def = Number(defaultVal) || 0;
      let idx = ctxOptions.findIndex((v) => v === def);
      if (idx < 0 && def > 0) idx = ctxOptions.findIndex((v) => v >= def);
      if (idx < 0) idx = ctxOptions.length - 1;
      setCtxIndex(idx);
    };
    const applyProviderCtx = () => setCtxOptions(providerCtxOptions, providerCtxDefault);
    const applyModelCtx = (modelCtx) => {
      const n = Number(modelCtx) || 0;
      if (!(n > 0) || !ctxOptions.length) return;
      let best = 0;
      let bestDiff = Infinity;
      ctxOptions.forEach((v, i) => {
        const d = Math.abs(v - n);
        if (d < bestDiff) { bestDiff = d; best = i; }
      });
      if (bestDiff <= Math.max(1024, n * 0.08)) {
        setCtxIndex(best);
        return;
      }
      ctxOptions = normalizeCtx([...ctxOptions, n]);
      paintCtx();
      setCtxIndex(ctxOptions.indexOf(n));
    };
    const closeMenus = () => {
      if (providerDd) providerDd.classList.remove('open');
      if (modelDd) modelDd.classList.remove('open');
    };
    const resetModels = (msg) => {
      fetchSeq++;
      modelsLoaded = false;
      if (modelInput) modelInput.value = '';
      if (modelVal) modelVal.textContent = msg || '点这里自动获取并选择模型';
      if (modelMenu) modelMenu.innerHTML = '';
      if (modelDd) modelDd.classList.remove('open');
      applyProviderCtx();
    };
    const selectModel = (id, label, modelCtx) => {
      if (modelInput) modelInput.value = id;
      if (modelVal) modelVal.textContent = label || id;
      if (modelDd) modelDd.classList.remove('open');
      if (modelCtx && Number(modelCtx) > 0) applyModelCtx(modelCtx);
      invalidateTest();
      setNote('已选择模型：' + id, true);
    };
    const bindModelOptions = () => {
      if (!modelMenu) return;
      modelMenu.querySelectorAll('.rm-dd-opt').forEach((b) => b.addEventListener('click', (ev) => {
        ev.stopPropagation();
        selectModel(b.dataset.id || '', b.textContent || '', b.dataset.ctx || '');
      }));
    };
    const fetchModels = async () => {
      const seq = ++fetchSeq;
      const provider = providerInput ? providerInput.value : '';
      const base_url = (baseInp && baseInp.value ? baseInp.value : '').trim();
      const api_key = keyInp ? keyInp.value : '';
      setNote('正在从厂商获取当前可用模型列表…');
      if (modelMenu) modelMenu.innerHTML = '<div class="rm-dd-empty">正在从厂商获取当前可用模型列表…</div>';
      try {
        const r = await window.__TAURI__.core.invoke('cmd_bg', { name: 'remote_fetch_models', p: { provider, base_url, api_key } });
        if (seq !== fetchSeq) return;
        if (!r || !r.ok) {
          const msg = (r && r.msg) || '未知错误';
          if (modelMenu) modelMenu.innerHTML = `<div class="rm-dd-empty bad">获取失败：${escHtml(msg)}<br><span class="muted">检查 API Key / 接口地址后再点一次重试；也可在下方手动填写模型 ID</span></div>`;
          setNote('获取失败：' + msg + '（可在下方手动填写模型 ID）', false);
          modelsLoaded = false;
          return;
        }
        const list = r.models || [];
        if (!list.length) {
          if (modelMenu) modelMenu.innerHTML = '<div class="rm-dd-empty bad">厂商没有返回可用模型；可在下方手动填写模型 ID</div>';
          setNote('厂商没有返回可用模型，可手动填写模型 ID', false);
          modelsLoaded = false;
          return;
        }
        modelsLoaded = true;
        if (modelMenu) {
          modelMenu.innerHTML = list.map((m) => {
            const id = String(m.id || '');
            const label = String(m.label || id);
            const text = label !== id ? label + ' — ' + id : id;
            const ctx = Number(m.ctx) > 0 ? ` data-ctx="${escHtml(String(m.ctx))}"` : '';
            return `<button type="button" class="rm-dd-opt" data-id="${escHtml(id)}"${ctx}><span>${escHtml(text)}</span></button>`;
          }).join('');
          bindModelOptions();
        }
        if (r.fallback) setNote(r.msg || `实时获取失败，先显示内置常用模型（${list.length} 个）`, false);
        else if (r.builtin) setNote(r.msg || `已显示内置常用模型（${list.length} 个）`);
        else setNote(r.msg || `已获取 ${list.length} 个可用模型，请在上方下拉选择`, true);
      } catch (e) {
        if (seq !== fetchSeq) return;
        const msg = (e && e.message) || String(e);
        if (modelMenu) modelMenu.innerHTML = `<div class="rm-dd-empty bad">获取失败：${escHtml(msg)}<br><span class="muted">检查 API Key / 接口地址后再点一次重试；也可在下方手动填写模型 ID</span></div>`;
        setNote('获取失败：' + msg + '（可在下方手动填写模型 ID）', false);
        modelsLoaded = false;
      }
    };
    if (providerMenu) {
      providerMenu.querySelectorAll('.rm-dd-opt').forEach((opt) => opt.addEventListener('click', (ev) => {
        ev.stopPropagation();
        if (providerInput) providerInput.value = opt.dataset.id || '';
        if (providerBtn) {
          const val = providerBtn.querySelector('.rm-dd-val');
          if (val) val.innerHTML = opt.innerHTML;
        }
        if (providerDd) providerDd.classList.remove('open');
        if (baseInp) baseInp.value = opt.dataset.base || '';
        providerCtxOptions = parseCtxOpts(opt.dataset.ctxOptions);
        providerCtxDefault = Number(opt.dataset.ctxDefault || 128000);
        if (providerMenu) providerMenu.querySelectorAll('.rm-dd-opt').forEach((x) => x.classList.toggle('on', x === opt));
        resetModels();
        invalidateTest();
        setNote('已填入厂商默认接口地址和上下文长度，可直接修改；点开模型下拉会自动获取可用模型');
      }));
    }
    if (providerBtn && providerDd) {
      providerBtn.addEventListener('click', (ev) => {
        ev.stopPropagation();
        if (modelDd) modelDd.classList.remove('open');
        providerDd.classList.toggle('open');
      });
    }
    if (baseInp) {
      baseInp.addEventListener('change', () => {
        resetModels();
        invalidateTest();
        setNote('接口地址已修改；点开模型下拉会按新地址自动获取');
      });
      baseInp.addEventListener('input', invalidateTest);
    }
    if (keyInp) {
      keyInp.addEventListener('input', () => {
        resetModels();
        invalidateTest();
        setNote('API Key 已修改；点开模型下拉会自动获取可用模型');
      });
    }
    if (ctxRange) ctxRange.addEventListener('input', () => setCtxIndex(Number(ctxRange.value)));
    if (modelManual) modelManual.addEventListener('input', invalidateTest);
    if (testBtn) {
      testBtn.addEventListener('click', async (ev) => {
        ev.stopPropagation();
        const provider = providerInput ? providerInput.value : '';
        const modelId = ((modelInput && modelInput.value) || (modelManual && modelManual.value) || '').trim();
        const base_url = (baseInp && baseInp.value ? baseInp.value : '').trim();
        const api_key = keyInp ? keyInp.value : '';
        if (!modelId) {
          setTestState(false, '请先选择或填写模型 ID 再测试');
          return;
        }
        testBtn.disabled = true;
        setTestState(null, '正在测试连接…');
        try {
          const r = await window.__TAURI__.core.invoke('cmd_bg', { name: 'remote_test_draft', p: { provider, model: modelId, base_url, api_key } });
          if (r && r.ok) setTestState(true, r.msg || '连接成功');
          else setTestState(false, (r && r.msg) || '连接失败');
        } catch (e) {
          setTestState(false, '测试失败：' + ((e && e.message) || e));
        } finally {
          testBtn.disabled = false;
        }
      });
    }
    const initProvOpt = providerMenu && providerMenu.querySelector('.rm-dd-opt.on');
    if (initProvOpt) {
      providerCtxOptions = parseCtxOpts(initProvOpt.dataset.ctxOptions);
      providerCtxDefault = Number(initProvOpt.dataset.ctxDefault || 128000);
      applyProviderCtx();
    }
    if (modelBtn && modelDd) {
      modelBtn.addEventListener('click', async (ev) => {
        ev.stopPropagation();
        if (providerDd) providerDd.classList.remove('open');
        if (modelDd.classList.contains('open')) {
          modelDd.classList.remove('open');
          return;
        }
        modelDd.classList.add('open');
        if (!modelsLoaded) await fetchModels();
      });
    }
    if (modelMenu) {
      modelMenu.addEventListener('click', (ev) => {
        if (ev.target && ev.target.closest && ev.target.closest('.rm-dd-empty')) {
          ev.stopPropagation();
          fetchModels();
        }
      });
    }
    body.addEventListener('click', (ev) => {
      if (!ev.target || !ev.target.closest || !ev.target.closest('.rm-dd')) closeMenus();
    });
  } else if (key === 'remote_key_edit') {
    const root = body.querySelector('#rk_root');
    const keyInp = body.querySelector('#rk_key');
    const testBtn = body.querySelector('#rk_test');
    const note = body.querySelector('#rk_note');
    const primaryBtn = () => document.querySelector('#dlg-btns .btn-primary, #dlg-btns .ibtn-primary');
    const setTestState = (ok, text) => {
      if (primaryBtn()) primaryBtn().disabled = !ok;
      if (!note) return;
      if (text) note.textContent = text;
      note.classList.remove('ok', 'bad');
      if (ok === true) note.classList.add('ok');
      if (ok === false) note.classList.add('bad');
    };
    setTestState(false, '只查看可直接关闭；修改后先测试连接，通过后才能点确定');
    if (keyInp) keyInp.addEventListener('input', () => setTestState(false, 'API Key 已变更，请重新测试连接'));
    if (testBtn) {
      testBtn.addEventListener('click', async (ev) => {
        ev.stopPropagation();
        const api_key = ((keyInp && keyInp.value) || '').trim();
        if (!api_key) {
          setTestState(false, '请先输入新的 API Key');
          return;
        }
        testBtn.disabled = true;
        setTestState(null, '正在测试连接…');
        try {
          const r = await window.__TAURI__.core.invoke('cmd_bg', { name: 'remote_test_draft', p: {
            provider: (root && root.dataset.provider) || '',
            model: (root && root.dataset.model) || '',
            base_url: (root && root.dataset.base) || '',
            api_key,
          } });
          if (r && r.ok) setTestState(true, r.msg || '连接成功');
          else setTestState(false, (r && r.msg) || '连接失败');
        } catch (e) {
          setTestState(false, '测试失败：' + ((e && e.message) || e));
        } finally {
          testBtn.disabled = false;
        }
      });
    }
  } else if (key === 'outline_form') {
    const paint = () => outlineFormPaint(body);
    body.addEventListener('input', paint);
    body.addEventListener('change', paint);
    body.addEventListener('click', (ev) => {
      const t = ev.target;
      if (!t || !t.closest) return;
      if (t.closest('#of-add')) {
        const box = body.querySelector('#of-vols');
        if (box) {
          box.insertAdjacentHTML('beforeend', '<div class="of-vol"><div class="of-range">第 <span class="of-start"></span>–<input class="of-end" type="number" min="1" placeholder="自动"> 章</div><input class="of-content" placeholder="这一卷干什么"><button type="button" class="ibtn ibtn-sm ibtn-danger of-del" title="删这一卷">×</button></div>');
          paint();
        }
      } else if (t.closest('.of-del')) {
        const row = t.closest('.of-vol');
        const all = body.querySelectorAll('.of-vol');
        if (row && all.length > 1) row.remove();
        else if (row) {
          const c = row.querySelector('.of-content');
          if (c) c.value = '';
          const e = row.querySelector('.of-end');
          if (e) e.value = '';
        }
        paint();
      }
    });
    setTimeout(paint, 30);
  } else if (key === 'mf_deps') {
    const rows = [...body.querySelectorAll('[data-dep]')];
    if (rows.length) {
      const syncAll = () => {
        rows.forEach((el) => {
          const cb = body.querySelector('#mf_' + el.dataset.dep);
          if (cb) el.hidden = !cb.checked;
        });
      };
      const fit = () => {
        // 量弹框外壳高度要拿滚动容器 #dlg-body 比：document.body 是 100vh 的 flex 容器，
        // 与 window.innerHeight 差值恒≈0，dialog_fit 会漏算标题栏和按钮栏，弹框底部被顶出屏幕。
        const chrome = window.innerHeight - body.clientHeight;
        call('dialog_fit', { h: body.scrollHeight + chrome + 24 }).catch(() => {});
      };
      rows.forEach((el) => {
        const cb = body.querySelector('#mf_' + el.dataset.dep);
        if (!cb) return;
        cb.addEventListener('change', () => {
          syncAll();
          fit();
        });
      });
      syncAll();
      setTimeout(fit, 60);
    }
  } else if (key === 'power_dims') {
    // CHG-032 REQ-007/008：确认弹窗「＋加一行」与行内针对选择器（弹框页不能嵌 modal，做行下展开面板）
    let cast = { chars: [], factions: [] };
    try {
      const iso = body.querySelector('#pdim_cast');
      if (iso) cast = JSON.parse(iso.textContent || '{}') || {};
    } catch (e) { cast = { chars: [], factions: [] }; }
    if (!Array.isArray(cast.chars)) cast.chars = [];
    if (!Array.isArray(cast.factions)) cast.factions = [];
    const syncTg = (tr) => {
      const txt = tr.querySelector('.pdim-tg-txt');
      const tg = pdkTargets(tr);
      if (txt) txt.textContent = tg.length ? tg.map((x) => String(x.name || '')).join('、') : '全书';
    };
    const openPanel = (tr) => {
      const nxt = tr.nextElementSibling;
      if (nxt && nxt.classList.contains('pdim-tg-panel')) { nxt.remove(); return; }
      body.querySelectorAll('.pdim-tg-panel').forEach((x) => x.remove());
      const sel = new Set();
      pdkTargets(tr).forEach((x) => sel.add(String(x.kind || '') + ':' + String(x.name || '')));
      const grp = (kind, list) => list.length
        ? `<div class="pdim-pick-sect"><div class="pdim-pick-title">${kind === 'char' ? '人物' : '势力'}</div><div class="pdim-pick-list">${list.map((n) => `<label class="qa-opt"><input type="checkbox" data-ptk="${kind}" value="${escHtml(n)}"${sel.has(kind + ':' + n) ? ' checked' : ''}> ${escHtml(n)}</label>`).join('')}</div></div>`
        : '';
      const panel = document.createElement('tr');
      panel.className = 'pdim-tg-panel';
      const cell = document.createElement('td');
      cell.colSpan = 10;
      cell.innerHTML = `<div class="pdim-pick-wrap">${grp('char', cast.chars)}${grp('faction', cast.factions)}<div class="muted small">一个都不勾＝全书评定（留空＝全书，与旧行为一致）</div></div>`;
      panel.appendChild(cell);
      tr.after(panel);
      cell.addEventListener('change', () => {
        const out = [];
        cell.querySelectorAll('input[data-ptk]:checked').forEach((el) => out.push({ kind: el.dataset.ptk, name: String(el.value || '') }));
        tr.dataset.ptargets = JSON.stringify(out);
        syncTg(tr);
      });
    };
    body.addEventListener('click', (ev) => {
      const b = ev.target && ev.target.closest && ev.target.closest('[data-ptedit]');
      if (!b) return;
      ev.preventDefault();
      const tr = b.closest('tr[data-pdim-row]');
      if (tr) openPanel(tr);
    });
    body.addEventListener('click', (ev) => {
      const b = ev.target && ev.target.closest && ev.target.closest('[data-pdim-del]');
      if (!b) return;
      ev.preventDefault();
      const tr = b.closest('tr[data-pdim-row]');
      if (!tr) return;
      const nxt = tr.nextElementSibling; // QCK-327：删行连带其下展开的针对面板
      if (nxt && nxt.classList.contains('pdim-tg-panel')) nxt.remove();
      tr.remove();
    });
    const add = body.querySelector('#pdim_add');
    if (add) add.addEventListener('click', () => {
      const tb = body.querySelector('#pdim_tbl tbody');
      if (!tb) return;
      const trs = [...tb.querySelectorAll('tr[data-pdim-row]')];
      if (!trs.length) return;
      let max = 0;
      trs.forEach((tr) => { const m = /^D(\d+)$/.exec(tr.dataset.pdid || ''); if (m) max = Math.max(max, Number(m[1])); });
      let n = max + 1;
      while (trs.some((tr) => tr.dataset.pdid === 'D' + n)) n += 1;
      const id = 'D' + n;
      const c = trs[0].cloneNode(true);
      c.dataset.pdid = id;
      c.dataset.ptargets = '[]';
      c.querySelectorAll('input').forEach((el) => { if (el.type === 'checkbox') el.checked = false; else el.value = ''; });
      const pid = c.querySelector('.pdim-id');
      if (pid) pid.textContent = id;
      syncTg(c);
      tb.querySelectorAll('.pdim-tg-panel').forEach((x) => x.remove());
      tb.appendChild(c);
    });
  }
}

function pdkTargets(tr) {
  let tg = [];
  try { tg = JSON.parse(tr.dataset.ptargets || '[]'); } catch (e) { tg = []; }
  return Array.isArray(tg) ? tg.filter((x) => x && (x.kind === 'char' || x.kind === 'faction') && String(x.name || '').trim()) : [];
}

async function answer(value) {
  await call('dialog_answer', { id, value: value === undefined ? null : value });
}

async function boot() {
  // QCK-318：boot 第一条语句即向 Rust 报握手（dialog_loaded 收到才 place/show/present/focus 并拆旧窗），
  // 必须先于 dialog_get——即使取内容失败/挂起，骨架＋自绘关闭按钮也已可见可关，不再「只能 dock 右键关」。
  call('dialog_loaded', { id }).catch(() => {});
  // 自绘标题栏：拖动窗口 / 关闭
  const bar = $('dlg-titlebar');
  if (bar) bar.addEventListener('mousedown', (ev) => {
    if (ev.button !== 0) return;
    if (ev.target && ev.target.closest && ev.target.closest('button')) return;
    call('dialog_drag').catch(() => {});
  });
  const closeBtn = $('dlg-close');
  if (closeBtn) closeBtn.addEventListener('click', () => answer(null));
  document.querySelectorAll('[data-resize]').forEach((el) => {
    el.addEventListener('mousedown', (ev) => {
      if (ev.button !== 0) return;
      ev.preventDefault();
      ev.stopPropagation();
      call('dialog_resize', { dir: el.dataset.resize }).catch(() => {});
    });
  });
  const r = await call('dialog_get', { id });
  if (!r || !r.ok) return;
  const d = r.data || {};
  document.documentElement.dataset.theme = d.theme || 'dark';
  document.documentElement.style.colorScheme = d.theme || 'dark';
  document.title = d.title || '';
  $('dlg-title').textContent = d.title || '';
  $('dlg-body').innerHTML = d.html || '';
  const draftSeed = $('dlg-body').querySelector('#draft_seed');
  const draftEdit = $('dlg-body').querySelector('#draft_edit');
  if (draftSeed && draftEdit) {
    draftEdit.value = draftSeed.textContent || '';
    draftSeed.remove();
  }
  [['style_orig', 'style_orig_seed'], ['style_opt', 'style_opt_seed']].forEach(([tid, sid]) => {
    const ta = $('dlg-body').querySelector('#' + tid);
    const seed = $('dlg-body').querySelector('#' + sid);
    if (ta && seed) {
      ta.value = seed.textContent || '';
      seed.remove();
    }
  });
  const btns = $('dlg-btns');
  const btnList = d.buttons || [];
  if (!btnList.length) btns.style.display = 'none';
  if (d.footerCheck) {
    const lb = document.createElement('label');
    lb.className = 'modal-hard bar-hard';
    const cb = document.createElement('input');
    cb.type = 'checkbox';
    cb.id = d.footerCheck.id;
    const sp = document.createElement('span');
    sp.textContent = d.footerCheck.label;
    lb.appendChild(cb);
    lb.appendChild(sp);
    btns.insertBefore(lb, btns.firstChild);
  }
  btnList.forEach((b) => {
    const el = document.createElement('button');
    if (b.iconSvg) {
      el.className = 'ibtn' + (b.cls === 'btn-primary' ? ' ibtn-primary' : b.cls === 'btn-danger' ? ' ibtn-danger' : '');
      el.innerHTML = b.iconSvg;
      el.title = b.label;
      el.setAttribute('aria-label', b.label);
    } else {
      el.className = b.cls || 'btn-ghost';
      el.textContent = b.label;
    }
    // CHG-027：支持按钮禁用态＋三件套说明（如流程节点弹框「跳到操作入口」无书上下文时）
    if (b.disabled) {
      el.disabled = true;
      const tip = b.tip || b.label;
      el.title = tip;
      el.setAttribute('aria-label', tip);
      el.setAttribute('data-tip', tip);
    }
    el.addEventListener('click', async () => {
      let val = b.value === undefined ? null : b.value;
      if (b.collectKind === 'prompt_edit') {
        const ta = $('dlg-body').querySelector('#prompt_edit');
        const err = $('dlg-body').querySelector('#prompt_err');
        const req = ((ta && ta.dataset.placeholders) || '').split(',').filter(Boolean);
        const txt = (ta && ta.value) || '';
        const toks = [...txt.matchAll(/\{\{([A-Za-z0-9_-]+)\}\}/g)].map((m) => m[1]);
        const missing = req.filter((x) => !toks.includes(x));
        const unknown = [...new Set(toks.filter((x) => !req.includes(x)))];
        if (missing.length || unknown.length) {
          const bits = [];
          if (missing.length) bits.push('缺少必需占位符：' + missing.map((x) => '{{' + x + '}}').join('、'));
          if (unknown.length) bits.push('存在未定义占位符：' + unknown.map((x) => '{{' + x + '}}').join('、'));
          if (err) err.textContent = bits.join('；') + '。补充/修正后再保存。';
          if (ta) ta.focus();
          return;
        }
      }
      if (b.collectKind) val = collect(b.collectKind);
      await answer(val);
    });
    btns.appendChild(el);
  });
  $('dlg-body').querySelectorAll('textarea').forEach((ta) => {
    ta.addEventListener('input', () => {
      if (ta.selectionStart === ta.value.length && ta.selectionEnd === ta.value.length) {
        ta.scrollTop = ta.scrollHeight;
      }
    });
  });
  const first = $('dlg-body').querySelector('input:not([type=checkbox]):not([type=radio]),textarea,select');
  if (first) setTimeout(() => first.focus(), 60);
  document.addEventListener('keydown', (ev) => {
    if (ev.key === 'Escape') {
      ev.preventDefault();
      const bs = btns.querySelectorAll('button');
      if (bs.length) bs[0].click();
      else answer(null);
    } else if (ev.key === 'Enter' && ev.target && ev.target.tagName === 'INPUT' && ev.target.type !== 'checkbox' && ev.target.type !== 'radio') {
      ev.preventDefault();
      const bs = btns.querySelectorAll('button');
      if (bs.length) bs[bs.length - 1].click();
    }
  });
  if (d.script) {
    try {
      runBuiltin(d.script, {
        body: $('dlg-body'),
        call,
        emit: async (action, payload) => { await call('dialog_emit', { id, action, payload: payload || {} }); },
        answer,
      });
    } catch (e) {
      console.error('dialog script error', e);
    }
  }
}
boot();
