/* SPDX-License-Identifier: GPL-3.0-only */
/* ===== setup wizard: runs on first open; its stage is stored, so a reload resumes ===== */
const WSTEPS = ['Welcome', 'Game', 'Storage', 'Engine', 'TTW', 'Profile', 'Mods', 'LOD', 'Done'];
/* the Mods step is only there when the profile comes from a collection */
/* the Mods step is there for every starting profile that has mods: not Empty, not an MO2 import (its mods are already local) */
const wizSteps = () => WSTEPS.map((t, i) => [t, i]).filter(([t, i]) => i !== 6 || wizHasMods(S.wiz));
const wizModsLeft = (w = S.wiz) => { const L = wizListOf(w), T = wizTargetOf(w); if (!L || !T) return 0; const c = mlCounts(L, T); return [...c.st.values()].filter(s => s === 'missing' || s === 'ready' || s === 'failed' || s === 'asks').length; };
/* the mods are not all in yet: the collection is still to be imported, or some of its mods are still to install */
const wizModsOpen = (w = S.wiz) => wizHasMods(w) && (!wizListOf(w) || wizModsLeft(w) > 0);
/* the shared wizard parts: the step rail (a check for a finished step, the number otherwise, every step named, the current one bold),
   the shell around a step's question and cards, and the footer with Back on the left and Next on the right. The setup wizard and the manual download wizard both use them. */
const wizStepper = (steps, cur, label = 'Setup steps') => `<div class="stp wstp" aria-label="${label}">${steps.map(([t, i], k) => `<div class="s ${i < cur ? 'done' : i === cur ? 'cur' : ''} ${i < cur ? 'on' : ''}" ${i === cur ? 'aria-current="step"' : ''} title="${t}" aria-label="${t}${i < cur ? ', done' : i === cur ? ', current' : ''}"><span class="n">${i < cur ? ic('check', 14) : k + 1}</span><span class="lb">${t}</span></div>`).join('')}</div>`;
const wizardShell = ({ stepper = '', body = '', key = '', inline = false }) => `<div class="wiz${inline ? ' wizsh' : ''}"><div class="inner">${stepper}<div class="pg wizpg" data-key="${key}">${body}</div></div></div>`;
const wizFoot = (next, o = {}) => (o.back === false ? '' : btn('Back', { k: 'ghost', icon: 'back', act: o.backAct || 'wizBack', arg: o.backArg || '', dis: o.busy })) + `<span class="wsp"></span>` + (o.extra || '') + (o.why ? `<span class="wwhy" role="status">${ic('info', 14)}${o.why}</span>` : '') + next;
function wizHTML() {
  ABAR = '';
  const W = S.wiz, s = W.step;
  const vis = wizSteps(), steps = vis.filter(([t, i]) => i > 0), pos = steps.findIndex(x => x[1] === s);
  /* the stepper lists the steps after Welcome: a check for a finished step, the number otherwise; every step has its name under it, the current one in bold. Numbers count the visible steps only */
  const stepper = wizStepper(steps, s);
  const body = WIZ[s]();
  return `<header class="top"><div class="brand">${ic('app', 22)}Raul's Toolbox</div><span class="tchip" style="cursor:default">Setup</span><span class="tsp"></span></header>
  <main class="main wizm" id="main" aria-label="Setup">${wizardShell({ stepper: s === 0 ? '' : stepper, body, key: 'wiz' + s })}${ABAR ? `<div class="abar" role="toolbar" aria-label="Setup actions">${ABAR}</div>` : ''}</main>
  <footer class="foot"><span class="sp"></span></footer>${overlays()}`;
}
/* no hint line beside Next: the step itself shows what is missing */
const wbar = (next, o = {}) => abar(wizFoot(next, { ...o, why: '', back: S.wiz.step > 0 && !o.noBack }));
/* one question per step: an icon, the question, at most one line under it */
const wq = (icon, q, sub = '') => `<div class="wq"><span class="wqi">${ic(icon, 22)}</span><div><h2>${q}</h2>${sub ? `<p class="muted">${sub}</p>` : ''}</div></div>`;
const wrow = (name, sub, end) => row({ name, sub, acts: end });
/* the status of a path row sits in one fixed column, so Browse and Find line up across rows */
const wstat = h => `<span style="min-width:150px;display:inline-flex;justify-content:flex-end">${h}</span>`;
const ttwFileOk = () => UT.found || !S.g.scen.ttwFile;
const ttwFileRow = () => { const f = J['find:ttwfile'], ok = ttwFileOk(); return wrow('TTW installer file', ok ? pth(UT.path || `C:\\Users\\Player\\Downloads\\${S.g.ttwFile}`) : pth(f ? 'Looking…' : UT.watch ? 'Waiting for the file' : 'No file yet'), wstat(f ? stt('run', 'Looking…') : ok ? stt('ok', 'Found') : UT.watch ? stt('run', 'Watching Downloads') : stt('fail', 'Not found')) + btn('Browse…', { k: 'ghost', icon: 'folder', act: 'pickFolder', arg: 'ttwfile' }) + btn('Find', { k: 'ghost', icon: 'search', act: 'ttwFind', arg: '', busy: !!f })); };
const WIZ = [
  () => { wbar(btn('Start', { k: 'primary', act: 'wizNext', arg: '' })); return `<div class="hero">${welcomeMark()}<div><h1>Let's get New Vegas ready.</h1><p class="lead">A few steps: find the game, install the engine, pick a starting setup. Nothing in your game folder changes.</p><p class="muted" style="margin:0">About 5 minutes, plus the LOD build if you want it now.</p></div></div>`; },
  () => {
    const W = S.wiz, f = J['find:wfnv'], ok = W.game && W.game.ok;
    wbar(btn('Next', { k: 'primary', act: 'wizNext', arg: '', dis: !ok || !!f }), { why: !ok && !f ? 'Pick the game folder' : '' });
    const st = f ? stt('run', 'Looking…') : ok ? stt('ok', 'Found') : W.game ? stt('fail', W.game.path ? 'No game here' : 'Not found') : stt('wait', 'Not checked');
    const acts = (ok && !f ? btn('Change', { k: 'ghost', icon: 'folder', act: 'pickFolder', arg: 'wfnv' }) : btn('Browse…', { k: 'ghost', icon: 'folder', act: 'pickFolder', arg: 'wfnv' })) + btn(ok && !f ? '' : 'Find', { k: 'ghost', cls: ok && !f ? 'icon' : '', icon: 'search', act: 'findFolder', arg: 'wfnv', busy: !!f, title: 'Look for the game again', aria: 'Find again' });
    return wq(W.game && !ok && !f ? 'err' : 'game', 'Where is Fallout: New Vegas?', ok ? '1.4.0.525 · all DLC found' : W.game && !f ? (W.game.path ? 'That folder has no FalloutNV.exe. Pick the folder that holds it.' : 'Fallout: New Vegas was not found. Pick the folder that holds FalloutNV.exe.') : 'The folder that holds FalloutNV.exe, in your Steam or GOG library.') + `<div class="rows wrows">${locRow('Fallout: New Vegas', W.game && W.game.path ? W.game.path : '', st, acts, '', f ? 'Looking for copies on your drives…' : 'No folder yet')}</div>`;
  },
  () => {
    const W = S.wiz, low = W.store && W.store.free < 20, free = W.store ? W.store.free : 0;
    wbar(btn('Next', { k: 'primary', act: 'wizNext', arg: '', dis: !W.store }), { why: !W.store ? 'Pick a storage folder' : '' });
    const st = W.store ? stt(low ? 'warn' : 'ok', `${free} GB free`) : stt('wait', 'Not set');
    return wq('box', 'Where should mods live?', 'Mods, LOD and backups. Never the game folder. About 30 GB.') + `<div class="rows wrows">${locRow('Storage folder', W.store ? W.store.path : '', st, btn(W.store ? 'Change' : 'Browse…', { k: 'ghost', icon: 'folder', act: 'pickFolder', arg: 'wstore' }))}${W.store ? `<div class="r"><span class="nm">Space</span><span class="end wspace"><span class="muted" style="white-space:nowrap">${free} GB free · about 30 GB needed</span><span class="wsbar">${pbar(Math.min(1, 30 / Math.max(free, 1)), low ? 'warn' : '')}</span></span></div>` : ''}</div>${low ? `<div class="wnote warn">${ic('warn', 16)}Low on space. TTW and a High LOD may not fit.</div>` : ''}`;
  },
  () => {
    const W = S.wiz, j = J.wengine;
    wbar(btn('Next', { k: 'primary', act: 'wizNext', arg: '', dis: !W.engine || !!j }), { why: !W.engine && !j ? 'Install the engine first' : '', busy: !!j, extra: !W.engine && !j ? btn(U.wEngErr ? 'Try again' : 'Install engine', { k: 'sec', icon: 'dl', act: 'wizEngine', arg: '' }) : '' });
    return wq('bolt', 'Install the engine', 'Runs the game, script extenders built in.') + `<div class="rows wrows">${wrow('Engine 0.24.0', 'Runs the game · script extenders built in · 182 MB', j ? stt('run', `${Math.round(j.p * 100)} %`) : W.engine ? stt('ok', 'Installed') : U.wEngErr ? stt('fail', 'Download failed') : stt('wait', 'Not installed'))}</div>
      ${j ? `<div class="card sunk" style="margin-top:12px"><div style="margin-bottom:8px"><b>Installing the engine</b></div>${jbar(j, `Step ${Math.min(2, Math.floor(j.p * 3)) + 1} of 3 · ${['Downloading', 'Checking the download', 'Unpacking'][Math.min(2, Math.floor(j.p * 3))]}`)}</div>` : ''}
      ${U.wEngErr && !j ? `<div class="wnote err" role="alert">${ic('err', 16)}The download stopped. Check your connection, then try again.</div>` : ''}`;
  },
  () => {
    const W = S.wiz, j = J.wttw, f = J['find:wfo3'], fo3 = W.fo3 && W.fo3.ok;
    const decided = W.ttw === 'added' || W.ttw === 'skipped', room = ttwRoom(W.store ? W.store.free : 0);
    wbar(btn(W.ttw === 'skipped' ? 'Next without TTW' : 'Next', { k: 'primary', act: 'wizNext', arg: '', dis: !decided || !!j }), { why: !decided && !j ? 'Install TTW or skip it' : '', busy: !!j, extra: !decided && !j ? btn('Skip for now', { k: 'ghost', act: 'wizTtw', arg: 'skip' }) + btn('Install TTW', { k: 'sec', icon: 'plus', act: 'wizTtw', arg: 'add', dis: !fo3 || !room || !ttwFileOk() }) : W.ttw === 'skipped' ? btn('Install TTW instead', { k: 'ghost', act: 'wizTtw', arg: 'undo' }) : '' });
    const ttwF = J['find:ttwfile'], fok = ttwFileOk();
    return wq('ttw', `Add Tale of Two Wastelands? ${tag('Optional', '')}`, 'Fallout 3 inside New Vegas. You can add it later from Installed.') + `<div class="rows wrows">${locRow('Fallout 3', W.fo3 && W.fo3.path ? W.fo3.path : '', f ? stt('run', 'Looking…') : fo3 ? stt('ok', 'Found') : W.fo3 ? stt('fail', 'Not found') : stt('wait', 'Not checked'), (fo3 && !f ? btn('Change', { k: 'ghost', icon: 'folder', act: 'pickFolder', arg: 'wfo3' }) : btn('Browse…', { k: 'ghost', icon: 'folder', act: 'pickFolder', arg: 'wfo3' })) + btn(fo3 && !f ? '' : 'Find', { k: 'ghost', cls: fo3 && !f ? 'icon' : '', icon: 'search', act: 'findFolder', arg: 'wfo3', busy: !!f, title: 'Look again', aria: 'Find again' }), '', f ? 'Looking…' : 'No folder yet')}${locRow('TTW installer', fok ? (UT.path || `C:\\Users\\Player\\Downloads\\${S.g.ttwFile}`) : '', ttwF ? stt('run', 'Looking…') : fok ? stt('ok', 'Found') : UT.watch ? stt('run', 'Watching Downloads') : stt('fail', 'Not found'), btn(fok && !ttwF ? 'Change' : 'Browse…', { k: 'ghost', icon: 'folder', act: 'pickFolder', arg: 'ttwfile' }) + (fok && !ttwF ? '' : btn('Find', { k: 'ghost', icon: 'search', act: 'ttwFind', arg: '', busy: !!ttwF })), '', UT.watch ? 'Waiting for the file' : 'No file yet')}</div>
      ${j ? `<div class="card sunk" style="margin-top:12px"><div style="margin-bottom:8px"><b>Installing Tale of Two Wastelands</b></div>${jbar(j, `Step ${Math.min(3, Math.floor(j.p * 4)) + 1} of 4 · ${['Checking the Fallout 3 files', 'Converting sound', 'Building archives', 'Patching plugins'][Math.min(3, Math.floor(j.p * 4))]}`)}</div>` : ''}
      ${!room && !decided ? `<div class="wnote warn">${ic('warn', 16)}Not enough space for TTW. TTW requires ${TTW_GB} GB; the storage folder has ${W.store ? W.store.free : 0} GB free. Skip it, or install it later from Installed.</div>` : ''}
      ${W.ttw === 'added' ? `<div class="wnote ok">${ic('ok', 16)}TTW ${S.g.ttwVer} installed. It shows in Installed, pinned at the top.</div>` : ''}
      ${W.ttw === 'skipped' ? `<div class="wnote info">${ic('info', 16)}Skipped. Installed shows TTW as Not installed, with an Add button.</div>` : ''}`;
  },
  () => {
    const W = S.wiz;
    wbar(btn('Next', { k: 'primary', act: 'wizNext', arg: '', dis: !W.prof }), { why: !W.prof ? 'Pick a profile' : '' });
    const cards = [...SEED.map(sd => [sd.id, sd.name, sd.blurb, sd.id === 'beaut' ? `${mlBeautiful().mods.filter(m => m.on).length} mods enabled · requires TTW${W.ttw !== 'added' ? ', install it later' : ''}` : `${sd.on.length} mods enabled${sd.ttw ? ' · uses TTW' + (W.ttw !== 'added' ? ', install it later' : '') : ''}`, sd.stable && sd.id !== 'beaut']), ['empty', 'Empty', 'Every mod disabled. Build your own setup.', '0 mods enabled', false], ['mimport', 'Import a collection', 'Start from a TOML file. Can be reviewed before applying.', 'From a file', false]];
    return wq('user', 'Pick a starting profile', 'Mods, load order, settings and LOD in one. Switch any time from the top bar.') + `
      <div class="pcards" role="radiogroup" aria-label="Starting profile">${cards.map(c => `<button type="button" class="pcard" role="radio" aria-checked="${W.prof === c[0]}" data-act="wizProf" data-arg="${c[0]}" data-k="wizProf:${c[0]}"><span class="pt">${ic(c[0] === 'empty' ? 'plus' : c[0] === 'mimport' ? 'archive' : 'user', 18)}${c[1]}${c[4] ? `<span style="margin-left:auto">${tag('Tested stable', 'ok', 'shield')}</span>` : ''}</span><span class="pd">${c[2]}</span><span class="tag" style="align-self:flex-start">${c[3]}</span></button>`).join('')}</div>
      ${W.prof === 'mo2' && W.mo2 ? `${notice('ok', `${esc(W.mo2.profile)}, from Mod Organizer 2`, { icon: 'ok', details: `${plural(W.mo2.mods, 'mod folder')}, ${W.mo2.enabled} enabled. Setup starts with this profile.`, acts: `${btn('Change', { k: 'ghost', act: 'mo2Open', arg: '', key: 'wizMo2' })}`, style: 'margin-top:12px' })}` : `${notice('info', `Coming from Mod Organizer 2?`, { icon: 'archive', details: `Import one of its profiles. MO2 is only read.`, acts: `${btn('Import a profile…', { k: 'sec', icon: 'archive', act: 'mo2Open', arg: '', key: 'wizMo2' })}`, style: 'margin-top:12px' })}`}`;
  },
  () => {
    const W = S.wiz, L = wizListOf(W), p = wizTargetOf(W) || P();
    if (!L) { /* an imported collection: nothing to plan until the file is in */
      wbar(btn('Next', { k: 'primary', act: 'wizNext', arg: '', dis: true }), { why: 'Import a collection or skip', extra: btn('Skip for now', { k: 'ghost', act: 'wizModsLater', arg: '' }) });
      return wq('archive', 'Where do the mods come from?', 'Pick a collection. Raul gets its mods and installs them in order.') + `${nxSettings()}${notice('info', `No collection yet`, { icon: 'archive', details: `Import a TOML file. Nothing changes until you choose.`, acts: `${btn('Import a collection…', { k: 'primary', icon: 'plus', act: 'wizImport', arg: '' })}`, style: 'margin-top:12px' })}`;
    }
    const x = mlPlanParts(p, L), left = wizModsLeft();
    wbar(btn('Next', { k: 'primary', act: 'wizNext', arg: '', dis: left > 0 || x.running, title: x.running ? 'The Mods are being put in.' : left ? 'Next waits until the Mods are in, or Skip for now.' : undefined }),{ why: left && !x.running ? 'Install the mods or skip' : '', busy: x.running, extra: btn('Skip for now', { k: 'ghost', act: 'wizModsLater', arg: '', dis: x.running }) + (x.running ? btn('Cancel', { k: 'ghost', act: 'mlCancel', arg: '' }) : (wizGetN(L) && !(UM.mw[L.id] && UM.mw[L.id].inline) ? btn(`Get ${plural(wizGetN(L), 'mod')}…`, { k: 'sec', icon: 'dl', act: 'wizGetMods', arg: '' }) : '') + btn(x.ready ? `Install ${plural(x.ready, 'mod')}…` : 'Install', { k: 'sec', icon: 'dl', act: 'mlInstall', arg: '', dis: !x.canGo })) });
    return wq('archive', `Get the mods of ${esc(L.name)}`, 'Installed in order. A Premium Nexus key downloads for you.') + `<div class="mscroll wzm">${nxSettings()}${x.top.split('<div class="notice').filter(b => !b.includes('Add your Nexus key')).join('<div class="notice')}${UM.mw[L.id] && UM.mw[L.id].inline ? '' : typeof nxStatus === 'function' ? nxStatus(L, x.c) : ''}${wizModsSummary(L, p, x)}${wizGetCard(L)}</div>`;
  },
  () => {
    const W = S.wiz, j = J.wfar;
    if (wizModsOpen()) { const left = wizModsLeft(); wbar(btn('Next', { k: 'primary', act: 'wizNext', arg: '' })); return wq('lod', 'Build LOD later', 'It is built from your mods.') + `<div class="wnote info">${ic('info', 16)}${left ? `${plural(left, 'mod')} still to install` : 'The collection is not in yet'}. Build LOD from the LOD page.</div>`; }
    const decided = W.far === 'built' || W.far === 'later';
    wbar(btn('Next', { k: 'primary', act: 'wizNext', arg: '', dis: !decided || !!j }), { why: !decided && !j ? 'Build LOD or choose Later' : '', busy: !!j, extra: !decided && !j ? btn('Later', { k: 'ghost', act: 'wizFar', arg: 'later' }) + btn('Build now', { k: 'sec', icon: 'play', act: 'wizFar', arg: 'build' }) : W.far === 'later' ? btn('Build now instead', { k: 'ghost', act: 'wizFar', arg: 'undo' }) : '' });
    const pseudo = { far: { q: W.q }, mods: [] };
    return wq('lod', 'Build distant land now?', 'LOD is what you see far away. Later is fine.') + `
      <div class="card farhero"><div>${farHero(pseudo, W.far === 'built' ? 'ok' : j ? 'building' : 'never')}</div><div>${j ? `<b>Building distant land</b><div style="margin-top:8px">${jbar(j, `Step ${Math.min(4, Math.floor(j.p * 5)) + 1} of 5 · ${['Reading your mods', 'Terrain', 'Objects', 'Trees', 'Packing'][Math.min(4, Math.floor(j.p * 5))]}`)}</div>` : W.far === 'built' ? stt('ok', 'Built') : W.far === 'later' ? stt('wait', 'Later · shows as Not built') : `<div class="muted">About ${QUAL[W.q][2]} min · ${QUAL[W.q][1]} GB</div>`}</div></div>
      <div class="sec">${sech('Quality')}<div class="bar" style="margin:0 4px 6px">${seg(Object.entries(QUAL).map(([k, v]) => [k, v[0]]), W.q, 'wizQ', 'LOD quality')}<span class="muted">${QUAL[W.q][3]}</span></div></div>`;
  },
  () => {
    const W = S.wiz;
    wbar(btn('Go to Home', { k: 'primary', act: 'wizFinish', arg: '' }));
    const pn = W.prof === 'empty' ? 'My profile' : W.prof === 'mo2' ? W.mo2.profile : (wizTargetOf(W) || { name: 'My list' }).name;
    const rows = [['Fallout: New Vegas', stt('ok', 'Found')], ['Toolbox storage', W.store.free < 20 ? stt('warn', `${W.store.free} GB free`) : stt('ok', `${W.store.free} GB free`)], ['Engine', stt('ok', '0.24.0')], ['Tale of Two Wastelands', W.ttw === 'added' ? stt('ok', 'Installed') : stt('wait', 'Not installed')], ['Profile', `<span class="tag">${ic('user', 14)}${esc(pn)}</span>`], ['LOD', W.far === 'built' ? stt('ok', 'Built') : stt('wait', 'Not built')]];
    return wq('ok', "You're set", 'Press Play any time. Raul checks first.') + `<div class="rows wrows">${rows.map(r => `<div class="r"><span class="nm">${r[0]}</span><span class="end">${r[1]}</span></div>`).join('')}</div>`;
  }
];

/* Setup's Mods step shows the collection as totals, not mod by mod: what is in, what comes by itself, what needs you, what is ready */
function wizModsSummary(L, p, x) {
  const c = x.c, prem = typeof nxPremium === 'function' && nxPremium(), auto = prem ? mdwAuto(L).length : 0, hand = mdwIds(L, prem ? 'rest' : 'nokey').length, get = auto + hand;
  /* the action column is there only when a row has an action, so the status otherwise ends the line */
  const r1 = (icon, name, sub, n, st, act) => row({ lead: ic(icon, 18), name, sub, meta: [n], mw: ['70px'], bar: st, bw: '130px', ...(c.asks ? { acts: act || '', aw: '120px' } : {}) });
  return `<div class="sec grp"><div class="sech"><span class="t">Mods of ${esc(L.name)}</span>${cntOf(c.present, c.all - c.off, 'installed')}<span class="r8"></span></div><div class="rows">`
    + r1('ok', 'Installed', 'In the profile already', String(c.present), stt('ok', 'Done'))
    + (auto ? r1('dl', 'Automatic', 'From Nexus, with Premium', String(auto), status('ok', 'Automatic')) : '')
    + (hand > 0 ? r1('hand', 'Manual', auto ? 'Other sites: you open the page, the file is picked up from Downloads' : 'You open each page, the file is picked up from Downloads', String(hand), stt('warn', 'Needs you')) : '')
    + (c.asks ? r1('warn', 'Waiting for your answers', 'Install options to choose', String(c.asks), stt('warn', 'Needs you'), btn('Answer…', { k: 'sec', cls: 'sm', act: 'mlAsk', arg: '' })) : '')
    + r1('box', 'Ready to install', 'Downloaded, waiting to go in', String(c.ready), c.ready ? stt('wait', 'Waiting') : stt('ok', 'None'))
    + `</div></div>`
    + (get && !(UM.mw[L.id] && UM.mw[L.id].inline) ? `<div class="wzgo">${btn(`Get ${plural(get, 'mod')}…`, { k: 'primary', icon: 'dl', act: 'wizGetMods', arg: '' })}<span class="muted">${auto && hand > 0 ? 'The automatic ones download while you get the manual ones.' : auto ? 'All automatic.' : 'All manual: you open each page, the file is picked up from Downloads.'}</span></div>` : '');
}
/* the same run as plain data, for the Vue card: what each mod is waiting for, which one needs the person now */
function wizGetModel(L) {
  const w = UM.mw[L.id]; if (!w || !w.inline) return null;
  return mdwRunModel(L, w);
}
/* the run of one collection's downloads, automated and by hand, as data: Setup's Mods step and the manual download dialog both draw it */
function mdwRunModel(L, w) {
  const r = nxState().run, nx = r && r.list === L.id ? r : null;
  /* the automated queue stays known after its run is gone: the stage keeps the list of what came in by itself */
  if (nx) w.auto = nx.queue.slice();
  const nq = nx ? nx.queue : w.auto || [], here = nx ? null : mlCounts(L, P()).st;
  const nDone = nx ? (nx.state === 'done' ? nq.length : nx.i) : nq.filter(id => here.get(id) !== 'missing').length;
  const cur = w.step === 'mod' ? w.ids[w.i] : null, mod = id => L.mods.find(x => x.id === id);
  const site = m => m.src === 'nexus' ? 'Nexus' : siteName(m.url) || 'Mod page';
  const items = nq.map((id, j) => { const m = mod(id); return { id, auto: true, name: m.name, meta: `${site(m)} · v${mdwFile(m).ver} · ${mlSz(m.size || 0)}`,
      st: (nx ? j < nDone : here.get(id) !== 'missing') ? 'done' : !nx ? 'queued' : j === nx.i && nx.state === 'running' ? 'running' : nx.state === 'paused' ? 'paused' : 'queued', p: nx && j === nx.i ? nx.p : null }; })
    .concat(w.ids.map((id, k) => { const m = mod(id), s = w.st[id], f = mdwFile(m, k), now = id === cur;
      return { id, auto: false, name: m.name, meta: `${site(m)} · v${f.ver} · ${f.size}`, st: s === 'done' || s === 'found' ? 'done' : s === 'skipped' ? 'skipped' : s === 'waiting' ? 'waiting' : s === 'wrong' ? 'wrong' : now ? 'now' : 'needs', p: null, why: s === 'wrong' ? `needs v${f.ver}, you got v${f.old}` : '' }; }));
  const n = mdwCounts(w), total = nq.length + n.total, done = nDone + n.done, all = (!nx || nx.state === 'done') && w.step === 'done';
  const right = [nq.length ? `Automatic ${nDone} of ${nq.length}` : '', n.total ? `Manual ${n.done} of ${n.total}` : ''].filter(Boolean).join(' · ');
  return { folder: MDW_FOLDERS[w.folder], title: `Getting the mods of ${L.name}`, all, skipped: n.skipped, done, total, right, items };
}
/* what Premium downloads by itself, with where each mod stands now: the Automated downloads stage shows it when no run is known */
const wizAutoList = L => {
  if (typeof nxPremium !== 'function' || !nxPremium()) return [];
  const st = mlCounts(L, P()).st;
  return L.mods.filter(m => m.src === 'nexus' && st.get(m.id) !== 'off').map(m => ({ id: m.id, auto: true, name: m.name, meta: `Nexus · v${mdwFile(m).ver} · ${mlSz(m.size || 0)}`, st: st.get(m.id) === 'missing' ? 'queued' : 'done', p: null }));
};
const wizGetN = L => { const prem = typeof nxPremium === 'function' && nxPremium(); return (prem ? mdwAuto(L).length : 0) + mdwIds(L, prem ? 'rest' : 'nokey').length; };
/* Getting the mods, in the step (approved: version C). One job card for the whole run: Nexus mods download by themselves, the mod that
   needs you has Open page and Choose file in its row, the list scrolls to it. */
function wizGetCard(L) {
  const w = UM.mw[L.id]; if (!w || !w.inline) return '';
  const r = nxState().run, nx = r && r.list === L.id ? r : null, nq = nx ? nx.queue : [], nDone = nx ? (nx.state === 'done' ? nq.length : nx.i) : 0;
  const cur = w.step === 'mod' ? w.ids[w.i] : null, mod = id => L.mods.find(x => x.id === id);
  const site = m => m.src === 'nexus' ? 'Nexus' : siteName(m.url) || 'Mod page';
  const items = nq.map((id, j) => { const m = mod(id); return { name: esc(m.name), meta: `${site(m)} · ${mlSz(m.size || 0)}`,
      bar: j < nDone ? stt('ok', 'Downloaded') : j === nx.i && nx.state === 'running' ? pbar(nx.p) : stt('wait', nx.state === 'paused' ? 'Paused' : 'Queued') }; })
    .concat(w.ids.map((id, k) => { const m = mod(id), s = w.st[id], f = mdwFile(m, k), now = id === cur;
      const bar = s === 'done' || s === 'found' ? stt('ok', 'Downloaded') : s === 'skipped' ? stt('off', 'Skipped')
        : s === 'waiting' ? stt('run', 'Waiting for the file') + btn('Choose file', { k: 'ghost', cls: 'sm', icon: 'folder', act: 'mdwChoose', arg: id })
        : s === 'wrong' ? stt('warn', 'Wrong version') + btn('Open page', { k: 'sec', cls: 'sm', icon: 'ext', act: 'mdwOpenPage', arg: id })
        : now ? btn('Open page', { k: 'primary', cls: 'sm', icon: 'ext', act: 'mdwOpenPage', arg: id }) + btn('Choose file', { k: 'ghost', cls: 'sm', icon: 'folder', act: 'mdwChoose', arg: id }) + btn('Skip', { k: 'ghost', cls: 'sm', act: 'mdwSkip', arg: id })
        : stt('wait', 'Needs you');
      return { name: esc(m.name), meta: `${site(m)} · ${now ? esc(f.name) + ' · ' : ''}${esc(f.size)}`, bar }; }));
  const n = mdwCounts(w), total = nq.length + n.total, done = nDone + n.done, all = (!nx || nx.state === 'done') && w.step === 'done';
  const right = [nq.length ? `Automatic ${nDone} of ${nq.length}` : '', n.total ? `Manual ${n.done} of ${n.total}` : ''].filter(Boolean).join(' · ');
  const curIdx = cur ? nq.length + w.ids.indexOf(cur) : nx && nx.state === 'running' ? nx.i : Math.max(0, items.length - 1);
  return jobCard({ kind: 'dl', title: `Getting the mods of ${L.name}`, state: all ? 'done' : 'running', stateText: all ? (n.skipped ? `${n.skipped} skipped` : 'Done') : 'Running',
    act: all ? btn('Close', { k: 'ghost', cls: 'sm', act: 'wizGetStop', arg: '' }) : btn('Stop', { k: 'ghost', cls: 'sm', act: 'wizGetStop', arg: '' }),
    j: { p: done / Math.max(1, total), start: Date.now(), total, skipped: n.skipped },
    bar: { kind: 'download', left: `${done} of ${total} downloaded`, right, still: true },
    more: jobFiles(items, curIdx, 'Mods of this run', '290px', '120px') });
}
