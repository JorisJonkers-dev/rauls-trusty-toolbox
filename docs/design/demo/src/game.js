/* SPDX-License-Identifier: GPL-3.0-only */
/* ===== Game settings: the game's INI files as controls, or as text; a field is edited one way only ===== */
const GS_FILES = ['Fallout.ini', 'FalloutPrefs.ini', 'FalloutCustom.ini'];
const GS_SIZES = ['1280 × 720', '1920 × 1080', '2560 × 1440', '3840 × 2160'];
const GS_DISPLAYS = [['Primary display', 3], ['DELL U2720Q · 3840×2160', 4], ['LG 27GL850 · 2560×1440', 3]];
const gsSizes = () => GS_SIZES.slice(0, (GS_DISPLAYS.find(d => d[0] === gsVal(null, { id: 'display', def: 'Primary display' })) || GS_DISPLAYS[0])[1]);
/* one field = one control and the INI keys it writes: [file, section, key] with the text each value becomes */
/* the layout the system's default output has now (the engine follows it when the setting is unset) */
const GS_AUTO_SPK = 'Auto (headphones)';
const GS_FIELDS = [
  { id: 'display', card: 'Display', label: 'Monitor', type: 'select', locked: true, opts: GS_DISPLAYS.map(d => d[0]), def: 'Primary display', keys: [['Fallout.ini', 'Display', 'iAdapter']], ini: v => [String(GS_DISPLAYS.findIndex(d => d[0] === v))] },
  { id: 'res', card: 'Display', label: 'Resolution', type: 'select', opts: GS_SIZES, def: '1920 × 1080', keys: [['FalloutPrefs.ini', 'Display', 'iSize W'], ['FalloutPrefs.ini', 'Display', 'iSize H']], ini: v => { const [w, h] = String(v).split(' × '); return [w, h]; } },
  { id: 'win', card: 'Display', label: 'Window mode', type: 'seg', lockOpts: ['Borderless'], opts: ['Fullscreen', 'Borderless', 'Windowed'], def: 'Fullscreen', keys: [['FalloutPrefs.ini', 'Display', 'bFull Screen'], ['FalloutPrefs.ini', 'Display', 'bBorderless']], ini: v => [v === 'Fullscreen' ? '1' : '0', v === 'Borderless' ? '1' : '0'] },
  { id: 'cap', card: 'Display', label: 'Frame rate limit', type: 'select', opts: ['60', '90', '120', '144', 'Off'], def: '60', keys: [['Fallout.ini', 'Display', 'iFrameLimit']], ini: v => [v === 'Off' ? '0' : v] },
  { id: 'vsync', card: 'Display', label: 'V-sync', type: 'sw', def: true, keys: [['Fallout.ini', 'Display', 'iPresentInterval']], ini: v => [v ? '1' : '0'] },
  { id: 'up', card: 'Graphics', label: 'Upscaling', help: 'Smaller render, sharper, more FPS', type: 'seg', opts: ['Off', 'FSR'], def: 'Off', keys: [['FalloutCustom.ini', 'Display', 'bEnableUpscaler']], ini: v => [v === 'FSR' ? '1' : '0'] },
  { id: 'look', card: 'Graphics', label: 'Look', help: 'Original is the game’s own light', type: 'seg', opts: ['Original', 'Modern'], def: 'Original', keys: [['FalloutCustom.ini', 'Display', 'sLookPreset']], ini: v => [v] },
  { id: 'shadow', card: 'Graphics', label: 'Shadow distance', type: 'range', min: 1, max: 5, def: 3, names: ['', 'Near', 'Short', 'Normal', 'Far', 'Very far'], keys: [['Fallout.ini', 'Display', 'fShadowDistance']], ini: v => [String(v * 1500)] },
  { id: 'aniso', card: 'Graphics', label: 'Texture filtering', help: 'Sharper at steep angles', type: 'seg', opts: ['Off', '4x', '8x', '16x'], def: '8x', keys: [['Fallout.ini', 'Display', 'iMaxAnisotropy']], ini: v => [v === 'Off' ? '1' : v.replace('x', '')] },
  { id: 'fov', card: 'Gameplay', label: 'Field of view', type: 'range', min: 60, max: 110, def: 75, unit: '°', keys: [['FalloutPrefs.ini', 'Display', 'fDefaultFOV']], ini: v => [String(v)] },
  { id: 'output', card: 'Audio', label: 'Output device', type: 'sel', pending: true, test: true, opts: ['System default', 'Speakers (Realtek)', 'Headphones (USB)', 'HDMI (Monitor)'], def: 'System default', keys: [['FalloutPrefs.ini', 'Audio', 'sOutputDevice']], ini: v => [v] },
  { id: 'vol', card: 'Audio', label: 'Master', type: 'range', min: 0, max: 100, def: 80, unit: ' %', keys: [['FalloutPrefs.ini', 'Audio', 'fAudioMasterVolume']], ini: v => [(v / 100).toFixed(2)] },
  { id: 'music', card: 'Audio', label: 'Music', type: 'range', min: 0, max: 100, def: 60, unit: ' %', keys: [['FalloutPrefs.ini', 'Audio', 'fMusicVolume']], ini: v => [(v / 100).toFixed(2)] },
  { id: 'sfx', card: 'Audio', label: 'Effects', type: 'range', min: 0, max: 100, def: 80, unit: ' %', keys: [['FalloutPrefs.ini', 'Audio', 'fSFXVolume']], ini: v => [(v / 100).toFixed(2)] },
  { id: 'voice', card: 'Audio', label: 'Voice', type: 'range', min: 0, max: 100, def: 80, unit: ' %', keys: [['FalloutPrefs.ini', 'Audio', 'fVoiceVolume']], ini: v => [(v / 100).toFixed(2)] },
  { id: 'radio', card: 'Audio', label: 'Radio', type: 'range', min: 0, max: 100, def: 70, unit: ' %', keys: [['FalloutPrefs.ini', 'Audio', 'fRadioVolume']], ini: v => [(v / 100).toFixed(2)] },
  { id: 'foot', card: 'Audio', label: 'Footsteps', type: 'range', min: 0, max: 100, def: 70, unit: ' %', keys: [['FalloutPrefs.ini', 'Audio', 'fFootstepVolume']], ini: v => [(v / 100).toFixed(2)] },
  { id: 'bgmute', card: 'Audio', label: 'Mute in the background', type: 'sw', pending: true, def: true, keys: [['FalloutPrefs.ini', 'Audio', 'bMuteInBackground']], ini: v => [v ? '1' : '0'] },
  { id: 'spk', card: 'Audio', label: 'Speaker setup', help: 'Detected from the output device: stereo headphones. Follows the device until you pick a layout', type: 'sel', opts: [GS_AUTO_SPK, 'Stereo', 'Headphones', '5.1', '7.1'], def: GS_AUTO_SPK, keys: [['FalloutPrefs.ini', 'Audio', 'sSpeakerSetup']], ini: v => [v === GS_AUTO_SPK ? 'auto' : v] },
  { id: 'dyn', card: 'Audio', label: 'Dynamic range', type: 'sel', pending: true, opts: ['Full', 'Night mode'], def: 'Full', keys: [['FalloutPrefs.ini', 'Audio', 'sDynamicRange']], ini: v => [v] },
  { id: 'subs', card: 'Audio', label: 'Subtitles', type: 'sw', def: true, keys: [['FalloutPrefs.ini', 'Interface', 'bGeneralSubtitles']], ini: v => [v ? '1' : '0'] },
  { id: 'subsize', card: 'Audio', label: 'Subtitle size', type: 'sel', opts: ['Small', 'Medium', 'Large'], def: 'Medium', keys: [['FalloutPrefs.ini', 'Interface', 'sSubtitleSize']], ini: v => [v] },
  { id: 'quest', card: 'Gameplay', label: 'Quest markers', help: 'Show the arrow to the next objective', type: 'sw', def: true, keys: [['FalloutPrefs.ini', 'General', 'bShowQuestMarkers']], ini: v => [v ? '1' : '0'] },
  { id: 'diff', card: 'Gameplay', label: 'Difficulty', type: 'sel', opts: ['Very easy', 'Easy', 'Normal', 'Hard', 'Very hard'], def: 'Normal', keys: [['FalloutPrefs.ini', 'General', 'iDifficulty']], ini: v => [String(['Very easy', 'Easy', 'Normal', 'Hard', 'Very hard'].indexOf(v))] },
  { id: 'sens', card: 'Controls', label: 'Mouse sensitivity', type: 'range', min: 1, max: 10, step: 0.1, def: 5, keys: [['FalloutPrefs.ini', 'Controls', 'fMouseHeadingSensitivity']], ini: v => [(v * 0.0007).toFixed(4)] },
  { id: 'accel', card: 'Controls', label: 'Mouse acceleration', type: 'sw', def: false, keys: [['FalloutPrefs.ini', 'Controls', 'bMouseAcceleration']], ini: v => [v ? '1' : '0'] },
  { id: 'vsame', card: 'Controls', label: 'Vertical = horizontal', help: 'Same speed up and down', type: 'sw', def: false, keys: [['FalloutPrefs.ini', 'Controls', 'bMouseVerticalMatch']], ini: v => [v ? '1' : '0'] },
  { id: 'invy', card: 'Controls', label: 'Invert mouse Y', type: 'sw', def: false, keys: [['FalloutPrefs.ini', 'Controls', 'bInvertYValues']], ini: v => [v ? '1' : '0'] }
];
const GS_CARDS = ['Display', 'Graphics', 'Gameplay', 'Audio', 'Controls'];
/* lines with no option: they live in the INI files only */
const GS_UNKNOWN = [
  ['Fallout.ini', 'General', 'uGridsToLoad', '5'], ['Fallout.ini', 'General', 'bPreemptivelyUnloadCells', '0'], ['Fallout.ini', 'Archive', 'bInvalidateOlderFiles', '1'],
  ['FalloutCustom.ini', 'General', 'bUseMyGamesDirectory', '1']
];
/* INI files that come with mods: [mod id, file, [[section, key, value]]] */
const GS_MODINIS = [
  ['nvtf', 'nvtf.ini', [['Main', 'bFastTravelFix', '1'], ['Main', 'bPlayerCombatTimerFix', '1']]],
  ['nvac', 'NVAC.ini', [['Main', 'bPatchShaders', '1']]],
  ['nsk', 'NMCSky.ini', [['Display', 'fShadowDistance', '3000'], ['Sky', 'bSoftClouds', '1']]]
];
/* game settings are one set for every profile; edits stay pending until Save changes */
const gsSaved = () => S.g.gs || (S.g.gs = { res: '1920 × 1080', cap: '60', up: 'Off', look: 'Original', vsync: true });
/* the Benchmarks page edits the benchmark's own custom set with these same controls; they hold at once, with no Save bar */
const gsBench = () => U.page === 'bench';
const bsCfg = p => p.benchSet || (p.benchSet = { custom: false, set: null });
const bsSet = p => { const c = bsCfg(p); return c.set || (c.set = clone(gsSaved())); };
let GS_SRC = null;
const gsG = () => GS_SRC || gsBench() ? bsSet(P()) : U.gsDraft || gsSaved();
const gsW = () => gsBench() ? bsSet(P()) : U.gsDraft || (U.gsDraft = clone(gsSaved()));
const gsDone = () => { if (gsBench()) return commit(); if (JSON.stringify(U.gsDraft) === JSON.stringify(gsSaved())) U.gsDraft = null; render(); };
/* what a benchmark ran with: the custom set, or the game settings; every option with its value, kept with the run */
const bsVals = s => Object.fromEntries(GS_FIELDS.map(f => [f.id, s[f.id] === undefined ? f.def : s[f.id]]));
const bsRun = p => { const c = bsCfg(p), v = bsVals(c.custom ? bsSet(p) : gsSaved()); return { custom: c.custom, vals: v }; };
const bsDesc = r => `${r.custom ? 'Custom' : 'Same as the game settings'} · ${r.vals.res} · ${r.vals.win} · frame cap ${r.vals.cap} · shadows ${r.vals.shadow}`;
const bsDiff = (a, b) => GS_FIELDS.filter(f => a.vals[f.id] !== b.vals[f.id]).map(f => `${f.label} ${gsShow(f, a.vals[f.id])} to ${gsShow(f, b.vals[f.id])}`);
const bsChanges = runs => runs.map((r, i) => { const a = runs[i - 1] && runs[i - 1].set, b = r.set; if (!a || !b) return null; const d = bsDiff(a, b); if (!d.length && a.custom !== b.custom) d.push(b.custom ? 'Custom settings' : 'Same as the game settings'); return d.length ? 'Different settings: ' + d.join(', ') : null; });
const gsVal = (p, f) => gsG()[f.id] === undefined ? f.def : (f.type === 'range' ? +gsG()[f.id] : gsG()[f.id]);
const gsRaw = (p, f) => (gsG().ini || {})[f.id];
const gsFile = (p, file) => { /* the lines of one file: set in Options, edited in the INI, or with no option */
  const L = [];
  GS_FIELDS.forEach(f => f.keys.forEach((k, i) => { if (k[0] === file) L.push({ sec: k[1], key: k[2], f, val: gsRaw(p, f) ? gsRaw(p, f)[i] : f.ini(gsVal(p, f))[i], own: gsRaw(p, f) ? 'ini' : 'ui' }); }));
  GS_UNKNOWN.forEach(u => { if (u[0] === file) L.push({ sec: u[1], key: u[2], val: (gsG().raw || {})[file + '|' + u[1] + '|' + u[2]] ?? u[3], own: 'raw', id: file + '|' + u[1] + '|' + u[2] }); });
  return L;
};
const gsModFiles = p => GS_MODINIS.filter(m => p.mods.some(x => x.id === m[0] && x.on));
const gsCtl = (p, f, off) => {
  const v = gsVal(p, f), dis = off ? ' disabled' : '';
  if (f.id === 'cap') { const custom = !f.opts.includes(String(v)) || U.capEdit; return `<select class="inp" data-in="gfx" data-id="cap" data-val="${custom ? 'Custom…' : esc(v)}" data-k="gfx:cap" aria-label="${f.label}"${dis}>${[...f.opts, 'Custom…'].map(o => `<option>${o}</option>`).join('')}</select>${custom ? `<input type="number" class="inp" style="width:84px" min="20" max="500" step="1" value="${esc(U.capEdit ? (U.capDraft ?? v) : v)}" data-val="${esc(U.capEdit ? (U.capDraft ?? v) : v)}" data-in="gsCap" data-k="gsCap" aria-label="Frame rate limit in fps"${dis}><span class="${U.capErr ? 'errc' : 'muted'}">${U.capErr || 'fps'}</span>` : ''}`; }
  if (f.type === 'select') return `<select class="inp" data-in="gfx" data-id="${f.id}" data-val="${esc(v)}" data-k="gfx:${f.id}" aria-label="${f.label}"${dis || (f.locked ? ' disabled' : '')}>${(f.id === 'res' ? gsSizes() : f.opts).map(o => `<option>${o}</option>`).join('')}</select>`;
  if (f.type === 'seg') { const s = seg(f.opts.map(o => [o, o]), v, 'gfxSeg', f.label); return (f.opts.reduce((a, o) => a.split(`data-arg="${o}"`).join(`data-arg="${f.id}:${o}"`).split(`data-k="gfxSeg:${o}"`).join(`data-k="gfxSeg:${f.id}:${o}"`), s)).replace(/<button/g, off ? '<button disabled' : '<button').replace(/<button(?![^>]*disabled)([^>]*data-arg="[^"]*:(?:[^"]*))"/g, (m, rest) => (f.lockOpts || []).some(o => rest.endsWith(`${f.id}:${o}`)) ? `<button disabled${rest}"` : m); }
  if (f.type === 'sw') return `<span class="swt">${v ? 'On' : 'Off'}</span>` + sw(v, f.id === 'vsync' ? 'gfxVsync' : 'gfxTog', f.id === 'vsync' ? '' : f.id, f.label, off);
  return `<input type="range" class="rng" min="${f.min}" max="${f.max}" step="${f.step || 1}" value="${v}" data-val="${v}" data-in="gfx" data-id="${f.id}" data-k="gfx:${f.id}" aria-label="${f.label}"${dis}><span class="rv">${f.names ? f.names[v] : v + (f.unit || '')}</span>`;
};
PAGES.game = () => {
  const p = P(), tab = U.gtab || 'ui', own = GS_FIELDS.filter(f => gsRaw(p, f)).length;
  const head = hdr('sliders', 'Game settings', `${GS_FIELDS.length} options${own ? ` · ${own} edited in INI` : ''}`);
  const tabs = `<div class="bar" role="tablist" aria-label="Game settings views"><div class="segc">${[['ui', 'Options'], ['ini', 'INI files']].map(([v, t]) => `<button type="button" role="tab" aria-selected="${tab === v}" data-act="gsTab" data-arg="${v}" data-k="gstab:${v}">${t}</button>`).join('')}</div></div>`;
  return pageWrap('game-' + tab, head + tabs + (tab === 'ui' ? gsUi(p) : gsIni(p)));
};
const gsRawText = (f, raw) => f.id === 'res' ? raw.join(' × ') : raw.join(' / ');
const gsShow = (f, v) => f.type === 'sw' ? (v ? 'on' : 'off') : String(v);
/* match the mouse feel of another shooter: degrees per count from the other game, against this game's own */
const GS_GAMES = [['cs2', 'CS2', 0.022], ['valorant', 'Valorant', 0.07], ['apex', 'Apex Legends', 0.022], ['ow2', 'Overwatch 2', 0.0066]];
const GS_NV_YAW = v => 0.0275 * (v * 0.0007) / 0.0035;
const gsSens = () => U.sens || (U.sens = { game: 'cs2', sens: '1', dpi: '800', applied: null });
const gsMatch = () => { const s = gsSens(), g = GS_GAMES.find(x => x[0] === s.game), sens = +s.sens, dpi = +s.dpi; if (!(sens > 0) || !(dpi > 0)) return null; const deg = g[2] * sens, cm = 360 / (deg * dpi) * 2.54, want = deg / GS_NV_YAW(1), val = Math.min(10, Math.max(1, Math.round(want * 10) / 10)); return { cm, val, clamped: want < 1 || want > 10 }; };
function gsMatchRow(p) {
  const s = gsSens(), m = gsMatch(), o = !!(U.gopen || {}).match, sf = GS_FIELDS.find(f => f.id === 'sens'), hand = !!gsRaw(p, sf);
  const det = `<div class="mdet"><div style="display:flex;flex-direction:column;gap:10px"><div>${seg(GS_GAMES.map(g => [g[0], g[1]]), s.game, 'gsSensGame', 'Game')}</div><div style="display:flex;gap:10px;align-items:center;flex-wrap:wrap"><label class="muted" for="gsSensIn">Sensitivity</label><input id="gsSensIn" type="number" class="inp" min="0.01" step="0.01" style="width:90px" value="${esc(s.sens)}" data-val="${esc(s.sens)}" data-in="gsSensIn" data-id="sens" data-k="gsSensIn"><label class="muted" for="gsDpiIn">Mouse DPI</label><input id="gsDpiIn" type="number" class="inp" min="50" step="50" style="width:90px" value="${esc(s.dpi)}" data-val="${esc(s.dpi)}" data-in="gsSensIn" data-id="dpi" data-k="gsDpiIn"></div><div class="nm">${m ? `≈ ${m.cm.toFixed(1)} cm per 360°` : 'Enter a sensitivity and a DPI'}</div>${m && m.clamped ? '<div class="sub">The slider is as close as it goes</div>' : ''}${hand ? '<div class="sub">Mouse sensitivity is edited in the INI</div>' : ''}${s.applied ? `<div class="sub">Mouse sensitivity set to ${s.applied}</div><div class="sub">Mouse acceleration turned off</div><div class="sub">Vertical sensitivity matched to horizontal</div>` : ''}</div><div class="acts">${btn('Use this', { k: 'primary', cls: 'sm', act: 'gsSensUse', arg: '', dis: !m || hand })}</div></div>`;
  return `<div class="mrow ${o ? 'open' : ''}"><div class="r click" role="button" tabindex="0" aria-expanded="${o}" data-act="gsOpen" data-arg="match"><button type="button" class="nm" style="text-align:left" data-act="gsOpen" data-arg="match" data-k="gsrow:match" aria-expanded="${o}">Match sensitivity from</button><span class="sub">Same mouse feel as your shooter</span><span class="end"><button type="button" class="chev ${o ? 'on' : ''}" data-act="gsOpen" data-arg="match" aria-label="Details for match sensitivity" tabindex="-1">${ic('chev', 16)}</button></span></div>${o ? det : ''}</div>`;
}
function gsUi(p) {
  const O = U.gopen || (U.gopen = {});
  const rowOf = f => {
    const raw = gsRaw(p, f), o = !!O[f.id];
    const det = `<div class="mdet"><div class="nm">Edit in the INI file instead</div><div class="acts">${sw(!!raw, 'gsHand', f.id, `${f.label}: edit in the INI file instead`)}</div></div>`;
    const ctl = f.id === 'res' && !raw && gsVal(p, { id: 'win', def: 'Fullscreen' }) === 'Borderless' ? '<span class="muted">Uses the display’s resolution</span>' : raw ? `<span class="mono muted">${esc(gsRawText(f, raw))}</span>${btn('Open in INI', { k: 'ghost', cls: 'sm', act: 'gsLine', arg: f.id })}` : gsCtl(p, f, false);
    return `<div class="mrow ${o ? 'open' : ''}"><div class="r click" role="button" tabindex="0" aria-expanded="${o}" data-act="gsOpen" data-arg="${f.id}"><button type="button" class="nm" style="text-align:left" data-act="gsOpen" data-arg="${f.id}" data-k="gsrow:${f.id}" aria-expanded="${o}">${f.label}</button>${f.help ? `<span class="sub">${f.help}</span>` : ''}<span class="end"><span data-act="noop" data-arg="" style="display:flex;gap:10px;align-items:center">${ctl}</span>${raw ? tag('Edited in INI', 'warn') : ''}<button type="button" class="chev ${o ? 'on' : ''}" data-act="gsOpen" data-arg="${f.id}" aria-label="Details for ${esc(f.label)}" tabindex="-1">${ic('chev', 16)}</button></span></div>${o ? det : ''}</div>`;
  };
  return GS_CARDS.map(c => `<div class="sec">${sech(c)}<div class="rows">${GS_FIELDS.filter(f => f.card === c).map(rowOf).join('')}${c === 'Controls' ? gsMatchRow(p) : ''}</div></div>`).join('');
}
/* Advanced → INI files: the files on the left (the mods' own under "From mods"), the lines of the open file on the right grouped by
   [Section]; a line an option controls is one muted row with a link to the option, the others are key = value rows with an edit */
let GS_INI_NAV = '';
function gsIni(p) {
  const mods = gsModFiles(p), modNames = mods.map(m => m[1]), files = [...GS_FILES, ...modNames], file = files.includes(U.iniFile) ? U.iniFile : files[0], mod = GS_MODINIS.find(m => m[1] === file);
  const q = (U.iniQ || '').trim().toLowerCase(), hit = l => !q || `${l.sec} ${l.key} ${l.val}`.toLowerCase().includes(q);
  const all = mod ? mod[2].map(([sec, key, val]) => ({ sec, key, val, own: 'mod', f: GS_FIELDS.find(x => x.keys.some(y => y[1] === sec && y[2] === key)) })) : gsFile(p, file);
  const lines = all.filter(hit);
  const fileBtn = n => `<button type="button" class="${n === file ? 'on' : ''}" data-act="iniFile" data-arg="${esc(n)}" data-k="inif:${esc(n)}" aria-current="${n === file}"><span class="mono">${esc(n)}</span></button>`;
  const list = `<div class="inil" role="group" aria-label="INI files"><div class="gsub">INI files</div>${GS_FILES.map(fileBtn).join('')}<div class="gsub">From mods</div>${modNames.length ? modNames.map(fileBtn).join('') : '<div class="muted inie">No enabled mod adds an INI file.</div>'}</div>`;
  const link = l => `<button type="button" class="btn ghost icon" data-act="gsGo" data-arg="${l.f.id}" data-k="inigo:${l.f.id}:${esc(l.key)}" title="Set in Options \u2192 ${l.f.card}" aria-label="${esc(l.key)}: set in Options \u2192 ${l.f.card}">${ic('link', 16)}</button>`;
  const row = l => {
    if (l.own === 'ui') return `<div class="grow dim"><span class="gl mono">${esc(l.key)}</span><span class="gc"><span class="mono muted">${esc(l.val)}</span>${link(l)}</span></div>`;
    if (l.own === 'mod') return `<div class="grow dim"><span class="gl mono">${esc(l.key)}</span><span class="gc"><span class="mono muted">${esc(l.val)}</span>${l.f ? `${tag(`Overridden by ${l.f.label}`, 'warn')}${link(l)}` : ''}</span></div>`;
    const id = l.own === 'ini' ? l.f.id + '|' + l.key : l.id, hl = l.own === 'ini' && U.hl === l.f.id;
    return `<div class="grow ${hl ? 'hl' : ''}"><label class="gl mono" for="ini-${esc(id)}">${esc(l.key)}</label><span class="gc"><input id="ini-${esc(id)}" class="inp mono" value="${esc(l.val)}" data-val="${esc(l.val)}" data-in="gsRaw" data-id="${esc(id)}" data-k="gsraw:${esc(id)}" autocomplete="off" spellcheck="false">${l.own === 'ini' ? tag('Edited here', 'warn') : ''}</span></div>`;
  };
  const secs = [...new Set(lines.map(l => l.sec))];
  const body = secs.length ? secs.map(sec => `<div class="gh2 ini mono">[${esc(sec)}]</div>${lines.filter(l => l.sec === sec).map(row).join('')}`).join('') : `<div class="muted inie">${q ? `No line in ${esc(file)} matches \u201c${esc(U.iniQ.trim())}\u201d.` : 'This file has no lines.'}</div>`;
  const top = `<div class="inih">${srch('Search lines', 'Search ' + file, U.iniQ || '', 'iniQ', 'iniq')}${mod ? '<span class="muted">Read only: the mod owns this file</span>' : ''}</div>`;
  GS_INI_NAV = list;
  return `<div class="inip">${top}${body}</div>`;
}
/* the pane of one category: its rows under small sub-headers where the category has more than one kind of option */
const GS_GROUPS = { Audio: [['Output', ['output', 'spk', 'dyn']], ['Volume', ['vol', 'music', 'sfx', 'voice', 'radio', 'foot', 'bgmute']], ['Speech', ['subs', 'subsize']]], Controls: [['Mouse', ['sens', 'accel', 'vsame', 'invy']]] };
/* the mouse feel of another shooter, as one grid row: its game, its sensitivity and the mouse's dpi, and what it comes to here */
function gsMatchV2(p) {
  const s = gsSens(), m = gsMatch(), hand = !!gsRaw(p, GS_FIELDS.find(f => f.id === 'sens'));
  const inp = (id, label, w) => `<input type="number" class="inp" style="width:${w}px;height:32px" min="0.01" step="0.01" value="${esc(s[id])}" data-val="${esc(s[id])}" data-in="gsSensIn" data-id="${id}" data-k="gsm:${id}" aria-label="${label}">`;
  const out = m ? `<span class="muted" style="white-space:nowrap">${m.cm.toFixed(1)} cm per turn \u2192 ${m.val.toFixed(1)}${m.clamped ? ' (nearest the slider allows)' : ''}</span>` : '<span class="muted">Enter both numbers</span>';
  return `<div class="grow"><span class="gl" title="Same mouse feel as your shooter">Match sensitivity from</span><span class="gc" style="flex-wrap:wrap">${hsel('gs:matchgame', GS_GAMES.map(g => g[1]), GS_GAMES.find(g => g[0] === s.game)[1], x => { gsSens().game = GS_GAMES.find(g => g[1] === x)[0]; gsSens().applied = null; render(); }, 'Game')}${inp('sens', 'Its sensitivity', 76)}<span class="muted">sens.</span>${inp('dpi', 'Mouse dpi', 76)}<span class="muted">dpi</span></span></div>`
    + `<div class="grow"><span class="gl muted">Result</span><span class="gc">${out}${btn(s.applied ? `Using ${s.applied}` : 'Use this', { k: 'ghost', cls: 'sm', act: 'gsSensUse', arg: '', dis: !m || hand || !!s.applied })}</span></div>`;
}
function gsPane(p, cat, row) {
  const fs = GS_FIELDS.filter(f => f.card === cat), groups = GS_GROUPS[cat];
  /* one heading level: a section's groups follow each other with a little space, never a second heading */
  if (cat === 'Controls') return `${fs.map(row).join('')}<div class="gsgap" aria-hidden="true"></div>${gsMatchV2(p)}`;
  if (!groups || groups.length < 2) return fs.map(row).join('');
  return groups.map(([h, ids], i) => `${i ? '<div class="gsgap" aria-hidden="true"></div>' : ''}${ids.map(id => fs.find(f => f.id === id)).filter(Boolean).map(row).join('')}`).join('');
}
function gameHooks(A, IN) {
IN.iniQ = v => { U.iniQ = v; U.focus = 'iniq'; render(); };
IN.gsSensIn = (v, el) => { const s = gsSens(); s[el.dataset.id] = v; s.applied = null; render(); };
Object.assign(A, {
  gsSensGame: a => { const s = gsSens(); s.game = a; s.applied = null; render(); },
  gsSensUse: () => { const p = P(), m = gsMatch(); if (!m || gsRaw(p, GS_FIELDS.find(f => f.id === 'sens'))) return; const g = gsW(); g.sens = String(m.val); g.accel = false; g.vsame = true; gsSens().applied = m.val.toFixed(1); gsDone(); },
  benchSet: a => { const c = bsCfg(P()); c.custom = a === 'custom'; if (c.custom) bsSet(P()); else U.benchEdit = false; commit(); },
  benchEdit: () => { U.benchEdit = !U.benchEdit; render(); },
  gsTab: a => { U.gtab = a; U.hl = null; U.scrollTop = true; render(); },
  gsOpen: a => { const O = U.gopen || (U.gopen = {}); O[a] = !O[a]; U.focus = 'gsrow:' + a; render(); },
  gfxTog: a => { const v = !gsVal(P(), GS_FIELDS.find(f => f.id === a)); gsW()[a] = v; gsDone(); },
  gsSave: () => { S.g.gs = U.gsDraft; U.gsDraft = null; commit(); },
  gsDiscard: () => { U.gsDraft = null; U.capEdit = false; U.capErr = ''; render(); },
  gsGo: a => { const f = GS_FIELDS.find(x => x.id === a); U.gtab = 'ui'; U.hl = null; (U.gopen || (U.gopen = {}))[a] = true; U.gcat = f ? f.card : 'Display'; nav('game'); if (f) setTimeout(() => gsJump(f.card), 0); },
  gsLine: a => { const f = GS_FIELDS.find(x => x.id === a); U.gtab = 'ini'; U.iniFile = f.keys[0][0]; U.hl = a; U.focus = 'gsraw:' + a + '|' + f.keys[0][2]; nav('game'); },
  gsHand: a => {
    const p = P(), f = GS_FIELDS.find(x => x.id === a);
    if (!gsRaw(p, f)) { const g = gsW(); g.ini = { ...(g.ini || {}), [a]: f.ini(gsVal(p, f)) }; U.focus = 'gsrow:' + a; return gsDone(); }
    const kind = { range: 'slider', sw: 'switch', select: 'list', seg: 'buttons' }[f.type]; openDlg({ t: 'confirm', title: `Go back to the ${kind}?`, text: `Your INI value (${esc(gsRawText(f, gsRaw(p, f)))}) will be replaced by ${esc(gsShow(f, gsVal(p, f)))}.`, ok: `Use ${kind}`, cancel: 'Keep INI value', act: 'gsHandOff', arg: a });
  },
  gsHandOff: a => { const p = P(), f = GS_FIELDS.find(x => x.id === a); U.dlg = null; const g = gsW(), ini = { ...(g.ini || {}) }; delete ini[a]; g.ini = ini; U.focus = 'gsrow:' + a; gsDone(); },
  iniFile: a => { U.iniFile = a; U.hl = null; U.iniQ = ''; render(); }
});
IN.gsCap = v => { const n = +v; U.capDraft = v; if (!v.trim() || !Number.isInteger(n) || n < 20 || n > 500) { U.capErr = 'Use 20 to 500'; return render(); } U.capErr = ''; U.capEdit = false; gsW().cap = String(n); gsDone(); };
IN.gsRaw = (v, el) => {
  const p = P(), id = el.dataset.id;
  if (id.includes('|') && GS_FIELDS.some(f => id.startsWith(f.id + '|'))) { const [fid, key] = id.split('|'), f = GS_FIELDS.find(x => x.id === fid), i = f.keys.findIndex(k => k[2] === key); const g = gsW(), cur = [...g.ini[fid]]; cur[i] = v; g.ini = { ...g.ini, [fid]: cur }; }
  else { const g = gsW(); g.raw = { ...(g.raw || {}), [id]: v }; }
  gsDone();
};
}

/* the sub-nav of Game settings: jump to a section, and follow the scroll */
let gsLock = 0;
/* a jump puts the section's heading level with its own sub-nav item */
function gsJump(c) {
  gsLock = Date.now(); U.gcat = c; const e = document.getElementById('gs-' + c); if (!e) return;
  const ms = e.closest('.mscroll'), nb = document.querySelector(`.gnav button[data-arg="${c}"]`), gn = document.querySelector('.gnav');
  if (!ms || !nb || !gn) { if (ms) ms.scrollTop += e.getBoundingClientRect().top - ms.getBoundingClientRect().top; else e.scrollIntoView({ block: 'start' }); return; }
  /* the sub-nav is sticky, so measure again after the first move: it settles in two steps */
  for (let i = 0; i < 3; i++) { const d = e.getBoundingClientRect().top - nb.getBoundingClientRect().top; if (Math.abs(d) < 1) break; ms.scrollTop += d; }
}
document.addEventListener('scroll', ev => {
  const t = ev.target; if (!t || !t.querySelector || !document.querySelector('.gsec') || Date.now() - gsLock < 600) return;
  /* a section is current once its heading reaches the line of its own sub-nav item */
  const secs = [...document.querySelectorAll('.gsec')], gn = document.querySelector('.gnav'), g0 = gn ? gn.getBoundingClientRect().top : t.getBoundingClientRect().top + 24;
  let cur = secs[0];
  secs.forEach(s => { const nb = document.querySelector(`.gnav button[data-arg="${s.dataset.cat}"]`), line = nb ? nb.getBoundingClientRect().top : g0; if (s.getBoundingClientRect().top <= line + 8) cur = s; });
  if (t.scrollHeight - t.scrollTop - t.clientHeight < 4) cur = secs[secs.length - 1];
  const c = cur.dataset.cat; if (U.gcat !== c) { U.gcat = c; document.querySelectorAll('.gnav button').forEach(b => b.classList.toggle('on', b.dataset.arg === c)); }
}, true);
