// SPDX-License-Identifier: GPL-3.0-only
// usage: node test/locrow.js — location rows: status icon in front (tooltip, no status text), path in mono with a pencil, one grid
const { chromium } = require('playwright'); const path = require('path');
const fails = []; const ok = (c, m) => { console.log(c ? 'ok  ' : 'FAIL', m); if (!c) fails.push(m); };
(async () => {
  const b = await chromium.launch(); const pg = await b.newPage({ viewport: { width: 1366, height: 900 } });
  const errs = []; pg.on('pageerror', e => errs.push(e.message));
  await pg.goto('file://' + path.resolve(__dirname, '../index.html')); await pg.evaluate(() => localStorage.clear()); await pg.reload();
  await pg.evaluate(() => { S.wiz = { ...S.wiz, step: 7, game: { path: FOLDERS.fnv[0][1], ok: true }, store: { path: FOLDERS.store[1][1], free: 142 }, engine: true, fo3: { path: FOLDERS.fo3[0][1], ok: true } }; A.wizFinish(); S.g.fo3Path = ''; });
  for (const [name, js] of [['settings', 'nav("settings")'], ['system folders', 'nav("system"); A.ptab("system:f")']]) {
    await pg.evaluate(js); await pg.waitForTimeout(500);
    const r = await pg.evaluate(() => { const rows = [...document.querySelectorAll('.mscroll .mrow[data-loc]')]; const x = s => [...new Set(rows.map(r => r.querySelector(s) && Math.round(r.querySelector(s).getBoundingClientRect().left)))]; return { n: rows.length, noIcon: rows.filter(r => { const i = r.querySelector('.lsi'); return !i || !i.getAttribute('title') || !i.querySelector('svg'); }).length, text: rows.some(r => /\b(Found|Installed|Not found|Not installed)\b/.test(r.querySelector('.nmc').innerText.replace(/Not installed/, '')) ), lsx: x('.lsi'), lmx: x('.nmc'), lax: x('.act'), pens: rows.filter(r => r.querySelector('.lpen, .lpl .btn')).length, mono: rows.every(r => !r.querySelector('button.lp') || getComputedStyle(r.querySelector('button.lp')).fontFamily.toLowerCase().includes('mono')), unset: rows.filter(r => r.querySelector('.lpl .muted')).map(r => !!r.querySelector('.lpl .btn')) }; });
    ok(r.n >= 3, `${name}: location rows render (${r.n})`);
    ok(r.noIcon === 0, `${name}: every row has a leading status icon with a tooltip`);
    ok(!r.text, `${name}: no status text in the rows`);
    ok(r.lsx.length === 1 && r.lmx.length === 1 && r.lax.length === 1, `${name}: icons, text and actions share one grid ${JSON.stringify([r.lsx, r.lmx, r.lax])}`);
    ok(r.pens >= 2 && r.mono, `${name}: pencil (or Choose…) present, paths in mono`);
  }
  await pg.evaluate('nav("settings")'); await pg.waitForTimeout(300);
  await pg.hover('.mscroll .mrow[data-loc]'); await pg.click('.mscroll .mrow[data-loc] .lpen'); await pg.waitForTimeout(300);
  ok(await pg.evaluate(() => !!U.dlg), 'the pencil opens the folder picker');
  console.log('errors', errs); await b.close(); process.exit(errs.length || fails.length ? 1 : 0);
})();
