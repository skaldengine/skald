pub mod words;

use super::{
    Command,
    args::{Args, Kind::*, may, must},
};
use crate::{dev::Dev, session::Session};
use anyhow::{Context, Result, ensure};
use serde_json::{Value, json};
use skald_core::script::debug::{self, Go};

const WORDS: &str = "on, off, break, clear, errors, where, stack, go, over, into, out, pause, vars, eval, set, \
                     source";
const PATIENCE: u32 = 600;

pub const DEBUG: Command = Command::new(
    "debug",
    "Stop scripts at a line or at a mistake, look at the values there and go on step by step. on: begin, scripts run \
     slower until off. break scripts/hero.luau:12: stop there, without a line: list. clear: remove breakpoints. where: \
     is the script stopped, and how did it get there. vars: values of the stopped function. eval \"hp + 1\", set hp 3. \
     go, over, into, out: go on, to the next line, into the function, out of it. pause: stop at the next line.",
    &[
        must("do", Text, WORDS),
        may(
            "what",
            Text,
            "break, clear: file:line. errors: none, uncaught or all. eval: Luau code. set: the name. source: a \
             file of the engine",
        ),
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
    match a.need_text("do")? {
        "on" => begin(d, s, a.yes("again")),
        "off" => end(d, s),
        "where" => Ok(status(s)),
        "go" => go(d, s, Go::On),
        "over" => go(d, s, Go::Over),
        "into" => go(d, s, Go::Into),
        "out" => go(d, s, Go::Out),
        "pause" => {
            words::ready()?;
            debug::pause();
            ahead(d, s)
        }
        x => words::answer(&s.e.a, x, a)?.with_context(|| format!("debug: '{x}' is unknown. Allowed: {WORDS}")),
    }
}
fn status(s: &Session) -> Value {
    let mut v = words::status(&s.e.a);
    (v["paused"], v["error"]) = (json!(s.paused), json!(s.error));
    v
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
    Ok(status(s))
}
fn end(d: &mut Dev, s: &mut Session) -> Result<Value> {
    s.e.release();
    if debug::attached() {
        debug::attach(false);
        d.world(s)?;
        s.error = None;
    }
    Ok(status(s))
}
fn go(d: &mut Dev, s: &mut Session, go: Go) -> Result<Value> {
    words::ready()?;
    ensure!(s.e.is_stopped(), "The script is not stopped. Set a breakpoint: skald debug break scripts/hero.luau:12");
    s.go_on(go);
    if go == Go::On { Ok(status(s)) } else { ahead(d, s) }
}
fn ahead(d: &mut Dev, s: &mut Session) -> Result<Value> {
    if s.paused && !s.e.is_stopped() && s.error.is_none() {
        s.advance(crate::engine::idle(), PATIENCE, &d.eye)?;
    }
    Ok(status(s))
}
