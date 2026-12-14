window.BENCHMARK_DATA = {
  "lastUpdate": 1797257845528,
  "repoUrl": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox",
  "entries": {
    "raul bench": [
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "e47156caf416c2bc631fa087d41635746e6e4e6e",
          "message": "feat(bench): add raul bench with a synthetic suite, comparison and CI history (#8)\n\n* docs(plan): phase 0 findings, architecture and migration plan\n\nAdds docs/PLAN.md for review before any code lands, and pins Rust 1.100.0 with a 7-day registry cooldown.\n\n* docs: record the plan decisions, ADRs 0001 to 0006, glossary and licence\n\nRecords the owner's decisions of 2026-11-16 in docs/PLAN.md, adds ADRs 0001 to 0006, moves the product glossary here (with Component meaning a pinned project, Engine extension and Release test), adds the GPL-3.0-only LICENSE and the order agreed for work in other repositories.\n\n* docs(glossary): drop a self-referencing avoid entry\n\n* feat: pin the five Components and add the raul command line\n\nAdds the Components as submodules at the versions of the first Known-good set, the umbrella workspace with raul-core and raul-cli, known-good.toml with its check, and the submodule workflow in CONTRIBUTING.md. raul runs every nvmod command in process. loot-rs is pinned at v0.2.0 because that is what nvmod v0.5.0 links.\n\n* feat(detect): find game copies on Steam, GOG and Epic\n\nAdds raul-core::detect and raul detect: Steam libraries (native, Steam Deck, Flatpak), GOG and Heroic folders, Epic manifests, or one picked folder. It reports the game, storefront (nvmod's markers), executable version against the supported 1.4.0.525, and missing DLC masters, including Fallout 3 for TTW.\n\n* ci: three-OS build, deny, audit, submodule check and Component bump workflow\n\nPipeline Complete gains the submodule check, cargo deny and cargo audit, nextest, doc tests and an MSRV check, and gates a Windows and macOS arm64 build. A Component release can dispatch component-bump.yml, which moves one submodule, adds a Known-good set through raul known-good bump and opens a pull request with auto-merge.\n\n* ci: build macOS on macos-latest\n\nThe macos-14 runner configuration is not available to this repository.\n\n* feat(bench): add raul bench with a synthetic suite and report comparison\n\nMeasures loot-rs sorting of 60, 300 and 1000 synthetic plugins, reading their headers, and installing an 8 MiB synthetic zip through nvmod. LOD and in-engine frame time are reported as skipped with the reason. raul bench compare marks cases slower than a threshold as warnings.\n\n* ci(bench): compare pull requests labelled bench and keep a history on main\n\nAdds the Bench workflow, docs/BENCHMARKS.md and the comparison test fix.",
          "timestamp": "2026-11-16T11:55:20Z",
          "tree_id": "a590a548b93d8ba2a5fb2d8f60bd127fcc3f1d0e",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/e47156caf416c2bc631fa087d41635746e6e4e6e"
        },
        "date": 1794830248909,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 4.116296999999999,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 54.965045999999994,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 531.8287459999999,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 4.658909,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 12.532178,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "19783c49e1b92325209337ce908ce2f4d81dc4dd",
          "message": "feat(release): installers for Linux, Windows and macOS, and an opt-in update check (#9)\n\n* docs(plan): phase 0 findings, architecture and migration plan\n\nAdds docs/PLAN.md for review before any code lands, and pins Rust 1.100.0 with a 7-day registry cooldown.\n\n* docs: record the plan decisions, ADRs 0001 to 0006, glossary and licence\n\nRecords the owner's decisions of 2026-11-16 in docs/PLAN.md, adds ADRs 0001 to 0006, moves the product glossary here (with Component meaning a pinned project, Engine extension and Release test), adds the GPL-3.0-only LICENSE and the order agreed for work in other repositories.\n\n* docs(glossary): drop a self-referencing avoid entry\n\n* feat: pin the five Components and add the raul command line\n\nAdds the Components as submodules at the versions of the first Known-good set, the umbrella workspace with raul-core and raul-cli, known-good.toml with its check, and the submodule workflow in CONTRIBUTING.md. raul runs every nvmod command in process. loot-rs is pinned at v0.2.0 because that is what nvmod v0.5.0 links.\n\n* feat(detect): find game copies on Steam, GOG and Epic\n\nAdds raul-core::detect and raul detect: Steam libraries (native, Steam Deck, Flatpak), GOG and Heroic folders, Epic manifests, or one picked folder. It reports the game, storefront (nvmod's markers), executable version against the supported 1.4.0.525, and missing DLC masters, including Fallout 3 for TTW.\n\n* ci: three-OS build, deny, audit, submodule check and Component bump workflow\n\nPipeline Complete gains the submodule check, cargo deny and cargo audit, nextest, doc tests and an MSRV check, and gates a Windows and macOS arm64 build. A Component release can dispatch component-bump.yml, which moves one submodule, adds a Known-good set through raul known-good bump and opens a pull request with auto-merge.\n\n* ci: build macOS on macos-latest\n\nThe macos-14 runner configuration is not available to this repository.\n\n* feat(bench): add raul bench with a synthetic suite and report comparison\n\nMeasures loot-rs sorting of 60, 300 and 1000 synthetic plugins, reading their headers, and installing an 8 MiB synthetic zip through nvmod. LOD and in-engine frame time are reported as skipped with the reason. raul bench compare marks cases slower than a threshold as warnings.\n\n* ci(bench): compare pull requests labelled bench and keep a history on main\n\nAdds the Bench workflow, docs/BENCHMARKS.md and the comparison test fix.\n\n* feat(release): installers for Linux, Windows and macOS, and an opt-in update check\n\nThe Release workflow builds raul and the bundled Components per platform, packages an AppImage, deb, tar.gz, NSIS setup, portable zip and a universal macOS dmg with cargo-packager, smoke-tests each, and publishes them with SHA256SUMS, a CycloneDX SBOM and build provenance. Signing runs only when its secrets exist; the release notes say otherwise. raul update checks GitHub Releases on request and remembers the opt-in for the GUI.\n\n* fix(release): let the version step fetch git dependencies\n\n* fix(bench): skip a sort case that fails instead of timing it, and write history only from main\n\n* fix: address review findings in the update check and release workflow\n\nThe update setting is merged into settings.toml instead of replacing it, an unparsable file is never overwritten, a missing configuration folder is an error rather than a relative path, and development versions compare by their release numbers. Packages get plain file names so SHA256SUMS still matches after upload, every installer carries the licence, the publish job stamps the tag version before writing the SBOM, and the release notes read known-good.toml without a debug build.\n\n* fix(release): check the nv-rs Windows build against SHA256SUMS-windows\n\n* chore(deps): move ttwright-rs to main with the macOS build fix\n\nttwright-rs #4 makes it compile on macOS; the release build bundles it there.\n\n* ci: fetch crates through the estate packages proxy in every cargo job\n\nThe repository hygiene guard refuses cargo install and cargo build outside the proxy. Release, CI and bench jobs now set up actions/setup-package-proxy right after checkout.",
          "timestamp": "2026-11-16T13:34:35+01:00",
          "tree_id": "8232791aed4fdffdf743cc067b94532ec6fe97bf",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/19783c49e1b92325209337ce908ce2f4d81dc4dd"
        },
        "date": 1794832589716,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 3.5304830000000003,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 44.197862,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 405.622239,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 4.7281249999999995,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 11.023672999999999,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "6e0ceac694fa431f3bdeb938510da7a4e3e98506",
          "message": "docs: architecture, code of conduct and install instructions (#10)\n\n* docs(plan): phase 0 findings, architecture and migration plan\n\nAdds docs/PLAN.md for review before any code lands, and pins Rust 1.100.0 with a 7-day registry cooldown.\n\n* docs: record the plan decisions, ADRs 0001 to 0006, glossary and licence\n\nRecords the owner's decisions of 2026-11-16 in docs/PLAN.md, adds ADRs 0001 to 0006, moves the product glossary here (with Component meaning a pinned project, Engine extension and Release test), adds the GPL-3.0-only LICENSE and the order agreed for work in other repositories.\n\n* docs(glossary): drop a self-referencing avoid entry\n\n* feat: pin the five Components and add the raul command line\n\nAdds the Components as submodules at the versions of the first Known-good set, the umbrella workspace with raul-core and raul-cli, known-good.toml with its check, and the submodule workflow in CONTRIBUTING.md. raul runs every nvmod command in process. loot-rs is pinned at v0.2.0 because that is what nvmod v0.5.0 links.\n\n* feat(detect): find game copies on Steam, GOG and Epic\n\nAdds raul-core::detect and raul detect: Steam libraries (native, Steam Deck, Flatpak), GOG and Heroic folders, Epic manifests, or one picked folder. It reports the game, storefront (nvmod's markers), executable version against the supported 1.4.0.525, and missing DLC masters, including Fallout 3 for TTW.\n\n* ci: three-OS build, deny, audit, submodule check and Component bump workflow\n\nPipeline Complete gains the submodule check, cargo deny and cargo audit, nextest, doc tests and an MSRV check, and gates a Windows and macOS arm64 build. A Component release can dispatch component-bump.yml, which moves one submodule, adds a Known-good set through raul known-good bump and opens a pull request with auto-merge.\n\n* ci: build macOS on macos-latest\n\nThe macos-14 runner configuration is not available to this repository.\n\n* feat(bench): add raul bench with a synthetic suite and report comparison\n\nMeasures loot-rs sorting of 60, 300 and 1000 synthetic plugins, reading their headers, and installing an 8 MiB synthetic zip through nvmod. LOD and in-engine frame time are reported as skipped with the reason. raul bench compare marks cases slower than a threshold as warnings.\n\n* ci(bench): compare pull requests labelled bench and keep a history on main\n\nAdds the Bench workflow, docs/BENCHMARKS.md and the comparison test fix.\n\n* feat(release): installers for Linux, Windows and macOS, and an opt-in update check\n\nThe Release workflow builds raul and the bundled Components per platform, packages an AppImage, deb, tar.gz, NSIS setup, portable zip and a universal macOS dmg with cargo-packager, smoke-tests each, and publishes them with SHA256SUMS, a CycloneDX SBOM and build provenance. Signing runs only when its secrets exist; the release notes say otherwise. raul update checks GitHub Releases on request and remembers the opt-in for the GUI.\n\n* docs: architecture, code of conduct and install instructions\n\nAdds docs/ARCHITECTURE.md (pieces, data flow from game copy to launch, versions, workspaces), CODE_OF_CONDUCT.md (Contributor Covenant 2.1) and install, from-source and quickstart sections in the README.\n\n* docs(plan): mirror nv-linux ADR 0014 points 17 to 33\n\n* docs(bench): real game measurements go through the nv-rs bench lock",
          "timestamp": "2026-11-16T12:40:58Z",
          "tree_id": "175f4f992267b8c422a363310cc65129dc62953f",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/6e0ceac694fa431f3bdeb938510da7a4e3e98506"
        },
        "date": 1794832949889,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 4.137766,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 55.552517,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 529.250052,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 4.930466,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 13.428833,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "bee895e0682b26bc6d1bed4f261791d831dd0973",
          "message": "fix(release): make the Windows and macOS smoke tests run unattended (#28)\n\n* fix(release): make the Windows and macOS smoke tests run unattended\n\nGit Bash on Windows has no /dev/stderr, and the dmg's licence agreement made hdiutil attach wait for an answer.\n\n* fix(release): set the pager through env for hdiutil",
          "timestamp": "2026-11-16T12:48:48Z",
          "tree_id": "d94df8ee5ee14e1f7e052c64af6c33abfb9f2298",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/bee895e0682b26bc6d1bed4f261791d831dd0973"
        },
        "date": 1794833407998,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.6020400000000001,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 24.412291999999997,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 253.07869,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 1.408798,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 5.901101,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "b9c393eebe1ebd5937ab915b7065892806e15b6a",
          "message": "docs: reorganise the stack around the Toolbox (plan and ADRs 0007 to 0011) (#29)\n\n* docs: reorganise the stack around the Toolbox (plan and ADRs 0007 to 0011)\n\nThe Toolbox now owns orchestration, tool supply, the Runner, the view model and\nthe GUI; nvmod-rs keeps mod management. docs/REORG.md records the division,\nevery ticket's disposition, the milestones with their gates, the order of the\nmoves and the open questions. ADRs 0007 to 0011 record the decisions; ADRs\n0002, 0003 and 0005 point to them.\n\n* docs: record the owner's UI and plan decisions (ADR-0012: egui)\n\nSettle the UI direction against the mockup (readable dark, teal accent, Inter,\nsidebar of seven pages, gamepad from the first GUI release, light voice),\nchoose egui over GPUI, remove moved nvmod commands at once, tighten the M3\nframe-time gate to 6.9 and 11.1 ms, and list the other decisions taken.\n\n* docs: list the epics under each milestone",
          "timestamp": "2026-11-16T17:11:42+01:00",
          "tree_id": "3b4330e5eca7f84e3a6df466f40800fabe8b46ba",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/b9c393eebe1ebd5937ab915b7065892806e15b6a"
        },
        "date": 1794845594497,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.6111140000000002,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 24.541303,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 255.16560900000002,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 1.402518,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 6.223546,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "7b7935c3fa596dc6a8974ebb1158dcaa77f24701",
          "message": "docs: GUI rules, the interactive mockup and ADRs 0013 to 0015 (#73)\n\nAdd docs/UI-RULES.md and docs/design/mockup.html for the settled GUI design\n(readable dark, sidebar of seven pages, gamepad, light voice), ADR-0013 for\nthe look and navigation, ADR-0014 for the asset policy and the opt-in install\nskin, ADR-0015 for one loot-rs through a patch, an asset notice file and\nthree glossary terms.",
          "timestamp": "2026-11-16T17:17:51+01:00",
          "tree_id": "767c28a90a1cd3b18e68aacd2086f473fd5fc12a",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/7b7935c3fa596dc6a8974ebb1158dcaa77f24701"
        },
        "date": 1794845958082,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.60795,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 24.484762,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 253.77519900000001,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 1.427042,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 5.918813999999999,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "9275a2de97497ffc93391a31e0638857a98ace07",
          "message": "docs(adr): lodwright-rs moves to GPL-3.0-only from its next release (#104)",
          "timestamp": "2026-11-16T17:52:37+01:00",
          "tree_id": "81a42cd06e6b29fecd7fbb3b6d266e94870ac390",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/9275a2de97497ffc93391a31e0638857a98ace07"
        },
        "date": 1794848035474,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.601858,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 24.494054000000002,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 253.94218600000002,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 1.403058,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 6.047341,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "info@jorisjonkers.dev",
            "name": "J.W. Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "distinct": true,
          "id": "35d50723be28d55438160ebd7a576490c8d0ddff",
          "message": "feat(update): run the update check through raul-runner and compare versions as semver\n\nraul update check starts curl through the Runner with a scrubbed environment (plus proxy and certificate variables), a timeout and an output cap, HTTPS only and without the person's .curlrc. Versions compare by semver precedence: a pre-release comes before its release, build metadata is ignored, and a tag with a pre-release part is never offered. raul-cli no longer links nvmod-tools for this.\n\nCloses #48",
          "timestamp": "2026-11-16T18:00:46+01:00",
          "tree_id": "520233a69f908907210b790701cf21ff276f9334",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/35d50723be28d55438160ebd7a576490c8d0ddff"
        },
        "date": 1794848531620,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 4.573745,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 57.502814,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 525.431045,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 5.879741,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 13.156897,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "649f27395e1c9a7d28911c9978768db7970ef3c3",
          "message": "fix(release): make the macOS and Windows smoke tests finish (#106)\n\n* fix(release): keep the macOS smoke test from failing on a broken pipe\n\nThe dmg licence is accepted by piping yes into hdiutil attach. When hdiutil\nstops reading, yes ends with a broken pipe, and under pipefail that failed the\nstep. yes is now fed through process substitution, and the lipo checks read\ncaptured output instead of piping into grep -q.\n\n* fix(release): check the Windows installer's contents and time-limit the silent install\n\nThe silent NSIS install hung in CI until the job's 90-minute limit. The\nsmoke test now unpacks the installer with 7z and checks the raul.exe inside,\nthen tries the silent install under a 180-second limit; a hang is a warning\nthat names what was checked instead of a stuck job.",
          "timestamp": "2026-11-16T20:05:14+01:00",
          "tree_id": "df47c97cc952c321ed39f5a348c0d21895e3ce94",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/649f27395e1c9a7d28911c9978768db7970ef3c3"
        },
        "date": 1794855984333,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 3.540682,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 44.261408,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 408.398958,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 4.73888,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 10.946287,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "290081373+jorisjonkers-dev-agents[bot]@users.noreply.github.com",
            "name": "jorisjonkers-dev-agents[bot]",
            "username": "jorisjonkers-dev-agents[bot]"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "d0d3a0af9448f0e6ea339f1844e0932b8cebc01b",
          "message": "chore(main): release 0.1.0 (#5)\n\n* chore(main): release 0.1.0\n\n* chore: list the Runner move as one change in the 0.1.0 changelog\n\n---------\n\nCo-authored-by: jorisjonkers-dev-agents[bot] <290081373+jorisjonkers-dev-agents[bot]@users.noreply.github.com>\nCo-authored-by: J.W. Jonkers <info@jorisjonkers.dev>",
          "timestamp": "2026-11-16T20:11:36+01:00",
          "tree_id": "106b36820f93892ef563aef03dabff1377b7194b",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/d0d3a0af9448f0e6ea339f1844e0932b8cebc01b"
        },
        "date": 1794856367844,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.617221,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 24.594880999999997,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 254.867746,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 1.4586009999999998,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 5.780435,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "e3b8f10eb5ffadabc9963bcf36eef49fe15865ab",
          "message": "ci: gate 70% of changed lines on tests, as the Components do (#109)\n\nPipeline Complete runs the workspace tests once under cargo llvm-cov (nextest) and then\ntools/coverage-gate, which fails a change when fewer than 70% of the executable lines it adds or\nedits in the raul crates ran in a test. The tool is the one ttwright-rs uses (Rust, no\ndependencies, its own workspace); docs/COVERAGE.md describes it.\n\nRefs #19.",
          "timestamp": "2026-11-16T22:30:00+01:00",
          "tree_id": "53f3780e90040084855be7b846b4ebf0418b8e6c",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/e3b8f10eb5ffadabc9963bcf36eef49fe15865ab"
        },
        "date": 1794864689423,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.6079350000000001,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 24.519617,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 253.928784,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 1.411826,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 6.40585,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "290081373+jorisjonkers-dev-agents[bot]@users.noreply.github.com",
            "name": "jorisjonkers-dev-agents[bot]",
            "username": "jorisjonkers-dev-agents[bot]"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "169e4f83fdc4e929af21de9996ca8863c30362fa",
          "message": "chore(deps): bump ttwright-rs to v0.3.0 (#110)\n\n* chore(deps): bump ttwright-rs to v0.3.0\n\n* test(cli): read the expected set from known-good.toml\n\nThe version tests named the first set and its versions, so every Component\nbump broke them. They now take the latest known-good set from the file the\nbinary is built from.\n\n---------\n\nCo-authored-by: rauls-trusty-toolbox bump <noreply@github.com>\nCo-authored-by: J.W. Jonkers <info@jorisjonkers.dev>",
          "timestamp": "2026-11-16T22:36:23Z",
          "tree_id": "4dc1700d17a67d9c172e1881082aae7e43a8bfa7",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/169e4f83fdc4e929af21de9996ca8863c30362fa"
        },
        "date": 1794868668069,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.641251,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 24.724477,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 254.543659,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 1.40923,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 7.110106,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "8f5a572b85e8922ec5f585eedb32d0a94928cf6c",
          "message": "chore(deps): bump nvmod to v0.6.0, with the loot-rs v0.5.0 it links (#118)\n\nnvmod v0.6.0 links loot-rs v0.5.0, so the new set moves both (ADR-0015): the two\nsubmodules, the workspace loot-rs tag and Cargo.lock.",
          "timestamp": "2026-11-16T23:51:57+01:00",
          "tree_id": "160bcced7fc6276b35b410f83cbed473990a9f44",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/8f5a572b85e8922ec5f585eedb32d0a94928cf6c"
        },
        "date": 1794869595509,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 2.336387,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 10.504489000000001,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 46.347903,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 4.46687,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 12.841707000000001,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "33029e7a5c3c06f9048840b544f241125fb34908",
          "message": "feat(config): publish the raul-config v1 Contract with its schema and fixtures (#119)\n\n* feat(config): publish the raul-config v1 Contract with its schema and fixtures\n\n* test(config): fixtures for a missing configuration folder and an unknown key\n\n* fix(config): list every printed field as required and pin the list order in a test\n\n* test(config): neutral paths in the fixtures\n\n* fix(config): print every field without serde defaults and document the usage exit",
          "timestamp": "2026-11-17T06:54:47+01:00",
          "tree_id": "46b7da5d2c0fec47735e8d53c09b451827e1c18d",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/33029e7a5c3c06f9048840b544f241125fb34908"
        },
        "date": 1794894951869,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.05243,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 4.628124,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 21.449838999999997,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 1.495692,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 5.938031,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "552c447550d5aee96e354edf7e831988af85ff76",
          "message": "docs: cite only this repository's ADR in the update check (#131)\n\nCloses #129.",
          "timestamp": "2026-11-17T07:01:08+01:00",
          "tree_id": "7712e8f75bd395f218ab694f75e7f30991748c60",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/552c447550d5aee96e354edf7e831988af85ff76"
        },
        "date": 1794895342002,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.0822939999999999,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 4.649832,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 21.386472,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 1.4885689999999998,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 6.060243,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "ef3ef976fd381d6b4ee4377faa5a695d0a2128fc",
          "message": "feat(config): raul config list, get, set and unset for the paths the GUI needs (#120)\n\n* feat(config): raul config list, get, set and unset for the paths the GUI needs\n\n* fix(config): write through a new synced temporary file and name a section that is not a table\n\n* test(config): compare the stored path with the file, not its spelling",
          "timestamp": "2026-11-17T07:04:28+01:00",
          "tree_id": "9580ff212f416bd1f5e7b231b950a1862462bea0",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/ef3ef976fd381d6b4ee4377faa5a695d0a2128fc"
        },
        "date": 1794895536315,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 2.385396,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 10.629417,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 46.291404,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 4.820397,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 13.314639,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "5d8b1a4f0186e4f0c9316563f601f3f94d7eb209",
          "message": "feat(ttw): publish the raul-events and raul-ttw-result v1 Contracts with fixtures (#121)",
          "timestamp": "2026-11-17T07:11:09+01:00",
          "tree_id": "a4c7de6153bfab3fadef69d3cd818e613af55119",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/5d8b1a4f0186e4f0c9316563f601f3f94d7eb209"
        },
        "date": 1794895936853,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.118968,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 4.661103,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 21.236993,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 1.4969549999999998,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 6.084885,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "58a51fae6604168bff227002b074f69f89eb6f42",
          "message": "ci(release): build ttwright-cli and bundle the ttwright program (#125)\n\n* ci(release): build ttwright-cli and bundle the ttwright program\n\n* ci(release): check the bundled ttwright in the AppImage and the Windows installer too\n\n* ci(release): spell the missing-ttwright check as an if",
          "timestamp": "2026-11-17T07:14:12+01:00",
          "tree_id": "319412452f43d968ae756bd0b14b3d835ce14f50",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/58a51fae6604168bff227002b074f69f89eb6f42"
        },
        "date": 1794896127804,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 2.387025,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 10.604043,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 45.789124,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 4.768078999999999,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 13.447308999999999,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "15dd1ca4789af6803800d2b968e2ccdc64450ad8",
          "message": "feat(ttw): raul ttw installs TTW through ttwright-rs and adds it to the Instance (#122)\n\n* feat(ttw): raul ttw installs TTW through ttwright-rs and adds it to the Instance\n\n* test(ttw): bundled program layouts, the event tail and the result version check; absolute paths\n\n* fix(ttw): a stop asked for while ttwright finishes adds nothing\n\n* fix(ttw): never follow a link when clearing or counting the work folder, and refuse a zero timeout\n\n* fix(ttw): cap --timeout-secs at a week",
          "timestamp": "2026-11-17T07:19:08+01:00",
          "tree_id": "fabbd41ec63add757c7959596a1dc1f76d02c005",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/15dd1ca4789af6803800d2b968e2ccdc64450ad8"
        },
        "date": 1794896413947,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.106593,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 4.670967,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 21.591188000000002,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 1.511391,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 5.983109000000001,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "9f936ce5ef202226af1d0e68d6df54edf241513d",
          "message": "feat(lod): build lodwright's request from the Profile and show it with raul lod plan (#123)\n\n* feat(lod): build lodwright's request from the Profile and show it with raul lod plan\n\n* fix(lod): refuse an output folder in the data folder or a git working tree, and say plugin for one\n\n* test(lod): a synthetic world name in the fixture\n\n* style(lod): rustfmt\n\n* test(lod): compare the output folder as a path, not as text",
          "timestamp": "2026-11-17T07:25:55+01:00",
          "tree_id": "06653547476b46018a7501366d428f6aad89cbb6",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/9f936ce5ef202226af1d0e68d6df54edf241513d"
        },
        "date": 1794896836252,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.110498,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 4.776403,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 22.031852,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 1.536754,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 7.059385,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "92320af83ab66ad125f4269d161d85213f5d9608",
          "message": "feat(lod): publish the raul-lod-result v1 Contract with fixtures (#126)",
          "timestamp": "2026-11-17T07:33:10+01:00",
          "tree_id": "e61f884331682fcdda32a259d5abc90e056cfa5f",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/92320af83ab66ad125f4269d161d85213f5d9608"
        },
        "date": 1794897332786,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.063302,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 4.623278,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 21.557454,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 1.495345,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 6.00194,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "c5105cde5cb5a8599e5707334264fd044b84a39b",
          "message": "feat(gui): open the egui shell from raul with no arguments (#136)\n\n* feat(gui): open the egui shell from raul with no arguments\n\n* test(gui): run the release raul against raul_cli::run and cover the shell helpers\n\n* fix(gui): refuse a second writer before the first reports, and end a job whose handling panics\n\n* fix(gui): follow main: drop the end-to-end case of the old TTW command and allow the toolkit fonts\n\nraul ttw is now the Toolbox command that drives ttwright, so the service test\nthat ran the earlier installer contract through it no longer applies; the TTW\nflow is rewired to the new command with its page. cargo deny allows the\nlicences of the fonts egui bundles and reports unmaintained crates only when\nthe GUI depends on them directly.\n\n* fix(gui): keep a busy dialog open only while it has an action, read keys after the frame, and prove the smoke frame",
          "timestamp": "2026-11-17T07:44:41+01:00",
          "tree_id": "d3a18f721c31db2c122135855204719d59945724",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/c5105cde5cb5a8599e5707334264fd044b84a39b"
        },
        "date": 1794897960152,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.0964200000000002,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 4.61377,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 21.376735,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 1.5036509999999998,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 5.891584,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "290081373+jorisjonkers-dev-agents[bot]@users.noreply.github.com",
            "name": "jorisjonkers-dev-agents[bot]",
            "username": "jorisjonkers-dev-agents[bot]"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "f167a6d073f4319e86d957d74c906aa8c5a9877b",
          "message": "chore(main): release 0.2.0 (#130)\n\nCo-authored-by: jorisjonkers-dev-agents[bot] <290081373+jorisjonkers-dev-agents[bot]@users.noreply.github.com>",
          "timestamp": "2026-11-17T08:01:21+01:00",
          "tree_id": "2499fae540af166a3ddcabac7d9df0e1ac8a1829",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/f167a6d073f4319e86d957d74c906aa8c5a9877b"
        },
        "date": 1794898956819,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.094678,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 4.667992,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 21.328611000000002,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 1.514993,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 6.109001999999999,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "74fff852a42f7276cd234bdabe3096eb4f1d8620",
          "message": "feat(gui): register verify, version and detect, and give run its target (#138)",
          "timestamp": "2026-11-17T08:18:07+01:00",
          "tree_id": "bc15d1c0c33bcaf412fe36cb97badf54e28928db",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/74fff852a42f7276cd234bdabe3096eb4f1d8620"
        },
        "date": 1794899966374,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.089958,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 4.614712,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 21.769095,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 1.506265,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 6.337442,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "da41bcd11aaa2f0e85c3efe55e551483a72c1a5f",
          "message": "chore(deps): bump lodwright-rs to v0.3.0 (#142)\n\nlodwright-rs v0.3.0 adds `lodwright generate` and publishes the lodwright-request and lodwright-result v1\nschemas as release assets. The new Known-good set 2026-11-d moves only lodwright-rs and names the three\nContracts it speaks.\n\nThe snapshots in contracts/snapshots/lodwright-rs/ are already byte for byte the v0.3.0 release assets; a new\ntest keeps every snapshot equal to the schema its pinned Component publishes. lodwright-rs is GPL-3.0-only\nfrom this release, so the release notices and the plan's licence table say so.",
          "timestamp": "2026-11-17T08:28:36+01:00",
          "tree_id": "6646a93a1eda4e3136b7a8065ce082f3a6963f98",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/da41bcd11aaa2f0e85c3efe55e551483a72c1a5f"
        },
        "date": 1794900588276,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.073517,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 4.617177,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 21.198960999999997,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 1.503272,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 6.008821999999999,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "296335e0dd3e09467fb17d5ae2fd722919d8206d",
          "message": "feat(gui): Settings, Versions and Home pages (#143)\n\n* feat(gui): Settings, Versions and Home pages\n\nSettings holds the paths and saves each through raul config set when its\nfield is left. Versions shows the active engine build and installs the\nnv-rs release after a confirm. Home shows readiness, the attention chips\nand the launch panel, and starts the game with raul run nv-rs. Every\naction shows its raul command and starts through the command registry.\n\n* fix(gui): pass the nv-rs target through the run entry, and test the engine install\n\n* fix(gui): drop a stale Play, show Home again after a launch, and say when a path is cleared\n\nA Play that waited for the reads is dropped when the person opens another\npage meanwhile. Home returns to readiness after raul run has started the\ngame. A failed engine check reads as not known, and the top bar stops\nshowing an engine. Emptying a path reports that it was cleared. The\nversion list is read once, and a page does not start a read while one\nruns.",
          "timestamp": "2026-11-17T08:51:52+01:00",
          "tree_id": "38ca915309547cad69fd75418ce7b3ed77fc4782",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/296335e0dd3e09467fb17d5ae2fd722919d8206d"
        },
        "date": 1794901990808,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.4698669999999998,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 6.383589000000001,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 30.967669,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 2.011681,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 8.835089,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "dfd987a9f335afde48d98232ea05196523a84b28",
          "message": "feat(lod): raul lod generate runs lodwright with the request and keeps its output as one Mod (#127)\n\n* feat(lod): raul lod generate runs lodwright with the request and keeps its output as one Mod\n\n* fix(lod): keep the new Mod with a warning when the old one cannot be removed, and cap the timeout\n\n* fix(lod): clear a stale backup Mod first, name a failed rename-back, and report a stop during the replace as cancelled\n\n* test(lod): run raul lod generate against the real lodwright in CI\n\nThe new test builds a synthetic world with lodwright's own test kit, makes it the game master of an Instance,\nand runs `raul lod generate` twice with the real lodwright program: the first run leaves one enabled Mod with\nlodwright's files, the second answers up_to_date and changes nothing. It sits behind the real-lodwright feature,\nso a plain cargo test needs no lodwright.\n\nCI downloads the Linux release asset of the lodwright-rs version in the shipped Known-good set, checks it\nagainst that release's SHA256SUMS, lints the test and runs it.\n\n* fix(lod): put back a backup an interrupted run left alone, and list lod generate in the help\n\nA backup Mod with no LOD Mod beside it is the only copy: an earlier run stopped between moving the old Mod\nout of the way and adding the new one. It used to be removed first, so a later run whose install failed lost\nthe Mod. It is now renamed back first; a backup beside a LOD Mod is still removed.\n\nA stale events file that cannot be removed now fails the run instead of being read as this run's progress.\n`raul help` and the usage line of `raul lod` name `lod generate` and its flags.\n\n* fix(gui): lod generate is in raul help now, so its registry entry no longer waits for #127\n\n* test(gui): pin lod generate's refusal on the fixture, which has no lodwright program",
          "timestamp": "2026-11-17T09:18:03+01:00",
          "tree_id": "6bbe1e1b0e3118e58339e0886f6e180d43b2481e",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/dfd987a9f335afde48d98232ea05196523a84b28"
        },
        "date": 1794903549364,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.652225,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 7.51176,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 30.362569,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 3.853951,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 10.287939,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "5119d1af78db58461cf86d1fc509025e078b4e7d",
          "message": "feat(gui): the first-run setup wizard (#144)\n\n* feat(gui): the first-run setup wizard\n\nFive steps on the shell, as in the design mockup: the New Vegas and\nstorage folders, TTW (optional, with the Fallout 3 folder), the engine,\na quick read-only check and Ready. Paths save through raul config set,\nthe engine goes in with raul init and raul install-nv-rs --release, and\nthe check runs raul doctor. Nothing in a game folder changes; the wizard\ncan be skipped and run again from Settings.\n\n* test(gui): drive the setup wizard from its first step to Home\n\n* test(gui): refresh the wizard snapshots now that Find can run\n\n* fix(gui): Raul does not call the setup clean when the checks did not run\n\n* fix(gui): keep the wizard's late answers and Find from overwriting what the person did\n\nFind fills a folder only while nothing is typed, and an answer for a step\nthe person left is dropped. Back waits for a running install or save. A\nfailed read or check offers Try again, an unknown finding severity is a\nnote rather than OK, and a disabled Install says why.",
          "timestamp": "2026-11-17T09:22:27+01:00",
          "tree_id": "bd60adb60f3f514ab84ad87cbb1737a2654c0460",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/5119d1af78db58461cf86d1fc509025e078b4e7d"
        },
        "date": 1794903818084,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.0761180000000001,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 4.673916,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 21.549555,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 1.512552,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 5.990805,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "a37324b66ce762e2b926d31c1dc5e8c0817486b5",
          "message": "feat(gui): share the Instance with every page, read TTW reports from job output, register tools list (#148)",
          "timestamp": "2026-11-17T09:23:35+01:00",
          "tree_id": "0eda3d2a13a7313fe9f4ebce279bf76b87aba727",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/a37324b66ce762e2b926d31c1dc5e8c0817486b5"
        },
        "date": 1794903882786,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.9482849999999998,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 8.675700999999998,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 36.725712,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 4.56556,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 10.327195000000001,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "1795a59650e98e1b8cd8679e5fcdd19e85a9b69f",
          "message": "feat(gui): Load order page with sort preview, apply and undo (#150)",
          "timestamp": "2026-11-17T09:30:48+01:00",
          "tree_id": "b1732b00cfe35c7d307d20fedd8ef87f7e777105",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/1795a59650e98e1b8cd8679e5fcdd19e85a9b69f"
        },
        "date": 1794904307675,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.643351,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 7.5443999999999996,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 30.278103,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 3.875114,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 9.953879,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "94c78d5c08967093e27a6102542498e6c2e04093",
          "message": "fix(gui): register nvmod's raul run and start the game from Play with it (#149)\n\n* fix(gui): register nvmod's raul run and start the game from Play with it\n\nThe run entry waited for a run guard command that is no longer planned.\nraul runs nvmod's run command in process, whose target is its first\nvalue: Play passes nv-rs. The entry takes the flags of that usage and\nwrites, since a run stages the Profile first.\n\n* fix(gui): list only the run flags a page passes\n\n* test(gui): give the registry fixture a home of its own, so a run finds no engine of the test machine\n\n* fix(gui): merge the registry test's identical exit-code arms",
          "timestamp": "2026-11-17T09:51:20+01:00",
          "tree_id": "d42d95641a3b23eb860e2ab8c9a38bb198775845",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/94c78d5c08967093e27a6102542498e6c2e04093"
        },
        "date": 1794905550904,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.090157,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 4.6480690000000005,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 21.565614,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 1.504675,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 6.103669,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "1929615fabb364ac95fb949b267dd77a24e7b529",
          "message": "chore(deps): bump nvmod to v0.6.2 (#152)",
          "timestamp": "2026-11-17T10:00:16+01:00",
          "tree_id": "1da94ba04bb79533fa1d29c3637e1629c08a5dd3",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/1929615fabb364ac95fb949b267dd77a24e7b529"
        },
        "date": 1794906092511,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 2.358101,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 10.423306,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 45.958287,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 4.7765439999999995,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 13.202264999999999,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "ef32e335aa533ce4f86e94cb01c7117b09da3a43",
          "message": "feat(gui): LOD page with plan, blocks, generate and stop (#151)\n\n* feat(gui): LOD page with plan, blocks, generate and stop\n\nThe LOD page reads `raul lod plan` and shows what a run reads and writes,\none block per world with its status and progress, and the generator\nversion and output folder read only. Generate asks once, stating the cost,\nthen runs `raul lod generate`, which keeps the output as one Mod. The run\nkeeps going when the page is left, and Stop ends it with the Instance as\nit was.\n\nSnapshot fixtures cover the no-Instance, loading, planned, generating,\ngenerated, up-to-date, error, plan-error, long-text and large-list states.\nAn end-to-end test drives the page through the release `raul` on a\nsynthetic Instance with a stand-in generator: generate, a second run that\nfinds the output current, Cancel in the dialog, and Stop.\n\nCloses #99\n\n* test(gui): accept the header and the status line both naming the running state\n\n* test(gui): stop the fake LOD run only after it has started",
          "timestamp": "2026-11-17T10:06:26+01:00",
          "tree_id": "b1a3374bdcc20c23ba5f0f47264a08850c4b29f7",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/ef32e335aa533ce4f86e94cb01c7117b09da3a43"
        },
        "date": 1794906465199,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 2.375177,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 10.528933,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 46.013323,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 4.759662,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 12.999078,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "7ecde773a3daf54016aef5807027d765b4bf0e26",
          "message": "feat(gui): TTW flow page with a dry-run review, install, cancel and resume (#153)\n\n* feat(gui): TTW flow page with a dry-run review, install, cancel and resume\n\nThe TTW flow walks the four steps of UI-RULES P4. Sources shows the\nFallout 3 folder, the New Vegas folder and the TTW package from\n`raul config list`, read only with a link to Settings, and says what is\nmissing. Output names the Instance. Review runs `raul ttw --dry-run` and\nshows its checks, what happens and the install command. Install runs\n`raul ttw` as a job with a percentage, keeps going when the page is\nleft, and can be cancelled. A stopped run offers Resume (`--resume`), a\nrefused one Try again.\n\nTtwWizard no longer asks whether an installer is pinned: it needs the\nFallout 3 folder and the TTW package, which is what `raul ttw` needs.\n\nChecked with model tests for the flow, snapshot fixtures for every state\nand end-to-end tests through the release raul with a fake installer:\ninstall, refusal and try again, resume, and cancel.\n\n* fix(gui): keep the TTW flow when its sources did not change\n\nShowing the flow again reads the sources once more and starts over only\nwhen they changed. On a resumed review the one button says Resume, and\nan unknown install phase reads as Working.",
          "timestamp": "2026-11-17T10:39:59+01:00",
          "tree_id": "0ab3cb548b4b703480cc343070ecf4b1f8384f23",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/7ecde773a3daf54016aef5807027d765b4bf0e26"
        },
        "date": 1794908467707,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.102484,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 4.694496,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 21.681784,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 1.504637,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 5.999243,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "290081373+jorisjonkers-dev-agents[bot]@users.noreply.github.com",
            "name": "jorisjonkers-dev-agents[bot]",
            "username": "jorisjonkers-dev-agents[bot]"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "9f73539aa6f136a1029556a5a404702bff074db9",
          "message": "chore(main): release 0.3.0 (#140)\n\nCo-authored-by: jorisjonkers-dev-agents[bot] <290081373+jorisjonkers-dev-agents[bot]@users.noreply.github.com>",
          "timestamp": "2026-11-17T10:45:16+01:00",
          "tree_id": "699fe3a951a62b2de2ea83bd402c85d5b02a0e84",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/9f73539aa6f136a1029556a5a404702bff074db9"
        },
        "date": 1794908793791,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.097714,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 4.595472,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 21.292384000000002,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 1.488893,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 5.743056,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "265874a2fa66b8b4e29718697e2f536f6ce76e87",
          "message": "ci: follow Component releases with a self-hosted Renovate run (#154)\n\nA scheduled Renovate run finds each new release of nv-rs, nvmod, lodwright-rs and ttwright-rs and opens one pull request that moves the submodule, adds a Known-good set and refreshes both lock files. nvmod moves with the loot-rs it links. The Component repositories send nothing. Replaces the dispatch-driven Component bump workflow.",
          "timestamp": "2026-11-17T10:49:24+01:00",
          "tree_id": "14cc29893cdd64cc87a237ff062cfe5486c128eb",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/265874a2fa66b8b4e29718697e2f536f6ce76e87"
        },
        "date": 1794909042330,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.094277,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 4.632538,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 21.331916,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 1.498664,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 6.3169319999999995,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "c0eaa30e309570ed4b90621a8a108276a5a48aae",
          "message": "fix(ci): run the Component follower on Node 24 (#158)",
          "timestamp": "2026-11-17T10:56:30+01:00",
          "tree_id": "38e326aa66482f4f3e5bb8faadfa4c7253b29c8f",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/c0eaa30e309570ed4b90621a8a108276a5a48aae"
        },
        "date": 1794909465597,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.091774,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 4.6535709999999995,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 21.564595,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 1.5354539999999999,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 6.531339,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "36a8f8f5297d4ce9870eca3934439ac0439076b3",
          "message": "ci: log the Component follower at debug level (#163)",
          "timestamp": "2026-11-17T11:06:44+01:00",
          "tree_id": "becfb6dd040d59e672412bc5074faa18036b91ad",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/36a8f8f5297d4ce9870eca3934439ac0439076b3"
        },
        "date": 1794910084425,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.102108,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 4.627328,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 21.736673000000003,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 1.5254649999999998,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 5.820186,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "93ad249cbeae6c1d2b9ff3bbddd5771ace8c8903",
          "message": "ci(release): use a prebuilt cargo-cyclonedx and cache cargo-packager (#165)",
          "timestamp": "2026-11-17T11:16:52+01:00",
          "tree_id": "b26a1ac35c8fa4a37e051a71ee8f5f416ae43b36",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/93ad249cbeae6c1d2b9ff3bbddd5771ace8c8903"
        },
        "date": 1794910693720,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.514004,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 6.534904,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 29.857954,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 2.191888,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 10.963465000000001,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "56d27193f0328acd0cc5349afc196110117a8a67",
          "message": "fix(ci): give the Components follower's commands the cargo registry token (#182)\n\nThe token the package proxy step sets is not visible to commands Renovate starts, so the bump command could not fetch crates ('no token found for jorisjonkers-packages'). Pass only that one variable.",
          "timestamp": "2026-11-17T11:37:43+01:00",
          "tree_id": "b1eac3e48127c857e38b43d4bc02154e9e1f3b2f",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/56d27193f0328acd0cc5349afc196110117a8a67"
        },
        "date": 1794911938371,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.080328,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 4.621842999999999,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 21.304859999999998,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 1.488261,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 5.800451,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "7ede4bcb28458f5ff32edfba20348a5647f8d8d0",
          "message": "docs(adr): components are incorporated; where packages are published (#183)",
          "timestamp": "2026-11-17T12:01:40+01:00",
          "tree_id": "c4cd7a09e529dd78b2657007c67ed05d8506e144",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/7ede4bcb28458f5ff32edfba20348a5647f8d8d0"
        },
        "date": 1794913379193,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.526224,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 6.288581,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 28.704197,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 2.141251,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 10.172638,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "b05d8e21c4abd323d07055c90cb87731acc474ed",
          "message": "fix(ci): read the cargo registry token from the job environment (#184)\n\nThe follower's bump command now sees the token but the registry answers 401: the proxy step writes the token in the form cargo expects, and the secret is not. Pass the variable that step set.",
          "timestamp": "2026-11-17T12:06:53+01:00",
          "tree_id": "229fd475a34a0faee7d0ef2374e05344b27e0d5a",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/b05d8e21c4abd323d07055c90cb87731acc474ed"
        },
        "date": 1794913675089,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.926613,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 8.663411,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 36.663492,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 4.715333,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 11.09866,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "290081373+jorisjonkers-dev-agents[bot]@users.noreply.github.com",
            "name": "jorisjonkers-dev-agents[bot]",
            "username": "jorisjonkers-dev-agents[bot]"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "1e0b4a37d44130e6ec331e0281cc031a393fb890",
          "message": "chore(deps): bump nv-rs to v0.5.0 (#185)\n\nCo-authored-by: jorisjonkers-dev-agents[bot] <290081373+jorisjonkers-dev-agents[bot]@users.noreply.github.com>",
          "timestamp": "2026-11-17T11:14:12Z",
          "tree_id": "52a061e34e8be7454021c02408f0e8d85303fc86",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/1e0b4a37d44130e6ec331e0281cc031a393fb890"
        },
        "date": 1794914125293,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.4233959999999999,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 6.337844,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 30.126925,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 2.041991,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 8.648776999999999,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "e8acb88cd8ba4be38f7a01d3f8cba267b42ef4c5",
          "message": "fix(gui): say ready to play only when the game can start (#186)\n\n* wip: truthful ready to play\n\n* wip: readiness gates Play, settles reads without settings, explains the missing step\n\n* fix(gui): answer the Play press on either dialog answer, name a step once, settle reads without an Instance",
          "timestamp": "2026-11-17T13:32:52+01:00",
          "tree_id": "aedf2f9a1a0f55a790a3cc3bd7463a6606bb2988",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/e8acb88cd8ba4be38f7a01d3f8cba267b42ef4c5"
        },
        "date": 1794918848879,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.1194499999999998,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 4.684779,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 21.810964,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 1.548578,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 5.894111,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "da82eeaf1c7a38000963235bb768e59e845119f0",
          "message": "feat(gui): open the TTW download page and find the package for me (#187)",
          "timestamp": "2026-11-17T18:42:23+01:00",
          "tree_id": "9baa0ce5dd0cd0d856c9077120dcef4ee11f1a4b",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/da82eeaf1c7a38000963235bb768e59e845119f0"
        },
        "date": 1794937423976,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.946116,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 8.661296,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 36.424344,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 4.7122079999999995,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 10.741294,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "66275e383f60bf1ac8af4eadf226624af9a7eb04",
          "message": "fix(gui): show one version and drop known-good from the UI (#188)\n\n* fix(gui): show one version and take the known-good set out of the UI\n\n* test(gui): leave the network answer of the update check out of the registry test\n\n* fix(gui): follow main's profile and update seams after the merge",
          "timestamp": "2026-11-17T18:55:08+01:00",
          "tree_id": "9d3ac96624bc20389eb7d48a183061eb91afeb3c",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/66275e383f60bf1ac8af4eadf226624af9a7eb04"
        },
        "date": 1794938176147,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.959583,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 8.730478,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 36.529195,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 4.6329839999999995,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 11.001873,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "51e787f8248f5a0ff0ffcc2c9614f92a6282804e",
          "message": "feat(gui): copy the details of every error (#189)\n\n* feat(gui): copy the details of every error\n\n* wip\n\n* fix(gui): clear the failed status once the settings read again",
          "timestamp": "2026-11-17T19:01:35+01:00",
          "tree_id": "8da8b7d821c8d1ecd497814ab1fdd88f43f22a61",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/51e787f8248f5a0ff0ffcc2c9614f92a6282804e"
        },
        "date": 1794938567608,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.092964,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 4.625882000000001,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 21.567262,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 1.49378,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 5.85272,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "d412a152916d93b592777c0ae6f731c95abbe722",
          "message": "fix(gui): search Downloads once without a home folder (#192)\n\n* fix(gui): search the Downloads folder once when there is no home folder\n\n* test(gui): wait for the update answer on screen instead of a fixed number of frames",
          "timestamp": "2026-11-17T19:19:15+01:00",
          "tree_id": "9c563a45f7dfb62340af871f7ff571bd867353b7",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/d412a152916d93b592777c0ae6f731c95abbe722"
        },
        "date": 1794939629019,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.085582,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 4.628972,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 21.468883,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 1.482489,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 6.12256,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "7b99b8c017e731e0b44969beb7979cbcff496919",
          "message": "feat(gui): no command lines on Versions, Home and dialogs (#200)\n\n* feat(gui): show no command lines on Versions, Home, Settings and dialogs\n\n* fix(gui): say the engine is installed without its tool name",
          "timestamp": "2026-11-17T20:07:15+01:00",
          "tree_id": "1e1743457f2e6e594385b5debae6bb7688975eb1",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/7b99b8c017e731e0b44969beb7979cbcff496919"
        },
        "date": 1794942517249,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.089311,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 4.631049,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 21.759366,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 1.500499,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 6.62078,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "116109e3040e16c99ed60300708d23392c16aa28",
          "message": "feat(gui): show no command lines on the LOD page (#217)",
          "timestamp": "2026-11-17T20:33:41+01:00",
          "tree_id": "9623928f0af04f2b8f47444115a7cf8c899bf47e",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/116109e3040e16c99ed60300708d23392c16aa28"
        },
        "date": 1794944096436,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.9519069999999998,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 8.725857999999999,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 37.200641,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 4.74914,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 11.400864,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "625bf7fd2084c29d8ca6d3c324be0c11579de9c2",
          "message": "feat(gui): show no command lines on the Load order page (#218)",
          "timestamp": "2026-11-17T20:58:45+01:00",
          "tree_id": "f62ce93c54b2d5d8cfa98e13021f824b2c99fdd7",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/625bf7fd2084c29d8ca6d3c324be0c11579de9c2"
        },
        "date": 1794945601979,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.1594680000000002,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 4.898625,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 22.309359,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 1.516558,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 7.77938,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "f4fa06a471fa1141a5a45a8d10675b4f19832bbc",
          "message": "feat(gui): show no command lines in the TTW flow (#219)",
          "timestamp": "2026-11-17T21:25:14+01:00",
          "tree_id": "b52d4afb92507e03617d578485a5f481bbdafb02",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/f4fa06a471fa1141a5a45a8d10675b4f19832bbc"
        },
        "date": 1794947178610,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.7029720000000002,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 7.5465,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 29.974896,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 3.90436,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 10.074744,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "5280df257ef159f6bb031bdd5ffb2e881bd797ca",
          "message": "feat(gui): show no command lines in the setup wizard (#220)",
          "timestamp": "2026-11-17T21:43:34+01:00",
          "tree_id": "3f78449dd4a8ad5e41b0e668dd09edbab66ddee8",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/5280df257ef159f6bb031bdd5ffb2e881bd797ca"
        },
        "date": 1794948283594,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.6452630000000001,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 7.281821,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 29.483462,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 3.771782,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 9.522285,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "3ffdd65076d01fa13d7eb63987778bfadeae65ef",
          "message": "fix(gui): use the found TTW package only after it is saved (#221)",
          "timestamp": "2026-11-17T22:00:27+01:00",
          "tree_id": "a25ab3ef195d74e8eda8e7f21cca05b2169aa136",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/3ffdd65076d01fa13d7eb63987778bfadeae65ef"
        },
        "date": 1794949295796,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.95028,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 8.642768,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 36.40583,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 4.6163289999999995,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 10.364134,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "edffb368f375ab9caaaa00447bca6cb1d8028612",
          "message": "fix(gui): end a chained job as its second command ended (#222)",
          "timestamp": "2026-11-17T22:27:03+01:00",
          "tree_id": "29e7ae8cfbd58b5b04dd0fd9728bcea1320cb4c6",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/edffb368f375ab9caaaa00447bca6cb1d8028612"
        },
        "date": 1794950895305,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.100611,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 4.631698,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 21.416744,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 1.52001,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 5.809026,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "dca2e32ebf2849a021e140471561fa1d526cd5c6",
          "message": "feat(gui): check a TTW package by name, size and contents (#223)",
          "timestamp": "2026-11-17T22:31:28+01:00",
          "tree_id": "f0033e999d770137178a3315b41b0b958aa7464a",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/dca2e32ebf2849a021e140471561fa1d526cd5c6"
        },
        "date": 1794951165946,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.105099,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 4.643643,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 21.296305,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 1.536082,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 5.9700370000000005,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "ba7ef9341d31caeedae4405539d3c2750e0c1ea3",
          "message": "feat(gui): tell when a download is complete (#224)",
          "timestamp": "2026-11-17T22:52:26+01:00",
          "tree_id": "145557f2581ca8b32fa38ffa33e19483ec68d332",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/ba7ef9341d31caeedae4405539d3c2750e0c1ea3"
        },
        "date": 1794952419084,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.9649590000000001,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 8.785438,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 37.450134000000006,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 4.765145,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 11.396513,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "0d3065ecd0cacedcbd5efa104372981aa1fb2687",
          "message": "test(gui): fail when a page shows a command line (#225)",
          "timestamp": "2026-11-17T23:08:17+01:00",
          "tree_id": "c1e33b37746cf9b8bb72e2dced285afa4c8713b5",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/0d3065ecd0cacedcbd5efa104372981aa1fb2687"
        },
        "date": 1794953376497,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 2.3545939999999996,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 10.544429,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 45.83983,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 4.873528,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 13.092968,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "26763cc8d61d5626ce4b9f8642494828cd601281",
          "message": "test(gui): check that every page fits its window and document the smallest size (#226)",
          "timestamp": "2026-11-17T23:19:14+01:00",
          "tree_id": "9aaa447290844f292ebbf430ca82768faa3e63df",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/26763cc8d61d5626ce4b9f8642494828cd601281"
        },
        "date": 1794954038102,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.394464,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 5.969921,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 27.915257,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 2.0565100000000003,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 8.972268,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "acc63e16a9f24d0e273071cc02ba075f0b662634",
          "message": "feat(gui): find the newest valid TTW package over several folders (#228)",
          "timestamp": "2026-11-17T23:27:59+01:00",
          "tree_id": "5bddaf2f92892402357dbacb6b8bbf0cfdf73228",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/acc63e16a9f24d0e273071cc02ba075f0b662634"
        },
        "date": 1794954559857,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.0801260000000001,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 4.632425,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 21.628729,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 1.496547,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 6.028468999999999,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "e4548b08fb25dd29ca02dce922f2be3cc8e443c6",
          "message": "fix(gui): fit the Home page to the smallest window (#229)",
          "timestamp": "2026-11-17T23:40:45+01:00",
          "tree_id": "079ddbed73b9d89fd9463306b46f52af5f13fec9",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/e4548b08fb25dd29ca02dce922f2be3cc8e443c6"
        },
        "date": 1794955325716,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.0968600000000002,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 4.597708,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 21.29882,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 1.502834,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 5.944703,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "4dbcce1997ab9c9c36bdaa680d62bf2dad880397",
          "message": "fix(gui): fit the Versions page to the smallest window (#230)",
          "timestamp": "2026-11-17T23:57:14+01:00",
          "tree_id": "640492fdac62adf80ea788c0c23cfb31d4eab779",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/4dbcce1997ab9c9c36bdaa680d62bf2dad880397"
        },
        "date": 1794956293868,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.58133,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 7.036002000000001,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 28.395508,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 3.680968,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 9.201825,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "030560cfe02005c79a232a77e2a510d24848d4b6",
          "message": "fix(gui): fit the LOD page to the smallest window (#231)",
          "timestamp": "2026-11-18T00:50:13+01:00",
          "tree_id": "047a1ddfd82fdafdc99c0d274c3f57098a8883f9",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/030560cfe02005c79a232a77e2a510d24848d4b6"
        },
        "date": 1794959482651,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.945755,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 8.659475,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 36.371735,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 4.715536,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 10.424106,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "da85974c671b0c8417fd9815cda5f384fc6e8d3b",
          "message": "fix(gui): fit the Load order page to the smallest window (#232)\n\n* fix(gui): fit the Load order page to the smallest window\n\n* chore: format the known list after the merge",
          "timestamp": "2026-11-18T00:57:10+01:00",
          "tree_id": "b4ca896d4a8999ef8481a925d2a6ae96555c54d1",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/da85974c671b0c8417fd9815cda5f384fc6e8d3b"
        },
        "date": 1794959904070,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.1256140000000001,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 4.702123,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 21.871173000000002,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 1.497751,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 7.755013,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "e7a57b772b0d4924742b2e342e00a86a630ec653",
          "message": "fix(gui): fit the Settings page to the smallest window (#233)",
          "timestamp": "2026-11-18T01:10:05+01:00",
          "tree_id": "b5d8765f6bb72869e3e6f35b2d838556f6f83717",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/e7a57b772b0d4924742b2e342e00a86a630ec653"
        },
        "date": 1794960686386,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 2.334867,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 10.459902,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 45.602594,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 4.782526,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 13.073091999999999,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "8a1390e2dc863456e880f05b02f525ff69acb332",
          "message": "fix(gui): fit the TTW flow page to the smallest window (#234)\n\n* fix(gui): fit the TTW flow page to the smallest window\n\n* chore: snapshots after the merge",
          "timestamp": "2026-11-18T01:27:32+01:00",
          "tree_id": "0ba2a47edea9cc22e048c9016eb5261bef6260cb",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/8a1390e2dc863456e880f05b02f525ff69acb332"
        },
        "date": 1794961734834,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.12757,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 4.700626000000001,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 21.710922,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 1.5077109999999998,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 6.311735,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "e4b5123777ef6f950da933dc1431e058deb85c76",
          "message": "test(gui): see the page change after a fixed number of frames (#236)",
          "timestamp": "2026-11-18T01:43:37+01:00",
          "tree_id": "196d308559f969c91706ea55c469dd869734e105",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/e4b5123777ef6f950da933dc1431e058deb85c76"
        },
        "date": 1794962685614,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.73093,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 7.966167999999999,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 33.397973,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 4.101528,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 11.614391,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "d9e9cb29fcd7a9c047cb1f1397d675024a663b67",
          "message": "fix(gui): fit the Setup wizard page to the smallest window (#237)",
          "timestamp": "2026-11-18T01:50:58+01:00",
          "tree_id": "5a1b3d5d742074ec168f358ba2084f37564e61c5",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/d9e9cb29fcd7a9c047cb1f1397d675024a663b67"
        },
        "date": 1794963133489,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.949484,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 8.729189,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 37.018418999999994,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 4.6343369999999995,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 11.428954,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "398676874caf293652ae83685d5aa13d58633a59",
          "message": "feat(gui): watch Downloads for the TTW package once the user agrees (#240)",
          "timestamp": "2026-11-18T02:05:16+01:00",
          "tree_id": "de0c5eed1f67256b7a4d2826587c3c6c8bdcf2af",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/398676874caf293652ae83685d5aa13d58633a59"
        },
        "date": 1794963991958,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 2.3807,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 10.49745,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 46.407424000000006,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 4.5857600000000005,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 12.920178,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "7399eb55925a2174614d072eba684406d24a77fd",
          "message": "feat(gui): search the folders Settings points at for the TTW package (#241)",
          "timestamp": "2026-11-18T02:19:41+01:00",
          "tree_id": "43e4d93c9fc39330c2ef5e64a5fb6889f4dd6d2b",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/7399eb55925a2174614d072eba684406d24a77fd"
        },
        "date": 1794964853665,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.1253199999999999,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 4.711663,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 21.874036999999998,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 1.505237,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 6.1057760000000005,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "7f277966e02b21e29dbfe98c0054fe448445155b",
          "message": "feat(gui): unpack a TTW package that arrives in an archive (#242)\n\n* feat(gui): unpack a TTW package that arrives in an archive\n\n* fix(gui): keep watching when a settled package does not check out yet",
          "timestamp": "2026-11-18T02:33:04+01:00",
          "tree_id": "a1e1312263968fbce4a389f7bbc54ba54b5d93fc",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/7f277966e02b21e29dbfe98c0054fe448445155b"
        },
        "date": 1794965656682,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.128998,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 4.661592,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 21.583175,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 1.516512,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 6.119715,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "29139614+renovate[bot]@users.noreply.github.com",
            "name": "renovate[bot]",
            "username": "renovate[bot]"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "6b77a9656f71c4489ffbb19f0e81bb0f8568a744",
          "message": "fix(deps): pin rust crate ctrlc to =3.5.2 (#243)\n\nCo-authored-by: renovate[bot] <29139614+renovate[bot]@users.noreply.github.com>",
          "timestamp": "2026-11-18T06:04:50Z",
          "tree_id": "9a868f3c4725190bba0f87efe27123fd52600b95",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/6b77a9656f71c4489ffbb19f0e81bb0f8568a744"
        },
        "date": 1794981955312,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.5679299999999998,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 7.028236000000001,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 29.209008,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 3.7536739999999997,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 9.921479,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "08397846d1b7950343bcd27caeb8b0ff57c2d42d",
          "message": "docs(adr): name each package after its repository (#244)",
          "timestamp": "2026-11-18T07:13:17+01:00",
          "tree_id": "da3b5e0e32e484826d248629966d20728ec93769",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/08397846d1b7950343bcd27caeb8b0ff57c2d42d"
        },
        "date": 1794982477493,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 2.3366979999999997,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 10.346349,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 44.918118,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 4.728509,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 13.346463,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "b51f6b8abc56d19d25227dd096e85d24ed978d55",
          "message": "build: Rust 1.100 and a 7-day crate cooldown (#245)\n\nRenovate now waits seven days before proposing a crates.io release, as Cargo already does for resolution (.cargo/config.toml). The organisation's own git dependencies keep their existing rule. The toolchain and rust-version were already 1.100.",
          "timestamp": "2026-11-18T07:28:15+01:00",
          "tree_id": "b350aa60c2f1e1d488ebb08f9b6e854511f83ba2",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/b51f6b8abc56d19d25227dd096e85d24ed978d55"
        },
        "date": 1794983381161,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.495581,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 6.259196,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 28.564504,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 2.1035950000000003,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 9.674062000000001,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "fa16ee176d58f09ab6052913a4713c5d74baa6c1",
          "message": "ci: build without the package proxy (#246)\n\nBuilds fetch crates from crates.io directly. The estate packages proxy is no longer used, so every setup-package-proxy step is removed from the workflows, and the PACKAGES_PROXY_TOKEN secret is no longer passed to the repository hygiene guard.\n\nThe 7-day cooldown in .cargo/config.toml and the Renovate minimumReleaseAge for crates are the protection that the proxy's minimum age used to give.\n\nThe hygiene guard's package-proxy-guard input is removed too, so the shared guard falls back to its default report mode. It now reports installs outside the proxy without failing the job.",
          "timestamp": "2026-11-18T07:38:15+01:00",
          "tree_id": "1d84a3e7fcc327f6542116497a44ca457d5d128c",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/fa16ee176d58f09ab6052913a4713c5d74baa6c1"
        },
        "date": 1794984004424,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.097152,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 4.637251,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 21.754373,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 1.49499,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 5.745789,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "290081373+jorisjonkers-dev-agents[bot]@users.noreply.github.com",
            "name": "jorisjonkers-dev-agents[bot]",
            "username": "jorisjonkers-dev-agents[bot]"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "a9cc69bedf052bc839bb96e39495a73d65529443",
          "message": "chore(deps): bump lodwright-rs to v0.4.0 (#247)\n\nCo-authored-by: jorisjonkers-dev-agents[bot] <290081373+jorisjonkers-dev-agents[bot]@users.noreply.github.com>",
          "timestamp": "2026-11-18T07:46:54+01:00",
          "tree_id": "efeda49e98ca4790da46b8feec6d264cd92251d9",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/a9cc69bedf052bc839bb96e39495a73d65529443"
        },
        "date": 1794984491897,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.083642,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 4.675396,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 21.397464000000003,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 1.495524,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 6.127673,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "1d727158e3f2153ed7512f600b9a8a1033c5debd",
          "message": "chore(deps): bump the Components to their new releases (#252)\n\n* chore(deps): bump nvmod to v0.7.0\n\n* chore(deps): bump ttwright-rs to v0.4.0\n\n---------\n\nCo-authored-by: jorisjonkers-dev-agents[bot] <290081373+jorisjonkers-dev-agents[bot]@users.noreply.github.com>",
          "timestamp": "2026-11-18T08:31:27+01:00",
          "tree_id": "d122f08354b8edf12b0c5e61760deb22eefdbcbb",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/1d727158e3f2153ed7512f600b9a8a1033c5debd"
        },
        "date": 1794987168303,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 2.3249999999999997,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 10.552387,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 45.888645,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 4.650543,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 12.557649000000001,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "290081373+jorisjonkers-dev-agents[bot]@users.noreply.github.com",
            "name": "jorisjonkers-dev-agents[bot]",
            "username": "jorisjonkers-dev-agents[bot]"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "d4f9cfe1877a63120252f8ec50f539a858a05d09",
          "message": "chore(deps): bump nv-rs to v0.6.0 (#248)\n\nCo-authored-by: jorisjonkers-dev-agents[bot] <290081373+jorisjonkers-dev-agents[bot]@users.noreply.github.com>\nCo-authored-by: J.W. Jonkers <info@jorisjonkers.dev>",
          "timestamp": "2026-11-18T07:49:28Z",
          "tree_id": "3c2e973b90b6f4b68f595d408a4b5b225a47756a",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/d4f9cfe1877a63120252f8ec50f539a858a05d09"
        },
        "date": 1794988233443,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.727696,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 7.679674,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 31.347696000000003,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 4.042682,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 11.002932999999999,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "a38ae6f76b4dfbed418f20b68513b35e39bfe8c1",
          "message": "docs(adr): the game run is the one child process, started from raul's own binary (#261)",
          "timestamp": "2026-11-18T09:11:23+01:00",
          "tree_id": "9748cd28a6ffa315c9d4db8dea480a37794055f3",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/a38ae6f76b4dfbed418f20b68513b35e39bfe8c1"
        },
        "date": 1794989570843,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 2.411546,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 10.677956,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 47.628471,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 4.921435,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 13.761033000000001,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "0416fa826ec49337a2c928b55e5b288f71cb93ed",
          "message": "refactor: remove the code that reads the Known-good set (#257)\n\n* refactor: remove the code that reads the Known-good set\n\n* ci: follow the Components without the Known-good set\n\n* test: cover the text and the usage error of raul version",
          "timestamp": "2026-11-18T09:14:44+01:00",
          "tree_id": "e0803a0e1b657763c4e7976217bf63f5fe494fbd",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/0416fa826ec49337a2c928b55e5b288f71cb93ed"
        },
        "date": 1794989766847,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.088436,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 4.678947999999999,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 21.337836999999997,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 1.496837,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 5.99292,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "8099a86a059490982fe476bdd34e4d7dd5a22399",
          "message": "docs: the submodule pins are the set of Component versions (#262)\n\n* refactor: remove the code that reads the Known-good set\n\n* ci: follow the Components without the Known-good set\n\n* docs: the submodule pins and the lock files are the set of Component versions",
          "timestamp": "2026-11-18T09:21:59+01:00",
          "tree_id": "a02d420531f3523adcc43c5dedf0203d0a721a2a",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/8099a86a059490982fe476bdd34e4d7dd5a22399"
        },
        "date": 1794990199892,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.1375300000000002,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 4.7002440000000005,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 21.885516,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 1.502532,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 6.1487,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "02ffd228fc375dae15f97a5edf24c53f3ebf2ffd",
          "message": "feat(drivers): run ttwright's install in process (#264)\n\n* feat(drivers): run ttwright's install in process\n\n* ci: build in a short folder on Windows, where the path limit stops a native dependency\n\n* fix(deps): keep cc at 1.2.62, which builds directxtex on Windows\n\n* build(deny): allow the licences ttwright-core's dependencies use\n\n* build(deny): allow LGPL-3.0 under the id the LAME bindings declare",
          "timestamp": "2026-11-18T10:27:21+01:00",
          "tree_id": "2b3a55b0bb8219c880720d38cd7a6170a9bc6d14",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/02ffd228fc375dae15f97a5edf24c53f3ebf2ffd"
        },
        "date": 1794994228428,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 2.307829,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 10.472627,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 45.469404,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 5.08869,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 12.538307,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "46add0211442f008c1fa79729581c1cb3e1dd8b8",
          "message": "feat(gui): add InProcessExec, an Exec that runs raul in this process (#268)\n\n* feat(gui): add InProcessExec, an Exec that runs raul in this process\n\n* fix(gui): reset the cancel flag on every path and keep streamed output when a run is stopped\n\n* build(gui): lock ttwright-core's dependencies, with cc kept at 1.2.62\n\n* build(deny): allow the licences ttwright-core's dependencies use in the GUI workspace",
          "timestamp": "2026-11-18T10:52:24+01:00",
          "tree_id": "138e45ad946650415cc6cf78f2bf6bc2133ae9f9",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/46add0211442f008c1fa79729581c1cb3e1dd8b8"
        },
        "date": 1794995630925,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 2.447154,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 11.193641000000001,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 46.957001,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 6.533551,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 13.54221,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "292c68557341fc5fef9e1c45c3497b2ce49d136a",
          "message": "docs(adr): raul orchestrates; nvmod manages mods; no standalone nvmod setup or GUI (#277)\n\nRecord the owner decision of 2026-11-18 as ADR-0019. It supersedes the\nconflicting parts of ADR-0002, ADR-0003, ADR-0016's nvmod row and REORG\nsection 12 decision 5. REORG gains a status section: M1 is complete and\nM2 runs now in the new order.",
          "timestamp": "2026-11-18T11:02:05+01:00",
          "tree_id": "c18c0087b8ee2799a17faff86c509beb3ece884e",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/292c68557341fc5fef9e1c45c3497b2ce49d136a"
        },
        "date": 1794996206821,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.8771470000000001,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 8.624416,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 36.935140999999994,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 4.522418999999999,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 18.68691,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "d193bb07c887fe23f6ba949f536e71089ee89236",
          "message": "feat(drivers): install TTW through ttwright linked into raul (#270)",
          "timestamp": "2026-11-18T11:03:28+01:00",
          "tree_id": "5b6f57d3c2bf296a9aa46e5f5864d41a80c6618b",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/d193bb07c887fe23f6ba949f536e71089ee89236"
        },
        "date": 1794996302542,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.449313,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 6.426318,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 29.857257,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 2.1475359999999997,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 9.806828999999999,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "290081373+jorisjonkers-dev-agents[bot]@users.noreply.github.com",
            "name": "jorisjonkers-dev-agents[bot]",
            "username": "jorisjonkers-dev-agents[bot]"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "8809928fc452b8ef6937c692def5012b2c2fa15a",
          "message": "chore(main): release 0.4.0 (#164)\n\nCo-authored-by: jorisjonkers-dev-agents[bot] <290081373+jorisjonkers-dev-agents[bot]@users.noreply.github.com>",
          "timestamp": "2026-11-18T12:12:27+01:00",
          "tree_id": "758017e142a51c9e88528e6ba7e859b7dc96c316",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/8809928fc452b8ef6937c692def5012b2c2fa15a"
        },
        "date": 1795000419699,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.904277,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 8.695319,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 37.58082,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 5.136593,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 10.918796,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "66c5350f34ee492ac78082064d03a22020bd1b8f",
          "message": "build: move to nvmod v0.8.0, nv-rs v0.7.0 and lodwright-rs v0.4.1 (#279)",
          "timestamp": "2026-11-18T12:29:32+01:00",
          "tree_id": "e62cf251fcb61acf5f75e6519459a9866b544058",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/66c5350f34ee492ac78082064d03a22020bd1b8f"
        },
        "date": 1795001445491,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.6687500000000002,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 7.656325000000001,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 31.048927,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 4.257897,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 10.296244,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "adb9498e479547d0cd2976a6c2f33cdca5ffc8ca",
          "message": "build: move to nvmod v0.8.1, ttwright-rs v0.4.2 and lodwright-rs v0.4.2 (#281)",
          "timestamp": "2026-11-18T13:24:30+01:00",
          "tree_id": "64c8ba003f1edd1a9ac794547acdb93ed43ee07c",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/adb9498e479547d0cd2976a6c2f33cdca5ffc8ca"
        },
        "date": 1795004761414,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 2.281183,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 10.459090000000002,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 46.617309000000006,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 5.1106620000000005,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 13.457913,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "ab64d4bd339637f46e7fa91f629b291583c2b2ac",
          "message": "refactor(runner): extend the process guard to every crate and tool (#282)\n\nThe guard that keeps std::process::Command in raul-runner now scans the tests and build scripts of every Toolbox crate, the GUI workspace's member crates and the developer tools. The few files that start the built raul binary or run git are allow-listed, each with a one-line reason, and an entry that no longer starts a process fails the test.",
          "timestamp": "2026-11-18T18:46:36+01:00",
          "tree_id": "b3642fb70646de1283ca549369b8c3be0aa08a66",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/ab64d4bd339637f46e7fa91f629b291583c2b2ac"
        },
        "date": 1795024083757,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 2.303295,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 10.473905,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 45.720265000000005,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 5.087737,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 13.057746999999999,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "6a32f9574e6947fad24c47cee1494aa0a97be04c",
          "message": "refactor: drop the ttwright program path (#283)\n\n* refactor: drop the ttwright program path (round 1)\n\n* test: drive raul ttw through the in-process install\n\n* refactor: keep the ttwright event-line reader to the tail test and format\n\n* test(gui): drive the TTW flow through the in-process install\n\n* docs: say that ttwright runs in process, and make the cancel tests deterministic\n\nttwright runs in raul's own process since the program path was removed, so the descriptions of raul ttw and its result Contract now say so. The error codes nothing produces any more are marked as kept for older result documents; no code, field or schema version changed.\n\nThe cancel tests wait for the first asset ttwright writes, polled every 5 ms, instead of the third file, so the stop lands early in a 4000-asset install that takes seconds. Unused TTWRIGHT_RESULT_VERSIONS and a duplicate rebinding are removed, and a test pins that --ttwright is refused as an unknown option.\n\n* docs: say that ttwright is linked and lodwright still runs as a program\n\n* fix(drivers): stop the watcher thread when the in-process install panics\n\n* test: tighten the ttw cancel assertions and say a timeout ends as cancelled",
          "timestamp": "2026-11-18T19:45:01+01:00",
          "tree_id": "ff737c654ae5311f1eaa40736813c486e0890bce",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/6a32f9574e6947fad24c47cee1494aa0a97be04c"
        },
        "date": 1795027583699,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 2.170147,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 9.608764,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 38.145443,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 5.286476,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 11.332208,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "1047abe506acbf8390bd8661d877ea0e9f06c5e5",
          "message": "build: move to nvmod v0.9.0, ttwright-rs v0.4.3 and loot-rs v0.6.2 (#284)\n\nnvmod v0.9.0 carries the doctor, conflicts and tree jobs and links loot-rs v0.6.2, so loot-rs moves with it. ttwright-rs v0.4.3 holds cc below 1.9 for Windows builds and no longer uses chrono, so the advisory exception for it leaves deny.toml.",
          "timestamp": "2026-11-18T20:34:13+01:00",
          "tree_id": "d5f1fc4a5b01010bfb55b5083e53b88beeee7e2b",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/1047abe506acbf8390bd8661d877ea0e9f06c5e5"
        },
        "date": 1795030670963,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 2.318979,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 10.531749999999999,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 46.091611,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 7.1382959999999995,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 13.491869,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "fe96385068501c9e3357ced31b8d279e76c3ef15",
          "message": "feat(drivers): generate LOD through lodwright in process (#285)\n\n* feat(drivers): generate LOD through lodwright's library API in process\n\nraul calls lodwright-api from its own process instead of starting the\nlodwright program. Progress from the library becomes raul events, and a\nstop request or the timeout cancels the call through its cancel token.\nA watcher thread ends with the call, also when the call panics, through\na drop guard. The Profile's request is passed as a typed request, so no\nrequest file is written.\n\nraul lod generate loses --lodwright, the bundled program lookup and the\nprogram's version check. The TTW event-tail helpers that only the\nprogram path used are removed with their test.\n\n* test: run raul lod generate against the linked lodwright\n\nThe LOD tests used a fake lodwright shell script. They now generate a\nsynthetic world with lodwright's test kit: success, an up-to-date second\nrun, a replaced Mod, refusals reported by lodwright, a dry run and bad\ninputs, and that nvmod never runs. Cancel and resume run in process; a\nstop request is tested in its own binary because the stop flag is\nprocess wide. The GUI's LOD flow runs the same way, without a fake\nprogram, and its registry expectation for LOD generation follows the\nlinked generation. The real-program test is removed with its feature.\n\n* docs(contracts): describe lodwright as called in process\n\nDescriptions and the contract README only; the schema's shape, codes and\nversion are unchanged. The CI step that ran the real lodwright program\nis removed with the feature it used.\n\n* fix(drivers): keep the symlink tests unix-only and allow the synthetic-height casts\n\n* build(gui): allow esplugin's GPL-3.0 licence for the test-only lodwright-testkit\n\n* test(gui): size the stop test's world for a coverage-instrumented runner\n\n* build: allow esplugin's GPL-3.0 licence for the test-only lodwright-testkit",
          "timestamp": "2026-11-18T21:31:45+01:00",
          "tree_id": "81535c3f06f4b91e348b9f47abd96a1ef4f7e47e",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/fe96385068501c9e3357ced31b8d279e76c3ef15"
        },
        "date": 1795034136427,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 2.25265,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 10.357417,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 45.532825,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 5.013914000000001,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 12.300099,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "ac540fba3164d54db4db552d47f85469892a37b2",
          "message": "feat(core): setup job that plans and runs nvmod's mod jobs (#288)\n\n* feat(core): add the setup job that plans and runs nvmod's mod jobs in order\n\n* fix(core): clear the stop bridge on unwind and document the engine boundary\n\n* build(gui): record the new raul-core dependencies in the lock file",
          "timestamp": "2026-11-18T22:02:14+01:00",
          "tree_id": "3d3579d505b1732b34bcf0363e00b78fff916765",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/ac540fba3164d54db4db552d47f85469892a37b2"
        },
        "date": 1795035819243,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.914342,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 8.763074,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 37.063001,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 5.094475999999999,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 11.21866,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "c8505b2716b3e529c658c76a85e17fc2c1848cf7",
          "message": "fix(ci): let the Component follower see the pinned releases (#290)\n\n* fix(ci): give the Component follower a tracked pin file to read\n\nRenovate lists files with git and never sees inside a submodule, so the managers that read components/<name>/.release-please-manifest.json found 0 package files. The pinned release is now also written in components/<name>.version, which bump-component.sh updates and check-submodules.sh compares with the submodule.\n\n* fix(ci): fail when a followed Component has no pin file, and write the pin safely\n\n* docs(ci): say that the submodule check needs jq",
          "timestamp": "2026-11-18T22:20:27+01:00",
          "tree_id": "a84e9048911e7243b39386e70a0d0bf1dc5b7b56",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/c8505b2716b3e529c658c76a85e17fc2c1848cf7"
        },
        "date": 1795036908989,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.9286159999999999,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 8.758327,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 37.383465,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 5.159988,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 11.126009,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "c860246f7f70d46f95f346779d2f896d653311ab",
          "message": "feat(gui): run Undo as a direct job under the Instance lock (#291)\n\n* feat(gui): run Undo as a direct job under the Instance lock\n\n* fix(gui): refuse an Undo with no Instance and say when the lock is held by this program\n\n* test(gui): the lock is held while a direct job runs",
          "timestamp": "2026-11-18T22:25:56+01:00",
          "tree_id": "4f106e5d4ba7471f68473c16afa20abaadbc0593",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/c860246f7f70d46f95f346779d2f896d653311ab"
        },
        "date": 1795037250168,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 2.2871129999999997,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 10.440227,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 45.813072000000005,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 5.144948,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 12.825656,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "290081373+jorisjonkers-dev-agents[bot]@users.noreply.github.com",
            "name": "jorisjonkers-dev-agents[bot]",
            "username": "jorisjonkers-dev-agents[bot]"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "87da4f54a26eda83cac0398c02ef4c30bd11817a",
          "message": "chore(deps): bump nv-rs to 0.8.0 (#293)\n\nCo-authored-by: jorisjonkers-dev-agents[bot] <290081373+jorisjonkers-dev-agents[bot]@users.noreply.github.com>",
          "timestamp": "2026-11-18T21:27:28Z",
          "tree_id": "20905560c32fd66b6cfc4515257143a786f6ebeb",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/87da4f54a26eda83cac0398c02ef4c30bd11817a"
        },
        "date": 1795037348818,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 2.297557,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 10.52569,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 46.584058,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 5.080365,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 13.139863,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "a1fbb350d4507b174ff2066cf1b91430f3068b07",
          "message": "feat(core): setup resume journal taking over nvmod setups (#292)\n\n* feat(core): setup resume journal that takes over an unfinished nvmod setup\n\n* fix(core): journal takeover order, plan check and complete flag",
          "timestamp": "2026-11-18T22:38:38+01:00",
          "tree_id": "ca16ae5cdca381d371a8aa4d894e77960f93e4d7",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/a1fbb350d4507b174ff2066cf1b91430f3068b07"
        },
        "date": 1795038145767,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.4257300000000002,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 6.099768,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 28.445417,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 2.075771,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 8.877555000000001,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "b70f398ad9fadaf4329c2cedc228a78d95d00b3b",
          "message": "feat(gui): run the read-only actions as direct jobs (#295)\n\n* feat(gui): run conflicts and tree as direct jobs\n\n* feat(gui): run the Doctor as a direct job\n\n* refactor(gui): key direct jobs by the registry command id\n\n* feat(gui): run verify as a direct job\n\n* feat(gui): run the plugin list as a direct job\n\n* test(gui): satisfy clippy in the direct read tests\n\n* test(gui): drop an unused import\n\n* fix(gui): keep the usage error of a bad severity and test the flags of the read jobs\n\n* build: keep the nv-rs pin of main\n\n* fix(gui): a failed read is a refusal, not a rolled-back step",
          "timestamp": "2026-11-18T23:11:50+01:00",
          "tree_id": "89d47c0cfd3bf996d9d7d5cd4b4f4a95e18b4c97",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/b70f398ad9fadaf4329c2cedc228a78d95d00b3b"
        },
        "date": 1795039999663,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.6696739999999999,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 7.610892,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 30.62425,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 4.260105,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 10.110782,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "e26c5347568406f152fa8aade8242d25061eb982",
          "message": "feat(core): engine step installs nv-rs in process (#297)\n\n* feat(core): engine step installs nv-rs in process through the install library\n\n* fix(core): stop the engine install on cancel and read NVMOD_CARGO\n\n* test(core): run the installed fake engine through the runner",
          "timestamp": "2026-11-18T23:37:27+01:00",
          "tree_id": "052f307f0ee51648426acf92caee3b7c83953e27",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/e26c5347568406f152fa8aade8242d25061eb982"
        },
        "date": 1795041546216,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 2.282171,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 10.476999000000001,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 46.103402,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 5.1650849999999995,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 12.568117,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "f3bc9de88d68c8e6bf9df60f7d9a1f66deaddb25",
          "message": "feat(deps): follow nvmod and drop the extract tool (#299)\n\n* feat(deps): follow nvmod in reading archives in process and drop the extract tool\n\n* fix(gui): stop offering rar archives and an outside tool for TTW packages\n\n* test(core): an old setup request with extract_tool still reads",
          "timestamp": "2026-11-19T00:04:13+01:00",
          "tree_id": "35ff23a49a54ee4f6266a2ef2bcc187af5577c56",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/f3bc9de88d68c8e6bf9df60f7d9a1f66deaddb25"
        },
        "date": 1795043162854,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.422276,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 6.553239,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 31.726676,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 2.1661319999999997,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 9.687206999999999,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "290081373+jorisjonkers-dev-agents[bot]@users.noreply.github.com",
            "name": "jorisjonkers-dev-agents[bot]",
            "username": "jorisjonkers-dev-agents[bot]"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "c8ccceed2d197de04f23ed993e33a001a2197210",
          "message": "chore(deps): bump nvmod to 0.10.0 (#301)\n\nCo-authored-by: jorisjonkers-dev-agents[bot] <290081373+jorisjonkers-dev-agents[bot]@users.noreply.github.com>",
          "timestamp": "2026-11-18T23:37:16Z",
          "tree_id": "b2591dc7876f40a0cbd0bc5b25ce057265e92492",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/c8ccceed2d197de04f23ed993e33a001a2197210"
        },
        "date": 1795045129722,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 2.446852,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 11.235261,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 46.931656000000004,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 6.372193,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 13.238541,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "173d464eda5245cb3db6894ea338dbe4291e15cd",
          "message": "feat(gui): run Mods change, target and profile creation in process (#300)\n\n* feat(gui): run the Mods change, target and profile creation as direct jobs\n\n* test(gui): cover a Mods move, an unknown Mod and a locked profile creation\n\n* test(gui): the missing-profile retry runs on a real Instance\n\n* test(gui): make the unmakable-profile test independent of the host\n\n* test(gui): poll for the ready page instead of a fixed wait in the wizard test\n\n* test(gui): keep clicking Next until the Ready page is up in the wizard test\n\n* test(gui): accept both ends of a Stop that races the end of the LOD run",
          "timestamp": "2026-11-19T00:47:20+01:00",
          "tree_id": "e09db0224a917de98aa1b0bee734a06bb6b5559e",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/173d464eda5245cb3db6894ea338dbe4291e15cd"
        },
        "date": 1795045728163,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.896553,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 8.683105,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 36.770269,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 5.082661,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 11.108104,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "010a3c199d2cc53ac6628820697f074d6c0b52b7",
          "message": "feat(setup): raul setup and the wizard run the setup job (#302)\n\n* wip: setup args and journal request\n\n* feat(cli): raul setup runs the setup job in process with a resume journal\n\n* test(cli): satisfy clippy in the setup replay\n\n* feat(gui): the setup wizard runs the setup job in process\n\n* fix(core): restart takes the lock, resume keeps the Instance, journal keeps no program paths\n\n* fix(core): name the interrupted step on a cancel and fix the engine doc\n\n* test(core): compare setup paths in their absolute form on every platform",
          "timestamp": "2026-11-19T01:18:22+01:00",
          "tree_id": "e9088629517b80b1496b40af1dc705107519538f",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/010a3c199d2cc53ac6628820697f074d6c0b52b7"
        },
        "date": 1795047581261,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.9007539999999998,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 8.698020000000001,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 36.482800000000005,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 5.0923560000000005,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 11.250403,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "0777c714079ae9367171d132acd1ceb243ccb6d7",
          "message": "feat(gui): run init, install-nv-rs, install and import-mo2 as direct jobs (#305)\n\n* feat(gui): run init, install-nv-rs, install and import-mo2 as direct jobs\n\n* fix(gui): take the automatic snapshot around an install and a Mods change, and keep the engine install tests offline\n\n* fix(gui): refuse init and install-nv-rs requests the command line would call a usage error",
          "timestamp": "2026-11-19T01:30:09+01:00",
          "tree_id": "16447e3c2bee71636543c11d91fb3d3c0ff59d23",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/0777c714079ae9367171d132acd1ceb243ccb6d7"
        },
        "date": 1795048312048,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.545105,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 6.910728,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 32.91751,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 2.297529,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 11.171930999999999,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "2b39b948f45be22eb9435bd41c542ca4415e0736",
          "message": "ci: allow the engine's licences narrowly in cargo-deny (#306)\n\n* ci: allow the engine's licences narrowly in cargo-deny\n\n* ci: widen the GPL scope check and use a portable temp file",
          "timestamp": "2026-11-19T01:34:11+01:00",
          "tree_id": "80f1c9fbe603cf293c3cfac9950d10bcb2914219",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/2b39b948f45be22eb9435bd41c542ca4415e0736"
        },
        "date": 1795048548379,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.374297,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 6.059314,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 27.956165000000002,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 2.052508,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 9.171859,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "a4e477f001369ed2ba43abc75e01b106f67615a8",
          "message": "feat(gui): link the engine's crates behind the feature engine (#308)\n\n* feat(gui): link the engine's crates behind the feature engine\n\n* fix(gui): allow the engine's licences in the GUI deny file and re-export the linked crates",
          "timestamp": "2026-11-19T03:19:51+01:00",
          "tree_id": "61951cb9f511c9c35e28644162c1c7857191c0c4",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/a4e477f001369ed2ba43abc75e01b106f67615a8"
        },
        "date": 1795054888352,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.411386,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 6.132518,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 28.083530999999997,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 2.1386209999999997,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 9.806505999999999,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "290081373+jorisjonkers-dev-agents[bot]@users.noreply.github.com",
            "name": "jorisjonkers-dev-agents[bot]",
            "username": "jorisjonkers-dev-agents[bot]"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "c9e7d8837bd592e4a11db5b2b8b71fef36361342",
          "message": "chore(deps): bump nv-rs to 0.9.0 (#312)\n\nCo-authored-by: jorisjonkers-dev-agents[bot] <290081373+jorisjonkers-dev-agents[bot]@users.noreply.github.com>",
          "timestamp": "2026-11-19T06:37:17Z",
          "tree_id": "a93de31abbef556c46f29fb9cdd87c55b44f13a6",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/c9e7d8837bd592e4a11db5b2b8b71fef36361342"
        },
        "date": 1795070324777,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.918258,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 8.767158,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 36.838558,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 5.163443,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 10.939849,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "fe6193c52e94b02b6662443ffb08c237eff8c8d7",
          "message": "ci: start the Component follower when a Component releases (#314)",
          "timestamp": "2026-11-19T08:30:19+01:00",
          "tree_id": "2a1663c11f9f56abfa7190d2bcde675c09bab797",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/fe6193c52e94b02b6662443ffb08c237eff8c8d7"
        },
        "date": 1795073531689,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 2.356137,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 10.89071,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 48.450638,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 5.118677,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 13.594256000000001,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "d39c3415a23f1398c21a488747f0f214e947f4ff",
          "message": "feat(release): installers carry no lodwright or ttwright program; release notes list contents with checksums (#313)\n\nThe installers no longer build, bundle or smoke-test the lodwright and ttwright programs, which are linked into raul. The\nsmoke tests now fail if a package holds one. The release notes get a Contents section listing each part with its version\nand every installer file with its SHA-256, read from SHA256SUMS.",
          "timestamp": "2026-11-19T10:24:59+01:00",
          "tree_id": "cf39307c42fe2658c398f25a2b4bdd7ff67c592f",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/d39c3415a23f1398c21a488747f0f214e947f4ff"
        },
        "date": 1795080400377,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 2.451759,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 11.207937,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 47.045556000000005,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 6.516231,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 13.387013999999999,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "9f3a203e360b863ec4c242e4aa6f3edfdd2e5df5",
          "message": "chore(deps): update minor and patch dependencies, with the lock files regenerated (#318)\n\n* chore(deps): update minor and patch dependencies\n\n* fix(deps): regenerate Cargo.lock and adapt to jsonschema 0.61\n\njsonschema 0.61 turned ValidationError::instance_path into a method.\n\n* fix(deps): refresh the GUI lock for jsonschema 0.61\n\n* chore(deps): jsonschema 0.61.2\n\n---------\n\nCo-authored-by: renovate[bot] <29139614+renovate[bot]@users.noreply.github.com>",
          "timestamp": "2026-11-19T11:09:18+01:00",
          "tree_id": "25479a52404cf94cb94bb44cf8f4b4cd3aeed8a7",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/9f3a203e360b863ec4c242e4aa6f3edfdd2e5df5"
        },
        "date": 1795083176550,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.902352,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 8.647692000000001,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 36.250087,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 5.1031260000000005,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 10.651845,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "108aabfdce0c646974305862647bb8f39fa69a87",
          "message": "ci: let Renovate clone the Component submodules so Cargo.lock can be refreshed (#322)",
          "timestamp": "2026-11-19T11:19:21+01:00",
          "tree_id": "a9d8681bb09d9015634da077f963dfb6d6897cc3",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/108aabfdce0c646974305862647bb8f39fa69a87"
        },
        "date": 1795083849716,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 2.276612,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 10.387894,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 45.388444,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 5.126179,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 12.361222999999999,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "77a3ba23bce6c4952c5077a468f01650a07722f1",
          "message": "feat(gui): sort the Load order by calling nvmod's sort job directly (#269) (#321)\n\n* feat(gui): sort the Load order by calling nvmod's sort job directly (#269)\n\n* test(gui): the sort apply takes its snapshot, usage text is checked, keep-order stays a command line (#269)",
          "timestamp": "2026-11-19T11:42:39+01:00",
          "tree_id": "e703d21228794104175de76a8b3d8c1c1de0c8ff",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/77a3ba23bce6c4952c5077a468f01650a07722f1"
        },
        "date": 1795085062040,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.3910529999999999,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 6.38502,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 31.053779,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 2.183937,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 9.735816,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "290081373+jorisjonkers-dev-agents[bot]@users.noreply.github.com",
            "name": "jorisjonkers-dev-agents[bot]",
            "username": "jorisjonkers-dev-agents[bot]"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "3bddc0a9b81a9f739e0edefbf00af999a09e4820",
          "message": "chore(main): release 0.5.0 (#286)\n\nCo-authored-by: jorisjonkers-dev-agents[bot] <290081373+jorisjonkers-dev-agents[bot]@users.noreply.github.com>",
          "timestamp": "2026-11-19T12:00:09+01:00",
          "tree_id": "92170c04adaab6bc990ea852b644246fc71458ab",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/3bddc0a9b81a9f739e0edefbf00af999a09e4820"
        },
        "date": 1795086125562,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 2.340542,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 10.696202,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 47.742481000000005,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 5.487912000000001,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 13.498415,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "290081373+jorisjonkers-dev-agents[bot]@users.noreply.github.com",
            "name": "jorisjonkers-dev-agents[bot]",
            "username": "jorisjonkers-dev-agents[bot]"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "a5c1f0dcac3dc25fdf9f5a3bbc196f6df313b394",
          "message": "chore(deps): bump nvmod to 0.11.0 (#326)\n\nCo-authored-by: jorisjonkers-dev-agents[bot] <290081373+jorisjonkers-dev-agents[bot]@users.noreply.github.com>",
          "timestamp": "2026-11-19T11:11:03Z",
          "tree_id": "e330644d38dee1d799a2775b7c4845a5b46d0f5a",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/a5c1f0dcac3dc25fdf9f5a3bbc196f6df313b394"
        },
        "date": 1795086876114,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.8967420000000002,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 8.645819000000001,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 36.51861,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 5.122645,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 10.426268,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "08b8387a6af7e99b8e3532fa543dd9e75460a0d2",
          "message": "feat(update): journalled swap and rollback of an install unit (#325)\n\n* feat(update): journalled swap and rollback of an install unit\n\nThe portable core of the update flow (ADR-0020): stage the new files beside the install, swap them in with a journal\nwritten first, keep the previous version, undo an interrupted swap at start, and roll back a finished one. Synthetic\nfolders only; nothing is downloaded and no program is started.\n\nPart of #179\n\n* fix(update): lock, link refusal, durable renames and a kept rollback target in the swap\n\nPart of #179",
          "timestamp": "2026-11-19T12:21:55+01:00",
          "tree_id": "e8e273c8cbbbf555c589d6420bb3ce4cde74a581",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/08b8387a6af7e99b8e3532fa543dd9e75460a0d2"
        },
        "date": 1795087388806,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.558371,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 7.223475,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 29.963658000000002,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 3.972512,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 9.560992,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "6e68927948d2d2d0135c0c15a69e661289f31ff4",
          "message": "ci(renovate): leave loot-rs to the nvmod bump (#328)\n\nThe shared preset's first-party Cargo git rule makes the hosted Renovate app bump the loot-rs tag in Cargo.toml on its own. Here loot-rs moves with nvmod (ADR-0015): scripts/bump-component.sh takes the tag nvmod links. A lone bump builds a second loot-rs beside nvmod's, leaves components/loot-rs behind and does not refresh crates/raul-gui/Cargo.lock, as in #327.",
          "timestamp": "2026-11-19T12:33:12+01:00",
          "tree_id": "27e081176850ba2997a60fb789c6d31ffe2ce8c9",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/6e68927948d2d2d0135c0c15a69e661289f31ff4"
        },
        "date": 1795088097359,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.3764560000000001,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 6.168882,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 28.532229,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 2.086026,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 10.262022,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "f4b2f7fcb3ba05f623f9242ac075422475a56d13",
          "message": "fix(engine): plain words for the engine check, a bounded run, and tests that pin both refusals (#331)\n\n* fix(engine): plain words for the engine check, a bounded run, and tests that pin both refusals (#315)\n\n* test(engine): a neutral sample path in the engine check test (#315)",
          "timestamp": "2026-11-19T13:00:24+01:00",
          "tree_id": "c615aa142b4b65d69bad4f595fce63da4db87f37",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/f4b2f7fcb3ba05f623f9242ac075422475a56d13"
        },
        "date": 1795089746677,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 2.371324,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 10.863904,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 49.194802,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 5.591232,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 14.267464,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "bcb4485fd2044e87704dc492ddf2dbc03043afff",
          "message": "feat(lod): one marked LOD Mod per Profile that keeps its place and state (#357)\n\n* feat(lod): one marked LOD Mod per Profile that keeps its place and state\n\nThe Mod raul lod generate keeps is now Generated LOD (<Profile>), with a\n[raulGeneratedLod] marker in its meta.ini (Profile, request digest and\nlodwright version; every other key kept). A new run keeps the Mod's\nplace and enabled state, so a disabled LOD Mod stays disabled; a new or\nremoved Mod goes on top, enabled. The old shared LOD (lodwright) Mod is\nrecognised and hands its place and state to the Profile's own Mod. A\nMod of the new name without the marker is refused. raul lod mods lists\nthe generated LOD Mods of a Profile (Contract raul-lod-mods v1).\n\n* fix(lod): clippy, the LOD page wording and snapshots, meta.ini from an interrupted copy",
          "timestamp": "2026-11-19T12:28:13Z",
          "tree_id": "3dfbc75e7ac0f195e3feaa64d330f8d0fb0d023e",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/bcb4485fd2044e87704dc492ddf2dbc03043afff"
        },
        "date": 1795091618826,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 2.2947699999999998,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 10.486304,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 45.728958,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 5.140084,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 12.256576,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "a88904f2fe6d6d05c724ab5b682bdb16b0940d80",
          "message": "feat(lod): LOD settings per option, per-level terrain overrides and raul lod settings (#358)\n\n* feat(lod): allow the output folder inside a git working tree on request\n\nThe LOD output folder is refused when it lies inside a git working tree, by\nraul's plan and again by lodwright. Either `allow_in_repo = true` in the\nProfile's raul-lod.toml or `--allow-in-repo` on `raul lod plan` or\n`raul lod generate` now allows it: raul skips its own check and tells\nlodwright through GenerateRequest::allow_in_repo. The flag applies to that\nrun only and writes nothing to the settings. The refusal names both ways in\nplain words. An output folder inside the data folder stays refused.\n\nRefs #344, part of #38\n\n* feat(lod): LOD settings per option, per-level terrain overrides and raul lod settings\n\nA Profile's raul-lod.toml becomes a list of options (key, tier, kind,\nrange, default and catalogue text) in raul_drivers::lod::settings, the\nfunctions the LOD settings view will call:\n\n- show, set, unset: one option at a time. Each change is checked against\n  the option's range and then by lodwright's own Request::validate on the\n  request the settings give; a refused change writes nothing and says\n  what went wrong and \"Nothing changed.\" from the catalogue.\n- reset (Restore defaults): removes every LOD generation key, also ones\n  set to their default value, keeps allow_in_repo, never writes default\n  values, prunes the file and deletes it when nothing is left. The file\n  as it was is kept as raul-lod.toml.previous.\n- undo: puts the .previous copy back (one level); the next set or unset\n  ends it.\n\n[levels.4] to [levels.32] set quality, vertex cap and texture sizes per\nterrain level. Without them the request keeps an empty levels list, so\nthe digest of an unchanged Profile stays the same; with any of them it\nlists all four levels, the rest at their defaults. The defaults come\nfrom one function, the Toolbox's copy of lodwright's today.\n\nraul lod settings show|set|unset|reset|undo prints the new\nraul-lod-settings v1 document with --json; the schema, fixtures and the\ncommand-parity registry entries are added. raul lod plan refuses an\nunknown key with the same plain words.\n\nRefs #337, part of #38\n\n* fix(lod): portable settings fixtures and the registry test's settings arguments\n\nThe fixture test wrote the Instance as <instance> by text replacement,\nwhich missed the escaped backslashes of Windows paths; it now rewrites the\nJSON values and turns the separators after the Instance into slashes. The\nGUI registry test passes an option to lod settings set and unset.",
          "timestamp": "2026-11-19T12:59:37Z",
          "tree_id": "057a97f3d9cc9af9e88fc967f5a518ecd6dbbb5c",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/a88904f2fe6d6d05c724ab5b682bdb16b0940d80"
        },
        "date": 1795093449533,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.4021050000000002,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 6.1346609999999995,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 28.256726,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 2.079039,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 8.980772,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "b5459bf1d857350e0da0dbc4eaba9281049ecba1",
          "message": "feat(lod): a work folder per Profile, and fixes to the generated LOD Mod (#363)\n\nlodwright's output and manifest move to <instance>/.raul/lod/<Profile>/out\n(ADR-0021); the first generate takes the shared folder over. A folder with\nthe backup name that is not generated LOD is refused instead of removed or\nrenamed; the old shared Mod's meta.ini is also read from its backup; a\nmarker needs its Profile; the note is written only for a new Mod; the\nraul-lod-mods position starts at 1 in the schema; the README says what\nraul lod mods refuses.\n\nRefs #334, part of #38",
          "timestamp": "2026-11-19T14:38:00+01:00",
          "tree_id": "012b1247929a100b3e7bc280a29aa85d1b68fd4e",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/b5459bf1d857350e0da0dbc4eaba9281049ecba1"
        },
        "date": 1795095587033,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.0471840000000001,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 4.732968,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 21.747607,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 1.5012459999999999,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 6.200411,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "37d6001d61826b748dee6cfc1905ebdde02d4516",
          "message": "feat(gui): the Mods page with a generated LOD Mod treatment (#361)\n\n* feat(lod): one marked LOD Mod per Profile that keeps its place and state\n\nThe Mod raul lod generate keeps is now Generated LOD (<Profile>), with a\n[raulGeneratedLod] marker in its meta.ini (Profile, request digest and\nlodwright version; every other key kept). A new run keeps the Mod's\nplace and enabled state, so a disabled LOD Mod stays disabled; a new or\nremoved Mod goes on top, enabled. The old shared LOD (lodwright) Mod is\nrecognised and hands its place and state to the Profile's own Mod. A\nMod of the new name without the marker is refused. raul lod mods lists\nthe generated LOD Mods of a Profile (Contract raul-lod-mods v1).\n\n* fix(lod): clippy, the LOD page wording and snapshots, meta.ini from an interrupted copy\n\n* feat(gui): the Mods page with a generated LOD Mod treatment (work in progress)\n\nNot built or tested yet: page, model, registry commands mods-list,\nmods-enable, mods-disable, mods-reorder, mods-remove and lod-mods, the\nsidebar entry (keys 1 to 6) and an end-to-end test.\n\n* fix(gui): the Mods page passes clippy, the registry test drives its commands, and its snapshots\n\nModEntry's flags are what raul mods list reports, so the bool lint is\nallowed there. The registry test's fixture gets one Mod for the Mods\npage's enable, disable, reorder and remove commands. Snapshots: the ten\nMods page states, and every other page with the new sidebar entry.",
          "timestamp": "2026-11-19T13:42:54Z",
          "tree_id": "52298b3b63d49eb17a3e1610e0a24631916616c4",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/37d6001d61826b748dee6cfc1905ebdde02d4516"
        },
        "date": 1795095866263,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.91414,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 8.744546000000001,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 37.121872,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 4.981143,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 12.011625,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "290081373+jorisjonkers-dev-agents[bot]@users.noreply.github.com",
            "name": "jorisjonkers-dev-agents[bot]",
            "username": "jorisjonkers-dev-agents[bot]"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "a0286586c6bdbb98a3032f493c7ca3cebbca1c1b",
          "message": "chore(deps): bump nvmod to 0.12.0 (#366)\n\nCo-authored-by: jorisjonkers-dev-agents[bot] <290081373+jorisjonkers-dev-agents[bot]@users.noreply.github.com>",
          "timestamp": "2026-11-19T14:09:34Z",
          "tree_id": "4ec9e3194969bf7081341b36422abb2f72bc37b1",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/a0286586c6bdbb98a3032f493c7ca3cebbca1c1b"
        },
        "date": 1795097579265,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.627526,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 7.4401340000000005,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 30.138937000000002,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 4.064398000000001,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 10.479481,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "c2fc2591f78ace14b3e3929e6f67cffdf20be1f8",
          "message": "feat(lod): one LOD run per Profile at a time; settings edits apply to the next run (#367)\n\nA generate holds an operating-system lock on .raul/lod/<Profile>/run.lock\nwhile it runs; the system releases it when the process ends, also when it\nis killed. A second generate of the same Profile is refused with the new\ncode run_in_progress (exit code 2) and starts nothing. A run reads the\nsettings once, when it builds its request, so raul lod settings stays\nusable during a run: it saves the change, says that it applies to the next\nrun, and reports run_in_progress in its document.\n\nRefs #343, part of #38",
          "timestamp": "2026-11-19T15:35:08+01:00",
          "tree_id": "146268613b021d6fe222a9fe934f8fe5143c538a",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/c2fc2591f78ace14b3e3929e6f67cffdf20be1f8"
        },
        "date": 1795099206942,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 2.304757,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 10.780892,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 46.148027,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 5.065666,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 12.989712,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "13b23e5e74e1b3f5e700303af4c1d7065390158a",
          "message": "feat(gui): the LOD settings view with its warning, advanced settings and Restore defaults (#369)\n\nA LOD settings view reached from the LOD page (own route, no sidebar\nentry): an amber warning at the top, the settings that choose what is\nbuilt, saved when a field is left through raul lod settings set or unset,\nthe per-level terrain settings and Allow output in a git folder behind a\ndisclosure closed on every visit and a one-time I understand kept in the\napp's own preferences, and Restore defaults that asks once and keeps a\nrestore point that Undo restore puts back.\n\nraul update auto now keeps the other keys of settings.toml.\n\nRefs #338, #339, #340, part of #38",
          "timestamp": "2026-11-19T15:59:09+01:00",
          "tree_id": "2ce168e51715c30c80da2c10362c324079cafdc8",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/13b23e5e74e1b3f5e700303af4c1d7065390158a"
        },
        "date": 1795100468663,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 2.378669,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 10.792821,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 47.555582,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 5.108983,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 13.936405,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "d9ec0cfa7cf08c476e5de2bf24bec510c5e43205",
          "message": "test(gui): finish moving the GUI fixtures to the ProcessExec seam (#368)\n\n* test(gui): point the program at a config and state folder and a masterlist file through ProcessExec, not wrapper scripts\n\nPart of #267\n\n* test(gui): the three other GUI fixtures use the ProcessExec seam, and a given environment value is pinned to win\n\nPart of #267\n\n* chore: align the lodwright-rs pin and lock files with main",
          "timestamp": "2026-11-19T15:09:23Z",
          "tree_id": "89e6da2e8e6a742d334f4d200aa7a69b19f17ac9",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/d9ec0cfa7cf08c476e5de2bf24bec510c5e43205"
        },
        "date": 1795101056558,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.8933769999999999,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 8.681343,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 36.430557,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 4.977543,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 10.702065000000001,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "8d915fff7e584da23989e5335963a542c3931c54",
          "message": "feat(lod): progress for object and tree LOD, and plain words for each step of a run (#370)\n\nlodwright 0.5.0 reports finished object and tree blocks with done and\ntotal. They become raul-events progress lines of the phase objects or\ntrees, with the world as the message; terrain keeps world and level. The\nLOD page names each step in plain words instead of showing the phase\nkey, and shows a step it does not know as Working, never as an error.\n\nRefs #351, part of #38",
          "timestamp": "2026-11-19T15:11:45Z",
          "tree_id": "da593443e20fe227ba74677dd5c80f81307c3092",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/8d915fff7e584da23989e5335963a542c3931c54"
        },
        "date": 1795101202364,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.072529,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 4.617467,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 21.290584000000003,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 1.48933,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 5.907433999999999,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "29139614+renovate[bot]@users.noreply.github.com",
            "name": "renovate[bot]",
            "username": "renovate[bot]"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "290797fb3e9e112860f77b02f117dd0248984c8f",
          "message": "fix(deps): pin dependencies (#371)\n\nCo-authored-by: renovate[bot] <29139614+renovate[bot]@users.noreply.github.com>",
          "timestamp": "2026-11-20T04:17:08Z",
          "tree_id": "667e3dff36ce088f244ab7b7182e883255d86b03",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/290797fb3e9e112860f77b02f117dd0248984c8f"
        },
        "date": 1795148515515,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 2.327248,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 10.629608000000001,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 45.92657,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 5.120617,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 15.490950999999999,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "90575efdd74a8e8fa8657537aaaaeb45edfab217",
          "message": "feat(release): the engine in the macOS package (#360)\n\n* feat(release): the engine in the macOS package\n\nraul is built with the feature engine on macOS too, for both\nprocessors, and the macOS package carries nv-rs's universal build\nunder the bundle's Resources/components/nv-rs with its FILES.sha256,\nchecked against nv-rs's SHA256SUMS-macos first. The checksum and file\nlisting steps use what macOS has (no find -printf, shasum for\nsha256sum). The macOS smoke test checks the engine folder in the\nbundle and in the tarball and that the viewer is universal. The setup\nmessage no longer says a Mac has no engine.\n\nRefs #353\n\n* ci(release): build the two macOS halves of raul in parallel\n\nraul with the engine was built for arm64 and then x86_64 in the macOS\npackage job. A macos-raul job now builds each processor on its own\nrunner (x86_64 cross-compiled on Apple silicon) with its own\nrust-cache, and the package job joins the halves with lipo.",
          "timestamp": "2026-11-20T12:32:02+01:00",
          "tree_id": "9657c4c4aa95efe6a98adb647b5ab7169a5930d4",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/90575efdd74a8e8fa8657537aaaaeb45edfab217"
        },
        "date": 1795174426009,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.0604900000000002,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 4.704556999999999,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 22.135416000000003,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 1.5189489999999999,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 6.52057,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "a9d8662be956af65e5a43ecee28f8257f6cbd426",
          "message": "feat(gui): list the Mods by calling nvmod's mods job directly (#269) (#379)\n\nThe Mods page read its list through the command line in process. It now calls\nnvmod_api::mods::list with a typed request, and the document it answers with is\nthe one the command prints, checked against it for the plain and the\nprofile-and-category forms.",
          "timestamp": "2026-11-20T12:11:52Z",
          "tree_id": "6d964cc640f3f0f71cc0ee7d65e8609b8afa258a",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/a9d8662be956af65e5a43ecee28f8257f6cbd426"
        },
        "date": 1795176814630,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.918491,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 8.72873,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 37.109363,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 5.229364,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 36.051014,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "f0e7549b3242099791250f34bf6bdb4069a0068e",
          "message": "feat(lod): record what a LOD run was built from and tell when it is out of date (#66) (#382)\n\nA successful run keeps a fingerprint in the Profile's work folder: the request digest, a digest of the settings and worlds, and for each active plugin its size, a digest of its first and last megabyte and whether it has a top-level world group. raul lod mods --json now gives the Profile's own LOD Mod a stale field: current, may (a reorder, or a plugin without a world turned on, off or changed), must (any settings change, Restore defaults, Undo restore, or a plugin with a world turned on, off or changed) or unknown, with a one-line reason. A Mod without plugins and an inactive plugin do not count. A new run clears it. The packing switch does not exist yet, so it is not in the fingerprint; it joins the settings digest with the BSA work.",
          "timestamp": "2026-11-20T12:26:36Z",
          "tree_id": "5c4999d9bdc917de0fd47e6de229fedb681eca6d",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/f0e7549b3242099791250f34bf6bdb4069a0068e"
        },
        "date": 1795177694746,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.691201,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 7.684533,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 31.606983999999997,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 4.2775240000000005,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 11.178645,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "290081373+jorisjonkers-dev-agents[bot]@users.noreply.github.com",
            "name": "jorisjonkers-dev-agents[bot]",
            "username": "jorisjonkers-dev-agents[bot]"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "17d4fac77fc3040fcf32ac392811ddd769af1b3f",
          "message": "chore(deps): bump lodwright-rs to 0.6.0 (#381)\n\n* chore(deps): bump lodwright-rs to 0.6.0\n\n* test(contracts): take the lodwright 0.6.0 request and result schemas as the snapshots\n\n---------\n\nCo-authored-by: jorisjonkers-dev-agents[bot] <290081373+jorisjonkers-dev-agents[bot]@users.noreply.github.com>\nCo-authored-by: J.W. Jonkers <info@jorisjonkers.dev>",
          "timestamp": "2026-11-20T12:35:00Z",
          "tree_id": "4c502893577694691a1bc0f0c5f486a6aa366cd2",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/17d4fac77fc3040fcf32ac392811ddd769af1b3f"
        },
        "date": 1795178296607,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.535386,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 7.027731,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 29.879521999999998,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 4.279568,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 10.306636,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "e86498d5e27d013acb0aee69f8b4fab011b59866",
          "message": "docs(adr): name what the installers cannot bundle and the guided step for each (#383)\n\n* docs(adr): name what the installers cannot bundle and the guided step for each (#169)\n\n* docs(adr): match the step names to the setup",
          "timestamp": "2026-11-20T12:42:31Z",
          "tree_id": "2977163e8aae833580ddb03d00e9b94f5d1a1069",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/e86498d5e27d013acb0aee69f8b4fab011b59866"
        },
        "date": 1795178662008,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 2.290623,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 10.380398000000001,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 45.450522,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 5.114794,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 13.03805,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "2fd8776939d82a48517126ce5e233213091073fd",
          "message": "feat(cli): raul run starts raul itself in the play mode when the build links the engine (#396)\n\n* feat(gui): raul's own binary runs the game when started with --play-mode (#260)\n\n* chore(deps): bump nvmod to 0.13.0\n\n* style(gui): fmt and a clippy-clean refusal test (#260)\n\n* wip: play launcher\n\n* feat(cli): raul run starts raul itself in the play mode when the build links the engine (#377)\n\n* fix(deps): refresh both lock files for ttwright-rs 0.4.4 and the nvmod-run edge of raul-cli\n\n---------\n\nCo-authored-by: jorisjonkers-dev-agents[bot] <290081373+jorisjonkers-dev-agents[bot]@users.noreply.github.com>",
          "timestamp": "2026-11-20T13:14:32Z",
          "tree_id": "c3b6b2af0d5ec3423892d621c717841b67822e02",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/2fd8776939d82a48517126ce5e233213091073fd"
        },
        "date": 1795180733861,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.556602,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 7.140518999999999,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 28.382008,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 4.008578,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 9.335532,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "434b71051be570a0de38d7b273323d5e0db18624",
          "message": "feat(gui): check the free space before the TTW install, with raul space (#385)\n\n* feat(gui): check the free space before the TTW install, with raul space (#155)\n\n* fix(core): drop the verbatim prefix of a Windows path before matching it to a drive (#155)",
          "timestamp": "2026-11-20T13:26:12Z",
          "tree_id": "e632cd89ad03f87b8bdb57536bf8a7427177ee5a",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/434b71051be570a0de38d7b273323d5e0db18624"
        },
        "date": 1795181367584,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.646132,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 7.589417,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 30.592301,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 4.140975,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 10.601098,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "bacf1d5114512442a69d4c7445046ce67dc5ddc1",
          "message": "test(gui): drive the TTW flow, Cancel and Resume with the keyboard only (#393)\n\n* fix(gui): apply a source re-read that finishes during a TTW job when the job ends (#156)\n\n* test(gui): drive the TTW flow, Cancel and Resume with the keyboard only (#157)",
          "timestamp": "2026-11-20T13:30:11Z",
          "tree_id": "cce7b4eebdc3ba505949c4045dab8e71a5ad3c46",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/bacf1d5114512442a69d4c7445046ce67dc5ddc1"
        },
        "date": 1795181529362,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 2.282639,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 10.449065000000001,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 45.977648,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 5.311509,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 13.088154,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "6cd9c6286e96b1d6fe2ba6e382904b5437080029",
          "message": "test(gui): prove no GUI action starts a program, by counting what the runner starts (#390)\n\n* test(gui): count the programs the runner starts and prove no GUI action starts one (#168)\n\nraul-runner counts every program it starts (Runner and start_program). A GUI test runs the doctor, conflicts, tree, plugins, mods list and change, sort preview and apply, LOD plan and mods, a TTW install and an undo through the real jobs and fails when the count moves, which a scan of the sources cannot show.\n\n* test(gui): count the stop signals too and assert what each action ends with (#168)\n\nsignal_group starts kill or taskkill when a stopped run is signalled, so it counts as a started program. The new test asserted only that each job had an output; it now asserts exit code 0 where the fixture decides it and a code at all elsewhere, and its comments say what the TTW and undo cases cover.",
          "timestamp": "2026-11-20T13:39:41Z",
          "tree_id": "a937cba051f655a4a11e53c8d9606cf873d3f413",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/6cd9c6286e96b1d6fe2ba6e382904b5437080029"
        },
        "date": 1795182267651,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 2.3309960000000003,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 10.547142000000001,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 46.63953,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 5.240551000000001,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 13.136132,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "8c30b9d6c86905465d4157d0d98b1758969fc7cf",
          "message": "feat(gui): Stop for a running game and plain words for how it ended (#407)\n\n* feat(gui): a Stop button for the running game through the play mode's stop file, and plain words for how a game ended (#260)\n\n* fix(cli): clippy in the stop command, and the stop command in the registry fixture test (#260)",
          "timestamp": "2026-11-20T13:49:17Z",
          "tree_id": "a1bb25fa53f753b9efc52fd6d2c6d46b3d1feeeb",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/8c30b9d6c86905465d4157d0d98b1758969fc7cf"
        },
        "date": 1795182668016,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 2.238598,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 10.290741,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 45.216356,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 5.026023,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 12.911079,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "3ccb98a7e16a802f68920e7917d1be9370c74545",
          "message": "feat(gui): run LOD generation and the TTW install as typed jobs with their own cancel (#402)\n\n* feat(gui): run the LOD generation and the TTW install as typed jobs with their own cancel (#168)\n\nThe Toolbox's LOD and TTW drivers take a Stop (the process-wide request, or one run's own), and raul lod generate and raul ttw are thin wrappers over TtwJob and LodJob. The window's ttw and lod-generate commands start those as streaming direct jobs in process: no command line is parsed, no Ctrl+C handler is installed in the window, the job's cancel token stops the run at its next safe point and the job never sets the process-wide request. The setup job's TTW step uses the setup's own token the same way. Tests drive both runs through the job table: progress events, cancel, the Instance lock.\n\n* test(cli): cover the typed LOD and TTW job streams and the line sink (#168)",
          "timestamp": "2026-11-20T14:26:37Z",
          "tree_id": "69fd12f77f98fa4764d759ed39cead505737da0d",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/3ccb98a7e16a802f68920e7917d1be9370c74545"
        },
        "date": 1795184884884,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.663347,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 7.752591,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 30.765431,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 4.256436,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 10.166579,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "52ca49e8083c34578d1eff2219e54cb03eed0078",
          "message": "test(gui): cover the Stop command, its button and how a failed Stop is shown (#411)\n\nThe changed-line gate failed on main after #407: the stop command in the Home model and the Stop job and button in the page ran in no test.",
          "timestamp": "2026-11-20T14:35:53Z",
          "tree_id": "d2c33f3d3f071ec033e3cbd3bc6195d1c7d829b0",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/52ca49e8083c34578d1eff2219e54cb03eed0078"
        },
        "date": 1795185472839,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.487258,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 6.759035,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 32.125780999999996,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 2.268952,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 10.739902,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "72dc555c395b177eaf64c6a1e89a834c9e30f325",
          "message": "refactor(gui): raul owns the fetcher of the tool store (#392) (#397)\n\n* refactor(gui): raul owns the fetcher of the tool store (#392)\n\nThe masterlist fetch called nvmod_tools::Curl, a fetcher that starts curl inside nvmod, which is to start no\nprocess. Raul now has its own Fetcher (CurlFetcher) that starts curl through the one Runner, and the call site\nuses it. The behaviour is the same: the same arguments, timeout, size limit and failure classes. Choosing an\nin-process HTTPS client stays a later decision.\n\n* fix: fill the new extract limits in the install requests and refresh the lock file (#398)",
          "timestamp": "2026-11-20T14:38:33Z",
          "tree_id": "5ac05e652d38847918b6d7b960c270e1929e65a5",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/72dc555c395b177eaf64c6a1e89a834c9e30f325"
        },
        "date": 1795185600888,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.7027139999999998,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 7.789931,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 31.489538999999997,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 4.244877,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 10.770480000000001,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "3c540d122b4b4dddb1e65fdd486d569bd18715b0",
          "message": "feat(gui): install a Mod from an archive on the Mods page, with FOMOD questions (#372) (#395)",
          "timestamp": "2026-11-20T14:45:08Z",
          "tree_id": "07e6df2f5b88a095cc503ae9f2fc5de070e1c497",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/3c540d122b4b4dddb1e65fdd486d569bd18715b0"
        },
        "date": 1795186019456,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 2.303775,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 10.516579,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 45.80998700000001,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 5.248411,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 12.797864,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "d16a17d1e686e9dcd21c3d5d5feb9074379402d6",
          "message": "docs: describe the private workshop in plain words and check that no public file names it (#134) (#416)",
          "timestamp": "2026-11-20T14:47:26Z",
          "tree_id": "9e9ff523da3df67bbbb9434ffb76d14e6fffd5ee",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/d16a17d1e686e9dcd21c3d5d5feb9074379402d6"
        },
        "date": 1795186157729,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 2.3145100000000003,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 10.565658,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 45.647409,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 5.117555,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 13.139694,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "89b915ae99e3a1003bd0cb06a630e33e89d6a3af",
          "message": "fix(setup): the packaged engine install copies capabilities.json wherever the archive keeps it (#405)\n\n* fix(setup): the packaged engine install copies capabilities.json wherever the archive keeps it (#398)\n\nThe Linux release asset holds the file in <top folder>/share/nv-rs, but verify took it\nonly at the top of the package, so a fresh Instance had no capabilities.json and Doctor\nwarned about missing coverage. It is now taken wherever the list names it; two files of\nthat name make the package unverified. The test uses the real Linux layout.\n\n* chore(deps): bump nvmod-rs for the plain-words capabilities advice (#398)\n\n* chore(deps): take nvmod-rs at the plain-words capabilities advice (#398)\n\n* fix: fill the new extract limits in the install requests and refresh the lock file (#398)\n\n* fix: name the default extract limits so clippy is clean (#398)",
          "timestamp": "2026-11-20T14:58:12Z",
          "tree_id": "b21cb166d75f27451fc267b876cfaab6b403cb01",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/89b915ae99e3a1003bd0cb06a630e33e89d6a3af"
        },
        "date": 1795186800141,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 2.315637,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 10.504739,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 45.531578,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 5.118026,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 8.970862,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "e6ee004f5da7d6c4210432f03aeb5c4905ed4d47",
          "message": "ci: rebuild a Component bump branch whenever main moves, so its lock files match the tree it merges into (#403) (#421)",
          "timestamp": "2026-11-20T15:06:13Z",
          "tree_id": "bd51e9ab3575894944fd9050986bce3acb53d04a",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/e6ee004f5da7d6c4210432f03aeb5c4905ed4d47"
        },
        "date": 1795187294179,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.396768,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 6.324337,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 31.278157,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 2.168349,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 7.364808,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "290081373+jorisjonkers-dev-agents[bot]@users.noreply.github.com",
            "name": "jorisjonkers-dev-agents[bot]",
            "username": "jorisjonkers-dev-agents[bot]"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "9c1de201a10ce28774514c830a74b2121803aeb2",
          "message": "chore(deps): bump nvmod to 0.14.0 (#424)\n\nCo-authored-by: jorisjonkers-dev-agents[bot] <290081373+jorisjonkers-dev-agents[bot]@users.noreply.github.com>",
          "timestamp": "2026-11-20T15:20:48Z",
          "tree_id": "2aa5bc7fda26373fa56a5d4c8dfd0584347eb2e1",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/9c1de201a10ce28774514c830a74b2121803aeb2"
        },
        "date": 1795188259616,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.035328,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 4.632697,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 21.603753,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 1.4984,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 5.249699,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "d4f9930bde9fd099f04f11f1a195775dd84af289",
          "message": "The setup wizard sets the Instance target to the engine (#428)\n\n* Set the Instance target to the engine in the setup wizard\n\nThe wizard installed the engine but left the Instance on the target vanilla, so\nthe Quick check and the Doctor judged the xNVSE path. After the engine is in\n(or when an earlier run left it in), the Engine step now runs `raul target nv-rs`.\n`target` is a direct job in the GUI service.\n\nCloses #408\n\n* Run the target command in the registry fixture test",
          "timestamp": "2026-11-20T15:31:43Z",
          "tree_id": "98c3d8bb9b4859f6080454b4e7bb4cdaf92011a0",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/d4f9930bde9fd099f04f11f1a195775dd84af289"
        },
        "date": 1795188831039,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 2.2937510000000003,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 10.493974999999999,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 45.875467,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 5.121681000000001,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 9.043717999999998,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "290081373+jorisjonkers-dev-agents[bot]@users.noreply.github.com",
            "name": "jorisjonkers-dev-agents[bot]",
            "username": "jorisjonkers-dev-agents[bot]"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "37def83c1044f253ac850dcfe778babb80e116b0",
          "message": "chore(deps): bump ttwright-rs to 0.5.0 (#425)\n\n* chore(deps): bump ttwright-rs to 0.5.0\n\n* test(contracts): take the ttwright-rs 0.5.0 result and events schemas\n\n---------\n\nCo-authored-by: jorisjonkers-dev-agents[bot] <290081373+jorisjonkers-dev-agents[bot]@users.noreply.github.com>\nCo-authored-by: J.W. Jonkers <info@jorisjonkers.dev>",
          "timestamp": "2026-11-20T15:36:29Z",
          "tree_id": "6148884cbe4212594b8ae388596a8e616978e9c9",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/37def83c1044f253ac850dcfe778babb80e116b0"
        },
        "date": 1795189112332,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.0463639999999998,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 4.636389,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 21.388507,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 1.487193,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 4.950149,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "336879a8fd79a7eb7a1a194fc757ca695c46f109",
          "message": "fix(test): wait for a written asset, not for ttwright's unpacked package, before stopping; clippy in the GUI workspace (#431)\n\nttwright 0.5.0 spends longer between unpacking the package into .mpi_package and\nwriting the journal, so the stop that the resume test sent on the first file it saw\nlanded before any journal existed. The test now counts only assets. The GUI workspace\nlint failed on redundant closures in the Hold and unused items in its TTW test.",
          "timestamp": "2026-11-20T17:47:53Z",
          "tree_id": "88b1c6e3794c666cb3c8120b1f11956de593b655",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/336879a8fd79a7eb7a1a194fc757ca695c46f109"
        },
        "date": 1795197137135,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.914078,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 8.735588,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 36.832294000000005,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 5.180985,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 7.192548,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "8bc5c7120de45b36b46525dd19b1fac9d434184b",
          "message": "fix(gui): plain window texts for the gate run findings (#426)\n\n* fix(gui): plain window texts for the gate run findings\n\nHide the unbuilt Staging tree note from the Quick check, show masterlist\nlinks as their words, print an error's detail once, point the TTW Sources\nhint to Settings, say a TTW package is unsupported in plain words (raw\ntext stays in Copy details), keep the Find hint under its button and pin\nthe TTW step tabs below the page header.\n\n* chore: refresh both lock files after merging main\n\n* chore: keep nvmod 0.14.0 and main's lock files after the merge",
          "timestamp": "2026-11-20T18:03:06Z",
          "tree_id": "7fee18d05865addcbc079f10d3affd4ec1ef6e0b",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/8bc5c7120de45b36b46525dd19b1fac9d434184b"
        },
        "date": 1795198056808,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.065631,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 4.612736,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 21.257729,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 1.5037880000000001,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 5.173935999999999,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "53011edd5b328acde46ec5d2963b3272599dc53b",
          "message": "test(gui): refresh the Mods error snapshots for the new texts (#426) (#437)",
          "timestamp": "2026-11-20T18:23:01Z",
          "tree_id": "7abbb9b405fed8eb38f122e8e169f10c110da672",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/53011edd5b328acde46ec5d2963b3272599dc53b"
        },
        "date": 1795199123125,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.394981,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 6.096591,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 28.076373,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 2.086061,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 7.672707,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "290081373+jorisjonkers-dev-agents[bot]@users.noreply.github.com",
            "name": "jorisjonkers-dev-agents[bot]",
            "username": "jorisjonkers-dev-agents[bot]"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "7fbdc35eab8ef8865668efa43e481510da404d2a",
          "message": "chore(deps): bump nvmod to 0.15.0 (#436)\n\n* chore(deps): bump nvmod to 0.15.0\n\n* fix: follow nvmod 0.15.0: Request gains answers_inline and on_conflict, InstallRequest gains fomod_answers and on_conflict (defaults keep the old behaviour)\n\n---------\n\nCo-authored-by: jorisjonkers-dev-agents[bot] <290081373+jorisjonkers-dev-agents[bot]@users.noreply.github.com>\nCo-authored-by: J.W. Jonkers <info@jorisjonkers.dev>",
          "timestamp": "2026-11-20T18:42:04Z",
          "tree_id": "b95f0661c90b2bf3da23d409019cd3b8a99be3c9",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/7fbdc35eab8ef8865668efa43e481510da404d2a"
        },
        "date": 1795200350513,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.892115,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 8.711291,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 36.489836999999994,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 5.0213410000000005,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 7.337855,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "53d70fb9f35b9a9e81b0dc286e9c9f5a7a014c2e",
          "message": "fix(gui): the direct sort document carries times_stale like nvmod 0.15.0's, and the sort test follows the apply that has nothing to write (#438)",
          "timestamp": "2026-11-20T18:51:52Z",
          "tree_id": "48909f782e420c2cc854748bdb50ec165e6fe140",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/53d70fb9f35b9a9e81b0dc286e9c9f5a7a014c2e"
        },
        "date": 1795200803322,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.697079,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 7.667433000000001,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 30.552034,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 4.283487,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 6.791265,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "a39222efeb6e82bbfce823a6c76d1f2789bda499",
          "message": "fix(gui): main after #432 met #428 and #426: the wizard target job id in its test, the arm of the registry test that cannot match, formatting, and the page snapshots (#439)",
          "timestamp": "2026-11-20T19:14:00Z",
          "tree_id": "c1da0811fc30010d5116f10d89548d071289b195",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/a39222efeb6e82bbfce823a6c76d1f2789bda499"
        },
        "date": 1795202270820,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.911049,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 8.647747,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 35.918944,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 5.001008000000001,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 6.9908030000000005,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "60ed29492098f9da373c46e8cc69151169e76261",
          "message": "ci: Pipeline Complete waits for the GUI workspace job and fails with it (#440) (#441)\n\ngui.yml becomes a reusable workflow that ci.yml always calls; it no longer has its own path-filtered triggers.\nPipeline Complete needs it and its last step requires success, so a red or missing GUI run cannot merge.",
          "timestamp": "2026-11-20T19:30:57Z",
          "tree_id": "c70dcb3a280b43932f4a72202755d42bfbc5c2cc",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/60ed29492098f9da373c46e8cc69151169e76261"
        },
        "date": 1795203268074,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.059168,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 4.604083999999999,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 21.4723,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 1.503725,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 5.120185,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "290081373+jorisjonkers-dev-agents[bot]@users.noreply.github.com",
            "name": "jorisjonkers-dev-agents[bot]",
            "username": "jorisjonkers-dev-agents[bot]"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "1b4d1b216d59e5c3c377641f9e236fe30a1160c3",
          "message": "chore(deps): bump lodwright-rs to 0.8.0 (#444)\n\nCo-authored-by: jorisjonkers-dev-agents[bot] <290081373+jorisjonkers-dev-agents[bot]@users.noreply.github.com>",
          "timestamp": "2026-11-20T19:38:55Z",
          "tree_id": "854870850a9b919e2a6743c2765c6dd0dd026f5a",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/1b4d1b216d59e5c3c377641f9e236fe30a1160c3"
        },
        "date": 1795203635530,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.0217690000000001,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 4.665826,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 21.677345,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 1.5403,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 5.369403,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "290081373+jorisjonkers-dev-agents[bot]@users.noreply.github.com",
            "name": "jorisjonkers-dev-agents[bot]",
            "username": "jorisjonkers-dev-agents[bot]"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "3b55f1fdf9bfede6851229992b71079ef010f88d",
          "message": "chore(deps): bump nvmod to 0.15.1 (#443)\n\nCo-authored-by: jorisjonkers-dev-agents[bot] <290081373+jorisjonkers-dev-agents[bot]@users.noreply.github.com>\nCo-authored-by: J.W. Jonkers <info@jorisjonkers.dev>",
          "timestamp": "2026-11-20T19:44:14Z",
          "tree_id": "6856ccb36b764c18999e7139da3507babc81ab67",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/3b55f1fdf9bfede6851229992b71079ef010f88d"
        },
        "date": 1795203992398,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 2.4329780000000003,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 11.095464,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 46.928456,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 6.397833,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 9.261151,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "e916aa8b10d52bbe04be40f50e47a4f3b56ab490",
          "message": "test(lod): a killed run leaves the existing LOD Mod and its place alone and the next run finishes (#342) (#446)",
          "timestamp": "2026-11-20T19:54:10Z",
          "tree_id": "1c704e0fb301e901b3dd8997b2a9a5cc1e4e531b",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/e916aa8b10d52bbe04be40f50e47a4f3b56ab490"
        },
        "date": 1795204557015,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.06765,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 4.670611,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 21.251308,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 1.500095,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 5.190843,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "c875f7fc8638b2e9d1ba5eebf770c77cd2c693ea",
          "message": "feat(gui): give a run its own folders as a value, so the page tests need no raul program (#168) (#433)\n\nraul_core::context::Context carries the configuration folder (and whether nvmod's run log is written) from the entry point down: raul_cli::run_in takes it, InProcessExec and the window's Jobs hold one, and the typed jobs that read raul config take it. The default is the person's own folders, so the command line is unchanged. The page tests for the load order, the LOD page, the mods page, the first run and TTW run the command line in process with a context of their own instead of starting the built raul with RAUL_CONFIG_DIR and NVMOD_STATE_DIR, and the process exec is removed from the service crate.",
          "timestamp": "2026-11-20T22:08:00Z",
          "tree_id": "090a19234390970e1206a0d1b0061f1e6c05076e",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/c875f7fc8638b2e9d1ba5eebf770c77cd2c693ea"
        },
        "date": 1795212604421,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.888308,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 8.717921,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 36.985834000000004,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 5.1709570000000005,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 7.6332379999999995,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "0d6aa95ff4946a5f405719bfa7864c0a2afc33be",
          "message": "fix(gui): Delete on the generated LOD Mod runs its remove command (#417) (#448)\n\nThe Mods page took the confirmed answer only for a Mod that is not generated, so the Delete dialog of the generated\nLOD Mod closed and did nothing. The answer now counts for any listed Mod the dialog named.",
          "timestamp": "2026-11-20T22:11:16Z",
          "tree_id": "f035ddbe07fe61570109c9e242a49b6d43208791",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/0d6aa95ff4946a5f405719bfa7864c0a2afc33be"
        },
        "date": 1795212884931,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.524267,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 7.015665,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 28.092481999999997,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 4.001918,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 6.109886,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "806207ba51bf9fc4bbf253819a7042bd9df6bcf0",
          "message": "feat(ttw): the TTW page says how many files the installer put in _ttwright_game_root, and lists them in Copy details (#429) (#451)",
          "timestamp": "2026-11-20T22:38:22Z",
          "tree_id": "3d44409b90d3159a97f17d10b3402d5fb9f11420",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/806207ba51bf9fc4bbf253819a7042bd9df6bcf0"
        },
        "date": 1795214581629,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.390793,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 6.1934499999999995,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 28.399735,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 2.0874650000000003,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 7.848696,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "842bec761f88cc19f78975d7dc953362c83ce1c0",
          "message": "ci(release): the notices file is also a release asset of its own (#72) (#452)",
          "timestamp": "2026-11-20T22:46:58Z",
          "tree_id": "62ddb74d900172cce0bdf025d92833e4baa78a5f",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/842bec761f88cc19f78975d7dc953362c83ce1c0"
        },
        "date": 1795214914565,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.0092020000000002,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 4.431348,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 19.924946,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 1.448008,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 6.249214,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "31d908dd2610bf8589f540c64170d198fb4eac7f",
          "message": "fix(ttw): find the real TTW download by what it holds (#401) (#447)\n\n* fix(ttw): Find it for me and the Downloads watch take the real download by what it holds, not by a TTW_ name (#401)\n\nThe page looked for a file named TTW_*.mpi that starts with PK, and took the newest archive with ttw in its name,\nwhich is the YUPTTW patch archive next to the real download. Both now use the one rule of raul ttw: a file that\nstarts like a package, or an archive that holds exactly one; an archive without a package is skipped and the search\ngoes on. The download is saved as ttw.package as it is (accepted since #420), so nothing is unpacked by the page.\n\n* test(gui): drop the scratch folder helper the removed tests used (#401)\n\n* fix(gui): clippy map_or_else in the download search (#401)",
          "timestamp": "2026-11-20T22:55:50Z",
          "tree_id": "95771ca1fe8fd1266315599f5c024980338592ff",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/31d908dd2610bf8589f540c64170d198fb4eac7f"
        },
        "date": 1795215478522,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 2.268896,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 10.306498000000001,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 45.544858,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 5.085025,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 9.272209,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "24310bb532e73b7ded3068549a76c8908222aca5",
          "message": "fix(gui): Load order preview: every changed place is a move, all messages readable (#414) (#453)\n\n* fix(gui): the Load order preview counts and shows every plugin whose place changes, and wraps all messages (#414)\n\nThe Move column showed a dash for plugins that only shift because another moved past them, and the header and the\nApply button counted fewer than raul sort prints. A move is now every plugin whose place differs, so the column,\nthe header, the button and raul sort agree. Every message of a plugin is shown in its column, wrapped, instead of\nthe first one cut off at the window edge.\n\n* fix(gui): a narrow window keeps one line per message; the load order test counts the swap as two moves (#414)",
          "timestamp": "2026-11-20T23:10:58Z",
          "tree_id": "2515f3a6bd03dce6e02c07e25a1bf30600ddf6d9",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/24310bb532e73b7ded3068549a76c8908222aca5"
        },
        "date": 1795216483186,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.0837970000000001,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 4.599874000000001,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 21.558363,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 1.496771,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 5.138694,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "ab0006c6484ce79d81923ce751cc02cced42310b",
          "message": "fix(gui): Home's TTW, Load order and LOD rows follow the Instance, not the session (#415) (#454)\n\nHome reads the Instance's mod list and the generated LOD Mods each time it loads and each time the person returns\nto it: a Tale of Two Wastelands Mod in the list makes the TTW row Installed, a generated LOD Mod makes the LOD row OK,\nand a load order that reads with no Doctor error makes the Load order row OK.",
          "timestamp": "2026-11-20T23:23:07Z",
          "tree_id": "af9dada53e8c2e8c474d0e8ed63df103c4fd7b0d",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/ab0006c6484ce79d81923ce751cc02cced42310b"
        },
        "date": 1795217092277,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.2313960000000002,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 5.221741000000001,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 24.565772,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 1.667147,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 8.187497,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "f4499c9e43732c40c8e02bf87137d3d3b14394f9",
          "message": "feat(gui): the LOD page shows the generated Mod that is already in the mod list and whether it is current (#415) (#456)",
          "timestamp": "2026-11-20T23:39:23Z",
          "tree_id": "26cb90e5cc238c72227514929b7796f927f72c43",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/f4499c9e43732c40c8e02bf87137d3d3b14394f9"
        },
        "date": 1795218076553,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.7189009999999998,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 8.009452,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 31.928402000000002,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 4.3910290000000005,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 7.490931,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "b7e72f758039d649675e95f27f083a9650f8517b",
          "message": "fix(gui,cli): warn on an unsorted list, show the LOD Mod's date and file count, print raul for nvmod's program name (#458)\n\n* fix(gui,cli): warn on an unsorted list, show the LOD Mod's date and file count, print raul for nvmod's program name (#409, #414, #415)\n\n* fix(cli): leave a --json document as nvmod wrote it when renaming the program\n\n* chore: take the unused pinned files out again",
          "timestamp": "2026-11-21T00:14:29Z",
          "tree_id": "096b3603237d306dc3751d8b4b777ad800d223fc",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/b7e72f758039d649675e95f27f083a9650f8517b"
        },
        "date": 1795220172881,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.095931,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 4.697857,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 21.599712,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 1.521207,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 5.573211,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "849bfaaa17b2b16a7e91733ea070bbcc9b231bac",
          "message": "refactor(cli): start the game and other programs of raul run through raul's own runner (#449) (#460)",
          "timestamp": "2026-11-21T00:27:04Z",
          "tree_id": "8d048166b0b6879983a95d5a7d74a41937c71568",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/849bfaaa17b2b16a7e91733ea070bbcc9b231bac"
        },
        "date": 1795220934326,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.519812,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 6.936006,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 28.039991,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 4.025637000000001,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 6.670968,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "3308f4df359182041f5532878af100a61013842a",
          "message": "fix(gui): the line under a page title follows the page when the page changes it while drawing (#459) (#462)",
          "timestamp": "2026-11-21T00:35:53Z",
          "tree_id": "381beaea3c506595f5632b876e8c61865a4b3a6f",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/3308f4df359182041f5532878af100a61013842a"
        },
        "date": 1795221463608,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.092419,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 4.7306919999999995,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 21.360246999999998,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 1.497785,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 5.027661,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "38164017e1246b6e887f4faf21f101e6a2776582",
          "message": "fix(ttw): the Fallout.ini values go back when no enabled Mod provides the TTW master (#442) (#464)",
          "timestamp": "2026-11-21T00:38:38Z",
          "tree_id": "00d16174b465c71ee59b3c1f82785ffc9ddeb962",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/38164017e1246b6e887f4faf21f101e6a2776582"
        },
        "date": 1795221632382,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 2.318593,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 10.42245,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 45.789664,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 5.108627,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 9.380911000000001,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "4b0245c4ab4e85d9a25130191bc265be71e7b170",
          "message": "feat(lod): a Shine in the shading texture row for each terrain level (#461)\n\n* feat(lod): a Shine in the shading texture row for each terrain level (#345)\n\n* test(lod): compare the empty level list with assert_eq",
          "timestamp": "2026-11-21T00:40:46Z",
          "tree_id": "f614f02e420cb140f9b60d1ed7ab3e904b68bd81",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/4b0245c4ab4e85d9a25130191bc265be71e7b170"
        },
        "date": 1795221753225,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.066422,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 4.688742,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 21.395294,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 1.509156,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 5.156766,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "dc06571a99c3ffd0236abe1a1e9d97531fef140c",
          "message": "test(gui): Home's TTW row follows the Instance in the same session (#454) (#467)",
          "timestamp": "2026-11-21T00:58:17Z",
          "tree_id": "a7cd68d8540c4cd764ab4f89154808e0c0429134",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/dc06571a99c3ffd0236abe1a1e9d97531fef140c"
        },
        "date": 1795222813505,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 2.325068,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 10.450723,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 45.200900000000004,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 5.163911000000001,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 8.961502,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "8b4f929d60c417b9f902013251f641f099275962",
          "message": "fix(gui): the LOD page drops the result of the run when the generated Mod is deleted (#457) (#466)",
          "timestamp": "2026-11-21T01:00:47Z",
          "tree_id": "950365b13b60038b7f95e7cbc822ef5f5993a431",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/8b4f929d60c417b9f902013251f641f099275962"
        },
        "date": 1795222970239,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 2.780246,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 12.074995,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 47.584988,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 5.114941,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 9.741952,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "5d127022db0d4c84302ef03918b468d3bdba3125",
          "message": "chore(deps): bump nvmod to 0.16.0 (#465)\n\n* chore(deps): bump nvmod to 0.16.0\n\n* test(gui): the stage request of the streaming test carries the new field\n\n* fix(gui): the direct sort document carries the sort mode like nvmod 0.16.0's",
          "timestamp": "2026-11-21T01:11:02Z",
          "tree_id": "071dd1c44b4aed3ab19658898f3363d3c971f282",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/5d127022db0d4c84302ef03918b468d3bdba3125"
        },
        "date": 1795223581109,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.4851809999999999,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 6.431081,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 31.137962,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 2.359572,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 7.137422,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "5d596c72a4bcc3dc4b15aa6bfc0d39de29f54998",
          "message": "test(gui): the TTW tests take turns, because the stop request is one flag per process (#469)",
          "timestamp": "2026-11-21T01:35:08Z",
          "tree_id": "1f6b3b66656a725c199090e54a531bbac375d291",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/5d596c72a4bcc3dc4b15aa6bfc0d39de29f54998"
        },
        "date": 1795224996449,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.663915,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 7.501581,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 30.242953999999997,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 4.231125,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 30.020398,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "27c168ace189332ef2c62148ff736174913964f5",
          "message": "ci(components): install Renovate from a committed lock instead of resolving it at run time (#472) (#473)",
          "timestamp": "2026-11-21T01:38:00Z",
          "tree_id": "00320eb1399384f5026f071cbc2a641ce6bee57e",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/27c168ace189332ef2c62148ff736174913964f5"
        },
        "date": 1795225190937,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.883885,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 8.645536,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 36.852622000000004,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 5.003078,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 7.630188,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "691693dae827cf2da184530a0cf9303158fecfc4",
          "message": "refactor(sort): raul fetches and stores the pinned masterlist itself (#474)\n\n* feat(sort): raul owns the fetch and store of the pinned masterlist (#449)\n\n* test: sort mode passes through the masterlist fetch; refused-lock message\n\n* test(gui): the failed fetch of the pinned masterlist keeps its class; fmt",
          "timestamp": "2026-11-21T01:55:15Z",
          "tree_id": "bf8949588f09896e2c94e7abbccd8d39bf9f7a69",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/691693dae827cf2da184530a0cf9303158fecfc4"
        },
        "date": 1795226245091,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 2.301938,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 10.537108,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 46.129816,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 5.154711,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 9.338518,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "b6d8cab3470f3437d0e155b52df59b1dae2a28d7",
          "message": "test: the crate graph of REORG section 3 is enforced (#46) (#476)",
          "timestamp": "2026-11-21T02:01:22Z",
          "tree_id": "bc0259ded8402b9eb81b77e03085c357ec719028",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/b6d8cab3470f3437d0e155b52df59b1dae2a28d7"
        },
        "date": 1795226576254,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.648772,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 7.833453,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 31.301501000000002,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 4.0283109999999995,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 7.240246,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "911f44d9dc9f886671a5eef0e2bdc524af1bfd4b",
          "message": "chore(deps): bump lodwright-rs to 0.10.0 (#477)",
          "timestamp": "2026-11-21T02:20:33Z",
          "tree_id": "fc77cabc6a5d86ccbeb3538b1642dec0669631d1",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/911f44d9dc9f886671a5eef0e2bdc524af1bfd4b"
        },
        "date": 1795228097084,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.477965,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 6.1802719999999995,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 27.450584,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 2.05967,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 7.243105,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "78fb6e4b36aa7479120842cde699c39d9ac3a834",
          "message": "feat(lod): rows for skirts at the borders of a level's blocks and for dropping land faces deep under water (#346) (#480)",
          "timestamp": "2026-11-21T02:34:58Z",
          "tree_id": "b5832488d71a7e792f6a3ef23f16c6cd541bea51",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/78fb6e4b36aa7479120842cde699c39d9ac3a834"
        },
        "date": 1795228617355,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 2.273666,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 10.362361,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 45.342747,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 5.161695,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 9.169089,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "305589e9b5f864f796ffb7aaa2729432ed774061",
          "message": "test: every asset is listed in the notice file and no game-style file is in the repository (#479)\n\n* test: every asset is listed and no game-style file is in the repository (#94)\n\n* test: walk the working tree for the asset check instead of starting git",
          "timestamp": "2026-11-21T02:39:54Z",
          "tree_id": "2f7376434a75ddeb9f20b4ed3831b5c159309133",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/305589e9b5f864f796ffb7aaa2729432ed774061"
        },
        "date": 1795228895825,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.896032,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 8.606001000000001,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 35.92412100000001,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 4.928393,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 7.05307,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "e0d3ceb95b91216316297ca6efe6a2701db8e595",
          "message": "test(gui): the settings save test steps a fixed number of frames (#481) (#482)",
          "timestamp": "2026-11-21T02:41:45Z",
          "tree_id": "e76de1c800748342ec4b3243987c293ddbb76a31",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/e0d3ceb95b91216316297ca6efe6a2701db8e595"
        },
        "date": 1795229009404,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.904575,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 8.632197,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 36.268750000000004,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 5.083291999999999,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 7.529027,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "07e4a7cd5e62e50273505de2a888b8d284e030c5",
          "message": "feat(lod): a row for the tiling scale of land textures (#345) (#483)",
          "timestamp": "2026-11-21T02:51:47Z",
          "tree_id": "4f22992c7bf7a6e6b7e96bb35fe66f678f250981",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/07e4a7cd5e62e50273505de2a888b8d284e030c5"
        },
        "date": 1795229634215,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 2.245208,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 10.256401,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 44.811175,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 5.0122,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 8.950725,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "63e3e7c6d26362377a0dd71799e221ce7d9ab685",
          "message": "refactor(gui): version and detect are typed in-process jobs (#406) (#485)\n\n* refactor(gui): version and detect are typed in-process jobs (#406)\n\nThe window no longer builds a command line for raul version and raul detect: both call the same functions the command line prints from, and a test per action checks the document and the exit code against the command's --json output.\n\n* test(gui): the shell tests script version, which now runs in process (#406)",
          "timestamp": "2026-11-21T03:23:32Z",
          "tree_id": "2c019546f94b77288d2d530fe38c735c63f008e4",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/63e3e7c6d26362377a0dd71799e221ce7d9ab685"
        },
        "date": 1795231532604,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 2.2661830000000003,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 10.367961,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 45.692792000000004,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 5.130221,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 9.423402000000001,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "290081373+jorisjonkers-dev-agents[bot]@users.noreply.github.com",
            "name": "jorisjonkers-dev-agents[bot]",
            "username": "jorisjonkers-dev-agents[bot]"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "0db387226486302aac47f1f078da478c5f531f40",
          "message": "chore(deps): bump lodwright-rs to 0.11.0 (#487)\n\nCo-authored-by: jorisjonkers-dev-agents[bot] <290081373+jorisjonkers-dev-agents[bot]@users.noreply.github.com>",
          "timestamp": "2026-11-21T03:26:57Z",
          "tree_id": "4eb2ee36e407896cea2bd5f0e52447381f831a9d",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/0db387226486302aac47f1f078da478c5f531f40"
        },
        "date": 1795231725257,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.052489,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 4.679238,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 21.932999000000002,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 1.515476,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 5.245808,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "941a8360d22b748c6bef16455463af2ee778a647",
          "message": "refactor(gui): config list, get, set and unset are typed in-process jobs (#406) (#488)\n\n* refactor(gui): raul config list, get, set and unset are typed in-process jobs (#406)\n\n* test(gui): the setup wizard tests script the config commands, which run in process now (#406)\n\n* test(cli): the config, version and detect functions the window calls are covered in raul-cli (#406)\n\n* test: the settings save test steps a fixed number of frames throughout; detect test uses assert_eq (#406)",
          "timestamp": "2026-11-21T04:21:03Z",
          "tree_id": "62983ee4f59e72d8cf7afaa19a11ff31a9a907a8",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/941a8360d22b748c6bef16455463af2ee778a647"
        },
        "date": 1795234958728,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.8894490000000002,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 8.591184,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 36.075340999999995,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 4.9511069999999995,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 7.44637,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "658a79936ec8b70853c507ea36bb90156c71c354",
          "message": "ci: start the GUI on Windows and macOS (#69); fix: the TTW page follows the Instance (#484) (#489)\n\n* ci: start the GUI and close it again on Windows and macOS (#69)\n\n* ci: the GUI start has no timeout program on macOS, and a runner without OpenGL 2.0 is a reported skip (#69)\n\n* ci: print the exit code of the GUI start (#69)\n\n* ci: the GUI start keeps its exit code under the runner's bash -e (#69)",
          "timestamp": "2026-11-21T04:27:09Z",
          "tree_id": "70020adfa2329d71573b05e299b7fcd155e2fb6a",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/658a79936ec8b70853c507ea36bb90156c71c354"
        },
        "date": 1795235334744,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.893823,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 8.576298,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 36.463952,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 4.956033000000001,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 7.7712650000000005,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "19508c1e447d7eb9f9c17532f9f94be411411d10",
          "message": "fix(gui): a sort from the stored masterlist says so, with the date it was stored (#486) (#490)\n\n* fix(gui): a sort from the stored masterlist says so, with the date it was stored (#486)\n\n* fix(gui): drop the unused fetch wrapper (#486)",
          "timestamp": "2026-11-21T04:29:28Z",
          "tree_id": "0b72736468c968da9670daae4e8aa076f9af96e8",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/19508c1e447d7eb9f9c17532f9f94be411411d10"
        },
        "date": 1795235620382,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.9265219999999998,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 8.772492,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 37.160303,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 4.992125,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 7.832515,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "b53c67a0984fd69b8fdfe85dd39f106541bca411",
          "message": "test(cli): the game starts through the launcher, on synthetic data in CI (#47) (#491)\n\n* test(cli): the Release test of the game start through the launcher, on synthetic data (#47)\n\n* test: allow-list the launcher test that runs the built binary; the failing-run case checks the exit code only (#47)\n\n* test: the stand-in run has the engine folder of the Instance, as on Windows the run starts in it (#47)\n\n* test: the launcher test checks the log only where the plan names one (Windows plans differ) (#47)",
          "timestamp": "2026-11-21T04:47:51Z",
          "tree_id": "3557d8f561971996fa094200b274acf7d83ac61a",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/b53c67a0984fd69b8fdfe85dd39f106541bca411"
        },
        "date": 1795236564846,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.880729,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 8.6072,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 36.021344,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 5.053669,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 7.026453999999999,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "0fdb51d316b0fd5448823ab488b7070c279e8a4a",
          "message": "chore(deps): bump nvmod-rs to 0.16.2 (#492)",
          "timestamp": "2026-11-21T05:05:22Z",
          "tree_id": "649f5d409dd7f2e11af0420abcc39e30a067064b",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/0fdb51d316b0fd5448823ab488b7070c279e8a4a"
        },
        "date": 1795237622166,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.882618,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 8.598101,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 36.594972000000006,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 5.0758540000000005,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 7.389031,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "1e5cfea46b5cfce420d74cd9bad3e9e2c061e2ef",
          "message": "chore(deps): bump lodwright-rs to 0.12.0 (#493)",
          "timestamp": "2026-11-21T05:21:36Z",
          "tree_id": "343fa7c5bb698081b29872a7da25ad969d66bfb2",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/1e5cfea46b5cfce420d74cd9bad3e9e2c061e2ef"
        },
        "date": 1795238611233,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 2.281981,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 10.459123,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 45.737118,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 5.154112,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 9.127154,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "57f42ef19e9e8c6f29c688e09189db8281cf76db",
          "message": "ci: the follower holds nv-rs out until its bump #384 can land, so it no longer blocks the other Components (#472) (#495)",
          "timestamp": "2026-11-21T05:23:50Z",
          "tree_id": "25cb19e48930d301245cc0bd6f2d0d44c36202ed",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/57f42ef19e9e8c6f29c688e09189db8281cf76db"
        },
        "date": 1795238745953,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 2.289197,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 10.435557999999999,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 45.861450999999995,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 5.149529,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 9.158661,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "290081373+jorisjonkers-dev-agents[bot]@users.noreply.github.com",
            "name": "jorisjonkers-dev-agents[bot]",
            "username": "jorisjonkers-dev-agents[bot]"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "5107f2ffa485fd78b81169e1184d6131506245b4",
          "message": "chore(deps): bump lodwright-rs to 0.13.0 (#497)\n\nCo-authored-by: jorisjonkers-dev-agents[bot] <290081373+jorisjonkers-dev-agents[bot]@users.noreply.github.com>",
          "timestamp": "2026-11-21T05:53:15Z",
          "tree_id": "0312b494f7813d5fe7a62d52399d089a33a4e03f",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/5107f2ffa485fd78b81169e1184d6131506245b4"
        },
        "date": 1795240510614,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 2.434645,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 11.172368,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 47.552986999999995,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 6.552734999999999,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 9.356122999999998,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "bc9d6c860901c4b1a58a789923020fa1be229958",
          "message": "refactor(gui): lod settings actions are typed in-process jobs (#406) (#496)\n\n* refactor(gui): lod settings show, set, unset, reset and undo are typed in-process jobs (#406)\n\n* test: an action that is not converted yet is update-check, as lod settings are converted now (#406)",
          "timestamp": "2026-11-21T06:00:28Z",
          "tree_id": "743276edbb71e095bbbd9c330d06974a20279555",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/bc9d6c860901c4b1a58a789923020fa1be229958"
        },
        "date": 1795240933035,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.164361,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 4.956402000000001,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 23.755470000000003,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 1.727861,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 7.512807,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "cf02b15b1881fa912f0f8132210f70074967dfde",
          "message": "fix(runner): a timeout, the output cap or a cancel ends the programs a tool started too (#53) (#499)",
          "timestamp": "2026-11-21T06:12:59Z",
          "tree_id": "05e803f719ee28ef040217854911690dc83d3279",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/cf02b15b1881fa912f0f8132210f70074967dfde"
        },
        "date": 1795241705189,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 2.314328,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 10.659503,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 47.333923999999996,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 5.282984999999999,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 9.661356,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "b898767ccd27a6631fb621e935b69b8f293b3479",
          "message": "refactor(gui): the update steps are typed in-process jobs (#406) (#501)\n\n* refactor(gui): update check, status, download, install and rollback are typed in-process jobs (#406)\n\n* test(cli): the update steps' printing, refusals and word checks are covered (#406)",
          "timestamp": "2026-11-21T06:39:08Z",
          "tree_id": "d2310fcb3acc0e532624ba8967d6ae4a3fa2274b",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/b898767ccd27a6631fb621e935b69b8f293b3479"
        },
        "date": 1795243263936,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 2.277949,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 10.526004,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 45.981365000000004,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 5.142416000000001,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 9.277716999999999,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "1db3c7f1635416c4a9d63dc3f268f19e0cf6ed9e",
          "message": "feat(gui): Undo for the last change on the Mods page, through the journal raul rollback uses (#500) (#503)",
          "timestamp": "2026-11-21T06:41:14Z",
          "tree_id": "0c272459bb37489c7c78c730825b319ef8185a5a",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/1db3c7f1635416c4a9d63dc3f268f19e0cf6ed9e"
        },
        "date": 1795243389515,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 2.2904,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 10.62811,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 46.675398,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 5.181373000000001,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 9.524647,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "8972ff9471b66807b61849deb6df43bf4c2c87a7",
          "message": "fix(gui): the LOD progress names its step and shows the elapsed time (#502) (#504)\n\n* fix(gui): the LOD progress names its step and shows the time the run has taken (#502)\n\n* test(gui): the LOD run test looks for the leave-this-page line, which now follows the step name (#502)",
          "timestamp": "2026-11-21T06:53:00Z",
          "tree_id": "10c8ccecc50ab26425508ffa02e01bb3ef641720",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/8972ff9471b66807b61849deb6df43bf4c2c87a7"
        },
        "date": 1795244080561,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.913527,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 8.713955,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 37.309162,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 5.097362,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 7.364804,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "8e73ac3672b52e77f71a25eb1ca7c5a73a01262f",
          "message": "fix(release): a release without installers fails loudly; the .deb is named raul, has a Maintainer and declares its libraries (#505, #506) (#507)\n\n#505: v0.5.0 was published with no assets because the macOS build job failed, the publish job was skipped and nothing\nreported the empty release. The publish job now fails before attaching anything when an installer is missing (a dry run\nincluded), checks the release's asset list after the upload, and a new job fails a release that ended without its\ninstallers and says which run completes it.\n\n#506: the .deb is named raul, carries a Maintainer and a Depends line for the libraries the window and the engine open\nat run time. The release workflow installs it in clean Debian and Ubuntu containers and starts raul --version and the\nwindow there. The README lists the libraries the AppImage and the tar.gz need.",
          "timestamp": "2026-11-21T07:46:37Z",
          "tree_id": "ead05c9d8a91346fe11ab5e1613fdf9f9afa4903",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/8e73ac3672b52e77f71a25eb1ca7c5a73a01262f"
        },
        "date": 1795247394053,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.525916,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 7.0116950000000005,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 28.010928,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 4.017909,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 6.271887,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "290081373+jorisjonkers-dev-agents[bot]@users.noreply.github.com",
            "name": "jorisjonkers-dev-agents[bot]",
            "username": "jorisjonkers-dev-agents[bot]"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "dd75f28962749b8c628e58280dbcabcf8ff5289e",
          "message": "chore(deps): bump lodwright-rs to 0.14.0 (#508)\n\n* chore(deps): bump lodwright-rs to 0.14.0\n\n* fix(lod): build the progress events of the tests on the 0.14.0 library, which has more fields\n\n* chore(contracts): the lodwright request schema snapshot of 0.14.0\n\n---------\n\nCo-authored-by: jorisjonkers-dev-agents[bot] <290081373+jorisjonkers-dev-agents[bot]@users.noreply.github.com>\nCo-authored-by: J.W. Jonkers <info@jorisjonkers.dev>",
          "timestamp": "2026-11-21T08:20:53Z",
          "tree_id": "3b600855b53035b9080b9cb2cad638a2c08d743c",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/dd75f28962749b8c628e58280dbcabcf8ff5289e"
        },
        "date": 1795249454097,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.66014,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 7.126473000000001,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 28.495981999999998,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 4.006267,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 6.401338,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "4cf133574b149c7f56f4cd234a37a7a993309764",
          "message": "fix(gui): the Undo of a Remove goes when the Mod is installed again (#510) (#511)",
          "timestamp": "2026-11-21T08:34:47Z",
          "tree_id": "bce83a2887ad940e4bf0df571886f56d83d946e4",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/4cf133574b149c7f56f4cd234a37a7a993309764"
        },
        "date": 1795250203369,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 2.2885560000000003,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 10.412101999999999,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 45.280729,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 5.3220089999999995,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 9.097961,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "996b04c4bc1b7b257129d19c3804403b171fecfa",
          "message": "feat(lod): the LOD bar follows the whole run, and rows for the three experimental water switches (closes #502) (#509)\n\n* feat(lod): the LOD bar follows the whole run, and rows for the three experimental water switches (#502)\n\n* fix(lod): a step that only starts stays a phase; a finished block carries the run-wide count; formatting",
          "timestamp": "2026-11-21T08:39:52Z",
          "tree_id": "8383248c489d9efc03fe188c79ad5ae8d8704a82",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/996b04c4bc1b7b257129d19c3804403b171fecfa"
        },
        "date": 1795250516671,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.457636,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 6.2006179999999995,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 28.37527,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 2.140838,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 9.033559,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "b4c845bed43fae526a006053ee0f6a41a6e36b2a",
          "message": "chore(deps): bump nv-rs to 0.19.0 (#451) (#512)",
          "timestamp": "2026-11-21T09:59:39Z",
          "tree_id": "5585d51c68ebe2f81c17159a4b8af15cf12f71b2",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/b4c845bed43fae526a006053ee0f6a41a6e36b2a"
        },
        "date": 1795255301257,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 2.312369,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 10.526983,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 46.727179,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 5.195411,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 9.791622,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "290081373+jorisjonkers-dev-agents[bot]@users.noreply.github.com",
            "name": "jorisjonkers-dev-agents[bot]",
            "username": "jorisjonkers-dev-agents[bot]"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "7c2dbc94dbfbefa9b1582189953e12e0071e4e48",
          "message": "chore(main): release 0.6.0 (#329)\n\nCo-authored-by: jorisjonkers-dev-agents[bot] <290081373+jorisjonkers-dev-agents[bot]@users.noreply.github.com>",
          "timestamp": "2026-11-21T13:11:20+01:00",
          "tree_id": "165a68ae2c0d29924794e6d71bb9e4fd450210ee",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/7c2dbc94dbfbefa9b1582189953e12e0071e4e48"
        },
        "date": 1795263198871,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.358543,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 6.026946,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 27.443661000000002,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 2.086738,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 7.315302,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "290081373+jorisjonkers-dev-agents[bot]@users.noreply.github.com",
            "name": "jorisjonkers-dev-agents[bot]",
            "username": "jorisjonkers-dev-agents[bot]"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "57f846513474640a5d4df5c5d7fb0512503ac613",
          "message": "chore(deps): bump lodwright-rs to 0.15.0 (#513)\n\n* chore(deps): bump lodwright-rs to 0.15.0\n\n* fix(deps): re-vendor the lodwright request schema for 0.15.0\n\n---------\n\nCo-authored-by: jorisjonkers-dev-agents[bot] <290081373+jorisjonkers-dev-agents[bot]@users.noreply.github.com>\nCo-authored-by: J.W. Jonkers <info@jorisjonkers.dev>",
          "timestamp": "2026-11-21T13:30:10Z",
          "tree_id": "9a61f8ec1a942e4e3d777aa8c0cc492b65080fb7",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/57f846513474640a5d4df5c5d7fb0512503ac613"
        },
        "date": 1795267926286,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 2.2494009999999998,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 10.341033,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 45.666724,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 5.100912,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 9.550331,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "f335397243f34247c0e64d456cca3e76da981063",
          "message": "feat(lod): a row to pack the generated LOD into one archive, off by default and experimental (#347) (#518)",
          "timestamp": "2026-11-21T13:40:43Z",
          "tree_id": "20d29dd94f560b32177c9bba3c53a7445404c55b",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/f335397243f34247c0e64d456cca3e76da981063"
        },
        "date": 1795268561727,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 2.343429,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 10.862758,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 47.813431,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 5.141633,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 9.704782999999999,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "3bf921275d9a47c235b9d8e250b1b7bcfbf8c4e2",
          "message": "docs: README status after v0.6.0, and what the attestation check needs (#514, #515) (#522)",
          "timestamp": "2026-11-21T13:54:03Z",
          "tree_id": "512ef94c988626dbbe7264954cf9e4db04251dc4",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/3bf921275d9a47c235b9d8e250b1b7bcfbf8c4e2"
        },
        "date": 1795269366686,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.68771,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 7.8427180000000005,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 32.725257,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 4.403913,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 7.720453,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "973f6a6a120495661eceef59e3b7c74bd48e4d39",
          "message": "docs(release): the release notes open with how to install and check a download, and a repeated run does not add the sections twice (#516) (#523)",
          "timestamp": "2026-11-21T14:02:58Z",
          "tree_id": "dbaeb1538bbec8a07c53bb8726c026a27051c155",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/973f6a6a120495661eceef59e3b7c74bd48e4d39"
        },
        "date": 1795269902075,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.470345,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 6.337921,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 29.282253,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 2.150525,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 8.358492,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "b9c007c011d0c51cb0d148811aff6cb5cc16f536",
          "message": "chore(deps): bump nv-rs to 0.20.0 (#524)",
          "timestamp": "2026-11-21T15:26:11Z",
          "tree_id": "65653ecdb7daea7a590179ca101b66549a78c2a5",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/b9c007c011d0c51cb0d148811aff6cb5cc16f536"
        },
        "date": 1795274895863,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.414884,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 6.258992,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 29.431137,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 2.161876,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 8.19017,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "290081373+jorisjonkers-dev-agents[bot]@users.noreply.github.com",
            "name": "jorisjonkers-dev-agents[bot]",
            "username": "jorisjonkers-dev-agents[bot]"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "c11e3f7a1b3b0f0d38c8c70554f494ced6e04fa2",
          "message": "chore(deps): bump nvmod to 0.17.0 (#525)\n\nCo-authored-by: jorisjonkers-dev-agents[bot] <290081373+jorisjonkers-dev-agents[bot]@users.noreply.github.com>",
          "timestamp": "2026-11-21T15:39:06Z",
          "tree_id": "b755bb4dd4f206d7dd23a28eb7615b5021fba002",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/c11e3f7a1b3b0f0d38c8c70554f494ced6e04fa2"
        },
        "date": 1795275840009,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 2.307677,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 10.551725,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 46.744561,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 5.205806,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 9.518742999999999,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "290081373+jorisjonkers-dev-agents[bot]@users.noreply.github.com",
            "name": "jorisjonkers-dev-agents[bot]",
            "username": "jorisjonkers-dev-agents[bot]"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "e8eed2959011928ff0b0003ef08f521d9efe2f2f",
          "message": "chore(deps): bump lodwright-rs to 0.15.1 (#526)\n\nCo-authored-by: jorisjonkers-dev-agents[bot] <290081373+jorisjonkers-dev-agents[bot]@users.noreply.github.com>",
          "timestamp": "2026-11-21T16:21:57Z",
          "tree_id": "51fcb0e578d154e509d89b8f232ea5d82d0ef0a3",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/e8eed2959011928ff0b0003ef08f521d9efe2f2f"
        },
        "date": 1795278237415,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 2.4261600000000003,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 11.242297,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 47.006364000000005,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 6.484537,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 8.984256,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "e675bd65ab891d12730976a4d4b4187b83b7b58f",
          "message": "docs: README status line names no release version (#527) (#528)\n\nIt said first release (v0.6.0) and nothing updates it at a release. Checked: only the README changes; the other install text (file names, attestation command, anchor) holds for later versions.",
          "timestamp": "2026-11-21T18:18:10Z",
          "tree_id": "92f804ad4dc217ccb5d1d5b63e50a43c22493677",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/e675bd65ab891d12730976a4d4b4187b83b7b58f"
        },
        "date": 1795285188332,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.8876570000000001,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 8.606917000000001,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 35.990758,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 4.938542,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 7.984256,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "9a47f17d2564bccac357f6bf3969fd12e3bb5517",
          "message": "fix(lod): far lakes and rivers are drawn with the generated LOD (lodwright 0.15.1) (#530)\n\nREADME note for users of v0.6.0: its generated LOD had no far water; newer releases draw it, and the LOD is generated again. Closes #529",
          "timestamp": "2026-11-21T18:24:34Z",
          "tree_id": "fdef458f0cea87a4643852d30dceb81dca1ee819",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/9a47f17d2564bccac357f6bf3969fd12e3bb5517"
        },
        "date": 1795285594004,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 2.296196,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 10.495970999999999,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 45.966986,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 5.155043,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 9.454447,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "ce72a51386d95d191a2c30254ecccfd7bd10adaa",
          "message": "chore(deps): bump nv-rs to 0.20.1 (#533)",
          "timestamp": "2026-11-21T20:02:46+01:00",
          "tree_id": "4695d63348581c6e669f21d2c08f1ac097eec529",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/ce72a51386d95d191a2c30254ecccfd7bd10adaa"
        },
        "date": 1795287870362,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.902002,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 8.642185,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 36.660923999999994,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 4.951327,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 7.552013,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "1a066ad691d794aef7540710140570b696fc47ca",
          "message": "feat(lod): the generated LOD is packed into one archive by default (#534)\n\n* feat(lod): the generated LOD is packed into one archive by default\n\nOutput.pack defaults to on and its row is no longer experimental; the plan refuses with a plain sentence when no plugin slot is left for the stub; request and settings fixtures regenerated; tests cover a loose Mod from before (kept until the next generate, which packs), the packed and loose forms either way, and the refusal.\n\n* fix(lod): the packing test builds its plugin list without a clippy lint; README no longer calls packing experimental",
          "timestamp": "2026-11-21T20:14:43+01:00",
          "tree_id": "7123c065c0e6b92f20573f4d67caa57c387a5402",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/1a066ad691d794aef7540710140570b696fc47ca"
        },
        "date": 1795288610556,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 2.306983,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 10.568273,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 47.873461999999996,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 5.2781,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 10.130774,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "562b91cb16598330eeae365787f5420bb7b219f2",
          "message": "feat(gui): a switch for each plugin on the Load order page, and the stub of a packed LOD asks before it is turned off (#532)\n\n* feat(gui): a switch for each plugin on the Load order page, and the stub of a packed LOD asks before it is turned off (#531)\n\nplugins-enable and plugins-disable are registry commands and direct jobs (nvmod_api::plugins::change). Turning a plugin on or off is the last change of the Instance, so the sort's Undo is not offered after it. Checked: page end-to-end test on a synthetic Instance (off, on, stub asks, Cancel writes nothing), direct job test, model tests, clippy, snapshots regenerated with the snapshot tool.\n\n* test(gui): the registry test knows the two plugin switch commands",
          "timestamp": "2026-11-21T21:51:21+01:00",
          "tree_id": "e4d2c3c1b00f1a35b73f2028c27d48bd1339dd0c",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/562b91cb16598330eeae365787f5420bb7b219f2"
        },
        "date": 1795294405840,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 2.283022,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 10.431051,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 45.67217,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 5.074485999999999,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 8.985432999999999,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "d4da3b2c8cb955ccee1aa92cc3b3ee50e29ee916",
          "message": "fix(lod): the LOD page header says when the LOD Mod is out of date instead of All blocks up to date (#535) (#539)\n\nThe header counts blocks; a setting that rebuilds none (packing) left it saying all is current while the existing-Mod line said generate again. It now follows that line. Checked: unit test over current, unknown, may and must; page snapshots and fits-window unchanged; clippy.",
          "timestamp": "2026-11-21T21:59:11+01:00",
          "tree_id": "674793a1d4812f75113fc159dcacb6490155d2ed",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/d4da3b2c8cb955ccee1aa92cc3b3ee50e29ee916"
        },
        "date": 1795294849078,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.898293,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 8.653005,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 36.68923,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 5.006211,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 7.72868,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "77b796cd5e8ee3fc30db0634873d7c1398494d20",
          "message": "fix(gui): window error texts name no flag and no command for the known hints (#540) (#542)\n\nThe shared error widget rewrites the hints nvmod and the drivers give for a command line (--with-masters, --force, nvmod rollback, raul sort, raul ttw --resume, raul mods) into what to do in the window. Checked: unit test of the table, end-to-end Load order test (a plugin whose master is off), clippy.",
          "timestamp": "2026-11-21T22:21:52+01:00",
          "tree_id": "d50e6e925b518351f0d3e5b7a5fc00c8c80abc93",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/77b796cd5e8ee3fc30db0634873d7c1398494d20"
        },
        "date": 1795296208738,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.898589,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 8.663983,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 36.293467,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 5.067448,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 7.3329320000000004,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "d0c4ba0e18e73741e6e31e22c2c7ca8e9005813a",
          "message": "feat(scene): raul scene and raul bench game, the engine's picture, soak, sweep and bench tool through a Profile (#546)\n\n* feat(scene): raul scene and raul bench game run the engine's picture, soak, sweep and bench tool through a Profile (#545)\n\n* fix(scene): lock file of the GUI workspace, absolute paths in the data folder tests on Windows, run folder name and one variant name in the label (#545)",
          "timestamp": "2026-11-22T21:38:36+01:00",
          "tree_id": "8cb3913ce55c853ff8a58b58ff846237ae60ec6b",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/d0c4ba0e18e73741e6e31e22c2c7ca8e9005813a"
        },
        "date": 1795380146872,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.598733,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 7.360436,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 30.818797,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 4.0142880000000005,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 6.662534,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "604fe87605b21ad3365f3c9acab0208a6094c7ac",
          "message": "feat(scene): link the engine's scene library in process (#555)\n\n* chore(deps): bump nv-rs to 0.21.0\n\n* feat(scene): link the engine's scene library into raul and start the game child from raul's own binary (#545)\n\n* build(gui): lock file of the GUI workspace gains the engine's scene library (#545)\n\n* docs(scene): the engine's scene library is linked in process (#545)\n\n* fix(scene): the launcher test compares the child's folder with its resolved path (#545)",
          "timestamp": "2026-11-22T22:17:26+01:00",
          "tree_id": "0a2a26b5bab4c877519c8b9a8d074d8f3e0bc1ed",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/604fe87605b21ad3365f3c9acab0208a6094c7ac"
        },
        "date": 1795382536554,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 2.299567,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 10.512988,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 45.286039,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 5.120516,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 9.264211,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "29139614+renovate[bot]@users.noreply.github.com",
            "name": "renovate[bot]",
            "username": "renovate[bot]"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "427dc7efadf876a30b3f940ee8f959f71dd946f7",
          "message": "chore(deps): lock file maintenance (#597)\n\nCo-authored-by: renovate[bot] <29139614+renovate[bot]@users.noreply.github.com>",
          "timestamp": "2026-11-23T03:13:14Z",
          "tree_id": "299f3dab7eb3c1d1f651fdad653a4a84d942395f",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/427dc7efadf876a30b3f940ee8f959f71dd946f7"
        },
        "date": 1795403885205,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 2.293399,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 10.382684,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 45.210899999999995,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 5.1705309999999995,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 9.139348,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "5bc55124c04c11386419c826e0958e96a805ce6b",
          "message": "fix(ci): install the Component follower's Renovate from public registry URLs again (#598)\n\nLock file maintenance (#597) rewrote every resolved URL in\n.github/renovate-runner/package-lock.json to the package mirror. The\nComponents workflow installs from that lock with npm ci on a GitHub\nrunner, which has no login for the mirror, so every run since 06:24 UTC\nstops at 'Install Renovate' with E401 and no Component bump is opened.\n\nRestore the lock as it was before #597 (Renovate 44.224.1, registry\nURLs, the state the workflow last ran green with) and keep Renovate's\nnpm updates and lock maintenance out of that folder, which is bumped\nby hand as components.yml says.",
          "timestamp": "2026-11-23T09:38:48+01:00",
          "tree_id": "a84045e502745b1eb687e113c90922e02b352509",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/5bc55124c04c11386419c826e0958e96a805ce6b"
        },
        "date": 1795423348323,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.607229,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 7.312652,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 30.103728999999998,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 4.009019,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 7.220002,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "290081373+jorisjonkers-dev-agents[bot]@users.noreply.github.com",
            "name": "jorisjonkers-dev-agents[bot]",
            "username": "jorisjonkers-dev-agents[bot]"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "6bd943b39f7faecb7797c817b8b22fac937b36c7",
          "message": "chore(deps): bump nv-rs to 0.23.0 (#599)\n\n* chore(deps): bump nv-rs to 0.23.0\n\n* fix(deps): bring the GUI lock to nv-rs 0.23.0's engine versions and fill the scene variant's env\n\nThe GUI lock held wgpu-core, its platform deps, wgpu-naga-bridge, wgpu-types\nand naga-types at 30.0.2 where nv-rs 0.23.0 pins 30.0.1, and bumpalo and errno\none patch ahead. Lowered with cargo update --precise. cc stays at 1.8.0 because\na dependency requires it below 1.9: the allow list says so, and drops the\naccepted cc and shlex lines that no longer apply.\n\nnv-rs 0.23.0 added env to fork_scene::tool::Variant; raul scene run passes none.\n\n* fix(deps): keep the rest of the GUI lock as it was when bringing wgpu to nv-rs's versions\n\nLowering the engine families re-resolved gpu-allocator to windows 0.58, whose\ntypes do not match the windows 0.62 that nv-rs's vendored wgpu-hal uses, so the\nWindows build failed. Restore the unrelated entries (gpu-allocator's windows\n0.62.2, the windows-sys picks) and accept the patch-release drift of bumpalo\nand errno in the allow list instead of lowering them.\n\n---------\n\nCo-authored-by: jorisjonkers-dev-agents[bot] <290081373+jorisjonkers-dev-agents[bot]@users.noreply.github.com>\nCo-authored-by: J.W. Jonkers <info@jorisjonkers.dev>",
          "timestamp": "2026-11-23T16:54:26+01:00",
          "tree_id": "908df14527bdc18155ea38a54fdc154228f156d0",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/6bd943b39f7faecb7797c817b8b22fac937b36c7"
        },
        "date": 1795449572403,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 2.271468,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 10.329021000000001,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 45.130339,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 5.080007999999999,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 9.054316,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "29139614+renovate[bot]@users.noreply.github.com",
            "name": "renovate[bot]",
            "username": "renovate[bot]"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "708d740762b57a25a864cc143acd06ae1d736129",
          "message": "fix(deps): update minor and patch dependencies (#596)\n\n* fix(deps): update minor and patch dependencies\n\n* fix(core): read disks through the sysinfo 0.40 listing API\n\nListing disks can now fail. Report that as unknown free space, the result this function already has for storage it cannot read.\n\n* fix(deps): refresh the GUI lock for the sysinfo and zip bumps\n\nThe lock no longer matched the manifests after the sysinfo 0.40 and zip 9.6.0 bumps\n(--locked refused it). Refreshed without moving the wgpu family or gpu-allocator;\nzip 9.6.0 and the nix 0.32 it needs are accepted drift in the allow list.\n\n---------\n\nCo-authored-by: renovate[bot] <29139614+renovate[bot]@users.noreply.github.com>\nCo-authored-by: J.W. Jonkers <info@jorisjonkers.dev>",
          "timestamp": "2026-11-23T16:15:05Z",
          "tree_id": "5c0ae74ef0b45f293355777351d56ee874f3081f",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/708d740762b57a25a864cc143acd06ae1d736129"
        },
        "date": 1795450797967,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 2.301347,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 10.441875999999999,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 47.60941,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 5.158356,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 9.354997000000001,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "9d345c49d4c3c2da4a2df76a9c9312261d4e0483",
          "message": "chore(renovate): leave the GUI lock out of lock file maintenance (#601)\n\nLock file maintenance re-resolves the whole crates/raul-gui/Cargo.lock and moved the\nengine's wgpu family and gpu-allocator past the versions nv-rs's lock pins (#599).\nThe lock now moves only with an engine pointer bump or a reviewed update.",
          "timestamp": "2026-11-23T17:31:52+01:00",
          "tree_id": "88b33a8d60c753511c21db173dfc14ff56a011db",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/9d345c49d4c3c2da4a2df76a9c9312261d4e0483"
        },
        "date": 1795451714388,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.518105,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 6.926884,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 28.021606000000002,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 3.9620109999999995,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 6.296742999999999,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "6835ab05eed7bf0e2b283f3a1cf7acd57be83043",
          "message": "docs(adr): mark where ADR-0018 supersedes known-good.toml (#603)\n\nADR-0005 and ADR-0008 already say they are superseded by ADR-0018, which removed\nknown-good.toml. ADR-0001, 0011, 0015, 0016 and 0017 still name the file or the\nchain of sets without saying so. Each gets a dated-by-reference note; no text is rewritten.",
          "timestamp": "2026-11-23T18:05:52+01:00",
          "tree_id": "db98617639daf81a6b0b993179b26f076156dcca",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/6835ab05eed7bf0e2b283f3a1cf7acd57be83043"
        },
        "date": 1795453682383,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 2.3051999999999997,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 10.524138,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 47.086869,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 5.467229,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 10.080069,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "290081373+jorisjonkers-dev-agents[bot]@users.noreply.github.com",
            "name": "jorisjonkers-dev-agents[bot]",
            "username": "jorisjonkers-dev-agents[bot]"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "0e2d3d273869a46182c57e0dd6ecca4584706ebd",
          "message": "chore(deps): bump lodwright-rs to 0.16.1 (#602)\n\n* chore(deps): bump lodwright-rs to 0.16.0\n\n* fix(lod): keep lodwright's warnings file out of the generated Mod\n\nlodwright 0.16.0 writes lodwright-warnings.json beside its manifest. It describes the run and is not a game file, so it stays in lodwright's output folder.\n\n* chore(deps): bump lodwright-rs to 0.16.1\n\n0.16.1 stops a run from reading the packed output of an earlier run as the game's archive, which lost far-land tiles on 0.16.0.\n\n* fix(lod): follow lodwright's on-by-default water walls and skirts\n\nlodwright now turns water walls and block skirts on unless a request turns them off. raul never wrote a false value for water walls, so a Profile could not turn them off, and its settings text still said both were off by default. The contract snapshots follow the pinned release.\n\n* test(gui): the LOD settings page shows water walls on by default\n\n---------\n\nCo-authored-by: jorisjonkers-dev-agents[bot] <290081373+jorisjonkers-dev-agents[bot]@users.noreply.github.com>\nCo-authored-by: J.W. Jonkers <info@jorisjonkers.dev>",
          "timestamp": "2026-11-23T18:51:46+01:00",
          "tree_id": "86e63bd031e3152fabd98922bb00e514b05d1370",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/0e2d3d273869a46182c57e0dd6ecca4584706ebd"
        },
        "date": 1795456413360,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.893713,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 8.589818000000001,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 35.772049,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 5.1000630000000005,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 7.393083,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "290081373+jorisjonkers-dev-agents[bot]@users.noreply.github.com",
            "name": "jorisjonkers-dev-agents[bot]",
            "username": "jorisjonkers-dev-agents[bot]"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "ef51fe70ec6557d9b8fe772a09d99a143d336000",
          "message": "chore(deps): bump lodwright-rs to 0.16.2 (#605)\n\nCo-authored-by: jorisjonkers-dev-agents[bot] <290081373+jorisjonkers-dev-agents[bot]@users.noreply.github.com>",
          "timestamp": "2026-11-23T22:10:26+01:00",
          "tree_id": "35ddd0fe6e010a87212106a5aa72718c7d92a6f5",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/ef51fe70ec6557d9b8fe772a09d99a143d336000"
        },
        "date": 1795468338540,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.041953,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 4.614567,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 21.260905,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 1.495479,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 4.989821999999999,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "290081373+jorisjonkers-dev-agents[bot]@users.noreply.github.com",
            "name": "jorisjonkers-dev-agents[bot]",
            "username": "jorisjonkers-dev-agents[bot]"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "bf8a803a35924b5f2e61a35c62eaae47e2fca4c7",
          "message": "chore(deps): bump lodwright-rs to 0.16.3 (#606)\n\n* chore(deps): bump lodwright-rs to 0.16.3\n\n* fix(lod): expect the override marker in a packed LOD Mod and state its limit\n\nlodwright 0.16.3 writes an empty override marker beside the packed\narchive. The packing test now expects it and checks that loose output\nremoves it. The README and the setting's help say it was checked on one\nview in the engine port and needs JIP LN on the original game.\n\n---------\n\nCo-authored-by: jorisjonkers-dev-agents[bot] <290081373+jorisjonkers-dev-agents[bot]@users.noreply.github.com>\nCo-authored-by: J.W. Jonkers <info@jorisjonkers.dev>",
          "timestamp": "2026-11-23T22:46:27+01:00",
          "tree_id": "d08c7ef19188a857a41ebc6526de79d958b5d942",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/bf8a803a35924b5f2e61a35c62eaae47e2fca4c7"
        },
        "date": 1795470498779,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.1469589999999998,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 5.052195,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 23.338528,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 1.687639,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 7.787268,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "0bc0fa34dc0f3eec87d7fa9a3c165c443ad732b8",
          "message": "feat(lod): pass far-shape rules for known load orders to lodwright (#604)\n\n* chore(deps): bump lodwright-rs to 0.16.0\n\n* feat(lod): pass far-shape rules for known load orders to lodwright\n\nThe rules are data and reach the request only for a load order that has their world, so any other load order keeps its request and digest. Closes #600\n\n* test(lod): state the far-shape rule checks in the form the lints ask for\n\n---------\n\nCo-authored-by: jorisjonkers-dev-agents[bot] <290081373+jorisjonkers-dev-agents[bot]@users.noreply.github.com>",
          "timestamp": "2026-11-23T23:12:42+01:00",
          "tree_id": "cb8c2c9111dfd907ab4bcfc019cc0781dc3d7211",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/0bc0fa34dc0f3eec87d7fa9a3c165c443ad732b8"
        },
        "date": 1795472096280,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.4044699999999999,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 6.417104,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 31.437694,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 2.1843510000000004,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 8.10281,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "29139614+renovate[bot]@users.noreply.github.com",
            "name": "renovate[bot]",
            "username": "renovate[bot]"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "6c900e4796dd07b5da586a5a7c6ac51b1f83c779",
          "message": "fix(deps): update minor and patch dependencies (#607)\n\n* fix(deps): update minor and patch dependencies\n\n* fix(deps): take zip 9.6.1 and sysinfo 0.40.4 into the GUI workspace lock\n\nThe GUI workspace has its own Cargo.lock, which the update left at the old\nversions, so every --locked step failed on macOS, Windows and the GUI job.\nOnly the two package entries change; the rest of the lock is as it was.\n\n* fix(deps): accept zip 9.6.1 against nv-rs's 9.5.1 in the engine lock check\n\nThe accepted drift named 9.6.0, so the Engine link check reported the new pin\nas unaccepted and the old line as stale. Checked with check-component-locks.\n\n---------\n\nCo-authored-by: renovate[bot] <29139614+renovate[bot]@users.noreply.github.com>\nCo-authored-by: J.W. Jonkers <info@jorisjonkers.dev>",
          "timestamp": "2026-11-24T06:23:18Z",
          "tree_id": "f934d910a33776cba38e9cb35deb094a7f8e3b62",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/6c900e4796dd07b5da586a5a7c6ac51b1f83c779"
        },
        "date": 1795501584263,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 2.413775,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 11.355766999999998,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 51.238833,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 5.902609,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 11.546397,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "290081373+jorisjonkers-dev-agents[bot]@users.noreply.github.com",
            "name": "jorisjonkers-dev-agents[bot]",
            "username": "jorisjonkers-dev-agents[bot]"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "2294c13414f46fd1133400ed7cf5dc68708903ae",
          "message": "chore(deps): bump lodwright-rs to 0.17.0 (#609)\n\n* chore(deps): bump lodwright-rs to 0.17.0\n\n* fix(contracts): refresh the lodwright-request snapshot to lodwright 0.17.0\n\nlodwright 0.17.0 adds include rules and the full-model shape options to\nthe request schema; the snapshot test compares the copy with the pinned\nrelease's schema.\n\n---------\n\nCo-authored-by: jorisjonkers-dev-agents[bot] <290081373+jorisjonkers-dev-agents[bot]@users.noreply.github.com>\nCo-authored-by: J.W. Jonkers <info@jorisjonkers.dev>",
          "timestamp": "2026-11-24T10:12:25+01:00",
          "tree_id": "8dd8ca815690cd95ca52f98bf346eb4fed0b2277",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/2294c13414f46fd1133400ed7cf5dc68708903ae"
        },
        "date": 1795511842214,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 2.265022,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 10.131924,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 45.278304999999996,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 5.026368,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 8.686617,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "35fcb43c515d3b528919e99fbb702e36b41e602d",
          "message": "feat(lod): put the base game's lamp posts into the far view for every load order (#610)\n\n* feat(lod): pass include rules for load orders that carry their plugin to lodwright\n\n* feat(lod): put the base game's lamp posts into the far view for every load order\n\nraul's include rules now name the base game's own street lamp and lamp-post\nmodels (Strip lamps, street lights, lamp posts, parking lot lights, the\nCapital's traffic-light street lights, the Lamplight lamp) with a far shape\nmade from each full model, for any load order. The rule for Street Lights\nTTW.esm stays and applies only when that plugin is loaded.\n\nThe rules are serialised through their own types before entering the request,\nso a limit reads 0.05 there and not the f64 nearest its f32 value.",
          "timestamp": "2026-11-24T10:36:35+01:00",
          "tree_id": "1b7671245a66bca0f0a93ec11dcfc0f4de5d78e8",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/35fcb43c515d3b528919e99fbb702e36b41e602d"
        },
        "date": 1795513125544,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 2.293453,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 10.543017,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 45.653012,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 5.135072,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 9.017589,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "290081373+jorisjonkers-dev-agents[bot]@users.noreply.github.com",
            "name": "jorisjonkers-dev-agents[bot]",
            "username": "jorisjonkers-dev-agents[bot]"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "802199f2628c25e96698a653af7925e6a438ee85",
          "message": "chore(deps): bump nvmod to 0.17.1 (#611)\n\nCo-authored-by: jorisjonkers-dev-agents[bot] <290081373+jorisjonkers-dev-agents[bot]@users.noreply.github.com>",
          "timestamp": "2026-11-24T10:55:59+01:00",
          "tree_id": "d6261b5e88204a0a8b51fb5a136e0a96806d05b8",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/802199f2628c25e96698a653af7925e6a438ee85"
        },
        "date": 1795514255552,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.514334,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 7.045588,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 27.905006,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 3.966494,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 6.432956,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "560f901e5eeb67a02fc232b92ed58598c1c6ed24",
          "message": "fix(scene): picture the Instance's base game, not the game.newvegas setting (#615)\n\n* fix(scene): picture the Instance's base game, not the game.newvegas setting\n\nCloses #613\n\n* style(scene): format the base-game test\n\n* fix(scene): refuse a game folder that is not a folder before any start; test the soak's game folder",
          "timestamp": "2026-11-24T15:05:05+01:00",
          "tree_id": "2cc83601a46418b919d3b464eaf87df8e404f861",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/560f901e5eeb67a02fc232b92ed58598c1c6ed24"
        },
        "date": 1795529235011,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 2.249575,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 10.325656,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 45.111672999999996,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 5.036611,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 9.152386,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "d0fc468b05cd1a51da16486f4a791d0006024487",
          "message": "docs: rewrite the README with a tour of raul's pages and LOD pictures (#616)\n\n* docs: rewrite the README with a tour of raul's pages and LOD pictures\n\nThe README now walks through setup, Mods, Load order, LOD, Tale of Two Wastelands and Play with\nthe reviewed page snapshots of crates/raul-gui/tests/snapshots, shows two before/after pictures of\nthe far view lodwright generates for a modded load order, and says in a short paragraph why the\nwork is split into Components. docs/images holds the LOD pictures, also for the Component READMEs.\n\n* docs: tighten three README claims found in review\n\nMods go into the Instance (no wider promise about the game folder), the Mods page undoes the last\nchange, and the pinned set cites ADR-0018 beside ADR-0001.\n\n* docs: list the README's three game pictures in the asset notice\n\nThe asset guard (ADR-0014) refuses an unlisted picture. The three far-view pictures in docs/images\nare listed with what they show, where they come from and that they are kept for the README only;\nthe guard stays as strict for every other file.",
          "timestamp": "2026-11-24T15:52:34+01:00",
          "tree_id": "ead9fb893c9027964e301b46747e2b624caef432",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/d0fc468b05cd1a51da16486f4a791d0006024487"
        },
        "date": 1795532068176,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.050747,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 4.626168,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 21.333701,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 1.500778,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 5.011653,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "ed8fd6adb45453d790eed461927b43c20581980f",
          "message": "fix(lod): a generated LOD Mod's stub plugin is active and last after every run (#617)\n\n* fix(lod): a generated LOD Mod's stub plugin is active and last after every run\n\nInstalling a Mod does not activate a plugin the profile already knew, so\nafter the old LOD Mod was turned off (a copied profile) the new Mod's\nLodwright LOD.esp stayed inactive and its archive never loaded.\n\nCloses #614\n\n* fix(lod): only the packed stub is placed, and an up-to-date run that puts it back says so\n\nReview findings: an up-to-date run that re-activated the stub reported no\nchange; the step acted on every plugin file of the Mod rather than the\nstub.",
          "timestamp": "2026-11-24T16:11:57+01:00",
          "tree_id": "25666e3bafa77095cda681f4056b78c119fb016e",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/ed8fd6adb45453d790eed461927b43c20581980f"
        },
        "date": 1795533253934,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.470313,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 6.782897,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 31.972120999999998,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 2.196605,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 9.002213,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "d626fc94169eafa28196ca837305ddf899647be5",
          "message": "fix(scene): picture a profile on its Staging tree, and without its far view on a tree staged without it (#618)\n\n* fix(scene): picture a profile on its Staging tree, and without its far view on a tree staged without it\n\nA profile variant laid one overlay per Mod, which failed on real\nprofiles (folders shared in another case, MO2 hidden files) and differed\nfrom the tree raul run plays. It now uses the profile's Staging tree;\nprofile-without-lod uses nvmod's stage_without into raul's own folder of\nthe Instance.\n\nCloses #612\n\n* chore(deps): point nvmod at a4bdd17 (stage_without, #280)\n\n* fix(scene): take the Instance lock while a profile is staged for pictures\n\nReview finding: staging changes the tree a running game reads; raul run\nholds the Instance lock for the game's lifetime.\n\n* test(scene): a named game folder lies under the profile's Staging tree, base files included\n\nThe tree raul run plays holds the Instance's base files; the old check\npassed on Linux only because the tree names files in lower case.",
          "timestamp": "2026-11-24T19:56:12+01:00",
          "tree_id": "f796f6b94cbdbd129038841f8c4362898f9bafc4",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/d626fc94169eafa28196ca837305ddf899647be5"
        },
        "date": 1795546838815,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.270911,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 5.305993,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 24.694263,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 1.7895269999999999,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 6.0991800000000005,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "27084d322aea6811d6dee6d06ea6e4b003496220",
          "message": "docs: short visual README; tour, install, usage and parts move to docs/ (#619)\n\n* docs: short visual README; tour, install, usage and parts move to docs/\n\n* docs: README in plainer words: TTW explained, unsigned download, install guide",
          "timestamp": "2026-11-24T20:21:53+01:00",
          "tree_id": "b30dcfabfed69dbce5fe963f5d6a4da0f82e7f44",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/27084d322aea6811d6dee6d06ea6e4b003496220"
        },
        "date": 1795548324527,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.6706480000000001,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 7.7745180000000005,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 31.04404,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 4.523064000000001,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 6.771757,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "3ab0e9d685fc1195ecdad4b3379d8f51c31a68c7",
          "message": "feat(addons): small lamp glow add-on for Street Lights TTW, made on the player's machine (#620)\n\nReviewed and red-teamed; tests in the PR.",
          "timestamp": "2026-11-24T22:37:48+01:00",
          "tree_id": "7e5c986c2065ac4b1b29bf74e4dba2f35c446ebb",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/3ab0e9d685fc1195ecdad4b3379d8f51c31a68c7"
        },
        "date": 1795556406609,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.407433,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 6.380564,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 30.743375999999998,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 2.126621,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 6.815887,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "29139614+renovate[bot]@users.noreply.github.com",
            "name": "renovate[bot]",
            "username": "renovate[bot]"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "169c66046641179d46d308a7d8d3bb2f1207e6e3",
          "message": "fix(deps): update rust crate zip to v9.7.0 (#621)\n\n* fix(deps): update rust crate zip to v9.7.0\n\n* fix(deps): move the GUI workspace lock to zip 9.7.0 too\n\nThe umbrella lock had zip 9.7.0 but crates/raul-gui/Cargo.lock still held 9.6.1, so the GUI build with --locked\nrefused to update it. Updated with cargo update -p zip --precise 9.7.0 through the package mirror; only zip moves.\n\n* fix(deps): accept zip 9.7.0 against nv-rs's 9.5.1 in the engine lock check\n\nThe accepted-drift line still named zip 9.6.1, so check-component-locks failed both ways after the bump.\nChecked with tools/check-component-locks: the GUI lock and manifest agree with nv-rs.\n\n---------\n\nCo-authored-by: renovate[bot] <29139614+renovate[bot]@users.noreply.github.com>\nCo-authored-by: J.W. Jonkers <info@jorisjonkers.dev>",
          "timestamp": "2026-11-25T08:23:48Z",
          "tree_id": "c67f8ebbfb9f86250663bff727669acdfbe36e38",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/169c66046641179d46d308a7d8d3bb2f1207e6e3"
        },
        "date": 1795595255655,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.650644,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 7.439995,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 29.779080999999998,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 4.274089,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 6.840536999999999,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "290081373+jorisjonkers-dev-agents[bot]@users.noreply.github.com",
            "name": "jorisjonkers-dev-agents[bot]",
            "username": "jorisjonkers-dev-agents[bot]"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "f1a1d9a4ff1beb432e508717db69d27ee6ae9241",
          "message": "chore(deps): bump nvmod to 0.18.0 (#622)\n\nCo-authored-by: jorisjonkers-dev-agents[bot] <290081373+jorisjonkers-dev-agents[bot]@users.noreply.github.com>",
          "timestamp": "2026-11-25T08:41:17Z",
          "tree_id": "eff0019d1ce385ce6cab44dde656693e4946cfbe",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/f1a1d9a4ff1beb432e508717db69d27ee6ae9241"
        },
        "date": 1795596384192,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 2.309776,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 10.821786,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 47.274912,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 5.244129999999999,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 9.757286,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "290081373+jorisjonkers-dev-agents[bot]@users.noreply.github.com",
            "name": "jorisjonkers-dev-agents[bot]",
            "username": "jorisjonkers-dev-agents[bot]"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "0ab49464c898439555c39dc02cf7f1646a04417c",
          "message": "chore(deps): bump nv-rs to 0.25.0 (#624)\n\nCo-authored-by: jorisjonkers-dev-agents[bot] <290081373+jorisjonkers-dev-agents[bot]@users.noreply.github.com>",
          "timestamp": "2026-11-25T11:43:11Z",
          "tree_id": "13d140a6de655734a7ac569e757d1e45f7c962db",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/0ab49464c898439555c39dc02cf7f1646a04417c"
        },
        "date": 1795607101201,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.8773730000000002,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 8.600192,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 35.877924,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 5.091718,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 7.247034,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "c7d72dd8bf5714e93352445ff61361041e1947c0",
          "message": "test(catalogue): feature catalogue with typed ids, test tags and three-system coverage reports (#625)\n\nFeature catalogue with typed ids, audited test tags and three-system coverage reports; review and tag audit in the pull request.",
          "timestamp": "2026-11-25T14:35:15+01:00",
          "tree_id": "2330058206ef16c624f801cd31430e483823a25b",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/c7d72dd8bf5714e93352445ff61361041e1947c0"
        },
        "date": 1795613916499,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.529199,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 7.095815999999999,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 29.114048,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 4.189182,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 6.55766,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "290081373+jorisjonkers-dev-agents[bot]@users.noreply.github.com",
            "name": "jorisjonkers-dev-agents[bot]",
            "username": "jorisjonkers-dev-agents[bot]"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "2031f4a76d65d7f9533792038fa5b04e9586b62f",
          "message": "feat(lod): bump lodwright-rs to 0.18.0 and ask for the far light points of lamps (#626)\n\nlodwright 0.18.0; raul asks for far-light points with object LOD (drawn only where light.far_lights is on).",
          "timestamp": "2026-11-25T17:16:14+01:00",
          "tree_id": "04091fa7d9fbaaad4695ae4dc00a0a0ece08b7ae",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/2031f4a76d65d7f9533792038fa5b04e9586b62f"
        },
        "date": 1795623518717,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.461974,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 6.429893,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 30.070185,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 2.142408,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 9.495872,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "e414daeadc6a4b1275745753e127ce7cd1d52593",
          "message": "ci(catalogue): pin tally 0.8.0 for plain words in the coverage picture (#627)\n\nPin tally 0.8.0.",
          "timestamp": "2026-11-25T17:21:29+01:00",
          "tree_id": "04091fa7d9fbaaad4695ae4dc00a0a0ece08b7ae",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/e414daeadc6a4b1275745753e127ce7cd1d52593"
        },
        "date": 1795623808624,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.887614,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 8.606756,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 36.745857,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 5.081275,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 7.608862,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "290081373+jorisjonkers-dev-agents[bot]@users.noreply.github.com",
            "name": "jorisjonkers-dev-agents[bot]",
            "username": "jorisjonkers-dev-agents[bot]"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "261a8da53dae073c743c135321bd585ca50023a1",
          "message": "chore(main): release 0.7.0 (#520)\n\nRelease pull request; merged on the owner's word.",
          "timestamp": "2026-11-25T17:29:03+01:00",
          "tree_id": "093a0e3db545dcfae19954417f0a66b3836ef072",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/261a8da53dae073c743c135321bd585ca50023a1"
        },
        "date": 1795624308988,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 2.30597,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 10.671771999999999,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 47.347146,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 5.2263079999999995,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 9.848788,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "290081373+jorisjonkers-dev-agents[bot]@users.noreply.github.com",
            "name": "jorisjonkers-dev-agents[bot]",
            "username": "jorisjonkers-dev-agents[bot]"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "41dce89f6047b7b6a5003706ea623b53ac3435e8",
          "message": "chore(deps): bump nv-rs to 0.26.0 (#628)\n\nCo-authored-by: jorisjonkers-dev-agents[bot] <290081373+jorisjonkers-dev-agents[bot]@users.noreply.github.com>",
          "timestamp": "2026-11-25T16:36:07Z",
          "tree_id": "f6563a2581c8d854e716f2bd1f6b9688784b622a",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/41dce89f6047b7b6a5003706ea623b53ac3435e8"
        },
        "date": 1795624713026,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.906262,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 8.684488,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 36.873508,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 4.95835,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 7.725968,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "290081373+jorisjonkers-dev-agents[bot]@users.noreply.github.com",
            "name": "jorisjonkers-dev-agents[bot]",
            "username": "jorisjonkers-dev-agents[bot]"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "f079f6a55b720266fca22bdd2a408d59e729b9c5",
          "message": "chore(deps): bump nvmod to 0.19.0 (#629)\n\nCo-authored-by: jorisjonkers-dev-agents[bot] <290081373+jorisjonkers-dev-agents[bot]@users.noreply.github.com>",
          "timestamp": "2026-11-25T16:55:41Z",
          "tree_id": "f57d4973c772dd1ecb8309b4b25fdcc6b9b9e39e",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/f079f6a55b720266fca22bdd2a408d59e729b9c5"
        },
        "date": 1795625956334,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.575035,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 7.3266,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 29.51425,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 4.063034,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 6.897049,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "290081373+jorisjonkers-dev-agents[bot]@users.noreply.github.com",
            "name": "jorisjonkers-dev-agents[bot]",
            "username": "jorisjonkers-dev-agents[bot]"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "42b5fce833222f9622e24caba238dff5391a1b1c",
          "message": "chore(deps): bump lodwright-rs to 0.19.0 (#631)\n\nCo-authored-by: jorisjonkers-dev-agents[bot] <290081373+jorisjonkers-dev-agents[bot]@users.noreply.github.com>",
          "timestamp": "2026-11-25T18:06:27Z",
          "tree_id": "d0580c4baf34c91686fe21989e3cf24baf86ccfa",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/42b5fce833222f9622e24caba238dff5391a1b1c"
        },
        "date": 1795630086298,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.620605,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 7.416324,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 30.048976000000003,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 4.136583999999999,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 7.213685,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "4e93b8916b3338e1e96b50bdc5e723a114b0eff7",
          "message": "feat(lod): ask lodwright for far models of objects no plugin marks visible from far (#630)\n\n* feat(lod): ask lodwright for far models of objects no plugin marks visible from far\n\nObjects that mods place without the visible-from-far flag but whose model ships\na far model (<model>_lod.nif) vanished from raul's far view while the far views\nthat come with mod lists draw them (Black Mountain: super mutant spikes from\nMojave Scenery Overhaul). raul now requests objects.far_model_without_flag\n(lodwright 0.18.0) whenever object LOD is built.\n\n* style(lod): format the far-model request test",
          "timestamp": "2026-11-25T18:13:09Z",
          "tree_id": "820fad1a28de0a037354780730b900c5df81aaed",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/4e93b8916b3338e1e96b50bdc5e723a114b0eff7"
        },
        "date": 1795630496298,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.625641,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 7.4050899999999995,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 29.733158,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 4.185762,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 6.9034379999999995,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "290081373+jorisjonkers-dev-agents[bot]@users.noreply.github.com",
            "name": "jorisjonkers-dev-agents[bot]",
            "username": "jorisjonkers-dev-agents[bot]"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "1a8948560feaae8e0abd2a94a8e392bfb1845d04",
          "message": "chore(main): release 0.8.0 (#632)\n\nRelease pull request; merged on the owner's word.",
          "timestamp": "2026-11-25T19:25:17+01:00",
          "tree_id": "59c20aabde83e2910c50c23ef3639b00f3fed4d5",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/1a8948560feaae8e0abd2a94a8e392bfb1845d04"
        },
        "date": 1795631258508,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 2.479194,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 10.35244,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 45.097542999999995,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 5.058142,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 9.021339,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "290081373+jorisjonkers-dev-agents[bot]@users.noreply.github.com",
            "name": "jorisjonkers-dev-agents[bot]",
            "username": "jorisjonkers-dev-agents[bot]"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "7bdcf64833b0d51c2d02620c60488c4b13d8f6e5",
          "message": "chore(deps): bump nv-rs to 0.27.0 (#633)\n\nCo-authored-by: jorisjonkers-dev-agents[bot] <290081373+jorisjonkers-dev-agents[bot]@users.noreply.github.com>",
          "timestamp": "2026-11-25T18:54:29Z",
          "tree_id": "917c93f5f7e9e9a5ae29e7c295a0010a0e85802d",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/7bdcf64833b0d51c2d02620c60488c4b13d8f6e5"
        },
        "date": 1795632979202,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.8931969999999998,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 8.61436,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 36.31496,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 4.9592,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 7.264342,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "1634aea6a021ed9f4b83b5b83099eb350bc45693",
          "message": "docs(design): the clickable demo as the design standard for the GUI (#636)\n\n* docs(design): the clickable demo as the GUI's design standard, with every flow's screenshots\n\n* docs(design): screenshots cropped to the window, title bar included\n\n* docs(design): blocks grow to the page's width (TTW steps, update check, storage bar)\n\n* packaging: list the design demo and its screenshots as the repository's own assets",
          "timestamp": "2026-11-26T08:17:11+01:00",
          "tree_id": "c5e3ec66f4d795f641673bd448509e161f1a1de0",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/1634aea6a021ed9f4b83b5b83099eb350bc45693"
        },
        "date": 1795677540819,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.899071,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 8.611245,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 35.83842,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 4.6772100000000005,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 7.167143,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "f2207a126b64fc4ea068bf8242b5a865f8b7af8e",
          "message": "docs(site): public site on GitHub Pages with demo, guided tour and wiki (#637)\n\n* docs(site): public site on GitHub Pages with demo, guided tour and wiki\n\n* fix(site): give the pages an inline icon so browsers do not ask for favicon.ico\n\n* fix(site): do not count the demo's missing favicon as a page error\n\n* fix(site): fit the demo to the tour stage, drop the duplicate label, pin the check dependency, keep bench untouched\n\n* fix(site): point the lockfile at the public npm registry",
          "timestamp": "2026-11-27T12:00:13+01:00",
          "tree_id": "d239de0bd52b13f450c9d58ffafc5970856d8852",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/f2207a126b64fc4ea068bf8242b5a865f8b7af8e"
        },
        "date": 1795777343333,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.902981,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 8.757457,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 37.311752,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 5.014619,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 7.735337,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "47f5b8bf8e9aad2f8d3dfcf7dffc0a5777d1db21",
          "message": "docs: move mod fixes out of the README (#639)",
          "timestamp": "2026-11-27T11:18:47Z",
          "tree_id": "a8dc57cac3f38e34354ce7147b2af0bb7a21156b",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/47f5b8bf8e9aad2f8d3dfcf7dffc0a5777d1db21"
        },
        "date": 1795778486522,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.660595,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 7.665955,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 30.621078,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 4.346791,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 7.007411,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "d5c04cae4a85a9a80f1d60139ab51758d453ffdd",
          "message": "docs(redesign): the redesign set (functions, spec, stories, scripts) and demo fixes (#640)\n\nAdds docs/redesign: the function list, spec, use cases, gap audit, tickets, workflows, demo bug decisions, user stories with Gherkin features, observed notes, walk pictures and the Playwright walks. The walks use the demo and design pictures under docs/design.\n\nAlso fixes demo bugs found while walking the stories (Quit, playtime units, TTW space check, hard-coded versions, wording, focus) and retakes the design pictures.",
          "timestamp": "2026-11-27T11:36:45Z",
          "tree_id": "a8caca0b975b43cf7acbf0d8437152ed439d47a2",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/d5c04cae4a85a9a80f1d60139ab51758d453ffdd"
        },
        "date": 1795779523959,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.8822649999999999,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 8.660916,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 36.268021999999995,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 5.08882,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 7.256361999999999,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "a27ca83791070f93035b11a657f5422f0ff2d1a1",
          "message": "ci: run the pipeline checks as parallel jobs behind Pipeline Complete (#673)\n\nPipeline Complete now only gates on the other jobs (alls-green). The Linux\nchecks are split into policy, lint and test jobs, Windows and macOS build\neach workspace in its own job, the GUI workflow runs lint and tests in\nparallel, and the feature catalogue is its own job. Inline scripts move to\nscripts/ci, the shared Rust setup to a composite action, and Rust caches\nare saved on main only. Documentation-only pull requests skip the Rust\nbuild and test jobs.",
          "timestamp": "2026-11-27T12:40:44+01:00",
          "tree_id": "2e53fa2c28807a1f9e3be531d05d509844408138",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/a27ca83791070f93035b11a657f5422f0ff2d1a1"
        },
        "date": 1795779747387,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.68779,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 7.636971,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 30.772622,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 4.198608,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 7.380357,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "7abe85df19dcec5acf892ed3ddd387af7f655ced",
          "message": "feat(site): download page, and the app's look and one navbar on every page (#675)\n\nAdds /download/ (latest release read from the GitHub API, build-time data as fallback), restyles the wiki, landing and tour\nlike the app (docs/design), shows the demo under the site navbar at /demo/ (file unchanged at /demo/app/) and adds a 404 page.\nsite/check.js checks the navbar of every page, the download page with the API answering and blocked, and the wiki shell.",
          "timestamp": "2026-11-27T12:58:17+01:00",
          "tree_id": "339dfbfe092c80aea04ce38d4ebf4492dce49e96",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/7abe85df19dcec5acf892ed3ddd387af7f655ced"
        },
        "date": 1795780929973,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 2.329698,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 10.561375,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 45.919644000000005,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 5.164109,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 9.149264,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "53b1d6db18249d501a2fce6257ad8a666f9b57c8",
          "message": "docs(adr): mod lists are TOML files of references; Beautiful ships as one flat list (#693)",
          "timestamp": "2026-11-27T13:11:34+01:00",
          "tree_id": "a1268b283e34cff03f84a3b8c3373b42f4df9e80",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/53b1d6db18249d501a2fce6257ad8a666f9b57c8"
        },
        "date": 1795781665094,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 2.265632,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 10.398136000000001,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 45.004717,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 4.774209,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 9.03522,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "ab1cd9f8b5a9676904dc6ba1f077571d6df7eaaf",
          "message": "feat(modlist): the raul-modlist/1 format, its parser and the Beautiful list (#694)",
          "timestamp": "2026-11-27T13:21:30+01:00",
          "tree_id": "327466f24c51bbb2b29a62ce5ecf84b280729e9e",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/ab1cd9f8b5a9676904dc6ba1f077571d6df7eaaf"
        },
        "date": 1795782202298,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.905618,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 8.782715999999999,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 36.729502,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 4.97288,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 7.5665000000000004,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "563e094d1fc4ffc6f2b2144ccac9b71db6bf6236",
          "message": "feat(site): benchmark pages per project, with comparisons and history (#674)\n\n* feat(site): benchmark pages per project with comparisons and history\n\nAdds /bench/ (an overview and one page per project) drawn from small JSON records, each bar set beside the tool it\nreplaces, with missing comparisons shown as not measured yet. The github-action-benchmark page moves to /bench/raw/\nand its history is read into the Toolbox page. The Bench workflow also publishes each run as a record.\n\n* docs(bench): link each missing comparison to its issue",
          "timestamp": "2026-11-27T12:38:20Z",
          "tree_id": "30ba7fdb87780f516681b20a7b56b6b807d1eafa",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/563e094d1fc4ffc6f2b2144ccac9b71db6bf6236"
        },
        "date": 1795783219701,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.083287,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 4.681557000000001,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 21.848488,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 1.517859,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 5.343762,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "be1d6fe55ab777bcb41f01dd47143e6af90a06ca",
          "message": "feat(nexus): API key storage, raul nexus key set|clear|status and a Nexus client (#695)\n\nThe key lives in the OS keyring (or, on request, a 0600 file); NEXUS_API_KEY overrides both.\nIt is read from standard input and handed to curl as a config on its standard input, so it\nis never on a command line, in settings.toml or in an error text. The client sits behind a\nNexusApi trait over a Transport seam: validate, mod info, file list, md5 lookup and download\nlink (a non-premium account gets a needs-premium-or-manual result).",
          "timestamp": "2026-11-27T13:43:50+01:00",
          "tree_id": "991d00c13892e1deda68436fed7755a155694aed",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/be1d6fe55ab777bcb41f01dd47143e6af90a06ca"
        },
        "date": 1795783664916,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 2.3070500000000003,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 10.490494,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 46.926325999999996,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 5.267322,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 9.32822,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "9fe4bd3b3c6877f9c412842ef6db45b835286f0f",
          "message": "fix(ci): the site publish job checks out site/ for its scripts (#698)",
          "timestamp": "2026-11-27T13:56:56+01:00",
          "tree_id": "8ef8a97edea4b08e45faf18fdfae84aa39733b2c",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/9fe4bd3b3c6877f9c412842ef6db45b835286f0f"
        },
        "date": 1795784310985,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.60884,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 7.468464999999999,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 29.242366999999998,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 4.18249,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 6.5295250000000005,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "1b3c5f1f417fede92ae53145301ed8c33b0cfaa3",
          "message": "chore(components): bump nvmod-rs to 4b4d8fa (#699)\n\nMoves the nvmod-rs Component to main after #295, which redacts the Nexus apikey forms and the nxm key query parameter from the run log.",
          "timestamp": "2026-11-27T14:00:27+01:00",
          "tree_id": "c0eaa81e6e6600852257da4531fae8246f2fe97a",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/1b3c5f1f417fede92ae53145301ed8c33b0cfaa3"
        },
        "date": 1795784545665,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.908386,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 8.890058,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 37.864454,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 5.1306210000000005,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 7.737527999999999,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "74438e5acfd6ab0728ba1396fca0a5a3111d0534",
          "message": "fix(ci): the site publish job also checks out the app's icon sources (#700)",
          "timestamp": "2026-11-27T14:11:36+01:00",
          "tree_id": "bf3905cdd9cf6559d71c13fd59400604c754b7bf",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/74438e5acfd6ab0728ba1396fca0a5a3111d0534"
        },
        "date": 1795785230211,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.5215649999999998,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 6.9497029999999995,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 27.960421999999998,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 4.021579,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 6.362311,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "a17ac615e01121df842da28e8f94dcdde52f1eb3",
          "message": "feat(modlist): install plan and raul modlist list, show and plan (#697)\n\n* feat(modlist): install plan and raul modlist list, show and plan\n\n* style: cargo fmt after merging main",
          "timestamp": "2026-11-27T14:27:58+01:00",
          "tree_id": "9aace69865be1fa2e7a796bf1a043fff904ec9b0",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/a17ac615e01121df842da28e8f94dcdde52f1eb3"
        },
        "date": 1795786216072,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.0491380000000001,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 4.609424,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 21.413709,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 1.474558,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 4.848122,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "3d42aeab235fda07e9c3abae3689b2dea9e98c0b",
          "message": "feat(site): benchmark dashboard with grouped bar charts, details and history (#706)\n\nEach benchmark group is now a grouped vertical bar figure: a y axis with\ngridlines, ticks and unit, value labels on the bars, a legend, the\nspeed-up over each group, dashed not-measured slots linked to their\nissue, and a Details panel with the method, machine, commit, the numbers\nas a table and the record to download. History is a line chart per case\nwith a dated axis, the daily median and a 30 days, 90 days or all range\nthat works without script. The overview has a summary strip and a card\nper project with a small chart and an Open button. Phones get a figure\ndrawn for their width.\n\nEvery stylesheet and script link of the site now carries a content hash\n(?v=...), and the bench styles live in their own assets/bench.css, so a\ncached older site.css can no longer leave the pages unstyled.\n\nsite/check.js checks every figure for axes, legend, labelled bars and a\nDetails button that opens, the tooltip on hover and focus, the history\nrange, reduced motion, versioned asset links and no sideways scroll at\n390px.",
          "timestamp": "2026-11-27T14:57:40+01:00",
          "tree_id": "17576a11a37022485fcab888c4613ffec96f81e7",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/3d42aeab235fda07e9c3abae3689b2dea9e98c0b"
        },
        "date": 1795788014581,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 2.4281900000000003,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 11.091788,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 46.914030000000004,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 6.4416459999999995,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 8.864925,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "2d74681f0acd42ddb3b4adb72f8b1d86a406ba47",
          "message": "feat(modlist): open download links and import hand-downloaded archives (#701)\n\n* feat(modlist): install plan and raul modlist list, show and plan\n\n* feat(modlist): open download links and import hand-downloaded archives (raul modlist fetch, watch)",
          "timestamp": "2026-11-27T15:05:23+01:00",
          "tree_id": "472f744a26c305fe16c6ce1207002f5591064d31",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/2d74681f0acd42ddb3b4adb72f8b1d86a406ba47"
        },
        "date": 1795788481218,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.4356119999999999,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 6.649246,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 34.876478000000006,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 2.184936,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 8.676072999999999,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "1d226ab787b8e52be7b49c6a766090780b485a2b",
          "message": "docs: stock vs Beautiful 3c comparisons in the README and site",
          "timestamp": "2026-11-27T15:15:13+01:00",
          "tree_id": "282937eb71a5be20e0371254c06c5eae4b8ea983",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/1d226ab787b8e52be7b49c6a766090780b485a2b"
        },
        "date": 1795789040856,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.052537,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 4.687824,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 21.397958000000003,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 1.5074450000000001,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 5.080055,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "6cf26128a434c797303382c287c416908168c5b4",
          "message": "feat(modlist): export a Mod list from an Instance Profile (#703)\n\n* feat(modlist): export a Mod list from an Instance Profile\n\n* wip: raul modlist export subcommand, docs and CLI tests (untested)",
          "timestamp": "2026-11-27T15:41:29+01:00",
          "tree_id": "6c87583bea288643e131a6ded972bc8435b5db51",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/6cf26128a434c797303382c287c416908168c5b4"
        },
        "date": 1795790612802,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.871671,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 8.618974,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 36.701525,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 5.0870359999999994,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 7.4289760000000005,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "cfacdda0d7fcd1fb89648fc446c75a66950491b1",
          "message": "feat(modlist): raul modlist install installs a list into a Profile in list order (#704)\n\n* wip(modlist): raul modlist install, the install steps and the nvmod bump\n\n* chore(deps): bump nvmod-rs to the downloads install placement\n\n* test(modlist): install integration tests, usage and help text\n\n* fix(deps): name the placement at every Mod install after the nvmod-rs bump\n\n* fix(modlist): name the placement in the watch install\n\n* fix(modlist): valid sha256 in the install test list, clippy, and the process guard allowance\n\n* style(modlist): rustfmt\n\n* style(modlist): module order",
          "timestamp": "2026-11-27T16:49:20+01:00",
          "tree_id": "ef71311ed94c42ae7216ff990b014b31e4f6cc6b",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/cfacdda0d7fcd1fb89648fc446c75a66950491b1"
        },
        "date": 1795794681193,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.544981,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 7.004966,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 28.136059000000003,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 3.9550460000000003,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 6.533796,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "7728d87967b0eb94a1f0ef5f1aa5f39bcefcd200",
          "message": "feat(gui): Nexus API key field on Settings (#702)\n\n* wip(gui): Nexus API key field on Settings (model, in-process job, page, fixtures; snapshots not yet generated)\n\n* fix(gui): keep the Nexus key row inside the window, accept the new snapshots\n\n* fix(gui): stack the Nexus key buttons only in a narrow window, regenerate the snapshots",
          "timestamp": "2026-11-27T17:03:13+01:00",
          "tree_id": "2e630de80df7903a4d9db9a713b8e63765f6f2bf",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/7728d87967b0eb94a1f0ef5f1aa5f39bcefcd200"
        },
        "date": 1795795555567,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 2.302661,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 10.641038,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 46.635595,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 5.292923,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 9.550184,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "ce61ad6f3a9b37b3b0e375747e6ba19e3b39a4bf",
          "message": "docs: call it the bundled Beautiful profile in the README (#707)\n\n* docs: call it the bundled Beautiful profile in the README\n\n* docs: drop the far-view pictures from the README",
          "timestamp": "2026-11-27T17:35:29+01:00",
          "tree_id": "3ee32d0fac6c95de9e787e7249072df05c4029a0",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/ce61ad6f3a9b37b3b0e375747e6ba19e3b39a4bf"
        },
        "date": 1795797492932,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.40469,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 6.289162,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 28.346469,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 2.099408,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 6.809756,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "6e1f26e8bfba50718e5ac88440941dde5b353182",
          "message": "fix(play): put the invalidation archive first in the staged Fallout.ini (#710)\n\nThe Fallout.ini a staged game starts from (raul run, and raul scene run) listed only the vanilla archives and did not turn on bInvalidateOlderFiles, so the vanilla texture archives beat the loose textures of the Mods. The archive list now starts with Fallout - Invalidation.bsa, older files are invalidated, the dummy archive is put in Data when the game folder has none, and the Profile's own archive list is kept. A Profile whose settings.ini switches AutomaticArchiveInvalidation off is left alone.",
          "timestamp": "2026-11-27T17:34:11Z",
          "tree_id": "197fa63cd0c0ecc11e056d38864a10dab44d8d2b",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/6e1f26e8bfba50718e5ac88440941dde5b353182"
        },
        "date": 1795801026274,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 2.3003519999999997,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 10.522634,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 46.437014,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 5.253498,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 9.470402,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "d3122fe40ae2c3799c10139fc8b3729f6a07f4bf",
          "message": "fix(site): stop the tour ticking steps from the demo that Reset just cleared (#712)",
          "timestamp": "2026-11-27T17:48:51Z",
          "tree_id": "60f16882d7eb3293783d62c60dfd0496a07a8cbc",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/d3122fe40ae2c3799c10139fc8b3729f6a07f4bf"
        },
        "date": 1795801872396,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.939032,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 9.355304,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 34.608841,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 3.842667,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 14.3245,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "c73e1c2f9fd9cf7e341ba12d8443c745887c01cf",
          "message": "ci: build and test only what a pull request changes, and its dependents (#713)\n\n* ci: build and test only what a pull request changes, and its dependents\n\n* ci: run the feature catalogue inside Pipeline Complete",
          "timestamp": "2026-11-27T18:18:14Z",
          "tree_id": "0b064bab62b226e801ae72763717abd4f6edb536",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/c73e1c2f9fd9cf7e341ba12d8443c745887c01cf"
        },
        "date": 1795803705633,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 2.341155,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 10.983101,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 48.481338,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 5.614295,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 10.133161,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "5e90d97df647309af9801a38f05a7df08789030e",
          "message": "feat(lod): far objects glow at night, and the Strip casino lights reach the far view (#709)\n\n* feat(lod): far objects glow at night, and the Strip casino lights reach the far view\n\nA new LOD setting, \"Lit windows and signs glow from far\" (objects.far_glow,\ntier 3), on by default: raul asks lodwright for far glow, so far blocks keep\nthe glow of lit windows, signs and lamps. Off leaves it out of the request,\nthe generator's own default.\n\nWith far glow on, the request also carries the far glow include rules\n(data/glow-include-rules.json): the light strips the Strip casinos show\ntowards the Mojave are activators of their own (architecture/strip/*wl*.nif),\ndrawn without lighting, which only far glow can turn into far shapes.\n\nNeeds the lodwright release with objects.far_glow and glow cards.\n\n* chore(deps): bump lodwright-rs to 0.20.0 (far glow at night)\n\n* fix: drop the reverted replace_lod_model field and refresh the lodwright 0.20.0 request snapshot\n\n* chore(deps): pin file and GUI lock follow lodwright-rs 0.20.0\n\n* test(gui): regenerate the LOD settings snapshots for the far glow setting",
          "timestamp": "2026-11-27T19:55:12+01:00",
          "tree_id": "8e15ba7af5965f1cd664fbedde61e884a49683c1",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/5e90d97df647309af9801a38f05a7df08789030e"
        },
        "date": 1795806038693,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 2.298212,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 10.476159,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 45.945237,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 5.14612,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 9.441462,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "290081373+jorisjonkers-dev-agents[bot]@users.noreply.github.com",
            "name": "jorisjonkers-dev-agents[bot]",
            "username": "jorisjonkers-dev-agents[bot]"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "26e62c07aa575b890b4614b38946782576887558",
          "message": "chore(deps): bump lodwright-rs to 0.21.0 (#717)\n\n* chore(deps): bump lodwright-rs to 0.21.0\n\n* test: refresh the lodwright request snapshot for 0.21.0\n\n---------\n\nCo-authored-by: jorisjonkers-dev-agents[bot] <290081373+jorisjonkers-dev-agents[bot]@users.noreply.github.com>\nCo-authored-by: J.W. Jonkers <info@jorisjonkers.dev>",
          "timestamp": "2026-11-27T21:54:09Z",
          "tree_id": "6f07772e7eb7a83660f22bb8a775a193a219702d",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/26e62c07aa575b890b4614b38946782576887558"
        },
        "date": 1795816559532,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.6100260000000002,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 7.355213999999999,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 29.451911,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 4.1818230000000005,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 6.78368,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "290081373+jorisjonkers-dev-agents[bot]@users.noreply.github.com",
            "name": "jorisjonkers-dev-agents[bot]",
            "username": "jorisjonkers-dev-agents[bot]"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "5298b452398a190a3d94898d8f4fd674c2b9e70b",
          "message": "chore(deps): bump nvmod to 0.20.0 (#718)\n\nCo-authored-by: jorisjonkers-dev-agents[bot] <290081373+jorisjonkers-dev-agents[bot]@users.noreply.github.com>",
          "timestamp": "2026-11-28T03:02:33Z",
          "tree_id": "0503249928194796aaa4c35ba4d0d906d39e71ac",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/5298b452398a190a3d94898d8f4fd674c2b9e70b"
        },
        "date": 1795835072013,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.096327,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 4.652634999999999,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 22.066224,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 1.517157,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 5.693502,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "7b23ba93f6dcd25fa687b33a69443cf1710b068e",
          "message": "feat(ui-model): minutes-left estimate, job keys and status line of the redesign (#733)\n\n* feat(ui-model): minutes-left estimate, job keys and status line of the redesign (CORE-03)\n\n* fix(ui-model): minutes-left wording as the demo says it; clippy",
          "timestamp": "2026-11-28T15:39:42+01:00",
          "tree_id": "8cc63ba1782ca8382887015e312b879df8b14993",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/7b23ba93f6dcd25fa687b33a69443cf1710b068e"
        },
        "date": 1795877162066,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.8898599999999999,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 8.617055,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 36.034894,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 5.083837,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 7.181428,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "3159d7248ccbb6262c994da36adcc96ff492a4b6",
          "message": "feat(gui): widget kit of the redesign (card, section, row, buttons, tag, badge, progress) (#737)\n\n* feat(gui): widget kit of the redesign (card, section header, row, buttons, tag, badge, progress)\n\n* fix(gui): widget kit compiles on egui 0.37 and passes clippy\n\n* fix(gui): button labels draw in on_accent, not the theme's text colour\n\nThe label galley was laid out with a fixed colour, so the fallback colour\npassed to the painter never applied and primary and danger buttons showed\nwhite text.",
          "timestamp": "2026-11-28T15:48:21+01:00",
          "tree_id": "1441a18af2a2b70f6c8252fa71396a1906d8c53d",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/3159d7248ccbb6262c994da36adcc96ff492a4b6"
        },
        "date": 1795877421204,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.888915,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 8.57304,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 36.223580999999996,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 4.969445,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 7.364975,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "4d1997c04fc2eee112082dcacc5bcd8eaadc27a9",
          "message": "feat(core): fill the setup facts from the typed doctor report, sort proposal, LOD staleness and engine record (CORE-02) (#738)",
          "timestamp": "2026-11-28T15:57:17+01:00",
          "tree_id": "e59f32e2f1f468a782610b11b8fe82f26d730bee",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/4d1997c04fc2eee112082dcacc5bcd8eaadc27a9"
        },
        "date": 1795877973505,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 2.309952,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 10.544991,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 46.938569,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 5.4187330000000005,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 9.603097,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "a42c3c1004f2f983401e70bd801459dbef2ba67c",
          "message": "feat(gui): profile rules for the menu, new, duplicate, rename and delete (GUI-16) (#739)\n\nPure model for the profile menu and its dialogs, following the demo's\nhandlers. Deleting a profile moves to the neighbouring profile, as the\nowner decided on 2026-11-28. Names are checked with the shared dialog\nvalidation, ignoring case.",
          "timestamp": "2026-11-28T15:12:29Z",
          "tree_id": "a175bcc91268a2e16a51c16429ecaaa1ba5cba58",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/a42c3c1004f2f983401e70bd801459dbef2ba67c"
        },
        "date": 1795878884359,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.909731,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 8.790281,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 36.979478,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 5.108416,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 7.719576,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "01095aede41b825a9c4746ceb97ed84cdc0e1db3",
          "message": "fix(ttw): the space check uses the installer's figure, 25 GB until one is read (#736)\n\n* fix(ttw): the space check uses the installer's figure, 25 GB until one is read\n\nReplaces the hard-coded 40 GiB (owner decision 2026-11-28). The package\ncarries needed_bytes and the GUI shows it, with a 25 GB default; reading the\nmanifest from inside the .mpi archive is not done yet.\n\n* style(ttw): rustfmt\n\n* fix(gui): show TTW space in decimal gigabytes, so the 25 GB default reads as 25 GB\n\n* test(gui): TTW output snapshots show the installer's space figure\n\n* test(gui): refresh snapshots for the redesigned page",
          "timestamp": "2026-11-28T15:59:27Z",
          "tree_id": "105e7741f8c6c470725b6c25adf962e9c2eea1a0",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/01095aede41b825a9c4746ceb97ed84cdc0e1db3"
        },
        "date": 1795881682912,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.887936,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 8.670561000000001,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 36.130961000000006,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 5.06411,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 7.012746,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "774793a626d322436a3b40034300a7627aa5236e",
          "message": "feat(gui): LOD page and LOD settings bodies in the redesign (#745)\n\n* feat(gui): LOD page and LOD settings bodies as status card, section cards and ghost buttons\n\n* test(gui): refresh snapshots for the redesigned page",
          "timestamp": "2026-11-28T16:12:17Z",
          "tree_id": "43df60572c440687e5f13684e6807857b59ae7b1",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/774793a626d322436a3b40034300a7627aa5236e"
        },
        "date": 1795882484867,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 2.334535,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 10.593797,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 46.694765,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 5.4539990000000005,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 9.246645,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "bce7ee539bf770e647fa81bf38bfcacd9e5e714b",
          "message": "feat(ttw): read the space the package needs from the manifest inside the .mpi (#744)\n\n* fix(ttw): the space check uses the installer's figure, 25 GB until one is read\n\nReplaces the hard-coded 40 GiB (owner decision 2026-11-28). The package\ncarries needed_bytes and the GUI shows it, with a 25 GB default; reading the\nmanifest from inside the .mpi archive is not done yet.\n\n* style(ttw): rustfmt\n\n* fix(gui): show TTW space in decimal gigabytes, so the 25 GB default reads as 25 GB\n\n* test(gui): TTW output snapshots show the installer's space figure\n\n* feat(ttw): read the space the package needs from the manifest inside the .mpi\n\ninspect() now opens the .mpi archive and reads only its _package/index.json entry, so needed_bytes holds the largest FreeSize (in MiB, as bytes) instead of None. A file that cannot be read keeps None.",
          "timestamp": "2026-11-28T16:36:33Z",
          "tree_id": "f2fdd3d88834ff6db171c9ac19a122fa9060f155",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/bce7ee539bf770e647fa81bf38bfcacd9e5e714b"
        },
        "date": 1795883934065,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 2.2430309999999998,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 10.293576999999999,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 45.491509,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 5.019024000000001,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 8.851029,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "fd6403016c82307182f35fa9bfd9164545cb4508",
          "message": "feat(gui): draw the Mods page body in the redesign (#741)\n\n* feat(gui): draw the Mods page body in the redesign\n\nThe Mods page body now follows the clickable demo: a rounded search field with a\nmagnifier, an All / On / Off filter with counts, and the list as one card with a\nsection header (accent bar, title, count, fold chevron). Each Mod is a row with\nits place, the checkbox, its name, a tag (Generated, Made by raul, Separator,\nFolder missing, Managed by the game) and a chevron. A click on a row folds its\ndetails open below it, inside the same row: status, priority, Disable or Enable,\nMove up and down, Remove, and the generated-LOD treatment with its out-of-date\ntag. The details no longer sit in a second pane.\n\nTwo small widgets join the kit, each with a unit test: row_frame (a foldable\nrow with a body) and segmented (the filter control). Tags now announce their\ntext to assistive technology. The filter words are On and Off, as in the demo.\n\nBehaviour, commands, events and the model are unchanged. Checked with\ncargo test (the Mods end-to-end test, the new widget tests, the window-fit\ntest), cargo clippy -D warnings and cargo fmt --check, and a rendered picture\nset beside the demo's 32-mods-list.png.\n\n* fix(gui): keep the open Mod row inside the narrow window\n\nThe generated-LOD detail put its Delete button inside a wrapping row as a disabled-able scope, which does not wrap with its neighbours, so the open row grew 4 px past a 402 px window and widened every row after it. Delete now sits on its own line, the open row's body is also capped to the room the row has, and the generated note wraps in a wrapping row. The window-fit test passes for every Mods fixture.\n\n* test(gui): refresh snapshots for the redesigned page",
          "timestamp": "2026-11-28T16:47:53Z",
          "tree_id": "dcf3566dc59a623a859e4e4efb9be040371b0946",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/fd6403016c82307182f35fa9bfd9164545cb4508"
        },
        "date": 1795884621025,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 2.29007,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 10.479752999999999,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 46.109637,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 5.157706,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 9.129132,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "31b7a07ccdccbedf4e1762bf81977e33717cbfd3",
          "message": "feat(gui): Settings page body as foldable section cards with Appearance switches (GUI-22) (#743)\n\n* feat(gui): Settings page body as foldable section cards with Appearance switches (GUI-22)\n\nThe Settings page is drawn with the widget kit: one card per section with a\nfoldable header (open at the start), rows for the game folders, storage, the\nNexus Mods key, setup and about, and a new Appearance section with High\ncontrast, Larger text and Reduce motion switches that change the display live.\nA switch widget joins the kit. Behaviour, events and model are unchanged.\n\n* test(gui): refresh snapshots for the redesigned page",
          "timestamp": "2026-11-28T17:20:16Z",
          "tree_id": "606b6deab1735165537fcfd33eba9dce38c8aaf9",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/31b7a07ccdccbedf4e1762bf81977e33717cbfd3"
        },
        "date": 1795886533506,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.891152,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 8.612615,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 36.362499,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 4.948081,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 7.022871,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "18d921a178ab3b5673f8276f8e63d40b8b639cae",
          "message": "feat(gui): untested-setup banner, profile and playtime facts and a Mods row on Home (#746)\n\n* feat(gui): colour tokens of the redesign spec, with a high contrast theme\n\nTokens follow docs/redesign/SPEC.md section 2: new raise2, sunk and choice\ntokens, the default values updated, and HIGH_CONTRAST added. Inputs use the\nsunk fill. The contrast tests run over both themes. Part of #641.\n\n* style(gui): rustfmt the theme tests\n\n* test(gui): page snapshots in the redesign colours\n\nRendered by the Linux CI run of this branch (lavapipe), from its\nsnapshot-differences artifact.\n\n* feat(gui): display options (high contrast, larger text, reduce motion) and motion timings\n\ntheme::Display picks the tokens, the base text size (14 or 15.5 px) and the\nmotion timings of docs/redesign/SPEC.md section 6; reduce motion keeps\nspinners pulsing and parks the indeterminate bar at 35 %. apply() takes a\nDisplay, adds the 1 px line border in high contrast, and stores the display\nso pages read the base size from it. Part of #641.\n\n* style(gui): rustfmt the display options\n\n* feat(gui): widget kit of the redesign (card, section header, row, buttons, tag, badge, progress)\n\n* fix(gui): widget kit compiles on egui 0.37 and passes clippy\n\n* fix(gui): button labels draw in on_accent, not the theme's text colour\n\nThe label galley was laid out with a fixed colour, so the fallback colour\npassed to the painter never applied and primary and danger buttons showed\nwhite text.\n\n* feat(gui): app shell frame with top bar, sidebar, status line and floating action bar\n\nThe top bar is a raised rounded bar with brand, chips, search pill and Play.\nThe sidebar has 42 high rounded items with icons, group labels and badge\nwidgets. The status line has a state dot. Page tools move from the header\ninto a floating action bar at the bottom right; content keeps 84 px bottom\npadding and uses the real window size.\n\n* feat(gui): home page as a status card and a setup card in one column\n\n* feat(gui): widget kit of the redesign (card, section header, row, buttons, tag, badge, progress)\n\n* fix(gui): widget kit compiles on egui 0.37 and passes clippy\n\n* fix(gui): button labels draw in on_accent, not the theme's text colour\n\nThe label galley was laid out with a fixed colour, so the fallback colour\npassed to the painter never applied and primary and danger buttons showed\nwhite text.\n\n* test(gui): refresh snapshots for the redesigned page\n\n* feat(gui): untested-setup banner, profile and playtime facts and a Mods row on Home\n\n* test(gui): refresh snapshots for the redesigned page",
          "timestamp": "2026-11-28T17:22:48Z",
          "tree_id": "c6664190fbe1e499c84de1a2aa79021d4b969b7f",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/18d921a178ab3b5673f8276f8e63d40b8b639cae"
        },
        "date": 1795886686025,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.05639,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 4.614891,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 21.158043000000003,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 1.492402,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 5.023770000000001,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "9cfcd3fab3e43ade61c24e1bad52fb22c3afb01f",
          "message": "feat(gui): a Mods groups model with sections, filters, search and drag and drop rules (#749)",
          "timestamp": "2026-11-28T17:38:00Z",
          "tree_id": "13a41767991333e6d92e62c5d23a5be94f144e34",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/9cfcd3fab3e43ade61c24e1bad52fb22c3afb01f"
        },
        "date": 1795887602021,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.70391,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 7.860473999999999,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 31.369646,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 4.231431,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 7.74543,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "123391a670349b652e4d56588e1b153963a46599",
          "message": "feat(gui): Load order locked sections, out of order tags, search and filter (#751)\n\n* feat(gui): Load order shows the game's and TTW's plugins as locked sections, flags plugins out of order or missing a master, and gains search and a filter\n\nThe Base game and Tale of Two Wastelands plugins fold into sections that say how many are always on. Each plugin of the mods gets an Out of order tag when it loads before a master it needs, and a line naming a master that is off or missing. A search field and an All / Out of order filter narrow the list.\n\n* test(gui): refresh snapshots for the redesigned page",
          "timestamp": "2026-11-28T18:05:24Z",
          "tree_id": "8986703a3a98f781dfb5ad151175d74c3a3a44a5",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/123391a670349b652e4d56588e1b153963a46599"
        },
        "date": 1795889255424,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 2.257429,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 10.378282,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 45.436734,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 5.0603560000000005,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 8.815191,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "4e21c7c9f2b7d3cb78d7e7dab0a86240fb50d6fa",
          "message": "feat(gui): keep the Appearance switches, profiles, stability, playtime and section folds between runs (#753)\n\nThe window now reads one versioned state.json from the configuration folder at start and saves it after any frame that changed it. A missing, damaged or newer file gives the defaults and is set aside, and a write goes through a temporary file so a failed one leaves the old file whole. Shared data and per-profile stability are kept apart.",
          "timestamp": "2026-11-28T18:08:25Z",
          "tree_id": "b56c7d89669f0bf98155ed6aaeab076e894068df",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/4e21c7c9f2b7d3cb78d7e7dab0a86240fb50d6fa"
        },
        "date": 1795889434235,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.071448,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 4.634801,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 21.524943,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 1.505439,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 5.527947,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "f8549812ffb11fcda4212a6c218e5a39e4dbb999",
          "message": "feat(gui): profile chip and menu, sidebar badges and a shared page header (#748)\n\n* feat(gui): profile chip and menu, sidebar badges and a shared page header\n\nThe top bar gets an Engine tab (the version in monospace once it is known) and a Profile chip that opens the profile\nmenu from the profile model: the profiles with the active one checked and a not tested note, then New, Duplicate,\nRename and Delete. Switching calls Profiles::switch and shows its text in the status line. The four actions are\ndisabled until their dialogs are drawn. Profiles live in memory for the session.\n\nThe sidebar badges show only what the app has read: the plugins the load order check reports out of order, and an\nupdate dot on System once the update check found a newer release.\n\nHome, Mods, Load order, LOD, Settings, About and the flows draw one shared page header: icon tile, title, sub line,\na Not tested yet pill on the mod setup pages once a mod is on, and the profile chip.\n\nThe no_screen_says_profile test is removed: the redesign replaces that rule (GUI-16).\n\n* test(gui): refresh snapshots for the redesigned page",
          "timestamp": "2026-11-28T18:50:53Z",
          "tree_id": "0d86ad0cc4727b2895d4698e72c6cbe1ea76c373",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/f8549812ffb11fcda4212a6c218e5a39e4dbb999"
        },
        "date": 1795891963965,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.646588,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 7.726806,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 30.683221,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 4.371054,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 7.562296,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "2a73e698e705cb950483aa742e46cba2b7d6cd11",
          "message": "feat(gui): draw the TTW flow and the setup wizard in the redesign (#750)\n\n* feat(gui): draw the TTW flow and the setup wizard in the redesign\n\nBoth flows get the numbered step bar (new stepper module), their steps in cards, source rows with a status tag, and Back, Next and Skip in the floating action bar. Models, events and behaviour are unchanged.\n\n* test(gui): refresh snapshots for the redesigned page",
          "timestamp": "2026-11-28T19:02:22Z",
          "tree_id": "a189dcb4c1634595e57458fed5ca4d1ae6172584",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/2a73e698e705cb950483aa742e46cba2b7d6cd11"
        },
        "date": 1795892670640,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.0778789999999998,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 4.644592,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 21.707998999999997,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 1.4932109999999998,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 5.244730000000001,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "db308a2445b6c1beacc18152196dbe8382763025",
          "message": "feat(gui): Far view quality presets and fine-tune texture size (#756)\n\n* feat(gui): Far view quality presets and the fine-tune texture size\n\nThe LOD page gets the Quality card with the Performance, Balanced and High presets, chips under the status\n(built when, size, quality), a folded Details section, and Fine-tune and Build or Rebuild LOD as floating actions.\nThe page says the quality changed when the LOD settings changed since the last build. The LOD settings page opens\nwith a Fine-tune section holding the texture size, and has Restore defaults and Done as its actions.\n\nlodwright has no presets, so the presets are a table in raul-ui-model that sets the texture size of every terrain\nlevel. Distance, tree density, far desert plants and the size and time estimates are not in lodwright yet and are\nnot shown.\n\n* test(gui): refresh snapshots for the redesigned page\n\n* test(gui): refresh snapshots for the redesigned page",
          "timestamp": "2026-11-28T19:07:08Z",
          "tree_id": "09e7b495c8739efbc6d989c5e58d0c983dafbd45",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/db308a2445b6c1beacc18152196dbe8382763025"
        },
        "date": 1795892949513,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.641622,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 7.610282000000001,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 30.951317999999997,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 4.247562,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 7.616595,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "77658f802414e2c6879d92b9dbc9700d6bf94ce8",
          "message": "feat(gui): toasts and name and confirm dialogs, wired to the profile menu (#754)\n\n* feat(gui): profile chip and menu, sidebar badges and a shared page header\n\nThe top bar gets an Engine tab (the version in monospace once it is known) and a Profile chip that opens the profile\nmenu from the profile model: the profiles with the active one checked and a not tested note, then New, Duplicate,\nRename and Delete. Switching calls Profiles::switch and shows its text in the status line. The four actions are\ndisabled until their dialogs are drawn. Profiles live in memory for the session.\n\nThe sidebar badges show only what the app has read: the plugins the load order check reports out of order, and an\nupdate dot on System once the update check found a newer release.\n\nHome, Mods, Load order, LOD, Settings, About and the flows draw one shared page header: icon tile, title, sub line,\na Not tested yet pill on the mod setup pages once a mod is on, and the profile chip.\n\nThe no_screen_says_profile test is removed: the redesign replaces that rule (GUI-16).\n\n* feat(gui): toasts and name and confirm dialogs, wired to the profile menu\n\nThe shell draws up to two toasts at the bottom centre, with a dismiss button and an Undo button when a change can be undone. They are timed by the frame clock and ask for a repaint at the next deadline only, and they wait while a dialog is open. The profile switch and Home's Not now show as toasts instead of status text.\n\nDialogs take the redesign's look. A name dialog checks the name live, shows the duplicate error and keeps its action disabled until the name is acceptable; Esc closes it and Enter takes the action. The profile menu's New, Duplicate, Rename and Delete open these dialogs and change the profiles, each with its toast.\n\n* test(gui): refresh snapshots for the redesigned page",
          "timestamp": "2026-11-28T19:13:33Z",
          "tree_id": "be95c4f5f7dc2e5058961106fcd527642cf74574",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/77658f802414e2c6879d92b9dbc9700d6bf94ce8"
        },
        "date": 1795893343290,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 2.2834470000000002,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 10.424967,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 45.740694999999995,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 5.139132,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 8.836626,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "4bd0079c1b485e5334069e9e236e399b4012daf4",
          "message": "feat(gui): Test your setup tab with the stability test states and the log (#757)\n\n* feat(gui): Test your setup tab on the Mods page, with the stability test states and the log\n\nThe Mods page gets a tab strip (Mod list, Test your setup). The new tab shows the stability test card (never run,\nrunning with place N of M and progress, passed, crashed with a Show in log link), the benchmark and location\npictures cards, and the log with its preview, filter and search. The state and its rules are pure and unit tested in\nraul-ui-model. A pass is recorded through Stability::record_pass for the current setup signature.\n\nNo command runs a stability test, a benchmark or a picture set with live progress yet, so every Run button is\ndisabled and nothing is faked.\n\n* test(gui): refresh snapshots for the redesigned page\n\n* test(gui): the Mods page test window fits the open generated-LOD row below the new tab strip",
          "timestamp": "2026-11-28T19:31:00Z",
          "tree_id": "87e731a87f080073407525849d23fde7ff4f6451",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/4bd0079c1b485e5334069e9e236e399b4012daf4"
        },
        "date": 1795894383177,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.893888,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 9.170777999999999,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 36.625234999999996,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 5.091629999999999,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 7.910379000000001,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "5cd9c14ed2fcd88663751c9f764aa1ae1bad9256",
          "message": "feat(settings): per-profile game display settings (resolution, V-sync, frame rate) (#760)\n\n* feat(settings): per-profile game display settings (resolution, V-sync, frame rate)\n\nAdds a typed display model in raul-core that reads and writes the window size, V-sync and the engine's frame rate cap in a Profile's Fallout.ini and FalloutPrefs.ini, keeping every other line and comment. raul display show|set and an in-process job expose it, and Settings gets a Game settings card with a resolution dropdown, a V-sync switch and a 30, 60 or Unlimited frame rate control that save when changed.\n\nThe history journal only backs up a Profile's mod and plugin files, so a display change does not record a version.\n\n* feat(settings): show a toast when a game setting is saved",
          "timestamp": "2026-11-28T19:48:44Z",
          "tree_id": "f0ddafdb7af10c580acdd357c90fd92214a7c4e3",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/5cd9c14ed2fcd88663751c9f764aa1ae1bad9256"
        },
        "date": 1795895444423,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.883277,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 8.598116,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 36.040215,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 4.951088,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 7.273065000000001,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "381e408daf26284a4a13feee03d4e30e5f8a7649",
          "message": "feat(gui): the command palette and the Shortcuts overlay (#761)\n\n* feat(gui): the command palette and the Shortcuts overlay\n\n* feat(gui): the palette's profile rows and format fixes\n\n* test(gui): refresh snapshots for the redesigned page",
          "timestamp": "2026-11-28T20:00:59Z",
          "tree_id": "d14ee1083a165bd6e04eb4756951d8baf8f9c329",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/381e408daf26284a4a13feee03d4e30e5f8a7649"
        },
        "date": 1795896186451,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.061288,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 4.602319,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 21.50531,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 1.492847,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 4.889674,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "cf03786b4e2b0966c46e978aa29e6732149a9cee",
          "message": "feat(gui): run the stability test from the Test your setup tab (#759)\n\n* feat(gui): Test your setup tab on the Mods page, with the stability test states and the log\n\nThe Mods page gets a tab strip (Mod list, Test your setup). The new tab shows the stability test card (never run,\nrunning with place N of M and progress, passed, crashed with a Show in log link), the benchmark and location\npictures cards, and the log with its preview, filter and search. The state and its rules are pure and unit tested in\nraul-ui-model. A pass is recorded through Stability::record_pass for the current setup signature.\n\nNo command runs a stability test, a benchmark or a picture set with live progress yet, so every Run button is\ndisabled and nothing is faked.\n\n* feat(gui): run the stability test from the Test your setup tab\n\nRun starts the Mojave sweep (80 places) and, with Tale of Two Wastelands, the Capital Wasteland sweep (42 places) as an in-process job. The card follows the place the sweep is at, Cancel ends the game start, a stop shows the place and the engine's last lines in the log, and a pass is recorded as known stable by Home, which owns the record. `raul scene sweep --places sweep-mojave|sweep-capital` runs the same lists from the command line.\n\n* test(gui): refresh snapshots for the redesigned page\n\n* fix(gui): the action list counts both the display and the stability actions\n\n* test(gui): refresh snapshots for the redesigned page\n\n* test(cli): cover the sweep place lists, the report reading and the stop",
          "timestamp": "2026-11-28T20:35:31Z",
          "tree_id": "7c7ec9f8d88a99fc3c0d81b721a1e51a5c0b732a",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/cf03786b4e2b0966c46e978aa29e6732149a9cee"
        },
        "date": 1795898275454,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.4687439999999998,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 6.336244000000001,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 29.312466999999998,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 2.1185129999999996,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 8.186914999999999,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "44c46dc6a37242a568dc1762496a030a8c08ae30",
          "message": "feat(gui): Doctor page (#755)\n\n* feat(gui): Doctor page with not run, running and results states\n\n* feat(gui): keep profile out of the Doctor's texts and satisfy lints\n\n* test(gui): refresh snapshots for the redesigned page\n\n* test(gui): refresh snapshots for the redesigned page\n\n* fix(gui): Doctor fixtures read \"just now\", so their pictures do not depend on how long the test run takes\n\n* test(gui): refresh snapshots for the redesigned page\n\n* test(gui): refresh snapshots for the redesigned page",
          "timestamp": "2026-11-28T21:51:37Z",
          "tree_id": "a25dc997c1f8f31e8a37c4cc46d10952eca165fa",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/44c46dc6a37242a568dc1762496a030a8c08ae30"
        },
        "date": 1795902804550,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.518754,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 6.955074000000001,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 28.210412,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 3.888121,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 6.449891,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "4d2cca0eba61751ce65bcc18259b72c23d804971",
          "message": "feat(gui): fold chevrons and Find on Settings, update banner and action bar on System (#758)\n\n* feat(gui): fold chevrons and Find on Settings, update banner and action bar on System\n\nSettings section headers show a fold chevron, and the Fallout: New Vegas and Fallout 3 rows get a Find button that runs the same game detection as the setup wizard and saves what it finds. The System page names the versions in the update banner (current to new) with an Update button, shows them on the Toolbox row, and the floating action bar offers Check again beside Update.\n\n* test(gui): refresh snapshots for the redesigned page\n\n* test(gui): the Settings key test waits up to ten seconds for the job's answer, as slow runners need\n\n* test(gui): refresh snapshots for the redesigned page",
          "timestamp": "2026-11-28T22:04:49Z",
          "tree_id": "f453d6f0265f79f03a80e8d289a6153f3797eb4a",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/4d2cca0eba61751ce65bcc18259b72c23d804971"
        },
        "date": 1795903633373,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 2.420879,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 11.258166,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 47.960133,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 6.649026,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 8.787671,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "9c33820461e6c7a29a05f13339d4c1a42acc2934",
          "message": "feat(gui): first-run setup wizard with the demo's eight steps (#762)\n\n* feat(gui): first-run setup wizard with the demo's eight steps\n\nThe wizard now runs Welcome, Game, Storage, Engine, TTW, Profile, LOD and Done in place of the five steps it had.\nGame finds the game on its own and tells found, not found and wrong folder apart. Storage reads the free space and\nwarns when it is low. Engine sets up the Instance on the built-in engine. TTW can be added or skipped for now, and\na skip can be undone. Profile names the first profile with the same rules as the name dialog and the shell keeps the\nname. LOD builds the far view with the LOD page's job, with progress and Stop, or leaves it for later.\n\nThe step, the TTW and LOD choices and the profile name are kept in the state file, so the wizard resumes at the step\nit was left on; Run setup again in Settings starts over. The Quick check step is gone, since the demo has none.\nThe Linux snapshots of the old setup states are removed and are renewed by the next Linux snapshot run.\n\n* test(gui): refresh snapshots for the redesigned page",
          "timestamp": "2026-11-28T22:22:16Z",
          "tree_id": "6ccc24f5ba850c926500cd3b9c723539e5af02a8",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/9c33820461e6c7a29a05f13339d4c1a42acc2934"
        },
        "date": 1795904667031,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.073278,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 4.641781,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 21.443821,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 1.496593,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 4.997457000000001,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "63e9fcd5e10e6b2e9c85c397536c113f1dc6e102",
          "message": "feat(gui): exact stability progress, LOD minutes left, plan estimate and tree density (#763)\n\n* feat(gui): exact stability progress, LOD minutes left, plan estimate and tree density\n\nBump nv-rs (sweep observer) and lodwright-rs (tree density, minutes left, plan estimate).\n\n- The stability sweep reads the place the engine is loading from the sweep observer instead of guessing it from the\n  report file, and stops between places through the observer.\n- A LOD build shows which of five steps it is in and the minutes lodwright says are left; raul-events progress lines\n  carry an optional minutes_left.\n- `raul lod estimate` and the LOD page show the size and time of the terrain plan.\n- Tree density is a LOD setting (trees.density) and a Sparse/Normal/Dense row on the fine-tune page. The view\n  distance and far desert plants of lodwright are placeholders and are not offered.\n- Run stability test works from the Home banner and the command palette.\n\n* test(gui): refresh snapshots for the redesigned page",
          "timestamp": "2026-11-28T22:40:51Z",
          "tree_id": "cf36140eadc4be8c8e468021bf12a3f7a6aee472",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/63e9fcd5e10e6b2e9c85c397536c113f1dc6e102"
        },
        "date": 1795905772072,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.120025,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 4.758885,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 23.714153000000003,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 1.6937110000000002,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 6.577673,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "b8901af897edf890d1887e8535405741966bf68e",
          "message": "feat(gui): first-run wizard fills the window without the sidebar (#764)\n\n* feat(gui): first-run wizard fills the window without the sidebar\n\nThe shell hides the sidebar while setup is shown and centres the wizard\ncolumn at 900 px, as in the design demo. Removes 17 snapshots no fixture\nproduces and adds snapshot cases for the profile menu, the command palette\nand the Shortcuts overlay.\n\n* test(gui): refresh snapshots for the redesigned page\n\n* test(gui): leave the full-window wizard before reaching pages from the sidebar\n\n* style(gui): format the wizard gutter",
          "timestamp": "2026-11-28T23:14:15Z",
          "tree_id": "0cbae89055320bd0f5b96b6987f877e2bde30b75",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/b8901af897edf890d1887e8535405741966bf68e"
        },
        "date": 1795907781280,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.88911,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 8.666359,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 36.808788,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 5.179525,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 7.560398999999999,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "501f4c2cd6e75426442cdde07e9629d45ad10937",
          "message": "feat(gui): TTW flow follows the design demo steps (#765)\n\n* feat(gui): TTW flow follows the design demo: Fallout 3, TTW file, Install, Done\n\nThe rail shows the demo's four steps with a status line under each. Step 1 is one\nFallout 3 row with Found status, Browse and Find; the TTW file row and the package\ndownload card move to step 2; the space and checks come with Install, and the\naction bar has Close beside Back and Next.\n\n* test(gui): refresh snapshots for the redesigned page",
          "timestamp": "2026-11-28T23:46:34Z",
          "tree_id": "d2eaa5ad8e80a7a91900b0a85419da3cec2a1278",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/501f4c2cd6e75426442cdde07e9629d45ad10937"
        },
        "date": 1795909715406,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.883524,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 8.635798,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 36.076117999999994,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 5.077884,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 7.484836,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "94a9e19005b997bf63cd6196f3d5c9c5544112de",
          "message": "feat(gui): Load order shows the stability banner, out-of-order count, drag handle and masters line (#766)\n\n* feat(gui): Load order shows the stability banner, out-of-order count, drag handle and masters line\n\n* test(gui): refresh snapshots for the redesigned page",
          "timestamp": "2026-11-29T00:05:12Z",
          "tree_id": "998bbdc071e9c797ca305c9247ad50b38d4cdc40",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/94a9e19005b997bf63cd6196f3d5c9c5544112de"
        },
        "date": 1795910831624,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.909546,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 8.774191,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 36.872091000000005,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 4.959921,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 7.497687,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "78877082025f668d6b1a7030f63f363cc81555ec",
          "message": "feat(gui): Doctor group counts, System version pair and parts hint (#767)\n\n* feat(gui): Doctor group counts, System version pair and parts hint\n\n* test(gui): refresh snapshots for the redesigned page",
          "timestamp": "2026-11-29T00:17:45Z",
          "tree_id": "92475f35bf6b0273b4470c12a11412c834fe9d3f",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/78877082025f668d6b1a7030f63f363cc81555ec"
        },
        "date": 1795911592251,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.026656,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 4.589796,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 21.084671,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 1.4898529999999999,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 4.940372999999999,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "4fc3067ac79d5ec2ce2eb8789df1ea74f8e7c1e3",
          "message": "feat(gui): Mods page switches, Versions tab, floating action pills, stable pill (#768)\n\n* feat(gui): Mods page gets switches, a Versions tab, floating New group and Install pills, and the stable pill\n\nEach Mod row uses the pill switch of Settings. The page has the demo's three tabs. New group and Install a Mod sit in the floating action bar. The header says Tested stable when this exact setup passed a stability test.\n\n* test(gui): refresh snapshots for the redesigned page",
          "timestamp": "2026-11-29T00:30:36Z",
          "tree_id": "737e0965abb546e546400d4e1f81ff5bc22ea833",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/4fc3067ac79d5ec2ce2eb8789df1ea74f8e7c1e3"
        },
        "date": 1795912365324,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.058767,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 4.606114,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 21.179325,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 1.4855809999999998,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 4.960105,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "a11b17b3eeaa9d5468ccd9cc71bffa50e66d02f9",
          "message": "feat(gui): System page name and header status icon (#769)\n\n* feat(gui): rename About and updates to System and add the header status icon\n\nDoctor and System now draw the demo's coloured status mark before the header status line.\n\n* test(gui): refresh snapshots for the redesigned page",
          "timestamp": "2026-11-29T00:45:55Z",
          "tree_id": "8163e0bde37e97e032429b3fc08e51877a6cd155",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/a11b17b3eeaa9d5468ccd9cc71bffa50e66d02f9"
        },
        "date": 1795913273723,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.897218,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 8.604232,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 36.309209,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 5.102812,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 7.4704109999999995,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "3f8179818d2ee91bd57bb15c3fbfaa371a0bf2b1",
          "message": "feat(gui): bring the LOD page and LOD settings closer to the design demo (#770)\n\n* feat(gui): bring the LOD page and LOD settings closer to the design demo\n\nThe quality choice shows its estimate and a Fine-tune link beside it, the title carries the Render distance hint, Details has the round chevron, on/off settings are pill switches, and the warning on LOD settings shows only when a setting beyond the Fine-tune cards is changed. The generated and up-to-date fixtures are a settled page with the settings read and the estimate known.\n\n* test(gui): refresh snapshots for the redesigned page",
          "timestamp": "2026-11-29T01:01:13Z",
          "tree_id": "4786be6b838658405f9068a2fb1416f664c2b62b",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/3f8179818d2ee91bd57bb15c3fbfaa371a0bf2b1"
        },
        "date": 1795914189171,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.861125,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 8.534,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 35.777620000000006,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 5.071525,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 7.191244,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "07aad417f26f983d55d458f70a613fd81d37c788",
          "message": "fix(gui): Run stability test shows as available on the Test tab (#771)\n\n* fix(gui): the Test tab fixtures carry an Instance, so Run stability test shows as available\n\n* test(gui): refresh snapshots for the redesigned page",
          "timestamp": "2026-11-29T01:12:24Z",
          "tree_id": "c9a7f34912b84aebdb86e2fb8081cb90351205f4",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/07aad417f26f983d55d458f70a613fd81d37c788"
        },
        "date": 1795914862621,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.8720830000000002,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 8.551104,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 35.79247,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 4.94337,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 7.301538,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "5ac94c85dd48417c346a537f4b19174afe5c84d5",
          "message": "feat(gui): Home untested-setup warning, one-line setup rows, profile menu icons (#772)\n\n* feat(gui): Home warns on an untested setup, single-line setup rows; profile menu icons\n\nThe status card heading takes the warning style while the setup has no stability test. Setup rows are one line with the path in hover text, and the floating Check again pill is gone (Home re-reads when you return). The profile menu shows a person icon per profile and an icon per action, and the Profile button no longer stays highlighted while its menu is open.\n\n* fix(gui): keep the profile chip lit while it has keyboard focus\n\n* test(gui): refresh snapshots for the redesigned page",
          "timestamp": "2026-11-29T01:29:12Z",
          "tree_id": "6016023c32dc88e7a8c167391295f78f01055f18",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/5ac94c85dd48417c346a537f4b19174afe5c84d5"
        },
        "date": 1795915857579,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.615505,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 7.005746,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 28.584155,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 4.036228,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 6.240143,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "847cff69d01d6ed5833b031049d7a6e7405bb613",
          "message": "feat(gui): run the benchmark from the Test your setup tab (#773)\n\n* feat(cli): read the in-engine benchmark summary, in process and as JSON\n\n* feat(gui): run the benchmark from the Test your setup tab and show its result against the run before\n\nThe benchmark card starts raul bench game over the quick suite as a job in this process, shows the average frame\nrate, the 1 % low, the frame time and the change against the previous run as four tiles, and draws the frame rate\nof each place of the run with the previous run dashed. The last two results are kept per profile. The palette's\nRun the benchmark opens the tab and starts it, and the Test tab shows the untested-setup banner like Home and\nLoad order.\n\n* test(gui): refresh snapshots for the redesigned page",
          "timestamp": "2026-11-29T01:48:29Z",
          "tree_id": "35229e8593c283f31bce904db0e7cd4b318e4336",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/847cff69d01d6ed5833b031049d7a6e7405bb613"
        },
        "date": 1795917033926,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.074614,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 4.650409000000001,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 21.601385,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 1.5088460000000001,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 5.197959,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "e84a3f50c753866935bb0d0e23a5668b478c9c91",
          "message": "feat(gui): Settings path rows and TTW row follow the design demo (#774)\n\n* feat(gui): Settings path rows follow the demo, TTW is a Mod row\n\nPath rows show a check mark with the status, plus Browse and Find. Browse puts the cursor in the typed path field, as on the TTW page. When TTW is installed as a Mod, Game installations lists it as Added with a Show in Mods link, and the installer path moves to Toolbox storage.\n\n* test(gui): refresh snapshots for the redesigned page",
          "timestamp": "2026-11-29T02:02:04Z",
          "tree_id": "6a9dc61559b478f0390a7215f598a40617bf95d8",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/e84a3f50c753866935bb0d0e23a5668b478c9c91"
        },
        "date": 1795917843552,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.894501,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 8.619263,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 36.477937000000004,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 4.968127999999999,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 7.303673,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "e095e12bd03587eb7a353facb27e031dc2f10d6f",
          "message": "feat(gui): reorder plugins on the Load order page by dragging or Alt+arrows (#775)\n\n* feat(gui): drag a plugin by its grip, or press Alt+Up or Alt+Down, to reorder the Load order\n\nThe grip moves a plugin within the list through raul plugins move, with an\ninsertion line while dragging. The move is written with a journal, so Undo\ntakes it back; a move above a master is refused with the reason shown. The\nheader says untested change while the setup has no stability test.\n\n* test(gui): register plugins move against its help and run it on the fixture\n\n* fix(gui): offer plugins move again, with nvmod's help listing its flags\n\n* test(cli): allow-list the plugins move test, which runs the built binary",
          "timestamp": "2026-11-29T02:46:40Z",
          "tree_id": "2b775b141da5a09d510fa0a4efa78f23b24d265d",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/e095e12bd03587eb7a353facb27e031dc2f10d6f"
        },
        "date": 1795920548851,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.377192,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 6.052583,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 27.96456,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 2.113744,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 7.22276,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "1449b21ef6931f3b9d7d694c7b5b34fb1785ef77",
          "message": "feat(ui): Revert to last stable on the untested-setup banner (#776)\n\n* feat(ui): Revert to last stable on the untested-setup banner\n\nA passed stability test records the change journal position of the setup per profile\n(.raul/stable-points.json). raul stable record|show|revert undoes the changes since, newest\nfirst, with the journal's own undo, and refuses in plain words when there is no stable point,\nthe journal cannot reach it, or another profile changed since. The banner offers the button\nonly when a point can be reached, behind a confirm dialog and a toast.\n\n* test(ui): the registry fixture refuses a revert without a stable point",
          "timestamp": "2026-11-29T03:00:09Z",
          "tree_id": "4eb39a1f3c39ab00acd3cfb2488ac21c1c98bf67",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/1449b21ef6931f3b9d7d694c7b5b34fb1785ef77"
        },
        "date": 1795921326975,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.875299,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 8.560309,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 35.956057,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 4.946301999999999,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 6.966506,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "dba66718788030d3db3b71f504e918e77403935c",
          "message": "test(gui): demo-like fixtures for the top bar, Home and Mods (#777)\n\n* test(gui): demo-like fixtures for the top bar, Home and Mods\n\nThe fixture shell shows the Engine version pill and the top bar names the game as the demo does (the folder\nis in the hover text). Home gets an untested fixture and Mods a grouped, mixed demo list plus a tested one.\nThe Undo strip on Mods shows only when there is something to undo.\n\n* test(gui): refresh snapshots for the redesigned page",
          "timestamp": "2026-11-29T03:15:48Z",
          "tree_id": "acc57649724b2f1a41a8329694a708cc8d374a8b",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/dba66718788030d3db3b71f504e918e77403935c"
        },
        "date": 1795922288887,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 2.285311,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 10.42347,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 45.375527,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 5.149845999999999,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 8.847242999999999,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "ff25f1df2d8792c92de72aab4ee7782a66995a90",
          "message": "test(gui): fuller listed load order fixture (#778)\n\n* test(gui): the listed load order fixture follows demo 58 with all three groups, second lines and the untested banner\n\n* test(gui): refresh snapshots for the redesigned page",
          "timestamp": "2026-11-29T03:26:14Z",
          "tree_id": "897985cab12bbfd4c92227c4e12074330c7af1ee",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/ff25f1df2d8792c92de72aab4ee7782a66995a90"
        },
        "date": 1795922889317,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.882167,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 8.605397,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 35.985077,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 5.080656,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 7.225979000000001,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "3b5d0cf749d7f432807e57443b2086fa3bf81a7e",
          "message": "test(gui): fixtures keep the untested banner, the Hardcore profile and a user's own plugin names (#779)\n\n* test(gui): fixtures keep the untested banner, the Hardcore profile and a user's own plugin names\n\nThe load order fixture said the setup was untested, but the shell derives that from the page that owns the\nKnown stable record every frame, so the banner and the header's untested change never showed. A fixture's\nuntested state now stays as given until it is dismissed, and a fixture can name the active profile for the\ntop bar and the page header. The synthetic user plugin YUPTTW.esm is renamed: it is a user mod, and the TTW\nsection is decided by TTW's own plugin names.\n\n* test(gui): refresh snapshots for the redesigned page",
          "timestamp": "2026-11-29T03:46:18Z",
          "tree_id": "b5229facf91ab1ea529fb0751955297bb1a0aaf1",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/3b5d0cf749d7f432807e57443b2086fa3bf81a7e"
        },
        "date": 1795924104988,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.178621,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 5.21487,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 23.930211,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 1.686091,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 7.026982,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "092607ec221c25e35b707f04d32144ab9770829b",
          "message": "fix(ci): run the process guard on every Rust change (#783)\n\nmain has been red since #776: raul-cli/tests/stable.rs starts the built raul\nas a black box and was not on the guard's list. Its pull request passed\nbecause the guard's test is in raul-runner but reads the sources of every\ncrate, and a pull request only tests the changed crates and their dependents.\n\nList the file, and select raul-runner whenever a Rust file under crates/\nchanges, the GUI's included.",
          "timestamp": "2026-11-29T10:55:20Z",
          "tree_id": "52b5a1115b1b6cd910c341b99e3a7902baf46386",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/092607ec221c25e35b707f04d32144ab9770829b"
        },
        "date": 1795949840937,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.899321,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 8.629173,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 37.166774,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 5.117471,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 7.685014000000001,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "e4bb459ec15a926a809837e08f7c2b9b534bc97c",
          "message": "ci: hold the GUI to a 90% coverage floor (#782)\n\n* ci: hold the GUI to a 90% coverage floor\n\nThe GUI's tests must now run 90% of the lines a change touches, up from 70%,\nand 90% of all the workspace's lines. The total is checked only when the whole\nworkspace is tested, because a run of some packages would give a wrong total.\nA folder with no line in the report is an error, so a wrong path never passes.\nThe root crates keep the 70% rule for changed lines.\n\n* ci: test the whole GUI workspace so every pull request checks the total\n\nA pull request that selects only some of its packages would have skipped the\ntotal, and a drop would only have shown on main.",
          "timestamp": "2026-11-29T11:05:45Z",
          "tree_id": "f83794e19dd8e1ec52273c8272d74254e90d5356",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/e4bb459ec15a926a809837e08f7c2b9b534bc97c"
        },
        "date": 1795950483197,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 2.2962059999999997,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 10.540726,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 46.341412999999996,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 5.295775,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 9.164099,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "f43d96ab5e16f1cac8030bf7d1611c98cac10069",
          "message": "feat(gui): bring the shared kit in line with the demo (#780)\n\n* feat(gui): draw the demo's own icons for the shell, headers and status marks\n\nThe icon set of the clickable demo is parsed from its path data and painted with\negui's painter: no icon font and no third-party asset. The sidebar, the page\nheader tile, the brand, the top-bar chips and every status mark use it. Working\nis teal with a turning arc, failure is a circled cross.\n\n* feat(gui): bring the shared kit in line with the demo\n\nSection headers sit on their card with a round fold button instead of a filled\nbar. Buttons take an icon and keep their text as the accessible label; the\naction bar uses the kit's buttons. Status in rows is an icon left of coloured\ntext. Mod rows use a tick box, groups a switch with a mixed state. The\nuntested banner has a dashed border and the flask. Play turns into Stop with\nthe minutes while the game runs, the status bar says what runs, and About is\nreached from the palette. The sidebar shows a count for LOD and Mods too.\n\n* feat(gui): tick steps with the demo's check and put the Doctor's run button in the bar's style\n\n* fix(gui): follow the running game on every page and send Stop from the page that is open\n\nPages get a per-frame background hook the shell calls for all of them. Home\nfollows the game, takes its job answers and sends the top bar's Stop there, so\nStop works from any page, is sent once and a failure shows as a toast on the\nopen page. Returning to Home keeps a followed game running, and a game that\nends elsewhere records its play session once. The load order list uses the\nkit's tick box.\n\n* test(gui): drive the game journeys, badges, tick boxes and kit controls through the real shell\n\n* fix(gui): keep the palette model's tests compiling with the About entry\n\n* test(gui): read every icon, every path command and every paint call\n\n* test(gui): press the kit's buttons and run every palette action in the real shell; keep the game display card as on main\n\n* test(gui): cover the fine-tune settings link, the doctor's cancel and the drawn icon button\n\n* test(gui): the fine-tune flow without an Instance says so before it offers Open Settings\n\n* fix(gui): a failed Stop can be pressed again, and Stop keeps to the game's own Instance\n\nAfter a Stop that failed, Home ignored every later Stop. It also looked up the\nInstance in the settings, so a Stop pressed while they were read again was\nlost, and an Instance changed during the game would have been the wrong one to\nstop and to watch. Home now remembers the Instance the game started in, sends\nStop again after a failure, and says so when it cannot. A debug line is gone.\n\n* fix(gui): keep a sidebar click and the focus when a badge appears\n\nA sidebar item's automatic id counts what is drawn before it, so a badge that\nappeared on Home gave every item below it a new id. A click lost its target\nwhen that happened between press and release, and the keyboard focus was lost\ntoo. Each item now has an id of its own. Two tests that failed before the fix\nhold Home's answer back until the button is down or the item has the focus.\n\n* fix(deps): bump nvmod to tell on Windows when a game has ended\n\nnvmod-rs#306 looks for the game in the Windows process list. Without it the\napp would keep showing Stop, and hold Play back, after the game closed there.\nThe lock files only gain its sysinfo dependency, which they already held.\n\n* fix(gui): draw the untested banner's dashed border over its card\n\nThe border was painted before the card, which covered most of it, and it went\naround the card and the gap below it. It is now painted after the card and\nalong its edges. A test that failed before the fix checks the order of the\nshapes and the four edges.\n\n* test(gui): accept the reviewed pictures of the new kit\n\n* test(gui): open About from the palette for its picture\n\nThe status bar has no About button any more, so the test of the shell's\ndialogs stopped before it made a picture. It now opens About from the palette\nand checks that each dialog is open first.\n\n* test(gui): accept the pictures of the untested banner's border\n\n* test(gui): accept the pictures of the About and Play dialogs",
          "timestamp": "2026-11-29T14:28:50+01:00",
          "tree_id": "9591749dc125fe78394a395411711ef714b4e665",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/f43d96ab5e16f1cac8030bf7d1611c98cac10069"
        },
        "date": 1795959045810,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.887441,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 8.553607,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 36.181708,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 5.084535000000001,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 7.269251,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "a2b1164403720a7fe1f3fe502ac22be942e9256c",
          "message": "feat(gui): first-run setup matches the demo and runs the real steps (#781)\n\n* feat(gui): draw the demo's own icons for the shell, headers and status marks\n\nThe icon set of the clickable demo is parsed from its path data and painted with\negui's painter: no icon font and no third-party asset. The sidebar, the page\nheader tile, the brand, the top-bar chips and every status mark use it. Working\nis teal with a turning arc, failure is a circled cross.\n\n* feat(gui): bring the shared kit in line with the demo\n\nSection headers sit on their card with a round fold button instead of a filled\nbar. Buttons take an icon and keep their text as the accessible label; the\naction bar uses the kit's buttons. Status in rows is an icon left of coloured\ntext. Mod rows use a tick box, groups a switch with a mixed state. The\nuntested banner has a dashed border and the flask. Play turns into Stop with\nthe minutes while the game runs, the status bar says what runs, and About is\nreached from the palette. The sidebar shows a count for LOD and Mods too.\n\n* feat(gui): tick steps with the demo's check and put the Doctor's run button in the bar's style\n\n* feat(gui): Browse opens the system folder and file dialog\n\nBrowse buttons used to put the cursor in a typed-path field. They now open the native dialog (rfd, MIT, through the\nXDG desktop portal on Linux so there is no GTK to build) on a thread of its own, behind a small Picker the shell holds,\nso a test hands the page a backend that answers at once and never opens a window. Cancel changes nothing, and a\nmachine with no dialog keeps the typed path. Settings and the TTW page use it for the game folders, the storage\nfolder and the installer file.\n\n* feat(gui): the wizard reads the game version and the Mod list a starting profile would put in\n\nraul modlist install joins the GUI registry as a read-only preview (--dry-run) and as the install that puts in the\nMods whose archive is in the downloads folder. The setup model gains the starting profiles (the bundled Beautiful list\nand Empty), what the list comes to in an Instance (ready, to download, held), the TTW install state, and the game's\nversion and missing DLC from raul detect --folder.\n\n* feat(gui): first-run setup matches the demo and does the real work in each step\n\nTop and status bar show the logo and step, and Setup or Working, with no page header, About or Shortcuts. Game, Storage\nand Fallout 3 are one row each with status, Browse and Find; the game row says the version and DLC read from the game.\nAdd TTW saves the Fallout 3 folder and the installer file, runs the real raul ttw install with progress and Cancel,\nand ends in TTW added; Skip for now still works. The profile step offers the Beautiful list and Empty, says how many\nMods are ready or still to download from Nexus, and puts in what is in the downloads folder. The LOD step shows the\nnear and far picture with the real estimate and a Performance, Balanced or High choice that writes the texture-size\nsettings the build reads. The demo has no Skip setup button, so it is gone; the number keys and the palette still\nleave setup. Tests that skipped it now press the first page's number key.\n\n* fix(gui): follow the running game on every page and send Stop from the page that is open\n\nPages get a per-frame background hook the shell calls for all of them. Home\nfollows the game, takes its job answers and sends the top bar's Stop there, so\nStop works from any page, is sent once and a failure shows as a toast on the\nopen page. Returning to Home keeps a followed game running, and a game that\nends elsewhere records its play session once. The load order list uses the\nkit's tick box.\n\n* test(gui): drive the game journeys, badges, tick boxes and kit controls through the real shell\n\n* fix(gui): a dialog answered elsewhere never blocks Browse, setup keeps a profile that has Mods, and the logo leaves setup\n\nThe picker drops an answer nobody took in the frame after it came, so a dialog answered after its page was left no\nlonger blocks the other Browse buttons or applies later; one that is really open still blocks a second. The TTW page\nand Settings say so when a dialog cannot open. The Profile step reads the Instance's profile first: with Mods it keeps\nthem and its name unless a card is pressed, and the preview and the install both name that profile with --profile.\nThe logo in the top bar is a focusable Leave setup button, and Home does not offer setup again after it. The Done step\nhas the demo's card and level rows. New journey tests walk all eight steps through the real shell.\n\n* fix(gui): keep the palette model's tests compiling with the About entry\n\n* test(gui): the picker's dialog is built and its platform check run in tests; only the two calls that show a window are not\n\n* test(gui): read every icon, every path command and every paint call\n\n* test(gui): press the kit's buttons and run every palette action in the real shell; keep the game display card as on main\n\n* feat(gui): setup that was started and not finished or left opens again at its saved step\n\nThe wizard's saved progress now says whether it was started and whether the player left it on purpose (the logo, a\nnumber key or the palette). On the next start Home hands the run back to setup when it was started and neither\nfinished nor left; finished and left setups stay closed, and a state file from before this change has neither field,\nso it never pulls a working setup back in. What a job cut off by the restart had started is not saved, so the resumed\nstep shows only what is on disk. Tests restart the real shell from the saved file at each of steps 3 to 8.\n\n* test(gui): cover the fine-tune settings link, the doctor's cancel and the drawn icon button\n\n* test(gui): drop the test tied to demo pictures; keep the high-contrast and larger-text check of the wizard, and test the label of the Mod list action\n\n* test(gui): the journey tests escape paths in JSON and wait for a held job to show, so they pass on Windows and under load\n\n* test(gui): the fine-tune flow without an Instance says so before it offers Open Settings\n\n* test(gui): the journey tests wait for each step to show before the next click\n\n* fix(gui): a failed Stop can be pressed again, and Stop keeps to the game's own Instance\n\nAfter a Stop that failed, Home ignored every later Stop. It also looked up the\nInstance in the settings, so a Stop pressed while they were read again was\nlost, and an Instance changed during the game would have been the wrong one to\nstop and to watch. Home now remembers the Instance the game started in, sends\nStop again after a failure, and says so when it cannot. A debug line is gone.\n\n* fix(gui): keep a sidebar click and the focus when a badge appears\n\nA sidebar item's automatic id counts what is drawn before it, so a badge that\nappeared on Home gave every item below it a new id. A click lost its target\nwhen that happened between press and release, and the keyboard focus was lost\ntoo. Each item now has an id of its own. Two tests that failed before the fix\nhold Home's answer back until the button is down or the item has the focus.\n\n* fix(deps): bump nvmod to tell on Windows when a game has ended\n\nnvmod-rs#306 looks for the game in the Windows process list. Without it the\napp would keep showing Stop, and hold Play back, after the game closed there.\nThe lock files only gain its sysinfo dependency, which they already held.\n\n* fix(gui): draw the untested banner's dashed border over its card\n\nThe border was painted before the card, which covered most of it, and it went\naround the card and the gap below it. It is now painted after the card and\nalong its edges. A test that failed before the fix checks the order of the\nshapes and the four edges.\n\n* test(gui): accept the reviewed pictures of the new kit\n\n* test(gui): open About from the palette for its picture\n\nThe status bar has no About button any more, so the test of the shell's\ndialogs stopped before it made a picture. It now opens About from the palette\nand checks that each dialog is open first.\n\n* test(gui): accept the pictures of the untested banner's border\n\n* test(gui): accept the pictures of the About and Play dialogs\n\n* test(gui): accept the reviewed pictures of the setup wizard\n\nEight are new states. The picture of the old state in which TTW was only\nwanted is gone, because no page shows it any more.",
          "timestamp": "2026-11-29T14:44:29+01:00",
          "tree_id": "99273609e0dbe33c23fc9006bec118e9f136581c",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/a2b1164403720a7fe1f3fe502ac22be942e9256c"
        },
        "date": 1795960009222,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 2.2827580000000003,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 10.63926,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 47.149965,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 5.257513,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 9.216566,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "60ea4980c4981e902b443f72a313fb9140324c11",
          "message": "test(bench): a motion bench that finds object parts coming apart on screen (#786)\n\n* test(bench): generate the motion bench's meshes, textures and places\n\nA small world and a room with one row of objects. Each is a red box with a green box above it, and they differ only in how the mesh places the green box. Every file is made here: nothing is copied from the game.\n\n* test(bench): measure whether the parts of each object stay together\n\nA picture is judged on its own, from where its boxes are. A run in which the boxes are not found or the view does not move is INVALID, never a pass.\n\n* test(bench): run the motion bench in the engine, off screen or in a window\n\nOne command makes the data, installs it in an Instance of its own, plays the scripted moves and measures the pictures. The game folder is only read.\n\n* ci: run the motion bench's self-tests\n\nThey need no game and no engine. A change to the bench alone builds no Rust.",
          "timestamp": "2026-11-29T17:12:19Z",
          "tree_id": "216d9d3198b22edd059662acd7bbf0680f5c4f55",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/60ea4980c4981e902b443f72a313fb9140324c11"
        },
        "date": 1795972690671,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 2.2991919999999997,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 10.451585,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 45.692463000000004,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 5.138167,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 8.954639,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "8d68165bd910ec2e02bec0919ec46ac9be8a9619",
          "message": "fix(gui): engine errors after the last place are not a stop in a place (#787)\n\nWhen every place loaded but the engine logged an error, the details of the\nstability test said \"Stopped in (after the last place)\". They now say what\nhappened. A new test checks that such an error fails the stability test and\nthat the engine's message is shown.",
          "timestamp": "2026-11-29T17:29:04Z",
          "tree_id": "c5fa377f999b40cdef7ecc145bdb53abd0091c07",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/8d68165bd910ec2e02bec0919ec46ac9be8a9619"
        },
        "date": 1795973472214,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.0790739999999999,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 4.6887550000000005,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 21.793936,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 1.518145,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 5.780243,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "c3aae30d680c41a6f9429ccb69768fff010cea42",
          "message": "fix(gui): make the Browse tests wait for the dialog's answer (#788)\n\nA dialog answers from a thread of its own, which is no job. The tests waited\nonly for the jobs or for a fixed time, so on a slow machine they checked too\nearly. Two of them failed on Windows on main, and a test for Cancel could pass\nbefore the answer had come. They now wait until the dialog is answered.",
          "timestamp": "2026-11-29T18:37:41+01:00",
          "tree_id": "08f1da9bdfc7c162af85eec9e5351d2f7f9d11ed",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/c3aae30d680c41a6f9429ccb69768fff010cea42"
        },
        "date": 1795973989209,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.076899,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 4.693966,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 21.518428,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 1.492836,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 5.527436,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "09f32c923ca200872a6561a6ccd863dfc698d8ac",
          "message": "test(gui): remove the tests that compare pictures (#789)\n\n* test(gui): remove the tests that compare pictures\n\nThey failed on every change of the look and hid real failures among the\npicture changes. Behaviour, focus, accessible names and layout are tested as\nbefore. The pictures example draws every page for a person to look at, and\nnothing compares its files.\n\n* docs: keep the tour's pictures beside the README's and list them\n\nThe tour linked to the saved test pictures. Two of those links were already\nbroken. Its pictures are in docs/images/tour now, the asset list names them,\nand the asset test no longer skips the folder that is gone.",
          "timestamp": "2026-11-29T19:29:49+01:00",
          "tree_id": "86a81f98d76bce77090e1717c8b67a8b65e1e5e7",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/09f32c923ca200872a6561a6ccd863dfc698d8ac"
        },
        "date": 1795977103618,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.889436,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 8.571826,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 36.127016,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 4.935119,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 7.169161,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "85d44844edaeea6158fd7c97055b4c15cac92b90",
          "message": "feat(gui): the Test your setup tab matches the demo, with real runs, pictures and log (#785)\n\n* feat(gui): draw the demo's own icons for the shell, headers and status marks\n\nThe icon set of the clickable demo is parsed from its path data and painted with\negui's painter: no icon font and no third-party asset. The sidebar, the page\nheader tile, the brand, the top-bar chips and every status mark use it. Working\nis teal with a turning arc, failure is a circled cross.\n\n* feat(gui): bring the shared kit in line with the demo\n\nSection headers sit on their card with a round fold button instead of a filled\nbar. Buttons take an icon and keep their text as the accessible label; the\naction bar uses the kit's buttons. Status in rows is an icon left of coloured\ntext. Mod rows use a tick box, groups a switch with a mixed state. The\nuntested banner has a dashed border and the flask. Play turns into Stop with\nthe minutes while the game runs, the status bar says what runs, and About is\nreached from the palette. The sidebar shows a count for LOD and Mods too.\n\n* feat(gui): tick steps with the demo's check and put the Doctor's run button in the bar's style\n\n* fix(gui): follow the running game on every page and send Stop from the page that is open\n\nPages get a per-frame background hook the shell calls for all of them. Home\nfollows the game, takes its job answers and sends the top bar's Stop there, so\nStop works from any page, is sent once and a failure shows as a toast on the\nopen page. Returning to Home keeps a followed game running, and a game that\nends elsewhere records its play session once. The load order list uses the\nkit's tick box.\n\n* test(gui): drive the game journeys, badges, tick boxes and kit controls through the real shell\n\n* fix(gui): keep the palette model's tests compiling with the About entry\n\n* test(gui): read every icon, every path command and every paint call\n\n* test(gui): press the kit's buttons and run every palette action in the real shell; keep the game display card as on main\n\n* test(gui): cover the fine-tune settings link, the doctor's cancel and the drawn icon button\n\n* test(gui): the fine-tune flow without an Instance says so before it offers Open Settings\n\n* fix(gui): a failed Stop can be pressed again, and Stop keeps to the game's own Instance\n\nAfter a Stop that failed, Home ignored every later Stop. It also looked up the\nInstance in the settings, so a Stop pressed while they were read again was\nlost, and an Instance changed during the game would have been the wrong one to\nstop and to watch. Home now remembers the Instance the game started in, sends\nStop again after a failure, and says so when it cannot. A debug line is gone.\n\n* scene: sweeps report the engine's warnings and errors, and pictures can be taken and read for the window\n\n* service: keep every benchmark run with its setup, carry the engine's warnings with the stability result, and take and list location pictures\n\n* model: the benchmark chart's scale and focus, the pictures card's place, set and zoom state, a capped log\n\n* gui: the Test tab keeps every benchmark run and draws them over time, lists the known stable setups, shows location pictures, and keeps a searchable log\n\n* test: the Test tab through the real shell, with its benchmark history, known stable setups, log and journeys\n\n* test: location pictures through the real shell, and the picture, zoom and keyboard paths\n\n* gui: lint fixes, the pictures laid out under each other, chart labels kept inside the card\n\n* test: a large log, the saved log, display settings, the smallest window and the real raul\n\n* test(gui): the Test tab tests leave the setup wizard first\n\n* fix(gui): list only the pictures of runs that ended well\n\nA run that was going, was stopped, failed or was cut off showed up as a\nfull set. Each run now has a mark beside its folder that only a good end\ntakes away. A stop removes the folder the run made, and a folder that is\nalready there is refused. A run folder with another kind of name no longer\nstops the window.",
          "timestamp": "2026-11-29T20:32:03+01:00",
          "tree_id": "4c231023279213fdd884f974f79c62bf00407274",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/85d44844edaeea6158fd7c97055b4c15cac92b90"
        },
        "date": 1795981014749,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.896053,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 8.642600999999999,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 35.857150999999995,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 5.083028,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 7.0359050000000005,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "916c56536f039521f40abf6558bbdfa11cd84aea",
          "message": "fix(gui): keep the saved data of every profile (#792)\n\n* fix(gui): keep the saved data of every profile\n\nEach save held only the data of the profile that was active when the window\nopened. After a switch and a restart, the next save deleted the benchmarks and\nknown stable setups of the old profile. Every save now keeps all profiles, and\na switch moves the pages from the old profile's data to the new one's. While a\ntest runs they stay with the profile it started in, so its result goes there.\nA copy starts with the known stable setups, and a deleted profile takes its\ndata along.\n\n* test(gui): a test that ends after a switch is saved to its own profile",
          "timestamp": "2026-11-29T20:46:19+01:00",
          "tree_id": "e6423c5a00657872c9d73dcc250b8ede5ed353ca",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/916c56536f039521f40abf6558bbdfa11cd84aea"
        },
        "date": 1795981700362,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.89434,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 8.622067000000001,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 36.162182,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 4.9775920000000005,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 7.232837,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "c57526714ad4788dac8abe39bbb24f8c377956df",
          "message": "Match the demo's icons, launcher icon, progress track and profile cards; one layout set (#791)\n\n* feat(gui): draw the demo's own icons for the shell, headers and status marks\n\nThe icon set of the clickable demo is parsed from its path data and painted with\negui's painter: no icon font and no third-party asset. The sidebar, the page\nheader tile, the brand, the top-bar chips and every status mark use it. Working\nis teal with a turning arc, failure is a circled cross.\n\n* feat(gui): bring the shared kit in line with the demo\n\nSection headers sit on their card with a round fold button instead of a filled\nbar. Buttons take an icon and keep their text as the accessible label; the\naction bar uses the kit's buttons. Status in rows is an icon left of coloured\ntext. Mod rows use a tick box, groups a switch with a mixed state. The\nuntested banner has a dashed border and the flask. Play turns into Stop with\nthe minutes while the game runs, the status bar says what runs, and About is\nreached from the palette. The sidebar shows a count for LOD and Mods too.\n\n* feat(gui): tick steps with the demo's check and put the Doctor's run button in the bar's style\n\n* feat(gui): Browse opens the system folder and file dialog\n\nBrowse buttons used to put the cursor in a typed-path field. They now open the native dialog (rfd, MIT, through the\nXDG desktop portal on Linux so there is no GTK to build) on a thread of its own, behind a small Picker the shell holds,\nso a test hands the page a backend that answers at once and never opens a window. Cancel changes nothing, and a\nmachine with no dialog keeps the typed path. Settings and the TTW page use it for the game folders, the storage\nfolder and the installer file.\n\n* feat(gui): the wizard reads the game version and the Mod list a starting profile would put in\n\nraul modlist install joins the GUI registry as a read-only preview (--dry-run) and as the install that puts in the\nMods whose archive is in the downloads folder. The setup model gains the starting profiles (the bundled Beautiful list\nand Empty), what the list comes to in an Instance (ready, to download, held), the TTW install state, and the game's\nversion and missing DLC from raul detect --folder.\n\n* feat(gui): first-run setup matches the demo and does the real work in each step\n\nTop and status bar show the logo and step, and Setup or Working, with no page header, About or Shortcuts. Game, Storage\nand Fallout 3 are one row each with status, Browse and Find; the game row says the version and DLC read from the game.\nAdd TTW saves the Fallout 3 folder and the installer file, runs the real raul ttw install with progress and Cancel,\nand ends in TTW added; Skip for now still works. The profile step offers the Beautiful list and Empty, says how many\nMods are ready or still to download from Nexus, and puts in what is in the downloads folder. The LOD step shows the\nnear and far picture with the real estimate and a Performance, Balanced or High choice that writes the texture-size\nsettings the build reads. The demo has no Skip setup button, so it is gone; the number keys and the palette still\nleave setup. Tests that skipped it now press the first page's number key.\n\n* fix(gui): follow the running game on every page and send Stop from the page that is open\n\nPages get a per-frame background hook the shell calls for all of them. Home\nfollows the game, takes its job answers and sends the top bar's Stop there, so\nStop works from any page, is sent once and a failure shows as a toast on the\nopen page. Returning to Home keeps a followed game running, and a game that\nends elsewhere records its play session once. The load order list uses the\nkit's tick box.\n\n* test(gui): drive the game journeys, badges, tick boxes and kit controls through the real shell\n\n* fix(gui): a dialog answered elsewhere never blocks Browse, setup keeps a profile that has Mods, and the logo leaves setup\n\nThe picker drops an answer nobody took in the frame after it came, so a dialog answered after its page was left no\nlonger blocks the other Browse buttons or applies later; one that is really open still blocks a second. The TTW page\nand Settings say so when a dialog cannot open. The Profile step reads the Instance's profile first: with Mods it keeps\nthem and its name unless a card is pressed, and the preview and the install both name that profile with --profile.\nThe logo in the top bar is a focusable Leave setup button, and Home does not offer setup again after it. The Done step\nhas the demo's card and level rows. New journey tests walk all eight steps through the real shell.\n\n* fix(gui): keep the palette model's tests compiling with the About entry\n\n* test(gui): the picker's dialog is built and its platform check run in tests; only the two calls that show a window are not\n\n* test(gui): read every icon, every path command and every paint call\n\n* test(gui): press the kit's buttons and run every palette action in the real shell; keep the game display card as on main\n\n* feat(gui): setup that was started and not finished or left opens again at its saved step\n\nThe wizard's saved progress now says whether it was started and whether the player left it on purpose (the logo, a\nnumber key or the palette). On the next start Home hands the run back to setup when it was started and neither\nfinished nor left; finished and left setups stay closed, and a state file from before this change has neither field,\nso it never pulls a working setup back in. What a job cut off by the restart had started is not saved, so the resumed\nstep shows only what is on disk. Tests restart the real shell from the saved file at each of steps 3 to 8.\n\n* test(gui): cover the fine-tune settings link, the doctor's cancel and the drawn icon button\n\n* test(gui): drop the test tied to demo pictures; keep the high-contrast and larger-text check of the wizard, and test the label of the Mod list action\n\n* test(gui): the journey tests escape paths in JSON and wait for a held job to show, so they pass on Windows and under load\n\n* test(gui): the fine-tune flow without an Instance says so before it offers Open Settings\n\n* test(gui): the journey tests wait for each step to show before the next click\n\n* fix(gui): a failed Stop can be pressed again, and Stop keeps to the game's own Instance\n\nAfter a Stop that failed, Home ignored every later Stop. It also looked up the\nInstance in the settings, so a Stop pressed while they were read again was\nlost, and an Instance changed during the game would have been the wrong one to\nstop and to watch. Home now remembers the Instance the game started in, sends\nStop again after a failure, and says so when it cannot. A debug line is gone.\n\n* fix(gui): keep a sidebar click and the focus when a badge appears\n\nA sidebar item's automatic id counts what is drawn before it, so a badge that\nappeared on Home gave every item below it a new id. A click lost its target\nwhen that happened between press and release, and the keyboard focus was lost\ntoo. Each item now has an id of its own. Two tests that failed before the fix\nhold Home's answer back until the button is down or the item has the focus.\n\n* fix(deps): bump nvmod to tell on Windows when a game has ended\n\nnvmod-rs#306 looks for the game in the Windows process list. Without it the\napp would keep showing Stop, and hold Play back, after the game closed there.\nThe lock files only gain its sysinfo dependency, which they already held.\n\n* fix(gui): draw the untested banner's dashed border over its card\n\nThe border was painted before the card, which covered most of it, and it went\naround the card and the gap below it. It is now painted after the card and\nalong its edges. A test that failed before the fix checks the order of the\nshapes and the four edges.\n\n* test(gui): accept the reviewed pictures of the new kit\n\n* test(gui): open About from the palette for its picture\n\nThe status bar has no About button any more, so the test of the shell's\ndialogs stopped before it made a picture. It now opens About from the palette\nand checks that each dialog is open first.\n\n* test(gui): accept the pictures of the untested banner's border\n\n* test(gui): accept the pictures of the About and Play dialogs\n\n* Match the demo's icons, progress track, profile cards and disabled buttons\n\nIcons: the grip, the search lens, the fold arrows, the profile menu's tick\nand actions, the user glyph and the welcome art's gear were drawn by hand\nand differed from the demo. They now use the demo's geometry at its size\nand stroke. The painter keeps the stroke proportional to the grid at any\nsize and flattens curves and arcs more finely. Working states use the\ndemo's refresh arrows. Tags take an optional icon and the neutral tag has\nthe demo's fill.\n\nProgress: one bar for every page and the wizard, with a visible track as\nwide as its container and an edge that shows in high contrast.\n\nProfile cards: one size for all cards, with the outline drawn inside.\n\nDisabled controls dim the way the demo does, so a primary button's label\nstays readable. The profile menu has the demo's fill, shadow and edge.\n\n* One launcher icon from the demo's app icon, wizard buttons with icons, and tests\n\nThe launcher icon (window, PNG sizes, ICO, ICNS, SVG) is made from the\npath data of the top bar's own icon by one rasteriser, and a test compares\nevery committed file with it. The wizard's buttons use the kit's buttons\nwith the demo's icons, working states use the teal turning mark, banners\nhave the round icon tile, the LOD step centres its words beside the\npicture and keeps Quality in its own card, and the Done step shows the\nprofile pill with its icon. A disabled button is dimmed once, not twice.\nThe demo's progress track, profile cards and menu edge follow the app.\n\n* Size card, banner and menu text in the demo's rem, quiet Find and Browse, clippy fixes\n\n* One set of layout constants and shared blocks for loose content\n\nlayout.rs holds the demo's page margins, header gap, card and row gaps,\npadding, radii and action bar place; the shell and the kit use it. blocks.rs\nhas the notice, error, working, empty and text cards, and the error and\nwaiting helpers every page calls now draw them. Cards and rows keep their gap\nwhatever item spacing the parent has, the gap below the page header is exact,\nand the setup wizard drops the lines the demo does not show. A test measures\nevery page fixture against the constants, with an explicit list of the pages\nthat are not converted yet.\n\n* Test the progress track and the disabled button from layout and colours, not from pixels\n\n* Cover the icon containers, the strokes and every notice mark; drop the unused stable chip\n\n* Check the notice cards for every mark in the blocks test\n\n* fix(gui): outline menus only in high contrast, as the demo does",
          "timestamp": "2026-11-29T20:48:31+01:00",
          "tree_id": "3a6e01bce9a8094d1a136273e2acefdd0968ecf3",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/c57526714ad4788dac8abe39bbb24f8c377956df"
        },
        "date": 1795981837691,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.891666,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 8.614271,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 36.415231,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 5.0872139999999995,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 7.486254000000001,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "405fc7afd6be68a59cbf6b936f367a314459aa74",
          "message": "feat(gui): the Mods page and the install dialog follow the demo, with real values (#784)\n\n* feat(gui): draw the demo's own icons for the shell, headers and status marks\n\nThe icon set of the clickable demo is parsed from its path data and painted with\negui's painter: no icon font and no third-party asset. The sidebar, the page\nheader tile, the brand, the top-bar chips and every status mark use it. Working\nis teal with a turning arc, failure is a circled cross.\n\n* feat(gui): bring the shared kit in line with the demo\n\nSection headers sit on their card with a round fold button instead of a filled\nbar. Buttons take an icon and keep their text as the accessible label; the\naction bar uses the kit's buttons. Status in rows is an icon left of coloured\ntext. Mod rows use a tick box, groups a switch with a mixed state. The\nuntested banner has a dashed border and the flask. Play turns into Stop with\nthe minutes while the game runs, the status bar says what runs, and About is\nreached from the palette. The sidebar shows a count for LOD and Mods too.\n\n* feat(gui): tick steps with the demo's check and put the Doctor's run button in the bar's style\n\n* fix(gui): follow the running game on every page and send Stop from the page that is open\n\nPages get a per-frame background hook the shell calls for all of them. Home\nfollows the game, takes its job answers and sends the top bar's Stop there, so\nStop works from any page, is sent once and a failure shows as a toast on the\nopen page. Returning to Home keeps a followed game running, and a game that\nends elsewhere records its play session once. The load order list uses the\nkit's tick box.\n\n* test(gui): drive the game journeys, badges, tick boxes and kit controls through the real shell\n\n* fix(gui): keep the palette model's tests compiling with the About entry\n\n* test(gui): read every icon, every path command and every paint call\n\n* test(gui): press the kit's buttons and run every palette action in the real shell; keep the game display card as on main\n\n* test(gui): cover the fine-tune settings link, the doctor's cancel and the drawn icon button\n\n* test(gui): the fine-tune flow without an Instance says so before it offers Open Settings\n\n* fix(gui): a failed Stop can be pressed again, and Stop keeps to the game's own Instance\n\nAfter a Stop that failed, Home ignored every later Stop. It also looked up the\nInstance in the settings, so a Stop pressed while they were read again was\nlost, and an Instance changed during the game would have been the wrong one to\nstop and to watch. Home now remembers the Instance the game started in, sends\nStop again after a failure, and says so when it cannot. A debug line is gone.\n\n* test(gui): read what the conflicts, tree and plugin-list calls name and print\n\n* feat(gui): read a Mod's version, plugins, size and install time, and the engine's built-in extenders, from the Instance\n\n* feat(gui): list the archives with their size, install options and install state, and read an option's picture from its archive\n\n* feat(gui): the Mods page shows each Mod's version, tags and facts from the Instance, the engine's built-in extenders and a pinned TTW row, and installing is a dialog with options, review, stop and undo\n\nGroups can be dragged by their header and moved with Alt and the arrow keys, and a Mod dropped on a row takes that row's place. Settings' Show in Mods opens the TTW row.\n\n* test(gui): run the real raul on a synthetic FOMOD and a damaged archive, and read what it prints as the install dialog does\n\n* test(gui): Show in Mods and the palette open the Mods page's rows, and the install facts are read after a real install\n\n* test(gui): satisfy the lint on the registry install tests\n\n* feat(gui): groups are the separators of modlist.txt, saved, reordered and undone with the Mods page\n\nThe in-memory group store is gone. The page reads the group of each entry from mods list and runs one\nreal command for each change: separator move for a group (drag by the header, Alt+Up and Down, the\ngroup menu), reorder next to a separator for a Mod dropped on a card, separator add after the last\nseparator for a new group, and separator rename and remove with --all-profiles after a dry run that\nshows the other profiles. Every change reads the list again first and is not made on a list that\nchanged; one change runs at a time; the toast's Undo is one rollback while the change is still the\nlast. An installed Mod goes into its group in the install itself (--after). A profile with no Mods\nlists the installed Mods from mods unlisted, and adds one that has no plugin with mods adopt.\n\n* test(gui): the group commands run against the real raul, and the lint is satisfied\n\n* feat(gui): the install dialog asks every page of a FOMOD through one open session\n\nThe dialog opens the archive once on a worker thread (nvmod's Session, with every_choice, in this dialog only)\nand asks it for the page after the answers of the pages that are shown. A page the author settled with a\nrecommendation is asked, with the recommendation ticked; a group the installer settled is shown locked with its\nreason; every open group is answered, an empty list included. Back reopens the last page with its answers, and\nthe answers of a page that is no longer shown are never sent. The plan the session gives is the review and the\nanswers the install is given. Closing the dialog lets go of the session and the extracted archive. Rows of the\nMods page and the dialog's option cards keep their widget ids by key, so a block that appears above does not\nlose the keyboard focus. nvmod-rs moves to cda8e65.\n\n* docs(design): rebuild the demo with the group delete text\n\n* fix(gui): widget ids by key with Id::unique, and the lints of the FOMOD dialog and its tests\n\n* fix(gui): pictures of install options are decoded within limits, an install goes into the profile chosen with the archive, and the undo checks the whole Instance\n\nA picture is decoded with a limit on what its header claims and on memory, scaled down with its proportions to the\ncard's texture limit (2048 at most), and the pictures of a dialog share one budget; a damaged or too big picture is\nleft out and the options still work. The session, the plan, the install and its --after separator all use the\nprofile that was on screen when the archive was chosen. nvmod's rollback takes the last change of any profile, so\nthe toast's Undo now compares with the last change of the whole Instance. The answers file of a dialog has a name of\nits own.\n\n* fix(gui): the Mods page does the work of the Test tab and of its dialogs in one background step\n\n* test(gui): the install fixtures show a short list, so the page behind a dialog ends above the action bar",
          "timestamp": "2026-11-29T21:23:51+01:00",
          "tree_id": "b375df74e788ee7078241a463f231ed93da47a9f",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/405fc7afd6be68a59cbf6b936f367a314459aa74"
        },
        "date": 1795983934928,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.555717,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 7.0236600000000005,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 28.126026,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 4.043832,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 6.6143160000000005,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "fb0e9e4f8b097c87fdc21b5a13d02f8d1752d80d",
          "message": "feat(demo): mod lists, Nexus key and TOML import (#793)\n\n* wip(demo): mod lists, Nexus key and TOML import screens\n\n* feat(demo): save a version only on request, large install-option pictures, delete names profiles\n\nA change no longer makes a version: a floating bar names the current version and offers\nUpdate or Save as new version. The install options show a large picture that opens full\nsize. Deleting a mod lists the profiles and their versions. Plugin lock, Undo last LOD\nsetting and Go back a Toolbox version are added from raul's commands.\n\n* docs(design): describe saved versions, install pictures, delete dialog and the added commands\n\nRefs #720",
          "timestamp": "2026-11-29T22:22:31+01:00",
          "tree_id": "70a7d0adbc15ec8f16019c43df865bcf7638c936",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/fb0e9e4f8b097c87fdc21b5a13d02f8d1752d80d"
        },
        "date": 1795987650163,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.237611,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 5.400369,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 25.232003,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 1.807705,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 6.311916,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "fda784a5772888386428a19e0f5edb4a057087c6",
          "message": "chore(deps): bump nv-rs to 0.28.0, nvmod-rs to 0.21.0, lodwright-rs to 0.22.0 (#796)\n\n* fix(scripts): bump-component.sh replaces the loot-rs tag with BSD sed too\n\n* chore(deps): bump nv-rs to 0.28.0, nvmod-rs to 0.21.0, lodwright-rs to 0.22.0",
          "timestamp": "2026-11-29T23:07:42+01:00",
          "tree_id": "1c64b119bba1d8c5093e1d51b003f91141389e4d",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/fda784a5772888386428a19e0f5edb4a057087c6"
        },
        "date": 1795990204068,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 2.294596,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 10.409291,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 45.496575,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 5.1243110000000005,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 8.830922999999999,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "3b9e509ef2958cea30492625b4ecff87b8c0c880",
          "message": "feat(gui): Mods open row, action bar Undo and install review follow the demo (#795)\n\n* feat(gui): the Mods page open row, action bar and install review follow the demo\n\n* test(gui): wait for the list count after an install",
          "timestamp": "2026-11-29T23:23:14+01:00",
          "tree_id": "d428f5a55181aad02153dbfd2249f2bdcd57f8c9",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/3b9e509ef2958cea30492625b4ecff87b8c0c880"
        },
        "date": 1795991119106,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.96836,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 8.927192,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 37.236486,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 5.1973519999999995,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 8.149600999999999,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "e75c36aae381f505e4fab26bf1dcd16e20da1acd",
          "message": "fix(gui): wizard type and spacing follow the demo, shared header, step and bar pieces (#798)\n\n* fix(gui): wizard type and spacing follow the demo: title size, 28 px steps, white step names, lighter row buttons, 22 px logo\n\n* feat(gui): shared header parts, TTW header icon, failed step, search bar and tab strip blocks, welcome sizes, round icon joins",
          "timestamp": "2026-11-29T23:39:26+01:00",
          "tree_id": "c706ad1a0821b2f5131e8586aa1f0ac1fc46a6d0",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/e75c36aae381f505e4fab26bf1dcd16e20da1acd"
        },
        "date": 1795992092153,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.072169,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 4.715848,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 21.496465,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 1.491379,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 5.535596,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "eb02a3133dd1a03f969752355fa00e208e3bf453",
          "message": "feat(demo): generated LOD row, MO2 import, planned Nexus downloads (#799)\n\nThe last four commits on feat/demo-mod-lists-and-nexus were pushed after\n#793 was squash-merged, so they never reached main. This brings them in:\n\n- Automatic Nexus downloads are marked planned (#685) on the Settings\n  Nexus section, the key prompt and the download card.\n- A generated LOD row on Mods (`raul lod mods`): current, out of date\n  and off, with Regenerate and Delete.\n- Import a Mod Organizer 2 profile from the setup's profile step\n  (`raul setup --import-mo2`): pick, progress, result and errors.\n- Rows in dialog lists grow with their text and the list scrolls, so\n  their second line is no longer cut off.",
          "timestamp": "2026-11-29T23:56:57+01:00",
          "tree_id": "b145cdd49f723a0896f0caef7aef310c2a01631d",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/eb02a3133dd1a03f969752355fa00e208e3bf453"
        },
        "date": 1795993126041,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.892639,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 8.651463,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 35.697939999999996,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 5.204373,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 7.1449419999999995,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "77a237fae394aed0317a5dd352552cea7a769fc9",
          "message": "fix(gui): the LOD and LOD settings pages follow the demo (#800)\n\n* fix(gui): the LOD and LOD settings pages follow the demo\n\n* fix(gui): LOD settings rows wrap their labels in a narrow window",
          "timestamp": "2026-11-30T00:33:13+01:00",
          "tree_id": "620b4c30a5a2338c417a0d9352e7af63d2986e79",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/77a237fae394aed0317a5dd352552cea7a769fc9"
        },
        "date": 1795995329053,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.088065,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 4.61034,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 21.821526000000002,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 1.492377,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 6.128909999999999,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "9075dc7b8f93c2fb1fc72c6aa379a9f119dfbef8",
          "message": "feat(gui): Load order, TTW and System follow the demo (#797)\n\n* feat(gui): Load order, TTW and System follow the demo\n\n* fix(gui): keep the Downloads watch on the TTW file step, shown in the file row\n\n* fix(gui): the minutes-left test no longer depends on the machine's uptime",
          "timestamp": "2026-11-30T00:44:18+01:00",
          "tree_id": "30815839a30a25fbe73585a361feef4328a677a4",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/9075dc7b8f93c2fb1fc72c6aa379a9f119dfbef8"
        },
        "date": 1795995970852,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.660875,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 7.56617,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 30.432137,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 4.183423,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 7.64982,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "04e64a0aca543f0ac35d0d218e2b82938d660d1e",
          "message": "fix(gui): palette rows carry icons and list Doctor, the profile menu keeps an edge, the status bar says Ready (#802)",
          "timestamp": "2026-11-30T01:17:49+01:00",
          "tree_id": "b25304eadedb8fbc4c8cd9599ac4e881a2581389",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/04e64a0aca543f0ac35d0d218e2b82938d660d1e"
        },
        "date": 1795997974158,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.6612630000000002,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 7.479548,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 29.898249,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 4.120054,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 6.825188000000001,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "29139614+renovate[bot]@users.noreply.github.com",
            "name": "renovate[bot]",
            "username": "renovate[bot]"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "3f2fcfc09f530e879ef17c3f912ecfd555578ade",
          "message": "chore(deps): lock file maintenance (#803)\n\nCo-authored-by: renovate[bot] <29139614+renovate[bot]@users.noreply.github.com>",
          "timestamp": "2026-11-30T00:30:06Z",
          "tree_id": "c0120700182b6b6b9d1a8402517aa9204b9be0ef",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/3f2fcfc09f530e879ef17c3f912ecfd555578ade"
        },
        "date": 1795998842917,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.430693,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 6.493346,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 31.241142999999997,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 2.121908,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 7.412162,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "13e8776b846ad0beb11a60f2063cc09ff957d95a",
          "message": "feat(gui): Home, Doctor and Settings follow the demo (#801)\n\n* feat(gui): Home, Doctor and Settings follow the demo\n\nHome: Play checks show on the page (warnings with Play anyway, failed checks with Check again and a fix), Play and Stop live in the top bar only, rows and wording as in the demo, a failed launch says Play stopped. Doctor: no intro text, the demo's group names, no loose progress bar. Settings: Changes save as you go, icon buttons, long paths elided instead of overlapping their label.\n\n* feat(gui): Doctor header shows its summary in its own tone\n\n* feat(gui): Home keeps the Toolbox storage row and shows the Engine row\n\n* test(gui): the shell and Home tests accept the Engine row beside the top bar's",
          "timestamp": "2026-11-30T01:34:43+01:00",
          "tree_id": "38c5139a2771a1b35e0a82ec842c6b12cbcec916",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/13e8776b846ad0beb11a60f2063cc09ff957d95a"
        },
        "date": 1795999016105,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 2.268758,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 10.319336,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 45.273683000000005,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 5.036177,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 9.387767,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "e525628a49bcec5177f3fccf7bb51f4eb1fe962f",
          "message": "feat(gui): Load order header parts and search bar, TTW failed step (#805)\n\n* feat(gui): Load order header parts and search bar, TTW failed step\n\n* test(gui): the Load order header counts are separate parts",
          "timestamp": "2026-11-30T01:37:06+01:00",
          "tree_id": "87c8a12d7255c2fb94c336f5ffb7413d3efd55f3",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/e525628a49bcec5177f3fccf7bb51f4eb1fe962f"
        },
        "date": 1795999130468,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.614508,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 7.419023999999999,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 29.796984,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 4.307501,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 6.6546829999999995,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "271135ad2f58fc5d9c53badfef98a119af066d7c",
          "message": "feat(gui): the Test tab follows the demo: fold buttons, shared spacing and search bar, no p99 line (#806)",
          "timestamp": "2026-11-30T01:51:49+01:00",
          "tree_id": "490633d3d2f823d6f7b6522d042e3d03895c322e",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/271135ad2f58fc5d9c53badfef98a119af066d7c"
        },
        "date": 1796000017115,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.6786349999999999,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 7.690379,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 30.834704000000002,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 4.347786,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 7.0974580000000005,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "29139614+renovate[bot]@users.noreply.github.com",
            "name": "renovate[bot]",
            "username": "renovate[bot]"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "c20b9a18f2a2ba923a129f7b4b0e8457590acccd",
          "message": "fix(deps): pin dependencies (#816)\n\nCo-authored-by: renovate[bot] <29139614+renovate[bot]@users.noreply.github.com>",
          "timestamp": "2026-11-30T04:50:53Z",
          "tree_id": "b308a349a1ef1c391b8bd1d5a7c3dddcec443086",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/c20b9a18f2a2ba923a129f7b4b0e8457590acccd"
        },
        "date": 1796014380491,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.7965389999999999,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 8.373441,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 34.125725,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 4.43072,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 8.027666,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "29139614+renovate[bot]@users.noreply.github.com",
            "name": "renovate[bot]",
            "username": "renovate[bot]"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "9ac3e7f61c2bfc2bd5dc65b9c7b511a6d38ce88c",
          "message": "chore(deps): update github actions dependencies (#817)\n\nCo-authored-by: renovate[bot] <29139614+renovate[bot]@users.noreply.github.com>",
          "timestamp": "2026-11-30T04:54:17Z",
          "tree_id": "10091347eb7882b149603e40da0c9aa004133ff0",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/9ac3e7f61c2bfc2bd5dc65b9c7b511a6d38ce88c"
        },
        "date": 1796014578803,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.075858,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 4.610524000000001,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 21.467281,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 1.5074,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 5.066259,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "39ce44b8cfc8574e7e2badf6274c2a89b25a8e35",
          "message": "feat(gui): Load order and TTW leave NOT_CONVERTED (#809)\n\n* feat(gui): Load order header parts and search bar, TTW failed step\n\n* test(gui): the Load order header counts are separate parts\n\n* feat(gui): Load order and TTW pass the layout measure and leave the list",
          "timestamp": "2026-11-30T09:24:03+01:00",
          "tree_id": "538a3fb255ef2ff88965f8fdf3a3b85fb7cdaced",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/39ce44b8cfc8574e7e2badf6274c2a89b25a8e35"
        },
        "date": 1796027198322,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 2.337167,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 10.666373,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 46.790771,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 5.11627,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 11.722816,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "c8006efcdf47f89775cb5b351e227471ef417aca",
          "message": "docs(adr): 0025 saved versions of a profile (#812)\n\n* docs(adr): 0025 a version is a saved snapshot of a profile, made only when the player saves\n\n* docs(adr): 0025 accepted, with the owner's five choices",
          "timestamp": "2026-11-30T09:39:55+01:00",
          "tree_id": "e45ec7aee45e002e907939d3fa47342c96777b71",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/c8006efcdf47f89775cb5b351e227471ef417aca"
        },
        "date": 1796028141423,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.419059,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 6.24751,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 28.771083,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 2.105905,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 7.60973,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "5ae369057689e392835cf2a829378d09191006cd",
          "message": "fix(gui): icons join round without spikes, Cancel is the ghost button, pictures for the profile dialogs and the brand mark (#808)",
          "timestamp": "2026-11-30T08:46:09Z",
          "tree_id": "3a500ccb2db38cf018c8bf402aaeb4f16aa99368",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/5ae369057689e392835cf2a829378d09191006cd"
        },
        "date": 1796028526819,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 2.3056330000000003,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 10.453985000000001,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 45.624038999999996,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 5.110178,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 9.113356,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "bc6cb134da3530766c3f9219e00ad6750e2324fa",
          "message": "feat(gui): the Mod lists tab: choose a list, see its plan, install it (#815)\n\n* feat(gui): the Mod lists tab: choose a list, see its plan, install it and pick up what you download\n\n* fix(cli): the watch output sink needs no mut; format the watch tests",
          "timestamp": "2026-11-30T09:52:03+01:00",
          "tree_id": "f36c1b66602bba16a92ecb762f4aa1f7ea8e4783",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/bc6cb134da3530766c3f9219e00ad6750e2324fa"
        },
        "date": 1796028832527,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.621749,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 7.4396059999999995,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 29.557209,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 4.134955,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 6.705858,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "290081373+jorisjonkers-dev-agents[bot]@users.noreply.github.com",
            "name": "jorisjonkers-dev-agents[bot]",
            "username": "jorisjonkers-dev-agents[bot]"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "23b6a57ca09ee765d37b32726967bbed0c67b8aa",
          "message": "chore(deps): bump nvmod to 0.22.0 (#818)\n\nCo-authored-by: jorisjonkers-dev-agents[bot] <290081373+jorisjonkers-dev-agents[bot]@users.noreply.github.com>",
          "timestamp": "2026-11-30T09:26:48Z",
          "tree_id": "d55ae75e7253ba4c44ed5cbf07c2af3d5e7ab0d6",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/23b6a57ca09ee765d37b32726967bbed0c67b8aa"
        },
        "date": 1796030910068,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.836984,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 8.706148,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 33.999268,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 3.971682,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 6.223555,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "86bfd927d30df567b07eb3814118d14d37a38cfe",
          "message": "feat(gui): Mods generated LOD card, big install pictures, delete profiles, shared toolbar (#810)\n\n* feat(gui): Mods generated LOD card, big install pictures, delete profiles and the shared toolbar\n\n* test(gui): the layout measure counts open rows and leaves out dialogs and what is below the window\n\n* fix(gui): the full size picture opens the default picture, the install options fit the smallest window, the header leaves out the generated LOD card\n\n* test(gui): doctor and mods leave NOT_CONVERTED\n\n* test(gui): the layout measure leaves out dialogs and what an open row holds; the picture click is repeated until it opens\n\n* test(gui): the install picture tests accept the picture the pointer rests on\n\n* fix(gui): the Mods tab strip keeps wrapping under 560 points and uses the shared tab strip above",
          "timestamp": "2026-11-30T10:35:57+01:00",
          "tree_id": "ce4861c00c48f24b03a2c22bf8804752edfc6ade",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/86bfd927d30df567b07eb3814118d14d37a38cfe"
        },
        "date": 1796031469300,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.952044,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 8.952845,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 35.77015,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 4.124267,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 6.641661,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "00285cfe286aa0fc419a0012b83aa361127262c8",
          "message": "chore(deps): bump nvmod to 0.22.0 (#819)",
          "timestamp": "2026-11-30T10:42:11+01:00",
          "tree_id": "ce4861c00c48f24b03a2c22bf8804752edfc6ade",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/00285cfe286aa0fc419a0012b83aa361127262c8"
        },
        "date": 1796031850614,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.197708,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 5.363797,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 24.248758,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 1.500105,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 5.098791,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "d11d0eedbc76bbf2b5a53c8c08bd8126c6593605",
          "message": "docs(adr): 0026 the engine updates on its own and works with any launcher (#820)\n\n* docs(adr): 0026 the engine updates on its own and works with any launcher (proposed)\n\nDecides an engine program with a contract that only grows, an engine update independent\nof the launcher with the built-in engine as fallback, and one way to show every part's version.\nNotes on ADR-0005, 0011, 0016, 0017, 0018 and 0020 say which parts it replaces.\n\n* docs(adr): 0026 accepted, the owner's decisions made\n\nStatus accepted on 2026-11-30. Stable offers only engines the Toolbox tested (engines.toml), Rolling the\nnewest, dev and preview builds Rolling only. The channel is a setting.",
          "timestamp": "2026-11-30T11:21:55+01:00",
          "tree_id": "bd4765a5dec971be84521bc0ba0c5287772735f4",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/d11d0eedbc76bbf2b5a53c8c08bd8126c6593605"
        },
        "date": 1796034221070,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.9248189999999998,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 8.890211,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 35.340035,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 4.195602,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 6.753973,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "667ebfaa4688bf2bdf642d9820de71186d028d0c",
          "message": "fix(site): fetch playwright-core from the public npm registry (#824)",
          "timestamp": "2026-11-30T11:24:27+01:00",
          "tree_id": "828e02e825ea10e551a53afc5a33dd82b65cb08b",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/667ebfaa4688bf2bdf642d9820de71186d028d0c"
        },
        "date": 1796034410777,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 2.799337,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 13.234686,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 55.79674,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 5.201359,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 9.596477,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "3ed45f9f2b7e88b79276d96a084faccd1fe50371",
          "message": "feat(demo): LOD settings Advanced card, Undo restore, plan counts and Nexus states as the app has them (#822)\n\nLOD settings gets the folded Advanced settings card (warning, one-time lock, per-level terrain settings,\ngit folder switch) and Undo restore after Restore defaults replaces Undo last change. The plan's four\ncounts no longer count a mod the list switches off as to download. Settings Nexus shows refused and\noffline as Not checked with the reason, and Save in a file without a keyring.",
          "timestamp": "2026-11-30T11:27:27+01:00",
          "tree_id": "f8fcbbb222eb948ed769513ef4195ec3ae38fb7b",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/3ed45f9f2b7e88b79276d96a084faccd1fe50371"
        },
        "date": 1796034591054,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.569107,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 7.125224,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 31.774743,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 2.076701,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 7.161055,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "d5e724e6fae8c9e46b510e8c40db490e521c42c3",
          "message": "feat(versions): raul versions list, save, update, discard and revert (#821)\n\n* chore(deps): bump nvmod to 0.22.0\n\n* feat(versions): raul versions list, save, update, discard and revert, with saved snapshots (ADR-0025)\n\n* test(versions): allow the versions command test to run the built binary",
          "timestamp": "2026-11-30T11:42:22+01:00",
          "tree_id": "d02b640fd9a40cc8339ab5d50a217cb6447fb476",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/d5e724e6fae8c9e46b510e8c40db490e521c42c3"
        },
        "date": 1796035464522,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.177483,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 5.313509,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 24.226135,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 1.490359,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 5.046842,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "e7d8a523666b68129732b1d90d7d7f7522010639",
          "message": "feat(gui): the delete dialog counts the saved versions that hold the mod (#825)\n\n* chore(deps): bump nvmod to 0.22.0\n\n* feat(versions): raul versions list, save, update, discard and revert, with saved snapshots (ADR-0025)\n\n* test(versions): allow the versions command test to run the built binary\n\n* feat(gui): the delete dialog says how many saved versions of each profile hold the mod",
          "timestamp": "2026-11-30T11:47:14+01:00",
          "tree_id": "05f14293f809780595f37c975c11a4b7ab053104",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/e7d8a523666b68129732b1d90d7d7f7522010639"
        },
        "date": 1796035759042,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 2.2603139999999997,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 10.575882,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 43.067171,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 5.110734,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 7.41315,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "fb51238c31688a3f8998755975cdfa2da92c5e5a",
          "message": "feat(demo): System shows every part's version and how it updates; the engine updates on its own (#823)\n\n* feat(demo): System shows every part's version and how it updates, and the engine updates on its own\n\nEach part says Updates with the Toolbox or Updates on its own. The Engine has its own Update and Go back,\nand Settings has the engine channel (Stable: engines the Toolbox tested, Rolling: the newest, dev builds\nincluded). Planned, ADR-0026.\n\n* docs(design): list the System and engine channel screenshots\n\n* docs(design): the System and engine screenshots are 160 to 164\n\nThe LOD settings pictures of the catch-up pull request keep 155 to 159.",
          "timestamp": "2026-11-30T11:51:52+01:00",
          "tree_id": "ded989d95f7d64681185ce8e42667eeddcca1ff2",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/fb51238c31688a3f8998755975cdfa2da92c5e5a"
        },
        "date": 1796036052599,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.220053,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 5.440895,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 25.242596,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 1.542903,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 5.8276650000000005,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "290081373+jorisjonkers-dev-agents[bot]@users.noreply.github.com",
            "name": "jorisjonkers-dev-agents[bot]",
            "username": "jorisjonkers-dev-agents[bot]"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "4c75d0fe58f3a30de21dc0e39b74fbad938ee482",
          "message": "chore(main): release 0.9.0 (#677)\n\nCo-authored-by: jorisjonkers-dev-agents[bot] <290081373+jorisjonkers-dev-agents[bot]@users.noreply.github.com>",
          "timestamp": "2026-11-30T16:43:44+01:00",
          "tree_id": "d0a46710eedefb707aef42aacc4b8cfe545eb0d0",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/4c75d0fe58f3a30de21dc0e39b74fbad938ee482"
        },
        "date": 1796053577569,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 2.714267,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 12.65663,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 53.346034,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 5.192918000000001,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 9.019658,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "454b113385161939f31e9de01b2a3469343140fa",
          "message": "feat(design): the redesigned demo as the design standard, with tests, pictures and specs (#826)\n\n* feat(design): Mods sidebar group with Installed and Collections pages\n\n* feat(design): Benchmarks, Stability tests, Versions and Side by side become pages\n\n* feat(design): automatic Nexus downloads are shown as working, no planned wording\n\n* feat(design): add a collection from a Nexus link into a new profile, with download, install, sort and LOD\n\n* feat(design): by-hand collection downloads continue by themselves, benchmark points name their profile and version and open it\n\n* feat(design): the engine, TTW with its DLCs and the generated LOD look like groups; LOD page manages them in Installed\n\n* feat(design): Side by side compares profiles and versions; TTW DLC switches follow into the load order\n\n* feat(design): one search field component with the shaded pill; pictures are taken per version\n\n* feat(design): Game settings page with the game's INI files as controls or as text\n\n* fix(design): Side by side fits the window, pickers wrap under the caption\n\n* fix(design): profile and Play only in the top bar\n\n* feat(design): System page with Update all, the Toolbox and its parts in one row, the engine in its own\n\n* feat(design): Game settings options as single-line rows with details; INI files split into game and mod files\n\n* fix(design): no INI source lines outside the INI files, no profile label on Home\n\n* feat(design): Game settings: one switch, Set by hand in the INI, with jumps between option and line\n\n* fix(design): Game settings wording: edit in the INI file instead, open in INI, go back to the slider\n\n* feat(design): short changes bar, profile and version terms made consistent, alignment fixes\n\n* fix(design): Side by side fits the window with menus above the pictures; updates list only the Toolbox and engine\n\n* fix(design): say LOOT sorting rules instead of masterlist\n\n* feat(design): one path helper: right-aligned, cut at the start, full path in the tooltip\n\n* feat(design): match mouse sensitivity from another shooter in Game settings controls\n\n* fix(design): Create new version in the changes bar and its dialog\n\n* fix(design): changes bar text and even padding\n\n* fix(design): changes bar centred alone, left of the action bar otherwise\n\n* fix(design): floating bars sit closer to the bottom\n\n* fix(design): floating bars 2px above the status bar, with a demo flag to sit on it\n\n* feat(design): built LODs remember their inputs and are reused; version sizes; delete profile and version with what goes and what stays\n\n* feat(design): example profiles start with built LODs, one shared\n\n* feat(design): game settings are global with a Save changes bar; display choice\n\n* fix(design): the unsaved settings bar sits bottom right\n\n* feat(design): Borderless window mode\n\n* fix(design): toasts only for background work, errors, off-screen effects and undoable removals\n\n* feat(design): View changes dialog on the changes bar\n\n* fix(design): Take pictures button in empty frames, Import from Nexus in My collections, fresh saved state\n\n* feat(design): changes dialog shows before and after in collapsible sections; LOD settings belong to versions\n\n* fix(design): changes dialog lists each changed LOD setting with real values\n\n* fix(design): the TTW installer file row matches the Fallout 3 row, with Browse and Find\n\n* fix(design): Find keeps watching Downloads for the TTW file\n\n* feat(design): setup Mods step for collection profiles; Beautiful holds the whole collection\n\n* feat(design): enable mods of a collection for the current profile from its list\n\n* feat(design): say requires, enabled and disabled in the demo's wording\n\n* fix(design): put the tested stable chip after the page subtitle and at the right of profile cards\n\n* fix(design): say enabled in the first version's summary\n\n* wip(design): demo tests, features, stories and docs for the redesign (unfinished)\n\n* fix(design): setup, version and wording fixes found while testing the demo\n\n- other profiles' saved versions include the shared library mods (disabled), so switching shows no changes\n- the Beautiful card says the collection's mod count and no tested stable\n- Finish completes setup the same way for a collection profile; TTW added in setup counts on the Mods step\n- the first LOD is recorded after the Beautiful collection is added, so a copy of it is up to date\n- the collection's mods bring their plugins into Load order\n- both update banners show while the engine update is pending\n- plugin rows say enabled and disabled; Search or go to...; no game settings in version texts; no Game settings saved toast\n\n* fix(design): look plugin files up through an index so the Beautiful profile renders quickly\n\n* test(design): bring the demo tests to the redesigned demo and regenerate its screenshots\n\nEvery script in docs/design/demo/test passes on the approved build. Tests that leaned on the old behaviour check the fixed one\n(a new profile shows no unsaved changes, the Beautiful collection joins the library when it is picked, Collections and Game\nsettings are their own pages). The screenshots are renumbered in one sequence and named by state; the README figure list is\nrebuilt from the files. The scratch walk scripts are removed.\n\n* docs(redesign): bring stories, features and use cases in line with the demo\n\nUse cases are rebuilt from the story ids, so every story is in one. Ids that no longer exist in FUNCTIONALITY and TICKETS point to the\nversions and game settings stories. The wording follows the demo: enabled and disabled, requires, no toast for a saved setting,\nno game settings in version texts. Observation notes of the old tabbed demo are removed.\n\n* test(redesign): walk scripts and pictures for the redesigned demo (in progress)\n\n* docs(design): list the figures in screenshot order\n\n* docs(wiki): cite the Installed page picture by its new name\n\n* fix(site): point the tour and its check at the redesigned demo\n\nThe stability and pictures steps open Stability tests and Side by side, the group and undo steps open Installed, and Reset clears the demo's current storage key.",
          "timestamp": "2026-11-30T17:28:58+01:00",
          "tree_id": "b74a5d72d1eb3d7c4e2b5b3c4861249e95abf163",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/454b113385161939f31e9de01b2a3469343140fa"
        },
        "date": 1796056270387,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 2.238361,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 10.600828,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 43.214413,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 5.205294,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 7.287706,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "5a98d66a9ea78425e61cd4967f4e937d614f1bdd",
          "message": "feat(site): the guided tour covers every page and feature of the redesigned demo (#835)\n\nThirty-three steps in nine groups: setup (including adding TTW and the collection's Mods step), the sidebar groups, Installed (groups, built-in engine, TTW DLC, generated LOD, enable and disable), unsaved changes and versions (sizes, shared LOD, delete), Collections (import, Nexus, enable one, enable all), load order and LOD, Stability tests, Benchmarks, Side by side, Game settings (save, borderless, custom frame rate, INI), updates (check, update all) and Doctor. Each step ticks from the demo's state and the check drives every one.",
          "timestamp": "2026-11-30T17:50:27+01:00",
          "tree_id": "b3caefecf39bcfc84f54c64dbaa3e4044d28e9b0",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/5a98d66a9ea78425e61cd4967f4e937d614f1bdd"
        },
        "date": 1796057564957,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.2017449999999998,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 5.340871,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 24.384556000000003,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 1.508131,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 5.052043,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "2ee1d340201508d1c20b2a703d3fd2a79dcf6dd5",
          "message": "design(demo): the Mods step's skip reads Skip for now, and each wizard step opens at the top (#836)\n\nThe button that leaves the Mods step is Skip for now, the same ghost button as the TTW step, instead of Finish later.\nMoving between wizard steps scrolls to the top, so the step heading, the Nexus key row and the counts show first.\nThe stepper's spacing keeps Done inside its pill.\nPictures 01-17, 95, 160-162, 178 and 179 are refreshed; the specs and wiki use the new label.",
          "timestamp": "2026-11-30T18:00:43+01:00",
          "tree_id": "6c93ccd610c31ef5142d7a256fcb76291ce79df0",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/2ee1d340201508d1c20b2a703d3fd2a79dcf6dd5"
        },
        "date": 1796058182833,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 2.891628,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 13.791474,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 56.146324,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 6.548977,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 9.429653,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "19ad798fe0b82a811656e57ed58ac28798548384",
          "message": "ci(release): build every system in parallel, verify Component packages from ghcr.io, and publish the release only when complete (#839)\n\nThe release is now a draft until every installer, PARTS.json, SHA256SUMS, the SBOM and provenance are attached and\nchecked. Linux and Windows no longer wait for the macOS halves; macOS packages as soon as its halves are built. A new\ncomponents job pulls every Component's ghcr.io package for Linux, Windows and macOS by digest, checks the archive\nagainst its manifest and verifies its provenance attestation, and records the set in PARTS.json. The download page\nskips a published release without installers.",
          "timestamp": "2026-11-30T18:21:29+01:00",
          "tree_id": "1d454444e7ae2e4aa2f63502205a5879081dc85f",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/19ad798fe0b82a811656e57ed58ac28798548384"
        },
        "date": 1796059424307,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.370818,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 6.0990269999999995,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 27.639509999999998,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 1.765609,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 6.182502,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "5c3ce30f7a633a0a911d0ac526bec347f60c66d8",
          "message": "feat(gui): the sidebar has the Play, Mods and System groups of the demo (#831)\n\n* feat(gui): the sidebar has the Play, Mods and System groups of the demo\n\nHome is alone under Play. Installed, Load order and LOD sit under Mods, and System, Doctor and Settings under System.\nThe Mods page is listed as Installed.\n\n* test(gui): the Mods tests find their labels past the sidebar's Installed entry\n\nThe sidebar lists the Mods page as Installed, so a label query for Installed or Mods now\nalso matches the sidebar entry. The tests count or look up the Home row and the Mods\nrow by their label role, and the banner test counts the sidebar entry by its page title.\n\n* test(gui): the install-day checks count the Installed labels\n\nThe Mods page heading and the sidebar entry both read Installed, so a test that looks for the word cannot tell the install day from them. The two install-day checks now compare the number of Installed labels before and after the detail opens.",
          "timestamp": "2026-11-30T17:32:00Z",
          "tree_id": "bd922e90aafdb21b0b2e13b85a1b4ea72c402208",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/5c3ce30f7a633a0a911d0ac526bec347f60c66d8"
        },
        "date": 1796060038435,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.1843249999999999,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 5.327324,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 24.535636,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 1.493417,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 4.980609,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "1e00fba6716e5dbd57fd510cb2b79fd39c329a35",
          "message": "feat(gui): Installed page wording as in the demo (#830)\n\n* feat(gui): Installed page wording as in the demo: Enabled, Disabled, Search mods\n\n* fix(gui): the filter pill squeezes its padding in a narrow window instead of leaving it\n\n* fix(gui): count the filter cells without a lossy cast",
          "timestamp": "2026-11-30T17:36:37Z",
          "tree_id": "2f9f29d3a6126c583cbc02377d6178992a6cd236",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/1e00fba6716e5dbd57fd510cb2b79fd39c329a35"
        },
        "date": 1796060351960,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 2.7208229999999998,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 12.790941,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 54.53805,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 5.192673,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 9.088361999999998,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "251bff29f90d8ce5a472b9118803369944d58ae7",
          "message": "feat(gui): stability test wording and cells as in the demo (#838)\n\n* feat(gui): stability test wording and cells as in the demo\n\nStage line reads \"Loading cells · N of M\", a passed result reads \"N cells, N min, N hitches\",\nthe known stable list is \"Known stable versions\" and the card says \"This version passed a\nstability test.\" / \"This version has no passed test yet.\", as in the demo (F-TEST-01, F-TEST-02).\nPlaces stay at the engine's count; the demo's 40 places is open for the owner.\n\n* style(gui): format the stability fixtures",
          "timestamp": "2026-11-30T18:18:22Z",
          "tree_id": "ec13867b95a61b03f0a6f08aef2598747d3e3905",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/251bff29f90d8ce5a472b9118803369944d58ae7"
        },
        "date": 1796062835881,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 2.254414,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 10.504833,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 43.415166,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 5.074096,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 7.590454,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "be0713c1d1b8c12cd8875e31a8268c5627540c75",
          "message": "test(gui): open the Mod lists tab through the Installed entry of the sidebar (#844)",
          "timestamp": "2026-11-30T20:04:54+01:00",
          "tree_id": "4bcd8833f1128bb272da63fa623188775edf7d6b",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/be0713c1d1b8c12cd8875e31a8268c5627540c75"
        },
        "date": 1796065624808,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 2.260367,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 10.665467,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 44.468618,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 5.205713,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 7.726160999999999,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "561130532b2a51cf4903257bfe2d21627f759936",
          "message": "feat(nexus): download queue with md5 and size checks, and modlist fill (#843)\n\n* docs(adr): 0027 Nexus collections are imported by link and planned like mod lists (proposed)\n\n* feat(nexus): the key check says checked, refused or offline\n\nA refused key forgets the remembered account and keeps the key to replace;\nan unreachable Nexus keeps both. The status document carries the result.\n\n* Revert \"feat(nexus): the key check says checked, refused or offline\"\n\nThis reverts commit 58e8e28917192db155c5de3b67e5aff449f71622.\n\n* feat(nexus): download queue with md5 and size checks, and modlist fill\n\n* feat(nexus): download queue with md5 and size checks, and modlist fill\n\nThe Nexus download queue fetches a Mod list's files for a Premium account, checks each\nfile's size and md5 against what Nexus gives, retries a damaged file with a fresh link\n(three attempts), and stops with a plain reason when Premium has ended or Nexus asks to\nslow down. Files already in place and intact are not fetched again, so a stopped run\nresumes by running again. A free account gets the page of each file for a hand download.\n\nraul modlist fill <list> plans what the Profile lacks, fetches it through the queue (or\nnames each page without a key), then installs the list in order with modlist install.\n\n* feat(modlist): modlist fill --json prints one document\n\nThe fill's text lines are not written with --json. One document is printed at the end: what is in place, what a person\nfetches by hand with each page, what failed, why a run stopped, and the install's own document. This is the form\nthe GUI reads for its Mod list step, as modlist install --json already is.\n\n* chore: remove a coverage profile written into the crate folder",
          "timestamp": "2026-11-30T20:22:27+01:00",
          "tree_id": "b6e89d7e227e34fdb7aceb7e87a0546dcefc97fe",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/561130532b2a51cf4903257bfe2d21627f759936"
        },
        "date": 1796066701512,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 2.703633,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 12.686365,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 53.605332,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 5.115608,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 8.914992,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "0d503b9005b99077972fb7285448d7a01af96849",
          "message": "feat(nexus): the key check says checked, refused or offline (#833)\n\n* feat(nexus): the key check says checked, refused or offline\n\nA refused key forgets the remembered account and keeps the key to replace;\nan unreachable Nexus keeps both. The status document carries the result.\n\n* fix(nexus): fixture status sets the new check field and rustfmt layout",
          "timestamp": "2026-11-30T19:34:02Z",
          "tree_id": "ebd619a427ac41021687c3acfe117c0421197d38",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/0d503b9005b99077972fb7285448d7a01af96849"
        },
        "date": 1796067360736,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 2.012027,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 9.525449,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 37.230589,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 4.30598,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 6.742007,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "7d29c743146c9beaf439125807ed42f6c847a9e2",
          "message": "feat(gui): Stability tests is its own page under Play (#845)\n\n* feat(gui): stability test wording and cells as in the demo\n\nStage line reads \"Loading cells · N of M\", a passed result reads \"N cells, N min, N hitches\",\nthe known stable list is \"Known stable versions\" and the card says \"This version passed a\nstability test.\" / \"This version has no passed test yet.\", as in the demo (F-TEST-01, F-TEST-02).\nPlaces stay at the engine's count; the demo's 40 places is open for the owner.\n\n* feat(gui): Stability tests is its own page under Play\n\n* fix(gui): the stability tests page is the one place the tests run and log\n\n* fix(gui): the stability tests page holds the forget and header pill of the demo; tests follow it\n\n* style(gui): format and clippy fixes for the stability page",
          "timestamp": "2026-11-30T20:39:41+01:00",
          "tree_id": "d19400ad912b228ff4e88d8712d19ee64121573a",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/7d29c743146c9beaf439125807ed42f6c847a9e2"
        },
        "date": 1796067735187,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 2.722461,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 12.764111999999999,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 53.572465,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 5.196768,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 9.056039,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "e8777aecbdaf2673726c0191ef1cd283523a44af",
          "message": "fix: a TTW build and a collection install no longer need a profile to exist (#842)\n\n* fix: a TTW build and a collection install no longer need a profile to exist\n\nThe window's profiles were never made in the Instance, so every profile-scoped job\nrefused with \"the Instance has no profile yet\" even after a profile was created in\nthe menu. The window now keeps its profiles in the Instance: a profile made,\nduplicated, renamed or deleted in the menu is made, copied, renamed or deleted in\nthe Instance too, and a window whose profiles the Instance lacks gets them when the\nInstance is seen. Every profile-scoped command the window starts names the active\nprofile with --profile, so it never falls back to a profile the Instance does not\nhave.\n\nTTW builds without a profile. With none to enable the Mod in, it is placed in the\nInstance's mods folder and reported as not yet in a profile; with one, it is enabled\nthere as before.\n\n`raul modlist install` creates the profile a collection goes onto (named after the\ncollection or --profile) when the Instance has none. A collection that builds TTW is\nrefused, before anything is made, with \"This collection requires Tale of Two\nWastelands. Add TTW first.\" only when TTW is not in the Instance. When it is there but\nthe profile does not list it, it is adopted into the profile.\n\n* fix: keep the lint and the GUI suite green with the profile backing\n\nLint: format the collection tests, drop a needless mut, use let-else in place of\nerr().expect(), gate the link test on unix, and collapse a nested if.\n\nA dry run of a collection that needs Tale of Two Wastelands is a preview again:\nonly an install is refused when the Instance lacks the Mod.\n\nThe window names the active profile for the collection install and preview too.\nA rename of the window's profile carries the Instance's profile with it.\n\nTests that asserted the old argv or the old refusal now assert the profile the\nwindow names, and the synthetic Instances that install the bundled collection\nhave the Tale of Two Wastelands Mod it needs.\n\n* test(gui): wait for the sidebar before the Mod lists fixture opens the Mods page\n\nThe window reads its configuration first, so under load the sidebar can be a few frames late.\n\n* style(gui): put the registry test module after the items it tests\n\n* ci: run the checks on the merge with main",
          "timestamp": "2026-11-30T19:58:44Z",
          "tree_id": "90c8136e97d6feeae9a16e9eaf3421bcf3af2448",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/e8777aecbdaf2673726c0191ef1cd283523a44af"
        },
        "date": 1796068866314,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 2.237373,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 10.492844,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 43.231784000000005,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 4.958934,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 7.170443000000001,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "538bdf3e57735a9e53d54cbf15c7ecdbe8471b1f",
          "message": "feat(modlist): modlist fill --dry-run plans without fetching (#849)\n\n* docs(adr): 0027 Nexus collections are imported by link and planned like mod lists (proposed)\n\n* feat(nexus): the key check says checked, refused or offline\n\nA refused key forgets the remembered account and keeps the key to replace;\nan unreachable Nexus keeps both. The status document carries the result.\n\n* Revert \"feat(nexus): the key check says checked, refused or offline\"\n\nThis reverts commit 58e8e28917192db155c5de3b67e5aff449f71622.\n\n* feat(nexus): download queue with md5 and size checks, and modlist fill\n\n* feat(nexus): download queue with md5 and size checks, and modlist fill\n\nThe Nexus download queue fetches a Mod list's files for a Premium account, checks each\nfile's size and md5 against what Nexus gives, retries a damaged file with a fresh link\n(three attempts), and stops with a plain reason when Premium has ended or Nexus asks to\nslow down. Files already in place and intact are not fetched again, so a stopped run\nresumes by running again. A free account gets the page of each file for a hand download.\n\nraul modlist fill <list> plans what the Profile lacks, fetches it through the queue (or\nnames each page without a key), then installs the list in order with modlist install.\n\n* feat(modlist): modlist fill --json prints one document\n\nThe fill's text lines are not written with --json. One document is printed at the end: what is in place, what a person\nfetches by hand with each page, what failed, why a run stopped, and the install's own document. This is the form\nthe GUI reads for its Mod list step, as modlist install --json already is.\n\n* chore: remove a coverage profile written into the crate folder\n\n* feat(modlist): modlist fill --dry-run plans without fetching\n\nWith --dry-run nothing is fetched, and the install runs as modlist install --dry-run. The plan says what a person\nfetches by hand, the same as a run without a key.",
          "timestamp": "2026-11-30T21:19:35+01:00",
          "tree_id": "094428e1b90cbbd8320fb8c63c2de7a511002d2c",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/538bdf3e57735a9e53d54cbf15c7ecdbe8471b1f"
        },
        "date": 1796070089705,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.943129,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 9.237077999999999,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 36.608509999999995,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 4.1706579999999995,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 7.116646,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "3fc5831d98fbf161be73970be8cdae3c015fe19c",
          "message": "feat(gui): the Mod list install fetches what the profile lacks (#846)\n\n* docs(adr): 0027 Nexus collections are imported by link and planned like mod lists (proposed)\n\n* feat(nexus): the key check says checked, refused or offline\n\nA refused key forgets the remembered account and keeps the key to replace;\nan unreachable Nexus keeps both. The status document carries the result.\n\n* Revert \"feat(nexus): the key check says checked, refused or offline\"\n\nThis reverts commit 58e8e28917192db155c5de3b67e5aff449f71622.\n\n* feat(nexus): download queue with md5 and size checks, and modlist fill\n\n* feat(setup): the Mods step for a Mod list, with the Nexus key, Install and Skip for now\n\nSetup has a Mods step between Profile and LOD when the profile is a Mod list. It reads what the list comes to,\nholds Next until the Mods are in or skipped, and lets the player set the Nexus key there (docs/adr/0024).\nSkip for now leaves the Mods for the Mods page; the LOD step then says LOD waits until they are in.\nThe install goes through raul_ui_service::collection_install::install_missing, a stub over the dry-run-backed\nmodlist install until the download-aware install lands.\n\nNot yet compiled or journey-tested: the journey test still expects the install on the Profile step.\n\n* fix(setup): the Mods step's journey and counts follow the fake install\n\nThe journey test passes through the Mods page of a Mod list and installs its two mods there. The fake modlist reports\nthe list ready to install on the dry run and installed after the install run, and the Install count reads zero once\nthe install ran. The step count of the default Beautiful card is out of nine.\n\n* design(demo): the Mods step's skip reads Skip for now, and each wizard step opens at the top\n\nThe button that leaves the Mods step is Skip for now, the same ghost button as the TTW step, instead of Finish later.\nMoving between wizard steps scrolls to the top, so the step heading, the Nexus key row and the counts show first.\nThe stepper's spacing keeps Done inside its pill.\nPictures 01-17, 95, 160-162, 178 and 179 are refreshed; the specs and wiki use the new label.\n\n* style(setup): rustfmt the Mods step and allow the excessive-bools lint on the wizard state\n\nThe Mods step adds a flag to the wizard's state and its saved progress; both are plain flags, so the lint is allowed\nthere rather than split.\n\n* test(setup): the Mods step is in the wizard's flow\n\nA Mod list's profile goes on to its Mods step. The unit tests install the list there, the real-raul walk skips the\nmods and checks that LOD waits for them, and the step count reads nine for the Beautiful card. The stepper's colour\ntest uses a window wide enough for nine names; the bar shows only the current name when they do not fit.\n\n* test(setup): the walk installs the Mod list on its Mods step; the stepper test uses the eight-step wizard\n\nThe walk-through test installs the Beautiful list on the Mods step. The game-found fixture starts from the Empty card,\nwhich the demo's default wizard also shows: eight steps, all names fitting the bar at 1280 wide. The stepper test is\nback at 1280.\n\n* test(setup): the Mods page's failed, reading and installing states and Back past a Mods step\n\nThe changed-line coverage gate counted the Mods page's error and wait messages and the Back path past a step that is not\nthere as unrun. Each gets a test that shows it.\n\n* feat(nexus): download queue with md5 and size checks, and modlist fill\n\nThe Nexus download queue fetches a Mod list's files for a Premium account, checks each\nfile's size and md5 against what Nexus gives, retries a damaged file with a fresh link\n(three attempts), and stops with a plain reason when Premium has ended or Nexus asks to\nslow down. Files already in place and intact are not fetched again, so a stopped run\nresumes by running again. A free account gets the page of each file for a hand download.\n\nraul modlist fill <list> plans what the Profile lacks, fetches it through the queue (or\nnames each page without a key), then installs the list in order with modlist install.\n\n* feat(modlist): modlist fill --json prints one document\n\nThe fill's text lines are not written with --json. One document is printed at the end: what is in place, what a person\nfetches by hand with each page, what failed, why a run stopped, and the install's own document. This is the form\nthe GUI reads for its Mod list step, as modlist install --json already is.\n\n* chore: remove a coverage profile written into the crate folder\n\n* feat(gui): the Mod list install fetches what the profile lacks\n\ninstall_missing runs raul modlist fill for the named profile: the files the list wants and the profile lacks are fetched\nfirst (a Premium key downloads them, a Free account is given each page), then the list is installed in order. The\nprofile is always passed, so a run never lands in whichever profile the instance holds. The registry gets the\nmodlist-fill command, and the raul help names it.\n\n* feat(modlist): modlist fill --dry-run plans without fetching\n\nWith --dry-run nothing is fetched, and the install runs as modlist install --dry-run. The plan says what a person\nfetches by hand, the same as a run without a key.\n\n* feat(gui): the Mod list install names its profile and plans with a dry run\n\nThe install step needs a profile: without one the step says to choose one. The dry run of the Mod list step is\nmodlist fill --dry-run, so the registry names the flag, and the raul help lists it. The wizard tests expect the\ninstall to run as modlist fill for the profile.\n\n* test(gui): the fixture's fill of Beautiful is refused without TTW\n\nBeautiful needs Tale of Two Wastelands. The Instance of the registry fixture does not have it, so a fill is refused before\nanything is made, the same as the install. The refusal now says Install TTW first, as the owner's wording has it.",
          "timestamp": "2026-11-30T21:39:21+01:00",
          "tree_id": "8804eaa7afe7bcf9512f154eba88c4407fdf9693",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/3fc5831d98fbf161be73970be8cdae3c015fe19c"
        },
        "date": 1796071279115,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.919654,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 9.149602,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 36.449125,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 4.264006,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 6.76482,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "5bde5019b1a5d69e261202fb104cb15de8a94cd4",
          "message": "feat(demo): Mods step for every starting profile, one Beautiful card, Discard all restores the profile (#847)\n\n* demo: the Mods step for every starting profile, one Beautiful card, Discard all restores the whole profile\n\n- Vanilla+, Beautiful, Hardcore and an imported collection get the Mods step after Profile and before LOD. Vanilla+ and Hardcore install their own mods; Beautiful installs the Beautiful collection. Their mods are taken out while setup runs and come back if another start is picked. Empty and MO2 imports skip the step.\n- The Beautiful profile card and the Beautiful list card are one card: the Beautiful collection.\n- The setup stepper has no Welcome node. Each step has its name under its node; the numbers and \"step N of M\" count the visible steps only, and M changes with the Mods step.\n- Discard all in View changes puts the whole profile back to the version: groups (names, order, deleted groups), group membership, mods added or removed since the version, enabled state, plugins, TTW and LOD. A removed mod comes back from its kept archive. Each line's undo button restores that line only. A line that cannot be restored says so in the dialog.\n- Tests: new test/discard.js makes one change of every kind, undoes one line, then Discard all, and asserts no changes and no bar. Other suites updated for the new step and card. Pictures regenerated from one run.\n\nChecked by running every demo test file on the built index.html, and by looking at each setup step at 1024 and 1280 wide.\n\n* docs(wiki): cite the renumbered demo pictures\n\n* demo, site and specs: installed, not added, for mods and TTW\n\nMods and TTW are installed, not added. The demo's buttons, banners, row tags, change lines and toasts say Install TTW, TTW installed, Not installed, Mods installed and install it later; collections are still imported, and 'Add from Nexus' stays. The guided tour's setup steps follow the new flow: one Beautiful card, and the Mods step for every profile with mods (Vanilla+, Beautiful, Hardcore, an imported collection). The site checks drive Hardcore's mods through the Mods step and disable a collection mod before its enable steps. Specs, stories, the wiki and the redesign scripts use the same words.\n\nChecked with every demo test file on the built index.html and the site check (only the three live download checks depend on release data).",
          "timestamp": "2026-11-30T21:48:30+01:00",
          "tree_id": "da374492fc9b7fefae9557a20cf4b2b7a0c2e0fb",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/5bde5019b1a5d69e261202fb104cb15de8a94cd4"
        },
        "date": 1796071881885,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 2.792427,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 13.318906,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 56.430987,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 5.560782000000001,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 10.483829,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "43dbe7dff50c4c0b436f18c5a9ca069b442dba2e",
          "message": "design(demo): the Mods step counts the mods missing, not the mods to go (#850)",
          "timestamp": "2026-11-30T22:16:35+01:00",
          "tree_id": "ab728a993fbc7a6e6feb053fc75605eb3b41fc20",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/43dbe7dff50c4c0b436f18c5a9ca069b442dba2e"
        },
        "date": 1796073518036,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.978399,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 9.412927999999999,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 37.71252,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 4.271103,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 6.726864,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "032c1196b20e3ed564688341fd51fb9aabcc5eb7",
          "message": "design(gui): the collections wording follows the demo (#852)\n\nThe Mod lists tab is the Collections page in the demo: My collections, requires TTW\nwith an Install TTW button, Disabled instead of Off and Switched off, Premium downloads\nautomatically in the Nexus key card, and no planned text.\n\nChecked by the mod_lists integration test and the unit tests of the page, fmt and clippy.",
          "timestamp": "2026-11-30T22:49:47+01:00",
          "tree_id": "09a89547a67d4d6be9f9d9fc2b14f3282dbdf0d0",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/032c1196b20e3ed564688341fd51fb9aabcc5eb7"
        },
        "date": 1796075538948,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 2.689983,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 12.613587,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 53.239898000000004,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 4.797664,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 8.867949999999999,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "f3c1309dce59f7e42faa05b9338670aa241ee32e",
          "message": "feat(gui): the changes bar and View changes dialog follow the demo (ADR-0025) (#851)\n\n* feat(gui): the changes bar and View changes dialog (ADR-0025)\n\n* feat(gui): the changes bar and View changes dialog follow the demo (ADR-0025)\n\n* refactor(gui): split the changes diff into section helpers; satisfy clippy\n\n* test(gui): keep the open changes dialogs out of the page layout check\n\nThe end-of-page rule measures the page's blocks. With the changes dialog open\nover the Installed page, the dialog's own buttons were read as page content,\nso the check saw blocks under the action bar that the page does not have.\nThe two dialog fixtures move to dialog_fixtures(), which the pictures example\nand the changes tests still draw; the page fixtures keep only the bar.",
          "timestamp": "2026-11-30T23:36:06+01:00",
          "tree_id": "45a2b6d442acd0c0b7a7d11d6638a4aa29de2936",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/f3c1309dce59f7e42faa05b9338670aa241ee32e"
        },
        "date": 1796078302668,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 2.2917940000000003,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 10.923396,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 44.416000999999994,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 5.189017,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 7.8256939999999995,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "239d961e8107b8c97e683ca79a0e21a4b7e58b26",
          "message": "fix(gui): the shell follows the demo's badges and toasts, and the pictures show the Nexus card (#856)\n\n- The LOD sidebar badge shows only when the LOD was never built or is out of date. A build in progress\n  shows none, as in the demo.\n- Switching, creating, duplicating and renaming a profile show no toast; the demo shows one only for a\n  removal, a failure or a finished job.\n- The pictures example scrolls Settings to the Nexus Mods section for the Nexus states, so they show the\n  key card instead of only the top of the page.\n\nChecked with fmt, clippy with -D warnings, and the shell, LOD, overlay and picture tests.",
          "timestamp": "2026-11-30T23:42:15+01:00",
          "tree_id": "b8f5b15c7b7fd6cc5a905fd8c8f90b68c41aa762",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/239d961e8107b8c97e683ca79a0e21a4b7e58b26"
        },
        "date": 1796078649743,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.184888,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 5.375712,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 24.711704,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 1.5132489999999998,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 4.980032,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "e9027538be09a54a1c965b3161a415212330ee2a",
          "message": "feat(gui): the Doctor follows the demo (#858)\n\n* feat(gui): the Doctor follows the demo: its four groups, the Game files and Script extenders checks, the demo's words and fixes\n\nThe Doctor lists the checks of raul_core::checks in the demo's groups. Game files and Script extenders are new checks\nwith their own facts, the Engine and Toolbox show their versions, and the sidebar badge counts only what the Doctor\nlists. The pictures example draws at 1280 by 720, the size of the demo's pictures.\n\n* test(gui): the Doctor's storage fix is named Free up space, as the demo names it",
          "timestamp": "2026-12-01T00:30:19+01:00",
          "tree_id": "fc0a99383373cd7777cb438b533b9a7fe570a876",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/e9027538be09a54a1c965b3161a415212330ee2a"
        },
        "date": 1796081519625,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.824523,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 8.606262,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 34.073485,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 4.022882999999999,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 6.2450969999999995,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "23daa70183ff8e2694c71369364474b41806234d",
          "message": "feat(gui): the Versions page lists the Profile's saved versions (ADR-0025) (#855)\n\n* feat(gui): the Versions page lists the Profile's saved versions (ADR-0025)\n\nThe Versions page moves out of Installed into the Mods group. It lists the\nsaved versions of the active Profile, newest first, with the one the Profile\nis on marked Current and each version's size on disk. Revert and Use this\nversion go back to a version, Delete version removes one the Profile is not\non, and Create new version, Save to current and Discard all handle changes\nsince the current version. Revert and Delete ask first and say what goes.\n\n`raul versions` gains `delete <version>`, and `list` reports each snapshot's\nsize. The page runs these commands as jobs of the shell.\n\nNot in this change: the changes bar and the View changes dialog (see the\nchanges-bar change), the stability tags, and sharing of generated LOD between\nversions (ADR-0028).\n\nChecked: core and CLI versions tests, the GUI model and service tests (the\nregistry parity test passes with the new commands), clippy with -D warnings.\n\n* feat(gui): the Versions timeline shows stability, what each version holds, and the changes mod by mod\n\n* feat(gui): the changes bar asks raul versions for save, discard and new versions; the timeline shows stability and what each version holds",
          "timestamp": "2026-12-01T01:05:07+01:00",
          "tree_id": "d4e33cffbaa58962d9d62f39e209f19d5e89144a",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/23daa70183ff8e2694c71369364474b41806234d"
        },
        "date": 1796083630806,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.216927,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 5.397475,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 24.84481,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 1.491207,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 5.2718,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "306f89fb375e16d688ada3b03e859909d4123eae",
          "message": "feat(gui): the System page shows the engine, builds, LOOT rules and What's new (#860)\n\n* feat(gui): the System page shows the engine, its builds, the LOOT rules and What's new\n\nThe page shows one merged Toolbox row, Update all (download, then install), the engine row with its update, the engine builds card, the LOOT rules card and the Toolbox's change list. The parts the page reads and changes sit behind a Parts trait in raul-ui-service: Unavailable answers every call in this build, FakeParts answers from the demo's data for the screens and tests. The engine row, builds, LOOT rules and What's new are backed by fakes until the real source lands.\n\n* feat(gui): the System page shows Never updated for the LOOT rules and the engine's What's new\n\nThe LOOT rules say Never updated when they have never been updated. The engine's update card lists what the update adds, one line each, from the Parts source.\n\n* feat(gui): the System page folds each part's change list under its row\n\nThe Toolbox and engine rows are fold rows, so an open change list sits inside its row like the demo's, and the\nshared row spacing holds between the parts. Long change lines wrap instead of reaching past the window. The\nup-to-date fixture has no engine update out, so it announces none. Tests press the part's row button.",
          "timestamp": "2026-12-01T02:12:50+01:00",
          "tree_id": "1b1dc5904309da9b509a4a6fdf38a03f848a46a2",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/306f89fb375e16d688ada3b03e859909d4123eae"
        },
        "date": 1796087716877,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 2.892224,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 13.632329,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 56.039906,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 6.380938,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 9.476679,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "19fbca0d6f54d137643d5a52e8f3443ac97b584a",
          "message": "feat(gui): the Installed page as the demo draws it (#854)\n\n* feat(gui): the Installed page as the demo draws it\n\nThe Installed page has no tabs. The engine's Mods, the generated LOD and Tale of Two Wastelands are groups in the\ndemo's order, ahead of the player's groups. Tale of Two Wastelands lists its five Fallout 3 DLC and the two Mods\nalways on with it, and when it is not installed it offers Install TTW. The Profile chip is not repeated in the\npage header, the filter reads Enabled and Disabled, and the Mod lists and the benchmark stay reachable from the\nbar until Collections and Benchmarks have pages of their own. Mods put in a profile are described as installed,\nnot added.\n\nChecked with the picture harness at 1280 by 720 against the demo pictures, and with the workspace tests.\n\n* fix(gui): keep the collections wording of main on the Mod lists stub\n\n* feat(gui): removing a Mod shows a toast with Undo that restores it\n\n* refactor(gui): the Installed page splits its TTW card and tests the removal in one helper\n\nClippy with -D warnings: drop the Versions tab branch that main no longer has, drop an unused constant,\ndrop an unused .inner, split ttw_card into its parts, and move the removal steps of the Mods test into a helper.\n\n* test(gui): the Versions test draws a frame before it waits for the job the click started\n\nOn Windows the job finished after the assertions ran, so the recorder was empty. Main's Windows gui job fails the same way.",
          "timestamp": "2026-12-01T02:15:24+01:00",
          "tree_id": "f17a9df98930a241ad0d9cf3e8551a7da22af703",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/19fbca0d6f54d137643d5a52e8f3443ac97b584a"
        },
        "date": 1796087879113,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 2.6995069999999997,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 12.622398,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 53.40837,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 5.094111,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 8.936951,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "4232449af4c8ecdaa83cb141804492c84f54ed53",
          "message": "feat(gui): Benchmarks is its own page under Play (#862)\n\nThe benchmark card, its history chart and its Run and Cancel move from the Test your setup tab of the\nMods page to a Benchmarks page under Play, between Home and Stability tests, as in the demo. A point of\nthe chart says on hover which profile the run used and the mods that were on for it. A failed run says\nwhy under the card. The palette's Run the benchmark opens the page and starts the run.\n\nThe Mods bar's Benchmarks button, a stub until the benchmark had a page of its own, becomes Side by side,\nwhich opens the location pictures on the Test your setup tab until their page exists. Number keys open\nthe ten pages of the sidebar, 1 to 9 and 0.",
          "timestamp": "2026-12-01T03:03:02+01:00",
          "tree_id": "2bcd0adc83355b62dfbd3d1d32307e1e512cea6d",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/4232449af4c8ecdaa83cb141804492c84f54ed53"
        },
        "date": 1796090691404,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.971909,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 9.327824,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 36.800249,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 4.19101,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 6.70794,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "fd4a2535174597be18679957f424836b44edeaa9",
          "message": "feat(engine): raul engine status, channel, update and rollback; raul loot rules; What's new per part (#859)\n\n* feat(engine): raul engine status, channel, update and rollback; raul loot rules; What's new per part\n\nThe engine is a program the Toolbox starts and updates by itself (ADR-0026). `raul engine` keeps the engine store in\nthe data folder (one folder per installed engine and a pointer file with the channel, the active and the previous\nengine), installs the newest engine the channel offers (Stable only engines the Toolbox has tested, Rolling the\nnewest), checks the archive against its SHA256SUMS line, asks the unpacked program to describe itself and refuses it\nunless it serves contract major 1 with the required capabilities, then switches the pointer. Go back swaps the\npointer; remove deletes an installed engine that is neither in use nor the one Go back returns to.\n\n`raul loot rules update|status` fetches the pinned LOOT masterlist (checked against its checksum), reads it with\nloot-rs and records when it was updated and how many messages are new. `raul update check` lists each part's\n\"What's new\" from the release body (its `### <part>` sections and bullet lines).\n\nThe window's Parts source reads these commands through the Exec seam (CliParts) and answers with the trait the\nSystem page uses (raul-ui-service parts.rs, the same file as on port-system).\n\n* feat(engine): the Parts report says when LOOT was never updated and what an engine update adds\n\nLootRules.updated_days_ago is an Option (None: never updated) instead of a sentinel. EnginePart gains the update's\nWhat's new lines. `raul engine status --check` reads the offered release's release-manifest.json for its\nrelease_notes; a manifest that cannot be read leaves the offer without notes.\n\n* fix(engine): unpack Windows zips, check the engine on the Instance before switching, refuse changes while the game runs\n\n- engine update unpacks a .zip archive when a release has no .tar.gz (Windows), with the same path checks\n- the engine's own check (engine check --instance) runs on the staged engine, and on an engine already kept, before the pointer switches; a failure keeps the previous engine and says why\n- update, rollback and remove take the Instance lock, so a running game refuses the change; update needs a configured Instance\n- status reports the version of the engine built into the Toolbox (read from nv-rs's release manifest by build.rs), not a label\n- update check lists every release between the running one and the newest, with each one's What's new\n- System page tests for the parts sources, and the fallback of the release notes\n\n* test(parts): compare the recorded calls with an empty list",
          "timestamp": "2026-12-01T03:18:56+01:00",
          "tree_id": "dba138d0bb63b008539001092f8b2957960692e9",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/fd4a2535174597be18679957f424836b44edeaa9"
        },
        "date": 1796091670052,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 2.271939,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 10.751814999999999,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 44.389688,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 5.153327,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 16.394980999999998,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "29139614+renovate[bot]@users.noreply.github.com",
            "name": "renovate[bot]",
            "username": "renovate[bot]"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "8a4e4710a8c83a0caba56c011d55dedcb555bc35",
          "message": "fix(deps): update minor and patch dependencies (#864)\n\nCo-authored-by: renovate[bot] <29139614+renovate[bot]@users.noreply.github.com>",
          "timestamp": "2026-12-01T02:27:43Z",
          "tree_id": "d8b6945f434cf2278532f615d14826e3d9cbdf85",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/8a4e4710a8c83a0caba56c011d55dedcb555bc35"
        },
        "date": 1796092201078,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.8733899999999999,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 8.710845,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 34.503601,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 3.89143,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 6.425209000000001,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "3a75fe9f626eeeb5dc3a00a30be0a40ba383dabb",
          "message": "feat(gui): Collections is its own page under Mods (#853)\n\n* feat(gui): Collections is its own page under Mods\n\nThe Mod lists tab of Installed is the Collections page: its own sidebar entry after Installed, key 4, with the\nheader count (\"N collections\") and the bar of the demo (Import collection…, Add from Nexus…, Export profile…).\nThe page is the ModLists state, which now implements Page; Installed no longer has the tab.\n\n* test(gui): the Collections fixtures are named by their state\n\n* feat(gui): Collections page enables mods, imports, exports and adds from Nexus\n\n- Each present mod of a collection has an enabled switch, and Enable all for the profile enables the installed\n  ones in one change; the header counts what the profile enables.\n- Import collection… opens a Mod list file through the existing modlist commands; Export profile… writes the\n  profile as a Mod list into a folder.\n- Add from Nexus… checks a collection link through raul modlist nexus, then saves it and installs it with\n  modlist fill (into the profile, or a new one with everything enabled), then builds the LOD.\n- modlist fill --json streams one JSON line per event (start, progress, verified, retry, by_hand, failed,\n  paused, stopped, done); the job layer reads them, and the Collections page and the setup Mods step show them.\n- The Collections page no longer follows its lists while another page is open, so the TTW flow issues no\n  list read of its own.\n- Nexus collections are read through the GraphQL endpoint (ADR-0027) with a fake transport in the tests.\n\n* feat(gui): Collections dialogs follow the demo, and import explains what is wrong\n\n- Add from Nexus and Export profile are modals drawn as the app's dialogs are; the export dialog lists what goes\n  in and what stays out, and chooses New Vegas or With TTW and the folder to save into.\n- An imported file that is not a Mod list says which kind of failure it is: not TOML, another schema version, or\n  broken rules.\n- Accessible names on the dialogs' text fields.\n\n* test(gui): the Nexus add dialog checks a link and refuses one that is not a collection\n\nAlso keeps the JSON fill integration test to the streamed events and the done line.\n\n* fix(gui): pages past the ninth have no number key; the group order counts Collections\n\nThe sidebar has ten pages now, and the shell reads number keys 1 to 9, so the tenth page has no key. Keys follow\nPageId::ALL order. The Mods group lists Collections as well as Versions and Load order.\n\n* test(gui): cover the Collections flows and keep the export check platform neutral\n\nThe coverage gate on changed lines needs the add, import and dialog paths, and the export test no longer expects\na Unix path.\n\n* fix(gui): the Installed back button and Benchmarks stay on the Mods page after the merge\n\nThe Test tab's Installed button and the Benchmarks stub went with the Mod lists tab in the merge; both are restored.",
          "timestamp": "2026-12-01T03:47:54+01:00",
          "tree_id": "6950396138aebb9e57ef478d4d2d332bae63f88f",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/3a75fe9f626eeeb5dc3a00a30be0a40ba383dabb"
        },
        "date": 1796093427830,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.629716,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 7.283867,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 32.734592,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 2.164062,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 7.475977,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "a2bba8f9ee3ee7ef195b38393a6b9cbf9dd43809",
          "message": "feat(gui): the Settings page follows the demo (#861)\n\n* feat(gui): the Settings page follows the demo\n\nSettings now has the demo's sections: Game installations, Toolbox storage,\nthe Game settings card, Nexus Mods, Appearance, Updates and Advanced.\n\n- Path fields use the shared Path face, aligned to their end.\n- Updates: the update check reads and sets `raul update auto`, and\n  `raul update auto --json` reads it as JSON. The engine channel row is\n  shown off until the engine's parts source is wired in.\n- Advanced: \"Make a bug report\" opens a dialog that saves the zip through\n  `raul report bug -o <file>`, an alias of `raul support-bundle` that\n  writes at once. About and notices stay in Advanced.\n- \"Start setup again\" uses a secondary button with red text (new\n  ButtonKind::GhostDanger).\n- The Settings header carries no profile chip; the profile picker stays in\n  the top bar.\n- Tests: the scroll-clearance test skips the bug report dialog, which\n  covers the page; the parity and journey tests open the folded sections\n  they reach into.\n\n* fix(gui): clippy and CI fixes for the Settings page\n\n- Profile chip rule moved to a helper, so the shell's content function\n  stays within the line limit.\n- Tests: the bundle test asserts the zip is not empty without assert!;\n  report bug and update auto --json have unit tests, which the\n  changed-line coverage gate needs.\n- The GUI workspace is formatted with its own cargo fmt, as its CI\n  checks it.\n\n* feat(gui): the Settings page reads the engine channel from the parts source\n\nThe channel row reads the parts the System page uses (PartsSource), once\nwhen the page loads, instead of a fixed source that never answers. Fixtures\nshow the demo's data through FakeParts.",
          "timestamp": "2026-12-01T04:07:46+01:00",
          "tree_id": "3cf130f7a7c0550592ff403d8d96d4ebf1977a20",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/a2bba8f9ee3ee7ef195b38393a6b9cbf9dd43809"
        },
        "date": 1796094576621,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.987545,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 9.10449,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 37.450536,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 4.242152,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 7.099098,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "0d60303209037e4ffb687db154a1ef7818e99ce6",
          "message": "feat(gui): Side by side is its own page under Mods (#866)\n\n* feat(gui): Side by side is its own page under Mods\n\nThe location pictures move from the Test your setup tab to a Side by side page under Mods, after LOD, as\nin the demo. The page lists the pictures of every profile and each of its versions, so a picture can be\ncompared with one of another profile or another version, each chosen from a menu. A place is chosen from\na menu with a search, Side by side or Single shows one or two pictures, and the zoom buttons and the\nwheel, drag and double-click act on both. The pictures take the height the window leaves, so the page\nfits without scrolling. A picture its set lacks says so, with Take pictures of this version under the\nwords. Take pictures is the page's button, and a failed run says why under the card.\n\nThe Test your setup tab has nothing left on it and is removed, and the Mods bar's stub button for the\npictures goes with it. Number keys open the first ten pages of the sidebar, 1 to 9 and 0; Settings, the\neleventh, has no number key.\n\n* test(gui): the Mods tabs test asserts the labels it reads",
          "timestamp": "2026-12-01T04:45:31+01:00",
          "tree_id": "7c02280b61b9afdde6db2b43696ced1ff3fbd794",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/0d60303209037e4ffb687db154a1ef7818e99ce6"
        },
        "date": 1796096846522,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.981627,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 9.324605,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 36.457431,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 4.131438999999999,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 6.61799,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "a0bf82068864d7c5aa02abbe1875d0db54047cac",
          "message": "feat(gui): the Game settings page follows the demo, with the INI files view and one controller per option (#865)\n\n* feat(gui): the Game settings page follows the demo, with the INI files view and one controller per option\n\nThe Play group gets a Game settings page (demo pictures 141 to 148): five cards of options, one set for every\nProfile, written into the game's INI files on Save changes. Each option row folds open, and \"Edit in the INI file\ninstead\" hands the option to its INI text: its control turns off, the row says \"Edited in INI\", and turning it\nback asks first. The INI files tab lists Fallout.ini, FalloutPrefs.ini and FalloutCustom.ini in three groups\n(edited in INI, set in Options, other lines).\n\n- raul-core: the options and the INI lines each writes (`OPTIONS`, ADR 0029's per-key table). Resolution is in\n  FalloutPrefs.ini, the frame rate cap is `Display:iFrameLimit` in Fallout.ini, and the sensitivity key is\n  `fMouseHeadingSensitivity` (ADR 0030). iAdapter and bBorderless are shown read only and never written.\n- raul-cli: `raul game show|set`, with `--all-profiles` for the Save changes write.\n- raul-ui-model: the toolkit-free page state and the command builders; it does not depend on raul-core.\n- raul-ui-service: the `game` command runs in process.\n- The per-profile game display card is removed from Settings and the older display page is gone.\n- The demo's INI view follows the same keys, and its Borderless and display controls show disabled.\n\nThe match-sensitivity row offers its numbers and no result until the New Vegas constant is measured (ADR 0030).\n\n* test(gui): the Settings test opens with fake Nexus deps, and rustfmt on the Game settings files\n\nThe Settings page checks the Nexus key on its first visit. The mods parity test that opens Settings used the real\nkeyring and network, which hung for the full sixty seconds on a machine with a keychain. It now injects a keyring\nwith no key and an offline transport, as the Settings tests do.\n\nAlso formats the Game settings page model and its tests, and the direct game service test.\n\n* ci: run the checks\n\n* fix(ci): the site lock resolves playwright-core from the public registry\n\nThe dependency update of playwright-core (#864) recorded the tarball at the private package proxy, which CI cannot\nlog in to, so the Pages check failed at npm ci with a 401. The integrity hash is the same as the public tarball's.\n\n* fix(site): the tour's window step sets Windowed, since Borderless is not offered yet\n\nThe Game settings page shows Borderless disabled until its INI key is verified (ADR 0029), so the tour step that asked for\nit could not be done and the Pages check timed out on the disabled control.\n\n* ci: run the checks",
          "timestamp": "2026-12-01T05:40:40+01:00",
          "tree_id": "c650ddace246b9db83d49e26d39aa277368d3581",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/a0bf82068864d7c5aa02abbe1875d0db54047cac"
        },
        "date": 1796100173310,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 2.2454739999999997,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 10.507631,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 43.27382,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 5.063113,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 7.036246,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "17e184c16d5d77118bebddc25b056ab3d9608b00",
          "message": "fix(gui): Update all comes back once no job runs, and the failed-dialog test waits for its message (#867)\n\n* fix(gui): Update all comes back once no job runs\n\nThe Versions page kept the Toolbox pace of a finished job, so Update all stayed hidden after the update answered. The pace now follows only the job under way. The test waits for the page to say it is updated, not for a fixed number of frames.\n\n* test(gui): the failed dialog test waits for the message it checks\n\nThe answer to a dialog that cannot open comes from a thread and is taken on a later frame. The test now waits for the message on screen instead of a fixed number of frames.\n\n* fix(gui): the Toolbox pace goes idle when its change answers, not on every idle frame\n\n* test(gui): the wait for a text runs every line it has\n\n* test(versions): wait on the existing label helper",
          "timestamp": "2026-12-01T06:46:53+01:00",
          "tree_id": "c730c55db34bea966cf84920d6529dd1f043814d",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/17e184c16d5d77118bebddc25b056ab3d9608b00"
        },
        "date": 1796104174756,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.622126,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 7.387668,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 33.380287,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 2.157646,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 8.833342,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "8bd9dbaf04ceaabdd1084d3e7869acc0c579b44e",
          "message": "fix(ci): accept the zip 9.8.2 and toml_parser 1.1.6 lock drift (#871)",
          "timestamp": "2026-12-01T06:52:39+01:00",
          "tree_id": "d8f946ab2fcdf53871eb2a023e3950feedb5d5e0",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/8bd9dbaf04ceaabdd1084d3e7869acc0c579b44e"
        },
        "date": 1796104487452,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.220845,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 5.401587999999999,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 24.85345,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 1.5134,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 5.3238449999999995,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "c2fd165decafc5790d64ad033b8b2035e26373da",
          "message": "feat(gui): sidebar badges, Secondary row buttons and the header sub line follow the demo (#868)\n\n* feat(gui): sidebar badges follow the demo, Secondary row buttons, progress cards on the 44 px tile\n\n- The page header no longer carries the profile pill; the picker lives in the top bar.\n- Sidebar badges: none on Home and Installed; Load order counts missing masters, out of order plugins and an untested change; LOD and System as in the demo.\n- ButtonKind::Secondary for row actions; Quiet for ghost actions.\n- Progress cards use the 44 px tile.\n- Header sub-line parts are bounded to the room left, so text is cut with an ellipsis in a narrow window.\n\n* fix(gui): header sub line parts take their text's width, badge tests run the app's reads\n\n- Each sub line part is sized to its own text, bounded by the room left, so a part that fits is shown whole and only one wider than the room is cut with an ellipsis. Before, the first part took the whole room and the parts after it were not drawn.\n- The sidebar badge test checks the Installed item's rectangle, not the digit 1 anywhere on the page.\n- The badge tests answer the settings read with a New Vegas folder and an Instance, and the doctor read as a scripted job, so Home starts its reads.\n- The press test releases on the frame the badge shows, and checks that the click still lands on the item below.\n\n* style(gui): format the changed lines the way the GUI workspace check expects\n\n* test(gui): the press test checks the click on the release and the badge after the answers arrive\n\nThe answers the sidebar badge waits for take a few frames in CI, so the badge is no longer required to show on the release frame; the click still has to land on the item below.",
          "timestamp": "2026-12-01T06:59:01+01:00",
          "tree_id": "e2f677996ecacac67174e22595a494954cc8c1b3",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/c2fd165decafc5790d64ad033b8b2035e26373da"
        },
        "date": 1796104878294,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 2.897511,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 13.652671,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 56.111711,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 6.494752,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 8.726203,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "0bef8e3df78a7690baea9628c216447d678ed5fc",
          "message": "feat(setup): the step bar, the Mods step for every starting profile with mods, install wording (#857)\n\n* feat(setup): the step bar as in the demo, the Mods step for every profile with mods, install wording\n\nThe setup step bar lists the steps after Welcome, each name centred under its node, with a connector between\nthe node centres. Welcome has no bar and the top bar says only Setup there; the step count skips Welcome.\nThe Mods step is there for a starting profile with mods to fetch, not only for a Mod list.\nTTW and mods are installed, not added, in the setup texts.\nThe Nexus key row wraps at narrow widths; the Mods counts wrap.\nThe picture gallery draws the Mods step and the Mods-later LOD state.\n\n* ci: run the checks\n\n* style(gui): rustfmt the setup step bar and the Mods step\n\n* fix(gui): fit the Mods step to the smallest window and test its key row\n\nThe Mods step's Nexus key row and count tiles reached past the 402 px window: the key row\nkept the field and both buttons on one line, and that row widened the step body. The narrow\nkey row now puts the field across the card and the Save and Get buttons under it, so the tiles\nget the card's width. The Mods states move from the picture-only list into the page fixtures,\nso the fit test covers them at the smallest window.\n\nTests: the key row and the four counts draw in the Mods states; Save waits for a typed key and\ntakes it when pressed; a key with a space is refused with the reason shown; Get your key opens\nthe key page in a new tab; a page without its own top line shows its state line. The window\ntests now run with a keyring that holds no key and a network that never answers.\n\n* fix(gui): keep the Nexus key row inside the card at larger text\n\nThe wide Nexus key row kept its words, field and buttons side by side at a fixed split, so a\nlarger text size pushed the Get your key button past the window. The words now take the room\nthe controls leave: the controls' width is measured on a wide row and kept for the next frame,\nand the row stacks when the words would get too little room.\n\nThe window tests run with a keyring that holds no key and a network that never answers, so\nthey no longer wait on the machine's keychain or on Nexus.",
          "timestamp": "2026-12-01T07:04:01+01:00",
          "tree_id": "212905d4c6a68ac61bc84b36b0e8c03d19973eb8",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/0bef8e3df78a7690baea9628c216447d678ed5fc"
        },
        "date": 1796105158283,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 2.004243,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 9.538592,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 37.7519,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 4.397453,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 6.968362,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "c5a8b63dea52a5ab3921d347775e36b16f463bf7",
          "message": "fix(nexus): tests and debug builds never open the OS keyring (#870)\n\n* fix(nexus): tests never open the OS keyring\n\nRAUL_NO_KEYRING (set in CI and by the local build wrapper) makes every\nKeyringStore call answer that the keyring is unavailable, without asking\nthe OS. Test runs on macOS no longer raise keychain access prompts.\n\n* fix(nexus): debug builds keep the OS keyring closed unless RAUL_USE_KEYRING opens it",
          "timestamp": "2026-12-01T07:08:54+01:00",
          "tree_id": "94161b99dd0fb90d6a68cf5797a90205ca7360ba",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/c5a8b63dea52a5ab3921d347775e36b16f463bf7"
        },
        "date": 1796105478615,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 2.238718,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 10.533888,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 43.232194,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 4.9513869999999995,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 7.095782,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "290081373+jorisjonkers-dev-agents[bot]@users.noreply.github.com",
            "name": "jorisjonkers-dev-agents[bot]",
            "username": "jorisjonkers-dev-agents[bot]"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "474c17b5bfbd4016d30e3a0a0d261564d86d3516",
          "message": "chore(main): release 0.10.1 (#872)\n\nCo-authored-by: jorisjonkers-dev-agents[bot] <290081373+jorisjonkers-dev-agents[bot]@users.noreply.github.com>",
          "timestamp": "2026-12-01T07:54:19+01:00",
          "tree_id": "272b26cef8a20f30879ef91e14846a00edf518a0",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/474c17b5bfbd4016d30e3a0a0d261564d86d3516"
        },
        "date": 1796108218803,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.616827,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 7.532701,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 35.883322,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 2.1609030000000002,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 8.226052,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "4d747d94b8725525d353d7b7df55d5f077056569",
          "message": "fix(test): the keyboard-focus badge test waits for every round of answers (#873)",
          "timestamp": "2026-12-01T08:46:33+01:00",
          "tree_id": "18cc3eba6f47f6e49795d301daaf7f13c7dc585b",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/4d747d94b8725525d353d7b7df55d5f077056569"
        },
        "date": 1796111334466,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.1828539999999998,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 5.394538,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 24.734894,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 1.5487870000000001,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 5.214295,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "d548418f5e9884ac1450ad169576b297f7eb837b",
          "message": "feat(update): a Mac install of raul updates in place from its app bundle (#876)\n\nA Mac install of raul is the app bundle copied from the dmg. Until now `raul update` could not install a newer release\non a Mac and the page linked the release. The bundle's folder is now an install unit like the portable folders on\nLinux and Windows: the release carries `raul-<v>-macos-universal.app.tar.gz` (the bundle, with its list of files\ninside it), and the update downloads it, checks the sums, extracts it with the same limits, checks every file against\nthe bundle's list, swaps the files into the bundle's own folder with the same journal, lock and one previous version,\nstarts the new program from the bundle and keeps the old one for a rollback. The archive's top folder must be the\nrunning bundle's name. A portable folder on macOS (the tarball) updates from its tarball through the existing path.\n\nDecided in docs/adr/0031 (Proposed), which amends the macOS entry of ADR-0020.\n\nRelease workflow: the macOS packaging builds the archive after the dmg, checks it lists every bundle file, and the smoke\ntest runs the program inside the archive and checks the archive against its list. check-release-assets expects it.\n\nChecks: synthetic bundles in tests (install, rollback, a refused archive for another app name, a list that names a\ndifferent program); layout tests for a bundle in a writable folder, a bundle that does not exist, and a Mac folder.",
          "timestamp": "2026-12-01T09:14:41+01:00",
          "tree_id": "773bffe5afe7d61c1a504335d9aa0120a91e262b",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/d548418f5e9884ac1450ad169576b297f7eb837b"
        },
        "date": 1796113020609,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 2.25667,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 10.614492,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 43.708363,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 5.1304419999999995,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 67.768039,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "10d24564f296d6c2586a6e89844c5376da39d5f6",
          "message": "fix(gui): copying text and Copy details reach the system clipboard, and links open (#877)",
          "timestamp": "2026-12-01T09:31:40+01:00",
          "tree_id": "18cd891790c26f4c6351232a18380ddddf3cc5e0",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/10d24564f296d6c2586a6e89844c5376da39d5f6"
        },
        "date": 1796114015167,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 2.2624720000000003,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 10.588047,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 43.529923999999994,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 5.098771,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 7.163142,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "29139614+renovate[bot]@users.noreply.github.com",
            "name": "renovate[bot]",
            "username": "renovate[bot]"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "8be988da6d2dab5e7db70cbdf5ff8ed1205c3c68",
          "message": "chore(deps): update jorisjonkers-dev/github-workflows action to v0.51.1 (#863)\n\nCo-authored-by: renovate[bot] <29139614+renovate[bot]@users.noreply.github.com>\nCo-authored-by: Joris Wouter Jonkers <74975850+ExtraToast@users.noreply.github.com>",
          "timestamp": "2026-12-01T08:44:21Z",
          "tree_id": "19e5351f54a7e3f48c0d875e5d87d8b610b49141",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/8be988da6d2dab5e7db70cbdf5ff8ed1205c3c68"
        },
        "date": 1796114921779,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.8469179999999998,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 8.723678,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 34.263519,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 3.9618300000000004,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 6.295496,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "e656239dc83ccf0526076e96ff4415ca1885f5bf",
          "message": "fix(update): a build from the source tree is not compared with the releases (#875)\n\n* fix(update): a build from the source tree is not compared with the releases\n\nThe workspace keeps the placeholder version 0.0.0 on main; only the release workflows stamp the tag's version into\nit. A build from the source tree therefore reported 0.0.0 and was offered every release as an update. Such a build\nis now reported as a development build: `raul update check` fetches nothing and offers nothing, and `update download`\nrefuses in plain words. Only 0.0.0 counts; a pre-release of a real version still compares as before.\n\nThe release smoke test now also runs the macOS tarball's program and checks that it reports the tag's version, as\nit already did for the dmg, the .deb, the AppImage, the portable zip and the installer.\n\n* test(update): a development build does not ask curl, and the failing-curl case stays covered in the runner tests\n\nThe update check answers for a build from the source tree without fetching, so the CLI tests that expected curl to run\nfor it now check that curl is not started and that no release is offered. The failing-curl case is the runner's\n(raul-core) and keeps its coverage there.\n\n* fix(update): the development-build refusal comes first and its tests run\n\nThe download refusal sat after the check that an install can be updated at all, so a build from the source tree never\nreached it and its lines had no test. It now comes first, and the update-flow test checks it. The CLI test that checks\na development build does not ask curl had lost its test attribute.\n\n* ci: run the checks",
          "timestamp": "2026-12-01T09:54:34+01:00",
          "tree_id": "a6f249e099db346685a6ddc91b3c97473b2157fa",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/e656239dc83ccf0526076e96ff4415ca1885f5bf"
        },
        "date": 1796115616577,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.390784,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 7.101412,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 28.063267999999997,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 1.777006,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 6.856045,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "9c6788cab197ab8df24725ef7cb47b87b48cda1c",
          "message": "fix(setup): an Instance is made only from a game folder (#879)\n\n* fix(setup): an Instance is made only from a game folder, and no window writes to the person's data folder\n\nAn Instance records its base copy once. nvmod accepted any folder with a\nSteam or GOG marker as the base, so a folder without a Data folder made an\nInstance that failed at the first mod (base copy has no Data folder).\n\n- raul-core game_folder: a base must be a folder with Data/FalloutNV.esm.\n  init refuses any other folder before writing, in the GUI job, in the setup\n  pipeline and in the raul init command line.\n- The setup wizard does not point an Instance made for another folder at the\n  engine. It shows why and how to repair it (move or delete the Instance and\n  run setup again), since no command can change a recorded base.\n- Jobs no longer fall back to the person's data folder: only Jobs::real does.\n  The pictures example gives its windows its own folder, so it no longer\n  writes scene folders under the person's Application Support.\n\nChecked with real tools on synthetic game folders in temp dirs: tests in\ncrates/raul-gui/tests/game_folder.rs and unit tests in raul-core game_folder.\n\n* test(gui): the game folder test no longer silences the process lint\n\nThe process-command guard in raul-runner flagged the allow attribute copied\nfrom the first-run test. This file starts no program, so it needs none.",
          "timestamp": "2026-12-01T10:10:57+01:00",
          "tree_id": "1b587c5ca14c297f7a849d281bd8a2ec4a470a66",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/9c6788cab197ab8df24725ef7cb47b87b48cda1c"
        },
        "date": 1796116371390,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.8680809999999999,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 8.582924,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 33.824446,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 3.938573,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 6.25818,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "d8465236373ed74e6e6a10a7af197b80e5b1037d",
          "message": "test(gui): system tests for the first run and page actions on a synthetic world (#880)\n\n* test(gui): system-test kit and first-run journey tests (WIP)\n\n* test(gui): fix the journey fixtures and allow the sandbox child spawn\n\n* style(gui): format the system-test kit\n\n* style(gui): drop unneeded mut bindings in the journey tests\n\n* test(gui): the journey compares the Instance base as a folder, not as text",
          "timestamp": "2026-12-01T10:31:16+01:00",
          "tree_id": "aeab4d30bd528ffd29b3ea5d7ea0e9193706613f",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/d8465236373ed74e6e6a10a7af197b80e5b1037d"
        },
        "date": 1796117624235,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 2.658509,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 12.511218,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 53.210197,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 4.809755,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 8.661035,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "7ba8cd84235be515c97ee2b2e5ff27cc8de925e7",
          "message": "fix(profile): build the Staging tree before sort and LOD when it is missing (#881)\n\n* fix(profile): build the Staging tree before sort and LOD when it is missing\n\nA profile made by `profile create` has no Staging tree. The setup pipeline\nbuilds one, but the wizard makes the profile itself, so the Load order sort\nand the LOD commands refused with \"has no Staging tree; run nvmod stage first\".\n\nraul-core gains ensure_staged, which builds the tree the way `stage` does when\nit is missing and does nothing when it is there. The sort (command line and\nwindow job) and LOD plan, estimate and generate call it first; a window sort of\na profile with no tree takes the Instance lock like an apply does.\n\n* test(profile): cover the Staging tree build on sort, LOD and the window\n\nensure_staged takes the caller's cancel token, so a cancelled window job stops\nits staging and the command line passes a fresh one. The tests run the real\nbinary and the in-process command line on synthetic Instances in temporary\nfolders: sort (apply and proposal) and lod estimate build a missing tree, an\nunknown profile and a folder that is not an Instance build nothing, and a\nstaging that fails is refused with its reason and leaves no tree behind.\nrustfmt is applied to the GUI test file.\n\n* test(runner): allow-list the staging CLI test in the process guard\n\nIt starts the built raul binary as a black box, as the other raul-cli tests do.",
          "timestamp": "2026-12-01T11:06:23+01:00",
          "tree_id": "50efe9447c75580f0aaaadbe619f085e408d98ef",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/7ba8cd84235be515c97ee2b2e5ff27cc8de925e7"
        },
        "date": 1796119893389,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 2.269087,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 10.673912000000001,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 43.90063,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 5.081622,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 7.443023,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "8ad3e902af07e74851b275d4af3e64f5e2a2b342",
          "message": "test(gui): the first run through the window, then Load order sort and LOD build (#884)\n\n* test(gui): system-test kit and first-run journey tests (WIP)\n\n* test(gui): fix the journey fixtures and allow the sandbox child spawn\n\n* style(gui): format the system-test kit\n\n* style(gui): drop unneeded mut bindings in the journey tests\n\n* test(gui): the journey compares the Instance base as a folder, not as text\n\n* test(gui): the first run through the window, then Load order sort and LOD build\n\nThe wizard's steps are clicked in the real App with the real job executor, on a synthetic\nNew Vegas copy in the Steam library of the sandbox home. The journey with TTW checks the\nInstance base, the TTW files, the sort and the LOD output. The journey without TTW names the\nprofile My profile and sorts; it is ignored with the bug it reproduces: the profile has no\nStaging tree. World::in_steam_library puts the game where the game lookup finds it.\n\n* style(test): the window journey follows clippy\n\n* test(gui): the journey without TTW runs again, now that sort builds the Staging tree\n\n* test(gui): on Windows the window journey picks the game folder, as the lookup reads the registry",
          "timestamp": "2026-12-01T11:39:03+01:00",
          "tree_id": "2a3b8352242fec6ee40c3121fa27b600e44118c1",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/8ad3e902af07e74851b275d4af3e64f5e2a2b342"
        },
        "date": 1796121674331,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 2.244869,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 10.620864000000001,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 43.586326,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 5.084944999999999,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 7.263929,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "a1f7eda203f354db934f617f47d0f3388c25be33",
          "message": "test(gui): run the Gherkin features against the app (runner, synthetic world, start steps) (#878)\n\n* wip: run the Gherkin features against the app (runner and first steps)\n\n* docs(features): one Feature per file; later areas as Rule blocks so the Gherkin parser reads them\n\n* wip: synthetic world, wired-file allow-list and first start steps\n\n* wip: synthetic first-launch world (Steam library under a synthetic home, search home in the context), start steps begin\n\n* wip: wizard walk, Game and Storage steps; platform Steam root in the synthetic world; start.feature Welcome header matches the demo\n\n* fix(setup): a found game copy is saved as it is found, so the row reads Found and Next is enabled; the features run in CI\n\n* feat(raul): a free-space seam for tests (raul space reads the context); features run inside the coverage run\n\n* test(gui): steps for the after-setup scenarios of start.feature\n\nSteps for the stability banner, Play and its warnings, the profile menu, the search dialog and Start setup again.\nA finished setup is a preset state file written before the window opens; reload reopens the window on its state.\n\nStart setup again asks first, as the demo does: the Advanced row opens a confirmation (Cancel keeps the setup).\nThe search field has its name in the accessibility tree.\n\nScenarios the synthetic world cannot yet show are tagged @wip with the gap in a comment.\n\n* wip: TTW and Engine job steps, the Instance and Fallout 3 in the synthetic world; the nvmod run log in the checkout\n\n* wip: the shown-button step takes both spellings of the feature\n\n* feat(setup): the folder picker dialog (game copies, storage volumes, TTW files, Other folder); the demo gets its Other folder row\n\n* wip: the TTW step reads the free space it checks; the shown-button step takes the bare form\n\n* wip: clippy fixes in the features test code\n\n* wip(gui): synthetic Instance with one Mod on for finished setups (banner world option)\n\n* test(gui): the start scenarios that need the app's gaps are @wip; the job and after-setup steps join the runner\n\n* style(test): the feature steps follow clippy and fmt\n\n* test(gui): the setup journeys follow the picker dialog and the confirmed Start setup again; the free-space seam and the game lookup root have unit tests\n\n* Merge origin/main into cucumber-features; the system wizard browses through the picker dialog\n\n* ci(gui): the features run keeps the coverage of the tests before it without --no-clean",
          "timestamp": "2026-12-01T13:12:00+01:00",
          "tree_id": "6a6f8764e1caf6bc8ce9e8565fbc1bce19a768ed",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/a1f7eda203f354db934f617f47d0f3388c25be33"
        },
        "date": 1796127256011,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 2.289393,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 10.736557000000001,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 44.093166000000004,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 5.109261,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 7.84204,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "ac43a0708ad4cb84421726959f12279c060339af",
          "message": "fix(test): keep every test write inside the repository (#885)\n\n* fix(test): keep every test write inside the repository\n\nTests wrote into the person's real Toolbox folders: a parity test ran `raul` commands in process with the default\nfolders, so `~/.local/share/raul` received a fixture's instance. Nothing stopped a test from resolving those folders.\n\n`raul-testkit` now points every test binary at a sandbox before `main`: `target/test-tmp/<process id>` of the\nrepository holds `HOME`, the XDG and Windows application folders, `TMPDIR`/`TMP`/`TEMP`, `RAUL_CONFIG_DIR` and\n`RAUL_DATA_DIR`. A child a sandboxed test starts keeps its parent's sandbox. The application never links the test\ncrate, so `cargo run` of the app is unaffected; an environment `[env]` entry would have redirected that too.\n\n- `raul-core` refuses a Toolbox folder outside the sandbox while `RAUL_TEST_SANDBOX` is set (a panic naming the folder).\n- Every test binary of the crates that depend on `raul-testkit` references it (`use raul_testkit as _;`), so the\n  initialiser links in; `raul-systest` gains the dependency for its own unit tests.\n- LOD refuses output inside a git working tree, and the repository is the working tree of the sandbox, so the tests\n  that generate LOD now allow it explicitly (a Profile's `allow_in_repo`, or the run's flag). The tests that prove\n  the refusal keep it.\n- `scripts/ci/test-isolation.sh before|after` runs around the test steps of both workspaces: it fails when the\n  runner's Toolbox or system temporary folders gained an entry, or when git sees an untracked file it does not ignore.\n- `raul-testkit` tests prove `HOME` and the temporary folder resolve inside the repository; `raul-core` tests prove\n  the guard refuses a folder outside the sandbox.\n\nChecked locally: every test executable of both workspaces (105 binaries) ran with `HOME`, XDG and `TMPDIR` pointed at\nan empty folder of its own; none wrote anything there, and all passed except one timing-sensitive runner test that\nalso fails with the sandbox switched off.\n\n* fix(test): fold the sandbox path lexically and scope the temp check\n\nCI found three things the local run did not show:\n\n- `std::fs::canonicalize` returns verbatim `\\\\?\\` paths on Windows, which broke the comparisons the sandbox and the\n  Toolbox folder checks make. The sandbox base is now folded lexically (`..` removed), without the file system.\n- The system temporary folder of a macOS runner gains entries from the OS while the tests run, so the check now\n  compares only the entries a test makes (named for the Toolbox and its components), and only additions count.\n- A Profile whose settings file was removed lost its `allow_in_repo`, so the test meant to reach the Staging check\n  was refused for being inside the repository first. It keeps the allowance now.\n\n* fix(test): ignore the coverage counters a test child writes\n\nA coverage run's test children write their counters into the working folder when the run does not name a path for them. The test-isolation guard counts an untracked file as a test write, so the counters are ignored, as every test artefact must be.",
          "timestamp": "2026-12-01T13:20:42+01:00",
          "tree_id": "500046ec3072d836fbd71ab68d962c6e5edac0b7",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/ac43a0708ad4cb84421726959f12279c060339af"
        },
        "date": 1796127780548,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.1827619999999999,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 5.340877,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 24.385197,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 1.5123630000000001,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 5.018069,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "1cd9723a25d79a885ec3afeca4f6b7ab11bda081",
          "message": "test: link the testkit into every new test binary, and guard the link (#887)\n\nTest binaries added since the sandbox landed did not reference `raul-testkit`, so the linker dropped its initialiser and\nthey ran against the person's real folders. Each now names the crate:\n\n- `raul-cli` `tests/staging.rs`, `raul-ui-service` `tests/profile_staging.rs`, `raul-gui` `tests/features.rs` (a\n  harness-free binary, which keeps the initialiser through its own `main`) and `tests/system_wizard.rs`.\n- The unit-test roots of `raul-engine`, `raul-ui-model`, the `raul-gui` and `raul-cli` binaries, which had `#[cfg(test)]`\n  modules without the crate; `raul-engine` and `raul-ui-model` gain the dev-dependency.\n\n`raul-testkit/tests/link_guard.rs` fails when a crate under `crates/` has tests (a `tests/` or `examples/` file, or a\n`#[cfg(test)]` module) and does not depend on `raul-testkit`, or one of its test roots or library/binary roots does not\nname it. A new test binary that would escape the sandbox now fails `cargo test` at once.\n\nThe system tests keep their own child sandboxes: a child inherits its parent's sandbox (`RAUL_TEST_SANDBOX`), and the\nparent's sandbox is `target/test-tmp/<pid>`, so every child folder stays inside it.\n\nLOD refuses output inside the repository, and the sandbox is inside it, so the new LOD tests allow it explicitly (a\nProfile's `allow_in_repo`, or the run's `--allow-in-repo`), as the earlier fixtures do.",
          "timestamp": "2026-12-01T14:26:17+01:00",
          "tree_id": "5cd51fab4de725ee04ee0623ca0f77be83ec3822",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/1cd9723a25d79a885ec3afeca4f6b7ab11bda081"
        },
        "date": 1796131890569,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 2.280036,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 10.635966999999999,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 43.150993,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 5.066535,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 6.914379,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "290081373+jorisjonkers-dev-agents[bot]@users.noreply.github.com",
            "name": "jorisjonkers-dev-agents[bot]",
            "username": "jorisjonkers-dev-agents[bot]"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "ee91de9c0e79ce9de952d9f6568da34a49018e61",
          "message": "chore(deps): bump nv-rs to 0.29.0 (#888)\n\nCo-authored-by: jorisjonkers-dev-agents[bot] <290081373+jorisjonkers-dev-agents[bot]@users.noreply.github.com>",
          "timestamp": "2026-12-01T13:32:14Z",
          "tree_id": "33e22fb2cd0662a5f5387fe72136bf5993dea46b",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/ee91de9c0e79ce9de952d9f6568da34a49018e61"
        },
        "date": 1796132079884,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 2.288462,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 10.77904,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 44.157069,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 5.08535,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 7.769132,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "5dc0e1ad4819b9290b95c29c6f34425a676e561e",
          "message": "fix(gui): the setup wizard's profile is the one every page works on (#886)\n\n* fix(gui): the profile the setup wizard names is the Instance's profile, with or without TTW\n\nA TTW install during setup counted as a Mod the profile already had, so the\nProfile step kept the Instance's Default name while the Done step and the top\nbar showed the name typed in the wizard. The TTW this setup installs no longer\ncounts as a Mod the profile had before the wizard, and the Done step shows the\nname the profile has when the wizard does not rename it.\n\nThe TTW step says the TTW is in Installed, as the demo does.\n\n* style(gui): format the setup wizard's profile name helper and its tests\n\n* fix(gui): the setup wizard's profile is the one every page and step works on\n\nThe window looked up the Instance while the wizard ran, so pages read it with\nthe profile the wizard was about to rename, and the Profile step kept the Mod\nlist's target at the old name. After the rename those reads and the Mod list\ninstall named a profile that no longer existed (\"the Instance has no profile\").\n\n- The pages do not look the Instance up while setup is open; the lookup starts\n  again when setup is left.\n- The rename names the Instance the wizard made, not the one the window knows.\n- The Mod list's target and preview take the name the wizard gave the profile.\n- The wizard journeys check that no page shows a refusal after the wizard, and\n  that the page actions (mod install, sort, Doctor, TTW) run on the named profile.\n\n* test(gui): the shell reads the Instance on Home, where the window reads it\n\nA first run opens the setup wizard, which does not read the Instance while it runs; the test starts the window on Home, where the Instance is read.\n\n* test(gui): the shell test opens Home through App::open\n\n* test(gui): the shell's Instance test starts on a machine that has left setup",
          "timestamp": "2026-12-01T18:31:24+01:00",
          "tree_id": "745a38d477d2841bc223adae0aa6ca7784041b94",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/5dc0e1ad4819b9290b95c29c6f34425a676e561e"
        },
        "date": 1796146583829,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.202053,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 5.41211,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 24.806528,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 1.532842,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 5.269129,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "290081373+jorisjonkers-dev-agents[bot]@users.noreply.github.com",
            "name": "jorisjonkers-dev-agents[bot]",
            "username": "jorisjonkers-dev-agents[bot]"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "ce8ba3ac6bbdfbad4c15ece6094b384ea9f71827",
          "message": "chore(deps): bump nvmod to 0.22.1 (#889)\n\nCo-authored-by: jorisjonkers-dev-agents[bot] <290081373+jorisjonkers-dev-agents[bot]@users.noreply.github.com>",
          "timestamp": "2026-12-01T17:47:04Z",
          "tree_id": "bcd929bf34b08c2d5dfc3128ab57595a4ca74991",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/ce8ba3ac6bbdfbad4c15ece6094b384ea9f71827"
        },
        "date": 1796147380043,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 2.9527910000000004,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 13.994322,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 57.03377,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 6.565957,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 9.386845,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "290081373+jorisjonkers-dev-agents[bot]@users.noreply.github.com",
            "name": "jorisjonkers-dev-agents[bot]",
            "username": "jorisjonkers-dev-agents[bot]"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "ad5778540108932c6255b57549850d189ec372d7",
          "message": "chore(main): release 0.11.0 (#874)\n\nCo-authored-by: jorisjonkers-dev-agents[bot] <290081373+jorisjonkers-dev-agents[bot]@users.noreply.github.com>",
          "timestamp": "2026-12-01T19:26:18+01:00",
          "tree_id": "175fec2c1c7050b1879fd0f7ec05c4ac40f12efa",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/ad5778540108932c6255b57549850d189ec372d7"
        },
        "date": 1796149706056,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 2.24865,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 10.546422,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 43.177308,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 5.227372999999999,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 7.117847,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "e4321a30ccc3c76689d3bc5451d37733c3861346",
          "message": "ci(release): one release workflow that builds each package once, with warm caches and pinned AppImage tools (#890)\n\n* ci(release): build each package once, in parallel, and fix the AppImage's AppRun mode\n\nThe Linux package failed in the v0.11.0 release: linuxdeploy's AppImage plugin now refuses an AppRun\nothers cannot execute, and cargo-packager writes it with mode 0764 (0744 after the umask). The job now\nfetches AppRun first with mode 0755; cargo-packager finds it and keeps it.\n\nmacOS built raul in two jobs, then packaged it in a third that waited for both. The package job now\nbuilds both processors in one cargo run and packages it, beside Linux and Windows: one macOS runner\nper release instead of three.\n\nCI no longer builds and tests a release commit again: it changes only CHANGELOG.md and the version\nmanifest, and the run of the commit before it tested the same tree on every system.\n\n* ci(release): cache the GUI workspace's target folder, where raul is built\n\nThe release cache held only the umbrella's ./target, which the release build never writes, so every\nrelease compiled the engine and every crate from nothing (\"No cache found\", 18 minutes on Linux).\n\n* ci(release): one release workflow, AppImage tools pinned, caches on main only\n\n- The package job is inline in release.yml (release-package.yml is gone): one job per system builds\n  raul once, packages it and smoke-tests every file.\n- The AppImage tools cargo-packager fetched from moving continuous releases are fetched at fixed\n  releases and checked against their SHA-256, so an upstream change cannot break a release again.\n- The release build's caches (rust-cache and cargo-packager) are saved on main only.\n- scripts/ci/prune-caches.sh, run after CI and after a release build on main, deletes caches of other\n  refs and every older copy of a cache on main, so the release caches are not evicted between releases.\n- The GUI workflow's cache has its own name (key gui): its job ids collided with ci.yml's.",
          "timestamp": "2026-12-01T20:22:29+01:00",
          "tree_id": "fc7fabc177b1fac7ccbad2fa1c0307b8ba6e0142",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/e4321a30ccc3c76689d3bc5451d37733c3861346"
        },
        "date": 1796153094776,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.542643,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 7.069234,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 32.128772,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 2.0956870000000003,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 7.1442179999999995,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "29139614+renovate[bot]@users.noreply.github.com",
            "name": "renovate[bot]",
            "username": "renovate[bot]"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "82e3594766442aa0ef5c0248aabc5603db1cb3f4",
          "message": "fix(deps): update minor and patch dependencies (#895)\n\nCo-authored-by: renovate[bot] <29139614+renovate[bot]@users.noreply.github.com>",
          "timestamp": "2026-12-02T02:29:29Z",
          "tree_id": "5cae0a04160274971213e3abf187f2a262e6efc8",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/82e3594766442aa0ef5c0248aabc5603db1cb3f4"
        },
        "date": 1796178703604,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 2.241692,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 10.514668,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 43.016764,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 5.196364,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 6.942296,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "29139614+renovate[bot]@users.noreply.github.com",
            "name": "renovate[bot]",
            "username": "renovate[bot]"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "2c088e9b32e05976a5e8e470077b8727397bcb85",
          "message": "chore(deps): update jorisjonkers-dev/github-workflows action to v0.51.2 (#894)\n\nCo-authored-by: renovate[bot] <29139614+renovate[bot]@users.noreply.github.com>",
          "timestamp": "2026-12-02T02:33:04Z",
          "tree_id": "b09f39526830c4002e9d5ead2524569f383ce2cc",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/2c088e9b32e05976a5e8e470077b8727397bcb85"
        },
        "date": 1796178921774,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 2.547864,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 12.471935,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 49.485409000000004,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 5.776146000000001,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 8.250149,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "b376c6630ef530309e57eeefad60b075b2ce2c5a",
          "message": "fix(gui): progress bars stay determinate and the launcher's stability test starts (#892)\n\n* fix(gui): progress bars stay determinate and the launcher's stability test starts\n\nProgress bars flipped between the indeterminate sliding block and a filling\nbar while a job ran. A progress event without a total (a phase starting, a\nmessage-only line, a count of zero) overwrote the job's known total with\nnone, so the bar fell back to indeterminate until the next event with a total.\nThe job table now keeps the last known count and total when an event carries\nno total. A bar that has had a fraction stays determinate; indeterminate shows\nonly when no total is known yet.\n\nThe Play launcher's \"Run stability test\" sent the task to the Mods page, which\nignores it, so the click changed the page and nothing ran. It now opens the\nStability tests page, which starts the run.\n\nTests: a job table test for an event without a total keeping the fraction, and\nan integration test that starts the run from Home and expects the sweep and\nthe Stability tests page to show it.\n\n* fix(gui): a stability test that cannot start says why, and every page says when a test runs\n\nA start that did nothing was silent: with no Instance, or while another job\nran, the Stability tests page returned without a word. The page now shows a\nwarn card above the test with the reason, and the card clears when a run starts\nor the test ends.\n\nWhile a stability test runs, the untested-setup banner (Home, Installed, Load\norder and Stability tests), the Home status tag and the play check row said\n\"This version hasn't been tested yet\" or \"Not tested yet\". They now say the\nversion is being tested, with the run's progress in the banner. The running\nstate is one shared source on the shell (set by the Stability tests page every\nframe), so every page agrees. The demo's banner title follows the same rule.\n\nTests: a start with no Instance and a start while a job runs each show their\nreason and start nothing; a test held open shows the in-progress wording on\nStability tests, Home, Installed and Load order, and never the untested wording.",
          "timestamp": "2026-12-02T06:42:59+01:00",
          "tree_id": "82f9a15659c661a4f5264c96d3558a6d704304ac",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/b376c6630ef530309e57eeefad60b075b2ce2c5a"
        },
        "date": 1796190294807,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 2.0176209999999997,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 9.515218,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 37.470666,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 4.383476,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 7.176679,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "ce3bc32a1dc7648aec731fc171224538f80e89b3",
          "message": "fix(gui): Load order says when it is sorted, and versions can be made from every page (#897)\n\n* fix(gui): Load order says when it is sorted, and versions can be made from every page\n\n- Load order: a list with nothing out of order says \"sorted\" and keeps Sort a quiet button, as the\n  demo does; Sort is the primary action only when something is out of order.\n- The shell reads the Profile's versions at start and after every job that wrote something, so the\n  changes bar shows on every page as soon as the Profile differs from its current version. Before,\n  only the Versions page set it.\n- A Profile with no version yet is offered its first one; the changes dialog then offers only\n  Create new version (no Save to, no Discard).\n- The Versions page has Create version… (demo first: the same button and action in the demo).\n\n* fix(gui): fixtures keep their versions, and clippy's map_or_else\n\nA fixture's shell state is given, so the shell's read of the Profile's versions does not replace\nthe changes bar a fixture sets, as the Instance lookup already does not. clippy's pedantic\nmap_unwrap_or in offer().",
          "timestamp": "2026-12-02T07:55:59+01:00",
          "tree_id": "0905b6759d7786ddffcbf9acece2bea724549922",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/ce3bc32a1dc7648aec731fc171224538f80e89b3"
        },
        "date": 1796194713263,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.618015,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 7.383591,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 35.444363,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 2.169632,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 8.205297999999999,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "90b0dbd256bb0ca70fc4073e16c571acccaeb9a7",
          "message": "fix(gui): the setup wizard's Mods step lists the mods and shows a saved Nexus key (#893)\n\n* fix(gui): the setup wizard's Mods step lists the mods and shows a saved Nexus key\n\nThe Mods step showed only the four counts of the collection. It now lists\nevery mod of the collection with its state, with the search and filter, drawn\nby the same list the Collections page uses (the plan view is shared, not\ncopied).\n\nAfter a Nexus key is saved, the step showed an empty key field, so it looked\nas if the key was not saved. A saved key now shows the mask with Replace and\nRemove…, and the account is checked at once, as on the Settings page. The\nmask, Remove confirmation and account rows are shared with the Settings page.\n\nThe key field now takes the room left in the row and the buttons sit at its\nright end, as in the demo. A narrow window still stacks the words above the\ncontrols.\n\nChecked: the setup, Settings and Collections unit tests pass, clippy passes\nwith warnings as errors on the GUI workspace, and the demo's lists and flows\ntests pass with 0 failed checks.\n\n* fix(gui): a failed read of the list of Mods no longer fails the setup Mods step\n\nThe Mods step read the list and the plan beside the dry run, and a failed read of either, or a dry-run\nanswer that is not an install document, marked the whole step as failed: Install and Next were lost.\nThe list is extra to the step: its failure now shows as a line under the tiles and stops nothing.\nThe setup journey tests accept the two read-only modlist calls (show, plan) the step now makes.\n\n* fix(gui): the tests wait for the jobs a page starts, and the banner stays up while a test runs\n\nThe setup Mods step and the pages under it start reads off the UI thread, so a fixed count of frames\nraced them: a click on Run stability test could find a read in flight and be refused, and the key\nrow was caught mid-save. The tests now wait for the jobs to end. The untested banner is shown while a\nstability test runs, so it does not blink off when a page reads its setup again.\n\n* fix(gui): Home keeps the running test's banner while it reads its mods\n\nHome drew the untested-setup banner only once its own mod-list read had ended, so on opening Home\nduring a stability test the \"being tested\" banner was missing for as long as that read took. It now\nshows while a test runs, as the other pages do. The test waits for the banner instead of a fixed\nnumber of frames.",
          "timestamp": "2026-12-02T10:04:40+01:00",
          "tree_id": "7eac793b8634ea49c9f90f37aaf8ba8b5b774a00",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/90b0dbd256bb0ca70fc4073e16c571acccaeb9a7"
        },
        "date": 1796202428072,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.56573,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 7.107541,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 31.973841000000004,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 2.05986,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 7.129728999999999,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "d17108e8fabcdb4e0a5ba432db671de194f41d77",
          "message": "test(gui): cover the shell's versions read, Create version and a first version (#899)\n\nTests for the code #897 added: the shell reads raul versions list once an Instance is known, again\nafter a writing job and on a new Instance, sets the changes bar from it and never replaces an open\ndialog; bar_of offers a first version and none for an unchanged profile; the Versions page's Create\nversion opens the name step; the dialog shows only Create new version when there is no version yet.",
          "timestamp": "2026-12-02T12:00:21+01:00",
          "tree_id": "f1750515c1b0e7ecdc87fa4a3b89ac802a62b2b6",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/d17108e8fabcdb4e0a5ba432db671de194f41d77"
        },
        "date": 1796209382798,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 2.736672,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 12.984849,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 55.322024,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 5.158592,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 9.153642,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "290081373+jorisjonkers-dev-agents[bot]@users.noreply.github.com",
            "name": "jorisjonkers-dev-agents[bot]",
            "username": "jorisjonkers-dev-agents[bot]"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "80d28fa0b72f73616855fd1a4c89387d030d95fb",
          "message": "chore(deps): bump lodwright-rs to 0.22.1 (#900)\n\nCo-authored-by: jorisjonkers-dev-agents[bot] <290081373+jorisjonkers-dev-agents[bot]@users.noreply.github.com>",
          "timestamp": "2026-12-02T13:11:29Z",
          "tree_id": "180d56a054da998461635a8ed9504f8d6be40a10",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/80d28fa0b72f73616855fd1a4c89387d030d95fb"
        },
        "date": 1796217391046,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.1740609999999998,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 5.343787,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 24.68493,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 1.496999,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 4.856339,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "29139614+renovate[bot]@users.noreply.github.com",
            "name": "renovate[bot]",
            "username": "renovate[bot]"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "2a192812c3029a905640a9e19a3074310c8d5d5b",
          "message": "fix(deps): update minor and patch dependencies (#901)\n\nCo-authored-by: renovate[bot] <29139614+renovate[bot]@users.noreply.github.com>",
          "timestamp": "2026-12-03T04:42:20Z",
          "tree_id": "cb4f8c6431905b2d627e79172c8ed7cf3a4f3ccc",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/2a192812c3029a905640a9e19a3074310c8d5d5b"
        },
        "date": 1796273065318,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 2.33372,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 10.562224,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 42.474204,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 4.854486,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 8.802224,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "ec1786b75d72e21864eb5cdfd98d41e639f270af",
          "message": "fix(gui): the Collections page sees the Nexus key and says why downloads wait (#898)\n\n* fix(gui): the setup wizard's Mods step lists the mods and shows a saved Nexus key\n\nThe Mods step showed only the four counts of the collection. It now lists\nevery mod of the collection with its state, with the search and filter, drawn\nby the same list the Collections page uses (the plan view is shared, not\ncopied).\n\nAfter a Nexus key is saved, the step showed an empty key field, so it looked\nas if the key was not saved. A saved key now shows the mask with Replace and\nRemove…, and the account is checked at once, as on the Settings page. The\nmask, Remove confirmation and account rows are shared with the Settings page.\n\nThe key field now takes the room left in the row and the buttons sit at its\nright end, as in the demo. A narrow window still stacks the words above the\ncontrols.\n\nChecked: the setup, Settings and Collections unit tests pass, clippy passes\nwith warnings as errors on the GUI workspace, and the demo's lists and flows\ntests pass with 0 failed checks.\n\n* fix(gui): the Collections page sees the Nexus key and says why downloads wait\n\n- The Nexus key status is shared through the shell. Settings publishes every\n  status it reads, and the Collections page reads the key once when nothing has\n  read it yet. Before, the page never read the key, so \"Add your Nexus key\"\n  stayed on screen after a key was saved.\n- A \"Download N mods\" button is on the page while mods are missing. It runs\n  `modlist fill --no-install`. Without a Premium key it is shown disabled, and a\n  notice says why. The notice has no \"Not now\" any more.\n- The header tags sit on their own wrapping row under the name and description,\n  so they no longer overlap the text at narrow widths.\n- A section shows only the mods the list gives it. A mod that names no group of\n  the list gets a section of its own instead of being dropped, so the section\n  counts add up to the list.\n- Folders are looked at only when one of them changed. A wait for a file that\n  never comes ends after ten minutes with \"Not found yet\" and Retry. Stop\n  watching ends the wait at once and says so.\n- Buttons that start work show a busy label and stay disabled until the job\n  answers: Download, Check, Add collection, Export, Enable all. Export keeps its\n  dialog open until the file is written.\n- The demo (docs/design/demo) was changed first for the reason notice, the\n  disabled download button, the wait time-out and the download run size.\n\nChecked with cargo fmt, cargo clippy --workspace --all-targets --all-features\n-D warnings, and cargo test -p raul-gui. The regression tests for each change\nare in mod_lists.rs, and the rendered plan was looked at at 1280 and 640 points.\n\n* style(gui): cargo fmt after the merge with main\n\n* wip(cov-898): attempt 1\n\n* wip(cov-898): attempt 2\n\n* wip(cov-898): attempt 3\n\n* wip(cov-898): attempt 5\n\n* wip(cov-898): attempt 6\n\n* test(gui): more coverage of the Collections key, watch and mtime paths (unchecked)\n\n* test(gui): the Collections tests never reach the network and press the banner's own Settings button\n\n* fix(gui): the Collections watch sees files written in place, an unreadable key is not 'no key' and is read again, and a found file clears its timeout",
          "timestamp": "2026-12-04T13:38:57+01:00",
          "tree_id": "7e47e59582f08fff1544947efe211bb0f82fa57b",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/ec1786b75d72e21864eb5cdfd98d41e639f270af"
        },
        "date": 1796388086971,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.568566,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 7.218635,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 33.099295,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 2.1077280000000003,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 7.807626,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "ebd5489ba314c91acea79e72ff17def00f29b708",
          "message": "docs: add a short brief for focused GUI fixes (#903)\n\nA one-page summary of the rules that matter when fixing one GUI issue: the build wrapper, the gate, the design demo first, synthetic fixtures, and the test style (kittest Harness, labels, coverage ids, no pixel comparisons, existing tests never weakened), with one exemplar test.",
          "timestamp": "2026-12-04T15:25:29+01:00",
          "tree_id": "d2f2402f7495fb3d1e58729bfe4280f91e42f7fa",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/ebd5489ba314c91acea79e72ff17def00f29b708"
        },
        "date": 1796394478537,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 2.698766,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 12.747821,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 54.516426,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 5.25551,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 9.031372,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "6ce40d554f73316074abd9b9fe54dc8306e30e36",
          "message": "fix(gui): LOD, Settings and TTW repairs from the UI audit (#904)\n\n* wip: settings repairs (gateway)\n\n* wip: partial repair before the connection dropped\n\n* wip(r3-settings): attempt 1\n\n* wip(r3-settings): attempt 2\n\n* wip(r3-settings): attempt 3\n\n* wip(r1-lod): attempt 3\n\n* wip(r1-lod): attempt 2\n\n* wip(r3-settings): attempt 4\n\n* wip(r1-lod): attempt 3\n\n* wip(r3-settings): attempt 5\n\n* wip(r1-lod): attempt 4\n\n* fix(gui): the bug report dialog keeps its place, folder links keep parentheses, and the TTW row reads the configured Instance\n\n* fix(gui): finish the LOD, Settings and TTW repairs; status words and LOD details fit narrow windows; update auto sends no --json\n\n* fix(gui): an update-check answer that is not understood is said in words under both rows\n\n* fix(gui): LOD details describe the build that was made, a refused build is said aloud, and stopping shows its time (A28, A33, A34, A37)\n\n* fix(gui): LOD settings and job table repairs (A40, A45, A46, A47, A50)\n\n* fix(gui): Settings, TTW, game settings and bug report repairs (B25, B28, B42, B44, C2, A40)\n\n* fix(gui): the Settings key test, a deterministic LOD status test, and the benchmark gets its own action (A48)\n\n* fix(gui): Settings shows its reading card at once, and the shell test waits for the first read (A40)\n\n* docs(design): rebuild the demo page from its sources\n\n* fix(gui): a hung LOD plan re-read times out to Try again, and the section-count test checks its width",
          "timestamp": "2026-12-04T16:13:52+01:00",
          "tree_id": "61bad7ffdfa403d4e71198fe8d29195e64376974",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/6ce40d554f73316074abd9b9fe54dc8306e30e36"
        },
        "date": 1796397363763,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 2.331138,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 10.815140000000001,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 43.959514999999996,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 5.115015,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 7.166639,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "29139614+renovate[bot]@users.noreply.github.com",
            "name": "renovate[bot]",
            "username": "renovate[bot]"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "0233e98f4b79803893bae210ee2dbeff826c28c7",
          "message": "fix(deps): update minor and patch dependencies (#902)\n\nCo-authored-by: renovate[bot] <29139614+renovate[bot]@users.noreply.github.com>",
          "timestamp": "2026-12-04T20:20:38Z",
          "tree_id": "6d66efcfc8584059011f2abd9f3eab13e2997bab",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/0233e98f4b79803893bae210ee2dbeff826c28c7"
        },
        "date": 1796416026301,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 2.732115,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 12.984665,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 54.994265,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 5.1755070000000005,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 9.296311,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "c5cc5c29aafe9e8f3fdc0b50a567247ca149fd58",
          "message": "fix(gui): shell, Versions and Setup wizard repairs from the UI audit (#905)\n\n* wip(r5-setup): attempt 1\n\n* wip(r5-setup): attempt 2\n\n* wip(r5-setup): attempt 3\n\n* wip(r4-versions): attempt 3\n\n* wip(r5-setup): attempt 4\n\n* wip(r6-shell): attempt 2\n\n* wip(r4-versions): attempt 4\n\n* fix(gui): make the merged repair branches compile and format\n\n* fix(gui): clear the merged branches' clippy findings; the Versions page reads its parts again after a failed read\n\n* fix(gui): a profile card press keeps the list that was read; the setup and changes-bar tests reach the state they test\n\n* fix(gui): the Instance toast shows only when the lookup fails, and a stopped far-view build leaves the step undecided\n\n* fix(gui): a stopped far-view build is undecided whatever raul exits with\n\n* fix(gui): every started change is tracked, and a failed one reopens its dialog with what was typed (B1)\n\n* fix(gui): shell footer, load order and Versions repairs (B15, B6, B17, B19, B22, B16, B2)\n\n* fix(gui): Setup wizard repairs (B51, B52, B63, D3, B58, D1, B59, B64, D7, D8, D2)\n\n* fix(gui): the status bar keeps saying a LOD build runs while the Setup wizard builds\n\n* test(gui): the stopped far-view fake opens its stream as raul lod generate does (B52)\n\n* fix(gui): Setup wizard step repairs, demo first (B60, B61, B65, B67, D4, B55, D6, B62, B68)\n\n* docs(design): rebuild the demo page from its sources\n\n* fix(gui): review fixes for the Setup wizard, Versions and the changes dialog\n\n* fix(gui): the Settings key test passes again after merging main",
          "timestamp": "2026-12-06T22:02:43+01:00",
          "tree_id": "a2802aaa7f528d247f9a450425cfef9f69a627a8",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/c5cc5c29aafe9e8f3fdc0b50a567247ca149fd58"
        },
        "date": 1796591107401,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 2.75824,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 12.761274,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 53.876525,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 5.170551,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 9.219817,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "29139614+renovate[bot]@users.noreply.github.com",
            "name": "renovate[bot]",
            "username": "renovate[bot]"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "465a3ce5194aea8ec06df53b982c5bc9e48351ee",
          "message": "chore(deps): lock file maintenance (#914)\n\nCo-authored-by: renovate[bot] <29139614+renovate[bot]@users.noreply.github.com>",
          "timestamp": "2026-12-07T00:46:26Z",
          "tree_id": "7e5741b40f83b6368da7ff5854e52035a4fa08bf",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/465a3ce5194aea8ec06df53b982c5bc9e48351ee"
        },
        "date": 1796604494593,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.843444,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 8.620868999999999,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 33.558118,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 4.031718,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 6.1815050000000005,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "abe933ba6fdbd8c6cf8ceeb4ee0e4b15f6120ccb",
          "message": "fix(gui): Home, Play and Collections repairs from the UI audit (#912)\n\n* wip: partial repair before the connection dropped\n\n* wip(r2-play): attempt 4\n\n* wip(r2-play): attempt 2\n\n* wip(r2-play): attempt 4\n\n* fix(gui): Home and Play repairs after merging the paused Play branch (A70, A72, A54, A56)\n\n* fix(gui): Revert appears after a stability pass even when Home was never open (A72)\n\n* fix(gui): Collections page repairs, demo first (A7, A9, A10, A11, A16, A18)\n\n* docs(design): rebuild the demo page from its sources\n\n* fix(gui): Collections install, answers and test log repairs, demo first (A17, A19, A1, A4, A3, A20, A21, C5)\n\n* fix(gui): Collections search, test log detail and offline tests; install stays not cancellable until the CLI reads its cancel (A13)\n\n* test(gui): the footer test follows the job line from main\n\nMain now names the running job in the footer (B15), so a running benchmark shows\n\"benchmark · 0 %\" rather than \"Working…\". The test checks that the cancel note\nreplaces that line.\n\n* chore(deps): hold two serde_json RawValue advisories until the fix is a week old\n\nRUSTSEC-2026-0649 and RUSTSEC-2026-0650 concern RawValue. Neither workspace enables\nserde_json's raw_value feature and nothing deserializes RawValue. The fixed 1.0.157\nwas published on 2026-12-07, so the 7-day publish age holds it back until 2026-12-14;\nthe ignores say to bump then and drop them.\n\n* fix(site): fetch playwright-core from the public npm registry again\n\nLock file maintenance (#914) resolved playwright-core 1.65.1 through the package\nmirror, which the Pages runner cannot read (npm E401). The public registry serves\nthe same tarball: its integrity matches the lock's.",
          "timestamp": "2026-12-07T11:34:04+01:00",
          "tree_id": "25cc88e9d645f64e843c6ba16458f6f8792ac67a",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/abe933ba6fdbd8c6cf8ceeb4ee0e4b15f6120ccb"
        },
        "date": 1796639762769,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.201509,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 5.346455,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 24.461012,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 1.491185,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 5.133396,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "f541be27f06597f7640f9450eb7bc14ef2da89af",
          "message": "feat(cli): give the stability test its own command word, raul stability (#917)\n\nThe GUI's Stability test and Side by side's Take pictures both ran as\nAction::Scene, so the job list and the command parity could not tell them\napart. raul stability runs the same sweep as raul scene sweep (which stays),\nanswers under its own name in its results, refusal and usage lines, and the\nUI service gets Action::Stability for the stability-sweep command.\n\nCloses #907",
          "timestamp": "2026-12-08T10:04:26+01:00",
          "tree_id": "e05363175f491b0b3a20f6abbbfcb04d25b1fb8a",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/f541be27f06597f7640f9450eb7bc14ef2da89af"
        },
        "date": 1796720798069,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 2.264439,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 10.663906,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 43.743101,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 5.086913999999999,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 7.340931,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "37c87c25f64ae246aa97837d44b0e894bb71068c",
          "message": "chore(deps): hold RUSTSEC-2026-0659 until the serde_json 1.0.157 bump (#919)\n\nserde_json before 1.0.156 has undefined behaviour when JSON text is\ndeserialized straight into a bool-keyed map. Nothing in the Toolbox or its\nComponents has such a map. The fix is held back by the 7-day publish age, so\nthe advisory is ignored with the two RawValue ones until the 2026-12-14 bump.",
          "timestamp": "2026-12-08T10:17:44+01:00",
          "tree_id": "52c056e677145a7eb67b538477d498f7a48b48d2",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/37c87c25f64ae246aa97837d44b0e894bb71068c"
        },
        "date": 1796721599833,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.189968,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 5.449982,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 24.665197,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 1.5119440000000002,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 5.111998000000001,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "9bb62a517b1b8345a5d4ff85839b6cb5c2088b30",
          "message": "test(gui): the Doctor's sidebar badge updates while another page is shown (#918)\n\nUI audit A64: the Doctor took its job answer and stepped its reveal only\nwhile its page was drawn. Main already does that work in background(); this\ntest holds it there. It starts a run, opens Settings, and waits for the\nDoctor's badge to appear in the sidebar while Settings stays on screen.\nWithout the background step it fails with \"the Doctor's badge never came\nwhile Settings was on screen\".\n\nPart of #908 (A64; A52 was already fixed on main)",
          "timestamp": "2026-12-08T10:28:37+01:00",
          "tree_id": "3f2ebe352ba31741fc9f38e66d715b6b7bfe65b6",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/9bb62a517b1b8345a5d4ff85839b6cb5c2088b30"
        },
        "date": 1796722262234,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 2.703808,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 12.830731,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 54.010298,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 5.119013000000001,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 9.3071,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "c946f43b76589ca9a4cc2a33a0af36f10dd852e9",
          "message": "fix(demo): show the loading row while the game pickers scan the disks (#920)\n\nThe app's New Vegas and Fallout 3 pickers open with \"Looking in your\nSteam and GOG libraries…\" and no found copies until the scan ends; the\ndemo opened straight onto the list. The demo now holds a short timed\nscan for those pickers with the app's words, and only the Other row,\nthen shows the copies. Storage and the TTW file picker get no scan, as\nin the app.\n\nPart of #911",
          "timestamp": "2026-12-08T11:30:52+01:00",
          "tree_id": "4508d5f4d775e594f9fca14d95806dfe03623dd0",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/c946f43b76589ca9a4cc2a33a0af36f10dd852e9"
        },
        "date": 1796725977631,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 2.247625,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 10.579305000000002,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 43.221377999999994,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 4.94877,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 7.216356,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "29139614+renovate[bot]@users.noreply.github.com",
            "name": "renovate[bot]",
            "username": "renovate[bot]"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "3ed12224584a9343cd2029e5b34ff49f049b4395",
          "message": "chore(deps): update jdx/mise-action action to v5.4.0 (#915)\n\nCo-authored-by: renovate[bot] <29139614+renovate[bot]@users.noreply.github.com>",
          "timestamp": "2026-12-08T10:48:59Z",
          "tree_id": "c59175696d2a331643f3ab0c3583d6684c5687bc",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/3ed12224584a9343cd2029e5b34ff49f049b4395"
        },
        "date": 1796727068394,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 2.278304,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 10.680768,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 43.879201,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 5.090654,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 7.845968999999999,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "f6fac6a3ba6a47bbffc3af4731d5623d45002984",
          "message": "fix(setup): say \"Looking for copies on your drives…\" while the pickers scan (#921)\n\nThe scan looks at every drive, not only Steam and GOG libraries, so the\nold line undersold it. The app's pickers and the demo now use the same\nnew words.\n\nPart of #911",
          "timestamp": "2026-12-08T12:43:42+01:00",
          "tree_id": "b9fc3d26ee193ca83036ff72a5efb13eaca90631",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/f6fac6a3ba6a47bbffc3af4731d5623d45002984"
        },
        "date": 1796730341142,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 2.2671560000000004,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 10.592992,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 43.116117,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 5.070619,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 7.047794,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "8793b8284eb89ca0b7c9077ae2082f792983d1dc",
          "message": "chore(deps): install with pnpm and a 7-day minimum release age (#922)\n\npnpm reads minimumReleaseAge from pnpm-workspace.yaml and refuses a release\nyounger than a week; Renovate reads the same setting and adds a vulnerability\nfix to minimumReleaseAgeExclude so the fix installs at once. The lockfile is\nimported from package-lock.json, so resolved versions are unchanged.",
          "timestamp": "2026-12-08T12:52:56+01:00",
          "tree_id": "ad8547b0dfcab3a015bbd712690143744323cbac",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/8793b8284eb89ca0b7c9077ae2082f792983d1dc"
        },
        "date": 1796730903479,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 2.2967679999999997,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 10.705716,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 44.112730000000006,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 5.085064,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 7.72076,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "29139614+renovate[bot]@users.noreply.github.com",
            "name": "renovate[bot]",
            "username": "renovate[bot]"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "d4c43ea4b81bc7f1f76b5209c7b79b5cf70bb188",
          "message": "fix(deps): update rust crate zip to v9.9.0 (#916)\n\nCo-authored-by: renovate[bot] <29139614+renovate[bot]@users.noreply.github.com>",
          "timestamp": "2026-12-08T12:11:08Z",
          "tree_id": "1769627b061da08295b83c55e229f1994cb38c2e",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/d4c43ea4b81bc7f1f76b5209c7b79b5cf70bb188"
        },
        "date": 1796732054294,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 3.055069,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 17.045249,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 55.130538,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 5.152619,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 9.146298,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "830367396b577590c148b2d393b4c90a4dba71cb",
          "message": "fix(gui): LOD names the last build beside the settings' estimate, and TTW asks before it uses a found file (#926)\n\nC8: the LOD card showed one size that was either the last build or the\nestimate of the chosen settings, and a profile switch left the old\nprofile's build on the page. The card now shows \"Last build: {size}\" from\nthe bytes a build wrote (never a file count) beside \"With these settings:\n{estimate}\". A switch clears the old profile's build, quality, settings and\nMod and reads the new one's. A plan or build in flight holds the switch\nuntil it ends, so its answer never lands on the next profile's page.\n\nB36: the TTW watch of the Downloads folder used the first package it found\nwithout asking. It now asks \"Found {file}. Use this file?\" with Use and\nIgnore. An ignored file is not offered again, and leaving the page clears\nthe question along with the watch.\n\nThe demo carries the same words.\n\nCloses #911",
          "timestamp": "2026-12-08T14:50:18+01:00",
          "tree_id": "e12be70b2d6c874e22f637fcb8efae0f82bf865c",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/830367396b577590c148b2d393b4c90a4dba71cb"
        },
        "date": 1796737955227,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 2.2910169999999996,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 10.717093,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 44.734275,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 5.187233,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 8.441569,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "c54c2c558702fc4b1e9661e9b4d5864fc12c6531",
          "message": "test(gui): wait for answers, not frames, in the tests that fail on busy runners (#928)\n\n* test(gui): wait for answers instead of counting frames in the slow tests\n\nPart of #910\n\n* test(gui): the profile menu tests wait until its actions can be pressed\n\nPart of #910\n\n* test(gui): the settings Browse test waits for the save\n\nPart of #910",
          "timestamp": "2026-12-08T15:15:07+01:00",
          "tree_id": "c04f173d8b8ba2925b506f4c5474732bef366b27",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/c54c2c558702fc4b1e9661e9b4d5864fc12c6531"
        },
        "date": 1796739454896,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 2.727475,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 12.801221,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 54.326288,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 5.144888,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 9.06031,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "29139614+renovate[bot]@users.noreply.github.com",
            "name": "renovate[bot]",
            "username": "renovate[bot]"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "378a4d23391110dcc0fa30e9bfdb00208b021878",
          "message": "fix(deps): update rust crate serde_json to v1.0.157 [security] (#930)\n\n* fix(deps): update rust crate serde_json to v1.0.157 [security]\n\n* fix(deps): lock serde_json 1.0.157 past the 7-day publish age\n\n1.0.157 fixes RUSTSEC-2026-0649, -0650 and -0659 and is 35 hours old, so\nRenovate's lockfile update was refused by global-min-publish-age. Locked with\nCARGO_RESOLVER_INCOMPATIBLE_PUBLISH_AGE=allow for this package only.\n\n---------\n\nCo-authored-by: renovate[bot] <29139614+renovate[bot]@users.noreply.github.com>\nCo-authored-by: J.W. Jonkers <info@jorisjonkers.dev>",
          "timestamp": "2026-12-08T14:29:36Z",
          "tree_id": "584e205d3c54b98ec417f73a138b12f2d00d8dac",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/378a4d23391110dcc0fa30e9bfdb00208b021878"
        },
        "date": 1796740340640,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 2.268872,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 10.637186999999999,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 43.414233,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 4.990085,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 7.054159,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "70da53078dfe0a1f815bf84ebc5cd49ca7c842dc",
          "message": "fix(gui): Side by side pictures stop rescanning, and Take pictures says why it cannot (#929)\n\nA65-A67: the pictures card listed its folders again on a timer and could\nkeep the window repainting. It now lists a folder only when a run ends, on\na revisit, or when a listing raced a newer run, and stops once every\nfolder's answer is fresh. \"Take pictures of this version\" is offered only\nfor the newest set of a profile; on an older one it is dimmed and its\nhover says why. A press that starts no run says why instead of doing\nnothing, and pictures are taken for the profile the frame shows.\n\nThe demo mirrors the same rule and words.\n\nPart of #908 (A65, A66, A67)",
          "timestamp": "2026-12-08T15:52:41+01:00",
          "tree_id": "e5bf9d8216e73d16a4a052e3755ed38083dcdf2b",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/70da53078dfe0a1f815bf84ebc5cd49ca7c842dc"
        },
        "date": 1796741716545,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.539404,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 7.014846,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 31.365218,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 2.087224,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 8.487262000000001,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "42458656b1297483eafc73056104f9d5ecb29175",
          "message": "fix(gui): Stability and Benchmarks start only with a read setup, and say why not (#924)\n\n* fix(gui): a palette start on Stability and Benchmarks goes through the Run button's checks\n\nA Run asked for from the command palette took its autostart flag before the\nInstance check and skipped the Run button's gates, so it could do nothing\nwithout a word or test a setup that was never read. Both pages now refuse\nthe button and the palette start through one check and say why: no\nInstance, no mod on, or a run already going. The demo disables both Run\nbuttons with the same reason when no mod is on.\n\nPart of #908 (A59, A73 guard test)\n\n* fix(gui): a setup is shared only once the mod list was read\n\nThe Mods page handed the shell an empty setup before its list was read, so\nStability and Benchmarks treated \"not read yet\" and \"could not be read\" as\n\"no mod is on\". The shell now records whether the list was read, and the\nRun buttons and palette starts say which of the three it is: still being\nread, could not be read (open Installed to see why), or no mod is on.\n\nPart of #908 (A59)\n\n* test(gui): the Play test waits for Home's reads instead of a frame count\n\nPart of #910\n\n* test(gui): the profile chip test waits until Hardcore can be pressed\n\nPart of #910",
          "timestamp": "2026-12-08T16:18:26+01:00",
          "tree_id": "470ec13733f150ea2561903db8b39f0d8fa62a95",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/42458656b1297483eafc73056104f9d5ecb29175"
        },
        "date": 1796743237977,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 2.521765,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 10.621956,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 42.879393,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 4.96292,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 35.306731,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "6b0a63ea2106121e650020e74e518ae7047bdd9e",
          "message": "chore(deps): drop the serde_json advisory ignores now that 1.0.157 is in (#931)\n\nserde_json 1.0.157 (#930) fixes RUSTSEC-2026-0649, -0650 and -0659, so the\nignores held \"until 2026-12-14\" go from deny.toml and the GUI workspace's\ndeny.toml. The two audit.toml files existed only for them and are removed.\n\nThe publish-age comment in .cargo/config.toml now says how a security fix\ngets past the 7-day age: pin the patched version with\n`cargo update --precise`, as Renovate's vulnerability PRs do, instead of\nignoring the advisory until the age passes.",
          "timestamp": "2026-12-08T16:51:10+01:00",
          "tree_id": "82491f0c1ada28ef9846668594c71d20ad0cdc7d",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/6b0a63ea2106121e650020e74e518ae7047bdd9e"
        },
        "date": 1796745222879,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 2.9384490000000003,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 13.875789,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 57.147402,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 6.631306,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 9.416754,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "b5fddc149e05f0f002ba6022fd85ddbce7b4e324",
          "message": "docs: note how a vulnerability fix gets past the 7-day release age (#946)",
          "timestamp": "2026-12-08T17:43:30+01:00",
          "tree_id": "68aa712dc702b1c7f479a38fc22ff2816eb0fe72",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/b5fddc149e05f0f002ba6022fd85ddbce7b4e324"
        },
        "date": 1796748346973,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.18924,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 5.334119,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 24.470994,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 1.511534,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 5.364929,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "36dfe0947b79e6f71dad76e98dca572e57d1c111",
          "message": "fix(ci): nv-rs on Rust 1.100.1, and accept main's zip and toml_parser lock drift (#953)\n\n* fix(ci): accept main's zip 9.9.0 and toml_parser 1.1.7 lock drift\n\n* chore(deps): move components/nv-rs to Rust 1.100.1 (JorisJonkers-dev/nv-rs#1241)",
          "timestamp": "2026-12-08T22:51:39+01:00",
          "tree_id": "88f2079a316bf176709a1ccc44d7d9d999700958",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/36dfe0947b79e6f71dad76e98dca572e57d1c111"
        },
        "date": 1796766822015,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.1700160000000002,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 5.360587,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 24.338931000000002,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 1.5065140000000001,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 5.2583150000000005,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "29139614+renovate[bot]@users.noreply.github.com",
            "name": "renovate[bot]",
            "username": "renovate[bot]"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "30cfcb69744cfb80786abfb4316e504fa5395b49",
          "message": "chore(deps): update github actions dependencies (#1020)\n\nCo-authored-by: renovate[bot] <29139614+renovate[bot]@users.noreply.github.com>",
          "timestamp": "2026-12-09T04:17:06Z",
          "tree_id": "95869b7a913d8f09784f37e384b932ec0dcaa3f3",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/30cfcb69744cfb80786abfb4316e504fa5395b49"
        },
        "date": 1796789974922,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.192259,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 5.4126959999999995,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 24.700237,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 1.517952,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 5.008287999999999,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "b51c1a986fc3345a2cd95b25811e1b372a6e07bb",
          "message": "fix(load-order): masters get no group notes against non-masters and the engine's extenders count as met (#1057)\n\n* fix(load-order): masters get no group notes against non-masters and the engine's extenders count as met\n\nMoves loot-rs to main with its master-partition fix (loot-rs#138) and nvmod-rs to main with its\nengine-provided extender fix (nvmod-rs#330). Adds a test of the Load order sort on an nv-rs Instance\nshaped like a real profile, through the service the Load order page uses: masters in a later group\nload first with no group note, and xNVSE, which the engine builds in, is provided by the engine.\n\n* chore(deps): refresh both lock files for the nvmod-rs move\n\n* chore(deps): take loot-rs v0.11.2, in the Toolbox and in nvmod-rs\n\nThe Toolbox's loot-rs git dependency and the loot-rs submodule move to tag\nv0.11.2. nvmod-rs moves to the commit of JorisJonkers-dev/nvmod-rs#333,\nwhich takes the same tag, so one copy of loot-rs is built.\n\n* chore(deps): move nvmod-rs to its main commit that takes loot-rs v0.11.2\n\n* test(gui): the engine rules test passes the workspace lints",
          "timestamp": "2026-12-09T20:08:04+01:00",
          "tree_id": "6cf5866af0449d35d071ad718cbb81b31ad54685",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/b51c1a986fc3345a2cd95b25811e1b372a6e07bb"
        },
        "date": 1796843470368,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 2.660712,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 12.649202,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 49.998251,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 4.943890000000001,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 7.144862,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "9b308450f630e1f83e559d3563ccca11291a69bb",
          "message": "ci: call github-workflows at its major tag (#1086)\n\nEvery release of github-workflows moves its major tag, so @v1 runs the\nnewest release that keeps the interface, and a change there reaches this\nrepository without a bump pull request. A breaking change releases v2,\nwhich Renovate proposes here as a major update.",
          "timestamp": "2026-12-10T13:53:27+01:00",
          "tree_id": "f5d766f943ac79677507f18e054127263d5e2bce",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/9b308450f630e1f83e559d3563ccca11291a69bb"
        },
        "date": 1796907577295,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 3.4674329999999998,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 16.537815000000002,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 64.98587,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 6.351268,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 8.885631,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "290081373+jorisjonkers-dev-agents[bot]@users.noreply.github.com",
            "name": "jorisjonkers-dev-agents[bot]",
            "username": "jorisjonkers-dev-agents[bot]"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "066d8cc26c5a3010e846247df08391ef9c45dccf",
          "message": "chore(deps): bump nv-rs to 0.30.0 (#1087)\n\nCo-authored-by: jorisjonkers-dev-agents[bot] <290081373+jorisjonkers-dev-agents[bot]@users.noreply.github.com>",
          "timestamp": "2026-12-10T22:20:25Z",
          "tree_id": "0f75d107007d6a9ad791f50250e1d50ba3a545f1",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/066d8cc26c5a3010e846247df08391ef9c45dccf"
        },
        "date": 1796941381939,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.773887,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 8.331415999999999,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 36.118135,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 2.149083,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 7.673262,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "29139614+renovate[bot]@users.noreply.github.com",
            "name": "renovate[bot]",
            "username": "renovate[bot]"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "72d01366babf0bcc546c94e37b10dfeb570bc700",
          "message": "chore(deps): pin jorisjonkers-dev/github-workflows action to v1.2.0 (#1088)\n\nCo-authored-by: renovate[bot] <29139614+renovate[bot]@users.noreply.github.com>",
          "timestamp": "2026-12-11T04:32:47Z",
          "tree_id": "39698c9975c9dbf2f2e3d4a299a8909b2261f7a0",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/72d01366babf0bcc546c94e37b10dfeb570bc700"
        },
        "date": 1796963695359,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 2.690452,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 12.840189,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 50.271209,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 4.9566159999999995,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 7.116423,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "60f93fd9ed343910e477c9bda24c9e6bf150ebb7",
          "message": "ci: call github-workflows at its major tag again (#1089)\n\nRenovate pinned the calls to an exact release, so this repository\nstopped getting the releases v1 moves to.",
          "timestamp": "2026-12-11T10:26:26+01:00",
          "tree_id": "0f75d107007d6a9ad791f50250e1d50ba3a545f1",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/60f93fd9ed343910e477c9bda24c9e6bf150ebb7"
        },
        "date": 1796981308763,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 2.6660350000000004,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 12.827203,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 50.120573,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 5.0642450000000006,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 7.070879000000001,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "ebdbb96b20bdc9ccbce38b3651b668d36b641f95",
          "message": "fix(addons): an add-on plugin without the master flag never goes among the masters (#1058)\n\nThe add-on step put its plugin right after its trigger. When the trigger is a master and the add-on's\nplugin is not (Raul Small Lamp Glow.esp after Street Lights TTW.esm), that left a non-master listed\namong the masters, where the game does not load it. It now goes after the last master that follows\nthe trigger; a master add-on plugin, or one with a non-master trigger, still goes right after it.",
          "timestamp": "2026-12-12T22:38:29+01:00",
          "tree_id": "1328029708f8312f9b4689522c1823c0fbc4c864",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/ebdbb96b20bdc9ccbce38b3651b668d36b641f95"
        },
        "date": 1797111629233,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 2.6987550000000002,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 12.950990000000001,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 51.115803,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 4.979141,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 7.385216,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "800a1070d7cf0eaa5734d6b2472b59e204907b8c",
          "message": "fix(gui): line up the Game installations rows and show the end of a long path (#966)\n\nThe Game installations rows line up, and a path that does not fit its field shows its end with the start elided while the field is not being edited.",
          "timestamp": "2026-12-12T23:05:14+01:00",
          "tree_id": "c09725dd8457db313451754544ae8c5f39397093",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/800a1070d7cf0eaa5734d6b2472b59e204907b8c"
        },
        "date": 1797113236933,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.491858,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 6.694651,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 28.574898,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 1.5984269999999998,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 6.3780269999999994,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "0a8bba9c40a2be432d7ff3831fb1583c9d57fc24",
          "message": "fix(gui): groups fold and remember their state per page and profile (#1011)",
          "timestamp": "2026-12-12T23:35:43+01:00",
          "tree_id": "2584fab1197057b22d0470abf0e70863672ee27a",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/0a8bba9c40a2be432d7ff3831fb1583c9d57fc24"
        },
        "date": 1797115064719,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 2.714066,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 13.245823,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 53.261362999999996,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 5.482943,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 8.038985,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "7cc1d0c6f0ab37d248d7765beca6de248dcc6c9d",
          "message": "feat: land the December try build (job bar, stability, LOD, collections, design demo) (#1091)\n\nLands the December try build in main as one change, with main merged in and the fixes its first full CI run needed.\n\nJobs and progress: every long job draws one shared job bar with step, time and percentage; running jobs show in the sidebar and as one snackbar each; quitting stops every running job.\nStability tests: a Rapid test beside the Extended test, one stability block, a log with real times, Export log and a run picker.\nLOD: staleness is checked in the background, one answer to whether the LOD is current, plugins with missing masters are left out and named.\nCollections and mods: a collection's mods land in its groups, manual downloads are picked up, every download run says how it ended, pages follow app-wide change events.\nBenchmarks: modes, settings and routes; navigation routes between pages.\nUpdates and keys: the Mac app restarts as a new instance, a local build offers no updates, a started raul takes the Nexus key on stdin.\nComponents: lodwright-rs, loot-rs, nvmod-rs and ttwright-rs move to their latest main.\nDesign demo: the Vue design demo (docs/design/demo-vue) with its CI job.\n\nLands #955, #973, #975, #976, #977, #978, #979, #998, #1005, #1007, #1008, #1009, #1010, #1012, #1013, #1014, #1015, #1019, #1026, #1031, #1032, #1033, #1041, #1042, #1047, #1048, #1054, #1056, #1059.",
          "timestamp": "2026-12-13T09:21:36+01:00",
          "tree_id": "91adbce420b30b3e567b84770fd8ea3c1d659b32",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/7cc1d0c6f0ab37d248d7765beca6de248dcc6c9d"
        },
        "date": 1797150260199,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 3.9516020000000003,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 19.296644,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 60.91758,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 5.126603,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 8.985781999999999,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "290081373+jorisjonkers-dev-agents[bot]@users.noreply.github.com",
            "name": "jorisjonkers-dev-agents[bot]",
            "username": "jorisjonkers-dev-agents[bot]"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "be8bc581082da983662070a46fbdb2947f4ddb49",
          "message": "chore(main): release 0.12.0 (#896)\n\nCo-authored-by: jorisjonkers-dev-agents[bot] <290081373+jorisjonkers-dev-agents[bot]@users.noreply.github.com>",
          "timestamp": "2026-12-13T09:51:35+01:00",
          "tree_id": "5e220d45b846b20c27199dddc8f73d408ff51e3e",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/be8bc581082da983662070a46fbdb2947f4ddb49"
        },
        "date": 1797152006345,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 2.189995,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 10.456304,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 39.587650000000004,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 3.9601089999999997,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 6.196464,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "330d198080bc42df4bda57fa7fec902757eddda4",
          "message": "feat(gui): the design demo's component set on egui, foundation and the first 33 components (#1094)\n\nAdds crates/raul-gui/src/ui: the shared ground (tokens, types, context, grid, state, test helpers) and the 33 components of the Vue design demo that depend on nothing else, each the 1:1 port of its Ui*.vue, with seven icons and the ui_gallery example. No page uses them yet. Part 1 of 4.",
          "timestamp": "2026-12-13T11:22:20+01:00",
          "tree_id": "17d1fd3e48dbf45ef9b6d742870af6da84cb54e1",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/330d198080bc42df4bda57fa7fec902757eddda4"
        },
        "date": 1797157487195,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.555484,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 7.266069,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 32.028423000000004,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 1.810526,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 6.326548000000001,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "1dae95153637ec6bd56c7ce8ca8433fcbe24007c",
          "message": "feat(gui): 26 more components of the design demo on egui (#1097)\n\nPart 2 of 4 of the component set in crates/raul-gui/src/ui: the 26 components built on the first part, among them dialog, field, row, select, section, toolbar and window. Each is the 1:1 port of its Ui*.vue with behaviour tests in its own file. No page uses them yet.",
          "timestamp": "2026-12-13T11:50:44+01:00",
          "tree_id": "e404e0d89074cf30fd305f4489c1f3d70139861f",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/1dae95153637ec6bd56c7ce8ca8433fcbe24007c"
        },
        "date": 1797159186403,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.330463,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 6.015551,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 26.493851999999997,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 1.484038,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 4.868694,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "503e8793da2566614bb67e4d35b5a300303055da",
          "message": "feat(gui): 25 more components of the design demo on egui (#1099)\n\nPart 3 of 4 of the component set in crates/raul-gui/src/ui: the 25 components built on the first two parts, among them rows, group, page, tabs, top bar, folder, footer and notice. Each is the 1:1 port of its Ui*.vue with behaviour tests in its own file. No page uses them yet.",
          "timestamp": "2026-12-13T12:05:49+01:00",
          "tree_id": "178010759fd323daf935dfffc823a9d5edbd168b",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/503e8793da2566614bb67e4d35b5a300303055da"
        },
        "date": 1797160112990,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 3.2125589999999997,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 15.215404,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 61.131759,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 5.164197,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 9.467366,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "c35539b2aa1f59a03e1083eaf325e1b8472b6947",
          "message": "feat(site): guided tour and published demo move to the Vue design demo (#1104)\n\n* feat(design): name what the guided tour points at in the Vue demo\n\nControls the tour highlights carry a data-tour attribute, set on the components (a prop where the\nattribute has to reach an inner element), so a restyle cannot break the tour. A read-only\nwindow.__raulTour.snapshot() hands the tour the demo's state as plain data instead of letting\nthe site reach into the demo's variables.\n\n* feat(site): the guided tour drives the Vue design demo\n\nThe tour reads the demo through window.__raulTour.snapshot() and highlights by data-tour,\nwith lists of selectors that move the ring on to the control that opens the next one (a menu,\na folded group). The steps and their checks stay; the words change where the Vue demo\nnames or places a control differently (the setup buttons, Undo in More actions, the Built in\ngroup, the changes bar). The ring scrolls again when it moves on to another control.\n\n* build(site): publish the Vue design demo instead of the legacy demo\n\npages.yml builds docs/design/demo-vue and site/build.py copies its index.html to /demo/app/.\nThe path triggers follow: the Vue demo and the legacy sources it inlines.\n\n* test(site): walk the whole tour against the Vue design demo\n\nEvery step is driven through the same data-tour attributes the tour highlights, and each\nhighlight must land on a visible element inside the demo that carries one.\n\n* docs(design): the Vue demo is the design standard\n\nThe README, the contributing page and the delegate brief name docs/design/demo-vue, not the\nlegacy demo, and say how the guided tour reads and points at the demo.",
          "timestamp": "2026-12-13T12:13:05+01:00",
          "tree_id": "65744b38c6d8204433bc061040052ae7e45d54ab",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/c35539b2aa1f59a03e1083eaf325e1b8472b6947"
        },
        "date": 1797160545345,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.799608,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 8.327809,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 35.984749,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 2.144635,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 7.889474000000001,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "cfdb84b934b8175bb6ea8e5b1abb29b16b1d6ef6",
          "message": "test(gui): the engine's log test waits for the last live line before it reads the log (#1098)\n\nThe fake engine sends four log lines one after the other. The test waited for the second and then read the log for the third and fourth, which can arrive a frame later. It now waits for the last line; every assertion stays.",
          "timestamp": "2026-12-13T12:20:50+01:00",
          "tree_id": "0ceb2a3412ac20cf3668dce784634897ce217379",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/cfdb84b934b8175bb6ea8e5b1abb29b16b1d6ef6"
        },
        "date": 1797161016861,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 3.1610050000000003,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 15.045437999999999,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 60.986002,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 5.09373,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 8.818698999999999,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "dcc0103a350b79b102a1806586b31c607f307428",
          "message": "feat(modlist): bundle Essentials, Beautiful Lite and Vanilla+ (#1103)\n\nThree more lists ship with raul, each a subset of Beautiful with references only: Essentials (49 mods), Beautiful Lite (77) and Vanilla+ (98), all on Tale of Two Wastelands. They are registered beside Beautiful, so every raul modlist command and the Collections page offer them. Tests hold every entry equal to Beautiful's entry with the same id, so a fix to Beautiful that is not carried over fails by name. Replaces #1068.",
          "timestamp": "2026-12-13T12:46:37+01:00",
          "tree_id": "5015870bc256d785b97901ca96d025f29072d4e6",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/dcc0103a350b79b102a1806586b31c607f307428"
        },
        "date": 1797162557904,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 3.496339,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 16.503367,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 65.107566,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 6.555072,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 8.781924,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "f3518117bc87b39d301cb68f90972b1739389511",
          "message": "feat(modlist): drop NVAC, update versions and replace superseded mods in the bundled lists (#1106)\n\nNVAC leaves all four lists: it hides out-of-memory crashes from the crash logger. Seventeen mods move to their newest main file as Nexus lists it. Four superseded mods are replaced: Windows Ambient Light at Night by WALaNE, Wasted Mojave by Curated Rock LOD, Contrasted LOD Noise by Special Series LODN, and Clean Companion Wheel by Companion Wheel Extender with Reinvented the (Companion) Wheel. The subsets follow Beautiful. File data comes from raul modlist fill; none of it was tried in a game.",
          "timestamp": "2026-12-13T13:31:33+01:00",
          "tree_id": "2f48f20a2bbbce5780978d726a18f6a014e39cc5",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/f3518117bc87b39d301cb68f90972b1739389511"
        },
        "date": 1797165255767,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.835115,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 8.507862999999999,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 37.463925,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 2.153055,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 8.2047,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "b77535626144b3d9c96c834d95b2e6d1102278fc",
          "message": "feat(gui): build the window's frame from the ui components (#1107)\n\nThe window's frame (top bar, sidebar, page container, footer) is now drawn with the ui components and follows the design demo: 184 point sidebar with dots, Back and Forward with Alt+Left and Alt+Right, search named Search (Ctrl K), the Setup chip and step bar in the wizard. Pages still run through an adapter until each is ported. Inter Medium and Bold are bundled for the 500 and 700 weights, and an end-aligned slot is in place in its first frame. The gallery gains a Shell and pages section that shows the shell around every page fixture. docs/design/README.md describes how a page is ported.",
          "timestamp": "2026-12-13T14:00:12+01:00",
          "tree_id": "f9073258e3eafee3033dde0dfe15e60cd7007af3",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/b77535626144b3d9c96c834d95b2e6d1102278fc"
        },
        "date": 1797166935188,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 2.2034,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 10.947676999999999,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 40.47895,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 4.1924079999999995,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 6.947169,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "7eeedb63528ea5b46d03660b3b26dde23ceba8af",
          "message": "feat(gui): build the Collections page from the ui components (#1109)\n\nDraws the Collections page through the egui ui components from an owned snapshot, removes the old drawing code and the legacy adapter for this page, and makes the page, the tabs and the time bar counts fit the smallest window. Closes #1102.",
          "timestamp": "2026-12-13T19:44:27+01:00",
          "tree_id": "7733c89996cc55e06e2bc7cca6fa706b786d9757",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/7eeedb63528ea5b46d03660b3b26dde23ceba8af"
        },
        "date": 1797187576356,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 2.180068,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 10.481263,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 39.763093999999995,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 3.9427790000000003,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 6.174589999999999,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "f6e53be679fca44d656b48d11c4c5abef1914fa0",
          "message": "feat(mods): draw the Installed page with the ui components\n\nThe Installed page is drawn from view data with the egui ui components and gives its frame through Page::frame, the seam Collections uses. Long lists are windowed, the install dialog is built from components and keeps its buttons in view, and the page fits a 402 point window. About 1700 lines of old drawing code are gone.",
          "timestamp": "2026-12-13T21:37:46+01:00",
          "tree_id": "7439a076125e92af1af2352a8c8a8bf20b1dd207",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/f6e53be679fca44d656b48d11c4c5abef1914fa0"
        },
        "date": 1797194399873,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.329006,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 5.994081,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 26.707417,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 1.4902039999999999,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 5.020757,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "54f613a0e96338114e04c680a4f845f3638e36dc",
          "message": "feat(load-order): draw the Load order page with the ui components (#1113)\n\nThe Load order page is built from view data with the shared ui components and gives its frame through Page::frame, like Collections and Installed. Status gains a wrap option for long masterlist messages. The old drawing code is deleted; the page fits the 402 point window.",
          "timestamp": "2026-12-13T22:43:51+01:00",
          "tree_id": "abb6824d584bb6e91dd746788494b2d741f5e9f5",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/54f613a0e96338114e04c680a4f845f3638e36dc"
        },
        "date": 1797198372046,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 2.700524,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 12.811112,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 50.377882,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 5.089057,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 7.4874659999999995,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "5082d30908a49c46a2f93dca14443f722590ad86",
          "message": "feat(versions): draw the Versions page with the ui components\n\nThe profile Versions page is built from the shared ui components in the frame's slots: page bar with search and status filter, sortable list with Restore, Compare and a delete menu, pager, and the floating unsaved-changes bar. Restore, Use and Delete ask first; the delete lists what goes. section_words moves out of Load order into the About and Update page. Checked with unit and integration tests, fits-window, gallery, clippy and the full GUI test run.",
          "timestamp": "2026-12-13T23:01:46+01:00",
          "tree_id": "e8d07c24e00e5ce8cb49364c49072f6b98805ab3",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/5082d30908a49c46a2f93dca14443f722590ad86"
        },
        "date": 1797199445804,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.3536869999999999,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 6.065671,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 26.98114,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 1.49061,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 5.197148,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "6f20c67168203c445efa7874dc0be9b35fe547fe",
          "message": "refactor(gui): draw the LOD page with the ui components (#1115)\n\nThe LOD page is drawn through Page::frame with the shared ui components: tabs Build, Settings, Plugins and History. The old LOD settings flow page is folded into the Settings tab and Flow::LodSettings is removed. The old drawing code is deleted.",
          "timestamp": "2026-12-13T23:55:29+01:00",
          "tree_id": "9a9d53187f5beaa1b7d7e1ae1df6750f378026b4",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/6f20c67168203c445efa7874dc0be9b35fe547fe"
        },
        "date": 1797202695859,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 3.1959720000000003,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 15.322021999999999,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 62.662804,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 5.41085,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 9.773335,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "6e8a469a2c065134767e4a944806276d09d32480",
          "message": "refactor(game-settings): draw the Game settings page with the ui components (#1116)\n\nGame settings is drawn through Page::frame from a snapshot, like the other ported pages: view.rs holds the plain data, slots.rs the drawing. Save changes is the main button and Discard sits in the menu. The shared ini component stacks files over lines below 600 pt so the page fits the smallest window. The old drawing code is deleted. Checked with the full GUI suite, clippy and fmt locally and on CI.",
          "timestamp": "2026-12-14T01:10:55+01:00",
          "tree_id": "062d545339f5e28ecef686cbeb459f8b30338b53",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/6e8a469a2c065134767e4a944806276d09d32480"
        },
        "date": 1797207181653,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 2.186567,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 10.421652,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 40.991782,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 4.0428310000000005,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 6.676152999999999,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "29139614+renovate[bot]@users.noreply.github.com",
            "name": "renovate[bot]",
            "username": "renovate[bot]"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "f6c145ed39aa945916499ede7969aeac6eea4252",
          "message": "chore(deps): lock file maintenance (#1119)\n\nCo-authored-by: renovate[bot] <29139614+renovate[bot]@users.noreply.github.com>",
          "timestamp": "2026-12-14T00:27:42Z",
          "tree_id": "8b033b03caf717ac28e3ad4088c86bbf85055a84",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/f6c145ed39aa945916499ede7969aeac6eea4252"
        },
        "date": 1797208198832,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.333497,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 5.994181,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 26.654503,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 1.484167,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 4.855075,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "0f6de43d629b5a6918db2d91519fbedfaed0311f",
          "message": "test(gui): wait on state, not frame counts, in two flaky dialog tests (#1120)\n\nThe failed-mod queue test now waits on the recorded install with a deadline instead of ending its wait silently. The smallest-window test waits for the archive picture and the dialog to take its size before measuring Next. Fixes #1111, fixes #1114.",
          "timestamp": "2026-12-14T01:39:48+01:00",
          "tree_id": "f8a2c142eb6be4026e3a33055ae8a280f3ba3846",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/0f6de43d629b5a6918db2d91519fbedfaed0311f"
        },
        "date": 1797208901941,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 2.164446,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 10.425979,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 39.430472,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 4.011374,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 6.133401,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "fdce53de5649474c970d481df10543de2ea29ed5",
          "message": "refactor(benchmarks): draw the Benchmarks page with the ui components (#1118)\n\nThe Benchmarks page now has the demo's four tabs (Overview, History, Settings, Routes), built from the shared ui components through the page frame: Run split button with the game window and run settings in its menu, job card, stat tiles, history chart, sortable paged history, the game options as settings rows (editable under Custom) and the route maps. The old chart and route map painters are deleted. Checked with unit and end-to-end tests, clippy and fmt.",
          "timestamp": "2026-12-14T01:51:56+01:00",
          "tree_id": "5788dce51ab387c188d11bebae6ab77d48783ef7",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/fdce53de5649474c970d481df10543de2ea29ed5"
        },
        "date": 1797209634833,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 2.258141,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 10.907760000000001,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 39.855303,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 4.2189250000000005,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 6.2281070000000005,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "29139614+renovate[bot]@users.noreply.github.com",
            "name": "renovate[bot]",
            "username": "renovate[bot]"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "573af2dd2da2bc6cf5b2efc38129a3046062cce5",
          "message": "chore(deps): lock file maintenance (#1123)\n\nCo-authored-by: renovate[bot] <29139614+renovate[bot]@users.noreply.github.com>",
          "timestamp": "2026-12-14T00:56:44Z",
          "tree_id": "4077ae4987292e4199b35e27046ef2b53994aa7c",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/573af2dd2da2bc6cf5b2efc38129a3046062cce5"
        },
        "date": 1797209961890,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 3.1436849999999996,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 14.970981,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 61.060807000000004,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 5.234331,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 9.060254,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "a3e3e15fd4c39aa0bf5bf23b5569f8b38a453568",
          "message": "refactor(gui): draw Side by side with the shared ui components\n\nThe Side by side page is drawn through Page::frame with the shared ui components and matches the demo's page. The old drawing code is gone; the tests read the new roles. Checked with the page's unit tests, the end-to-end tests, clippy and CI.",
          "timestamp": "2026-12-14T02:41:16+01:00",
          "tree_id": "9a10a95d113bda58529e833fc54ced41cdc50d48",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/a3e3e15fd4c39aa0bf5bf23b5569f8b38a453568"
        },
        "date": 1797212641816,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.8234970000000001,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 8.20565,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 36.742351,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 2.153095,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 7.808097,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "f7273fa8eb971807149c52b30ca37339abc6684d",
          "message": "refactor(stability): draw the Stability page with the ui components (#1125)\n\nThe Stability page is drawn through the frame seam with the shared ui components: Overview, Log and History tabs, Run as the split button with Rapid and Extended, Export log in the more menu. The old card and log card are removed. Locations and the per-location chart are not built: the app keeps no time per location.",
          "timestamp": "2026-12-14T03:02:58+01:00",
          "tree_id": "a97e01de93ff97d28fd8b3d88d4b2f45aab9e6ce",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/f7273fa8eb971807149c52b30ca37339abc6684d"
        },
        "date": 1797213942088,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 3.18329,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 15.084183,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 61.709004,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 5.295028,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 9.47556,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "29139614+renovate[bot]@users.noreply.github.com",
            "name": "renovate[bot]",
            "username": "renovate[bot]"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "6949423e38d09d3ac3b74eed0ebb8c6133db4506",
          "message": "chore(deps): update dependency pnpm to v12.27.0 (#1128)\n\nCo-authored-by: renovate[bot] <29139614+renovate[bot]@users.noreply.github.com>",
          "timestamp": "2026-12-14T02:08:17Z",
          "tree_id": "71f17d21caa038f5b0492a984757b7ec1e22dd51",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/6949423e38d09d3ac3b74eed0ebb8c6133db4506"
        },
        "date": 1797214240308,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.360952,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 6.077953,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 26.704851,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 1.507301,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 5.159689999999999,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "5d713234f582bd864c3896b67db3c44303f1bb9e",
          "message": "refactor(gui): draw the System page with the shared ui components (#1129)\n\nThe About and Update page draws through the Page frame seam with the shared ui components: an Updates tab with notices, job cards and rows, and a Folders tab with the folder component. The old drawing code is removed.",
          "timestamp": "2026-12-14T03:40:51+01:00",
          "tree_id": "8fb96372d07f11224d73866b1982d0f4393c2c47",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/5d713234f582bd864c3896b67db3c44303f1bb9e"
        },
        "date": 1797216195926,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.3172220000000001,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 6.064881000000001,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 26.650333,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 1.502131,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 4.975789000000001,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "c7334293a82a5bc60157bff0c8467c3714de2827",
          "message": "fix(gui): make main's GUI tests green again after the System page port (#1132)\n\nWait for the notice's own Details link in the Versions hang test, and draw only the log lines in view so a log of 5000 lines is fast under coverage.",
          "timestamp": "2026-12-14T04:56:04+01:00",
          "tree_id": "6ca07834c478e4bfad75dba603c66123fe6340c8",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/c7334293a82a5bc60157bff0c8467c3714de2827"
        },
        "date": 1797220696618,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 2.4022409999999996,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 11.658328000000001,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 44.905234,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 4.261705,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 8.025583,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "3314c280c240978fb0585f51108b0265989bc128",
          "message": "refactor(gui): draw the Doctor from the ui components\n\nThe Doctor is drawn from the shared ui components as in the demo. The frame's body now leaves the page-end room and reports its scroll, so ported pages are checked by the same scroll rule as the old ones.",
          "timestamp": "2026-12-14T06:11:31+01:00",
          "tree_id": "28981e81bcef8ecf18b316ac1bb2c1c898f7522b",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/3314c280c240978fb0585f51108b0265989bc128"
        },
        "date": 1797225273592,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 3.185248,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 15.319014000000001,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 62.229468000000004,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 5.211507,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 9.940002999999999,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "1a30a5188dfdaedb2747be53fc4b3576f2eb2b15",
          "message": "refactor(gui): draw the Settings page with the shared ui components (#1131)\n\nSettings draws through the Page frame seam with the Group, Folder, Switch and Nexus row components, as the demo page does. The folder rows are shared with the System page, and the helpers other pages took from Settings move to pages::shared. The About row and the TTW installer path field go, as the demo drops them.",
          "timestamp": "2026-12-14T07:07:23+01:00",
          "tree_id": "7ef58d1069d10e9259db0dac16a9f6e47df2efc7",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/1a30a5188dfdaedb2747be53fc4b3576f2eb2b15"
        },
        "date": 1797228577876,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.340943,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 6.1481390000000005,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 26.958289999999998,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 1.4935829999999999,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 5.084024,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "5b1549331580fd59e18f114c226eb2c4a4f33cc9",
          "message": "test(gui): measure more than 100 pages in the page-end scroll check again (#1134)\n\nRestores the floor of the page-end scroll check to 100. Since #1130 the frame's body writes the scroll probe, so ported pages are measured as well; lowering it to 70 in #1131 was not needed. Checked locally and on CI.",
          "timestamp": "2026-12-14T07:26:56+01:00",
          "tree_id": "96635ed543dce3b2820cfaf8519aaabdc009657c",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/5b1549331580fd59e18f114c226eb2c4a4f33cc9"
        },
        "date": 1797229782164,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.820395,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 8.278327,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 36.887983999999996,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 2.1397429999999997,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 8.245531,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "55f60983c98b99b01ecfee49bd9f3d5489811816",
          "message": "refactor(gui): draw Home with the shared ui components (#1133)\n\nHome is drawn through the Page::frame seam with StateHero, JobCard, Notice, Rows, Section and the shared untested snack, matching the demo. The old drawing code and the floating banner are gone.",
          "timestamp": "2026-12-14T08:09:07+01:00",
          "tree_id": "27c8353ed92baf473edf03f04b798822d2c47674",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/55f60983c98b99b01ecfee49bd9f3d5489811816"
        },
        "date": 1797232275629,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 2.650542,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 12.722461,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 49.944593000000005,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 5.074109,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 6.888275999999999,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "d6f79b7ca3d5a7a7c1285ccc4e2ed37294d6254c",
          "message": "chore(deps): allow GPL-3.0-only crates in the licence check (#1136)\n\nttwright-rs 0.7.0 and nv-scene publish under GPL-3.0-only, the Toolbox's own licence. Add the id to both cargo-deny allow lists so the ttwright-rs bump passes the licence check.",
          "timestamp": "2026-12-14T09:25:32+01:00",
          "tree_id": "3f4d7533e133dbf34df3d8ec20c4a17497509ca0",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/d6f79b7ca3d5a7a7c1285ccc4e2ed37294d6254c"
        },
        "date": 1797236894721,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 3.2543659999999996,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 15.460143,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 62.71656,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 5.360372000000001,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 9.634099,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "290081373+jorisjonkers-dev-agents[bot]@users.noreply.github.com",
            "name": "jorisjonkers-dev-agents[bot]",
            "username": "jorisjonkers-dev-agents[bot]"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "093554a9409061bbcb6606c943ed4ef558a7472d",
          "message": "chore(deps): bump ttwright-rs to 0.7.0 (#1108)\n\nCo-authored-by: jorisjonkers-dev-agents[bot] <290081373+jorisjonkers-dev-agents[bot]@users.noreply.github.com>\nCo-authored-by: Joris Wouter Jonkers <74975850+ExtraToast@users.noreply.github.com>",
          "timestamp": "2026-12-14T08:50:24Z",
          "tree_id": "271c0ff9e45fba5259864f549f2f3b64176a6602",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/093554a9409061bbcb6606c943ed4ef558a7472d"
        },
        "date": 1797238392478,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 3.113935,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 14.884549999999999,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 60.808456,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 5.042676999999999,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 9.229753,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "724582a018706441932d81d592a15eaa7fa8c7e9",
          "message": "refactor(gui): draw the TTW page with the shared ui components\n\nThe TTW page is one panel as in the demo: the Fallout 3 folder, the installer file with Get the file, and the TTW row with Install, stages and notices. Install checks with a dry run, then installs; Resume and Try again sit on the row. The report helpers moved to the shared page helpers, and StepProgress can slide for a phase of unknown share.",
          "timestamp": "2026-12-14T10:32:26+01:00",
          "tree_id": "717bb727173bbfbc72ce5d7b4cdfbb2b1b57f1d3",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/724582a018706441932d81d592a15eaa7fa8c7e9"
        },
        "date": 1797240906917,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.773893,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 8.209585,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 35.653873000000004,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 2.0865229999999997,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 7.731388,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "a0e37e25ae00ebae3f5b17a1a57f2449e0576647",
          "message": "refactor(gui): build the Setup wizard from the ui components (#1137)\n\nThe Setup wizard is drawn from the shared Stepper, StepNav, Folder, FindBar, Choice, Notice, StepProgress, LodHero and NexusRow, as the demo's steps are. Old hand drawn pages removed; tests moved to the shared components' labels and the demo's geometry.",
          "timestamp": "2026-12-14T12:12:55+01:00",
          "tree_id": "2dac5dde3241b646096873c04aed1747a19dc347",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/a0e37e25ae00ebae3f5b17a1a57f2449e0576647"
        },
        "date": 1797246944935,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 3.175527,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 15.088899,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 61.051863999999995,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 5.018683,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 9.120161999999999,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "8d5934c5ab5dbe77bff9866458e7b916bdfc6c90",
          "message": "test(gui): wait on exact state in two flaky GUI tests (#1139)\n\n* test(gui): wait on the state the failed-event test asserts on, not a fixed number of frames\n\nThe test checked the second row's reason, the log button and the log's words after a fixed few frames, so a slower runner looked before the rows had opened or the run's later lines had come in. Each now waits for what it needs with a deadline.\n\nChecked: 20 runs in a row pass.\n\nFixes #1121\n\n* test(gui): let the shell's startup reads answer before the idle-repaint check measures\n\nThe check slept 300 ms and then judged; on a slow runner the shell's own reads (addons list, mods unlisted) answered later and their frame counted as a repaint. It now waits until every job has ended and a frame has taken the answers without starting another, with a deadline. What counts as a repaint is unchanged, and every fixture is still checked. This also drops a 300 ms sleep per fixture: the test goes from about 130 s to about 55 s here.\n\nChecked: 20 runs in a row pass.\n\nFixes #1138",
          "timestamp": "2026-12-14T12:43:42+01:00",
          "tree_id": "475e6e7282e339d0dc7fc54ea534ed2354a17fb4",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/8d5934c5ab5dbe77bff9866458e7b916bdfc6c90"
        },
        "date": 1797248755242,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.333655,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 6.1328759999999996,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 27.137183,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 1.499313,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 5.255523,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "c4ddc4b1e1ced397adc438c0dd854d91e2519a2b",
          "message": "refactor(gui): remove the old page adapter\n\nAll 15 pages draw through Page::frame, so the legacy adapter, the unused Page trait methods and the end-room switch are gone. shell/legacy_page.rs becomes shell/page_host.rs with only what pages still use.",
          "timestamp": "2026-12-14T13:34:50+01:00",
          "tree_id": "e6212a7d910dfaf4489c9659e163a80f2febc2cb",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/c4ddc4b1e1ced397adc438c0dd854d91e2519a2b"
        },
        "date": 1797251821388,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 2.3791379999999998,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 11.780834,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 43.880734999999994,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 4.420776,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 7.713373,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "74975850+ExtraToast@users.noreply.github.com",
            "name": "Joris Wouter Jonkers",
            "username": "ExtraToast"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "b0ee47ddf207b3150668a3d1ee01313c407611e8",
          "message": "refactor(gui): draw the shell layers with the shared ui components\n\nDialogs, palette, shortcuts, toasts, profile menu, changes bar and the bug report dialog now use the shared components. Sizes are pinned exactly in the components that own them.",
          "timestamp": "2026-12-14T15:14:51+01:00",
          "tree_id": "ee53026daeaf7454ba78e9ae28f930a2f4c06278",
          "url": "https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/commit/b0ee47ddf207b3150668a3d1ee01313c407611e8"
        },
        "date": 1797257843896,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "sort/small",
            "value": 1.334186,
            "unit": "ms"
          },
          {
            "name": "sort/medium",
            "value": 6.036798,
            "unit": "ms"
          },
          {
            "name": "sort/ttw-sized",
            "value": 26.54711,
            "unit": "ms"
          },
          {
            "name": "plugin-headers/ttw-sized",
            "value": 1.489963,
            "unit": "ms"
          },
          {
            "name": "install/zip",
            "value": 5.019288,
            "unit": "ms"
          }
        ]
      }
    ]
  }
}