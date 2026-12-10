/* SPDX-License-Identifier: GPL-3.0-only */
const gj = (p, o = {}) => ({ p, total: 100, start: Date.now() - 12000, tot: 40, ...o });
const gxb = (id, o) => xbar(id, { still: true, ...o }).html();
let galBarT = null;
A.galBarGo = () => { clearInterval(galBarT); const b = xbar('gal-live', { label: 'Installing mods', noun: 'mods', total: 60, done: 0, skipped: 0, failed: 0, start: Date.now(), still: false, rate: undefined }); b.o.rate = undefined; b.rate = null; b.samples = []; b.start = Date.now(); b.update({ done: 0 }); let n = 0; galBarT = setInterval(() => { n++; const r = Math.random(); b.update(r < .08 ? { failed: b.failed + 1 } : r < .2 ? { skipped: b.skipped + 1 } : { done: b.done + 1 }); if (b.done + b.skipped + b.failed >= 60) clearInterval(galBarT); }, 250); };
G.section('Progress', [
  { label: 'THE bar (xbar): done only', block: true, html: () => gxb('g1', { label: 'Installing mods', noun: 'mods', total: 120, done: 48, elapsed: 83, eta: 120 }), opts: "xbar(id, { label, noun, total, done, skipped, failed, rate?, meta? }).html() / .update({ done, skipped, failed })" },
  { label: 'xbar: skipped and failed (legend)', block: true, html: () => gxb('g2', { label: 'Downloading', noun: 'files', total: 80, done: 50, skipped: 6, failed: 3, elapsed: 214, eta: 95 }) },
  { label: 'xbar: finished with a failure', block: true, html: () => gxb('g3', { label: 'Rebuild', total: 40, done: 38, failed: 2, elapsed: 61, eta: 0, meta: ['count', 'pct', 'elapsed'] }) },
  { label: 'xbar: bare (in a list or header)', block: true, html: () => gxb('g4', { total: 100, done: 60, skipped: 10, bare: true }) },
  { label: 'xbar: live demo (rate estimated from updates)', block: true, html: () => `<div style="width:100%">${xbar('gal-live', { label: 'Installing mods', noun: 'mods', total: 60 }).html()}<div style="height:10px"></div>${btn('Start demo', { k: 'sec', cls: 'sm', verb: 'run', act: 'galBarGo' })}</div>`, opts: 'update() calls feed a moving average; no rate is passed', note: 'Press Start: segments grow, skips and failures show in the legend, the ETA settles as updates arrive.' },

  { label: 'old: jbar: idle / 0 %', block: true, html: () => jbar(gj(0), 'Not started', '', null, { still: true }) },
  { label: 'jbar: running (elapsed, percent, left)', block: true, html: () => jbar(gj(.42), 'Step 2 of 5 · Terrain'), opts: 'jbar(job, stepText, cls, counts, opts)' },
  { label: 'jbar: N of M with counts', block: true, html: () => jbar(gj(.6, { segs: [['ok', 54], ['hitch', 6]] }), '<b>54</b> of 100 installed', '', [['ok', 54, 'Installed', 'ok'], ['box', 40, 'Not installed']], { still: true }) },
  { label: 'jbar: done', block: true, html: () => jbar(gj(1), 'Done', '', null, { still: true }) },
  { label: 'jbar: incomplete (hatched remainder = finished but missing)', block: true, html: () => jbar({ p: .92, total: 148, segs: [['ok', 136]] }, '', '', null, { bare: true, still: true, incomplete: true }), opts: 'opts.incomplete', note: 'Hatching is only for finished-but-missing. Pending work is a plain bar.' },
  { label: 'jbar: failed share', block: true, html: () => jbar(gj(.7, { failed: 12 }), '<b>58</b> of 100 · 12 failed', '', null, { still: true }) },
  { label: 'jbar: bare (in lists)', block: true, html: () => jbar({ p: .5, total: 100, segs: [['ok', 50]] }, '', '', null, { bare: true, still: true }) },
  { label: 'simple bar (pbar)', block: true, html: () => pbar(.3) + `<div style="height:8px"></div>` + pbar(.8, 'warn') + `<div style="height:8px"></div>` + pbar(0, 'ind'), opts: "pbar(p, 'warn' | 'ind')" },
  { label: 'segment bar (group header)', block: true, oneOff: 'collection group headers', html: () => segbar([['ok', 30, 'Installed'], ['ready', 20, 'Not installed'], ['fail', 4, 'Failed']], 90) }
], { group: 'Basics', desc: 'The shared bar (xbar) first; the older jbar, pbar and segbar follow, to be replaced by it.' });
