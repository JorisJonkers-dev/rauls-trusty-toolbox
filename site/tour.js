// SPDX-License-Identifier: GPL-3.0-only
// The guided tour: watches the demo (same origin, in the iframe) and ticks a step when its state shows the step was done.
// The demo keeps its state in the globals S (stored) and U (screen) and in localStorage; it is never changed.
"use strict";
(function () {
  const TOUR_KEY = "rauls-toolbox-tour-1";
  const DEMO_KEY = "rauls-toolbox-state-2";
  const frame = document.getElementById("demo");
  const ring = document.getElementById("ring");

  /* One read of the demo's state, as plain data. Runs inside the iframe, where S, U, J and P() are in scope. */
  const SNAP = `(() => {
    if (typeof S === "undefined" || !S || typeof U === "undefined") return null;
    const p = P();
    const sum = f => S.profiles.reduce((n, x) => n + f(x), 0);
    const gs = S.g.gs || null, gsDefault = { res: "1920 × 1080", cap: "60", up: "Off", look: "Original", vsync: true };
    /* two things the demo does not keep in its state: a size tip about a shared LOD was pointed at, and the LOD row's regenerate button was pressed */
    if (!window.__tourShare) { window.__tourShare = { seen: false, regen: false }; document.addEventListener("mouseover", (e) => { const t = e.target && e.target.closest && e.target.closest("[title^='Shared']"); if (t) window.__tourShare.seen = true; }, true); document.addEventListener("click", (e) => { const t = e.target && e.target.closest && e.target.closest(".g-managed [data-act='nav'][data-arg='far']"); if (t) window.__tourShare.regen = true; }, true); }
    const mine = (S.g.ml && S.g.ml.mine) || [];
    return {
      wiz: !!S.wiz.done, wizTtw: S.wiz.ttw || null, wizMods: S.wiz.step >= 6 && typeof wizHasMods === "function" && wizHasMods(S.wiz),
      page: U.page, active: S.active, pid: p.id, menu: !!U.menu, menuId: U.menu ? U.menu.id : null,
      dlg: U.dlg ? U.dlg.t : null, dlgK: U.dlg ? (U.dlg.k || null) : null, dlgStep: U.dlg ? (U.dlg.step || null) : null,
      groups: p.groups.map(g => g.id), on: p.mods.filter(m => m.on).map(m => m.id).join(","), pending: !!p.pending,
      sorted: sum(x => x.events.filter(e => e.label === "Load order sorted").length),
      builtAt: Math.max(0, ...S.profiles.map(x => (x.far.built && x.far.built.t) || 0)),
      stab: sum(x => x.stab.length), bench: sum(x => x.bench.length), picPlace: U.picPlace || null, preview: !!U.sortPrev,
      managed: !!U.secs.managed, lodRegen: window.__tourShare.regen, ttwp: S.profiles.map(x => JSON.stringify(x.ttwParts || {})).join("|"),
      versSort: fbGet("vers", { s: "t", d: "desc" }).s, vshare: window.__tourShare.seen, vers: sum(x => x.versions.length),
      mine: mine.filter(l => !l.nexus).length, nxc: mine.filter(l => l.nexus).length,
      picAB: JSON.stringify([U.picA, U.picB]),
      gsChanged: !!gs && JSON.stringify(gs) !== JSON.stringify(gsDefault), gsWin: gs ? gs.win || null : null,
      gsCapSet: !!gs && gs.cap !== undefined && String(gs.cap) !== gsDefault.cap,
      gsIni: (gs && gs.ini ? Object.keys(gs.ini).length : 0) + (gs && gs.raw ? Object.keys(gs.raw).length : 0),
      lastCheck: S.g.lastCheck || 0, docRun: S.g.docRun || 0, tbVer: S.g.tbVer, engine: S.g.engine
    };
  })()`;

  /* Steps. done(s, b, m): s is the snapshot now, b the one taken when setup was finished, m scratch memory for steps
     that need a sequence. target(s): the selector to highlight in the demo (the first visible match wins), with a label. */
  const nav = (page, label) => ({ sel: `.side [data-act="nav"][data-arg="${page}"]`, label });
  const onPage = (s, page, label) => (s.page === page ? null : nav(page, label || "Open this page"));
  const cnt = (x) => (x ? x.split(",").length : 0);
  /* a step for something that is only on screen for a moment: remember that it was seen after setup */
  const seen = (test) => ({ track: (s, b, m) => { if (s.wiz && test(s, b)) m.d = true; }, done: (s, b, m) => m.d === true });

  /* a count that rose since the last look (deleting a version removes its results, so a fixed starting count would not do) */
  const grew = (key) => ({ track: (s, b, m) => { if (s.wiz && m.last !== undefined && s[key] > m.last) m.d = true; m.last = s[key]; }, done: (s, b, m) => m.d === true });

  const STEPS = [
    {
      group: "Set up", id: "setup", title: "Finish setup",
      text: "The demo starts with the setup wizard. Go through its steps with the main button at the bottom right. Each step takes a few seconds. You can skip Tale of Two Wastelands.",
      done: (s) => s.wiz,
      target: (s) => (s.wiz ? null : { sel: ".abar .btn.primary:not(:disabled), .abar .btn:not(:disabled):not([data-act='wizBack'])", label: "" }),
    },
    {
      group: "Set up", id: "setup-ttw", title: "Install Tale of Two Wastelands in setup",
      text: "On the Tale of Two Wastelands step Raul finds the installer file in your Downloads folder by itself. Press Install TTW and wait a few seconds.",
      done: (s) => s.wizTtw === "added",
      target: (s) => (s.wiz ? null : { sel: '[data-act="wizTtw"][data-arg="add"]:not(:disabled)', label: "Install TTW" }),
    },
    {
      group: "Set up", id: "setup-mods", title: "Install a profile's mods in setup",
      text: "On the profile step pick Beautiful. Setup then gets a Mods step, as it does for Vanilla+, Hardcore and an imported collection: it takes your Nexus key (Premium downloads for you) and installs the mods in order. Go on to the Mods step, then go back if you like.",
      done: (s) => s.wizMods,
      target: (s) => (s.wiz ? null : { sel: '[data-act="wizProf"][data-arg="beaut"]', label: "Beautiful" }),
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
      target: (s) => (s.menu ? { sel: `.menu [data-act="profSwitch"]:not([data-arg="${s.active}"])`, label: "Pick one" } : { sel: '[data-k="profMenu:top"]', label: "Profiles" }),
    },
    {
      group: "Installed", id: "group", title: "Add a mod group",
      text: "Groups keep a long list of mods tidy. On Installed, press New group, type a name and press Create group.",
      done: (s, b) => s.wiz && s.groups.some((g) => !b.groups.includes(g)),
      target: (s) => {
        if (s.dlg === "name") return { sel: '[data-act="nameOk"]', label: "Create group" };
        return onPage(s, "mods", "Open Installed") || { sel: '[data-act="newGroup"]', label: "New group" };
      },
    },
    {
      group: "Installed", id: "undo", title: "Disable a mod, then undo",
      text: "On Installed, disable a mod with its tick box. Then press Undo (above the list) to enable it again.",
      done: (s, b, m) => m.undoDone === true,
      track: (s, b, m) => {
        if (!s.wiz) return;
        if (m.pid !== s.pid) { m.pid = s.pid; m.phase = 0; m.last = s.on; return; }
        if (m.phase !== 1 && s.on !== m.last && cnt(s.on) < cnt(m.last) && s.page === "mods") { m.phase = 1; m.orig = m.last; }
        else if (m.phase === 1 && s.on === m.orig) m.undoDone = true;
        m.last = s.on;
      },
      target: (s, b, m) => {
        if (m.phase === 1) return { sel: '[data-act="undo"]', label: "Undo" };
        return onPage(s, "mods", "Open Installed") || { sel: 'button.sw[data-act="modToggle"][aria-checked="true"], [data-act="grpFold"]', label: "Disable" };
      },
    },
    {
      group: "Installed", id: "builtin", title: "See what is built into the engine",
      text: "On Installed, open the group Managed by the Toolbox. Its Engine row says how many plugins are built in: script extenders and fixes that are always enabled, so you have nothing to install.",
      ...seen((s) => s.managed && s.page === "mods"),
      target: (s) => onPage(s, "mods", "Open Installed") || { sel: '[data-act="sec"][data-arg="managed"]', label: "Managed by the Toolbox" },
    },
    {
      group: "Installed", id: "ttwdlc", title: "Disable one Tale of Two Wastelands DLC",
      text: "The Tale of Two Wastelands group lists its Fallout 3 DLC. Disable one, for example The Pitt; its plugins go with it. This needs TTW to be installed.",
      done: (s, b) => s.wiz && s.ttwp !== b.ttwp,
      target: (s) => onPage(s, "mods", "Open Installed") || { sel: '[data-act="ttwPart"]', label: "A DLC" },
    },
    {
      group: "Installed", id: "genlod", title: "Find the generated LOD on Installed",
      text: "The group Managed by the Toolbox also holds the generated LOD, as a row called LOD with the profile's name: when it was made and its quality. Press the refresh icon on that row to go and regenerate it on the LOD page.",
      ...seen((s) => s.lodRegen),
      target: (s) => onPage(s, "mods", "Open Installed") || (s.managed ? { sel: '.g-managed [data-act="nav"][data-arg="far"]', label: "Generated LOD" } : { sel: '[data-act="sec"][data-arg="managed"]', label: "Managed by the Toolbox" }),
    },
    {
      group: "Changes and versions", id: "changes", title: "Review your changes",
      text: "Any change shows a bar: You have unsaved changes. Make a change (disable a mod or a DLC) and press View changes to see before and after.",
      ...seen((s) => s.dlg === "changes"),
      target: (s) => (s.pending ? { sel: '[data-act="vChanges"]', label: "View changes" } : onPage(s, "mods", "Open Installed") || { sel: 'button.sw[data-act="modToggle"]', label: "Disable" }),
    },
    {
      group: "Changes and versions", id: "saveversion", title: "Save a version",
      text: "A version is made only when you save. In View changes press Create new version…, name it and save.",
      track: (s, b, m) => { if (m.last !== undefined && s.vers > m.last && s.wiz) m.d = true; m.last = s.vers; },
      done: (s, b, m) => m.d === true,
      target: (s) => (s.dlg === "changes" ? { sel: '[data-act="vCreateStart"]', label: "Create new version…" } : { sel: '[data-act="vChanges"]', label: "View changes" }),
    },
    {
      group: "Changes and versions", id: "vsizes", title: "See what a version takes on disk",
      text: "Open Versions. Every version shows its size, its latest benchmark and whether it was tested. Press Size in the column header to put the versions that take the most room first.",
      ...seen((s) => s.versSort === "size" && s.page === "vers"),
      target: (s) => onPage(s, "vers", "Open Versions") || { sel: '[data-act="fbSort"][data-arg="vers|size"]', label: "Size" },
    },
    {
      group: "Changes and versions", id: "vshare", title: "See a version that shares its LOD",
      text: "Versions with the same mods and settings reuse one LOD build. Switch to Hardcore and point at the size of a version that shares it: the tip says which other version uses the same LOD, and that it counts once in the total.",
      ...seen((s) => s.vshare && s.page === "vers"),
      target: (s) => onPage(s, "vers", "Open Versions") || { sel: '[title^="Shared"]', label: "A shared size" },
    },
    {
      group: "Changes and versions", id: "vdel", title: "Delete an old version",
      text: "On Versions open the More menu (the three dots) of an older version and pick Delete version…. The dialog says what it frees and what stays because another version uses it.",
      track: (s, b, m) => { if (m.last !== undefined && s.vers < m.last && s.wiz) m.d = true; m.last = s.vers; },
      done: (s, b, m) => m.d === true,
      target: (s) => (s.dlg === "confirm" ? { sel: '[data-k="dlgok"]', label: "Delete" } : onPage(s, "vers", "Open Versions") || (s.menu ? { sel: '.menu [data-act="vDelete"]', label: "Delete version…" } : { sel: '[data-act="pmenu"][data-arg^="vm:"]', label: "More" })),
    },
    {
      group: "Collections", id: "collimp", title: "Import a collection from a file",
      text: "On Collections press Import collection…, pick a file and look at the preview. Nothing changes until you keep it.",
      done: (s, b) => s.wiz && s.mine > b.mine,
      target: (s) => onPage(s, "colls", "Open Collections") || { sel: '[data-act="mlImport"]', label: "Import collection…" },
    },
    {
      group: "Collections", id: "collnx", title: "Add a collection from Nexus",
      text: "Open the More actions menu at the top right of Collections and pick Install from Nexus…, paste a collection link (there is a sample) and check it. Raul shows what it found and offers to install it as a new profile.",
      ...seen((s, b) => (s.dlgK === "nxc" && s.dlgStep === "preview") || s.nxc > b.nxc),
      target: (s) => onPage(s, "colls", "Open Collections") || (s.dlgK === "nxc" ? { sel: '[data-act="nxcCheck"]', label: "Check" } : s.menu ? { sel: '.menu [data-act="nxcOpen"]', label: "Install from Nexus…" } : { sel: '[data-act="pmenu"][data-arg="x"]', label: "More actions" }),
    },
    {
      group: "Collections", id: "collone", title: "Enable one collection mod for this profile",
      text: "Open the Beautiful collection and its Installed tab. A mod you already have shows a switch: turn it on to enable that mod in the current profile.",
      track: (s, b, m) => { if (m.pid !== s.pid) { m.pid = s.pid; m.last = cnt(s.on); return; } const n = cnt(s.on); if (s.wiz && s.page === "colls" && n === m.last + 1) m.d = true; m.last = n; },
      done: (s, b, m) => m.d === true,
      target: (s) => onPage(s, "colls", "Open Collections") || { sel: ['[data-act="mlModToggle"]', '[data-act="mlFold"]', '[data-act="mlTab"][data-arg="in"]', '[data-act="mlOpen"][data-arg="beautiful"]'], label: "Enable" },
    },
    {
      group: "Collections", id: "collall", title: "Enable all of a collection for this profile",
      text: "On the Installed tab of the open collection press Enable all (with the number of mods it will turn on). Every mod of the collection you have is enabled at once.",
      track: (s, b, m) => { if (m.pid !== s.pid) { m.pid = s.pid; m.last = cnt(s.on); return; } const n = cnt(s.on); if (s.wiz && s.page === "colls" && n > m.last + 1) m.d = true; m.last = n; },
      done: (s, b, m) => m.d === true,
      target: (s) => onPage(s, "colls", "Open Collections") || { sel: '[data-act="mlAllOn"], [data-act="mlTab"][data-arg="in"], [data-act="mlOpen"][data-arg="beautiful"]', label: "Enable all" },
    },
    {
      group: "Load order and LOD", id: "sort", title: "Sort the load order",
      text: "On Load order, press Sort… to see every move first, then Apply. The Hardcore profile starts out of order; the others may already be sorted.",
      done: (s, b) => s.wiz && s.sorted > b.sorted,
      target: (s) => onPage(s, "load", "Open Load order") || (s.preview ? { sel: '[data-act="sortApply"]:not(:disabled)', label: "Apply" } : { sel: '[data-act="sortGo"]', label: "Sort…" }),
    },
    {
      group: "Load order and LOD", id: "lod", title: "Build LOD",
      text: "LOD is what you see in the distance. Open the LOD page and press Build LOD (or Rebuild). The demo takes about nine seconds.",
      done: (s, b) => s.wiz && s.builtAt > b.builtAt,
      target: (s) => onPage(s, "far", "Open LOD") || { sel: '[data-act="farBuild"]', label: "Build LOD" },
    },
    {
      group: "Test your setup", id: "stability", title: "Run a stability test",
      text: "Open Stability tests and press Run (the arrow beside it chooses the Rapid or the Extended test). It loads every place in the real app; the demo fakes it in nine seconds.",
      ...grew("stab"),
      target: (s) => onPage(s, "stab", "Open Stability tests") || { sel: '[data-act="stabRun"]', label: "Run stability test" },
    },
    {
      group: "Test your setup", id: "bench", title: "Run a benchmark",
      text: "Open Benchmarks and press Run benchmark. It measures how smooth the game runs with this version of your setup.",
      ...grew("bench"),
      target: (s) => onPage(s, "bench", "Open Benchmarks") || { sel: '[data-act="benchGo"]', label: "Run benchmark" },
    },
    {
      group: "Test your setup", id: "benchpoint", title: "See which profile a result belongs to",
      text: "On the Benchmarks chart, hover or click a point. It names the profile and the version, and you can inspect that version or go back to it.",
      ...seen((s) => s.menuId === "pt" && s.page === "bench"),
      target: (s) => onPage(s, "bench", "Open Benchmarks") || { sel: '.chart [data-act="ptMenu"]', label: "A result" },
    },
    {
      group: "Test your setup", id: "pictures", title: "Compare location pictures",
      text: "Open Side by side. The pictures show the same spot in two versions. Pick another location with the chips above the pictures, for example Primm.",
      done: (s, b, m) => m.placed === true,
      track: (s, b, m) => { if (s.wiz && s.page === "pics" && s.picPlace !== b.picPlace) m.placed = true; },
      target: (s) => onPage(s, "pics", "Open Side by side") || { sel: '[data-act="picPlace"][aria-selected="false"]', label: "A location" },
    },
    {
      group: "Test your setup", id: "picsides", title: "Compare two profiles or versions",
      text: "Each side of Side by side picks its own profile and version. Open the More actions menu, choose Profile of B… and pick another profile.",
      done: (s, b) => s.wiz && s.picAB !== b.picAB,
      target: (s) => onPage(s, "pics", "Open Side by side") || (s.menuId === "pic" ? { sel: '.menu [data-act="picSet"]:not([aria-checked="true"])', label: "Pick one" } : s.menuId === "pact" ? { sel: '.menu [data-act="picMenu"][data-arg="B:p"]', label: "Profile of B…" } : { sel: '[data-act="pmenu"][data-arg="pc"]', label: "More actions" }),
    },
    {
      group: "Game settings", id: "gamesave", title: "Change a game setting and save it",
      text: "Open Game settings, change an option (for example V-sync) and press Apply in the bar that appears. Game settings are the same for every profile and are not part of a version.",
      done: (s) => s.wiz && s.gsChanged,
      target: (s) => onPage(s, "game", "Open Game settings") || { sel: ['[data-act="gsSave"]:not(:disabled)', '[data-act="gfxVsync"]'], label: "Game settings" },
    },
    {
      group: "Game settings", id: "windowed", title: "Play in a window",
      text: "In Display set Window mode to Windowed: open the list, or step through it with the arrows. Fullscreen and Borderless are the other two. Press Apply.",
      done: (s) => s.wiz && s.gsWin === "Windowed",
      target: (s) => onPage(s, "game", "Open Game settings") || { sel: ['[data-act="gsSave"]:not(:disabled)', '.hlist [data-act="hselSet"][data-arg="gs:win|2"]', '[data-act="hselOpen"][data-arg="gs:win"]'], label: "Windowed" },
    },
    {
      group: "Game settings", id: "cap", title: "Set a frame rate limit",
      text: "Open Frame rate limit and pick another value, for example 90, or Off for no limit. Press Apply.",
      done: (s) => s.wiz && s.gsCapSet,
      target: (s) => onPage(s, "game", "Open Game settings") || { sel: ['[data-act="gsSave"]:not(:disabled)', '.hlist [data-act="hselSet"][data-arg="gs:cap|1"]', '[data-act="hselOpen"][data-arg="gs:cap"]'], label: "Frame rate limit" },
    },
    {
      group: "Game settings", id: "ini", title: "Edit a line in the INI file",
      text: "Press Show advanced settings. The INI files are listed there; a line that an option controls is dimmed, with a link back to the option, and a line that no option controls can be edited. Change one, for example uGridsToLoad, and press Apply.",
      done: (s) => s.wiz && s.gsIni > 0,
      target: (s) => onPage(s, "game", "Open Game settings") || { sel: ['[data-act="gsSave"]:not(:disabled)', '.gsini input[data-in="gsRaw"]', '[data-act="gsAdv"]'], label: "INI files" },
    },
    {
      group: "Updates and health", id: "updates", title: "Check for updates",
      text: "Open System. It checks for updates by itself; you can also press Check again.",
      done: (s, b) => s.wiz && s.lastCheck > b.lastCheck,
      target: (s) => onPage(s, "system", "Open System") || { sel: '[data-act="checkUpdates"]', label: "Check again" },
    },
    {
      group: "Updates and health", id: "updateall", title: "Update everything at once",
      text: "System lists the Toolbox and the engine with what each updates to. Update all runs both updates together.",
      done: (s, b) => s.wiz && s.tbVer !== b.tbVer && s.engine !== b.engine,
      target: (s) => onPage(s, "system", "Open System") || { sel: '[data-act="updateAll"]:not(:disabled)', label: "Update all" },
    },
    {
      group: "Updates and health", id: "doctor", title: "Open Doctor",
      text: "Doctor runs every check on your setup in one go. Open it and press Run all checks.",
      done: (s, b) => s.wiz && s.docRun > b.docRun,
      target: (s) => onPage(s, "doctor", "Open Doctor") || { sel: '[data-act="docRun"]', label: "Run all checks" },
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
      return { w, snap: w.eval(SNAP) };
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
    let el = null;
    if (t) for (const q of [].concat(t.sel)) { for (const e of doc.querySelectorAll(q)) { const bb = e.getBoundingClientRect(); if (bb.width > 0 && bb.height > 0) { el = e; break; } } if (el) break; }
    if (!el) { ring.style.display = "none"; return; }
    if (String(t.sel) !== lastSel) { lastSel = String(t.sel); try { el.scrollIntoView({ block: "center", inline: "nearest" }); } catch (e) { /* ignore */ } }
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
