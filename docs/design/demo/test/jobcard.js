// SPDX-License-Identifier: GPL-3.0-only
// usage: node test/jobcard.js — the approved job card: a header row (icon, title, state, one action), then the bar, then three
// separate labels below it (left, bold centre percent, right), in the gallery, on Collections and in the approval page's card shell
const { chromium } = require('playwright');
const path = require('path');
const fails = [], errs = []; const ok = (c, m) => { console.log(c ? 'ok  ' : 'FAIL', m); if (!c) fails.push(m); };
/* the card's parts, and whether the three labels sit side by side under the bar */
const read = sel => {
  const c = document.querySelector(sel); if (!c) return null;
  const h = c.querySelector('.jh'), bar = c.querySelector('.pb'), r = c.querySelector('.jpr'), l = r && r.querySelector('.jl'), m = r && r.querySelector('.jpp'), x = r && r.querySelector('.jr');
  const box = e => e.getBoundingClientRect();
  return { head: !!(h && h.querySelector('.jk') && h.querySelector('.jt')), title: h && h.querySelector('.jt').textContent, l: l && l.textContent, m: m && m.textContent, r: x && x.textContent,
    below: !!(bar && r && box(r).top >= box(bar).bottom - 1), apart: !!(l && m && x && box(l).right <= box(m).left + 1 && box(m).right <= box(x).left + 1), oneLine: !!(l && m && x && Math.abs(box(l).top - box(x).top) < 2 && Math.abs(box(m).top - box(l).top) < 4) };
};
const check = (where, v, left) => {
  ok(v && v.head, `${where}: the header row has the kind icon and the title`);
  ok(v && left.test(v.l || '') && /^\d+ %$/.test(v.m || '') && (v.r || '').length > 0, `${where}: left, centre and right labels with their text (${v && [v.l, v.m, v.r].join(' | ')})`);
  ok(v && v.below && v.apart && v.oneLine, `${where}: the three labels are separate, on one line, below the bar (${v && JSON.stringify({ below: v.below, apart: v.apart, oneLine: v.oneLine })})`);
};
(async () => {
  const b = await chromium.launch(); const pg = await b.newPage({ viewport: { width: 1280, height: 900 } });
  pg.on('pageerror', e => errs.push(e.message));
  await pg.goto('file://' + path.resolve(__dirname, '../components.html') + '#cards-and-banners'); await pg.waitForTimeout(1200);
  const g = await pg.evaluate(read, '[data-variant="job card: running"] .jcard');
  check('gallery', g, /^File 17 of 40 · Frontier Signs$/);
  ok(g && g.m === '40 %' && /^3\.8 of 9\.6 GB · 12 MB\/s · .+ left$/.test(g.r), `gallery: 40 % and the size, speed and time left (${g && g.r})`);
  await pg.goto('file://' + path.resolve(__dirname, '../index.html')); await pg.evaluate(() => localStorage.clear()); await pg.reload();
  await pg.evaluate(() => { S.wiz = { ...S.wiz, step: 7, game: { path: FOLDERS.fnv[0][1], ok: true }, store: { path: FOLDERS.store[1][1], free: 142 }, engine: true, fo3: { path: FOLDERS.fo3[0][1], ok: true } }; A.wizFinish(); S.g.ttwInstalled = true; nav('colls'); UM.open = 'beautiful'; render(); });
  await pg.waitForTimeout(300); await pg.evaluate(() => A.nxGoDl()); await pg.waitForTimeout(2500);
  check('Collections', await pg.evaluate(read, '.jcard'), /^File \d+ of \d+ · .+/);
  await pg.goto('file://' + path.resolve(__dirname, '../approve.html')); await pg.waitForTimeout(2500);
  const a = await pg.evaluate(read, '#card-shell [data-cfg="job content"] .jcard');
  check('approval page, card shell', a, /^File 17 of 40 · Frontier Signs$/);
  ok(errs.length === 0, `no page errors (${errs.slice(0, 2).join(' | ')})`);
  await b.close(); process.exit(fails.length ? 1 : 0);
})();
