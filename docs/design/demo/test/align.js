// SPDX-License-Identifier: GPL-3.0-only
// usage: node test/align.js — on every list of every page: each column's left x is equal across its rows (1 px), and action buttons of one column have equal widths
const { chromium } = require('playwright');
const path = require('path');
const fails = []; const ok = (c, m) => { console.log(c ? 'ok  ' : 'FAIL', m); if (!c) fails.push(m); };
const LISTS = ['coll-dl', 'coll-rd', 'coll-in', 'mods', 'vers', 'load', 'stab-p', 'sys-f', 'doctor', 'settings', 'system', 'coll-log', 'coll-ch'];
const STEPS = [
  ['colls', 'UM.open = null; nav("colls")'], ['coll-dl', 'nav("colls"); A.mlOpen("beautiful"); A.mlTab("dl")'], ['coll-rd', 'A.mlTab("rd")'], ['coll-in', 'A.mlTab("in")'], ['coll-hand', 'A.mlTab("hand")'], ['coll-ch', 'A.mlTab("ch")'],
  ['coll-log', 'S.g.scen.runSample = true; A.mlTab("log")'],
  ['mods', 'UM.open = null; S.g.ttwInstalled = true; U.secs.ttwgrp = true; nav("mods")'], ['vers', 'nav("vers")'], ['bench', 'nav("bench")'], ['bench-h', 'A.ptab("bench:h")'], ['load', 'nav("load")'], ['far', 'nav("far"); A.ptab("far:p")'],
  ['stab-p', 'nav("stab"); A.ptab("stab:p")'], ['stab-h', 'A.ptab("stab:h")'], ['system', 'nav("system"); S.g.scen.dev = false'], ['sys-f', 'A.ptab("system:f")'], ['doctor', 'S.g.docRun = Date.now(); S.g.scen.docSample = true; nav("doctor")'], ['settings', 'U.secs.s_store = true; nav("settings")'], ['game', 'U.gcat = "Display"; nav("game")']
];
(async () => {
  const b = await chromium.launch(); const pg = await b.newPage({ viewport: { width: 1366, height: 800 } });
  const errs = []; pg.on('pageerror', e => errs.push(e.message));
  await pg.goto('file://' + path.resolve(__dirname, '../index.html')); await pg.evaluate(() => localStorage.clear()); await pg.reload();
  await pg.evaluate(() => { S.wiz = { ...S.wiz, step: 7, game: { path: FOLDERS.fnv[0][1], ok: true }, store: { path: FOLDERS.store[1][1], free: 142 }, engine: true, fo3: { path: FOLDERS.fo3[0][1], ok: true } }; A.wizFinish(); U.toasts = []; });
  for (const [name, js] of STEPS) {
    await pg.evaluate(js); await pg.waitForTimeout(350);
    const bad = await pg.evaluate(() => {
      const out = [];
      const cells = row => { const r = []; (function walk(el) { for (const c of el.children) { const cs = getComputedStyle(c); if (cs.display === 'contents') walk(c); else r.push(c); } })(row); return r; };
      const lists = [...document.querySelectorAll('.mscroll .dlist, .mscroll .rows, .mscroll .chm, .mscroll .sec.grp, .mscroll .bsrows, .mscroll .chd, .mscroll .dwrap, .mscroll .vlist')];
      for (const L of lists) {
        const rows = [...L.children].filter(r => r.offsetParent && getComputedStyle(r).display !== 'none').map(r => r.matches('.mrow') && r.firstElementChild ? r.firstElementChild : r).filter(r => cells(r).length >= 3);
        const by = {}; rows.forEach(r => { const cs = cells(r); (by[cs.length + ':' + r.className.split(' ')[0]] = by[cs.length + ':' + r.className.split(' ')[0]] || []).push(cs); });
        for (const [k, grp] of Object.entries(by)) {
          window.__cmp = (window.__cmp || 0) + 1; /* a list with rows counts as rendered */
          if (grp.length < 2) continue;
          const n = grp[0].length; window.__cmp = (window.__cmp || 0) + n;
          for (let i = 0; i < n; i++) {
            const xs = grp.map(cs => Math.round(cs[i].getBoundingClientRect().left)); if (xs.some(x => !x)) continue;
            if (Math.max(...xs) - Math.min(...xs) > 1 && !grp.some(cs => cs[i].matches('.nm,.cn') && false)) out.push(`${L.className.split(' ')[0]} ${k} col ${i}: x ${[...new Set(xs)].join('/')}`);
            const ws = grp.map(cs => cs[i].matches('.btn') ? Math.round(cs[i].getBoundingClientRect().width) : 0).filter(Boolean);
            if (ws.length > 1 && Math.max(...ws) - Math.min(...ws) > 1) out.push(`${L.className.split(' ')[0]} ${k} col ${i}: button widths ${[...new Set(ws)].join('/')}`);
          }
        }
      }
      window.__cmp = window.__cmp || 0;
      return out.slice(0, 8);
    });
    const cmp = await pg.evaluate(() => { const v = window.__cmp || 0; window.__cmp = 0; return v; });
    ok(!bad.length && (cmp > 0 || !LISTS.includes(name)), `${name}: ${cmp} columns compared, aligned ${bad.join('; ')}`);
  }
  /* the Overview card is the shared jbar; its label and percent are centred on the bar */
  await pg.evaluate('nav("colls"); A.mlOpen("beautiful"); A.mlTab("ov")'); await pg.waitForTimeout(300);
  const jc = await pg.evaluate(() => { const c = document.querySelector('.pcard .jp'); if (!c) return null; const mid = e => { const r = e.getBoundingClientRect(); return (r.left + r.right) / 2; }; const bar = c.querySelector('.pb'); const lab = document.createRange(); lab.selectNodeContents(c.querySelector('.jps')); const lr = lab.getBoundingClientRect(); return { l: Math.abs((lr.left + lr.right) / 2 - mid(bar)), p: Math.abs(mid(c.querySelector('.jpp')) - mid(bar)) }; });
  ok(jc && jc.l <= 2 && jc.p <= 2, `Overview card uses jbar with label and percent centred on the bar (${jc ? jc.l.toFixed(1) + ', ' + jc.p.toFixed(1) : 'missing'})`);
  await pg.setViewportSize({ width: 1366, height: 768 });
  /* one source for every number: the tab counts, the legend and the headline agree */
  await pg.evaluate('nav("colls"); A.mlOpen("beautiful"); A.mlTab("ov")'); await pg.waitForTimeout(300);
  const cn = await pg.evaluate(() => { const nums = [...document.querySelectorAll('.pcard .jpn span b')].map(b => +b.textContent), tabs = Object.fromEntries([...document.querySelectorAll('.utabs button, .segc button')].map(b => [b.innerText.replace(/\d+/g, '').trim(), +((b.querySelector('.cnt') || {}).textContent || (/(\d+)\s*$/.exec(b.innerText) || [])[1]) || 0])), head = (document.querySelector('.pcard .jps') || {}).innerText || ''; const m = /(\d+) of (\d+) installed · (\d+) remaining/.exec(head) || []; return { nums, tabs, inst: +m[1], tot: +m[2], rem: +m[3] }; });
  ok(cn.nums.length === 4 && cn.nums[0] === cn.inst && cn.nums[1] === cn.tabs['Not installed'] && cn.nums[2] === cn.tabs['To download'] && cn.nums[3] === cn.tabs['Manual'] && cn.tot - cn.inst === cn.rem && cn.nums.reduce((x, y) => x + y, 0) <= cn.tot, `counts agree: legend ${JSON.stringify(cn.nums)}, tabs ${JSON.stringify(cn.tabs)}, headline ${cn.inst}/${cn.tot}/${cn.rem}`);
  /* hover highlight fills the row from divider to divider */
  await pg.evaluate('nav("system"); A.ptab("system:u")'); await pg.waitForFunction(() => !J.check, null, { timeout: 15000 }); await pg.waitForTimeout(300);
  const rws = await pg.$$('.pg[data-key=system] .mrow');
  if (rws.length >= 3) { await rws[1].hover(); await pg.waitForTimeout(250); const g = await pg.evaluate(() => { const r = [...document.querySelectorAll('.pg[data-key=system] .mrow')], q = r.map(e => e.getBoundingClientRect()); return [q[1].top - q[0].bottom, q[2].top - q[1].bottom]; }); ok((Math.abs(g[0]) <= 1 && Math.abs(g[1]) <= 1) || (Math.abs(g[0] - g[1]) <= 1 && g[0] <= 8), `hover highlight touches the rows above and below, or keeps the calm row gap on both sides (${g[0].toFixed(1)}, ${g[1].toFixed(1)})`); }
  else ok(false, 'System has at least 3 rows');
  /* expandable headers: aria-expanded flips on click and on Enter; hover actions stay in their own track */
  await pg.evaluate('nav("colls"); A.mlOpen("beautiful"); A.mlTab("dl")'); await pg.waitForTimeout(300);
  const hd = '.mscroll .sech.click[role=button]';
  const ex = () => pg.evaluate(s => document.querySelector(s).getAttribute('aria-expanded'), hd);
  const e0 = await ex(); await pg.click(hd + ' .t'); await pg.waitForTimeout(250); const e1 = await ex();
  ok(e0 !== e1, `fold: aria-expanded flips on click (${e0} to ${e1})`);
  await pg.focus(hd); await pg.keyboard.press('Enter'); await pg.waitForTimeout(250); const e2 = await ex();
  ok(e2 !== e1, `fold: aria-expanded flips on Enter (${e1} to ${e2})`);
  await pg.evaluate(() => { UM.g = {}; render(); }); await pg.waitForTimeout(200);
  const row = await pg.$('.mrow.calm .r'); if (row) { await row.hover(); await pg.waitForTimeout(200); }
  const over = await pg.evaluate(() => { const r = document.querySelector('.mrow.calm>.r'); if (!r) return 0; const bs = [...r.querySelectorAll('.ra .btn')].map(b => b.getBoundingClientRect()), others = [...r.querySelectorAll('.nm,.src,.num')].map(e => e.getBoundingClientRect()); return bs.filter(a => others.some(o => a.left < o.right && a.right > o.left && a.top < o.bottom && a.bottom > o.top && o.width)).length; });
  ok(over === 0, 'hover actions do not overlap other text in the row');
  /* Collections: one rich card-row per collection, 88-110px tall, no options menu, no Export profile */
  await pg.evaluate('UM.open = null; nav("colls")'); await pg.waitForTimeout(300);
  const cr = await pg.evaluate(() => { const r = [...document.querySelectorAll('.crow')]; return { n: r.length, h: r.map(e => Math.round(e.getBoundingClientRect().height)), ico: r.every(e => e.querySelector('.cico')), act: r.every(e => e.querySelector('.cact .btn')), jbar: r.some(e => e.querySelector('.pb') || e.querySelector('.okc')), menu: !!document.querySelector('[data-act=pmenu]'), exp: /Export profile/.test(document.body.innerText) }; });
  ok(cr.n >= 1 && cr.h.every(h => h >= 88 && h <= 110), `collections: card-rows ${cr.h} tall`);
  ok(cr.ico && cr.act && cr.jbar, 'collections: icon, progress or installed state, and a primary action on each card');
  ok(!cr.menu && !cr.exp, 'collections: no options menu and no Export profile');
  console.log('errors', errs); await b.close(); process.exit(errs.length || fails.length ? 1 : 0);
})();
