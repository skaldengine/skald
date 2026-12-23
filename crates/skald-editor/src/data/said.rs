//! Kommentare der Textdateien: was neben oder über einem Schlüssel steht, erklärt ihn auch im Editor.
use super::list;
use std::collections::HashMap;

/// Kommentar hinter oder über einem Schlüssel. Über einer Tabelle: unter ihrem Weg im Stück, leer für das Stück selbst
pub fn comments(text: &str) -> HashMap<String, String> {
    let (mut out, mut above) = (HashMap::new(), String::new());
    let mut at = String::new();
    for l in text.lines().map(str::trim) {
        if let Some(t) = l.strip_prefix('#') {
            above = format!("{above} {}", t.trim_matches(['#', ' ', '-'])).trim().into();
            continue;
        }
        if let Some(h) = header(l) {
            at = list::rest(h).into();
            if !above.is_empty() {
                out.entry(at.clone()).or_insert(std::mem::take(&mut above));
            }
            continue;
        }
        if let Some((k, v)) = l.split_once('=').filter(|_| !l.starts_with(['[', '{', '"', '\''])) {
            let behind = tail(v).unwrap_or_default();
            let all = [above.as_str(), behind].into_iter().filter(|t| !t.is_empty()).collect::<Vec<_>>().join("\n");
            if !all.is_empty() {
                out.insert(list::full(&at, k.trim()), all);
            }
        }
        above.clear();
    }
    out
}
/// `[bus.music]   # leise`: der Weg darin. Zeilen einer Liste fangen auch mit einer Klammer an, haben aber Kommas
pub fn header(l: &str) -> Option<&str> {
    let l = l.trim();
    let end = l.find(']')?;
    let rest = l[end..].trim_start_matches(']').trim_start();
    let path = l[..end].strip_prefix('[')?.trim_start_matches('[').trim();
    let good = !path.is_empty() && !path.contains([',', '=', '[', '{']) && (rest.is_empty() || rest.starts_with('#'));
    (good && path.parse::<f64>().is_err()).then_some(path)
}
/// Was in einer Zeile hinter `#` steht, wenn es nicht in einem Text steckt
fn tail(v: &str) -> Option<&str> {
    let (mut quote, mut skip) = (None, false);
    for (i, c) in v.char_indices() {
        match (quote, c) {
            _ if skip => skip = false,
            (Some('"'), '\\') => skip = true,
            (Some(q), c) if q == c => quote = None,
            (None, '"' | '\'') => quote = Some(c),
            (None, '#') => return Some(v[i + 1..].trim()),
            _ => {}
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn comments_explain_their_key() {
        let c = comments("# all of it\nspeed = 4.7   # m/s\nname = \"a # b\" # said\n\n[x]\ny = 1");
        assert_eq!(c["speed"], "all of it\nm/s");
        assert_eq!(c["name"], "said");
        let c = comments("# Mix\n[bus.music]\nvolume = -4 # dB\n# Loud\n[bus.fx]\nvolume = 1\na = [\n[1, 2],\n[3]\n]");
        assert_eq!((c["music"].as_str(), c["music.volume"].as_str(), c["fx"].as_str()), ("Mix", "dB", "Loud"));
        assert!(!c.contains_key("fx.volume"));
    }
}
