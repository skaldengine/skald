//! Texte in Luau. Gelesen wird nur so viel, wie der Weg zu einem Text braucht: Klammern, Namen, Gleichheitszeichen.
use super::Word;

/// Was zuletzt kam und worin es steht
#[derive(Default)]
struct State {
    /// Für jede offene Klammer der Name davor, leer: keiner
    open: Vec<String>,
    commas: Vec<usize>,
    /// Name, der für den nächsten Text gilt: `world:load`, `material`
    last: String,
    /// Der letzte Text, falls er ein Schlüssel in eckigen Klammern wird
    text: String,
    out: Vec<Word>,
}
impl State {
    fn path(&self) -> Vec<String> {
        self.open.iter().chain([&self.last]).filter(|t| !t.is_empty()).cloned().collect()
    }
    /// In dieser Klammer sind auch die Schlüssel Namen: `e:paint{ wall = "gold" }`, `parts = { door = … }`
    fn named(&self) -> bool {
        let top = self.open.iter().rev().find(|t| !t.is_empty());
        top.is_some_and(|t| matches!(t.rsplit([':', '.']).next(), Some("paint" | "parts")))
    }
}

pub fn words(t: &str) -> Vec<Word> {
    let (b, mut s, mut i) = (t.as_bytes(), State::default(), 0);
    // Letztes Zeichen, das kein Leerzeichen und kein Kommentar war
    let mut prev = 0u8;
    while i < b.len() {
        let c = b[i];
        let from = i;
        match c {
            _ if c.is_ascii_whitespace() => {
                i += 1;
                continue;
            }
            b'-' if b[i..].starts_with(b"--") => {
                i = long(t, i + 2).unwrap_or_else(|| t[i..].find('\n').map_or(b.len(), |n| i + n));
                continue;
            }
            b'"' | b'\'' | b'`' => {
                i = string_end(b, i);
                let inner = t.get(from + 1..i.saturating_sub(1)).unwrap_or_default();
                // Ein Stück von einem Namen ist keiner
                let joined = [prev == b'.', t[i..].trim_start().starts_with("..")];
                let path = if joined == [false; 2] { s.path() } else { vec![] };
                let nth = s.commas.last().copied().unwrap_or(0);
                s.out.push(Word { nth, joined, ..Word::new(from..i, inner, path, false) });
                s.text = inner.into();
            }
            b'[' if let Some(end) = long(t, i) => i = end,
            b'(' | b'{' | b'[' => {
                s.open.push(std::mem::take(&mut s.last));
                s.commas.push(0);
                i += 1;
            }
            b')' | b'}' | b']' => {
                s.open.pop();
                s.commas.pop();
                // `["moss wall"] = "gold"`
                s.last =
                    if c == b']' && matches!(prev, b'"' | b'\'') { std::mem::take(&mut s.text) } else { "".into() };
                i += 1;
            }
            _ if c.is_ascii_alphabetic() || c == b'_' => {
                while i < b.len() && (b[i].is_ascii_alphanumeric() || b[i] == b'_') {
                    i += 1;
                }
                name(&mut s, t, from..i, prev);
            }
            b'=' | b'~' | b':' | b'.' => i += 1,
            _ => {
                s.last.clear();
                if let Some(n) = s.commas.last_mut().filter(|_| c == b',') {
                    *n += 1;
                }
                i += t[i..].chars().next().map_or(1, char::len_utf8);
            }
        }
        prev = b[i - 1];
    }
    s.out
}
fn name(s: &mut State, t: &str, at: std::ops::Range<usize>, prev: u8) {
    const WORDS: [&str; 14] = [
        "local", "return", "if", "then", "else", "elseif", "do", "end", "while", "for", "in", "not", "function",
        "until",
    ];
    let n = &t[at.clone()];
    if WORDS.contains(&n) {
        return s.last.clear();
    }
    // `scene = scene or "start"`: Es gilt weiter, was vor dem `=` steht
    if n == "or" || n == "and" {
        return;
    }
    let next = t[at.end..].trim_start();
    if s.named() && next.starts_with('=') && !next.starts_with("==") {
        let path = s.open.iter().filter(|t| !t.is_empty()).cloned().collect();
        s.out.push(Word::new(at, n, path, true));
    }
    match prev {
        b'.' | b':' => {
            s.last.push(prev as char);
            s.last.push_str(n);
        }
        _ => s.last = n.into(),
    }
}
/// Ende eines Textes oder Kommentars in langen Klammern, `[[…]]` oder `[==[…]==]`, der bei `at` beginnt
fn long(t: &str, at: usize) -> Option<usize> {
    let rest = t.get(at..)?.strip_prefix('[')?;
    let n = rest.len() - rest.trim_start_matches('=').len();
    rest[n..].strip_prefix('[')?;
    let end = format!("]{}]", "=".repeat(n));
    Some(t[at..].find(&end).map_or(t.len(), |k| at + k + end.len()))
}
fn string_end(b: &[u8], at: usize) -> usize {
    let mut i = at + 1;
    while i < b.len() {
        match b[i] {
            b'\\' => i += 1,
            // Ohne Schluss reicht er bis zum Ende der Zeile, sonst käme alles danach durcheinander
            b'\n' if b[at] != b'`' => return i,
            c if c == b[at] => return i + 1,
            _ => {}
        }
        i += 1;
    }
    b.len()
}

#[cfg(test)]
mod tests {
    use super::*;
    fn paths(t: &str) -> Vec<(String, String)> {
        words(t).into_iter().map(|w| (w.text, w.path.join(" ") + if w.key { " #" } else { "" })).collect()
    }
    fn one(t: &str) -> String {
        paths(t).pop().unwrap().1
    }
    #[test]
    fn a_text_knows_what_it_belongs_to() {
        assert_eq!(one("world:load(\"mill\", { data = 1 })"), "world:load");
        assert_eq!(one("if world.scene == 'mill' then"), "world.scene");
        assert_eq!(one("world:spawn{ pos = v3(1, 2, 3), prefab = \"house\" }"), "world:spawn prefab");
        assert_eq!(one("local s = store.scene or 'mill'"), "store.scene");
        assert_eq!(one("local a = 1 -- it's\nrequire \"rules\""), "require");
        assert_eq!(one("--[[ 'a' ]] x = [[ 'b' ]] change_scene('mill', 0.5)"), "change_scene");
        assert_eq!(one("collider = { size = { 1 }, material = \"stone\" }"), "collider material");
        assert_eq!(one("world:load('mill' .. n)"), "");
        assert_eq!(one("play('a') print(x, 'mill')"), "print");
    }
    #[test]
    fn keys_of_paint_and_parts_are_names_too() {
        let v = paths("e:paint{ wall = 'gold', [\"moss wall\"] = 'gold' }");
        let v: Vec<_> = v.iter().map(|(a, b)| (a.as_str(), b.as_str())).collect();
        let want =
            [("wall", "e:paint #"), ("gold", "e:paint wall"), ("moss wall", "e:paint"), ("gold", "e:paint moss wall")];
        assert_eq!(v, want);
        assert_eq!(one("{ parts = { door = { secs = 1 } } }"), "parts #");
        // Umlaute und offene Texte bringen nichts durcheinander
        assert_eq!(one("local ä = \"offen\nworld:load('mill') -- schön"), "world:load");
    }
    #[test]
    fn a_text_knows_which_argument_it_is() {
        let v = words("audio:loop(\"hum\", \"wind\", { a = \"b\" }) x('c', 'a' .. n)");
        let v: Vec<_> = v.iter().map(|w| (w.text.as_str(), w.nth, w.joined)).collect();
        let no = [false; 2];
        assert_eq!(v, [("hum", 0, no), ("wind", 1, no), ("b", 0, no), ("c", 0, no), ("a", 1, [false, true])]);
    }
}
