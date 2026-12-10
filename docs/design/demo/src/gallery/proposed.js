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
    case 'grip': return `<span class="pl-c grip" data-grip="mod">${ic('grip', 16)}</span>`;
    case 'idx': return `<span class="pl-c pl-idx muted">${r.idx != null ? r.idx : i + 1}</span>`;
    case 'sw': return `<span class="pl-c pl-sw">${r.sw === null ? '' : sw(r.on !== false, 'noop', '', (r.on !== false ? 'Disable ' : 'Enable ') + r.name, r.locked)}</span>`;
    case 'cb': return `<span class="pl-c">${cbx(!!r.on, 'noop', '', 'Select ' + r.name)}</span>`;
    case 'ico': return `<span class="pl-c pl-ico ${r.ok === false ? 'errc' : 'okc'}">${ic(r.ico || (r.ok === false ? 'err' : 'ok'), 16)}</span>`;
    case 'name': return `<span class="pl-c pl-name"><b>${r.name}</b>${r.sub ? `<span class="muted">${r.sub}</span>` : ''}</span>`;
    case 'tags': return `<span class="pl-c pl-tags">${(r.tags || []).map(t => tag(t)).join('')}</span>`;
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
const plRow = (cols, r, i = 0) => `<div class="pl-row ${r.cls || ''}" style="--pl:${plTracks(cols)}">${cols.map(c => plCell(c, r, i)).join('')}</div>`;
/* one group header. cols: the same list; g: { name, count, bar, act, open }. The name spans up to the name column, the middle holds bar and action, the last column folds. */
const plHead = (cols, g) => {
  const n = cols.length, ni = cols.indexOf('name') + 1, last = n, mid = ni + 1 <= last - 1, chip = g.enabled != null ? cnt(`${g.enabled} of ${g.count} enabled`, g.enabled < g.count ? 'warn' : '') : cnt(g.count);
  return `<div class="pl-head" style="--pl:${plTracks(cols)}"><span class="pl-hname" style="grid-column:1 / ${ni + 1}">${cols.includes('grip') ? `<span class="grip">${ic('grip', 16)}</span>` : ''}<b>${g.name}</b></span>${mid ? `<span class="pl-hmid" style="grid-column:${ni + 1} / ${last}">${g.bar ? segbar(g.bar, g.bar.reduce((a, x) => a + x[1], 0)) : '<span style="flex:1"></span>'}<span class="pl-hact">${g.act || ''}</span>${chip}</span>` : ''}<span class="pl-c pl-chev muted" style="grid-column:${last}">${ic(g.open === false ? 'chev' : 'chevd', 16)}</span></div>`;
};
/* one list: groups of rows. cfg: { cols, groups: [{ name, count, bar, act, rows }] } */
const plList = cfg => cfg.groups.map(g => `<div class="pl-grp">${plHead(cfg.cols, { ...g, count: g.count != null ? g.count : g.rows.length, enabled: cfg.cols.includes('sw') ? g.rows.filter(r => r.on !== false).length : null })}${g.rows.map((r, i) => plRow(cfg.cols, r, i)).join('')}</div>`).join('');
const plHeaderRow = (cols, labels) => !Object.keys(labels).length ? '' : `<div class="pl-row pl-th" style="--pl:${plTracks(cols)}">${cols.map(c => `<span class="pl-c">${labels[c] || ''}</span>`).join('')}</div>`;
const plRows = (...n) => n.map((x, i) => ({ name: x, sub: i % 2 ? 'Fixes the reticle on the stock sights' : '', ver: '3.' + (i + 1), tags: i % 2 ? ['Gameplay'] : ['Fix', 'Texture'], on: i !== 1, locked: i === 2, sw: i === 4 ? null : undefined, ok: i !== 2, st: i === 2 ? stt('err', 'Failed') : stt('ok', 'Installed'), act: i === 2 ? btn('Retry', { k: 'sec', cls: 'sm' }) : '', bar: [['ok', 4 - i, 'Installed'], ['ready', i, 'Not installed']] }));
const plUse = (title, cols, labels, groups) => ({ label: 'Proposed: ' + title, wide: true, block: true, opts: 'plList({ cols: [' + cols.join(', ') + '], groups })', html: () => `<div style="width:100%">${plHeaderRow(cols, labels)}${plList({ cols, groups })}</div>` });
G.section('Proposed: one list', [
  plUse('Installed', ['grip', 'idx', 'name', 'tags', 'ver', 'sw', 'menu', 'chev'], { name: 'Mod', tags: 'Tags', ver: 'Version', sw: 'On' }, [{ name: 'Managed', rows: plRows('Unofficial Patch', 'Iron Sights Aligned', 'PSRO') }, { name: 'Gameplay', rows: plRows('Project Nevada', 'JIP LN NVSE') }]),
  plUse('collection, To download', ['ico', 'name', 'bar', 'act', 'chev'], {}, [{ name: 'Core fixes', bar: [['ok', 12, 'Installed'], ['ready', 8, 'Not installed'], ['fail', 1, 'Failed']], act: btn('Download all', { k: 'sec', cls: 'sm' }), rows: plRows('Unofficial Patch', 'Iron Sights Aligned') }]),
  plUse('collection, Installed', ['ico', 'name', 'st', 'ver', 'sw', 'menu'], { name: 'Mod', st: 'Status', ver: 'Version' }, [{ name: 'Core fixes', rows: plRows('Unofficial Patch', 'Iron Sights Aligned', 'PSRO') }]),
  plUse('lrow', ['ico', 'name', 'ver', 'act', 'chev'], {}, [{ name: 'Updates', rows: plRows('Unofficial Patch', 'Iron Sights Aligned') }]),
  plUse('Load order', ['grip', 'idx', 'name', 'tags', 'sw'], { name: 'Plugin', tags: 'Masters' }, [{ name: 'Plugins', rows: plRows('FalloutNV.esm', 'DeadMoney.esm', 'Mod.esp') }])
], { group: 'Lists', desc: 'Proposed: one list. A single row grid and a single group header, both driven by a column list. Each use case below is the same two functions with different options. Decision for the owner: pick this, or one of A/B/C.' });
