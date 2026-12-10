/* SPDX-License-Identifier: GPL-3.0-only */
const gj = (p, o = {}) => ({ p, total: 100, start: Date.now() - 12000, tot: 40, ...o });
G.section('Progress', [
  { label: 'jbar: idle / 0 %', block: true, html: () => jbar(gj(0), 'Not started', '', null, { still: true }) },
  { label: 'jbar: running (elapsed, percent, left)', block: true, html: () => jbar(gj(.42), 'Step 2 of 5 · Terrain'), opts: 'jbar(job, stepText, cls, counts, opts)' },
  { label: 'jbar: N of M with counts', block: true, html: () => jbar(gj(.6, { segs: [['ok', 54], ['hitch', 6]] }), '<b>54</b> of 100 installed', '', [['ok', 54, 'Installed', 'ok'], ['box', 40, 'Not installed']], { still: true }) },
  { label: 'jbar: done', block: true, html: () => jbar(gj(1), 'Done', '', null, { still: true }) },
  { label: 'jbar: incomplete (hatched remainder = finished but missing)', block: true, html: () => jbar({ p: .92, total: 148, segs: [['ok', 136]] }, '', '', null, { bare: true, still: true, incomplete: true }), opts: 'opts.incomplete', note: 'Hatching is only for finished-but-missing. Pending work is a plain bar.' },
  { label: 'jbar: failed share', block: true, html: () => jbar(gj(.7, { failed: 12 }), '<b>58</b> of 100 · 12 failed', '', null, { still: true }) },
  { label: 'jbar: bare (in lists)', block: true, html: () => jbar({ p: .5, total: 100, segs: [['ok', 50]] }, '', '', null, { bare: true, still: true }) },
  { label: 'simple bar (pbar)', block: true, html: () => pbar(.3) + `<div style="height:8px"></div>` + pbar(.8, 'warn') + `<div style="height:8px"></div>` + pbar(0, 'ind'), opts: "pbar(p, 'warn' | 'ind')" },
  { label: 'segment bar (group header)', block: true, oneOff: 'collection group headers', html: () => segbar([['ok', 30, 'Installed'], ['ready', 20, 'Not installed'], ['fail', 4, 'Failed']], 90) }
], { group: 'Basics', desc: 'One progress component (jbar) with variants; pbar and segbar are simpler relatives that could merge into it.' });
