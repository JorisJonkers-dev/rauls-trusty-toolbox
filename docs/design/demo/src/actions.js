/* SPDX-License-Identifier: GPL-3.0-only */
/* ===== actions, input, drag, keyboard, start-up ===== */
const A = {};
const IN = {};
const nav = page => { U.menu = null; if (U.page !== page) { U.page = page; U.scrollTop = true; } if (page === 'system') autoCheck(); render(); };
const openDlg = d => { U.ret = document.activeElement && document.activeElement.dataset ? document.activeElement.dataset.k : null; U.dlg = d; U.menu = null; U.dlgFresh = true; render(); };
const closeDlg = () => { U.dlg = null; U.fzoom = false; U.focus = U.ret; render(); };
const confirmDlg = (title, text, ok, act, arg = '', danger = false) => openDlg({ t: 'confirm', title, text, ok, act, arg, danger });
const ensureTick = () => { if (!tickT) tickT = setInterval(tick, 120); };
const modName = id => CAT[id].name;

/* navigation and chrome */
A.nav = a => { if (a === 'ttw' && !U.ttwFlow) U.ttwFlow = { step: 0 }; if (a === 'farset') U.secs.lodAdv = false; nav(a); };
A.noop = () => {};
A.sec = a => { U.secs[a] = !U.secs[a]; render(); };
A.secS = a => { U.secs[a] = !U.secs[a]; render(); };
A.docFold = a => { U.secs['doc' + a] = U.secs['doc' + a] === false; render(); };
A.rowOpen = a => { U.open[a] = !U.open[a]; render(); };
A.vopen = a => { U.vopen = U.vopen === a ? null : a; render(); };
A.filt = a => { U.filt = a; render(); };
A.lfilt = a => { U.lfilt = a; render(); };
A.clearFilt = () => { U.q = ''; U.filt = 'all'; render(); };
A.logF = a => { U.logF = a; render(); };
A.logExport = () => { toast('Log saved: stability-log.txt. The Toolbox lines and the engine logs of every start, with keys and tokens hidden'); render(); };
A.logToggle = () => { U.stabLogOpen = !U.stabLogOpen; render(); };
A.logWarnOnly = () => { U.logWarnOnly = !U.logWarnOnly; render(); };
A.logJump = () => { U.stabLogOpen = true; U.logWarnOnly = true; render(); setTimeout(() => { const e = document.querySelector('.logbox .logt.warn, .logbox .logt.err'); if (e) e.scrollIntoView({ block: 'center' }); }, 50); };
A.detToggle = a => { U.det = U.det || {}; U.det[a] = !U.det[a]; render(); };
A.logBig = () => { U.logBig = !U.logBig; render(); };
A.logOpen = a => { U.logOpen[a] = !U.logOpen[a]; render(); };
A.logFilter = a => { U.secs.fulllog = true; U.logF = a; render(); };
A.zoom = a => { zoomAt(+a, 0.5, 0.5); };
A.picWorld = a => { U.picWorld = a; U.picQ = ''; const f = PLACES.find(x => (x[2] === 'Capital Wasteland') === (a === 'cw')); if (f) U.picPlace = f[0]; render(); };
A.picAll = () => { U.picAll = !U.picAll; render(); };
A.picMode = a => { U.picMode = a; render(); };
IN.picQ = v => { U.picQ = v; render(); };
/* zoom around a point (fractions of the picture), pan clamped so the picture always fills the frame; both pictures share it */
function clampPan() { const lim = 1 - U.zoom; U.pan.x = Math.min(0, Math.max(lim, U.pan.x)); U.pan.y = Math.min(0, Math.max(lim, U.pan.y)); }
function zoomAt(z, fx, fy) { z = Math.max(1, Math.min(8, z)); const k = z / U.zoom; U.pan.x = fx - (fx - U.pan.x) * k; U.pan.y = fy - (fy - U.pan.y) * k; U.zoom = z; clampPan(); render(); }
document.addEventListener('wheel', ev => { const st = ev.target.closest && ev.target.closest('.places.strip'); if (st && Math.abs(ev.deltaY) > Math.abs(ev.deltaX)) { ev.preventDefault(); st.scrollLeft += ev.deltaY; return; } }, { passive: false });
A.picPlace = a => { U.picPlace = a; U.menu = null; render(); };
A.picMenu = a => { const anchor = 'picM:' + a; U.menu = U.menu && U.menu.anchor === anchor ? null : { id: 'pic', arg: a, anchor, fresh: true, alignLeft: true }; render(); };
A.picSet = a => { const [w, k, id] = a.split(':'); U.menu = null; if (k === 'p') { const pr = prof(id); if (pr) U['pic' + w] = { pid: pr.id, vid: (pr.versions.find(x => x.id === pr.cur) || pr.versions[pr.versions.length - 1]).id }; } else U['pic' + w] = { pid: picPick(w).pr.id, vid: id }; render(); };
A.toastX = a => { toastDrop(a); render(); };
A.scrim = () => { if (U.pal) { U.pal = null; U.focus = U.ret; render(); return; } if (U.dlg && !(U.dlg.t === 'install' && U.dlg.step === 'busy')) closeDlg(); };
A.dlgClose = () => closeDlg();
A.picZoom = () => { U.fzoom = true; U.focus = 'zoom'; render(); };
A.zoomClose = () => { U.fzoom = false; U.focus = 'fpic'; render(); };
A.shortcuts = () => openDlg({ t: 'shortcuts' });
A.palette = () => { U.ret = document.activeElement && document.activeElement.dataset ? document.activeElement.dataset.k : null; if (!U.ret) U.ret = 'palette:'; U.pal = { q: '', i: 0 }; U.menu = null; U.focus = 'palIn'; render(); };
A.palGo = a => { const it = palItems()[+a]; U.pal = null; if (!it) return render(); run(it[2], it[3]); };
A.openLink = a => { toast(a.startsWith('browse') ? 'Your file browser opened' : a === 'ttwsite' ? 'The TTW download page opened in your browser' : a.startsWith('orig') ? `${a.slice(5)}: the original mod’s page opened in your browser` : `${a.slice(5)}: our version’s source opened in your browser`); render(); };
A.findMod = a => { U.q = ''; U.filt = 'all'; U.open[a] = true; U.focus = 'mod:' + a; nav('mods'); };

/* profiles */
A.profMenu = a => { const anchor = 'profMenu:' + a; U.menu = U.menu && U.menu.anchor === anchor ? null : { id: 'prof', anchor, fresh: true, alignLeft: a === 'top' }; render(); };
A.profSwitch = a => { U.menu = null; if (a === S.active) return render(); S.active = a; U.sortPrev = null; U.open = {}; U.picA = U.picB = null; U.play = null; commit(); };
const nameDlg = (title, v, ok, kind, extra) => openDlg({ t: 'name', title, v, ok, kind, extra });
A.profNew = () => nameDlg('New profile', '', 'Create', 'profNew', '<p>Starts with every mod disabled. Your installed mods are shared.</p>');
A.profDup = () => nameDlg(`Duplicate “${P().name}”`, `${P().name} copy`, 'Duplicate', 'profDup', '<p>Copies mods, groups, load order, LOD and known stable versions. Test history starts fresh.</p>');
A.profRename = () => nameDlg('Rename profile', P().name, 'Rename', 'profRename');
const delRows = (d, whole) => { const r = (nm, sub, end) => row({ name: nm, meta: [sub, end], mw: ['180px', '200px'] }), gone = tag('Deleted', 'err'); return `<div class="rows" style="margin:10px 0">${r(whole ? 'Versions' : 'This version', whole ? `${d.vs.length} · ${GB(d.vs.length * 0.05)}` : '', gone)}${d.rows.map(x => r('LOD build', `${QUAL[x.e.q] ? QUAL[x.e.q][0] : 'Custom'} · ${GB(x.e.size)}`, x.kept ? tag(`Kept, used by ${esc(x.kept)}`, 'ok') : gone)).join('')}${d.pics.length ? r('Picture sets', `${d.pics.length} · ${GB(d.pics.length * 0.2)}`, gone) : ''}${d.ben.length + d.stab.length ? r('Benchmarks and stability tests', `${plural(d.ben.length, 'benchmark')}, ${plural(d.stab.length, 'test')}`, gone) : ''}</div>`; };
A.profDelete = () => { const p = P(), d = delInfo(p, p.versions.map(v => v.id)); openDlg({ t: 'confirm', title: `Delete “${esc(p.name)}”?`, text: `Frees ${GB(d.frees)}`, more: delRows(d, true) + '<p class="muted" style="margin:0">Installed mods stay. Other profiles can use them.</p>', ok: 'Delete profile', act: 'doDeleteProfile', arg: '', danger: true }); };
A.vDelete = a => { const p = P(), v = p.versions.find(x => x.id === a); if (!v || v.id === p.cur) return; const d = delInfo(p, [a]); openDlg({ t: 'confirm', title: `Delete “${esc(vName(v))}”?`, text: `Frees ${GB(d.frees)}`, more: delRows(d, false), ok: 'Delete version', act: 'doVDelete', arg: a, danger: true }); };
A.doVDelete = a => { const p = P(); if (a === p.cur) return; U.dlg = null; p.versions = p.versions.filter(v => v.id !== a); ['pics', 'bench', 'stab'].forEach(k => { p[k] = p[k].filter(r => r.vid !== a); }); lodPool().forEach(e => { e.users = e.users.filter(u => !(u.pid === p.id && u.vid === a)); }); S.g.lods = lodPool().filter(e => e.users.length); if (U.vexp === a) U.vexp = null; commit(); };
A.doDeleteProfile = () => { const n = P().name; lodPool().forEach(e => { e.users = e.users.filter(u => u.pid !== S.active); }); S.g.lods = lodPool().filter(e => e.users.length); S.profiles = S.profiles.filter(p => p.id !== S.active); S.active = S.profiles[0].id; U.dlg = null; commit(); };
A.newGroup = () => nameDlg('New group', '', 'Create group', 'grpNew');
A.modMenu = a => { const anchor = 'modMenu:' + a; U.menu = U.menu && U.menu.anchor === anchor ? null : { id: 'mrow', mid: a, anchor, fresh: true }; render(); };
A.modNewGroup = a => { U.menu = null; nameDlg('New group', '', 'Create group and move', 'grpNewMove:' + a); };
A.modToGroup = a => { const [mid, gid] = a.split(':'); U.menu = null; change(`Moved ${modName(mid)}`, pp => { pp.mods.find(x => x.id === mid).g = gid; }); };
A.grpAll = a => { const [gid, on] = a.split(':'); U.menu = null; const g = P().groups.find(x => x.id === gid); change(`${g.name}: all ${on === '1' ? 'enabled' : 'disabled'}`, pp => pp.mods.forEach(m => { if (m.g === gid) m.on = on === '1'; })); };
A.grpRename = a => { U.menu = null; const g = P().groups.find(x => x.id === a); nameDlg('Rename group', g.name, 'Rename', 'grpRename:' + a); };
A.nameOk = () => {
  const d = U.dlg, v = d.v.trim(), p = P(); if (!v) return;
  if (d.kind.startsWith('prof') && S.profiles.some(x => x.name.toLowerCase() === v.toLowerCase() && (d.kind !== 'profRename' || x.id !== p.id))) { d.err = 'A profile with that name exists.'; return render(); }
  if (d.kind.startsWith('grp') && p.groups.some(x => x.name.toLowerCase() === v.toLowerCase() && !d.kind.endsWith(':' + x.id))) { d.err = 'A group with that name exists.'; return render(); }
  U.dlg = null;
  if (d.kind === 'profNew') { const np = emptyProfile(v); ensureVersions(np); S.profiles.push(np); S.active = np.id; U.open = {}; return commit(); }
  if (d.kind === 'profDup') { const np = clone(p); Object.assign(np, { id: 'p' + uid(), name: v, bench: [], stab: [], pics: [], events: [], dismissed: [], example: false, pending: null, created: Date.now(), versions: null }); ensureVersions(np); np.versions[0].summary = `Copied from ${p.name}`; S.profiles.push(np); S.active = np.id; return commit(); }
  if (d.kind === 'profRename') { p.name = v; return commit(); }
  if (d.kind === 'grpNew') { const id = uid(); change(`New group ${v}`, pp => { const ui = pp.groups.findIndex(g => g.id === 'ug'); pp.groups.splice(ui < 0 ? pp.groups.length : ui, 0, { id, name: v, open: true }); }); U.focus = 'grp:' + id; return; }
  if (d.kind.startsWith('grpNewMove:')) { const mid = d.kind.split(':')[1], id = uid(); change(`Moved ${modName(mid)} to ${v}`, pp => { const ui = pp.groups.findIndex(g => g.id === 'ug'); pp.groups.splice(ui < 0 ? pp.groups.length : ui, 0, { id, name: v, open: true }); pp.mods.find(x => x.id === mid).g = id; }); return; }
  if (d.kind.startsWith('grpRename')) { const id = d.kind.split(':')[1]; change(`Renamed group to ${v}`, pp => { pp.groups.find(g => g.id === id).name = v; }); }
};
IN.dlgName = v => { U.dlg.v = v; U.dlg.err = ''; render(); };

/* mods */
A.modToggle = a => { const m = P().mods.find(x => x.id === a); change(`${modName(a)} ${m.on ? 'disabled' : 'enabled'}`, p => { p.mods.find(x => x.id === a).on = !m.on; }, { event: `${modName(a)} ${m.on ? 'disabled' : 'enabled'}` }); };
A.grpToggle = a => { const p = P(), gm = p.mods.filter(m => m.g === a), on = !gm.every(m => m.on), g = p.groups.find(x => x.id === a); change(`${g.name}: all ${on ? 'enabled' : 'disabled'}`, pp => pp.mods.forEach(m => { if (m.g === a) m.on = on; }), { event: `${g.name} ${on ? 'enabled' : 'disabled'}` }); };
A.grpFold = a => { const g = P().groups.find(x => x.id === a); g.open = !g.open; commit(); };
A.pmenu = a => { const anchor = 'pmenu:' + a; U.menu = U.menu && U.menu.anchor === anchor ? null : { id: 'pact', anchor, fresh: true, alignLeft: false }; render(); };
A.grpMenu = a => { const anchor = 'grpMenu:' + a; U.menu = U.menu && U.menu.anchor === anchor ? null : { id: 'grp', gid: a, anchor, fresh: true }; render(); };
A.grpMove = a => { const [id, d] = a.split(':'); U.menu = null; moveGroup(id, P().groups.findIndex(g => g.id === id) + +d); U.focus = 'grp:' + id; };
function moveGroup(id, to) { const p = P(), from = p.groups.findIndex(g => g.id === id); if (to < 0 || to >= p.groups.length || to === from) return render(); const g = p.groups[from]; change(`Moved group ${g.name}`, pp => { const [x] = pp.groups.splice(from, 1); pp.groups.splice(to, 0, x); }, { event: 'Mod order changed' }); }
const belowOf = (p, id) => { const i = p.groups.findIndex(x => x.id === id); return p.groups[i + 1] || p.groups.find(x => x.id === 'ug'); };
A.grpDelete = a => { U.menu = null; const p = P(), g = p.groups.find(x => x.id === a), b = belowOf(p, a); confirmDlg(`Delete the group “${esc(g.name)}”?`, b.id === 'ug' ? 'Its mods move to Ungrouped. Nothing is uninstalled.' : `Its mods join ${esc(b.name)}, the group below, and keep their priority. Nothing is uninstalled.`, 'Delete group', 'doDeleteGroup', a, true); };
A.doDeleteGroup = a => { U.dlg = null; const g = P().groups.find(x => x.id === a), to = belowOf(P(), a).id; change(`Deleted group ${g.name}`, p => { p.mods.forEach(m => { if (m.g === a) m.g = to; }); p.groups = p.groups.filter(x => x.id !== a); }); };
A.modMove = a => { const [id, d] = a.split(':'); moveModBy(id, +d); };
function moveModBy(id, d) {
  const p = P(), list = modsInOrder(p), i = list.findIndex(m => m.id === id), j = i + d;
  if (j < 0 || j >= list.length) return;
  const target = list[j];
  change(`Moved ${modName(id)}`, pp => { const l = modsInOrder(pp), m = l.find(x => x.id === id), rest = l.filter(x => x.id !== id), t = rest.find(x => x.id === target.id), ti = rest.indexOf(t); m.g = t.g; rest.splice(d > 0 ? ti + 1 : ti, 0, m); pp.mods = rest; }, { event: 'Mod order changed', toast: false });
  U.focus = 'mod:' + id;
}
function dropMod(id, gid, k) {
  const p = P(); const cur = modsInOrder(p); const m0 = cur.find(x => x.id === id);
  const inG = cur.filter(x => x.g === gid && x.id !== id);
  if (m0.g === gid && inG.indexOf(cur.filter(x => x.g === gid)[k]) === -1 && cur.filter(x => x.g === gid).indexOf(m0) === k) return;
  const gname = p.groups.find(g => g.id === gid).name;
  change(m0.g === gid ? `Moved ${modName(id)}` : `Moved ${modName(id)} to ${gname}`, pp => {
    const l = modsInOrder(pp), m = l.find(x => x.id === id), rest = l.filter(x => x.id !== id), mem = rest.filter(x => x.g === gid);
    m.g = gid; let at;
    if (k < mem.length) at = rest.indexOf(mem[k]); else if (mem.length) at = rest.indexOf(mem[mem.length - 1]) + 1; else at = rest.length;
    rest.splice(at, 0, m); pp.mods = rest;
  }, { event: 'Mod order changed' });
}
IN.modGroup = (v, el) => { const id = el.dataset.id, p = P(); const g = p.groups.find(x => x.id === v); change(`Moved ${modName(id)} to ${g.name}`, pp => { const l = modsInOrder(pp), m = l.find(x => x.id === id), rest = l.filter(x => x.id !== id); m.g = v; rest.push(m); pp.mods = rest; }, { event: 'Mod order changed' }); U.focus = 'mg:' + id; };
A.modRemove = a => {
  const rows = S.profiles.map(q => { const n = (q.versions || []).filter(v => v.snap.mods.some(m => m.id === a && m.on)).length; return `<div class="r"><span class="nm">${esc(q.name)}</span><span class="end"><span class="muted">${n === 0 ? 'No version uses it' : plural(n, 'version')}</span></span></div>`; }).join('');
  openDlg({ t: 'confirm', title: `Delete ${esc(modName(a))}?`, text: 'It is deleted from this device: its files and plugins go. The archive stays in your downloads, and Undo brings it back.', more: `<p style="margin-bottom:6px">The mod will be removed from the following profiles:</p><div class="rows" role="list" aria-label="Profiles">${rows}</div>`, ok: 'Delete mod', act: 'doRemoveMod', arg: a, danger: true });
};
A.doRemoveMod = a => { if (a === 'rlg') (S.g.addons = S.g.addons || {}).lamp = 'removed'; U.dlg = null; const files = new Set([...CAT[a].plugins.map(x => x[0]), ...Object.keys(EXTRA_PLUGINS).filter(f => EXTRA_PLUGINS[f][3] === a)]); change(`Deleted ${modName(a)}`, p => { p.mods = p.mods.filter(m => m.id !== a); p.plugins = p.plugins.filter(x => !files.has(x.f)); }, { event: `${modName(a)} deleted` }); delete U.open[a]; };
A.undo = () => undo();
A.lodManage = () => { const p = P(), b = p.far.built, ids = s => new Set(s.slice(2).split(',').filter(Boolean)), was = b ? ids(b.sig) : new Set(), now = ids(farSig(p)); const m = [...new Set([...now].filter(x => !was.has(x)).concat([...was].filter(x => !now.has(x))))].map(id => p.mods.find(x => x.id === id)).find(Boolean); if (m) { const g = p.groups.find(x => x.id === m.g); if (g) g.open = true; return A.findMod(m.id); } U.q = ''; U.filt = 'all'; U.secs.gengrp = true; U.open.gen = true; U.focus = 'mod:gen'; nav('mods'); };
A.ttwPart = a => { const p = P(), on = (p.ttwParts || {})[a] === false, nm = { anchorage: 'Operation Anchorage', pitt: 'The Pitt', steel: 'Broken Steel', lookout: 'Point Lookout', zeta: 'Mothership Zeta' }[a]; if (!p.ttwOn) return toast('Enable TTW first'); change(`${nm} ${on ? 'enabled' : 'disabled'}`, pp => { pp.ttwParts = { ...(pp.ttwParts || {}), [a]: on }; }, { event: `${nm} ${on ? 'enabled' : 'disabled'}` }); };
A.ttwToggle = () => { const on = !P().ttwOn; change(`TTW ${on ? 'enabled' : 'disabled'}`, p => { p.ttwOn = on; }, { event: `TTW ${on ? 'enabled' : 'disabled'}` }); };
A.ttwCheck = () => job('ttwcheck', 1500, () => { toast(S.g.ttwUpdate ? 'TTW 3.4.1 is ready' : `TTW ${S.g.ttwVer} is the newest`); }, { label: 'Checking TTW' });
A.recDismiss = () => { const p = P(); p.dismissed.push(sig(p)); commit(); };
A.stabShow = () => nav('stab');

/* install a mod */
A.install = () => { const p = P(); openDlg({ t: 'install', step: 'pick', sel: null, ch: {}, page: 0, g: (p.groups.find(g => g.id !== 'ug') || p.groups[0]).id }); };
A.archSel = a => { U.dlg.sel = +a; render(); };
A.instNext = () => {
  const d = U.dlg, a = ARCH[d.sel];
  if (d.step === 'pick') {
    if (a.broken) { d.step = 'error'; return render(); }
    if (a.fomod) { d.step = 'opts'; d.page = 0; const have = new Set(P().mods.map(m => m.id)); d.ch = {}; a.fomod.forEach(g => { d.ch[g.id] = g.kind === 'one' ? g.opts[0][0] : g.opts.filter(o => have.has(o[0])).map(o => o[0]); }); }
    else d.step = 'review';
  } else if (d.step === 'opts') { if (d.page < a.fomod.length - 1) d.page++; else d.step = 'review'; }
  U.dlgFresh = true; render();
};
A.instBack = arg => { const d = U.dlg, a = ARCH[d.sel]; if (arg === 'pick' || d.step === 'error') d.step = 'pick'; else if (d.step === 'review') { if (a.fomod) { d.step = 'opts'; d.page = a.fomod.length - 1; } else d.step = 'pick'; } else if (d.step === 'opts') { if (d.page > 0) d.page--; else d.step = 'pick'; } U.dlgFresh = true; render(); };
A.optPick = arg => { const [g, o, kind] = arg.split(':'), d = U.dlg; if (kind === 'one') d.ch[g] = o; else { const s = new Set(d.ch[g] || []); s.has(o) ? s.delete(o) : s.add(o); d.ch[g] = [...s]; } U.focus = 'opt:' + o; render(); };
IN.instGroup = v => { U.dlg.g = v; };
A.instGo = () => {
  const d = U.dlg, a = ARCH[d.sel]; d.step = 'busy'; U.dlgFresh = true;
  job('install', 2600, () => {
    const plugs = instPlugins(d), labels = optLabels(d);
    U.dlg = null;
    change(`Installed ${modName(a.mod)}`, p => { p.mods.push({ id: a.mod, on: true, g: d.g, at: Date.now(), opts: labels }); const tg = p.groups.find(x => x.id === d.g); if (tg) tg.open = true; plugs.forEach(f => { if (!p.plugins.some(x => x.f === f)) p.plugins.push({ f, on: true }); }); }, { event: `${modName(a.mod)} installed`, toast: `Installed ${modName(a.mod)}` });
    addonAfter(a.mod);
    U.open[a.mod] = true; U.q = ''; U.filt = 'all'; U.focus = 'mod:' + a.mod; nav('mods');
  }, { label: 'Installing' });
};
A.instCancel = () => { delete J.install; U.dlg.step = 'review'; render(); };

/* load order */
/* Enabling lives on Installed only. Load order can only show a plugin's mod there. */
A.plugShow = f => { const m = pinfo(f).mod; nav('mods'); if (m) U.open[m] = true; render(); };
A.sortGo = () => { U.dlg = null; const p = P(); U.sortPrev = { pid: p.id, ...sortMoves(p) }; U.lfilt = 'all'; nav('load'); };
A.sortCancel = () => { U.sortPrev = null; render(); };
A.sortApply = () => { const pr = U.sortPrev; U.sortPrev = null; change(`Sorted: ${plural(pr.moves.length, 'move')}`, p => applyVisOrder(p, pr.sorted), { event: 'Load order sorted' }); };
function applyVisOrder(p, files) { const vis = new Set(visPlugins(p).map(x => x.f)); const queue = files.map(f => p.plugins.find(x => x.f === f)); p.plugins = p.plugins.map(x => vis.has(x.f) ? queue.shift() : x); }
function movePlugin(f, to) { const p = P(), vis = visPlugins(p).map(x => x.f), from = vis.indexOf(f); if (to < 0 || to >= vis.length || to === from) return render(); vis.splice(from, 1); vis.splice(to, 0, f); change(`Moved ${f}`, pp => applyVisOrder(pp, vis), { event: 'Load order changed', toast: false }); U.focus = 'plug:' + f; }

/* LOD */
A.farQ = a => { const p = P(); p.far.q = a; p.far.fine = null; commit(); };
A.fine = a => { const p = P(), [k, v] = a.split(':'); p.far.rp = null; const base = p.far.fine || { tex: { performance: 256, balanced: 512, high: 1024 }[p.far.q], dist: { performance: 2, balanced: 3, high: 5 }[p.far.q], trees: { performance: 'sparse', balanced: 'normal', high: 'dense' }[p.far.q], plants: p.far.q === 'high' }; base[k] = k === 'tex' ? +v : k === 'plants' ? v === 'true' : v; p.far.fine = base; U.focus = `fine:${k === 'plants' ? 'plants:' + !base.plants : a}`; commit(); };
IN.fineDist = v => { const p = P(); A.fine('dist:' + v); p.far.fine.dist = +v; commit(); };
A.fineReset = () => lodRestoreAsk();
A.fineUndo = () => lodUndoRestore();
A.plugLock = a => { const x = P().plugins.find(y => y.f === a); x.lock = !x.lock; commit(); };
A.farBuild = a => {
  const p = P(); if (a === 'go') nav('far'); if (J['far:' + p.id]) return;
  const pid = p.id;
  job('far:' + pid, 9000, () => { const pp = prof(pid); if (!pp) return; pp.far.built = { sig: farSig(pp), q: pp.far.q, fine: clone(pp.far.fine), t: Date.now(), size: +farSize(pp).toFixed(1), n: pp.mods.filter(m => m.on).length }; lodRecord(pp, pp.far.built); toast(`LOD for ${pp.name} is ready`); commit(); }, { label: 'Building LOD' });
};
A.lodMissing = k => { const t = lodTypes(P(), null).find(x => x.k === k); if (!t || !t.miss) return; openDlg({ t: 'confirm', title: `Missing ${t.n.toLowerCase()} LOD`, text: esc(t.miss[2]), more: `<ul class="muted" style="margin:8px 0 0;padding-left:20px">${t.miss[3].map(x => `<li>${esc(x)}</li>`).join('')}</ul>`, ok: 'Close', act: 'dlgClose', cancel: 'Open Installed', cancelAct: 'lodManage' }); };
A.farCancel = () => confirmDlg('Stop the LOD build?', 'The LOD you had stays in location.', 'Stop build', 'doFarCancel', '', true);
A.doFarCancel = () => { U.dlg = null; delete J['far:' + P().id]; render(); };
A.cancelJob = a => { delete J[a]; render(); };
A.jobCancel = a => { cancelJob(a); };

/* tests */
A.stabSuite = a => { U.stabSuite = a === 'rapid' ? 'rapid' : 'ext'; render(); };
A.stabGo = a => {
  /* The button on the page runs the chosen test; the Home banner, the palette and a recommendation run the Extended one, the test that counts. */
  const p = P(); if (U.page !== 'stab') nav('stab'); if (J['stab:' + p.id]) return render();
  const suite = a === 'tab' ? U.stabSuite : 'ext', rapid = suite === 'rapid', cells = STAB_SUITES[suite].places;
  const pid = p.id, sg = sig(p), fail = S.g.scen.stab, vid = p.pending ? null : p.cur;
  job('stab:' + pid, rapid ? 3000 : 9000, () => { const pp = prof(pid); pp.stab.push({ vid, t: Date.now(), ok: true, suite, cells, crashes: 0, hitches: 1 + Math.floor(Math.random() * 3), mins: STAB_SUITES[suite].mins }); if (!rapid && !pp.stable.some(s => s.sig === sg)) pp.stable.push({ sig: sg, t: Date.now() }); toast(rapid ? 'Rapid test passed. The setup still needs an Extended test to count as tested' : 'Stability test passed. This setup is now Tested stable'); commit(); },
    { label: STAB_SUITES[suite].name + ' stability test', suite, failAt: fail ? 0.55 : null, fail: () => { const pp = prof(pid); pp.stab.push({ vid, t: Date.now(), ok: false, suite, cells: Math.round(cells * 0.55), crashes: 1, hitches: 3, mins: 4, where: 'Freeside' }); toast('Stability test crashed in Freeside. See the log'); U.secs.fulllog = true; U.logF = 'err'; commit(); } });
};
A.benchGo = a => {
  const p = P(); if (a === 'pal') nav('bench'); if (J['bench:' + p.id]) return; const pid = p.id, vid = p.pending ? null : p.cur, setNow = bsRun(p);
  job('bench:' + pid, 6000, () => { const pp = prof(pid); const last = pp.bench[pp.bench.length - 1]; const base = last ? last.avg : 70 - pp.mods.filter(m => m.on).length; const avg = Math.max(30, Math.round(base + (Math.random() * 6 - 3))); pp.bench.push({ vid, t: Date.now(), avg, low: Math.round(avg * (0.6 + Math.random() * 0.08)), ft: +(1000 / avg).toFixed(1), p99: +(1000 / avg * 1.7).toFixed(1), set: setNow }); toast(`Benchmark done: ${avg} fps average`); commit(); }, { label: 'Benchmark' });
};
A.picsFail = () => { U.picsWhy = 'profile: the engine ended with status 70 after 311 s'; U.picsFail = { place: 'Novac', why: 'not reached within 120 s', log: 'error: scene: location novac was not reached within 120 s (screen Menu, top menu 0x0)\nscene: goodsprings ready; picture kept' }; U.picsLogOpen = false; render(); };
A.picsCopy = () => { try { navigator.clipboard.writeText(U.picsWhy + '\n' + (U.picsFail ? U.picsFail.place + ': ' + U.picsFail.why : '')).catch(() => {}); } catch (e) { /* the clipboard may be blocked */ } toast('Copied'); };
A.picsLog = () => { U.picsLogOpen = !U.picsLogOpen; render(); };
A.picsExport = () => { toast('Log exported to Downloads'); };
A.picsGo = a => { U.picsRounds = (U.picsRounds || 0) + 1; if (U.picsRounds % 3 === 0 && !J['pics:' + P().id]) { A.picsFail(); return; } const [ap, av] = String(a || '').split(':'), p = (ap && prof(ap)) || P(), pid = p.id, vid = av || p.cur; if (J['pics:' + pid]) { U.picsWhy = 'Pictures are already being taken.'; render(); return; } U.picsWhy = ''; U.picsFail = null; job('pics:' + pid, 5000, () => { const pp = prof(pid), v = pp.versions.find(x => x.id === vid) || pp.versions[pp.versions.length - 1], on = id => v.snap.mods.some(m => m.id === id && m.on); pp.pics.push({ id: uid(), t: Date.now(), q: pp.far.q, trees: on('wfo'), look: on('nsk') ? 1 : 0, vid: v.id }); toast(`New pictures of ${pp.name} · ${vName(v)}`); U.picsWhy = ''; commit(); }, { label: 'Taking pictures', end: () => { U.picsWhy = ''; } }); };
IN.logQ = v => { U.logQ = v; render(); };
A.forgetStable = a => { const p = P(); p.stable.splice(+a, 1); commit(); };

/* play */
let playT = null;
A.play = () => {
  if (U.run || gameJob() || (U.play && U.play.state === 'checking')) return;
  const list = checks(P()); U.play = { state: 'checking', i: 0, list }; nav('home');
  clearInterval(playT);
  playT = setInterval(() => {
    const pl = U.play; if (!pl || pl.state !== 'checking') { clearInterval(playT); return; }
    const c = pl.list[pl.i];
    if (c.st === 'fail') { pl.state = 'failed'; pl.stopAt = pl.i; clearInterval(playT); return render(); }
    pl.i++;
    if (pl.i >= pl.list.length) { clearInterval(playT); if (pl.list.some(x => x.st === 'warn')) pl.state = 'warned'; else startGame(); }
    render();
  }, 380);
};
A.playCancel = () => { clearInterval(playT); U.play = null; render(); };
A.playAnyway = () => startGame();
function startGame() { U.play = { state: 'starting' }; render(); setTimeout(() => { if (!U.play || U.play.state !== 'starting') return; U.play = null; U.run = { pid: S.active, start: Date.now() }; ensureTick(); render(); }, 1500); }
A.stopGame = () => { const r = U.run; if (!r) return; const mins = Math.max(1, Math.floor((Date.now() - r.start) / 1000)) / 60; S.g.sessions.push({ t: Date.now(), mins, pid: r.pid }); U.run = null; toast(`Played ${hm(mins)}. Added to your playtime`); commit(); };

/* TTW flow */
A.ttwStart = a => { U.dlg = null; U.ttwFlow = { step: a === 'update' ? 2 : 0 }; if (!S.g.fo3Path && !J['find:fo3']) A.findFolder('fo3'); nav('ttw'); };
A.ttwNext = () => { U.ttwFlow.step++; render(); };
A.ttwBack = () => { U.ttwFlow.step = Math.max(0, U.ttwFlow.step - 1); render(); };
A.ttwClose = () => { U.ttwFlow = null; nav('mods'); };
A.ttwInstall = () => { if (!ttwRoom(S.g.storeFree)) return; job('ttw', 8000, () => { S.g.ttwInstalled = true; S.g.ttwUpdate = false; P().ttwOn = true; if (U.ttwFlow) U.ttwFlow.step = 3; toast('Tale of Two Wastelands installed'); commit(); }, { label: 'Installing TTW' }); };

/* folders, storage */
/* the game and Fallout 3 pickers open with the loading line while the disks are scanned, as the app's do; a short
   timed state stands in for the scan */
const SCAN_KINDS = ['fnv', 'fo3', 'wfnv', 'wfo3'], SCAN_MS = 900;
A.pickFolder = a => {
  const d = { t: 'folder', kind: a, sel: null };
  if (SCAN_KINDS.includes(a)) {
    d.scan = Date.now() + SCAN_MS;
    setTimeout(() => { delete d.scan; if (U.dlg === d) render(); }, SCAN_MS);
  }
  openDlg(d);
};
// The row for a folder the list does not show: the system dialog opens in the app; the demo keeps the list as it is.
A.folderOther = () => { U.focus = 'folder:other'; render(); };
A.folderSel = a => { U.dlg.sel = +a; U.focus = 'folder:' + a; render(); };
A.folderOk = () => {
  const d = U.dlg, k = d.kind, f = FOLDERS[k.replace(/^w/, '')][d.sel]; U.dlg = null; U.focus = U.ret;
  if (k === 'fnv') { S.g.gamePath = f[1]; S.g.gameOk = f[2]; if (f[2]) { S.g.scen.game = false; } else toast('No FalloutNV.exe in that folder'); }
  if (k === 'fo3') { if (f[2]) { S.g.fo3Path = f[1]; S.g.scen.fo3 = false; } else toast('No Fallout 3 in that folder'); }
  if (k === 'store') { S.g.storePath = f[1]; S.g.storeFree = f[3]; S.g.scen.disk = f[3] < 20; }
  if (k === 'wfnv') { S.wiz.game = { path: f[1], ok: f[2] }; if (f[2]) S.g.scen.game = false; }
  if (k === 'wfo3') { S.wiz.fo3 = { path: f[1], ok: f[2] }; if (f[2]) S.g.scen.fo3 = false; }
  if (k === 'ttwfile') { if (f[2]) { UT.found = true; UT.watch = false; UT.path = f[1]; } else toast('That is not the TTW installer file'); }
  if (k === 'wstore') S.wiz.store = { path: f[1], free: f[3] };
  commit();
};
A.findFolder = a => job('find:' + a, 1500, () => {
  if (a === 'fnv') { if (S.g.scen.game) toast('Not found in your Steam or GOG libraries. Try Browse'); else { S.g.gamePath = FOLDERS.fnv[0][1]; S.g.gameOk = true; } }
  if (a === 'fo3') { if (S.g.scen.fo3) toast('Fallout 3 not found. Try Browse'); else { S.g.fo3Path = FOLDERS.fo3[0][1]; } }
  if (a === 'wfnv') S.wiz.game = S.g.scen.game ? { path: null, ok: false } : { path: FOLDERS.fnv[0][1], ok: true };
  if (a === 'wfo3') S.wiz.fo3 = S.g.scen.fo3 ? { path: null, ok: false } : { path: FOLDERS.fo3[0][1], ok: true };
  commit();
}, { label: 'Looking for the folder' });
A.cleanCache = () => { if (S.g.cache < 0.1) { toast('The download cache is already empty'); return render(); } confirmDlg('Clean up the download cache?', `Frees ${S.g.cache.toFixed(1)} GB. These are archives of mods you already installed; you can download them again.`, 'Clean up', 'doClean'); };
A.doClean = () => { U.dlg = null; const c = S.g.cache; S.g.cache = 0; S.g.storeFree = Math.round(S.g.storeFree + c); commit(); };
A.repairEngine = () => job('repair', 3000, () => { S.g.scen.engine = false; toast('Engine repaired'); commit(); }, { label: 'Repairing the engine' });

/* system */
function autoCheck() { if (S.g.autoCheck && Date.now() - S.g.lastCheck > 5 * 60000 && !J.check) A.checkUpdates(); }
A.checkUpdates = a => { if (a === 'go') { U.page = 'system'; U.scrollTop = true; } job('check', 1800, () => { S.g.lastCheck = Date.now(); commit(); }, { label: 'Checking for updates' }); };
A.tbBack = () => confirmDlg(`Go back to Raul’s Toolbox ${S.g.tbPrev}?`, 'The version you had before the update is put back. Your profiles, mods and settings stay. The update is offered again.', 'Go back', 'doTbBack');
A.doTbBack = () => { U.dlg = null; S.g.tbVer = S.g.tbPrev; S.g.tbPrev = null; U.justUpdated = false; commit(); };
A.update = () => { U.updErr = false; job('update', 7000, () => { S.g.tbPrev = S.g.tbVer; S.g.tbVer = TB().nw; U.justUpdated = true; U.vopen = 'toolbox'; toast(`Updated to Raul's Toolbox ${TB().nw}`); commit(); }, { label: 'Updating', failAt: S.g.scen.dl ? 0.35 : null, fail: () => { U.updErr = true; toast('The download stopped'); render(); } }); };
A.engUpdate = () => { if (J.engup) return; U.engErr = false; const nw = engNw(); job('engup', 5000, () => { S.g.engPrev = S.g.engine; if (!S.g.builds.includes(nw)) S.g.builds.unshift(nw); S.g.engine = nw; U.vopen = 'engine'; toast(`Engine ${nw} will run the game from the next start. ${S.g.engPrev} is kept`); commit(); }, { label: 'Updating the engine', failAt: S.g.scen.dl ? 0.4 : null, fail: () => { U.engErr = true; render(); } }); };
A.updateAll = () => { if (J.update || J.engup) return; if (updAvail()) A.update(); if (engUpd()) A.engUpdate(); };
A.engBack = () => confirmDlg(`Go back to engine ${S.g.engPrev}?`, `The game runs on ${S.g.engPrev} from the next start. The engine update is offered again. Your profiles, mods and settings stay.`, 'Go back', 'doEngBack');
A.doEngBack = () => { U.dlg = null; S.g.engine = S.g.engPrev; S.g.engPrev = null; commit(); };
A.useBuild = a => confirmDlg(`Use engine ${a}?`, `The game runs on ${a} from the next start. You can switch back here.`, `Use ${a}`, 'doUseBuild', a);
A.doUseBuild = a => { U.dlg = null; S.g.engine = a; commit(); };
A.removeBuild = a => confirmDlg(`Remove engine ${a}?`, 'You can’t switch back to it after this.', 'Remove', 'doRemoveBuild', a, true);
A.doRemoveBuild = a => { U.dlg = null; S.g.builds = S.g.builds.filter(b => b !== a); commit(); };
A.mlUpdate = () => job('ml', 2500, () => { S.g.mlAt = Date.now(); S.g.mlNew = ML_NEW; toast(`LOOT rules updated: ${plural(ML_NEW, 'new message')}`); commit(); }, { label: 'Updating the LOOT rules' });
A.partsRead = () => { if (J.parts) return; job('parts', 1200, () => { commit(); }, { label: 'Reading the engine and the LOOT rules' }); };
A.docRun = () => { S.g.docRun = Date.now(); job('doctor', 11 * 320, () => { commit(); }, { label: 'Doctor' }); };

/* settings */
IN.gfx = (v, el) => { if (el.dataset.id === 'cap') { if (v === 'Custom…') { const n = +gsG().cap; U.capEdit = true; U.capErr = ''; U.capDraft = n >= 20 ? String(n) : '144'; return render(); } U.capEdit = false; U.capErr = ''; } const g = gsW(); g[el.dataset.id] = v; if (el.dataset.id === 'display' && !gsSizes().includes(g.res)) g.res = gsSizes()[gsSizes().length - 1]; gsDone(); };
A.gfxSeg = a => { const [k, v] = a.split(':'); gsW()[k] = v; gsDone(); };
A.gfxVsync = () => { const g = gsW(); g.vsync = !gsVal(null, { id: 'vsync', def: true }); gsDone(); };
A.benchWin = a => { S.g.benchWin = a; commit(); };
A.engChan = a => { S.g.engChan = a; commit(); };
A.gset = a => { if (a === 'motion') S.g.motion = !S.g.motion; else S.g[a] = !S.g[a]; commit(); };
A.resetAll = () => confirmDlg('Start setup again?', 'Raul’s Toolbox forgets every choice, profile change and test result, then runs setup from the start. Your game folder is not touched.', 'Start setup again', 'doReset', '', true);
A.doReset = () => { U.gsDraft = null; store.clear(); for (const k of Object.keys(J)) delete J[k]; S = fresh(); Object.assign(U, { page: 'home', dlg: null, menu: null, play: null, run: null, undo: {}, sortPrev: null, ttwFlow: null, open: {}, justUpdated: false, updErr: false }); commit(); };

/* wizard */
const W = () => S.wiz;
A.wizNext = () => { const w = W(); const v = wizSteps().map(x => x[1]); w.step = v[Math.min(v.length - 1, v.indexOf(w.step) + 1)]; wizEnter(); U.focus = null; U.scrollTop = true; commit(); };
A.wizBack = () => { const w = W(); const v = wizSteps().map(x => x[1]); w.step = v[Math.max(0, v.indexOf(w.step) - 1)]; wizEnter(); U.scrollTop = true; commit(); };
A.wizModsLater = () => { W().modsLater = true; A.wizNext(); };
A.wizImport = () => openDlg({ t: 'ml', k: 'import', step: 'pick', sel: null });
function wizEnter() {
  const w = W();
  if (w.step === 1 && !w.game && !J['find:wfnv']) A.findFolder('wfnv');
  if (w.step === 2 && !w.store) { const f = FOLDERS.store[1]; w.store = { path: f[1], free: S.g.scen.disk ? 11 : f[3] }; }
  if (w.step === 4 && !w.fo3 && !J['find:wfo3']) A.findFolder('wfo3');
  if (w.step === 6 && wizHasMods(w)) { /* Mods: an imported collection's profile is made now, so its mods can go into it */
    if ((w.prof === 'mimport' || w.prof === 'nexus') && !w.mlPid) { const np = emptyProfile('My list'); np.ttwOn = w.ttw === 'added'; ensureVersions(np); S.profiles.push(np); w.mlPid = np.id; }
    wizSetupEnter(w); const p = wizTargetOf(w), L = wizListOf(w); if (p) S.active = p.id;
    UM.open = L ? L.id : null; UM.q = ''; UM.filt = 'all'; U.secs.s_nexus = true;
  }
  if (w.step === 7 && SEED.some(x => x.id === w.prof) && !w.qSet) { w.q = SEED.find(x => x.id === w.prof).q; }
}
A.wizEngine = () => { U.wEngErr = false; job('wengine', 4200, () => { W().engine = true; commit(); }, { label: 'Installing the engine', failAt: S.g.scen.dl ? 0.4 : null, fail: () => { U.wEngErr = true; render(); } }); };
A.wizTtw = a => { const w = W(); if (a === 'skip') w.ttw = 'skipped'; if (a === 'undo') w.ttw = null; if (a === 'add') { if (!ttwRoom(W().store ? W().store.free : 0)) return; job('wttw', 6000, () => { W().ttw = 'added'; S.g.ttwInstalled = true; commit(); }, { label: 'Installing TTW' }); return; } commit(); };
A.wizProf = a => { const w = W(); if (a !== w.prof) wizSetupRestore(w, w.prof); w.prof = a; w.qSet = false; U.focus = 'wizProf:' + a; commit(); };
A.wizQ = a => { W().q = a; W().qSet = true; commit(); };
A.wizFar = a => { const w = W(); if (a === 'later') w.far = 'later'; if (a === 'undo') w.far = null; if (a === 'build') { job('wfar', 6000, () => { W().far = 'built'; commit(); }, { label: 'Building LOD' }); return; } commit(); };
A.wizFinish = () => {
  const w = W(), g = S.g;
  g.gamePath = w.game.path; g.gameOk = true; g.storePath = w.store.path; g.storeFree = w.store.free; g.ttwInstalled = w.ttw === 'added'; g.fo3Path = w.fo3 && w.fo3.ok ? w.fo3.path : null;
  if (w.prof === 'empty') { const np = emptyProfile('My profile'); ensureVersions(np); S.profiles.push(np); S.active = np.id; } else S.active = w.mlPid && (w.prof === 'mimport' || w.prof === 'nexus') ? w.mlPid : w.prof;
  /* the mods left for later are what the LOD step said were still to install; a start that was left for another one gets its own mods back */
  g.modsLater = wizHasMods(w) && wizModsOpen(w);
  Object.keys(w.snap || {}).forEach(id => { if (id !== S.active) wizSetupRestore(w, id); }); w.snap = {};
  if (!g.modsLater && w.prof === 'beaut') seedBeautiful(); /* before the first LOD is recorded, so it matches the mods */
  const p = P(); p.far.q = w.q; const cv = p.versions.find(v => v.id === p.cur); if (cv) cv.snap.far.q = w.q; /* the quality picked in setup is part of the first version */
  if (w.far === 'built') p.far.built = { sig: farSig(p), q: p.far.q, fine: null, t: Date.now(), size: +farSize(p).toFixed(1), n: p.mods.filter(m => m.on).length };
  w.done = true; U.page = 'home'; U.scrollTop = true; UM.open = null;
  commit();
};

/* test situations panel */
A.scenClose = () => { U.scen = false; render(); };
A.scen = a => { const s = S.g.scen; s[a] = !s[a]; if (a === 'disk') { if (s.disk) { S.g.storeFreeWas = S.g.storeFree; S.g.storeFree = 11; } else S.g.storeFree = S.g.storeFreeWas || 142; } if (a === 'game' && !s.game) S.g.gameOk = !!S.g.gamePath || S.g.gameOk; U.focus = 'scen:' + a; commit(); };
A.scenHistory = () => { const now = Date.now(); const ids = S.profiles.map(p => p.id); [[9, 134], [6, 88], [4, 41], [2, 152], [1, 74]].forEach(([d, m], i) => S.g.sessions.push({ t: now - d * DAY, mins: m, pid: ids[i % ids.length] })); S.g.sessions.sort((a, b) => a.t - b.t); toast('Play history added'); commit(); };
A.scenTtwUpd = () => { S.g.ttwUpdate = true; toast('TTW reports an update'); commit(); };

/* dispatch */
function run(act, arg, el, ev) { if (U.dlg && U.dlg.t === 'notice' && el && el.closest && el.closest('.dlg') && !/^(dlgClose|copyDetails|openLog|noop)$/.test(act)) U.dlg = null; /* an action in a notice's Details dialog closes it */ if (A[act]) A[act](arg, el, ev); }
document.addEventListener('click', ev => {
  const el = ev.target.closest('[data-act]');
  if (U.menu && !ev.target.closest('.menu,.ui-menu') && !(el && el.dataset.k === U.menu.anchor)) { U.menu = null; if (!el) return render(); }
  if (!el || el.disabled) return;
  /* whole-row actions: nested form fields and drag handles keep their own behaviour */
  if (ev.target.closest('[data-grip]')) return;
  const fld = ev.target.closest('input,select,textarea,label'); if (fld && el.contains(fld) && fld !== el) return;
  if (el.dataset.act === 'scrim' && ev.target !== el) return;
  if (el.closest('.menu,.ui-menu')) U.menu = null;
  run(el.dataset.act, el.dataset.arg, el, ev);
});
document.addEventListener('input', ev => { const el = ev.target; if (el.dataset && el.dataset.in && el.tagName !== 'SELECT') { if (IN[el.dataset.in]) IN[el.dataset.in](el.value, el); else { U[el.dataset.in] = el.value; render(); } } });
IN.logRun = v => { U.logRun = v; render(); };
document.addEventListener('change', ev => { const el = ev.target; if (el.tagName === 'SELECT' && el.dataset.in && IN[el.dataset.in]) IN[el.dataset.in](el.value, el); });
IN.palQ = v => { if (!U.pal) return; U.pal.q = v; U.pal.i = 0; render(); };
IN.q = v => { U.q = v; render(); };
IN.lq = v => { U.lq = v; render(); };

function afterDraw() {
  const jq = document.querySelector('.jscroll[data-cur]');
  if (jq && jq.dataset.cur !== U.jqSeen) { U.jqSeen = jq.dataset.cur; const c = jq.children[+jq.dataset.cur]; if (c) jq.scrollTop = Math.max(0, c.offsetTop - c.offsetHeight); }
  if (U.picSeen !== U.picPlace + U.picWorld) { const st = document.querySelector('.places.strip'), b = st && st.querySelector('[aria-pressed="true"]'); if (b) { U.picSeen = U.picPlace + U.picWorld; const l = b.offsetLeft - st.offsetLeft; if (l < st.scrollLeft || l + b.offsetWidth > st.scrollLeft + st.clientWidth) st.scrollLeft = l - 24; } }
  if (U.dlgFresh) { U.dlgFresh = false; const d = document.querySelector('.dlg'); if (d) { const f = ['input', '[aria-selected="true"]', '.picker [tabindex="0"]', '.opt', '[data-k="dlgok"]', '.cca .btn.primary:not(:disabled)', '.cca .btn.danger', '.btn'].map(q => d.querySelector(q)).find(Boolean); if (f) f.focus(); } }
}

/* keyboard */
document.addEventListener('keydown', ev => {
  const k = ev.key, t = ev.target, typing = t.tagName === 'INPUT' || t.tagName === 'SELECT';
  if (ev.ctrlKey && ev.shiftKey && (k === 'D' || k === 'd')) { ev.preventDefault(); U.scen = !U.scen; return render(); }
  if (ev.ctrlKey && (k === 'k' || k === 'K')) { ev.preventDefault(); if (S.wiz.done) U.pal ? (U.pal = null, render()) : A.palette(); return; }
  if (k === 'Escape') {
    if (U.menu) { const a = U.menu.anchor; U.menu = null; U.focus = a; return render(); }
    if (U.fzoom) return A.zoomClose();
    if (U.pal) { U.pal = null; U.focus = U.ret; return render(); }
    if (U.dlg) { if (!(U.dlg.t === 'install' && U.dlg.step === 'busy')) closeDlg(); return; }
    if (U.scen) { U.scen = false; return render(); }
    if (U.drag) { U.drag = null; return render(); }
  }
  if (U.pal) {
    const n = palItems().length;
    if (k === 'ArrowDown') { ev.preventDefault(); U.pal.i = (U.pal.i + 1) % Math.max(1, n); return render(); }
    if (k === 'ArrowUp') { ev.preventDefault(); U.pal.i = (U.pal.i - 1 + n) % Math.max(1, n); return render(); }
    if (k === 'Enter') { ev.preventDefault(); return A.palGo(U.pal.i); }
  }
  if (U.menu && (k === 'ArrowDown' || k === 'ArrowUp' || k === 'Home' || k === 'End')) {
    ev.preventDefault(); const items = [...document.querySelectorAll('.menu .mi:not(:disabled)')]; const i = items.indexOf(document.activeElement);
    const j = k === 'Home' ? 0 : k === 'End' ? items.length - 1 : (i + (k === 'ArrowDown' ? 1 : -1) + items.length) % items.length; items[j] && items[j].focus(); return;
  }
  if (U.menu && k === 'Tab') { U.menu = null; render(); }
  if (k === 'Tab' && (U.dlg || U.pal)) {
    const box = document.querySelector('.dlg'); if (!box) return; const f = [...box.querySelectorAll('button:not(:disabled),input,select,[tabindex="0"]')]; if (!f.length) return;
    const i = f.indexOf(document.activeElement);
    if (ev.shiftKey && (i <= 0)) { ev.preventDefault(); f[f.length - 1].focus(); } else if (!ev.shiftKey && (i === f.length - 1 || i < 0)) { ev.preventDefault(); f[0].focus(); }
    return;
  }
  if ((k === 'ArrowDown' || k === 'ArrowUp') && t.closest && t.closest('.picker') && t.getAttribute('role') === 'option') { ev.preventDefault(); const opts = [...t.closest('.picker').querySelectorAll('[role="option"][tabindex="0"]')]; const none = !t.closest('.picker').querySelector('[aria-selected="true"]'); const i = none && k === 'ArrowDown' ? -1 : opts.indexOf(t); const n = opts[i + (k === 'ArrowDown' ? 1 : -1)]; if (n) { n.click(); n.focus(); } return; }
  /* Enter is the dialog's primary action (Space still picks an option; a focused plain button keeps its own Enter) */
  /* the Nexus key field: Enter checks the key now, without waiting for the pause after typing */
  if (k === 'Enter' && t.dataset && t.dataset.in === 'nxKey') { ev.preventDefault(); clearTimeout(NX.deb); NX.draft = t.value; if (t.value.trim()) nxSave(); return; }
  if (k === 'Enter' && U.dlg && !ev.shiftKey && t.tagName !== 'TEXTAREA') {
    const box = document.querySelector('.dlg');
    if (box && box.contains(t)) {
      const plainBtn = t.tagName === 'BUTTON' && !t.getAttribute('role');
      if (!plainBtn) {
        ev.preventDefault();
        if (U.dlg.t === 'name') { A.nameOk(); return; }
        if ((t.getAttribute('role') === 'option') && t.dataset.act) t.click();
        const go = () => { const p = [...document.querySelectorAll('.dlg .cca .btn.primary:not(:disabled), .dlg .cca .btn.danger:not(:disabled)')].pop(); if (p) p.click(); };
        if (t.getAttribute('role') === 'option') requestAnimationFrame(() => requestAnimationFrame(go)); else go();
        return;
      }
    }
  }
  if (ev.altKey && (k === 'ArrowUp' || k === 'ArrowDown') && t.dataset && t.dataset.move) {
    ev.preventDefault(); const d = k === 'ArrowUp' ? -1 : 1;
    if (t.dataset.move === 'mod') moveModBy(t.dataset.k.slice(4), d);
    if (t.dataset.move === 'group') { const id = t.dataset.k.slice(4); moveGroup(id, P().groups.findIndex(g => g.id === id) + d); U.focus = 'grp:' + id; }
    if (t.dataset.move === 'plugin' && !U.sortPrev) { const f = t.dataset.id; movePlugin(f, visPlugins(P()).map(x => x.f).indexOf(f) + d); }
    return;
  }
  if ((k === 'Enter' || k === ' ') && t.getAttribute && t.getAttribute('role') !== null && t.tagName !== 'BUTTON' && t.dataset && t.dataset.act) { ev.preventDefault(); t.dispatchEvent(new MouseEvent('click', { bubbles: true })); return; }
  if (k === '?' && !typing && !U.dlg && S.wiz.done) { ev.preventDefault(); A.shortcuts(); }
});

/* drag: pointer events, a lifted ghost and a drop line; Alt+Up/Down does the same from the keyboard */
document.addEventListener('pointerdown', ev => {
  const g = ev.target.closest('[data-grip]'); if (!g || ev.button !== 0 || U.sortPrev) return;
  ev.preventDefault();
  U.drag = { kind: g.dataset.grip, id: g.dataset.id, sx: ev.clientX, sy: ev.clientY, x: ev.clientX, y: ev.clientY, moved: false };
});
document.addEventListener('pointermove', ev => {
  const D = U.drag; if (!D) return;
  D.x = ev.clientX; D.y = ev.clientY;
  if (!D.moved && Math.hypot(D.x - D.sx, D.y - D.sy) < 5) return;
  D.moved = true;
  if (D.kind === 'mod') {
    const els = document.elementsFromPoint(D.x, D.y); const card = els.map(e => e.closest && e.closest('[data-groupcard]')).find(Boolean);
    if (card) { D.toG = card.dataset.groupcard; const rows = [...card.querySelectorAll('.mrow[data-mod]')].filter(r => r.dataset.mod !== D.id); D.toI = rows.length && !card.querySelector('.mrow[data-mod]') ? rows.length : rows.filter(r => { const b = r.getBoundingClientRect(); return b.top + b.height / 2 < D.y; }).length; if (!rows.length) D.toI = 0; if (card.querySelector('.rows') === null) D.toI = P().mods.filter(m => m.g === D.toG && m.id !== D.id).length; }
  } else if (D.kind === 'group') {
    const cards = [...document.querySelectorAll('[data-groupcard]')].filter(c => c.dataset.groupcard !== D.id);
    D.to = cards.filter(c => { const b = c.getBoundingClientRect(); return b.top + Math.min(b.height / 2, 40) < D.y; }).length;
  } else if (D.kind === 'plugin') {
    const rows = [...document.querySelectorAll('.mrow[data-plugin]')].filter(r => r.dataset.plugin !== D.id);
    D.to = rows.filter(r => { const b = r.getBoundingClientRect(); return b.top + b.height / 2 < D.y; }).length;
  }
  const sc = document.querySelector('.mscroll'); if (sc) { const b = sc.getBoundingClientRect(); if (D.y < b.top + 24) sc.scrollTop -= 10; if (D.y > b.bottom - 24) sc.scrollTop += 10; }
  render();
});
document.addEventListener('pointerup', () => {
  const D = U.drag; if (!D) return; U.drag = null;
  if (!D.moved) return render();
  if (D.kind === 'mod' && D.toG) dropMod(D.id, D.toG, D.toI);
  else if (D.kind === 'group' && D.to != null) moveGroup(D.id, D.to);
  else if (D.kind === 'plugin' && D.to != null) movePlugin(D.id, D.to);
  else render();
});

/* versions: revert or pick a later one; the list stays */
A.vexp = a => { U.vexp = U.vexp === a ? null : a; render(); };
A.vRevert = a => {
  U.menu = null; const p = P(), v = p.versions.find(x => x.id === a), cur = p.versions.find(x => x.id === p.cur);
  const later = cur && v.t > cur.t;
  confirmDlg(later ? `Go to ${esc(vName(v))}?` : `Revert to ${esc(vName(v))}?`, `Mods and order become “${esc(v.summary)}” again. Other versions stay in the list.${p.pending ? ' Changes you have not saved are dropped.' : ''}`, later ? 'Use this version' : 'Revert', 'doRevert', a);
};
A.vRevertStable = () => { const v = lastStable(P()); if (v) A.vRevert(v.id); };
A.doRevert = a => {
  U.dlg = null; const p = P(), v = p.versions.find(x => x.id === a);
  applySnap(p, v.snap); p.cur = v.id; p.pending = null; U.undo[p.id] = []; U.sortPrev = null;
  commit();
};
/* a version is made only when the player saves */
A.vbarX = () => { const p = P(); U.vbarGone = p && p.pending; render(); };
A.vChanges = () => openDlg({ t: 'changes', step: 'list', name: '', err: '' });
A.vlineUndo = a => {
  const p = P(), { cur } = vchanges(p), sn = cur.snap, [k, id] = [a.slice(0, a.indexOf(':')), a.slice(a.indexOf(':') + 1)];
  if (k === 'mod') p.mods.find(m => m.id === id).on = sn.mods.find(m => m.id === id).on;
  else if (k === 'add') takeOutMod(p, id);
  else if (k === 'rem') restoreMod(p, sn, id);
  else if (k === 'mem') restoreMembers(p, sn, id);
  else if (k === 'grp') restoreGroup(p, sn, id);
  else if (k === 'grpord') restoreGroupOrder(p, sn);
  else if (k === 'ord') restoreModOrder(p, sn);
  else if (k === 'pord') restorePluginOrder(p, sn);
  else if (k === 'plug') p.plugins.find(x => x.f === id).on = sn.plugins.find(x => x.f === id).on;
  else if (k === 'ttw') p.ttwOn = sn.ttwOn;
  else if (k === 'farq') { p.far.q = sn.far.q; p.far.fine = clone(sn.far.fine); }
  else if (k === 'fine') { const e = { ...farEff(p.far), [id]: farEff(sn.far)[id] }; p.far.fine = JSON.stringify(e) === JSON.stringify(farEff(sn.far)) ? clone(sn.far.fine) : e; }
  else if (k === 'ttwp') p.ttwParts = { ...(p.ttwParts || {}), [id]: (sn.ttwParts || {})[id] };
  syncShared(p); recordVersion(p); U.dlgFresh = false; commit();
};
A.vcFold = a => { const d = U.dlg; d.open[a] = !(d.open[a] !== false); render(); };
/* Discard all puts the whole profile back to the version. What the library no longer has stays listed, and the dialog says why. */
A.vDiscard = () => { const p = P(), v = vchanges(p).cur; applySnap(p, v.snap); syncShared(p); recordVersion(p); U.undo[p.id] = []; U.sortPrev = null; if (vchanges(p).groups.length) U.dlgFresh = true; else U.dlg = null; commit(); };
A.vSaveCur = () => { U.dlg = null; saveVersion(P(), null); commit(); };
A.vCreateStart = () => { U.dlg.step = 'name'; U.dlgFresh = true; render(); };
/* The Versions page's own Create version…: straight to the name step, changes or not. */
A.vCreateNew = () => openDlg({ t: 'changes', step: 'name', name: '', err: '' });
A.vCreateBack = () => { U.dlg.step = 'list'; U.dlgFresh = true; render(); };
A.vCreateOk = () => { const d = U.dlg, p = P(), v = d.name.trim(); if (!v) return; if (p.versions.some(x => vName(x).toLowerCase() === v.toLowerCase())) { d.err = 'A version with that name exists.'; return render(); } U.dlg = null; saveVersion(p, v); commit(); };
IN.vcName = v => { U.dlg.name = v; U.dlg.err = ''; render(); };
A.ptInspect = a => { U.menu = null; U.vexp = a; U.focus = 'vexp:' + a; nav('vers'); };
A.ptMenu = a => { const anchor = 'pt:' + a; U.menu = U.menu && U.menu.anchor === anchor ? null : { id: 'pt', run: +a, anchor, fresh: true }; render(); };

/* the Mod lists, the Nexus key, the import and the extras add their own handlers */
mlHooks(A, IN); nxHooks(A, IN); nxcHooks(A, IN); gameHooks(A, IN); importHooks(A, IN); extraHooks(A, IN);

/* start */
/* Quitting asks only while something runs ("A stability test is running. Quit and stop it?"); with nothing running the window just closes. SIGTERM and logging out skip the question: the app stops the jobs and closes. */
A.quitAsk = () => {
  const run = runningJobs();
  if (!run.length) return A.quitDo();
  const what = run.length === 1 ? `${run[0].label.replace(/\.\.\.$|…$/, '')} is running` : `${run.length} jobs are running`;
  confirmDlg('Quit Raul’s Toolbox?', `${what}. Quit and stop ${run.length === 1 ? 'it' : 'them'}? A stopped run is kept as interrupted.`, 'Quit and stop', 'quitDo', '', true);
};
A.quitDo = () => { Object.keys(J).forEach(k => { if (runningJobs().some(j => j.key === k)) delete J[k]; }); U.dlg = null; U.pal = null; U.menu = null; U.quit = true; render(); };
A.reopen = () => location.reload();
document.getElementById('tbi').innerHTML = ic('app', 16);
fitWin();
S = store.load();
if (!S || S.v !== 1) S = fresh();
mlAfterLoad();
S.profiles.forEach(ensureVersions);
if (S.wiz.done && S.g.autoCheck && U.page === 'system') autoCheck();
if (!S.wiz.done) wizEnter();
render();
/* the pinned page header shows its divider once content scrolls under it */
document.addEventListener('scroll', e => { const m = e.target; if (!m || !m.classList || !m.classList.contains('mscroll')) return; const h = m.querySelector('.pg>.phdr'); if (h) h.classList.toggle('scrolled', m.scrollTop > 4); }, true);
