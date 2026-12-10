// SPDX-License-Identifier: GPL-3.0-only
// usage: node test/catalog.js — Install a collection is a near full-width modal built from the wizard's cards
const { chromium } = require('playwright'); const path = require('path');
const fails = []; const ok = (c, m) => { console.log(c ? 'ok  ' : 'FAIL', m); if (!c) fails.push(m); };
(async () => {
  const b = await chromium.launch(); const pg = await b.newPage({ viewport: { width: 1280, height: 860 } });
  const errs = []; pg.on('pageerror', e => errs.push(e.message));
  await pg.goto('file://' + path.resolve(__dirname, '../index.html')); await pg.evaluate(() => localStorage.clear()); await pg.reload();
  await pg.evaluate(() => { S.wiz = { ...S.wiz, step: 7, game: { path: FOLDERS.fnv[0][1], ok: true }, store: { path: FOLDERS.store[1][1], free: 142 }, engine: true, fo3: { path: FOLDERS.fo3[0][1], ok: true } }; A.wizFinish(); UM.open = null; nav('colls'); });
  await pg.waitForTimeout(400);
  ok(await pg.evaluate(() => !document.querySelector('.acp') && !!document.querySelector('.addrow') && /Install a collection/.test(document.querySelector('.addrow').innerText)), 'the page has one "Install a collection" row and no inline panel');
  await pg.click('.addrow'); await pg.waitForTimeout(300);
  const m = await pg.evaluate(() => { const d = document.querySelector('.dlg.catalog'); if (!d) return null; const r = d.getBoundingClientRect(); const cards = [...d.querySelectorAll('.pcards > .pcard')]; const acts = [...d.querySelectorAll('.pcard .pa > *')].map(e => e.getBoundingClientRect()); return { w: Math.round(r.width), vw: innerWidth, centre: Math.abs((r.left + r.right) / 2 - innerWidth / 2) < 4, n: cards.length, wizardCls: cards.every(c => c.classList.contains('pcard')) && !!d.querySelector('.pcards'), aw: [...new Set(acts.map(a => Math.round(a.width)))], text: d.innerText, close: !!d.querySelector('[data-act="dlgClose"]') }; });
  ok(!!m, 'it opens a modal'); if (!m) process.exit(1);
  ok(m.w >= m.vw * 0.85 && m.centre, `near full width and centred (${m.w} of ${m.vw})`);
  ok(m.wizardCls && m.n >= 4, `it uses the wizard's .pcards/.pcard (${m.n} cards)`);
  ok(m.aw.length === 1, `every Install button and Installed pill has one width ${m.aw}`);
  ok(!/\bAdd(ed)?\b/.test(m.text), 'no Add or Added text');
  ok(/Installed/.test(m.text) && /Bundled with the Toolbox/.test(m.text) && /From Nexus or a file/.test(m.text), 'sections and the Installed pill are there');
  await pg.screenshot({ path: path.resolve(__dirname, '../shots/catalog-1280.png') }).catch(() => {});
  await pg.keyboard.press('Escape'); await pg.waitForTimeout(200); ok(await pg.evaluate(() => !document.querySelector('.dlg.catalog')), 'Esc closes it');
  await pg.click('.addrow'); await pg.waitForTimeout(200); await pg.click('.dlg.catalog [data-act="dlgClose"]'); await pg.waitForTimeout(200); ok(await pg.evaluate(() => !document.querySelector('.dlg.catalog')), 'the close button closes it');
  await pg.click('.addrow'); await pg.waitForTimeout(200);
  await pg.click('.dlg.catalog [data-act="mlCatAdd"]'); await pg.waitForTimeout(300);
  ok(await pg.evaluate(() => { const d = document.querySelector('.dlg.catalog'); return !!d && !d.querySelector('[data-act="mlCatAdd"]') && d.querySelectorAll('.pa .tag').length >= 2; }), 'Install on a card installs it and flips it to Installed');
  await pg.setViewportSize({ width: 1100, height: 860 }); await pg.waitForTimeout(200);
  ok(await pg.evaluate(() => { const r = document.querySelector('.dlg.catalog').getBoundingClientRect(); return r.left >= 0 && r.right <= innerWidth; }), 'it fits at 1100');
  console.log('errors', errs); await b.close(); process.exit(errs.length || fails.length ? 1 : 0);
})();
