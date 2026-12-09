---
status: accepted
date: 2026-12-09
---
# Pages follow one channel of change events and refresh in place

Pages read their data when they open and after their own jobs end. A change made by another page, a job that runs
on (a collection install, a download), a command run in process, or a tool outside the app left a page stale until it
was reopened: Installed did not show the Mods a collection install added. Two earlier fixes each solved one case on
their own (the LOD page watching the shared mod setup, the per-file counts of a download run).

## Decision

1. **One channel, in the service layer.** `raul_ui_service::bus` holds the typed events: a `Change` is a `Topic`
   (Mods, Plugins, Archives, Lod, Bench, Stability, Pictures, Settings, Versions) and the Profile it is about, or
   none. The `Bus` keeps the last 256; any thread publishes; a subscriber that fell behind is told all its topics
   changed. No GUI toolkit is used there.
2. **Events come from where the change happens.**
   - Every job of the window, a command line or a typed job run in process (ADR-0016), publishes what it changed when
     it ends, read from its command, its words and whether it writes (`bus::changes_of`); a dry run publishes nothing,
     a game run (benchmark, stability test, pictures) always publishes its result. A job that failed publishes too: it
     may have changed part of what it set out to. The events go out before the end of the job is reported, so a page
     that reads again on that end skips them (`Subscription::catch_up`).
   - A download run publishes Archives for each file it checked, from the same per-file lines the Collections tab
     counts with (`bus::changes_of_event`). The look for files picked up by hand (`modlist watch --once`) publishes
     Archives.
   - A folder watch (`raul_ui_service::watch`) looks once a second at the Instance's `mods` and `downloads` folders
     and each Profile's `modlist.txt`, `plugins.txt` and `loadorder.txt` (names, sizes and times only), and publishes
     what changed once the folders hold still for one look, or every third look while they keep changing (a long
     install shows its Mods as they arrive). Only the real window watches.
3. **Polling, not a native watch.** A native watch (`notify`) brings a crate per platform into the GUI's lock and
   its own edge cases (FSEvents coalescing, inotify limits, network drives). These few folders are read in well
   under a millisecond, so a one-second look is cheap and behaves the same everywhere.
4. **Pages subscribe and patch in place.** A page keeps a `crate::live::Live`: it names the topics it shows, hears
   only changes of the Profile it shows, and is answered at most once per 0.25 s (a burst is one refresh) and only
   while its own reads are not running. On an answer it starts the quiet reads it already has and replaces its rows
   only when the new ones are in: nothing goes back to "Loading", the order comes from the list as written (rows that
   were there keep their order, new ones are where the list puts them), and selection, scroll, folds and search are
   the page's own state and stay.
5. **Pages covered now.** Installed (Mods, Plugins, Lod; in the background, so the shared mod setup the Stability
   tests, Benchmarks and LOD pages read stays current), Load order (Plugins, Mods; while shown), Collections (Mods,
   Plugins, Archives; while shown), Home's status rows (Mods, Plugins, Lod), and the LOD freshness check (Plugins,
   Lod; it already followed the mod setup). The nav badges follow from the pages' own state. Stability tests,
   Benchmarks and Side by side show results of jobs they start themselves, and read them when those end.

## Consequences

- A change made by the app is usually heard twice: from its job, and a second later from the watch. Both are
  coalesced and the second read changes nothing on screen.
- A page that is busy when an event arrives keeps it and refreshes when its own work ends.
- New commands need a line in `bus::changes_of` when they change the Instance; the table's test lists them.
