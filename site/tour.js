// SPDX-License-Identifier: GPL-3.0-only
// The guided tour: watches the demo (the Vue design demo, same origin, in the iframe) and ticks a step when its state shows
// the step was done. It reads the state through the demo's one hook, window.__raulTour.snapshot() (docs/design/demo-vue/src/tour.ts),
// and points at elements by their data-tour attribute. It never changes the demo.
"use strict";
(function () {
  const TOUR_KEY = "rauls-toolbox-tour-1";
  const DEMO_KEY = "rauls-toolbox-state-2";
  const frame = document.getElementById("demo");
  const ring = document.getElementById("ring");

  /* The demo's state as plain data, from the hook the demo offers for this (docs/design/demo-vue/src/tour.ts): the fields
     are named there. Read inside the frame; nothing reaches into the demo's own variables. */
  const snapshot = (w) => (w && w.__raulTour ? w.__raulTour.snapshot() : null);

  /* Steps. done(s, b, m): s is the snapshot now, b the one taken when setup was finished, m scratch memory for steps
     that need a sequence. target(s): what to highlight in the demo, with a label: sel is a list of selectors, the first
     visible match wins, so a list also says "else point at the control that opens it". Every selector is a data-tour
     attribute (set in the demo's components, kept when they are restyled), plus at most a state of the element. */
  const tour = (name) => `[data-tour="${name}"]`;
  const nav = (page, label) => ({ sel: tour(`nav-${page}`), label });
  const onPage = (s, page, label) => (s.page === page ? null : nav(page, label || "Open this page"));
  const cnt = (x) => (x ? x.split(",").length : 0);
  /* a step for something that is only on screen for a moment: remember that it was seen after setup */
  const seen = (test) => ({ track: (s, b, m) => { if (s.wiz && test(s, b)) m.d = true; }, done: (s, b, m) => m.d === true });

  /* a count that rose since the last look (deleting a version removes its results, so a fixed starting count would not do) */
  const grew = (key) => ({ track: (s, b, m) => { if (s.wiz && m.last !== undefined && s[key] > m.last) m.d = true; m.last = s[key]; }, done: (s, b, m) => m.d === true });

  const STEPS = [
    {
      group: "Set up", id: "setup", title: "Finish setup",
      text: "The demo starts with the setup wizard. Go through its steps with the main button under each step: Start, then Next. Each step takes a few seconds. You can skip Tale of Two Wastelands.",
      done: (s) => s.wiz,
      target: (s) => (s.wiz ? null : { sel: tour("setup-next"), label: "" }),
    },
    {
      group: "Set up", id: "setup-ttw", title: "Install Tale of Two Wastelands in setup",
      text: "On the Tale of Two Wastelands step Raul finds the installer file in your Downloads folder by itself. Press Install on the Tale of Two Wastelands row and wait a few seconds.",
      done: (s) => s.wizTtw === "added",
      target: (s) => (s.wiz ? null : { sel: `${tour("ttw-install")}:not(:disabled)`, label: "Install TTW" }),
    },
    {
      group: "Set up", id: "setup-mods", title: "Install a profile's mods in setup",
      text: "On the profile step pick Beautiful. Setup then gets a Mods step, as it does for Vanilla+, Hardcore and an imported collection: it takes your Nexus key (Premium downloads for you) and installs the mods in order. Go on to the Mods step, then go back if you like.",
      done: (s) => s.wizMods,
      target: (s) => (s.wiz ? null : { sel: tour("wizProf-beaut"), label: "Beautiful" }),
    },
    {
      group: "Find your way", id: "sidebar", title: "Walk the sidebar",
      text: "The sidebar has three groups: Play, Mods and System. Open a page from each group.",
      track: (s, b, m) => { if (!s.wiz) return; const g = { home: "play", bench: "play", stab: "play", game: "play", system: "sys", doctor: "sys", settings: "sys" }[s.page] || "mods"; m[g] = true; },
      done: (s, b, m) => m.play === true && m.mods === true && m.sys === true,
      target: (s, b, m) => (!m.play ? nav("stab", "Stability tests") : !m.mods ? nav("mods", "Installed") : nav("system", "System")),
    },
    {
      group: "Find your way", id: "profile", title: "Switch profile",
      text: "A profile is a whole setup: mods, load order and LOD. Open the profile menu at the top and pick another one.",
      done: (s, b) => s.wiz && s.active !== b.active,
      target: () => ({ sel: [`${tour("profile-pick")}:not([aria-checked="true"])`, tour("profile-menu")], label: "Profiles" }),
    },
    {
      group: "Installed", id: "group", title: "Add a mod group",
      text: "Groups keep a long list of mods tidy. On Installed, press New group, type a name and press Create group.",
      done: (s, b) => s.wiz && s.groups.some((g) => !b.groups.includes(g)),
      target: (s) => {
        if (s.dlg === "name") return { sel: tour("name-ok"), label: "Create group" };
        return onPage(s, "mods", "Open Installed") || { sel: tour("new-group"), label: "New group" };
      },
    },
    {
      group: "Installed", id: "undo", title: "Disable a mod, then undo",
      text: "On Installed, disable a mod with its switch. Then open More actions (the three dots at the top right) and press Undo to enable it again.",
      done: (s, b, m) => m.undoDone === true,
      track: (s, b, m) => {
        if (!s.wiz) return;
        if (m.pid !== s.pid) { m.pid = s.pid; m.phase = 0; m.last = s.on; return; }
        if (m.phase !== 1 && s.on !== m.last && cnt(s.on) < cnt(m.last) && s.page === "mods") { m.phase = 1; m.orig = m.last; }
        else if (m.phase === 1 && s.on === m.orig) m.undoDone = true;
        m.last = s.on;
      },
      target: (s, b, m) => {
        if (m.phase === 1) return { sel: [tour("undo"), tour("page-more")], label: "Undo" };
        return onPage(s, "mods", "Open Installed") || { sel: [`${tour("mod-switch")}[aria-checked="true"]`, tour("group-fold")], label: "Disable" };
      },
    },
    {
      group: "Installed", id: "builtin", title: "See what is built into the engine",
      text: "On Installed, open the group Built in. It lists the script extenders and fixes that are always enabled, so you have nothing to install.",
      ...seen((s) => s.managed && s.page === "mods"),
      target: (s) => onPage(s, "mods", "Open Installed") || { sel: tour("managed-group"), label: "Built in" },
    },
    {
      group: "Installed", id: "ttwdlc", title: "Disable one Tale of Two Wastelands DLC",
      text: "The Tale of Two Wastelands group lists its Fallout 3 DLC. Disable one, for example The Pitt; its plugins go with it. This needs TTW to be installed.",
      done: (s, b) => s.wiz && s.ttwp !== b.ttwp,
      target: (s) => onPage(s, "mods", "Open Installed") || { sel: tour("ttw-part"), label: "A DLC" },
    },
    {
      group: "Installed", id: "genlod", title: "Find the generated LOD on Installed",
      text: "The group Built in also holds the generated LOD, as a row called LOD with the profile's name: when it was made and its quality. Press the refresh icon on that row to go and regenerate it on the LOD page.",
      ...seen((s) => s.lodRegen),
      target: (s) => onPage(s, "mods", "Open Installed") || { sel: [tour("managed-lod-regen"), tour("managed-group")], label: "Generated LOD" },
    },
    {
      group: "Changes and versions", id: "changes", title: "Review your changes",
      text: "Any change shows a bar: Unsaved changes. Make a change (disable a mod or a DLC) and press View changes to see before and after.",
      ...seen((s) => s.dlg === "changes"),
      target: (s) => (s.pending ? { sel: tour("changes-view"), label: "View changes" } : onPage(s, "mods", "Open Installed") || { sel: tour("mod-switch"), label: "Disable" }),
    },
    {
      group: "Changes and versions", id: "saveversion", title: "Save a version",
      text: "A version is made only when you save. In View changes press Create new version…, name it and save.",
      track: (s, b, m) => { if (m.last !== undefined && s.vers > m.last && s.wiz) m.d = true; m.last = s.vers; },
      done: (s, b, m) => m.d === true,
      target: (s) => (s.dlg === "changes" ? { sel: tour("version-create-start"), label: "Create new version…" } : { sel: tour("changes-view"), label: "View changes" }),
    },
    {
      group: "Changes and versions", id: "vsizes", title: "See what a version takes on disk",
      text: "Open Versions. Every version shows its size, its latest benchmark and whether it was tested. Press Size in the column header to put the versions that take the most room first.",
      ...seen((s) => s.versSort === "size" && s.page === "vers"),
      target: (s) => onPage(s, "vers", "Open Versions") || { sel: tour("sort-size"), label: "Size" },
    },
    {
      group: "Changes and versions", id: "vshare", title: "See a version that shares its LOD",
      text: "Versions with the same mods and settings reuse one LOD build. Switch to Hardcore and point at the size of a version that shares it: the tip says which other version uses the same LOD, and that it counts once in the total.",
      ...seen((s) => s.vshare && s.page === "vers"),
      target: (s) => onPage(s, "vers", "Open Versions") || { sel: tour("shared-size"), label: "A shared size" },
    },
    {
      group: "Changes and versions", id: "vdel", title: "Delete an old version",
      text: "On Versions open the More menu (the three dots) of an older version and pick Delete version…. The dialog says what it frees and what stays because another version uses it.",
      track: (s, b, m) => { if (m.last !== undefined && s.vers < m.last && s.wiz) m.d = true; m.last = s.vers; },
      done: (s, b, m) => m.d === true,
      target: (s) => (s.dlg === "confirm" ? { sel: tour("confirm-ok"), label: "Delete" } : onPage(s, "vers", "Open Versions") || { sel: [tour("version-delete"), tour("version-more")], label: "More" }),
    },
    {
      group: "Collections", id: "collimp", title: "Import a collection from a file",
      text: "On Collections press Import collection…, pick a file and look at the preview. Nothing changes until you keep it.",
      done: (s, b) => s.wiz && s.mine > b.mine,
      target: (s) => onPage(s, "colls", "Open Collections") || { sel: tour("coll-import"), label: "Import collection…" },
    },
    {
      group: "Collections", id: "collnx", title: "Add a collection from Nexus",
      text: "Open the More actions menu at the top right of Collections and pick Install from Nexus…, paste a collection link (there is a sample) and check it. Raul shows what it found and offers to install it as a new profile.",
      ...seen((s, b) => (s.dlgK === "nxc" && s.dlgStep === "preview") || s.nxc > b.nxc),
      target: (s) => onPage(s, "colls", "Open Collections") || { sel: [tour("nexus-check"), tour("nexus-open"), tour("page-more")], label: "Install from Nexus…" },
    },
    {
      group: "Collections", id: "collone", title: "Enable one collection mod for this profile",
      text: "Open the Beautiful collection and its Installed tab. A mod you already have shows a switch: turn it on to enable that mod in the current profile.",
      track: (s, b, m) => { if (m.pid !== s.pid) { m.pid = s.pid; m.last = cnt(s.on); return; } const n = cnt(s.on); if (s.wiz && s.page === "colls" && n === m.last + 1) m.d = true; m.last = n; },
      done: (s, b, m) => m.d === true,
      target: (s) => onPage(s, "colls", "Open Collections") || { sel: [tour("coll-mod-switch"), tour("coll-group-fold"), tour("tab-in"), tour("coll-beautiful")], label: "Enable" },
    },
    {
      group: "Collections", id: "collall", title: "Enable all of a collection for this profile",
      text: "On the Installed tab of the open collection press Enable all (with the number of mods it will turn on). Every mod of the collection you have is enabled at once.",
      track: (s, b, m) => { if (m.pid !== s.pid) { m.pid = s.pid; m.last = cnt(s.on); return; } const n = cnt(s.on); if (s.wiz && s.page === "colls" && n > m.last + 1) m.d = true; m.last = n; },
      done: (s, b, m) => m.d === true,
      target: (s) => onPage(s, "colls", "Open Collections") || { sel: [tour("coll-enable-all"), tour("tab-in"), tour("coll-beautiful")], label: "Enable all" },
    },
    {
      group: "Load order and LOD", id: "sort", title: "Sort the load order",
      text: "On Load order, press Sort… to see every move first, then Apply. The Hardcore profile starts out of order; the others may already be sorted.",
      done: (s, b) => s.wiz && s.sorted > b.sorted,
      target: (s) => onPage(s, "load", "Open Load order") || (s.preview ? { sel: `${tour("sort-apply")}:not(:disabled)`, label: "Apply" } : { sel: tour("sort-go"), label: "Sort…" }),
    },
    {
      group: "Load order and LOD", id: "lod", title: "Build LOD",
      text: "LOD is what you see in the distance. Open the LOD page and press Build LOD (or Rebuild). The demo takes about nine seconds.",
      done: (s, b) => s.wiz && s.builtAt > b.builtAt,
      target: (s) => onPage(s, "far", "Open LOD") || { sel: tour("lod-build"), label: "Build LOD" },
    },
    {
      group: "Test your setup", id: "stability", title: "Run a stability test",
      text: "Open Stability tests and press Run (the arrow beside it chooses the Rapid or the Extended test). It loads every place in the real app; the demo fakes it in nine seconds.",
      ...grew("stab"),
      target: (s) => onPage(s, "stab", "Open Stability tests") || { sel: tour("stab-run"), label: "Run stability test" },
    },
    {
      group: "Test your setup", id: "bench", title: "Run a benchmark",
      text: "Open Benchmarks and press Run benchmark. It measures how smooth the game runs with this version of your setup.",
      ...grew("bench"),
      target: (s) => onPage(s, "bench", "Open Benchmarks") || { sel: tour("bench-run"), label: "Run benchmark" },
    },
    {
      group: "Test your setup", id: "benchpoint", title: "See which profile a result belongs to",
      text: "On the Benchmarks chart, hover or click a point. It names the profile and the version, and you can inspect that version or go back to it.",
      ...seen((s) => s.menuId === "pt" && s.page === "bench"),
      target: (s) => onPage(s, "bench", "Open Benchmarks") || { sel: tour("chart-point"), label: "A result" },
    },
    {
      group: "Test your setup", id: "pictures", title: "Compare location pictures",
      text: "Open Side by side. The pictures show the same spot in two versions. Pick another location with the chips above the pictures, for example Primm.",
      done: (s, b, m) => m.placed === true,
      track: (s, b, m) => { if (s.wiz && s.page === "pics" && s.picPlace !== b.picPlace) m.placed = true; },
      target: (s) => onPage(s, "pics", "Open Side by side") || { sel: '[data-tour^="strip-"][aria-selected="false"]', label: "A location" },
    },
    {
      group: "Test your setup", id: "picsides", title: "Compare two profiles or versions",
      text: "Each side of Side by side picks its own profile and version. Open the More actions menu, choose Profile of B… and pick another profile.",
      done: (s, b) => s.wiz && s.picAB !== b.picAB,
      target: (s) => onPage(s, "pics", "Open Side by side") || { sel: [`${tour("pic-pick")}:not([aria-checked="true"])`, tour("pic-profile-b"), tour("page-more")], label: "More actions" },
    },
    {
      group: "Game settings", id: "gamesave", title: "Change a game setting and save it",
      text: "Open Game settings, change an option (for example V-sync) and press Apply in the bar that appears. Game settings are the same for every profile and are not part of a version.",
      done: (s) => s.wiz && s.gsChanged,
      target: (s) => onPage(s, "game", "Open Game settings") || { sel: [`${tour("game-apply")}:not(:disabled)`, tour("game-vsync")], label: "Game settings" },
    },
    {
      group: "Game settings", id: "windowed", title: "Play in a window",
      text: "In Display set Window mode to Windowed: open the list, or step through it with the arrows. Fullscreen and Borderless are the other two. Press Apply.",
      done: (s) => s.wiz && s.gsWin === "Windowed",
      target: (s) => onPage(s, "game", "Open Game settings") || { sel: [`${tour("game-apply")}:not(:disabled)`, tour("game-win-option-windowed"), tour("game-win")], label: "Windowed" },
    },
    {
      group: "Game settings", id: "cap", title: "Set a frame rate limit",
      text: "Open Frame rate limit and pick another value, for example 90, or Off for no limit. Press Apply.",
      done: (s) => s.wiz && s.gsCapSet,
      target: (s) => onPage(s, "game", "Open Game settings") || { sel: [`${tour("game-apply")}:not(:disabled)`, `[data-tour^="game-cap-option-"]:not([aria-selected="true"])`, tour("game-cap")], label: "Frame rate limit" },
    },
    {
      group: "Game settings", id: "ini", title: "Edit a line in the INI file",
      text: "Press Show advanced settings. The INI files are listed there; a line that an option controls is dimmed, with a link back to the option, and a line that no option controls can be edited. Change one, for example uGridsToLoad, and press Apply.",
      done: (s) => s.wiz && s.gsIni > 0,
      target: (s) => onPage(s, "game", "Open Game settings") || { sel: [`${tour("game-apply")}:not(:disabled)`, tour("ini-field"), tour("game-advanced")], label: "INI files" },
    },
    {
      group: "Updates and health", id: "updates", title: "Check for updates",
      text: "Open System. It checks for updates by itself; you can also press Check again.",
      done: (s, b) => s.wiz && s.lastCheck > b.lastCheck,
      target: (s) => onPage(s, "system", "Open System") || { sel: [tour("system-check"), tour("page-more")], label: "Check again" },
    },
    {
      group: "Updates and health", id: "updateall", title: "Update everything at once",
      text: "System lists the Toolbox and the engine with what each updates to. Update all runs both updates together.",
      done: (s, b) => s.wiz && s.tbVer !== b.tbVer && s.engine !== b.engine,
      target: (s) => onPage(s, "system", "Open System") || { sel: `${tour("system-update-all")}:not(:disabled)`, label: "Update all" },
    },
    {
      group: "Updates and health", id: "doctor", title: "Open Doctor",
      text: "Doctor runs every check on your setup in one go. Open it and press Run all checks.",
      done: (s, b) => s.wiz && s.docRun > b.docRun,
      target: (s) => onPage(s, "doctor", "Open Doctor") || { sel: tour("doctor-run"), label: "Run all checks" },
    },
  ];

  /* ---- stored progress ---- */
  let saved = { done: {}, base: null };
  try { const raw = localStorage.getItem(TOUR_KEY); if (raw) saved = Object.assign(saved, JSON.parse(raw)); } catch (e) { /* storage blocked: progress lasts until reload */ }
  const memory = {}; STEPS.forEach((st) => { memory[st.id] = {}; });
  const save = () => { try { localStorage.setItem(TOUR_KEY, JSON.stringify(saved)); } catch (e) { /* ignore */ } };

  /* ---- panel ---- */
  const list = document.getElementById("steps");
  let open = null, shown = null, resetTimer = 0, reloading = false;
  let lastGroup = null;
  const items = STEPS.map((st, i) => {
    if (st.group !== lastGroup) { lastGroup = st.group; const h = document.createElement("li"); h.className = "grp"; h.textContent = st.group; list.appendChild(h); }
    const li = document.createElement("li");
    li.className = "step"; li.dataset.step = st.id; li.dataset.done = "false";
    li.innerHTML = `<button type="button" class="head" aria-expanded="false"><span class="tick" aria-hidden="true"></span><span class="t"></span></button>
      <div class="body" hidden><p></p><button type="button" class="btn sm primary show">Show me</button></div>`;
    li.querySelector(".t").textContent = `${i + 1}. ${st.title}`;
    li.querySelector("p").textContent = st.text;
    li.querySelector(".head").addEventListener("click", () => { open = open === st.id ? null : st.id; render(); });
    li.querySelector(".show").addEventListener("click", () => { shown = st.id; open = st.id; render(); place(); });
    list.appendChild(li);
    return li;
  });

  function currentId() { const st = STEPS.find((x) => !saved.done[x.id]); return st ? st.id : null; }

  function render() {
    const cur = currentId();
    if (open === null && cur) open = cur;
    let n = 0;
    STEPS.forEach((st, i) => {
      const li = items[i], done = !!saved.done[st.id];
      if (done) n++;
      li.dataset.done = String(done);
      li.classList.toggle("cur", st.id === cur);
      li.querySelector(".tick").textContent = done ? "✓" : "";
      const head = li.querySelector(".head");
      head.setAttribute("aria-expanded", String(open === st.id));
      head.setAttribute("aria-label", `${st.title}${done ? ", done" : ""}`);
      li.querySelector(".body").hidden = open !== st.id;
    });
    document.getElementById("count").textContent = `${n} of ${STEPS.length}`;
    document.getElementById("barfill").style.width = `${(100 * n) / STEPS.length}%`;
    document.getElementById("finished").hidden = n < STEPS.length;
  }

  /* ---- watching the demo ---- */
  function read() {
    try {
      const w = frame.contentWindow;
      if (!w || !w.document || w.document.readyState === "loading") return null;
      return { w, snap: snapshot(w) };
    } catch (e) { return null; }
  }

  function poll() {
    if (reloading) return; /* the demo still on screen is the one Reset just cleared; its state would tick "Finish setup" again */
    const r = read();
    if (!r || !r.snap) return;
    const s = r.snap;
    if (!s.wiz) saved.base = null; /* counters start from the end of setup, so the wizard's own work does not count */
    else if (!saved.base) { saved.base = s; save(); }
    const b = saved.base || s;
    let changed = false;
    STEPS.forEach((st) => {
      if (st.track) st.track(s, b, memory[st.id]);
      if (!saved.done[st.id] && st.done(s, b, memory[st.id])) { saved.done[st.id] = true; changed = true; if (shown === st.id) shown = null; if (open === st.id) open = null; }
    });
    if (changed) { save(); render(); }
    place(r, s, b);
  }

  /* ---- highlight: a ring in this page over the demo's element ---- */
  let lastSel = null;
  function place(r, s, b) {
    if (!shown) { ring.style.display = "none"; lastSel = null; return; }
    r = r || read(); if (!r || !r.snap) return;
    s = s || r.snap; b = b || saved.base || s;
    const st = STEPS.find((x) => x.id === shown);
    const t = st && st.target(s, b, memory[st.id]);
    const doc = r.w.document;
    let el = null, hit = "";
    if (t) for (const q of [].concat(t.sel)) { for (const e of doc.querySelectorAll(q)) { const bb = e.getBoundingClientRect(); if (bb.width > 0 && bb.height > 0) { el = e; hit = q; break; } } if (el) break; }
    if (!el) { ring.style.display = "none"; return; }
    /* scroll to it when the selector that matches changes (the list lets the ring move on to the next control, which can be far down the page) */
    if (hit !== lastSel) { lastSel = hit; try { el.scrollIntoView({ block: "center", inline: "nearest" }); } catch (e) { /* ignore */ } }
    const bb = el.getBoundingClientRect(), fb = frame.getBoundingClientRect(), sb = frame.parentElement.getBoundingClientRect();
    const x = fb.left - sb.left + bb.left - 4, y = fb.top - sb.top + bb.top - 4;
    ring.style.display = "block"; ring.style.left = `${x}px`; ring.style.top = `${y}px`; ring.style.width = `${bb.width + 8}px`; ring.style.height = `${bb.height + 8}px`;
    ring.dataset.target = t.label || (el.textContent || "").trim().slice(0, 30);
  }

  document.getElementById("hide").addEventListener("click", () => { shown = null; place(); });
  const resetBtn = document.getElementById("reset");
  resetBtn.addEventListener("click", () => {
    if (!resetTimer) { resetBtn.textContent = "Click again to reset"; resetTimer = setTimeout(() => { resetTimer = 0; resetBtn.textContent = "Reset"; }, 3000); return; }
    clearTimeout(resetTimer); resetTimer = 0; resetBtn.textContent = "Reset";
    saved = { done: {}, base: null }; STEPS.forEach((st) => { memory[st.id] = {}; });
    try { localStorage.removeItem(TOUR_KEY); localStorage.removeItem(DEMO_KEY); } catch (e) { /* ignore */ }
    shown = null; open = null; render(); place();
    reloading = true; frame.addEventListener("load", () => { reloading = false; }, { once: true });
    try { frame.contentWindow.location.reload(); } catch (e) { frame.src = frame.src; }
  });

  render();
  setInterval(poll, 150);
  window.addEventListener("resize", () => place());
  window.__tour = { steps: STEPS.map((x) => x.id), snapshot: () => { const r = read(); return r && r.snap; } };
})();
