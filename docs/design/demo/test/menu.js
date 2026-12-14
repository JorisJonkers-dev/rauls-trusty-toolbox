/* SPDX-License-Identifier: GPL-3.0-only */
/* the overflow menu opens under its own button, in the gallery and on the real pages, and the button stays visible */
const { chromium } = require('playwright'); const path = require('path');
const fails = []; const ok = (c, m) => { if (!c) { fails.push(m); console.log('FAIL', m); } else console.log('ok', m); };
const near = (m, b) => { // top-left within 8px of the button's bottom-left or bottom-right, or flipped above it
  const below = Math.abs(m.top - (b.bottom + 6)) <= 8, above = Math.abs(m.bottom - (b.top - 6)) <= 8;
  const left = Math.abs(m.left - b.left) <= 8, right = Math.abs(m.right - b.right) <= 8;
  return (below || above) && (left || right);
};
const probe = async (pg, sel, nth) => {
  const btn = pg.locator(sel).nth(nth); await btn.scrollIntoViewIfNeeded(); await btn.click(); await pg.waitForTimeout(300);
  const r = await pg.evaluate(([sel, nth]) => {
    const q = document.querySelectorAll(sel)[nth], b = q.getBoundingClientRect(), cs = getComputedStyle(q);
    const menus = [...document.querySelectorAll('.menu')].filter(m => getComputedStyle(m).display !== 'none' && m.getBoundingClientRect().width > 0 && !m.closest('.gstatic') && !m.matches('.gal > .gstatic .menu')).map(m => { const x = m.getBoundingClientRect(); return { left: x.left, top: x.top, right: x.right, bottom: x.bottom }; });
    return { b: { left: b.left, top: b.top, right: b.right, bottom: b.bottom }, visible: b.width > 0 && cs.opacity !== '0' && cs.visibility !== 'hidden', menus };
  }, [sel, nth]);
  await pg.keyboard.press('Escape'); await pg.waitForTimeout(100);
  return r;
};
(async () => {
  const b = await chromium.launch(), errs = [];
  { const pg = await b.newPage({ viewport: { width: 1400, height: 900 } }); pg.on('pageerror', e => errs.push(e.message));
    await pg.goto('file://' + path.resolve(__dirname, '../components.html')); await pg.waitForTimeout(500);
    for (const [sel, n] of [['[data-act=modMenu]', 0], ['[data-act=grpMenu]', 0], ['[data-act=profMenu]', 0], ['[data-act=modMenu]', 3]]) {
      const r = await probe(pg, sel, n);
      ok(r.visible, 'gallery ' + sel + '#' + n + ': the trigger stays visible');
      ok(r.menus.some(m => near(m, r.b)), 'gallery ' + sel + '#' + n + ': a menu opens under the button (' + JSON.stringify(r.menus.slice(0, 2).map(m => [Math.round(m.left), Math.round(m.top)])) + ' vs ' + Math.round(r.b.left) + ',' + Math.round(r.b.bottom) + ')');
      ok(r.menus.filter(m => m.left < 4 && m.top < 4).length === 0, 'gallery ' + sel + '#' + n + ': no menu sits at the page corner');
    } await pg.close(); }
  { const pg = await b.newPage({ viewport: { width: 1400, height: 900 } }); pg.on('pageerror', e => errs.push(e.message));
    await pg.goto('file://' + path.resolve(__dirname, '../index.html')); await pg.waitForTimeout(400);
    await pg.evaluate(async () => { S.wiz = { ...S.wiz, step: 7, game: { path: FOLDERS.fnv[0][1], ok: true }, store: { path: FOLDERS.store[1][1], free: 142 }, engine: true, fo3: { path: FOLDERS.fo3[0][1], ok: true } }; A.wizFinish(); await new Promise(r => setTimeout(r, 300)); A.nav('mods'); await new Promise(r => setTimeout(r, 300)); });
    for (const [sel, n] of [['[data-act=modMenu]', 0], ['[data-act=grpMenu]', 0], ['[data-act=profMenu]', 0]]) {
      const r = await probe(pg, sel, n);
      ok(r.visible, 'app ' + sel + ': the trigger stays visible');
      ok(r.menus.some(m => near(m, r.b)), 'app ' + sel + ': the menu opens under (or flipped above) the button');
    }
    await pg.evaluate(() => { A.nav('load'); }); await pg.waitForTimeout(300);
    const pl = pg.locator('.mrow[data-plugin] [data-act=plugMenu], .mrow[data-plugin] [data-act=modMenu]'); 
    await pg.close(); }
  console.log('errors', errs); await b.close(); process.exit(errs.length || fails.length ? 1 : 0);
})();
