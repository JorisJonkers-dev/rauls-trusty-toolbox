// SPDX-License-Identifier: GPL-3.0-only
// usage: node test/installed.js — Installed has real rows; each has handle, index, checkbox, name, menu; columns line up across groups
const { chromium } = require('playwright'); const path = require('path');
const fails = []; const ok = (c, m) => { console.log(c ? 'ok  ' : 'FAIL', m); if (!c) fails.push(m); };
(async () => {
  const b = await chromium.launch(); const pg = await b.newPage({ viewport: { width: 1366, height: 900 } });
  const errs = []; pg.on('pageerror', e => errs.push(e.message));
  await pg.goto('file://' + path.resolve(__dirname, '../index.html')); await pg.evaluate(() => localStorage.clear()); await pg.reload();
  await pg.evaluate(() => { S.wiz = { ...S.wiz, step: 7, game: { path: FOLDERS.fnv[0][1], ok: true }, store: { path: FOLDERS.store[1][1], free: 142 }, engine: true, fo3: { path: FOLDERS.fo3[0][1], ok: true } }; A.wizFinish(); P().groups.forEach(g => { g.open = true; }); nav('mods'); });
  await pg.waitForTimeout(500);
  const r = await pg.evaluate(() => {
    const rows = [...document.querySelectorAll('.mrow[data-mod]')]; const q = (e, s) => e.querySelector(s);
    const miss = rows.filter(e => !q(e, '.grip') || !q(e, '.num') || !q(e, '.sw') || !q(e, '.nm') || !q(e, '[data-act=modMenu]')).map(e => e.dataset.mod);
    const x = s => [...new Set(rows.map(e => Math.round(q(e, s).getBoundingClientRect().left)))];
    const h = rows.map(e => Math.round(e.getBoundingClientRect().height));
    const family = rows.map(e => getComputedStyle(q(e, '.ver')).fontFamily).filter(f => /mono/i.test(f)).length;
    return { n: rows.length, miss, grip: x('.grip'), num: x('.num'), cb: x('.sw'), nm: x('.nm'), ver: x('.ver'), menu: x('[data-act=modMenu]'), hmin: Math.min(...h), hmax: Math.max(...h), mono: family };
  });
  ok(r.n >= 8, `real mod rows rendered (${r.n})`);
  ok(!r.miss.length, `every row has handle, index, switch, name and menu ${r.miss}`);
  for (const k of ['grip', 'num', 'cb', 'nm', 'ver', 'menu']) ok(r[k].length === 1, `${k} column starts at one x across all groups ${r[k]}`);
  const g = await pg.evaluate(() => { const out = []; for (const s of document.querySelectorAll('.sec.grp[data-groupcard]')) { const h = s.querySelector('.sech'), row = s.querySelector('.mrow[data-mod]'); if (!h || !row) continue; const L = (e, q) => Math.round(e.querySelector(q).getBoundingClientRect().left), R = (e, q) => Math.round(e.querySelector(q).getBoundingClientRect().right); out.push({ nm: (L(h, '.t') + parseFloat(getComputedStyle(h.querySelector('.t')).paddingLeft)) - R(h, '.grip'), cb: L(row, '.sw') - L(h, '.sw'), grip: L(row, '.grip') - L(h, '.grip'), num: 0, chev: R(row, '.chev, .fold') - R(h, '.fold'), menu: L(row, '[data-act=modMenu]') - L(h, '[data-act=grpMenu]'), rail: getComputedStyle(s.querySelector('.rows'), '::before').width }); } return out; });
  ok(g.length > 0 && g.every(x => x.nm >= 0 && x.nm <= 14), `the group name sits at most 14px right of its handle (+${g.map(x => x.nm)})`);
  ok(g.every(x => Math.abs(x.cb) <= 1 && x.grip === 0 && x.num === 0), `handle and switch share the header's x (switch ${g.map(x => x.cb)}, handle ${g.map(x => x.grip)})`);
  ok(g.every(x => x.menu === 0), `the menu column stays aligned header to rows (${g.map(x => x.menu)})`);
  ok(await pg.evaluate(() => !document.querySelector('.sec.grp .rail') && getComputedStyle(document.querySelector('.sec.grp>.rows'), '::before').content === 'none'), 'no coloured rail beside the rows');
  ok(await pg.evaluate(() => { const h = document.querySelector('.sec.grp[data-groupcard]>.sech'); return getComputedStyle(h).backgroundColor !== 'rgba(0, 0, 0, 0)'; }), 'the header is a raised band');
  ok(r.hmax - r.hmin <= 1, `row heights equal ${r.hmin}-${r.hmax}`);
  ok(r.mono === 0, 'versions are sans, not mono');
  await pg.evaluate(() => A.modNewGroup(P().mods[0].id)); await pg.waitForTimeout(200);
  ok(await pg.evaluate(() => !!U.dlg), 'Move to new group opens the name dialog');
  { const e = await pg.evaluate(() => [...document.querySelectorAll('.sec.grp > .sech .cnt')].map(c => Math.round(c.getBoundingClientRect().right)));
    ok(e.length > 2 && new Set(e).size === 1, 'Installed: every group header count chip has the same right edge (' + e.join(',') + ')'); }
  { const r = await pg.evaluate(() => { const p = P(), m = p.mods[0], d = modDetail(p, m); U.menu = { id: 'mrow', mid: m.id, anchor: 'x' }; const mh = menuHTML(); U.menu = null; return { d: d.replace(/<[^>]+>/g, ' '), hasBtns: /modMove|modRemove|modGroup/.test(d), mh: mh.replace(/<[^>]+>/g, ' ') }; });
    ok(!r.hasBtns && !/Group/.test(r.d) && /Description/.test(r.d) && !/What it does/.test(r.d) && /Plugins/.test(r.d) && /Size/.test(r.d) && /Installed/.test(r.d) && /Version/.test(r.d), 'the detail has no move, delete or group controls and says Description, with plugins, version, size and date');
    ok(/Delete…/.test(r.mh), 'Delete is an item of the row menu'); ok(await pg.evaluate(() => !document.querySelector('[data-act=modMove]')), 'no up or down buttons on the rows'); }
  console.log('errors', errs); await b.close(); process.exit(errs.length || fails.length ? 1 : 0);
})();
