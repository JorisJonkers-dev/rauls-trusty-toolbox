/* SPDX-License-Identifier: GPL-3.0-only */
/* ===== gallery: the page shell, piece by piece, then whole pages ===== */
{
  /* every shell piece draws as a block, not in the flex row the small components use */
  const sec = (name, vs, o) => G.section(name, vs.map(v => ({ block: true, ...v })), o);
  const running = (S, U) => { U.run = { pid: S.active, start: Date.now() - 754000 }; };
  const job = (J, k, label, nav, p) => { J[k] = { start: Date.now() - 90000, dur: 300000, p, label, nav, done: () => {} }; };
  /* the redesign and the calm look of the same piece, side by side */
  const both = (label, html, o = {}) => [{ label: label + ' · redesign', html, calm: false, raw: true, ...o }, { label: label + ' · calm', html, calm: true, raw: true, ...o }];
  const top = (setup, o) => () => G.with(setup, () => G.strip(topHTML() + (U.menu ? menuHTML() : ''), { style: `grid-template-rows:auto;grid-template-columns:216px 1fr;${o && o.h ? `align-content:start;height:${o.h}px` : ''}` }));
  const side = (setup, extra) => () => G.with(setup, () => G.notes(extra || [], () => G.strip(sideHTML(), { style: 'grid-template-rows:auto;grid-template-columns:216px;width:216px' })));
  const foot = setup => () => G.with(setup, () => G.strip(footHTML(), { style: 'grid-template-rows:auto;grid-template-columns:216px 1fr' }));
  /* one page's head (the pinned bar with title or tabs and actions), as the page draws it */
  const head = (setup, keep) => () => G.with(setup, () => {
    const page = (PAGES[U.page] || PAGES.home)(), d = new DOMParser().parseFromString(page, 'text/html'), pg = d.body.firstElementChild;
    [...pg.children].forEach((c, i) => { if (i >= (keep || 2)) c.remove(); });
    return `<div class="main"><div class="mscroll gctx">${pg.outerHTML}</div></div>`;
  });

  sec('Window title bar', [
    ...both('Title bar', () => `<div class="win gwin" style="position:relative;left:auto;top:auto;transform:none;width:100%;height:auto"><div class="tbar"><span class="tbi">${ic('app', 16)}</span><span class="tbt">Raul's Toolbox</span><span class="tsp"></span><span class="wbtn">–</span><span class="wbtn">□</span><span class="wbtn">×</span></div></div>`, { wide: true })
  ], { desc: 'The desktop window frame. The app draws everything under it.' , id: 'window', group: 'Page shell' });

  sec('Top bar', [
    ...both('Idle: brand, back and forward, profile switcher closed, search, Play', top()),
    { label: 'Back and forward both available (after going back once)', html: top((S, U) => { U.page = 'mods'; HIST.cur = { page: 'mods', open: null }; HIST.back = [{ page: 'home', open: null }]; HIST.fwd = [{ page: 'colls', open: 'beautiful' }]; }), raw: true, wide: true, note: 'Browser-style history on every page: a page, or one collection inside Collections, is a place. Alt+Left / Alt+Right and the mouse’s back and forward buttons work too.' },
    { label: 'Profile switcher open', html: top((S, U) => { U.menu = { id: 'prof', anchor: 'profMenu:top' }; }, { h: 320 }), raw: true, wide: true },
    { label: 'Play: checking the profile', html: top((S, U) => { U.play = { state: 'checking', i: 2, list: [1, 2, 3, 4, 5] }; }), raw: true, wide: true },
    { label: 'Play: starting (disabled)', html: top((S, U) => { U.play = { state: 'starting' }; }), raw: true, wide: true },
    { label: 'Play: after a warning', html: top((S, U) => { U.play = { state: 'warned' }; }), raw: true, wide: true },
    { label: 'Game running: Stop with the time', html: top(running), raw: true, wide: true }
  ], { min: '100%' , id: 'top-bar', group: 'Page shell' });

  sec('Sidebar', [
    ...both('Sections and the active item', side((S, U) => { U.page = 'mods'; })),
    { label: 'Dots: amber (warning) and red (problem)', raw: true, html: side((S, U) => { U.page = 'home'; }, [{ nav: 'bench', sev: 'warn', text: 'A warning' }, { nav: 'load', sev: 'err', text: 'A missing master' }, { nav: 'colls', sev: 'err', text: 'A failed download' }]) },
    { label: 'A job running (spinner) next to a dot', raw: true, html: side((S, U, J) => { U.page = 'home'; job(J, 'stab:' + S.active, 'Stability test', 'stab', 0.4); }) },
    { label: 'A long label', raw: true, html: () => { NAV[0][1].push(['home', 'Benchmarks and stability history for every profile', 'bolt']); try { return side((S, U) => { U.page = 'game'; })(); } finally { NAV[0][1].pop(); } } },
    { label: 'Collapsed', raw: true, html: '<p class="muted" style="margin:0">There is no collapsed sidebar in this design.</p>' }
  ], { min: '240px', id: 'nav-rail', group: 'Page shell' });

  const tabsOf = (n, o = {}) => () => {
    const T = [['a', 'Results', o.count ? 12 : 0], ['b', 'Settings', 0], ['c', 'Log', 0], ['d', 'Routes', 0], ['e', 'History', o.count ? 3 : 0]].slice(0, n).map(t => [...t, '']);
    const acts = o.more ? `<span class="pacts">${btn('Update all', { k: 'primary', icon: 'dl', act: 'noop', arg: '' })}${btn('', { k: 'ghost', cls: 'icon', icon: 'more', act: 'noop', arg: '', title: 'More actions', pop: 'menu' })}</span>` : o.action ? `<span class="pacts">${btn('Update all', { k: 'primary', icon: 'dl', act: 'noop', arg: '' })}</span>` : '';
    const html = G.notes(o.dot ? [{ nav: 'x', sev: o.dot, text: 'The log has warnings', tab: 'gt' + n + ':c' }] : [], () => G.with((S, U) => { U.ptab['gt' + n] = 'a'; }, () => utabs('gt' + n, T)));
    return `<div class="main"><div class="mscroll gctx"><div class="pg">${acts ? `<div class="phdr">${acts}</div>` : ''}${html}</div></div></div>`;
  };
  sec('Tab bar', [
    ...both('Two tabs', tabsOf(2), { wide: true }),
    { label: 'Three tabs', html: tabsOf(3), raw: true, wide: true },
    { label: 'Five tabs, with counts', html: tabsOf(5, { count: true }), raw: true, wide: true },
    { label: 'With a dot (amber) on a tab', html: tabsOf(3, { dot: 'warn' }), raw: true, wide: true },
    { label: 'With a dot (red) on a tab', html: tabsOf(3, { dot: 'err' }), raw: true, wide: true },
    { label: 'With a right action', html: tabsOf(3, { action: true }), raw: true, wide: true },
    { label: 'With a right action and ⋮', html: tabsOf(3, { more: true }), raw: true, wide: true, note: 'The selected tab’s underline sits on the separator line.' }
  ], { min: '100%' , id: 'tab-bar', group: 'Page shell' });

  sec('Slim toolbar (pages without tabs)', [
    ...both('Load order', head((S, U) => { U.page = 'load'; }, 1), { wide: true }),
    { label: 'Versions', html: head((S, U) => { U.page = 'vers'; }, 1), raw: true, wide: true },
    { label: 'Doctor', html: head((S, U) => { U.page = 'doctor'; }, 1), raw: true, wide: true }
  ], { min: '100%' , id: 'toolbar', group: 'Page shell' });

  sec('Detail page top bar', [
    ...both('A collection: name, chips, primary (back is in the top bar)', head((S, U) => { U.page = 'colls'; UM.open = 'beautiful'; }, 2), { wide: true })
  ], { min: '100%' , id: 'detail-bar', group: 'Page shell' });

  sec('Footer', [
    ...both('The footer: design notes and shortcuts, no status', foot((S, U) => { U.page = 'home'; }), { wide: true, note: 'Running work shows on its page, as a sidebar spinner and as a toast; the footer no longer repeats it. "Design notes" (was "What changed") opens the list of what this proposal changes; in the shipped app this slot would be "What’s new in 0.6", opening the release notes.' })
  ], { min: '100%', id: 'footer', group: 'Page shell' });

  const abarBox = inner => `<div class="main" style="position:relative;height:120px;border-radius:10px;background:var(--bg)">${inner}</div>`;
  sec('Floating action bar', [
    ...both('Page actions', () => abarBox(`<div class="abar" role="toolbar" aria-label="Page actions">${btn('Undo', { k: 'ghost', icon: 'undo', act: 'noop', arg: '' })}${btn('Save', { k: 'primary', act: 'noop', arg: '' })}</div>`)),
    { label: 'Unsaved changes (version bar)', raw: true, html: () => G.with(S => { const p = S.profiles.find(x => x.id === S.active); p.pending = true; }, () => abarBox(versionBar())) },
    { label: 'Wizard bottom bar', raw: true, wide: true, html: () => G.with((S, U) => { S.wiz.done = false; S.wiz.step = 2; }, () => { const d = new DOMParser().parseFromString(wizHTML(), 'text/html'), b = d.querySelector('.abar'); return `<div class="main wizm" style="position:relative;height:90px">${b ? b.outerHTML : ''}</div>`; }) }
  ], { id: 'action-bar', group: 'Page shell' });

  const page = (label, setup, o = {}) => ({ label, html: () => G.shell(setup, o), raw: true, wide: true, calm: o.calm });
  sec('Page layouts', [
    page('Top-level page with tabs (Benchmarks)', (S, U) => { U.page = 'bench'; }),
    page('Top-level page with tabs (Benchmarks) · calm', (S, U) => { U.page = 'bench'; }, { calm: true }),
    page('Page without tabs (Load order)', (S, U) => { U.page = 'load'; }),
    page('Detail page (a collection), reached from Collections: Back is lit', (S, U) => { U.page = 'colls'; UM.open = 'beautiful'; HIST.cur = { page: 'colls', open: 'beautiful' }; HIST.back = [{ page: 'colls', open: null }]; HIST.fwd = []; }),
    page('Settings-style page with a sub-nav (Game settings)', (S, U) => { U.page = 'game'; }),
    page('Wizard step', (S, U) => { S.wiz.done = false; S.wiz.step = 2; }),
    page('Empty state (a profile with no mods)', (S, U) => { U.page = 'mods'; const p = S.profiles.find(x => x.id === S.active); p.mods = []; p.groups = p.groups.filter(g => g.id !== 'gal-empty').map(g => ({ ...g, ids: [] })); })
  ], { min: '100%', desc: 'Whole windows at the chosen width, scaled to fit. The calm toggle switches the calm direction’s CSS on; its page structure (fewer tabs) lives in the calm demo itself.' , id: 'page-layouts', group: 'Page shell' });
}
