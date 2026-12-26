use super::{HEAD, one, place::Names, some};
use crate::{
    Project,
    actions::{
        Answer, Args,
        object::{pairs, what},
    },
};
use anyhow::{Result, anyhow, bail};
use serde_json::{Value, json};
use skald_screen::{Change, Screen};

pub(super) fn toml(v: &Value) -> Result<Option<toml::Value>> {
    match v {
        Value::Null => Ok(None),
        v => toml::Value::try_from(v).map(Some).map_err(|_| anyhow!("{v} cannot be written into a file")),
    }
}
fn reckoned(old: Option<toml::Value>, new: &Value) -> Result<Option<toml::Value>> {
    let old = old.and_then(|v| v.as_float().or_else(|| v.as_integer().map(|n| n as f64)));
    let (Some(old), Some(text)) = (old, new.as_str()) else { return toml(new) };
    let sum = match text.split_at_checked(1) {
        Some(("+", by)) => by.trim().parse::<f64>().ok().map(|n| old + n),
        Some(("*", by)) => by.trim().parse::<f64>().ok().map(|n| old * n),
        _ => None,
    };
    let Some(sum) = sum.map(|n| (n * 1e4).round() / 1e4) else { return toml(new) };
    toml(&if sum == sum.trunc() && sum.abs() < 1e9 { json!(sum as i64) } else { json!(sum) })
}
fn label(verb: &str, s: &Screen, all: &[usize]) -> String {
    match all {
        [i] => format!("{verb} {}", s.blocks[*i].name),
        all => format!("{verb} {} blocks", all.len()),
    }
}

pub(super) fn set(p: &mut Project, s: &Screen, args: &Args) -> Result<Answer> {
    let mut pairs = pairs(args);
    match (args.text("key"), args.get("value")) {
        (Some(key), Some(value)) => drop(pairs.insert(key.into(), value.clone())),
        (Some(key), None) => bail!("{key} needs a value"),
        (None, Some(_)) => bail!("say which key gets this value"),
        (None, None) if pairs.is_empty() => bail!("say which key gets which value"),
        (None, None) => {}
    }
    let keys = pairs.keys().cloned().collect::<Vec<_>>().join(", ");
    let mut changes = vec![];
    if what(args) == HEAD {
        if s.preview.is_none() && pairs.keys().any(|k| k.starts_with("preview.")) {
            let all = s.samples(true).into_iter().filter(|(k, _)| !pairs.contains_key(&format!("preview.{k}")));
            changes.extend(all.map(|(key, value)| Change::Preview { key, value: Some(value) }));
        }
        for (key, value) in &pairs {
            changes.push(match key.strip_prefix("preview.") {
                Some(key) => Change::Preview { key: key.into(), value: toml(value)? },
                None => Change::Screen { key: key.clone(), value: reckoned(s.get(key), value)? },
            });
        }
        p.change_screen(&s.file, &format!("Set {keys} of the screen"), &changes)?;
        return Ok(Answer::default());
    }
    let all = some(s, &what(args))?;
    for b in all.iter().map(|i| &s.blocks[*i]) {
        for (key, value) in &pairs {
            changes.push(Change::Set { block: b.name.clone(), key: key.clone(), value: reckoned(b.get(key), value)? });
        }
    }
    p.change_screen(&s.file, &label(&format!("Set {keys} of"), s, &all), &changes)?;
    Ok(Answer::default())
}
pub(super) fn unset(p: &mut Project, s: &Screen, args: &Args) -> Result<Answer> {
    let key = args.text("key").unwrap_or_default().to_string();
    if what(args) == HEAD {
        let change = match key.strip_prefix("preview.") {
            Some(key) => Change::Preview { key: key.into(), value: None },
            None => Change::Screen { key: key.clone(), value: None },
        };
        p.change_screen(&s.file, &format!("Reset {key} of the screen"), &[change])?;
        return Ok(Answer::default());
    }
    let all = some(s, &what(args))?;
    let one = |i: &usize| Change::Set { block: s.blocks[*i].name.clone(), key: key.clone(), value: None };
    let changes: Vec<Change> = all.iter().map(one).collect();
    p.change_screen(&s.file, &label(&format!("Reset {key} of"), s, &all), &changes)?;
    Ok(Answer::default())
}
pub(super) fn rename(p: &mut Project, s: &Screen, args: &Args) -> Result<Answer> {
    let block = s.blocks[one(s, args.text("what").unwrap_or_default())?].name.clone();
    let name = args.text("name").unwrap_or_default().trim();
    if name.contains('/') {
        bail!("a name has no '/', another place is given with 'object move'");
    }
    let to = Names::join(block.rsplit_once('/').map(|n| n.0), name);
    if to != block {
        let change = Change::Rename { block: block.clone(), to: to.clone() };
        p.change_screen(&s.file, &format!("Rename {block} to {name}"), &[change])?;
    }
    Ok(Answer { warnings: spoken(p, &block), ..Answer::with("path", json!(to)) })
}
pub(super) fn delete(p: &mut Project, s: &Screen, args: &Args) -> Result<Answer> {
    let all = tops(s, some(s, &what(args))?);
    if all.contains(&0) {
        bail!("'{}' holds everything in this screen and stays. Delete the file instead", s.blocks[0].name);
    }
    let changes: Vec<Change> = all.iter().map(|i| Change::Remove { block: s.blocks[*i].name.clone() }).collect();
    p.change_screen(&s.file, &label("Delete", s, &all), &changes)?;
    let warnings = all.iter().flat_map(|i| spoken(p, &s.blocks[*i].name)).collect();
    Ok(Answer { warnings, ..Answer::default() })
}
pub(super) fn tops(s: &Screen, all: Vec<usize>) -> Vec<usize> {
    let inside = |mut at: usize| {
        while let Some(up) = s.blocks[at].up {
            if all.contains(&up) {
                return true;
            }
            at = up;
        }
        false
    };
    all.iter().copied().filter(|i| !inside(*i)).collect()
}
pub(super) fn spoken(p: &Project, block: &str) -> Vec<String> {
    let said = if block.contains('/') { p.scripts_that_say(block) } else { vec![] };
    if said.is_empty() {
        return vec![];
    }
    vec![format!("scripts say \"{block}\" and stay as they are, look at them: {}", said.join(", "))]
}
