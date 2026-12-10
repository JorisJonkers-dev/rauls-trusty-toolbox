/* SPDX-License-Identifier: GPL-3.0-only */
/* ===== review-2 pages: Side by side, Benchmarks, Versions, Doctor; tooltips that stay inside the window ===== */
/* history lists: the profile/version a row belongs to, and a filter by it */
/* the history bar: the generic filter bar with a version select, a sort and a result count, and the paginator under the list */
const histView = (p, key, all) => {
  const k = 'h:' + key, f = fbGet(k, { s: 't', d: 'desc' }), pv = f.x.p || 'all', v = f.x.v || 'all';
  const popts = [['all', 'All profiles'], [p.id, p.name]], vopts = [['all', 'All versions'], ...p.versions.slice().sort((a, b) => b.t - a.t).map(x => [x.id, vName(x), x.id === p.cur ? 'current' : ''])];
  let rows = sortBy(v === 'all' ? all : all.filter(r => r.vid === v), k, { t: r => r.t, avg: r => r.avg || 0, name: r => benchNm(p, r) });
  const pg = pager(k, rows.length);
  return { rows: rows.slice(pg.a, pg.b), bar: fbar(k, { search: false, sels: [['p', 'Profile', popts], ['v', 'Version', vopts]], count: [rows.length, all.length], noun: 'run' }), pager: pg.html, key: k };
};
/* the Versions row parts (the header shares them) */
const VROW = { lead: '', tags: '', tw: '90px', meta: ['', '', ''], mw: ['84px', '118px', '72px'], acts: '', aw: '300px' };
const curChip = (p, r) => r.vid === p.cur ? tag('current', 'acc') : '';

/* the chart: fps over the last runs, with a y axis, a baseline, dates under it and a tooltip per run */
function benchAxis(p) {
  const rs = p.bench.slice(-12); if (rs.length < 2) return '';
  const W = 560, H = 150, L = 38, B = 24, T = 8, R = 8, vals = rs.map(r => r.avg), lo = Math.floor((Math.min(...vals) - 2) / 5) * 5, hi = Math.ceil((Math.max(...vals) + 2) / 5) * 5;
  const x = i => L + i * (W - L - R) / (rs.length - 1), y = v => H - B - (v - lo) / (hi - lo) * (H - B - T);
  const ticks = [lo, Math.round((lo + hi) / 2), hi];
  const pts = rs.map((r, i) => `${x(i).toFixed(1)},${y(r.avg).toFixed(1)}`).join(' ');
  const grid = ticks.map(t => `<line x1="${L}" x2="${W - R}" y1="${y(t)}" y2="${y(t)}" class="gl2" vector-effect="non-scaling-stroke"/>`).join('');
  const ylab = ticks.map(t => `<span class="axy" style="top:${(y(t) / H * 100).toFixed(2)}%">${t}</span>`).join('');
  const xl = [0, Math.floor((rs.length - 1) / 2), rs.length - 1].filter((v, i, a) => a.indexOf(v) === i).map(i => `<span class="axx" style="left:${(x(i) / W * 100).toFixed(2)}%">${fdate(rs[i].t)}</span>`).join('');
  const dots = rs.map((r, i) => `<button type="button" class="sd bd" style="left:${(x(i) / W * 100).toFixed(2)}%;top:${(y(r.avg) / H * 100).toFixed(2)}%" data-act="ptMenu" data-arg="${p.bench.length - rs.length + i}" data-k="pt:${p.bench.length - rs.length + i}" data-tip="Run ${fdate(r.t)} · ${esc(benchNm(p, r))} · ${r.avg} fps" aria-label="${fdate(r.t)}, ${r.avg} fps, ${esc(benchNm(p, r))}" aria-haspopup="menu"></button>`).join('');
  return `<div class="bax chart"><div class="bxl">${ic('bolt', 14)}Average fps, last ${rs.length} runs</div><div class="spw" style="height:${H}px;flex:none;margin-bottom:22px">${ylab}${xl}<svg class="spark" viewBox="0 0 ${W} ${H}" preserveAspectRatio="none" role="img" aria-label="Average fps per run, from ${lo} to ${hi}">${grid}<polygon class="area" points="${x(0)},${y(lo)} ${pts} ${x(rs.length - 1)},${y(lo)}"/><polyline class="ln" points="${pts}" vector-effect="non-scaling-stroke"/></svg>${dots}</div></div>`;
}
function benchV3() {
  const p = P(), T = testParts(p), last = T.last, prev = T.prev, bw = S.g.benchWin || 'min', bc = T.bc;
  U.pactItems = [{ head: 'Game window' }, ...[['head', 'Headless'], ['min', 'Minimized'], ['full', 'Full screen']].map(([v, t]) => ({ label: t, icon: v === bw ? 'check' : 'off', act: 'benchWin', arg: v })), { sep: 1 }, { head: 'Settings' }, ...[['same', 'Same as game'], ['custom', 'Custom']].map(([v, t]) => ({ label: t, icon: (v === 'custom') === !!bc.custom ? 'check' : 'off', act: 'benchSet', arg: v }))];
  const run = T.jb ? btn('Cancel', { k: 'ghost', icon: 'stop', act: 'cancelJob', arg: 'bench:' + p.id }) : `<span class="pacts split">${btn('Run', { k: 'sec', icon: 'play', act: 'benchGo', arg: '', dis: T.noMod, title: T.noMod ? T.noModWhy : 'Run the benchmark' })}${btn('', { k: 'sec', cls: 'icon', icon: 'chevd', act: 'pmenu', arg: 'bw', key: 'pmenu:bw', pop: 'menu', exp: !!(U.menu && U.menu.anchor === 'pmenu:bw'), title: 'Window and settings of the run' })}</span>`;
  const delta = last && prev ? Math.round((last.avg - prev.avg) / prev.avg * 100) : null;
  const hero = T.jb ? T.benchRun : last ? `<div class="bhero"><div class="bnum"><span class="big">${last.avg}</span><span class="unit">fps</span>${delta === null ? '' : `<span class="tag ${delta >= 0 ? 'ok' : 'warn'}" title="Against ${fdate(prev.t)}">${ic(delta >= 0 ? 'up' : 'down', 13)}${Math.abs(delta)} %</span>`}</div><div class="bst"><div><b>${last.low}</b><span>1 % low</span></div><div><b>${last.ft} ms</b><span>Frame</span></div></div></div>${benchAxis(p)}` : '<div class="muted bempty">No run yet. Press Run.</div>';
  const hv = histView(p, 'bench', p.bench.slice().reverse()), rows = hv.rows;
  const BR = { lead: '', lw: '90px', tags: '', tw: '160px', meta: ['', ''], mw: ['64px', '72px'] };
  const hist = `${hv.bar}${shead(hv.key, [{ id: 't', label: 'Date', sort: true }, { id: 'name', label: 'Profile · Version', sort: true }, { label: '' }, { id: 'avg', label: 'FPS', sort: true }, { label: '1 % low' }], { rc: BR })}<div class="rows">${rows.map(r => row({ ...BR, lead: `<span class="muted">${fdate(r.t)}</span>`, name: `<span title="${esc(benchNm(p, r))}">${esc(benchNm(p, r))}</span>`, tags: `${curChip(p, r)}${r === p.bench[p.bench.length - 1] ? tag('Latest', 'acc') : ''}`, meta: [`<b>${r.avg}</b>`, `<span class="muted">${r.low}</span>`] })).join('') || '<div class="muted" style="padding:12px 8px">No runs of this version.</div>'}</div>${hv.pager}`;
  return pageWrap('bench', hdr('bolt', 'Benchmarks', '', run) + hero + utabs('bench', [['h', 'History', p.bench.length, hist], ['s', 'Settings', 0, benchSettingsV2(p)], ['r', 'Routes', 0, `${last ? routeMaps() : ''}<div>${benchChart(p)}</div>`]]));
}

/* Versions: a timeline whose dots sit on the row's centre line; fps and size in fixed columns; Restore, Compare, Delete on every row */
function versionsV3(p) {
  { const a = U.menu && U.menu.anchor; if (a && a.startsWith('pmenu:vm:')) { const id = a.slice(9); U.pactItems = [{ label: 'Delete version…', icon: 'trash', danger: 1, act: 'vDelete', arg: id }]; } }
  const vs = p.versions.slice().sort((a, b) => b.t - a.t), curV = p.versions.find(v => v.id === p.cur);
  const chip = st => st === 'pass' ? tag('Stable', 'ok', 'shield') : st === 'fail' ? tag('Crashed', 'err', 'err') : tag('Not tested', '', 'off');
  const vf = fbGet('vers', { s: 't', d: 'desc' }), vsel = vf.x.v || 'all';
  const vall = vs.filter(v => vsel === 'all' || vStatus(p, v) === vsel).filter(v => fbHit(vf.q, vName(v), vLabel(v.t)));
  const vorder = { pass: 0, untested: 1, fail: 2 }, vsorted = sortBy(vall, 'vers', { t: v => v.t, name: v => vName(v), fps: v => { const b = p.bench.filter(r => r.vid === v.id).slice(-1)[0]; return b ? b.avg : 0; }, state: v => vorder[vStatus(p, v)] ?? 3, size: v => vSize(p, v) });
  const vpg = pager('vers', vsorted.length), vbar = fbar('vers', { ph: 'Search versions', label: 'Search versions', sels: [['v', 'Status', [['all', 'Any status'], ['pass', 'Stable'], ['fail', 'Crashed'], ['untested', 'Not tested']]]], count: [vall.length, vs.length], noun: 'version' });
  const rows = vsorted.slice(vpg.a, vpg.b).map(v => {
    const st = vStatus(p, v), cur = v.id === p.cur, b = p.bench.filter(r => r.vid === v.id).slice(-1)[0], later = curV && v.t > curV.t, sn = v.snap, on = sn.mods.filter(m => m.on).length;
    return row({ cls: 'vr ' + (cur ? 'cur ' : '') + st, ...VROW, lead: '<span class="vdot"></span>', name: esc(vName(v)), sub: `${vLabel(v.t)} · ${on} of ${sn.mods.length} mods on`, tags: cur ? tag('Current', 'acc') : '',
      meta: [b ? `<b>${b.avg}</b> fps` : '<span class="muted">No run</span>', chip(st), `<span class="muted" title="${esc(vShare(p, v))}">${GB(vSize(p, v))}</span>`],
      acts: `${cur ? '' : btn(later ? 'Use this version' : 'Restore', { k: 'sec', cls: 'sm', icon: later ? 'redo' : 'undo', act: 'vRevert', arg: v.id })}${btn('Compare', { k: 'ghost', cls: 'sm', icon: 'camera', act: 'nav', arg: 'pics' })}${cur ? '' : btn('', { k: 'ghost', cls: 'icon sm', icon: 'more', act: 'pmenu', arg: 'vm:' + v.id, key: 'pmenu:vm:' + v.id, pop: 'menu', exp: !!(U.menu && U.menu.anchor === 'pmenu:vm:' + v.id), title: 'More: delete this version' })}` });
  }).join('');
  const vhead = shead('vers', [{ label: '' }, { id: 't', label: 'Version', sort: true }, { label: '' }, { id: 'fps', label: 'FPS', sort: true }, { id: 'state', label: 'Status', sort: true }, { id: 'size', label: 'Size', sort: true }, { label: '' }], { rc: VROW });
  return `${vbar}${vhead}<div class="vlist">${rows || '<div class="empty">No version matches.</div>'}</div>${vpg.html}`;
}
PAGES.vers = (o => () => { if (!PROP()) return o(); const p = P(); return pageWrap('mods-versions', hdr('clock', `Versions of ${esc(p.name)}`, '', stableChip(p) + btn('Create version…', { k: 'sec', icon: 'plus', act: 'vCreateNew', arg: '' })) + recCard(p, 'mods') + versionsV3(p)); })(PAGES.vers);
PAGES.bench = (o => () => PROP() ? benchV3() : o())(PAGES.bench);

/* Doctor: one checklist, problems first, each with its fix */
PAGES.doctor = () => {
  const p = P(), it = docItems(p), keys = DOC.flatMap(g => g[1]), ran = S.g.docRun, j = J.doctor;
  const rank = { fail: 0, warn: 1, info: 2, ok: 3 };
  const items = keys.map((k, i) => ({ k, i, v: it[k] })).map(x => ({ ...x, done: ran && (!j || x.i < Math.floor(j.p * keys.length)), cur: j && x.i === Math.floor(j.p * keys.length) }));
  const list = j || !ran ? items : items.slice().sort((a, b) => (rank[a.v.st] ?? 4) - (rank[b.v.st] ?? 4) || a.i - b.i);
  const f = items.filter(x => x.done && x.v.st === 'fail').length, w = items.filter(x => x.done && x.v.st === 'warn').length;
  const sum = j ? stt('run', `Checking ${Math.min(keys.length, Math.floor(j.p * keys.length) + 1)} of ${keys.length}`) : !ran ? '<span class="muted">Not run yet</span>' : f ? stt('fail', plural(f, 'problem')) + (w ? stt('warn', plural(w, 'warning')) : '') : w ? stt('warn', plural(w, 'warning')) : stt('ok', 'All good');
  const run = j ? btn('Cancel', { k: 'ghost', act: 'cancelJob', arg: 'doctor' }) : btn(ran ? 'Run again' : 'Run all checks', { k: ran ? 'sec' : 'primary', icon: 'refresh', act: 'docRun', arg: '' });
  const drow = x => row({ name: x.v.n, meta: [x.cur ? stt('run', 'Checking…') : !x.done ? stt('wait', 'Not checked') : stt(x.v.st, x.v.t)], mw: ['260px'], acts: x.done && x.v.fix && x.v.st !== 'ok' ? btn(x.v.fix[0], { k: 'sec', cls: 'sm', act: x.v.fix[1], arg: x.v.fix[2] }) : '', aw: '150px', cls: 'dr ' + (x.done ? x.v.st : 'wait') });
  return pageWrap('doctor', hdr('doctor', 'Doctor', '', run) + `<div class="dwrap">${!ran && !j ? '' : `<div class="dsum">${sum}${ran && !j ? `<span class="muted">Ran ${ago(ran)} · ${esc(p.name)}</span>` : ''}</div>`}${!ran && !j ? `<div class="empty" style="padding:28px 8px 12px"><div style="font-weight:600;margin-bottom:6px">Run the checks to see how your setup is doing</div><div class="muted" style="margin-bottom:14px">${keys.map(k => esc(it[k].n)).join(' · ')}</div>${btn('Run checks', { k: 'sec', icon: 'refresh', act: 'docRun', arg: '' })}</div>` : list.map(drow).join('')}</div>`);
};

/* Side by side: the locations as a strip of chips (arrow keys step through them); no zoom */
function picsV3() {
  const p = P(), T = testParts(p), j = T.jpix, A = T.A, B = T.B, one = U.picMode === 'one', places = T.allPlaces;
  U.pactItems = [{ label: 'Profile of A…', icon: 'user', act: 'picMenu', arg: 'A:p' }, { label: 'Profile of B…', icon: 'user', act: 'picMenu', arg: 'B:p' }, { sep: 1 }, { label: one ? 'Show both side by side' : 'Show one picture', icon: 'camera', act: 'picMode', arg: one ? 'two' : 'one' }];
  const more = btn('', { k: 'ghost', cls: 'icon', icon: 'more', act: 'pmenu', arg: 'pc', key: 'pmenu:pc', pop: 'menu', exp: !!(U.menu && U.menu.anchor === 'pmenu:pc'), title: 'More actions' });
  const main = j ? btn('Cancel', { k: 'ghost', act: 'cancelJob', arg: 'pics:' + p.id }) : btn('Take pictures', { k: 'sec', icon: 'camera', act: 'picsGo', arg: '', title: 'The game starts and takes pictures of each location.' });
  const cap = (s, w) => `<div class="cap"><b>${w}:</b><span style="display:contents">${T.msel(vName(s.v) + (s.v.id === s.pr.cur ? ' · current' : ''), w + ':v')}</span></div>`;
  const pic = (s, w) => T.pic(s, w).replace(/<div class="cap">.*?<\/div><div class="vp">/s, cap(s, w) + '<div class="vp">').replace(/<\/div>\s*$/, `<div class="pcap muted">${esc(s.pr.name)} · ${esc(vName(s.v))} · ${fdate(s.v.t)}</div></div>`);
  const chips = `<div class="pchips" role="tablist" aria-label="Locations">${ttwActive(p) ? seg([['nv', 'New Vegas'], ['cw', 'Capital Wasteland']], U.picWorld, 'picWorld', 'World') : ''}<div class="pstrip"><button type="button" class="btn ghost icon sm sl" data-act="stripGo" data-arg="-1" data-k="stripl" aria-label="Earlier locations">${ic('chev', 16)}</button><div class="places strip">${places.map(x => `<button type="button" role="tab" class="pchip ${x[0] === U.picPlace ? 'on' : ''}" aria-selected="${x[0] === U.picPlace}" data-act="picPlace" data-arg="${x[0]}" data-k="pchip:${x[0]}">${esc(x[1])}</button>`).join('')}</div><button type="button" class="btn ghost icon sm sr" data-act="stripGo" data-arg="1" data-k="stripr" aria-label="Later locations">${ic('chev', 16)}</button></div></div>`;
  const body = j ? T.pics.slice(T.pics.indexOf('<div class="card sunk">')) : one ? `<div class="pics fit one">${pic(B, 'B')}</div>` : `<div class="pics fit">${pic(A, 'A')}${pic(B, 'B')}</div>`;
  return `<div class="pg fit" data-key="pics">${hdr('camera', 'Side by side', '', `<span class="pacts">${main}${more}</span>`)}${chips}${body}${U.picsWhy ? `<div class="wnote err" role="alert">${ic('err', 16)}The pictures could not be taken: ${esc(U.picsWhy)}</div>` : ''}</div>`;
}
PAGES.pics = (o => () => PROP() ? picsV3() : o())(PAGES.pics);
document.addEventListener('keydown', ev => {
  if (U.page !== 'pics' || ev.target.closest && ev.target.closest('input,select,textarea') || (ev.key !== 'ArrowLeft' && ev.key !== 'ArrowRight')) return;
  const ps = picPlaces(P()), i = ps.findIndex(x => x[0] === U.picPlace); if (i < 0) return;
  U.picPlace = ps[Math.max(0, Math.min(ps.length - 1, i + (ev.key === 'ArrowRight' ? 1 : -1)))][0]; ev.preventDefault(); render();
});

/* THE tooltip. One floating element for every [data-tip] (html and svg). Root causes of the old flicker: the html tip was a ::after of the target, so it
   vanished or jumped as the pointer crossed child elements, needed position:relative on the target, and the svg tip used mouseover and mouseout, which fire for children.
   Now: pointerenter-style tracking of the nearest target, a short show delay, hide on leave, scroll, Escape, press and re-render of the target; never takes pointer events. */
{ let tip = null, cur = null, timer = 0;
  const el = () => { if (!tip) { tip = document.createElement('div'); tip.className = 'svgtip'; tip.setAttribute('role', 'tooltip'); document.body.appendChild(tip); } return tip; };
  const hide = () => { clearTimeout(timer); timer = 0; cur = null; if (tip) tip.style.display = 'none'; };
  const place = t => { const x = el(); x.textContent = t.dataset.tip; x.style.display = 'block'; const r = t.getBoundingClientRect(), w = x.offsetWidth, h = x.offsetHeight, vw = document.documentElement.clientWidth; let left = r.left + r.width / 2 - w / 2; left = Math.max(8, Math.min(vw - w - 8, left)); let top = r.top - h - 8; if (top < 8 || t.dataset.tipy === 'b') top = r.bottom + 8; x.style.left = left + 'px'; x.style.top = top + 'px'; };
  const pick = n => n && n.closest ? n.closest('[data-tip]') : null;
  const enter = (t, delay) => { if (t === cur) return; hide(); cur = t; timer = setTimeout(() => { if (cur === t && document.contains(t)) place(t); }, delay); };
  document.addEventListener('pointerover', ev => { if (ev.pointerType === 'touch') return; const t = pick(ev.target); if (!t) { if (cur) hide(); return; } enter(t, tip && tip.style.display === 'block' ? 0 : 250); });
  document.addEventListener('pointerout', ev => { if (!cur) return; const to = ev.relatedTarget; if (!to || !cur.contains(to)) hide(); });
  document.addEventListener('focusin', ev => { const t = pick(ev.target); if (t && ev.target.matches && ev.target.matches(':focus-visible')) enter(t, 0); });
  document.addEventListener('focusout', hide);
  document.addEventListener('pointerdown', hide, true);
  document.addEventListener('scroll', hide, true);
  document.addEventListener('keydown', ev => { if (ev.key === 'Escape') hide(); }, true);
  window.TIP = { hide, get shown() { return !!tip && tip.style.display === 'block' ? tip.textContent : ''; } };
}

/* Stability history: Profile · Version column, a current chip and the same filter as Benchmarks */
function stabHist(p) {
  const hv = histView(p, 'stab', p.stab.slice().reverse()), rows = hv.rows;
  const SR = { lead: '', tags: '', tw: '90px', meta: ['', '', '', ''], mw: ['100px', '110px', '80px', '110px'] };
  return `${hv.bar}${shead(hv.key, [{ label: '' }, { id: 'name', label: 'Profile · Version', sort: true }, { label: '' }, { id: 't', label: 'Date', sort: true }, { label: 'Test' }, { label: 'Time' }, { label: 'Result' }], { rc: SR })}<div class="rows">${rows.map(r => row({ ...SR, lead: `<span class="${r.ok ? 'okc' : 'errc'}" style="display:inline-flex">${ic(r.ok ? 'ok' : 'err', 16)}</span>`, name: `<span title="${esc(benchNm(p, r))}">${esc(benchNm(p, r))}</span>`, tags: curChip(p, r), meta: [`<span class="muted">${fdate(r.t)}</span>`, `${(STAB_SUITES[r.suite || 'ext'] || { name: 'Test' }).name}`, `<span class="muted">${r.mins ? r.mins + ' min' : ''}</span>`, `<span class="muted">${r.ok ? (r.hitches || 0) + ' hitches' : 'Crashed'}</span>`] })).join('') || '<div class="muted" style="padding:12px 8px">No runs of this version.</div>'}</div>${hv.pager}`;
}

A.stripGo = a => { const s = document.querySelector('.places.strip'); if (s) s.scrollBy({ left: +a * Math.max(200, s.clientWidth * 0.7), behavior: 'smooth' }); };

