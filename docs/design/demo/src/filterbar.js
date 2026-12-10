/* SPDX-License-Identifier: GPL-3.0-only */
/* ===== the one filter bar and the one paginator (docs/design/actions.md) =====
   fbar(key, { ph, chips, sels, count, search }) draws: search field, filter chips, dropdown filters and a result count. It never sorts:
   sorting lives on the column header row, shead(key, cols). The state lives in U.fb[key] = { q, f, s, d, x } (s: sorted column, d: 'asc' | 'desc').
   pager(key, total) returns { a, b, html } for rows.slice(a, b). Its state lives in U.pg[key] = { p, n }. */
/* some lists keep their search and filter in a state object the rest of the demo reads (U.q, UM.filt ...): the bar binds to it */
const FB_BIND = { inst: () => [U, 'q', 'filt'], ml: () => [UM, 'q', 'filt'], load: () => [U, 'lq', 'lfilt'], log: () => [U, 'logQ', 'logF'], rl: () => [U, 'rlq', 'rlf'] };
const fbGet = (key, d = {}) => {
  U.fb = U.fb || {}; const s = U.fb[key] || (U.fb[key] = {}); if (s.s === undefined) s.s = d.s || ''; if (s.d === undefined) s.d = d.d || 'asc'; if (!s.x) s.x = { ...(d.x || {}) };
  if (FB_BIND[key]) { const [o, qk, fk] = FB_BIND[key](); if (!s.bound) { Object.defineProperty(s, 'q', { get: () => o[qk] || '', set: v => { o[qk] = v; }, enumerable: true }); Object.defineProperty(s, 'f', { get: () => o[fk] || 'all', set: v => { o[fk] = v; }, enumerable: true }); s.bound = true; } return s; }
  if (s.q === undefined) s.q = d.q || ''; if (s.f === undefined) s.f = d.f || 'all'; return s;
};
const fbSet = (key, patch) => { const s = fbGet(key); Object.assign(s, patch); if (U.pg && U.pg[key]) U.pg[key].p = 0; render(); };
/* the column header row: shead(key, cols, { cls, style }) with cols [{ id, label, sort?: true, cls? }]. A sortable label is a button with a stacked
   up/down chevron pair (both muted when idle, the active direction lit); a click cycles asc, then desc. aria-sort sits on the cell. */
const sortArrows = d => `<span class="sarr" data-d="${d || 'none'}" aria-hidden="true">${ic('chevu', 10)}${ic('chevd', 10)}</span>`;
function shead(key, cols, o = {}) {
  const s = fbGet(key);
  return `<div class="shead ${o.cls || ''}" role="row" data-shead="${esc(key)}" style="${o.style || ''}">${cols.map(c => c.sort
    ? `<span class="shc ${c.cls || ''}" role="columnheader" aria-sort="${s.s === c.id ? (s.d === 'desc' ? 'descending' : 'ascending') : 'none'}"><button type="button" class="shb" data-act="fbSort" data-arg="${esc(key)}|${esc(c.id)}" data-k="sh:${esc(key)}:${esc(c.id)}">${c.label}${sortArrows(s.s === c.id ? (s.d === 'desc' ? 'desc' : 'asc') : '')}</button></span>`
    : `<span class="shc ${c.cls || ''}" role="columnheader">${c.label || ''}</span>`).join('')}</div>`;
}
A.fbSort = a => { const [k, id] = a.split('|'), s = fbGet(k); if (s.s === id) s.d = s.d === 'asc' ? 'desc' : 'asc'; else { s.s = id; s.d = 'asc'; } if (U.pg && U.pg[k]) U.pg[k].p = 0; render(); };
/* sort rows by the column in state: get = { id: row => value } */
const sortBy = (rows, key, get) => { const s = fbGet(key), g = get[s.s]; if (!g) return rows; const m = s.d === 'desc' ? -1 : 1; return rows.map((r, i) => [r, i]).sort((a, b) => { const x = g(a[0]), y = g(b[0]); return (typeof x === 'string' ? x.localeCompare(y) : x - y) * m || a[1] - b[1]; }).map(x => x[0]); };
/* o.chips: [[value, label, count?]]; o.sels: [[id, label, [[value, label]]]]; o.count: [shown, total] */
function fbar(key, o = {}) {
  const s = fbGet(key, { s: o.sort && o.sort[0] ? o.sort[0][0] : '' });
  const search = o.search === false ? '' : srch(o.label || 'Search', o.ph || 'Search', s.q, 'fbq', 'fb:' + key, `data-fb="${esc(key)}"`);
  const chips = o.chips ? `<div class="segc" role="group" aria-label="Filter">${o.chips.map(([v, t, n]) => `<button type="button" aria-pressed="${v === s.f}" data-act="fbf" data-arg="${esc(key)}|${esc(v)}" data-k="fbf:${esc(key)}:${esc(v)}">${t}${n === undefined ? '' : ` <b>${n}</b>`}</button>`).join('')}</div>` : '';
  /* the shared dropdown (hsel): opts [[value, label, chip?]] */
  const dd = (id, label, opts, cur) => { const c = opts.find(x => String(x[0]) === String(cur)) || opts[0]; return hsel(`fb:${key}:${id}`, opts.map(x => ({ t: x[1], chip: x[2] })), c[1], l => { const x = opts.find(y => y[1] === l); if (!x) return; if (id === '_sort') fbSet(key, { s: x[0] }); else { s.x[id] = x[0]; fbSet(key, {}); } }, label); };
  const sels = (o.sels || []).map(([id, l, opts]) => dd(id, l, opts, s.x[id] === undefined ? opts[0][0] : s.x[id])).join('');
  const cnt = o.count ? `<span class="fbn cnt" role="status">${o.count[0] === o.count[1] ? plural(o.count[1], o.noun || 'result') : `${o.count[0]} of ${o.count[1]}`}</span>` : '';
  return `<div class="fbar ${o.compact ? 'compact' : ''}" data-fbar="${esc(key)}">${search}${chips}${sels}${cnt}</div>`;
}
A.fbf = a => { const [k, v] = a.split('|'); fbSet(k, { f: v }); };
IN.fbq = (v, el) => { fbGet(el.dataset.fb).q = v; if (U.pg && U.pg[el.dataset.fb]) U.pg[el.dataset.fb].p = 0; render(); };
/* the text match every list uses */
const fbHit = (q, ...parts) => !q || parts.join(' ').toLowerCase().includes(q.toLowerCase());

const PAGE_SIZES = [10, 25, 50, 100];
function pager(key, total, size = 10) {
  U.pg = U.pg || {}; const s = U.pg[key] || (U.pg[key] = { p: 0, n: size }), n = s.n, pages = Math.max(1, Math.ceil(total / n));
  s.p = Math.min(s.p, pages - 1); const a = s.p * n, b = Math.min(total, a + n);
  if (total <= PAGE_SIZES[0]) return { a: 0, b: total, html: '', pages: 1 };
  const nums = []; for (let i = 0; i < pages; i++) if (i === 0 || i === pages - 1 || Math.abs(i - s.p) <= 1) nums.push(i); else if (nums[nums.length - 1] !== -1) nums.push(-1);
  const html = `<nav class="pager" aria-label="Pages" data-pager="${esc(key)}"><span class="pgc muted">${total ? `${a + 1}-${b} of ${total}` : '0 of 0'}</span><span class="pgn">${btn('Prev', { k: 'ghost', cls: 'sm', icon: 'back', act: 'pgGo', arg: key + '|' + (s.p - 1), dis: s.p === 0 })}${nums.map(i => i < 0 ? '<span class="pge muted">…</span>' : `<button type="button" class="pgb" aria-current="${i === s.p ? 'page' : 'false'}" data-act="pgGo" data-arg="${esc(key)}|${i}" data-k="pg:${esc(key)}:${i}">${i + 1}</button>`).join('')}${btn('Next', { k: 'ghost', cls: 'sm', icon: 'chev', act: 'pgGo', arg: key + '|' + (s.p + 1), dis: s.p >= pages - 1 })}</span><select class="inp fbsel" data-in="pgs" data-pg="${esc(key)}" data-k="pgs:${esc(key)}" aria-label="Rows per page">${PAGE_SIZES.map(x => `<option value="${x}"${x === n ? ' selected' : ''}>${x} per page</option>`).join('')}</select></nav>`;
  return { a, b, html, pages };
}
A.pgGo = a => { const [k, i] = a.split('|'); U.pg[k].p = Math.max(0, +i); render(); };
IN.pgs = (v, el) => { const s = U.pg[el.dataset.pg]; s.n = +v; s.p = 0; render(); };

/* Downloading from Nexus (docs/design/actions.md): with a key that downloads automatically the files come in directly; without a key the first click asks once
   (connect, or download by hand); by hand the Toolbox opens each mod's page for the person, one at a time, as each file lands in Downloads. */
const mlDlIds = (L, scope) => { const c = mlCounts(L, P()); return L.mods.filter(m => c.st.get(m.id) === 'missing' && m.src !== 'manual' && (scope === 'all' || (scope.startsWith('g:') ? (m.g || '') === scope.slice(2) : m.id === scope.slice(2)))).map(m => m.id); };
function mlManualStart(L, ids) { UM.mq = ids.slice(); mlNextManual(L); }
function mlNextManual(L) { while (UM.mq && UM.mq.length) { const id = UM.mq.shift(), m = L.mods.find(x => x.id === id), k = L.id + ':' + id; if (!m || UM.wait[k] === 'waiting' || MLS().dl[k] === 'ready') continue; A.mlOpenPage(id); return; } if (UM.mq && !UM.mq.length) UM.mq = null; }
A.mlDl = a => {
  const L = mlGet(UM.open); if (!L) return; if (U.run) { toast('The game is running. Stop it first.'); return; }
  const ids = mlDlIds(L, a); if (!ids.length) return;
  if (!nxHas()) return openDlg({ t: 'ml', k: 'dlkey', scope: a });
  if (nxPremium()) { nxState().run = { list: L.id, queue: ids, i: 0, p: 0, stage: 'dl', state: 'running', t0: Date.now() }; nxKick(); return commit(); }
  mlManualStart(L, ids);
};
A.mlGrpDl = a => A.mlDl('g:' + a);
A.dlConnect = () => { const n = nxState(), sc = (U.dlg || {}).scope || 'all'; n.key = true; n.check = nxOutcome(); n.user = 'Example account'; NX.draft = ''; U.dlg = null; commit(); A.mlDl(sc); };
A.dlManual = () => { const sc = (U.dlg || {}).scope || 'all'; U.dlg = null; const L = mlGet(UM.open); render(); mlManualStart(L, mlDlIds(L, sc)); };
function mlDlKeyDlg(d, wrap) {
  return wrap('Connect Nexus to download automatically', `<p>With a Premium key the Toolbox downloads every file itself. Without one, it opens each mod's page in your browser, one at a time, and picks the file up from Downloads.</p>${field({ id: 'nxIn', label: 'Nexus key', type: 'password', value: NX.draft || '', icon: 'key', trail: fieldEye('nxIn'), attrs: 'data-in="nxKey" data-k="nxkey"' })}<div style="margin-top:8px">${btn('Where do I get a key?', { k: 'ghost', cls: 'sm', icon: 'link', act: 'openLink', arg: 'nxkeys' })}</div>`,
    btn('Download manually instead', { k: 'ghost', act: 'dlManual', arg: '' }) + btn('Connect and download', { k: 'primary', icon: 'dl', act: 'dlConnect', arg: '', dis: !(NX.draft || '').trim(), key: 'dlgok' }));
}

/* field trailing actions: show or hide a secret, clear the text */
A.fieldReveal = a => { const i = document.getElementById(a); if (i) i.type = i.type === 'password' ? 'text' : 'password'; };
A.fieldClear = a => { const i = document.getElementById(a); if (i) { i.value = ''; i.dispatchEvent(new Event('input', { bubbles: true })); i.focus(); } };
const fieldEye = id => btn('', { k: 'ghost', cls: 'icon sm', icon: 'eye', act: 'fieldReveal', arg: id, title: 'Show or hide the key', key: 'fr:' + id });
