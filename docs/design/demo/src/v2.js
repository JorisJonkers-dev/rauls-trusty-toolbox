/* v2 visual language: engine line, benchmarks hero, stability hero and side panel, game settings menu */

/* Installed: engine plugins are one quiet, non-interactive line */
const engLine = () => { const o = !!U.secs.engine; return `<div class="eng" data-act="sec" data-arg="engine" data-k="eng:" role="button" tabindex="0" aria-expanded="${o}" title="Built into the engine: always on, not changeable">${ic('chip', 16)}<b>Engine</b><span>${BUILTIN.length} plugins built in</span><span style="margin-left:auto">${ic('chev', 14, o ? 'up' : '')}</span></div>${o ? `<div class="engl">${BUILTIN.map(b => tag(esc(b[0] || b.name || String(b)), '', 'lock')).join('')}</div>` : ''}`; };

/* Benchmarks: a hero number, a sparkline, small stats, and Run as an icon button */
const sparkSvg = vals => {
  if (vals.length < 2) return '';
  const w = 240, h = 56, lo = Math.min(...vals) - 2, hi = Math.max(...vals) + 2, x = i => 4 + i * (w - 8) / (vals.length - 1), y = v => h - 6 - (v - lo) / (hi - lo) * (h - 12);
  const pts = vals.map((v, i) => `${x(i).toFixed(1)},${y(v).toFixed(1)}`).join(' ');
  return `<svg class="spark" viewBox="0 0 ${w} ${h}" preserveAspectRatio="none" aria-label="Average fps of the last ${vals.length} runs"><polygon class="area" points="${x(0)},${h} ${pts} ${x(vals.length - 1)},${h}"/><polyline class="ln" points="${pts}" vector-effect="non-scaling-stroke"/><polyline class="dot" points="${x(vals.length - 1)},${y(vals[vals.length - 1])} ${x(vals.length - 1)},${y(vals[vals.length - 1])}"/></svg>`;
};
function benchV2() {
  const p = P(), T = testParts(p), last = T.last, prev = T.prev, bw = S.g.benchWin || 'min', bc = T.bc;
  U.pactItems = [{ head: 'Game window' }, ...[['head', 'Headless'], ['min', 'Minimized'], ['full', 'Full screen']].map(([v, t]) => ({ label: t, icon: v === bw ? 'check' : 'off', act: 'benchWin', arg: v })), { sep: 1 }, { head: 'Settings' }, ...[['same', 'Same as game'], ['custom', 'Custom']].map(([v, t]) => ({ label: t, icon: (v === 'custom') === !!bc.custom ? 'check' : 'off', act: 'benchSet', arg: v }))];
  const run = T.jb ? btn('', { k: 'ghost', cls: 'icon', icon: 'stop', act: 'cancelJob', arg: 'bench:' + p.id, title: 'Cancel the run' }) : `<span class="pacts">${btn('', { k: 'primary', cls: 'icon', icon: 'play', act: 'benchGo', arg: '', dis: T.noMod, title: 'Run the benchmark' })}${btn('', { k: 'ghost', cls: 'icon', icon: 'chevd', act: 'pmenu', arg: 'bw', key: 'pmenu:bw', pop: 'menu', exp: !!(U.menu && U.menu.anchor === 'pmenu:bw'), title: 'Window and settings of the run' })}</span>`;
  const delta = last && prev ? Math.round((last.avg - prev.avg) / prev.avg * 100) : null;
  const hero = T.jb ? T.benchRun : last ? `<div class="hero"><div><span class="big">${last.avg}</span><span class="unit">fps</span> ${delta === null ? '' : `<span class="tag ${delta >= 0 ? 'ok' : 'warn'}" title="Against ${fdate(prev.t)}">${ic(delta >= 0 ? 'up' : 'down', 13)}${Math.abs(delta)} %</span>`}</div>${sparkSvg(p.bench.slice(-12).map(r => r.avg))}<div class="stats"><div><b>${last.low}</b><span>1 % low</span></div><div><b>${last.ft} ms</b><span>Frame</span></div></div></div>` : '<div class="hero muted">No run yet. Press play.</div>';
  const hist = p.bench.slice(-8).reverse().map((r, i) => `<div class="hrow"><span class="muted">${fdate(r.t)}</span><span style="min-width:0">${short(benchNm(p, r), 34)}</span><b>${r.avg}</b><span class="n muted">${r.low} low</span><span>${i === 0 ? tag('Latest', 'acc') : ''}</span></div>`).join('');
  return pageWrap('bench', hdr('bolt', 'Benchmarks', `${p.bench.length}`, run) + hero + utabs('bench', [['h', 'History', p.bench.length, `<div class="card" style="padding:0">${hist}</div>`], ['s', 'Settings', 0, T.benchSettings], ['r', 'Routes', 0, `${last ? routeMaps() : ''}<div>${benchChart(p)}</div>`]]));
}
{ const ob = PAGES.bench; PAGES.bench = () => PROP() ? benchV2() : ob(); }

/* Stability: a hero status, a Rapid/Extended run button, the log in a side panel */
A.stabRun = a => { U.stabSuite = a; U.menu = null; A.stabGo('tab'); };
A.logPanel = () => { U.logPanel = !U.logPanel; render(); };
function stabV2() {
  const p = P(), T = testParts(p), js = J['stab:' + p.id], last = p.stab[p.stab.length - 1], stn = stableNow(p), log = testLog(p), warns = log.filter(l => l.k === 'warn').length, errs = log.filter(l => l.k === 'err').length;
  U.pactItems = Object.entries(STAB_SUITES).map(([k, v]) => ({ label: `${v.name} · about ${v.mins} min`, icon: 'play', act: 'stabRun', arg: k }));
  const run = js ? btn('Cancel', { k: 'ghost', act: 'cancelJob', arg: 'stab:' + p.id }) : `<span class="pacts">${btn('Run', { k: 'primary', icon: 'play', act: 'stabRun', arg: U.stabSuite, title: `Run the ${STAB_SUITES[U.stabSuite].name.toLowerCase()} test` })}${btn('', { k: 'ghost', cls: 'icon', icon: 'chevd', act: 'pmenu', arg: 'sr', key: 'pmenu:sr', pop: 'menu', exp: !!(U.menu && U.menu.anchor === 'pmenu:sr'), title: 'Rapid or Extended' })}</span>`;
  const logBtn = btn(errs || warns ? String(errs + warns) : '', { k: 'ghost', icon: 'term', act: 'logPanel', arg: '', title: 'Log of this run', key: 'logpanel' });
  const hero = js ? `<div class="hero"><div><span class="big">${Math.round(js.p * 100)}</span><span class="unit">% tested</span></div><div style="flex:1;min-width:200px">${pbar(js.p)}</div></div>`
    : `<div class="hero"><span class="${stn ? 'okc' : 'warnc'}" style="display:inline-flex">${ic(stn ? 'ok' : 'warn', 44)}</span><div><div style="font-size:1.9rem;font-weight:750;line-height:1.1">${stn ? 'Stable' : last && !last.ok ? 'Crashed' : 'Not tested'}</div>${last ? `<div class="muted">${fdate(last.t)} · ${STAB_SUITES[last.suite || 'ext'].name} · ${last.mins} min${last.ok ? ` · ${last.hitches} hitches` : ''}</div>` : ''}</div></div>`;
  SIDE = U.logPanel ? `<aside class="sidep" aria-label="Log"><div class="sph">${ic('term', 16)}<span style="flex:1">Log</span>${warns ? tag(String(warns), 'warn', 'warn') : ''}${btn('', { k: 'ghost', cls: 'icon', icon: 'x', act: 'logPanel', arg: '', title: 'Close' })}</div><div class="spb"><div class="bar">${srch('Search the log', 'Search', U.logQ, 'logQ', 'in:logQ')}<label class="tgl"><span>Warnings</span>${sw(!!U.logWarnOnly, 'logWarnOnly', '', 'Warnings only')}</label></div><div class="logbox" role="log">${log.filter(l => (!U.logWarnOnly || l.k !== 'info') && (!U.logQ || (l.t + l.d).toLowerCase().includes(U.logQ.toLowerCase()))).map(l => logText(l)).join('')}</div></div></aside>` : '';
  return pageWrap('stab', hdr('shield', 'Stability', '', `<span class="pacts">${logBtn}${run}</span>`) + hero);
}
{ const os = PAGES.stab; PAGES.stab = () => PROP() ? stabV2() : os(); }

/* Game settings: a menu with categories on the left and dense rows on the right */
const GCATS = [['Display', 'display'], ['Graphics', 'lod'], ['Audio', 'audio'], ['Controls', 'pad'], ['Gameplay', 'game'], ['Advanced', 'sliders']];
const GPRESETS = { Low: { shadow: 1, aniso: 'Off', up: 'FSR' }, Medium: { shadow: 2, aniso: '4x', up: 'Off' }, High: { shadow: 3, aniso: '8x', up: 'Off' }, Ultra: { shadow: 5, aniso: '16x', up: 'Off' } };
const gsPreset = p => Object.keys(GPRESETS).find(n => Object.entries(GPRESETS[n]).every(([k, v]) => String(gsVal(p, GS_FIELDS.find(f => f.id === k))) === String(v))) || 'Custom';
A.gcat = a => { U.gcat = a; render(); };
A.gsPreset = a => { if (!GPRESETS[a]) return; Object.assign(gsW(), GPRESETS[a]); gsDone(); };
A.gsStep = a => { const [id, d] = a.split(':'), f = GS_FIELDS.find(x => x.id === id), opts = id === 'res' ? gsSizes() : f.opts, v = String(gsVal(P(), f)), i = Math.max(0, opts.indexOf(v)), n = Math.min(opts.length - 1, Math.max(0, i + +d)); gsW()[id] = opts[n]; gsDone(); };
function gameV2() {
  const p = P(), cat = U.gcat || 'Display', pre = gsPreset(p);
  const row = f => {
    const v = gsVal(p, f);
    let ctl;
    if (f.type === 'sw') ctl = sw(v, f.id === 'vsync' ? 'gfxVsync' : 'gfxTog', f.id === 'vsync' ? '' : f.id, f.label);
    else if (f.type === 'range') ctl = gsCtl(p, f, false);
    else { const opts = f.id === 'res' ? gsSizes() : f.opts, i = opts.indexOf(String(v)), lock = f.locked; ctl = `<span class="gstep"><button type="button" data-act="gsStep" data-arg="${f.id}:-1" data-k="gs-:${f.id}" aria-label="Previous ${f.label}" ${i <= 0 || lock ? 'disabled' : ''}>‹</button><b>${esc(String(v))}</b><button type="button" data-act="gsStep" data-arg="${f.id}:1" data-k="gs+:${f.id}" aria-label="Next ${f.label}" ${i >= opts.length - 1 || lock ? 'disabled' : ''}>›</button></span>`; }
    return `<div class="grow"><span class="gl" title="${esc(f.help || '')}">${f.label}</span><span class="gc">${ctl}</span></div>`;
  };
  const nav = `<nav class="gnav" aria-label="Game settings">${GCATS.map(([c, i]) => `<button type="button" class="${c === cat ? 'on' : ''}" data-act="gcat" data-arg="${c}" data-k="gcat:${c}">${ic(i, 16)}${c}</button>`).join('')}</nav>`;
  const preset = `<div class="gpre" role="group" aria-label="Preset">${['Low', 'Medium', 'High', 'Ultra', 'Custom'].map(n => `<button type="button" class="${n === pre ? 'on' : ''}" data-act="gsPreset" data-arg="${n}" data-k="gpre:${n}" ${n === 'Custom' ? 'disabled' : ''}>${n}</button>`).join('')}</div>`;
  const pane = cat === 'Advanced' ? gsIni(p) : (cat === 'Graphics' ? preset : '') + GS_FIELDS.filter(f => f.card === cat).map(row).join('');
  return pageWrap('game-ui', hdr('sliders', 'Game settings', '') + `<div class="gset">${nav}<div>${pane}</div></div>`);
}
{ const og = PAGES.game; PAGES.game = () => PROP() ? gameV2() : og(); }

/* Tabs: full-width underline bar under the top bar; replaces every "Details" disclosure */
U.ptab = U.ptab || {};
A.ptab = a => { const i = a.indexOf(':'); U.ptab[a.slice(0, i)] = a.slice(i + 1); render(); };
const utabs = (key, tabs) => {
  const cur = tabs.some(t => t[0] === U.ptab[key]) ? U.ptab[key] : tabs[0][0];
  return `<div class="utabs" role="tablist">${tabs.map(([id, l, n]) => `<button type="button" role="tab" aria-selected="${id === cur}" data-act="ptab" data-arg="${key}:${id}" data-k="ptab:${key}:${id}">${l}${n ? `<i class="cnt">${n}</i>` : ''}</button>`).join('')}</div>${tabs.find(t => t[0] === cur)[3]}`;
};
const TABLAB = { far: ['Build', 'Plugins'], farset: ['Settings', 'Advanced'], settings: ['General', 'More'], system: ['Updates', 'Versions'] };
calmFold = function (html, keep, key, title) {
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
  const { pg, ph, rest } = parts2(html), secs = rest.filter(k => k.classList.contains('sec')), top = rest.filter(k => !k.classList.contains('sec'));
  U.secs.engines = true;
  const g = S.g, fr = (ico, n, path, note) => `<div class="drow" style="grid-template-columns:24px 190px minmax(0,1fr) 120px"><span>${ic(ico, 16)}</span><span class="nm">${n}</span><span class="mono muted" style="overflow:hidden;text-overflow:ellipsis;white-space:nowrap" title="${esc(path || '')}">${esc(path || 'Not set')}</span><span class="muted" style="text-align:right">${note}</span></div>`;
  const folders = `<div class="dlist">${fr('folder', 'Fallout: New Vegas', g.gamePath, g.gameOk ? 'Found' : 'Not found')}${fr('folder', 'Fallout 3', g.fo3Path, g.fo3Path ? 'Found' : 'Optional')}${fr('archive', 'Toolbox storage', g.storePath, `${g.storeFree} GB free`)}</div>`;
  const rows = secs.filter((k, i) => i === 0 || i === secs.length - 1).map(k => k.outerHTML).join(''), vers = secs.slice(1, -1).map(k => k.outerHTML).join('');
  return `<div class="pg" data-key="system">${ph.outerHTML}${top.map(k => k.outerHTML).join('')}${utabs('system', [['u', 'Updates', 0, rows], ['v', 'Versions', 0, vers], ['f', 'Folders', 0, folders]])}</div>`;
}
/* Stability: History tab and Log tab under the hero */
{ const o = stabV2; stabV2 = function () {
  const h = o(), p = P(), log = testLog(p), warns = log.filter(l => l.k === 'warn').length;
  const rows = p.stab.slice().reverse().map(r => `<div class="drow" style="grid-template-columns:24px 90px minmax(0,1fr) 90px 110px"><span class="${r.ok ? 'okc' : 'errc'}" style="display:inline-flex">${ic(r.ok ? 'ok' : 'err', 16)}</span><span class="muted">${fdate(r.t)}</span><span>${(STAB_SUITES[r.suite || 'ext'] || { name: 'Test' }).name}</span><span class="muted" style="text-align:right">${r.mins ? r.mins + ' min' : ''}</span><span class="muted" style="text-align:right">${r.ok ? (r.hitches || 0) + ' hitches' : 'Crashed'}</span></div>`).join('');
  const lg = `<div class="logbox" role="log">${log.map(l => logText(l)).join('')}</div>`;
  return h.replace(/<\/div>$/, utabs('stab', [['h', 'History', p.stab.length, `<div class="dlist">${rows || '<div class="empty">No runs yet.</div>'}</div>`], ['l', 'Log', warns, lg]]) + '</div>');
}; }
