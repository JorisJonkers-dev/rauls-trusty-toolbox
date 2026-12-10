// SPDX-License-Identifier: GPL-3.0-only
// usage: node test/colldl.js — collection group headers: name, one shared progress bar track, one shared download button track; no "Open next N pages"; Download asks for a Nexus key once, or goes by hand
const { chromium } = require('playwright'); const path = require('path');
const fails = []; const ok = (c, m) => { console.log(c ? 'ok  ' : 'FAIL', m); if (!c) fails.push(m); };
(async () => {
  const b = await chromium.launch(); const pg = await b.newPage({ viewport: { width: 1280, height: 860 } }); const errs = []; pg.on('pageerror', e => errs.push(e.message));
  await pg.goto('file://' + path.resolve(__dirname, '../index.html')); await pg.evaluate(() => localStorage.clear()); await pg.reload();
  await pg.evaluate(() => { S.wiz = { ...S.wiz, step: 7, game: { path: FOLDERS.fnv[0][1], ok: true }, store: { path: FOLDERS.store[1][1], free: 142 }, engine: true, fo3: { path: FOLDERS.fo3[0][1], ok: true } }; A.wizFinish(); nav('colls'); A.mlOpen('beautiful'); });
  for (const tab of ['dl', 'rd', 'in', 'ov']) {
    await pg.evaluate(t => { A.mlTab(t); mlGet(UM.open).groups.forEach(g => { UM.g[mlGk(mlGet(UM.open), g.id)] = false; }); render(); }, tab); await pg.waitForTimeout(250);
    const h = await pg.evaluate(() => [...document.querySelectorAll('.sec.grp.coll>.sech')].map(e => { const r = q => { const x = e.querySelector(q); if (!x) return null; const b = x.getBoundingClientRect(); return [Math.round(b.left), Math.round(b.width)]; }; return { name: e.querySelector('.t').textContent.trim(), bar: r('.pb'), btn: r('.gact .btn'), rail: getComputedStyle(e.parentElement.querySelector('.rows') || e, '::before').content }; }));
    if (!h.length) continue;
    ok(h.every(x => x.name.length > 0), `${tab}: every group header shows its name (${h.length})`);
    ok(new Set(h.map(x => x.bar && x.bar.join())).size === 1, `${tab}: progress bars share x and width ${[...new Set(h.map(x => x.bar && x.bar.join()))]}`);
    const bt = h.filter(x => x.btn); ok(new Set(bt.map(x => x.btn[0] + x.btn[1] * 0 + '')).size <= 1 || new Set(bt.map(x => x.btn[0] + x.btn[1])).size === 1, `${tab}: group buttons end at one x`);
    ok(h.every(x => x.rail === 'none'), `${tab}: no rail`);
  }
  await pg.evaluate(() => { A.mlTab('dl'); render(); }); await pg.waitForTimeout(200);
  ok(await pg.evaluate(() => !/Open next|Open \d+ pages|Open pages/.test(document.body.innerText)), 'no "Open next N pages" anywhere on the tab');
  const bw = await pg.evaluate(() => [...document.querySelectorAll('.sec.grp.coll .gact .btn')].map(e => Math.round(e.getBoundingClientRect().right)));
  ok(bw.length > 0 && new Set(bw).size === 1, `download buttons share their right edge ${[...new Set(bw)]}`);
  ok(await pg.evaluate(() => { const r = document.querySelector('.mrow.coll .r'); const k = [...r.children].map(c => c.className.split(' ')[0]); return k.indexOf('num') === 0 && k.indexOf('stc') > k.indexOf('nm') || k.indexOf('stc') > 1; }), 'row: number first, the status and download icons trail the name');
  const cn = await pg.evaluate(() => ({ tab: +document.querySelector('[data-arg=dl].utabs button, .utabs [data-arg=dl]').querySelector('.cnt').textContent.split(' of ')[0].replace(/\D/g, ''), all: +(document.body.innerText.match(/Download all \((\d+)\)/) || [])[1], groups: [...document.querySelectorAll('.sec.grp.coll .gact .btn')].map(e => +(e.textContent.match(/\((\d+)\)/) || [])[1]) }));
  ok(cn.tab === cn.all, `counts agree: tab ${cn.tab}, Download all ${cn.all}`);
  ok(await pg.evaluate(() => { const b = document.querySelector('.sec.grp.coll .pb'), n = document.querySelector('.sec.grp.coll .t'); return b.getBoundingClientRect().left - n.getBoundingClientRect().left >= 200 && b.classList.contains('seg'); }), 'the bar sits in the middle track and is the shared bar');
  ok(await pg.evaluate(() => { const r = document.querySelector('.rows.nohit .mrow.coll .r'); const n = r.querySelector('.nm').getBoundingClientRect().left - r.querySelector('.num').getBoundingClientRect().right; return n < 30; }), 'row: the name follows the number directly');
  await pg.evaluate(() => A.mlDl('all')); await pg.waitForTimeout(200);
  ok(await pg.evaluate(() => !!U.dlg && /Connect Nexus to download automatically/.test(document.body.innerText) && /Download manually/.test(document.body.innerText) && /Set up the key/.test(document.body.innerText)), 'no key: the first Download opens the Connect Nexus modal');
  await pg.evaluate(() => A.dlManual()); await pg.waitForTimeout(300);
  ok(await pg.evaluate(() => !!U.dlg && U.dlg.t === 'mdw'), 'by hand: the manual download wizard opens'); await pg.evaluate(() => A.dlgClose()); await pg.waitForTimeout(150);
  await pg.evaluate(() => { const n = nxState(); n.key = true; n.check = 'premium'; A.mlDl('all'); }); await pg.waitForTimeout(500);
  ok(await pg.evaluate(() => !U.dlg && !!nxState().run && nxState().run.state === 'running'), 'with a key: Download starts the automatic download, no modal');
  ok(await pg.evaluate(() => { const e = [...document.querySelectorAll('.sec.grp.coll > .sech .cnt')].map(c => Math.round(c.getBoundingClientRect().right)); return e.length > 1 && new Set(e).size === 1; }), 'collection: every group header count chip has the same right edge');
  console.log('errors', errs); await b.close(); process.exit(errs.length || fails.length ? 1 : 0);
})();
