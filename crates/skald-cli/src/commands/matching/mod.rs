//! `match`: Werte für `[env]` vorschlagen, mit denen das Bild die Stimmung eines Vorbilds bekommt.
//! Das Programm dreht an jedem Regler ein wenig, misst, was sich ändert, und rechnet daraus den besten Schritt.
mod solve;
mod traits;

use super::{
    Command,
    args::{Args, Kind::*, may, must},
    set::set,
    view::view,
};
use crate::{
    dev::Dev,
    engine::{Eye, Img},
    session::Session,
};
use anyhow::{Result, ensure};
use serde_json::{Value, json};
use std::path::Path;
use traits::{N, Traits};

pub const MATCH: Command = Command::new(
    "match",
    "Propose [env] values that give this view the mood of a reference picture: brightness, contrast, colour, haze. \
     Compares moods, not contents. Nothing is changed unless --keep is given.",
    &[
        must("picture", Text, "Reference picture, PNG or JPEG"),
        may("rounds", Num, "Rounds of measuring and correcting, default 3"),
        may("fog", Bool, "May the fog change too, default yes"),
        may("keep", Bool, "Leave the proposed values active until the file is loaded again"),
        may("out", Text, "Output file: reference, before, after"),
    ],
    run,
)
.with_view();

/// Ein Regler: Schlüssel, wie sein Wert gerechnet wird, Probeschritt, Grenzen, Zähigkeit
struct Knob {
    key: &'static str,
    /// Rechnet in Verdopplungen statt in festen Schritten
    log: bool,
    probe: f32,
    range: [f32; 2],
    hold: f32,
}
const fn knob(key: &'static str, log: bool, probe: f32, range: [f32; 2], hold: f32) -> Knob {
    Knob { key, log, probe, range, hold }
}
const KNOBS: [Knob; 9] = [
    knob("env.exposure", true, 0.35, [0.05, 30.0], 0.02),
    knob("env.contrast", false, 0.12, [0.85, 1.4], 25.0),
    knob("env.saturation", false, 0.15, [0.3, 1.4], 6.0),
    knob("env.grade.temperature", true, 0.15, [3500.0, 11000.0], 2.0),
    knob("env.grade.tint", false, 0.2, [-0.4, 0.4], 5.0),
    knob("env.grade.shadows.stops", false, 0.4, [-1.5, 1.5], 1.5),
    knob("env.grade.highlights.stops", false, 0.4, [-1.5, 1.5], 1.5),
    knob("env.vignette", false, 0.2, [0.0, 0.6], 25.0),
    knob("env.fog", true, 0.6, [0.0001, 0.2], 0.4),
];
impl Knob {
    fn moved(&self, v: f32, by: f32) -> f32 {
        let new = if self.log { v.max(1e-4) * by.exp2() } else { v + by };
        new.clamp(self.range[0], self.range[1])
    }
}

/// Wo die Regler stehen und wie das Bild dabei aussieht
struct State {
    at: Vec<f32>,
    img: Img,
    t: Traits,
}

fn run(d: &mut Dev, s: &mut Session, a: &Args) -> Result<Value> {
    let eye = view(&s.e, a)?.unwrap_or(d.eye);
    let goal_img = Img::load(Path::new(a.need_text("picture")?))?;
    ensure!(goal_img.w >= 32 && goal_img.h >= 32, "match: the reference picture is smaller than 32 pixels");
    let goal = Traits::of(&goal_img);
    let fog = a.yes_no("fog").unwrap_or(true);
    let knobs: Vec<&Knob> = KNOBS.iter().filter(|k| fog || k.key != "env.fog").collect();
    let evals = s.e.game.replay.evals.clone();
    let mut old = vec![];
    for k in &knobs {
        old.push(set(d, s, k.key, None)?.as_f64().unwrap_or(0.0) as f32);
    }
    // Angefangen wird mit dem, was dort zu sehen ist, auch wenn es eine Stimmung verlangt
    let here = {
        let mut w = s.e.game.world.borrow_mut();
        let old = std::mem::replace(&mut w.seen_from, eye.pos);
        let e = serde_json::to_value(w.env());
        w.seen_from = old;
        e?
    };
    let value = |k: &str| k.split('.').skip(1).try_fold(&here, |j, k| j.get(k)).and_then(Value::as_f64);
    let start: Vec<f32> = knobs.iter().map(|k| value(k.key).unwrap_or(0.0) as f32).collect();
    let rounds = a.num("rounds").unwrap_or(3.0).clamp(1.0, 8.0) as u32;
    let found = search(d, s, &eye, &knobs, &goal, &start, rounds);
    let keep = a.yes("keep") && found.is_ok();
    let last = if let (true, Ok(f)) = (keep, &found) { f.1.at.clone() } else { old.clone() };
    put(d, s, &knobs, &last)?;
    s.e.game.replay.evals = evals;
    let (first, best) = found?;
    let p = a.out(&d.dir, "match.png");
    Img::sheet(&[fitted(&goal_img, &first.img), first.img.half(2), best.img.half(2)], 3).save(&p)?;
    let changed = knobs.iter().zip(&start).zip(&best.at).filter(|((_, a), b)| (*a - *b).abs() > 0.004 * a.abs() + 1e-5);
    let values: Vec<_> = changed.map(|((k, a), b)| json!({"key": k.key, "old": neat(*a), "new": neat(*b)})).collect();
    Ok(json!({
        "images": [p], "values": values, "toml": toml(&knobs, &best.at),
        "distance": {"before": neat(first.t.distance(&goal)), "after": neat(best.t.distance(&goal))},
        "reference": goal.json(), "after": best.t.json(), "kept": keep,
        "note": "distance: 0 = same mood, 1 = clearly different. What light and materials cause, these values cannot.",
    }))
}

/// Rückgabe: Anfang und bester Stand
fn search(
    d: &mut Dev,
    s: &mut Session,
    eye: &Eye,
    knobs: &[&Knob],
    goal: &Traits,
    start: &[f32],
    rounds: u32,
) -> Result<(State, State)> {
    let first = shot(d, s, eye, knobs, start)?;
    let mut best = State { at: first.at.clone(), img: first.img.half(1), t: first.t.clone() };
    for _ in 0..rounds {
        let here = best.t.list();
        let mut j: Vec<[f32; N]> = vec![];
        for (i, k) in knobs.iter().enumerate() {
            let mut at = best.at.clone();
            at[i] = k.moved(at[i], k.probe);
            if at[i] == best.at[i] {
                at[i] = k.moved(at[i], -k.probe);
            }
            let turn = if at[i] < best.at[i] { -k.probe } else { k.probe };
            let there = shot(d, s, eye, knobs, &at)?.t.list();
            j.push(std::array::from_fn(|n| (there[n] - here[n]) / turn));
        }
        let want = goal.list();
        let miss = std::array::from_fn(|n| want[n] - here[n]);
        let step = solve::step(&j, &miss, &knobs.iter().map(|k| k.hold).collect::<Vec<_>>());
        // Der ganze Schritt kann zu weit gehen, dann der halbe
        let mut better = false;
        for share in [1.0, 0.5, 0.25] {
            let at: Vec<f32> = (0..knobs.len())
                .map(|i| {
                    knobs[i].moved(best.at[i], (step[i] * share).clamp(-6.0 * knobs[i].probe, 6.0 * knobs[i].probe))
                })
                .collect();
            let new = shot(d, s, eye, knobs, &at)?;
            if new.t.distance(goal) < best.t.distance(goal) * 0.995 {
                (best, better) = (new, true);
                break;
            }
        }
        if !better {
            break;
        }
    }
    Ok((first, best))
}
fn shot(d: &mut Dev, s: &mut Session, eye: &Eye, knobs: &[&Knob], at: &[f32]) -> Result<State> {
    put(d, s, knobs, at)?;
    let ui = std::mem::take(&mut s.e.game.world.borrow_mut().ui.items);
    let img = s.e.settle(eye, 20, true);
    s.e.game.world.borrow_mut().ui.items = ui;
    let img = img?;
    let t = Traits::of(&img);
    Ok(State { at: at.to_vec(), img, t })
}
fn put(d: &mut Dev, s: &mut Session, knobs: &[&Knob], at: &[f32]) -> Result<()> {
    for (k, v) in knobs.iter().zip(at) {
        set(d, s, k.key, Some(json!(v)))?;
    }
    Ok(())
}

/// Auf drei geltende Stellen
fn neat(v: f32) -> f64 {
    if v == 0.0 {
        return 0.0;
    }
    let k = 10f64.powi(2 - (v.abs() as f64).log10().floor() as i32);
    (v as f64 * k).round() / k
}
/// Zum Einfügen in die Szene
fn toml(knobs: &[&Knob], at: &[f32]) -> String {
    let mut parts = [("[env]", String::new()), ("[env.grade]", String::new())];
    for (k, v) in knobs.iter().zip(at) {
        let name = k.key.trim_start_matches("env.");
        let (part, name) = name.strip_prefix("grade.").map_or((0, name), |n| (1, n));
        parts[part].1 += &format!("{name} = {}\n", neat(*v));
    }
    parts.map(|(head, lines)| format!("{head}\n{lines}")).concat()
}
/// Vorbild in die halbe Größe des Spielbilds einpassen
fn fitted(a: &Img, b: &Img) -> Img {
    let (w, h) = (b.w / 2, b.h / 2);
    let k = (a.w as f32 / w as f32).max(a.h as f32 / h as f32);
    let mut px = vec![];
    for y in 0..h {
        for x in 0..w {
            let at = |v: u32, n: u32, m: u32| ((v as f32 + 0.5 - n as f32 * 0.5) * k + m as f32 * 0.5) as i64;
            let (u, v) = (at(x, w, a.w), at(y, h, a.h));
            let inside = u >= 0 && v >= 0 && u < a.w as i64 && v < a.h as i64;
            let o = (v.max(0) as usize * a.w as usize + u.max(0) as usize) * 4;
            px.extend(if inside { [a.px[o], a.px[o + 1], a.px[o + 2], 255] } else { [16, 16, 18, 255] });
        }
    }
    Img { w, h, px }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn values_are_short_and_sorted_into_tables() {
        assert_eq!([neat(1.23456), neat(6512.3), neat(0.012345)], [1.23, 6510.0, 0.0123]);
        let k: Vec<&Knob> = KNOBS.iter().take(5).collect();
        let t = toml(&k, &[1.5, 1.0, 1.1, 5000.0, 0.1]);
        assert!(t.starts_with("[env]\nexposure = 1.5\n") && t.contains("[env.grade]\ntemperature = 5000\n"), "{t}");
    }
}
