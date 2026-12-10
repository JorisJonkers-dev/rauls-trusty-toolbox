// SPDX-License-Identifier: GPL-3.0-only
// usage: node test/lodtypes.js — the LOD page lists one row per LOD type with a progress bar; an incomplete type is hatched, flagged and explained; the overall equals the sum
const { chromium } = require('playwright'); const path = require('path');
const fails = []; const ok = (c, m) => { console.log(c ? 'ok  ' : 'FAIL', m); if (!c) fails.push(m); };
(async () => {
  const b = await chromium.launch(); const pg = await b.newPage({ viewport: { width: 1280, height: 900 } }); const errs = []; pg.on('pageerror', e => errs.push(e.message));
  await pg.goto('file://' + path.resolve(__dirname, '../index.html')); await pg.evaluate(() => localStorage.clear()); await pg.reload();
  await pg.evaluate(() => { S.wiz = { ...S.wiz, step: 7, game: { path: FOLDERS.fnv[0][1], ok: true }, store: { path: FOLDERS.store[1][1], free: 142 }, engine: true, fo3: { path: FOLDERS.fo3[0][1], ok: true } }; A.wizFinish(); P().far.built = null; nav('far'); A.ptab('far:b'); });
  await pg.waitForTimeout(300);
  const rows = () => pg.evaluate(() => [...document.querySelectorAll('.lodt')].map(r => ({ k: r.dataset.lodtype, st: r.dataset.state, bar: !!r.querySelector('.pb, .sbar'), inc: !!r.querySelector('.pb.incomplete, .sbar.incomplete'), warn: !!r.querySelector('.lti .warnc[title]'), tip: (r.querySelector('.lti .warnc[title]') || {}).title || '', link: !!r.querySelector('[data-act=lodMissing]'), txt: r.querySelector('.lts').textContent.trim(), cnt: r.querySelector('.ltc').textContent.trim() })));
  let r = await rows(); ok(r.length >= 5 && r.every(x => x.bar), `never built: ${r.length} types, each with a bar`);
  ok(r.every(x => x.st === 'none' && /Not built/.test(x.txt) && !x.inc), 'never built: every bar empty, "Not built"');
  await pg.evaluate(() => { A.farBuild(''); }); await pg.waitForTimeout(3500);
  const mid = await pg.evaluate(() => { const j = J['far:' + P().id]; return { p: j.p, st: [...document.querySelectorAll('.lodt')].map(r => r.dataset.state), got: [...document.querySelectorAll('.ltc b')].reduce((a, e) => a + +e.textContent, 0), tot: [...document.querySelectorAll('.ltc')].reduce((a, e) => a + +e.textContent.split(' of ')[1], 0) }; });
  ok(mid.st.includes('run') || mid.st.includes('done'), `building: types fill in turn (${mid.st.join(',')})`);
  ok(Math.abs(mid.got / mid.tot - mid.p) < 0.05, `building: overall ${mid.p.toFixed(2)} equals the sum of the types ${(mid.got / mid.tot).toFixed(2)}`);
  await pg.evaluate(() => { const j = J['far:' + P().id]; j.start -= 20000; }); await pg.waitForTimeout(1500);
  await pg.evaluate(() => { P().mods.forEach(m => { m.on = true; }); P().far.q = 'balanced'; commit(); nav('far'); }); await pg.waitForTimeout(300);
  r = await rows(); const tr = r.find(x => x.k === 'trees'), te = r.find(x => x.k === 'terrain');
  ok(te && te.st === 'done' && !te.inc, 'built: complete type is done, full bar');
  ok(tr && tr.inc && tr.warn && /no LOD model/.test(tr.tip) && tr.link && /Missing 12/.test(tr.txt), `built: trees bar incomplete, ! icon, tooltip "${tr && tr.tip}", Show missing link`);
  const sum = await pg.evaluate(() => ({ got: [...document.querySelectorAll('.ltc b')].reduce((a, e) => a + +e.textContent, 0), head: document.querySelector('.lodall').textContent }));
  ok(new RegExp(`${sum.got} of`).test(sum.head), `built: overall ${sum.head.trim()} equals the sum ${sum.got}`);
  await pg.evaluate(() => A.lodMissing('trees')); await pg.waitForTimeout(200);
  ok(await pg.evaluate(() => /Flora Overhaul/.test(document.body.textContent) && !!document.querySelector('[role=dialog], .dlg, .modal')), 'Show missing opens the list');
  console.log('errors', errs); await b.close(); process.exit(errs.length || fails.length ? 1 : 0);
})();
