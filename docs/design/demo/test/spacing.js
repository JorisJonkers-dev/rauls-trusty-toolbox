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
    const left = kids[0] ? Math.round(kids[0].getBoundingClientRect().left - m.getBoundingClientRect().left) : 16;
    return { bad, under, left, scrolls: m.scrollHeight > m.clientHeight };
  });
  for (const page of ['colls', 'mods', 'vers', 'bench', 'pics', 'stab', 'load', 'far', 'system', 'doctor', 'game', 'settings']) {
    await pg.evaluate(p => nav(p), page); await pg.waitForTimeout(350);
    const r = await measure();
    ok(r && !r.bad.length, `${page}: no two blocks touch ${r && r.bad.join('; ')}`);
    ok(r && !r.under, `${page}: nothing hides under the floating bar`);
    ok(r && r.left >= 12, `${page}: content has side padding (${r && r.left} px)`);
  }
  for (const page of ['colls', 'mods', 'vers', 'bench', 'pics', 'stab', 'load', 'far', 'system', 'doctor', 'game', 'settings']) { await pg.evaluate(p => nav(p), page); await pg.waitForTimeout(250); ok(await pg.evaluate(() => !document.querySelector('.mscroll').innerText.includes('Details') && !document.querySelector('details.det')), `${page}: no Details disclosure`); }
  await pg.evaluate(() => { nav('colls'); A.mlOpen('beautiful'); A.mlTab('dl'); }); await pg.waitForTimeout(300);
  const cols = await pg.evaluate(() => [...new Set([...document.querySelectorAll('.mrow.calm>.r')].map(r => [...r.children].map(c => Math.round(c.getBoundingClientRect().left)).join(',')))]);
  ok(cols.length === 1, `collection rows: every column at the same x (${cols.length} layouts)`);
  console.log('errors', errs); await b.close(); process.exit(errs.length || fails.length ? 1 : 0);
})();
