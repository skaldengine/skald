//! Jeder Text in Anführungszeichen und der Weg zu ihm: `[[prefab]] prefab = "house"` hat `prefab.prefab`,
//! `world:load("mill")` hat `world:load`. Damit lässt sich erkennen, ob ein Wort eine Szene meint oder nur so heißt.
mod code;
mod guess;
mod table;

pub use guess::Pattern;

use super::is_toml;
use anyhow::Result;
use std::ops::Range;

#[derive(Clone, Debug, PartialEq)]
pub struct Word {
    /// Stelle im Text, mit den Anführungszeichen
    pub at: Range<usize>,
    pub text: String,
    /// Tabellen, Schlüssel und Aufrufe von außen nach innen. Der letzte steht unmittelbar davor
    pub path: Vec<String>,
    /// Kein Wert, sondern ein Schlüssel. Er gehört nicht mit in `path`
    pub key: bool,
    pub nth: usize,
    pub joined: [bool; 2],
}
impl Word {
    fn new(at: Range<usize>, text: &str, path: Vec<String>, key: bool) -> Self {
        Self { at, text: text.into(), path, key, nth: 0, joined: [false; 2] }
    }
}

/// Alle Worte einer Datei. In Gesprächen und in Text, der in einem Text steckt, nur die, die genau `name` heißen
pub fn words(file: &str, text: &str, name: &str) -> Result<Vec<Word>> {
    words_of(file, text, &[name])
}
pub fn words_of(file: &str, text: &str, names: &[&str]) -> Result<Vec<Word>> {
    if is_toml(file) {
        table::words(text, names)
    } else if file.ends_with(".luau") {
        Ok(code::words(text))
    } else {
        Ok(quoted_all(text, 0, names))
    }
}
fn quoted_all(text: &str, from: usize, names: &[&str]) -> Vec<Word> {
    if !text.contains(['"', '\'']) {
        return vec![];
    }
    let mut out: Vec<Word> = names.iter().flat_map(|n| quoted(text, from, n)).collect();
    out.sort_by_key(|w| w.at.start);
    out
}
/// `"name"` und `'name'`, gleich worin sie stehen. `from` kommt zu jeder Stelle dazu
fn quoted(text: &str, from: usize, name: &str) -> Vec<Word> {
    let mut out = vec![];
    for q in ['"', '\''] {
        for (i, t) in text.match_indices(&format!("{q}{name}{q}")) {
            let path = before(&text[..i]).into_iter().collect();
            out.push(Word::new(from + i..from + i + t.len(), name, path, false));
        }
    }
    out
}
/// Aufruf oder Schlüssel, der gleich vor einem Text steht: `world:load(`, `prefab = `
fn before(t: &str) -> Option<String> {
    let t = t.trim_end().trim_end_matches(['(', '{', '=']).trim_end();
    let part = |c: char| c.is_alphanumeric() || matches!(c, '_' | '.' | ':');
    let at = t.char_indices().rev().take_while(|c| part(c.1)).last()?.0;
    Some(t[at..].into())
}
/// Die ersten Zeilen eines Testspielers: `-- scene: mill`. Rückgabe: der Name darin, ohne Anführungszeichen
pub fn bot_scene(text: &str) -> Option<(Range<usize>, &str)> {
    let mut at = 0;
    for l in text.split_inclusive('\n') {
        let rest = l.trim_start().strip_prefix("--")?;
        let own = rest.trim_start();
        if let Some(v) = own.strip_prefix("scene:").or(own.strip_prefix("szene:")) {
            let name = v.trim();
            let i = at + l.len() - v.len() + (v.len() - v.trim_start().len());
            return Some((i..i + name.len(), name));
        }
        at += l.len();
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_conversation_and_the_head_of_a_bot() {
        let t = "== start\nHalm: It's 'late'.\n$ world:load(\"mill\")\n";
        let w = words("dialogue/a.talk", t, "mill").unwrap();
        assert_eq!((w.len(), w[0].path[0].as_str(), &t[w[0].at.clone()]), (1, "world:load", "\"mill\""));
        let t = "-- walks\n-- scene:  mill \nlocal a\n-- scene: b\n";
        let (at, n) = bot_scene(t).unwrap();
        assert_eq!((n, &t[at]), ("mill", "mill"));
        assert!(bot_scene("local a\n-- scene: b\n").is_none());
    }
}
