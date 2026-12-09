// SPDX-License-Identifier: GPL-3.0-only
// usage: node test/text.js — no page shows "${", "null" or "undefined" in its text, in a finished setup and in a fresh one
const { chromium } = require('playwright');
const path = require('path');
const fails = []; const ok = (c, m) => { console.log(c ? 'ok  ' : 'FAIL', m); if (!c) fails.push(m); };
(async () => {
  const b = await chromium.launch(); const pg = await b.newPage({ viewport: { width: 1280, height: 860 } });
  const errs = []; pg.on('pageerror', e => errs.push(e.message));
  await pg.goto('file://' + path.resolve(__dirname, '../index.html')); await pg.evaluate(() => localStorage.clear()); await pg.reload();
  const bad = t => (t.match(/\$\{|\bnull\b|\bundefined\b|\bNaN\b|\[object/g) || []).join(',');
  const pages = ['home', 'bench', 'stab', 'game', 'mods', 'colls', 'vers', 'load', 'far', 'pics', 'system', 'doctor', 'settings'];
  for (const fresh of [true, false]) {
    if (!fresh) await pg.evaluate(() => { S.wiz = { ...S.wiz, step: 7, game: { path: FOLDERS.fnv[0][1], ok: true }, store: { path: FOLDERS.store[1][1], free: 142 }, engine: true, fo3: { path: FOLDERS.fo3[0][1], ok: true } }; A.wizFinish(); U.toasts = []; });
    for (const p of pages) {
      await pg.evaluate(k => { try { nav(k); } catch (e) {} }, p); await pg.waitForTimeout(250);
      const t = await pg.locator('#app').innerText(); const h = await pg.evaluate(() => document.querySelector('#app').innerHTML.replace(/<[^>]*>/g, ' ')); const w = bad(t) || bad(h);
      ok(!w, `${fresh ? 'fresh' : 'set up'} ${p}: no leaked placeholder ${w}`);
    }
  }
  console.log('errors', errs); await b.close(); process.exit(errs.length || fails.length ? 1 : 0);
})();
