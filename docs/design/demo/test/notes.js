// SPDX-License-Identifier: GPL-3.0-only
// usage: node test/notes.js — attention is a dot (amber warn, red critical), never a number; every dot reads the one NOTES() store
const { chromium } = require('playwright'); const path = require('path');
const fails = []; const ok = (c, m) => { console.log(c ? 'ok  ' : 'FAIL', m); if (!c) fails.push(m); };
(async () => {
  const b = await chromium.launch(); const pg = await b.newPage({ viewport: { width: 1366, height: 900 } });
  const errs = []; pg.on('pageerror', e => errs.push(e.message));
  await pg.goto('file://' + path.resolve(__dirname, '../index.html')); await pg.evaluate(() => localStorage.clear()); await pg.reload();
  await pg.evaluate(() => { S.wiz = { ...S.wiz, step: 7, game: { path: FOLDERS.fnv[0][1], ok: true }, store: { path: FOLDERS.store[1][1], free: 142 }, engine: true, fo3: { path: FOLDERS.fo3[0][1], ok: true } }; A.wizFinish(); S.g.docRun = Date.now(); nav('far'); });
  await pg.waitForTimeout(400);
  const read = () => pg.evaluate(() => {
    const dots = [...document.querySelectorAll('.side .ndot, .utabs .ndot')].map(d => ({ nav: (d.closest('.nav') || {}).dataset ? d.closest('.nav').dataset.arg : '', cls: d.className, label: d.getAttribute('aria-label') || '', n: +(/^(\d+)/.exec(d.getAttribute('aria-label') || '') || [0, 0])[1], tab: !!d.closest('.utabs') }));
    const notes = NOTES();
    const sideDots = dots.filter(d => !d.tab);
    const sev = nav => notes.filter(n => n.nav === nav).some(n => n.sev === 'err') ? 'err' : notes.some(n => n.nav === nav) ? 'warn' : '';
    return { sideDots, notes, digits: [...document.querySelectorAll('.bdg, .ndot')].some(e => /\d/.test(e.textContent)), mism: sideDots.filter(d => !d.cls.includes(sev(d.nav))).map(d => d.nav), sum: sideDots.reduce((a, d) => a + d.n, 0), pages: [...new Set(notes.map(n => n.nav))].filter(p => !['home'].includes(p)).length, sdots: sideDots.length };
  });
  let r = await read();
  ok(r.sideDots.length > 0 && !r.digits, 'attention marks render no digits');
  ok(r.mism.length === 0, 'each dot has the colour of the worst severity of its notes');
  ok(r.sum === r.notes.length, `the dots add up to the notification store (${r.sum} vs ${r.notes.length} notes)`);
  ok(r.sdots === r.pages, `one dot per flagged page (${r.sdots} dots, ${r.pages} pages)`);
  ok(r.sideDots.every(d => /^\d+ (warning|problem)s?: .+/.test(d.label)), 'every dot says why');
  // a critical one turns its page red
  await pg.evaluate(() => { A.profSwitch('hard'); }); await pg.waitForTimeout(300);
  await pg.evaluate(() => { const p = P(); if (p.mods.find(m => m.id === 'wmx')) A.modToggle('wmx'); }); await pg.waitForTimeout(300);
  r = await read();
  ok(r.notes.some(n => n.sev === 'err') && r.sideDots.some(d => d.cls.includes('err')), 'a missing master is critical: a red dot');
  ok(r.mism.length === 0 && r.sum === r.notes.length && !r.digits, 'still consistent and digit-free after the change');
  console.log('errors', errs); await b.close(); process.exit(errs.length || fails.length ? 1 : 0);
})();
