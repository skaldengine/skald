use crate::{
    acts::goes::{self, Said},
    commands::{Arg, Command, Kind},
};
use anyhow::{Context, Result, bail};
use serde_json::{Map, Value, json};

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
pub fn said(c: &Command, given: &Map<String, Value>) -> Said {
    let mut words = vec![c.name.to_string()];
    let mut plain = true;
    for a in c.args() {
        let Some(value) = given.get(a.name) else {
            plain = false;
            continue;
        };
        let text = spoken(value, if a.kind == Kind::Vec3 { ";" } else { "," });
        plain &= a.need && !text.starts_with('-') && !text.contains('=');
        words.push(if plain { text } else { format!("--{}={text}", a.name) });
    }
    let part = ["what", "do"].iter().find_map(|key| given.get(*key)?.as_str());
    let whole = part.map(|part| format!("{} {part}", c.name)).filter(|name| goes::is_listed(name));
    Said::new(whole.unwrap_or(c.name.into()), words)
}
fn spoken(value: &Value, between: &str) -> String {
    match value {
        Value::String(text) => text.clone(),
        Value::Array(all) => all.iter().map(|v| spoken(v, between)).collect::<Vec<_>>().join(between),
        other => other.to_string(),
    }
}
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
        Kind::Text if matches!(a.name, "out" | "file" | "before") => json!(std::path::absolute(v)?),
        _ => json!(v),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::commands::{Args, find};
    #[test]
    fn what_was_given_can_be_said_again() {
        for (name, given, line) in [
            (
                "place",
                json!({"what": "lantern", "beside": "altar:left", "apply": 1}),
                "place lantern --beside=altar:left --apply=1",
            ),
            ("look", json!({"cam": [1, 2, 3.5], "without": ["taa", "fog"]}), "look --without=taa,fog --cam=1;2;3.5"),
            ("sim", json!({"do": "plan", "of": "town.toml"}), "sim plan --of=town.toml"),
        ] {
            let (c, given) = (find(name).unwrap(), given.as_object().unwrap());
            let said = said(c, given);
            assert_eq!(said.words.join(" "), line);
            let again = args(c, &said.words[1..]).unwrap();
            assert_eq!(again.keys().collect::<Vec<_>>(), given.keys().collect::<Vec<_>>());
        }
        let name = |command: &str, given: Value| said(find(command).unwrap(), given.as_object().unwrap()).name;
        assert_eq!(name("sim", json!({"do": "plan"})), "sim plan");
        assert_eq!(name("perf", json!({"what": "budget", "write": true})), "perf budget");
        assert_eq!(name("perf", json!({"what": "stutters"})), "perf");
        assert_eq!(name("place", json!({"what": "sim"})), "place");
    }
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
        let m = args(find("perf").unwrap(), &w("hitches 3")).unwrap();
        assert_eq!((Args(&m).text("what"), Args(&m).num("nr")), (Some("hitches"), Some(3.0)));
        let m = args(find("perf").unwrap(), &w("compare --before a.json")).unwrap();
        assert!(std::path::Path::new(m["before"].as_str().unwrap()).is_absolute());
        assert!(args(c, &w("--nosuchoption 1")).is_err());
    }
}
