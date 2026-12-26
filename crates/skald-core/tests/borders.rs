use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
};

static PACKAGES: [(&str, &str, &[&str]); 15] = [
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
    ("ai", "ai components/mind crowd parts/mind words/ai", &[]),
    ("weapons", "ability ai/gunner arms shooter status words/weapons", &["ai"]),
    ("matches", "earshot match", &["weapons", "ai"]),
    ("story", "cutscene dialogue story subtitles voice words/story", &[]),
    (
        "rpg",
        "act bag codex components/offer craft feats hints hud journal level map parts/offer quests quick shop \
         skills words/rpg",
        &["story"],
    ),
    ("climbing", "traverse", &[]),
    ("simulation", "builder charts lines overview", &[]),
    ("cards", "deck hand", &[]),
    ("rhythm", "beat", &[]),
    ("dropped", "goods", &["rpg", "story", "matches", "weapons", "ai"]),
];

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
    let wrong: Vec<String> = all.iter().flat_map(|(file, text)| crossings(file, text)).collect();
    assert!(wrong.is_empty(), "{} lines cross a border the wrong way:\n{}", wrong.len(), wrong.join("\n"));
}
#[test]
fn the_core_does_not_know_which_parts_a_package_brings() {
    let of = |module: &str| home(module).is_some_and(|h| h.0 == "core");
    let all = modules();
    let names = all.keys().filter_map(|f| f.strip_suffix(".luau"));
    let foreign: Vec<&str> =
        names.filter(|n| !of(n)).filter_map(|n| n.strip_prefix("parts/").or(n.strip_prefix("components/"))).collect();
    assert!(foreign.contains(&"mind") && foreign.contains(&"offer"), "{foreign:?}");
    let mut wrong = vec![];
    for (file, text) in all.iter().filter(|(file, _)| of(file.trim_end_matches(".luau"))) {
        for (n, line) in (1..).zip(text.lines()) {
            let code = line.split("--").next().unwrap_or_default();
            let named = foreign.iter().filter(|p| code.contains(&format!("\"{p}\"")));
            wrong.extend(named.map(|p| format!("{file}:{n}: core names the part {p}")));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
#[test]
fn every_module_of_a_moving_package_says_where_it_goes() {
    let moved: BTreeMap<&str, &str> = skald_packages::moved::modules().collect();
    let all = modules();
    let mut wrong = vec![];
    for module in all.keys().map(|f| f.trim_end_matches(".luau")) {
        let own = home(module).map(|h| h.0).filter(|p| ["platformer", "story", "rpg"].contains(p));
        let Some(package) = own.filter(|_| !module.starts_with("parts/") && !module.starts_with("words/")) else {
            continue;
        };
        let file = module.strip_prefix(package).filter(|f| f.is_empty() || f.starts_with('/'));
        let new = file.map_or_else(|| format!("@{package}/{module}"), |f| format!("@{package}{f}"));
        if moved.get(&*format!("skald/{module}")) != Some(&&*new) {
            wrong.push(format!("\"skald/{module}\" = \"{new}\""));
        }
    }
    assert!(wrong.is_empty(), "write into crates/skald-packages/src/moved.toml:\n{}", wrong.join("\n"));
    let mut left: BTreeMap<&str, Vec<bool>> = BTreeMap::new();
    for (old, new) in &moved {
        let package = new[1..].split('/').next().unwrap();
        left.entry(package).or_default().push(all.contains_key(&format!("{}.luau", &old[6..])));
    }
    let half: Vec<_> = left.iter().filter(|(_, here)| here.contains(&true) && here.contains(&false)).collect();
    assert!(half.is_empty(), "these packages are only half in the engine: {half:?}");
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
