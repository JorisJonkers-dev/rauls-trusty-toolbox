/* SPDX-License-Identifier: GPL-3.0-only */
/* the manual download wizard, every step and state; the dialog is the real mdwDlg drawn from a fixed model */
const mdwGal = (o = {}) => {
  const L = mlBeautiful(), keep = UM.mw[L.id], ids = L.mods.filter(m => m.on).slice(20, 32).map(m => m.id);
  const st = Object.fromEntries(ids.map((id, i) => [id, i < (o.done || 0) ? 'done' : 'pending']));
  (o.skip || []).forEach(i => { st[ids[i]] = 'skipped'; });
  if (o.state) st[ids[o.i]] = o.state;
  UM.mw[L.id] = { ids, st, wrong: o.state === 'wrong' ? { [ids[o.i]]: 'nmc-texture-pack-1.2.7z: this is v1.2, the collection needs v1.3' } : {}, tries: {}, i: o.i || 0, step: o.step || 'mod', folder: 0 };
  try { return galDlg({ t: 'mdw', list: L.id }); } finally { if (keep) UM.mw[L.id] = keep; else delete UM.mw[L.id]; }
};
G.section('Manual download wizard', [
  { label: 'step 1: intro (the watched folder, with a pencil to change it)', wide: true, block: true, html: () => mdwGal({ step: 'intro' }), opts: 'mdwDlg: intro' },
  { label: 'step 2: a mod, not opened yet', wide: true, block: true, html: () => mdwGal({ i: 2, done: 2 }), opts: 'state: pending' },
  { label: 'step 2: waiting for the file (Watching Downloads…)', wide: true, block: true, html: () => mdwGal({ i: 2, done: 2, state: 'waiting' }), opts: 'state: waiting' },
  { label: 'step 2: file detected (moves on by itself)', wide: true, block: true, html: () => mdwGal({ i: 2, done: 2, state: 'found' }), opts: 'state: found' },
  { label: 'step 2: wrong file detected (warning)', wide: true, block: true, html: () => mdwGal({ i: 2, done: 2, state: 'wrong' }), opts: 'state: wrong' },
  { label: 'step 2: skipped', wide: true, block: true, html: () => mdwGal({ i: 3, done: 3, skip: [], state: 'skipped' }), opts: 'state: skipped' },
  { label: 'step 3: done, with skipped mods listed', wide: true, block: true, html: () => mdwGal({ step: 'done', done: 10, skip: [10, 11] }), opts: 'mdwDlg: done' },
  { label: 'entry: the count chip and the one wizard button', wide: true, block: true, html: () => { const L = mlBeautiful(); return mdwBar(L, mlCounts(L, P())); }, opts: 'mdwBar(L, c)' }
]);
