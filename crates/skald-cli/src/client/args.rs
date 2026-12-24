//! Wörter der Kommandozeile zu den Angaben eines Befehls machen.
use crate::commands::{Arg, Command, Kind};
use anyhow::{Context, Result, bail};
use serde_json::{Map, Value, json};

/// `--name wert`, `--name=wert`, `name=wert` oder Pflichtangaben der Reihe nach.
pub fn args(c: &Command, words: &[String]) -> Result<Map<String, Value>> {
    let mut m = Map::new();
    let have = || c.args().map(|a| format!("--{}", a.name)).collect::<Vec<_>>().join(", ");
    let mut words = words.iter().peekable();
    let mut place = 0;
    while let Some(w) = words.next() {
        let (a, v) = match named(c, w) {
            Some((k, v)) => {
                let a = c
                    .args()
                    .find(|a| a.name == k)
                    .with_context(|| format!("{}: unknown option --{k}. Allowed: {}", c.name, have()))?;
                let v = match v {
                    Some(v) => v,
                    // Ja/Nein ohne Wert heißt ja
                    None if a.kind == Kind::Bool && words.peek().is_none_or(|w| truth(w).is_none()) => "true",
                    None => words.next().with_context(|| format!("{}: --{k} needs a value", c.name))?,
                };
                (a, v)
            }
            None => {
                let a = c
                    .args()
                    .nth(place)
                    .with_context(|| format!("{}: unexpected argument '{w}'. Allowed: {}", c.name, have()))?;
                place += 1;
                (a, w.as_str())
            }
        };
        m.insert(a.name.into(), value(a, v)?);
    }
    Ok(m)
}
/// Name und, falls er im selben Wort steht, Wert. `None`: das Wort ist selbst ein Wert.
fn named<'a>(c: &Command, w: &'a str) -> Option<(&'a str, Option<&'a str>)> {
    match w.strip_prefix("--") {
        Some(k) => Some(k.split_once('=').map_or((k, None), |(k, v)| (k, Some(v)))),
        None => w.split_once('=').map(|(k, v)| (k, Some(v))).filter(|(k, _)| c.args().any(|a| a.name == *k)),
    }
}
fn truth(v: &str) -> Option<bool> {
    match v {
        "true" | "yes" | "1" => Some(true),
        "false" | "no" | "0" => Some(false),
        _ => None,
    }
}
fn value(a: &Arg, v: &str) -> Result<Value> {
    Ok(match a.kind {
        Kind::Num => json!(v.parse::<f64>().with_context(|| format!("{}: '{v}' is not a number", a.name))?),
        Kind::Bool => match truth(v) {
            Some(b) => json!(b),
            None => bail!("{}: expected true or false", a.name),
        },
        // Dateien gelten ab dem Ordner, in dem der Befehl aufgerufen wurde
        Kind::Text if matches!(a.name, "out" | "file") => json!(std::path::absolute(v)?),
        _ => json!(v),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::commands::{Args, find};
    #[test]
    fn arguments() {
        let w = |s: &str| s.split(' ').map(String::from).collect::<Vec<_>>();
        let c = find("look").unwrap();
        let m = args(c, &w("--at boss --side front --fov 40 --ui false")).unwrap();
        assert_eq!((m["at"].as_str(), m["fov"].as_f64(), m["ui"].as_bool()), (Some("boss"), Some(40.0), Some(false)));
        let m = args(find("variants").unwrap(), &w("env.fog 0.1,0.2 cols=2")).unwrap();
        assert_eq!(
            (m["key"].as_str(), m["values"].as_str(), m["cols"].as_f64()),
            (Some("env.fog"), Some("0.1,0.2"), Some(2.0))
        );
        // Zahlen kommen als Kommazahlen an, auch ganze
        let m = args(find("perf").unwrap(), &w("hitches 3")).unwrap();
        assert_eq!((Args(&m).text("what"), Args(&m).num("nr")), (Some("hitches"), Some(3.0)));
        assert!(args(c, &w("--nosuchoption 1")).is_err());
    }
}
