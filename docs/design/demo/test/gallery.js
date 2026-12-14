// SPDX-License-Identifier: GPL-3.0-only
// usage: node test/gallery.js — components.html draws every section from the real component functions without errors, at 1280 and 1100, and its live parts respond
const { chromium } = require('playwright'); const path = require('path');
const fails = []; const ok = (c, m) => { console.log(c ? 'ok  ' : 'FAIL', m); if (!c) fails.push(m); };
(async () => {
  const b = await chromium.launch(); const errs = [];
  for (const W of [1280, 1100]) {
    const pg = await b.newPage({ viewport: { width: W, height: 900 } }); pg.on('pageerror', e => errs.push(e.message));
    await pg.goto('file://' + path.resolve(__dirname, '../components.html')); await pg.waitForTimeout(500);
    const n = await pg.evaluate(() => ({ secs: document.querySelectorAll('.gsec').length, vars: document.querySelectorAll('.gvar').length, empty: [...document.querySelectorAll('.gvar .gv')].filter(e => !e.textContent.trim() && !e.querySelector('svg,input,.pb,.sw')).length, over: [...document.querySelectorAll('.gvar')].filter(e => e.scrollWidth > e.clientWidth + 1).length }));
    ok(n.secs >= 8 && n.vars >= 50, `${W}: ${n.secs} sections, ${n.vars} variants`);
    ok(n.empty === 0, `${W}: no empty variant`);
    ok(n.over === 0, `${W}: no variant card overflows`);
    /* the floating action bar never wraps its text and never spills out of its cell */
    const ab = await pg.evaluate(() => [...document.querySelectorAll('.abar:not(.wizm .abar)')].filter(a => a.querySelector('.note')).map(a => { const t = a.querySelector('.note > span') || a.querySelector('.note'), lh = parseFloat(getComputedStyle(t).lineHeight) || 20, r = a.getBoundingClientRect(), c = a.parentElement.getBoundingClientRect(); return { lines: Math.round(t.getBoundingClientRect().height / lh), out: r.right > c.right + 1 || r.left < c.left - 1 }; }));
    ok(ab.length >= 1 && ab.every(x => x.lines <= 1 && !x.out), `${W}: the action bar text stays on one line inside its cell ${JSON.stringify(ab)}`);
    await pg.click('[data-variant="overflow menu (⋮), live"] [data-act=pmenu]'); await pg.waitForTimeout(250);
    ok(await pg.evaluate(() => !!document.querySelector('.menu')), `${W}: the live ⋮ menu opens`);
    await pg.close();
  }
  /* at 860 too: the action bar text stays on one line */
  { const pg = await b.newPage({ viewport: { width: 860, height: 900 } }); pg.on('pageerror', e => errs.push(e.message));
    await pg.goto('file://' + path.resolve(__dirname, '../components.html')); await pg.waitForTimeout(500);
    const ab = await pg.evaluate(() => [...document.querySelectorAll('.abar:not(.wizm .abar)')].filter(a => a.querySelector('.note')).map(a => { const t = a.querySelector('.note > span'), r = a.getBoundingClientRect(), c = a.parentElement.getBoundingClientRect(); return { lines: Math.round(t.getBoundingClientRect().height / (parseFloat(getComputedStyle(t).lineHeight) || 20)), out: r.right > c.right + 1 || r.left < c.left - 1 }; }));
    ok(ab.length >= 1 && ab.every(x => x.lines <= 1 && !x.out), `860: the action bar text stays on one line inside its cell ${JSON.stringify(ab)}`); await pg.close(); }
  /* live drag and drop in list A: onto the empty group, then onto a folded group's header */
  {
    const pg = await b.newPage({ viewport: { width: 1280, height: 1000 } }); pg.on('pageerror', e => errs.push(e.message));
    await pg.goto('file://' + path.resolve(__dirname, '../components.html')); await pg.waitForTimeout(500);
    const mod = await pg.evaluate(() => document.querySelector('.mrow[data-mod] .grip').closest('.mrow').dataset.mod);
    const grip = pg.locator(`#list-row-approved-a .mrow[data-mod="${mod}"] .grip`); await grip.scrollIntoViewIfNeeded(); const gb = await grip.boundingBox();
    await pg.mouse.move(gb.x + 6, gb.y + 6); await pg.mouse.down(); await pg.mouse.move(gb.x + 20, gb.y + 20, { steps: 3 });
    const slot = pg.locator('[data-dslot="gal-empty"]').first(); await slot.scrollIntoViewIfNeeded(); const sb = await slot.boundingBox();
    await pg.mouse.move(sb.x + sb.width / 2, sb.y + sb.height / 2, { steps: 8 }); await pg.waitForTimeout(250);
    ok(await pg.evaluate(() => document.querySelector('[data-dslot="gal-empty"]').classList.contains('dt')), 'gallery drag: the empty group slot lights up');
    await pg.mouse.up(); await pg.waitForTimeout(300);
    ok(await pg.evaluate(m => P().mods.find(x => x.id === m).g === 'gal-empty', mod), 'gallery drag: the mod landed in the empty group');
    const mod2 = await pg.evaluate(() => [...document.querySelectorAll('.mrow[data-mod]')].find(r => r.querySelector('.grip') && !r.closest('[data-groupcard=gal-empty]')).dataset.mod);
    await pg.evaluate(() => { P().groups.find(g => g.id === 'gal-empty').open = false; render(); }); await pg.waitForTimeout(300);
    const g2 = pg.locator(`#list-row-approved-a .mrow[data-mod="${mod2}"] .grip`); await g2.scrollIntoViewIfNeeded(); const b2 = await g2.boundingBox();
    await pg.mouse.move(b2.x + 6, b2.y + 6); await pg.mouse.down(); await pg.mouse.move(b2.x + 20, b2.y + 20, { steps: 3 });
    const hd = pg.locator('[data-groupcard="gal-empty"] .sech').first(); await hd.scrollIntoViewIfNeeded(); const hb = await hd.boundingBox();
    await pg.mouse.move(hb.x + hb.width / 2, hb.y + hb.height / 2, { steps: 8 }); await pg.waitForTimeout(250); await pg.mouse.up(); await pg.waitForTimeout(300);
    ok(await pg.evaluate(m => P().mods.find(x => x.id === m).g === 'gal-empty', mod2), 'gallery drag: dropping on a folded group header appends');
    await pg.close();
  }
  { const pg = await b.newPage({ viewport: { width: 1280, height: 900 } }); pg.on('pageerror', e => errs.push(e.message));
    await pg.goto('file://' + path.resolve(__dirname, '../components.html')); await pg.waitForTimeout(400);
    await pg.evaluate(() => A.galBarGo()); await pg.waitForTimeout(2600);
    const t = await pg.evaluate(() => document.querySelector('[data-xbar="gal-live"]').textContent);
    ok(/left|almost|estimating/.test(t) && /Mod \d+ of 60/.test(t), 'xbar live: item and time left appear after updates'); await pg.close(); }
  { const pg = await b.newPage({ viewport: { width: 1280, height: 900 } }); pg.on('pageerror', e => errs.push(e.message));
    await pg.goto('file://' + path.resolve(__dirname, '../components.html')); await pg.waitForTimeout(400);
    ok(!(await pg.evaluate(() => /Mod sites?\b/.test(document.body.innerText))), 'no row or list says "Mod site"');
    const s = await pg.evaluate(() => [siteName('https://mod.pub/mods/29'), siteName('https://www.nexusmods.com/x'), siteName('https://sub.github.com/a'), siteName('https://example.com/f')].join('|'));
    ok(s === 'mod.pub|Nexus Mods|GitHub|example.com', 'siteName maps known hosts and falls back to the bare host (' + s + ')');
    const names = await pg.evaluate(() => mlBeautiful().mods.filter(m => /^Gear Checklist|^Unfound Loot/.test(m.name)).map(m => m.name + ':' + siteName(m.url)).sort().join('|'));
    ok(names === 'Gear Checklist:mod.pub|Unfound Loot:mod.pub', 'the demo data has mod.pub entries (' + names + ')'); await pg.close(); }
  { const pg = await b.newPage({ viewport: { width: 1280, height: 900 } }); await pg.goto('file://' + path.resolve(__dirname, '../components.html')); await pg.waitForTimeout(400);
    const r = await pg.evaluate(() => {
      const bad = [], right = e => Math.round(e.getBoundingClientRect().right);
      document.querySelectorAll('.pl-head, .sec.grp > .sech').forEach(() => {});
      const lists = new Set([...document.querySelectorAll('.pl-head .cnt, .sec.grp > .sech .cnt')].map(c => c.closest('.gal-var, .gmock, .pl-list, .rows-wrap') || c.parentElement.parentElement.parentElement.parentElement));
      let n = 0;
      lists.forEach(l => { const e = [...l.querySelectorAll('.pl-head .cnt, .sec.grp > .sech .cnt')].map(right); if (e.length > 1) { n++; if (new Set(e).size > 1) bad.push(e.join(',')); } });
      return { bad, n };
    });
    ok(r.bad.length === 0 && r.n > 0, 'group-header count chips share one right edge within each list (' + r.n + ' lists, bad: ' + r.bad.join(' / ') + ')'); await pg.close(); }
  { const pg = await b.newPage({ viewport: { width: 1280, height: 900 } }); await pg.goto('file://' + path.resolve(__dirname, '../components.html')); await pg.waitForTimeout(400);
    const o = await pg.evaluate(() => [...new Set([...document.querySelectorAll('.pl-head .cnt, .sec.grp > .sech .cnt')].filter(c => !c.closest('.gmock')).map(c => Math.round(c.closest('.pl-head, .sech').getBoundingClientRect().right - c.getBoundingClientRect().right)))]);
    ok(o.length === 1, 'every unscaled group header puts its count chip at the same distance from the right edge (' + o.join(',') + ')'); await pg.close(); }
  console.log('errors', errs); await b.close(); process.exit(errs.length || fails.length ? 1 : 0);
})();
