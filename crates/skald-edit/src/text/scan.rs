//! Eine Datei in Stücke teilen: eins je Tabelle, mit den Kommentaren direkt darüber und allen ihren Untertabellen.
use super::Block;
use crate::ThingId;
use anyhow::{Result, anyhow};

/// Eine Zeile außerhalb von Texten und Listen
pub(super) enum Row<'t> {
    Blank,
    Comment,
    /// `[a.b]` oder `[[a.b]]`
    Header {
        path: &'t str,
        list: bool,
    },
    Value,
}
/// Wo ein Stück beginnt und wie seine Tabelle heißt. Ohne Namen: nur Kommentare.
struct Mark {
    at: usize,
    key: String,
    list: bool,
}

/// `next` vergibt Nummern. Das erste Stück ist immer die Wurzel, auch wenn sie leer ist.
pub fn pieces(text: &str, mut next: impl FnMut() -> ThingId) -> Result<Vec<Block>> {
    toml::de::DeTable::parse(text).map_err(|e| anyhow!("{e}"))?;
    let mut marks = vec![Mark { at: 0, key: String::new(), list: false }];
    // Kommentare, die direkt über der nächsten Zeile stehen, und die erste Lücke seit dem letzten Wert
    let (mut above, mut gap): (Option<usize>, Option<usize>) = (None, None);
    let mut loose: Option<usize> = None;
    let mut at = 0;
    while at < text.len() {
        let (row, end) = line(text, at);
        match row {
            Row::Blank => {
                // Kommentare mit einer Leerzeile dahinter gehören zu keiner Tabelle
                loose = loose.or(above.filter(|_| gap.is_some()));
                gap = gap.or(Some(at));
                above = None;
            }
            Row::Comment => above = above.or(Some(at)),
            Row::Value => (above, gap, loose) = (None, None, None),
            Row::Header { path, list } => {
                let parts = super::Path::parse(path)?;
                let last = marks.last().unwrap();
                let first = parts.first().to_string();
                if parts.len() == 1 || last.key != first {
                    if let Some(l) = loose {
                        marks.push(Mark { at: l, key: String::new(), list: false });
                    }
                    marks.push(Mark { at: above.unwrap_or(at), key: first, list: list && parts.len() == 1 });
                }
                (above, gap, loose) = (None, None, None);
            }
        }
        at = end;
    }
    if let Some(l) = loose.or(above.filter(|_| gap.is_some())).filter(|l| *l > 0) {
        marks.push(Mark { at: l, key: String::new(), list: false });
    }
    let ends = marks.iter().skip(1).map(|m| m.at).chain([text.len()]).collect::<Vec<_>>();
    let make = |(i, (m, end)): (usize, (&Mark, usize))| {
        let id = if i > 0 && m.key.is_empty() { Block::NONE } else { next() };
        Block::new(id, &m.key, m.list, &text[m.at..end])
    };
    Ok(marks.iter().zip(ends).enumerate().map(make).collect())
}
/// Art der Zeile ab `at` und wo die nächste beginnt. Ein Wert reicht bis zu seinem Ende, auch über viele Zeilen.
pub(super) fn line(text: &str, at: usize) -> (Row<'_>, usize) {
    let all = &text[at..];
    let end = all.find('\n').map_or(text.len(), |n| at + n + 1);
    let l = text[at..end].trim();
    if l.is_empty() {
        return (Row::Blank, end);
    }
    if l.starts_with('#') {
        return (Row::Comment, end);
    }
    if let Some(h) = l.strip_prefix('[') {
        let (h, list) = h.strip_prefix('[').map_or((h, false), |h| (h, true));
        return (Row::Header { path: &h[..closing(h)], list }, end);
    }
    (Row::Value, at + value_end(all))
}
/// Stelle der ersten `]` außerhalb von Anführungszeichen
fn closing(h: &str) -> usize {
    let mut quote = None;
    for (i, c) in h.char_indices() {
        match (quote, c) {
            (None, ']') => return i,
            (None, '"' | '\'') => quote = Some(c),
            (Some(q), c) if q == c => quote = None,
            _ => {}
        }
    }
    h.len()
}
/// Länge einer Zuweisung mitsamt ihrem Zeilenumbruch
pub fn value_end(t: &str) -> usize {
    let b = t.as_bytes();
    let (mut i, mut depth) = (0, 0i32);
    while i < b.len() {
        match b[i] {
            b'\n' if depth <= 0 => return i + 1,
            b'[' | b'{' => depth += 1,
            b']' | b'}' => depth -= 1,
            b'#' => {
                i += t[i..].find('\n').unwrap_or(t.len() - i);
                continue;
            }
            b'"' | b'\'' => {
                i = string_end(t, i);
                continue;
            }
            _ => {}
        }
        i += 1;
    }
    t.len()
}
/// Stelle hinter dem Text, der bei `at` beginnt
fn string_end(t: &str, at: usize) -> usize {
    let b = t.as_bytes();
    let q = b[at];
    let long = b[at..].starts_with(&[q; 3]);
    let mut i = at + if long { 3 } else { 1 };
    while i < b.len() {
        if q == b'"' && b[i] == b'\\' {
            i += 2;
        } else if long && b[i..].starts_with(&[q; 3]) {
            // Bis zu zwei Anführungszeichen dürfen noch zum Text gehören
            let more = b[i + 3..].iter().take(2).take_while(|c| **c == q).count();
            return i + 3 + more;
        } else if !long && b[i] == q {
            return i + 1;
        } else {
            i += 1;
        }
    }
    b.len()
}

#[cfg(test)]
mod tests {
    use super::*;
    const TEXT: &str = r#"# Kopf
height = "a.hgt"
list = [
  [1, 2], # ]
  [3, 4],
]

# über env
[env]
fog = 0.1

# ------ Dorf

# das Haus
[[entity]]
name = "a # [b]"
[entity.light]
power = 3
# unter dem Licht

[[entity.x]]
t = """
[[entity]]
"""
[[place]]
rows = """
1 2 3
"""

# Ende
"#;
    #[test]
    fn pieces_give_back_the_text() {
        let mut n = 0;
        let mut next = || {
            n += 1;
            ThingId(n)
        };
        let b = pieces(TEXT, &mut next).unwrap();
        assert_eq!(b.iter().map(|b| b.to_text()).collect::<String>(), TEXT);
        let keys: Vec<_> = b.iter().map(|b| (b.key.as_str(), b.id.0)).collect();
        assert_eq!(keys, [("", 1), ("env", 2), ("", 0), ("entity", 3), ("place", 4), ("", 0)]);
        assert!(b[1].to_text().starts_with("# über env\n[env]"));
        assert_eq!(b[2].to_text(), "# ------ Dorf\n\n");
        assert!(b[3].to_text().ends_with("[[entity]]\n\"\"\"\n"));
        assert_eq!(pieces("", next).unwrap().len(), 1);
    }
}
