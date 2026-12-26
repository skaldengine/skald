use crate::commands::Args;
use anyhow::{Context, Result, bail, ensure};
use serde_json::{Value, json};
use skald_core::{
    assets::Assets,
    script::debug::{self, Break, Item, Placed},
};
use std::path::Path;

pub fn ready() -> Result<()> {
    ensure!(debug::attached(), "The debugger is off. Turn it on first: skald debug on");
    Ok(())
}
pub fn answer(a: &Assets, word: &str, x: &Args) -> Result<Option<Value>> {
    let what = x.text("what").unwrap_or("");
    let frame = x.num("frame").unwrap_or(0.0) as u32;
    if ["break", "clear", "errors"].contains(&word) {
        ready()?;
    }
    Ok(Some(match word {
        "stack" => json!({ "stack": stack(a, x.num("course").unwrap_or(1.0) as u32) }),
        "vars" => vars(frame, x.num("inside").map(|n| n as u32))?,
        "eval" => serde_json::to_value(debug::evaluate(frame, what)?)?,
        "set" => set(frame, x, what)?,
        "break" if x.get("all").is_some() => all(a, what, x)?,
        "break" if what.is_empty() => json!({ "breaks": list() }),
        "break" => add(a, what, x)?,
        "clear" => clear(a, what)?,
        "errors" => errors(what)?,
        "source" => json!({ "text": known(a, what)?.1 }),
        _ => return Ok(None),
    }))
}
fn stack(a: &Assets, course: u32) -> Vec<Value> {
    let one = |f: debug::Frame| {
        let path = debug::path_of(&a.packs, &f.file);
        let mut v = json!(f);
        if let Some(p) = path {
            v["path"] = json!(p);
        }
        v
    };
    debug::stack(course).into_iter().map(one).collect()
}
pub fn status(a: &Assets) -> Value {
    let mut v = json!({ "on": debug::attached(), "stopped": debug::stopped() });
    let notes = debug::notes();
    if !notes.is_empty() {
        v["notes"] = json!(notes);
    }
    if debug::stopped().is_some() {
        v["stack"] = json!(stack(a, 1));
        v["courses"] = json!(debug::courses());
    }
    v
}
fn list() -> Vec<Value> {
    let one = |(file, all): (String, Vec<Break>)| all.into_iter().map(move |b| json!({ "file": file, "break": b }));
    debug::breaks().into_iter().flat_map(one).collect()
}
fn vars(frame: u32, inside: Option<u32>) -> Result<Value> {
    if let Some(n) = inside {
        return Ok(json!({ "vars": debug::open(n)? }));
    }
    let mut all = serde_json::Map::new();
    let scopes = debug::scopes(frame);
    ensure!(!scopes.is_empty(), "The script is not stopped, so there are no values to look at");
    for s in scopes {
        let have: Vec<Item> = debug::open(s.inside)?;
        all.insert(s.name, json!({ "inside": s.inside, "vars": have }));
    }
    Ok(all.into())
}
fn set(frame: u32, a: &Args, name: &str) -> Result<Value> {
    let to = a.need_text("value")?;
    if let Some(n) = a.num("inside") {
        return Ok(serde_json::to_value(debug::change(n as u32, name, to)?)?);
    }
    debug::evaluate(frame, &format!("{name} = {to}"))?;
    Ok(serde_json::to_value(debug::evaluate(frame, name)?)?)
}
fn errors(what: &str) -> Result<Value> {
    let (uncaught, caught) = match what {
        "none" => (false, false),
        "uncaught" => (true, false),
        "all" => (true, true),
        x => bail!("debug errors: '{x}' is unknown. Allowed: none, uncaught, all"),
    };
    debug::catch(uncaught, caught);
    Ok(json!({ "errors": what }))
}

fn known(a: &Assets, file: &str) -> Result<(String, String)> {
    let plain = file.replace('\\', "/");
    let name = Some(plain.clone()).filter(|_| !Path::new(file).is_absolute());
    let name = name.or_else(|| debug::name_of(&a.packs, Path::new(file)));
    let name = name.with_context(|| format!("{file} is not a script of this game or of a package it uses"))?;
    let text = match debug::path_of(&a.packs, &name) {
        Some(p) => std::fs::read_to_string(&p).with_context(|| p.display().to_string())?,
        None => debug::text_of(&name).with_context(|| format!("There is no script '{name}'"))?.into(),
    };
    Ok((name, text))
}
fn place(a: &Assets, file: &str, all: Vec<Break>) -> Result<(String, Vec<Placed>)> {
    let (name, text) = known(a, file)?;
    let placed = debug::place(&name, &text, all)?;
    Ok((name, placed))
}
fn all(a: &Assets, file: &str, x: &Args) -> Result<Value> {
    let all = match x.get("all") {
        Some(Value::String(t)) => serde_json::from_str(t),
        v => serde_json::from_value(v.cloned().unwrap_or_default()),
    };
    let all = all.context("all: expected a list like [{\"line\": 12}]")?;
    let (file, placed) = place(a, file, all)?;
    Ok(json!({ "file": file, "placed": placed }))
}
fn split(what: &str) -> Result<(&str, u32)> {
    let at = what.rsplit_once(':').and_then(|(f, l)| Some((f, l.parse().ok()?)));
    at.with_context(|| format!("'{what}' is not a place. Write the file and the line: scripts/hero.luau:12"))
}
fn others(file: &str) -> Vec<Break> {
    debug::breaks().into_iter().find(|b| b.0 == file).map(|b| b.1).unwrap_or_default()
}
fn add(a: &Assets, what: &str, x: &Args) -> Result<Value> {
    let (file, line) = split(what)?;
    let (name, _) = known(a, file)?;
    let new = Break {
        line,
        condition: x.text("if").map(String::from),
        hits: x.num("hits").map(|n| n as u32),
        log: x.text("log").map(String::from),
    };
    let mut all = others(&name);
    all.retain(|b| b.line != line);
    let before = all.clone();
    all.push(new);
    let (file, mut placed) = place(a, file, all)?;
    let last = placed.pop().context("nothing was placed")?;
    if !last.ok {
        place(a, &file, before)?;
        bail!("{file}:{line}: {}", last.why.unwrap_or_default());
    }
    Ok(json!({ "file": file, "line": last.line }))
}
fn clear(a: &Assets, what: &str) -> Result<Value> {
    if what.is_empty() {
        for (file, _) in debug::breaks() {
            place(a, &file, vec![])?;
        }
        return Ok(json!({ "breaks": list() }));
    }
    let (file, line) = split(what).map_or((what, None), |(f, l)| (f, Some(l)));
    let (name, _) = known(a, file)?;
    let mut all = others(&name);
    all.retain(|b| line.is_some_and(|l| b.line != l));
    place(a, &name, all)?;
    Ok(json!({ "breaks": list() }))
}
