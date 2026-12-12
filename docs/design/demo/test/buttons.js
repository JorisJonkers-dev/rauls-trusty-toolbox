// SPDX-License-Identifier: GPL-3.0-only
// usage: node test/buttons.js — one button system: radius 8 (6 inside a segmented control), height 28 or 32, side padding >= 10, gap >= 8 between neighbours
const { chromium } = require('playwright'); const path = require('path');
const fails = []; const ok = (c, m) => { console.log(c ? 'ok  ' : 'FAIL', m); if (!c) fails.push(m); };
const STEPS = [['home', 'nav("home")'], ['bench', 'nav("bench")'], ['stab', 'nav("stab")'], ['game', 'nav("game")'], ['mods', 'S.g.ttwInstalled = true; P().groups.forEach(g => { g.open = true; }); nav("mods")'], ['colls', 'UM.open = null; nav("colls")'], ['catalog', 'A.mlCatalog()'], ['coll', 'U.dlg = null; A.mlOpen("beautiful")'], ['coll-dl', 'A.mlTab("dl")'], ['coll-ch', 'A.mlTab("ch")'], ['vers', 'nav("vers")'], ['load', 'nav("load")'], ['far', 'nav("far")'], ['far-s', 'A.ptab("far:s")'], ['system', 'nav("system")'], ['sys-f', 'A.ptab("system:f")'], ['doctor', 'S.g.docRun = Date.now(); nav("doctor")'], ['settings', 'nav("settings")'], ['pics', 'nav("pics")'], ['install', 'U.dlg = null; A.install()'], ['profile-menu', 'U.dlg = null; A.profMenu("top")']];
(async () => {
  const b = await chromium.launch(); const pg = await b.newPage({ viewport: { width: 1366, height: 900 } });
  const errs = []; pg.on('pageerror', e => errs.push(e.message));
  await pg.goto('file://' + path.resolve(__dirname, '../index.html')); await pg.evaluate(() => localStorage.clear()); await pg.reload();
  await pg.evaluate(() => { S.wiz = { ...S.wiz, step: 7, game: { path: FOLDERS.fnv[0][1], ok: true }, store: { path: FOLDERS.store[1][1], free: 142 }, engine: true, fo3: { path: FOLDERS.fo3[0][1], ok: true } }; A.wizFinish(); });
  for (const [name, js] of STEPS) {
    await pg.evaluate(js); await pg.waitForTimeout(350);
    const bad = await pg.evaluate(() => {
      const out = [], sel = '.btn, .tchip, .srchbtn, .pchip, .chipf, .segc button, .hsel';
      const vis = e => !e.closest('.fbar') && e.offsetParent && getComputedStyle(e).visibility !== 'hidden' && e.getBoundingClientRect().width > 0;
      const els = [...document.querySelectorAll(sel)].filter(vis);
      for (const e of els) {
        const c = getComputedStyle(e), r = e.getBoundingClientRect(), seg = !!e.closest('.segc'), split = !!e.closest('.pacts.split'), icon = e.matches('.icon') || (!e.textContent.trim() && e.querySelector('svg'));
        const label = (e.className + ' ' + (e.getAttribute('data-act') || '')).trim().slice(0, 40);
        const rad = [c.borderTopLeftRadius, c.borderTopRightRadius, c.borderBottomLeftRadius, c.borderBottomRightRadius].map(parseFloat);
        const allowed = seg ? [6] : [8];
        if (!split && !rad.every(x => allowed.includes(x))) out.push(`radius ${rad} on ${label}`);
        if (!(Math.abs(r.height - 28) < 0.6 || Math.abs(r.height - 32) < 0.6)) out.push(`height ${Math.round(r.height)} on ${label}`);
        if (!icon && parseFloat(c.paddingLeft) < 9.5 && !e.matches('.hsel')) out.push(`padding ${c.paddingLeft} on ${label}`);
      }
      /* neighbours: two buttons side by side keep at least 8px apart (split and segmented controls touch on purpose) */
      for (const e of els) { const n = e.nextElementSibling; if (!n || !n.matches(sel) || !vis(n) || e.closest('.segc, .pacts.split')) continue; const a = e.getBoundingClientRect(), z = n.getBoundingClientRect(); if (Math.abs(a.top - z.top) < 10 && z.left - a.right < 7.5) out.push(`gap ${Math.round(z.left - a.right)} between ${e.className.slice(0, 20)} and ${n.className.slice(0, 20)} in .${e.parentElement.className.split(' ')[0]}`); }
      return [...new Set(out)].slice(0, 6);
    });
    ok(!bad.length, `${name}: buttons follow the system ${bad.join(' | ')}`);
    if (name === 'catalog' || name === 'install' || name === 'profile-menu') await pg.evaluate(() => { U.dlg = null; U.menu = null; render(); });
  }
  console.log('errors', errs); await b.close(); process.exit(errs.length || fails.length ? 1 : 0);
})();
