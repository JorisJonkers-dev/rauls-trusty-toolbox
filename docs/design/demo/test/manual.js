/* SPDX-License-Identifier: GPL-3.0-only */
/* the manual download wizard is the only manual surface: entries, auto-advance on a file arriving, wrong file, resume after close */
const { chromium } = require('playwright'); const path = require('path');
const fails = []; const ok = (c, m) => { if (!c) { fails.push(m); console.log('FAIL', m); } else console.log('ok', m); };
(async () => {
  const b = await chromium.launch(), errs = [];
  const pg = await b.newPage({ viewport: { width: 1280, height: 900 } }); pg.on('pageerror', e => errs.push(e.message));
  await pg.goto('file://' + path.resolve(__dirname, '../index.html')); await pg.waitForTimeout(400);
  const w = ms => pg.waitForTimeout(ms), ev = (f, a) => pg.evaluate(f, a);
  await ev(async () => { S.wiz = { ...S.wiz, step: 7, game: { path: FOLDERS.fnv[0][1], ok: true }, store: { path: FOLDERS.store[1][1], free: 142 }, engine: true, fo3: { path: FOLDERS.fo3[0][1], ok: true } }; A.wizFinish(); await new Promise(r => setTimeout(r, 300)); A.nav('colls'); await new Promise(r => setTimeout(r, 200)); A.mlOpen('beautiful'); await new Promise(r => setTimeout(r, 300)); A.mlTab('dl'); });
  await w(300);
  /* no other manual surface */
  const t = await ev(() => document.body.innerText);
  ok(!(await ev(() => [...document.querySelectorAll('.utabs button')].some(b => /^Manual/.test(b.textContent.trim())))), 'no Manual tab');
  ok(await ev(() => !document.querySelector('[data-act=mlOpenPage],[data-act=mlLook],[data-act=mlHandDone],[data-act=mlUnwatch]') && typeof A.mlOpenPage === 'undefined' && !/Source link|Open next|Still to do manually/.test(document.body.innerText)), 'no per-row Open page, Source link or manual checklist remains');
  ok(await ev(() => !!document.querySelector('.mdwbar .cnt') && !!document.querySelector('.mdwbar [data-act=mdwOpen]')), 'the To download tab has the "X of Y manual" chip and one wizard button');
  /* entry a: no key */
  await ev(() => A.mlDl('all')); await w(200);
  ok(await ev(() => U.dlg && U.dlg.k === 'dlkey' && /Set up the key/.test(document.body.innerText) && /Download manually/.test(document.body.innerText)), 'Download without a key offers "Set up the key" and "Download manually"');
  await pg.locator('[data-act=dlManual]').click(); await w(300);
  ok(await ev(() => U.dlg && U.dlg.t === 'mdw' && !!document.querySelector('.mdw')), 'choosing "Download manually" opens the wizard');
  ok(await ev(() => /Before we start/.test(document.body.innerText) && /Watching/.test(document.body.innerText) && !!document.querySelector('[data-act=mdwFolder]')), 'step 1 shows the watched folder with a pencil and a Start button');
  const total = await ev(() => UM.mw.beautiful.ids.length);
  await pg.locator('[data-act=mdwStart]').click(); await w(200);
  ok(await ev(() => /Mod 1 of \d+/.test(document.body.innerText)), 'step 2 says "Mod 1 of N"');
  const first = await ev(() => UM.mw.beautiful.ids[0]);
  await pg.locator('[data-act=mdwOpenPage]').first().click(); await w(200);
  ok(await ev(() => /Watching Downloads/.test(document.body.innerText)), 'after Open page the step waits with "Watching Downloads…"');
  await ev(id => A.mdwArrive(id + '|ok'), first); await w(1300);
  ok(await ev(id => UM.mw.beautiful.st[id] === 'done' && /Mod 2 of \d+/.test(document.body.innerText), first), 'a matching file arriving advances to the next mod by itself');
  ok(await ev(() => /1 of \d+ downloaded/.test(document.body.innerText)), 'the shared bar says "1 of N downloaded"');
  /* wrong file */
  const second = await ev(() => UM.mw.beautiful.ids[1]);
  await pg.locator('[data-act=mdwOpenPage]').first().click(); await w(150);
  await ev(id => A.mdwArrive(id + '|wrong'), second); await w(200);
  ok(await ev(() => /this is v[\d.]+, the collection needs v[\d.]+/.test(document.body.innerText)), 'a wrong file shows the version warning');
  /* resume after close */
  await ev(() => A.dlgClose()); await w(200);
  ok(await ev(() => !U.dlg), 'closing the wizard keeps the collection page');
  await ev(() => document.querySelector('[data-act=mdwOpen]').click()); await w(300);
  ok(await ev(id => U.dlg && U.dlg.t === 'mdw' && UM.mw.beautiful.step === 'mod' && UM.mw.beautiful.ids[UM.mw.beautiful.i] === id && /Mod 2 of \d+/.test(document.body.innerText), second), 'reopening resumes at the next mod with the progress kept');
  /* skip to the end: summary */
  await ev(() => { const w = UM.mw.beautiful; w.ids.slice(1).forEach(id => { if (w.st[id] !== 'done') A.mdwSkip(id); }); }); await w(200);
  ok(await ev(() => UM.mw.beautiful.step === 'done' && /1 of \d+ downloaded · \d+ skipped/.test(document.body.innerText) && /Install now/.test(document.body.innerText)), 'the summary lists "1 of N downloaded · K skipped" with Install now');
  /* entry b: the mods that cannot come automatically */
  await ev(() => { delete UM.mw.beautiful; A.dlgClose(); render(); }); await w(200);
  await ev(() => document.querySelector('[data-act=mdwOpen]').click()); await w(300);
  ok(await ev(() => U.dlg && U.dlg.t === 'mdw'), 'the "Download N manually" button opens the same wizard');
  console.log('errors', errs); await b.close(); process.exit(errs.length || fails.length ? 1 : 0);
})();
