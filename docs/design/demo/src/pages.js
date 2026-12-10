/* SPDX-License-Identifier: GPL-3.0-only */
/* ===== app shell and pages ===== */
let ABAR = '', SIDE = '';
const abar = h => { ABAR = h; };
/** Plugins the LOD leaves out because a master they need is not installed: [plugin, master]. */
const lodLeftOut = p => p.id === 'beaut' ? [['Tale of Bi Wastelands - TTW Reputations patch.esp', 'TTW Reputations.esm']] : [];
const NAV = [['PLAY', [['home', 'Home', 'home'], ['bench', 'Benchmarks', 'bolt'], ['stab', 'Stability tests', 'shield'], ['game', 'Game settings', 'sliders']]], ['MODS', [['mods', 'Installed', 'mods'], ['colls', 'Collections', 'box'], ['vers', 'Versions', 'clock'], ['load', 'Load order', 'load'], ['far', 'LOD', 'lod'], ['pics', 'Side by side', 'camera']]], ['SYSTEM', [['system', 'System', 'versions'], ['doctor', 'Doctor', 'doctor'], ['settings', 'Settings', 'settings']]]];
const PAGES = {};
const stableChip = p => !p.mods.some(m => m.on) ? '' : stableNow(p) ? tag('Tested stable', 'ok', 'shield') : tag('Not tested yet', 'warn', 'warn');
const hdr = (icon, title, status = '', right = '') => `<div class="phdr"><span class="ico">${ic(icon, 26)}</span><h1>${title}</h1>${status ? `<span class="st">${status}</span>` : ''}${right}</div>`;
const gx = x => { const w = winBox(); return (x - w.left) / w.s; }, gy = y => { const w = winBox(); return (y - w.top) / w.s; };
const swRow = ctl => { const m = /^<button type="button" class="sw" role="switch" [^>]*data-act="([^"]+)" data-arg="([^"]*)"/.exec(ctl); return m ? ` click" data-act="${m[1]}" data-arg="${m[2]}` : ''; };
const pageWrap = (key, html) => `<div class="pg" data-key="${key}">${html}</div>`;

/* Actions proposal (docs/design/actions.md): the page's actions sit in its header, top right, as one primary button and a
   "⋮" menu; the floating bar is left to the one transient app-wide state (unsaved changes).  */
/* a "Details" or "Advanced" fold that stays as it was left across redraws */
let det = (key, title, body, o = {}) => `<details class="det" ${U.det && U.det[key] ? 'open' : ''}><summary data-act="detToggle" data-arg="${key}" data-k="det:${key}">${title}</summary>${U.det && U.det[key] ? body : ''}</details>`;
const PROP_PAGES = ['colls', 'mods', 'vers', 'bench', 'pics', 'stab', 'load', 'far', 'farset', 'ttw', 'system', 'doctor', 'game', 'settings'];
const PROP = () => PROP_PAGES.includes(U.page);
function headActions(bar) {
  const doc = new DOMParser().parseFromString(bar, 'text/html'), bs = [...doc.querySelectorAll('button')];
  if (!bs.length) return '';
  const pri = bs.find(b => b.classList.contains('primary')) || bs.find(b => b.classList.contains('sec')) || null;
  const sec2 = bs.find(b => b !== pri && b.dataset.act === 'newGroup'), rest = bs.filter(b => b !== pri && b !== sec2), one = b => ({ label: (b.querySelector('span') || {}).textContent || b.getAttribute('title') || '', icon: '', act: b.dataset.act, arg: b.dataset.arg || '', dis: b.disabled, title: b.title || undefined });
  U.pactItems = rest.map(one).map(it => (it.icon = '', it));
  const main = pri ? btn(one(pri).label, { k: 'primary', icon: ({ 'Install mod…': 'plus', 'Create version…': 'plus', 'Import collection…': 'plus' })[one(pri).label], act: pri.dataset.act, arg: pri.dataset.arg || '', dis: pri.disabled, title: pri.title || undefined }) : '';
  const more = rest.length ? btn('', { k: 'ghost', cls: 'icon', icon: 'more', act: 'pmenu', arg: 'x', key: 'pmenu:x', pop: 'menu', exp: !!(U.menu && U.menu.id === 'pact'), title: 'More actions' }) : '';
  const s2 = sec2 ? btn('New group', { k: 'sec', icon: 'plus', act: 'newGroup', arg: '' }) : '';
  return `<span class="pacts">${s2}${main}${more}</span>`;
}
/* one row for every location: the label with its path under it, a status, and icon actions; a path that cannot be edited is plain text, never an input */
/* a path with the ellipsis in the middle: the head shrinks, the last part (file or folder name) never does */
const pmid = path => { const s = String(path), i = Math.max(s.lastIndexOf('\\', s.length - 2), s.lastIndexOf('/', s.length - 2)), j = Math.max(i, s.length - 26); return `<span class="pmid"><span class="ph">${esc(s.slice(0, j))}</span><span class="pt">${esc(s.slice(j))}</span></span>`; };
const midTrunc = (t, n = 56) => t.length <= n ? t : t.slice(0, Math.ceil((n - 1) / 2)) + '…' + t.slice(-Math.floor((n - 1) / 2));
/* a location: status icon in front (no status text), label · qualifier, the path in mono with a pencil to change it, quiet actions at the end */
const locRow = (label, path, status, actions, help = '', none = 'Not set') => {
  path = path && !/\bnull\b|\bundefined\b/.test(path) ? path : '';
  const sm = /class="stt (\w+)/.exec(status || ''), kc = sm ? sm[1] : '', why = (status || '').replace(/<svg[\s\S]*?<\/svg>/g, '').replace(/<[^>]+>/g, '').trim();
  const lead = kc === 'okc' ? ['ok', 'okc', 'Found'] : kc === 'errc' ? ['err', 'errc', 'Not found'] : kc === 'warnc' ? ['warn', 'warnc', 'Check this'] : kc === 'accc' ? ['refresh', 'accc', 'Looking'] : !status ? ['ok', 'okc', 'Set'] : ['off', 'muted', 'Not checked'];
  const tip = `${lead[2]}${why && why !== lead[2] ? ': ' + why : ''}`;
  const pm = /<button[^>]*data-act="pickFolder"[^>]*>[\s\S]*?<\/button>/.exec(actions || ''), parg = pm ? (/data-arg="([^"]*)"/.exec(pm[0]) || [0, ''])[1] : null;
  if (pm) actions = actions.replace(pm[0], '');
  const pen = parg === null ? '' : path ? btn('', { k: 'ghost', cls: 'icon sm lpen', icon: 'edit', act: 'pickFolder', arg: parg, title: 'Change the folder', aria: `Change the folder for ${label}` }) : btn('Choose…', { k: 'ghost', cls: 'sm', act: 'pickFolder', arg: parg });
  return `<div class="loc"><span class="lsi ${lead[1]}" role="img" title="${esc(tip)}" aria-label="${esc(tip)}">${ic(lead[0], 18, kc === 'accc' ? 'spin' : '')}</span><div class="lm"><div class="nm">${label}${help ? ` <span class="muted" style="font-weight:400">· ${help}</span>` : ''}</div><div class="lpl">${path ? `<button type="button" class="lp mono" data-act="copyPath" data-arg="${esc(path)}" data-k="cp:${esc(label)}" title="${esc(path)} (click to copy)">${pmid(path)}</button>` : `<span class="lp muted">${none}</span>`}${pen}</div></div><span class="la">${actions}</span></div>`;
};
function appHTML() {
  ABAR = ''; SIDE = '';
  let page = (PAGES[U.page] || PAGES.home)();
  if (PROP()) { if (ABAR) page = page.replace('</div>', `${headActions(ABAR)}</div>`); ABAR = ''; }
  return `${topHTML()}${sideHTML()}<main class="main" id="main" aria-label="${esc(pageTitle())}"><div class="mscroll${ABAR ? ' withbar' : ''}">${page}</div>${SIDE}${versionBar()}${ABAR ? `<div class="abar" role="toolbar" aria-label="Page actions">${ABAR}</div>` : ''}</main>${footHTML()}${overlays()}`;
}
/* what changed in this profile since its current version: grouped lines, each undoable when it is a plain switch */
function lcsMoves(o, n) { /* items that moved: [id, locations up (+) or down (-)] */
  const c = o.filter(x => n.includes(x)), d = n.filter(x => o.includes(x)), L = c.map(() => d.map(() => 0));
  for (let i = c.length - 1; i >= 0; i--) for (let j = d.length - 1; j >= 0; j--) L[i][j] = c[i] === d[j] ? 1 + ((L[i + 1] || [])[j + 1] || 0) : Math.max((L[i + 1] || [])[j] || 0, L[i][j + 1] || 0);
  const keep = new Set(); let i = 0, j = 0; while (i < c.length && j < d.length) { if (c[i] === d[j]) { keep.add(c[i]); i++; j++; } else if (((L[i + 1] || [])[j] || 0) >= (L[i][j + 1] || 0)) i++; else j++; }
  return c.filter(x => !keep.has(x)).map(x => [x, c.indexOf(x) - d.indexOf(x)]);
}
function vchanges(p) {
  const cur = p.versions.find(v => v.id === p.cur) || p.versions[p.versions.length - 1], a = cur.snap, b = vsnap(p), G = {}, nm = id => (CAT[id] ? CAT[id].name : id);
  const add = (kind, name, from, to, undo) => { (G[kind] = G[kind] || []).push({ name, from, to, undo }); };
  const A = new Map(a.mods.map(m => [m.id, m])), B = new Map(b.mods.map(m => [m.id, m])), oa = modsInOrder(a).map(m => m.id), ob = modsInOrder(b).map(m => m.id);
  b.mods.forEach(m => { const o = A.get(m.id); if (!o) add('Mods installed', nm(m.id), '', 'installed', `add:${m.id}`); else { if (o.on !== m.on) add('Enabled or disabled', nm(m.id), o.on ? 'enabled' : 'disabled', m.on ? 'enabled' : 'disabled', `mod:${m.id}`); if (o.g !== m.g) add('Groups', nm(m.id), (a.groups.find(g => g.id === o.g) || {}).name, (b.groups.find(g => g.id === m.g) || {}).name, `mem:${m.id}`); } });
  a.mods.forEach(m => { if (!B.has(m.id)) { const back = archiveKept(m.id); add('Mods removed', nm(m.id), '', back ? 'removed' : 'removed, not in the library any more', back ? `rem:${m.id}` : undefined); } });
  lcsMoves(oa, ob).forEach(([id]) => add('Load order', nm(id), `#${oa.indexOf(id) + 1}`, `#${ob.indexOf(id) + 1}`, `ord:${id}`));
  b.groups.forEach(g => { const o = a.groups.find(x => x.id === g.id); if (!o) add('Groups', `${g.name} group`, '', 'added', `grp:${g.id}`); else if (o.name !== g.name) add('Groups', `${g.name} group`, '', `renamed ${o.name} → ${g.name}`, `grp:${g.id}`); });
  a.groups.forEach(g => { if (!b.groups.some(x => x.id === g.id)) add('Groups', `${g.name} group`, '', 'deleted', `grp:${g.id}`); });
  const ga = a.groups.map(g => g.id), gb = b.groups.map(g => g.id);
  lcsMoves(ga, gb).forEach(([id]) => add('Groups', `${(b.groups.find(g => g.id === id) || {}).name} group`, `#${ga.indexOf(id) + 1}`, `#${gb.indexOf(id) + 1}`, 'grpord:'));
  const PA = new Map(a.plugins.map(x => [x.f, x])), pa = a.plugins.map(x => x.f), pb = b.plugins.map(x => x.f);
  b.plugins.forEach(x => { const o = PA.get(x.f); if (o && o.on !== x.on) add('Plugins', x.f, o.on ? 'enabled' : 'disabled', x.on ? 'enabled' : 'disabled', `plug:${x.f}`); });
  lcsMoves(pa, pb).forEach(([f]) => add('Plugins', f, `#${pa.indexOf(f) + 1}`, `#${pb.indexOf(f) + 1}`, 'pord:'));
  if (a.far) {
    const qn = q => (QUAL[q] ? QUAL[q][0] : q), DN = ['', 'Near', 'Short', 'Normal', 'Far', 'Very far'];
    if (a.far.q !== b.far.q) add('LOD settings', 'Quality', qn(a.far.q), qn(b.far.q), 'farq:');
    const ea = farEff(a.far), eb = farEff(b.far), cap = s => String(s).charAt(0).toUpperCase() + String(s).slice(1);
    [['tex', 'Texture size', x => x], ['dist', 'Distance', x => DN[x] || x], ['trees', 'Tree density', cap], ['plants', 'Far desert plants', x => (x ? 'on' : 'off')]].forEach(([k, l, f]) => { if (ea[k] !== eb[k]) add('LOD settings', l, f(ea[k]), f(eb[k]), `fine:${k}`); });
  }
  if (a.ttwOn !== b.ttwOn) add('Tale of Two Wastelands', 'Tale of Two Wastelands', a.ttwOn ? 'enabled' : 'disabled', b.ttwOn ? 'enabled' : 'disabled', 'ttw:');
  [['anchorage', 'Operation Anchorage'], ['pitt', 'The Pitt'], ['steel', 'Broken Steel'], ['lookout', 'Point Lookout'], ['zeta', 'Mothership Zeta']].forEach(([id, n]) => { const o = (a.ttwParts || {})[id] !== false, w = (b.ttwParts || {})[id] !== false; if (o !== w) add('Tale of Two Wastelands', n, o ? 'enabled' : 'disabled', w ? 'enabled' : 'disabled', `ttwp:${id}`); });
  const ORDER = ['Mods installed', 'Mods removed', 'Enabled or disabled', 'Load order', 'Groups', 'Plugins', 'LOD settings', 'Tale of Two Wastelands'];
  return { cur, groups: ORDER.filter(k => G[k]).map(k => ({ kind: k, lines: G[k] })) };
}
function changesDlg(d, wrap) {
  const p = P(), { cur, groups } = vchanges(p), n = esc(vName(cur));
  if (d.step === 'name') return wrap('Create new version', `<p>The current mods and order are kept under this name. ${n} stays as it was.</p>${field({ id: 'vcIn', label: 'Name', value: d.name, error: d.err, attrs: `data-val="${esc(d.name)}" data-in="vcName" data-k="vcIn" maxlength="40"` })}`, btn('Back', { k: 'ghost', act: 'vCreateBack', arg: '' }) + btn('Create', { k: 'primary', act: 'vCreateOk', arg: '', dis: !d.name.trim(), key: 'dlgok' }));
  if (!d.open) { const est = groups.reduce((a, g) => a + 54 + 48 * g.lines.length, 0); d.open = {}; groups.forEach((g, i) => { d.open[g.kind] = est <= 340 || i < 2; }); }
  const line = l => `<div class="r" style="min-height:42px"><span class="nm">${esc(l.name)}</span><span class="end"><span class="muted" style="text-align:right">${l.from ? `${esc(l.from)} <span style="opacity:.7">→</span> <b style="color:var(--text);font-weight:600">${esc(l.to)}</b>` : `<b style="color:var(--text);font-weight:600">${esc(l.to)}</b>`}</span><span style="display:inline-flex;width:32px;justify-content:center">${l.undo ? btn('', { k: 'ghost', cls: 'icon', icon: 'undo', act: 'vlineUndo', arg: l.undo, title: 'Undo this change' }) : ''}</span></span></div>`;
  const body = groups.length ? `<div style="max-height:340px;overflow:auto;margin:0 -4px;padding:0 4px">${groups.map(g => { const o = d.open[g.kind] !== false; return `<div class="sec" style="margin:0 0 6px">${sech(`${g.kind} (${g.lines.length})`, '', { fold: o, click: ['vcFold', g.kind], plain: g.kind })}${o ? `<div class="rows">${g.lines.map(line).join('')}</div>` : ''}</div>`; }).join('')}</div>` : '<p>No changes left.</p>';
  return wrap(`Changes to ${esc(p.name)}`, body, groups.length ? btn('Discard all', { k: 'ghost', act: 'vDiscard', arg: '' }) + btn('Create new version…', { k: 'sec', act: 'vCreateStart', arg: '' }) + btn(`Save to ${n}`, { k: 'primary', icon: 'check', act: 'vSaveCur', arg: '', key: 'dlgok' }) : btn('Close', { k: 'primary', act: 'dlgClose', arg: '', key: 'dlgok' }), 'wide');
}
/* after a change the floating bar names the version and offers to save: nothing is a version until then */
function versionBar() {
  if (U.page === 'game' && U.gsDraft) return `<div class="abar vbar gbar" role="toolbar" aria-label="Unsaved settings"><span class="note">Unsaved settings</span>${btn('Revert', { k: 'ghost', act: 'gsDiscard', arg: '' })}${btn('Apply', { k: 'primary', icon: 'check', act: 'gsSave', arg: '' })}</div>`;
  const p = P(); if (!p || !p.pending || !S.wiz.done || !['home', 'mods', 'colls', 'vers', 'bench', 'stab', 'game', 'pics', 'load', 'settings', 'far'].includes(U.page)) return '';
  if (U.vbarGone === p.pending) return '';
  return `<div class="abar vbar" role="toolbar" aria-label="Changes" style="bottom:${ABAR ? 56 : 2}px"><span class="note">You have unsaved changes</span>${btn('View changes', { k: 'primary', act: 'vChanges', arg: '' })}${btn('', { k: 'ghost', cls: 'icon', icon: 'x', act: 'vbarX', arg: '', title: 'Dismiss' })}</div>`;
}
const pageTitle = () => ({ home: 'Home', mods: 'Installed', colls: 'Collections', vers: 'Versions', bench: 'Benchmarks', stab: 'Stability tests', game: 'Game settings', pics: 'Side by side', load: 'Load order', far: 'LOD', farset: 'LOD settings', ttw: 'Install Tale of Two Wastelands', system: 'System', doctor: 'Doctor', settings: 'Settings' })[U.page] || 'Home';

/* browser-style history: every place the player has been (a page, or one collection inside Collections); back and forward sit in the top bar */
const HIST = { back: [], fwd: [], cur: null, moving: false };
const histLoc = () => ({ page: U.page, open: U.page === 'colls' ? UM.open : null });
const histKey = l => l.page + (l.open ? ':' + l.open : '');
function histTrack() {
  const l = histLoc();
  if (!HIST.cur) HIST.cur = l;
  else if (histKey(l) !== histKey(HIST.cur)) {
    if (!HIST.moving) {
      HIST.back.push(HIST.cur); HIST.fwd = [];
      /* a detail reached from anywhere but its list still has the list one step back */
      if (l.open && !(HIST.cur.page === l.page && !HIST.cur.open)) HIST.back.push({ page: l.page, open: null });
      if (HIST.back.length > 50) HIST.back.shift();
    }
    HIST.cur = l;
  }
  HIST.moving = false;
}
const histGo = l => { HIST.moving = true; if (HIST.cur && HIST.cur.open && l.page === HIST.cur.page && !l.open) U.focus = 'mlc:' + HIST.cur.open; U.menu = null; U.page = l.page; if (l.page === 'colls') UM.open = l.open; U.scrollTop = true; render(); };
function topHTML() {
  histTrack();
  const p = P(), run = U.run, chk = U.play && U.play.state === 'checking';
  let play;
  if (run) play = `<button type="button" class="btn sec" data-act="stopGame" data-k="stopGame:">${ic('stop', 16)}<span>Stop · ${hm(sinceMins(run.start))}</span></button>`;
  else if (U.play && U.play.state === 'starting') play = btn('Starting…', { k: 'primary', icon: 'play', busy: true, dis: true });
  else if (chk) play = btn(`Checking ${Math.min(U.play.i + 1, U.play.list.length)}/${U.play.list.length}`, { k: 'primary', busy: true, icon: 'play', dis: true });
  else if (U.play && U.play.state === 'warned') play = btn('Play anyway', { k: 'primary', icon: 'play', act: 'playAnyway', arg: '', title: 'Starts the game with the warnings shown' });
  else play = btn('Play', { k: 'primary', icon: 'play', act: 'play', arg: '', title: 'Checks this profile, then starts the game' });
  return `<header class="top"><div class="brand">${ic('app', 22)}Raul's Toolbox</div><span class="hnav" role="group" aria-label="History">${btn('', { k: 'ghost', cls: 'icon', icon: 'back', act: 'histBack', arg: '', key: 'histback', title: 'Back (Alt+Left)', aria: 'Back', dis: !HIST.back.length })}${btn('', { k: 'ghost', cls: 'icon', icon: 'chev', act: 'histFwd', arg: '', title: 'Forward (Alt+Right)', aria: 'Forward', dis: !HIST.fwd.length })}</span>
  <button type="button" class="tchip" data-act="profMenu" data-arg="top" data-k="profMenu:top" aria-haspopup="menu" aria-expanded="${!!(U.menu && U.menu.anchor === 'profMenu:top')}">${ic('user', 16)}Profile <b>${esc(p.name)}</b>${ic('chevd', 14)}</button>
  <span class="tsp"></span>
  <button type="button" class="srchbtn" data-act="palette" data-arg="" data-k="palette:">${ic('search', 16)}Search or go to…<span class="kbd">Ctrl K</span></button>${play}</header>`;
}
/* ONE store for everything that asks for attention. Sidebar dots, tab dots and any list read from it; nothing counts on its own.
   sev: 'warn' (needs attention: amber) or 'err' (critical: red). nav: the page it belongs to; tab: 'page:tab' when it belongs to a tab. */
function NOTES() {
  const p = P(), L = [], add = (nav, sev, text, tab) => L.push({ nav, sev, text, tab: tab || '' });
  if (p.pending) add('vers', 'warn', 'You have unsaved changes');
  missingMasters(p).forEach(m => add('load', 'err', `${m[0]} requires ${m[1]}, which is missing`));
  const ooo = outOfOrder(p); if (ooo) add('load', 'warn', `${plural(ooo, 'plugin')} out of order`);
  if (!stableNow(p)) add('load', 'warn', 'A change has not been tested');
  if (!stableNow(p) && p.mods.some(m => m.on)) add('stab', 'warn', 'This version is not tested yet');
  const fs = farState(p); if (fs === 'never' || fs.startsWith('stale')) add('far', 'warn', fs === 'never' ? 'LOD is not built' : 'LOD is out of date');
  lodLeftOut(p).forEach(x => add('far', 'warn', 'A plugin is left out of LOD', 'far:p'));
  p.mods.filter(m => modAttention(m, p)).forEach(m => add('mods', missingMasters(p).length ? 'err' : 'warn', `${(CAT[m.id] || { name: m.id }).name} needs attention`));
  if (p.ttwOn && !S.g.ttwInstalled) add('mods', 'warn', 'Tale of Two Wastelands is not installed');
  if (updAvail()) add('system', 'warn', 'An update is available');
  if (S.g.docRun) { const it = docItems(p); DOC.flatMap(g => g[1]).forEach(k => { const v = it[k]; if (v.st === 'fail') add('doctor', 'err', `${v.n}: ${v.t}`); else if (v.st === 'warn') add('doctor', 'warn', `${v.n}: ${v.t}`); }); }
  const lg = testLog(p), le = lg.filter(l => l.k === 'err' || l.k === 'fail').length, lw = lg.filter(l => l.k === 'warn').length;
  if (le) add('stab', 'err', 'The stability log has errors', 'stab:l'); else if (lw) add('stab', 'warn', 'The stability log has warnings', 'stab:l');
  return L;
}
/* the dot for a set of notes: the worst severity wins; the tooltip says why */
function ndot(list) {
  if (!list.length) return '';
  const sev = list.some(n => n.sev === 'err') ? 'err' : 'warn', n = list.length, why = `${n} ${sev === 'err' ? (n === 1 ? 'problem' : 'problems') : (n === 1 ? 'warning' : 'warnings')}: ${list.map(x => x.text).join('; ')}`;
  return `<span class="ndot ${sev}" role="img" title="${esc(why)}" aria-label="${esc(why)}"></span>`;
}
function sideHTML() {
  const doc = docSummary();
  const p = P(), mm = missingMasters(p).length, ooo = outOfOrder(p), unt = stableNow(p) ? 0 : 1, fs = farState(p), att = p.mods.filter(m => modAttention(m, p)).length + (p.ttwOn && !S.g.ttwInstalled ? 1 : 0);
  const NT = NOTES(), bdg = new Proxy({}, { get: (_, id) => ndot(NT.filter(n => n.nav === id)) });
  const busyNav = new Set(runningJobs().map(j => j.nav));
  return `<nav class="side" aria-label="Pages">${NAV.map(([h, items]) => `<div class="navh">${h}</div>${items.map(([id, t, icon]) => `<button type="button" class="nav ${U.page === id || (id === 'far' && U.page === 'farset') || (id === 'mods' && U.page === 'ttw') ? 'on' : ''}" data-act="nav" data-arg="${id}" data-k="nav:${id}" ${U.page === id ? 'aria-current="page"' : ''}>${ic(icon, 18)}<span>${t}</span>${busyNav.has(id) ? `<span class="jspin" role="img" aria-label="${t}: running" title="Running">${ic('refresh', 16, 'spin')}</span>` : ''}${bdg[id] || ''}</button>`).join('')}`).join('')}</nav>`;
}
function docSummary() { if (!S.g.docRun) return null; const it = docItems(P()), V = DOC.flatMap(g => g[1]).map(k => it[k]); const f = V.filter(c => c.st === 'fail').length, w = V.filter(c => c.st === 'warn').length; return f ? ['err', `${f} failed`, f] : w ? ['warn', `${w} warnings`, w] : null; }
function footHTML() {
  /* the footer holds no status: running work shows on its page, in the sidebar (a spinner) and as a toast; the footer keeps the design notes and the shortcuts */
  return `<footer class="foot"><span class="sp"></span><button type="button" class="btn ghost sm" data-act="changed" data-arg="" data-k="changed:" title="What this proposal changes compared with the current app">Design notes</button><button type="button" class="btn ghost sm" data-act="shortcuts" data-arg="" data-k="shortcuts:"><span class="kbd" style="margin:0">?</span><span>Shortcuts</span></button></footer>`;
}

/* ---------- Home ---------- */
function recCard(p, where) {
  if (stableNow(p) || p.dismissed.includes(sig(p))) return '';
  const running = J['stab:' + p.id];
  if (running) return ''; /* a running test is the job's own snackbar (overlays.js), never a second one */
  const acts = running ? btn('Show test', { k: 'sec', cls: 'sm', act: 'stabShow', arg: '' })
    : btn('Not now', { k: 'ghost', cls: 'sm', act: 'recDismiss', arg: where }) + (lastStable(p) ? btn('Revert to last stable version', { k: 'sec', cls: 'sm', icon: 'undo', act: 'vRevertStable', arg: '' }) : '') + btn('Run stability test', { k: 'primary', cls: 'sm', icon: 'play', act: 'stabGo', arg: where, title: 'A 20-minute test checks these mods in this order.' });
  const title = running ? `Being tested · ${Math.round(running.p * 100)} %` : 'Not tested yet';
  return `<div class="toast snack" role="note" data-key="snack"><span class="bi">${ic('flask', 16)}</span><div class="bt">${title}</div><div class="ba">${acts}</div>${btn('', { k: 'ghost', cls: 'icon', icon: 'x', act: running ? 'toastX' : 'recDismiss', arg: running ? '' : where, title: 'Dismiss' })}</div>`;
}
/* one count: an unfinished collection makes the Mods row say so, instead of a separate row next to "Mods: OK" */
const homeChecks = p => { const L = checks(p), ml = L.find(c => c.id === 'modslater'); if (!ml) return L; const m = L.find(c => c.id === 'mods'); if (m && ml.st !== 'ok') { m.st = ml.st; m.t = ml.t; m.why = ml.why; m.fix = ml.fix; m.go = 'colls'; } return L.filter(c => c !== ml); };
const homeRows = p => {
  /* short list: game, TTW, mods, load order, LOD; storage, engine and version rows only when they need attention */
  const L = homeChecks(p), want = ['game', 'ttw', 'mods', 'load', 'far'];
  return L.filter(c => want.includes(c.id) || c.st !== 'ok').filter(c => c.id !== 'stab').map(c => shortRow(c, p));
};
const shortRow = (c, p) => c.id === 'ttw' && c.st === 'ok' ? { ...c, st: p.ttwOn ? 'ok' : 'off', t: p.ttwOn ? 'Installed' : S.g.ttwInstalled ? 'Installed, disabled here' : 'Not installed' } : { ...c, n: c.id === 'far' ? 'LOD' : c.n, t: c.st === 'ok' ? 'OK' : c.t };
const ROWNAV = { game: 'settings', store: 'settings', engine: 'system', ttw: 'mods', mods: 'mods', load: 'load', far: 'far', stab: 'stab', modslater: 'colls' };
PAGES.home = () => {
  const p = P(), pl = U.play;
  let rows = homeRows(p), card = '', status, big;
  if (pl && pl.state === 'checking') {
    rows = pl.list.map((c, i) => i < pl.i ? shortRow(c, p) : i === pl.i ? { ...c, st: 'run', t: 'Checking…' } : { ...c, st: 'wait', t: 'Waiting' });
    status = 'Checking before play'; big = [stt('run', 'Checking this profile'), `Check ${Math.min(pl.i + 1, pl.list.length)} of ${pl.list.length}`];
    card = `<div class="card">${pbar((pl.i) / pl.list.length)}<div class="cca">${btn('Cancel', { k: 'ghost', act: 'playCancel', arg: '' })}</div></div>`;
  } else if (pl && pl.state === 'failed') {
    const bad = pl.list.filter(c => c.st === 'fail');
    status = 'Play stopped by a check'; rows = pl.list.map((c, i) => i <= pl.stopAt ? shortRow(c, p) : { ...c, st: 'wait', t: 'Not checked' });
    card = `<div class="card" role="alert"><div class="phdr" style="margin:0 0 10px;min-height:0">${ic('err', 24, 'errc')}<h2 style="margin:0;font-size:1.15rem">Play stopped: ${plural(bad.length, 'check')} failed</h2></div><div class="rows">${bad.map(c => `<div class="r click" role="button" tabindex="0" data-act="nav" data-arg="${ROWNAV[c.id]}" data-k="chkrow:${c.id}"><span class="nm">${c.n}</span><span class="end">${tag(c.why, 'err', 'err')}</span></div>`).join('')}</div><div class="cca">${cdBtn('play')}${btn(bad[0].fix[0], { k: 'primary', act: bad[0].fix[1], arg: bad[0].fix[2] })}</div></div>`;
    big = [stt('fail', 'Play stopped'), 'Fix the failed check'];
  } else if (pl && pl.state === 'warned') {
    const w = pl.list.filter(c => c.st === 'warn');
    status = 'Ready, with warnings'; rows = pl.list.map(c => shortRow(c, p));
    card = `<div class="card" role="alert"><div class="phdr" style="margin:0 0 10px;min-height:0">${ic('warn', 24, 'warnc')}<h2 style="margin:0;font-size:1.15rem">Before you play: ${plural(w.length, 'warning')}</h2></div><div class="rows">${w.map(c => `<div class="r click" role="button" tabindex="0" data-act="nav" data-arg="${ROWNAV[c.id]}" data-k="chkrow:${c.id}"><span class="nm">${c.n}</span><span class="end">${tag(c.why, 'warn', 'warn')}${c.id === 'stab' && lastStable(p) ? btn('Revert to last stable version', { k: 'sec', cls: 'sm', icon: 'undo', act: 'vRevertStable', arg: '' }) : ''}${btn(c.fix[0], { k: 'sec', cls: 'sm', act: c.fix[1], arg: c.fix[2] })}</span></div>`).join('')}</div><div class="cca">${btn('Cancel', { k: 'ghost', act: 'playCancel', arg: '' })}</div></div>`;
    big = [stt('warn', 'Ready, with warnings'), 'You can play, or fix these first'];
  } else if (U.run) { status = 'Playing'; big = [stt('ok', 'Playing'), `${esc(prof(U.run.pid).name)} · ${hm(sinceMins(U.run.start))}`]; }
  else if (pl && pl.state === 'starting') { status = 'Starting'; big = [stt('run', 'Starting the game'), 'Loading your mods']; }
  else {
    const L = homeChecks(p), f = L.filter(c => c.st === 'fail').length, w = L.filter(c => c.st === 'warn').length;
    status = f ? 'Needs attention' : w ? 'Ready, with warnings' : 'Ready to play';
    big = f ? [stt('fail', 'Needs attention'), 'Play checks first and shows the fix'] : w ? [stt('warn', 'Ready, with warnings'), 'Play shows them before it starts'] : [stt('ok', 'Ready to play'), 'All set. Go on, the Mojave’s waiting.'];
  }
  const tot = S.g.sessions.reduce((a, s) => a + s.mins, 0), last = S.g.sessions[S.g.sessions.length - 1];
  const listH = rows.map(c => `<div class="r click" role="button" tabindex="0" data-act="nav" data-arg="${ROWNAV[c.id]}" data-k="hrow:${c.id}"><span class="nm">${c.n}</span><span class="end">${c.st === 'fail' && c.why ? tag(c.why, 'err') : ''}${stt(c.st, c.t)}${ic('chev', 16, 'muted')}</span></div>`).join('');
  const busy = !!U.run || (pl && (pl.state === 'checking' || pl.state === 'starting'));
  const ver = p.versions.find(v => v.id === p.cur) || p.versions[0];
  const all = homeChecks(p).filter(c => c.id !== 'stab');
  const bad = all.find(c => c.st === 'fail') || all.find(c => c.st === 'warn');
  const farRow = all.find(c => c.id === 'far' && c.st !== 'ok');
  /* the next thing to do: a failed or warned check first, then an update, then an unbuilt LOD */
  const nxt = bad ? { ic: bad.st === 'fail' ? 'err' : 'warn', t: bad.n, s: bad.t, go: bad.go || ROWNAV[bad.id], b: bad.st === 'fail' ? 'Fix' : 'Review' } : updAvail() ? { ic: 'dl', t: `Raul's Toolbox ${TB().nw}`, s: 'Update available', go: 'system', b: 'Update' } : farRow ? { ic: 'lod', t: 'LOD', s: farRow.t, go: 'far', b: 'Build' } : null;
  const hero = `<div class="hhero"><span class="hmark">${ic(U.run ? 'play' : 'app', 30)}</span><div class="hmain"><div class="hst">${big[0]}</div><div class="hsub">${ic('user', 14)}<b>${esc(p.name)}</b><span class="hdot">·</span>${esc(vName(ver))} ${stableChip(p)}</div></div>${nxt ? `<div class="hnext"><span class="muted">${esc(nxt.t)}: ${esc(nxt.s)}</span>${btn(nxt.b, { k: 'primary', act: 'nav', arg: nxt.go, key: 'hnext' })}</div>` : ''}</div>`;
  /* one list: every check with its status pill; a failed or warned one has its fix button, a pending update and an unbuilt LOD are rows too */
  const ord = { fail: 0, warn: 1 };
  const fixB = c => c.st === 'fail' || c.st === 'warn' ? btn(c.st === 'fail' ? 'Fix' : 'Review', { k: 'sec', cls: 'sm', act: 'nav', arg: c.go || ROWNAV[c.id] }) : c.id === 'ttw' && c.st !== 'ok' || (c.id === 'ttw' && c.t === 'Not installed') ? btn('Add', { k: 'sec', cls: 'sm', icon: 'plus', act: 'nav', arg: 'mods' }) : '';
  const crow = c => `<div class="hrow2 ${c.st}" data-k="hrow:${c.id}"><span class="hn">${esc(c.n)}</span><span class="hs2">${stt(c.st, c.st === 'ok' ? 'OK' : c.t)}</span><span class="ha">${fixB(c)}</span></div>`;
  const list = rows.slice().sort((a, b) => (ord[a.st] ?? 2) - (ord[b.st] ?? 2));
  const upd = updAvail() ? `<div class="hrow2 warn" data-k="hrow:upd"><span class="hn">Raul's Toolbox</span><span class="hs2">${stt('warn', `${TB().nw} available`)}</span><span class="ha">${btn('Update', { k: 'sec', cls: 'sm', act: 'nav', arg: 'system' })}</span></div>` : '';
  const chips = `<div class="sec">${sech('Checks')}<div class="hrows">${list.map(crow).join('')}${upd}</div></div>`;
  const next = '';
  const rec = S.g.sessions.slice(-4).reverse();
  const act = !rec.length ? '' : `<div class="hact">${ic('clock', 16)}<span class="muted">Last played</span>${rec.length ? rec.map(s => `<span class="hs"><b>${dayLabel(s.t)}</b>${hm(s.mins)}<span class="muted">${esc(prof(s.pid).name)}</span></span>`).join('') : '<span class="muted">No sessions yet. Press Play to start one.</span>'}${rec.length ? `<span class="hs tot muted">${hm(tot)} in all</span>` : ''}</div>`;
  return pageWrap('home', hdr('home', 'Home', '') + card + recCard(p, 'home') + hero + next + chips + act);
};

/* ---------- Collections ---------- */
PAGES.colls = () => listsTab(P());

/* ---------- Installed ---------- */
PAGES.mods = () => {
  const p = P(), on = p.mods.filter(m => m.on).length;
  const head = hdr('mods', 'Installed', cntOf(on, p.mods.length, 'enabled'), stableChip(p));
  return pageWrap('mods-list', head + recCard(p, 'mods') + modList(p));
};
PAGES.vers = () => { const p = P(); abar(btn('Create version…', { k: 'sec', icon: 'plus', act: 'vCreateNew', arg: '' })); return pageWrap('mods-versions', hdr('clock', `Versions of ${esc(p.name)}`, `${plural(p.versions.length, 'version')} · ${GB(profSize(p))}`, stableChip(p)) + `<p class="muted" style="margin:-6px 6px 12px">Saved points of this profile. Go back to any of them.</p>` + recCard(p, 'mods') + versionsTab(p)); };
/* Proposal: results first. "Run benchmark ▾" in the header: the run, and in its menu the game window and the settings (remembered). */
const benchNm = (p, r) => { const v = p.versions.find(x => x.id === r.vid); return `${p.name} · ${v ? vName(v) : 'earlier'}`; };
const short = (t, n = 28) => `<span class="nmx" title="${esc(t)}">${esc(t.length > n ? t.slice(0, n - 1) + '…' : t)}</span>`;
function benchPage2() {
  const p = P(), T = testParts(p), last = T.last, prev = T.prev, bw = S.g.benchWin || 'min', bc = T.bc;
  U.pactItems = [{ head: 'Game window' }, ...[['head', 'Headless'], ['min', 'Minimized'], ['full', 'Full screen']].map(([v, t]) => ({ label: t, icon: v === bw ? 'check' : 'off', act: 'benchWin', arg: v, cur: v === bw })), { sep: 1 }, { head: 'Settings' }, ...[['same', 'Same as game'], ['custom', 'Custom']].map(([v, t]) => ({ label: t, icon: (v === 'custom') === !!bc.custom ? 'check' : 'off', act: 'benchSet', arg: v })), { sep: 1 }, { label: 'Your game settings never change', icon: 'info', act: 'noop', arg: '', dis: 1 }];
  const split = T.jb ? btn('Cancel', { k: 'ghost', act: 'cancelJob', arg: 'bench:' + p.id }) : `<span class="pacts">${btn('Run benchmark', { k: 'primary', icon: 'play', act: 'benchGo', arg: '', dis: T.noMod, title: T.noMod ? T.noModWhy : undefined })}${btn('', { k: 'sec', cls: 'icon', icon: 'chevd', act: 'pmenu', arg: 'bw', key: 'pmenu:bw', pop: 'menu', exp: !!(U.menu && U.menu.anchor === 'pmenu:bw'), title: `Game window: ${bw === 'head' ? 'headless' : bw === 'min' ? 'minimized' : 'full screen'}; settings: ${bc.custom ? 'custom' : 'same as game'}` })}</span>`;
  const delta = last && prev ? Math.round((last.avg - prev.avg) / prev.avg * 100) : null;
  const head = last ? `<div class="card"><div class="muted">${short(benchNm(p, last), 40)} · ${fdate(last.t)}</div><div style="font-size:1.35rem;font-weight:700;margin-top:4px">${delta === null ? `${last.avg} fps on average` : delta === 0 ? `Same speed as ${fdate(prev.t)}: ${last.avg} fps` : `${Math.abs(delta)} % ${delta > 0 ? 'faster' : 'slower'} than ${fdate(prev.t)}: ${last.avg} fps${last.low >= prev.low ? ', no more stutter' : ', more stutter'}`}</div></div>` : T.tiles;
  const hist = p.bench.slice(-5).reverse().map((r, i) => `<div class="r" style="min-height:44px"><span class="muted" style="flex:0 0 70px">${fdate(r.t)}</span><span style="flex:1;min-width:0">${short(benchNm(p, r))}</span><span style="flex:0 0 90px"><b>${r.avg}</b> fps</span><span style="flex:0 0 120px" class="muted">1 % low ${r.low}</span>${i === 0 ? tag('Latest', 'acc') : ''}</div>`).join('');
  const dt = det('bench', 'Details: routes walked, settings, chart', `${T.benchSettings}${last ? routeMaps() : ''}<div style="margin-top:12px">${benchChart(p)}</div>`);
  return pageWrap('bench', hdr('bolt', 'Benchmarks', plural(p.bench.length, 'run'), split) + (T.jb ? T.benchRun : head + (last ? T.tiles : '')) + (p.bench.length ? `<div class="sec"><div class="sech"><span class="t">History</span></div><div class="rows collrows">${hist}</div></div>` : '') + dt);
}
function picsPage2() {
  const p = P(), T = testParts(p), j = T.jpix, A = T.A, B = T.B, one = U.picMode === 'one';
  const nm = s => `${s.pr.name} · ${vName(s.v)}`;
  const avgOf = s => { const rs = s.pr.bench.filter(r => r.vid === s.v.id); return rs.length ? rs[rs.length - 1].avg : null; };
  const a = avgOf(A), b = avgOf(B);
  const headline = a && b ? (a === b ? `${nm(B)} and ${nm(A)} run alike: ${b} fps` : `${short(nm(b > a ? B : A), 30)} is ${Math.round(Math.abs(b - a) / Math.min(a, b) * 100)} % faster than ${short(nm(b > a ? A : B), 30)}`) : 'No benchmark of both yet: run one to compare their speed';
  U.pactItems = [{ label: 'Profile of A…', icon: 'user', act: 'picMenu', arg: 'A:p' }, { label: 'Profile of B…', icon: 'user', act: 'picMenu', arg: 'B:p' }, { sep: 1 }, { label: one ? 'Show both side by side' : 'Show one picture', icon: 'camera', act: 'picMode', arg: one ? 'two' : 'one' }];
  const more = btn('', { k: 'ghost', cls: 'icon', icon: 'more', act: 'pmenu', arg: 'pc', key: 'pmenu:pc', pop: 'menu', exp: !!(U.menu && U.menu.anchor === 'pmenu:pc'), title: 'More actions' });
  const main = j ? btn('Cancel', { k: 'ghost', act: 'cancelJob', arg: 'pics:' + p.id }) : btn('Take pictures', { k: 'primary', icon: 'camera', act: 'picsGo', arg: '', title: 'The game starts and takes pictures of each location.' });
  const cap = (s, w) => `<div class="cap"><b>${w}:</b><span title="${esc(nm(s))}" style="display:contents">${T.msel(vName(s.v) + (s.v.id === s.pr.cur ? ' · current' : ''), w + ':v')}</span></div>`;
  const pic = (s, w) => T.pic(s, w).replace(/<div class="cap">.*?<\/div><div class="vp">/s, cap(s, w) + '<div class="vp">');
  const body = j ? T.pics.slice(T.pics.indexOf('<div class="card sunk">')) : one ? `<div class="pics fit one">${pic(B, 'B')}</div>` : `<div class="pics fit">${pic(A, 'A')}${pic(B, 'B')}</div>`;
  const dt = det('pics', 'Details: location, zoom, failures', `<div class="bar">${T.msel(T.curPlace[1], 'pl')}${seg([[1, '1x'], [2, '2x'], [4, '4x'], [8, '8x']].map(([v, t]) => [String(v), t]), [1, 2, 4, 8].includes(U.zoom) ? String(U.zoom) : '', 'zoom', 'Zoom')}<span class="muted" style="margin-left:auto">Wheel zooms, drag pans, double-click resets</span></div>${U.picsWhy ? `<div class="card sunk"><b class="errc">The pictures could not be taken</b><div style="user-select:text;margin-top:6px">${esc(U.picsWhy)}</div></div>` : ''}`);
  return `<div class="pg fit" data-key="pics">${hdr('camera', 'Side by side', `${plural(new Set(p.pics.map(r => r.vid)).size, 'version')} pictured`, `<span class="pacts">${main}${more}</span>`)}<div class="bar"><b style="font-size:1.05rem">${T.curPlace[1]}</b></div>${body}${dt}</div>`;
}
PAGES.bench = () => { const p = P(); return pageWrap('bench', hdr('bolt', 'Benchmarks', plural(p.bench.length, 'run')) + testParts(p).bench); };
PAGES.stab = () => { const p = P(), t = testParts(p); return pageWrap('stab', hdr('shield', 'Stability tests', plural(p.stab.length, 'run'), stableChip(p)) + recCard(p, 'mods') + t.stab + t.log); };
PAGES.pics = () => { const p = P(), j = J['pics:' + p.id]; abar(j ? btn('Cancel', { k: 'ghost', act: 'cancelJob', arg: 'pics:' + p.id }) : btn('Take pictures', { k: 'primary', icon: 'camera', act: 'picsGo', arg: '', title: 'The game starts and takes pictures of each location.' })); return `<div class="pg fit" data-key="pics">${hdr('camera', 'Side by side', `${plural(new Set(p.pics.map(r => r.vid)).size, 'version')} pictured`)}${testParts(p).pics}</div>`; };
function modMatches(m, q, filt, p) {
  const c = CAT[m.id];
  if (q && !(c.name.toLowerCase().includes(q.toLowerCase()) || c.plugins.some(x => x[0].toLowerCase().includes(q.toLowerCase())))) return false;
  if (filt === 'on' && !m.on) return false; if (filt === 'off' && m.on) return false;
  if (filt === 'att' && !modAttention(m, p)) return false;
  return true;
}
function modAttention(m, p) { const mm = missingMasters(p); const files = [...CAT[m.id].plugins.map(x => x[0]), ...p.plugins.filter(x => pinfo(x.f).mod === m.id).map(x => x.f)]; const hit = mm.find(x => files.includes(x[0])); return hit ? `Requires ${hit[1]}` : ''; }
function modList(p) {
  const q = U.q, filt = U.filt, mods = modsInOrder(p);
  const att = mods.filter(m => modAttention(m, p)).length;
  const cnt = { all: p.mods.length, on: p.mods.filter(m => m.on).length, off: p.mods.filter(m => !m.on).length, att };
  const bar = fbar('inst', { ph: 'Search mods', label: 'Search mods', chips: [['all', 'All', cnt.all], ['on', 'Enabled', cnt.on], ['off', 'Disabled', cnt.off], ['att', 'Attention', cnt.att]], count: [mods.filter(m => modMatches(m, q, filt, p)).length, p.mods.length], noun: 'mod' });
  /* the engine, Tale of Two Wastelands and the generated LOD look like groups of mods */
  const sysRow = (o) => `<div class="mrow ${o.open ? 'open' : ''}"><div class="r ${o.act ? 'click' : ''}" ${o.act ? `data-act="rowOpen" data-arg="${o.act}"` : ''}><span class="grip" style="visibility:hidden">${ic('grip', 16)}</span><span class="num">${o.n}</span>${o.act ? `<button type="button" class="nm" style="text-align:left;${o.dim ? 'color:var(--muted)' : ''}" data-act="rowOpen" data-arg="${o.act}" data-k="${o.k}" aria-expanded="${!!o.open}">${o.ico ? `<span class="nic">${o.ico}</span>` : ''}${o.name}</button>` : `<span class="nm" style="${o.dim ? 'color:var(--muted)' : ''}">${o.ico ? `<span class="nic">${o.ico}</span>` : ''}${o.name}</span>`}<span class="end"><span class="tg">${o.end || ''}</span><span class="ver">${o.ver || ''}</span><span class="swc">${o.sw || ''}</span><span class="mspace"></span>${o.act ? `<button type="button" class="chev ${o.open ? 'on' : ''}" data-act="rowOpen" data-arg="${o.act}" aria-label="Details" tabindex="-1">${ic('chev', 16)}</button>` : '<span class="chev"></span>'}</span></div>${o.open ? o.det : ''}</div>`;
  const sysGroup = (title, key, open, count, ctl, rowsH) => `<div class="sec grp g-${key}"><div class="sech click" data-act="sec" data-arg="${key}"><span class="grip" style="visibility:hidden">${ic('grip', 16)}</span><button type="button" class="t" data-act="sec" data-arg="${key}" data-k="grp:${key}" aria-expanded="${open}">${title}</button><span class="r8">${count}${/class="sw/.test(ctl) ? '' : `<span class="cblock muted" title="Cannot be switched off">${ic('lock', 16)}</span>`}${ctl}</span>${fold(open, 'sec', key, (open ? 'Fold ' : 'Unfold ') + title)}</div>${open ? `<div class="rows">${rowsH}</div>` : ''}</div>`;
  const lockCtl = `<span class="muted" title="Always enabled with TTW" style="display:inline-flex;width:22px;justify-content:center">${ic('lock', 16)}</span>`;
  /* built into the engine */
  const bo = U.secs.builtin;
  const bRows = BUILTIN.filter(b => !q || b[0].toLowerCase().includes(q.toLowerCase()));
  const builtin = sysGroup('Built into the engine', 'builtin', bo, cntOf(BUILTIN.length, BUILTIN.length, 'enabled'), tag('Always enabled', 'ok', 'lock'), bRows.map((b, i) => `<div class="mrow"><div class="r"><span class="grip" style="visibility:hidden">${ic('grip', 16)}</span><span class="num">${i + 1}</span><span class="nm">${hl(b[0], q)}</span><span class="sub">${b[2]}</span><span class="end"><span class="tg">${tag(b[1], b[1] === 'Built in' ? 'ok' : 'info')}</span><span class="ver"></span><span class="swc">${lockCtl}</span>${btn('', { k: 'ghost', cls: 'icon', icon: 'ext', act: 'openLink', arg: 'orig:' + b[0], title: `Original mod: ${b[0]}` })}${btn('', { k: 'ghost', cls: 'icon', icon: 'code', act: 'openLink', arg: 'ours:' + b[0], title: `Our version of ${b[0]}` })}</span></div></div>`).join(''));
  /* TTW */
  const tOpen = U.open.ttw, tg = U.secs.ttwgrp;
  const TTWD = [['anchorage', 'Operation Anchorage', 'Anchorage.esm'], ['pitt', 'The Pitt', 'ThePitt.esm'], ['steel', 'Broken Steel', 'BrokenSteel.esm'], ['lookout', 'Point Lookout', 'PointLookout.esm'], ['zeta', 'Mothership Zeta', 'Zeta.esm']];
  const tparts = p.ttwParts || {}, tpOn = id => p.ttwOn && tparts[id] !== false;
  let ttw;
  if (!S.g.ttwInstalled) ttw = sysGroup('Tale of Two Wastelands', 'ttwgrp', tg, cntOf(0, 1, 'enabled'), '', sysRow({ n: 1, ico: ic('ttw', 20), name: 'Tale of Two Wastelands', end: `<span class="sub">Fallout 3 inside New Vegas</span>${tag('Not installed')}${btn('Install…', { k: 'sec', cls: 'sm', icon: 'plus', act: 'ttwStart', arg: '' })}` }));
  else {
    const tdet = `<div class="mdet"><dl class="kv"><dt>What it does</dt><dd>Fallout 3 and its DLC inside New Vegas</dd><dt>Plugins</dt><dd>${ttwFiles(p).length} · always load first</dd><dt>Disabled</dt><dd>Plain New Vegas. TTW stays installed.</dd></dl><div class="acts">${btn(S.g.ttwUpdate ? 'Update TTW…' : 'Check for TTW update', { k: S.g.ttwUpdate ? 'primary' : 'sec', act: S.g.ttwUpdate ? 'ttwStart' : 'ttwCheck', arg: 'update', busy: !!J.ttwcheck })}</div></div>`;
    const lockRow = (n, name, file) => sysRow({ n, sw: lockCtl, name, dim: !p.ttwOn, end: '', ver: file });
    const trows = sysRow({ n: 1, sw: sw(p.ttwOn, 'ttwToggle', '', `Tale of Two Wastelands ${p.ttwOn ? 'enabled' : 'disabled'}`), name: 'Tale of Two Wastelands', act: 'ttw', k: 'rowOpen:ttw', open: tOpen, det: tdet, end: `${S.g.ttwUpdate ? tag('Update available', 'info') : ''}${tag('Bundle', '', 'pin')}`, ver: S.g.ttwVer })
      + TTWD.map(([id, nm, f], i) => sysRow({ n: i + 2, sw: sw(tpOn(id), 'ttwPart', id, `${nm} ${tpOn(id) ? 'enabled' : 'disabled'}`), name: nm, dim: !tpOn(id), end: tag('Fallout 3 DLC'), ver: f })).join('')
      + lockRow(TTWD.length + 2, 'Fallout 3', 'Fallout3.esm') + lockRow(TTWD.length + 3, 'TTW core files', 'TaleOfTwoWastelands.esm');
    ttw = sysGroup('Tale of Two Wastelands', 'ttwgrp', tg, cntOf(p.ttwOn ? 1 + TTWD.filter(d => tpOn(d[0])).length + 2 : 0, TTWD.length + 3, 'enabled'), sw(p.ttwOn ? (TTWD.some(d => !tpOn(d[0])) ? 'mixed' : true) : false, 'ttwToggle', '', p.ttwOn ? 'Tale of Two Wastelands enabled. Disabled: plain New Vegas, TTW stays installed.' : 'Tale of Two Wastelands disabled'), trows);
  }
  /* groups */
  let n = 0; const filtered = !!q || filt !== 'all';
  const D = U.drag;
  const groupsH = p.groups.map((g, gi) => {
    const gm = mods.filter(m => m.g === g.id);
    const vis = gm.filter(m => modMatches(m, q, filt, p));
    const nums = gm.map(() => ++n);
    if (filtered && !vis.length) return '';
    if (g.id === 'ug' && !gm.length) return '';
    const allOn = gm.length && gm.every(m => m.on), someOn = gm.some(m => m.on);
    const open = g.open || filtered;
    const gix = p.groups.filter(x => !D || x.id !== D.id).indexOf(g);
    const dropBefore = D && D.moved && D.kind === 'group' && D.id !== g.id && D.to === gix ? `<div class="dropline" style="margin:0 8px 8px"></div>` : '';
    const rowsH = vis.map(m => {
      const idx = gm.indexOf(m), c = CAT[m.id], o = U.open[m.id], a = modAttention(m, p), gmx = gm.filter(x => !D || x.id !== D.id);
      const drop = D && D.moved && D.kind === 'mod' && D.id !== m.id && D.toG === g.id && D.toI === gmx.indexOf(m) ? '<div class="dropline"></div>' : '';
      return `${drop}<div class="mrow ${o ? 'open' : ''} ${D && D.id === m.id ? 'dragsrc' : ''}" data-mod="${m.id}" data-group="${g.id}" data-idx="${idx}"><div class="r click" data-act="rowOpen" data-arg="${m.id}">
        <span class="grip" data-grip="mod" data-id="${m.id}" title="Drag to move. Keyboard: Alt+Up or Alt+Down on the name.">${ic('grip', 16)}</span><span class="num">${nums[idx]}</span>
                <button type="button" class="nm" style="text-align:left;${m.on ? '' : 'color:var(--muted)'}" data-act="rowOpen" data-arg="${m.id}" data-k="mod:${m.id}" data-move="mod" aria-expanded="${!!o}">${hl(c.name, q)}</button>
        <span class="end"><span class="tg">${a ? tag(a, 'err', 'err') : ''}${c.addon ? tag('Made by raul', 'acc') : ''}${c.kind === 'dll' ? tag('Engine plugin') : c.kind === 'assets' ? tag('Files only') : ''}</span><span class="ver">${c.ver}</span><span class="swc" data-act="modToggle" data-arg="${m.id}">${sw(m.on, 'modToggle', m.id, `${c.name} ${m.on ? 'enabled' : 'disabled'}`)}</span>${btn('', { k: 'ghost', cls: 'icon', icon: 'more', act: 'modMenu', arg: m.id, title: `${c.name} options`, pop: 'menu' })}<button type="button" class="chev ${o ? 'on' : ''}" data-act="rowOpen" data-arg="${m.id}" aria-label="Details for ${esc(c.name)}" tabindex="-1">${ic('chev', 16)}</button></span></div>
        ${o ? modDetail(p, m) : ''}</div>`;
    }).join('');
    const gmx0 = gm.filter(x => !D || x.id !== D.id), dragHere = !!(D && D.moved && D.kind === 'mod' && D.toG === g.id);
    /* an empty group is itself the drop slot (no insertion line); a folded group highlights its header */
    const slotOn = dragHere && !gm.length, headOn = dragHere && !open && !!gm.length;
    const endDrop = dragHere && gmx0.length && D.toI === gmx0.length ? '<div class="dropline"></div>' : '';
    const isUG = g.id === 'ug';
    return `${dropBefore}<div class="sec grp ${D && D.kind === 'group' && D.id === g.id ? 'dragsrc' : ''}" data-groupcard="${g.id}" data-gi="${gi}"><div class="sech click ${headOn ? 'dt' : ''}" data-act="grpFold" data-arg="${g.id}">
      <span class="grip" data-grip="group" data-id="${g.id}" title="Drag to move the group">${ic('grip', 16)}</span>
      <button type="button" class="t" data-act="grpFold" data-arg="${g.id}" data-k="grp:${g.id}" data-move="group" aria-expanded="${open}">${esc(g.name)}</button>
      <span class="r8">${cntOf(gm.filter(x => x.on).length, gm.length, 'enabled', { warn: someOn && !allOn })}${gm.length ? sw(allOn ? true : someOn ? 'mixed' : false, 'grpToggle', g.id, `All mods in ${g.name}`) : ''}${btn('', { k: 'ghost', cls: 'icon', icon: 'more', act: 'grpMenu', arg: g.id, title: `${g.name} options`, pop: 'menu' })}</span>${fold(open, 'grpFold', g.id, (open ? 'Fold ' : 'Unfold ') + g.name)}</div>
      ${open ? `<div class="rows">${rowsH || (gm.length ? '' : `<div class="empty dslot ${slotOn ? 'dt' : ''}" data-dslot="${g.id}">${slotOn ? 'Drop here' : isUG ? 'Mods without a group land here.' : 'Empty group. Drag mods here, or use Move to group in a mod’s details.'}</div>`)}${endDrop}</div>` : ''}</div>`;
  }).join('') + (D && D.moved && D.kind === 'group' && D.to === p.groups.length - 1 ? '<div class="dropline" style="margin:0 8px 8px"></div>' : '');
  const none = filtered && !mods.some(m => modMatches(m, q, filt, p)) ? `<div class="empty">No mods match${q ? ` “${esc(q)}”` : ''}. ${btn('Clear filters', { k: 'ghost', cls: 'sm', act: 'clearFilt', arg: '' })}</div>` : '';
  const ust = U.undo[p.id] || [];
  abar((ust.length ? btn('Undo', { k: 'ghost', icon: 'undo', act: 'undo', arg: '', title: `Undo: ${ust[ust.length - 1].label}` }) : '') + btn('Install mod…', { k: 'primary', icon: 'plus', act: 'install', arg: '' }));
  const ghost = D && D.moved ? `<div class="dghost" style="left:${gx(D.x) + 12}px;top:${gy(D.y) - 18}px">${ic('grip', 16)}<b>${esc(D.kind === 'mod' ? CAT[D.id].name : p.groups.find(g => g.id === D.id).name)}</b>${tag(D.kind === 'mod' ? 'Moving' : 'Moving group', 'acc')}</div>` : '';
  if (ROWS_V2()) {
    /* proposal: the engine's own mods and the generated LOD are one quiet group, folded by default; the empty state is one line of text */
    const gst = genState(p), gb = p.far.built, goff = !!p.far.genOff, mshow = !q && filt === 'all';
    const mrows = mshow ? sysRow({ n: '', ico: ic('chip', 18), name: 'Engine', sw: lockCtl, end: '', ver: `${BUILTIN.length} plugins built in` })
      + (gst ? sysRow({ n: '', ico: ic('lod', 18), name: `LOD · ${esc(p.name)}`, dim: goff, end: `${goff ? tag('Disabled') : ''}<span class="rowact">${btn('', { k: 'ghost', cls: 'icon', icon: 'refresh', act: 'nav', arg: 'far', title: 'Regenerate on the LOD page' })}${btn('', { k: 'ghost', cls: 'icon', icon: 'trash', act: 'genDelete', arg: '', title: 'Delete the generated LOD' })}</span>`, ver: `${fdate(gb.t)} ${ftime(gb.t)} · ${QUAL[gb.q] ? QUAL[gb.q][0] : 'Custom'}` }) : '') : '';
    const mg = mshow ? sysGroup('Managed by the Toolbox', 'managed', U.secs.managed, cntOf(gst && !goff ? 2 : 1, gst ? 2 : 1, 'enabled'), '', mrows) : '';
    return bar + (p.mods.length || filtered ? '' : `<p class="muted" style="margin:0 0 14px">No mods of your own in ${esc(p.name)} yet. Install the first one from the top of the page.</p>`) + mg + ttw + groupsH + `<button type="button" class="newgrp" data-act="newGroup" data-arg="" data-k="newgrp">${ic('plus', 14)} New group</button>` + none + ghost;
  }
  return bar + builtin + genRow(p, q, filt) + (p.mods.length || filtered ? '' : `<div class="banner info"><span class="bi">${ic('mods', 22)}</span><div><div class="bt">No mods in ${esc(p.name)} yet</div><div class="bs">Install one from an archive. The engine already has the script extenders built in.</div></div><div class="ba">${btn('Install mod…', { k: 'primary', icon: 'plus', act: 'install', arg: '' })}</div></div>`) + ttw + groupsH + none + ghost;
}
function modDetail(p, m) {
  const c = CAT[m.id], pl = [...c.plugins.map(x => x[0]), ...p.plugins.filter(x => pinfo(x.f).mod === m.id && !c.plugins.some(y => y[0] === x.f)).map(x => x.f)];
  return `<div class="mdet"><dl class="kv"><dt>What it does</dt><dd>${c.what}</dd><dt>Plugins</dt><dd>${pl.length ? pl.map(f => `<span class="mono">${esc(f)}</span>`).join('<br>') : c.kind === 'dll' ? 'None · an engine plugin' : 'None · files only'}</dd>${m.opts && m.opts.length ? `<dt>Options</dt><dd>${m.opts.map(esc).join(' · ')}</dd>` : ''}${confRows(p, m)}<dt>Size</dt><dd>${c.size >= 1000 ? (c.size / 1000).toFixed(1) + ' GB' : c.size + ' MB'}</dd><dt>Installed</dt><dd>${fdate(m.at)}</dd>
    <dt><label for="mg-${m.id}">Group</label></dt><dd><select class="inp" id="mg-${m.id}" data-in="modGroup" data-id="${m.id}" data-val="${m.g}" data-k="mg:${m.id}" style="height:34px">${p.groups.map(g => `<option value="${g.id}" ${g.id === m.g ? 'selected' : ''}>${esc(g.name)}</option>`).join('')}</select></dd></dl>
    <div class="acts">${btn('Up', { k: 'ghost', cls: 'sm', icon: 'up', act: 'modMove', arg: m.id + ':-1', title: 'Move up (Alt+Up)' })}${btn('Down', { k: 'ghost', cls: 'sm', icon: 'down', act: 'modMove', arg: m.id + ':1', title: 'Move down (Alt+Down)' })}${btn('Remove…', { k: 'sec', cls: 'sm danger', icon: 'trash', act: 'modRemove', arg: m.id })}</div></div>`;
}

/* Side by side: the locations of this profile, and what A and B show (a profile and one of its versions; the current version against the one before it until chosen) */
const picPlaces = p => { const all = PLACES.filter(x => x[2] !== 'Capital Wasteland' || ttwActive(p)); if (U.picWorld === 'cw' && !ttwActive(p)) U.picWorld = 'nv'; const q = (U.picQ || '').trim().toLowerCase(); const w = x => x[2] === 'Capital Wasteland' ? 'cw' : 'nv'; return all.filter(x => q ? (x[1].toLowerCase().includes(q) || x[2].toLowerCase().includes(q)) : w(x) === U.picWorld); };
const picPick = which => { const p = P(), vcur = p.versions.find(v => v.id === p.cur) || p.versions[p.versions.length - 1], vprev = p.versions.filter(v => v.t < vcur.t).sort((a, b) => b.t - a.t)[0] || vcur; const s = U['pic' + which], pr = s && prof(s.pid), v = pr && pr.versions.find(x => x.id === s.vid); return pr && v ? { pr, v } : { pr: p, v: which === 'A' ? vcur : vprev }; };
/* The routes the benchmark walks, as the engine plans them with the game's own pathing (x, y in game units; mocked) */
const BENCH_ROUTES = [
  ['Goodsprings', [[-67857, 2332], [-68120, 2560], [-68470, 2900], [-68833, 3145], [-69380, 3260], [-69910, 3390], [-70390, 3462]]],
  ['Hoover Dam', [[74097, 29318], [73560, 29540], [73020, 29720], [72570, 29870], [72080, 29600], [71590, 29260], [71115, 28963]]],
  ['Freeside', [[2845, 425], [2410, 450], [1980, 470], [1592, 485], [1020, 780], [420, 1150], [-461, 1553]]],
  ['The Strip', [[1004, 8722], [820, 8010], [600, 7240], [422, 6530], [1290, 6330], [2370, 6120], [3453, 5938]]],
  ['Big MT', null, 'No path, skipped']
];
/* One small map per place: the route from above, north up, start hollow and end filled */
function routeMaps() {
  const W = 168, H = 96, pad = 10;
  const tile = ([name, pts, why]) => {
    if (!pts) return `<div class="rmap"><div class="rmv empty" role="img" aria-label="${esc(name)}: ${esc(why)}">${esc(why)}</div><div class="sl">${esc(name)}</div></div>`;
    const xs = pts.map(q => q[0]), ys = pts.map(q => q[1]);
    const x0 = Math.min(...xs), y0 = Math.min(...ys), sw = Math.max(...xs) - x0 || 1, sh = Math.max(...ys) - y0 || 1;
    const k = Math.min((W - 2 * pad) / sw, (H - 2 * pad) / sh), ox = (W - sw * k) / 2, oy = (H - sh * k) / 2;
    const xy = q => [(ox + (q[0] - x0) * k).toFixed(1), (H - oy - (q[1] - y0) * k).toFixed(1)];
    const line = pts.map(q => xy(q).join(',')).join(' '), a = xy(pts[0]), b = xy(pts[pts.length - 1]);
    const len = Math.round(pts.slice(1).reduce((s, q, i) => s + Math.hypot(q[0] - pts[i][0], q[1] - pts[i][1]), 0));
    const grid = [1, 2, 3].map(g => `<line x1="${g * W / 4}" y1="0" x2="${g * W / 4}" y2="${H}"/>`).join('') + [1, 2].map(g => `<line x1="0" y1="${g * H / 3}" x2="${W}" y2="${g * H / 3}"/>`).join('');
    const nums = pts.map((q, i) => { const c = xy(q); return i && i < pts.length - 1 ? `<circle cx="${c[0]}" cy="${c[1]}" r="2.6" class="rwp"/><text x="${c[0]}" y="${+c[1] - 5}" class="rnum" text-anchor="middle">${i + 1}</text>` : ''; }).join('');
    return `<div class="rmap"><svg class="rmv" viewBox="0 0 ${W} ${H}" role="img" aria-label="${esc(name)}: route of ${pts.length} points"><g class="rgrid">${grid}</g><polyline class="rpath" data-n="${pts.length}" points="${line}" fill="none" stroke="var(--accent)" stroke-width="2.5" stroke-linejoin="round" stroke-linecap="round"/>${nums}<circle cx="${a[0]}" cy="${a[1]}" r="5" class="rstart"/><text x="${a[0]}" y="${+a[1] + 2.6}" class="rnum s" text-anchor="middle">1</text><circle cx="${b[0]}" cy="${b[1]}" r="5" class="rend"/><text x="${b[0]}" y="${+b[1] + 2.6}" class="rnum e" text-anchor="middle">${pts.length}</text></svg><div class="sl">${esc(name)} · ${len.toLocaleString('en')} units</div></div>`;
  };
  return `<div class="sech" style="min-height:32px;padding-top:12px"><span class="muted">Routes walked</span></div><div class="rmaps">${BENCH_ROUTES.map(tile).join('')}</div>`;
}

/* The benchmark, stability and picture cards, one page each */
/* The two stability tests: Rapid loads the 10 locations most likely to crash, Extended all of them (80 of the Mojave Wasteland, 122 with Tale of Two Wastelands). Only an Extended pass makes a setup tested. */
const STAB_SUITES = { rapid: { name: 'Rapid', places: 10, mins: 2, note: 'Loads the 10 locations most likely to crash, a short look at each · about 2 min' }, ext: { name: 'Extended', places: 80, mins: 14, note: 'Loads all 80 locations, a short look at each · about 14 min' } };
function testParts(p) {
  const jb = J['bench:' + p.id], js = J['stab:' + p.id], jpix = J['pics:' + p.id];
  const noMod = !p.mods.some(m => m.on), noModWhy = 'No mod is on, so there is nothing to test.';
  const last = p.bench[p.bench.length - 1], prev = p.bench[p.bench.length - 2];
  const tiles = last ? `<div class="stiles"><div class="stile"><div class="sl">Average</div><div class="sv okc">${last.avg} fps</div></div><div class="stile"><div class="sl">1 % low</div><div class="sv">${last.low} fps</div></div><div class="stile"><div class="sl">Frame time</div><div class="sv">${last.ft} ms</div><div class="sl">p99 ${last.p99} ms</div></div><div class="stile"><div class="sl">${prev ? `Against ${fdate(prev.t)}` : 'First run'}</div>${prev ? `<div class="sv ${last.avg >= prev.avg ? 'okc' : 'warnc'}">${last.avg >= prev.avg ? '+' : ''}${Math.round((last.avg - prev.avg) / prev.avg * 100)} %</div>` : '<div class="sv">–</div>'}</div></div>` : `<div class="empty">No benchmark for ${esc(p.name)} yet.</div>`;
  const bw = S.g.benchWin || 'min', BW = { head: 'No window: nothing to watch, and the benchmark starts fastest.', min: 'The game starts minimized and silent. Open its window to watch; it ignores keys and clicks until the benchmark ends.', full: 'The game fills the screen with a frame rate counter, silent. It ignores keys and clicks; close its window to cancel.' };
  const benchWin = jb ? '' : `<div class="rows" style="margin:0 0 12px"><div class="r" style="min-height:60px;flex-wrap:wrap"><div style="flex:1;min-width:200px"><div class="nm">Game window</div><div class="sub">${BW[bw]}</div></div><span class="end">${seg([['head', 'Headless'], ['min', 'Minimized'], ['full', 'Full screen']], bw, 'benchWin', 'Benchmark game window')}</span></div></div>`;
  const bc = bsCfg(p), bsum = bsRun(p);
  const benchSettings = jb ? '' : `<div class="rows" style="margin:0 0 12px"><div class="r" style="min-height:60px;flex-wrap:wrap"><div style="flex:1;min-width:200px"><div class="nm">Settings</div><div class="sub">${bc.custom ? `Custom, for the benchmark alone: ${esc(bsDesc(bsum).split(' · ').slice(1).join(' · '))}` : 'The run uses what the Game settings page has. Your game settings never change.'}</div></div><span class="end">${bc.custom ? btn(U.benchEdit ? 'Close' : 'Edit settings', { k: 'ghost', cls: 'sm', act: 'benchEdit' }) : ''}${seg([['same', 'Same as game'], ['custom', 'Custom']], bc.custom ? 'custom' : 'same', 'benchSet', 'Benchmark settings')}</span></div></div>${bc.custom && U.benchEdit ? `<div class="card sunk" role="region" aria-label="Custom benchmark settings"><div class="note" style="margin-bottom:8px">These settings are saved with the profile and hold for the benchmark only.</div>${gsUi(p)}</div>` : ''}`;
  const benchRun = jb ? `<div class="card sunk"><div style="display:flex;gap:12px;align-items:center;margin-bottom:8px">${ic('refresh', 18, 'spin accc')}<b>Running the benchmark route</b><span class="muted">${Math.round(55 + Math.sin(jb.p * 20) * 9)} fps</span></div>${jbar(jb, ['Loading Goodsprings', 'Walking to Primm', 'Crossing the Strip', 'Back to the start'][Math.min(3, Math.floor(jb.p * 4))] + ' · step ' + (Math.min(3, Math.floor(jb.p * 4)) + 1) + ' of 4')}</div>` : '';
  const bench = `<div class="sec">${sech(`${ic('bolt', 16)} Benchmark`, jb ? btn('Cancel', { k: 'ghost', cls: 'sm', act: 'cancelJob', arg: 'bench:' + p.id }) : btn('Run benchmark', { k: 'primary', cls: 'sm', icon: 'play', act: 'benchGo', arg: '', dis: noMod, title: noMod ? noModWhy : undefined }))}${benchWin}${benchSettings}${benchRun || tiles}${!jb && last ? routeMaps() : ''}${!jb && last && last.set ? `<div class="note" style="margin-top:8px">Last run: ${esc(bsDesc(last.set))}</div>` : ''}
    <div style="margin-top:12px">${benchChart(p)}</div><div class="bar" style="margin:8px 0 0">${tag('Average fps', 'acc')}${tag('1 % low, dashed')}${p.events.length ? tag('Changes to the setup', 'info', 'mods') : ''}${bsChanges(p.bench.slice(-8)).some(Boolean) ? tag('Different settings', 'warn') : ''}${p.bench.some(b => b.ex) ? tag('Includes example runs') : ''}</div>
    </div>`;
  /* stability */
  const lastS = p.stab[p.stab.length - 1], stn = stableNow(p);
  const sRun = js ? (() => { const su = STAB_SUITES[js.suite || 'ext'], N = su.places, at = Math.min(N, Math.floor(js.p * N) + 1), h = Math.floor(js.p * 3); js.hitch = h; js.total = N; return `<div class="card sunk" role="status">${jbar(js, js.p < .9 ? `Loading location ${at} of ${N} · ${(typeof PLACES !== 'undefined' && PLACES[at % PLACES.length]) ? PLACES[at % PLACES.length][1] || '' : 'Goodsprings'}` : 'Saving and reloading', '', [['ok', Math.max(0, Math.floor(js.p * N) - h), 'loaded', 'ok'], ['warn', h, 'hitches', 'warn'], ['x', 0, 'failed', 'err']])}</div>`; })() : '';
  const sRes = lastS ? `<div class="r"><span>${lastS.ok ? stt('ok', 'Passed') : stt('fail', 'Crashed')}</span><span class="sub">${STAB_SUITES[lastS.suite || 'ext'].name} · ${fdate(lastS.t)} · ${lastS.ok ? `${lastS.cells} cells, ${lastS.mins} min, ${lastS.hitches} hitches` : `in ${lastS.where} after ${lastS.mins} min`}${lastS.ex ? ' · example run' : ''}</span><span class="end">${lastS.ok ? '' : btn('Show in log', { k: 'ghost', cls: 'sm', act: 'logFilter', arg: 'err' })}</span></div>` : '';
  /* The page header above carries the title and the status chip: this card has neither. The choice of test is centred, then one line with the estimate and Run (or Cancel with the progress), the last result. Known stable versions are on the Versions page. */
  const stab = `<div class="sec">
    ${js ? '' : `<div style="display:flex;justify-content:center;margin-bottom:8px">${seg(Object.entries(STAB_SUITES).map(([k, v]) => [k, `${v.name} · about ${v.mins} min`]), U.stabSuite, 'stabSuite', 'Stability test')}</div>`}
    <div class="cca"><span class="note">${js ? 'Running the ' + STAB_SUITES[js.suite || 'ext'].name + ' test' : STAB_SUITES[U.stabSuite].note}</span>${js ? btn('Cancel', { k: 'ghost', act: 'cancelJob', arg: 'stab:' + p.id }) : btn(`Run ${STAB_SUITES[U.stabSuite].name.toLowerCase()} test`, { k: stn ? 'sec' : 'primary', icon: 'play', act: 'stabGo', arg: 'tab', dis: noMod, title: noMod ? noModWhy : undefined })}</div>
    ${sRun || (sRes ? `<div class="rows">${sRes}</div>` : '')}</div>`;
  /* pictures */
  const allPlaces = picPlaces(p), q = (U.picQ || '').trim().toLowerCase();
  if (!allPlaces.find(x => x[0] === U.picPlace)) U.picPlace = allPlaces[0][0];
  const curPlace = allPlaces.find(x => x[0] === U.picPlace);
  const A = picPick('A'), B = picPick('B');
  const msel = (label, arg) => `<button type="button" class="btn sec sm" style="min-width:0;max-width:100%;overflow:hidden;text-overflow:ellipsis;white-space:nowrap" data-act="picMenu" data-arg="${arg}" data-k="picM:${arg}" aria-haspopup="menu" aria-expanded="${!!(U.menu && U.menu.anchor === 'picM:' + arg)}"><span style="overflow:hidden;text-overflow:ellipsis">${esc(label)}</span>${ic('chevd', 14)}</button>`;
  const pic = (sel, which) => { const rs = sel.pr.pics.filter(r => r.vid === sel.v.id), r = rs[rs.length - 1], nm = `${esc(sel.pr.name)} · ${esc(vName(sel.v))}`;
    const frame = r ? scene(U.picPlace, { q: r.q, trees: r.trees, look: r.look, seed: r.id, label: `${curPlace[1]}, ${plain(sel.pr.name)} · ${plain(vName(sel.v))}` }).replace('<svg ', `<svg style="transform:translate(${(U.pan.x * 100).toFixed(3)}%,${(U.pan.y * 100).toFixed(3)}%) scale(${U.zoom.toFixed(3)})" `)
      : `<div class="empty" style="position:absolute;inset:0;display:flex;flex-direction:column;align-items:center;justify-content:center;gap:10px">${U.picsFail && U.picsFail.place === curPlace[1] ? `<span class="errc">No picture of ${esc(curPlace[1])}: ${esc(U.picsFail.why)}</span>` : `No picture of ${esc(curPlace[1])} in ${nm} has been taken yet`}${J['pics:' + sel.pr.id] ? '' : sel.v.id === sel.pr.cur ? btn('Take pictures of this version', { k: 'sec', cls: 'sm', icon: 'camera', act: 'picsGo', arg: sel.pr.id + ':' + sel.v.id }) : btn('Take pictures of this version', { k: 'sec', cls: 'sm', icon: 'camera', dis: true, title: 'Pictures are taken of the version the Profile has now, not of an older one.' })}</div>`;
    return `<div class="pic fit"><div class="cap"><b>${which}</b>${msel(sel.pr.name, which + ':p')}${msel(vName(sel.v) + (sel.v.id === sel.pr.cur ? ' · current' : ''), which + ':v')}</div><div class="vp">${frame}</div></div>`; };
  const pics = `<div class="bar">${ttwActive(p) ? seg([['nv', 'New Vegas'], ['cw', 'Capital Wasteland']], q ? '' : U.picWorld, 'picWorld', 'World') : '<b class="muted">New Vegas</b>'}${srch('Search locations', 'Search locations', U.picQ, 'picQ', 'in:picQ')}${msel(curPlace[1], 'pl')}${seg([['two', 'Side by side'], ['one', 'Single']], U.picMode, 'picMode', 'Compare')}${seg([[1, '1x'], [2, '2x'], [4, '4x'], [8, '8x']].map(([v, t]) => [String(v), t]), [1, 2, 4, 8].includes(U.zoom) ? String(U.zoom) : '', 'zoom', 'Zoom')}</div>
    <div class="bar"><b>${esc(curPlace[1])}</b><span class="muted">${esc(curPlace[2])}</span><span style="margin-left:auto" class="muted">Wheel zooms, drag pans, double-click resets</span></div>
    ${U.picsWhy ? `<div class="card sunk" style="border-color:var(--err)"><b class="errc">The pictures could not be taken</b><div style="user-select:text;margin-top:6px">${esc(U.picsWhy)}</div>${U.picsFail ? `<div class="muted" style="user-select:text">${esc(U.picsFail.place)}: ${esc(U.picsFail.why)}</div>` : ''}<div class="bar" style="margin:8px 0 0">${btn('Copy', { k: 'ghost', cls: 'sm', icon: 'copy', act: 'picsCopy', arg: '' })}${U.picsFail ? btn(U.picsLogOpen ? 'Hide log' : 'View log', { k: 'ghost', cls: 'sm', act: 'picsLog', arg: '' }) + btn('Export log', { k: 'ghost', cls: 'sm', icon: 'dl', act: 'picsExport', arg: '' }) : ''}</div>${U.picsFail && U.picsLogOpen ? `<pre class="logbox" style="user-select:text;margin:8px 0 0;max-height:160px;overflow:auto">${esc(U.picsFail.log)}</pre>` : ''}</div>` : ''}
    ${jpix ? (() => { const n = allPlaces.length, done = Math.floor(jpix.p * n), at = Math.min(n, done + 1); return `<div class="card sunk"><div style="display:flex;gap:12px;align-items:center;margin-bottom:8px">${ic('refresh', 18, 'spin accc')}<b>${done < 1 ? 'The game is taking pictures' : `Taking pictures: ${esc(allPlaces[at - 1][1])} (${at} of ${n})`}</b></div><div class="muted" style="margin-bottom:6px">The game starts and takes pictures of each location</div>${done < 1 ? '<div class="pbar indet"><i></i></div>' : jbar({...jpix, p: done / n}, '')}</div>`; })() : (U.picMode === 'one' ? `<div class="pics fit one">${pic(B, 'B')}</div>` : `<div class="pics fit">${pic(A, 'A')}${pic(B, 'B')}</div>`)}`;
  /* log */
  const log = testLog(p), nw = log.filter(l => l.k === 'warn').length, ne = log.filter(l => l.k === 'err').length;
  const shown = log.filter(l => (U.logF === 'all' || l.k === U.logF) && (!U.logQ || (l.t + l.d).toLowerCase().includes(U.logQ.toLowerCase())));
  const logH = `<div class="sec">${sech('Log', `${nw ? tag(plural(nw, 'warning'), 'warn', 'warn') : ''}${ne ? tag(plural(ne, 'error'), 'err', 'err') : ''}${!nw && !ne ? tag('Clean', 'ok', 'ok') : ''}`)}
    <div class="bar"><select id="logRun" class="inp" data-in="logRun" data-val="${U.logRun}" data-k="logRun" aria-label="Run" style="height:34px">${testRuns().map((r, i) => `<option value="${i}"${String(i) === String(U.logRun) ? ' selected' : ''}>${r}</option>`).join('')}</select></div>
    <div class="bar">${fbar('log', { ph: 'Search the log', label: 'Search the log', chips: [['all', 'All'], ['warn', 'Warnings'], ['err', 'Errors']], count: [shown.length, log.length], noun: 'line' })}<span style="margin-left:auto"></span>${btn(U.logBig ? 'Shrink log' : 'Expand log', { k: 'sec', cls: 'sm', icon: U.logBig ? 'down' : 'up', act: 'logBig', arg: '' })}${btn('Export log', { k: 'sec', cls: 'sm', icon: 'dl', act: 'logExport', arg: '' })}</div><div class="logbox${U.logBig ? ' big' : ''}" tabindex="0" role="log" aria-label="Full log">${shown.map(l => logText(l)).join('') || '<div class="logl muted">Nothing matches.</div>'}</div></div>`;
  return { bench, stab, pics, log: logH, tiles, benchRun, benchSettings, bc, A, B, pic, msel, curPlace, allPlaces, jpix, jb, noMod, noModWhy, last, prev };
}
/* The log shows one run: this one, or an older one picked here (the last 10 runs, or 30 days, whichever is more, are kept). */
function testRuns() { return ['Today 14:02 · Extended · this run · 14 min', 'Yesterday 21:30 · Rapid · Passed · 2 min', 'Yesterday 21:10 · Extended · Passed · 14 min', '5 Dec 09:12 · Extended · Crashed · 4 min', '2 Dec 18:40 · Extended · Cancelled · 35 s']; }
function testLog(p) {
  const L = []; const lastS = p.stab[p.stab.length - 1];
  const has = id => p.mods.some(m => m.id === id && m.on);
  /* Each line carries the time it was written, as local time of day (the run began at 14:02:00), oldest first. */
  L.push({ k: 'info', tm: '14:02:00', t: 'Extended stability test started', d: '' });
  L.push({ k: 'info', tm: '14:02:10', t: 'Goodsprings · loaded in 1.8 s · 0 hitches · ok', d: '' });
  L.push({ k: 'info', tm: '14:02:22', t: 'Primm · loaded in 2.2 s · 0 hitches · ok', d: '' });
  if (has('wfo')) L.push({ k: 'warn', tm: '14:03:12', t: 'Primm: Missing texture in WFO.esp', d: 'A shrub near Primm uses a texture the mod does not ship. It draws grey; nothing breaks.' });
  L.push({ k: 'warn', tm: '14:04:30', t: 'Freeside · loaded in 2.1 s · 2 hitches · ok', d: '' });
  if (has('nmc')) L.push({ k: 'warn', tm: '14:04:31', t: 'Freeside: Slow location load (2.1 s)', d: 'Large textures from NMC’s Texture Pack. Expected with 2K textures.' });
  if (has('fco')) L.push({ k: 'warn', tm: '14:05:05', t: 'Novac: Face tint mismatch for two characters', d: 'Fallout Character Overhaul changes faces that another plugin also edits.' });
  if (lastS && !lastS.ok) L.push({ k: 'err', tm: '14:06:20', t: `Crash in ${lastS.where || 'Freeside'}`, d: `Last place: ${lastS.where || 'Freeside'}. Last action: loading the location. Crash log: crash/run.log. Last plugin to touch the place: ${visPlugins(p).filter(x => x.on).slice(-1)[0]?.f || 'FalloutNV.esm'}. Try the stability test again after disabling recent mods.` });
  L.push({ k: 'info', tm: '14:09:00', t: 'Stability test finished', d: lastS && lastS.ok ? 'Passed' : 'See the error above' });
  return L;
}
/* The full log is plain text: every line with its time, its level and its detail under it, selected and copied like any text (Ctrl+A or Cmd+A inside the log selects all of it). */
const logText = l => `<div class="logt ${l.k}"><span class="tm">${l.tm}</span><span class="lv">${l.k === 'err' ? 'error' : l.k === 'warn' ? 'warning' : ''}</span><span class="tx">${esc(l.t)}</span>${l.d ? `<div class="logd">${esc(l.d)}</div>` : ''}</div>`;
const logLine = (l, full) => { const k = l.k + l.tm; const o = U.logOpen[k]; return `<div><button type="button" class="logl" aria-expanded="${!!o}" data-act="logOpen" data-arg="${k}" data-k="log:${k}${full ? 'f' : ''}">${ic(l.k === 'err' ? 'err' : l.k === 'warn' ? 'warn' : 'info', 16, l.k === 'err' ? 'errc' : l.k === 'warn' ? 'warnc' : 'muted')}<span class="tm">${l.tm}</span><span>${esc(l.t)}</span></button>${o ? `<div class="logd">${esc(l.d)}</div>` : ''}</div>`; };

/* ---------- Load order ---------- */
PAGES.load = () => {
  const p = P(), prev = U.sortPrev && U.sortPrev.pid === p.id ? U.sortPrev : null;
  const vis = visPlugins(p), act = allActiveFiles(p), mm = missingMasters(p), ooo = outOfOrder(p);
  const status = `${plural(BASE.length + (ttwActive(p) ? ttwFiles(p).length : 0) + vis.length, 'plugin')} · ${act.length} enabled · ${prev ? `preview, ${plural(prev.moves.length, 'move')}` : mm.length ? `<span class="errc">${plural(mm.length, 'missing master')}</span>` : ooo ? `<span class="warnc">${ooo} out of order</span>` : '<span class="okc">sorted</span>'}${stableNow(p) ? '' : ' · <span class="warnc">untested change</span>'}`;
  const q = U.lq, filt = U.lfilt;
  const order = prev ? prev.sorted.map(f => p.plugins.find(x => x.f === f)) : vis;
  const movedSet = new Set(prev ? prev.moves.map(m => m[0]) : []);
  const oooSet = new Set(sortMoves(p).moves.map(m => m[0]));
  const D = U.drag;
  let n = BASE.length + (ttwActive(p) ? ttwFiles(p).length : 0);
  const rowsH = order.map((x, i) => {
    const num = ++n, inf = pinfo(x.f), modName = inf.mod ? CAT[inf.mod].name : '';
    if (q && !(x.f.toLowerCase().includes(q.toLowerCase()) || modName.toLowerCase().includes(q.toLowerCase()))) return '';
    if (filt === 'ooo' && !oooSet.has(x.f)) return ''; if (filt === 'moved' && !movedSet.has(x.f)) return '';
    const miss = mm.filter(m => m[0] === x.f);
    const mv = prev && prev.moves.find(m => m[0] === x.f);
    const drop = D && D.moved && D.kind === 'plugin' && D.id !== x.f && D.to === order.filter(y => y.f !== D.id).indexOf(x) ? '<div class="dropline"></div>' : '';
    return `${drop}<div class="mrow ${mv ? 'moved' : ''} ${D && D.id === x.f ? 'dragsrc' : ''}" data-plugin="${esc(x.f)}" data-idx="${i}"><div class="r" style="align-items:flex-start;padding-top:10px;padding-bottom:10px">
      ${prev ? '<span class="grip"></span>' : `<span class="grip" data-grip="plugin" data-id="${esc(x.f)}" title="Drag to move. Keyboard: Alt+Up or Alt+Down.">${ic('grip', 16)}</span>`}<span class="num">${num}</span>
      <div style="min-width:0;flex:1"><span class="mono" tabindex="0" style="text-align:left;${x.on ? '' : 'color:var(--muted)'}" data-move="plugin" data-id="${esc(x.f)}" data-k="plug:${esc(x.f)}">${hl(x.f, q)}</span><div class="sub">${esc(modName)}</div>
      ${miss.map(m => `<div class="errc" style="font-size:.86rem;margin-top:2px">${ic('err', 14)} Requires ${esc(m[1])}, which is disabled or missing</div>`).join('')}${inf.note ? `<div class="sub" style="margin-top:2px">${ic('info', 14)} ${esc(inf.note)}</div>` : ''}</div>
      <span class="end">${x.on ? stt('ok', 'Active') : ''}${!x.on ? `${tag('Off in Installed', '', 'off')}${inf.mod ? btn('Show', { k: 'ghost', cls: 'sm', icon: 'ext', act: 'plugShow', arg: x.f, title: 'Show the mod in Installed, where it is switched on' }) : ''}` : ''}${mv ? tag(mv[1] > 0 ? `Up ${mv[1]}` : `Down ${-mv[1]}`, 'acc', mv[1] > 0 ? 'up' : 'down') : !prev && oooSet.has(x.f) ? tag('Out of order', 'warn') : ''}${x.lock ? tag('Locked', 'info', 'lock') : ''}${prev ? '' : btn('', { k: 'ghost', cls: 'icon', icon: x.lock ? 'off' : 'lock', act: 'plugLock', arg: x.f, title: x.lock ? 'Unlock: Sort may move it' : 'Lock: Sort leaves it where it is' })}</span></div></div>`;
  }).join('') + (D && D.moved && D.kind === 'plugin' && D.to === order.length - 1 ? '<div class="dropline"></div>' : '');
  const lock = (key, title, files) => { const o = U.secs[key]; return `<div class="sec">${sech(title, `${files.length} · always enabled`, { fold: o, click: ['sec', key], plain: title })}${o ? `<div class="rows">${files.map((f, i) => `<div class="r dim"><span class="grip">${ic('lock', 14)}</span><span class="num">${(key === 'lttw' ? BASE.length : 0) + i + 1}</span><span class="mono">${f}</span></div>`).join('')}</div>` : ''}</div>`; };
  const ust = U.undo[p.id] || [];
  abar(prev ? btn('Cancel', { k: 'ghost', act: 'sortCancel', arg: '' }) + btn(prev.moves.length ? `Apply ${plural(prev.moves.length, 'move')}` : 'Nothing to move', { k: 'primary', icon: 'check', act: 'sortApply', arg: '', dis: !prev.moves.length })
    : (ust.length ? btn('Undo', { k: 'ghost', icon: 'undo', act: 'undo', arg: '', title: `Undo: ${ust[ust.length - 1].label}` }) : '') + btn('Sort…', { k: ooo ? 'primary' : 'sec', icon: 'load', act: 'sortGo', arg: '' }));
  const movesCard = prev ? `<div class="sec">${sech(prev.moves.length ? `The ${plural(prev.moves.length, 'move')}` : 'Already sorted')}<div class="rows">${prev.moves.length ? prev.moves.map(m => `<div class="r"><span class="mono">${esc(m[0])}</span><span class="end">${tag(m[1] > 0 ? `Up ${m[1]}` : `Down ${-m[1]}`, 'acc', m[1] > 0 ? 'up' : 'down')}</span></div>`).join('') : '<div class="r"><span class="nm">Every plugin is where LOOT’s sorting rules want it.</span></div>'}</div><p class="muted" style="margin:8px 4px 2px">A restore point is made first, and Undo stays after.</p></div>` : '';
  return pageWrap('load', hdr('load', 'Load order', status, stableChip(p)) + movesCard + recCard(p, 'load') +
    fbar('load', { ph: 'Search plugins', label: 'Search plugins', chips: prev ? [['all', 'All', order.length], ['moved', 'Moved', prev.moves.length]] : [['all', 'All', vis.length], ['ooo', 'Out of order', ooo]] }) +
    (ROWS_V2() ? `<p class="muted" style="margin:0 4px 12px">${BASE.length + (ttwActive(p) ? ttwFiles(p).length : 0)} game${ttwActive(p) ? ' and TTW' : ''} files load first, fixed.</p>` : lock('lbase', 'Base game', BASE) + (ttwActive(p) ? lock('lttw', 'Tale of Two Wastelands', ttwFiles(p)) : '')) +
    `<div class="sec">${sech('Your plugins', `${vis.length}`)}<div class="rows">${rowsH || `<div class="empty">${vis.length ? 'No plugins match.' : 'No plugins yet. Mods with plugins add them here.'}</div>`}</div></div>` +
    (D && D.moved && D.kind === 'plugin' ? `<div class="dghost" style="left:${gx(D.x) + 12}px;top:${gy(D.y) - 18}px">${ic('grip', 16)}<b class="mono">${esc(D.id)}</b>${tag('Moving', 'acc')}</div>` : ''));
};

/* ---------- LOD ---------- */
/* ---------- LOD types: one row per kind of LOD the build makes ---------- */
const LOD_TYPES = [['terrain', 'Terrain', 'meshes and textures', 214, 'cells'], ['objects', 'Objects', 'static far objects', 1860, 'meshes'], ['trees', 'Trees', 'billboards', 148, 'trees'], ['water', 'Water', 'sea and lakes', 42, 'tiles'], ['lights', 'Night lights', 'casino glow and windows', 36, 'lights']];
/* What each type holds after a build, or while building (j). done = items made, total = items wanted, miss = why some are missing. */
function lodTypes(p, j) {
  const b = p.far.built, on = p.mods.some(m => m.on);
  const all = LOD_TYPES.reduce((a, t) => a + t[3], 0); let before = 0;
  return LOD_TYPES.map(([k, n, sub, tot, unit]) => {
    let done = 0, state = 'none', miss = null;
    if (j) { done = Math.round(Math.max(0, Math.min(tot, j.p * all - before))); before += tot; state = done >= tot ? 'done' : done > 0 ? 'run' : 'queued'; }
    else if (b) {
      done = tot; state = 'done';
      if (k === 'trees' && on) { done = tot - 12; state = 'part'; miss = [12, 'meshes', '12 meshes have no LOD model: Flora Overhaul trees', ['Flora Overhaul: Joshua tree', 'Flora Overhaul: Mojave yucca', 'Flora Overhaul: cottonwood', 'Flora Overhaul: 9 more trees']]; }
      if (k === 'lights' && p.far.q === 'performance') { done = 0; state = 'none'; }
    }
    return { k, n, sub, tot, unit, done, state, miss, p: tot ? done / tot : 0 };
  });
}
function lodTypeRows(p, j) {
  const T = lodTypes(p, j), tot = T.reduce((a, t) => a + t.tot, 0), got = T.reduce((a, t) => a + t.done, 0);
  const rows = T.map(t => {
    const inc = t.state === 'part', ico = t.state === 'done' ? `<span class="okc" style="display:inline-flex">${ic('check', 16)}</span>` : inc ? `<span class="warnc" title="${esc(t.miss[2])}" style="display:inline-flex" data-k="lodmiss:${t.k}">${ic('warn', 16)}</span>` : t.state === 'run' ? `<span class="accc" style="display:inline-flex">${ic('refresh', 16, 'spin')}</span>` : `<span class="muted" style="display:inline-flex">${ic('clock', 16)}</span>`;
    const st = t.state === 'done' ? 'Done' : t.state === 'run' ? 'Building…' : t.state === 'queued' ? 'Queued' : inc ? `Missing ${t.miss[0]} ${t.miss[1]}` : 'Not built';
    const bar = jbar({ p: t.p, total: t.tot, segs: [['ok', t.done]] }, '', '', null, { bare: true, still: true, incomplete: inc });
    return `<div class="lodt ${inc ? 'inc' : ''}" data-lodtype="${t.k}" data-state="${t.state}"><span class="lti">${ico}</span><div class="ltn"><div class="nm">${t.n}</div><div class="sub">${t.sub}</div></div><div class="ltb">${bar}</div><span class="ltc"><b>${t.done}</b> of ${t.tot}</span><span class="lts ${inc ? 'warnc' : ''}">${st}${inc ? ` · ${btn('Show missing', { k: 'ghost', cls: 'sm', act: 'lodMissing', arg: t.k })}` : ''}</span></div>`;
  }).join('');
  return `<div class="lodsec"><div class="gh2" style="display:flex;justify-content:space-between;align-items:baseline;padding:16px 8px 6px"><b>Distant land by type</b><span class="muted lodall" style="font-variant-numeric:tabular-nums"><b>${got}</b> of ${tot} · ${Math.round(got / tot * 100)} %</span></div><div class="lodts" data-overall="${Math.round(got / tot * 100)}">${rows}</div></div>`;
}
PAGES.far = () => {
  const p = P(), st = farState(p), j = J['far:' + p.id], b = p.far.built;
  const STX = { ok: ['ok', 'Up to date', lodSrc(p) ? `Reused from ${esc(lodSrc(p))}. No rebuild needed.` : (p.mods.filter(m => m.on).length ? `Matches your ${p.mods.filter(m => m.on).length} enabled mods.` : 'Built for the base game.')], never: ['warn', 'Not built', 'Far away looks flat until you build it.'], 'stale-mods': ['warn', 'Out of date', 'Mods changed since the last build.'], 'stale-q': ['warn', 'Out of date', 'Quality changed since the last build.'], building: ['run', 'Building', ''] };
  const sx = STX[st];
  const stages = ['Reading your mods', 'Terrain', 'Objects', 'Trees', 'Packing'];
  const right = j ? `<div style="font-size:1.25rem;font-weight:700;margin-bottom:6px">${stt('run', `Building distant land`)}</div>${jbar(j, `Step ${Math.min(5, Math.floor(j.p * 5) + 1)} of 5 · ${stages[Math.min(4, Math.floor(j.p * 5))]}`)}`
    : `<div style="font-size:1.25rem;font-weight:700;margin-bottom:4px">${stt(sx[0], sx[1])}</div><div class="muted" style="margin-bottom:10px">${sx[2]}</div><div class="bar" style="margin:0">${b ? tag(`Built ${ago(b.t)}`, '', 'clock') + tag(`${b.size} GB`, '', 'box') + tag(QUAL[b.q] ? QUAL[b.q][0] : 'Custom') : ''}</div>${b ? `<div style="margin-top:10px">${btn('Manage in Installed', { k: 'ghost', cls: 'sm manage', icon: 'mods', act: 'lodManage', arg: '' })}</div>` : ''}`;
  const q = p.far.q;
  const det = U.secs.details;
  const rbtn = (j ? btn('Cancel…', { k: 'sec', act: 'farCancel', arg: '' }) : btn(st === 'never' ? 'Build LOD' : 'Rebuild', { k: st === 'ok' ? 'sec' : 'primary', icon: st === 'never' ? 'play' : 'refresh', act: 'farBuild', arg: '' }));
  const rightB = j ? right : right.replace(/<\/div>\s*$/, `<span style="margin-left:auto">${rbtn}</span></div>`);
  return pageWrap('far', hdr('lod', `LOD <span title="Render distance" style="display:inline-flex;vertical-align:2px">${ic('info', 16, 'muted')}</span>`, stt(j ? 'run' : sx[0], j ? 'Building' : sx[1])) +
    `<div class="card farhero"><div>${farHero(p, st)}</div><div>${rightB}</div></div>
    ${lodTypeRows(p, j)}
    ${lodLeftOut(p).length ? `<div class="card" style="margin:8px 0"><div style="font-weight:600">${stt('warn', plural(lodLeftOut(p).length, 'plugin') + (lodLeftOut(p).length === 1 ? ' needs a master that isn\'t installed' : ' need masters that aren\'t installed'))}. The LOD is built without them.</div>${lodLeftOut(p).map(l => `<div class="muted">Left out of the LOD: ${esc(l[0])} (needs ${esc(l[1])}, which is not installed)</div>`).join('')}<div style="margin-top:8px">${btn('Load order', { k: 'ghost', cls: 'sm', act: 'nav', arg: 'load' })} ${btn('Collections', { k: 'ghost', cls: 'sm', act: 'nav', arg: 'colls' })}</div></div>` : ''}
    <div class="sec">${sech('Quality')}<div class="bar" style="margin:0 4px 6px">${seg(Object.entries(QUAL).map(([k, v]) => [k, v[0]]), p.far.fine ? '' : q, 'farQ', 'LOD quality')}<span class="muted">${b ? `Last build: ${b.size} GB · ` : ''}With these settings: about ${farSize(p).toFixed(1)} GB · about ${QUAL[q][2]} min${b ? '' : ' · first estimate'}</span>${p.far.fine ? tag('Custom', 'info') : ''}<span style="margin-left:auto">${btn('Fine-tune', { k: 'ghost', cls: 'sm', act: 'nav', arg: 'farset' })}</span></div><p class="muted" style="margin:4px 6px 4px">${p.far.fine ? 'Your own values from Fine-tune.' : QUAL[q][3]}</p></div>
    <div class="sec">${sech('Details', '', { fold: det, click: ['sec', 'details'], plain: 'Details' })}${det ? `<dl class="kv" style="padding:4px 8px 8px"><dt>Profile</dt><dd>${esc(p.name)} · each profile keeps its own LOD</dd><dt>Built</dt><dd>${b ? `${fdate(b.t)} ${ftime(b.t)}` : 'Never'}</dd><dt>Size</dt><dd>${b ? b.size + ' GB' : '–'}</dd><dt>Worlds</dt><dd>Mojave Wasteland and the DLC worlds${ttwActive(p) ? ', plus the Capital Wasteland' : ''}</dd><dt>Mods in it</dt><dd>${b ? `${plural(b.n, 'mod')} ${btn('Manage in Installed', { k: 'ghost', cls: 'sm manage', icon: 'mods', act: 'lodManage', arg: '' })}` : '–'}</dd>${b && b.key ? `<dt>Built from</dt><dd>${plural(b.np, 'plugin')}</dd><dt></dt><dd>${QUAL[b.q] ? QUAL[b.q][0] : 'Custom'} quality</dd><dt></dt><dd>${b.fine ? 'Custom settings' : 'Default settings'}</dd><dt></dt><dd>lodwright ${esc(b.gen)}</dd>` : ''}</dl>` : ''}</div>`);
};
PAGES.farset = () => {
  const p = P(), f = p.far.fine || { tex: { performance: 256, balanced: 512, high: 1024 }[p.far.q], dist: { performance: 2, balanced: 3, high: 5 }[p.far.q], trees: { performance: 'sparse', balanced: 'normal', high: 'dense' }[p.far.q], plants: p.far.q === 'high' };
  abar(btn('Undo restore', { k: 'ghost', icon: 'undo', act: 'fineUndo', arg: '', dis: !p.far.rp, title: 'Puts the settings back that the last Restore defaults changed.' }) + btn('Restore defaults', { k: 'ghost', icon: 'undo', act: 'fineReset', arg: '', dis: !lodRestorable(p).length }) + btn('Done', { k: 'primary', act: 'nav', arg: 'far' }));
  const row = (label, help, ctl) => `<div class="r${swRow(ctl)}" style="min-height:64px"><div style="flex:1"><div class="nm">${label}</div><div class="sub">${help}</div></div><span class="end">${ctl}</span></div>`;
  return pageWrap('farset', hdr('sliders', 'LOD settings', `${qLabel(p)} · used by the next build`) +
    `<div class="sec">${sech('Fine-tune')}<div class="rows">
    ${row('Texture size', 'Bigger looks sharper and uses more video memory.', seg([['256', '256'], ['512', '512'], ['1024', '1024']], String(f.tex), 'fine', 'Texture size').replace(/data-arg="(\d+)"/g, 'data-arg="tex:$1"'))}
    ${row('Distance', `How far LOD reaches · ${['', 'Near', 'Short', 'Normal', 'Far', 'Very far'][f.dist]}`, `<input type="range" class="rng" min="1" max="5" step="1" value="${f.dist}" data-val="${f.dist}" data-in="fineDist" data-k="fineDist" aria-label="Distance">`)}
    ${row('Tree density', 'Trees and big shrubs in the distance.', seg([['sparse', 'Sparse'], ['normal', 'Normal'], ['dense', 'Dense']], f.trees, 'fine', 'Tree density').replace(/data-arg="(sparse|normal|dense)"/g, 'data-arg="trees:$1"'))}
    ${row('Far desert plants', 'Small desert plants in the distance. Costs some frames.', sw(f.plants, 'fine', 'plants:' + (!f.plants), 'Far desert plants'))}
    </div></div>` + lodAdvancedHTML(p));
};

/* ---------- TTW flow ---------- */
const TTW_STEPS = ['Fallout 3', 'TTW file', 'Install', 'Done'];
PAGES.ttw = () => {
  const F = U.ttwFlow || (U.ttwFlow = { step: 0 }); const s = F.step;
  const fo3 = S.g.fo3Path && !S.g.scen.fo3, j = J.ttw;
  const subs = [fo3 ? 'Found' : 'Not found', 'Found', j ? `${Math.round(j.p * 100)} %` : s > 2 ? 'Done' : 'Waiting', s === 3 ? (S.g.ttwUpdate ? 'Update available' : 'Up to date') : 'Waiting'];
  const stepper = `<div class="stp" aria-label="Steps">${TTW_STEPS.map((t, i) => `${i ? `<span class="ln ${i <= s ? 'on' : ''}"></span>` : ''}<div class="s ${i < s ? 'done' : i === s ? 'cur' : ''} ${i === 0 && !fo3 && s === 0 ? 'bad' : ''}" ${i === s ? 'aria-current="step"' : ''}><span class="n">${i < s ? ic('check', 16) : i + 1}</span><span class="lb"><b>${t}</b><span>${subs[i]}</span></span></div>`).join('')}</div>`;
  let body = '';
  if (s === 0) body = `<div class="rows">${wrow('Fallout 3', fo3 ? pth(S.g.fo3Path) : pth('No Fallout 3 folder found'), wstat(J['find:fo3'] ? stt('run', 'Looking…') : fo3 ? stt('ok', 'Found') : stt('fail', 'Not found')) + btn('Browse…', { k: 'ghost', icon: 'folder', act: 'pickFolder', arg: 'fo3' }) + btn('Find', { k: 'ghost', icon: 'search', act: 'findFolder', arg: 'fo3', busy: !!J['find:fo3'] }))}</div>${fo3 ? '' : '<p class="muted" style="margin:10px 4px">TTW requires Fallout 3 GOTY installed. Steam and GOG copies both work.</p>'}`;
  if (s === 1) body = `<div class="rows">${ttwFileRow()}</div>${ttwFileOk() ? '' : '<p class="muted" style="margin:10px 4px">Download the TTW installer file, then Browse to it or let Find look in your Downloads.</p>'}<div class="cca" style="justify-content:flex-start">${btn('Get the file', { k: 'ghost', icon: 'link', act: 'openLink', arg: 'ttwsite' })}</div>`;
  if (s === 2) {
    const low = !ttwRoom(S.g.storeFree);
    body = j ? `<div class="card sunk"><div style="display:flex;gap:12px;align-items:center;margin-bottom:8px">${ic('refresh', 18, 'spin accc')}<b>${['Checking the Fallout 3 files', 'Converting sound', 'Building archives', 'Patching plugins', 'Installing TTW'][Math.min(4, Math.floor(j.p * 5))]}</b></div>${jbar(j, `Step ${Math.min(5, Math.floor(j.p * 5) + 1)} of 5`)}</div>`
      : `<div class="rows"><div class="r"><span class="nm">Space needed</span><span class="end">${low ? stt('fail', `25 GB, only ${S.g.storeFree} GB free`) : stt('ok', `25 GB of ${S.g.storeFree} GB free`)}</span></div><div class="r"><span class="nm">Takes about</span><span class="end">22 min</span></div><div class="r"><span class="nm">Lands in</span><span class="end">Installed, pinned at the top</span></div></div>${low ? `<div class="banner err" style="margin-top:12px"><span class="bi">${ic('err', 22)}</span><div><div class="bt">Not enough space</div><div class="bs">Free some space or move the Toolbox storage.</div></div><div class="ba">${btn('Free up space…', { k: 'sec', act: 'openLink', arg: 'browse:cache' })}${btn('Change storage', { k: 'sec', act: 'pickFolder', arg: 'store' })}</div></div>` : ''}`;
  }
  if (s === 3) body = `<div class="banner ok"><span class="bi">${ic('ok', 22)}</span><div><div class="bt">Tale of Two Wastelands ${S.g.ttwVer} is in your mods</div><div class="bs">Enable or disable it per profile in Installed.</div></div></div>`;
  const next = s === 0 ? btn('Next: TTW file', { k: 'primary', act: 'ttwNext', arg: '', dis: !fo3 }) : s === 1 ? btn('Next: Install', { k: 'primary', act: 'ttwNext', arg: '', dis: !ttwFileOk() }) : s === 2 ? (j ? '' : btn('Install', { k: 'primary', icon: 'dl', act: 'ttwInstall', arg: '', dis: !ttwRoom(S.g.storeFree) })) : btn('Done', { k: 'primary', act: 'ttwClose', arg: '' });
  abar((j ? btn('Cancel', { k: 'ghost', act: 'cancelJob', arg: 'ttw' }) : btn('Close', { k: 'ghost', icon: 'x', act: 'ttwClose', arg: '' }) + (s > 0 && s < 3 ? btn('Back', { k: 'ghost', act: 'ttwBack', arg: '' }) : '')) + next);
  return pageWrap('ttw', hdr('ttw', 'Install Tale of Two Wastelands', `Step ${s + 1} of 4`) + stepper + body);
};

/* ---------- System ---------- */
const vcmp = (a, b) => { const x = a.split('.').map(v => parseInt(v, 10) || 0), y = b.split('.').map(v => parseInt(v, 10) || 0); for (let i = 0; i < 3; i++) if (x[i] !== y[i]) return x[i] - y[i]; return 0; };
/* the Toolbox and the engine are the two things a player updates */
const engUpd = () => !isDev() && vcmp(engNw(), S.g.engine) > 0;
/* Stable offers the engines the Toolbox has tested (engines.toml); Rolling the newest, dev builds included */
const engNw = () => S.g.engChan === 'rolling' ? '0.26.0-dev' : '0.25.0';
const ENG_DEV = ['0.26.0-dev', '1 Dec', [['feat', 'A dev build: the newest engine, not yet tested with this Toolbox'], ['fix', 'Fixes that are still being checked']]];
const parts = () => PARTS.map(c => c.id === 'engine' ? { ...c, cur: S.g.engine, nw: engNw(), v: S.g.engChan === 'rolling' ? [ENG_DEV, ...c.v] : c.v } : S.g.tbVer === TB().nw ? { ...c, cur: c.nw } : c);
const updLine = () => { const l = [updAvail() ? `Raul's Toolbox ${TB().nw}` : '', engUpd() ? `engine ${engNw()}` : ''].filter(Boolean); return `${l.join(' and ')} ${l.length > 1 ? 'are' : 'is'} ready`; };
PAGES.system = () => {
  const chk = J.check, up = J.update, ml = J.ml, avail = updAvail();
  const checked = chk ? '' : S.g.lastCheck ? `<span class="muted" style="margin-left:8px">Checked ${ago(S.g.lastCheck)}</span>` : '';
  const status = (chk ? stt('run', 'Checking for updates…') : up ? stt('run', 'Updating') : U.updErr ? stt('warn', 'The update check could not finish') : isDev() ? stt('info', 'Development build') : avail ? stt('info', 'Update available') : stt('ok', 'Up to date')) + checked;
  let top = '';
  if (chk) top = `<div class="banner acc"><span class="bi">${ic('refresh', 22, 'spin')}</span><div style="flex:1"><div class="bt">Checking for updates…</div><div style="margin-top:8px">${pbar(0, 'ind')}</div></div></div>`;
  else if (up) top = `<div class="banner acc"><span class="bi">${ic('refresh', 22, 'spin')}</span><div style="flex:1"><div class="bt">Updating to ${TB().nw}</div><div style="margin-top:8px">${jbar(up, `Step ${Math.min(3, Math.floor(up.p * 4)) + 1} of 4 · ${['Downloading', 'Checking the download', 'Installing the parts', 'Restarting Raul’s Toolbox'][Math.min(3, Math.floor(up.p * 4))]}`)}</div></div></div>`;
  else if (U.updErr) top = `<div class="banner err" role="alert"><span class="bi">${ic('err', 22)}</span><div><div class="bt">The download stopped</div><div class="bs">The server didn't answer. Your current version is untouched.</div></div><div class="ba">${cdBtn('update')}</div></div>`;
  if (J.engup) top += `<div class="banner acc"><span class="bi">${ic('refresh', 22, 'spin')}</span><div style="flex:1"><div class="bt">Updating the engine to ${engNw()}</div><div class="bs">The game keeps running on ${S.g.engine} until the next start.</div><div style="margin-top:8px">${jbar(J.engup, `Step ${Math.min(3, Math.floor(J.engup.p * 4)) + 1} of 4 · ${['Downloading', 'Checking the download', `Installing next to ${S.g.engine}`, 'Checking that it starts'][Math.min(3, Math.floor(J.engup.p * 4))]}`)}</div></div></div>`;
  else if (U.engErr) top += `<div class="banner err" role="alert"><span class="bi">${ic('err', 22)}</span><div><div class="bt">The engine update stopped</div><div class="bs">${S.g.engine} is still in use and untouched.</div></div><div class="ba">${btn('Try again', { k: 'primary', act: 'engUpdate', arg: '' })}</div></div>`;
  if (!top && !PROP() && (avail || engUpd())) top = `<div class="banner info"><span class="bi">${ic('dl', 22)}</span><div><div class="bt">Update available</div><div class="bs">${updLine()}</div></div></div>`;
  if (isDev() && !chk && !up && !J.engup) top += `<div class="banner info"><span class="bi">${ic('info', 22)}</span><div><div class="bt">Updates come from elsewhere</div><div class="bs">${DEV_WHY}</div></div></div>`;
  if (U.justUpdated && !chk && !up && !U.updErr) top += `<div class="banner ok"><span class="bi">${ic('ok', 22)}</span><div><div class="bt">Updated to ${TB().nw}</div><div class="bs">The change list is under Raul's Toolbox below. ${TB().cur} is kept, so you can go back.</div></div></div>`;
  abar(chk ? '' : up ? btn('Cancel', { k: 'ghost', act: 'cancelJob', arg: 'update' }) : btn('Check again', { k: 'sec', icon: 'refresh', act: 'checkUpdates', arg: '' }) + btn('Technical info', { k: 'ghost', act: 'sysTech', arg: '' }) + (avail || engUpd() ? btn(U.updErr || U.engErr ? 'Try again' : 'Update all', { k: 'primary', icon: 'dl', act: 'updateAll', arg: '', dis: !!J.engup, title: updLine() }) : ''));
  const vlist = c => c.v.map(v => `<div style="display:flex;gap:10px;align-items:center;margin:8px 0 4px"><b class="mono">${v[0]}</b><span class="muted">${v[1]}</span>${vcmp(v[0], c.cur) > 0 ? tag(c.id === 'engine' ? 'In the engine update' : 'With the update', 'info') : v[0] === c.cur ? tag('Installed', 'ok') : ''}</div>${v[2].map(l => `<div style="display:flex;gap:8px;align-items:center;padding:3px 0">${l[0] === 'feat' ? tag('Feature', 'acc') : tag('Fix')}<span>${l[1]}</span></div>`).join('')}`).join('');
  const rowsH = parts().filter(c => c.id === 'toolbox' || c.id === 'engine').map(c => {
    const eng = c.id === 'engine', cur = eng ? S.g.engine : c.cur, upd = !isDev() && vcmp(c.nw, cur) > 0, o = U.vopen === c.id;
    const act = eng ? (upd && !J.engup ? (c.nw.includes('-dev') ? tag('Dev build', 'warn') : '') + btn('Update', { k: 'sec', cls: 'sm', icon: 'dl', act: 'engUpdate', arg: '', title: `Update to ${c.nw}` }) : '') + (S.g.engPrev && !J.engup ? btn(`Go back to ${S.g.engPrev}…`, { k: 'ghost', cls: 'sm', icon: 'undo', act: 'engBack', arg: '' }) : '')
      : (upd && !up ? btn('Update', { k: 'sec', cls: 'sm', icon: 'dl', act: 'update', arg: '', title: `Update to ${c.nw}` }) : '') + (S.g.tbPrev && !up ? btn(`Go back to ${S.g.tbPrev}…`, { k: 'ghost', cls: 'sm', icon: 'undo', act: 'tbBack', arg: '' }) : '');
    return `<div class="mrow ${o ? 'open' : ''}">${listRow({ icon: ic(c.icon, 20), name: c.n, sub: esc(c.role), cols: [upd ? `<span class="ver">${stt('dl', `Update available · ${cur} → ${c.nw}`)}</span>` : `<span class="ver">${stt('ok', `Up to date · ${eng ? engShown(cur) : isDev() ? tbShown(tbNow()) : cur}`)}</span>`], cw: '300px', aw: '200px', action: act, chevron: true, open: o, cls: 'click', attrs: `role="button" tabindex="0" aria-expanded="${o}" data-act="vopen" data-arg="${c.id}" data-k="vopen:${c.id}"` })}
    ${o ? `<div class="mdet" style="display:block;padding-left:48px">${eng ? '' : '<div class="muted" style="margin:4px 0">What’s new</div>'}${vlist(c)}</div>` : ''}</div>`;
  }).join('');
  return pageWrap('system', hdr('versions', 'System', status) + top + `<div class="sec">${sech('Toolbox and engine')}<div class="rows">${rowsH}</div></div>`);
};

/* ---------- Doctor ---------- */
const DOC = [['Game and storage', ['game', 'gamefiles', 'store']], ['Engine and Toolbox', ['engine', 'tb']], ['Mods and plugins', ['masters', 'sorted', 'count', 'ext']], ['This profile', ['far', 'stab', 'ttw']]];
function docItems(p) {
  const C = Object.fromEntries(checks(p).map(c => [c.id, c])), mm = missingMasters(p), ooo = outOfOrder(p), n = allActiveFiles(p).length;
  return {
    game: { ...C.game, n: 'Game folder' }, gamefiles: gameOk() ? { n: 'Game files', st: 'ok', t: 'Intact' } : { n: 'Game files', st: 'wait', t: 'Requires the game folder' }, store: { ...C.store, t: C.store.st === 'ok' ? `${S.g.storeFree} GB free` : C.store.t },
    engine: { ...C.engine, t: C.engine.st === 'ok' ? `${S.g.engine} · OK` : C.engine.t }, tb: updAvail() ? { n: "Raul's Toolbox", st: 'info', t: 'Update available', fix: ['Open System', 'nav', 'system'] } : { n: "Raul's Toolbox", st: 'ok', t: `${TB().nw} · newest` },
    masters: mm.length ? { n: 'Masters', st: 'fail', t: `${mm[0][0]} requires ${mm[0][1]}`, fix: ['Show load order', 'nav', 'load'] } : { n: 'Masters', st: 'ok', t: 'All present' },
    sorted: ooo ? { n: 'Load order', st: 'warn', t: `${ooo} out of order`, fix: ['Sort…', 'sortGo', ''] } : { n: 'Load order', st: 'ok', t: 'Sorted' },
    count: { n: 'Plugin count', st: n > 230 ? 'warn' : 'ok', t: `${n} of 255` }, ext: { n: 'Script extenders', st: 'ok', t: 'Built into the engine' },
    far: { ...C.far, n: 'LOD' }, stab: { ...C.stab, n: 'This version' }, ttw: { ...C.ttw }
  };
}
PAGES.doctor = () => {
  const p = P(), d = U.doc, it = docItems(p), keys = DOC.flatMap(g => g[1]);
  const ran = S.g.docRun; const j = J.doctor;
  const vals = keys.map(k => it[k]), f = vals.filter(v => v.st === 'fail').length, w = vals.filter(v => v.st === 'warn').length;
  const status = j ? stt('run', `Checking ${Math.min(keys.length, Math.floor(j.p * keys.length) + 1)} of ${keys.length}`) : !ran ? '<span class="muted">Not run yet</span>' : f ? stt('fail', `${plural(f, 'problem')}`) + (w ? ' ' + stt('warn', plural(w, 'warning')) : '') : w ? stt('warn', plural(w, 'warning')) : stt('ok', 'All good');
  let idx = 0;
  const groups = DOC.map(([title, ks], gi) => `<div class="sec">${sech(title, `${ks.length}`, { fold: U.secs['doc' + gi] !== false, click: ['docFold', gi], plain: title })}<div class="rows" ${U.secs['doc' + gi] === false ? 'hidden' : ''}>${ks.map(k => {
    const i = idx++, v = it[k]; const done = ran && (!j || i < Math.floor(j.p * keys.length)); const cur = j && i === Math.floor(j.p * keys.length);
    const s = cur ? stt('run', 'Checking…') : !done ? stt('wait', 'Not checked') : stt(v.st, v.t);
    return listRow({ name: esc(v.n), cols: [s], cw: '240px', action: done && v.fix && v.st !== 'ok' ? btn(v.fix[0], { k: v.st === 'fail' ? 'primary' : 'sec', cls: 'sm', act: v.fix[1], arg: v.fix[2] }) : '', cls: 'doc' });
  }).join('')}</div></div>`).join('');
  abar(j ? btn('Cancel', { k: 'ghost', act: 'cancelJob', arg: 'doctor' }) : btn(ran ? 'Run all checks again' : 'Run all checks', { k: 'primary', icon: 'refresh', act: 'docRun', arg: '' }));
  return pageWrap('doctor', hdr('doctor', 'Doctor', status + (ran && !j ? `<span class="muted" style="margin-left:8px">Ran ${ago(ran)} · ${esc(p.name)}</span>` : '')) + groups);
};

/* ---------- Settings ---------- */
PAGES.settings = () => {
  const p = P(), gp = S.g, o = U.secs;
  const row = (label, help, ctl) => `<div class="r${swRow(ctl)}" style="min-height:60px;flex-wrap:wrap"><div style="flex:1;min-width:200px"><div class="nm">${label}</div>${help ? `<div class="sub">${help}</div>` : ''}</div><span class="end">${ctl}</span></div>`;
  const pathRow = (label, help, path, ok, kind, okText) => locRow(label, path, J['find:' + kind] ? stt('run', 'Looking…') : ok === true ? stt('ok', okText || 'Found') : ok === 'warn' ? stt('warn', okText) : stt('fail', okText || 'Not found'), btn('', { k: 'ghost', cls: 'icon', icon: 'folder', act: 'pickFolder', arg: kind, title: 'Browse…' }) + (kind !== 'store' ? btn('', { k: 'ghost', cls: 'icon', icon: 'search', act: 'findFolder', arg: kind, busy: !!J['find:' + kind], title: 'Find' }) : ''), help);
  const sec = (key, title, body, extra = '') => `<div class="sec">${sech(title, extra, { fold: o[key] !== false, click: ['secS', key], plain: title })}${o[key] !== false ? `<div class="rows">${body}</div>` : ''}</div>`;
  if (o.s_game === undefined) Object.assign(o, { s_game: true, s_store: true, s_look: true, s_upd: true, adv: true });
  const ttwRow = locRow('Tale of Two Wastelands', gp.ttwInstalled && gp.storePath ? `${gp.storePath}\\instance\\ttw` : '', gp.ttwInstalled ? stt('ok', 'Installed') : stt('warn', 'Not installed'), btn('', { k: 'ghost', cls: 'icon', icon: gp.ttwInstalled ? 'mods' : 'plus', act: gp.ttwInstalled ? 'nav' : 'ttwStart', arg: gp.ttwInstalled ? 'mods' : '', title: gp.ttwInstalled ? 'Show in Installed' : 'Install…' }), '', 'Not installed');
  return pageWrap('settings', hdr('settings', 'Settings', 'Changes save as you go') +
    sec('s_game', 'Game installations', pathRow('Fallout: New Vegas', 'Required', gp.gamePath, gameOk(), 'fnv', gameOk() ? 'Found' : gp.gamePath && !gp.scen.game ? 'No game here' : 'Not found') + pathRow('Fallout 3', 'For TTW', gp.fo3Path, gp.fo3Path && !gp.scen.fo3 ? true : false, 'fo3') + ttwRow) +
    sec('s_store', 'Toolbox storage', pathRow('Storage folder', 'Mods, LOD and backups live here', gp.storePath, storeLow() ? 'warn' : true, 'store', storeLow() ? `${gp.storeFree} GB free, low on space` : `${gp.storeFree} GB free`) + locRow('Download cache', `${gp.storePath}\\instance\\downloads`, '', btn('', { k: 'ghost', cls: 'icon', icon: 'ext', act: 'openLink', arg: 'browse:cache', title: 'Open folder' }), 'Downloaded archives wait here')) +
    nxSettings() +
    sec('s_look', 'Appearance', row('Reduce motion', 'Spinners pulse, bars stay still.', sw(!gp.motion, 'gset', 'motion', 'Reduce motion')) + row('High contrast', 'Black background, outlines on every block.', sw(gp.hc, 'gset', 'hc', 'High contrast')) + row('Larger text', '', sw(gp.big, 'gset', 'big', 'Larger text'))) +
    sec('s_upd', 'Updates', row('Check for updates when System opens', 'At most once every 5 minutes.', sw(gp.autoCheck, 'gset', 'autoCheck', 'Check for updates automatically')) + row('Engine channel', gp.engChan === 'rolling' ? 'Rolling: the newest engine, dev and preview builds included. Not yet tested with this Toolbox.' : 'Stable: only engines this Toolbox has tested.', seg([['stable', 'Stable'], ['rolling', 'Rolling']], gp.engChan || 'stable', 'engChan', 'Engine channel'))) +
    sec('adv', 'Advanced', extraRows() + row('Start setup again', 'Forgets every choice and profile change, then runs setup from the start.', btn('Start setup again…', { k: 'sec', cls: 'sm danger', icon: 'refresh', act: 'resetAll', arg: '' }))));
};

/* Versions tab: a version is made when the player saves; revert or pick a later one */
function versionsTab(p) {
  const vs = p.versions.slice().sort((a, b) => b.t - a.t), ls = lastStable(p), curV = p.versions.find(v => v.id === p.cur);
  const chip = st => st === 'pass' ? tag('Stable', 'ok', 'shield') : st === 'fail' ? tag('Crashed', 'err', 'err') : tag('Not tested', '', 'off');
  const rows = vs.map(v => {
    const st = vStatus(p, v), cur = v.id === p.cur, b = p.bench.filter(r => r.vid === v.id).slice(-1)[0], o = U.vexp === v.id;
    const later = curV && v.t > curV.t;
    const sn = v.snap, on = sn.mods.filter(m => m.on).length;
    const runs = p.stab.filter(r => r.vid === v.id), bens = p.bench.filter(r => r.vid === v.id);
    return `<div class="tl ${st}"><span class="tld"></span><div class="mrow ${o ? 'open' : ''} ${cur ? 'curv' : ''}"><div class="r click" role="button" tabindex="0" aria-expanded="${o}" data-act="vexp" data-arg="${v.id}" data-k="vexp:${v.id}">
      <div style="min-width:0;flex:1"><div class="nm">${esc(vName(v))}</div><div class="sub">${vLabel(v.t)} · ${esc(v.summary)}</div></div>
      <span class="end">${cur ? tag('Current', 'acc') : ''}${b ? tag(`${b.avg} fps`) : ''}${chip(st)}${cur ? '' : btn(later ? 'Use this version…' : 'Revert…', { k: 'sec', cls: 'sm', icon: later ? 'redo' : 'undo', act: 'vRevert', arg: v.id }) + btn('Delete version…', { k: 'ghost', cls: 'sm', icon: 'trash', act: 'vDelete', arg: v.id })}<span class="muted" style="min-width:72px;text-align:right" title="${esc(vShare(p, v))}">${GB(vSize(p, v))}</span></span></div>
      ${o ? `<div class="mdet" style="padding-left:16px;display:block"><dl class="kv" style="grid-template-columns:120px 1fr"><dt>Mods</dt><dd>${on} of ${sn.mods.length} enabled${sn.ttwOn ? ' · TTW' : ''}</dd><dt>Plugins</dt><dd>${sn.plugins.filter(x => x.on).length} active</dd><dt>Stability</dt><dd>${runs.length ? runs.map(r => `${r.ok ? 'Passed' : 'Crashed'} ${fdate(r.t)}`).join(' · ') : st === 'pass' ? 'Same setup passed before' : 'No test'}</dd><dt>Benchmark</dt><dd>${bens.length ? bens.map(r => `${r.avg} fps ${fdate(r.t)}`).join(' · ') : 'No run'}</dd></dl></div>` : ''}</div></div>`;
  }).join('');
  const warn = PROP() ? '' : p.pending ? `<div class="banner warn"><span class="bi">${ic('warn', 22)}</span><div><div class="bt">You have unsaved changes</div></div><div class="ba">${btn('View changes', { k: 'sec', act: 'vChanges', arg: '' })}</div></div>` : '';
  return warn + `<div class="sec">${sech('Versions', `<span class="muted">${p.versions.length} · newest first${p.pending ? ' · unsaved changes' : ''}</span>`)}<div class="rows tlist">${rows}</div></div>`;
}

/* Proposal: the log is closed under "Details" on the run's result; one line says what it holds. The log follows the run chosen in the history. */
function stabPage2() {
  const p = P(), t = testParts(p), log = testLog(p), warns = log.filter(l => l.k === 'warn'), errs = log.filter(l => l.k === 'err');
  const q = (U.logQ || '').toLowerCase(), only = !!U.logWarnOnly;
  const shown = log.filter(l => (!only || l.k !== 'info') && (!q || (l.t + l.d).toLowerCase().includes(q)));
  const first = warns[0] || errs[0];
  const chip = errs.length ? `<button type="button" class="tag err" data-act="logJump" data-arg="" data-k="logjump:">${ic('err', 14)}${plural(errs.length, 'error')}</button>` : warns.length ? `<button type="button" class="tag warn" data-act="logJump" data-arg="" data-k="logjump:">${ic('warn', 14)}${plural(warns.length, 'warning')}</button>` : tag('Clean', 'ok', 'ok');
  const sum = `<div class="card"><div style="display:flex;gap:10px;align-items:center;flex-wrap:wrap">${chip}<span>${esc((log.find(l => l.k === 'info' && /loaded/.test(l.t)) || log[0]).t)}</span></div>${first ? `<div class="logt ${first.k}" style="margin-top:8px"><span class="tm">${first.tm}</span><span class="tx">${esc(first.t)}</span>${first.d ? `<div class="logd">${esc(first.d)}</div>` : ''}</div>` : ''}`;
  U.pactItems = [{ label: 'Export log', icon: 'dl', act: 'logExport', arg: '' }, { label: U.logBig ? 'Shrink log' : 'Expand log', icon: U.logBig ? 'down' : 'up', act: 'logBig', arg: '' }];
  const more = btn('', { k: 'ghost', cls: 'icon', icon: 'more', act: 'pmenu', arg: 'lg', key: 'pmenu:lg', pop: 'menu', exp: !!(U.menu && U.menu.anchor === 'pmenu:lg'), title: 'Export or expand the log' });
  const inner = U.stabLogOpen ? `<div class="bar" style="margin:8px 0">${fbar('log', { ph: 'Search the log', label: 'Search the log' })}<label class="tgl" style="margin-left:auto"><span>Warnings only</span>${sw(only, 'logWarnOnly', '', 'Warnings only')}</label>${more}</div><div class="logbox${U.logBig ? ' big' : ''}" tabindex="0" role="log" aria-label="Full log">${shown.map(l => logText(l)).join('') || '<div class="logl muted">Nothing matches.</div>'}</div>` : '';
  return sum + `<details class="det" ${U.stabLogOpen ? 'open' : ''} style="margin:10px 0 0"><summary data-act="logToggle" data-arg="" data-k="logtoggle:">Details · the log of this run</summary>${inner}</details></div>`;
}
PAGES.stab = (o => () => PROP() ? (() => { const p = P(), t = testParts(p); return pageWrap('stab', hdr('shield', 'Stability tests', plural(p.stab.length, 'run'), stableChip(p)) + recCard(p, 'mods') + t.stab + stabPage2()); })() : o())(PAGES.stab);
{ const ob = PAGES.bench, op = PAGES.pics; PAGES.bench = () => PROP() ? benchPage2() : ob(); PAGES.pics = () => PROP() ? picsPage2() : op(); }
