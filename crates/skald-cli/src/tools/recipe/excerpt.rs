//! Aus einer Beispielszene das herausziehen, was sie besonders macht: Abschnitte und Schlüssel, die der
//! Grundszene fehlen, dazu Materialien und die Aufrufe im Skript.
use anyhow::{Context, Result};
use std::{collections::BTreeSet, path::Path};

/// So viele Abschnitte derselben Art reichen als Beispiel
const SAME: usize = 2;

pub struct Excerpt {
    pub about: String,
    name: String,
    scene: String,
    materials: String,
    calls: Vec<String>,
    /// Kommentar am Anfang des Skripts
    script: String,
    keys: BTreeSet<String>,
}
impl Excerpt {
    pub fn read(home: &Path, name: &str, base: &str) -> Result<Self> {
        let read = |p: String| std::fs::read_to_string(home.join(&p)).unwrap_or_default();
        let scene = std::fs::read_to_string(home.join(format!("scenes/{name}.toml")))
            .with_context(|| format!("There is no recipe '{name}'"))?;
        let known = keys(&read(format!("scenes/{base}.toml")));
        let known_mats = keys(&read("materials.toml".into()));
        let script = read(format!("scripts/{name}.luau"));
        let old: BTreeSet<String> = calls(&read(format!("scripts/{base}.luau"))).into_iter().collect();
        let materials = read(format!("materials/{name}.toml"));
        Ok(Self {
            about: header(&scene, '#'),
            name: name.into(),
            keys: keys(&scene).difference(&known).cloned().collect(),
            scene: special(&scene, &known, false),
            materials: special(&materials, &known_mats, true),
            calls: calls(&script).into_iter().filter(|c| !old.contains(c)).collect(),
            script: header(&script, '-'),
        })
    }
    pub fn mentions(&self, word: &str) -> bool {
        let w = word.to_lowercase();
        self.name.contains(&w)
            || self.about.to_lowercase().contains(&w)
            || self.keys.iter().any(|k| k.contains(&w))
            || self.calls.iter().any(|c| c.to_lowercase().contains(&w))
    }
    pub fn text(&self) -> String {
        let n = &self.name;
        let mut t = format!("# {n}\n{}\n", self.about);
        if !self.scene.is_empty() {
            t += &format!("## games/labor/scenes/{n}.toml, what is special in it\n{}\n", self.scene.trim_end());
        }
        if !self.materials.is_empty() {
            t += &format!("## games/labor/materials/{n}.toml\n{}\n", self.materials.trim_end());
        }
        if !self.calls.is_empty() {
            t += &format!("## games/labor/scripts/{n}.luau\n{}\nCalls: {}\n", self.script, self.calls.join(", "));
        }
        t
    }
}
/// Kommentar am Anfang einer Datei als ein Absatz
fn header(t: &str, mark: char) -> String {
    let lines = t.lines().take_while(|l| l.starts_with(mark)).map(|l| l.trim_start_matches(mark).trim());
    lines.collect::<Vec<_>>().join(" ")
}
/// Abschnitte einer TOML-Datei: Name und Zeilen. Kommentare davor gehören zum nächsten.
fn blocks(t: &str) -> Vec<(String, Vec<&str>)> {
    let mut out: Vec<(String, Vec<&str>)> = vec![];
    for l in t.lines() {
        if l.starts_with('[') {
            let name = l.split('#').next().unwrap_or(l).trim().trim_matches(['[', ']']).to_string();
            out.push((name, vec![l]));
        } else if let Some(b) = out.last_mut() {
            b.1.push(l);
        }
    }
    out
}
fn key(l: &str) -> Option<&str> {
    let (k, _) = l.split_once('=')?;
    let k = k.trim();
    (!k.is_empty() && k.chars().all(|c| c.is_alphanumeric() || c == '_')).then_some(k)
}
/// `abschnitt.schlüssel` und `abschnitt`. In Materialien zählt nur der Schlüssel, ihre Namen sind frei.
fn keys(t: &str) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    for (name, lines) in blocks(t) {
        out.extend(lines.iter().filter_map(|l| key(l)).map(|k| format!("{name}.{k}")));
        out.extend(lines.iter().filter_map(|l| key(l)).map(|k| format!("*.{k}")));
        out.insert(name);
    }
    out
}
/// Abschnitte mit mindestens einem Schlüssel, den es in `known` nicht gibt. Aus `[env]` nur diese Zeilen.
/// `free`: Die Namen der Abschnitte sind frei gewählt und zählen nicht
fn special(t: &str, known: &BTreeSet<String>, free: bool) -> String {
    let mut out = String::new();
    let mut seen = std::collections::BTreeMap::<String, usize>::new();
    for (name, lines) in blocks(t) {
        let at = if free { "*" } else { name.as_str() };
        let new = |l: &&&str| key(l).is_some_and(|k| !known.contains(&format!("{at}.{k}")));
        let some = lines.iter().any(|l| new(&l));
        if !some && (known.contains(&name) || free) {
            continue;
        }
        let n = seen.entry(name.clone()).or_default();
        *n += 1;
        if *n > SAME {
            continue;
        }
        let own: Vec<&&str> = if name == "env" { lines.iter().skip(1).filter(new).collect() } else { vec![] };
        let body = if name == "env" { own.into_iter().copied().collect() } else { lines[1..].to_vec() };
        out += lines[0];
        out.push('\n');
        // Leerzeilen und Überschriften des nächsten Abschnitts am Ende weglassen
        let last = body.iter().rposition(|l| key(l).is_some() || l.contains(['{', '}'])).map_or(0, |k| k + 1);
        body[..last].iter().for_each(|l| out += &format!("{l}\n"));
    }
    for (name, n) in seen.into_iter().filter(|s| s.1 > SAME) {
        out += &format!("# … {} more [{name}]\n", n - SAME);
    }
    out
}
/// Aufrufe wie `fx:burst` oder `camera.follow`, ohne eigene Funktionen
fn calls(t: &str) -> Vec<String> {
    let mut out = BTreeSet::new();
    for l in t.lines() {
        let l = l.split("--").next().unwrap_or("");
        for (i, _) in l.match_indices('(') {
            let word: String = l[..i].chars().rev().take_while(|c| c.is_alphanumeric() || "_:.".contains(*c)).collect();
            let word: String = word.chars().rev().collect();
            let word = word.trim_matches(['.', ':']);
            if word.contains([':', '.'])
                && !["math.", "table.", "string.", "vector."].iter().any(|m| word.starts_with(m))
            {
                out.insert(word.to_string());
            }
        }
    }
    out.into_iter().collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    const BASE: &str = "[env]\nfog = 1\n[[entity]]\nname = \"a\"\npos = [1, 2, 3]\n";
    #[test]
    fn only_what_the_base_lacks_remains() {
        let new = "# Shows mist.\n# Two of them.\n[env]\nfog = 2\nhaze = 3\n[[entity]]\nname = \"b\"\n\n# next\n[[mist]]\nsize = 4\n\
                   [[mist]]\nsize = 5\n[[mist]]\nsize = 6\n";
        let s = special(new, &keys(BASE), false);
        assert_eq!(s, "[env]\nhaze = 3\n[[mist]]\nsize = 4\n[[mist]]\nsize = 5\n# … 1 more [mist]\n");
        assert_eq!(header(new, '#'), "Shows mist. Two of them.");
    }
    #[test]
    fn calls_are_found() {
        let t = "local x = fx:burst({}) -- fx:no(1)\nmath.sin(2) cam:shake(0.5) foo(3)";
        assert_eq!(calls(t), ["cam:shake", "fx:burst"]);
    }
}
