// SPDX-License-Identifier: GPL-3.0-only
//! `raul modlist check|import|remove|list` and `export --json` on a synthetic Instance (ADR-0023, #690). No game or mod
//! data is used.
#![allow(clippy::disallowed_methods)] // the tests run the built binary

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use nvmod_testkit::{TempDir, write_file};
use serde_json::Value;

const LIST: &str = r#"
schema = "raul-modlist/1"
id = "mine"
name = "Mine"
description = "My own list."
game = "fnv"
target = "vanilla"
plugins = "loot"

[[mods]]
id = "alpha"
name = "Alpha"
source = { type = "nexus", game = "newvegas", mod = 100, file = 7, file_name = "Alpha.7z" }
"#;

struct Fixture {
    root: TempDir,
}

fn s(p: &Path) -> &str {
    p.to_str().unwrap()
}

impl Fixture {
    fn new(label: &str) -> Fixture {
        let f = Fixture {
            root: TempDir::new(label),
        };
        let inst = f.path("instance");
        write_file(
            &inst,
            "profiles/Default/modlist.txt",
            b"# generated\n+Beta\n",
        );
        write_file(&inst, "profiles/Default/plugins.txt", b"*Beta.esp\n");
        write_file(&inst, "mods/Beta/meta.ini", b"[General]\n");
        write_file(&inst, "mods/Beta/Beta.esp", b"");
        std::fs::write(f.path("mine.toml"), LIST).unwrap();
        f
    }

    fn path(&self, p: &str) -> PathBuf {
        self.root.path().join(p)
    }

    fn raul(&self, args: &[&str]) -> Output {
        Command::new(env!("CARGO_BIN_EXE_raul"))
            .args(args)
            .env("RAUL_CONFIG_DIR", self.path("config"))
            .env("NVMOD_STATE_DIR", self.path("state"))
            .output()
            .expect("raul runs")
    }

    fn modlist(&self, verb: &str, file: &str, extra: &[&str]) -> Output {
        let inst = self.path("instance");
        let mut args = vec!["modlist", verb, file, "--instance", s(&inst), "--json"];
        args.extend_from_slice(extra);
        self.raul(&args)
    }
}

fn json(o: &Output) -> Value {
    serde_json::from_slice(&o.stdout).unwrap_or_else(|e| panic!("{e}: {o:?}"))
}

#[test]
fn check_passes_a_good_list_and_names_the_line_of_a_syntax_problem() {
    let f = Fixture::new("modlist-check");
    let good = f.raul(&["modlist", "check", s(&f.path("mine.toml")), "--json"]);
    assert!(good.status.success(), "{good:?}");
    assert_eq!(json(&good)["list"]["name"], "Mine");
    std::fs::write(
        f.path("bad.toml"),
        "schema = \"raul-modlist/1\"\nid = \"x\"\nnot toml\n",
    )
    .unwrap();
    let bad = f.raul(&["modlist", "check", s(&f.path("bad.toml")), "--json"]);
    assert_eq!(bad.status.code(), Some(i32::from(raul_cli::REFUSED)));
    let doc = json(&bad);
    assert_eq!(
        (doc["ok"].clone(), doc["kind"].clone()),
        (false.into(), "syntax".into())
    );
    assert_eq!(doc["line"], 3);
    assert!(String::from_utf8_lossy(&bad.stderr).contains("line 3"));
}

#[test]
fn check_lists_every_broken_rule_and_refuses_empty_other_schema_and_other_game() {
    let f = Fixture::new("modlist-check-rules");
    std::fs::write(
        f.path("rules.toml"),
        LIST.replace("id = \"mine\"", "id = \"Not A Slug\"")
            .replace("id = \"alpha\"", "id = \"alpha\"\ngroup = \"nowhere\""),
    )
    .unwrap();
    let doc = json(&f.raul(&["modlist", "check", s(&f.path("rules.toml")), "--json"]));
    assert_eq!(doc["kind"], "rules");
    assert_eq!(doc["problems"].as_array().unwrap().len(), 2);
    for (name, text, kind) in [
        ("empty.toml", String::new(), "empty"),
        (
            "v2.toml",
            LIST.replace("raul-modlist/1", "raul-modlist/2"),
            "schema",
        ),
        ("fo4.toml", LIST.replace("fnv", "fo4"), "game"),
    ] {
        std::fs::write(f.path(name), text).unwrap();
        let doc = json(&f.raul(&["modlist", "check", s(&f.path(name)), "--json"]));
        assert_eq!(doc["kind"], kind, "{name}");
    }
    let missing = f.raul(&["modlist", "check", s(&f.path("nothing.toml")), "--json"]);
    assert_eq!(json(&missing)["kind"], "unreadable");
}

#[test]
fn import_keeps_the_file_in_the_lists_folder_and_list_shows_it_with_its_path() {
    let f = Fixture::new("modlist-import");
    let out = f.modlist("import", s(&f.path("mine.toml")), &[]);
    assert!(out.status.success(), "{out:?}");
    let doc = json(&out);
    assert_eq!(doc["id"], "mine");
    let kept = f.path("instance/lists/mine.toml");
    assert!(kept.is_file());
    assert_eq!(
        std::fs::read_to_string(&kept).unwrap(),
        LIST,
        "the file is kept as it was"
    );
    let inst = f.path("instance");
    let list = f.raul(&["modlist", "list", "--instance", s(&inst), "--json"]);
    let doc = json(&list);
    assert_eq!(doc["own"][0]["id"], "mine");
    assert_eq!(doc["own"][0]["path"], s(&kept));
    assert_eq!(doc["lists"][0]["id"], "beautiful");
    // The kept file, by its path, reads like any other list.
    let shown = f.raul(&["modlist", "show", s(&kept), "--json"]);
    assert_eq!(json(&shown)["name"], "Mine");
}

#[test]
fn a_list_with_a_name_that_is_there_is_refused_unless_replaced_or_kept_both() {
    let f = Fixture::new("modlist-import-dup");
    f.modlist("import", s(&f.path("mine.toml")), &[]);
    let again = f.modlist("import", s(&f.path("mine.toml")), &[]);
    assert_eq!(again.status.code(), Some(i32::from(raul_cli::REFUSED)));
    assert!(
        json(&again)["message"]
            .as_str()
            .unwrap()
            .contains("--replace")
    );
    let both = json(&f.modlist("import", s(&f.path("mine.toml")), &["--keep-both"]));
    assert_eq!(
        (both["id"].clone(), both["name"].clone()),
        ("mine-2".into(), "Mine 2".into())
    );
    assert!(f.path("instance/lists/mine-2.toml").is_file());
    let changed = LIST.replace("My own list.", "Changed.");
    std::fs::write(f.path("mine.toml"), changed).unwrap();
    let replaced = json(&f.modlist("import", s(&f.path("mine.toml")), &["--replace"]));
    assert_eq!(replaced["replaced"], true);
    assert!(
        std::fs::read_to_string(f.path("instance/lists/mine.toml"))
            .unwrap()
            .contains("Changed.")
    );
}

#[test]
fn a_list_raul_carries_can_only_be_kept_next_to_it() {
    let f = Fixture::new("modlist-import-bundled");
    std::fs::write(
        f.path("mine.toml"),
        LIST.replace("id = \"mine\"", "id = \"beautiful\"")
            .replace("name = \"Mine\"", "name = \"Beautiful\""),
    )
    .unwrap();
    let replace = f.modlist("import", s(&f.path("mine.toml")), &["--replace"]);
    assert_eq!(replace.status.code(), Some(i32::from(raul_cli::REFUSED)));
    let both = json(&f.modlist("import", s(&f.path("mine.toml")), &["--keep-both"]));
    assert_eq!(both["id"], "beautiful-2");
}

#[test]
fn a_file_that_does_not_pass_the_check_is_not_kept_and_remove_takes_a_kept_list_out() {
    let f = Fixture::new("modlist-import-remove");
    std::fs::write(f.path("bad.toml"), "nothing").unwrap();
    let bad = f.modlist("import", s(&f.path("bad.toml")), &[]);
    assert_eq!(bad.status.code(), Some(i32::from(raul_cli::REFUSED)));
    assert!(
        !f.path("instance/lists").exists(),
        "nothing is written for a refused file"
    );
    f.modlist("import", s(&f.path("mine.toml")), &[]);
    let gone = f.modlist("remove", "mine", &[]);
    assert!(gone.status.success(), "{gone:?}");
    assert!(!f.path("instance/lists/mine.toml").exists());
    let again = f.modlist("remove", "mine", &[]);
    assert_eq!(again.status.code(), Some(i32::from(raul_cli::REFUSED)));
    let bundled = f.modlist("remove", "beautiful", &[]);
    assert_eq!(bundled.status.code(), Some(i32::from(raul_cli::REFUSED)));
    assert!(
        f.path("mine.toml").is_file(),
        "the file that was imported from is not touched"
    );
}

#[test]
fn both_flags_at_once_and_a_missing_file_name_are_usage_errors() {
    let f = Fixture::new("modlist-import-usage");
    let inst = f.path("instance");
    let both = f.raul(&[
        "modlist",
        "import",
        s(&f.path("mine.toml")),
        "--instance",
        s(&inst),
        "--replace",
        "--keep-both",
    ]);
    assert_ne!(both.status.code(), Some(0));
    assert!(String::from_utf8_lossy(&both.stderr).contains("exclude each other"));
    let none = f.raul(&["modlist", "import", "--instance", s(&inst)]);
    assert_ne!(none.status.code(), Some(0));
}

#[test]
fn export_json_says_what_was_written_and_how_many_mods_are_by_hand() {
    let f = Fixture::new("modlist-export-json");
    let inst = f.path("instance");
    let out_file = f.path("out.toml");
    let out = f.raul(&[
        "modlist",
        "export",
        "--instance",
        s(&inst),
        "--name",
        "My export",
        "-o",
        s(&out_file),
        "--json",
    ]);
    assert!(out.status.success(), "{out:?}");
    let doc = json(&out);
    assert_eq!(doc["name"], "My export");
    assert_eq!(doc["by_hand"], 1, "Beta has no Nexus id");
    assert_eq!(doc["path"], s(&out_file));
    assert!(doc["toml"].is_null());
    assert!(out_file.is_file());
    let to_out = f.raul(&["modlist", "export", "--instance", s(&inst), "--json"]);
    assert!(
        json(&to_out)["toml"]
            .as_str()
            .unwrap()
            .contains("raul-modlist/1")
    );
}
