//! Aufnahmen eines Tiers seiner Figur geben: jede wird ein Clip in `anims/`. Stehen und Gangarten bekommen dabei die
//! Namen, unter denen die Engine sie sucht. Was schon da ist, bleibt, wie es ist.
use anyhow::{Context, Result};
use skald_asset::motion::Library;
use std::{
    collections::{BTreeMap, BTreeSet},
    fmt::Write,
    path::Path,
};

const GAITS: [&str; 5] = ["walk", "trot", "canter", "run", "gallop"];
/// Damit ist es kein gleichmäßiges Geradeaus mehr, oder kein ruhiges Stehen
const OTHER: [&str; 26] = [
    "left",
    "right",
    "back",
    "backward",
    "backwards",
    "bwd",
    "turn",
    "start",
    "stop",
    "end",
    "begin",
    "to",
    "jump",
    "attack",
    "bite",
    "hit",
    "hurt",
    "death",
    "die",
    "sit",
    "lie",
    "sleep",
    "eat",
    "swim",
    "fly",
    "l",
];

/// `who`: die Figur, `library`: wo die Aufnahmen liegen, `old`: welche dort schon vorher waren
pub fn write(dir: &Path, who: &str, library: &str, lib: &Library, old: &BTreeSet<String>) -> Result<()> {
    let (figure, file) = (dir.join("characters"), dir.join("anims"));
    let (figure, file) = (figure.join(format!("{who}.toml")), file.join(format!("{who}.toml")));
    let (Ok(old_figure), Ok(text)) = (std::fs::read_to_string(&figure), std::fs::read_to_string(&file)) else {
        println!(
            "  Note: Give them to an animal with --library NAME, where characters/NAME.toml and anims/NAME.toml exist"
        );
        return Ok(());
    };
    let have: toml::Table = toml::from_str(&text).with_context(|| file.display().to_string())?;
    let new: Vec<(&str, bool)> =
        lib.takes.values().filter(|t| !old.contains(&t.name)).map(|t| (&*t.name, t.looped)).collect();
    let (more, stand) = clips(library, &new, &have);
    if more.is_empty() {
        return Ok(());
    }
    let gap = if text.ends_with('\n') { "" } else { "\n" };
    skald_edit::write(&file, &format!("{text}{gap}{more}"))?;
    println!("  Clips      anims/{who}.toml: {}", names(&more).join(", "));
    // Solange dort noch die Haltung vom ersten Import steht
    if let Some(s) = stand
        && old_figure.contains("\nidle = \"rest\"\n")
    {
        skald_edit::write(&figure, &old_figure.replacen("\nidle = \"rest\"\n", &format!("\nidle = \"{s}\"\n"), 1))?;
        println!("  Character  characters/{who}.toml: idle = \"{s}\"");
    }
    Ok(())
}
fn names(text: &str) -> Vec<&str> {
    text.lines().filter_map(|l| l.strip_prefix('[')?.strip_suffix(']')).collect()
}
/// Text der neuen Clips und der zum Stehen. `new`: Name und ob sie im Kreis läuft
fn clips(library: &str, new: &[(&str, bool)], have: &toml::Table) -> (String, Option<String>) {
    let plain = |n: &str| !n.split('_').any(|w| OTHER.contains(&w));
    // Der kürzeste Name meint das Gewöhnliche: „walk“ vor „walk_slow“
    let best = |word: &dyn Fn(&str) -> bool| {
        let all = new.iter().map(|n| n.0).filter(|n| plain(n) && n.split('_').any(word));
        all.min_by_key(|n| (n.len(), *n))
    };
    let mut called: BTreeMap<&str, &str> = BTreeMap::new();
    for g in GAITS {
        if let Some(n) = best(&|w| w.starts_with(g)).filter(|n| !called.contains_key(n)) {
            called.insert(n, g);
        }
    }
    let stand = best(&|w| w.starts_with("idle") || w == "stand" || w == "standing").filter(|n| !called.contains_key(n));
    let mut out = String::new();
    let mut taken: BTreeSet<&str> = have.keys().map(String::as_str).collect();
    for (n, round) in new {
        let gait = called.get(n).copied().filter(|g| !taken.contains(g));
        let name = gait.unwrap_or(n);
        if !taken.insert(name) {
            continue;
        }
        let round = if !round && (gait.is_some() || stand == Some(*n)) { "loop = true\n" } else { "" };
        // Ein String nimmt immer
        let _ = write!(out, "\n[{name}]\nmotion = \"{library}/{n}\"\n{round}");
    }
    (out, stand.filter(|n| !have.contains_key(*n)).map(String::from))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn gaits_get_the_names_the_engine_looks_for() {
        let new = [
            ("bite", false),
            ("idle_look", true),
            ("idle", false),
            ("run_attack", false),
            ("run_cycle", true),
            ("walk", false),
        ];
        let have: toml::Table = "[rest]\n[bite]\n".parse().unwrap();
        let (t, stand) = clips("wolf", &new, &have);
        assert_eq!(stand.as_deref(), Some("idle"));
        assert_eq!(names(&t), ["idle_look", "idle", "run_attack", "run", "walk"]);
        assert!(t.contains("[run]\nmotion = \"wolf/run_cycle\"\n\n"), "{t}");
        assert!(t.contains("[walk]\nmotion = \"wolf/walk\"\nloop = true\n"), "{t}");
        let t: toml::Table = t.parse().unwrap();
        assert_eq!(t.len(), 5);
    }
}
