// SPDX-License-Identifier: GPL-3.0-only
// usage: node test/gallery.js — components.html draws every section from the real component functions without errors, at 1280 and 1100, and its live parts respond
const { chromium } = require('playwright'); const path = require('path');
const fails = []; const ok = (c, m) => { console.log(c ? 'ok  ' : 'FAIL', m); if (!c) fails.push(m); };
(async () => {
  const b = await chromium.launch(); const errs = [];
  for (const W of [1280, 1100]) {
    const pg = await b.newPage({ viewport: { width: W, height: 900 } }); pg.on('pageerror', e => errs.push(e.message));
    await pg.goto('file://' + path.resolve(__dirname, '../components.html')); await pg.waitForTimeout(500);
    const n = await pg.evaluate(() => ({ secs: document.querySelectorAll('.gsec').length, vars: document.querySelectorAll('.gvar').length, empty: [...document.querySelectorAll('.gvar .gv')].filter(e => !e.textContent.trim() && !e.querySelector('svg,input,.pb,.sbar,.sw')).length, over: [...document.querySelectorAll('.gvar')].filter(e => e.scrollWidth > e.clientWidth + 1).length }));
    ok(n.secs >= 8 && n.vars >= 50, `${W}: ${n.secs} sections, ${n.vars} variants`);
    ok(n.empty === 0, `${W}: no empty variant`);
    ok(n.over === 0, `${W}: no variant card overflows`);
    await pg.click('[data-variant="overflow menu (⋮), live"] [data-act=pmenu]'); await pg.waitForTimeout(250);
    ok(await pg.evaluate(() => !!document.querySelector('.menu')), `${W}: the live ⋮ menu opens`);
    await pg.close();
  }
  console.log('errors', errs); await b.close(); process.exit(errs.length || fails.length ? 1 : 0);
})();
