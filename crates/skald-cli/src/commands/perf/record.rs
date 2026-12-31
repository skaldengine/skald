use super::cpu;
use crate::{
    commands::Args,
    record::file,
    session::{Session, still_making},
};
use anyhow::{Context, Result};
use serde_json::{Value, json};
use skald_profile::{KEEP, Recording, short};
use std::path::Path;

const FEW: usize = 120;

pub fn record(s: &mut Session, a: &Args, root: &Path) -> Result<Value> {
    let have = s.record.as_ref().map_or(0, |r| r.tape.frames.iter().filter(|f| !f.rests).count());
    let wish = a.num("frames").map(|n| (n as usize).clamp(FEW, KEEP));
    let r = match wish.or((have < FEW).then_some(KEEP)) {
        Some(n) => {
            s.rest();
            cpu::run(s, n as u32)?;
            now_last(s, n)?
        }
        None => now(s)?,
    };
    let warning = still_making(&s.e.r.making());
    let to = a.out(&root.join(format!("cache/perf/{}", r.game)), "recording.json");
    file::write(&to, &r)?;
    let mut out = json!({"file": to, "recorded": short(&r)});
    warning.into_iter().for_each(|w| out["warning"] = w.into());
    Ok(out)
}
pub fn now(s: &Session) -> Result<Recording> {
    now_last(s, KEEP)
}
fn now_last(s: &Session, last: usize) -> Result<Recording> {
    let r = s.recording(last).context("Nothing is recorded here")?;
    anyhow::ensure!(
        r.frames.iter().any(|f| !f.rests),
        "Nothing is recorded yet. Play for some seconds, or let 'skald perf record --frames 600' play without a window"
    );
    Ok(r)
}
