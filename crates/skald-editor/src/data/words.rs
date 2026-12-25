//! Schlüssel einer Tabelle, wie sie in der Anleitung stehen: Name, Vorgabe, Bedeutung. Daraus werden Felder, ohne dass
//! jemand sie für den Editor noch einmal aufschreibt. Wer in der Anleitung eine Tabelle ergänzt, ergänzt auch hier.
use super::cells;
use crate::inspector::help::plain;
use skald_edit::Value;
use std::{
    collections::{BTreeMap, BTreeSet, HashSet},
    sync::{Mutex, OnceLock},
};

/// Seiten mit Tabellen für Dateien, die keine Szenen sind
const PAGES: &[(&str, &str)] = &[
    ("scene-format", include_str!("../../../../docs/en/scene-format.md")),
    ("beasts", include_str!("../../../../docs/en/beasts.md")),
    ("faces", include_str!("../../../../docs/en/faces.md")),
    ("motion", include_str!("../../../../docs/en/motion.md")),
    ("ai", include_str!("../../../../docs/en/ai.md")),
    ("bosses", include_str!("../../../../docs/en/bosses.md")),
    ("companions", include_str!("../../../../docs/en/companions.md")),
    ("villages", include_str!("../../../../docs/en/villages.md")),
    ("residents", include_str!("../../../../docs/en/residents.md")),
    ("cutscenes", include_str!("../../../../docs/en/cutscenes.md")),
    ("playtest", include_str!("../../../../docs/en/playtest.md")),
    ("quests", include_str!("../../../../docs/en/quests.md")),
    ("settings", include_str!("../../../../docs/en/settings.md")),
    ("saving", include_str!("../../../../docs/en/saving.md")),
    ("shipping", include_str!("../../../../docs/en/shipping.md")),
    ("sound", include_str!("../../../../docs/en/sound.md")),
    ("texts", include_str!("../../../../docs/en/texts.md")),
    ("dialogue", include_str!("../../../../docs/en/dialogue.md")),
    ("networking", include_str!("../../../../docs/en/networking.md")),
    ("ui", include_str!("../../../../docs/en/ui.md")),
    ("land", include_str!("../../../../docs/en/land.md")),
    ("racing", include_str!("../../../../docs/en/racing.md")),
    ("effects", include_str!("../../../../docs/en/effects.md")),
    ("2d", include_str!("../../../../docs/en/2d.md")),
];

#[derive(Clone, Debug, PartialEq)]
pub struct Word {
    pub key: String,
    /// `Null`: In der Anleitung steht kein Wert, sondern ein Wort oder ein Strich
    pub default: Value,
    /// Ohne ihn liest die Engine die Datei nicht
    pub need: bool,
    pub help: &'static str,
    /// Werte in Anführungszeichen, die in der Erklärung stehen
    pub choice: &'static [&'static str],
    /// Eine Liste von Texten
    pub texts: bool,
}

/// `sound#bus.<name>`: die Schlüssel dieser Tabelle in ihrer Reihenfolge. Leer: steht nicht in der Anleitung
pub fn table(at: &str) -> &'static [Word] {
    if let Some(own) = super::kinds::brought::words(at) {
        return own;
    }
    static ALL: OnceLock<BTreeMap<String, Vec<Word>>> = OnceLock::new();
    let all = ALL.get_or_init(|| {
        let mut m = BTreeMap::new();
        PAGES.iter().for_each(|(page, text)| read(page, text, &mut m));
        m
    });
    all.get(at).map_or(&[], |v| v)
}
/// Texte, die es nur einmal gibt und die bleiben. So kosten Erklärungen aus Kommentaren nicht bei jedem Bild neu
pub fn keep(t: &str) -> &'static str {
    static ALL: OnceLock<Mutex<HashSet<&'static str>>> = OnceLock::new();
    let mut all = ALL.get_or_init(Default::default).lock().unwrap();
    match all.get(t) {
        Some(t) => t,
        None => {
            let t: &'static str = Box::leak(t.to_string().into_boxed_str());
            all.insert(t);
            t
        }
    }
}
/// Eine Auswahl, die es nur einmal gibt und die bleibt
pub fn keep_list(new: Vec<&'static str>) -> &'static [&'static str] {
    static ALL: Mutex<BTreeSet<&'static [&'static str]>> = Mutex::new(BTreeSet::new());
    let mut have = ALL.lock().unwrap();
    if let Some(old) = have.get(&new[..]) {
        return old;
    }
    let new: &'static [&'static str] = new.leak();
    have.insert(new);
    new
}
fn read(page: &str, text: &str, m: &mut BTreeMap<String, Vec<Word>>) {
    let mut at = String::new();
    let trim = |t: &str| t.trim_start_matches('[').trim_end_matches(']').to_lowercase();
    let mut code = false;
    // Eine Tabelle, die Arten aufzählt: `| `kind` | Makes | Its keys |`. Jede Art hat eigene Schlüssel
    let mut sorts: Vec<&'static str> = vec![];
    for l in text.lines() {
        if !l.starts_with('|') && !sorts.is_empty() {
            let all: &'static [&'static str] = std::mem::take(&mut sorts).leak();
            let kind = m.get_mut(&format!("{page}#{at}")).and_then(|t| t.iter_mut().find(|w| w.key == "kind"));
            if let Some(w) = kind {
                w.choice = all;
            }
        }
        if l.starts_with("```") {
            code = !code;
        }
        if code {
            continue;
        }
        let first = l.split('`').nth(1).unwrap_or_default();
        if l.starts_with('#') {
            at = if first.is_empty() { l.trim_matches(['#', ' ']).to_lowercase() } else { trim(first) };
        } else if l.starts_with("| Key of `") || l.starts_with("`[") {
            at = trim(first);
            // `[canvas.look]`: `exposure` 1, `contrast` 1
            if let Some((_, all)) = l.split_once("]`: `") {
                add(m, format!("{page}#{at}"), cells::keys(&format!("`{all}")));
            }
        }
        if !l.starts_with("| `") {
            continue;
        }
        let l = l.replace("| |", "|  |");
        let cells: Vec<&str> = l.trim().trim_start_matches('|').trim_end_matches('|').split(" | ").collect();
        let cells: Vec<&str> = cells.iter().map(|c| c.trim()).collect();
        // Kopf einer Tabelle, die ihren Namen selbst nennt: | `[limits]` | Default | |
        if first.starts_with('[') {
            let last = cells[cells.len() - 1];
            if cells.get(1) == Some(&"Default") {
                at = trim(first);
            } else if last.starts_with('`') {
                add(m, format!("{page}#{}", trim(first)), cells::keys(last));
            }
            continue;
        }
        if first == "kind" && cells.last() == Some(&"Its keys") {
            sorts.push("");
            continue;
        }
        if !sorts.is_empty() {
            sorts.retain(|s| !s.is_empty());
            sorts.push(keep(first));
            add(m, format!("{page}#{at}:{first}"), cells::keys(cells[cells.len() - 1]));
            continue;
        }
        let keys: Vec<&str> = cells[0].split('`').skip(1).step_by(2).collect();
        let good = |k: &str| k.chars().all(|c| c.is_ascii_alphanumeric() || c == '_');
        if cells.len() < 2 || !keys.iter().all(|k| good(k)) {
            continue;
        }
        let of = m.entry(format!("{page}#{at}")).or_default();
        let cell = if cells.len() > 2 { cells[cells.len() - 2] } else { "" };
        for (k, (default, more)) in keys.iter().zip(defaults(cell, keys.len())) {
            if of.iter().any(|w| w.key == *k) {
                continue;
            }
            let said = cells[cells.len() - 1];
            let help = keep(format!("{} {more}", plain(said)).trim());
            let choice = choice(said, &default);
            let texts = cells.get(1) == Some(&"list of strings") || said.contains("(texts)");
            of.push(Word { key: k.to_string(), default, need: cell.starts_with("required"), help, choice, texts });
        }
    }
}
/// Was schon ausführlicher dasteht, bleibt
fn add(m: &mut BTreeMap<String, Vec<Word>>, at: String, all: Vec<Word>) {
    let of = m.entry(at).or_default();
    all.into_iter().for_each(|w| {
        if !of.iter().any(|o| o.key == w.key) {
            of.push(w)
        }
    });
}
/// Vorgabe je Schlüssel: `0.35, 1.85` für zwei, sonst dieselbe für alle. Dahinter, was sich nicht als Wert lesen lässt
fn defaults(cell: &str, n: usize) -> Vec<(Value, String)> {
    let one = |t: &str| {
        let t = t.trim().trim_matches('`').replace('−', "-");
        match serde_json::from_str::<Value>(&t) {
            Ok(v) => (v, String::new()),
            _ if t.is_empty() || t == "–" || t.starts_with("required") => (Value::Null, String::new()),
            _ => (Value::Null, format!("Without it: {}.", plain(&t))),
        }
    };
    let parts: Vec<&str> = cell.split(", ").collect();
    if n > 1 && parts.len() == n { parts.into_iter().map(one).collect() } else { vec![one(cell); n] }
}
/// Zwei oder mehr Werte wie `"stereo"`: Dann wählt man aus
fn choice(said: &str, default: &Value) -> &'static [&'static str] {
    let mut all: Vec<&'static str> = vec![];
    for t in said.split('`').skip(1).step_by(2) {
        if let Some(w) = t.strip_prefix('"').and_then(|t| t.strip_suffix('"')).filter(|w| !w.contains('"'))
            && !w.is_empty()
            && !all.contains(&w)
        {
            all.push(keep(w));
        }
    }
    let fits = default.is_null() || default.as_str().is_some_and(|d| all.contains(&d));
    if all.len() < 2 || !fits { &[] } else { all.leak() }
}

#[cfg(test)]
mod tests {
    use super::*;
    use skald_edit::json;
    fn word(at: &str, key: &str) -> Word {
        table(at).iter().find(|w| w.key == key).unwrap_or_else(|| panic!("{at} has no {key}")).clone()
    }
    #[test]
    fn the_manual_says_what_a_file_may_contain() {
        assert_eq!(word("scene-format#characters", "weight").default, json!(80));
        assert!(word("scene-format#characters", "radius").need);
        assert_eq!(word("scene-format#weapon", "second").default, json!(0.115));
        assert_eq!(word("scene-format#weapon", "scale").default, json!(1));
        assert_eq!(word("sound#sound.<name>", "vary_pitch").default, json!(0));
        assert_eq!(word("playtest#limits", "quiet").default, json!(90));
        assert_eq!(word("playtest#goal", "radius").default, json!(1.4));
        assert_eq!(word("scene-format#game.toml", "load").choice, ["all", "scene"]);
        assert_eq!(word("sound#master", "output").choice.len(), 4);
        assert!(word("sound#sound.<name>", "files").help.contains("Without it: the file of the same name."));
        assert_eq!(word("ai#tactics", "flankers").default, json!(1));
        assert_eq!(word("ai#tactics", "together").default, json!(false));
        assert_eq!(word("ai#minds/<name>.toml", "like").choice.len(), 10);
        assert_eq!(word("bosses#tell", "least").default, json!(0.45));
        assert!(word("bosses#pattern", "moves").need && word("bosses#phase", "patterns").texts);
        assert_eq!(word("bosses#react", "to").choice.len(), 4);
        assert_eq!(word("companions#down", "share").default, json!(0.4));
        assert_eq!(word("residents#deed.<name>", "fades").default, json!(4));
        assert_eq!(word("residents#deed.<name>", "worth").default, json!(-0.3));
        assert_eq!(word("ai#minds/<name>.toml", "far").default, json!(0));
        assert_eq!(word("faces#life", "blink").default, json!(4.2));
    }
    #[test]
    fn a_kind_has_keys_of_its_own() {
        assert_eq!(word("land#layers", "kind").choice.len(), 18);
        assert_eq!(word("land#layers:peak", "radius").default, json!(600));
        assert!(word("land#layers:peak", "at").need && word("land#layers:river", "from").need);
        assert!(!table("land#layers").iter().any(|w| w.key == "peak"));
        assert_eq!(word("land#splines", "kind").choice.len(), 6);
        assert_eq!(word("racing#wall", "kind").choice, ["rail", "concrete", "tyres", "fence"]);
        assert_eq!(word("racing#kerb", "step").default, json!(1.5));
        assert_eq!(word("2d#canvas.look", "bloom_from").default, json!(0.8));
        assert_eq!(word("2d#canvas.sun", "front").default, json!(0.7));
    }
}
