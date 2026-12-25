//! `strip`: eine Bewegung als Bogen aus mehreren Aufnahmen, danach zurück zum Anfang.
//! Mit `--auto` sucht sie die Augenblicke selbst, mit `--versus` steht eine zweite Bewegung daneben.
use super::{
    Command,
    args::{Args, Kind::*, may},
    view::view,
};
use crate::{
    dev::Dev,
    engine::{Eye, Img, idle},
    see::{
        hero::hero,
        lane::{lane, stack},
        name::{find, label},
        tell::r1,
        track::{Moment, Track},
    },
    session::Session,
};
use anyhow::{Context, Result, ensure};
use serde_json::{Value, json};
use skald_core::input::Input;
use std::time::Duration;

pub const STRIP: Command = Command::new(
    "strip",
    "Movement as a sheet of pictures: photograph the given moments from now on, then return to the start. \
     --auto picks the moments that matter and draws a time line with speed, feet on the ground, strikes and clips.",
    &[
        may("times", List, "Seconds from now, for example 0.1,0.2,0.3"),
        may("auto", Bool, "Pick the key moments: strikes, hits, landings, footfalls, fastest and slowest poses"),
        may("seconds", Num, "How long to watch with --auto, default 1.5"),
        may("count", Num, "Number of pictures with --auto, default 8"),
        may("code", Text, "Luau to run before the first frame"),
        may("versus", Text, "Luau for a second movement, shown below the first one at the same moments"),
        may("move", Text, "Stick while it runs, x;y, for example 0;1 for forwards"),
        may("who", Text, "Character for the time line, default: 'at', else the hero"),
        may("cols", Num, "Columns, default 4"),
        may("keep", Bool, "Do not rewind"),
        may("out", Text, "Output file"),
    ],
    strip,
)
.with_view();

/// Was für beide Bewegungen gleich ist
struct Plan {
    start: usize,
    evals: Vec<(usize, String)>,
    eye: Option<Eye>,
    input: Input,
    who: Option<u32>,
}

fn strip(d: &mut Dev, s: &mut Session, a: &Args) -> Result<Value> {
    let auto = a.yes("auto") || a.get("times").is_none();
    let (one, two) = (a.text("code"), a.text("versus"));
    ensure!(!(a.yes("keep") && (auto || two.is_some())), "strip: --keep works only with times and one movement");
    let named = a.text("who").or(a.text("at").map(|t| t.split(':').next().unwrap()));
    let who = {
        let w = s.e.game.world.borrow();
        if let Some(n) = named { find(&w, n).map(|e| e.id) } else { hero(&w, None)?.map(|e| e.id) }
    };
    let mut input = idle();
    if let Some([x, y]) = a.floats("move")? {
        input.mv = [x, y].into();
    }
    let p = Plan {
        start: s.e.game.replay.frames.len(),
        evals: s.e.game.replay.evals.clone(),
        eye: view(&s.e, a)?.or(d.eye.free().then_some(d.eye)),
        input,
        who,
    };
    let frames = (a.num("seconds").unwrap_or(1.5).clamp(0.1, 30.0) * 60.0) as usize;
    let mut tracks = vec![];
    let moments: Vec<Moment> = if auto {
        for code in [one].into_iter().chain(two.map(Some)) {
            tracks.push(watch(s, &p, code, frames)?);
            back(s, &p)?;
        }
        tracks[0].moments(a.num("count").unwrap_or(8.0).clamp(1.0, 32.0) as usize)
    } else {
        let one = |t: &String| {
            let sec: f32 = t.parse().with_context(|| format!("times: '{t}' is not a number"))?;
            Ok(Moment { frame: ((sec * 60.0).round() as u32).max(1), why: String::new() })
        };
        a.list("times").iter().map(one).collect::<Result<_>>()?
    };
    ensure!(!moments.is_empty(), "strip: 'times' is empty");
    let cols = a.num("cols").unwrap_or(4.0) as u32;
    let mut sheets = vec![];
    for (k, code) in [one].into_iter().chain(two.map(Some)).enumerate() {
        let pics = shoot(s, &p, code, &moments, k)?;
        if !a.yes("keep") {
            back(s, &p)?;
        }
        let img = Img::sheet(&pics, cols);
        let w = img.w;
        sheets.push(img);
        sheets.extend(tracks.get(k).map(|t| lane(t, &moments, w, frames)));
    }
    let out = a.out(&d.dir, "strip.png");
    stack(&sheets).save(&out)?;
    let times: Vec<f64> = moments.iter().map(|m| (m.frame as f64 / 60.0 * 100.0).round() / 100.0).collect();
    let mut v = json!({"images": [out], "times": times});
    if auto {
        v["moments"] = moments.iter().zip(&times).map(|(m, t)| json!(format!("{t:.2} s: {}", m.why))).collect();
        v["summary"] = tracks.iter().map(summary).collect();
        let w = s.e.game.world.borrow();
        v["who"] = p.who.and_then(|id| w.get(id)).map(|e| label(&w, e)).into();
    }
    Ok(v)
}
/// Die Bewegung einmal ohne Bilder ansehen
fn watch(s: &mut Session, p: &Plan, code: Option<&str>, frames: usize) -> Result<Track> {
    let mut t = Track::default();
    begin(s, code)?;
    for _ in 0..frames {
        s.e.tick(p.input.clone())?;
        let w = s.e.game.world.borrow();
        match p.who.and_then(|id| w.get(id)) {
            Some(e) => t.note(&w, e),
            None => t.beats.push(Default::default()),
        }
    }
    Ok(t)
}
fn begin(s: &mut Session, code: Option<&str>) -> Result<()> {
    code.map(|c| s.e.game.eval(c)).transpose().map(drop)
}
fn back(s: &mut Session, p: &Plan) -> Result<()> {
    s.e.game.replay.evals.clone_from(&p.evals);
    let g = s.e.game.resimulate(&s.e.a, p.start, Duration::from_secs(60))?;
    s.e.replace(g)
}
/// Bis zu jedem Zeitpunkt weiterrechnen und ihn beschriftet aufnehmen
fn shoot(s: &mut Session, p: &Plan, code: Option<&str>, moments: &[Moment], row: usize) -> Result<Vec<Img>> {
    let (mut now, mut pics) = (0u32, vec![]);
    let e = p.eye.unwrap_or_default();
    begin(s, code)?;
    for (n, m) in moments.iter().enumerate() {
        s.advance(p.input.clone(), m.frame.saturating_sub(now), &e)?;
        now = now.max(m.frame);
        let t = m.frame as f32 / 60.0;
        let name = if row > 0 { "B " } else { "" };
        let why = if m.why.is_empty() || row > 0 { String::new() } else { format!("  {}", m.why) };
        let label =
            if m.why.is_empty() { format!("{name}{t:.2} s") } else { format!("{name}{}  {t:.2} s{why}", n + 1) };
        s.e.label(&label);
        s.e.draw(None, &e)?;
        pics.push(s.e.capture()?.half(2));
    }
    Ok(pics)
}
/// Die Zahlen hinter der Zeitleiste
fn summary(t: &Track) -> Value {
    let b = &t.beats;
    let n = b.len().max(1) as f32;
    let mean = b.iter().map(|b| b.speed).sum::<f32>() / n;
    let top = b.iter().map(|b| b.speed).fold(0.0, f32::max);
    let joints = b.iter().map(|b| b.motion).fold(0.0, f32::max);
    let feet = [0, 1].map(|k| (b.iter().filter(|b| b.feet[k]).count() as f32 / n * 100.0).round());
    let strike = |i: usize| (b[i].striking && (i == 0 || !b[i - 1].striking)).then(|| r1(b[i].t * 10.0) / 10.0);
    json!({
        "way_m": r1(mean * n / 60.0), "speed_mean": r1(mean), "speed_top": r1(top), "joint_speed_top": r1(joints),
        "left_foot_down_percent": feet[0], "right_foot_down_percent": feet[1],
        "strikes_at": (0..b.len()).filter_map(strike).collect::<Vec<_>>(),
    })
}
