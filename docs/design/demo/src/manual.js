/* SPDX-License-Identifier: GPL-3.0-only */
/* ===== the manual download wizard: the only way into manual work (docs/design/actions.md) =====
   Entry: Download without a Nexus key ("Download manually" in the key dialog), or "Download N manually" for the mods that cannot be
   downloaded automatically. The wizard opens each mod's page, one at a time, and watches the Downloads folder; a matching file moves it on by itself.
   State per collection lives in UM.mw[list] = { ids, st: { id: pending | waiting | found | wrong | skipped | done }, wrong: { id: text }, i, step: intro | mod | done, folder }.
   Closing keeps it; opening again resumes at the next mod. */
UM.mw = UM.mw || {};
const MDW_FOLDERS = ['C:\\Users\\Raul\\Downloads', 'D:\\Downloads\\Mods'];
const mdwSlug = s => String(s).toLowerCase().replace(/[^a-z0-9]+/g, '-').replace(/^-|-$/g, '');
const mdwFile = (m, i = 0) => ({ name: m.file || `${mdwSlug(m.name)}-${m.ver || '1.3'}.7z`, ver: m.ver || '1.3', old: '1.2', size: typeof m.size === 'number' ? `${m.size} MB` : (m.size || `${(3 + (m.name.length * 7 + i * 13) % 90)} MB`) });
/* which mods the wizard walks through: the ones that cannot come by themselves (manual, other sites, failed), or every missing one without a key */
function mdwIds(L, scope = 'rest') {
  const c = mlCounts(L, P());
  return L.mods.filter(m => m.on && (c.st.get(m.id) === 'failed' || (c.st.get(m.id) === 'missing' && (scope === 'nokey' || m.src === 'manual' || (m.src === 'url' && !/nexus/i.test(m.url || '')))))).map(m => m.id);
}
const mdwModel = (L, scope) => {
  const w = UM.mw[L.id];
  if (w && scope === undefined) return w;
  const ids = mdwIds(L, scope || 'rest');
  if (w) { /* resume: keep what is done, add what is new */ ids.forEach(id => { if (!w.ids.includes(id)) { w.ids.push(id); w.st[id] = 'pending'; } }); return w; }
  return UM.mw[L.id] = { ids, st: Object.fromEntries(ids.map(id => [id, 'pending'])), wrong: {}, tries: {}, i: 0, step: 'intro', folder: 0, batch: 1 };
};
const mdwCounts = w => { const v = id => w.st[id]; return { total: w.ids.length, done: w.ids.filter(id => v(id) === 'done').length, skipped: w.ids.filter(id => v(id) === 'skipped').length }; };
const mdwNext = w => { const i = w.ids.findIndex(id => !['done', 'skipped'].includes(w.st[id])); return i; };
/* the one bar across the top, the shared bar with its "X of Y downloaded" label */
const mdwBarHTML = w => { const n = mdwCounts(w); return xbarHTML({ total: Math.max(1, n.total), done: n.done, skipped: n.skipped, kind: 'time', label: `${n.done} of ${n.total} downloaded`, left: '', centre: '', right: '' }); };
const mdwStepText = w => w.step === 'intro' ? '' : w.step === 'done' ? 'All done' : (w.batch || 1) > 1 ? `Mods ${w.i + 1}–${Math.min(w.ids.length, w.i + w.batch)} of ${w.ids.length}` : `Mod ${w.i + 1} of ${w.ids.length}`;
const mdwHandled = (w, id) => ['done', 'skipped'].includes(w.st[id]);
const mdwBatchIds = w => w.ids.slice(w.i, w.i + (w.batch || 1));
/* the body for one state of one mod; used by the dialog and the gallery */
const mdwSize = (m, i) => mdwFile(m, i).size, mdwMB = s => parseFloat(String(s)) || 0;
function mdwModHTML(L, m, i, state, wrongText) {
  const f = mdwFile(m, i), site = siteName(m.url) || 'the mod page';
  const status = state === 'waiting' ? `<div class="mdws" role="status">${ic('refresh', 18, 'spin accc')}<b>Watching Downloads…</b><span class="muted">It moves on by itself when the file is here.</span></div>`
    : state === 'found' ? `<div class="mdws okc" role="status">${ic('ok', 18)}<b>Found ${esc(f.name)}</b><span class="muted">The right version. Moving on…</span></div>`
    : state === 'done' ? `<div class="mdws okc" role="status">${ic('ok', 18)}<b>Downloaded</b><span class="muted">${esc(f.name)}</span></div>`
    : state === 'wrong' ? `<div class="wnote warn" role="alert">${ic('warn', 16)}<span><b>${esc(wrongText || `This is v${f.old}, the collection needs v${f.ver}`)}</b><br>Download the right file from the page, or pick the file yourself.</span></div>`
    : state === 'skipped' ? `<div class="mdws muted" role="status">${ic('off', 18)}<b>Skipped</b><span>You can come back to it from the summary.</span></div>`
    : `<div class="mdws muted" role="status">${ic('clock', 18)}<span>Open the page, download the file, and we pick it up from your Downloads folder.</span></div>`;
  const open = btn(state === 'waiting' || state === 'wrong' || state === 'skipped' ? 'Open page again' : 'Open page', { k: state === 'pending' ? 'primary' : 'sec', icon: 'ext', act: 'mdwOpenPage', arg: m.id });
  return `<div class="card mdwcard"><div class="mdwc"><div class="mdwh"><h3>${esc(m.name)}</h3><span class="mdwsite muted">${esc(site)}</span></div>
    <div class="mdwpick"><span class="mdwpl">Pick this file</span><b class="mono">${esc(f.name)}</b><span class="muted">Version ${esc(f.ver)} · ${esc(f.size)}</span></div>
    ${status}<div class="mdwa">${open}${btn('I already have it, choose file…', { k: 'ghost', icon: 'folder', act: 'mdwChoose', arg: m.id })}</div></div></div>`;
}
const mdwStatus = st => ({ pending: stt('wait', 'Not opened'), waiting: stt('run', 'Waiting'), found: stt('ok', 'Found'), done: stt('ok', 'Downloaded'), wrong: stt('warn', 'Wrong file'), skipped: stt('off', 'Skipped') }[st] || '');
const mdwSeg = (w, gal) => `<div class="mdwset"><span class="muted">Open pages</span><div class="segc" role="group" aria-label="Open pages">${[[1, 'One at a time'], [5, '5 at a time'], [10, '10 at a time']].map(([n, t]) => `<button type="button" aria-pressed="${(w.batch || 1) === n}" data-act="mdwBatch" data-arg="${n}" data-k="mdwb:${n}">${t}</button>`).join('')}</div></div>`;
/* the automated part of the one download wizard: with Premium, the Nexus mods download by themselves while the wizard walks the rest */
const mdwAuto = L => { if (typeof nxPremium !== 'function' || !nxPremium()) return []; return nxMissing(L, mlCounts(L, P())); };
function mdwAutoHTML(L) {
  const r = nxState().run, mine = r && r.list === L.id, n = mine ? r.queue.length : mdwAuto(L).length; if (!n) return '';
  const running = mine && (r.state === 'running' || r.state === 'paused'), done = mine && r.state === 'done';
  const right = running ? `${Math.min(r.i + 1, n)} of ${n}` : done ? '' : `${plural(n, 'mod')}`;
  return `<div class="rows wrows mdwauto">${row({ lead: ic('dl', 18), name: done ? `${plural(n, 'mod')} from Nexus downloaded` : running ? 'Automatic download from Nexus' : `${plural(n, 'mod')} automatic, from Nexus`,
    sub: running ? 'Keep going with the ones below; nothing waits for you.' : done ? '' : 'They start when you press Start.', meta: [right], mw: ['90px'], bw: '220px',
    bar: running ? pbar((r.i + r.p) / n) : done ? stt('ok', 'Done') : status('ok', 'Premium') })}</div>`;
}
/* the shared list (row) for the intro and for a batch */
function mdwIntroHTML(L, w) {
  const mods = w.ids.map(id => L.mods.find(x => x.id === id)), total = mods.reduce((a, m, i) => a + mdwMB(mdwSize(m, i)), 0), pg = pager('mdw-intro', mods.length);
  const chips = [['ext', 'Open the mod page'], ['dl', 'Download the file'], ['search', 'Automated detection']];
  const rows = mods.slice(pg.a, pg.b).map((m, k) => row({ lead: ic('box', 16), name: esc(m.name), meta: [`<span class="muted">${esc(siteName(m.url) || 'Mod page')}</span>`, `<span class="muted">${esc(mdwSize(m, pg.a + k))}</span>`], mw: ['150px', '80px'] })).join('');
  return mdwAutoHTML(L) + `<div class="mdwhow">${chips.map(([i, t], k) => `<div class="card mdwstepc"><span class="wqi">${ic(i, 18)}</span><b>${k + 1}. ${t}</b></div>`).join('')}</div>`
    + `<div class="rows wrows">${wrow('Waiting for mods to appear in:', '', pth(MDW_FOLDERS[w.folder]) + btn('', { k: 'ghost', cls: 'icon', icon: 'edit', act: 'mdwFolder', arg: '', title: 'Change the folder' }))}</div>`
    + mdwSeg(w)
    + `<div class="mdwlh"><b>${mods.length} ${mods.length === 1 ? 'mod' : 'mods'}</b><span class="muted">${mlSz(total)} in total</span></div>`
    + `<div class="mdwlist" role="list">${rows}</div>${pg.html}`;
}
function mdwBatchHTML(L, w) {
  const ids = mdwBatchIds(w), todo = ids.filter(id => ['pending', 'wrong', 'skipped'].includes(w.st[id])).length;
  const rows = ids.map((id, k) => { const m = L.mods.find(x => x.id === id), s = w.st[id]; return row({ lead: ic('box', 16), name: esc(m.name), extra: s === 'wrong' ? `<div class="sub errc">${esc(w.wrong[id] || '')}</div>` : '', meta: [`<span class="muted">${esc(siteName(m.url) || 'Mod page')} · ${esc(mdwSize(m, w.i + k))}</span>`, mdwStatus(s)], mw: ['200px', '120px'], acts: mdwHandled(w, id) ? '' : btn('', { k: 'ghost', cls: 'icon sm', icon: 'folder', act: 'mdwChoose', arg: id, title: 'I already have it, choose file…' }) + btn('Skip', { k: 'ghost', cls: 'sm', act: 'mdwSkip', arg: id }), aw: '130px' }); }).join('');
  return `<div class="mdwa">${btn(todo ? `Open ${todo} ${todo === 1 ? 'page' : 'pages'}` : 'Open the pages again', { k: todo ? 'primary' : 'sec', icon: 'ext', act: 'mdwOpenBatch', arg: '' })}<span class="muted">Download each file; the batch moves on when every file is here.</span></div><div class="mdwlist" role="list">${rows}</div>`;
}
function mdwDoneHTML(L, w) {
  const n = mdwCounts(w), sk = w.ids.filter(id => w.st[id] === 'skipped').map(id => L.mods.find(m => m.id === id));
  return wq(n.skipped ? 'warn' : 'ok', `${n.done} of ${n.total} downloaded${n.skipped ? ` · ${n.skipped} skipped` : ''}`, n.done ? 'They wait in your Downloads folder, ready to install.' : 'Nothing was downloaded yet.')
    + (sk.length ? `<div class="mdwlh"><b>Skipped</b><span class="muted">${sk.length}</span></div><div class="rows wrows mdwlist">${sk.map(m => `<div class="r"><span class="nm">${esc(m.name)}</span><span class="end">${btn('Open page', { k: 'ghost', cls: 'sm', icon: 'ext', act: 'mdwOpenPage', arg: m.id })}</span></div>`).join('')}</div>` : '');
}
function mdwBody(L, w) {
  if (w.step === 'intro') return mdwIntroHTML(L, w);
  if (w.step === 'done') return mdwDoneHTML(L, w);
  if ((w.batch || 1) > 1) return mdwBatchHTML(L, w);
  const m = L.mods.find(x => x.id === w.ids[w.i]);
  return mdwModHTML(L, m, w.i, w.st[m.id], w.wrong[m.id]);
}
/* the dialog: a title, one progress line, the mod in front of you, and Back / Skip or Next. No stepper and no intro: the first mod explains the work.
   With Premium the Nexus mods download by themselves meanwhile; the progress line says how far they are. */
function mdwDlg(d, wrap) {
  const L = mlGet(d.list), w = UM.mw[d.list]; if (!L || !w) return '';
  if (w.step === 'intro') mdwFirst(L);
  const st = w.step === 'mod' ? w.st[w.ids[w.i]] : '', gotIt = w.step === 'mod' && (w.batch || 1) > 1 ? mdwBatchIds(w).every(id => ['found', 'done', 'skipped'].includes(w.st[id])) : st === 'found' || st === 'done';
  const next = w.step === 'done' ? btn('Install now', { k: 'primary', icon: 'dl', act: 'mdwInstall', arg: '', dis: !mdwCounts(w).done })
    : gotIt ? btn('Next', { k: 'primary', act: 'mdwNext', arg: '' }) : btn('Skip', { k: 'sec', act: 'mdwNext', arg: '' });
  const n = mdwCounts(w), r = nxState().run, nx = r && r.list === L.id ? (r.state === 'done' ? `Automatic: all ${r.queue.length} downloaded` : `Automatic: ${Math.min(r.i + 1, r.queue.length)} of ${r.queue.length}`) : '';
  const bar = xbarHTML({ total: Math.max(1, n.total), done: n.done, skipped: n.skipped, kind: 'time', left: `${n.done} of ${n.total} downloaded${n.skipped ? ` · ${n.skipped} skipped` : ''}`, centre: '', right: nx, still: true });
  const head = `<div class="mdwhd"><h2 id="dlgT">Get the mods</h2>${w.step === 'mod' ? `<span class="muted">${mdwStepText(w)}</span>` : ''}<span class="tsp"></span>${btn('', { k: 'ghost', cls: 'icon', icon: 'x', act: 'dlgClose', arg: '', title: 'Close, resume later' })}</div>`;
  return `<div class="dlg wide mdw mdw2" role="dialog" aria-modal="true" aria-labelledby="dlgT" data-act="noop" data-arg="">${head}${w.step === 'done' ? '' : `<div class="mdwtop">${bar}</div>`}<div class="mdwb">${mdwBody(L, w)}</div><div class="cca wfoot">${wizFoot(next, { back: w.i > 0 || w.step === 'done', backAct: 'mdwBack' })}</div></div>`;
}
/* the dialog as data: its heading, the run (the list Setup's Mods step draws), what the footer offers; the Vue app draws it
   (demo-vue/src/dialogs/ManualDialog.vue) */
function mdwDlgModel(d) {
  const L = mlGet(d.list), w = UM.mw[d.list]; if (!L || !w) return null;
  if (w.step === 'intro') mdwFirst(L);
  const batchOn = w.step === 'mod' && (w.batch || 1) > 1, ids = batchOn ? mdwBatchIds(w) : [];
  const gotIt = batchOn ? ids.every(id => ['found', 'done', 'skipped'].includes(w.st[id])) : (w.step === 'mod' && ['found', 'done'].includes(w.st[w.ids[w.i]]));
  const todo = ids.filter(id => ['pending', 'wrong', 'skipped'].includes(w.st[id])).length;
  const next = w.step === 'done' ? { label: 'Install now', k: 'primary', icon: 'dl', act: 'mdwInstall', dis: !mdwCounts(w).done }
    : gotIt ? { label: 'Next', k: 'primary', icon: '', act: 'mdwNext', dis: false } : { label: 'Skip', k: 'sec', icon: '', act: 'mdwNext', dis: false };
  const n = mdwCounts(w);
  return { title: 'Get the mods', step: w.step === 'mod' ? mdwStepText(w) : '', run: mdwRunModel(L, w), batch: batchOn ? { n: ids.length, todo } : null, summary: w.step === 'done' ? { icon: n.skipped ? 'warn' : 'ok', q: `${n.done} of ${n.total} downloaded${n.skipped ? ` · ${n.skipped} skipped` : ''}`, sub: n.done ? 'They wait in your Downloads folder, ready to install.' : 'Nothing was downloaded yet.' } : null, back: w.i > 0 || w.step === 'done', next };
}
/* the only entries: the collection's "Download N manually" and the key dialog's "Download manually" */
const mdwBar = (L, c, act = 'mdwOpen') => {
  const w = UM.mw[L.id], rest = w ? w.ids.filter(id => !['done', 'skipped'].includes(w.st[id])) : mdwIds(L, 'rest').filter(id => c.st.get(id) !== 'ready' && c.st.get(id) !== 'present');
  const total = w ? w.ids.length : rest.length; if (!total) return '';
  return `<div class="mdwbar">${cntOf(total - rest.length, total, 'manual', { warn: rest.length > 0 })}${rest.length ? btn(w && w.ids.length !== rest.length ? `Continue, ${rest.length} left` : `Download ${rest.length} manually`, { k: 'sec', icon: 'hand', act, arg: 'rest' }) : ''}</div>`;
};
const mdwSet = (L, id, st) => { const w = UM.mw[L.id]; w.st[id] = st; if (st === 'done') MLS().dl[L.id + ':' + id] = 'ready'; };
/* a batch is complete when every mod in it is done or skipped: then the next one starts */
const mdwAfter = L => { const w = UM.mw[L.id]; if (mdwBatchIds(w).every(id => mdwHandled(w, id))) mdwAdvance(L); };
const mdwFirst = L => { const w = UM.mw[L.id], i = mdwNext(w); if (i < 0) w.step = 'done'; else { w.i = i; w.step = 'mod'; } };
const mdwAdvance = L => { const w = UM.mw[L.id], open = id => !['done', 'skipped'].includes(w.st[id]); let i = w.ids.findIndex((id, k) => k >= w.i + (w.batch || 1) && open(id)); if (i < 0) i = mdwNext(w); if (i < 0) w.step = 'done'; else { w.i = i; w.step = 'mod'; } };
Object.assign(A, {
  /* the install card without Premium: its entry opens the manual download wizard of that collection */
  nxcManual: () => { const a = MLS().add; if (!a) return; UM.open = a.list; A.mdwOpen('rest'); },
  mdwOpen: a => { const L = mlGet(UM.open); if (!L) return; const w = mdwModel(L, a === 'nokey' || a === 'rest' ? (UM.mw[L.id] ? a : a) : 'rest'); if (!w.ids.length) { if (mdwAuto(L).length) { A.nxGoDl(''); toast('The mods download by themselves'); return; } toast('Nothing to download by hand'); return; } if (w.step === 'intro' && w.ids.some(id => w.st[id] !== 'pending')) mdwFirst(L); else if (w.step === 'mod') { const i = mdwNext(w); if (i >= 0) w.i = i; else w.step = 'done'; } if (w.step === 'intro') A.mdwStart(); openDlg({ t: 'mdw', list: L.id }); },
  mdwStart: () => { const L = mlGet(UM.open), r = nxState().run; if (mdwAuto(L).length && !(r && r.list === L.id && (r.state === 'running' || r.state === 'done'))) A.nxGoDl(''); mdwFirst(L); render(); },
  mdwFolder: () => { const w = UM.mw[mlGet(UM.open).id]; w.folder = (w.folder + 1) % MDW_FOLDERS.length; render(); },
  mdwOpenPage: arg => {
    const a = String(arg).endsWith('|bg') ? String(arg).slice(0, -3) : arg; /* Ctrl or middle click: the tab opens behind */
    const L = mlGet(UM.open), w = UM.mw[L.id], m = L.mods.find(x => x.id === a); if (!m) return;
    if (mlBadLink && mlBadLink(m)) { toast(mlBadLinkText(m)); return render(); }
    /* no toast: the page opening in the browser says it */
    if (w.st[a] === 'skipped' || w.st[a] === 'pending' || w.st[a] === 'wrong') { w.st[a] = 'waiting'; delete w.wrong[a]; }
    if (!mdwBatchIds(w).includes(a)) { w.i = w.ids.indexOf(a); w.step = 'mod'; }
    clearTimeout(w.t); w.t = setTimeout(() => A.mdwArrive(a + '|auto'), 4500); render();
  },
  /* a file landed in the watched folder: arg is "id" or "id|ok", "id|wrong", "id|auto" (the demo: the third mod's first file is the old version) */
  mdwArrive: a => {
    const [id, kind = 'ok'] = a.split('|'), L = mlGet(UM.open), w = UM.mw[L.id], m = w && L.mods.find(x => x.id === id); if (!w || !m || w.st[id] !== 'waiting') return;
    const f = mdwFile(m, w.ids.indexOf(id)); w.tries[id] = (w.tries[id] || 0) + 1;
    const wrong = kind === 'wrong' || (kind === 'auto' && w.ids.indexOf(id) === 2 && w.tries[id] === 1);
    if (wrong) { w.st[id] = 'wrong'; w.wrong[id] = `${f.name.replace(/\d+(\.\d+)*(?=\.\w+$)/, f.old)}: this is v${f.old}, the collection needs v${f.ver}`; return render(); }
    mdwSet(L, id, 'found'); render();
    setTimeout(() => { if (UM.mw[L.id] !== w || w.st[id] !== 'found') return; mdwSet(L, id, 'done'); mdwAfter(L); render(); }, 900);
  },
  mdwNext: () => { const L = mlGet(UM.open), w = UM.mw[L.id]; clearTimeout(w.t); mdwBatchIds(w).forEach(id => { if (w.st[id] === 'found') mdwSet(L, id, 'done'); else if (!mdwHandled(w, id)) mdwSet(L, id, 'skipped'); }); mdwAdvance(L); render(); },
  mdwBatch: a => { const w = UM.mw[mlGet(UM.open).id]; w.batch = +a; render(); },
  mdwOpenBatch: () => { const L = mlGet(UM.open), w = UM.mw[L.id], ids = mdwBatchIds(w).filter(id => ['pending', 'wrong', 'skipped'].includes(w.st[id])); ids.forEach((id, k) => { w.st[id] = 'waiting'; delete w.wrong[id]; setTimeout(() => A.mdwArrive(id + '|auto'), 4500 + k * 600); }); toast(`${ids.length} pages opened in your browser`); render(); },
  mdwBack: () => { const L = mlGet(UM.open), w = UM.mw[L.id]; if (w.step === 'done') { w.step = 'mod'; w.i = w.ids.length - 1; } else if (w.i > 0) w.i = Math.max(0, w.i - (w.batch || 1)); render(); },
  mdwChoose: a => { const L = mlGet(UM.open), w = UM.mw[L.id]; clearTimeout(w.t); mdwSet(L, a, 'done'); delete w.wrong[a]; mdwAfter(L); toast('File chosen'); render(); },
  mdwSkip: a => { const L = mlGet(UM.open), w = UM.mw[L.id]; mdwSet(L, a, 'skipped'); mdwAfter(L); render(); },
  mdwInstall: () => { closeDlg(); A.mlInstall(); }
});

/* Setup's Mods step: one entry for getting every mod, automated and by hand. It runs in the step itself, as a job card (wizGetCard). */
A.wizGetMods = () => {
  const L = wizListOf(S.wiz); if (!L) return; UM.open = L.id;
  const prem = typeof nxPremium === 'function' && nxPremium(), w = mdwModel(L, prem ? 'rest' : 'nokey'), auto = prem ? mdwAuto(L) : [];
  if (!w.ids.length && !auto.length) { toast('Nothing to download'); return; }
  w.inline = true; if (w.step === 'intro') mdwFirst(L);
  const r = nxState().run; if (auto.length && !(r && r.list === L.id && (r.state === 'running' || r.state === 'done'))) A.nxGoDl('');
  render();
};
/* Setup's download stages without a run: the manual list is made, nothing downloads yet. Download all and a row's own
   Download start the automated ones; Pause stops only those, the manual list stays. */
A.wizPrepare = () => {
  const L = wizListOf(S.wiz); if (!L) return null; UM.open = L.id;
  const prem = typeof nxPremium === 'function' && nxPremium(), w = mdwModel(L, prem ? 'rest' : 'nokey');
  w.inline = true; if (w.step === 'intro' && w.ids.length) mdwFirst(L);
  render(); return L;
};
A.wizDlAll = () => {
  const L = A.wizPrepare(); if (!L) return; const r = nxState().run, mine = r && r.list === L.id;
  if (mine && r.state === 'running') return;
  if (mine && (r.state === 'paused' || r.state === 'stopped' || r.state === 'limit')) A.nxResume(''); else A.nxGoDl('');
};
A.wizDlOne = id => { if (A.wizPrepare()) A.nxOne(id); };
/* Setup's Manual downloads: any mod's page can be opened, several at once; each file is picked up on its own */
A.wizOpenPage = arg => {
  const bg = String(arg).endsWith('|bg'), a = bg ? String(arg).slice(0, -3) : arg;
  const L = wizListOf(S.wiz), w = L && UM.mw[L.id], m = w && L.mods.find(x => x.id === a); if (!m) return;
  if (w.st[a] !== 'done') { w.st[a] = 'waiting'; delete w.wrong[a]; }
  /* no toast: the page opening in the browser says it; Ctrl or middle click opens the tab behind */
  setTimeout(() => { if (UM.mw[L.id] && UM.mw[L.id].st[a] === 'waiting') A.mdwArrive(a + '|auto'); }, 4500); render();
};
A.wizGetStop = () => { const L = wizListOf(S.wiz), w = L && UM.mw[L.id]; if (!w) return; w.inline = false; clearTimeout(w.t); const r = nxState().run; if (r && r.list === L.id && r.state === 'running') A.nxPause(); render(); };
