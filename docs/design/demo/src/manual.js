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
  return UM.mw[L.id] = { ids, st: Object.fromEntries(ids.map(id => [id, 'pending'])), wrong: {}, tries: {}, i: 0, step: 'intro', folder: 0 };
};
const mdwCounts = w => { const v = id => w.st[id]; return { total: w.ids.length, done: w.ids.filter(id => v(id) === 'done').length, skipped: w.ids.filter(id => v(id) === 'skipped').length }; };
const mdwNext = w => { const i = w.ids.findIndex(id => !['done', 'skipped'].includes(w.st[id])); return i; };
/* the one bar across the top, the shared bar with its "X of Y downloaded" label */
const mdwBarHTML = w => { const n = mdwCounts(w); return xbarHTML({ total: Math.max(1, n.total), done: n.done, skipped: n.skipped, kind: 'time', label: `${n.done} of ${n.total} downloaded`, left: '', centre: '', right: '' }); };
const mdwStepText = w => w.step === 'intro' ? 'Before we start' : w.step === 'done' ? 'All done' : `Mod ${w.i + 1} of ${w.ids.length}`;
/* the body for one state of one mod; used by the dialog and the gallery */
function mdwModHTML(L, m, i, state, wrongText) {
  const f = mdwFile(m, i), site = siteName(m.url) || 'the mod page';
  const fileBox = `<dl class="kv mdwf"><dt>Pick this file</dt><dd class="mono">${esc(f.name)}</dd><dt>Version</dt><dd>${esc(f.ver)}</dd><dt>Size</dt><dd>${esc(f.size)}</dd></dl>`;
  const open = btn(state === 'waiting' || state === 'wrong' ? 'Open page again' : 'Open page', { k: state === 'pending' ? 'primary' : 'sec', icon: 'ext', act: 'mdwOpenPage', arg: m.id });
  const status = state === 'waiting' ? `<div class="mdws" role="status">${ic('refresh', 18, 'spin accc')}<b>Watching Downloads…</b><span class="muted">It moves on by itself when the file is here.</span></div>`
    : state === 'found' ? `<div class="mdws okc" role="status">${ic('ok', 18)}<b>Found ${esc(f.name)}</b><span class="muted">It is the right version. Moving on…</span></div>`
    : state === 'wrong' ? `<div class="banner warn" role="alert"><span class="bi">${ic('warn', 22)}</span><div><div class="bt">${esc(wrongText || `This is v${f.old}, the collection needs v${f.ver}`)}</div><div class="bs">Download the right file from the page, or pick the file yourself.</div></div></div>`
    : state === 'skipped' ? `<div class="mdws muted" role="status">${ic('off', 18)}<b>Skipped</b><span>You can come back to it from the summary.</span></div>` : '';
  return `<div class="mdwm"><div class="mdwh"><h3>${esc(m.name)}</h3><span class="mdwsite muted">${siteMark(site)}${esc(site)}</span></div>${fileBox}${status}<div class="mdwa">${state === 'skipped' ? btn('Open page', { k: 'sec', icon: 'ext', act: 'mdwOpenPage', arg: m.id }) : open}${btn('I already have it, choose file…', { k: 'ghost', icon: 'folder', act: 'mdwChoose', arg: m.id })}${state === 'skipped' ? '' : btn('Skip this mod', { k: 'ghost', act: 'mdwSkip', arg: m.id })}</div></div>`;
}
function mdwIntroHTML(w) {
  return `<div class="mdwi"><p>We open each mod's page. Download the file there, and the Toolbox picks it up from your Downloads folder by itself.</p><div class="mdwfold"><span class="muted">Watching</span><b class="mono">${esc(MDW_FOLDERS[w.folder])}</b>${btn('', { k: 'ghost', cls: 'icon', icon: 'edit', act: 'mdwFolder', arg: '', title: 'Change the folder' })}</div><p class="muted">${w.ids.length} ${w.ids.length === 1 ? 'mod' : 'mods'} to download this way.</p></div>`;
}
function mdwDoneHTML(L, w) {
  const n = mdwCounts(w), sk = w.ids.filter(id => w.st[id] === 'skipped').map(id => L.mods.find(m => m.id === id));
  return `<div class="mdwd"><div class="mdws okc">${ic('ok', 22)}<b>${n.done} of ${n.total} downloaded${n.skipped ? ` · ${n.skipped} skipped` : ''}</b></div>${sk.length ? `<div class="mdwsk"><div class="muted">Skipped</div>${sk.map(m => `<div class="mdwsr">${esc(m.name)}${btn('Open page', { k: 'ghost', cls: 'sm', icon: 'ext', act: 'mdwOpenPage', arg: m.id })}</div>`).join('')}</div>` : ''}</div>`;
}
function mdwBody(L, w) {
  if (w.step === 'intro') return mdwIntroHTML(w);
  if (w.step === 'done') return mdwDoneHTML(L, w);
  const m = L.mods.find(x => x.id === w.ids[w.i]);
  return mdwModHTML(L, m, w.i, w.st[m.id], w.wrong[m.id]);
}
function mdwDlg(d, wrap) {
  const L = mlGet(d.list), w = UM.mw[d.list]; if (!L || !w) return '';
  const head = `<div class="mdwtop"><span class="mdwstep">${mdwStepText(w)}</span>${mdwBarHTML(w)}</div>`;
  const acts = w.step === 'intro' ? btn('Close', { k: 'ghost', act: 'dlgClose', arg: '' }) + btn('Start', { k: 'primary', icon: 'play', act: 'mdwStart', arg: '' })
    : w.step === 'done' ? btn('Close', { k: 'ghost', act: 'dlgClose', arg: '' }) + btn('Install now', { k: 'primary', icon: 'dl', act: 'mdwInstall', arg: '', dis: !mdwCounts(w).done })
    : btn('Close, resume later', { k: 'ghost', act: 'dlgClose', arg: '' });
  return wrap('Download manually', `<div class="mdw">${head}${mdwBody(L, w)}</div>`, acts, 'xl');
}
/* the only entries: the collection's "Download N manually" and the key dialog's "Download manually" */
const mdwBar = (L, c) => {
  const w = UM.mw[L.id], rest = w ? w.ids.filter(id => !['done', 'skipped'].includes(w.st[id])) : mdwIds(L, 'rest').filter(id => c.st.get(id) !== 'ready' && c.st.get(id) !== 'present');
  const total = w ? w.ids.length : rest.length; if (!total) return '';
  return `<div class="mdwbar">${cntOf(total - rest.length, total, 'manual', { warn: rest.length > 0 })}${rest.length ? btn(w && w.ids.length !== rest.length ? `Continue, ${rest.length} left` : `Download ${rest.length} manually`, { k: 'sec', icon: 'hand', act: 'mdwOpen', arg: 'rest' }) : ''}</div>`;
};
const mdwSet = (L, id, st) => { const w = UM.mw[L.id]; w.st[id] = st; if (st === 'done') MLS().dl[L.id + ':' + id] = 'ready'; };
const mdwAdvance = L => { const w = UM.mw[L.id], i = mdwNext(w); if (i < 0) w.step = 'done'; else { w.i = i; w.step = 'mod'; } };
Object.assign(A, {
  mdwOpen: a => { const L = mlGet(UM.open); if (!L) return; const w = mdwModel(L, a === 'nokey' || a === 'rest' ? (UM.mw[L.id] ? a : a) : 'rest'); if (!w.ids.length) { toast('Nothing to download by hand'); return; } if (w.step === 'intro' && w.ids.some(id => w.st[id] !== 'pending')) mdwAdvance(L); else if (w.step === 'mod') { const i = mdwNext(w); if (i >= 0) w.i = i; else w.step = 'done'; } openDlg({ t: 'mdw', list: L.id }); },
  mdwStart: () => { const L = mlGet(UM.open), w = UM.mw[L.id]; mdwAdvance(L); render(); },
  mdwFolder: () => { const w = UM.mw[mlGet(UM.open).id]; w.folder = (w.folder + 1) % MDW_FOLDERS.length; render(); },
  mdwOpenPage: a => {
    const L = mlGet(UM.open), w = UM.mw[L.id], m = L.mods.find(x => x.id === a); if (!m) return;
    if (mlBadLink && mlBadLink(m)) { toast(mlBadLinkText(m)); return render(); }
    if (w.st[a] === 'skipped' || w.st[a] === 'pending' || w.st[a] === 'wrong') { w.st[a] = 'waiting'; delete w.wrong[a]; }
    if (w.ids[w.i] !== a) { w.i = w.ids.indexOf(a); w.step = 'mod'; }
    toast(`The page for ${m.name} opened in your browser`);
    clearTimeout(w.t); w.t = setTimeout(() => A.mdwArrive(a + '|auto'), 4500); render();
  },
  /* a file landed in the watched folder: arg is "id" or "id|ok", "id|wrong", "id|auto" (the demo: the third mod's first file is the old version) */
  mdwArrive: a => {
    const [id, kind = 'ok'] = a.split('|'), L = mlGet(UM.open), w = UM.mw[L.id], m = w && L.mods.find(x => x.id === id); if (!w || !m || w.st[id] !== 'waiting') return;
    const f = mdwFile(m, w.ids.indexOf(id)); w.tries[id] = (w.tries[id] || 0) + 1;
    const wrong = kind === 'wrong' || (kind === 'auto' && w.ids.indexOf(id) === 2 && w.tries[id] === 1);
    if (wrong) { w.st[id] = 'wrong'; w.wrong[id] = `${f.name.replace(/\d+(\.\d+)*(?=\.\w+$)/, f.old)}: this is v${f.old}, the collection needs v${f.ver}`; return render(); }
    mdwSet(L, id, 'found'); render();
    setTimeout(() => { if (UM.mw[L.id] !== w || w.st[id] !== 'found') return; mdwSet(L, id, 'done'); if (w.ids[w.i] === id) mdwAdvance(L); render(); }, 900);
  },
  mdwChoose: a => { const L = mlGet(UM.open), w = UM.mw[L.id]; clearTimeout(w.t); mdwSet(L, a, 'done'); delete w.wrong[a]; if (w.ids[w.i] === a) mdwAdvance(L); toast('File chosen'); render(); },
  mdwSkip: a => { const L = mlGet(UM.open), w = UM.mw[L.id]; clearTimeout(w.t); mdwSet(L, a, 'skipped'); if (w.ids[w.i] === a) mdwAdvance(L); render(); },
  mdwInstall: () => { closeDlg(); A.mlInstall(); }
});
