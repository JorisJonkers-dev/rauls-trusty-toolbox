// SPDX-License-Identifier: GPL-3.0-only
// usage: node test/dragdrop.js — a mod dragged over an empty group snaps into the placeholder (no insertion line); dropping on a folded group's header appends
const { chromium } = require('playwright'); const path = require('path');
const fails = []; const ok = (c, m) => { console.log(c ? 'ok  ' : 'FAIL', m); if (!c) fails.push(m); };
(async () => {
  const b = await chromium.launch(); const pg = await b.newPage({ viewport: { width: 1366, height: 1000 } });
  const errs = []; pg.on('pageerror', e => errs.push(e.message));
  await pg.goto('file://' + path.resolve(__dirname, '../index.html')); await pg.evaluate(() => localStorage.clear()); await pg.reload();
  await pg.evaluate(() => { S.wiz = { ...S.wiz, step: 7, game: { path: FOLDERS.fnv[0][1], ok: true }, store: { path: FOLDERS.store[1][1], free: 142 }, engine: true, fo3: { path: FOLDERS.fo3[0][1], ok: true } }; A.wizFinish(); const p = P(); p.groups.forEach(g => { g.open = true; }); p.groups.splice(1, 0, { id: 'gx', name: 'Empty one', open: true }); nav('mods'); });
  await pg.waitForTimeout(500);
  const mod = await pg.evaluate(() => P().mods.find(m => m.g !== 'gx').id);
  const grip = pg.locator(`.mrow[data-mod="${mod}"] .grip`); await grip.scrollIntoViewIfNeeded();
  const gb = await grip.boundingBox();
  await pg.mouse.move(gb.x + 6, gb.y + 6); await pg.mouse.down(); await pg.mouse.move(gb.x + 20, gb.y + 20, { steps: 3 });
  const slot = pg.locator('[data-dslot="gx"]'); await slot.scrollIntoViewIfNeeded(); const sb = await slot.boundingBox();
  await pg.mouse.move(sb.x + sb.width / 2, sb.y + sb.height / 2, { steps: 8 }); await pg.waitForTimeout(250);
  const mid = await pg.evaluate(() => { const s = document.querySelector('[data-dslot="gx"]'); const r = s.getBoundingClientRect(); const row = document.querySelector('.mrow[data-mod]').getBoundingClientRect(); return { dt: s.classList.contains('dt'), lines: document.querySelectorAll('.dropline').length, w: Math.round(r.width), h: Math.round(r.height), rowh: Math.round(row.height) }; });
  ok(mid.dt, 'the empty placeholder gets the drop-target class');
  ok(mid.lines === 0, `no insertion line is shown (${mid.lines})`);
  ok(mid.h >= 40 && mid.w > 600, `the slot is a full-width row slot (${mid.w}x${mid.h}, mod row ${mid.rowh})`);
  await pg.screenshot({ path: path.resolve(__dirname, '../shots/dragdrop-mid.png') }).catch(() => {});
  await pg.mouse.up(); await pg.waitForTimeout(300);
  ok(await pg.evaluate(m => P().mods.find(x => x.id === m).g === 'gx', mod), 'dropped: the mod is in that group');
  ok(await pg.evaluate(() => P().mods.filter(m => m.g === 'gx')[0] && modsInOrder(P()).filter(m => m.g === 'gx')[0].id) === mod, 'it is the first row of the group');
  // folded group: drop on the header appends
  const mod2 = await pg.evaluate(() => P().mods.find(m => m.g !== 'gx').id);
  await pg.evaluate(() => { P().groups.find(g => g.id === 'gx').open = false; render(); }); await pg.waitForTimeout(300);
  const g2 = pg.locator(`.mrow[data-mod="${mod2}"] .grip`); await g2.scrollIntoViewIfNeeded(); const b2 = await g2.boundingBox();
  await pg.mouse.move(b2.x + 6, b2.y + 6); await pg.mouse.down(); await pg.mouse.move(b2.x + 20, b2.y + 20, { steps: 3 });
  const hd = pg.locator('[data-groupcard="gx"] .sech'); await hd.scrollIntoViewIfNeeded(); const hb = await hd.boundingBox();
  await pg.mouse.move(hb.x + hb.width / 2, hb.y + hb.height / 2, { steps: 8 }); await pg.waitForTimeout(250);
  ok(await pg.evaluate(() => document.querySelector('[data-groupcard="gx"] .sech').classList.contains('dt')) && await pg.evaluate(() => !document.querySelectorAll('.dropline').length), 'a folded group highlights its header, no insertion line');
  await pg.mouse.up(); await pg.waitForTimeout(300);
  const order = await pg.evaluate(() => modsInOrder(P()).filter(m => m.g === 'gx').map(m => m.id));
  ok(order.length === 2 && order[1] === mod2, 'dropping on the folded header appends to the group');
  console.log('errors', errs); await b.close(); process.exit(errs.length || fails.length ? 1 : 0);
})();
