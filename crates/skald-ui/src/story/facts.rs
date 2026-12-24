//! Tatsachen: was in der Geschichte gilt. `facts.toml` nennt alle mit ihrem Anfangswert, dadurch fällt jeder
//! Schreibfehler sofort auf. Im Spielstand steht nur, was sich geändert hat, unter `store.facts`.
use anyhow::{Result, bail, ensure};
use serde_json::{Map, Value};
use std::collections::BTreeMap;

#[derive(Clone, Debug, PartialEq)]
pub struct Fact {
    pub value: Value,
    pub min: Option<f64>,
    pub max: Option<f64>,
    pub note: String,
}
#[derive(Default, Debug)]
pub struct Facts(pub BTreeMap<String, Fact>);

impl Facts {
    pub fn new(t: toml::Table) -> Result<Self> {
        let mut out = Self::default();
        out.read("", t)?;
        Ok(out)
    }
    fn read(&mut self, at: &str, t: toml::Table) -> Result<()> {
        for (k, v) in t {
            ensure!(k.chars().all(|c| c.is_alphanumeric() || c == '_'), "'{k}': use only letters, digits and _");
            ensure!(k != "has", "'has' cannot be the name of a fact");
            let key = if at.is_empty() { k } else { format!("{at}.{k}") };
            match v {
                toml::Value::Table(t) if !t.contains_key("value") => self.read(&key, t)?,
                toml::Value::Table(mut t) => {
                    let mut num = |n: &str| t.remove(n).and_then(|v| v.as_float().or(v.as_integer().map(|i| i as f64)));
                    let (min, max) = (num("min"), num("max"));
                    let note = t.remove("note").and_then(|n| n.as_str().map(String::from)).unwrap_or_default();
                    // `clamp` bricht ab, wenn die Grenzen vertauscht sind
                    let fair = min.unwrap_or(f64::MIN) <= max.unwrap_or(f64::MAX);
                    ensure!(fair, "fact '{key}': 'min' has to be a number that is not above 'max'");
                    let value = plain(&key, t.remove("value").unwrap_or(toml::Value::Boolean(false)))?;
                    if let Some(k) = t.keys().next() {
                        bail!("fact '{key}': unknown key '{k}'. Available: value, min, max, note");
                    }
                    if let (Some(a), Some(b)) = (min, max) {
                        ensure!(a <= b, "fact '{key}': min = {a} is larger than max = {b}, swap them");
                    }
                    self.0.insert(key, Fact { value, min, max, note });
                }
                v => {
                    let value = plain(&key, v)?;
                    self.0.insert(key, Fact { value, min: None, max: None, note: String::new() });
                }
            }
        }
        Ok(())
    }
    /// Gibt es Tatsachen, die mit `name.` beginnen?
    pub fn is_group(&self, name: &str) -> bool {
        let from = format!("{name}.");
        self.0.range(from.clone()..).next().is_some_and(|(k, _)| k.starts_with(&from))
    }
    pub fn unknown(&self, name: &str) -> String {
        let near = near(name, self.0.keys());
        let near = near.map_or_else(String::new, |n| format!(" Did you mean '{n}'?"));
        format!("facts.toml does not declare '{name}'.{near}")
    }
    pub fn get<'a>(&'a self, store: &'a Map<String, Value>, name: &str) -> Option<&'a Value> {
        let f = self.0.get(name)?;
        Some(store.get("facts").and_then(|s| s.get(name)).unwrap_or(&f.value))
    }
    /// Setzen, passend zum Anfangswert. Gibt den alten Wert zurück, `None` = nichts geändert
    pub fn set(&self, store: &mut Map<String, Value>, name: &str, v: Value) -> Result<Option<Value>> {
        let Some(f) = self.0.get(name) else { bail!(self.unknown(name)) };
        let v = match (&f.value, v) {
            (Value::Number(_), Value::Number(n)) => {
                let n = n.as_f64().unwrap_or(0.0);
                number(n.clamp(f.min.unwrap_or(f64::MIN), f.max.unwrap_or(f64::MAX)))
            }
            (_, Value::Null) => f.value.clone(),
            (a, b) if std::mem::discriminant(a) == std::mem::discriminant(&b) => b,
            (a, b) => bail!("fact '{name}' is {} in facts.toml, not {}", kind(a), kind(&b)),
        };
        let old = self.get(store, name).cloned().unwrap_or(Value::Null);
        if old == v {
            return Ok(None);
        }
        let s = store.entry("facts").or_insert_with(|| Value::Object(Map::new()));
        let Some(s) = s.as_object_mut() else { bail!("store.facts is not a table") };
        if v == f.value {
            s.remove(name);
        } else {
            s.insert(name.into(), v);
        }
        Ok(Some(old))
    }
}
/// Ganze Zahlen ohne Komma, damit gleiche Werte gleich aussehen
pub fn number(n: f64) -> Value {
    if n.fract() == 0.0 && n.abs() < 1e15 { Value::from(n as i64) } else { Value::from(n) }
}
fn plain(key: &str, v: toml::Value) -> Result<Value> {
    Ok(match v {
        toml::Value::Boolean(b) => Value::Bool(b),
        toml::Value::Integer(i) => Value::from(i),
        toml::Value::Float(f) => number(f),
        toml::Value::String(s) => Value::String(s),
        _ => bail!("fact '{key}' has to be true/false, a number or a text"),
    })
}
fn kind(v: &Value) -> &'static str {
    match v {
        Value::Bool(_) => "true/false",
        Value::Number(_) => "a number",
        Value::String(_) => "a text",
        _ => "something else",
    }
}
/// Der ähnlichste Name, wenn er ähnlich genug ist
pub fn near<'a>(want: &str, have: impl Iterator<Item = &'a String>) -> Option<&'a String> {
    let far = |a: &str, b: &str| {
        let b: Vec<char> = b.chars().collect();
        let mut row: Vec<usize> = (0..=b.len()).collect();
        for (i, x) in a.chars().enumerate() {
            let mut last = row[0];
            row[0] = i + 1;
            for (j, y) in b.iter().enumerate() {
                let new = (last + usize::from(x != *y)).min(row[j] + 1).min(row[j + 1] + 1);
                last = std::mem::replace(&mut row[j + 1], new);
            }
        }
        row[b.len()]
    };
    let tail = |s: &str| s.rsplit('.').next().unwrap_or(s).to_string();
    let best = have.map(|h| (far(want, h).min(far(want, &tail(h)) + 1), h)).min_by_key(|(d, _)| *d);
    best.filter(|(d, _)| *d <= 1 + want.chars().count() / 3).map(|b| b.1)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_range_the_wrong_way_round_is_refused() {
        let t = "trust = { value = 0, min = 3, max = -3 }";
        let e = Facts::new(toml::from_str(t).unwrap()).unwrap_err().to_string();
        assert!(e.contains("'min' has to be a number that is not above 'max'"), "{e}");
    }
    #[test]
    fn only_changes_are_kept_and_checked() {
        let t = "gate = false\n[mara]\ntrust = { value = 0, min = -3, max = 3 }\nname = 'old'";
        let f = Facts::new(toml::from_str(t).unwrap()).unwrap();
        let mut s = Map::new();
        assert_eq!(f.get(&s, "mara.trust"), Some(&Value::from(0)));
        assert_eq!(f.set(&mut s, "mara.trust", Value::from(9.0)).unwrap(), Some(Value::from(0)));
        assert_eq!(f.get(&s, "mara.trust"), Some(&Value::from(3)));
        assert_eq!(f.set(&mut s, "mara.trust", Value::from(3)).unwrap(), None);
        f.set(&mut s, "mara.trust", Value::from(0)).unwrap();
        assert_eq!(s["facts"], serde_json::json!({}));
        assert!(f.set(&mut s, "gate", Value::from(1)).unwrap_err().to_string().contains("true/false"));
        assert!(f.is_group("mara") && !f.is_group("mar") && !f.is_group("gate"));
        assert!(f.unknown("mara.trsut").contains("Did you mean 'mara.trust'"));
        assert!(f.unknown("trust").contains("mara.trust"));
        let bad = Facts::new(toml::from_str("trust = { value = 0, min = 3, max = -3 }").unwrap());
        assert!(bad.unwrap_err().to_string().contains("not above 'max'"));
    }
}
