//! Einträge in eine Liste einfügen, ohne ihre Form zu ändern: eine Zeile je Eintrag bleibt eine Zeile je Eintrag.
use toml_edit::{Array, InlineTable, Value};

/// `v` wird der Eintrag Nummer `i`. Kommentare bleiben hinter dem Eintrag, hinter dem sie stehen
pub fn insert(a: &mut Array, i: usize, mut v: Value) {
    let n = a.len();
    if let Some(t) = v.as_inline_table_mut() {
        order(t, a.get(i.min(n.max(1) - 1)).and_then(|o| o.as_inline_table()));
    }
    let prefix = |v: &Value| v.decor().prefix().and_then(|p| p.as_str()).unwrap_or_default().to_string();
    let suffix = |v: &Value| v.decor().suffix().and_then(|p| p.as_str()).unwrap_or_default().to_string();
    // Einrückung wie bei den anderen: ab dem letzten Zeilenumbruch
    let lead = a.iter().last().map(&prefix).unwrap_or_default();
    let lead = lead.rfind('\n').map_or(String::from(if n == 0 { "" } else { " " }), |k| lead[k..].into());
    if i < n {
        let old = a.get(i).map(&prefix).unwrap_or_default();
        *v.decor_mut() = toml_edit::Decor::new(old, "");
        a.insert_formatted(i, v);
        if let Some(next) = a.get_mut(i + 1) {
            let end = suffix(next);
            *next.decor_mut() = toml_edit::Decor::new(lead, end);
        }
        return;
    }
    // Hinter dem letzten: Was dort bis zur Klammer steht, bleibt am Ende
    let rest = a.trailing().as_str().unwrap_or_default().to_string();
    let last = a.iter().last().map(&suffix).unwrap_or_default();
    let tail = if last.contains('\n') { last.clone() } else { String::new() };
    if let Some(l) = a.iter_mut().last().filter(|_| !tail.is_empty()) {
        let p = prefix(l);
        *l.decor_mut() = toml_edit::Decor::new(p, "");
    }
    let (note, close) = match rest.rfind('\n') {
        Some(k) => (rest[..k].trim_end().to_string(), rest[k..].to_string()),
        None => (String::new(), rest),
    };
    *v.decor_mut() = toml_edit::Decor::new(note + &lead, tail);
    a.push_formatted(v);
    a.set_trailing(close);
}
/// Schlüssel wie beim Nachbarn, ohne einen steht vorn, woran man den Eintrag erkennt
fn order(t: &mut InlineTable, like: Option<&InlineTable>) {
    const FIRST: [&str; 4] = ["t", "name", "kind", "sound"];
    let place = |k: &str| match like {
        Some(l) => l.iter().position(|x| x.0 == k).unwrap_or(l.len()),
        None => FIRST.iter().position(|f| *f == k).unwrap_or(FIRST.len()),
    };
    t.sort_values_by(|a, _, b, _| place(a.get()).cmp(&place(b.get())));
    t.fmt();
}

#[cfg(test)]
mod tests {
    use super::*;
    fn with(text: &str, i: usize) -> String {
        let mut d: toml_edit::DocumentMut = text.parse().unwrap();
        insert(d["a"].as_array_mut().unwrap(), i, "9".parse().unwrap());
        let out = d.to_string();
        out.parse::<toml_edit::DocumentMut>().unwrap();
        out
    }
    #[test]
    fn a_list_keeps_its_form() {
        assert_eq!(with("a = [1, 2]", 0), "a = [9, 1, 2]\n");
        assert_eq!(with("a = [1, 2]", 1), "a = [1, 9, 2]\n");
        assert_eq!(with("a = [1, 2]", 2), "a = [1, 2, 9]\n");
        assert_eq!(with("a = []", 0), "a = [9]\n");
        assert_eq!(with("a = [\n  1,\n  2,\n]\n", 1), "a = [\n  1,\n  9,\n  2,\n]\n");
        assert_eq!(with("a = [\n  1,\n  2,\n]\n", 2), "a = [\n  1,\n  2,\n  9,\n]\n");
    }
    #[test]
    fn comments_stay_behind_their_item() {
        let t = "a = [\n  1, # one\n  2, # two\n]\n";
        assert_eq!(with(t, 1), "a = [\n  1, # one\n  9,\n  2, # two\n]\n");
        assert_eq!(with(t, 2), "a = [\n  1, # one\n  2, # two\n  9,\n]\n");
    }
}
