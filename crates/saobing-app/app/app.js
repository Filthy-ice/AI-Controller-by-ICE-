// Ai Controller BY ICE · 前端 v2（8 页全模块，对齐旧界面功能）
const invoke = window.__TAURI__.core.invoke;
const call = async (name, p = {}) => {
  try {
    const fn = (name.startsWith('dialog_') || name === 'window_theme_set') ? 'cmd' : 'cmd_bg';
    const r = await invoke(fn, { name, p });
    return r ?? {};
  } catch (e) {
    toast('调用失败（' + name + '）：' + (e && e.message ? e.message : e), false);
    throw e;
  }
};
window.addEventListener('unhandledrejection', (ev) => {
  const r = ev.reason;
  if (r && r.__toasted) return;
  toast('出错：' + (r && r.message ? r.message : r), false);
});

const $ = (id) => document.getElementById(id);
const esc = (s) => String(s ?? '').replace(/[&<>"]/g, (c) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;' }[c]));
const fmt = (n) => (n || n === 0 ? Number(n).toLocaleString('zh-CN') : '—');
const tsFmt = (s) => (s ? new Date(s * 1000).toLocaleString('zh-CN', { hour12: false }) : '—');
const splitList = (s) => String(s || '').split(/[、,，;；\n]+/).map((x) => x.trim()).filter(Boolean);

const NAV_ICONS = {
  service: '<svg viewBox="0 0 24 24"><rect x="3" y="4" width="18" height="7" rx="2"/><rect x="3" y="13" width="18" height="7" rx="2"/><path d="M7 7.5h.01M7 16.5h.01"/></svg>',
  novel: '<svg viewBox="0 0 24 24"><path d="M4 5.5A2.5 2.5 0 0 1 6.5 3H20v16H6.5A2.5 2.5 0 0 0 4 21.5V5.5z"/><path d="M8 7h8M8 11h8"/></svg>',
  style: '<svg viewBox="0 0 24 24"><path d="M4 20l4-1 10.5-10.5a2.1 2.1 0 0 0-3-3L5 16l-1 4z"/><path d="M14 6.5l3 3"/></svg>',
  comfy: '<svg viewBox="0 0 24 24"><rect x="3" y="4" width="18" height="16" rx="2"/><circle cx="8.5" cy="9.5" r="1.5"/><path d="M4 17l5-5 4 4 3-3 4 4"/></svg>',
  opencode: '<svg viewBox="0 0 24 24"><rect x="3" y="4" width="18" height="16" rx="2"/><path d="M7 9l3 3-3 3M13 15h4"/></svg>',
  sillytavern: '<svg viewBox="0 0 24 24"><path d="M4 5h16v11H9l-5 4V5z"/><path d="M8 9h8M8 12h5"/></svg>',
  logs: '<svg viewBox="0 0 24 24"><path d="M6 3h9l5 5v13H6z"/><path d="M15 3v5h5M9 13h8M9 17h5"/></svg>',
  wizard: '<svg viewBox="0 0 24 24"><path d="M12 3v11M7 10l5 5 5-5"/><path d="M4 19h16"/></svg>',
};

const PAGES = [
  { id: 'service', name: '文本模型服务', sub: '文本/视觉 GGUF · 显存 · 引擎 · 启停 · ctx 实测（图/视频模型在 ComfyUI）', builtin: true, kind: 'page' },
  { id: 'novel', name: '小说工坊', sub: '长期记忆续写 · 大纲计划 · 写章流水线 · 记忆卡', builtin: true, kind: 'page' },
  { id: 'style', name: '文笔库', sub: '认可段落收藏 · 检索 · 提取', builtin: true, kind: 'page' },
  { id: 'comfy', name: 'ComfyUI', sub: '文生图 / 文生视频', builtin: true, kind: 'page' },
  { id: 'opencode', name: 'opencode', sub: '终端编程助手 · 默认模型接入', builtin: true, kind: 'page' },
  { id: 'sillytavern', name: 'SillyTavern', sub: '角色扮演前端 · 后端模型接入', builtin: true, kind: 'page' },
  { id: 'logs', name: '日志', sub: '软件 / 活动 / 服务日志', builtin: true, kind: 'page' },
  { id: 'wizard', name: '安装向导', sub: '组件检查 · 下载 · 安装 · 来源表', builtin: true, kind: 'page' },
];

// BEGIN-CHG031-LOGIC —— CHG-031 模块登记表/回收站（纯逻辑，不碰 DOM），供 tests/chg031-module-recycle.test.mjs 提取脱敏单测。
// 模块态纯 reducer：hidden＝被移入回收站的模块 id 数组（顺序＝移入先后）。全部为纯函数，不读写 DOM/localStorage。
function moduleVisible(hidden, id) { return !(Array.isArray(hidden) ? hidden : []).includes(id); }
function hideModule(hidden, id) {
  const h = Array.isArray(hidden) ? hidden.slice() : [];
  if (id && !h.includes(id)) h.push(id);
  return h;
}
function restoreModule(hidden, id) { return (Array.isArray(hidden) ? hidden : []).filter((x) => x !== id); }
function activePages(pages, hidden) {
  const h = Array.isArray(hidden) ? hidden : [];
  return (pages || []).filter((p) => p && !h.includes(p.id));
}
function isBuiltin(pages, id) { return !!(pages || []).some((p) => p && p.id === id && p.builtin === true); }
function canDeleteModule(pages, id) { return !isBuiltin(pages, id); } // 双闸之一：自带恒不可删；删除入口第一步不触发
function parseHiddenList(raw) {
  try {
    const v = JSON.parse(raw || '[]');
    return Array.isArray(v) ? v.filter((x) => typeof x === 'string' && x) : [];
  } catch (e) { return []; }
}
function nextVisibleOnHide(active, currentId) {
  const rest = (active || []).filter((p) => p && p.id !== currentId);
  return rest.length ? rest[0].id : '';
}
function hideBlockedByJob(id, busy) { return !!(busy && busy[id]); } // 双槽 busy 机械查（novel/style），其余模块恒 false
// END-CHG031-LOGIC


// 与旧界面、其按钮一致的图标按钮（SVG 描边）＋悬停说明
const ICONS = {
  new: '<svg viewBox="0 0 24 24"><path d="M6 3h8l4 4v14H6z"/><path d="M14 3v4h4M12 11v6M9 14h6"/></svg>',
  import: '<svg viewBox="0 0 24 24"><path d="M4 6h10l2 2h4v11H4z"/><path d="M12 10v6M9.5 13.5L12 16l2.5-2.5"/></svg>',
  root: '<svg viewBox="0 0 24 24"><path d="M3 6h7l2 2h9v11H3z"/><path d="M12 17v-5M9.5 14.5L12 12l2.5 2.5"/></svg>',
  dir: '<svg viewBox="0 0 24 24"><path d="M3 6h7l2 2h9v11H3z"/><path d="M3 10h18"/></svg>',
  export: '<svg viewBox="0 0 24 24"><path d="M12 4v11M7.5 10.5L12 15l4.5-4.5"/><path d="M4 15v5h16v-5"/></svg>',
  del: '<svg viewBox="0 0 24 24"><path d="M4 7h16M9 7V4h6v3M6 7l1 13h10l1-13"/><path d="M10 11v6M14 11v6"/></svg>',
  skills: '<svg viewBox="0 0 24 24"><path d="M6 3h8l4 4v14H6z"/><path d="M14 3v4h4M10 12l-2 2 2 2M14 12l2 2-2 2"/></svg>',
  archive: '<svg viewBox="0 0 24 24"><path d="M3 4h18v4H3z"/><path d="M5 8v12h14V8"/><path d="M12 11v6M9.5 14.5L12 17l2.5-2.5"/></svg>',
  archives: '<svg viewBox="0 0 24 24"><path d="M3 4h18v4H3z"/><path d="M5 8v12h14V8"/><path d="M9 12h6M9 16h6"/></svg>',
  write: '<svg viewBox="0 0 24 24"><path d="M4 20l4-1 10.5-10.5a2.1 2.1 0 0 0-3-3L5 16l-1 4z"/><path d="M14 6.5l3 3"/></svg>',
  memory: '<svg viewBox="0 0 24 24"><path d="M20 12a8 8 0 0 1-14.3 4.9M4 12a8 8 0 0 1 14.3-4.9"/><path d="M4 17v-4h4M20 7v4h-4"/></svg>',
  write_two: '<svg viewBox="0 0 24 24"><rect x="8" y="8" width="12" height="12" rx="2"/><path d="M16 8V6a2 2 0 0 0-2-2H6a2 2 0 0 0-2 2v8a2 2 0 0 0 2 2h2"/></svg>',
  reread: '<svg viewBox="0 0 24 24"><path d="M4 5.5A2.5 2.5 0 0 1 6.5 3H20v16H6.5A2.5 2.5 0 0 0 4 21.5V5.5z"/><path d="M8 9h8M8 13h5"/></svg>',
  storyboard_book: '<svg viewBox="0 0 24 24"><rect x="3" y="4" width="18" height="16" rx="2"/><path d="M3 10h18M9 4v16M15 4v16"/></svg>',
  rebuild: '<svg viewBox="0 0 24 24"><rect x="6" y="6" width="12" height="12" rx="2"/><path d="M9 2v4M15 2v4M9 18v4M15 18v4M2 9h4M2 15h4M18 9h4M18 15h4"/></svg>',
  genre: '<svg viewBox="0 0 24 24"><path d="M4 5h16v14H4z"/><path d="M8 9h8M8 13h5"/></svg>',
  plan_extend: '<svg viewBox="0 0 24 24"><path d="M4 6h12M4 11h12M4 16h8"/><path d="M17 15v6M14 18h6"/></svg>',
  plan_calibrate: '<svg viewBox="0 0 24 24"><path d="M20 12a8 8 0 1 1-2.3-5.6"/><path d="M20 4v4h-4"/></svg>',
  detail_volume: '<svg viewBox="0 0 24 24"><path d="M4 5a2 2 0 0 1 2-2h12v16H6a2 2 0 0 0-2 2V5z"/><path d="M8 7h6M8 11h6"/></svg>',
  view: '<svg viewBox="0 0 24 24"><path d="M2 12s4-7 10-7 10 7 10 7-4 7-10 7S2 12 2 12z"/><circle cx="12" cy="12" r="3"/></svg>',
  edit: '<svg viewBox="0 0 24 24"><path d="M4 20l4-1 10.5-10.5a2.1 2.1 0 0 0-3-3L5 16l-1 4z"/><path d="M14 6.5l3 3"/></svg>',
  revise: '<svg viewBox="0 0 24 24"><path d="M12 3l1.7 4.6L18.5 9l-4.8 1.4L12 15l-1.7-4.6L5.5 9l4.8-1.4L12 3z"/><path d="M18 15l.9 2.1L21 18l-2.1.9L18 21l-.9-2.1L15 18l2.1-.9L18 15z"/></svg>',
  statefmt: '<svg viewBox="0 0 24 24"><rect x="3" y="4" width="8" height="7" rx="1"/><rect x="13" y="4" width="8" height="7" rx="1"/><rect x="3" y="13" width="8" height="7" rx="1"/><rect x="13" y="13" width="8" height="7" rx="1"/></svg>',
  open: '<svg viewBox="0 0 24 24"><path d="M14 4h6v6M20 4l-9 9"/><path d="M19 13v6H5V5h6"/></svg>',
  film: '<svg viewBox="0 0 24 24"><rect x="3" y="4" width="18" height="16" rx="2"/><path d="M7 4v16M17 4v16M3 9h4M3 15h4M17 9h4M17 15h4"/></svg>',
  fsbackfill: '<svg viewBox="0 0 24 24"><circle cx="12" cy="12" r="9"/><path d="M12 8v5M12 16h.01"/></svg>',
  tidy: '<svg viewBox="0 0 24 24"><path d="M4 6h16M4 10h16M4 14h10M4 18h7"/></svg>',
  last: '<svg viewBox="0 0 24 24"><path d="M6 5l6 6 6-6M6 13l6 6 6-6"/></svg>',
  split: '<svg viewBox="0 0 24 24"><circle cx="6" cy="6" r="2.5"/><circle cx="6" cy="18" r="2.5"/><path d="M8 8l12 10M8 16L20 6"/></svg>',
  fill: '<svg viewBox="0 0 24 24"><path d="M20 12a8 8 0 1 1-2.3-5.6"/><path d="M20 4v4h-4"/></svg>',
  health: '<svg viewBox="0 0 24 24"><path d="M12 3l9 16H3L12 3z"/><path d="M12 9v5M12 17h.01"/></svg>',
  ins: '<svg viewBox="0 0 24 24"><path d="M4 6h16M4 12h10M4 18h10"/><path d="M18 15v6M15 18h6"/></svg>',
  snaps: '<svg viewBox="0 0 24 24"><path d="M6 3h12v18l-6-4-6 4z"/><path d="M9 8h6M9 12h4"/></svg>',
  paste: '<svg viewBox="0 0 24 24"><rect x="6" y="4" width="12" height="17" rx="2"/><path d="M9 4V3h6v1M9 10h6M9 14h6"/></svg>',
  harvest: '<svg viewBox="0 0 24 24"><path d="M14 4H6v16h12V8z"/><path d="M14 4v4h4M9 13h6M9 17h4"/><circle cx="17" cy="16" r="2.5"/><path d="M19 18l2 2"/></svg>',
  check: '<svg viewBox="0 0 24 24"><circle cx="11" cy="11" r="6.5"/><path d="M16 16l4.5 4.5"/></svg>',
  resume: '<svg viewBox="0 0 24 24"><circle cx="12" cy="12" r="9"/><path d="M10 8.5l6 3.5-6 3.5z"/></svg>',
  review: '<svg viewBox="0 0 24 24"><circle cx="11" cy="11" r="6.5"/><path d="M16 16l4.5 4.5M8.5 11l2 2 3.5-3.5"/></svg>',
  star: '<svg viewBox="0 0 24 24"><path d="M12 3l2.6 5.3 5.9.9-4.3 4.1 1 5.9-5.2-2.8-5.2 2.8 1-5.9L3.5 9.2l5.9-.9z"/></svg>',
  bfit: '<svg viewBox="0 0 24 24"><circle cx="12" cy="12" r="8"/><circle cx="12" cy="12" r="3"/><path d="M12 1v4M12 19v4M1 12h4M19 12h4"/></svg>',
  cast: '<svg viewBox="0 0 24 24"><circle cx="9" cy="8" r="3"/><path d="M3 20c0-3.3 2.7-6 6-6s6 2.7 6 6"/><circle cx="17" cy="9" r="2.3"/><path d="M16 14.5c2.7.2 5 2.5 5 5.5"/></svg>',
  rescan: '<svg viewBox="0 0 24 24"><path d="M8 5v14l11-7z"/></svg>',
  bwho: '<svg viewBox="0 0 24 24"><circle cx="9" cy="8" r="3"/><path d="M3 20c0-3.3 2.7-6 6-6 1.2 0 2.3.3 3.2 1"/><path d="M15 17l2 2 4-4"/></svg>',
  bwhoall: '<svg viewBox="0 0 24 24"><path d="M8 6h13M8 12h13M8 18h13M3 6h.01M3 12h.01M3 18h.01"/></svg>',
  snap: '<svg viewBox="0 0 24 24"><path d="M6 3h12v18l-6-4-6 4z"/><path d="M12 8v5M9.5 10.5h5"/></svg>',
  snapback: '<svg viewBox="0 0 24 24"><path d="M4 9h11a5 5 0 0 1 0 10h-3"/><path d="M8 5L4 9l4 4"/></svg>',
  save: '<svg viewBox="0 0 24 24"><path d="M5 4h11l3 3v13H5z"/><path d="M8 4v6h7V4M8 20v-6h8v6"/><path d="M10 17l2 2 4-4" /></svg>',
  revert: '<svg viewBox="0 0 24 24"><path d="M5 12a7 7 0 1 0 2-5"/><path d="M5 4v5h5"/><path d="M9 12h6"/></svg>',
  refresh: '<svg viewBox="0 0 24 24"><path d="M20 12a8 8 0 1 1-2.3-5.6"/><path d="M20 4v4h-4"/></svg>',
  stexport: '<svg viewBox="0 0 24 24"><rect x="4" y="8" width="16" height="12" rx="2"/><path d="M4 12h16M12 8V4M9 5.5L12 4l3 1.5"/></svg>',
  styleprofile: '<svg viewBox="0 0 24 24"><path d="M12 3l1.7 4.6L18.5 9l-4.8 1.4L12 15l-1.7-4.6L5.5 9l4.8-1.4L12 3z"/><path d="M6 18h12"/></svg>',
  style_profile_view: '<svg viewBox="0 0 24 24"><path d="M2 12s4-7 10-7 10 7 10 7-4 7-10 7S2 12 2 12z"/><circle cx="12" cy="12" r="3"/></svg>',
  clean: '<svg viewBox="0 0 24 24"><path d="M4 20l7-7M9 11l4 4M14 6l4-4 4 4-4 4z"/><path d="M3 21h7"/></svg>',
  padd: '<svg viewBox="0 0 24 24"><circle cx="9" cy="8" r="3"/><path d="M3 20c0-3.3 2.7-6 6-6s6 2.7 6 6"/><path d="M19 8v6M16 11h6"/></svg>',
  pdel: '<svg viewBox="0 0 24 24"><circle cx="9" cy="8" r="3"/><path d="M3 20c0-3.3 2.7-6 6-6s6 2.7 6 6"/><path d="M17 10l5 5M22 10l-5 5"/></svg>',
  eadd: '<svg viewBox="0 0 24 24"><path d="M10 14a4 4 0 0 0 5.7 0l3-3a4 4 0 0 0-5.7-5.7l-1 1"/><path d="M14 10a4 4 0 0 0-5.7 0l-3 3a4 4 0 0 0 5.7 5.7l1-1"/><path d="M19 15v6M16 18h6"/></svg>',
  ecopy: '<svg viewBox="0 0 24 24"><rect x="8" y="8" width="12" height="12" rx="2"/><path d="M16 8V6a2 2 0 0 0-2-2H6a2 2 0 0 0-2 2v8a2 2 0 0 0 2 2h2"/></svg>',
  edel: '<svg viewBox="0 0 24 24"><path d="M4 7h16M9 7V4h6v3M6 7l1 13h10l1-13"/><path d="M10 11v6M14 11v6"/></svg>',
  ecall: '<svg viewBox="0 0 24 24"><path d="M5 4h4l2 5-2.5 1.5a11 11 0 0 0 5 5L15 13l5 2v4a2 2 0 0 1-2 2A16 16 0 0 1 3 6a2 2 0 0 1 2-2z"/></svg>',
  graph: '<svg viewBox="0 0 24 24"><circle cx="5" cy="12" r="2.5"/><circle cx="19" cy="6" r="2.5"/><circle cx="19" cy="18" r="2.5"/><path d="M7.4 11l9.2-4M7.4 13l9.2 4"/></svg>',
  sort: '<svg viewBox="0 0 24 24"><path d="M7 4v13"/><path d="M4 14l3 3 3-3"/><path d="M14 6h7M14 11h5M14 16h3"/></svg>',
  play_: '<svg viewBox="0 0 24 20"><path d="M6 3v18l15-9z"/></svg>',
  stop: '<svg viewBox="0 0 24 24"><rect x="6" y="6" width="12" height="12" rx="2"/></svg>',
  stop_all: '<svg viewBox="0 0 24 24"><rect x="4" y="4" width="7" height="7" rx="1.5"/><rect x="13" y="4" width="7" height="7" rx="1.5"/><rect x="4" y="13" width="7" height="7" rx="1.5"/><rect x="13" y="13" width="7" height="7" rx="1.5"/></svg>',
  plug: '<svg viewBox="0 0 24 24"><path d="M9 3v5M15 3v5M6 8h12v3a6 6 0 0 1-12 0V8zM12 17v4"/></svg>',
  external: '<svg viewBox="0 0 24 24"><path d="M14 4h6v6M20 4l-9 9"/><path d="M19 13v6H5V5h6"/></svg>',
  log: '<svg viewBox="0 0 24 24"><path d="M6 3h9l5 5v13H6z"/><path d="M15 3v5h5M9 13h8M9 17h5"/></svg>',
  xcircle: '<svg viewBox="0 0 24 24"><circle cx="12" cy="12" r="9"/><path d="M9 9l6 6M15 9l-6 6"/></svg>',
  download: '<svg viewBox="0 0 24 24"><path d="M12 4v11M8 11l4 4 4-4"/><path d="M4 19h16"/></svg>',
  install: '<svg viewBox="0 0 24 24"><path d="M12 3v10M8 9l4 4 4-4"/><path d="M4 15v4h16v-4"/><path d="M9 21h6"/></svg>',
  info: '<svg viewBox="0 0 24 24"><circle cx="12" cy="12" r="9"/><path d="M12 8v5M12 16h.01"/></svg>',
  list: '<svg viewBox="0 0 24 24"><path d="M8 6h13M8 12h13M8 18h13M3 6h.01M3 12h.01M3 18h.01"/></svg>',
  plus: '<svg viewBox="0 0 24 24"><path d="M12 5v14M5 12h14"/></svg>',
  gauge: '<svg viewBox="0 0 24 24"><path d="M4 18a8 8 0 1 1 16 0"/><path d="M12 18l4-5"/></svg>',
  save: '<svg viewBox="0 0 24 24"><path d="M5 4h11l3 3v13H5z"/><path d="M8 4v6h7V4M8 20v-6h8v6"/><path d="M10 17l2 2 4-4"/></svg>',
  target: '<svg viewBox="0 0 24 24"><circle cx="12" cy="12" r="8"/><circle cx="12" cy="12" r="3"/><path d="M12 1v4M12 19v4M1 12h4M19 12h4"/></svg>',
  close: '<svg viewBox="0 0 24 24"><path d="M5 5l14 14M19 5L5 19"/></svg>',
  lock: '<svg viewBox="0 0 24 24"><rect x="5" y="11" width="14" height="9" rx="2"/><path d="M8 11V8a4 4 0 0 1 8 0v3"/></svg>',
  unlock: '<svg viewBox="0 0 24 24"><rect x="5" y="11" width="14" height="9" rx="2"/><path d="M8 11V8a4 4 0 0 1 7.5-2"/></svg>',
  monitor: '<svg viewBox="0 0 24 24"><rect x="3" y="4" width="18" height="12" rx="2"/><path d="M8 20h8M12 16v4"/></svg>',
  sun: '<svg viewBox="0 0 24 24"><circle cx="12" cy="12" r="4"/><path d="M12 2v2M12 20v2M4.9 4.9l1.4 1.4M17.7 17.7l1.4 1.4M2 12h2M20 12h2M4.9 19.1l1.4-1.4M17.7 6.3l1.4-1.4"/></svg>',
  moon: '<svg viewBox="0 0 24 24"><path d="M20 14.5A8 8 0 0 1 9.5 4a8 8 0 1 0 10.5 10.5z"/></svg>',
  power: '<svg viewBox="0 0 24 24"><path d="M12 3v9"/><path d="M7 6.5a8 8 0 1 0 10 0"/></svg>',
  tick: '<svg viewBox="0 0 24 24"><path d="M5 12.5l4.5 4.5L19 7.5"/></svg>',
  blueprint: '<svg viewBox="0 0 24 24"><path d="M4 6l5-2 6 2 5-2v14l-5 2-6-2-5 2z"/><path d="M9 4v14M15 6v14"/></svg>',
  plan_form: '<svg viewBox="0 0 24 24"><rect x="4" y="4" width="16" height="16" rx="2"/><path d="M8 9h8M8 13h8M8 17h4"/></svg>',
  plan_full: '<svg viewBox="0 0 24 24"><path d="M5 3h14v18H5z"/><path d="M8 8h8M8 12h8M8 16h5"/></svg>',
  eye: '<svg viewBox="0 0 24 24"><path d="M2 12s3.5-6.5 10-6.5S22 12 22 12s-3.5 6.5-10 6.5S2 12 2 12z"/><circle cx="12" cy="12" r="2.6"/></svg>',
  compress: '<svg viewBox="0 0 24 24"><path d="M4 7h16M4 12h16M4 17h16"/><path d="M9 4l3 3 3-3M9 20l3-3 3 3"/></svg>',
  sessions_clear: '<svg viewBox="0 0 24 24"><path d="M4 6h10M4 12h8M4 18h7"/><path d="M16 14l5 5M21 14l-5 5"/></svg>',
  log_clear: '<svg viewBox="0 0 24 24"><path d="M6 3h9l4 4v9H6z"/><path d="M15 3v4h4M9 12h5"/><path d="M16 16l4 4M20 16l-4 4"/></svg>',
  reextract: '<svg viewBox="0 0 24 24"><circle cx="8.5" cy="7.5" r="2.8"/><path d="M3 18.5c0-3 2.5-5.5 5.5-5.5s5.5 2.5 5.5 5.5"/><path d="M22 13a4.8 4.8 0 1 1-1.6-3.6"/><path d="M22.5 6.5V10H19"/></svg>',
  ledger: '<svg viewBox="0 0 24 24"><path d="M6 3h13a1 1 0 0 1 1 1v16a1 1 0 0 1-1 1H6a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2z"/><path d="M4 7h2M4 11h2M4 15h2M9 8h8M9 12h6"/></svg>',
  bag: '<svg viewBox="0 0 24 24"><path d="M7 9a5 5 0 0 1 10 0v9a2 2 0 0 1-2 2H9a2 2 0 0 1-2-2z"/><path d="M9 9V6a3 3 0 0 1 6 0v3M7 13h10M10 16h4"/></svg>',
};
const BTN_META = {
  'nv:new': ['new', '新建作品', '新建一本书：填类型和点子，模型搭设定卡和大纲'],
  'nv:import': ['import', '导入小说…', '把现成的 txt 切章导进工坊并反推长期记忆；可选逐章让模型读一遍、提取文笔和文风'],
  'nv:root': ['root', '作品目录…', '改作品根目录（所有书都放这里）'],
  'nv:archive': ['archive', '归档收官…', '把选中这本书当前版本以外的历史产物（保存点、回收站、写前快照、.bak 留底）最大压缩存进「归档」，只保留当前版本；归档后禁止写章/排大纲，直到在「归档列表」回档'],
  'nv:archives': ['archives', '归档列表…', '看所有已归档的书：归档时间、压缩后大小、原始大小、归档内容，可回档还原'],
  'nv:enter': ['open', '进入这本书', '打开选中这本书的详细操作页（写作台/记忆卡/章节/计划/大纲），也可以直接双击那一行'],
  'nv:dir': ['dir', '打开这本书的文件夹', '在文件管理器里打开选中这本书的目录'],
  'nv:export': ['export', '导出…', '把全书正文导出成 TXT / Markdown / HTML / EPUB（可勾按章拆分）'],
  'nvact:write': ['write', '写下一章', '按章节计划写下一章；可连写多章、写前先让模型问一句拿不准的地方'],
  'nvact:memory': ['memory', '只更新记忆', '只看已有正文，重写长期记忆卡，不写新章'],
  'nvact:write_two': ['write_two', '两本一起写…', '挑另一本书，两本各写一章'],
  'nvact:reread': ['reread', '让模型重读全书…', '多线程逐章提料 → 混素材 → 重写五张记忆卡'],
  'nvact:storyboard_book': ['storyboard_book', '拆解全书场景', '把已写好的每一章正文拆成场景表'],
  'nvact:rebuild': ['rebuild', '重压记忆', '按已有章节重新压长期记忆'],
  'nvact:compress_memory': ['compress', '压缩记忆…', '手动把勾选/默认记忆卡压缩（不截断、保持原卡片格式、不丢未回收线索，改前留底）'],
  'nvact:genre': ['genre', '类型…', '改这本书的类型'],
  'nvact:plan_extend': ['plan_extend', '细化章节计划…', '按【全书计划】（总章数/结局/分卷）按卷续排章节计划：已有分卷按用户卷章数，没写卷先让模型按剧情阶段拆卷；带临时记忆卡副本、蓝图/连续性校验与断点，一直排到总章数'],
  'nvact:plan_align_blueprint': ['plan_align_blueprint', '按蓝图校准计划', '对照当前续写蓝图逐章审查未写章节计划，只改写与蓝图不一致的章节行'],
  'nvact:plan_calibrate': ['plan_calibrate', '校准大纲…', '让模型只做修正、不重编；补丁自动应用到 大纲.md'],
  'nvact:blueprint': ['blueprint', '续写蓝图…', '导入/新建时模型补全并让你确认（可跳过）的续写蓝图；这里可回看/修改（结局走向、重要人物成长/婚姻/子女/师承、关键阶段）'],
  'nvact:plan_form': ['plan_form', '全书计划…', '用表单填计划结束章节数/结局/分卷：起始章与最后一卷结束章自动算，结束章留空按自动（灰）；没填的按默认保存'],
  'nvact:detail_volume': ['detail_volume', '细化本卷…', '把某一卷的计划细化成逐章任务单'],
  'nvact:style_profile_view': ['style_profile_view', '查看风格档案', '查看/直接编辑这本书的文笔和文风（文笔和文风.md）'],
  'nvact:styleprofile': ['styleprofile', '生成风格档案', '按这本书的正文总结分段/断句写法，写章自动照着来'],
  'nvact:snaps': ['snaps', '保存点…', '存取保存点（正文/记忆卡/大纲，可回滚）'],
  'nvact:cast': ['cast', '人物表', '查看/编辑这本书的人物表与关系表（本页「人物表」子标签）'],
  'nvcard:view': ['view', '查看', '看这张记忆卡全文'],
  'nvcard:edit': ['edit', '手动编辑', '直接改这张记忆卡；存盘后下一章就用新的'],
  'nvcard:revise': ['revise', '让模型改…', '把勾中的卡（没勾就选中的）按同一条要求让模型改'],
  'nvcard:statefmt': ['statefmt', '整理状态卡…', '让模型把人物状态卡整理成一人一块：只整理、不新增事实'],
  'nvcard:open': ['open', '用编辑器打开', '在系统编辑器里打开这张卡的文件'],
  'nvch:view': ['view', '查看', '看选中章节的全文'],
  'nvch:sbview': ['film', '查看分镜', '看这一章的场景分镜表'],
  'nvch:sbrecalc': ['refresh', '重算分镜', '让模型重读这一章正文，重新拆出场景表（覆盖现有分镜）'],
  'nvch:fsbackfill': ['fsbackfill', '补核伏笔…', '按章号范围补核伏笔回收情况'],
  'nvch:tidy': ['tidy', '整理文笔结构…', '按章号范围重新分段/补标点，不改字'],
  'nvch:storyboard_book': ['storyboard_book', '拆解全书场景', '把已写好的每一章正文拆成场景表'],
  'nvch:last': ['last', '看最新章节', '查看最后一章正文'],
  'nvch:edit': ['edit', '手动编辑', '直接改选中章节的正文（改前留底）'],
  'nvch:revise': ['revise', '让模型改…', '按一句话要求让模型改这一章；可填目标字数、移除非正文'],
  'nvch:open': ['open', '用编辑器打开', '在系统编辑器里打开这一章'],
  'nvch:del': ['del', '删除', '删这一章并回退记忆卡，人物表也退回并这一章之前'],
  'nvch:clean': ['clean', '清广告/非正文', '让模型点名、程序动手删掉这一章里的广告/求票/网址/预告等非正文段落'],
  'nvplan:full': ['plan_full', '写计划全文…', '以文本方式写/改【章节计划】：每行一章，可整段粘贴，之后可用按原话拆/补任务单整理'],
  'nvplan:edit': ['edit', '手动编辑', '直接改这一行计划（清空＝删掉这一行）'],
  'nvplan:ask': ['revise', '让模型改…', '只让模型重排这一行任务单，正文一个字不动'],
  'nvplan:split': ['split', '按原话拆', '按作者原话把整本计划拆成任务单'],
  'nvplan:fill': ['fill', '补任务单', '给整本计划里还没有任务单的章补任务单'],
  'nvplan:written_fill': ['harvest', '补已写章事件钩子…', '按分镜反推已写章的事件/情绪/钩子，写入大纲【已写计划】段（强制重跑；旧的已写章计划行整行搬入并替换，写前自动备份到回收站/修改前，未写章行不动）。会调用模型较久；完成后已写章节表直接显示事件与钩子，情感线/实力线随计划变更自动重提'],
  'nvplan:health': ['health', '计划体检…', '体检章节计划：缺任务、情绪没拆、断档等'],
  'nvplan:ins': ['ins', '插一行', '在计划末尾或指定章号插一行'],
  'nvplan:del': ['del', '删除', '只删大纲【章节计划】里这一行计划，正文不动'],
  'nvplan:volume': ['detail_volume', '细化本卷…', '把某一卷的计划细化成逐章任务单（整行重排可选）'],
  'nvtl:add': ['plus', '加一个节点', '在时间线末尾加一个节点（继承当前故事日/时段，默认锁定、来源手动），改完点保存'],
  'nvtl:save': ['save', '保存时间线', '把改过的时间线存盘（改前自动留底）'],
  'nvtl:rebuild': ['rebuild', '从全书重建时间线…', '让模型逐章读正文重提整本书时间线节点，并按未写章节计划补齐计划节点（调用模型较久，原有时间线先备份到回收站）'],
  'nvtl:plan': ['plan_extend', '按计划补齐时间线', '按未写章节的章节计划生成/更新「计划」时间线节点（已写章节和作者锁定节点不动）'],
  'nvtl:refresh': ['refresh', '刷新', '重新从磁盘读取时间线，丢弃未保存的修改'],
  'nvem:extract': ['harvest', '提取/重建情感线…', '按章节计划让模型整理全书配对线情感地图（强制重跑，覆盖现有情感线；旧文件先备份到回收站）'],
  'nvem:save': ['save', '保存情感线', '把改过的情感线存盘（旧版自动备份到回收站，不删文件）'],
  'nvem:refresh': ['refresh', '刷新', '重新从磁盘读取情感线，丢弃未保存的修改'],
  'nvpw:dimensions': ['ledger', '提议/重建维度…', '让模型按这本书的题材与原文提议实力维度（名称/类型/是否表里双值/刻度/锚点规则/注入表达措辞），弹窗确认后落盘；取消什么都不写。已有维度时手动重建会重新提议并覆盖（旧文件先备份到回收站）'],
  'nvpw:extract': ['harvest', '提取/重建实力…', '按已定义维度让模型全书评定人物/势力表里实力、势力已揭示组合与未揭示余量、实力变化（强制重跑，覆盖现有实力体系；旧文件先备份到回收站）。还没定义维度会先提示去提议'],
  'nvpw:save': ['save', '保存实力体系', '把改过的维度/人物/势力/变化存盘（旧文件自动备份到回收站，不删文件）'],
  'nvpw:refresh': ['refresh', '刷新', '重新从磁盘读取实力体系，丢弃未保存的修改'],
  'nvflow:reset': ['revert', '重置布局', '清除流程图里手动拖动的位置，恢复自动排布（全局记忆单键；只动视图布局；流程逻辑本身只读，不可增删步骤或改依赖）'],
  'st:paste': ['paste', '＋ 粘贴一段存入', '把认可的原文贴进来，模型自动打标签并说好在哪'],
  'st:harvest': ['harvest', '从 txt 提取…', '一本或多本分块读 → 摘 → 存盘；中途可停，未跑完可续队列'],
  'st:check': ['check', '查重…', '算一段文字跟这本书的章节/文笔库的重复率（12 字滑窗）'],
  'st:dir': ['dir', '打开文笔库文件夹', '打开 文笔库 目录（可编辑 .md 与 index.json）'],
  'st:stexport': ['stexport', '导出成 ST 世界书', '把库里描写导成 SillyTavern 世界书；搜过标签就只导搜到的'],
  'st:viewsel': ['view', '查看选中', '看选中条目的全文（双击行也行）'],
  'st:delsel': ['del', '删除选中', '把勾选条目一次挪进回收站'],
  'st:resume': ['resume', '继续没跑完的队列', '接着跑上次没跑完的提取任务（进度存在 文笔库/.队列.json）'],
  'st:review': ['review', '复核认不出的…', '只挑一个称呼都没 grep 到的段落再问模型一轮'],
  'st:bfit': ['bfit', '回填符合度…', '给老条目补「符合度」（需向量编码器）'],
  'st:bwho': ['bwho', '补在场人物（这本）', '拿文笔库自己那张表回头 grep 文笔库段落补「在场人物」；不动小说工坊这份表'],
  'st:bwhoall': ['bwhoall', '补在场人物（全库）', '拿文笔库自己那些人物表回头 grep 全部段落补「在场人物」；不动小说工坊这份表'],
  'cast:scan': ['cast', '给这本书建人物表…', '读这本书的 txt，提取人物与关系，存进这本书目录里的 .人物（工坊自己那份）'],
  'cast:rescan': ['rescan', '续扫选中的这本', '接着上次的进度继续扫这本书（写进工坊这份表）'],
  'cast:snap': ['snap', '存保存点…', '给这张人物表存一个保存点'],
  'cast:snapback': ['snapback', '回到保存点…', '列出保存点并回导'],
  'cast:save': ['save', '保存改动', '把这张表的改动存盘'],
  'cast:revert': ['revert', '放弃改动', '重新从磁盘读取，丢弃未保存的修改'],
  'cast:refresh': ['refresh', '刷新书目', '重新读一遍工坊这份人物表（书目录里的 .人物）'],
  'cast:dir': ['dir', '打开 .人物 文件夹', '打开这本书目录里的 .人物 文件夹（工坊那份表就在这）'],
  'cast:kill': ['del', '删掉这张表…', '把工坊这张人物表挪进小说回收站（可还原）；文笔库自己那份不受影响，也不会自动复制回来'],
  'castrow:padd': ['padd', '加一个人', '在人物表末尾加一行（手填名字/年龄/身份/别称）'],
  'castrow:pdel': ['pdel', '删选中', '删掉选中的几个人（Ctrl 点选多行）'],
  'castrow:eadd': ['eadd', '加一条关系', '在关系表末尾加一行'],
  'castrow:ecopy': ['ecopy', '复制选中行', '把选中的关系行复制一份'],
  'castrow:edel': ['edel', '删选中', '删掉选中的关系行'],
  'castrow:ecall': ['ecall', '补全空称呼…', '让本地模型根据完整人物表（姓名/性别/年龄/身份/别称）、现有关系和本书原文，只补关系表里空着的称呼；不改关系边、不覆盖已有称呼'],
  'castrow:graph': ['graph', '看关系图', '生成 Mermaid / Graphviz 关系图源码'],
  'castrow:recheck': ['review', '按蓝图核对年龄', '让本地模型按【人物状态卡】和【续写蓝图】复核人物表里的推断年龄：只改「非明写或约数」的行，新值必须是精确值且依据能在资料里逐字命中、依据里的年龄数字与新值相等；已标原文明写的精确值一律不动。也会顺带补齐空着的性别/年龄。'],
  'castrow:reextract': ['reextract', '重新提取人物表', '把当前人物表挪进回收站（可还原），再用原书 txt 整本从零重扫人物与关系，接着复核关系、复核年龄。原书 txt 不在了会拒绝执行且不动旧表。表里反复导入仍不自愈的错年龄用这个修。'],
  'castrow:fadd': ['padd', '加一个势力', '在势力表末尾加一行（手填标准名/别称/类型/上级势力/描述/依据）'],
  'castrow:fdel': ['del', '删选中势力', '删掉选中的势力行（Ctrl 点选多行）。保存后程序连带清理：指向该势力的人物归属事件、以它为端点的势力关系、别的势力对它的上级指向'],
  'castrow:feadd': ['eadd', '加一条势力关系', '在势力关系表末尾加一行（甲/乙取势力标准名）'],
  'castrow:fedel': ['edel', '删选中势力关系', '删掉选中的势力关系行'],
  'castrow:fsnap': ['snap', '势力表保存点…', '列出势力表的保存点：存新的、回导、删除（回导/删除前程序自动留底）'],
  'castrow:fdedup': ['rescan', '势力去重', '让模型判势力表里「异名同势力」的疑似重复组（简称/别称变体/尊称等），你确认后程序才机械合并；已绑归属时先去重再绑定；有待确认提案时点这里直接开确认弹框'],
  'castrow:fgraph': ['graph', '看势力图', '把势力表画成关系图：节点＝势力标准名，实线＝势力关系（边标关系词），虚线＝上级链；双击图中势力节点跳到「人物」页并按该势力过滤成员'],
  'castrow:psort': ['sort', '按身份排序（主角前置）', '重排人物行：叙事角色有值的行按词表序（男主/女主/主角/重要反派/重要配角）最前，其次身份含主角/男主/女主/领衔的行按词表序前置，其余按出场次数降序（次数缺失按0）。只改行序并置脏旗，点「保存」才落盘，可经保存点还原'],
  'castrow:nrole': ['star', '重推叙事角色', '让模型按叙事视角从全书正文（新书没有正文时用续写蓝图＋作者构想＋必须遵守）推理每个人的叙事角色（男主/女主/主角/重要配角/配角/重要反派/反派/灰度/路人）与主要势力并回填；手动改过的行永不覆盖，势力星标只填空缺'],
  'st:search': ['check', '搜索', '按标签搜（开着「按在场人物筛」时同时按人物表筛）；回车也行'],
  'st:list': ['list', '全部', '清掉搜索条件，列出库里的全部条目'],
  'st:cancel': ['xcircle', '取消任务', '取消正在跑的提取/复核/回填任务（当前这一步做完就停）'],
  'nvact:cancel': ['xcircle', '取消任务', '取消正在跑的写作/整理任务（当前这一步做完就停）'],
  'nvact:save_plan': ['save', '保存大纲', '把上面改过的大纲全文写回 大纲.md（改前留底）'],
  'ic:stop_all': ['stop_all', '全部停止', '停掉本软件起的所有模型服务（不动旧界面/别的程序起的）'],
  'ic:refresh': ['refresh', '刷新', '重新读取当前页面的数据'],
  'ic:add_model': ['plus', '添加模型', '选一个 GGUF：查完整性 → 复制到模型目录 → 自动实测推荐/最大 ctx'],
  'ic:gctx_save': ['save', '存', '把左边数字存成「新模型默认 ctx」（以后新下载、没实测过的模型开页就填它）'],
  'ic:start': ['play_', '启动服务', '按上面参数启动选中的模型服务（引擎/KV/ctx/端口）'],
  'ic:default_ctx': ['save', '设为默认 ctx', '把 ctx 框里的数字存成当前模型家族的默认值'],
  'ic:bench': ['gauge', '实测 ctx', '自动逐档实测这个模型的 ctx 上限与推荐值（测完释放显存）'],
  'ic:bench_stop': ['stop', '停止实测', '中止正在进行的 ctx 实测'],
  'cm:start': ['play_', '启动 ComfyUI', '启动 ComfyUI，就绪后打开浏览器'],
  'cm:open': ['external', '打开画图页面', '打开 ComfyUI 页面（只读它是否在跑）'],
  'cm:free': ['memory', '释放 ComfyUI 显存', '让 ComfyUI 卸载模型并清缓存，腾出显存'],
  'cm:close': ['close', '关闭 ComfyUI', '打断任务 → 清空队列 → 卸载模型清缓存 → 结束进程 → 等端口关闭'],
  'oc:web-start': ['play_', '启动服务', '启动 opencode serve（本机 Web 界面 127.0.0.1:3080）'],
  'oc:web-stop': ['stop', '停止', '停止 opencode serve'],
  'oc:web-open': ['external', '打开界面', '用系统浏览器打开 opencode Web 界面'],
  'oc:web-log': ['log', '看日志', '读取 opencode Web 服务日志尾巴'],
  'oc:sessions': ['list', '列会话', '列出 opencode 的会话'],
  'oc:sessions-clear': ['sessions_clear', '清会话（先留底）', '先拷到回收站再逐条删除 opencode 会话'],
  'oc:log-clear': ['log_clear', '清日志（先留底）', '先备份一份再清空 opencode 日志'],
  'oc:trash-open': ['dir', '打开回收站', '打开 opencode 回收站目录'],
  'oc:terminal': ['open', '终端里跑', '在终端里打开 opencode'],
  'sta:start': ['play_', '启动', '启动 SillyTavern'],
  'sta:stop': ['stop', '停止', '停止 SillyTavern'],
  'sta:open': ['external', '打开界面', '用浏览器打开 SillyTavern'],
  'sta:log': ['log', '看日志', '读取 SillyTavern 日志尾巴'],
  'wz:download': ['download', '下载到下载目录', '按上面地址下载文件到下载目录（断点续传）'],
  'wz:cancel-dl': ['stop', '取消下载', '停止当前下载'],
  'wz:llama-dry': ['info', 'llama.cpp：先看会做什么', '只列出将要执行的动作，不动磁盘'],
  'wz:llama-install': ['install', '安装 llama.cpp 运行包', '下载并安装 llama.cpp 运行包'],
  'wz:refresh': ['refresh', '重新检测', '重新扫描组件与引擎状态'],
};
function applyIconButtons() {
  document.querySelectorAll('button[data-nv],button[data-nvact],button[data-nvcard],button[data-nvch],button[data-nvplan],button[data-nvtl],button[data-nvem],button[data-nvpw],button[data-nvflow],button[data-st],button[data-cast],button[data-castrow],button[data-cm],button[data-oc],button[data-sta],button[data-wz],button[data-ic]').forEach((b) => {
    if (b.dataset.iconized) return;
    let key = '';
    for (const a of ['nv', 'nvact', 'nvcard', 'nvch', 'nvplan', 'nvtl', 'nvem', 'nvpw', 'nvflow', 'st', 'cast', 'castrow', 'cm', 'oc', 'sta', 'wz', 'ic']) {
      if (b.dataset[a]) { key = a + ':' + b.dataset[a]; break; }
    }
    const m = BTN_META[key];
    if (!m) return;
    const primary = b.classList.contains('btn-primary');
    const danger = b.classList.contains('btn-danger');
    const small = b.classList.contains('small');
    b.classList.remove('btn-ghost', 'btn-primary', 'btn-danger', 'small');
    b.classList.add('ibtn');
    if (primary) b.classList.add('ibtn-primary');
    if (danger) b.classList.add('ibtn-danger');
    if (small) b.classList.add('ibtn-sm');
    b.innerHTML = ICONS[m[0]] || ICONS.check;
    b.dataset.tip = m[1] + (m[2] ? '\n\n' + m[2] : '');
    b.setAttribute('aria-label', m[1]);
    b.dataset.iconized = '1';
  });
}
let currentTheme = 'system';
let themeApplySeq = 0;
const sysDarkMql = window.matchMedia('(prefers-color-scheme: dark)');
async function resolveSystemTheme() {
  try {
    const r = await call('system_theme_get', {});
    if (r && r.ok && (r.theme === 'light' || r.theme === 'dark')) return r.theme;
  } catch (e) {}
  return sysDarkMql.matches ? 'dark' : 'light';
}
async function applyTheme(theme) {
  const seq = ++themeApplySeq;
  const eff = theme === 'system' ? await resolveSystemTheme() : (theme === 'light' ? 'light' : 'dark');
  if (seq !== themeApplySeq) return;
  document.documentElement.dataset.theme = eff;
  document.documentElement.style.colorScheme = eff;
  call('window_theme_set', { theme: eff }).catch(() => {});
}
function applyTopbarMonitor(on) {
  const el = $('top-mon');
  if (el) el.classList.toggle('hidden', !on);
}
async function initSettings() {
  try {
    const s = await call('settings_get', {});
    currentTheme = s.theme || 'system';
    applyTheme(currentTheme);
  } catch (e) {}
  sysDarkMql.addEventListener('change', () => { if (currentTheme === 'system') applyTheme('system'); });
  setInterval(async () => {
    if (currentTheme !== 'system') return;
    const eff = await resolveSystemTheme();
    if (currentTheme === 'system' && document.documentElement.dataset.theme !== eff) applyTheme('system');
  }, 2000);
}
// CHG-011：写作台开关「写中补查文笔」——持久化走 settings 链路（settings.json novel_mid_pick，默认开）
async function initMidPick() {
  const el = $('nv-midpick');
  if (!el) return;
  try {
    const s = await call('settings_get', {});
    if (s && typeof s.novel_mid_pick === 'boolean') el.checked = s.novel_mid_pick;
  } catch (e) {}
  el.addEventListener('change', async () => {
    try {
      const r = await call('settings_set', { key: 'novel_mid_pick', value: el.checked });
      toast((r && r.msg) || (el.checked ? '已开启写中补查文笔' : '已关闭写中补查文笔'), !!(r && r.ok));
    } catch (e) {}
  });
}
async function openSettings() {
  const s = await call('settings_get', {});
  const curTheme = s.theme || 'system';
  const html = `
    <div class="set-sec">
      <div class="set-title">外观</div>
      <div class="set-row">
        <div><div class="set-label">主题</div><div class="muted small">亮色 / 暗色 / 跟随系统</div></div>
        <div class="seg" id="set-theme">
          <button class="ibtn${curTheme === 'system' ? ' on' : ''}" data-theme-set="system" data-tip="跟随系统\n\n系统亮色就用亮色，系统暗色就用暗色" title="跟随系统">${ICONS.monitor}</button>
          <button class="ibtn${curTheme === 'light' ? ' on' : ''}" data-theme-set="light" data-tip="亮色主题" title="亮色">${ICONS.sun}</button>
          <button class="ibtn${curTheme === 'dark' ? ' on' : ''}" data-theme-set="dark" data-tip="暗色主题" title="暗色">${ICONS.moon}</button>
        </div>
      </div>
    </div>
    <div class="set-sec">
      <div class="set-title">启动与窗口</div>
      <label class="set-row">
        <div><div class="set-label">随系统启动</div><div class="muted small">登录桌面后自动打开本软件（写入自启动配置）</div></div>
        <input type="checkbox" id="set-autostart" ${s.autostart ? 'checked' : ''}>
      </label>
      <label class="set-row">
        <div><div class="set-label">关闭主窗口时最小化到托盘</div><div class="muted small">开启后点关闭不退出，从托盘菜单「退出」才真正退出</div></div>
        <input type="checkbox" id="set-tray" ${s.close_to_tray ? 'checked' : ''}>
      </label>
    </div>
    <div class="set-sec">
      <div class="set-title">实测 CTX</div>
      <div class="set-row">
        <div><div class="set-label">停止正在进行的实测</div><div class="muted small">默认自动实测，不需要开关；需要中途停止时在这里点</div></div>
        <button class="ibtn ibtn-sm" id="set-bench-stop" data-tip="停止实测\n\n中止正在进行的 ctx 实测" title="停止实测">${ICONS.stop}</button>
      </div>
    </div>
    <div class="set-sec">
      <div class="set-title">导入缓存</div>
      <div class="set-row">
        <div>
          <div class="set-label">切章 / 提料 / 文笔文风缓存</div>
          <div class="muted small">删书会自动清掉这本书的缓存；这里能看清单和手动清</div>
          <div class="muted small" id="set-cache-sum"></div>
        </div>
        <div class="seg">
          <button class="ibtn ibtn-sm" id="set-cache-refresh" data-tip="刷新清单\n\n重新读取导入缓存索引与体积" title="刷新缓存清单">${ICONS.refresh}</button>
          <button class="ibtn ibtn-sm" id="set-cache-clear-unknown" data-tip="只清无归属的旧缓存\n\n清掉索引里挂不到书名上的历史缓存，归属明确的书缓存不动；再点一次确认" title="只清无归属缓存">${ICONS.clean}</button>
          <button class="ibtn ibtn-sm ibtn-danger" id="set-cache-clear-all" data-tip="清空全部导入缓存\n\n所有书的切章/提料/文笔文风缓存全部删掉，下次导入重新提取；再点一次确认" title="清空全部导入缓存">${ICONS.del}</button>
        </div>
      </div>
      <div id="set-cache-list" class="mono small"></div>
    </div>
    <div class="set-sec">
      <div class="set-title">目录</div>
      <div class="set-row"><div><div class="mono small set-path">${esc(s.config_dir)}</div><div class="dir-note">配置目录：主题、自启/托盘、作品根目录、远程模型与加密密钥、模型列表缓存</div></div><button class="ibtn ibtn-sm" data-open-dir="${esc(s.config_dir)}" data-tip="打开配置目录" title="打开配置目录">${ICONS.dir}</button></div>
      <div class="set-row"><div><div class="mono small set-path">${esc(s.data_dir)}</div><div class="dir-note">运行数据：软件日志、运行状态、实测 CTX 档案、回收站留底</div></div><button class="ibtn ibtn-sm" data-open-dir="${esc(s.data_dir)}" data-tip="打开数据目录" title="打开数据目录">${ICONS.dir}</button></div>
      <div class="set-row"><div><div class="mono small set-path">${esc(s.download_dir)}</div><div class="dir-note">下载目录：安装向导和组件下载的默认保存位置</div></div><button class="ibtn ibtn-sm" data-open-dir="${esc(s.download_dir)}" data-tip="打开下载目录" title="打开下载目录">${ICONS.dir}</button></div>
    </div>
    <div class="set-sec">
      <div class="set-title">关于</div>
      <div class="muted small about-line">Ai Controller BY ICE v${esc(s.version)} · 本地模型服务 / 小说工坊 / 文笔库 / ComfyUI 桌面控制器<br>图标为自绘几何图形，不依赖第三方素材。</div>
    </div>`;
  await modal('设置', html, [{ label: '关闭', value: 1, cls: 'btn-primary' }], {
    width: 660,
    height: 700,
    script: 'settings',
    onEvent: (action, payload) => {
      if (action === 'theme') {
        currentTheme = payload.value || 'system';
        applyTheme(currentTheme);
      } else if (action === 'toast') {
        toast(payload.msg || '', payload.ok !== false);
      }
    },
  });
}

function initModalKeys() {
  $('modal').addEventListener('mousedown', (ev) => {
    if (ev.target === $('modal') && _modalOpen) {
      const btns = $('modal-btns').querySelectorAll('button');
      if (btns.length) btns[0].click();
    }
  });
  document.addEventListener('keydown', (ev) => {
    if (!_modalOpen) return;
    if (ev.key === 'Escape') {
      ev.preventDefault();
      const btns = $('modal-btns').querySelectorAll('button');
      if (btns.length) btns[0].click();
    } else if (ev.key === 'Enter' && ev.target && ev.target.tagName === 'INPUT' && ev.target.type !== 'checkbox' && ev.target.type !== 'radio') {
      ev.preventDefault();
      const btns = $('modal-btns').querySelectorAll('button');
      if (btns.length) btns[btns.length - 1].click();
    }
  });
}
let _gtip = null, _gtipTimer = null;
function initTooltip() {
  _gtip = document.createElement('div');
  _gtip.id = 'gtip';
  document.body.appendChild(_gtip);
  let _mx = 0, _my = 0;
  document.addEventListener('mousemove', (ev) => { _mx = ev.clientX; _my = ev.clientY; }, { passive: true });
  document.addEventListener('mouseover', (ev) => {
    const el = ev.target.closest && ev.target.closest('[data-tip]');
    let tipText = '';
    if (el) tipText = el.dataset.tip || '';
    if (!tipText) {
      // 表格里被截断省略的单元格：悬停显示完整文本（已有 title 的交给原生提示）
      const cell = ev.target.closest && ev.target.closest('.table-wrap td, .table-wrap th');
      if (cell && !cell.title && !cell.querySelector('input,button,select,textarea') && cell.scrollWidth > cell.clientWidth + 1) {
        tipText = (cell.textContent || '').replace(/\s+/g, ' ').trim();
      }
    }
    if (!tipText) return;
    // 悬停标题首行去掉按钮名里的省略号（“续写蓝图…”这类只是动作会开弹框，不是内容被截断）
    const tipLines = String(tipText).split('\n');
    if (tipLines.length) tipLines[0] = tipLines[0].replace(/…+$/, '').replace(/\s+$/, '');
    const text = tipLines.join('\n');
    clearTimeout(_gtipTimer);
    _gtipTimer = setTimeout(() => {
      _gtip.textContent = text;
      _gtip.classList.add('show');
      const r = _gtip.getBoundingClientRect();
      _gtip.style.left = Math.max(8, Math.min(window.innerWidth - r.width - 10, _mx + 16)) + 'px';
      _gtip.style.top = Math.max(8, Math.min(window.innerHeight - r.height - 10, _my + 18)) + 'px';
    }, 350);
  });
  document.addEventListener('mouseout', (ev) => {
    if (ev.target.closest && (ev.target.closest('[data-tip]') || ev.target.closest('.table-wrap td, .table-wrap th'))) {
      clearTimeout(_gtipTimer);
      _gtip.classList.remove('show');
    }
  });
  document.addEventListener('click', () => { clearTimeout(_gtipTimer); _gtip.classList.remove('show'); });
  document.addEventListener('focusin', (ev) => {
    const el = ev.target && ev.target.closest && ev.target.closest('[data-tip]');
    const tipText = el ? el.dataset.tip || '' : '';
    if (!tipText) return;
    clearTimeout(_gtipTimer);
    _gtip.textContent = tipText;
    _gtip.classList.add('show');
    const r0 = el.getBoundingClientRect();
    const r = _gtip.getBoundingClientRect();
    _gtip.style.left = Math.max(8, Math.min(window.innerWidth - r.width - 10, r0.left)) + 'px';
    _gtip.style.top = Math.max(8, Math.min(window.innerHeight - r.height - 10, r0.bottom + 8)) + 'px';
  });
  document.addEventListener('focusout', () => { clearTimeout(_gtipTimer); _gtip.classList.remove('show'); });
}

let current = 'service';
let timers = [];
let snapCache = null;
let selectedModel = null;
let curBook = '';
let nvDetail = null;
let nvRootDir = '';
let nvSelCard = '';
let nvCardChecked = new Set();
let nvSelCh = '';
let nvSelPlanNo = null;
let nvPlanPack = null;
let nvPlanNoteBase = '';
let nvChDesc = true;
let nvArchived = false;
let nvBooksCache = [];
let listSelBook = '';
let pendingCastBook = '';
let nvDetailOpen = false;
let nvTimeline = null;
let nvTimelineDirty = false;
let nvTlZoom = 1;
let nvTlTableOpen = false;
try { nvTlTableOpen = localStorage.getItem('sb_tl_table_open') === '1'; } catch (e) {}
let tlSplitPct = 50;
try {
  const v = parseFloat(localStorage.getItem('sb_tl_split_pct') || '50');
  if (Number.isFinite(v)) tlSplitPct = Math.max(20, Math.min(80, v));
} catch (e) {}
// CHG-023 情感线子页签状态（镜像时间线）：nvEmotion＝emotion_view 派生视图 {version,have,frontier,lines}
let nvEmotion = null;
let nvEmotionDirty = false;
let nvEmZoom = 1;
let nvEmTableOpen = false;
try { nvEmTableOpen = localStorage.getItem('sb_em_table_open') === '1'; } catch (e) {}
let emSplitPct = 50;
try {
  const v = parseFloat(localStorage.getItem('sb_em_split_pct') || '50');
  if (Number.isFinite(v)) emSplitPct = Math.max(20, Math.min(80, v));
} catch (e) {}
// CHG-024 实力体系子页签状态（镜像情感线）：nvPower＝power_view 派生视图 {version,have,frontier,dimensions,chars,factions,changes}
let nvPower = null;
let nvPowerDirty = false;
let nvPwZoom = 1;
let nvPwTableOpen = false;
try { nvPwTableOpen = localStorage.getItem('sb_pw_table_open') === '1'; } catch (e) {}
let pwSplitPct = 50;
try {
  const v = parseFloat(localStorage.getItem('sb_pw_split_pct') || '50');
  if (Number.isFinite(v)) pwSplitPct = Math.max(20, Math.min(80, v));
} catch (e) {}
// REQ-006 自动提取一次：记住本轮已对哪本书发起过（plan 就绪且维度已定义而变化缺→force=false 一次；后端幂等门兜底）
let nvPwAutoBook = '';
// CHG-025/027 流程视图状态：nvPipeline＝novel_pipeline 只读投影 {version,nodes,edges}（与书无关，全局一份）；nvPromptCache＝提示词列表缓存（弹框标签/编辑器入口用）
let nvPipeline = null;
let nvPromptCache = null;
// CHG-027：本次会话最近进入过详情的书（节点弹框「跳到操作入口」的依赖上下文；没进过书则跳转入口禁用）
let nvLastBook = '';
// REQ-006 自动提取一次：记住本轮已对哪本书发起过（开书/导入后 plan 就绪且情感线缺→force=false 一次；后端幂等门兜底）
let nvEmoAutoBook = '';
let nvJobWasBusy = false;
// QCK-293 分段导入：▶ 继续按钮的显隐状态（当前详情书有没有停在闸上的断点＋闸文案）。
let nvGateBook = '';
let nvGateMsg = '';
// 蓝图保存后先跑年龄复核；「按新蓝图校准章节计划」确认框延后到该作业完成再弹（作业单槽互斥）。存待弹框对应的书名，空串＝没有待弹的框。
let nvPendingPlanAlign = '';
let nvJobWatchSeq = 0;
let nvAsking = false;
let nvAskCooldown = 0;
let stJobWasBusy = false;
let wizJobWasBusy = false;
let curLogKey = '';
let stAllRows = [];
let stSelected = new Set();
let stViewingId = '';
let stPage = 1;
const ST_PAGE_SIZE = 150;
let stCachedRows = null;
let stCachedMtime = -1;
let stCurrentMtime = -1;
let logSources = [];
let benchTimer = null;

// ---------- 人物表编辑状态 ----------
let castFile = '';
let castBook = ''; // QCK-302：当前内存人物表属于哪本书（''=无）；跨书入口必须重载

// BEGIN-QCK302-LOGIC —— 纯逻辑（不碰 DOM），供 app/tests/qck302-logic.test.mjs 提取脱敏单测
// 串书守卫：fac/items 等入口能否直接用内存渲染；无表或内存归属≠当前书都必须重载。
function needCastReload(castFile, castBook, curBook) {
  return !castFile || castBook !== curBook;
}
// END-QCK302-LOGIC
let castObj = null;
let castPeople = []; // [{orig, name, age, kinds, aliases, generic}]
let castEdges = [];
let castDirty = false;
let castPeopleDirty = false;
let castEdgesDirty = false;
let castSelP = new Set();
let castSelE = new Set();
let castRelPerson = ''; // 关系表当前筛选人物
let castRelRole = 'a'; // 当前人物固定为甲(a)还是乙(b)
let castExpandedPairs = new Set(); // 关系表已展开的多层关系对（键＝无序对字符串）
let castFedgeExpanded = new Set(); // CHG-015 T-002：势力关系表已展开依据的行号（键＝行下标）
// CHG-008 T-005：势力面板状态（cast_view 势力扩展块镜像 + 编辑态）
let castFactions = []; // [{orig, name, aliases, type, parent, desc, cues}]（cues 用｜隔开的编辑串）
let castFedges = []; // [{orig, a, b, rel, cues}]
let castFacDirty = false;
let castFacNote = '';
let castFacNoteDirty = false;
let castFacExists = false;
let fdPending = false; // CHG-033：势力去重提案未决（徽标与弹框入口判据）
let fdGroups = []; // [{std, merged:[], why}] 当前 pending 组
let fdNewPeople = false; // pending 随附已算好的归属（导入场景：确认后照绑）
let castFacWarnings = [];
let castFacDerived = {}; // 人物标准名 -> [势力标准名…]（core 按当前故事日折叠好）
let castFacEvents = {}; // 人物标准名 -> [归属事件…]（{f,act,no,day,cue,src}）
let castFacClock = { day: 0, no: 0 }; // cast_view 回传的折叠时点，本地重折用同一口径
let castSelF = new Set();
let castSelFE = new Set();
// CHG-013 T-002：双击势力行/图节点钻取——人物表按「当前故事日推导归属含该势力」过滤（势力标准名，空＝不过滤）
let castAffilFilter = '';
// CHG-012 T-004：物品面板状态（cast_view 物品扩展块镜像 + 编辑态）
let castItems = []; // [{orig, name, cat, grade, qty, state, where, holders, ownerType, ownerName, desc, pos, rank, note, events:[…]}]（holders 用、隔开编辑串）
let castItemsRaw = []; // 盘上原行引用（与 castItemsCurrent 同序，供「明」弹框定位折叠行）
let castItemsCurrent = []; // core 按当前故事日折叠的展示行（盘上口径，只读）
let itemsDirty = false;
let castItemsNote = '';
let castItemsNoteDirty = false;
let castItemsExists = false;
let castItemsWarnings = [];
let castItemsOwnerRecheck = []; // QCK-313：cast_view 装载只读对账（owner 类型×名字错配警告，只显不改）
let itemsBagFilter = ''; // 人物「包」按钮带来的持有者过滤（空＝不过滤）
let castSelI = new Set();
// QCK-335：装备栏面板状态（cast_view 槽位扩展块镜像 + 编辑态；man 标记随载荷交 core 保护）
let castSlots = []; // [{orig, name, cap, src, note, who(、隔开编辑串), man}]
let castSlotExc = []; // [{orig, who, slot, cap, man}]
let castSlotOcc = []; // [{orig, who, slot, state, item, man}]
let castSlotsExists = false;
let castSlotsNote = '';
let castSlotsNoteDirty = false;
let castSlotsWarnings = [];
let castSlotsViewText = '';
let castSlotsPreview = null; // 重提预览合并表（slots_preview 键，无＝null）
let slotsDirty = false;
let slotsPersonFilter = ''; // 装备栏当前选中人物（标准名，空＝取第一人）
let slotsSel = new Set(); // 定义表选中行（删选中用）
let slotsExcExpanded = new Set(); // 定义表已展开例外子表的行号
// CHG-012：物品受控词表（与 core ITEM_* 同款，词表外由 core 落回）
const ITEM_CATS_UI = ['器物', '装备', '消耗品', '名册', '身体部位', '其他'];
const ITEM_WHERES_UI = ['背包', '装备', '存放', '在外'];
const ITEM_STATES_UI = ['完好', '使用中', '磨损', '损坏', '耗尽', '封存', '遗失'];
const ITEM_POS_UI = ['贯穿', '重要', '普通', '可有可无'];
const ITEM_ACTS_UI = ['获得', '消耗', '补充', '使用', '停用', '装备', '卸下', '磨损', '修复', '转移', '封存', '遗失', '借取', '归还', '入册', '除册', '受损', '痊愈'];
// layer：1=第一关系 2=第二 3=第三；缺省/非法值按 1，前端只夹取显示，不做判层语义。
const castLayerClamp = (v) => Math.min(3, Math.max(1, Number(v) || 1));

// ---------------------------------------------------------------- 通用 UI

function toast(msg, ok = true) {
  const t = $('toast');
  t.textContent = msg;
  t.className = 'toast show ' + (ok ? '' : 'bad');
  clearTimeout(t._h);
  t._h = setTimeout(() => (t.className = 'toast'), ok ? 3400 : 6500);
}

let _modalOpen = false;
let _modalActive = 0;
const MODAL_ICONS = {
  '取消': 'close', '确定': 'tick', '关闭': 'close', '写入正文': 'save', '丢弃本章': 'del',
  '按我答的写': 'tick', '都不问，直接写': 'play_', '打开安装向导': 'external',
  '重新读取': 'refresh', '删': 'del', '回导': 'snapback', '回到这里': 'snapback', '按蓝图生成计划': 'save',
};

// 所有弹框都是独立的系统窗口（不再用盖住主界面的遮罩层）
function modal(title, bodyHtml, buttons, opts = {}) {
  return new Promise(async (resolve) => {
    _modalActive++;
    let finished = false;
    const finish = (v) => {
      if (finished) return;
      finished = true;
      _modalActive = Math.max(0, _modalActive - 1);
      resolve(v);
    };
    const id = 'd' + Date.now() + Math.random().toString(36).slice(2, 7);
    // 只有一个「关闭」按钮的只读弹框不显示底部按钮栏（标题栏 X 或 Esc 关闭）
    const useButtons = buttons.length === 1 && buttons[0].label === '关闭' ? [] : buttons;
    const payloadButtons = useButtons.map((b) => {
      const ic = MODAL_ICONS[b.label];
      const svg = b.iconSvg || (ic && ICONS[ic] ? ICONS[ic] : '');
      return {
        label: b.label,
        value: b.value === undefined ? null : b.value,
        cls: b.cls || 'btn-ghost',
        collectKind: b.collectKind || null,
        iconSvg: svg,
      };
    });
    const theme = document.documentElement.dataset.theme || 'dark';
    const width = opts.width || 760;
    const height = opts.height || 560;
    const r = await call('dialog_open', {
      id, title, html: bodyHtml, buttons: payloadButtons, theme, width, height, script: opts.script || '',
      footerCheck: opts.footerCheck || null,
    });
    if (!r || !r.ok) {
      toast('打开弹框失败：' + ((r && r.msg) || ''), false);
      finish(null);
      return;
    }
    // QCK-318 看门狗：dialog_open 只建窗不显示，握手回执（dialog_result.loaded）迟迟不到
    // ＝WebKit 首帧竞态灰窗：2500ms rekick（重显＋reload 自愈，仅一次），6000ms 仍未 loaded
    // 则关窗＋toast＋finish(null)，不再留死灰窗。loaded=true 后本分支不再触发。
    const t0 = Date.now();
    let rekicked = false;
    const timer = setInterval(async () => {
      const res = await call('dialog_result', { id }).catch(() => null);
      if (!res) return;
      if (res.events && res.events.length && opts.onEvent) {
        res.events.forEach((e) => {
          try { opts.onEvent(e.action, e.payload || {}); } catch (err) {}
        });
      }
      if (res.ready) {
        clearInterval(timer);
        call('dialog_close', { id }).catch(() => {});
        finish(res.value === undefined ? null : res.value);
      } else if (res.closed) {
        clearInterval(timer);
        call('dialog_close', { id }).catch(() => {});
        finish(null);
      } else if (res.ok && !res.loaded) {
        const now = Date.now();
        if (!rekicked && now - t0 > 2500) {
          rekicked = true;
          call('dialog_rekick', { id }).catch(() => {});
        } else if (rekicked && now - t0 > 6000) {
          clearInterval(timer);
          call('dialog_close', { id }).catch(() => {});
          toast('弹框加载失败，请重试', false);
          finish(null);
        }
      }
    }, 120);
  });
}

function confirmBox(title, msg) {
  const body = `<p class="modal-msg">${esc(msg).replace(/\n/g, '<br>')}</p>`;
  return modal(title, body, [
    { label: '取消', value: false, cls: 'btn-ghost' },
    { label: '确定', value: true, cls: 'btn-primary' },
  ], { width: 560, height: 280 });
}

function fmtCacheBytes(n) {
  const v = Number(n) || 0;
  if (v < 1024) return `${v} B`;
  if (v < 1024 * 1024) return `${(v / 1024).toFixed(1)} KB`;
  return `${(v / 1024 / 1024).toFixed(1)} MB`;
}

function confirmDeleteBox(title, msg) {
  const body = `<p class="modal-msg">${esc(msg).replace(/\n/g, '<br>')}</p>`;
  return modal(title, body, [
    { label: '取消', value: false, cls: 'btn-ghost' },
    { label: '确定', value: true, cls: 'btn-primary', collectKind: 'delete_confirm' },
  ], { width: 560, height: 300, footerCheck: { id: 'dlg_hard', label: '彻底删除（不进回收站，删除后无法还原）' } });
}

function formBox(title, fields, boxOpts = {}) {
  const visFields = fields.filter((f) => {
    if (!f.dep) return true;
    const dep = fields.find((x) => x.key === f.dep);
    return !!(dep && dep.value);
  });
  const singleText = visFields.length === 1 && visFields[0].type === 'textarea';
  const html = fields
    .map((f) => {
      const id = 'mf_' + f.key;
      const attr =
        (f.tip ? ` title="${esc(f.tip)}"` : '') +
        (f.dep ? ` data-dep="${esc(f.dep)}"` : '') +
        (visFields.includes(f) ? '' : ' hidden');
      if (f.type === 'textarea')
        return `<label class="mf${singleText ? ' fill-edit' : ''}"${attr}><span>${esc(f.label)}</span><textarea id="${id}" rows="${f.rows || 4}" placeholder="${esc(f.placeholder || '')}">${esc(f.value || '')}</textarea></label>`;
      if (f.type === 'switch')
        return `<label class="mf switch"${attr}><span>${esc(f.label)}</span><span class="sw"><input type="checkbox" id="${id}" ${f.value ? 'checked' : ''}><span class="sw-track"></span></span></label>`;
      if (f.type === 'check')
        return `<label class="mf check"${attr}><input type="checkbox" id="${id}" ${f.value ? 'checked' : ''}><span>${esc(f.label)}</span></label>`;
      if (f.type === 'select') {
        const opts = (f.options || [])
          .map((o) => {
            const v = typeof o === 'string' ? o : o.value;
            const l = typeof o === 'string' ? o : o.label;
            return `<option value="${esc(v)}" ${String(v) === String(f.value ?? '') ? 'selected' : ''}>${esc(l)}</option>`;
          })
          .join('');
        return `<label class="mf"${attr}><span>${esc(f.label)}</span><select id="${id}">${opts}</select></label>`;
      }
      return `<label class="mf"${attr}><span>${esc(f.label)}</span><input id="${id}" type="${f.type || 'text'}" value="${esc(f.value || '')}" placeholder="${esc(f.placeholder || '')}"></label>`;
    })
    .join('');
  const hasTextarea = visFields.some((f) => f.type === 'textarea');
  const rows = singleText ? Math.max(6, Number(visFields[0].rows || 16)) : 0;
  // CHG-016：可选说明文字区（boxOpts.hint，纯文本按行转 <br>），放在字段前；无 hint＝行为不变
  const hintHtml = boxOpts.hint ? `<p class="modal-msg">${esc(boxOpts.hint).replace(/\n/g, '<br>')}</p>` : '';
  const height = singleText
    ? Math.max(360, Math.min(800, 240 + rows * 22))
    : Math.min(760, 260 + visFields.length * 64 + (hasTextarea ? 140 : 0) + (hintHtml ? 96 : 0));
  return modal(title, hintHtml + html, [
    { label: '取消', value: null, cls: 'btn-ghost' },
    { label: '确定', cls: 'btn-primary', collectKind: 'mf' },
  ], { width: 760, height, script: boxOpts.script || '' });
}

// ---------------------------------------------------------------- CHG-031 模块显隐与侧栏回收站（纯前端，后端零改动）
let modulesHidden = []; // 被移入回收站的模块 id（软件级持久化 sb_modules_hidden）；缺省/非法＝[]＝全 active 零回归
try { modulesHidden = parseHiddenList(localStorage.getItem('sb_modules_hidden')); } catch (e) { modulesHidden = []; }
function saveModulesHidden() { try { localStorage.setItem('sb_modules_hidden', JSON.stringify(modulesHidden)); } catch (e) {} }
let nvSlotBusy = false, stSlotBusy = false; // CHG-031 C6 双槽 busy 机械快照（由 1s 轮询 checkNovelJob/checkStyleJob 刷新，不改既有行为）
function moduleJobBusy() { return { novel: nvSlotBusy, style: stSlotBusy }; }

function renderNav() {
  const act = activePages(PAGES, modulesHidden); // CHG-031：只渲 active，hidden 不渲导航
  $('nav').innerHTML =
    act.map(
      (p) =>
        `<button class="nav-btn${p.id === current ? ' on' : ''}" data-id="${p.id}" data-tip="右键或拖到回收站可隐藏" title="${esc(p.name)}">` +
        `<span class="nav-ico">${NAV_ICONS[p.id] || ''}</span>` +
        `<span class="nav-name">${esc(p.name)}</span>` +
        `</button>`
    ).join('') +
    `<button class="nav-btn nav-add" id="nav-add" title="添加模块（预留扩展位）">` +
    `<span class="nav-ico"><svg viewBox="0 0 24 24"><path d="M12 5v14M5 12h14"/></svg></span>` +
    `<span class="nav-name">添加模块</span></button>`;
  document.querySelectorAll('#nav .nav-btn[data-id]').forEach((b) => {
    b.addEventListener('click', () => showPage(b.dataset.id));
    b.addEventListener('contextmenu', (ev) => {
      ev.preventDefault();
      ev.stopPropagation(); // 压过 document 级 contextmenu 关闭逻辑（:8688 域）
      openNavCtxMenu(ev.clientX, ev.clientY, b.dataset.id);
    });
  });
  const add = $('nav-add');
  if (add) add.addEventListener('click', async () => {
    await modal('添加模块', `<p class="modal-msg">这里预留给模块登记契约：ModuleSpec＋页面容器＋loadPage 钩子＋可选后端命令。<br><br>当前版本所有可用模块已列在上方（被隐藏的模块可在下方回收站还原）；扩展机制另立项，暂不支持在这里添加模块。</p>`, [{ label: '关闭', value: 1, cls: 'btn-primary' }]);
  });
  const nav = $('nav');
  if (nav) {
    if (!nav.dataset.scrollBound) { // CHG-031：renderNav 可重入（隐藏/还原后重渲），scroll 监听只绑一次
      nav.dataset.scrollBound = '1';
      nav.addEventListener('scroll', updateNavScroll, { passive: true });
    }
    updateNavScroll();
  }
  renderRecycle();
}

function openNavCtxMenu(x, y, id) {
  const pop = $('ctx-menu');
  const p = PAGES.find((pp) => pp.id === id);
  if (!pop || !p) return;
  const blocked = hideBlockedByJob(id, moduleJobBusy()); // C6：任务跑时置灰
  pop.innerHTML =
    `<button type="button" class="sel-item ctx-item" data-ctx="hide"${blocked ? ' disabled' : ''} title="${blocked ? '任务运行中，暂不可隐藏' : '移入回收站（只收导航入口，后端服务不受影响）'}"><span class="ctx-ico">${ICONS.del || ''}</span><span>移入回收站</span></button>`;
  pop.classList.remove('hidden');
  const w = pop.offsetWidth;
  const h = pop.offsetHeight;
  pop.style.left = Math.max(8, Math.min(window.innerWidth - w - 8, x)) + 'px';
  pop.style.top = Math.max(8, Math.min(window.innerHeight - h - 8, y)) + 'px';
  pop.querySelectorAll('[data-ctx]').forEach((b) =>
    b.addEventListener('click', (ev) => {
      ev.stopPropagation();
      closeCtxMenu();
      hideModuleUI(id);
    })
  );
}

function hideModuleUI(id) {
  const p = PAGES.find((x) => x.id === id);
  if (!p) return false;
  if (modulesHidden.includes(id)) return false; // 幂等：已在回收站
  if (hideBlockedByJob(id, moduleJobBusy())) { toast('任务运行中，暂不可隐藏', true); return false; } // C6 守卫入口（右键/拖动共用）
  modulesHidden = hideModule(modulesHidden, id);
  saveModulesHidden();
  if (current === id) {
    const nx = nextVisibleOnHide(activePages(PAGES, modulesHidden), id);
    if (nx) showPage(nx); // C5：current 被隐藏→切 active 第一个；无 active 兜底＝保留当前页容器、导航空
  } else {
    const pg = $('page-' + id);
    if (pg) pg.classList.add('hidden'); // 隐藏＝只移除导航入口与页面访问；后端服务/数据/timers 不动
  }
  renderNav();
  applyButtonLayouts();
  toast(`已移入回收站：${p.name}（后端服务不受影响）`, true);
  return true;
}

function restoreModuleUI(id) {
  if (!modulesHidden.includes(id)) return false;
  modulesHidden = restoreModule(modulesHidden, id); // 还原不受任务与自带标志限制
  saveModulesHidden();
  renderNav();
  applyButtonLayouts();
  const p = PAGES.find((x) => x.id === id);
  toast(`已还原：${(p && p.name) || id}`, true);
  return true;
}

function deleteModuleUI(id) {
  // CHG-031 第一步：无用户自建模块对象，删除路径仅留守卫接口（双闸：回收站不渲染删除钮＋此处守卫拒）。自带恒拒。
  if (!canDeleteModule(PAGES, id)) { toast('自带模块不可删除，可还原', true); return false; }
  return false; // 真删除属第二步（用户自建模块，§7.6 弹窗列清＋先挪不 rm），第一步不触发
}

function renderRecycle() {
  const list = $('recycle-list');
  const badge = $('recycle-count');
  if (badge) { badge.textContent = String(modulesHidden.length); badge.classList.toggle('zero', modulesHidden.length === 0); }
  if (!list) return;
  const hid = PAGES.filter((p) => modulesHidden.includes(p.id));
  list.innerHTML = hid.length
    ? hid.map((p) =>
        `<div class="recycle-item" data-id="${p.id}"><span class="nav-ico">${NAV_ICONS[p.id] || ''}</span><span class="recycle-label" title="${esc(p.name)}">${esc(p.name)}</span>` +
        `<button type="button" class="ibtn ibtn-sm" data-rc="restore" data-id="${p.id}" data-tip="还原到左侧导航\n\n只恢复入口，后端服务全程未动" title="还原" aria-label="还原 ${esc(p.name)}">${ICONS.snapback || ''}</button></div>`
      ).join('')
    : '<div class="recycle-empty small muted">回收站是空的</div>'; // 计数 0 仍可展开（空态）
  list.querySelectorAll('[data-rc="restore"]').forEach((b) =>
    b.addEventListener('click', (ev) => { ev.stopPropagation(); restoreModuleUI(b.dataset.id); })
  );
}

function initRecycleBin() {
  const head = $('recycle-head');
  const list = $('recycle-list');
  if (!head || !list) return;
  let saved = '0';
  try { saved = localStorage.getItem('sb_recycle_open') || '0'; } catch (e) {}
  const apply = (open) => {
    list.classList.toggle('hidden', !open);
    head.setAttribute('aria-expanded', open ? 'true' : 'false');
    head.dataset.tip = open ? '折叠回收站\n\n收起已隐藏模块列表' : '展开回收站\n\n查看并还原已隐藏模块；把左侧模块拖到这里也可隐藏';
  };
  apply(saved === '1');
  head.addEventListener('click', () => {
    const next = list.classList.contains('hidden');
    apply(next);
    try { localStorage.setItem('sb_recycle_open', next ? '1' : '0'); } catch (e) {}
  });
  renderRecycle();
}

function updateNavScroll() {
  const nav = $('nav');
  if (!nav) return;
  nav.classList.toggle('scrollable', nav.scrollHeight > nav.clientHeight + 2);
  nav.classList.toggle('at-top', nav.scrollTop <= 1);
  nav.classList.toggle('at-bottom', nav.scrollTop + nav.clientHeight >= nav.scrollHeight - 2);
}

function showPage(id) {
  current = id;
  const p = PAGES.find((x) => x.id === id) || PAGES[0];
  document.querySelectorAll('.nav-btn').forEach((x) => x.classList.toggle('on', x.dataset.id === id));
  $('page-title').textContent = p.name;
  const _sub = $('page-sub'); if (_sub) _sub.textContent = p.sub;
  PAGES.forEach((pg) => $('page-' + pg.id).classList.toggle('hidden', pg.id !== id));
  document.querySelector('.main').scrollTop = 0;
  timers.forEach((t) => clearInterval(t));
  timers = [];
  loadPage(id);
  applyButtonLayouts();
  setTimeout(ensureTableResize, 30);
}

function loadPage(id) {
  if (id === 'service') {
    refreshService();
    timers.push(setInterval(refreshService, 3000));
  } else if (id === 'novel') {
    loadNovel();
  } else if (id === 'style') {
    loadStyleTab();
  } else if (id === 'comfy') {
    refreshComfy();
    timers.push(setInterval(refreshComfy, 1500));
  } else if (id === 'opencode') {
    refreshOpencode();
    timers.push(setInterval(refreshOpencode, 2000));
  } else if (id === 'sillytavern') {
    refreshSt();
    timers.push(setInterval(refreshSt, 2000));
  } else if (id === 'logs') {
    loadLogSources();
    timers.push(setInterval(() => { if ($('log-auto').checked) loadLog(); }, 2000));
  } else if (id === 'wizard') {
    loadWizard();
    timers.push(setInterval(checkWizardJob, 1000));
  }
}

function setRing(id, txtId, frac) {
  const c = document.getElementById(id);
  const t = document.getElementById(txtId);
  const f = Math.max(0, Math.min(1, frac || 0));
  if (c) {
    const L = 2 * Math.PI * 18;
    c.style.strokeDasharray = L.toFixed(1);
    c.style.strokeDashoffset = (L * (1 - f)).toFixed(1);
    c.classList.toggle('hot', f >= 0.9);
  }
  if (t) t.textContent = Math.round(f * 100) + '%';
}

function paintSidebar(d) {
  const g = (d.gpu.gpus || [])[0];
  if (g) {
    const pct = g.total_mib ? (g.used_mib / g.total_mib) * 100 : 0;
    $('side-vram-text').textContent = `${fmt(g.used_mib)} / ${fmt(g.total_mib)} MiB`;
    $('side-vram-fill').style.width = pct.toFixed(1) + '%';
    $('side-vram-fill').classList.toggle('hot', pct >= 90);
    $('side-gpu-name').textContent = g.name + ' · 空闲 ' + fmt(g.free_mib) + ' MiB';
    $('side-backend').textContent = g.backend;
    $('dot-gpu').className = 'dot ok';
    setRing('ring-vram', 'ring-vram-pct', pct / 100);
    if ($('top-vram')) $('top-vram').textContent = `${pct.toFixed(0)}% · 剩 ${(g.free_mib / 1024).toFixed(1)} GiB`;
  } else {
    $('side-gpu-name').textContent = d.gpu.note || '探不到显卡';
    $('dot-gpu').className = 'dot bad';
    $('side-vram-text').textContent = '—';
    setRing('ring-vram', 'ring-vram-pct', 0);
    if ($('top-vram')) $('top-vram').textContent = '—';
  }
  const rt = d.gpu.ram_total_mib || 0;
  const ru = d.gpu.ram_used_mib || 0;
  if (rt > 0) {
    const rp = (ru / rt) * 100;
    $('side-ram-text').textContent = `${fmt(ru)} / ${fmt(rt)} MiB`;
    $('side-ram-fill').style.width = rp.toFixed(1) + '%';
    $('side-ram-fill').classList.toggle('hot', rp >= 90);
    $('side-ram-note').textContent = `系统内存 · 可用 ${fmt(Math.max(0, rt - ru))} MiB · 占用 ${rp.toFixed(0)}%`;
    setRing('ring-ram', 'ring-ram-pct', rp / 100);
    if ($('top-ram')) $('top-ram').textContent = `${rp.toFixed(0)}% · 剩 ${((Math.max(0, rt - ru)) / 1024).toFixed(1)} GiB`;
  } else {
    $('side-ram-text').textContent = '—';
    $('side-ram-note').textContent = '读不到内存信息';
    setRing('ring-ram', 'ring-ram-pct', 0);
    if ($('top-ram')) $('top-ram').textContent = '—';
  }
  const cpu = d.cpu || {};
  if (cpu.percent != null) {
    const cp = Number(cpu.percent || 0);
    $('side-cpu-text').textContent = cp.toFixed(0) + '%';
    $('side-cpu-fill').style.width = Math.min(100, cp).toFixed(1) + '%';
    $('side-cpu-fill').classList.toggle('hot', cp >= 90);
    $('side-cpu-note').textContent = `${cpu.cores || '?'} 核 ${cpu.threads || '?'} 线程 · ${(cpu.model || 'CPU').slice(0, 28)}`;
    setRing('ring-cpu', 'ring-cpu-pct', cp / 100);
    if ($('top-cpu')) $('top-cpu').textContent = `${cp.toFixed(0)}%`;
  } else if ($('top-cpu')) $('top-cpu').textContent = '—';
}

// QCK-287：侧栏资源读数的全局刷新链。走轻量 op side_stats（只算 cpu/gpu，不做 snapshot 重活）。
// 单次失败（后端 fail、结构缺失、调用异常）只跳过本轮绘制，不炸界面、不停定时器。
async function refreshSideStats() {
  try {
    const d = await call('side_stats', {});
    if (d && d.ok && d.gpu && d.cpu) paintSidebar(d);
  } catch (e) { /* 忽略本轮，下一轮再试 */ }
}

function applySub(key, val) {
  const bar = document.querySelector(`.subtabs[data-subs="${key}"]`);
  if (!bar) return;
  bar.querySelectorAll('.subtab').forEach((b) => b.classList.toggle('on', b.dataset.sub === val));
  document.querySelectorAll(`[data-pane="${key}"]`).forEach((p) => p.classList.toggle('hidden', p.dataset.val !== val));
  if (key === 'm' && val === 'engines') loadEngines();
  const ca = document.getElementById('nv-sub-actions');
  if (ca) ca.classList.toggle('hidden', !(key === 'nv' && val === 'cast'));
  if (key === 'nv' && val === 'cast') loadNovelCastTab();
  // QCK-302：切 fac/items 前核对内存归属（castBook===当前书）才可直用内存，否则重载防串书
  if (key === 'nv' && val === 'fac') { if (castFile && !needCastReload(castFile, castBook, activeBook())) renderFactionEditors(); else loadNovelCastTab(); }
  if (key === 'nv' && val === 'items') { if (castFile && !needCastReload(castFile, castBook, activeBook())) renderItemsEditors(); else loadNovelCastTab(); }
  // QCK-335：装备栏子标签——同款内存归属核对，防串书
  if (key === 'nv' && val === 'slots') { if (castFile && !needCastReload(castFile, castBook, activeBook())) renderSlotsEditors(); else loadNovelCastTab(); }
  if (key === 'nv' && val === 'timeline') { if (!nvTimeline) loadNovelDetail(); else renderTimelineTab(); }
  if (key === 'nv' && val === 'emotion') { if (!nvEmotion) loadNovelDetail(); else renderEmotionTab(); }
  if (key === 'nv' && val === 'power') { if (!nvPower) loadNovelDetail(); else renderPowerTab(); }
  if (key === 'st' && val === 'tech') loadTechCards();
  setTimeout(ensureTableResize, 30);
}

// QCK-299：切换子页签的异步包装——离开人物表/势力页且有不保存改动时先确认；cast↔fac 互切不提示（同一保存入口）。
async function showSub(key, val) {
  if (key === 'nv') {
    const bar = document.querySelector('.subtabs[data-subs="nv"]');
    const on = bar && bar.querySelector('.subtab.on');
    const cur = on ? on.dataset.sub : '';
    if (['cast', 'fac', 'items', 'slots'].includes(cur) && !['cast', 'fac', 'items', 'slots'].includes(val) && (castDirty || castFacDirty || castFacNoteDirty)) {
      if (!(await confirmBox('有未保存的人物/势力改动', '切走不会丢，但保存前别关软件。确定切走？'))) return;
    }
  }
  applySub(key, val);
}

function initSubtabs() {
  document.querySelectorAll('.subtabs').forEach((bar) => {
    const key = bar.dataset.subs;
    bar.querySelectorAll('.subtab').forEach((btn) => btn.addEventListener('click', () => showSub(key, btn.dataset.sub)));
  });
}

function initSidebar() {
  const app = document.querySelector('.app');
  const btn = $('side-toggle');
  const apply = (collapsed) => {
    app.classList.toggle('side-collapsed', collapsed);
    btn.title = collapsed ? '展开侧栏' : '收起侧栏（仅显示图标）';
    btn.setAttribute('aria-label', collapsed ? '展开侧栏' : '收起侧栏');
    btn.setAttribute('aria-expanded', collapsed ? 'false' : 'true');
  };
  let saved = '';
  try { saved = localStorage.getItem('sb_side_collapsed') || ''; } catch (e) {}
  apply(saved === '1');
  btn.addEventListener('click', () => {
    const next = !app.classList.contains('side-collapsed');
    apply(next);
    try { localStorage.setItem('sb_side_collapsed', next ? '1' : '0'); } catch (e) {}
    setTimeout(updateNavScroll, 220);
  });
  window.addEventListener('resize', () => setTimeout(updateNavScroll, 50));
}

// ---------------------------------------------------------------- 按钮拖动排序（菜单 / 子标签 / 各按钮栏）
const BTN_DRAG_GROUP_SEL = '#nav, .subtabs, .btn-row, .ph-actions, .nv-sub-actions, .nv-detail-bar, .top-right';
const BTN_DRAG_ATTRS = ['id', 'data-id', 'data-sub', 'data-nv', 'data-nvact', 'data-nvcard', 'data-nvch', 'data-nvplan', 'data-st', 'data-cast', 'data-castrow', 'data-cm', 'data-oc', 'data-sta', 'data-wz', 'data-ic', 'data-log'];
let _btnDrag = null;
let _suppressBtnClick = false;

function btnDragKey(btn) {
  if (!btn) return '';
  if (btn.id) return '#' + btn.id;
  for (const a of BTN_DRAG_ATTRS) {
    if (a === 'id') continue;
    const k = a.slice(5).replace(/-([a-z])/g, (_, c) => c.toUpperCase());
    if (btn.dataset[k]) return a + '=' + btn.dataset[k];
  }
  for (const [k, v] of Object.entries(btn.dataset || {})) {
    if (!['tip', 'iconized'].includes(k) && v) return 'd-' + k + '=' + v;
  }
  return 't:' + ((btn.textContent || '').trim().slice(0, 30)) + '|' + (btn.title || '');
}

function btnGroupKey(group) {
  if (!group) return '';
  if (group.id === 'nav') return 'nav';
  if (group.classList.contains('subtabs')) return 'sub-' + (group.dataset.subs || [...document.querySelectorAll('.subtabs')].indexOf(group));
  if (group.id) return 'id-' + group.id;
  if (group.classList.contains('nv-detail-bar')) return 'nv-detail-bar';
  if (group.classList.contains('nv-sub-actions')) return 'nv-sub-actions';
  if (group.classList.contains('top-right')) return 'top-right';
  if (group.classList.contains('ph-actions')) {
    const page = (group.closest('.page') || {}).id || 'page';
    const h2 = group.closest('.panel') && group.closest('.panel').querySelector('h2');
    return 'ph-' + page + '-' + ((h2 && h2.textContent || '').trim() || 'x');
  }
  if (group.classList.contains('btn-row')) {
    const page = (group.closest('.page') || {}).id || 'page';
    const rows = [...document.querySelectorAll('#' + page + ' .btn-row')];
    return 'row-' + page + '-' + rows.indexOf(group);
  }
  return '';
}

function isDragButton(btn, group) {
  if (!btn || btn.tagName !== 'BUTTON' || !group) return false;
  if (btn.closest('[data-nodrag]')) return false;
  if (['nav-add', 'btn-layout-reset', 'side-toggle', 'nv-back'].includes(btn.id)) return false;
  if (group.id === 'nav' && !btn.dataset.id) return false;
  return true;
}

function getDragButtons(group) {
  if (!group) return [];
  return [...group.children].filter((el) => isDragButton(el, group));
}

function reorderButtonsInGroup(group, ordered) {
  if (!group || !ordered) return;
  const cur = getDragButtons(group);
  if (ordered.length !== cur.length || ordered.every((b, i) => b === cur[i])) return;
  const anchors = cur.map((b) => {
    const c = document.createComment('btn-slot');
    b.parentNode.insertBefore(c, b);
    b.remove();
    return c;
  });
  anchors.forEach((c, i) => {
    c.parentNode.insertBefore(ordered[i], c);
    c.remove();
  });
}

function saveButtonGroupOrder(group) {
  const key = btnGroupKey(group);
  if (!key) return;
  const keys = getDragButtons(group).map(btnDragKey).filter(Boolean);
  try { localStorage.setItem('sb_btn_order_' + key, JSON.stringify(keys)); } catch (e) {}
}

function applyButtonGroupOrder(group) {
  if (!group) return;
  const key = btnGroupKey(group);
  if (!key) return;
  let saved = [];
  try { saved = JSON.parse(localStorage.getItem('sb_btn_order_' + key) || '[]'); } catch (e) {}
  if (!Array.isArray(saved) || !saved.length) return;
  const cur = getDragButtons(group);
  if (cur.length < 2) return;
  const byKey = new Map(cur.map((b) => [btnDragKey(b), b]));
  const ordered = [];
  for (const k of saved) {
    const b = byKey.get(k);
    if (b && !ordered.includes(b)) ordered.push(b);
  }
  for (const b of cur) if (!ordered.includes(b)) ordered.push(b);
  reorderButtonsInGroup(group, ordered);
}

function applyButtonLayouts() {
  document.querySelectorAll(BTN_DRAG_GROUP_SEL).forEach((g) => {
    try { applyButtonGroupOrder(g); } catch (e) {}
  });
}

function clearButtonLayouts() {
  try {
    for (const k of Object.keys(localStorage)) {
      if (k.startsWith('sb_btn_order_')) localStorage.removeItem(k);
    }
  } catch (e) {}
}

function resetButtonLayouts() {
  clearButtonLayouts();
  location.reload();
}

function initButtonDrag() {
  document.addEventListener('mousedown', (ev) => {
    if (ev.button !== 0) return;
    const btn = ev.target && ev.target.closest && ev.target.closest('button');
    if (!btn || btn.disabled) return;
    const group = btn.parentElement && btn.parentElement.closest(BTN_DRAG_GROUP_SEL);
    if (!group || btn.parentElement !== group || !isDragButton(btn, group)) return;
    if (getDragButtons(group).length < 2) return;
    _btnDrag = {
      btn, group, startX: ev.clientX, startY: ev.clientY,
      dragging: false, ghost: null, target: null, offX: 0, offY: 0, moved: false, rcZone: null,
    };
    document.addEventListener('mousemove', onButtonDragMove);
    document.addEventListener('mouseup', onButtonDragUp, { once: true });
  });
  document.addEventListener('click', (ev) => {
    if (!_suppressBtnClick) return;
    _suppressBtnClick = false;
    ev.preventDefault();
    ev.stopPropagation();
  }, true);
  const rb = $('btn-layout-reset');
  if (rb) rb.addEventListener('click', async () => {
    if (!(await confirmBox('恢复默认按钮顺序', '把左侧菜单、子标签和各按钮栏恢复成默认顺序？'))) return;
    resetButtonLayouts();
  });
}

function onButtonDragMove(ev) {
  const d = _btnDrag;
  if (!d) return;
  const dx = ev.clientX - d.startX;
  const dy = ev.clientY - d.startY;
  if (!d.dragging && Math.hypot(dx, dy) < 6) return;
  if (!d.dragging) {
    d.dragging = true;
    d.btn.classList.add('btn-dragging');
    const r = d.btn.getBoundingClientRect();
    const ghost = d.btn.cloneNode(true);
    ghost.classList.add('btn-drag-ghost');
    ghost.style.position = 'fixed';
    ghost.style.left = r.left + 'px';
    ghost.style.top = r.top + 'px';
    ghost.style.width = r.width + 'px';
    ghost.style.height = r.height + 'px';
    ghost.style.margin = '0';
    ghost.style.pointerEvents = 'none';
    ghost.style.zIndex = '9999';
    document.body.appendChild(ghost);
    d.ghost = ghost;
    d.offX = ev.clientX - r.left;
    d.offY = ev.clientY - r.top;
    document.body.classList.add('btn-dragging-active');
  }
  ev.preventDefault();
  if (d.ghost) {
    d.ghost.style.left = (ev.clientX - d.offX) + 'px';
    d.ghost.style.top = (ev.clientY - d.offY) + 'px';
  }
  const el = document.elementFromPoint(ev.clientX, ev.clientY);
  const t = el && el.closest && el.closest('button');
  const nt = (t && t !== d.btn && t.parentElement === d.group && isDragButton(t, d.group)) ? t : null;
  if (d.target && d.target !== nt) d.target.classList.remove('btn-drop-target');
  d.target = nt;
  if (nt) nt.classList.add('btn-drop-target');
  // CHG-031 C3：nav 钮拖到回收站区→回收路由（复用既有拖动管线，不用 native draggable，避免与钮间排序冲突）
  if (d.group.id === 'nav') {
    const rc = (el && el.closest && el.closest('#recycle-zone')) || null;
    if (rc !== d.rcZone) {
      if (d.rcZone) d.rcZone.classList.remove('recycle-drop-on');
      d.rcZone = rc;
      if (rc) rc.classList.add('recycle-drop-on');
    }
    if (rc && d.target) { d.target.classList.remove('btn-drop-target'); d.target = null; }
  }
}

function onButtonDragUp(ev) {
  document.removeEventListener('mousemove', onButtonDragMove);
  const d = _btnDrag;
  _btnDrag = null;
  if (!d) return;
  if (d.ghost) d.ghost.remove();
  d.btn.classList.remove('btn-dragging');
  if (d.target) d.target.classList.remove('btn-drop-target');
  document.body.classList.remove('btn-dragging-active');
  const rcZone = d.rcZone;
  if (rcZone) rcZone.classList.remove('recycle-drop-on');
  if (!d.dragging) return;
  _suppressBtnClick = true;
  setTimeout(() => { _suppressBtnClick = false; }, 80);
  if (rcZone) { // CHG-031：松手在回收站区→移入回收站（守卫在 hideModuleUI 内），不走排序
    if (d.group.id === 'nav' && d.btn.dataset.id) hideModuleUI(d.btn.dataset.id);
    return;
  }
  if (!d.target || d.target === d.btn) return;
  const btns = getDragButtons(d.group);
  const from = btns.indexOf(d.btn);
  const over = btns.indexOf(d.target);
  if (from < 0 || over < 0) return;
  const rect = d.target.getBoundingClientRect();
  const cs = getComputedStyle(d.group);
  const vertical = d.group.id === 'nav' || cs.flexDirection === 'column' || cs.flexDirection === 'column-reverse';
  const after = vertical ? ev.clientY > rect.top + rect.height / 2 : ev.clientX > rect.left + rect.width / 2;
  const rest = btns.filter((b) => b !== d.btn);
  let insertAt = rest.indexOf(d.target) + (after ? 1 : 0);
  insertAt = Math.max(0, Math.min(rest.length, insertAt));
  rest.splice(insertAt, 0, d.btn);
  reorderButtonsInGroup(d.group, rest);
  saveButtonGroupOrder(d.group);
}

// 表头拖动改列宽（记住到 localStorage；双击拖柄恢复自动宽度）
function setupTableResize(table) {
  if (!table || table.dataset.resized === '1') return;
  const ths = [...table.querySelectorAll('thead th')];
  if (ths.length < 2 || table.offsetWidth === 0) return;
  const firstRow = table.querySelector('tbody tr');
  if (!firstRow || firstRow.querySelector('.empty')) return;
  const n = ths.length;
  // 固定列（如人物表「照字面」）：宽度固定成表头文字宽度，不参与拖动缩放
  const fixedPx = new Map();
  for (let i = 0; i < n; i++) {
    if (ths[i].classList.contains('col-fixed')) {
      fixedPx.set(i, Math.max(28, Number(ths[i].dataset.w) || ths[i].offsetWidth || 44));
      continue;
    }
    if (!ths[i].classList.contains('col-fixed-text')) continue;
    const cs = getComputedStyle(ths[i]);
    const fs = parseFloat(cs.fontSize) || 12;
    let tw = 0;
    for (const ch of (ths[i].textContent || '').trim()) tw += ch.charCodeAt(0) > 255 ? fs : fs * 0.62;
    const padL = parseFloat(cs.paddingLeft) || 0;
    const padR = parseFloat(cs.paddingRight) || 0;
    fixedPx.set(i, Math.max(44, Math.ceil(tw + padL + padR + 2)));
  }
  const minPx = new Map();
  for (let i = 0; i < n; i++) {
    if (fixedPx.has(i)) continue;
    const m = Number(ths[i].dataset.min || 0);
    if (m > 0) minPx.set(i, m);
  }
  // 初始比例：优先上次保存的比例；旧版 px 记录折算成比例；否则按当前渲染宽度归一化到 100%
  let pcts = null;
  try {
    const raw = JSON.parse(localStorage.getItem('sb_colw_' + table.id + (table.dataset.colver ? '_' + table.dataset.colver : '')) || 'null');
    if (Array.isArray(raw) && raw.length === n && raw.every((x) => Number(x) > 0)) {
      const sum = raw.reduce((a, b) => a + Number(b), 0) || 1;
      pcts = raw.map((x) => Number(x) / sum * 100);
    } else if (raw && typeof raw === 'object') {
      const ws = ths.map((th, i) => Math.max(20, Number(raw[i]) || th.offsetWidth || 1));
      const sum = ws.reduce((a, b) => a + b, 0) || 1;
      pcts = ws.map((w) => w / sum * 100);
    }
  } catch (e) {}
  if (!pcts) {
    if (table.dataset.equalCols === '1') {
      const tw0 = table.offsetWidth || 1;
      const flexIdx = ths.map((_th, i) => i).filter((i) => !fixedPx.has(i));
      let fixedTotal = 0;
      fixedPx.forEach((px) => (fixedTotal += px));
      let minTotal = 0;
      minPx.forEach((px) => (minTotal += px));
      const free = Math.max(1, tw0 - fixedTotal);
      const base = flexIdx.length ? Math.max(1, (free - minTotal) / flexIdx.length) : 0;
      const ws = ths.map((_th, i) => (fixedPx.has(i) ? 0 : (minPx.get(i) || 0) + base));
      const sum = ws.reduce((a, b) => a + b, 0) || 1;
      pcts = ws.map((w) => w / sum * 100);
    } else {
      const ws = ths.map((th, i) => Math.max(20, fixedPx.get(i) || th.offsetWidth || 0));
      const sum = ws.reduce((a, b) => a + b, 0) || 1;
      pcts = ws.map((w) => w / sum * 100);
    }
  }
  if (fixedPx.size) {
    const twAll = table.offsetWidth || 1;
    let fixedPct = 0;
    fixedPx.forEach((px) => (fixedPct += (px / twAll) * 100));
    let otherSum = 0;
    for (let i = 0; i < n; i++) if (!fixedPx.has(i)) otherSum += pcts[i];
    const avail = Math.max(10, 100 - fixedPct);
    for (let i = 0; i < n; i++) {
      if (fixedPx.has(i)) pcts[i] = (fixedPx.get(i) / twAll) * 100;
      else if (otherSum > 0) pcts[i] = (pcts[i] / otherSum) * avail;
    }
  }
  if (minPx.size) {
    const twAll = table.offsetWidth || 1;
    for (const [i, px] of minPx) {
      if (fixedPx.has(i)) continue;
      const need = Math.min(100, px / twAll * 100);
      if (pcts[i] >= need - 0.001) continue;
      const deficit = need - pcts[i];
      pcts[i] = need;
      const donors = [];
      for (let k = 0; k < n; k++) if (k !== i && !fixedPx.has(k)) donors.push(k);
      const spare = donors.reduce((a, k) => a + Math.max(0, pcts[k] - (minPx.get(k) || 0) / twAll * 100), 0);
      if (spare > 0) {
        for (const k of donors) {
          const s = Math.max(0, pcts[k] - (minPx.get(k) || 0) / twAll * 100);
          pcts[k] -= deficit * s / spare;
        }
      }
    }
  }
  const cg = document.createElement('colgroup');
  table.insertBefore(cg, table.firstChild);
  const cols = ths.map((th, i) => {
    const col = document.createElement('col');
    cg.appendChild(col);
    if (fixedPx.has(i)) {
      col.style.width = fixedPx.get(i) + 'px';
      return { col, th, pct: pcts[i], fixed: true };
    }
    col.style.width = pcts[i].toFixed(3) + '%';
    const rz = document.createElement('div');
    rz.className = 'col-resizer';
    rz.title = '拖动改列宽，双击恢复自动';
    th.appendChild(rz);
    const minPctOf = (idx, tw) => {
      const base = (idx === 0 || ths[idx].querySelector('input[type=checkbox]')) ? 26 : 42;
      return Math.max(base, minPx.get(idx) || 0) / (tw || 1) * 100;
    };
    rz.addEventListener('mousedown', (ev) => {
      ev.preventDefault();
      ev.stopPropagation();
      const startX = ev.clientX;
      const tw2 = table.offsetWidth || 1;
      const start = cols.map((c) => c.pct);
      rz.classList.add('drag');
      const move = (e) => {
        const d = (e.clientX - startX) / tw2 * 100;
        let j = -1;
        for (let k = i + 1; k < n; k++) {
          if (!fixedPx.has(k)) { j = k; break; }
        }
        if (j < 0) {
          for (let k = i - 1; k >= 0; k--) {
            if (!fixedPx.has(k)) { j = k; break; }
          }
        }
        if (j < 0) return;
        let wi = start[i] + d;
        let wj = start[j] - d;
        const mi = minPctOf(i, tw2);
        const mj = minPctOf(j, tw2);
        if (wi < mi) { wi = mi; wj = start[i] + start[j] - mi; }
        if (wj < mj) { wj = mj; wi = start[i] + start[j] - mj; }
        cols[i].pct = wi;
        cols[j].pct = wj;
        cols[i].col.style.width = wi.toFixed(3) + '%';
        cols[j].col.style.width = wj.toFixed(3) + '%';
      };
      const up = () => {
        document.removeEventListener('mousemove', move);
        document.removeEventListener('mouseup', up);
        rz.classList.remove('drag');
        try { localStorage.setItem('sb_colw_' + table.id + (table.dataset.colver ? '_' + table.dataset.colver : ''), JSON.stringify(cols.map((c) => Number(c.pct.toFixed(3))))); } catch (e) {}
      };
      document.addEventListener('mousemove', move);
      document.addEventListener('mouseup', up);
    });
    rz.addEventListener('dblclick', (ev) => {
      ev.preventDefault();
      ev.stopPropagation();
      try { localStorage.removeItem('sb_colw_' + table.id + (table.dataset.colver ? '_' + table.dataset.colver : '')); } catch (e) {}
      table.querySelectorAll('.col-resizer').forEach((x) => x.remove());
      const oldCg = table.querySelector('colgroup');
      if (oldCg) oldCg.remove();
      table.classList.remove('resizable');
      delete table.dataset.resized;
      setupTableResize(table);
    });
    return { col, th, pct: pcts[i] };
  });
  table.classList.add('resizable');
  table.dataset.resized = '1';
  table._resizeCols = cols;
  table._resizeFixed = fixedPx;
  table._resizeMinPx = minPx;
  table.style.minWidth = '';
}

function updateTableColumnMin(table, idx, minPx) {
  if (!table) return;
  const ths = [...table.querySelectorAll('thead th')];
  const th = ths[idx];
  if (!th) return;
  const next = String(Math.max(0, Math.ceil(minPx)));
  if (th.dataset.min !== next) th.dataset.min = next;
  const cols = table._resizeCols;
  const fixedPx = table._resizeFixed;
  const mins = table._resizeMinPx;
  if (!cols || !fixedPx || !mins || table.dataset.resized !== '1' || fixedPx.has(idx)) return;
  mins.set(idx, Number(next));
  const tw = table.offsetWidth || 1;
  const need = Math.min(100, Number(next) / tw * 100);
  if (cols[idx].pct >= need - 0.001) return;
  const deficit = need - cols[idx].pct;
  const donors = [];
  for (let k = 0; k < cols.length; k++) if (k !== idx && !fixedPx.has(k)) donors.push(k);
  const spare = donors.reduce((a, k) => a + Math.max(0, cols[k].pct - (mins.get(k) || 0) / tw * 100), 0);
  if (spare <= 0) return;
  cols[idx].pct += deficit;
  cols[idx].col.style.width = cols[idx].pct.toFixed(3) + '%';
  for (const k of donors) {
    const sp = Math.max(0, cols[k].pct - (mins.get(k) || 0) / tw * 100);
    cols[k].pct -= deficit * sp / spare;
    cols[k].col.style.width = cols[k].pct.toFixed(3) + '%';
  }
}

function ensureTableResize() {
  document.querySelectorAll('.table-wrap table').forEach((t) => {
    try { setupTableResize(t); } catch (e) { /* 单张表失败不挡别的 */ }
  });
}


// ---------------------------------------------------------------- 第 1 页：模型服务

function statCard(label, value, unit, sub, pct, hot) {
  return `<div class="stat">
    <div class="label">${esc(label)}</div>
    <div class="value mono">${value}${unit ? `<small>${esc(unit)}</small>` : ''}</div>
    <div class="sub2">${esc(sub || '')}</div>
    ${pct != null ? `<div class="bar"><i class="${hot ? 'hot' : ''}" style="width:${Math.max(0, Math.min(100, pct))}%"></i></div>` : ''}
  </div>`;
}

let serviceSnapDirty = false;
function engineOptions() {
  const e = engineInfoCache || {};
  const kb = e.kobold || {};
  const st = e.strata || {};
  return [
    { key: 'llama', name: 'llama.cpp', ok: true, detail: (e.llama_bin || '').split('/').pop() || '' },
    { key: 'kobold', name: 'KoboldCpp', ok: !!kb.installed, detail: kb.installed ? ((kb.ver || '') + (kb.cuda ? ' · CUDA' : ' · CPU')) : '未安装' },
    { key: 'strata', name: 'Strata', ok: !!st.installed, detail: st.installed ? ('v' + (st.ver || '')) : '未安装' },
    { key: 'basalt', name: 'Basalt', ok: !!e.basalt_bin, detail: e.basalt_bin ? '已找到' : '未找到' },
  ];
}

function closeEngPop() {
  const pop = $('eng-pop');
  if (pop) pop.classList.add('hidden');
}

function openRowEngineMenu(i, btn) {
  const m = modelRowsShown[i];
  if (!m) return;
  const pop = $('eng-pop');
  const opts = engineOptions();
  pop.innerHTML = opts
    .map((o) => {
      const st = o.detail ? `<span class="st">${esc(o.detail)}</span>` : '';
      return `<button type="button" class="sel-item${o.key === m.engine ? ' on' : ''}" data-eng="${o.key}" ${o.ok ? '' : 'disabled'} title="${esc(o.ok ? '用 ' + o.name + ' 启动这个模型' : o.name + ' 不能启动（' + o.detail + '）')}"><span>${esc(o.name)}</span>${st}</button>`;
    })
    .join('');
  const r = btn.getBoundingClientRect();
  pop.style.left = Math.max(8, Math.min(window.innerWidth - 260, r.left)) + 'px';
  pop.style.top = Math.min(window.innerHeight - 190, r.bottom + 4) + 'px';
  pop.classList.remove('hidden');
  pop.querySelectorAll('.sel-item').forEach((b) => b.addEventListener('click', async (ev) => {
    ev.stopPropagation();
    if (b.disabled) return;
    const key = b.dataset.eng;
    closeEngPop();
    if (key === m.engine) return;
    const r2 = await call('model_engine_set', { model_id: m.model_id || m.family || m.file, engine: key });
    toast(r2.msg, r2.ok);
    refreshService();
  }));
}

async function refreshService() {
  const res = await call('snapshot', {});
  snapCache = res;
  paintSidebar(res);
  const g = (res.gpu.gpus || [])[0];
  const svcs = res.services || [];
  const remotes = res.remote_models || [];
  const remoteOf = (port) => remotes.find((x) => Number(x.port) === Number(port)) || null;
  const svcDisp = (x) => {
    if (x.engine === 'remote') {
      const rm = remoteOf(x.port);
      return (rm && (rm.label || rm.model)) || x.file || '远程模型';
    }
    return ':' + x.port;
  };
  $('side-services').textContent = '服务：' + (svcs.length ? svcs.map(svcDisp).join(' ') : '无');
  const rows = res.models || [];
  const usable = rows.filter((m) => m.usable).length;
  const cards = [];
  const cpu = res.cpu || {};
  const cp = Number(cpu.percent || 0);
  cards.push(statCard('CPU', cp.toFixed(0), '%', `${cpu.cores || '?'} 核 ${cpu.threads || '?'} 线程 · ${(cpu.model || 'CPU').slice(0, 30)}`, cp, cp >= 90));
  const ramT = res.gpu.ram_total_mib || 0;
  const ramU = res.gpu.ram_used_mib || 0;
  const ramPct = ramT ? (ramU / ramT) * 100 : 0;
  if (ramT > 0) {
    cards.push(statCard('内存占用', fmt(ramU), '/ ' + fmt(ramT) + ' MiB', `可用 ${fmt(Math.max(0, ramT - ramU))} MiB · ${ramPct.toFixed(0)}%`, ramPct, ramPct >= 90));
  } else cards.push(statCard('内存占用', '—', '', '读不到内存信息', 0, false));
  if (g) {
    const pct = g.total_mib ? (g.used_mib / g.total_mib) * 100 : 0;
    cards.push(statCard('显存占用', fmt(g.used_mib), '/ ' + fmt(g.total_mib) + ' MiB', `${g.name} · 空闲 ${fmt(g.free_mib)} MiB`, pct, pct >= 90));
  } else cards.push(statCard('显存占用', '—', '', res.gpu.note || '探不到显卡', 0, false));
  cards.push(statCard('本地模型', String(rows.length), '个', `可用文本模型 ${usable} 个`, null, false));
  cards.push(statCard('可用服务', String(svcs.length), '个', svcs.length ? svcs.map(svcDisp).join(' ') : '本软件 state 为空', null, false));
  if ($('stat-cards')) $('stat-cards').innerHTML = cards.join('');

  const e = res.engines;
  engineInfoCache = e;

  $('svc-count').textContent = `本软件起的：${svcs.length}`;
  if (!svcs.length) {
    $('services').innerHTML = '<div class="empty">本软件 state 里没有服务<br/>旧界面起的服务不在这里（按规矩不碰）</div>';
  } else {
    $('services').innerHTML = svcs
      .map(
        (s) => {
          let badgeCls = 'warn';
          let badgeTxt = '未就绪';
          if (s.ready && s.busy) {
            badgeTxt = '繁忙';
          } else if (s.ready) {
            badgeCls = 'ok';
            badgeTxt = '空闲';
          }
          const rm = s.engine === 'remote' ? remoteOf(s.port) : null;
          const head = s.engine === 'remote'
            ? `${esc((rm && (rm.label || rm.model)) || s.file || '远程模型')}${rm && rm.model ? ' <span class="badge dim">' + esc(rm.model) + '</span>' : ''}`
            : `:${s.port} · ${esc(s.file)} ${s.alias ? '（' + esc(s.alias) + '）' : ''}`;
          const meta = s.engine === 'remote'
            ? `远程模型 · ${esc((rm && rm.provider_name) || s.alias || '厂商')}${s.ctx ? ' · 上下文 ' + esc(ctxLabel(s.ctx)) : ''}`
            : `${esc(s.engine)} · ctx ${s.ctx}${s.ngl !== undefined ? ' · -ngl ' + s.ngl : ''}${s.cache ? ' · KV ' + esc(s.cache) : ''} · 显存 ${s.vram_mib} MiB · 槽 ${s.ctx_used}/${s.ctx_slots}${s.busy ? ' · 生成中' : ''} · pid ${s.pid}`;
          return `<div class="svc">
        <div style="min-width:0">
          <div class="file mono">${head} <span class="badge ${badgeCls}">${badgeTxt}</span></div>
          <div class="meta mono">${meta}</div>
        </div>
        <div class="ops">${s.engine === 'remote' ? '<span class="badge ok">远程</span>' : `<button class="ibtn ibtn-sm" data-svclog="${s.port}" data-tip="查看日志\n\n看服务 :${s.port} 的 llama-server 日志" title="日志">${ICONS.log}</button>
        <button class="ibtn ibtn-sm ibtn-danger" data-svcstop="${s.port}" data-tip="停止服务\n\n停止 :${s.port} 的模型服务并释放显存" title="停止">${ICONS.stop}</button>`}</div></div>`;
        }
      )
      .join('');
    document.querySelectorAll('[data-svcstop]').forEach((b) =>
      b.addEventListener('click', async () => {
        if (!(await confirmBox('停止服务', `停止 :${b.dataset.svcstop} 的模型服务？`))) return;
        const r = await call('service_stop', { port: Number(b.dataset.svcstop) });
        toast(r.msg, r.ok);
        refreshService();
      })
    );
    document.querySelectorAll('[data-svclog]').forEach((b) =>
      b.addEventListener('click', () => {
        curLogKey = 'srv:' + b.dataset.svclog;
        showPage('logs');
      })
    );
  }

  // 模型表：每行自带 推荐引擎 / 自动预估显存 / 判定 / ctx 端口 / 运行·停止·日志·实测·设默认
  // 正在输入行内输入框时先不重画表格（每 3 秒刷新会把正在敲的字冲掉）
  const _ae = document.activeElement;
  const editingRow = _ae && _ae.tagName === 'INPUT' && _ae.closest && _ae.closest('#models');
  if (!editingRow) {
  const prefs = res.prefs || {};
  const ctxDef = prefs.ctx_default || {};
  const profiles = res.profiles || {};
  const filter = ($('model-filter').value || '').trim().toLowerCase();
  const showAux = $('aux-chk').checked;
  const qsel = $('quant-sel');
  const quants = res.quants || [];
  const qcur = prefs.quant_pref || '';
  if (document.activeElement !== qsel) {
    qsel.innerHTML = '<option value="">自动（最高质量）</option>' + quants.concat(qcur && !quants.includes(qcur) ? [qcur] : []).map((q) => `<option value="${esc(q)}">${esc(q)}</option>`).join('');
    qsel.value = qcur;
  }
  const ksel = $('kv-sel');
  if (document.activeElement !== ksel) ksel.value = prefs.kv_cache || 'f16';

  const shown = rows.filter((m) => (showAux || !m.intermediate) && (!filter || ((m.model_id || '') + ' ' + (m.family || '') + ' ' + (m.engine_label || '')).toLowerCase().includes(filter)));
  modelRowsShown = shown;
  const force = $('force-chk').checked;
  $('model-count').textContent = `${shown.length}/${rows.length} 行 / 扫到 ${res.model_count} 个文件`;
  const tb = $('models').querySelector('tbody');
  tb.innerHTML = shown.map((m, i) => {
    const stem = (m.file || '').replace(/\.(gguf|strata|basalt)$/i, '');
    const prof = profiles[m.family] || profiles[stem] || profiles[m.file] || null;
    const gb = m.size ? (m.size / 1024 / 1024 / 1024).toFixed(2) : '—';
    const meas = prof ? `${prof.max || '—'} / ${prof.rec || '—'}` : '—';
    const draft = modelDrafts[m.path] || {};
    const ctxLocked = !!m.ctx_locked;
    const modelId = m.model_id || m.family || (m.file || '').replace(/^.*\//, '').replace(/\.(gguf|strata|basalt)$/i, '');
    const ctxDefVal = Math.round((ctxLocked && m.ctx_lock) || m.ctx_default || (m.train_ctx ? Math.min(m.train_ctx, 32768) : 8192));
    const ctxVal = draft.ctx !== undefined && !ctxLocked ? draft.ctx : ctxDefVal;
    const portLocked = !!m.port_locked;
    const portDefVal = m.running ? m.running_port : (portLocked && m.port_lock ? m.port_lock : (m.suggest != null ? m.suggest : 8080));
    const portVal = draft.port !== undefined && !portLocked ? draft.port : portDefVal;
    const running = !!m.running;
    const couldRun = !!m.fit_ok || force;
    const startDisabled = running || !couldRun || !(Number(ctxVal || 0) >= 512);
    const fitTip = `${m.fit_why || ''}\n${m.fit_basis || ''}${m.fit_ok ? '' : '\n勾「强行启动」可忽略判定，但可能把系统挤死'}`;
    const ops = [
      `<button class="ibtn ibtn-sm ibtn-primary" data-row-start="${i}" ${startDisabled ? 'disabled' : ''} data-tip="${esc('启动服务\n\n按本行 ctx/端口 与所选引擎 ' + (m.engine_label || m.engine) + ' 启动；判定：' + (m.fit_ok ? '可启动' : '装不下'))}" title="运行">${ICONS.play_}</button>`,
      `<button class="ibtn ibtn-sm ibtn-danger" data-row-stop="${i}" ${running ? '' : 'disabled'} data-tip="${esc('停止服务\n\n' + (running ? '停止 :' + m.running_port + ' 的模型服务' : '这个模型没有在跑'))}" title="停止">${ICONS.stop}</button>`,
      `<button class="ibtn ibtn-sm" data-row-log="${i}" ${running ? '' : 'disabled'} data-tip="查看日志\n\n看这个模型服务的日志" title="日志">${ICONS.log}</button>`,
      `<button class="ibtn ibtn-sm" data-row-bench="${i}" data-tip="实测 ctx\n\n自动逐档实测这个模型的 ctx 上限与推荐值（测完释放显存）" title="实测 ctx">${ICONS.gauge}</button>`,
      (() => {
        const autoDisabled = !m.autostart && !m.fit_ok && !m.running;
        const tip = m.autostart
          ? '已设为随软件启动\n\n每次启动软件（含开机自启）都会自动启动这个模型；点击取消'
          : autoDisabled
            ? '显存判定装不下，不能设为随软件启动\n\n' + (m.fit_why || '')
            : '设为随软件启动\n\n每次启动软件（含开机自启）自动启动这个模型；会先按显存算能不能放下（含其他随软件启动模型）；Basalt 自启动按内存约 90% 预留';
        return `<button class="ibtn ibtn-sm${m.autostart ? ' on' : ''}" data-row-autostart="${i}" ${autoDisabled ? 'disabled' : ''} data-tip="${esc(tip)}" title="随软件启动">${ICONS.power}</button>`;
      })(),
      `<button class="ibtn ibtn-sm ibtn-danger" data-row-remove="${i}" data-tip="${esc('移除模型\n\n把模型文件挪进回收站（可手动还原）；弹框勾「彻底删除」则直接删文件释放磁盘。分片文件整套一起移除；只动模型文件，不碰 tokenizer 等共用目录；正在跑的先停服务。')}" title="移除">${ICONS.del}</button>`,
    ].join('');
    return `<tr data-model="${i}" class="${running ? 'running' : ''}">
      <td class="mono" title="${esc(modelId)}">${running ? `<span class="badge ok run-badge">:${m.running_port} 运行中</span> ` : ''}${m.autostart ? '<span class="badge auto-badge" title="已设为随软件启动">自启</span> ' : ''}${esc(modelId)}</td>
      <td class="num">${gb}</td>
      <td class="num"><div class="inp-lock"><input class="row-ctx${ctxLocked ? ' locked' : ''}" data-i="${i}" type="number" min="512" step="1024" value="${esc(String(ctxVal))}" ${ctxLocked ? 'readonly' : ''} title="${ctxLocked ? 'ctx 已锁定，点锁解锁后可改' : '启动 ctx（改完回车/失焦按新值重算显存判定）'}"><button class="lock-btn${ctxLocked ? ' on' : ''}" data-lock-ctx="${i}" data-tip="${esc(ctxLocked ? '解锁 ctx\n\n解锁后这一行的 ctx 才能修改' : '锁定 ctx\n\n把当前 ctx 锁住，不被默认值/实测覆盖')}" title="锁定/解锁 ctx">${ctxLocked ? ICONS.lock : ICONS.unlock}</button></div></td>
      <td class="num"><div class="inp-lock"><input class="row-port${portLocked ? ' locked' : ''}" data-i="${i}" type="number" min="1" max="65535" value="${esc(String(portVal))}" ${portLocked ? 'readonly' : ''} title="${portLocked ? '端口已锁定为 ' + portVal + '，点锁解锁后可改' : '启动端口'}"><button class="lock-btn${portLocked ? ' on' : ''}" data-lock-port="${i}" data-tip="${esc(portLocked ? '解锁端口\n\n解锁后这一行的端口才能修改' : '锁定端口\n\n把当前端口锁住；启动时后端也按锁定端口校验')}" title="锁定/解锁端口">${portLocked ? ICONS.lock : ICONS.unlock}</button></div></td>
      <td><button type="button" class="sel-btn row-eng-btn" data-row-eng="${i}" title="选择这个模型使用的引擎（记住上一次选择）">${esc(m.engine_label || m.engine || 'llama.cpp')}</button></td>
      <td class="num mono row-need" title="${esc(fitTip)}">${fmt(m.need_mib)} MiB</td>
      <td class="row-verdict ctr" title="${esc(fitTip)}">${m.fit_ok ? '<span class="badge ok">可启动</span>' : `<span class="badge bad">装不下</span>${force ? '<span class="badge warn">强行</span>' : ''}`}</td>
      <td class="mono">${meas}</td>
      <td class="row-ops"><div class="ops">${ops}</div></td>
    </tr>`;
  }).join('') || '<tr><td colspan="9" class="empty">没有模型</td></tr>';
  bindModelRowHandlers(tb, shown);
  const notes = [];
  if (res.notes.state) notes.push('state：' + res.notes.state);
  if (res.notes.prefs) notes.push('prefs：' + res.notes.prefs);
  notes.push('数据目录：' + res.root.data_dir + ' ｜ 作品目录：' + (prefs.novel_root || ''));
  notes.push('显存空闲 ' + fmt(g ? g.free_mib : 0) + ' MiB · 判定口径：llama.cpp 实测档案/公式、Strata/Basalt 专用口径；装不下的行运行键置黑');
  $('notes').textContent = notes.join(' ｜ ');
  setTimeout(ensureTableResize, 0);
  }
  renderRemoteModels(res);
}

const PROVIDER_LOGOS = {
  openai: "<svg xmlns=\"http://www.w3.org/2000/svg\" xmlns:xlink=\"http://www.w3.org/1999/xlink\" width=\"24\" height=\"24\" viewBox=\"0 0 24 24\" role=\"img\">\n  <g transform=\"translate(1 1.097626) scale(0.916667)\">\n    <svg x=\"0\" y=\"0\" width=\"24\" height=\"24\" viewBox=\"0 0 24 24\" overflow=\"visible\" fill=\"currentColor\" fill-rule=\"evenodd\"><path d=\"M9.205 8.658v-2.26c0-.19.072-.333.238-.428l4.543-2.616c.619-.357 1.356-.523 2.117-.523 2.854 0 4.662 2.212 4.662 4.566 0 .167 0 .357-.024.547l-4.71-2.759a.797.797 0 00-.856 0l-5.97 3.473zm10.609 8.8V12.06c0-.333-.143-.57-.429-.737l-5.97-3.473 1.95-1.118a.433.433 0 01.476 0l4.543 2.617c1.309.76 2.189 2.378 2.189 3.948 0 1.808-1.07 3.473-2.76 4.163zM7.802 12.703l-1.95-1.142c-.167-.095-.239-.238-.239-.428V5.899c0-2.545 1.95-4.472 4.591-4.472 1 0 1.927.333 2.712.928L8.23 5.067c-.285.166-.428.404-.428.737v6.898zM12 15.128l-2.795-1.57v-3.33L12 8.658l2.795 1.57v3.33L12 15.128zm1.796 7.23c-1 0-1.927-.332-2.712-.927l4.686-2.712c.285-.166.428-.404.428-.737v-6.898l1.974 1.142c.167.095.238.238.238.428v5.233c0 2.545-1.974 4.472-4.614 4.472zm-5.637-5.303l-4.544-2.617c-1.308-.761-2.188-2.378-2.188-3.948A4.482 4.482 0 014.21 6.327v5.423c0 .333.143.571.428.738l5.947 3.449-1.95 1.118a.432.432 0 01-.476 0zm-.262 3.9c-2.688 0-4.662-2.021-4.662-4.519 0-.19.024-.38.047-.57l4.686 2.71c.286.167.571.167.856 0l5.97-3.448v2.26c0 .19-.07.333-.237.428l-4.543 2.616c-.619.357-1.356.523-2.117.523zm5.899 2.83a5.947 5.947 0 005.827-4.756C22.287 18.339 24 15.84 24 13.296c0-1.665-.713-3.282-1.998-4.448.119-.5.19-.999.19-1.498 0-3.401-2.759-5.947-5.946-5.947-.642 0-1.26.095-1.88.31A5.962 5.962 0 0010.205 0a5.947 5.947 0 00-5.827 4.757C1.713 5.447 0 7.945 0 10.49c0 1.666.713 3.283 1.998 4.448-.119.5-.19 1-.19 1.499 0 3.401 2.759 5.946 5.946 5.946.642 0 1.26-.095 1.88-.309a5.96 5.96 0 004.162 1.713z\"></path></svg>\n  </g>\n</svg>",
  anthropic: '<svg viewBox="0 0 24 24" aria-hidden="true"><g stroke="#f59e0b" stroke-width="2" stroke-linecap="round"><path d="M12 3v5M12 16v5M3 12h5M16 12h5M5.6 5.6l3.5 3.5M14.9 14.9l3.5 3.5M18.4 5.6l-3.5 3.5M9.1 14.9l-3.5 3.5"/></g><circle cx="12" cy="12" r="2.2" fill="#f59e0b"/></svg>',
  google: "<svg xmlns=\"http://www.w3.org/2000/svg\" xmlns:xlink=\"http://www.w3.org/1999/xlink\" width=\"24\" height=\"24\" viewBox=\"0 0 24 24\" role=\"img\">\n  <g transform=\"translate(0 0) scale(1)\">\n    <svg x=\"0\" y=\"0\" width=\"24\" height=\"24\" viewBox=\"0 0 24 24\" overflow=\"visible\"><path d=\"M23 12.245c0-.905-.075-1.565-.236-2.25h-10.54v4.083h6.186c-.124 1.014-.797 2.542-2.294 3.569l-.021.136 3.332 2.53.23.022C21.779 18.417 23 15.593 23 12.245z\" fill=\"#4285F4\"></path><path d=\"M12.225 23c3.03 0 5.574-.978 7.433-2.665l-3.542-2.688c-.948.648-2.22 1.1-3.891 1.1a6.745 6.745 0 01-6.386-4.572l-.132.011-3.465 2.628-.045.124C4.043 20.531 7.835 23 12.225 23z\" fill=\"#34A853\"></path><path d=\"M5.84 14.175A6.65 6.65 0 015.463 12c0-.758.138-1.491.361-2.175l-.006-.147-3.508-2.67-.115.054A10.831 10.831 0 001 12c0 1.772.436 3.447 1.197 4.938l3.642-2.763z\" fill=\"#FBBC05\"></path><path d=\"M12.225 5.253c2.108 0 3.529.892 4.34 1.638l3.167-3.031C17.787 2.088 15.255 1 12.225 1 7.834 1 4.043 3.469 2.197 7.062l3.63 2.763a6.77 6.77 0 016.398-4.572z\" fill=\"#EB4335\"></path></svg>\n  </g>\n</svg>",
  deepseek: "<svg xmlns=\"http://www.w3.org/2000/svg\" xmlns:xlink=\"http://www.w3.org/1999/xlink\" width=\"24\" height=\"24\" viewBox=\"0 0 24 24\" role=\"img\">\n  <g transform=\"translate(0.999954 1.155738) scale(0.916648)\">\n    <svg x=\"0\" y=\"0\" width=\"24\" height=\"24\" viewBox=\"0 0 24 24\" overflow=\"visible\"><path d=\"M23.748 4.482c-.254-.124-.364.113-.512.234-.051.039-.094.09-.137.136-.372.397-.806.657-1.373.626-.829-.046-1.537.214-2.163.848-.133-.782-.575-1.248-1.247-1.548-.352-.156-.708-.311-.955-.65-.172-.241-.219-.51-.305-.774-.055-.16-.11-.323-.293-.35-.2-.031-.278.136-.356.276-.313.572-.434 1.202-.422 1.84.027 1.436.633 2.58 1.838 3.393.137.093.172.187.129.323-.082.28-.18.552-.266.833-.055.179-.137.217-.329.14a5.526 5.526 0 01-1.736-1.18c-.857-.828-1.631-1.742-2.597-2.458a11.365 11.365 0 00-.689-.471c-.985-.957.13-1.743.388-1.836.27-.098.093-.432-.779-.428-.872.004-1.67.295-2.687.684a3.055 3.055 0 01-.465.137 9.597 9.597 0 00-2.883-.102c-1.885.21-3.39 1.102-4.497 2.623C.082 8.606-.231 10.684.152 12.85c.403 2.284 1.569 4.175 3.36 5.653 1.858 1.533 3.997 2.284 6.438 2.14 1.482-.085 3.133-.284 4.994-1.86.47.234.962.327 1.78.397.63.059 1.236-.03 1.705-.128.735-.156.684-.837.419-.961-2.155-1.004-1.682-.595-2.113-.926 1.096-1.296 2.746-2.642 3.392-7.003.05-.347.007-.565 0-.845-.004-.17.035-.237.23-.256a4.173 4.173 0 001.545-.475c1.396-.763 1.96-2.015 2.093-3.517.02-.23-.004-.467-.247-.588zM11.581 18c-2.089-1.642-3.102-2.183-3.52-2.16-.392.024-.321.471-.235.763.09.288.207.486.371.739.114.167.192.416-.113.603-.673.416-1.842-.14-1.897-.167-1.361-.802-2.5-1.86-3.301-3.307-.774-1.393-1.224-2.887-1.298-4.482-.02-.386.093-.522.477-.592a4.696 4.696 0 011.529-.039c2.132.312 3.946 1.265 5.468 2.774.868.86 1.525 1.887 2.202 2.891.72 1.066 1.494 2.082 2.48 2.914.348.292.625.514.891.677-.802.09-2.14.11-3.054-.614zm1-6.44a.306.306 0 01.415-.287.302.302 0 01.2.288.306.306 0 01-.31.307.303.303 0 01-.304-.308zm3.11 1.596c-.2.081-.399.151-.59.16a1.245 1.245 0 01-.798-.254c-.274-.23-.47-.358-.552-.758a1.73 1.73 0 01.016-.588c.07-.327-.008-.537-.239-.727-.187-.156-.426-.199-.688-.199a.559.559 0 01-.254-.078c-.11-.054-.2-.19-.114-.358.028-.054.16-.186.192-.21.356-.202.767-.136 1.146.016.352.144.618.408 1.001.782.391.451.462.576.685.914.176.265.336.537.445.848.067.195-.019.354-.25.452z\" fill=\"#4D6BFE\"></path></svg>\n  </g>\n</svg>",
  qwen: "<svg xmlns=\"http://www.w3.org/2000/svg\" xmlns:xlink=\"http://www.w3.org/1999/xlink\" width=\"24\" height=\"24\" viewBox=\"0 0 24 24\" role=\"img\">\n  <g transform=\"translate(-2.740277 -2.760053) scale(0.97112)\">\n    <svg x=\"0\" y=\"0\" width=\"30\" height=\"30\" viewBox=\"0 0 30 30\" overflow=\"visible\" fill=\"none\">\n      <path d=\"M20.066779580078126,6.704096893242188L24.069069580078125,9.021130073242187C24.462869580078127,9.248750073242189,24.462869580078127,9.819960073242187,24.069069580078125,10.049730073242188L15.178419580078124,15.199170073242188L10.290069580078125,12.366760073242187L20.066779580078126,6.7019500732421875L20.066779580078126,6.704096893242188Z\" fill=\"#AB9BFF\"/>\n      <path d=\"M15.176703896484375,15.199005126953125L20.067193896484376,18.031415126953124L10.288343896484374,23.694075126953123L5.399993896484375,20.863815126953124L15.176703896484375,15.199005126953125Z\" fill=\"#00EBD2\"/>\n      <path d=\"M24.957269580078126,20.863451635742187L20.068919580078123,18.031051635742188L10.290069580078125,23.693711635742186L15.178419580078124,26.526121635742186L24.957269580078126,20.863451635742187Z\" fill=\"#00CFCA\"/>\n      <path d=\"M5.399993896484375,9.536681948242187L10.288343896484374,12.366941948242188L20.067193896484376,6.704281948242187L15.176703896484375,3.8718719482421875\" fill=\"#7347FF\"/>\n      <path d=\"M10.290069580078125,12.366729736328125L10.290069580078125,18.031539736328124L15.178419580078124,15.199139736328124L10.290069580078125,12.366729736328125Z\" fill=\"#1C54E4\"/>\n      <path d=\"M24.9420383203125,16.212451823242187L24.9548783203125,20.86369882324219L20.0665283203125,18.031288823242186L24.0538283203125,15.701374023242188C24.4476383203125,15.471603823242187,24.9420383203125,15.755058823242187,24.9420383203125,16.212451823242187Z\" fill=\"#00EBD2\"/>\n      <path d=\"M5.399993896484375,9.536422729492188L10.288343896484374,12.366682729492187L10.288343896484374,18.031492729492186L5.399993896484375,20.863922729492188L5.399993896484375,9.536422729492188Z\" fill=\"#0423DB\"/>\n    </svg>\n  </g>\n</svg>",
  moonshot: "<svg xmlns=\"http://www.w3.org/2000/svg\" xmlns:xlink=\"http://www.w3.org/1999/xlink\" width=\"24\" height=\"24\" viewBox=\"0 0 24 24\" role=\"img\">\n  <g transform=\"translate(-2.177711 1.407629) scale(1.059237)\">\n    <svg x=\"0\" y=\"0\" width=\"24\" height=\"24\" viewBox=\"0 0 24 24\" overflow=\"visible\"><path d=\"M21.846 0a1.923 1.923 0 110 3.846H20.15a.226.226 0 01-.227-.226V1.923C19.923.861 20.784 0 21.846 0z\" fill=\"#1783FF\"></path><path d=\"M11.065 11.199l7.257-7.2c.137-.136.06-.41-.116-.41H14.3a.164.164 0 00-.117.051l-7.82 7.756c-.122.12-.302.013-.302-.179V3.82c0-.127-.083-.23-.185-.23H3.186c-.103 0-.186.103-.186.23V19.77c0 .128.083.23.186.23h2.69c.103 0 .186-.102.186-.23v-3.25c0-.069.025-.135.069-.178l2.424-2.406a.158.158 0 01.205-.023l6.484 4.772a7.677 7.677 0 003.453 1.283c.108.012.2-.095.2-.23v-3.06c0-.117-.07-.212-.164-.227a5.028 5.028 0 01-2.027-.807l-5.613-4.064c-.117-.078-.132-.279-.028-.381z\" fill=\"currentColor\"></path></svg>\n  </g>\n</svg>",
  zhipu: "<svg xmlns=\"http://www.w3.org/2000/svg\" xmlns:xlink=\"http://www.w3.org/1999/xlink\" width=\"24\" height=\"24\" viewBox=\"0 0 24 24\" role=\"img\">\n  <g transform=\"translate(1 1) scale(0.916667)\">\n    <svg x=\"0\" y=\"0\" width=\"24\" height=\"24\" viewBox=\"0 0 24 24\" overflow=\"visible\" fill=\"currentColor\" fill-rule=\"evenodd\"><path d=\"M12.105 2L9.927 4.953H.653L2.83 2h9.276zM23.254 19.048L21.078 22h-9.242l2.174-2.952h9.244zM24 2L9.264 22H0L14.736 2H24z\"></path></svg>\n  </g>\n</svg>",
  minimax: "<svg xmlns=\"http://www.w3.org/2000/svg\" xmlns:xlink=\"http://www.w3.org/1999/xlink\" width=\"24\" height=\"24\" viewBox=\"0 0 24 24\" role=\"img\">\n  <g transform=\"translate(1 0.999986) scale(0.916667)\">\n    <svg x=\"0\" y=\"0\" width=\"24\" height=\"24\" viewBox=\"0 0 24 24\" overflow=\"visible\"><defs><linearGradient id=\"lobe-icons-minimax-_R_0_\" x1=\"0%\" x2=\"100.182%\" y1=\"50.057%\" y2=\"50.057%\"><stop offset=\"0%\" stop-color=\"#E2167E\"></stop><stop offset=\"100%\" stop-color=\"#FE603C\"></stop></linearGradient></defs><path d=\"M16.278 2c1.156 0 2.093.927 2.093 2.07v12.501a.74.74 0 00.744.709.74.74 0 00.743-.709V9.099a2.06 2.06 0 012.071-2.049A2.06 2.06 0 0124 9.1v6.561a.649.649 0 01-.652.645.649.649 0 01-.653-.645V9.1a.762.762 0 00-.766-.758.762.762 0 00-.766.758v7.472a2.037 2.037 0 01-2.048 2.026 2.037 2.037 0 01-2.048-2.026v-12.5a.785.785 0 00-.788-.753.785.785 0 00-.789.752l-.001 15.904A2.037 2.037 0 0113.441 22a2.037 2.037 0 01-2.048-2.026V18.04c0-.356.292-.645.652-.645.36 0 .652.289.652.645v1.934c0 .263.142.506.372.638.23.131.514.131.744 0a.734.734 0 00.372-.638V4.07c0-1.143.937-2.07 2.093-2.07zm-5.674 0c1.156 0 2.093.927 2.093 2.07v11.523a.648.648 0 01-.652.645.648.648 0 01-.652-.645V4.07a.785.785 0 00-.789-.78.785.785 0 00-.789.78v14.013a2.06 2.06 0 01-2.07 2.048 2.06 2.06 0 01-2.071-2.048V9.1a.762.762 0 00-.766-.758.762.762 0 00-.766.758v3.8a2.06 2.06 0 01-2.071 2.049A2.06 2.06 0 010 12.9v-1.378c0-.357.292-.646.652-.646.36 0 .653.29.653.646V12.9c0 .418.343.757.766.757s.766-.339.766-.757V9.099a2.06 2.06 0 012.07-2.048 2.06 2.06 0 012.071 2.048v8.984c0 .419.343.758.767.758.423 0 .766-.339.766-.758V4.07c0-1.143.937-2.07 2.093-2.07z\" fill=\"url(#lobe-icons-minimax-_R_0_)\" fill-rule=\"nonzero\"></path></svg>\n  </g>\n</svg>",
  siliconflow: '<svg viewBox="0 0 24 24" aria-hidden="true"><path fill="none" stroke="#2dd4bf" stroke-width="2.2" stroke-linecap="round" d="M3 8c3-3 6 3 9 0s6 3 9 0M3 12c3-3 6 3 9 0s6 3 9 0M3 16c3-3 6 3 9 0s6 3 9 0"/></svg>',
  openrouter: "<svg xmlns=\"http://www.w3.org/2000/svg\" xmlns:xlink=\"http://www.w3.org/1999/xlink\" width=\"24\" height=\"24\" viewBox=\"0 0 24 24\" role=\"img\">\n  <g transform=\"translate(0.999084 0.68034) scale(0.91672)\">\n    <svg x=\"0\" y=\"0\" width=\"24\" height=\"24\" viewBox=\"0 0 24 24\" overflow=\"visible\"><path d=\"M18.654 3.87a5.087 5.087 0 110 10.174L23.7 19.09c.64.641.187 1.737-.72 1.737H8.48a8.479 8.479 0 010-16.958h10.175zM8.479 7.26a5.087 5.087 0 100 10.176 5.087 5.087 0 000-10.175z\" fill=\"#C8FF00\"></path></svg>\n  </g>\n</svg>",
  xai: '<svg viewBox="0 0 24 24" aria-hidden="true"><g stroke="currentColor" stroke-width="2.4" stroke-linecap="round"><path d="M5 5l14 14M19 5L5 19"/></g></svg>',
  groq: '<svg viewBox="0 0 24 24" aria-hidden="true"><path fill="#f59e0b" d="M13.5 2.5L5 13h5l-1 8.5L18.5 10h-5z"/></svg>',
  custom: '<svg viewBox="0 0 24 24" aria-hidden="true"><path fill="none" stroke="#94a3b8" stroke-width="1.8" stroke-linejoin="round" d="M12 3l7 4v9l-7 4-7-4V7z"/><path fill="none" stroke="#cbd5e1" stroke-width="1.8" stroke-linejoin="round" d="M12 12l7-4M12 12v8M12 12L5 8"/></svg>',
};

function outLabel(v) {
  const n = Number(v) || 0;
  if (n >= 1024 && n % 1024 === 0) return (n / 1024) + 'K';
  if (n >= 1000) return Math.round(n / 1000) + 'K';
  return String(n);
}

function ctxLabel(v) {
  const n = Number(v) || 0;
  if (n >= 1000000 && n % 1000000 === 0) return (n / 1000000) + 'M';
  if (n >= 1000) return Math.round(n / 1000) + 'K';
  return String(n);
}

function providerLogo(provider, name) {
  const key = String(provider || '').toLowerCase();
  const svg = PROVIDER_LOGOS[key] || PROVIDER_LOGOS.custom;
  const title = name || provider || '厂商';
  return `<span class="prov-logo" title="${esc(title)}" aria-label="${esc(title)}">${svg}</span>`;
}

function renderRemoteModels(res) {
  const table = $('remote-models-table');
  if (!table) return;
  const tb = table.querySelector('tbody');
  const list = (res && res.remote_models) || [];
  const cnt = $('remote-count');
  if (cnt) cnt.textContent = `${list.length} 个远程模型`;
  const providers = (res && res.remote_providers) || (snapCache && snapCache.remote_providers) || [];
  const ctxOptsOf = (p) => {
    const raw = Array.isArray(p.ctx_options) && p.ctx_options.length ? p.ctx_options : [128000, 200000, 400000, 1000000];
    return [...new Set(raw.map(Number).filter((n) => n > 0))].sort((a, b) => a - b);
  };
  tb.innerHTML = list.map((m) => {
    const prov = providers.find((x) => x.id === m.provider) || {};
    const ctxList = [...new Set(ctxOptsOf(prov).concat([Number(m.ctx) || 0]).filter((n) => n > 0))].sort((a, b) => a - b);
    const ctxSel = `<select class="row-sel" data-remote-ctx="${esc(m.id || m.port)}">${ctxList.map((v) => `<option value="${v}" ${Number(v) === Number(m.ctx) ? 'selected' : ''}>${esc(ctxLabel(v))}</option>`).join('')}</select>`;
    const maxList = [...new Set([4096, 8192, 16384, 32768, 65536, 131072].concat([Number(m.max_out) || 0]).filter((n) => n > 0))].sort((a, b) => a - b);
    const maxSel = `<select class="row-sel" data-remote-max-out="${esc(m.id || m.port)}">${maxList.map((v) => `<option value="${v}" ${Number(v) === Number(m.max_out) ? 'selected' : ''}>${esc(outLabel(v))}</option>`).join('')}</select>`;
    const reach = m.reachable === true ? '<span class="badge ok">可达</span>' : m.reachable === false ? '<span class="badge bad">不可达</span>' : '<span class="badge warn">测试中</span>';
    return `<tr data-remote-row="${esc(m.id || m.port)}" class="remote-row">
      <td title="${esc(m.label || '')}">${esc(m.label || m.model || '—')}</td>
      <td class="mono" title="${esc(m.model || '')}">${esc(m.model || '—')}</td>
      <td class="ctr">${providerLogo(m.provider, m.provider_name || m.provider)}</td>
      <td class="num">${ctxSel}</td>
      <td class="num">${maxSel}</td>
      <td class="ctr" title="${esc(m.reach_msg || '')}">${reach}</td>
      <td class="mono" title="API Key 加密保存"><div class="key-cell">
        <span class="key-mask">${m.has_key ? esc(m.key_masked || '****') : '<span class="muted">未设置</span>'}</span>
        <button class="ibtn ibtn-xs" data-remote-key-edit="${esc(m.id || m.port)}" data-tip="查看/修改 API Key\n\n点开查看当前 API Key，也可直接修改；修改后测试连接通过再保存" title="查看/修改 API Key">${ICONS.edit}</button>
      </div></td>
      <td class="row-ops"><div class="ops">
        <button class="ibtn ibtn-sm ibtn-danger" data-remote-del="${esc(m.id || m.port)}" data-tip="删除远程模型\n\n只删本机保存的厂商配置，不会删除厂商侧模型" title="删除远程模型">${ICONS.del}</button>
      </div></td>
    </tr>`;
  }).join('') || '<tr><td colspan="8" class="empty">还没有远程模型。点「＋ 添加远程模型」选择厂商并填写模型与 API Key。</td></tr>';
  const remoteOfId = (id) => list.find((x) => String(x.id) === String(id) || String(x.port) === String(id)) || {};
  tb.querySelectorAll('[data-remote-key-edit]').forEach((b) => b.addEventListener('click', async (ev) => {
    ev.stopPropagation();
    const m = remoteOfId(b.dataset.remoteKeyEdit);
    const g = await call('remote_key_get', { id: b.dataset.remoteKeyEdit });
    if (!g.ok) return toast(g.msg || '读取 API Key 失败', false);
    const curKey = g.key || '';
    const html = `<div id="rk_root" data-provider="${esc(m.provider || '')}" data-model="${esc(m.model || '')}" data-base="${esc(m.base_url || '')}">
      <div class="mf"><span>API Key（可直接查看/复制/修改；保存后 AES-256-GCM 加密）</span><textarea id="rk_key" rows="3" class="mono" placeholder="粘贴 API Key">${esc(curKey)}</textarea></div>
      <div class="mf"><span>连通性测试</span><div class="mf-inline"><button type="button" class="btn-ghost small" id="rk_test">测试连接</button><span id="rk_note" class="hint small">只查看可直接关闭；修改后先测试，通过后才能点确定</span></div></div>
    </div>`;
    const f = await modal('查看/修改 API Key · ' + (m.label || m.model || ''), html, [
      { label: '取消', value: null, cls: 'btn-ghost' },
      { label: '确定', cls: 'btn-primary', collectKind: 'remote_key_edit' },
    ], { width: 680, height: 380, script: 'remote_key_edit' });
    if (!f) return;
    const nk = String(f.api_key || '').trim();
    if (!nk) return toast('API Key 为空，未保存', false);
    if (nk === curKey.trim()) return toast('没有修改 API Key', false);
    const r = await call('remote_key_set', { id: b.dataset.remoteKeyEdit, api_key: nk, pre_tested: true });
    toast(r.msg, r.ok);
    refreshService();
  }));
  tb.querySelectorAll('[data-remote-ctx]').forEach((sel) => sel.addEventListener('change', async (ev) => {
    ev.stopPropagation();
    const r = await call('remote_ctx_set', { id: sel.dataset.remoteCtx, ctx: Number(sel.value) });
    toast(r.msg, r.ok);
    refreshService();
  }));
  tb.querySelectorAll('[data-remote-max-out]').forEach((sel) => sel.addEventListener('change', async (ev) => {
    ev.stopPropagation();
    const r = await call('remote_max_out_set', { id: sel.dataset.remoteMaxOut, max_out: Number(sel.value) });
    toast(r.msg, r.ok);
    refreshService();
  }));
  tb.querySelectorAll('[data-remote-del]').forEach((b) => b.addEventListener('click', async (ev) => {
    ev.stopPropagation();
    const m = remoteOfId(b.dataset.remoteDel);
    if (!(await confirmBox('删除远程模型', `删除远程模型「${m.label || m.model || b.dataset.remoteDel}」？`))) return;
    const r = await call('remote_remove', { id: b.dataset.remoteDel });
    toast(r.msg, r.ok);
    refreshService();
  }));
}

let modelRowsShown = [];
let modelDrafts = {};
let selectedEngine = 'llama';
let engineInfoCache = null;
function bindModelRowHandlers(tb, shown) {
  const inputOf = (i) => {
    const tr = tb.querySelector(`tr[data-model="${i}"]`);
    return {
      tr,
      ctx: Number((tr && tr.querySelector('.row-ctx') || {}).value || 0),
      port: Number((tr && tr.querySelector('.row-port') || {}).value || 0),
    };
  };
  tb.querySelectorAll('.row-ctx').forEach((inp) => {
    const apply = async () => {
      if (inp.readOnly) return;
      const i = Number(inp.dataset.i);
      const m = shown[i];
      if (!m) return;
      const tr = tb.querySelector(`tr[data-model="${i}"]`);
      const raw = String(inp.value ?? '').trim();
      const ctx = Number(raw || 0);
      if (!raw || !(ctx >= 512)) {
        const sb0 = tr.querySelector('[data-row-start]');
        if (sb0) sb0.disabled = true;
        return;
      }
      const fe = await call('model_feasible', { path: m.path, engine: m.engine, ctx, cache: $('kv-sel').value, moe: !!m.moe, moe_cache: 4096 });
      if (!fe.ok) return;
      m.fit_ok = fe.fit_ok; m.need_mib = fe.vram_mib; m.fit_why = fe.why; m.fit_basis = fe.basis;
      const tip = `${fe.why || ''}\n${fe.basis || ''}`;
      const needTd = tr.querySelector('.row-need');
      if (needTd) { needTd.textContent = fmt(fe.vram_mib) + ' MiB'; needTd.title = tip; }
      const vTd = tr.querySelector('.row-verdict');
      const force = $('force-chk').checked;
      if (vTd) { vTd.innerHTML = fe.fit_ok ? '<span class="badge ok">可启动</span>' : `<span class="badge bad">装不下</span>${force ? '<span class="badge warn">强行</span>' : ''}`; vTd.title = tip; }
      const sb = tr.querySelector('[data-row-start]');
      if (sb) sb.disabled = !!m.running || !(fe.fit_ok || force);
    };
    inp.addEventListener('input', () => {
      const m = shown[Number(inp.dataset.i)];
      if (m) { (modelDrafts[m.path] = modelDrafts[m.path] || {}).ctx = inp.value; }
    });
    inp.addEventListener('change', apply);
    inp.addEventListener('keydown', (ev) => { if (ev.key === 'Enter') { ev.preventDefault(); inp.blur(); } });
    inp.addEventListener('click', (ev) => ev.stopPropagation());
  });
  tb.querySelectorAll('.row-port').forEach((inp) => {
    inp.addEventListener('input', () => {
      const m = shown[Number(inp.dataset.i)];
      if (m) { (modelDrafts[m.path] = modelDrafts[m.path] || {}).port = inp.value; }
    });
    inp.addEventListener('click', (ev) => ev.stopPropagation());
  });
  const lockToggle = async (kind, i, btn) => {
    const m = shown[i];
    if (!m) return;
    const curLock = kind === 'port' ? !!m.port_locked : !!m.ctx_locked;
    const key = m.model_id || m.family || m.file;
    let r;
    if (curLock) {
      r = await call('model_lock_set', { file: key, kind, locked: false });
    } else {
      const inp = btn.closest('.inp-lock').querySelector('input');
      const v = Number(inp.value || 0);
      r = await call('model_lock_set', { file: key, kind, locked: true, value: v });
    }
    toast(r.msg, r.ok);
    if (r.ok) refreshService();
  };
  tb.querySelectorAll('[data-lock-ctx]').forEach((b) => b.addEventListener('click', (ev) => { ev.stopPropagation(); lockToggle('ctx', Number(b.dataset.lockCtx), b); }));
  tb.querySelectorAll('[data-lock-port]').forEach((b) => b.addEventListener('click', (ev) => { ev.stopPropagation(); lockToggle('port', Number(b.dataset.lockPort), b); }));
  tb.querySelectorAll('[data-row-eng]').forEach((b) => b.addEventListener('click', (ev) => {
    ev.stopPropagation();
    openRowEngineMenu(Number(b.dataset.rowEng), b);
  }));

  tb.querySelectorAll('[data-row-start]').forEach((b) => b.addEventListener('click', async (ev) => {
    ev.stopPropagation();
    const i = Number(b.dataset.rowStart);
    const m = shown[i];
    if (!m) return;
    const { ctx, port } = inputOf(i);
    if (!(ctx >= 512)) return toast('ctx 至少 512', false);
    if (!(port >= 1 && port <= 65535)) return toast('端口不对', false);
    const force = $('force-chk').checked;
    if (!m.fit_ok && !force) return toast('按当前显存判定装不下（' + (m.fit_why || '') + '）；勾「强行启动」可忽略', false);
    const args = { path: m.path, port, ctx, ngl: m.embed ? 0 : 99, cache: $('kv-sel').value, engine: m.engine || 'llama', force, moe: !!m.moe, moe_cache: 4096 };
    b.disabled = true;
    toast(`正在启动 ${m.model_id || m.file}（引擎 ${m.engine_label || m.engine}，ctx ${ctx}，端口 ${port}）…`);
    const r = await call('service_start', args);
    toast(r.msg, r.ok);
    refreshService();
  }));
  tb.querySelectorAll('[data-row-stop]').forEach((b) => b.addEventListener('click', async (ev) => {
    ev.stopPropagation();
    const m = shown[Number(b.dataset.rowStop)];
    if (!m || !m.running_port) return;
    if (!(await confirmBox('停止服务', `停止 :${m.running_port} 的 ${m.file}？`))) return;
    const r = await call('service_stop', { port: m.running_port });
    toast(r.msg, r.ok);
    refreshService();
  }));
  tb.querySelectorAll('[data-row-remove]').forEach((b) => b.addEventListener('click', async (ev) => {
    ev.stopPropagation();
    const m = shown[Number(b.dataset.rowRemove)];
    if (!m) return;
    if (m.running) { toast(`它还在跑（:${m.running_port}），先点停止再移除`, false); return; }
    const gb = m.size ? (m.size / 1024 / 1024 / 1024).toFixed(2) + ' GiB' : '大小未知';
    const d = await confirmDeleteBox('移除模型', `把 ${m.file || m.path}（${gb}）挪进回收站（可手动还原；回收站与模型目录同盘，不释放磁盘空间）？\n勾「彻底删除」＝直接删文件、释放磁盘、无法还原。`);
    if (!d) return;
    const r = await call('model_remove', { path: m.path, hard: !!d.hard });
    toast(r.msg, r.ok);
    if (r.ok) refreshService();
  }));
  tb.querySelectorAll('[data-row-log]').forEach((b) => b.addEventListener('click', (ev) => {
    ev.stopPropagation();
    const m = shown[Number(b.dataset.rowLog)];
    if (!m || !m.running_port) return;
    curLogKey = 'srv:' + m.running_port;
    showPage('logs');
  }));
  tb.querySelectorAll('[data-row-bench]').forEach((b) => b.addEventListener('click', async (ev) => {
    ev.stopPropagation();
    const m = shown[Number(b.dataset.rowBench)];
    if (!m) return;
    const r = await call('bench_start', { model: m.path });
    toast(r.msg, r.ok);
    if (r.ok) pollBench();
  }));
  tb.querySelectorAll('[data-row-autostart]').forEach((b) => b.addEventListener('click', async (ev) => {
    ev.stopPropagation();
    const i = Number(b.dataset.rowAutostart);
    const m = shown[i];
    if (!m) return;
    const { ctx, port } = inputOf(i);
    const enabled = !m.autostart;
    const r = await call('model_autostart_set', {
      model_id: m.model_id || m.family || m.file,
      path: m.path,
      port: port || (m.port_locked && m.port_lock ? m.port_lock : (m.suggest || 8083)),
      ctx: ctx || m.ctx_default || 8192,
      engine: m.engine || 'llama',
      enabled,
    });
    toast(r.msg, r.ok);
    refreshService();
  }));
}

function pollBench() {
  clearInterval(benchTimer);
  benchTimer = setInterval(async () => {
    const bs = await call('bench_status', {});
    const st = bs.status || {};
    const note = bs.running ? (st.stage || '实测中…') : (st.done ? '实测结束' : '');
    if ($('bench-mini')) $('bench-mini').textContent = note;
    const rowOf = (o) => (o ? `ctx ${o.ctx}：显存 ${o.vram_mib} MiB，加载 ${o.load_s}s，出字「${o.out || ''}」` : '');
    const rows = [];
    const okPts = Array.isArray(st.ok_points) ? st.ok_points : (Array.isArray(st.ok) ? st.ok : []);
    if (okPts.length) rows.push('已通过：\n' + okPts.map(rowOf).join('\n'));
    if ((st.fail || []).length) rows.push('失败：\n' + st.fail.map((x) => `ctx ${x.ctx}：${x.why}`).join('\n'));
    if ($('bench-rows')) $('bench-rows').textContent = rows.join('\n\n') || (st.stage || '—');
    if (!bs.running) {
      clearInterval(benchTimer);
      const msg = st.error ? '实测结束：' + st.error + ' ' + (st.note || '') : `实测完成：最大 ctx ${st.max || 0}，推荐 ${st.rec || 0}`;
      $('bench-mini').textContent = msg;
      toast(msg, !st.error);
      refreshService();
    }
  }, 1500);
}

// ---------------------------------------------------------------- 模型引擎管理标签
let engJobTimer = null;
async function loadEngines() {
  const v = await call('engines_view', {});
  const rows = v.engines || [];
  const installed = rows.filter((e) => e.installed).length;
  $('eng-sum').textContent = `已安装 ${installed}/${rows.length} 个 · llama.cpp 目标版本 ${v.llama_target_ver || '—'}`;
  const tb = $('eng-table').querySelector('tbody');
  tb.innerHTML = rows
    .map((e) => {
      const ops = [];
      ops.push(`<button class="ibtn ibtn-sm" data-eng-check="${esc(e.key)}" data-tip="${esc('检查更新\n\n' + e.name + '：检查版本/更新源状态')}" title="检查更新">${ICONS.check}</button>`);
      if (e.can_install) {
        ops.push(`<button class="ibtn ibtn-sm ibtn-primary" data-eng-install="${esc(e.key)}" data-tip="${esc('安装/升级\n\n安装或升级 ' + e.name + ' 运行包（走安装向导的下载源，后台执行）')}" title="安装/升级">${ICONS.install}</button>`);
        ops.push(`<button class="ibtn ibtn-sm" data-eng-dry="${esc(e.key)}" data-tip="${esc('先看会做什么\n\n只打印安装/升级计划，不动磁盘')}" title="先看会做什么">${ICONS.info}</button>`);
      }
      if (e.installed && e.path) {
        ops.push(`<button class="ibtn ibtn-sm" data-eng-open="${esc(e.key)}" data-eng-dir="${esc(e.dir || e.path)}" data-tip="${esc('打开所在文件夹\n\n' + (e.dir || e.path))}" title="打开所在文件夹">${ICONS.dir}</button>`);
      }
      const delTip = e.can_remove
        ? '删除引擎\n\n把 ' + e.name + ' 的' + (e.key === 'kobold' ? '整个目录' : '可执行文件/目录') + '挪进回收站（可手动还原）'
        : '不能删除\n\n' + (e.remove_reason || '');
      ops.push(`<button class="ibtn ibtn-sm ibtn-danger" data-eng-del="${esc(e.key)}" ${e.can_remove ? '' : 'disabled'} data-tip="${esc(delTip)}" title="删除引擎">${ICONS.del}</button>`);
      return `<tr>
        <td title="${esc(e.name)}">${esc(e.name)}</td>
        <td class="ctr">${e.installed ? '<span class="badge ok">已安装</span>' : '<span class="badge dim">未安装</span>'}</td>
        <td class="mono">${esc(e.version || '—')}</td>
        <td class="mono" title="${esc(e.path || '')}">${esc(e.path || '—')}</td>
        <td class="clip" title="${esc(e.note + (e.extra ? ' · ' + e.extra : ''))}">${esc(e.note)}${e.extra ? ' · ' + esc(e.extra) : ''}</td>
        <td class="row-ops"><div class="ops">${ops.join('')}</div></td></tr>`;
    })
    .join('') || '<tr><td colspan="6" class="empty">没有引擎信息</td></tr>';
  $('eng-note').textContent = '自动安装/升级目前只覆盖 llama.cpp（下载源在安装向导）；Basalt / KoboldCpp / Strata 请按默认路径手动放置。删除会把可执行文件或目录挪到数据目录下的「回收站/引擎」，可手动还原。';
  tb.querySelectorAll('[data-eng-check]').forEach((b) => b.addEventListener('click', async () => {
    const key = b.dataset.engCheck;
    const name = (rows.find((x) => x.key === key) || {}).name || key;
    toast('正在检查 ' + name + ' 的更新源…');
    const r = await call('engine_check', { key });
    await modal('检查更新 · ' + name, `<pre class="logbox">${esc(r.msg || '')}</pre>`, [{ label: '关闭', value: 1, cls: 'btn-ghost' }]);
  }));
  tb.querySelectorAll('[data-eng-install]').forEach((b) => b.addEventListener('click', async () => {
    if (!(await confirmBox('安装 / 升级 llama.cpp', '将按安装向导的下载源检查并安装/升级 llama.cpp 运行包（后台执行，需要联网）。继续？'))) return;
    const r = await call('wizard_job', { kind: 'install_llama', args: {} });
    toast(r.msg, r.ok);
    if (r.ok) pollEngJob();
  }));
  tb.querySelectorAll('[data-eng-dry]').forEach((b) => b.addEventListener('click', async () => {
    const r = await call('wizard_job', { kind: 'install_llama', args: { dry_run: true } });
    toast(r.msg, r.ok);
    if (r.ok) pollEngJob();
  }));
  tb.querySelectorAll('[data-eng-open]').forEach((b) => b.addEventListener('click', async () => {
    const dir = b.dataset.engDir || '';
    const r = await call('open_path', { path: dir });
    toast(r.msg, r.ok);
  }));
  tb.querySelectorAll('[data-eng-del]').forEach((b) => b.addEventListener('click', async () => {
    const key = b.dataset.engDel;
    const e = rows.find((x) => x.key === key) || {};
    if (!(await confirmBox('删除引擎 · ' + (e.name || key), `把 ${e.path || ''} 挪进回收站（引擎回收站，可手动还原）？`))) return;
    const r = await call('engine_remove', { key });
    toast(r.msg, r.ok);
    loadEngines();
    refreshService();
  }));
  setTimeout(ensureTableResize, 0);
}

function pollEngJob() {
  clearInterval(engJobTimer);
  engJobTimer = setInterval(async () => {
    const p = await call('wizard_progress', {});
    const j = p.job || {};
    $('eng-job-fill').style.width = Math.round((j.pct || 0) * 100) + '%';
    $('eng-job-fill').classList.toggle('fail', !j.busy && j.last && j.last.ok === false);
    $('eng-job-stage').textContent = j.busy ? `${j.stage}  ${Math.round((j.pct || 0) * 100)}%` : (j.last && j.last.ok != null ? (j.last.ok ? '上次完成' : '上次失败') : '空闲');
    if (!j.busy && j.last && j.last.ok != null) {
      clearInterval(engJobTimer);
      $('eng-job-last').textContent = j.last.msg || '';
      toast(`引擎任务${j.last.ok ? '完成' : '失败'}：${(j.last.msg || '').slice(0, 120)}`, !!j.last.ok);
      loadEngines();
      refreshService();
    }
  }, 1000);
}

function updateNvChSortBtn() {
  const b = $('nv-ch-sort');
  if (!b) return;
  b.title = nvChDesc ? '章节排序：倒序（新→旧），点击切换正序' : '章节排序：正序（旧→新），点击切换倒序';
  b.dataset.tip = nvChDesc ? '当前倒序（新章在上）\n\n点击切换为正序（第 1 章在上）' : '当前正序（第 1 章在上）\n\n点击切换为倒序（新章在上）';
}

// ---------------------------------------------------------------- 第 2 页：小说工坊

function closeCtxMenu() {
  const pop = $('ctx-menu');
  if (pop) pop.classList.add('hidden');
}

function openBookCtxMenu(x, y, book) {
  const pop = $('ctx-menu');
  if (!pop) return;
  const items = [
    { act: 'enter', icon: 'open', label: '进入这本书' },
    { sep: true },
    { act: 'requirements_view', icon: 'view', label: '编辑本书写作要求…' },
    { act: 'style_view', icon: 'view', label: '查看/编辑文笔和文风…' },
    { act: 'style_gen', icon: 'styleprofile', label: '总结/重新总结文笔和文风…' },
    { sep: true },
    { act: 'dir', icon: 'dir', label: '打开这本书的文件夹' },
    { act: 'export', icon: 'export', label: '导出…' },
    { act: 'delete', icon: 'del', label: '删除这本书', danger: true },
  ];
  pop.innerHTML = items
    .map((it) =>
      it.sep
        ? '<div class="ctx-sep"></div>'
        : `<button type="button" class="sel-item ctx-item${it.danger ? ' ctx-danger' : ''}" data-ctx="${it.act}"><span class="ctx-ico">${ICONS[it.icon] || ''}</span><span>${esc(it.label)}</span></button>`
    )
    .join('');
  pop.classList.remove('hidden');
  const w = pop.offsetWidth;
  const h = pop.offsetHeight;
  pop.style.left = Math.max(8, Math.min(window.innerWidth - w - 8, x)) + 'px';
  pop.style.top = Math.max(8, Math.min(window.innerHeight - h - 8, y)) + 'px';
  pop.querySelectorAll('[data-ctx]').forEach((b) =>
    b.addEventListener('click', async (ev) => {
      ev.stopPropagation();
      const act = b.dataset.ctx;
      closeCtxMenu();
      listSelBook = book;
      if (act === 'enter') return openBookDetail(book);
      if (act === 'requirements_view') return editBookRequirements(book);
      if (act === 'style_view') return viewBookStyle(book);
      if (act === 'style_gen') return generateBookStyle(book);
      onNvButton(act);
    })
  );
}

function openChapterCtxMenu(x, y, chPath) {
  const pop = $('ctx-menu');
  if (!pop) return;
  const items = [
    { act: 'view', icon: 'view', label: '查看正文' },
    { act: 'sbview', icon: 'film', label: '查看分镜' },
    { act: 'sbrecalc', icon: 'refresh', label: '重算分镜…' },
    { sep: true },
    { act: 'edit', icon: 'edit', label: '手动编辑…' },
    { act: 'revise', icon: 'revise', label: '让模型改…' },
    { sep: true },
    { act: 'del', icon: 'del', label: '删除本章', danger: true },
  ];
  pop.innerHTML = items
    .map((it) =>
      it.sep
        ? '<div class="ctx-sep"></div>'
        : `<button type="button" class="sel-item ctx-item${it.danger ? ' ctx-danger' : ''}" data-ctx="${it.act}"><span class="ctx-ico">${ICONS[it.icon] || ''}</span><span>${esc(it.label)}</span></button>`
    )
    .join('');
  pop.classList.remove('hidden');
  const w = pop.offsetWidth;
  const h = pop.offsetHeight;
  pop.style.left = Math.max(8, Math.min(window.innerWidth - w - 8, x)) + 'px';
  pop.style.top = Math.max(8, Math.min(window.innerHeight - h - 8, y)) + 'px';
  pop.querySelectorAll('[data-ctx]').forEach((b) =>
    b.addEventListener('click', async (ev) => {
      ev.stopPropagation();
      const act = b.dataset.ctx;
      closeCtxMenu();
      nvSelCh = chPath;
      const htb = $('nv-chapters').querySelector('tbody');
      if (htb) htb.querySelectorAll('tr').forEach((x) => x.classList.toggle('sel', x.dataset.ch === chPath));
      onNvChAct(act);
    })
  );
}

async function editBookRequirements(book) {
  const nm = book || activeBook();
  if (!nm) return toast('先选中一本书', false);
  const r = await call('novel_sync', { op: 'requirements_read', name: nm });
  if (!r || !r.ok) return toast((r && r.msg) || '读不到本书写作要求', false);
  const f = await formBox(`本书写作要求 ·《${nm}》`, [
    { key: 'text', label: '本书写作要求是作者硬性规定：人物之后的性格走向、禁止出现的人物/关系/情节、必须遵守的设定等；保存后蓝图、章节计划、写章、改章、验收都会作为必须遵守的硬约束注入；留空＝清除', type: 'textarea', rows: 12, value: r.msg || '' },
  ]);
  if (!f) return;
  const w = await call('novel_sync', { op: 'requirements_write', name: nm, text: f.text || '' });
  toast(w.msg, w.ok);
  if (w.ok && nvDetail && curBook === nm) loadNovelDetail();
}

async function viewBookStyle(book) {
  const nm = book || activeBook();
  if (!nm) return toast('先选中一本书', false);
  const r = await call('novel_sync', { op: 'style_profile_read', name: nm });
  if (!r || !r.ok) return toast((r && r.msg) || '读不到文笔和文风', false);
  const txt = r.msg || '';
  if (!txt.trim()) {
    return toast(`《${nm}》还没有文笔和文风文件：右键这本书点「总结/重新总结文笔和文风…」`, false);
  }
  const f = await formBox(`文笔和文风 ·《${nm}》`, [
    { key: 'text', label: '内容（文笔+文风，可直接改并保存；排大纲和下一章起都按这份写）', type: 'textarea', rows: 16, value: txt },
  ]);
  if (!f) return;
  const w = await call('novel_sync', { op: 'style_profile_write', name: nm, text: f.text });
  toast(w.msg, w.ok);
}

async function generateBookStyle(book) {
  const nm = book || activeBook();
  if (!nm) return toast('先选中一本书', false);
  if (!(await confirmBox('总结文笔和文风', `读《${nm}》最近几章正文，提取文笔和原作者文风并生成优化版，弹窗对照编辑后选用，写入这本书的《文笔和文风.md》（排大纲和写章都自动注入）。继续？`))) return;
  await startNovelJob('styleprofile', {}, nm);
}

function startGenreEdit(td, book) {
  if (td.querySelector('input')) return;
  const cur = td.textContent.trim() === '—' ? '' : td.textContent.trim();
  const inp = document.createElement('input');
  inp.className = 'genre-inline';
  inp.value = cur;
  inp.placeholder = '类型，回车保存';
  td.textContent = '';
  td.appendChild(inp);
  inp.focus();
  inp.select();
  let done = false;
  const finish = async (save) => {
    if (done) return;
    done = true;
    const val = inp.value.trim();
    if (!save || val === cur) {
      td.textContent = cur || '—';
      return;
    }
    const r = await call('novel_sync', { op: 'set_genre', name: book, genre: val });
    toast(r.msg, r.ok);
    td.textContent = r.ok ? (val || '—') : (cur || '—');
    if (r.ok) {
      const bt = $('nv-books').querySelector('tbody');
      if (bt) {
        const row = [...bt.querySelectorAll('tr[data-book]')].find((tr) => tr.dataset.book === book);
        if (row) row.dataset.genre = val;
      }
      if (nvDetailOpen && curBook === book) loadNovelDetail();
    }
  };
  inp.addEventListener('click', (ev) => ev.stopPropagation());
  inp.addEventListener('dblclick', (ev) => ev.stopPropagation());
  inp.addEventListener('keydown', (ev) => {
    if (ev.key === 'Enter') { ev.preventDefault(); inp.blur(); }
    else if (ev.key === 'Escape') { ev.preventDefault(); finish(false); }
  });
  inp.addEventListener('blur', () => finish(true));
}

async function openOutlineForm() {
  if (!curBook) return toast('先选中一本书', false);
  const d = nvDetail || {};
  const chs = d.chapters || [];
  const maxNo = chs.reduce((m, c) => Math.max(m, Number(c.no) || 0), 0);
  const start = maxNo + 1;
  const plan = d.plan || {};
  const curTotal = Number(plan.total) || 0;
  const plannedMax = Number(plan.planned_max) || 0;
  const defTotal = curTotal > 0 ? curTotal : Math.max(start - 1 + 30, plannedMax);
  let vols = Array.isArray(d.plan_volumes) && d.plan_volumes.length ? d.plan_volumes : [];
  if (!vols.length) vols = [{ end: '', content: '' }];
  const delBtn = '<button type="button" class="ibtn ibtn-sm ibtn-danger of-del" title="删这一卷">×</button>';
  const rowsHtml = vols
    .map(
      (v) => `<div class="of-vol"><div class="of-range">第 <span class="of-start"></span>–<input class="of-end" type="number" min="1" value="${v.end ? esc(v.end) : ''}" placeholder="自动"> 章</div><input class="of-content" value="${esc(v.content || '')}" placeholder="这一卷干什么">${delBtn}</div>`
    )
    .join('');
  const html = `<div id="of-root" data-start="${start}" data-def-total="${defTotal}">
    <div class="form-row">
      <label>计划结束章节数（总章数）<input id="of_total" type="number" min="1" value="${curTotal > 0 ? curTotal : ''}" placeholder="默认 ${defTotal}"></label>
      <label>结局（一句话，可空）<input id="of_ending" value="${esc(plan.ending || '')}" placeholder="最后一章怎么收"></label>
    </div>
    <div class="of-vols-head"><b>分卷</b><span class="muted small">起始章与最后一卷结束章自动算；结束章留空按自动（灰色）</span><button type="button" class="ibtn ibtn-sm" id="of-add" data-tip="加一卷\n\n在分卷列表末尾加一卷" title="加一卷" aria-label="加一卷">${ICONS.plus}</button></div>
    <div id="of-vols">${rowsHtml}</div>
    <p class="muted small">留空的按默认保存：总章数用默认值，卷内容空的写「（待补）」；最后一卷结束章固定＝总章数。</p>
  </div>`;
  const res = await modal('全书计划', html, [
    { label: '取消', value: null, cls: 'btn-ghost' },
    { label: '保存', cls: 'btn-primary', collectKind: 'outline_form' },
  ], { width: 760, height: 620, script: 'outline_form' });
  if (!res || !res.total) return;
  const r = await call('novel_sync', { op: 'plan_full_save', name: curBook, total: res.total, ending: res.ending || '', volumes: res.volumes || [] });
  toast(r.msg, r.ok);
  loadNovelDetail();
}

async function exportBook(book) {
  if (!book) return toast('先选中一本书', false);
  const pick = await call('file_pick', { title: '选择导出到的文件夹', dir: true });
  if (!pick || !pick.ok || !pick.path) {
    if (pick && !pick.cancel && pick.msg) toast(pick.msg, false);
    return;
  }
  const f = await formBox('导出 · ' + book, [
    { key: 'dir', label: '已选文件夹', value: pick.path },
    { key: 'fmt', label: '格式', type: 'select', value: 'txt', options: [
      { value: 'txt', label: 'TXT 纯文本' },
      { value: 'md', label: 'Markdown (.md)' },
      { value: 'html', label: 'HTML 单文件（带目录）' },
      { value: 'epub', label: 'EPUB 电子书' },
    ] },
    { key: 'split', label: '按章拆分（每章一个文件，仅 TXT/MD/HTML；导出到 所选文件夹/书名/ 下）', type: 'check', value: false },
  ]);
  if (!f) return;
  const fmt = f.fmt || 'txt';
  const dir = (f.dir || pick.path || '').trim();
  if (!dir) return toast('导出文件夹不能为空', false);
  const out = f.split && fmt !== 'epub' ? `${dir}/${book}` : `${dir}/${book}.${fmt}`;
  const r = await call('novel_sync', { op: 'export', name: book, out, format: fmt, split: !!f.split });
  toast(r.msg, r.ok);
}

function updateArchiveBtn() {
  const btn = document.querySelector('#nv-list-view [data-nv="archive"]');
  if (!btn) return;
  const b = nvBooksCache.find((x) => x.name === listSelBook);
  const locked = !!(b && b.archived);
  btn.disabled = locked;
  if (locked) {
    const tip = '归档收官…\n\n这本书已经归档了；先到「归档列表」回档后再操作';
    btn.title = tip;
    btn.dataset.tip = tip;
  } else {
    const m = BTN_META['nv:archive'];
    btn.title = '';
    btn.dataset.tip = m ? m[1] + (m[2] ? '\n\n' + m[2] : '') : '';
  }
}

async function openNovelArchives() {
  while (true) {
    const r = await call('novel_sync', { op: 'archive_list' });
    if (!r || !r.ok) return toast((r && r.msg) || '读取归档列表失败', false);
    const rows = r.rows || [];
    const body = rows.length
      ? `<div class="table-wrap"><table><thead><tr><th>书名</th><th>归档时间</th><th class="num">压缩后</th><th class="num">原始大小</th><th>归档内容</th><th style="width:100px">操作</th></tr></thead><tbody>` +
        rows.map((x) => {
          const src = (x.sources || []).map((s) => `${esc(s.name)} ${s.files || 0} 个`).join('、') || '无历史文件（仅锁定）';
          return `<tr><td>${esc(x.name || '')}${x.archived ? ' <span class="badge warn">已归档</span>' : ''}</td>
            <td class="mono">${esc(x.created || '')}</td>
            <td class="num">${fmt(x.compressed_bytes || 0)} B</td>
            <td class="num">${fmt(x.original_bytes || 0)} B</td>
            <td class="clip" title="${esc(src)}">${src}</td>
            <td class="ctr"><button type="button" class="ibtn ibtn-sm" data-arcrestore="${esc(x.id || '')}" data-arcname="${esc(x.name || '')}" data-tip="回档\n\n把这本书从归档还原回当前版本" title="回档" aria-label="回档">${ICONS.snapback}</button></td></tr>`;
        }).join('') +
        '</tbody></table></div>'
      : '<p class="muted">还没有归档。先在作品列表选中写完的书，点「归档收官…」。</p>';
    const res = await modal('归档列表', body, [
      { label: '打开归档文件夹', value: { act: 'dir' }, cls: 'btn-ghost' },
      { label: '关闭', value: { act: 'close' }, cls: 'btn-ghost' },
    ], { width: 960, height: 560, script: 'novel_archives' });
    if (!res || res.act === 'close') return;
    if (res.act === 'dir') {
      const rr = await call('open_path', { path: (nvRootDir || '') + '/归档' });
      if (rr && !rr.ok) toast(rr.msg || '打不开归档文件夹', false);
      continue;
    }
    if (res.act === 'restore') {
      const nm = res.name || '';
      if (!(await confirmBox('回档解压', `把${nm ? '《' + nm + '》' : '这个归档'}的历史产物解压放回原位，并解除归档锁定？`))) continue;
      const rr = await call('novel_sync', { op: 'archive_restore', id: res.id });
      toast(rr.msg, rr.ok);
      if (rr.ok) {
        nvArchived = false;
        loadNovel();
        if (nvDetailOpen && curBook) loadNovelDetail();
      }
      continue;
    }
  }
}

async function loadNovel() {
  const v = await call('novel_view', {});
  nvRootDir = v.root || '';
  $('nv-root').textContent = '作品目录：' + (v.root || '');
  const books = v.books || [];
  nvBooksCache = books;
  let bookOrder = [];
  try {
    const raw = JSON.parse(localStorage.getItem('sb_book_order') || '[]');
    if (Array.isArray(raw)) bookOrder = raw.filter((x) => typeof x === 'string');
  } catch (e) {}
  if (bookOrder.length) {
    books.sort((a, b) => {
      const ia = bookOrder.indexOf(a.name), ib = bookOrder.indexOf(b.name);
      if (ia >= 0 && ib >= 0) return ia - ib;
      if (ia >= 0) return -1;
      if (ib >= 0) return 1;
      return 0;
    });
  }
  if (!listSelBook || !books.some((b) => b.name === listSelBook)) listSelBook = books.length ? books[0].name : '';
  updateArchiveBtn();
  const tb = $('nv-books').querySelector('tbody');
  if (!books.length) {
    tb.innerHTML = '<tr><td colspan="9" class="empty">作品目录里还没有书</td></tr>';
  } else {
    const enterSvg = '<svg viewBox="0 0 24 24"><path d="M5 12h13M13 6l6 6-6 6"/></svg>';
    tb.innerHTML = books
      .map(
        (b) => `<tr data-book="${esc(b.name)}" class="${b.name === listSelBook ? 'sel' : ''}">
        <td class="drag-cell"><span class="drag-grip" title="按住拖动排序">⋮⋮</span></td>
        <td title="${esc(b.name)}">${esc(b.name)}${b.archived ? ' <span class="badge warn">已归档</span>' : ''}</td><td class="genre-cell" data-genre-book="${esc(b.name)}" title="点击直接改类型">${esc(b.genre || '—')}</td>
        <td class="num">${b.chapters}</td><td class="num">${fmt(b.words)}</td>
        <td class="ctr">${b.has_cards ? '<span class="badge ok">有</span>' : '<span class="badge warn">无</span>'}</td>
        <td class="ctr">${b.has_cast ? '<span class="badge ok">有</span>' : '<span class="badge warn">无</span>'}</td>
        <td class="mono">${tsFmt(b.updated)}</td>
        <td class="ctr"><button type="button" class="ibtn ibtn-sm" data-book-export="${esc(b.name)}" data-tip="导出…&#10;&#10;导出成 TXT / Markdown / HTML / EPUB（可勾按章拆分）" title="导出">${ICONS.export}</button> <button type="button" class="ibtn ibtn-sm ibtn-primary" data-book-open="${esc(b.name)}" data-tip="进入这本书\n\n打开这本书的写作台/记忆卡/章节/计划/大纲（同双击）" title="进入">${enterSvg}</button> <button type="button" class="ibtn ibtn-sm ibtn-danger" data-book-del="${esc(b.name)}" data-tip="删除这本书\n\n整本挪进回收站（可还原）" title="删除这本书">${ICONS.del}</button></td></tr>`
      )
      .join('');
    tb.querySelectorAll('tr[data-book]').forEach((tr) => {
      tr.addEventListener('click', (ev) => {
        if (ev.target.closest && ev.target.closest('[data-book-open]')) return;
        listSelBook = tr.dataset.book;
        tb.querySelectorAll('tr').forEach((x) => x.classList.toggle('sel', x === tr));
        updateArchiveBtn();
      });
      tr.addEventListener('dblclick', (ev) => {
        if (ev.target.closest && ev.target.closest('input')) return;
        openBookDetail(tr.dataset.book);
      });
      tr.addEventListener('contextmenu', (ev) => {
        ev.preventDefault();
        listSelBook = tr.dataset.book;
        tb.querySelectorAll('tr').forEach((x) => x.classList.toggle('sel', x === tr));
        openBookCtxMenu(ev.clientX, ev.clientY, tr.dataset.book);
      });
    });
    tb.querySelectorAll('[data-book-export]').forEach((b) => b.addEventListener('click', (ev) => {
      ev.stopPropagation();
      exportBook(b.dataset.bookExport);
    }));
    tb.querySelectorAll('[data-book-open]').forEach((b) => b.addEventListener('click', (ev) => {
      ev.stopPropagation();
      openBookDetail(b.dataset.bookOpen);
    }));
    tb.querySelectorAll('[data-book-del]').forEach((b) => b.addEventListener('click', async (ev) => {
      ev.stopPropagation();
      listSelBook = b.dataset.bookDel;
      const tr = b.closest('tr');
      if (tr) tb.querySelectorAll('tr').forEach((x) => x.classList.toggle('sel', x === tr));
      await onNvButton('delete');
    }));
    tb.querySelectorAll('td.genre-cell').forEach((td) => {
      td.addEventListener('click', (ev) => {
        ev.stopPropagation();
        const tr = td.closest('tr');
        if (tr) {
          listSelBook = tr.dataset.book;
          tb.querySelectorAll('tr').forEach((x) => x.classList.toggle('sel', x === tr));
        }
        startGenreEdit(td, td.dataset.genreBook);
      });
      td.addEventListener('dblclick', (ev) => ev.stopPropagation());
    });
    tb.querySelectorAll('.drag-grip').forEach((grip) => {
      grip.addEventListener('mousedown', (ev) => {
        if (ev.button !== 0) return;
        ev.preventDefault();
        ev.stopPropagation();
        const tr = grip.closest('tr');
        if (!tr) return;
        tr.classList.add('dragging');
        const onMove = (e) => {
          const rows = [...tb.querySelectorAll('tr[data-book]')];
          for (const r of rows) {
            if (r === tr) continue;
            const b = r.getBoundingClientRect();
            if (e.clientY >= b.top && e.clientY <= b.bottom) {
              if (e.clientY < b.top + b.height / 2) tb.insertBefore(tr, r);
              else tb.insertBefore(tr, r.nextSibling);
              break;
            }
          }
        };
        const onUp = () => {
          document.removeEventListener('mousemove', onMove);
          document.removeEventListener('mouseup', onUp);
          tr.classList.remove('dragging');
          const order = [...tb.querySelectorAll('tr[data-book]')].map((r) => r.dataset.book).filter(Boolean);
          try { localStorage.setItem('sb_book_order', JSON.stringify(order)); } catch (e) {}
          loadNovel();
        };
        document.addEventListener('mousemove', onMove);
        document.addEventListener('mouseup', onUp);
      });
    });
  }
  setTimeout(ensureTableResize, 0);
  const sel = $('nv-srv');
  const svcs = v.services || [];
  const prev = sel.value;
  sel.innerHTML = svcs.length
    ? svcs.map((s) => {
        if (s.engine === 'remote') {
          const label = s.label || s.file || '远程模型';
          const meta = [s.provider_name || s.alias, `上下文 ${ctxLabel(s.ctx)}`].filter(Boolean).join(' · ');
          const name = label !== s.file && s.file ? `${label} · ${s.file}` : label;
          return `<option value="${s.port}|${esc(s.file)}|${s.ctx}">${esc(name)}${meta ? '（' + esc(meta) + '）' : ''}</option>`;
        }
        return `<option value="${s.port}|${esc(s.file)}|${s.ctx}">:${s.port} ${esc(s.file)}${s.alias ? '（' + esc(s.alias) + '）' : ''}（ctx ${s.ctx}）</option>`;
      }).join('')
    : '<option value="">（没有就绪的模型服务）</option>';
  if (prev && [...sel.options].some((o) => o.value === prev)) sel.value = prev;
  if (nvTopView !== 'books') { /* CHG-027/029：流程或 Skill 顶层视图下不重刷作品/详情显隐 */ }
  else if (nvDetailOpen && curBook && books.some((b) => b.name === curBook)) {
    $('nv-list-view').classList.add('hidden');
    $('nv-detail').classList.remove('hidden');
    setTimeout(ensureTableResize, 30);
    loadNovelDetail().catch((e) => toast('读作品详情失败：' + e, false));
  } else {
    nvDetailOpen = false;
    $('nv-detail').classList.add('hidden');
    $('nv-list-view').classList.remove('hidden');
  }
}

async function editSkillFile(it) {
  const rd = await call('novel_skill_read', { path: it.path });
  if (!rd || !rd.ok) return toast((rd && rd.msg) || '读取 Skill 文件失败', false);
  const label = `${it.kind} · ${it.model}${it.remote ? '（尚未针对远程模型调试，可自行修改适配）' : ''}`;
  const html = `<div class="mf fill-edit"><span>${esc(label)}<br><span class="muted small mono">${esc(it.path)}</span></span><textarea id="skill_edit" rows="20" class="mono">${esc(rd.text || '')}</textarea></div>`;
  const f = await modal('编辑 ' + (it.file || 'Skill') + (it.model ? ' · ' + it.model : ''), html, [
    { label: '取消', value: null, cls: 'btn-ghost' },
    { label: '保存', cls: 'btn-primary', collectKind: 'skill_edit' },
  ], { width: 860, height: 720 });
  if (!f) return;
  const wr = await call('novel_skill_write', { path: it.path, text: f.text || '' });
  toast(wr.msg, wr.ok);
}

async function openPromptEditor(it) {
  const rd = await call('novel_prompt_read', { path: it.path });
  if (!rd || !rd.ok) return toast((rd && rd.msg) || '读取提示词失败', false);
  const items = Array.isArray(it.placeholder_items) && it.placeholder_items.length
    ? it.placeholder_items
    : (it.placeholders || []).map((name) => ({ name, desc: '' }));
  const phs = items.map((p) => `<button type="button" class="ph-chip" data-ph="${esc(p.name)}" data-desc="${esc(p.desc || '')}" title="点击插入 {{${esc(p.name)}}}：${esc(p.desc || '程序插入的固定内容')}"><span class="ph-mark"></span><span class="ph-tok">${esc(p.name)}</span><span class="ph-desc">${esc(p.desc || '')}</span></button>`).join('');
  const html = `<div class="prompt-editor" data-pid="${esc(it.id || '')}" data-ppath="${esc(it.path || '')}">
    <div class="ph-head"><span id="ph_status" class="ph-status"></span><span class="hint small">点缺失的占位符插入到光标处；插入后该标签暂时隐藏，删掉正文里的占位符会自动恢复</span><span class="ph-tools" style="margin-left:auto;display:flex;gap:6px"><button type="button" class="ibtn ibtn-sm" data-ppreview="1" data-tip="用示例数据渲染，看见喂给模型的形状（不跑模型）" title="注入预览">${ICONS.view}</button><button type="button" class="ibtn ibtn-sm" data-preset="1" data-tip="用出厂默认覆盖当前编辑（先算账再确认，可恢复）" title="恢复默认">${ICONS.revert}</button></span></div>
    <div class="ph-bar" id="ph_bar">${phs}</div>
    <textarea id="prompt_edit" class="mono" data-placeholders="${esc((it.placeholders || []).join(','))}">${esc(rd.text || '')}</textarea>
    <div class="prompt-preview hidden" data-ppanel="1" style="flex:0 1 42%;min-height:0;display:flex;flex-direction:column;gap:6px;border:1px solid var(--line-soft);border-radius:10px;padding:8px 10px;background:rgba(9,15,30,0.55)"><div class="ph-head"><span id="pp_title" class="hint small"></span><button type="button" class="ibtn ibtn-sm" data-ppclose="1" title="关闭预览">${ICONS.del}</button></div><pre id="pp_body" class="mono" style="flex:1 1 auto;min-height:0;margin:0;overflow:auto;white-space:pre-wrap"></pre></div>
    <span id="prompt_err" class="hint bad"></span>
    <span class="hint small">${esc(it.note || '')}</span>
  </div>`;
  const f = await modal('编辑功能提示词 · ' + it.name + (it.model ? ' · ' + it.model : ''), html, [
    { label: '取消', value: null, cls: 'btn-ghost' },
    { label: '保存', cls: 'btn-primary', collectKind: 'prompt_edit' },
  ], { width: 980, height: 760, script: 'prompt_edit', onEvent: (action, payload) => { if (action === 'toast') toast((payload && payload.msg) || '', payload ? payload.ok !== false : true); } });
  if (!f) return;
  const wr = await call('novel_prompt_write', { path: it.path, text: f.text || '' });
  toast(wr.msg, wr.ok);
}

// CHG-027 由弹框改为页内嵌；CHG-029 再升为第三顶层视图 #nv-skill-view 全页承载（类别表、本地/远程标签页、编辑/恢复默认入口全保留）
async function renderSkillPanel() {
  const box = $('nv-skill-panel');
  if (!box) return;
  const note = $('nv-skill-note');
  const [rs, rp] = await Promise.all([call('novel_skill_list', {}), call('novel_prompt_list', {})]);
  if (!rs || !rs.ok) {
    if (note) note.textContent = '读取失败';
    box.innerHTML = '<p class="muted small">读取 Skill 文件列表失败，切到其他顶层页再切回「Skill与提示词」重试。</p>';
    return;
  }
  const skills = (rs.items || []).map((x) => ({ ...x, _type: 'skill' }));
  const prompts = ((rp && rp.ok && rp.items) || []).map((x) => ({ ...x, _type: 'prompt' }));
  const items = skills.concat(prompts);
  if (note) note.textContent = `共 ${items.length} 项 · 编辑后自动刷新`;
  const rowOf = (it, i) => {
    const state = it.exists ? `<span class="badge ok">已创建</span> <span class="muted">${it.chars} 字</span>` : '<span class="badge dim">未创建</span>';
    const file = it._type === 'prompt' ? `${esc(it.name || '')}<br><span class="muted small mono">${esc(it.file || '')}</span>` : `<span class="mono">${esc(it.file || '')}</span>`;
    return `<tr>
      <td>${esc(it.kind || '')}</td>
      <td>${esc(it.category || (it._type === 'skill' ? '技能' : ''))}</td>
      <td>${file}</td>
      <td class="mono clip" title="${esc(it.path || '')}">${esc(it.path || '')}</td>
      <td class="ctr" title="${esc(it.note || '')}">${state}</td>
      <td class="ctr"><button class="ibtn ibtn-sm" data-skill-pick="${i}" data-tip="编辑 ${esc(it.file || it.name || '')}\n\n${esc(it.note || '')}" title="编辑">${ICONS.edit}</button></td>
    </tr>`;
  };
  const rowsFor = (remote) => items
    .map((it, i) => ({ it, i }))
    .filter((x) => (x.it.remote === true) === remote)
    .map((x) => rowOf(x.it, x.i))
    .join('') || `<tr><td colspan="6" class="empty">没有${remote ? '远程' : '本地'}模型的 Skill / 提示词文件</td></tr>`;
  const tableHtml = (remote) => `<div class="table-wrap skill-tbl"><table id="skill-list-table-${remote ? 'remote' : 'local'}"><thead><tr><th style="width:90px">类型</th><th style="width:90px">类别</th><th style="width:260px">名称 / 文件</th><th>路径</th><th class="ctr" style="width:120px">状态</th><th class="ctr" style="width:70px">操作</th></tr></thead><tbody>${rowsFor(remote)}</tbody></table></div>`;
  box.innerHTML = `<p class="muted small">这里列软件级写作 Skill 和功能提示词，本地模型和远程模型用标签页分开；每本书自己只有「文笔和文风.md」，不在这里列。功能提示词里的 {{占位符}} 由程序插入文件内容，必须原样保留，周边提示词可自由修改。功能提示词按类别分组；编辑时可注入预览（示例数据）与恢复默认。</p>
    <div class="subtabs skill-tabs" id="skill-tabs">
      <button type="button" class="subtab on" data-skill-tab="local">本地模型</button>
      <button type="button" class="subtab" data-skill-tab="remote">远程模型 <span class="badge warn">未调试</span></button>
    </div>
    <div class="skill-pane" data-skill-pane="local">${tableHtml(false)}</div>
    <div class="skill-pane hidden" data-skill-pane="remote">${tableHtml(true)}</div>`;
  const tabs = box.querySelectorAll('[data-skill-tab]');
  const panes = box.querySelectorAll('[data-skill-pane]');
  tabs.forEach((btn) => btn.addEventListener('click', (ev) => {
    ev.preventDefault();
    ev.stopPropagation();
    const val = btn.dataset.skillTab;
    tabs.forEach((x) => x.classList.toggle('on', x === btn));
    panes.forEach((p) => p.classList.toggle('hidden', p.dataset.skillPane !== val));
  }));
  box.querySelectorAll('[data-skill-pick]').forEach((b) => b.addEventListener('click', async (ev) => {
    ev.stopPropagation();
    const it = items[Number(b.dataset.skillPick)];
    if (!it) return;
    if (it._type === 'prompt') await openPromptEditor(it);
    else await editSkillFile(it);
    renderSkillPanel(); // 编辑结束回面板即刷新状态与字数
  }));
}
function activeBook() {
  return nvDetailOpen ? curBook : listSelBook;
}

function openBookDetail(name) {
  if (!name) return toast('先选中一本书', false);
  curBook = name;
  listSelBook = name;
  nvDetailOpen = true;
  nvSelCard = '';
  nvCardChecked = new Set();
  nvSelCh = '';
  nvSelPlanNo = null;
  nvTimeline = null;
  nvTimelineDirty = false;
  nvTlZoom = 1;
  nvEmotion = null;
  nvEmotionDirty = false;
  nvEmZoom = 1;
  nvEmoAutoBook = '';
  nvPower = null;
  nvPowerDirty = false;
  nvPwZoom = 1;
  nvPwAutoBook = '';
  nvLastBook = name; // CHG-027：节点弹框「跳到操作入口」依赖会话最近进书记录
  setNvTopTab('books');
  $('nv-flow-view').classList.add('hidden');
  $('nv-skill-view').classList.add('hidden');
  $('nv-list-view').classList.add('hidden');
  $('nv-detail').classList.remove('hidden');
  setTimeout(ensureTableResize, 30);
  loadNovelDetail()
    .then(() => {
      checkImportGate(name, true); // QCK-293：进书即查暂停断点，有则亮 ▶ 并提示
      // QCK-302：cast/fac/items 任一子页可见都要重载，防止切书后势力/物品页拿旧书内存
      const castVisible = ['cast', 'fac', 'items'].some((v) => {
        const pane = document.querySelector(`[data-pane="nv"][data-val="${v}"]`);
        return pane && !pane.classList.contains('hidden');
      });
      if (castVisible) {
        pendingCastBook = name;
        loadNovelCastTab();
      }
    })
    .catch((e) => toast('读作品详情失败：' + e, false));
}

function backToBookList() {
  nvDetailOpen = false;
  setNvTopTab('books');
  $('nv-detail').classList.add('hidden');
  $('nv-list-view').classList.remove('hidden');
  loadNovel();
}

// CHG-027：顶层视图切换——显隐 #nv-list-view / #nv-flow-view；CHG-029 扩第三视图 #nv-skill-view（Skill 与提示词全页承载）；
// 三视图互斥显隐；进书详情仍从作品视图进（openBookDetail 会把顶层切回作品），返回回作品视图。
let nvTopView = 'books';
function setNvTopTab(view) {
  nvTopView = view === 'flow' ? 'flow' : view === 'skill' ? 'skill' : 'books';
  document.querySelectorAll('#page-novel .nv-top-tabs .subtab').forEach((b) => b.classList.toggle('on', b.dataset.nvt === nvTopView));
}
async function selectNvTopView(view) {
  setNvTopTab(view);
  const flow = $('nv-flow-view');
  const skill = $('nv-skill-view');
  $('nv-list-view').classList.add('hidden');
  flow.classList.add('hidden');
  skill.classList.add('hidden');
  if (nvDetailOpen) $('nv-detail').classList.add('hidden');
  if (nvTopView === 'flow') {
    flow.classList.remove('hidden');
    if (!nvPipeline) {
      try {
        const r = await call('novel_pipeline', {});
        nvPipeline = (r && Array.isArray(r.nodes) && r.nodes.length) ? r : null;
      } catch (e) { nvPipeline = null; }
    }
    renderFlowTab();
  } else if (nvTopView === 'skill') {
    skill.classList.remove('hidden');
    renderSkillPanel();
  } else {
    if (nvDetailOpen) $('nv-detail').classList.remove('hidden');
    else $('nv-list-view').classList.remove('hidden');
  }
}

function nvSrv() {
  const v = $('nv-srv').value || '';
  const [port, model, ctx] = v.split('|');
  return { port: Number(port || 0), model: model || 'local', ctx: Number(ctx || 16384) };
}

async function loadNovelDetail() {
  if (!curBook) return;
  const d = await call('novel_detail', { name: curBook });
  nvDetail = d;
  nvArchived = !!d.archived;
  $('nv-book-name').textContent = `《${curBook}》` + (d.meta && d.meta.genre ? ` · ${d.meta.genre}` : '');
  const archTag = $('nv-archived-tag');
  if (archTag) archTag.classList.toggle('hidden', !nvArchived);
  // 记忆卡表
  const cards = d.cards || [];
  const ctb = $('nv-cards').querySelector('tbody');
  ctb.innerHTML = cards
    .map((c, i) => {
      const opening = (c.text || '').replace(/\n/g, ' ').slice(0, 18);
      return `<tr data-card="${esc(c.name)}" class="${c.name === nvSelCard ? 'sel' : ''}">
        <td class="ctr"><input type="checkbox" data-cardck="${esc(c.name)}" ${nvCardChecked.has(c.name) ? 'checked' : ''}></td>
        <td>${esc(c.name)}</td><td class="num">${fmt(c.chars || 0)}</td>
        <td class="mono">${tsFmt(c.mtime)}</td><td class="clip">${esc(opening)}</td></tr>`;
    })
    .join('');
  ctb.querySelectorAll('tr').forEach((tr) =>
    tr.addEventListener('click', (ev) => {
      if (ev.target.tagName === 'INPUT') return;
      nvSelCard = tr.dataset.card;
      ctb.querySelectorAll('tr').forEach((x) => x.classList.toggle('sel', x === tr));
      $('nv-card-sel').textContent = '选中：' + nvSelCard + (nvCardChecked.size ? ` ｜ 勾选 ${nvCardChecked.size}` : '');
    })
  );
  ctb.querySelectorAll('tr').forEach((tr) => tr.addEventListener('dblclick', () => { nvSelCard = tr.dataset.card; onNvCardAct('edit'); }));
  ctb.querySelectorAll('input[data-cardck]').forEach((cb) =>
    cb.addEventListener('change', () => {
      if (cb.checked) nvCardChecked.add(cb.dataset.cardck);
      else nvCardChecked.delete(cb.dataset.cardck);
      $('nv-card-sel').textContent = '选中：' + (nvSelCard || '—') + (nvCardChecked.size ? ` ｜ 勾选 ${nvCardChecked.size}` : '');
    })
  );
  $('nv-card-sel').textContent = (nvSelCard ? '选中：' + nvSelCard : '') + (nvCardChecked.size ? ` ｜ 勾选 ${nvCardChecked.size}` : '');
  // 章节表（默认倒序：最新章节在最上面，可用表头按钮切换）
  const chsAll = d.chapters || [];
  const chs = [...chsAll].sort((a, b) => (a.no || 0) - (b.no || 0));
  if (nvChDesc) chs.reverse();
  $('nv-ch-count').textContent = `${chsAll.length} 章 · ${nvChDesc ? '倒序' : '正序'}`;
  if (nvSelCh && !chsAll.some((c) => c.path === nvSelCh)) nvSelCh = '';
  updateNvChSortBtn();
  const htb = $('nv-chapters').querySelector('tbody');
  // CHG-020：已写章节表加 事件/情绪/钩子 列——两级来源（已写计划任务行 → 分镜摘要 → 空），分镜摘要走按书缓存
  await ensureNvSbSum();
  const wrows = d.written_rows || [];
  const sbrows = nvSbSum.book === curBook && nvSbSum.rows ? nvSbSum.rows : [];
  htb.innerHTML = chs.length
    ? chs
        .map((c) => {
          const br = nvChapterBreak(c.no, wrows, sbrows);
          const evTxt = br ? (br.events || []).map((e, i) => (i + 1) + '.' + e).join(' ') : '';
          const moodHtml = br ? String(br.mood || '').split(/\s+(?=\d+\.)/).filter((x) => x.trim()).map(esc).join('<br>') : '';
          const hookTxt = br ? br.hook || '' : '';
          const dash = '<td class="ctr muted">—</td>';
          return `<tr data-ch="${esc(c.path)}" class="${c.path === nvSelCh ? 'sel' : ''}">
        <td class="num mono">${c.no}</td><td>${esc(c.title)}</td>
        ${br ? `<td class="clip" title="${esc(evTxt)}">${esc(evTxt)}</td><td>${moodHtml}</td><td class="clip" title="${esc(hookTxt)}">${esc(hookTxt)}</td>` : dash + dash + dash}
        <td class="num">${fmt(c.words)}</td><td class="mono">${tsFmt(c.mtime)}</td></tr>`;
        })
        .join('')
    : '<tr><td colspan="7" class="empty">还没有章节</td></tr>';
  htb.querySelectorAll('tr').forEach((tr) =>
    tr.addEventListener('click', () => {
      nvSelCh = tr.dataset.ch;
      htb.querySelectorAll('tr').forEach((x) => x.classList.toggle('sel', x === tr));
    })
  );
  htb.querySelectorAll('tr').forEach((tr) => tr.addEventListener('dblclick', () => { nvSelCh = tr.dataset.ch; onNvChAct('edit'); }));
  htb.querySelectorAll('tr[data-ch]').forEach((tr) => tr.addEventListener('contextmenu', (ev) => {
    ev.preventDefault();
    nvSelCh = tr.dataset.ch;
    htb.querySelectorAll('tr').forEach((x) => x.classList.toggle('sel', x === tr));
    openChapterCtxMenu(ev.clientX, ev.clientY, tr.dataset.ch);
  }));
  // 章节计划表（长书后端按当前进度给窗口；QCK-238 已写/未写同文件分节，前端按 written 切视图）
  const prow_pack = d.plan_rows && !Array.isArray(d.plan_rows) ? d.plan_rows : { rows: d.plan_rows || [], total: (d.plan_rows || []).length, start: 0, limit: 0 };
  const pl = d.plan || {};
  nvPlanPack = prow_pack;
  nvPlanNoteBase = `总章数 ${pl.total ?? '—'} · 已排到第 ${pl.planned_max ?? 0} 章 · 结局：${pl.ending || '—'}`;
  renderNvPlanRows();
  $('nv-gap-warn').textContent = d.gap_warn || ((d.gap || []).length ? `有 ${d.gap.length} 章缺任务单` : '');
  $('nv-plan-text').value = d.outline_txt || '';
  if (!nvTimelineDirty || !nvTimeline) {
    nvTimeline = d.timeline || { version: 1, current: { day: 1, time: '', place: '' }, events: [] };
    renderTimelineTab();
  }
  // CHG-023：情感线派生视图（lit/locked/current 后端只读派生；编辑期前端同规则重算）
  if (!nvEmotionDirty || !nvEmotion) {
    nvEmotion = d.emotion || { version: 1, have: 0, frontier: 0, lines: [] };
    renderEmotionTab();
  }
  // REQ-006：开书/导入后 plan 就绪且情感线缺（lines 空）→ 自动提取一次（force=false，后端幂等门兜底；每本书每轮详情会话只发起一次，不重复静默全书重提）
  const emPlanReady = (((d.plan || {}).planned_max) || 0) > 0;
  if (emPlanReady && !nvArchived && !nvJobWasBusy && !(nvEmotion.lines || []).length && nvEmoAutoBook !== curBook) {
    nvEmoAutoBook = curBook;
    startNovelJob('emotion_extract', { ...nvSrv(), force: false });
  }
  // CHG-024：实力体系派生视图（lit/locked/current 后端只读派生；编辑期前端同规则重算）
  if (!nvPowerDirty || !nvPower) {
    nvPower = d.power || { version: 1, have: 0, frontier: 0, dimensions: [], chars: [], factions: [], changes: [] };
    renderPowerTab();
  }
  // REQ-006：开书/导入后 plan 就绪、维度已定义而变化缺 → 自动提取一次（force=false，后端幂等门兜底；每本书每轮详情会话只发起一次）
  const pwPlanReady = (((d.plan || {}).planned_max) || 0) > 0;
  if (pwPlanReady && !nvArchived && !nvJobWasBusy && (nvPower.dimensions || []).length && !(nvPower.changes || []).length && nvPwAutoBook !== curBook) {
    nvPwAutoBook = curBook;
    startNovelJob('power_extract', { ...nvSrv(), force: false });
  }
  // CHG-027：流程登记表改由独立只读 RPC novel_pipeline 在顶层流程视图进入时加载，与书详情解耦
  applyNvArchiveLock(nvArchived);
  setTimeout(ensureTableResize, 0);
}

function applyNvArchiveLock(locked) {
  const detail = $('nv-detail');
  if (!detail) return;
  const readOnly = {
    'data-nvact': ['cast', 'blueprint', 'snaps', 'cancel'],
    'data-nvch': ['view', 'sbview', 'last'],
    'data-nvplan': ['health', 'view'],
    'data-nvcard': ['view'],
  };
  detail.querySelectorAll('[data-nvact],[data-nvch],[data-nvplan],[data-nvcard],[data-cast],[data-castrow],[data-nvtl],[data-nvem],[data-nvpw]').forEach((b) => {
    if (!locked) {
      if (b.dataset.arcLocked === '1') { b.disabled = false; delete b.dataset.arcLocked; }
      return;
    }
    const ro = Object.keys(readOnly).some((k) => b.hasAttribute(k) && readOnly[k].includes(b.getAttribute(k)));
    if (ro) return;
    if (!b.disabled) { b.dataset.arcLocked = '1'; b.disabled = true; }
  });
  detail.querySelectorAll('textarea, select, input').forEach((el) => {
    if (!locked) {
      if (el.dataset.arcLocked === '1') { el.disabled = false; delete el.dataset.arcLocked; }
      return;
    }
    if (!el.disabled) { el.dataset.arcLocked = '1'; el.disabled = true; }
  });
}

function fmtPlanHealthItem(x) {
  if (typeof x === 'string') return x;
  if (!x || typeof x !== 'object') return '';
  if (x.text) return String(x.text);
  if (x.msg) return String(x.msg);
  return '';
}

// QCK-238：章节计划表按 已写/未写 视图渲染（后端窗口包是两段计划行的并集，这里纯客户端过滤）
// CHG-020：已写章节表的分镜摘要按书缓存——进书取一次、作业结束/重算分镜后失效，轮询命中缓存零 RPC。
let nvSbSum = { book: '', rows: null };
async function ensureNvSbSum() {
  if (!curBook) return;
  if (nvSbSum.book === curBook && nvSbSum.rows) return;
  const book = curBook;
  const r = await call('novel_sync', { op: 'storyboard_summaries', name: book }).catch(() => null);
  if (curBook !== book) return; // 切书竞态：不缓存错书数据，新书进书时自然重取
  nvSbSum = { book, rows: r && r.ok && Array.isArray(r.rows) ? r.rows : [] };
}
function invalidateNvSbSum() { nvSbSum = { book: '', rows: null }; }
// BEGIN-CHG020-LOGIC
function nvChapterBreak(no, writtenRows, sbRows) {
  const w = (writtenRows || []).find((r) => r.no === no);
  if (w && (w.task || (w.events || []).length || w.mood || w.hook)) {
    return { events: w.events || [], mood: w.mood || '', hook: w.hook || '' };
  }
  const s = (sbRows || []).find((r) => r.no === no);
  if (s) return { events: s.events || [], mood: s.mood || '', hook: s.hook || '' };
  return null;
}
// END-CHG020-LOGIC

function renderNvPlanRows() {
  const pack = nvPlanPack || { rows: [], total: 0, start: 0, limit: 0 };
  const all = pack.rows || [];
  const prows = all.filter((r) => !r.written);
  const ptb = $('nv-plan-table').querySelector('tbody');
  ptb.innerHTML = prows.length
    ? prows
        .map((r) => {
          let status = '没排单';
          if (r.written) status = '已写';
          else if (r.task) {
            const moods = (r.moods || []).filter((x) => x);
            status = moods.length ? '已排单' : '情绪没拆';
          }
          const moodHtml = String(r.mood || '')
            .split(/\s+(?=\d+\.)/)
            .filter((x) => x.trim())
            .map(esc)
            .join('<br>');
          return `<tr data-plan="${r.no}" class="${r.no === nvSelPlanNo ? 'sel' : ''}">
            <td class="num mono">${r.no}</td><td>${esc(r.title || '')}</td>
            <td class="clip">${esc((r.events || []).map((e, i) => (i + 1) + '.' + e).join(' '))}</td>
            <td>${moodHtml}</td><td>${esc(r.hook || '')}</td>
            <td class="ctr"><span class="badge ${status === '已写' ? 'ok' : (status === '已排单' ? 'dim' : 'warn')}">${status}</span></td></tr>`;
        })
        .join('')
    : `<tr><td colspan="6" class="empty">章节计划还是空的（点「细化章节计划…」「写计划全文…」或「插一行」）</td></tr>`;
  ptb.querySelectorAll('tr').forEach((tr) => {
    tr.addEventListener('click', () => {
      nvSelPlanNo = Number(tr.dataset.plan);
      ptb.querySelectorAll('tr').forEach((x) => x.classList.toggle('sel', x === tr));
    });
    tr.addEventListener('dblclick', () => {
      if (!tr.dataset.plan) return;
      nvSelPlanNo = Number(tr.dataset.plan);
      ptb.querySelectorAll('tr').forEach((x) => x.classList.toggle('sel', x === tr));
      onNvPlanAct('edit');
    });
  });
  const win = pack.total > all.length ? ` · 窗口第 ${(pack.start || 0) + 1}–${(pack.start || 0) + all.length} / ${pack.total} 行（长篇按进度滚动）` : '';
  const hidden = all.length - prows.length;
  $('nv-plan-note').textContent = `${nvPlanNoteBase}${win} · ${prows.length} 行未写${hidden > 0 ? `（另 ${hidden} 章已写，事件/钩子见已写章节表）` : ''}`;
}

function planRowsOf() {
  const x = nvDetail && nvDetail.plan_rows;
  return Array.isArray(x) ? x : ((x && x.rows) || []);
}
function curPlanRow() {
  if (nvSelPlanNo == null || !nvDetail) return null;
  return planRowsOf().find((r) => r.no === nvSelPlanNo) || null;
}

async function watchNovelJobBook(nm) {
  const seq = ++nvJobWatchSeq;
  while (seq === nvJobWatchSeq) {
    const js = await call('novel_job_status', {}).catch(() => null);
    if (seq !== nvJobWatchSeq) return;
    if (!js) {
      await new Promise((r) => setTimeout(r, 800));
      continue;
    }
    if (!js.busy) {
      if (nm) listSelBook = nm;
      await loadNovel();
      return;
    }
    if (nm) listSelBook = nm;
    await liveRefreshNovel();
    await new Promise((r) => setTimeout(r, 800));
  }
}

async function startNovelJob(kind, args, bookOverride) {
  const nm = bookOverride || curBook;
  const r = await call('novel_job', { kind, name: nm, args });
  toast(r.msg, r.ok);
  if (r.ok) {
    nvJobWasBusy = true;
    checkNovelJob();
  }
  return r.ok;
}

async function writeFlow() {
  if (!curBook) return toast('先选一本书', false);
  const chs = (nvDetail && nvDetail.chapters) || [];
  const have = chs.reduce((m, c) => Math.max(m, c.no || 0), 0);
  const pmax = ((nvDetail && nvDetail.plan) || {}).planned_max || 0;
  if (pmax <= have) {
    return toast(`计划只排到第 ${pmax} 章，正文已经写到第 ${have} 章——先点「细化章节计划…」或「校准大纲…」`, false);
  }
  const maxn = pmax - have;
  const gap = (nvDetail && nvDetail.gap_warn) || (((nvDetail && nvDetail.gap) || []).length ? `有 ${nvDetail.gap.length} 章缺任务单` : '');
  if (gap && !(await confirmBox('这一章还没有计划行', gap + '\n\n仍要继续按现有的写？'))) return;
  let count = Number(($('nv-count') || {}).value || 1);
  if (!Number.isFinite(count) || count < 1) count = 1;
  count = Math.max(1, Math.min(Math.floor(count), maxn));
  if ($('nv-count')) $('nv-count').value = String(count);
  const s = nvSrv();
  await startNovelJob('write', { ...s, count, note: $('nv-note').value || '', words: Number($('nv-words').value || 4000), hint: $('nv-hint').value || '', style_ref: $('nv-style').checked });
}

// 后台任务在等界面回话：第 N 章要求 / 写前问答 / 验收硬缺口
async function handleNovelAsk(ask) {
  if (!ask || nvAsking || Date.now() < nvAskCooldown) return;
  nvAsking = true;
  let answer = {};
  try {
    const k = ask.kind;
    const pl = ask.payload || {};
    if (k === 'note') {
      const no = pl.no;
      const f = await formBox(`第 ${no} 章要求 ·《${curBook}》`, [
        { key: 'note', label: `写第 ${no} 章要注意的点、你的要求、常识约束（留空＝按大纲自然推进）`, type: 'textarea', rows: 6, value: pl.default || '' },
      ]);
      answer = f ? { note: f.note || '' } : { cancel: true };
    } else if (k === 'ask') {
      const qs = pl.qs || [];
      const html = `<p class="muted small">下面每一条都是模型写这一章之前拿不准的。点一个候选答案，或者选「其他」自己写一句；勾了「顺手写进人物状态卡」的那几条会落进卡里，以后每一章都看得见，不勾的只在这一章有效。</p>` +
        qs.map((qt, i) => {
          const opts = (qt.opts || []).map((o, j) => `<label class="qa-opt"><input type="radio" name="q${i}_r" value="${esc(o)}" ${j === 0 ? 'checked' : ''}> ${esc(o)}</label>`).join('');
          return `<div class="qa-item"><div class="qa-q"><b>${i + 1}. ${esc(qt.q)}</b></div>` +
            ((qt.why || qt.who) ? `<div class="qa-why">依据：${esc((qt.why || '').slice(0, 170))}${qt.who ? '　牵涉：' + esc(qt.who) : ''}</div>` : '') +
            `${opts}<label class="qa-opt"><input type="radio" name="q${i}_r" value="__other__"> 其他（自己写）</label>` +
            `<input class="qa-other" data-qi="${i}" placeholder="自己写一句——这一段会原样注进提示词，别写成一段话">` +
            `<label class="qa-opt check"><input type="checkbox" data-qkeep="${i}"> 这一条顺手写进人物状态卡（只这一章用就别勾）</label></div>`;
        }).join('');
      const res = await modal(`第 ${pl.no} 章·模型有 ${qs.length} 处拿不准 · 答完再写`, html, [
        { label: '都不问，直接写', value: 'skip', cls: 'btn-ghost' },
        { label: '按我答的写', cls: 'btn-primary', collectKind: 'qa' },
      ], { width: 880, height: 700 });
      if (res === null || res === undefined) {
        // 关闭弹框等同于取消这次写作，别当成「都不问」继续往下写
        await call('novel_job_cancel', {});
        answer = { cancel: true };
      } else {
        answer = res === 'skip' ? { answers: qs.map(() => [null, false]) } : res;
      }
    } else if (k === 'draft') {
      const probs = (pl.problems || []).map((d) => (typeof d === 'string' ? { text: d, opts: [] } : d));
      const hasProbs = probs.length > 0;
      const round = Number(pl.round || 0);
      const showAnswers = round < 1;
      const probHtml = probs.map((d, i) => {
        const text = String(d.text || '');
        if (!showAnswers) return `<div class="qa-item"><div class="qa-q"><b>${i + 1}. ${esc(text)}</b></div></div>`;
        const who = String(d.who || '');
        const opts = (d.opts || []).map((o, j) =>
          `<label class="qa-opt"><input type="radio" name="dq${i}_r" value="${j}" ${j === 0 ? 'checked' : ''}> ${esc(o)}</label>`).join('');
        return `<div class="qa-item"><div class="qa-q"><b>${i + 1}. ${esc(text)}</b></div>` +
          `${opts}` +
          `<label class="qa-opt"><input type="radio" name="dq${i}_r" value="__other__"> 其他（自己写）</label>` +
          `<input class="qa-other" data-qi="${i}" placeholder="自己写一句短口径——会注进草稿修改要求">` +
          `<label class="qa-opt check"><input type="checkbox" data-qkeep="${i}"> 这一条顺手写进人物状态卡${who ? ' · ' + esc(who) : ''}（只这一章用就别勾）</label>` +
          `</div>`;
      }).join('');
      const tip = round >= 1
        ? `这是第 ${pl.no} 章按上一轮答案改完后的分场草稿，仍有剩余问题。左边可直接改草稿（你手动改的地方优先保留）；改好后点「按改后的草稿写正文」直接写正文，不想写了点「取消本章」。`
        : hasProbs
          ? `这是第 ${pl.no} 章按计划直接写的分场草稿。左边可直接改草稿（你手动改的地方优先保留）；右边是本章问题和候选答案，选好后点「按我选的改一遍草稿」——模型按你的答案改一版，然后再检查一次。`
          : `这是第 ${pl.no} 章分场草稿，复查没发现明显问题。`;
      const html = `<p class="muted small">${esc(tip)}</p>` +
        `<div class="draft-split${hasProbs ? '' : ' no-probs'}">` +
          `<div class="draft-left"><div class="muted small">分场草稿（可直接修改）</div><textarea id="draft_edit" class="qa-body" rows="18">${esc(pl.draft || '')}</textarea></div>` +
          (hasProbs
            ? `<div class="draft-right"><div class="muted small">${round >= 1 ? `草稿剩余问题（${probs.length}）` : `草稿问题（${probs.length}）与修改口径`}</div><div id="draft_probs" class="draft-probs">${probHtml}</div></div>`
            : '') +
        `</div>`;
      let btns;
      if (round >= 1) {
        btns = [
          { label: '取消本章', value: 'cancel', cls: 'btn-ghost' },
          { label: '按改后的草稿写正文', cls: 'btn-primary', collectKind: 'draft_use' },
        ];
      } else if (hasProbs) {
        btns = [
          { label: '取消本章', value: 'cancel', cls: 'btn-ghost' },
          { label: '按我选的改一遍草稿', cls: 'btn-primary', collectKind: 'draft_revise' },
        ];
      } else {
        btns = [
          { label: '取消本章', value: 'cancel', cls: 'btn-ghost' },
          { label: '确认草稿，写正文', cls: 'btn-primary', collectKind: 'draft_use' },
        ];
      }
      const roundTxt = round >= 1 ? '（改后复核）' : '';
      const res = await modal(`第 ${pl.no} 章·${round >= 1 ? '草稿剩余问题' : hasProbs ? '检查草稿' : '草稿复查'}${roundTxt}`, html, btns, { width: hasProbs ? 1100 : 900, height: 820 });
      if (res === null || res === undefined || res === 'cancel' || (res && res.action === 'cancel')) {
        await call('novel_job_cancel', {});
        answer = { cancel: true };
      } else {
        answer = res;
      }
    } else if (k === 'revise') {
      const probs = pl.problems || [];
      const html = `<p class="muted small">下面每一条都是这一章没通过验收的（硬缺口或事实矛盾）。点一个候选修改口径，或者选「其他」自己写；你回答的问题会一直保留到后续修改、写正文和复核里，不会忘记。</p>` +
        probs.map((d, i) => {
          const opts = (d.opts || []).map((o, j) => `<label class="qa-opt"><input type="radio" name="q${i}_r" value="${j}" ${j === 0 ? 'checked' : ''}> ${esc(o)}</label>`).join('');
          return `<div class="qa-item"><div class="qa-q"><b>${i + 1}. [${esc(d.src || '')}] ${esc(d.text || '')}</b></div>` +
            `<div class="qa-why">判词：${esc((d.why || '').slice(0, 240))}</div>` +
            `${opts}<label class="qa-opt"><input type="radio" name="q${i}_r" value="__other__"> 其他（自己写）</label>` +
            `<input class="qa-other" data-qi="${i}" placeholder="自己写一句修改口径——会一直带着用于重写与复核">` +
            `</div>`;
        }).join('');
      const res = await modal(`第 ${pl.no} 章·校验没通过 ${probs.length} 处 · 选修改口径`, html, [
        { label: '取消本章', value: 'cancel', cls: 'btn-ghost' },
        { label: '按我答的整章重写', cls: 'btn-primary', collectKind: 'revise' },
      ], { width: 880, height: 720 });
      if (res === null || res === undefined || res === 'cancel') {
        // 关闭弹框等同于取消这次写章，本章不落盘
        await call('novel_job_cancel', {});
        answer = { cancel: true };
      } else {
        answer = res;
      }
    } else if (k === 'style_profile') {
      const cur = String(pl.current || '');
      const opt = String(pl.optimized || '');
      const flaws = Array.isArray(pl.flaws) ? pl.flaws : [];
      const flawsHtml = flaws.length
        ? `<details class="muted small"><summary>模型指出的原书文笔和文风缺点（${flaws.length} 条）</summary><ul>${flaws.map((x) => `<li>${esc(String(x || ''))}</li>`).join('')}</ul></details>`
        : '';
      const html = `<p class="muted small">导入时先从原书切出的章节里提取了原文笔和原作者文风，并生成了一份优化版。左右两边都可以直接改；点「用原文笔和文风」或「用优化后的文笔和文风」，软件就保存你点的那一边编辑框里的当前内容，之后排大纲/计划、写章都会按它来。</p>` +
        flawsHtml +
        `<div class="style-split">` +
        `<div class="style-col"><div class="style-col-title">原文笔和文风（可编辑）</div><textarea id="style_orig" rows="18"></textarea><div id="style_orig_seed" hidden>${esc(cur)}</div></div>` +
        `<div class="style-col"><div class="style-col-title">优化后的文笔和文风（可编辑）</div><textarea id="style_opt" rows="18"></textarea><div id="style_opt_seed" hidden>${esc(opt)}</div></div>` +
        `</div>`;
      const res = await modal(`原书文笔和文风 ·《${pl.name || curBook || ''}》`, html, [
        { label: '取消', value: 'cancel', cls: 'btn-ghost' },
        { label: '用原文笔和文风', collectKind: 'style_orig', cls: 'btn-ghost' },
        { label: '用优化后的文笔和文风', collectKind: 'style_opt', cls: 'btn-primary' },
      ], { width: 1120, height: 840 });
      if (res === null || res === undefined || res === 'cancel' || res.cancel) {
        answer = { cancel: true };
      } else {
        answer = res;
      }
    } else if (k === 'power_dimensions') {
      await ensureMapCast(); // CHG-032 REQ-008：针对选择器的候选来自 cast 标准名（缓存到位才建表）
      const cur = Array.isArray(pl.current) ? pl.current : [];
      const prop = Array.isArray(pl.proposed) ? pl.proposed : [];
      const curHtml = cur.length
        ? `<p class="muted small">当前已定义：${esc(cur.map((d) => String(d.name || d.id || '') + (pwIsDual(d.dual) ? '（双值）' : '（单值）')).join('、'))}——确认后会整体替换为下表。</p>`
        : '';
      const rows = prop.map((d) => `<tr data-pdim-row data-pdid="${esc(String(d.id || ''))}" data-ptargets="${esc(JSON.stringify(Array.isArray(d.targets) ? d.targets : []))}">
        <td><input data-pdk="name" value="${esc(d.name || '')}"></td>
        <td class="pdim-id">${esc(String(d.id || ''))}</td>
        <td><input data-pdk="kind" value="${esc(d.kind || '')}"></td>
        <td class="ctr"><input type="checkbox" data-pdk="dual" ${pwIsDual(d.dual) ? 'checked' : ''}></td>
        <td><input data-pdk="scale" value="${esc(d.scale || '')}"></td>
        <td><input data-pdk="anchor_rule" value="${esc(d.anchor_rule || '')}"></td>
        <td><input data-pdk="expr" value="${esc(d.expr || '')}"></td>
        <td class="pdim-tg"><span class="pdim-tg-txt">${esc(pwTargetsLabel(Array.isArray(d.targets) ? d.targets : []))}</span><button type="button" class="ibtn ibtn-sm" data-ptedit data-tip="选择针对范围\n\n限定该维度只评定所选人物/势力；留空＝全书" title="选择针对人物/势力" aria-label="选择针对人物/势力">${ICONS.view}</button></td>
        <td class="ctr"><input type="checkbox" data-pdk="drop" title="勾中＝这个维度不要了，不写盘"></td>
        <td><div class="pw-rowbtns"><button type="button" class="ibtn ibtn-sm ibtn-danger" data-pdim-del data-tip="删除该行\n\n点了立即从表里移除（等同弃用，不写盘）；误删可点「取消」重来" title="删除该行" aria-label="删除该行">${ICONS.del}</button></div></td>
      </tr>`).join('');
      const castIsland = JSON.stringify({ chars: ((mapCastFor(curBook) || {}).people || []).map((p) => p.name), factions: ((mapCastFor(curBook) || {}).factions || []).map((f) => f.name) });
      const html = `<p class="muted small">模型按题材与原文提议了下面这些实力维度（「双值」＝该维度有文中呈现的表值和真实里值，由模型按维度判断，不是全局硬规则）。可以直接改；「针对」＝限定该维度只评定所选人物/势力（留空＝全书）；勾「弃用」的维度不会写入。点「确认并保存」落盘；点「取消」什么都不写。</p>` +
        curHtml +
        `<table id="pdim_tbl" class="edit-tbl pdim-tbl"><thead><tr><th>名称</th><th style="width:46px">ID</th><th>类型</th><th style="width:52px">双值</th><th>刻度/量纲</th><th>锚点规则</th><th>注入表达措辞</th><th style="width:120px">针对</th><th style="width:52px">弃用</th><th style="width:46px">操作</th></tr></thead><tbody>${rows}</tbody></table>` +
        `<p class="pdim-addrow"><button type="button" class="btn-ghost small" id="pdim_add">＋加一行</button><span class="muted small">手动补一个维度（新行 ID 自动生成；名称留空则不入库）</span></p>` +
        `<div id="pdim_cast" hidden>${esc(castIsland)}</div>`;
      const res = await modal(`实力维度确认 ·《${pl.name || curBook || ''}》`, html, [
        { label: '取消', value: 'cancel', cls: 'btn-ghost' },
        { label: '确认并保存', cls: 'btn-primary', collectKind: 'power_dims' },
      ], { width: 1040, height: 680, script: 'power_dims' });
      if (res === null || res === undefined || res === 'cancel' || (res && res.cancel)) {
        answer = { cancel: true };
      } else {
        answer = res;
      }
    } else if (k === 'blueprint') {
      const draft = String(pl.draft || '');
      const idea = String(pl.idea || '').trim();
      const tpl = String(pl.tpl || '');
      const html = `<p class="muted small">模型已把作者的大概想法补全成续写蓝图（地点、人物、遭遇、关键阶段与结局）。作者明确写到的作为硬约束，模型补出的地方可以直接改或删；确认后按这份蓝图生成总章数、分卷和章节计划，之后也能在「续写蓝图…」里改。</p>` +
        (idea ? `<div class="card small">作者原话：${esc(idea)}</div>` : '') +
        (tpl ? `<details class="muted small"><summary>固定格式 / 例子（可照着改）</summary><pre class="logbox">${esc(tpl)}</pre></details>` : '') +
        `<textarea id="bp_edit" class="qa-body" rows="20">${esc(draft)}</textarea>`;
      const res = await modal(`续写蓝图 ·《${pl.name || curBook || ''}》`, html, [
        { label: '取消', value: 'cancel', cls: 'btn-ghost' },
        { label: '跳过', value: 'skip', cls: 'btn-ghost' },
        { label: '按蓝图生成计划', cls: 'btn-primary', collectKind: 'blueprint' },
      ], { width: 920, height: 760 });
      if (res === null || res === undefined || res === 'cancel' || res.cancel) {
        answer = { cancel: true };
      } else if (res === 'skip') {
        answer = { text: draft };
      } else {
        const txt = String(res.text || '').trim();
        answer = { text: txt || draft };
      }
    } else if (k === 'confirm') {
      const html = `<div class="warn-line">这几条没对上人物状态或前文：</div><pre class="logbox">${esc(pl.why || '')}</pre>` +
        `<p class="muted small">可以直接在下面改；点「写入正文」就按你改的保存，点「丢弃本章」这一章不写入。</p>` +
        `<textarea id="qa_confirm_body" rows="14" class="qa-body">${esc(pl.body || '')}</textarea>`;
      const res = await modal(`验收有硬缺口 · ${pl.title || ''}`, html, [
        { label: '丢弃本章', value: false, cls: 'btn-ghost' },
        { label: '写入正文', cls: 'btn-primary', collectKind: 'confirmBody' },
      ], { width: 840, height: 660 });
      answer = typeof res === 'boolean' ? { ok: false, body: '' } : res;
    } else {
      answer = {};
    }
    await call('novel_job_answer', { answer });
    nvAskCooldown = Date.now() + 1800;
  } finally {
    nvAsking = false;
  }
}

let nvLiveRefreshAt = 0;
async function liveRefreshNovel() {
  if (current !== 'novel') return;
  const now = Date.now();
  if (now - nvLiveRefreshAt < 1500) return;
  nvLiveRefreshAt = now;
  const ae = document.activeElement;
  if (ae && ae.closest && ae.closest('#nv-detail input, #nv-detail textarea, #nv-detail select')) return;
  if (nvDetailOpen && curBook) {
    await loadNovelDetail();
  } else {
    await loadNovel();
  }
}

function jobKindOf(js) {
  return String((js && (js.busy ? js.kind : ((js.last && js.last.kind) || js.kind))) || '');
}

// QCK-293/295 查这本书有没有停在闸上的分段导入断点（.导入进度.json）；announce＝进书时主动 toast 提示。
// QCK-295/CHG-017 闸位：gate_cast＝人物表已扫建并补称呼（改表闸）；gate_faction＝势力表已提取（核对闸）；
// gate_items＝物品账已提取（核对闸）；gate_memory＝记忆卡已完成（核对闸）；
// gate_relations 是旧版断点名，续跑按记忆闸接续。文案单源＝core import_gate_label，见下方 QCK305 标记块。
// BEGIN-QCK305-LOGIC —— QCK-305 闸名/兜底文案映射（纯逻辑，不碰 DOM），供 tests/qck305-labels.test.mjs 提取脱敏单测。
// 措辞与 crates/saobing-core/src/novel/n08/with_cast_in_import.rs import_gate_label 逐字一致（单源）。
const QCK305_GATE_FALLBACK_MSGS = {
  gate_cast: '已暂停：人物表已提取并补称呼，暂停等你修改，改完点 ▶ 继续',
  gate_faction: '已暂停：势力表已提取，暂停等你核对，改完点 ▶ 继续',
  gate_items: '已暂停：物品账已提取，暂停等你核对，改完点 ▶ 继续',
};
const QCK305_GATE_MEMORY_MSG = '已暂停：记忆卡已完成，暂停等你核对，改完点 ▶ 继续'; // gate_memory 与旧版 gate_relations 兜底
const QCK305_GATE_NAMES = { gate_cast: '人物闸', gate_faction: '势力闸', gate_items: '物品闸' };
const QCK305_GATE_NAME_MEMORY = '记忆闸';
function gateFallbackMsg(stage) { return QCK305_GATE_FALLBACK_MSGS[stage] || QCK305_GATE_MEMORY_MSG; }
function gateNameLabel(stage) { return QCK305_GATE_NAMES[stage] || QCK305_GATE_NAME_MEMORY; }
// END-QCK305-LOGIC
async function checkImportGate(nm, announce) {
  if (!nm) return;
  const g = await call('novel_import_gate', { name: nm }).catch(() => null);
  if (nm !== curBook) return;
  if (g && g.ok && g.paused) {
    nvGateBook = nm;
    nvGateMsg = g.msg || gateFallbackMsg(g.stage);
    if (announce) {
      const gate = gateNameLabel(g.stage);
      toast(`《${nm}》有暂停中的导入（停在${gate}），人工改完点 ▶ 继续`, true);
    }
  } else if (nvGateBook === nm) {
    nvGateBook = '';
    nvGateMsg = '';
  }
}

async function checkNovelJob() {
  const prevBusy = nvJobWasBusy;
  const js = await call('novel_job_status', {});
  const kind = jobKindOf(js);
  nvSlotBusy = !!(js && js.busy && kind.startsWith('novel:')); // CHG-031 C6 双槽快照（只加不改既有分支）
  if (kind && !kind.startsWith('novel:') && !(kind.startsWith('style:') && current === 'novel')) {
    nvJobWasBusy = false;
    return;
  }
  $('nv-cancel').disabled = !js.busy;
  $('nv-job-fill').style.width = Math.round((js.pct || 0) * 100) + '%';
  $('nv-job-fill').classList.toggle('fail', !js.busy && js.last && js.last.ok === false);
  const stTxt = js.busy ? `${js.stage}  ${Math.round((js.pct || 0) * 100)}%` : (js.last.ok == null ? '空闲' : (js.last.ok ? '上次完成' : '上次失败'));
  $('nv-job-stage').textContent = stTxt;
  $('nv-job-stage').title = stTxt;
  // QCK-293 ▶ 继续：任务空闲且（本轮刚暂停在这本书 或 断点查询说这本书在闸上）才显示；
  // 放在 stTxt 之后，暂停文案覆盖"上次完成"占位。
  const rs = $('nv-resume');
  if (rs) {
    const pausedJob = !js.busy && !!(js.last && js.last.kind === 'novel:import_paused');
    const jobBook = String(js.name || '');
    const show = !js.busy && !!curBook && (nvGateBook === curBook || (pausedJob && jobBook === curBook));
    rs.classList.toggle('hidden', !show);
    // QCK-295 暂停态：取消键在原位变播放键（隐藏 #nv-cancel、同排显示 #nv-resume）；跑动/空闲反之。
    $('nv-cancel').classList.toggle('hidden', show);
    if (show) {
      const t = (pausedJob && jobBook === curBook && js.last.msg) || nvGateMsg;
      if (t) {
        $('nv-job-stage').textContent = t;
        $('nv-job-stage').title = t;
      }
    }
  }
  if (js.busy) {
    // QCK-297 缺陷A：跑动期间清掉 last 行旧暂停/完成文案，不许挂一整轮
    $('nv-job-last').textContent = '';
  } else if (js.last && js.last.ok != null && js.last.kind !== 'novel:import_paused') {
    // QCK-297：暂停收口的文案 stage 行已显示，last 行不再重复
    $('nv-job-last').textContent = js.last.msg || '';
  }
  if (js.busy && js.ask && !_modalActive) {
    handleNovelAsk(js.ask);
  }
  if (js.busy) {
    await liveRefreshNovel();
  }
  if (prevBusy && !js.busy) {
    invalidateNvSbSum(); // CHG-020：作业落定，分镜可能已变，下次进表重取
    const last = js.last || {};
    // QCK-297：import_paused 落定不写 last 行（暂停文案在 stage 行），toast 保留
    if (last.kind !== 'novel:import_paused') {
      $('nv-job-last').textContent = last.msg || '';
    }
    toast(`任务${last.ok ? '完成' : '失败'}：${(last.msg || '').slice(0, 120)}`, !!last.ok);
    await loadNovel();
    await checkImportGate(curBook, false); // QCK-293：本轮停没停闸以断点文件为准（重启不丢）
    // CHG-012 T-005：导入/写章任务落定后，人物/势力/物品/装备栏任一子标签可见时都重取（物品账是任务产物之一）
    if (current === 'novel' && !castDirty && document.querySelector('[data-pane="nv"][data-val="cast"]:not(.hidden),[data-pane="nv"][data-val="fac"]:not(.hidden),[data-pane="nv"][data-val="items"]:not(.hidden),[data-pane="nv"][data-val="slots"]:not(.hidden)')) {
      await loadNovelCastTab();
    }
    // QCK-335 REQ-002：槽位重提落定——重拉 cast_view 取 slots_preview，差异过目弹层（确认并入保存／取消 drop 零写入）
    if (last.ok && last.kind === 'novel:cast_slots_reextract' && castFile && current === 'novel' && !needCastReload(castFile, castBook, activeBook())) {
      const pv = await call('cast_view', { file: castFile });
      if (pv.ok && pv.slots_preview && Array.isArray(pv.slots_preview.slots)) {
        applySlotsBlock(pv, false);
        renderSlotsEditors();
        openSlotsDiffModal(last.msg || '', pv.slots_preview);
      } else if (pv.ok) {
        applySlotsBlock(pv, false);
        renderSlotsEditors();
      }
    }
    if (nvPendingPlanAlign) {
      const pendingBook = nvPendingPlanAlign;
      nvPendingPlanAlign = '';
      // 确认框 await 期间 1s 定时器仍会重入本钩子：先把 busy 标记落回 false，避免重复弹框与重复完成提示
      nvJobWasBusy = false;
      if (kind === 'novel:cast_age_recheck' && curBook === pendingBook) {
        const go = await confirmBox('按新蓝图校准章节计划', '续写蓝图已保存。是否现在按这份蓝图校准未写章节的章节计划？');
        if (go) await startNovelJob('plan_align_blueprint', { ...nvSrv() });
      }
    }
  }
  nvJobWasBusy = js.busy;
}

async function onNvButton(act) {
  if (act === 'new' || act === 'import') return onNvNewImport(act);
  if (act === 'archives') return openNovelArchives();
  if (act === 'archive') {
    const ab = activeBook();
    if (!ab) return toast('先选中一本书', false);
    if (!(await confirmBox('归档收官', `把《${ab}》当前版本以外的历史产物（保存点、回收站、写前快照、.bak 留底）最大压缩存进「归档」文件夹，只保留当前版本；归档后禁止写章、排大纲等操作，直到在「归档列表」里回档。继续？`))) return;
    const r = await call('novel_sync', { op: 'archive_book', name: ab });
    toast(r.msg, r.ok);
    if (r.ok) {
      if (nvDetailOpen && curBook === ab) loadNovelDetail();
      loadNovel();
    }
    return;
  }
  if (act === 'write_direct') return writeFlow(null);
  if (act === 'root') {
    const f = await formBox('作品目录', [{ key: 'dir', label: '作品根目录', value: nvRootDir, placeholder: '~/小说' }]);
    if (!f) return;
    const r = await call('novel_root_set', { dir: f.dir });
    toast(r.msg, r.ok);
    loadNovel();
    return;
  }
  if (act === 'enter') {
    const nm = activeBook();
    if (!nm) return toast('先选中一本书', false);
    openBookDetail(nm);
    return;
  }
  if (act === 'dir' || act === 'export' || act === 'delete') {
    const ab = activeBook();
    if (!ab) return toast('先选中一本书', false);
    if (act === 'dir') return call('novel_dir_open', { name: ab }).then((r) => toast(r.msg, r.ok));
    if (act === 'export') {
      return exportBook(ab);
    }
    let rs = null;
    try {
      rs = await call('novel_sync', { op: 'delete_residue', name: ab });
    } catch (e) {
      rs = null;
    }
    let residue = '';
    if (rs && rs.ok) {
      const c = rs.cache || {};
      const ct = rs.cast || {};
      residue = `残留清账：导入缓存 ${c.count || 0} 条（${fmtCacheBytes(c.bytes)}）；无法归属的旧缓存 ${c.unknown || 0} 条；人物表${ct.has_table ? ` ${ct.people || 0} 人 / ${ct.edges || 0} 条关系` : '（没有人物表）'}；根回收站同名旧备份 ${rs.trash || 0} 项；回收站里这本书的人物表备份 ${rs.cast_trash || 0} 份。\n删书会顺手清掉归属这本书的导入缓存（可再生，下次导入重新提取）；书本身默认挪进回收站可还原，勾「彻底删除」才真删。\n人物表在这本书的目录里，随书一起进回收站（可还原）／勾「彻底删除」时随书一起真删；文笔库自己那份人物表不受影响。\n勾「彻底删除」时还会一并真删：索引里没登记归属的旧缓存 ${c.unknown || 0} 条（不这么清，重导入同一本书照样会命中旧切章/旧提料/旧文风）和回收站里这本书的人物表备份 ${rs.cast_trash || 0} 份，删了不可还原；别的书若正好用到同一条缓存会重新提取一次（只花时间、不丢书稿）。`;
    }
    const dbk = await confirmDeleteBox('删除这本书', `把《${ab}》整本挪进回收站（可还原）？` + (residue ? `\n\n${residue}` : ''));
    if (!dbk) return;
    const delArgs = { op: 'delete_book', name: ab, hard: dbk.hard };
    const r = await call('novel_sync', delArgs);
    toast(r.msg, r.ok);
    if (curBook === ab) curBook = '';
    if (listSelBook === ab) listSelBook = '';
    nvDetailOpen = false;
    $('nv-detail').classList.add('hidden');
    $('nv-list-view').classList.remove('hidden');
    loadNovel();
    return;
  }
  if (!curBook || !nvDetailOpen) return toast('先双击一本书进入详细页', false);
  const s = nvSrv();
  if (act === 'cast') {
    openBookCast();
  } else if (act === 'write') {
    await writeFlow();
  } else if (act === 'memory') await startNovelJob('memory', { ...s });
  else if (act === 'rebuild') await startNovelJob('rebuild', { ...s });
  else if (act === 'compress_memory') {
    const allowed = ['前情摘要', '故事线', '其他', '人物状态'];
    const picked = [...nvCardChecked].filter((c) => allowed.includes(c));
    const cards = picked.length ? picked : allowed;
    if (!(await confirmBox('压缩记忆', `手动压缩：${cards.join('、')}。\n只删重复/过时枝节，保留未回收伏笔、人物状态/关系/称呼、时间线、物品和关键事实；全程不截断，改前留底。继续？`))) return;
    await startNovelJob('compress_memory', { cards, ...s });
  }
  else if (act === 'write_two') {
    const books = (await call('novel_view', {})).books || [];
    const others = books.map((b) => b.name).filter((n) => n !== curBook);
    if (!others.length) return toast('没有第二本书可挑', false);
    const f = await formBox('两本一起写', [
      { key: 'other', label: '第二本书', type: 'select', options: others, value: others[0] },
      { key: 'note', label: '本章要求（两本共用）', type: 'textarea', rows: 2, value: $('nv-note').value || '' },
    ]);
    if (!f) return;
    await startNovelJob('write_two', { name2: f.other, note: f.note || '', words: Number($('nv-words').value || 4000), hint: $('nv-hint').value || '', style_ref: $('nv-style').checked, ...s });
  } else if (act === 'reread') {
    if (!(await confirmBox('让模型重读全书', '多线程逐章提料 → 混素材 → 重写五张记忆卡（会调用模型较久）。继续？'))) return;
    await startNovelJob('reread', { ...s });
  } else if (act === 'storyboard_book') {
    if (!(await confirmBox('拆解全书场景', '把已写好的每一章正文拆成场景表（补齐缺的、重拆改过的）。继续？'))) return;
    await startNovelJob('storyboard_book', { ...s });
  } else if (act === 'genre') {
    const cur = (nvDetail && nvDetail.meta && nvDetail.meta.genre) || '';
    const f = await formBox('类型', [{ key: 'genre', label: '这本书的类型（清空＝不带类型行）', value: cur, placeholder: '都市 / 玄幻 / 耽美 / 言情…' }]);
    if (!f) return;
    const r = await call('novel_sync', { op: 'set_genre', name: curBook, genre: f.genre || '' });
    toast(r.msg, r.ok);
    loadNovelDetail();
  } else if (act === 'plan_extend') await startNovelJob('plan_extend', { ...s });
  else if (act === 'plan_align_blueprint') {
    if (!(await confirmBox('按蓝图校准计划', `对照《${curBook || ''}》当前续写蓝图，逐章审查未写的章节计划并只改写不一致的章节行。继续？`))) return;
    await startNovelJob('plan_align_blueprint', { ...s });
  }
  else if (act === 'plan_calibrate') {
    if (!(await confirmBox('校准大纲', '让模型只做修正、不重编：跑完会自动应用补丁到 大纲.md（改前留底）。继续？'))) return;
    await startNovelJob('plan_calibrate', { ...s });
  } else if (act === 'detail_volume') {
    const vols = Array.isArray(nvDetail && nvDetail.plan_volumes) ? nvDetail.plan_volumes : [];
    if (!vols.length) {
      const go = await confirmBox('还没有分卷', '这本书的【全书计划】里还没有分卷（「第16-30章：这一卷干什么」那种行），细化本卷没有可细化的卷。\n\n点「确定」直接改用「细化章节计划…」（按总章数先让模型拆卷，再按卷续排到总章数）；点「取消」先去「全书计划…」里加分卷。');
      if (go) await startNovelJob('plan_extend', { ...s });
      return;
    }
    const opts = vols.map((v, i) => ({ value: String(i), label: `第${i + 1}卷（第${v.start}-${v.end}章）：${String(v.content || '').slice(0, 30)}` }));
    const f = await formBox('细化本卷', [
      { key: 'vol_idx', label: '哪一卷', type: 'select', options: opts, value: '0' },
      { key: 'overwrite', label: '整行重排（替换原计划）', type: 'check', value: false },
      { key: 'thicken', label: '同时把卷说明补厚', type: 'check', value: false },
    ]);
    if (!f) return;
    await startNovelJob('detail_volume', { vol_idx: Number(f.vol_idx ?? 0), overwrite: f.overwrite, thicken: f.thicken, ...s });
  } else if (act === 'style_profile_view') {
    await viewBookStyle(curBook);
  } else if (act === 'styleprofile') await generateBookStyle(curBook);
  else if (act === 'blueprint') {
    const cur = ((nvDetail && nvDetail.blueprint_txt) || '').trim();
    const tpl = (nvDetail && nvDetail.blueprint_tpl) || '';
    const shown = cur || tpl;
    const f = await formBox('续写蓝图 · ' + curBook, [
      { key: 'text', label: (cur ? '作者定稿的续写蓝图' : '还没有续写蓝图，下面给出固定格式和例子，照着改或重写') + '（可按格式，也可随手写自由文本，模型会按语义理解；后续细化与写章会遵守）', type: 'textarea', rows: 22, value: shown },
    ]);
    if (!f) return;
    if (!(f.text || '').trim()) return toast('续写蓝图不能为空', false);
    const r = await call('novel_sync', { op: 'blueprint_save', name: curBook, text: f.text });
    toast(r.msg, r.ok);
    if (r.ok) {
      await loadNovelDetail();
      // 蓝图保存后先自动跑一次年龄复核；novel_job 单槽互斥，校准确认框延后到该作业完成再弹（见 checkNovelJob 完成钩子）
      const started = await startNovelJob('cast_age_recheck', { ...s });
      if (started) {
        nvPendingPlanAlign = curBook;
      } else {
        const go = await confirmBox('按新蓝图校准章节计划', '续写蓝图已保存。是否现在按这份蓝图校准未写章节的章节计划？');
        if (go) await startNovelJob('plan_align_blueprint', { ...s });
      }
    }
  } else if (act === 'plan_form') {
    await openOutlineForm();
  } else if (act === 'save_plan') {
    const r = await call('novel_sync', { op: 'save_plan', name: curBook, block: $('nv-plan-text').value });
    toast(r.msg, r.ok);
    loadNovelDetail();
  } else if (act === 'cancel') {
    const r = await call('novel_job_cancel', {});
    await call('dialog_close', {}).catch(() => {});
    toast(r.msg, r.ok);
  } else if (act === 'resume') {
    // QCK-293 分段导入 ▶ 继续：按书目录断点续下一段；服务参数与导入表单同款。
    const ab = curBook || activeBook();
    if (!ab) return toast('先选中一本书', false);
    if (await startNovelJob('import_resume', { ...nvSrv() }, ab)) await checkImportGate(ab, false);
  } else if (act === 'snaps') await openNovelSnaps();
}

async function openNovelSnaps() {
  if (!curBook) return toast('先选一本书', false);
  while (true) {
    const r = await call('novel_sync', { op: 'snap_list', name: curBook });
    const rows = r.rows || [];
    const html =
      `<div class="btn-row"><button type="button" class="ibtn ibtn-primary" id="snap-new" title="存保存点">${ICONS.save}</button></div>` +
      (rows.length
        ? `<div class="table-wrap"><table><thead><tr><th>时间</th><th>标题</th><th>操作</th></tr></thead><tbody>` +
          rows
            .map(
              (x) => `<tr><td class="mono">${esc(x.ts || x.at || '')}</td><td>${esc([x.label, x.title].filter(Boolean).join(' · '))}</td>
              <td><button type="button" class="ibtn ibtn-sm" data-snapback="${esc(x.ts)}" title="回到保存点">${ICONS.snapback}</button> <button type="button" class="ibtn ibtn-sm ibtn-danger" data-snapdel="${esc(x.ts)}" title="删保存点">${ICONS.del}</button></td></tr>`
            )
            .join('') +
          '</tbody></table></div>'
        : '<p class="muted">还没有保存点</p>');
    const res = await modal('保存点 · ' + curBook, html, [{ label: '关闭', value: { act: 'close' }, cls: 'btn-ghost' }], { width: 740, height: 540, script: 'novel_snaps' });
    if (!res || res.act === 'close' || !res.act) return;
    if (res.act === 'new') {
      const f = await formBox('存保存点', [{ key: 'label', label: '名字（可空）' }]);
      if (!f) continue;
      const rr = await call('novel_sync', { op: 'snap_save', name: curBook, label: f.label || '', title: f.label || '' });
      toast(rr.msg, rr.ok);
      continue;
    }
    if (res.act === 'back') {
      if (!(await confirmBox('回到保存点', `把《${curBook}》正文/记忆卡/大纲回到 ${res.ts}？`))) continue;
      const rr = await call('novel_sync', { op: 'snap_restore', name: curBook, ts: res.ts });
      toast(rr.msg, rr.ok);
      loadNovelDetail();
      continue;
    }
    if (res.act === 'del') {
      const dsn = await confirmDeleteBox('删保存点', `把保存点 ${res.ts} 挪进回收站？`);
      if (!dsn) continue;
      const rr = await call('novel_sync', { op: 'snap_delete', name: curBook, ts: res.ts, hard: dsn.hard });
      toast(rr.msg, rr.ok);
      continue;
    }
    return;
  }
}

async function onNvNewImport(act) {
  const s = nvSrv();
  if (act === 'new') {
    const f = await formBox('开新书', [
      { key: 'name', label: '书名' },
      { key: 'genre', label: '类型', placeholder: '都市 / 玄幻 / 家长里短…' },
      { key: 'plan_total', label: '计划总章数（打算多少章完结，留空＝模型按类型定；超过 300 章按大书分卷分段规划）', type: 'number', value: '' },
      { key: 'requirements', label: '本书写作要求（作者硬性规定：人物之后的性格走向、禁止出现的人物/关系/情节等；蓝图、章节计划、写章、改章全程都会注入，留空＝不额外指定）', type: 'textarea', rows: 4 },
      { key: 'idea', label: '点子 / 想要什么故事（随便写；模型会补全成续写蓝图，生成前给你确认；之后按蓝图拆分卷/段交给计划模型，可跳过）', type: 'textarea', rows: 4 },
    ]);
    if (!f || !f.name) return;
    const planTotal = parseInt(String(f.plan_total || '').trim(), 10);
    const r = await call('novel_job', { kind: 'create', name: f.name, args: { genre: f.genre, idea: f.idea, plan_total: Number.isFinite(planTotal) && planTotal > 0 ? planTotal : 0, requirements: f.requirements || '', ...s } });
    toast(r.msg, r.ok);
    listSelBook = f.name;
    if (r.ok) {
      nvJobWasBusy = true;
      checkNovelJob();
      watchNovelJobBook(f.name);
      setTimeout(() => { loadNovel(); }, 500);
    }
  } else if (act === 'import') {
    const pick = await call('file_pick', { title: '选择要导入的 txt 小说' });
    if (!pick || !pick.ok || !pick.path) {
      if (pick && !pick.cancel && pick.msg) toast(pick.msg, false);
      return;
    }
    const base = pick.path.split('/').pop().replace(/\.[^.]+$/, '');
    const f = await formBox('导入小说', [
      { key: 'path', label: '已选文本文件', value: pick.path },
      { key: 'name', label: '书名（留空=取文件名）', value: base },
      { key: 'genre', label: '类型（可选）' },
      { key: 'cont', type: 'switch', label: '续写开关（导入后让模型规划后续）', value: true, tip: '勾上＝导入后由模型判断原书是否已完结并规划后续：续写蓝图＋全书计划＋章节计划，判断已完结就不排后续；不勾＝这趟只整理已有章节（记忆卡/人物表/关系表/分镜/时间线/伏笔清单/台账章名），蓝图和计划都不生成；不勾不影响以后续写，导入后随时可点「续写蓝图…」「全书计划…」「细化章节计划…」补上' },
      { key: 'idea', label: '续写想法（可留空）', type: 'textarea', rows: 4, dep: 'cont', tip: '随便写你的想法和规划，可留空；模型会结合原书补全成续写蓝图，生成前给你确认；之后按蓝图拆分卷/段交给计划模型，可跳过；关掉上面的续写开关时本次不用，但会保存，之后续写仍可用' },
      { key: 'requirements', label: '本书写作要求（硬性规定）', type: 'textarea', rows: 4, tip: '作者硬性规定：人物之后的性格走向、禁止出现的人物/关系/情节等；蓝图、章节计划、写章、改章全程都会注入，留空＝不额外指定；关掉上面的续写开关时本次不用，但会保存，之后续写仍可用' },
      { key: 'memory', label: '导入时逐章重读（推荐）', type: 'check', value: true, dep: 'cont', tip: '导入时让模型逐章读一遍，用于逐章提料与记忆重建；关掉上面的续写开关时这趟只整理已有章节，不生成蓝图与计划' },
      { key: 'allow_same_day', label: '首章计划允许同一天', type: 'check', value: false, dep: 'cont', tip: '不勾＝衔接已写内容的第一个计划章节必须从次日或更晚开始；勾选＝由模型按剧情决定，可同一天也可更晚' },
      { key: 'styleprofile', label: '提取文笔文风（推荐）', type: 'check', value: true, dep: 'cont', tip: '导入时先提取原文笔和原作者文风并生成优化版，弹窗对照编辑后选用（之后排大纲/写章都按它）' },
      { key: 'gates', label: '分段导入（人物、势力、物品提取后各暂停一次，人工修改完点 ▶ 继续）', type: 'check', value: true, tip: '分段暂停：段1 切章等重活跑完停人物闸，可改人物表/人物状态卡；势力表提取完停势力闸，可核对势力表；物品账提取完停物品闸，可核对物品账；勾了导入逐章重读时记忆卡完成后再停记忆闸核对。点进度条旁的 ▶ 续下一段。断点写在书目录，重启不丢；不勾＝照旧一口气跑完' },
      { key: 'nocache', label: '忽略缓存，重新提取', type: 'check', value: false, dep: 'cont', tip: '本次导入不读任何已有缓存：切章/提料/文笔文风全部重新跑，并清掉归属这本书的旧缓存；勾上会把这本书现有人物表挪进历史（可还原），重扫完成前人物表页显示无表' },
    ], { script: 'mf_deps' });
    if (!f || !f.path) return;
    const nm = f.name || f.path.split('/').pop().replace(/\.[^.]+$/, '');
    if (f.nocache) {
      const cr = await call('novel_sync', { op: 'import_cache_clear', scope: 'book', name: nm, src: f.path });
      toast(`${(cr.msg || (cr.ok ? '已清掉这本书的导入缓存' : '清缓存失败'))}；本次导入不读任何旧缓存`, !!cr.ok);
    }
    const r = await call('novel_job', { kind: 'import', name: nm, args: { path: f.path, name: f.name, genre: f.genre, idea: f.idea || '', requirements: f.requirements || '', memory: f.memory, reread: f.memory, cont: f.cont, allow_same_day: f.allow_same_day, styleprofile: f.styleprofile, nocache: f.nocache, gates: !!f.gates, ...s } });
    toast(r.msg, r.ok);
    listSelBook = nm;
    if (r.ok) {
      nvJobWasBusy = true;
      checkNovelJob();
      watchNovelJobBook(nm);
    }
  }
}

function curCard() {
  if (!nvDetail) return null;
  return (nvDetail.cards || []).find((c) => c.name === nvSelCard) || null;
}
function curChapter() {
  if (!nvDetail || !nvSelCh) return null;
  return (nvDetail.chapters || []).find((c) => c.path === nvSelCh) || null;
}

async function onNvCardAct(op) {
  if (!curBook) return;
  const s = nvSrv();
  const card = curCard();
  if (op === 'statefmt') {
    if (!(await confirmBox('整理状态卡', '让模型把人物状态卡整理成一人一块：只整理、不新增事实，旧卡里的人一个不少，改前留底。继续？'))) return;
    return startNovelJob('state_format', { ...s });
  }
  if (!card) return toast('先在记忆卡表里点中一行', false);
  if (op === 'view') {
    await modal(card.name, `<pre class="logbox tall">${esc(card.text || '（空）')}</pre>`, [{ label: '关闭', value: 1, cls: 'btn-ghost' }]);
  } else if (op === 'edit') {
    const f = await formBox('手动编辑：' + card.name, [{ key: 'text', label: '全文（存盘后下一章就用新的）', type: 'textarea', rows: 16, value: card.text || '' }]);
    if (!f) return;
    const r = await call('novel_sync', { op: 'card_write', name: curBook, card: card.name, text: f.text });
    toast(r.msg, r.ok);
    loadNovelDetail();
  } else if (op === 'revise') {
    let cards = [...nvCardChecked];
    if (!cards.length) cards = [card.name];
    const f = await formBox('让模型改…（' + cards.join('、') + '）', [{ key: 'note', label: '要求（勾中几张就统一按这条改）', type: 'textarea', rows: 3 }]);
    if (!f || !f.note.trim()) return;
    await startNovelJob('revise_cards', { cards, note: f.note, ...s });
  } else if (op === 'open') {
    const r = await call('open_path', { path: card.path });
    toast(r.msg, r.ok);
  }
}

async function onNvChAct(op) {
  if (!curBook) return;
  const s = nvSrv();
  const ch = curChapter();
  if (op === 'last') {
    const chs = (nvDetail && nvDetail.chapters) || [];
    if (!chs.length) return toast('还没有章节', false);
    nvSelCh = chs[chs.length - 1].path;
    return onNvChAct('view');
  }
  if (op === 'storyboard_book') {
    if (!(await confirmBox('拆解全书场景', '把已写好的每一章正文拆成场景表（补齐缺的、重拆改过的）。继续？'))) return;
    return startNovelJob('storyboard_book', { ...s });
  }
  if (op === 'fsbackfill') {
    const chs = (nvDetail && nvDetail.chapters) || [];
    const nos = chs.map((c) => c.no).filter((n) => n);
    if (!nos.length) return toast('还没有章节，没什么可补核的', false);
    const f = await formBox('补核伏笔', [
      { key: 'lo', label: '起始章', value: String(nos[0]) },
      { key: 'hi', label: '结束章', value: String(nos[nos.length - 1]) },
    ]);
    if (!f) return;
    return startNovelJob('fsbackfill', { lo: String(f.lo), hi: String(f.hi), ...s });
  }
  if (op === 'tidy') {
    const chs = (nvDetail && nvDetail.chapters) || [];
    const nos = chs.map((c) => c.no).filter((n) => n);
    if (!nos.length) return toast('还没有章节', false);
    const f = await formBox('整理文笔结构（重新分段/补标点，不改字）', [
      { key: 'from', label: '从第几章', value: String(nos[0]) },
      { key: 'to', label: '到第几章', value: String(nos[nos.length - 1]) },
      { key: 'note', label: '附加要求（可选）', placeholder: '拆长段 / 太碎合并…' },
    ]);
    if (!f) return;
    const lo = Number(f.from), hi = Number(f.to);
    const paths = chs.filter((c) => c.no >= lo && c.no <= hi).map((c) => c.path);
    if (!paths.length) return toast('这个范围里没有章节', false);
    return startNovelJob('tidy', { paths, note: f.note || '', workers: 2, ...s });
  }
  if (!ch) return toast('先在章节表里点中一行', false);
  if (op === 'view') {
    const r = await call('novel_sync', { op: 'chapter_read', name: curBook, path: ch.path });
    await modal(`第 ${ch.no} 章`, `<pre class="logbox tall">${esc(r.msg || '')}</pre>`, [{ label: '关闭', value: 1, cls: 'btn-ghost' }]);
  } else if (op === 'sbview') {
    const r = await call('novel_sync', { op: 'storyboard_view', name: curBook, no: ch.no });
    const body = r.has ? (r.text || '') : ('这一章还没有分镜文件。\n（点「重算分镜」或「拆解全书场景」可以让模型拆）\n\n' + (r.task || ''));
    await modal(`第 ${ch.no} 章 · 分镜`, `<pre class="logbox tall">${esc(body)}</pre>`, [{ label: '关闭', value: 1, cls: 'btn-ghost' }]);
  } else if (op === 'sbrecalc') {
    if (!(await confirmBox(`重算分镜：第 ${ch.no} 章`, '让模型重读这一章正文，重新拆出场景表（覆盖现有分镜）。继续？'))) return;
    if (await startNovelJob('storyboard', { no: ch.no, target: 2000, force: true, note: '', ...s })) invalidateNvSbSum(); // CHG-020：重算分镜落定后摘要缓存失效（作业结束钩子兜底）
  } else if (op === 'edit') {
    const r = await call('novel_sync', { op: 'chapter_read', name: curBook, path: ch.path });
    const f = await formBox(`手动编辑：第 ${ch.no} 章`, [{ key: 'text', label: '全文（存盘即生效；改前留底）', type: 'textarea', rows: 20, value: r.msg || '' }]);
    if (!f) return;
    const w = await call('novel_sync', { op: 'chapter_write', name: curBook, path: ch.path, text: f.text });
    toast(w.msg, w.ok);
    loadNovelDetail();
  } else if (op === 'revise') {
    const f = await formBox(`让模型改：第 ${ch.no} 章`, [
      { key: 'note', label: '怎么改（模型只动你提到的地方；只填字数＝单纯扩写/缩减）', type: 'textarea', rows: 3 },
      { key: 'words', label: '目标字数（留空/0＝不许改短）', value: '' },
      { key: 'strip', label: '移除非正文内容（先清理，再按上面的要求续写：先让模型点名广告/求票/预告，程序删；再只写新增段落接在后面，原文不经过模型的手）', type: 'check', value: false },
    ]);
    if (!f) return;
    await startNovelJob('revise_chapter', { path: ch.path, note: f.note || '', words: Number(f.words || 0), strip: !!f.strip, hint: '', ...s });
  } else if (op === 'open') {
    const r = await call('open_path', { path: ch.path });
    toast(r.msg, r.ok);
  } else if (op === 'clean') {
    if (!(await confirmBox('清理广告/非正文', `让模型点名、程序动手删掉第 ${ch.no} 章里的非正文？`))) return;
    await startNovelJob('clean_junk', { path: ch.path, ...s });
  } else if (op === 'del') {
    const dch = await confirmDeleteBox('删除章节', `第 ${ch.no} 章正文挪进回收站，记忆卡/人物表退回写这一章之前（只能删最新一章）。继续？`);
    if (!dch) return;
    const r = await call('novel_sync', { op: 'chapter_delete', name: curBook, path: ch.path, hard: dch.hard });
    toast(r.msg, r.ok);
    if (r.ok) {
      nvSelCh = '';
      loadNovelDetail();
    }
  }
}

async function onNvPlanAct(op) {
  if (!curBook) return;
  if (op === 'volume') return onNvButton('detail_volume');
  const s = nvSrv();
  if (op === 'fill') return startNovelJob('task_expand', { ...s });
  if (op === 'split') return startNovelJob('task_split', { ...s });
  if (op === 'written_fill') {
    // CHG-026：旧书手动补提取——确认才发 job（force=true），取消什么都不写；忙不触发，归档由 applyNvArchiveLock 禁用
    if (nvJobWasBusy) return toast('有任务正在跑，先等当前作业结束再补已写章', false);
    if (!(await confirmBox('补已写章事件钩子', '将按分镜反推已写章的事件/情绪/钩子，写入大纲【已写计划】段（强制重跑；旧的已写章计划行整行搬入并替换，写前自动备份到回收站/修改前，未写章行不动）。会调用模型较久；完成后已写章节表直接显示事件与钩子，情感线/实力线随计划变更自动重提。继续？'))) return;
    return startNovelJob('written_plan_extract', { ...s, force: true });
  }
  if (op === 'health') {
    const r = await call('novel_sync', { op: 'plan_health', name: curBook });
    const items = (r.items || []).map(fmtPlanHealthItem).filter(Boolean);
    const text = items.length ? items.map((x) => '· ' + x).join('\n') : (r.msg || '没有发现问题');
    return modal('计划体检', `<pre class="logbox tall">${esc(text)}</pre>`, [{ label: '关闭', value: 1, cls: 'btn-ghost' }]);
  }
  if (op === 'ins') {
    const f = await formBox('插一行计划', [
      { key: 'no', label: '章号（留空接在最后）', value: '' },
      { key: 'line', label: '这一章的计划（一句话或完整任务单）', type: 'textarea', rows: 3 },
    ]);
    if (!f) return;
    const rows = planRowsOf();
    let no = Number(f.no || 0);
    if (!no) no = (rows.length ? rows[rows.length - 1].no : 0) + 1;
    const r = await call('novel_sync', { op: 'plan_put_line', name: curBook, no, line: f.line || '' });
    toast(r.msg, r.ok);
    loadNovelDetail();
    return;
  }
  if (op === 'view') {
    // QCK-238：全文查看走未写＋已写两段计划行合并文本，缺省时退回旧口径
    const cur = (nvDetail && nvDetail.plan && (nvDetail.plan.plan_all || nvDetail.plan.plan || nvDetail.plan.txt)) || (nvDetail && nvDetail.outline_txt) || '';
    const text = cur.trim() ? cur.trim() : '（章节计划为空）';
    return modal('章节计划 · 文本全文', `<pre class="logbox tall plan-text-view">${esc(text)}</pre>`, [{ label: '关闭', value: 1, cls: 'btn-ghost' }], { width: 1000, height: 800 });
  }
  if (op === 'full') {
    const cur = (nvDetail && nvDetail.plan && nvDetail.plan.plan) || '';
    const f = await formBox('写章节计划', [
      { key: 'text', label: '每行一章：第N章 章名｜事件：1.… 2.…｜情绪：1.人物甲：起→终；人物乙：起→终 2.…｜钩子：…（可整段粘贴；只写一句大白话也行，保存后可点「按原话拆」「补任务单」）', type: 'textarea', rows: 14, value: cur },
    ]);
    if (!f) return;
    const r = await call('novel_sync', { op: 'plan_text_save', name: curBook, text: f.text || '' });
    toast(r.msg, r.ok);
    loadNovelDetail();
    return;
  }
  const row = curPlanRow();
  if (!row) return toast('先在章节计划表里点中一行', false);
  if (row.written && (op === 'edit' || op === 'del' || op === 'ask')) {
    return toast(`第 ${row.no} 章的计划行已记账进【已写计划】（写完自动挪入，程序记账段）；这里的手动编辑/删除/让模型改只管【章节计划】的未写行。要改已写段就在「查看」全文里照格式手改 章节计划.md`, false);
  }
  if (op === 'edit') {
    const f = await formBox(`手动编辑计划：第 ${row.no} 章`, [{ key: 'line', label: '这一行（清空＝删掉这一行）', type: 'textarea', rows: 4, value: row.line || '' }]);
    if (!f) return;
    const r = await call('novel_sync', { op: 'plan_put_line', name: curBook, no: row.no, line: f.line || '' });
    toast(r.msg, r.ok);
    loadNovelDetail();
  } else if (op === 'del') {
    if (!(await confirmBox('删除计划行', `只删大纲【章节计划】里第 ${row.no} 章这一行，正文不动。继续？`))) return;
    const r = await call('novel_sync', { op: 'plan_put_line', name: curBook, no: row.no, line: '' });
    toast(r.msg, r.ok);
    loadNovelDetail();
  } else if (op === 'ask') {
    if (row.written && !(await confirmBox(`第 ${row.no} 章已经写了正文`, '这一趟只改大纲里那一行计划，正文一个字不动。继续？'))) return;
    await startNovelJob('plan_ask', { no: row.no, ...s });
  }
}

// ---------------------------------------------------------------- 第 3 页：文笔库

async function loadStyleTab() {
  setTimeout(ensureTableResize, 30);
  const v = await call('style_view', {});
  stCurrentMtime = v.index_mtime ?? 0;
  $('st-status').textContent = `${v.count} 条 · 向量 ${v.vec_count} 条 · 编码器${v.embed_alive ? '在跑' : '没起来'} · 人物表 ${(v.casts || []).length} 张 · 队列待跑 ${v.queue_pending ?? 0}`;
  $('st-resume').classList.toggle('hidden', !(v.queue_pending > 0));
  $('st-resume').dataset.tip = `继续没跑完的队列${v.queue_pending ? '（' + v.queue_pending + ' 个文件）' : ''}\n\n接着跑上次没跑完的提取任务（进度存在 文笔库/.队列.json）`;
  recentBooks = v.books || [];
  loadStyleList();
  const techPane = document.querySelector('[data-pane="st"][data-val="tech"]');
  if (techPane && !techPane.classList.contains('hidden')) loadTechCards();
}

// 小说工坊详情页的「人物表」子标签：只显示当前这本书的人表与关系表
async function loadNovelCastTab() {
  const bk = pendingCastBook || curBook || activeBook();
  pendingCastBook = '';
  if (!bk) return;
  let cf = nvDetail && nvDetail.meta && nvDetail.meta.name === bk ? (nvDetail.cast_file || '') : '';
  let cg = nvDetail && nvDetail.meta && nvDetail.meta.name === bk ? (nvDetail.cast_guide || '') : '';
  if (!cf) {
    const d = await call('novel_detail', { name: bk });
    cf = d.cast_file || '';
    cg = d.cast_guide || cg;
  }
  if (cf) {
    if (castFile === cf && castObj && castDirty) {
      // 同一本书且未保存编辑：保留内存里的改动
      castBook = bk; // QCK-302：同书保留分支同样标记归属
    } else {
      if (castDirty && castFile) await saveCast();
      await loadCastFile(cf);
      castBook = bk; // QCK-302：装载成功，内存归属该书
    }
  } else {
    castBook = ''; // QCK-302：无表即清空归属
    castFile = '';
    castObj = null;
    castDirty = false;
    castPeopleDirty = false;
    castEdgesDirty = false;
    castSelP = new Set();
    castSelE = new Set();
    castPeople = [];
    castEdges = [];
    castItems = [];
    castItemsRaw = [];
    castItemsCurrent = [];
    castItemsExists = false;
    castItemsWarnings = [];
    itemsDirty = false;
    itemsBagFilter = '';
    castAffilFilter = '';
    castSelI = new Set();
    renderCastEditors();
    renderItemsEditors();
    $('cast-state').textContent = cg || `《${bk}》工坊还没有自己的人物表：点『给这本书建人物表…』（原书 txt 不在会明确报错，不拿文笔库旧表顶替）`;
    $('cast-detail').textContent = '';
    syncCastScanBtn();
  }
  setTimeout(ensureTableResize, 30);
}

function castMatchesBook(c, bk) {
  if (!c) return false;
  if (c.title === bk) return true;
  const b = (c.book || '').replace(/\\/g, '/');
  const base = b.split('/').pop() || '';
  return base === bk || base.replace(/\.txt$/i, '') === bk;
}

function openBookCast() {
  const bk = curBook || activeBook();
  if (!bk) return toast('先选中一本书', false);
  pendingCastBook = bk;
  showSub('nv', 'cast');
}

let recentBooks = [];
let stMode = 'list'; // list | search
let stSearchInfo = '';
async function loadStyleList() {
  if (stCachedRows && stCachedMtime === stCurrentMtime) {
    stAllRows = stCachedRows;
    stMode = 'list';
    stPage = 1;
    paintStyleRows();
    return;
  }
  const r = await call('style_list', { tag: $('st-q').value.trim() || '' });
  stAllRows = (r.rows || []).map((row) => ({ row, score: null, cos: null }));
  stCachedRows = stAllRows;
  stCachedMtime = stCurrentMtime;
  stMode = 'list';
  stPage = 1;
  paintStyleRows();
}

function paintStyleRows() {
  const onlyDoubt = $('st-doubt').checked;
  const onlyNone = $('st-none').checked;
  let rows = stAllRows;
  if (onlyDoubt) rows = rows.filter((h) => h.row.fit_state === '存疑');
  if (onlyNone) rows = rows.filter((h) => !h.row.fit_state || h.row.fit_state === '没量');
  const tb = $('st-table').querySelector('tbody');
  $('st-sel-lbl').textContent = stSelected.size ? `勾了 ${stSelected.size} 条` : (stMode === 'search' && stSearchInfo ? stSearchInfo : '');
  const totalPages = Math.max(1, Math.ceil(rows.length / ST_PAGE_SIZE));
  if (stPage > totalPages) stPage = totalPages;
  if (stPage < 1) stPage = 1;
  const pageRows = rows.slice((stPage - 1) * ST_PAGE_SIZE, stPage * ST_PAGE_SIZE);
  $('st-page-info').textContent = rows.length ? `第 ${stPage}/${totalPages} 页 · 共 ${rows.length} 条` : '共 0 条';
  $('st-prev').disabled = stPage <= 1;
  $('st-next').disabled = stPage >= totalPages;
  if (!pageRows.length) {
    tb.innerHTML = '<tr><td colspan="9" class="empty">没有条目</td></tr>';
    $('st-all').checked = false;
    return;
  }
  tb.innerHTML = pageRows
    .map((h) => {
      const r = h.row;
      const fs = r.fit_state ? `${r.fit_state}${r.fit != null ? ' ' + Number(r.fit).toFixed(2) : ''}` : '—';
      const extra = h.score != null ? ` <span class="muted">s${Number(h.score).toFixed ? Number(h.score).toFixed(3) : h.score}${h.cos != null ? ' c' + h.cos : ''}</span>` : '';
      return `<tr data-eid="${esc(r.id)}" class="${stSelected.has(r.id) ? 'sel' : ''}">
        <td class="ctr"><input type="checkbox" data-stck="${esc(r.id)}" ${stSelected.has(r.id) ? 'checked' : ''}></td>
        <td class="mono">${esc(r.id)}</td>
        <td>${esc((r.tags || []).join(' · '))}${extra}</td>
        <td class="clip">${esc(r.why || '')}</td>
        <td class="num">${r.chars || 0}</td>
        <td class="mono">${esc(fs)}</td>
        <td class="clip">${esc((r.who || []).join('、')) || '—'}</td>
        <td class="clip">${esc(r.source || r.book || '—')}</td>
        <td class="mono">${r.ts ? new Date(r.ts * 1000).toLocaleDateString('zh-CN') : '—'}</td></tr>`;
    })
    .join('');
  tb.querySelectorAll('input[data-stck]').forEach((cb) =>
    cb.addEventListener('change', () => {
      if (cb.checked) stSelected.add(cb.dataset.stck);
      else stSelected.delete(cb.dataset.stck);
      paintStyleRows();
    })
  );
  tb.querySelectorAll('tr').forEach((tr) => {
    tr.addEventListener('click', (ev) => {
      if (ev.target.tagName === 'INPUT' || !tr.dataset.eid) return;
      stSelected = new Set([tr.dataset.eid]);
      paintStyleRows();
    });
    tr.addEventListener('dblclick', () => viewStyleEntry(tr.dataset.eid));
  });
  $('st-all').checked = pageRows.length > 0 && pageRows.every((h) => stSelected.has(h.row.id));
  setTimeout(ensureTableResize, 0);
}

$('st-all').addEventListener('change', () => {
  const rows = [...document.querySelectorAll('#st-table tbody tr')].map((tr) => tr.dataset.eid).filter(Boolean);
  if ($('st-all').checked) rows.forEach((id) => stSelected.add(id));
  else rows.forEach((id) => stSelected.delete(id));
  paintStyleRows();
});

async function viewStyleEntry(eid) {
  if (!eid) return toast('先勾选或点选一条', false);
  const r = await call('style_get', { eid });
  if (!r.ok) return toast(r.msg, false);
  const row = r.row || {};
  const meta = `编号：${row.id}\n标签：${(row.tags || []).join(' · ')}\n为什么好：${row.why || ''}\n来源：${row.source || ''}\n在场：${(row.who || []).join('、') || '（没认出）'}\n符合度：${row.fit_state || '—'} ${row.fit != null ? row.fit : ''}（${row.fit_tag || ''}）${row.fit_judge ? ' 模型判「' + row.fit_judge + '」' : ''}`;
  stViewingId = eid;
  await modal(`条目 · ${row.id || eid}`, `<div class="muted small" style="white-space:pre-wrap;line-height:1.7">${esc(meta)}</div><pre class="logbox tall" style="max-height:360px">${esc(r.text || '（空）')}</pre>`, [{ label: '关闭', value: 1, cls: 'btn-ghost' }]);
}

// ---------- 全书文笔 · 技法卡（CHG-009） ----------
let sttSets = [];
let sttKey = '';
async function loadTechCards() {
  const r = await call('style_tech_list', {});
  if (!r.ok) { $('stt-status').textContent = r.msg || '技法卡读失败'; return; }
  sttSets = r.sets || [];
  if (!sttSets.some((s) => s.key === sttKey)) sttKey = sttSets.length ? sttSets[0].key : '';
  const sel = $('stt-book');
  sel.innerHTML = sttSets.length
    ? sttSets.map((s) => `<option value="${esc(s.key)}" ${s.key === sttKey ? 'selected' : ''}>${esc(s.title || s.key)}（${(s.cards || []).length} 张）</option>`).join('')
    : '<option value="">（还没有技法卡）</option>';
  sel.disabled = !sttSets.length;
  $('stt-rescan').disabled = !sttSets.length;
  $('stt-rescan').dataset.tip = sttSets.length
    ? '重新提取技法\n\n把当前这本书的旧技法卡集先留底进回收站（可还原），再按全书条目重新归纳一轮（需要文本模型服务在跑）。'
    : '还没有技法卡集：整本「从 txt 提取」读完后会自动归纳，先去「细节文笔」把书提完。';
  renderTechCards();
}
function renderTechCards() {
  const set = sttSets.find((s) => s.key === sttKey);
  const tb = $('stt-table').querySelector('tbody');
  const cards = (set && set.cards) || [];
  $('stt-status').textContent = set
    ? `${cards.length} 张技法卡 · 归纳于 ${set.ts ? new Date(set.ts * 1000).toLocaleString('zh-CN', { hour12: false }) : '—'}`
    : '';
  if (!sttSets.length) {
    tb.innerHTML = '<tr><td colspan="6" class="empty">还没有技法卡：技法在整本「从 txt 提取」读完时自动归纳——先把一本书提完再回这页浏览；提完还没卡，多半是条目没带手法标签，可在重提前先补标。</td></tr>';
    return;
  }
  if (!cards.length) {
    tb.innerHTML = '<tr><td colspan="6" class="empty">这本书的技法卡集是空的，可点上方「重新提取技法」重跑一轮。</td></tr>';
    return;
  }
  tb.innerHTML = cards
    .map((c) => {
      const ev = c.evidence || [];
      const evTip = ev.map((e) => `第 ${e.no} 章：${e.note || '（没写说明）'}`).join('\n');
      return `<tr>
        <td>${esc(c.kind || '—')}</td>
        <td class="clip">${esc(c.scene || '—')}</td>
        <td class="clip" ${c.desc ? `data-tip="${esc(c.desc)}"` : ''}>${esc(c.desc || '—')}</td>
        <td class="num">${ev.length}</td>
        <td class="clip" ${evTip ? `data-tip="${esc(evTip)}"` : ''}>${esc(ev.map((e) => e.no).join('、') || '—')}</td>
        <td class="ctr"><button type="button" class="btn-ghost small" data-ttdel="${esc(c.id)}">删</button></td></tr>`;
    })
    .join('');
  tb.querySelectorAll('button[data-ttdel]').forEach((b) =>
    b.addEventListener('click', async (ev) => {
      ev.stopPropagation();
      const id = b.dataset.ttdel;
      const cur = sttSets.find((s) => s.key === sttKey) || {};
      const card = (cur.cards || []).find((c) => c.id === id) || {};
      if (!(await confirmBox('删这张技法卡', `删掉「${card.kind || id}」这张技法卡？单卡删除不进回收站（整本留底只在「重新提取技法」时做）。`))) return;
      const r = await call('style_tech_del', { key: sttKey, id });
      toast(r.msg, r.ok);
      if (r.ok) await loadTechCards();
    })
  );
  setTimeout(ensureTableResize, 0);
}
$('stt-book').addEventListener('change', () => {
  sttKey = $('stt-book').value;
  renderTechCards();
});

async function onStyleAct(act) {
  if (act === 'list') {
    stSearchInfo = '';
    return loadStyleList();
  }
  if (act === 'search') {
    const q = $('st-q').value.trim();
    if (!q) return loadStyleList();
    const useScene = $('st-scene').checked;
    const r = await call('style_search', {
      query: q,
      limit: 200,
      kinds: useScene ? $('st-kinds').value.trim() : '',
      rel: useScene ? $('st-rel').value.trim() : '',
    });
    if (!r.ok) return toast(r.msg, false);
    stAllRows = (r.hits || []).map((h) => ({ row: h.row, score: h.score, cos: h.cos }));
    stMode = 'search';
    stSearchInfo = `口径：${r.mode || '—'}${r.info && r.info.scene ? ' ｜ ' + r.info.scene : ''}`;
    toast(stSearchInfo);
    stPage = 1;
    paintStyleRows();
  } else if (act === 'viewsel') {
    if (!stSelected.size) return toast('先勾选一条', false);
    viewStyleEntry([...stSelected][0]);
  } else if (act === 'delsel') {
    if (!stSelected.size) return toast('先勾选要删的条目', false);
    const dst = await confirmDeleteBox('删除选中', `把勾中的 ${stSelected.size} 条挪进回收站？`);
    if (!dst) return;
    let okn = 0;
    for (const eid of [...stSelected]) {
      const r = await call('style_delete', { eid, hard: dst.hard });
      if (r.ok) okn++;
    }
    stSelected = new Set();
    toast(`已删除 ${okn} 条`);
    loadStyleTab();
  } else if (act === 'paste') {
    const f = await formBox('粘贴一段存入', [
      { key: 'text', label: '认可的原文段落', type: 'textarea', rows: 6 },
      { key: 'hint', label: '你的评价（可选）', placeholder: '好在哪' },
      { key: 'tags', label: '手动标签（模型打不出时兜底）', placeholder: '例：雨夜氛围、感官递进' },
    ]);
    if (!f || !f.text.trim()) return;
    const r = await call('style_paste', { text: f.text, hint: f.hint || '', tags: f.tags || '', why: f.hint || '' });
    toast(r.msg, r.ok);
    if (r.ok) loadStyleTab();
  } else if (act === 'harvest') {
    const f = await formBox('从 txt 提取', [
      { key: 'paths', label: 'txt 路径（每行一个；几个文件要提同一类就都写这里）', type: 'textarea', rows: 3, placeholder: '~/书.txt' },
      { key: 'aspect', label: '想要的描写类型 / 指令（几个文件都提取这类）', placeholder: '例如：情感推进中的心理与身体反应；多类用 ； 隔开' },
      { key: 'chunk', label: '每块字数（0=按 ctx 自动）', value: '0' },
      { key: 'max', label: '每本最多摘多少段', value: '60' },
      { key: 'fresh', label: '从头重读（清掉旧队列，不要上次进度）', type: 'check', value: false },
    ]);
    if (!f) return;
    const paths = (f.paths || '').split('\n').map((x) => x.trim()).filter(Boolean);
    if (!paths.length) return toast('至少填一个 txt 路径', false);
    const r = await call('style_job', { kind: 'harvest_batch', args: { paths, aspect: f.aspect || '', chunk: Number(f.chunk || 0), max: Number(f.max || 60), fresh: f.fresh } });
    toast(r.msg, r.ok);
    checkStyleJob();
  } else if (act === 'resume') {
    if (!(await confirmBox('继续没跑完的队列', '把上次排队提取没跑完的文件接着跑？'))) return;
    const r = await call('style_job', { kind: 'resume_queue', args: {} });
    toast(r.msg, r.ok);
    checkStyleJob();
  } else if (act === 'check') {
    const books = recentBooks.map((b) => b.name);
    const f = await formBox('查重（12 字滑窗，阈值 0.5%）', [
      { key: 'path', label: '要查重的文件路径', placeholder: '~/新章.md' },
      { key: 'text', label: '……或者直接贴文字', type: 'textarea', rows: 4 },
      { key: 'book', label: '跟哪本书比', type: 'select', options: [{ value: '', label: '（不跟任何书比）' }, ...books], value: books[0] || '' },
      { key: 'lib', label: '跟整个文笔库比（查有没有抄参考）', type: 'check', value: true },
    ]);
    if (!f) return;
    const r = await call('style_check', { path: f.path || '', text: f.text || '', book: f.book || '', lib: f.lib });
    await modal('查重结果', `<pre class="logbox">${esc(r.msg || '')}</pre>`, [{ label: '关闭', value: 1, cls: 'btn-ghost' }]);
  } else if (act === 'dir') {
    const r = await call('style_dir_open', {});
    toast(r.msg, r.ok);
  } else if (act === 'stexport') {
    const q = $('st-q').value.trim();
    const f = await formBox('导出成 ST 世界书', [
      { key: 'name', label: '世界书名字', value: q ? '文笔库·' + q : '文笔库' },
      { key: 'all', label: '导出整库（不勾＝只导标签里包含搜索词的条目）', type: 'check', value: !q },
    ]);
    if (!f) return;
    if (!(await confirmBox('导出成 ST 世界书', `写入 SillyTavern 世界书「${f.name || '文笔库'}」？同名文件会被整个替换。`))) return;
    const r = await call('style_st_export', { name: f.name || '文笔库', tag: f.all ? '' : q });
    toast(r.msg, r.ok);
  } else if (act === 'review') {
    if (!(await confirmBox('复核认不出的段落', '只挑「一个称呼都没 grep 到」的段落再问模型一轮（依据逐字核对，核不过不收）。继续？'))) return;
    const r = await call('style_job', { kind: 'review', args: { dry: false } });
    toast(r.msg, r.ok);
    checkStyleJob();
  } else if (act === 'bfit') {
    if (!(await confirmBox('回填符合度', '给老条目补 fit 字段（需要向量编码器，可能较久）。继续？'))) return;
    const r = await call('style_job', { kind: 'backfill_fit', args: { dry: false } });
    toast(r.msg, r.ok);
    checkStyleJob();
  } else if (act === 'bwho') {
    const book = (castObj && castObj.book) || '';
    if (!(await confirmBox('补在场人物（这本）', '拿文笔库自己那张表回头 grep 文笔库里这本书的段落，补上 who（纯程序匹配）。\n\n动的是文笔库自己那份人物表，不影响小说工坊这份。继续？'))) return;
    const r = await call('style_job', { kind: 'backfill_who', args: { dry: false, book } });
    return toast(r.msg, r.ok), checkStyleJob();
  } else if (act === 'bwhoall') {
    if (!(await confirmBox('补在场人物（全库）', '拿文笔库自己那些人物表回头 grep 文笔库里存过的段落，把「这段里是谁」补上（纯程序匹配，不问模型）。\n\n动的是文笔库自己那份人物表，不影响小说工坊这份。继续？'))) return;
    const r = await call('style_job', { kind: 'backfill_who', args: { dry: false } });
    toast(r.msg, r.ok);
    return checkStyleJob();
  } else if (act === 'cancel') {
    const r = await call('style_job_cancel', {});
    toast(r.msg, r.ok);
  } else if (act === 'techrescan') {
    if (!sttKey) return toast('还没有技法卡集可重提', false);
    const cur = sttSets.find((s) => s.key === sttKey) || {};
    if (!(await confirmBox('重新提取技法', `留底《${cur.title || sttKey}》现有的 ${(cur.cards || []).length} 张技法卡（挪进回收站，可还原），再按全书条目重新归纳一轮。需要文本模型服务在跑。继续？`))) return;
    const r = await call('style_tech_rescan', { key: sttKey });
    toast(r.msg, r.ok);
    checkStyleJob();
  }
}

let styleLiveRefreshAt = 0;
async function checkStyleJob() {
  const js = await call('style_job_status', {});
  const kind = jobKindOf(js);
  stSlotBusy = !!(js && js.busy && kind.startsWith('style:')); // CHG-031 C6 双槽快照（只加不改既有分支）
  if (!kind.startsWith('style:')) {
    stJobWasBusy = false;
    return;
  }
  if (current !== 'style') {
    // 从小说工坊启动的人物表/补全任务由 checkNovelJob 负责刷新与提示
    stJobWasBusy = js.busy;
    return;
  }
  $('st-cancel').disabled = !js.busy;
  // 全书文笔子页的重提任务条（复用同一条 job 状态）
  const lastKind = (js.last && js.last.kind) || '';
  const techJob = (js.kind || '').startsWith('style:tech') || lastKind.startsWith('style:tech');
  $('stt-rescan').disabled = js.busy || !sttSets.length;
  $('stt-job-fill').style.width = techJob ? Math.round((js.pct || 0) * 100) + '%' : '0%';
  $('stt-job-fill').classList.toggle('fail', techJob && !js.busy && js.last && js.last.ok === false);
  $('stt-job-stage').textContent = js.busy
    ? (techJob ? `${js.stage}  ${Math.round((js.pct || 0) * 100)}%` : '别的任务在跑，稍后再重提')
    : (techJob ? (js.last.ok == null ? '空闲' : (js.last.ok ? '上次重提完成' : '上次重提失败')) : '空闲');
  $('st-job-fill').style.width = Math.round((js.pct || 0) * 100) + '%';
  $('st-job-fill').classList.toggle('fail', !js.busy && js.last && js.last.ok === false);
  $('st-job-stage').textContent = js.busy ? `${js.stage}  ${Math.round((js.pct || 0) * 100)}%` : (js.last.ok == null ? '空闲' : (js.last.ok ? '上次完成' : '上次失败'));
  if (js.busy) {
    const now = Date.now();
    const ae = document.activeElement;
    const typing = ae && ae.closest && ae.closest('#page-style input, #page-style select, #page-style textarea');
    if (!typing && stMode !== 'search' && now - styleLiveRefreshAt >= 1500) {
      styleLiveRefreshAt = now;
      await loadStyleTab();
    }
  }
  if (stJobWasBusy && !js.busy) {
    const last = js.last || {};
    $('st-job-last').textContent = last.msg || '';
    toast(`任务${last.ok ? '完成' : '失败'}：${(last.msg || '').slice(0, 120)}`, !!last.ok);
    await loadStyleTab();
  }
  stJobWasBusy = js.busy;
}

// ---------- 时间线标签页 ----------

function tlDayLabel(day) {
  const d = Math.max(1, Number(day) || 1);
  const year = Math.floor((d - 1) / 365) + 1;
  const dor = ((d - 1) % 365) + 1;
  return `第${year}年 第${dor}天`;
}

function tlSortEvents(evs) {
  return [...(evs || [])].sort((a, b) => {
    const ca = Number(a.chapter || 0), cb = Number(b.chapter || 0);
    const ma = ca > 0 ? ca : 1e9, mb = cb > 0 ? cb : 1e9;
    if (ma !== mb) return ma - mb;
    const sa = Number(a.scene || 0), sb = Number(b.scene || 0);
    if (sa !== sb) return sa - sb;
    const oa = Number(a.order || 0), ob = Number(b.order || 0);
    if (oa !== ob) return oa - ob;
    const da = Number(a.day || 1), db = Number(b.day || 1);
    if (da !== db) return da - db;
    return String(a.id || '').localeCompare(String(b.id || ''));
  });
}

function applyTlTableOpen() {
  const sp = $('tl-split');
  const btn = $('tl-table-toggle');
  if (sp) {
    sp.classList.toggle('table-collapsed', !nvTlTableOpen);
    sp.style.setProperty('--tl-graph-pct', tlSplitPct.toFixed(1) + '%');
  }
  if (btn) {
    btn.textContent = nvTlTableOpen ? '›' : '‹';
    const tip = nvTlTableOpen ? '收起表格' : '展开表格';
    btn.title = tip;
    btn.setAttribute('aria-label', tip);
  }
}

function applyTlZoom() {
  const svg = document.querySelector('#tl-graph svg');
  const stage = $('tl-graph-stage');
  if (!svg || !stage) return;
  const w = Number(svg.dataset.w || 800), h = Number(svg.dataset.h || 300);
  const z = Math.max(0.5, Math.min(2, nvTlZoom || 1));
  svg.setAttribute('width', String(Math.round(w * z)));
  svg.setAttribute('height', String(Math.round(h * z)));
  svg.style.maxWidth = 'none';
  stage.style.width = Math.round(w * z) + 'px';
  stage.style.height = Math.round(h * z) + 'px';
}

function renderTimelineGraph(evs) {
  const box = $('tl-graph');
  if (!box) return;
  const list = tlSortEvents(evs);
  if (!list.length) {
    box.innerHTML = '<p class="muted small">还没有时间线节点。写章后会自动提取，也可以点「从全书重建时间线…」。</p>';
    return;
  }
  const seqOf = new Map(list.map((e, i) => [e, i + 1]));
  const byDay = new Map();
  const groups = [];
  const groupKeyOf = (e) => {
    const ch = Number(e.chapter || 0);
    if (ch > 0) return 'c:' + ch;
    const d = Math.max(1, Number(e.day || 1));
    return 'd:' + d;
  };
  list.forEach((e) => {
    const k = groupKeyOf(e);
    if (!byDay.has(k)) { byDay.set(k, []); groups.push(k); }
    byDay.get(k).push(e);
  });
  const days = groups;
  const left = 68, top = 52, colW = 264, cardW = 222, cardH = 82, rowGap = 94;
  const maxRows = Math.max(...days.map((d) => byDay.get(d).length), 1);
  const W = Math.max(860, left + days.length * colW + 24);
  const H = Math.max(250, top + maxRows * rowGap + 20);
  const trunc = (s, n) => ([...String(s || '')].length > n ? [...String(s || '')].slice(0, n - 1).join('') + '…' : String(s || ''));
  let svg = `<svg id="tl-svg" data-w="${W}" data-h="${H}" width="${W}" height="${H}" viewBox="0 0 ${W} ${H}" xmlns="http://www.w3.org/2000/svg">`;
  let defs = '';
  const lineEnd = left + Math.max(days.length - 1, 0) * colW + cardW + 18;
  svg += `<line x1="${left - 34}" y1="26" x2="${lineEnd}" y2="26" class="tl-axis"/>`;
  days.forEach((key, i) => {
    const cx = left + i * colW;
    const grp = byDay.get(key) || [];
    const chNo = Number((grp[0] || {}).chapter || 0);
    const daySet = [...new Set(grp.map((e) => Number(e.day || 1)))];
    const dayLabel = daySet.map(tlDayLabel).join(' / ');
    const colTitle = chNo > 0 ? `第${chNo}章 · ${dayLabel}` : dayLabel;
    svg += `<circle cx="${cx + 8}" cy="26" r="6" class="tl-dot"/><text x="${cx + 20}" y="31" class="tl-day">${esc(trunc(colTitle, 24))}</text>`;
    grp.forEach((e, j) => {
      const d = Math.max(1, Number(e.day || 1));
      const x = cx, y = top + j * rowGap;
      const status = e.status === 'planned' ? 'planned' : (e.status === 'flashback' ? 'flashback' : (e.status === 'jump' ? 'jump' : (e.status === 'preview' ? 'preview' : 'actual')));
      const ch = Number(e.chapter || 0), sc = Number(e.scene || 0);
      const head = `${e.time || ''}${ch ? ` · 第${ch}章${sc ? `第${sc}场` : ''}` : ''}`;
      const place = e.place ? `@${e.place}` : '';
      const who = Array.isArray(e.who) ? e.who.join('、') : String(e.who || '');
      const st = Array.isArray(e.state_changes) ? e.state_changes.join('；') : String(e.state_changes || '');
      const seq = seqOf.get(e) || 0;
      const tip = `#${seq} ${tlDayLabel(d)}（第${d}天） ${e.time || ''}｜${e.place || ''}｜${who}｜${e.event || ''}${st ? '｜状态：' + st : ''}`;
      const cid = `tlclip_${i}_${j}`;
      defs += `<clipPath id="${cid}"><rect x="${x + 4}" y="${y + 2}" width="${cardW - 8}" height="${cardH - 4}"/></clipPath>`;
      svg += `<g class="tl-card ${status}${e.locked ? ' locked' : ''}" data-tlid="${esc(String(e.id || ''))}" data-tlseq="${seq}"><title>${esc(tip)}</title>`;
      svg += `<rect x="${x}" y="${y}" width="${cardW}" height="${cardH}" rx="8"/>`;
      svg += `<g clip-path="url(#${cid})">`;
      svg += `<text x="${x + 10}" y="${y + 17}" class="tl-card-head">${esc(trunc(head, 14))}</text>`;
      svg += `<text x="${x + cardW - 10}" y="${y + 17}" text-anchor="end" class="tl-card-seq">#${seq}</text>`;
      svg += `<text x="${x + 10}" y="${y + 35}" class="tl-card-sub">${esc(trunc(`${place} ${who}`, 18))}</text>`;
      svg += `<text x="${x + 10}" y="${y + 56}" class="tl-card-ev">${esc(trunc(e.event || '', 16))}</text>`;
      if (st) svg += `<text x="${x + 10}" y="${y + 73}" class="tl-card-state">状态：${esc(trunc(st, 16))}</text>`;
      svg += '</g></g>';
    });
  });
  const fullSvg = `<svg id="tl-svg" data-w="${W}" data-h="${H}" width="${W}" height="${H}" viewBox="0 0 ${W} ${H}" xmlns="http://www.w3.org/2000/svg"><defs>${defs}</defs>${svg.slice(svg.indexOf('>') + 1)}</svg>`;
  box.innerHTML = `<div class="tl-graph-stage" id="tl-graph-stage" style="width:${W}px;height:${H}px">${fullSvg}</div>`;
  applyTlZoom();
  box.querySelectorAll('.tl-card').forEach((g) => {
    g.addEventListener('dblclick', (ev) => {
      ev.stopPropagation();
      const id = String(g.dataset.tlid || '');
      const idx = (nvTimeline && nvTimeline.events ? nvTimeline.events : []).findIndex((e) => String(e.id || '') === id);
      if (idx >= 0) openTimelineRowEditor(idx);
    });
  });
}

function collectTimelineRows() {
  const rows = [...document.querySelectorAll('#tl-table tbody tr[data-tli]')];
  return rows.map((tr, i) => {
    const val = (k) => ((tr.querySelector(`[data-tlf="${k}"]`) || {}).value || '').trim();
    const old = (nvTimeline && nvTimeline.events && nvTimeline.events[Number(tr.dataset.tli)]) || {};
    const num = (k, d) => {
      const n = parseInt(val(k), 10);
      return Number.isFinite(n) ? n : d;
    };
    const oldDay = Math.max(1, Number(old.day || 1));
    const oldYear = Math.floor((oldDay - 1) / 365) + 1;
    const oldDoy = ((oldDay - 1) % 365) + 1;
    const year = Math.max(1, num('year', oldYear));
    const doy = Math.min(365, Math.max(1, num('doy', oldDoy)));
    const split = (s) => String(s || '').split(/[、,，;；]/).map((x) => x.trim()).filter(Boolean);
    return {
      id: old.id || `T${Date.now()}-${i + 1}`,
      day: (year - 1) * 365 + doy,
      time: val('time'),
      order: i + 1,
      chapter: Math.max(0, num('chapter', 0)),
      scene: Math.max(0, num('scene', 0)),
      place: val('place'),
      who: split(val('who')),
      event: val('event'),
      state_changes: String(val('states') || '').split('；').map((x) => x.trim()).filter(Boolean),
      status: old.status || 'actual',
      locked: !!(tr.querySelector('[data-tlck]') || {}).checked,
      source: old.source || '手动',
    };
  });
}

function openTimelineRowEditor(idx) {
  if (!nvTimeline) return;
  nvTimeline.events = collectTimelineRows();
  const e = (nvTimeline.events || [])[Number(idx)];
  if (!e) return;
  const who = Array.isArray(e.who) ? e.who.join('、') : e.who || '';
  const states = Array.isArray(e.state_changes) ? e.state_changes.join('；') : e.state_changes || '';
  const edDay = Math.max(1, Number(e.day || 1));
  const edYear = Math.floor((edDay - 1) / 365) + 1;
  const edDoy = ((edDay - 1) % 365) + 1;
  formBox('时间线节点 · 查看/编辑整行', [
    { key: 'year', label: '第几年', type: 'number', value: edYear },
    { key: 'doy', label: '该年第几天（1～365）', type: 'number', value: edDoy },
    { key: 'time', label: '时段（清晨/上午/中午/下午/傍晚/夜里）', value: e.time || '' },
    { key: 'chapter', label: '章号（0＝不挂章）', type: 'number', value: e.chapter || 0 },
    { key: 'scene', label: '场次', type: 'number', value: e.scene || 0 },
    { key: 'place', label: '地点', value: e.place || '' },
    { key: 'who', label: '人物（顿号分隔）', value: who },
    { key: 'event', label: '最重要的事', type: 'textarea', rows: 4, value: e.event || '' },
    { key: 'states', label: '人物状态变化（分号分隔）', type: 'textarea', rows: 3, value: states },
    { key: 'status', label: '状态', type: 'select', options: [
      { value: 'actual', label: '正文' }, { value: 'planned', label: '计划' },
      { value: 'flashback', label: '回忆' }, { value: 'jump', label: '时间跳转' },
      { value: 'preview', label: '闪前/序章' },
    ], value: e.status || 'actual' },
    { key: 'locked', label: '锁定（重建时间线时不动这条）', type: 'check', value: !!e.locked },
  ]).then((f) => {
    if (!f) return;
    const yy = Math.max(1, parseInt(f.year, 10) || 1);
    const dd = Math.min(365, Math.max(1, parseInt(f.doy, 10) || 1));
    e.day = (yy - 1) * 365 + dd;
    e.time = String(f.time || '').trim();
    e.chapter = Math.max(0, parseInt(f.chapter, 10) || 0);
    e.scene = Math.max(0, parseInt(f.scene, 10) || 0);
    e.place = String(f.place || '').trim();
    e.who = splitList(f.who);
    e.event = String(f.event || '').trim();
    e.state_changes = String(f.states || '').split(/[;；]/).map((x) => x.trim()).filter(Boolean);
    e.status = f.status || 'actual';
    e.locked = !!f.locked;
    nvTimelineDirty = true;
    renderTimelineTab();
  });
}

function renderTimelineTab() {
  if (!nvTimeline) nvTimeline = { version: 1, current: { day: 1, time: '', place: '' }, events: [] };
  const evs = tlSortEvents(nvTimeline.events || []);
  nvTimeline.events = evs;
  const tlTbl = $('tl-table');
  const dayTh = tlTbl && tlTbl.querySelector('thead th:nth-child(2)');
  if (dayTh) {
    const maxYearDigits = evs.reduce((m, e) => {
      const d = Math.max(1, Number(e.day || 1));
      const y = Math.floor((d - 1) / 365) + 1;
      return Math.max(m, String(y).length);
    }, 1);
    const needMin = Math.max(112, Math.ceil(92 + maxYearDigits * 8));
    if (tlTbl.dataset.resized === '1') updateTableColumnMin(tlTbl, 1, needMin);
    else dayTh.dataset.min = String(needMin);
  }
  const cur = nvTimeline.current || {};
  const last = evs.length ? evs[evs.length - 1] : null;
  const day = cur.day || (last ? last.day : 1) || 1;
  const tm = cur.time || (last && last.time) || '';
  const pl = cur.place || (last && last.place) || '';
  if ($('tl-note')) $('tl-note').textContent = `当前故事时间：${tlDayLabel(day)}（第 ${day} 天）${tm ? ' ' + tm : ''}${pl ? ' · ' + pl : ''} · 共 ${evs.length} 条节点`;
  const tb = $('tl-table') && $('tl-table').querySelector('tbody');
  if (tb) {
    tb.innerHTML = evs.length
      ? evs.map((e, i) => {
          const ch = Number(e.chapter || 0), sc = Number(e.scene || 0);
          const who = Array.isArray(e.who) ? e.who.join('、') : (e.who || '');
          const states = Array.isArray(e.state_changes) ? e.state_changes.join('；') : (e.state_changes || '');
          const badge = e.status === 'planned' ? ' <span class="badge dim">计划</span>' : (e.status === 'flashback' ? ' <span class="badge">回忆</span>' : (e.status === 'jump' ? ' <span class="badge warn">时间跳转</span>' : (e.status === 'preview' ? ' <span class="badge">闪前/序章</span>' : '')));
          const dayNo = Math.max(1, Number(e.day || 1));
          const dayYear = Math.floor((dayNo - 1) / 365) + 1;
          const dayDoy = ((dayNo - 1) % 365) + 1;
          return `<tr data-tli="${i}" data-tlid="${esc(String(e.id || ''))}" data-tlseq="${i + 1}">
            <td class="tl-seq" title="与左侧时间线卡片序号对应">#${i + 1}</td>
            <td class="tl-daycell" title="${esc(tlDayLabel(dayNo))}（合计第${dayNo}天）">
              <div class="tl-ymd">
                <input data-tlf="year" type="number" min="1" value="${dayYear}" title="第几年"><span>年</span>
                <input data-tlf="doy" type="number" min="1" max="365" value="${dayDoy}" title="该年第几天（1～365）"><span>日</span>
              </div>
            </td>
            <td><input data-tlf="time" value="${esc(e.time || '')}" placeholder="傍晚" title="${esc(e.time || '')}"></td>
            <td><input data-tlf="chapter" type="number" min="0" value="${ch}" title="第${ch}章"></td>
            <td><input data-tlf="scene" type="number" min="0" value="${sc}" title="第${sc}场"></td>
            <td><input data-tlf="place" value="${esc(e.place || '')}" title="${esc(e.place || '')}"></td>
            <td><input data-tlf="who" value="${esc(who)}" title="${esc(who)}"></td>
            <td><input data-tlf="event" value="${esc(e.event || '')}" title="${esc(e.event || '')}">${badge}</td>
            <td><input data-tlf="states" value="${esc(states)}" title="${esc(states)}"></td>
            <td class="ctr"><input data-tlck type="checkbox" ${e.locked ? 'checked' : ''}></td>
            <td><div class="tl-rowbtns"><button type="button" class="ibtn ibtn-sm" data-tlrow="${i}" data-tip="展开查看/编辑整行\n\n展开这一行节点查看/编辑全部字段" title="展开查看/编辑整行" aria-label="展开查看/编辑整行">${ICONS.view}</button><button type="button" class="ibtn ibtn-sm ibtn-danger" data-tldel="${i}" data-tip="删除节点\n\n删掉这一行时间线节点" title="删除节点" aria-label="删除节点">${ICONS.del}</button></div></td>
          </tr>`;
        }).join('')
      : '<tr><td colspan="11" class="empty">还没有时间线节点：写章后会自动提取，也可以点「从全书重建时间线…」</td></tr>';
    tb.querySelectorAll('input[data-tlf],input[data-tlck]').forEach((el) => {
      el.addEventListener('input', () => {
        nvTimelineDirty = true;
        if (el.dataset.tlf === 'year') {
          const digits = String(el.value || '').replace(/\D/g, '').length || 1;
          updateTableColumnMin($('tl-table'), 1, Math.max(112, Math.ceil(92 + digits * 8)));
        }
      });
      el.addEventListener('change', () => { nvTimelineDirty = true; });
    });
    tb.querySelectorAll('[data-tldel]').forEach((btn) => {
      btn.addEventListener('click', () => {
        nvTimeline.events = collectTimelineRows();
        nvTimeline.events.splice(Number(btn.dataset.tldel), 1);
        nvTimelineDirty = true;
        renderTimelineTab();
      });
    });
    tb.querySelectorAll('[data-tlrow]').forEach((btn) => {
      btn.addEventListener('click', (ev) => {
        ev.stopPropagation();
        openTimelineRowEditor(Number(btn.dataset.tlrow));
      });
    });
    tb.querySelectorAll('tr[data-tli]').forEach((tr) => {
      tr.addEventListener('dblclick', (ev) => {
        if (ev.target.closest('button,input[type=checkbox]')) return;
        openTimelineRowEditor(Number(tr.dataset.tli));
      });
    });
  }
  renderTimelineGraph(evs);
  applyTlTableOpen();
  setTimeout(ensureTableResize, 0);
}

async function saveTimelineTab() {
  if (!curBook) return false;
  nvTimeline = nvTimeline || { version: 1, current: { day: 1, time: '', place: '' }, events: [] };
  nvTimeline.events = collectTimelineRows();
  const r = await call('novel_sync', { op: 'timeline_save', name: curBook, timeline: nvTimeline });
  toast(r.msg, r.ok);
  if (!r.ok) return false;
  nvTimelineDirty = false;
  const d = await call('novel_detail', { name: curBook });
  nvDetail = d;
  nvTimeline = d.timeline || { version: 1, current: { day: 1, time: '', place: '' }, events: [] };
  renderTimelineTab();
  return true;
}

async function onNvTimelineAct(act) {
  if (!curBook) return;
  if (nvArchived && act !== 'refresh') return toast('《' + curBook + '》已归档收官，先回档再改时间线', false);
  if (act === 'add') {
    nvTimeline = nvTimeline || { version: 1, current: { day: 1, time: '', place: '' }, events: [] };
    nvTimeline.events = collectTimelineRows();
    const cur = nvTimeline.current || {};
    const last = nvTimeline.events.length ? nvTimeline.events[nvTimeline.events.length - 1] : null;
    nvTimeline.events.push({
      id: `T${Date.now()}`,
      day: Number(cur.day || (last && last.day) || 1),
      time: cur.time || '',
      order: nvTimeline.events.length + 1,
      chapter: 0, scene: 0, place: '', who: [], event: '', state_changes: [],
      status: 'actual', locked: true, source: '手动',
    });
    nvTimelineDirty = true;
    renderTimelineTab();
    return;
  }
  if (act === 'save') { await saveTimelineTab(); return; }
  if (act === 'refresh') { nvTimelineDirty = false; await loadNovelDetail(); return; }
  if (act === 'rebuild') {
    if (nvTimelineDirty && !(await confirmBox('有未保存改动', '时间线有未保存的改动，继续重建会覆盖它们。继续？'))) return;
    if (!(await confirmBox('从全书重建时间线', '让模型逐章读正文，重新提取整本书的时间线节点，并按未写章节计划补齐计划节点（会调用模型较久，原有时间线先备份到回收站）。继续？'))) return;
    await startNovelJob('timeline_rebuild', { ...nvSrv() });
    return;
  }
  if (act === 'plan') {
    if (nvTimelineDirty && !(await saveTimelineTab())) return;
    if (!(await confirmBox('按计划补齐时间线', '按未写章节的章节计划生成/更新 [计划] 时间线节点（已写章节和作者锁定节点不动）。继续？'))) return;
    await startNovelJob('timeline_plan', { ...nvSrv() });
  }
}

(function initTimelineGraphPan() {
  const tbtn = $('tl-table-toggle');
  if (tbtn) {
    let suppressToggle = false;
    tbtn.addEventListener('mousedown', (ev) => {
      if (!nvTlTableOpen) return;
      const sp = $('tl-split');
      if (!sp) return;
      ev.preventDefault();
      const gp = sp.querySelector('.tl-graph-pane');
      if (!gp) return;
      const total = Math.max(400, sp.getBoundingClientRect().width - tbtn.offsetWidth - 12);
      const startX = ev.clientX;
      const startW = gp.getBoundingClientRect().width;
      let moved = false;
      tbtn.classList.add('dragging');
      const move = (e) => {
        const dx = e.clientX - startX;
        if (Math.abs(dx) > 2) moved = true;
        const w = Math.max(180, Math.min(total - 180, startW + dx));
        tlSplitPct = Math.max(20, Math.min(80, (w / total) * 100));
        sp.style.setProperty('--tl-graph-pct', tlSplitPct.toFixed(1) + '%');
      };
      const up = () => {
        document.removeEventListener('mousemove', move);
        document.removeEventListener('mouseup', up);
        tbtn.classList.remove('dragging');
        if (moved) {
          suppressToggle = true;
          try { localStorage.setItem('sb_tl_split_pct', tlSplitPct.toFixed(1)); } catch (e) {}
          setTimeout(() => { suppressToggle = false; }, 0);
        }
      };
      document.addEventListener('mousemove', move);
      document.addEventListener('mouseup', up);
    });
    tbtn.addEventListener('click', () => {
      if (suppressToggle) return;
      nvTlTableOpen = !nvTlTableOpen;
      try { localStorage.setItem('sb_tl_table_open', nvTlTableOpen ? '1' : '0'); } catch (e) {}
      applyTlTableOpen();
    });
  }
  const box = $('tl-graph');
  if (!box) return;
  let drag = false, sx = 0, sy = 0, sl = 0, st = 0;
  box.addEventListener('mousedown', (ev) => {
    if (ev.button !== 0 || ev.target.closest('.tl-card')) return;
    drag = true; sx = ev.clientX; sy = ev.clientY; sl = box.scrollLeft; st = box.scrollTop;
    box.classList.add('dragging');
  });
  window.addEventListener('mouseup', () => { if (drag) { drag = false; box.classList.remove('dragging'); } });
  window.addEventListener('mousemove', (ev) => {
    if (!drag) return;
    box.scrollLeft = sl - (ev.clientX - sx);
    box.scrollTop = st - (ev.clientY - sy);
  });
  box.addEventListener('wheel', (ev) => {
    if (ev.ctrlKey) {
      ev.preventDefault();
      nvTlZoom = Math.max(0.5, Math.min(2, (nvTlZoom || 1) * (ev.deltaY < 0 ? 1.1 : 0.9)));
      applyTlZoom();
      return;
    }
    if (box.scrollWidth > box.clientWidth) {
      ev.preventDefault();
      box.scrollLeft += ev.deltaY;
    }
  }, { passive: false });
})();

// ---------- 情感线标签页（CHG-023） ----------

// BEGIN-CHG023-LOGIC —— CHG-023 情感线纯逻辑（不碰 DOM），供 app/tests/chg023-emotion-map.test.mjs 提取脱敏单测。
// 与后端 n22 同规则：lit ⟺ anchor<=have；locked ⟺ !lit；current＝该线 anchor<=have 的最后一个阶段（读取时派生，不落盘）。
// 全局 seq：跨线按 (anchor, 线序, 线内序) 稳定编号 1..N（镜像 emotion_normalize），图卡 #seq ↔ 表格「序号」列对得上。
function emSplitPair(s) {
  return String(s || '').split(/[、，,×]/).map((x) => x.trim()).filter(Boolean);
}

function emDeriveStages(lines, have) {
  const h = Math.max(0, Number(have) || 0);
  const out = [];
  (lines || []).forEach((l) => {
    const stages = [...(l.stages || [])].sort((a, b) => (Number(a.anchor || 0) - Number(b.anchor || 0))); // JS sort 稳定：同 anchor 保原序
    let lastLit = -1;
    stages.forEach((s, i) => { if (Number(s.anchor || 0) <= h) lastLit = i; });
    out.push({
      id: l.id, pair: l.pair || [], label: l.label || '',
      stages: stages.map((s, i) => {
        const lit = Number(s.anchor || 0) <= h;
        return Object.assign({}, s, { lit, locked: !lit, current: lit && i === lastLit });
      }),
    });
  });
  return out;
}

function emSeqAssign(lines) {
  const flat = [];
  (lines || []).forEach((l, li) => (l.stages || []).forEach((s, si) => flat.push({ li, si, anchor: Number(s.anchor || 0) })));
  flat.sort((a, b) => a.anchor - b.anchor || a.li - b.li || a.si - b.si);
  const seq = new Map();
  flat.forEach((f, i) => seq.set(f.li + ':' + f.si, i + 1));
  return seq;
}

function emFlatRows(lines, seqMap) {
  const rows = [];
  (lines || []).forEach((l, li) => (l.stages || []).forEach((s, si) => {
    rows.push({ li, si, seq: (seqMap && seqMap.get(li + ':' + si)) || rows.length + 1, stage: s, line: l });
  }));
  return rows;
}

// edits：[{li,si,pair,label,anchor,title,from,to,note}] → 新 lines（只回传可编辑字段；seq/lit/locked/current 派生只读，剔除不写回，后端重编/重派生）。
function emApplyRowEdits(baseLines, edits) {
  const lines = (baseLines || []).map((l) => ({
    id: l.id, pair: l.pair || [], label: l.label || '',
    stages: (l.stages || []).map((s) => ({ id: s.id, anchor: Number(s.anchor || 0), title: s.title || '', from: s.from || '', to: s.to || '', note: s.note || '' })),
  }));
  (edits || []).forEach((ed) => {
    const l = lines[ed.li];
    if (!l) return;
    if (Array.isArray(ed.pair) && ed.pair.length === 2) l.pair = ed.pair;
    if (typeof ed.label === 'string') l.label = ed.label;
    const st = (l.stages || [])[ed.si];
    if (!st) return;
    if (ed.anchor !== undefined) st.anchor = Math.max(0, Number(ed.anchor) || 0);
    if (ed.title !== undefined) st.title = String(ed.title || '');
    if (ed.from !== undefined) st.from = String(ed.from || '');
    if (ed.to !== undefined) st.to = String(ed.to || '');
    if (ed.note !== undefined) st.note = String(ed.note || '');
  });
  return lines;
}

// 图布局：x＝锚定章号横轴（列 i 起于 left+(i-1)*colW），y＝配对线泳道；画布按内容自适应含 pad（不裁剪）。
function emLayout(lines, have, opts) {
  const o = Object.assign({ left: 150, top: 48, colW: 168, cardW: 148, cardH: 64, rowGap: 96, pad: 40 }, opts || {});
  const cards = [];
  const lanes = [];
  let maxAnchor = 1;
  (lines || []).forEach((l) => (l.stages || []).forEach((s) => { maxAnchor = Math.max(maxAnchor, Number(s.anchor || 0)); }));
  (lines || []).forEach((l, li) => {
    const y = o.top + li * o.rowGap;
    lanes.push({ li, y, label: l.label || (l.pair || []).join('×') });
    const seen = {};
    (l.stages || []).forEach((s, si) => {
      const anchor = Math.max(0, Number(s.anchor || 0));
      const dup = seen[anchor] || 0;
      seen[anchor] = dup + 1;
      const x = o.left + Math.max(0, anchor - 1) * o.colW + dup * Math.round(o.cardW * 0.4);
      cards.push({
        x, y, w: o.cardW, h: o.cardH, li, si, anchor, seq: Number(s.seq || 0),
        title: s.title || '', lit: !!s.lit, locked: !!s.locked, current: !!s.current,
      });
    });
  });
  const right = cards.length ? Math.max.apply(null, cards.map((c) => c.x + c.w)) : o.left + o.cardW;
  const W = Math.max(560, right + o.pad);
  const H = Math.max(220, o.top + Math.max((lines || []).length, 1) * o.rowGap + o.pad);
  const h = Math.max(0, Number(have) || 0);
  // frontier：第 h 与第 h+1 锚定章列的分界（列间隙居中）；h=0 → 首列左缘前
  const frontierX = o.left + h * o.colW - Math.round((o.colW - o.cardW) / 2);
  return { W, H, cards, lanes, frontierX, maxAnchor, left: o.left, top: o.top, colW: o.colW, cardW: o.cardW, cardH: o.cardH, rowGap: o.rowGap, pad: o.pad };
}
// END-CHG023-LOGIC

function applyEmTableOpen() {
  const sp = $('em-split');
  const btn = $('em-table-toggle');
  if (sp) {
    sp.classList.toggle('table-collapsed', !nvEmTableOpen);
    sp.style.setProperty('--tl-graph-pct', emSplitPct.toFixed(1) + '%');
  }
  if (btn) {
    btn.textContent = nvEmTableOpen ? '›' : '‹';
    const tip = nvEmTableOpen ? '收起表格' : '展开表格';
    btn.title = tip;
    btn.setAttribute('aria-label', tip);
  }
}

function applyEmZoom() {
  const svg = document.querySelector('#em-graph svg');
  const stage = $('em-graph-stage');
  if (!svg || !stage) return;
  const w = Number(svg.dataset.w || 800), h = Number(svg.dataset.h || 300);
  const z = Math.max(0.5, Math.min(2, nvEmZoom || 1));
  svg.setAttribute('width', String(Math.round(w * z)));
  svg.setAttribute('height', String(Math.round(h * z)));
  svg.style.maxWidth = 'none';
  stage.style.width = Math.round(w * z) + 'px';
  stage.style.height = Math.round(h * z) + 'px';
  // CHG-032 REQ-002：名栏随缩放同步行距与栏宽（SVG 视觉缩放后 gutter 宽＝left×z）
  const rail = stage.querySelector('.em-lane-rail');
  if (rail) {
    rail.style.width = Math.round(Number(stage.dataset.gutter || 0) * z) + 'px';
    // QCK-316：名栏槽遮罩随缩放同步全高（与 stage height 同口径 svg.dataset.h×z）
    const mask = rail.querySelector('.em-rail-mask');
    if (mask) mask.style.height = Math.round(h * z) + 'px';
    // QCK-319 D：表头格与整泳道人名格随缩放同步几何（框线宽按 z 取整，与 SVG stroke 缩放同口径）
    const head = rail.querySelector('.em-rail-head');
    if (head) {
      head.style.height = Math.round(27 * z) + 'px';
      head.style.borderBottomWidth = Math.max(1, Math.round(2 * z)) + 'px';
      head.style.paddingBottom = Math.round(5 * z) + 'px';
    }
    rail.querySelectorAll('.em-lane-name').forEach((el) => {
      el.style.top = Math.round(Number(el.dataset.top || 0) * z) + 'px';
      el.style.height = Math.round(Number(el.dataset.rowh || 0) * z) + 'px';
      el.style.width = Math.round(Number(stage.dataset.gutter || 0) * z) + 'px';
      el.style.borderBottomWidth = Math.max(1, Math.round(1 * z)) + 'px';
      el.style.paddingBottom = Math.round(14 * z) + 'px';
    });
  }
}

// CHG-032 REQ-001：SVG 文字溢出实测裁剪——getComputedTextLength 超宽时逐字裁＋「…」。
// host＝可选的 .svg-fit 子元素（固定前缀/锁标留在父级，只裁可变内容段）；测量不可用（无 DOM/降级）原样保留不报错。
function fitSvgText(textEl, maxW) {
  if (!textEl || typeof textEl.getComputedTextLength !== 'function') return;
  try {
    if (textEl.getComputedTextLength() <= maxW) return;
  } catch (e) { return; }
  const host = (textEl.querySelector && textEl.querySelector('.svg-fit')) || textEl;
  const chars = [...String(host.textContent || '')];
  for (let n = chars.length - 1; n >= 0; n--) {
    host.textContent = chars.slice(0, n).join('') + (n > 0 ? '…' : '');
    let fits = true;
    try { fits = textEl.getComputedTextLength() <= maxW; } catch (e) { return; }
    if (fits) return;
  }
}

// QCK-331：主角系名字集（nrole 主角系或 kinds 词表兜底）；感情线 pair 命中任一＝主角线。
function emLeadNameSet(cast) {
  const set = new Set();
  ((cast && cast.people) || []).forEach((p) => {
    const nr = nroleNorm(p.nrole);
    const hay = String(p.kinds || '') + String(p.name || '');
    if (NROLE_LEAD_WORDS.includes(nr) || PW_LEAD_WORDS.some((w) => hay.includes(w))) {
      emNameSet(p).forEach((x) => set.add(x));
    }
  });
  return set;
}
function emLineLeadSet() {
  if (mapCastFor(curBook)) return emLeadNameSet(mapCastFor(curBook));
  if (castPeople.length) {
    return emLeadNameSet({
      people: castPeople.map((p) => ({ name: p.name, aliases: splitList(p.aliases), kinds: p.kinds, nrole: p.nrole })),
    });
  }
  return new Set();
}
function emIsLeadLine(line, set) {
  if (!line || !set || !set.size) return false;
  return [...(line.pair || []), String(line.label || '')].some((x) => set.has(String(x || '').trim()));
}

function renderEmotionGraph(derived, have, flat) {
  const box = $('em-graph');
  if (!box) return;
  if (!flat || !flat.length) {
    box.innerHTML = '<p class="muted small">还没有情感线节点。点「提取/重建情感线…」按章节计划生成全书地图——开书即全节点，写到哪点亮哪，后续锁定。</p>';
    return;
  }
  const L = emLayout(derived, have);
  const trunc = (s, n) => ([...String(s || '')].length > n ? [...String(s || '')].slice(0, n - 1).join('') + '…' : String(s || ''));
  let svg = `<svg id="em-svg" data-w="${L.W}" data-h="${L.H}" width="${L.W}" height="${L.H}" viewBox="0 0 ${L.W} ${L.H}" xmlns="http://www.w3.org/2000/svg">`;
  const axisEnd = Math.max(L.left + Math.max(L.maxAnchor - 1, 0) * L.colW + L.cardW + 18, 200);
  svg += `<line x1="${L.left}" y1="26" x2="${axisEnd}" y2="26" class="em-axis"/>`;
  for (let i = 1; i <= L.maxAnchor; i++) {
    const cx = L.left + (i - 1) * L.colW;
    svg += `<text x="${cx + L.cardW / 2}" y="20" text-anchor="middle" class="em-tick">第${i}章</text>`;
  }
  // CHG-032 REQ-002：泳道名移入 HTML sticky 名栏（横滚钉住），SVG 只留行隔离分隔线
  const laneNames = derived.map((l, li) => ({ top: L.top + li * L.rowGap, label: l.label || (l.pair || []).join('×') }));
  derived.forEach((l, li) => {
    const y = L.top + li * L.rowGap;
    svg += `<line class="em-rowsep" x1="${L.left}" y1="${y + L.rowGap - 14}" x2="${L.W - 10}" y2="${y + L.rowGap - 14}"/>`;
    const cs = L.cards.filter((c) => c.li === li).slice().sort((a, b) => a.x - b.x);
    for (let k = 0; k < cs.length - 1; k++) {
      const a = cs[k], b = cs[k + 1];
      const x1 = a.x + a.w, x2 = b.x;
      if (x2 <= x1) continue; // QCK-320：重叠卡零长段跳过
      const litPair = (a.lit || a.current) && (b.lit || b.current);
      svg += `<line x1="${x1}" y1="${y + L.cardH / 2}" x2="${x2}" y2="${y + L.cardH / 2}" class="${litPair ? 'em-litline' : 'em-axis'}"${litPair ? '' : ' opacity="0.6"'}/>`;
    }
  });
  svg += `<line x1="${L.frontierX}" y1="30" x2="${L.frontierX}" y2="${L.H - L.pad / 2}" class="em-frontier"/>`;
  svg += `<text x="${L.frontierX + 5}" y="42" class="em-frontier-label">${have > 0 ? '已写·第' + have + '章' : '未开写'}</text>`;
  const emLeadSet = emLineLeadSet();
  flat.forEach((r, fi) => {
    const c = L.cards.find((k) => k.li === r.li && k.si === r.si) || { x: L.left, y: L.top, w: L.cardW, h: L.cardH };
    const cls = c.locked ? 'locked' : (c.current ? 'current' : 'lit');
    const isLead = emIsLeadLine(r.line, emLeadSet);
    const tip = `#${r.seq} ${r.line.label || (r.line.pair || []).join('×')}｜第${r.stage.anchor || 0}章｜${r.stage.title || ''}｜${r.stage.from || ''}→${r.stage.to || ''}${r.stage.note ? '｜' + r.stage.note : ''}｜${c.locked ? '锁定' : (c.current ? '当前' : '已点亮')}`;
    svg += `<g class="em-card ${cls}${isLead ? ' em-lead' : ''}" data-emi="${fi}" data-emid="${esc(String(r.line.id || ''))}" data-emseq="${r.seq}"><title>${esc(tip)}</title>`;
    svg += `<rect x="${c.x}" y="${c.y}" width="${c.w}" height="${c.h}" rx="8"/>`;
    svg += `<text x="${c.x + 10}" y="${c.y + 17}" class="em-card-head">${esc(trunc(r.stage.title || '（未命名阶段）', 12))}</text>`;
    svg += `<text x="${c.x + c.w - 10}" y="${c.y + 17}" text-anchor="end" class="em-card-seq">#${r.seq}</text>`;
    svg += `<text x="${c.x + 10}" y="${c.y + 35}" class="em-card-sub"><tspan class="svg-fit">第${r.stage.anchor || 0}章</tspan>${c.locked ? '<tspan class="em-lock"> 🔒</tspan>' : ''}${isLead ? '<tspan class="em-lead-badge"> ★主角线</tspan>' : ''}</text>`;
    svg += `<text x="${c.x + 10}" y="${c.y + 52}" class="em-card-flow">${esc(trunc(`${r.stage.from || '—'}→${r.stage.to || '—'}`, 16))}</text>`;
    svg += '</g>';
  });
  svg += '</svg>';
  const rail = laneNames.map((n) => `<div class="em-lane-name" data-top="${n.top}" data-rowh="${L.rowGap - 14}" style="top:${n.top}px;height:${L.rowGap - 14}px;width:${L.left}px" title="${esc(n.label)}">${esc(n.label)}</div>`).join('');
  box.innerHTML = `<div class="em-graph-stage" id="em-graph-stage" data-gutter="${L.left}" style="width:${L.W}px;height:${L.H}px"><div class="em-lane-rail" style="width:${L.left}px;height:0"><div class="em-rail-mask" style="height:${L.H}px"></div><div class="em-rail-head">人物</div>${rail}</div>${svg}</div>`;
  applyEmZoom();
  // CHG-032 REQ-001：卡片文字实测裁剪（固定字数截断只是预滤，这里按像素收口）
  box.querySelectorAll('.em-card-head,.em-card-flow,.em-card-sub').forEach((el) => fitSvgText(el, L.cardW - 20));
  box.querySelectorAll('.em-card').forEach((g) => {
    g.addEventListener('dblclick', (ev) => {
      ev.stopPropagation();
      openEmotionRowEditor(Number(g.dataset.emi));
    });
  });
}

function collectEmotionRows() {
  const rows = [...document.querySelectorAll('#em-table tbody tr[data-emi]')];
  const edits = rows.map((tr) => {
    const val = (k) => ((tr.querySelector(`[data-emf="${k}"]`) || {}).value || '').trim();
    const num = (k, d) => { const n = parseInt(val(k), 10); return Number.isFinite(n) ? n : d; };
    return {
      li: Number(tr.dataset.emli || 0), si: Number(tr.dataset.emsi || 0),
      pair: emSplitPair(val('pair')), label: val('label'),
      anchor: Math.max(0, num('anchor', 0)),
      title: val('title'), from: val('from'), to: val('to'), note: val('note'),
    };
  });
  const base = emDeriveStages((nvEmotion && nvEmotion.lines) || [], Number((nvEmotion && nvEmotion.have) || 0));
  return emApplyRowEdits(base, edits);
}

function openEmotionRowEditor(idx) {
  if (!nvEmotion) return;
  nvEmotion.lines = collectEmotionRows();
  const derived = emDeriveStages(nvEmotion.lines, Number(nvEmotion.have || 0));
  const flat = emFlatRows(derived, emSeqAssign(derived));
  const r = flat[Number(idx)];
  if (!r) return;
  const l = nvEmotion.lines[r.li] || {};
  const s = (l.stages || [])[r.si];
  if (!s) return;
  const stTxt = s.locked ? '锁定（写到第' + Number(s.anchor || 0) + '章点亮）' : (s.current ? '当前阶段（已点亮）' : '已点亮');
  formBox('情感线节点 · 查看/编辑整行', [
    { key: 'pair', label: '配对（恰好 2 人，顿号分隔）', value: (l.pair || []).join('、') },
    { key: 'label', label: '情感线名（留空自动「甲×乙」）', value: l.label || '' },
    { key: 'anchor', label: '锚定章号（写到该章即点亮）', type: 'number', value: Number(s.anchor || 0) },
    { key: 'title', label: '阶段标题', value: s.title || '' },
    { key: 'from', label: '起点状态', value: s.from || '' },
    { key: 'to', label: '终点状态', value: s.to || '' },
    { key: 'note', label: '备注', type: 'textarea', rows: 3, value: s.note || '' },
    { key: 'state', label: '状态（只读派生）', value: stTxt },
  ]).then((f) => {
    if (!f) return;
    const pair = emSplitPair(f.pair);
    if (pair.length !== 2) return toast('配对线必须恰好 2 人（多人纠葛拆成多条配对线）', false);
    l.pair = pair;
    l.label = String(f.label || '').trim();
    s.anchor = Math.max(0, parseInt(f.anchor, 10) || 0);
    s.title = String(f.title || '').trim();
    s.from = String(f.from || '').trim();
    s.to = String(f.to || '').trim();
    s.note = String(f.note || '').trim();
    delete s.seq; delete s.lit; delete s.locked; delete s.current;
    nvEmotionDirty = true;
    renderEmotionTab();
  });
}

function renderEmotionTable(flat) {
  const tb = $('em-table') && $('em-table').querySelector('tbody');
  if (!tb) return;
  const emLeadSetT = emLineLeadSet();
  tb.innerHTML = flat.length
    ? flat.map((r, i) => {
        const s = r.stage, l = r.line;
        const pairTxt = (l.pair || []).join('、');
        const state = s.current
          ? '<span class="em-state current">当前</span>'
          : (s.lit ? '<span class="em-state lit">已点亮</span>' : '<span class="em-state locked">🔒 锁定</span>');
        const isLeadRow = emIsLeadLine(l, emLeadSetT);
        return `<tr data-emi="${i}" data-emli="${r.li}" data-emsi="${r.si}"${isLeadRow ? ' class="em-lead-row"' : ''}>
          <td class="em-seq" title="与左侧情感线卡片序号对应">#${r.seq}</td>
          <td><input data-emf="pair" value="${esc(pairTxt)}" title="${esc(pairTxt)}（${esc(l.label || (l.pair || []).join('×'))}）">${isLeadRow ? '<span class="nr-badge lead-badge">主角线</span>' : ''}</td>
          <td><input data-emf="title" value="${esc(s.title || '')}" title="${esc(s.title || '')}"></td>
          <td><input data-emf="anchor" type="number" min="0" value="${Number(s.anchor || 0)}" title="第${Number(s.anchor || 0)}章点亮"></td>
          <td><input data-emf="from" value="${esc(s.from || '')}" title="${esc(s.from || '')}"></td>
          <td><input data-emf="to" value="${esc(s.to || '')}" title="${esc(s.to || '')}"></td>
          <td class="ctr">${state}</td>
          <td><input data-emf="note" value="${esc(s.note || '')}" title="${esc(s.note || '')}"></td>
          <td><div class="em-rowbtns"><button type="button" class="ibtn ibtn-sm" data-emrow="${i}" data-tip="展开查看/编辑整行\n\n展开这一行阶段查看/编辑全部字段" title="展开查看/编辑整行" aria-label="展开查看/编辑整行">${ICONS.view}</button><button type="button" class="ibtn ibtn-sm ibtn-danger" data-emdel="${i}" data-emli="${r.li}" data-emsi="${r.si}" data-tip="删除节点\n\n删除该阶段节点并立即保存，旧版情感线自动备份到回收站、不删文件" title="删除节点" aria-label="删除节点">${ICONS.del}</button></div></td>
        </tr>`;
      }).join('')
    : '<tr><td colspan="9" class="empty">还没有情感线节点：点「提取/重建情感线…」按章节计划生成全书地图，写到哪里点亮哪里，后续锁定。</td></tr>';
  tb.querySelectorAll('input[data-emf]').forEach((el) => {
    el.addEventListener('input', () => { nvEmotionDirty = true; });
    el.addEventListener('change', () => { nvEmotionDirty = true; });
  });
  tb.querySelectorAll('[data-emdel]').forEach((btn) => {
    btn.addEventListener('click', async () => {
      const lines = collectEmotionRows();
      const li = Number(btn.dataset.emli), si = Number(btn.dataset.emsi);
      if (!lines[li] || !(lines[li].stages || [])[si]) return;
      if (!(await confirmBox('删除情感线节点', '删除该阶段节点并立即保存（保存时旧版情感线自动备份到回收站，不删文件）。继续？'))) return;
      lines[li].stages.splice(si, 1);
      nvEmotion.lines = lines.filter((l) => (l.stages || []).length);
      nvEmotionDirty = true;
      await saveEmotionTab(); // 删＝移除 stage＋保存（后端 emotion_save 自动备份旧文件到回收站，不 rm）
    });
  });
  tb.querySelectorAll('[data-emrow]').forEach((btn) => {
    btn.addEventListener('click', (ev) => {
      ev.stopPropagation();
      openEmotionRowEditor(Number(btn.dataset.emrow));
    });
  });
  tb.querySelectorAll('tr[data-emi]').forEach((tr) => {
    tr.addEventListener('dblclick', (ev) => {
      if (ev.target.closest('button,input')) return;
      openEmotionRowEditor(Number(tr.dataset.emi));
    });
  });
}

function renderEmotionTab() {
  if (!nvEmotion) nvEmotion = { version: 1, have: 0, frontier: 0, lines: [] };
  const have = Number(nvEmotion.have || 0);
  // CHG-032 REQ-005：配对线按成员最优 rank 重排（表格/图卡/序号同序；cast 未到位＝原序零回归）。
  // 成稿句「emLayout 入口重排 lines」上提到本入口，避免 flat 的 li 索引与泳道错位。
  const derived = emSortLines(emDeriveStages(nvEmotion.lines || [], have), mapCastFor(curBook));
  const seqMap = emSeqAssign(derived);
  derived.forEach((l, li) => (l.stages || []).forEach((s, si) => { s.seq = seqMap.get(li + ':' + si); }));
  const flat = emFlatRows(derived, seqMap);
  const lit = flat.filter((r) => r.stage.lit).length;
  if ($('em-note')) $('em-note').textContent = `配对线 ${derived.length} 条 · 节点 ${flat.length} 个 · 已写到第 ${have} 章（点亮 ${lit}）· 写到哪点亮哪，锁定后续`;
  renderEmotionTable(flat);
  renderEmotionGraph(derived, have, flat);
  applyEmTableOpen();
  setTimeout(ensureTableResize, 0);
  if (!mapCastFor(curBook)) { const bk = curBook; ensureMapCast().then(() => { if (curBook === bk) renderEmotionTab(); }); } // CHG-032：cast 缓存到位后按优先级重渲一次
}

async function saveEmotionTab() {
  if (!curBook) return false;
  nvEmotion = nvEmotion || { version: 1, have: 0, frontier: 0, lines: [] };
  nvEmotion.lines = collectEmotionRows();
  // 只回传可编辑结构（pair/label/stages 的 id/anchor/title/from/to/note）；seq/lit/locked/current 后端重编重派生
  const r = await call('novel_sync', { op: 'emotion_save', name: curBook, emotion: { lines: nvEmotion.lines } });
  toast(r.msg, r.ok);
  if (!r.ok) return false;
  nvEmotionDirty = false;
  const d = await call('novel_detail', { name: curBook });
  nvDetail = d;
  nvEmotion = d.emotion || { version: 1, have: 0, frontier: 0, lines: [] };
  renderEmotionTab();
  return true;
}

async function onNvEmotionAct(act) {
  if (!curBook) return;
  if (nvArchived && act !== 'refresh') return toast('《' + curBook + '》已归档收官，先回档再改情感线', false);
  if (act === 'save') { await saveEmotionTab(); return; }
  if (act === 'refresh') { nvEmotionDirty = false; await loadNovelDetail(); return; }
  if (act === 'extract') {
    if (nvEmotionDirty && !(await saveEmotionTab())) return;
    if (!(await confirmBox('提取/重建情感线', '按章节计划让模型整理全书配对线情感地图（强制重跑，覆盖现有情感线；旧文件先备份到回收站）。会调用模型较久，继续？'))) return;
    await startNovelJob('emotion_extract', { ...nvSrv(), force: true });
  }
}

(function initEmotionGraphPan() {
  const tbtn = $('em-table-toggle');
  if (tbtn) {
    let suppressToggle = false;
    tbtn.addEventListener('mousedown', (ev) => {
      if (!nvEmTableOpen) return;
      const sp = $('em-split');
      if (!sp) return;
      ev.preventDefault();
      const gp = sp.querySelector('.tl-graph-pane');
      if (!gp) return;
      const total = Math.max(400, sp.getBoundingClientRect().width - tbtn.offsetWidth - 12);
      const startX = ev.clientX;
      const startW = gp.getBoundingClientRect().width;
      let moved = false;
      tbtn.classList.add('dragging');
      const move = (e) => {
        const dx = e.clientX - startX;
        if (Math.abs(dx) > 2) moved = true;
        const w = Math.max(180, Math.min(total - 180, startW + dx));
        emSplitPct = Math.max(20, Math.min(80, (w / total) * 100));
        sp.style.setProperty('--tl-graph-pct', emSplitPct.toFixed(1) + '%');
      };
      const up = () => {
        document.removeEventListener('mousemove', move);
        document.removeEventListener('mouseup', up);
        tbtn.classList.remove('dragging');
        if (moved) {
          suppressToggle = true;
          try { localStorage.setItem('sb_em_split_pct', emSplitPct.toFixed(1)); } catch (e) {}
          setTimeout(() => { suppressToggle = false; }, 0);
        }
      };
      document.addEventListener('mousemove', move);
      document.addEventListener('mouseup', up);
    });
    tbtn.addEventListener('click', () => {
      if (suppressToggle) return;
      nvEmTableOpen = !nvEmTableOpen;
      try { localStorage.setItem('sb_em_table_open', nvEmTableOpen ? '1' : '0'); } catch (e) {}
      applyEmTableOpen();
    });
  }
  const box = $('em-graph');
  if (!box) return;
  let drag = false, sx = 0, sy = 0, sl = 0, st = 0;
  box.addEventListener('mousedown', (ev) => {
    if (ev.button !== 0 || ev.target.closest('.em-card')) return;
    drag = true; sx = ev.clientX; sy = ev.clientY; sl = box.scrollLeft; st = box.scrollTop;
    box.classList.add('dragging');
  });
  window.addEventListener('mouseup', () => { if (drag) { drag = false; box.classList.remove('dragging'); } });
  window.addEventListener('mousemove', (ev) => {
    if (!drag) return;
    box.scrollLeft = sl - (ev.clientX - sx);
    box.scrollTop = st - (ev.clientY - sy);
  });
  box.addEventListener('wheel', (ev) => {
    if (ev.ctrlKey) {
      ev.preventDefault();
      nvEmZoom = Math.max(0.5, Math.min(2, (nvEmZoom || 1) * (ev.deltaY < 0 ? 1.1 : 0.9)));
      applyEmZoom();
      return;
    }
    // CHG-032 REQ-003：滚轮按溢出双向（仅横溢出保持 deltaY→左右；纵向也溢出则 deltaY 上下、Shift 左右、deltaX 左右）
    const d = wheelScroll(ev, box.scrollWidth > box.clientWidth + 1, box.scrollHeight > box.clientHeight + 1);
    if (!d.dx && !d.dy) return;
    ev.preventDefault();
    box.scrollLeft += d.dx;
    box.scrollTop += d.dy;
  }, { passive: false });
})();


// ---------- 实力体系标签页（CHG-024） ----------

// BEGIN-CHG024-LOGIC —— CHG-024 实力体系纯逻辑（不碰 DOM），供 app/tests/chg024-power-system.test.mjs 提取脱敏单测。
// 与后端 n23 同规则：lit ⟺ anchor<=have；locked ⟺ !lit；current＝该实体该 dim anchor<=have 的最后一条变化（读取时派生，不落盘）。
// 全局 seq：changes 按 (anchor, 原序) 稳定编号 1..N（镜像 power_normalize），图卡 #seq ↔ 表格「序号」列对得上。
const PW_KNOWN_TYPES = ['人物', '底蕴', '关系', '物品', '持有者'];

function pwIsDual(v) {
  if (v === true) return true;
  if (typeof v === 'number') return v !== 0;
  if (typeof v === 'string') { const t = v.trim().toLowerCase(); return t === 'true' || t === '是' || t === '1' || t === 'yes' || t === 'y'; }
  return false;
}

function pwDimName(dims, dim) {
  const key = String(dim || '');
  const d = (dims || []).find((x) => String(x.id || '') === key) || (dims || []).find((x) => String(x.name || '') === key);
  return d ? (d.name || d.id || '') : key;
}

function pwDeriveChanges(changes, have) {
  const h = Math.max(0, Number(have) || 0);
  const sorted = [...(changes || [])].sort((a, b) => (Number(a.anchor || 0) - Number(b.anchor || 0))); // JS sort 稳定：同 anchor 保原序
  const lastLit = new Map(); // entity:dim → 最后 lit 下标（同 anchor 取后者，镜像后端逐条覆盖）
  sorted.forEach((c, i) => {
    if (Number(c.anchor || 0) <= h) lastLit.set(String(c.entity || '') + ':' + String(c.dim || ''), i);
  });
  return sorted.map((c, i) => {
    const lit = Number(c.anchor || 0) <= h;
    return Object.assign({}, c, {
      lit, locked: !lit,
      current: lit && lastLit.get(String(c.entity || '') + ':' + String(c.dim || '')) === i,
    });
  });
}

function pwSeqAssign(changes) {
  const idx = (changes || []).map((c, i) => ({ i, anchor: Number(c.anchor || 0) }));
  idx.sort((a, b) => a.anchor - b.anchor || a.i - b.i);
  const seq = new Map();
  idx.forEach((f, i) => seq.set(f.i, i + 1));
  return seq;
}

// edits：[{ci,anchor,dim,direction,magnitude,reason,expr}] → 新 changes（只回传可编辑字段；id/entity/entity_kind/source 原样透传，seq/lit/locked/current 派生剔除——后端重编重派生）。
function pwApplyChangeEdits(baseChanges, edits) {
  const out = (baseChanges || []).map((c) => ({
    id: c.id || '', anchor: Math.max(0, Number(c.anchor || 0)),
    entity: c.entity || '', entity_kind: c.entity_kind === 'faction' ? 'faction' : 'char',
    dim: c.dim || '', direction: c.direction || '', magnitude: c.magnitude || '',
    reason: c.reason || '', expr: c.expr || '',
    source: c.source === 'plan' ? 'plan' : 'extract',
  }));
  (edits || []).forEach((ed) => {
    const c = out[ed.ci];
    if (!c) return;
    if (ed.anchor !== undefined) c.anchor = Math.max(0, Number(ed.anchor) || 0);
    if (ed.dim !== undefined && String(ed.dim) !== '') c.dim = String(ed.dim);
    if (ed.direction !== undefined && String(ed.direction) !== '') c.direction = String(ed.direction);
    if (ed.magnitude !== undefined) c.magnitude = String(ed.magnitude || '');
    if (ed.reason !== undefined) c.reason = String(ed.reason || '');
    if (ed.expr !== undefined) c.expr = String(ed.expr || '');
  });
  return out;
}

// 势力已揭示组合：一行一条「类型｜引用｜贡献｜证据」；类型越界或引用空的条目前端同规则丢弃（与后端 normalize 一致，不静默猜改）。
function pwKnownToText(known) {
  return (known || []).map((k) => [k.type || '', k.ref || '', k.contribution || '', k.evidence || ''].join('｜')).join('\n');
}
function pwKnownFromText(txt) {
  return String(txt || '').split('\n').map((x) => x.trim()).filter(Boolean).map((x) => {
    const p = x.split('｜');
    const type = (p[0] || '').trim();
    return { type: PW_KNOWN_TYPES.includes(type) ? type : '', ref: (p[1] || '').trim(), contribution: (p[2] || '').trim(), evidence: (p[3] || '').trim() };
  }).filter((k) => k.type && k.ref);
}

function pwUnrevealedLabel(u) {
  if (!u || !u.exists) return '未标注';
  const bits = ['存在'];
  if (u.confidence) bits.push('推断程度：' + u.confidence);
  if (u.note) bits.push(u.note);
  return bits.join(' · ');
}

// 图布局：x＝锚定章号横轴（列 i 起于 left+(i-1)*colW），y＝实体泳道（人物/势力按首次出现序）；画布按内容自适应含 pad（不裁剪）。
function pwLayout(changes, have, opts, cast) {
  const o = Object.assign({ left: 170, top: 48, colW: 168, cardW: 148, cardH: 64, rowGap: 92, pad: 40 }, opts || {});
  const list = changes || [];
  let entities = [];
  list.forEach((c) => {
    const key = String(c.entity || '');
    if (!entities.some((e) => e.name === key)) entities.push({ name: key, kind: c.entity_kind === 'faction' ? 'faction' : 'char' });
  });
  entities = (typeof pwSortEntities === 'function') ? pwSortEntities(entities, cast) : entities; // CHG-032 REQ-005：泳道按给定优先级重排；无 cast＝原序零回归（脱块提取时守卫兜底）
  const cards = [];
  const lanes = [];
  let maxAnchor = 1;
  list.forEach((c) => { maxAnchor = Math.max(maxAnchor, Number(c.anchor || 0)); });
  entities.forEach((en, ei) => {
    const y = o.top + ei * o.rowGap;
    lanes.push({ ei, y, name: en.name, kind: en.kind });
    const seen = {};
    list.forEach((c, ci) => {
      if (String(c.entity || '') !== en.name) return;
      const anchor = Math.max(0, Number(c.anchor || 0));
      const dup = seen[anchor] || 0;
      seen[anchor] = dup + 1;
      const x = o.left + Math.max(0, anchor - 1) * o.colW + dup * Math.round(o.cardW * 0.4);
      cards.push({
        x, y, w: o.cardW, h: o.cardH, ei, ci, anchor, seq: Number(c.seq || 0),
        dim: String(c.dim || ''), direction: c.direction || '', magnitude: c.magnitude || '', reason: c.reason || '',
        lit: !!c.lit, locked: !!c.locked, current: !!c.current,
      });
    });
  });
  const right = cards.length ? Math.max.apply(null, cards.map((c) => c.x + c.w)) : o.left + o.cardW;
  const W = Math.max(560, right + o.pad);
  const H = Math.max(220, o.top + Math.max(entities.length, 1) * o.rowGap + o.pad);
  const h = Math.max(0, Number(have) || 0);
  // frontier：第 h 与第 h+1 锚定章列的分界（列间隙居中）；h=0 → 首列左缘前
  const frontierX = o.left + h * o.colW - Math.round((o.colW - o.cardW) / 2);
  return { W, H, cards, lanes, frontierX, maxAnchor, left: o.left, top: o.top, colW: o.colW, cardW: o.cardW, cardH: o.cardH, rowGap: o.rowGap, pad: o.pad };
}
// END-CHG024-LOGIC

// BEGIN-CHG032-LOGIC —— CHG-032 地图增强纯逻辑（不碰 DOM），供 app/tests/chg032-map-enhance.test.mjs 提取脱敏单测。
// wheelScroll：滚轮按溢出双向（REQ-003）。仅横向溢出→deltaY 左右（保持旧行为）；
// 纵向也溢出→deltaY 上下、Shift+deltaY 左右、原生 deltaX 左右；ctrl 缩放由调用方先行拦截。
function wheelScroll(ev, overX, overY) {
  const dy = Number(ev && ev.deltaY) || 0;
  const dx = Number(ev && ev.deltaX) || 0;
  let ux = 0, uy = 0;
  if (ev && ev.shiftKey) { ux = dx || dy; }
  else if (!overY) { ux = dx || dy; }
  else { uy = dy; ux = dx; }
  if (ux && !overX) ux = 0;
  if (uy && !overY) uy = 0;
  return { dx: ux, dy: uy };
}
// A5 排序词表（机械规则复用现成口径）：配偶正则镜像 app.js 关系图 isSpouseEdge（:7444）；
// 子女词按「儿女/儿子/女儿 包含」＋「整词 子/女」＋「X之子/X之女」判定（成稿词表 子/女 取词级，避免 弟子/宫女 误组）。
const PW_LEAD_WORDS = ['主角', '男主', '女主', '领衔'];
// QCK-331（QCK-332 扩九词）：叙事角色口径（本块自含，避免与 CHG013 块重名 const 冲突）
const MR_NROLE = ['男主', '女主', '主角', '重要配角', '配角', '重要反派', '反派', '灰度', '路人'];
const MR_NROLE_LEAD = ['男主', '女主', '主角'];
function mrNrole(p) {
  const v = String((p && p.nrole) || '').trim();
  return MR_NROLE.includes(v) ? v : '';
}
const EM_SPOUSE_RE = /夫妻|妻子|丈夫|老婆|老公|夫人|相公|妾|妻/;
const EM_SPOUSE_EX = /儿媳|女婿/;
const EM_CHILD_RE = /儿女|儿子|女儿/;
const EM_CLOSE_RE = /红颜|知己|恋人/;
const EM_FRIEND_RE = /朋友|挚友|兄弟|姐妹/;
function emNameSet(p) {
  const s = new Set();
  if (!p) return s;
  if (p.name) s.add(String(p.name));
  (p.aliases || []).forEach((x) => { const t = String(x || '').trim(); if (t) s.add(t); });
  return s;
}
function emLeadOf(cast) {
  const ppl = (cast && cast.people) || [];
  // QCK-331：nrole 主角系优先（男主＞女主＞主角词表序），没有才退回 kinds 词表/第一人
  for (const w of MR_NROLE_LEAD) {
    const hit = ppl.find((p) => mrNrole(p) === w);
    if (hit) return hit;
  }
  const hit = ppl.find((p) => {
    const hay = String(p.kinds || '') + String(p.name || '');
    return PW_LEAD_WORDS.some((w) => hay.includes(w));
  });
  return hit || ppl[0] || null;
}
// rankPerson（QCK-331 口径，QCK-332 扩档）：1 主角系（nrole 或 kinds 词表）；2 主角配偶/子女/红颜知己恋人；
// 3 重要反派/反派/灰度（nrole）；4 朋友/配角；5 其他/路人/自定义词。
function rankPerson(name, cast) {
  const ppl = (cast && cast.people) || [];
  if (!ppl.length) return 5;
  const lead = emLeadOf(cast);
  const leadNames = emNameSet(lead);
  const std = String(name || '').trim();
  const p = ppl.find((x) => emNameSet(x).has(std));
  if (p) {
    // QCK-331：主角系判定看本人字段（nrole 主角系或 kinds/name 词表命中），多人共主都算 rank1
    const nr = mrNrole(p);
    const hay = String(p.kinds || '') + String(p.name || '');
    if (MR_NROLE_LEAD.includes(nr) || PW_LEAD_WORDS.some((w) => hay.includes(w))) return 1;
  }
  if (p && leadNames.has(p.name)) return 1;
  if (!p) return 5;
  const mine = emNameSet(p);
  const kinds = String(p.kinds || '');
  const rels = [];
  ((cast && cast.edges) || []).forEach((e) => {
    const a = String(e.a || '').trim(), b = String(e.b || '').trim();
    const leadSide = leadNames.has(a) ? 'lead' : (leadNames.has(b) ? 'lead' : '');
    const mySide = mine.has(a) ? 'me' : (mine.has(b) ? 'me' : '');
    if (leadSide && mySide && leadSide !== mySide) rels.push(String(e.rel || ''));
  });
  const hay = rels.join('｜') + '｜' + kinds;
  if (EM_SPOUSE_RE.test(hay) && !EM_SPOUSE_EX.test(rels.join('｜'))) return 2;
  if (rels.some((t) => EM_CHILD_RE.test(t) || t.trim() === '子' || t.trim() === '女' || /之[子女]$/.test(t.trim()))) return 2;
  if (EM_CLOSE_RE.test(hay)) return 2;
  // QCK-332：nrole 三档——重要反派/反派/灰度＝3；自定义词（词表外）＝5；配角＝4；路人＝5
  const nr = mrNrole(p);
  const rawNr = String((p && p.nrole) || '').trim();
  if (nr === '重要反派' || nr === '反派' || nr === '灰度') return 3;
  if (rawNr && !nr) return 5;
  if (nr === '配角') return 4;
  if (nr === '路人') return 5;
  if (rels.some((t) => EM_FRIEND_RE.test(t) || t.trim() === '友')) return 4;
  return 5;
}
// factionOwnerRank：势力归属人物（affil 命中势力名）的最优人物组；无归属→4。
function factionOwnerRank(facName, cast) {
  const f = String(facName || '').trim();
  if (!f || !cast) return 4;
  let best = 9;
  ((cast.people) || []).forEach((p) => {
    const aff = (p.affil || []).some((x) => String(x || '').trim() === f);
    if (!aff) {
      // 别称归属也算（机械成员判定，不猜语义）
      const fnames = new Set([f]);
      ((cast.factions) || []).forEach((x) => { if (emNameSet(x).has(f)) emNameSet(x).forEach((n) => fnames.add(n)); });
      const hit = (p.affil || []).some((x) => fnames.has(String(x || '').trim()));
      if (!hit) return;
    }
    best = Math.min(best, rankPerson(p.name, cast));
  });
  return best > 5 ? 5 : best;
}
// pwSortEntities（QCK-331）：主角1＞主角势力2＞妻子红颜儿女3＞其势力4＞重要反派5＞反派势力6＞主角朋友7＞朋友势力8＞其他9＞无主势力10；组内稳定原序。
function pwSortEntities(entities, cast) {
  if (!cast || !Array.isArray(entities)) return entities || [];
  const bucket = (e) => {
    if (e.kind === 'faction') {
      const r = factionOwnerRank(e.name, cast);
      return r === 1 ? 2 : (r === 2 ? 4 : (r === 3 ? 6 : (r === 4 ? 8 : 10)));
    }
    const r = rankPerson(e.name, cast);
    return r * 2 - 1;
  };
  return entities
    .map((e, i) => ({ e, i, b: bucket(e) }))
    .sort((x, y) => x.b - y.b || x.i - y.i)
    .map((x) => x.e);
}
// emSortLines：配对线按成员最优 rank 升序（势力成员经归属映射到人物组），同 rank 稳定原序。
function emSortLines(lines, cast) {
  if (!cast || !Array.isArray(lines)) return lines || [];
  const memberRank = (m) => {
    const std = String(m || '').trim();
    const isFac = ((cast.factions) || []).some((f) => emNameSet(f).has(std));
    if (isFac) return factionOwnerRank(std, cast);
    return rankPerson(std, cast);
  };
  return lines
    .map((l, i) => {
      const ms = [...(l.pair || [])];
      if (l.label) ms.push(l.label);
      const best = ms.length ? Math.min(...ms.map(memberRank)) : 9;
      return { l, i, b: best > 5 ? 5 : best };
    })
    .sort((x, y) => x.b - y.b || x.i - y.i)
    .map((x) => x.l);
}
// END-CHG032-LOGIC

// CHG-032 REQ-005：两图共用的 cast 只读缓存（经既有 cast_view RPC 取 people/edges/factions，
// 书键控；到位后重渲一次；取不到＝空表降级原序，排序零回归）。
let mapCast = null; // {book, people, edges, factions}
function mapCastFor(book) {
  return mapCast && book && mapCast.book === book ? mapCast : null;
}
async function ensureMapCast() {
  if (!curBook) { mapCast = null; return; }
  if (mapCast && mapCast.book === curBook) return;
  let cf = (nvDetail && nvDetail.meta && nvDetail.meta.name === curBook ? nvDetail.cast_file : '') || '';
  if (!cf) {
    const d = await call('novel_detail', { name: curBook });
    cf = (d && d.cast_file) || '';
  }
  const cache = { book: curBook, people: [], edges: [], factions: [] };
  if (cf) {
    const r = await call('cast_view', { file: cf }).catch(() => null);
    if (r && r.ok) {
      const c = r.cast || {};
      cache.people = (c.people || []).map((p) => ({
        name: p.name || '',
        aliases: (p.aliases || []).map((x) => String(x || '').trim()).filter(Boolean),
        kinds: (p.kinds && p.kinds.length ? p.kinds : p.kind ? [p.kind] : []).join('、'),
        affil: Array.isArray(p.affil) ? p.affil : [],
        nrole: nroleRaw(p.nrole),
      }));
      cache.edges = (c.edges || []).map((e) => ({ a: e.a || '', b: e.b || '', rel: e.rel || '' }));
      cache.factions = (r.factions || []).map((f) => ({
        name: f.name || '',
        aliases: (f.aliases || []).map((x) => String(x || '').trim()).filter(Boolean),
      }));
    }
  }
  if (curBook === cache.book) mapCast = cache;
}

function emptyPowerView() { return { version: 1, have: 0, frontier: 0, dimensions: [], chars: [], factions: [], changes: [] }; }

function applyPwTableOpen() {
  const sp = $('pw-split');
  const btn = $('pw-table-toggle');
  if (sp) {
    sp.classList.toggle('table-collapsed', !nvPwTableOpen);
    sp.style.setProperty('--tl-graph-pct', pwSplitPct.toFixed(1) + '%');
  }
  if (btn) {
    btn.textContent = nvPwTableOpen ? '›' : '‹';
    const tip = nvPwTableOpen ? '收起表格' : '展开表格';
    btn.title = tip;
    btn.setAttribute('aria-label', tip);
  }
}

function applyPwZoom() {
  const svg = document.querySelector('#pw-graph svg');
  const stage = $('pw-graph-stage');
  if (!svg || !stage) return;
  const w = Number(svg.dataset.w || 800), h = Number(svg.dataset.h || 300);
  const z = Math.max(0.5, Math.min(2, nvPwZoom || 1));
  svg.setAttribute('width', String(Math.round(w * z)));
  svg.setAttribute('height', String(Math.round(h * z)));
  svg.style.maxWidth = 'none';
  stage.style.width = Math.round(w * z) + 'px';
  stage.style.height = Math.round(h * z) + 'px';
  // CHG-032 REQ-002：名栏随缩放同步行距与栏宽（同情感线口径）
  const rail = stage.querySelector('.pw-lane-rail');
  if (rail) {
    rail.style.width = Math.round(Number(stage.dataset.gutter || 0) * z) + 'px';
    // QCK-316：名栏槽遮罩随缩放同步全高（与 stage height 同口径 svg.dataset.h×z）
    const mask = rail.querySelector('.pw-rail-mask');
    if (mask) mask.style.height = Math.round(h * z) + 'px';
    // QCK-319 D：表头格与整泳道人名格随缩放同步几何（框线宽按 z 取整，与 SVG stroke 缩放同口径）
    const head = rail.querySelector('.pw-rail-head');
    if (head) {
      head.style.height = Math.round(27 * z) + 'px';
      head.style.borderBottomWidth = Math.max(1, Math.round(2 * z)) + 'px';
      head.style.paddingBottom = Math.round(5 * z) + 'px';
    }
    rail.querySelectorAll('.pw-lane-name').forEach((el) => {
      el.style.top = Math.round(Number(el.dataset.top || 0) * z) + 'px';
      el.style.height = Math.round(Number(el.dataset.rowh || 0) * z) + 'px';
      el.style.width = Math.round(Number(stage.dataset.gutter || 0) * z) + 'px';
      el.style.borderBottomWidth = Math.max(1, Math.round(1 * z)) + 'px';
      el.style.paddingBottom = Math.round(14 * z) + 'px';
    });
  }
}

function renderPowerGraph(derived, have) {
  const box = $('pw-graph');
  if (!box) return;
  if (!derived || !derived.length) {
    box.innerHTML = '<p class="muted small">还没有实力变化节点。先点「提议/重建维度…」定义维度，再点「提取/重建实力…」按章节计划生成全书实力变化地图——写到哪点亮哪，后续锁定。</p>';
    return;
  }
  const dims = (nvPower && nvPower.dimensions) || [];
  const L = pwLayout(derived, have, undefined, mapCastFor(curBook));
  const trunc = (s, n) => ([...String(s || '')].length > n ? [...String(s || '')].slice(0, n - 1).join('') + '…' : String(s || ''));
  let svg = `<svg id="pw-svg" data-w="${L.W}" data-h="${L.H}" width="${L.W}" height="${L.H}" viewBox="0 0 ${L.W} ${L.H}" xmlns="http://www.w3.org/2000/svg">`;
  const axisEnd = Math.max(L.left + Math.max(L.maxAnchor - 1, 0) * L.colW + L.cardW + 18, 200);
  svg += `<line x1="${L.left}" y1="26" x2="${axisEnd}" y2="26" class="pw-axis"/>`;
  for (let i = 1; i <= L.maxAnchor; i++) {
    const cx = L.left + (i - 1) * L.colW;
    svg += `<text x="${cx + L.cardW / 2}" y="20" text-anchor="middle" class="pw-tick">第${i}章</text>`;
  }
  // CHG-032 REQ-002：泳道名移入 HTML sticky 名栏（横滚钉住），SVG 只留行隔离分隔线
  L.lanes.forEach((ln) => {
    const y = L.top + ln.ei * L.rowGap;
    svg += `<line class="pw-rowsep" x1="${L.left}" y1="${y + L.rowGap - 14}" x2="${L.W - 10}" y2="${y + L.rowGap - 14}"/>`;
    const cs = L.cards.filter((c) => c.ei === ln.ei).slice().sort((a, b) => a.x - b.x);
    for (let k = 0; k < cs.length - 1; k++) {
      const a = cs[k], b = cs[k + 1];
      const x1 = a.x + a.w, x2 = b.x;
      if (x2 <= x1) continue; // QCK-320：重叠卡零长段跳过
      const litPair = (a.lit || a.current) && (b.lit || b.current);
      svg += `<line x1="${x1}" y1="${y + L.cardH / 2}" x2="${x2}" y2="${y + L.cardH / 2}" class="${litPair ? 'pw-litline' : 'pw-axis'}"${litPair ? '' : ' opacity="0.6"'}/>`;
    }
  });
  svg += `<line x1="${L.frontierX}" y1="30" x2="${L.frontierX}" y2="${L.H - L.pad / 2}" class="pw-frontier"/>`;
  svg += `<text x="${L.frontierX + 5}" y="42" class="pw-frontier-label">${have > 0 ? '已写·第' + have + '章' : '未开写'}</text>`;
  L.cards.forEach((c) => {
    const r = derived[c.ci] || {};
    const cls = c.locked ? 'locked' : (c.current ? 'current' : 'lit');
    const dn = pwDimName(dims, c.dim);
    const tip = `#${c.seq} ${r.entity || ''}｜${c.direction || ''} ${c.magnitude || ''}｜${dn}｜第${c.anchor || 0}章${r.reason ? '｜' + r.reason : ''}${r.expr ? '｜表达：' + r.expr : ''}｜${c.locked ? '锁定' : (c.current ? '当前' : '已点亮')}`;
    svg += `<g class="pw-card ${cls}" data-pwci="${c.ci}"><title>${esc(tip)}</title>`;
    svg += `<rect x="${c.x}" y="${c.y}" width="${c.w}" height="${c.h}" rx="8"/>`;
    svg += `<text x="${c.x + 10}" y="${c.y + 17}" class="pw-card-head">${esc(trunc((c.direction || '') + (c.magnitude ? '·' + c.magnitude : ''), 12))}</text>`;
    svg += `<text x="${c.x + c.w - 10}" y="${c.y + 17}" text-anchor="end" class="pw-card-seq">#${c.seq}</text>`;
    svg += `<text x="${c.x + 10}" y="${c.y + 35}" class="pw-card-sub">第${c.anchor || 0}章·<tspan class="svg-fit">${esc(trunc(dn, 6))}</tspan>${c.locked ? '<tspan class="pw-lock"> 🔒</tspan>' : ''}</text>`;
    svg += `<text x="${c.x + 10}" y="${c.y + 52}" class="pw-card-flow">${esc(trunc(r.reason || dn, 16))}</text>`;
    svg += '</g>';
  });
  svg += '</svg>';
  const rail = L.lanes.map((ln) => {
    const label = (ln.kind === 'faction' ? '【势】' : '') + ln.name;
    const top = L.top + ln.ei * L.rowGap;
    return `<div class="pw-lane-name" data-top="${top}" data-rowh="${L.rowGap - 14}" style="top:${top}px;height:${L.rowGap - 14}px;width:${L.left}px" title="${esc(label)}">${esc(label)}</div>`;
  }).join('');
  box.innerHTML = `<div class="pw-graph-stage" id="pw-graph-stage" data-gutter="${L.left}" style="width:${L.W}px;height:${L.H}px"><div class="pw-lane-rail" style="width:${L.left}px;height:0"><div class="pw-rail-mask" style="height:${L.H}px"></div><div class="pw-rail-head">人物</div>${rail}</div>${svg}</div>`;
  applyPwZoom();
  // CHG-032 REQ-001：卡片文字实测裁剪（固定字数截断为预滤，这里按像素收口）
  box.querySelectorAll('.pw-card-head,.pw-card-flow,.pw-card-sub').forEach((el) => fitSvgText(el, L.cardW - 20));
  box.querySelectorAll('.pw-card').forEach((g) => {
    g.addEventListener('dblclick', (ev) => {
      ev.stopPropagation();
      openPowerChangeEditor(Number(g.dataset.pwci));
    });
  });
}

function pwTargetsLabel(tg) {
  const arr = Array.isArray(tg) ? tg : [];
  return arr.length ? arr.map((x) => String((x && x.name) || '')).join('、') : '全书';
}
function pwDimTargetsLabel(d) {
  return pwTargetsLabel(Array.isArray(d && d.targets) ? d.targets : []);
}
function renderPowerDimsTable(dims) {
  const tb = $('pw-dim-table') && $('pw-dim-table').querySelector('tbody');
  if (!tb) return;
  tb.innerHTML = dims.length
    ? dims.map((d, di) => `<tr data-pwdi="${di}" data-pwd-id="${esc(String(d.id || ''))}">
      <td><input data-pwd="name" value="${esc(d.name || '')}" title="${esc(d.name || '')}"></td>
      <td class="pw-dim-id ctr" title="维度 ID（后端引用键，只读）">${esc(String(d.id || ''))}</td>
      <td><input data-pwd="kind" value="${esc(d.kind || '')}" title="类型（模型提取的类型，可改）"></td>
      <td class="ctr"><input type="checkbox" data-pwd="dual" ${pwIsDual(d.dual) ? 'checked' : ''} title="表/里双值：勾＝该维度另有真实里值；单值维度不存里值"></td>
      <td><input data-pwd="scale" value="${esc(d.scale || '')}" title="${esc(d.scale || '')}"></td>
      <td><input data-pwd="anchor_rule" value="${esc(d.anchor_rule || '')}" title="${esc(d.anchor_rule || '')}"></td>
      <td><input data-pwd="expr" value="${esc(d.expr || '')}" title="${esc(d.expr || '')}"></td>
      <td class="pw-dim-tg" title="针对范围：限定该维度只评定所选人物/势力；全书＝不限定"><span class="pw-dim-tg-txt">${esc(pwDimTargetsLabel(d))}</span><button type="button" class="ibtn ibtn-sm" data-pwtg="${di}" data-tip="编辑针对范围\n\n限定该维度只评定所选人物/势力；留空＝全书评定（与旧行为一致）" title="编辑针对范围" aria-label="编辑针对范围">${ICONS.view}</button></td>
      <td><div class="pw-rowbtns"><button type="button" class="ibtn ibtn-sm ibtn-danger" data-pwdel="${di}" data-tip="删除维度\n\n删除该维度行（其实力值与变化在保存后由后端规则剔除，不静默改别的维度）" title="删除维度" aria-label="删除维度">${ICONS.del}</button></div></td>
    </tr>`).join('')
    : '<tr><td colspan="9" class="empty">还没有定义实力维度：点「提议/重建维度…」让模型按题材与原文提议，弹窗确认后落盘；模型判定这本书没有实力维度可言时也可以接受，不硬造。</td></tr>';
  tb.querySelectorAll('input[data-pwd]').forEach((el) => {
    el.addEventListener('input', () => { nvPowerDirty = true; });
    el.addEventListener('change', () => { nvPowerDirty = true; });
  });
  tb.querySelectorAll('[data-pwtg]').forEach((btn) => {
    btn.addEventListener('click', async () => { await openPowerDimTargets(Number(btn.dataset.pwtg)); });
  });
  tb.querySelectorAll('[data-pwdel]').forEach((btn) => {
    btn.addEventListener('click', async () => {
      if (!nvPower) return;
      const di = Number(btn.dataset.pwdel);
      const d = (nvPower.dimensions || [])[di];
      if (!d) return;
      if (!(await confirmBox('删除实力维度', `删除维度「${d.name || d.id}」？引用它的实力值与变化在点「保存实力体系」后由后端规则剔除（不静默改别的维度）。继续？`))) return;
      nvPower.dimensions.splice(di, 1);
      nvPowerDirty = true;
      renderPowerTab(); // 删维度行只置脏不即时保存（保存走后端备份）
    });
  });
  // QCK-319 E：维度表默认 5 行内滚（纯机械测量：≤5 行 inline maxHeight='none' 回落 40vh CSS 且内容更矮无滚动；>5 行＝表头高＋5×首行高）
  const wrap = tb.closest('.table-wrap');
  if (wrap) {
    const trs = tb.querySelectorAll('tr');
    const table = tb.closest('table');
    const thead = table && table.querySelector('thead');
    const firstRow = trs[0];
    wrap.style.maxHeight = trs.length <= 5 ? 'none' : ((thead ? thead.offsetHeight : 0) + 5 * (firstRow ? firstRow.offsetHeight : 0)) + 'px';
  }
}

function renderPowerChangeTable(derived) {
  const tb = $('pw-change-table') && $('pw-change-table').querySelector('tbody');
  if (!tb) return;
  const dims = (nvPower && nvPower.dimensions) || [];
  tb.innerHTML = derived.length
    ? derived.map((c, ci) => {
        const state = c.current
          ? '<span class="pw-state current">当前</span>'
          : (c.lit ? '<span class="pw-state lit">已点亮</span>' : '<span class="pw-state locked">🔒 锁定</span>');
        const dimOpts = dims.map((d) => `<option value="${esc(String(d.id || ''))}" ${String(d.id || '') === String(c.dim || '') ? 'selected' : ''}>${esc(d.name || d.id || '')}</option>`).join('');
        const dirOpts = ['升', '降'].map((x) => `<option value="${x}" ${String(c.direction || '') === x ? 'selected' : ''}>${x}</option>`).join('');
        return `<tr data-pwci="${ci}">
          <td class="pw-seq" title="与左侧实力变化卡片序号对应">#${c.seq}</td>
          <td class="clip" title="${esc(c.entity || '')}">${esc(c.entity || '')}</td>
          <td class="ctr muted">${c.entity_kind === 'faction' ? '势力' : '人物'}</td>
          <td><select data-pwcf="dim" title="维度（必须已定义）">${dimOpts}</select></td>
          <td><select data-pwcf="direction" title="方向（升/降；含糊的方向后端会丢弃该条）">${dirOpts}</select></td>
          <td><input data-pwcf="magnitude" value="${esc(c.magnitude || '')}" title="${esc(c.magnitude || '')}（幅度可未知，留空即未知）"></td>
          <td><input data-pwcf="reason" value="${esc(c.reason || '')}" title="${esc(c.reason || '')}"></td>
          <td><input data-pwcf="anchor" type="number" min="0" value="${Number(c.anchor || 0)}" title="第${Number(c.anchor || 0)}章点亮"></td>
          <td class="pw-src">${c.source === 'plan' ? '计划' : '提取'}</td>
          <td class="ctr">${state}</td>
          <td><div class="pw-rowbtns"><button type="button" class="ibtn ibtn-sm" data-pwcrow="${ci}" data-tip="展开查看/编辑整行\n\n展开这条实力变化查看/编辑全部字段" title="展开查看/编辑整行" aria-label="展开查看/编辑整行">${ICONS.view}</button><button type="button" class="ibtn ibtn-sm ibtn-danger" data-pwcdel="${ci}" data-tip="删除变化\n\n删除该实力变化并立即保存，旧版实力体系自动备份到回收站、不删文件" title="删除变化" aria-label="删除变化">${ICONS.del}</button></div></td>
        </tr>`;
      }).join('')
    : '<tr><td colspan="11" class="empty">还没有实力变化节点：定义维度后点「提取/重建实力…」按章节计划生成全书实力变化地图，写到哪里点亮哪里，后续锁定。</td></tr>';
  tb.querySelectorAll('input[data-pwcf], select[data-pwcf]').forEach((el) => {
    el.addEventListener('input', () => { nvPowerDirty = true; });
    el.addEventListener('change', () => { nvPowerDirty = true; });
  });
  tb.querySelectorAll('[data-pwcrow]').forEach((btn) => {
    btn.addEventListener('click', (ev) => { ev.stopPropagation(); openPowerChangeEditor(Number(btn.dataset.pwcrow)); });
  });
  tb.querySelectorAll('[data-pwcdel]').forEach((btn) => {
    btn.addEventListener('click', async () => {
      if (!nvPower) return;
      const ci = Number(btn.dataset.pwcdel);
      const c = (nvPower.changes || [])[ci];
      if (!c) return;
      if (!(await confirmBox('删除实力变化', '删除该条实力变化并立即保存（保存时旧版实力体系自动备份到回收站，不删文件）。继续？'))) return;
      nvPower.changes.splice(ci, 1);
      nvPowerDirty = true;
      await savePowerTab(); // 删＝移除 change＋保存（后端 power_save 自动备份旧文件到回收站，不 rm）
    });
  });
  tb.querySelectorAll('tr[data-pwci]').forEach((tr) => {
    tr.addEventListener('dblclick', (ev) => {
      if (ev.target.closest('button,input,select')) return;
      openPowerChangeEditor(Number(tr.dataset.pwci));
    });
  });
}

function renderPowerEntTable(tableId, ents, dims, isFaction, dualAny) {
  const table = $(tableId);
  const tb = table && table.querySelector('tbody');
  if (!tb) return;
  table.classList.toggle('pw-nodual', !dualAny); // 全部维度单值 → 整列隐里值
  const rows = [];
  (ents || []).forEach((ent, ei) => {
    (ent.values || []).forEach((v, vi) => {
      const d = dims.find((x) => String(x.id || '') === String(v.dim || '')) || dims.find((x) => String(x.name || '') === String(v.dim || ''));
      const dual = !!d && pwIsDual(d.dual);
      const hid = dual
        ? `<td class="pw-col-hid"><input data-pwf="hidden" value="${esc(v.hidden || '')}" title="${esc(v.hidden || '')}（真实里值，仅双值维度）"></td>`
        : '<td class="pw-col-hid muted">—</td>';
      const meta = isFaction
        ? `<td><span class="${(ent.known || []).length ? 'pw-known-yes' : 'pw-known-no'}" title="${esc((ent.known || []).map((k) => `${k.type}·${k.ref}${k.contribution ? '（' + k.contribution + '）' : ''}${k.evidence ? '〔' + k.evidence + '〕' : ''}`).join('\n') || '（无已揭示组合明细）')}">${(ent.known || []).length} 项组合</span></td><td><span class="${ent.unrevealed && ent.unrevealed.exists ? 'pw-unrev-yes' : 'pw-unrev-no'}" title="${esc((ent.unrevealed && (ent.unrevealed.note || ent.unrevealed.confidence)) || '未揭示余量未标注——存在未展示战力时由模型标注，绝不臆造总和')}">${esc(pwUnrevealedLabel(ent.unrevealed))}</span></td>`
        : '';
      rows.push(`<tr data-pwei="${ei}" data-pwvi="${vi}">
        <td class="clip" title="${esc(ent.name || '')}">${esc(ent.name || '')}</td>
        <td title="${esc(String(v.dim || ''))}">${esc(pwDimName(dims, v.dim) || '（未定义）')}</td>
        <td><input data-pwf="surface" value="${esc(v.surface || '')}" title="${esc(v.surface || '')}（表值＝文中呈现）"></td>
        ${hid}
        ${meta}
        <td><input data-pwf="anchor" value="${esc(v.anchor || '')}" title="锚点（来源章/设定）"></td>
        ${isFaction ? '' : `<td><input data-pwf="note" value="${esc(v.note || '')}" title="${esc(v.note || '')}"></td>`}
        <td><div class="pw-rowbtns"><button type="button" class="ibtn ibtn-sm" data-pwerow="${ei}:${vi}:${isFaction ? 'f' : 'c'}" data-tip="${isFaction ? '展开查看/编辑整行\n\n编辑表里值与势力已揭示组合、未揭示余量（一行一条「类型｜引用｜贡献｜证据」）' : '展开查看/编辑整行\n\n编辑该实力值全部字段'}" title="展开查看/编辑整行" aria-label="展开查看/编辑整行">${ICONS.view}</button><button type="button" class="ibtn ibtn-sm ibtn-danger" data-pwedel="${ei}:${vi}:${isFaction ? 'f' : 'c'}" data-tip="删除实力值\n\n删除该条实力值并立即保存，旧版实力体系自动备份到回收站、不删文件" title="删除实力值" aria-label="删除实力值">${ICONS.del}</button></div></td>
      </tr>`);
    });
  });
  const ncol = isFaction ? 8 : 7;
  tb.innerHTML = rows.length
    ? rows.join('')
    : `<tr><td colspan="${ncol}" class="empty">${isFaction ? '还没有势力实力记录：定义维度后点「提取/重建实力…」；势力只登记已揭示组合与未揭示余量标注。' : '还没有人物实力记录：定义维度后点「提取/重建实力…」。'}</td></tr>`;
  tb.querySelectorAll('input[data-pwf]').forEach((el) => {
    el.addEventListener('input', () => { nvPowerDirty = true; });
    el.addEventListener('change', () => { nvPowerDirty = true; });
  });
  tb.querySelectorAll('[data-pwerow]').forEach((btn) => {
    btn.addEventListener('click', (ev) => {
      ev.stopPropagation();
      const [ei, vi, k] = String(btn.dataset.pwerow).split(':');
      openPowerValEditor(Number(ei), Number(vi), k === 'f');
    });
  });
  tb.querySelectorAll('[data-pwedel]').forEach((btn) => {
    btn.addEventListener('click', async () => {
      if (!nvPower) return;
      const [ei, vi, k] = String(btn.dataset.pwedel).split(':');
      const arr = k === 'f' ? nvPower.factions : nvPower.chars;
      const ent = (arr || [])[Number(ei)];
      if (!ent || !(ent.values || [])[Number(vi)]) return;
      if (!(await confirmBox('删除实力值', `删除「${ent.name}」的一条实力值并立即保存（旧版实力体系自动备份到回收站，不删文件）。继续？`))) return;
      ent.values.splice(Number(vi), 1);
      nvPowerDirty = true;
      await savePowerTab();
    });
  });
  tb.querySelectorAll('tr[data-pwei]').forEach((tr) => {
    tr.addEventListener('dblclick', (ev) => {
      if (ev.target.closest('button,input,select')) return;
      openPowerValEditor(Number(tr.dataset.pwei), Number(tr.dataset.pwvi), tableId === 'pw-faction-table');
    });
  });
}

function openPowerChangeEditor(ci) {
  if (!nvPower) return;
  const dims = nvPower.dimensions || [];
  const c = (nvPower.changes || [])[Number(ci)];
  if (!c) return;
  const stTxt = c.locked ? '锁定（写到第' + Number(c.anchor || 0) + '章点亮）' : (c.current ? '当前阶段（已点亮）' : '已点亮');
  formBox('实力变化 · 查看/编辑整行', [
    { key: 'entity', label: '实体（只读；变化主体须已在人物/势力表建档）', value: c.entity || '' },
    { key: 'dim', label: '维度', type: 'select', options: dims.map((d) => ({ value: String(d.id || ''), label: (d.name || d.id) + (pwIsDual(d.dual) ? '（双值）' : '') })), value: String(c.dim || '') },
    { key: 'direction', label: '方向', type: 'select', options: ['升', '降'], value: c.direction || '升' },
    { key: 'anchor', label: '锚定章号（写到该章即点亮）', type: 'number', value: Number(c.anchor || 0) },
    { key: 'magnitude', label: '幅度（可未知，留空即未知）', value: c.magnitude || '' },
    { key: 'reason', label: '原因', value: c.reason || '' },
    { key: 'expr', label: '表达方式', value: c.expr || '' },
    { key: 'state', label: '状态（只读派生）', value: stTxt },
  ]).then((f) => {
    if (!f) return;
    if (f.dim) c.dim = String(f.dim);
    if (f.direction) c.direction = String(f.direction);
    c.anchor = Math.max(0, parseInt(f.anchor, 10) || 0);
    c.magnitude = String(f.magnitude || '').trim();
    c.reason = String(f.reason || '').trim();
    c.expr = String(f.expr || '').trim();
    delete c.seq; delete c.lit; delete c.locked; delete c.current;
    nvPowerDirty = true;
    renderPowerTab();
  });
}

function openPowerValEditor(ei, vi, isFaction) {
  if (!nvPower) return;
  const dims = nvPower.dimensions || [];
  const arr = isFaction ? nvPower.factions : nvPower.chars;
  const ent = (arr || [])[Number(ei)];
  const v = ent && (ent.values || [])[Number(vi)];
  if (!v) return;
  const d = dims.find((x) => String(x.id || '') === String(v.dim || '')) || dims.find((x) => String(x.name || '') === String(v.dim || ''));
  const dual = !!d && pwIsDual(d.dual);
  const fields = [
    { key: 'entity', label: (isFaction ? '势力' : '人物') + '（只读）', value: ent.name || '' },
    { key: 'dim', label: '维度（只读）', value: pwDimName(dims, v.dim) },
    { key: 'surface', label: '表值（文中呈现）', value: v.surface || '' },
  ];
  if (dual) fields.push({ key: 'hidden', label: '里值（真实全力；单值维度不存里值）', value: v.hidden || '' });
  fields.push({ key: 'anchor', label: '锚点（来源章/设定）', value: v.anchor || '' });
  fields.push({ key: 'note', label: '备注', value: v.note || '' });
  if (isFaction) {
    fields.push({ key: 'known', label: '已揭示组合（一行一条「类型｜引用｜贡献｜证据」；类型限 人物/底蕴/关系/物品/持有者）', type: 'textarea', rows: 6, value: pwKnownToText(ent.known) });
    fields.push({ key: 'unrev', label: '存在未揭示余量（有势力灭亡都未全展示战力——标注即可，绝不臆造总和）', type: 'check', value: !!(ent.unrevealed && ent.unrevealed.exists) });
    fields.push({ key: 'unrev_note', label: '未揭示说明', value: (ent.unrevealed && ent.unrevealed.note) || '' });
    fields.push({ key: 'unrev_conf', label: '推断程度', value: (ent.unrevealed && ent.unrevealed.confidence) || '' });
  }
  formBox((isFaction ? '势力实力 · 查看/编辑整行' : '人物实力 · 查看/编辑整行'), fields).then((f) => {
    if (!f) return;
    v.surface = String(f.surface || '').trim();
    if (dual) v.hidden = String(f.hidden || '').trim();
    v.anchor = String(f.anchor || '').trim();
    v.note = String(f.note || '').trim();
    if (isFaction) {
      ent.known = pwKnownFromText(f.known);
      ent.unrevealed = { exists: !!f.unrev, note: String(f.unrev_note || '').trim(), confidence: String(f.unrev_conf || '').trim() };
    }
    nvPowerDirty = true;
    renderPowerTab();
  });
}

// 受控补丁：从表格 DOM 收集编辑值合回内存结构（只回传可编辑字段；派生字段剔除，后端重编重派生）。
function collectPowerDoc() {
  const base = nvPower || emptyPowerView();
  const dims = [...document.querySelectorAll('#pw-dim-table tbody tr[data-pwdi]')].map((tr) => {
    const val = (k) => ((tr.querySelector(`[data-pwd="${k}"]`) || {}).value || '').trim();
    return {
      id: tr.dataset.pwdId || '', name: val('name'), kind: val('kind'),
      dual: !!((tr.querySelector('[data-pwd="dual"]') || {}).checked),
      scale: val('scale'), anchor_rule: val('anchor_rule'), expr: val('expr'),
    };
  }).filter((d) => d.name); // 空名行不回传（后端同规则跳过）
  const dualById = {};
  dims.forEach((d) => { dualById[d.id] = d.dual; dualById[d.name] = d.dual; });
  const changes = [...document.querySelectorAll('#pw-change-table tbody tr[data-pwci]')].map((tr) => {
    const src = (base.changes || [])[Number(tr.dataset.pwci)] || {};
    const val = (k) => ((tr.querySelector(`[data-pwcf="${k}"]`) || {}).value || '').trim();
    return {
      id: src.id || '', anchor: Math.max(0, parseInt(val('anchor'), 10) || 0),
      entity: src.entity || '', entity_kind: src.entity_kind === 'faction' ? 'faction' : 'char',
      dim: val('dim') || src.dim || '', direction: val('direction') || src.direction || '',
      magnitude: val('magnitude'), reason: val('reason'), expr: val('expr'),
      source: src.source === 'plan' ? 'plan' : 'extract',
    };
  });
  const collectEnt = (tableId, baseEnts, isFaction) => {
    const byEi = {};
    [...document.querySelectorAll(`#${tableId} tbody tr[data-pwei]`)].forEach((tr) => {
      const ei = Number(tr.dataset.pwei), vi = Number(tr.dataset.pwvi);
      const val = (k) => ((tr.querySelector(`[data-pwf="${k}"]`) || {}).value || '').trim();
      (byEi[ei] = byEi[ei] || {})[vi] = { surface: val('surface'), hidden: val('hidden'), anchor: val('anchor'), note: val('note') };
    });
    return (baseEnts || []).map((ent, ei) => {
      const edits = byEi[ei] || {};
      const values = (ent.values || []).map((v, vi) => {
        const ed = edits[vi];
        if (!ed) return null; // 行被删
        const dim = v.dim || '';
        const o = { dim, surface: ed.surface, anchor: ed.anchor, note: isFaction ? (v.note || '') : ed.note };
        if (dualById[dim]) o.hidden = ed.hidden; // 单值维度不回传 hidden（后端越界会整条剔除）
        return o;
      }).filter(Boolean);
      const out = { name: ent.name || '', values };
      if (isFaction) {
        out.known = ent.known || [];
        out.unrevealed = ent.unrevealed || { exists: false, note: '', confidence: '' };
      }
      return out;
    });
  };
  return {
    dimensions: dims,
    chars: collectEnt('pw-char-table', base.chars, false),
    factions: collectEnt('pw-faction-table', base.factions, true),
    changes,
  };
}

async function openPowerDimTargets(di) {
  if (!nvPower) return;
  const d = (nvPower.dimensions || [])[Number(di)];
  if (!d) return;
  if (!mapCastFor(curBook)) await ensureMapCast();
  const cast = mapCastFor(curBook);
  if (!cast || (!cast.people.length && !cast.factions.length)) return toast('还没读到这本书的人物表：人物表页建表后才能选针对范围（留空即全书，不影响使用）', false);
  const sel = new Set((Array.isArray(d.targets) ? d.targets : []).map((x) => String(x.kind || '') + ':' + String(x.name || '')));
  const grp = (kind, list) => list.length
    ? `<div class="pdim-pick-sect"><div class="pdim-pick-title">${kind === 'char' ? '人物' : '势力'}</div><div class="pdim-pick-list">${list.map((n) => `<label class="qa-opt"><input type="checkbox" data-ptk="${kind}" value="${esc(n)}" ${sel.has(kind + ':' + n) ? 'checked' : ''}> ${esc(n)}</label>`).join('')}</div></div>`
    : '';
  const html = `<p class="muted small">限定该维度只评定勾选的人物/势力（机械选择，不猜语义）；一个都不勾＝全书评定，与旧行为一致。</p>${grp('char', cast.people.map((p) => p.name).filter(Boolean))}${grp('faction', cast.factions.map((f) => f.name).filter(Boolean))}`;
  const res = await modal(`维度针对范围 · ${d.name || d.id}`, html, [
    { label: '取消', value: 'cancel', cls: 'btn-ghost' },
    { label: '确定', cls: 'btn-primary', collectKind: 'pdtargets' },
  ], { width: 680, height: 620 });
  if (!res || res === 'cancel' || res.cancel) return;
  const t = [];
  (res.chars || []).forEach((n) => t.push({ kind: 'char', name: n }));
  (res.factions || []).forEach((n) => t.push({ kind: 'faction', name: n }));
  d.targets = t;
  nvPowerDirty = true;
  renderPowerTab();
}

function renderPowerTab() {
  if (!nvPower) nvPower = emptyPowerView();
  const have = Number(nvPower.have || 0);
  const derived = pwDeriveChanges(nvPower.changes || [], have);
  const seqMap = pwSeqAssign(derived);
  derived.forEach((c, i) => { c.seq = seqMap.get(i); });
  nvPower.changes = derived; // 表格/图卡同序（编辑期行删与序号按派生序对齐）
  const dims = nvPower.dimensions || [];
  const lit = derived.filter((c) => c.lit).length;
  const dualAny = dims.some((d) => pwIsDual(d.dual));
  if ($('pw-note')) $('pw-note').textContent = `维度 ${dims.length} 个 · 人物 ${(nvPower.chars || []).length} · 势力 ${(nvPower.factions || []).length} · 变化 ${derived.length} 条（点亮 ${lit}）· 已写到第 ${have} 章` + (dims.length ? '' : ' · 还没有定义维度，先点「提议/重建维度…」');
  renderPowerDimsTable(dims);
  renderPowerChangeTable(derived);
  renderPowerEntTable('pw-char-table', nvPower.chars || [], dims, false, dualAny);
  renderPowerEntTable('pw-faction-table', nvPower.factions || [], dims, true, dualAny);
  renderPowerGraph(derived, have);
  applyPwTableOpen();
  setTimeout(ensureTableResize, 0);
  if (!mapCastFor(curBook)) { const bk = curBook; ensureMapCast().then(() => { if (curBook === bk) renderPowerTab(); }); } // CHG-032：cast 缓存到位后按优先级重渲一次
}

async function savePowerTab() {
  if (!curBook) return false;
  const doc = collectPowerDoc();
  // CHG-032 REQ-010：targets 名须在 cast 表内（机械成员判定，口径同 QCK-313 owner 对账）；
  // 越界剔除＋提示；cast 缓存不可用时跳过预检（后端 normalize 仍会保守处理，不误杀）。
  const cast = mapCastFor(curBook);
  if (cast && (cast.people.length || cast.factions.length)) {
    const known = { char: new Set(), faction: new Set() };
    (cast.people || []).forEach((p) => { known.char.add(String(p.name || '').trim()); (p.aliases || []).forEach((a) => known.char.add(String(a).trim())); });
    (cast.factions || []).forEach((f) => { known.faction.add(String(f.name || '').trim()); (f.aliases || []).forEach((a) => known.faction.add(String(a).trim())); });
    const dropped = [];
    (doc.dimensions || []).forEach((d) => {
      if (!Array.isArray(d.targets) || !d.targets.length) return;
      d.targets = d.targets.filter((t) => {
        const k = t && t.kind === 'faction' ? 'faction' : 'char';
        if (known[k].has(String((t && t.name) || '').trim())) return true;
        dropped.push(String((t && t.name) || ''));
        return false;
      });
    });
    if (dropped.length) toast('针对范围剔除 ' + dropped.length + ' 个不在人物/势力表内的名字：' + dropped.join('、'), true);
  }
  // 只回传可编辑结构（dimensions/chars/factions/changes 的原始字段）；seq/lit/locked/current 后端重编重派生
  const r = await call('novel_sync', { op: 'power_save', name: curBook, power: doc });
  toast(r.msg, r.ok);
  if (!r.ok) return false;
  nvPowerDirty = false;
  const d = await call('novel_detail', { name: curBook });
  nvDetail = d;
  nvPower = d.power || emptyPowerView();
  renderPowerTab();
  return true;
}

async function onNvPowerAct(act) {
  if (!curBook) return;
  if (nvArchived && act !== 'refresh') return toast('《' + curBook + '》已归档收官，先回档再改实力体系', false);
  if (act === 'save') { await savePowerTab(); return; }
  if (act === 'refresh') { nvPowerDirty = false; await loadNovelDetail(); return; }
  if (act === 'dimensions') {
    if (nvPowerDirty && !(await savePowerTab())) return;
    if (!(await confirmBox('提议/重建实力维度', '让模型按这本书的题材与原文提议实力维度（每个维度是否表/里双值由模型判定），弹窗确认后落盘；取消什么都不写。手动重建会重新提议并覆盖现有维度（旧文件先备份到回收站）。会调用模型较久，继续？'))) return;
    await startNovelJob('power_dimensions', { ...nvSrv(), force: true });
    return;
  }
  if (act === 'extract') {
    if (!(nvPower && (nvPower.dimensions || []).length)) return toast('先定义维度：点「提议/重建维度…」让模型提议并确认后再提取', false);
    if (nvPowerDirty && !(await savePowerTab())) return;
    if (!(await confirmBox('提取/重建实力体系', '按已定义维度让模型全书评定人物/势力表里实力、势力已揭示组合与未揭示余量、实力变化（强制重跑，覆盖现有实力体系；旧文件先备份到回收站）。势力未全部展示的战力只标注、不臆造总和。会调用模型较久，继续？'))) return;
    await startNovelJob('power_extract', { ...nvSrv(), force: true });
  }
}

(function initPowerGraphPan() {
  const tbtn = $('pw-table-toggle');
  if (tbtn) {
    let suppressToggle = false;
    tbtn.addEventListener('mousedown', (ev) => {
      if (!nvPwTableOpen) return;
      const sp = $('pw-split');
      if (!sp) return;
      ev.preventDefault();
      const gp = sp.querySelector('.tl-graph-pane');
      if (!gp) return;
      const total = Math.max(400, sp.getBoundingClientRect().width - tbtn.offsetWidth - 12);
      const startX = ev.clientX;
      const startW = gp.getBoundingClientRect().width;
      let moved = false;
      tbtn.classList.add('dragging');
      const move = (e) => {
        const dx = e.clientX - startX;
        if (Math.abs(dx) > 2) moved = true;
        const w = Math.max(180, Math.min(total - 180, startW + dx));
        pwSplitPct = Math.max(20, Math.min(80, (w / total) * 100));
        sp.style.setProperty('--tl-graph-pct', pwSplitPct.toFixed(1) + '%');
      };
      const up = () => {
        document.removeEventListener('mousemove', move);
        document.removeEventListener('mouseup', up);
        tbtn.classList.remove('dragging');
        if (moved) {
          suppressToggle = true;
          try { localStorage.setItem('sb_pw_split_pct', pwSplitPct.toFixed(1)); } catch (e) {}
          setTimeout(() => { suppressToggle = false; }, 0);
        }
      };
      document.addEventListener('mousemove', move);
      document.addEventListener('mouseup', up);
    });
    tbtn.addEventListener('click', () => {
      if (suppressToggle) return;
      nvPwTableOpen = !nvPwTableOpen;
      try { localStorage.setItem('sb_pw_table_open', nvPwTableOpen ? '1' : '0'); } catch (e) {}
      applyPwTableOpen();
    });
  }
  const box = $('pw-graph');
  if (!box) return;
  let drag = false, sx = 0, sy = 0, sl = 0, st = 0;
  box.addEventListener('mousedown', (ev) => {
    if (ev.button !== 0 || ev.target.closest('.pw-card')) return;
    drag = true; sx = ev.clientX; sy = ev.clientY; sl = box.scrollLeft; st = box.scrollTop;
    box.classList.add('dragging');
  });
  window.addEventListener('mouseup', () => { if (drag) { drag = false; box.classList.remove('dragging'); } });
  window.addEventListener('mousemove', (ev) => {
    if (!drag) return;
    box.scrollLeft = sl - (ev.clientX - sx);
    box.scrollTop = st - (ev.clientY - sy);
  });
  box.addEventListener('wheel', (ev) => {
    if (ev.ctrlKey) {
      ev.preventDefault();
      nvPwZoom = Math.max(0.5, Math.min(2, (nvPwZoom || 1) * (ev.deltaY < 0 ? 1.1 : 0.9)));
      applyPwZoom();
      return;
    }
    // CHG-032 REQ-003：滚轮按溢出双向（与情感线同款）
    const d = wheelScroll(ev, box.scrollWidth > box.clientWidth + 1, box.scrollHeight > box.clientHeight + 1);
    if (!d.dx && !d.dy) return;
    ev.preventDefault();
    box.scrollLeft += d.dx;
    box.scrollTop += d.dy;
  }, { passive: false });
})();

// BEGIN-CHG025-LOGIC —— CHG-025 流程可见视图纯逻辑（不碰 DOM），供 app/tests/chg025-pipeline-view.test.mjs 提取脱敏单测。
// 登记表逻辑只读：这里只把后端 {nodes,edges} 转成 castGraphSvg 可解析的 mermaid 源与布局辅助函数，
// 增删节点/改序/改依赖一概没有（后端也无写口）。
// 势力图同款：节点 id=f序号 → 这里用登记表稳定 id；标签首行=步骤名（拖动位置存储键用稳定名，镜像 CHG-021）。
function flowMermaid(pl) {
  const nodes = (pl && pl.nodes) || [];
  const edges = (pl && pl.edges) || [];
  const clean = (x) => String(x == null ? '' : x).replace(/["'[\]<>|&]/g, ' ').replace(/\s+/g, ' ').trim();
  const lines = ['flowchart TD'];
  nodes.forEach((n, i) => {
    const ndeps = Array.isArray(n && n.deps) ? n.deps.length : 0;
    const sub = '第' + (i + 1) + '步 · ' + (ndeps ? '依赖 ' + ndeps + ' 步' : '起点');
    lines.push(`${n.id}["${clean(n.name)}<br/>${sub}"]`);
  });
  for (const e of edges) {
    const a = String((e && e.from) || '');
    const b = String((e && e.to) || '');
    if (a && b && a !== b) lines.push(`${a} --> |"先于"| ${b}`);
  }
  return lines.join('\n');
}
// CHG-027：流程与书无关，布局记忆改全局单键（旧按书键不迁移，自然失效）
function flowPosKey() { return 'cg_pos_flow_global'; }
// 与 dialog.js cgPosMerge 同规则：一位小数取整、不改原对象
function flowPosMerge(old, name, x, y) {
  const m = Object.assign({}, old);
  m[name] = [Math.round(x * 10) / 10, Math.round(y * 10) / 10];
  return m;
}
// 与 dialog.js cgEdgeGeom 同公式（镜像 app.js castGraphSvg 的 edgePoint/bow）：拖动时边按同款几何实时重算，线不断
function flowEdgeGeom(a, b, aid, bid) {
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
// 画布跟随扩张（镜像 dialog.js cgGrow / QCK-307）：只扩不缩，四向都扩
function flowGrow(vx, vy, nw, nh, boxes, pad) {
  let x0 = vx, y0 = vy, x1 = vx + nw, y1 = vy + nh;
  for (const b of boxes) {
    x0 = Math.min(x0, b.x - pad); y0 = Math.min(y0, b.y - pad);
    x1 = Math.max(x1, b.x + b.w + pad); y1 = Math.max(y1, b.y + b.h + pad);
  }
  return { x: x0, y: y0, w: x1 - x0, h: y1 - y0 };
}
// 提示词条目选取（纯函数）：同 id 本地版优先，无本地退回第一条；取不到 null
function flowPickPromptItem(items, pid) {
  const arr = Array.isArray(items) ? items : [];
  return arr.find((x) => x && x.id === pid && !x.remote) || arr.find((x) => x && x.id === pid) || null;
}
// 操作入口定位（纯函数）："attr:value" 拆成选择器片段；非法格式返回 null
function flowActSel(act) {
  const m = String(act || '').match(/^([a-z]+):([A-Za-z0-9_]+)$/);
  if (!m) return null;
  return { attr: 'data-' + m[1], val: m[2] };
}
// END-CHG025-LOGIC

function renderFlowTab() {
  const box = $('flow-graph');
  if (!box) return;
  const note = $('flow-note');
  const pl = nvPipeline;
  if (!pl || !(pl.nodes || []).length) {
    if (note) note.textContent = '流程登记表还没加载';
    box.innerHTML = '<p class="muted small">没拿到流程登记表（切到作品页再切回流程重试）。</p>';
    return;
  }
  if (note) note.textContent = `固定流程 ${pl.nodes.length} 步 · ${pl.edges.length} 条先后 · 逻辑只读，布局可拖`;
  // 复用关系图渲染器（CHG-021 机制）：中心取登记表首节点，按依赖距离一圈圈向外排
  box.innerHTML = `<div class="graph-stage flow-stage" id="flow-stage">${castGraphSvg(flowMermaid(pl), pl.nodes[0].id)}</div>`;
  mountFlowGraph(box.firstElementChild);
}

// 节点拖动＋连线跟随＋全局布局记忆＋平移缩放（镜像 dialog.js graph_view mount，去掉聚焦/钻取——流程无这些概念）
function mountFlowGraph(stage) {
  const svg = stage && stage.querySelector('svg');
  if (!svg) return;
  let nw = parseFloat(svg.getAttribute('width')) || 0;
  let nh = parseFloat(svg.getAttribute('height')) || 0;
  const vb0 = (svg.getAttribute('viewBox') || '').trim().split(/\s+/).map(Number);
  let vx = isFinite(vb0[0]) ? vb0[0] : 0;
  let vy = isFinite(vb0[1]) ? vb0[1] : 0;
  let zoom = 1;
  const setSize = (z) => {
    zoom = Math.max(0.25, Math.min(4, z));
    svg.style.width = (nw * zoom).toFixed(1) + 'px';
    svg.style.height = (nh * zoom).toFixed(1) + 'px';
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
  stage.addEventListener('wheel', (ev) => {
    if (ev.ctrlKey) {
      ev.preventDefault();
      zoomAt(zoom * (ev.deltaY < 0 ? 1.12 : 1 / 1.12), ev.clientX, ev.clientY);
      return;
    }
    if (stage.scrollWidth > stage.clientWidth) {
      ev.preventDefault();
      stage.scrollLeft += ev.deltaY;
    }
  }, { passive: false });
  // 空白处拖动平移（临时挂 document，抬手即摘，切页签重渲染不泄漏）
  let pan = null;
  const onPanMM = (ev) => {
    if (!pan) return;
    stage.scrollLeft = pan.left - (ev.clientX - pan.x);
    stage.scrollTop = pan.top - (ev.clientY - pan.y);
  };
  const onPanMU = () => {
    if (!pan) return;
    pan = null;
    stage.classList.remove('dragging');
    document.removeEventListener('mousemove', onPanMM);
    document.removeEventListener('mouseup', onPanMU);
  };
  stage.addEventListener('mousedown', (ev) => {
    if (ev.button !== 0) return;
    if (ev.target && ev.target.closest && ev.target.closest('.cg-node')) return;
    pan = { x: ev.clientX, y: ev.clientY, left: stage.scrollLeft, top: stage.scrollTop };
    stage.classList.add('dragging');
    document.addEventListener('mousemove', onPanMM);
    document.addEventListener('mouseup', onPanMU);
    ev.preventDefault();
  });
  // 节点模型（data-name 稳定名为存储键）
  const nodeEls = [...svg.querySelectorAll('.cg-node')];
  const edgeEls = [...svg.querySelectorAll('.cg-edge')];
  const labelEls = [...svg.querySelectorAll('.cg-lbl-g')];
  const base = new Map();
  nodeEls.forEach((el) => {
    const r = el.querySelector('.cg-box');
    if (!r) return;
    base.set(el.dataset.id, {
      x: parseFloat(r.getAttribute('x')), y: parseFloat(r.getAttribute('y')),
      w: parseFloat(r.getAttribute('width')), h: parseFloat(r.getAttribute('height')),
      name: el.dataset.name || el.dataset.id, el,
    });
  });
  const offs = new Map();
  const posKey = flowPosKey();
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
    em.baseMid = flowEdgeGeom(base.get(em.a), base.get(em.b), em.a, em.b).mid;
  }
  const redrawEdges = () => {
    for (const em of edgeModel) {
      if (!base.has(em.a) || !base.has(em.b)) continue;
      em.g = flowEdgeGeom(effBox(em.a), effBox(em.b), em.a, em.b);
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
    const g = flowGrow(vx, vy, nw, nh, boxes, 40);
    if (g.x === vx && g.y === vy && g.w === nw && g.h === nh) return;
    vx = g.x; vy = g.y; nw = Math.ceil(g.w); nh = Math.ceil(g.h);
    svg.setAttribute('viewBox', `${vx.toFixed(1)} ${vy.toFixed(1)} ${nw} ${nh}`);
    svg.setAttribute('width', String(nw));
    svg.setAttribute('height', String(nh));
    setSize(zoom);
  };
  for (const [id, b] of base) {
    const s = saved[b.name];
    if (Array.isArray(s) && isFinite(s[0]) && isFinite(s[1])) offs.set(id, { dx: s[0] - b.x, dy: s[1] - b.y });
  }
  if (offs.size) {
    for (const [id, o] of offs) base.get(id).el.setAttribute('transform', `translate(${o.dx.toFixed(1)},${o.dy.toFixed(1)})`);
    redrawEdges();
  }
  growToFit();
  // 节点拖动（移动即存）；没挪位置抬手＝点开信息弹框
  let ndrag = null;
  const onNodeMM = (ev) => {
    if (!ndrag) return;
    if (!ndrag.moved && Math.hypot(ev.clientX - ndrag.x, ev.clientY - ndrag.y) < 4) return;
    ndrag.moved = true;
    stage.classList.add('dragging-node');
    const o = { dx: ndrag.dx + (ev.clientX - ndrag.x) / zoom, dy: ndrag.dy + (ev.clientY - ndrag.y) / zoom };
    offs.set(ndrag.id, o);
    base.get(ndrag.id).el.setAttribute('transform', `translate(${o.dx.toFixed(1)},${o.dy.toFixed(1)})`);
    redrawEdges();
    growToFit();
  };
  const onNodeMU = () => {
    if (!ndrag) return;
    const was = ndrag; ndrag = null;
    stage.classList.remove('dragging-node');
    document.removeEventListener('mousemove', onNodeMM);
    document.removeEventListener('mouseup', onNodeMU);
    const b = base.get(was.id);
    if (!b) return;
    if (was.moved) {
      const o = offs.get(was.id);
      saved = flowPosMerge(saved, b.name, b.x + o.dx, b.y + o.dy);
      try { localStorage.setItem(posKey, JSON.stringify(saved)); } catch (e) {}
    } else {
      flowStepInfo(was.id);
    }
  };
  svg.addEventListener('mousedown', (ev) => {
    if (ev.button !== 0) return;
    const node = ev.target && ev.target.closest ? ev.target.closest('.cg-node') : null;
    if (!node || !base.has(node.dataset.id)) return;
    const o = offs.get(node.dataset.id) || { dx: 0, dy: 0 };
    ndrag = { id: node.dataset.id, x: ev.clientX, y: ev.clientY, dx: o.dx, dy: o.dy, moved: false };
    document.addEventListener('mousemove', onNodeMM);
    document.addEventListener('mouseup', onNodeMU);
    ev.preventDefault();
    ev.stopPropagation();
  });
  setTimeout(fit, 30);
}

// 节点信息弹框（逻辑只读）：说明＋依赖＋挂接提示词；两组入口——跳操作、逐条查看本步提示词
async function flowStepInfo(nodeId) {
  const nodes = (nvPipeline && nvPipeline.nodes) || [];
  const n = nodes.find((x) => x && x.id === nodeId);
  if (!n) return;
  if (!nvPromptCache) {
    const rp = await call('novel_prompt_list', {});
    nvPromptCache = (rp && rp.ok && Array.isArray(rp.items)) ? rp.items : [];
  }
  const nameOf = (pid) => { const it = flowPickPromptItem(nvPromptCache, pid); return it ? (it.name || pid) : pid; };
  const depNames = (n.deps || []).map((d) => { const dn = nodes.find((x) => x && x.id === d); return dn ? dn.name : d; });
  const pids = n.prompt_ids || [];
  const html = `<p class="modal-msg">${esc(n.desc || '')}</p>
    <p class="modal-msg">第 ${nodes.indexOf(n) + 1} 步 · 共 ${nodes.length} 步 ｜ 前置依赖：${esc(depNames.length ? depNames.join('、') : '无（起点）')}</p>
    <p class="modal-msg">挂接提示词：${pids.length ? esc(pids.map(nameOf).join('、')) : '无（本步不直接调功能提示词）'}</p>`;
  // CHG-027：跳操作入口依赖会话最近进书；本次会话没进过书则禁用＋三件套说明
  const gotoOk = !!nvLastBook;
  const buttons = [{ label: '跳到操作入口', value: { flow_act: 'goto', sub: (n.entry && n.entry.sub) || '', act: (n.entry && n.entry.act) || '' }, cls: 'btn-primary', iconSvg: ICONS.external, ...(gotoOk ? {} : { disabled: true, tip: '需先进入一本书' }) }];
  for (const pid of pids) buttons.push({ label: '查看提示词 · ' + nameOf(pid), value: { flow_act: 'prompt', id: pid }, cls: 'btn-ghost', iconSvg: ICONS.view });
  const v = await modal('流程步骤 · ' + (n.name || n.id), html, buttons, { width: 680, height: 480 });
  if (!v || !v.flow_act) return;
  if (v.flow_act === 'goto') flowJumpEntry(v.sub, v.act);
  else if (v.flow_act === 'prompt') {
    const it = flowPickPromptItem(nvPromptCache, v.id);
    if (!it) return toast('这条提示词不在文件列表里：' + v.id, false);
    await openPromptEditor({ ...it, _type: 'prompt' });
  }
}

// 跳到操作入口（CHG-027）：依赖会话最近进书 nvLastBook——不在该书详情则先切回作品视图并进书，
// 等详情装载后定位＋短暂高亮；列表级入口则回列表定位。归档禁用由 applyNvArchiveLock 既有口径生效。
function flowJumpEntry(sub, act) {
  const sel = flowActSel(act);
  if (!sel) return toast('这一步没配置操作入口', false);
  if (!nvLastBook) return toast('需先进入一本书', false);
  const locate = (tries) => {
    const all = [...document.querySelectorAll(`#page-novel button[${sel.attr}="${sel.val}"]`)];
    const inDetail = all.find((b) => b.closest && b.closest('#nv-detail'));
    const inList = all.find((b) => b.closest && b.closest('#nv-list-view'));
    const btn = inDetail || inList;
    if (!btn) {
      if (tries > 0) return setTimeout(() => locate(tries - 1), 200);
      return toast('没找到这一步的操作入口按钮', false);
    }
    if (!inDetail) backToBookList();
    else applySub('nv', sub);
    setTimeout(() => {
      btn.scrollIntoView({ block: 'center' });
      btn.classList.add('flow-flash');
      setTimeout(() => btn.classList.remove('flow-flash'), 2400);
    }, 80);
  };
  if (!nvDetailOpen || curBook !== nvLastBook) {
    openBookDetail(nvLastBook);
    setTimeout(() => locate(10), 300);
  } else {
    locate(0);
  }
}

function onNvFlowAct(act) {
  if (act === 'reset') {
    try { localStorage.removeItem(flowPosKey()); } catch (e) {}
    renderFlowTab();
    toast('已重置流程图布局（只清视图位置，流程逻辑没动）');
  }
}

// ---------- 人物表标签页 ----------

async function loadCastFile(f) {
  const r = await call('cast_view', { file: f });
  if (!r.ok) return toast(r.msg, false);
  if (castFile && castFile !== f) castAffilFilter = ''; // 换表即清钻取过滤
  castFile = f;
  castObj = r.cast || {};
  castDirty = false;
  castPeopleDirty = false;
  castEdgesDirty = false;
  castAutoSaveFailMsg = '';
  castSelP = new Set();
  castSelE = new Set();
  castPeople = (castObj.people || []).map((p) => ({
    orig: p,
    name: p.name || '',
    sex: p.sex || '',
    age: p.age || '',
    ageBase: p.age_base || p.age || '',
    ageNow: p.age_now || '',
    ageSrc: p.age_src || '',
    ageAnchorNo: p.age_anchor_no || 0,
    ageAnchorDay: p.age_anchor_day || 0,
    kinds: (p.kinds && p.kinds.length ? p.kinds : p.kind ? [p.kind] : []).join('、'),
    aliases: (p.aliases || []).join('、'),
    nrole: nroleRaw(p.nrole),
    nroleManual: p.nrole_manual === true,
    generic: !!p.generic,
    affil: Array.isArray(p.affil) ? p.affil.map((x) => x) : [],
  }));
  castEdges = (castObj.edges || []).map((e) => ({
    orig: e,
    a: e.a || '', ar: e.ar || '', b: e.b || '', br: e.br || '', rel: e.rel || '', aa: (e.aa || []).join('、'), ba: (e.ba || []).join('、'),
    layer: castLayerClamp(e.layer),
  }));
  // CHG-008 T-005：cast_view 势力扩展块入内存（行对象留 orig 兜底未被前端承载的键）
  castFactions = (r.factions || []).map((f) => ({
    orig: f,
    name: f.name || '',
    aliases: (f.aliases || []).join('、'),
    type: f.type || '',
    parent: f.parent || '',
    desc: f.desc || '',
    cues: (f.cues || []).join('｜'),
    important: f.important === true,
  }));
  castFedges = (r.fedges || []).map((e) => ({ orig: e, a: e.a || '', b: e.b || '', rel: e.rel || '', cues: (e.cues || []).join('｜') }));
  castFacDerived = r.affil_derived || {};
  castFacEvents = r.affil_events || {};
  castFacExists = !!r.faction_exists;
  castFacWarnings = r.faction_warnings || [];
  castFacNote = r.faction_note || '';
  castFacNoteDirty = false;
  castFacDirty = false;
  castSelF = new Set();
  castSelFE = new Set();
  castFacClock = { day: Number(r.fac_day) || 0, no: Number(r.fac_no) || 0 };
  // CHG-012 T-004：cast_view 物品扩展块入内存
  applyItemsBlock(r, true);
  // QCK-335：cast_view 槽位扩展块入内存（含重提预览 slots_preview）
  applySlotsBlock(r, true);
  castExpandedPairs = new Set();
  castFedgeExpanded = new Set();
  castRelPerson = (castPeople[0] && (castPeople[0].name || '').trim()) || '';
  castRelRole = 'a';
  renderCastEditors();
  renderItemsEditors();
  renderSlotsEditors();
  refreshFactionDedupState(); // CHG-033：徽标随表重载刷新（只读查询，不阻断渲染）
  $('cast-state').textContent =
    `《${castObj.title || ''}》 ${castObj.people ? (castObj.people || []).length : ''} 人 / ${(castObj.edges || []).length} 条关系` +
    ` · 扫到 ${(castObj.scan && castObj.scan.offset) || 0} 字 · 原书：${castObj.book || '—'}`;
  $('cast-detail').textContent = r.graph_note ? r.graph_note : '';
  window._castGraph = { mermaid: r.mermaid, dot: r.dot, mermaid_all: r.mermaid_all || '', dot_all: r.dot_all || '', has_secondary: !!r.has_secondary, note: r.graph_note };
  syncCastScanBtn();
  setTimeout(ensureTableResize, 0);
}

function ageHint(p) {
  const bits = [];
  if (p.ageNow && p.ageNow !== p.age) bits.push(`推算当前：${p.ageNow}`);
  if (p.ageBase && p.ageBase !== p.age) bits.push(`出场年龄：${p.ageBase}`);
  if (p.ageAnchorNo) bits.push(`年龄按第${p.ageAnchorNo}章起算`);
  else if (p.ageAnchorDay) bits.push(`年龄按第${p.ageAnchorDay}天起算`);
  if (p.ageSrc === 'inferred') bits.push('推断值（非原文明写）');
  else if (p.ageSrc === 'explicit') bits.push('原文明确值');
  bits.push('改这一格等于改锚点年龄，程序按时间线再往后推');
  return bits.join(' ｜ ');
}

// BEGIN-CHG013-LOGIC —— 纯逻辑（不碰 DOM），供 app/tests/chg013-logic.test.mjs 提取脱敏单测
const LEAD_ROLE_WORDS = ['主角', '男主', '女主', '领衔'];
// QCK-331（QCK-332 扩九词）：叙事角色词表（与 core NROLE_WORDS 同表）；行值存原词（自定义词保留），nroleNorm 词表外视为空。
const NROLE_WORDS = ['男主', '女主', '主角', '重要配角', '配角', '重要反派', '反派', '灰度', '路人'];
// QCK-332 成稿排序词表序：主角系→反派系→配角系→灰度→路人
const NROLE_SORT_ORDER = ['男主', '女主', '主角', '重要反派', '反派', '重要配角', '配角', '灰度', '路人'];
const NROLE_LEAD_WORDS = ['男主', '女主', '主角'];
function nroleNorm(v) {
  const t = String(v == null ? '' : v).trim();
  return NROLE_WORDS.includes(t) ? t : '';
}
// QCK-332：组合框装载用——原词 trim 保留（含自定义词），空/全空白＝空串
function nroleRaw(v) {
  return String(v == null ? '' : v).trim();
}
// 叙事角色 → ascii 类名（行底色/节点描边/徽标/图例共用一族）；非空词表外落 nr-custom
const NROLE_CLS = { 男主: 'nr-male', 女主: 'nr-female', 主角: 'nr-lead', 重要反派: 'nr-villain', 反派: 'nr-minvil', 重要配角: 'nr-support', 配角: 'nr-cast', 灰度: 'nr-gray', 路人: 'nr-pass' };
const NROLE_LABELS = { 'nr-male': '男主', 'nr-female': '女主', 'nr-lead': '主角', 'nr-villain': '重要反派', 'nr-minvil': '反派', 'nr-support': '重要配角', 'nr-cast': '配角', 'nr-gray': '灰度', 'nr-pass': '路人' };
function nrClass(v) {
  const t = nroleRaw(v);
  if (!t) return '';
  return NROLE_CLS[t] || 'nr-custom';
}
// 人物行是否命中归属过滤：derived[人物标准名] 列表含势力标准名（fac 为空＝不过滤）
function peopleAffilMatch(derived, name, fac) {
  const f = String(fac || '').trim();
  if (!f) return true;
  const t = String(name || '').trim();
  if (!t) return false;
  const list = Array.isArray(derived && derived[t]) ? derived[t] : [];
  return list.some((x) => String(x || '').trim() === f);
}
// QCK-331 身份排序主角前置（nrole 优先，kinds 词表兜底；QCK-332 加自定义词块）：
// 块0＝nrole 命中九词的行按词表序 [男主,女主,主角,重要反派,反派,重要配角,配角,灰度,路人] 前置；
// 块1＝自定义词（九词外非空）按词首次出现成组、组内保持原相对序；
// 块2＝kinds 含领衔词表的行按词表序（同词内保持原相对序）；
// 块3＝其余行按出场次数 n 降序（n 缺失=0）；各块内与原序均用索引兜底保证稳定。
function sortPeopleByRole(people, words) {
  const w = Array.isArray(words) && words.length ? words : LEAD_ROLE_WORDS;
  const nOf = (p) => Number(p && p.orig && p.orig.n) || 0;
  const nblk = [];
  const cust = [];
  const lead = [];
  const rest = [];
  const custFirst = new Map();
  (people || []).forEach((p, i) => {
    const raw = nroleRaw(p && p.nrole);
    const k = NROLE_SORT_ORDER.indexOf(raw);
    if (k >= 0) { nblk.push({ p, i, k }); return; }
    if (raw) {
      if (!custFirst.has(raw)) custFirst.set(raw, i);
      cust.push({ p, i, f: custFirst.get(raw) });
      return;
    }
    const kinds = String((p && p.kinds) || '');
    const hit = w.findIndex((x) => x && kinds.includes(x));
    if (hit >= 0) lead.push({ p, i, hit });
    else rest.push({ p, i });
  });
  nblk.sort((a, b) => a.k - b.k || a.i - b.i);
  cust.sort((a, b) => a.f - b.f || a.i - b.i);
  lead.sort((a, b) => a.hit - b.hit || a.i - b.i);
  rest.sort((a, b) => nOf(b.p) - nOf(a.p) || a.i - b.i);
  return [...nblk, ...cust, ...lead, ...rest].map((x) => x.p);
}
// 势力图 mermaid 源（castGraphSvg 可解析子集）：节点 id=f序号，标签=标准名（次行 类型·上级）；
// 上级链 -.-> |"上级"|，势力关系 --> |"关系词"|。factions 需先按标准名归一（parent 已折算标准名）。
function facGraphMermaid(factions, fedges) {
  const named = (factions || []).filter((f) => String((f && f.name) || '').trim());
  const id = new Map();
  named.forEach((f, i) => id.set(String(f.name).trim(), 'f' + i));
  const clean = (x) => String(x == null ? '' : x).replace(/["'[\]<>|&]/g, ' ').replace(/\s+/g, ' ').trim();
  const lines = ['flowchart TD'];
  for (const f of named) {
    const fid = id.get(String(f.name).trim());
    const sub = clean([f.type, f.parent ? '上级·' + f.parent : ''].filter(Boolean).join(' · '));
    lines.push(`${fid}["${clean(f.name)}${sub ? '<br/>' + sub : ''}"]`);
  }
  for (const f of named) {
    const self = String(f.name).trim();
    const par = String(f.parent || '').trim();
    if (par && par !== self && id.has(par)) lines.push(`${id.get(self)} -.-> |"上级"| ${id.get(par)}`);
  }
  for (const e of fedges || []) {
    const a = String((e && e.a) || '').trim();
    const b = String((e && e.b) || '').trim();
    if (a && b && a !== b && id.has(a) && id.has(b)) lines.push(`${id.get(a)} --> |"${clean(e.rel) || '关系'}"| ${id.get(b)}`);
  }
  return lines.join('\n');
}
// END-CHG013-LOGIC

// BEGIN-CHG015-LOGIC —— 纯逻辑（不碰 DOM），供 app/tests/chg015-logic.test.mjs 提取脱敏单测
// CHG-015 T-003：归属格「明细」按钮出现条件收紧——有归属文字或有归属事件才显示（facExist 不再单独触发）
function affilBtnShown(affilTxt, hasEv, facExist) {
  return !!((typeof affilTxt === 'string' ? affilTxt.trim() : affilTxt) || hasEv);
}
// CHG-015 T-002：势力关系行展开态切换（不可变，返回新 Set）
function fedgeToggleExpanded(set, i) {
  const n = new Set(set);
  if (n.has(i)) n.delete(i);
  else n.add(i);
  return n;
}
// CHG-015 T-002：删除第 i 行势力关系，选中集/展开集同步：剔除该行、下标 >i 者前移
function fedgeRemoveRow(fedges, selFE, expanded, i) {
  const next = fedges.filter((_, j) => j !== i);
  const remap = (st) => new Set([...st].filter((j) => j !== i).map((j) => (j > i ? j - 1 : j)));
  return { fedges: next, selFE: remap(selFE), expanded: remap(expanded) };
}
// END-CHG015-LOGIC

// BEGIN-CHG016-LOGIC —— CHG-016 级联删除纯逻辑（不碰 DOM），供 tests/chg016-logic.test.mjs 提取脱敏单测
const chg016Split = (s) => String(s == null ? '' : s).split(/[、,，;；\n]+/).map((x) => String(x).trim()).filter(Boolean);
const chg016Std = (x) => String(x == null ? '' : x).trim();
// 人物别名归一表：标准名＋别称 -> 标准名（机械口径同 facCanonMap，不做语义）。
function personCanonMap(people) {
  const m = {};
  for (const p of people || []) {
    const std = chg016Std(p && p.name);
    if (!std || m[std]) continue;
    m[std] = std;
    for (const al of chg016Split(p && p.aliases)) if (!m[al]) m[al] = std;
  }
  return m;
}
// REQ-001 删势力级联（须在删势力行与清 derived 映射之前调用，用删除前的 derived 现值）。
// fac={std,names:[标准名+别称…]}；opts={delPeople,delItems}；canon=势力别名->标准名表（facCanonMap 现值）。
// 出参＝新表数组＋计数：people=删人物行数，edges=删人物关系行数，affilEv=清除的归属事件条数，items=删物品行数。
function cascadeFacDelete(people, derived, edges, items, fac, opts, canon) {
  const c = canon || {};
  const stdOf = (x) => { const t = chg016Std(x); return c[t] || t; };
  const std = chg016Std(fac && fac.std);
  const facNames = new Set(((fac && fac.names) || []).map(chg016Std).filter(Boolean));
  const counts = { people: 0, edges: 0, affilEv: 0, items: 0 };
  const removedPeople = [];
  let pOut = people || [];
  let eOut = edges || [];
  let iOut = items || [];
  if (opts && opts.delPeople && std) {
    const pcanon = personCanonMap(pOut);
    const goneVariants = new Set();
    const next = [];
    for (const p of pOut) {
      const pn = chg016Std(p && p.name);
      const list = Array.isArray((derived || {})[pn]) ? (derived || {})[pn] : [];
      const has = list.some((x) => stdOf(x) === std);
      const only = list.length === 1 && stdOf(list[0]) === std;
      if (pn && only) {
        counts.people++;
        removedPeople.push(pn);
        goneVariants.add(pn);
        for (const al of chg016Split(p && p.aliases)) goneVariants.add(al);
        continue;
      }
      if (pn && has) {
        const evs = Array.isArray(p.affil) ? p.affil : [];
        const kept = evs.filter((e0) => stdOf(e0 && e0.f) !== std);
        if (kept.length !== evs.length) {
          counts.affilEv += evs.length - kept.length;
          next.push(Object.assign({}, p, { affil: kept }));
          continue;
        }
      }
      next.push(p);
    }
    pOut = next;
    if (goneVariants.size) {
      eOut = eOut.filter((e0) => {
        const a = chg016Std(e0 && e0.a);
        const b = chg016Std(e0 && e0.b);
        const hit = goneVariants.has(a) || goneVariants.has(b) || goneVariants.has(pcanon[a] || a) || goneVariants.has(pcanon[b] || b);
        if (hit) counts.edges++;
        return !hit;
      });
    }
  }
  if (opts && opts.delItems) {
    iOut = iOut.filter((it) => {
      const ot = chg016Std(it && it.ownerType);
      const on = chg016Std(it && it.ownerName);
      if (ot === 'faction' && on && (facNames.has(on) || stdOf(on) === std)) { counts.items++; return false; }
      return true;
    });
  }
  return { people: pOut, edges: eOut, items: iOut, removedPeople, counts };
}
// REQ-002 删人物级联（人物行本身由调用方删，这里算关系行与物品行）。
// names=[被删人物标准名+别称…]；opts={delEdges,delItems}；pcanon=人物别名->标准名表（删除前构建）。
// 物品规则：owner 类型＝人物且归一命中→删行；holders 归一后恰好＝该人物→删行；holders 含该人物且还有他人→不动（core 守卫除名）。
function cascadePersonDelete(edges, items, names, opts, pcanon) {
  const c = pcanon || {};
  const stdOf = (x) => { const t = chg016Std(x); return c[t] || t; };
  const want = new Set(((names || []).map(chg016Std)).filter(Boolean));
  const stds = new Set([...want].map((n) => c[n] || n));
  const counts = { edges: 0, items: 0 };
  let eOut = edges || [];
  let iOut = items || [];
  if (opts && opts.delEdges && stds.size) {
    eOut = eOut.filter((e0) => {
      const hit = stds.has(stdOf(e0 && e0.a)) || stds.has(stdOf(e0 && e0.b));
      if (hit) counts.edges++;
      return !hit;
    });
  }
  if (opts && opts.delItems && stds.size) {
    iOut = iOut.filter((it) => {
      const ot = chg016Std(it && it.ownerType);
      const on = stdOf(it && it.ownerName);
      if (ot === 'person' && on && stds.has(on)) { counts.items++; return false; }
      const hs = chg016Split(it && it.holders).map((x) => c[x] || x);
      const uniq = [...new Set(hs)];
      if (uniq.length === 1 && stds.has(uniq[0])) { counts.items++; return false; }
      return true;
    });
  }
  return { edges: eOut, items: iOut, counts };
}
// END-CHG016-LOGIC

// CHG-013 T-002：钻取——设归属过滤并跳人物子标签（cast↔fac 互切走既有不提示口径）
function drillToFactionMembers(name) {
  const t = String(name || '').trim();
  if (!t) return toast('这一行还没有势力标准名：先填名字再钻取', false);
  castAffilFilter = t;
  showSub('nv', 'cast');
}

// CHG-013 T-001：0 势力＝「看势力图」暗态（同款 QCK-300 按钮状态同步口径）
function syncFacGraphBtn() {
  const b = document.querySelector('[data-castrow="fgraph"]');
  if (!b) return;
  const has = castFactions.some((f) => (f.name || '').trim());
  b.disabled = !has;
  b.title = has ? '' : '势力表还没有带标准名的行：先加势力再看图';
}

async function openFactionGraph() {
  const named = castFactions.filter((f) => (f.name || '').trim());
  if (!named.length) return toast('势力表还没有带标准名的行：先加势力', false);
  const canon = facCanonMap();
  const std = (x) => { const t = String(x || '').trim(); return canon[t] || t; };
  const facs = named.map((f) => ({ name: (f.name || '').trim(), type: f.type || '', parent: std(f.parent) }));
  const fedges = castFedges.map((e) => ({ a: std(e.a), b: std(e.b), rel: e.rel }));
  const src = facGraphMermaid(facs, fedges);
  const nameById = facs.map((f, i) => ['f' + i, f.name]);
  const svg = castGraphSvg(src, facs[0].name);
  const m = svg.match(/width="(\d+)" height="(\d+)"/);
  const gw = m ? Number(m[1]) : 640, gh = m ? Number(m[2]) : 480;
  const dw = Math.max(720, Math.min(1200, gw + 120));
  const dh = Math.max(480, Math.min(860, gh + 180));
  const html = `<div class="graph-viewer" data-facdrill="1" data-facmap="${esc(JSON.stringify(nameById))}" data-book="${esc(curBook || castObj.title || '')}">
      <div class="graph-tools">
        <button type="button" class="btn-ghost small" data-gzoom="out" title="缩小">－</button>
        <span id="gzoom_val" class="hint mono">100%</span>
        <button type="button" class="btn-ghost small" data-gzoom="in" title="放大">＋</button>
        <button type="button" class="ibtn ibtn-sm" data-gzoom="fit" data-tip="适应窗口\n\n缩放到适应窗口" title="适应窗口" aria-label="适应窗口">${ICONS.target}</button>
        <button type="button" class="btn-ghost small" data-gzoom="100" title="恢复 100%">100%</button>
        <button type="button" class="ibtn ibtn-sm" data-greset="1" data-tip="重置布局\n\n清除本图手动拖动的位置，恢复自动布局" title="重置布局" aria-label="重置布局">${ICONS.refresh}</button>
        <span class="hint small">实线＝势力关系（边标关系词）· 虚线＝上级链 · 双击势力节点跳到「人物」页按该势力过滤成员 · Ctrl+滚轮缩放 · 按住拖动平移 · 单击势力节点只看其关系边，双击空白恢复 · 拖动势力框手动摆位（自动记住）</span>
      </div>
      <div class="g-src hidden" data-gsrc="mermaid">${svg}</div>
      <div class="cast-graph graph-stage" id="g_stage" data-gvariant="main">${svg}</div>
    </div>`;
  let drilled = '';
  await modal(`势力图 · ${curBook || castObj.title || ''}`, html, [
    { label: '关闭', value: 1, cls: 'btn-primary' },
  ], { width: dw, height: dh, script: 'graph_view', onEvent: (action, payload) => {
    if (action === 'facdrill') drilled = String((payload && payload.name) || '').trim();
  } });
  if (drilled) {
    castAffilFilter = drilled;
    showSub('nv', 'cast');
  }
}

function renderCastEditors() {
  const ptb = $('cast-people').querySelector('tbody');
  // CHG-013 T-002：钻取过滤——仅保留「当前故事日推导归属含该势力」的行；data-i 仍是 castPeople 全局下标
  const visP = castPeople
    .map((p, i) => ({ p, i }))
    .filter(({ p }) => peopleAffilMatch(castFacDerived, (p.name || '').trim(), castAffilFilter));
  ptb.innerHTML = visP.length
    ? visP
    .map(
      ({ p, i }) => {
        const affilTxt = facAffilText((p.name || '').trim());
        const hasEv = Array.isArray(p.affil) && p.affil.length > 0;
        const facExist = castFactions.length > 0;
        return `<tr data-pi="${i}" class="${castSelP.has(i) ? 'sel' : ''}${p.nrole ? ' ' + nrClass(p.nrole) : ''}">
      <td><span class="name-cell"><input data-pf="name" data-i="${i}" value="${esc(p.name)}">${p.nrole ? `<span class="nr-badge ${nrClass(p.nrole)}">${esc(p.nrole)}</span>` : ''}<button type="button" class="ibtn ibtn-sm cast-itembag-btn" data-itembag="${i}" title="跳到「装备栏」并选中 ${esc((p.name || '').trim() || 'TA')}" data-tip="装备栏跳转&#10;&#10;QCK-335：跳到「装备栏」子标签并选中该人物（占用格子＋非槽位携带区）">${ICONS.bag}</button></span></td>
      <td><input data-pf="sex" data-i="${i}" value="${esc(p.sex || '')}" placeholder="男/女"></td>
      <td><input data-pf="age" data-i="${i}" value="${esc(p.age)}" title="${esc(ageHint(p))}"></td>
      <td class="cast-affil" data-affil-row="${i}" title="双击跳到「势力」页并定位归属；点明细图标看归属事件明细；这一列由程序按当前故事日推导，不能直接改"><span class="affil-cell">${affilBtnShown(affilTxt, hasEv, facExist) ? `<button type="button" class="ibtn ibtn-sm cast-affil-btn" data-affil-btn="${i}" title="查看/补记归属事件" data-tip="查看/补记归属事件&#10;&#10;列出该人物的归属事件明细，并可手动记一笔">${ICONS.list}</button>` : ''}${affilTxt ? `<span class="affil-txt">${esc(affilTxt)}</span>` : '<span class=\"muted\">—</span>'}</span></td>
      <td><input data-pf="kinds" data-i="${i}" value="${esc(p.kinds)}"></td>
      <td class="nr-cell"><input type="text" list="nrole-dl" data-pf="nrole" data-i="${i}" value="${esc(p.nrole || '')}" title="叙事角色（对读者的叙事地位）：可选九词也可直接输入自定义词；改过即标人工，重推不覆盖，清空＝未标"></td>
      <td><input data-pf="aliases" data-i="${i}" value="${esc(p.aliases)}"></td>
      <td class="rel-pick"><div class="cast-rel-btns">
        <button type="button" class="cast-rel-btn${castRelPerson === (p.name || '').trim() && castRelRole === 'a' ? ' on' : ''}" data-rel-pick="a" data-i="${i}" title="以 ${esc((p.name || '').trim() || 'TA')} 为甲查看关系">为甲</button>
        <button type="button" class="cast-rel-btn${castRelPerson === (p.name || '').trim() && castRelRole === 'b' ? ' on' : ''}" data-rel-pick="b" data-i="${i}" title="以 ${esc((p.name || '').trim() || 'TA')} 为乙查看关系">为乙</button>
      </div></td>
      <td class="ck"><input type="checkbox" data-pf="generic" data-i="${i}" ${p.generic ? 'checked' : ''}></td></tr>`;
      }
    )
    .join('')
    : `<tr><td colspan="9" class="empty">归属＝${esc(castAffilFilter)}：当前故事日下没有成员属于这个势力；清除过滤可看全表</td></tr>`;
  ptb.querySelectorAll('input').forEach((inp) =>
    inp.addEventListener('change', () => {
      const i = Number(inp.dataset.i);
      const f = inp.dataset.pf;
      const prev = castPeople[i][f];
      if (f === 'generic') {
        if (inp.checked === !!prev) return; // QCK-304：勾选项无实质改动不置脏
        castPeople[i][f] = inp.checked;
        setPeopleDirty();
        return;
      }
      const oldVal = (prev || '').trim();
      const t = inp.value.trim();
      if (t !== inp.value) inp.value = t; // QCK-304：尾随空格回写输入框
      if (t === (prev || '')) return; // 与内存现值相同：不置脏
      if (f === 'nrole') return; // QCK-332：nrole 走专属组合框提交（带 manual 旗与重渲染）
      castPeople[i][f] = t;
      if (f === 'name' && castRelPerson === oldVal) castRelPerson = t;
      setPeopleDirty();
    })
  );
  // QCK-332：可编辑组合框——change＋blur 提交（trim 后与加载值比较，有变才写原词＋manual 置真＋置脏＋重渲染；空串＝删字段）
  const commitNrole = (inp) => {
    const i = Number(inp.dataset.i);
    const row = castPeople[i];
    if (!row) return;
    const val = String(inp.value || '').trim();
    if (val === (row.nrole || '')) return;
    row.nrole = val; // 空串＝未标；自定义词原词保留
    row.nroleManual = true;
    setPeopleDirty();
    renderCastEditors(); // 行底色与徽标随改即变
  };
  ptb.querySelectorAll('input[data-pf="nrole"]').forEach((inp) => {
    inp.addEventListener('change', () => commitNrole(inp));
    inp.addEventListener('blur', () => commitNrole(inp));
  });
  ptb.querySelectorAll('[data-affil-btn]').forEach((btn) =>
    btn.addEventListener('click', (ev) => {
      ev.stopPropagation();
      openAffilModal(Number(btn.dataset.affilBtn));
    })
  );
  // QCK-335：名字格「包」按钮改落「装备栏」子标签并选中该人物（物品页降二级入口）
  ptb.querySelectorAll('[data-itembag]').forEach((btn) =>
    btn.addEventListener('click', (ev) => {
      ev.stopPropagation();
      const p = castPeople[Number(btn.dataset.itembag)];
      const nm = ((p && p.name) || '').trim();
      if (!nm) return toast('这个人物还没有名字：先填名字再背包跳转', false);
      jumpToSlotsPerson(nm);
    })
  );
  ptb.querySelectorAll('[data-affil-row]').forEach((td) =>
    td.addEventListener('dblclick', (ev) => {
      ev.stopPropagation();
      jumpFactionTab(Number(td.dataset.affilRow));
    })
  );
  ptb.querySelectorAll('[data-rel-pick]').forEach((btn) =>
    btn.addEventListener('click', (ev) => {
      ev.stopPropagation();
      const i = Number(btn.dataset.i);
      const p = castPeople[i];
      castRelPerson = ((p && p.name) || '').trim();
      castRelRole = btn.dataset.relPick === 'b' ? 'b' : 'a';
      castSelE = new Set();
      renderCastEditors();
    })
  );
  ptb.querySelectorAll('tr').forEach((tr) => {
    tr.addEventListener('click', (ev) => {
      if (ev.target.tagName === 'INPUT' || ev.target.tagName === 'SELECT') return;
      const i = Number(tr.dataset.pi);
      if (ev.ctrlKey || ev.metaKey) {
        if (castSelP.has(i)) castSelP.delete(i);
        else castSelP.add(i);
      } else {
        castSelP = new Set([i]);
      }
      renderCastEditors();
    });
    tr.addEventListener('dblclick', (ev) => {
      if (ev.target.tagName === 'INPUT') return;
      const p = castPeople[Number(tr.dataset.pi)];
      castRelPerson = ((p && p.name) || '').trim();
      castRelRole = 'a';
      castSelE = new Set();
      renderCastEditors();
    });
  });
  $('cast-people-note').textContent =
    (castAffilFilter ? `${visP.length}/${castPeople.length} 人 · 归属＝${castAffilFilter} 过滤中` : `${castPeople.length} 人`) +
    (castSelP.size ? ` · 选中 ${castSelP.size}` : '');
  // CHG-013 T-002：过滤条显示与清除；过滤中人物行增删禁用（口径同物品背包过滤）
  const afbar = $('cast-affil-filter');
  if (afbar) {
    afbar.classList.toggle('hidden', !castAffilFilter);
    if (castAffilFilter) $('cast-affil-filter-name').textContent = castAffilFilter;
  }
  const afClear = $('cast-affil-filter-clear');
  if (afClear && !afClear.dataset.wired) {
    afClear.dataset.wired = '1';
    afClear.addEventListener('click', () => {
      castAffilFilter = '';
      renderCastEditors();
    });
  }
  document.querySelectorAll('[data-castrow="padd"],[data-castrow="pdel"]').forEach((b) => {
    b.disabled = !!castAffilFilter;
    b.title = castAffilFilter ? '先清除归属过滤再操作行' : '';
  });
  if (castRelPerson && !castPeople.some((p) => (p.name || '').trim() === castRelPerson)) {
    castRelPerson = (castPeople[0] && (castPeople[0].name || '').trim()) || '';
    castRelRole = 'a';
  }
  if (castRelRole !== 'b') castRelRole = 'a';
  // 当前人物固定到甲或乙位置；为乙时把当前人物放到乙列
  const visEdges = castEdges
    .map((e, i) => {
      if (!castRelPerson) return { e, i, rev: false };
      const a = (e.a || '').trim();
      const b = (e.b || '').trim();
      if (a !== castRelPerson && b !== castRelPerson) return null;
      const rev = castRelRole === 'b' ? a === castRelPerson : b === castRelPerson;
      return { e, i, rev };
    })
    .filter(Boolean);
  // 按无序对分组：主行只带 ▶/▼ 箭头（单层对也有），展开后显示第二/三层子行＋末尾提示行（＋号补层）。
  // 归组用原始 e.a/e.b（与为甲/为乙的显示方向无关），保证同一对无论方向都进同组。
  const pairKey = (e) => {
    const a = (e.a || '').trim();
    const b = (e.b || '').trim();
    if (!a || !b) return null; // 任一名为空的行不并组，各自独立
    return a <= b ? a + '␟' + b : b + '␟' + a;
  };
  const groups = new Map();
  for (const v of visEdges) {
    const k = pairKey(v.e);
    const gk = k === null ? 'solo:' + v.i : k;
    if (!groups.has(gk)) groups.set(gk, []);
    groups.get(gk).push(v);
  }
  for (const arr of groups.values()) arr.sort((x, y) => x.e.layer - y.e.layer); // 稳定排序：层升序、同层保持原序
  const edgeRow = ({ e, i, rev }, expKey, isSub) => {
    const va = rev ? e.b : e.a;
    const var_ = rev ? e.br : e.ar;
    const vb = rev ? e.a : e.b;
    const vbr = rev ? e.ar : e.br;
    const vaa = rev ? e.ba : e.aa;
    const layer = castLayerClamp(e.layer);
    const expanded = expKey !== null && castExpandedPairs.has(expKey);
    // QCK-280：真实对主行（含单层对）一律给 ▶/▼ 下拉箭头；＋ 不在主行，在展开后的提示行上。
    const lead = isSub
      ? '<span class="cast-submark" title="第二/第三关系子行">└</span>'
      : expKey !== null
        ? `<button type="button" class="cast-exp-btn" data-exp="${esc(expKey)}" title="${expanded ? '收起第二层关系' : '展开查看／添加第二层关系'}">${expanded ? '▼' : '▶'}</button>`
        : '';
    const layerSel = `<select data-ef="layer" data-i="${i}" class="layer-sel" title="关系层：1第一/2第二/3第三">${[1, 2, 3]
      .map((n) => `<option value="${n}"${n === layer ? ' selected' : ''}>${n}</option>`)
      .join('')}</select>`;
    const cls = [isSub ? 'cast-subrow' : '', castSelE.has(i) ? 'sel' : ''].filter(Boolean).join(' ');
    return `<tr data-ei="${i}" data-rev="${rev ? 1 : 0}"${cls ? ` class="${cls}"` : ''}>
      <td class="cast-ea${lead ? ' has-lead' : ''}">${lead}<input data-ef="a" data-i="${i}" value="${esc(va)}"></td>
      <td><input data-ef="ar" data-i="${i}" value="${esc(var_)}"></td>
      <td><input data-ef="b" data-i="${i}" value="${esc(vb)}"></td>
      <td><input data-ef="br" data-i="${i}" value="${esc(vbr)}"></td>
      <td class="cast-erel"><input data-ef="rel" data-i="${i}" value="${esc(e.rel)}">${layerSel}</td>
      <td><input data-ef="aa" data-i="${i}" value="${esc(vaa)}"></td></tr>`;
  };
  const rows = [];
  for (const [gk, arr] of groups) {
    const key = gk.startsWith('solo:') ? null : gk;
    if (key === null) {
      rows.push(edgeRow(arr[0], null, false)); // solo 行：无箭头、无展开区
      continue;
    }
    rows.push(edgeRow(arr[0], key, false));
    // QCK-280：展开态＝已有子行在上、提示行永远沉底；收起时子行与提示行都不渲染。
    if (castExpandedPairs.has(key)) {
      for (const v of arr.slice(1)) rows.push(edgeRow(v, null, true));
      rows.push(
        `<tr class="cast-addrow"><td colspan="6"><button type="button" class="cast-exp-btn cast-addlayer" data-addlayer="${arr[0].i}" title="添加一行第二层关系">＋</button><span class="cast-addhint">点击＋号添加一行第二层关系</span></td></tr>`,
      );
    }
  }
  const etb = $('cast-edges').querySelector('tbody');
  etb.innerHTML = rows.length
    ? rows.join('')
    : `<tr><td colspan="6" class="empty">${castRelPerson ? `${esc(castRelPerson)} 作为${castRelRole === 'b' ? '乙' : '甲'}还没有关系；点人物表「为甲／为乙」切换` : '没有关系'}</td></tr>`;
  etb.querySelectorAll('input').forEach((inp) =>
    inp.addEventListener('change', () => {
      const i = Number(inp.dataset.i);
      const rev = inp.closest('tr') && inp.closest('tr').dataset.rev === '1';
      const f = inp.dataset.ef;
      const dst = !rev
        ? f
        : f === 'a' ? 'b' : f === 'ar' ? 'br' : f === 'b' ? 'a' : f === 'br' ? 'ar' : f === 'aa' ? 'ba' : f;
      const t = inp.value.trim();
      if (t !== inp.value) inp.value = t; // QCK-304：尾随空格回写输入框
      if (t === (castEdges[i][dst] || '')) return; // 无实质改动不置脏
      castEdges[i][dst] = t;
      setEdgesDirty();
    })
  );
  etb.querySelectorAll('select[data-ef="layer"]').forEach((sel) =>
    sel.addEventListener('change', () => {
      const i = Number(sel.dataset.i);
      castEdges[i].layer = castLayerClamp(sel.value);
      setEdgesDirty();
      renderCastEditors(); // 改层后重新分组排序
    })
  );
  etb.querySelectorAll('button[data-exp]').forEach((btn) =>
    btn.addEventListener('click', (ev) => {
      ev.stopPropagation();
      const k = btn.dataset.exp;
      if (castExpandedPairs.has(k)) castExpandedPairs.delete(k);
      else castExpandedPairs.add(k);
      renderCastEditors();
    })
  );
  // QCK-280 提示行「＋」：用主行底层规范方向 e.a/e.b（非显示 rev 方向）新建一条更高层边并展开该对。
  etb.querySelectorAll('button[data-addlayer]').forEach((btn) =>
    btn.addEventListener('click', (ev) => {
      ev.stopPropagation();
      const i = Number(btn.dataset.addlayer);
      const base = castEdges[i];
      if (!base) return;
      const k = pairKey(base);
      if (k === null) return;
      let maxLayer = 0;
      for (const x of castEdges) {
        if (pairKey(x) === k) maxLayer = Math.max(maxLayer, castLayerClamp(x.layer));
      }
      castEdges.push({
        a: base.a,
        b: base.b,
        ar: '',
        br: '',
        rel: '',
        aa: '',
        ba: '',
        layer: Math.min(maxLayer + 1, 3),
        orig: {},
      });
      castExpandedPairs.add(k);
      setEdgesDirty();
      renderCastEditors();
      const inp = etb.querySelector(`tr[data-ei="${castEdges.length - 1}"] input[data-ef="rel"]`);
      if (inp) inp.focus();
    })
  );
  etb.querySelectorAll('tr[data-ei]').forEach((tr) =>
    tr.addEventListener('click', (ev) => {
      if (['INPUT', 'SELECT', 'BUTTON', 'OPTION'].includes(ev.target.tagName)) return;
      const i = Number(tr.dataset.ei);
      if (ev.ctrlKey || ev.metaKey) {
        if (castSelE.has(i)) castSelE.delete(i);
        else castSelE.add(i);
      } else castSelE = new Set([i]);
      renderCastEditors();
    })
  );
  $('cast-edges-note').textContent =
    `${castRelPerson ? '当前：' + castRelPerson + (castRelRole === 'b' ? ' 为乙' : ' 为甲') : '全部'} · 显示 ${visEdges.length}/${castEdges.length} 条关系` +
    (castSelE.size ? ` · 选中 ${castSelE.size}` : '') +
    ' · 人物表点「为甲／为乙」切换';
  renderFactionEditors();
  syncCastSaveStatus();
}

// ---------------------------------------------------------------- CHG-008 T-005：势力面板

// 势力名归一表：标准名＋别称 -> 标准名（口径同 core faction_canon，机械匹配不做语义）。
function facCanonMap() {
  const m = {};
  for (const f of castFactions) {
    const std = (f.name || '').trim();
    if (!std || m[std]) continue;
    m[std] = std;
    for (const al of splitList(f.aliases)) if (!m[al]) m[al] = std;
  }
  return m;
}

// 上级链（自顶向下、防环）：直接上级在前一行的基础上向上溯。
function facParentChain(std, canon) {
  const chain = [];
  const seen = new Set([std]);
  let cur = std;
  for (let hop = 0; hop < 16; hop++) {
    const row = castFactions.find((f) => (f.name || '').trim() === cur);
    const p = ((row && row.parent) || '').trim();
    const stdp = p ? canon[p] || p : '';
    if (!stdp || seen.has(stdp)) break;
    chain.unshift(stdp);
    seen.add(stdp);
    cur = stdp;
  }
  return chain;
}

// 归属一行式：标准名（类型·上级链）；类型与上级链都空时只给标准名。
function facAffilText(name) {
  const list = Array.isArray(castFacDerived[name]) ? castFacDerived[name] : [];
  if (!list.length) return '';
  const canon = facCanonMap();
  return list
    .map((std) => {
      const row = castFactions.find((f) => (f.name || '').trim() === std);
      const type = ((row && row.type) || '').trim();
      const chain = facParentChain(std, canon);
      const bits = [type, ...chain].filter(Boolean);
      return bits.length ? `${std}（${bits.join('·')}）` : std;
    })
    .join('、');
}

// 本地折叠归属事件（口径同 core affil_current：day>0 按(日,章)；缺日有章按章；全缺垫底）。
function affilSortKey(ev, idx) {
  const day = Number(ev && ev.day) || 0;
  const no = Number(ev && ev.no) || 0;
  if (day > 0) return [0, day, no, idx];
  if (no > 0) return [1, no, 0, idx];
  return [2, 0, 0, idx];
}
function foldAffilLocal(evs) {
  const t = affilSortKey({ day: castFacClock.day, no: castFacClock.no }, 0);
  const cmp = (a, b) => a[0] - b[0] || a[1] - b[1] || a[2] - b[2] || a[3] - b[3];
  const cmp3 = (a, b) => a[0] - b[0] || a[1] - b[1] || a[2] - b[2];
  const sorted = (evs || []).map((e, i) => ({ e, k: affilSortKey(e, i) })).sort((x, y) => cmp(x.k, y.k));
  const member = [];
  for (const { e, k } of sorted) {
    if (cmp3(k, t) > 0) break;
    const f = String((e && e.f) || '').trim();
    if (!f) continue;
    const act = String((e && e.act) || '').trim();
    if (act === '加入') {
      if (!member.includes(f)) member.push(f);
    } else if (act === '退出') {
      const pos = member.indexOf(f);
      if (pos >= 0) member.splice(pos, 1);
    }
  }
  return member;
}

const splitCues = (s) => String(s || '').split(/[｜|\n]+/).map((x) => x.trim()).filter(Boolean);

// QCK-299：双击人表归属格 → 跳「势力」页签、选中并滚动到该人物第一个归属所在行；无归属不跳不报错。
function jumpFactionTab(i) {
  const p = castPeople[i];
  const name = p ? (p.name || '').trim() : '';
  const list = name && Array.isArray(castFacDerived[name]) ? castFacDerived[name] : [];
  if (!list.length) return;
  showSub('nv', 'fac');
  const idx = castFactions.findIndex((f) => (f.name || '').trim() === list[0]);
  if (idx < 0) return;
  castSelF = new Set([idx]);
  renderFactionEditors();
  const row = document.querySelector(`#cast-factions tbody tr[data-fi="${idx}"]`);
  if (row) row.scrollIntoView({ block: 'center' });
}

// CHG-015 T-002：势力关系表独立渲染——行首 ▶/▼ 展开依据（只读展开区）、行尾垃圾桶删本行；选中/双击钻取保留
function renderFedgeTable() {
  const etb = $('cast-fedges').querySelector('tbody');
  if (!etb) return;
  etb.innerHTML = castFedges.length
    ? castFedges
        .map((e, i) => {
          const expanded = castFedgeExpanded.has(i);
          const cues = String(e.cues || '').split('｜').map((x) => x.trim()).filter(Boolean);
          const cueHtml = cues.length
            ? cues.map((c) => `<div class="cast-fcue-item">${esc(c)}</div>`).join('')
            : '<span class="muted">没有依据</span>';
          return `<tr data-fei="${i}" class="${castSelFE.has(i) ? 'sel' : ''}">
      <td class="cast-flead"><button type="button" class="cast-exp-btn" data-fexp="${i}" title="${expanded ? '收起依据' : '展开查看该行依据'}">${expanded ? '▼' : '▶'}</button></td>
      <td><input data-fef="a" data-i="${i}" value="${esc(e.a)}" placeholder="势力甲"></td>
      <td><input data-fef="b" data-i="${i}" value="${esc(e.b)}" placeholder="势力乙"></td>
      <td><input data-fef="rel" data-i="${i}" value="${esc(e.rel)}" placeholder="关系词"></td>
      <td><input data-fef="cues" data-i="${i}" value="${esc(e.cues || '')}" placeholder="依据原文（多条用｜隔开）"></td>
      <td class="cast-fops"><button type="button" class="ibtn ibtn-sm ibtn-danger cast-fedel-btn" data-fedel="${i}" title="删除本行势力关系" data-tip="删除本行势力关系&#10;&#10;等价于选中该行再点表头「删选中势力关系」；改动自动落盘">${ICONS.del}</button></td></tr>` + (expanded ? `<tr class="cast-subrow"><td colspan="6" class="cast-fcue">${cueHtml}</td></tr>` : '');
        })
        .join('')
    : '<tr><td colspan="6" class="empty">还没有势力关系；点「加一条势力关系」建第一行</td></tr>';
  etb.querySelectorAll('input').forEach((inp) =>
    inp.addEventListener('change', () => {
      const row = castFedges[Number(inp.dataset.i)];
      const f = inp.dataset.fef;
      const t = inp.value.trim();
      if (t !== inp.value) inp.value = t; // QCK-304：尾随空格回写输入框
      if (t === (row[f] || '')) return; // 无实质改动不置脏
      row[f] = t;
      setFacDirty();
    })
  );
  etb.querySelectorAll('tr[data-fei]').forEach((tr) =>
    tr.addEventListener('click', (ev) => {
      if (['INPUT', 'SELECT', 'BUTTON', 'OPTION'].includes(ev.target.tagName)) return;
      const i = Number(tr.dataset.fei);
      if (ev.ctrlKey || ev.metaKey) {
        if (castSelFE.has(i)) castSelFE.delete(i);
        else castSelFE.add(i);
      } else castSelFE = new Set([i]);
      renderCastEditors();
    })
  );
  // CHG-013 T-002：双击势力关系行按甲方势力钻取成员（标准名归一口径同删势力预告）
  etb.querySelectorAll('tr[data-fei]').forEach((tr) =>
    tr.addEventListener('dblclick', (ev) => {
      if (['INPUT', 'SELECT', 'BUTTON', 'OPTION'].includes(ev.target.tagName)) return;
      const e = castFedges[Number(tr.dataset.fei)];
      if (!e) return;
      const canon = facCanonMap();
      const t = String(e.a || '').trim();
      drillToFactionMembers(canon[t] || t);
    })
  );
  // CHG-015 T-002：行首展开箭头——只重渲 fedges 表
  etb.querySelectorAll('button[data-fexp]').forEach((btn) =>
    btn.addEventListener('click', (ev) => {
      ev.stopPropagation();
      castFedgeExpanded = fedgeToggleExpanded(castFedgeExpanded, Number(btn.dataset.fexp));
      renderFedgeTable();
    })
  );
  // CHG-015 T-002：行尾垃圾桶——删本行（无需先选中），选中/展开集同步前移
  etb.querySelectorAll('button[data-fedel]').forEach((btn) =>
    btn.addEventListener('click', (ev) => {
      ev.stopPropagation();
      const i = Number(btn.dataset.fedel);
      if (!castFedges[i]) return;
      // 口径＝选中该行再点表头「删选中势力关系」（无二次确认，走置脏＋自动保存）
      const r = fedgeRemoveRow(castFedges, castSelFE, castFedgeExpanded, i);
      castFedges = r.fedges;
      castSelFE = r.selFE;
      castFedgeExpanded = r.expanded;
      setFacDirty();
      renderFactionEditors();
    })
  );
}

// CHG-033 势力语义去重（模型判＋未绑闸＋去重后才绑）：状态刷新、确认弹框、作业等待。
async function refreshFactionDedupState() {
  if (!castFile) return null;
  const st = await call('faction_dedup_state', { file: castFile }).catch(() => null);
  if (!st || !st.ok) return null;
  fdPending = !!st.has_pending;
  fdGroups = st.groups || [];
  fdNewPeople = (Number(st.new_people_n) || 0) > 0;
  if (typeof renderFactionEditors === 'function') renderFactionEditors();
  return st;
}

async function openFactionDedupModal(groups) {
  if (!groups || !groups.length) return toast('没有待确认的去重组', false);
  const rows = groups
    .map(
      (g, i) => `<tr><td class="ctr"><input type="checkbox" class="fdg-pick" data-g="${i}" checked></td>
      <td>${esc(g.std || '')}</td><td>${esc((g.merged || []).join('、'))}</td><td class="muted">${esc(g.why || '')}</td></tr>`
    )
    .join('');
  const html =
    `<p class="muted small">模型判定下列势力疑似「异名同势力」（语义判断交模型，合并只按勾选机械执行；确认前一个字节都不落盘）。</p>` +
    `<div class="table-wrap"><table><thead><tr><th class="ctr">选</th><th>标准名（保留）</th><th>被并名（进别称列）</th><th>依据</th></tr></thead><tbody>${rows}</tbody></table></div>`;
  const res = await modal(
    '势力去重确认',
    html,
    [
      { label: '关闭', value: { act: 'close' }, cls: 'btn-ghost' },
      { label: '全部拒绝', value: { act: 'reject' }, cls: 'btn-danger' },
      fdNewPeople
        ? { label: '合并所选并绑定', value: { act: 'apply' }, cls: 'btn-primary', collectKind: 'fdgroups' }
        : { label: '合并所选', value: { act: 'apply' }, cls: 'btn-primary', collectKind: 'fdgroups' },
    ],
    { width: 780, height: 520 }
  );
  if (!res || !res.act || res.act === 'close') return;
  if (res.act === 'reject') {
    if (!(await confirmBox('全部拒绝', '这组疑似重复都不合并：势力表原样保留' + (fdNewPeople ? '，人物归属按未合并表照绑' : '') + '。确定？'))) return;
    const rr = await call('faction_dedup_apply', { file: castFile, approved: [], reject_all: true });
    toast(rr.msg, rr.ok);
    if (rr.ok) await loadCastFile(castFile);
    return;
  }
  const idx = Array.isArray(res.idx) ? res.idx : Array.isArray(res) ? res : [];
  if (!idx.length) return toast('一组都没勾，没合并；要全部不并点「全部拒绝」', false);
  const rr = await call('faction_dedup_apply', { file: castFile, approved: idx, reject_all: false });
  toast(rr.msg, rr.ok);
  if (rr.ok) await loadCastFile(castFile);
}

function chg033WaitNovelIdle(timeoutMs) {
  return new Promise((resolve) => {
    const t0 = Date.now();
    const timer = setInterval(async () => {
      let js = null;
      try { js = await call('novel_job_status', {}); } catch (e) {}
      if (!js || (!js.busy && js.last && js.last.kind === 'novel:faction_dedup_scan')) {
        clearInterval(timer);
        resolve(js || { last: {} });
      } else if (Date.now() - t0 > timeoutMs) {
        clearInterval(timer);
        resolve({ timeout: true, last: {} });
      }
    }, 800);
  });
}

function renderFactionEditors() {
  const ftb = $('cast-factions').querySelector('tbody');
  ftb.innerHTML = castFactions.length
    ? castFactions
        .map(
          (f, i) => `<tr data-fi="${i}" class="${castSelF.has(i) ? 'sel' : ''}">
      <td><input data-ff="name" data-i="${i}" value="${esc(f.name)}" placeholder="势力名"></td>
      <td><input data-ff="aliases" data-i="${i}" value="${esc(f.aliases || '')}" placeholder="别称、隔开"></td>
      <td><input data-ff="type" data-i="${i}" value="${esc(f.type || '')}" placeholder="类型"></td>
      <td><input data-ff="parent" data-i="${i}" value="${esc(f.parent || '')}" placeholder="上级势力（可空）"></td>
      <td><input data-ff="desc" data-i="${i}" value="${esc(f.desc || '')}" placeholder="描述"></td>
      <td><input data-ff="cues" data-i="${i}" value="${esc(f.cues || '')}" placeholder="依据原文（多条用｜隔开）"></td>
      <td class="ctr"><button type="button" class="ibtn ibtn-sm nr-star${f.important ? ' on' : ''}" data-fstar="${i}" title="${f.important ? '取消主要势力星标' : '标为主要势力（保存后注入声明与势力图金星标）'}">★</button></td></tr>`
        )
        .join('')
    : `<tr><td colspan="7" class="empty">${castFacExists ? '势力表还是空的；点「加一个势力」建第一行' : '还没建势力表：点「加一个势力」加行，保存后即建表'}</td></tr>`;
  ftb.querySelectorAll('input').forEach((inp) =>
    inp.addEventListener('change', () => {
      const row = castFactions[Number(inp.dataset.i)];
      const f = inp.dataset.ff;
      const t = inp.value.trim();
      if (t !== inp.value) inp.value = t; // QCK-304：尾随空格回写输入框
      if (t === (row[f] || '')) return; // 无实质改动不置脏、不重刷
      row[f] = t;
      setFacDirty();
      // 改标准名/别称会牵动归属列展示与上级链，轻量重刷两表
      renderCastEditors();
    })
  );
  // QCK-331：主要势力星标切换（落盘 important；推理轮只填空缺不覆盖手点的星）
  ftb.querySelectorAll('[data-fstar]').forEach((btn) =>
    btn.addEventListener('click', (ev) => {
      ev.stopPropagation();
      const row = castFactions[Number(btn.dataset.fstar)];
      if (!row) return;
      row.important = !row.important;
      setFacDirty();
      renderFactionEditors();
    })
  );
  ftb.querySelectorAll('tr[data-fi]').forEach((tr) =>
    tr.addEventListener('click', (ev) => {
      if (['INPUT', 'SELECT', 'BUTTON', 'OPTION'].includes(ev.target.tagName)) return;
      const i = Number(tr.dataset.fi);
      if (ev.ctrlKey || ev.metaKey) {
        if (castSelF.has(i)) castSelF.delete(i);
        else castSelF.add(i);
      } else castSelF = new Set([i]);
      renderCastEditors();
    })
  );
  // CHG-013 T-002：双击势力行钻取成员
  ftb.querySelectorAll('tr[data-fi]').forEach((tr) =>
    tr.addEventListener('dblclick', (ev) => {
      if (['INPUT', 'SELECT', 'BUTTON', 'OPTION'].includes(ev.target.tagName)) return;
      drillToFactionMembers(castFactions[Number(tr.dataset.fi)] && castFactions[Number(tr.dataset.fi)].name);
    })
  );
  renderFedgeTable();
  const noteInp = $('cast-fac-desc');
  if (noteInp && document.activeElement !== noteInp) noteInp.value = castFacNote;
  if (noteInp && !noteInp.dataset.wired) {
    noteInp.dataset.wired = '1';
    noteInp.addEventListener('change', () => {
      castFacNote = noteInp.value;
      castFacNoteDirty = true;
      setFacDirty();
    });
  }
  const facN = castFactions.filter((f) => (f.name || '').trim()).length;
  $('cast-fac-note').textContent =
    `${facN} 个势力 / ${castFedges.length} 条势力关系` +
    (castFacExists ? '' : ' · 还没建势力表（加行保存即建）') +
    (castSelF.size ? ` · 选中 ${castSelF.size}` : '') +
    (castFacWarnings.length ? ` · 提示 ${castFacWarnings.length} 条` : '');
  $('cast-fac-note').title = castFacWarnings.join('\\n') || '势力表随人物表一起保存；改前程序自动双留底';
  // QCK-299：空态提示——还没建势力表文件时在「势力」页顶部提示，建表后隐藏
  const emptyHint = $('cast-fac-empty-hint');
  if (emptyHint) emptyHint.classList.toggle('hidden', !!castFacExists);
  // CHG-033：去重提案徽标行——pending 存在时顶部提示（归属绑定已暂停）
  const dedupHint = $('cast-fac-dedup-hint');
  if (dedupHint) {
    dedupHint.classList.toggle('hidden', !fdPending);
    const dn = $('cast-fac-dedup-n');
    if (dn) dn.textContent = String(fdGroups.length);
  }
  syncFacGraphBtn();
  syncCastSaveStatus();
}

// CHG-012 T-004：cast_view 物品扩展块入内存（行对象留 orig 兜底未被前端承载的键）。
// reset=true（整表重载）清空脏旗与背包过滤；保存后回填（reset=false）只刷新盘上口径，保留过滤。
function applyItemsBlock(r, reset) {
  castItemsRaw = r.items || [];
  castItems = castItemsRaw.map((it) => ({
    orig: it,
    name: it.name || '',
    cat: it.cat || '',
    grade: it.grade || '',
    qty: Number(it.qty0) || 0,
    state: it.state0 || '',
    where: it.where0 || '',
    holders: (it.holders || []).join('、'),
    ownerType: (it.owner && it.owner.type) || '',
    ownerName: (it.owner && it.owner.name) || '',
    desc: it.desc || '',
    pos: it.pos || '普通',
    rank: Number(it.rank) || 0,
    note: it.note || '',
    slot: (it.slot || '').trim(), // QCK-335：槽位注记（受控词表＝现有槽位名，空＝非槽位携带）
    events: Array.isArray(it.events) ? it.events.map((e) => e) : [],
  }));
  castItemsCurrent = r.items_current || [];
  castItemsExists = !!r.items_exists;
  castItemsNote = r.items_note || '';
  castItemsWarnings = r.items_warnings || [];
  castItemsOwnerRecheck = r.items_owner_recheck || [];
  if (reset) {
    castItemsNoteDirty = false;
    itemsDirty = false;
    itemsBagFilter = '';
    castSelI = new Set();
  } else {
    castItemsNoteDirty = false;
    itemsDirty = false;
  }
}

// 背包过滤命中判定：盘上持有者∪编辑串持有者含过滤名（编辑未保存也能过滤到）。
function itemMatchesBag(it, i) {
  if (!itemsBagFilter) return true;
  const raw = castItemsCurrent[i] && Array.isArray(castItemsCurrent[i].holders) ? castItemsCurrent[i].holders : [];
  const hs = splitList(it.holders);
  return hs.includes(itemsBagFilter) || raw.includes(itemsBagFilter);
}

// 词表下拉：词表外现值也保显（保存时由 core 落回并记备注）。
function itemSel(field, i, val, list, hint) {
  const opts = list.includes(val) ? list : [val, ...list];
  return `<select data-if="${field}" data-i="${i}" title="${hint}">${opts
    .map((x) => `<option value="${esc(x)}"${x === val ? ' selected' : ''}>${esc(x || '（空）')}</option>`)
    .join('')}</select>`;
}

function renderItemRow(it, i, withRank) {
  const sel = withRank ? `<td><input data-if="rank" data-i="${i}" type="number" min="1" value="${it.rank || ''}" title="贯穿器物排名（数字，重复由程序补序）"></td>` : '';
  // QCK-335：占用人物回链（slot_occ 反查）→ 切装备栏选中该人物
  const occWho = slotOccupantsOf(it.name);
  const occBtn = occWho.length
    ? `<button type="button" class="ibtn ibtn-sm cast-itemocc-btn" data-itemocc="${i}" title="占用：${esc(occWho.join('、'))}｜切到装备栏并选中${esc(occWho[0])}" data-tip="占用人物回链&#10;&#10;该物品当前被 ${esc(occWho.join('、'))} 占用：点击切到「装备栏」并选中${esc(occWho[0])}">${ICONS.bag}</button>`
    : '';
  return `<tr data-ii="${i}" class="${castSelI.has(i) ? 'sel' : ''}">
      ${sel}<td><span class="name-cell"><button type="button" class="ibtn ibtn-sm cast-item-modal-btn" data-itemmodal="${i}" title="查看事件明细／记一笔" data-tip="查看事件明细／记一笔&#10;&#10;打开该物品的账本：事件流水与手动记一笔">${ICONS.ledger}</button><input data-if="name" data-i="${i}" value="${esc(it.name)}" placeholder="物品名">${occBtn}</span></td>
      <td>${itemSel('cat', i, it.cat, ITEM_CATS_UI, '类目（词表外的词保存时落回「其他」并记备注）')}</td>
      <td><input data-if="grade" data-i="${i}" value="${esc(it.grade || '')}" placeholder="品级（自由文本）"></td>
      <td><input data-if="qty" data-i="${i}" type="number" min="0" value="${it.qty}" title="数量基值；当前数量＝基值＋事件折叠（点「明」看）"></td>
      <td>${itemSel('where', i, it.where, ITEM_WHERES_UI, '所在基值（词表外落回「在外」并记备注）；当前所在由事件折叠') }</td>
      <td>${itemSel('state', i, it.state, ITEM_STATES_UI, '状态基值；词表外原词照记（状态允许书内自造词）；当前状态由事件折叠') }</td>
      <td><input data-if="holders" data-i="${i}" value="${esc(it.holders || '')}" placeholder="人物标准名，、隔开"></td>
      <td class="cast-item-owner"><select data-if="ownerType" data-i="${i}" title="归属人类型：持有者的配偶/主人方为归属人；暂时持有不改归属"><option value=""${!it.ownerType ? ' selected' : ''}>无</option><option value="person"${it.ownerType === 'person' ? ' selected' : ''}>人物</option><option value="faction"${it.ownerType === 'faction' ? ' selected' : ''}>势力</option></select><input data-if="ownerName" data-i="${i}" value="${esc(it.ownerName || '')}" placeholder="归属名（按类型对照表校验）"></td>
      <td><input data-if="desc" data-i="${i}" value="${esc(it.desc || '')}" placeholder="描述"></td>
      <td>${itemSel('pos', i, it.pos || '普通', ITEM_POS_UI, '书中定位：贯穿/重要＝整行注入，普通＝短行，可有可无＝不注入（词表外落回「普通」）')}</td>
      <td>${itemSel('slot', i, it.slot || '', slotNamesUi(), '槽位注记：只能从现有槽位名里选（受控词表，杜绝手滑造新名），空＝非槽位携带；保存后占用快照机械重算')}</td>
      <td><input data-if="note" data-i="${i}" value="${esc(it.note || '')}" placeholder="备注"></td></tr>`;
}

// 双表渲染：上表＝定位「贯穿」按排名升序（可编辑）；下表＝其余。过滤态下行操作按钮禁用。
function renderItemsEditors() {
  const ktb = $('cast-items-key') && $('cast-items-key').querySelector('tbody');
  const tb = $('cast-items') && $('cast-items').querySelector('tbody');
  if (!ktb || !tb) return;
  const idxKey = [];
  const idxRest = [];
  castItems.forEach((it, i) => {
    if (!itemMatchesBag(it, i)) return;
    (it.pos === '贯穿' ? idxKey : idxRest).push(i);
  });
  idxKey.sort((a, b) => (Number(castItems[a].rank) || 1e9) - (Number(castItems[b].rank) || 1e9) || a - b);
  const emptyKey = `<tr><td colspan="13" class="empty">${itemsBagFilter ? `持有者＝${esc(itemsBagFilter)} 的物品里没有定位「贯穿」的` : '没有定位=贯穿的重点器物：在「定位」列选「贯穿」即升入此表（排名可编辑）'}</td></tr>`;
  const emptyRest = `<tr><td colspan="12" class="empty">${castItems.length ? (itemsBagFilter ? `持有者＝${esc(itemsBagFilter)} 的物品里没有其余档；点上方过滤条 ✕ 看全表` : '其余物品都升入「重点器物」表了') : (castItemsExists ? '物品账还是空的；点「加一件物品」建第一行' : '还没建物品账：点「加一件物品」加行，保存后即建账（导入带模型时会自动提取）')}</td></tr>`;
  ktb.innerHTML = idxKey.length ? idxKey.map((i) => renderItemRow(castItems[i], i, true)).join('') : emptyKey;
  tb.innerHTML = idxRest.length ? idxRest.map((i) => renderItemRow(castItems[i], i, false)).join('') : emptyRest;
  [ktb, tb].forEach((b) => {
    b.querySelectorAll('[data-if]').forEach((inp) =>
      inp.addEventListener('change', () => {
        const i = Number(inp.dataset.i);
        const f = inp.dataset.if;
        const num = f === 'qty' || f === 'rank';
        let nv;
        if (num) nv = Number(inp.value) || 0; // 数字格不涉及尾随空格
        else {
          const t = inp.value.trim();
          if (t !== inp.value) inp.value = t; // QCK-304：尾随空格回写输入框
          nv = t;
        }
        if (nv === castItems[i][f]) return; // 无实质改动不置脏
        castItems[i][f] = nv;
        setItemsDirty();
        // 定位改动会换表；改名牵动过滤条与背包命中，轻量重刷
        if (f === 'pos' || f === 'name') renderItemsEditors();
      })
    );
    b.querySelectorAll('[data-itemmodal]').forEach((btn) =>
      btn.addEventListener('click', (ev) => {
        ev.stopPropagation();
        openItemModal(Number(btn.dataset.itemmodal));
      })
    );
    // QCK-335：占用人物回链——切装备栏并选中第一个占用人
    b.querySelectorAll('[data-itemocc]').forEach((btn) =>
      btn.addEventListener('click', (ev) => {
        ev.stopPropagation();
        const it = castItems[Number(btn.dataset.itemocc)];
        const who = slotOccupantsOf(it && it.name)[0];
        if (who) jumpToSlotsPerson(who);
        else toast('这件物品还没有占用记录（保存并重算后出现）', false);
      })
    );
    b.querySelectorAll('tr[data-ii]').forEach((tr) =>
      tr.addEventListener('click', (ev) => {
        if (['INPUT', 'SELECT', 'BUTTON', 'OPTION'].includes(ev.target.tagName)) return;
        const i = Number(tr.dataset.ii);
        if (ev.ctrlKey || ev.metaKey) {
          if (castSelI.has(i)) castSelI.delete(i);
          else castSelI.add(i);
        } else castSelI = new Set([i]);
        renderItemsEditors();
      })
    );
  });
  const nKey = castItems.filter((it) => it.pos === '贯穿').length;
  $('cast-items-note').textContent =
    `${castItems.length} 件 · 重点 ${nKey} 件` +
    (castItemsExists ? '' : ' · 还没建物品账（加行保存即建）') +
    (castSelI.size ? ` · 选中 ${castSelI.size}` : '') +
    (castItemsWarnings.length ? ` · 提示 ${castItemsWarnings.length} 条` : '') +
    (castItemsOwnerRecheck.length ? ` · 归属对账：${castItemsOwnerRecheck.length} 处类型与名字对不上（保存时会自动置空）` : '');
  $('cast-items-note').title =
    [...castItemsOwnerRecheck, ...castItemsWarnings].join('\n') || '物品账随人物表一起保存；改前程序自动留底';
  $('cast-items-note2').textContent = itemsBagFilter ? `过滤中：只显示持有者＝${itemsBagFilter} 的行` : `下表 ${castItems.length - nKey} 件`;
  // 过滤条
  const fbar = $('items-filter');
  if (fbar) {
    fbar.classList.toggle('hidden', !itemsBagFilter);
    if (itemsBagFilter) $('items-filter-name').textContent = itemsBagFilter;
  }
  // CHG-013 同款口径：过滤态下行增删禁用（悬停提示先清除过滤）
  document.querySelectorAll('[data-castrow="iadd"],[data-castrow="idel"]').forEach((b) => {
    b.disabled = !!itemsBagFilter;
    b.title = itemsBagFilter ? '先清除持有者过滤再操作行' : '';
  });
  const noteInp = $('cast-items-desc');
  if (noteInp && document.activeElement !== noteInp) noteInp.value = castItemsNote;
  if (noteInp && !noteInp.dataset.wired) {
    noteInp.dataset.wired = '1';
    noteInp.addEventListener('change', () => {
      castItemsNote = noteInp.value;
      castItemsNoteDirty = true;
      setItemsDirty();
    });
  }
  syncCastSaveStatus();
}

// ---------------------------------------------------------------- QCK-335 装备栏（两级一页）

// cast_view 槽位扩展块入内存（行对象留 orig 兜底未被前端承载的键）。
function applySlotsBlock(r, reset) {
  castSlots = (r.slots || []).map((sl) => ({
    orig: sl,
    name: sl.name || '',
    cap: Number(sl.cap) || 0,
    src: sl.src || '',
    note: sl.note || '',
    who: (sl.who || []).join('、'),
    man: sl.man === true,
  }));
  castSlotExc = (r.slot_exc || []).map((e) => ({
    orig: e, who: e.who || '', slot: e.slot || '', cap: Number(e.cap) || 0, man: e.man === true,
  }));
  castSlotOcc = (r.slot_occ || []).map((o) => ({
    orig: o, who: o.who || '', slot: o.slot || '', state: o.state || 'unknown', item: o.item || '', man: o.man === true,
  }));
  castSlotsExists = !!r.slots_exists;
  castSlotsNote = r.slots_note || '';
  castSlotsWarnings = r.slots_warnings || [];
  castSlotsViewText = r.slots_view_text || '';
  castSlotsPreview = r.slots_preview && typeof r.slots_preview === 'object' ? r.slots_preview : null;
  castSlotsNoteDirty = false;
  slotsDirty = false;
  if (reset) {
    slotsSel = new Set();
    slotsExcExpanded = new Set();
    if (!slotsPersonFilter) slotsPersonFilter = '';
  }
}

// 容量派生徽标（纯渲染，无独立开关字段）：1→互斥、>1→可共享 N、0→不限。
function slotCapBadge(cap) {
  const c = Number(cap) || 0;
  if (c === 1) return '<span class="slot-badge sb-one">互斥</span>';
  if (c > 1) return `<span class="slot-badge sb-many">可共享 ${c}</span>`;
  return '<span class="slot-badge sb-free">不限</span>';
}

function slotNamesUi() {
  return castSlots.map((sl) => (sl.name || '').trim()).filter(Boolean);
}

function setSlotsDirty() { slotsDirty = true; castDirty = true; syncCastSaveStatus(); scheduleAutoSave(); }

// 槽位定义载荷 {slots,exc,occ,note?}：行手改一律 man:true；后端对 man 行不覆盖。
function buildSlotsOut() {
  const rows = castSlots
    .filter((sl) => (sl.name || '').trim())
    .map((sl) => {
      const o = Object.assign({}, sl.orig || {});
      o.name = sl.name.trim();
      o.cap = Number(sl.cap) || 0;
      o.src = (sl.src || '').trim();
      o.note = (sl.note || '').trim();
      o.who = splitList(sl.who);
      if (sl.man) o.man = true;
      return o;
    });
  const exc = castSlotExc
    .filter((e) => (e.who || '').trim() && (e.slot || '').trim())
    .map((e) => {
      const o = Object.assign({}, e.orig || {});
      o.who = e.who.trim();
      o.slot = e.slot.trim();
      o.cap = Number(e.cap) || 0;
      if (e.man) o.man = true;
      return o;
    });
  const occ = castSlotOcc
    .filter((x) => (x.who || '').trim() && (x.slot || '').trim())
    .map((x) => {
      const o = Object.assign({}, x.orig || {});
      o.who = x.who.trim();
      o.slot = x.slot.trim();
      o.state = ['occ', 'empty', 'unknown'].includes(x.state) ? x.state : 'unknown';
      o.item = (x.item || '').trim();
      if (x.man) o.man = true;
      return o;
    });
  const out = { slots: rows, exc, occ };
  if (castSlotsNoteDirty || (castSlotsNote || '').trim()) out.note = castSlotsNote;
  return out;
}

// 适用判定（口径同 core slots_occ_sync 目标集）：who 名单含本人 或 有本人×本槽例外行。
function slotAppliesTo(sl, person) {
  const sn = (sl.name || '').trim();
  if (!sn) return false;
  if (splitList(sl.who).includes(person)) return true;
  return castSlotExc.some((e) => (e.slot || '').trim() === sn && (e.who || '').trim() === person);
}

function slotOccRow(person, slot) {
  return castSlotOcc.find((x) => (x.who || '').trim() === person && (x.slot || '').trim() === slot) || null;
}

// 物品页「占用人物」反查：slot_occ 里 state=occ 且 item＝该物品名的人物列表。
function slotOccupantsOf(itemName) {
  const nm = (itemName || '').trim();
  if (!nm) return [];
  return castSlotOcc.filter((x) => x.state === 'occ' && (x.item || '').trim() === nm && (x.who || '').trim()).map((x) => x.who.trim());
}

// 跳装备栏并选中人物（人物行「包」按钮与物品页回链共用）。
function jumpToSlotsPerson(name) {
  const nm = (name || '').trim();
  if (!nm) return toast('还没有人物名可跳转', false);
  slotsPersonFilter = nm;
  slotsExcExpanded = new Set();
  showSub('nv', 'slots');
  renderSlotsEditors();
}

// 跳物品页并定位该物品行（占用格子点物品名回跳，复用选中＋滚动定位口径）。
function jumpToItemRow(itemName) {
  const nm = (itemName || '').trim();
  if (!nm) return;
  showSub('nv', 'items');
  const idx = castItems.findIndex((it) => (it.name || '').trim() === nm);
  if (idx < 0) return toast(`物品账里没找到「${nm}」`, false);
  castSelI = new Set([idx]);
  renderItemsEditors();
  const row = document.querySelector(`#cast-items tbody tr[data-ii="${idx}"]`) || document.querySelector(`#cast-items-key tbody tr[data-ii="${idx}"]`);
  if (row) row.scrollIntoView({ block: 'center' });
}

// 格子弹层：三态切换＋物品下拉（受控词表）＋本人×本槽容量例外编辑入口；提交行置 man。
async function openSlotCellModal(person, slotName) {
  const occ = slotOccRow(person, slotName);
  const state = (occ && occ.state) || 'unknown';
  const item = (occ && occ.item) || '';
  const names = slotNamesUi();
  const excRow = castSlotExc.find((e) => (e.who || '').trim() === person && (e.slot || '').trim() === slotName);
  const rel = castItems
    .map((it) => (it.name || '').trim())
    .filter(Boolean);
  const linked = rel.filter((nm) => {
    const it = castItems.find((x) => (x.name || '').trim() === nm);
    return it && (splitList(it.holders).includes(person) || (it.ownerName || '').trim() === person);
  });
  const itemOpts = [...new Set([item, ...linked, ...rel.filter((x) => !linked.includes(x))])].filter(Boolean);
  const html = `<p class="hint">${esc(person)} · ${esc(slotName)}（改哪格记哪格，手改行保存后不再被重提覆盖）</p>
    <div class="affil-form">
      <label class="mf"><span>状态</span><select id="sc_state">
        <option value="occ"${state === 'occ' ? ' selected' : ''}>占用</option>
        <option value="empty"${state === 'empty' ? ' selected' : ''}>空</option>
        <option value="unknown"${state === 'unknown' ? ' selected' : ''}>？（未定）</option>
      </select></label>
      <label class="mf"><span>物品（占用时下拉选，词表外旧值保显）</span><select id="sc_item">
        ${itemOpts.map((x) => `<option value="${esc(x)}"${x === item ? ' selected' : ''}>${esc(x)}</option>`).join('')}
      </select></label>
      <label class="mf"><span>本人×本槽容量例外（留空＝${excRow ? '不改' : '不设'}）</span><input id="sc_exccap" type="number" min="0" value="${excRow ? excRow.cap : ''}" placeholder="留空"></label>
    </div>`;
  const res = await modal(`装备栏 · ${esc(person)} · ${esc(slotName)}`, html, [
    { label: '取消', value: null, cls: 'btn-ghost' },
    { label: '确定', cls: 'btn-primary', collectKind: 'sc' },
  ], { width: 560, height: 340 });
  if (!res || !res.state) return;
  const st = ['occ', 'empty', 'unknown'].includes(res.state) ? res.state : 'unknown';
  const it = st === 'occ' ? String(res.item || '').trim() : '';
  if (st === 'occ' && !it) return toast('占用状态要选一件物品', false);
  if (occ) {
    occ.state = st;
    occ.item = it;
    occ.man = true;
  } else {
    castSlotOcc.push({ orig: {}, who: person, slot: slotName, state: st, item: it, man: true });
  }
  const exRaw = String(res.exccap ?? '').trim();
  if (exRaw !== '') {
    const cap = Number(exRaw) || 0;
    if (excRow) { excRow.cap = cap; excRow.man = true; }
    else castSlotExc.push({ orig: {}, who: person, slot: slotName, cap, man: true });
  }
  setSlotsDirty();
  renderSlotsEditors();
}

// 差异过目弹层：差异文本＋预览表逐行对照（man 行标「手动行不覆盖」）；
// 确认＝预览三数组并进页面状态→cast_save（后端清预览）；取消＝drop 零写入。
async function openSlotsDiffModal(diffMsg, pv) {
  const curName = (sn) => castSlots.find((x) => (x.name || '').trim() === sn);
  const slotRows = (pv.slots || [])
    .map((g) => {
      const nm = (g.name || '').trim();
      const old = curName(nm);
      if (old && old.man) return `<tr class="slot-dv-keep"><td>${esc(nm)}</td><td class="mono">${Number(g.cap) || 0}</td><td>${esc((g.who || []).join('、'))}</td><td>${esc((g.src || '').trim())}</td><td>手动行不覆盖</td></tr>`;
      if (!old) return `<tr><td>${esc(nm)}</td><td class="mono">${Number(g.cap) || 0}</td><td>${esc((g.who || []).join('、'))}</td><td>${esc((g.src || '').trim())}</td><td>新增</td></tr>`;
      return `<tr><td>${esc(nm)}</td><td class="mono">${Number(g.cap) || 0}</td><td>${esc((g.who || []).join('、'))}</td><td>${esc((g.src || '').trim())}</td><td>更新</td></tr>`;
    })
    .join('');
  const excRows = (pv.exc || [])
    .map((e) => {
      const old = castSlotExc.find((x) => (x.who || '').trim() === (e.who || '') && (x.slot || '').trim() === (e.slot || ''));
      const lab = old && old.man ? '手动行不覆盖' : old ? '更新' : '新增';
      return `<tr${old && old.man ? ' class="slot-dv-keep"' : ''}><td>${esc(e.who || '')}</td><td>${esc(e.slot || '')}</td><td class="mono">${Number(e.cap) || 0}</td><td>${lab}</td></tr>`;
    })
    .join('');
  const html = `<p class="modal-msg">${esc(diffMsg).replace(/\n/g, '<br>')}</p>
    <h3 class="cast-tbl-sub">提议槽位表（与盘上逐行对照）</h3>
    <div class="table-wrap"><table><thead><tr><th>槽位</th><th>容量</th><th>适用</th><th>出处</th><th>对照</th></tr></thead><tbody>${slotRows || '<tr><td colspan="5" class="empty">无槽位行</td></tr>'}</tbody></table></div>
    <h3 class="cast-tbl-sub">提议例外行</h3>
    <div class="table-wrap"><table><thead><tr><th>人物</th><th>槽位</th><th>容量</th><th>对照</th></tr></thead><tbody>${excRows || '<tr><td colspan="4" class="empty">无例外行</td></tr>'}</tbody></table></div>
    <p class="hint">占用快照（occ）不随重提改动；确认后并入页面状态并立即保存落盘，取消则预览作废零写入。</p>`;
  const res = await modal('槽位重提差异 · 过目', html, [
    { label: '丢弃预览', value: 'drop', cls: 'btn-ghost' },
    { label: '确认并入并保存', value: 'apply', cls: 'btn-primary' },
  ], { width: 820, height: 620 });
  if (!res) return;
  if (res === 'apply') {
    // 预览表三数组并进页面状态（pv 是 slots_preview 形状 {slots,exc,occ}，不走 applySlotsBlock 以免误清 exists 旗）
    castSlots = (pv.slots || []).map((sl) => ({
      orig: sl, name: sl.name || '', cap: Number(sl.cap) || 0, src: sl.src || '',
      note: sl.note || '', who: (sl.who || []).join('、'), man: sl.man === true,
    }));
    // 盘上 man 行保留本地编辑值（后端本就合并保护，前端展示也不闪回）
    const keep = {};
    for (const old of castSlots) if (old.man) keep[(old.name || '').trim()] = old;
    if (Object.keys(keep).length) castSlots = castSlots.map((sl) => keep[(sl.name || '').trim()] || sl);
    castSlotExc = (pv.exc || []).map((e) => ({
      orig: e, who: e.who || '', slot: e.slot || '', cap: Number(e.cap) || 0, man: e.man === true,
    }));
    castSlotOcc = (pv.occ || []).map((o) => ({
      orig: o, who: o.who || '', slot: o.slot || '', state: o.state || 'unknown', item: o.item || '', man: o.man === true,
    }));
    slotsDirty = true;
    castDirty = true;
    renderSlotsEditors();
    const okSave = await saveCast();
    if (okSave) toast('槽位重提预览已并入并保存', true);
  } else {
    const d = await call('cast_slots_preview_drop', { file: castFile });
    if (d && d.ok) { await loadCastFile(castFile); toast('预览已丢弃，未写入', true); }
    else toast('预览丢弃失败：' + ((d && d.msg) || ''), false);
  }
}

function renderSlotsEditors() {
  const tb = $('cast-slotdefs') && $('cast-slotdefs').querySelector('tbody');
  if (!tb) return;
  const people = castPeople.map((p) => (p.name || '').trim()).filter(Boolean);
  const curPerson = people.includes(slotsPersonFilter) ? slotsPersonFilter : people[0] || '';
  if (curPerson !== slotsPersonFilter) slotsPersonFilter = curPerson;
  // 上半：书级槽位定义表（行内编辑，手改即 man）
  tb.innerHTML = castSlots.length
    ? castSlots
        .map(
          (sl, i) => `<tr data-si="${i}" class="${slotsSel.has(i) ? 'sel' : ''}">
      <td><input data-sf="name" data-i="${i}" value="${esc(sl.name)}" placeholder="槽位名"></td>
      <td><input data-sf="cap" data-i="${i}" type="number" min="0" value="${sl.cap || ''}" title="容量：1＝互斥，N＝可共享 N，0＝不限（徽标随改随变）">${slotCapBadge(sl.cap)}</td>
      <td><input data-sf="src" data-i="${i}" value="${esc(sl.src || '')}" placeholder="设定出处（可空）"></td>
      <td><input data-sf="note" data-i="${i}" value="${esc(sl.note || '')}" placeholder="备注"></td>
      <td><input data-sf="who" data-i="${i}" value="${esc(sl.who || '')}" placeholder="适用人物（、隔开；空＝不设默认适用）"></td>
      <td class="ctr">${sl.man ? '<span class="slot-badge sb-man" title="手动行：重提不覆盖">手</span>' : ''}<button type="button" class="ibtn ibtn-sm" data-sexc="${i}" title="编辑本槽例外（人物×容量）" data-tip="例外子表&#10;&#10;展开本槽的人物×容量例外行：加行、改容量、删行（手改行重提不覆盖）">例${castSlotExc.filter((e) => (e.slot || '').trim() === (sl.name || '').trim()).length || ''}</button></td>
      <td class="ctr"><button type="button" class="ibtn ibtn-sm ibtn-danger" data-sdelrow="${i}" title="删本槽位" data-tip="删本槽位&#10;&#10;删除该槽位定义行（连带其例外行）；占用快照由保存后机械重算">✕</button></td></tr>${
        slotsExcExpanded.has(i) ? `<tr class="slot-exc-row"><td colspan="7">${renderSlotExcSub(i)}</td></tr>` : ''}`
        )
        .join('')
    : `<tr><td colspan="7" class="empty">${castSlotsExists ? '槽位表还是空的；点「加一个槽位」建第一行，或点「从设定提取」让模型提议' : '还没建装备槽位表：点「从设定提取」由模型从设定卡提议（可过目后再保存），或点「加一个槽位」手建'}</td></tr>`;
  tb.querySelectorAll('input[data-sf]').forEach((inp) =>
    inp.addEventListener('change', () => {
      const row = castSlots[Number(inp.dataset.i)];
      if (!row) return;
      const f = inp.dataset.sf;
      let nv;
      if (f === 'cap') nv = Number(inp.value) || 0;
      else {
        const t = inp.value.trim();
        if (t !== inp.value) inp.value = t; // QCK-304：尾随空格回写输入框
        nv = t;
      }
      if (nv === row[f]) return; // 无实质改动不置脏
      row[f] = nv;
      row.man = true; // 手改优先铁律：任何手改行置 man，重提不覆盖
      setSlotsDirty();
      renderSlotsEditors(); // 徽标派生随 cap 即变
    })
  );
  tb.querySelectorAll('[data-sexc]').forEach((btn) =>
    btn.addEventListener('click', (ev) => {
      ev.stopPropagation();
      const i = Number(btn.dataset.sexc);
      if (slotsExcExpanded.has(i)) slotsExcExpanded.delete(i);
      else slotsExcExpanded.add(i);
      renderSlotsEditors();
    })
  );
  tb.querySelectorAll('button[data-sdelrow]').forEach((btn) =>
    btn.addEventListener('click', async (ev) => {
      ev.stopPropagation();
      const i = Number(btn.dataset.sdelrow);
      const sl = castSlots[i];
      if (!sl) return;
      const nm = (sl.name || '').trim() || '（未命名）';
      if (!(await confirmBox('删除槽位', `删除槽位「${nm}」及其 ${castSlotExc.filter((e) => (e.slot || '').trim() === (sl.name || '').trim()).length} 条例外行？\n\n占用快照在保存后按盘上物品账机械重算。`))) return;
      castSlots = castSlots.filter((_, k) => k !== i);
      castSlotExc = castSlotExc.filter((e) => (e.slot || '').trim() !== (sl.name || '').trim());
      slotsExcExpanded = new Set();
      slotsSel = new Set();
      setSlotsDirty();
      renderSlotsEditors();
    })
  );
  tb.querySelectorAll('[data-excf]').forEach((inp) =>
    inp.addEventListener('change', () => {
      const row = castSlotExc[Number(inp.dataset.ei)];
      if (!row) return;
      const f = inp.dataset.excf;
      const nv = f === 'cap' ? Number(inp.value) || 0 : inp.value.trim();
      if (nv === row[f]) return;
      row[f] = nv;
      row.man = true;
      setSlotsDirty();
      renderSlotsEditors();
    })
  );
  tb.querySelectorAll('[data-excdel]').forEach((btn) =>
    btn.addEventListener('click', (ev) => {
      ev.stopPropagation();
      castSlotExc = castSlotExc.filter((_, k) => k !== Number(btn.dataset.excdel));
      setSlotsDirty();
      renderSlotsEditors();
    })
  );
  tb.querySelectorAll('[data-excadd]').forEach((btn) =>
    btn.addEventListener('click', (ev) => {
      ev.stopPropagation();
      const sl = castSlots[Number(btn.dataset.excadd)];
      if (!sl || !(sl.name || '').trim()) return toast('先给这一行填槽位名再加例外', false);
      castSlotExc.push({ orig: {}, who: curPerson || '', slot: sl.name.trim(), cap: 1, man: true });
      slotsExcExpanded.add(Number(btn.dataset.excadd));
      setSlotsDirty();
      renderSlotsEditors();
    })
  );
  tb.querySelectorAll('tr[data-si]').forEach((tr) =>
    tr.addEventListener('click', (ev) => {
      if (['INPUT', 'SELECT', 'BUTTON', 'OPTION'].includes(ev.target.tagName)) return;
      const i = Number(tr.dataset.si);
      if (ev.ctrlKey || ev.metaKey) {
        if (slotsSel.has(i)) slotsSel.delete(i);
        else slotsSel.add(i);
      } else slotsSel = new Set([i]);
      renderSlotsEditors();
    })
  );
  // 下半：人物选择器＋占用格子＋非槽位携带区
  const psel = $('slots-person');
  if (psel) {
    psel.innerHTML = people.length
      ? people.map((n) => `<option value="${esc(n)}"${n === curPerson ? ' selected' : ''}>${esc(n)}</option>`).join('')
      : '<option value="">（人物表还是空的）</option>';
    if (!psel.dataset.wired) {
      psel.dataset.wired = '1';
      psel.addEventListener('change', () => {
        slotsPersonFilter = psel.value || '';
        renderSlotsEditors();
      });
    }
  }
  const cells = $('slots-cells');
  if (cells) cells.innerHTML = renderSlotsCells(curPerson);
  const loose = $('slots-loose');
  if (loose) loose.innerHTML = renderSlotsLoose(curPerson);
  cells?.querySelectorAll('[data-scell]').forEach((cell) =>
    cell.addEventListener('click', () => {
      openSlotCellModal(cell.dataset.who, cell.dataset.slot);
    })
  );
  cells?.querySelectorAll('[data-sitem]').forEach((btn) =>
    btn.addEventListener('click', (ev) => {
      ev.stopPropagation();
      jumpToItemRow(btn.dataset.sitem);
    })
  );
  loose?.querySelectorAll('[data-sloose]').forEach((btn) =>
    btn.addEventListener('click', () => jumpToItemRow(btn.dataset.sloose))
  );
  // 空态提示条与按钮文案
  const hint = $('cast-slots-empty-hint');
  if (hint) hint.classList.toggle('hidden', castSlotsExists);
  const sre = document.querySelector('[data-castrow="sre"]');
  if (sre) sre.textContent = castSlotsExists ? '重新提取槽位' : '从设定提取';
  const noteInp = $('cast-slots-desc');
  if (noteInp && document.activeElement !== noteInp) noteInp.value = castSlotsNote;
  if (noteInp && !noteInp.dataset.wired) {
    noteInp.dataset.wired = '1';
    noteInp.addEventListener('change', () => {
      castSlotsNote = noteInp.value;
      castSlotsNoteDirty = true;
      setSlotsDirty();
    });
  }
  $('cast-slots-note').textContent =
    `${castSlots.length} 槽 / ${castSlotExc.length} 例外 / ${castSlotOcc.length} 占用` +
    (castSlotsExists ? '' : ' · 还没建槽位表（编辑保存即建）') +
    (castSlotsWarnings.length ? ` · 提示 ${castSlotsWarnings.length} 条` : '') +
    (castSlotsViewText ? ' · 悬停看槽位总览' : '');
  $('cast-slots-note').title = [...castSlotsWarnings, castSlotsViewText].filter(Boolean).join('\n') || '槽位表随人物表一起保存；改前程序自动留底';
  syncCastSaveStatus();
}

// 本槽例外行列表（k＝回指 castSlotExc 的全局下标）。
function slotsExcRows(i) {
  const sl = castSlots[i];
  const sn = sl ? (sl.name || '').trim() : '';
  return castSlotExc
    .map((e, k) => ({ e, k }))
    .filter(({ e }) => (e.slot || '').trim() === sn)
    .map(({ e, k }) => ({ who: e.who, cap: e.cap, man: e.man, k }));
}

// 例外子表（定义表行展开区）：本槽的人物×容量例外，行内编辑＋删行＋加行。
function renderSlotExcSub(i) {
  const list = slotsExcRows(i);
  const people = castPeople.map((p) => (p.name || '').trim()).filter(Boolean);
  const rows = list.length
    ? `<table class="slot-exc-tbl"><thead><tr><th>人物</th><th>容量例外</th><th>操作</th></tr></thead><tbody>` +
      list
        .map(
          (x) => `<tr><td><select data-excf="who" data-ei="${x.k}">${[x.who, ...people.filter((p) => p !== x.who)]
            .map((p) => `<option value="${esc(p)}"${p === x.who ? ' selected' : ''}>${esc(p || '（空）')}</option>`)
            .join('')}</select>${x.man ? '<span class="slot-badge sb-man">手</span>' : ''}</td>
        <td><input data-excf="cap" data-ei="${x.k}" type="number" min="0" value="${x.cap || ''}"></td>
        <td class="ctr"><button type="button" class="ibtn ibtn-sm ibtn-danger" data-excdel="${x.k}" title="删本例外" data-tip="删本例外&#10;&#10;删除该人物×本槽的容量例外行">✕</button></td></tr>`
        )
        .join('') +
      '</tbody></table>'
    : '<p class="muted small">本槽没有例外行（默认容量对所有适用人物一致）。</p>';
  return `${rows}<p class="hint small"><button type="button" class="ibtn ibtn-sm" data-excadd="${i}" title="加例外行">＋加例外</button> 例外＝该人物在此槽的容量覆盖默认值；手改行重提不覆盖。</p>`;
}

// 本格生效容量：本人×本槽例外优先，否则定义行容量。
function excCapOf(person, slot, defCap) {
  const e = castSlotExc.find((x) => (x.who || '').trim() === person && (x.slot || '').trim() === slot);
  return e ? Number(e.cap) || 0 : Number(defCap) || 0;
}

// 占用格子区：该人物适用的槽位（含例外涉及与悬空占用引用）各一格，三态渲染，点击即改。
function renderSlotsCells(person) {
  if (!person) return '<p class="empty">人物表还是空的：先到「人物表」页加人。</p>';
  const snSet = new Set();
  const slotsHere = [];
  for (const sl of castSlots) {
    const nm = (sl.name || '').trim();
    if (!nm) continue;
    if (slotAppliesTo(sl, person)) {
      slotsHere.push({ slot: nm, def: sl });
      snSet.add(nm);
    }
  }
  for (const o of castSlotOcc) {
    const nm = (o.slot || '').trim();
    if (nm && (o.who || '').trim() === person && !snSet.has(nm)) {
      slotsHere.push({ slot: nm, def: null }); // 悬空占用引用：定义已删仍出？格（判断在人）
      snSet.add(nm);
    }
  }
  if (!slotsHere.length) {
    return castSlotsExists
      ? `<p class="empty">「${esc(person)}」没有适用的槽位：在定义表「适用人物」列加上 TA 的名字，或点「重新提取槽位」让模型提议。</p>`
      : '<p class="empty"><span class="slots-cell q">？</span>还没有槽位定义——提取或手建后这里出现占用格子。</p>';
  }
  return slotsHere
    .map(({ slot, def }) => {
      const occ = slotOccRow(person, slot);
      const st = (occ && occ.state) || 'unknown';
      const item = (occ && occ.item) || '';
      const cls = st === 'occ' ? 'o' : st === 'empty' ? 'e' : 'q';
      const inner = st === 'occ' ? `<button type="button" class="slots-cell-item" data-sitem="${esc(item)}" title="跳到物品页并定位该物品">${esc(item || '占用')}</button>` : st === 'empty' ? '空' : '？';
      const badge = def ? ` ${slotCapBadge(excCapOf(person, slot, def.cap))}` : '';
      return `<span class="slots-cell ${cls}" data-scell="1" data-who="${esc(person)}" data-slot="${esc(slot)}" title="${esc(slot)}：${st === 'occ' ? '占用＝' + esc(item) + '（点击改）' : st === 'empty' ? '空（点击改）' : '未定（点击选）'}">${esc(slot)}<br>${inner}${def && def.man ? '<span class="slot-badge sb-man">手</span>' : ''}${badge}</span>`;
    })
    .join('');
}

// 非槽位携带区：该人物 holders/owner 关联且槽位注记为空的物品（物品页降二级后从这里进）。
function renderSlotsLoose(person) {
  if (!person) return '<p class="empty">先选人物。</p>';
  const list = castItems.filter((it) => {
    const nm = (it.name || '').trim();
    if (!nm || (it.slot || '').trim()) return false;
    return splitList(it.holders).includes(person) || (it.ownerName || '').trim() === person;
  });
  if (!list.length) return '<p class="empty">没有非槽位携带的物品（持有者/归属含 TA 且槽位注记为空的都在这）。</p>';
  return list
    .map(
      (it) => `<button type="button" class="slots-loose-item" data-sloose="${esc((it.name || '').trim())}" title="跳到物品页并定位「${esc((it.name || '').trim())}」">${esc((it.name || '').trim())}<span class="hint small"> ${esc((it.cat || '').trim())}</span></button>`
    )
    .join('');
}

// 物品账明弹框：当前值（盘上折叠口径）＋事件列表＋记一笔（事件写进前端内存，随整表保存交 core 校验折叠）。
async function openItemModal(i) {
  const it = castItems[i];
  if (!it) return;
  const nm = (it.name || '').trim();
  if (!nm) return toast('这件物品还没有名字：先填名字再记事件', false);
  const cur = it.orig && castItemsRaw[i] === it.orig && castItemsCurrent[i] ? castItemsCurrent[i] : null;
  const curLine = cur
    ? `<p class="hint" title="盘上已保存口径的折叠当前值；未保存改动保存后刷新">当前（按故事日折叠）：数量 ${Number(cur.qty) || 0} · 状态 ${esc(cur.state || '—')} · 所在 ${esc(cur.where || '—')} · 持有者 ${esc((cur.holders || []).join('、') || '—')}</p>`
    : '<p class="hint">当前值：新行未落账，保存后由程序按事件折叠</p>';
  const evs = it.events || [];
  const listHtml = evs.length
    ? `<div class="table-wrap"><table><thead><tr><th>故事日</th><th>章</th><th>动作</th><th>Δ数量</th><th>状态至</th><th>所在至</th><th>人物变化</th><th>依据</th></tr></thead><tbody>` +
      evs
        .map(
          (e) => `<tr><td class="mono">${Number(e.day) || ''}</td><td class="mono">${Number(e.no) || ''}</td><td>${esc(e.act || '')}</td><td class="mono">${Number(e.dq) || ''}</td><td>${esc(e.state_to || '')}</td><td>${esc(e.where_to || '')}</td><td>${esc((e.people_delta || []).map((d) => `${d.op === '-' ? '−' : '+'}${d.name || ''}`).join('、'))}</td><td>${esc(e.cue || '')}</td></tr>`
        )
        .join('') +
      '</tbody></table></div>'
    : '<p class="muted">还没有事件。数量/状态/所在/持有者的变化一律记事件，由程序按（故事日,章）折叠出当前值；不覆盖历史。</p>';
  const names = castPeople.map((p) => (p.name || '').trim()).filter(Boolean);
  const formHtml = `<div class="affil-form">
        <label class="mf"><span>动作</span><select id="mf_act">${ITEM_ACTS_UI.map((x) => `<option value="${x}">${x}</option>`).join('')}</select></label>
        <label class="mf"><span>数量变化（可空）</span><input id="mf_dq" type="number" placeholder="±，可空"></label>
        <label class="mf"><span>状态至（可空）</span><input id="mf_state" placeholder="词表外原词照记"></label>
        <label class="mf"><span>所在至（可空）</span><input id="mf_where" placeholder="背包/装备/存放/在外"></label>
        <label class="mf"><span>人物变化</span><select id="mf_op"><option value="">不改</option><option value="+">+持有者</option><option value="-">−持有者</option></select></label>
        <label class="mf"><span>人物名（配上面下拉）</span><input id="mf_pname" list="item-modal-people" placeholder="人物标准名"><datalist id="item-modal-people">${names.map((x) => `<option value="${esc(x)}"></option>`).join('')}</datalist></label>
        <label class="mf"><span>章号（可空）</span><input id="mf_no" type="number" min="1" placeholder="第几章"></label>
        <label class="mf"><span>故事日（可空）</span><input id="mf_day" type="number" min="0" placeholder="第几天"></label>
        <label class="mf"><span>依据（可空）</span><input id="mf_cue" placeholder="原文依据（缺依据会记警告）"></label>
      </div>`;
  const res = await modal(
    `物品事件 · ${nm}`,
    curLine + listHtml + formHtml,
    [
      { label: '关闭', value: null, cls: 'btn-ghost' },
      { label: '记一笔', cls: 'btn-primary', collectKind: 'mf' },
    ],
    { width: 760, height: 560 }
  );
  if (!res || !res.act) return;
  const op = String(res.op || '');
  const pn = String(res.pname || '').trim();
  if (op && !pn) return toast('选了人物变化但没填人物名', false);
  const ev = {
    day: Number(res.day) || 0,
    no: Number(res.no) || 0,
    act: String(res.act),
    dq: Number(res.dq) || 0,
    state_to: String(res.state || '').trim(),
    where_to: String(res.where || '').trim(),
    people_delta: op && pn ? [{ op, name: pn }] : [],
    cue: String(res.cue || '').trim(),
  };
  it.events.push(ev);
  setItemsDirty();
  renderItemsEditors();
  toast('已记一笔物品事件（未保存，点「保存」后生效）', true);
}

// 物品面板 -> cast_save 的 items 载荷（整对象 {items,note?}；note 只在改过或有内容时带，避免误清）。
function buildItemsOut() {
  const items = castItems
    .filter((it) => (it.name || '').trim())
    .map((it) => {
      const o = Object.assign({}, it.orig || {});
      o.name = it.name.trim();
      o.cat = (it.cat || '').trim();
      o.grade = (it.grade || '').trim();
      o.qty0 = Number(it.qty) || 0;
      o.state0 = (it.state || '').trim();
      o.where0 = (it.where || '').trim();
      o.holders = splitList(it.holders);
      o.owner = it.ownerType && (it.ownerName || '').trim() ? { type: it.ownerType, name: it.ownerName.trim() } : null;
      o.desc = (it.desc || '').trim();
      o.pos = (it.pos || '').trim();
      o.rank = Number(it.rank) || 0;
      o.note = (it.note || '').trim();
      o.slot = (it.slot || '').trim(); // QCK-335：槽位注记随行落盘（core 只校验字符串）
      o.events = (it.events || []).map((e) => e);
      return o;
    });
  const out = { items };
  if (castItemsNoteDirty || (castItemsNote || '').trim()) out.note = castItemsNote;
  return out;
}

// QCK-313：保存前归属预检（机械成员判定，口径同后端 item_owner_crosscheck）——
// person→名字须在 castPeople 标准名/别称内，faction→须在 castFactions 标准名/别称内；
// 对不上返回逐行说明并在 saveCast 阻断本次保存（后端仍是权威闸）。
function itemOwnerPrecheck() {
  const pcanon = personCanonMap(castPeople);
  const fcanon = facCanonMap();
  const problems = [];
  castItems.forEach((it, i) => {
    const nm = (it.name || '').trim();
    const ot = it.ownerType || '';
    const on = (it.ownerName || '').trim();
    if (!nm || !ot || !on) return; // 无名行不进载荷；无 owner 不查
    const inTab = ot === 'person' ? pcanon[on] !== undefined : ot === 'faction' ? fcanon[on] !== undefined : true;
    if (!inTab) problems.push(`第${i + 1}行「${nm}」的归属人「${on}」按类型${ot === 'person' ? '人物' : '势力'}不在${ot === 'person' ? '人物表' : '势力表'}`);
  });
  return problems;
}

// 归属事件明细弹框：只读事件列表＋手动记一笔（事件写进前端内存，随整表保存交 core 校验）。
async function openAffilModal(i) {
  const p = castPeople[i];
  if (!p) return;
  const name = (p.name || '').trim();
  if (!name) return toast('这个人物还没有名字：先填名字再记归属', false);
  const facNames = castFactions.map((f) => (f.name || '').trim()).filter(Boolean);
  const evs = p.affil || [];
  const listHtml = evs.length
    ? `<div class="table-wrap"><table><thead><tr><th>势力</th><th>动作</th><th>章</th><th>故事日</th><th>依据</th><th>来源</th></tr></thead><tbody>` +
      evs
        .map(
          (e) => `<tr><td>${esc(e.f || '')}</td><td>${esc(e.act || '')}</td><td class="mono">${Number(e.no) || ''}</td><td class="mono">${Number(e.day) || ''}</td><td>${esc(e.cue || '')}</td><td>${esc(e.src || '')}</td></tr>`
        )
        .join('') +
      '</tbody></table></div>'
    : '<p class="muted">还没有归属事件。有事件时程序按故事日先后折叠出当前归属。</p>';
  const formHtml = facNames.length
    ? `<div class="affil-form">
        <label class="mf"><span>动作</span><select id="mf_act"><option value="加入">加入</option><option value="退出">退出</option></select></label>
        <label class="mf"><span>势力</span><select id="mf_fac">${facNames.map((x) => `<option value="${esc(x)}">${esc(x)}</option>`).join('')}</select></label>
        <label class="mf"><span>章号（可空）</span><input id="mf_no" type="number" min="1" placeholder="第几章（可空）"></label>
        <label class="mf"><span>依据（可空）</span><input id="mf_cue" placeholder="原文依据（可空）"></label>
      </div>`
    : '<p class="muted">势力表里还没有势力：先在势力面板加势力，保存后才能在这儿记归属。</p>';
  const res = await modal(
    `归属事件 · ${name}`,
    listHtml + formHtml,
    [
      { label: '关闭', value: null, cls: 'btn-ghost' },
      { label: '记一笔', cls: 'btn-primary', collectKind: 'mf' },
    ],
    { width: 720, height: 520 }
  );
  if (!res || !res.fac) return;
  const f = String(res.fac || '').trim();
  if (!f) return;
  const noNum = Number(res.no) || 0;
  p.affil.push({ f, act: res.act === '退出' ? '退出' : '加入', no: noNum > 0 ? noNum : 0, day: 0, cue: String(res.cue || '').trim(), src: '手填' });
  setFacDirty();
  castFacDerived[name] = foldAffilLocal(p.affil);
  castFacEvents[name] = p.affil.map((x) => x);
  renderCastEditors();
  toast('已记一笔归属事件（未保存，点「保存」后生效）', true);
}

// 机械补关系词：ar/br 是明确父母子女角色（甲长辈、乙晚辈）且 rel 空时，按方向规则补关系词。
// 口径同后端 rel_from_parent_child / role_parent_child，只做机械映射，不做语义判断。
function relFromParentRoles(ar, br) {
  const info = (r) => {
    if (['父亲', '爸爸', '爹', '父', '养父', '继父'].includes(r)) return ['男', true];
    if (['母亲', '妈妈', '娘', '母', '养母', '继母'].includes(r)) return ['女', true];
    if (['儿子', '子', '养子', '继子'].includes(r)) return ['男', false];
    if (['女儿', '闺女', '女', '养女', '继女'].includes(r)) return ['女', false];
    return null;
  };
  const ra = info(ar);
  const rb = info(br);
  if (!ra || !rb || !ra[1] || rb[1]) return '';
  if (ra[0] === '男') return rb[0] === '男' ? '父子' : '父女';
  return rb[0] === '男' ? '母子' : '母女';
}

function buildCastOut() {
  const out = JSON.parse(JSON.stringify(castObj || {}));
  out.people = castPeople.map((p) => {
    const o = Object.assign({}, p.orig || {});
    o.name = p.name.trim();
    o.sex = (p.sex || '').trim();
    o.age = p.age.trim();
    const kinds = splitList(p.kinds);
    o.kinds = kinds;
    o.kind = kinds[0] || '';
    o.aliases = splitList(p.aliases);
    if (p.nrole) o.nrole = p.nrole;
    else delete o.nrole;
    if (p.nroleManual) o.nrole_manual = true;
    else delete o.nrole_manual;
    if (p.generic) o.generic = true;
    else delete o.generic;
    if (p.affil && p.affil.length) o.affil = p.affil.map((x) => x);
    else delete o.affil;
    return o;
  }).filter((p) => p.name);
  const problems = [];
  const edges = [];
  castEdges.forEach((e, i) => {
    const o = Object.assign({}, e.orig || {});
    o.a = e.a.trim();
    o.ar = e.ar.trim();
    o.b = e.b.trim();
    o.br = e.br.trim();
    o.rel = e.rel.trim();
    o.aa = splitList(e.aa);
    o.ba = splitList(e.ba);
    o.layer = castLayerClamp(e.layer);
    const rowEmpty = !o.a && !o.ar && !o.b && !o.br && !o.rel && !o.aa.length && !o.ba.length;
    if (rowEmpty) return; // 整行全空：跳过
    if (!o.rel) o.rel = relFromParentRoles(o.ar, o.br); // 机械补关系词
    const miss = [];
    if (!o.a) miss.push('甲名');
    if (!o.b) miss.push('乙名');
    if (!o.rel) miss.push('关系词');
    if (miss.length) problems.push(`第${i + 1}行缺${miss.join('、')}`);
    else if (o.a === o.b) problems.push(`第${i + 1}行甲乙是同一人（${o.a}）`);
    else edges.push(o);
  });
  out.edges = edges;
  out.__edgeProblems = problems;
  return out;
}

// 势力面板 -> cast_save 的 fac 载荷（整对象 {factions,fedges,note}；note 只在改过或有内容时带，避免误清）。
function buildFacOut() {
  const factions = castFactions
    .filter((f) => (f.name || '').trim())
    .map((f) => {
      const o = Object.assign({}, f.orig || {});
      o.name = f.name.trim();
      o.aliases = splitList(f.aliases);
      o.type = (f.type || '').trim();
      o.parent = (f.parent || '').trim();
      o.desc = (f.desc || '').trim();
      const cues = splitCues(f.cues);
      if (cues.length) o.cues = cues;
      else delete o.cues;
      o.n = Number(f.orig && f.orig.n) || cues.length || 0;
      if (f.important) o.important = true;
      else delete o.important;
      if (!o.src) o.src = '手填';
      return o;
    });
  const fedges = castFedges
    .map((e) => {
      const a = (e.a || '').trim();
      const b = (e.b || '').trim();
      const rel = (e.rel || '').trim();
      const cues = splitCues(e.cues);
      if (!a && !b && !rel && !cues.length) return null;
      const o = Object.assign({}, e.orig || {});
      o.a = a;
      o.b = b;
      o.rel = rel;
      if (cues.length) o.cues = cues;
      else delete o.cues;
      o.n = Number(e.orig && e.orig.n) || cues.length || 0;
      if (!o.src) o.src = '手填';
      return o;
    })
    .filter(Boolean);
  const out = { factions, fedges };
  if (castFacNoteDirty || (castFacNote || '').trim()) out.note = castFacNote;
  return out;
}

// QCK-300：三表脏旗拆分与保存按钮亮灭同步
// BEGIN-CHG014-LOGIC
// CHG-014 自动保存纯逻辑（脱敏单测锚点）：置脏聚合判断＋调度/续排状态机。
function castShouldSave(f) {
  return !!(f.castFile && (f.castDirty || f.castPeopleDirty || f.castEdgesDirty || f.castFacDirty || f.castFacNoteDirty || f.itemsDirty || f.castItemsNoteDirty));
}
// scheduleAutoSave 决策：saving 中置 again（完成后再排）；已有定时器不重复排；否则排 800ms。
function castAutoSaveDecision(st) {
  if (st.saving) return 'again';
  if (st.timer) return 'noop';
  return 'schedule';
}
// 保存收尾：again 为真则再排一轮，否则回空闲。
function castAutoSaveAfterSave(again) {
  return again ? 'schedule' : 'idle';
}
// END-CHG014-LOGIC

// CHG-014：800ms debounce 单一全局自动保存调度器。
const CAST_AUTOSAVE_MS = 800;
let castAutoSaveTimer = null;
let castAutoSaving = false; // saveCast 入口/出口置位
let castAutoSaveAgain = false; // 保存中再改动 → 完成后再排一轮
let castLastSavedAt = 0; // 最近一次自动/手动保存成功时间戳
let castSaveInflight = null; // 进行中的 saveCast Promise（QCK 语义：整套原子，禁止并发双写）
let castAutoSaveFailMsg = '';

function scheduleAutoSave() {
  const dec = castAutoSaveDecision({ saving: castAutoSaving, timer: !!castAutoSaveTimer });
  if (dec === 'again') { castAutoSaveAgain = true; return; }
  if (dec === 'noop') return;
  castAutoSaveTimer = setTimeout(() => {
    castAutoSaveTimer = null;
    if (castShouldSave({ castFile, castDirty, castPeopleDirty, castEdgesDirty, castFacDirty, castFacNoteDirty, itemsDirty, castItemsNoteDirty })) saveCast();
    else syncCastSaveStatus();
  }, CAST_AUTOSAVE_MS);
}

function syncCastSaveStatus() {
  let text;
  if (!castFile) text = '';
  else if (castAutoSaveFailMsg) text = `自动保存失败：${castAutoSaveFailMsg}（再编辑一次重试）`;
  else if (castAutoSaving) text = '正在保存…';
  else if (castDirty || castPeopleDirty || castEdgesDirty || castFacDirty || castFacNoteDirty || itemsDirty || castItemsNoteDirty || slotsDirty || castSlotsNoteDirty) text = '改动将自动保存';
  else if (castLastSavedAt) {
    const d = new Date(castLastSavedAt);
    const p = (x) => String(x).padStart(2, '0');
    text = `已自动保存 ${p(d.getHours())}:${p(d.getMinutes())}:${p(d.getSeconds())}`;
  } else text = '';
  const fail = !!castAutoSaveFailMsg && !!castFile;
  document.querySelectorAll('[data-caststatus]').forEach((el) => {
    el.textContent = text;
    el.classList.toggle('fail', fail);
    el.classList.toggle('pending', !fail && !!text && !text.startsWith('已自动保存'));
  });
}
function syncCastScanBtn() {
  syncFacGraphBtn(); // CHG-013 T-001：势力图按钮空态暗态
  const b = document.querySelector('[data-cast="scan"]');
  if (!b) return;
  const has = !!(castFile && castObj);
  b.className = has ? 'btn-ghost' : 'btn-primary';
  b.disabled = has;
  if (has) b.title = '已有的人物表：用表内操作或重新提取';
  else b.removeAttribute('title');
}
// CHG-014 T-001：四表全部置脏入口＝这四个 setter（两处 note 脏旗赋值点各自伴随调用），统一接自动保存调度。
function setPeopleDirty() { castPeopleDirty = true; castDirty = true; syncCastSaveStatus(); scheduleAutoSave(); }
function setEdgesDirty() { castEdgesDirty = true; castDirty = true; syncCastSaveStatus(); scheduleAutoSave(); }
function setFacDirty() { castFacDirty = true; castDirty = true; syncCastSaveStatus(); scheduleAutoSave(); }
function setItemsDirty() { itemsDirty = true; castDirty = true; syncCastSaveStatus(); scheduleAutoSave(); }

async function saveCast() {
  if (!castFile || (!castDirty && !castFacDirty)) return true;
  // CHG-014 T-001/T-002：保存中不并发写盘——复用进行中的同一 Promise；入口/出口置 castAutoSaving，保存中再改动完成后再排一轮
  if (castSaveInflight) return castSaveInflight;
  castSaveInflight = (async () => {
    castAutoSaving = true;
    castAutoSaveAgain = false;
    syncCastSaveStatus();
    try {
      const cast = buildCastOut();
      const problems = cast.__edgeProblems || [];
      if (problems.length) {
        const msg = `关系表有 ${problems.length} 处不能保存：${problems.slice(0, 6).join('；')}${problems.length > 6 ? ' 等' : ''}`;
        toast(msg, false);
        castAutoSaveFailMsg = msg;
        return false;
      }
      delete cast.__edgeProblems;
      // QCK-313：物品载荷要发时先过归属预检——错配行阻断本次保存（脏旗保留，改对再存）
      if (itemsDirty || castItemsNoteDirty) {
        const oProblems = itemOwnerPrecheck();
        if (oProblems.length) {
          const omsg = `物品归属保存被拦：${oProblems.slice(0, 6).join('；')}${oProblems.length > 6 ? ' 等' : ''}`;
          toast(omsg, false);
          castAutoSaveFailMsg = omsg;
          return false;
        }
      }
      const args = { file: castFile, cast };
      if (castFacDirty) args.fac = buildFacOut();
      if (itemsDirty || castItemsNoteDirty) args.items = buildItemsOut();
      // QCK-335：槽位载荷 {slots,exc,occ,note?}——不编辑装备栏就不带该键（后端键缺省跳过）
      if (slotsDirty || castSlotsNoteDirty) args.slots = buildSlotsOut();
      const r = await call('cast_save', args);
      if (r.ok) {
        castDirty = false;
        castPeopleDirty = false;
        castEdgesDirty = false;
        castFacDirty = false;
        castFacNoteDirty = false;
        itemsDirty = false;
        castItemsNoteDirty = false;
        slotsDirty = false; // QCK-335：槽位载荷本轮已落盘（带键时后端顺手清了预览）
        castSlotsNoteDirty = false;
        castObj = cast;
        castLastSavedAt = Date.now();
        castAutoSaveFailMsg = '';
        // CHG-012 T-004/T-005：保存后重取折叠当前值与级联结果回填（保留背包过滤）
        const keepFilter = itemsBagFilter;
        const vr = await call('cast_view', { file: castFile });
        if (vr.ok) {
          applyItemsBlock(vr, false);
          applySlotsBlock(vr, false); // QCK-335：保存后回填盘上口径（含预览已被清空的状态）
          // QCK-322：本次发了 fac 载荷时，用级联清理后的盘上真值回填人物归属内存，
          // 弹框/归属格/下次保存不再残留已删势力事件（不重置 castFactions/castFedges/选中态）
          if (args.fac) {
            castFacDerived = vr.affil_derived || {};
            castFacEvents = vr.affil_events || {};
            castFacWarnings = vr.faction_warnings || [];
            for (const p of castPeople) {
              const nm = (p.name || '').trim();
              const evs = (vr.affil_events && Array.isArray(vr.affil_events[nm])) ? vr.affil_events[nm] : [];
              p.affil = evs.map((x) => x);
            }
            renderCastEditors();
          }
        }
        itemsBagFilter = keepFilter;
        renderItemsEditors();
        renderSlotsEditors();
        toast(r.msg, true);
      } else {
        castAutoSaveFailMsg = r.msg || '未知错误'; // 脏旗保留（不吞错），下次编辑后调度器重试
        toast(r.msg, false);
      }
      return r.ok;
    } finally {
      castAutoSaving = false;
      castSaveInflight = null;
      if (castAutoSaveAgain) { castAutoSaveAgain = false; scheduleAutoSave(); }
      syncCastSaveStatus();
    }
  })();
  return castSaveInflight;
}

async function onCastAct(act) {
  if (act === 'refresh') return loadNovelCastTab();
  if (act === 'dir') {
    if (!castFile) return toast('这本书还没建人物表，没有 .人物 目录可开', false);
    const dir = castFile.replace(/\/[^/]+$/, '');
    const r = await call('open_path', { path: dir });
    return toast(r.msg, r.ok);
  }
  if (act === 'scan') {
    const dft = (castObj && castObj.book) || (nvDetail && nvDetail.meta && nvDetail.meta.src) || '';
    const f = await formBox('给这本书建人物表', [{ key: 'path', label: '这本书的 txt 路径', value: dft, placeholder: '~/书.txt' }]);
    if (!f || !f.path) return;
    const s = nvSrv();
    return startNovelJob('cast_build', { path: f.path, ...s });
  }
  if (!castFile || !castObj) return toast('这本书还没建人物表：先点「给这本书建人物表…」', false);
  if (act === 'save') return saveCast();
  if (act === 'revert') return loadCastFile(castFile);
  if (act === 'rescan') {
    const path = castObj.book || '';
    if (!path) return toast('这张表没记原书路径', false);
    const s = nvSrv();
    return startNovelJob('cast_build', { path, ...s });
  }
  if (act === 'snap') {
    if (castDirty) await saveCast();
    const f = await formBox('存人物表保存点', [{ key: 'title', label: '名字（可空）' }]);
    if (!f) return;
    const r = await call('cast_snap', { op: 'save', file: castFile, title: f.title || '' });
    return toast(r.msg, r.ok);
  }
  if (act === 'snapback') {
    if (castDirty && !(await confirmBox('有未保存改动', '点确定放弃当前未保存的改动并列出保存点。'))) return;
    castDirty = false;
    castPeopleDirty = false;
    castEdgesDirty = false;
    syncCastSaveStatus();
    while (true) {
      const r = await call('cast_snap', { op: 'list', file: castFile });
      const rows = r.rows || [];
      const html = rows.length
        ? `<div class="table-wrap"><table><thead><tr><th>时间</th><th>标题</th><th>人/条</th><th>操作</th></tr></thead><tbody>` +
          rows
            .map(
              (x) => `<tr><td class="mono">${esc(x.ts)}</td><td>${esc(x.title || '')}</td><td class="mono">${x.people}/${x.edges}</td>
              <td><button type="button" class="ibtn ibtn-sm" data-csback="${esc(x.ts)}" title="回导">${ICONS.snapback}</button> <button type="button" class="ibtn ibtn-sm ibtn-danger" data-csdel="${esc(x.ts)}" title="删保存点">${ICONS.del}</button></td></tr>`
            )
            .join('') +
          '</tbody></table></div>'
        : '<p class="muted">还没有保存点</p>';
      const res = await modal('人物表保存点', html, [{ label: '关闭', value: { act: 'close' }, cls: 'btn-ghost' }], { width: 780, height: 540, script: 'cast_snaps' });
      if (!res || res.act === 'close' || !res.act) return;
      if (res.act === 'back') {
        if (!(await confirmBox('回导人物表', `把这张表回到 ${res.ts}？`))) continue;
        const rr = await call('cast_snap', { op: 'restore', file: castFile, ts: res.ts });
        toast(rr.msg, rr.ok);
        loadCastFile(castFile);
        continue;
      }
      if (res.act === 'del') {
        const dcs = await confirmDeleteBox('删人物表保存点', `把 ${res.ts} 挪进回收站？`);
        if (!dcs) continue;
        const rr = await call('cast_snap', { op: 'delete', file: castFile, ts: res.ts, hard: dcs.hard });
        toast(rr.msg, rr.ok);
        continue;
      }
      return;
    }
  }
  if (act === 'kill') {
    const dct = await confirmDeleteBox('删掉这张表', `把《${castObj.title || ''}》的整张人物表挪进回收站？`);
    if (!dct) return;
    const r = await call('cast_delete', { file: castFile, hard: dct.hard });
    toast(r.msg, r.ok);
    castBook = ''; // QCK-302：表已删，内存归属清空
    castFile = '';
    castObj = null;
    castDirty = false;
    castPeopleDirty = false;
    castEdgesDirty = false;
    castItems = [];
    castItemsRaw = [];
    castItemsCurrent = [];
    castItemsExists = false;
    castItemsWarnings = [];
    itemsDirty = false;
    castItemsNoteDirty = false;
    itemsBagFilter = '';
    castAffilFilter = '';
    castSelI = new Set();
    syncCastSaveStatus();
    syncCastScanBtn();
    return loadNovelCastTab();
  }
}

function castGraphSvg(src, centerName) {
  // QCK-331（QCK-332）：叙事角色/主要势力查表（非人物页首载时全局未就绪也不炸）；值改存原词（含自定义词），类名随取随算
  const nrOf = new Map();
  try {
    for (const pr of castPeople || []) {
      const c = nrClass(pr && pr.nrole);
      if (!c) continue;
      for (const x of [String((pr && pr.name) || '').trim(), ...splitList(pr && pr.aliases)].filter(Boolean)) {
        if (!nrOf.has(x)) nrOf.set(x, nroleRaw(pr.nrole));
      }
    }
  } catch (e) { /* 人物表未装载＝零配色 */ }
  const facImp = new Set();
  try {
    for (const fr of castFactions || []) {
      const x = String((fr && fr.name) || '').trim();
      if (fr && fr.important && x) facImp.add(x);
    }
  } catch (e) { /* 势力表未装载＝零星标 */ }
  const nrSeen = new Set();
  const nrWordSeen = new Set(); // QCK-332：图例按出现过的原词列（含自定义词），保序用数组收集
  let facImpSeen = false;
  const nodes = new Map();
  const edges = [];
  const addNode = (id, label) => {
    if (!nodes.has(id)) nodes.set(id, { id, label: label == null ? id : label });
    else if (label != null) nodes.get(id).label = label;
  };
  let lastEdge = null;
  for (const raw of String(src || '').split('\n')) {
    const line = raw.trim();
    if (!line || /^(graph|flowchart)\s+/i.test(line)) { lastEdge = null; continue; }
    let m = line.match(/^([A-Za-z0-9_]+)\["(.*)"\]$/);
    if (m) { addNode(m[1], m[2]); lastEdge = null; continue; }
    m = line.match(/^([A-Za-z0-9_]+)\s*(-\.->|-->)\s*(?:\|"(.*?)"\|\s*)?([A-Za-z0-9_]+)$/);
    if (m) {
      addNode(m[1], null); addNode(m[4], null);
      lastEdge = { from: m[1], to: m[4], label: m[3] || '', ar: '', br: '', dashed: m[2] === '-.->' };
      edges.push(lastEdge);
      continue;
    }
    m = line.match(/^%%roles\s+ar=(\S*)\s+br=(\S*)$/);
    if (m && lastEdge) { lastEdge.ar = m[1].replace(/_/g, ' '); lastEdge.br = m[2].replace(/_/g, ' '); }
    lastEdge = null;
  }
  const list = [...nodes.values()];
  if (!list.length) return '<p class="muted small">这个人还没有关系可画。</p>';
  const relDelta = (e) => {
    const ar = String(e.ar || '').trim();
    const br = String(e.br || '').trim();
    const gp = (r) => /祖父|祖母|爷爷|奶奶|外公|外婆|外祖父|外祖母|伯祖父|伯祖母|伯公|伯婆|叔公|婶婆|姑婆|舅公|姨婆/.test(r);
    const gc = (r) => /孙子|孙女|外孙|外孙女|侄孙|侄孙女/.test(r);
    const par = (r) => /父亲|母亲|爸爸|妈妈|爹|娘|伯父|伯母|叔叔|叔父|婶|姑|舅|姨|公公|婆婆|岳父|岳母|堂叔|表叔|堂伯|表伯|老师|班主任|师父|主人/.test(r);
    const chi = (r) => /儿子|女儿|侄子|侄女|侄媳|侄辈|侄孙|侄孙女|儿媳|女婿|学生|晚辈|徒弟|奴隶/.test(r);
    if (gp(ar) && gc(br)) return 2;
    if (gp(br) && gc(ar)) return -2;
    if (par(ar) && chi(br)) return 1;
    if (par(br) && chi(ar)) return -1;
    const l = String(e.label || '').replace(/（[^）]*）/g, '').trim();
    if (!l) return 0;
    if (l.includes('祖孙')) return 2;
    if (/父子|父女|母子|母女|叔侄|伯侄|婆媳|师生/.test(l)) return 1;
    return 0;
  };
  const trunc = (s, max) => ([...s].length > max ? [...s].slice(0, max - 1).join('') + '…' : s);
  for (const n of list) {
    const lines = String(n.label || '').split(/<br\s*\/?>/i).map((x) => x.trim()).filter(Boolean);
    n.full = lines[0] || n.id; // CHG-021: 拖动位置存储键用稳定名（标签首行全称，非会重排的序号 id）
    n.name = trunc(lines[0] || n.id, 12);
    n.sub = trunc(lines[1] || '', 16);
    const cw = Math.max([...n.name].length, [...n.sub].length);
    n.w = Math.max(100, Math.min(250, cw * 12.5 + 26));
    n.h = n.sub ? 52 : 34;
  }
  const pad = 58;
  const origIdx = new Map(list.map((n, i) => [n.id, i]));
  // 以主角（当前查看的人物或人物表第一人）与配偶为中心，按关系距离一圈圈向外排。
  // QCK-331：中心优先取 nrole 主角系（男主＞女主＞主角词表序），没有才维持现规则。
  let leadCenter = null;
  for (const cls of ['nr-male', 'nr-female', 'nr-lead']) {
    leadCenter = list.find((n) => {
      const w = nrOf.get(String(n.full || '').trim()) || nrOf.get(String(n.id || '').trim()) || '';
      return w && nrClass(w) === cls;
    });
    if (leadCenter) break;
  }
  const center = leadCenter || (centerName && list.find((n) => n.name === centerName || n.id === centerName || String(n.label || '').split(/<br\s*\/?>/i)[0].trim() === centerName)) || list[0];
  const isSpouseEdge = (e) => {
    const t = [e.label, e.ar, e.br].join(' ');
    return /夫妻|妻子|丈夫|老婆|老公|夫人|相公|妾|妻/.test(t) && !/儿媳|女婿/.test(t);
  };
  const nbrs = new Map(list.map((n) => [n.id, []]));
  for (const e of edges) {
    if (!nodes.has(e.from) || !nodes.has(e.to) || e.from === e.to) continue;
    nbrs.get(e.from).push({ to: e.to, e });
    nbrs.get(e.to).push({ to: e.from, e });
  }
  const spouses = new Set();
  for (const nb of nbrs.get(center.id) || []) if (isSpouseEdge(nb.e)) spouses.add(nb.to);
  const lv = new Map(list.map((n) => [n.id, null]));
  lv.set(center.id, 0);
  const bfs = [center.id];
  for (const sid of spouses) { lv.set(sid, 0); bfs.push(sid); }
  for (let qi = 0; qi < bfs.length; qi++) {
    const u = bfs[qi];
    const lu = lv.get(u) || 0;
    for (const nb of nbrs.get(u) || []) {
      if (lv.get(nb.to) === null) {
        lv.set(nb.to, lu + 1);
        bfs.push(nb.to);
      }
    }
  }
  let maxLv = 1;
  for (const n of list) if (lv.get(n.id) !== null) maxLv = Math.max(maxLv, lv.get(n.id));
  // 没连上任何人的孤立人物并到最外圈，不单独占一层把图撑高。
  for (const n of list) if (lv.get(n.id) === null) lv.set(n.id, maxLv);

  const centerNode = nodes.get(center.id);
  centerNode.px = 0; centerNode.py = 0; centerNode.angle = 0;
  const spouseList = [...spouses].map((id) => nodes.get(id)).filter(Boolean);
  const spouseR = Math.max(140, centerNode.w / 2 + 92);
  spouseList.forEach((n, j) => {
    const a = spouseList.length === 1 ? 0 : (j * Math.PI * 2 / spouseList.length);
    n.angle = a;
    n.px = Math.cos(a) * spouseR;
    n.py = Math.sin(a) * spouseR;
  });
  const maxW = Math.max(...list.map((n) => n.w));
  const baseR = Math.max(255, spouseR + 100);
  const ringGap = Math.max(140, maxW + 40);
  const ringMarks = [];
  let prevR = baseR;
  for (let k = 1; k <= maxLv; k++) {
    const arr = list.filter((n) => lv.get(n.id) === k && n !== centerNode && !spouses.has(n.id));
    if (!arr.length) continue;
    const anchors = arr.map((n, idx) => {
      let sx = 0, sy = 0, cnt = 0;
      for (const nb of nbrs.get(n.id) || []) {
        const ln = nodes.get(nb.to);
        if (!ln || lv.get(nb.to) !== k - 1) continue;
        if (nb.to === center.id) { sx += 1; cnt++; }
        else if (ln.angle !== undefined) { sx += Math.cos(ln.angle); sy += Math.sin(ln.angle); cnt++; }
      }
      return cnt ? Math.atan2(sy, sx) : ((idx / arr.length) * Math.PI * 2 - Math.PI / 2);
    });
    const idxs = arr.map((n, idx) => idx).sort((i, j) => anchors[i] - anchors[j] || origIdx.get(arr[i].id) - origIdx.get(arr[j].id));
    const N = arr.length;
    const step = Math.PI * 2 / N;
    let bestOff = 0, bestErr = Infinity;
    for (let t = 0; t < N; t++) {
      const off = t * step;
      let err = 0;
      for (let pos = 0; pos < N; pos++) {
        let d = Math.abs(anchors[idxs[pos]] - (off + pos * step));
        d = Math.min(d, Math.PI * 2 - d);
        err += d;
      }
      if (err < bestErr) { bestErr = err; bestOff = off; }
    }
    const radius = Math.max(k === 1 ? baseR : prevR + ringGap, ((N * (maxW + 38)) / (Math.PI * 2)) * 1.08);
    ringMarks.push(radius);
    idxs.forEach((idx, pos) => {
      const n = arr[idx];
      const a = bestOff + pos * step;
      n.angle = a;
      n.px = Math.cos(a) * radius;
      n.py = Math.sin(a) * radius;
    });
    prevR = radius;
  }
  // 孤立人物并入最外圈后可能超出 maxLv 环，补一层角度槽。
  if (ringMarks.length === 0) {
    const arr = list.filter((n) => n !== centerNode && !spouses.has(n.id));
    if (arr.length) {
      const radius = baseR + ringGap;
      ringMarks.push(radius);
      arr.forEach((n, i) => {
        const a = -Math.PI / 2 + (i * Math.PI * 2 / arr.length);
        n.angle = a;
        n.px = Math.cos(a) * radius;
        n.py = Math.sin(a) * radius;
      });
    }
  }
  for (const n of list) {
    if (n.px === undefined) {
      n.px = Math.cos(n.angle || 0) * baseR;
      n.py = Math.sin(n.angle || 0) * baseR;
    }
    n.x = n.px - n.w / 2;
    n.y = n.py - n.h / 2;
  }
  let minX = Infinity, minY = Infinity, maxX = -Infinity, maxY = -Infinity;
  for (const n of list) {
    minX = Math.min(minX, n.x); minY = Math.min(minY, n.y);
    maxX = Math.max(maxX, n.x + n.w); maxY = Math.max(maxY, n.y + n.h);
  }
  const shiftX = pad - minX, shiftY = pad - minY;
  for (const n of list) { n.x += shiftX; n.y += shiftY; n.px += shiftX; n.py += shiftY; }
  const W = Math.max(maxX - minX + pad * 2, 300);
  const H = Math.max(maxY - minY + pad * 2, 260);
  const cPos = { x: centerNode.px, y: centerNode.py };
  const pos = new Map(list.map((n) => [n.id, n]));
  const edgeEls = [];
  const labels = [];
  const boxes = list.map((n) => ({ x: n.x, y: n.y, w: n.w, h: n.h }));
  const edgePoint = (n, tx, ty) => {
    const nx = n.x + n.w / 2, ny = n.y + n.h / 2;
    const dx = tx - nx, dy = ty - ny;
    if (!dx && !dy) return { x: nx, y: ny };
    const sx = dx ? (n.w / 2) / Math.abs(dx) : Infinity;
    const sy = dy ? (n.h / 2) / Math.abs(dy) : Infinity;
    const t = Math.min(sx, sy);
    return { x: nx + dx * t, y: ny + dy * t };
  };
  const segHitsRect = (x1, y1, x2, y2, r, pad2 = 2) => {
    const xmin = r.x - pad2, ymin = r.y - pad2, xmax = r.x + r.w + pad2, ymax = r.y + r.h + pad2;
    if ((x1 < xmin && x2 < xmin) || (x1 > xmax && x2 > xmax) || (y1 < ymin && y2 < ymin) || (y1 > ymax && y2 > ymax)) return false;
    const dx = x2 - x1, dy = y2 - y1;
    let t0 = 0, t1 = 1;
    const clip = (pp, q) => {
      if (pp === 0) return q >= 0;
      const rr = q / pp;
      if (pp < 0) { if (rr > t1) return false; if (rr > t0) t0 = rr; }
      else { if (rr < t0) return false; if (rr < t1) t1 = rr; }
      return true;
    };
    return clip(-dx, x1 - xmin) && clip(dx, xmax - x1) && clip(-dy, y1 - ymin) && clip(dy, ymax - y1) && t0 <= t1;
  };
  const renderedEdges = [];
  for (const e of edges) {
    const a = pos.get(e.from), b = pos.get(e.to);
    if (!a || !b || a === b) continue;
    const ac = { x: a.x + a.w / 2, y: a.y + a.h / 2 };
    const bc = { x: b.x + b.w / 2, y: b.y + b.h / 2 };
    const p1 = edgePoint(a, bc.x, bc.y);
    const p2 = edgePoint(b, ac.x, ac.y);
    const mx = (p1.x + p2.x) / 2, my = (p1.y + p2.y) / 2;
    const vx = p2.x - p1.x, vy = p2.y - p1.y;
    const len = Math.hypot(vx, vy) || 1;
    const bow = len * 0.10 * (String(e.from) < String(e.to) ? 1 : -1);
    const qx = mx - vy / len * bow, qy = my + vx / len * bow;
    const d = `M${p1.x.toFixed(1)},${p1.y.toFixed(1)} Q${qx.toFixed(1)},${qy.toFixed(1)} ${p2.x.toFixed(1)},${p2.y.toFixed(1)}`;
    const samples = [];
    for (let si = 0; si <= 14; si++) {
      const t = si / 14, u = 1 - t;
      samples.push({ x: u * u * p1.x + 2 * u * t * qx + t * t * p2.x, y: u * u * p1.y + 2 * u * t * qy + t * t * p2.y });
    }
    renderedEdges.push({ e, p1, p2, qx, qy, samples });
    edgeEls.push(`<path class="cg-edge${e.dashed ? ' cg-dashed' : ''}" data-a="${esc(e.from)}" data-b="${esc(e.to)}" d="${d}" marker-end="url(#cg-arrow)"/>`);
  }
  for (let ei = 0; ei < renderedEdges.length; ei++) {
    const { e, p1, p2, qx, qy } = renderedEdges[ei];
    if (!e.label) continue;
    const label = String(e.label);
    const lw = [...label].length * 11.5 + 12;
    const lh = 18;
    const ts = [0.5, 0.38, 0.62, 0.28, 0.72, 0.18, 0.82, 0.1, 0.9];
    const offs = [0, 14, -14, 26, -26, 38, -38, 52, -52, 66, -66, 80, -80];
    let best = null;
    for (const t of ts) {
      const u = 1 - t;
      const bx = u * u * p1.x + 2 * u * t * qx + t * t * p2.x;
      const by = u * u * p1.y + 2 * u * t * qy + t * t * p2.y;
      const tx = 2 * u * (qx - p1.x) + 2 * t * (p2.x - qx);
      const ty = 2 * u * (qy - p1.y) + 2 * t * (p2.y - qy);
      const tl = Math.hypot(tx, ty) || 1;
      const nx = -ty / tl, ny = tx / tl;
      for (const off of offs) {
        const cx = bx + nx * off, cy = by + ny * off;
        const r = { x: cx - lw / 2, y: cy - lh / 2, w: lw, h: lh };
        let score = Math.abs(off) * 0.5;
        for (const b of boxes) {
          if (r.x < b.x + b.w + 4 && r.x + r.w > b.x - 4 && r.y < b.y + b.h + 4 && r.y + r.h > b.y - 4) score += 10000;
        }
        for (const l of labels) {
          if (r.x < l.x + l.w + 4 && r.x + r.w > l.x - 4 && r.y < l.y + l.h + 4 && r.y + r.h > l.y - 4) score += 5000;
        }
        let hitOther = 0;
        for (let j = 0; j < renderedEdges.length; j++) {
          if (j === ei) continue;
          const sm = renderedEdges[j].samples;
          for (let si = 0; si < sm.length - 1; si++) {
            if (segHitsRect(sm[si].x, sm[si].y, sm[si + 1].x, sm[si + 1].y, r, 2)) { hitOther++; break; }
          }
        }
        score += hitOther * 1000;
        if (!best || score < best.score) best = { score, r, cx, cy };
        if (score === 0) break;
      }
      if (best && best.score === 0) break;
    }
    labels.push({ x: best.r.x, y: best.r.y, w: lw, h: lh, text: label, cx: best.cx, cy: best.cy, a: e.from, b: e.to });
  }
  const p = [];
  for (const r of ringMarks) p.push(`<circle class="cg-ring" cx="${cPos.x.toFixed(1)}" cy="${cPos.y.toFixed(1)}" r="${r.toFixed(1)}"/>`);
  p.push(...edgeEls);
  for (const n of list) {
    const key = String(n.full || '').trim();
    const nw = nrOf.get(key) || nrOf.get(String(n.id || '').trim()) || '';
    const nr = nw ? nrClass(nw) : '';
    if (nr) nrSeen.add(nr);
    if (nw) nrWordSeen.add(nw);
    const imp = facImp.has(key) || facImp.has(String(n.id || '').trim());
    if (imp) facImpSeen = true;
    p.push(`<g class="cg-node${nr ? ' ' + nr : ''}${imp ? ' nr-fac-imp' : ''}" data-id="${esc(n.id)}" data-name="${esc(n.full)}">`);
    p.push(`<rect class="cg-box" x="${n.x.toFixed(1)}" y="${n.y.toFixed(1)}" width="${n.w.toFixed(1)}" height="${n.h}" rx="9"/>`);
    if (n.sub) {
      p.push(`<text class="cg-name" x="${(n.x + n.w / 2).toFixed(1)}" y="${(n.y + 21).toFixed(1)}" text-anchor="middle">${imp ? '★ ' : ''}${esc(n.name)}</text>`);
      p.push(`<text class="cg-kinds" x="${(n.x + n.w / 2).toFixed(1)}" y="${(n.y + 39).toFixed(1)}" text-anchor="middle">${esc(n.sub)}</text>`);
    } else {
      p.push(`<text class="cg-name" x="${(n.x + n.w / 2).toFixed(1)}" y="${(n.y + 22).toFixed(1)}" text-anchor="middle">${imp ? '★ ' : ''}${esc(n.name)}</text>`);
    }
    p.push('</g>');
  }
  for (const l of labels) {
    p.push(`<g class="cg-lbl-g" data-a="${esc(l.a)}" data-b="${esc(l.b)}">`);
    p.push(`<rect class="cg-lbl-bg" x="${l.x.toFixed(1)}" y="${l.y.toFixed(1)}" width="${l.w.toFixed(1)}" height="${l.h}" rx="9"/>`);
    p.push(`<text class="cg-lbl" x="${l.cx.toFixed(1)}" y="${(l.cy + 4).toFixed(1)}" text-anchor="middle">${esc(l.text)}</text>`);
    p.push('</g>');
  }
  // QCK-331（QCK-332）：图例＝只列本图出现过的角色词（含自定义词，按排序词表序在前、自定义按首次出现）；势力图出现主要势力时补列金星标项。
  const legendWords = NROLE_SORT_ORDER.filter((wd) => nrWordSeen.has(wd))
    .concat([...nrWordSeen].filter((wd) => !NROLE_WORDS.includes(wd)));
  const legendItems = legendWords
    .map((wd) => `<span class="nr-lg"><i class="nr-chip ${NROLE_CLS[wd] || 'nr-custom'}"></i>${esc(wd)}</span>`);
  if (facImpSeen) legendItems.push('<span class="nr-lg"><i class="nr-chip nr-fac-imp"></i>主要势力★</span>');
  const legend = legendItems.length ? `<div class="cg-nr-legend">${legendItems.join('')}</div>` : '';
  return `<svg xmlns="http://www.w3.org/2000/svg" width="${Math.ceil(W)}" height="${Math.ceil(H)}" viewBox="0 0 ${Math.ceil(W)} ${Math.ceil(H)}" data-center-id="${esc(center.id)}"><defs><marker id="cg-arrow" viewBox="0 0 10 10" refX="9" refY="5" markerWidth="7" markerHeight="7" orient="auto-start-reverse"><path d="M0,0 L10,5 L0,10 z" class="cg-arrowhead"/></marker></defs>${p.join('')}</svg>${legend}`;
}

async function onCastRowAct(act) {
  if (!castFile || !castObj) return toast('这本书还没建人物表：先点「给这本书建人物表…」', false);
  if (act === 'padd') {
    castPeople.push({ orig: {}, name: '', sex: '', age: '', kinds: '', aliases: '', generic: false });
    setPeopleDirty();
    renderCastEditors();
  } else if (act === 'pdel') {
    if (!castSelP.size) return toast('先在人物表里点选要删的行', false);
    const gone = castPeople.filter((_, i) => castSelP.has(i));
    const names = new Set();
    for (const p of gone) {
      const n = (p.name || '').trim();
      if (n) names.add(n);
      for (const al of splitList(p.aliases)) names.add(al);
    }
    const pcanon = personCanonMap(castPeople);
    const stdOfP = (x) => { const t = String(x || '').trim(); return pcanon[t] || t; };
    const stds = new Set([...names].map(stdOfP));
    const hit = castEdges.filter((e) => stds.has(stdOfP(e.a)) || stds.has(stdOfP(e.b))).length;
    // CHG-016：确认框加两个默认不勾的级联勾选；关系行删除由无条件改为勾选驱动（设计稿 pdel 第 2 步）
    const fmt = await formBox('删除人物', [
      { key: 'del_edges', label: '同时删除该人物的人物关系行（甲/乙任一端命中标准名或别称）', type: 'check', value: false },
      { key: 'del_items', label: '同时删除该人物为唯一持有人或归属人＝该人物的物品行（多持有人物品只除名，走既有守卫）', type: 'check', value: false },
    ], { hint: `将删除 ${gone.length} 个人物。\n勾选关系选项将连带删除 ${hit} 条关系行；不勾选＝关系行与物品行保留，保存时由校验清理悬空引用。\n删除前自动留一个保存点，可在「保存点」里恢复。继续？` });
    if (!fmt) return;
    if (castDirty && !(await saveCast())) return;
    if (castFile) {
      const sr = await call('cast_snap', { op: 'save', file: castFile, title: '删人物前自动保存点' });
      if (!sr || !sr.ok) toast('自动保存点没留成：' + ((sr && sr.msg) || ''), false);
    }
    const cr = cascadePersonDelete(castEdges, castItems, [...names], { delEdges: !!fmt.del_edges, delItems: !!fmt.del_items }, pcanon);
    castPeople = castPeople.filter((_, i) => !castSelP.has(i));
    if (cr.counts.edges) { castEdges = cr.edges; castSelE = new Set(); setEdgesDirty(); }
    if (cr.counts.items) { castItems = cr.items; castSelI = new Set(); setItemsDirty(); }
    if (names.has(castRelPerson) || stds.has(stdOfP(castRelPerson))) castRelPerson = (castPeople[0] && (castPeople[0].name || '').trim()) || '';
    castSelP = new Set();
    setPeopleDirty();
    renderCastEditors();
    const pb = [`删 ${gone.length} 个人物`];
    if (cr.counts.edges) pb.push(`${cr.counts.edges} 关系行`);
    if (cr.counts.items) pb.push(`${cr.counts.items} 物品行`);
    if (!fmt.del_edges && !fmt.del_items) pb.push('引用保存时由校验清理');
    toast(`已${pb.join('＋')}，已自动留底`, true);
  } else if (act === 'eadd') {
    castEdges.push({ orig: {}, a: castRelPerson || '', ar: '', b: '', br: '', rel: '', aa: '', ba: '', layer: 1 });
    setEdgesDirty();
    renderCastEditors();
  } else if (act === 'ecopy') {
    if (!castSelE.size) return toast('先在关系表里点选要复制的行', false);
    [...castSelE].sort().forEach((i) => castEdges.push(Object.assign({}, castEdges[i], { orig: {} })));
    setEdgesDirty();
    renderCastEditors();
  } else if (act === 'edel') {
    if (!castSelE.size) return toast('先在关系表里点选要删的行', false);
    castEdges = castEdges.filter((_, i) => !castSelE.has(i));
    castSelE = new Set();
    setEdgesDirty();
    renderCastEditors();
  } else if (act === 'fgraph') {
    await openFactionGraph();
  } else if (act === 'nrole') {
    if (castDirty && !(await saveCast())) return;
    if (!(await confirmBox('重推叙事角色', '让模型按叙事视角推理这本书的叙事角色与主要势力并回填人物表/势力表：\n\n· 有正文＝读全书正文；没正文的新书＝用续写蓝图＋作者构想＋必须遵守。\n· 人物表里手动改过叙事角色的行不会被覆盖；势力星标只填空缺（你点过的星标保留）。\n· 完成后自动刷新人物表；改错了可用「保存点」还原。'))) return;
    const s = nvSrv();
    await startNovelJob('cast_infer_roles', { ...s });
  } else if (act === 'psort') {
    castPeople = sortPeopleByRole(castPeople, LEAD_ROLE_WORDS);
    castSelP = new Set(); // 行序已变，旧下标选择作废
    setPeopleDirty();
    renderCastEditors();
    toast(`已按身份重排 ${castPeople.length} 行（叙事角色/主角前置，其余按出场次数降序）：未落盘，点「保存」生效`, true);
  } else if (act === 'fadd') {
    castFactions.push({ orig: {}, name: '', aliases: '', type: '', parent: '', desc: '', cues: '', important: false });
    setFacDirty();
    renderCastEditors();
  } else if (act === 'fdel') {
    if (!castSelF.size) return toast('先在势力表里点选要删的行', false);
    const selF = castFactions.filter((_, i) => castSelF.has(i));
    const gone = selF.map((f) => (f.name || '').trim()).filter(Boolean);
    if (!gone.length) return toast('选中的势力行没有标准名，本来就不会存盘；直接取消勾选即可', false);
    const removed = new Set(gone);
    // 连带数预告，口径同 core faction_prune_cascade（归一后指向被删标准名）；真级联在 core 保存时执行。
    const canon = facCanonMap();
    const stdOf = (x) => { const t = String(x || '').trim(); return canon[t] || t; };
    let evN = 0;
    let feN = 0;
    let parN = 0;
    for (const p0 of castPeople) for (const e0 of p0.affil || []) if (removed.has(stdOf(e0.f))) evN++;
    for (const e0 of castFedges) if (removed.has(stdOf(e0.a)) || removed.has(stdOf(e0.b))) feN++;
    for (const f0 of castFactions) {
      if (removed.has((f0.name || '').trim())) continue;
      if (removed.has(stdOf(f0.parent))) parN++;
    }
    // CHG-016：确认框加两个默认不勾的级联勾选；全不勾＝只删势力行＋core 清引用（现行为）
    const fmt = await formBox('删除势力', [
      { key: 'del_people', label: '同时删除仅归属该势力的人物行（多归属人物只清除对该势力的归属事件）', type: 'check', value: false },
      { key: 'del_items', label: '同时删除归属人＝该势力的物品行', type: 'check', value: false },
    ], { hint: `将删除 ${gone.length} 个势力（${gone.join('、')}）。\n不勾选＝只删势力行：保存后程序连带清理人物归属事件 ${evN} 条、势力关系 ${feN} 行、上级势力指向 ${parN} 处。\n勾选的级联在确认前先算；保存前自动留底，可在「势力表保存点」里恢复。` });
    if (!fmt) return;
    const cascadeOn = !!(fmt.del_people || fmt.del_items);
    if (cascadeOn) {
      if (castDirty && !(await saveCast())) return;
      const sr = await call('cast_snap', { op: 'save', file: castFile, title: '删势力级联前自动保存点' });
      if (!sr || !sr.ok) toast('自动保存点没留成：' + ((sr && sr.msg) || ''), false);
    }
    // 顺序不能反：先用人物/物品级联（要用删除前的 derived 现值），最后才删势力行与清映射
    let peopleWork = castPeople, edgesWork = castEdges, itemsWork = castItems;
    const cc = { people: 0, edges: 0, affilEv: 0, items: 0 };
    const gonePeople = new Set();
    if (cascadeOn) {
      for (const row of selF) {
        const std = (row.name || '').trim();
        if (!std) continue;
        const cr = cascadeFacDelete(peopleWork, castFacDerived, edgesWork, itemsWork,
          { std, names: [std, ...splitList(row.aliases)] },
          { delPeople: !!fmt.del_people, delItems: !!fmt.del_items }, canon);
        peopleWork = cr.people; edgesWork = cr.edges; itemsWork = cr.items;
        cc.people += cr.counts.people; cc.edges += cr.counts.edges; cc.affilEv += cr.counts.affilEv; cc.items += cr.counts.items;
        for (const n of cr.removedPeople) gonePeople.add(n);
      }
    }
    if (cc.people || cc.affilEv) {
      castPeople = peopleWork;
      for (const n of gonePeople) { delete castFacDerived[n]; delete castFacEvents[n]; }
      for (const pp of castPeople) { const pn = (pp.name || '').trim(); if (pn && Object.prototype.hasOwnProperty.call(castFacEvents, pn)) castFacEvents[pn] = (pp.affil || []).slice(); }
      if (gonePeople.has((castRelPerson || '').trim())) castRelPerson = (castPeople[0] && (castPeople[0].name || '').trim()) || '';
      castSelP = new Set();
      setPeopleDirty();
    }
    if (cc.edges) { castEdges = edgesWork; castSelE = new Set(); setEdgesDirty(); }
    if (cc.items) { castItems = itemsWork; castSelI = new Set(); setItemsDirty(); }
    castFactions = castFactions.filter((_, i) => !castSelF.has(i));
    for (const nm of Object.keys(castFacDerived)) castFacDerived[nm] = (castFacDerived[nm] || []).filter((x) => !removed.has(x));
    castSelF = new Set();
    setFacDirty();
    renderCastEditors();
    const fb = [`删 ${gone.length} 个势力`];
    if (cc.people) fb.push(`${cc.people} 人物行`);
    if (cc.edges) fb.push(`${cc.edges} 关系行`);
    if (cc.affilEv) fb.push(`${cc.affilEv} 条归属事件`);
    if (cc.items) fb.push(`${cc.items} 物品行`);
    if (!cascadeOn) fb.push(`另有引用待保存时清理（归属 ${evN} / 势力关系 ${feN} / 上级 ${parN}）`);
    toast(`已${fb.join('＋')}，已自动留底`, true);
  } else if (act === 'feadd') {
    castFedges.push({ orig: {}, a: '', b: '', rel: '', cues: '' });
    setFacDirty();
    renderCastEditors();
  } else if (act === 'fedel') {
    if (!castSelFE.size) return toast('先在势力关系表里点选要删的行', false);
    castFedges = castFedges.filter((_, i) => !castSelFE.has(i));
    castSelFE = new Set();
    setFacDirty();
    renderCastEditors();
  } else if (act === 'fdedup') {
    // CHG-033：手动去重入口——pending 直接开弹框；已绑拒收（提供解绑）；未绑才起扫描 job。
    const st = await refreshFactionDedupState();
    if (!st) return toast('去重状态读取失败', false);
    if (!st.fac_exists || !st.fac_n) return toast('还没建势力表', false);
    if (st.has_pending) return openFactionDedupModal(st.groups || []);
    if (st.bound) {
      const res = await modal(
        '势力去重：先解绑归属',
        `<p class="modal-msg">人物表已有归属绑定：去重必须先于绑定（去重后才绑），挂着已绑归属时不许提案。<br><br>点「解绑全部归属」会清空人物表全部归属事件（改前自动留底），然后可重新跑去重。</p>`,
        [
          { label: '知道了', value: { act: 'close' }, cls: 'btn-ghost' },
          { label: '解绑全部归属', value: { act: 'unbind' }, cls: 'btn-danger' },
        ],
        { width: 620, height: 300 }
      );
      if (res && res.act === 'unbind') {
        if (!(await confirmBox('解绑全部归属', '清空人物表上所有人的归属事件（势力加入/退出），改前自动留底可回导。确定？'))) return;
        const rr = await call('faction_affil_unbind', { file: castFile });
        toast(rr.msg, rr.ok);
        if (rr.ok) await loadCastFile(castFile);
      }
      return;
    }
    if (st.fac_n < 2) return toast('势力不足两个，无需去重', false);
    const go = await confirmBox('势力语义去重', `让本地模型通读势力表（${st.fac_n} 行）判「异名同势力」疑似组：只判不改表，判出后开确认弹框，你勾选确认才机械合并。<br>本步不碰人物表归属。开始？`);
    if (!go) return;
    const s = nvSrv();
    const started = await startNovelJob('faction_dedup_scan', { ...s });
    if (!started) return;
    const js = await chg033WaitNovelIdle(20 * 60 * 1000);
    if (js && js.timeout) return toast('去重扫描还没结束（超时退出等待），完成后可再点「势力去重」', false);
    const last = (js && js.last) || {};
    const st2 = await refreshFactionDedupState();
    if (st2 && st2.has_pending) {
      toast(`去重扫描完成：判出 ${st2.groups.length} 组待确认`, true);
      return openFactionDedupModal(st2.groups || []);
    }
    toast(last.msg || '去重扫描完成：没判出疑似重复势力', last.ok !== false);
  } else if (act === 'fsnap') {
    if (castFacDirty && !(await confirmBox('有未保存的势力改动', '点确定放弃当前未保存的势力改动并列出保存点。'))) return;
    castFacDirty = false;
    syncCastSaveStatus();
    while (true) {
      const r = await call('cast_snap', { op: 'list', file: castFile, fac: true });
      const rows = r.rows || [];
      const html =
        `<div class="btn-row"><button type="button" class="ibtn ibtn-sm" data-cfnew data-tip="给势力表存保存点\n\n给当前势力表存一个保存点，可回导" title="给势力表存保存点" aria-label="给势力表存保存点">${ICONS.snap}</button></div>` +
        (rows.length
          ? `<div class="table-wrap"><table><thead><tr><th>时间</th><th>标题</th><th>势力/关系</th><th>操作</th></tr></thead><tbody>` +
            rows
              .map(
                (x) => `<tr><td class="mono">${esc(x.ts)}</td><td>${esc(x.title || '')}</td><td class="mono">${x.people}/${x.edges}</td>
              <td><button type="button" class="ibtn ibtn-sm" data-cfsback="${esc(x.ts)}" title="把势力表回导到这一份">${ICONS.snapback}</button> <button type="button" class="ibtn ibtn-sm ibtn-danger" data-cfsdel="${esc(x.ts)}" title="删保存点">${ICONS.del}</button></td></tr>`
              )
              .join('') +
            '</tbody></table></div>'
          : '<p class="muted">还没有势力表保存点（势力表文件不在时先加行保存一次）</p>');
      const res = await modal('势力表保存点', html, [{ label: '关闭', value: { act: 'close' }, cls: 'btn-ghost' }], { width: 780, height: 540, script: 'cast_fsnap' });
      if (!res || res.act === 'close' || !res.act) return;
      if (res.act === 'new') {
        const f = await formBox('存势力表保存点', [{ key: 'title', label: '名字（可空）' }]);
        if (f) {
          const rr = await call('cast_snap', { op: 'save', file: castFile, fac: true, title: f.title || '' });
          toast(rr.msg, rr.ok);
        }
        continue;
      }
      if (res.act === 'back') {
        if (!(await confirmBox('回导势力表', `把势力表回到 ${res.ts}？回导前的当前表会自动留底进回收站。`))) continue;
        const rr = await call('cast_snap', { op: 'restore', file: castFile, fac: true, ts: res.ts });
        toast(rr.msg, rr.ok);
        loadCastFile(castFile);
        return;
      }
      if (res.act === 'del') {
        const dcs = await confirmDeleteBox('删势力表保存点', `把 ${res.ts} 挪进回收站？`);
        if (!dcs) continue;
        const rr = await call('cast_snap', { op: 'delete', file: castFile, fac: true, ts: res.ts, hard: dcs.hard });
        toast(rr.msg, rr.ok);
        continue;
      }
      return;
    }
  } else if (act === 'iadd') {
    castItems.push({ orig: {}, name: '', cat: '器物', grade: '', qty: 1, state: '完好', where: '背包', holders: '', ownerType: '', ownerName: '', desc: '', pos: '普通', rank: 0, note: '', slot: '', events: [] });
    setItemsDirty();
    renderItemsEditors();
  } else if (act === 'idel') {
    if (itemsBagFilter) return toast('先清除持有者过滤再删行', false);
    if (!castSelI.size) return toast('先在物品表里点选要删的行', false);
    const gone = castItems.filter((_, i) => castSelI.has(i)).map((it) => (it.name || '').trim()).filter(Boolean);
    const evN = castItems.filter((_, i) => castSelI.has(i)).reduce((a, it) => a + (it.events || []).length, 0);
    if (!(await confirmBox('删除物品', `将删除 ${gone.length} 件物品（${gone.slice(0, 6).join('、')}${gone.length > 6 ? ' 等' : ''}）。\n\n事件随行连带删除（${evN} 条）。保存前自动给物品账留底，可在「物品账保存点」里恢复。继续？`))) return;
    castItems = castItems.filter((_, i) => !castSelI.has(i));
    castSelI = new Set();
    setItemsDirty();
    renderItemsEditors();
    toast(`已删 ${gone.length} 件物品（事件随行），点「保存」落盘生效`, true);
  } else if (act === 'isnap') {
    if (itemsDirty && !(await confirmBox('有未保存的物品改动', '点确定放弃当前未保存的物品改动并列出保存点。'))) return;
    itemsDirty = false;
    syncCastSaveStatus();
    while (true) {
      const r = await call('cast_snap', { op: 'list', file: castFile, it: true });
      const rows = r.rows || [];
      const html =
        `<div class="btn-row"><button type="button" class="ibtn ibtn-sm" data-cinew data-tip="给物品账存保存点\n\n给当前物品账存一个保存点，可回导" title="给物品账存保存点" aria-label="给物品账存保存点">${ICONS.snap}</button></div>` +
        (rows.length
          ? `<div class="table-wrap"><table><thead><tr><th>时间</th><th>标题</th><th>物品/事件</th><th>操作</th></tr></thead><tbody>` +
            rows
              .map(
                (x) => `<tr><td class="mono">${esc(x.ts)}</td><td>${esc(x.title || '')}</td><td class="mono">${x.people}/${x.edges}</td>
              <td><button type="button" class="ibtn ibtn-sm" data-cisback="${esc(x.ts)}" title="把物品账回导到这一份">${ICONS.snapback}</button> <button type="button" class="ibtn ibtn-sm ibtn-danger" data-cidel="${esc(x.ts)}" title="删保存点">${ICONS.del}</button></td></tr>`
              )
              .join('') +
            '</tbody></table></div>'
          : '<p class="muted">还没有物品账保存点（物品账文件不在时先加行保存一次）</p>');
      const res = await modal('物品账保存点', html, [{ label: '关闭', value: { act: 'close' }, cls: 'btn-ghost' }], { width: 780, height: 540, script: 'cast_isnap' });
      if (!res || res.act === 'close' || !res.act) return;
      if (res.act === 'new') {
        const f = await formBox('存物品账保存点', [{ key: 'title', label: '名字（可空）' }]);
        if (f) {
          const rr = await call('cast_snap', { op: 'save', file: castFile, it: true, title: f.title || '' });
          toast(rr.msg, rr.ok);
        }
        continue;
      }
      if (res.act === 'back') {
        if (!(await confirmBox('回导物品账', `把物品账回到 ${res.ts}？回导前的当前账会自动留底进回收站。`))) continue;
        const rr = await call('cast_snap', { op: 'restore', file: castFile, it: true, ts: res.ts });
        toast(rr.msg, rr.ok);
        loadCastFile(castFile);
        return;
      }
      if (res.act === 'del') {
        const dcs = await confirmDeleteBox('删物品账保存点', `把 ${res.ts} 挪进回收站？`);
        if (!dcs) continue;
        const rr = await call('cast_snap', { op: 'delete', file: castFile, it: true, ts: res.ts, hard: dcs.hard });
        toast(rr.msg, rr.ok);
        continue;
      }
      return;
    }
  } else if (act === 'ecall') {
    if (castDirty && !(await saveCast())) return;
    if (!(await confirmBox('补全空称呼', '让本地模型根据完整人物表（含年龄/辈分、性别、身份、别称）、现有关系和本书原文，推理关系表里空着的称呼并补上？\n\n只补空位，不覆盖已有称呼，不增删关系。'))) return;
    const s = nvSrv();
    await startNovelJob('cast_calls_fill', { ...s });
  } else if (act === 'sadd') {
    // QCK-335：装备栏——手建槽位行（默认互斥占位，保存即建表）
    castSlots.push({ orig: {}, name: '', cap: 1, src: '', note: '', who: '', man: true });
    slotsSel = new Set([castSlots.length - 1]);
    setSlotsDirty();
    renderSlotsEditors();
  } else if (act === 'sdel') {
    if (!slotsSel.size) return toast('先在槽位定义表里点选要删的行', false);
    const gone = castSlots.filter((_, i) => slotsSel.has(i)).map((sl) => (sl.name || '').trim()).filter(Boolean);
    if (!(await confirmBox('删除槽位行', `将删除 ${gone.length} 个槽位定义（${gone.slice(0, 6).join('、')}${gone.length > 6 ? ' 等' : ''}）及其例外行。\n\n占用快照在保存后按盘上物品账机械重算。继续？`))) return;
    castSlots = castSlots.filter((_, i) => !slotsSel.has(i));
    const goneSet = new Set(gone);
    castSlotExc = castSlotExc.filter((e) => !goneSet.has((e.slot || '').trim()));
    slotsSel = new Set();
    slotsExcExpanded = new Set();
    setSlotsDirty();
    renderSlotsEditors();
  } else if (act === 'sre') {
    // QCK-335：槽位重提（novel_job kind）——差异文本＋slots_preview 预览过目，确认才合并
    if (castDirty && !(await saveCast())) return;
    const s = nvSrv();
    await startNovelJob('cast_slots_reextract', { ...s });
  } else if (act === 'recheck') {
    if (castDirty && !(await saveCast())) return;
    const s = nvSrv();
    await startNovelJob('cast_age_recheck', { ...s });
  } else if (act === 'reextract') {
    if (castDirty && !(await saveCast())) return;
    const go = await confirmBox('重新提取人物表', `将把当前人物表（${castPeople.length} 人 / ${castEdges.length} 条关系）挪进回收站（可还原），再用原书 txt 整本从零重扫人物与关系，接着复核关系、复核年龄。\n\n原书 txt 不在了会拒绝执行，旧表不会被动。是否继续？`);
    if (!go) return;
    const s = nvSrv();
    await startNovelJob('cast_reextract', { ...s });
  } else if (act === 'graph') {
    if (castDirty && !(await saveCast())) return;
    const r = await call('cast_view', { file: castFile });
    if (!r.ok) return toast(r.msg, false);
    window._castGraph = { mermaid: r.mermaid, dot: r.dot, mermaid_all: r.mermaid_all || '', dot_all: r.dot_all || '', has_secondary: !!r.has_secondary, note: r.graph_note };
    const centerName = castRelPerson || (castPeople[0] && castPeople[0].name) || '';
    const hasSecond = !!r.has_secondary && !!(r.mermaid_all || '');
    const svg = castGraphSvg(r.mermaid, centerName);
    const svgAll = hasSecond ? castGraphSvg(r.mermaid_all, centerName) : '';
    const m = svg.match(/width="(\d+)" height="(\d+)"/);
    const gw = m ? Number(m[1]) : 640, gh = m ? Number(m[2]) : 480;
    const dw = Math.max(720, Math.min(1200, gw + 120));
    const dh = Math.max(480, Math.min(860, gh + 180));
    const html = `<div class="graph-viewer" data-center="${esc(centerName)}" data-book="${esc(curBook || (castObj && castObj.title) || '')}">
      <div class="graph-tools">
        <button type="button" class="btn-ghost small" data-gzoom="out" title="缩小">－</button>
        <span id="gzoom_val" class="hint mono">100%</span>
        <button type="button" class="btn-ghost small" data-gzoom="in" title="放大">＋</button>
        <button type="button" class="ibtn ibtn-sm" data-gzoom="fit" data-tip="适应窗口\n\n缩放到适应窗口" title="适应窗口" aria-label="适应窗口">${ICONS.target}</button>
        <button type="button" class="btn-ghost small" data-gzoom="100" title="恢复 100%">100%</button>
        <button type="button" class="ibtn ibtn-sm" data-greset="1" data-tip="重置布局\n\n清除本图手动拖动的位置，恢复自动布局" title="重置布局" aria-label="重置布局">${ICONS.refresh}</button>
        <button type="button" class="ibtn ibtn-sm" data-gfocus="toggle" id="gfocus_btn" disabled data-tip="聚焦\n\n聚焦选中人物及其直接关系人" title="聚焦选中人物及其直接关系人" aria-label="聚焦">${ICONS.view}</button>
        <button type="button" class="ibtn ibtn-sm" data-glayer="toggle" id="glayer_btn" aria-pressed="false" data-tip="${hasSecond ? '显示第二关系\n\n打开后同时画第二/第三关系（虚线）' : '本书没有第二关系'}"${hasSecond ? ' title="打开后同时画第二/第三关系（虚线）"' : ' disabled title="本书没有第二关系"'} aria-label="显示第二关系">${ICONS.graph}</button>
        <span class="hint small">Ctrl+滚轮缩放 · 按住拖动平移 · 单击人物只看其关系边，双击人物或点「聚焦」看直接关系网，双击空白恢复 · 拖动人物框手动摆位（自动记住）</span>
      </div>
      <div class="g-src hidden" data-gsrc="mermaid">${svg}</div>
      ${hasSecond ? `<div class="g-src hidden" data-gsrc="mermaid_all">${svgAll}</div>` : ''}
      <div class="cast-graph graph-stage" id="g_stage" data-gvariant="main">${svg}</div>
    </div>`;
    await modal(`关系图 · ${curBook || castObj.title || ''}`, html, [
      { label: '关闭', value: 1, cls: 'btn-primary' },
    ], { width: dw, height: dh, script: 'graph_view' });
  }
}

// ---------------------------------------------------------------- 第 4 页：ComfyUI

let comfyCatalog = [];
const COMFY_TASKS = ['文生图', '图生图', '文生视频', '图生视频'];
const COMFY_TYPES = ['无审核', '有审核'];

async function refreshComfy() {
  const s = await call('comfy_view', {});
  $('comfy-sum').textContent = s.alive ? `在跑 · 队列 ${s.running} 运行 / ${s.pending} 排队 · 显存 ${s.vram_used_mib}/${s.vram_total_mib} MiB` : '未运行';
  $('comfy-detail').textContent =
    `URL: ${s.url}\n存活: ${s.alive} · 队列: 运行 ${s.running} / 排队 ${s.pending} · 显存: ${s.vram_used_mib} / ${s.vram_total_mib} MiB · PID: ${s.pid ?? '无'}${s.pid_note ? '（' + s.pid_note + '）' : ''}`;
  // 按钮跟着实体走：没跑只给「启动」，跑起来了才给「打开页面 / 释放显存 / 关闭」
  $('cm-btn-start').classList.toggle('hidden', s.alive);
  ['open', 'free', 'close'].forEach((k) => $('cm-btn-' + k).classList.toggle('hidden', !s.alive));
  comfyCatalog = s.catalog || [];
  paintComfyCatalog();
  setTimeout(ensureTableResize, 0);
}

function paintComfyCatalog() {
  // 按模型 ID 去重：同一个模型跨文生图/图生图/…只占一行；不管类型（有/无审核）
  const byId = new Map();
  comfyCatalog.forEach((r) => {
    const id = r.name || '';
    if (!byId.has(id)) byId.set(id, { id, typ: r.typ || '', tasks: new Set(), notes: [] });
    const it = byId.get(id);
    it.tasks.add(r.task);
    if (r.note && !it.notes.includes(r.note)) it.notes.push(r.note);
  });
  const filt = ($('comfy-filt') && $('comfy-filt').value) || '全部';
  const allRows = [...byId.values()].sort((a, b) => {
    const ta = Math.min(...[...a.tasks].map((t) => COMFY_TASKS.indexOf(t)));
    const tb = Math.min(...[...b.tasks].map((t) => COMFY_TASKS.indexOf(t)));
    return ta - tb || a.id.localeCompare(b.id);
  });
  const rows = allRows.filter((r) => filt === '全部' || r.typ === filt);
  const tb = $('comfy-cat').querySelector('tbody');
  tb.innerHTML = rows
    .map((r) => {
      const tasks = COMFY_TASKS.filter((t) => r.tasks.has(t)).join(' · ');
      return `<tr><td>${esc(tasks)}</td><td title="${esc(r.id)}">${esc(r.id)}</td><td>${esc(r.typ || '—')}</td><td title="${esc(r.notes.join('；'))}">${esc(r.notes.join('；'))}</td></tr>`;
    })
    .join('');
  $('comfy-cat-empty').classList.toggle('hidden', rows.length > 0);
  if (!rows.length) {
    $('comfy-cat-lbl').textContent = allRows.length ? '当前筛选下没有模型' : '没有找到可用的 ComfyUI 底模';
  } else {
    const cnt = {};
    COMFY_TASKS.forEach((t) => (cnt[t] = rows.filter((r) => r.tasks.has(t)).length));
    $('comfy-cat-lbl').textContent =
      COMFY_TASKS.filter((t) => cnt[t]).map((t) => `${t} ${cnt[t]}`).join(' · ') + `（共 ${rows.length} 个模型）`;
  }
}

async function onComfyAct(op) {
  if (op === 'start') {
    const r = await call('comfy_act', { op: 'start' });
    if (r.need_stop) {
      if (!(await confirmBox('显存可能不够，先停掉模型服务？', r.msg + '\n\n「确定」= 停掉它们再启动 ComfyUI；「取消」= 什么都不做。'))) return;
      const r2 = await call('comfy_act', { op: 'start', stop_services: true });
      toast(r2.msg, r2.ok);
    } else toast(r.msg, r.ok);
  } else if (op === 'close') {
    if (!(await confirmBox('关闭 ComfyUI', '①中断正在跑的任务 ②清空排队任务 ③卸载它的模型并清理显存 ④结束 ComfyUI 进程。继续？'))) return;
    const r = await call('comfy_act', { op: 'close' });
    toast(r.msg, r.ok);
  } else {
    const r = await call('comfy_act', { op });
    toast(r.msg, r.ok);
  }
  refreshComfy();
}

// ---------------------------------------------------------------- 第 5 页：opencode

function modelIdOf(s) {
  return s.model_id || (s.file || '').replace(/\.(gguf|strata|basalt)$/i, '');
}

async function refreshOpencode() {
  const s = await call('opencode_view', {});
  const w = s.web || {};
  $('oc-sum').textContent = s.installed ? `${s.version || ''} · serve ${w.ready ? '就绪' : (w.pid ? '启动中' : '未运行')}` : '没装';
  $('oc-state').textContent =
    `安装: ${s.installed ? '是' : '否'}  版本: ${s.version || '—'}\n程序: ${s.bin || '—'}\n配置: ${s.config ? '有' : '无'}（可读=${s.readable}）\n默认模型: ${s.model || '—'}  base_url: ${s.base_url || '—'}  ctx: ${s.ctx ?? '—'}\nserve: pid=${w.pid ?? '无'} port=${w.port} ready=${w.ready} 会话=${w.sessions ?? '—'}\n日志: ${w.log || ''}`;
  const snap = await call('snapshot', {});
  const svcs = (snap.services || []).filter((x) => x.ready);
  $('oc-attach').innerHTML = svcs.length
    ? svcs
        .map(
          (x) => `<div class="svc"><div><div class="file mono">:${x.port} · ${esc(x.file)}（ctx ${x.ctx}）</div>
          <div class="meta mono">local/${esc(modelIdOf(x))}</div></div>
          <button class="ibtn ibtn-sm" data-ocattach="${x.port}" data-tip="接为默认模型\n\n把 opencode 默认模型切成 local/${esc(modelIdOf(x))}（:${x.port}，ctx ${x.ctx}）" title="接为默认模型">${ICONS.plug}</button></div>`
        )
        .join('')
    : '<div class="empty">本软件没有就绪的模型服务</div>';
  $('oc-attach').querySelectorAll('[data-ocattach]').forEach((b) =>
    b.addEventListener('click', async () => {
      const x = svcs.find((y) => y.port === Number(b.dataset.ocattach));
      const mid = modelIdOf(x);
      const okc = await confirmBox('接入 opencode', `把默认模型切成 local/${mid}（端口 ${x.port}，ctx ${x.ctx}），写入 opencode 当前配置文件。继续？`);
      if (!okc) return;
      const r = await call('opencode_act', { op: 'attach', model: mid, port: x.port, ctx: x.ctx });
      toast(r.msg, r.ok);
      refreshOpencode();
    })
  );
}

async function onOpencodeAct(op) {
  if (op === 'sessions-clear') {
    if (!(await confirmBox('清会话', '先把会话留底到回收站，再逐条删除。继续？'))) return;
  }
  if (op === 'log-clear') {
    if (!(await confirmBox('清日志', '先拷一份再截断。继续？'))) return;
  }
  const r = await call('opencode_act', { op });
  if (op === 'web-log') $('oc-out').textContent = r.msg || '';
  else if (op === 'sessions') {
    const rows = r.rows || [];
    $('oc-out').textContent = rows.length
      ? rows.map((x) => {
          if (typeof x === 'string') return x;
          const id = x.id || x.sessionID || '';
          const title = x.title || x.name || '';
          const t = x.updated || x.created || '';
          return [title, id, t].filter(Boolean).join(' · ');
        }).join('\n')
      : (r.msg || '没有会话');
  } else toast(r.msg, r.ok);
  if (op !== 'web-log' && op !== 'sessions') refreshOpencode();
}

// ---------------------------------------------------------------- 第 6 页：SillyTavern

async function refreshSt() {
  const s = await call('st_view', {});
  $('stv-sum').textContent = s.installed ? `已装（${s.node || 'node?'}）· ${s.pid ? '在跑 pid ' + s.pid : '未运行'}` : '没装';
  $('stv-state').textContent =
    `安装: ${s.installed ? '是' : '否'}   node: ${s.node || '—'}\n端口: ${s.port}  URL: ${s.url}  就绪: ${s.ready}\n进程: ${s.pid ?? '无'}\n后端: main_api=${s.main_api || '—'}  source=${s.source || '—'}  model=${s.model || '—'}\n      url=${s.backend_url || '—'}  ${s.backend_alive ? '在线' : '不在（ST 会连不上）'}  ${s.backend_managed ? '本软件起的' : '别的程序'}\nctx: ${s.ctx || '—'}  max_tokens: ${s.max_tokens || '—'}\n日志: ${s.log || ''}`;
  const svcs = s.services || [];
  $('stv-attach').innerHTML = svcs.length
    ? svcs
        .map(
          (x) => `<div class="svc"><div><div class="file mono">:${x.port} · ${esc(x.file)}（${esc(x.engine)}，ctx ${x.ctx}）</div></div>
          <button class="ibtn ibtn-sm" data-stattach="${x.port}" data-tip="接为 ST 后端\n\n把 SillyTavern 后端切成 :${x.port} ${esc(x.file)}（ctx ${x.ctx}）" title="接为 ST 后端">${ICONS.plug}</button></div>`
        )
        .join('')
    : '<div class="empty">本软件没有就绪的模型服务</div>';
  $('stv-attach').querySelectorAll('[data-stattach]').forEach((b) =>
    b.addEventListener('click', async () => {
      const x = svcs.find((y) => y.port === Number(b.dataset.stattach));
      const okc = await confirmBox('接入 SillyTavern', `把 ST 后端切成 :${x.port} ${x.file}（ctx ${x.ctx}）？\n会停 ST → 改两份配置 → 起 ST。`);
      if (!okc) return;
      const r = await call('st_act', { op: 'attach', model: x.file, port: x.port, ctx: x.ctx });
      toast(r.msg, r.ok);
      refreshSt();
    })
  );
}

async function onStAct(op) {
  const r = await call('st_act', { op });
  if (op === 'log') $('stv-out').textContent = r.msg || '';
  else toast(r.msg, r.ok);
  if (op !== 'log') refreshSt();
}

// ---------------------------------------------------------------- 第 7 页：日志

async function loadLogSources() {
  const r = await call('logs_sources', {});
  logSources = r.sources || [];
  $('log-src').innerHTML = logSources
    .map((s) => `<button class="subtab${s.key === curLogKey ? ' on' : ''}" data-log="${esc(s.key)}">${esc(s.name)}${s.exists ? '' : '（无）'}</button>`)
    .join('');
  $('log-src').querySelectorAll('[data-log]').forEach((b) =>
    b.addEventListener('click', () => {
      curLogKey = b.dataset.log;
      $('log-src').querySelectorAll('button').forEach((x) => x.classList.toggle('on', x === b));
      loadLog();
    })
  );
  if (!curLogKey && logSources.length) curLogKey = logSources[0].key;
  if (curLogKey) $('log-src').querySelectorAll('button').forEach((x) => x.classList.toggle('on', x.dataset.log === curLogKey));
  applyButtonGroupOrder($('log-src'));
  loadLog();
}

async function loadLog() {
  if (!curLogKey) return;
  const r = await call('logs_view', { key: curLogKey, max_bytes: 16000 });
  $('log-path').textContent = r.path || '';
  const pre = $('log-view');
  const atBottom = pre.scrollTop + pre.clientHeight >= pre.scrollHeight - 8;
  pre.textContent = r.ok ? (r.text || '（空）') : (r.msg || '读不到');
  if (atBottom) pre.scrollTop = pre.scrollHeight;
}

// ---------------------------------------------------------------- 第 8 页：安装向导

async function loadWizard() {
  const v = await call('wizard_view', {});
  $('wiz-dl-dir').textContent = '下载目录：' + (v.download_dir || '');
  const tb = $('wiz-comps').querySelector('tbody');
  tb.innerHTML = (v.components || [])
    .map(
      (c) => `<tr>
      <td>${esc(c.label)}</td>
      <td class="ctr">${c.installed ? '<span class="badge ok">已装</span>' : '<span class="badge warn">缺</span>'}</td>
      <td class="mono small">${esc(c.detail || '—')}</td>
      <td class="small">${esc(c.reason || '')}${c.fix ? '<br/><span class="muted">' + esc(c.fix) + '</span>' : ''}</td>
      <td>${c.key === 'llama' ? `<button class="ibtn ibtn-sm" data-wzrow="dry" data-tip="先看会做什么\n\n只打印安装 llama.cpp 运行包的计划，不动磁盘" title="先看会做什么">${ICONS.info}</button>` : ''}</td></tr>`
    )
    .join('');
  tb.querySelectorAll('[data-wzrow]').forEach((b) => b.addEventListener('click', () => onWizardAct('llama-dry')));
  const sb = $('wiz-sources').querySelector('tbody');
  const link = (u) => `<a href="#" class="link mono small" data-url="${esc(u)}">${esc(u)}</a>`;
  sb.innerHTML = (v.sources || [])
    .map(
      (s) => `<tr><td>${esc(s.label)}</td>
      <td>${(s.domestic || []).map(link).join('<br/>')}</td>
      <td>${(s.foreign || []).map(link).join('<br/>')}</td>
      <td class="small">${esc(s.note || '')}</td></tr>`
    )
    .join('');
  setTimeout(ensureTableResize, 0);
  sb.querySelectorAll('a[data-url]').forEach((a) =>
    a.addEventListener('click', async (ev) => {
      ev.preventDefault();
      const r = await call('open_url', { url: a.dataset.url });
      toast(r.msg, r.ok);
    })
  );
}

async function onWizardAct(act) {
  if (act === 'refresh') return loadWizard();
  if (act === 'download') {
    const url = $('wiz-url').value.trim();
    if (!url) return toast('填下载地址', false);
    const r = await call('wizard_job', { kind: 'download', args: { url } });
    toast(r.msg, r.ok);
    return checkWizardJob();
  }
  if (act === 'cancel-dl') {
    const r = await call('wizard_job', { kind: 'cancel_download', args: {} });
    toast(r.msg, r.ok);
    return;
  }
  if (act === 'llama-dry' || act === 'llama-install') {
    const r = await call('wizard_job', { kind: 'install_llama', args: { dry_run: act === 'llama-dry' } });
    toast(r.msg, r.ok);
    return checkWizardJob();
  }
}

async function checkWizardJob() {
  if (current !== 'wizard') return;
  const p = await call('wizard_progress', {});
  const j = p.job || {};
  $('wiz-job-fill').style.width = Math.round((j.pct || 0) * 100) + '%';
  $('wiz-job-fill').classList.toggle('fail', !j.busy && j.last && j.last.ok === false);
  const dl = p.download || {};
  let stage = j.busy ? `${j.stage} ${Math.round((j.pct || 0) * 100)}%` : (j.last && j.last.ok != null ? (j.last.ok ? '上次完成' : '上次失败') : '空闲');
  if (dl && dl.state) {
    const pct = dl.total_bytes ? Math.round((dl.got_bytes / dl.total_bytes) * 100) : null;
    stage += ` ｜ 下载：${dl.msg || dl.state}${pct != null ? ' ' + pct + '%' : ''}`;
  }
  $('wiz-job-stage').textContent = stage;
  if (wizJobWasBusy && !j.busy) {
    const last = j.last || {};
    $('wiz-job-last').textContent = last.msg || '';
    toast(`任务${last.ok ? '完成' : '失败'}：${(last.msg || '').slice(0, 120)}`, !!last.ok);
    loadWizard();
  }
  wizJobWasBusy = j.busy;
}

// ---------------------------------------------------------------- 事件绑定

$('btn-refresh').addEventListener('click', () => loadPage(current));
$('btn-stop-all').addEventListener('click', async () => {
  if (!(await confirmBox('全部停止', '停掉本软件起的所有模型服务（旧界面起的别的服务不动）？'))) return;
  const r = await call('service_stop_all', {});
  toast(r.msg, r.ok);
  refreshService();
});
$('kv-sel').addEventListener('change', async () => {
  const r = await call('pref_set', { key: 'kv_cache', value: $('kv-sel').value || 'f16' });
  toast(r.msg, r.ok);
  refreshService();
});
$('force-chk').addEventListener('change', () => { if (snapCache) refreshService(); });
$('eng-reload').addEventListener('click', () => loadEngines());
$('eng-add').addEventListener('click', async () => {
  const okGo = await modal('添加引擎', `<p class="modal-msg">当前支持的引擎：<br>· llama.cpp —— 可在安装向导下载/安装/升级<br>· Basalt —— 放到 ~/tools/basalt-*/bin/basalt<br>· KoboldCpp —— 放到 ~/koboldcpp（含 koboldcpp.py 与 .so）<br>· Strata —— 放到 ~/.local/bin/strata<br><br>自动下载目前只覆盖 llama.cpp；其它引擎请按安装向导里的「去哪下」来源手动获取后放到对应位置，本页会重新检测到。</p>`, [
    { label: '关闭', value: 0, cls: 'btn-ghost' },
    { label: '打开安装向导', value: 1, cls: 'btn-primary' },
  ]);
  if (okGo) showPage('wizard');
});
document.addEventListener('click', (ev) => {
  if (ev.target && ev.target.closest && ev.target.closest('#eng-pop')) return;
  closeEngPop();
});
$('nv-back').addEventListener('click', backToBookList);
$('nv-ch-sort').addEventListener('click', () => {
  nvChDesc = !nvChDesc;
  try { localStorage.setItem('sb_nv_ch_desc', nvChDesc ? '1' : '0'); } catch (e) {}
  if (curBook) loadNovelDetail();
});
$('model-filter').addEventListener('input', () => { if (snapCache) refreshService(); });
$('aux-chk').addEventListener('change', () => { if (snapCache) refreshService(); });
$('quant-sel').addEventListener('change', async () => {
  const r = await call('pref_set', { key: 'quant_pref', value: $('quant-sel').value || '' });
  toast(r.msg, r.ok);
  refreshService();
});
async function openAddModel(kind = 'local') {
  if (kind === 'remote') {
    const snap = snapCache || await call('snapshot', {});
    const providers = snap.remote_providers || [];
    const first = providers[0] || {};
    const ctxOptsOf = (p) => {
      const raw = Array.isArray(p.ctx_options) && p.ctx_options.length ? p.ctx_options : [32000, 64000, 128000, 200000, 400000, 1000000];
      return [...new Set(raw.map(Number).filter((n) => n > 0))].sort((a, b) => a - b);
    };
    const provOpts = providers.map((p, i) => `<button type="button" class="rm-dd-opt${i === 0 ? ' on' : ''}" data-id="${esc(p.id)}" data-base="${esc(p.base || '')}" data-protocol="${esc(p.protocol || '')}" data-ctx-default="${esc(String(p.ctx_default || 128000))}" data-ctx-options="${esc(ctxOptsOf(p).join(','))}">${providerLogo(p.id, p.name)}<span>${esc(p.name)}</span></button>`).join('');
    const firstCtxOpts = ctxOptsOf(first);
    const firstCtxDef = Number(first.ctx_default || 128000);
    let firstCtxIdx = firstCtxOpts.findIndex((v) => v === firstCtxDef);
    if (firstCtxIdx < 0) firstCtxIdx = firstCtxOpts.findIndex((v) => v >= firstCtxDef);
    if (firstCtxIdx < 0) firstCtxIdx = firstCtxOpts.length - 1;
    const firstCtxTicks = firstCtxOpts.map((v) => `<span>${ctxLabel(v)}</span>`).join('');
    const html = `
      <div class="mf"><span>厂商</span>
        <div class="rm-dd" id="rm_provider_dd">
          <input type="hidden" id="rm_provider" value="${esc(first.id || '')}">
          <button type="button" class="rm-dd-btn" id="rm_provider_btn"><span class="rm-dd-val">${providerLogo(first.id, first.name)}<span>${esc(first.name || '选择厂商')}</span></span><span class="rm-dd-arrow">▾</span></button>
          <div class="rm-dd-menu" id="rm_provider_menu">${provOpts}</div>
        </div>
      </div>
      <div class="mf"><span>接口地址（已填入所选厂商默认地址，可直接修改）</span><input id="rm_base_url" value="${esc(first.base || '')}" placeholder="例如 https://api.openai.com/v1"></div>
      <div class="mf"><span>API Key（加密保存在本机配置目录，不会显示在列表）</span><input id="rm_api_key" type="password" placeholder="粘贴厂商 API Key"></div>
      <div class="mf"><span>连通性测试</span><div class="mf-inline"><button type="button" class="btn-ghost small" id="rm_test">测试连接</button><span id="rm_test_note" class="hint small">先测试连接，通过后才能点确定</span></div></div>
      <div class="mf"><span>模型 ID（点开下拉会自动从厂商获取当前可用模型）</span>
        <div class="rm-dd" id="rm_model_dd">
          <input type="hidden" id="rm_model" value="">
          <button type="button" class="rm-dd-btn" id="rm_model_btn"><span class="rm-dd-val" id="rm_model_val">点这里自动获取并选择模型</span><span class="rm-dd-arrow">▾</span></button>
          <div class="rm-dd-menu" id="rm_model_menu"></div>
        </div>
        <span id="rm_fetch_note" class="hint small">点开模型下拉会自动拉取厂商当前可用模型；获取失败可在下方手动填写</span>
      </div>
      <div class="mf"><span>手动填写模型 ID（可选，获取失败或想指定别的模型时用；填了以这里为准）</span><input id="rm_model_manual" placeholder="例如 gpt-4o-mini / deepseek-chat / claude-sonnet-4-5"></div>
      <div class="mf"><span>显示名称（可选）</span><input id="rm_label" placeholder="例如 DeepSeek V3"></div>
      <div class="mf"><span>上下文长度 <b id="rm_ctx_val" class="ctx-val">${ctxLabel(firstCtxOpts[firstCtxIdx])}</b></span>
        <input type="hidden" id="rm_ctx" value="${esc(String(firstCtxOpts[firstCtxIdx]))}">
        <input type="range" id="rm_ctx_range" min="0" max="${Math.max(0, firstCtxOpts.length - 1)}" step="1" value="${firstCtxIdx}">
        <div class="ctx-ticks" id="rm_ctx_ticks">${firstCtxTicks}</div>
        <span class="hint small">左右拖动选择；默认按厂商/模型自动定档，无需手填</span>
      </div>
      <div class="mf"><span>最大输出长度（模型单次最多输出多少 token；思考预算会额外预留）</span><select id="rm_max_out">
        <option value="4096">4K（4096）</option>
        <option value="8192">8K（8192）</option>
        <option value="16384" selected>16K（16384）</option>
        <option value="32768">32K（32768）</option>
        <option value="65536">64K（65536）</option>
        <option value="131072">128K（131072）</option>
      </select></div>
`;
    const f = await modal('添加远程模型', html, [
      { label: '取消', value: null, cls: 'btn-ghost' },
      { label: '确定', cls: 'btn-primary', collectKind: 'remote_model' },
    ], { width: 780, height: 660, script: 'remote_model' });
    if (!f) return;
    const model = ((f.model || '').trim() || (f.model_manual || '').trim());
    if (!model) return toast('请选择或填写模型 ID', false);
    const r = await call('remote_add', {
      provider: f.provider || '', model, base_url: (f.base_url || '').trim(), api_key: f.api_key || '',
      label: f.label || '', ctx: Number(f.ctx || 128000), max_out: Number(f.max_out || 16384),
      pre_tested: true,
    });
    toast(r.msg, r.ok);
    refreshService();
    return;
  }
  const f = await formBox('添加模型', [{ key: 'src', label: 'GGUF 文件路径（先查完整性，再复制到模型目录并自动实测 ctx）', placeholder: '例如 /path/to/model.gguf' }]);
  if (!f || !f.src) return;
  const r = await call('model_add', { src: f.src.trim() });
  toast(r.msg, r.ok);
  if (!r.ok) return;
  refreshService();
  const b = await call('bench_start', { model: r.path });
  toast(r.msg + ' ｜ ' + b.msg, b.ok);
  if (b.ok) pollBench();
}
$('btn-add-model').addEventListener('click', () => openAddModel('local'));
$('btn-add-remote').addEventListener('click', () => openAddModel('remote'));

document.querySelectorAll('[data-nv]').forEach((b) => b.addEventListener('click', () => onNvButton(b.dataset.nv)));
document.querySelectorAll('[data-nvact]').forEach((b) => b.addEventListener('click', () => onNvButton(b.dataset.nvact)));
document.querySelectorAll('[data-nvcard]').forEach((b) => b.addEventListener('click', () => onNvCardAct(b.dataset.nvcard)));
document.querySelectorAll('[data-nvch]').forEach((b) => b.addEventListener('click', () => onNvChAct(b.dataset.nvch)));
document.querySelectorAll('[data-nvplan]').forEach((b) => b.addEventListener('click', () => onNvPlanAct(b.dataset.nvplan)));
document.querySelectorAll('[data-st]').forEach((b) => b.addEventListener('click', () => onStyleAct(b.dataset.st)));
document.querySelectorAll('[data-cast]').forEach((b) => b.addEventListener('click', () => onCastAct(b.dataset.cast)));
document.querySelectorAll('[data-castrow]').forEach((b) => b.addEventListener('click', () => onCastRowAct(b.dataset.castrow)));
// CHG-012 T-004：物品过滤条清除按钮
(() => {
  const b = document.getElementById('items-filter-clear');
  if (b) b.addEventListener('click', () => { itemsBagFilter = ''; renderItemsEditors(); });
})();
document.querySelectorAll('[data-nvtl]').forEach((b) => b.addEventListener('click', () => onNvTimelineAct(b.dataset.nvtl)));
document.querySelectorAll('[data-nvem]').forEach((b) => b.addEventListener('click', () => onNvEmotionAct(b.dataset.nvem)));
document.querySelectorAll('[data-nvpw]').forEach((b) => b.addEventListener('click', () => onNvPowerAct(b.dataset.nvpw)));
document.querySelectorAll('[data-nvflow]').forEach((b) => b.addEventListener('click', () => onNvFlowAct(b.dataset.nvflow)));
// CHG-027：顶层「作品｜流程」视图切换
document.querySelectorAll('#page-novel .nv-top-tabs [data-nvt]').forEach((b) => b.addEventListener('click', () => selectNvTopView(b.dataset.nvt)));
document.querySelectorAll('[data-cm]').forEach((b) => b.addEventListener('click', () => onComfyAct(b.dataset.cm)));
document.querySelectorAll('[data-oc]').forEach((b) => b.addEventListener('click', () => onOpencodeAct(b.dataset.oc)));
document.querySelectorAll('[data-sta]').forEach((b) => b.addEventListener('click', () => onStAct(b.dataset.sta)));
document.querySelectorAll('[data-wz]').forEach((b) => b.addEventListener('click', () => onWizardAct(b.dataset.wz)));
$('st-q').addEventListener('keydown', (ev) => {
  if (ev.key === 'Enter') { ev.preventDefault(); onStyleAct('search'); }
});
$('st-kinds').addEventListener('keydown', (ev) => { if (ev.key === 'Enter') { ev.preventDefault(); onStyleAct('search'); } });
$('st-rel').addEventListener('keydown', (ev) => { if (ev.key === 'Enter') { ev.preventDefault(); onStyleAct('search'); } });
document.addEventListener('keydown', (ev) => {
  if (_modalOpen || current !== 'style') return;
  const tag = (ev.target && ev.target.tagName) || '';
  if (tag === 'INPUT' || tag === 'TEXTAREA' || tag === 'SELECT') return;
  if ((ev.ctrlKey || ev.metaKey) && ev.key.toLowerCase() === 'a') {
    ev.preventDefault();
    document.querySelectorAll('#st-table tbody tr').forEach((tr) => { if (tr.dataset.eid) stSelected.add(tr.dataset.eid); });
    paintStyleRows();
  }
});
$('st-doubt').addEventListener('change', () => {
  if ($('st-doubt').checked) $('st-none').checked = false;
  stPage = 1;
  paintStyleRows();
});
$('st-none').addEventListener('change', () => {
  if ($('st-none').checked) $('st-doubt').checked = false;
  stPage = 1;
  paintStyleRows();
});
$('st-prev').addEventListener('click', () => { if (stPage > 1) { stPage--; paintStyleRows(); } });
$('st-next').addEventListener('click', () => { stPage++; paintStyleRows(); });
$('btn-log-reload').addEventListener('click', loadLog);
$('comfy-refresh').addEventListener('click', refreshComfy);
$('comfy-filt').addEventListener('change', paintComfyCatalog);
document.addEventListener('click', (ev) => {
  if (!ev.target || !ev.target.closest || !ev.target.closest('#ctx-menu')) closeCtxMenu();
});
document.addEventListener('contextmenu', (ev) => {
  if (!ev.target || !ev.target.closest || !ev.target.closest('#nv-books tbody tr, #nv-chapters tbody tr')) closeCtxMenu();
});
document.addEventListener('keydown', (ev) => { if (ev.key === 'Escape') closeCtxMenu(); });
window.addEventListener('blur', closeCtxMenu);

$('brand-settings').addEventListener('click', () => openSettings());
$('brand-settings').addEventListener('keydown', (ev) => { if (ev.key === 'Enter' || ev.key === ' ') { ev.preventDefault(); openSettings(); } });
try { const v = localStorage.getItem('sb_nv_ch_desc'); if (v === '0') nvChDesc = false; } catch (e) {}
initTooltip();
initModalKeys();
initSubtabs();
initSidebar();
initSettings();
initMidPick();
initButtonDrag();
setInterval(checkNovelJob, 1000);
setInterval(checkStyleJob, 1000);
// QCK-287：侧栏内存/显存/CPU 读数全局实时刷新。这里刻意不 push 进页签级 timers（showPage 切页会 clearInterval 清空），
// 否则离开「模型服务」页就读数冻结在旧值。收起态环形与展开态进度条同走 paintSidebar，一起生效。
refreshSideStats();
setInterval(refreshSideStats, 3000);
setTimeout(ensureTableResize, 60);
applyIconButtons();
renderNav();
initRecycleBin();
applyButtonLayouts();
refreshService();
showPage((activePages(PAGES, modulesHidden)[0] || PAGES[0]).id); // CHG-031：service 被隐藏时开第一个 active（默认全 active 时仍为 service）
