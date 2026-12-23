//! `skald motions`: Bibliotheken aufgenommener Bewegungen auflisten und als Bogen ansehen, ohne Grafikkarte.
pub mod canvas;
mod sheet;

use anyhow::{Result, ensure};
pub(super) use canvas::Canvas;
use serde_json::json;
use skald_asset::motion::{Library, Skeleton, Take};
use skald_core::files::Workspace;
use std::{path::PathBuf, sync::Arc};

#[derive(clap::Args)]
pub struct Opts {
    /// Motions as library/name, * at the end stands for any characters: held/run*. Without: list everything
    names: Vec<String>,
    /// Draw a sheet: figures from the side and from the front, foot contacts, speed, and the way from above
    #[arg(long, short)]
    out: Option<PathBuf>,
    /// Figures per motion
    #[arg(long, default_value_t = 14)]
    count: usize,
    /// Only this part, in seconds: 1.5,4
    #[arg(long, value_parser = crate::import::range)]
    range: Option<[f32; 2]>,
}
/// Aufnahme, wie sie auf dem Bogen steht
struct Shown {
    label: String,
    take: Arc<Take>,
    skel: Arc<Skeleton>,
}
fn libraries(root: &Workspace, game: &str) -> Result<Vec<(String, PathBuf)>> {
    let mut all = vec![];
    for d in [root.game(game).join("motions"), root.join("cache/art/motions")] {
        for f in std::fs::read_dir(d).into_iter().flatten() {
            let p = f?.path();
            let n = p.file_stem().unwrap_or_default().to_string_lossy().to_string();
            if p.extension().is_some_and(|e| e == "skmo") && !all.iter().any(|(m, _)| *m == n) {
                all.push((n, p));
            }
        }
    }
    all.sort();
    Ok(all)
}
pub fn run(root: &Workspace, game: &str, o: &Opts) -> Result<()> {
    let mut found: Vec<Shown> = vec![];
    let mut list = vec![];
    for (lib, p) in libraries(root, game)? {
        let l = Library::load(&p)?;
        for (n, t) in &l.takes {
            let name = format!("{lib}/{n}");
            let fits = |p: &String| p.strip_suffix('*').map_or(*p == name, |s| name.starts_with(s));
            if !o.names.is_empty() && !o.names.iter().any(fits) {
                continue;
            }
            let [from, to] = o.range.map_or([0.0, t.len()], |r| r.map(|x| x.min(t.len())));
            let w = t.travel(from, to);
            let two = |x: f32| (x * 100.0).round() / 100.0;
            list.push(json!({
                "name": name, "seconds": two(t.len()), "loop": t.looped, "rate": two(t.rate),
                "way": [two(w.pos.x), two(w.pos.z)], "turn": w.yaw.to_degrees().round(), "bytes": t.bytes(),
                "marks": t.marks.iter().map(|m| json!([m.name, two(m.t)])).collect::<Vec<_>>(), "source": t.source,
            }));
            let cut = match o.range {
                Some(r) => Arc::new(part(t, r, &l.skeleton)?),
                None => t.clone(),
            };
            found.push(Shown { label: name, take: cut, skel: l.skeleton.clone() });
        }
    }
    ensure!(!list.is_empty(), "no motion fits. 'skald motions' lists all; 'skald import' creates them");
    if let Some(out) = &o.out {
        ensure!(found.len() <= 24, "{} motions are too many for one sheet, name at most 24", found.len());
        ensure!((1..=60).contains(&o.count), "--count has to be between 1 and 60");
        let mut c = Canvas::new(sheet::WIDTH, sheet::HEIGHT * found.len() as u32, [243, 242, 238]);
        for (i, s) in found.iter().enumerate() {
            sheet::draw(&mut c, (i as u32 * sheet::HEIGHT) as f32, s, o.count);
        }
        c.save(out)?;
    }
    println!("{}", serde_json::to_string_pretty(&json!({"motions": list, "image": o.out}))?);
    Ok(())
}
/// Ausschnitt als eigene Aufnahme
fn part(t: &Take, [a, b]: [f32; 2], s: &Skeleton) -> Result<Take> {
    let i = |x: f32| ((x * t.rate).round() as usize).min(t.frames - 1);
    let (a, b) = (i(a), i(b));
    ensure!(b > a, "--range is empty");
    let mut raw = t.unpack(a..b + 1);
    raw.looped = false;
    Take::pack(&raw, s, 0.0005)
}
