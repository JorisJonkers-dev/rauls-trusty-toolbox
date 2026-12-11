/* SPDX-License-Identifier: GPL-3.0-only */
/* ===== setup wizard: runs on first open; its stage is stored, so a reload resumes ===== */
const WSTEPS = ['Welcome', 'Game', 'Storage', 'Engine', 'TTW', 'Profile', 'Mods', 'LOD', 'Done'];
/* the Mods step is only there when the profile comes from a collection */
/* the Mods step is there for every starting profile that has mods: not Empty, not an MO2 import (its mods are already local) */
const wizSteps = () => WSTEPS.map((t, i) => [t, i]).filter(([t, i]) => i !== 6 || wizHasMods(S.wiz));
const wizModsLeft = (w = S.wiz) => { const L = wizListOf(w), T = wizTargetOf(w); if (!L || !T) return 0; const c = mlCounts(L, T); return [...c.st.values()].filter(s => s === 'missing' || s === 'ready' || s === 'failed' || s === 'asks').length; };
/* the mods are not all in yet: the collection is still to be imported, or some of its mods are still to install */
const wizModsOpen = (w = S.wiz) => wizHasMods(w) && (!wizListOf(w) || wizModsLeft(w) > 0);
function wizHTML() {
  ABAR = '';
  const W = S.wiz, s = W.step;
  const vis = wizSteps(), steps = vis.filter(([t, i]) => i > 0), pos = steps.findIndex(x => x[1] === s);
  /* the stepper lists the steps after Welcome: a check for a finished step, the number otherwise; every step has its name under it, the current one in bold. Numbers count the visible steps only */
  const stepper = `<div class="stp wstp" aria-label="Setup steps">${steps.map(([t, i], k) => `<div class="s ${i < s ? 'done' : i === s ? 'cur' : ''} ${i < s ? 'on' : ''}" ${i === s ? 'aria-current="step"' : ''} title="${t}" aria-label="${t}${i < s ? ', done' : i === s ? ', current' : ''}"><span class="n">${i < s ? ic('check', 14) : k + 1}</span><span class="lb">${t}</span></div>`).join('')}</div>`;
  const body = WIZ[s]();
  return `<header class="top"><div class="brand">${ic('app', 22)}Raul's Toolbox</div><span class="tchip" style="cursor:default">${s === 0 || pos < 0 ? 'Setup' : `Setup · step ${pos + 1} of ${steps.length}`}</span><span class="tsp"></span></header>
  <main class="main wizm" id="main" aria-label="Setup"><div class="wiz"><div class="inner">${s === 0 ? '' : stepper}<div class="pg" data-key="wiz${s}">${body}</div></div></div>${ABAR ? `<div class="abar" role="toolbar" aria-label="Setup actions">${ABAR}</div>` : ''}</main>
  <footer class="foot"><span class="dot ${Object.keys(J).length ? 'busy' : ''}"></span><span role="status">${Object.keys(J).length ? 'Working…' : 'Setup'}</span><span class="sp"></span></footer>${overlays()}`;
}
const wbar = (next, o = {}) => abar((S.wiz.step > 0 && !o.noBack ? btn('Back', { k: 'ghost', act: 'wizBack', arg: '', dis: o.busy }) : '') + (o.extra || '') + next);
const wrow = (name, sub, end) => `<div class="r" style="min-height:64px"><div style="flex:1;min-width:0"><div class="nm">${name}</div>${sub ? `<div class="sub mono" style="overflow:hidden;text-overflow:ellipsis;white-space:nowrap">${sub}</div>` : ''}</div><span class="end">${end}</span></div>`;
/* the status of a path row sits in one fixed column, so Browse and Find line up across rows */
const wstat = h => `<span style="min-width:150px;display:inline-flex;justify-content:flex-end">${h}</span>`;
const ttwFileOk = () => UT.found || !S.g.scen.ttwFile;
const ttwFileRow = () => { const f = J['find:ttwfile'], ok = ttwFileOk(); return wrow('TTW installer file', ok ? pth(UT.path || `C:\\Users\\Player\\Downloads\\${S.g.ttwFile}`) : pth(f ? 'Looking…' : UT.watch ? 'Waiting for the file' : 'No file yet'), wstat(f ? stt('run', 'Looking…') : ok ? stt('ok', 'Found') : UT.watch ? stt('run', 'Watching Downloads') : stt('fail', 'Not found')) + btn('Browse…', { k: 'ghost', icon: 'folder', act: 'pickFolder', arg: 'ttwfile' }) + btn('Find', { k: 'ghost', icon: 'search', act: 'ttwFind', arg: '', busy: !!f })); };
const WIZ = [
  () => { wbar(btn('Start', { k: 'primary', act: 'wizNext', arg: '' })); return `<div class="hero">${welcomeMark()}<div><h1>Let's get New Vegas ready.</h1><p class="lead">A few steps: find the game, install the engine, pick a starting setup. Nothing in your game folder changes.</p><p class="muted" style="margin:0">About 5 minutes, plus the LOD build if you want it now.</p></div></div>`; },
  () => {
    const W = S.wiz, f = J['find:wfnv'], ok = W.game && W.game.ok;
    wbar(btn('Next', { k: 'primary', act: 'wizNext', arg: '', dis: !ok || !!f }));
    const st = f ? stt('run', 'Looking…') : ok ? stt('ok', 'Found') : W.game ? stt('fail', W.game.path ? 'No game in this folder' : 'Not found') : stt('wait', 'Not checked');
    return `<h2 style="margin:4px 0 12px">Find Fallout: New Vegas</h2><div class="rows">${wrow('Fallout: New Vegas', W.game && W.game.path ? pth(W.game.path) : f ? 'Looking for copies on your drives…' : 'No folder yet', st + btn('Browse…', { k: 'ghost', icon: 'folder', act: 'pickFolder', arg: 'wfnv' }) + btn('Find', { k: 'ghost', icon: 'search', act: 'findFolder', arg: 'wfnv', busy: !!f }))}</div>
      ${W.game && !ok && !f ? `<div class="banner err" style="margin-top:12px" role="alert"><span class="bi">${ic('err', 22)}</span><div><div class="bt">${W.game.path ? 'That folder has no FalloutNV.exe' : 'Fallout: New Vegas was not found'}</div><div class="bs">Pick the folder that holds FalloutNV.exe, usually in your Steam or GOG library.</div></div><div class="ba">${btn('Browse…', { k: 'primary', icon: 'folder', act: 'pickFolder', arg: 'wfnv' })}</div></div>` : ''}
      ${ok ? `<p class="muted" style="margin:10px 4px">Version 1.4.0.525 · all DLC found</p>` : ''}`;
  },
  () => {
    const W = S.wiz, low = W.store && W.store.free < 20;
    wbar(btn('Next', { k: 'primary', act: 'wizNext', arg: '', dis: !W.store }));
    const free = W.store ? W.store.free : 0;
    return `<h2 style="margin:4px 0 12px">Toolbox storage</h2><div class="rows">${wrow('Storage folder', W.store ? pth(W.store.path) : 'Not set', (W.store ? (low ? stt('warn', `${free} GB free`) : stt('ok', `${free} GB free`)) : '') + btn('Browse…', { k: 'ghost', icon: 'folder', act: 'pickFolder', arg: 'wstore' }))}
      <div class="r" style="min-height:64px"><div style="flex:1"><div class="nm">Space</div><div style="margin-top:8px">${pbar(Math.min(1, 30 / Math.max(free, 1)), low ? 'warn' : '')}</div></div><span class="end muted">About 30 GB for mods, LOD and TTW</span></div></div>
      ${low ? `<div class="banner warn" style="margin-top:12px"><span class="bi">${ic('warn', 22)}</span><div><div class="bt">Low on space</div><div class="bs">You can go on; TTW and a High LOD may not fit.</div></div><div class="ba">${btn('Pick another drive', { k: 'sec', act: 'pickFolder', arg: 'wstore' })}</div></div>` : ''}<p class="muted" style="margin:10px 4px">Mods live here, never in the game folder.</p>`;
  },
  () => {
    const W = S.wiz, j = J.wengine;
    wbar(btn('Next', { k: 'primary', act: 'wizNext', arg: '', dis: !W.engine || !!j }), { busy: !!j, extra: !W.engine && !j ? btn(U.wEngErr ? 'Try again' : 'Install engine', { k: 'sec', icon: 'dl', act: 'wizEngine', arg: '' }) : '' });
    return `<h2 style="margin:4px 0 12px">Install the engine</h2><div class="rows">${wrow('Engine 0.24.0', 'Runs the game · script extenders built in · 182 MB', j ? stt('run', `${Math.round(j.p * 100)} %`) : W.engine ? stt('ok', 'Installed') : U.wEngErr ? stt('fail', 'Download failed') : stt('wait', 'Not installed'))}</div>
      ${j ? `<div class="card sunk" style="margin-top:12px"><div style="margin-bottom:8px"><b>Installing the engine</b></div>${jbar(j, `Step ${Math.min(2, Math.floor(j.p * 3)) + 1} of 3 · ${['Downloading', 'Checking the download', 'Unpacking'][Math.min(2, Math.floor(j.p * 3))]}`)}</div>` : ''}
      ${U.wEngErr && !j ? `<div class="banner err" style="margin-top:12px" role="alert"><span class="bi">${ic('err', 22)}</span><div><div class="bt">The download stopped</div><div class="bs">Check your connection, then try again.</div></div></div>` : ''}`;
  },
  () => {
    const W = S.wiz, j = J.wttw, f = J['find:wfo3'], fo3 = W.fo3 && W.fo3.ok;
    const decided = W.ttw === 'added' || W.ttw === 'skipped', room = ttwRoom(W.store ? W.store.free : 0);
    wbar(btn(W.ttw === 'skipped' ? 'Next without TTW' : 'Next', { k: 'primary', act: 'wizNext', arg: '', dis: !decided || !!j }), { busy: !!j, extra: !decided && !j ? btn('Skip for now', { k: 'ghost', act: 'wizTtw', arg: 'skip' }) + btn('Install TTW', { k: 'sec', icon: 'plus', act: 'wizTtw', arg: 'add', dis: !fo3 || !room || !ttwFileOk() }) : W.ttw === 'skipped' ? btn('Install TTW instead', { k: 'ghost', act: 'wizTtw', arg: 'undo' }) : '' });
    return `<h2 style="margin:4px 0 4px">Tale of Two Wastelands <span class="tag">Optional</span></h2><p class="muted" style="margin:0 0 12px">Plays Fallout 3 inside New Vegas. You can install it later from Installed.</p>
      <div class="rows">${wrow('Fallout 3', W.fo3 && W.fo3.path ? pth(W.fo3.path) : pth(f ? 'Looking…' : 'No folder yet'), wstat(f ? stt('run', 'Looking…') : fo3 ? stt('ok', 'Found') : W.fo3 ? stt('fail', 'Not found') : '') + btn('Browse…', { k: 'ghost', icon: 'folder', act: 'pickFolder', arg: 'wfo3' }) + btn('Find', { k: 'ghost', icon: 'search', act: 'findFolder', arg: 'wfo3', busy: !!f }))}
      ${ttwFileRow()}</div>
      ${j ? `<div class="card sunk" style="margin-top:12px"><div style="margin-bottom:8px"><b>Installing Tale of Two Wastelands</b></div>${jbar(j, `Step ${Math.min(3, Math.floor(j.p * 4)) + 1} of 4 · ${['Checking the Fallout 3 files', 'Converting sound', 'Building archives', 'Patching plugins'][Math.min(3, Math.floor(j.p * 4))]}`)}</div>` : ''}
      ${!room && !decided ? `<div class="banner warn" style="margin-top:12px"><span class="bi">${ic('warn', 22)}</span><div><div class="bt">Not enough space for TTW</div><div class="bs">TTW requires ${TTW_GB} GB; the storage folder has ${W.store ? W.store.free : 0} GB free. Skip it, or install it later from Installed.</div></div></div>` : ''}
      ${W.ttw === 'added' ? `<div class="banner ok" style="margin-top:12px"><span class="bi">${ic('ok', 22)}</span><div><div class="bt">TTW ${S.g.ttwVer} installed</div><div class="bs">It shows in Installed, pinned at the top.</div></div></div>` : ''}
      ${W.ttw === 'skipped' ? `<div class="banner info" style="margin-top:12px"><span class="bi">${ic('info', 22)}</span><div><div class="bt">Skipped</div><div class="bs">Installed shows TTW as Not installed, with an Add button.</div></div></div>` : ''}`;
  },
  () => {
    const W = S.wiz;
    wbar(btn('Next', { k: 'primary', act: 'wizNext', arg: '' }));
    const cards = [...SEED.map(sd => [sd.id, sd.name, sd.blurb, sd.id === 'beaut' ? `${mlBeautiful().mods.filter(m => m.on).length} mods enabled · requires TTW${W.ttw !== 'added' ? ', install it later' : ''}` : `${sd.on.length} mods enabled${sd.ttw ? ' · uses TTW' + (W.ttw !== 'added' ? ', install it later' : '') : ''}`, sd.stable && sd.id !== 'beaut']), ['empty', 'Empty', 'Every mod disabled. Build your own setup.', '0 mods enabled', false], ['mimport', 'Import a collection', 'Start from a TOML file. You see it before anything changes.', 'From a file', false]];
    return `<h2 style="margin:4px 0 4px">Pick a starting profile</h2><p class="muted" style="margin:0 0 12px">A profile is a whole setup: mods, load order, settings and LOD. Switch any time from the top bar.</p>
      <div class="pcards" role="radiogroup" aria-label="Starting profile">${cards.map(c => `<button type="button" class="pcard" role="radio" aria-checked="${W.prof === c[0]}" data-act="wizProf" data-arg="${c[0]}" data-k="wizProf:${c[0]}"><span class="pt">${ic(c[0] === 'empty' ? 'plus' : c[0] === 'mimport' ? 'archive' : 'user', 18)}${c[1]}${c[4] ? `<span style="margin-left:auto">${tag('Tested stable', 'ok', 'shield')}</span>` : ''}</span><span class="pd">${c[2]}</span><span class="tag" style="align-self:flex-start">${c[3]}</span></button>`).join('')}</div>
      ${W.prof === 'mo2' && W.mo2 ? `<div class="banner ok" role="status" style="margin-top:12px"><span class="bi">${ic('ok', 22)}</span><div><div class="bt">${esc(W.mo2.profile)}, from Mod Organizer 2</div><div class="bs">${plural(W.mo2.mods, 'mod folder')}, ${W.mo2.enabled} enabled. Setup starts with this profile.</div></div><div class="ba">${btn('Change', { k: 'ghost', act: 'mo2Open', arg: '', key: 'wizMo2' })}</div></div>` : `<div class="banner info" style="margin-top:12px"><span class="bi">${ic('archive', 22)}</span><div><div class="bt">Coming from Mod Organizer 2?</div><div class="bs">Import one of its profiles. MO2 is only read.</div></div><div class="ba">${btn('Import a profile…', { k: 'sec', icon: 'archive', act: 'mo2Open', arg: '', key: 'wizMo2' })}</div></div>`}`;
  },
  () => {
    const W = S.wiz, L = wizListOf(W), p = wizTargetOf(W) || P();
    if (!L) { /* an imported collection: nothing to plan until the file is in */
      wbar(btn('Next', { k: 'primary', act: 'wizNext', arg: '', dis: true }), { extra: btn('Skip for now', { k: 'ghost', act: 'wizModsLater', arg: '' }) });
      return `<h2 style="margin:4px 0 4px">Mods</h2><p class="muted" style="margin:0 0 12px">Pick the collection this profile starts from. Raul gets its mods and installs them in order.</p>${nxSettings()}<div class="banner info" style="margin-top:12px"><span class="bi">${ic('archive', 22)}</span><div><div class="bt">No collection yet</div><div class="bs">Import a TOML file. Nothing changes until you choose.</div></div><div class="ba">${btn('Import a collection…', { k: 'primary', icon: 'plus', act: 'wizImport', arg: '' })}</div></div>`;
    }
    const x = mlPlanParts(p, L), left = wizModsLeft();
    wbar(btn(left ? `Next: ${plural(left, 'mod')} missing` : 'Next', { k: 'primary', act: 'wizNext', arg: '', dis: left > 0 || x.running, title: x.running ? 'The Mods are being put in.' : left ? 'Next waits until the Mods are in, or Skip for now.' : undefined }),{ busy: x.running, extra: btn('Skip for now', { k: 'ghost', act: 'wizModsLater', arg: '', dis: x.running }) + (x.running ? btn('Cancel', { k: 'ghost', act: 'mlCancel', arg: '' }) : (x.openN ? btn(`Open next ${x.openN} pages`, { k: 'sec', icon: 'ext', act: 'mlOpenTen', arg: '' }) : '') + x.nxb + btn(x.ready ? `Install ${plural(x.ready, 'mod')}…` : 'Install', { k: 'sec', icon: 'dl', act: 'mlInstall', arg: '', dis: !x.canGo })) });
    return `<h2 style="margin:4px 0 4px">Mods</h2><p class="muted" style="margin:0 0 12px">Raul gets the mods of ${esc(L.name)} and installs them in order. With a Premium Nexus key it downloads for you.</p>${nxSettings()}${x.top}${x.tiles}${x.bar}${x.secs}${x.none}`;
  },
  () => {
    const W = S.wiz, j = J.wfar;
    if (wizModsOpen()) { const left = wizModsLeft(); wbar(btn('Next', { k: 'primary', act: 'wizNext', arg: '' })); return `<h2 style="margin:4px 0 4px">First LOD</h2><div class="banner info" role="note" style="margin-top:12px"><span class="bi">${ic('info', 22)}</span><div><div class="bt">Later: finish the mods first</div><div class="bs">LOD is built from your mods. ${left ? `${plural(left, 'mod')} still to install` : 'The collection is not in yet'}. You can build it from the LOD page.</div></div></div>`; }
    const decided = W.far === 'built' || W.far === 'later';
    wbar(btn('Next', { k: 'primary', act: 'wizNext', arg: '', dis: !decided || !!j }), { busy: !!j, extra: !decided && !j ? btn('Later', { k: 'ghost', act: 'wizFar', arg: 'later' }) + btn('Build now', { k: 'sec', icon: 'play', act: 'wizFar', arg: 'build' }) : W.far === 'later' ? btn('Build now instead', { k: 'ghost', act: 'wizFar', arg: 'undo' }) : '' });
    const pseudo = { far: { q: W.q }, mods: [] };
    return `<h2 style="margin:4px 0 4px">First LOD</h2><p class="muted" style="margin:0 0 12px">LOD is what you see in the distance. Build it now, or later from the LOD page.</p>
      <div class="card farhero"><div>${farHero(pseudo, W.far === 'built' ? 'ok' : j ? 'building' : 'never')}</div><div>${j ? `<b>Building distant land</b><div style="margin-top:8px">${jbar(j, `Step ${Math.min(4, Math.floor(j.p * 5)) + 1} of 5 · ${['Reading your mods', 'Terrain', 'Objects', 'Trees', 'Packing'][Math.min(4, Math.floor(j.p * 5))]}`)}</div>` : W.far === 'built' ? stt('ok', 'Built') : W.far === 'later' ? stt('wait', 'Later · shows as Not built') : `<div class="muted">About ${QUAL[W.q][2]} min · ${QUAL[W.q][1]} GB</div>`}</div></div>
      <div class="sec">${sech('Quality')}<div class="bar" style="margin:0 4px 6px">${seg(Object.entries(QUAL).map(([k, v]) => [k, v[0]]), W.q, 'wizQ', 'LOD quality')}<span class="muted">${QUAL[W.q][3]}</span></div></div>`;
  },
  () => {
    const W = S.wiz;
    wbar(btn('Go to Home', { k: 'primary', act: 'wizFinish', arg: '' }));
    const pn = W.prof === 'empty' ? 'My profile' : W.prof === 'mo2' ? W.mo2.profile : (wizTargetOf(W) || { name: 'My list' }).name;
    const rows = [['Fallout: New Vegas', stt('ok', 'Found')], ['Toolbox storage', W.store.free < 20 ? stt('warn', `${W.store.free} GB free`) : stt('ok', `${W.store.free} GB free`)], ['Engine', stt('ok', '0.24.0')], ['Tale of Two Wastelands', W.ttw === 'added' ? stt('ok', 'Installed') : stt('wait', 'Not installed')], ['Profile', `<span class="tag">${ic('user', 14)}${esc(pn)}</span>`], ['LOD', W.far === 'built' ? stt('ok', 'Built') : stt('wait', 'Not built')]];
    return `<div class="hero" style="margin-bottom:12px"><span class="okc">${ic('ok', 56)}</span><div><h1>You're set.</h1><p class="lead" style="margin:0">Press Play any time. Raul checks your setup first.</p></div></div><div class="rows">${rows.map(r => `<div class="r"><span class="nm">${r[0]}</span><span class="end">${r[1]}</span></div>`).join('')}</div>`;
  }
];
