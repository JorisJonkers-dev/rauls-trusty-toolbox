/* The redesign proposal (docs/design/actions.md) for the pages that were still in the old style, a "What changed" list that points at each item,
   and the outcome summary card. Add ?old to the address to see the pages as they are today. */

/* keep the first `keep` blocks under the header; the rest go behind a fold that stays as it was left */
function calmFold(html, keep, key, title) {
  const d = new DOMParser().parseFromString(html, 'text/html'), pg = d.body.firstElementChild;
  const rest = [...pg.children].filter(c => !c.classList.contains('phdr')).slice(keep);
  if (!rest.length) return html;
  const body = rest.map(k => k.outerHTML).join(''); rest.forEach(k => k.remove());
  return pg.outerHTML.replace(/<\/div>$/, det(key, title, body) + '</div>');
}
const calmPage = (name, fn) => { const o = PAGES[name]; PAGES[name] = () => PROP() ? fn(o) : o(); };

calmPage('system', o => calmFold(o(), 2, 'system', 'Details: versions, engine, folders'));
calmPage('far', o => calmFold(o(), 2, 'far', 'Details: profile, plugins left out, build'));
calmPage('farset', o => calmFold(o(), 1, 'farset', 'Advanced'));
calmPage('settings', o => calmFold(o(), 3, 'settings', 'More settings'));
calmPage('game', () => {
  const p = P(), own = GS_FIELDS.filter(f => gsRaw(p, f)).length;
  const head = hdr('sliders', 'Game settings', `${GS_FIELDS.length} options${own ? ` · ${own} edited in INI` : ''}`);
  const html = calmFold(pageWrap('game-ui', head + gsUi(p)), 1, 'game', 'More options');
  return html.replace(/<\/div>$/, det('gameini', 'Advanced: INI files', gsIni(p)) + '</div>');
});
calmPage('doctor', o => {
  const p = P(), it = docItems(p), keys = DOC.flatMap(g => g[1]), vals = keys.map(k => [k, it[k]]), ran = S.g.docRun;
  const bad = vals.filter(([, v]) => v.st === 'fail' || v.st === 'warn');
  const fixes = bad.map(([, v]) => `<div class="r"><span class="nm">${v.n}</span><span class="end">${stt(v.st, v.t)}${v.fix ? btn(v.fix[0], { k: v.st === 'fail' ? 'primary' : 'sec', cls: 'sm', act: v.fix[1], arg: v.fix[2] }) : ''}</span></div>`).join('');
  const sum = !ran ? '<div class="card"><div style="font-size:1.15rem;font-weight:650">Not run yet</div><div class="muted">Run all checks from the top of the page.</div></div>'
    : `<div class="card"><div style="font-size:1.15rem;font-weight:650">${bad.length ? `${plural(bad.length, 'thing')} to look at` : 'Everything is fine'}</div><div class="muted">${keys.length - bad.length} of ${keys.length} checks passed</div></div>${bad.length ? `<div class="rows calmrows">${fixes}</div>` : ''}`;
  const html = o(); const d = new DOMParser().parseFromString(html, 'text/html'), pg = d.body.firstElementChild, h = pg.querySelector('.phdr').outerHTML;
  const groups = [...pg.children].filter(c => !c.classList.contains('phdr')).map(c => c.outerHTML).join('');
  return pg.outerHTML.split('<div class="phdr"')[0] + h + sum + det('docall', `All checks (${keys.length})`, groups) + '</div>';
});

/* versions: the summary first, the version's own actions on hover */
calmPage('vers', o => {
  const p = P(), cur = p.versions.find(v => v.id === p.cur), st = cur && vStatus(p, cur);
  const html = o(), sum = `<div class="card"><div class="muted">Current version</div><div style="font-size:1.25rem;font-weight:700;margin-top:4px">${cur ? esc(p.name + ' · ' + vName(cur)) : 'None yet'}</div><div class="muted" style="margin-top:2px">${st === 'pass' ? 'Tested stable' : st === 'fail' ? 'Crashed in a test' : 'Not tested yet'}${p.pending ? ' · unsaved changes' : ''}</div></div>`;
  return html.replace(/(<div class="phdr">.*?<\/div>(?=<))/s, '$1').replace('<p class="muted" style="margin:-6px 6px 12px">Saved points of this profile. Go back to any of them.</p>', sum);
});

/* the outcome of a run, per file, in the Run log tab */
function outcomeCard(L, p, r, c) {
  const v = r ? Object.entries(r.done) : [], ok = v.filter(([, x]) => x === 'ok'), fl = v.filter(([, x]) => x === 'failed');
  const there = L.mods.filter(m => c.st.get(m.id) === 'present').length - ok.length, hand = L.mods.filter(m => m.src === 'manual' && c.st.get(m.id) !== 'present').length;
  const line = (k, t, n, tone) => `<div class="r" style="min-height:40px"><span class="nm">${t}</span><span class="end"><b class="${tone}">${n}</b></span></div>`;
  const files = [...ok.slice(0, 3).map(([id]) => stt('ok', `${esc((L.mods.find(m => m.id === id) || {}).name || id)} downloaded`)), ...fl.map(([id]) => stt('fail', `${esc((L.mods.find(m => m.id === id) || {}).name || id)}: ${esc((r.fail && r.fail[id]) || 'the file did not match')}`))].join('<br>');
  return `<div class="card"><div style="font-size:1.15rem;font-weight:650;margin-bottom:6px">${fl.length ? `${plural(fl.length, 'file')} failed` : 'The run finished'}</div><div class="rows calmrows">${line('d', 'Downloaded', ok.length, 'okc')}${line('t', 'Already there', Math.max(0, there), 'infoc')}${line('f', 'Failed', fl.length, fl.length ? 'errc' : 'muted')}${line('h', 'By hand', hand, hand ? 'warnc' : 'muted')}</div>${files ? `<div style="margin-top:8px">${files}</div>` : ''}</div>`;
}

/* "What changed": every item the owner asked for, with a button that goes to it */
const CHANGED = [
  ['No snackbars', 'Floating bars are gone. Only "unsaved changes" can float, one at a time.', () => nav('mods')],
  ['The pinned header', 'Every page keeps its title, one primary and ⋯ in view while content scrolls.', () => nav('mods')],
  ['Per-group actions', 'Group actions sit in the group header: Download all (n).', () => { nav('colls'); A.mlOpen('beautiful'); A.mlTab('dl'); }],
  ['Collections list and catalog', 'A plain list with one status each; Add a collection opens the catalog.', () => nav('colls')],
  ['The bundled collections', 'Catalog sections with proposed bundled lists and their terms.', () => { nav('colls'); A.mlCatalog(); }],
  ['Collection rows', 'Calm rows: one status column, actions on hover, tabs instead of chips.', () => { nav('colls'); A.mlOpen('beautiful'); A.mlTab('dl'); }],
  ['Determinate install progress', 'The run shows "n of N" with a bar, in the list status and the Run log.', () => { nav('colls'); A.mlOpen('beautiful'); A.mlTab('log'); }],
  ['The outcome summary', 'Per-file result of a run: downloaded, already there, failed, by hand.', () => { nav('colls'); A.mlOpen('beautiful'); A.mlTab('log'); }],
  ['The installer choices view', 'A collection tab listing every mod with installer choices; edit opens the choices dialog.', () => { nav('colls'); A.mlOpen('beautiful'); A.mlTab('ch'); }],
  ['The Nexus card', 'One compact account card with a ⋯ menu, in Settings and in setup.', () => { U.secs.s_nexus = true; nav('settings'); }],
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
  return wrap('What changed in this proposal', `<p class="muted">Each item is something that was asked for. Go to shows it.</p><div class="rows" style="max-height:56vh;overflow:auto">${CHANGED.map((c, i) => `<div class="r" style="min-height:52px"><div style="flex:1;min-width:0"><div class="nm">${c[0]}</div><div class="sub">${c[1]}</div></div><span class="end">${btn('Go to', { k: 'sec', cls: 'sm', act: 'chgGo', arg: String(i) })}</span></div>`).join('')}</div>`, btn('Close', { k: 'primary', act: 'dlgClose', arg: '' }), 'wide');
}
A.changed = () => openDlg({ t: 'changed' });
A.chgGo = a => { U.dlg = null; U.menu = null; CHANGED[+a][2](); render(); };
