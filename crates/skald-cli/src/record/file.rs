use crate::commands::Args;
use anyhow::{Context, Result};
use serde_json::Value;
use skald_profile::{Recording, compare, frame, short};
pub use skald_profile::{place, read, write};
use std::path::Path;

pub const ANSWERS: [&str; 3] = ["stutters", "frame", "compare"];

pub fn answer(what: &str, a: &Args, now: impl FnOnce() -> Result<Recording>) -> Result<Value> {
    let was = match (what, a.text("before")) {
        ("compare", None) => {
            anyhow::bail!("perf compare: which recording is the old one? For example: --before before.json")
        }
        ("compare", Some(p)) => Some(read(Path::new(p))?),
        _ => None,
    };
    let r = match a.text("file") {
        Some(p) => read(Path::new(p))?,
        None => now()?,
    };
    Ok(match (what, was) {
        (_, Some(was)) => compare(&was, &r),
        ("frame", _) => one(&r, a.num("nr"))?,
        _ => short(&r),
    })
}
fn one(r: &Recording, nr: Option<f32>) -> Result<Value> {
    let kept = |n: u64| r.stutters.iter().find(|k| k.frame.nr == n);
    let nr = match nr {
        Some(n) => n as u64,
        None => {
            let worst = r.stutters.iter().max_by(|a, b| a.frame.ms.total_cmp(&b.frame.ms));
            worst.context("There was no stutter. Say which frame: skald perf frame 120")?.frame.nr
        }
    };
    let there = kept(nr).map(|k| &k.frame).or_else(|| r.frames.iter().find(|f| f.nr == nr));
    let f = there.with_context(|| {
        let ends = r.frames.first().zip(r.frames.last());
        let have = ends.map_or("none".into(), |(a, b)| format!("{} to {}", a.nr, b.nr));
        format!("Frame {nr} is not in the recording. Recorded: {have}")
    })?;
    Ok(frame(f, kept(nr)))
}
