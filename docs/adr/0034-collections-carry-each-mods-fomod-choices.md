---
status: proposed
date: 2026-12-09
---
Extends [ADR-0023](0023-mod-lists-are-toml-files-of-references-and-beautiful-ships-flat.md): a Mod of a list may carry
a `fomod` table. Lists without it read as before.

# Collections carry each Mod's FOMOD choices

A collection has to give everyone the same set-up, so the answers to each Mod's FOMOD installer travel with it (#1037).

## The format

`[mods.fomod]` is optional on any Mod of a `raul-modlist/1` list. The schema name stays `raul-modlist/1`: the table is
additive, and every list written before it is still valid. A raul from before this change refuses a list that has it
(unknown fields are refused), which is the honest answer: it could not apply the choices.

```toml
[[mods]]
id = "sample-textures"
name = "Sample Textures"
source = { type = "nexus", game = "newvegas", mod = 100, file = 7, file_name = "Sample Textures-100-1-0.7z" }

[mods.fomod]
message = "The 2K set: the collection's LOD is built from it."   # the author's word on this Mod

[[mods.fomod.choices]]          # one per group the list answers
step = "Textures"               # the install step's name
group = "Resolution"            # the group's name
[[mods.fomod.choices.options]]  # the options chosen; none is a valid answer for a group that allows none
name = "2K"
why = "Lighter on video memory; the LOD matches it."
locked = true                   # the pack breaks without it
reason = "The generated LOD uses these textures."   # required with `locked`
```

- **Keys are names, not positions.** A choice is keyed by the step name, the group name and the option name, the way
  nvmod's answers files key them (`step/group`, with ` #2`, ` #3` for a pair that comes again). A new version of a
  Mod whose installer moved its steps or options is still matched. Names match exactly, else without regard to case
  and the spaces around them.
- The parser checks that a choice names a step and a group, that no option is named twice in a group, and that a
  locked option says why.

## Installing

`raul modlist install` takes `--fomod recommended|ask`; `recommended` is the default.

- **Recommended.** A Mod with choices is walked through its installer with them. A group the list answers takes the
  list's options. A group the list does not answer takes what the installer settles by itself (the author's own
  default, as an install nobody answers gets it). The Mod is installed with those answers.
- **Never guessed.** An option the installer no longer has, a question it now asks that the list does not answer, or
  answers the installer refuses: the Mod is not installed. Its result is `needs-answers` with the reason, the reason
  is written to standard error (the log), and the rest of the list installs. Needing answers is not a failure: the
  run's exit code counts only real failures, and every failure carries its `why`.
- **Ask.** Every Mod whose archive is a FOMOD and that has choices waits (`needs-answers`) for the person.
- `--only <id> --answers <file>` installs one Mod of the list with the person's own answers, in the list's place.

Each Mod a run installs with choices is recorded in `.raul/modlist-state.json` as `configured` or `changed-by-you` (older records say `recommended` or `custom`, which mean the same); nvmod keeps
the answers themselves in the Mod's `.nvmod/fomod-answers.json`. `raul modlist plan --json` lists the Mods installed
with other choices than the list recommends (`custom_choices`), by comparing those saved answers with the list.

## The window

- **One prompt per FOMOD Mod.** The prompt shows the collection's message, each recommended option with its `why`, and
  "Use recommended" (the default) or "Choose myself". Use recommended answers every page the recommendation covers and
  shows only a page with a stale option or a new question. Choose myself opens the installer's pages with the
  recommended options ticked.
- **Locked options** show ticked and disabled with the reason; in a group of one choice, the other options are disabled
  with the same reason. They cannot be changed.
- **Install all.** The collection's Install asks "Use recommended for all" (the default) or "Ask me for each". The Mods
  that wait afterwards are offered one after another ("3 mods need installer choices · 1 of 3").
- **Custom choices.** A Mod installed with other choices than recommended is marked "Custom choices" on the collection
  page, so the set-up is known not to be the reference one.

## Authoring

`raul modlist export` writes each Mod's saved answers as its choices. `--notes <list>` keeps the message, the `why`s and
the locks of the collection the Profile was installed from, for the options that are still chosen; the author adds the
rest by hand in the file.

## Not covered

Nexus collections (ADR-0027) carry FOMOD choices in a manifest the checked GraphQL fields do not include; a Nexus
collection is saved without them until that is confirmed against the schema.

## The bundled lists

The lists the Toolbox carries hold choices only where a source says what to pick, and each option's `why` names it:
the guide the list follows (Viva New Vegas, The Best of Times, the Wasteland Survival Guide), the list's own target
(a TTW list takes an installer's TTW version), another Mod of the list (a compatibility patch is ticked when the Mod it
patches is in the list), or the installer's own "Recommended" mark. Only step, group and option names enter the list;
nothing of an archive does. A Mod no source settles is left without choices, and its installer asks the person.
