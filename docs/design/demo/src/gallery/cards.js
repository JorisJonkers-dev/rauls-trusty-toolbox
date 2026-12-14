/* SPDX-License-Identifier: GPL-3.0-only */
/* one collection card from the live page, with its switch forced to a state */
function galCrow(id, on) {
  const L = mlGet(id), keep = [L.name, L.desc];
  try {
    return G.with((S, U) => {
      U.page = 'colls'; UM.open = null; const p = P();
      if (on === 'part') { L.name = 'Beautiful: the full Tale of Two Wastelands look, with every texture pack'; L.desc = 'Tale of Two Wastelands with textures, light and weather turned up, and the night sky from the Capital Wasteland.'; }
      L.mods.forEach((m, i) => { const pm = mlProfMod(p, m); if (pm) pm.on = on === 'part' ? i % 2 === 0 : !!on; });
    }, () => { const h = PAGES.colls(), a = h.indexOf('<div class="crow'); if (a < 0) return h; let d = 0; const re = /<div\b|<\/div>/g; re.lastIndex = a; let m; while ((m = re.exec(h))) { d += m[0] === '</div>' ? -1 : 1; if (!d) return `<div class="crows">${h.slice(a, m.index + 6)}</div>`; } return h; });
  } finally { [L.name, L.desc] = keep; }
}
const galCat = (...ix) => `<div class="pcards">${ix.map(i => { const c = ML_CATALOG[i]; return catCard({ icon: 'box', title: esc(c.name), desc: esc(c.desc), meta: `${plural(c.mods, 'mod')} · ${c.gb} GB${c.ttw ? ' · TTW' : ''}`, action: i === 0 ? status('ok', 'Installed') : btn(null, { verb: 'install', k: 'sec' }), done: i === 0 }); }).join('')}</div>`;
/* the approved job card (cb882b69): header row with the kind icon, title, state and one action, then the bar with its left, centre and right labels */
const galJob = st => jobCard({ kind: 'dl', title: 'Downloading Beautiful', state: st, j: { p: { idle: 0, running: .4, paused: .4, failed: .55, done: 1 }[st], total: 40, start: Date.now() - 95000, tot: 240 },
    stateText: st === 'failed' ? 'Key removed' : null,
    bar: st === 'idle' ? { kind: 'download', left: '40 files', centre: '', right: '9.6 GB · starts when the install before it ends' } : st === 'done' ? { kind: 'download', left: '40 of 40 files', right: '9.6 GB · checked' } : { kind: 'download', item: 'Frontier Signs', left: undefined, right: s => ['3.8 of 9.6 GB', st === 'running' ? '12 MB/s' : '', s.etaText].filter(Boolean).join(' · ') },
    act: st === 'running' ? btn('Cancel', { k: 'ghost' }) : st === 'paused' ? btn('Resume', { k: 'sec', icon: 'play' }) : st === 'failed' ? btn('Details', { k: 'ghost' }) : '' });
G.section('Cards and banners', [
  { label: 'collection card: enabled, installed', wide: true, block: true, html: () => galCrow('beautiful', true), opts: 'icon | name, one description line, one meta line | state | switch + one action', note: 'Every text is one line: an ellipsis, the full text on hover. The whole card opens the collection; the switch enables or disables its mods.' },
  { label: 'collection card: disabled', wide: true, block: true, html: () => galCrow('beautiful', false) },
  { label: 'collection card: partly installed, long name and description', wide: true, block: true, html: () => galCrow('beautiful', 'part') },
  { label: 'Enable dialog (from the switch)', block: true, html: () => galDlg({ t: 'collOn', id: 'beautiful', mode: 'only' }), note: 'Disabling asks nothing: the toast has Undo.' },
  { label: 'catalog card, real size', wide: true, block: true, html: () => `<div class="catgrid" style="max-width:420px">${galCat(0)}</div>`, opts: 'catCard({ icon, title, desc, meta, action, done })' },
  { label: 'catalog cards, as the catalog modal lays them out', wide: true, block: true, html: () => `<div class="catgrid">${galCat(0, 1, 2)}</div>`, note: 'The modal’s grid: as many 300 px columns as fit, three at full width.' },
  { label: 'stat tiles (statTiles)', wide: true, block: true, html: () => statTiles([['Average', '74 fps', 'okc'], ['1 % low', '47 fps'], ['To download', '287', 'warnc'], ['Failed', '2', 'errc']]), opts: "statTiles([[label, value, cls]])" },
  { label: 'notice: info', wide: true, block: true, opts: 'notice(kind, text, { act?, details?, title?, copy? })', html: () => notice('info', 'Watching your Downloads folder for the files you get yourself', { act: btn('Stop watching', { k: 'ghost' }), details: 'A file is used when its name, size and checksum match the one the collection names. Files that do not match are left where they are.' }), note: 'One line: icon, one short sentence, Details, at most one action. The sentence ends in an ellipsis when it does not fit; hover shows it all.' },
  { label: 'notice: warning', wide: true, block: true, html: () => notice('warn', 'Nexus limit reached: the Toolbox continues at 14:32', { act: btn('Check again', { k: 'sec' }), details: 'Nexus allows a set number of downloads per hour. The Toolbox waits and goes on by itself, in about 38 min. 12 of 40 are downloaded.' }) },
  { label: 'notice: error', wide: true, block: true, html: () => notice('err', 'The Nexus key was removed: 28 files are left to download', { act: btn('Download manually', { k: 'sec' }), details: '12 of 40 are downloaded. For the rest, open each mod page and download the file yourself; the Toolbox picks it up from your Downloads folder.', copy: 'nxend' }) },
  { label: 'notice: error, long sentence in a narrow space', wide: true, block: true, html: () => `<div style="max-width:420px">${notice('err', 'Not enough space to go on: Frontier Signs requires 2.4 GB and 0.8 GB are free', { act: btn('Free up space…', { k: 'sec' }), details: 'Free some space on the storage drive, then try again. 17 of 40 are installed.' })}</div>` },
  { label: 'notice: success', wide: true, block: true, html: () => notice('ok', '40 files downloaded and checked', { act: btn('Install…', { k: 'sec', icon: 'dl' }) }) },
  { label: 'Details dialog (from a notice)', wide: true, block: true, note: 'The title is the notice’s sentence up to its colon. Secondary actions (Discard, Done) live here, next to Copy details and Open log.', html: () => { notice('err', 'The Nexus key was removed: 28 files are left to download', { id: 'galn', details: '12 of 40 are downloaded. For the rest, open each mod page and download the file yourself; the Toolbox picks it up from your Downloads folder.', copy: 'nxend' }); return galDlg({ t: 'notice', id: 'galn' }); } },
  ...['idle', 'running', 'paused', 'failed', 'done'].map(st => ({ label: `job card: ${st}`, wide: true, block: true, html: () => galJob(st), opts: st === 'idle' ? "jobCard({ kind, title, state, stateText?, j, bar: { kind, left, centre, right, item, size, step }, act?, more? })" : undefined, oneOff: st === 'running' ? 'Collections (download and install runs)' : undefined }))
], { group: 'Containers' });
G.section('Dialogs', [
  { label: 'small confirm', block: true, html: () => galDlg({ t: 'confirm', title: 'Stop the LOD build?', text: 'The LOD you had stays in place.', ok: 'Stop build', act: 'noop', arg: '' }) },
  { label: 'confirm, danger', block: true, html: () => galDlg({ t: 'confirm', title: 'Delete “Beautiful”?', text: 'This removes the profile and its versions.', ok: 'Delete', act: 'noop', arg: '', danger: true }) },
  { label: 'name dialog', block: true, html: () => galDlg({ t: 'name', title: 'Rename the group', v: 'Fixes', ok: 'Rename', kind: 'grpRename', extra: '' }) },
  { label: 'key modal (Nexus)', block: true, html: () => galDlg({ t: 'ml', k: 'key' }) },
  { label: 'Connect Nexus to download', block: true, html: () => galDlg({ t: 'ml', k: 'dlkey', scope: 'all' }) },
  { label: 'catalog (full width)', wide: true, block: true, html: () => galDlg({ t: 'ml', k: 'catalog' }) },
  { label: 'open live', html: () => btn('Open the catalog', { k: 'sec', act: 'mlCatalog', arg: '' }) + btn('Open a confirm', { k: 'sec', act: 'farCancel', arg: '' }), note: 'The real scrim, focus handling and Escape.' }
], { group: 'Containers', min: '500px' });
G.section('Filter bar, paginator, tooltip, toast', [
  { label: 'filter bar: search + chips + count', wide: true, block: true, html: () => fbar('gal-f1', { ph: 'Search mods', chips: [['all', 'All', 15], ['on', 'Enabled', 10], ['off', 'Disabled', 5]], count: [15, 15], noun: 'mod' }) },
  { label: 'column header row: sortable columns', wide: true, block: true, opts: 'shead(key, [{ id, label, sort: true }])', note: 'Sorting is on the header row, never in the filter bar. A click cycles ascending, then descending; both arrows are muted while idle.', html: () => shead('gal-f2', [{ id: 'name', label: 'Mod', sort: true }, { id: 'state', label: 'State', sort: true }, { label: 'Version' }], { style: 'padding:0 8px' }) },
  { label: 'filter bar: dropdown filters + count', wide: true, block: true, html: () => fbar('gal-f3', { search: false, sels: [['p', 'Profile', [['all', 'All profiles'], ['b', 'Beautiful']]], ['v', 'Version', [['all', 'All versions'], ['v1', 'Wasteland Flora Overhaul enabled', 'current'], ['v0', 'First version']]]], count: [60, 60], noun: 'run' }) },
  { label: 'filter bar: search only', block: true, html: () => fbar('gal-f4', { ph: 'Search the log', label: 'Search the log' }) },
  { label: 'paginator: first page', wide: true, block: true, html: () => pager('gal-p1', 140, 10).html },
  { label: 'paginator: middle (ellipsis)', wide: true, block: true, html: () => { U.pg = U.pg || {}; (U.pg['gal-p2'] = U.pg['gal-p2'] || { p: 4, n: 10 }); return pager('gal-p2', 400, 10).html; } },
  { label: 'tooltip', html: () => `<button type="button" class="btn sec" data-tip="A short helpful hint">Hover me</button><button type="button" class="btn sec" data-tip="Clips inside the window at the left edge" data-tipx="l">Left edge</button>` },
  { label: 'toast (live)', html: () => btn('Show a toast', { k: 'sec', act: 'galToast', arg: '' }) + btn('Toast with Undo', { k: 'sec', act: 'galToastU', arg: '' }) }
], { group: 'Containers' });
A.galToast = () => toast('Saved. You can undo this.'); A.galToastU = () => toast('Mod disabled', true);
