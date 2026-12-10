/* SPDX-License-Identifier: GPL-3.0-only */
/* 12. pages with more than one implementation: each version drawn as a whole window, at 1280 and at 860.
   "Without the proposal" takes the page out of PROP_PAGES while it draws; named layers are drawn by putting their function in PAGES. */
{
  const apPage = (page, layer, w) => {
    const keepP = [...PROP_PAGES], keepF = PAGES[page];
    if (layer === 'base') PROP_PAGES.splice(0, PROP_PAGES.length, ...PROP_PAGES.filter(x => x !== page));
    else if (typeof layer === 'function') PAGES[page] = layer;
    try { return G.shell((S, U) => { U.page = page; if (page === 'colls') UM.open = null; }, { w, h: 720 }); } finally { PROP_PAGES.splice(0, PROP_PAGES.length, ...keepP); PAGES[page] = keepF; }
  };
  /* compare two versions by their page body only: clocks and ids aside, equal markup means nothing to choose */
  const body = (page, layer) => { const h = apPage(page, layer, 1280), d = new DOMParser().parseFromString(h, 'text/html'), m = d.querySelector('.mscroll'); return (m ? m.innerHTML : h).replace(/\d+(\.\d+)? ?(s|ms|min|%)\b/g, ''); };
  const NAMES = { colls: 'Collections', mods: 'Installed', vers: 'Versions', bench: 'Benchmarks', pics: 'Side by side', stab: 'Stability tests', load: 'Load order', far: 'LOD', farset: 'LOD settings', ttw: 'Tale of Two Wastelands', system: 'System', doctor: 'Doctor', game: 'Game settings', settings: 'Settings' };
  const LAYERS = {
    bench: [['Without the proposal', 'base'], ['Second layout (benchPage2)', () => benchPage2()], ['Third layout (benchV2)', () => benchV2()], ['Current (benchV3)', 'cur']],
    pics: [['Without the proposal', 'base'], ['Second layout (picsPage2)', () => picsPage2()], ['Current (picsV3)', 'cur']]
  };
  const C = ['1280 window', '860 window'];
  Object.keys(NAMES).forEach(page => {
    /* decided: the Installed page is option A (page actions in the bar at the bottom); the proposal version is gone */
    const layers = page === 'mods' ? [['Installed page (approved)', 'cur']] : LAYERS[page] || [['Without the proposal', 'base'], ['Current (with the proposal)', 'cur']];
    let differ = true;
    try { const seen = layers.map(l => body(page, l[1])); differ = new Set(seen).size > 1; } catch (e) { differ = true; }
    if (page === 'mods') differ = true;
    if (!differ) { AP.skipped.push(NAMES[page] + ' (' + page + ')'); return; }
    AP.add({ id: 'page-' + page, title: 'Page: ' + NAMES[page], use: page === 'mods' ? 'The Installed page. Decided: option A, the version without the proposal (page actions in the bar at the bottom), built on the one list row.' : `The ${NAMES[page]} page exists in ${layers.length} versions; the app shows the last one.`, approved: page === 'mods' ? 'A' : undefined, configs: C, layout: 'rows', fit: 0,
      options: layers.map(([name, layer]) => ({ name, r: { [C[0]]: () => apPage(page, layer, 1280), [C[1]]: () => apPage(page, layer, 860) } })) });
  });
}
apStart();
