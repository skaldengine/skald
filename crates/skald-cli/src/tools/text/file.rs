//! `texts/<sprache>.toml` lesen und schreiben, mit dem, was über den Texten steht:
//! `#: wer`, `#= Ausgangstext der Übersetzung`, `#> neuer Ausgangstext`, dazu eigene Bemerkungen mit `# `.
use super::Source;
use anyhow::Result;
use skald_core::{story::near, texts::Table};
use std::{collections::BTreeMap, path::Path};

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Entry {
    pub key: String,
    pub note: String,
    /// Übersetzung, leer = fehlt
    pub text: String,
    /// Nach diesem Text wurde übersetzt
    pub from: String,
    /// So lautet er jetzt
    pub now: String,
    pub remarks: Vec<String>,
    pub used: bool,
}
impl Entry {
    pub fn is_old(&self) -> bool {
        !self.text.is_empty() && !self.from.is_empty() && self.from != self.now
    }
}
pub fn quote(t: &str) -> String {
    serde_json::to_string(t).unwrap_or_default()
}
fn unquote(t: &str) -> String {
    serde_json::from_str(t).unwrap_or_else(|_| t.to_string())
}
/// Schlüssel einer Zeile `name = …` oder `"a.b" = …`
fn key(l: &str) -> Option<String> {
    if let Some(r) = l.strip_prefix('"') {
        let (k, rest) = r.split_once('"')?;
        return rest.trim_start().starts_with('=').then(|| k.to_string());
    }
    let (k, _) = l.split_once('=')?;
    let k = k.trim();
    let plain = |c: char| c.is_alphanumeric() || "_-.\"".contains(c);
    (!k.is_empty() && k.chars().all(plain)).then(|| k.replace('"', ""))
}
/// Einträge mit ihren Bemerkungen. `t`: die Werte, so wie das Spiel sie liest
pub fn read(path: &Path, t: &Table) -> Result<BTreeMap<String, Entry>> {
    let body = if path.exists() { std::fs::read_to_string(path)? } else { String::new() };
    let mut out: BTreeMap<String, Entry> = BTreeMap::new();
    let (mut table, mut e) = (String::new(), Entry::default());
    for l in body.lines().map(str::trim) {
        if let Some(r) = l.strip_prefix("#=") {
            e.from = unquote(r.trim());
        } else if let Some(r) = l.strip_prefix("#>") {
            e.now = unquote(r.trim());
        } else if l.starts_with("#:") || l.is_empty() || l.starts_with("##") {
        } else if let Some(r) = l.strip_prefix('#') {
            e.remarks.push(r.trim().into());
        } else if let Some(r) = l.strip_prefix('[') {
            table = r.trim_end_matches(']').replace('"', "") + ".";
            e = Entry::default();
        } else if let Some(k) = key(l) {
            let k = format!("{table}{k}");
            let mut e = std::mem::take(&mut e);
            // Nur noch der neue Ausgangstext steht da: Jemand hat die Übersetzung nachgezogen
            if e.from.is_empty() {
                e.from = std::mem::take(&mut e.now);
            }
            (e.key, e.text) = (k.clone(), t.get(&k).cloned().unwrap_or_default());
            out.insert(k, e);
        }
    }
    for (k, v) in t {
        out.entry(k.clone()).or_insert_with(|| Entry { key: k.clone(), text: v.clone(), ..Default::default() });
    }
    Ok(out)
}
/// Texte des Spiels mit dem verbinden, was schon übersetzt ist. Hat sich ein Text und damit sein Schlüssel leicht
/// geändert, zieht die alte Übersetzung mit um und gilt als veraltet
pub fn merge(all: &[Source], mut old: BTreeMap<String, Entry>) -> Vec<Entry> {
    let mut out: Vec<Entry> = all
        .iter()
        .map(|s| {
            let mut e = old.remove(&s.key).unwrap_or_default();
            (e.key, e.note, e.now, e.used) = (s.key.clone(), s.note.clone(), s.text.clone(), true);
            if e.from.is_empty() && !e.text.is_empty() {
                e.from.clone_from(&e.now);
            }
            e
        })
        .collect();
    let group = |k: &str| k.rsplit_once('_').map_or(k, |g| g.0).to_string();
    for e in out.iter_mut().filter(|e| e.text.is_empty()) {
        let alike = old.values().filter(|o| group(&o.key) == group(&e.key) && !o.text.is_empty());
        let texts: Vec<String> = alike.map(|o| o.from.clone()).collect();
        let Some(from) = near(&e.now, texts.iter()).cloned() else { continue };
        let k = old.values().find(|o| o.from == from).map(|o| o.key.clone());
        if let Some(o) = k.and_then(|k| old.remove(&k)) {
            (e.text, e.from, e.remarks) = (o.text, o.from, o.remarks);
        }
    }
    out.extend(old.into_values().filter(|e| !e.text.is_empty()));
    out
}
pub fn write(lang: &str, source: &str, all: &[Entry]) -> String {
    let mut out = format!(
        "## Translation {source} -> {lang}. An empty text is not translated yet and appears in '{source}'.\n\
         ## '#=' is the text it was translated from. If '#>' follows, the text has changed: adjust the translation\n\
         ## and delete the '#=' line. Your own notes start with '# '. 'skald text check {lang}' finds mistakes.\n"
    );
    let mut group = String::new();
    let mut end = false;
    for e in all {
        let g = e.key.rsplit_once('.').map_or("", |g| g.0).to_string();
        if !e.used && !end {
            out += "\n## ---- No longer used, can be deleted ----\n";
            end = true;
        } else if g != group && e.used {
            out += &format!("\n## ---- {g} ----\n");
            group = g;
        }
        out += "\n";
        if !e.note.is_empty() {
            out += &format!("#: {}\n", e.note);
        }
        e.remarks.iter().for_each(|r| out += &format!("# {r}\n"));
        if e.text.is_empty() || !e.is_old() {
            let t = if e.used { &e.now } else { &e.from };
            out += &format!("#= {}\n", quote(t));
        } else {
            out += &format!("#= {}\n#> {}\n", quote(&e.from), quote(&e.now));
        }
        out += &format!("{} = {}\n", quote(&e.key), quote(&e.text));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    fn source(k: &str, t: &str) -> Source {
        Source { key: k.into(), note: "mara".into(), text: t.into() }
    }
    fn again(body: &str) -> BTreeMap<String, Entry> {
        let p = std::env::temp_dir().join(format!("skald_text_{}_{}.toml", std::process::id(), body.len()));
        std::fs::write(&p, body).unwrap();
        let r = read(&p, &skald_core::texts::read_table(p.clone()).unwrap()).unwrap();
        let _ = std::fs::remove_file(p);
        r
    }
    #[test]
    fn changed_texts_are_noticed_and_notes_stay() {
        let first = merge(&[source("talk.a.mara_1", "Hello \"you\"\nthere")], BTreeMap::new());
        let body = write("de", "en", &first).replace("= \"\"", "= \"Hallo\"").replace("\n#=", "\n# formal\n#=");
        let old = again(&body);
        assert_eq!(old["talk.a.mara_1"].from, "Hello \"you\"\nthere");
        assert_eq!(old["talk.a.mara_1"].remarks, ["formal"]);
        // Text leicht geändert, dadurch neuer Schlüssel
        let next = merge(&[source("talk.a.mara_2", "Hello \"you\"\nthere!")], old);
        assert_eq!((next.len(), next[0].is_old(), &next[0].text[..]), (1, true, "Hallo"));
        // Nachgezogen: die Zeile mit dem alten Text ist weg
        let body: String =
            write("de", "en", &next).lines().filter(|l| !l.starts_with("#=")).fold("".into(), |a, l| a + l + "\n");
        assert!(!merge(&[source("talk.a.mara_2", "Hello \"you\"\nthere!")], again(&body))[0].is_old());
    }
    #[test]
    fn tables_and_unused_texts() {
        let old = again("[menu]\nstart = \"Los\"\n[old]\nx = \"weg\"\n");
        let all = merge(&[source("menu.start", "Go")], old);
        assert_eq!((all[0].text.as_str(), all[0].is_old()), ("Los", false));
        assert_eq!((all[1].key.as_str(), all[1].used), ("old.x", false));
    }
}
