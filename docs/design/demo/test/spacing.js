// SPDX-License-Identifier: GPL-3.0-only
// usage: node test/spacing.js — on every page: sibling blocks do not touch (gap >= 8 px), nothing is hidden under the floating bar, and the content scrolls under the pinned header
const { chromium } = require('playwright');
const path = require('path');
const fails = [], errs = []; const ok = (c, m) => { console.log(c ? 'ok  ' : 'FAIL', m); if (!c) fails.push(m); };
(async () => {
  const b = await chromium.launch(); const pg = await b.newPage({ viewport: { width: 1366, height: 768 } });
  pg.on('pageerror', e => errs.push(e.message));
  await pg.goto('file://' + path.resolve(__dirname, '../index.html')); await pg.evaluate(() => localStorage.clear()); await pg.reload();
  await pg.evaluate(() => { S.wiz = { ...S.wiz, step: 7, game: { path: FOLDERS.fnv[0][1], ok: true }, store: { path: FOLDERS.store[1][1], free: 142 }, engine: true, fo3: { path: FOLDERS.fo3[0][1], ok: true } }; A.wizFinish(); U.toasts = []; });
  const measure = () => pg.evaluate(() => {
    const m = document.querySelector('.mscroll'), page = m.querySelector('.pg'); if (!page) return null;
    const kids = [...page.children].filter(c => !c.classList.contains('phdr') && c.getBoundingClientRect().height > 0), bad = [];
    for (let i = 1; i < kids.length; i++) { const a = kids[i - 1].getBoundingClientRect(), b = kids[i].getBoundingClientRect(); if (b.top - a.bottom < 8 && b.top >= a.top) bad.push(`${kids[i - 1].className || kids[i - 1].tagName} / ${kids[i].className || kids[i].tagName}: ${Math.round(b.top - a.bottom)} px`); }
    const bar = document.querySelector('.abar'), last = kids[kids.length - 1], under = bar && last ? (m.scrollTop = m.scrollHeight, last.getBoundingClientRect().bottom > bar.getBoundingClientRect().top - 8) : false;
    const sc = m.getBoundingClientRect().width / m.offsetWidth, k0 = kids.find(k => !k.classList.contains('utabs')), left = k0 ? Math.round((k0.getBoundingClientRect().left - m.getBoundingClientRect().left) / sc) : 16;
    return { bad, under, left, scrolls: m.scrollHeight > m.clientHeight };
  });
  for (const page of ['colls', 'mods', 'vers', 'bench', 'pics', 'stab', 'load', 'far', 'system', 'doctor', 'game', 'settings']) {
    await pg.evaluate(p => nav(p), page); await pg.waitForTimeout(350);
    const r = await measure();
    ok(r && !r.bad.length, `${page}: no two blocks touch ${r && r.bad.join('; ')}`);
    ok(r && !r.under, `${page}: nothing hides under the floating bar`);
    ok(r && r.left === 16, `${page}: content has 16 px side padding (${r && r.left} px)`);
  }
  for (const page of ['colls', 'mods', 'vers', 'bench', 'pics', 'stab', 'load', 'far', 'system', 'doctor', 'game', 'settings']) { await pg.evaluate(p => nav(p), page); await pg.waitForTimeout(250); ok(await pg.evaluate(() => !document.querySelector('.mscroll').innerText.includes('Details') && !document.querySelector('details.det')), `${page}: no Details disclosure`); }
  await pg.evaluate(() => { nav('colls'); A.mlOpen('beautiful'); A.mlTab('dl'); }); await pg.waitForTimeout(300);
  const cols = await pg.evaluate(() => [...new Set([...document.querySelectorAll('.mrow.coll>.r')].map(r => [...r.children].map(c => Math.round(c.getBoundingClientRect().left)).join(',')))]);
  ok(cols.length === 1, `collection rows: every column at the same x (${cols.length} layouts)`);
  await pg.evaluate(() => { U.gcat = 'Graphics'; nav('game'); }); await pg.waitForTimeout(250);
  const gbar = () => pg.evaluate(() => [!!document.querySelector('[data-act=gsSave]'), document.querySelector('[data-hsel="gs:preset"] b').innerText]);
  ok((await gbar())[0] === false, 'game settings: no Apply bar while nothing changed');
  ok(await pg.evaluate(() => !document.querySelector('.gpre') && !!document.querySelector('.gset .grow [data-hsel="gs:preset"]')), 'game settings: the preset is a row with the same selector as every other setting');
  await pg.click('[data-hsel="gs:preset"]'); await pg.click('[data-k="hso:gs:preset:3"]'); await pg.waitForTimeout(250);
  ok(JSON.stringify(await gbar()) === '[true,"Ultra"]', 'game settings: a change shows Apply and Revert');
  await pg.click('[data-act=gsDiscard]'); await pg.waitForTimeout(250);
  ok((await gbar())[0] === false, 'game settings: Revert puts it back');
  await pg.click('[data-hsel="gs:preset"]'); await pg.click('[data-k="hso:gs:preset:0"]'); await pg.click('[data-act=gsSave]'); await pg.waitForTimeout(500);
  ok(JSON.stringify(await gbar()) === '[false,"Low"]', 'game settings: Apply keeps the preset');
  /* game settings sections: one quiet heading each; every select one width */
  const gh = await pg.evaluate(() => { const hs = [...document.querySelectorAll('.gset .gsh')], c = hs[0] && getComputedStyle(hs[0]); return { n: hs.length, secs: document.querySelectorAll('.gset .gsec').length, fs: c && c.fontSize, fw: c && c.fontWeight, tt: c && c.textTransform, w: [...new Set([...document.querySelectorAll('.gset .hsel')].map(e => Math.round(e.getBoundingClientRect().width)))] }; });
  ok(gh.n === gh.secs && gh.fs === '13px' && gh.fw === '600' && gh.tt === 'none', `game settings: one 13px/600 normal-case heading per section (${JSON.stringify(gh)})`);
  ok(gh.w.length === 1, `game settings: every select is one width (${gh.w})`);
  /* one page, no sub-nav: the advanced chip is off by default, and turning it on adds Advanced as the last section */
  const gs0 = await pg.evaluate(() => ({ nav: !!document.querySelector('.gnav'), chip: document.querySelector('.phdr [data-act=gsAdv]')?.getAttribute('aria-pressed'), adv: !!document.querySelector('#gs-Advanced'), secs: [...document.querySelectorAll('.gset .gsec')].map(s => s.dataset.cat).join(',') }));
  ok(!gs0.nav && gs0.chip === 'false' && !gs0.adv && gs0.secs === 'Display,Graphics,Audio,Controls,Gameplay', `game settings: one page, five sections, the advanced chip off (${JSON.stringify(gs0)})`);
  const chipR = await pg.evaluate(() => { const c = document.querySelector('.phdr [data-act=gsAdv]').getBoundingClientRect(), h = document.querySelector('.pg>.phdr'), hr = h.getBoundingClientRect(); return Math.round(hr.right - parseFloat(getComputedStyle(h).paddingRight) - c.right); });
  ok(chipR <= 1, `game settings: the advanced chip sits at the right of the page header (${chipR})`);
  await pg.click('.phdr [data-act=gsAdv]'); await pg.waitForTimeout(250);
  const gs1 = await pg.evaluate(() => ({ chip: document.querySelector('.phdr [data-act=gsAdv]').getAttribute('aria-pressed'), last: [...document.querySelectorAll('.gset .gsec')].pop().dataset.cat, files: !!document.querySelector('#gs-Advanced [data-act=iniFile]') }));
  ok(gs1.chip === 'true' && gs1.last === 'Advanced' && gs1.files, `game settings: the chip shows Advanced as the last section with the INI files (${JSON.stringify(gs1)})`);
  /* no empty space past the end: scrolled to the bottom, the last section ends at the bottom of the page */
  const dg = await pg.evaluate(() => { const m = document.querySelector('.mscroll'); m.scrollTop = m.scrollHeight; const s = [...document.querySelectorAll('.gset .gsec')].pop(); return Math.round(m.getBoundingClientRect().bottom - s.getBoundingClientRect().bottom); });
  ok(dg >= 0 && dg <= 48, `game settings: no overscroll space after the last section (${dg}px)`);
  await pg.click('.phdr [data-act=gsAdv]'); await pg.waitForTimeout(250);
  ok(await pg.evaluate(() => !document.querySelector('#gs-Advanced')), 'game settings: turning the chip off hides Advanced again');
  /* locations: one grid, plain text paths */
  await pg.evaluate(() => { U.secs.s_store = true; nav('settings'); }); await pg.waitForTimeout(250);
  const loc = await pg.evaluate(() => { const rows = [...document.querySelectorAll('.loc')]; return { n: rows.length, xs: [...new Set(rows.map(r => Math.round(r.querySelector('.lsi').getBoundingClientRect().left)))], bg: [...document.querySelectorAll('.loc .lp')].filter(e => getComputedStyle(e).backgroundColor !== 'rgba(0, 0, 0, 0)').length }; });
  ok(loc.n >= 4 && loc.xs.length === 1, `settings: the status icon sits at one x in all ${loc.n} location rows ${JSON.stringify(loc.xs)}`);
  ok(loc.bg === 0, 'settings: no non-editable path has a field background');
  /* group actions fit the tab; group headers align */
  await pg.evaluate(() => { nav('colls'); A.mlOpen('beautiful'); }); 
  for (const t of ['in', 'rd', 'hand']) { await pg.evaluate(t => A.mlTab(t), t); await pg.waitForTimeout(250); ok(await pg.evaluate(() => ![...document.querySelectorAll('.mscroll .gh button, .mscroll .gh .btn')].some(b => /Download/.test(b.textContent))), `${t} tab: no Download button in a group header`); }
  await pg.evaluate(() => A.mlTab('dl')); await pg.waitForTimeout(250);
  ok(await pg.evaluate(() => { const hs = [...document.querySelectorAll('.sec.grp.coll .gh')]; if (hs.length < 2) return true; const xs = hs.map(h => [...h.children].map(c => Math.round(c.getBoundingClientRect().left)).join(',')); return new Set(xs).size === 1; }), 'collection group headers: every column at the same x');
  /* the tab bar stays above scrolled content */
  await pg.evaluate(() => { const m = document.querySelector('.mscroll'); m.scrollTop = 600; }); await pg.waitForTimeout(200);
  ok(await pg.evaluate(() => { const tb = document.querySelector('.utabs'), r = tb.getBoundingClientRect(); for (let i = 1; i < 40; i++) for (const dy of [.2, .5, .8]) { const e = document.elementFromPoint(r.left + r.width * i / 40, r.top + r.height * dy); if (!e || !e.closest('.utabs')) return false; } return true; }), 'collection: scrolled content never covers any part of the tab bar');
  /* hybrid choice control */
  await pg.evaluate(() => { U.gcat = 'Display'; nav('game'); }); await pg.waitForTimeout(250);
  const hs = '.hsel[data-hsel="gs:win"]', val = () => pg.evaluate(s => [document.querySelector(s + ' b').textContent, !!document.querySelector('.hlist')], hs);
  const v0 = await val();
  await pg.click(hs + ' b'); await pg.waitForTimeout(200);
  ok((await val())[1] === true, 'choice control: a click opens the list');
  await pg.keyboard.press('Escape'); await pg.waitForTimeout(150);
  await pg.focus(hs); await pg.keyboard.press('ArrowRight'); await pg.waitForTimeout(250);
  const v1 = await val();
  ok(v1[0] !== v0[0] && v1[1] === false, `choice control: ArrowRight moves to the next value without opening the list (${v0[0]} to ${v1[0]})`);
  await pg.keyboard.press('Enter'); await pg.waitForTimeout(200);
  ok((await val())[1] === true, 'choice control: Enter opens the list');
  await pg.keyboard.press('Escape'); await pg.evaluate(() => { U.hsel = null; U.gsDraft = null; render(); });
  /* benchmark settings in Same as game, and the route lines */
  await pg.evaluate(() => { bsCfg(P()).custom = false; nav('bench'); A.ptab('bench:s'); }); await pg.waitForTimeout(250);
  ok(await pg.evaluate(() => { const r = document.querySelector('.bsrows'); return !!r && r.hasAttribute('inert') && r.querySelectorAll('.grow').length >= 15; }), 'bench settings: Same as game shows every row, disabled (inert)');
  await pg.evaluate(() => A.benchSet('custom')); await pg.waitForTimeout(200);
  ok(await pg.evaluate(() => !document.querySelector('.bsrows').hasAttribute('inert')), 'bench settings: Custom makes them editable');
  await pg.evaluate(() => { A.benchSet('same'); }); await pg.waitForTimeout(200);
  await pg.click('[data-act=gsOpen]'); await pg.waitForTimeout(250);
  ok(await pg.evaluate(() => U.page === 'game' && !!document.querySelector('#gs-Display')), 'bench settings: the link opens Game settings');
  await pg.evaluate(() => { nav('bench'); A.ptab('bench:r'); }); await pg.waitForTimeout(250);
  const routes = await pg.evaluate(() => { const lum = c => { const m = c.match(/[\d.]+/g).map(Number).slice(0, 3).map(v => { v /= 255; return v <= .03928 ? v / 12.92 : Math.pow((v + .055) / 1.055, 2.4); }); return .2126 * m[0] + .7152 * m[1] + .0722 * m[2]; }; return [...document.querySelectorAll('.rmv:not(.empty)')].map(sv => { const pa = sv.querySelectorAll('polyline.rpath'), st = getComputedStyle(pa[0]).stroke, bg = getComputedStyle(sv).backgroundColor, a = lum(st), b = lum(bg); return { one: pa.length === 1, n: +pa[0].dataset.n === pa[0].getAttribute('points').split(' ').length, cr: (Math.max(a, b) + .05) / (Math.min(a, b) + .05) }; }); });
  ok(routes.length > 0 && routes.every(r => r.one && r.n && r.cr >= 3), 'routes: one path per route, n points, stroke contrast >= 3:1 ' + JSON.stringify(routes.map(r => +r.cr.toFixed(1))));
  /* widths: nothing overflows horizontally, the header actions stay inside, names stay readable */
  for (const w of [900, 1100, 1440]) {
    await pg.setViewportSize({ width: w, height: 760 });
    for (const page of ['colls', 'mods', 'vers', 'bench', 'pics', 'stab', 'load', 'far', 'system', 'doctor', 'game', 'settings']) {
      await pg.evaluate(p => { UM.open = null; nav(p); }, page); await pg.waitForTimeout(250);
      const r = await pg.evaluate(() => { const m = document.querySelector('.mscroll'), mr = m.getBoundingClientRect(), hd = document.querySelector('.mscroll .phdr'); const btns = hd ? [...hd.querySelectorAll('button')].filter(b => b.getBoundingClientRect().width) : []; const clipped = btns.filter(b => b.getBoundingClientRect().right > mr.right + 1).length; const narrow = [...m.querySelectorAll('.nm')].filter(e => e.getBoundingClientRect().width && e.getBoundingClientRect().width < 120 && e.scrollWidth > e.clientWidth + 1).length; return { over: m.scrollWidth - m.clientWidth, clipped, narrow }; });
      ok(r.over <= 1 && r.clipped === 0 && r.narrow === 0, `${page} at ${w}: no horizontal overflow, header actions inside, names at least 120 px ${JSON.stringify(r)}`);
    }
  }
  /* stat tiles: content centred, equal heights */
  for (const page of ['stab', 'bench']) {
    await pg.evaluate(p => { nav(p); }, page); await pg.waitForTimeout(300);
    const st = await pg.evaluate(() => { const ts = [...document.querySelectorAll('.stile, .hero .stats > div, .bhero .bst > div')]; const sc = ts.length ? ts[0].getBoundingClientRect().width / ts[0].offsetWidth : 1; return { n: ts.length, off: Math.max(0, ...ts.map(t => { const r = t.getBoundingClientRect(); const kids = [...t.children].map(k => { const range = document.createRange(); range.selectNodeContents(k); const b = range.getBoundingClientRect(); return (b.left + b.right) / 2; }); return Math.max(...kids.map(c => Math.abs(c - (r.left + r.right) / 2))); })), hs: [...new Set(ts.map(t => Math.round(t.getBoundingClientRect().height)))].length }; });
    ok(st.n >= 2 && st.off <= 2 && st.hs === 1, `${page}: ${st.n} stat tiles centred (off ${st.off.toFixed(1)}px) and of equal height`);
  }
  /* centred column and one centre line */
  for (const w of [1440, 1920]) {
    await pg.setViewportSize({ width: w, height: 800 });
    const bad = [];
    for (const page of ['colls', 'mods', 'vers', 'bench', 'stab', 'system', 'doctor', 'settings']) {
      await pg.evaluate(p => { UM.open = null; nav(p); }, page); await pg.waitForTimeout(250);
      const r = await pg.evaluate(() => { const m = document.querySelector('.mscroll'), mr = m.getBoundingClientRect(), pgE = m.querySelector('.pg'), pr = pgE.getBoundingClientRect(), sc = mr.width / m.offsetWidth; const rows = [...m.querySelectorAll('.drow, .grow')].slice(0, 30); const off = rows.map(row => { const ic = row.firstElementChild && row.firstElementChild.querySelector('svg'), tx = row.querySelector('.nm, .gl'); if (!ic || !tx) return 0; const a = ic.getBoundingClientRect(), b = tx.getBoundingClientRect(); return Math.abs((a.top + a.height / 2) - (b.top + b.height / 2)) / sc; }); return { l: (pr.left - mr.left) / sc, r: (mr.right - pr.right) / sc, off: Math.max(0, ...off) }; });
      if (Math.abs(r.l - r.r) > 2) bad.push(`${page} margins ${r.l.toFixed(1)}/${r.r.toFixed(1)}`);
      if (r.off > 1.01) bad.push(`${page} icon/text centre off by ${r.off.toFixed(1)}`);
    }
    ok(!bad.length, `at ${w}: column centred and rows share a centre line ${bad.join('; ')}`);
  }
  console.log('errors', errs); await b.close(); process.exit(errs.length || fails.length ? 1 : 0);
})();
