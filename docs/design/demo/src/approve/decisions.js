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

/* 1. list rows */
{
  const C = ['plain', 'enabled and disabled', 'draggable and drag-disabled', 'expandable, one open', 'with a bar', 'locked group', 'empty group', 'long name', AP_NARROW];
  const instRows = setup => apMods(p => { apOnlyG0(p).open = true; if (setup) setup(p); }, '[data-groupcard]');
  const pl = (cols, groups, head = {}) => `<div style="width:100%">${plList({ cols, groups, head })}</div>`;
  const R = (...n) => plRows(...n);
  AP.add({ id: 'list-rows', title: 'List rows', use: 'The row every list of mods, plugins, collection entries and updates is built from.', configs: C, layout: 'rows', fit: apFit(), options: [
    { name: 'Installed rows (.mrow)', r: {
      plain: () => instRows(),
      'enabled and disabled': () => instRows(p => { apG0mods(p)[1].on = false; }),
      'draggable and drag-disabled': () => instRows() + apMods((p, U) => { U.secs.managed = true; }, '.g-managed'),
      'expandable, one open': () => G.with((S, U) => { U.open = { [apG0mods(P())[0].id]: true }; }, () => instRows()),
      'locked group': () => apMods((p, U) => { U.secs.managed = true; }, '.g-managed'),
      'empty group': () => apMods(null, apGrp('gal-empty')),
      'long name': () => { const p = P(), id = apG0mods(p)[0].id; return apCatName(id, AP_LONG, () => instRows()); },
      [AP_NARROW]: () => instRows()
    } },
    { name: 'Collection rows (To download, and B2 Installed with switches)', r: {
      plain: () => apColl('dl'),
      'enabled and disabled': () => apColl('in'),
      'with a bar': () => apColl('dl'),
      [AP_NARROW]: () => apColl('dl')
    } },
    { name: 'Generic rows (lrow)', r: {
      plain: () => lrowsOf(grow(), grow({ name: 'PSRO', sub: '' }), grow({ name: 'JIP LN NVSE', sub: '' })),
      'enabled and disabled': () => lrowsOf(grow({ name: 'Enabled' }), grow({ name: 'Disabled', cls: 'dis', cols: ['<span class="muted">off</span>'] })),
      'expandable, one open': () => lrowsOf(`<div class="mrow">${grow({ name: 'Collapsed row', chev: true, open: false, cls: 'click' })}</div>`, `<div class="mrow open">${grow({ name: 'Expanded row', chev: true, open: true, cls: 'click' })}<div class="mdet" style="display:block;padding-left:48px"><div class="muted">What’s new</div><div>Fix · the reticle sits on the stock sights</div></div></div>`),
      'with a bar': () => lrowsOf(grow({ name: 'Core fixes', sub: '', cw: '200px', cols: [segbar([['ok', 12, 'Installed'], ['ready', 8, 'Not installed']], 20)] })),
      'long name': () => lrowsOf(grow({ name: AP_LONG })),
      [AP_NARROW]: () => lrowsOf(grow(), grow({ name: 'PSRO', sub: '' }))
    } },
    { name: 'One list (plRow, proposed)', r: {
      plain: () => pl(PLCOLS, [{ name: 'Fixes', rows: R('Unofficial Patch', 'Iron Sights Aligned', 'PSRO').map(r => ({ ...r, on: true, locked: false })) }]),
      'enabled and disabled': () => pl(PLCOLS, [{ name: 'Fixes', rows: R('Enabled', 'Disabled') }], { toggleable: true }),
      'draggable and drag-disabled': () => pl(PLCOLS, [{ name: 'Draggable', rows: R('Unofficial Patch') }], { draggable: true }) + pl(PLCOLS, [{ name: 'Fixed position', rows: R('FalloutNV.esm') }], { dragDisabled: true }),
      'expandable, one open': () => pl(PLCOLS, [{ name: 'Fixes', rows: R('Unofficial Patch', 'Iron Sights Aligned') }], { expandable: true }),
      'with a bar': () => pl(['ico', 'name', 'bar', 'act', 'chev'], [{ name: 'Core fixes', bar: [['ok', 12, 'Installed'], ['ready', 8, 'Not installed']], rows: R('Unofficial Patch', 'Iron Sights Aligned') }], { bar: true }),
      'locked group': () => pl(PLCOLS, [{ name: 'Built into the engine', rows: R('xNVSE', 'JIP LN', 'Engine fixes').map(r => ({ ...r, on: true, locked: true })) }], { dragDisabled: true, toggleable: true }),
      'empty group': () => pl(PLCOLS, [{ name: 'Empty group', count: 0, rows: [] }], { draggable: true }),
      'long name': () => pl(PLCOLS, [{ name: 'Fixes', rows: R(AP_LONG, 'PSRO') }]),
      [AP_NARROW]: () => pl(PLCOLS, [{ name: 'Fixes', rows: R('Unofficial Patch', 'Iron Sights Aligned', 'PSRO') }], { draggable: true, toggleable: true })
    } }
  ] });
}

/* 2. group header */
{
  const C = ['default', 'folded', 'switch and count', 'drag-disabled (fixed position)', 'with a bar', 'with actions', 'long name', AP_NARROW];
  const head = (setup, sel) => apMods(p => { if (setup) setup(p); }, sel + ' > .sech');
  const g0 = sel => apMods((p, U) => { U.secs.managed = true; }, sel);
  const ph = (h, o = {}) => plHeadVariant('', h, o).html();
  AP.add({ id: 'group-header', title: 'Group header', use: 'The band at the top of each group of rows: its name, fold, switch, count, bar and actions.', configs: C, layout: 'rows', fit: apFit(), options: [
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
  const inRow = s => lrowsOf(grow({ name: 'Iron Sights Aligned', sub: '', cw: '160px', cols: [s] }));
  const make = f => Object.fromEntries([...K.map(([c, k, t]) => [c, () => f(k, t)]), ['long text', () => f('warn', 'Needs Tale of Two Wastelands, which is not installed in this profile')], ['inside a row', () => inRow(f('ok', 'Installed'))]]);
  AP.add({ id: 'status-labels', title: 'Status labels', use: 'How a state is shown next to a name: done, needs attention, failed, off, busy. Count chips (cnt, cntOf) stay for numbers only.', configs: C, options: [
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
  const each = f => Object.fromEntries(C.map(c => [c, () => f(CONTENT[c === AP_NARROW ? 'collection content' : c])]));
  /* the collection card has no builder of its own: drawn with the page's markup (lists.js, the crow) from the same fields */
  const crow = c => `<div class="crows"><div class="crow"><span class="cico">${ic(c.icon, 26)}</span><div class="cinfo"><div class="cnm">${esc(c.title)}</div>${c.desc ? `<div class="sub">${esc(c.desc)}</div>` : ''}<div class="cmeta muted">${esc(c.meta)}</div></div><div class="cstate"><div class="cbar">${jbar({ p: c.p, total: 100, segs: [['ok', Math.round(c.p * 100)]] }, '', '', null, { bare: true, still: true })}<span class="muted cn">${esc(c.value)}</span></div></div><span class="cact">${c.act()}</span></div></div>`;
  AP.add({ id: 'card-shell', title: 'Card shell', use: 'The box around a self-contained item: a collection, a catalog entry, a running job, a number. One shell for all, or deliberately different ones.', configs: C, layout: 'rows', fit: c => c === AP_NARROW ? 860 : 640, options: [
    { name: 'Collection card (crow)', r: each(crow) },
    { name: 'Catalog card (catCard)', r: each(c => `<div class="pcards" style="grid-template-columns:1fr">${catCard({ icon: c.icon, title: esc(c.title), desc: esc(c.desc), meta: esc(c.meta), action: c.act() })}</div>`) },
    { name: 'Job card (jobCard)', r: each(c => jobCard({ kind: c.icon, title: c.title, state: c.state, j: { p: c.p, total: 100, start: Date.now() - 95000 }, act: c.act(), more: c.desc ? `<div class="muted" style="margin-top:6px">${esc(c.desc)}</div>` : '' })) },
    { name: 'Stat tile (statTile)', r: each(c => statTiles([[esc(c.label), esc(c.value)], ['', esc(c.meta)]])) }
  ] });
}

/* 5. searches */
{
  const C = ['empty', 'with a query', 'in a narrow slot (200px)', 'in a 860 window bar'];
  const slot = h => `<div style="width:200px">${h}</div>`;
  const top = () => G.with((S, U) => { U.play = null; U.run = null; }, () => AP.pick(topHTML(), '.srchbtn'));
  const fb = q => { fbGet('ap-s', { s: 'name' }).q = q; return AP.pick(fbar('ap-s', { ph: 'Search mods', label: 'Search mods' }), '.srch'); };
  AP.add({ id: 'searches', title: 'Search fields', use: 'Where a person types to find something: the whole app, a list, a log.', configs: C, fit: c => c === C[3] ? 860 : 0, options: [
    { name: 'Ghost button (top bar)', r: { empty: top, 'in a narrow slot (200px)': () => slot(top()), 'in a 860 window bar': () => `<div class="bar" style="justify-content:flex-end">${top()}</div>` } },
    { name: 'Square on the list header divider (filter bar)', r: { empty: () => fb(''), 'with a query': () => fb('texture'), 'in a narrow slot (200px)': () => slot(fb('')), 'in a 860 window bar': () => `<div class="bar">${fb('')}</div>` } },
    { name: 'Compact field (srch)', r: { empty: () => srch('Search', 'Search', '', 'noop', 'ap-c1'), 'with a query': () => srch('Search', 'Search', 'texture', 'noop', 'ap-c2'), 'in a narrow slot (200px)': () => slot(srch('Search', 'Search', '', 'noop', 'ap-c3')), 'in a 860 window bar': () => `<div class="bar">${srch('Search', 'Search', '', 'noop', 'ap-c4')}</div>` } }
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
  AP.add({ id: 'selects', title: 'Dropdowns', use: 'Picking one value from a short list: window mode, rows per page, a preset.', configs: C, options: [
    { name: 'Native select (select.inp)', r: { default: () => nat(O[0]), 'long value': () => nat(O[2]), disabled: () => nat(O[0], true), 'in a settings row': () => row(nat(O[1])) } },
    { name: 'Custom dropdown (hsel)', r: { default: () => hs(1, O[0]), 'long value': () => hs(2, O[2]), disabled: () => hs(3, O[0], true), 'in a settings row': () => row(hs(4, O[1])) } },
    { name: 'Paginator select (fbsel)', r: { default: pg, 'in a settings row': () => row(pg()) } }
  ] });
}

/* 7. tab rows */
{
  const C = ['as used on its page', 'with counts', 'with an attention dot', 'many tabs', AP_NARROW];
  const T3 = [['h', 'History'], ['s', 'Settings'], ['r', 'Routes']], T8 = ['Overview', 'To download', 'Not installed', 'Installed', 'Manual', 'Installer choices', 'Run log', 'Settings'].map((t, i) => ['t' + i, t]);
  const ut = (key, tabs, n) => AP.pick(utabs(key, tabs.map(([id, l], i) => [id, l, n ? n[i] : 0, ''])), '.utabs');
  const coll = () => G.with((S, U) => { U.page = 'colls'; UM.open = 'beautiful'; }, () => AP.pick(PAGES.colls(), '.utabs'));
  AP.add({ id: 'tab-rows', title: 'Tab rows', use: 'Switching between views of one page: a collection’s lists, the benchmark history and settings.', configs: C, fit: apFit(900), layout: 'rows', options: [
    { name: 'Collection tabs (counts kept off the tab)', r: { 'as used on its page': coll, 'many tabs': coll, [AP_NARROW]: coll } },
    { name: 'Page tabs (utabs, counts and dots)', r: { 'as used on its page': () => ut('ap-t1', T3), 'with counts': () => ut('ap-t2', T3, [12, 0, 3]), 'with an attention dot': () => G.notes([{ nav: 'bench', sev: 'warn', text: 'A route failed', tab: 'ap-t3:r' }], () => ut('ap-t3', T3)), 'many tabs': () => ut('ap-t4', T8), [AP_NARROW]: () => ut('ap-t5', T8) } },
    { name: 'Segmented tabs (seg)', r: { 'as used on its page': () => seg([['ui', 'Options'], ['ini', 'INI files']], 'ui', 'noop', 'Views'), 'many tabs': () => seg(T8, 't0', 'noop', 'Views'), [AP_NARROW]: () => seg(T8, 't0', 'noop', 'Views') } }
  ] });
}

/* 8. log search bar */
{
  const C = ['search only', 'with a filter', 'with a count', 'with a query', AP_NARROW];
  const lb = (k, extra, q) => { if (q) fbGet(k).q = q; return `<div class="bar" style="margin:0">${fbar(k, { ph: 'Search the log', label: 'Search the log' })}${extra || ''}</div>`; };
  const sw1 = `<label class="tgl" style="margin-left:auto"><span>Warnings only</span>${sw(false, 'noop', '', 'Warnings only')}</label>`;
  const fb = (k, o, q) => { if (q) fbGet(k).q = q; return fbar(k, { ph: 'Search the log', label: 'Search the log', ...o }); };
  const chips = { chips: [['all', 'All'], ['warn', 'Warnings'], ['err', 'Errors']] };
  AP.add({ id: 'log-search-bar', title: 'Search bar above a log or list', use: 'The strip above a log or list that holds its search, filters and count.', configs: C, layout: 'rows', fit: apFit(900), options: [
    { name: 'Plain bar with a switch (.bar)', r: { 'search only': () => lb('ap-l1'), 'with a filter': () => lb('ap-l2', sw1), 'with a query': () => lb('ap-l4', sw1, 'NVSE'), [AP_NARROW]: () => lb('ap-l5', sw1) } },
    { name: 'List header bar (fbar)', r: { 'search only': () => fb('ap-f1', {}), 'with a filter': () => fb('ap-f2', chips), 'with a count': () => fb('ap-f3', { ...chips, count: [212, 1480], noun: 'line' }), 'with a query': () => fb('ap-f4', { ...chips, count: [3, 1480], noun: 'line' }, 'NVSE'), [AP_NARROW]: () => fb('ap-f5', { ...chips, count: [212, 1480], noun: 'line' }) } }
  ] });
}

/* 9a. where a page's action sits; 9b. the Run button */
{
  const C = ['one action', 'two actions', 'disabled action', AP_NARROW];
  const a1 = () => btn('Update all', { k: 'primary', icon: 'dl', act: 'noop', arg: '' }), a2 = () => btn('Check now', { k: 'sec', icon: 'refresh', act: 'noop', arg: '' }) + a1(), a3 = () => btn('Update all', { k: 'primary', icon: 'dl', dis: true, title: 'Nothing to update' });
  const tabs = (k, a) => utabs(k, [['u', 'Updates', 0, ''], ['f', 'Folders', 0, '']]).replace(/<\/div>$/, `<span class="tabact">${a}</span></div>`);
  const fl = (id, a) => field({ id, label: 'Engine', value: '0.21.0 · up to date', mono: true, trail: a });
  AP.add({ id: 'header-actions', title: 'Where a page’s action sits', use: 'A page or panel’s main action: at the end of its tab row, or at the end of the field it acts on.', configs: C, layout: 'rows', fit: apFit(900), options: [
    { name: 'At the end of the tab row (tabact)', r: { 'one action': () => tabs('ap-h1', a1()), 'two actions': () => tabs('ap-h2', a2()), 'disabled action': () => tabs('ap-h3', a3()), [AP_NARROW]: () => tabs('ap-h4', a2()) } },
    { name: 'Trailing the field it acts on (field trail)', r: { 'one action': () => fl('ap-hf1', a1()), 'two actions': () => fl('ap-hf2', a2()), 'disabled action': () => fl('ap-hf3', a3()), [AP_NARROW]: () => fl('ap-hf4', a2()) } }
  ] });
  const R = ['idle', 'running', 'disabled', 'next to other actions'];
  const split = o => `<span class="pacts split">${btn('Run benchmark', { k: 'primary', icon: 'play', act: 'noop', arg: '', ...o })}${btn('', { k: 'sec', cls: 'icon', icon: 'chevd', title: 'Window and settings of the run', dis: o && o.dis })}</span>`;
  const one = o => `<span class="pacts">${btn('Run benchmark', { k: 'primary', icon: 'play', act: 'noop', arg: '', ...o })}${btn('', { k: 'ghost', cls: 'icon', icon: 'more', title: 'Window and settings of the run' })}</span>`;
  const next = h => `<span style="display:inline-flex;gap:8px">${btn('Export', { k: 'ghost', icon: 'dl', act: 'noop', arg: '' })}${h}</span>`;
  AP.add({ id: 'run-button', title: 'Run button with its settings', use: 'Starting a benchmark or a stability run, with the window and settings of the run one click away.', configs: R, options: [
    { name: 'Split button (Run and a dropdown)', r: { idle: () => split(), running: () => split({ busy: true }), disabled: () => split({ dis: true, title: 'No mods enabled' }), 'next to other actions': () => next(split()) } },
    { name: 'Single button and a ⋮ menu', r: { idle: () => one(), running: () => one({ busy: true }), disabled: () => one({ dis: true, title: 'No mods enabled' }), 'next to other actions': () => next(one()) } }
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
  AP.add({ id: 'row-builders', title: 'Rows for system, log and location lists', use: 'A labelled row with a value, its state and an action: engine versions, log lines, folders.', configs: C, layout: 'rows', fit: apFit(900), options: [
    { name: 'Generic row (listRow)', r: map(([a, b, s, act]) => lrowsOf(listRow({ name: esc(a), sub: `<span class="mono">${esc(b)}</span>`, cols: [s], cw: '160px', action: act() }))) },
    { name: 'Settings row (.grow)', r: map(gr) },
    { name: 'Location row (locRow)', r: map(([a, b, s, act]) => `<div class="rows">${locRow(esc(a), esc(b), s, act())}</div>`) }
  ] });
}

/* 11. the manual download stage */
{
  const C = ['entry point', 'waiting for a file', 'part done', 'finished'];
  const card = (stage, state, p) => G.with((S, U) => { MLS().add = { list: 'beautiful', pid: S.active, stage, state, hand: true, p: p || 0 }; }, () => nxcCard());
  AP.add({ id: 'manual-download-stage', title: 'Manual download without Nexus Premium', use: 'How a person without Premium gets each file of a collection into the Toolbox.', configs: C, layout: 'rows', fit: 900, options: [
    { name: 'A stage of the install card (nxcCard)', r: { 'entry point': () => card('dl', 'hand'), 'part done': () => card('dl', 'hand'), finished: () => card('install', 'running', .2) } },
    { name: 'The manual download wizard', r: { 'entry point': () => { const L = mlBeautiful(); return mdwBar(L, mlCounts(L, P())); }, 'waiting for a file': () => mdwGal({ i: 2, done: 2, state: 'waiting' }), 'part done': () => mdwGal({ i: 5, done: 5 }), finished: () => mdwGal({ step: 'done', done: 10, skip: [10, 11] }) } }
  ] });
}
