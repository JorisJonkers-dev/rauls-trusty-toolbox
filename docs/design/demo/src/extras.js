/* SPDX-License-Identifier: GPL-3.0-only */
/* ===== What else raul does that a player needs (D4): add-ons made by raul, file conflicts, Copy details, the bug report,
   window mode, and watching Downloads for the TTW file. The full table is docs/redesign/COMMANDS.md. ===== */

/* an add-on raul makes for Street Lights TTW; both are public mod names, the files are not in the demo */
CAT.slt = { name: 'Street Lights TTW', ver: '1.2', kind: 'plugin', size: 18, plugins: [['Street Lights TTW.esp', 57, [], '']], what: 'Street lamps along the roads of the Capital Wasteland.' };
CAT.rlg = { name: 'Raul Small Lamp Glow', ver: '1.0', kind: 'plugin', addon: true, size: 1, plugins: [['Raul Small Lamp Glow.esp', 58, ['Street Lights TTW.esp'], '']], what: 'Made by raul for Street Lights TTW: a small, soft halo per lamp instead of one wide glow. Switch it off and it stays off. Remove it and raul does not add it back.' };
ARCH.push({ file: 'Street Lights TTW-1.2.7z', mod: 'slt', size: 18 });

/* raul adds the add-on right above its mod, once; "off" and "removed" are kept */
function addonAfter(modId) {
  if (modId !== 'slt') return;
  const A_ = S.g.addons || (S.g.addons = {});
  if (A_.lamp) return;
  A_.lamp = 'added';
  change('Added Raul Small Lamp Glow', p => {
    const i = p.mods.findIndex(m => m.id === 'slt'); if (i < 0 || p.mods.some(m => m.id === 'rlg')) return;
    p.mods.splice(i, 0, { id: 'rlg', on: true, g: p.mods[i].g, at: Date.now(), opts: [] });
    const j = p.plugins.findIndex(x => x.f === 'Street Lights TTW.esp'); p.plugins.splice(j < 0 ? p.plugins.length : j + 1, 0, { f: 'Raul Small Lamp Glow.esp', on: true });
  }, { toast: false });
  toast('Raul added its add-on Raul Small Lamp Glow');
}
/* file conflicts: the later mod wins; shown in a mod's details (a read-only view) */
const CONFLICTS = [['nmc', 'ojo', 214], ['wrp', 'war', 18], ['ilo', 'nsk', 6]];
function confRows(p, m) {
  const order = modsInOrder(p).map(x => x.id), out = [];
  CONFLICTS.forEach(([a, b, n]) => { const o = a === m.id ? b : b === m.id ? a : null; if (!o) return; const om = p.mods.find(x => x.id === o); if (!om || !om.on || !m.on) return; const win = order.indexOf(o) > order.indexOf(m.id) ? o : m.id; out.push(`${plural(n, 'file')} also in ${esc(CAT[o].name)}. ${esc(CAT[win].name)} wins.`); });
  return out.length ? `<dt>Conflicts</dt><dd>${out.join('<br>')}</dd>` : '';
}

/* Copy details on an error: one fixed shape, the home folder written as ~ */
const ERR_TEXT = { archive: ['Installing a mod', 'This archive is damaged'], update: ['Updating the Toolbox', 'The download stopped'], play: ['Starting the game', 'Play stopped by a check'], mldisk: ['Installing a collection', 'Not enough space to go on'], mlbusy: ['Installing a collection', 'The Instance is in use'], import: ['Importing a collection', 'The collection could not be read'], nxend: ['Downloading for a collection', 'Premium ended during the run'] };
function copyDetails(a) {
  const [what, err] = ERR_TEXT[a] || ['Working', 'Something failed'];
  const text = `What: ${what}\nError: ${err}\nDetail:\n  (the lines of the error)\nraul: ${S.g.tbVer}\nSystem: windows x86_64\n`;
  try { navigator.clipboard.writeText(text).catch(() => {}); } catch (e) { /* the clipboard may be blocked */ }
  toast('Details copied');
}
const cdBtn = a => btn('Copy details', { k: 'ghost', icon: 'copy', act: 'copyDetails', arg: a });

/* TTW file not in Downloads: Find it, or watch the folder (shown when the scenario is on) */
const UT = { find: false, watch: false, found: false };
function ttwFileMissing() {
  const ok = UT.found, w = UT.watch, f = J['find:ttwfile'];
  return `<div class="rows"><div class="r" style="min-height:64px"><div style="flex:1"><div class="nm">TTW installer file</div><div class="sub mono">${ok ? 'Downloads › ' + esc(S.g.ttwFile) : 'Not in your Downloads folder'}</div></div><span class="end">${ok ? stt('ok', 'Found') : f ? stt('run', 'Looking…') : w ? stt('run', 'Waiting for the file') : stt('fail', 'Not found')}${ok ? '' : btn('Browse…', { k: 'ghost', icon: 'folder', act: 'openLink', arg: 'browse:ttw' }) + btn('Find it for me', { k: 'ghost', icon: 'search', act: 'ttwFind', arg: '', busy: !!f }) + btn(w ? 'Stop watching' : 'Watch Downloads', { k: 'ghost', icon: 'eye', act: 'ttwWatch', arg: '' })}</span></div></div>${ok ? '' : `<p class="muted" style="margin:10px 4px">Download the TTW installer file. The Toolbox picks it up from your Downloads folder when it arrives.</p><div class="cca" style="justify-content:flex-start">${btn('Get the file', { k: 'ghost', icon: 'link', act: 'openLink', arg: 'ttwsite' })}</div>`}`;
}

/* the bug report (support bundle): what goes in, what stays out, where it is saved; nothing is sent */
function extraRows() {
  const row = (label, help, ctl) => `<div class="r" style="min-height:60px;flex-wrap:wrap"><div style="flex:1;min-width:200px"><div class="nm">${label}</div>${help ? `<div class="sub">${help}</div>` : ''}</div><span class="end">${ctl}</span></div>`;
  return row('Bug report', 'One zip with versions, system and logs. Nothing is sent.', btn('Make a bug report…', { k: 'sec', cls: 'sm', icon: 'archive', act: 'bundleOpen', arg: '' }));
}
function mlDlgExtra(d, wrap) {
  if (d.k === 'mo2') return mo2Dlg(d, wrap);
  if (d.k !== 'bundle') return '';
  if (d.step === 'form') return wrap('Make a bug report', `<div class="rows" style="margin-bottom:12px"><div class="r"><span class="nm">What goes in</span><span class="end">${tag('Versions')}${tag('System')}${tag('Mods and plugins')}${tag('Doctor report')}${tag('Last logs')}</span></div><div class="r"><span class="nm">What stays out</span><span class="end">${tag('Game files', 'ok', 'lock')}${tag('Your Nexus key', 'ok', 'lock')}</span></div><div class="r click" data-act="bundleHide" data-arg="" style="min-height:56px"><div style="flex:1"><div class="nm">Hide mod and plugin names</div><div class="sub">They are replaced by codes. Your home folder is always written as ~.</div></div><span class="end">${sw(d.hide, 'bundleHide', '', 'Hide mod and plugin names')}</span></div></div>`, btn('Cancel', { k: 'ghost', act: 'dlgClose', arg: '' }) + btn('Save the zip', { k: 'primary', icon: 'archive', act: 'bundleGo', arg: '', key: 'dlgok' }), true);
  if (d.step === 'busy') return wrap('Making the bug report', `<div style="display:flex;gap:12px;align-items:center;margin:6px 0 12px">${ic('refresh', 18, 'spin accc')}<b>Collecting the files</b></div>${pbar(0, 'ind')}`, btn('Cancel', { k: 'ghost', act: 'dlgClose', arg: '' }), true);
  return wrap('Saved', `<div class="banner ok" style="background:var(--raise2)" role="status"><span class="bi">${ic('ok', 22)}</span><div><div class="bt">raul-bug-report.zip</div><div class="bs">In your Documents folder. Nothing was sent. Attach it to your report.</div></div></div>`, btn('Show in folder', { k: 'ghost', icon: 'folder', act: 'openLink', arg: 'browse:bundle' }) + btn('Done', { k: 'primary', act: 'dlgClose', arg: '', key: 'dlgok' }), true);
}

const SCEN_MORE = [['mlDisk', 'List install: disk fills up', 'Stops on the fourth mod'], ['mlFail', 'List install: one mod fails', 'A damaged archive; Retry or Skip'], ['nxFree', 'Nexus check: Free account', 'Downloads by hand'], ['nxRefuse', 'Nexus check: key refused', 'The key is kept but does not work'], ['nxOffline', 'Nexus check: no connection', 'The key is kept, not checked'], ['nxNoRing', 'No keyring on this computer', 'The key is kept in a private file'], ['nxEnv', 'Key set by the environment', 'It cannot be changed here'], ['nxBad', 'Download: a file is damaged', 'It is downloaded again'], ['nxLimit', 'Download: limit reached', 'It pauses and says when it goes on'], ['nxEnd', 'Download: Premium ends', 'It stops partway'], ['ttwFile', 'TTW file not in Downloads', 'Find it, or watch the folder']];
SCEN.push(...SCEN_MORE);

function extraHooks(A, IN) {
  Object.assign(A, mo2Hooks(), lodRowHooks()); IN.mo2Prof = v => { U.dlg.prof = v; };
  Object.assign(A, {
    copyDetails: a => copyDetails(a),
    bundleOpen: () => openDlg({ t: 'ml', k: 'bundle', step: 'form', hide: false }),
    bundleHide: () => { U.dlg.hide = !U.dlg.hide; U.focus = 'bundleHide:'; render(); },
    bundleGo: () => { const d = U.dlg; d.step = 'busy'; U.dlgFresh = true; render(); setTimeout(() => { if (U.dlg !== d) return; d.step = 'done'; U.dlgFresh = true; render(); }, 900); },
    ttwFind: () => { job('find:ttwfile', 1400, () => { toast('No TTW installer in your Downloads folder, or in the folders inside it'); }, { label: 'Looking for the TTW file' }); },
    ttwWatch: () => { if (UT.watch) { UT.watch = false; clearTimeout(UT.t); return render(); } UT.watch = true; UT.t = setTimeout(() => { if (!UT.watch) return; UT.found = true; UT.watch = false; toast(`Found ${S.g.ttwFile} in your Downloads folder`); render(); }, 2600); render(); }
  });
  const wfm = A.wizFinish; A.wizFinish = () => { const m = S.wiz.prof === 'mo2' && S.wiz.mo2; if (m) S.wiz.prof = 'empty'; wfm(); if (m) { const p = P(); p.name = m.profile; toast(`Welcome in. ${p.name}, from Mod Organizer 2, is your profile`); commit(); } };
  const rs = A.doReset; A.doReset = () => { clearTimeout(UT.t); Object.assign(UT, { find: false, watch: false, found: false }); rs(); };
}


/* ===== `raul lod mods`: the generated LOD Mod is a row on Mods, with its states: current, out of date, off ===== */
const genState = p => { const s = farState(p); return !p.far.built ? null : s === 'stale-mods' ? 'must' : s === 'stale-q' ? 'may' : 'ok'; };
function genRow(p, q, filt) {
  const st = genState(p); if (!st || q || filt !== 'all') return '';
  const b = p.far.built, off = !!p.far.genOff, o = U.open.gen, name = `Generated LOD (${esc(p.name)})`;
  const det = `<div class="mdet"><dl class="kv"><dt>What it is</dt><dd>Made by LOD generation. It is not checked for updates, and its file conflicts are expected: it is meant to win them. A new run replaces it and keeps its place and whether it is on.</dd><dt>Made</dt><dd>${fdate(b.t)} ${ftime(b.t)} · ${QUAL[b.q] ? QUAL[b.q][0] : 'Custom'}</dd>${st !== 'ok' ? `<dt>Status</dt><dd>${st === 'must' ? 'LOD out of date' : 'LOD may be out of date'}. Regenerate it to bring it up to date.</dd>` : ''}${off ? '<dt>Off</dt><dd>It is off. A new run keeps it off.</dd>' : ''}</dl><div class="acts">${btn('Delete…', { k: 'ghost', cls: 'sm', icon: 'trash', act: 'genDelete', arg: '' })}${btn('Regenerate…', { k: 'sec', cls: 'sm', icon: 'refresh', act: 'nav', arg: 'far', title: 'Opens the LOD page, where a new run replaces this Mod.' })}</div></div>`;
  return `<div class="sec"><div class="rows"><div class="mrow ${o ? 'open' : ''}" data-genmod="1"><div class="r click" data-act="rowOpen" data-arg="gen"><span class="num">${ic('lod', 16, 'muted')}</span><span class="hit" data-act="genToggle" data-arg="">${cbx(!off, 'genToggle', '', `${plain(p.name)} generated LOD ${off ? 'off' : 'on'}`)}</span>
    <button type="button" class="nm" style="text-align:left;${off ? 'color:var(--muted)' : ''}" data-act="rowOpen" data-arg="gen" data-k="mod:gen" aria-expanded="${!!o}">${name}</button>
    <span class="end">${tag('Generated', 'acc')}${st === 'must' ? tag('LOD out of date', 'warn', 'warn') : st === 'may' ? tag('LOD may be out of date', 'warn', 'warn') : ''}${off ? tag('Off') : ''}<span class="ver">${ftime(b.t)}</span><button type="button" class="chev ${o ? 'on' : ''}" data-act="rowOpen" data-arg="gen" aria-label="Details for the generated LOD" tabindex="-1">${ic('chev', 16)}</button></span></div>${o ? det : ''}</div></div></div>`;
}
function lodRowHooks() {
  return {
    genToggle: () => { const p = P(); p.far.genOff = !p.far.genOff; toast(p.far.genOff ? 'Generated LOD off. A new run keeps it off.' : 'Generated LOD on'); commit(); },
    genDelete: () => confirmDlg('Delete the generated LOD?', `Generated LOD (${esc(P().name)}) leaves your mod list: its files move to the Instance’s trash. The next LOD run makes it again, on top of the list and on.`, 'Delete', 'doGenDelete', '', true),
    doGenDelete: () => { const p = P(); U.dlg = null; p.far.built = null; p.far.genOff = false; delete U.open.gen; toast('Generated LOD deleted'); commit(); }
  };
}

/* ===== `raul setup --import-mo2`: a Mod Organizer 2 profile becomes a new Instance (the first-run wizard's profile step) =====
   MO2 is only read. The three profile files are copied; every mod folder is mirrored with hard links (copies where a link
   cannot be made). When the files disagree, nothing is written. The folders below are samples; no real mod names are used. */
const MO2_DIRS = [
  { id: 'ok', name: 'MO2 New Vegas', path: 'D:\\Modding\\MO2 New Vegas', profiles: ['Default', 'Hardcore'], sel: 'Default' },
  { id: 'one', name: 'MO2 Small', path: 'D:\\Modding\\MO2 Small', profiles: ['Default'], sel: 'Default' },
  { id: 'notmo2', name: 'Documents', path: 'C:\\Users\\you\\Documents', profiles: [], err: 'That folder is not a Mod Organizer 2 instance. Pick the folder that holds ModOrganizer.ini.' },
  { id: 'noprof', name: 'MO2 Empty', path: 'D:\\Modding\\MO2 Empty', profiles: [], err: 'The MO2 instance has no profile.' },
  { id: 'disagree', name: 'MO2 Mixed up', path: 'D:\\Modding\\MO2 Mixed up', profiles: ['Default'], sel: 'Default', dis: [
    ['Error', 'example-plugin.esp', 'plugins.txt activates this plugin, but loadorder.txt does not list it', 'import.plugin-not-in-loadorder'],
    ['Error', 'example-patch.esp', 'plugins.txt and loadorder.txt order the active plugins differently here', 'import.order-differs'],
    ['Error', 'example-other.esp', 'plugins.txt activates this plugin, but only a disabled Mod provides it', 'import.plugin-in-disabled-mod']] },
  { id: 'nolist', name: 'MO2 No plugin list', path: 'D:\\Modding\\MO2 No plugin list', profiles: ['Default'], sel: 'Default', dis: [['Error', 'loadorder.txt', 'the MO2 profile has no loadorder.txt, so the plugin lists cannot be checked against each other', 'import.list-missing']] },
  { id: 'inside', name: 'MO2 inside', path: 'D:\\Modding\\MO2 Inside', profiles: ['Default'], sel: 'Default', err: 'The new Instance would lie inside the MO2 instance. The Toolbox chooses another folder: try again.' },
  { id: 'fail', name: 'MO2 Disk full', path: 'E:\\Modding\\MO2 Disk full', profiles: ['Default'], sel: 'Default', fail: 'A step failed: there is not enough space for the copy. The new Instance was removed again. Nothing was kept.' }
];
const MO2_STAGES = ['Reading the profile', 'Checking that the three profile files agree', 'Copying the profile files', 'Mirroring the mod folders'];
let MO2T = null;
function mo2Result(dir, copy, profile) {
  const un = [['Info', 'settings.ini', 'a profile file the Toolbox does not use yet; it stays in the MO2 instance', 'import.profile-file-not-imported'], ['Info', 'an unmanaged entry', 'an unmanaged MO2 entry (such as a DLC); it has no folder and is not imported', 'import.foreign-entry'], ['Warning', 'Example mod 7', 'listed in modlist.txt but has no folder in the MO2 mods folder; not imported', 'import.mod-folder-missing'], ['Warning', 'overwrite', 'the MO2 overwrite folder holds files (generated output); move them into a Mod first if they matter', 'import.overwrite-not-imported']];
  if (dir.id === 'one') return { profile, mods: 12, enabled: 11, plugins: 14, order: 16, linked: copy ? 0 : 310, copied: copy ? 310 : 0, un: un.slice(0, 2) };
  return { profile, mods: 41, enabled: 36, plugins: 52, order: 58, linked: copy ? 0 : 1204, copied: copy ? 1204 : 0, un };
}
function mo2Dlg(d, wrap) {
  const sev = s => tag(s, s === 'Error' ? 'err' : s === 'Warning' ? 'warn' : 'info', s === 'Error' ? 'err' : s === 'Warning' ? 'warn' : 'info');
  const finds = a => `<div class="rows" style="max-height:200px;overflow:auto;margin-bottom:10px">${a.map(f => `<div class="r" style="flex-wrap:wrap"><span class="nm">${esc(f[1])}</span><span class="end">${sev(f[0])}</span><div class="sub" style="width:100%">${esc(f[2])} <span class="mono">${esc(f[3])}</span></div></div>`).join('')}</div>`;
  if (d.step === 'form') {
    const dir = MO2_DIRS[d.sel], many = dir.profiles.length > 1;
    return wrap('Import from Mod Organizer 2', `<p>Pick your Mod Organizer 2 folder. It is only read: nothing in it changes.</p><div class="rows picker" role="listbox" aria-label="Mod Organizer 2 folders" style="margin-bottom:12px">${MO2_DIRS.map((x, i) => `<div class="r" role="option" tabindex="0" aria-selected="${d.sel === i}" data-act="mo2Sel" data-arg="${i}" data-k="mo2:${x.id}">${ic('folder', 18)}<div style="min-width:0"><div class="nm">${esc(x.name)}</div><div class="sub mono">${esc(x.path)}</div></div></div>`).join('')}</div>
      ${many ? `<div class="field"><label for="mo2p">Profile</label><select id="mo2p" class="inp" data-in="mo2Prof" data-val="${esc(d.prof)}" data-k="mo2p" style="height:34px">${dir.profiles.map(n => `<option value="${esc(n)}" ${n === d.prof ? 'selected' : ''}>${esc(n)}</option>`).join('')}</select></div>` : ''}
      <div class="r click" role="button" tabindex="0" data-act="mo2Copy" data-arg="" data-k="mo2copy" style="margin-top:8px">${cbx(d.copy, 'mo2Copy', '', 'Copy every file')}<div style="min-width:0"><div class="nm">Copy every file</div><div class="sub">Off: files are hard-linked where they can be, so they take no extra space. On: every file is copied.</div></div></div>
      ${d.err ? `<div class="banner err" role="alert" style="margin-top:10px;background:var(--raise2)"><span class="bi">${ic('err', 22)}</span><div><div class="bt">Nothing was imported</div><div class="bs">${esc(d.err)}</div></div></div>` : ''}`,
      btn('Cancel', { k: 'ghost', act: 'dlgClose', arg: '' }) + btn('Import', { k: 'primary', icon: 'dl', act: 'mo2Go', arg: '', key: 'dlgok' }));
  }
  if (d.step === 'busy') { const i = Math.min(3, Math.floor(d.p * 4)); return wrap('Importing from Mod Organizer 2', `<div style="display:flex;gap:12px;align-items:center;margin:6px 0 10px">${ic('refresh', 18, 'spin accc')}<b>${MO2_STAGES[i]}${i === 3 ? ` · ${Math.round(d.p * 41)} of 41 folders` : ''}</b></div>${pbar(d.p)}<p class="sub" style="margin-top:8px">MO2 is only read. If a step fails, the new Instance is removed again.</p>`, btn('Cancel', { k: 'ghost', act: 'mo2Cancel', arg: '' })); }
  if (d.step === 'disagree') return wrap('The profile files disagree', `<div class="banner err" role="alert" style="background:var(--raise2);margin-bottom:10px"><span class="bi">${ic('err', 22)}</span><div><div class="bt">Nothing was written</div><div class="bs">Fix these in Mod Organizer 2, or pick another profile, then try again.</div></div></div>${finds(d.dis)}`, btn('Back', { k: 'primary', act: 'mo2Again', arg: '', key: 'dlgok' }));
  if (d.step === 'failed') return wrap('The import stopped', `<div class="banner err" role="alert" style="background:var(--raise2)"><span class="bi">${ic('err', 22)}</span><div><div class="bt">Nothing was kept</div><div class="bs">${esc(d.err)}</div></div></div>`, btn('Back', { k: 'primary', act: 'mo2Again', arg: '', key: 'dlgok' }));
  const r = d.res;
  return wrap(`Profile ${esc(r.profile)} imported`, `<div class="banner ok" role="status" style="background:var(--raise2);margin-bottom:10px"><span class="bi">${ic('ok', 22)}</span><div><div class="bt">${plural(r.mods, 'mod folder')}, ${r.enabled} on</div><div class="bs">${plural(r.order, 'plugin')} in the load order, ${r.plugins} active · ${r.linked} hard-linked, ${r.copied} copied</div></div></div>${r.un.length ? `<div class="sub" style="margin-bottom:6px">Left out or not mapped</div>${finds(r.un)}` : ''}<p class="sub">Setup continues with this profile. MO2 was not changed.</p>`, btn('Use this profile', { k: 'primary', icon: 'check', act: 'mo2Use', arg: '', key: 'dlgok' }));
}
function mo2Hooks() {
  return {
    mo2Open: () => { const d = MO2_DIRS[0]; openDlg({ t: 'ml', k: 'mo2', step: 'form', sel: 0, prof: d.sel, copy: false, err: '' }); },
    mo2Sel: a => { const d = U.dlg, x = MO2_DIRS[+a]; d.sel = +a; d.prof = x.sel || ''; d.err = ''; U.focus = 'mo2:' + x.id; render(); },
    mo2Copy: () => { U.dlg.copy = !U.dlg.copy; U.focus = 'mo2copy'; render(); },
    mo2Again: () => { U.dlg.step = 'form'; U.dlgFresh = true; render(); },
    mo2Cancel: () => { clearInterval(MO2T); U.dlg.step = 'form'; U.dlg.err = 'You cancelled it. Nothing was kept.'; U.dlgFresh = true; render(); },
    mo2Go: () => {
      const d = U.dlg, x = MO2_DIRS[d.sel]; d.err = '';
      if (x.err) { d.err = x.err; return render(); }
      d.step = 'busy'; d.p = 0; U.dlgFresh = true; render();
      clearInterval(MO2T);
      MO2T = setInterval(() => {
        if (U.dlg !== d || d.step !== 'busy') return clearInterval(MO2T);
        d.p = Math.min(1, d.p + 0.12);
        if (x.dis && d.p >= 0.3) { clearInterval(MO2T); d.step = 'disagree'; d.dis = x.dis; d.p = 0; }
        else if (x.fail && d.p >= 0.7) { clearInterval(MO2T); d.step = 'failed'; d.err = x.fail; }
        else if (d.p >= 1) { clearInterval(MO2T); d.step = 'done'; d.res = mo2Result(x, d.copy, d.prof || 'Default'); }
        U.dlgFresh = true; render();
      }, 350);
    },
    mo2Use: () => { const r = U.dlg.res; U.dlg = null; S.wiz.prof = 'mo2'; S.wiz.mo2 = { profile: r.profile, mods: r.mods, enabled: r.enabled }; U.focus = 'wizMo2'; commit(); }
  };
}
