/* SPDX-License-Identifier: GPL-3.0-only */
/* PROPOSED: one list. One row grid (plRow) and one group header (plHead), both driven by the same column list.
   Columns are chosen by name; the track widths live in PL_COLS once. Every list in the app is a column list:
     Installed            grip idx name tags ver sw menu chev
     Collection to-download   ico name bar act chev            (header: name | bar + action | fold)
     Collection installed     ico name st ver sw menu
     lrow                 ico name ver act chev
     Load order           grip idx name tags sw
   Gallery-only until the owner picks it; then it moves to src/lists.js and the four old grids go. */
const PL_COLS = { grip: '16px', idx: '30px', cb: '36px', ico: '30px', name: 'minmax(0,1fr)', tags: '190px', ver: '110px', sw: '48px', bar: '170px', st: '120px', act: '130px', menu: '32px', chev: '28px' };
const plTracks = cols => cols.map(c => PL_COLS[c]).join(' ');
const plCell = (c, r, i) => {
  switch (c) {
    case 'grip': return r.gripOff ? '<span class="pl-c"></span>' : `<span class="pl-c grip ${r.gripFixed ? 'fixed' : ''}" ${r.gripFixed ? 'data-tip="Fixed position"' : 'data-grip="mod"'}>${ic('grip', 16)}</span>`;
    case 'idx': return `<span class="pl-c pl-idx muted">${r.idx != null ? r.idx : i + 1}</span>`;
    case 'sw': return `<span class="pl-c pl-sw">${r.sw === null ? '' : sw(r.on !== false, 'noop', '', (r.on !== false ? 'Disable ' : 'Enable ') + r.name, r.locked)}</span>`;
    case 'cb': return `<span class="pl-c">${cbx(!!r.on, 'noop', '', 'Select ' + r.name)}</span>`;
    case 'ico': return `<span class="pl-c pl-ico ${r.ok === false ? 'errc' : 'okc'}">${ic(r.ico || (r.ok === false ? 'err' : 'ok'), 16)}</span>`;
    case 'name': return `<span class="pl-c pl-name"><b>${r.name}</b>${r.sub ? `<span class="muted">${r.sub}</span>` : ''}</span>`;
    case 'tags': return `<span class="pl-c pl-tags">${(r.tags || []).map(t => /^</.test(t) ? t : tag(t)).join('')}</span>`;
    case 'ver': return `<span class="pl-c muted">${r.ver || ''}</span>`;
    case 'bar': return `<span class="pl-c">${r.bar ? segbar(r.bar, r.bar.reduce((a, x) => a + x[1], 0)) : ''}</span>`;
    case 'st': return `<span class="pl-c">${r.st || ''}</span>`;
    case 'act': return `<span class="pl-c pl-act">${r.act || ''}</span>`;
    case 'menu': return `<span class="pl-c">${hmenu ? hmenu() : `<button type="button" class="ib" aria-label="More">${ic('more', 16)}</button>`}</span>`;
    case 'chev': return `<span class="pl-c pl-chev muted">${ic('chev', 16)}</span>`;
  }
  return '';
};
const hmenu = null;
/* one row */
const plRow = (cols, r, i = 0) => `<div class="pl-row ${r.cls || ''} ${r.offInInstalled ? 'pl-off' : ''}" style="--pl:${plTracks(cols)}">${cols.map(c => plCell(c, r, i)).join('')}</div>`;
/* ONE group header. Independent options, each on or off:
     draggable    a drag handle at the far left        dragDisabled  the handle is shown but muted, with the tip "Fixed position" (same indent)
     expandable   a fold chevron at the right end      toggleable    the enabled switch in the switch column, with the "N of M enabled" chip
     actions      a button (g.act) in the right slot and, with g.menu, a vertical menu in the menu column     bar   the shared bar (g.bar) in the centre
   The handle slot is always reserved, so the name sits right after it whatever the options; rows use the same slot, so everything aligns.
   cols is the same column list as the rows; g: { name, count, enabled, bar, act, menu, open }. */
const plHead = (cols, g, o = {}) => {
  const n = cols.length, gi = cols.indexOf('grip') + 1, ni = cols.indexOf('name') + 1, si = cols.indexOf('sw') + 1, mi = cols.indexOf('menu') + 1, fi = cols.lastIndexOf('chev') + 1, nameFrom = gi ? gi + 1 : 1;
  const stop = Math.min(...[si, mi, fi].filter(x => x > ni).concat([n + 1])), mid = stop > ni + 1;
  const chip = cntOf(g.done != null ? g.done : g.enabled != null ? g.enabled : g.count, g.count, g.verb || (o.toggleable ? 'enabled' : 'installed'), { warn: g.enabled != null && o.toggleable && g.enabled < g.count, err: g.failed > 0 });
  const handle = o.draggable ? `<span class="grip" data-grip="group" title="Drag to move the group">${ic('grip', 16)}</span>` : o.dragDisabled ? `<span class="grip fixed" aria-disabled="true" data-tip="Fixed position">${ic('grip', 16)}</span>` : '';
  const act = o.actions && g.act ? g.act : '';
  return `<div class="pl-head" style="--pl:${plTracks(cols)}">${gi ? `<span class="pl-c pl-hh" style="grid-column:${gi}">${handle}</span>` : ''}<span class="pl-hname" style="grid-column:${nameFrom} / ${ni + 1}"><b>${g.name}</b></span>${mid ? `<span class="pl-hmid" style="grid-column:${ni + 1} / ${stop}">${o.bar && g.bar ? segbar(g.bar, g.bar.reduce((a, x) => a + x[1], 0)) : '<span style="flex:1"></span>'}<span class="pl-chipslot">${chip}</span><span class="pl-hact">${act}</span></span>` : ''}${o.toggleable && si ? `<span class="pl-c pl-sw" style="grid-column:${si}">${sw(g.enabled === g.count ? true : g.enabled ? 'mixed' : false, 'noop', '', 'All in ' + g.name)}</span>` : ''}${o.actions && g.menu && mi ? `<span class="pl-c" style="grid-column:${mi}"><button type="button" class="ib" aria-label="${g.name} options">${ic('more', 16)}</button></span>` : ''}${o.expandable ? `<span class="pl-c pl-chev muted" style="grid-column:${fi || n}">${ic(g.open === false ? 'chev' : 'chevd', 16)}</span>` : ''}</div>`;
};
/* one list: groups of rows. cfg: { cols, head: header options, groups: [{ name, count, bar, act, menu, rows }] } */
const plList = cfg => cfg.groups.map(g => `<div class="pl-grp">${plHead(cfg.cols, { ...g, count: g.count != null ? g.count : g.rows.length, enabled: cfg.cols.includes('sw') ? g.rows.filter(r => r.on !== false).length : null }, cfg.head || {})}${g.rows.map((r, i) => plRow(cfg.cols, { ...r, gripOff: cfg.head && !(cfg.head.draggable || cfg.head.dragDisabled), gripFixed: cfg.head && cfg.head.dragDisabled }, i)).join('')}</div>`).join('');
const plHeaderRow = (cols, labels) => !Object.keys(labels).length ? '' : `<div class="pl-row pl-th" style="--pl:${plTracks(cols)}">${cols.map(c => `<span class="pl-c">${labels[c] || ''}</span>`).join('')}</div>`;
const plRows = (...n) => n.map((x, i) => ({ name: x, sub: i % 2 ? 'Fixes the reticle on the stock sights' : '', ver: '3.' + (i + 1), tags: i % 2 ? ['Gameplay'] : ['Fix', 'Texture'], on: i !== 1, locked: i === 2, sw: i === 4 ? null : undefined, ok: i !== 2, st: i === 2 ? stt('err', 'Failed') : stt('ok', 'Installed'), act: i === 2 ? btn('Retry', { k: 'sec', cls: 'sm' }) : '', bar: [['ok', 4 - i, 'Installed'], ['ready', i, 'Not installed']] }));
const plUse = (title, cols, labels, groups, head) => ({ label: 'Proposed: ' + title, wide: true, block: true, opts: 'plList({ cols: [' + cols.join(', ') + '], groups })', html: () => `<div style="width:100%">${plHeaderRow(cols, labels)}${plList({ cols, groups, head })}</div>` });
const PLCOLS = ['grip', 'idx', 'name', 'tags', 'ver', 'sw', 'menu', 'chev'];
const plHeadVariant = (label, head, o = {}) => ({ label, wide: true, block: true, opts: 'plHead(cols, g, ' + JSON.stringify(head) + ')', note: o.note, html: () => plList({ cols: o.cols || PLCOLS.filter(c => (c !== 'sw' || head.toggleable) && (c !== 'menu' || head.actions) && (c !== 'chev' || head.expandable)), head, groups: [{ name: 'Group name', menu: true, act: btn('Download all', { k: 'ghost', cls: 'sm', icon: 'dl' }), bar: [['ok', 12, 'Installed'], ['ready', 8, 'Not installed'], ['fail', 1, 'Failed']], rows: plRows('First row', 'Second row').slice(0, o.rows == null ? 2 : o.rows) }] }) });
G.section('Group header (one component)', [
  plHeadVariant('all options off', {}, { note: 'The handle slot stays reserved, so the name never moves.' }),
  plHeadVariant('draggable', { draggable: true }),
  plHeadVariant('dragDisabled (shown, muted, "Fixed position")', { dragDisabled: true }),
  plHeadVariant('expandable', { expandable: true }),
  plHeadVariant('toggleable (switch + N of M enabled)', { toggleable: true }),
  plHeadVariant('actions (button + menu)', { actions: true }),
  plHeadVariant('bar', { bar: true }),
  plHeadVariant('Installed = draggable + expandable + toggleable + actions', { draggable: true, expandable: true, toggleable: true, actions: true }),
  plHeadVariant('Collection = bar + actions + expandable', { bar: true, actions: true, expandable: true }),
  plHeadVariant('Load order = dragDisabled + expandable (no toggle: enabling lives on Installed)', { dragDisabled: true, expandable: true }, { cols: ['grip', 'idx', 'name', 'tags', 'menu', 'chev'] })
], { group: 'Lists', desc: 'One group header with independent options. The same column list drives the header and the rows, so handle, name, switch, menu and chevron line up.' });
G.section('Proposed: one list', [
  plUse('Installed', PLCOLS, { name: 'Mod', tags: 'Tags', ver: 'Version', sw: 'On' }, [{ name: 'Managed', menu: true, act: btn('Update all', { k: 'ghost', cls: 'sm', icon: 'up' }), rows: plRows('Unofficial Patch', 'Iron Sights Aligned', 'PSRO') }, { name: 'Gameplay', menu: true, rows: plRows('Project Nevada', 'JIP LN NVSE') }], { draggable: true, expandable: true, toggleable: true, actions: true }),
  plUse('collection, To download', ['ico', 'name', 'tags', 'st', 'ver', 'chev'], {}, [{ name: 'Core fixes', done: 12, count: 21, verb: 'downloaded', failed: 1, bar: [['ok', 12, 'Downloaded'], ['ready', 8, 'To download'], ['fail', 1, 'Failed']], act: btn('Download all', { k: 'ghost', cls: 'sm', icon: 'dl' }), rows: plRows('Unofficial Patch', 'Iron Sights Aligned', 'PSRO').map((r, i) => ({ ...r, st: i === 0 ? stt('ok', 'Downloaded') : i === 1 ? stt('dl', 'To download') : stt('fail', 'Failed') })) }], { bar: true, actions: true, expandable: true }),
  plUse('collection, Installed', ['ico', 'name', 'st', 'ver', 'sw', 'menu', 'chev'], { name: 'Mod', st: 'Status', ver: 'Version', sw: 'On' }, [{ name: 'Core fixes', menu: true, rows: plRows('Unofficial Patch', 'Iron Sights Aligned', 'PSRO') }], { expandable: true, toggleable: true, actions: true }),
  plUse('lrow', ['ico', 'name', 'ver', 'act', 'chev'], {}, [{ name: 'Updates', rows: plRows('Unofficial Patch', 'Iron Sights Aligned') }], { expandable: true }),
  plUse('Load order (no switch: plugins are switched on Installed)', ['grip', 'idx', 'name', 'tags', 'act', 'chev'], { name: 'Plugin', tags: 'Masters' }, [{ name: 'Plugins', rows: plRows('FalloutNV.esm', 'DeadMoney.esm', 'Mod.esp').map((r, i) => i === 1 ? { ...r, on: false, offInInstalled: true, tags: [tag('Off in Installed', '', 'off')], act: btn('Show', { k: 'ghost', cls: 'sm', icon: 'ext', act: 'noop', arg: '' }) } : r) }], { dragDisabled: true, expandable: true })
], { group: 'Lists', desc: 'Proposed: one list. A single row grid and a single group header, both driven by a column list. Decision for the owner: pick this, or one of A/B/C.' });
