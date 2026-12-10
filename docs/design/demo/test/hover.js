// SPDX-License-Identifier: GPL-3.0-only
// usage: node test/hover.js — tooltips show their own tip for 10 targets in a row; toasts stack, pause on hover and close reliably; icons sit on the text centre line
const { chromium } = require('playwright'); const path = require('path');
const fails = []; const ok = (c, m) => { console.log(c ? 'ok  ' : 'FAIL', m); if (!c) fails.push(m); };
(async () => {
  const b = await chromium.launch(); const pg = await b.newPage({ viewport: { width: 1280, height: 1000 } });
  const errs = []; pg.on('pageerror', e => errs.push(e.message));
  await pg.goto('file://' + path.resolve(__dirname, '../components.html')); await pg.waitForTimeout(500);
  /* tooltips: ten different targets, in sequence, each shows its own text; moving off hides */
  await pg.evaluate(() => { const h = document.createElement('div'); h.id = 'tiptest'; h.style.cssText = 'position:fixed;left:200px;top:120px;z-index:1;display:flex;gap:30px;flex-wrap:wrap;width:900px;background:var(--bg);padding:20px'; h.innerHTML = Array.from({ length: 10 }, (_, i) => `<button type="button" class="btn sec" data-tip="Tip number ${i}"><span>Target ${i}</span></button>`).join(''); document.body.appendChild(h); });
  let good = 0;
  for (let i = 0; i < 10; i++) {
    const t = pg.locator(`#tiptest [data-tip="Tip number ${i}"] span`); await t.hover(); await pg.waitForTimeout(400);
    const shown = await pg.evaluate(() => TIP.shown); if (shown === `Tip number ${i}`) good++; else console.log('  got', JSON.stringify(shown), 'for', i);
  }
  ok(good === 10, `each of 10 targets shows its own tip (${good}/10)`);
  await pg.mouse.move(5, 500); await pg.waitForTimeout(150); ok((await pg.evaluate(() => TIP.shown)) === '', 'the tip hides when the pointer leaves');
  const a = pg.locator('#tiptest [data-tip="Tip number 3"]'); await a.hover(); await pg.keyboard.press('Escape'); await pg.waitForTimeout(100); ok((await pg.evaluate(() => TIP.shown)) === '', 'Escape hides the tip');
  /* toasts */
  await pg.evaluate(() => { toast('First'); toast('Second'); toast('Third'); toast('Fourth'); toast('Fourth'); render(); });
  await pg.waitForTimeout(200);
  ok((await pg.locator('.toasts:not(.gstatic *):not(.gmock *) .toast:not(.job)').count()) === 3, 'at most three toasts, a repeated text does not stack');
  ok((await pg.locator('.toasts:not(.gstatic *):not(.gmock *) .toast .bt').allInnerTexts()).join('|') === 'Second|Third|Fourth', 'newest last, oldest dropped');
  await pg.evaluate(() => { [...U.toasts].forEach(x => toastDrop(x.id)); toast('Hover me'); render(); }); await pg.waitForTimeout(200);
  await pg.locator('.toasts:not(.gstatic *):not(.gmock *) .toast', { hasText: 'Hover me' }).hover(); await pg.waitForTimeout(4800);
  ok((await pg.locator('.toasts:not(.gstatic *):not(.gmock *) .toast', { hasText: 'Hover me' }).count()) === 1, 'a hovered toast is not dismissed by its timer');
  await pg.mouse.move(5, 500); await pg.waitForTimeout(4600);
  ok((await pg.locator('.toasts:not(.gstatic *):not(.gmock *) .toast:not(.job)').count()) === 0, 'the toast leaves after the timer once the pointer is away');
  await pg.evaluate(() => { toast('Close me'); toast('Keep me'); render(); }); await pg.waitForTimeout(200);
  await pg.locator('.toasts:not(.gstatic *):not(.gmock *) .toast', { hasText: 'Close me' }).locator('[data-act="toastX"]').click(); await pg.waitForTimeout(200);
  ok((await pg.locator('.toasts:not(.gstatic *):not(.gmock *) .toast .bt').allInnerTexts()).join('|') === 'Keep me', 'the close button removes exactly its own toast');
  /* icon and text centres */
  const bad = await pg.evaluate(() => { const out = []; for (const b of document.querySelectorAll('.gvar .btn')) { const s = b.querySelector(':scope>svg'), sp = b.querySelector(':scope>span'); if (!s || !sp || !b.offsetParent) continue; const r = document.createRange(); r.selectNodeContents(sp); const tr = r.getBoundingClientRect(), sr = s.getBoundingClientRect(); const d = Math.abs((tr.top + tr.bottom) / 2 - (sr.top + sr.bottom) / 2); if (d > 1) out.push(sp.textContent + ' ' + d.toFixed(1)); } return out; });
  ok(bad.length === 0, `icon centre and text centre differ by at most 1px on every gallery icon button ${bad.slice(0, 5)}`);
  ok(errs.length === 0, 'no page errors ' + errs.join('|'));
  await b.close(); if (fails.length) process.exit(1);
})();
