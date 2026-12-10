// SPDX-License-Identifier: GPL-3.0-only
// usage: node test/tooltips.js — every marker in every chart (points, bars, event and settings lines) has a non-empty tooltip label
const { chromium } = require('playwright');
const path = require('path');
const fails = []; const ok = (c, m) => { console.log(c ? 'ok  ' : 'FAIL', m); if (!c) fails.push(m); };
(async () => {
  const b = await chromium.launch(); const pg = await b.newPage({ viewport: { width: 1280, height: 860 } }); const errs = [];
  pg.on('pageerror', e => errs.push(e.message));
  await pg.goto('file://' + path.resolve(__dirname, '../index.html')); await pg.evaluate(() => localStorage.clear()); await pg.reload();
  await pg.evaluate(() => { S.wiz = { ...S.wiz, step: 7, game: { path: FOLDERS.fnv[0][1], ok: true }, store: { path: FOLDERS.store[1][1], free: 142 }, engine: true, fo3: { path: FOLDERS.fo3[0][1], ok: true }, ttw: 'added', prof: 'beaut', far: 'built', q: 'high' }; A.wizFinish(); A.scenHistory(); U.toasts = []; });
  const SEL = '.chart [data-act="ptMenu"], .chart .mk, .chart .pt, .bchart .bb, .spw .sd';
  const scan = async (label, setup) => {
    await pg.evaluate(setup); await pg.waitForTimeout(300);
    const r = await pg.evaluate(sel => { const els = [...document.querySelectorAll(sel)]; return { n: els.length, empty: els.filter(e => !(e.dataset.tip || '').trim()).length, native: document.querySelectorAll('.chart title, .bchart title, .spw title').length, kinds: [...new Set(els.map(e => e.className.baseVal !== undefined ? e.className.baseVal : e.className))] }; }, SEL);
    ok(r.n > 0 && r.empty === 0 && r.native === 0, `${label}: ${r.n} markers, ${r.empty} without a tooltip label, ${r.native} native titles ${JSON.stringify(r.kinds)}`);
    return r;
  };
  await scan('Benchmarks history chart', () => { nav('bench'); });
  await scan('Benchmarks routes chart', () => { nav('bench'); A.ptab('bench:r'); });
  await scan('Stability load chart', () => { nav('stab'); });
  // a marker shows its label in the shared tip, inside the window
  await pg.evaluate(() => { nav('bench'); A.ptab('bench:r'); }); await pg.waitForTimeout(300);
  const mk = pg.locator('.chart .mk').first();
  if (await mk.count()) { await mk.locator('rect').scrollIntoViewIfNeeded(); await pg.waitForTimeout(250); const bb = await mk.locator('rect').boundingBox(); await pg.mouse.move(bb.x + bb.width / 2, bb.y + 6); await pg.waitForTimeout(450); const t = await pg.evaluate(() => { const e = document.querySelector('.svgtip'); const r = e && e.getBoundingClientRect(); return e && e.style.display !== 'none' ? { text: e.textContent, inside: r.left >= 0 && r.right <= innerWidth && r.top >= 0 } : null; }); ok(t && t.text.length > 3 && t.inside, `a marker line shows its label in the clip-safe tip ${JSON.stringify(t)}`); ok(await pg.evaluate(() => !!document.querySelector('.clegend')), 'the chart has a legend when there are several marker kinds'); }
  else ok(true, 'no event or settings lines in this sample, the points carry the labels');
  console.log('errors', errs.length, errs); await b.close(); process.exit(errs.length || fails.length ? 1 : 0);
})().catch(e => { console.error(e); process.exit(2); });
