//! Mehrere Fassungen aus einer Datei: `#pragma variant mossy MOSS STEPS=4`. Jede steht als eigener Shader im Regal, unter
//! `bricks:mossy`, und wird wie alle anderen beim Start übersetzt. Im Spiel wechselt dann nur noch eine Nummer.
use anyhow::{Result, bail, ensure};
use std::collections::BTreeSet;

const LINE: &str = "#pragma variant";
/// Jede steht in jedem Schritt der Engine, der Materialien rechnet. Mehr machten das Übersetzen lang
const MOST: usize = 16;

/// Eine Fassung: ihr Name, `None` für die Datei selbst, und ihre Schalter mit Wert
#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct Variant {
    pub name: Option<String>,
    pub switches: Vec<(String, String)>,
}

/// Ist das die Zeile, die eine Fassung nennt? Der Übersetzer soll sie nicht sehen
pub(super) fn is_line(l: &str) -> bool {
    starts(l, LINE)
}
fn starts(l: &str, with: &str) -> bool {
    l.trim_start().strip_prefix(with).is_some_and(|r| r.is_empty() || r.starts_with(char::is_whitespace))
}
/// `#pragma rays plain`: In Spiegelbildern und im zurückgeworfenen Licht genügt das Material ohne den Shader. Sagen das
/// alle, steht in keinem Schritt mit Strahlen etwas vom Spiel. Dass er dasteht, bremst jeden Strahl
const RAYS: &str = "#pragma rays";
pub(super) fn plain(clean: &str) -> Result<bool> {
    let mut lines = clean.lines().enumerate().filter(|l| starts(l.1, RAYS));
    let Some((n, l)) = lines.next() else { return Ok(false) };
    ensure!(l.trim()[RAYS.len()..].trim() == "plain", "line {}: write `{RAYS} plain`, or remove the line", n + 1);
    Ok(true)
}
/// Zeilen, die nur die Engine angehen
pub(super) fn is_ours(l: &str) -> bool {
    is_line(l) || starts(l, RAYS)
}
fn is_word(w: &str) -> bool {
    w.starts_with(|c: char| c.is_ascii_alphabetic() || c == '_')
        && w.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
}
/// Alle Fassungen einer Datei, die erste ist sie selbst. `clean`: ihr Text ohne Kommentare
pub(super) fn all(clean: &str) -> Result<Vec<Variant>> {
    let mut out = vec![Variant::default()];
    for (n, l) in clean.lines().enumerate().filter(|l| is_line(l.1)) {
        let n = n + 1;
        let mut words = l.trim_start()[LINE.len()..].split_whitespace();
        let name = words.next().unwrap_or_default();
        ensure!(is_word(name), "line {n}: a variant needs a name and a word, like `{LINE} mossy MOSS`");
        ensure!(
            out.iter().all(|v| v.name.as_deref() != Some(name)),
            "line {n}: there are two variants called '{name}'"
        );
        let mut switches: Vec<(String, String)> = vec![];
        for w in words {
            let (key, v) = w.split_once('=').unwrap_or((w, "1"));
            let plain = !v.is_empty() && v.chars().all(|c| c.is_ascii_alphanumeric() || "._-".contains(c));
            ensure!(
                is_word(key) && plain,
                "line {n}: '{w}' has to be a word like MOSS, or one with a number like STEPS=4"
            );
            ensure!(switches.iter().all(|s| s.0 != key), "line {n}: '{key}' is there twice");
            switches.push((key.into(), v.into()));
        }
        ensure!(
            !switches.is_empty(),
            "line {n}: '{name}' switches nothing on, write `{LINE} {name} WORD` and use `#if WORD`"
        );
        out.push(Variant { name: Some(name.into()), switches });
        ensure!(
            out.len() <= MOST + 1,
            "line {n}: a file can have at most {MOST} variants. Use a `bool` value for the rest"
        );
    }
    Ok(out)
}
/// Alle Schalter, die irgendeine Fassung setzt
pub(super) fn words(all: &[Variant]) -> BTreeSet<&str> {
    all.iter().flat_map(|v| &v.switches).map(|s| s.0.as_str()).collect()
}

/// Was eine Bedingung sagt, die nur einen dieser Schalter nennt. `None`: Das entscheidet der Übersetzer
fn says(line: &str, v: &Variant, words: &BTreeSet<&str>) -> Option<bool> {
    let t: String = line.trim_start().strip_prefix('#')?.trim_start().into();
    let (kind, _) = t.split_once(|c: char| c.is_whitespace() || c == '(' || c == '!')?;
    let rest = &t[kind.len()..];
    let known = |w: &str| words.contains(w).then(|| v.switches.iter().find(|s| s.0 == w).map(|s| s.1.as_str()));
    let mut w: String = rest.split_whitespace().collect();
    match kind {
        "ifdef" => known(&w).map(|k| k.is_some()),
        "ifndef" => known(&w).map(|k| k.is_none()),
        "if" => {
            let not = w.starts_with('!');
            w.drain(..not as usize);
            let is = match w.strip_prefix("defined").map(|d| d.trim_matches(['(', ')'])) {
                Some(d) => known(d)?.is_some(),
                None => known(w.trim_matches(['(', ')']))?.is_some_and(|v| v != "0"),
            };
            Some(is != not)
        }
        _ => None,
    }
}
/// Der Text dieser Fassung. Was sie weglässt, wird zu leeren Zeilen, damit Meldungen die richtige nennen. So darf auch
/// eine ganze Funktion nur in einer Fassung stehen: Die anderen kosten dann nichts von dem, was sie nach sich zieht
pub(super) fn settle(text: &str, clean: &str, v: &Variant, words: &BTreeSet<&str>) -> Result<String> {
    if words.is_empty() {
        return Ok(text.into());
    }
    // Je offener Bedingung: gilt ihr jetziger Teil, `None` = der Übersetzer entscheidet
    let mut open: Vec<Option<bool>> = vec![];
    let mut out = String::with_capacity(text.len());
    for (n, (l, c)) in text.lines().zip(clean.lines()).enumerate() {
        let word = c.trim_start().strip_prefix('#').map_or("", |r| r.trim_start());
        let first = word.split(|c: char| !c.is_ascii_alphanumeric()).next().unwrap_or_default();
        let ours = match first {
            "if" | "ifdef" | "ifndef" => {
                open.push(says(c, v, words));
                open.last() != Some(&None)
            }
            "else" => match open.last_mut() {
                Some(Some(on)) => {
                    *on = !*on;
                    true
                }
                _ => false,
            },
            "elif" if matches!(open.last(), Some(Some(_))) => {
                bail!("line {}: `#elif` does not go together with a variant, write `#else` and `#if`", n + 1)
            }
            "endif" => matches!(open.pop(), Some(Some(_))),
            _ => is_line(c),
        };
        if !ours && open.iter().all(|o| *o != Some(false)) {
            out += l;
        }
        out += "\n";
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn of(text: &str, k: usize) -> String {
        let all = all(text).unwrap();
        settle(text, text, &all[k], &words(&all)).unwrap()
    }
    #[test]
    fn a_variant_keeps_its_part_and_every_line_its_place() {
        let t = "#pragma variant wet WET\n#pragma variant deep WET DEEP=3\n#ifdef WET\na\n#if DEEP\nb\n#else\nc\n#endif\n\
                 #else\nd\n#endif\n#if OTHER > 1\ne\n#endif\n#if !defined(DEEP)\nf\n#endif\n";
        let got = [0, 1, 2].map(|k| of(t, k));
        assert!(got.iter().all(|g| g.lines().count() == t.lines().count()));
        let words = got.map(|g| g.lines().filter(|l| !l.is_empty()).collect::<Vec<_>>().join(" "));
        assert_eq!(words[0], "d #if OTHER > 1 e #endif f");
        assert_eq!(words[1], "a c #if OTHER > 1 e #endif f");
        assert_eq!(words[2], "a b #if OTHER > 1 e #endif");
    }
    #[test]
    fn rays_can_do_without() {
        assert!(plain("a\n#pragma rays plain\n").unwrap() && !plain("#pragma once\n").unwrap());
        assert!(plain("\n#pragma rays flat").unwrap_err().to_string().contains("line 2"));
        assert!(is_ours("#pragma rays plain") && is_ours("#pragma variant a A") && !is_ours("#pragma once"));
    }
    #[test]
    fn a_wrong_line_is_named() {
        let bad = |t: &str| all(t).unwrap_err().to_string();
        assert!(bad("\n#pragma variant").contains("line 2"));
        assert!(bad("#pragma variant wet").contains("switches nothing on"));
        assert!(bad("#pragma variant wet WET\n#pragma variant wet MOSS").contains("two variants"));
        assert!(bad("#pragma variant wet WET=(1)").contains("STEPS=4"));
        assert_eq!(all("#pragma once\nfloat a;\n").unwrap().len(), 1);
    }
}
