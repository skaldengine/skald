//! Textdateien eines Spiels auflisten und Zeile für Zeile durchsuchen. Läuft auf einem eigenen Thread.
use skald_core::files::Workspace;
use std::{collections::HashMap, path::Path};

/// Mehr Zeilen liest niemand
const MOST: usize = 2000;
/// So viel einer langen Zeile steht vor und nach dem Treffer
const BEFORE: usize = 60;
const AFTER: usize = 240;

#[derive(Clone, PartialEq, Default, Debug)]
pub struct Query {
    /// In Anführungszeichen: Nur ein Wert, der genau so heißt, `"altar"` oder `'altar'`
    pub text: String,
    pub case: bool,
    /// Nur ganze Wörter
    pub word: bool,
}
#[derive(Debug)]
pub struct Hit {
    pub file: String,
    /// Ab 1
    pub line: u32,
    pub text: String,
    /// Der Treffer in `text`
    pub at: (usize, usize),
}
#[derive(Default)]
pub struct Found {
    pub hits: Vec<Hit>,
    /// Es gäbe noch mehr
    pub more: bool,
}

/// Alle Textdateien, Wege ab dem Ordner des Spiels
pub fn list(dir: &Path) -> Vec<String> {
    let mut out = vec![];
    walk(dir, "", &mut out);
    out.sort();
    out
}
fn walk(dir: &Path, at: &str, out: &mut Vec<String>) {
    // Große Ordner ohne Text, sie bleiben außen vor
    const SKIP: [&str; 6] = ["models", "textures", "skies", "sounds", "speech", "pictures"];
    const ENDS: [&str; 4] = [".toml", ".luau", ".talk", ".slang"];
    for e in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        let Ok(name) = e.file_name().into_string() else { continue };
        // Bei einem Spiel, das für sich steht, liegen Cache und fertiger Bau im selben Ordner
        if at.is_empty() && !Workspace::is_source(dir, &e.path()) {
            continue;
        }
        let path = if at.is_empty() { name.clone() } else { format!("{at}/{name}") };
        if e.path().is_dir() {
            if !SKIP.contains(&name.as_str()) && !name.starts_with('.') {
                walk(&e.path(), &path, out);
            }
        } else if ENDS.iter().any(|e| name.ends_with(e)) {
            out.push(path);
        }
    }
}
/// `open`: Texte, die noch nicht gespeichert sind. Sie gelten statt der Datei
pub fn scan(dir: &Path, open: &HashMap<String, String>, q: &Query) -> Found {
    let mut files = list(dir);
    files.extend(open.keys().filter(|f| !files.contains(f)).cloned().collect::<Vec<_>>());
    files.sort();
    let mut out = Found::default();
    for file in files {
        let text = open.get(&file).cloned().or_else(|| std::fs::read_to_string(dir.join(&file)).ok());
        for (n, l) in text.iter().flat_map(|t| t.lines()).enumerate() {
            let Some(at) = find(l, q) else { continue };
            if out.hits.len() == MOST {
                out.more = true;
                return out;
            }
            let (text, at) = cut(l, at);
            out.hits.push(Hit { file: file.clone(), line: n as u32 + 1, text, at });
        }
    }
    out
}
/// Erster Treffer einer Zeile. Groß und klein ist nur bei den Buchstaben ohne Akzent gleich, so bleiben alle Stellen
/// dieselben
fn find(line: &str, q: &Query) -> Option<(usize, usize)> {
    let quoted = q.text.strip_prefix('"').and_then(|t| t.strip_suffix('"')).filter(|t| !t.is_empty());
    let low = |t: &str| if q.case { t.to_string() } else { t.to_ascii_lowercase() };
    let (hay, want) = (low(line), low(quoted.unwrap_or(&q.text)));
    let part = |c: Option<char>| c.is_some_and(|c| c.is_alphanumeric() || c == '_');
    let quote = |c: Option<char>| c.is_some_and(|c| c == '"' || c == '\'');
    hay.match_indices(&want).map(|(i, w)| (i, i + w.len())).find(|(a, b)| {
        let (before, after) = (hay[..*a].chars().next_back(), hay[*b..].chars().next());
        if quoted.is_some() {
            return quote(before) && quote(after);
        }
        !q.word || !part(before) && !part(after)
    })
}
/// Ohne Einrückung und nicht länger als nötig
fn cut(line: &str, (a, b): (usize, usize)) -> (String, (usize, usize)) {
    let edge = |mut i: usize| {
        while !line.is_char_boundary(i) {
            i -= 1;
        }
        i
    };
    let blank = (line.len() - line.trim_start().len()).min(a);
    let from = if a > blank + BEFORE { edge(a - BEFORE) } else { blank };
    let to = edge(line.len().min(b + AFTER));
    let lead = if from > blank { "…" } else { "" };
    let shift = |i: usize| i - from + lead.len();
    (format!("{lead}{}", &line[from..to]), (shift(a), shift(b)))
}

#[cfg(test)]
mod tests {
    use super::*;
    fn q(text: &str, case: bool, word: bool) -> Query {
        Query { text: text.into(), case, word }
    }
    #[test]
    fn words_values_and_case() {
        let l = "local a = world:find('altar') -- Altarstein";
        assert_eq!(find(l, &q("altar", false, false)), Some((22, 27)));
        assert_eq!(find(l, &q("Altar", true, false)), Some((33, 38)));
        assert_eq!(find(l, &q("Altar", true, true)), None);
        assert_eq!(find(l, &q("\"altar\"", false, false)), Some((22, 27)));
        assert_eq!(find("name = \"altar_2\"", &q("\"altar\"", false, false)), None);
    }
    #[test]
    fn a_finished_game_beside_the_source_is_not_searched() {
        let dir = std::env::temp_dir().join(format!("skald_find_{}", std::process::id()));
        for f in ["scenes/a.toml", "scripts/dist/a.luau", "dist/Game/scenes/a.toml", "cache/x.toml", "models/m.toml"] {
            let f = dir.join(f);
            std::fs::create_dir_all(f.parent().unwrap()).unwrap();
            std::fs::write(f, "").unwrap();
        }
        let all = list(&dir);
        std::fs::remove_dir_all(&dir).unwrap();
        assert_eq!(all, ["scenes/a.toml", "scripts/dist/a.luau"]);
    }
    #[test]
    fn a_long_line_is_cut_around_the_hit() {
        let l = format!("    {}näher am Ziel {}", "ä".repeat(200), "x".repeat(900));
        let (a, b) = find(&l, &q("ziel", false, false)).unwrap();
        let (t, at) = cut(&l, (a, b));
        assert_eq!(&t[at.0..at.1], "Ziel");
        assert!(t.starts_with('…') && t.len() < 400);
        let (t, at) = cut("  pos = 1", (2, 5));
        assert_eq!((t.as_str(), &t[at.0..at.1]), ("pos = 1", "pos"));
    }
}
