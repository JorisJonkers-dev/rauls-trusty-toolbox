/* SPDX-License-Identifier: GPL-3.0-only */
/* ===== Game settings: the game's INI files as controls, or as text; a field is edited one way only ===== */
const GS_FILES = ['Fallout.ini', 'FalloutPrefs.ini', 'FalloutCustom.ini'];
const GS_SIZES = ['1280 × 720', '1920 × 1080', '2560 × 1440', '3840 × 2160'];
/* one field = one control and the INI keys it writes: [file, section, key] with the text each value becomes */
const GS_FIELDS = [
  { id: 'res', card: 'Display', label: 'Resolution', type: 'select', opts: GS_SIZES, def: '1920 × 1080', keys: [['Fallout.ini', 'Display', 'iSize W'], ['Fallout.ini', 'Display', 'iSize H']], ini: v => { const [w, h] = String(v).split(' × '); return [w, h]; } },
  { id: 'win', card: 'Display', label: 'Window mode', type: 'seg', opts: ['Fullscreen', 'Windowed'], def: 'Fullscreen', keys: [['FalloutPrefs.ini', 'Display', 'bFull Screen']], ini: v => [v === 'Fullscreen' ? '1' : '0'] },
  { id: 'cap', card: 'Display', label: 'Frame rate limit', type: 'select', opts: ['60', '90', '120', '144', 'Off'], def: '60', keys: [['FalloutPrefs.ini', 'Display', 'iFPSClamp']], ini: v => [v === 'Off' ? '0' : v] },
  { id: 'vsync', card: 'Display', label: 'V-sync', type: 'sw', def: true, keys: [['FalloutPrefs.ini', 'Display', 'iPresentInterval']], ini: v => [v ? '1' : '0'] },
  { id: 'up', card: 'Graphics', label: 'Upscaling', help: 'Renders smaller and sharpens. More frames.', type: 'seg', opts: ['Off', 'FSR'], def: 'Off', keys: [['FalloutCustom.ini', 'Display', 'bEnableUpscaler']], ini: v => [v === 'FSR' ? '1' : '0'] },
  { id: 'look', card: 'Graphics', label: 'Look', help: 'Original keeps the game’s own light.', type: 'seg', opts: ['Original', 'Modern'], def: 'Original', keys: [['FalloutCustom.ini', 'Display', 'sLookPreset']], ini: v => [v] },
  { id: 'shadow', card: 'Graphics', label: 'Shadow distance', type: 'range', min: 1, max: 5, def: 3, names: ['', 'Near', 'Short', 'Normal', 'Far', 'Very far'], keys: [['Fallout.ini', 'Display', 'fShadowDistance']], ini: v => [String(v * 1500)] },
  { id: 'aniso', card: 'Graphics', label: 'Texture filtering', help: 'Sharper textures at an angle.', type: 'seg', opts: ['Off', '4x', '8x', '16x'], def: '8x', keys: [['Fallout.ini', 'Display', 'iMaxAnisotropy']], ini: v => [v === 'Off' ? '1' : v.replace('x', '')] },
  { id: 'fov', card: 'Gameplay', label: 'Field of view', type: 'range', min: 60, max: 110, def: 75, unit: '°', keys: [['FalloutPrefs.ini', 'Display', 'fDefaultFOV']], ini: v => [String(v)] },
  { id: 'subs', card: 'Gameplay', label: 'Subtitles', type: 'sw', def: true, keys: [['FalloutPrefs.ini', 'Interface', 'bGeneralSubtitles']], ini: v => [v ? '1' : '0'] },
  { id: 'vol', card: 'Audio', label: 'Master volume', type: 'range', min: 0, max: 100, def: 80, unit: ' %', keys: [['FalloutPrefs.ini', 'Audio', 'fAudioMasterVolume']], ini: v => [(v / 100).toFixed(2)] },
  { id: 'music', card: 'Audio', label: 'Music', type: 'sw', def: true, keys: [['FalloutPrefs.ini', 'Audio', 'bMusicEnabled']], ini: v => [v ? '1' : '0'] },
  { id: 'sens', card: 'Controls', label: 'Mouse sensitivity', type: 'range', min: 1, max: 10, def: 5, keys: [['FalloutPrefs.ini', 'Controls', 'fMouseHeadingXScale']], ini: v => [(v * 0.0025).toFixed(4)] },
  { id: 'invy', card: 'Controls', label: 'Invert mouse Y', type: 'sw', def: false, keys: [['FalloutPrefs.ini', 'Controls', 'bInvertYValues']], ini: v => [v ? '1' : '0'] }
];
const GS_CARDS = ['Display', 'Graphics', 'Gameplay', 'Audio', 'Controls'];
/* keys the Toolbox does not map yet: they live in the INI view only */
const GS_UNKNOWN = [
  ['Fallout.ini', 'General', 'uGridsToLoad', '5'], ['Fallout.ini', 'General', 'bPreemptivelyUnloadCells', '0'], ['Fallout.ini', 'Archive', 'bInvalidateOlderFiles', '1'],
  ['FalloutPrefs.ini', 'General', 'bShowQuestMarkers', '1'], ['FalloutPrefs.ini', 'General', 'iDifficulty', '2'],
  ['FalloutCustom.ini', 'General', 'bUseMyGamesDirectory', '1']
];
/* INI files that come with mods: [mod id, file, [[section, key, value]]] */
const GS_MODINIS = [
  ['nvtf', 'nvtf.ini', [['Main', 'bFastTravelFix', '1'], ['Main', 'bPlayerCombatTimerFix', '1']]],
  ['nvac', 'NVAC.ini', [['Main', 'bPatchShaders', '1']]],
  ['nsk', 'NMCSky.ini', [['Display', 'fShadowDistance', '3000'], ['Sky', 'bSoftClouds', '1']]]
];
const gsVal = (p, f) => p.gfx[f.id] === undefined ? f.def : (f.type === 'range' ? +p.gfx[f.id] : p.gfx[f.id]);
const gsRaw = (p, f) => (p.gfx.ini || {})[f.id];
const gsFile = (p, file) => { /* the lines of one file: managed, edited in the INI, or not mapped */
  const L = [];
  GS_FIELDS.forEach(f => f.keys.forEach((k, i) => { if (k[0] === file) L.push({ sec: k[1], key: k[2], f, val: gsRaw(p, f) ? gsRaw(p, f)[i] : f.ini(gsVal(p, f))[i], own: gsRaw(p, f) ? 'ini' : 'ui' }); }));
  GS_UNKNOWN.forEach(u => { if (u[0] === file) L.push({ sec: u[1], key: u[2], val: (p.gfx.raw || {})[file + '|' + u[1] + '|' + u[2]] ?? u[3], own: 'raw', id: file + '|' + u[1] + '|' + u[2] }); });
  return L;
};
const gsModFiles = p => GS_MODINIS.filter(m => p.mods.some(x => x.id === m[0] && x.on));
const gsCtl = (p, f, off) => {
  const v = gsVal(p, f), dis = off ? ' disabled' : '';
  if (f.type === 'select') return `<select class="inp" data-in="gfx" data-id="${f.id}" data-val="${esc(v)}" data-k="gfx:${f.id}" aria-label="${f.label}"${dis}>${f.opts.map(o => `<option>${o}</option>`).join('')}</select>`;
  if (f.type === 'seg') { const s = seg(f.opts.map(o => [o, o]), v, 'gfxSeg', f.label); return (f.opts.reduce((a, o) => a.split(`data-arg="${o}"`).join(`data-arg="${f.id}:${o}"`).split(`data-k="gfxSeg:${o}"`).join(`data-k="gfxSeg:${f.id}:${o}"`), s)).replace(/<button/g, off ? '<button disabled' : '<button'); }
  if (f.type === 'sw') return sw(v, f.id === 'vsync' ? 'gfxVsync' : 'gfxTog', f.id === 'vsync' ? '' : f.id, f.label, off);
  return `<input type="range" class="rng" min="${f.min}" max="${f.max}" step="1" value="${v}" data-val="${v}" data-in="gfx" data-id="${f.id}" data-k="gfx:${f.id}" aria-label="${f.label}"${dis}><span class="muted" style="min-width:64px;text-align:right">${f.names ? f.names[v] : v + (f.unit || '')}</span>`;
};
const gsSource = f => `<div class="sub mono">${f.keys.map(k => `${k[0]} › [${k[1]}] ${k[2]}`).join(' · ')}</div>`;
PAGES.game = () => {
  const p = P(), tab = U.gtab || 'ui', own = GS_FIELDS.filter(f => gsRaw(p, f)).length;
  const head = hdr('sliders', 'Game settings', `${GS_FIELDS.length - own} in the Toolbox${own ? ` · ${own} in the INI files` : ''}`, pillP());
  const tabs = `<div class="bar" role="tablist" aria-label="Game settings views"><div class="segc">${[['ui', 'Settings'], ['ini', 'INI files']].map(([v, t]) => `<button type="button" role="tab" aria-selected="${tab === v}" data-act="gsTab" data-arg="${v}" data-k="gstab:${v}">${t}</button>`).join('')}</div></div>`;
  return pageWrap('game-' + tab, head + tabs + (tab === 'ui' ? gsUi(p) : gsIni(p)));
};
function gsUi(p) {
  const rowOf = f => {
    const raw = gsRaw(p, f), off = !!raw;
    const note = off ? `<div class="sub mono">${f.keys.map((k, i) => `${k[2]}=${esc(raw[i])}`).join(' · ')}</div>` : '';
    const end = off ? `${gsCtl(p, f, true)}${tag('Edited in INI', 'info', 'lock')}${btn('Let the Toolbox manage it', { k: 'ghost', cls: 'sm', act: 'gsManage', arg: f.id })}` : `${gsCtl(p, f, false)}${btn('Edit in INI…', { k: 'ghost', cls: 'sm', act: 'gsEdit', arg: f.id })}`;
    return `<div class="r${off ? '' : swRow(gsCtl(p, f, false))}" style="min-height:60px;flex-wrap:wrap" data-k="gsrow:${f.id}"><div style="flex:1;min-width:200px"><div class="nm" ${off ? 'style="color:var(--muted)"' : ''}>${f.label}</div>${f.help ? `<div class="sub">${f.help}</div>` : ''}${gsSource(f)}${note}</div><span class="end">${end}</span></div>`;
  };
  const cards = GS_CARDS.map(c => `<div class="sec">${sech(c)}<div class="rows">${GS_FIELDS.filter(f => f.card === c).map(rowOf).join('')}</div></div>`).join('');
  const mods = gsModFiles(p);
  const modsH = `<div class="sec">${sech('From mods', String(mods.length))}<div class="rows">${mods.length ? mods.map(m => m[2].map(([s, k, v]) => {
    const f = GS_FIELDS.find(x => x.keys.some(y => y[1] === s && y[2] === k)), won = !f;
    return `<div class="r" style="min-height:60px"><div style="flex:1"><div class="nm">${esc(CAT[m[0]].name)}</div><div class="sub mono">${m[1]} › [${s}] ${k}=${v}</div></div><span class="end">${won ? tag('This value is used', 'ok') : `${tag(`Overridden by ${f.label}`, 'warn')}${btn('Show', { k: 'ghost', cls: 'sm', act: 'gsGo', arg: f.id })}`}</span></div>`;
  }).join('')).join('') : '<div class="empty">No mod in this profile brings an INI file.</div>'}</div></div>`;
  return cards + modsH;
}
function gsIni(p) {
  const files = [...GS_FILES, ...gsModFiles(p).map(m => m[1])], file = files.includes(U.iniFile) ? U.iniFile : files[0], mod = GS_MODINIS.find(m => m[1] === file);
  const bar = `<div class="bar">${seg(files.map(f => [f, f]), file, 'iniFile', 'INI file')}</div>`;
  let body;
  if (mod) body = mod[2].map(([s, k, v]) => `<div class="r"><span class="mono nm">${k}=${v}</span><span class="sub mono">[${s}]</span><span class="end">${tag(`From ${esc(CAT[mod[0]].name)}`)}</span></div>`).join('');
  else {
    const lines = gsFile(p, file), secs = [...new Set(lines.map(l => l.sec))];
    body = secs.map(s => `<div class="sech" style="min-height:36px"><span class="mono muted">[${s}]</span></div>` + lines.filter(l => l.sec === s).map(l => {
      if (l.own === 'ui') return `<div class="r" style="min-height:48px;opacity:.8"><span class="mono nm" style="color:var(--muted)">${l.key}=${esc(l.val)}</span><span class="end">${tag('Managed in Game settings', '', 'lock')}${btn('Show the control', { k: 'ghost', cls: 'sm', act: 'gsGo', arg: l.f.id })}</span></div>`;
      const id = l.own === 'ini' ? l.f.id + '|' + l.key : l.id;
      return `<div class="r" style="min-height:48px"><span class="mono nm">${l.key}=</span><input class="inp mono" style="width:260px" value="${esc(l.val)}" data-val="${esc(l.val)}" data-in="gsRaw" data-id="${esc(id)}" data-k="gsraw:${esc(id)}" aria-label="${esc(l.key)}" autocomplete="off" spellcheck="false"><span class="end">${l.own === 'ini' ? tag('Edited here', 'info') : tag('Not mapped yet')}</span></div>`;
    }).join('')).join('');
  }
  return bar + `<div class="sec">${sech(file, mod ? 'From a mod · read only' : 'Edit the lines. A line the Toolbox manages is locked.')}<div class="rows">${body}</div></div>`;
}
function gameHooks(A, IN) {
Object.assign(A, {
  gsTab: a => { U.gtab = a; U.scrollTop = true; render(); },
  gfxTog: a => { P().gfx[a] = !gsVal(P(), GS_FIELDS.find(f => f.id === a)); recordVersion(P()); commit(); },
  gsGo: a => { U.gtab = 'ui'; U.focus = 'gsrow:' + a; nav('game'); },
  gsEdit: a => { const f = GS_FIELDS.find(x => x.id === a); confirmDlg(`Edit ${f.label} in the INI?`, `The control locks and the lines move to the INI view, where you edit them as text. The Toolbox stops managing ${f.label.toLowerCase()} until you hand it back.`, 'Edit in INI', 'gsEditOk', a); },
  gsEditOk: a => { const p = P(), f = GS_FIELDS.find(x => x.id === a); U.dlg = null; p.gfx.ini = { ...(p.gfx.ini || {}), [a]: f.ini(gsVal(p, f)) }; recordVersion(p); U.focus = 'gsrow:' + a; toast(`${f.label} is edited in the INI files`); commit(); },
  gsManage: a => { const f = GS_FIELDS.find(x => x.id === a); confirmDlg(`Let the Toolbox manage ${f.label.toLowerCase()}?`, `What you wrote in the INI is replaced by the control’s value (${esc(String(gsVal(P(), f)))}).`, 'Let the Toolbox manage it', 'gsManageOk', a); },
  gsManageOk: a => { const p = P(), f = GS_FIELDS.find(x => x.id === a); U.dlg = null; const ini = { ...(p.gfx.ini || {}) }; delete ini[a]; p.gfx.ini = ini; recordVersion(p); U.focus = 'gsrow:' + a; toast(`${f.label} is managed by the Toolbox again`); commit(); },
  iniFile: a => { U.iniFile = a; render(); }
});
IN.gsRaw = (v, el) => {
  const p = P(), id = el.dataset.id;
  if (id.includes('|') && GS_FIELDS.some(f => id.startsWith(f.id + '|'))) { const [fid, key] = id.split('|'), f = GS_FIELDS.find(x => x.id === fid), i = f.keys.findIndex(k => k[2] === key); const cur = [...p.gfx.ini[fid]]; cur[i] = v; p.gfx.ini = { ...p.gfx.ini, [fid]: cur }; }
  else p.gfx.raw = { ...(p.gfx.raw || {}), [id]: v };
  recordVersion(p); commit();
};
}
