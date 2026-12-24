//! Gespräche, Aufgaben, Gegenstände, Wissen: Namen in Bedingungen und Anweisungen, Verweise, Übersetzungen.
//! Was falsch geschrieben ist, fällt hier auf und nicht erst, wenn jemand diese eine Antwort wählt.
use super::{Errors, sounds::Sounds};
use crate::{engine::idle, tools::text};
use anyhow::Result;
use skald_core::{
    assets::Assets,
    files,
    scene::CutDesc,
    script::Game,
    story::{Story, talk::Op},
};
use std::{collections::BTreeSet, path::PathBuf};

const WORDS: &str = " and break continue do else elseif end false for function if in local nil not or repeat return \
                     then true until while ";

/// Ein Name im Code samt allem, was mit Punkten daran hängt: `mara.trust`
fn names(code: &str) -> Vec<String> {
    let c: Vec<char> = code.chars().collect();
    let (mut out, mut own) = (vec![], BTreeSet::new());
    let (mut i, mut deep, mut local) = (0, 0, false);
    let word = |c: char| c.is_alphanumeric() || c == '_';
    while i < c.len() {
        match c[i] {
            q @ ('"' | '\'' | '`') => {
                i += 1;
                while i < c.len() && c[i] != q {
                    i += if c[i] == '\\' { 2 } else { 1 };
                }
                i += 1;
            }
            '-' if c.get(i + 1) == Some(&'-') => break,
            '{' => (deep, i) = (deep + 1, i + 1),
            '}' => (deep, i) = (deep - 1, i + 1),
            '.' | ':' => {
                // Was hinter einem Aufruf hängt, gehört zu seinem Ergebnis
                i += 1;
                while i < c.len() && word(c[i]) {
                    i += 1;
                }
            }
            d if d.is_ascii_digit() => {
                while i < c.len() && (word(c[i]) || c[i] == '.') {
                    i += 1;
                }
            }
            w if word(w) => {
                let from = i;
                while i < c.len() && (word(c[i]) || c[i] == '.' && c.get(i + 1).is_some_and(|c| word(*c))) {
                    i += 1;
                }
                let n: String = c[from..i].iter().collect();
                let next: String = c[i..].iter().filter(|c| !c.is_whitespace()).take(2).collect();
                let field = deep > 0 && next.starts_with('=') && next != "==";
                if WORDS.contains(&format!(" {n} ")) {
                    local = n == "local" || n == "for" || local && n == "function";
                } else if local {
                    own.insert(n);
                    local = next.starts_with(',');
                } else if !field {
                    out.push(n);
                }
            }
            _ => i += 1,
        }
    }
    out.retain(|n| !own.contains(n.split('.').next().unwrap_or(n)));
    out
}
/// Namen aus `logic.add("name", …)` und `stage.add("name", …)`
fn added(lua: &[PathBuf]) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    for f in lua {
        let src = files::read_to_string(f).unwrap_or_default();
        for part in src.split(".add(").skip(1) {
            let p = part.trim_start();
            if let Some(q) = p.chars().next().filter(|c| "\"'".contains(*c)) {
                out.extend(p[1..].split(q).next().map(String::from));
            }
        }
    }
    out
}
/// Fragt ein laufendes Spiel, was es ohne eigene Skripte gibt
struct Known {
    game: Game,
    added: BTreeSet<String>,
}
impl Known {
    fn has(&self, what: &str, n: &str) -> bool {
        let ask = format!("return require('skald/{what}').knows('{n}')");
        self.added.contains(n) || self.game.script.eval(&ask).is_ok_and(|r| r == "true")
    }
    fn code(&self, s: &Story, code: &str, at: &str, err: &mut Errors) {
        if let Err(e) = self.game.script.eval(&format!("_compile({code:?}, {at:?}, {{}})")) {
            err.insert(format!("{e:#}").lines().next().unwrap_or_default().to_string());
            return;
        }
        for n in names(code) {
            let root = n.split('.').next().unwrap_or(&n);
            let fact = s.facts.0.contains_key(&n) || s.facts.is_group(&n);
            if fact || !s.facts.is_group(root) && self.has("logic", root) {
                continue;
            }
            err.insert(format!("{at}: {}", s.facts.unknown(&n)));
        }
        // Verweise mit festem Namen
        for (call, have) in [
            ("quest(", s.quests.keys().collect::<Vec<_>>()),
            ("begin(", s.quests.keys().collect()),
            ("has(", s.items.keys().collect()),
            ("give(", s.items.keys().collect()),
            ("take(", s.items.keys().collect()),
            ("knows(", s.codex.keys().collect()),
            ("learn(", s.codex.keys().collect()),
            ("feat(", s.kits.feats.keys().collect()),
            ("hint(", s.kits.hints.keys().collect()),
            ("recipe(", s.kits.recipes.keys().collect()),
        ] {
            for part in code.split(call).skip(1) {
                let p = part.trim_start();
                let Some(q) = p.chars().next().filter(|c| "\"'".contains(*c)) else { continue };
                let id = p[1..].split(q).next().unwrap_or_default();
                if !have.iter().any(|h| *h == id) {
                    err.insert(format!("{at}: {call}\"{id}\"): there is no '{id}'"));
                }
            }
        }
    }
}

pub fn story(a: &Assets, lua: &[PathBuf], sounds: &Sounds, err: &mut Errors) -> Result<()> {
    let s = Story::load(a)?;
    let mut game = Game::new(a, &a.info.start, Default::default())?;
    game.tick(a, idle(), [1920, 1080])?;
    let k = Known { game, added: added(lua) };
    for t in s.talks.values() {
        for (_, code, line) in t.code() {
            k.code(&s, code, &format!("dialogue/{}.talk, line {line}", t.name), err);
        }
        for o in &t.ops {
            match o {
                Op::Stage { name, at, args } => {
                    let at = format!("dialogue/{}.talk, line {at}", t.name);
                    if name != "cam" && !k.has("dialogue/stage", name) {
                        err.insert(format!("{at}: unknown command '@{name}'"));
                    }
                    if let ("sound", Some(n)) = (&name[..], args.first()) {
                        sounds.check(n, &at, err);
                    }
                }
                Op::Line(l) => {
                    if let Some(n) = l.tags.get("sound") {
                        sounds.check(n, &format!("dialogue/{}.talk, line {}", t.name, l.at), err);
                    }
                }
                _ => {}
            }
        }
    }
    for (n, q) in &s.quests {
        q.code().iter().for_each(|(_, c)| k.code(&s, c, &format!("quests/{n}.toml"), err));
    }
    for (n, i) in &s.items {
        i.on_use.iter().for_each(|c| k.code(&s, c, &format!("items.toml, '{n}'"), err));
    }
    for (n, c) in &s.codex {
        c.unlock.iter().for_each(|c| k.code(&s, c, &format!("codex/{n}.toml"), err));
    }
    for (at, c) in s.kits.code() {
        k.code(&s, c, &at, err);
    }
    for n in a.list("cutscenes", "toml") {
        let Ok(d) = a.toml::<CutDesc>(&format!("cutscenes/{n}.toml")) else { continue };
        d.shot.iter().filter_map(|s| s.when.as_ref()).for_each(|c| k.code(&s, c, &format!("cutscenes/{n}.toml"), err));
    }
    translations(a, err)
}
/// Nur was falsch auf dem Schirm stünde. Lücken und zu Langes zeigt `skald text check`
fn translations(a: &Assets, err: &mut Errors) -> Result<()> {
    let others: Vec<_> = a.texts.languages.iter().filter(|l| **l != a.texts.source).collect();
    if others.is_empty() {
        return Ok(());
    }
    let all = text::sources(a)?;
    for l in others {
        for i in text::issues(a, &all, l)?.iter().filter(|i| i.kind == text::Kind::Broken) {
            err.insert(format!("texts/{l}.toml: {i}"));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn finds_the_names_in_code() {
        assert_eq!(names("mara.trust > 2 and not has('wood', 3) -- x"), ["mara.trust", "has"]);
        assert_eq!(names("gate = true; emit('a', { b = c, d == e })"), ["gate", "emit", "c", "d", "e"]);
        assert_eq!(names("local x = wood + 1.5; world:find('a').pos.y = x"), ["wood", "world"]);
        assert_eq!(names("math.max(a, b)"), ["math.max", "a", "b"]);
    }
}
