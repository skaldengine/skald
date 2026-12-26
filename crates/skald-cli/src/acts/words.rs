use anyhow::{Context, Result, anyhow, bail};
use serde_json::{Map, Value, json};
use skald_core::scene::object::closest;
use skald_edit::actions::{Action, Arg, Args, Kind};

pub fn read<C: 'static>(action: &Action<C>, words: &[String]) -> Result<Args> {
    let mut out = Map::new();
    let mut loose = vec![];
    let mut words = words.iter().map(String::as_str).peekable();
    let mut only_places = false;
    while let Some(word) = words.next() {
        if word == "--" && !only_places {
            only_places = true;
            continue;
        }
        let Some(flag) = word.strip_prefix("--").filter(|f| !only_places && !f.starts_with(' ')) else {
            loose.push(word);
            continue;
        };
        let (name, own) = flag.split_once('=').map_or((flag, None), |(name, value)| (name, Some(value)));
        let arg = known(action, name)?;
        let text = match own {
            Some(text) => text,
            None if arg.kind == Kind::YesNo => words.next_if(|w| truth(w).is_some()).unwrap_or("true"),
            None => words
                .next_if(|w| !w.starts_with("--"))
                .with_context(|| format!("--{name} needs a value: {}", arg.help))?,
        };
        put(&mut out, arg, text)?;
    }
    by_place(action, &loose, &mut out)?;
    for arg in action.args.iter().filter(|a| several(a.kind)) {
        if let Some(value) = out.get_mut(arg.name)
            && let Some([one]) = value.as_array().map(Vec::as_slice)
        {
            *value = one.clone();
        }
    }
    Ok(Args(out))
}
pub fn softened<C: 'static>(action: &Action<C>, args: Map<String, Value>) -> Args {
    let one = |(name, value): (String, Value)| {
        let arg = action.all_args().find(|a| a.name == name).map(|a| (a, a.kind));
        let value = match (arg, &value) {
            (Some((_, Kind::Any)), _) => value,
            (_, Value::Null) => return None,
            (Some((arg, Kind::Number | Kind::YesNo | Kind::Vector | Kind::Pairs)), Value::String(text)) => {
                typed(arg, text).unwrap_or(value)
            }
            _ => value,
        };
        Some((name, value))
    };
    Args(args.into_iter().filter_map(one).collect())
}
fn known<'a, C: 'static>(action: &'a Action<C>, name: &str) -> Result<&'a Arg> {
    action.all_args().find(|a| a.name == name).ok_or_else(|| {
        let near = closest(name, action.all_args().map(|a| a.name));
        let near = near.map(|n| format!(", did you mean --{n}?")).unwrap_or_default();
        anyhow!("{} has no option --{name}{near}", action.name)
    })
}
fn by_place<C: 'static>(action: &Action<C>, loose: &[&str], out: &mut Map<String, Value>) -> Result<()> {
    let is_open = |a: &&Arg| !a.flag && (a.kind == Kind::Pairs || !out.contains_key(a.name));
    let open: Vec<&Arg> = action.args.iter().filter(is_open).collect();
    let (mut rest, mut only_pairs) = (loose, false);
    for (i, arg) in open.iter().enumerate() {
        let Some(first) = rest.first() else { break };
        let later = &open[i + 1..];
        let yields = !arg.must && arg.kind != Kind::Any && later.iter().any(|a| a.kind == Kind::Pairs);
        only_pairs |= yields && pair(first).is_some();
        if only_pairs && arg.kind != Kind::Pairs {
            continue;
        }
        let count = match arg.kind {
            Kind::Pairs => rest.len(),
            Kind::Addresses | Kind::Texts => {
                let pairs = later.iter().any(|a| a.kind == Kind::Pairs);
                let own = rest.iter().take_while(|w| !pairs || pair(w).is_none()).count();
                own.saturating_sub(later.iter().filter(|a| a.must).count()).max(1)
            }
            _ => 1,
        };
        for word in &rest[..count] {
            put(out, arg, word)?;
        }
        rest = &rest[count..];
    }
    let Some(word) = rest.first() else { return Ok(()) };
    match action.args.first() {
        Some(a) if matches!(a.kind, Kind::Address | Kind::Several) && a.must => {
            bail!("{} does not know what to do with '{word}'. Several objects at once: car/*, tag:tree", action.name)
        }
        _ => bail!("{} does not know what to do with '{word}'", action.name),
    }
}
fn put(out: &mut Map<String, Value>, arg: &Arg, text: &str) -> Result<()> {
    let value = typed(arg, text)?;
    match (out.get_mut(arg.name), value) {
        (None, value) => {
            out.insert(arg.name.into(), value);
        }
        (Some(Value::Object(all)), Value::Object(more)) => all.extend(more),
        (Some(Value::Array(all)), Value::Array(more)) if several(arg.kind) => all.extend(more),
        _ => bail!("'{}' is given twice", arg.name),
    }
    Ok(())
}
fn typed(arg: &Arg, text: &str) -> Result<Value> {
    let name = arg.name;
    Ok(match arg.kind {
        Kind::Number => number(text).with_context(|| format!("{name} has to be a number, not '{text}'"))?,
        Kind::YesNo => json!(truth(text).with_context(|| format!("{name} has to be true or false, not '{text}'"))?),
        Kind::Vector => {
            vector(text).with_context(|| format!("{name} has to be three numbers such as \"1;0;2.5\", not '{text}'"))?
        }
        Kind::Pairs => pairs(text).with_context(|| format!("{name} takes KEY=VALUE, not '{text}'"))?,
        Kind::Addresses | Kind::Texts => json!([text]),
        Kind::Any => guess(text),
        Kind::Address | Kind::Several | Kind::Text | Kind::Choice(_) => json!(text),
    })
}
fn several(kind: Kind) -> bool {
    matches!(kind, Kind::Addresses | Kind::Texts)
}
fn truth(text: &str) -> Option<bool> {
    match text {
        "true" | "yes" => Some(true),
        "false" | "no" => Some(false),
        _ => None,
    }
}
fn number(text: &str) -> Option<Value> {
    let text = text.trim();
    let whole = text.parse::<i64>().ok().map(Value::from);
    whole.or_else(|| serde_json::Number::from_f64(text.parse().ok()?).map(Value::Number))
}
fn numbers(text: &str, between: char) -> Option<Vec<Value>> {
    text.split(between).map(number).collect()
}
fn vector(text: &str) -> Option<Value> {
    let inner = text.trim().trim_start_matches('[').trim_end_matches(']');
    let all = numbers(inner, ';').filter(|v| v.len() == 3).or_else(|| numbers(inner, ','))?;
    (all.len() == 3).then(|| Value::Array(all))
}
fn pair(text: &str) -> Option<(&str, &str)> {
    let (key, value) = text.split_once('=')?;
    let fits = |c: char| c.is_alphanumeric() || "._-/#\"".contains(c);
    (!key.is_empty() && key.chars().all(fits)).then_some((key, value))
}
fn pairs(text: &str) -> Option<Value> {
    if text.trim_start().starts_with('{') {
        return Some(guess(text)).filter(Value::is_object);
    }
    pair(text).map(|(key, value)| Value::Object(Map::from_iter([(key.to_string(), guess(value))])))
}
pub fn guess(text: &str) -> Value {
    if text.starts_with(['+', '*']) {
        return json!(text);
    }
    if text.contains(';')
        && let Some(all) = numbers(text, ';')
    {
        return Value::Array(all);
    }
    let as_toml = || {
        let mut table = format!("value = {text}").parse::<toml::Table>().ok().filter(|t| t.len() == 1)?;
        from_toml(table.remove("value")?)
    };
    as_toml().or_else(|| serde_json::from_str(text).ok()).unwrap_or_else(|| json!(text))
}
fn from_toml(value: toml::Value) -> Option<Value> {
    Some(match value {
        toml::Value::String(t) => json!(t),
        toml::Value::Integer(n) => json!(n),
        toml::Value::Float(n) => Value::Number(serde_json::Number::from_f64(n)?),
        toml::Value::Boolean(b) => json!(b),
        toml::Value::Datetime(_) => return None,
        toml::Value::Array(all) => Value::Array(all.into_iter().map(from_toml).collect::<Option<_>>()?),
        toml::Value::Table(all) => {
            Value::Object(all.into_iter().map(|(k, v)| Some((k, from_toml(v)?))).collect::<Option<_>>()?)
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use skald_edit::actions::{ALL, find};

    fn says(name: &str, words: &[&str]) -> Result<Value, String> {
        let words: Vec<String> = words.iter().map(|w| w.to_string()).collect();
        read(find(ALL, name).unwrap(), &words).map(|a| Value::Object(a.0)).map_err(|e| e.to_string())
    }
    #[test]
    fn words_become_arguments() {
        let cases = [
            ("object.move", vec!["flag", "--to", "taxi"], json!({"what": "flag", "to": "taxi"})),
            ("object.move", vec!["--root", "flag", "--dry"], json!({"what": "flag", "root": true, "dry": true})),
            ("object.move", vec!["--root=false", "flag"], json!({"what": "flag", "root": false})),
            ("object.set", vec!["car", "pos", "1;0;-2.5"], json!({"what": "car", "key": "pos", "value": [1, 0, -2.5]})),
            ("object.set", vec!["car", "glow", "*2"], json!({"what": "car", "key": "glow", "value": "*2"})),
            ("object.set", vec!["car", "glow", "+0.5"], json!({"what": "car", "key": "glow", "value": "+0.5"})),
            ("object.set", vec!["car", "title", "a=b"], json!({"what": "car", "key": "title", "value": "a=b"})),
            (
                "object.set",
                vec!["car", "light.power=3", "active=false"],
                json!({"what": "car", "with": {"light.power": 3, "active": false}}),
            ),
            (
                "object.add",
                vec!["--name", "lamp", "model=lamp", "light={ power = 2 }", "--parent", "car"],
                json!({"name": "lamp", "parent": "car", "with": {"model": "lamp", "light": {"power": 2}}}),
            ),
            (
                "object.copy",
                vec!["car", "--count", "3", "--step", "2,0,0"],
                json!({"what": "car", "count": 3, "step": [2, 0, 0]}),
            ),
            ("object.group", vec!["a", "b", "c", "crew"], json!({"what": ["a", "b", "c"], "name": "crew"})),
            ("object.group", vec!["a", "b", "--name", "crew"], json!({"what": ["a", "b"], "name": "crew"})),
            ("object.align", vec!["a", "b", "x", "--to", "low"], json!({"what": ["a", "b"], "axis": "x", "to": "low"})),
            ("object.delete", vec!["a", "b"], json!({"what": ["a", "b"]})),
            ("object.move", vec!["a", "b", "--to", "c"], json!({"what": ["a", "b"], "to": "c"})),
            ("object.keep", vec!["a", "pos=1;0;2"], json!({"what": "a", "with": {"pos": [1, 0, 2]}})),
            ("object.keep", vec!["a", "b", "scale=2"], json!({"what": ["a", "b"], "with": {"scale": 2}})),
            ("object.get", vec!["--", "--odd"], json!({"what": "--odd"})),
        ];
        for (name, words, expected) in cases {
            assert_eq!(says(name, &words), Ok(expected), "{name} {words:?}");
        }
    }
    #[test]
    fn mistakes_say_what_would_be_right() {
        let cases = [
            ("object.move", vec!["a", "--too", "b"], "object.move has no option --too, did you mean --to?"),
            ("object.move", vec!["a", "--to"], "--to needs a value: The new parent"),
            ("object.copy", vec!["a", "--count", "many"], "count has to be a number, not 'many'"),
            ("object.copy", vec!["a", "--step", "1;2"], "step has to be three numbers such as \"1;0;2.5\", not '1;2'"),
            ("object.add", vec!["lamp"], "with takes KEY=VALUE, not 'lamp'"),
            ("object.rename", vec!["a", "b", "--name", "c", "d"], "object.rename does not know what to do with 'b'"),
        ];
        for (name, words, expected) in cases {
            let error = says(name, &words).unwrap_err();
            assert!(error.starts_with(expected), "{error}");
        }
    }
    #[test]
    fn values_are_read_as_they_are_written_in_a_file() {
        let cases = [
            ("3", json!(3)),
            ("0.5", json!(0.5)),
            ("true", json!(true)),
            ("null", Value::Null),
            ("lamp", json!("lamp")),
            ("\"12\"", json!("12")),
            ("[1, 2]", json!([1, 2])),
            ("{\"power\": 3}", json!({"power": 3})),
            ("1;2;3", json!([1, 2, 3])),
            ("a;b", json!("a;b")),
            ("#ff0000", json!("#ff0000")),
            ("nan", json!("nan")),
            ("2026-01-01", json!("2026-01-01")),
        ];
        for (text, expected) in cases {
            assert_eq!(guess(text), expected, "{text}");
        }
    }
    #[test]
    fn agents_may_send_texts_for_numbers() {
        let action = find(ALL, "object.copy").unwrap();
        let given = json!({"what": "car", "count": "2", "step": "1;0;0", "to": null, "dry": "true"});
        let args = softened(action, given.as_object().unwrap().clone());
        assert_eq!(Value::Object(args.0), json!({"what": "car", "count": 2, "step": [1, 0, 0], "dry": true}));
    }
}
