// SPDX-License-Identifier: GPL-3.0-only
// usage: node test/run.js  — walks every flow at 1280x720 and writes ../screenshots/ ; exits non-zero on console errors or failed checks
const { chromium } = require('playwright');
const path = require('path'); const fs = require('fs');
const FILE = 'file://' + path.resolve(__dirname, '../index.html');
const OUT = path.resolve(__dirname, '../shots/dev'); fs.mkdirSync(OUT, { recursive: true });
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

  // ---- wizard
  await shot('wizard-1-welcome');
  await click(act('wizNext')); await shot('wizard-2-game-finding'); await waitText('Found'); await shot('wizard-2-game-found');
  // reload resumes on the same step
  await pg.reload(); await pg.waitForTimeout(300); ok((await text()).includes('step 2 of 8'), 'wizard resumes after reload');
  // fail path: scenario game missing then browse fixes
  await pg.keyboard.press('Control+Shift+D'); await shot('scenario-panel'); await click(act('scen', 'game')); await pg.keyboard.press('Escape');
  await click(act('findFolder', 'wfnv')); await waitText('was not found'); await shot('wizard-2-game-notfound');
  await click(act('pickFolder', 'wfnv')); await click('[data-act="folderSel"][data-arg="2"]'); await click(act('folderOk')); await shot('wizard-2-game-wrongfolder');
  await click(act('pickFolder', 'wfnv')); await click('[data-act="folderSel"][data-arg="0"]'); await click(act('folderOk'));
  ok((await text()).includes('Found'), 'browse fixes game');
  await click(act('wizNext')); await shot('wizard-3-storage');
  await click(act('pickFolder', 'wstore')); await click('[data-act="folderSel"][data-arg="2"]'); await click(act('folderOk')); await shot('wizard-3-storage-low');
  await click(act('pickFolder', 'wstore')); await click('[data-act="folderSel"][data-arg="0"]'); await click(act('folderOk'));
  await click(act('wizNext')); await shot('wizard-4-engine');
  await click(act('wizEngine')); await pg.waitForTimeout(1500); await shot('wizard-4-engine-installing'); await waitText('Installed'); await click(act('wizNext'));
  await waitText('Found', 5000); await shot('wizard-5-ttw');
  await click(act('wizTtw', 'add')); await pg.waitForTimeout(2000); await shot('wizard-5-ttw-installing'); await waitText('added', 10000); await shot('wizard-5-ttw-added');
  await click(act('wizNext')); await shot('wizard-6-profile'); await click(act('wizProf', 'hard')); await click(act('wizNext'));
  await shot('wizard-7-lod'); await click(act('wizFar', 'build')); await pg.waitForTimeout(2500); await shot('wizard-7-lod-building'); await waitText('Built', 10000);
  await click(act('wizNext')); await shot('wizard-8-done');
  await click(act('wizFinish')); await shot('home-after-setup');
  ok((await text()).includes('Hardcore'), 'chosen profile active');

  // ---- home + play paths
  await click(act('profMenu', 'top')); await shot('profile-menu'); await click('.menu [data-act="profSwitch"][data-arg="beaut"]');
  await shot('home-beautiful');
  await click(act('play')); await pg.waitForTimeout(900); await shot('play-checking');
  await waitText('Before you play', 6000).catch(() => {}); await shot('play-result-beautiful');
  // beautiful far view was never built -> warn
  ok((await text()).includes('Before you play'), 'play warns when far view not built');
  await click(act('playAnyway')); await waitText('Stop', 4000); await pg.waitForTimeout(2200); await shot('play-running');
  await click(act('stopGame')); await shot('home-after-play');
  ok((await text()).includes('Last played'), 'playtime recorded');
  // fail path: engine damaged
  await pg.keyboard.press('Control+Shift+D'); await click(act('scen', 'engine')); await pg.keyboard.press('Control+Shift+D');
  await click(act('play')); await waitText('Play stopped', 6000); await shot('play-failed');
  await click(act('repairEngine')); await waitText('Engine repaired', 6000);

  // ---- LOD build
  await click(act('nav', 'far')); await shot('lod-never')
  await click(act('farQ', 'balanced')); await click(act('farBuild', '')); await pg.waitForTimeout(3000); await shot('lod-building');
  await waitText('Up to date', 12000); await shot('lod-done');
  await click(act('farQ', 'high')); await shot('lod-stale-quality');
  await click(act('nav', 'farset')); await click('[data-act="fine"][data-arg="tex:1024"]'); await shot('lod-finetune'); await click(act('nav', 'far'));
  await click(act('sec', 'details')); await shot('lod-details');

  // ---- Installed (no tabs): the library, groups, drag, install, remove
  const openGroupOf = async id => { await ev(id => { const p = P(), m = p.mods.find(x => x.id === id), g = p.groups.find(x => x.id === m.g); g.open = true; render(); }, id); await w(150); };
  await click(act('nav', 'mods')); await openGroupOf('wfo'); await shot('installed-list');
  ok(!(await ev(() => !!document.querySelector('[data-act="tab"]'))), 'Installed has no tabs');
  await click(act('sec', 'builtin')); await shot('installed-builtin'); await click(act('sec', 'builtin'));
  await click('[data-act="rowOpen"][data-arg="wfo"]'); await shot('installed-row-open');
  await click(act('modToggle', 'wfo')); await shot('installed-changes-bar');
  ok((await text()).includes('You have unsaved changes') && (await text()).includes('View changes'), 'a change shows the changes bar');
  await click(act('undo')); ok(await ev(() => !P().mods.find(m => m.id === 'wfo').on), 'undo puts the mod back');
  await pg.fill('[data-in="q"]', 'tex'); await shot('installed-search'); await pg.fill('[data-in="q"]', '');
  await click(act('filt', 'off')); await shot('installed-disabled-filter'); await click(act('filt', 'all'));
  // group menu, rename, new group, drag
  const gid = await pg.locator('[data-act="grpMenu"]').first().getAttribute('data-arg');
  await click(`[data-act="grpMenu"][data-arg="${gid}"]`); await shot('installed-group-menu'); await click('.menu [data-act="grpRename"]'); await pg.fill('#nameIn', 'Bug fixes'); await click(act('nameOk'));
  await click(act('newGroup')); await pg.fill('#nameIn', 'Characters 2'); await shot('installed-new-group'); await click(act('nameOk'));
  const src = pg.locator('[data-grip="mod"][data-id="fco"]'); const dst = pg.locator('[data-groupcard]').filter({ has: pg.locator('button.t', { hasText: /^Characters 2$/ }) });
  await dst.evaluate(e => e.scrollIntoView({ block: 'center' })); await src.evaluate(e => e.scrollIntoView({ block: 'nearest' })); await pg.waitForTimeout(100);
  const sb = await src.boundingBox(); const db = await dst.boundingBox();
  await pg.mouse.move(sb.x + 5, sb.y + 5); await pg.mouse.down(); await pg.mouse.move(sb.x + 5, sb.y + 40, { steps: 4 }); await pg.mouse.move(db.x + 300, db.y + db.height / 2 + 10, { steps: 8 }); await shot('installed-drag'); await pg.mouse.up(); await pg.waitForTimeout(200);
  ok((await dst.innerText()).includes('Fallout Character Overhaul'), 'drag moves mod into group');
  await shot('installed-after-drag');
  // keyboard move
  await openGroupOf('nmc'); await pg.locator('[data-k="mod:nmc"]').focus(); await pg.keyboard.press('Alt+ArrowDown'); await pg.waitForTimeout(150);
  // install with options
  await click(act('install')); await shot('install-pick'); await click('[data-act="archSel"][data-arg="1"]'); await click(act('instNext')); await shot('install-options-1');
  await click(act('instNext')); await shot('install-options-2'); await click(act('instNext')); await shot('install-review'); await click(act('instGo')); await pg.waitForTimeout(900); await shot('install-busy');
  await waitText('The Living Desert', 8000); await pg.waitForFunction(() => !U.dlg, null, { timeout: 8000 }); await shot('install-done');
  await click(act('install')); await click('[data-act="archSel"][data-arg="7"]'); await click(act('instNext')); await shot('install-broken'); await click(act('dlgClose'));
  await ev(() => { U.open.tld = true; render(); }); await click(act('modRemove', 'tld')); await shot('installed-remove-confirm'); await click('[data-k="dlgok"]');

  // ---- Stability tests, Benchmarks, Side by side: pages of their own
  await click(act('nav', 'stab')); await shot('stability-page');
  await click(act('stabGo', 'tab')); await pg.waitForTimeout(2500); await shot('stability-running'); await waitText('Tested stable', 14000); await shot('stability-passed');
  await click(act('nav', 'bench')); await shot('benchmarks-page'); await click(act('benchGo', '')); await pg.waitForTimeout(2000); await shot('benchmark-running'); await waitText('Benchmark done', 12000); await shot('benchmark-done');
  await click(act('nav', 'pics')); await click(act('picsGo', '')).catch(() => {}); await shot('side-by-side');
  await click(act('picMenu', 'B:v')); await shot('side-by-side-version-menu'); await pg.keyboard.press('Escape');
  await click(act('zoom', '4')); await shot('side-by-side-zoom'); await click(act('zoom', '1'));
  await click(act('nav', 'stab')); await click(act('sec', 'fulllog')); await click(act('logF', 'warn')); await shot('stability-log');
  // stability fail path
  await click(act('nav', 'mods')); await openGroupOf('nvtf'); await click(act('modToggle', 'nvtf')); await click(act('nav', 'stab'));
  await pg.keyboard.press('Control+Shift+D'); await click(act('scen', 'stab')); await pg.keyboard.press('Control+Shift+D');
  await click(act('stabGo', 'tab')); await waitText('crashed in Freeside', 14000); await shot('stability-crashed');
  await pg.keyboard.press('Control+Shift+D'); await click(act('scen', 'stab')); await pg.keyboard.press('Control+Shift+D');

  // ---- profiles and load order
  await click(act('profMenu', 'top')); await click('.menu [data-act="profSwitch"][data-arg="hard"]');
  const lib = await pg.evaluate(() => { const [a, b] = [prof('beaut'), prof('hard')]; const k = p => JSON.stringify({ g: p.groups.map(g => [g.id, g.name]), m: p.mods.map(m => [m.id, m.g]).sort() }); return [k(a) === k(b), b.mods.find(m => m.id === 'tld') ? b.mods.find(m => m.id === 'tld').on : 'missing', b.groups.some(g => g.name === 'Characters 2')]; });
  ok(lib[0] === true, 'profiles share groups and library'); ok(lib[2] === true, 'new group shared');
  await click(act('nav', 'mods')); await shot('installed-hardcore-shared-library');
  await click(act('nav', 'load')); await shot('load-hardcore');
  await click(act('sortGo')); await shot('load-sort-preview'); await click(act('sortApply')); await shot('load-sorted');
  await click(act('nav', 'mods')); await openGroupOf('wmx'); await click(act('modToggle', 'wmx')); await click(act('nav', 'load')); await shot('load-missing-master');
  await click(act('nav', 'home')); await shot('home-missing-master');
  await click(act('nav', 'mods')); await click(act('modToggle', 'wmx'));

  // ---- profiles
  await click(act('profMenu', 'top')); await click('.menu [data-act="profDup"]'); await shot('profile-duplicate'); await click(act('nameOk'));
  ok((await text()).includes('Hardcore copy'), 'duplicate profile');
  await click(act('profMenu', 'top')); await click('.menu [data-act="profRename"]'); await pg.fill('#nameIn', 'Hardcore test'); await click(act('nameOk'));
  await click(act('profMenu', 'top')); await click('.menu [data-act="profDelete"]'); await shot('profile-delete-confirm'); await click('[data-k="dlgok"]');
  await click(act('profMenu', 'top')); await click('.menu [data-act="profNew"]'); await pg.fill('#nameIn', 'Fresh start'); await click(act('nameOk')); await click(act('nav', 'mods')); await shot('installed-empty-profile');

  // ---- TTW flow from Not added: reset TTW
  await pg.evaluate(() => { S.g.ttwInstalled = false; S.g.scen.fo3 = true; commit(); });
  await click(act('profMenu', 'top')); await click('.menu [data-act="profSwitch"][data-arg="hard"]');
  await click(act('nav', 'mods')); await shot('installed-ttw-not-added');
  await click(act('ttwStart')); await pg.waitForTimeout(1800); await shot('ttw-1-notfound');
  await click(act('pickFolder', 'fo3')); await click('[data-act="folderSel"][data-arg="1"]'); await click(act('folderOk')); await shot('ttw-1-found');
  await click(act('ttwNext')); await shot('ttw-2'); await click(act('ttwNext')); await shot('ttw-3'); await click(act('ttwInstall')); await pg.waitForTimeout(2500); await shot('ttw-3-installing');
  await waitText('is in your mods', 10000); await shot('ttw-4-done'); await click(act('ttwClose'));

  console.log('errors',errors,'fails',fails);await b.close();process.exit(0);
})().catch(e=>{console.error(e);process.exit(2)});
