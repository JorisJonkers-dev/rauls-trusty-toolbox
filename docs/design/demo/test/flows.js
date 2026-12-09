// SPDX-License-Identifier: GPL-3.0-only
// usage: node test/flows.js — the structure of the redesigned demo: sidebar groups and pages, no tabs, no "planned" text,
// the old words gone, profile and Play only in the top bar, Game settings (global, Save changes, INI files), the setup Mods step,
// the changes bar, Add from Nexus and enabling a collection's mods. Behaviour only; no pictures.
const { chromium } = require('playwright');
const path = require('path');
const fails = [], errs = []; const ok = (c, m) => { console.log(c ? 'ok  ' : 'FAIL', m); if (!c) fails.push(m); };
const FILE = 'file://' + path.resolve(__dirname, '../index.html');
(async () => {
  const b = await chromium.launch(); const pg = await b.newPage({ viewport: { width: 1366, height: 768 } });
  pg.on('pageerror', e => errs.push('pageerror: ' + e.message)); pg.on('console', m => { if (m.type() === 'error' || m.type() === 'warning') errs.push(m.text()); });
  const ev = (f, a) => pg.evaluate(f, a); const w = (n = 200) => pg.waitForTimeout(n);
  const act = (a, arg) => `[data-act="${a}"]${arg !== undefined ? `[data-arg="${arg}"]` : ''}`;
  const click = async s => { await pg.locator(s).first().click(); await w(150); };
  const text = () => pg.locator('#app').innerText();
  const until = async (f, a, ms = 8000) => { try { await pg.waitForFunction(f, a, { timeout: ms }); return true; } catch { return false; } };
  const fresh = async () => { await pg.goto(FILE); await pg.evaluate(() => localStorage.clear()); await pg.reload(); await w(200); };
  const started = async prof => { await fresh(); await ev(prof => { S.wiz = { ...S.wiz, step: 7, game: { path: FOLDERS.fnv[0][1], ok: true }, store: { path: FOLDERS.store[1][1], free: 142 }, engine: true, fo3: { path: FOLDERS.fo3[0][1], ok: true }, ttw: 'added', prof, far: 'built', q: 'high' }; A.wizFinish(); U.toasts = []; render(); }, prof); await w(300); };

  // ---------- sidebar: three groups, the pages in order
  await started('beaut');
  const side = await ev(() => [...document.querySelectorAll('.side .navh, .side .nav')].map(e => e.querySelector('span') ? e.querySelector('span').textContent : e.textContent.trim()));
  const want = ['PLAY', 'Home', 'Benchmarks', 'Stability tests', 'Game settings', 'MODS', 'Installed', 'Collections', 'Versions', 'Load order', 'LOD', 'Side by side', 'SYSTEM', 'System', 'Doctor', 'Settings'];
  ok(JSON.stringify(side) === JSON.stringify(want), `sidebar groups and pages: ${JSON.stringify(side)}`);
  // every page: no tabs, one profile switcher and one Play (the top bar), no planned text, none of the old words
  const OLD = [/\bplanned\b/i, /masterlist/i, /far view/i, /\bswitched (on|off)\b/i, /\bMod lists?\b/, /\bmods? (is|are) (on|off)\b/i];
  for (const page of ['home', 'bench', 'stab', 'game', 'mods', 'colls', 'vers', 'load', 'far', 'pics', 'system', 'doctor', 'settings']) {
    await ev(p => A.nav(p), page); await w(page === 'system' ? 2600 : 300);
    const o = await ev(() => ({ tabs: document.querySelectorAll('[role="tab"][data-act="tab"], [data-act="tab"]').length, prof: document.querySelectorAll('[data-act="profMenu"]').length, play: document.querySelectorAll('[data-act="play"]').length, top: !!document.querySelector('.tbar, .top [data-act="profMenu"], [data-act="profMenu"][data-arg="top"]'), t: document.querySelector('#app').innerText }));
    const bad = OLD.filter(r => r.test(o.t)).map(String);
    ok(!o.tabs && o.prof === 1 && o.play === 1 && !bad.length, `${page}: no tabs, one profile switcher, one Play, no old words ${JSON.stringify([o.tabs, o.prof, o.play, bad])}`);
  }
  ok(await ev(() => document.querySelector('[data-act="profMenu"]').closest('.top, header, .tb, #app > div') !== null && document.querySelector('[data-act="profMenu"]').dataset.arg === 'top'), 'the profile switcher is the top bar one');
  // page titles
  for (const [p, t] of [['mods', 'Installed'], ['colls', 'Collections'], ['vers', 'Versions of'], ['bench', 'Benchmarks'], ['stab', 'Stability tests'], ['pics', 'Side by side'], ['game', 'Game settings']]) { await ev(p => A.nav(p), p); await w(250); ok((await text()).includes(t), `page ${p} is titled ${t}`); }

  // ---------- wording: enabled and disabled, requires, LOOT rules
  await ev(() => A.nav('mods')); await w(250); let t = await text(); ok(/\d+ of \d+ enabled/.test(t) && t.includes('Enabled') && t.includes('Disabled'), 'Installed counts enabled and disabled mods');
  await ev(() => A.nav('system')); await w(2600); ok(/LOOT sorting rules/i.test(await text()), 'System says LOOT sorting rules');
  await ev(() => A.nav('colls')); await w(250); ok((await text()).includes('Requires TTW'), 'Collections says Requires TTW');

  // ---------- Installed groups: engine, generated LOD and TTW look like groups
  await ev(() => A.nav('mods')); await w(300); t = await text();
  ok(t.includes('BUILT INTO THE ENGINE') || /built into the engine/i.test(t), 'Installed has the group Built into the engine'); ok(/generated lod/i.test(t) && /tale of two wastelands/i.test(t), 'Installed has the groups Generated LOD and Tale of Two Wastelands');

  // ---------- the changes bar and the View changes dialog
  await ev(() => { P().groups.forEach(g => { g.open = true; }); render(); }); await w(400);
  const mid = await ev(() => P().mods.find(m => m.on).id); await click(act('modToggle', mid));
  ok(await until(() => document.querySelector('.abar') && document.querySelector('.abar').innerText.includes('You have unsaved changes')), 'a change shows the changes bar');
  ok(!(await ev(() => !!document.querySelector('.toast'))) , 'a visible change makes no toast');
  await click(act('vChanges')); ok(await until(() => !!document.querySelector('.dlg')), 'View changes opens'); const d = await pg.locator('.dlg').innerText();
  ok(/Discard all/.test(d) && /Create new version…/.test(d) && /Save to /.test(d) && /disabled|enabled/.test(d) && d.includes(' → '), 'the dialog has sections with before → after and Discard all, Create new version…, Save to');
  await pg.keyboard.press('Escape'); await until(() => !document.querySelector('.dlg'));

  // ---------- Game settings: global, Save changes, INI files
  await started('beaut'); await click(act('nav', 'game'));
  t = await text(); ok(t.includes('Options') && t.includes('INI files') && t.includes('Display') && t.includes('Window mode') && t.includes('Borderless'), 'Game settings has Options, INI files, Display and the window modes');
  await click(act('gsOpen', 'win')); await click(act('gfxSeg', 'win:Windowed')); await w(200);
  ok((await text()).includes('Unsaved settings') && (await text()).includes('Save changes') && (await text()).includes('Discard'), 'a change shows the Unsaved settings bar');
  await click(act('gsDiscard')); await w(200); ok(!(await text()).includes('Unsaved settings'), 'Discard removes the bar');
  await click(act('gfxSeg', 'win:Windowed')); const pend0 = await ev(() => JSON.stringify(P().pending)); await click(act('gsSave')); await w(250);
  ok(await ev(p => JSON.stringify(P().pending) === p, pend0), 'saving game settings adds no change to the version bar');
  await click(act('profMenu', 'top')); await click('.menu [data-act="profSwitch"][data-arg="hard"]'); await w(300); await click(act('nav', 'game')); await w(250);
  ok(await ev(() => S.g.gs.win === 'Windowed'), 'Game settings are global: the same under another profile');
  await click(act('gsTab', 'ini')); t = await text(); ok(t.includes('Fallout.ini') && t.includes('FalloutPrefs.ini') && t.includes('Game files') && t.includes('Mod files'), 'INI files split into game files and mod files');
  await click(act('gsTab', 'ui')); await click(act('gsOpen', 'shadow')); await click(act('gsHand', 'shadow')); await w(200); ok((await text()).includes('Open in INI'), 'Edit in the INI file instead gives Open in INI');
  await click(act('gsLine', 'shadow')); await w(250); ok(await ev(() => U.gtab === 'ini'), 'Open in INI jumps to the line'); await click(act('gsDiscard'));

  // ---------- the setup Mods step and Skip for now
  await fresh();
  const next = async () => { await click(act('wizNext')); };
  await next(); await until(() => document.querySelector('#app').innerText.includes('Found')); await next(); await next(); await click(act('wizEngine')); await until(() => document.querySelector('#app').innerText.includes('Installed'), null, 10000); await next(); await click(act('wizTtw', 'skip')); await next();
  ok(await ev(() => document.querySelectorAll('.pcard').length === 5), 'the profile step has five cards (three examples, Empty, an import)');
  await click(act('wizProf', 'beaut')); await next(); await w(300);
  t = await text(); ok(t.includes('step 6 of 8') && /Mods/.test(t) && t.includes('requires Tale of Two Wastelands'), 'a Beautiful profile adds a Mods step (step 6 of 8)');
  await click(act('wizModsLater')); await w(300); ok((await text()).includes('LOD'), 'Skip for now skips the install and goes on to LOD');
  await next(); await click(act('wizFinish')); await w(500);
  ok(await ev(() => !!S.g.modsLater), 'finishing with the mods left marks the setup as still to finish'); ok((await text()).includes('Mods'), 'Home lists the Mods check');

  // ---------- Add from Nexus and enabling a collection's mods
  await started('empty'); await click(act('nav', 'colls')); t = await text(); ok(t.includes('Add from Nexus…') && t.includes('Import from Nexus…'), 'Collections offers Add from Nexus and Import from Nexus');
  await click(act('nxcOpen')); await click(act('nxcSample')); await click(act('nxcCheck')); ok(await until(() => document.querySelector('.dlg').innerText.includes('Add it as')), 'Add from Nexus checks the link and offers to add it');
  t = await pg.locator('.dlg').innerText(); ok(t.includes('New profile') && /Add to /.test(t), 'a collection can go into a new profile or the current one');
  await click(act('nxcGo')); ok(await until(() => S.profiles.some(p => p.name === 'Wasteland reborn'), null, 60000), 'the collection becomes a new profile, downloaded, installed, sorted, with LOD');
  await started('empty'); await ev(() => { U.page = 'colls'; UM.open = 'beautiful'; render(); }); await w(300);
  const id = await ev(() => { const L = mlBeautiful(), c = mlCounts(L, P()); return L.mods.find(m => c.st.get(m.id) === 'present' && mlProfMod(P(), m)).id; });
  await click(act('mlModToggle', id)); await w(200); ok(await ev(() => P().mods.some(m => m.on)), 'a present mod of a collection is enabled for this profile from its list');
  await click(act('mlAllOn')); await w(400); ok(await ev(() => P().mods.filter(m => m.on).length > 5), 'Enable all enables every present mod');

  // ---------- running jobs: a spinner on the sidebar item and a floating snackbar on every page
  await started('empty'); await click(act('nav', 'home'));
  await ev(() => { A.benchGo(""); });
  ok(await until(() => !!document.querySelector('.toast.job')), 'a running benchmark shows a snackbar on Home');
  ok(await ev(() => !!document.querySelector('.nav[data-arg="bench"] .jspin')), 'the Benchmarks sidebar item shows a spinner');
  ok(!(await ev(() => !!document.querySelector('.nav[data-arg="stab"] .jspin'))), 'other sidebar items show none');
  t = await pg.locator('.toast.job').innerText(); ok(/Benchmark/.test(t) && /%/.test(t) && t.includes('Cancel') && t.includes('Go to'), 'the snackbar shows the job, its progress, Cancel and Go to');
  await click(act('nav', 'mods')); ok(await ev(() => !!document.querySelector('.toast.job')), 'the snackbar stays on another page');
  await click('.toast.job [data-act="nav"]'); ok(await ev(() => U.page === 'bench'), 'Go to opens the page of the job');
  ok(!(await ev(() => !!document.querySelector('.toast.job'))), 'the job\'s own page shows no snackbar: it has the progress and Cancel');
  await click(act('nav', 'mods')); await click('.toast.job [data-act="jobCancel"]'); await w(200);
  ok(!(await ev(() => !!document.querySelector('.toast.job') || !!document.querySelector('.jspin'))), 'Cancel ends the job, the snackbar and the spinner');

  console.log('errors', errs.length, errs, 'failed', fails.length); await b.close(); process.exit(errs.length || fails.length ? 1 : 0);
})().catch(e => { console.error(e); process.exit(2); });
