pub mod args;
mod pretty;

pub use pretty::pretty;

use crate::{
    acts::gate,
    boot,
    commands::{Args, find, help},
    dev, hitch, perf,
    record::file,
};
use anyhow::{Context, Result};
use serde_json::Value;
use skald_core::files::Workspace;
use std::io::{Write, stdout};

pub const WAITS: i32 = 3;

pub fn say(answer: &Value) {
    if writeln!(stdout(), "{}", pretty(answer)).is_err() {
        return;
    }
    if answer["review"] == "waiting" {
        std::process::exit(WAITS);
    }
}
pub fn call(root: &Workspace, game: Option<&str>, words: &[String]) -> Result<()> {
    let c = find(&words[0])
        .with_context(|| format!("Unknown command '{}'. 'skald docs commands' lists all of them", words[0]))?;
    if words[1..].iter().any(|w| w == "--help" || w == "-h") {
        print!("{}", help(c));
        return Ok(());
    }
    let a = args::args(c, &words[1..])?;
    let text = |k: &str| a.get(k).and_then(|w| w.as_str());
    let v = match (c.name, text("what")) {
        ("perf", Some("hitches")) => hitch::list::list(&boot::notes_dir(root), Args(&a).num("nr").map(|n| n as u32))?,
        ("perf", Some("history")) => {
            let game = game.context("Which game? Pass --game NAME, or stand in the folder of the game")?;
            perf::history::show(root, game, text("scene"))?
        }
        ("perf", Some(w)) if file::ANSWERS.contains(&w) && a.contains_key("file") => {
            file::answer(w, &Args(&a), || anyhow::bail!("there is a file"))?
        }
        _ => match game {
            Some(game) => gate::around(root, game, &args::said(c, &a), || dev::ask(root, c.name, a.clone()))?,
            None => dev::ask(root, c.name, a)?,
        },
    };
    say(&v);
    if v["errors"].as_array().is_some_and(|e| !e.is_empty()) {
        std::process::exit(1);
    }
    Ok(())
}
