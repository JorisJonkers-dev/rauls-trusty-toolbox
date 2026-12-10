/* SPDX-License-Identifier: GPL-3.0-only */
const gban = (k, ic1, t, s, acts = '') => `<div class="banner ${k}" role="note" style="width:100%"><span class="bi">${ic(ic1, 22)}</span><div><div class="bt">${t}</div><div class="bs">${s}</div></div>${acts ? `<div class="ba">${acts}</div>` : ''}</div>`;
G.section('Cards and banners', [
  { label: 'collection card (crow)', wide: true, block: true, html: () => PAGES.colls(), oneOff: 'Collections', opts: 'PAGES.colls: icon | name, description, meta | progress + attention | action', note: 'The whole card opens the collection. Below it: the "Install a collection" row.' },
  { label: 'catalog card (pcard)', block: true, html: () => `<div class="pcards"><div class="pcard"><span class="pt"><span class="muted" style="display:inline-flex">${ic('box', 18)}</span>Beautiful</span><span class="pd">Tale of Two Wastelands with textures, light and weather turned up.</span><span class="pf"><span class="tag" style="align-self:flex-start">332 mods · 47.3 GB · TTW</span><span class="pa">${btn('Install', { k: 'sec', cls: 'sm' })}</span></span></div><div class="pcard done"><span class="pt"><span class="muted" style="display:inline-flex">${ic('box', 18)}</span>Essentials</span><span class="pd">Only the bug fixes and the stability mods.</span><span class="pf"><span class="tag" style="align-self:flex-start">38 mods · 0.4 GB</span><span class="pa">${tag('Installed', 'ok', 'ok')}</span></span></div></div>`, note: 'Markup is inline in the catalog dialog; no helper yet.' },
  { label: 'stat tile', block: true, html: () => `<div class="stiles"><div class="stile"><div class="sl">Average</div><div class="sv okc">74 fps</div></div><div class="stile"><div class="sl">1 % low</div><div class="sv">47 fps</div></div><div class="stile"><div class="sl">To download</div><div class="sv warnc">287</div></div></div>`, note: 'Markup is inline in several pages; no helper yet.' },
  { label: 'banner: info', block: true, html: () => gban('info', 'info', 'Watching your Downloads folder', 'A file is used when its name, size and checksum match.', btn('Stop watching', { k: 'ghost', cls: 'sm' })), note: 'No banner helper: markup repeated per page.' },
  { label: 'banner: warning', block: true, html: () => gban('warn', 'warn', 'Nexus limit reached', 'The Toolbox continues at 14:32, in about 38 min.', btn('Check again', { k: 'primary', cls: 'sm' })) },
  { label: 'banner: error', block: true, html: () => gban('err', 'err', 'The key was removed', '12 of 40 are downloaded. For the rest, open each page and download manually.') },
  { label: 'banner: success', block: true, html: () => gban('ok', 'ok', '40 files downloaded and checked', 'They are in your downloads, ready to install.') },
  { label: 'card (sunk): running job', block: true, html: () => `<div class="card sunk" role="status"><div style="display:flex;gap:12px;align-items:center;margin-bottom:8px">${ic('refresh', 18, 'spin accc')}<b>Downloading</b><span class="muted">12 MB/s</span></div>${jbar({ p: .4, total: 100, start: Date.now() - 12000 }, 'Frontier Signs (12 of 40)')}</div>`, oneOff: 'Collections, Benchmarks, Stability' }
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
  { label: 'filter bar: sort only (compact)', block: true, html: () => `<div style="width:260px">${fbar('gal-f2', { search: false, compact: true, sort: [['name', 'Name'], ['state', 'State']] })}</div>` },
  { label: 'filter bar: dropdown filters + sort + count', wide: true, block: true, html: () => fbar('gal-f3', { search: false, sels: [['p', 'Profile', [['all', 'All profiles'], ['b', 'Beautiful']]], ['v', 'Version', [['all', 'All versions'], ['v1', 'Wasteland Flora Overhaul enabled', 'current'], ['v0', 'First version']]]], sort: [['new', 'Newest first'], ['old', 'Oldest first']], count: [60, 60], noun: 'run' }) },
  { label: 'filter bar: search only', block: true, html: () => fbar('gal-f4', { ph: 'Search the log', label: 'Search the log' }) },
  { label: 'paginator: first page', wide: true, block: true, html: () => pager('gal-p1', 140, 25).html },
  { label: 'paginator: middle (ellipsis)', wide: true, block: true, html: () => { U.pg = U.pg || {}; (U.pg['gal-p2'] = U.pg['gal-p2'] || { p: 4, n: 25 }); return pager('gal-p2', 400, 25).html; } },
  { label: 'tooltip', html: () => `<button type="button" class="btn sec" data-tip="A short helpful hint">Hover me</button><button type="button" class="btn sec" data-tip="Clips inside the window at the left edge" data-tipx="l">Left edge</button>` },
  { label: 'toast (live)', html: () => btn('Show a toast', { k: 'sec', act: 'galToast', arg: '' }) + btn('Toast with Undo', { k: 'sec', act: 'galToastU', arg: '' }) }
], { group: 'Containers' });
A.galToast = () => toast('Saved. You can undo this.'); A.galToastU = () => toast('Mod disabled', true);
