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
  for (const page of ['colls', 'mods', 'vers', 'bench', 'pics', 'stab']) {
    await pg.evaluate(p => nav(p), page); await pg.waitForTimeout(300);
    await pg.evaluate(() => { const m = document.querySelector('.mscroll'); m.scrollTop = m.scrollHeight; }); await pg.waitForTimeout(200);
    const r = await pg.evaluate(() => { const h = document.querySelector('.pg>.phdr'), m = document.querySelector('.mscroll'); if (!h) return null; const a = h.getBoundingClientRect(), b = m.getBoundingClientRect(); return { top: Math.round(a.top - b.top), h: Math.round(a.height), scrolled: h.classList.contains('scrolled'), max: m.scrollTop }; });
    ok(r && r.top === 0 && r.h >= 65 && r.h <= 73, `${page}: the header stays at the top at its fixed height (${JSON.stringify(r)})`);
    if (r && r.max > 4) ok(r.scrolled, `${page}: the divider shows once content scrolls under it`);
  }
  console.log('errors', errs); await b.close(); process.exit(errs.length || fails.length ? 1 : 0);
})();
