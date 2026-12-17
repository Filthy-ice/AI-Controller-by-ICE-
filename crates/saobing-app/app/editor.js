// 通用编辑能力：撤销/重做、剪切/复制/粘贴、全选与右键菜单，供主界面与弹框共用。
(function () {
  if (window.__sbEditorReady) return;
  window.__sbEditorReady = true;
  const MAX_HISTORY = 200;
  const states = new WeakMap();
  let menu = null;
  let menuTarget = null;

  function isEditable(el) {
    if (!el || !el.tagName) return false;
    if (el.tagName === 'TEXTAREA') return !el.disabled && !el.readOnly;
    if (el.tagName === 'INPUT') {
      const t = (el.type || 'text').toLowerCase();
      if (['checkbox', 'radio', 'file', 'range', 'color', 'button', 'submit', 'reset', 'image', 'hidden'].includes(t)) return false;
      return !el.disabled && !el.readOnly;
    }
    return false;
  }

  function valueOf(el) {
    return el.value === null || el.value === undefined ? '' : String(el.value);
  }

  function snapshot(el) {
    const v = valueOf(el);
    let s = 0;
    let e = v.length;
    try {
      if (el.selectionStart !== null && el.selectionStart !== undefined) {
        s = el.selectionStart;
        e = el.selectionEnd === null || el.selectionEnd === undefined ? s : el.selectionEnd;
      }
    } catch (_) {}
    return { v, s, e };
  }

  function ensureState(el) {
    let st = states.get(el);
    if (!st) {
      st = { undo: [], redo: [], last: valueOf(el), pending: null, applying: false };
      states.set(el, st);
    }
    return st;
  }

  function applyValue(el, snap) {
    const st = ensureState(el);
    st.applying = true;
    el.value = snap.v;
    try { el.focus(); } catch (_) {}
    try { el.setSelectionRange(snap.s, snap.e); } catch (_) {}
    el.dispatchEvent(new Event('input', { bubbles: true }));
    st.applying = false;
    st.last = snap.v;
    st.pending = null;
  }

  function undo(el) {
    const st = ensureState(el);
    if (!st.undo.length) return false;
    const prev = st.undo.pop();
    st.redo.push(snapshot(el));
    applyValue(el, prev);
    return true;
  }

  function redo(el) {
    const st = ensureState(el);
    if (!st.redo.length) return false;
    const next = st.redo.pop();
    st.undo.push(snapshot(el));
    applyValue(el, next);
    return true;
  }

  function insertText(el, text) {
    if (!isEditable(el)) return false;
    const st = ensureState(el);
    const prev = snapshot(el);
    const next = prev.v.slice(0, prev.s) + text + prev.v.slice(prev.e);
    st.pending = prev;
    try { el.focus(); } catch (_) {}
    el.value = next;
    const pos = prev.s + text.length;
    try { el.setSelectionRange(pos, pos); } catch (_) {}
    el.dispatchEvent(new Event('input', { bubbles: true }));
    return true;
  }

  async function writeClipboard(text) {
    try {
      if (window.__TAURI__ && window.__TAURI__.core && window.__TAURI__.core.invoke) {
        const r = await window.__TAURI__.core.invoke('cmd', { name: 'clipboard_write', p: { text } });
        if (r && r.ok) return true;
      }
    } catch (_) {}
    try {
      if (navigator.clipboard && navigator.clipboard.writeText) {
        await navigator.clipboard.writeText(text);
        return true;
      }
    } catch (_) {}
    return false;
  }

  async function readClipboard() {
    try {
      if (window.__TAURI__ && window.__TAURI__.core && window.__TAURI__.core.invoke) {
        const r = await window.__TAURI__.core.invoke('cmd', { name: 'clipboard_read', p: {} });
        if (r && r.ok) return r.text || '';
      }
    } catch (_) {}
    try {
      if (navigator.clipboard && navigator.clipboard.readText) {
        const t = await navigator.clipboard.readText();
        if (typeof t === 'string') return t;
      }
    } catch (_) {}
    return null;
  }

  async function copySelection(el) {
    const snap = snapshot(el);
    if (snap.s === snap.e) return false;
    return writeClipboard(snap.v.slice(snap.s, snap.e));
  }

  async function cutSelection(el) {
    const snap = snapshot(el);
    if (snap.s === snap.e) return false;
    const ok = await writeClipboard(snap.v.slice(snap.s, snap.e));
    if (!ok) return false;
    if ((el.value || '') === snap.v) {
      try { el.focus(); el.setSelectionRange(snap.s, snap.e); } catch (_) {}
      insertText(el, '');
    }
    return true;
  }

  async function pasteClipboard(el) {
    const text = await readClipboard();
    if (text === null) return false;
    return insertText(el, text);
  }

  document.addEventListener('focusin', (ev) => {
    if (isEditable(ev.target)) ensureState(ev.target);
  }, true);

  document.addEventListener('beforeinput', (ev) => {
    if (!isEditable(ev.target)) return;
    const st = ensureState(ev.target);
    st.pending = snapshot(ev.target);
  }, true);

  document.addEventListener('input', (ev) => {
    const el = ev.target;
    if (!isEditable(el)) return;
    const st = ensureState(el);
    if (st.applying) {
      st.last = valueOf(el);
      st.pending = null;
      return;
    }
    const cur = valueOf(el);
    if (cur === st.last) {
      st.pending = null;
      return;
    }
    const prev = st.pending && st.pending.v === st.last ? st.pending : { v: st.last, s: cur.length, e: cur.length };
    st.undo.push(prev);
    if (st.undo.length > MAX_HISTORY) st.undo.shift();
    st.redo = [];
    st.last = cur;
    st.pending = null;
  }, true);

  document.addEventListener('keydown', (ev) => {
    if (ev.isComposing || ev.altKey) return;
    const mod = ev.ctrlKey || ev.metaKey;
    if (!mod) return;
    const el = ev.target;
    if (!isEditable(el)) return;
    const key = (ev.key || '').toLowerCase();
    if (key === 'z') {
      ev.preventDefault();
      ev.stopPropagation();
      if (ev.shiftKey) redo(el);
      else undo(el);
    } else if (key === 'y') {
      ev.preventDefault();
      ev.stopPropagation();
      redo(el);
    } else if (key === 'a') {
      ev.preventDefault();
      ev.stopPropagation();
      el.focus();
      try { el.select(); } catch (_) {}
      ensureState(el);
    } else if (key === 'c' && !ev.shiftKey) {
      const snap = snapshot(el);
      if (snap.s === snap.e) return;
      ev.preventDefault();
      ev.stopPropagation();
      copySelection(el);
    } else if (key === 'x' && !ev.shiftKey) {
      const snap = snapshot(el);
      if (snap.s === snap.e) return;
      ev.preventDefault();
      ev.stopPropagation();
      cutSelection(el);
    } else if (key === 'v' && !ev.shiftKey) {
      ev.preventDefault();
      ev.stopPropagation();
      pasteClipboard(el);
    }
  }, true);

  function hideMenu() {
    if (menu) menu.classList.add('hidden');
    menuTarget = null;
  }

  function ensureMenu() {
    if (menu) return menu;
    menu = document.createElement('div');
    menu.className = 'sel-menu ed-menu hidden';
    menu.style.position = 'fixed';
    menu.style.zIndex = '120';
    const items = [
      { act: 'undo', label: '撤销', key: 'Ctrl+Z' },
      { act: 'redo', label: '重做', key: 'Ctrl+Y' },
      { sep: true },
      { act: 'cut', label: '剪切', key: 'Ctrl+X' },
      { act: 'copy', label: '复制', key: 'Ctrl+C' },
      { act: 'paste', label: '粘贴', key: 'Ctrl+V' },
      { sep: true },
      { act: 'selectall', label: '全选', key: 'Ctrl+A' },
    ];
    menu.innerHTML = items.map((it) => it.sep
      ? '<div class="ed-sep"></div>'
      : `<button type="button" class="sel-item ed-menu-item" data-ed="${it.act}"><span>${it.label}</span><span class="ed-key">${it.key}</span></button>`
    ).join('');
    document.body.appendChild(menu);
    menu.addEventListener('mousedown', (ev) => ev.preventDefault());
    menu.addEventListener('click', (ev) => {
      const btn = ev.target && ev.target.closest ? ev.target.closest('[data-ed]') : null;
      if (!btn || btn.disabled) return;
      ev.preventDefault();
      ev.stopPropagation();
      const act = btn.dataset.ed;
      const el = menuTarget;
      hideMenu();
      if (!el) return;
      if (act === 'undo') undo(el);
      else if (act === 'redo') redo(el);
      else if (act === 'cut') cutSelection(el);
      else if (act === 'copy') copySelection(el);
      else if (act === 'paste') pasteClipboard(el);
      else if (act === 'selectall') {
        try { el.focus(); el.select(); } catch (_) {}
      }
    });
    return menu;
  }

  document.addEventListener('contextmenu', (ev) => {
    const el = ev.target;
    if (!isEditable(el)) return;
    ev.preventDefault();
    ev.stopPropagation();
    menuTarget = el;
    const m = ensureMenu();
    const st = ensureState(el);
    const snap = snapshot(el);
    const setDisabled = (act, disabled) => {
      const b = m.querySelector(`[data-ed="${act}"]`);
      if (b) b.disabled = !!disabled;
    };
    setDisabled('undo', !st.undo.length);
    setDisabled('redo', !st.redo.length);
    setDisabled('cut', snap.s === snap.e);
    setDisabled('copy', snap.s === snap.e);
    m.classList.remove('hidden');
    const w = m.offsetWidth || 190;
    const h = m.offsetHeight || 230;
    const x = Math.max(4, Math.min(ev.clientX, window.innerWidth - w - 8));
    const y = Math.max(4, Math.min(ev.clientY, window.innerHeight - h - 8));
    m.style.left = x + 'px';
    m.style.top = y + 'px';
  }, true);

  document.addEventListener('mousedown', (ev) => {
    if (menu && !menu.classList.contains('hidden') && !menu.contains(ev.target)) hideMenu();
  }, true);
  window.addEventListener('blur', hideMenu);
  window.addEventListener('resize', hideMenu);
  document.addEventListener('scroll', hideMenu, true);
  document.addEventListener('keydown', (ev) => {
    if (ev.key === 'Escape' && menu && !menu.classList.contains('hidden')) {
      ev.preventDefault();
      ev.stopPropagation();
      hideMenu();
    }
  }, true);

  window.sbEditorInsertText = insertText;
  window.sbEditorUndo = undo;
  window.sbEditorRedo = redo;
})();
