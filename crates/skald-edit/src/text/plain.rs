//! Texte, die kein TOML sind: Gespräche (`.talk`) zerfallen in ihre Knoten, alles andere (`.luau`) bleibt ein Stück.
//! Damit gelten auch für sie Rückgängig, fremde Änderungen und das Zusammenführen.
use super::Block;
use crate::ThingId;

/// Wird diese Datei als TOML gelesen?
pub fn is_toml(file: &str) -> bool {
    file.ends_with(".toml")
}
/// `next` vergibt Nummern. Das erste Stück ist wie bei TOML die Wurzel: alles über dem ersten Knoten
pub fn sections(file: &str, text: &str, mut next: impl FnMut() -> ThingId) -> Vec<Block> {
    let mut marks: Vec<(usize, String)> = vec![(0, String::new())];
    let (mut at, mut above) = (0, None);
    for l in text.split_inclusive('\n').filter(|_| file.ends_with(".talk")) {
        if let Some(name) = l.strip_prefix("==") {
            marks.push((above.unwrap_or(at), name.trim_matches(['=', ' ', '\n']).to_string()));
        }
        // Kommentare direkt über einem Knoten gehören zu ihm
        above = if l.starts_with("//") { above.or(Some(at)) } else { None };
        at += l.len();
    }
    let ends: Vec<usize> = marks.iter().skip(1).map(|m| m.0).chain([text.len()]).collect();
    marks.into_iter().zip(ends).map(|((a, key), b)| Block::plain(next(), &key, &text[a..b])).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_conversation_falls_into_its_nodes() {
        let t = "// Halm\n== start\nHalm: Hallo.\n-> ende\n\n// der Schluss\n== ende ==\n: Er geht.\n";
        let mut n = 0;
        let v = sections("dialogue/a.talk", t, || {
            n += 1;
            ThingId(n)
        });
        let keys: Vec<&str> = v.iter().map(|b| b.key.as_str()).collect();
        assert_eq!(keys, ["", "start", "ende"]);
        assert_eq!(v.iter().map(|b| b.to_text()).collect::<String>(), t);
        assert_eq!((v[2].to_text(), v[2].above()), ("// der Schluss\n== ende ==\n: Er geht.\n".into(), 1));
        assert_eq!(sections("scripts/a.luau", "local a == b\n== x\n", || ThingId(1)).len(), 1);
    }
}
