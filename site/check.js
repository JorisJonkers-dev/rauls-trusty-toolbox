// SPDX-License-Identifier: GPL-3.0-only
// Checks a built site (the download page and the wiki shell in check-pages.js): every internal link and anchor resolves, no page logs a console error, and every step of the
// guided tour ticks when it is done in the demo.
//   node site/check.js <built site folder> [screenshot folder]
// Needs the `playwright` (or `playwright-core`) package. PW_CHANNEL=chrome uses an installed Chrome instead of
// Playwright's own browser. The site is served under /rauls-trusty-toolbox/, like GitHub Pages serves it.
"use strict";
const fs = require("fs");
const http = require("http");
const path = require("path");

const pw = (() => { try { return require("playwright"); } catch (e) { return require("playwright-core"); } })();
const root = path.resolve(process.argv[2] || "");
const shots = process.argv[3] ? path.resolve(process.argv[3]) : null;
if (!process.argv[2] || !fs.existsSync(root)) { console.error("usage: node site/check.js <built site folder> [screenshot folder]"); process.exit(2); }
if (shots) fs.mkdirSync(shots, { recursive: true });
const BASE = "/rauls-trusty-toolbox/";
/* The raw chart page lives on the gh-pages branch, written by the bench workflow, so it is not in the built folder. */
const OUTSIDE = ["bench/raw/"];
const problems = [];
const bad = (m) => { problems.push(m); console.log("FAIL", m); };
const ok = (c, m) => { if (!c) bad(m); };

/* ---- static server ---- */
const TYPES = { ".json": "application/json", ".html": "text/html; charset=utf-8", ".css": "text/css", ".js": "text/javascript", ".png": "image/png", ".jpg": "image/jpeg", ".svg": "image/svg+xml" };
function resolveFile(urlPath) {
  if (!urlPath.startsWith(BASE)) return null;
  let f = path.join(root, decodeURIComponent(urlPath.slice(BASE.length)));
  if (!f.startsWith(root)) return null;
  if (fs.existsSync(f) && fs.statSync(f).isDirectory()) f = path.join(f, "index.html");
  return fs.existsSync(f) && fs.statSync(f).isFile() ? f : null;
}
const server = http.createServer((req, res) => {
  const f = resolveFile(new URL(req.url, "http://x").pathname);
  if (!f) { res.writeHead(404); res.end("not found"); return; }
  res.writeHead(200, { "content-type": TYPES[path.extname(f)] || "application/octet-stream" });
  fs.createReadStream(f).pipe(res);
});

/* ---- links ---- */
function allHtml(dir, out = []) {
  for (const e of fs.readdirSync(dir, { withFileTypes: true })) {
    const p = path.join(dir, e.name);
    if (e.isDirectory()) allHtml(p, out); else if (e.name.endsWith(".html")) out.push(p);
  }
  return out;
}
function checkLinks() {
  let n = 0;
  const idsOf = (file) => new Set([...fs.readFileSync(file, "utf8").matchAll(/\sid="([^"]+)"/g)].map((m) => m[1]));
  for (const file of allHtml(root)) {
    if (file === path.join(root, "demo", "app", "index.html")) continue; /* the demo is not ours to rewrite; it has no page links */
    const html = fs.readFileSync(file, "utf8");
    const pageUrl = new URL(path.relative(root, file).replace(/index\.html$/, ""), "http://x" + BASE);
    for (const m of html.matchAll(/\s(?:href|src)="([^"]*)"/g)) {
      const raw = m[1];
      if (/^[a-z][a-z0-9+.-]*:/i.test(raw) || raw === "") continue;
      const u = new URL(raw, pageUrl);
      n++;
      const rel = u.pathname.slice(BASE.length);
      if (OUTSIDE.some((o) => rel === o || rel.startsWith(o))) continue;
      const target = resolveFile(u.pathname);
      if (!target) { bad(`${path.relative(root, file)}: link ${raw} does not resolve`); continue; }
      if (u.hash && target.endsWith(".html") && !idsOf(target).has(decodeURIComponent(u.hash.slice(1)))) bad(`${path.relative(root, file)}: anchor ${raw} not found`);
    }
  }
  console.log(`links checked: ${n}`);
}

/* ---- browser ---- */
async function main() {
  checkLinks();
  await new Promise((r) => server.listen(0, "127.0.0.1", r));
  const origin = `http://127.0.0.1:${server.address().port}${BASE}`;
  const browser = await pw.chromium.launch(process.env.PW_CHANNEL ? { channel: process.env.PW_CHANNEL } : {});
  const ctx = await browser.newContext({ viewport: { width: 1440, height: 900 } });
  /* the download page asks GitHub for the latest release; here that answer is empty, so it keeps the build's data */
  await ctx.route("**://api.github.com/**", (r) => r.fulfill({ status: 200, contentType: "application/json", body: "{}" }));
  const page = await ctx.newPage();
  const errors = [];
  /* The demo page is published unchanged and has no icon, so Chrome's request for /favicon.ico when it is opened on its own is not a finding. */
  const icon = (u) => u.endsWith("/favicon.ico");
  page.on("console", (m) => { if ((m.type() === "error" || m.type() === "warning") && !icon(m.location().url || "")) errors.push(`${m.type()}: ${m.text()} (${m.location().url})`); });
  page.on("pageerror", (e) => errors.push("pageerror: " + e.message));
  page.on("response", (r) => { if (r.status() >= 400 && !icon(r.url())) errors.push(`${r.status()} ${r.url()}`); });

  /* every page loads without errors */
  const pages = allHtml(root).map((f) => path.relative(root, f).replace(/index\.html$/, ""));
  for (const p of pages) {
    await page.goto(origin + p, { waitUntil: "load" }); await page.waitForTimeout(200); ok((await page.title()).length > 0, `${p}: no title`);
    /* every stylesheet and script of the site is linked with its content hash, so no browser keeps an old copy */
    const unversioned = await page.evaluate(() => [...document.querySelectorAll("link[rel=stylesheet][href], script[src]")]
      .map((e) => e.getAttribute("href") || e.getAttribute("src")).filter((u) => !/^[a-z]+:|^\/\//.test(u) && !/\?v=[0-9a-f]{10}$/.test(u)));
    ok(unversioned.length === 0, `${p}: assets linked without a version: ${unversioned}`);
  }
  console.log(`pages opened: ${pages.length}`);
  ok(pages.includes("demo/app/") && pages.includes("wiki/") && pages.includes("tour/") && pages.includes("demo/") && pages.includes(""), "landing, wiki, demo and tour pages exist");
  ok(pages.includes("download/"), "download page exists");
  ok(pages.includes("compare/"), "compare page exists");
  /* every page has the site's navbar with all its items and at most one active (exactly one on a section's page) */
  const NAVITEMS = ["Home", "Download", "Demo", "Guided tour", "Wiki", "Compare", "Benchmarks", "GitHub"];
  for (const p of pages.concat(["404.html"]).filter((x, i, a) => a.indexOf(x) === i)) {
    if (p === "demo/app/") continue; /* the demo file itself, shown by /demo/ in a frame */
    await page.goto(origin + p, { waitUntil: "load" });
    const items = await page.locator("header.top nav a").allInnerTexts();
    ok(JSON.stringify(items.map((t) => t.trim())) === JSON.stringify(NAVITEMS), `${p}: navbar items are ${JSON.stringify(items)}`);
    const active = await page.locator("header.top nav a[aria-current]").count();
    ok(active === (p === "404.html" ? 0 : 1), `${p}: ${active} active navbar items`);
    ok((await page.locator("header.top .brand").count()) === 1, `${p}: no brand`);
  }
  await page.goto(origin + "demo/"); await page.waitForTimeout(500);
  const dframe = await page.locator("iframe").boundingBox();
  ok(dframe && dframe.width > 900 && dframe.height > 450, "demo page: the demo frame is too small");
  await require("./check-pages.js")({ browser, origin, ok, bad, shots, wikiPages: pages.filter((p) => p.startsWith("wiki/")) });
  if (shots) for (const [u, n] of [["", "landing"], ["download/", "download-page"], ["wiki/faq.html", "wiki-faq"], ["wiki/", "wiki-home"], ["tour/", "tour-page"], ["demo/", "demo-page"], ["404.html", "not-found"]]) { await page.goto(origin + u); await page.waitForTimeout(600); await page.screenshot({ path: path.join(shots, `page-${n}.png`) }); }
  if (shots) { await page.goto(origin); await page.screenshot({ path: path.join(shots, "landing.png") }); await page.goto(origin + "wiki/using-the-toolbox.html"); await page.screenshot({ path: path.join(shots, "wiki.png") }); }

  /* the benchmark pages: an overview and one page per project, every figure a real chart that reads without script */
  const BENCH = ["bench/", "bench/nv-rs/", "bench/loot-rs/", "bench/ttwright-rs/", "bench/lodwright-rs/", "bench/nvmod-rs/", "bench/toolbox/"];
  const figureFacts = () => [...document.querySelectorAll("figure.bx-fig")].map((f) => {
    const shown = (e) => e.getBoundingClientRect().width > 0;
    const svgs = [...f.querySelectorAll("svg.bx-bars, svg.bx-line")].filter(shown);
    const bars = [...f.querySelectorAll(".bx-bar")].filter(shown);
    return {
      id: f.id, svgs: svgs.length, title: !!f.querySelector(".bx-ft"), better: !!f.querySelector(".bx-better"),
      yaxis: svgs.every((s) => s.querySelectorAll(".bx-yaxis .bx-tick").length >= 2 && s.querySelector(".bx-unit")),
      xaxis: svgs.every((s) => s.querySelectorAll(".bx-xaxis text").length >= 2),
      legend: f.querySelectorAll(".bx-legend li").length, bars: bars.length,
      unlabelled: bars.filter((b) => !b.getAttribute("aria-label") || !(b.querySelector(".bx-val") || b.classList.contains("bx-nmbar"))).length,
      details: !!f.querySelector("details.bx-det > summary .bx-btn"),
    };
  });
  for (const p of BENCH) {
    ok(pages.includes(p), `${p} exists`);
    await page.goto(origin + p, { waitUntil: "load" }); await page.waitForTimeout(300);
    ok((await page.locator("h1").count()) === 1, `${p}: one h1`);
    ok((await page.evaluate(() => document.documentElement.scrollWidth <= window.innerWidth + 1)), `${p}: scrolls sideways`);
    for (const f of await page.evaluate(figureFacts)) {
      const w = `${p}#${f.id}`;
      ok(f.svgs >= 1, `${w}: no chart`);
      ok(f.title && f.better, `${w}: no title or no "better" marker`);
      ok(f.yaxis, `${w}: a chart without a y axis with ticks and unit`);
      ok(f.xaxis, `${w}: a chart without x axis labels`);
      ok(f.legend >= 1, `${w}: no legend`);
      ok(f.unlabelled === 0, `${w}: ${f.unlabelled} bars without a label or value`);
      ok(f.details, `${w}: no Details button`);
    }
    /* Details opens a panel with the method, the raw table and the record to download */
    const dets = page.locator("figure.bx-fig details.bx-det");
    for (let i = 0; i < await dets.count(); i++) {
      const d = dets.nth(i);
      await d.locator("summary").click();
      ok(await d.locator(".bx-panel").isVisible(), `${p}: Details ${i} does not open`);
      ok((await d.locator(".bx-panel tbody tr").count()) >= 1 && (await d.locator(".bx-panel dt").count()) >= 2, `${p}: Details ${i} has no table or method`);
      ok((await d.locator('.bx-panel a[download][href$=".json"]').count()) === 1, `${p}: Details ${i} has no record to download`);
    }
    /* a tooltip on hover and on keyboard focus */
    const bar = page.locator(".bx-wide .bx-bar, .bx-pt").first();
    if (await bar.count()) {
      await bar.hover();
      ok(await page.locator(".bx-tip.on").isVisible() && (await page.locator(".bx-tip b").innerText()).length > 0, `${p}: no tooltip on hover`);
      await page.mouse.move(0, 0);
      await bar.focus();
      ok(await page.locator(".bx-tip.on").isVisible(), `${p}: no tooltip on focus`);
    }
  }
  await page.goto(origin + "bench/");
  ok((await page.locator(".bx-card").count()) === 6, "overview has one card per project");
  ok((await page.locator(".bx-card svg.bx-mini").count()) === 6, "every overview card has a chart");
  ok((await page.locator(".bx-card a.bx-btn", { hasText: "Open" }).count()) === 6, "every overview card has an Open button");
  ok((await page.locator(".bx-sum .bx-kpi").count()) >= 3, "overview has a summary strip");
  await page.goto(origin + "bench/loot-rs/");
  ok((await page.locator(".bx-wide .bx-bar .bx-m").count()) >= 13, "loot-rs page draws bars");
  ok((await page.locator(".bx-wide .bx-ann", { hasText: "faster" }).count()) === 3, "loot-rs marks the speed-up over each group");
  await page.goto(origin + "bench/nv-rs/");
  ok((await page.locator('.bx-wide a.bx-nmlink[href$="/issues/1019"] .bx-nmbar').count()) === 10, "nv-rs draws a not-measured slot per place, linked to its issue");
  await page.goto(origin + "bench/toolbox/");
  ok((await page.locator(".bx-hist .bx-p30 .bx-ln").count()) >= 5, "toolbox history draws a line per case");
  await page.locator(".bx-hist label", { hasText: "All" }).click();
  ok(await page.locator(".bx-hist .bx-pall").isVisible() && !(await page.locator(".bx-hist .bx-p30").isVisible()), "the history range switches");
  /* reduced motion: the bars do not move */
  await page.emulateMedia({ reducedMotion: "reduce" });
  await page.goto(origin + "bench/loot-rs/");
  ok((await page.locator(".bx-m").first().evaluate((e) => getComputedStyle(e).animationName)) === "none", "bars animate under reduced motion");
  await page.emulateMedia({ reducedMotion: "no-preference" });
  /* a phone: nothing scrolls the page sideways, and the figures draw at a readable size */
  const phone = await browser.newContext({ viewport: { width: 390, height: 844 } });
  const pp = await phone.newPage();
  pp.on("pageerror", (e) => errors.push("pageerror: " + e.message));
  for (const p of BENCH) {
    await pp.goto(origin + p, { waitUntil: "load" }); await pp.waitForTimeout(200);
    ok(await pp.evaluate(() => document.documentElement.scrollWidth <= window.innerWidth + 1), `${p}: scrolls sideways at 390px`);
    const small = await pp.evaluate(() => [...document.querySelectorAll("svg.bx-bars")].filter((s) => s.getBoundingClientRect().width > 0)
      .filter((s) => s.getBoundingClientRect().width / s.viewBox.baseVal.width < 0.95).length);
    ok(small === 0, `${p}: ${small} bar charts shrunk on a phone`);
    if (shots) await pp.screenshot({ path: path.join(shots, `bench-${p.split("/")[1] || "overview"}-390.png`), fullPage: true, animations: "disabled" });
  }
  await phone.close();
  if (shots) for (const p of BENCH) { await page.goto(origin + p); await page.waitForTimeout(400); await page.screenshot({ path: path.join(shots, `bench-${p.split("/")[1] || "overview"}-1440.png`), fullPage: true, animations: "disabled" }); }

  /* the guided tour, against the Vue design demo: it is driven through the same data-tour attributes the tour highlights, so
     an element the tour points at that has lost its attribute fails here; the state is read through the demo's hook */
  await page.goto(origin + "tour/");
  await page.evaluate(() => localStorage.clear());
  await page.reload();
  const demo = page.frameLocator("#demo");
  const dwin = async () => (await (await page.locator("#demo").elementHandle()).contentFrame());
  const dev = async (fn, arg) => (await dwin()).evaluate(fn, arg);
  const T = (name) => `[data-tour="${name}"]`;
  /* the first visible element of that name (one name can sit in a hidden copy as well); opts go to the click */
  const click = async (sel, opts) => { await demo.locator(sel).locator("visible=true").first().click(opts); await page.waitForTimeout(120); };
  const shown = async (sel) => (await demo.locator(sel).locator("visible=true").count()) > 0;
  const waitText = async (t, ms = 15000) => (await dwin()).waitForFunction((x) => document.querySelector("#app").innerText.includes(x), t, { timeout: ms });
  const hasHook = () => !!(window.__raulTour && window.__raulTour.snapshot());
  const isDone = (id) => page.locator(`[data-step="${id}"]`).getAttribute("data-done").then((v) => v === "true");
  const expectTick = async (id) => {
    try { await page.waitForFunction((i) => document.querySelector(`[data-step="${i}"]`).dataset.done === "true", id, { timeout: 15000 }); }
    catch (e) { bad(`tour step "${id}" did not tick`); }
  };
  const ids = await page.evaluate(() => window.__tour.steps);
  ok(ids.length >= 30 && ids.length <= 40, `tour has ${ids.length} steps`);
  await page.waitForSelector("#demo");
  await dwin().then((f) => f.waitForFunction(hasHook));
  for (const id of ids) ok(!(await isDone(id)), `step ${id} is ticked before anything was done`);

  /* the demo fills the stage: its window is drawn at the largest size that fits */
  const scale = await dev(() => parseFloat(getComputedStyle(document.getElementById("win")).getPropertyValue("--ws")));
  const stage = await page.locator(".stage").boundingBox();
  ok(scale >= Math.min(1, (stage.width - 32) / 1280) - 0.02, `demo drawn at ${scale}, smaller than the stage allows`);
  ok(stage.height >= 720 * scale, "stage is smaller than the demo window");
  /* Show me highlights an element of the demo: it lands on a visible element, inside the frame; the element is the one named
     by the step (what the tour points at is also what a person is told to press, so a step that names the wrong element fails) */
  const showMe = async (id, label) => {
    if (await page.locator(`[data-step="${id}"] .body`).isHidden()) await page.locator(`[data-step="${id}"] .head`).click();
    await page.locator(`[data-step="${id}"] .show`).click();
    try { await page.waitForFunction(() => document.getElementById("ring").style.display === "block", null, { timeout: 4000 }); }
    catch (e) { bad(`"Show me" for ${id} shows no highlight`); return; }
    const box = await page.locator("#ring").boundingBox();
    const fb = await page.locator("#demo").boundingBox();
    ok(box && box.width > 8 && box.height > 8 && box.x >= fb.x - 10 && box.y >= fb.y - 10 && box.x + box.width <= fb.x + fb.width + 10 && box.y + box.height <= fb.y + fb.height + 10, `highlight for ${id} is outside the demo`);
    if (label) ok((await page.locator("#ring").getAttribute("data-target")) === label, `highlight label for ${id}`);
    if (shots) await page.screenshot({ path: path.join(shots, `tour-step-${String(++shown_n).padStart(3, "0")}-${id}.png`) });
  };
  let shown_n = 0;
  /* the highlight sits on the element a click would reach: the topmost element at the ring's centre is, or is inside, a data-tour element */
  const ringOnTarget = async (id) => {
    const hit = await page.evaluate(() => {
      const r = document.getElementById("ring").getBoundingClientRect(), f = document.getElementById("demo").contentDocument;
      const fr = document.getElementById("demo").getBoundingClientRect();
      const el = f.elementFromPoint(r.left + r.width / 2 - fr.left, r.top + r.height / 2 - fr.top);
      const t = el && el.closest("[data-tour]");
      return t ? t.dataset.tour : null;
    });
    ok(hit !== null, `highlight for ${id} does not sit on a data-tour element`);
  };
  await showMe("setup", "Start");
  await ringOnTarget("setup");
  if (shots) await page.screenshot({ path: path.join(shots, "tour-start.png") });
  /* the demo draws its dialogs and lists inside the frame: a pause after a click lets the tour poll the state */
  const settle = (ms = 450) => page.waitForTimeout(ms);
  const next = () => click(T("setup-next"));

  /* 1 setup: the Tale of Two Wastelands step and the collection's Mods step tick while setup is still going */
  /* the game folder is found by itself */
  await next(); await (await dwin()).waitForFunction(() => S.wiz.game && S.wiz.game.ok, null, { timeout: 8000 }); await next(); await next();
  /* the engine installs by itself when its step opens */
  await (await dwin()).waitForFunction(() => S.wiz.engine === true, null, { timeout: 20000 }); await next();
  /* the Fallout 3 folder is looked for when the TTW step opens: wait on the state, not on a word */
  await (await dwin()).waitForFunction(() => S.wiz.fo3 && S.wiz.fo3.ok, null, { timeout: 8000 });
  await showMe("setup-ttw", "Install TTW");
  await ringOnTarget("setup-ttw");
  ok(!(await isDone("setup-ttw")), "the TTW setup step is not ticked before TTW is installed");
  await click(T("ttw-install")); await expectTick("setup-ttw");
  await (await dwin()).waitForFunction(() => S.wiz.ttw === "added", null, { timeout: 20000 });
  await next();
  await showMe("setup-mods", "Beautiful");
  await ringOnTarget("setup-mods");
  ok(!(await isDone("setup-mods")), "the Mods setup step is not ticked before the Mods step is reached");
  await click(T("wizProf-beaut")); await next(); await expectTick("setup-mods");
  await demo.getByRole("button", { name: "Back" }).click(); await settle(); await click(T("wizProf-hard")); await next(); await settle();
  /* Hardcore's mods are installed on the Mods step (the files are taken as in the demo's own walk), then LOD later and Go to Home */
  await dev(() => { wizListOf(S.wiz).mods.forEach(m => { MLS().dl["hard:" + m.id] = "ready"; }); render(); }); await settle();
  /* Next goes on to the install list (the hand downloads come first when there are any) */
  const install = demo.getByRole("button", { name: "Install", exact: true });
  for (let i = 0; i < 3 && !(await install.isVisible()); i++) { await next(); await settle(600); }
  await install.click();
  await demo.getByRole("dialog").getByRole("button", { name: "Install", exact: true }).click();
  await (await dwin()).waitForFunction(() => wizModsLeft(S.wiz) === 0 && !(MLS().run && MLS().run.state === "running"), null, { timeout: 30000 });
  await next(); await settle(); /* LOD: later */ await demo.getByRole("button", { name: "Skip", exact: true }).click(); await settle(); await next();
  await expectTick("setup");
  await page.waitForTimeout(300);
  const early = ["setup", "setup-ttw", "setup-mods"];
  for (const id of ids) if (!early.includes(id)) ok(!(await isDone(id)), `step ${id} ticked by setup alone`);

  /* 2 sidebar: one page of each group */
  await showMe("sidebar"); await ringOnTarget("sidebar");
  await click(T("nav-stab")); await settle(); await click(T("nav-mods")); await settle();
  ok(!(await isDone("sidebar")), "sidebar step ticked before the System group was opened");
  await click(T("nav-system")); await expectTick("sidebar");

  /* 3 profile */
  await showMe("profile", "Profiles"); await ringOnTarget("profile");
  await click(T("profile-menu")); await showMe("profile", "Profiles"); await ringOnTarget("profile");
  await click(`${T("profile-pick")}:not([aria-checked="true"])`);
  await expectTick("profile");
  /* back to Hardcore, which has Tale of Two Wastelands and versions that share their LOD */
  await click(T("profile-menu")); await demo.getByRole("menuitemradio", { name: /Hardcore/ }).or(demo.getByRole("menuitem", { name: /Hardcore/ })).first().click(); await settle();

  /* 4 group */
  await showMe("group"); await ringOnTarget("group");
  await click(T("nav-mods"));
  /* the full-width New group row ends under the floating changes bar, which sits at the right: press its left end */
  await click(T("new-group"), { position: { x: 30, y: 6 } }); await demo.locator("#nameIn").fill("Bug fixes"); await showMe("group", "Create group"); await click(T("name-ok"));
  await expectTick("group");

  /* 5 disable and undo: the tick comes only after both */
  await showMe("undo"); await ringOnTarget("undo");
  /* a folded group hides its mods: the tour points at its fold first; open the folded groups until a mod is on show */
  for (let i = 0; i < 6 && !(await shown(`${T("mod-switch")}[aria-checked="true"]`)); i++) {
    if (i === 0) { await showMe("undo"); await ringOnTarget("undo"); }
    await click(`${T("group-fold")}[aria-expanded="false"]`);
  }
  await click(`${T("mod-switch")}[aria-checked="true"]`); await settle();
  ok(!(await isDone("undo")), "undo step ticked after only disabling a mod");
  await showMe("undo", "Undo"); await ringOnTarget("undo");
  await click(T("page-more")); await showMe("undo", "Undo"); await ringOnTarget("undo");
  await click(T("undo"));
  await expectTick("undo");

  /* 6 built into the engine (the group Built in), 7 a TTW DLC, 8 the generated LOD (a row of that group) */
  await showMe("builtin", "Built in"); await ringOnTarget("builtin");
  await click(T("managed-group")); await expectTick("builtin");
  await showMe("ttwdlc"); await ringOnTarget("ttwdlc");
  ok(!(await isDone("ttwdlc")), "the DLC step is not ticked before a DLC is disabled");
  await click(T("ttw-part")); await expectTick("ttwdlc");
  await showMe("genlod", "Generated LOD"); await ringOnTarget("genlod");
  ok(!(await isDone("genlod")), "the generated LOD step is ticked by opening the group alone");
  await click(T("managed-lod-regen")); await expectTick("genlod");
  await click(T("nav-mods")); await settle();

  /* 9 view changes, 10 save a version */
  await showMe("changes", "View changes"); await ringOnTarget("changes");
  ok(!(await isDone("changes")), "the changes step is not ticked by making the change");
  await click(T("changes-view")); await expectTick("changes");
  await showMe("saveversion"); await ringOnTarget("saveversion");
  await click(T("version-create-start")); await demo.locator("#vcIn").fill("Tour version"); await demo.getByRole("button", { name: "Create", exact: true }).click();
  await expectTick("saveversion");

  /* 11 version size, 12 shared LOD, 13 delete an old version (Delete version… sits in a version's More menu) */
  await showMe("vsizes"); await ringOnTarget("vsizes");
  await click(T("nav-vers")); await settle();
  ok(!(await isDone("vsizes")), "the version size step is not ticked by opening the page alone");
  await click(T("sort-size")); await expectTick("vsizes");
  const shared = await dev(() => { const p = P(), v = p.versions.find((x) => vShare(p, x).startsWith("Shared")); return v ? v.id : null; });
  ok(!!shared, "an example version shares its LOD with another one");
  await showMe("vshare", "A shared size"); await ringOnTarget("vshare");
  ok(!(await isDone("vshare")), "the shared LOD step is ticked before a shared size was pointed at");
  await demo.locator(T("shared-size")).first().hover(); await expectTick("vshare");
  await page.mouse.move(0, 0);
  await showMe("vdel"); await ringOnTarget("vdel");
  await click(T("version-more")); await showMe("vdel"); await ringOnTarget("vdel");
  await click(T("version-delete")); await settle();
  ok(!(await isDone("vdel")), "delete step ticked before the version was deleted");
  await showMe("vdel", "Delete"); await ringOnTarget("vdel");
  await click(T("confirm-ok")); await expectTick("vdel");

  /* 14 import a collection, 15 add one from Nexus, 16 enable one, 17 enable all */
  await showMe("collimp", "Open Collections");
  await click(T("nav-colls")); await showMe("collimp", "Import collection…"); await ringOnTarget("collimp");
  await click(T("coll-import"));
  await dev(() => { U.dlg.sel = ML_FILES.findIndex((f) => f.name === "example-list.toml"); render(); });
  await demo.getByRole("button", { name: "Check", exact: true }).click(); await waitText("Nothing has changed yet");
  ok(!(await isDone("collimp")), "import step ticked before the collection was kept");
  await demo.getByRole("button", { name: /^Keep/ }).click(); await expectTick("collimp");
  await showMe("collnx", "Install from Nexus…"); await ringOnTarget("collnx");
  await click(T("page-more")); await showMe("collnx", "Install from Nexus…"); await ringOnTarget("collnx");
  await click(T("nexus-open")); await showMe("collnx", "Install from Nexus…"); await ringOnTarget("collnx");
  await demo.getByRole("button", { name: "Use an example link" }).click(); await showMe("collnx", "Install from Nexus…"); await ringOnTarget("collnx");
  await click(T("nexus-check")); await waitText("Install it as"); await expectTick("collnx");
  await page.keyboard.press("Escape"); await settle();
  await showMe("collone", "Enable"); await ringOnTarget("collone");
  await click(T("coll-beautiful")); await settle();
  await showMe("collone", "Enable"); await ringOnTarget("collone"); /* the open collection is a page with tabs: its mods that are in the profile are on the Installed tab */
  await click(T("tab-in")); await settle();
  /* the profile's collection mods are all turned off, so that enabling one and then all have something to do */
  await dev(() => { const L = mlBeautiful(), c = mlCounts(L, P()); L.mods.forEach((x) => { const pm = c.st.get(x.id) === "present" && mlProfMod(P(), x); if (pm) pm.on = false; }); render(); }); await settle();
  await showMe("collone", "Enable"); await ringOnTarget("collone");
  await click(T("coll-mod-switch")); await expectTick("collone");
  ok(!(await isDone("collall")), "enable all ticked by enabling one mod");
  await showMe("collall", "Enable all"); await ringOnTarget("collall");
  await click(T("coll-enable-all")); await expectTick("collall");

  /* 18 sort */
  await showMe("sort");
  await dev(() => { P().plugins.reverse(); render(); }); await settle(); /* out of order, so the sort has something to do */
  await click(T("nav-load")); await showMe("sort", "Sort…"); await ringOnTarget("sort"); await click(T("sort-go")); await settle(300);
  ok(!(await isDone("sort")), "sort step ticked by the preview alone");
  await showMe("sort", "Apply"); await ringOnTarget("sort");
  await click(T("sort-apply"));
  await expectTick("sort");

  /* 19 LOD */
  await showMe("lod", "Open LOD");
  await click(T("nav-far")); await showMe("lod", "Build LOD"); await ringOnTarget("lod"); await click(T("lod-build"));
  await expectTick("lod");

  /* 20 stability test, 21 benchmark, 22 a result's profile */
  await showMe("stability");
  await click(T("nav-stab")); await showMe("stability", "Run stability test"); await ringOnTarget("stability"); await click(T("stab-run"));
  await expectTick("stability");
  await showMe("bench");
  await click(T("nav-bench")); await showMe("bench", "Run benchmark"); await ringOnTarget("bench"); await click(T("bench-run"));
  await expectTick("bench");
  await showMe("benchpoint", "A result"); await ringOnTarget("benchpoint");
  await click(T("chart-point")); await expectTick("benchpoint");
  await page.keyboard.press("Escape"); await settle(300);

  /* 23 pictures of a location, 24 two sides */
  await showMe("pictures", "Open Side by side");
  await click(T("nav-pics")); await settle();
  ok(!(await isDone("pictures")), "the pictures step is ticked by opening the page alone");
  await showMe("pictures", "A location"); await ringOnTarget("pictures");
  await click(`${T("strip-primm")}`);
  await expectTick("pictures");
  await showMe("picsides", "More actions"); await ringOnTarget("picsides");
  await click(T("page-more")); await click(T("pic-profile-b")); await showMe("picsides", "More actions"); await ringOnTarget("picsides");
  await click(`${T("pic-pick")}:not([aria-checked="true"])`);
  await expectTick("picsides");

  /* 25 to 28 game settings: a change makes an Unsaved settings bar, and Apply saves it */
  await showMe("gamesave");
  await click(T("nav-game")); await settle();
  ok(!(await isDone("gamesave")), "the game settings step is not ticked by opening the page");
  await showMe("gamesave", "Game settings"); await ringOnTarget("gamesave");
  await click(T("game-vsync")); await settle(300);
  ok(!(await isDone("gamesave")), "the game settings step is not ticked before Apply");
  await showMe("gamesave", "Game settings"); await ringOnTarget("gamesave");
  await click(T("game-apply")); await expectTick("gamesave");
  await showMe("windowed", "Windowed"); await ringOnTarget("windowed");
  ok(!(await isDone("windowed")), "the windowed step is not ticked by another setting");
  await click(T("game-win")); await showMe("windowed", "Windowed"); await ringOnTarget("windowed"); await click(T("game-win-option-windowed")); await settle(300);
  ok(!(await isDone("windowed")), "the windowed step is not ticked before Apply");
  await click(T("game-apply")); await expectTick("windowed");
  await showMe("cap", "Frame rate limit"); await ringOnTarget("cap");
  await click(T("game-cap")); await showMe("cap", "Frame rate limit"); await ringOnTarget("cap"); await click(`[data-tour^="game-cap-option-"]:not([aria-selected="true"])`); await settle(300);
  ok(!(await isDone("cap")), "the frame rate step is not ticked before Apply");
  await click(T("game-apply")); await expectTick("cap");
  await showMe("ini", "INI files"); await ringOnTarget("ini");
  ok(!(await isDone("ini")), "the INI step is not ticked by another setting");
  await click(T("game-advanced")); await settle(300);
  ok(!(await isDone("ini")), "the INI step is not ticked by showing the advanced settings");
  await showMe("ini", "INI files"); await ringOnTarget("ini");
  await demo.locator(T("ini-field")).locator("input").first().fill("7"); await settle(300);
  await click(T("game-apply")); await expectTick("ini");

  /* 29 updates, 30 update all */
  await showMe("updates", "Open System");
  await click(T("nav-system"));
  await expectTick("updates");
  await showMe("updateall", "Update all"); await ringOnTarget("updateall");
  ok(!(await isDone("updateall")), "update all ticked by checking for updates");
  await click(T("system-update-all")); await expectTick("updateall");

  /* 31 doctor */
  await showMe("doctor", "Open Doctor");
  await click(T("nav-doctor")); await page.waitForTimeout(300);
  ok(!(await isDone("doctor")), "doctor step ticked by opening the page alone");
  await showMe("doctor", "Run all checks"); await ringOnTarget("doctor");
  await click(T("doctor-run"));
  await expectTick("doctor");
  ok((await page.locator("#count").innerText()) === `${ids.length} of ${ids.length}`, "count shows all steps");
  ok(await page.locator("#finished").isVisible(), "finished note is shown");
  if (shots) await page.screenshot({ path: path.join(shots, "tour-done.png") });

  /* progress survives a reload; Reset clears it and the demo */
  await page.reload(); await page.waitForTimeout(500);
  ok((await page.locator("#count").innerText()) === `${ids.length} of ${ids.length}`, "progress kept after reload");
  await page.locator("#reset").click(); await page.locator("#reset").click();
  /* wait on the condition itself: the demo reloads, and the count must settle at 0 and stay there */
  await page.waitForFunction((n) => document.getElementById("count").textContent === `0 of ${n}`, ids.length);
  await dwin().then((f) => f.waitForFunction(() => window.__raulTour && window.__raulTour.snapshot() && !window.__raulTour.snapshot().wiz));
  await page.waitForTimeout(500);
  ok((await page.locator("#count").innerText()) === `0 of ${ids.length}`, "reset clears progress");
  await dwin().then((f) => f.waitForFunction(() => window.__raulTour && window.__raulTour.snapshot() && !window.__raulTour.snapshot().wiz));
  ok(true, "reset restarts the demo setup");
  if (shots) { await page.waitForTimeout(500); await page.screenshot({ path: path.join(shots, "tour-reset.png") }); }

  console.log(`console errors: ${errors.length}`);
  errors.forEach((e) => bad(e));
  await browser.close(); server.close();
  console.log(problems.length ? `FAILED: ${problems.length} problem(s)` : "site check passed");
  process.exit(problems.length ? 1 : 0);
}
main().catch((e) => { console.error(e); process.exit(2); });
