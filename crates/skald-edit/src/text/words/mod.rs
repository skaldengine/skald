mod code;
mod table;

use super::is_toml;
use anyhow::Result;
use std::ops::Range;

#[derive(Clone, Debug, PartialEq)]
pub struct Word {
    pub at: Range<usize>,
    pub text: String,
    pub path: Vec<String>,
    pub key: bool,
}

pub fn words(file: &str, text: &str, name: &str) -> Result<Vec<Word>> {
    if is_toml(file) {
        table::words(text, name)
    } else if file.ends_with(".luau") {
        Ok(code::words(text))
    } else {
        Ok(quoted(text, 0, name))
    }
}
fn quoted(text: &str, from: usize, name: &str) -> Vec<Word> {
    let mut out = vec![];
    for q in ['"', '\''] {
        for (i, t) in text.match_indices(&format!("{q}{name}{q}")) {
            let path = before(&text[..i]).into_iter().collect();
            out.push(Word { at: from + i..from + i + t.len(), text: name.into(), path, key: false });
        }
    }
    out.sort_by_key(|w| w.at.start);
    out
}
fn before(t: &str) -> Option<String> {
    let t = t.trim_end().trim_end_matches(['(', '{', '=']).trim_end();
    let part = |c: char| c.is_alphanumeric() || matches!(c, '_' | '.' | ':');
    let at = t.char_indices().rev().take_while(|c| part(c.1)).last()?.0;
    Some(t[at..].into())
}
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
