//! Übersetzungen prüfen: Lücken, veraltete, Platzhalter, Auszeichnungen, Mehrzahlformen, Länge, fehlende Buchstaben.
use super::{Source, file, table};
use anyhow::{Context, Result};
use serde::Deserialize;
use skald_core::{
    assets::Assets,
    files,
    text::{Flow, markup},
    texts::{
        message::{self, Part},
        plural,
    },
};
use std::{collections::BTreeMap, fmt};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Kind {
    Missing,
    Changed,
    Unused,
    /// Käme falsch oder gar nicht auf den Schirm
    Broken,
    Long,
}
#[derive(Debug)]
pub struct Issue {
    pub kind: Kind,
    pub key: String,
    pub what: String,
}
impl Issue {
    pub fn is_error(&self) -> bool {
        matches!(self.kind, Kind::Broken | Kind::Long)
    }
}
impl fmt::Display for Issue {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}: {}", self.key, self.what)
    }
}
/// `texts/limits.toml`: `"menu.*" = { width = 300, style = "button", lines = 1 }`
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Limit {
    /// Breite bei 1080 Zeilen
    width: f32,
    #[serde(default)]
    style: String,
    #[serde(default = "one")]
    lines: usize,
}
fn one() -> usize {
    1
}
fn limits(a: &Assets) -> Result<BTreeMap<String, Limit>> {
    let f = "texts/limits.toml";
    if files::exists(a.game.join(f)) { a.toml(f) } else { Ok(BTreeMap::new()) }
}
/// Die genaueste Angabe gewinnt
fn limit<'a>(l: &'a BTreeMap<String, Limit>, key: &str) -> Option<&'a Limit> {
    let fits = |p: &str| p.strip_suffix('*').map_or(p == key, |p| key.starts_with(p));
    l.iter().filter(|(p, _)| fits(p)).max_by_key(|(p, _)| p.len()).map(|l| l.1)
}
fn tags(t: &str) -> Vec<String> {
    let mut out: Vec<String> = markup::parse(t)
        .into_iter()
        .flat_map(|p| match p {
            markup::Piece::Text { styles, .. } => styles,
            markup::Piece::Icon { name, .. } => vec![format!("icon:{name}")],
            markup::Piece::Key { action, .. } => vec![format!("key:{action}")],
        })
        .collect();
    out.sort();
    out.dedup();
    out
}
/// Der Text mit dem längsten Fall jeder Auswahl und Beispielen für Platzhalter
fn longest(parts: &[Part]) -> String {
    let one = |p: &Part| match p {
        Part::Text(t) => t.clone(),
        Part::Arg(_) => "Mmmmmm".into(),
        Part::Number(_) | Part::Count => "888".into(),
        Part::Choose { cases, .. } => {
            cases.iter().map(|c| longest(&c.1)).max_by_key(|t| t.chars().count()).unwrap_or_default()
        }
    };
    parts.iter().map(one).collect()
}
fn compare(lang: &str, source: &str, t: &str) -> Vec<String> {
    let (Ok(a), Ok(b)) = (message::parse(source), message::parse(t)) else { return vec!["is not readable".into()] };
    let mut out = vec![];
    let (have, want) = (message::names(&b), message::names(&a));
    let list = |v: Vec<&String>| v.iter().map(|n| format!("{{{n}}}")).collect::<Vec<_>>().join(", ");
    let lost: Vec<_> = want.iter().filter(|n| !have.contains(n)).collect();
    let new: Vec<_> = have.iter().filter(|n| !want.contains(n)).collect();
    if !lost.is_empty() {
        out.push(format!("lacks {}", list(lost)));
    }
    if !new.is_empty() {
        out.push(format!("uses {}, which the game does not fill in", list(new)));
    }
    let (ta, tb) = (tags(source), tags(t));
    if ta != tb {
        out.push(format!("has the markup <{}>, the source <{}>", tb.join("> <"), ta.join("> <")));
    }
    for forms in message::plurals(&b) {
        let need = plural::needed(lang);
        let gone: Vec<_> = need.into_iter().filter(|f| !forms.iter().any(|h| h == f)).collect();
        if !gone.is_empty() {
            out.push(format!("lacks the plural form{} {}", if gone.len() > 1 { "s" } else { "" }, gone.join(", ")));
        }
    }
    out
}

pub fn issues(a: &Assets, all: &[Source], lang: &str) -> Result<Vec<Issue>> {
    let entries = file::merge(all, file::read(&a.texts.file(lang), &table(a, lang)?)?);
    let limits = limits(a)?;
    a.kit.set_language(lang);
    let mut out = vec![];
    for e in &entries {
        let mut put = |kind, what: String| out.push(Issue { kind, key: e.key.clone(), what });
        if !e.used {
            put(Kind::Unused, "is no longer used".into());
            continue;
        }
        if e.text.is_empty() {
            put(Kind::Missing, format!("is missing: {}", file::quote(&e.now)));
            continue;
        }
        if e.is_old() {
            put(Kind::Changed, format!("the source changed to {}", file::quote(&e.now)));
        }
        compare(lang, &e.now, &e.text).into_iter().for_each(|w| put(Kind::Broken, w));
        let full = longest(&message::parse(&e.text)?);
        let none = a.kit.missing(&markup::plain(&full));
        if !none.is_empty() {
            put(Kind::Broken, format!("no font has the letters {}", none.iter().collect::<String>()));
        }
        let (n, m) = (markup::plain(&full).chars().count(), markup::plain(&e.now).chars().count());
        if let Some(l) = limit(&limits, &e.key) {
            let s = a.kit.style(&l.style).context("texts/limits.toml")?;
            let max = if l.lines > 1 { l.width } else { f32::INFINITY };
            let set = a.kit.layout(&full, &s, Flow { max, ..Default::default() });
            if set.lines.len() > l.lines {
                put(Kind::Long, format!("needs {} lines, {} fit", set.lines.len(), l.lines));
            } else if set.w > l.width + 0.5 {
                put(Kind::Long, format!("is {:.0} wide, {:.0} fit", set.w, l.width));
            }
        } else if m > 10 && n > m * 2 {
            put(Kind::Changed, format!("is {n} characters long, the source {m}: does it fit?"));
        }
    }
    a.kit.set_language(&a.texts.source);
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn mistakes_a_player_would_see() {
        let c = |a: &str, b: &str| compare("ru", a, b).join("; ");
        assert_eq!(c("Take {n} <gold>coins</gold>", "Возьми {n} <gold>монет</gold>"), "");
        assert_eq!(c("Hi {name}", "Привет {nane}"), "lacks {name}; uses {nane}, which the game does not fill in");
        assert!(c("Press <key:use>", "Нажми").contains("markup"));
        let few = c("{n, plural, one {# wolf} other {# wolves}}", "{n, plural, one {# волк} other {# волка}}");
        assert_eq!(few, "lacks the plural forms few, many");
        let l: BTreeMap<String, Limit> = toml::from_str("'menu.*' = {width = 3}\n'menu.a' = {width = 5}").unwrap();
        assert_eq!(limit(&l, "menu.a").unwrap().width, 5.0);
        assert!(limit(&l, "talk").is_none());
    }
}
