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
const ERR_TEXT = { archive: ['Installing a mod', 'This archive is damaged'], update: ['Updating the Toolbox', 'The download stopped'], play: ['Starting the game', 'Play stopped by a check'], mldisk: ['Installing a Mod list', 'Not enough space to go on'], mlbusy: ['Installing a Mod list', 'The Instance is in use'], import: ['Importing a Mod list', 'The list could not be read'], nxend: ['Downloading for a Mod list', 'Premium ended during the run'] };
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
  if (d.k !== 'bundle') return '';
  if (d.step === 'form') return wrap('Make a bug report', `<div class="rows" style="margin-bottom:12px"><div class="r"><span class="nm">What goes in</span><span class="end">${tag('Versions')}${tag('System')}${tag('Mods and plugins')}${tag('Doctor report')}${tag('Last logs')}</span></div><div class="r"><span class="nm">What stays out</span><span class="end">${tag('Game files', 'ok', 'lock')}${tag('Your Nexus key', 'ok', 'lock')}</span></div><div class="r click" data-act="bundleHide" data-arg="" style="min-height:56px"><div style="flex:1"><div class="nm">Hide mod and plugin names</div><div class="sub">They are replaced by codes. Your home folder is always written as ~.</div></div><span class="end">${sw(d.hide, 'bundleHide', '', 'Hide mod and plugin names')}</span></div></div>`, btn('Cancel', { k: 'ghost', act: 'dlgClose', arg: '' }) + btn('Save the zip', { k: 'primary', icon: 'archive', act: 'bundleGo', arg: '', key: 'dlgok' }), true);
  if (d.step === 'busy') return wrap('Making the bug report', `<div style="display:flex;gap:12px;align-items:center;margin:6px 0 12px">${ic('refresh', 18, 'spin accc')}<b>Collecting the files</b></div>${pbar(0, 'ind')}`, btn('Cancel', { k: 'ghost', act: 'dlgClose', arg: '' }), true);
  return wrap('Saved', `<div class="banner ok" style="background:var(--raise2)" role="status"><span class="bi">${ic('ok', 22)}</span><div><div class="bt">raul-bug-report.zip</div><div class="bs">In your Documents folder. Nothing was sent. Attach it to your report.</div></div></div>`, btn('Show in folder', { k: 'ghost', icon: 'folder', act: 'openLink', arg: 'browse:bundle' }) + btn('Done', { k: 'primary', act: 'dlgClose', arg: '', key: 'dlgok' }), true);
}

const SCEN_MORE = [['mlDisk', 'List install: disk fills up', 'Stops on the fourth mod'], ['mlFail', 'List install: one mod fails', 'A damaged archive; Retry or Skip'], ['nxFree', 'Nexus check: Free account', 'Downloads by hand'], ['nxRefuse', 'Nexus check: key refused', 'The key is kept but does not work'], ['nxOffline', 'Nexus check: no connection', 'The key is kept, not checked'], ['nxNoRing', 'No keyring on this computer', 'The key is kept in a private file'], ['nxEnv', 'Key set by the environment', 'It cannot be changed here'], ['nxBad', 'Download: a file is damaged', 'It is downloaded again'], ['nxLimit', 'Download: limit reached', 'It pauses and says when it goes on'], ['nxEnd', 'Download: Premium ends', 'It stops partway'], ['ttwFile', 'TTW file not in Downloads', 'Find it, or watch the folder']];
SCEN.push(...SCEN_MORE);

function extraHooks(A, IN) {
  Object.assign(A, {
    copyDetails: a => copyDetails(a),
    bundleOpen: () => openDlg({ t: 'ml', k: 'bundle', step: 'form', hide: false }),
    bundleHide: () => { U.dlg.hide = !U.dlg.hide; U.focus = 'bundleHide:'; render(); },
    bundleGo: () => { const d = U.dlg; d.step = 'busy'; U.dlgFresh = true; render(); setTimeout(() => { if (U.dlg !== d) return; d.step = 'done'; U.dlgFresh = true; render(); }, 900); },
    ttwFind: () => { job('find:ttwfile', 1400, () => { toast('No TTW installer in your Downloads folder, or in the folders inside it'); }, { label: 'Looking for the TTW file' }); },
    ttwWatch: () => { if (UT.watch) { UT.watch = false; clearTimeout(UT.t); return render(); } UT.watch = true; UT.t = setTimeout(() => { if (!UT.watch) return; UT.found = true; UT.watch = false; toast(`Found ${S.g.ttwFile} in your Downloads folder`); render(); }, 2600); render(); }
  });
  const rs = A.doReset; A.doReset = () => { clearTimeout(UT.t); Object.assign(UT, { find: false, watch: false, found: false }); rs(); };
}
