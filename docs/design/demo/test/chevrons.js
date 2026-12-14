// SPDX-License-Identifier: GPL-3.0-only
// usage: node test/chevrons.js — every header or row that shows a chevron really folds: a click flips aria-expanded
const { chromium } = require('playwright');
const path = require('path');
const fails = []; const ok = (c, m) => { console.log(c ? 'ok  ' : 'FAIL', m); if (!c) fails.push(m); };
(async () => {
  const b = await chromium.launch(); const pg = await b.newPage({ viewport: { width: 1366, height: 900 } });
  const errs = []; pg.on('pageerror', e => errs.push(e.message));
  await pg.goto('file://' + path.resolve(__dirname, '../index.html')); await pg.evaluate(() => localStorage.clear()); await pg.reload();
  await pg.evaluate(() => { S.wiz = { ...S.wiz, step: 7, game: { path: FOLDERS.fnv[0][1], ok: true }, store: { path: FOLDERS.store[1][1], free: 142 }, engine: true, fo3: { path: FOLDERS.fo3[0][1], ok: true } }; A.wizFinish(); U.toasts = []; S.g.ttwInstalled = true; });
  const steps = [['colls', 'UM.open = null; nav("colls")'], ['coll', 'A.mlOpen("beautiful"); A.mlTab("dl")'], ['mods', 'nav("mods")'], ['vers', 'nav("vers")'], ['bench', 'nav("bench")'], ['load', 'nav("load")'], ['far', 'nav("far")'], ['far-s', 'A.ptab("far:s")'], ['system', 'nav("system"); A.ptab("system:u")'], ['doctor', 'nav("doctor")'], ['settings', 'nav("settings")'], ['game', 'nav("game")']];
  for (const [name, js] of steps) {
    await pg.evaluate(js); await pg.waitForTimeout(400);
    const n = await pg.evaluate(() => document.querySelectorAll('.mscroll [aria-expanded]').length);
    const bad = [];
    for (let i = 0; i < n; i++) {
      const info = await pg.evaluate(i => { const e = document.querySelectorAll('.mscroll [aria-expanded]')[i]; if (!e) return null; const chev = e.querySelector('svg') && (e.querySelector('.fold,.chev') || e.matches('.fold,.chev')); const hasChev = !!(chev || e.closest('.sech,.eng,.addrow') && e.closest('.sech,.eng,.addrow').querySelector('.fold,.chev')); return { hasChev, before: e.getAttribute('aria-expanded'), label: (e.getAttribute('data-k') || e.innerText || '').trim().slice(0, 30) }; }, i);
      if (!info || !info.hasChev) continue;
      await pg.evaluate(i => document.querySelectorAll('.mscroll [aria-expanded]')[i].click(), i); await pg.waitForTimeout(250);
      const after = await pg.evaluate(i => { const e = document.querySelectorAll('.mscroll [aria-expanded]')[i]; return e ? e.getAttribute('aria-expanded') : 'gone'; }, i);
      if (after === info.before) bad.push(`${info.label} stays ${after}`);
      await pg.evaluate(js); await pg.waitForTimeout(300);
    }
    ok(!bad.length, `${name}: every chevron folds ${bad.join('; ')}`);
  }
  console.log('errors', errs); await b.close(); process.exit(errs.length || fails.length ? 1 : 0);
})();
