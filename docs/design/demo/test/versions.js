// SPDX-License-Identifier: GPL-3.0-only
// usage: node test/versions.js — the Versions page, the changes bar and its View changes dialog, Create new version, revert, pick a later version,
// benchmark points, delete a version or a mod, System wording; writes shots/versions/
const { chromium } = require('playwright');
const path = require('path'); const fs = require('fs');
const OUT = path.resolve(__dirname, '../shots/versions'); fs.mkdirSync(OUT, { recursive: true });
const errors = [], fails = []; let n = 0;
const ok = (c, m) => { console.log(c ? 'ok  ' : 'FAIL', m); if (!c) fails.push(m); };
(async () => {
  const b = await chromium.launch(); const pg = await b.newPage({ viewport: { width: 1366, height: 768 } });
  pg.on('console', m => { if (m.type() === 'error' || m.type() === 'warning') errors.push(m.text()); }); pg.on('pageerror', e => errors.push(e.message));
  const shot = async name => { await pg.waitForTimeout(250); await pg.screenshot({ path: `${OUT}/${String(++n).padStart(2, '0')}-${name}.png` }); };
  const act = (a, arg) => `[data-act="${a}"]${arg !== undefined ? `[data-arg="${arg}"]` : ''}`;
  const click = async s => { await pg.locator(s).first().click(); await pg.waitForTimeout(150); };
  const text = () => pg.locator('#app').innerText();
  const ev = (f, a) => pg.evaluate(f, a);
  const age = () => ev(() => { U.toasts = []; render(); });
  /* the page holds the whole Beautiful collection, so a redraw takes a moment: wait for the state, never for a fixed time */
  const until = async (f, a) => { try { await pg.waitForFunction(f, a, { timeout: 6000 }); return true; } catch { return false; } };
  await pg.goto('file://' + path.resolve(__dirname, '../index.html')); await pg.evaluate(() => localStorage.clear()); await pg.reload();
  await pg.evaluate(() => { S.wiz = { ...S.wiz, step: 7, game: { path: FOLDERS.fnv[0][1], ok: true }, store: { path: FOLDERS.store[1][1], free: 142 }, engine: true, fo3: { path: FOLDERS.fo3[0][1], ok: true }, ttw: 'added', prof: 'beaut', far: 'built', q: 'high' }; A.wizFinish(); S.profiles.forEach(p => p.groups.forEach(g => { g.open = true; })); U.toasts = []; render(); });
  // the Versions page
  await click(act('nav', 'vers')); await shot('versions-start');
  let t = await text(); ok(t.includes('Beautiful') && t.includes('Current') && t.includes('First version') && t.includes('Restore') && t.includes('Compare'), 'Versions page (profile in the sidebar) marks the current version, lists the first one and offers Restore and Compare');
  ok(!(await ev(() => !!document.querySelector('[data-act="tab"]'))), 'no tabs anywhere: Versions is a page of its own');
  // nothing is a version until the player saves
  await click(act('nav', 'mods')); await click(act('modToggle', 'wfo')); await age();
  ok(await ev(() => P().versions.length) === 2, 'a change made no version');
  t = await text(); ok(t.includes('You have unsaved changes') && t.includes('View changes'), 'the changes bar says so and offers View changes');
  await shot('changes-bar');
  // the View changes dialog
  await click(act('vChanges')); ok(await until(() => !!document.querySelector('.dlg')), 'View changes opens a dialog'); await shot('changes-dialog');
  t = await pg.locator('.dlg').innerText(); ok(t.includes('Changes to Beautiful') && /enabled or disabled/i.test(t) && t.includes('enabled → disabled'), 'the dialog shows before and after, in sections');
  ok(/Discard all/.test(t) && /Create new version/.test(t) && /Save to /.test(t), 'the dialog offers Discard all, Create new version and Save to the current version');
  await click(act('vcFold', 'Enabled or disabled')); ok(!(await pg.locator('.dlg').innerText()).includes('enabled → disabled'), 'a section folds'); await click(act('vcFold', 'Enabled or disabled'));
  await pg.keyboard.press('Escape'); ok(await until(() => !document.querySelector('.dlg')), 'Escape closes the dialog and keeps the changes'); ok(await ev(() => !!P().pending), 'the changes are still there after Escape');
  await click(act('vChanges')); await click(act('vlineUndo', 'mod:wfo')); ok(await until(() => !P().pending), 'undoing the only line of the dialog clears the changes');
  if (await ev(() => !!U.dlg)) await pg.keyboard.press('Escape');
  // Discard all
  await click(act('modToggle', 'wfo')); await click(act('vChanges')); await click(act('vDiscard')); ok(await until(() => !U.dlg && !P().pending && P().mods.find(m => m.id === 'wfo').on), 'Discard all puts the mods back');
  // Create new version
  await click(act('modToggle', 'wfo')); await age(); await click(act('vChanges')); await click(act('vCreateStart'));
  ok(await until(() => document.activeElement && document.activeElement.id === 'vcIn'), 'the name field has the focus'); await pg.keyboard.type('Flora on'); await shot('version-save-dialog'); await pg.keyboard.press('Enter');
  ok(await until(() => !U.dlg && P().versions.length === 3 && !P().pending), 'Create new version makes one and the bar goes');
  await click(act('nav', 'vers')); await shot('versions-after-changes');
  t = await text(); ok(t.includes('Flora on'), 'the version has the name given'); ok(t.includes('Wasteland Flora Overhaul enabled'), 'summary says enabled, not on');
  ok(!/\bswitched (on|off)\b/i.test(t), 'no "switched on/off" wording');
  // Save to the current version keeps the count
  await click(act('nav', 'mods')); await click(act('modToggle', 'fco')); await age(); await click(act('vChanges')); await click(act('vSaveCur'));
  ok(await until(() => !U.dlg && !P().pending), 'Save to the current version closes the bar'); ok(await ev(() => P().versions.length) === 3, 'Save to the current version keeps the number of versions');
  // Home offers to go back
  await click(act('nav', 'home')); await shot('home-rec-card-revert'); ok((await text()).includes('Revert to last stable version'), 'Home offers the last stable version');
  await click(act('play')); await pg.waitForFunction(() => document.querySelector('#app').innerText.includes('Before you play'), null, { timeout: 8000 }); await shot('play-checks-revert');
  await click(act('playCancel'));
  // benchmark on the new version, then the points of the graph
  await click(act('nav', 'bench')); await shot('bench-page');
  await click(act('benchGo', '')); await pg.waitForFunction(() => document.querySelector('#app').innerText.includes('Benchmark done'), null, { timeout: 12000 });
  await age(); await shot('bench-graph-labels');
  const cnt = await pg.locator('.chart [data-act="ptMenu"]').count(); ok(cnt >= 5, `the graph has a point per run (${cnt})`);
  await pg.locator('.chart [data-act="ptMenu"]').nth(1).click(); await shot('bench-point-menu');
  t = await pg.locator('.menu').innerText(); ok(/profile/i.test(t) && /version/i.test(t) && t.includes('fps') && t.includes('Inspect this version') && t.includes('Revert to this version'), 'a point names its profile and version and offers to inspect or revert');
  await click('.menu [data-act="ptInspect"]'); ok(await until(() => U.page === 'vers' && !!U.vexp), 'Inspect this version opens it on the Versions page'); await shot('point-inspect');
  await click(act('nav', 'bench')); await pg.locator('.chart [data-act="ptMenu"]').nth(1).click(); await click('.menu [data-act="vRevert"]'); await shot('revert-confirm'); await click('[data-k="dlgok"]');
  ok(await until(() => !U.dlg && P().cur === P().versions.slice().sort((a, c) => a.t - c.t)[0].id), 'Revert makes the earlier version current');
  await click(act('nav', 'vers')); await shot('versions-after-revert'); ok((await text()).includes('Use this version'), 'later versions are offered');
  await click(act('nav', 'far')); await shot('lod-after-revert'); ok((await text()).includes('Out of date') && (await text()).includes('Mods changed since the last build'), 'after a revert to the first version the LOD is out of date: its mods changed since the last build');
  await click(act('nav', 'vers'));
  await click('[data-act="vRevert"]'); await shot('pick-later-confirm'); await click('[data-k="dlgok"]'); await until(() => !U.dlg); await shot('versions-picked-later');
  // delete a version
  await click(act('nav', 'vers')); const vid = await ev(() => P().versions.find(v => v.id !== P().cur).id); await click(act('pmenu', 'vm:' + vid)); await click('.menu [data-act="vDelete"]'); await shot('delete-version');
  t = await pg.locator('.dlg').innerText(); ok(t.includes('Delete version') && t.includes('Frees'), 'deleting a version says what it frees'); await click('[data-k="dlgok"]'); ok(await until(id => !P().versions.some(v => v.id === id), vid), 'the version is deleted');
  // revert to last stable from the Home card
  await ev(() => { const p = P(); p.stable = [{ sig: sig(p), t: Date.now() }]; commit(); });
  await click(act('nav', 'vers')); await shot('versions-reverted-stable');
  ok((await text()).match(/Current/), 'a current version is marked');
  // LOD settings belong to versions: a change offers to save
  await click(act('nav', 'far')); await ev(() => A.nav('farset')); await pg.waitForTimeout(150); await click('[data-act="fine"][data-arg="tex:512"]'); await click(act('nav', 'far')); await age();
  ok((await text()).includes('You have unsaved changes'), 'a LOD settings change offers to save'); const nv = await ev(() => P().versions.length);
  await click(act('vChanges')); t = await pg.locator('.dlg').innerText(); ok(/LOD settings/i.test(t) && /\d+ → \d+|→/.test(t), 'View changes lists the LOD setting with its values'); await click(act('vSaveCur'));
  ok(await until(() => !U.dlg && !P().pending), 'Save to the current version closes the bar'); ok(await ev(() => P().versions.length) === nv, 'saving keeps the version count');
  // deleting a mod names the profiles and their versions
  await click(act('nav', 'mods')); await ev(() => A.modRemove('wfo')); await until(() => !!U.dlg); await shot('delete-mod');
  ok((await text()).includes('The mod will be removed from the following profiles'), 'delete names the profiles'); await pg.keyboard.press('Escape');
  // system wording
  await click(act('nav', 'system')); await pg.waitForFunction(() => document.querySelector('#app').innerText.includes('Update all'), null, { timeout: 6000 }); await shot('system-wording');
  t = await text(); ok(t.includes('0.5.0 → 0.6.0') && t.includes('Update all') && t.includes('0.24.0 → 0.25.0') && !t.includes('updates with the app'), 'System says what each part updates to');
  console.log('console errors:', errors.length, errors, 'failed checks:', fails.length);
  await b.close(); process.exit(errors.length || fails.length ? 1 : 0);
})().catch(e => { console.error(e); process.exit(2); });
