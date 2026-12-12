// SPDX-License-Identifier: GPL-3.0-only
// usage: node test/discard.js — one change of every kind on Beautiful, then Discard all: the profile is back at its version,
// the changes dialog and the bar show nothing, and each line's own undo takes back just that line. Writes shots/discard/
const { chromium } = require('playwright');
const path = require('path'); const fs = require('fs');
const OUT = path.resolve(__dirname, '../shots/discard'); fs.mkdirSync(OUT, { recursive: true });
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
  await pg.goto('file://' + path.resolve(__dirname, '../index.html')); await pg.evaluate(() => localStorage.clear()); await pg.reload();
  await pg.evaluate(() => { S.wiz = { ...S.wiz, step: 7, game: { path: FOLDERS.fnv[0][1], ok: true }, store: { path: FOLDERS.store[1][1], free: 142 }, engine: true, fo3: { path: FOLDERS.fo3[0][1], ok: true }, ttw: 'added', prof: 'beaut', far: 'built', q: 'high' }; A.wizFinish(); S.profiles.forEach(p => p.groups.forEach(g => { g.open = true; })); U.toasts = []; U.page = 'mods'; render(); });
  await pg.waitForTimeout(200);
  const kinds = () => ev(() => vchanges(P()).groups.map(g => g.kind));
  const lines = () => ev(() => vchanges(P()).groups.flatMap(g => g.lines.map(l => `${g.kind}|${l.name}`)));
  ok((await kinds()).length === 0, 'the profile starts with no changes');

  // one change of every kind, each made the way the app makes it
  const ids = await ev(() => { const g = n => P().groups.find(x => x.name === n); return { textures: g('Textures').id, light: g('Light and sky').id, ug: 'ug' }; });
  await ev(() => { CAT['tst-mod'] = { name: 'Test mod', ver: '1.0', kind: 'assets', size: 1, plugins: [], what: 'test' }; });
  await ev(() => A.modToggle('wfo'));                                   // enabled or disabled
  await ev(() => A.modToggle('nmc'));                                   // enabled or disabled, a second one
  await ev(a => A.modMove(a), 'nsk:1');                                 // load order
  await ev(a => change('New group', p => p.groups.push({ id: 'tg1', name: 'Test group', open: true })), null); // group added
  await ev(a => change('Rename', p => { p.groups.find(g => g.id === a).name = 'Looks'; }), ids.textures);      // group renamed
  await ev(a => A.doDeleteGroup(a), ids.light);                         // group deleted
  await ev(a => A.grpMove(a), `${ids.textures}:1`);                     // group order
  await ev(() => change('Added', p => p.mods.push({ id: 'tst-mod', on: true, g: P().groups[0].id, at: Date.now(), opts: [] })));  // mod added
  await ev(() => A.doRemoveMod('nvac'));                                // mod removed (its archive stays)
  await ev(() => change('Moved', p => { p.mods.find(m => m.id === 'nmc').g = 'ug'; }));  // group membership
  await ev(() => change('Plugin toggled', p => { p.plugins[0].on = !p.plugins[0].on; }));                       // plugin enabled or disabled
  await ev(() => change('Plugin moved', p => { const [x] = p.plugins.splice(1, 1); p.plugins.splice(0, 0, x); }));  // plugin order
  await ev(() => A.farQ('performance'));                                // LOD quality
  await ev(() => change('LOD', p => { p.far.fine = { ...farEff(p.far), dist: (farEff(p.far).dist % 5) + 1 }; }));  // LOD fine setting
  await ev(() => change('TTW', p => { p.ttwParts = { ...(p.ttwParts || {}), pitt: false }; }));  // TTW part
  await ev(() => change('TTW on', p => { p.ttwOn = !p.ttwOn; }));       // TTW
  const k = await kinds();
  for (const want of ['Mods installed', 'Mods removed', 'Enabled or disabled', 'Load order', 'Groups', 'Plugins', 'LOD settings', 'Tale of Two Wastelands'])
    ok(k.includes(want), `the change made shows as "${want}"`);
  ok(await ev(() => !!P().pending), 'the profile is marked as changed');
  await shot('every-kind');
  await ev(() => A.vChanges()); await pg.waitForTimeout(200); await shot('changes-dialog');
  ok((await text()).includes('Discard all'), 'the dialog offers Discard all');

  // one line's own undo takes back just that line
  const before = (await lines()).length;
  await ev(() => A.vlineUndo('add:tst-mod'));
  ok(!(await ev(() => P().mods.some(m => m.id === 'tst-mod'))), 'the undo of "Mods installed" takes that mod out');
  ok((await lines()).length === before - 1 && !(await ev(() => vchanges(P()).groups.some(g => g.kind === 'Mods installed'))), 'and only that line goes');
  await ev(() => A.vlineUndo('add:tst-mod')).catch(() => {});
  await ev(() => change('Added', p => p.mods.push({ id: 'tst-mod', on: true, g: P().groups[0].id, at: Date.now(), opts: [] })));

  // Discard all
  await ev(() => { U.dlgFresh = true; render(); });
  await click('.dlg ' + act('vDiscard'));
  await pg.waitForTimeout(200);
  const left = await lines();
  ok(left.length === 0, `Discard all leaves no changes (${JSON.stringify(left)})`);
  ok(await ev(() => vchanges(P()).groups.length === 0 && !P().pending), 'the profile has no pending changes');
  ok(!(await text()).includes('Unsaved changes'), 'the changes bar is gone');
  ok(!(await ev(() => !!U.dlg)), 'the dialog is closed');
  ok(await ev(() => P().mods.some(m => m.id === 'nvac') && !P().mods.some(m => m.id === 'tst-mod') && P().groups.some(g => g.name === 'Light and sky') && !P().groups.some(g => g.name === 'Test group')), 'the removed mod is back, the added one and the test group are gone, and the deleted group is back');
  await shot('after-discard');
  console.log('console errors:', errors.length, errors, 'failed checks:', fails.length);
  await b.close(); process.exit(errors.length || fails.length ? 1 : 0);
})().catch(e => { console.error(e); process.exit(2); });
