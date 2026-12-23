//! Eine Zeile zerlegen: Einrückung, Kommentar, Kennzeichen am Ende, Sprecher, Stimmung.
use anyhow::{Result, bail, ensure};
use std::collections::BTreeMap;

pub type Tags = BTreeMap<String, String>;

pub struct Raw<'a> {
    pub at: usize,
    pub indent: usize,
    pub text: &'a str,
}
/// Zeilen ohne Leeres und Kommentare
pub fn split(t: &str) -> Result<Vec<Raw<'_>>> {
    let mut out = vec![];
    for (i, l) in t.lines().enumerate() {
        let body = l.trim_start_matches([' ', '\t']);
        let lead = &l[..l.len() - body.len()];
        ensure!(!lead.contains('\t'), "line {}: indent with spaces, not with tabs", i + 1);
        let body = comment(body).trim_end();
        if !body.is_empty() {
            out.push(Raw { at: i + 1, indent: lead.len(), text: body });
        }
    }
    Ok(out)
}
/// `//` beginnt einen Kommentar, außer in Adressen wie `https://`
fn comment(l: &str) -> &str {
    let mut from = 0;
    while let Some(k) = l[from..].find("//").map(|k| k + from) {
        if k == 0 || l[..k].ends_with(char::is_whitespace) {
            return &l[..k];
        }
        from = k + 2;
    }
    l
}
/// Kennzeichen vom Ende abtrennen: `Text #cam:close #cut`
pub fn tags(l: &str) -> Result<(&str, Tags)> {
    let (mut rest, mut out) = (l.trim_end(), Tags::new());
    while let Some(k) = rest.rfind('#') {
        let tag = &rest[k + 1..];
        let first = tag.chars().next().is_some_and(char::is_alphabetic);
        let plain = tag.split_once(':').map_or(tag, |t| t.0);
        if !first || tag.contains(char::is_whitespace) || !plain.chars().all(|c| c.is_alphanumeric() || c == '_') {
            break;
        }
        if k > 0 && !rest[..k].ends_with(char::is_whitespace) {
            break;
        }
        let (name, value) = tag.split_once(':').unwrap_or((tag, ""));
        ensure!(KNOWN.contains(&name), "unknown tag '#{name}'. Available: #{}", KNOWN.join(", #"));
        out.insert(name.into(), value.into());
        rest = rest[..k].trim_end();
    }
    Ok((rest, out))
}
/// Kennzeichen, die `skald/dialogue` versteht
const KNOWN: [&str; 11] = ["id", "voice", "cam", "anim", "look", "cut", "time", "note", "sound", "event", "hold"];

/// `Mara (müde, nah): Text` → Kennung, Stimmungen, Text. `None`, wenn die Zeile keinen Sprecher hat
pub fn speaker<'a>(l: &'a str, cast: &[String]) -> Result<Option<(String, Vec<String>, &'a str)>> {
    let Some((head, text)) = l.split_once(':') else { return Ok(None) };
    let (name, moods) = match head.split_once('(') {
        Some((n, m)) => match m.trim_end().strip_suffix(')') {
            Some(m) => (n.trim(), m.split(',').map(|s| s.trim().to_lowercase()).collect()),
            None => return Ok(None),
        },
        None => (head.trim(), vec![]),
    };
    let is_name = |n: &str| n.chars().all(|c| c.is_alphanumeric() || "_' -".contains(c)) && n.split(' ').count() < 4;
    if name.is_empty() || !is_name(name) || !text.is_empty() && !text.starts_with(' ') {
        return Ok(None);
    }
    let id = name.to_lowercase().replace([' ', '-', '\''], "_");
    let Some(id) = cast.iter().find(|c| c.to_lowercase() == id) else {
        // Ein Erzähler darf Doppelpunkte benutzen, nur nicht gleich nach einem einzelnen Wort
        if name.contains(' ') && moods.is_empty() {
            return Ok(None);
        }
        bail!("'{name}' is not in dialogue/cast.toml. Available: {}. Narration starts with ':'", cast.join(", "));
    };
    Ok(Some((id.clone(), moods, text.trim())))
}
/// `{bedingung} Rest`
pub fn condition(l: &str) -> Result<(Option<String>, &str)> {
    let Some(r) = l.strip_prefix('{') else { return Ok((None, l)) };
    let mut deep = 1;
    for (i, c) in r.char_indices() {
        deep += match c {
            '{' => 1,
            '}' => -1,
            _ => 0,
        };
        if deep == 0 {
            return Ok((Some(r[..i].trim().into()), r[i + 1..].trim_start()));
        }
    }
    bail!("the condition has no closing '}}'")
}
