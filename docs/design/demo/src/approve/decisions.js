/* SPDX-License-Identifier: GPL-3.0-only */
/* decisions 1 to 11: every option draws the same configurations with the real component functions */
const AP_LONG = 'Unofficial Patch Plus: every fix from the community patch, the engine fixes and the texture corrections in one';
const AP_NARROW = '860 narrow';
const apFit = (w = 1000) => c => c === AP_NARROW ? 860 : w;
/* the Installed list, cut to its parts */
const apMods = (setup, sel, n = 1) => G.with((S, U) => { U.page = 'mods'; if (setup) setup(P(), U); }, () => AP.pick(modList(P()), sel, n));
const apG0 = p => p.groups.find(g => p.mods.some(m => m.g === g.id));
const apG0mods = p => { const g = apG0(p); return p.mods.filter(m => m.g === g.id); };
const apOnlyG0 = p => { const g = apG0(p), keep = apG0mods(p).slice(0, 3).map(m => m.id); p.mods = p.mods.filter(m => m.g !== g.id || keep.includes(m.id)); return g; };
const apCatName = (id, name, fn) => { const c = CAT[id], o = c && c.name; if (c) c.name = name; try { return fn(); } finally { if (c) c.name = o; } };
/* the collection page, cut to its groups */
const apColl = (tab, sel = '.sec.grp.coll', n = 1) => withTab(tab, () => AP.pick(mlPlanParts(P(), mlBeautiful()).secs, sel, n));
const apGrp = id => `[data-groupcard="${id}"]`;

/* 1. list rows: decided, option A (the Installed row). The one row() is shown as every page uses it. */
{
  AP.add({ id: 'list-rows', title: 'List rows', use: 'The row every list of mods, plugins, collection entries, versions, updates, checks and locations is built from. Decided: option A, the Installed row. Each configuration below is one page that uses it, drawn by the real page.', approved: 'A',
    configs: ROW_USAGES.map(u => u.label), layout: 'rows', fit: apFit(), options: [
      { name: 'The Installed row, row() (approved)', r: Object.fromEntries(ROW_USAGES.map(u => [u.label, u.html])) }
    ] });
}

/* 2. group header */
{
  const C = ['default', 'folded', 'switch and count', 'drag-disabled (fixed position)', 'with a bar', 'with actions', 'long name', AP_NARROW];
  const head = (setup, sel) => apMods(p => { if (setup) setup(p); }, sel + ' > .sech');
  const g0 = sel => apMods((p, U) => { U.secs.managed = true; }, sel);
  const ph = (h, o = {}) => plHeadVariant('', h, o).html();
  AP.add({ id: 'group-header', title: 'Group header', use: 'The band at the top of each group of rows: its name, fold, switch, count, bar and actions.', configs: C, layout: 'rows', fit: apFit(), decided: 'A', decidedNote: 'the Installed header is the one grpHead(), on every grouped list', options: [
    { name: 'Installed group (sec grp)', r: {
      default: () => head(null, '[data-groupcard]'),
      folded: () => head(p => { apG0(p).open = false; }, '[data-groupcard]'),
      'switch and count': () => head(null, '[data-groupcard]'),
      'with actions': () => head(null, '[data-groupcard]'),
      'long name': () => head(p => { apG0(p).name = AP_LONG; }, '[data-groupcard]'),
      [AP_NARROW]: () => head(null, '[data-groupcard]')
    } },
    { name: 'Collection group (sec grp coll)', r: {
      default: () => AP.pick(apColl('dl'), '.sech'),
      'switch and count': () => AP.pick(apColl('in'), '.sech'),
      'with a bar': () => AP.pick(apColl('dl'), '.sech'),
      'with actions': () => AP.pick(apColl('dl'), '.sech'),
      [AP_NARROW]: () => AP.pick(apColl('dl'), '.sech')
    } },
    { name: 'System group (sysGroup)', r: {
      default: () => g0('.g-managed > .sech'),
      folded: () => apMods((p, U) => { U.secs.managed = false; }, '.g-managed > .sech'),
      'switch and count': () => g0('.g-ttwgrp > .sech'),
      'drag-disabled (fixed position)': () => g0('.g-managed > .sech'),
      [AP_NARROW]: () => g0('.g-managed > .sech')
    } },
    { name: 'One group header (plHead, proposed)', r: {
      default: () => ph({ expandable: true }, { rows: 0 }),
      folded: () => ph({ expandable: true }, { rows: 0 }),
      'switch and count': () => ph({ toggleable: true, expandable: true }, { rows: 0 }),
      'drag-disabled (fixed position)': () => ph({ dragDisabled: true, expandable: true }, { rows: 0 }),
      'with a bar': () => ph({ bar: true, expandable: true }, { rows: 0 }),
      'with actions': () => ph({ actions: true, expandable: true }, { rows: 0 }),
      'long name': () => plList({ cols: PLCOLS, head: { draggable: true, toggleable: true, expandable: true }, groups: [{ name: AP_LONG, rows: [] }] }),
      [AP_NARROW]: () => ph({ draggable: true, toggleable: true, actions: true, expandable: true }, { rows: 0 })
    } }
  ] });
}

/* 3. status labels */
{
  const K = [['done', 'ok', 'Installed'], ['needs attention', 'warn', 'Needs a master'], ['failed', 'err', 'Failed'], ['information', 'info', 'Optional'], ['neutral or off', 'off', 'Disabled'], ['in progress', 'run', 'Installing']];
  const C = [...K.map(k => k[0]), 'long text', 'inside a row'];
  const tg = { ok: 'ok', warn: 'warn', err: 'err', info: 'info', off: '', run: 'acc' }, tgi = { run: 'refresh' };
  const inRow = s => lrowsOf(galRow({ name: 'Iron Sights Aligned', sub: '', cw: '160px', cols: [s] }));
  const make = f => Object.fromEntries([...K.map(([c, k, t]) => [c, () => f(k, t)]), ['long text', () => f('warn', 'Needs Tale of Two Wastelands, which is not installed in this profile')], ['inside a row', () => inRow(f('ok', 'Installed'))]]);
  AP.add({ id: 'status-labels', title: 'Status labels', use: 'How a state is shown next to a name: done, needs attention, failed, off, busy. Count chips (cnt, cntOf) stay for numbers only.', configs: C, decided: 'B', decidedNote: 'a tag with a state draws as status(); plain labels stay quiet tags', options: [
    { name: 'Tag or pill (tag)', r: make((k, t) => tag(t, tg[k], tgi[k])) },
    { name: 'Icon and text (status, also called stt)', r: make((k, t) => status(k, t)) },
    { name: 'Quiet count chip (cnt)', r: make((k, t) => cnt(t, 'gcnt ' + ({ ok: 'ok', warn: 'warn', err: 'err' })[k] || '')) }
  ] });
}

/* 4. card shell: each card's content drawn in each shell */
{
  const CONTENT = {
    'collection content': { icon: 'box', title: 'Beautiful', desc: 'Tale of Two Wastelands with textures, light and weather turned up.', meta: '332 mods · 47.3 GB · Requires TTW', p: .6, label: 'Installed', value: '199 of 332', act: () => btn('Continue', { k: 'primary', act: 'noop', arg: '' }), state: 'running' },
    'catalog content': { icon: 'box', title: 'Wasteland Survival Guide', desc: 'The base New Vegas list: fixes, stability and a few quality-of-life mods.', meta: '96 mods · 6.1 GB', p: 0, label: 'Size', value: '6.1 GB', act: () => btn(null, { verb: 'install', k: 'sec' }), state: 'idle' },
    'job content': { icon: 'dl', title: 'Downloading Beautiful', desc: 'File 120 of 287 · 2.1 GB of 47.3 GB', meta: '4 min left', p: .4, label: 'Downloaded', value: '40 %', act: () => btn('Pause', { k: 'ghost', act: 'noop', arg: '' }), state: 'running' },
    'stat content': { icon: 'bolt', title: 'Average', desc: '', meta: 'Last run, Strip route', p: 1, label: 'Average', value: '74 fps', act: () => '', state: 'done' },
    'long text': { icon: 'box', title: AP_LONG, desc: AP_LONG + '. ' + AP_LONG, meta: '1,204 mods · 120.4 GB · Requires TTW', p: .2, label: AP_LONG, value: '1,204', act: () => btn('Open', { k: 'sec', act: 'noop', arg: '' }), state: 'paused' }
  };
  const C = [...Object.keys(CONTENT), AP_NARROW];
  /* approved: the job card shell. The job content is the gallery's own job card (galJob), at the gallery's width, untouched */
  const asJob = c => jobCard({ kind: c.icon, title: c.title, state: c.state, j: { p: c.p, total: 100, start: Date.now() - 95000 }, bar: { kind: 'build', step: c.meta }, act: c.act(), more: c.desc ? `<div class="muted" style="margin-top:6px">${esc(c.desc)}</div>` : '' });
  const r = Object.fromEntries(C.map(c => [c, () => c === 'job content' ? galJob('running') : asJob(CONTENT[c === AP_NARROW ? 'collection content' : c])]));
  AP.add({ id: 'card-shell', title: 'Card shell', use: 'The box around a self-contained item: a collection, a catalog entry, a running job, a number.', configs: C, layout: 'rows one', fit: c => c === AP_NARROW ? 860 : 1000, decided: 'C', decidedNote: 'the job card shell; the job card itself stays exactly as in the gallery', options: [
    { key: 'C', name: 'Job card (jobCard)', r }
  ] });
}


/* 6. selects */
{
  const C = ['default', 'long value', 'disabled', 'in a settings row'];
  const O = ['Windowed', 'Fullscreen', 'Borderless window that covers the taskbar too'];
  const nat = (v, dis) => `<select class="inp" aria-label="Window mode" data-val="${esc(v)}"${dis ? ' disabled' : ''}>${O.map(o => `<option${o === v ? ' selected' : ''}>${esc(o)}</option>`).join('')}</select>`;
  const hs = (k, v, dis) => hsel('ap-sel-' + k, O, v, () => {}, 'Window mode', dis);
  const row = c => `<div class="gset one"><div class="grow"><span class="gl">Window mode</span><span class="gc">${c}</span></div></div>`;
  const pg = () => AP.pick(pager('ap-pg', 60).html, 'select.fbsel');
  AP.add({ id: 'selects', title: 'Dropdowns', use: 'Picking one value from a short list: window mode, rows per page, a preset.', configs: C, decided: 'B', decidedNote: 'hsel everywhere: game settings, log run, rows per page', options: [
    { name: 'Native select (select.inp)', r: { default: () => nat(O[0]), 'long value': () => nat(O[2]), disabled: () => nat(O[0], true), 'in a settings row': () => row(nat(O[1])) } },
    { name: 'Custom dropdown (hsel)', r: { default: () => hs(1, O[0]), 'long value': () => hs(2, O[2]), disabled: () => hs(3, O[0], true), 'in a settings row': () => row(hs(4, O[1])) } },
    { name: 'Paginator select (fbsel)', r: { default: pg, 'in a settings row': () => row(pg()) } }
  ] });
}



/* 9a. where a page's action sits; 9b. the Run button */
{
  const R = ['idle', 'running', 'disabled', 'next to other actions'];
  const next = h => `<span style="display:inline-flex;gap:8px">${btn('Export', { k: 'ghost', icon: 'dl', act: 'noop', arg: '' })}${h}</span>`;
  const rs = o => runSplit({ label: 'Run benchmark', act: 'noop', menu: 'ap-run-' + (o && o.n || 0), menuTitle: 'Window and settings of the run', ...o });
  AP.add({ id: 'run-button', title: 'Run button with its settings', use: 'Starting a benchmark, a stability run or a LOD build, with the settings of the run one click away.', configs: R, decided: 'A', decidedNote: 'one accent colour, a thin divider', options: [
    { key: 'A', name: 'Split button (runSplit)', r: { idle: () => rs(), running: () => rs({ busy: true, n: 1 }), disabled: () => rs({ dis: true, title: 'No mods enabled', n: 2 }), 'next to other actions': () => next(rs({ n: 3 })) } }
  ] });
}

/* 5. the page bar: every place a bar appears today (A) next to the one pageBar configured for it (B). B is read from the same page. */
{
  const PB = [['Installed', 'mods'], ['Collection detail with tabs', 'colls', () => { UM.open = 'beautiful'; }], ['Collections list', 'colls', () => { UM.open = null; }], ['Load order', 'load'], ['Versions', 'vers'], ['Benchmarks', 'bench'], ['Stability tests', 'stab'], ['LOD', 'far'], ['LOD settings', 'farset'], ['Game settings', 'game'], ['System', 'system'], ['Settings', 'settings'], ['Doctor', 'doctor'], ['Side by side', 'pics']];
  const pgHtml = (page, set) => G.with((S, U) => { U.page = page; if (set) set(); }, () => PAGES[page]());
  const now = r => () => pageTopNow(pgHtml(r[1], r[2])) || AP.na('this page has no bar');
  const one = r => () => pageBar(pageBarFrom(pgHtml(r[1], r[2])));
  AP.add({ id: 'page-bar', title: 'Page bar', use: 'The bar at the top of every page: its title, chips, tabs, actions, and the search and filters of its list. Option A is each page as it is today, with separate header, tab and filter bars; option B is the one page bar, configured for that page from the same content.', configs: PB.map(r => r[0]), layout: 'rows', fit: apFit(1000), decided: 'B', decidedNote: 'list tools float right, the search keeps its bottom line', options: [
    { key: 'B', name: 'One page bar (pageBar), as every page now draws it', r: Object.fromEntries(PB.map(r => [r[0], one(r)])) }
  ] });
}

/* 10. row builders for system, log and location rows */
{
  const C = ['system row: engine and its update', 'log row: time, level, message', 'location row: found', 'location row: missing', 'long text', AP_NARROW];
  const up = () => btn('Update', { k: 'sec', cls: 'sm', icon: 'dl', act: 'noop', arg: '' }), chg = () => btn('Change…', { k: 'sec', cls: 'sm', act: 'noop', arg: '' });
  const D = { sys: ['Engine', '0.21.0 → 0.22.0', status('warn', 'Update available'), up], log: ['14:02:11', 'NVSE: plugin JIP LN loaded with a newer version than expected', status('warn', 'Warning'), () => ''], ok: ['Game folder', 'C:\\Games\\Fallout New Vegas', status('ok', 'Found'), chg], miss: ['Downloads folder', 'D:\\Downloads\\Nexus', status('err', 'Not found'), chg], long: ['Game folder', 'C:\\Users\\Someone\\With A Long Name\\Games\\Steam\\steamapps\\common\\Fallout New Vegas\\Data\\Textures', status('ok', 'Found'), chg] };
  const map = f => ({ [C[0]]: () => f(D.sys), [C[1]]: () => f(D.log), [C[2]]: () => f(D.ok), [C[3]]: () => f(D.miss), [C[4]]: () => f(D.long), [AP_NARROW]: () => f(D.ok) });
  /* the settings row has no builder: the markup Game settings rows use (.gset .grow) */
  const gr = ([a, b, s, act]) => `<div class="gset one"><div class="grow"><span class="gl">${esc(a)}</span><span class="gc"><span class="mono muted" style="overflow:hidden;text-overflow:ellipsis;white-space:nowrap;min-width:0">${esc(b)}</span>${s}${act()}</span></div></div>`;
  AP.add({ id: 'row-builders', title: 'Rows for system, log and location lists', use: 'A labelled row with a value, its state and an action: engine versions, log lines, folders.', configs: C, layout: 'rows', fit: apFit(900), decided: 'A', decidedNote: 'follows the list-row decision: these are the one row()', options: [
    { key: 'A', name: 'List row (row), the approved row', r: map(([a, b, s, act]) => lrowsOf(row({ name: esc(a), sub: `<span class="mono">${esc(b)}</span>`, meta: [s], mw: ['160px'], acts: act(), aw: '120px' }))) }
  ] });
}

/* 11. the manual download stage: approved B, the install card shows the entry that opens the manual download wizard */
{
  const C = ['entry point', 'waiting for a file', 'part done', 'finished'];
  AP.add({ id: 'manual-download-stage', title: 'Manual download without Nexus Premium', use: 'How a person without Premium gets each file of a collection into the Toolbox.', configs: C, layout: 'rows', fit: 900, decided: 'B', decidedNote: 'the install card has no stage of its own', options: [
    { key: 'B', name: 'The manual download wizard', r: { 'entry point': () => G.with((S, U) => { MLS().add = { list: 'beautiful', pid: S.active, stage: 'dl', state: 'hand', hand: true, p: 0 }; }, () => nxcCard()), 'waiting for a file': () => mdwGal({ i: 2, done: 2, state: 'waiting' }), 'part done': () => mdwGal({ i: 5, done: 5 }), finished: () => mdwGal({ step: 'done', done: 10, skip: [10, 11] }) } }
  ] });
}
