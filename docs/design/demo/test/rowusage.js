// SPDX-License-Identifier: GPL-3.0-only
// usage: node test/rowusage.js — ONE list row (.mrow from row()) across the app: no other row class is rendered, the gallery shows one example per page
const { chromium } = require('playwright'); const path = require('path'); const fs = require('fs');
const fails = []; const ok = (c, m) => { console.log(c ? 'ok  ' : 'FAIL', m); if (!c) fails.push(m); };
const OLD = '.crow, .lrow, .plrow, .pl-row, .btr, .drow, .hrow, .hrow2, .loc, .mrow.coll';
(async () => {
  const b = await chromium.launch(); const errs = [];
  { const pg = await b.newPage({ viewport: { width: 1366, height: 900 } }); pg.on('pageerror', e => errs.push(e.message));
    await pg.goto('file://' + path.resolve(__dirname, '../index.html')); await pg.evaluate(() => localStorage.clear()); await pg.reload();
    await pg.evaluate(() => { S.wiz = { ...S.wiz, step: 7, game: { path: FOLDERS.fnv[0][1], ok: true }, store: { path: FOLDERS.store[1][1], free: 142 }, engine: true, fo3: { path: FOLDERS.fo3[0][1], ok: true } }; A.wizFinish(); S.g.ttwInstalled = true; P().groups.forEach(g => g.open = true); });
    let rowsSeen = 0;
    for (const page of ['home', 'mods', 'colls', 'vers', 'bench', 'stab', 'load', 'system', 'doctor', 'settings']) {
      await pg.evaluate(p => nav(p), page); await pg.waitForTimeout(350);
      const r = await pg.evaluate(old => ({ old: document.querySelectorAll(old).length, rows: document.querySelectorAll('.mscroll .mrow').length, bad: [...document.querySelectorAll('.mscroll .mrow')].filter(m => !m.querySelector(':scope > .r.rc')).length }), OLD);
      ok(r.old === 0, `${page}: no old row class is rendered (${r.old})`);
      ok(r.bad === 0 || page === 'settings' || page === 'game', `${page}: every .mrow is the one row grid (${r.bad} not)`);
      rowsSeen += r.rows;
    }
    ok(rowsSeen > 40, `rows render on the pages (${rowsSeen})`);
    await pg.evaluate(() => { nav('colls'); A.mlOpen('beautiful'); A.mlTab('dl'); render(); }); await pg.waitForTimeout(300);
    ok(await pg.evaluate(old => !document.querySelector(old) && document.querySelectorAll('.mrow[data-key]').length > 3, OLD), 'a collection: its mods are the same row');
    await pg.evaluate(() => A.dlManual()); await pg.waitForTimeout(300);
    ok(await pg.evaluate(old => !document.querySelector(old) && document.querySelectorAll('.mdwlist .mrow').length > 3, OLD), 'the manual download wizard list is the same row');
    await pg.close(); }
  { const pg = await b.newPage({ viewport: { width: 1280, height: 900 } }); pg.on('pageerror', e => errs.push(e.message));
    await pg.goto('file://' + path.resolve(__dirname, '../components.html') + '#row-usages'); await pg.waitForTimeout(1500);
    const g = await pg.evaluate(() => [...document.querySelectorAll('#row-usages .gvar')].map(v => ({ l: v.dataset.variant, rows: v.querySelectorAll('.mrow').length, old: v.querySelectorAll('.crow, .lrow, .pl-row, .btr, .drow, .hrow, .loc').length, err: v.querySelectorAll('.gerr').length })));
    const pages = await pg.evaluate(() => [...new Set(ROW_USAGES.map(u => u.page))]);
    ok(g.length === await pg.evaluate(() => ROW_USAGES.length) && g.length >= 17, `row-usages: one variant per page and variant (${g.length})`);
    ok(g.every(v => v.rows > 0 && !v.old && !v.err), `every example renders the real row (${g.filter(v => !v.rows || v.old || v.err).map(v => v.l)})`);
    for (const n of ['Installed', 'Load order', 'Collections', 'Collection', 'Versions', 'Benchmarks', 'Stability tests', 'System', 'Doctor', 'Home', 'Manual download wizard']) ok(pages.includes(n), `row-usages covers ${n}`);
    ok(await pg.evaluate(() => !document.querySelector('#row-grids, #lists-row-grids, #proposed-one-list')), 'the old "row grids" and "Proposed: one list" sections are gone');
    await pg.close(); }
  { const pg = await b.newPage({ viewport: { width: 1280, height: 900 } }); pg.on('pageerror', e => errs.push(e.message));
    await pg.goto('file://' + path.resolve(__dirname, '../approve.html')); await pg.evaluate(() => localStorage.clear()); await pg.reload(); await pg.waitForTimeout(2500);
    const a = await pg.evaluate(() => { const s = document.getElementById('list-rows'); return { on: [...s.querySelectorAll('.apopt.on')].map(o => o.dataset.opt).join(''), n: s.querySelectorAll('.apcfg').length, rows: s.querySelectorAll('.apcfg .mrow').length, usages: ROW_USAGES.length }; });
    ok(a.on === 'A' && a.n === a.usages && a.rows >= a.usages, `approval page: list-rows is approved A with every usage (${JSON.stringify(a)})`);
    ok(await pg.evaluate(() => { const s = document.getElementById('page-mods'); return !!s && s.querySelectorAll('.apopt').length === 1 && !!s.querySelector('.apopt.on'); }), 'approval page: page-mods is approved A, one option');
    await pg.close(); }
  const css = fs.readFileSync(path.resolve(__dirname, '../src/style.css'), 'utf8');
  ok(!/\.(crow|lrow|plrow|pl-row|btr|hrow2?|drow)\b/.test(css), 'the old row builders have no CSS left');
  ok(!errs.length, `no console errors (${errs.slice(0, 3).join(' | ')})`);
  await b.close(); process.exit(fails.length ? 1 : 0);
})();
