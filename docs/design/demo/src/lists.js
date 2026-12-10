/* SPDX-License-Identifier: GPL-3.0-only */
/* ===== Collections: choose, plan, install, by-hand downloads (the design for GUI-23, #720 and #690) =====
   Mock data only: every name is generic. The long list is generated here, not copied from anywhere. */
I.back = '<path d="M15 5l-7 7 7 7"/>';

const ML_G = [['fixes', 'Fixes', 30], ['textures', 'Textures', 90], ['light', 'Weather and light', 40], ['world', 'World', 62], ['people', 'Characters', 40], ['guns', 'Weapons and armor', 36], ['interiors', 'Interiors', 20], ['sound', 'Sound', 10], ['hand', 'Built or made manually', 4]];
const ML_W = ['Desert', 'Canyon', 'Neon', 'Dusty', 'Rusty', 'Frontier', 'Casino', 'Highway', 'Sunset', 'Salt', 'Copper', 'Mesa', 'Oasis', 'Prospector', 'Outpost', 'Ridge', 'Cactus', 'Boulder'];
const ML_N = { fixes: ['Fix', 'Patch', 'Bug Fixes', 'Crash Guard', 'Script Fix'], textures: ['Textures', 'Retexture', 'Surfaces', 'Roads', 'Signs', 'Rocks'], light: ['Skies', 'Weather', 'Lighting', 'Fog', 'Night Lights'], world: ['Props', 'Plants', 'Buildings', 'Clutter', 'Water', 'Trees'], people: ['Faces', 'Hair', 'Outfits', 'Creatures', 'Eyes'], guns: ['Weapons', 'Armor', 'Models', 'Animations', 'Scopes'], interiors: ['Interiors', 'Lamps', 'Suites', 'Kitchens'], sound: ['Sounds', 'Music', 'Ambience'] };
const ML_SZ = { fixes: [1, 15], textures: [30, 520], light: [8, 120], world: [15, 280], people: [15, 180], guns: [8, 150], interiors: [10, 90], sound: [8, 90], hand: [5, 60] };
/* names that the demo's own profiles already have, so a plan can show "Present" */
const ML_PUB = { 'Gear Checklist': 'https://mod.pub/mods/29', 'Unfound Loot': 'https://mod.pub/mods/24' };
const ML_HOSTS = ['https://www.nexusmods.com/newvegas/mods/', 'https://github.com/example/', 'https://www.moddb.com/mods/', 'https://example.com/files/'];
const ML_FIXED = { fixes: [null, 'YUP - Base Game and All DLC', 'NVAC - New Vegas Anti Crash', 'NVTF - New Vegas Tick Fix'], textures: ["NMC's Texture Pack", 'Ojo Bueno Texture Pack'], light: ['Interior Lighting Overhaul', 'Nevada Skies'], world: ['Wasteland Flora Overhaul', 'Old LOD Terrain', 'Old LOD Objects'], people: ['Fallout Character Overhaul'], guns: ['Weapon Retexture Project', 'Gear Checklist', 'Unfound Loot'] };
const ML_ROMAN = ['', ' II', ' III', ' IV', ' V', ' VI', ' VII', ' VIII'];
let ML_B = null;
function mlBeautiful() {
  if (ML_B) return ML_B;
  const r = rnd(20261129), seen = new Map(), mods = [], groups = ML_G.map(([id, title]) => ({ id, title }));
  ML_G.forEach(([gid, , n], gi) => {
    for (let k = 0; k < n; k++) {
      let name, src = 'nexus', note = '', how = '', url = '', file0 = null, why = '', on = true;
      const fx = (ML_FIXED[gid] || [])[k];
      if (gid === 'fixes' && k === 0) { name = 'Tale of Two Wastelands'; src = 'tool'; }
      else if (gid === 'hand') { name = ['Generated LOD', 'Raul Small Lamp Glow', 'Hand-cut Road Set', 'Hand-cut Rock Set'][k]; src = ['generated', 'addon', 'manual', 'manual'][k]; if (k === 2) { how = 'Download Hand-cut Road Set from the author’s page. It is picked up from Downloads.'; url = 'https://example.org/hand-cut-roads'; file0 = 'Hand-cut Road Set 1.2.7z'; note = 'staged manually in the 2026-11 runs; see open question on provenance'; } if (k === 3) { how = 'Download the installer from the page, run it, then mark it done here.'; url = 'https://example.org/hand-cut-rocks'; file0 = ''; note = 'a cut of a larger mod; needs a recipe'; } }
      else if (fx) { name = fx; if (fx.startsWith('Old LOD')) { on = false; why = 'Replaced by the LOD the Toolbox builds'; } }
      else { const base = `${ML_W[(k * 5 + gi * 3) % ML_W.length]} ${ML_N[gid][k % ML_N[gid].length]}`; const c = seen.get(base) || 0; seen.set(base, c + 1); name = base + ML_ROMAN[c]; }
      const h = hash(name), pos = mods.length + 1;
      if (src === 'nexus' && ML_PUB[name]) { src = 'url'; url = ML_PUB[name]; }
      else if (src === 'nexus' && !fx && h % 13 === 5) { src = 'url'; url = ML_HOSTS[(h >> 3) % 4] + (h % 900 + 100); }
      const ver = `${1 + (h % 3)}.${h % 10}`, slug = name.toLowerCase().replace(/[^a-z0-9]+/g, '-').replace(/^-|-$/g, '');
      const [lo, span] = ML_SZ[gid];
      mods.push({ id: slug, name, g: gid, on, why, src, ver, size: ['tool', 'generated', 'addon'].includes(src) ? 0 : Math.round(lo + r() * span), file: file0 !== null ? file0 : ['tool', 'generated', 'addon'].includes(src) ? '' : `${slug}-${ver}.7z`, how, url, note, q: 0, pos });
    }
  });
  /* the first 28 archives after the base fixes are already in the downloads folder; three of them ask install questions */
  const elig = mods.filter(m => m.pos > 4 && ['nexus', 'url'].includes(m.src) && !Object.values(ML_FIXED).flat().includes(m.name));
  ML_B = { id: 'beautiful', name: 'Beautiful', desc: 'Tale of Two Wastelands with textures, light and weather turned up.', ttw: true, bundled: true, groups, mods, seedReady: elig.slice(0, 28).map(m => m.id), asks: [elig[3].id, elig[11].id, elig[22].id] };
  ML_B.asks.forEach(id => { mods.find(m => m.id === id).q = 1; });
  return ML_B;
}

/* ---- state: one object in the saved state, made when first needed, so an older saved state still loads ---- */
/* ---- the Mods step of setup: the list a starting profile installs, and the profile it goes into ----
   A starting profile with mods gets the step. Beautiful installs the Beautiful collection; Vanilla+ and Hardcore install
   their own mods (seedList, with the profile's real mod ids); an imported collection installs the file it came from.
   A starting profile is built from nothing: its mods are taken out while setup runs and put back if another start is picked. */
function seedList(sd) {
  if (SEEDL[sd.id]) return SEEDL[sd.id];
  const groups = LIB.map(([title]) => ({ id: title, title }));
  const mods = LIB.flatMap(([title, ids]) => ids.filter(id => sd.on.includes(id)).map(id => ({ id, name: CAT[id].name, g: title, on: true, why: '', src: 'nexus', ver: CAT[id].ver, size: CAT[id].size, file: `${id}-${CAT[id].ver}.7z`, note: '', q: 0 })));
  mods.forEach((m, i) => { m.pos = i + 1; });
  return (SEEDL[sd.id] = { id: sd.id, name: sd.name, desc: sd.blurb, ttw: !!sd.ttw, bundled: true, seed: true, open: sd.open, groups, mods });
}
let SEEDL = {};
const wizHasMods = w => w.prof === 'mimport' || SEED.some(x => x.id === w.prof);
function wizListOf(w) {
  if (w.prof === 'beaut') return mlBeautiful();
  if (w.prof === 'mimport') return w.mlList ? mlGet(w.mlList) || null : null;
  const sd = SEED.find(x => x.id === w.prof); return sd ? seedList(sd) : null;
}
function wizTargetOf(w) {
  if (w.prof === 'mimport') return w.mlPid ? prof(w.mlPid) : null;
  return SEED.some(x => x.id === w.prof) ? prof(w.prof) : null;
}
/* entering the Mods step: a starting profile's mods are taken out and kept aside, and its TTW follows the setup choice */
function wizSetupEnter(w) {
  const p = wizTargetOf(w), L = wizListOf(w); if (!p || !L) return;
  if (w.prof !== 'mimport') {
    if (!w.snap) w.snap = {};
    if (!w.snap[p.id]) { w.snap[p.id] = clone({ mods: p.mods, plugins: p.plugins, groups: p.groups, ttwOn: p.ttwOn }); p.mods = []; p.plugins = []; p.groups = [{ id: 'ug', name: 'Ungrouped', open: true }]; }
  }
  if (L.ttw) p.ttwOn = w.ttw === 'added';
}
/* a starting profile that was left for another one gets its own mods back */
function wizSetupRestore(w, id) { if (w.snap && w.snap[id]) { Object.assign(prof(id), w.snap[id]); delete w.snap[id]; } }
function seedAdd(L, m, pid) {
  const p = prof(pid) || P(); if (p.mods.some(x => x.id === m.id)) return;
  let g = p.groups.find(x => x.name === m.g); if (!g) { g = { id: uid(), name: m.g, open: !!(L.open || []).includes(m.g) }; const ui = p.groups.findIndex(x => x.id === 'ug'); p.groups.splice(ui < 0 ? p.groups.length : ui, 0, g); }
  p.mods.push({ id: m.id, on: !!m.on, g: g.id, at: Date.now(), opts: m.id === 'b42' ? ['3D scopes', 'Weapon Mods Expanded patch'] : [] });
  CAT[m.id].plugins.forEach(pl => { if (!p.plugins.some(x => x.f === pl[0])) p.plugins.push({ f: pl[0], on: true }); });
  p.plugins.sort((a, b) => pinfo(a.f).rank - pinfo(b.f).rank);
}
const MLS = () => { const g = S.g; if (!g.ml) g.ml = { mine: [], dl: null, run: null, cat: {}, nx: null }; if (!g.ml.dl) { g.ml.dl = {}; mlBeautiful().seedReady.forEach(id => { g.ml.dl['beautiful:' + id] = 'ready'; }); SEED.filter(sd => sd.id !== 'beaut').forEach(sd => seedList(sd).mods.filter(m => m.on).slice(0, sd.id === 'vplus' ? 3 : 2).forEach(m => { g.ml.dl[sd.id + ':' + m.id] = 'ready'; })); } return g.ml; };
const ROWS_V2 = () => true;
const UM = { hand: {}, open: null, q: '', filt: 'all', g: {}, gf: {}, wait: {}, timers: {}, tried: {}, row: {}, afterWiz: null };
const mlAll = () => [mlBeautiful(), ...MLS().mine];
/* A group's fold is kept per profile and list, so another list or profile starts as it did. */
const mlGk = (L, gid) => `${P() ? P().id : ''}|${L.id}|${gid}`;
const mlGet = id => mlAll().find(l => l.id === id) || SEED.map(seedList).find(l => l.id === id);
const mlSz = mb => mb >= 1000 ? (mb / 1000).toFixed(1) + ' GB' : Math.round(mb) + ' MB';
const mlTotal = L => L.mods.reduce((a, m) => a + (m.size || 0), 0);
const plain = s => String(s == null ? '' : s).replace(/[<>&"]/g, '').slice(0, 80);
function mlHave(p) { return new Set(p.mods.map(m => CAT[m.id] ? CAT[m.id].name.toLowerCase() : '')); }
function mlStat(L, m, have) {
  if (have.has(m.name.toLowerCase())) return 'present';
  if (m.src === 'tool') return S.g.ttwInstalled ? 'present' : 'built';
  if (m.src === 'generated' || m.src === 'addon') return 'built';
  const r = MLS().run; if (r && r.list === L.id && r.done[m.id] === 'failed') return 'failed';
  if (r && r.list === L.id && r.done[m.id] === 'asks') return 'asks';
  if (UM.wait[L.id + ':' + m.id] === 'found') return 'missing'; /* the row says Found for a moment */
  if (MLS().dl[L.id + ':' + m.id] === 'ready') return 'ready';
  return m.on ? 'missing' : 'off'; /* the list switches it off and the archive is not here: nothing is needed */
}
/* the profile's own mod that a present collection mod is */
const mlProfMod = (p, m) => p.mods.find(x => CAT[x.id] && CAT[x.id].name.toLowerCase() === m.name.toLowerCase());
/* a collection is enabled when the mods of it that are installed in this profile are on: true, false, or 'mixed' */
function mlCollOn(L, p) {
  const pms = L.mods.map(m => mlProfMod(p, m)).filter(Boolean); if (!pms.length) return null;
  const n = pms.filter(m => m.on).length; return n === pms.length ? true : n ? 'mixed' : false;
}
function mlCounts(L, p) {
  const have = mlHave(p), c = { present: 0, ready: 0, missing: 0, built: 0, off: 0, failed: 0, asks: 0, all: L.mods.length, st: new Map() };
  L.mods.forEach(m => { const s = mlStat(L, m, have); c.st.set(m.id, s); if (s === 'ready' || s === 'failed' || s === 'asks') c.ready++; else if (s !== 'off') c[s]++; if (s === 'failed') c.failed++; if (s === 'asks') c.asks++; if (!m.on && s !== 'present') c.off++; });
  return c;
}
const mlNeedsTtw = (L, p) => L.ttw && !ttwActive(p);
const mlRun = () => MLS().run;
const mlWhere = m => ({ nexus: ['Nexus Mods', 'acc'], url: [siteName(m.url) || 'Website', ''], manual: [siteName(m.url) || 'Your file', 'warn'], file: ['Your file', ''], bundled: ['Bundled with the Toolbox', ''], tool: ['Built from your files', ''], generated: ['Built by the Toolbox', ''], addon: ['Made by raul', 'acc'] })[m.src];

/* ---- the engine of an install run: one mod at a time, in collection order ---- */
let MLT = null;
function mlStart(listId) {
  const L = mlGet(listId), p = P(), M = MLS(), c = mlCounts(L, p);
  const queue = L.mods.filter(m => { const s = c.st.get(m.id); return s === 'ready'; }).map(m => m.id);
  M.run = { list: listId, pid: p.id, queue, i: 0, state: 'running', stage: 'install', done: {}, err: null, t0: Date.now(), reason: '', retried: {} };
  if (U.run) { M.run.state = 'error'; M.run.err = { kind: 'busy' }; return commit(); }
  mlKick(); commit();
}
function mlKick() {
  const r = MLS().run; if (!r || r.state !== 'running') return;
  const L = mlGet(r.list);
  if (!J.mlrun) job('mlrun', 1e9, null, { label: `Installing ${L.name}` });
  if (!MLT) MLT = setInterval(mlStep, 380);
}
function mlStop() { delete J.mlrun; if (MLT) { clearInterval(MLT); MLT = null; } }
/* the collection's mods that bring a plugin, and where LOOT's rules put it */
const ML_RANK = { fixes: 30, guns: 55, world: 56, light: 60, interiors: 64, people: 66 };
const mlCat = (id, [name, ver, size, ln, pf, rk]) => { PIDX = null; CAT[id] = { name, ver, kind: pf ? 'plugin' : 'assets', size, plugins: pf ? [[pf, rk, [], '']] : [], what: `From the collection “${esc(ln)}”.` }; };
function mlAdd(L, m, pid, noSync) {
  if (L.seed) { seedAdd(L, m, pid); if (!noSync) syncShared(prof(pid) || P()); return; }
  /* a collection's mod that is one of the Toolbox's own mods (same name) is installed as that mod, so the profile holds the same one */
  const own = L.bundled ? Object.keys(CAT).find(k => CAT[k].name === m.name && !k.startsWith('ml-')) : null;
  if (own) { seedAdd(L, { id: own, g: plain((L.groups.find(g => g.id === m.g) || {}).title || 'Ungrouped'), on: m.on }, pid); if (!noSync) syncShared(prof(pid) || P()); return; }
  const p = prof(pid) || P(), M = MLS(), id = `ml-${L.id}-${m.id}`;
  if (p.mods.some(x => x.id === id)) return;
  const ver = /^[\w.\- ]{1,16}$/.test(m.ver || '') ? m.ver : '1.0';
  const rk = ML_RANK[m.g], pf = rk && hash(m.name) % 3 ? `${plain(m.name)}.esp` : '';
  M.cat[id] = [plain(m.name), ver, m.size || 1, plain(L.name), pf, rk || 0];
  mlCat(id, M.cat[id]);
  const gt = plain((L.groups.find(g => g.id === m.g) || {}).title || 'Ungrouped');
  let g = p.groups.find(x => x.name === gt); if (!g) { g = { id: uid(), name: gt, open: false }; const ui = p.groups.findIndex(x => x.id === 'ug'); p.groups.splice(ui < 0 ? p.groups.length : ui, 0, g); }
  p.mods.push({ id, on: !!m.on, g: g.id, at: Date.now(), opts: [] });
  if (pf) { const at = p.plugins.reduce((a, x, i) => (pinfo(x.f).rank <= rk ? i + 1 : a), 0); p.plugins.splice(at, 0, { f: pf, on: true }); }
  if (!noSync) syncShared(p);
}
/* the example profile Beautiful holds the whole Beautiful collection: every mod on, grouped like the collection, folded except the first group */
const ML_ADDED = ['nexus', 'url', 'manual'];
function seedBeautiful() {
  const p = prof('beaut'), L = mlBeautiful(); if (!p || S.g.bseed) return; S.g.bseed = 1;
  p.mods.forEach(m => { if (!m.id.startsWith('ml-beautiful-')) m.on = false; });
  L.mods.filter(m => ML_ADDED.includes(m.src)).forEach(m => mlAdd(L, { ...m, on: true }, 'beaut', true));
  p.mods.forEach(m => { if (m.id.startsWith('ml-beautiful-')) m.on = true; });
  const first = p.groups.find(g => p.mods.some(m => m.g === g.id && m.id.startsWith('ml-beautiful-')));
  p.groups.forEach(g => { g.open = g === first; });
  syncShared(p); recordVersion(p); p.pending = null;
  p.versions.forEach(v => { v.snap = vsnap(p); });
}
function mlStep() {
  const M = MLS(), r = M.run, sc = S.g.scen;
  if (!r || r.state !== 'running') return mlStop();
  const L = mlGet(r.list), N = r.queue.length;
  if (r.i >= N) {
    if (r.stage === 'install') { r.stage = 'sort'; r.sortT = Date.now(); return render(); }
    if (Date.now() - r.sortT < 1100) return;
    const p = prof(r.pid); if (p) { recordVersion(p); }
    r.state = 'done'; r.t1 = Date.now(); mlStop(); if (S.wiz.done && r.list === 'beautiful') { S.g.modsLater = false; seedBeautiful(); } store.save(); toast(`Installed ${plural(Object.values(r.done).filter(v => v === 'ok').length, 'mod')} from ${L.name}`); return commit();
  }
  const m = L.mods.find(x => x.id === r.queue[r.i]);
  if (sc.mlDisk && r.i === 3) { r.state = 'error'; r.err = { kind: 'disk', mod: m.name, need: '1.4 GB', free: '0.3 GB' }; mlStop(); return commit(); }
  if (sc.mlFail && r.i === 4 && !r.retried[m.id]) r.done[m.id] = 'failed';
  else if (m.q && !r.answered) r.done[m.id] = 'asks';
  else { mlAdd(L, m, r.pid); r.done[m.id] = 'ok'; }
  r.i++;
  if (J.mlrun) J.mlrun.start = Date.now() - 1e9 * (r.i / (N + 1));
  store.save(); render();
}
function mlAfterLoad() {
  const M = S.g.ml; if (!M) return;
  Object.entries(M.cat || {}).forEach(([id, c]) => mlCat(id, c));
  if (M.run && M.run.state === 'running') { M.run.state = 'stopped'; M.run.reason = 'The Toolbox was closed'; }
  if (M.add && M.add.state === 'running') M.add.state = 'paused';
  if (M.add && M.add.state === 'hand') setTimeout(nxcKick, 0);
  if (M.nx && M.nx.run && M.nx.run.state === 'running') { M.nx.run.state = 'stopped'; M.nx.run.reason = 'The Toolbox was closed'; }
}

/* ---- the Collections page ---- */
const collHead = () => hdr('box', 'Collections', plural(mlAll().length, 'collection'));
function listsTab(p) {
  UM.row = UM.row || {};
  return UM.open && mlGet(UM.open) ? mlPlan(p, mlGet(UM.open)) : mlChoose(p);
}
function mlRunBanner(p) {
  const r = mlRun(); if (!r || (UM.open && r.list === UM.open)) return '';
  const L = mlGet(r.list), st = r.state === 'running' && r.stopping ? `Stopping… · ${esc(L.name)}` : r.state === 'running' ? `Installing ${esc(L.name)} · ${r.i} of ${r.queue.length}` : r.state === 'stopped' ? `Install of ${esc(L.name)} stopped` : r.state === 'error' ? `Install of ${esc(L.name)} requires you` : `${esc(L.name)} is installed`;
  return `<div class="banner ${r.state === 'error' ? 'err' : r.state === 'stopped' ? 'warn' : r.state === 'done' ? 'ok' : 'acc'}" role="status"><span class="bi">${ic(r.state === 'running' ? 'refresh' : r.state === 'done' ? 'ok' : 'warn', 22, r.state === 'running' ? 'spin' : '')}</span><div><div class="bt">${st}</div></div><div class="ba">${btn('Show', { k: 'primary', act: 'mlOpen', arg: r.list })}</div></div>`;
}
/* Proposal (docs/design/actions.md): the page lists only the collections you have added, each with one small status; adding is one primary in the header that opens the catalog. */
const ML_CATALOG = [
  { id: 'beautiful', name: 'Beautiful', desc: 'Tale of Two Wastelands with textures, light and weather turned up.', mods: 332, gb: 47.3, ttw: true, src: 'bundled' },
  { id: 'beautiful-lite', name: 'Beautiful Lite', desc: 'The same look with lighter textures, for older graphics cards.', mods: 210, gb: 18.2, ttw: true, src: 'bundled', proposed: true },
  { id: 'wsg', name: 'Wasteland Survival Guide', desc: 'The base New Vegas list: fixes, stability and a few quality-of-life mods.', mods: 160, gb: 9.5, ttw: false, src: 'bundled', proposed: true, terms: 'The guide must allow a list that only references its mods: to check.' },
  { id: 'wsg-ttw', name: 'Wasteland Survival Guide with TTW', desc: 'The guide above on top of Tale of Two Wastelands.', mods: 175, gb: 31.0, ttw: true, src: 'bundled', proposed: true, terms: 'Same terms question as the base guide.' },
  { id: 'essentials', name: 'Essentials: fixes only', desc: 'Only the bug fixes and the stability mods. No looks change.', mods: 38, gb: 0.4, ttw: false, src: 'bundled' },
  { id: 'vnv', name: 'Viva New Vegas style essentials', desc: 'The well-known essentials, as a list of references.', mods: 120, gb: 6.8, ttw: false, src: 'bundled', proposed: true, terms: 'Unclear: its terms are to be read before it is bundled; the owner decides.' }
];
const mlStatus = (L, p) => {
  const c = mlCounts(L, p), r = mlRun(), run = r && r.list === L.id ? r : null, tot = L.mods.filter(m => c.st.get(m.id) !== 'off' && c.st.get(m.id) !== 'built').length || 1;
  const hand = L.mods.filter(m => m.src === 'manual' && c.st.get(m.id) !== 'present').length;
  if (run && run.state === 'running') return ['run', `Installing ${run.i} of ${run.queue.length}`];
  if (c.present >= tot) return ['ok', 'Installed ✓'];
  if (!c.present && !c.ready) return ['off', 'Not started'];
  if (hand) return ['warn', `${hand} ${hand === 1 ? 'needs' : 'need'} manual action`];
  return ['info', `${c.present} of ${tot} installed`];
};
function mlChoose(p) {
  if (ROWS_V2()) {
    const all = mlAll(), row = L => {
      const c = mlCounts(L, p), [k, t] = mlStatus(L, p), tot = L.mods.filter(m => c.st.get(m.id) !== 'off' && c.st.get(m.id) !== 'built').length || 1, done = k === 'ok', run = k === 'run';
      const need = mlNeedsTtw(L, p);
      /* the card: icon, name, one line of description, one meta line, the state, one action; every text is one line with an ellipsis and its full text on hover */
      const meta = [plural(L.mods.length, 'mod'), mlTotal(L) ? mlSz(mlTotal(L)) : '', need ? 'Requires TTW' : ''].filter(Boolean).join(' · ');
      const state = done ? `<span class="okc cs">${ic('ok', 16)}Installed</span>` : `<div class="cbar">${jbar({ p: c.present / tot, total: tot, segs: [['ok', c.present]] }, '', '', null, { bare: true, still: true })}<span class="muted cn">${run ? t : `${c.present} of ${tot} installed`}</span></div>`;
      const one = (cls, txt) => `<div class="${cls}" title="${esc(txt)}">${esc(txt)}</div>`;
      return `<div class="crow click" role="button" tabindex="0" data-collrow="${esc(L.id)}" data-act="mlCard" data-arg="${esc(L.id)}" data-k="mlc:${esc(L.id)}" aria-label="${esc(L.name)}"><span class="cico">${ic('box', 26)}</span><div class="cinfo">${one('cnm', L.name)}${L.desc ? one('sub', L.desc) : ''}${one('cmeta muted', meta)}</div><div class="cstate">${state}</div><span class="cact">${(on => on === null ? '' : `<span class="csw">${sw(on, 'mlCollSw', L.id, `${L.name}: ${on === true ? 'enabled' : on ? 'partly enabled' : 'disabled'}`)}</span>`)(mlCollOn(L, p))}${btn(done || !c.present ? 'Open' : 'Continue', { k: done || !c.present ? 'sec' : 'primary', act: 'mlOpen', arg: L.id })}</span></div>`;
    };
    return pageWrap('mods-lists', collHead() + mlRunBanner(p) + (all.length ? `<div class="crows">${all.map(row).join('')}</div>` : '') + addColl());
  }
  const row = L => { const need = mlNeedsTtw(L, p); return `<div class="r click" role="button" tabindex="0" data-act="mlOpen" data-arg="${esc(L.id)}" data-k="mll:${esc(L.id)}" style="min-height:64px"><div style="min-width:0;flex:1"><div class="nm">${esc(L.name)}</div><div class="sub">${esc(L.desc || '')}</div></div><span class="end">${need ? tag('Requires TTW', 'warn', 'ttw') : ''}${L.nexus ? nxcRowEnd(L) : ''}${tag(plural(L.mods.length, 'mod'))}${tag(mlTotal(L) ? mlSz(mlTotal(L)) : '–')}${ic('chev', 16, 'muted')}</span></div>`; };
  const mine = MLS().mine;
  abar(btn('Import collection…', { k: 'primary', icon: 'plus', act: 'mlImport', arg: '' }) + btn('Install from Nexus…', { k: 'ghost', icon: 'link', act: 'nxcOpen', arg: '' }) + btn('Export profile…', { k: 'ghost', icon: 'up', act: 'mlExport', arg: '' }));
  return pageWrap('mods-lists', collHead() + nxcCard() + mlRunBanner(p) + `<div class="sec">${sech('Bundled with the Toolbox', '1', { fold: U.secs.mlBundled !== false, click: ['secS', 'mlBundled'], plain: 'Bundled with the Toolbox' })}${U.secs.mlBundled !== false ? `<div class="rows">${row(mlBeautiful())}</div>` : ''}</div>${mine.some(l => l.nexus) ? `<div class="sec">${sech('From Nexus', String(mine.filter(l => l.nexus).length), { fold: U.secs.mlNexus !== false, click: ['secS', 'mlNexus'], plain: 'From Nexus' })}${U.secs.mlNexus !== false ? `<div class="rows">${mine.filter(l => l.nexus).map(row).join('')}</div>` : ''}</div>` : ''}
    <div class="sec">${sech('My collections', String(mine.filter(l => !l.nexus).length), { fold: U.secs.mlMine !== false, click: ['secS', 'mlMine'], plain: 'My collections' })}${U.secs.mlMine !== false ? `<div class="rows">${mine.some(l => !l.nexus) ? mine.filter(l => !l.nexus).map(row).join('') : `<div class="empty">No collections of your own yet. Import one from the header.</div>`}</div>` : ''}</div>`);
}
function mlRowHTML(L, m, st, p) {
  const q = UM.q, k = L.id + ':' + m.id, w = UM.wait[k], o = UM.row[k], r = mlRun(), W = mlWhere(m);
  const stat = st === 'present' ? stt('ok', r && r.list === L.id && r.done[m.id] === 'ok' ? 'Installed' : 'Present') : st === 'ready' ? tag('In downloads', 'acc', 'archive') : st === 'failed' ? stt('fail', 'Failed') : st === 'asks' ? tag('Asks questions', 'info', 'info') : st === 'built' ? (m.src === 'tool' ? tag('Requires TTW', 'warn', 'ttw') : '') : st === 'off' ? tag('Disabled') : '';
  const pm = st === 'present' ? mlProfMod(p, m) : null;
  /* no switch changes the profile while an install writes it */
  let box = pm ? cbx(pm.on, 'mlModToggle', m.id, `${m.name} ${pm.on ? 'enabled' : 'disabled'} in ${p.name}`) : '';
  if (r && r.state === 'running') box = box.replace('<button ', '<button disabled ');
  let act = '', sub = '';
  /* a downloaded file waits in the downloads folder: its row installs just that mod, off while an install writes the profile */
  if (st === 'ready') act = btn('Install', { k: 'sec', cls: 'sm', icon: 'dl', act: 'mlInstallOne', arg: m.id, dis: !!(r && r.state === 'running') });
  if (st === 'failed') { act = btn('Retry', { k: 'sec', cls: 'sm', act: 'mlRetry', arg: m.id }) + btn('Skip', { k: 'ghost', cls: 'sm', act: 'mlSkip', arg: m.id }); sub = esc(r.fail && r.fail[m.id] || 'The archive is damaged: it ends too early.'); }
  /* a mod that asks questions only says so: no “Answer…” until the Toolbox has a questions dialog */
  else if (st === 'missing') {
    const nx = typeof nxRowState === 'function' ? nxRowState(k) : null;
    if (nx) { act = nx.html; }
    else if (w === 'waiting') act = stt('run', 'Waiting for you in the browser');
    else if (w && w.timeout) { act = stt('warn', 'Not found yet') + btn('Retry', { k: 'sec', cls: 'sm', act: 'mlOpenPage', arg: m.id }); sub = 'No file came in for 10 minutes. Download it, then retry.'; }
    else if (w === 'found') act = stt('ok', 'Found the file');
    else if (w && w.wrong) { act = nxOneBtn(m) + btn('Open page again', { k: 'sec', cls: 'sm', icon: 'ext', act: 'mlOpenPage', arg: m.id }); sub = `<span class="errc">${ic('err', 14)} ${esc(w.wrong)}</span>`; }
    else if (m.src === 'manual') { act = btn('Source link', { k: 'ghost', cls: 'sm', icon: 'ext', act: 'mlOpenPage', arg: m.id }); sub = esc(m.how || ''); }
    else act = btn('', { k: 'ghost', cls: 'icon sm', icon: 'dl', act: 'mlDl', arg: 'm:' + m.id, title: 'Download' });
  }
  if (!m.on && st !== 'present') sub = sub || `Disabled: ${esc(m.why)}`;
  if (ROWS_V2()) {
    /* coll row: number, name, one status column, the source as muted text; actions only on hover or focus (always for a failure or a wait) */
    const ST = { present: ['ok', 'okc', 'Present'], ready: ['box', 'accc', 'Not installed'], failed: ['warn', 'errc', 'Failed'], missing: m.src === 'manual' ? ['hand', 'warnc', 'Manual'] : ['dl', 'muted', 'To download'], asks: ['info', 'infoc', 'Asks questions'], built: ['lock', 'muted', 'Built by the Toolbox'], off: ['off', 'muted', 'Disabled'] };
    const [si, sc, stt1] = ST[st] || ST.off, st1 = `<span class="${sc}" title="${stt1}" style="display:inline-flex">${ic(si, 16)}</span>`;
    const keep = st === 'failed' || /class="stt/.test(act);
    const why = st === 'failed' || w ? sub : '';
    return `<div class="mrow coll ${o ? 'open' : ''}" data-key="mlr-${esc(m.id)}"><div class="r click" data-act="mlRow" data-arg="${esc(m.id)}" style="min-height:44px"><span class="num">${m.pos}</span><div style="min-width:0;flex:1"><button type="button" class="nm" style="text-align:left;${st === 'present' && !(pm && pm.on) ? 'color:var(--muted)' : ''}" data-act="mlRow" data-arg="${esc(m.id)}" data-k="mlr:${esc(m.id)}" aria-expanded="${!!o}">${hl(m.name, q)}</button>${why ? `<div class="sub">${why}</div>` : ''}</div><span class="src muted" title="${W ? esc(W[0]) : ''}">${W && m.url ? siteMark(W[0]) : ''}${W ? W[0] : ''}</span><span class="stc">${st1}</span><span class="swc">${pm ? sw(pm.on, 'mlModToggle', m.id, (pm.on ? 'Disable ' : 'Enable ') + m.name, r && r.state === 'running') : ''}</span><span class="ra ${keep ? 'keep' : ''}">${act}</span></div>${o ? mlDetail(L, m, st) : ''}</div>`;
  }
  return `<div class="mrow ${o ? 'open' : ''}" data-key="mlr-${esc(m.id)}"><div class="r click" data-act="mlRow" data-arg="${esc(m.id)}" style="min-height:52px"><span class="num">${m.pos}</span>${pm ? `<span class="hit" data-act="mlModToggle" data-arg="${esc(m.id)}">${box}</span>` : '<span class="hit"></span>'}<div style="min-width:0;flex:1"><button type="button" class="nm" style="text-align:left;${st === 'present' && !(pm && pm.on) ? 'color:var(--muted)' : ''}" data-act="mlRow" data-arg="${esc(m.id)}" data-k="mlr:${esc(m.id)}" aria-expanded="${!!o}">${hl(m.name, q)}</button>${sub ? `<div class="sub">${sub}</div>` : ''}</div><span class="end">${!m.on ? tag('Disabled', 'warn') : ''}${W && st !== 'present' ? tag(W[0], W[1]) : ''}${stat}${act}<button type="button" class="chev ${o ? 'on' : ''}" data-act="mlRow" data-arg="${esc(m.id)}" aria-label="Details for ${esc(m.name)}" tabindex="-1">${ic('chev', 16)}</button></span></div>${o ? mlDetail(L, m, st) : ''}</div>`;
}
function mlDetail(L, m, st) {
  const W = mlWhere(m);
  return `<div class="mdet"><dl class="kv"><dt>Where</dt><dd>${W[0]}${m.src === 'url' ? ' · checked by its sha256' : ''}</dd>${m.file ? `<dt>File</dt><dd class="mono">${esc(m.file)}</dd>` : ''}${m.size ? `<dt>Size</dt><dd>${mlSz(m.size)}</dd>` : ''}<dt>In the collection</dt><dd>No. ${m.pos} of ${L.mods.length} · ${esc((L.groups.find(g => g.id === m.g) || {}).title || 'No group')}</dd>${m.how ? `<dt>How</dt><dd>${esc(m.how)}</dd>` : ''}${!m.on ? `<dt>Disabled</dt><dd>${esc(m.why)}</dd>` : ''}</dl><div class="acts">${st === 'missing' && m.src !== 'manual' ? btn('Open page', { k: 'sec', cls: 'sm', icon: 'ext', act: 'mlOpenPage', arg: m.id }) : ''}${m.src === 'manual' || m.src === 'url' ? btn('Source link', { k: 'ghost', cls: 'sm', icon: 'ext', act: 'mlOpenPage', arg: m.id }) : ''}</div></div>`;
}
function mlPlanParts(p, L) {
  const c = mlCounts(L, p), r = mlRun(), mine = r && r.list === L.id ? r : null, running = mine && mine.state === 'running', q = UM.q, filt = UM.filt;
  const need = mlNeedsTtw(L, p), ttwNo = !S.g.ttwInstalled;
  const filtered = !!q || filt !== 'all';
  if (!filtered) UM.gf = {};
  const match = m => { const s = c.st.get(m.id); if (ROWS_V2() && !UM.showOff && !m.on && s !== 'present') return false; if (q && !m.name.toLowerCase().includes(q.toLowerCase())) return false; if (filt === 'ready') return s === 'ready' || s === 'failed' || s === 'asks'; if (filt === 'missing') return s === 'missing'; if (filt === 'present') return s === 'present'; if (filt === 'off') return !m.on && s !== 'present'; return true; };
  const groups = L.groups.length ? L.groups : [{ id: '', title: 'Mods' }];
  const secs = groups.map((g, gi) => {
    const gm = L.mods.filter(m => (m.g || '') === g.id), vis = gm.filter(match);
    if (filtered && !vis.length) return '';
    const gk = mlGk(L, g.id);
    /* with no search or filter the fold the person kept wins; a search or filter opens every group, and a click still folds one until it ends */
    const open = filtered ? UM.gf[gk] !== false : UM.g[gk] === true || (UM.g[gk] === undefined && gi === 0);
    const part = open ? vis : [];
    const done = gm.filter(m => c.st.get(m.id) === 'present').length;
    if (ROWS_V2()) {
      const miss = gm.filter(m => c.st.get(m.id) === 'missing' && m.src !== 'manual').length, bar = Math.round(100 * done / Math.max(1, gm.length));
      const rd = gm.filter(m => ['ready', 'asks'].includes(c.st.get(m.id))).length, fl = gm.filter(m => c.st.get(m.id) === 'failed').length, tl = Math.max(1, gm.length);
      const sb = segbar([['ok', done, 'Installed'], ['ready', rd, 'Not installed'], ['fail', fl, 'Failed']], tl);
      const hn = gm.filter(m => m.src === 'manual' && c.st.get(m.id) !== 'present').length, tb = UM.tab || 'ov';
      const act = running ? '' : tb === 'dl' ? (miss ? btn(`Download (${miss})`, { k: 'ghost', cls: 'sm', icon: 'dl', act: 'mlDl', arg: 'g:' + g.id }) : '') : tb === 'rd' ? (rd ? btn(`Install all (${rd})`, { k: 'ghost', cls: 'sm', icon: 'box', act: 'mlInstall', arg: '' }) : '') : tb === 'in' || tb === 'hand' ? '' : (done === gm.length ? `<span class="okc" style="display:inline-flex" title="Everything here is installed">${ic('ok', 18)}</span>` : '');
      const cnt = tb === 'dl' ? cntOf(gm.length - miss, gm.length, 'downloaded', { err: fl > 0 }) : tb === 'rd' ? cntOf(rd, gm.length, 'ready to install', { warn: rd > 0 }) : tb === 'hand' ? cntOf(hn, gm.length, 'manual', { warn: hn > 0 }) : cntOf(done, gm.length, 'installed', { err: fl > 0 });
      return `<div class="sec grp coll"><div class="sech click gh" data-act="mlFold" data-arg="${esc(g.id)}"><button type="button" class="t" style="text-transform:uppercase" data-act="mlFold" data-arg="${esc(g.id)}" data-k="mlg:${esc(g.id)}" aria-expanded="${open}">${esc(g.title)}</button><span class="gbar">${sb}<span class="pl-chipslot">${cnt}</span></span><span class="gact">${act}</span>${fold(open, 'mlFold', g.id, (open ? 'Fold ' : 'Unfold ') + g.title)}</div>${open ? `<div class="rows collrows ${tb === 'in' || tb === 'ov' ? '' : 'nohit'}">${part.map(m => mlRowHTML(L, m, c.st.get(m.id), p)).join('')}</div>` : ''}</div>`;
    }
    return `<div class="sec grp"><div class="sech click" data-act="mlFold" data-arg="${esc(g.id)}"><button type="button" class="t" style="text-transform:uppercase" data-act="mlFold" data-arg="${esc(g.id)}" data-k="mlg:${esc(g.id)}" aria-expanded="${open}">${esc(g.title)}</button><span class="r8">${filtered ? `${vis.length} of ${gm.length}` : `${done} of ${gm.length} present`}</span>${fold(open, 'mlFold', g.id, (open ? 'Fold ' : 'Unfold ') + g.title)}</div>${open ? `<div class="rows">${part.map(m => mlRowHTML(L, m, c.st.get(m.id), p)).join('')}</div>` : ''}</div>`;
  }).join('');
  const none = filtered && !L.mods.some(match) ? `<div class="empty">No mods match${q ? ` “${esc(q)}”` : ''}. ${btn('Clear filters', { k: 'ghost', cls: 'sm', act: 'mlClear', arg: '' })}</div>` : '';
  const ready = c.ready - c.failed - c.asks, canGo = !need && !running && ready > 0;
  /* banners and the run card */
  let top = mlRunBanner(p);
  if (need) top += `<div class="banner warn" role="note"><span class="bi">${ic('ttw', 22)}</span><div><div class="bt">${esc(L.name)} requires Tale of Two Wastelands</div><div class="bs">${ttwNo ? 'Install TTW first, then install the collection.' : 'Enable TTW for this profile first.'}</div></div><div class="ba">${ttwNo ? btn('Install TTW…', { k: 'primary', icon: 'plus', act: 'ttwStart', arg: '' }) : btn('Enable TTW', { k: 'primary', act: 'ttwToggle', arg: '' })}</div></div>`;
  if (!L.mods.length) top += `<div class="empty">This collection has no mods.</div>`;
  top += mlRunCard(L, p, mine, c) + (typeof nxPrompt === 'function' ? nxPrompt(L, c, mine) : '');
  const waiting = Object.entries(UM.wait).filter(([k, v]) => k.startsWith(L.id + ':') && v === 'waiting').length;
  if (waiting) top += `<div class="banner info" role="status"><span class="bi">${ic('refresh', 22, 'spin')}</span><div><div class="bt">Watching your Downloads folder</div><div class="bs">A file is used when its name, size and checksum match the collection. Other files are left alone.</div></div><div class="ba">${btn('Stop watching', { k: 'ghost', act: 'mlUnwatch', arg: '' })}</div></div>`;
  const tiles = statTiles([['Present', c.present, 'okc'], ['Ready to install', c.ready], ['To download', c.missing, c.missing ? 'warnc' : ''], ['Disabled', c.off]], 'margin-bottom:12px');
  const handSec = mlHandSection(L, c);
  const inst = L.mods.map(m => c.st.get(m.id) === 'present' ? mlProfMod(p, m) : null).filter(Boolean), nOn = inst.length ? inst.filter(x => x.on).length : null;
  const head = `<div class="card" style="display:flex;gap:14px;align-items:center;flex-wrap:wrap">${btn('', { k: 'ghost', cls: 'icon', icon: 'back', act: 'mlBack', arg: '', title: 'Back to Collections', key: 'mlback' })}<div style="flex:1;min-width:240px"><div style="font-size:1.35rem;font-weight:700">${esc(L.name)}</div><div class="muted">${esc(L.desc || '')}</div></div><div style="display:flex;gap:8px;flex-wrap:wrap">${tag(plural(L.mods.length, 'mod'))}${mlTotal(L) ? tag(mlSz(mlTotal(L))) : ''}${nOn !== null ? tag(`${nOn} enabled in ${p.name}`, nOn ? 'ok' : '') : ''}${L.ttw ? tag('Requires TTW', need ? 'warn' : 'ok', 'ttw') : ''}${L.bundled ? '' : tag('My collection', 'acc')}</div></div>`;
  const bar = fbar('ml', { ph: 'Search the collection', label: 'Search the collection', chips: [['all', 'All', c.all], ['ready', 'Ready', c.ready], ['missing', 'To download', c.missing], ['present', 'Present', c.present], ['off', 'Disabled', c.off]] });
  const openN = Math.min(10, L.mods.filter(m => c.st.get(m.id) === 'missing' && (m.src === 'nexus' || m.src === 'url') && !UM.wait[L.id + ':' + m.id]).length);
  const nxb = typeof nxPlanActions === 'function' ? nxPlanActions(L, c, mine, need) : '';
  const actsH = ((L.bundled ? '' : btn('Remove collection…', { k: 'ghost', icon: 'trash', act: 'mlRemove', arg: L.id })) + (running ? btn(mine.stopping ? 'Stopping…' : 'Cancel', { k: 'ghost', act: 'mlCancel', arg: '', dis: !!mine.stopping }) : (c.missing ? btn('Look in Downloads', { k: 'ghost', icon: 'dl', act: 'mlLook', arg: '' }) : '') + nxb + btn(nOn < inst.length && inst.length < L.mods.length ? `Enable ${inst.length - nOn} of ${L.mods.length}` : 'Enable all', { k: 'sec', icon: 'check', act: 'mlAllOn', arg: '', dis: !inst.length || nOn === inst.length, title: !inst.length ? 'No mod of this collection is installed yet; the rest are enabled when they arrive (a plugin waits for its master first)' : nOn === inst.length ? `Every installed mod is already enabled in ${p.name}` : undefined }) + btn(ready ? `Install ${plural(ready, 'mod')}…` : 'Install', { k: 'primary', icon: 'dl', act: 'mlInstall', arg: '', dis: !canGo, title: need ? 'Install Tale of Two Wastelands first' : !ready ? 'No downloaded files to install yet' : undefined })));
  return { head, top, tiles, bar, secs, none, actsH, hand: handSec, openN, nxb, canGo, ready, running, c };
}
/* Proposal (docs/design/actions.md): the collection is split into tabs; each tab owns its actions, the header has one primary. */
const ML_TABS = [['ov', 'Overview'], ['dl', 'To download'], ['rd', 'Not installed'], ['in', 'Installed'], ['hand', 'Manual'], ['ch', 'Installer choices'], ['log', 'Run log']];
const ML_TAB_FILT = { dl: 'missing', rd: 'ready', in: 'present' };
function mlPlanTabs(p, L, x) {
  const c = x.c, tab = UM.tab || 'ov', inst = L.mods.filter(m => c.st.get(m.id) === 'present').map(m => mlProfMod(p, m)).filter(Boolean), nOn = inst.filter(m => m.on).length;
  const handN = L.mods.filter(m => mlWhere(m)[0] !== undefined && (m.src === 'manual' || m.src === 'hand') && c.st.get(m.id) !== 'present').length;
  const n = { dl: mlDlIds(L, 'all').length, rd: c.ready, in: c.present, hand: handN };
  const tabs = `<div class="utabs" role="tablist" aria-label="Collection">${ML_TABS.map(([k, t]) => `<button type="button" role="tab" aria-selected="${k === tab}" data-act="mlTab" data-arg="${k}" data-k="mltab:${k}">${t}${n[k] ? `<i class="cnt">${n[k]} of ${L.mods.length}</i>` : ''}</button>`).join('')}</div>`;
  const sch0 = fbar('ml', { ph: 'Search', label: 'Search the collection', chips: null, compact: false }) + `<label class="tgl"><span>Show disabled</span>${sw(!!UM.showOff, 'mlShowOff', '', 'Show disabled mods')}</label>`;
  const grpHead = (title, acts) => `<div class="bar">${sch0}<span style="margin-left:auto;display:flex;gap:8px;align-items:center">${acts}</span></div>`;
  const sch = '';
  let body = '';
  if (tab === 'ov') {
    const next = x.canGo ? `Install ${plural(x.ready, 'mod')}` : c.missing ? `Download ${plural(c.missing, 'mod')}` : nOn < inst.length ? `Enable ${inst.length - nOn} mods` : 'Nothing left to do';
    body = x.top + ovExtra(L, p, c, x, handN);
  } else if (tab === 'dl') {
    body = grpHead(`To download · ${c.missing}`, (mlDlIds(L, 'all').length ? btn(`Download all (${mlDlIds(L, 'all').length})`, { k: 'sec', cls: 'sm', icon: 'dl', act: 'mlDl', arg: 'all' }) : '') + (x.nxb && !/Download \d+ from Nexus/.test(x.nxb) ? x.nxb : '')) + sch + x.secs + x.none;
  } else if (tab === 'rd') {
    body = grpHead(`Not installed · ${c.ready}`, btn(x.ready ? `Install ${plural(x.ready, 'mod')}…` : 'Install', { k: 'primary', cls: 'sm', icon: 'dl', act: 'mlInstall', arg: '', dis: !x.canGo })) + sch + x.secs + x.none;
  } else if (tab === 'in') {
    body = grpHead(`Installed · ${c.present}`, (inst.length && nOn < inst.length ? btn(`Enable all (${inst.length - nOn})`, { k: 'sec', cls: 'sm', icon: 'check', act: 'mlAllOn', arg: '' }) : '')) + sch + x.secs + x.none;
  } else if (tab === 'ch') {
    body = choicesV2(L, p);
  } else if (tab === 'hand') {
    body = x.hand || '<div class="empty">Nothing in this collection needs manual action.</div>';
  } else {
    const rr = mlRun() && mlRun().list === L.id ? mlRun() : null;
    body = rr && rr.state !== 'done' ? mlRunCard(L, p, rr, c) : outcomeCard(L, p, rr, c);
  }
  const tot = Math.max(1, c.all - c.built - c.off), pc = Math.round(100 * c.present / tot);
  const pri0 = ''; /* the install call to action lives only where it belongs: the Overview's next-step card and the Not installed tab's own header */
  const head2 = `<div class="phdr detail"><h1 title="${esc(L.desc || '')}">${esc(L.name)}</h1><span class="st muted" style="display:flex;gap:8px;align-items:center">${plural(L.mods.length, 'mod')}${mlTotal(L) ? ' · ' + mlSz(mlTotal(L)) : ''}${L.ttw ? tag('TTW', c.needTtw ? 'warn' : 'ok', 'ttw') : ''}</span>${pri0}</div>`;
  const stat = (ico, cls, n, t) => `<span title="${t}" style="display:inline-flex;align-items:center;gap:5px" class="${cls}">${ic(ico, 16)}<b>${n}</b></span>`;
  const hero = tab === 'ov' ? pcard(c, tot, handN) : '';
  return head2 + tabs + hero + body;
}
function mlPlan(p, L) {
  const x = mlPlanParts(p, L);
  if (typeof PROP === 'function' && PROP()) {
    const pri = x.running ? '' : x.canGo ? btn(`Install ${plural(x.ready, 'mod')}…`, { k: 'primary', icon: 'dl', act: 'mlInstall', arg: '' }) : x.c.missing ? btn('Look in Downloads', { k: 'primary', icon: 'dl', act: 'mlLook', arg: '' }) : '';
    abar((L.bundled ? '' : btn('Remove collection…', { k: 'ghost', act: 'mlRemove', arg: L.id })) + (x.running ? btn('Cancel run', { k: 'ghost', act: 'mlCancel', arg: '' }) : ''));
    return pageWrap('mods-lists-plan', mlPlanTabs(p, L, x) + (typeof nxResult === 'function' ? nxResult(L) : ''));
  }
  abar(x.actsH); return pageWrap('mods-lists-plan', collHead() + x.head + x.top + (typeof nxStatus === 'function' ? nxStatus(L, x.c) : '') + x.hand + x.bar + x.secs + x.none + (typeof nxResult === 'function' ? nxResult(L) : '')); }
/* A hand entry that points at a Nexus mod page and names its file is a Nexus file: the Toolbox finds it by name, so it is not here. */
/* every manual action still needed, in one place: why it is manual, the page, the exact file, the steps, and where it stands */
function mlHandStatus(L, m, st) {
  if (st === 'present' || UM.hand[L.id + ':' + m.id]) return 'done';
  return st === 'ready' && m.file ? 'found' : 'waiting';
}
function mlHandSection(L, c) {
  const ms = L.mods.filter(m => m.src === 'manual' && m.on && c.st.get(m.id) !== 'present');
  if (!ms.length) return '';
  const rows = ms.map(m => {
    const s = mlHandStatus(L, m, c.st.get(m.id)), needs = !m.file || /installer/i.test(m.how || ''), k = L.id + ':' + m.id;
    const host = m.url ? siteName(m.url) || 'site' : 'no page';
    const status = s === 'done' ? stt('ok', 'Picked up') : s === 'found' ? tag('Found in Downloads', 'acc', 'archive') : stt('run', 'Waiting');
    const steps = (m.how || '').split(/(?<=[.\n])\s+/).map(x => x.trim()).filter(Boolean);
    const cur = s === 'done' ? steps.length : s === 'found' ? Math.min(steps.length - 1, 1) : 0;
    const open = m.url ? btn('Open page', { k: 'sec', cls: 'sm', icon: 'ext', act: 'mlOpenPage', arg: m.id }) : '';
    const more = UM.hand[k] ? btn('', { k: 'ghost', cls: 'icon', icon: 'undo', act: 'mlHandUndo', arg: m.id, title: 'Not done' }) : needs && s !== 'done' ? btn('', { k: 'ghost', cls: 'icon', icon: 'check', act: 'mlHandDone', arg: m.id, title: 'Mark done' }) : '';
    return `<div class="hcard"><div class="hh"><span class="muted" style="display:inline-flex">${ic('hand', 18)}</span><span class="hn"><b>${esc(m.name)}</b><span class="chip">${esc(host)}</span></span><span class="hs">${status}</span><span class="ha">${open}</span><span class="hm">${more}</span></div><div class="hb">${m.file ? `<div class="hf"><span class="muted">Expected file</span><span class="mono">${esc(m.file)}</span></div>` : ''}${steps.length ? `<ol class="hsteps">${steps.map((x, i) => `<li class="${i < cur ? 'dn' : i === cur ? 'cu' : ''}"><span class="sn">${i < cur ? ic('check', 11) : i + 1}</span><span>${esc(x)}</span></li>`).join('')}</ol>` : ''}</div></div>`;
  }).join('');
  const left = ms.filter(m => mlHandStatus(L, m, c.st.get(m.id)) !== 'done').length;
  return `<div class="sec" data-key="mlhand"><div class="sech"><span class="t" style="text-transform:uppercase">Still to do manually</span><span class="r8"><span class="chip">${left} of ${ms.length} left</span></span></div><div class="hcards">${rows}</div></div>`;
}
function mlRunCard(L, p, r, c) {
  if (!r) return '';
  const N = r.queue.length, cur = r.state === 'running' && r.i < N ? L.mods.find(m => m.id === r.queue[r.i]) : null, left = Math.max(1, Math.round((N - r.i) * 0.5));
  if (r.state === 'running') return jobCard({ kind: 'box', title: `Installing ${L.name}`, stateText: r.stopping ? 'Stopping…' : r.stage === 'sort' ? 'Sorting the plugins' : 'Installing mods', act: btn(r.stopping ? 'Stopping…' : 'Cancel', { k: 'ghost', cls: 'sm', act: 'mlCancel', arg: '', dis: !!r.stopping }),
    j: Object.assign(r.pb ||= {}, { start: r.t0 || Date.now(), p: r.stage === 'sort' ? 1 : r.i / Math.max(1, N), total: N, failed: c.failed, skipped: c.asks }),
    bar: { kind: 'install', left: r.stage === 'sort' ? 'The last step' : `Mod ${Math.min(r.i + 1, N)} of ${N}${cur ? ' · ' + esc(cur.name) : ''}`, right: s => [c.asks ? `${c.asks} waiting for you` : '', s.etaText].filter(Boolean).join(' · ') } });
  if (r.state === 'stopped') return notice('warn', `Install stopped at ${r.i} of ${N}`, { act: btn('Resume', { k: 'sec', icon: 'play', act: 'mlResume', arg: '' }), details: `${esc(r.reason || 'You stopped it')}. The mods installed so far stay.`, dlgActs: btn('Discard', { k: 'ghost', act: 'mlDiscard', arg: '' }) });
  if (r.state === 'error') {
    const e = r.err || {}, why = e.kind === 'disk' ? [`Not enough space to go on`, `${esc(e.mod)} requires ${e.need} and ${e.free} are free. Free some space on the storage drive. ${r.i} of ${N} are installed.`] : [`The Instance is in use`, 'Close the game or the other Toolbox window, then try again.'];
    return notice('err', why[0], { act: btn('Try again', { k: 'sec', act: 'mlResume', arg: '' }), details: why[1], copy: 'ml' + e.kind, dlgActs: e.kind === 'disk' ? btn('Free up space…', { k: 'ghost', act: 'cleanCache', arg: '' }) : '' });
  }
  const v = Object.values(r.done), ok = v.filter(x => x === 'ok').length, fl = v.filter(x => x === 'failed').length, as = v.filter(x => x === 'asks').length, off = L.mods.filter(m => !m.on && r.done[m.id] === 'ok').length;
  const row = (n, t, b) => `<div class="r"><span class="nm">${n}</span><span class="end">${t}${b || ''}</span></div>`;
  return `<div class="card" role="status"><div class="phdr" style="margin:0 0 10px;min-height:0">${ic(fl ? 'warn' : 'ok', 24, fl ? 'warnc' : 'okc')}<h2 style="margin:0;font-size:1.15rem">${plural(ok, 'mod')} installed${off ? `, ${off} disabled as the collection says` : ''}</h2></div><div class="rows">${row('Still to download', stt(c.missing ? 'warn' : 'ok', String(c.missing)), c.missing ? btn('Show', { k: 'sec', cls: 'sm', act: 'mlFilt', arg: 'missing' }) : '')}${as ? row('Waiting for your answers', stt('info', String(as))) : ''}${fl ? row('Failed', stt('fail', String(fl)), btn('Retry all', { k: 'sec', cls: 'sm', act: 'mlRetry', arg: '' })) : ''}${r.sort === 'moves' ? row('Plugins', stt('warn', 'Not sorted yet'), btn('Sort…', { k: 'sec', cls: 'sm', act: 'sortGo', arg: '' })) : r.sort === 'unknown' ? row('Plugins', stt('wait', 'Not checked'), btn('Sort…', { k: 'sec', cls: 'sm', act: 'sortGo', arg: '' })) : ''/* a sorted order needs no row */}</div><div class="cca">${btn('Done', { k: 'primary', act: 'mlDiscard', arg: '' })}</div></div>`;
}

/* ---- dialogs ---- */
function mlQs(m) { const h = hash(m.id); const a = { t: 'Texture size', kind: 'one', opts: [['2k', '2K', 'Lighter on video memory. Fine for most screens.'], ['4k', '4K', 'Sharper. Requires more video memory.']] }, b = { t: 'Extras', kind: 'many', opts: [['snow', 'Snow patch', 'Adds snow to the northern textures.'], ['night', 'Night glow', 'Brighter signs after dark.']] }; return h % 2 ? [a, b] : [a]; }
function mlDlg(d, wrap) {
  const p = P();
  if (d.k === 'catalog') {
    const have = new Set([...mlAll().map(x => x.id), ...(S.g.catInst || [])]);
    const pc = (icon, title, desc, meta, act, cls = '') => catCard({ icon, title, desc, meta, action: act, done: cls === 'done' });
    const cards = ML_CATALOG.filter(c => !c.proposed).map(c => pc('box', esc(c.name), esc(c.desc), `${plural(c.mods, 'mod')} · ${c.gb} GB${c.ttw ? ' · TTW' : ''}`, have.has(c.id) ? status('ok', 'Installed') : btn(null, { verb: 'install', k: 'sec', act: 'mlCatAdd', arg: c.id }), have.has(c.id) ? 'done' : '')).join('');
    return `<div class="dlg catalog" role="dialog" aria-modal="true" aria-labelledby="dlgT" data-act="noop" data-arg=""><div class="chead"><h2 id="dlgT">Install a collection</h2>${btn('', { k: 'ghost', cls: 'icon', icon: 'x', act: 'dlgClose', arg: '', title: 'Close', aria: 'Close' })}</div>
      <p class="muted cintro">Bundled collections come with the Toolbox. Installing one sets it up fully.</p>
      <div class="gh2">Bundled with the Toolbox</div><div class="pcards">${cards}</div>
      <div class="gh2">From Nexus or a file</div><div class="pcards">${pc('link', 'From Nexus', 'Paste the link of a collection from Nexus Mods.', 'Link or slug', btn('Install…', { verb: 'install', k: 'sec', act: 'nxcOpen', arg: '' }))}${pc('archive', 'From a file', 'A collection file you were given. You see it before anything changes.', 'TOML file', btn('Choose file…', { k: 'sec', icon: 'folder', act: 'mlImport', arg: '' }))}</div></div>`;
  }
  if (d.k === 'install') { const L = mlGet(d.list), c = mlCounts(L, p), ready = c.ready - c.failed - c.asks, off = L.mods.filter(m => !m.on && c.st.get(m.id) === 'ready').length, asks = L.mods.filter(m => c.st.get(m.id) === 'ready' && m.q).length;
    return wrap(`Install ${plural(ready, 'mod')} into ${esc(p.name)}?`, `<dl class="kv" style="margin-bottom:12px"><dt>Adds</dt><dd>${plural(ready, 'mod')}, in collection order</dd>${off ? `<dt>Disabled</dt><dd>${off}, as the collection says</dd>` : ''}<dt>Stays as it is</dt><dd>Every mod the profile already has. Nothing is removed.</dd>${asks ? `<dt>Questions</dt><dd>${asks} ask install options. They wait for you.</dd>` : ''}<dt>Afterwards</dt><dd>The plugins are sorted</dd><dt>Not yet</dt><dd>${plural(c.missing, 'mod')} still to download</dd></dl>`, btn('Cancel', { k: 'ghost', act: 'dlgClose', arg: '' }) + btn('Install', { k: 'primary', icon: 'dl', act: 'mlGo', arg: '', key: 'dlgok' }), true); }
  if (d.k === 'ask') {
    const L = mlGet(d.list), m = L.mods.find(x => x.id === d.ids[0]), qs = mlQs(m), g = qs[d.page], left = d.ids.length - 1;
    return wrap(`${esc(m.name)} · install options`, `<p>Page ${d.page + 1} of ${qs.length} · ${g.t}${left ? ` · ${left} more mod${left === 1 ? '' : 's'} after this` : ''}</p>${fomodBlock({ kind: g.kind, t: g.t }, g.opts.map(o => { const on = g.kind === 'one' ? d.ch[g.t] === o[0] : (d.ch[g.t] || []).includes(o[0]); return `<button type="button" class="opt" role="${g.kind === 'one' ? 'radio' : 'checkbox'}" aria-checked="${on}" data-act="mlOpt" data-arg="${g.t}:${o[0]}:${g.kind}" data-k="opt:${o[0]}">${g.kind === 'one' ? '<span class="rd"></span>' : `<span class="cb" aria-checked="${on}">${on ? ic('check', 14) : ''}</span>`}<span><b>${o[1]}</b><div class="od">${o[2]}</div></span></button>`; }).join(''), fomodPicOf(d))}`,
      btn('Skip this mod', { k: 'ghost', act: 'mlAskSkip', arg: '' }) + (d.page ? btn('Back', { k: 'ghost', act: 'mlAskBack', arg: '' }) : '') + btn(d.page < qs.length - 1 ? 'Next' : 'Install', { k: 'primary', act: 'mlAskNext', arg: '' }), 'xl');
  }
  if (d.k === 'remove') return wrap(`Remove “${esc(plain(d.name))}”?`, `<p>The collection leaves My collections. Mods you installed from it stay installed.</p>`, btn('Cancel', { k: 'ghost', act: 'dlgClose', arg: '' }) + btn('Remove collection', { k: 'danger', act: 'mlRemoveOk', arg: d.list, key: 'dlgok' }));
  if (typeof mlDlgMore === 'function') return mlDlgMore(d, wrap);
  return '';
}

/* ---- handlers ---- */
function mlHooks(A, IN) {
  const R = () => render();
  Object.assign(A, {
    mlOpen: a => { if (UM.open && UM.open !== a) mlDropWaits(UM.open); UM.open = a; UM.q = ''; UM.filt = 'all'; UM.tab = 'ov'; U.focus = 'histback'; U.scrollTop = true; if (U.page !== 'colls') nav('colls'); R(); },
    mlBack: () => { const id = UM.open; mlDropWaits(id); UM.open = null; U.focus = 'mlc:' + id; U.scrollTop = true; R(); },
    mlFold: a => { const L = mlGet(UM.open), i = L.groups.findIndex(g => g.id === a), k = mlGk(L, a); if (UM.q || UM.filt !== 'all') { UM.gf[k] = UM.gf[k] === false; return R(); } UM.g[k] = UM.g[k] === undefined ? i !== 0 : !UM.g[k]; R(); },
    mlInstallOne: a => { if (mlRun() && mlRun().state === 'running') return; const L = mlGet(UM.open), m = L.mods.find(x => x.id === a); if (!m) return; mlAdd(L, m, S.active); toast(`Installed ${m.name}`); recordVersion(P()); commit(); },
    mlRow: a => { const k = UM.open + ':' + a; UM.row[k] = !UM.row[k]; R(); },
    mlModToggle: a => { if (mlRun() && mlRun().state === 'running') return; const p = P(), L = mlGet(UM.open), m = L.mods.find(x => x.id === a), pm = m && mlProfMod(p, m); if (pm) A.modToggle(pm.id); },
    mlAllOn: () => { const p = P(), L = mlGet(UM.open), ids = L.mods.map(m => mlProfMod(p, m)).filter(x => x && !x.on).map(x => x.id); if (!ids.length) return; change(`${L.name}: ${plural(ids.length, 'mod')} enabled`, pp => pp.mods.forEach(x => { if (ids.includes(x.id)) x.on = true; }), { event: `${plural(ids.length, 'mod')} of ${L.name} enabled` }); },
    mlShowOff: () => { UM.showOff = !UM.showOff; R(); },
    mlGrpDl: a => { const L = mlGet(UM.open), n = L.mods.filter(m => (m.g || '') === a && m.src !== 'manual').length; toast(`Downloading the missing files of this group`); },
    mlCatalog: () => openDlg({ t: 'ml', k: 'catalog' }),
    mlCatAdd: a => { S.g.catInst = [...(S.g.catInst || []), a]; const c = ML_CATALOG.find(x => x.id === a); toast('Installed ' + (c ? c.name : a)); R(); },
    mlTab: a => { UM.tab = a; UM.filt = ML_TAB_FILT[a] || 'all'; UM.q = ''; R(); },
    mlFilt: a => { UM.filt = a; if (a === 'missing' || a === 'ready') UM.q = ''; R(); },
    mlClear: () => { UM.q = ''; UM.filt = 'all'; R(); },
    mlInstall: () => { if (mlRun() && mlRun().state === 'running') return; openDlg({ t: 'ml', k: 'install', list: UM.open }); },
    mlGo: () => { U.dlg = null; U.focus = null; mlStart(UM.open); },
    /* an install takes a moment to stop: the page says so until it has */
    mlCancel: () => { const r = mlRun(); if (!r || r.state !== 'running' || r.stopping) return; r.stopping = true; mlStop(); render(); setTimeout(() => { if (!S.g.ml || S.g.ml.run !== r) return; r.stopping = false; r.state = 'stopped'; r.reason = 'You cancelled it'; const p = prof(r.pid); if (p) recordVersion(p); commit(); }, 100); },
    mlResume: () => { const r = mlRun(); if (!r) return; r.stopping = false; if (U.run) { r.state = 'error'; r.err = { kind: 'busy' }; return commit(); } if (r.err && r.err.kind === 'disk' && S.g.scen.mlDisk) { r.state = 'error'; return commit(); } r.state = 'running'; r.err = null; mlKick(); commit(); },
    mlDiscard: () => { const r = mlRun(); if (r && r.state !== 'running') { S.g.ml.run = null; U.focus = 'histback'; } commit(); },
    mlRetry: a => { const r = mlRun(); if (!r) return; const L = mlGet(r.list), ids = a ? [a] : Object.keys(r.done).filter(k => r.done[k] === 'failed'); ids.forEach(id => { const m = L.mods.find(x => x.id === id); mlAdd(L, m, r.pid); r.done[id] = 'ok'; r.retried[id] = 1; }); toast(`Installed ${plural(ids.length, 'mod')}`); commit(); },
    mlSkip: a => { const r = mlRun(); if (!r) return; r.done[a] = 'skipped'; commit(); },
    mlAsk: a => { const r = mlRun(), L = mlGet(UM.open), c = mlCounts(L, P()); const ids = a ? [a] : L.mods.filter(m => c.st.get(m.id) === 'asks' || (c.st.get(m.id) === 'ready' && m.q)).map(m => m.id); if (!ids.length) return; openDlg({ t: 'ml', k: 'ask', list: UM.open, ids, page: 0, ch: { 'Texture size': '2k', Extras: [] } }); },
    mlOpt: arg => { const [g, o, kind] = arg.split(':'), d = U.dlg; if (kind === 'one') d.ch[g] = o; else { const s = new Set(d.ch[g] || []); s.has(o) ? s.delete(o) : s.add(o); d.ch[g] = [...s]; } U.focus = 'opt:' + o; R(); },
    mlAskBack: () => { U.dlg.page--; U.dlgFresh = true; R(); },
    mlAskNext: () => { const d = U.dlg, L = mlGet(d.list), m = L.mods.find(x => x.id === d.ids[0]), qs = mlQs(m); if (d.page < qs.length - 1) { d.page++; U.dlgFresh = true; return R(); } mlAnswered(d, L, m, true); },
    mlAskSkip: () => { const d = U.dlg, L = mlGet(d.list), m = L.mods.find(x => x.id === d.ids[0]); mlAnswered(d, L, m, false); },
    mlOpenPage: a => { const L = mlGet(UM.open), m = L.mods.find(x => x.id === a), k = L.id + ':' + a; if (mlBadLink(m)) { toast(mlBadLinkText(m)); return R(); } toast(m.src === 'manual' ? 'The source link opened in your browser' : `The page for ${m.name} opened in your browser`); if (m.src === 'manual' || MLS().dl[k] === 'ready') return R(); mlWatch(L, m); },
    mlLook: () => { const L = mlGet(UM.open); toast('Looked in Downloads: nothing new matched'); R(); },
    mlHandDone: a => { UM.hand[UM.open + ':' + a] = true; toast('Marked done'); R(); },
    mlHandUndo: a => { delete UM.hand[UM.open + ':' + a]; R(); },
    mlUnwatch: () => { Object.keys(UM.wait).forEach(k => { const w = UM.wait[k]; if (w === 'waiting' || (w && w.timeout)) { mlDropTimers(k); delete UM.wait[k]; } }); toast('Stopped watching. Open the page again to wait for the file.'); R(); },
    mlCard: a => A.mlOpen(a),
    /* the card switch: disabling asks nothing (Undo in the toast); enabling asks whether this collection is the only one or comes on top */
    mlCollSw: a => { const p = P(), L = mlGet(a), on = mlCollOn(L, p); if (on === true) { const t = `Disabled ${L.name}`; change(t, q => L.mods.forEach(m => { const pm = mlProfMod(q, m); if (pm) pm.on = false; }), { toast: false }); toast(t, true); } else { U.dlg = { t: 'collOn', id: a, mode: 'only' }; U.focus = 'dlgok'; R(); } },
    collMode: a => { U.dlg.mode = a; R(); },
    collOnGo: () => { const d = U.dlg, L = mlGet(d.id), t = `Enabled ${L.name}${d.mode === 'only' ? ' only' : ''}`; U.dlg = null; change(t, q => { const mine = new Set(L.mods.map(m => mlProfMod(q, m)).filter(Boolean).map(m => m.id)); q.mods.forEach(m => { if (mine.has(m.id)) m.on = true; else if (d.mode === 'only') m.on = false; }); }, { toast: false }); toast(t, true); },
    mlRemove: a => openDlg({ t: 'ml', k: 'remove', list: a, name: mlGet(a).name }),
    mlRemoveOk: a => { const M = MLS(); M.mine = M.mine.filter(l => l.id !== a); if (UM.open === a) UM.open = null; U.dlg = null; U.focus = null; commit(); },
    mlGoLists: () => { mlDropWaits(UM.open); UM.open = null; nav('colls'); }
  });
  IN.mlq = v => { UM.q = v; R(); };
  /* wrappers: reset */
  const rs = A.doReset; A.doReset = () => { mlStop(); Object.keys(UM.timers).forEach(mlDropTimers); if (typeof nxStop === 'function') nxStop(); Object.assign(UM, { open: null, q: '', filt: 'all', g: {}, gf: {}, wait: {}, timers: {}, tried: {}, row: {}, afterWiz: null }); if (typeof nxReset === 'function') nxReset(); rs(); };
}
function mlAnswered(d, L, m, ok) {
  const r = mlRun(); const id = d.ids.shift();
  if (ok) { mlAdd(L, m, r ? r.pid : S.active); if (r) { r.done[id] = 'ok'; } else { /* no run: install straight away */ } MLS().dl[L.id + ':' + id] = 'ready'; }
  if (d.ids.length) { d.page = 0; d.ch = { 'Texture size': '2k', Extras: [] }; U.dlgFresh = true; return commit(); }
  U.dlg = null; U.focus = 'histback'; toast(ok ? 'Installed with your choices' : 'Skipped. It stays staged.'); const p = P(); recordVersion(p); commit();
}
/* only a web link is opened; anything else is said, and nothing is waited for */
const mlBadLink = m => { const link = m.url || m.page; return !!link && !/^https?:\/\//.test(link); };
const mlBadLinkText = m => `The address of ${m.name} cannot be opened: it is not an http or https link`;
/* the timers of one wait: a Retry, Stop watching and leaving the collection clear them, so an old one never ends a new wait */
function mlDropTimers(k) { (UM.timers[k] || []).forEach(clearTimeout); delete UM.timers[k]; }
/* what is waited for belongs to the open collection: leaving it drops the waits */
function mlDropWaits(listId) { Object.keys(UM.wait).forEach(k => { if (k.startsWith(listId + ':')) { mlDropTimers(k); delete UM.wait[k]; } }); }
/* a by-hand download: the Toolbox watches the downloads folder; about every fifth file is the wrong one the first time */
function mlWatch(L, m) {
  const k = L.id + ':' + m.id; mlDropTimers(k); const timers = UM.timers[k] = []; UM.wait[k] = 'waiting'; UM.tried[k] = (UM.tried[k] || 0) + 1; render();
  /* the wait runs out after ten minutes without a file: it stops, says so, and Retry waits again */
  timers.push(setTimeout(() => { if (UM.wait[k] === 'waiting') { UM.wait[k] = { timeout: true }; store.save(); render(); } }, 600000));
  timers.push(setTimeout(() => {
    if (UM.wait[k] !== 'waiting') return;
    if (hash(m.id) % 5 === 0 && UM.tried[k] === 1) UM.wait[k] = { wrong: hash(m.id) % 2 ? `The file ${m.file} has the right name but the wrong size (${mlSz(m.size * 0.92)}, the collection says ${mlSz(m.size)}). It was not used.` : `The file ${m.file} does not match the collection’s checksum. It was not used.` };
    else { UM.wait[k] = 'found'; MLS().dl[k] = 'ready'; store.save(); setTimeout(() => mlNextManual(L), 600); timers.push(setTimeout(() => { if (UM.wait[k] === 'found') delete UM.wait[k]; render(); }, 1800)); }
    render();
  }, 1700));
}

/* Install a collection: one quiet row at the end of the list; it opens the catalog modal */
function addColl() {
  return `<div class="addc"><div class="sech click addrow" role="button" tabindex="0" aria-haspopup="dialog" data-act="mlCatalog" data-arg="" data-k="addcoll"><span class="muted" style="display:inline-flex">${ic('plus', 16)}</span><span class="t">Install a collection</span></div></div>`;
}

