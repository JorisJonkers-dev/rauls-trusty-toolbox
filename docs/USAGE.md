# Using raul from the command line

Every page of raul's window has a command, so raul also works in a terminal or a script:

```sh
raul detect                                   # find your game copies
raul init --base "<game folder>" --instance ~/raul/fnv
raul profile create --instance ~/raul/fnv
raul install <mod archive> --instance ~/raul/fnv
raul sort --instance ~/raul/fnv --fetch-masterlist --apply
raul ttw --instance ~/raul/fnv                 # Tale of Two Wastelands, if you want it
raul target nv-rs --instance ~/raul/fnv        # run on the engine built into raul; nothing to install
raul lod generate --instance ~/raul/fnv
raul addons list --instance ~/raul/fnv        # raul's add-ons for the mods you have, and where each stands
raul modlist plan beautiful --instance ~/raul/fnv   # what a collection has and lacks, and where to get it
raul run nv-rs --instance ~/raul/fnv
```

`raul help` lists the Toolbox's own commands, `raul nvmod-help` every nvmod command; add `--json` for scripts.

## Collections

A collection names mods, where to get each one and the order they go in (ADR-0023). It holds no mod file. raul carries four;
the last three are cuts of the first, with the same entries:

- **Beautiful** (`beautiful`, 331 mods): Tale of Two Wastelands with the Wasteland Survival Guide set and the Beautiful 3c look.
- **Essentials** (`essentials`, 48 mods): Tale of Two Wastelands with only the fixes, the essential utilities and the engine optimisations; no look or gameplay changes.
- **Beautiful Lite** (`beautiful-lite`, 76 mods): Essentials plus lighting, weather and small graphical changes, without the large texture packs, the LOD builds and the world overhauls.
- **Vanilla+** (`vanilla-plus`, 97 mods): Essentials plus extra utilities, interface, movement and travel, and quality-of-life changes that keep the game's rules.

You can also point raul at a collection file of your own.

- `raul modlist list` names the collections raul carries; `raul modlist show essentials` shows what one holds. Every command below takes any of the four ids.
- `raul modlist plan beautiful --instance <dir>` says which of its Mods the Profile has, and for each one it lacks gives
  the Nexus page or other link, or says what to do by hand, in the order the Mods are installed in. Nothing is written
  and nothing is fetched; you download the files yourself.
- `raul modlist export --instance <dir> [--profile <name>] -o mine.toml` writes a Profile as a collection, so you can share
  your set-up. It takes the order, which Mods are on, their Plugins and, from each Mod's `meta.ini`, the Nexus mod id, file
  id, version and the archive name (whose upload time names the file when the id is missing). A Mod with no Nexus id is
  listed as "by hand" with a note. Only references are written, never a mod file, and the Instance is not changed.
- `raul modlist install <list> --instance <dir>` installs the Mods whose archives are in the downloads folder, in list
  order. A Mod whose installer asks questions installs with the collection's recommended choices (`--fomod recommended`,
  the default) when they still match; otherwise, and for every such Mod with `--fomod ask`, it waits for you
  (`needs-answers`, with why). `--only <id> --answers <file>` installs one Mod with your own answers (ADR-0034).
  `raul modlist export ... --notes <list>` writes each Mod's installer choices with that collection's notes.
- `raul modlist fetch beautiful --instance <dir>` prints the download page of each missing Mod; with `--open` the pages
  open in your browser (10 at a time, `--limit` changes that), through the system's opener.
- `raul modlist pick-up beautiful --instance <dir>` looks once in the download folders (and any `--also <dir>`) for
  the files the list still wants and takes in what matches, then downloads, with curl, the files whose entry gives a
  direct https link (a GitHub release asset or an address that ends in an archive name; `--no-fetch` skips that). A
  name is compared without case, with spaces as underscores, without a browser's " (1)", and, for an entry that
  records no size or md5, without its version. Files still growing, `.part`, `.crdownload` and `.download` files are
  left alone. A match is copied into `<Instance>/downloads` under the name the list gives and checked (whole archive,
  size, md5). `--json` also lists what is still waited for. The collection page runs it when it opens, when the window
  gets the focus back, when the download folders change, and from the "Look in Downloads" button.
- `raul modlist watch beautiful --instance <dir>` waits for the archives you download. It watches your download folder
  (the XDG one, `~/Downloads`) and the Instance's `downloads` folder, or the one `--downloads <dir>` names, and
  ignores partial files. Each new archive is recognised by its file name, then its size, then its md5 when the list
  has one; a file with the right name and the wrong size or md5 is refused. A match is copied into
  `<Instance>/downloads` (your download stays where it is). `--install` also installs it into the Profile with the
  existing nvmod install, under the list's name and placed last (list order comes with the installer for whole lists);
  a Mod whose installer asks questions stays staged. `--once` scans once and stops, `--scan-existing` also takes
  archives that were already there. It stops when everything it waits for is in, or on Ctrl+C. With `--json` it
  prints one document at the end: the files taken in (`found`: file and Mod), the files refused (`refused`: Mod id, file and
  why) and how many Mods are still `wanted`.
- `raul modlist install beautiful --instance <dir>` installs every Mod of the list whose archive is in the Instance's
  `downloads` folder (or the one `--downloads <dir>` names), in the list's order, under the list's names and in the place
  the list gives each one; a Mod the list switches off is installed and switched off. A Mod with no archive is listed and
  left for the next run, and a Mod whose installer asks questions stays staged. When the list asks for its Plugins to be
  sorted, raul sorts them with loot-rs at the end (`--no-sort` skips that). `--dry-run` says what would be installed
  and writes nothing; `--json` reports each step. What was installed is noted in the Instance's `.raul` folder.

## Nexus API key

`raul nexus key set` reads your Nexus Mods API key from standard input (never from an argument) and keeps it in the
operating system's keyring; `raul nexus key set --file` keeps it in a file only you can read instead, for a machine with
no keyring. `NEXUS_API_KEY` in the environment overrides both. `raul nexus key status [--json]` asks Nexus whose key it is
and whether the account is premium; `raul nexus key clear` removes it. The key is never written to `settings.toml`, shown
or logged. Only a premium account gets download links from Nexus; other files are downloaded by hand.

```sh
raul nexus key set < my-key.txt
raul nexus key status
```

## Game display settings

`raul display show` prints a Profile's window size, window mode, V-sync and frame rate cap; `raul display set` changes
only the settings it is given and keeps every other line and comment of the game's files. They are read from and written
to the Profile's `Fallout.ini` (`iPresentInterval`, and `iFrameLimit` in `[nv-rs Display]`, 0 for no limit) and
`FalloutPrefs.ini` (`iSize W`, `iSize H`, `bFull Screen`) in its run folder. A file the game has not made yet is not
made for you: start the game once from the Profile first. The Settings page has the same three controls.

```sh
raul display show --profile Hardcore
raul display set --resolution 2560x1440 --vsync off --frame-rate unlimited
```

## Add-ons

An add-on is a small Mod raul makes on your computer for a mod you installed, from numbers and from your own copy of
that mod's plugin; nothing of the game or the mod is downloaded or shipped. The first one is **Raul Small Lamp Glow**
for Street Lights TTW: it swaps the wide glow discs over the street lamps for a small, soft halo per bulb, and keeps
the lamps' light and beams.

<p align="center">
  <img src="images/lamp-glow-capital.jpg" alt="Street lamps along the Potomac at night, side by side: on the left one wide white glow covers the far end of the row; on the right each bulb has a small soft halo" width="100%">
  <br><em>Street Lights TTW at night: one wide glow over the whole row (left), a small halo per bulb with raul's add-on (right).</em>
</p>

- `raul setup` adds the add-ons at its end, and `raul run` and `raul scene` check them before the game starts. Each
  change prints one line, such as `raul add-on Raul Small Lamp Glow: added the Mod ...`. A check that goes wrong
  prints a warning, and the game starts anyway.
- The add-on's Mod goes right above the mod it is for, and its plugin right after that mod's plugin. The Installed page
  tags it "Made by raul".
- Disable it on the Installed page (or `raul mods disable "Raul Small Lamp Glow"`) and raul leaves it off; remove it and
  raul does not add it back. A Profile without the mod's plugin is never touched.
- `raul addons apply` does the same by hand; `--dry-run` only says what it would change.

The documents a command prints with `--json`, and its exit codes, are in [contracts/README.md](../contracts/README.md).
A tour of the window, page by page, is in [TOUR.md](TOUR.md).
