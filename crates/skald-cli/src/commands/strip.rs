//! `strip`: eine Bewegung als Bogen aus mehreren Aufnahmen, danach zurück zum Anfang.
use super::{
    Command,
    args::{Args, Kind::*, may, must},
    view::view,
};
use crate::{
    dev::Dev,
    engine::{Eye, Img, idle},
    session::Session,
};
use anyhow::{Context, Result};
use serde_json::{Value, json};
use std::time::Duration;

pub const STRIP: Command = Command::new(
    "strip",
    "Movement as a sheet of pictures: photograph the given moments from now on, then return to the start.",
    &[
        must("times", List, "Seconds from now, for example 0.1,0.2,0.3"),
        may("code", Text, "Luau to run before the first frame"),
        may("cols", Num, "Columns, default 4"),
        may("keep", Bool, "Do not rewind"),
        may("out", Text, "Output file"),
    ],
    strip,
)
.with_view();

fn strip(d: &mut Dev, s: &mut Session, a: &Args) -> Result<Value> {
    let start = s.e.game.replay.frames.len();
    let e = view(&s.e, a)?.unwrap_or(d.eye);
    let evals = s.e.game.replay.evals.clone();
    let times: Vec<f32> = a
        .list("times")
        .iter()
        .map(|t| t.parse().with_context(|| format!("times: '{t}' is not a number")))
        .collect::<Result<_>>()?;
    anyhow::ensure!(!times.is_empty(), "strip: 'times' is empty");
    if let Some(c) = a.text("code") {
        s.e.game.eval(c)?;
    }
    let pics = shoot(s, &e, &times)?;
    if !a.yes("keep") {
        s.e.game.replay.evals = evals;
        let g = s.e.game.resimulate(&s.e.a, start, Duration::from_secs(60))?;
        s.e.replace(g)?;
    }
    let p = a.out(&d.dir, "strip.png");
    Img::sheet(&pics, a.num("cols").unwrap_or(4.0) as u32).save(&p)?;
    Ok(json!({"images": [p], "times": times}))
}
/// Bis zu jedem Zeitpunkt weiterrechnen und ihn beschriftet aufnehmen
fn shoot(s: &mut Session, e: &Eye, times: &[f32]) -> Result<Vec<Img>> {
    let (mut now, mut pics) = (0u32, vec![]);
    for t in times {
        let goal = ((t * 60.0).round() as u32).max(1);
        s.advance(idle(), goal.saturating_sub(now), e)?;
        now = now.max(goal);
        s.e.label(&format!("{t:.2} s"));
        s.e.draw(None, e)?;
        pics.push(s.e.capture()?.half(2));
    }
    Ok(pics)
}
