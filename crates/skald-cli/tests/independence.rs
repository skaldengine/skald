//! Die Engine kennt keines der Spiele, die mit ihrem Repository kommen, und baut keine Pfade an `Workspace` vorbei.
use std::path::{Path, PathBuf};

const DEMOS: [&str; 4] = ["winterwacht", "weltenflug", "klamm", "tests/lab"];
/// Dafür gibt es `Workspace::game` und `Workspace::engine`
const PATHS: [&str; 6] =
    [r#".join("games"#, r#".join("examples"#, r#".join("shaders"#, r#".join("tools"#, r#".join("assets"#, "\"games/{"];

fn walk(d: &Path, v: &mut Vec<PathBuf>) {
    for p in std::fs::read_dir(d).unwrap().map(|e| e.unwrap().path()) {
        let n = p.file_name().unwrap().to_str().unwrap();
        // Tests dürfen die Spiele benutzen
        if p.is_dir() && !["tests", "examples"].contains(&n) {
            walk(&p, v);
        } else if n != "tests.rs" && [".rs", ".luau", ".toml", ".slang", ".md", ".html"].iter().any(|e| n.ends_with(e))
        {
            v.push(p);
        }
    }
}
/// Zeilen, die in dieser Datei zum Programm gehören: alles vor den Tests an ihrem Ende
fn code(t: &str) -> impl Iterator<Item = (usize, &str)> {
    let tests = ["#[cfg(test)]\nmod ", "#[cfg(test)]\npub mod "];
    let end = tests.iter().filter_map(|m| t.find(m)).min().unwrap_or(t.len());
    t[..end].lines().enumerate()
}
/// Ein ganzes Wort, `klamm_wand` zählt, `Klammer` nicht
fn has(line: &str, word: &str) -> bool {
    let l = line.to_lowercase();
    l.match_indices(word).any(|(i, _)| {
        let (a, b) = (l[..i].chars().next_back(), l[i + word.len()..].chars().next());
        !a.is_some_and(char::is_alphanumeric) && !b.is_some_and(char::is_alphanumeric)
    })
}
#[test]
fn no_demo_is_named_in_the_engine() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let (mut files, mut bad) = (vec![], vec![]);
    walk(&root.join("crates"), &mut files);
    walk(&root.join("shaders"), &mut files);
    assert!(files.len() > 500, "only {} files found", files.len());
    for f in files {
        let t = std::fs::read_to_string(&f).unwrap().replace("\r\n", "\n");
        let at = f.strip_prefix(&root).unwrap().to_string_lossy().replace('\\', "/");
        // Hier entstehen die Pfade
        let maker = ["workspace.rs", "place/new.rs", "boot.rs"].iter().any(|m| at.ends_with(m));
        for (i, l) in code(&t) {
            let demo = DEMOS.iter().find(|d| has(l, d)).map(|d| format!("names the demo '{d}'"));
            // Der Ordner eines Spiels ist nicht der der Engine
            let path = PATHS
                .iter()
                .find(|p| !maker && l.contains(*p) && !l.contains(&format!("game(){p}")[..]))
                .map(|p| format!("builds a path itself: {p}"));
            // Im fertigen Spiel ist die Ordnung fest, und die Vorlagen liegen in ihrer eigenen Kiste
            let own = ["tools/build/", "crates/skald-start/", "upscale/dll.rs"].iter().any(|o| at.contains(o));
            let path = path.filter(|_| !own);
            bad.extend(demo.or(path).map(|w| format!("{at}:{}: {w}", i + 1)));
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}
#[test]
fn only_whole_words_count() {
    assert!(has("Szenen in Klamm: 3", "klamm") && has("klamm_wand", "klamm") && has("in tests/lab/x", "tests/lab"));
    assert!(!has("in Klammern", "klamm") && !has("tests/label", "tests/lab"));
}
