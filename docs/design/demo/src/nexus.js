/* SPDX-License-Identifier: GPL-3.0-only */
/* ===== Nexus Mods key, account check and automatic downloads (Premium) ===== */
/* The key lives only in the field while the player types. It is never saved in the demo's state, never put in an attribute, and the demo never shows a key back. */
const NX = { draft: '', phase: null, replacing: false, hide: false };
const nxState = () => { const M = MLS(); if (!M.nx) M.nx = { key: false, where: 'keyring', check: null, user: '', left: null, run: null }; return M.nx; };
const nxEnv = () => !!S.g.scen.nxEnv;
const nxHas = () => nxEnv() || nxState().key;
const nxWhere = () => nxEnv() ? 'env' : S.g.scen.nxNoRing ? 'file' : nxState().where;
/* what a check says: the scenario panel decides, the default is a Premium account */
const nxOutcome = () => { const s = S.g.scen; return s.nxRefuse ? 'refused' : s.nxOffline ? 'offline' : s.nxFree ? 'free' : 'premium'; };
const nxPremium = () => nxHas() && nxState().check === 'premium';
let NXT = null;
function nxStop() { delete J.nxdl; if (NXT) { clearInterval(NXT); NXT = null; } NX.phase = null; }
function nxReset() { Object.assign(NX, { draft: '', phase: null, replacing: false, hide: false }); }
const nxClearField = () => { const el = document.querySelector('[data-in="nxKey"]'); if (el) el.value = ''; NX.draft = ''; };

function nxCheck() {
  NX.phase = 'checking'; render();
  setTimeout(() => {
    const n = nxState(), o = nxOutcome(); NX.phase = null;
    n.check = o; n.user = o === 'premium' || o === 'free' ? 'Example account' : ''; n.left = o === 'premium' || o === 'free' ? { h: 450, d: 19400 } : null;
    toast(o === 'premium' ? 'Key checked: Premium account' : o === 'free' ? 'Key checked: Free account' : o === 'refused' ? 'Nexus refused this key' : 'Could not reach Nexus. The key is kept.');
    if (U.dlg && U.dlg.k === 'key') U.dlgFresh = true;
    commit();
  }, 1000);
}
function nxSave() {
  if (!NX.draft.trim() || NX.phase) return;
  NX.phase = 'saving'; nxClearField(); render();
  setTimeout(() => { const n = nxState(); n.key = true; n.where = S.g.scen.nxNoRing ? 'file' : 'keyring'; n.check = null; NX.replacing = false; commit(); nxCheck(); }, 700);
}
/* where a key is kept, in words */
const nxKept = () => ({ env: ['The NEXUS_API_KEY setting of this computer', 'Change it where it is set'], file: ['A private file only you can read', 'This computer has no keyring'], keyring: ['Your system keyring', ''] })[nxWhere()];

/* One compact account card (docs/design/actions.md): who, the plan, one line of what it means, one "⋮" for the rest.
   Without a key: one primary to connect and a link to where the key is. The wizard's Mods step and Settings both use it. */
function nxSettings() {
  const n = nxState(), has = nxHas(), env = nxEnv(), ph = NX.phase, ck = n.check;
  const title = h => `<div class="sech"><span class="t">Nexus Mods</span><span class="r8"></span></div>${h}`;
  if (ph === 'saving') return `<div class="sec">${title(`<div class="rows"><div class="r" style="min-height:64px">${stt('run', 'Saving…')}</div></div>`)}</div>`;
  if (!has || NX.replacing) {
    const field = `<input type="password" class="inp" style="flex:1;min-width:160px;width:auto" placeholder="Paste your key" aria-label="Nexus key" autocomplete="off" data-in="nxKey" data-k="nxkey">${btn(has ? 'Save key' : 'Connect Nexus account', { k: 'primary', act: 'nxSave', arg: '', dis: !NX.draft.trim() })}${NX.replacing ? btn('Cancel', { k: 'ghost', act: 'nxReplace', arg: 'no' }) : ''}`;
    return `<div class="sec">${title(`<div class="rows"><div class="r" style="min-height:64px;flex-wrap:wrap;gap:10px"><div style="flex:1 1 220px;min-width:200px"><div class="nm">${has ? 'Replace the key' : 'Connect your Nexus account'}</div><div class="sub">Premium downloads for you. Free accounts download manually.</div></div><span class="end" style="flex:1 1 320px;justify-content:flex-end">${field}</span></div></div><div style="margin:6px 8px 6px -10px">${btn('Where do I get a key?', { k: 'ghost', cls: 'sm', icon: 'ext', act: 'nxLink', arg: '' })}</div>`)}</div>`;
  }
  const left = n.left ? `${n.left.h} requests left this hour` : '';
  const plan = ph === 'checking' ? stt('run', 'Checking…') : ck === 'premium' ? tag('Premium', 'ok', 'star') : ck === 'free' ? tag('Free', 'info') : ck === 'refused' || ck === 'offline' ? tag('Not checked', 'warn') : tag('Key saved');
  const what = ck === 'premium' ? 'Downloads automatically' : ck === 'free' ? 'Manual download, the Toolbox picks the file up' : ck === 'refused' ? 'Nexus refused this key' : ck === 'offline' ? 'No connection to Nexus. The key is kept' : 'Not checked yet';
  const line = [what, left].filter(Boolean).join(' · ');
  U.pactItems = [{ label: 'Check now', icon: 'refresh', act: 'nxCheck', arg: '', dis: !!ph }, { label: 'Replace key', icon: 'edit', act: 'nxReplace', arg: 'yes', dis: env }, { label: 'Remove key…', icon: 'trash', act: 'nxRemove', arg: '', danger: 1, dis: env }, { sep: 1 }, { label: 'Kept in', note: nxKept()[0], icon: env ? 'lock' : 'key', act: 'noop', arg: '', dis: 1 }].concat(n.left ? [{ label: 'Requests today', note: n.left.d.toLocaleString('en'), icon: 'bolt', act: 'noop', arg: '', dis: 1 }] : []);
  const more = btn('', { k: 'ghost', cls: 'icon', icon: 'more', act: 'pmenu', arg: 'nx', key: 'pmenu:nx', pop: 'menu', exp: !!(U.menu && U.menu.anchor === 'pmenu:nx'), title: 'More: replace, remove or check the key' });
  const name = n.user || 'Nexus account';
  return `<div class="sec">${title(`<div class="rows"><div class="r" style="min-height:68px"><span class="ico" style="width:40px;height:40px;border-radius:50%;background:var(--raise2);display:inline-flex;align-items:center;justify-content:center;font-weight:700;color:var(--accent)" aria-hidden="true">${esc(name[0])}</span><div style="flex:1;min-width:0"><div class="nm" style="display:flex;gap:8px;align-items:center">${esc(name)}${plan}</div><div class="sub">${line}</div></div><span class="end">${more}</span></div></div>`)}</div>`;
}

/* a short prompt on a plan that needs the key */
function nxPrompt(L, c, mine) {
  const need = L.mods.some(m => m.src === 'nexus');
  if (!need || !c.missing) return '';
  const n = nxState(), ck = n.check;
  let h = '';
  /* the reason is not dismissable: it stays until the key changes */
  if (!nxHas()) return h + `<div class="banner info" role="note"><span class="bi">${ic('key', 22)}</span><div><div class="bt">Add your Nexus key</div><div class="bs">Premium downloads automatically. Without it you download manually.</div></div><div class="ba">${btn('Add key…', { k: 'primary', icon: 'key', act: 'nxKeyDlg', arg: '', key: 'nxadd' })}</div></div>`;
  if (ck === 'free') h += `<div class="banner info" role="note"><span class="bi">${ic('info', 22)}</span><div><div class="bt">Free account: manual download</div><div class="bs">Open a page, download the file, and the Toolbox picks it up.</div></div></div>`;
  if (ck === 'refused') h += `<div class="banner err" role="alert"><span class="bi">${ic('err', 22)}</span><div><div class="bt">Nexus refused your key</div><div class="bs">Replace it in Settings. You can still download manually.</div></div><div class="ba">${btn('Open Settings', { k: 'primary', act: 'nxGo', arg: '' })}</div></div>`;
  if (ck === 'offline') h += `<div class="banner warn" role="note"><span class="bi">${ic('warn', 22)}</span><div><div class="bt">Your key could not be checked</div><div class="bs">No connection to Nexus. The key is kept.</div></div><div class="ba">${btn('Check again', { k: 'primary', act: 'nxCheck', arg: '' })}</div></div>`;
  return h;
}
/* a row's own Download: this one mod's file only, queued behind the downloads asked before it; a mod with no Nexus file has none */
const nxOneBtn = m => m.src !== 'nexus' ? '' : nxPremium() ? btn('Download', { k: 'sec', cls: 'sm', icon: 'dl', act: 'nxOne', arg: m.id }) : btn('Download', { k: 'sec', cls: 'sm', icon: 'dl', act: 'nxOne', arg: m.id, dis: true, title: nxHas() ? 'Premium downloads automatically. A free account downloads manually.' : 'Add your Nexus key first' });
const nxMissing = (L, c) => L.mods.filter(m => c.st.get(m.id) === 'missing' && m.src === 'nexus');
function nxPlanActions(L, c, mine, need) {
  const n = nxState(), r = n.run, running = r && r.list === L.id && r.state === 'running';
  if (running) return `<span class="muted" role="status">Downloading ${Math.min(r.i + 1, r.queue.length)} of ${r.queue.length}</span>` + btn('Pause', { k: 'sec', icon: 'stop', act: 'nxPause', arg: '' });
  if (r && r.list === L.id && (r.state === 'paused' || r.state === 'stopped' || r.state === 'limit')) return btn('Cancel download', { k: 'ghost', act: 'nxCancel', arg: '' }) + btn('Resume download', { k: 'sec', icon: 'play', act: 'nxResume', arg: '' });
  /* shown while mods are missing, never dismissed: without a Premium key it is disabled and the notice says why */
  const k = nxMissing(L, c).length;
  if (!k) return '';
  const label = k === 1 ? 'Download 1 from Nexus' : `Download ${k} from Nexus`;
  if (!nxPremium()) return btn(label, { k: 'sec', icon: 'dl', act: 'nxGoDl', arg: '', dis: true, title: nxHas() ? 'Premium downloads automatically. A free account downloads manually.' : 'Add your Nexus key first' });
  return btn(label, { k: 'sec', icon: 'dl', act: 'nxGoDl', arg: '' });
}
/* the big status slot where the four summary cards were: it is there before the click, so the rows below never move. The chips under it carry the totals, and they move as each file lands. */
function nxStatus(L, c) {
  const r = nxState().run, active = r && r.list === L.id && (r.state === 'running' || r.state === 'paused');
  if (!active && !(c && c.missing) && !(r && r.list === L.id)) return '';
  const start = active && r.i === 0 && r.stage === 'dl' && r.p === 0 ? `<div class="card sunk" role="status"><b>Starting…</b> <span class="muted">Looking up files on Nexus (1 of ${r.queue.length})</span></div>` : '';
  return `<div class="nxslot" style="min-height:96px;margin-bottom:12px">${active ? (start || nxCard(L, r)) : ''}</div>`;
}
/* how a download run stands, under the list: the running run is in the action bar, so the rows never move when a run starts or ends */
function nxResult(L) {
  const r = nxState().run;
  if (!r || r.list !== L.id || r.state === 'running' || r.state === 'paused') return '';
  return nxCard(L, r);
}
/* the card of a download run, over the list */
function nxCard(L, r) {
  const N = r.queue.length, cur = L.mods.find(m => m.id === r.queue[r.i]), tot = r.queue.reduce((a, id) => a + (L.mods.find(m => m.id === id).size || 0), 0), done = r.queue.slice(0, r.i).reduce((a, id) => a + (L.mods.find(m => m.id === id).size || 0), 0) + (cur ? cur.size * r.p : 0);
  const speed = cur ? 9 + (hash(cur.id) % 12) : 0, leftMin = Math.max(1, Math.round((tot - done) / Math.max(1, speed) / 60));
  const stage = r.stage === 'check' ? 'Checking the file' : r.stage === 'bad' ? 'The file was damaged. Downloading it again' : 'Downloading';
  if (r.state === 'running' || r.state === 'paused') return `<div class="card sunk" role="status"><div style="display:flex;gap:12px;align-items:center;margin-bottom:8px;flex-wrap:wrap">${ic(r.state === 'paused' ? 'stop' : 'refresh', 18, r.state === 'paused' ? 'muted' : 'spin accc')}<b>${r.stopping ? 'Stopping…' : r.state === 'paused' ? 'Paused' : stage}</b><span class="muted">${r.state === 'running' ? `${speed} MB/s · ` : ''}${mlSz(done)} of ${mlSz(tot)}</span></div>${jbar(Object.assign(r.pb ||= {}, { start: r.t0 || Date.now(), p: done / Math.max(1, tot) }), `File ${Math.min(r.i + 1, N)} of ${N}${cur ? ' · ' + cur.name : ''}`)}<div class="rows" style="margin-top:10px">${r.queue.slice(r.i + 1, r.i + 4).map(id => `<div class="r" style="min-height:40px"><span class="nm">${esc(L.mods.find(m => m.id === id).name)}</span><span class="end">${stt('wait', 'Queued')}</span></div>`).join('')}</div>${r.state === 'running' ? `<div class="cca">${btn(r.stopping ? 'Stopping…' : 'Cancel', { k: 'ghost', act: 'nxStopRun', arg: '', dis: !!r.stopping })}</div>` : ''}</div>`;
  if (r.state === 'limit') return `<div class="banner warn" role="alert"><span class="bi">${ic('clock', 22)}</span><div><div class="bt">Nexus limit reached</div><div class="bs">The Toolbox continues at ${ftime(r.until)}, in about ${hm((r.until - Date.now()) / 60000)}. ${r.i} of ${N} are downloaded.</div></div><div class="ba">${btn('Check again', { k: 'primary', act: 'nxResume', arg: '' })}</div></div>`;
  if (r.state === 'stopped') return `<div class="banner warn" role="alert"><span class="bi">${ic('warn', 22)}</span><div><div class="bt">${r.cancelled ? 'Download stopped' : `Download stopped at ${r.i} of ${N}`}</div><div class="bs">${esc(r.reason || 'You stopped it')}. The files so far stay in your downloads.</div></div><div class="ba">${btn('Discard', { k: 'ghost', act: 'nxCancel', arg: '' })}${btn('Resume', { k: 'primary', icon: 'play', act: 'nxResume', arg: '' })}</div></div>`;
  if (r.state === 'error') return `<div class="banner err" role="alert"><span class="bi">${ic('err', 22)}</span><div><div class="bt">${r.err.kind === 'key' ? 'The key was removed' : 'Your Premium ended'}</div><div class="bs">${r.i} of ${N} are downloaded. For the rest, open each page and download manually. The Toolbox picks the file up.</div></div><div class="ba">${cdBtn('nxend')}${btn('Got it', { k: 'primary', act: 'nxCancel', arg: '' })}</div></div>`;
  return `<div class="banner ok" role="status"><span class="bi">${ic('ok', 22)}</span><div><div class="bt">${plural(N, 'file')} downloaded and checked</div><div class="bs">They are in your downloads, ready to install.${(h => h ? ` ${plural(h, 'mod')} left to get manually: no Nexus file is named for ${h === 1 ? 'it' : 'them'}.` : '')(L.mods.filter(m => m.src !== 'nexus' && !r.queue.includes(m.id)).length)}</div></div><div class="ba">${btn('Done', { k: 'ghost', act: 'nxCancel', arg: '' })}${btn('Install…', { k: 'primary', icon: 'dl', act: 'mlInstall', arg: '' })}</div></div>`;
}
function nxRowState(k) {
  const n = nxState(), r = n.run; if (!r || !k.startsWith(r.list + ':')) return null;
  const id = k.slice(r.list.length + 1), i = r.queue.indexOf(id); if (i < 0 || r.state === 'done' || i < r.i) return null;
  if (i > r.i) return { html: stt('wait', 'Queued') };
  return { html: r.stage === 'bad' ? stt('warn', 'Damaged, again') : r.stage === 'check' ? stt('run', 'Checking') : stt('run', `${Math.round(r.p * 100)} %`) };
}
function nxStep() {
  const M = MLS(), n = M.nx, r = n && n.run, sc = S.g.scen;
  if (!r || r.state !== 'running') return nxStop();
  const L = mlGet(r.list), N = r.queue.length;
  if (r.i >= N) { r.state = 'done'; nxStop(); toast(`${plural(N, 'file')} downloaded`); return commit(); }
  const m = L.mods.find(x => x.id === r.queue[r.i]), k = L.id + ':' + m.id;
  if (sc.nxEnd && r.i === 3 && !r.endSeen) { r.endSeen = 1; n.check = 'free'; r.state = 'error'; r.err = { kind: 'premium' }; nxStop(); return commit(); }
  if (sc.nxLimit && r.i === 5 && !r.limitSeen) { r.limitSeen = 1; r.state = 'limit'; r.until = Date.now() + 38 * 60000; nxStop(); return commit(); }
  if (r.stage === 'dl' || r.stage === 'bad') { r.stage = 'dl'; r.p = Math.min(1, r.p + 0.5); if (r.p >= 1) { r.stage = 'check'; } }
  else if (r.stage === 'check') {
    if (sc.nxBad && r.i === 2 && !r.badSeen) { r.badSeen = 1; r.stage = 'bad'; r.p = 0; }
    else { M.dl[k] = 'ready'; r.i++; r.p = 0; r.stage = 'dl'; }
  }
  if (J.nxdl) J.nxdl.start = Date.now() - 1e9 * (r.i / (N + 1));
  store.save(); render();
}
function nxKick() { const n = nxState(), r = n.run; if (!r || r.state !== 'running') return; if (!J.nxdl) job('nxdl', 1e9, null, { label: 'Downloading' }); if (!NXT) NXT = setInterval(nxStep, 320); }

function nxHooks(A, IN) {
  IN.nxKey = v => { NX.draft = v; const b = document.querySelector('[data-act="nxSave"]'); if (b) b.disabled = !v.trim(); render(); };
  Object.assign(A, {
    nxLink: () => toast('The Nexus page for your key opened in your browser'),
    nxSave: () => nxSave(),
    nxCheck: () => { if (!NX.phase) nxCheck(); },
    nxReplace: a => { NX.replacing = a === 'yes'; if (a === 'yes') U.focus = 'nxkey'; else { nxClearField(); U.focus = 'nxreplace'; } render(); },
    nxRemove: () => confirmDlg('Remove the Nexus key?', 'The Toolbox forgets the key. Files you downloaded stay.', 'Remove key', 'nxRemoveOk', '', true),
    nxRemoveOk: () => { const n = nxState(); n.key = false; n.check = null; n.user = ''; n.left = null; NX.replacing = false; if (n.run && n.run.state === 'running') { n.run.state = 'error'; n.run.err = { kind: 'key' }; nxStop(); } U.dlg = null; U.focus = 'nxkey'; commit(); },
    nxGo: () => { U.secs.s_nexus = true; nav('settings'); U.focus = nxHas() ? 'nxcheck' : 'nxkey'; render(); },
    nxKeyDlg: () => openDlg({ t: 'ml', k: 'key' }),
    nxOne: a => { const L = mlGet(UM.open), r = nxState().run; if (U.run) { toast('The game is running. Stop it first.'); return; } if (r && r.state === 'running' && r.list === L.id) { if (!r.queue.includes(a)) r.queue.push(a); } else nxState().run = { list: L.id, queue: [a], i: 0, p: 0, stage: 'dl', state: 'running', t0: Date.now() }; nxKick(); commit(); },
    nxGoDl: () => { const L = mlGet(UM.open), c = mlCounts(L, P()), q = nxMissing(L, c).map(m => m.id); if (!q.length) return; if (U.run) { toast('The game is running. Stop it first.'); return; } nxState().run = { list: L.id, queue: q, i: 0, p: 0, stage: 'dl', state: 'running', t0: Date.now() }; nxKick(); commit(); },
    nxPause: () => { const r = nxState().run; if (r) { r.state = 'paused'; nxStop(); commit(); } },
    nxResume: () => { const r = nxState().run; if (!r) return; if (r.state === 'limit' && S.g.scen.nxLimit) { r.until = Date.now() + 38 * 60000; return commit(); } r.state = 'running'; r.cancelled = false; r.reason = ''; nxKick(); commit(); },
    /* a download takes a moment to stop: the card says so until it has */
    nxStopRun: () => { const r = nxState().run; if (!r || r.state !== 'running' || r.stopping) return; r.stopping = true; nxStop(); render(); setTimeout(() => { if (nxState().run !== r) return; r.stopping = false; r.state = 'stopped'; r.cancelled = true; r.reason = 'You cancelled it'; commit(); }, 100); },
    nxCancel: () => { nxState().run = null; nxStop(); U.focus = 'mlback'; commit(); }
  });
}
function mlDlgMore(d, wrap) {
  if (d.k === 'dlkey') return mlDlKeyDlg(d, wrap);
  if (d.k === 'key') {
    const n = nxState(), ph = NX.phase, ck = n.check, done = n.key && !ph && ck;
    const body = ph ? `<div style="display:flex;gap:12px;align-items:center;margin:8px 0 14px">${ic('refresh', 18, 'spin accc')}<b>${ph === 'saving' ? 'Saving the key' : 'Checking it with Nexus'}</b></div>${pbar(0, 'ind')}`
      : done ? `<div class="banner ${ck === 'premium' ? 'ok' : ck === 'refused' ? 'err' : ck === 'offline' ? 'warn' : 'info'}" style="background:var(--raise2)"><span class="bi">${ic(ck === 'refused' ? 'err' : ck === 'offline' ? 'warn' : 'ok', 22)}</span><div><div class="bt">${ck === 'premium' ? 'Premium account' : ck === 'free' ? 'Free account' : ck === 'refused' ? 'Nexus refused this key' : 'Saved, but not checked'}</div><div class="bs">${ck === 'premium' ? 'The Toolbox downloads for you.' : ck === 'free' ? 'You download manually. The Toolbox picks the file up.' : ck === 'refused' ? 'Copy the whole key again, or download manually.' : 'No connection to Nexus. The key is kept.'}</div></div></div>`
        : `<p>Paste the key from your Nexus account. It stays on this computer and is never shown again.</p><div class="field"><label for="nxIn">Nexus key</label><input id="nxIn" type="password" class="inp" placeholder="Paste your key" autocomplete="off" data-in="nxKey" data-k="nxkey"></div><div style="margin-top:8px">${btn('Get your key', { k: 'ghost', cls: 'sm', icon: 'ext', act: 'nxLink', arg: '' })}</div>`;
    return wrap('Nexus key', body, ph ? '' : done ? btn(ck === 'refused' || ck === 'offline' ? 'Close' : 'Done', { k: 'primary', act: 'dlgClose', arg: '', key: 'dlgok' }) : btn('Cancel', { k: 'ghost', act: 'dlgClose', arg: '' }) + btn('Save', { k: 'primary', act: 'nxSave', arg: '', dis: !NX.draft.trim(), key: 'dlgok' }));
  }
  if (d.k === 'nxc') return nxcDlg(d, wrap);
  if (typeof mlDlgImport === 'function') return mlDlgImport(d, wrap);
  return '';
}

/* ===== Add a collection from a Nexus link: add it, download, install, sort the load order, build the LOD ===== */
const NXC_SAMPLE = 'https://www.nexusmods.com/games/newvegas/collections/wasteland-reborn';
const NXC_STAGES = ['dl', 'install', 'sort', 'lod'];
let NXCT = null;
const nxcSlug = s => { const m = /^(?:https?:\/\/)?(?:www\.)?nexusmods\.com\/games\/newvegas\/collections\/([a-z0-9-]{2,60})\/?(?:[?#].*)?$/i.exec(String(s).trim()); return m ? m[1].toLowerCase() : null; };
const nxcName = slug => { const t = slug.replace(/-+/g, ' ').trim(); return t.charAt(0).toUpperCase() + t.slice(1); };
function nxcList(slug) {
  const B = mlBeautiful(), mods = clone(B.mods).slice(0, 120).map((m, i) => ({ ...m, q: 0, pos: i + 1 })), gids = new Set(mods.map(m => m.g));
  const sum = [...slug].reduce((a, ch) => a + ch.charCodeAt(0), 0);
  return { id: slug, name: nxcName(slug), desc: 'From Nexus Mods.', ttw: B.ttw, bundled: false, groups: clone(B.groups).filter(g => gids.has(g.id)), mods, at: Date.now(), nexus: { rev: 12, latest: sum % 2 ? 12 : 13, curator: 'Example curator', pid: null } };
}
function nxcStop() { delete J.nxc; if (NXCT) { clearInterval(NXCT); NXCT = null; } }
/* manually: the files of the whole collection are watched for in Downloads; it goes on by itself when the last one is here */
const nxcHere = L => { const need = L.mods.filter(m => m.on && (m.src === 'nexus' || m.src === 'url')); return [need.filter(m => MLS().dl[L.id + ':' + m.id] === 'ready').length, need.length]; };
function nxcKick() {
  const a = MLS().add; if (!a || (a.state !== 'running' && a.state !== 'hand')) return;
  if (!J.nxc) job('nxc', 1e9, null, { label: `Installing ${mlGet(a.list).name}` });
  if (!NXCT) NXCT = setInterval(nxcStep, 380);
}
function nxcStep() {
  const M = MLS(), a = M.add; if (!a || (a.state !== 'running' && a.state !== 'hand')) return nxcStop();
  const L = mlGet(a.list), p = prof(a.pid); if (!L || !p) { M.add = null; return nxcStop(); }
  if (a.state === 'hand') { const [here, all] = nxcHere(L); if (here < all) return; a.state = 'running'; a.p = 1; toast('All the files are in your downloads'); }
  a.p = Math.min(1, a.p + (a.stage === 'dl' ? 0.07 : 0.2));
  if (a.p >= 1) {
    if (a.stage === 'install') L.mods.forEach(m => mlAdd(L, { ...m, on: a.all ? true : m.on }, a.pid));
    if (a.stage === 'lod') {
      p.far.built = { sig: farSig(p), q: p.far.q, fine: null, t: Date.now(), size: +farSize(p).toFixed(1), n: p.mods.filter(m => m.on).length }; lodRecord(p, p.far.built); recordVersion(p);
      if (a.update) L.nexus.rev = L.nexus.latest;
      a.state = 'done'; nxcStop(); toast(`${L.name} is in ${p.name}`); return commit();
    }
    a.stage = NXC_STAGES[NXC_STAGES.indexOf(a.stage) + 1]; a.p = 0;
  }
  if (J.nxc) J.nxc.start = Date.now() - 1e9 * ((NXC_STAGES.indexOf(a.stage) + a.p) / 4);
  store.save(); render();
}
function nxcBegin(L, pid, all, update) {
  const M = MLS(); L.nexus.pid = pid;
  M.add = { list: L.id, pid, all, update, stage: 'dl', p: 0, hand: !nxPremium(), state: nxPremium() ? 'running' : 'hand' };
  nxcKick();
}
const nxcRowEnd = L => tag(`Revision ${L.nexus.rev}`) + (L.nexus.latest > L.nexus.rev ? btn(`Update to ${L.nexus.latest}`, { k: 'sec', cls: 'sm', icon: 'refresh', act: 'nxcUpdate', arg: L.id }) : '');
function nxcCard() {
  const a = MLS().add, L = a && mlGet(a.list), p = a && prof(a.pid); if (!L || !p) return '';
  if (a.state === 'done') return `<div class="banner ok" role="status"><span class="bi">${ic('ok', 22)}</span><div><div class="bt">${esc(L.name)} is in ${esc(p.name)}</div><div class="bs">Installed, sorted, and the LOD is built with the default settings.</div></div><div class="ba">${S.active !== a.pid ? btn(`Switch to ${esc(p.name)}`, { k: 'primary', act: 'profSwitch', arg: a.pid }) : ''}${btn('Done', { k: 'ghost', act: 'nxcDone', arg: '' })}</div></div>`;
  const idx = NXC_STAGES.indexOf(a.stage), names = [a.hand ? 'Manual download' : 'Download', 'Install', 'Sort the load order', 'Build the LOD'];
  const rows = names.map((t, i) => `<div class="r"><span class="nm">${t}</span><span class="end">${i < idx ? stt('ok', 'Done') : i > idx ? stt('wait', 'Waiting') : a.state === 'running' ? stt('run', `${Math.round(a.p * 100)} %`) : a.state === 'hand' ? stt('wait', `${nxcHere(L)[0]} of ${nxcHere(L)[1]} here`) : stt('warn', 'Paused')}</span></div>`).join('');
  const acts = a.state === 'hand' ? btn('Cancel', { k: 'ghost', act: 'nxcCancel', arg: '' }) + btn('Show the collection', { k: 'sec', act: 'mlOpen', arg: L.id }) : a.state === 'paused' ? btn('Cancel', { k: 'ghost', act: 'nxcCancel', arg: '' }) + btn('Resume', { k: 'sec', icon: 'play', act: 'nxcContinue', arg: '' }) : btn('Cancel', { k: 'ghost', act: 'nxcCancel', arg: '' });
  return `<div class="card sunk" role="status"><div style="display:flex;gap:12px;align-items:center;margin-bottom:8px;flex-wrap:wrap">${ic(a.state === 'running' ? 'refresh' : 'clock', 18, a.state === 'running' ? 'spin accc' : 'muted')}<b>Installing ${esc(L.name)}</b><span class="muted">to ${esc(p.name)}</span></div><div class="rows">${rows}</div><div style="display:flex;gap:8px;justify-content:flex-end;margin-top:10px">${acts}</div></div>`;
}
function nxcDlg(d, wrap) {
  const p = P();
  if (d.step === 'link') return wrap('Install from Nexus', `<p>Paste the link of a collection from Nexus Mods.</p><div class="field"><label for="nxcIn">Collection link</label><input id="nxcIn" class="inp" value="${esc(d.link)}" data-val="${esc(d.link)}" data-in="nxcLink" data-k="nxclink" placeholder="nexusmods.com/games/newvegas/collections/…" autocomplete="off" spellcheck="false"></div>${d.err ? `<div class="banner err" style="background:var(--raise2);margin-top:10px" role="alert"><span class="bi">${ic('err', 22)}</span><div><div class="bt">${esc(d.err)}</div></div></div>` : ''}<div style="margin-top:8px">${btn('Use an example link', { k: 'ghost', cls: 'sm', act: 'nxcSample', arg: '' })}</div>`,
    btn('Cancel', { k: 'ghost', act: 'dlgClose', arg: '' }) + btn('Check', { k: 'primary', act: 'nxcCheck', arg: '', dis: !d.link.trim(), key: 'dlgok' }), true);
  if (d.step === 'check') return wrap('Checking the link', `<div style="display:flex;gap:12px;align-items:center;margin:6px 0 12px">${ic('refresh', 18, 'spin accc')}<b>Asking Nexus Mods</b></div>${pbar(0, 'ind')}<p style="margin-top:12px">Nothing changes until you choose.</p>`, btn('Cancel', { k: 'ghost', act: 'dlgClose', arg: '' }), true);
  const L = d.L, need = mlNeedsTtw(L, p);
  return wrap(esc(L.name), `<dl class="kv" style="margin-bottom:12px"><dt>Curator</dt><dd>${esc(L.nexus.curator)}</dd><dt>Revision</dt><dd>${L.nexus.rev}</dd><dt>Mods</dt><dd>${L.mods.length} in ${plural(L.groups.length, 'group')}</dd><dt>Size</dt><dd>${mlSz(mlTotal(L))}</dd><dt>Downloads</dt><dd>${nxPremium() ? 'Automatic with your Premium account' : 'Manual. The Toolbox picks the files up.'}</dd></dl>
    ${need ? `<div class="banner warn" style="background:var(--raise2)"><span class="bi">${ic('ttw', 22)}</span><div><div class="bt">It requires Tale of Two Wastelands</div><div class="bs">${S.g.ttwInstalled ? 'It is enabled for the new profile.' : 'Install TTW first.'}</div></div></div>` : ''}
    <div style="display:flex;align-items:center;gap:12px;margin:12px 0 4px"><span class="muted">Install it as</span>${seg([['new', 'New profile with everything enabled'], ['here', `Install into ${esc(p.name)}`]], d.mode, 'nxcMode', 'Where it goes')}</div>
    ${d.mode === 'new' ? `<div class="field" style="margin-top:12px"><label for="nxcNm">Name of the profile</label><input id="nxcNm" class="inp" value="${esc(d.name)}" data-val="${esc(d.name)}" data-in="nxcNm" data-k="nxcnm" maxlength="60" autocomplete="off">${d.nerr ? `<div class="hint err">${esc(d.nerr)}</div>` : ''}</div>` : ''}
    <p>It downloads, installs, sorts the load order and builds the LOD with the default settings.</p>`,
    btn('Back', { k: 'ghost', act: 'nxcBack', arg: '' }) + btn('Install collection', { k: 'primary', icon: 'plus', act: 'nxcGo', arg: '', dis: d.mode === 'new' && !d.name.trim() || need && !S.g.ttwInstalled, key: 'dlgok' }), true);
}
function nxcHooks(A, IN) {
  IN.nxcLink = v => { U.dlg.link = v; U.dlg.err = ''; render(); };
  IN.nxcNm = v => { U.dlg.name = v; U.dlg.nerr = ''; render(); };
  Object.assign(A, {
    nxcOpen: () => { if (U.page !== 'colls') { UM.open = null; nav('colls'); } openDlg({ t: 'ml', k: 'nxc', step: 'link', link: '', err: '' }); },
    nxcSample: () => { U.dlg.link = NXC_SAMPLE; U.dlg.err = ''; U.focus = 'nxclink'; render(); },
    nxcBack: () => { const d = U.dlg; d.step = 'link'; U.dlgFresh = true; render(); },
    nxcCheck: () => {
      const d = U.dlg, slug = nxcSlug(d.link);
      if (!slug) { d.err = 'This is not a link to a New Vegas collection on Nexus Mods'; return render(); }
      if (mlGet(slug)) { d.err = `“${nxcName(slug)}” is already in Collections`; return render(); }
      d.step = 'check'; U.dlgFresh = true; render();
      setTimeout(() => { if (U.dlg !== d) return; d.L = nxcList(slug); d.mode = 'new'; d.name = d.L.name; d.nerr = ''; d.step = 'preview'; U.dlgFresh = true; render(); }, 650);
    },
    nxcMode: a => { U.dlg.mode = a; render(); },
    nxcGo: () => {
      const d = U.dlg, L = d.L, M = MLS(); let pid = S.active;
      if (d.mode === 'new') {
        const v = d.name.trim(); if (!v) return;
        if (S.profiles.some(x => x.name.toLowerCase() === v.toLowerCase())) { d.nerr = 'A profile with that name exists.'; return render(); }
        const np = emptyProfile(v); np.ttwOn = !!L.ttw; ensureVersions(np); S.profiles.push(np); pid = np.id;
      }
      if (d.mode === 'new') L.mods.forEach(m => { m.on = true; m.why = ''; });
      M.mine.push(L); U.dlg = null; U.focus = null; nxcBegin(L, pid, d.mode === 'new', false);
      commit();
    },
    nxcUpdate: a => { const L = mlGet(a), M = MLS(); if (!L || (M.add && M.add.state !== 'done')) return; nxcBegin(L, prof(L.nexus.pid) ? L.nexus.pid : S.active, false, true); commit(); },
    nxcContinue: () => { const a = MLS().add; if (!a) return; a.state = 'running'; nxcKick(); commit(); },
    nxcCancel: () => { MLS().add = null; nxcStop(); commit(); },
    nxcDone: () => { MLS().add = null; commit(); }
  });
}
