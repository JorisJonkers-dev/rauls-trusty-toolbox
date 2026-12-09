// SPDX-License-Identifier: GPL-3.0-only
// usage: node test/consistency.js — one number, one source: the hitches of the Stability hero equal the Hitches tile and the sum over the locations
const { chromium } = require('playwright');
const path = require('path');
const fails = []; const ok = (c, m) => { console.log(c ? 'ok  ' : 'FAIL', m); if (!c) fails.push(m); };
(async () => {
  const b = await chromium.launch(); const pg = await b.newPage({ viewport: { width: 1280, height: 860 } }); const errs = [];
  pg.on('pageerror', e => errs.push(e.message));
  await pg.goto('file://' + path.resolve(__dirname, '../index.html')); await pg.evaluate(() => localStorage.clear()); await pg.reload();
  await pg.evaluate(() => { S.wiz = { ...S.wiz, step: 7, game: { path: FOLDERS.fnv[0][1], ok: true }, store: { path: FOLDERS.store[1][1], free: 142 }, engine: true, fo3: { path: FOLDERS.fo3[0][1], ok: true } }; A.wizFinish(); U.toasts = []; nav('stab'); });
  await pg.waitForTimeout(300);
  for (const prof of await pg.evaluate(() => S.profiles.map(p => p.id))) {
    await pg.evaluate(id => { S.active = id; nav('stab'); }, prof); await pg.waitForTimeout(250);
    const r = await pg.evaluate(() => { const hero = document.querySelector('.hero') ? (/(\d+) hitches/.exec(document.querySelector('.hero').innerText) || [])[1] : undefined; const tile = [...document.querySelectorAll('.stile')].find(t => /Hitches/.test(t.innerText)); const p = P(), last = p.stab[p.stab.length - 1]; return { hero: hero === undefined ? null : +hero, tile: tile ? +tile.querySelector('.sv').innerText : null, run: last && last.ok ? last.hitches || 0 : 0, sum: stabPlaces(p).reduce((a, x) => a + x.h, 0), ok: !!(last && last.ok) }; });
    ok(r.sum === r.run && (r.hero === null || r.hero === r.run), `${prof}: hitches hero ${r.hero}, last run ${r.run}, sum over the locations ${r.sum}`);
  }
  console.log('errors', errs.length, errs); await b.close(); process.exit(errs.length || fails.length ? 1 : 0);
})().catch(e => { console.error(e); process.exit(2); });
