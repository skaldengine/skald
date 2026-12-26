use super::values::{Full, deep, nowhere, own_field, usual};
use crate::{Value, project::Project, text::Path};
use anyhow::{Result, anyhow, bail, ensure};
use serde_json::{Map, json};
use skald_core::scene::object::{Component, Field, Want, closest, look, own};

pub(super) fn is_own(way: &[String]) -> bool {
    own_field(&way[0]).is_some()
}
pub(super) fn top(way: &[String]) -> usize {
    if is_own(way) { 1 } else { 2 }
}

impl Project {
    pub(super) fn way(&self, key: &str) -> Result<Vec<String>> {
        let mut way = Path::parse(key)?.parts().to_vec();
        if is_own(&way) {
            return Ok(way);
        }
        match way[0].as_str() {
            "name" => bail!("a name changes with: skald object rename WHAT NAME"),
            "prefab" => bail!("an object keeps its prefab, add another one with: skald object add --prefab NAME"),
            "without" => bail!("a part of a copy is left out with: skald object delete COPY/PART"),
            "set" => bail!("name the part itself: skald object set COPY/PART KEY VALUE"),
            _ => {}
        }
        let component = self.components.find(&way[0]).map_err(|text| anyhow!(self.unknown_key(&way[0], text)))?;
        if let Some(key) = way.get(1)
            && component.field(key).is_none()
            && key != "active"
        {
            let fault = component.read(key, Value::Null, &nowhere()).err();
            bail!("{}", fault.map(|f| f.text).unwrap_or_default());
        }
        way[0] = self.components.word(component);
        Ok(way)
    }
    fn unknown_key(&self, key: &str, text: String) -> String {
        if self.components.iter().any(|c| c.name == key) || key.contains(':') {
            return text;
        }
        let keys = own().fields.iter().chain(&look().fields).map(|f| f.name.as_str());
        match closest(key, keys.chain(self.components.iter().map(|c| c.name.as_str()))) {
            Some(near) => format!("an object has no key '{key}', did you mean '{near}'?"),
            None => format!("an object has no key '{key}', and there is no component with this name"),
        }
    }
    pub(super) fn fitting(&self, way: &[String], full: &Full, value: Value) -> Result<Value> {
        ensure!(!value.is_null(), "{} needs a value. A key is taken away with: skald object unset", way.join("."));
        let known = &self.components;
        let now = full.get(way).or_else(|| usual(known, way));
        let value = relative(&value, now.as_ref()).unwrap_or(value);
        if is_own(way) {
            let field = own_field(&way[0]).ok_or_else(|| anyhow!("unknown key"))?;
            return read(field, &way[0], way, 1, full.get(&way[..1]).or_else(|| usual(known, &way[..1])), value);
        }
        let component = known.find(&way[0]).map_err(|text| anyhow!(text))?;
        let Some(key) = way.get(1) else { return whole(component, value) };
        let place = format!("{}.{key}", component.name);
        let Some(field) = component.field(key) else {
            ensure!(value.is_boolean() && way.len() == 2, "{place} has to be true or false");
            return Ok(value);
        };
        read(field, &place, way, 2, full.get(&way[..2]).or_else(|| usual(known, &way[..2])), value)
    }
}
fn whole(component: &Component, value: Value) -> Result<Value> {
    let Value::Object(all) = value else {
        component.read_short(value.clone(), &nowhere()).map_err(|fault| anyhow!(fault.text))?;
        return Ok(value);
    };
    let one = |(key, value): (String, Value)| -> Result<(String, Value)> {
        let stated = component.read(&key, value, &nowhere()).map_err(|fault| anyhow!(fault.text))?;
        Ok((key, stated.value))
    };
    Ok(Value::Object(all.into_iter().map(one).collect::<Result<Map<_, _>>>()?))
}
fn read(field: &Field, place: &str, way: &[String], top: usize, now: Option<Value>, value: Value) -> Result<Value> {
    let value = vector(field, &value).unwrap_or(value);
    let rest = &way[top..];
    let all = if rest.is_empty() { value } else { patched(now, rest, value)? };
    let numbers = |v: &Value| v.as_array().is_some_and(|l| (2..4).contains(&l.len()) && l.iter().all(Value::is_number));
    let fits = !matches!(place, "rot" | "scale") || all.is_number() || numbers(&all);
    ensure!(fits, "{place} has to be a number or a list like [90, 0, 0]");
    let all = field.read(place, all).map_err(|text| anyhow!(text))?;
    deep(&all, rest).cloned().ok_or_else(|| anyhow!("there is no {}", way.join(".")))
}
pub(super) fn patched(now: Option<Value>, rest: &[String], value: Value) -> Result<Value> {
    let Some((first, rest)) = rest.split_first() else { return Ok(value) };
    match now.unwrap_or(Value::Null) {
        Value::Array(mut list) => {
            let place = first.parse::<usize>().ok().filter(|i| *i < list.len());
            let place = place.ok_or_else(|| anyhow!("the list has {} items, there is no '{first}'", list.len()))?;
            list[place] = patched(Some(list[place].take()), rest, value)?;
            Ok(list.into())
        }
        Value::Object(mut all) => {
            let old = all.remove(first);
            all.insert(first.clone(), patched(old, rest, value)?);
            Ok(all.into())
        }
        Value::Null => Ok(Map::from_iter([(first.clone(), patched(None, rest, value)?)]).into()),
        _ => bail!("there is nothing called '{first}' inside a single value"),
    }
}
fn vector(field: &Field, value: &Value) -> Option<Value> {
    let takes = matches!(field.want, Want::Vector | Want::Color | Want::List | Want::Any);
    let text = value.as_str().filter(|t| takes && t.contains(';'))?;
    let numbers: Option<Vec<f64>> = text.split(';').map(|n| n.trim().parse().ok()).collect();
    numbers.map(|n| json!(n))
}
fn relative(value: &Value, now: Option<&Value>) -> Option<Value> {
    let text = value.as_str()?.trim();
    let count: fn(f64, f64) -> f64 = match text.chars().next()? {
        '*' => |a, b| a * b,
        '+' => |a, b| a + b,
        _ => return None,
    };
    let by: Vec<f64> = text[1..].split(';').map(|n| n.trim().parse().ok()).collect::<Option<_>>()?;
    let short = |x: f64| format!("{x:.9e}").parse::<f64>().unwrap_or(x);
    match now? {
        Value::Array(list) if by.len() == 1 || by.len() == list.len() => {
            let one = |(i, v): (usize, &Value)| Some(json!(short(count(v.as_f64()?, by[i % by.len()]))));
            list.iter().enumerate().map(one).collect::<Option<Vec<_>>>().map(Value::Array)
        }
        Value::Number(n) if by.len() == 1 => Some(json!(short(count(n.as_f64()?, by[0])))),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_value_can_grow_from_what_is_there() {
        assert_eq!(relative(&json!("*2"), Some(&json!(0.35))), Some(json!(0.7)));
        assert_eq!(relative(&json!("+0.2"), Some(&json!(0.1))), Some(json!(0.3)));
        assert_eq!(relative(&json!("+0;1;0"), Some(&json!([1, 2, 3]))), Some(json!([1.0, 3.0, 3.0])));
        assert_eq!(relative(&json!("*2"), Some(&json!([1, 2, 3]))), Some(json!([2.0, 4.0, 6.0])));
        assert_eq!(relative(&json!("*2"), Some(&json!("lamp"))), None);
        assert_eq!(relative(&json!("+x"), Some(&json!(1))), None);
    }
}
