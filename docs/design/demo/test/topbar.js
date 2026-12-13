// SPDX-License-Identifier: GPL-3.0-only
// usage: node test/topbar.js — the top bar: a ghost Search, and Play as a plain 32px primary in a fixed slot, so nothing moves between Play's states
const { chromium } = require('playwright');
const path = require('path');
const fails = [], errs = []; const ok = (c, m) => { console.log(c ? 'ok  ' : 'FAIL', m); if (!c) fails.push(m); };
const STATES = {
  idle: () => { U.play = null; U.run = null; },
  checking: () => { U.play = { state: 'checking', i: 2, list: [1, 2, 3, 4, 5] }; },
  starting: () => { U.play = { state: 'starting' }; },
  blocked: () => { U.play = { state: 'blocked', why: 'The game folder is missing' }; },
  warned: () => { U.play = { state: 'warned', i: 0, list: [] }; },
  running: () => { U.play = null; U.run = { pid: S.active, start: Date.now() - 754000 }; }
};
(async () => {
  const b = await chromium.launch();
  for (const w of [1280, 860]) {
    const pg = await b.newPage({ viewport: { width: w, height: 800 } });
    pg.on('pageerror', e => errs.push(`${w}: ${e.message} ${e.stack.split('\n')[1]}`));
    await pg.goto('file://' + path.resolve(__dirname, '../index.html')); await pg.evaluate(() => localStorage.clear()); await pg.reload();
    await pg.evaluate(() => { S.wiz = { ...S.wiz, step: 7, game: { path: FOLDERS.fnv[0][1], ok: true }, store: { path: FOLDERS.store[1][1], free: 142 }, engine: true, fo3: { path: FOLDERS.fo3[0][1], ok: true } }; A.wizFinish(); U.toasts = []; });
    await pg.evaluate(() => nav('home')); await pg.waitForTimeout(300);
    const seen = {};
    for (const [k, f] of Object.entries(STATES)) {
      await pg.evaluate(`(${f})(); render();`); await pg.waitForTimeout(150);
      seen[k] = await pg.evaluate(() => {
        const t = document.querySelector('header.top'), s = t.querySelector('.srchbtn'), slot = t.querySelector('.tplay'), btn = slot.querySelector('.btn'), cs = getComputedStyle(s), bs = getComputedStyle(btn), r = e => e.getBoundingClientRect();
        return { sx: Math.round(r(s).x), px: Math.round(r(slot).x), pw: Math.round(r(slot).width), bh: btn.offsetHeight, br: bs.borderTopLeftRadius, shadow: bs.boxShadow, fits: btn.scrollWidth <= btn.clientWidth + 1 && r(btn).right <= r(slot).right + 0.5, over: t.scrollWidth > t.clientWidth + 1,
          label: s.innerText.split('\n')[0].trim(), bg: cs.backgroundColor, border: cs.borderTopWidth, kind: btn.className, title: btn.title, dis: btn.disabled };
      });
    }
    const v = Object.values(seen), one = key => new Set(v.map(x => x[key])).size === 1;
    ok(one('sx') && one('px') && one('pw'), `${w}: Search x, Play x and Play width are the same in every state (${JSON.stringify(Object.fromEntries(Object.entries(seen).map(([k, x]) => [k, [x.sx, x.px, x.pw]])))})`);
    ok(v.every(x => x.bh === 32 && x.br === '8px' && x.shadow === 'none'), `${w}: Play is a plain button, 32 high, radius 8, no glow (${v.map(x => [x.bh, x.br, x.shadow]).join(' | ')})`);
    ok(v.every(x => x.fits && !x.over), `${w}: every Play state fits its slot and the bar does not overflow`);
    ok(seen.idle.label === 'Search' && seen.idle.bg === 'rgba(0, 0, 0, 0)' && seen.idle.border === '0px', `${w}: Search is a ghost: the word Search, no fill, no border (${JSON.stringify([seen.idle.label, seen.idle.bg, seen.idle.border])})`);
    ok(/primary/.test(seen.idle.kind) && /busy/.test(seen.checking.kind) && /busy/.test(seen.starting.kind) && seen.starting.dis, `${w}: Play is primary; Checking and Starting show the spinner in the same button`);
    ok(seen.blocked.dis && seen.blocked.title === 'The game folder is missing', `${w}: Can't start is disabled with the reason as its tooltip`);
    ok(/\bsec\b/.test(seen.running.kind) && !/primary/.test(seen.running.kind), `${w}: Stop is a secondary button`);
    await pg.close();
  }
  console.log('errors', errs); await b.close(); process.exit(errs.length || fails.length ? 1 : 0);
})();
