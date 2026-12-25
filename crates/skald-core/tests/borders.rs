use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
};

static PACKAGES: [(&str, &str, &[&str]); 16] = [
    (
        "core",
        "board camera carry combat component components glyphs grid health logic menu motion move net panes parts phase \
         player players pointer prelude save score sheet signals spawn store topdown ui view who whose",
        &[],
    ),
    ("cars", "drive", &[]),
    ("racing", "race", &["cars"]),
    ("planes", "fly", &[]),
    ("animals", "beast creature mount pack", &[]),
    ("ai", "ai components/mind crowd parts/mind", &[]),
    ("weapons", "ability ai/gunner arms shooter status", &["ai"]),
    ("matches", "earshot match", &["weapons", "ai"]),
    ("story", "cutscene dialogue story subtitles voice", &[]),
    (
        "rpg",
        "act bag codex components/offer craft feats hints hud journal level map parts/offer quests quick shop skills",
        &["story"],
    ),
    ("climbing", "traverse", &[]),
    ("simulation", "builder charts lines overview", &[]),
    ("platformer", "platformer", &[]),
    ("cards", "deck hand", &[]),
    ("rhythm", "beat", &[]),
    ("dropped", "goods", &["rpg", "story", "matches", "weapons", "ai"]),
];
const WORDS_OF_TEXTS: &str = "logic.luau";

fn home(module: &str) -> Option<(&'static str, &'static [&'static str])> {
    let mut at = module;
    loop {
        let own = PACKAGES.iter().find(|p| p.1.split_whitespace().any(|m| m == at));
        if let Some((name, _, needs)) = own {
            return Some((*name, *needs));
        }
        at = at.rsplit_once('/')?.0;
    }
}
fn walk(dir: &Path, out: &mut Vec<PathBuf>) {
    for e in std::fs::read_dir(dir).unwrap() {
        let p = e.unwrap().path();
        if p.is_dir() {
            walk(&p, out);
        } else if p.extension().is_some_and(|x| x == "luau") {
            out.push(p);
        }
    }
}
fn modules() -> BTreeMap<String, String> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("lua");
    let mut all = vec![];
    walk(&dir, &mut all);
    let name = |p: &PathBuf| p.strip_prefix(&dir).unwrap().to_string_lossy().replace('\\', "/");
    all.iter().map(|p| (name(p), std::fs::read_to_string(p).unwrap())).collect()
}
fn named(line: &str) -> Vec<&str> {
    let code = line.split("--").next().unwrap_or_default();
    let mut out = vec![];
    for q in ['"', '\''] {
        for start in [format!("{q}skald/"), format!("{q}@skald/")] {
            for (i, _) in code.match_indices(&start) {
                let rest = &code[i + start.len()..];
                let name = rest.split_once(q).map(|(name, _)| name.trim_end_matches('/'));
                let plain = |c: char| c.is_ascii_lowercase() || c == '/' || c == '_';
                out.extend(name.filter(|n| n.chars().all(plain)));
            }
        }
    }
    out
}
fn crossings(file: &str, text: &str) -> Vec<String> {
    let module = file.trim_end_matches(".luau");
    let Some((from, needs)) = home(module) else {
        return vec![format!("{file}: no package owns this module, enter it in PACKAGES")];
    };
    let mut wrong = vec![];
    for (n, line) in (1..).zip(text.lines()) {
        for asked in named(line) {
            let place = format!("{file}:{n}: {from} uses skald/{asked}");
            match home(asked) {
                None => wrong.push(format!("{place}, which no package owns")),
                Some((to, _)) if to != from && to != "core" && !needs.contains(&to) => {
                    wrong.push(format!("{place}, which belongs to {to}"));
                }
                Some(_) => {}
            }
        }
    }
    wrong
}

#[test]
fn no_module_uses_what_its_package_does_not_need() {
    let all = modules();
    assert!(all.len() > 250, "only {} modules found", all.len());
    let rest = all.iter().filter(|(file, _)| *file != WORDS_OF_TEXTS);
    let wrong: Vec<String> = rest.flat_map(|(file, text)| crossings(file, text)).collect();
    assert!(wrong.is_empty(), "{} lines cross a border the wrong way:\n{}", wrong.len(), wrong.join("\n"));
}
#[test]
fn the_words_of_texts_name_their_modules_only_in_their_table() {
    let all = modules();
    let text = &all[WORDS_OF_TEXTS];
    let table = text.split_once("local HOME = {").unwrap().1.split_once("\n}").unwrap().0;
    assert!(!crossings(WORDS_OF_TEXTS, table).is_empty());
    assert_eq!(crossings(WORDS_OF_TEXTS, &text.replace(table, "")), Vec::<String>::new());
}
#[test]
fn a_wrong_line_is_named() {
    let text = "local a = 1\nlocal b = require(\"skald/bag\") -- \"skald/race\"\nrequire('@skald/ui/pieces')";
    assert_eq!(crossings("menu/row.luau", text), ["menu/row.luau:2: core uses skald/bag, which belongs to rpg"]);
    assert_eq!(crossings("shop.luau", text), Vec::<String>::new());
    let gunner = "require(\"skald/ai/gunner/aim\")";
    assert_eq!(crossings("ai/mind.luau", gunner).len(), 1);
    assert_eq!(crossings("match/init.luau", gunner), Vec::<String>::new());
    assert_eq!(crossings("new.luau", "").len(), 1);
}
#[test]
fn every_need_is_a_package_and_no_two_need_each_other() {
    for (name, _, needs) in PACKAGES {
        for need in needs {
            let other = PACKAGES.iter().find(|p| p.0 == *need).unwrap();
            assert!(!other.2.contains(&name), "{name} and {need} need each other");
        }
    }
}
