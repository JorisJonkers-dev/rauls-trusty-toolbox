// SPDX-License-Identifier: GPL-3.0-only
// usage: node test/devbuild.js — the "Local development build" situation: versions say so with the commit, the
// engine is built from source, and no update is offered (ADR-0026, decision 6).
const { chromium } = require('playwright');
const path = require('path');
const errors = [], fails = [];
const ok = (c, m) => { console.log(c ? 'ok  ' : 'FAIL', m); if (!c) fails.push(m); };
(async () => {
  const b = await chromium.launch(); const pg = await b.newPage({ viewport: { width: 1366, height: 768 } });
  pg.on('pageerror', e => errors.push(e.message));
  await pg.goto('file://' + path.resolve(__dirname, '../index.html')); await pg.evaluate(() => localStorage.clear()); await pg.reload();
  await pg.evaluate(() => { S.wiz = { ...S.wiz, step: 7, game: { path: FOLDERS.fnv[0][1], ok: true }, store: { path: FOLDERS.store[1][1], free: 142 }, engine: true, fo3: { path: FOLDERS.fo3[0][1], ok: true }, ttw: 'added', prof: 'beaut', far: 'built', q: 'high' }; A.wizFinish(); U.toasts = []; render(); });
  const text = () => pg.locator('#app').innerText();
  await pg.evaluate(() => { nav('system'); });
  await pg.waitForFunction(() => !J.check, null, { timeout: 15000 });
  let t = await text();
  ok(t.includes('Update available') && /0\.5\.0 → 0\.6\.0/.test(t), 'a release build offers the Toolbox update');
  ok(!t.includes('local development build'), 'a release build does not call itself a development build');
  await pg.evaluate(() => { A.scen('dev'); });
  await pg.waitForFunction(() => document.querySelector('#app').innerText.includes('local development build'), null, { timeout: 5000 }).catch(() => {});
  t = await text(); if (process.env.DEBUG_T) console.log(t);
  ok(t.includes('0.0.0 (local development build, commit 3f9a1c2)'), 'the Toolbox row names the development build and its commit');
  ok(t.includes('0.24.0 (built from source)'), 'the engine row says it is built from source');
  ok(!/Update to /.test(t) && !t.includes('Update all') && !t.includes('Update available'), 'no Toolbox or engine update is offered');
  ok(t.includes('Updates come from elsewhere') && t.includes('install a release to get them'), 'the page says why');
  if (errors.length) { console.log('page errors:', errors); fails.push('page errors'); }
  await b.close(); process.exit(fails.length ? 1 : 0);
})();
