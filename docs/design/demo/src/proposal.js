/* The redesign proposal (docs/design/actions.md) for the pages that were still in the old style, a "What changed" list that points at each item,
   and the outcome summary card. */

/* keep the first `keep` blocks under the header; the rest go behind a fold that stays as it was left */
function foldRest(html, keep, key, title) {
  const d = new DOMParser().parseFromString(html, 'text/html'), pg = d.body.firstElementChild;
  const rest = [...pg.children].filter(c => !c.classList.contains('phdr')).slice(keep);
  if (!rest.length) return html;
  const body = rest.map(k => k.outerHTML).join(''); rest.forEach(k => k.remove());
  return pg.outerHTML.replace(/<\/div>$/, det(key, title, body) + '</div>');
}
const proposalPage = (name, fn) => { const o = PAGES[name]; PAGES[name] = () => PROP() ? fn(o) : o(); };

proposalPage('system', o => sysTabs(o()));
proposalPage('far', o => farTabs2(o()));
proposalPage('farset', o => foldRest(o(), 1, 'farset', 'Advanced'));
proposalPage('settings', o => foldRest(o(), 3, 'settings', 'More settings'));
proposalPage('game', () => {
  const p = P(), own = GS_FIELDS.filter(f => gsRaw(p, f)).length;
  const head = hdr('sliders', 'Game settings', `${GS_FIELDS.length} options${own ? ` · ${own} edited in INI` : ''}`);
  const html = foldRest(pageWrap('game-ui', head + gsUi(p)), 1, 'game', 'More options');
  return html.replace(/<\/div>$/, det('gameini', 'Advanced: INI files', gsIni(p)) + '</div>');
});
proposalPage('doctor', o => {
  const p = P(), it = docItems(p), keys = DOC.flatMap(g => g[1]), ran = S.g.docRun;
  const ST = { ok: ['ok', 'okc'], warn: ['warn', 'warnc'], fail: ['err', 'errc'] };
  const row = k => { const v = it[k], s = ST[v.st] || ['info', 'muted']; return `<div class="drow"><span class="${s[1]}" style="display:inline-flex">${ic(s[0], 16)}</span><span class="nm">${v.n}</span><span class="muted" style="min-width:0;overflow:hidden;text-overflow:ellipsis;white-space:nowrap" title="${esc(v.t || '')}">${esc(v.t || '')}</span><span style="text-align:right">${v.fix && v.st !== 'ok' ? btn(v.fix[0], { k: v.st === 'fail' ? 'primary' : 'sec', cls: 'sm', act: v.fix[1], arg: v.fix[2] }) : ''}</span></div>`; };
  if (S.g.scen && S.g.scen.docSample) { Object.assign(it, { store: { n: 'Toolbox storage', st: 'warn', t: '11 GB free', fix: ['Free up space…', 'nav', 'settings'] }, load: { ...(it.load || {}), n: 'Load order', st: 'fail', t: '1 missing master', fix: ['Open Load order', 'nav', 'load'] }, lod: { ...(it.lod || {}), n: 'LOD', st: 'warn', t: 'Out of date', fix: ['Rebuild LOD', 'farBuild', ''] } }); ['store', 'load', 'lod'].forEach(k => { if (!keys.includes(k)) keys.push(k); }); }
  const bad = keys.filter(k => it[k].st === 'fail' || it[k].st === 'warn');
  const jb = J.doctor;
  let hd = new DOMParser().parseFromString(o(), 'text/html').body.firstElementChild.querySelector('.phdr').outerHTML;
  const verdict = jb ? tag('Checking…', 'acc', 'refresh') : !ran ? tag('Not run yet', '') : bad.length ? tag(`${bad.length} to fix`, bad.some(k => it[k].st === 'fail') ? 'err' : 'warn', 'warn') : tag('All good', 'ok', 'ok');
  hd = hd.replace(/<span class="st">.*?<\/span>(?=<)/s, `<span class="st">${verdict}</span>`);
  const order = [...bad, ...keys.filter(k => !bad.includes(k))];
  const idx = jb ? Math.floor(jb.p * order.length) : order.length;
  const rows = order.map((k, i) => jb ? (i < idx ? row(k) : `<div class="drow"><span class="${i === idx ? 'accc' : 'muted'}" style="display:inline-flex">${i === idx ? ic('refresh', 16, 'spin') : ic('off', 16)}</span><span class="nm">${it[k].n}</span><span class="muted">${i === idx ? 'Checking…' : ''}</span><span></span></div>`) : (ran ? row(k) : `<div class="drow"><span class="muted" style="display:inline-flex">${ic('off', 16)}</span><span class="nm">${it[k].n}</span><span class="muted">Not checked</span><span></span></div>`)).join('');
  return `<div class="pg" data-key="doctor">${hd}<div class="dlist">${rows}</div></div>`;
});


/* versions: the summary first, the version's own actions on hover */
proposalPage('vers', o => {
  const p = P(), cur = p.versions.find(v => v.id === p.cur), st = cur && vStatus(p, cur);
  const html = o(), sum = `<div class="card"><div class="muted">Current version</div><div style="font-size:1.25rem;font-weight:700;margin-top:4px">${cur ? esc(p.name + ' · ' + vName(cur)) : 'None yet'}</div><div class="muted" style="margin-top:2px">${st === 'pass' ? 'Tested stable' : st === 'fail' ? 'Crashed in a test' : 'Not tested yet'}${p.pending ? ' · unsaved changes' : ''}</div></div>`;
  return html.replace('<p class="muted" style="margin:-6px 6px 12px">Saved points of this profile. Go back to any of them.</p>', '');
});

/* the outcome of a run, per file, in the Run log tab */
function outcomeCard(L, p, r, c) { return runLogV2(L, p, r, c); }

/* "What changed": every item the owner asked for, with a button that goes to it */
const CHANGED = [
  ['No snackbars', 'Floating bars are gone. Only "unsaved changes" can float, one at a time.', () => nav('mods')],
  ['The pinned header', 'Every page keeps its title, one primary and ⋮ in view while content scrolls.', () => nav('mods')],
  ['Per-group actions', 'Group actions sit in the group header: Download all (n).', () => { nav('colls'); A.mlOpen('beautiful'); A.mlTab('dl'); }],
  ['Collections list and catalog', 'A plain list with one status each; Install a collection opens the catalog.', () => nav('colls')],
  ['The bundled collections', 'Catalog sections with proposed bundled lists and their terms.', () => { nav('colls'); A.mlCatalog(); }],
  ['Collection rows', 'Collection rows: one status column, actions on hover, tabs instead of chips.', () => { nav('colls'); A.mlOpen('beautiful'); A.mlTab('dl'); }],
  ['Determinate install progress', 'The run shows "n of N" with a bar, in the list status and the Run log.', () => { nav('colls'); A.mlOpen('beautiful'); A.mlTab('log'); }],
  ['The outcome summary', 'Per-file result of a run: downloaded, already there, failed, manual.', () => { nav('colls'); A.mlOpen('beautiful'); A.mlTab('log'); }],
  ['The installer choices view', 'A collection tab listing every mod with installer choices; edit opens the choices dialog.', () => { nav('colls'); A.mlOpen('beautiful'); A.mlTab('ch'); }],
  ['The Nexus card', 'One compact account card with a ⋮ menu, in Settings and in setup.', () => { U.secs.s_nexus = true; nav('settings'); }],
  ['File-location rows', 'Folders show as one shared row: a path cut at the start, and Browse.', () => nav('settings')],
  ['The Installed page', 'One Install button, a managed group, no double actions.', () => nav('mods')],
  ['Benchmarks, results first', 'Headline, tiles and history; routes under Details; Run has the options.', () => nav('bench')],
  ['The route line and hidden routes', 'The routes walked sit under a closed Details on Benchmarks.', () => { U.det = U.det || {}; U.det.bench = true; nav('bench'); }],
  ['Side-by-side names', 'Each setup is "Profile · Version", cut sensibly, full name on hover.', () => nav('pics')],
  ['The Stability page and log', 'Summary and warning first; the log is under Details.', () => nav('stab')],
  ['Load order', 'Only orderable plugins are listed; fixed game files are one muted line.', () => nav('load')],
  ['Other pages', 'LOD, LOD settings, System, Doctor, Game settings, Settings, Versions: summary first, options behind Details or Advanced.', () => nav('doctor')]
];
function changedDlg(wrap) {
  return wrap('Design notes: what this proposal changes', `<p class="muted">Each item is something that was asked for. Go to shows it.</p><div class="rows" style="max-height:56vh;overflow:auto">${CHANGED.map((c, i) => `<div class="r" style="min-height:52px"><div style="flex:1;min-width:0"><div class="nm">${c[0]}</div><div class="sub">${c[1]}</div></div><span class="end">${btn('Go to', { k: 'sec', cls: 'sm', act: 'chgGo', arg: String(i) })}</span></div>`).join('')}</div>`, btn('Close', { k: 'primary', act: 'dlgClose', arg: '' }), 'wide');
}
A.changed = () => openDlg({ t: 'changed' });
A.chgGo = a => { U.dlg = null; U.menu = null; CHANGED[+a][2](); render(); };
