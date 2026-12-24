//! Was im Fenster zur Wahl steht, und Namen, die im Spiel noch frei sind.
use skald_tones::{ALL, SETS, song};
use std::path::Path;

/// Eine Zeile der Liste
#[derive(Clone, Copy)]
pub struct Item {
    pub name: &'static str,
    pub about: &'static str,
    /// So heißt es im Spiel, wenn niemand etwas anderes schreibt
    pub base: &'static str,
    /// Übliche Länge und Grenzen (s). Sammlungen haben keine
    pub secs: Option<[f32; 3]>,
    /// Übliche Zahl der Fassungen, 0 = nicht einstellbar
    pub versions: usize,
    pub sort: Sort,
}
#[derive(Clone, Copy, PartialEq)]
pub enum Sort {
    Sound,
    Set,
    Piece,
}
pub fn items() -> impl Iterator<Item = Item> {
    let sets = SETS.iter().map(|&(name, pre, about)| {
        let base = pre.trim_end_matches('_');
        Item { name, about, base, secs: None, versions: 0, sort: Sort::Set }
    });
    let pieces = song::ALL.iter().map(|s| {
        let secs = Some([s.secs(), s.secs() / 2.0, s.secs() * 4.0]);
        Item { name: s.name, about: s.about, base: s.name, secs, versions: 0, sort: Sort::Piece }
    });
    let sounds = ALL.iter().map(|k| {
        let [lo, hi] = k.range();
        let secs = Some([k.secs, lo, hi]);
        Item { name: k.name, about: k.about, base: k.name, secs, versions: k.versions, sort: Sort::Sound }
    });
    sets.chain(pieces).chain(sounds)
}
/// Steht im Spiel schon etwas unter diesem Namen, auch eine Fassung oder Spur davon?
fn taken(game: &Path, n: &str) -> bool {
    ["sound", "music", "sounds"].iter().any(|d| {
        let all = std::fs::read_dir(game.join(d)).into_iter().flatten().flatten();
        all.filter_map(|f| f.path().file_stem().map(|s| s.to_string_lossy().into_owned()))
            .any(|s| s.strip_prefix(n).is_some_and(|rest| rest.is_empty() || rest.starts_with('_')))
    })
}
/// Zahlen am Ende hießen „Fassung“, darum Buchstaben: `door`, `door_b`, `door_c`
pub fn free(game: &Path, base: &str) -> String {
    let more = ('b'..='z').map(|c| format!("{base}_{c}"));
    std::iter::once(base.to_string()).chain(more).find(|n| !taken(game, n)).unwrap_or_default()
}
pub fn good(name: &str) -> bool {
    let nr = name.rsplit_once('_').is_some_and(|(_, n)| !n.is_empty() && n.chars().all(|c| c.is_ascii_digit()));
    skald_start::name_ok(name) && !nr
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn names_never_look_like_a_version() {
        assert!(good("door") && good("door_b") && good("door2") && !good("door_2") && !good("a b"));
        let d = std::env::temp_dir().join(format!("skald-stock-window-{}", std::process::id()));
        std::fs::create_dir_all(d.join("sounds")).unwrap();
        std::fs::write(d.join("sounds/door_1.wav"), b"").unwrap();
        assert_eq!((free(&d, "door"), free(&d, "gate")), ("door_b".into(), "gate".into()));
        std::fs::remove_dir_all(&d).unwrap();
    }
}
