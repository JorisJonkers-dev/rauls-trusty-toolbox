// SPDX-License-Identifier: GPL-3.0-only
// usage: node test/overflow.js — at 1100 and 1280, on every page and tab: no control clips its own content (scrollWidth > clientWidth) and no child sticks out past its panel's right edge
const { chromium } = require('playwright'); const path = require('path');
const fails = []; const ok = (c, m) => { console.log(c ? 'ok  ' : 'FAIL', m); if (!c) fails.push(m); };
const STEPS = [['home', 'nav("home")'], ['bench', 'nav("bench")'], ['stab', 'nav("stab")'], ['game', 'nav("game")'], ['mods', 'S.g.ttwInstalled = true; P().groups.forEach(g => { g.open = true; }); nav("mods")'], ['colls', 'UM.open = null; nav("colls")'], ['catalog', 'A.mlCatalog()'], ['coll', 'U.dlg = null; A.mlOpen("beautiful")'], ['coll-dl', 'A.mlTab("dl")'], ['coll-ch', 'A.mlTab("ch")'], ['vers', 'nav("vers")'], ['load', 'nav("load")'], ['far', 'nav("far")'], ['far-s', 'A.ptab("far:s")'], ['system', 'nav("system")'], ['sys-f', 'A.ptab("system:f")'], ['doctor', 'S.g.docRun = Date.now(); nav("doctor")'], ['settings', 'nav("settings")'], ['pics', 'nav("pics")'], ['install', 'U.dlg = null; A.install()'], ['profile-menu', 'U.dlg = null; A.profMenu("top")']];
(async () => {
  const b = await chromium.launch(); const errs = [];
  for (const W of [1100, 1280]) {
    const pg = await b.newPage({ viewport: { width: W, height: 900 } }); pg.on('pageerror', e => errs.push(e.message));
    await pg.goto('file://' + path.resolve(__dirname, '../index.html')); await pg.evaluate(() => localStorage.clear()); await pg.reload();
    await pg.evaluate(() => { S.wiz = { ...S.wiz, step: 7, game: { path: FOLDERS.fnv[0][1], ok: true }, store: { path: FOLDERS.store[1][1], free: 142 }, engine: true, fo3: { path: FOLDERS.fo3[0][1], ok: true } }; A.wizFinish(); });
    for (const [name, js] of STEPS) {
      await pg.evaluate(js); await pg.waitForTimeout(300);
      const bad = await pg.evaluate(() => {
        const out = [], vis = e => e.offsetParent && getComputedStyle(e).visibility !== 'hidden' && e.getBoundingClientRect().width > 0;
        const nm = e => (e.className && e.className.baseVal === undefined ? e.className : '').toString().split(' ')[0] || e.tagName.toLowerCase();
        for (const e of document.querySelectorAll('.btn, .tchip, .srchbtn, .pchip, .chipf, .segc button, .hsel, .chm, .chf, .utabs button')) {
          if (!vis(e)) continue;
          if (e.scrollWidth > e.clientWidth + 1 && getComputedStyle(e).overflow !== 'visible' || (!e.matches('.chm, .chf') && e.scrollWidth > e.clientWidth + 1)) out.push(`clipped .${nm(e)} "${e.textContent.trim().slice(0, 24)}"`);
        }
        for (const p of document.querySelectorAll('.chm, .chf, .chh, .sech, .lrow, .mrow, .panel, .card')) {
          if (!vis(p)) continue; const pr = p.getBoundingClientRect();
          for (const c of p.querySelectorAll('*')) { if (!vis(c) || c.closest('svg') || c.matches('.sr, .tip')) continue; const r = c.getBoundingClientRect(); if (r.right > pr.right + 1 && !c.closest('[style*="overflow"], .mscroll, .tbl')) { out.push(`.${nm(c)} past .${nm(p)} right edge by ${Math.round(r.right - pr.right)}`); break; } }
        }
        return [...new Set(out)].slice(0, 6);
      });
      ok(!bad.length, `${W} ${name}: nothing overflows ${bad.join(' | ')}`);
      /* open dropdown menus: item text never wraps and every item sits inside its menu */
      const keys = await pg.evaluate(() => [...document.querySelectorAll('.hsel[data-hsel]')].map(e => e.dataset.hsel).slice(0, 4));
      for (const k of keys) {
        await pg.evaluate(k => { A.hselOpen(k); }, k); await pg.waitForTimeout(120);
        const mb = await pg.evaluate(() => { const l = document.querySelector('.hlist'); if (!l) return []; const lr = l.getBoundingClientRect(), out = []; for (const li of l.querySelectorAll('li')) { if (getComputedStyle(li).display === 'none') continue; const r = li.getBoundingClientRect(); if (r.height > 36) out.push('wraps: ' + li.textContent.trim().slice(0, 30)); if (r.right > lr.right + 1 || r.left < lr.left - 1) out.push('outside: ' + li.textContent.trim().slice(0, 30)); } if (lr.width > 362) out.push('menu wider than 360: ' + Math.round(lr.width)); const tr = l.parentElement.getBoundingClientRect(); if (lr.width < tr.width - 1) out.push('menu narrower than its trigger'); return out; });
        ok(!mb.length, `${W} ${name}: open menu ${k} fits ${mb.join(' | ')}`);
        await pg.evaluate(() => { U.hsel = null; render(); });
      }
      if (name === 'catalog' || name === 'install' || name === 'profile-menu') await pg.evaluate(() => { U.dlg = null; U.menu = null; render(); });
    }
    await pg.close();
  }
  console.log('errors', errs); await b.close(); process.exit(errs.length || fails.length ? 1 : 0);
})();
