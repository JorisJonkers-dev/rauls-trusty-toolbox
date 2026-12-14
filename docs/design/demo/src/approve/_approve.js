/* SPDX-License-Identifier: GPL-3.0-only */
/* ===== the approval page =====
   One decision per thing that exists in more than one version. Every option renders the SAME list of configurations with the
   app's real component functions, so the comparison is like for like; the owner approves one option per decision and can leave a note.
   API:
     AP.add({ id, title, use, configs: [label…], options: [{ name, r: { [config label]: () => html } }], layout: 'cols' | 'rows', fit })
   A configuration an option cannot draw shows "Not possible with this option" (AP.na) so every option keeps the same count.
   fit: the natural width a cell is drawn at before it is scaled into its column (galFit does the scaling, as for windows). */
const AP = { list: [], st: {}, db: null, dbState: 'waiting', skipped: [] };
const AP_KEYS = 'ABCDEFGH';
AP.add = d => { if (!/^[a-z]+(-[a-z]+)*$/.test(d.id)) throw new Error('decision id must be ASCII letters and hyphens: ' + d.id); AP.list.push({ layout: 'cols', fit: 0, ...d }); };
AP.na = why => `<div class="apna">${ic('off', 16)}<span>Not possible with this option${why ? `: ${esc(why)}` : ''}</span></div>`;
/* a cell drawn at a natural width and scaled into its slot; reuses the gallery's window scaling */
AP.fit = (html, w) => `<div class="gmock apfit" data-w="${w}"><div class="apfitin" style="width:${w}px">${html}</div></div>`;
/* the outerHTML of the first n elements matching sel in a rendered string: lets an option show one real part of a real page */
AP.pick = (html, sel, n = 1) => { const d = new DOMParser().parseFromString(`<div>${html}</div>`, 'text/html'); return [...d.body.firstChild.querySelectorAll(sel)].slice(0, n).map(e => e.outerHTML).join(''); };
const apCell = (d, o, c) => {
  const f = o.r[c], h = f ? galTry(f) : AP.na();
  const w = typeof d.fit === 'function' ? d.fit(c) : d.fit;
  return `<div class="apcfg" data-cfg="${esc(c)}"><div class="apcl">${esc(c)}</div><div class="apcv">${w && f ? AP.fit(h, w) : h}</div></div>`;
};
const apOption = (d, o, i) => {
  const k = o.key || AP_KEYS[i], cur = d.decided || (AP.st[d.id] && AP.st[d.id].choice), on = cur === k, dim = cur && !on;
  return `<div class="apopt ${on ? 'on' : ''} ${dim ? 'dim' : ''}" data-opt="${k}"><div class="aph"><b>Option ${k}</b><span class="muted">${esc(o.name)}</span>${on ? `<span class="apok">${ic('ok', 16)}Approved</span>` : ''}</div>
    <div class="apcfgs">${d.configs.map(c => apCell(d, o, c)).join('')}</div>
    <div class="apf">${d.decided ? `<span class="apok">${ic('ok', 16)}Approved by the owner${d.decidedNote ? ': ' + esc(d.decidedNote) : ''}</span>` : btn(on ? 'Approved' : 'Approve this', { k: on ? 'primary' : 'sec', icon: on ? 'ok' : undefined, act: 'apPick', arg: `${d.id}|${k}`, key: `ap:${d.id}:${k}`, aria: `${on ? 'Withdraw approval of' : 'Approve'} option ${k} for ${d.title}` })}</div></div>`;
};
const apSection = d => `<section class="apsec" id="${d.id}" data-decision="${d.id}"><h2>${esc(d.title)}</h2><p class="muted apuse">${esc(d.use)}</p>
  <div class="apopts ${d.layout}" style="--apn:${d.options.length}">${d.options.map((o, i) => apOption(d, o, i)).join('')}</div>
  <label class="apnote"><span>Note</span><textarea class="inp" rows="2" data-apnote="${d.id}" data-k="apnote:${d.id}" placeholder="Anything to change in the chosen option"></textarea></label></section>`;
const apChoice = d => d.decided || (AP.st[d.id] && AP.st[d.id].choice) || '';
const apDone = () => AP.list.filter(apChoice).length;
function approveHTML() {
  const n = apDone(), m = AP.list.length;
  const nav = AP.list.map(d => { const c = apChoice(d); return `<a href="#${d.id}" data-act="galGo" data-arg="${d.id}" data-k="apnav:${d.id}" class="${c ? 'done' : ''}">${c ? ic('ok', 14) : '<i class="apdot"></i>'}<span>${esc(d.title)}</span>${c ? `<b>${c}</b>` : ''}</a>`; }).join('');
  const store = AP.dbState === 'db' ? '<span class="muted">Saved for the owner</span>' : AP.dbState === 'waiting' ? '<span class="muted">Connecting…</span>' : `<span class="muted">Saved in this browser</span>${btn('Copy choices', { k: 'sec', cls: 'sm', icon: 'copy', act: 'apCopy', arg: '', key: 'apcopy' })}`;
  const skipped = AP.skipped.length ? `<section class="apsec apskip"><h2>Pages with one version</h2><p class="muted">These pages draw the same with and without the proposal, so there is nothing to choose: ${AP.skipped.map(esc).join(', ')}.</p></section>` : '';
  return `<div class="gtop"><h1>Raul's Toolbox: approve one version of each thing</h1><span class="approg" data-k="approg">${n} of ${m} decided</span>${store}</div>
    <nav class="gnav apnav" aria-label="Decisions"><div class="approgbar"><i style="width:${m ? Math.round(n / m * 100) : 0}%"></i></div>${nav}</nav>
    <main class="gmain"><div class="gbody apbody">${AP.list.map(apSection).join('')}${skipped}</div></main>`;
}
/* notes are set with .value only, never as markup */
function apNotes() { document.querySelectorAll('[data-apnote]').forEach(t => { if (t === document.activeElement) return; const v = (AP.st[t.dataset.apnote] || {}).note || ''; if (t.value !== v) t.value = v; }); }
draw = function approveDraw() {
  const root = document.getElementById('app'); root.classList.add('gal', 'ap');
  const t = document.createElement('div'); t.innerHTML = approveHTML(); morph(root, t);
  document.documentElement.dataset.motion = '1';
  document.querySelectorAll('[data-val]').forEach(el => { if (el !== document.activeElement && el.value !== el.dataset.val) el.value = el.dataset.val; });
  apNotes(); galFit();
  if (!AP.started) { AP.started = true; const h = location.hash.slice(1), e = h && document.getElementById(h); if (e) e.scrollIntoView({ block: 'start' }); }
};
/* ----- saving: the artifact db when there is one, this browser otherwise; one write at a time, never on load ----- */
const AP_LS = 'raul-approvals';
const apLocal = () => { try { return JSON.parse(localStorage.getItem(AP_LS) || '{}'); } catch (e) { return {}; } };
const apClean = (id, v) => { const d = AP.list.find(x => x.id === id); if (!d || !v || typeof v !== 'object') return null; const keys = d.options.map((o, i) => o.key || AP_KEYS[i]), k = typeof v.choice === 'string' && keys.includes(v.choice) ? v.choice : ''; return { choice: k, note: typeof v.note === 'string' ? v.note.slice(0, 4000) : '', at: typeof v.at === 'string' ? v.at : '' }; };
let apQueue = Promise.resolve();
function apSave(id) {
  const v = { choice: AP.st[id].choice || '', note: AP.st[id].note || '', at: new Date().toISOString() }; AP.st[id].at = v.at;
  if (AP.db) apQueue = apQueue.then(() => AP.db.doc('approvals/' + id).set(v)).catch(e => { toast('Could not save: ' + (e && e.message || 'unknown error')); });
  else { const all = apLocal(); all[id] = v; try { localStorage.setItem(AP_LS, JSON.stringify(all)); } catch (e) { /* storage blocked: the choice lasts for this visit */ } }
}
A.apPick = a => { const [id, k] = a.split('|'); const s = AP.st[id] || (AP.st[id] = { choice: '', note: '' }); s.choice = s.choice === k ? '' : k; apSave(id); render(); };
A.apCopy = () => {
  const txt = AP.list.map(d => { const s = { ...(AP.st[d.id] || {}), choice: apChoice(d) }, o = d.options.find((x, i) => (x.key || AP_KEYS[i]) === s.choice); return `${d.id}: ${o ? `Option ${s.choice} (${o.name})${d.decided ? ', approved' : ''}` : 'not decided'}${s.note ? ` | note: ${s.note.replace(/\s+/g, ' ')}` : ''}`; }).join('\n');
  (navigator.clipboard ? navigator.clipboard.writeText(txt) : Promise.reject()).then(() => toast('Choices copied'), () => toast('Copy is blocked here'));
};
document.addEventListener('focusout', e => {
  const t = e.target; if (!t || !t.dataset || !t.dataset.apnote) return;
  const id = t.dataset.apnote, s = AP.st[id] || (AP.st[id] = { choice: '', note: '' });
  if ((s.note || '') === t.value) return; s.note = t.value; apSave(id); render();
}, true);
function apStart() {
  AP.list.forEach(d => { if (d.approved) AP.st[d.id] = { choice: d.approved, note: '' }; });
  const loc = apLocal(); Object.keys(loc).forEach(id => { const v = apClean(id, loc[id]); if (v) AP.st[id] = v; });
  const use = typeof claude !== 'undefined' && claude && typeof claude.use === 'function' ? claude.use('db') : Promise.resolve(null);
  const timer = setTimeout(() => { if (AP.dbState === 'waiting') { AP.dbState = 'local'; render(); } }, 10000);
  Promise.resolve(use).then(db => {
    if (!db) { clearTimeout(timer); AP.dbState = 'local'; render(); return; }
    AP.db = db; AP.dbState = 'db'; clearTimeout(timer);
    AP.st = {}; AP.list.forEach(d => { if (d.approved) AP.st[d.id] = { choice: d.approved, note: '' }; });
    AP.list.forEach(d => db.doc('approvals/' + d.id).onSnapshot(snap => {
      if (!snap || !snap.exists) return; const v = apClean(d.id, snap.data()); if (!v) return;
      const ta = document.querySelector(`[data-apnote="${d.id}"]`);
      AP.st[d.id] = ta === document.activeElement ? { ...v, note: (AP.st[d.id] || {}).note || '' } : v; render();
    }, () => {}));
    render();
  }, () => { clearTimeout(timer); AP.dbState = 'local'; render(); });
}
