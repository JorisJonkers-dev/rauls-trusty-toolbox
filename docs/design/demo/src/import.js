/* SPDX-License-Identifier: GPL-3.0-only */
/* ===== Import a collection from a TOML file, and export a profile as one (the design for #690) =====
   The demo reads only the small part of TOML that a Mod list uses (raul-modlist/1). It reads at most 2 MB and 2000 mods,
   and everything it shows from a file goes through esc(). */
const ML_MAX_BYTES = 2 * 1024 * 1024, ML_MAX_MODS = 2000, ML_MAX_LINES = 30000;
const ZERO64 = '0'.repeat(64);

/* ---- a small TOML reader: tables, arrays of tables, strings, numbers, booleans, arrays and inline tables ---- */
function tomlStrip(s) { let q = '', out = ''; for (let i = 0; i < s.length; i++) { const c = s[i]; if (q) { out += c; if (c === '\\' && q === '"') { out += s[++i] || ''; } else if (c === q) q = ''; } else if (c === '"' || c === "'") { q = c; out += c; } else if (c === '#') break; else out += c; } return out; }
function tomlValue(s, p) {
  const ws = () => { while (p < s.length && /\s/.test(s[p])) p++; };
  const fail = (m, eof) => { const e = new Error(m); e.eof = !!eof; throw e; };
  const val = () => {
    ws(); if (p >= s.length) fail('A value is missing', true);
    const c = s[p];
    if (c === '"') { if (s.startsWith('"""', p)) fail('Multi-line text is not supported'); let o = ''; p++; while (true) { if (p >= s.length || s[p] === '\n') fail('A text is not closed'); const d = s[p++]; if (d === '"') break; if (d === '\\') { const e = s[p++]; if (e === 'n') o += '\n'; else if (e === 't') o += '\t'; else if (e === '"' || e === '\\') o += e; else if (e === 'u') { o += String.fromCharCode(parseInt(s.slice(p, p + 4), 16) || 63); p += 4; } else fail('This escape is not known'); } else o += d; } return o; }
    if (c === "'") { const e = s.indexOf("'", p + 1); if (e < 0 || s.slice(p, e).includes('\n')) fail('A text is not closed'); const o = s.slice(p + 1, e); p = e + 1; return o; }
    if (c === '[') { p++; const a = []; while (true) { ws(); if (p >= s.length) fail('A list is not closed', true); if (s[p] === ']') { p++; return a; } a.push(val()); ws(); if (s[p] === ',') p++; else if (s[p] !== ']') { if (p >= s.length) fail('A list is not closed', true); fail('Expected a comma or ]'); } } }
    if (c === '{') { p++; const o = {}; while (true) { ws(); if (p >= s.length) fail('A table is not closed', true); if (s[p] === '}') { p++; return o; } const m = /^[A-Za-z0-9_-]+|^"[^"]*"/.exec(s.slice(p)); if (!m) fail('Expected a name'); p += m[0].length; ws(); if (s[p] !== '=') fail('Expected ='); p++; o[m[0].replace(/"/g, '')] = val(); ws(); if (s[p] === ',') p++; else if (s[p] !== '}') { if (p >= s.length) fail('A table is not closed', true); fail('Expected a comma or }'); } } }
    const m = /^(true|false|[+-]?\d[\d_]*(\.\d+)?)(?![\w.:-])/.exec(s.slice(p)); if (!m) fail('This value is not understood');
    p += m[0].length; return m[1] === 'true' ? true : m[1] === 'false' ? false : Number(m[1].replace(/_/g, ''));
  };
  const v = val(); ws(); return [v, p];
}
function tomlParse(text) {
  const lines = text.replace(/\r\n?/g, '\n').split('\n');
  if (lines.length > ML_MAX_LINES) return { err: { line: 0, msg: 'The file has too many lines for a collection.' } };
  const root = {}; let cur = root;
  for (let i = 0; i < lines.length; i++) {
    const s = tomlStrip(lines[i]).trim(); if (!s) continue;
    let m;
    if ((m = /^\[\[\s*([A-Za-z0-9_-]+)\s*\]\]$/.exec(s))) { if (root[m[1]] !== undefined && !Array.isArray(root[m[1]])) return { err: { line: i + 1, msg: `“${m[1]}” is used as a table and as a list` } }; (root[m[1]] = root[m[1]] || []).push(cur = {}); if (m[1] === 'mods' && root.mods.length > ML_MAX_MODS) return { err: { line: i + 1, msg: `The collection has more than ${ML_MAX_MODS} mods.`, big: true } }; continue; }
    if ((m = /^\[\s*([A-Za-z0-9_-]+)\s*\]$/.exec(s))) { cur = root[m[1]] = root[m[1]] || {}; continue; }
    const eq = s.indexOf('=');
    if (eq < 1 || !/^[A-Za-z0-9_-]+$/.test(s.slice(0, eq).trim())) return { err: { line: i + 1, msg: 'This line is not a setting. A setting looks like name = value.' } };
    const key = s.slice(0, eq).trim(), start = i + 1; let buf = s.slice(eq + 1).trim(), v;
    for (let n = 0; ; n++) {
      try { const [x, p] = tomlValue(buf, 0); if (buf.slice(p).trim()) return { err: { line: start, msg: 'There is text after the value.' } }; v = x; break; }
      catch (e) { if (e.eof && i + 1 < lines.length && n < 400) { buf += '\n' + tomlStrip(lines[++i]); continue; } return { err: { line: start, msg: e.message + '.' } }; }
    }
    if (Object.prototype.hasOwnProperty.call(cur, key)) return { err: { line: start, msg: `“${key}” is set twice.` } };
    cur[key] = v;
  }
  return { data: root };
}

/* ---- the rules of raul-modlist/1, as plain sentences; every problem is collected ---- */
const isSlug = s => typeof s === 'string' && /^[a-z0-9-]+$/.test(s);
const isHex = (s, n) => typeof s === 'string' && new RegExp(`^[0-9a-f]{${n}}$`).test(s);
const ML_KEYS = { list: ['schema', 'id', 'name', 'description', 'game', 'target', 'plugins', 'requires', 'groups', 'mods'], mod: ['id', 'name', 'group', 'enabled', 'why_off', 'version', 'plugins', 'hide', 'source', 'note'], group: ['id', 'title'] };
function mlReadList(text, bytes) {
  if (bytes > ML_MAX_BYTES) return { kind: 'big', bytes };
  if (bytes === 0 || !text.trim()) return { kind: 'empty' };
  const r = tomlParse(text); if (r.err) return r.err.big ? { kind: 'big', rows: true } : { kind: 'syntax', line: r.err.line, msg: r.err.msg };
  const d = r.data;
  if (typeof d.schema !== 'string') return { kind: 'schema', missing: true };
  if (d.schema !== 'raul-modlist/1') return { kind: 'schema', schema: d.schema };
  if (d.game !== undefined && d.game !== 'fnv') return { kind: 'game', game: String(d.game) };
  const P = []; const add = (who, msg) => P.push({ who, msg });
  Object.keys(d).filter(k => !ML_KEYS.list.includes(k)).forEach(k => add('', `The collection has a setting this Toolbox does not know: “${k}”`));
  if (!isSlug(d.id)) add('', `The collection id “${d.id === undefined ? '' : d.id}” must use only a to z, 0 to 9 and -`);
  if (typeof d.name !== 'string' || !d.name.trim()) add('', 'The collection has no name');
  if (d.game === undefined) add('', 'The collection does not say which game it is for');
  if (!['vanilla', 'ttw'].includes(d.target)) add('', 'The target must be “vanilla” or “ttw”');
  if (d.plugins !== 'loot') add('', 'The plugins setting must be “loot”');
  const groups = new Set(); (d.groups || []).forEach(g => { if (!isSlug(g.id)) add('', `Group id “${g.id}” is not a slug`); if (groups.has(g.id)) add('', `Group id “${g.id}” is used twice`); groups.add(g.id); Object.keys(g).filter(k => !ML_KEYS.group.includes(k)).forEach(k => add('', `The group “${g.id}” has an unknown setting “${k}”`)); });
  const seen = new Set(); const mods = d.mods || [];
  mods.forEach((m, i) => {
    const id = m.id === undefined ? `no. ${i + 1}` : m.id, w = String(id);
    if (!isSlug(m.id)) add(w, 'The id must use only a to z, 0 to 9 and -'); else if (seen.has(m.id)) add(w, 'The id is used twice'); seen.add(m.id);
    Object.keys(m).filter(k => !ML_KEYS.mod.includes(k)).forEach(k => add(w, `The setting “${k}” is not known`));
    if (typeof m.name !== 'string' || !m.name.trim()) add(w, 'The mod has no name');
    if (m.group !== undefined && !groups.has(m.group)) add(w, `It is in the group “${m.group}”, which the collection does not define`);
    if (m.enabled === false && (typeof m.why_off !== 'string' || !m.why_off.trim())) add(w, 'It is disabled and does not say why (why_off)');
    if (!m.source || typeof m.source !== 'object') { add(w, 'It has no source'); return; }
    const s = m.source;
    if (s.type === 'nexus') { if (!s.game) add(w, 'The Nexus game is empty'); if (!(s.mod > 0)) add(w, 'The Nexus mod id is 0 or missing'); if (s.file === 0) add(w, 'The Nexus file id is 0. Leave it out when it is not known'); if (s.md5 !== undefined && !isHex(s.md5, 32)) add(w, 'The md5 is not 32 hex digits'); }
    else if (s.type === 'url') { if (typeof s.url !== 'string' || !s.url.startsWith('https://')) add(w, 'A url source must be an https address'); if (!isHex(s.sha256, 64)) add(w, 'A url source requires a sha256 of 64 hex digits'); }
    else if (s.type === 'manual') { if (s.url !== undefined && !/^https?:\/\//.test(s.url)) add(w, 'The link must start with http:// or https://'); }
    else if (s.type === 'tool' || s.type === 'generated') { if (!s.tool) add(w, 'The tool is empty'); }
    else if (s.type === 'addon') { if (!s.id) add(w, 'The add-on id is empty'); }
    else add(w, `The source type “${s.type === undefined ? '' : s.type}” is not known`);
  });
  if (P.length) return { kind: 'rules', problems: P };
  const gs = (d.groups || []).map(g => ({ id: g.id, title: g.title || g.id }));
  const list = { id: d.id, name: String(d.name).slice(0, 80), desc: d.description ? String(d.description).slice(0, 200) : '', ttw: d.target === 'ttw', groups: gs, mods: mods.map((m, i) => { const s = m.source, mb = s.size ? s.size / 1048576 : 0; return { id: m.id, name: String(m.name).slice(0, 120), g: m.group || '', on: m.enabled !== false, why: m.why_off || '', src: s.type, ver: m.version ? String(m.version).slice(0, 16) : '', size: Math.round(mb * 10) / 10, file: s.file_name ? String(s.file_name).slice(0, 120) : '', note: m.note ? String(m.note).slice(0, 200) : s.note ? String(s.note).slice(0, 200) : '', q: 0, pos: i + 1 }; }) };
  return { kind: 'ok', list };
}

/* ---- example files in the "Downloads" of the picker (made here, never read from a disk) ---- */
const mlSrc = (t, id) => t === 'url' ? `{ type = "url", url = "https://example.com/files/${id}.7z", sha256 = "${ZERO64}", file_name = "${id}.7z" }` : `{ type = "manual", note = "Download it from the author’s page.", file_name = "${id}.7z" }`;
const mlMod = (id, name, g, t, extra = []) => ['[[mods]]', `id = "${id}"`, `name = "${name}"`, g ? `group = "${g}"` : '', 'version = "1.0"', ...extra, `source = ${mlSrc(t, id)}`, ''].filter(x => x !== '');
function mlToml(o) { return [`schema = "${o.schema || 'raul-modlist/1'}"`, `id = "${o.id}"`, `name = "${o.name}"`, o.desc ? `description = "${o.desc}"` : '', `game = "${o.game || 'fnv'}"`, `target = "${o.target || 'vanilla'}"`, 'plugins = "loot"', '', ...(o.groups || []).flatMap(g => ['[[groups]]', `id = "${g[0]}"`, `title = "${g[1]}"`, '']), ...(o.mods || []).flatMap(m => [...m, ''])].filter((x, i, a) => !(x === '' && a[i - 1] === '')).join('\n') + '\n'; }
const mlSampleMods = (n, t) => Array.from({ length: n }, (_, i) => mlMod(`example-${i + 1}`, ['Example Textures', 'Example Roads', 'Example Lighting', 'Example Weather', 'Example Fixes', 'Example Signs', 'Example Plants', 'Example Rocks', 'Example Sounds', 'Example Faces', 'Example Props', 'Example Water'][i % 12], i < 6 ? 'looks' : 'world', i % 3 === 2 ? 'url' : 'manual', i === 4 ? ['enabled = false', 'why_off = "Replaced by the LOD the Toolbox builds"'] : []));
const ML_FILES = [
  { name: 'example-list.toml', kb: 4, text: () => mlToml({ id: 'example-list', name: 'Example list', desc: 'A small list of generic example mods.', groups: [['looks', 'Looks'], ['world', 'World']], mods: mlSampleMods(12) }) },
  { name: 'example-ttw.toml', kb: 3, text: () => mlToml({ id: 'example-ttw', name: 'Example for both wastelands', desc: 'Requires Tale of Two Wastelands.', target: 'ttw', groups: [['looks', 'Looks'], ['world', 'World']], mods: mlSampleMods(8) }) },
  { name: 'beautiful-edit.toml', kb: 4, text: () => mlToml({ id: 'beautiful', name: 'Beautiful', desc: 'My own changes to a list that is already here.', groups: [['looks', 'Looks'], ['world', 'World']], mods: mlSampleMods(6) }) },
  { name: 'broken-rules.toml', kb: 2, text: () => mlToml({ id: 'broken rules', name: 'Broken rules', groups: [['looks', 'Looks']], mods: [mlMod('example-1', 'Example Textures', 'looks', 'manual'), mlMod('example-1', 'Example Roads', 'looks', 'manual'), mlMod('example-3', 'Example Signs', 'missing-group', 'manual'), mlMod('example-4', 'Example Rocks', 'looks', 'url').map(l => l.replace(ZERO64, 'abc')), mlMod('example-5', 'Example Lamps', 'looks', 'manual', ['enabled = false'])] }) },
  { name: 'future-list.toml', kb: 1, text: () => mlToml({ schema: 'raul-modlist/2', id: 'future-list', name: 'Future list', mods: mlSampleMods(2) }) },
  { name: 'other-game.toml', kb: 1, text: () => mlToml({ id: 'other-game', name: 'Another game', game: 'fo4', mods: mlSampleMods(2) }) },
  { name: 'shopping.toml', kb: 1, text: () => 'Shopping list\n- bread\n- milk\n' },
  { name: 'empty.toml', kb: 0, text: () => '', bytes: 0 },
  { name: 'everything.toml', kb: 46080, text: () => '', bytes: 45 * 1024 * 1024, big: true },
  { name: 'html-name.toml', kb: 2, text: () => mlToml({ id: 'html-name', name: '<img src=x onerror=alert(1)>', desc: '<b>bold</b> &amp; “quotes”', groups: [['looks', '<scr' + 'ipt>1<' + '/script>']], mods: [mlMod('html-1', '<b>Bold</b> Textures', 'looks', 'manual'), mlMod('html-2', 'Plain Textures', 'looks', 'url')] }) }
];

/* ---- steps of the import dialog ---- */
function mlIngest(name, text, bytes) {
  const d = U.dlg; if (!d || d.k !== 'import') return;
  d.step = 'check'; d.file = name; U.dlgFresh = true; render();
  setTimeout(() => {
    if (!U.dlg || U.dlg !== d) return;
    const r = mlReadList(text, bytes); d.res = r; d.step = r.kind === 'ok' ? 'preview' : 'error';
    if (r.kind === 'ok') { const all = mlAll(), hit = all.find(l => l.id === r.list.id || l.name.toLowerCase() === r.list.name.toLowerCase()); d.dup = hit ? 'both' : null; d.dupBundled = !!(hit && hit.bundled); d.hit = hit ? hit.name : ''; }
    U.dlgFresh = true; render();
  }, 650);
}
function mlSave(d, open) {
  const M = MLS(), L = clone(d.res.list); L.at = Date.now(); L.bundled = false;
  if (d.dup === 'replace') M.mine = M.mine.filter(x => x.id !== L.id && x.name.toLowerCase() !== L.name.toLowerCase());
  else if (d.dup === 'both') { let n = 2; const ids = new Set(mlAll().map(x => x.id)), names = new Set(mlAll().map(x => x.name.toLowerCase())); while (ids.has(`${L.id}-${n}`) || names.has(`${L.name} ${n}`.toLowerCase())) n++; L.id = `${L.id}-${n}`; L.name = `${L.name} ${n}`; }
  M.mine.push(L); U.dlg = null; U.focus = null;
  /* imported from the Mods step of setup: the step takes the collection and stays in setup */
  if (!S.wiz.done && S.wiz.step === 6) { S.wiz.mlList = L.id; UM.open = L.id; UM.q = ''; UM.filt = 'all'; commit(); return; }
  if (open) { UM.open = L.id; UM.q = ''; UM.filt = 'all'; U.focus = 'histback'; nav('colls'); } else if (UM.open === null && U.page === 'colls') U.focus = 'mll:' + L.id;
  commit();
}
const mlNoId = p => p.mods.filter(m => ['war', 'tld'].includes(m.id));
function mlFromProfile(p, name, target) {
  const slug = (name.toLowerCase().replace(/[^a-z0-9]+/g, '-').replace(/^-|-$/g, '') || 'my-list');
  return { id: slug, name, desc: `Exported from ${plain(p.name)}.`, ttw: target === 'ttw', groups: p.groups.filter(g => p.mods.some(m => m.g === g.id)).map(g => ({ id: g.id, title: g.name })), mods: modsInOrder(p).map((m, i) => ({ id: m.id.replace(/[^a-z0-9-]/g, '-'), name: CAT[m.id].name, g: m.g, on: m.on, why: m.on ? '' : 'Disabled in the profile', src: mlNoId(p).includes(m) ? 'manual' : 'nexus', ver: CAT[m.id].ver, size: CAT[m.id].size, file: '', note: mlNoId(p).includes(m) ? 'No Nexus id: find the file manually.' : '', q: 0, pos: i + 1 })), at: Date.now() };
}

/* the Export dialog as data (demo-vue/src/dialogs/ExportDialog.vue), by step */
function mlExportModel(d) {
  const p = P();
  if (d.step === 'form') return { step: 'form', title: `Export ${p.name} as a collection`, n: mlNoId(p).length, name: d.name, target: d.target, path: `Documents\\Collections\\${mlFromProfile(p, d.name || 'list', d.target).id}.toml` };
  if (d.step === 'busy') return { step: 'busy' };
  return { step: 'done', file: `${d.L.id}.toml`, details: `${plural(d.L.mods.length, 'mod')}. Only references are in it, never a mod file.`, byhand: d.byhand ? `${plural(d.byhand, 'mod')} ${d.byhand === 1 ? 'is' : 'are'} listed “manually”.` : '' };
}
/* the Import dialog as data (demo-vue/src/dialogs/ImportDialog.vue), by step: the files to pick, the check, why a file
   is refused (and the rules it breaks), and what the collection holds */
function mlImportModel(d) {
  const p = P();
  if (d.step === 'pick') return { step: 'pick', sel: d.sel, over: !!d.over, files: ML_FILES.map((f, i) => ({ id: String(i), title: f.name, sub: f.kb >= 1024 ? Math.round(f.kb / 1024) + ' MB' : f.kb + ' KB' })) };
  if (d.step === 'check') return { step: 'check', file: d.file };
  if (d.step === 'error') {
    const r = d.res;
    const [title, why] = r.kind === 'syntax' ? ['This is not a TOML file', `Line ${r.line}: ${r.msg}`] : r.kind === 'schema' ? (r.missing ? ['This collection has no format line', 'The first lines of a collection say schema = "raul-modlist/1". Ask the author for a file that does.'] : ['This collection uses another format', `It says “${r.schema}”. This Toolbox reads “raul-modlist/1”. Update the Toolbox, or ask the author for a version 1 file.`]) : r.kind === 'game' ? ['This collection is for another game', `It is for “${r.game}”. The Toolbox reads collections for Fallout: New Vegas.`] : r.kind === 'empty' ? ['This file is empty', 'There is nothing in it to read. Pick another file.'] : r.kind === 'big' ? ['This file is too big', r.rows ? `A collection has at most ${ML_MAX_MODS} mods. Pick another file.` : `It is ${Math.round(r.bytes / 1048576)} MB. A collection is a few hundred KB at most. Pick another file.`] : [`This collection breaks ${plural(r.problems.length, 'rule')}`, 'Fix them in the file, then pick it again. All of them are listed.'];
    return { step: 'error', title, file: d.file, why, rules: r.kind === 'rules' ? r.problems.map(x => ({ who: x.who || '', msg: x.msg })) : [] };
  }
  const L = d.res.list, c = mlCounts(L, p), by = t => L.mods.filter(m => m.src === t).length, need = mlNeedsTtw(L, p);
  return { step: 'preview', title: L.name, desc: L.desc || '',
    kv: [['Mods', `${L.mods.length}${L.groups.length ? ` in ${plural(L.groups.length, 'group')}` : ''}`], ['Where from', [['nexus', 'Nexus'], ['url', 'Other websites'], ['manual', 'Manual'], ['tool', 'Built from your files']].filter(x => by(x[0])).map(x => `${by(x[0])} ${x[1]}`).join(' · ') || 'Nothing to get'], ['Disabled', String(L.mods.filter(m => !m.on).length)], [`In ${p.name} already`, String(c.present)]],
    need: need ? { text: 'It requires Tale of Two Wastelands', details: S.g.ttwInstalled ? 'Enable TTW for this profile to install it.' : 'Install TTW first. You can keep it in My collections now.' } : null,
    dup: d.dup ? { text: `“${d.hit}” is already in the Toolbox`, details: d.dupBundled ? 'It comes with the Toolbox. Keep both.' : 'Replace the old one, or keep both.', opts: d.dupBundled ? [['both', 'Keep both']] : [['replace', 'Replace it'], ['both', 'Keep both']], cur: d.dup } : null };
}
function mlDlgImport(d, wrap) {
  const p = P();
  if (d.k === 'import') {
    const m = mlImportModel(d);
    if (m.step === 'pick') return wrap('Import a collection', `<p>Pick a TOML file from your downloads, or drop one here.</p><div class="rows picker" role="listbox" aria-label="TOML files" style="max-height:300px;overflow:auto">${m.files.map(f => `<div class="r" role="option" tabindex="0" aria-selected="${m.sel === +f.id}" data-act="mlFileSel" data-arg="${f.id}" data-k="mlf:${f.id}">${ic('archive', 18)}<div style="min-width:0"><div class="nm">${esc(f.title)}</div><div class="sub">${f.sub}</div></div></div>`).join('')}</div><div class="empty ${m.over ? 'over' : ''}" data-drop="1" style="margin-top:10px;padding:12px">Drop a .toml file here</div><input type="file" id="mlFile" accept=".toml,.txt,text/plain" hidden aria-label="Choose a TOML file" data-k="mlfile">`,
      btn('Browse…', { k: 'ghost', icon: 'folder', act: 'mlBrowse', arg: '' }) + btn('Cancel', { k: 'ghost', act: 'dlgClose', arg: '' }) + btn('Check', { k: 'primary', act: 'mlCheck', arg: '', dis: m.sel == null, key: 'dlgok' }), true);
    if (m.step === 'check') return wrap('Checking the collection', `<div style="display:flex;gap:12px;align-items:center;margin:6px 0 12px">${ic('refresh', 18, 'spin accc')}<b>Reading ${esc(m.file)}</b></div>${pbar(0, 'ind')}<p style="margin-top:12px">Nothing changes until you choose.</p>`, btn('Cancel', { k: 'ghost', act: 'dlgClose', arg: '' }), true);
    if (m.step === 'error') {
      const rules = m.rules.length ? `<div class="rows" role="list" aria-label="Broken rules" style="max-height:260px;overflow:auto;margin-bottom:6px">${m.rules.map(x => `<div class="r" role="listitem" style="min-height:44px">${x.who ? `<span class="tag mono">${esc(x.who)}</span>` : tag('Collection', 'acc')}<span class="nm" style="white-space:normal">${esc(x.msg)}</span></div>`).join('')}</div>` : '';
      return wrap(esc(m.title), `${notice('err', `${esc(m.file)}`, { icon: 'err', details: `${esc(m.why)}`, style: 'background:var(--raise2)', inline: true })}${rules}`, cdBtn('import') + btn('Close', { k: 'ghost', act: 'dlgClose', arg: '' }) + btn('Pick another', { k: 'primary', act: 'mlAgain', arg: '', key: 'dlgok' }), true);
    }
    return wrap(esc(m.title), `${m.desc ? `<p>${esc(m.desc)}</p>` : ''}<dl class="kv" style="margin-bottom:12px">${m.kv.map(([k, v]) => `<dt>${esc(k)}</dt><dd>${esc(v)}</dd>`).join('')}</dl>
        ${m.need ? `${notice('warn', esc(m.need.text), { icon: 'ttw', details: esc(m.need.details), style: 'background:var(--raise2)', inline: true })}` : ''}${m.dup ? `${notice('info', esc(m.dup.text), { icon: 'info', details: esc(m.dup.details), acts: `${seg(m.dup.opts, m.dup.cur, 'mlDup', 'Same name')}`, style: 'background:var(--raise2)', inline: true })}` : ''}<p>Nothing has changed yet. It is kept in My collections either way.</p>`,
        btn('Back', { k: 'ghost', act: 'mlAgain', arg: '' }) + btn('Keep in My collections', { k: 'sec', act: 'mlKeep', arg: '' }) + btn('Install now…', { k: 'primary', act: 'mlKeep', arg: 'open', dis: !!m.need, title: m.need ? 'Requires Tale of Two Wastelands' : undefined, key: 'dlgok' }), true);
  }
  if (d.k === 'export') {
    if (d.step === 'form') { const n = mlNoId(p).length;
      return wrap(`Export ${esc(p.name)} as a collection`, `<div class="rows" style="margin-bottom:12px"><div class="r"><span class="nm">What goes in</span><span class="end">${tag('Mods and order')}${tag('Which are enabled')}${tag('Plugin names')}${tag('Nexus ids')}</span></div><div class="r"><span class="nm">What stays out</span><span class="end">${tag('Mod files', 'ok', 'lock')}${tag('Game files', 'ok', 'lock')}</span></div></div>${n ? `${notice('info', `${plural(n, 'mod')} without a Nexus id`, { icon: 'info', details: `${n === 1 ? 'It becomes' : 'They become'} “manually” with a note.`, style: 'background:var(--raise2)', inline: true })}` : ''}${field({ id: 'expName', label: 'Name of the collection', value: d.name, attrs: `data-val="${esc(d.name)}" data-in="mlExpName" data-k="expName" maxlength="60"` })}<div style="display:flex;align-items:center;gap:12px;margin:12px 0 4px"><span class="muted">Made for</span>${seg([['vanilla', 'New Vegas'], ['ttw', 'With TTW']], d.target, 'mlExpTarget', 'Made for')}</div><div class="rows" style="margin-top:12px"><div class="r"><span class="nm">Save to</span><span class="end"><span class="mono muted" style="max-width:300px;display:inline-flex">${pth(`Documents\\Collections\\${mlFromProfile(p, d.name || 'list', d.target).id}.toml`)}</span>${btn('Choose…', { k: 'ghost', cls: 'sm', icon: 'folder', act: 'openLink', arg: 'browse:export' })}</span></div></div>`,
        btn('Cancel', { k: 'ghost', act: 'dlgClose', arg: '' }) + btn('Export', { k: 'primary', icon: 'up', act: 'mlExpGo', arg: '', dis: !d.name.trim(), key: 'dlgok' }), true); }
    if (d.step === 'busy') return wrap('Exporting', `<div style="display:flex;gap:12px;align-items:center;margin:6px 0 12px">${ic('refresh', 18, 'spin accc')}<b>Writing the collection</b></div>${pbar(0, 'ind')}`, btn('Cancel', { k: 'ghost', act: 'dlgClose', arg: '' }), true);
    if (d.step === 'done') return wrap('Saved', `${notice('ok', `${esc(d.L.id)}.toml`, { icon: 'ok', details: `${plural(d.L.mods.length, 'mod')}. Only references are in it, never a mod file.`, style: 'background:var(--raise2)', inline: true })}${d.byhand ? `<p>${plural(d.byhand, 'mod')} ${d.byhand === 1 ? 'is' : 'are'} listed “manually”.</p>` : ''}`, btn('Add to My collections', { k: 'ghost', act: 'mlExpKeep', arg: '' }) + btn('Done', { k: 'primary', act: 'dlgClose', arg: '', key: 'dlgok' }), true);
  }
  return typeof mlDlgExtra === 'function' ? mlDlgExtra(d, wrap) : '';
}

function importHooks(A, IN) {
  Object.assign(A, {
    mlImport: () => { if (U.page !== 'colls') { UM.open = null; nav('colls'); } openDlg({ t: 'ml', k: 'import', step: 'pick', sel: null }); },
    mlFileSel: a => { U.dlg.sel = +a; render(); },
    mlCheck: () => { const d = U.dlg, f = ML_FILES[d.sel]; if (!f) return; mlIngest(f.name, f.text(), f.bytes !== undefined ? f.bytes : f.text().length); },
    /* the file input is in the page while the legacy dialog draws it; the Vue dialog has none, so it is made here, once */
    mlBrowse: () => { let el = document.getElementById('mlFile'); if (!el) { el = document.createElement('input'); Object.assign(el, { type: 'file', id: 'mlFile', accept: '.toml,.txt,text/plain', hidden: true }); el.setAttribute('aria-label', 'Choose a TOML file'); document.body.appendChild(el); } el.click(); },
    mlAgain: () => { const d = U.dlg; d.step = 'pick'; d.sel = null; d.res = null; U.dlgFresh = true; render(); },
    mlKeep: a => mlSave(U.dlg, a === 'open'),
    mlDup: a => { U.dlg.dup = a; render(); },
    mlExport: () => { const p = P(); openDlg({ t: 'ml', k: 'export', step: 'form', name: `${plain(p.name)} list`, target: p.ttwOn ? 'ttw' : 'vanilla' }); },
    mlExpTarget: a => { U.dlg.target = a; render(); },
    mlExpGo: () => { const d = U.dlg, p = P(); d.step = 'busy'; U.dlgFresh = true; render(); setTimeout(() => { if (U.dlg !== d) return; d.L = mlFromProfile(p, d.name.trim(), d.target); d.byhand = d.L.mods.filter(m => m.src === 'manual').length; d.step = 'done'; U.dlgFresh = true; render(); }, 800); },
    mlExpKeep: () => { const d = U.dlg, M = MLS(); if (M.mine.some(l => l.id === d.L.id)) d.L.id += '-2'; M.mine.push(clone(d.L)); U.dlg = null; commit(); }
  });
  IN.mlExpName = v => { U.dlg.name = v; render(); };
  /* a real file: Browse or drop. The demo reads it as text, up to the size limit, and shows it as plain text only. */
  document.addEventListener('change', ev => { const el = ev.target; if (el.id !== 'mlFile' || !el.files || !el.files[0]) return; mlReadFile(el.files[0]); el.value = ''; });
  document.addEventListener('dragover', ev => { if (U.dlg && U.dlg.k === 'import' && U.dlg.step === 'pick') { ev.preventDefault(); if (!U.dlg.over) { U.dlg.over = true; render(); } } });
  document.addEventListener('dragleave', ev => { if (U.dlg && U.dlg.over && !ev.relatedTarget) { U.dlg.over = false; render(); } });
  document.addEventListener('drop', ev => { const f = ev.dataTransfer && ev.dataTransfer.files && ev.dataTransfer.files[0]; if (!f) return; ev.preventDefault(); if (!(U.dlg && U.dlg.k === 'import') && S.wiz.done && U.page === 'colls' && !U.dlg) A.mlImport(); if (U.dlg && U.dlg.k === 'import') { U.dlg.over = false; mlReadFile(f); } });
}
function mlReadFile(f) {
  const d = U.dlg; if (!d || d.k !== 'import') return;
  if (f.size > ML_MAX_BYTES) return mlIngest(f.name, '', f.size);
  if (f.size === 0) return mlIngest(f.name, '', 0);
  const rd = new FileReader(); rd.onload = () => mlIngest(f.name, String(rd.result || ''), f.size); rd.onerror = () => mlIngest(f.name, 'x', 1); rd.readAsText(f);
}
