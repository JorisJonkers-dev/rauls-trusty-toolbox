// SPDX-License-Identifier: GPL-3.0-only
// usage: node test/approve.js — the approval page: every decision has two or more options with the same configurations, one approval per decision, notes kept, nothing overflows
const { chromium } = require('playwright');
const path = require('path');
const fails = [], errs = []; const ok = (c, m) => { console.log(c ? 'ok  ' : 'FAIL', m); if (!c) fails.push(m); };
(async () => {
  const b = await chromium.launch(); const pg = await b.newPage({ viewport: { width: 1280, height: 900 } });
  pg.on('pageerror', e => errs.push(e.message)); pg.on('console', m => { if (m.type() === 'error') errs.push(m.text()); });
  await pg.goto('file://' + path.resolve(__dirname, '../approve.html')); await pg.evaluate(() => localStorage.clear()); await pg.reload(); await pg.waitForTimeout(2500);
  const shape = await pg.evaluate(() => [...document.querySelectorAll('[data-decision]')].map(s => ({ id: s.dataset.decision, opts: [...s.querySelectorAll('.apopt')].map(o => o.querySelectorAll('.apcfg').length), cfgs: AP.list.find(d => d.id === s.dataset.decision).configs.length, errs: s.querySelectorAll('.gerr').length, appr: !!AP.list.find(d => d.id === s.dataset.decision).approved })));
  ok(shape.length >= 12 && shape.length === await pg.evaluate(() => AP.list.length), `every decision renders (${shape.length})`);
  shape.forEach(d => ok((d.opts.length >= 2 || (d.appr && d.opts.length === 1)) && d.opts.every(n => n === d.cfgs) && !d.errs, `${d.id}: ${d.opts.length} options, each with the same ${d.cfgs} configurations, no failed cell (${d.opts})`));
  ok(await pg.evaluate(() => /^[a-z]+(-[a-z]+)*$/.test(AP.list.map(d => d.id).join('-'))), 'decision ids are ASCII letters and hyphens');
  ok(await pg.evaluate(() => /^0 of \d+ decided$/.test(document.querySelector('.approg').textContent) || /^2 of \d+ decided$/.test(document.querySelector('.approg').textContent)), 'the progress line starts at 0 decided (list-rows and page-mods are decided: A)');
  ok(await pg.evaluate(() => ['list-rows', 'page-mods'].every(id => document.querySelector(`#${id} .apopt.on`) && AP.st[id].choice === 'A')), 'list-rows and page-mods come approved as A');
  /* approving: one choice per decision, a second click withdraws it */
  const st = () => pg.evaluate(() => { const s = document.getElementById('status-labels'); return { on: [...s.querySelectorAll('.apopt.on')].map(o => o.dataset.opt).join(''), dim: s.querySelectorAll('.apopt.dim').length, prog: document.querySelector('.approg').textContent, saved: JSON.parse(localStorage.getItem('raul-approvals') || '{}')['status-labels'] }; });
  await pg.click('[data-act="apPick"][data-arg="status-labels|A"]'); await pg.waitForTimeout(150);
  let s = await st(); ok(s.on === 'A' && s.dim === 2 && /^3 of/.test(s.prog) && s.saved && s.saved.choice === 'A', `Approve shows a check on A, dims the others, counts it and saves it (${JSON.stringify(s)})`);
  await pg.click('[data-act="apPick"][data-arg="status-labels|B"]'); await pg.waitForTimeout(150);
  s = await st(); ok(s.on === 'B' && s.dim === 2 && /^3 of/.test(s.prog), `approving B replaces A (${s.on})`);
  await pg.click('[data-act="apPick"][data-arg="status-labels|B"]'); await pg.waitForTimeout(150);
  s = await st(); ok(s.on === '' && s.dim === 0 && /^2 of/.test(s.prog) && s.saved.choice === '', `a second click withdraws the approval (${JSON.stringify(s)})`);
  /* the note saves on blur, comes back after a reload, and nothing is written on load */
  await pg.click('[data-act="apPick"][data-arg="searches|C"]'); await pg.fill('[data-apnote="searches"]', 'Use it in the top bar too <b>x</b>'); await pg.click('.gtop h1'); await pg.waitForTimeout(150);
  const before = await pg.evaluate(() => localStorage.getItem('raul-approvals'));
  await pg.reload(); await pg.waitForTimeout(2500);
  const after = await pg.evaluate(() => ({ ls: localStorage.getItem('raul-approvals'), note: document.querySelector('[data-apnote="searches"]').value, on: [...document.querySelectorAll('#searches .apopt.on')].map(o => o.dataset.opt).join(''), b: document.querySelectorAll('#searches .apnote b').length }));
  ok(after.note === 'Use it in the top bar too <b>x</b>' && after.on === 'C' && !after.b, 'the note and the choice come back as text after a reload');
  ok(after.ls === before, 'loading the page writes nothing');
  ok(await pg.evaluate(() => !!document.querySelector('[data-act="apCopy"]')), 'without the artifact db, Copy choices is offered');
  /* nothing overflows at 1280 */
  const ov = await pg.evaluate(() => { const out = []; if (document.documentElement.scrollWidth > innerWidth) out.push('page ' + document.documentElement.scrollWidth); const m = document.querySelector('.gmain'); if (m.scrollWidth > m.clientWidth + 1) out.push('main ' + m.scrollWidth); document.querySelectorAll('.apopt, .apsec').forEach(e => { if (e.scrollWidth > e.clientWidth + 1) out.push((e.closest('[data-decision]') || {}).id + ' ' + e.className + ' ' + e.scrollWidth + '>' + e.clientWidth); }); return out; });
  ok(!ov.length, `nothing overflows at 1280 (${ov.slice(0, 5).join(' | ')})`);
  ok(!errs.length, `no console errors (${errs.slice(0, 3).join(' | ')})`);
  await b.close(); process.exit(fails.length ? 1 : 0);
})();
