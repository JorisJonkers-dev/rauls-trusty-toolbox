/* SPDX-License-Identifier: GPL-3.0-only */
/* ===== core: helpers, stored state, model rules, jobs, rendering loop ===== */
const ic = (n, s = 18, cls = '') => `<svg class="i ${cls}" width="${s}" height="${s}" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">${I[n] || ''}</svg>`;
I.ext = '<path d="M14 4h6v6M20 4l-9 9M18 14v4.5c0 .8-.7 1.5-1.5 1.5h-11C4.7 20 4 19.3 4 18.5v-11C4 6.7 4.7 6 5.5 6H10"/>';
I.code = '<path d="M8.5 7L3.5 12l5 5M15.5 7l5 5-5 5M13.5 4.5l-3 15"/>';
I.flask = '<path d="M9 3.5h6M10 3.5v5.2L4.6 18.2c-.6 1.1.2 2.3 1.4 2.3h12c1.2 0 2-1.2 1.4-2.3L14 8.7V3.5M7.4 14h9.2"/>';
I.camera = '<rect x="3" y="7" width="18" height="13" rx="2.4"/><circle cx="12" cy="13.5" r="3.6"/><path d="M8.5 7l1.4-2.5h4.2L15.5 7"/>';
I.trash = '<path d="M4.5 7h15M9.5 7V4.5h5V7M6.5 7l1 12.5c.1.8.7 1.5 1.5 1.5h6c.8 0 1.4-.7 1.5-1.5L17.5 7M10 11v6M14 11v6"/>';
I.edit = '<path d="M4 20h4.2L19.4 8.8a2.4 2.4 0 00-3.4-3.4L4.8 16.6 4 20z"/>';
I.dup = '<rect x="8" y="8" width="12" height="12" rx="2.2"/><path d="M16 8V5.8C16 4.8 15.2 4 14.2 4H5.8C4.8 4 4 4.8 4 5.8v8.4c0 1 .8 1.8 1.8 1.8H8"/>';
I.shield = '<path d="M12 3l7.5 3v5.4c0 4.6-3.2 8.2-7.5 9.6-4.3-1.4-7.5-5-7.5-9.6V6z"/><path d="M8.6 12.2l2.4 2.4 4.4-4.8"/>';
I.drive = '<rect x="3" y="13" width="18" height="7" rx="2"/><path d="M5 13l2.2-7.4c.2-.6.8-1.1 1.5-1.1h6.6c.7 0 1.3.5 1.5 1.1L19 13M16.5 16.5h.01"/>';
I.archive = '<rect x="3.5" y="4" width="17" height="5" rx="1.4"/><path d="M5 9v9.2c0 .8.6 1.3 1.3 1.3h11.4c.7 0 1.3-.5 1.3-1.3V9M10 13h4"/>';
I.sliders = '<path d="M4 7h10M18 7h2M4 17h4M12 17h8"/><circle cx="16" cy="7" r="2.2"/><circle cx="10" cy="17" r="2.2"/>';
I.user = '<circle cx="12" cy="8.5" r="3.8"/><path d="M4.5 20.5c.9-3.8 3.9-6 7.5-6s6.6 2.2 7.5 6"/>';
I.redo = '<path d="M15 7l4.5 4.5L15 16M19 11.5H9.5a5 5 0 000 10H12"/>';
I.folderplus = I.folder + '<path d="M12 11v5M9.5 13.5h5"/>';

const esc = s => String(s == null ? '' : s).replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;').replace(/"/g, '&quot;');
const attrs = o => Object.entries(o).filter(([, v]) => v !== undefined && v !== null && v !== false).map(([k, v]) => v === true ? k : `${k}="${esc(v)}"`).join(' ');
/* a button: btn(label, {k: primary|sec|ghost|danger, icon, act, arg, dis, title, busy, key, cls, aria}) */
/* One icon per action, used by every button. verb: [icon, label, busy label]. */
const ACTIONS = {
  install: ['box', 'Install', 'Installing'], rebuild: ['refresh', 'Rebuild', 'Rebuilding'], download: ['dl', 'Download', 'Downloading'],
  update: ['up', 'Update', 'Updating'], delete: ['trash', 'Delete', 'Deleting'], open: ['ext', 'Open', 'Opening'], run: ['play', 'Run', 'Running'],
  cancel: ['x', 'Cancel', 'Cancelling'], stop: ['stop', 'Stop', 'Stopping'], browse: ['folder', 'Browse', 'Browsing'], edit: ['edit', 'Edit', 'Saving'],
  find: ['search', 'Find', 'Finding'], copy: ['copy', 'Copy', 'Copying'], undo: ['undo', 'Undo', 'Undoing'], add: ['plus', 'Add', 'Adding'], retry: ['refresh', 'Retry', 'Retrying'], restore: ['undo', 'Restore', 'Restoring']
};
/* abtn(verb, o): the action button. Icon always, busy = spinner + "Verbing…" (animated dots), disabled while running. */
const abtn = (verb, o = {}) => btn(o.label, { k: verb === 'delete' ? 'danger' : verb === 'install' ? 'primary' : 'sec', ...o, verb });
const btn = (label, o = {}) => { if (o.verb) { const v = ACTIONS[o.verb]; o = { ...o, icon: o.icon || v[0] }; label = o.busy ? v[2] : (label === undefined || label === null ? v[1] : label); o.dis = o.dis || o.busy; } if (o.busy && label) label = String(label).replace(/[….]+$/, '') + '<span class="dots" aria-hidden="true"></span>'; return `<button type="button" ${attrs({ class: `btn ${o.k || ''} ${o.cls || ''} ${o.busy ? 'busy' : ''}`, 'data-act': o.act, 'data-arg': o.arg, 'data-k': o.key || (o.act ? `${o.act}:${o.arg ?? ''}` : undefined), disabled: !!o.dis, title: o.title, 'aria-label': o.aria || (!label ? o.title : undefined), 'aria-haspopup': o.pop, 'aria-expanded': o.exp })}>${o.icon ? ic(o.busy ? 'refresh' : o.icon, 18) : ''}${label ? `<span>${label}</span>` : ''}</button>`; };
/* runSplit(o): the Run button with its settings. Both halves are one primary button in the accent colour, a thin divider between
   them; the left half runs, the caret opens the run's settings menu (the page menu 'pact', anchored at pmenu:<menu>). */
const runSplit = o => `<span class="pacts split run">${btn(o.label || 'Run', { k: 'primary', icon: o.icon || 'play', act: o.act, arg: o.arg || '', dis: o.dis, busy: o.busy, title: o.title })}${btn('', { k: 'primary', cls: 'icon', icon: 'chevd', act: 'pmenu', arg: o.menu, key: 'pmenu:' + o.menu, pop: 'menu', exp: !!(U.menu && U.menu.anchor === 'pmenu:' + o.menu), title: o.menuTitle || 'Settings of the run', dis: o.busy })}</span>`;
/* banner(kind, icon, title, text, actions): kind info | ok | warn | err. The one banner. */
const banner = (kind, icon, title, text = '', actions = '') => `<div class="banner ${kind}" role="${kind === 'err' || kind === 'warn' ? 'alert' : 'status'}"><span class="bi">${ic(icon, 22)}</span><div><div class="bt">${title}</div>${text ? `<div class="bs">${text}</div>` : ''}</div>${actions ? `<div class="ba">${actions}</div>` : ''}</div>`;
/* notice(kind, text, { act, details, dlgActs }): the one-line banner. Secondary actions (dlgActs) sit in the Details dialog. An icon, one short sentence (an ellipsis, the full text on hover), at most one
   action, and a "Details" link when there is more to say: the details open in a dialog with Copy details and Open log. kind: info | warn | err | ok */
const NOTICE_IC = { info: 'info', warn: 'warn', err: 'err', ok: 'ok', acc: 'refresh' };
/* NOTICES: the Details dialog of each notice, as data: { title, text, copy, acts: [{ label, k, icon, act, arg, key }] }. The legacy dialog and the
   Vue dialog (demo-vue/src/dialogs/NoticeDialog.vue) both draw from noticeModel(). */
const NOTICES = {};
const plainText = h => String(h == null ? '' : h).replace(/<[^>]+>/g, '').replace(/&lt;/g, '<').replace(/&gt;/g, '>').replace(/&quot;/g, '"').replace(/&#39;/g, "'").replace(/&amp;/g, '&');
/* the buttons of a piece of button HTML (btn(...)) as data, in order */
function btnsData(html) {
  const norm = h => { const e = document.createElementNS('http://www.w3.org/2000/svg', 'svg'); e.innerHTML = h; return e.innerHTML; };
  const t = document.createElement('template'); t.innerHTML = html || '';
  return [...t.content.querySelectorAll('button')].map(b => {
    const svg = b.querySelector('svg'), inner = svg ? svg.innerHTML : '', k = ['primary', 'danger', 'ghost', 'sec'].find(c => b.classList.contains(c)) || 'sec';
    return { label: (b.textContent || '').trim(), k, icon: svg ? Object.keys(I).find(n => norm(I[n]) === inner) || '' : '', act: b.dataset.act || '', arg: b.dataset.arg || '', key: b.dataset.k || '' };
  });
}
function noticeModel(d) {
  const n = NOTICES[d.id] || { title: 'Details', text: '', copy: undefined, acts: [] };
  return { title: plainText(n.title), text: n.text, copy: n.copy || '', acts: n.acts };
}
function notice(kind, text, o = {}) {
  /* acts: any number of buttons; the primary one (else the last) stays on the line, the others move into the Details dialog. A segmented control stays whole. */
  if (o.acts) { const bs = /class="seg\b/.test(o.acts) ? null : o.acts.match(/<button\b[\s\S]*?<\/button>/g); if (!bs || bs.length < 2) o.act = o.act || o.acts; else { const k = bs.findIndex(x => /class="btn primary\b/.test(x)), i = k < 0 ? bs.length - 1 : k; o.act = bs[i]; o.dlgActs = (o.dlgActs || '') + bs.filter((_, n) => n !== i).join(''); } }
  if (o.dlgActs && !o.details) o.details = ' ';
  /* inside a dialog the dialog is already the details: the text stays under the sentence, and there is no Details link */
  if (o.inline) return `<div class="notice inl ${kind}"${o.style ? ` style="${o.style}"` : ''} role="${kind === 'err' || kind === 'warn' ? 'alert' : 'status'}">${ic(o.icon || NOTICE_IC[kind], 18, o.cls != null ? o.cls : '')}<span class="nb"><span class="nt">${text}</span>${o.details && o.details.trim() ? `<span class="nd">${o.details}</span>` : ''}</span>${o.act ? `<span class="na">${o.act}</span>` : ''}</div>`;
  const id = o.id || 'n' + hash(kind + text); if (o.details) NOTICES[id] = { title: o.title || String(text).split(':')[0], text: plainText(o.details), copy: o.copy, acts: btnsData(o.dlgActs) };
  return `<div class="notice ${kind}"${o.style ? ` style="${o.style}"` : ''} role="${kind === 'err' || kind === 'warn' ? 'alert' : 'status'}">${ic(o.icon || NOTICE_IC[kind], 18, o.cls != null ? o.cls : '')}<span class="nt" title="${esc(String(text).replace(/<[^>]+>/g, ''))}">${text}</span>${o.details ? `<button type="button" class="lnk" data-act="noticeMore" data-arg="${id}" data-k="noticeMore:${id}">Details</button>` : ''}${o.act ? `<span class="na">${o.act}</span>` : ''}</div>`;
}
/* statTile(label, value, cls) and statTiles([...]): the figure tiles. cls: okc | warnc | errc | '' */
const statTile = (label, value, cls = '') => `<div class="stile"><div class="sl">${label}</div><div class="sv ${cls}">${value}</div></div>`;
const statTiles = (tiles, style = '') => `<div class="stiles"${style ? ` style="${style}"` : ''}>${tiles.map(t => statTile(...t)).join('')}</div>`;
/* catCard({ icon, title, desc, meta, action, done }): the catalog card of the install dialog. Footer: the meta as plain muted text, the action on the right in a fixed slot (the Install button, or status('ok', 'Installed')). */
const catCard = ({ icon = 'box', title, desc, meta, action, done }) => `<div class="pcard cat ${done ? 'done' : ''}"><span class="pt"><span class="muted" style="display:inline-flex">${ic(icon, 18)}</span>${title}</span><span class="pd" title="${esc(String(desc).replace(/<[^>]+>/g, ''))}">${desc}</span><span class="pf"><span class="pm muted">${meta}</span><span class="pa">${action}</span></span></div>`;
/* cnt(n, kind?): the one count chip. Small, quiet, rounded; tabular numbers; kind warn | err | ok tints it. */
/* count chip carrying the full "X of Y verb" text; the tint follows the state: ok when complete, err when some failed, warn when some need attention, quiet otherwise */
const cntOf = (x, y, verb, o = {}) => cnt(`${x} of ${y} ${verb}`, 'gcnt ' + (o.err ? 'err' : o.warn ? 'warn' : y > 0 && x >= y ? 'ok' : ''), o.title);
const cnt = (n, k = '', title) => `<span class="cnt ${k}"${title ? ` title="${esc(title)}"` : ''}>${n}</span>`;
/* siteName(url): the site a mod comes from, from the host of its link. One map of known hosts; any other host is shown bare. */
const SITES = { 'nexusmods.com': 'Nexus Mods', 'mod.pub': 'mod.pub', 'github.com': 'GitHub', 'moddb.com': 'ModDB', 'gamebanana.com': 'GameBanana', 'patreon.com': 'Patreon', 'drive.google.com': 'Google Drive', 'dropbox.com': 'Dropbox', 'loverslab.com': 'LoversLab', 'itch.io': 'itch.io' };
const siteName = url => { const h = (String(url || '').match(/^https?:\/\/(?:www\.)?([^/:?#]+)/i) || [])[1]; if (!h) return ''; const k = h.toLowerCase(); return SITES[k] || (Object.entries(SITES).find(([d]) => k.endsWith('.' + d)) || [])[1] || k; };
const siteMark = name => name ? `<span class="smark" aria-hidden="true">${esc(String(name).trim()[0].toUpperCase())}</span>` : '';
/* status labels, approved B (2026-12-10): a tag that carries a state (ok, warn, err, info, pend) draws as the status icon plus text;
   a tag without a state (a plain label such as Latest, Current, Bundle) stays a quiet tag. */
const TAG_ST = { ok: 'ok', warn: 'warn', err: 'err', info: 'info', pend: 'wait' };
const tag = (t, k = '', icon) => TAG_ST[k] ? status(TAG_ST[k], t) : `<span class="tag ${k}">${icon ? ic(icon, 14) : ''}${t}</span>`;
/* status(kind, label?): the one status component, an icon plus an optional label. stt, leading icons and row states all come from it. */
const ST = { ok: ['ok', 'okc'], warn: ['warn', 'warnc'], fail: ['err', 'errc'], err: ['err', 'errc'], info: ['info', 'infoc'], off: ['off', 'muted'], run: ['refresh', 'accc'], wait: ['off', 'muted'], lock: ['lock', 'muted'], hand: ['hand', 'warnc'], dl: ['dl', 'muted'], ready: ['box', 'accc'] };
const status = (k, label, o = {}) => { const [i, c] = ST[k] || ST.off, size = o.size || 16; return `<span class="stt ${c} ${label ? '' : 'iconly'}"${label ? '' : ` role="img" aria-label="${esc(o.title || k)}"`}${o.title ? ` title="${esc(o.title)}"` : ''}>${ic(i, size, k === 'run' ? 'spin' : '')}${label ? `<span>${label}</span>` : ''}</span>`; };
const stt = (k, t) => status(k, t);
const sw = (on, act, arg, label, dis) => `<button type="button" class="sw" role="switch" ${attrs({ 'aria-checked': on === 'mixed' ? 'mixed' : String(!!on), 'data-act': act, 'data-arg': arg, 'data-k': `${act}:${arg}`, 'aria-label': label, title: label, disabled: !!dis })}></button>`;
const cbx = (on, act, arg, label) => `<button type="button" class="cb ${on === 'mixed' ? 'mixed' : ''}" role="checkbox" ${attrs({ 'aria-checked': on === 'mixed' ? 'mixed' : String(!!on), 'data-act': act, 'data-arg': arg, 'data-k': `${act}:${arg}`, 'aria-label': label })}>${on === 'mixed' ? '<span class="dash"></span>' : on ? ic('check', 15) : ''}</button>`;
const seg = (items, cur, act, label) => `<div class="segc" role="group" aria-label="${esc(label)}">${items.map(([v, t]) => `<button type="button" aria-pressed="${v === cur}" data-act="${act}" data-arg="${v}" data-k="${act}:${v}">${t}</button>`).join('')}</div>`;
/* xbar(id, opts): THE progress bar. Segments done / skipped / failed, a label, N of M, a percent, elapsed and ETA, and a legend when skipped or failed exist.
   opts: { label, noun, done, total, skipped, failed, rate (items per second; omit to estimate from updates), start (ms), meta: ['count','pct','elapsed','eta'], still, bare }
   const b = xbar('install', { label: 'Installing', total: 120 }); host.innerHTML = b.html(); b.update({ done: 40, skipped: 2 });  // repaints [data-xbar="install"] */
const SEGC = { ok: 'var(--ok)', ready: 'var(--accent)', there: 'var(--info)', fail: 'var(--err)', skip: 'var(--warn)' };
const XBARS = {};
const fmtT = s => { s = Math.max(0, Math.round(s)); return s >= 3600 ? `${Math.floor(s / 3600)}h ${String(Math.floor(s % 3600 / 60)).padStart(2, '0')}m` : s >= 60 ? `${Math.floor(s / 60)}m ${String(s % 60).padStart(2, '0')}s` : `${s}s`; };
function xbar(id, o = {}) {
  const b = XBARS[id] = XBARS[id] || { id, samples: [], rate: null };
  Object.assign(b, { label: '', noun: '', done: 0, skipped: 0, failed: 0, total: 1, meta: ['count', 'pct', 'elapsed', 'eta'], start: Date.now() }, b.o || {}, o); b.o = { ...(b.o || {}), ...o };
  b.update = p => {
    Object.assign(b, p); const t = p.now || Date.now(), n = b.done + b.skipped + b.failed, last = b.samples[b.samples.length - 1];
    if (last && t > last[0] && n > last[1]) { const r = (n - last[1]) / ((t - last[0]) / 1000); b.rate = b.rate == null ? r : b.rate * .7 + r * .3; }
    if (!last || n !== last[1]) b.samples.push([t, n]); if (b.samples.length > 12) b.samples.shift();
    b.now = t; b.paint(); return b;
  };
  b.html = () => xbarHTML(b, id);
  b.paint = () => { const el = document.querySelector(`[data-xbar="${CSS.escape(id)}"]`); if (el) el.outerHTML = b.html(); };
  return b;
}
/* field(o): THE text field. The label lives inside the field: where a placeholder would be while empty, small at the top-left once focused or filled, and it stays.
   o: { id, label, value, type, hint, error, icon, trail (html), dis, ro, mono, attrs (raw attributes: data-in, data-val, data-k, maxlength), cls }
   The hint or the error is one line under the field. Floating is pure CSS (:placeholder-shown), so a re-render never loses it. */
const field = o => { const id = o.id || 'f' + Math.random().toString(36).slice(2, 7), bad = !!o.error; return `<div class="fldw ${o.cls || ''}"><div class="fld ${bad ? 'bad' : ''} ${o.dis ? 'dis' : ''} ${o.icon ? 'hasi' : ''} ${o.trail ? 'hast' : ''}">${o.icon ? `<span class="fi">${ic(o.icon, 18)}</span>` : ''}<div class="fb"><input id="${esc(id)}" class="fin ${o.mono ? 'mono' : ''}" type="${o.type || 'text'}" placeholder="${esc(o.ph || " ")}" value="${esc(o.value || '')}" autocomplete="off" spellcheck="false" ${o.dis ? 'disabled' : ''} ${o.ro ? 'readonly' : ''} ${bad ? 'aria-invalid="true"' : ''} ${o.hint || bad ? `aria-describedby="${esc(id)}-h"` : ''} ${o.attrs || ''}><label for="${esc(id)}">${o.label}</label></div>${o.trail ? `<span class="ft">${o.trail}</span>` : ''}</div>${o.hint || bad ? `<div class="fh ${bad ? 'err' : ''}" id="${esc(id)}-h" ${bad ? 'role="alert"' : ''}>${o.error || o.hint}</div>` : ''}</div>`; };
/* the one search field: the same shaded pill, icon and height wherever it is used */
const srch = (label, ph, val, inName, key, attrs = '') => `<label class="srch">${ic('search', 16)}<span class="sr-only">${label}</span><input type="search" placeholder="${ph}" value="${esc(val)}" data-val="${esc(val)}" data-in="${inName}" data-k="${key}" ${attrs}></label>`;
/* one way to show a path: right-aligned and cut at the start, so the folder or file name stays visible; the full path is the tooltip */
const pth = s => `<span class="pth" title="${esc(s)}"><bdi>${esc(s)}</bdi></span>`;
const fold = (on, act, arg, label) => `<button type="button" class="fold ${on ? 'on' : ''}" aria-expanded="${!!on}" aria-label="${esc(label)}" data-act="${act}" data-arg="${arg}" data-k="${act}:${arg}">${ic('chev', 16)}</button>`;
const sech = (title, right = '', o = {}) => `<div class="sech ${o.click ? 'click' : ''}" ${o.click ? `data-act="${o.click[0]}" data-arg="${o.click[1]}"` : ''}><span class="t">${title}</span><span class="r8">${/^\d+$/.test(String(right).trim()) ? cnt(String(right).trim()) : right}</span>${o.fold !== undefined ? fold(o.fold, o.click[0], o.click[1], (o.fold ? 'Fold ' : 'Unfold ') + o.plain) : ''}</div>`;
const plural = (n, a, b) => `${n} ${n === 1 ? a : (b || a + 's')}`;
const hl = (text, q) => { const t = esc(text); if (!q) return t; const i = text.toLowerCase().indexOf(q.toLowerCase()); if (i < 0) return t; return esc(text.slice(0, i)) + '<mark>' + esc(text.slice(i, i + q.length)) + '</mark>' + esc(text.slice(i + q.length)); };
const MON = ['Jan', 'Feb', 'Mar', 'Apr', 'May', 'Jun', 'Jul', 'Aug', 'Sep', 'Oct', 'Nov', 'Dec'];
const fdate = t => { const d = new Date(t); return `${d.getDate()} ${MON[d.getMonth()]}`; };
const ftime = t => { const d = new Date(t); return `${String(d.getHours()).padStart(2, '0')}:${String(d.getMinutes()).padStart(2, '0')}`; };
const ago = t => { const m = Math.round((Date.now() - t) / 60000); if (m < 1) return 'just now'; if (m < 60) return `${m} min ago`; const h = Math.round(m / 60); if (h < 24) return `${h} h ago`; const d = Math.round(h / 24); return d === 1 ? 'yesterday' : `${d} days ago`; };
const dayLabel = t => { const d0 = new Date(); d0.setHours(0, 0, 0, 0); const dd = Math.floor((d0 - new Date(t).setHours(0, 0, 0, 0)) / 864e5); return dd <= 0 ? 'Today' : dd === 1 ? 'Yesterday' : fdate(t); };
const hm = mins => mins < 1 ? `${Math.max(1, Math.round(mins * 60))} s` : (mins = Math.round(mins)) < 60 ? `${mins} min` : `${Math.floor(mins / 60)} h${mins % 60 ? ' ' + (mins % 60) + ' min' : ''}`;
/* time since a start (ms timestamp), for hm(): hm takes minutes, never seconds */
const sinceMins = start => (Date.now() - start) / 60000;
const DAY = 864e5;
const clone = o => JSON.parse(JSON.stringify(o));
const uid = () => Math.random().toString(36).slice(2, 8);
const rnd = seed => () => { seed = (seed * 16807) % 2147483647; return (seed - 1) / 2147483646; };
const hash = s => { let h = 2166136261; for (const c of s) h = Math.imul(h ^ c.charCodeAt(0), 16777619); return (h >>> 0) % 2147483646 + 1; };

/* ===== plugin facts ===== */
let PIDX = null; /* plugin file -> [mod id, entry]; rebuilt when a mod joins CAT */
const pinfo = f => {
  if (!PIDX) { PIDX = new Map(); for (const [id, m] of Object.entries(CAT)) m.plugins.forEach(p => { if (!PIDX.has(p[0])) PIDX.set(p[0], [id, p]); }); }
  const hit = PIDX.get(f); if (hit) { const p = hit[1]; return { f, mod: hit[0], rank: p[1], masters: p[2], note: p[3] }; }
  if (EXTRA_PLUGINS[f]) { const e = EXTRA_PLUGINS[f]; return { f, mod: e[3], rank: e[0], masters: e[1], note: e[2] }; }
  return { f, mod: null, rank: 99, masters: [], note: '' };
};

/* ===== stored state ===== */
const KEY = 'rauls-toolbox-state-2';
const store = {
  load() { try { const s = localStorage.getItem(KEY); return s ? JSON.parse(s) : null; } catch (e) { return null; } },
  save() { try { localStorage.setItem(KEY, JSON.stringify(S)); } catch (e) { /* storage blocked: state stays in memory */ } },
  clear() { try { localStorage.removeItem(KEY); } catch (e) { /* ignore */ } }
};

let LIBG = null; /* shared group ids for the seeded library */
function seedProfile(sd) {
  const now = Date.now();
  if (!LIBG) LIBG = LIB.map(([name]) => ({ id: name === 'Ungrouped' ? 'ug' : uid(), name }));
  const groups = LIBG.map(g => ({ ...g, open: sd.open.includes(g.name) }));
  const mods = [];
  LIB.forEach(([, ids], i) => ids.forEach(id => mods.push({ id, on: sd.on.includes(id), g: groups[i].id, at: now - (i === 4 ? 4 : 9) * DAY, opts: id === 'b42' ? ['3D scopes', 'Weapon Mods Expanded patch'] : [] })));
  let plugins = [];
  mods.forEach(m => CAT[m.id].plugins.forEach(p => plugins.push({ f: p[0], on: true })));
  plugins.push({ f: 'B42 Optics - WMX.esp', on: true });
  plugins.sort((a, b) => pinfo(a.f).rank - pinfo(b.f).rank);
  const vis = plugins.filter(x => sd.on.includes(pinfo(x.f).mod));
  sd.swap.forEach(([a, b]) => { const ia = plugins.indexOf(vis[a]), ib = plugins.indexOf(vis[b]); [plugins[ia], plugins[ib]] = [plugins[ib], plugins[ia]]; });
  const p = { id: sd.id, name: sd.name, blurb: sd.blurb, groups, mods, plugins, ttwOn: sd.ttw, far: { q: sd.q, fine: null, built: null },
    stable: [], dismissed: [], bench: [], stab: [], pics: [], events: [], created: now - 12 * DAY, example: true };
  const n = sd.bench.length;
  sd.bench.forEach((avg, i) => p.bench.push({ t: now - (n - i) * 2 * DAY, avg, low: Math.round(avg * 0.64), ft: +(1000 / avg).toFixed(1), p99: +(1000 / avg * 1.7).toFixed(1), ex: true }));
  if (sd.id === 'beaut') { p.events.push({ t: now - 5 * DAY, label: 'Wasteland Flora Overhaul installed' }); p.events.push({ t: now - 3 * DAY, label: 'Engine 0.24.0' }); }
  if (sd.id === 'vplus') p.events.push({ t: now - 3 * DAY, label: 'Engine 0.24.0' });
  if (sd.id === 'hard') p.events.push({ t: now - 3 * DAY, label: 'Tougher Traders installed' });
  if (sd.stable) { const sg = sig(p, false); p.stable.push({ sig: sg, t: now - 2 * DAY }); p.stab.push({ t: now - 2 * DAY, ok: true, cells: 40, crashes: 0, hitches: 2, mins: 7, ex: true }); }
  else p.stab.push({ t: now - 2 * DAY, ok: false, cells: 23, crashes: 1, hitches: 4, mins: 4, where: 'Freeside', ex: true });
  seedVersions(p, sd);
  p.pics.push({ id: uid(), t: now - 4 * DAY, label: 'Earlier', q: sd.q === 'high' ? 'balanced' : sd.q, look: 0, ex: true });
  p.pics.push({ id: uid(), t: now - 1 * DAY, label: 'Latest', q: sd.q, look: 1, ex: true });
  p.pics.forEach((r, i) => { r.vid = p.versions[i === 0 ? 0 : p.versions.length - 1].id; });
  return p;
}
/* versions: the player saves one after changing mods, order or game settings; reverting moves "current", newer ones stay */
const vsnap = p => clone({ mods: p.mods.map(m => ({ id: m.id, on: m.on, g: m.g })), plugins: p.plugins, ttwOn: p.ttwOn, ttwParts: p.ttwParts || {}, far: { q: p.far.q, fine: p.far.fine }, groups: p.groups });
/* a version is the whole profile: its mods, which are on and which group they are in, the group names and order, the plugins, TTW and LOD.
   Restoring one aspect is the same code the whole restore uses, so a line in "Changes" undoes exactly that line. */
const snIdx = (list, id) => { const i = list.findIndex(x => x.id === id); return i < 0 ? 1e6 : i; };
/* a mod removed since the version comes back from its archive, which stays in the downloads after a delete; a mod with no archive stays out */
function restoreMod(p, sn, id) {
  const sm = sn.mods.find(x => x.id === id); if (!sm || p.mods.some(m => m.id === id) || !archiveKept(id)) return false;
  p.mods.push({ id, on: sm.on, g: sm.g, at: Date.now(), opts: [] });
  sn.plugins.forEach(sx => { if (pinfo(sx.f).mod === id && !p.plugins.some(y => y.f === sx.f)) p.plugins.push({ f: sx.f, on: sx.on }); });
  return true;
}
const archiveKept = id => !!CAT[id];
/* a mod added since the version goes out of the profile with its plugins */
function takeOutMod(p, id) { p.mods = p.mods.filter(m => m.id !== id); p.plugins = p.plugins.filter(x => pinfo(x.f).mod !== id); }
/* one group as the version has it: a name, or it comes back where it was, or it goes and its mods go to Ungrouped */
function restoreGroup(p, sn, id) {
  const sg = sn.groups.find(g => g.id === id), i = p.groups.findIndex(g => g.id === id);
  if (sg && i < 0) p.groups.splice(Math.min(sn.groups.indexOf(sg), p.groups.length), 0, { ...clone(sg), open: !!sg.open });
  else if (sg) p.groups[i].name = sg.name;
  else if (i >= 0) { const to = p.groups.find(g => g.id === 'ug') || p.groups.find(g => g.id !== id); p.groups.splice(i, 1); if (to) p.mods.forEach(m => { if (m.g === id) m.g = to.id; }); }
}
const restoreGroupOrder = (p, sn) => p.groups.sort((a, b) => snIdx(sn.groups, a.id) - snIdx(sn.groups, b.id));
/* the enabled state and group of each mod that is in the profile */
function restoreMembers(p, sn, only) {
  const ids = new Set(p.groups.map(g => g.id));
  p.mods.forEach(m => { if (only && m.id !== only) return; const sm = sn.mods.find(x => x.id === m.id); if (!sm) return; m.on = sm.on; if (ids.has(sm.g)) m.g = sm.g; });
}
function restoreModOrder(p, sn) { p.mods.sort((a, b) => snIdx(sn.mods, a.id) - snIdx(sn.mods, b.id)); }
function restorePluginOrder(p, sn) { const pIdx = f => { const i = sn.plugins.findIndex(y => y.f === f); return i < 0 ? 1e6 : i; }; p.plugins.forEach(x => { const sx = sn.plugins.find(y => y.f === x.f); if (sx) x.on = sx.on; }); p.plugins.sort((a, b) => pIdx(a.f) - pIdx(b.f)); }
/* the whole profile back to a version */
function applySnap(p, sn) {
  p.mods.filter(m => !sn.mods.some(x => x.id === m.id)).map(m => m.id).forEach(id => takeOutMod(p, id));
  sn.mods.forEach(sm => restoreMod(p, sn, sm.id));
  [...new Set([...sn.groups.map(g => g.id), ...p.groups.map(g => g.id)])].forEach(id => restoreGroup(p, sn, id));
  restoreGroupOrder(p, sn);
  restoreMembers(p, sn);
  restoreModOrder(p, sn);
  restorePluginOrder(p, sn);
  p.ttwOn = sn.ttwOn; p.ttwParts = clone(sn.ttwParts || {});
  if (sn.far) { p.far.q = sn.far.q; p.far.fine = clone(sn.far.fine); }
}
/* shared library: installed mods, group names, membership and group order follow the profile that changed them */
function syncShared(src) {
  S.profiles.forEach(q => {
    if (q === src) return;
    const open = new Map(q.groups.map(g => [g.id, g.open]));
    q.groups = src.groups.map(g => ({ ...g, open: open.has(g.id) ? open.get(g.id) : g.open }));
    const lib = new Map(src.mods.map(m => [m.id, m]));
    const gone = q.mods.filter(m => !lib.has(m.id)).map(m => m.id);
    q.mods = q.mods.filter(m => lib.has(m.id));
    q.mods.forEach(m => { const l = lib.get(m.id); m.g = l.g; m.opts = clone(l.opts); m.at = l.at; });
    src.mods.forEach(l => { if (!q.mods.some(m => m.id === l.id)) { q.mods.push({ id: l.id, on: false, g: l.g, at: l.at, opts: clone(l.opts) }); src.plugins.filter(x => pinfo(x.f).mod === l.id).forEach(x => { if (!q.plugins.some(y => y.f === x.f)) q.plugins.push({ f: x.f, on: true }); }); } });
    (q.versions || []).forEach(v => { const have = new Set(v.snap.mods.map(m => m.id)); const add = src.mods.filter(l => !have.has(l.id)); if (add.length) { add.forEach(l => v.snap.mods.push({ id: l.id, on: false, g: l.g })); v.snap.groups = clone(q.groups); } });
    const keep = new Set(src.plugins.map(x => x.f));
    q.plugins = q.plugins.filter(x => keep.has(x.f) || !gone.includes(pinfo(x.f).mod));
  });
}
function libraryCopy() { const src = P(); return { groups: clone(src.groups), mods: src.mods.map(m => ({ ...clone(m), on: false })), plugins: clone(src.plugins) }; }
function seedVersions(p, sd) {
  const now = Date.now(), full = vsnap(p);
  const drop = { vplus: 'lrf', beaut: 'wfo', hard: 'tt' }[sd.id];
  const first = clone(full); first.mods.find(m => m.id === drop).on = false;
  const tAdd = { vplus: 6, beaut: 5, hard: 3 }[sd.id];
  const v1 = { id: 'v' + uid(), t: now - 10 * DAY, name: 'First version', summary: `Started with ${first.mods.filter(m => m.on).length} mods enabled`, snap: first };
  const v2 = { id: 'v' + uid(), t: now - tAdd * DAY, name: `${CAT[drop].name} enabled`, summary: `${CAT[drop].name} enabled`, snap: full };
  p.versions = [v1, v2]; p.cur = v2.id;
  const vAt = t => (t >= v2.t ? v2 : v1).id;
  p.bench.forEach(r => { r.vid = vAt(r.t); }); p.stab.forEach(r => { r.vid = vAt(r.t); });
  if (sd.id === 'hard') { const sg1 = sig({ ...p, ...first }, true); p.stable.push({ sig: sg1, t: now - 8 * DAY }); p.stab.unshift({ t: now - 8 * DAY, ok: true, cells: 40, crashes: 0, hitches: 3, mins: 20, ex: true, vid: v1.id }); }
}
function ensureVersions(p) { if (!p.versions || !p.versions.length) { const v = { id: 'v' + uid(), t: Date.now(), name: 'First version', summary: p.mods.length ? `${plural(p.mods.length, 'mod')}` : 'Empty profile', snap: vsnap(p) }; p.versions = [v]; p.cur = v.id; } }
function vdiff(a, b) {
  const out = [], A = new Map(a.mods.map(m => [m.id, m])), B = new Map(b.mods.map(m => [m.id, m]));
  const add = b.mods.filter(m => !A.has(m.id)).length, rem = a.mods.filter(m => !B.has(m.id)).length;
  if (add) out.push(`+${plural(add, 'mod')}`); if (rem) out.push(`−${plural(rem, 'mod')}`);
  const on = b.mods.filter(m => A.has(m.id) && A.get(m.id).on !== m.on);
  if (on.length) out.push(on.length === 1 ? `${CAT[on[0].id].name} ${on[0].on ? 'enabled' : 'disabled'}` : `${on.length} mods enabled or disabled`);
  const common = x => x.filter(id => A.has(id) && B.has(id));
  const ord = p => modsInOrder(p).map(m => m.id), pl = p => p.plugins.map(x => x.f);
  const pa = new Set(a.plugins.map(x => x.f)), pb = new Set(b.plugins.map(x => x.f));
  if (common(ord(a)).join() !== common(ord(b)).join() || pl(a).filter(f => pb.has(f)).join() !== pl(b).filter(f => pa.has(f)).join()) out.push('order changed');
  const pOn = b.plugins.filter(x => pa.has(x.f) && a.plugins.find(y => y.f === x.f).on !== x.on).length; if (pOn) out.push(`${plural(pOn, 'plugin')} enabled or disabled`);
  if (a.ttwOn !== b.ttwOn) out.push(`TTW ${b.ttwOn ? 'enabled' : 'disabled'}`);
  else if (JSON.stringify(a.ttwParts || {}) !== JSON.stringify(b.ttwParts || {})) out.push('TTW parts enabled or disabled');
  if (a.far && JSON.stringify(a.far) !== JSON.stringify(b.far)) out.push('LOD settings changed');
  return out.slice(0, 3).join(', ');
}
/* a version is made only when the player saves: a change just marks the profile as changed (p.pending holds what changed) */
function recordVersion(p) {
  ensureVersions(p);
  const cur = p.versions.find(v => v.id === p.cur) || p.versions[p.versions.length - 1];
  p.pending = vdiff(cur.snap, vsnap(p)) || null;
  if (typeof lodReuse === 'function') lodReuse(p);
}
const vName = v => v.name || vLabel(v.t);
function saveVersion(p, name) { /* name null: update the current version in location */
  ensureVersions(p);
  const s = vsnap(p), cur = p.versions.find(v => v.id === p.cur);
  if (name) { const v = { id: 'v' + uid(), t: Date.now(), name, summary: p.pending || 'Saved', snap: s }; p.versions.push(v); p.cur = v.id; }
  else { cur.snap = s; cur.t = Date.now(); cur.summary = p.pending || cur.summary; }
  p.pending = null;
  lodReuse(p);
}
const vLabel = t => `${dayLabel(t)} ${ftime(t)}`;
function vStatus(p, v) {
  const runs = p.stab.filter(r => r.vid === v.id);
  if (runs.some(r => r.ok) || p.stable.some(x => x.sig === sig({ ...p, ...v.snap }))) return 'pass';
  return runs.length ? 'fail' : 'untested';
}
const lastStable = p => (p.versions || []).slice().sort((a, b) => b.t - a.t).find(v => v.id !== p.cur && vStatus(p, v) === 'pass');
function emptyProfile(name) {
  const L = S && S.profiles && S.profiles.length ? libraryCopy() : { groups: [{ id: 'ug', name: 'Ungrouped', open: true }], mods: [], plugins: [] };
  return { id: 'p' + uid(), name, blurb: '', groups: L.groups, mods: L.mods, plugins: L.plugins, ttwOn: false,
    far: { q: 'balanced', fine: null, built: null }, stable: [], dismissed: [], bench: [], stab: [], pics: [], events: [], created: Date.now(), versions: null };
}
function fresh() {
  return {
    v: 1,
    wiz: { step: 0, done: false, game: null, store: null, engine: false, fo3: null, ttw: null, prof: 'beaut', far: null, q: 'high' },
    g: { gamePath: null, gameOk: false, fo3Path: null, storePath: null, storeFree: 0, cache: 3.2, ttwInstalled: false, ttwVer: '3.4', ttwFile: 'TTW_3.4.0.mpi', ttwUpdate: false,
      engine: '0.24.0', builds: ['0.24.0', '0.23.0'], tbVer: '0.5.0', lastCheck: 0, autoCheck: true, motion: true, hc: false, big: false, mlAt: Date.now() - 2 * DAY, mlNew: 0,
      sessions: [], docRun: null, scen: { game: false, engine: false, disk: false, dl: false, stab: false, fo3: false, dev: false } },
    profiles: SEED.map(seedProfile), active: 'beaut'
  };
}
let S = null;

/* transient UI state */
const U = { stabSuite: 'ext', logRun: '0', page: 'home', q: '', filt: 'all', lq: '', lfilt: 'all', open: {}, secs: { mlBundled: true, mlNexus: true, mlMine: true, builtin: false, ttwgrp: true, gengrp: true, details: false, sessions: false, stablelist: false, fulllog: false, adv: false, lbase: false, lttw: false, engines: false }, menu: null, dlg: null, toasts: [],
  pal: null, scen: false, drag: null, undo: {}, play: null, run: null, sortPrev: null, ttwFlow: null, vopen: null, picPlace: 'gs', picWorld: 'nv', picAll: false, picQ: '', picMode: 'two', pan: { x: 0, y: 0 }, picA: null, picB: null, zoom: 1, logF: 'all', logQ: '', logOpen: {}, doc: null, focus: null, wizFind: null };

const P = () => S.profiles.find(p => p.id === S.active) || S.profiles[0];
const prof = id => S.profiles.find(p => p.id === id);

/* ===== model rules ===== */
const ttwActive = p => S.g.ttwInstalled && p.ttwOn;
const groupOrder = p => p.groups;
/* mods in display order (group by group); row numbers follow this order */
const modsInOrder = p => { const out = []; p.groups.forEach(g => p.mods.forEach(m => { if (m.g === g.id) out.push(m); })); return out; };
const visPlugins = p => p.plugins.filter(x => { const i = pinfo(x.f); const m = p.mods.find(mm => mm.id === i.mod); return m ? m.on : true; });
/* the TTW DLCs can be disabled one by one; their plugins follow */
const TTWPM = { 'Anchorage.esm': 'anchorage', 'ThePitt.esm': 'pitt', 'BrokenSteel.esm': 'steel', 'PointLookout.esm': 'lookout', 'Zeta.esm': 'zeta' };
const ttwFiles = p => TTWP.filter(f => !TTWPM[f] || (p.ttwParts || {})[TTWPM[f]] !== false);
const allActiveFiles = p => [...BASE, ...(ttwActive(p) ? ttwFiles(p) : []), ...visPlugins(p).filter(x => x.on).map(x => x.f)];
function sig(p, ttw = ttwActive(p)) { return (ttw ? 'T;' : ';') + modsInOrder(p).filter(m => m.on).map(m => m.id).join(',') + '|' + visPlugins(p).filter(x => x.on).map(x => x.f).join(','); }
const farSig = p => (ttwActive(p) ? 'T;' : ';') + p.mods.filter(m => m.on && CAT[m.id].kind !== 'dll').map(m => m.id).sort().join(',');
const stableNow = p => !p.mods.some(m => m.on) || p.stable.some(s => s.sig === sig(p));
const missingMasters = p => { const act = new Set(allActiveFiles(p)); const out = []; visPlugins(p).filter(x => x.on).forEach(x => pinfo(x.f).masters.forEach(m => { if (!act.has(m)) out.push([x.f, m]); })); return out; };
const sortedPlugins = p => { const arr = p.plugins.slice(); return arr.map((x, i) => [x, i]).sort((a, b) => (pinfo(a[0].f).rank - pinfo(b[0].f).rank) || (a[1] - b[1])).map(x => x[0]); };
const sortMoves = p => { const vis = visPlugins(p).map(x => x.f); let sorted = sortedPlugins(p).map(x => x.f).filter(f => vis.includes(f)); const lock = new Set(p.plugins.filter(x => x.lock).map(x => x.f)); if (lock.size) { const free = sorted.filter(f => !lock.has(f)); sorted = vis.map(f => lock.has(f) ? f : free.shift()); } const moves = []; vis.forEach((f, i) => { const j = sorted.indexOf(f); if (j !== i) moves.push([f, i - j]); }); return { moves, sorted }; };
const outOfOrder = p => sortMoves(p).moves.length;
/* a built LOD is kept with what it was built from; a version with the same inputs reuses it */
const LOD_GEN = () => PARTS.find(c => c.id === 'lodwright').cur;
const lodKey = p => [allActiveFiles(p).join(','), p.far.q, JSON.stringify(p.far.fine), LOD_GEN()].join('|');
/* the example profiles start with built LODs: Beautiful and Hardcore, and an older Hardcore version that shares Beautiful's */
const lodPool = () => {
  if (S.g.lods) return S.g.lods;
  S.g.lods = [];
  const bu = prof('beaut'), ha = prof('hard');
  [[bu, 1.8], [ha, 1.1]].forEach(([p, size]) => { if (!p || p.far.built) return; ensureVersions(p); p.far.built = { sig: farSig(p), q: p.far.q, fine: null, t: Date.now() - 2 * DAY, size, n: p.mods.filter(m => m.on).length }; lodRecord(p, p.far.built); });
  if (bu && ha && bu.far.built && bu.far.built.eid && ha.versions.length > 1) { const e = S.g.lods.find(x => x.id === bu.far.built.eid), old = ha.versions.slice().sort((a, b) => a.t - b.t)[0]; if (e && old.id !== ha.cur && !e.users.some(u => u.pid === ha.id && u.vid === old.id)) e.users.push({ pid: ha.id, vid: old.id }); }
  return S.g.lods;
};
const lodUsers = (pid, vid) => lodPool().filter(e => e.users.some(u => u.pid === pid && u.vid === vid));
function lodRecord(p, b) {
  lodPool().forEach(e => { e.users = e.users.filter(u => !(u.pid === p.id && u.vid === p.cur)); }); S.g.lods = lodPool().filter(e => e.users.length);
  b.key = lodKey(p); b.gen = LOD_GEN(); b.np = allActiveFiles(p).length; b.eid = 'l' + uid();
  S.g.lods.push({ id: b.eid, key: b.key, size: b.size, q: b.q, fine: !!b.fine, gen: b.gen, np: b.np, users: [{ pid: p.id, vid: p.cur }] });
}
function lodReuse(p) {
  if (J['far:' + p.id]) return; const key = lodKey(p), b = p.far.built, e = lodPool().find(x => x.key === key && (!b || x.id !== b.eid)) || (b && b.key === key ? lodPool().find(x => x.id === b.eid) : null);
  if (!e) return;
  if (!b || b.eid !== e.id) p.far.built = { sig: farSig(p), q: p.far.q, fine: clone(p.far.fine), t: Date.now(), size: e.size, n: p.mods.filter(m => m.on).length, key: e.key, gen: e.gen, np: e.np, eid: e.id };
  if (p.cur && !e.users.some(u => u.pid === p.id && u.vid === p.cur)) e.users.push({ pid: p.id, vid: p.cur });
}
const lodSrc = p => { const b = p.far.built, e = b && lodPool().find(x => x.id === b.eid), f = e && e.users[0]; if (!f || (f.pid === p.id && f.vid === p.cur)) return ''; const pr = prof(f.pid), v = pr && pr.versions.find(x => x.id === f.vid); return pr && v ? `${pr.name} · ${vName(v)}` : 'an earlier version'; };
const GB = x => x < 0.1 ? '< 0.1 GB' : x.toFixed(1) + ' GB';
const vSize = (p, v) => lodUsers(p.id, v.id).reduce((a, e) => a + e.size, 0) + 0.2 * p.pics.filter(r => r.vid === v.id).length + 0.05;
const vShare = (p, v) => { const sh = lodUsers(p.id, v.id).filter(e => e.users.length > 1).map(e => { const o = e.users.find(u => !(u.pid === p.id && u.vid === v.id)), pr = prof(o.pid), ov = pr && pr.versions.find(x => x.id === o.vid); return pr && ov ? `${pr.name} · ${vName(ov)}` : 'another version'; }); return sh.length ? `Shared: its LOD is also used by ${sh.join(', ')}. Shared data counts once in the total.` : 'Its own files'; };
const profSize = p => { const es = new Set(); p.versions.forEach(v => lodUsers(p.id, v.id).forEach(e => es.add(e))); return [...es].reduce((a, e) => a + e.size, 0) + 0.2 * p.pics.length + 0.05 * p.versions.length; };
/* what deleting versions of a profile removes: the LOD builds nobody else uses go, the others stay */
function delInfo(p, vids) {
  const vs = p.versions.filter(v => vids.includes(v.id)), gone = new Set(vids), es = [];
  vs.forEach(v => lodUsers(p.id, v.id).forEach(e => { if (!es.includes(e)) es.push(e); }));
  const rows = es.map(e => { const other = e.users.find(u => !(u.pid === p.id && gone.has(u.vid))), pr = other && prof(other.pid), ov = pr && pr.versions.find(x => x.id === other.vid); return { e, kept: other ? (pr && ov ? `${pr.name} · ${vName(ov)}` : 'another version') : '' }; });
  const pics = p.pics.filter(r => gone.has(r.vid)), ben = p.bench.filter(r => gone.has(r.vid)), stab = p.stab.filter(r => gone.has(r.vid));
  const frees = vs.length * 0.05 + 0.2 * pics.length + rows.filter(r => !r.kept).reduce((a, r) => a + r.e.size, 0);
  return { vs, rows, pics, ben, stab, frees };
}
function farState(p) {
  lodPool();
  if (J['far:' + p.id]) return 'building';
  const b = p.far.built; if (!b) return 'never';
  if (b.sig !== farSig(p) || (b.key && b.key !== lodKey(p))) return 'stale-mods';
  if (b.q !== p.far.q || JSON.stringify(b.fine) !== JSON.stringify(p.far.fine)) return 'stale-q';
  return 'ok';
}
/* the LOD fine-tune values a quality stands for, and the ones in force */
const farBase = q => ({ tex: { performance: 256, balanced: 512, high: 1024 }[q], dist: { performance: 2, balanced: 3, high: 5 }[q], trees: { performance: 'sparse', balanced: 'normal', high: 'dense' }[q], plants: q === 'high' });
const farEff = f => f.fine || farBase(f.q);
const qLabel = p => p.far.fine ? 'Custom' : QUAL[p.far.q][0];
const farSize = p => { let s = QUAL[p.far.q][1]; if (p.far.fine) s = +(s * (0.6 + p.far.fine.tex / 1024 * 0.4 + p.far.fine.dist * 0.08)).toFixed(1); return s + (p.mods.some(m => m.on && m.id === 'wfo') ? 0.3 : 0) + (ttwActive(p) ? 0.8 : 0); };
const storeLow = () => S.g.storeFree < 20;
const TTW_GB = 25, ttwRoom = free => free >= TTW_GB;
const gameOk = () => S.g.gameOk && !S.g.scen.game;
/* A Toolbox built from a local checkout is a development build: it says so wherever its version shows, with the commit,
   its engine is built from source, and no update (Toolbox or engine) is offered (ADR-0026, decision 6). The test
   situation "Local development build" turns it on. */
const DEV_COMMIT = '3f9a1c2', DEV_WHY = 'This is a local development build, made from a checkout, so it is not updated. Updates are for release builds: install a release to get them.';
const isDev = () => !!S.g.scen.dev;
const tbNow = () => isDev() ? '0.0.0' : S.g.tbVer;
const tbShown = v => isDev() ? `${v} (local development build, commit ${DEV_COMMIT})` : v;
const engShown = v => isDev() ? `${v} (built from source)` : v;
const TB = () => PARTS.find(c => c.id === 'toolbox'), updAvail = () => !isDev() && S.g.tbVer !== TB().nw;

/* play checks: one list feeds Home, the Play flow and the Doctor */
function checks(p = P()) {
  const mm = missingMasters(p), ooo = outOfOrder(p), fs = farState(p), on = p.mods.filter(m => m.on).length;
  const L = [];
  L.push(gameOk() ? { id: 'game', n: 'Fallout: New Vegas', st: 'ok', t: 'Found' } : { id: 'game', n: 'Fallout: New Vegas', st: 'fail', t: 'Not found', why: 'Game folder not found', fix: ['Find the game…', 'pickFolder', 'fnv'] });
  L.push(storeLow() ? { id: 'store', n: 'Toolbox storage', st: 'warn', t: `${S.g.storeFree} GB free`, why: 'Low on space', fix: ['Free up space…', 'cleanCache', ''] } : { id: 'store', n: 'Toolbox storage', st: 'ok', t: 'OK', chip: `${S.g.storeFree} GB free` });
  L.push(S.g.scen.engine ? { id: 'engine', n: 'Engine', st: 'fail', t: 'Damaged', why: '3 engine files changed', fix: ['Repair engine', 'repairEngine', ''] } : { id: 'engine', n: 'Engine', st: 'ok', t: 'OK', chip: S.g.engine });
  if (!p.ttwOn) L.push({ id: 'ttw', n: 'Tale of Two Wastelands', st: 'ok', t: 'Not used' });
  else if (!S.g.ttwInstalled) L.push({ id: 'ttw', n: 'Tale of Two Wastelands', st: 'warn', t: 'Not installed', why: 'This profile uses TTW', fix: ['Install TTW…', 'ttwStart', ''] });
  else L.push({ id: 'ttw', n: 'Tale of Two Wastelands', st: 'ok', t: 'Installed', chip: S.g.ttwVer });
  L.push({ id: 'mods', n: 'Mods', st: 'ok', t: 'OK', chip: `${on} of ${p.mods.length} enabled` });
  if (mm.length) L.push({ id: 'load', n: 'Load order', st: 'fail', t: 'Missing master', why: `${mm[0][0]} requires ${mm[0][1]}`, fix: ['Show load order', 'nav', 'load'] });
  else if (ooo) L.push({ id: 'load', n: 'Load order', st: 'warn', t: `${ooo} out of order`, why: 'Not sorted', fix: ['Sort…', 'sortGo', ''] });
  else L.push({ id: 'load', n: 'Load order', st: 'ok', t: 'OK', chip: plural(allActiveFiles(p).length, 'plugin') });
  if (fs === 'ok') L.push({ id: 'far', n: 'LOD', st: 'ok', t: 'Up to date' });
  else if (fs === 'building') L.push({ id: 'far', n: 'LOD', st: 'info', t: 'Building' });
  else L.push({ id: 'far', n: 'LOD', st: 'warn', t: fs === 'never' ? 'Not built' : 'Out of date', why: fs === 'never' ? 'Far away looks flat' : fs === 'stale-q' ? 'Quality changed' : 'Mods changed since the build', fix: [fs === 'never' ? 'Build LOD' : 'Rebuild LOD', 'farBuild', 'go'] });
  if (S.g.modsLater) { const WL = wizListOf(S.wiz), n = WL ? wizModsLeft() : 0; if (!WL) L.push({ id: 'modslater', n: 'Mods not complete', st: 'warn', t: 'No collection yet', why: 'Setup was left before the collection was imported', fix: ['Import a collection', 'mlImport', ''] }); else if (n) L.push({ id: 'modslater', n: 'Mods not complete', st: 'warn', t: `${plural(n, 'mod')} missing`, why: 'Setup was left before the mods were done', fix: ['Finish the mods', 'mlOpen', WL.id] }); else S.g.modsLater = false; }
  if (stableNow(p)) L.push({ id: 'stab', n: 'This version', st: 'ok', t: p.mods.length ? 'Tested stable' : 'Nothing to test' });
  else L.push({ id: 'stab', n: 'This version', st: 'warn', t: 'Not tested yet', why: 'This version has no stability test', fix: ['Run stability test', 'stabGo', ''] });
  return L;
}

/* ===== undo, events ===== */
const snap = p => clone({ groups: p.groups, mods: p.mods, plugins: p.plugins, ttwOn: p.ttwOn, ttwParts: p.ttwParts || {} });
function change(label, fn, o = {}) {
  const p = P(); const s = snap(p);
  fn(p);
  syncShared(p);
  recordVersion(p);
  (U.undo[p.id] = U.undo[p.id] || []).push({ label, s });
  if (U.undo[p.id].length > 30) U.undo[p.id].shift();
  if (o.event) p.events.push({ t: Date.now(), label: o.event });
  if (/^(Deleted|Installed)\b/.test(label) && o.toast !== false) toast(o.toast || label, true); /* only removals and installs say so, with Undo */
  commit();
}
function undo() {
  const p = P(); const st = U.undo[p.id]; if (!st || !st.length) return;
  const u = st.pop(); U.toasts = U.toasts.filter(t => t.text !== u.label); Object.assign(p, clone(u.s)); syncShared(p); recordVersion(p); commit();
}

/* ===== jobs: timed mock work with progress ===== */
const J = {};
let tickT = null;
function job(key, dur, done, extra = {}) {
  J[key] = { start: Date.now(), dur, p: 0, done, ...extra };
  if (!tickT) tickT = setInterval(tick, 120);
  render();
}
function cancelJob(key) { const j = J[key]; delete J[key]; j && j.end && j.end(); render(); }
function tick() {
  const now = Date.now(); let any = false;
  for (const k of Object.keys(J)) {
    const j = J[k]; j.p = Math.min(1, (now - j.start) / j.dur);
    if (j.failAt && j.p >= j.failAt) { delete J[k]; j.fail && j.fail(); continue; }
    if (j.p >= 1) { delete J[k]; j.done && j.done(); j.end && j.end(); } else any = true;
  }
  if (U.run) any = true;
  if (!any && !Object.keys(J).length) { clearInterval(tickT); tickT = null; }
  render();
}
const jp = k => J[k] ? J[k].p : 0;

/* ===== the one progress widget of every long job, as a video player shows it =====
   The step line centred just above a full-width bar (4 px gap), then one row under the bar: time taken at its left end,
   the percentage centred, time left (-9:12) at its right end. The same padding all round; the title of a job never
   carries the percentage. The time left is smoothed, says "estimating" until it exists and never goes negative. */
const clockT = s => { s = Math.max(0, Math.floor(s)); const h = Math.floor(s / 3600), m = Math.floor(s % 3600 / 60), r = s % 60; return h ? `${h}:${String(m).padStart(2, '0')}:${String(r).padStart(2, '0')}` : `${m}:${String(r).padStart(2, '0')}`; };
function jobEta(j) {
  const el = (Date.now() - j.start) / 1000;
  if (j.p >= 1) j.tot = el;
  else if (j.p >= .02 && el >= 3) { const pr = el / j.p; j.tot = j.tot == null ? pr : j.tot + (pr - j.tot) * .15; }
  return { el, left: j.tot == null ? null : j.tot - el };
}
/* THE bar renderer (xbar, jbar, pbar, segbar and the job card all come through here, one look): the label above (optional), the segmented bar, and under it three
   slots, left | centre | right. Each slot is optional and is text or a function of the state: { n, T, pct, done, skipped, failed, elapsed, eta, elapsedText, etaText, item, size, step }.
   The centre is the percentage unless given. A kind sets sensible defaults for the left and right slot:
     time      elapsed | percent | time left           (the default, as before)
     download  File N of M · item | percent | bytes done of total · time left
     install   Mod N of M · item  | percent | time left
     build     the step           | percent | time left
   b: { label, kind, left, centre, right, item, size, step, total, done, skipped, failed | segs, pct, elapsed, eta, still, bare, ind, counts, incomplete } */
const XPRE = {
  time: { left: s => s.elapsedText, right: s => s.etaClock },
  download: { left: s => `File ${Math.min(s.n + 1, s.T)} of ${s.T}${s.item ? ' · ' + s.item : ''}`, right: s => [s.size, s.etaText].filter(Boolean).join(' · ') },
  install: { left: s => `Mod ${Math.min(s.n + 1, s.T)} of ${s.T}${s.item ? ' · ' + s.item : ''}`, right: s => s.etaText },
  build: { left: s => s.step || '', right: s => s.etaText }
};
function xbarHTML(b, id = '') {
  const T = Math.max(1, b.total || 100), segs = b.segs || [['ok', b.done || 0], ['skip', b.skipped || 0], ['fail', b.failed || 0]], n = b.segs ? segs.filter(s => s[0] !== 'miss').reduce((a, s) => a + s[1], 0) : (b.done || 0) + (b.skipped || 0) + (b.failed || 0);
  const pct = b.pct != null ? b.pct : Math.round(n / T * 100), now = b.now || Date.now(), el = b.elapsed != null ? b.elapsed : (now - (b.start || now)) / 1000;
  const rate = b.o && b.o.rate != null ? b.o.rate : b.rate, eta = b.eta !== undefined ? b.eta : (rate && n < T ? (T - n) / rate : null), still = b.still && b.elapsed == null;
  const etaText = still ? '' : eta == null ? 'estimating' : eta <= 1 ? 'almost done' : `${fmtT(eta)} left`, etaClock = still ? '' : eta == null ? 'estimating' : eta <= 1 ? 'almost done' : '-' + clockT(Math.ceil(eta));
  const st = { n, T, pct, done: b.done || 0, skipped: b.skipped || 0, failed: b.failed || 0, elapsed: el, eta, elapsedText: still ? '' : clockT(el), etaText, etaClock, item: b.item || '', size: b.size || '', step: b.step || '' };
  const pre = XPRE[b.kind || 'time'], slot = (v, d) => { const x = v !== undefined ? v : d; return typeof x === 'function' ? x(st) : x || ''; };
  const L = slot(b.left, pre.left), C = slot(b.centre, `${pct} %`), R = slot(b.right, pre.right);
  const sk = (segs.find(s => s[0] === 'skip' || s[0] === 'hitch') || [0, 0])[1], fl = (segs.find(s => s[0] === 'fail') || [0, 0])[1];
  const kind = k => ({ skip: 'hitch', done: 'ok' }[k] || k), seg = ([k, v, l]) => v > 0 ? `<i class="s-${kind(k)}" style="width:${Math.max(v / T * 100, .6).toFixed(2)}%" title="${l || ''}${l ? ': ' + v : ''}"></i>` : '';
  const bar = `<div class="pb seg ${b.incomplete ? 'incomplete' : ''} ${b.ind ? 'ind' : ''} ${b.cls || ''}" ${b.bare && id ? `data-xbar="${esc(id)}"` : ''} role="progressbar" aria-valuemin="0" aria-valuemax="${T}" aria-valuenow="${n}">${b.ind ? '<i></i>' : segs.map(seg).join('')}</div>`;
  if (b.bare) return bar;
  const legend = sk || fl ? `<div class="xlg">${sk ? `<span><i style="background:var(--warn)"></i>skipped ${sk}</span>` : ''}${fl ? `<span><i style="background:var(--err)"></i>failed ${fl}</span>` : ''}</div>` : '';
  const counts = b.counts ? `<div class="jpn">${b.counts.map(([i, c, l, k]) => `<span class="${k || ''}">${ic(i, 14)} <b>${c}</b> ${l}</span>`).join('')}</div>` : '';
  return `<div class="jp xbar" ${id ? `data-xbar="${esc(id)}"` : ''}>${b.label ? `<div class="jps">${b.label}</div>` : ''}${bar}${L || C || R ? `<div class="jpr"><span class="jpt jl">${L}</span><b class="jpp">${C}</b><span class="jpt jr">${R}</span></div>` : ''}${legend}${counts}</div>`;
}
/* jbar(job, label, cls, counts, opts): the job bar, now a thin adapter over the shared bar */
function jbar(j, step, cls = '', counts = null, opts = {}) {
  const e = opts.still ? null : jobEta(j), tot = j.total || 0, pp = Math.round(j.p * 100), nf = j.failed || 0, nh = (j.hitch || 0) + (j.skipped || 0);
  let segs, T;
  if (j.segs) { segs = j.segs; T = Math.max(1, tot); }
  else { const wf = Math.min(100, nf / Math.max(1, tot) * 100), wh = Math.min(100 - wf, nh / Math.max(1, tot) * 100); segs = [['ok', Math.max(0, pp - wf - wh)], ['hitch', wh], ['fail', wf]]; T = 100; }
  return xbarHTML({ label: step, total: T, segs, pct: pp, elapsed: e ? e.el : null, eta: e ? (e.left == null ? null : e.left) : undefined, still: !!opts.still, bare: !!opts.bare, counts, incomplete: opts.incomplete, cls, kind: 'time', start: Date.now(), ...(opts.slots || {}) });
}
/* pbar(p, kind): a plain bar. kind: warn | err | ind */
const pbar = (p, cls = '') => xbarHTML({ total: 100, bare: true, ind: /ind/.test(cls), segs: [[/err/.test(cls) ? 'fail' : /warn/.test(cls) ? 'skip' : 'ready', Math.max(2, Math.round(p * 100))]] });
/* segbar(parts, total, big): segments for a group header */
const segbar = (parts, total) => xbarHTML({ total: Math.max(1, total), bare: true, segs: parts });

/* The job card: what a long job is for, and how far it is. One row (kind icon, title, state on the right, at most one action), the
   bar under it at full width, then one muted line of meta and time left. States: idle, running, paused, failed, done. */
const JOBST = { idle: ['wait', 'Waiting'], running: ['run', 'Running'], paused: ['off', 'Paused'], failed: ['err', 'Failed'], done: ['ok', 'Done'] };
function jobCard(o) {
  /* o: { kind (icon), title, state, stateText, act, more, j (job: p, start, total, failed, skipped), bar: { kind: download | install | build | time, left, centre, right, item, size, step } } */
  const st = o.state || 'running', [k, t] = JOBST[st], j = o.j || { p: 0, start: Date.now() };
  const e = st === 'running' ? jobEta(j) : null, tot = j.total || 100, pp = Math.round(j.p * 100), nf = j.failed || 0, nh = (j.hitch || 0) + (j.skipped || 0);
  const segs = [['ok', Math.max(0, Math.round(j.p * tot) - nf - nh)], ['hitch', nh], ['fail', nf]];
  const bar = xbarHTML({ total: tot, segs, pct: pp, elapsed: e ? e.el : null, eta: e ? (e.left == null ? null : e.left) : undefined, still: st !== 'running', cls: st === 'failed' ? 'bad' : '', kind: 'time', ...(o.bar || {}) });
  return `<div class="card sunk jcard st-${st}" role="status" aria-label="${esc(o.title)}: ${t}"><div class="jh"><span class="jk">${ic(o.kind || 'box', 18)}</span><b class="jt" title="${esc(o.title)}">${esc(o.title)}</b>${status(k, o.stateText || t)}${o.act ? `<span class="ja">${o.act}</span>` : ''}</div>${bar}${o.more || ''}</div>`;
}

/* ===== the running jobs: the one source of the sidebar spinner and the floating snackbars =====
   Long jobs only: [key prefix, the page that shows it, the sidebar item that carries the spinner, the action that cancels it]. */
const LONGJOBS = [['bench:', 'bench', 'bench', 'jobCancel'], ['stab:', 'stab', 'stab', 'jobCancel'], ['pics:', 'pics', 'pics', 'jobCancel'], ['far:', 'far', 'far', 'farCancel'], ['ttw', 'ttw', 'mods', 'jobCancel'], ['nxc', 'colls', 'colls', 'nxcCancel'], ['mlrun', 'colls', 'colls', 'mlCancel']];
/* A running job's snackbar: its icon and the button to its page. One row; Cancel and the bar stay on the page. */
const JOBLOOK = { stab: ['flask', 'Show test'], bench: ['bolt', 'Show benchmark'], pics: ['camera', 'Show pictures'], far: ['lod', 'Show LOD'], colls: ['box', 'Show collection'], ttw: ['dl', 'Show install'] };
function runningJobs() {
  return Object.keys(J).map(k => { const m = LONGJOBS.find(([pre]) => pre.endsWith(':') ? k.startsWith(pre) : k === pre); return m && { key: k, label: J[k].label || 'Working', step: J[k].step || '', p: J[k].p, page: m[1], nav: m[2], cancel: m[3] }; }).filter(Boolean);
}

/* ===== toasts ===== */
/* A toast about a failure shows the error mark, any other the info mark: every snackbar has this first column. */
const toastBad = text => /could not|couldn.t|failed|error/i.test(text);
/* Toasts: at most three, newest last; the same text refreshes the existing one; hovering or focusing a toast pauses its timer; closing clears the timer. */
const TOAST_T = {};
const toastArm = (id, ms) => { const t = TOAST_T[id] || (TOAST_T[id] = {}); clearTimeout(t.h); t.end = Date.now() + ms; t.left = ms; t.h = setTimeout(() => { delete TOAST_T[id]; U.toasts = U.toasts.filter(x => x.id !== id); render(); }, ms); };
const toastDrop = id => { const t = TOAST_T[id]; if (t) clearTimeout(t.h); delete TOAST_T[id]; U.toasts = U.toasts.filter(x => x.id !== id); };
function toast(text, withUndo = false) {
  const ms = withUndo ? 6000 : 4000, dup = U.toasts.find(t => t.text === text && !!t.undo === !!withUndo);
  if (dup) { toastArm(dup.id, ms); return; }
  const id = uid(); U.toasts.push({ id, text, undo: withUndo });
  while (U.toasts.length > 3) toastDrop(U.toasts[0].id);
  toastArm(id, ms);
}
{ const idOf = n => { const t = n && n.closest ? n.closest('.toast[data-key]') : null; return t ? t.dataset.key : null; };
  const pause = id => { const t = id && TOAST_T[id]; if (t && t.h) { clearTimeout(t.h); t.h = 0; t.left = Math.max(1500, t.end - Date.now()); } };
  const resume = id => { const t = id && TOAST_T[id]; if (t && !t.h) toastArm(id, t.left || 2000); };
  document.addEventListener('pointerover', ev => { const id = idOf(ev.target); if (id && id !== idOf(ev.relatedTarget)) pause(id); });
  document.addEventListener('pointerout', ev => { const id = idOf(ev.target); if (id && id !== idOf(ev.relatedTarget)) resume(id); });
  /* a toast can move or vanish from under a still pointer (its neighbours leave), so no pointerout arrives: any pointer move frees the paused ones it is no longer over */
  document.addEventListener('pointermove', ev => { for (const id of Object.keys(TOAST_T)) { const t = TOAST_T[id]; if (t.h) continue; const over = [...document.querySelectorAll(`.toast[data-key="${id}"]`)].some(el => { const r = el.getBoundingClientRect(); return (ev.clientX >= r.left && ev.clientX <= r.right && ev.clientY >= r.top && ev.clientY <= r.bottom) || el.contains(document.activeElement); }); if (!over) resume(id); } });
  document.addEventListener('focusin', ev => pause(idOf(ev.target)));
  document.addEventListener('focusout', ev => resume(idOf(ev.target))); }

/* ===== render loop with a small DOM morph (keeps focus, inputs and running animations) ===== */
function syncAttrs(a, b) {
  for (const at of [...a.attributes]) if (!b.hasAttribute(at.name)) a.removeAttribute(at.name);
  for (const at of [...b.attributes]) if (a.getAttribute(at.name) !== at.value) a.setAttribute(at.name, at.value);
}
function morph(a, b) {
  const bc = [...b.childNodes];
  for (let i = 0; i < bc.length; i++) {
    const bn = bc[i], an = a.childNodes[i];
    if (!an) { a.appendChild(bn); continue; }
    const key = n => n.nodeType === 1 ? n.getAttribute('data-key') : null;
    if (an.nodeType !== bn.nodeType || an.nodeName !== bn.nodeName || key(an) !== key(bn)) { a.replaceChild(bn, an); continue; }
    if (an.nodeType !== 1) { if (an.nodeValue !== bn.nodeValue) an.nodeValue = bn.nodeValue; continue; }
    syncAttrs(an, bn);
    morph(an, bn);
  }
  while (a.childNodes.length > bc.length) a.removeChild(a.lastChild);
}
let rq = false;
function render() { if (rq) return; rq = true; requestAnimationFrame(() => { rq = false; draw(); }); }
function commit() { const p = P(); if (p && S.wiz.done) recordVersion(p); store.save(); render(); }
function draw() {
  const root = document.getElementById('app');
  const html = U.quit ? `<div class="wiz"><div class="inner" style="text-align:center;padding-top:160px"><h1>Raul’s Toolbox has closed</h1><p class="lead" style="margin:0 auto 18px">Your setup is saved.</p><button type="button" class="btn primary" data-act="reopen" data-arg="" data-k="reopen:">Open again</button></div></div>` : S.wiz.done ? appHTML() : wizHTML();
  const t = document.createElement('div'); t.innerHTML = html;
  morph(root, t);
  document.documentElement.dataset.hc = S.g.hc ? '1' : '0';
  document.documentElement.dataset.motion = S.g.motion ? '1' : '0';
  document.documentElement.dataset.fs = S.g.big ? 'l' : 'm';
  document.querySelectorAll('[data-val]').forEach(el => { if (el !== document.activeElement && el.value !== el.dataset.val) el.value = el.dataset.val; });
  placeMenu(); placeBars();
  if (typeof afterDraw === 'function') afterDraw();
  if (U.focus) { const el = document.querySelector(`[data-k="${CSS.escape(U.focus)}"]`); U.focus = null; if (el) el.focus(); }
  if (U.scrollTop) { const m = document.querySelector('.mscroll,.wiz'); if (m) m.scrollTop = 0; U.scrollTop = false; }
}
/* the changes bar: alone it is centred in the content; with the action bar it sits to its left on the same line, or above it when there is no room; toasts move up if it would cover them */
function placeBars() {
  document.querySelectorAll('#win > .abar').forEach(e => e.remove());
  const v = document.querySelector('.vbar'), a = document.querySelector('.abar:not(.vbar)'), t = document.querySelector('.toasts'), m = document.querySelector('.main');
  if (t) t.style.bottom = '';
  /* demo flag U.barsOnStatus: the bars sit on the status bar line, left of Shortcuts; default: 2px above it */
  const on = !!U.barsOnStatus, w = winBox(), s = w.s, f = document.querySelector('.foot'), sb = f && f.querySelector('.btn'), bar = v || a;
  if (!bar) return;
  let bottom = 2, right = 20, base = m.clientWidth, minLeft = 20;
  if (on && f && sb) {
    const win = document.getElementById('win'); [a, v].forEach(e => e && win.appendChild(e));
    const fr = f.getBoundingClientRect(), mr = m.getBoundingClientRect();
    bottom = Math.round(720 - ((fr.top - w.top) / s + fr.height / s / 2 + bar.offsetHeight / 2)); right = Math.round(1280 - (sb.getBoundingClientRect().left - w.left) / s + 10);
    base = 1280 - (mr.left - w.left) / s; minLeft = 20;
  }
  if (a) { a.style.bottom = on ? bottom + 'px' : ''; a.style.right = on ? right + 'px' : ''; }
  if (!v) return;
  const vw = v.offsetWidth, aw = a ? a.offsetWidth : 0;
  v.style.right = ''; v.style.left = ''; v.style.transform = '';
  if (!a) { v.style.bottom = bottom + 'px'; if (on || v.classList.contains('gbar')) v.style.right = right + 'px'; else { v.style.left = '50%'; v.style.right = 'auto'; v.style.transform = 'translateX(-50%)'; } }
  else if (base - right - aw - 10 - vw >= minLeft) { v.style.bottom = bottom + 'px'; v.style.right = (right + aw + 10) + 'px'; }
  else { v.style.bottom = (bottom + 52) + 'px'; v.style.right = right + 'px'; }
  if (t) { const tb = t.getBoundingClientRect(), vb = v.getBoundingClientRect(); if (tb.right > vb.left && tb.left < vb.right && tb.top < vb.bottom && tb.bottom > vb.top) t.style.bottom = '96px'; }
}
function placeMenu() {
  const m = document.querySelector('.menu'); if (!m || !U.menu) return;
  const a = document.querySelector(`[data-k="${CSS.escape(U.menu.anchor)}"]`); if (!a) return;
  const w = winBox(), r0 = a.getBoundingClientRect(), r = { left: (r0.left - w.left) / w.s, right: (r0.right - w.left) / w.s, top: (r0.top - w.top) / w.s, bottom: (r0.bottom - w.top) / w.s }, mw = m.offsetWidth, mh = m.offsetHeight;
  let left = U.menu.alignLeft ? r.left : r.right - mw; left = Math.max(8, Math.min(left, 1280 - mw - 8));
  let top = r.bottom + 6; if (top + mh > 720 - 8) top = Math.max(8, r.top - mh - 6);
  m.style.left = left + 'px'; m.style.top = top + 'px';
  if (U.menu.fresh) { U.menu.fresh = false; const f = m.querySelector('.mi:not(:disabled)'); if (f) f.focus(); }
}

/* the app lives in a 1280x720 desktop window; fixed overlays are positioned inside it (the window is transformed) */
function winBox() { const el = document.getElementById('win'); const r = el.getBoundingClientRect(); return { left: r.left, top: r.top, s: r.width / 1280 }; }
function fitWin() { const s = Math.min(1, (innerWidth - 32) / 1280, (innerHeight - 32) / 720); document.getElementById('win').style.setProperty('--ws', Math.max(0.3, s)); }
addEventListener('resize', fitWin);

/* the one group header (approved A, 2026-12-10: the Installed header). o: { title, act, arg, k, open, grip: 'drag' | 'none', gid, chip, ctl, more, extra, headCls }
   grip 'drag' shows the handle; 'none' keeps its space so every name starts at the same x. ctl: a switch, or the lock when the group cannot be switched off. */
const grpHead = o => `<div class="sech click ${o.headCls || ''}" data-act="${o.act}" data-arg="${esc(o.arg)}">${o.grip === 'drag' ? `<span class="grip" data-grip="group" data-id="${esc(o.gid)}" title="Drag to move the group">${ic('grip', 16)}</span>` : `<span class="grip" style="visibility:hidden">${ic('grip', 16)}</span>`}<button type="button" class="t" data-act="${o.act}" data-arg="${esc(o.arg)}" data-k="${esc(o.k)}"${o.grip === 'drag' ? ' data-move="group"' : ''} aria-expanded="${!!o.open}">${o.title}</button><span class="r8">${o.extra || ''}${o.chip || ''}${o.ctl || ''}${o.more || ''}</span>${fold(!!o.open, o.act, o.arg, (o.open ? 'Fold ' : 'Unfold ') + o.title)}</div>`;
