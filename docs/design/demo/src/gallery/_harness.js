/* SPDX-License-Identifier: GPL-3.0-only */
/* ===== the component gallery harness =====
   Every section renders the app's REAL component functions (btn, tag, jbar, listRow, fbar, pager, modList ...), never copies,
   so a change to a component shows here and on every page. API:
     G.section(name, variants, { group, desc, wide })     variants: [{ label, html: string | () => string, opts?, note?, wide?, block?, oneOff? }]
   html is a function when the markup depends on live state: it is called on every draw. */
const G = { secs: [], width: 1280, names: false, theme: 'dark' };
G.section = (name, variants, o = {}) => { G.secs.push({ name, variants, group: o.group || 'Components', desc: o.desc || '', min: o.min || '', id: 'g-' + name.toLowerCase().replace(/[^a-z0-9]+/g, '-') }); };
const gv = v => `<div class="gvar ${v.wide ? 'wide' : ''}" data-variant="${esc(v.label)}"><div class="gl"><b>${esc(v.label)}</b>${v.oneOff ? `<span class="gone">one-off, used on ${esc(v.oneOff)}</span>` : ''}</div>${v.opts ? `<div class="gopt">${esc(v.opts)}</div>` : ''}<div class="gv ${v.block ? 'block' : ''}"><div class="mscroll"><div class="pg">${typeof v.html === 'function' ? v.html() : v.html}</div></div></div>${v.note ? `<div class="gnote">${v.note}</div>` : ''}</div>`;
function galleryHTML() {
  const groups = [...new Set(G.secs.map(s => s.group))];
  const nav = groups.map(g => `<div class="gh">${esc(g)}</div>${G.secs.filter(s => s.group === g).map(s => `<a data-act="galGo" data-arg="${s.id}" data-k="gnav:${s.id}">${esc(s.name)}</a>`).join('')}`).join('');
  const secs = G.secs.map(s => `<section class="gsec" id="${s.id}"><h2>${esc(s.name)}</h2>${s.desc ? `<p class="gdesc">${s.desc}</p>` : ''}<div class="gvars" ${s.min ? `style="--gmin:${s.min}"` : ''}>${s.variants.map(gv).join('')}</div></section>`).join('');
  const tog = (on, act, t) => `<button type="button" class="btn ${on ? 'sec' : 'ghost'} sm" data-act="${act}" data-arg="" data-k="${act}">${t}</button>`;
  return `<div class="gtop"><h1>Raul's Toolbox: components</h1>${tog(G.width === 1280, 'galW1280', '1280')}${tog(G.width === 1100, 'galW1100', '1100')}${tog(G.names, 'galNames', 'Show state names')}${tog(G.theme === 'light', 'galTheme', 'Light')}</div><nav class="gnav" aria-label="Components">${nav}</nav><main class="gmain"><div class="gbody" style="width:${G.width - 260}px;max-width:100%">${secs}</div></main>${overlays()}`;
}
/* the gallery draws instead of the app: the same morph, the same state, the same event handlers */
draw = function galleryDraw() {
  const root = document.getElementById('app'); root.classList.add('gal'); root.classList.toggle('names', G.names);
  const t = document.createElement('div'); t.innerHTML = galleryHTML(); morph(root, t);
  document.documentElement.dataset.motion = '1';
  document.querySelectorAll('[data-val]').forEach(el => { if (el !== document.activeElement && el.value !== el.dataset.val) el.value = el.dataset.val; });
  if (typeof placeMenu === 'function') placeMenu();
};
A.galGo = id => { const e = document.getElementById(id); if (e) e.scrollIntoView({ block: 'start' }); };
A.galW1280 = () => { G.width = 1280; render(); }; A.galW1100 = () => { G.width = 1100; render(); };
A.galNames = () => { G.names = !G.names; render(); };
A.galTheme = () => { G.theme = G.theme === 'dark' ? 'light' : 'dark'; document.documentElement.dataset.theme = G.theme === 'light' ? 'light' : ''; render(); };
/* a dialog drawn in place: the real dialog function with a fixed state */
const galDlg = d => { const o = U.dlg; U.dlg = d; try { return `<div class="gdlg">${dlgHTML()}</div>`; } finally { U.dlg = o; } };
/* a real profile and a real collection to render with, saved nowhere */
store.save = () => {};
{ S.wiz = { ...S.wiz, step: 7, game: { path: FOLDERS.fnv[0][1], ok: true }, store: { path: FOLDERS.store[1][1], free: 142 }, engine: true, fo3: { path: FOLDERS.fo3[0][1], ok: true } }; A.wizFinish(); S.g.ttwInstalled = true; U.toasts = []; }
{ const p = P(); if (!p.groups.some(g => g.id === 'gal-empty')) p.groups.push({ id: 'gal-empty', name: 'Empty group (drop target)', open: true }); }
