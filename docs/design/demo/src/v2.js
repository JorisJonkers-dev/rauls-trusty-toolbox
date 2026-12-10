/* v2 visual language: engine line, benchmarks hero, stability hero and side panel, game settings menu */

/* Installed: engine plugins are one quiet, non-interactive line */
const engLine = () => { const o = !!U.secs.engine; return `<div class="eng" data-act="sec" data-arg="engine" data-k="eng:" role="button" tabindex="0" aria-expanded="${o}" title="Built into the engine: always on, not changeable">${ic('chip', 16)}<b>Engine</b><span>${BUILTIN.length} plugins built in</span><span style="margin-left:auto">${ic('chev', 14, o ? 'up' : '')}</span></div>${o ? `<div class="engl">${BUILTIN.map(b => tag(esc(b[0] || b.name || String(b)), '', 'lock')).join('')}</div>` : ''}`; };

/* Benchmarks: a hero number, a sparkline, small stats, and Run as an icon button */
const sparkSvg = (vals, runs) => {
  if (vals.length < 2) return '';
  const w = 240, h = 56, lo = Math.min(...vals) - 2, hi = Math.max(...vals) + 2, x = i => 4 + i * (w - 8) / (vals.length - 1), y = v => h - 6 - (v - lo) / (hi - lo) * (h - 12);
  const pts = vals.map((v, i) => `${x(i).toFixed(1)},${y(v).toFixed(1)}`).join(' ');
  const dots = runs ? `<div class="sdots">${vals.map((v, i) => `<button type="button" class="sd" style="left:${(x(i) / w * 100).toFixed(2)}%;top:${(y(v) / h * 100).toFixed(2)}%" data-tip="${fdate(runs[i].t)} · ${esc(runs[i].name || 'Benchmark')} · ${v} fps" aria-label="${fdate(runs[i].t)}, ${v} fps"></button>`).join('')}</div>` : '';
  return `<div class="spw">` + `<svg class="spark" viewBox="0 0 ${w} ${h}" preserveAspectRatio="none" aria-label="Average fps of the last ${vals.length} runs"><polygon class="area" points="${x(0)},${h} ${pts} ${x(vals.length - 1)},${h}"/><polyline class="ln" points="${pts}" vector-effect="non-scaling-stroke"/><polyline class="dot" points="${x(vals.length - 1)},${y(vals[vals.length - 1])} ${x(vals.length - 1)},${y(vals[vals.length - 1])}"/></svg>` + dots + `</div>`;
};
function benchV2() {
  const p = P(), T = testParts(p), last = T.last, prev = T.prev, bw = S.g.benchWin || 'min', bc = T.bc;
  U.pactItems = [{ head: 'Game window' }, ...[['head', 'Headless'], ['min', 'Minimized'], ['full', 'Full screen']].map(([v, t]) => ({ label: t, icon: v === bw ? 'check' : 'off', act: 'benchWin', arg: v })), { sep: 1 }, { head: 'Settings' }, ...[['same', 'Same as game'], ['custom', 'Custom']].map(([v, t]) => ({ label: t, icon: (v === 'custom') === !!bc.custom ? 'check' : 'off', act: 'benchSet', arg: v }))];
  const run = T.jb ? btn('', { k: 'ghost', cls: 'icon', icon: 'stop', act: 'cancelJob', arg: 'bench:' + p.id, title: 'Cancel the run' }) : `<span class="pacts">${btn('', { k: 'primary', cls: 'icon', icon: 'play', act: 'benchGo', arg: '', dis: T.noMod, title: 'Run the benchmark' })}${btn('', { k: 'sec', cls: 'icon', icon: 'chevd', act: 'pmenu', arg: 'bw', key: 'pmenu:bw', pop: 'menu', exp: !!(U.menu && U.menu.anchor === 'pmenu:bw'), title: 'Window and settings of the run' })}</span>`;
  const delta = last && prev ? Math.round((last.avg - prev.avg) / prev.avg * 100) : null;
  const hero = T.jb ? T.benchRun : last ? `<div class="hero"><div><span class="big">${last.avg}</span><span class="unit">fps</span> ${delta === null ? '' : `<span class="tag ${delta >= 0 ? 'ok' : 'warn'}" title="Against ${fdate(prev.t)}">${ic(delta >= 0 ? 'up' : 'down', 13)}${Math.abs(delta)} %</span>`}</div>${sparkSvg(p.bench.slice(-12).map(r => r.avg), p.bench.slice(-12))}<div class="stats"><div><b>${last.low}</b><span>1 % low</span></div><div><b>${last.ft} ms</b><span>Frame</span></div></div></div>` : '<div class="hero muted">No run yet. Press play.</div>';
  const hist = p.bench.slice(-8).reverse().map((r, i) => `<div class="hrow"><span class="muted">${fdate(r.t)}</span><span style="min-width:0">${short(benchNm(p, r), 34)}</span><b>${r.avg}</b><span class="n muted">${r.low} low</span><span>${i === 0 ? tag('Latest', 'acc') : ''}</span></div>`).join('');
  return pageWrap('bench', hdr('bolt', 'Benchmarks', `${p.bench.length}`, run) + hero + utabs('bench', [['h', 'History', p.bench.length, `<div class="card" style="padding:0">${hist}</div>`], ['s', 'Settings', 0, benchSettingsV2(p)], ['r', 'Routes', 0, `${last ? routeMaps() : ''}<div>${benchChart(p)}</div>`]]));
}
{ const ob = PAGES.bench; PAGES.bench = () => PROP() ? benchV2() : ob(); }

/* Stability: a hero status, a Rapid/Extended run button, the log in a side panel */
A.stabRun = a => { U.stabSuite = a; U.menu = null; A.stabGo('tab'); };
A.logPanel = () => { U.logPanel = !U.logPanel; render(); };
function stabV2() {
  const p = P(), nprob = stabPlaces(p).filter(x => x.issue || x.h > 1).length, T = testParts(p), js = J['stab:' + p.id], last = p.stab[p.stab.length - 1], stn = stableNow(p), log = testLog(p), warns = log.filter(l => l.k === 'warn').length, errs = log.filter(l => l.k === 'err').length;
  U.pactItems = Object.entries(STAB_SUITES).map(([k, v]) => ({ label: `${v.name} · about ${v.mins} min`, icon: k === 'ext' ? 'shield' : 'bolt', act: 'stabRun', arg: k, note: k === 'ext' ? 'Every location, then travel and reload' : 'A quick pass over key locations' }));
  const run = js ? btn('Cancel', { k: 'ghost', act: 'cancelJob', arg: 'stab:' + p.id }) : btn('Run', { k: 'primary', icon: 'play', act: 'pmenu', arg: 'sr', key: 'pmenu:sr', pop: 'menu', exp: !!(U.menu && U.menu.anchor === 'pmenu:sr'), title: 'Choose Rapid or Extended' });
  const logBtn = btn(errs || warns ? `Log · ${plural(errs + warns, errs ? 'problem' : 'warning')}` : 'Log', { k: 'ghost', icon: 'term', act: 'ptab', arg: 'stab:l', title: 'Log of this run', key: 'logpanel' });
  const hero = js ? (() => { const N = STAB_SUITES[js.suite || 'ext'].places, at = Math.min(N, Math.floor(js.p * N) + 1), h = Math.floor(js.p * 3); js.total = N; js.hitch = h; return `<div class="hero" role="status" style="display:block">${jbar(js, js.p < .9 ? `Loading location ${at} of ${N} · ${PLACES[at % PLACES.length][1]}` : 'Saving and reloading', '', [['ok', Math.max(0, Math.floor(js.p * N) - h), 'loaded', 'ok'], ['warn', h, 'hitches', 'warn'], ['x', 0, 'failed', 'err']])}</div>`; })()
    : `<div class="hero"><span class="${stn && !nprob ? 'okc' : 'warnc'}" style="display:inline-flex">${ic(stn && !nprob ? 'ok' : 'warn', 44)}</span><div><div style="font-size:1.9rem;font-weight:750;line-height:1.1">${stn ? (nprob ? 'Stable with warnings' : 'Stable') : last && !last.ok ? 'Crashed' : 'Not tested'}</div>${last ? `<div class="muted">${fdate(last.t)} · ${STAB_SUITES[last.suite || 'ext'].name} · ${last.mins} min${last.ok ? ` · ${last.hitches} hitches` : ''}${stn && nprob ? ` · ${plural(nprob, 'location')} with problems` : ''}</div>` : ''}</div></div>`;
  SIDE = U.logPanel ? `<aside class="sidep" aria-label="Log"><div class="sph">${ic('term', 16)}<span style="flex:1">Log</span>${warns ? tag(String(warns), 'warn', 'warn') : ''}${btn('', { k: 'ghost', cls: 'icon', icon: 'x', act: 'logPanel', arg: '', title: 'Close' })}</div><div class="spb"><div class="bar">${fbar('log', { ph: 'Search the log', label: 'Search the log' })}<label class="tgl"><span>Warnings</span>${sw(!!U.logWarnOnly, 'logWarnOnly', '', 'Warnings only')}</label></div><div class="logbox" role="log">${log.filter(l => (!U.logWarnOnly || l.k !== 'info') && (!U.logQ || (l.t + l.d).toLowerCase().includes(U.logQ.toLowerCase()))).map(l => logText(l)).join('')}</div></div></aside>` : '';
  return pageWrap('stab', hdr('shield', 'Stability', '', `<span class="pacts">${logBtn}${run}</span>`) + hero);
}
{ const os = PAGES.stab; PAGES.stab = () => PROP() ? stabV2() : os(); }

/* Game settings: a menu with categories on the left and dense rows on the right */
const GCATS = [['Display', 'display'], ['Graphics', 'lod'], ['Audio', 'audio'], ['Controls', 'pad'], ['Gameplay', 'game'], ['Advanced', 'sliders']];
const GPRESETS = { Low: { shadow: 1, aniso: 'Off', up: 'FSR' }, Medium: { shadow: 2, aniso: '4x', up: 'Off' }, High: { shadow: 3, aniso: '8x', up: 'Off' }, Ultra: { shadow: 5, aniso: '16x', up: 'Off' } };
const gsPreset = p => Object.keys(GPRESETS).find(n => Object.entries(GPRESETS[n]).every(([k, v]) => String(gsVal(p, GS_FIELDS.find(f => f.id === k))) === String(v))) || 'Custom';
A.gcat = a => { const was = U.gcat; U.gcat = a; if (a === 'Advanced' || was === 'Advanced') { render(); if (a !== 'Advanced') setTimeout(() => gsJump(a), 0); } else { document.querySelectorAll('.gnav button').forEach(b => b.classList.toggle('on', b.dataset.arg === a)); gsJump(a); } };
A.gsPreset = a => { if (!GPRESETS[a]) return; Object.assign(gsW(), GPRESETS[a]); gsDone(); };
A.gsStep = a => { const [id, d] = a.split(':'), f = GS_FIELDS.find(x => x.id === id), opts = id === 'res' ? gsSizes() : f.opts, v = String(gsVal(P(), f)), i = Math.max(0, opts.indexOf(v)), n = Math.min(opts.length - 1, Math.max(0, i + +d)); gsW()[id] = opts[n]; gsDone(); };

/* One shared choice control: looks like a dropdown (value and a caret), click or Enter opens the list; ‹ › at its edges
   (shown on hover and focus), Left/Right and the gamepad D-pad change the value without opening it. */
const HSEL = {};
const hsel = (key, opts, cur, set, label, dis) => {
  HSEL[key] = { opts: opts.map(o => String(o && o.t !== undefined ? o.t : o)), chips: opts.map(o => (o && o.chip) || ''), det: opts.map(o => (o && o.d) || ''), grp: opts.map(o => (o && o.g) || ''), set };
  const i = HSEL[key].opts.indexOf(String(cur)), open = U.hsel === key && !dis;
  return `<span class="hsel ${open ? 'open' : ''}" ${dis ? 'aria-disabled="true"' : `tabindex="0" role="combobox" aria-haspopup="listbox" aria-expanded="${open}" data-hsel="${esc(key)}" data-act="hselOpen" data-arg="${esc(key)}" data-k="hs:${esc(key)}"`} aria-label="${esc(label)}"><button type="button" tabindex="-1" class="ar" aria-label="Previous" data-act="hselStep" data-arg="${esc(key)}|-1" ${i <= 0 || dis ? 'disabled' : ''}>‹</button><b>${esc(String(cur))}</b><span class="car">▾</span><button type="button" tabindex="-1" class="ar" aria-label="Next" data-act="hselStep" data-arg="${esc(key)}|1" ${i >= HSEL[key].opts.length - 1 || dis ? 'disabled' : ''}>›</button>${open ? (() => { const H = HSEL[key], big = H.opts.length > 8 || H.det.some(Boolean); let lg = null; return `<ul class="hlist ${big ? 'pop' : ''}" role="listbox">${H.opts.length > 8 ? `<li class="hq" data-act="noop" data-arg="">${ic('search', 14)}<input type="search" data-hq placeholder="Search ${H.opts.length} items" aria-label="Search the list"></li>` : ''}${H.opts.map((o, n) => (H.grp[n] && H.grp[n] !== lg ? (lg = H.grp[n], `<li class="hg" role="presentation">${esc(lg)}</li>`) : '') + `<li role="option" aria-selected="${n === i}" data-act="hselSet" data-arg="${esc(key)}|${n}" data-k="hso:${esc(key)}:${n}" class="${n === i ? 'on' : ''}"><span class="hn"><span class="ht" title="${esc(o)}">${esc(o)}</span>${H.det[n] ? `<span class="hd">${esc(H.det[n])}</span>` : ''}</span>${H.chips[n] ? `<em class="hchip">${esc(H.chips[n])}</em>` : ''}${n === i ? `<span class="hck">${ic('check', 14)}</span>` : ''}</li>`).join('')}<li class="hz" role="presentation">No match</li></ul>`; })() : ''}</span>`;
};
A.hselOpen = a => { U.hsel = U.hsel === a ? null : a; U.focus = 'hs:' + a; render(); if (U.hsel) setTimeout(() => { const q = document.querySelector('.hlist .hq input'); if (q) q.focus(); }, 0); };
/* the search field of a long list filters its items in place */
document.addEventListener('input', ev => { const q = ev.target; if (!q.matches || !q.matches('input[data-hq]')) return; const t = q.value.trim().toLowerCase(), ul = q.closest('.hlist'); let any = false; ul.querySelectorAll('li[role=option]').forEach(li => { const hit = !t || li.textContent.toLowerCase().includes(t); li.hidden = !hit; any = any || hit; }); ul.querySelectorAll('li.hg').forEach(li => { li.hidden = !!t; }); ul.classList.toggle('none', !any); }, true);
A.hselStep = a => { const [k, d] = a.split('|'), h = HSEL[k]; if (!h) return; const cur = document.querySelector(`[data-hsel="${k}"] b`); const i = cur ? h.opts.indexOf(cur.textContent) : 0, n = Math.min(h.opts.length - 1, Math.max(0, i + +d)); if (n !== i) h.set(h.opts[n]); U.focus = 'hs:' + k; };
A.hselSet = a => { const [k, n] = a.split('|'), h = HSEL[k]; U.hsel = null; if (h) h.set(h.opts[+n]); U.focus = 'hs:' + k; render(); };
A.audTest = () => toast('Playing a short tone');
document.addEventListener('keydown', ev => {
  const el = ev.target.closest && ev.target.closest('.hsel[data-hsel]'); if (!el || ev.target !== el) return;
  const k = el.dataset.hsel;
  if (ev.key === 'ArrowRight' || ev.key === 'ArrowLeft') { ev.preventDefault(); A.hselStep(k + '|' + (ev.key === 'ArrowRight' ? 1 : -1)); }
  else if (ev.key === 'Escape' && U.hsel) { ev.stopPropagation(); U.hsel = null; render(); }
}, true);
/* gamepad: D-pad left/right change the focused control, A opens it */
{ let held = {}; const poll = () => { const gp = (navigator.getGamepads ? [...navigator.getGamepads()] : []).find(Boolean); if (gp) { const f = document.activeElement; [[14, 'ArrowLeft'], [15, 'ArrowRight'], [0, 'Enter']].forEach(([b, key]) => { const on = gp.buttons[b] && gp.buttons[b].pressed; if (on && !held[b] && f) f.dispatchEvent(new KeyboardEvent('keydown', { key, bubbles: true, cancelable: true })); held[b] = on; }); } requestAnimationFrame(poll); }; if (typeof requestAnimationFrame === 'function') requestAnimationFrame(poll); }
function gsRowV2(p, f) {
  const v = gsVal(p, f);
  let ctl;
  if (f.type === 'sw') ctl = `<span class="swt">${v ? 'On' : 'Off'}</span>` + sw(v, f.id === 'vsync' ? 'gfxVsync' : 'gfxTog', f.id === 'vsync' ? '' : f.id, f.label);
  else if (f.type === 'range') ctl = gsCtl(p, f, false);
  else { const opts = f.id === 'res' ? gsSizes() : f.opts; ctl = (f.test ? btn('', { k: 'ghost', cls: 'icon', icon: 'play', act: 'audTest', arg: '', title: 'Play a short tone' }) : '') + hsel('gs:' + f.id, opts, v, x => { gsW()[f.id] = x; gsDone(); }, f.label, f.locked); }
  return `<div class="grow"><span class="gl" title="${esc(f.help || '')}">${f.label}${f.pending ? ' ' + tag('Needs engine support', 'pend') : ''}</span><span class="gc">${ctl}</span></div>`;
}
A.gsOpen = a => { U.gcat = a || 'Display'; nav('game'); if (U.gcat !== 'Advanced') setTimeout(() => gsJump(U.gcat), 0); };
function benchSettingsV2(p) {
  const c = bsCfg(p), same = !c.custom;
  GS_SRC = same ? gsSaved() : null;
  const groups = GCATS.filter(g => g[0] !== 'Advanced').map(([cat]) => { const fs = GS_FIELDS.filter(f => f.card === cat); return fs.length ? `<div class="gh2"><b>${cat}</b></div>${fs.map(f => gsRowV2(p, f)).join('')}` : ''; }).join('');
  GS_SRC = null;
  const top = `<div class="bar"><span class="gpre" style="padding:0" role="group" aria-label="Benchmark settings">${[['same', 'Same as game'], ['custom', 'Custom']].map(([k, t]) => `<button type="button" class="${(k === 'custom') === !!c.custom ? 'on' : ''}" data-act="benchSet" data-arg="${k}" data-k="bset:${k}">${t}</button>`).join('')}</span><a href="#" class="lnk" data-act="gsOpen" data-arg="Display" data-k="bs-open" style="margin-left:auto">Open Game settings →</a></div>`;
  return top + `<div class="bsrows ${same ? 'gdis' : ''}" ${same ? 'inert aria-disabled="true" title="Using your game settings"' : ''}>${groups}</div>`;
}
function gameV2() {
  const p = P(), cat = U.gcat || 'Display', pre = gsPreset(p);
  const row = f => gsRowV2(p, f);
  /* the preset is one more setting: the same dropdown-cycler as every other row; Custom only shows when the values match no preset */
  const preset = `<div class="grow"><span class="gl" title="Sets every graphics option at once">Preset</span><span class="gc">${hsel('gs:preset', pre === 'Custom' ? ['Low', 'Medium', 'High', 'Ultra', 'Custom'] : ['Low', 'Medium', 'High', 'Ultra'], pre, x => { if (x !== 'Custom') A.gsPreset(x); }, 'Graphics preset')}</span></div>`;
  /* one scrolling pane: every category in turn, the sub-nav jumps to it and follows the scroll; Advanced (the INI files) is its own view */
  const sect = c => `<section class="gsec" data-cat="${c}" id="gs-${c}"><h3 class="gsh">${c}</h3>${(c === 'Graphics' ? preset : '') + gsPane(p, c, row) + (c === 'Audio' ? '<div class="grow"><span class="gl">Radio stations to include</span><span class="gc"><a href="#" class="lnk" data-act="nav" data-arg="mods" data-k="radiolist">Mod radio list →</a></span></div>' : '')}</section>`;
  const pane = cat === 'Advanced' ? gsIni(p) : GCATS.filter(g => g[0] !== 'Advanced').map(g => sect(g[0])).join('');
  const nav = `<nav class="gnav" aria-label="Game settings">${GCATS.map(([c, i]) => `<button type="button" class="${c === cat ? 'on' : ''}" data-act="gcat" data-arg="${c}" data-k="gcat:${c}">${ic(i, 16)}${c}</button>`).join('')}${cat === 'Advanced' ? GS_INI_NAV : ''}</nav>`;
  return pageWrap('game-ui', hdr('sliders', 'Game settings', '') + `<div class="gset">${nav}<div>${pane}</div></div>`);
}
{ const og = PAGES.game; PAGES.game = () => PROP() ? gameV2() : og(); }

/* Tabs: full-width underline bar under the top bar; replaces every "Details" disclosure */
U.ptab = U.ptab || {};
A.ptab = a => { const i = a.indexOf(':'); U.ptab[a.slice(0, i)] = a.slice(i + 1); render(); };
const utabs = (key, tabs) => {
  const cur = tabs.some(t => t[0] === U.ptab[key]) ? U.ptab[key] : tabs[0][0];
  return `<div class="utabs" role="tablist">${tabs.map(([id, l, n]) => `<button type="button" role="tab" aria-selected="${id === cur}" data-act="ptab" data-arg="${key}:${id}" data-k="ptab:${key}:${id}">${l}${n ? `<i class="cnt">${n}</i>` : ''}${ndot(NOTES().filter(x => x.tab === key + ':' + id))}</button>`).join('')}</div>${tabs.find(t => t[0] === cur)[3]}`;
};
const TABLAB = { far: ['Build', 'Plugins'], farset: ['Settings', 'Advanced'], settings: ['General', 'More'], system: ['Updates', 'Versions'] };
foldRest = function (html, keep, key, title) {
  const d = new DOMParser().parseFromString(html, 'text/html'), pg = d.body.firstElementChild;
  const rest = [...pg.children].filter(c => !c.classList.contains('phdr')).slice(keep);
  if (!rest.length) return html;
  const lab = TABLAB[key] || ['Overview', 'More'], rh = rest.map(k => k.outerHTML).join(''); rest.forEach(k => k.remove());
  return `<div class="pg" data-key="${pg.dataset.key}">${utabsSplit(key, lab, pg, rh)}</div>`;
};
function utabsSplit(key, lab, pg, rh) {
  const kids = [...pg.children], ph = kids.find(k => k.classList.contains('phdr')), main = kids.filter(k => k !== ph).map(k => k.outerHTML).join('');
  return (ph ? ph.outerHTML : '') + utabs(key, [['a', lab[0], 0, main], ['b', lab[1], 0, rh]].map(([i, l, n, h]) => [i, l, n, h]));
}
{ const od = det; det = (key, title, body) => { if (!PROP()) return od(key, title, body); const o = !!(U.det && U.det[key]); if (o) SIDE = `<aside class="sidep" aria-label="${esc(title)}"><div class="sph"><span style="flex:1">${esc(title.replace(/^Details: /, ''))}</span>${btn('', { k: 'ghost', cls: 'icon', icon: 'x', act: 'detToggle', arg: key, title: 'Close' })}</div><div class="spb">${body}</div></aside>`; return `<div class="bar" style="justify-content:flex-end">${btn('', { k: o ? 'sec' : 'ghost', cls: 'icon', icon: 'sliders', act: 'detToggle', arg: key, title: title.replace(/^Details: /, '') })}</div>`; }; }

/* LOD: Build / Settings / Profile tabs */
function parts2(html) { const d = new DOMParser().parseFromString(html, 'text/html'), pg = d.body.firstElementChild, kids = [...pg.children]; return { pg, ph: kids.find(k => k.classList.contains('phdr')), rest: kids.filter(k => !k.classList.contains('phdr')) }; }
function farTabs(html) {
  const { pg, ph, rest } = parts2(html), secs = rest.filter(k => k.classList.contains('sec')), build = rest.filter(k => !k.classList.contains('sec'));
  const strip = k => { const h = k && k.querySelector('.sech'); if (h) h.remove(); return k ? k.outerHTML : ''; };
  const q = secs[0], dtl = secs[1], dd = dtl ? dtl.querySelector('dl') : null;
  return `<div class="pg" data-key="far">${ph.outerHTML}${utabs('far', [['b', 'Build', 0, build.map(k => k.outerHTML).join('')], ['s', 'Settings', 0, strip(q)], ['p', 'Profile', 0, dd ? `<div class="card">${dd.outerHTML}</div>` : '<div class="empty">Nothing to show.</div>']])}</div>`;
}
/* System: Updates / Versions / Folders */
function sysTabs(html) {
  const { ph, rest } = parts2(html), secs = rest.filter(k => k.classList.contains('sec')), top = rest.filter(k => !k.classList.contains('sec'));
  const g = S.g, ml = J.ml, old = g.mlNew ? 'new rules available' : `updated ${ago(g.mlAt)}`;
  const mlO = U.vopen === 'ml', mlLog = [['Rules', g.mlNew ? '+14 rules, 3 changed, 2 removed since your copy' : '+9 rules, 2 changed, 1 removed in the last update'], ['Masterlist', g.mlNew ? 'version 7.4.2, published today' : 'version 7.4.1, published ' + ago(g.mlAt)], ['Order', 'Plugins keep their order; only the rule list changes'], ['Groups', 'New group “Late fixes” sorts after the weather mods'], ['Check', 'Nothing in your load order breaks with these rules']];
  const mlRow = `<div class="mrow ${mlO ? 'open' : ''}">${listRow({ icon: ic('load', 20), name: 'Load order rules', sub: 'Keeps mods in the right order', cols: [`<span class="ver">${ml ? 'Updating…' : old}</span>`], cw: '170px', aw: '260px', action: btn('Update', { k: 'sec', cls: 'sm', icon: 'dl', act: 'mlUpdate', arg: '', dis: !!ml }), chevron: true, open: mlO, cls: 'click', attrs: `role="button" tabindex="0" aria-expanded="${mlO}" data-act="vopen" data-arg="ml" data-k="vopen:ml"` })}${mlO ? `<div class="mdet" style="display:block;padding-left:48px"><div class="muted" style="margin:4px 0">What’s new</div>${mlLog.map(l => `<div style="display:flex;gap:10px;align-items:center;padding:3px 0"><b style="min-width:84px">${l[0]}</b><span>${l[1]}</span></div>`).join('')}</div>` : ''}</div>`;
  const first = secs[0] ? secs[0].outerHTML.replace(/(<div class="rows">)/, '$1' + mlRow) : '';
  const fr = (kind, n, path, st, note) => locRow(n, path, stt(st, note), btn('', { k: 'ghost', cls: 'icon', icon: 'folder', act: 'pickFolder', arg: kind, title: 'Browse…' }), '', 'Not set');
  const folders = `<div class="rows">${fr('fnv', 'Fallout: New Vegas', g.gamePath, g.gameOk ? 'ok' : 'fail', g.gameOk ? 'Found' : 'Not found')}${fr('fo3', 'Fallout 3', g.fo3Path, g.fo3Path ? 'ok' : 'warn', g.fo3Path ? 'Found' : 'Optional')}${fr('store', 'Toolbox storage', g.storePath, 'ok', `${g.storeFree} GB free`)}</div>`;
  return `<div class="pg" data-key="system">${ph.outerHTML}${top.map(k => k.outerHTML).join('')}${utabs('system', [['u', 'Updates', 0, first], ['f', 'Folders', 0, folders]])}</div>`;
}
function techDlg(wrap) {
  const g = S.g;
  return wrap('Technical info', `<dl class="kv"><dt>Raul's Toolbox</dt><dd class="mono">${TB().cur}</dd><dt>Engine</dt><dd class="mono">${g.engine}</dd><dt>Engine builds</dt><dd class="mono">${g.builds.join(', ')}</dd><dt>Load order rules</dt><dd>LOOT masterlist, ${ago(g.mlAt)}</dd></dl>`, btn('Close', { k: 'primary', act: 'dlgClose', arg: '' }));
}
A.sysTech = () => openDlg({ t: 'tech' });
/* Stability: Overview / Locations / Log / History under the hero */
A.plSort = a => { U.plSort = a; render(); };
function stabPlaces(p) {
  const bad = new Set(testLog(p).filter(l => l.k === 'warn' && /^[A-Z][^:]+: /.test(l.t)).map(l => l.t.split(':')[0]));
  const pl = PLACES.filter(x => x[2] !== 'Capital Wasteland' || ttwActive(p)).map(x => { const h = hash(x[1] + p.id); const issue = bad.has(x[1]); return { n: x[1], reg: x[2], s: +(1.1 + (h % 22) / 10 + (issue ? 0.6 : 0)).toFixed(1), h: 0, issue, k: h }; });
  /* the hitches per location add up to the hitches of the last run (the hero says the same number): the places with an issue first, then the rest in a fixed order */
  const last = p.stab[p.stab.length - 1];
  let left = last && last.ok ? last.hitches || 0 : 0;
  const order = [...pl.filter(x => x.issue), ...pl.filter(x => !x.issue).sort((a, b) => a.k % 97 - b.k % 97)];
  for (let r = 0; left > 0 && order.length; r++) for (const x of order) { if (left <= 0) break; x.h++; left--; }
  return pl;
}
stabV2 = (function (o) { return function () {
  const h = o(), p = P(), log = testLog(p), warns = log.filter(l => l.k === 'warn').length, pl = stabPlaces(p), last = p.stab[p.stab.length - 1];
  const tile = (ico, cls, v, l) => `<div class="stile"><div class="sl" style="display:flex;gap:6px;align-items:center"><span class="${cls}" style="display:inline-flex">${ic(ico, 14)}</span>${l}</div><div class="sv">${v}</div></div>`;
  const hitches = pl.reduce((a, x) => a + x.h, 0), avg = (pl.reduce((a, x) => a + x.s, 0) / pl.length).toFixed(1), probs = pl.filter(x => x.issue || x.h > 1), crashes = last ? last.crashes || (last.ok ? 0 : 1) : 0;
  const tiles = `<div class="stiles">${tile('ok', 'okc', `${pl.length} / ${pl.length}`, 'Locations loaded')}${tile('warn', hitches ? 'warnc' : 'okc', hitches, 'Hitches')}${tile('err', crashes ? 'errc' : 'okc', crashes, 'Crashes')}${tile('clock', 'muted', avg + ' s', 'Average load')}</div>`;
  const mx = Math.max(...pl.map(x => x.s)), bars = `<div class="bchart" role="list" aria-label="Load time per location">${pl.map(x => `<button type="button" role="listitem" class="bb ${x.issue ? 'w' : ''}" style="height:${Math.round(x.s / mx * 100)}%" data-act="ptab" data-arg="stab:p" data-tip="Load: ${esc(x.n)} · ${x.s} s · ${x.h} hitch${x.h === 1 ? '' : 'es'}${x.issue ? ' · slow or warned' : ''}" aria-label="${esc(x.n)}, ${x.s} seconds, ${x.h} hitches"></button>`).join('')}</div>`;
  const probRows = probs.length ? `<div class="dlist">${probs.map(x => `<div class="drow" style="grid-template-columns:24px 160px minmax(0,1fr)"><span class="warnc" style="display:inline-flex">${ic('warn', 16)}</span><span class="nm">${esc(x.n)}</span><span class="muted">${x.issue ? 'Slow location load or a warning in the log' : x.h + ' hitches'}</span></div>`).join('')}</div>` : `<div class="okc" style="display:flex;gap:8px;align-items:center;min-height:32px">${ic('ok', 16)}No problems in ${pl.length} locations</div>`;
  const runs = p.stab.slice(-5).reverse().map(r => `<div class="drow" style="grid-template-columns:24px 90px minmax(0,1fr) 90px"><span class="${r.ok ? 'okc' : 'errc'}" style="display:inline-flex">${ic(r.ok ? 'ok' : 'err', 16)}</span><span class="muted">${fdate(r.t)}</span><span>${(STAB_SUITES[r.suite || 'ext'] || { name: 'Test' }).name}</span><span class="muted" style="text-align:right">${r.mins ? r.mins + ' min' : ''}</span></div>`).join('');
  const sec = (t, b) => `<div class="gh2" style="padding:0 0 4px">${t}</div>${b}`;
  const overview = tiles + `<div class="card">${sec('Load time per location', bars)}</div><div>${sec('Locations with problems', probRows)}</div><div>${sec('Last runs', p.stab.length >= 2 ? `<div class="dlist">${runs}</div>` : p.stab.length ? `<div class="muted" style="padding:6px 0">One run so far: ${(() => { const r = p.stab[0]; return `${fdate(r.t)} · ${(STAB_SUITES[r.suite || 'ext'] || { name: 'Test' }).name}${r.mins ? ' · ' + r.mins + ' min' : ''}`; })()}.</div>` : '<div class="muted" style="padding:6px 0">No runs yet.</div>')}</div>`;
  const key = U.plSort || 'name', sorted = pl.slice().sort((a, b) => key === 'time' ? b.s - a.s : key === 'hitch' ? b.h - a.h : a.n.localeCompare(b.n));
  const th = (k, l, al) => `<button type="button" class="th ${key === k ? 'on' : ''}" data-act="plSort" data-arg="${k}" data-k="plsort:${k}" style="text-align:${al || 'left'}">${l}${key === k ? ' ↓' : ''}</button>`;
  const places = `<div class="drow thead" style="grid-template-columns:24px 1fr 100px 90px 90px"><span></span>${th('name', 'Location')}${th('time', 'Load', 'right')}${th('hitch', 'Hitches', 'right')}<span></span></div><div class="dlist">${sorted.map(x => `<div class="drow" style="grid-template-columns:24px 1fr 100px 90px 90px"><span class="${x.issue ? 'warnc' : 'okc'}" style="display:inline-flex">${ic(x.issue ? 'warn' : 'ok', 16)}</span><span>${esc(x.n)} <span class="muted">${esc(x.reg)}</span></span><span style="text-align:right">${x.s} s</span><span class="muted" style="text-align:right">${x.h}</span><span></span></div>`).join('')}</div>`;
  const q = (U.logQ || '').toLowerCase(), shown = log.filter(l => (!U.logWarnOnly || l.k !== 'info') && (!q || (l.t + l.d).toLowerCase().includes(q)));
  const lg = `<div class="bar">${fbar('log', { ph: 'Search the log', label: 'Search the log' })}<label class="tgl"><span>Warnings only</span>${sw(!!U.logWarnOnly, 'logWarnOnly', '', 'Warnings only')}</label></div><div class="logbox" role="log">${shown.map(l => logText(l)).join('')}</div>`;
  const hist = stabHist(p);
  return h.replace(/<\/div>$/, utabs('stab', [['o', 'Overview', 0, overview], ['p', 'Locations', pl.length, places], ['l', 'Log', 0, lg], ['h', 'History', p.stab.length, hist]]) + '</div>');
}; })(stabV2);

/* Segmented progress (the app's job_progress counted mode): installed green, ready teal, already there blue, failed red, skipped orange */
const SEGC = { ok: 'var(--ok)', ready: 'var(--accent)', there: 'var(--info)', fail: 'var(--err)', skip: 'var(--warn)' };
const segbar = (parts, total, big) => { const t = Math.max(1, total); return `<div class="sbar ${big ? 'big' : ''}" role="progressbar" aria-valuemin="0" aria-valuemax="${t}" aria-valuenow="${parts[0] ? parts[0][1] : 0}">${parts.filter(x => x[1] > 0).map(([k, n, l]) => `<i style="width:${(n / t * 100).toFixed(2)}%;background:${SEGC[k]}" title="${l}: ${n}"></i>`).join('')}</div>`; };
const LEG = { ok: ['ok', 'okc'], ready: ['box', 'accc'], dl: ['dl', 'muted'], hand: ['hand', 'warnc'], fail: ['err', 'errc'], there: ['ok', 'infoc'], skip: ['warn', 'warnc'] };
const legend = items => items.map(([k, n, l]) => `<span class="lg ${LEG[k][1]}" title="${l}">${ic(LEG[k][0], 15)}<b>${n}</b><span class="muted">${l}</span></span>`).join('');

/* Run log: a summary strip, then what happened per mod, failures and manual items first */
U.rlf = U.rlf || 'all';
A.rlf = a => { U.rlf = U.rlf === a ? 'all' : a; render(); };
function runLogV2(L, p, r, c) {
  if (!r) return '<div class="empty" style="display:flex;gap:8px;align-items:center;justify-content:center">' + ic('info', 16) + 'No run yet. Install the collection to see what happened.</div>';
  const nm = id => (L.mods.find(m => m.id === id) || { name: id }).name;
  const ents = Object.entries(r.done), ok = ents.filter(([, x]) => x === 'ok').map(e => e[0]), fl = ents.filter(([, x]) => x === 'failed').map(e => e[0]);
  const hand = L.mods.filter(m => m.src === 'manual' && c.st.get(m.id) !== 'present').map(m => m.id);
  const there = L.mods.filter(m => c.st.get(m.id) === 'present' && !ok.includes(m.id)).map(m => m.id);
  const rows = [...fl.map(id => ['fail', id, (r.fail && r.fail[id]) || 'The file did not match the expected checksum', btn('Retry', { k: 'sec', cls: 'sm', act: 'mlRetry', arg: id })]),
    ...hand.map(id => ['hand', id, 'Download this one from its site', btn('Open page', { k: 'sec', cls: 'sm', act: 'mlLook', arg: '' })]),
    ...ok.map(id => ['ok', id, 'Downloaded and installed', '']), ...there.slice(0, 8).map(id => ['there', id, 'Already in your downloads', ''])];
  const strip = fbar('rl', { search: true, ph: 'Search the run', label: 'Search the run', chips: [['all', 'All', rows.length], ['ok', 'Downloaded', ok.length], ['there', 'Already there', there.length], ['fail', 'Failed', fl.length], ['hand', 'Manual action', hand.length]] }) + `<div class="muted" style="margin:0 4px 8px">Today ${new Date(r.t || Date.now()).toTimeString().slice(0, 5)} · ${r.mins || 3} min</div>`;
  const rlf = fbGet('rl'), all = rows.filter(x => (rlf.f === 'all' || x[0] === rlf.f) && fbHit(rlf.q, nm(x[1]), x[2])), rpg = pager('rl', all.length), shown = all.slice(rpg.a, rpg.b);
  const t0 = 14 * 60 + 2;
  const list = shown.length ? `<div class="dlist">${shown.map(([k, id, why, act], i) => listRow({ icon: `<span class="${LEG[k][1]}" style="display:inline-flex">${ic(LEG[k][0], 16)}</span>`, name: esc(nm(id)), sub: `<span title="${esc(why)}">${esc(why)}</span>`, cols: [`<span class="muted">${String(Math.floor((t0 + i) / 60)).padStart(2, '0')}:${String((t0 + i) % 60).padStart(2, '0')}</span>`], cw: '56px', action: act })).join('')}</div>` : '<div class="empty" style="display:flex;gap:8px;align-items:center;justify-content:center">' + ic('ok', 16) + 'Nothing here.</div>';
  return strip + list + rpg.html;
}

/* Installer choices: master-detail over the collection's installer-driven mods */
const CH_MODS = [
  { id: 'isa', n: 'Iron Sights Aligned', steps: [
    { t: 'Reticle', g: [{ t: 'Style', kind: 'one', o: [{ id: 'cl', n: 'Classic', on: 1, src: 'WSG', why: 'Matches the stock sights' }, { id: 'mo', n: 'Modern', src: '' }, { id: 'dot', n: 'Dot', src: '' }] }] },
    { t: 'Extras', g: [{ t: 'Add-ons', kind: 'many', o: [{ id: 'gl', n: 'Night glow', on: 1, src: 'Recommended', why: 'Visible in dark interiors' }, { id: 'sn', n: 'Snow patch', src: '' }, { id: 'rq', n: 'Core files', on: 1, lock: 1, src: 'Required', why: 'The mod does not work without it' }] }] }] },
  { id: 'psro', n: 'PSRO', steps: [{ t: 'Shaders', g: [{ t: 'Quality', kind: 'one', o: [{ id: 'hi', n: 'High', on: 1, src: "Owner's choice", why: 'Chosen for your GPU' }, { id: 'lo', n: 'Low', src: '' }, { id: 'dk', n: 'Dark', src: '', bad: 1 }] }] }] },
  { id: 'scl', n: 'Strip Cinematic Lighting', ask: 1, steps: [{ t: 'Look', g: [{ t: 'Colour grade', kind: 'one', o: [{ id: 'wa', n: 'Warm', src: '' }, { id: 'ne', n: 'Neutral', src: '' }, { id: 'co', n: 'Cool', src: '' }] }] }] },
  { id: 'nmc', n: "NMC's Texture Pack", steps: [{ t: 'Size', g: [{ t: 'Texture size', kind: 'one', o: [{ id: '2k', n: '2K', on: 1, src: 'WSG', why: 'Fits 8 GB of video memory' }, { id: '4k', n: '4K', src: '' }] }] }] }
];
Object.assign(U, { chSel: U.chSel || 0, chStep: U.chStep || 0, chF: U.chF || 'all', chEdit: U.chEdit || {}, chChecked: U.chChecked || false });
A.chSel = a => { U.chSel = +a; U.chStep = 0; render(); };
A.chStep = a => { U.chStep = +a; render(); };
A.chF = a => { U.chF = U.chF === a ? 'all' : a; render(); };
A.chCheck = () => { U.chChecked = true; toast('Checked the choices against the archives: 1 problem'); render(); };
A.chPick = a => { const [si, gi, oi] = a.split('|').map(Number), m = CH_MODS[U.chSel], g = m.steps[si].g[gi], o = g.o[oi]; if (o.lock) return; const e = U.chEdit[m.id] = U.chEdit[m.id] || {}; const cur = x => (e[x.id] !== undefined ? e[x.id] : !!x.on); if (g.kind === 'one') g.o.forEach(x => { e[x.id] = x === o; }); else e[o.id] = !cur(o); render(); };
A.chReset = () => { delete U.chEdit[CH_MODS[U.chSel].id]; U.menu = null; render(); };
A.chSave = () => { U.chEdit = {}; toast('Choices saved'); render(); };
const chState = m => U.chEdit[m.id] ? ['custom', 'edit', 'accc', 'Changed by you'] : m.ask ? ['asks', 'warn', 'warnc', 'Not configured'] : ['baked', 'ok', 'okc', 'Configured'];
function choicesV2(L, p) {
  const sm = CH_MODS.map(m => ({ m, s: chState(m) })), chs = fbGet('chs', { s: 'name' }), ORD = { baked: 0, asks: 1, custom: 2 }, flt = sm.slice().sort((a, b) => chs.s === 'state' ? (ORD[a.s[0]] - ORD[b.s[0]]) || a.m.n.localeCompare(b.m.n) : a.m.n.localeCompare(b.m.n));
  const master = `<div class="chm"><div class="chh"><b>Installers</b>${btn('Check all', { k: 'ghost', cls: 'sm', icon: 'shield', act: 'chCheck', arg: '', title: 'Validate every choice against its archive' })}</div>${fbar('chs', { search: false, compact: true, sort: [['name', 'Name'], ['state', 'State']] })}${flt.map(({ m, s }) => { const i = CH_MODS.indexOf(m), bad = U.chChecked && m.steps.some(st => st.g.some(g => g.o.some(o => o.bad && (U.chEdit[m.id] ? U.chEdit[m.id][o.id] : o.on)))); return `<button type="button" class="chr ${i === U.chSel ? 'on' : ''}" data-act="chSel" data-arg="${i}" data-k="chs:${m.id}"><span class="${s[2]}" style="display:inline-flex">${ic(s[1], 16)}</span><span class="chn">${esc(m.n)}<small class="muted">${s[3]}${s[0] === 'asks' ? ' · you’ll be asked during install' : ''}</small></span>${bad ? `<span class="warnc" title="The archive has no such option" style="display:inline-flex">${ic('warn', 15)}</span>` : ''}</button>`; }).join('')}</div>`;
  const m = CH_MODS[U.chSel] || CH_MODS[0], e = U.chEdit[m.id] || {}, st = m.steps[Math.min(U.chStep, m.steps.length - 1)], si = m.steps.indexOf(st), cur = o => (e[o.id] !== undefined ? e[o.id] : !!o.on);
  const SRC = { WSG: 'info', Recommended: 'ok', "Owner's choice": 'acc', Required: 'warn' };
  const steps = `<div class="stepper" role="list" aria-label="Installer steps">${m.steps.map((x, i) => `<button type="button" role="listitem" class="${i === si ? 'on' : i < si ? 'dn' : ''}" aria-current="${i === si ? 'step' : 'false'}" data-act="chStep" data-arg="${i}" data-k="chst:${i}"><span class="sn">${i < si ? ic('check', 11) : i + 1}</span>${x.t}</button>`).join('<span class="sline"></span>')}</div>`;
  const groups = st.g.map((g, gi) => `<div class="gh2">${g.t} <span class="muted">· ${g.kind === 'one' ? 'pick one' : 'pick any'}</span></div>${g.o.map((o, oi) => `<div class="orow ${o.lock ? 'lock' : ''}" data-act="chPick" data-arg="${si}|${gi}|${oi}" data-k="cho:${si}${gi}${oi}" role="${g.kind === 'one' ? 'radio' : 'checkbox'}" aria-checked="${cur(o)}" tabindex="0"><span class="chk ${g.kind} ${cur(o) ? 'on' : ''}">${cur(o) ? ic('check', 12) : ''}</span><span class="thumb" style="background:linear-gradient(135deg,hsl(${hash(o.id) % 360},40%,35%),hsl(${(hash(o.id) + 60) % 360},45%,22%))"></span><span class="nm">${o.n}${o.lock ? ` <span class="muted">${ic('lock', 12)}</span>` : ''}</span><span class="muted ow" title="${esc(o.why || '')}">${esc(o.why || '')}</span><span>${o.src && cur(o) ? tag(o.src, '') : ''}</span></div>`).join('')}`).join('');
  const dirty = !!U.chEdit[m.id];
  if (dirty) abar(btn('Save choices', { k: 'primary', icon: 'check', act: 'chSave', arg: '' }) + btn('Reinstall with these choices', { k: 'sec', act: 'chSave', arg: '' }) + btn('Reset to the collection’s choice', { k: 'ghost', act: 'chReset', arg: '' }));
  const detail = `<div class="chd"><div class="bar"><b style="font-size:1.05rem">${esc(m.n)}</b>${tag(chState(m)[3], chState(m)[0] === 'custom' ? 'acc' : chState(m)[0] === 'asks' ? 'warn' : 'ok')}</div>${steps}${groups}</div>`;
  return `<div class="chwrap">${master}${detail}</div>`;
}

/* LOD: Build / Settings / Plugins / History. Every section is a tab; nothing lives in a menu. */
function farTabs2(html) {
  const { ph, rest } = parts2(html), p = P(), build = rest.filter(k => !k.classList.contains('sec'));
  const f = p.far.fine || { tex: { performance: 256, balanced: 512, high: 1024 }[p.far.q], dist: { performance: 2, balanced: 3, high: 5 }[p.far.q], trees: { performance: 'sparse', balanced: 'normal', high: 'dense' }[p.far.q], plants: p.far.q === 'high' };
  const Q = Object.entries(QUAL), cap = x => x[0].toUpperCase() + x.slice(1);
  const row = (l, h, c) => `<div class="grow" style="min-height:44px"><span class="gl">${l}<span class="muted" style="display:block;font-size:.85rem">${h}</span></span><span class="gc">${c}</span></div>`;
  const settings = `<div class="gh2" style="padding-top:0"><b>Quality</b></div>` +
    row('Preset', QUAL[p.far.q][3], hsel('lod:q', Q.map(x => x[1][0]), p.far.fine ? 'Custom' : QUAL[p.far.q][0], x => { const k = Q.find(y => y[1][0] === x); if (k) A.farQ(k[0]); }, 'LOD quality')) +
    `<div class="gh2"><b>Fine-tune</b></div>` +
    row('Texture size', 'Bigger looks sharper and uses more video memory.', hsel('lod:tex', ['256', '512', '1024'], String(f.tex), x => A.fine('tex:' + x), 'Texture size')) +
    row('Distance', `How far LOD reaches · ${['', 'Near', 'Short', 'Normal', 'Far', 'Very far'][f.dist]}`, `<input type="range" class="rng" min="1" max="5" step="1" value="${f.dist}" data-val="${f.dist}" data-in="fineDist" data-k="fineDist" aria-label="Distance">`) +
    row('Tree density', 'Trees and big shrubs in the distance.', hsel('lod:trees', ['sparse', 'normal', 'dense'], f.trees, x => A.fine('trees:' + x), 'Tree density')) +
    row('Far desert plants', 'Small desert plants in the distance. Costs some frames.', sw(f.plants, 'fine', 'plants:' + (!f.plants), 'Far desert plants')) +
    `<div class="bar" style="padding-top:12px">${btn('Restore defaults', { k: 'ghost', cls: 'sm', icon: 'undo', act: 'fineReset', arg: '', dis: !lodRestorable(p).length })}${p.far.rp ? btn('Undo restore', { k: 'ghost', cls: 'sm', icon: 'undo', act: 'fineUndo', arg: '' }) : ''}</div>` + lodAdvancedHTML(p);
  const lo = lodLeftOut(p), inc = p.plugins ? p.plugins.length : 0;
  const plugins = `<div class="bar"><span class="okc" style="display:inline-flex;gap:6px;align-items:center">${ic('ok', 16)}<b>${Math.max(0, p.mods.filter(m => m.on).length)}</b> mods included</span>${lo.length ? `<span class="warnc" style="display:inline-flex;gap:6px;align-items:center">${ic('warn', 16)}<b>${lo.length}</b> left out</span>` : ''}</div>` + (lo.length ? `<div class="dlist">${lo.map(x => `<div class="drow" style="grid-template-columns:24px minmax(0,1fr) minmax(0,1fr)"><span class="warnc" style="display:inline-flex">${ic('warn', 16)}</span><span class="nm" style="overflow:hidden;text-overflow:ellipsis;white-space:nowrap" title="${esc(x[0])}">${esc(x[0])}</span><span class="muted">needs ${esc(x[1])}, which is not installed</span></div>`).join('')}</div>` : '<div class="okc" style="display:flex;gap:8px;align-items:center;min-height:32px">' + ic('ok', 16) + 'Every plugin is in the build.</div>');
  const b = p.far.built, hist = b ? `<div class="dlist">${listRow({ icon: `<span class="okc" style="display:inline-flex">${ic('ok', 16)}</span>`, name: `${(QUAL[b.q] || ['Custom'])[0]} · ${b.n} mods`, sub: ago(b.t), cols: [`<span class="muted">${b.size} GB</span>`, curChip(p, { vid: p.cur })], cw: '90px 90px', noact: true })}</div>` : '<div class="empty" style="display:flex;gap:8px;align-items:center;justify-content:center">' + ic('info', 16) + 'No build yet.</div>';
  return `<div class="pg" data-key="far">${ph.outerHTML}${utabs('far', [['b', 'Build', 0, build.filter(k => k.classList.contains('farhero') || k.classList.contains('lodsec')).map(k => k.outerHTML).join('')], ['s', 'Settings', 0, settings], ['p', 'Plugins', 0, plugins], ['h', 'History', b ? 1 : 0, hist]])}</div>`;
}

/* a sample finished run, shown when the scenario is on, so the Run log can be reviewed populated */
const sampleRun = (L, c) => { const ids = L.mods.filter(m => c.st.get(m.id) === 'present').map(m => m.id), rd = L.mods.filter(m => c.st.get(m.id) === 'ready').map(m => m.id); const done = {}; rd.slice(0, 6).forEach(id => { done[id] = 'ok'; }); if (rd[6]) done[rd[6]] = 'failed'; return { done, fail: rd[6] ? { [rd[6]]: 'The archive is damaged: checksum does not match' } : {}, t: Date.now() - 3600e3, mins: 3, sample: 1 }; };
U.rlRun = U.rlRun || 'This run';
{ const o = runLogV2; runLogV2 = function (L, p, r, c) { if (!r && S.g.scen && S.g.scen.runSample) r = sampleRun(L, c); const h = o(L, p, r, c); if (!r || !r.sample) return h; const pick = hsel('rl:run', ['This run', 'Yesterday 21:40', '2 Dec 19:12'], U.rlRun, x => { U.rlRun = x; render(); }, 'Run'); return h.replace(/<div class="dlist">/, `<div class="bar">${pick}</div><div class="dlist">`); }; }

/* every plain progress bar is the same segmented component (a run that has only one kind of progress is one segment) */
{ const o = pbar; pbar = (p, cls = '') => /ind|warn|err|seg/.test(cls) ? o(p, cls) : segbar([['ready', Math.max(0.02, p) * 100]], 100); }

A.copyPath = a => { try { navigator.clipboard.writeText(a); } catch (e) {} toast('Path copied'); };

/* the collection progress card: headline numbers, one segmented bar with its label in it, a centred legend */
function pcard(c, tot, handN) {
  const remain = Math.max(0, tot - c.present), rd = Math.max(0, c.ready - c.failed), dl = Math.max(0, c.missing - handN);
  const j = { p: c.present / tot, total: tot, segs: [['ok', c.present], ['ready', rd], ['hand', handN], ['fail', c.failed]] };
  return `<div class="card pcard">${jbar(j, `<b>${c.present}</b> of ${tot} installed · <b>${remain}</b> remaining`, '', [['ok', c.present, 'Installed', 'ok'], ['box', rd, 'Not installed', 'rd'], ['dl', dl, 'To download', 'dlc'], ['hand', handN, 'Manual', 'warn']], { still: true })}</div>`;
}

/* expandable headers: the whole row is the button; a plain chevron turns; the body opens softly */
function enhanceFolds() {
  document.querySelectorAll('.mscroll .sech.click[data-act]').forEach((h, i) => {
    const b = h.querySelector('.fold[aria-expanded], button.t[aria-expanded]'); if (!b) return;
    h.setAttribute('role', 'button'); h.setAttribute('tabindex', '0'); h.setAttribute('aria-expanded', b.getAttribute('aria-expanded'));
    const body = h.nextElementSibling; if (body) { if (!body.id) body.id = 'fb' + i; h.setAttribute('aria-controls', body.id); }
  });
}
{ const o = afterDraw; afterDraw = function () { o(); enhanceFolds(); }; }
document.addEventListener('keydown', ev => { if (ev.key === ' ' && ev.target.matches && ev.target.matches('.sech.click[data-act]')) { ev.preventDefault(); ev.target.click(); } });

/* the Overview: what to do next, how each group stands, the last run, the facts, the installer choices */
function ovExtra(L, p, c, x, handN) {
  const groups = L.groups.length ? L.groups : [{ id: '', title: 'Mods' }];
  const nxt = x.canGo ? [`Install ${plural(x.ready, 'mod')}`, 'dl', 'mlInstall', 'rd'] : c.missing - handN > 0 ? [`Download ${plural(c.missing - handN, 'mod')}`, 'dl', 'mlTab', 'dl'] : handN ? [`${handN} need manual action`, 'hand', 'mlTab', 'hand'] : null;
  const next = `<div class="card ovn"><span class="muted" style="display:inline-flex">${ic('play', 18)}</span><div class="ovt"><b>Next step</b><span class="muted">${nxt ? esc(nxt[0]) : 'Nothing left to do'}</span></div>${nxt ? btn(nxt[2] === 'mlInstall' ? 'Install' : 'Open', { k: 'sec', cls: 'sm', icon: nxt[1], act: nxt[2], arg: nxt[2] === 'mlInstall' ? '' : nxt[3] }) : ''}</div>`;
  const grid = `<div class="card" style="padding:8px 12px"><div class="gh2" style="padding:0 0 4px">Groups</div><div class="dlist">${groups.map(g => { const gm = L.mods.filter(m => (m.g || '') === g.id), tl = Math.max(1, gm.length), n = k => gm.filter(m => c.st.get(m.id) === k).length, ok = n('present'), rd = gm.filter(m => ['ready', 'asks'].includes(c.st.get(m.id))).length; return `<div class="drow ovg"><span class="nm">${esc(g.title)}</span>${segbar([['ok', ok, 'Installed'], ['ready', rd, 'Not installed'], ['fail', n('failed'), 'Failed']], tl)}<span class="muted" style="text-align:left">${ok} of ${gm.length} installed</span></div>`; }).join('')}</div></div>`;
  const r = mlRun(), last = r && r.list === L.id ? r : null;
  const lastLine = `<div class="card ovn"><span class="muted" style="display:inline-flex">${ic('term', 18)}</span><div class="ovt"><b>Last run</b><span class="muted">${last ? (last.state === 'done' ? `Finished · ${Object.values(last.done || {}).filter(v => v === 'ok').length} installed` : 'Running') : 'No run yet'}</span></div>${btn('Run log', { k: 'ghost', cls: 'sm', act: 'mlTab', arg: 'log' })}</div>`;
  const facts = `<div class="card"><div class="gh2" style="padding:0 0 4px">About</div><dl class="kv"><dt>Description</dt><dd>${esc(L.desc || '—')}</dd><dt>Source</dt><dd>${esc(L.bundled ? 'Bundled with the Toolbox' : 'Your collection')}</dd><dt>Mods</dt><dd>${L.mods.length}${mlTotal(L) ? ' · ' + mlSz(mlTotal(L)) : ''}</dd><dt>Tale of Two Wastelands</dt><dd>${L.ttw ? 'Required' : 'Not needed'}</dd></dl></div>`;
  const nask = (typeof CH_MODS !== 'undefined' ? CH_MODS : []).filter(m => m.ask && !U.chEdit[m.id]).length;
  const choices = `<div class="card ovn"><span class="muted" style="display:inline-flex">${ic('sliders', 18)}</span><div class="ovt"><b>Installer choices</b><span class="muted">${nask} not configured</span></div>${btn('Open', { k: 'ghost', cls: 'sm', act: 'mlTab', arg: 'ch' })}</div>`;
  return `<div class="ovgrid">${next}${lastLine}${choices}</div>${grid}${facts}`;
}

function gameJob() { return J.game || null; }

/* tabbed top-level pages: move the slim toolbar's actions into the tab row, right-aligned */
function moveActions() {
  document.querySelectorAll('.mscroll .pg').forEach(pgE => {
    const h = pgE.querySelector(':scope > .phdr'), t = pgE.querySelector(':scope > .utabs:not(.inner)');
    if (!h || !t || h.classList.contains('detail') || t.querySelector('.tabact')) return;
    const acts = [...h.children].filter(c => !c.matches('.ico,h1,.st'));
    if (!acts.length) { h.classList.add('moved'); return; }
    const box = document.createElement('span'); box.className = 'tabact'; acts.forEach(a => box.appendChild(a)); t.appendChild(box); h.classList.add('moved');
  });
}
{ const o = afterDraw; afterDraw = function () { o(); moveActions(); }; }

/* the ONE list row: icon track 24, name + sub (1fr), fixed data columns, a fixed action track, a chevron track 24. Hairline between rows,
   the hover fills the whole row. cw is the width of the data columns, e.g. '110px 200px'. */
function listRow({ icon = '', name, sub = '', cols = [], cw = '', aw = '', action = '', chevron = false, open = null, attrs = '', cls = '', noact = false }) {
  return `<div class="lrow ${cls} ${noact ? 'noact' : ''}" style="--cw:${cw || 'auto'}${aw ? ';--aw:' + aw : ''}" ${attrs}><span class="li">${icon}</span><div class="ln"><div class="nm">${name}</div>${sub ? `<div class="sub">${sub}</div>` : ''}</div>${cols.map(c => `<span class="lc">${c}</span>`).join('')}<span class="la">${action}</span><span class="lch">${chevron ? `<span class="chev ${open ? 'on' : ''}">${ic('chev', 16)}</span>` : ''}</span></div>`;
}
/* history: back and forward (HIST lives in pages.js next to the top bar) */
A.histBack = () => { if (!HIST.back.length) return; HIST.fwd.push(HIST.cur); histGo(HIST.back.pop()); };
A.histFwd = () => { if (!HIST.fwd.length) return; HIST.back.push(HIST.cur); histGo(HIST.fwd.pop()); };
/* history keys: Alt+Left and Alt+Right, and the mouse's back and forward buttons */
document.addEventListener('keydown', ev => { if (!ev.altKey || !S.wiz.done || /INPUT|TEXTAREA|SELECT/.test(ev.target.tagName)) return; if (ev.key === 'ArrowLeft') { ev.preventDefault(); A.histBack(); } else if (ev.key === 'ArrowRight') { ev.preventDefault(); A.histFwd(); } });
document.addEventListener('mouseup', ev => { if (!S.wiz.done) return; if (ev.button === 3) { ev.preventDefault(); A.histBack(); } else if (ev.button === 4) { ev.preventDefault(); A.histFwd(); } });
