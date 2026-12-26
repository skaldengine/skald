mod file;
mod place;
mod read;
mod write;

pub use file::READY;
pub(super) use file::{LIST, NEW, SCRIPT};

use super::{Answer, Arg, Args, Kind};
use crate::Project;
use anyhow::{Result, bail};
use serde_json::Value;
use skald_core::scene::object::closest;
use skald_screen::Screen;

pub(super) const IN: Arg =
    Arg::flag("in", Kind::Text, "A file of screens/. Then the blocks of this menu are meant, not objects");
const KNOWS: &[&str] = &[
    "object.list",
    "object.get",
    "object.add",
    "object.set",
    "object.unset",
    "object.rename",
    "object.move",
    "object.copy",
    "object.delete",
];
const STRANGE: &[&str] = &["scene", "prefab", "world", "step", "keep", "file", "full", "root"];
pub(super) const HEAD: &str = "/";

pub(super) fn knows(name: &str) -> bool {
    KNOWS.contains(&name)
}
pub(super) fn act(p: &mut Project, name: &str, args: &Args) -> Result<Answer> {
    if let Some(key) = STRANGE.iter().find(|k| args.get(k).is_some()) {
        bail!("'{key}' belongs to a scene and means nothing in a screen");
    }
    let file = p.open_screen(args.text("in").unwrap_or_default())?;
    let screen = p.screen(&file)?;
    match name {
        "object.list" => read::list(&screen, args),
        "object.get" => read::get(&screen, args),
        "object.add" => place::add(p, &screen, args),
        "object.set" => write::set(p, &screen, args),
        "object.unset" => write::unset(p, &screen, args),
        "object.rename" => write::rename(p, &screen, args),
        "object.move" => place::shift(p, &screen, args),
        "object.copy" => place::copy(p, &screen, args),
        "object.delete" => write::delete(p, &screen, args),
        _ => bail!("{name} does not work in a screen"),
    }
}

fn one(s: &Screen, name: &str) -> Result<usize> {
    if let Some(i) = s.find(name) {
        return Ok(i);
    }
    let end = format!("/{name}");
    let ends: Vec<usize> = (0..s.blocks.len()).filter(|i| s.blocks[*i].name.ends_with(&end)).collect();
    match ends[..] {
        [i] => Ok(i),
        [] => {
            let near = closest(name, s.blocks.iter().map(|b| b.name.as_str()));
            let near = near.map(|n| format!(", did you mean '{n}'?")).unwrap_or_default();
            bail!("{} has no block '{name}'{near}", s.file)
        }
        _ => {
            let all: Vec<&str> = ends.iter().map(|i| s.blocks[*i].name.as_str()).collect();
            bail!("'{name}' may be {}, write the whole path", all.join(" or "))
        }
    }
}
fn some(s: &Screen, what: &Value) -> Result<Vec<usize>> {
    let words: Vec<&str> = match what {
        Value::Array(all) => all.iter().filter_map(Value::as_str).collect(),
        one => one.as_str().into_iter().collect(),
    };
    let mut out = vec![];
    for word in words {
        let (stem, deep) = match (word.strip_suffix("**"), word.strip_suffix('*')) {
            (Some(stem), _) => (stem, true),
            (_, Some(stem)) => (stem, false),
            _ => {
                out.push(one(s, word)?);
                continue;
            }
        };
        let up = if stem.is_empty() { None } else { Some(one(s, stem.trim_end_matches('/'))?) };
        match (up, deep) {
            (None, true) => out.extend(0..s.blocks.len()),
            (Some(up), true) => out.extend(s.below(up).into_iter().skip(1)),
            (up, false) => out.extend(s.children(up)),
        }
    }
    let mut seen = std::collections::BTreeSet::new();
    out.retain(|i| seen.insert(*i));
    if out.is_empty() {
        bail!("no block of {} is meant by {what}", s.file);
    }
    Ok(out)
}
