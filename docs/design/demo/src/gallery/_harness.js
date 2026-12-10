/* SPDX-License-Identifier: GPL-3.0-only */
/* ===== the component gallery harness =====
   Every section renders the app's REAL component functions (btn, tag, jbar, listRow, fbar, pager, modList ...), never copies,
   so a change to a component shows here and on every page. API:
     G.section(name, variants, { group, desc, min, id })   variants: [{ label, html: string | () => string, opts?, note?, wide?, block?, oneOff?, raw? }]
   html is a function when the markup depends on live state: it is called on every draw. The section's id (its #hash) is the name in
   ASCII letters and hyphens, or o.id. raw: no .mscroll .pg around it.
   For page-shell pieces: G.with(setup, fn) renders with a temporary state, G.shell(setup) draws a whole window, G.strip(html, o) one
   piece of the shell in the app grid, G.notes(list, fn) adds attention dots while fn runs. */
const GPREF = (k, v) => { try { if (v === undefined) return localStorage.getItem('raul-gallery-' + k); localStorage.setItem('raul-gallery-' + k, String(v)); } catch (e) { /* storage blocked: toggles last for this visit */ } return null; };
const GWIDTHS = [1280, 1100, 860];
const G = { secs: [], width: GWIDTHS.includes(+GPREF('width')) ? +GPREF('width') : 1280, names: GPREF('names') === '1', theme: GPREF('theme') === 'light' ? 'light' : 'dark' };
/* hash ids the host page keeps for itself are never used */
const GRESERVED = /^(settings|sidebar|customize|upgrade|downloads|comment-.*)$/;
G.section = (name, variants, o = {}) => { G.secs.push({ name, variants, group: o.group || 'Components', desc: o.desc || '', min: o.min || '', id: (id => GRESERVED.test(id) ? 'ui-' + id : id)(o.id || name.toLowerCase().replace(/[^a-z]+/g, '-').replace(/^-+|-+$/g, '')) }); };
const gv = v => `<div class="gvar ${v.wide ? 'wide' : ''}" data-variant="${esc(v.label)}"><div class="gl"><b>${esc(v.label)}</b>${v.oneOff ? `<span class="gone">one-off, used on ${esc(v.oneOff)}</span>` : ''}</div>${v.opts ? `<div class="gopt">${esc(v.opts)}</div>` : ''}<div class="gv ${v.block ? 'block' : ''}">${(h => v.raw ? h : `<div class="mscroll"><div class="pg">${h}</div></div>`)(galTry(v.html))}</div>${v.note ? `<div class="gnote">${v.note}</div>` : ''}</div>`;
/* one variant's markup; an exception shows in its cell instead of breaking the page */
function galTry(h) { try { return typeof h === 'function' ? h() : h; } catch (e) { return `<div class="gerr">${esc(e.message)}</div>`; } }
function galleryHTML() {
  const groups = [...new Set(G.secs.map(s => s.group))];
  const nav = groups.map(g => `<div class="gh">${esc(g)}</div>${G.secs.filter(s => s.group === g).map(s => `<a href="#${s.id}" data-act="galGo" data-arg="${s.id}" data-k="gnav:${s.id}">${esc(s.name)}</a>`).join('')}`).join('');
  const secs = G.secs.map(s => `<section class="gsec" id="${s.id}"><h2>${esc(s.name)}</h2>${s.desc ? `<p class="gdesc">${s.desc}</p>` : ''}<div class="gvars" ${s.min ? `style="--gmin:${s.min}"` : ''}>${s.variants.map(gv).join('')}</div></section>`).join('');
  const tog = (on, act, t) => `<button type="button" class="btn ${on ? 'sec' : 'ghost'} sm" data-act="${act}" data-arg="" data-k="${act}">${t}</button>`;
  return `<div class="gtop"><h1>Raul's Toolbox: components</h1>${GWIDTHS.map(w => `<button type="button" class="btn ${G.width === w ? 'sec' : 'ghost'} sm" data-act="galW" data-arg="${w}" data-k="galW${w}">${w === 860 ? 'Narrow' : w}</button>`).join('')}${tog(G.names, 'galNames', 'Show state names')}${tog(G.theme === 'light', 'galTheme', 'Light')}</div><nav class="gnav" aria-label="Components">${nav}</nav><main class="gmain"><div class="gbody" style="width:${G.width - 260}px;max-width:100%">${secs}</div></main>${overlays()}`;
}
/* the gallery draws instead of the app: the same morph, the same state, the same event handlers */
draw = function galleryDraw() {
  const root = document.getElementById('app'); root.classList.add('gal'); root.classList.toggle('names', G.names);
  const t = document.createElement('div'); t.innerHTML = galleryHTML(); morph(root, t);
  document.documentElement.dataset.motion = '1';
  document.querySelectorAll('[data-val]').forEach(el => { if (el !== document.activeElement && el.value !== el.dataset.val) el.value = el.dataset.val; });
  if (typeof moveActions === 'function') moveActions();
  galFit();
  if (!G.started) { G.started = true; const h = location.hash.slice(1), e = h && document.getElementById(h); if (e) e.scrollIntoView({ block: 'start' }); }
};
A.galGo = id => { const e = document.getElementById(id); if (e) e.scrollIntoView({ block: 'start' }); try { history.replaceState(null, '', '#' + id); } catch (err) { /* a sandbox may refuse: the scroll still happens */ } };
A.galW = a => { G.width = +a; GPREF('width', G.width); render(); };
A.galW1280 = () => A.galW(1280); A.galW1100 = () => A.galW(1100);
A.galNames = () => { G.names = !G.names; GPREF('names', G.names ? 1 : 0); render(); };
A.galTheme = () => { G.theme = G.theme === 'dark' ? 'light' : 'dark'; GPREF('theme', G.theme); document.documentElement.dataset.theme = G.theme === 'light' ? 'light' : ''; render(); };
if (G.theme === 'light') document.documentElement.dataset.theme = 'light';
addEventListener('hashchange', () => A.galGo(location.hash.slice(1)));

/* ----- page-shell helpers ----- */
/* deep copy of plain state (objects, arrays, Map, Set, Date); functions and class instances by reference */
const galClone = o => {
  if (o === null || typeof o !== 'object') return o;
  if (Array.isArray(o)) return o.map(galClone);
  if (o instanceof Map) return new Map([...o].map(([k, v]) => [k, galClone(v)]));
  if (o instanceof Set) return new Set([...o].map(galClone));
  if (o instanceof Date) return new Date(o);
  const pr = Object.getPrototypeOf(o); if (pr !== Object.prototype && pr !== null) return o;
  const r = {}; for (const k of Object.keys(o)) r[k] = galClone(o[k]); return r;
};
const galPut = (dst, src) => { for (const k of Object.keys(dst)) delete dst[k]; Object.assign(dst, src); };
G.with = (setup, fn) => {
  const s = galClone(S), u = galClone(U), j = galClone(J), um = galClone(UM), hs = galClone(HIST), ab = ABAR, sd = SIDE;
  try { if (setup) setup(S, U, J); return fn(); } finally { S = s; galPut(U, u); galPut(J, j); galPut(UM, um); galPut(HIST, hs); ABAR = ab; SIDE = sd; }
};
/* a whole window at the chosen width: the same composition draw() uses, plus the overlays; scaled to fit its cell by galFit */
G.shell = (setup, o = {}) => G.with(setup, () => {
  const w = o.w || G.width, app = S.wiz.done ? appHTML() : wizHTML();
  return `<div class="gmock" data-w="${w}"><div class="win gwin" style="width:${w}px;height:${o.h || 720}px"><div class="tbar"><span class="tbi">${ic('app', 16)}</span><span class="tbt">Raul's Toolbox</span><span class="tsp"></span><span class="wbtn">–</span><span class="wbtn">□</span><span class="wbtn">×</span></div><div class="gapp">${app}${overlays().replace(/<div class="toasts"[^]*$/, '')}</div></div></div>`;
});
/* one piece of the shell in the app grid; o.style sets its rows and columns */
G.strip = (html, o = {}) => `<div class="ghost gapp gstrip" style="${o.style || ''}">${html}</div>`;
/* attention dots for the length of fn: [{ nav, sev: 'warn' | 'err', text, tab }] */
G.notes = (extra, fn) => { const o = NOTES; NOTES = () => [...o(), ...extra]; try { return fn(); } finally { NOTES = o; } };
/* scale windows to their cell; an open menu is position:fixed inside a transformed host, so place it under its anchor */
function galFit() {
  const place = (host, s) => {
    const m = host.querySelector('.menu'); if (!m) return;
    const k = U.menu && U.menu.anchor, a = k && host.querySelector(`[data-k="${CSS.escape(k)}"]`), own = G.menuHost;
    if (!a || own !== host) { m.style.display = 'none'; return; }
    m.style.display = '';
    /* position:fixed is relative to a transformed host, to the viewport otherwise */
    const tf = getComputedStyle(host).transform !== 'none', hr = tf ? host.getBoundingClientRect() : { left: 0, top: 0 }, sc = tf ? s : 1, r = a.getBoundingClientRect(), mw = m.offsetWidth, mh = m.offsetHeight, hw = tf ? host.offsetWidth : innerWidth, hh = tf ? host.offsetHeight : innerHeight;
    let left = U.menu.alignLeft ? (r.left - hr.left) / sc : (r.right - hr.left) / sc - mw; left = Math.max(8, Math.min(left, hw - mw - 8));
    let top = (r.bottom - hr.top) / sc + 6; if (!host.classList.contains('gstrip') && top + mh > hh - 8) top = Math.max(8, (r.top - hr.top) / sc - mh - 6);
    m.style.left = left + 'px'; m.style.top = top + 'px';
    if (U.menu.fresh) { U.menu.fresh = false; const f = m.querySelector('.mi:not(:disabled)'); if (f) f.focus({ preventScroll: true }); }
  };
  document.querySelectorAll('.gal .gmock').forEach(m => { const w = +m.dataset.w, win = m.firstElementChild, s = Math.min(1, m.clientWidth / w); win.style.transform = `scale(${s})`; m.style.height = Math.ceil(win.offsetHeight * s) + 'px'; place(win, s); });
  document.querySelectorAll('.gal .gstrip').forEach(h => place(h, 1));
  /* a menu opened from a plain gallery cell: fixed to the page, under the clicked button, right-aligned, flipped at the edges */
  const pm = document.querySelector('.gal > .menu'), pa = G.menuAnchor && document.contains(G.menuAnchor) ? G.menuAnchor : (U.menu && document.querySelector(`.gal [data-k="${CSS.escape(U.menu.anchor)}"]`));
  if (pm && pa && !G.menuHost) {
    const r = pa.getBoundingClientRect(), mw = pm.offsetWidth, mh = pm.offsetHeight;
    let left = U.menu.alignLeft ? r.left : r.right - mw; left = Math.max(8, Math.min(left, innerWidth - mw - 8));
    let top = r.bottom + 6; if (top + mh > innerHeight - 8) top = Math.max(8, r.top - mh - 6);
    pm.style.left = left + 'px'; pm.style.top = top + 'px';
    if (U.menu.fresh) { U.menu.fresh = false; const f = pm.querySelector('.mi:not(:disabled)'); if (f) f.focus({ preventScroll: true }); }
  } else if (pm && G.menuHost) pm.style.display = 'none';
}
addEventListener('resize', galFit);
/* the menu belongs to the window or strip that was clicked, not to every copy of the same button */
document.addEventListener('pointerdown', e => { G.menuHost = e.target.closest('.gal .gmock > .win, .gal .gstrip'); G.menuAnchor = e.target.closest('[data-k]'); }, true);
/* a dialog drawn in place: the real dialog function with a fixed state */
const galDlg = d => { const o = U.dlg; U.dlg = d; try { return `<div class="gdlg">${dlgHTML()}</div>`; } finally { U.dlg = o; } };
/* a real profile and a real collection to render with, saved nowhere */
store.save = () => {};
S = fresh();
{ S.wiz = { ...S.wiz, step: 7, game: { path: FOLDERS.fnv[0][1], ok: true }, store: { path: FOLDERS.store[1][1], free: 142 }, engine: true, fo3: { path: FOLDERS.fo3[0][1], ok: true } }; A.wizFinish(); S.g.ttwInstalled = true; U.toasts = []; }
{ const p = P(); if (!p.groups.some(g => g.id === 'gal-empty')) p.groups.push({ id: 'gal-empty', name: 'Empty group (drop target)', open: true }); }
