/* SPDX-License-Identifier: GPL-3.0-only */
/* ===== menus, dialogs, toasts, search, test situations panel ===== */
/* skip: what the Vue app draws itself (demo-vue/src): { toasts: true, menu: true, pal: true, zoom: true, scen: true, dlg: ['folder'] } leaves the toasts, the menu, the palette and those dialogs out; the legacy demo passes nothing */
function overlays(skip) {
  let h = '';
  if (U.menu && !(skip && skip.menu)) h += menuHTML();
  /* skip.dlg: the dialog types the Vue app draws itself (demo-vue/src/dialogs), 'ml:remove' for one kind of a type */
  if (U.dlg && !(skip && skip.dlg && (skip.dlg.includes(U.dlg.t) || skip.dlg.includes(U.dlg.t + ':' + U.dlg.k)))) h += `<div class="scrim" data-act="scrim" data-arg="">${dlgHTML()}</div>`;
  if (U.fzoom && U.dlg && !(skip && skip.zoom)) h += zoomHTML();
  if (U.pal && !(skip && skip.pal)) h += `<div class="scrim" data-act="scrim" data-arg="" style="align-items:flex-start;padding-top:12vh">${palHTML()}</div>`;
  if (U.scen && !(skip && skip.scen)) h += scenHTML();
  if (!(skip && skip.toasts)) h += toastsHTML();
  return h;
}
/* The toasts as data: the running jobs that float on other pages, then the toasts. The legacy HTML and the Vue app
   (demo-vue/src/parts/ToastLayer.vue) both draw from this. */
function toastModel() {
  const jobs = U.dlg || !S.wiz.done ? [] : runningJobs().filter(j => j.page !== U.page).map(j => ({ key: j.key, label: j.label, icon: JOBLOOK[j.page] ? JOBLOOK[j.page][0] : 'dl', go: JOBLOOK[j.page] ? JOBLOOK[j.page][1] : 'Show install', page: j.page, text: j.label + (j.p != null ? ' · ' + Math.round(j.p * 100) + ' %' : j.step ? ' · ' + j.step : '') }));
  const toasts = (U.dlg ? [] : U.toasts).map(t => ({ id: t.id, text: t.text, undo: !!t.undo, bad: toastBad(t.text) }));
  return { jobs, toasts };
}
function toastsHTML() {
  const m = toastModel();
  return `<div class="toasts" aria-live="polite">${m.jobs.map(j => `<div class="toast job" role="group" aria-live="off" aria-label="Running: ${esc(j.label)}" data-key="job:${esc(j.key)}"><span class="bi">${ic(j.icon, 16)}</span><span class="bt">${esc(j.text)}</span>${btn(j.go, { k: 'ghost', cls: 'sm', act: 'nav', arg: j.page, key: 'jobgo:' + j.key })}</div>`).join('')}${m.toasts.map(t => `<div class="toast" data-key="${t.id}"><span class="bi${t.bad ? ' bad' : ''}">${ic(t.bad ? 'err' : 'info', 16)}</span><span class="bt">${esc(t.text)}</span>${t.undo ? btn('Undo', { k: 'ghost', icon: 'undo', act: 'undo', arg: '', key: 'toastundo:' + t.id }) : ''}${btn('', { k: 'ghost', cls: 'icon', icon: 'x', act: 'toastX', arg: t.id, title: 'Dismiss' })}</div>`).join('')}</div>`;
}
/* The open menu as data (the Vue app draws it, demo-vue/src/parts/MenuLayer.vue): its label, where it sits (anchor, alignLeft) and its items. */
function menuModel() {
  const m = U.menu; let items = [];
  if (m.id === 'prof') {
    const busy = !!U.run;
    items.push({ head: 'Profiles' });
    S.profiles.forEach(p => items.push({ label: p.name, icon: p.id === S.active ? 'check' : 'user', act: 'profSwitch', arg: p.id, dis: busy && p.id !== S.active, cur: p.id === S.active, note: stableNow(p) ? '' : 'not tested' }));
    items.push({ sep: 1 });
    items.push({ label: 'New profile…', icon: 'plus', act: 'profNew', arg: '' }, { label: `Duplicate “${P().name}”…`, icon: 'dup', act: 'profDup', arg: '' }, { label: `Rename “${P().name}”…`, icon: 'edit', act: 'profRename', arg: '' }, { label: `Delete “${P().name}”…`, icon: 'trash', act: 'profDelete', arg: '', danger: 1, dis: S.profiles.length < 2 || busy });
  }
  if (m.id === 'mrow') {
    const p = P(), mod = p.mods.find(x => x.id === m.mid);
    items.push({ label: 'Move to new group…', icon: 'plus', act: 'modNewGroup', arg: m.mid }, { sep: 1 }, { head: 'Move to group' });
    p.groups.forEach(g => items.push({ label: g.name, icon: g.id === mod.g ? 'check' : 'folder', act: 'modToGroup', arg: m.mid + ':' + g.id, cur: g.id === mod.g }));
    items.push({ sep: 1 }, { label: 'Delete…', icon: 'trash', act: 'modRemove', arg: m.mid, danger: 1 });
  }
  if (m.id === 'grp') {
    const p = P(), g = p.groups.find(x => x.id === m.gid), gi = p.groups.indexOf(g);
    const gmods = p.mods.filter(x => x.g === g.id);
    items.push({ label: 'Enable all', icon: 'check', act: 'grpAll', arg: g.id + ':1', dis: !gmods.length || gmods.every(x => x.on) }, { label: 'Disable all', icon: 'off', act: 'grpAll', arg: g.id + ':0', dis: !gmods.length || gmods.every(x => !x.on) }, { sep: 1 });
    if (g.id !== 'ug') items.push({ label: 'Rename…', icon: 'edit', act: 'grpRename', arg: g.id });
    items.push({ label: 'Move up', icon: 'up', act: 'grpMove', arg: g.id + ':-1', dis: gi === 0 }, { label: 'Move down', icon: 'down', act: 'grpMove', arg: g.id + ':1', dis: gi === p.groups.length - 1 });
    if (g.id !== 'ug') items.push({ sep: 1 }, { label: 'Delete group…', icon: 'trash', act: 'grpDelete', arg: g.id, danger: 1, title: belowOf(p, g.id).id === 'ug' ? 'Its mods move to Ungrouped' : 'Its mods join ' + belowOf(p, g.id).name });
  }
  if (m.id === 'pt') {
    const p = P(), r = p.bench[m.run], v = p.versions.find(x => x.id === r.vid), cur = v && v.id === p.cur;
    items.push({ head: `Profile · ${p.name}` });
    items.push({ label: v ? `Version · ${vName(v)}` : 'Version · not kept', icon: 'clock', act: 'noop', arg: '', dis: 1 });
    if (v) items.push({ label: v.summary, icon: 'info', act: 'noop', arg: '', dis: 1 });
    items.push({ label: `${fdate(r.t)} · ${r.avg} fps · ${r.low} fps low`, icon: 'bolt', act: 'noop', arg: '', dis: 1 }, { sep: 1 });
    if (v) items.push({ label: 'Inspect this version', icon: 'eye', act: 'ptInspect', arg: v.id });
    items.push(v ? { label: cur ? 'This is the current version' : 'Revert to this version…', icon: 'undo', act: 'vRevert', arg: v.id, dis: cur } : { label: 'Version not kept', icon: 'off', act: 'noop', arg: '', dis: 1 });
  }
  if (m.id === 'pact') items.push(...(m.anchor === 'pmenu:lodrun' ? [{ head: 'Build' }, { label: 'LOD settings…', icon: 'sliders', act: 'nav', arg: 'farset' }] : U.pactItems || []));
  if (m.id === 'pic') {
    const [w, k] = m.arg.split(':');
    if (k === 'p') { const sel = picPick(w); S.profiles.forEach(x => items.push({ label: x.name, icon: x.id === sel.pr.id ? 'check' : 'user', act: 'picSet', arg: `${w}:p:${x.id}`, cur: x.id === sel.pr.id })); }
    else if (k === 'v') { const sel = picPick(w); sel.pr.versions.slice().sort((a, b) => b.t - a.t).forEach(x => items.push({ label: vName(x), icon: x.id === sel.v.id ? 'check' : 'clock', act: 'picSet', arg: `${w}:v:${x.id}`, cur: x.id === sel.v.id, note: x.id === sel.pr.cur ? 'current' : '' })); }
    else picPlaces(P()).forEach(x => items.push({ label: x[1], icon: x[0] === U.picPlace ? 'check' : 'pin', act: 'picPlace', arg: x[0], cur: x[0] === U.picPlace, note: x[2] }));
    if (!items.length) items.push({ label: 'No location matches', icon: 'off', act: 'noop', arg: '', dis: 1 });
  }
  return { id: m.id, anchor: m.anchor, alignLeft: !!m.alignLeft, scroll: m.id === 'pic', label: m.id === 'prof' ? 'Profiles' : m.id === 'pic' ? 'Choose' : m.id === 'pact' ? 'More actions' : 'Group options', items };
}
function menuHTML() {
  const mm = menuModel(), items = mm.items;
  return `<div class="menu" role="menu" ${mm.scroll ? 'style="max-height:360px;overflow:auto"' : ''} aria-label="${mm.label}">${items.map(it => it.head ? `<div class="mh">${esc(it.head)}</div>` : it.sep ? '<div class="sepm"></div>' : `<button type="button" role="${it.cur !== undefined ? 'menuitemradio' : 'menuitem'}" ${it.cur !== undefined ? `aria-checked="${!!it.cur}"` : ''} class="mi ${it.danger ? 'danger' : ''}" data-act="${it.act}" data-arg="${esc(it.arg)}" ${it.dis ? 'disabled' : ''} ${it.title ? `title="${esc(it.title)}"` : ''}>${ic(it.icon, 16, it.cur ? 'accc' : '')}<span>${esc(it.label)}</span>${it.note ? `<span class="muted" style="margin-left:auto;font-size:.8rem;padding-left:12px">${esc(it.note)}</span>` : ''}</button>`).join('')}</div>`;
}
/* The confirm dialog as data: the texts without HTML escapes, and the extra parts of its body: { p, muted } a sentence,
   { rows: [{ name, sub, tag: [label, tone], note }], scroll, label } a list. The Vue app draws these (dialogs/ConfirmDialog.vue). */
const unesc = s => String(s == null ? '' : s).replace(/&lt;/g, '<').replace(/&gt;/g, '>').replace(/&quot;/g, '"').replace(/&#39;/g, "'").replace(/&amp;/g, '&');
function confirmModel(d) { return { title: unesc(d.title), text: unesc(d.text), more: d.more || [], ok: d.ok, danger: !!d.danger, act: d.act, arg: d.arg || '', cancel: d.cancel || 'Cancel', cancelAct: d.cancelAct || 'dlgClose', cancelArg: d.cancelArg || '' }; }
function moreHTML(parts) {
  return (parts || []).map(x => x.p != null ? `<p class="${x.muted ? 'muted' : ''}" style="margin:0 0 6px">${esc(x.p)}</p>`
    : `<div class="rows" role="list" ${x.label ? `aria-label="${esc(x.label)}"` : ''} style="${x.scroll ? 'max-height:200px;overflow:auto' : 'margin:10px 0'}">${x.rows.map(r => r.tag || r.sub !== undefined ? row({ name: esc(r.name), meta: [esc(r.sub || ''), r.tag ? tag(esc(r.tag[0]), r.tag[1]) : ''], mw: ['180px', '200px'] }) : `<div class="r"><span class="nm" style="white-space:normal">${esc(r.name)}</span>${r.note ? `<span class="end"><span class="muted">${esc(r.note)}</span></span>` : ''}</div>`).join('')}</div>`).join('');
}
/* the shortcuts the Shortcuts dialog lists */
const SHORTCUTS = [['Ctrl K', 'Search or go to a page'], ['?', 'This list'], ['Alt ↑ / Alt ↓', 'Move the focused mod, group or plugin'], ['Space', 'Switch or tick the focused control'], ['Enter', 'Open the focused row'], ['Esc', 'Close a menu or dialog']];
function dlgHTML() {
  const d = U.dlg;
  const wrap = (title, body, acts, wide) => `<div class="dlg ${wide === 'xl' ? 'wide xl' : wide ? 'wide' : ''}" role="dialog" aria-modal="true" aria-labelledby="dlgT" data-act="noop" data-arg=""><h2 id="dlgT">${title}</h2>${body}<div class="cca">${acts}</div></div>`;
  if (d.t === 'changes') return changesDlg(d, wrap);
  if (d.t === 'confirm') { const m = confirmModel(d); return wrap(esc(m.title), `${m.text ? `<p>${esc(m.text)}</p>` : ''}${moreHTML(m.more)}`, btn(m.cancel, { k: 'ghost', act: m.cancelAct, arg: m.cancelArg }) + btn(m.ok, { k: m.danger ? 'danger' : 'primary', act: m.act, arg: m.arg, key: 'dlgok' })); }
  if (d.t === 'name') return wrap(esc(d.title), `${field({ id: 'nameIn', label: d.label || 'Name', value: d.v, error: d.err, attrs: `data-val="${esc(d.v)}" data-in="dlgName" data-k="nameIn" maxlength="40"` })}${d.extra ? `<p>${esc(d.extra)}</p>` : ''}`, btn('Cancel', { k: 'ghost', act: 'dlgClose', arg: '' }) + btn(d.ok, { k: 'primary', act: 'nameOk', arg: '', dis: !d.v.trim() }));
  if (d.t === 'folder') {
    /* while the scan runs the app shows its loading row (setup.rs LOOKING_IN) and no found copies yet, only Other */
    const scanning = d.scan > Date.now(), list = scanning ? [] : FOLDERS[d.kind.replace(/^w/, '')];
    const looking = scanning ? `<div role="status" style="display:flex;gap:12px;align-items:center;margin:6px 0 12px">${ic('refresh', 18, 'spin accc')}<b>Looking for copies on your drives…</b></div>` : '';
    return wrap(d.kind === 'ttwfile' ? 'Pick the TTW installer file' : d.kind.includes('store') ? 'Pick a storage folder' : d.kind.includes('fo3') ? 'Pick the Fallout 3 folder' : 'Pick the game folder', `${looking}<div class="rows picker" role="listbox" aria-label="Folders">${list.map((f, i) => `<div class="r" role="option" tabindex="0" aria-selected="${d.sel === i}" data-act="folderSel" data-arg="${i}" data-k="folder:${i}">${ic(d.kind.includes('store') ? 'drive' : d.kind === 'ttwfile' ? 'archive' : 'folder', 18)}<div style="min-width:0;flex:1"><div class="nm">${f[0]}</div><div class="sub mono">${pth(f[1])}</div></div><span class="end">${f[3] ? `<span class="muted">${f[3]} GB free</span>` : ''}</span></div>`).join('')}<div class="r" role="option" tabindex="0" data-act="folderOther" data-arg="" data-k="folder:other">${ic('folder', 18)}<div style="min-width:0;flex:1"><div class="nm">${d.kind === 'ttwfile' ? 'Other file…' : 'Other folder…'}</div></div></div></div>`, btn('Cancel', { k: 'ghost', act: 'dlgClose', arg: '' }) + btn(d.kind === 'ttwfile' ? 'Use this file' : 'Use this folder', { k: 'primary', act: 'folderOk', arg: '', dis: d.sel == null }));
  }
  if (d.t === 'changed') return changedDlg(wrap);
  if (d.t === 'notice') { const n = noticeModel(d), bs = n.acts.map(a => btn(a.label, { k: a.k, icon: a.icon || undefined, act: a.act, arg: a.arg, key: a.key || undefined })).join(''); return wrap(esc(n.title), `<div class="ndet">${esc(n.text)}</div>`, (n.copy ? cdBtn(n.copy) : '') + bs + btn('Close', { k: n.acts.length ? 'ghost' : 'primary', act: 'dlgClose', arg: '', key: 'dlgok' })); }
  if (d.t === 'collOn') {
    const L = mlGet(d.id), opt = (v, t, x) => `<button type="button" class="copt" role="radio" aria-checked="${d.mode === v}" data-act="collMode" data-arg="${v}" data-k="collMode:${v}"><span class="rd" aria-hidden="true"></span><span><b>${t}</b><span class="muted">${x}</span></span></button>`;
    return wrap(`Enable ${esc(L.name)}`, `<div class="copts" role="radiogroup" aria-label="How to enable">${opt('only', 'Only this collection', 'Mods not in this collection will be disabled.')}${opt('top', 'Add on top of what you have', 'All mods in this collection will be enabled.')}</div>`, btn('Cancel', { k: 'ghost', act: 'dlgClose', arg: '' }) + btn('Enable', { k: 'primary', act: 'collOnGo', arg: '', key: 'dlgok' }));
  }
  if (d.t === 'tech') return techDlg(wrap);
  if (d.t === 'shortcuts') return wrap('Shortcuts', `<div class="rows">${SHORTCUTS.map(k => row({ lead: `<span class="kbd" style="margin:0;min-width:110px;justify-content:center">${k[0]}</span>`, lw: '120px', name: k[1] })).join('')}</div>`, btn('Close', { k: 'primary', act: 'dlgClose', arg: '' }));
  if (d.t === 'mdw') return mdwDlg(d, wrap);
  if (d.t === 'ml') return mlDlg(d, wrap);
  if (d.t === 'install') return installHTML(d, wrap);
  return '';
}
/* one page of install options as data, for the install flow (d.t install, step opts) and for the options a collection asks (d.t ml, k ask):
   its title, the line under it, the picture, the options (id, text, whether on, the action's argument, a tag, a note, whether locked) and what the footer offers.
   The Vue app draws it (demo-vue/src/parts/FomodPage.vue). */
function fomodModel(d) {
  const p = P(), have = new Set(p.mods.map(m => m.id));
  if (d.t === 'ml') {
    const L = mlGet(d.list), m = L.mods.find(x => x.id === d.ids[0]), qs = mlQs(m), g = qs[d.page], left = d.ids.length - 1, rec = mlRec(m);
    return { title: `${m.name} · install options`, line: `Page ${d.page + 1} of ${qs.length} · ${g.t}${left ? ` · ${left} more mod${left === 1 ? '' : 's'} after this` : ''}`, group: g.t, kind: g.kind, act: 'mlOpt', pic: fomodPic(d), last: d.page >= qs.length - 1, first: !d.page, ask: true,
      opts: g.opts.map(o => { const why = mlLockOf(rec, g, o); return { id: o[0], label: o[1], text: o[2], on: g.kind === 'one' ? d.ch[g.t] === o[0] : (d.ch[g.t] || []).includes(o[0]), arg: `${g.t}:${o[0]}:${g.kind}`, tag: '', lock: !!why,
        note: why ? `Locked by the collection: ${why}` : rec.stale && o[1] === rec.stale ? 'The collection recommends this one, but the installer no longer had it under this name.' : '' }; }) };
  }
  const a = ARCH[d.sel], c = CAT[a.mod], g = a.fomod[d.page];
  return { title: `${c.name} · install options`, line: `Page ${d.page + 1} of ${a.fomod.length} · ${g.t}`, group: g.t, kind: g.kind, act: 'optPick', pic: fomodPic(d), last: false, first: false, ask: false,
    opts: g.opts.map(o => ({ id: o[0], label: o[1], text: o[2], on: g.kind === 'one' ? d.ch[g.id] === o[0] : (d.ch[g.id] || []).includes(o[0]), arg: `${g.id}:${o[0]}:${g.kind}`, lock: false, note: '',
      tag: g.id === 'patch' && ((o[0] === 'wmx' && have.has('wmx')) || (o[0] === 'wrp' && have.has('wrp'))) ? 'You have this mod' : '' })) };
}
/* the install flow as data, by step: the archives to pick, the review, the work, the damaged archive; the options pages are fomodModel */
function installModel(d) {
  const p = P(), have = new Set(p.mods.map(m => m.id));
  if (d.step === 'pick') return { step: 'pick', sel: d.sel, items: ARCH.map((a, i) => { const inst = !!(a.mod && have.has(a.mod)); return { id: String(i), title: a.file, sub: `${a.size >= 1000 ? (a.size / 1000).toFixed(1) + ' GB' : a.size + ' MB'}${a.fomod ? ' · has install options' : ''}`, meta: inst ? 'Installed' : '', dis: inst }; }) };
  const a = ARCH[d.sel], c = a.mod ? CAT[a.mod] : null;
  if (d.step === 'opts') return { step: 'opts', fomod: fomodModel(d) };
  if (d.step === 'review') {
    const plugs = instPlugins(d), mm = plugs.flatMap(f => pinfo(f).masters.filter(x => !allActiveFiles(p).includes(x) && !plugs.includes(x)).map(x => [f, x]));
    return { step: 'review', title: `Install ${c.name}`, group: d.g, groups: p.groups.map(g => ({ id: g.id, name: g.name })),
      kv: [['Version', c.ver], ['Plugins', plugs.length ? plugs : 'None · files only', plugs.length ? 1 : 0], ...(d.ch && Object.keys(d.ch).length ? [['Options', optLabels(d).join(' · ') || 'Defaults']] : [])],
      warn: mm.length ? { text: `${mm[0][0]} requires ${mm[0][1]}`, details: 'It won’t load until that mod is enabled.' } : null };
  }
  if (d.step === 'busy') return { step: 'busy', title: `Installing ${c ? c.name : a.file}`, job: !!J.install };
  return { step: 'error', title: 'This archive is damaged', file: a.file };
}
function installHTML(d, wrap) {
  const p = P(), have = new Set(p.mods.map(m => m.id));
  if (d.step === 'pick') return wrap('Install a mod', `<p>Archives in your download folder. Pick one.</p><div class="rows picker" role="listbox" aria-label="Archives" style="max-height:340px;overflow:auto">${ARCH.map((a, i) => { const inst = a.mod && have.has(a.mod); return `<div class="r" role="option" tabindex="${inst ? -1 : 0}" aria-selected="${d.sel === i}" aria-disabled="${!!inst}" data-act="${inst ? 'noop' : 'archSel'}" data-arg="${i}" data-k="arch:${i}" style="${inst ? 'opacity:.55;cursor:default' : ''}">${ic('archive', 18)}<div style="min-width:0"><div class="nm">${esc(a.file)}</div><div class="sub">${a.size >= 1000 ? (a.size / 1000).toFixed(1) + ' GB' : a.size + ' MB'}${a.fomod ? ' · has install options' : ''}</div></div><span class="end">${inst ? tag('Installed', 'ok') : ''}</span></div>`; }).join('')}</div>`,
    btn('Browse…', { k: 'ghost', icon: 'folder', act: 'openLink', arg: 'browse:archive' }) + btn('Cancel', { k: 'ghost', act: 'dlgClose', arg: '' }) + btn('Next', { k: 'primary', act: 'instNext', arg: '', dis: d.sel == null }), true);
  const a = ARCH[d.sel], c = a.mod ? CAT[a.mod] : null;
  if (d.step === 'opts') {
    const g = a.fomod[d.page];
    const opts = g.opts.map(o => { const on = g.kind === 'one' ? d.ch[g.id] === o[0] : (d.ch[g.id] || []).includes(o[0]); const rec = g.id === 'patch' && ((o[0] === 'wmx' && have.has('wmx')) || (o[0] === 'wrp' && have.has('wrp'))); return `<button type="button" class="opt" role="${g.kind === 'one' ? 'radio' : 'checkbox'}" aria-checked="${on}" data-act="optPick" data-arg="${g.id}:${o[0]}:${g.kind}" data-k="opt:${o[0]}">${g.kind === 'one' ? '<span class="rd"></span>' : `<span class="cb" aria-checked="${on}">${on ? ic('check', 14) : ''}</span>`}<span><b>${o[1]}</b>${rec ? ' ' + tag('You have this mod', 'acc') : ''}<div class="od">${o[2]}</div></span></button>`; }).join('');
    return wrap(`${esc(c.name)} · install options`, `<p>Page ${d.page + 1} of ${a.fomod.length} · ${g.t}</p>${fomodBlock(g, opts, fomodPicOf(d))}`,
      btn('Back', { k: 'ghost', act: 'instBack', arg: '' }) + btn('Next', { k: 'primary', act: 'instNext', arg: '' }), 'xl');
  }
  if (d.step === 'review') {
    const plugs = instPlugins(d), mm = plugs.flatMap(f => pinfo(f).masters.filter(x => !allActiveFiles(p).includes(x) && !plugs.includes(x)).map(x => [f, x]));
    return wrap(`Install ${esc(c.name)}`, `<dl class="kv" style="margin-bottom:12px"><dt>Version</dt><dd>${c.ver}</dd><dt>Plugins</dt><dd>${plugs.length ? plugs.map(f => `<span class="mono">${esc(f)}</span>`).join('<br>') : 'None · files only'}</dd>${d.ch && Object.keys(d.ch).length ? `<dt>Options</dt><dd>${esc(optLabels(d).join(' · ') || 'Defaults')}</dd>` : ''}<dt><label for="instG">Group</label></dt><dd><select id="instG" class="inp" data-in="instGroup" data-val="${d.g}" data-k="instG" style="height:34px">${p.groups.map(g => `<option value="${g.id}">${esc(g.name)}</option>`).join('')}</select></dd></dl>
      ${mm.length ? `${notice('warn', `${esc(mm[0][0])} requires ${esc(mm[0][1])}`, { details: 'It won’t load until that mod is enabled.', style: 'background:var(--raise2)', inline: true })}` : ''}<p>Plugins go to the end of the load order. Sort puts them in location.</p>`,
      (a.fomod ? btn('Back', { k: 'ghost', act: 'instBack', arg: '' }) : btn('Back', { k: 'ghost', act: 'instBack', arg: '' })) + btn('Install', { k: 'primary', icon: 'dl', act: 'instGo', arg: '' }), true);
  }
  if (d.step === 'busy') { const j = J.install; return wrap(`Installing ${esc(c ? c.name : a.file)}`, `${j ? jbar(j, 'Adding the files and the plugins. A big archive takes a while.') : '<p>Finishing</p>' + pbar(1)}`, btn('Cancel', { k: 'ghost', act: 'instCancel', arg: '' }), true); }
  if (d.step === 'error') return wrap('This archive is damaged', `${notice('err', `${esc(a.file)} can’t be opened`, { icon: 'err', details: `It looks like part of a split download. Download the whole file again, then install it.`, style: 'background:var(--raise2)', inline: true })}`, cdBtn('archive') + btn('Pick another', { k: 'ghost', act: 'instBack', arg: 'pick' }) + btn('Close', { k: 'primary', act: 'dlgClose', arg: '' }), true);
  return '';
}
/* the install-options dialog: the picture is the main part (click: full size), the choices sit under it */
function fomodPicOf(d) {
  if (d.t === 'ml') { const L = mlGet(d.list), m = L.mods.find(x => x.id === d.ids[0]), g = mlQs(m)[d.page], ch = d.ch[g.t], op = g.opts.find(x => x[0] === (Array.isArray(ch) ? ch[0] : ch)) || g.opts[0]; return { place: 'gs', o: { q: 'balanced', trees: false, look: g.opts.indexOf(op) % 2, seed: 'ml' + m.id + g.t + op[0] }, label: `${g.t}: ${op[1]}` }; }
  const a = ARCH[d.sel], g = a.fomod[d.page];
  const label = g.id === 'style' ? (d.ch.style === '2d' ? 'Flat scope overlay' : 'Real lens view') : g.id === 'ed' ? (d.ch.ed === 'full' ? 'Storms and dust wall' : 'Weather and skies') : g.id === 'enc' ? (d.ch.enc === 'more' ? 'Busier roads' : 'Quiet roads') : 'Patches for mods you have';
  return { place: g.id === 'ed' ? 'red' : 'gs', o: { q: 'balanced', trees: false, look: d.ch.ed === 'full' ? 1 : 0, seed: 'opt' + JSON.stringify(d.ch) }, label };
}
const fomodSvg = (p, style) => scene(p.place, { ...p.o, label: p.label }).replace('<svg ', `<svg style="${style}" `);
function fomodBlock(g, optsHtml, pic) {
  const kind = g.kind;
  return `<div class="fomod"><button type="button" class="fpic" data-act="picZoom" data-arg="" data-k="fpic" aria-label="${esc(pic.label)}. Open the picture full size">${fomodSvg(pic, 'width:100%;display:block')}<span class="fcap">${esc(pic.label)}<span class="fz">${ic('ext', 14)} Full size</span></span></button><div class="fopts" role="${kind === 'one' ? 'radiogroup' : 'group'}" aria-label="${esc(g.t)}">${optsHtml}</div></div>`;
}
/* the picture of the options page that is open, as the scene to draw: the place, quality, trees, look, the seed and the caption */
function fomodPic(d) { const p = fomodPicOf(d); return { kind: p.place, q: p.o.q, trees: !!p.o.trees, look: !!p.o.look, seed: p.o.seed, label: p.label }; }
/* the full-size picture as data (the scene to draw and its caption), or null when none is open; the Vue app draws it (demo-vue/src/dialogs/ZoomLayer.vue) */
function zoomModel() { const d = U.dlg; return U.fzoom && d ? fomodPic(d) : null; }
function zoomHTML() {
  const d = U.dlg; if (!d) return ''; const p = fomodPicOf(d);
  return `<div class="scrim zoomscrim" data-act="zoomClose" data-arg="" style="z-index:50"><button type="button" class="zoom" data-act="zoomClose" data-arg="" data-k="zoom" aria-label="${esc(p.label)}. Close the full size picture">${fomodSvg(p, 'width:100%;display:block;border-radius:12px')}<span class="fcap">${esc(p.label)}</span></button></div>`;
}
function instPlugins(d) {
  const a = ARCH[d.sel]; if (!a.mod) return [];
  let pl = CAT[a.mod].plugins.map(x => x[0]);
  if (a.mod === 'nsk' && d.ch.ed === 'full') pl = ['Nevada Skies - Full Edition.esp'];
  (d.ch.patch || []).forEach(x => pl.push({ wmx: 'B42 Optics - WMX.esp', wrp: 'B42 Optics - WRP.esp', jsue: 'The Living Desert - JSUE.esp' }[x]));
  return pl;
}
function optLabels(d) { const a = ARCH[d.sel]; if (!a.fomod) return []; return a.fomod.flatMap(g => g.opts.filter(o => g.kind === 'one' ? d.ch[g.id] === o[0] : (d.ch[g.id] || []).includes(o[0])).map(o => o[1])); }

/* search or go to */
function palItems() {
  const it = [['Home', 'home', 'nav', 'home'], ['Installed', 'mods', 'nav', 'mods'], ['Collections', 'box', 'nav', 'colls'], ['Versions', 'clock', 'nav', 'vers'], ['Load order', 'load', 'nav', 'load'], ['LOD', 'lod', 'nav', 'far'], ['Side by side', 'camera', 'nav', 'pics'], ['Benchmarks', 'bolt', 'nav', 'bench'], ['Stability tests', 'shield', 'nav', 'stab'], ['Game settings', 'sliders', 'nav', 'game'], ['System', 'versions', 'nav', 'system'], ['Doctor', 'doctor', 'nav', 'doctor'], ['Settings', 'settings', 'nav', 'settings'],
    ['Play', 'play', 'play', ''], ['Install mod…', 'plus', 'install', ''], ['Sort the load order', 'load', 'sortGo', ''], ['Build the LOD', 'lod', 'farBuild', 'go'], ['Run a stability test', 'shield', 'stabGo', 'pal'], ['Run the benchmark', 'bolt', 'benchGo', 'pal'], ['Check for updates', 'refresh', 'checkUpdates', 'go'], ['New profile…', 'plus', 'profNew', ''], ['Add a collection from Nexus…', 'link', 'nxcOpen', ''], ['Import a collection…', 'plus', 'mlImport', ''], ['Export this profile as a collection…', 'up', 'mlExport', ''], ['Nexus key', 'key', 'nxGo', ''], ['Make a bug report…', 'archive', 'bundleOpen', '']];
  S.profiles.forEach(p => it.push([`Switch to ${p.name}`, 'user', 'profSwitch', p.id]));
  P().mods.forEach(m => it.push([CAT[m.id].name, 'mods', 'findMod', m.id]));
  const q = U.pal.q.toLowerCase();
  return it.filter(x => !q || x[0].toLowerCase().includes(q)).slice(0, 9);
}
/* the palette as data: the text, the chosen row and the rows (icon, label, what it is); the Vue app draws it (demo-vue/src/dialogs/PaletteDialog.vue) */
function palModel() {
  const items = palItems(); U.pal.i = Math.min(U.pal.i, Math.max(0, items.length - 1));
  return { q: U.pal.q, i: U.pal.i, items: items.map(x => ({ icon: x[1], label: x[0], kind: x[2] === 'nav' ? 'Page' : x[2] === 'findMod' ? 'Mod' : x[2] === 'profSwitch' ? 'Profile' : 'Action' })) };
}
function palHTML() {
  const m = palModel(), items = m.items;
  return `<div class="dlg pal" role="dialog" aria-modal="true" aria-label="Search or go to…" data-act="noop" data-arg="">${srch('Search or go to…', 'Pages, actions, profiles, mods', U.pal.q, 'palQ', 'palIn', 'id="palIn" role="combobox" aria-expanded="true" aria-controls="palList" autocomplete="off"')}<div id="palList" role="listbox">${items.map((x, i) => `<button type="button" role="option" aria-selected="${i === m.i}" class="pi ${i === m.i ? 'on' : ''}" data-act="palGo" data-arg="${i}">${ic(x.icon, 16)}<span>${esc(x.label)}</span><span class="k">${x.kind}</span></button>`).join('') || '<div class="muted" style="padding:10px 12px">Nothing found.</div>'}</div></div>`;
}

/* hidden panel (Ctrl+Shift+D) that sets up failure and warning situations for testing */
const SCEN = [['game', 'Game folder missing', 'Play and Doctor fail on the game check'], ['engine', 'Engine files damaged', 'Fails the engine check; Repair fixes it'], ['disk', 'Low disk space', 'Storage warns; TTW install is blocked'], ['dl', 'Downloads fail', 'Update and engine install stop with an error'], ['stab', 'Next stability test crashes', 'The test fails in Freeside'], ['fo3', 'Fallout 3 not found', 'TTW step 1 fails until you browse'], ['dev', 'Local development build', 'Versions show as a development build with the commit; no update is offered']];
/* the test situations as data (demo-vue/src/parts/ScenPanel.vue): each with its name, what it does and whether it is on */
function scenModel() { return SCEN.map(([id, title, desc]) => ({ id, title, desc, on: !!S.g.scen[id] })); }
function scenHTML() {
  return `<div class="scen" role="dialog" aria-label="Test situations"><div style="display:flex;align-items:center;margin-bottom:8px"><b>Test situations</b><span style="margin-left:auto">${btn('', { k: 'ghost', cls: 'icon', icon: 'x', act: 'scenClose', arg: '', title: 'Close (Ctrl+Shift+D)' })}</span></div><div class="rows">${scenModel().map(m => `<div class="r click" data-act="scen" data-arg="${m.id}"><div style="flex:1"><div class="nm" style="white-space:normal">${m.title}</div><div class="sub">${m.desc}</div></div>${sw(m.on, 'scen', m.id, m.title)}</div>`).join('')}</div>
  <div class="cca">${btn('Add play history', { k: 'ghost', cls: 'sm', act: 'scenHistory', arg: '' })}${btn('TTW update', { k: 'ghost', cls: 'sm', act: 'scenTtwUpd', arg: '' })}</div></div>`;
}
