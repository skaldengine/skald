//! `skald track`: eine Rennstrecke als Karte zeigen, auf Fehler prüfen und das Gelände an sie anpassen.
mod beside;

use super::motions::Canvas;
use anyhow::Result;
use glam::Vec3;
use serde_json::{Value, json};
use skald_core::{
    assets::{Assets, Height},
    cars::{Make, Track},
    files::Workspace,
};
use skald_drive::track::{Pace, Skill, pace};
use std::path::{Path, PathBuf};

#[derive(clap::Subcommand)]
pub enum Cmd {
    /// Length, corners, slopes and the lap time a car can reach, with a map coloured by speed
    Show {
        /// File in tracks/
        name: String,
        /// Car for the speeds, from cars/ or a preset
        #[arg(long, default_value = "gt")]
        car: String,
        /// Where to put the map
        /// [default: cache/track_<name>.png]
        #[arg(long, short)]
        out: Option<PathBuf>,
    },
    /// Find kinks, corners tighter than the road is wide, steep places, jumps and ground that looks through
    Check { name: String },
    /// Write the height map again with the terrain laid against the road
    Heights {
        name: String,
        /// Height map to start from, as in height of the scene. Without: flat ground
        #[arg(long)]
        from: Option<String>,
        /// Name of the new map in the folder of the game
        #[arg(long)]
        to: String,
        /// Without --from: edge of the square in m around the track, and distance of the points
        #[arg(long, default_value_t = 1024.0)]
        size: f32,
        #[arg(long, default_value_t = 1.0)]
        step: f32,
    },
    /// Rows for a [[place]] beside the road: boards, banners, lamps, trees in a line
    Beside(beside::Args),
}
pub fn run(root: &Workspace, game: &str, c: &Cmd) -> Result<Value> {
    let a = Assets::open(root, game)?;
    match c {
        Cmd::Show { name, car, out } => show(root, &a, name, car, out.as_deref()),
        Cmd::Check { name } => check(&a, name),
        Cmd::Beside(o) => beside::run(&a, o),
        Cmd::Heights { name, from, to, size, step } => {
            let t = a.track(name)?;
            let old = from.as_deref().map(|f| a.height_map(f)).transpose()?;
            let area = old.as_ref().map_or_else(
                || {
                    let (lo, hi) = bounds(&t);
                    let n = (size / step).round() as usize + 1;
                    ((lo + hi) * 0.5 - Vec3::splat(size * 0.5), *step, n)
                },
                |h| {
                    let (at, edge, n) = h.area();
                    (Vec3::new(at.x, 0.0, at.y), edge / (n - 1) as f32, n)
                },
            );
            let (at, step, n) = area;
            // Das Format kennt nur Quadrate, deren Ecken auf der Diagonale liegen
            let corner = if old.is_some() { at.x } else { at.x.min(at.z).floor() };
            let y: Vec<f32> = (0..n * n)
                .map(|i| {
                    let (x, z) = (corner + (i / n) as f32 * step, corner + (i % n) as f32 * step);
                    t.road.carve(x, z, old.as_ref().map_or(0.0, |h| h.at(x, z)))
                })
                .collect();
            let p = a.game.join(to);
            Height::save(&p, n, corner, step, &y)?;
            Ok(json!({"file": p, "points": n, "step": step, "corner": corner}))
        }
    }
}
fn bounds(t: &Track) -> (Vec3, Vec3) {
    let all = t.road.list.iter().map(|s| s.p);
    all.fold((Vec3::MAX, Vec3::MIN), |m, p| (m.0.min(p), m.1.max(p)))
}
fn speeds(a: &Assets, t: &Track, car: &str) -> Result<Pace> {
    let m = Make::read(a, car)?;
    let all = a.surfaces_of_cars()?;
    let grip = all.get(all.need(&t.road.desc.surface)?).grip;
    Ok(pace(&t.line(m.desc.size[1]), &Skill::of(&m.desc, &m.tyres, 0.0), 1.0, &|_| grip))
}
fn show(root: &Workspace, a: &Assets, name: &str, car: &str, out: Option<&Path>) -> Result<Value> {
    let t = a.track(name)?;
    let p = speeds(a, &t, car)?;
    let r = &t.road;
    let top = |f: &dyn Fn(&skald_drive::track::Station) -> f32| r.list.iter().map(f).fold(0.0, f32::max);
    let line = t.line(Make::read(a, car)?.desc.size[1]);
    let corners: Vec<Value> = r
        .corners()
        .into_iter()
        .enumerate()
        .map(|(i, (from, to, side))| {
            let side = ["left", "right"][side];
            let own = |s: f32| r.within(s, from, to);
            let tight = r.list.iter().enumerate().filter(|(k, _)| own(*k as f32 * r.step)).map(|(_, s)| s.k.abs());
            let slow = p.v.iter().enumerate().filter(|(k, _)| own(*k as f32 * line.step)).map(|(_, v)| *v);
            json!({
                "corner": i + 1, "from": from.round(), "to": to.round(), "side": side,
                "radius": (1.0 / tight.fold(1e-4, f32::max)).round(), "kmh": (slow.fold(1e3, f32::min) * 3.6).round(),
            })
        })
        .collect();
    let file = out.map_or_else(|| root.join(format!("cache/track_{name}.png")), Path::to_path_buf);
    draw(&t, &line, &p).save(&file)?;
    Ok(json!({
        "track": name, "length": r.len.round(), "closed": r.desc.closed, "corners": corners,
        "steepest_percent": (top(&|s| s.slope.abs()) * 100.0).round(),
        "climb": (bounds(&t).1.y - bounds(&t).0.y).round(), "car": car,
        "lap_time": (p.lap * 100.0).round() / 100.0,
        "average_kmh": (r.len / p.lap.max(0.1) * 3.6).round(), "map": file,
    }))
}
fn check(a: &Assets, name: &str) -> Result<Value> {
    let t = a.track(name)?;
    let r = &t.road;
    let mut out: Vec<Value> = vec![];
    // Benachbarte Befunde derselben Art zählen als einer
    let mut say = |what: &str, s: f32, fix: String| {
        let near = |v: &&mut Value| v["what"] == what && s - (v["to"].as_f64().unwrap_or(-1e9) as f32) < 25.0;
        match out.iter_mut().find(near) {
            Some(v) => v["to"] = s.round().into(),
            None => out.push(json!({"what": what, "from": s.round(), "to": s.round(), "fix": fix})),
        }
    };
    let n = r.list.len();
    for i in 0..n {
        let (c, s) = (&r.list[i], i as f32 * r.step);
        let radius = 1.0 / c.k.abs().max(1e-5);
        if radius < c.half + 1.0 {
            let fix = format!("radius {radius:.1} m with {:.1} m of road: move the points apart", c.half * 2.0);
            say("corner tighter than the road is wide", s, fix);
        }
        if c.slope.abs() > 0.22 {
            say("very steep", s, format!("{:.0} %: spread the height over more points", c.slope.abs() * 100.0));
        }
        let next = &r.list[(i + 1) % n];
        if i + 1 < n || r.desc.closed {
            let bend = (next.slope - c.slope) / r.step;
            if bend < -0.018 {
                say(
                    "crest that throws cars into the air",
                    s,
                    "raise the points beside it or leave it as a jump".into(),
                );
            }
            if (next.k - c.k).abs() / r.step > 0.012 {
                say("kink", s, "the corner begins at once: give it one more point before it".into());
            }
        }
    }
    // Gelände, das durch die Straße sieht
    let ground = r.desc.height.as_deref().map(|h| a.height_map(h)).transpose()?.or(a.height.clone());
    if let Some(h) = ground {
        for i in 0..n {
            let (c, s) = (&r.list[i], i as f32 * r.step);
            for k in -4..=4 {
                let p = r.point(s, c.half * k as f32 / 4.0);
                let over = h.at(p.x, p.z) - p.y;
                if over > 0.0 {
                    let fix = format!("{over:.2} m too high: 'skald track heights {name} --from <map> --to <map>'");
                    say("the ground looks through the road", s, fix);
                    break;
                }
            }
        }
    }
    Ok(json!({"track": name, "length": r.len.round(), "good": out.is_empty(), "findings": out}))
}
/// Rot langsam, gelb mittel, grün schnell
fn heat(k: f32) -> [u8; 3] {
    let (r, g) = ((2.0 - 2.0 * k).clamp(0.0, 1.0), (2.0 * k).clamp(0.0, 1.0));
    [(60.0 + 190.0 * r) as u8, (60.0 + 170.0 * g) as u8, 70]
}
fn draw(t: &Track, line: &skald_drive::track::Line, p: &Pace) -> Canvas {
    let (lo, hi) = bounds(t);
    let wide = (hi.x - lo.x).max(hi.z - lo.z) + 60.0;
    let k = 1400.0 / wide;
    let size = |a: f32| (a * k + 60.0 * k) as u32 + 60;
    let mut c = Canvas::new(size(hi.x - lo.x), size(hi.z - lo.z), [24, 27, 31]);
    let at = |q: Vec3| [30.0 + (q.x - lo.x + 30.0) * k, 30.0 + (q.z - lo.z + 30.0) * k];
    let r = &t.road;
    let n = r.list.len();
    let ends = if r.desc.closed { n } else { n - 1 };
    for i in 0..ends {
        let (a, b) = (&r.list[i], &r.list[(i + 1) % n]);
        c.line(at(a.p), at(b.p), (a.half * k).max(2.0), [78, 82, 90]);
    }
    let top = p.v.iter().copied().fold(1.0, f32::max);
    let low = p.v.iter().copied().fold(1e3, f32::min);
    for i in 0..line.p.len() - if line.closed { 0 } else { 1 } {
        let j = (i + 1) % line.p.len();
        c.line(at(line.p[i]), at(line.p[j]), 1.6, heat((p.v[i] - low) / (top - low).max(1.0)));
    }
    let start = r.at(r.wrap(r.start));
    let side = Vec3::new(start.right().x, 0.0, start.right().y) * (start.half + 4.0);
    c.line(at(start.p - side), at(start.p + side), 2.5, [240, 240, 240]);
    let every = if r.len > 3000.0 { 250.0 } else { 100.0 };
    for m in 0..(r.len / every) as i32 {
        let s = r.at(m as f32 * every);
        let q = at(s.p + Vec3::new(s.right().x, 0.0, s.right().y) * (s.half + 7.0 / k + 3.0));
        c.text(q, &format!("{}", m as f32 * every), 2, [170, 176, 186]);
    }
    for (i, (from, to, side)) in r.corners().into_iter().enumerate() {
        let s = r.at(r.wrap((from + to) * 0.5));
        let far = if side == 1 { 1.0 } else { -1.0 } * (s.half + 16.0 / k + 4.0);
        c.text(at(s.p + Vec3::new(s.right().x, 0.0, s.right().y) * far), &format!("{}", i + 1), 4, [255, 190, 80]);
    }
    c
}
