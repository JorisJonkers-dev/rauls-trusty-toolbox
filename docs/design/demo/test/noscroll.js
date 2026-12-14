// SPDX-License-Identifier: GPL-3.0-only
// usage: node test/noscroll.js — at 1280x860 no page scrolls without need: a scroller that fits its content shows no scrollbar, and none has a scroll range under 8px (a spurious scroll)
const { chromium } = require('playwright'); const path = require('path');
const fails = []; const ok = (c, m) => { console.log(c ? 'ok  ' : 'FAIL', m); if (!c) fails.push(m); };
const STEPS = [['home', 'nav("home")'], ['bench', 'nav("bench")'], ['stab', 'nav("stab")'], ['game', 'nav("game")'], ['mods', 'S.g.ttwInstalled = true; P().groups.forEach(g => { g.open = true; }); nav("mods")'], ['colls', 'UM.open = null; nav("colls")'], ['catalog', 'A.mlCatalog()'], ['coll', 'U.dlg = null; A.mlOpen("beautiful")'], ['coll-dl', 'A.mlTab("dl")'], ['coll-ch', 'A.mlTab("ch")'], ['vers', 'nav("vers")'], ['load', 'nav("load")'], ['far', 'nav("far")'], ['far-s', 'A.ptab("far:s")'], ['system', 'nav("system")'], ['sys-f', 'A.ptab("system:f")'], ['doctor', 'S.g.docRun = Date.now(); nav("doctor")'], ['settings', 'nav("settings")'], ['pics', 'nav("pics")'], ['install', 'U.dlg = null; A.install()'], ['profile-menu', 'U.dlg = null; A.profMenu("top")']];
(async () => {
  const b = await chromium.launch(); const pg = await b.newPage({ viewport: { width: 1280, height: 860 } }); const errs = []; pg.on('pageerror', e => errs.push(e.message));
  await pg.goto('file://' + path.resolve(__dirname, '../index.html')); await pg.evaluate(() => localStorage.clear()); await pg.reload();
  await pg.evaluate(() => { S.wiz = { ...S.wiz, step: 7, game: { path: FOLDERS.fnv[0][1], ok: true }, store: { path: FOLDERS.store[1][1], free: 142 }, engine: true, fo3: { path: FOLDERS.fo3[0][1], ok: true } }; A.wizFinish(); });
  for (const [name, js] of STEPS) {
    if (/^(catalog|install|profile-menu)$/.test(name)) continue;
    await pg.evaluate(js); await pg.waitForTimeout(350);
    const bad = await pg.evaluate(() => {
      const out = [], nm = e => (e.className || e.tagName).toString().split(' ')[0];
      for (const e of document.querySelectorAll('*')) {
        const c = getComputedStyle(e); if (!/(auto|scroll)/.test(c.overflowY) || !e.offsetParent || e.clientHeight < 40) continue;
        const range = e.scrollHeight - e.clientHeight;
        if (range > 0 && range < 8) out.push(`${nm(e)} scrolls ${range}px (spurious)`);
        if (range <= 1 && c.overflowY === 'scroll') out.push(`${nm(e)} shows a scrollbar although it fits`);
      }
      return [...new Set(out)].slice(0, 6);
    });
    ok(!bad.length, `${name}: no needless scrollbar ${bad.join(' | ')}`);
    /* no scrolling far past the end: at the bottom, the last content sits within 32px of the viewport's bottom (or of a floating action bar) */
    const tail = await pg.evaluate(() => {
      const m = document.querySelector('.mscroll'); if (!m || m.scrollHeight - m.clientHeight < 2) return null;
      m.scrollTop = m.scrollHeight; const mr = m.getBoundingClientRect(), ab = document.querySelector('.abar');
      const lim = ab && ab.offsetParent && ab.getBoundingClientRect().top > mr.top ? Math.min(mr.bottom, ab.getBoundingClientRect().top) : mr.bottom;
      /* the content's end: a box that paints (background, border, shadow) counts whole; any other element only to its content edge, so empty padding never counts */
      let low = mr.top; for (const e of m.querySelectorAll('*')) { const r = e.getBoundingClientRect(), c = getComputedStyle(e); if (!r.height || !r.width || c.visibility === 'hidden' || e.closest('.abar')) continue; const paints = (c.backgroundColor !== 'rgba(0, 0, 0, 0)' && c.backgroundColor !== 'transparent') || parseFloat(c.borderBottomWidth) > 0 || c.boxShadow !== 'none'; low = Math.max(low, paints ? r.bottom : r.bottom - parseFloat(c.paddingBottom || 0)); }
      return Math.round(lim - low);
    });
    if (tail !== null) ok(tail <= 32, `${name}: scrolls no further than its last content (${tail}px left under it)`);
  }
  console.log('errors', errs); await b.close(); process.exit(errs.length || fails.length ? 1 : 0);
})();
