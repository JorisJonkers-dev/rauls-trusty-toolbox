/* SPDX-License-Identifier: GPL-3.0-only */
/* sorting lives on the column header row; the filter bar never sorts; no text glyphs stand in for icons */
const { chromium } = require('playwright'); const path = require('path');
const fails = []; const ok = (c, m) => { if (!c) { fails.push(m); console.log('FAIL', m); } else console.log('ok', m); };
(async () => {
  const b = await chromium.launch(), errs = [];
  { const pg = await b.newPage({ viewport: { width: 1280, height: 900 } }); pg.on('pageerror', e => errs.push(e.message));
    await pg.goto('file://' + path.resolve(__dirname, '../components.html')); await pg.waitForTimeout(500);
    ok(await pg.evaluate(() => document.querySelectorAll('[data-shead] [aria-sort]').length > 0), 'the gallery has sortable header rows with aria-sort');
    const before = await pg.evaluate(() => [...document.querySelectorAll('[data-shead="gal-l"] ~ .rows .nm')].map(e => e.textContent.trim()).slice(0, 5));
    const btn = pg.locator('[data-shead="gal-l"] [data-act=fbSort]').first(); await btn.scrollIntoViewIfNeeded();
    await btn.click(); await pg.waitForTimeout(200);
    const s1 = await pg.evaluate(() => document.querySelector('[data-shead="gal-l"] [aria-sort]:not([aria-sort=none])').getAttribute('aria-sort'));
    const after = await pg.evaluate(() => [...document.querySelectorAll('[data-shead="gal-l"] ~ .rows .nm')].map(e => e.textContent.trim()).slice(0, 5));
    await pg.locator('[data-shead="gal-l"] [data-act=fbSort]').first().click(); await pg.waitForTimeout(200);
    const s2 = await pg.evaluate(() => document.querySelector('[data-shead="gal-l"] [aria-sort]:not([aria-sort=none])').getAttribute('aria-sort'));
    ok(s1 === 'descending' && s2 === 'ascending', 'a click on the sorted column toggles the direction (' + s1 + ', ' + s2 + ')');
    ok(before.join() !== after.join(), 'sorting reorders the rows (' + before[0] + ' -> ' + after[0] + ')');
    ok(await pg.evaluate(() => [...document.querySelectorAll('.fbar')].every(f => !/Sort/i.test(f.textContent) && !f.querySelector('[data-hsel$=":_sort"]'))), 'no Sort control in any filter bar');
    ok(await pg.evaluate(() => !/[▾↕▴▼▲]/.test(document.body.innerText)), 'no text glyphs (down triangle, up-down arrow) in the rendered UI');
    await pg.close(); }
  { const pg = await b.newPage({ viewport: { width: 1280, height: 900 } }); pg.on('pageerror', e => errs.push(e.message));
    await pg.goto('file://' + path.resolve(__dirname, '../index.html')); await pg.waitForTimeout(400);
    await pg.evaluate(async () => { S.wiz = { ...S.wiz, step: 7, game: { path: FOLDERS.fnv[0][1], ok: true }, store: { path: FOLDERS.store[1][1], free: 142 }, engine: true, fo3: { path: FOLDERS.fo3[0][1], ok: true } }; A.wizFinish(); await new Promise(r => setTimeout(r, 300)); });
    for (const page of ['vers', 'bench']) {
      await pg.evaluate(p => A.nav(p), page); await pg.waitForTimeout(300);
      const first = () => pg.evaluate(() => { const r = document.querySelector('[data-shead] ~ .vlist .mrow .nm, [data-shead] ~ .rows .mrow .nm, .btab .mrow .nm'); return r ? r.textContent : ''; });
      const hasHead = await pg.evaluate(() => !!document.querySelector('[data-shead] [data-act=fbSort]'));
      ok(hasHead, page + ': the table has a header row with sortable columns');
      if (!hasHead) continue;
      const a = await first();
      const cols = pg.locator('[data-shead] [data-act=fbSort]'); const n = await cols.count();
      let changed = false; for (let i = 0; i < n && !changed; i++) { await cols.nth(i).click(); await pg.waitForTimeout(150); await pg.locator('[data-shead] [data-act=fbSort]').nth(i).click(); await pg.waitForTimeout(150); if ((await first()) !== a) changed = true; }
      ok(changed, page + ': clicking a column header reorders the rows');
      ok(await pg.evaluate(() => [...document.querySelectorAll('.fbar')].every(f => !/Sort/i.test(f.textContent))), page + ': no Sort control in the filter bar');
    }
    ok(await pg.evaluate(() => !/[▾↕▴▼▲]/.test(document.body.innerText)), 'app: no text glyphs for dropdown or sort');
    await pg.close(); }
  console.log('errors', errs); await b.close(); process.exit(errs.length || fails.length ? 1 : 0);
})();
