//! Tabellen, die eine Liste in einer Tabelle bilden: `[[gold.layers]]`. Hier wechseln ganze Stücke Text den Platz,
//! jedes mit seinen Kommentaren und Untertabellen.
use super::{
    Path,
    format::{key, write_value},
    scan::{Row, line},
};
use anyhow::{Result, ensure};
use serde_json::Value;
use std::ops::Range;

/// Wo jedes `[[name.list]]` steht. `way` ist der Weg dorthin samt Namen der Tabelle
fn find(text: &str, way: &[String]) -> Vec<Range<usize>> {
    let mut out: Vec<Range<usize>> = vec![];
    let (mut at, mut above, mut open) = (0, None, false);
    while at < text.len() {
        let (row, end) = line(text, at);
        match row {
            Row::Comment => above = above.or(Some(at)),
            Row::Blank | Row::Value => above = None,
            Row::Header { path, list } => {
                let parts = Path::parse(path).map(|p| p.parts().to_vec()).unwrap_or_default();
                let start = above.take().unwrap_or(at);
                let own = list && parts == way;
                // Eine Untertabelle gehört noch dazu
                if (own || !parts.starts_with(way)) && open {
                    out.last_mut().unwrap().end = start;
                    open = false;
                }
                if own {
                    out.push(start..text.len());
                    open = true;
                }
            }
        }
        at = end;
    }
    out
}
/// Einen Eintrag einsetzen, `nr` ist danach seine Nummer
pub fn insert(text: &str, way: &[String], nr: usize, v: &Value) -> Result<String> {
    let all = find(text, way);
    ensure!(nr <= all.len(), "the list has {} items", all.len());
    let head: Vec<String> = way.iter().map(|k| key(k)).collect();
    let mut new = format!("[[{}]]\n", head.join("."));
    for (k, v) in v.as_object().into_iter().flatten().filter(|v| !v.1.is_null()) {
        new += &format!("{} = {}\n", key(k), write_value(v));
    }
    // Vor das nächste, sonst hinter das letzte, sonst ans Ende der Tabelle
    let at = all.get(nr).map(|r| r.start).or(all.last().map(|r| r.end)).unwrap_or(text.len());
    let keep = |r: &str| r.trim_end_matches(['\n', '\r']).len();
    let before = keep(&text[..at]);
    let (a, gap, b) = (&text[..before], &text[before..at], &text[at..]);
    let first = if gap.is_empty() && !a.is_empty() { "\n" } else { "" };
    // Hinter dem letzten steht die Leerzeile vor der nächsten Tabelle: Sie bleibt dort
    Ok(if at == text.len() && !gap.is_empty() {
        let (one, rest) = gap.split_at(gap.find('\n').map_or(0, |n| n + 1));
        format!("{a}{one}{new}{rest}")
    } else {
        format!("{a}{gap}{first}{new}{b}")
    })
}
/// Eintrag `from` ist danach Nummer `to`
pub fn shift(text: &str, way: &[String], from: usize, to: usize) -> Result<String> {
    let all = find(text, way);
    ensure!(from.max(to) < all.len(), "the list has {} items", all.len());
    // Was zwischen zwei Einträgen steht, gehört zum oberen. Lücken gibt es also keine, solange sie beieinander stehen
    ensure!(all.windows(2).all(|w| w[0].end == w[1].start), "other tables stand between the items, move them as text");
    let (start, end) = (all[0].start, all[all.len() - 1].end);
    let last = text[..end].trim_end_matches(['\n', '\r']).len();
    let mut parts: Vec<&str> = all.iter().map(|r| &text[r.start..r.end.min(last)]).collect();
    let one = parts.remove(from);
    parts.insert(to, one);
    let mut mid = String::new();
    for (i, p) in parts.iter().enumerate() {
        mid += if i + 1 == parts.len() { p.trim_end_matches(['\n', '\r']) } else { p };
        if i + 1 < parts.len() && !p.ends_with('\n') {
            mid.push('\n');
        }
    }
    Ok(format!("{}{mid}{}", &text[..start], &text[last..]))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    const T: &str =
        "# stone\n[a]\nx = 1\n# one\n[[a.l]]\nn = 1\n[a.l.sub]\nk = 2\n# two\n[[a.l]]\nn = 2\n\n[[a.l]]\nn = 3\n\n";
    fn way() -> Vec<String> {
        vec!["a".into(), "l".into()]
    }
    fn order(t: &str) -> Vec<i64> {
        let v: Value = toml::from_str(t).unwrap();
        v["a"]["l"].as_array().unwrap().iter().map(|l| l["n"].as_i64().unwrap()).collect()
    }
    #[test]
    fn items_move_with_their_comments() {
        let t = shift(T, &way(), 0, 2).unwrap();
        assert_eq!(order(&t), [2, 3, 1]);
        assert!(t.contains("# one\n[[a.l]]\nn = 1\n[a.l.sub]\nk = 2") && t.ends_with("k = 2\n\n"), "{t}");
        assert_eq!(order(&shift(&t, &way(), 2, 0).unwrap()), [1, 2, 3]);
        assert_eq!(order(&shift(T, &way(), 2, 1).unwrap()), [1, 3, 2]);
        assert!(shift(T, &way(), 0, 3).is_err());
    }
    #[test]
    fn new_items_go_where_they_belong() {
        for nr in 0..=3 {
            let t = insert(T, &way(), nr, &json!({ "n": 9, "none": null })).unwrap();
            let mut want = vec![1, 2, 3];
            want.insert(nr, 9);
            assert_eq!(order(&t), want, "{t}");
            assert!(t.ends_with("\n\n") && !t.contains("none"));
        }
        let t = insert("[a]\nx = 1\n\n", &way(), 0, &json!({ "n": 4 })).unwrap();
        assert_eq!(t, "[a]\nx = 1\n[[a.l]]\nn = 4\n\n");
        assert_eq!(insert("[a]", &way(), 0, &json!({})).unwrap(), "[a]\n[[a.l]]\n");
    }
}
