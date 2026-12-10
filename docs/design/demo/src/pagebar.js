/* SPDX-License-Identifier: GPL-3.0-only */
/* ===== the one page bar (proposed, awaiting approval) =====
   pageBar(o) draws every page-level bar with one component. Options:
     icon, back (act), title, chips: [html], status (muted text), actions (html, right end),
     tabs: [{ id, label, sel, act, arg }], list: { search (html), filters (html), count (html) }
   One line holds the title, its chips and the actions; tabs sit under it on the same bottom divider, the selected tab touching it;
   in list mode the search and filters sit on that divider too. The app's top bar and the floating action bar are not page bars. */
function pageBar(o = {}) {
  const lead = o.back ? btn('', { k: 'ghost', cls: 'icon', icon: 'back', act: o.back, arg: '', title: 'Back' }) : o.icon ? `<span class="pbi">${o.icon}</span>` : '';
  const line = `<div class="pbl1">${lead}<h1 class="pbt">${o.title || ''}</h1>${(o.chips || []).join('')}${o.status ? `<span class="pbs">${o.status}</span>` : ''}<span class="pbsp"></span>${o.actions || ''}</div>`;
  const tabs = o.tabs && o.tabs.length ? `<div class="pbtabs" role="tablist">${o.tabs.map(t => `<button type="button" role="tab" aria-selected="${!!t.sel}"${t.act ? ` data-act="${t.act}" data-arg="${esc(t.arg || '')}"` : ''}>${t.label}</button>`).join('')}</div>` : '';
  const list = o.list ? `<div class="pblist">${o.list.search || ''}<span class="pbsp"></span>${o.list.filters || ''}${/segc/.test(o.list.filters || '') ? '' : o.list.count || ''}</div>` : '';
  return `<div class="pbar ${tabs ? 'has-tabs' : ''} ${list ? 'has-list' : ''}">${line}${tabs}${list}</div>`;
}
/* read the bar parts of a rendered page (its header, tabs and first filter bar) into pageBar options */
function pageBarFrom(html) {
  const d = new DOMParser().parseFromString(`<div>${html}</div>`, 'text/html'), r = d.body.firstChild;
  const ph = r.querySelector('.phdr'), o = {};
  if (ph) {
    const ico = ph.querySelector(':scope > .ico'), h = ph.querySelector('h1'), st = ph.querySelector(':scope > .st');
    if (ico) o.icon = ico.innerHTML;
    if (h) o.title = h.innerHTML;
    const rest = [...ph.children].filter(c => c !== ico && c !== h && c !== st);
    o.chips = rest.filter(c => c.matches('.tag,.cnt,.chip,.stab,[class*="chip"]')).map(c => c.outerHTML);
    o.actions = rest.filter(c => !o.chips.includes(c.outerHTML)).map(c => c.outerHTML).join('');
    if (st) o.status = st.innerHTML;
  }
  const ut = r.querySelector('.utabs');
  if (ut) o.tabs = [...ut.querySelectorAll('button')].map(b => ({ label: b.innerHTML, sel: b.getAttribute('aria-selected') === 'true', act: b.dataset.act, arg: b.dataset.arg }));
  const fb = r.querySelector('.fbar');
  if (fb) {
    const s = fb.querySelector('.srch'), seg = fb.querySelector('.segc'), n = fb.querySelector('.fbn');
    o.list = { search: s ? s.outerHTML : '', filters: [...fb.children].filter(c => c !== s && c !== n).map(c => c.outerHTML).join(''), count: n ? n.outerHTML : '' };
  }
  return o;
}
/* the current top of a page as it renders today: header, tabs and the first filter bar, in page order */
function pageTopNow(html) {
  const d = new DOMParser().parseFromString(`<div>${html}</div>`, 'text/html'), r = d.body.firstChild;
  return ['.phdr', '.utabs', '.fbar'].map(s => r.querySelector(s)).filter(Boolean).map(e => e.closest('.bar') && e.matches('.fbar') ? e.closest('.bar').outerHTML : e.outerHTML).join('');
}
/* approved B (2026-12-10): every page's header, its tab row and the filter bar right under them become one pageBar.
   The tab content stays where it was; only the bars move. A filter bar joins the page bar only when nothing sits between it and the tabs or header. */
function pageBarApply(html) {
  const d = new DOMParser().parseFromString(html, 'text/html'), pg = d.body.querySelector('.pg');
  if (!pg) return html;
  const ph = [...pg.children].find(c => c.classList.contains('phdr'));
  if (!ph) return html;
  const o = pageBarFrom(ph.outerHTML);
  let next = ph.nextElementSibling;
  if (next && next.classList.contains('utabs')) { o.tabs = pageBarFrom(next.outerHTML).tabs; const t = next; next = next.nextElementSibling; t.remove(); }
  const fbHost = next && (next.classList.contains('fbar') ? next : next.classList.contains('bar') && next.children.length === 1 && next.firstElementChild.classList.contains('fbar') ? next : null);
  if (fbHost) { o.list = pageBarFrom(fbHost.outerHTML).list; fbHost.remove(); }
  const t = d.createElement('div'); t.innerHTML = pageBar(o); ph.replaceWith(t.firstElementChild);
  return d.body.innerHTML;
}
