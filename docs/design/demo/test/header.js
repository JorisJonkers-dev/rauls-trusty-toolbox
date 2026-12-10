// SPDX-License-Identifier: GPL-3.0-only
// usage: node test/header.js — the page header (title, primary action, ⋯) stays in view after the content scrolls, on the pages of the actions proposal
const { chromium } = require('playwright');
const path = require('path');
const fails = [], errs = []; const ok = (c, m) => { console.log(c ? 'ok  ' : 'FAIL', m); if (!c) fails.push(m); };
(async () => {
  const b = await chromium.launch(); const pg = await b.newPage({ viewport: { width: 1366, height: 768 } });
  pg.on('pageerror', e => errs.push(e.message));
  await pg.goto('file://' + path.resolve(__dirname, '../index.html')); await pg.evaluate(() => localStorage.clear()); await pg.reload();
  await pg.evaluate(() => { S.wiz = { ...S.wiz, step: 7, game: { path: FOLDERS.fnv[0][1], ok: true }, store: { path: FOLDERS.store[1][1], free: 142 }, engine: true, fo3: { path: FOLDERS.fo3[0][1], ok: true } }; A.wizFinish(); U.toasts = []; });
  for (const page of ['colls', 'mods', 'vers', 'bench', 'pics', 'stab', 'load', 'lod', 'far', 'system', 'doctor', 'game', 'settings']) {
    await pg.evaluate(p => nav(p), page); await pg.waitForTimeout(300);
    const r = await pg.evaluate(() => { const m0 = document.querySelector('.mscroll'), pgE = m0.querySelector('.pg'); if (pgE && pgE.scrollHeight < m0.clientHeight + 200) { const sp = document.createElement('div'); sp.style.cssText = 'height:1200px;flex:none'; pgE.appendChild(sp); } m0.scrollTop = m0.scrollHeight; m0.dispatchEvent(new Event('scroll')); const h = document.querySelector('.pg>.phdr'), m = document.querySelector('.mscroll'); if (!h) return null; const a = h.getBoundingClientRect(), b = m.getBoundingClientRect(); return { top: Math.round(a.top - b.top), h: Math.round(a.height), scrolled: h.classList.contains('scrolled'), max: m.scrollTop }; });
    await pg.waitForTimeout(100);
    ok(r && r && (r.h === 0 || (r.top === 0 && ((r.h >= 50 && r.h <= 54) || (r.h >= 42 && r.h <= 46)))), `${page}: the pinned top row is a slim toolbar (44) or a detail header (52), or absent (${JSON.stringify(r)})`);
    ok(r && r.max > 4, `${page}: the page body scrolls`); if (r && r.max > 4) ok(r.scrolled, `${page}: the divider shows once content scrolls under it`);
  }
  console.log('errors', errs); await b.close(); process.exit(errs.length || fails.length ? 1 : 0);
})();
