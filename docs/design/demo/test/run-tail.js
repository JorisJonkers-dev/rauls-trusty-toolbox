// SPDX-License-Identifier: GPL-3.0-only
// usage: node test/run.js  — walks every flow at 1280x720 and writes ../screenshots/ ; exits non-zero on console errors or failed checks
const { chromium } = require('playwright');
const path = require('path'); const fs = require('fs');
const FILE = 'file://' + path.resolve(__dirname, '../index.html');
const OUT = path.resolve(__dirname, '../shots/dev2'); fs.mkdirSync(OUT, { recursive: true });
const errors = []; const fails = []; let n = 0;
const ok = (c, m) => { if (!c) { fails.push(m); console.log('FAIL', m); } };
(async () => {
  const b = await chromium.launch();
  const ctx = await b.newContext({ viewport: { width: 1366, height: 768 } });
  const pg = await ctx.newPage();
  pg.on('console', m => { if (m.type() === 'error' || m.type() === 'warning') errors.push(m.text()); });
  pg.on('pageerror', e => errors.push('pageerror: ' + e.message));
  const shot = async name => { await pg.waitForTimeout(250); await pg.locator('#win').screenshot({ path: path.join(OUT, `${String(++n).padStart(2, '0')}-${name}.png`) }); };
  const click = async (sel, o) => { await pg.locator(sel).first().click(o); await pg.waitForTimeout(120); };
  const ev = (f, a) => pg.evaluate(f, a); const w = (ms = 150) => pg.waitForTimeout(ms);
  const act = (a, arg) => `[data-act="${a}"]${arg !== undefined ? `[data-arg="${arg}"]` : ''}`;
  const text = async () => pg.locator('#app').innerText();
  const waitText = async (t, ms = 15000) => pg.waitForFunction(t => document.querySelector('#app').innerText.includes(t), t, { timeout: ms });
  await pg.goto(FILE); await pg.evaluate(() => localStorage.clear()); await pg.reload();

  await pg.evaluate(() => { S.wiz = { ...S.wiz, step: 7, game: { path: FOLDERS.fnv[0][1], ok: true }, store: { path: FOLDERS.store[1][1], free: 142 }, engine: true, fo3: { path: FOLDERS.fo3[0][1], ok: true }, ttw: 'added', prof: 'hard', far: 'built', q: 'high' }; A.wizFinish(); U.toasts = []; render(); });
  // ---- system
  await click(act('nav', 'system')); await pg.waitForTimeout(500); await shot('system-checking'); await waitText('Checked', 4000); await shot('system');
  await click(act('vopen', 'toolbox')); await shot('system-changes');
  await pg.keyboard.press('Control+Shift+D'); await click(act('scen', 'dl')); await pg.keyboard.press('Control+Shift+D');
  await click(act('update')); await waitText('download stopped', 6000); await shot('system-update-failed');
  await pg.keyboard.press('Control+Shift+D'); await click(act('scen', 'dl')); await pg.keyboard.press('Control+Shift+D');
  await click(act('update')); await pg.waitForTimeout(2500); await shot('system-updating'); await waitText('Go back to 0.5.0', 12000); await shot('system-updated');
  await click(act('sec', 'engines')); await click(act('mlUpdate')); await shot('system-engines'); await waitText('4 new messages', 5000);

  // ---- doctor
  await pg.keyboard.press('Control+Shift+D'); await click(act('scen', 'disk')); await pg.keyboard.press('Control+Shift+D');
  await click(act('nav', 'doctor')); await shot('doctor-not-run'); await click(act('docRun')); await pg.waitForTimeout(1500); await shot('doctor-running'); await pg.waitForTimeout(3000); await shot('doctor-results');

  // ---- settings
  await click(act('nav', 'settings')); await shot('settings');
  await click(act('secS', 's_store')); await click(act('secS', 's_nexus')); await shot('settings-storage-nexus');
  ok(!(await text()).includes('Window mode'), 'Settings holds no game settings: they live on Game settings');
  await click(act('secS', 'adv')); await click(act('secS', 's_look')); await click(act('gset', 'hc')); await shot('settings-high-contrast'); await click(act('gset', 'hc'));
  await pg.keyboard.press('Control+Shift+D'); await click(act('scen', 'disk')); await pg.keyboard.press('Control+Shift+D');

  // ---- palette, shortcuts, keyboard
  await pg.keyboard.press('Control+k'); await pg.keyboard.type('load'); await shot('palette'); await pg.keyboard.press('Enter');
  ok((await text()).includes('Load order'), 'palette navigates');
  await pg.locator('body').press('?'); await shot('shortcuts'); await pg.keyboard.press('Escape');

  // ---- reset to setup
  await click(act('nav', 'settings')); await click(act('resetAll')); await click('[data-k="dlgok"]'); await shot('reset-to-wizard');
  ok((await text()).includes("Let's get New Vegas ready"), 'reset runs setup again');
  // skip TTW + later far view path
  await click(act('wizNext')); await waitText('Found'); await click(act('wizNext')); await click(act('wizNext')); await click(act('wizEngine')); await waitText('Installed', 8000); await click(act('wizNext'));
  await click(act('wizTtw', 'skip')); await click(act('wizNext')); await click(act('wizProf', 'vplus')); await click(act('wizNext')); await click(act('wizFar', 'later')); await click(act('wizNext')); await click(act('wizFinish'));
  await shot('home-skipped-ttw-later-lod'); await click(act('nav', 'mods')); ok((await text()).includes('Not added'), 'TTW not added after skip');
  await click(act('nav', 'far')); ok((await text()).includes('Not built'), 'LOD not built after later');
  // reduced motion
  await pg.emulateMedia({ reducedMotion: 'reduce' }); await click(act('farBuild', '')); await pg.waitForTimeout(800); await shot('lod-building-reduced-motion');

  // ---- Mod lists, the Nexus key, import and export, the extras: pictures 90 up (the pictures above keep their numbers)
  await pg.emulateMedia({ reducedMotion: 'no-preference' });
  const pic = name => shot(name);
  const scen = async k => { await pg.keyboard.press('Control+Shift+D'); await w(100); await click(act('scen', k)); await pg.keyboard.press('Escape'); await w(100); };
  const ready = async o => { await pg.goto(FILE); await pg.evaluate(() => localStorage.clear()); await pg.reload(); await w(200); await ev(o => { S.wiz = { ...S.wiz, step: 7, game: { path: FOLDERS.fnv[0][1], ok: true }, store: { path: FOLDERS.store[1][1], free: 142 }, engine: true, fo3: { path: FOLDERS.fo3[0][1], ok: true }, ttw: 'added', prof: 'empty', far: 'later', q: 'balanced' }; S.g.bseed = 1; A.wizFinish(); U.toasts = []; P().name = 'Mine'; U.page = 'colls'; UM.open = o.open ? 'beautiful' : null; if (!o.noTtw) P().ttwOn = true; commit(); }, o || {}); await w(250); };
  const install = async () => { await click(act('mlInstall')); await pg.keyboard.press('Enter'); };
  await pg.goto(FILE); await pg.evaluate(() => localStorage.clear()); await pg.reload();
  await click(act('wizNext')); await waitText('Found'); await click(act('wizNext')); await click(act('wizNext')); await click(act('wizEngine')); await waitText('Installed', 8000); await click(act('wizNext')); await click(act('wizTtw', 'skip')); await click(act('wizNext')); await click(act('wizProf', 'mlist')); await pic('wizard-6-profile-with-lists');
  const cardsN = await ev(() => [...document.querySelectorAll('.pcard')].map(c => { const r = c.getBoundingClientRect(); return [Math.round(r.width), Math.round(r.height)]; }));
  ok(cardsN.length === 6 && cardsN.every(c => Math.abs(c[0] - cardsN[0][0]) <= 1 && Math.abs(c[1] - cardsN[0][1]) <= 3), 'the wizard profile cards stay equal with the list cards');
  await ready({ noTtw: true, open: true }); await ev(() => { S.g.ttwInstalled = false; commit(); }); await pic('collection-needs-ttw');
  await ready(); await pic('collections-choose');
  await click(act('mlOpen', 'beautiful')); await w(200); await pic('collection-plan');
  await click(act('mlFilt', 'missing')); await pic('collection-plan-to-download'); await click(act('mlFilt', 'all'));
  await click(act('mlInstall')); await pic('collection-install-confirm'); await pg.keyboard.press('Enter'); await w(2200); await pic('collection-installing');
  await waitText('mods installed', 25000); await w(300); await pic('collection-done');
  await click(act('mlAsk', '')); await pic('collection-questions'); for (let i = 0; i < 12 && await ev(() => !!U.dlg); i++) { await pg.keyboard.press('Enter'); await w(150); } await click(act('mlDiscard'));
  await click(act('mlFilt', 'missing'));
  const hashed = await ev(() => { const L = mlBeautiful(), c = mlCounts(L, P()); return L.mods.filter(m => c.st.get(m.id) === 'missing' && m.src === 'nexus').map(m => [m.id, hash(m.id) % 5]); });
  const good = hashed.find(x => x[1] !== 0)[0], wrongId = hashed.find(x => x[1] === 0)[0];
  await ev(() => { ['fixes', 'textures', 'light', 'world', 'people', 'guns'].forEach(g => { UM.g[g] = true; }); render(); }); await w(100);
  const openPage = async id => { await ev(id => document.querySelector(`[data-act="mlOpenPage"][data-arg="${id}"]`).scrollIntoView({ block: 'center' }), id); await click(`[data-act="mlOpenPage"][data-arg="${id}"]`); };
  await openPage(good); await pic('collection-waiting-for-file'); await waitText('Found the file', 4000); await w(2200);
  await openPage(wrongId); await waitText('It was not used', 4000); await pic('collection-wrong-file');
  await ready({ open: true }); await install(); await w(1500); await click(act('mlCancel')); await pic('collection-stopped');
  await ready({ open: true }); await scen('mlDisk'); await install(); await waitText('Not enough space to go on', 8000); await pic('collection-error-disk');
  await ready({ open: true }); await scen('mlFail'); await install(); await waitText('mods installed', 25000); await click(act('mlFilt', 'ready')); await pic('collection-failed-mod');
  await ready({ open: true }); await ev(() => { U.run = { pid: S.active, start: Date.now() }; render(); }); await install(); await w(300); await pic('collection-instance-in-use'); await ev(() => { U.run = null; render(); });
  // the Nexus key
  await ready(); await click(act('nav', 'settings')); await click('.sech[data-arg="s_nexus"] .t'); await pic('nexus-no-key');
  const keyText = 'dotsdotsdotsdots';
  const saveKey = async t => { await pg.fill('[data-in="nxKey"]', keyText); await click(act('nxSave')); await waitText(t, 4000); await w(250); };
  const removeKey = async () => { await click(act('nxRemove')); await pg.keyboard.press('Enter'); await w(150); };
  await saveKey('Example account'); await pic('nexus-premium'); await click(act('nxRemove')); await pic('nexus-remove-confirm'); await pg.keyboard.press('Enter'); await w(150);
  await scen('nxFree'); await saveKey('Example account'); await pic('nexus-free'); await removeKey(); await scen('nxFree');
  await scen('nxRefuse'); await saveKey('Nexus refused this key'); await pic('nexus-refused'); await removeKey(); await scen('nxRefuse');
  await scen('nxOffline'); await saveKey('No connection to Nexus'); await pic('nexus-offline'); await removeKey(); await scen('nxOffline');
  await scen('nxNoRing'); await saveKey('Example account'); await pic('nexus-private-file'); await removeKey(); await scen('nxNoRing');
  await scen('nxEnv'); await pic('nexus-environment'); await scen('nxEnv');
  await ready({ open: true }); await pic('collection-key-prompt'); await click(act('nxKeyDlg')); await pg.keyboard.type(keyText); await pg.keyboard.press('Enter'); await waitText('Premium account', 4000); await pg.keyboard.press('Enter'); await w(150);
  await click(act('nxGoDl')); await w(1500); await pic('collection-download-running'); await click(act('nxPause')); await click(act('nxCancel'));
  await ev(() => { S.g.ml.dl = null; commit(); }); await scen('nxBad'); await click(act('nxGoDl')); await waitText('damaged', 12000); await pic('collection-download-damaged'); await click(act('nxPause')); await click(act('nxCancel')); await scen('nxBad');
  await ev(() => { S.g.ml.dl = null; commit(); }); await scen('nxLimit'); await click(act('nxGoDl')); await waitText('Nexus limit reached', 15000); await pic('collection-download-limit'); await click(act('nxCancel')); await scen('nxLimit');
  await ev(() => { S.g.ml.dl = null; S.g.ml.nx.check = 'premium'; commit(); }); await scen('nxEnd'); await click(act('nxGoDl')); await waitText('Your Premium ended', 15000); await pic('collection-download-premium-ended'); await click(act('nxCancel')); await scen('nxEnd');
  // import and export
  await ready(); await click(act('mlImport')); await pic('import-pick');
  const tryFile = async (name, expect, shotName) => { await ev(n => { const i = ML_FILES.findIndex(f => f.name === n); U.dlg.step = 'pick'; U.dlg.sel = i; render(); }, name); await w(80); await click(act('mlCheck')); await waitText(expect, 4000); if (shotName) await pic(shotName); };
  await tryFile('shopping.toml', 'This is not a TOML file', 'import-error-not-toml'); await tryFile('future-list.toml', 'This collection uses another format', 'import-error-schema'); await tryFile('other-game.toml', 'This collection is for another game', 'import-error-game');
  await tryFile('broken-rules.toml', 'breaks', 'import-error-rules'); await tryFile('empty.toml', 'This file is empty', 'import-error-empty'); await tryFile('everything.toml', 'This file is too big', 'import-error-big');
  await tryFile('html-name.toml', 'Nothing has changed yet', 'import-html-name'); await click(act('mlAgain')); await tryFile('example-list.toml', 'Nothing has changed yet', 'import-preview'); await click(act('mlKeep', ''));
  await click(act('mlImport')); await tryFile('example-list.toml', 'is already in the Toolbox', 'import-duplicate'); await click(act('mlDup', 'both')); await click(act('mlKeep', ''));
  await pic('collections-mine'); await click(act('mlImport')); await ev(() => { S.g.ttwInstalled = false; render(); }); await tryFile('example-ttw.toml', 'requires Tale of Two Wastelands', 'import-needs-ttw'); await click(act('mlKeep', '')); await ev(() => { S.g.ttwInstalled = true; commit(); });
  await click(act('mlImport')); await pg.setInputFiles('#mlFile', { name: 'my-own.toml', mimeType: 'text/plain', buffer: Buffer.from('schema = "raul-modlist/1"\nid = "my-own"\nname = "My own"\ngame = "fnv"\ntarget = "vanilla"\nplugins = "loot"\n') }); await waitText('Nothing has changed yet', 3000); await click(act('mlKeep', '')); await click(act('mlOpen', 'my-own')); await pic('collection-empty');
  await ready(); await ev(() => { const p = P(); p.mods.push({ id: 'war', on: true, g: 'ug', at: Date.now(), opts: [] }); p.mods.push({ id: 'tld', on: true, g: 'ug', at: Date.now(), opts: [] }); commit(); }); await w(100);
  await click(act('mlExport')); await pg.fill('#expName', 'My share'); await pic('export-form'); await click('[data-act="mlExpGo"]'); await waitText('my-share.toml', 4000); await pic('export-done'); await pg.keyboard.press('Escape');
  // the extras
  await ready(); await ev(() => { render(); }); await click(act('install')); await ev(() => { U.dlg.sel = ARCH.findIndex(a => a.mod === 'slt'); render(); }); await click(act('instNext')); await click(act('instGo')); await waitText('Raul added its add-on', 6000); await w(300);
  await ev(() => { U.open.rlg = true; render(); }); await pic('installed-addon-made-by-raul'); await ev(() => { P().mods.find(m => m.id === 'nmc').on = true; P().mods.find(m => m.id === 'ojo').on = true; U.open = {}; U.open.nmc = true; U.q = ''; render(); }); await pic('installed-mod-conflicts'); await ev(() => { U.open = {}; render(); });
  await click(act('nav', 'game')); await pic('game-settings-options'); ok((await text()).includes('Options') && (await text()).includes('INI files'), 'Game settings has Options and INI files');
  await click(act('gsOpen', 'win')); await pic('game-settings-option-open'); await click(act('gfxSeg', 'win:Borderless')); await w(200); await pic('game-settings-unsaved-bar');
  ok((await text()).includes('Unsaved settings') && (await text()).includes('Save changes'), 'a change shows the Unsaved settings bar'); ok((await text()).includes('Uses the display’s resolution'), 'Borderless uses the display resolution');
  await click(act('gsOpen', 'cap')); await pg.selectOption('[data-k="gfx:cap"]', 'Custom…'); await w(200); await pic('game-settings-custom-frame-cap'); ok(await ev(() => !!document.querySelector('input[type=number]')), 'a custom frame cap asks for a number');
  await click(act('gsOpen', 'match')); await click(act('gsSensGame', 'cs2')); await pic('game-settings-match-sensitivity'); await click(act('gsSensUse'));
  await click(act('gsSave')); await w(250); ok(await ev(() => S.g.gs.win === 'Borderless' && !U.gsDraft), 'Save changes keeps the settings');
  await click(act('gsTab', 'ini')); await pic('game-settings-ini-files'); ok((await text()).includes('Set in Options'), 'the INI files show which lines Options set');
  await click(act('gsTab', 'ui')); await click(act('gsOpen', 'shadow')); await click(act('gsHand', 'shadow')); await w(200); await pic('game-settings-edit-in-ini'); ok((await text()).includes('Open in INI'), 'Edit in the INI file instead gives Open in INI');
  await click(act('gsLine', 'shadow')); await w(250); await pic('game-settings-ini-line'); await click(act('gsDiscard'));
  await click('.sech[data-arg="adv"] .t'); await click(act('bundleOpen')); await pic('bug-report'); await pg.keyboard.press('Escape');
  await scen('ttwFile'); await ev(() => { U.page = 'ttw'; U.ttwFlow = { step: 1 }; render(); }); await w(150); await pic('ttw-watch');
  await scen('ttwFile');
  // the pictures in the install options, saving a version, deleting a mod, locking a plugin
  await ready(); await ev(() => { render(); }); await click(act('install')); await click('[data-act="archSel"][data-arg="1"]'); await click(act('instNext')); await pic('install-options-picture');
  const big = await ev(() => document.querySelector('.fpic svg').getBoundingClientRect().width); ok(big > 600, 'the install options picture is the main part of the dialog (' + big + ' px wide)');
  await click('[data-act="picZoom"]'); await pic('install-options-picture-full'); ok(await ev(() => !!document.querySelector('.zoom')), 'a click opens the picture full size'); await pg.keyboard.press('Escape'); await w(150); ok(await ev(() => !document.querySelector('.zoom') && !!U.dlg), 'Escape closes only the full size picture'); await pg.keyboard.press('Escape');
  await ready(); await click(act('nav', 'mods')); await click(act('modToggle', 'wfo')); await w(200); await pic('changes-bar'); await click(act('vChanges')); await pic('changes-dialog'); await pg.keyboard.press('Escape'); await w(150);
  ok((await text()).includes('View changes'), 'after a change the bar offers View changes');
  await click(act('vChanges')); await click(act('vCreateStart')); await pg.waitForFunction(() => document.activeElement && document.activeElement.id === 'vcIn'); await pg.keyboard.type('Without flora'); await pic('create-version-dialog'); await pg.keyboard.press('Enter'); await w(300);
  ok(await ev(() => P().versions.some(v => v.name === 'Without flora') && !P().pending), 'the saved version has the name and the bar is gone');
  await ev(() => A.modRemove('wfo')); await w(200); await pic('mod-delete-profiles'); ok((await text()).includes('The mod will be removed from the following profiles'), 'deleting a mod lists the profiles'); await pg.keyboard.press('Escape');
  await click(act('nav', 'load')); await click('[data-act="plugLock"]'); await w(200); await pic('load-plugin-locked'); ok(await ev(() => P().plugins.some(x => x.lock)), 'a plugin can be locked for Sort');
  // the generated LOD row and the Mod Organizer 2 import
  await ready(); await ev(() => { const p = P(); p.far.built = { sig: farSig(p), q: p.far.q, fine: null, t: Date.now() - 3600e3, size: 1, n: 3 }; U.page = 'mods'; render(); }); await w(200);
  ok((await text()).includes('Generated LOD (Mine)'), 'the generated LOD is a row on Mods'); await pic('installed-generated-lod');
  await ev(() => { P().far.built.sig = 'x'; U.open.gen = true; render(); }); await w(200); ok((await text()).includes('LOD out of date'), 'a stale LOD says so'); await pic('installed-generated-lod-stale');
  await click(act('genToggle')); await w(150); ok(await ev(() => P().far.genOff === true), 'the generated LOD can be switched off'); await pic('installed-generated-lod-off');
  await pg.goto(FILE); await pg.evaluate(() => localStorage.clear()); await pg.reload();
  await click(act('wizNext')); await waitText('Found'); await click(act('wizNext')); await click(act('wizNext')); await click(act('wizEngine')); await waitText('Installed', 8000); await click(act('wizNext')); await click(act('wizTtw', 'skip')); await click(act('wizNext'));
  await pic('wizard-6-mo2-link'); await click(act('mo2Open')); await pic('mo2-pick'); await click(act('mo2Go')); await w(900); await pic('mo2-importing');
  await waitText('imported', 8000); await pic('mo2-done'); await click(act('mo2Use')); await w(200); await pic('wizard-6-mo2-imported');
  await click(act('mo2Open')); await click('[data-act="mo2Sel"][data-arg="4"]'); await click(act('mo2Go')); await waitText('The profile files disagree', 8000); await pic('mo2-disagree'); await click(act('mo2Again'));
  await click('[data-act="mo2Sel"][data-arg="2"]'); await click(act('mo2Go')); await w(200); await pic('mo2-error'); ok((await text()).includes('not a Mod Organizer 2 instance'), 'a folder that is not MO2 is refused');
  await click('[data-act="mo2Sel"][data-arg="7"]'); await click(act('mo2Go')); await waitText('Nothing was kept', 8000); await pic('mo2-failed'); await pg.keyboard.press('Escape');
  // LOD settings: the Advanced settings card, Restore defaults, Undo restore; the plan's four counts
  await ready(); await ev(() => { A.nav('farset'); }); await w(200); await click(act('sec', 'lodAdv')); await w(150); await pic('lod-settings-advanced-locked');
  await click(act('advUnderstand')); await ev(() => document.querySelector('[data-in="advIn"][aria-label="Workers"]').scrollIntoView({ block: 'center' })); await w(150);
  await ev(() => { document.querySelector('[data-in="advIn"][aria-label="Workers"]').focus(); }); await pg.keyboard.type('4'); await pg.keyboard.press('Tab'); await w(200); await pic('lod-settings-advanced-open');
  await ev(() => A.fineReset()); await w(200); await pic('lod-settings-restore-confirm'); await pg.keyboard.press('Enter'); await w(250); await ev(() => { U.toasts = []; render(); }); await w(150); await pic('lod-settings-undo-restore');
  ok(await ev(() => !document.querySelector('[data-act="fineUndo"]').disabled), 'Undo restore is offered after a restore');
  await ready({ open: true }); await ev(() => { const c = mlCounts(mlGet('beautiful'), P()); window.__c = c; }); await w(100); await pic('collection-plan-counts');
  const cn = await ev(() => { const c = window.__c; return c.present + c.ready + c.missing + c.off <= c.all + c.off; }); ok(cn, 'the four counts do not count a switched-off mod twice as to download');
  // System: every part shows its version and how it updates; the engine updates on its own
  await ready(); await click(act('nav', 'system')); await waitText('Checked', 6000); await w(200);
  const sysT = await text(); ok(sysT.includes('Updates with the Toolbox') && sysT.includes('Updates on its own'), 'each part says how it updates');
  ok(await ev(() => !!document.querySelector('[data-act="engUpdate"]')) && sysT.includes('will be updated with the Toolbox'), 'the engine has its own update, the linked parts wait for the Toolbox'); await pic('system-parts-versions');
  await click(act('engUpdate')); await w(1800); await pic('system-engine-updating'); await waitText('will run the game from the next start', 9000); await w(300); await ev(() => { U.toasts = []; render(); }); await w(200); await pic('system-engine-updated');
  ok(await ev(() => S.g.engine === '0.25.0' && S.g.engPrev === '0.24.0' && !!document.querySelector('[data-act="engBack"]')), 'the engine is updated alone and the previous one is kept'); ok(await ev(() => S.g.tbVer === '0.5.0'), 'the Toolbox did not move with it');
  await ready(); await click(act('nav', 'settings')); await click('.sech[data-arg="s_upd"] .t'); await w(150); ok((await text()).includes('Stable: only engines this Toolbox has tested.'), 'Settings has the engine channel, Stable by default'); await pic('settings-engine-channel');
  await click(act('engChan', 'rolling')); await w(150); ok((await text()).includes('dev and preview builds included'), 'Rolling says what it offers');
  await click(act('nav', 'system')); await waitText('Checked', 6000); await w(200); ok((await text()).includes('0.26.0-dev') && (await text()).includes('Dev build'), 'Rolling offers the newest engine, marked as a dev build'); await pic('system-engine-rolling');

  // setup Mods step for a collection profile, Finish later
  await pg.goto(FILE); await pg.evaluate(() => localStorage.clear()); await pg.reload();
  await click(act('wizNext')); await waitText('Found'); await click(act('wizNext')); await click(act('wizNext')); await click(act('wizEngine')); await waitText('Installed', 8000); await click(act('wizNext')); await click(act('wizTtw', 'skip')); await click(act('wizNext'));
  await click(act('wizProf', 'mlist')); await click(act('wizNext')); await w(300); await pic('wizard-7-mods-step');
  ok((await text()).includes('step 7 of 9') && (await text()).includes('requires Tale of Two Wastelands'), 'a collection profile adds a Mods step that says it requires TTW');
  await click(act('wizModsLater')); await w(300); ok((await text()).includes('First LOD') || (await text()).includes('LOD'), 'Finish later moves on to LOD'); await pic('wizard-8-lod-after-mods-later');
  // enable the mods of a collection for the current profile
  await ready(); await ev(() => { U.page = 'colls'; UM.open = 'beautiful'; render(); }); await w(300); await pic('collection-enable-from-list');
  const mid = await ev(() => { const L = mlBeautiful(), c = mlCounts(L, P()); return L.mods.find(m => c.st.get(m.id) === 'present').id; });
  await click(act('mlModToggle', mid)); await w(200); ok(await ev(() => P().mods.some(m => m.on)), 'a present mod of the collection can be enabled for this profile from its list');
  await click(act('mlAllOn')); await w(300); await pic('collection-enable-all'); ok(await ev(() => P().mods.filter(m => m.on).length > 5), 'Enable all enables every present mod');
  // Add from Nexus
  await ready(); await click(act('nav', 'colls')); await click(act('nxcOpen')); await pic('add-from-nexus-link'); await click(act('nxcSample')); await click(act('nxcCheck')); await w(2500); await pic('add-from-nexus-check');
  ok((await text()).includes('Add it as') && (await text()).includes('New profile'), 'Add from Nexus offers a new profile');
  await click(act('nxcGo')); await w(1800); await pic('add-from-nexus-running'); await pg.waitForFunction(() => S.profiles.some(p => p.name === 'Wasteland reborn'), null, { timeout: 60000 }); ok(true, 'the collection is added as a new profile'); await w(300); await pic('add-from-nexus-done');
  // delete a version names what goes and what stays
  await ready(); await click(act('nav', 'vers')); const vid2 = await ev(() => P().versions.find(v => v.id !== P().cur).id); await click(act('vexp', vid2)); await click(act('vDelete', vid2)); await pic('version-delete-confirm'); ok((await text()).includes('Frees'), 'deleting a version says what it frees'); await pg.keyboard.press('Escape');
  // System: Update all
  await ready(); await click(act('nav', 'system')); await waitText('Checked', 6000); await click(act('updateAll')); await w(1500); await pic('system-update-all');

  console.log('console errors:', errors.length); errors.forEach(e => console.log('  ', e));
  console.log('failed checks:', fails.length);
  await b.close(); process.exit(errors.length || fails.length ? 1 : 0);
})().catch(e => { console.error(e); console.log('errors so far', errors); process.exit(2); });
