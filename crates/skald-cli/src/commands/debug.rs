use super::{
    Command,
    args::{Args, Kind::*, may, must},
};
use crate::{dev::Dev, session::Session};
use anyhow::{Context, Result, bail, ensure};
use serde_json::{Value, json};
use skald_core::{
    assets::Assets,
    script::debug::{self, Break, Go, Item, Placed},
};
use std::path::Path;

const WORDS: &str = "on, off, break, clear, errors, where, stack, go, over, into, out, pause, vars, eval, set";
const PATIENCE: u32 = 600;

pub const DEBUG: Command = Command::new(
    "debug",
    "Stop scripts at a line or at a mistake, look at the values there and go on step by step. on: begin, scripts run \
     slower until off. break scripts/hero.luau:12: stop there, without a line: list. clear: remove breakpoints. where: \
     is the script stopped, and how did it get there. vars: values of the stopped function. eval \"hp + 1\", set hp 3. \
     go, over, into, out: go on, to the next line, into the function, out of it. pause: stop at the next line.",
    &[
        must("do", Text, WORDS),
        may("what", Text, "break, clear: file:line. errors: none, uncaught or all. eval: Luau code. set: the name"),
        may("value", Text, "set: the new value, as Luau code"),
        may("if", Text, "break: stop only when this is true, e.g. hp < 10"),
        may("hits", Num, "break: stop from this time on"),
        may("log", Text, "break: do not stop, write this instead, e.g. hp is {hp}"),
        may("frame", Num, "eval, vars: number of the function from where. Default: where it stopped"),
        may("course", Num, "stack: number of the coroutine from where. Default 1, the stopped one"),
        may("inside", Num, "vars, set: number of a value that can be opened"),
        may("again", Bool, "on: begin the scene again, so that start() can be stopped too"),
        may("all", List, "break: all breakpoints of the file what at once, as { line, condition, hits, log }"),
    ],
    run,
);

fn run(d: &mut Dev, s: &mut Session, a: &Args) -> Result<Value> {
    let what = a.text("what").unwrap_or("");
    let frame = a.num("frame").unwrap_or(0.0) as u32;
    match a.need_text("do")? {
        "on" => begin(d, s, a.yes("again")),
        "off" => end(d, s),
        "where" | "status" => Ok(status()),
        "stack" => Ok(json!({ "stack": debug::stack(a.num("course").unwrap_or(1.0) as u32) })),
        "vars" => vars(frame, a.num("inside").map(|n| n as u32)),
        "eval" => Ok(serde_json::to_value(debug::evaluate(frame, what)?)?),
        "set" => set(frame, a, what),
        w => {
            ensure!(debug::attached(), "The debugger is off. Turn it on first: skald debug on");
            match w {
                "break" if a.get("all").is_some() => all(s, what, a),
                "break" if what.is_empty() => Ok(json!({ "breaks": list() })),
                "break" => add(s, what, a),
                "clear" => clear(s, what),
                "errors" => errors(what),
                "go" => go(d, s, Go::On),
                "over" => go(d, s, Go::Over),
                "into" => go(d, s, Go::Into),
                "out" => go(d, s, Go::Out),
                "pause" => {
                    debug::pause();
                    ahead(d, s)
                }
                x => bail!("debug: '{x}' is unknown. Allowed: {WORDS}"),
            }
        }
    }
}

fn begin(d: &mut Dev, s: &mut Session, again: bool) -> Result<Value> {
    s.e.release();
    let was = debug::attached();
    debug::attach(true);
    if again {
        let scene = s.e.game.world.borrow().scene_name.clone();
        let g = s.e.game.again(&s.e.a, &scene, Default::default())?;
        s.e.replace(g)?;
        s.error = None;
    } else if !was {
        d.world(s)?;
        s.error = None;
    }
    Ok(status())
}
fn end(d: &mut Dev, s: &mut Session) -> Result<Value> {
    s.e.release();
    if debug::attached() {
        debug::attach(false);
        d.world(s)?;
        s.error = None;
    }
    Ok(status())
}
fn status() -> Value {
    let mut v = json!({ "on": debug::attached(), "stopped": debug::stopped() });
    let notes = debug::notes();
    if !notes.is_empty() {
        v["notes"] = json!(notes);
    }
    if debug::stopped().is_some() {
        v["stack"] = json!(debug::stack(1));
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
fn place(s: &Session, file: &str, all: Vec<Break>) -> Result<(String, Vec<Placed>)> {
    let (name, text) = known(&s.e.a, file)?;
    let placed = debug::place(&name, &text, all)?;
    Ok((name, placed))
}
fn all(s: &Session, file: &str, a: &Args) -> Result<Value> {
    let all = match a.get("all") {
        Some(Value::String(t)) => serde_json::from_str(t),
        v => serde_json::from_value(v.cloned().unwrap_or_default()),
    };
    let all = all.context("all: expected a list like [{\"line\": 12}]")?;
    let (file, placed) = place(s, file, all)?;
    Ok(json!({ "file": file, "placed": placed }))
}
fn split(what: &str) -> Result<(&str, u32)> {
    let at = what.rsplit_once(':').and_then(|(f, l)| Some((f, l.parse().ok()?)));
    at.with_context(|| format!("'{what}' is not a place. Write the file and the line: scripts/hero.luau:12"))
}
fn others(file: &str) -> Vec<Break> {
    debug::breaks().into_iter().find(|b| b.0 == file).map(|b| b.1).unwrap_or_default()
}
fn add(s: &Session, what: &str, a: &Args) -> Result<Value> {
    let (file, line) = split(what)?;
    let (name, _) = known(&s.e.a, file)?;
    let new = Break {
        line,
        condition: a.text("if").map(String::from),
        hits: a.num("hits").map(|n| n as u32),
        log: a.text("log").map(String::from),
    };
    let mut all = others(&name);
    all.retain(|b| b.line != line);
    let before = all.clone();
    all.push(new);
    let (file, mut placed) = place(s, file, all)?;
    let last = placed.pop().context("nothing was placed")?;
    if !last.ok {
        place(s, &file, before)?;
        bail!("{file}:{line}: {}", last.why.unwrap_or_default());
    }
    Ok(json!({ "file": file, "line": last.line }))
}
fn clear(s: &Session, what: &str) -> Result<Value> {
    if what.is_empty() {
        for (file, _) in debug::breaks() {
            place(s, &file, vec![])?;
        }
        return Ok(json!({ "breaks": list() }));
    }
    let (file, line) = split(what).map_or((what, None), |(f, l)| (f, Some(l)));
    let (name, _) = known(&s.e.a, file)?;
    let mut all = others(&name);
    all.retain(|b| line.is_some_and(|l| b.line != l));
    place(s, &name, all)?;
    Ok(json!({ "breaks": list() }))
}

fn go(d: &mut Dev, s: &mut Session, go: Go) -> Result<Value> {
    ensure!(s.e.is_stopped(), "The script is not stopped. Set a breakpoint: skald debug break scripts/hero.luau:12");
    s.go_on(go);
    if go == Go::On { Ok(status()) } else { ahead(d, s) }
}
fn ahead(d: &mut Dev, s: &mut Session) -> Result<Value> {
    if s.paused && !s.e.is_stopped() && s.error.is_none() {
        s.advance(crate::engine::idle(), PATIENCE, &d.eye)?;
    }
    Ok(status())
}
