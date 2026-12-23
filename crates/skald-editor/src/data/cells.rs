//! Schlüssel, die eine einzige Zelle der Anleitung aufzählt: `` `size` 70 (metres), `kind` `"rail"` (`rail`, `fence`) ``.
use super::words::{Word, keep};
use crate::inspector::help::plain;
use skald_edit::Value;

/// Ein Name in Klammern gehört zur Erklärung des Schlüssels davor
pub fn keys(cell: &str) -> Vec<Word> {
    let mut out: Vec<(String, String, Vec<&str>)> = vec![];
    let mut depth = 0i32;
    for (n, t) in cell.split('`').enumerate() {
        if n % 2 == 0 {
            depth += t.matches('(').count() as i32 - t.matches(')').count() as i32;
            if let Some(o) = out.last_mut() {
                o.1 += t;
            }
        } else if depth == 0 && name(t) {
            out.push((t.into(), String::new(), vec![]));
        } else if let Some(o) = out.last_mut() {
            o.1 += &format!("`{t}`");
            o.2.push(t);
        }
    }
    out.into_iter().map(|(key, rest, codes)| word(key, &rest, &codes)).collect()
}
fn name(t: &str) -> bool {
    t.starts_with(|c: char| c.is_ascii_lowercase()) && t.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
}
fn word(key: String, rest: &str, codes: &[&str]) -> Word {
    let (head, said) = rest.split_once('(').unwrap_or((rest, ""));
    let said = said.rsplit_once(')').map_or(said, |s| s.0);
    let head = head.trim_matches([' ', ',', '`', '.']);
    let head = head.strip_suffix(" or").or(head.strip_suffix(" and")).unwrap_or(head);
    let need = head == "required";
    let default = serde_json::from_str::<Value>(&head.replace('−', "-")).unwrap_or(Value::Null);
    let choice: Vec<&'static str> = codes.iter().filter(|c| name(c)).map(|c| keep(c)).collect();
    let choice: &'static [&'static str] = if choice.len() > 1 { choice.leak() } else { &[] };
    Word { key, default, need, help: keep(plain(said).trim()), choice, texts: false }
}

#[cfg(test)]
mod tests {
    use super::*;
    use skald_edit::json;
    #[test]
    fn one_cell_names_many_keys() {
        let k =
            keys("`at` required, `radius` 120 or `area`, `height` (otherwise what is there), `soft` 1.0 (0 = canyon)");
        assert_eq!(k.iter().map(|w| w.key.as_str()).collect::<Vec<_>>(), ["at", "radius", "area", "height", "soft"]);
        assert!(k[0].need && !k[1].need);
        assert_eq!((&k[1].default, &k[3].default, &k[4].default), (&json!(120), &Value::Null, &json!(1.0)));
        assert_eq!((k[3].help, k[4].help), ("otherwise what is there", "0 = canyon"));
        let k = keys("`kind` `\"rail\"` (`rail`, `fence`), `height` `[0, 100]`");
        assert_eq!((k[0].choice, &k[0].default), (&["rail", "fence"][..], &json!("rail")));
        assert_eq!(k[1].default, json!([0, 100]));
    }
}
