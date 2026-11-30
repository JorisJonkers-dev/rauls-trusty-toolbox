import sys
s=open('run.js').read()
a=s.index("  // ---- wizard"); b=s.index("  // ---- system")
hack="  await pg.evaluate(() => { S.wiz = { ...S.wiz, step: 7, game: { path: FOLDERS.fnv[0][1], ok: true }, store: { path: FOLDERS.store[1][1], free: 142 }, engine: true, fo3: { path: FOLDERS.fo3[0][1], ok: true }, ttw: 'added', prof: 'hard', far: 'built', q: 'high' }; A.wizFinish(); U.toasts = []; render(); });\n"
t=s[:a]+hack+s[b:]
t=t.replace("path.resolve(__dirname, '../../screenshots')","path.resolve(__dirname, '../shots/dev2')")
open('run-tail.js','w').write(t)
